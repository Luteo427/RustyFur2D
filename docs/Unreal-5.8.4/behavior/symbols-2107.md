# Записи 2106001–2107000

[По модулям](README.md) · [Предыдущий том](symbols-2106.md) · [Следующий том](symbols-2108.md)

<a id="sym-2106001"></a>

## simde_mm_comtrue_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1699 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_comtrue_epi16(simde__m128i a,simde__m128i b)
```

AST · строки 1699–1703

```
1700 Операция — (void) a
1701 Операция — (void) b
1702 Возвращает simde_x_mm_setone_si128()
```

<a id="sym-2106002"></a>

## simde_mm_comtrue_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1710 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_comtrue_epi32(simde__m128i a,simde__m128i b)
```

AST · строки 1710–1714

```
1711 Операция — (void) a
1712 Операция — (void) b
1713 Возвращает simde_x_mm_setone_si128()
```

<a id="sym-2106003"></a>

## simde_mm_comtrue_epi64

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1721 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_comtrue_epi64(simde__m128i a,simde__m128i b)
```

AST · строки 1721–1725

```
1722 Операция — (void) a
1723 Операция — (void) b
1724 Возвращает simde_x_mm_setone_si128()
```

<a id="sym-2106004"></a>

## simde_mm_comtrue_epu8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1732 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_comtrue_epu8(simde__m128i a,simde__m128i b)
```

AST · строки 1732–1736

```
1733 Операция — (void) a
1734 Операция — (void) b
1735 Возвращает simde_x_mm_setone_si128()
```

<a id="sym-2106005"></a>

## simde_mm_comtrue_epu16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1743 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_comtrue_epu16(simde__m128i a,simde__m128i b)
```

AST · строки 1743–1747

```
1744 Операция — (void) a
1745 Операция — (void) b
1746 Возвращает simde_x_mm_setone_si128()
```

<a id="sym-2106006"></a>

## simde_mm_comtrue_epu32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1754 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_comtrue_epu32(simde__m128i a,simde__m128i b)
```

AST · строки 1754–1758

```
1755 Операция — (void) a
1756 Операция — (void) b
1757 Возвращает simde_x_mm_setone_si128()
```

<a id="sym-2106007"></a>

## simde_mm_comtrue_epu64

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1765 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_comtrue_epu64(simde__m128i a,simde__m128i b)
```

AST · строки 1765–1769

```
1766 Операция — (void) a
1767 Операция — (void) b
1768 Возвращает simde_x_mm_setone_si128()
```

<a id="sym-2106008"></a>

## simde_mm_com_epi8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1808 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_com_epi8(simde__m128i a,simde__m128i b,const int imm8)
```

Границы Ctags · строки 1808–1830

```
1810 Выбор ветви — switch (imm8)
1811   Ветка SIMDE_MM_PCOMCTRL_LT
1812     Возвращает simde_mm_comlt_epi8(a, b)
1813   Ветка SIMDE_MM_PCOMCTRL_LE
1814     Возвращает simde_mm_comle_epi8(a, b)
1815   Ветка SIMDE_MM_PCOMCTRL_GT
1816     Возвращает simde_mm_comgt_epi8(a, b)
1817   Ветка SIMDE_MM_PCOMCTRL_GE
1818     Возвращает simde_mm_comge_epi8(a, b)
1819   Ветка SIMDE_MM_PCOMCTRL_EQ
1820     Возвращает simde_mm_comeq_epi8(a, b)
1821   Ветка SIMDE_MM_PCOMCTRL_NEQ
1822     Возвращает simde_mm_comneq_epi8(a, b)
1823   Ветка SIMDE_MM_PCOMCTRL_FALSE
1824     Возвращает simde_mm_comfalse_epi8(a, b)
1825   Ветка SIMDE_MM_PCOMCTRL_TRUE
1826     Возвращает simde_mm_comtrue_epi8(a, b)
1827   Ветка default
1828     Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_setzero_si128())
```

<a id="sym-2106009"></a>

## simde_mm_com_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1840 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_com_epi16(simde__m128i a,simde__m128i b,const int imm8)
```

Границы Ctags · строки 1840–1862

```
1842 Выбор ветви — switch (imm8)
1843   Ветка SIMDE_MM_PCOMCTRL_LT
1844     Возвращает simde_mm_comlt_epi16(a, b)
1845   Ветка SIMDE_MM_PCOMCTRL_LE
1846     Возвращает simde_mm_comle_epi16(a, b)
1847   Ветка SIMDE_MM_PCOMCTRL_GT
1848     Возвращает simde_mm_comgt_epi16(a, b)
1849   Ветка SIMDE_MM_PCOMCTRL_GE
1850     Возвращает simde_mm_comge_epi16(a, b)
1851   Ветка SIMDE_MM_PCOMCTRL_EQ
1852     Возвращает simde_mm_comeq_epi16(a, b)
1853   Ветка SIMDE_MM_PCOMCTRL_NEQ
1854     Возвращает simde_mm_comneq_epi16(a, b)
1855   Ветка SIMDE_MM_PCOMCTRL_FALSE
1856     Возвращает simde_mm_comfalse_epi16(a, b)
1857   Ветка SIMDE_MM_PCOMCTRL_TRUE
1858     Возвращает simde_mm_comtrue_epi16(a, b)
1859   Ветка default
1860     Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_setzero_si128())
```

<a id="sym-2106010"></a>

## simde_mm_com_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1872 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_com_epi32(simde__m128i a,simde__m128i b,const int imm8)
```

Границы Ctags · строки 1872–1894

```
1874 Выбор ветви — switch (imm8)
1875   Ветка SIMDE_MM_PCOMCTRL_LT
1876     Возвращает simde_mm_comlt_epi32(a, b)
1877   Ветка SIMDE_MM_PCOMCTRL_LE
1878     Возвращает simde_mm_comle_epi32(a, b)
1879   Ветка SIMDE_MM_PCOMCTRL_GT
1880     Возвращает simde_mm_comgt_epi32(a, b)
1881   Ветка SIMDE_MM_PCOMCTRL_GE
1882     Возвращает simde_mm_comge_epi32(a, b)
1883   Ветка SIMDE_MM_PCOMCTRL_EQ
1884     Возвращает simde_mm_comeq_epi32(a, b)
1885   Ветка SIMDE_MM_PCOMCTRL_NEQ
1886     Возвращает simde_mm_comneq_epi32(a, b)
1887   Ветка SIMDE_MM_PCOMCTRL_FALSE
1888     Возвращает simde_mm_comfalse_epi32(a, b)
1889   Ветка SIMDE_MM_PCOMCTRL_TRUE
1890     Возвращает simde_mm_comtrue_epi32(a, b)
1891   Ветка default
1892     Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_setzero_si128())
```

<a id="sym-2106011"></a>

## simde_mm_com_epi64

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1904 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_com_epi64(simde__m128i a,simde__m128i b,const int imm8)
```

Границы Ctags · строки 1904–1926

```
1906 Выбор ветви — switch (imm8)
1907   Ветка SIMDE_MM_PCOMCTRL_LT
1908     Возвращает simde_mm_comlt_epi64(a, b)
1909   Ветка SIMDE_MM_PCOMCTRL_LE
1910     Возвращает simde_mm_comle_epi64(a, b)
1911   Ветка SIMDE_MM_PCOMCTRL_GT
1912     Возвращает simde_mm_comgt_epi64(a, b)
1913   Ветка SIMDE_MM_PCOMCTRL_GE
1914     Возвращает simde_mm_comge_epi64(a, b)
1915   Ветка SIMDE_MM_PCOMCTRL_EQ
1916     Возвращает simde_mm_comeq_epi64(a, b)
1917   Ветка SIMDE_MM_PCOMCTRL_NEQ
1918     Возвращает simde_mm_comneq_epi64(a, b)
1919   Ветка SIMDE_MM_PCOMCTRL_FALSE
1920     Возвращает simde_mm_comfalse_epi64(a, b)
1921   Ветка SIMDE_MM_PCOMCTRL_TRUE
1922     Возвращает simde_mm_comtrue_epi64(a, b)
1923   Ветка default
1924     Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_setzero_si128())
```

<a id="sym-2106012"></a>

## simde_mm_com_epu8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1936 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_com_epu8(simde__m128i a,simde__m128i b,const int imm8)
```

Границы Ctags · строки 1936–1958

```
1938 Выбор ветви — switch (imm8)
1939   Ветка SIMDE_MM_PCOMCTRL_LT
1940     Возвращает simde_mm_comlt_epu8(a, b)
1941   Ветка SIMDE_MM_PCOMCTRL_LE
1942     Возвращает simde_mm_comle_epu8(a, b)
1943   Ветка SIMDE_MM_PCOMCTRL_GT
1944     Возвращает simde_mm_comgt_epu8(a, b)
1945   Ветка SIMDE_MM_PCOMCTRL_GE
1946     Возвращает simde_mm_comge_epu8(a, b)
1947   Ветка SIMDE_MM_PCOMCTRL_EQ
1948     Возвращает simde_mm_comeq_epu8(a, b)
1949   Ветка SIMDE_MM_PCOMCTRL_NEQ
1950     Возвращает simde_mm_comneq_epu8(a, b)
1951   Ветка SIMDE_MM_PCOMCTRL_FALSE
1952     Возвращает simde_mm_comfalse_epu8(a, b)
1953   Ветка SIMDE_MM_PCOMCTRL_TRUE
1954     Возвращает simde_mm_comtrue_epu8(a, b)
1955   Ветка default
1956     Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_setzero_si128())
```

<a id="sym-2106013"></a>

## simde_mm_com_epu16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 1968 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_com_epu16(simde__m128i a,simde__m128i b,const int imm8)
```

Границы Ctags · строки 1968–1990

```
1970 Выбор ветви — switch (imm8)
1971   Ветка SIMDE_MM_PCOMCTRL_LT
1972     Возвращает simde_mm_comlt_epu16(a, b)
1973   Ветка SIMDE_MM_PCOMCTRL_LE
1974     Возвращает simde_mm_comle_epu16(a, b)
1975   Ветка SIMDE_MM_PCOMCTRL_GT
1976     Возвращает simde_mm_comgt_epu16(a, b)
1977   Ветка SIMDE_MM_PCOMCTRL_GE
1978     Возвращает simde_mm_comge_epu16(a, b)
1979   Ветка SIMDE_MM_PCOMCTRL_EQ
1980     Возвращает simde_mm_comeq_epu16(a, b)
1981   Ветка SIMDE_MM_PCOMCTRL_NEQ
1982     Возвращает simde_mm_comneq_epu16(a, b)
1983   Ветка SIMDE_MM_PCOMCTRL_FALSE
1984     Возвращает simde_mm_comfalse_epu16(a, b)
1985   Ветка SIMDE_MM_PCOMCTRL_TRUE
1986     Возвращает simde_mm_comtrue_epu16(a, b)
1987   Ветка default
1988     Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_setzero_si128())
```

<a id="sym-2106014"></a>

## simde_mm_com_epu32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2000 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_com_epu32(simde__m128i a,simde__m128i b,const int imm8)
```

Границы Ctags · строки 2000–2022

```
2002 Выбор ветви — switch (imm8)
2003   Ветка SIMDE_MM_PCOMCTRL_LT
2004     Возвращает simde_mm_comlt_epu32(a, b)
2005   Ветка SIMDE_MM_PCOMCTRL_LE
2006     Возвращает simde_mm_comle_epu32(a, b)
2007   Ветка SIMDE_MM_PCOMCTRL_GT
2008     Возвращает simde_mm_comgt_epu32(a, b)
2009   Ветка SIMDE_MM_PCOMCTRL_GE
2010     Возвращает simde_mm_comge_epu32(a, b)
2011   Ветка SIMDE_MM_PCOMCTRL_EQ
2012     Возвращает simde_mm_comeq_epu32(a, b)
2013   Ветка SIMDE_MM_PCOMCTRL_NEQ
2014     Возвращает simde_mm_comneq_epu32(a, b)
2015   Ветка SIMDE_MM_PCOMCTRL_FALSE
2016     Возвращает simde_mm_comfalse_epu32(a, b)
2017   Ветка SIMDE_MM_PCOMCTRL_TRUE
2018     Возвращает simde_mm_comtrue_epu32(a, b)
2019   Ветка default
2020     Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_setzero_si128())
```

<a id="sym-2106015"></a>

## simde_mm_com_epu64

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2032 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_com_epu64(simde__m128i a,simde__m128i b,const int imm8)
```

Границы Ctags · строки 2032–2054

```
2034 Выбор ветви — switch (imm8)
2035   Ветка SIMDE_MM_PCOMCTRL_LT
2036     Возвращает simde_mm_comlt_epu64(a, b)
2037   Ветка SIMDE_MM_PCOMCTRL_LE
2038     Возвращает simde_mm_comle_epu64(a, b)
2039   Ветка SIMDE_MM_PCOMCTRL_GT
2040     Возвращает simde_mm_comgt_epu64(a, b)
2041   Ветка SIMDE_MM_PCOMCTRL_GE
2042     Возвращает simde_mm_comge_epu64(a, b)
2043   Ветка SIMDE_MM_PCOMCTRL_EQ
2044     Возвращает simde_mm_comeq_epu64(a, b)
2045   Ветка SIMDE_MM_PCOMCTRL_NEQ
2046     Возвращает simde_mm_comneq_epu64(a, b)
2047   Ветка SIMDE_MM_PCOMCTRL_FALSE
2048     Возвращает simde_mm_comfalse_epu64(a, b)
2049   Ветка SIMDE_MM_PCOMCTRL_TRUE
2050     Возвращает simde_mm_comtrue_epu64(a, b)
2051   Ветка default
2052     Вызывает HEDLEY_UNREACHABLE_RETURN(simde_mm_setzero_si128())
```

<a id="sym-2106016"></a>

## simde_mm_frcz_ps

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2064 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_frcz_ps(simde__m128 a)
```

AST с фрагментами · строки 2064–2084

```
2065 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2066   Возвращает _mm_frcz_ps(a)
2067   Ветка препроцессора — #else
2068     Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a);
2072     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2073     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
2073     Фрагмент с неоднозначным синтаксисом — i++)
2074     Ветка препроцессора — #if defined(simde_math_modff)
2075       Объявляет — simde_float32 integral;
2076       Записывает в r_.f32[i] значение simde_math_modff(a_.f32[i], &integral)
2077       Ветка препроцессора — #else
2078         Записывает в r_.f32[i] значение (a_.f32[i] / 1.0f)
2082     Возвращает simde__m128_from_private(r_)
```

<a id="sym-2106017"></a>

## simde_mm_frcz_pd

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2091 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_frcz_pd(simde__m128d a)
```

AST с фрагментами · строки 2091–2111

```
2092 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2093   Возвращает _mm_frcz_pd(a)
2094   Ветка препроцессора — #else
2095     Объявляет — simde__m128d_private r_, a_ = simde__m128d_to_private(a);
2099     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2100     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
2100     Фрагмент с неоднозначным синтаксисом — i++)
2101     Ветка препроцессора — #if defined(simde_math_modf)
2102       Объявляет — simde_float64 integral;
2103       Записывает в r_.f64[i] значение simde_math_modf(a_.f64[i], &integral)
2104       Ветка препроцессора — #else
2105         Записывает в r_.f64[i] значение (a_.f64[i] / 1.0f)
2109     Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2106018"></a>

## simde_mm_frcz_ss

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2118 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_frcz_ss(simde__m128 a,simde__m128 b)
```

AST · строки 2118–2135

```
2119 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE) && !defined(SIMDE_BUG_CLANG_48673)
2120   Возвращает _mm_frcz_ss(a, b)
2121   Ветка препроцессора — #else
2122     Объявляет — simde__m128_private a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
2126     Ветка препроцессора — #if defined(simde_math_modff)
2127       Объявляет — simde_float32 integral;
2128       Записывает в a_.f32[0] значение simde_math_modff(b_.f32[0], &integral)
2129       Ветка препроцессора — #else
2130         Записывает в a_.f32[0] значение (b_.f32[0] / 1.0f)
2133     Возвращает simde__m128_from_private(a_)
```

<a id="sym-2106019"></a>

## simde_mm_frcz_sd

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2142 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_frcz_sd(simde__m128d a,simde__m128d b)
```

AST · строки 2142–2159

```
2143 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE) && !defined(SIMDE_BUG_CLANG_48673)
2144   Возвращает _mm_frcz_sd(a, b)
2145   Ветка препроцессора — #else
2146     Объявляет — simde__m128d_private a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b);
2150     Ветка препроцессора — #if defined(simde_math_modf)
2151       Объявляет — simde_float64 integral;
2152       Записывает в a_.f64[0] значение simde_math_modf(b_.f64[0], &integral)
2153       Ветка препроцессора — #else
2154         Записывает в a_.f64[0] значение (b_.f64[0] / 1.0f)
2157     Возвращает simde__m128d_from_private(a_)
```

<a id="sym-2106020"></a>

## simde_mm256_frcz_ps

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2166 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_frcz_ps(simde__m256 a)
```

AST с фрагментами · строки 2166–2192

```
2167 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2168   Возвращает _mm256_frcz_ps(a)
2169   Ветка препроцессора — #else
2170     Объявляет — simde__m256_private r_, a_ = simde__m256_to_private(a);
2174     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
2175       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128) / sizeof(r_.m128[0])) ; i++)
2176         Записывает в r_.m128[i] значение simde_mm_frcz_ps(a_.m128[i])
2178       Ветка препроцессора — #else
2179         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2180         Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
2180         Фрагмент с неоднозначным синтаксисом — i++)
2181         Ветка препроцессора — #if defined(simde_math_modff)
2182           Объявляет — simde_float32 integral;
2183           Записывает в r_.f32[i] значение simde_math_modff(a_.f32[i], &integral)
2184           Ветка препроцессора — #else
2185             Записывает в r_.f32[i] значение (a_.f32[i] / 1.0f)
2190     Возвращает simde__m256_from_private(r_)
```

<a id="sym-2106021"></a>

## simde_mm256_frcz_pd

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2199 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_frcz_pd(simde__m256d a)
```

AST с фрагментами · строки 2199–2225

```
2200 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2201   Возвращает _mm256_frcz_pd(a)
2202   Ветка препроцессора — #else
2203     Объявляет — simde__m256d_private r_, a_ = simde__m256d_to_private(a);
2207     Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
2208       Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128d) / sizeof(r_.m128d[0])) ; i++)
2209         Записывает в r_.m128d[i] значение simde_mm_frcz_pd(a_.m128d[i])
2211       Ветка препроцессора — #else
2212         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2213         Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
2213         Фрагмент с неоднозначным синтаксисом — i++)
2214         Ветка препроцессора — #if defined(simde_math_modf)
2215           Объявляет — simde_float64 integral;
2216           Записывает в r_.f64[i] значение simde_math_modf(a_.f64[i], &integral)
2217           Ветка препроцессора — #else
2218             Записывает в r_.f64[i] значение (a_.f64[i] / 1.0f)
2223     Возвращает simde__m256d_from_private(r_)
```

<a id="sym-2106022"></a>

## simde_mm_haddw_epi8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2232 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddw_epi8(simde__m128i a)
```

AST с фрагментами · строки 2232–2266

```
2233 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2234   Возвращает _mm_haddw_epi8(a)
2235   Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
2236     Возвращает _mm_maddubs_epi16(_mm_set1_epi8(INT8_C(1)), a)
2237     Ветка препроцессора — #else
2238       Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2242       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2243         Записывает в r_.neon_i16 значение vpaddlq_s8(a_.neon_i8)
2244         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
2245           Записывает в r_.wasm_v128 значение wasm_i16x8_extadd_pairwise_i8x16(a_.wasm_v128)
2246           Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
2247             Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(signed char)
2247             Записывает в one значение vec_splat_s8(1)
2248             Записывает в r_.altivec_i16 значение vec_add( vec_mule(a_.altivec_i8, one), vec_mulo(a_.altivec_i8, one) )
2253             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
2254               Записывает в r_.i16 значение ((a_.i16 << 8) >> 8) + ((a_.i16 >> 8) )
2257               Ветка препроцессора — #else
2258                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2259                 Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
2259                 Фрагмент с неоднозначным синтаксисом — i++)
2260                 Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, a_.i8[(i * 2)]) + HEDLEY_STATIC_CAST(int16_t, a_.i8[(i * 2) + 1])
2264       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106023"></a>

## simde_mm_haddw_epu8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2273 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddw_epu8(simde__m128i a)
```

AST с фрагментами · строки 2273–2307

```
2274 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2275   Возвращает _mm_haddw_epu8(a)
2276   Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
2277     Возвращает _mm_maddubs_epi16(a, _mm_set1_epi8(INT8_C(1)))
2278     Ветка препроцессора — #else
2279       Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2283       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2284         Записывает в r_.neon_u16 значение vpaddlq_u8(a_.neon_u8)
2285         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
2286           Записывает в r_.wasm_v128 значение wasm_u16x8_extadd_pairwise_u8x16(a_.wasm_v128)
2287           Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
2288             Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned char)
2288             Записывает в one значение vec_splat_u8(1)
2289             Записывает в r_.altivec_u16 значение vec_add( vec_mule(a_.altivec_u8, one), vec_mulo(a_.altivec_u8, one) )
2294             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
2295               Записывает в r_.u16 значение ((a_.u16 << 8) >> 8) + ((a_.u16 >> 8) )
2298               Ветка препроцессора — #else
2299                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2300                 Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
2300                 Фрагмент с неоднозначным синтаксисом — i++)
2301                 Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.u8[(i * 2)]) + HEDLEY_STATIC_CAST(uint16_t, a_.u8[(i * 2) + 1])
2305       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106024"></a>

## simde_mm_haddd_epi8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2314 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddd_epi8(simde__m128i a)
```

AST с фрагментами · строки 2314–2335

```
2315 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2316   Возвращает _mm_haddd_epi8(a)
2317   Ветка препроцессора — #else
2318     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2322     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2323       Записывает в r_.neon_i32 значение vpaddlq_s16(vpaddlq_s8(a_.neon_i8))
2324       Ветка препроцессора — #else
2325         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2326         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
2326         Фрагмент с неоднозначным синтаксисом — i++)
2327         Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, a_.i8[(i * 4) ]) + HEDLEY_STATIC_CAST(int32_t, a_.i8[(i * 4) + 1]) + HEDLEY_STATIC_CAST(int32_t, a_.i8[(i * 4) + 2]) + HEDLEY_STATIC_CAST(int32_t, a_.i8[(i * 4) + 3])
2333     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106025"></a>

## simde_mm_haddd_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2342 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddd_epi16(simde__m128i a)
```

AST с фрагментами · строки 2342–2376

```
2343 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2344   Возвращает _mm_haddd_epi16(a)
2345   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
2346     Возвращает _mm_madd_epi16(a, _mm_set1_epi16(INT8_C(1)))
2347     Ветка препроцессора — #else
2348       Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2352       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2353         Записывает в r_.neon_i32 значение vpaddlq_s16(a_.neon_i16)
2354         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
2355           Записывает в r_.wasm_v128 значение wasm_i32x4_extadd_pairwise_i16x8(a_.wasm_v128)
2356           Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
2357             Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(signed short)
2357             Записывает в one значение vec_splat_s16(1)
2358             Записывает в r_.altivec_i32 значение vec_add( vec_mule(a_.altivec_i16, one), vec_mulo(a_.altivec_i16, one) )
2363             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
2364               Записывает в r_.i32 значение ((a_.i32 << 16) >> 16) + ((a_.i32 >> 16) )
2367               Ветка препроцессора — #else
2368                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2369                 Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
2369                 Фрагмент с неоднозначным синтаксисом — i++)
2370                 Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, a_.i16[(i * 2)]) + HEDLEY_STATIC_CAST(int32_t, a_.i16[(i * 2) + 1])
2374       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106026"></a>

## simde_mm_haddd_epu8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2383 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddd_epu8(simde__m128i a)
```

AST с фрагментами · строки 2383–2404

```
2384 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2385   Возвращает _mm_haddd_epu8(a)
2386   Ветка препроцессора — #else
2387     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2391     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2392       Записывает в r_.neon_u32 значение vpaddlq_u16(vpaddlq_u8(a_.neon_u8))
2393       Ветка препроцессора — #else
2394         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2395         Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
2395         Фрагмент с неоднозначным синтаксисом — i++)
2396         Записывает в r_.u32[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.u8[(i * 4) ]) + HEDLEY_STATIC_CAST(uint32_t, a_.u8[(i * 4) + 1]) + HEDLEY_STATIC_CAST(uint32_t, a_.u8[(i * 4) + 2]) + HEDLEY_STATIC_CAST(uint32_t, a_.u8[(i * 4) + 3])
2402     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106027"></a>

## simde_mm_haddd_epu16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2411 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddd_epu16(simde__m128i a)
```

AST с фрагментами · строки 2411–2449

```
2412 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2413   Возвращает _mm_haddd_epu16(a)
2414   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
2415     Возвращает _mm_add_epi32( _mm_srli_epi32(a, 16), _mm_and_si128(a, _mm_set1_epi32(INT32_C(0x0000ffff))) )
2420     Ветка препроцессора — #else
2421       Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2425       Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2426         Записывает в r_.neon_u32 значение vpaddlq_u16(a_.neon_u16)
2427         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
2428           Записывает в r_.wasm_v128 значение wasm_u32x4_extadd_pairwise_u16x8(a_.wasm_v128)
2429           Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
2430             Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(unsigned short)
2430             Записывает в one значение vec_splat_u16(1)
2431             Записывает в r_.altivec_u32 значение vec_add( vec_mule(a_.altivec_u16, one), vec_mulo(a_.altivec_u16, one) )
2436             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
2437               Записывает в r_.u32 значение ((a_.u32 << 16) >> 16) + ((a_.u32 >> 16) )
2440               Ветка препроцессора — #else
2441                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2442                 Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
2442                 Фрагмент с неоднозначным синтаксисом — i++)
2443                 Записывает в r_.u32[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.u16[(i * 2)]) + HEDLEY_STATIC_CAST(uint32_t, a_.u16[(i * 2) + 1])
2447       Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106028"></a>

## simde_mm_haddq_epi8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2456 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddq_epi8(simde__m128i a)
```

AST с фрагментами · строки 2456–2479

```
2457 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2458   Возвращает _mm_haddq_epi8(a)
2459   Ветка препроцессора — #else
2460     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2464     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2465       Записывает в r_.neon_i64 значение vpaddlq_s32(vpaddlq_s16(vpaddlq_s8(a_.neon_i8)))
2466       Ветка препроцессора — #else
2467         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2468         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
2468         Фрагмент с неоднозначным синтаксисом — i++)
2469         Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.i8[(i * 8) ]) + HEDLEY_STATIC_CAST(int64_t, a_.i8[(i * 8) + 1]) + HEDLEY_STATIC_CAST(int64_t, a_.i8[(i * 8) + 2]) + HEDLEY_STATIC_CAST(int64_t, a_.i8[(i * 8) + 3]) + HEDLEY_STATIC_CAST(int64_t, a_.i8[(i * 8) + 4]) + HEDLEY_STATIC_CAST(int64_t, a_.i8[(i * 8) + 5]) + HEDLEY_STATIC_CAST(int64_t, a_.i8[(i * 8) + 6]) + HEDLEY_STATIC_CAST(int64_t, a_.i8[(i * 8) + 7])
2477     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106029"></a>

## simde_mm_haddq_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2486 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddq_epi16(simde__m128i a)
```

AST с фрагментами · строки 2486–2507

```
2487 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2488   Возвращает _mm_haddq_epi16(a)
2489   Ветка препроцессора — #else
2490     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2494     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2495       Записывает в r_.neon_i64 значение vpaddlq_s32(vpaddlq_s16(a_.neon_i16))
2496       Ветка препроцессора — #else
2497         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2498         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
2498         Фрагмент с неоднозначным синтаксисом — i++)
2499         Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.i16[(i * 4) ]) + HEDLEY_STATIC_CAST(int64_t, a_.i16[(i * 4) + 1]) + HEDLEY_STATIC_CAST(int64_t, a_.i16[(i * 4) + 2]) + HEDLEY_STATIC_CAST(int64_t, a_.i16[(i * 4) + 3])
2505     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106030"></a>

## simde_mm_haddq_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2514 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddq_epi32(simde__m128i a)
```

AST с фрагментами · строки 2514–2533

```
2515 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2516   Возвращает _mm_haddq_epi32(a)
2517   Ветка препроцессора — #else
2518     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2522     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2523       Записывает в r_.neon_i64 значение vpaddlq_s32(a_.neon_i32)
2524       Ветка препроцессора — #else
2525         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2526         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
2526         Фрагмент с неоднозначным синтаксисом — i++)
2527         Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.i32[(i * 2) ]) + HEDLEY_STATIC_CAST(int64_t, a_.i32[(i * 2) + 1])
2531     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106031"></a>

## simde_mm_haddq_epu8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2540 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddq_epu8(simde__m128i a)
```

AST с фрагментами · строки 2540–2563

```
2541 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2542   Возвращает _mm_haddq_epu8(a)
2543   Ветка препроцессора — #else
2544     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2548     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2549       Записывает в r_.neon_u64 значение vpaddlq_u32(vpaddlq_u16(vpaddlq_u8(a_.neon_u8)))
2550       Ветка препроцессора — #else
2551         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2552         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
2552         Фрагмент с неоднозначным синтаксисом — i++)
2553         Записывает в r_.u64[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.u8[(i * 8) ]) + HEDLEY_STATIC_CAST(uint64_t, a_.u8[(i * 8) + 1]) + HEDLEY_STATIC_CAST(uint64_t, a_.u8[(i * 8) + 2]) + HEDLEY_STATIC_CAST(uint64_t, a_.u8[(i * 8) + 3]) + HEDLEY_STATIC_CAST(uint64_t, a_.u8[(i * 8) + 4]) + HEDLEY_STATIC_CAST(uint64_t, a_.u8[(i * 8) + 5]) + HEDLEY_STATIC_CAST(uint64_t, a_.u8[(i * 8) + 6]) + HEDLEY_STATIC_CAST(uint64_t, a_.u8[(i * 8) + 7])
2561     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106032"></a>

## simde_mm_haddq_epu16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2570 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddq_epu16(simde__m128i a)
```

AST с фрагментами · строки 2570–2591

```
2571 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2572   Возвращает _mm_haddq_epu16(a)
2573   Ветка препроцессора — #else
2574     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2578     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2579       Записывает в r_.neon_u64 значение vpaddlq_u32(vpaddlq_u16(a_.neon_u16))
2580       Ветка препроцессора — #else
2581         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2582         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
2582         Фрагмент с неоднозначным синтаксисом — i++)
2583         Записывает в r_.u64[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.u16[(i * 4) ]) + HEDLEY_STATIC_CAST(uint64_t, a_.u16[(i * 4) + 1]) + HEDLEY_STATIC_CAST(uint64_t, a_.u16[(i * 4) + 2]) + HEDLEY_STATIC_CAST(uint64_t, a_.u16[(i * 4) + 3])
2589     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106033"></a>

## simde_mm_haddq_epu32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2598 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_haddq_epu32(simde__m128i a)
```

AST с фрагментами · строки 2598–2617

```
2599 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2600   Возвращает _mm_haddq_epu32(a)
2601   Ветка препроцессора — #else
2602     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2606     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2607       Записывает в r_.neon_u64 значение vpaddlq_u32(a_.neon_u32)
2608       Ветка препроцессора — #else
2609         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2610         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
2610         Фрагмент с неоднозначным синтаксисом — i++)
2611         Записывает в r_.u64[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.u32[(i * 2) ]) + HEDLEY_STATIC_CAST(uint64_t, a_.u32[(i * 2) + 1])
2615     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106034"></a>

## simde_mm_hsubw_epi8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2624 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_hsubw_epi8(simde__m128i a)
```

AST с фрагментами · строки 2624–2639

```
2625 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2626   Возвращает _mm_hsubw_epi8(a)
2627   Ветка препроцессора — #else
2628     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2632     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2633     Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
2633     Фрагмент с неоднозначным синтаксисом — i++)
2634     Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, a_.i8[i * 2]) - HEDLEY_STATIC_CAST(int16_t, a_.i8[(i * 2) + 1])
2637     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106035"></a>

## simde_mm_hsubd_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2646 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_hsubd_epi16(simde__m128i a)
```

AST с фрагментами · строки 2646–2662

```
2647 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2648   Возвращает _mm_hsubd_epi16(a)
2649   Ветка препроцессора — #else
2650     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2654     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2655     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
2655     Фрагмент с неоднозначным синтаксисом — i++)
2656     Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, a_.i16[(i * 2) ]) - HEDLEY_STATIC_CAST(int32_t, a_.i16[(i * 2) + 1])
2660     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106036"></a>

## simde_mm_hsubq_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2669 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_hsubq_epi32(simde__m128i a)
```

AST с фрагментами · строки 2669–2684

```
2670 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2671   Возвращает _mm_hsubq_epi32(a)
2672   Ветка препроцессора — #else
2673     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
2677     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2678     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
2678     Фрагмент с неоднозначным синтаксисом — i++)
2679     Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.i32[(i * 2) ]) - HEDLEY_STATIC_CAST(int64_t, a_.i32[(i * 2) + 1])
2682     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106037"></a>

## simde_mm_macc_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2691 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_macc_epi16(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 2691–2712

```
2692 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2693   Возвращает _mm_macc_epi16(a, b, c)
2694   Ветка препроцессора — #else
2695     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
2701     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2702       Записывает в r_.neon_i16 значение vmlaq_s16(c_.neon_i16, a_.neon_i16, b_.neon_i16)
2703       Ветка препроцессора — #else
2704         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2705         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
2705         Фрагмент с неоднозначным синтаксисом — i++)
2706         Записывает в r_.i16[i] значение (a_.i16[i] * b_.i16[i]) + c_.i16[i]
2710     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106038"></a>

## simde_mm_macc_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2719 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_macc_epi32(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 2719–2740

```
2720 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2721   Возвращает _mm_macc_epi32(a, b, c)
2722   Ветка препроцессора — #else
2723     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
2729     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
2730       Записывает в r_.neon_i32 значение vmlaq_s32(c_.neon_i32, a_.neon_i32, b_.neon_i32)
2731       Ветка препроцессора — #else
2732         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2733         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
2733         Фрагмент с неоднозначным синтаксисом — i++)
2734         Записывает в r_.i32[i] значение (a_.i32[i] * b_.i32[i]) + c_.i32[i]
2738     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106039"></a>

## simde_mm_maccd_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2747 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maccd_epi16(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 2747–2771

```
2748 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2749   Возвращает _mm_maccd_epi16(a, b, c)
2750   Ветка препроцессора — #else
2751     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
2757     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2758       Объявляет — int16x8_t even = vuzp1q_s16(a_.neon_i16, b_.neon_i16);
2759       Объявляет — int32x4_t a_even = vmovl_s16(vget_low_s16(even));
2760       Объявляет — int32x4_t b_even = vmovl_high_s16(even);
2761       Записывает в r_.neon_i32 значение vmlaq_s32(c_.neon_i32, a_even, b_even)
2762       Ветка препроцессора — #else
2763         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2764         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
2764         Фрагмент с неоднозначным синтаксисом — i++)
2765         Записывает в r_.i32[i] значение (HEDLEY_STATIC_CAST(int32_t, a_.i16[i * 2]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[i * 2])) + c_.i32[i]
2769     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106040"></a>

## simde_mm_macclo_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2778 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_macclo_epi32(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 2778–2800

```
2779 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2780   Возвращает _mm_macclo_epi32(a, b, c)
2781   Ветка препроцессора — #else
2782     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
2788     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2789       Объявляет — int32x4_t even = vuzp1q_s32(a_.neon_i32, b_.neon_i32);
2790       Записывает в r_.neon_i64 значение vaddq_s64(vmull_s32(vget_low_s32(even), vget_high_s32(even)), c_.neon_i64)
2791       Ветка препроцессора — #else
2792         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2793         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
2793         Фрагмент с неоднозначным синтаксисом — i++)
2794         Записывает в r_.i64[i] значение (HEDLEY_STATIC_CAST(int64_t, a_.i32[(i * 2) + 0]) * HEDLEY_STATIC_CAST(int64_t, b_.i32[(i * 2) + 0])) + c_.i64[i]
2798     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106041"></a>

## simde_mm_macchi_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2807 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_macchi_epi32(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 2807–2829

```
2808 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2809   Возвращает _mm_macchi_epi32(a, b, c)
2810   Ветка препроцессора — #else
2811     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
2817     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2818       Объявляет — int32x4_t even = vuzp2q_s32(a_.neon_i32, b_.neon_i32);
2819       Записывает в r_.neon_i64 значение vaddq_s64(vmull_s32(vget_low_s32(even), vget_high_s32(even)), c_.neon_i64)
2820       Ветка препроцессора — #else
2821         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2822         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
2822         Фрагмент с неоднозначным синтаксисом — i++)
2823         Записывает в r_.i64[i] значение (HEDLEY_STATIC_CAST(int64_t, a_.i32[(i * 2) + 1]) * HEDLEY_STATIC_CAST(int64_t, b_.i32[(i * 2) + 1])) + c_.i64[i]
2827     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106042"></a>

## simde_mm_maccs_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2836 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maccs_epi16(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 2836–2868

```
2837 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2838   Возвращает _mm_maccs_epi16(a, b, c)
2839   Ветка препроцессора — #else
2840     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
2846     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2847       Объявляет — int32x4_t c_lo = vmovl_s16(vget_low_s16(c_.neon_i16));
2848       Объявляет — int32x4_t c_hi = vmovl_high_s16(c_.neon_i16);
2849       Объявляет — int32x4_t lo = vmlal_s16(c_lo, vget_low_s16(a_.neon_i16), vget_low_s16(b_.neon_i16));
2850       Объявляет — int32x4_t hi = vmlal_high_s16(c_hi, a_.neon_i16, b_.neon_i16);
2851       Записывает в r_.neon_i16 значение vcombine_s16(vqmovn_s32(lo), vqmovn_s32(hi))
2852       Ветка препроцессора — #else
2853         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2854         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
2854         Фрагмент с неоднозначным синтаксисом — i++)
2855         Объявляет — int32_t tmp = HEDLEY_STATIC_CAST(int32_t, a_.i16[i]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[i]);
2856         Обновляет tmp операцией += с c_.i16[i]
2857         Если (tmp > INT16_MAX)
2858           Записывает в r_.i16[i] значение INT16_MAX
2859         Иначе
2859           Если (tmp < INT16_MIN)
2860             Записывает в r_.i16[i] значение INT16_MIN
2861           Иначе
2862             Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, tmp)
2866     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106043"></a>

## simde_mm_maccs_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2875 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maccs_epi32(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 2875–2907

```
2876 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2877   Возвращает _mm_maccs_epi32(a, b, c)
2878   Ветка препроцессора — #else
2879     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
2885     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2886       Объявляет — int64x2_t c_lo = vmovl_s32(vget_low_s32(c_.neon_i32));
2887       Объявляет — int64x2_t c_hi = vmovl_high_s32(c_.neon_i32);
2888       Объявляет — int64x2_t lo = vmlal_s32(c_lo, vget_low_s32(a_.neon_i32), vget_low_s32(b_.neon_i32));
2889       Объявляет — int64x2_t hi = vmlal_high_s32(c_hi, a_.neon_i32, b_.neon_i32);
2890       Записывает в r_.neon_i32 значение vcombine_s32(vqmovn_s64(lo), vqmovn_s64(hi))
2891       Ветка препроцессора — #else
2892         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2893         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
2893         Фрагмент с неоднозначным синтаксисом — i++)
2894         Объявляет — int64_t tmp = HEDLEY_STATIC_CAST(int64_t, a_.i32[i]) * HEDLEY_STATIC_CAST(int64_t, b_.i32[i]);
2895         Обновляет tmp операцией += с HEDLEY_STATIC_CAST(int64_t, c_.i32[i])
2896         Если (tmp > INT32_MAX)
2897           Записывает в r_.i32[i] значение INT32_MAX
2898         Иначе
2898           Если (tmp < INT32_MIN)
2899             Записывает в r_.i32[i] значение INT32_MIN
2900           Иначе
2901             Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, tmp)
2905     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106044"></a>

## simde_mm_maccsd_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2914 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maccsd_epi16(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 2914–2937

```
2915 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2916   Возвращает _mm_maccsd_epi16(a, b, c)
2917   Ветка препроцессора — #else
2918     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
2924     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
2925       Объявляет — int16x8_t even = vuzp1q_s16(a_.neon_i16, b_.neon_i16);
2926       Записывает в r_.neon_i32 значение vqaddq_s32(vmull_s16(vget_low_s16(even), vget_high_s16(even)), c_.neon_i32)
2927       Ветка препроцессора — #else
2928         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2929         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
2929         Фрагмент с неоднозначным синтаксисом — i++)
2930         Объявляет — int32_t prod = HEDLEY_STATIC_CAST(int32_t, a_.i16[i * 2]) * HEDLEY_STATIC_CAST(int32_t, b_.i16[i * 2]);
2931         Записывает в r_.i32[i] значение simde_math_adds_i32(prod, c_.i32[i])
2935     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106045"></a>

## simde_mm_maccslo_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2944 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maccslo_epi32(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 2944–2962

```
2945 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2946   Возвращает _mm_maccslo_epi32(a, b, c)
2947   Ветка препроцессора — #else
2948     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
2954     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2955     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
2955     Фрагмент с неоднозначным синтаксисом — i++)
2956     Объявляет — int64_t tmp = HEDLEY_STATIC_CAST(int64_t, a_.i32[(i * 2) + 0]) * HEDLEY_STATIC_CAST(int64_t, b_.i32[(i * 2) + 0]);
2957     Записывает в r_.i64[i] значение simde_math_adds_i64(tmp, c_.i64[i])
2960     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106046"></a>

## simde_mm_maccshi_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2969 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maccshi_epi32(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 2969–2987

```
2970 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2971   Возвращает _mm_maccshi_epi32(a, b, c)
2972   Ветка препроцессора — #else
2973     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
2979     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
2980     Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
2980     Фрагмент с неоднозначным синтаксисом — i++)
2981     Объявляет — int64_t tmp = HEDLEY_STATIC_CAST(int64_t, a_.i32[(i * 2) + 1]) * HEDLEY_STATIC_CAST(int64_t, b_.i32[(i * 2) + 1]);
2982     Записывает в r_.i64[i] значение simde_math_adds_i64(tmp, c_.i64[i])
2985     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106047"></a>

## simde_mm_maddd_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 2994 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maddd_epi16(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 2994–3014

```
2995 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
2996   Возвращает _mm_maddd_epi16(a, b, c)
2997   Ветка препроцессора — #else
2998     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
3004     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3005     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
3005     Фрагмент с неоднозначным синтаксисом — i++)
3006     Записывает в r_.i32[i] значение (a_.i16[(i * 2) + 0] * b_.i16[(i * 2) + 0]) + (a_.i16[(i * 2) + 1] * b_.i16[(i * 2) + 1])
3009     Обновляет r_.i32[i] операцией += с c_.i32[i]
3012     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106048"></a>

## simde_mm_maddsd_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3021 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_maddsd_epi16(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 3021–3044

```
3022 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3023   Возвращает _mm_maddsd_epi16(a, b, c)
3024   Ветка препроцессора — #else
3025     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
3031     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3032     Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
3032     Фрагмент с неоднозначным синтаксисом — i++)
3036     Записывает в r_.i32[i] значение (a_.i16[(i * 2) + 0] * b_.i16[(i * 2) + 0]) + (a_.i16[(i * 2) + 1] * b_.i16[(i * 2) + 1])
3039     Записывает в r_.i32[i] значение simde_math_adds_i32(r_.i32[i], c_.i32[i])
3042     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106049"></a>

## simde_mm_sha_epi8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3051 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_sha_epi8(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3051–3075

```
3052 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3053   Возвращает _mm_sha_epi8(a, b)
3054   Ветка препроцессора — #else
3055     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3060     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
3061       Записывает в r_.neon_i8 значение vshlq_s8(a_.neon_i8, b_.neon_i8)
3062       Ветка препроцессора — #else
3063         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3064         Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
3064         Фрагмент с неоднозначным синтаксисом — i++)
3065         Если (b_.i8[i] < 0)
3066           Записывает в r_.i8[i] значение HEDLEY_STATIC_CAST(int8_t, a_.i8[i] >> -b_.i8[i])
3067         Иначе
3068           Записывает в r_.i8[i] значение HEDLEY_STATIC_CAST(int8_t, a_.i8[i] << b_.i8[i])
3073     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106050"></a>

## simde_mm_sha_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3082 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_sha_epi16(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3082–3106

```
3083 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3084   Возвращает _mm_sha_epi16(a, b)
3085   Ветка препроцессора — #else
3086     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3091     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
3092       Записывает в r_.neon_i16 значение vshlq_s16(a_.neon_i16, b_.neon_i16)
3093       Ветка препроцессора — #else
3094         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3095         Операция — i < (sizeof(r_.i16) / sizeof(r_.i16[0]))
3095         Фрагмент с неоднозначным синтаксисом — i++)
3096         Если (b_.i16[i] < 0)
3097           Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, a_.i16[i] >> -b_.i16[i])
3098         Иначе
3099           Записывает в r_.i16[i] значение HEDLEY_STATIC_CAST(int16_t, a_.i16[i] << b_.i16[i])
3104     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106051"></a>

## simde_mm_sha_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3113 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_sha_epi32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3113–3137

```
3114 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3115   Возвращает _mm_sha_epi32(a, b)
3116   Ветка препроцессора — #else
3117     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3122     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
3123       Записывает в r_.neon_i32 значение vshlq_s32(a_.neon_i32, b_.neon_i32)
3124       Ветка препроцессора — #else
3125         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3126         Операция — i < (sizeof(r_.i32) / sizeof(r_.i32[0]))
3126         Фрагмент с неоднозначным синтаксисом — i++)
3127         Если (b_.i32[i] < 0)
3128           Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, a_.i32[i] >> -b_.i32[i])
3129         Иначе
3130           Записывает в r_.i32[i] значение HEDLEY_STATIC_CAST(int32_t, a_.i32[i] << b_.i32[i])
3135     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106052"></a>

## simde_mm_sha_epi64

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3144 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_sha_epi64(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3144–3168

```
3145 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3146   Возвращает _mm_sha_epi64(a, b)
3147   Ветка препроцессора — #else
3148     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3153     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
3154       Записывает в r_.neon_i64 значение vshlq_s64(a_.neon_i64, b_.neon_i64)
3155       Ветка препроцессора — #else
3156         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3157         Операция — i < (sizeof(r_.i64) / sizeof(r_.i64[0]))
3157         Фрагмент с неоднозначным синтаксисом — i++)
3158         Если (b_.i64[i] < 0)
3159           Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.i64[i] >> -b_.i64[i])
3160         Иначе
3161           Записывает в r_.i64[i] значение HEDLEY_STATIC_CAST(int64_t, a_.i64[i] << b_.i64[i])
3166     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106053"></a>

## simde_mm_shl_epi8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_shl_epi8(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3175–3203

```
3176 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3177   Возвращает _mm_shl_epi8(a, b)
3178   Ветка препроцессора — #else
3179     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3184     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
3185       Записывает в r_.neon_u8 значение vshlq_u8(a_.neon_u8, b_.neon_i8)
3186       Ветка препроцессора — #else
3187         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3188         Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
3188         Фрагмент с неоднозначным синтаксисом — i++)
3189         Если (HEDLEY_UNLIKELY(b_.i8[i] < -7 || b_.i8[i] > 7))
3190           Записывает в r_.u8[i] значение 0
3191         Иначе
3192           Если (b_.i8[i] < 0)
3193             Записывает в r_.u8[i] значение HEDLEY_STATIC_CAST(uint8_t, a_.u8[i] >> -b_.i8[i])
3194           Иначе
3195             Записывает в r_.u8[i] значение HEDLEY_STATIC_CAST(uint8_t, a_.u8[i] << b_.i8[i])
3201     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106054"></a>

## simde_mm_shl_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3210 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_shl_epi16(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3210–3238

```
3211 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3212   Возвращает _mm_shl_epi16(a, b)
3213   Ветка препроцессора — #else
3214     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3219     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
3220       Записывает в r_.neon_u16 значение vshlq_u16(a_.neon_u16, b_.neon_i16)
3221       Ветка препроцессора — #else
3222         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3223         Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
3223         Фрагмент с неоднозначным синтаксисом — i++)
3224         Если (HEDLEY_UNLIKELY(b_.i16[i] < -15 || b_.i16[i] > 15))
3225           Записывает в r_.u16[i] значение 0
3226         Иначе
3227           Если (b_.i16[i] < 0)
3228             Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.u16[i] >> -b_.i16[i])
3229           Иначе
3230             Записывает в r_.u16[i] значение HEDLEY_STATIC_CAST(uint16_t, a_.u16[i] << b_.i16[i])
3236     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106055"></a>

## simde_mm_shl_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_shl_epi32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3245–3273

```
3246 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3247   Возвращает _mm_shl_epi32(a, b)
3248   Ветка препроцессора — #else
3249     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3254     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
3255       Записывает в r_.neon_u32 значение vshlq_u32(a_.neon_u32, b_.neon_i32)
3256       Ветка препроцессора — #else
3257         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3258         Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
3258         Фрагмент с неоднозначным синтаксисом — i++)
3259         Если (HEDLEY_UNLIKELY(b_.i32[i] < -31 || b_.i32[i] > 31))
3260           Записывает в r_.u32[i] значение 0
3261         Иначе
3262           Если (b_.i32[i] < 0)
3263             Записывает в r_.u32[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.u32[i] >> -b_.i32[i])
3264           Иначе
3265             Записывает в r_.u32[i] значение HEDLEY_STATIC_CAST(uint32_t, a_.u32[i] << b_.i32[i])
3271     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106056"></a>

## simde_mm_shl_epi64

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_shl_epi64(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3280–3308

```
3281 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3282   Возвращает _mm_shl_epi64(a, b)
3283   Ветка препроцессора — #else
3284     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3289     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
3290       Записывает в r_.neon_u64 значение vshlq_u64(a_.neon_u64, b_.neon_i64)
3291       Ветка препроцессора — #else
3292         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3293         Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
3293         Фрагмент с неоднозначным синтаксисом — i++)
3294         Если (HEDLEY_UNLIKELY(b_.i64[i] < -63 || b_.i64[i] > 63))
3295           Записывает в r_.u64[i] значение 0
3296         Иначе
3297           Если (b_.i64[i] < 0)
3298             Записывает в r_.u64[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.u64[i] >> -b_.i64[i])
3299           Иначе
3300             Записывает в r_.u64[i] значение HEDLEY_STATIC_CAST(uint64_t, a_.u64[i] << b_.i64[i])
3306     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106057"></a>

## simde_mm_rot_epi8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3315 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_rot_epi8(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3315–3333

```
3316 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3317   Возвращает _mm_rot_epi8(a, b)
3318   Ветка препроцессора — #else
3319     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3324     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3325     Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
3325     Фрагмент с неоднозначным синтаксисом — i++)
3326     Записывает в r_.u8[i] значение (b_.i8[i] < 0) ? HEDLEY_STATIC_CAST(uint8_t, ((a_.u8[i] >> -b_.i8[i]) | (a_.u8[i] << ( b_.i8[i] & 7)))) : HEDLEY_STATIC_CAST(uint8_t, ((a_.u8[i] << b_.i8[i]) | (a_.u8[i] >> (-b_.i8[i] & 7))))
3331     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106058"></a>

## simde_mm_rot_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3340 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_rot_epi16(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3340–3358

```
3341 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3342   Возвращает _mm_rot_epi16(a, b)
3343   Ветка препроцессора — #else
3344     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3349     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3350     Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
3350     Фрагмент с неоднозначным синтаксисом — i++)
3351     Записывает в r_.u16[i] значение (b_.i16[i] < 0) ? HEDLEY_STATIC_CAST(uint16_t, ((a_.u16[i] >> -b_.i16[i]) | (a_.u16[i] << ( b_.i16[i] & 15)))) : HEDLEY_STATIC_CAST(uint16_t, ((a_.u16[i] << b_.i16[i]) | (a_.u16[i] >> (-b_.i16[i] & 15))))
3356     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106059"></a>

## simde_mm_rot_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3365 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_rot_epi32(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3365–3383

```
3366 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3367   Возвращает _mm_rot_epi32(a, b)
3368   Ветка препроцессора — #else
3369     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3374     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3375     Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
3375     Фрагмент с неоднозначным синтаксисом — i++)
3376     Записывает в r_.u32[i] значение (b_.i32[i] < 0) ? HEDLEY_STATIC_CAST(uint32_t, ((a_.u32[i] >> -b_.i32[i]) | (a_.u32[i] << ( b_.i32[i] & 31)))) : HEDLEY_STATIC_CAST(uint32_t, ((a_.u32[i] << b_.i32[i]) | (a_.u32[i] >> (-b_.i32[i] & 31))))
3381     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106060"></a>

## simde_mm_rot_epi64

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3390 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_rot_epi64(simde__m128i a,simde__m128i b)
```

AST с фрагментами · строки 3390–3408

```
3391 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3392   Возвращает _mm_rot_epi64(a, b)
3393   Ветка препроцессора — #else
3394     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b);
3399     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3400     Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
3400     Фрагмент с неоднозначным синтаксисом — i++)
3401     Записывает в r_.u64[i] значение (b_.i64[i] < 0) ? HEDLEY_STATIC_CAST(uint64_t, ((a_.u64[i] >> -b_.i64[i]) | (a_.u64[i] << ( b_.i64[i] & 63)))) : HEDLEY_STATIC_CAST(uint64_t, ((a_.u64[i] << b_.i64[i]) | (a_.u64[i] >> (-b_.i64[i] & 63))))
3406     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106061"></a>

## simde_mm_roti_epi8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3415 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_roti_epi8(simde__m128i a,const int count)
```

AST с фрагментами · строки 3415–3428

```
3416 Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
3420 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3421 Операция — i < (sizeof(r_.u8) / sizeof(r_.u8[0]))
3421 Фрагмент с неоднозначным синтаксисом — i++)
3422 Записывает в r_.u8[i] значение (count < 0) ? HEDLEY_STATIC_CAST(uint8_t, ((a_.u8[i] >> -count) | (a_.u8[i] << ( count & 7)))) : HEDLEY_STATIC_CAST(uint8_t, ((a_.u8[i] << count) | (a_.u8[i] >> (-count & 7))))
3427 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106062"></a>

## simde_mm_roti_epi16

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3438 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_roti_epi16(simde__m128i a,const int count)
```

AST с фрагментами · строки 3438–3451

```
3439 Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
3443 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3444 Операция — i < (sizeof(r_.u16) / sizeof(r_.u16[0]))
3444 Фрагмент с неоднозначным синтаксисом — i++)
3445 Записывает в r_.u16[i] значение (count < 0) ? HEDLEY_STATIC_CAST(uint16_t, ((a_.u16[i] >> -count) | (a_.u16[i] << ( count & 15)))) : HEDLEY_STATIC_CAST(uint16_t, ((a_.u16[i] << count) | (a_.u16[i] >> (-count & 15))))
3450 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106063"></a>

## simde_mm_roti_epi32

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3461 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_roti_epi32(simde__m128i a,const int count)
```

AST с фрагментами · строки 3461–3474

```
3462 Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
3466 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3467 Операция — i < (sizeof(r_.u32) / sizeof(r_.u32[0]))
3467 Фрагмент с неоднозначным синтаксисом — i++)
3468 Записывает в r_.u32[i] значение (count < 0) ? HEDLEY_STATIC_CAST(uint32_t, ((a_.u32[i] >> -count) | (a_.u32[i] << ( count & 31)))) : HEDLEY_STATIC_CAST(uint32_t, ((a_.u32[i] << count) | (a_.u32[i] >> (-count & 31))))
3473 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106064"></a>

## simde_mm_roti_epi64

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3484 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_roti_epi64(simde__m128i a,const int count)
```

AST с фрагментами · строки 3484–3497

```
3485 Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a);
3489 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3490 Операция — i < (sizeof(r_.u64) / sizeof(r_.u64[0]))
3490 Фрагмент с неоднозначным синтаксисом — i++)
3491 Записывает в r_.u64[i] значение (count < 0) ? HEDLEY_STATIC_CAST(uint64_t, ((a_.u64[i] >> -count) | (a_.u64[i] << ( count & 63)))) : HEDLEY_STATIC_CAST(uint64_t, ((a_.u64[i] << count) | (a_.u64[i] >> (-count & 63))))
3496 Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106065"></a>

## simde_mm_perm_epi8

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3507 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128i simde_mm_perm_epi8(simde__m128i a,simde__m128i b,simde__m128i c)
```

AST с фрагментами · строки 3507–3542

```
3508 Ветка препроцессора — #if defined(SIMDE_X86_XOP_NATIVE)
3509   Возвращает _mm_perm_epi8(a, b, c)
3510   Ветка препроцессора — #else
3511     Объявляет — simde__m128i_private r_, a_ = simde__m128i_to_private(a), b_ = simde__m128i_to_private(b), c_ = simde__m128i_to_private(c);
3517     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3518     Операция — i < (sizeof(r_.i8) / sizeof(r_.i8[0]))
3518     Фрагмент с неоднозначным синтаксисом — i++)
3519     Объявляет — int8_t src = (c_.u8[i] & 0x10) ? b_.i8[c_.u8[i] & 0xf] : a_.i8[c_.u8[i] & 0xf];
3521     Выбор ветви — switch (c_.u8[i] & 0xc0)
3522       Ветка 0x40
3523       Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_bitreverse8) && !defined(HEDLEY_IBM_VERSION)
3524         Записывает в src значение HEDLEY_STATIC_CAST(int8_t, __builtin_bitreverse8(HEDLEY_STATIC_CAST(uint8_t, src)))
3525         Ветка препроцессора — #else
3526           Записывает в src значение HEDLEY_STATIC_CAST(int8_t, ((HEDLEY_STATIC_CAST(uint8_t, src) * UINT64_C(0x80200802)) & UINT64_C(0x0884422110)) * UINT64_C(0x0101010101) >> 32)
3528       Выходит из ближайшего цикла или switch — break;
3529       Ветка 0x80
3530         Записывает в src значение 0
3531         Выходит из ближайшего цикла или switch — break;
3532       Ветка 0xc0
3533         Обновляет src операцией >>= с 7
3534         Выходит из ближайшего цикла или switch — break;
3537     Записывает в r_.i8[i] значение (c_.u8[i] & 0x20) ? ~src : src
3540     Возвращает simde__m128i_from_private(r_)
```

<a id="sym-2106066"></a>

## simde_mm_permute2_ps

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3549 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128 simde_mm_permute2_ps(simde__m128 a,simde__m128 b,simde__m128i c,const int imm8)
```

AST с фрагментами · строки 3549–3575

```
3550 Объявляет — simde__m128_private r_, a_ = simde__m128_to_private(a), b_ = simde__m128_to_private(b);
3554 Объявляет — simde__m128i_private c_ = simde__m128i_to_private(c);
3556 Объявляет — const int m2z = imm8 & 0x03;
3558 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3559 Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
3559 Фрагмент с неоднозначным синтаксисом — i++)
3560 Объявляет — const int sel = c_.i32[i] & 0x07;
3561 Объявляет — const int m = c_.i32[i] & 0x08;
3563 Выбор ветви — switch (m | m2z)
3564   Ветка 0xa
3565   Ветка 0x3
3566     Записывает в r_.i32[i] значение 0
3567     Выходит из ближайшего цикла или switch — break;
3568   Ветка default
3569     Записывает в r_.i32[i] значение (sel > 3) ? b_.i32[sel - 4] : a_.i32[sel]
3570     Выходит из ближайшего цикла или switch — break;
3574 Возвращает simde__m128_from_private(r_)
```

<a id="sym-2106067"></a>

## simde_mm_permute2_pd

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3593 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m128d simde_mm_permute2_pd(simde__m128d a,simde__m128d b,simde__m128i c,const int imm8)
```

AST с фрагментами · строки 3593–3619

```
3594 Объявляет — simde__m128d_private r_, a_ = simde__m128d_to_private(a), b_ = simde__m128d_to_private(b);
3598 Объявляет — simde__m128i_private c_ = simde__m128i_to_private(c);
3600 Объявляет — const int m2z = imm8 & 0x03;
3602 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3603 Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
3603 Фрагмент с неоднозначным синтаксисом — i++)
3604 Объявляет — const int sel = (c_.i64[i] & 0x06) >> 1;
3605 Объявляет — const int m = c_.i64[i] & 0x08;
3607 Выбор ветви — switch (m | m2z)
3608   Ветка 0x0a
3609   Ветка 0x03
3610     Записывает в r_.i64[i] значение 0
3611     Выходит из ближайшего цикла или switch — break;
3612   Ветка default
3613     Записывает в r_.i64[i] значение (sel > 1) ? b_.i64[sel - 2] : a_.i64[sel]
3614     Выходит из ближайшего цикла или switch — break;
3618 Возвращает simde__m128d_from_private(r_)
```

<a id="sym-2106068"></a>

## simde_mm256_permute2_ps

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3638 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256 simde_mm256_permute2_ps(simde__m256 a,simde__m256 b,simde__m256i c,const int imm8)
```

AST с фрагментами · строки 3638–3670

```
3639 Объявляет — simde__m256_private r_, a_ = simde__m256_to_private(a), b_ = simde__m256_to_private(b);
3643 Объявляет — simde__m256i_private c_ = simde__m256i_to_private(c);
3645 Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
3646   Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128) / sizeof(r_.m128[0])) ; i++)
3647     Записывает в r_.m128[i] значение simde_mm_permute2_ps(a_.m128[i], b_.m128[i], c_.m128i[i], imm8)
3649   Ветка препроцессора — #else
3650     Объявляет — const int m2z = imm8 & 0x03;
3652     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3653     Операция — i < (sizeof(r_.f32) / sizeof(r_.f32[0]))
3653     Фрагмент с неоднозначным синтаксисом — i++)
3654     Объявляет — const int sel = c_.i32[i] & 0x07;
3655     Объявляет — const int m = c_.i32[i] & 0x08;
3657     Выбор ветви — switch (m | m2z)
3658       Ветка 0xa
3659       Ветка 0x3
3660         Записывает в r_.i32[i] значение 0
3661         Выходит из ближайшего цикла или switch — break;
3662       Ветка default
3663         Записывает в r_.i32[i] значение (sel > 3) ? b_.i32[sel + (HEDLEY_STATIC_CAST(int, i) & 4) - 4] : a_.i32[sel + (HEDLEY_STATIC_CAST(int, i) & 4)]
3664         Выходит из ближайшего цикла или switch — break;
3669 Возвращает simde__m256_from_private(r_)
```

<a id="sym-2106069"></a>

## simde_mm256_permute2_pd

Source/ThirdParty/simde/include/simde/x86/xop.h, строка 3689 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde__m256d simde_mm256_permute2_pd(simde__m256d a,simde__m256d b,simde__m256i c,const int imm8)
```

AST с фрагментами · строки 3689–3721

```
3690 Объявляет — simde__m256d_private r_, a_ = simde__m256d_to_private(a), b_ = simde__m256d_to_private(b);
3694 Объявляет — simde__m256i_private c_ = simde__m256i_to_private(c);
3696 Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE_LE(128)
3697   Цикл — for (size_t i = 0 ; i < (sizeof(r_.m128d) / sizeof(r_.m128d[0])) ; i++)
3698     Записывает в r_.m128d[i] значение simde_mm_permute2_pd(a_.m128d[i], b_.m128d[i], c_.m128i[i], imm8)
3700   Ветка препроцессора — #else
3701     Объявляет — const int m2z = imm8 & 0x03;
3703     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
3704     Операция — i < (sizeof(r_.f64) / sizeof(r_.f64[0]))
3704     Фрагмент с неоднозначным синтаксисом — i++)
3705     Объявляет — const int sel = (c_.i64[i] & 0x06) >> 1;
3706     Объявляет — const int m = c_.i64[i] & 0x08;
3708     Выбор ветви — switch (m | m2z)
3709       Ветка 0x0a
3710       Ветка 0x03
3711         Записывает в r_.i64[i] значение 0
3712         Выходит из ближайшего цикла или switch — break;
3713       Ветка default
3714         Записывает в r_.i64[i] значение (sel > 1) ? b_.i64[sel + (HEDLEY_STATIC_CAST(int, i) & 2) - 2] : a_.i64[sel + (HEDLEY_STATIC_CAST(int, i) & 2)]
3715         Выходит из ближайшего цикла или switch — break;
3720 Возвращает simde__m256d_from_private(r_)
```

<a id="sym-2106070"></a>

## stbir_resize_uint8_srgb

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 472 · prototype

```
STBIRDEF unsigned char * stbir_resize_uint8_srgb(const unsigned char * input_pixels,int input_w,int input_h,int input_stride_in_bytes,unsigned char * output_pixels,int output_w,int output_h,int output_stride_in_bytes,stbir_pixel_layout pixel_type)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106216)

<a id="sym-2106071"></a>

## stbir_resize_uint8_linear

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 476 · prototype

```
STBIRDEF unsigned char * stbir_resize_uint8_linear(const unsigned char * input_pixels,int input_w,int input_h,int input_stride_in_bytes,unsigned char * output_pixels,int output_w,int output_h,int output_stride_in_bytes,stbir_pixel_layout pixel_type)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106215)

<a id="sym-2106072"></a>

## stbir_resize_float_linear

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 480 · prototype

```
STBIRDEF float * stbir_resize_float_linear(const float * input_pixels,int input_w,int input_h,int input_stride_in_bytes,float * output_pixels,int output_w,int output_h,int output_stride_in_bytes,stbir_pixel_layout pixel_type)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106217)

<a id="sym-2106073"></a>

## stbir_resize

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 526 · prototype

```
STBIRDEF void * stbir_resize(const void * input_pixels,int input_w,int input_h,int input_stride_in_bytes,void * output_pixels,int output_w,int output_h,int output_stride_in_bytes,stbir_pixel_layout pixel_layout,stbir_datatype data_type,stbir_edge edge,stbir_filter filter)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106218)

Комментарий исходника

```
medium api
```

<a id="sym-2106074"></a>

## stbir_resize_init

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 606 · prototype

```
STBIRDEF void stbir_resize_init(STBIR_RESIZE * resize,const void * input_pixels,int input_w,int input_h,int input_stride_in_bytes,void * output_pixels,int output_w,int output_h,int output_stride_in_bytes,stbir_pixel_layout pixel_layout,stbir_datatype data_type)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106195)

Комментарий исходника

```
First off, you must ALWAYS call stbir_resize_init on your resize structure before any of the other calls!
```

<a id="sym-2106075"></a>

## stbir_set_datatypes

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 615 · prototype

```
STBIRDEF void stbir_set_datatypes(STBIR_RESIZE * resize,stbir_datatype input_type,stbir_datatype output_type)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106196)

<a id="sym-2106076"></a>

## stbir_set_pixel_callbacks

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 616 · prototype

```
STBIRDEF void stbir_set_pixel_callbacks(STBIR_RESIZE * resize,stbir_input_callback * input_cb,stbir_output_callback * output_cb)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106197)

<a id="sym-2106077"></a>

## stbir_set_user_data

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 617 · prototype

```
STBIRDEF void stbir_set_user_data(STBIR_RESIZE * resize,void * user_data)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106198)

<a id="sym-2106078"></a>

## stbir_set_buffer_ptrs

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 618 · prototype

```
STBIRDEF void stbir_set_buffer_ptrs(STBIR_RESIZE * resize,const void * input_pixels,int input_stride_in_bytes,void * output_pixels,int output_stride_in_bytes)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106199)

<a id="sym-2106079"></a>

## stbir_set_pixel_layouts

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 627 · prototype

```
STBIRDEF int stbir_set_pixel_layouts(STBIR_RESIZE * resize,stbir_pixel_layout input_pixel_layout,stbir_pixel_layout output_pixel_layout)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106203)

<a id="sym-2106080"></a>

## stbir_set_edgemodes

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 628 · prototype

```
STBIRDEF int stbir_set_edgemodes(STBIR_RESIZE * resize,stbir_edge horizontal_edge,stbir_edge vertical_edge)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106200)

<a id="sym-2106081"></a>

## stbir_set_filters

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 630 · prototype

```
STBIRDEF int stbir_set_filters(STBIR_RESIZE * resize,stbir_filter horizontal_filter,stbir_filter vertical_filter)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106201)

<a id="sym-2106082"></a>

## stbir_set_filter_callbacks

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 631 · prototype

```
STBIRDEF int stbir_set_filter_callbacks(STBIR_RESIZE * resize,stbir__kernel_callback * horizontal_filter,stbir__support_callback * horizontal_support,stbir__kernel_callback * vertical_filter,stbir__support_callback * vertical_support)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106202)

<a id="sym-2106083"></a>

## stbir_set_pixel_subrect

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 633 · prototype

```
STBIRDEF int stbir_set_pixel_subrect(STBIR_RESIZE * resize,int subx,int suby,int subw,int subh)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106207)

<a id="sym-2106084"></a>

## stbir_set_input_subrect

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 634 · prototype

```
STBIRDEF int stbir_set_input_subrect(STBIR_RESIZE * resize,double s0,double t0,double s1,double t1)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106205)

<a id="sym-2106085"></a>

## stbir_set_output_pixel_subrect

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 635 · prototype

```
STBIRDEF int stbir_set_output_pixel_subrect(STBIR_RESIZE * resize,int subx,int suby,int subw,int subh)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106206)

<a id="sym-2106086"></a>

## stbir_set_non_pm_alpha_speed_over_quality

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 641 · prototype

```
STBIRDEF int stbir_set_non_pm_alpha_speed_over_quality(STBIR_RESIZE * resize,int non_pma_alpha_speed_over_quality)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106204)

Комментарий исходника

```
when inputting AND outputting non-premultiplied alpha pixels, we use a slower but higher quality technique
that fills the zero alpha pixel's RGB values with something plausible.  If you don't care about areas of
zero alpha, you can call this function to get about a 25% speed improvement for STBIR_RGBA to STBIR_RGBA
types of resizes.
```

<a id="sym-2106087"></a>

## stbir_build_samplers

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 653 · prototype

```
STBIRDEF int stbir_build_samplers(STBIR_RESIZE * resize)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106211)

Комментарий исходника

```
This builds the samplers and does one allocation
```

<a id="sym-2106088"></a>

## stbir_free_samplers

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 656 · prototype

```
STBIRDEF void stbir_free_samplers(STBIR_RESIZE * resize)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106209)

Комментарий исходника

```
You MUST call this, if you call stbir_build_samplers or stbir_build_samplers_with_splits
```

<a id="sym-2106089"></a>

## stbir_resize_extended

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 661 · prototype

```
STBIRDEF int stbir_resize_extended(STBIR_RESIZE * resize)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106212)

Комментарий исходника

```
And this is the main function to perform the resize synchronously on one thread.
```

<a id="sym-2106090"></a>

## stbir_build_samplers_with_splits

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 676 · prototype

```
STBIRDEF int stbir_build_samplers_with_splits(STBIR_RESIZE * resize,int try_splits)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106210)

<a id="sym-2106091"></a>

## stbir_resize_extended_split

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 689 · prototype

```
STBIRDEF int stbir_resize_extended_split(STBIR_RESIZE * resize,int split_start,int split_count)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106213)

<a id="sym-2106092"></a>

## stbir_resize_build_profile_info

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 767 · prototype

```
STBIRDEF void stbir_resize_build_profile_info(STBIR_PROFILE_INFO * out_info,STBIR_RESIZE const * resize)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106219)

Комментарий исходника

```
use after calling stbir_resize_extended (or stbir_build_samplers or stbir_build_samplers_with_splits)
```

<a id="sym-2106093"></a>

## stbir_resize_extended_profile_info

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 770 · prototype

```
STBIRDEF void stbir_resize_extended_profile_info(STBIR_PROFILE_INFO * out_info,STBIR_RESIZE const * resize)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106221)

Комментарий исходника

```
use after calling stbir_resize_extended
```

<a id="sym-2106094"></a>

## stbir_resize_split_profile_info

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 773 · prototype

```
STBIRDEF void stbir_resize_split_profile_info(STBIR_PROFILE_INFO * out_info,STBIR_RESIZE const * resize,int split_start,int split_num)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106220)

Комментарий исходника

```
use after calling stbir_resize_extended_split
```

<a id="sym-2106095"></a>

## stbir__min

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 1077 · function

```
stbir__inline int stbir__min(int a,int b)
```

AST · строки 1077–1080

```
1079 Возвращает a < b ? a : b
```

<a id="sym-2106096"></a>

## stbir__max

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 1082 · function

```
stbir__inline int stbir__max(int a,int b)
```

AST · строки 1082–1085

```
1084 Возвращает a > b ? a : b
```

<a id="sym-2106097"></a>

## stbir__linear_to_srgb_uchar

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 1138 · function

```
stbir__inline stbir_uint8 stbir__linear_to_srgb_uchar(float in)
```

AST · строки 1138–1162

```
1140 Объявляет — static const stbir__FP32 almostone = { 0x3f7fffff };
1141 Объявляет — static const stbir__FP32 minval = { (127-13) << 23 };
1142 Объявляет — stbir_uint32 tab,bias,scale,t;
1143 Объявляет — stbir__FP32 f;
1148 Если (!(in > minval.f))
1149   Возвращает 0
1150 Если (in > almostone.f)
1151   Возвращает 255
1154 Записывает в f.f значение in
1155 Записывает в tab значение fp32_to_srgb8_tab4[(f.u - minval.u) >> 20]
1156 Записывает в bias значение (tab >> 16) << 9
1157 Записывает в scale значение tab & 0xffff
1160 Записывает в t значение (f.u >> 12) & 0xff
1161 Возвращает (unsigned char) ((bias + scale*t) >> 16)
```

<a id="sym-2106098"></a>

## stbir_simd_floorf

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 1679 · function

```
stbir__inline float stbir_simd_floorf(float x)
```

AST · строки 1679–1690

```
1681 Ветка препроцессора — #if defined(STBIR_AVX) || defined(__SSE4_1__) || defined(STBIR_SSE41)
1682   Объявляет — __m128 t = _mm_set_ss(x);
1683   Возвращает _mm_cvtss_f32( _mm_floor_ss(t, t) )
1684   Ветка препроцессора — #else
1685     Объявляет — __m128 f = _mm_set_ss(x);
1686     Объявляет — __m128 t = _mm_cvtepi32_ps(_mm_cvttps_epi32(f));
1687     Объявляет — __m128 r = _mm_add_ss(t, _mm_and_ps(_mm_cmplt_ss(f, t), _mm_set_ss(-1.0f)));
1688     Возвращает _mm_cvtss_f32(r)
```

<a id="sym-2106099"></a>

## stbir_simd_ceilf

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 1696 · function

```
stbir__inline float stbir_simd_ceilf(float x)
```

AST · строки 1696–1707

```
1698 Ветка препроцессора — #if defined(STBIR_AVX) || defined(__SSE4_1__) || defined(STBIR_SSE41)
1699   Объявляет — __m128 t = _mm_set_ss(x);
1700   Возвращает _mm_cvtss_f32( _mm_ceil_ss(t, t) )
1701   Ветка препроцессора — #else
1702     Объявляет — __m128 f = _mm_set_ss(x);
1703     Объявляет — __m128 t = _mm_cvtepi32_ps(_mm_cvttps_epi32(f));
1704     Объявляет — __m128 r = _mm_add_ss(t, _mm_and_ps(_mm_cmplt_ss(t, f), _mm_set_ss(1.0f)));
1705     Возвращает _mm_cvtss_f32(r)
```

<a id="sym-2106100"></a>

## stbir_make16x2

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 1821 · function

```
stbir__inline uint8x16x2_t stbir_make16x2(float32x4_t rega,float32x4_t regb)
```

AST · строки 1821–1825

```
1823 Объявляет — uint8x16x2_t r = { vreinterpretq_u8_f32(rega), vreinterpretq_u8_f32(regb) };
1824 Возвращает r
```

<a id="sym-2106101"></a>

## stbir_make8x2

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 1849 · function

```
stbir__inline uint8x8x2_t stbir_make8x2(float32x4_t reg)
```

AST · строки 1849–1853

```
1851 Объявляет — uint8x8x2_t r = { { vget_low_u8(vreinterpretq_u8_f32(reg)), vget_high_u8(vreinterpretq_u8_f32(reg)) } };
1852 Возвращает r
```

<a id="sym-2106102"></a>

## stbir_simd_floorf

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 1940 · function

```
stbir__inline float stbir_simd_floorf(float x)
```

AST · строки 1940–1952

```
1942 Ветка препроцессора — #if defined( _M_ARM64 ) || defined( __aarch64__ ) || defined( __arm64__ )
1943   Возвращает vget_lane_f32( vrndm_f32( vdup_n_f32(x) ), 0)
1944   Ветка препроцессора — #else
1945     Объявляет — float32x2_t f = vdup_n_f32(x);
1946     Объявляет — float32x2_t t = vcvt_f32_s32(vcvt_s32_f32(f));
1947     Объявляет — uint32x2_t a = vclt_f32(f, t);
1948     Объявляет — uint32x2_t b = vreinterpret_u32_f32(vdup_n_f32(-1.0f));
1949     Объявляет — float32x2_t r = vadd_f32(t, vreinterpret_f32_u32(vand_u32(a, b)));
1950     Возвращает vget_lane_f32(r, 0)
```

<a id="sym-2106103"></a>

## stbir_simd_ceilf

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 1958 · function

```
stbir__inline float stbir_simd_ceilf(float x)
```

AST · строки 1958–1970

```
1960 Ветка препроцессора — #if defined( _M_ARM64 ) || defined( __aarch64__ ) || defined( __arm64__ )
1961   Возвращает vget_lane_f32( vrndp_f32( vdup_n_f32(x) ), 0)
1962   Ветка препроцессора — #else
1963     Объявляет — float32x2_t f = vdup_n_f32(x);
1964     Объявляет — float32x2_t t = vcvt_f32_s32(vcvt_s32_f32(f));
1965     Объявляет — uint32x2_t a = vclt_f32(t, f);
1966     Объявляет — uint32x2_t b = vreinterpret_u32_f32(vdup_n_f32(1.0f));
1967     Объявляет — float32x2_t r = vadd_f32(t, vreinterpret_f32_u32(vand_u32(a, b)));
1968     Возвращает vget_lane_f32(r, 0)
```

<a id="sym-2106104"></a>

## stbir_simd_floorf

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2130 · function

```
stbir__inline float stbir_simd_floorf(float x)
```

AST · строки 2130–2133

```
2132 Возвращает wasm_f32x4_extract_lane( wasm_f32x4_floor( wasm_f32x4_splat(x) ), 0)
```

<a id="sym-2106105"></a>

## stbir_simd_ceilf

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2139 · function

```
stbir__inline float stbir_simd_ceilf(float x)
```

AST · строки 2139–2142

```
2141 Возвращает wasm_f32x4_extract_lane( wasm_f32x4_ceil( wasm_f32x4_splat(x) ), 0)
```

<a id="sym-2106106"></a>

## stbir__half_to_float

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2237 · function

```
stbir__inline float stbir__half_to_float(stbir__FP16 h)
```

AST · строки 2237–2249

```
2239 Объявляет — static const stbir__FP32 magic = { (254 - 15) << 23 };
2240 Объявляет — static const stbir__FP32 was_infnan = { (127 + 16) << 23 };
2241 Объявляет — stbir__FP32 o;
2243 Записывает в o.u значение (h.u & 0x7fff) << 13
2244 Обновляет o.f операцией *= с magic.f
2245 Если (o.f >= was_infnan.f)
2246   Обновляет o.u операцией |= с 255 << 23
2247 Обновляет o.u операцией |= с (h.u & 0x8000) << 16
2248 Возвращает o.f
```

<a id="sym-2106107"></a>

## stbir__float_to_half

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2251 · function

```
stbir__inline stbir__FP16 stbir__float_to_half(float val)
```

AST · строки 2251–2292

```
2253 Объявляет — stbir__FP32 f32infty = { 255 << 23 };
2254 Объявляет — stbir__FP32 f16max = { (127 + 16) << 23 };
2255 Объявляет — stbir__FP32 denorm_magic = { ((127 - 15) + (23 - 10) + 1) << 23 };
2256 Объявляет — unsigned int sign_mask = 0x80000000u;
2257 Объявляет — stbir__FP16 o = { 0 };
2258 Объявляет — stbir__FP32 f;
2259 Объявляет — unsigned int sign;
2261 Записывает в f.f значение val
2262 Записывает в sign значение f.u & sign_mask
2263 Обновляет f.u операцией ^= с sign
2265 Если (f.u >= f16max.u)
2266   Записывает в o.u значение (f.u > f32infty.u) ? 0x7e00 : 0x7c00
2267 Иначе
2269   Если (f.u < (113 << 23))
2274     Обновляет f.f операцией += с denorm_magic.f
2276     Записывает в o.u значение (unsigned short) ( f.u - denorm_magic.u )
2278   Иначе
2280     Объявляет — unsigned int mant_odd = (f.u >> 13) & 1;
2282     Записывает в f.u значение f.u + ((15u - 127) << 23) + 0xfff
2284     Обновляет f.u операцией += с mant_odd
2286     Записывает в o.u значение (unsigned short) ( f.u >> 13 )
2290 Обновляет o.u операцией |= с sign >> 16
2291 Возвращает o
```

<a id="sym-2106108"></a>

## stbir__half_to_float_SIMD

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2301 · function

```
stbir__inline void stbir__half_to_float_SIMD(float * output,stbir__FP16 const * input)
```

AST · строки 2301–2304

```
2303 Вызывает _mm256_storeu_ps( (float*)output, _mm256_cvtph_ps( _mm_loadu_si128( (__m128i const* )input ) ) )
```

<a id="sym-2106109"></a>

## stbir__float_to_half_SIMD

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2306 · function

```
stbir__inline void stbir__float_to_half_SIMD(stbir__FP16 * output,float const * input)
```

AST · строки 2306–2309

```
2308 Вызывает _mm_storeu_si128( (__m128i*)output, _mm256_cvtps_ph( _mm256_loadu_ps( input ), 0 ) )
```

<a id="sym-2106110"></a>

## stbir__half_to_float

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2311 · function

```
stbir__inline float stbir__half_to_float(stbir__FP16 h)
```

AST · строки 2311–2314

```
2313 Возвращает _mm_cvtss_f32( _mm_cvtph_ps( _mm_cvtsi32_si128( (int)h.u ) ) )
```

<a id="sym-2106111"></a>

## stbir__float_to_half

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2316 · function

```
stbir__inline stbir__FP16 stbir__float_to_half(float f)
```

AST · строки 2316–2321

```
2318 Объявляет — stbir__FP16 h;
2319 Записывает в h.u значение (unsigned short) _mm_cvtsi128_si32( _mm_cvtps_ph( _mm_set_ss( f ), 0 ) )
2320 Возвращает h
```

<a id="sym-2106112"></a>

## stbir__half_to_float_SIMD

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2326 · function

```
stbir__inline void stbir__half_to_float_SIMD(float * output,void const * input)
```

AST файла с фрагментами · строки 2326–3747

```
2328 Вложенное определение — static const STBIR__SIMDI_CONST(mask_nosign, 0x7fff);
2470 Вложенное определение — static stbir__inline void stbir__float_to_half_SIMD(stbir__FP16 * output, float const * input)
2478 Вложенное определение — static stbir__inline float stbir__half_to_float( stbir__FP16 h )
2483 Вложенное определение — static stbir__inline stbir__FP16 stbir__float_to_half( float f )
2488 Операция — #elif defined(STBIR_NEON) && ( defined( _M_ARM64 ) || defined( __aarch64__ ) || defined( __arm64__ ) ) // 64-bit ARM
2490 Вложенное определение — static stbir__inline void stbir__half_to_float_SIMD(float * output, stbir__FP16 const * input)
2497 Вложенное определение — static stbir__inline void stbir__float_to_half_SIMD(stbir__FP16 * output, float const * input)
2504 Вложенное определение — static stbir__inline float stbir__half_to_float( stbir__FP16 h )
2509 Вложенное определение — static stbir__inline stbir__FP16 stbir__float_to_half( float f )
2514 Операция — #elif defined(STBIR_WASM) || (defined(STBIR_NEON) && (defined(_MSC_VER) || defined(_M_ARM) || defined(__arm__))) // WASM or 32-bit ARM on MSVC/clang
2516 Вложенное определение — static stbir__inline void stbir__half_to_float_SIMD(float * output, stbir__FP16 const * input)
2523 Вложенное определение — static stbir__inline void stbir__float_to_half_SIMD(stbir__FP16 * output, float const * input)
2531 Операция — #endif
2534 Ветка препроцессора — #ifdef STBIR_SIMD
2536   Операция — #define stbir__simdf_0123to3333( out, reg ) (out) = stbir__simdf_swiz( reg, 3,3,3,3 )
2537   Операция — #define stbir__simdf_0123to2222( out, reg ) (out) = stbir__simdf_swiz( reg, 2,2,2,2 )
2538   Операция — #define stbir__simdf_0123to1111( out, reg ) (out) = stbir__simdf_swiz( reg, 1,1,1,1 )
2539   Операция — #define stbir__simdf_0123to0000( out, reg ) (out) = stbir__simdf_swiz( reg, 0,0,0,0 )
2540   Операция — #define stbir__simdf_0123to0003( out, reg ) (out) = stbir__simdf_swiz( reg, 0,0,0,3 )
2541   Операция — #define stbir__simdf_0123to0001( out, reg ) (out) = stbir__simdf_swiz( reg, 0,0,0,1 )
2542   Операция — #define stbir__simdf_0123to1122( out, reg ) (out) = stbir__simdf_swiz( reg, 1,1,2,2 )
2543   Операция — #define stbir__simdf_0123to2333( out, reg ) (out) = stbir__simdf_swiz( reg, 2,3,3,3 )
2544   Операция — #define stbir__simdf_0123to0023( out, reg ) (out) = stbir__simdf_swiz( reg, 0,0,2,3 )
2545   Операция — #define stbir__simdf_0123to1230( out, reg ) (out) = stbir__simdf_swiz( reg, 1,2,3,0 )
2546   Операция — #define stbir__simdf_0123to2103( out, reg ) (out) = stbir__simdf_swiz( reg, 2,1,0,3 )
2547   Операция — #define stbir__simdf_0123to3210( out, reg ) (out) = stbir__simdf_swiz( reg, 3,2,1,0 )
2548   Операция — #define stbir__simdf_0123to2301( out, reg ) (out) = stbir__simdf_swiz( reg, 2,3,0,1 )
2549   Операция — #define stbir__simdf_0123to3012( out, reg ) (out) = stbir__simdf_swiz( reg, 3,0,1,2 )
2550   Операция — #define stbir__simdf_0123to0011( out, reg ) (out) = stbir__simdf_swiz( reg, 0,0,1,1 )
2551   Операция — #define stbir__simdf_0123to1100( out, reg ) (out) = stbir__simdf_swiz( reg, 1,1,0,0 )
2552   Операция — #define stbir__simdf_0123to2233( out, reg ) (out) = stbir__simdf_swiz( reg, 2,2,3,3 )
2553   Операция — #define stbir__simdf_0123to1133( out, reg ) (out) = stbir__simdf_swiz( reg, 1,1,3,3 )
2554   Операция — #define stbir__simdf_0123to0022( out, reg ) (out) = stbir__simdf_swiz( reg, 0,0,2,2 )
2555   Операция — #define stbir__simdf_0123to1032( out, reg ) (out) = stbir__simdf_swiz( reg, 1,0,3,2 )
2557   Операция — typedef union stbir__simdi_u32 { stbir_uint32 m128i_u32[4]; int m128i_i32[4]; stbir__simdi m128i_i128; } stbir__simdi_u32;
2564   Объявляет — static const int STBIR_mask[9] = { 0,0,0,-1,-1,-1,0,0,0 };
2566   Вложенное определение — static const STBIR__SIMDF_CONST(STBIR_max_uint8_as_float, stbir__max_uint8_as_float);
2749 Операция — #elif defined( _M_ARM64 ) || defined( __aarch64__ ) || defined( __arm64__ ) || defined(__ARM_NEON__)
2751 Ветка препроцессора — #if defined( _MSC_VER ) && !defined(__clang__)
2753   Операция — #define STBIR_PROFILE_FUNC() _ReadStatusReg(ARM64_CNTVCT)
2755   Ветка препроцессора — #else
2757     Вложенное определение — static stbir__inline stbir_uint64 STBIR_PROFILE_FUNC()
2766 Операция — #else // x64, arm
2768 Операция — #error Unknown platform for profiling.
2770 Операция — #endif // x64, arm
2772 Операция — #endif // STBIR_PROFILE_FUNC
2774 Операция — #define STBIR_ONLY_PROFILE_GET_SPLIT_INFO ,stbir__per_split_info * split_info
2775 Операция — #define STBIR_ONLY_PROFILE_SET_SPLIT_INFO ,split_info
2777 Операция — #define STBIR_ONLY_PROFILE_BUILD_GET_INFO ,stbir__info * profile_info
2778 Операция — #define STBIR_ONLY_PROFILE_BUILD_SET_INFO ,profile_info
2781 Операция — #define STBIR_PROFILE_START_ll( info, wh ) { stbir_uint64 wh##thiszonetime = STBIR_PROFILE_FUNC(); stbir_uint64 * wh##save_parent_excluded_ptr = info->current_zone_excluded_ptr; stbir_uint64 wh##current_zone_excluded = 0; info->current_zone_excluded_ptr = &wh##current_zone_excluded;
2782 Операция — #define STBIR_PROFILE_END_ll( info, wh ) wh##thiszonetime = STBIR_PROFILE_FUNC() - wh##thiszonetime; info->profile.named.wh += wh##thiszonetime - wh##current_zone_excluded; *wh##save_parent_excluded_ptr += wh##thiszonetime; info->current_zone_excluded_ptr = wh##save_parent_excluded_ptr; }
2783 Операция — #define STBIR_PROFILE_FIRST_START_ll( info, wh ) { int i; info->current_zone_excluded_ptr = &info->profile.named.total; for(i=0;i<STBIR__ARRAY_SIZE(info->profile.array);i++) info->profile.array[i]=0; } STBIR_PROFILE_START_ll( info, wh );
2784 Операция — #define STBIR_PROFILE_CLEAR_EXTRAS_ll( info, num ) { int extra; for(extra=1;extra<(num);extra++) { int i; for(i=0;i<STBIR__ARRAY_SIZE((info)->profile.array);i++) (info)[extra].profile.array[i]=0; } }
2787 Операция — #define STBIR_PROFILE_START( wh ) STBIR_PROFILE_START_ll( split_info, wh )
2788 Операция — #define STBIR_PROFILE_END( wh ) STBIR_PROFILE_END_ll( split_info, wh )
2789 Операция — #define STBIR_PROFILE_FIRST_START( wh ) STBIR_PROFILE_FIRST_START_ll( split_info, wh )
2790 Операция — #define STBIR_PROFILE_CLEAR_EXTRAS() STBIR_PROFILE_CLEAR_EXTRAS_ll( split_info, split_count )
2793 Операция — #define STBIR_PROFILE_BUILD_START( wh ) STBIR_PROFILE_START_ll( profile_info, wh )
2794 Операция — #define STBIR_PROFILE_BUILD_END( wh ) STBIR_PROFILE_END_ll( profile_info, wh )
2795 Операция — #define STBIR_PROFILE_BUILD_FIRST_START( wh ) STBIR_PROFILE_FIRST_START_ll( profile_info, wh )
2796 Операция — #define STBIR_PROFILE_BUILD_CLEAR( info ) { int i; for(i=0;i<STBIR__ARRAY_SIZE(info->profile.array);i++) info->profile.array[i]=0; }
2798 Операция — #else // no profile
2800 Операция — #define STBIR_ONLY_PROFILE_GET_SPLIT_INFO
2801 Операция — #define STBIR_ONLY_PROFILE_SET_SPLIT_INFO
2803 Операция — #define STBIR_ONLY_PROFILE_BUILD_GET_INFO
2804 Операция — #define STBIR_ONLY_PROFILE_BUILD_SET_INFO
2806 Операция — #define STBIR_PROFILE_START( wh )
2807 Операция — #define STBIR_PROFILE_END( wh )
2808 Операция — #define STBIR_PROFILE_FIRST_START( wh )
2809 Операция — #define STBIR_PROFILE_CLEAR_EXTRAS( )
2811 Операция — #define STBIR_PROFILE_BUILD_START( wh )
2812 Операция — #define STBIR_PROFILE_BUILD_END( wh )
2813 Операция — #define STBIR_PROFILE_BUILD_FIRST_START( wh )
2814 Операция — #define STBIR_PROFILE_BUILD_CLEAR( info )
2816 Операция — #endif // stbir_profile
2818 Ветка препроцессора — #ifndef STBIR_CEILF
2819   Операция — #include <math.h>
2820   Ветка препроцессора — #if _MSC_VER <= 1200 // support VC6 for Sean
2821     Операция — #define STBIR_CEILF(x) ((float)ceil((float)(x)))
2822     Операция — #define STBIR_FLOORF(x) ((float)floor((float)(x)))
2823     Ветка препроцессора — #else
2824       Операция — #define STBIR_CEILF(x) ceilf(x)
2825       Операция — #define STBIR_FLOORF(x) floorf(x)
2829 Ветка препроцессора — #ifndef STBIR_MEMCPY
2831   Операция — #include <string.h>
2832   Операция — #define STBIR_MEMCPY( dest, src, len ) memcpy( dest, src, len )
2835 Ветка препроцессора — #ifndef STBIR_SIMD
2840   Вложенное определение — static void stbir_overlapping_memcpy( void * dest, void const * src, size_t bytes )
2890 Вложенное определение — static float stbir__filter_trapezoid(float x, float scale, void * user_data)
2911 Вложенное определение — static float stbir__support_trapezoid(float scale, void * user_data)
2917 Вложенное определение — static float stbir__filter_triangle(float x, float s, void * user_data)
2930 Вложенное определение — static float stbir__filter_point(float x, float s, void * user_data)
2939 Вложенное определение — static float stbir__filter_cubic(float x, float s, void * user_data)
2954 Вложенное определение — static float stbir__filter_catmullrom(float x, float s, void * user_data)
2969 Вложенное определение — static float stbir__filter_mitchell(float x, float s, void * user_data)
2984 Вложенное определение — static float stbir__support_zeropoint5(float s, void * user_data)
2991 Вложенное определение — static float stbir__support_one(float s, void * user_data)
2998 Вложенное определение — static float stbir__support_two(float s, void * user_data)
3007 Вложенное определение — static int stbir__get_filter_pixel_width(stbir__support_callback * support, float scale, void * user_data)
3019 Вложенное определение — static int stbir__get_coefficient_width(stbir__sampler * samp, int is_gather, void * user_data)
3038 Вложенное определение — static int stbir__get_contributors(stbir__sampler * samp, int is_gather)
3046 Вложенное определение — static int stbir__edge_zero_full( int n, int max )
3053 Вложенное определение — static int stbir__edge_clamp_full( int n, int max )
3064 Вложенное определение — static int stbir__edge_reflect_full( int n, int max )
3086 Вложенное определение — static int stbir__edge_wrap_full( int n, int max )
3101 Операция — typedef int stbir__edge_wrap_func( int n, int max );
3102 Объявляет — static stbir__edge_wrap_func * stbir__edge_wrap_slow[] = { stbir__edge_clamp_full, // STBIR_EDGE_CLAMP stbir__edge_reflect_full, // STBIR_EDGE_REFLECT stbir__edge_wrap_full, // STBIR_EDGE_WRAP stbir__edge_zero_full, // STBIR_EDGE_ZERO };
3110 Вложенное определение — stbir__inline static int stbir__edge_wrap(stbir_edge edge, int n, int max)
3118 Операция — #define STBIR__MERGE_RUNS_PIXEL_THRESHOLD 16
3121 Вложенное определение — static void stbir__get_extents( stbir__sampler * samp, stbir__extents * scanline_extents )
3293 Вложенное определение — static void stbir__calculate_in_pixel_range( int * first_pixel, int * last_pixel, float out_pixel_center, float out_filter_radius, float inv_scale, float out_shift, int input_size, stbir_edge edge )
3318 Вложенное определение — static void stbir__calculate_coefficients_for_gather_upsample( float out_filter_radius, stbir__kernel_callback * kernel, stbir__scale_info * scale_info, int num_contributors, stbir__contributors* contributors, float* coefficient_group, int coefficient_width, stbir_edge edge, void * user_data )
3380 Вложенное определение — static void stbir__insert_coeff( stbir__contributors * contribs, float * coeffs, int new_pixel, float new_coeff, int max_width )
3422 Вложенное определение — static void stbir__calculate_out_pixel_range( int * first_pixel, int * last_pixel, float in_pixel_center, float in_pixels_radius, float scale, float out_shift, int out_size )
3439 Вложенное определение — static void stbir__calculate_coefficients_for_gather_downsample( int start, int end, float in_pixels_radius, stbir__kernel_callback * kernel, stbir__scale_info * scale_info, int coefficient_width, int num_contributors, stbir__contributors * contributors, float * coefficient_group, void * user_data )
3517 Ветка препроцессора — #ifdef STBIR_RENORMALIZE_IN_FLOAT
3518   Операция — #define STBIR_RENORM_TYPE float
3519   Ветка препроцессора — #else
3520     Операция — #define STBIR_RENORM_TYPE double
3523 Вложенное определение — static void stbir__cleanup_gathered_coefficients( stbir_edge edge, stbir__filter_extent_info* filter_info, stbir__scale_info * scale_info, int num_contributors, stbir__contributors* contributors, float * coefficient_group, int coefficient_width )
3694 Операция — #undef STBIR_RENORM_TYPE
3696 Вложенное определение — static int stbir__pack_coefficients( int num_contributors, stbir__contributors* contributors, float * coefficents, int coefficient_width, int widest, int row0, int row1 )
3739 Цикл с условием — while ( pc < pc_end )
3739   Операция — ;
3740 Выходит из ближайшего цикла или switch — break;
3741 Ветка 4
3742   Объявляет — STBIR_NO_UNROLL_LOOP_START do { STBIR_MOVE_4( pc, coeffs );
3745   Обновляет pc операцией += с 4
3746   Обновляет coeffs операцией += с coefficient_width
```

<a id="sym-2106113"></a>

## stbir__float_to_half_SIMD

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2380 · function

```
stbir__inline void stbir__float_to_half_SIMD(void * output,float const * input)
```

Текст тела в диапазоне Ctags · строки 2380–2458

```
2382 Строка реализации — static const STBIR__SIMDI_CONST(mask_sign,      0x80000000u);
2383 Строка реализации — static const STBIR__SIMDI_CONST(c_f16max,       (127 + 16) << 23); // all FP32 values >=this round to +inf
2384 Строка реализации — static const STBIR__SIMDI_CONST(c_nanbit,        0x200);
2385 Строка реализации — static const STBIR__SIMDI_CONST(c_infty_as_fp16, 0x7c00);
2386 Строка реализации — static const STBIR__SIMDI_CONST(c_min_normal,    (127 - 14) << 23); // smallest FP32 that yields a normalized FP16
2387 Строка реализации — static const STBIR__SIMDI_CONST(c_subnorm_magic, ((127 - 15) + (23 - 10) + 1) << 23);
2388 Строка реализации — static const STBIR__SIMDI_CONST(c_normal_bias,    0xfff - ((127 - 15) << 23)); // adjust exponent and add mantissa rounding
2390 Строка реализации — __m128  f           =  _mm_loadu_ps(input);
2391 Строка реализации — __m128  msign       = _mm_castsi128_ps(STBIR__CONSTI(mask_sign));
2392 Строка реализации — __m128  justsign    = _mm_and_ps(msign, f);
2393 Строка реализации — __m128  absf        = _mm_xor_ps(f, justsign);
2394 Строка реализации — __m128i absf_int    = _mm_castps_si128(absf); // the cast is "free" (extra bypass latency, but no thruput hit)
2395 Строка реализации — __m128i f16max      = STBIR__CONSTI(c_f16max);
2396 Строка реализации — __m128  b_isnan     = _mm_cmpunord_ps(absf, absf); // is this a NaN?
2397 Строка реализации — __m128i b_isregular = _mm_cmpgt_epi32(f16max, absf_int); // (sub)normalized or special?
2398 Строка реализации — __m128i nanbit      = _mm_and_si128(_mm_castps_si128(b_isnan), STBIR__CONSTI(c_nanbit));
2399 Строка реализации — __m128i inf_or_nan  = _mm_or_si128(nanbit, STBIR__CONSTI(c_infty_as_fp16)); // output for specials
2401 Строка реализации — __m128i min_normal  = STBIR__CONSTI(c_min_normal);
2402 Строка реализации — __m128i b_issub     = _mm_cmpgt_epi32(min_normal, absf_int);
2405 Строка реализации — __m128  subnorm1    = _mm_add_ps(absf, _mm_castsi128_ps(STBIR__CONSTI(c_subnorm_magic))); // magic value to round output mantissa
2406 Строка реализации — __m128i subnorm2    = _mm_sub_epi32(_mm_castps_si128(subnorm1), STBIR__CONSTI(c_subnorm_magic)); // subtract out bias
2409 Строка реализации — __m128i mantoddbit  = _mm_slli_epi32(absf_int, 31 - 13); // shift bit 13 (mantissa LSB) to sign
2410 Строка реализации — __m128i mantodd     = _mm_srai_epi32(mantoddbit, 31); // -1 if FP16 mantissa odd, else 0
2412 Строка реализации — __m128i round1      = _mm_add_epi32(absf_int, STBIR__CONSTI(c_normal_bias));
2413 Строка реализации — __m128i round2      = _mm_sub_epi32(round1, mantodd); // if mantissa LSB odd, bias towards rounding up (RTNE)
2414 Строка реализации — __m128i normal      = _mm_srli_epi32(round2, 13); // rounded result
2417 Строка реализации — __m128i nonspecial  = _mm_or_si128(_mm_and_si128(subnorm2, b_issub), _mm_andnot_si128(b_issub, normal));
2420 Строка реализации — __m128i joined      = _mm_or_si128(_mm_and_si128(nonspecial, b_isregular), _mm_andnot_si128(b_isregular, inf_or_nan));
2422 Строка реализации — __m128i sign_shift  = _mm_srai_epi32(_mm_castps_si128(justsign), 16);
2423 Строка реализации — __m128i final2, final= _mm_or_si128(joined, sign_shift);
2425 Строка реализации — f           =  _mm_loadu_ps(input+4);
2426 Строка реализации — justsign    = _mm_and_ps(msign, f);
2427 Строка реализации — absf        = _mm_xor_ps(f, justsign);
2428 Строка реализации — absf_int    = _mm_castps_si128(absf); // the cast is "free" (extra bypass latency, but no thruput hit)
2429 Строка реализации — b_isnan     = _mm_cmpunord_ps(absf, absf); // is this a NaN?
2430 Строка реализации — b_isregular = _mm_cmpgt_epi32(f16max, absf_int); // (sub)normalized or special?
2431 Строка реализации — nanbit      = _mm_and_si128(_mm_castps_si128(b_isnan), c_nanbit);
2432 Строка реализации — inf_or_nan  = _mm_or_si128(nanbit, STBIR__CONSTI(c_infty_as_fp16)); // output for specials
2434 Строка реализации — b_issub     = _mm_cmpgt_epi32(min_normal, absf_int);
2437 Строка реализации — subnorm1    = _mm_add_ps(absf, _mm_castsi128_ps(STBIR__CONSTI(c_subnorm_magic))); // magic value to round output mantissa
2438 Строка реализации — subnorm2    = _mm_sub_epi32(_mm_castps_si128(subnorm1), STBIR__CONSTI(c_subnorm_magic)); // subtract out bias
2441 Строка реализации — mantoddbit  = _mm_slli_epi32(absf_int, 31 - 13); // shift bit 13 (mantissa LSB) to sign
2442 Строка реализации — mantodd     = _mm_srai_epi32(mantoddbit, 31); // -1 if FP16 mantissa odd, else 0
2444 Строка реализации — round1      = _mm_add_epi32(absf_int, STBIR__CONSTI(c_normal_bias));
2445 Строка реализации — round2      = _mm_sub_epi32(round1, mantodd); // if mantissa LSB odd, bias towards rounding up (RTNE)
2446 Строка реализации — normal      = _mm_srli_epi32(round2, 13); // rounded result
2449 Строка реализации — nonspecial  = _mm_or_si128(_mm_and_si128(subnorm2, b_issub), _mm_andnot_si128(b_issub, normal));
2452 Строка реализации — joined      = _mm_or_si128(_mm_and_si128(nonspecial, b_isregular), _mm_andnot_si128(b_isregular, inf_or_nan));
2454 Строка реализации — sign_shift  = _mm_srai_epi32(_mm_castps_si128(justsign), 16);
2455 Строка реализации — final2      = _mm_or_si128(joined, sign_shift);
2456 Строка реализации — final       = _mm_packs_epi32(final, final2);
2457 Строка реализации — stbir__simdi_store( output,final );
```

<a id="sym-2106114"></a>

## stbir__half_to_float_SIMD

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2462 · function

```
stbir__inline void stbir__half_to_float_SIMD(float * output,stbir__FP16 const * input)
```

AST · строки 2462–2468

```
2464 Объявляет — float16x4_t in0 = vld1_f16(input + 0);
2465 Объявляет — float16x4_t in1 = vld1_f16(input + 4);
2466 Вызывает vst1q_f32(output + 0, vcvt_f32_f16(in0))
2467 Вызывает vst1q_f32(output + 4, vcvt_f32_f16(in1))
```

<a id="sym-2106115"></a>

## stbir__float_to_half_SIMD

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2470 · function

```
stbir__inline void stbir__float_to_half_SIMD(stbir__FP16 * output,float const * input)
```

AST · строки 2470–2476

```
2472 Объявляет — float16x4_t out0 = vcvt_f16_f32(vld1q_f32(input + 0));
2473 Объявляет — float16x4_t out1 = vcvt_f16_f32(vld1q_f32(input + 4));
2474 Вызывает vst1_f16(output+0, out0)
2475 Вызывает vst1_f16(output+4, out1)
```

<a id="sym-2106116"></a>

## stbir__half_to_float

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2478 · function

```
stbir__inline float stbir__half_to_float(stbir__FP16 h)
```

AST · строки 2478–2481

```
2480 Возвращает vgetq_lane_f32(vcvt_f32_f16(vld1_dup_f16(&h)), 0)
```

<a id="sym-2106117"></a>

## stbir__float_to_half

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2483 · function

```
stbir__inline stbir__FP16 stbir__float_to_half(float f)
```

AST · строки 2483–2486

```
2485 Возвращает vget_lane_f16(vcvt_f16_f32(vdupq_n_f32(f)), 0).n16_u16[0]
```

<a id="sym-2106118"></a>

## stbir__half_to_float_SIMD

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2490 · function

```
stbir__inline void stbir__half_to_float_SIMD(float * output,stbir__FP16 const * input)
```

AST · строки 2490–2495

```
2492 Объявляет — float16x8_t in = vld1q_f16(input);
2493 Вызывает vst1q_f32(output + 0, vcvt_f32_f16(vget_low_f16(in)))
2494 Вызывает vst1q_f32(output + 4, vcvt_f32_f16(vget_high_f16(in)))
```

<a id="sym-2106119"></a>

## stbir__float_to_half_SIMD

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2497 · function

```
stbir__inline void stbir__float_to_half_SIMD(stbir__FP16 * output,float const * input)
```

AST · строки 2497–2502

```
2499 Объявляет — float16x4_t out0 = vcvt_f16_f32(vld1q_f32(input + 0));
2500 Объявляет — float16x4_t out1 = vcvt_f16_f32(vld1q_f32(input + 4));
2501 Вызывает vst1q_f16(output, vcombine_f16(out0, out1))
```

<a id="sym-2106120"></a>

## stbir__half_to_float

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2504 · function

```
stbir__inline float stbir__half_to_float(stbir__FP16 h)
```

AST · строки 2504–2507

```
2506 Возвращает vgetq_lane_f32(vcvt_f32_f16(vdup_n_f16(h)), 0)
```

<a id="sym-2106121"></a>

## stbir__float_to_half

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2509 · function

```
stbir__inline stbir__FP16 stbir__float_to_half(float f)
```

AST · строки 2509–2512

```
2511 Возвращает vget_lane_f16(vcvt_f16_f32(vdupq_n_f32(f)), 0)
```

<a id="sym-2106122"></a>

## stbir__half_to_float_SIMD

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2516 · function

```
stbir__inline void stbir__half_to_float_SIMD(float * output,stbir__FP16 const * input)
```

AST · строки 2516–2522

```
2518 Цикл — for (int i=0; i<8; i++)
2520   Записывает в output[i] значение stbir__half_to_float(input[i])
```

<a id="sym-2106123"></a>

## stbir__float_to_half_SIMD

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2523 · function

```
stbir__inline void stbir__float_to_half_SIMD(stbir__FP16 * output,float const * input)
```

AST · строки 2523–2529

```
2525 Цикл — for (int i=0; i<8; i++)
2527   Записывает в output[i] значение stbir__float_to_half(input[i])
```

<a id="sym-2106124"></a>

## STBIR__SIMDF_CONST

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2566 · prototype

```
const STBIR__SIMDF_CONST(STBIR_max_uint8_as_float,stbir__max_uint8_as_float)
```

[Одноимённые определения макроса](macros.md#macro-1835)

<a id="sym-2106125"></a>

## STBIR__SIMDF_CONST

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2567 · prototype

```
const STBIR__SIMDF_CONST(STBIR_max_uint16_as_float,stbir__max_uint16_as_float)
```

[Одноимённые определения макроса](macros.md#macro-1835)

<a id="sym-2106126"></a>

## STBIR__SIMDF_CONST

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2568 · prototype

```
const STBIR__SIMDF_CONST(STBIR_max_uint8_as_float_inverted,stbir__max_uint8_as_float_inverted)
```

[Одноимённые определения макроса](macros.md#macro-1835)

<a id="sym-2106127"></a>

## STBIR__SIMDF_CONST

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2569 · prototype

```
const STBIR__SIMDF_CONST(STBIR_max_uint16_as_float_inverted,stbir__max_uint16_as_float_inverted)
```

[Одноимённые определения макроса](macros.md#macro-1835)

<a id="sym-2106128"></a>

## stbir_simd_memcpy

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2592 · function

```
void stbir_simd_memcpy(void * dest,void const * src,size_t bytes)
```

AST с фрагментами · строки 2592–2680

```
2594 Объявляет — char STBIR_SIMD_STREAMOUT_PTR (*) d = (char*) dest;
2595 Объявляет — char STBIR_SIMD_STREAMOUT_PTR( * ) d_end = ((char*) dest) + bytes;
2596 Объявляет — ptrdiff_t ofs_to_src = (char*)src - (char*)dest;
2599 Вызывает STBIR_ASSERT( ( ( d >= ( (char*)src) + bytes ) ) || ( ( d + bytes ) <= (char*)src ) )
2601 Если ( bytes < (16*stbir__simdfX_float_count) )
2603   Если ( bytes < 16 )
2605     Если ( bytes )
2607       Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
2613       Цикл с условием — while ( d < d_end )
2613         Операция — ;
2616   Иначе
2618     Объявляет — stbir__simdf x;
2620     Вызывает stbir__simdf_load( x, ( d + ofs_to_src ) )
2621     Вызывает stbir__simdf_store( d, x )
2622     Записывает в d значение (char*)( ( ( (size_t)d ) + 16 ) & ~15 )
2624     Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START_INF_FOR for(;
2625     Операция — ;
2625     Фрагмент с неоднозначным синтаксисом — )
2627     Вызывает STBIR_SIMD_NO_UNROLL(d)
2629     Если ( d > ( d_end - 16 ) )
2631       Если ( d == d_end )
2632         Завершает вызов без значения
2633       Записывает в d значение d_end - 16
2636     Вызывает stbir__simdf_load( x, ( d + ofs_to_src ) )
2637     Вызывает stbir__simdf_store( d, x )
2638     Обновляет d операцией += с 16
2642 Иначе
2644   Объявляет — stbir__simdfX x0,x1,x2,x3;
2647   Вызывает stbir__simdfX_load( x0, ( d + ofs_to_src ) + 0*stbir__simdfX_float_count )
2648   Вызывает stbir__simdfX_load( x1, ( d + ofs_to_src ) + 4*stbir__simdfX_float_count )
2649   Вызывает stbir__simdfX_load( x2, ( d + ofs_to_src ) + 8*stbir__simdfX_float_count )
2650   Вызывает stbir__simdfX_load( x3, ( d + ofs_to_src ) + 12*stbir__simdfX_float_count )
2651   Вызывает stbir__simdfX_store( d + 0*stbir__simdfX_float_count, x0 )
2652   Вызывает stbir__simdfX_store( d + 4*stbir__simdfX_float_count, x1 )
2653   Вызывает stbir__simdfX_store( d + 8*stbir__simdfX_float_count, x2 )
2654   Вызывает stbir__simdfX_store( d + 12*stbir__simdfX_float_count, x3 )
2655   Записывает в d значение (char*)( ( ( (size_t)d ) + (16*stbir__simdfX_float_count) ) & ~((16*stbir__simdfX_float_count)-1) )
2657   Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START_INF_FOR for(;
2658   Операция — ;
2658   Фрагмент с неоднозначным синтаксисом — )
2660   Вызывает STBIR_SIMD_NO_UNROLL(d)
2662   Если ( d > ( d_end - (16*stbir__simdfX_float_count) ) )
2664     Если ( d == d_end )
2665       Завершает вызов без значения
2666     Записывает в d значение d_end - (16*stbir__simdfX_float_count)
2669   Вызывает stbir__simdfX_load( x0, ( d + ofs_to_src ) + 0*stbir__simdfX_float_count )
2670   Вызывает stbir__simdfX_load( x1, ( d + ofs_to_src ) + 4*stbir__simdfX_float_count )
2671   Вызывает stbir__simdfX_load( x2, ( d + ofs_to_src ) + 8*stbir__simdfX_float_count )
2672   Вызывает stbir__simdfX_load( x3, ( d + ofs_to_src ) + 12*stbir__simdfX_float_count )
2673   Вызывает stbir__simdfX_store( d + 0*stbir__simdfX_float_count, x0 )
2674   Вызывает stbir__simdfX_store( d + 4*stbir__simdfX_float_count, x1 )
2675   Вызывает stbir__simdfX_store( d + 8*stbir__simdfX_float_count, x2 )
2676   Вызывает stbir__simdfX_store( d + 12*stbir__simdfX_float_count, x3 )
2677   Обновляет d операцией += с (16*stbir__simdfX_float_count)
```

<a id="sym-2106129"></a>

## stbir_overlapping_memcpy

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2685 · function

```
void stbir_overlapping_memcpy(void * dest,void const * src,size_t bytes)
```

AST с фрагментами · строки 2685–2714

```
2687 Объявляет — char STBIR_SIMD_STREAMOUT_PTR (*) sd = (char*) src;
2688 Объявляет — char STBIR_SIMD_STREAMOUT_PTR( * ) s_end = ((char*) src) + bytes;
2689 Объявляет — ptrdiff_t ofs_to_dest = (char*)dest - (char*)src;
2691 Если ( ofs_to_dest >= 16 )
2693   Объявляет — char STBIR_SIMD_STREAMOUT_PTR( * ) s_end16 = ((char*) src) + (bytes&~15);
2694   Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
2702   Цикл с условием — while ( sd < s_end16 )
2702     Операция — ;
2704   Если ( sd == s_end )
2705     Завершает вызов без значения
2708 Тело цикла — do
2710   Вызывает STBIR_SIMD_NO_UNROLL(sd)
2711   Записывает в *(int*)( sd + ofs_to_dest ) значение *(int*) sd
2712   Обновляет sd операцией += с 4
2708 Условие продолжения — ( sd < s_end )
```

<a id="sym-2106130"></a>

## __rdtsc

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2735 · prototype

```
STBIRDEF stbir_uint64 __rdtsc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2106131"></a>

## STBIR_PROFILE_FUNC

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2740 · function

```
stbir__inline stbir_uint64 STBIR_PROFILE_FUNC()
```

AST · строки 2740–2745

```
2742 Объявляет — stbir_uint32 lo, hi;
2743 Операция — asm volatile ("rdtsc" : "=a" (lo), "=d" (hi) )
2744 Возвращает ( ( (stbir_uint64) hi ) << 32 ) | ( (stbir_uint64) lo )
```

<a id="sym-2106132"></a>

## STBIR_PROFILE_FUNC

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2757 · function

```
stbir__inline stbir_uint64 STBIR_PROFILE_FUNC()
```

AST · строки 2757–2762

```
2759 Объявляет — stbir_uint64 tsc;
2760 Операция — asm volatile("mrs %0, cntvct_el0" : "=r" (tsc))
2761 Возвращает tsc
```

<a id="sym-2106133"></a>

## stbir_overlapping_memcpy

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2840 · function

```
void stbir_overlapping_memcpy(void * dest,void const * src,size_t bytes)
```

AST с фрагментами · строки 2840–2886

```
2842 Объявляет — char STBIR_SIMD_STREAMOUT_PTR (*) sd = (char*) src;
2843 Объявляет — char STBIR_SIMD_STREAMOUT_PTR( * ) s_end = ((char*) src) + bytes;
2844 Объявляет — ptrdiff_t ofs_to_dest = (char*)dest - (char*)src;
2846 Если ( ofs_to_dest >= 8 )
2848   Объявляет — char STBIR_SIMD_STREAMOUT_PTR( * ) s_end8 = ((char*) src) + (bytes&~7);
2850   Если ( ( ( ((ptrdiff_t)dest)|((ptrdiff_t)src) ) & 7 ) == 0 )
2852     Вложенное определение — STBIR_NO_UNROLL_LOOP_START
2858     Цикл с условием — while ( sd < s_end8 )
2858       Операция — ;
2860   Иначе
2862     Вложенное определение — STBIR_NO_UNROLL_LOOP_START
2872     Цикл с условием — while ( sd < s_end8 )
2872       Операция — ;
2875   Если ( sd == s_end )
2876     Завершает вызов без значения
2879 Вложенное определение — STBIR_NO_UNROLL_LOOP_START
2885 Цикл с условием — while ( sd < s_end )
2885   Операция — ;
```

<a id="sym-2106134"></a>

## stbir__filter_trapezoid

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2890 · function

```
float stbir__filter_trapezoid(float x,float scale,void * user_data)
```

AST · строки 2890–2909

```
2892 Объявляет — float halfscale = scale / 2;
2893 Объявляет — float t = 0.5f + halfscale;
2894 Вызывает STBIR_ASSERT(scale <= 1)
2895 Вызывает STBIR__UNUSED(user_data)
2897 Если ( x < 0.0f )
2897   Записывает в x значение -x
2899 Если (x >= t)
2900   Возвращает 0.0f
2901 Иначе
2903   Объявляет — float r = 0.5f - halfscale;
2904   Если (x <= r)
2905     Возвращает 1.0f
2906   Иначе
2907     Возвращает (t - x) / scale
```

<a id="sym-2106135"></a>

## stbir__support_trapezoid

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2911 · function

```
float stbir__support_trapezoid(float scale,void * user_data)
```

AST · строки 2911–2915

```
2913 Вызывает STBIR__UNUSED(user_data)
2914 Возвращает 0.5f + scale / 2.0f
```

<a id="sym-2106136"></a>

## stbir__filter_triangle

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2917 · function

```
float stbir__filter_triangle(float x,float s,void * user_data)
```

AST · строки 2917–2928

```
2919 Вызывает STBIR__UNUSED(s)
2920 Вызывает STBIR__UNUSED(user_data)
2922 Если ( x < 0.0f )
2922   Записывает в x значение -x
2924 Если (x <= 1.0f)
2925   Возвращает 1.0f - x
2926 Иначе
2927   Возвращает 0.0f
```

<a id="sym-2106137"></a>

## stbir__filter_point

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2930 · function

```
float stbir__filter_point(float x,float s,void * user_data)
```

AST · строки 2930–2937

```
2932 Вызывает STBIR__UNUSED(x)
2933 Вызывает STBIR__UNUSED(s)
2934 Вызывает STBIR__UNUSED(user_data)
2936 Возвращает 1.0f
```

<a id="sym-2106138"></a>

## stbir__filter_cubic

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2939 · function

```
float stbir__filter_cubic(float x,float s,void * user_data)
```

AST · строки 2939–2952

```
2941 Вызывает STBIR__UNUSED(s)
2942 Вызывает STBIR__UNUSED(user_data)
2944 Если ( x < 0.0f )
2944   Записывает в x значение -x
2946 Если (x < 1.0f)
2947   Возвращает (4.0f + x*x*(3.0f*x - 6.0f))/6.0f
2948 Иначе
2948   Если (x < 2.0f)
2949     Возвращает (8.0f + x*(-12.0f + x*(6.0f - x)))/6.0f
2951 Возвращает (0.0f)
```

<a id="sym-2106139"></a>

## stbir__filter_catmullrom

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2954 · function

```
float stbir__filter_catmullrom(float x,float s,void * user_data)
```

AST · строки 2954–2967

```
2956 Вызывает STBIR__UNUSED(s)
2957 Вызывает STBIR__UNUSED(user_data)
2959 Если ( x < 0.0f )
2959   Записывает в x значение -x
2961 Если (x < 1.0f)
2962   Возвращает 1.0f - x*x*(2.5f - 1.5f*x)
2963 Иначе
2963   Если (x < 2.0f)
2964     Возвращает 2.0f - x*(4.0f + x*(0.5f*x - 2.5f))
2966 Возвращает (0.0f)
```

<a id="sym-2106140"></a>

## stbir__filter_mitchell

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2969 · function

```
float stbir__filter_mitchell(float x,float s,void * user_data)
```

AST · строки 2969–2982

```
2971 Вызывает STBIR__UNUSED(s)
2972 Вызывает STBIR__UNUSED(user_data)
2974 Если ( x < 0.0f )
2974   Записывает в x значение -x
2976 Если (x < 1.0f)
2977   Возвращает (16.0f + x*x*(21.0f * x - 36.0f))/18.0f
2978 Иначе
2978   Если (x < 2.0f)
2979     Возвращает (32.0f + x*(-60.0f + x*(36.0f - 7.0f*x)))/18.0f
2981 Возвращает (0.0f)
```

<a id="sym-2106141"></a>

## stbir__support_zeropoint5

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2984 · function

```
float stbir__support_zeropoint5(float s,void * user_data)
```

AST · строки 2984–2989

```
2986 Вызывает STBIR__UNUSED(s)
2987 Вызывает STBIR__UNUSED(user_data)
2988 Возвращает 0.5f
```

<a id="sym-2106142"></a>

## stbir__support_one

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2991 · function

```
float stbir__support_one(float s,void * user_data)
```

AST · строки 2991–2996

```
2993 Вызывает STBIR__UNUSED(s)
2994 Вызывает STBIR__UNUSED(user_data)
2995 Возвращает 1
```

<a id="sym-2106143"></a>

## stbir__support_two

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 2998 · function

```
float stbir__support_two(float s,void * user_data)
```

AST · строки 2998–3003

```
3000 Вызывает STBIR__UNUSED(s)
3001 Вызывает STBIR__UNUSED(user_data)
3002 Возвращает 2
```

<a id="sym-2106144"></a>

## stbir__get_filter_pixel_width

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3007 · function

```
int stbir__get_filter_pixel_width(stbir__support_callback * support,float scale,void * user_data)
```

AST · строки 3007–3015

```
3009 Вызывает STBIR_ASSERT(support != 0)
3011 Если ( scale >= ( 1.0f-stbir__small_float ) )
3012   Возвращает (int)STBIR_CEILF(support(1.0f/scale,user_data) * 2.0f)
3013 Иначе
3014   Возвращает (int)STBIR_CEILF(support(scale,user_data) * 2.0f / scale)
```

<a id="sym-2106145"></a>

## stbir__get_coefficient_width

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3019 · function

```
int stbir__get_coefficient_width(stbir__sampler * samp,int is_gather,void * user_data)
```

AST · строки 3019–3036

```
3021 Объявляет — float scale = samp->scale_info.scale;
3022 Объявляет — stbir__support_callback * support = samp->filter_support;
3024 Выбор ветви — switch( is_gather )
3026   Ветка 1
3027     Возвращает (int)STBIR_CEILF(support(1.0f / scale, user_data) * 2.0f)
3028   Ветка 2
3029     Возвращает (int)STBIR_CEILF(support(scale, user_data) * 2.0f / scale)
3030   Ветка 0
3031     Возвращает (int)STBIR_CEILF(support(scale, user_data) * 2.0f)
3032   Ветка default
3033     Вызывает STBIR_ASSERT( (is_gather >= 0 ) && (is_gather <= 2 ) )
3034     Возвращает 0
```

<a id="sym-2106146"></a>

## stbir__get_contributors

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3038 · function

```
int stbir__get_contributors(stbir__sampler * samp,int is_gather)
```

AST · строки 3038–3044

```
3040 Если (is_gather)
3041   Возвращает samp->scale_info.output_sub_size
3042 Иначе
3043   Возвращает (samp->scale_info.input_full_size + samp->filter_pixel_margin * 2)
```

<a id="sym-2106147"></a>

## stbir__edge_zero_full

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3046 · function

```
int stbir__edge_zero_full(int n,int max)
```

AST · строки 3046–3051

```
3048 Вызывает STBIR__UNUSED(n)
3049 Вызывает STBIR__UNUSED(max)
3050 Возвращает 0
```

<a id="sym-2106148"></a>

## stbir__edge_clamp_full

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3053 · function

```
int stbir__edge_clamp_full(int n,int max)
```

AST · строки 3053–3062

```
3055 Если (n < 0)
3056   Возвращает 0
3058 Если (n >= max)
3059   Возвращает max - 1
3061 Возвращает n
```

<a id="sym-2106149"></a>

## stbir__edge_reflect_full

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3064 · function

```
int stbir__edge_reflect_full(int n,int max)
```

AST · строки 3064–3084

```
3066 Если (n < 0)
3068   Если (n > -max)
3069     Возвращает -n
3070   Иначе
3071     Возвращает max - 1
3074 Если (n >= max)
3076   Объявляет — int max2 = max * 2;
3077   Если (n >= max2)
3078     Возвращает 0
3079   Иначе
3080     Возвращает max2 - n - 1
3083 Возвращает n
```

<a id="sym-2106150"></a>

## stbir__edge_wrap_full

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3086 · function

```
int stbir__edge_wrap_full(int n,int max)
```

AST · строки 3086–3099

```
3088 Если (n >= 0)
3089   Возвращает (n % max)
3090 Иначе
3092   Объявляет — int m = (-n) % max;
3094   Если (m != 0)
3095     Записывает в m значение max - m
3097   Возвращает (m)
```

<a id="sym-2106151"></a>

## stbir__edge_wrap

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3110 · function

```
stbir__inline int stbir__edge_wrap(stbir_edge edge,int n,int max)
```

AST · строки 3110–3116

```
3113 Если (n >= 0 && n < max)
3114   Возвращает n
3115 Возвращает stbir__edge_wrap_slow[edge]( n, max )
```

<a id="sym-2106152"></a>

## stbir__get_extents

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3121 · function

```
void stbir__get_extents(stbir__sampler * samp,stbir__extents * scanline_extents)
```

AST · строки 3121–3291

```
3123 Объявляет — int j, stop;
3124 Объявляет — int left_margin, right_margin;
3125 Объявляет — int min_n = 0x7fffffff, max_n = -0x7fffffff;
3126 Объявляет — int min_left = 0x7fffffff, max_left = -0x7fffffff;
3127 Объявляет — int min_right = 0x7fffffff, max_right = -0x7fffffff;
3128 Объявляет — stbir_edge edge = samp->edge;
3129 Объявляет — stbir__contributors* contributors = samp->contributors;
3130 Объявляет — int output_sub_size = samp->scale_info.output_sub_size;
3131 Объявляет — int input_full_size = samp->scale_info.input_full_size;
3132 Объявляет — int filter_pixel_margin = samp->filter_pixel_margin;
3134 Вызывает STBIR_ASSERT( samp->is_gather )
3136 Записывает в stop значение output_sub_size
3137 Цикл — for (j = 0; j < stop; j++ )
3139   Вызывает STBIR_ASSERT( contributors[j].n1 >= contributors[j].n0 )
3140   Если ( contributors[j].n0 < min_n )
3142     Записывает в min_n значение contributors[j].n0
3143     Записывает в stop значение j + filter_pixel_margin
3144     Если ( stop > output_sub_size )
3144       Записывает в stop значение output_sub_size
3148 Записывает в stop значение 0
3149 Цикл — for (j = output_sub_size - 1; j >= stop; j-- )
3151   Вызывает STBIR_ASSERT( contributors[j].n1 >= contributors[j].n0 )
3152   Если ( contributors[j].n1 > max_n )
3154     Записывает в max_n значение contributors[j].n1
3155     Записывает в stop значение j - filter_pixel_margin
3156     Если (stop<0)
3156       Записывает в stop значение 0
3160 Вызывает STBIR_ASSERT( scanline_extents->conservative.n0 <= min_n )
3161 Вызывает STBIR_ASSERT( scanline_extents->conservative.n1 >= max_n )
3164 Записывает в left_margin значение 0
3165 Если ( min_n < 0 )
3167   Записывает в left_margin значение -min_n
3168   Записывает в min_n значение 0
3171 Записывает в right_margin значение 0
3172 Если ( max_n >= input_full_size )
3174   Записывает в right_margin значение max_n - input_full_size + 1
3175   Записывает в max_n значение input_full_size - 1
3179 Записывает в scanline_extents->edge_sizes[0] значение left_margin
3180 Записывает в scanline_extents->edge_sizes[1] значение right_margin
3183 Записывает в scanline_extents->spans[0].n0 значение min_n
3184 Записывает в scanline_extents->spans[0].n1 значение max_n
3185 Записывает в scanline_extents->spans[0].pixel_offset_for_input значение min_n
3188 Записывает в scanline_extents->spans[1].n0 значение 0
3189 Записывает в scanline_extents->spans[1].n1 значение -1
3190 Записывает в scanline_extents->spans[1].pixel_offset_for_input значение 0
3193 Если ( edge == STBIR_EDGE_ZERO )
3194   Завершает вызов без значения
3197 Цикл — for( j = -left_margin ; j < 0 ; j++ )
3199   Объявляет — int p = stbir__edge_wrap( edge, j, input_full_size );
3200   Если ( p < min_left )
3201     Записывает в min_left значение p
3202   Если ( p > max_left )
3203     Записывает в max_left значение p
3206 Цикл — for( j = input_full_size ; j < (input_full_size + right_margin) ; j++ )
3208   Объявляет — int p = stbir__edge_wrap( edge, j, input_full_size );
3209   Если ( p < min_right )
3210     Записывает в min_right значение p
3211   Если ( p > max_right )
3212     Записывает в max_right значение p
3216 Если ( min_left != 0x7fffffff )
3218   Если ( ( ( min_left <= min_n ) && ( ( max_left + STBIR__MERGE_RUNS_PIXEL_THRESHOLD ) >= min_n ) ) || ( ( min_n <= min_left ) && ( ( max_n + STBIR__MERGE_RUNS_PIXEL_THRESHOLD ) >= max_left ) ) )
3221     Записывает в scanline_extents->spans[0].n0 значение min_n = stbir__min( min_n, min_left )
3222     Записывает в scanline_extents->spans[0].n1 значение max_n = stbir__max( max_n, max_left )
3223     Записывает в scanline_extents->spans[0].pixel_offset_for_input значение min_n
3224     Записывает в left_margin значение 0
3229 Если ( min_right != 0x7fffffff )
3231   Если ( ( ( min_right <= min_n ) && ( ( max_right + STBIR__MERGE_RUNS_PIXEL_THRESHOLD ) >= min_n ) ) || ( ( min_n <= min_right ) && ( ( max_n + STBIR__MERGE_RUNS_PIXEL_THRESHOLD ) >= max_right ) ) )
3234     Записывает в scanline_extents->spans[0].n0 значение min_n = stbir__min( min_n, min_right )
3235     Записывает в scanline_extents->spans[0].n1 значение max_n = stbir__max( max_n, max_right )
3236     Записывает в scanline_extents->spans[0].pixel_offset_for_input значение min_n
3237     Записывает в right_margin значение 0
3241 Вызывает STBIR_ASSERT( scanline_extents->conservative.n0 <= min_n )
3242 Вызывает STBIR_ASSERT( scanline_extents->conservative.n1 >= max_n )
3250 Если ( ( left_margin ) && ( min_left != 0x7fffffff ) )
3252   Объявляет — stbir__span * newspan = scanline_extents->spans + 1;
3253   Вызывает STBIR_ASSERT( right_margin == 0 )
3254   Если ( min_left < scanline_extents->spans[0].n0 )
3256     Записывает в scanline_extents->spans[1].pixel_offset_for_input значение scanline_extents->spans[0].n0
3257     Записывает в scanline_extents->spans[1].n0 значение scanline_extents->spans[0].n0
3258     Записывает в scanline_extents->spans[1].n1 значение scanline_extents->spans[0].n1
3259     Операция — --newspan
3261   Записывает в newspan->pixel_offset_for_input значение min_left
3262   Записывает в newspan->n0 значение -left_margin
3263   Записывает в newspan->n1 значение ( max_left - min_left ) - left_margin
3264   Записывает в scanline_extents->edge_sizes[0] значение 0
3267 Иначе
3268   Если ( ( right_margin ) && ( min_right != 0x7fffffff ) )
3270     Объявляет — stbir__span * newspan = scanline_extents->spans + 1;
3271     Если ( min_right < scanline_extents->spans[0].n0 )
3273       Записывает в scanline_extents->spans[1].pixel_offset_for_input значение scanline_extents->spans[0].n0
3274       Записывает в scanline_extents->spans[1].n0 значение scanline_extents->spans[0].n0
3275       Записывает в scanline_extents->spans[1].n1 значение scanline_extents->spans[0].n1
3276       Операция — --newspan
3278     Записывает в newspan->pixel_offset_for_input значение min_right
3279     Записывает в newspan->n0 значение scanline_extents->spans[1].n1 + 1
3280     Записывает в newspan->n1 значение scanline_extents->spans[1].n1 + 1 + ( max_right - min_right )
3281     Записывает в scanline_extents->edge_sizes[1] значение 0
3285 Если ( ( scanline_extents->spans[1].n1 > scanline_extents->spans[1].n0 ) && ( scanline_extents->spans[0].n0 > scanline_extents->spans[1].n0 ) )
3287   Объявляет — stbir__span tspan = scanline_extents->spans[0];
3288   Записывает в scanline_extents->spans[0] значение scanline_extents->spans[1]
3289   Записывает в scanline_extents->spans[1] значение tspan
```

<a id="sym-2106153"></a>

## stbir__calculate_in_pixel_range

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3293 · function

```
void stbir__calculate_in_pixel_range(int * first_pixel,int * last_pixel,float out_pixel_center,float out_filter_radius,float inv_scale,float out_shift,int input_size,stbir_edge edge)
```

AST · строки 3293–3316

```
3295 Объявляет — int first, last;
3296 Объявляет — float out_pixel_influence_lowerbound = out_pixel_center - out_filter_radius;
3297 Объявляет — float out_pixel_influence_upperbound = out_pixel_center + out_filter_radius;
3299 Объявляет — float in_pixel_influence_lowerbound = (out_pixel_influence_lowerbound + out_shift) * inv_scale;
3300 Объявляет — float in_pixel_influence_upperbound = (out_pixel_influence_upperbound + out_shift) * inv_scale;
3302 Записывает в first значение (int)(STBIR_FLOORF(in_pixel_influence_lowerbound + 0.5f))
3303 Записывает в last значение (int)(STBIR_FLOORF(in_pixel_influence_upperbound - 0.5f))
3304 Если ( last < first )
3304   Записывает в last значение first
3306 Если ( edge == STBIR_EDGE_WRAP )
3308   Если ( first < -input_size )
3309     Записывает в first значение -input_size
3310   Если ( last >= (input_size*2))
3311     Записывает в last значение (input_size*2) - 1
3314 Записывает в *first_pixel значение first
3315 Записывает в *last_pixel значение last
```

<a id="sym-2106154"></a>

## stbir__calculate_coefficients_for_gather_upsample

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3318 · function

```
void stbir__calculate_coefficients_for_gather_upsample(float out_filter_radius,stbir__kernel_callback * kernel,stbir__scale_info * scale_info,int num_contributors,stbir__contributors * contributors,float * coefficient_group,int coefficient_width,stbir_edge edge,void * user_data)
```

AST · строки 3318–3378

```
3320 Объявляет — int n, end;
3321 Объявляет — float inv_scale = scale_info->inv_scale;
3322 Объявляет — float out_shift = scale_info->pixel_shift;
3323 Объявляет — int input_size = scale_info->input_full_size;
3324 Объявляет — int numerator = scale_info->scale_numerator;
3325 Объявляет — int polyphase = ( ( scale_info->scale_is_rational ) && ( numerator < num_contributors ) );
3328 Записывает в end значение num_contributors
3328 Если ( polyphase )
3328   Записывает в end значение numerator
3329 Цикл — for (n = 0; n < end; n++)
3331   Объявляет — int i;
3332   Объявляет — int last_non_zero;
3333   Объявляет — float out_pixel_center = (float)n + 0.5f;
3334   Объявляет — float in_center_of_out = (out_pixel_center + out_shift) * inv_scale;
3336   Объявляет — int in_first_pixel, in_last_pixel;
3338   Вызывает stbir__calculate_in_pixel_range( &in_first_pixel, &in_last_pixel, out_pixel_center, out_filter_radius, inv_scale, out_shift, input_size, edge )
3342   Если ( ( in_last_pixel - in_first_pixel + 1 ) > coefficient_width )
3343     Записывает в in_last_pixel значение in_first_pixel + coefficient_width - 1
3345   Записывает в last_non_zero значение -1
3346   Цикл — for (i = 0; i <= in_last_pixel - in_first_pixel; i++)
3348     Объявляет — float in_pixel_center = (float)(i + in_first_pixel) + 0.5f;
3349     Объявляет — float coeff = kernel(in_center_of_out - in_pixel_center, inv_scale, user_data);
3352     Если ( ( ( coeff < stbir__small_float ) && ( coeff > -stbir__small_float ) ) )
3354       Если ( i == 0 )
3356         Вызывает STBIR_ASSERT ( ( in_last_pixel - in_first_pixel ) != 0 )
3357         Операция — ++in_first_pixel
3358         Операция — i--
3359         Переходит к следующей итерации — continue;
3361       Записывает в coeff значение 0
3363     Иначе
3364       Записывает в last_non_zero значение i
3366     Записывает в coefficient_group[i] значение coeff
3369   Записывает в in_last_pixel значение last_non_zero+in_first_pixel
3370   Записывает в contributors->n0 значение in_first_pixel
3371   Записывает в contributors->n1 значение in_last_pixel
3373   Вызывает STBIR_ASSERT(contributors->n1 >= contributors->n0)
3375   Операция — ++contributors
3376   Обновляет coefficient_group операцией += с coefficient_width
```

<a id="sym-2106155"></a>

## stbir__insert_coeff

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3380 · function

```
void stbir__insert_coeff(stbir__contributors * contribs,float * coeffs,int new_pixel,float new_coeff,int max_width)
```

AST · строки 3380–3420

```
3382 Если ( contribs->n1 < contribs->n0 )
3384   Записывает в contribs->n0 значение contribs->n1 = new_pixel
3385   Записывает в coeffs[0] значение new_coeff
3387 Иначе
3387   Если ( new_pixel <= contribs->n1 )
3389     Если ( new_pixel < contribs->n0 )
3391       Если ( ( contribs->n1 - new_pixel + 1 ) <= max_width )
3393         Объявляет — int j, o = contribs->n0 - new_pixel;
3394         Цикл — for ( j = contribs->n1 - contribs->n0 ; j >= 0 ; j-- )
3395           Записывает в coeffs[ j + o ] значение coeffs[ j ]
3396         Цикл — for ( j = 1 ; j < o ; j++ )
3397           Записывает в coeffs[ j ] значение 0
3398         Записывает в coeffs[ 0 ] значение new_coeff
3399         Записывает в contribs->n0 значение new_pixel
3402     Иначе
3405       Обновляет coeffs[ new_pixel - contribs->n0 ] операцией += с new_coeff
3408   Иначе
3410     Если ( ( new_pixel - contribs->n0 + 1 ) <= max_width )
3412       Объявляет — int j, e = new_pixel - contribs->n0;
3413       Цикл — for( j = ( contribs->n1 - contribs->n0 ) + 1 ; j < e ; j++ ) // clear in-betweens coeffs if there are any
3414         Записывает в coeffs[j] значение 0
3416       Записывает в coeffs[ e ] значение new_coeff
3417       Записывает в contribs->n1 значение new_pixel
```

<a id="sym-2106156"></a>

## stbir__calculate_out_pixel_range

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3422 · function

```
void stbir__calculate_out_pixel_range(int * first_pixel,int * last_pixel,float in_pixel_center,float in_pixels_radius,float scale,float out_shift,int out_size)
```

AST · строки 3422–3437

```
3424 Объявляет — float in_pixel_influence_lowerbound = in_pixel_center - in_pixels_radius;
3425 Объявляет — float in_pixel_influence_upperbound = in_pixel_center + in_pixels_radius;
3426 Объявляет — float out_pixel_influence_lowerbound = in_pixel_influence_lowerbound * scale - out_shift;
3427 Объявляет — float out_pixel_influence_upperbound = in_pixel_influence_upperbound * scale - out_shift;
3428 Объявляет — int out_first_pixel = (int)(STBIR_FLOORF(out_pixel_influence_lowerbound + 0.5f));
3429 Объявляет — int out_last_pixel = (int)(STBIR_FLOORF(out_pixel_influence_upperbound - 0.5f));
3431 Если ( out_first_pixel < 0 )
3432   Записывает в out_first_pixel значение 0
3433 Если ( out_last_pixel >= out_size )
3434   Записывает в out_last_pixel значение out_size - 1
3435 Записывает в *first_pixel значение out_first_pixel
3436 Записывает в *last_pixel значение out_last_pixel
```

<a id="sym-2106157"></a>

## stbir__calculate_coefficients_for_gather_downsample

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3439 · function

```
void stbir__calculate_coefficients_for_gather_downsample(int start,int end,float in_pixels_radius,stbir__kernel_callback * kernel,stbir__scale_info * scale_info,int coefficient_width,int num_contributors,stbir__contributors * contributors,float * coefficient_group,void * user_data)
```

AST · строки 3439–3515

```
3441 Объявляет — int in_pixel;
3442 Объявляет — int i;
3443 Объявляет — int first_out_inited = -1;
3444 Объявляет — float scale = scale_info->scale;
3445 Объявляет — float out_shift = scale_info->pixel_shift;
3446 Объявляет — int out_size = scale_info->output_sub_size;
3447 Объявляет — int numerator = scale_info->scale_numerator;
3448 Объявляет — int polyphase = ( ( scale_info->scale_is_rational ) && ( numerator < out_size ) );
3450 Вызывает STBIR__UNUSED(num_contributors)
3453 Цикл — for (in_pixel = start; in_pixel < end; in_pixel++)
3455   Объявляет — float in_pixel_center = (float)in_pixel + 0.5f;
3456   Объявляет — float out_center_of_in = in_pixel_center * scale - out_shift;
3457   Объявляет — int out_first_pixel, out_last_pixel;
3459   Вызывает stbir__calculate_out_pixel_range( &out_first_pixel, &out_last_pixel, in_pixel_center, in_pixels_radius, scale, out_shift, out_size )
3461   Если ( out_first_pixel > out_last_pixel )
3462     Переходит к следующей итерации — continue;
3465   Если ( polyphase )
3468     Если ( out_first_pixel == numerator )
3469       Выходит из ближайшего цикла или switch — break;
3472     Если ( out_last_pixel >= numerator )
3473       Записывает в out_last_pixel значение numerator - 1
3476   Цикл — for (i = 0; i <= out_last_pixel - out_first_pixel; i++)
3478     Объявляет — float out_pixel_center = (float)(i + out_first_pixel) + 0.5f;
3479     Объявляет — float x = out_pixel_center - out_center_of_in;
3480     Объявляет — float coeff = kernel(x, scale, user_data) * scale;
3483     Если ( ( ( coeff < stbir__small_float ) && ( coeff > -stbir__small_float ) ) )
3484       Записывает в coeff значение 0.0f
3487     Объявляет — int out = i + out_first_pixel;
3488     Объявляет — float * coeffs = coefficient_group + out * coefficient_width;
3489     Объявляет — stbir__contributors * contribs = contributors + out;
3492     Если ( out > first_out_inited )
3494       Вызывает STBIR_ASSERT( out == ( first_out_inited + 1 ) )
3495       Записывает в first_out_inited значение out
3496       Записывает в contribs->n0 значение in_pixel
3497       Записывает в contribs->n1 значение in_pixel
3498       Записывает в coeffs[0] значение coeff
3500     Иначе
3503       Если ( coeffs[0] == 0.0f )
3505         Вызывает STBIR_ASSERT( ( in_pixel - contribs->n0 ) == 1 )
3506         Записывает в contribs->n0 значение in_pixel
3508       Записывает в contribs->n1 значение in_pixel
3509       Вызывает STBIR_ASSERT( ( in_pixel - contribs->n0 ) < coefficient_width )
3510       Записывает в coeffs[in_pixel - contribs->n0] значение coeff
```

<a id="sym-2106158"></a>

## stbir__cleanup_gathered_coefficients

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3523 · function

```
void stbir__cleanup_gathered_coefficients(stbir_edge edge,stbir__filter_extent_info * filter_info,stbir__scale_info * scale_info,int num_contributors,stbir__contributors * contributors,float * coefficient_group,int coefficient_width)
```

AST · строки 3523–3692

```
3525 Объявляет — int input_size = scale_info->input_full_size;
3526 Объявляет — int input_last_n1 = input_size - 1;
3527 Объявляет — int n, end;
3528 Объявляет — int lowest = 0x7fffffff;
3529 Объявляет — int highest = -0x7fffffff;
3530 Объявляет — int widest = -1;
3531 Объявляет — int numerator = scale_info->scale_numerator;
3532 Объявляет — int denominator = scale_info->scale_denominator;
3533 Объявляет — int polyphase = ( ( scale_info->scale_is_rational ) && ( numerator < num_contributors ) );
3534 Объявляет — float * coeffs;
3535 Объявляет — stbir__contributors * contribs;
3538 Записывает в coeffs значение coefficient_group
3539 Записывает в contribs значение contributors
3540 Записывает в end значение num_contributors
3540 Если ( polyphase )
3540   Записывает в end значение numerator
3541 Цикл — for (n = 0; n < end; n++)
3543   Объявляет — int i;
3544   Объявляет — STBIR_RENORM_TYPE filter_scale, total_filter = 0;
3545   Объявляет — int e;
3548   Записывает в e значение contribs->n1 - contribs->n0
3549   Цикл — for( i = 0 ; i <= e ; i++ )
3551     Обновляет total_filter операцией += с (STBIR_RENORM_TYPE) coeffs[i]
3552     Вызывает STBIR_ASSERT( ( coeffs[i] >= -2.0f ) && ( coeffs[i] <= 2.0f ) )
3556   Если ( ( total_filter < stbir__small_float ) && ( total_filter > -stbir__small_float ) )
3559     Записывает в contribs->n1 значение contribs->n0
3560     Записывает в coeffs[0] значение 0.0f
3562   Иначе
3565     Если ( ( total_filter < (1.0f-stbir__small_float) ) || ( total_filter > (1.0f+stbir__small_float) ) )
3567       Записывает в filter_scale значение ((STBIR_RENORM_TYPE)1.0) / total_filter
3570       Цикл — for (i = 0; i <= e; i++)
3571         Записывает в coeffs[i] значение (float) ( coeffs[i] * filter_scale )
3574   Операция — ++contribs
3575   Обновляет coeffs операцией += с coefficient_width
3580 Если ( polyphase )
3582   Объявляет — stbir__contributors * prev_contribs = contributors;
3583   Объявляет — stbir__contributors * cur_contribs = contributors + numerator;
3585   Цикл — for( n = numerator ; n < num_contributors ; n++ )
3587     Записывает в cur_contribs->n0 значение prev_contribs->n0 + denominator
3588     Записывает в cur_contribs->n1 значение prev_contribs->n1 + denominator
3589     Операция — ++cur_contribs
3590     Операция — ++prev_contribs
3592   Вызывает stbir_overlapping_memcpy( coefficient_group + numerator * coefficient_width, coefficient_group, ( num_contributors - numerator ) * coefficient_width * sizeof( coeffs[ 0 ] ) )
3595 Записывает в coeffs значение coefficient_group
3596 Записывает в contribs значение contributors
3598 Цикл — for (n = 0; n < num_contributors; n++)
3600   Объявляет — int i;
3603   Если ( edge == STBIR_EDGE_ZERO )
3606     Если ( contribs->n1 > input_last_n1 )
3607       Записывает в contribs->n1 значение input_last_n1
3610     Если ( contribs->n0 < 0 )
3612       Объявляет — int j, left, skips = 0;
3614       Записывает в skips значение -contribs->n0
3615       Записывает в contribs->n0 значение 0
3618       Записывает в left значение contribs->n1 - contribs->n0 + 1
3619       Если ( left > 0 )
3621         Цикл — for( j = 0 ; j < left ; j++ )
3622           Записывает в coeffs[ j ] значение coeffs[ j + skips ]
3626   Иначе
3626     Если ( ( edge == STBIR_EDGE_CLAMP ) || ( edge == STBIR_EDGE_REFLECT ) )
3631       Если ( contribs->n1 > input_last_n1 )
3633         Объявляет — int start = contribs->n0;
3634         Объявляет — int endi = contribs->n1;
3635         Записывает в contribs->n1 значение input_last_n1
3636         Цикл — for( i = input_size; i <= endi; i++ )
3637           Вызывает stbir__insert_coeff( contribs, coeffs, stbir__edge_wrap_slow[edge]( i, input_size ), coeffs[i-start], coefficient_width )
3641       Если ( contribs->n0 < 0 )
3643         Объявляет — int save_n0;
3644         Объявляет — float save_n0_coeff;
3645         Объявляет — float * c = coeffs - ( contribs->n0 + 1 );
3648         Цикл — for( i = -1 ; i > contribs->n0 ; i-- )
3649           Вызывает stbir__insert_coeff( contribs, coeffs, stbir__edge_wrap_slow[edge]( i, input_size ), *c--, coefficient_width )
3650         Записывает в save_n0 значение contribs->n0
3651         Записывает в save_n0_coeff значение c[0]
3654         Записывает в contribs->n0 значение 0
3655         Цикл — for(i = 0 ; i <= contribs->n1 ; i++ )
3656           Записывает в coeffs[i] значение coeffs[i-save_n0]
3659         Вызывает stbir__insert_coeff( contribs, coeffs, stbir__edge_wrap_slow[edge]( save_n0, input_size ), save_n0_coeff, coefficient_width )
3663   Если ( contribs->n0 <= contribs->n1 )
3665     Объявляет — int diff = contribs->n1 - contribs->n0 + 1;
3666     Цикл с условием — while ( diff && ( coeffs[ diff-1 ] == 0.0f ) )
3667       Операция — --diff
3669     Записывает в contribs->n1 значение contribs->n0 + diff - 1
3671     Если ( contribs->n0 <= contribs->n1 )
3673       Если ( contribs->n0 < lowest )
3674         Записывает в lowest значение contribs->n0
3675       Если ( contribs->n1 > highest )
3676         Записывает в highest значение contribs->n1
3677       Если ( diff > widest )
3678         Записывает в widest значение diff
3682     Цикл — for( i = diff ; i < coefficient_width ; i++ )
3683       Записывает в coeffs[i] значение 0.0f
3686   Операция — ++contribs
3687   Обновляет coeffs операцией += с coefficient_width
3689 Записывает в filter_info->lowest значение lowest
3690 Записывает в filter_info->highest значение highest
3691 Записывает в filter_info->widest значение widest
```

<a id="sym-2106159"></a>

## stbir__pack_coefficients

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3696 · function

```
int stbir__pack_coefficients(int num_contributors,stbir__contributors * contributors,float * coefficents,int coefficient_width,int widest,int row0,int row1)
```

AST с фрагментами · строки 3696–3929

```
3698 Операция — #define STBIR_MOVE_1( dest, src ) { STBIR_NO_UNROLL(dest); ((stbir_uint32*)(dest))[0] = ((stbir_uint32*)(src))[0]; }
3699 Операция — #define STBIR_MOVE_2( dest, src ) { STBIR_NO_UNROLL(dest); ((stbir_uint64*)(dest))[0] = ((stbir_uint64*)(src))[0]; }
3700 Ветка препроцессора — #ifdef STBIR_SIMD
3701   Операция — #define STBIR_MOVE_4( dest, src ) { stbir__simdf t; STBIR_NO_UNROLL(dest); stbir__simdf_load( t, src ); stbir__simdf_store( dest, t ); }
3702   Ветка препроцессора — #else
3703     Операция — #define STBIR_MOVE_4( dest, src ) { STBIR_NO_UNROLL(dest); ((stbir_uint64*)(dest))[0] = ((stbir_uint64*)(src))[0]; ((stbir_uint64*)(dest))[1] = ((stbir_uint64*)(src))[1]; }
3706 Объявляет — int row_end = row1 + 1;
3707 Вызывает STBIR__UNUSED( row0 )
3709 Если ( coefficient_width != widest )
3711   Объявляет — float * pc = coefficents;
3712   Объявляет — float * coeffs = coefficents;
3713   Объявляет — float * pc_end = coefficents + num_contributors * widest;
3714   Выбор ветви — switch( widest )
3716     Ветка 1
3717       Объявляет — STBIR_NO_UNROLL_LOOP_START do { STBIR_MOVE_1( pc, coeffs );
3720       Операция — ++pc
3721       Обновляет coeffs операцией += с coefficient_width
3722   Цикл с условием — while ( pc < pc_end )
3722     Операция — ;
3723   Выходит из ближайшего цикла или switch — break;
3724   Ветка 2
3725     Объявляет — STBIR_NO_UNROLL_LOOP_START do { STBIR_MOVE_2( pc, coeffs );
3728     Обновляет pc операцией += с 2
3729     Обновляет coeffs операцией += с coefficient_width
3730 Цикл с условием — while ( pc < pc_end )
3730   Операция — ;
3731 Выходит из ближайшего цикла или switch — break;
3732 Ветка 3
3733   Объявляет — STBIR_NO_UNROLL_LOOP_START do { STBIR_MOVE_2( pc, coeffs );
3736   Вызывает STBIR_MOVE_1( pc+2, coeffs+2 )
3737   Обновляет pc операцией += с 3
3738   Обновляет coeffs операцией += с coefficient_width
```

<a id="sym-2106160"></a>

## stbir__calculate_filters

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 3931 · function

```
void stbir__calculate_filters(stbir__sampler * samp,stbir__sampler * other_axis_for_pivot,void * user_data STBIR_ONLY_PROFILE_BUILD_GET_INFO)
```

AST · строки 3931–4070

```
3933 Объявляет — int n;
3934 Объявляет — float scale = samp->scale_info.scale;
3935 Объявляет — stbir__kernel_callback * kernel = samp->filter_kernel;
3936 Объявляет — stbir__support_callback * support = samp->filter_support;
3937 Объявляет — float inv_scale = samp->scale_info.inv_scale;
3938 Объявляет — int input_full_size = samp->scale_info.input_full_size;
3939 Объявляет — int gather_num_contributors = samp->num_contributors;
3940 Объявляет — stbir__contributors* gather_contributors = samp->contributors;
3941 Объявляет — float * gather_coeffs = samp->coefficients;
3942 Объявляет — int gather_coefficient_width = samp->coefficient_width;
3944 Выбор ветви — switch ( samp->is_gather )
3946   Ветка 1
3948     Объявляет — float out_pixels_radius = support(inv_scale,user_data) * scale;
3950     Вызывает stbir__calculate_coefficients_for_gather_upsample( out_pixels_radius, kernel, &samp->scale_info, gather_num_contributors, gather_contributors, gather_coeffs, gather_coefficient_width, samp->edge, user_data )
3952     Вызывает STBIR_PROFILE_BUILD_START( cleanup )
3953     Вызывает stbir__cleanup_gathered_coefficients( samp->edge, &samp->extent_info, &samp->scale_info, gather_num_contributors, gather_contributors, gather_coeffs, gather_coefficient_width )
3954     Вызывает STBIR_PROFILE_BUILD_END( cleanup )
3956     Выходит из ближайшего цикла или switch — break;
3958   Ветка 0
3959   Ветка 2
3961     Объявляет — float in_pixels_radius = support(scale,user_data) * inv_scale;
3962     Объявляет — int filter_pixel_margin = samp->filter_pixel_margin;
3963     Объявляет — int input_end = input_full_size + filter_pixel_margin;
3966     Если ( !samp->is_gather )
3970       Если ( other_axis_for_pivot )
3972         Записывает в gather_contributors значение other_axis_for_pivot->contributors
3973         Записывает в gather_coeffs значение other_axis_for_pivot->coefficients
3974         Записывает в gather_coefficient_width значение other_axis_for_pivot->coefficient_width
3975         Записывает в gather_num_contributors значение other_axis_for_pivot->num_contributors
3976         Записывает в samp->extent_info.lowest значение other_axis_for_pivot->extent_info.lowest
3977         Записывает в samp->extent_info.highest значение other_axis_for_pivot->extent_info.highest
3978         Записывает в samp->extent_info.widest значение other_axis_for_pivot->extent_info.widest
3979         Переходит к метке — goto jump_right_to_pivot;
3982       Записывает в gather_contributors значение samp->gather_prescatter_contributors
3983       Записывает в gather_coeffs значение samp->gather_prescatter_coefficients
3984       Записывает в gather_coefficient_width значение samp->gather_prescatter_coefficient_width
3985       Записывает в gather_num_contributors значение samp->gather_prescatter_num_contributors
3988     Вызывает stbir__calculate_coefficients_for_gather_downsample( -filter_pixel_margin, input_end, in_pixels_radius, kernel, &samp->scale_info, gather_coefficient_width, gather_num_contributors, gather_contributors, gather_coeffs, user_data )
3990     Вызывает STBIR_PROFILE_BUILD_START( cleanup )
3991     Вызывает stbir__cleanup_gathered_coefficients( samp->edge, &samp->extent_info, &samp->scale_info, gather_num_contributors, gather_contributors, gather_coeffs, gather_coefficient_width )
3992     Вызывает STBIR_PROFILE_BUILD_END( cleanup )
3994     Если ( !samp->is_gather )
3997       Объявляет — stbir__contributors * scatter_contributors;
3998       Объявляет — int highest_set;
4000       Операция — jump_right_to_pivot: STBIR_PROFILE_BUILD_START( pivot );
4004       Записывает в highest_set значение (-filter_pixel_margin) - 1
4005       Цикл — for (n = 0; n < gather_num_contributors; n++)
4007         Объявляет — int k;
4008         Объявляет — int gn0 = gather_contributors->n0, gn1 = gather_contributors->n1;
4009         Объявляет — int scatter_coefficient_width = samp->coefficient_width;
4010         Объявляет — float * scatter_coeffs = samp->coefficients + ( gn0 + filter_pixel_margin ) * scatter_coefficient_width;
4011         Объявляет — float * g_coeffs = gather_coeffs;
4012         Записывает в scatter_contributors значение samp->contributors + ( gn0 + filter_pixel_margin )
4014         Цикл — for (k = gn0 ; k <= gn1 ; k++ )
4016           Объявляет — float gc = *g_coeffs++;
4020           Если ( ( ( gc >= stbir__small_float ) || ( gc <= -stbir__small_float ) ) )
4022             Если ( ( k > highest_set ) || ( scatter_contributors->n0 > scatter_contributors->n1 ) )
4026               Объявляет — stbir__contributors * clear_contributors = samp->contributors + ( highest_set + filter_pixel_margin + 1);
4027               Цикл с условием — while ( clear_contributors < scatter_contributors )
4029                 Записывает в clear_contributors->n0 значение 0
4030                 Записывает в clear_contributors->n1 значение -1
4031                 Операция — ++clear_contributors
4034               Записывает в scatter_contributors->n0 значение n
4035               Записывает в scatter_contributors->n1 значение n
4036               Записывает в scatter_coeffs[0] значение gc
4037               Записывает в highest_set значение k
4039             Иначе
4041               Вызывает stbir__insert_coeff( scatter_contributors, scatter_coeffs, n, gc, scatter_coefficient_width )
4043             Вызывает STBIR_ASSERT( ( scatter_contributors->n1 - scatter_contributors->n0 + 1 ) <= scatter_coefficient_width )
4045           Операция — ++scatter_contributors
4046           Обновляет scatter_coeffs операцией += с scatter_coefficient_width
4049         Операция — ++gather_contributors
4050         Обновляет gather_coeffs операцией += с gather_coefficient_width
4055       Объявляет — stbir__contributors * clear_contributors = samp->contributors + ( highest_set + filter_pixel_margin + 1);
4056       Объявляет — stbir__contributors * end_contributors = samp->contributors + samp->num_contributors;
4057       Цикл с условием — while ( clear_contributors < end_contributors )
4059         Записывает в clear_contributors->n0 значение 0
4060         Записывает в clear_contributors->n1 значение -1
4061         Операция — ++clear_contributors
4065       Вызывает STBIR_PROFILE_BUILD_END( pivot )
4068     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2106161"></a>

## stbir__fancy_alpha_weight_4ch

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 4138 · function

```
void stbir__fancy_alpha_weight_4ch(float * out_buffer,int width_times_channels)
```

AST с фрагментами · строки 4138–4232

```
4140 Объявляет — float STBIR_STREAMOUT_PTR(*) out = out_buffer;
4141 Объявляет — float const * end_decode = out_buffer + ( width_times_channels / 4 ) * 7;
4142 Объявляет — float STBIR_STREAMOUT_PTR(*) decode = (float*)end_decode - width_times_channels;
4146 Ветка препроцессора — #ifdef STBIR_SIMD
4148   Ветка препроцессора — #ifdef STBIR_SIMD8
4149     Обновляет decode операцией += с 16
4150     Объявляет — STBIR_NO_UNROLL_LOOP_START while ( decode <= end_decode )
4153     Объявляет — stbir__simdf8 d0,d1,a0,a1,p0,p1;
4154     Вызывает STBIR_NO_UNROLL(decode)
4155     Вызывает stbir__simdf8_load( d0, decode-16 )
4156     Вызывает stbir__simdf8_load( d1, decode-16+8 )
4157     Вызывает stbir__simdf8_0123to33333333( a0, d0 )
4158     Вызывает stbir__simdf8_0123to33333333( a1, d1 )
4159     Вызывает stbir__simdf8_mult( p0, a0, d0 )
4160     Вызывает stbir__simdf8_mult( p1, a1, d1 )
4161     Вызывает stbir__simdf8_bot4s( a0, d0, p0 )
4162     Вызывает stbir__simdf8_bot4s( a1, d1, p1 )
4163     Вызывает stbir__simdf8_top4s( d0, d0, p0 )
4164     Вызывает stbir__simdf8_top4s( d1, d1, p1 )
4165     Вызывает stbir__simdf8_store ( out, a0 )
4166     Вызывает stbir__simdf8_store ( out+7, d0 )
4167     Вызывает stbir__simdf8_store ( out+14, a1 )
4168     Вызывает stbir__simdf8_store ( out+21, d1 )
4169     Обновляет decode операцией += с 16
4170     Обновляет out операцией += с 28
4172     Обновляет decode операцией -= с 16
4173     Ветка препроцессора — #else
4174       Обновляет decode операцией += с 8
4175       Объявляет — STBIR_NO_UNROLL_LOOP_START while ( decode <= end_decode )
4178       Объявляет — stbir__simdf d0,a0,d1,a1,p0,p1;
4179       Вызывает STBIR_NO_UNROLL(decode)
4180       Вызывает stbir__simdf_load( d0, decode-8 )
4181       Вызывает stbir__simdf_load( d1, decode-8+4 )
4182       Вызывает stbir__simdf_0123to3333( a0, d0 )
4183       Вызывает stbir__simdf_0123to3333( a1, d1 )
4184       Вызывает stbir__simdf_mult( p0, a0, d0 )
4185       Вызывает stbir__simdf_mult( p1, a1, d1 )
4186       Вызывает stbir__simdf_store ( out, d0 )
4187       Вызывает stbir__simdf_store ( out+4, p0 )
4188       Вызывает stbir__simdf_store ( out+7, d1 )
4189       Вызывает stbir__simdf_store ( out+7+4, p1 )
4190       Обновляет decode операцией += с 8
4191       Обновляет out операцией += с 14
4193       Обновляет decode операцией -= с 8
4197   Ветка препроцессора — #ifdef STBIR_SIMD8
4198     Объявляет — STBIR_NO_UNROLL_LOOP_START while ( decode < end_decode )
4200     Ветка препроцессора — #else
4201       Если ( decode < end_decode )
4201         Операция — 
4204   Объявляет — stbir__simdf d,a,p;
4205   Вызывает STBIR_NO_UNROLL(decode)
4206   Вызывает stbir__simdf_load( d, decode )
4207   Вызывает stbir__simdf_0123to3333( a, d )
4208   Вызывает stbir__simdf_mult( p, a, d )
4209   Вызывает stbir__simdf_store ( out, d )
4210   Вызывает stbir__simdf_store ( out+4, p )
4211   Обновляет decode операцией += с 4
4212   Обновляет out операцией += с 7
4215   Ветка препроцессора — #else
4217     Цикл с условием — while( decode < end_decode )
4219       Объявляет — float r = decode[0], g = decode[1], b = decode[2], alpha = decode[3];
4220       Записывает в out[0] значение r
4221       Записывает в out[1] значение g
4222       Записывает в out[2] значение b
4223       Записывает в out[3] значение alpha
4224       Записывает в out[4] значение r * alpha
4225       Записывает в out[5] значение g * alpha
4226       Записывает в out[6] значение b * alpha
4227       Обновляет out операцией += с 7
4228       Обновляет decode операцией += с 4
```

<a id="sym-2106162"></a>

## stbir__fancy_alpha_weight_2ch

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 4234 · function

```
void stbir__fancy_alpha_weight_2ch(float * out_buffer,int width_times_channels)
```

AST с фрагментами · строки 4234–4302

```
4236 Объявляет — float STBIR_STREAMOUT_PTR(*) out = out_buffer;
4237 Объявляет — float const * end_decode = out_buffer + ( width_times_channels / 2 ) * 3;
4238 Объявляет — float STBIR_STREAMOUT_PTR(*) decode = (float*)end_decode - width_times_channels;
4242 Ветка препроцессора — #ifdef STBIR_SIMD
4244   Обновляет decode операцией += с 8
4245   Если ( decode <= end_decode )
4247     Вложенное определение — STBIR_NO_UNROLL_LOOP_START
4286     Цикл с условием — while ( decode <= end_decode )
4286       Операция — ;
4288   Обновляет decode операцией -= с 8
4291 Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( decode < end_decode )
4294 Объявляет — float x = decode[0], y = decode[1];
4295 Вызывает STBIR_SIMD_NO_UNROLL(decode)
4296 Записывает в out[0] значение x
4297 Записывает в out[1] значение y
4298 Записывает в out[2] значение x * y
4299 Обновляет out операцией += с 3
4300 Обновляет decode операцией += с 2
```

<a id="sym-2106163"></a>

## stbir__fancy_alpha_unweight_4ch

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 4304 · function

```
void stbir__fancy_alpha_unweight_4ch(float * encode_buffer,int width_times_channels)
```

AST с фрагментами · строки 4304–4351

```
4306 Объявляет — float STBIR_SIMD_STREAMOUT_PTR(*) encode = encode_buffer;
4307 Объявляет — float STBIR_SIMD_STREAMOUT_PTR(*) input = encode_buffer;
4308 Объявляет — float const * end_output = encode_buffer + width_times_channels;
4312 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
4350 Цикл с условием — while ( encode < end_output )
4350   Операция — ;
```

<a id="sym-2106164"></a>

## stbir__fancy_alpha_unweight_2ch

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 4354 · function

```
void stbir__fancy_alpha_unweight_2ch(float * encode_buffer,int width_times_channels)
```

AST с фрагментами · строки 4354–4370

```
4356 Объявляет — float STBIR_SIMD_STREAMOUT_PTR(*) encode = encode_buffer;
4357 Объявляет — float STBIR_SIMD_STREAMOUT_PTR(*) input = encode_buffer;
4358 Объявляет — float const * end_output = encode_buffer + width_times_channels;
4360 Тело цикла — do
4361   Объявляет — float alpha = input[1];
4362   Записывает в encode[0] значение input[0]
4363   Если ( alpha >= stbir__small_float )
4364     Записывает в encode[0] значение input[2] / alpha
4365   Записывает в encode[1] значение alpha
4367   Обновляет input операцией += с 3
4368   Обновляет encode операцией += с 2
4360 Условие продолжения — ( encode < end_output )
```

<a id="sym-2106165"></a>

## stbir__simple_alpha_weight_4ch

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 4372 · function

```
void stbir__simple_alpha_weight_4ch(float * decode_buffer,int width_times_channels)
```

AST с фрагментами · строки 4372–4426

```
4374 Объявляет — float STBIR_STREAMOUT_PTR(*) decode = decode_buffer;
4375 Объявляет — float const * end_decode = decode_buffer + width_times_channels;
4377 Ветка препроцессора — #ifdef STBIR_SIMD
4379   Обновляет decode операцией += с 2 * stbir__simdfX_float_count
4380   Объявляет — STBIR_NO_UNROLL_LOOP_START while ( decode <= end_decode )
4383   Объявляет — stbir__simdfX d0,a0,d1,a1;
4384   Вызывает STBIR_NO_UNROLL(decode)
4385   Вызывает stbir__simdfX_load( d0, decode-2*stbir__simdfX_float_count )
4386   Вызывает stbir__simdfX_load( d1, decode-2*stbir__simdfX_float_count+stbir__simdfX_float_count )
4387   Вызывает stbir__simdfX_aaa1( a0, d0, STBIR_onesX )
4388   Вызывает stbir__simdfX_aaa1( a1, d1, STBIR_onesX )
4389   Вызывает stbir__simdfX_mult( d0, d0, a0 )
4390   Вызывает stbir__simdfX_mult( d1, d1, a1 )
4391   Вызывает stbir__simdfX_store ( decode-2*stbir__simdfX_float_count, d0 )
4392   Вызывает stbir__simdfX_store ( decode-2*stbir__simdfX_float_count+stbir__simdfX_float_count, d1 )
4393   Обновляет decode операцией += с 2 * stbir__simdfX_float_count
4395   Обновляет decode операцией -= с 2 * stbir__simdfX_float_count
4398   Ветка препроцессора — #ifdef STBIR_SIMD8
4399     Объявляет — STBIR_NO_UNROLL_LOOP_START while ( decode < end_decode )
4401     Ветка препроцессора — #else
4402       Если ( decode < end_decode )
4402         Операция — 
4405   Объявляет — stbir__simdf d,a;
4406   Вызывает stbir__simdf_load( d, decode )
4407   Вызывает stbir__simdf_aaa1( a, d, STBIR__CONSTF(STBIR_ones) )
4408   Вызывает stbir__simdf_mult( d, d, a )
4409   Вызывает stbir__simdf_store ( decode, d )
4410   Обновляет decode операцией += с 4
4414   Ветка препроцессора — #else
4416     Цикл с условием — while( decode < end_decode )
4418       Объявляет — float alpha = decode[3];
4419       Обновляет decode[0] операцией *= с alpha
4420       Обновляет decode[1] операцией *= с alpha
4421       Обновляет decode[2] операцией *= с alpha
4422       Обновляет decode операцией += с 4
```

<a id="sym-2106166"></a>

## stbir__simple_alpha_weight_2ch

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 4428 · function

```
void stbir__simple_alpha_weight_2ch(float * decode_buffer,int width_times_channels)
```

AST с фрагментами · строки 4428–4461

```
4430 Объявляет — float STBIR_STREAMOUT_PTR(*) decode = decode_buffer;
4431 Объявляет — float const * end_decode = decode_buffer + width_times_channels;
4433 Ветка препроцессора — #ifdef STBIR_SIMD
4434   Обновляет decode операцией += с 2 * stbir__simdfX_float_count
4435   Объявляет — STBIR_NO_UNROLL_LOOP_START while ( decode <= end_decode )
4438   Объявляет — stbir__simdfX d0,a0,d1,a1;
4439   Вызывает STBIR_NO_UNROLL(decode)
4440   Вызывает stbir__simdfX_load( d0, decode-2*stbir__simdfX_float_count )
4441   Вызывает stbir__simdfX_load( d1, decode-2*stbir__simdfX_float_count+stbir__simdfX_float_count )
4442   Вызывает stbir__simdfX_a1a1( a0, d0, STBIR_onesX )
4443   Вызывает stbir__simdfX_a1a1( a1, d1, STBIR_onesX )
4444   Вызывает stbir__simdfX_mult( d0, d0, a0 )
4445   Вызывает stbir__simdfX_mult( d1, d1, a1 )
4446   Вызывает stbir__simdfX_store ( decode-2*stbir__simdfX_float_count, d0 )
4447   Вызывает stbir__simdfX_store ( decode-2*stbir__simdfX_float_count+stbir__simdfX_float_count, d1 )
4448   Обновляет decode операцией += с 2 * stbir__simdfX_float_count
4450   Обновляет decode операцией -= с 2 * stbir__simdfX_float_count
4453 Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( decode < end_decode )
4456 Объявляет — float alpha = decode[1];
4457 Вызывает STBIR_SIMD_NO_UNROLL(decode)
4458 Обновляет decode[0] операцией *= с alpha
4459 Обновляет decode операцией += с 2
```

<a id="sym-2106167"></a>

## stbir__simple_alpha_unweight_4ch

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 4463 · function

```
void stbir__simple_alpha_unweight_4ch(float * encode_buffer,int width_times_channels)
```

AST с фрагментами · строки 4463–4494

```
4465 Объявляет — float STBIR_SIMD_STREAMOUT_PTR(*) encode = encode_buffer;
4466 Объявляет — float const * end_output = encode_buffer + width_times_channels;
4468 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
4493 Цикл с условием — while ( encode < end_output )
4493   Операция — ;
```

<a id="sym-2106168"></a>

## stbir__simple_alpha_unweight_2ch

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 4496 · function

```
void stbir__simple_alpha_unweight_2ch(float * encode_buffer,int width_times_channels)
```

AST с фрагментами · строки 4496–4507

```
4498 Объявляет — float STBIR_SIMD_STREAMOUT_PTR(*) encode = encode_buffer;
4499 Объявляет — float const * end_output = encode_buffer + width_times_channels;
4501 Тело цикла — do
4502   Объявляет — float alpha = encode[1];
4503   Если ( alpha >= stbir__small_float )
4504     Обновляет encode[0] операцией /= с alpha
4505   Обновляет encode операцией += с 2
4501 Условие продолжения — ( encode < end_output )
```

<a id="sym-2106169"></a>

## stbir__simple_flip_3ch

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 4511 · function

```
void stbir__simple_flip_3ch(float * decode_buffer,int width_times_channels)
```

AST с фрагментами · строки 4511–4606

```
4513 Объявляет — float STBIR_STREAMOUT_PTR(*) decode = decode_buffer;
4514 Объявляет — float const * end_decode = decode_buffer + width_times_channels;
4516 Ветка препроцессора — #ifdef STBIR_SIMD
4517   Ветка препроцессора — #ifdef stbir__simdf_swiz2 // do we have two argument swizzles?
4518     Обновляет end_decode операцией -= с 12
4519     Объявляет — STBIR_NO_UNROLL_LOOP_START while( decode <= end_decode )
4523     Объявляет — stbir__simdf a,b,c,na,nb;
4524     Вызывает STBIR_SIMD_NO_UNROLL(decode)
4525     Вызывает stbir__simdf_load( a, decode )
4526     Вызывает stbir__simdf_load( b, decode+4 )
4527     Вызывает stbir__simdf_load( c, decode+8 )
4529     Записывает в na значение stbir__simdf_swiz2( a, b, 2, 1, 0, 5 )
4530     Записывает в b значение stbir__simdf_swiz2( a, b, 4, 3, 6, 7 )
4531     Записывает в nb значение stbir__simdf_swiz2( b, c, 0, 1, 4, 3 )
4532     Записывает в c значение stbir__simdf_swiz2( b, c, 2, 7, 6, 5 )
4534     Вызывает stbir__simdf_store( decode, na )
4535     Вызывает stbir__simdf_store( decode+4, nb )
4536     Вызывает stbir__simdf_store( decode+8, c )
4537     Обновляет decode операцией += с 12
4539     Обновляет end_decode операцией += с 12
4540     Ветка препроцессора — #else
4541       Обновляет end_decode операцией -= с 24
4542       Объявляет — STBIR_NO_UNROLL_LOOP_START while( decode <= end_decode )
4546       Объявляет — stbir__simdf a,b,c,d,e,f,g;
4547       Объявляет — float i21, i23;
4548       Вызывает STBIR_SIMD_NO_UNROLL(decode)
4549       Вызывает stbir__simdf_load( a, decode )
4550       Вызывает stbir__simdf_load( b, decode+3 )
4551       Вызывает stbir__simdf_load( c, decode+6 )
4552       Вызывает stbir__simdf_load( d, decode+9 )
4553       Вызывает stbir__simdf_load( e, decode+12 )
4554       Вызывает stbir__simdf_load( f, decode+15 )
4555       Вызывает stbir__simdf_load( g, decode+18 )
4557       Записывает в a значение stbir__simdf_swiz( a, 2, 1, 0, 3 )
4558       Записывает в b значение stbir__simdf_swiz( b, 2, 1, 0, 3 )
4559       Записывает в c значение stbir__simdf_swiz( c, 2, 1, 0, 3 )
4560       Записывает в d значение stbir__simdf_swiz( d, 2, 1, 0, 3 )
4561       Записывает в e значение stbir__simdf_swiz( e, 2, 1, 0, 3 )
4562       Записывает в f значение stbir__simdf_swiz( f, 2, 1, 0, 3 )
4563       Записывает в g значение stbir__simdf_swiz( g, 2, 1, 0, 3 )
4566       Вызывает stbir__simdf_store( decode, a )
4567       Записывает в i21 значение decode[21]
4568       Вызывает stbir__simdf_store( decode+3, b )
4569       Записывает в i23 значение decode[23]
4570       Вызывает stbir__simdf_store( decode+6, c )
4571       Вызывает stbir__simdf_store( decode+9, d )
4572       Вызывает stbir__simdf_store( decode+12, e )
4573       Вызывает stbir__simdf_store( decode+15, f )
4574       Вызывает stbir__simdf_store( decode+18, g )
4575       Записывает в decode[21] значение i23
4576       Записывает в decode[23] значение i21
4577       Обновляет decode операцией += с 24
4579       Обновляет end_decode операцией += с 24
4581   Ветка препроцессора — #else
4582     Обновляет end_decode операцией -= с 12
4583     Объявляет — STBIR_NO_UNROLL_LOOP_START while( decode <= end_decode )
4587     Объявляет — float t0,t1,t2,t3;
4588     Вызывает STBIR_NO_UNROLL(decode)
4589     Записывает в t0 значение decode[0]
4589     Записывает в t1 значение decode[3]
4589     Записывает в t2 значение decode[6]
4589     Записывает в t3 значение decode[9]
4590     Записывает в decode[0] значение decode[2]
4590     Записывает в decode[3] значение decode[5]
4590     Записывает в decode[6] значение decode[8]
4590     Записывает в decode[9] значение decode[11]
4591     Записывает в decode[2] значение t0
4591     Записывает в decode[5] значение t1
4591     Записывает в decode[8] значение t2
4591     Записывает в decode[11] значение t3
4592     Обновляет decode операцией += с 12
4594     Обновляет end_decode операцией += с 12
4597 Объявляет — STBIR_NO_UNROLL_LOOP_START while( decode < end_decode )
4600 Объявляет — float t = decode[0];
4601 Вызывает STBIR_NO_UNROLL(decode)
4602 Записывает в decode[0] значение decode[2]
4603 Записывает в decode[2] значение t
4604 Обновляет decode операцией += с 3
```

<a id="sym-2106170"></a>

## stbir__decode_scanline

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 4610 · function

```
void stbir__decode_scanline(stbir__info const * stbir_info,int n,float * output_buffer STBIR_ONLY_PROFILE_GET_SPLIT_INFO)
```

AST · строки 4610–4702

```
4612 Объявляет — int channels = stbir_info->channels;
4613 Объявляет — int effective_channels = stbir_info->effective_channels;
4614 Объявляет — int input_sample_in_bytes = stbir__type_size[stbir_info->input_type] * channels;
4615 Объявляет — stbir_edge edge_horizontal = stbir_info->horizontal.edge;
4616 Объявляет — stbir_edge edge_vertical = stbir_info->vertical.edge;
4617 Объявляет — int row = stbir__edge_wrap(edge_vertical, n, stbir_info->vertical.scale_info.input_full_size);
4618 Объявляет — const void* input_plane_data = ( (char *) stbir_info->input_data ) + (size_t)row * (size_t) stbir_info->input_stride_bytes;
4619 Объявляет — stbir__span const * spans = stbir_info->scanline_extents.spans;
4620 Объявляет — float * full_decode_buffer = output_buffer - stbir_info->scanline_extents.conservative.n0 * effective_channels;
4621 Объявляет — float * last_decoded = 0;
4624 Вызывает STBIR_ASSERT( !(edge_vertical == STBIR_EDGE_ZERO && (n < 0 || n >= stbir_info->vertical.scale_info.input_full_size)) )
4626 Тело цикла — do
4628   Объявляет — float * decode_buffer;
4629   Объявляет — void const * input_data;
4630   Объявляет — float * end_decode;
4631   Объявляет — int width_times_channels;
4632   Объявляет — int width;
4634   Если ( spans->n1 < spans->n0 )
4635     Выходит из ближайшего цикла или switch — break;
4637   Записывает в width значение spans->n1 + 1 - spans->n0
4638   Записывает в decode_buffer значение full_decode_buffer + spans->n0 * effective_channels
4639   Записывает в end_decode значение full_decode_buffer + ( spans->n1 + 1 ) * effective_channels
4640   Записывает в width_times_channels значение width * channels
4643   Записывает в input_data значение ( (char*)input_plane_data ) + spans->pixel_offset_for_input * input_sample_in_bytes
4646   Если ( stbir_info->in_pixels_cb )
4649     Записывает в input_data значение stbir_info->in_pixels_cb( ( (char*) end_decode ) - ( width * input_sample_in_bytes ) + ( ( stbir_info->input_type != STBIR_TYPE_FLOAT ) ? ( sizeof(float)*STBIR_INPUT_CALLBACK_PADDING ) : 0 ), input_plane_data, width, spans->pixel_offset_for_input, row, stbir_info->user_data )
4652   Вызывает STBIR_PROFILE_START( decode )
4654   Записывает в last_decoded значение stbir_info->decode_pixels( (float*)end_decode - width_times_channels, width_times_channels, input_data )
4655   Вызывает STBIR_PROFILE_END( decode )
4657   Если (stbir_info->alpha_weight)
4659     Вызывает STBIR_PROFILE_START( alpha )
4660     Вызывает stbir_info->alpha_weight( decode_buffer, width_times_channels )
4661     Вызывает STBIR_PROFILE_END( alpha )
4664   Операция — ++spans
4626 Условие продолжения — ( spans <= ( &stbir_info->scanline_extents.spans[1] ) )
4670 Если ( ( edge_horizontal == STBIR_EDGE_WRAP ) && ( stbir_info->scanline_extents.edge_sizes[0] | stbir_info->scanline_extents.edge_sizes[1] ) )
4673   Объявляет — int e, start_x[2];
4674   Объявляет — int input_full_size = stbir_info->horizontal.scale_info.input_full_size;
4676   Записывает в start_x[0] значение -stbir_info->scanline_extents.edge_sizes[0]
4677   Записывает в start_x[1] значение input_full_size
4679   Цикл — for( e = 0; e < 2 ; e++ )
4682     Объявляет — int margin = stbir_info->scanline_extents.edge_sizes[e];
4683     Если ( margin )
4685       Объявляет — int x = start_x[e];
4686       Объявляет — float * marg = full_decode_buffer + x * effective_channels;
4687       Объявляет — float const * src = full_decode_buffer + stbir__edge_wrap(edge_horizontal, x, input_full_size) * effective_channels;
4688       Вызывает STBIR_MEMCPY( marg, src, margin * effective_channels * sizeof(float) )
4689       Если ( e == 1 )
4689         Записывает в last_decoded значение marg + margin * effective_channels
4696 Записывает в last_decoded[0] значение 0.0f
4701 Записывает в last_decoded[1] значение 0.0f
```

<a id="sym-2106171"></a>

## stbir__encode_scanline

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6184 · function

```
void stbir__encode_scanline(stbir__info const * stbir_info,void * output_buffer_data,float * encode_buffer,int row STBIR_ONLY_PROFILE_GET_SPLIT_INFO)
```

AST · строки 6184–6214

```
6186 Объявляет — int num_pixels = stbir_info->horizontal.scale_info.output_sub_size;
6187 Объявляет — int channels = stbir_info->channels;
6188 Объявляет — int width_times_channels = num_pixels * channels;
6189 Объявляет — void * output_buffer;
6192 Если ( stbir_info->alpha_unweight )
6194   Вызывает STBIR_PROFILE_START( unalpha )
6195   Вызывает stbir_info->alpha_unweight( encode_buffer, width_times_channels )
6196   Вызывает STBIR_PROFILE_END( unalpha )
6200 Записывает в output_buffer значение output_buffer_data
6203 Если ( stbir_info->out_pixels_cb )
6204   Записывает в output_buffer значение encode_buffer
6206 Вызывает STBIR_PROFILE_START( encode )
6208 Вызывает stbir_info->encode_pixels( output_buffer, width_times_channels, encode_buffer )
6209 Вызывает STBIR_PROFILE_END( encode )
6212 Если ( stbir_info->out_pixels_cb )
6213   Вызывает stbir_info->out_pixels_cb( output_buffer, num_pixels, row, stbir_info->user_data )
```

<a id="sym-2106172"></a>

## stbir__get_ring_buffer_entry

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6218 · function

```
float * stbir__get_ring_buffer_entry(stbir__info const * stbir_info,stbir__per_split_info const * split_info,int index)
```

AST · строки 6218–6227

```
6220 Вызывает STBIR_ASSERT( index < stbir_info->ring_buffer_num_entries )
6222 Ветка препроцессора — #ifdef STBIR__SEPARATE_ALLOCATIONS
6223   Возвращает split_info->ring_buffers[ index ]
6224   Ветка препроцессора — #else
6225     Возвращает (float*) ( ( (char*) split_info->ring_buffer ) + ( index * stbir_info->ring_buffer_length_bytes ) )
```

<a id="sym-2106173"></a>

## stbir__get_ring_buffer_scanline

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6230 · function

```
float * stbir__get_ring_buffer_scanline(stbir__info const * stbir_info,stbir__per_split_info const * split_info,int get_scanline)
```

AST · строки 6230–6234

```
6232 Объявляет — int ring_buffer_index = (split_info->ring_buffer_begin_index + (get_scanline - split_info->ring_buffer_first_scanline)) % stbir_info->ring_buffer_num_entries;
6233 Возвращает stbir__get_ring_buffer_entry( stbir_info, split_info, ring_buffer_index )
```

<a id="sym-2106174"></a>

## stbir__resample_horizontal_gather

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6236 · function

```
void stbir__resample_horizontal_gather(stbir__info const * stbir_info,float * output_buffer,float const * input_buffer STBIR_ONLY_PROFILE_GET_SPLIT_INFO)
```

AST · строки 6236–6246

```
6238 Объявляет — float const * decode_buffer = input_buffer - ( stbir_info->scanline_extents.conservative.n0 * stbir_info->effective_channels );
6240 Вызывает STBIR_PROFILE_START( horizontal )
6241 Если ( ( stbir_info->horizontal.filter_enum == STBIR_FILTER_POINT_SAMPLE ) && ( stbir_info->horizontal.scale_info.scale == 1.0f ) )
6242   Вызывает STBIR_MEMCPY( output_buffer, input_buffer, stbir_info->horizontal.scale_info.output_sub_size * sizeof( float ) * stbir_info->effective_channels )
6243 Иначе
6244   Вызывает stbir_info->horizontal_gather_channels( output_buffer, stbir_info->horizontal.scale_info.output_sub_size, decode_buffer, stbir_info->horizontal.contributors, stbir_info->horizontal.coefficients, stbir_info->horizontal.coefficient_width )
6245 Вызывает STBIR_PROFILE_END( horizontal )
```

<a id="sym-2106175"></a>

## stbir__resample_vertical_gather

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6248 · function

```
void stbir__resample_vertical_gather(stbir__info const * stbir_info,stbir__per_split_info * split_info,int n,int contrib_n0,int contrib_n1,float const * vertical_coefficients)
```

AST с фрагментами · строки 6248–6287

```
6250 Объявляет — float* encode_buffer = split_info->vertical_buffer;
6251 Объявляет — float* decode_buffer = split_info->decode_buffer;
6252 Объявляет — int vertical_first = stbir_info->vertical_first;
6253 Объявляет — int width = (vertical_first) ? ( stbir_info->scanline_extents.conservative.n1-stbir_info->scanline_extents.conservative.n0+1 ) : stbir_info->horizontal.scale_info.output_sub_size;
6254 Объявляет — int width_times_channels = stbir_info->effective_channels * width;
6256 Вызывает STBIR_ASSERT( stbir_info->vertical.is_gather )
6259 Вызывает STBIR_PROFILE_START( vertical )
6261 Объявляет — int k = 0, total = contrib_n1 - contrib_n0 + 1;
6262 Вызывает STBIR_ASSERT( total > 0 )
6263 Тело цикла — do
6264   Объявляет — float const * inputs[8];
6265   Объявляет — int i, cnt = total;
6265   Если ( cnt > 8 )
6265     Записывает в cnt значение 8
6266   Цикл — for( i = 0 ; i < cnt ; i++ )
6267     Записывает в inputs[ i ] значение stbir__get_ring_buffer_scanline(stbir_info, split_info, k+i+contrib_n0 )
6270   Вызывает ((k==0)?stbir__vertical_gathers:stbir__vertical_gathers_continues)[cnt-1]( (vertical_first) ? decode_buffer : encode_buffer, vertical_coefficients + k, inputs, inputs[0] + width_times_channels )
6271   Обновляет k операцией += с cnt
6272   Обновляет total операцией -= с cnt
6263 Условие продолжения — ( total )
6275 Вызывает STBIR_PROFILE_END( vertical )
6277 Если ( vertical_first )
6280   Записывает в decode_buffer[ width_times_channels ] значение 0.0f
6281   Записывает в decode_buffer[ width_times_channels+1 ] значение 0.0f
6282   Фрагмент с неоднозначным синтаксисом — stbir__resample_horizontal_gather(stbir_info, encode_buffer, decode_buffer STBIR_ONLY_PROFILE_SET_SPLIT_INFO )
6282   Операция — ;
6285 Вызывает stbir__encode_scanline( stbir_info, ( (char *) stbir_info->output_data ) + ((size_t)n * (size_t)stbir_info->output_stride_bytes), encode_buffer, n STBIR_ONLY_PROFILE_SET_SPLIT_INFO )
```

<a id="sym-2106176"></a>

## stbir__decode_and_resample_for_vertical_gather_loop

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6289 · function

```
void stbir__decode_and_resample_for_vertical_gather_loop(stbir__info const * stbir_info,stbir__per_split_info * split_info,int n)
```

AST с фрагментами · строки 6289–6308

```
6291 Объявляет — int ring_buffer_index;
6292 Объявляет — float* ring_buffer;
6295 Вызывает stbir__decode_scanline( stbir_info, n, split_info->decode_buffer STBIR_ONLY_PROFILE_SET_SPLIT_INFO )
6298 Записывает в split_info->ring_buffer_last_scanline значение n
6301 Записывает в ring_buffer_index значение (split_info->ring_buffer_begin_index + (split_info->ring_buffer_last_scanline - split_info->ring_buffer_first_scanline)) % stbir_info->ring_buffer_num_entries
6302 Записывает в ring_buffer значение stbir__get_ring_buffer_entry(stbir_info, split_info, ring_buffer_index)
6305 Вызывает stbir__resample_horizontal_gather( stbir_info, ring_buffer, split_info->decode_buffer STBIR_ONLY_PROFILE_SET_SPLIT_INFO )
```

<a id="sym-2106177"></a>

## stbir__vertical_gather_loop

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6310 · function

```
void stbir__vertical_gather_loop(stbir__info const * stbir_info,stbir__per_split_info * split_info,int split_count)
```

AST с фрагментами · строки 6310–6369

```
6312 Объявляет — int y, start_output_y, end_output_y;
6313 Объявляет — stbir__contributors* vertical_contributors = stbir_info->vertical.contributors;
6314 Объявляет — float const * vertical_coefficients = stbir_info->vertical.coefficients;
6316 Вызывает STBIR_ASSERT( stbir_info->vertical.is_gather )
6318 Записывает в start_output_y значение split_info->start_output_y
6319 Записывает в end_output_y значение split_info[split_count-1].end_output_y
6321 Обновляет vertical_contributors операцией += с start_output_y
6322 Обновляет vertical_coefficients операцией += с start_output_y * stbir_info->vertical.coefficient_width
6325 Записывает в split_info->ring_buffer_begin_index значение 0
6326 Записывает в split_info->ring_buffer_first_scanline значение vertical_contributors->n0
6327 Записывает в split_info->ring_buffer_last_scanline значение split_info->ring_buffer_first_scanline - 1
6329 Цикл — for (y = start_output_y; y < end_output_y; y++)
6331   Объявляет — int in_first_scanline, in_last_scanline;
6333   Записывает в in_first_scanline значение vertical_contributors->n0
6334   Записывает в in_last_scanline значение vertical_contributors->n1
6337   Вызывает STBIR_ASSERT( in_first_scanline >= split_info->ring_buffer_first_scanline )
6340   Цикл с условием — while (in_last_scanline > split_info->ring_buffer_last_scanline)
6342     Вызывает STBIR_ASSERT( ( split_info->ring_buffer_last_scanline - split_info->ring_buffer_first_scanline + 1 ) <= stbir_info->ring_buffer_num_entries )
6345     Если ( ( split_info->ring_buffer_last_scanline - split_info->ring_buffer_first_scanline + 1 ) == stbir_info->ring_buffer_num_entries )
6347       Операция — split_info->ring_buffer_first_scanline++
6348       Операция — split_info->ring_buffer_begin_index++
6351     Если ( stbir_info->vertical_first )
6353       Объявляет — float * ring_buffer = stbir__get_ring_buffer_scanline( stbir_info, split_info, ++split_info->ring_buffer_last_scanline );
6355       Вызывает stbir__decode_scanline( stbir_info, split_info->ring_buffer_last_scanline, ring_buffer STBIR_ONLY_PROFILE_SET_SPLIT_INFO )
6357     Иначе
6359       Вызывает stbir__decode_and_resample_for_vertical_gather_loop(stbir_info, split_info, split_info->ring_buffer_last_scanline + 1)
6364   Вызывает stbir__resample_vertical_gather(stbir_info, split_info, y, in_first_scanline, in_last_scanline, vertical_coefficients )
6366   Операция — ++vertical_contributors
6367   Обновляет vertical_coefficients операцией += с stbir_info->vertical.coefficient_width
```

<a id="sym-2106178"></a>

## stbir__encode_first_scanline_from_scatter

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6374 · function

```
void stbir__encode_first_scanline_from_scatter(stbir__info const * stbir_info,stbir__per_split_info * split_info)
```

AST с фрагментами · строки 6374–6389

```
6377 Объявляет — float* ring_buffer_entry = stbir__get_ring_buffer_entry(stbir_info, split_info, split_info->ring_buffer_begin_index );
6380 Вызывает stbir__encode_scanline( stbir_info, ( (char *)stbir_info->output_data ) + ( (size_t)split_info->ring_buffer_first_scanline * (size_t)stbir_info->output_stride_bytes ), ring_buffer_entry, split_info->ring_buffer_first_scanline STBIR_ONLY_PROFILE_SET_SPLIT_INFO )
6383 Записывает в ring_buffer_entry[ 0 ] значение STBIR__FLOAT_EMPTY_MARKER
6386 Операция — split_info->ring_buffer_first_scanline++
6387 Если ( ++split_info->ring_buffer_begin_index == stbir_info->ring_buffer_num_entries )
6388   Записывает в split_info->ring_buffer_begin_index значение 0
```

<a id="sym-2106179"></a>

## stbir__horizontal_resample_and_encode_first_scanline_from_scatter

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6391 · function

```
void stbir__horizontal_resample_and_encode_first_scanline_from_scatter(stbir__info const * stbir_info,stbir__per_split_info * split_info)
```

AST с фрагментами · строки 6391–6410

```
6395 Объявляет — float* ring_buffer_entry = stbir__get_ring_buffer_entry(stbir_info, split_info, split_info->ring_buffer_begin_index );
6398 Вызывает stbir__resample_horizontal_gather( stbir_info, split_info->vertical_buffer, ring_buffer_entry STBIR_ONLY_PROFILE_SET_SPLIT_INFO )
6401 Вызывает stbir__encode_scanline( stbir_info, ( (char *)stbir_info->output_data ) + ( (size_t)split_info->ring_buffer_first_scanline * (size_t)stbir_info->output_stride_bytes ), split_info->vertical_buffer, split_info->ring_buffer_first_scanline STBIR_ONLY_PROFILE_SET_SPLIT_INFO )
6404 Записывает в ring_buffer_entry[ 0 ] значение STBIR__FLOAT_EMPTY_MARKER
6407 Операция — split_info->ring_buffer_first_scanline++
6408 Если ( ++split_info->ring_buffer_begin_index == stbir_info->ring_buffer_num_entries )
6409   Записывает в split_info->ring_buffer_begin_index значение 0
```

<a id="sym-2106180"></a>

## stbir__resample_vertical_scatter

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6412 · function

```
void stbir__resample_vertical_scatter(stbir__info const * stbir_info,stbir__per_split_info * split_info,int n0,int n1,float const * vertical_coefficients,float const * vertical_buffer,float const * vertical_buffer_end)
```

AST · строки 6412–6440

```
6414 Вызывает STBIR_ASSERT( !stbir_info->vertical.is_gather )
6416 Вызывает STBIR_PROFILE_START( vertical )
6418 Объявляет — int k = 0, total = n1 - n0 + 1;
6419 Вызывает STBIR_ASSERT( total > 0 )
6420 Тело цикла — do
6421   Объявляет — float * outputs[8];
6422   Объявляет — int i, n = total;
6422   Если ( n > 8 )
6422     Записывает в n значение 8
6423   Цикл — for( i = 0 ; i < n ; i++ )
6425     Записывает в outputs[ i ] значение stbir__get_ring_buffer_scanline(stbir_info, split_info, k+i+n0 )
6426     Если ( ( i ) && ( STBIR__FLOAT_BUFFER_IS_EMPTY( outputs[i] ) != STBIR__FLOAT_BUFFER_IS_EMPTY( outputs[0] ) ) )
6428       Записывает в n значение i
6429       Выходит из ближайшего цикла или switch — break;
6433   Вызывает ((STBIR__FLOAT_BUFFER_IS_EMPTY( outputs[0] ))?stbir__vertical_scatter_sets:stbir__vertical_scatter_blends)[n-1]( outputs, vertical_coefficients + k, vertical_buffer, vertical_buffer_end )
6434   Обновляет k операцией += с n
6435   Обновляет total операцией -= с n
6420 Условие продолжения — ( total )
6439 Вызывает STBIR_PROFILE_END( vertical )
```

<a id="sym-2106181"></a>

## stbir__vertical_scatter_loop

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6444 · function

```
void stbir__vertical_scatter_loop(stbir__info const * stbir_info,stbir__per_split_info * split_info,int split_count)
```

AST с фрагментами · строки 6444–6567

```
6446 Объявляет — int y, start_output_y, end_output_y, start_input_y, end_input_y;
6447 Объявляет — stbir__contributors* vertical_contributors = stbir_info->vertical.contributors;
6448 Объявляет — float const * vertical_coefficients = stbir_info->vertical.coefficients;
6449 Объявляет — stbir__handle_scanline_for_scatter_func * handle_scanline_for_scatter;
6450 Объявляет — void * scanline_scatter_buffer;
6451 Объявляет — void * scanline_scatter_buffer_end;
6452 Объявляет — int on_first_input_y, last_input_y;
6453 Объявляет — int width = (stbir_info->vertical_first) ? ( stbir_info->scanline_extents.conservative.n1-stbir_info->scanline_extents.conservative.n0+1 ) : stbir_info->horizontal.scale_info.output_sub_size;
6454 Объявляет — int width_times_channels = stbir_info->effective_channels * width;
6456 Вызывает STBIR_ASSERT( !stbir_info->vertical.is_gather )
6458 Записывает в start_output_y значение split_info->start_output_y
6459 Записывает в end_output_y значение split_info[split_count-1].end_output_y
6461 Записывает в start_input_y значение split_info->start_input_y
6462 Записывает в end_input_y значение split_info[split_count-1].end_input_y
6465 Записывает в y значение start_input_y + stbir_info->vertical.filter_pixel_margin
6466 Обновляет vertical_contributors операцией += с y
6467 Обновляет vertical_coefficients операцией += с stbir_info->vertical.coefficient_width * y
6469 Если ( stbir_info->vertical_first )
6471   Записывает в handle_scanline_for_scatter значение stbir__horizontal_resample_and_encode_first_scanline_from_scatter
6472   Записывает в scanline_scatter_buffer значение split_info->decode_buffer
6473   Записывает в scanline_scatter_buffer_end значение ( (char*) scanline_scatter_buffer ) + sizeof( float ) * stbir_info->effective_channels * (stbir_info->scanline_extents.conservative.n1-stbir_info->scanline_extents.conservative.n0+1)
6475 Иначе
6477   Записывает в handle_scanline_for_scatter значение stbir__encode_first_scanline_from_scatter
6478   Записывает в scanline_scatter_buffer значение split_info->vertical_buffer
6479   Записывает в scanline_scatter_buffer_end значение ( (char*) scanline_scatter_buffer ) + sizeof( float ) * stbir_info->effective_channels * stbir_info->horizontal.scale_info.output_sub_size
6483 Записывает в split_info->ring_buffer_first_scanline значение start_output_y
6484 Записывает в split_info->ring_buffer_last_scanline значение -1
6485 Записывает в split_info->ring_buffer_begin_index значение -1
6488 Цикл — for( y = 0 ; y < stbir_info->ring_buffer_num_entries ; y++ )
6490   Объявляет — float * decode_buffer = stbir__get_ring_buffer_entry( stbir_info, split_info, y );
6491   Записывает в decode_buffer[ width_times_channels ] значение 0.0f
6492   Записывает в decode_buffer[ width_times_channels+1 ] значение 0.0f
6493   Записывает в decode_buffer[0] значение STBIR__FLOAT_EMPTY_MARKER
6497 Записывает в on_first_input_y значение 1
6497 Записывает в last_input_y значение start_input_y
6498 Цикл — for (y = start_input_y ; y < end_input_y; y++)
6500   Объявляет — int out_first_scanline, out_last_scanline;
6502   Записывает в out_first_scanline значение vertical_contributors->n0
6503   Записывает в out_last_scanline значение vertical_contributors->n1
6505   Вызывает STBIR_ASSERT(out_last_scanline - out_first_scanline + 1 <= stbir_info->ring_buffer_num_entries)
6507   Если ( ( out_last_scanline >= out_first_scanline ) && ( ( ( out_first_scanline >= start_output_y ) && ( out_first_scanline < end_output_y ) ) || ( ( out_last_scanline >= start_output_y ) && ( out_last_scanline < end_output_y ) ) ) )
6509     Объявляет — float const * vc = vertical_coefficients;
6512     Записывает в last_input_y значение y
6513     Если ( ( on_first_input_y ) && ( y > start_input_y ) )
6514       Записывает в split_info->start_input_y значение y
6515     Записывает в on_first_input_y значение 0
6518     Если ( out_first_scanline < start_output_y )
6520       Обновляет vc операцией += с start_output_y - out_first_scanline
6521       Записывает в out_first_scanline значение start_output_y
6524     Если ( out_last_scanline >= end_output_y )
6525       Записывает в out_last_scanline значение end_output_y - 1
6528     Если (split_info->ring_buffer_begin_index < 0)
6529       Записывает в split_info->ring_buffer_begin_index значение out_first_scanline - start_output_y
6531     Вызывает STBIR_ASSERT( split_info->ring_buffer_begin_index <= out_first_scanline )
6534     Вызывает stbir__decode_scanline( stbir_info, y, split_info->decode_buffer STBIR_ONLY_PROFILE_SET_SPLIT_INFO )
6537     Если ( !stbir_info->vertical_first )
6538       Вызывает stbir__resample_horizontal_gather( stbir_info, split_info->vertical_buffer, split_info->decode_buffer STBIR_ONLY_PROFILE_SET_SPLIT_INFO )
6543     Если ( ( ( split_info->ring_buffer_last_scanline - split_info->ring_buffer_first_scanline + 1 ) == stbir_info->ring_buffer_num_entries ) && ( out_last_scanline > split_info->ring_buffer_last_scanline ) )
6545       Вызывает handle_scanline_for_scatter( stbir_info, split_info )
6548     Вызывает stbir__resample_vertical_scatter(stbir_info, split_info, out_first_scanline, out_last_scanline, vc, (float*)scanline_scatter_buffer, (float*)scanline_scatter_buffer_end )
6551     Если ( out_last_scanline > split_info->ring_buffer_last_scanline )
6552       Записывает в split_info->ring_buffer_last_scanline значение out_last_scanline
6554   Операция — ++vertical_contributors
6555   Обновляет vertical_coefficients операцией += с stbir_info->vertical.coefficient_width
6559 Цикл с условием — while ( split_info->ring_buffer_first_scanline < end_output_y )
6560   Вызывает handle_scanline_for_scatter(stbir_info, split_info)
6563 Операция — ++last_input_y
6564 Цикл — for( y = 0 ; y < split_count; y++ )
6565   Если ( split_info[y].end_input_y > last_input_y )
6566     Записывает в split_info[y].end_input_y значение last_input_y
```

<a id="sym-2106182"></a>

## stbir__set_sampler

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6573 · function

```
void stbir__set_sampler(stbir__sampler * samp,stbir_filter filter,stbir__kernel_callback * kernel,stbir__support_callback * support,stbir_edge edge,stbir__scale_info * scale_info,int always_gather,void * user_data)
```

AST · строки 6573–6653

```
6576 Если (filter == 0)
6578   Записывает в filter значение STBIR_DEFAULT_FILTER_DOWNSAMPLE
6579   Если (scale_info->scale >= ( 1.0f - stbir__small_float ) )
6581     Если ( (scale_info->scale <= ( 1.0f + stbir__small_float ) ) && ( STBIR_CEILF(scale_info->pixel_shift) == scale_info->pixel_shift ) )
6582       Записывает в filter значение STBIR_FILTER_POINT_SAMPLE
6583     Иначе
6584       Записывает в filter значение STBIR_DEFAULT_FILTER_UPSAMPLE
6587 Записывает в samp->filter_enum значение filter
6589 Вызывает STBIR_ASSERT(samp->filter_enum != 0)
6590 Вызывает STBIR_ASSERT((unsigned)samp->filter_enum < STBIR_FILTER_OTHER)
6591 Записывает в samp->filter_kernel значение stbir__builtin_kernels[ filter ]
6592 Записывает в samp->filter_support значение stbir__builtin_supports[ filter ]
6594 Если ( kernel && support )
6596   Записывает в samp->filter_kernel значение kernel
6597   Записывает в samp->filter_support значение support
6598   Записывает в samp->filter_enum значение STBIR_FILTER_OTHER
6601 Записывает в samp->edge значение edge
6602 Записывает в samp->filter_pixel_width значение stbir__get_filter_pixel_width (samp->filter_support, scale_info->scale, user_data )
6607 Записывает в samp->is_gather значение 0
6608 Если ( scale_info->scale >= ( 1.0f - stbir__small_float ) )
6609   Записывает в samp->is_gather значение 1
6610 Иначе
6610   Если ( ( always_gather ) || ( samp->filter_pixel_width <= STBIR_FORCE_GATHER_FILTER_SCANLINES_AMOUNT ) )
6611     Записывает в samp->is_gather значение 2
6614 Записывает в samp->coefficient_width значение stbir__get_coefficient_width(samp, samp->is_gather, user_data)
6623 Если ( edge == STBIR_EDGE_WRAP )
6624   Если ( samp->filter_pixel_width > ( scale_info->input_full_size * 3 ) )
6625     Записывает в samp->filter_pixel_width значение scale_info->input_full_size * 3
6629 Записывает в samp->filter_pixel_margin значение samp->filter_pixel_width / 2
6635 Если ( edge == STBIR_EDGE_WRAP )
6636   Если ( samp->filter_pixel_margin > scale_info->input_full_size )
6637     Записывает в samp->filter_pixel_margin значение scale_info->input_full_size
6639 Записывает в samp->num_contributors значение stbir__get_contributors(samp, samp->is_gather)
6641 Записывает в samp->contributors_size значение samp->num_contributors * sizeof(stbir__contributors)
6642 Записывает в samp->coefficients_size значение samp->num_contributors * samp->coefficient_width * sizeof(float) + sizeof(float)*STBIR_INPUT_CALLBACK_PADDING
6644 Записывает в samp->gather_prescatter_contributors значение 0
6645 Записывает в samp->gather_prescatter_coefficients значение 0
6646 Если ( samp->is_gather == 0 )
6648   Записывает в samp->gather_prescatter_coefficient_width значение samp->filter_pixel_width
6649   Записывает в samp->gather_prescatter_num_contributors значение stbir__get_contributors(samp, 2)
6650   Записывает в samp->gather_prescatter_contributors_size значение samp->gather_prescatter_num_contributors * sizeof(stbir__contributors)
6651   Записывает в samp->gather_prescatter_coefficients_size значение samp->gather_prescatter_num_contributors * samp->gather_prescatter_coefficient_width * sizeof(float)
```

<a id="sym-2106183"></a>

## stbir__get_conservative_extents

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6655 · function

```
void stbir__get_conservative_extents(stbir__sampler * samp,stbir__contributors * range,void * user_data)
```

AST · строки 6655–6745

```
6657 Объявляет — float scale = samp->scale_info.scale;
6658 Объявляет — float out_shift = samp->scale_info.pixel_shift;
6659 Объявляет — stbir__support_callback * support = samp->filter_support;
6660 Объявляет — int input_full_size = samp->scale_info.input_full_size;
6661 Объявляет — stbir_edge edge = samp->edge;
6662 Объявляет — float inv_scale = samp->scale_info.inv_scale;
6664 Вызывает STBIR_ASSERT( samp->is_gather != 0 )
6666 Если ( samp->is_gather == 1 )
6668   Объявляет — int in_first_pixel, in_last_pixel;
6669   Объявляет — float out_filter_radius = support(inv_scale, user_data) * scale;
6671   Вызывает stbir__calculate_in_pixel_range( &in_first_pixel, &in_last_pixel, 0.5, out_filter_radius, inv_scale, out_shift, input_full_size, edge )
6672   Записывает в range->n0 значение in_first_pixel
6673   Вызывает stbir__calculate_in_pixel_range( &in_first_pixel, &in_last_pixel, ( (float)(samp->scale_info.output_sub_size-1) ) + 0.5f, out_filter_radius, inv_scale, out_shift, input_full_size, edge )
6674   Записывает в range->n1 значение in_last_pixel
6676 Иначе
6676   Если ( samp->is_gather == 2 )
6678     Объявляет — float in_pixels_radius = support(scale, user_data) * inv_scale;
6679     Объявляет — int filter_pixel_margin = samp->filter_pixel_margin;
6680     Объявляет — int output_sub_size = samp->scale_info.output_sub_size;
6681     Объявляет — int input_end;
6682     Объявляет — int n;
6683     Объявляет — int in_first_pixel, in_last_pixel;
6686     Вызывает stbir__calculate_in_pixel_range( &in_first_pixel, &in_last_pixel, 0, 0, inv_scale, out_shift, input_full_size, edge )
6687     Записывает в range->n0 значение in_first_pixel
6688     Вызывает stbir__calculate_in_pixel_range( &in_first_pixel, &in_last_pixel, (float)output_sub_size, 0, inv_scale, out_shift, input_full_size, edge )
6689     Записывает в range->n1 значение in_last_pixel
6692     Записывает в n значение range->n0 + 1
6693     Записывает в input_end значение -filter_pixel_margin
6694     Цикл с условием — while( n >= input_end )
6696       Объявляет — int out_first_pixel, out_last_pixel;
6697       Вызывает stbir__calculate_out_pixel_range( &out_first_pixel, &out_last_pixel, ((float)n)+0.5f, in_pixels_radius, scale, out_shift, output_sub_size )
6698       Если ( out_first_pixel > out_last_pixel )
6699         Выходит из ближайшего цикла или switch — break;
6701       Если ( ( out_first_pixel < output_sub_size ) || ( out_last_pixel >= 0 ) )
6702         Записывает в range->n0 значение n
6703       Операция — --n
6707     Записывает в n значение range->n1 - 1
6708     Записывает в input_end значение n + 1 + filter_pixel_margin
6709     Цикл с условием — while( n <= input_end )
6711       Объявляет — int out_first_pixel, out_last_pixel;
6712       Вызывает stbir__calculate_out_pixel_range( &out_first_pixel, &out_last_pixel, ((float)n)+0.5f, in_pixels_radius, scale, out_shift, output_sub_size )
6713       Если ( out_first_pixel > out_last_pixel )
6714         Выходит из ближайшего цикла или switch — break;
6715       Если ( ( out_first_pixel < output_sub_size ) || ( out_last_pixel >= 0 ) )
6716         Записывает в range->n1 значение n
6717       Операция — ++n
6721 Если ( samp->edge == STBIR_EDGE_WRAP )
6724   Если ( ( range->n0 > 0 ) && ( range->n1 >= input_full_size ) )
6726     Объявляет — int marg = range->n1 - input_full_size + 1;
6727     Если ( ( marg + STBIR__MERGE_RUNS_PIXEL_THRESHOLD ) >= range->n0 )
6728       Записывает в range->n0 значение 0
6730   Если ( ( range->n0 < 0 ) && ( range->n1 < (input_full_size-1) ) )
6732     Объявляет — int marg = -range->n0;
6733     Если ( ( input_full_size - marg - STBIR__MERGE_RUNS_PIXEL_THRESHOLD - 1 ) <= range->n1 )
6734       Записывает в range->n1 значение input_full_size - 1
6737 Иначе
6740   Если ( range->n0 < 0 )
6741     Записывает в range->n0 значение 0
6742   Если ( range->n1 >= input_full_size )
6743     Записывает в range->n1 значение input_full_size - 1
```

<a id="sym-2106184"></a>

## stbir__get_split_info

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6747 · function

```
void stbir__get_split_info(stbir__per_split_info * split_info,int splits,int output_height,int vertical_pixel_margin,int input_full_height,int is_gather,stbir__contributors * contribs)
```

AST · строки 6747–6815

```
6749 Объявляет — int i, cur;
6750 Объявляет — int left = output_height;
6752 Записывает в cur значение 0
6753 Цикл — for( i = 0 ; i < splits ; i++ )
6755   Объявляет — int each;
6757   Записывает в split_info[i].start_output_y значение cur
6758   Записывает в each значение left / ( splits - i )
6759   Записывает в split_info[i].end_output_y значение cur + each
6777   Если ( ( is_gather ) && ( i ) )
6779     Объявляет — stbir__contributors * small_contribs;
6780     Объявляет — int j, smallest, stop, start_n0;
6781     Объявляет — stbir__contributors * split_contribs = contribs + cur;
6784     Записывает в stop значение vertical_pixel_margin * 3
6785     Если ( each < stop )
6786       Записывает в stop значение each
6789     Записывает в smallest значение 0
6790     Записывает в small_contribs значение split_contribs
6791     Записывает в start_n0 значение small_contribs->n0
6792     Цикл — for( j = 1 ; j <= stop ; j++ )
6794       Операция — ++split_contribs
6795       Если ( split_contribs->n0 > start_n0 )
6796         Выходит из ближайшего цикла или switch — break;
6797       Если ( split_contribs->n0 < small_contribs->n0 )
6799         Записывает в small_contribs значение split_contribs
6800         Записывает в smallest значение j
6804     Обновляет split_info[i-1].end_output_y операцией += с smallest
6805     Обновляет split_info[i].start_output_y операцией += с smallest
6808   Обновляет cur операцией += с each
6809   Обновляет left операцией -= с each
6812   Записывает в split_info[i].start_input_y значение -vertical_pixel_margin
6813   Записывает в split_info[i].end_input_y значение input_full_height + vertical_pixel_margin
```

<a id="sym-2106185"></a>

## stbir__free_internal_mem

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6817 · function

```
void stbir__free_internal_mem(stbir__info * info)
```

AST · строки 6817–6866

```
6819 Операция — #define STBIR__FREE_AND_CLEAR( ptr ) { if ( ptr ) { void * p = (ptr); (ptr) = 0; STBIR_FREE( p, info->user_data); } }
6821 Если ( info )
6823   Ветка препроцессора — #ifndef STBIR__SEPARATE_ALLOCATIONS
6824     Вызывает STBIR__FREE_AND_CLEAR( info->alloced_mem )
6825     Ветка препроцессора — #else
6826       Объявляет — int i,j;
6828       Если ( ( info->vertical.gather_prescatter_contributors ) && ( (void*)info->vertical.gather_prescatter_contributors != (void*)info->split_info[0].decode_buffer ) )
6830         Вызывает STBIR__FREE_AND_CLEAR( info->vertical.gather_prescatter_coefficients )
6831         Вызывает STBIR__FREE_AND_CLEAR( info->vertical.gather_prescatter_contributors )
6833       Цикл — for( i = 0 ; i < info->splits ; i++ )
6835         Цикл — for( j = 0 ; j < info->alloc_ring_buffer_num_entries ; j++ )
6837           Ветка препроцессора — #ifdef STBIR_SIMD8
6838             Если ( info->effective_channels == 3 )
6839               Операция — --info->split_info[i].ring_buffers[j]
6841           Вызывает STBIR__FREE_AND_CLEAR( info->split_info[i].ring_buffers[j] )
6844         Ветка препроцессора — #ifdef STBIR_SIMD8
6845           Если ( info->effective_channels == 3 )
6846             Операция — --info->split_info[i].decode_buffer
6848         Вызывает STBIR__FREE_AND_CLEAR( info->split_info[i].decode_buffer )
6849         Вызывает STBIR__FREE_AND_CLEAR( info->split_info[i].ring_buffers )
6850         Вызывает STBIR__FREE_AND_CLEAR( info->split_info[i].vertical_buffer )
6852       Вызывает STBIR__FREE_AND_CLEAR( info->split_info )
6853       Если ( info->vertical.coefficients != info->horizontal.coefficients )
6855         Вызывает STBIR__FREE_AND_CLEAR( info->vertical.coefficients )
6856         Вызывает STBIR__FREE_AND_CLEAR( info->vertical.contributors )
6858       Вызывает STBIR__FREE_AND_CLEAR( info->horizontal.coefficients )
6859       Вызывает STBIR__FREE_AND_CLEAR( info->horizontal.contributors )
6860       Вызывает STBIR__FREE_AND_CLEAR( info->alloced_mem )
6861       Вызывает STBIR_FREE( info, info->user_data )
6865 Операция — #undef STBIR__FREE_AND_CLEAR
```

<a id="sym-2106186"></a>

## stbir__get_max_split

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6868 · function

```
int stbir__get_max_split(int splits,int height)
```

AST · строки 6868–6881

```
6870 Объявляет — int i;
6871 Объявляет — int max = 0;
6873 Цикл — for( i = 0 ; i < splits ; i++ )
6875   Объявляет — int each = height / ( splits - i );
6876   Если ( each > max )
6877     Записывает в max значение each
6878   Обновляет height операцией -= с each
6880 Возвращает max
```

<a id="sym-2106187"></a>

## stbir__should_do_vertical_first

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 6985 · function

```
int stbir__should_do_vertical_first(float weights_table[STBIR_RESIZE_CLASSIFICATIONS][4],int horizontal_filter_pixel_width,float horizontal_scale,int horizontal_output_size,int vertical_filter_pixel_width,float vertical_scale,int vertical_output_size,int is_gather,STBIR__V_FIRST_INFO * info)
```

AST · строки 6985–7031

```
6987 Объявляет — double v_cost, h_cost;
6988 Объявляет — float * weights;
6989 Объявляет — int vertical_first;
6990 Объявляет — int v_classification;
6993 Если ( ( vertical_output_size <= 4 ) || ( horizontal_output_size <= 4 ) )
6994   Записывает в v_classification значение ( vertical_output_size < horizontal_output_size ) ? 6 : 7
6995 Иначе
6995   Если ( ( !is_gather ) && ( ( vertical_output_size <= 16 ) || ( horizontal_output_size <= 16 ) ) )
6996     Записывает в v_classification значение 4
6997   Иначе
6997     Если ( vertical_scale <= 1.0f )
6998       Записывает в v_classification значение ( is_gather ) ? 1 : 0
6999     Иначе
6999       Если ( vertical_scale <= 2.0f)
7000         Записывает в v_classification значение 2
7001       Иначе
7001         Если ( vertical_scale <= 3.0f)
7002           Записывает в v_classification значение 3
7003         Иначе
7004           Записывает в v_classification значение 5
7007 Записывает в weights значение weights_table[ v_classification ]
7010 Записывает в h_cost значение (float)horizontal_filter_pixel_width * weights[0] + horizontal_scale * (float)vertical_filter_pixel_width * weights[1]
7011 Записывает в v_cost значение (float)vertical_filter_pixel_width * weights[2] + vertical_scale * (float)horizontal_filter_pixel_width * weights[3]
7014 Записывает в vertical_first значение ( v_cost <= h_cost ) ? 1 : 0
7017 Если ( info )
7019   Записывает в info->h_cost значение h_cost
7020   Записывает в info->v_cost значение v_cost
7021   Записывает в info->v_resize_classification значение v_classification
7022   Записывает в info->v_first значение vertical_first
7023   Записывает в info->is_gather значение is_gather
7027 Если ( ( info ) && ( info->control_v_first ) )
7028   Записывает в vertical_first значение ( info->control_v_first == 2 ) ? 1 : 0
7030 Возвращает vertical_first
```

<a id="sym-2106188"></a>

## stbir__alloc_internal_mem_and_build_samplers

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7048 · function

```
stbir__info * stbir__alloc_internal_mem_and_build_samplers(stbir__sampler * horizontal,stbir__sampler * vertical,stbir__contributors * conservative,stbir_pixel_layout input_pixel_layout_public,stbir_pixel_layout output_pixel_layout_public,int splits,int new_x,int new_y,int fast_alpha,void * user_data STBIR_ONLY_PROFILE_BUILD_GET_INFO)
```

AST с фрагментами · строки 7048–7378

```
7050 Объявляет — static char stbir_channel_count_index[8]={ 9,0,1,2, 3,9,9,4 };
7052 Объявляет — stbir__info * info = 0;
7053 Объявляет — void * alloced = 0;
7054 Объявляет — size_t alloced_total = 0;
7055 Объявляет — int vertical_first;
7056 Объявляет — size_t decode_buffer_size, ring_buffer_length_bytes, ring_buffer_size, vertical_buffer_size;
7057 Объявляет — int alloc_ring_buffer_num_entries;
7059 Объявляет — int alpha_weighting_type = 0;
7060 Объявляет — int conservative_split_output_size = stbir__get_max_split( splits, vertical->scale_info.output_sub_size );
7061 Объявляет — stbir_internal_pixel_layout input_pixel_layout = stbir__pixel_layout_convert_public_to_internal[ input_pixel_layout_public ];
7062 Объявляет — stbir_internal_pixel_layout output_pixel_layout = stbir__pixel_layout_convert_public_to_internal[ output_pixel_layout_public ];
7063 Объявляет — int channels = stbir__pixel_channels[ input_pixel_layout ];
7064 Объявляет — int effective_channels = channels;
7067 Если ( ( horizontal->filter_enum != STBIR_FILTER_POINT_SAMPLE ) || ( vertical->filter_enum != STBIR_FILTER_POINT_SAMPLE ) )
7069   Если ( ( input_pixel_layout >= STBIRI_RGBA ) && ( input_pixel_layout <= STBIRI_AR ) && ( output_pixel_layout >= STBIRI_RGBA ) && ( output_pixel_layout <= STBIRI_AR ) )
7071     Если ( fast_alpha )
7073       Записывает в alpha_weighting_type значение 4
7075     Иначе
7077       Объявляет — static int fancy_alpha_effective_cnts[6] = { 7, 7, 7, 7, 3, 3 };
7078       Записывает в alpha_weighting_type значение 2
7079       Записывает в effective_channels значение fancy_alpha_effective_cnts[ input_pixel_layout - STBIRI_RGBA ]
7082   Иначе
7082     Если ( ( input_pixel_layout >= STBIRI_RGBA_PM ) && ( input_pixel_layout <= STBIRI_AR_PM ) && ( output_pixel_layout >= STBIRI_RGBA ) && ( output_pixel_layout <= STBIRI_AR ) )
7085       Записывает в alpha_weighting_type значение 3
7087     Иначе
7087       Если ( ( input_pixel_layout >= STBIRI_RGBA ) && ( input_pixel_layout <= STBIRI_AR ) && ( output_pixel_layout >= STBIRI_RGBA_PM ) && ( output_pixel_layout <= STBIRI_AR_PM ) )
7090         Записывает в alpha_weighting_type значение 1
7095 Если ( channels != stbir__pixel_channels[ output_pixel_layout ] )
7096   Возвращает 0
7099 Записывает в vertical_first значение stbir__should_do_vertical_first( stbir__compute_weights[ (int)stbir_channel_count_index[ effective_channels ] ], horizontal->filter_pixel_width, horizontal->scale_info.scale, horizontal->scale_info.output_sub_size, vertical->filter_pixel_width, vertical->scale_info.scale, vertical->scale_info.output_sub_size, vertical->is_gather, STBIR__V_FIRST_INFO_POINTER )
7104 Записывает в decode_buffer_size значение ( conservative->n1 - conservative->n0 + 1 ) * effective_channels * sizeof(float) + sizeof(float)*STBIR_INPUT_CALLBACK_PADDING
7106 Ветка препроцессора — #if defined( STBIR__SEPARATE_ALLOCATIONS ) && defined(STBIR_SIMD8)
7107   Если ( effective_channels == 3 )
7108     Обновляет decode_buffer_size операцией += с sizeof(float)
7111 Записывает в ring_buffer_length_bytes значение (size_t)horizontal->scale_info.output_sub_size * (size_t)effective_channels * sizeof(float) + sizeof(float)*STBIR_INPUT_CALLBACK_PADDING
7114 Если ( vertical_first )
7115   Записывает в ring_buffer_length_bytes значение ( decode_buffer_size + 15 ) & ~15
7117 Если ( ( ring_buffer_length_bytes & 4095 ) == 0 )
7117   Обновляет ring_buffer_length_bytes операцией += с 64*3
7120 Записывает в alloc_ring_buffer_num_entries значение vertical->filter_pixel_width + 1
7123 Если ( ( !vertical->is_gather ) && ( alloc_ring_buffer_num_entries > conservative_split_output_size ) )
7124   Записывает в alloc_ring_buffer_num_entries значение conservative_split_output_size
7126 Записывает в ring_buffer_size значение (size_t)alloc_ring_buffer_num_entries * (size_t)ring_buffer_length_bytes
7132 Записывает в vertical_buffer_size значение (size_t)horizontal->scale_info.output_sub_size * (size_t)effective_channels * sizeof(float) + sizeof(float)
7135 Цикл — for(;;)
7137   Объявляет — int i;
7138   Объявляет — void * advance_mem = alloced;
7139   Объявляет — int copy_horizontal = 0;
7140   Объявляет — stbir__sampler * possibly_use_horizontal_for_pivot = 0;
7142   Ветка препроцессора — #ifdef STBIR__SEPARATE_ALLOCATIONS
7143     Операция — #define STBIR__NEXT_PTR( ptr, size, ntype ) if ( alloced ) { void * p = STBIR_MALLOC( size, user_data); if ( p == 0 ) { stbir__free_internal_mem( info ); return 0; } (ptr) = (ntype*)p; }
7144     Ветка препроцессора — #else
7145       Операция — #define STBIR__NEXT_PTR( ptr, size, ntype ) advance_mem = (void*) ( ( ((size_t)advance_mem) + 15 ) & ~15 ); if ( alloced ) ptr = (ntype*)advance_mem; advance_mem = (char*)(((size_t)advance_mem) + (size));
7148   Вызывает STBIR__NEXT_PTR( info, sizeof( stbir__info ), stbir__info )
7150   Вызывает STBIR__NEXT_PTR( info->split_info, sizeof( stbir__per_split_info ) * splits, stbir__per_split_info )
7152   Если ( info )
7154     Объявляет — static stbir__alpha_weight_func * fancy_alpha_weights[6] = { stbir__fancy_alpha_weight_4ch, stbir__fancy_alpha_weight_4ch, stbir__fancy_alpha_weight_4ch, stbir__fancy_alpha_weight_4ch, stbir__fancy_alpha_weight_2ch, stbir__fancy_alpha_weight_2ch };
7155     Объявляет — static stbir__alpha_unweight_func * fancy_alpha_unweights[6] = { stbir__fancy_alpha_unweight_4ch, stbir__fancy_alpha_unweight_4ch, stbir__fancy_alpha_unweight_4ch, stbir__fancy_alpha_unweight_4ch, stbir__fancy_alpha_unweight_2ch, stbir__fancy_alpha_unweight_2ch };
7156     Объявляет — static stbir__alpha_weight_func * simple_alpha_weights[6] = { stbir__simple_alpha_weight_4ch, stbir__simple_alpha_weight_4ch, stbir__simple_alpha_weight_4ch, stbir__simple_alpha_weight_4ch, stbir__simple_alpha_weight_2ch, stbir__simple_alpha_weight_2ch };
7157     Объявляет — static stbir__alpha_unweight_func * simple_alpha_unweights[6] = { stbir__simple_alpha_unweight_4ch, stbir__simple_alpha_unweight_4ch, stbir__simple_alpha_unweight_4ch, stbir__simple_alpha_unweight_4ch, stbir__simple_alpha_unweight_2ch, stbir__simple_alpha_unweight_2ch };
7160     Записывает в info->alloced_mem значение alloced
7161     Записывает в info->alloced_total значение alloced_total
7163     Записывает в info->channels значение channels
7164     Записывает в info->effective_channels значение effective_channels
7166     Записывает в info->offset_x значение new_x
7167     Записывает в info->offset_y значение new_y
7168     Записывает в info->alloc_ring_buffer_num_entries значение (int)alloc_ring_buffer_num_entries
7169     Записывает в info->ring_buffer_num_entries значение 0
7170     Записывает в info->ring_buffer_length_bytes значение (int)ring_buffer_length_bytes
7171     Записывает в info->splits значение splits
7172     Записывает в info->vertical_first значение vertical_first
7174     Записывает в info->input_pixel_layout_internal значение input_pixel_layout
7175     Записывает в info->output_pixel_layout_internal значение output_pixel_layout
7178     Записывает в info->alpha_weight значение 0
7179     Записывает в info->alpha_unweight значение 0
7182     Если ( alpha_weighting_type == 2 )
7185       Записывает в info->alpha_weight значение fancy_alpha_weights[ input_pixel_layout - STBIRI_RGBA ]
7186       Записывает в info->alpha_unweight значение fancy_alpha_unweights[ output_pixel_layout - STBIRI_RGBA ]
7188     Иначе
7188       Если ( alpha_weighting_type == 4 )
7191         Записывает в info->alpha_weight значение simple_alpha_weights[ input_pixel_layout - STBIRI_RGBA ]
7192         Записывает в info->alpha_unweight значение simple_alpha_unweights[ output_pixel_layout - STBIRI_RGBA ]
7194       Иначе
7194         Если ( alpha_weighting_type == 1 )
7197           Записывает в info->alpha_weight значение simple_alpha_weights[ input_pixel_layout - STBIRI_RGBA ]
7199         Иначе
7199           Если ( alpha_weighting_type == 3 )
7202             Записывает в info->alpha_unweight значение simple_alpha_unweights[ output_pixel_layout - STBIRI_RGBA ]
7206     Если ( ( ( input_pixel_layout == STBIRI_RGB ) && ( output_pixel_layout == STBIRI_BGR ) ) || ( ( input_pixel_layout == STBIRI_BGR ) && ( output_pixel_layout == STBIRI_RGB ) ) )
7210       Если ( horizontal->scale_info.scale < 1.0f )
7211         Записывает в info->alpha_unweight значение stbir__simple_flip_3ch
7212       Иначе
7213         Записывает в info->alpha_weight значение stbir__simple_flip_3ch
7219   Цикл — for( i = 0 ; i < splits ; i++ )
7221     Вызывает STBIR__NEXT_PTR( info->split_info[i].decode_buffer, decode_buffer_size, float )
7223     Ветка препроцессора — #ifdef STBIR__SEPARATE_ALLOCATIONS
7225       Ветка препроцессора — #ifdef STBIR_SIMD8
7226         Если ( ( info ) && ( effective_channels == 3 ) )
7227           Операция — ++info->split_info[i].decode_buffer
7230       Вызывает STBIR__NEXT_PTR( info->split_info[i].ring_buffers, alloc_ring_buffer_num_entries * sizeof(float*), float* )
7232       Объявляет — int j;
7233       Цикл — for( j = 0 ; j < alloc_ring_buffer_num_entries ; j++ )
7235         Вызывает STBIR__NEXT_PTR( info->split_info[i].ring_buffers[j], ring_buffer_length_bytes, float )
7236         Ветка препроцессора — #ifdef STBIR_SIMD8
7237           Если ( ( info ) && ( effective_channels == 3 ) )
7238             Операция — ++info->split_info[i].ring_buffers[j]
7242       Ветка препроцессора — #else
7243         Вызывает STBIR__NEXT_PTR( info->split_info[i].ring_buffer, ring_buffer_size, float )
7245     Вызывает STBIR__NEXT_PTR( info->split_info[i].vertical_buffer, vertical_buffer_size, float )
7249   Если ( vertical->is_gather == 0 )
7251     Объявляет — size_t both;
7252     Объявляет — size_t temp_mem_amt;
7258     Записывает в both значение (size_t)vertical->gather_prescatter_contributors_size + (size_t)vertical->gather_prescatter_coefficients_size
7260     Ветка препроцессора — #ifdef STBIR__SEPARATE_ALLOCATIONS
7261       Записывает в temp_mem_amt значение decode_buffer_size
7263       Ветка препроцессора — #ifdef STBIR_SIMD8
7264         Если ( effective_channels == 3 )
7265           Операция — --temp_mem_amt
7267       Ветка препроцессора — #else
7268         Записывает в temp_mem_amt значение (size_t)( decode_buffer_size + ring_buffer_size + vertical_buffer_size ) * (size_t)splits
7270     Если ( temp_mem_amt >= both )
7272       Если ( info )
7274         Записывает в vertical->gather_prescatter_contributors значение (stbir__contributors*)info->split_info[0].decode_buffer
7275         Записывает в vertical->gather_prescatter_coefficients значение (float*) ( ( (char*)info->split_info[0].decode_buffer ) + vertical->gather_prescatter_contributors_size )
7278     Иначе
7281       Вызывает STBIR__NEXT_PTR( vertical->gather_prescatter_contributors, vertical->gather_prescatter_contributors_size, stbir__contributors )
7282       Вызывает STBIR__NEXT_PTR( vertical->gather_prescatter_coefficients, vertical->gather_prescatter_coefficients_size, float )
7286   Вызывает STBIR__NEXT_PTR( horizontal->contributors, horizontal->contributors_size, stbir__contributors )
7287   Вызывает STBIR__NEXT_PTR( horizontal->coefficients, horizontal->coefficients_size, float )
7290   Если ( ( horizontal->filter_kernel == vertical->filter_kernel ) && ( horizontal->filter_support == vertical->filter_support ) && ( horizontal->edge == vertical->edge ) && ( horizontal->scale_info.output_sub_size == vertical->scale_info.output_sub_size ) )
7292     Объявляет — float diff_scale = horizontal->scale_info.scale - vertical->scale_info.scale;
7293     Объявляет — float diff_shift = horizontal->scale_info.pixel_shift - vertical->scale_info.pixel_shift;
7294     Если ( diff_scale < 0.0f )
7294       Записывает в diff_scale значение -diff_scale
7295     Если ( diff_shift < 0.0f )
7295       Записывает в diff_shift значение -diff_shift
7296     Если ( ( diff_scale <= stbir__small_float ) && ( diff_shift <= stbir__small_float ) )
7298       Если ( horizontal->is_gather == vertical->is_gather )
7300         Записывает в copy_horizontal значение 1
7301         Переходит к метке — goto no_vert_alloc;
7304       Записывает в possibly_use_horizontal_for_pivot значение horizontal
7308   Вызывает STBIR__NEXT_PTR( vertical->contributors, vertical->contributors_size, stbir__contributors )
7309   Вызывает STBIR__NEXT_PTR( vertical->coefficients, vertical->coefficients_size, float )
7311   Операция — no_vert_alloc: if ( info ) { STBIR_PROFILE_BUILD_START( horizontal ); stbir__calculate_filters( horizontal, 0, user_data STBIR_ONLY_PROFILE_BUILD_SET_INFO ); // setup the horizontal gather functions // start with defaulting to the n_coeffs functions (specialized on channels and remnant leftover) info->horizontal_gather_channels = stbir__horizontal_gather_n_coeffs_funcs[ effective_channels ][ horizontal->extent_info.widest & 3 ]; // but if the number of coeffs <= 12, use another set of special cases. <=12 coeffs is any enlarging resize, or shrinking resize down to about 1/3 size if ( horizontal->extent_info.widest <= 12 ) info->horizontal_gather_channels = stbir__horizontal_gather_channels_funcs[ effective_channels ][ horizontal->extent_info.widest - 1 ]; info->scanline_extents.conservative.n0 = conservative->n0; info->scanline_extents.conservative.n1 = conservative->n1; // get exact extents stbir__get_extents( horizontal, &info->scanline_extents ); // pack the horizontal coeffs horizontal->coefficient_width = stbir__pack_coefficients(horizontal->num_contributors, horizontal->contributors, horizontal->coefficients, horizontal->coefficient_width, horizontal->extent_info.widest, info->scanline_extents.conservative.n0, info->scanline_extents.conservative.n1 ); STBIR_MEMCPY( &info->horizontal, horizontal, sizeof( stbir__sampler ) ); STBIR_PROFILE_BUILD_END( horizontal ); if ( copy_horizontal ) { STBIR_MEMCPY( &info->vertical, horizontal, sizeof( stbir__sampler ) ); } else { STBIR_PROFILE_BUILD_START( vertical ); stbir__calculate_filters( vertical, possibly_use_horizontal_for_pivot, user_data STBIR_ONLY_PROFILE_BUILD_SET_INFO ); STBIR_MEMCPY( &info->vertical, vertical, sizeof( stbir__sampler ) ); STBIR_PROFILE_BUILD_END( vertical ); } // setup the vertical split ranges stbir__get_split_info( info->split_info, info->splits, info->vertical.scale_info.output_sub_size, info->vertical.filter_pixel_margin, info->vertical.scale_info.input_full_size, info->vertical.is_gather, info->vertical.contributors ); // now we know precisely how many entries we need info->ring_buffer_num_entries = info->vertical.extent_info.widest; // we never need more ring buffer entries than the scanlines we're outputting if ( ( !info->vertical.is_gather ) && ( info->ring_buffer_num_entries > conservative_split_output_size ) ) info->ring_buffer_num_entries = conservative_split_output_size; STBIR_ASSERT( info->ring_buffer_num_entries <= info->alloc_ring_buffer_num_entries ); }
7364   Операция — #undef STBIR__NEXT_PTR
7368   Если ( info == 0 )
7370     Записывает в alloced_total значение ( 15 + (size_t)advance_mem )
7371     Записывает в alloced значение STBIR_MALLOC( alloced_total, user_data )
7372     Если ( alloced == 0 )
7373       Возвращает 0
7375   Иначе
7376     Возвращает info
```

<a id="sym-2106189"></a>

## stbir__perform_resize

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7380 · function

```
int stbir__perform_resize(stbir__info const * info,int split_start,int split_count)
```

AST · строки 7380–7394

```
7382 Объявляет — stbir__per_split_info * split_info = info->split_info + split_start;
7384 Вызывает STBIR_PROFILE_CLEAR_EXTRAS()
7386 Вызывает STBIR_PROFILE_FIRST_START( looping )
7387 Если (info->vertical.is_gather)
7388   Вызывает stbir__vertical_gather_loop( info, split_info, split_count )
7389 Иначе
7390   Вызывает stbir__vertical_scatter_loop( info, split_info, split_count )
7391 Вызывает STBIR_PROFILE_END( looping )
7393 Возвращает 1
```

<a id="sym-2106190"></a>

## stbir__update_info_from_resize

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7396 · function

```
void stbir__update_info_from_resize(stbir__info * info,STBIR_RESIZE * resize)
```

AST · строки 7396–7543

```
7398 Объявляет — static stbir__decode_pixels_func * decode_simple[STBIR_TYPE_HALF_FLOAT-STBIR_TYPE_UINT8_SRGB+1]= { /* 1ch-4ch */ stbir__decode_uint8_srgb, stbir__decode_uint8_srgb, 0, stbir__decode_float_linear, stbir__decode_half_float_linear, };
7403 Объявляет — static stbir__decode_pixels_func * decode_alphas[STBIRI_AR-STBIRI_RGBA+1][STBIR_TYPE_HALF_FLOAT-STBIR_TYPE_UINT8_SRGB+1]= { { /* RGBA */ stbir__decode_uint8_srgb4_linearalpha, stbir__decode_uint8_srgb, 0, stbir__decode_float_linear, stbir__decode_half_float_linear }, { /* BGRA */ stbir__decode_uint8_srgb4_linearalpha_BGRA, stbir__decode_uint8_srgb_BGRA, 0, stbir__decode_float_linear_BGRA, stbir__decode_half_float_linear_BGRA }, { /* ARGB */ stbir__decode_uint8_srgb4_linearalpha_ARGB, stbir__decode_uint8_srgb_ARGB, 0, stbir__decode_float_linear_ARGB, stbir__decode_half_float_linear_ARGB }, { /* ABGR */ stbir__decode_uint8_srgb4_linearalpha_ABGR, stbir__decode_uint8_srgb_ABGR, 0, stbir__decode_float_linear_ABGR, stbir__decode_half_float_linear_ABGR }, { /* RA */ stbir__decode_uint8_srgb2_linearalpha, stbir__decode_uint8_srgb, 0, stbir__decode_float_linear, stbir__decode_half_float_linear }, { /* AR */ stbir__decode_uint8_srgb2_linearalpha_AR, stbir__decode_uint8_srgb_AR, 0, stbir__decode_float_linear_AR, stbir__decode_half_float_linear_AR }, };
7413 Объявляет — static stbir__decode_pixels_func * decode_simple_scaled_or_not[2][2]= { { stbir__decode_uint8_linear_scaled, stbir__decode_uint8_linear }, { stbir__decode_uint16_linear_scaled, stbir__decode_uint16_linear }, };
7418 Объявляет — static stbir__decode_pixels_func * decode_alphas_scaled_or_not[STBIRI_AR-STBIRI_RGBA+1][2][2]= { { /* RGBA */ { stbir__decode_uint8_linear_scaled, stbir__decode_uint8_linear }, { stbir__decode_uint16_linear_scaled, stbir__decode_uint16_linear } }, { /* BGRA */ { stbir__decode_uint8_linear_scaled_BGRA, stbir__decode_uint8_linear_BGRA }, { stbir__decode_uint16_linear_scaled_BGRA, stbir__decode_uint16_linear_BGRA } }, { /* ARGB */ { stbir__decode_uint8_linear_scaled_ARGB, stbir__decode_uint8_linear_ARGB }, { stbir__decode_uint16_linear_scaled_ARGB, stbir__decode_uint16_linear_ARGB } }, { /* ABGR */ { stbir__decode_uint8_linear_scaled_ABGR, stbir__decode_uint8_linear_ABGR }, { stbir__decode_uint16_linear_scaled_ABGR, stbir__decode_uint16_linear_ABGR } }, { /* RA */ { stbir__decode_uint8_linear_scaled, stbir__decode_uint8_linear }, { stbir__decode_uint16_linear_scaled, stbir__decode_uint16_linear } }, { /* AR */ { stbir__decode_uint8_linear_scaled_AR, stbir__decode_uint8_linear_AR }, { stbir__decode_uint16_linear_scaled_AR, stbir__decode_uint16_linear_AR } } };
7428 Объявляет — static stbir__encode_pixels_func * encode_simple[STBIR_TYPE_HALF_FLOAT-STBIR_TYPE_UINT8_SRGB+1]= { /* 1ch-4ch */ stbir__encode_uint8_srgb, stbir__encode_uint8_srgb, 0, stbir__encode_float_linear, stbir__encode_half_float_linear, };
7433 Объявляет — static stbir__encode_pixels_func * encode_alphas[STBIRI_AR-STBIRI_RGBA+1][STBIR_TYPE_HALF_FLOAT-STBIR_TYPE_UINT8_SRGB+1]= { { /* RGBA */ stbir__encode_uint8_srgb4_linearalpha, stbir__encode_uint8_srgb, 0, stbir__encode_float_linear, stbir__encode_half_float_linear }, { /* BGRA */ stbir__encode_uint8_srgb4_linearalpha_BGRA, stbir__encode_uint8_srgb_BGRA, 0, stbir__encode_float_linear_BGRA, stbir__encode_half_float_linear_BGRA }, { /* ARGB */ stbir__encode_uint8_srgb4_linearalpha_ARGB, stbir__encode_uint8_srgb_ARGB, 0, stbir__encode_float_linear_ARGB, stbir__encode_half_float_linear_ARGB }, { /* ABGR */ stbir__encode_uint8_srgb4_linearalpha_ABGR, stbir__encode_uint8_srgb_ABGR, 0, stbir__encode_float_linear_ABGR, stbir__encode_half_float_linear_ABGR }, { /* RA */ stbir__encode_uint8_srgb2_linearalpha, stbir__encode_uint8_srgb, 0, stbir__encode_float_linear, stbir__encode_half_float_linear }, { /* AR */ stbir__encode_uint8_srgb2_linearalpha_AR, stbir__encode_uint8_srgb_AR, 0, stbir__encode_float_linear_AR, stbir__encode_half_float_linear_AR } };
7443 Объявляет — static stbir__encode_pixels_func * encode_simple_scaled_or_not[2][2]= { { stbir__encode_uint8_linear_scaled, stbir__encode_uint8_linear }, { stbir__encode_uint16_linear_scaled, stbir__encode_uint16_linear }, };
7448 Объявляет — static stbir__encode_pixels_func * encode_alphas_scaled_or_not[STBIRI_AR-STBIRI_RGBA+1][2][2]= { { /* RGBA */ { stbir__encode_uint8_linear_scaled, stbir__encode_uint8_linear }, { stbir__encode_uint16_linear_scaled, stbir__encode_uint16_linear } }, { /* BGRA */ { stbir__encode_uint8_linear_scaled_BGRA, stbir__encode_uint8_linear_BGRA }, { stbir__encode_uint16_linear_scaled_BGRA, stbir__encode_uint16_linear_BGRA } }, { /* ARGB */ { stbir__encode_uint8_linear_scaled_ARGB, stbir__encode_uint8_linear_ARGB }, { stbir__encode_uint16_linear_scaled_ARGB, stbir__encode_uint16_linear_ARGB } }, { /* ABGR */ { stbir__encode_uint8_linear_scaled_ABGR, stbir__encode_uint8_linear_ABGR }, { stbir__encode_uint16_linear_scaled_ABGR, stbir__encode_uint16_linear_ABGR } }, { /* RA */ { stbir__encode_uint8_linear_scaled, stbir__encode_uint8_linear }, { stbir__encode_uint16_linear_scaled, stbir__encode_uint16_linear } }, { /* AR */ { stbir__encode_uint8_linear_scaled_AR, stbir__encode_uint8_linear_AR }, { stbir__encode_uint16_linear_scaled_AR, stbir__encode_uint16_linear_AR } } };
7458 Объявляет — stbir__decode_pixels_func * decode_pixels = 0;
7459 Объявляет — stbir__encode_pixels_func * encode_pixels = 0;
7460 Объявляет — stbir_datatype input_type, output_type;
7462 Записывает в input_type значение resize->input_data_type
7463 Записывает в output_type значение resize->output_data_type
7464 Записывает в info->input_data значение resize->input_pixels
7465 Записывает в info->input_stride_bytes значение resize->input_stride_in_bytes
7466 Записывает в info->output_stride_bytes значение resize->output_stride_in_bytes
7469 Если ( ( info->horizontal.filter_enum == STBIR_FILTER_POINT_SAMPLE ) && ( info->vertical.filter_enum == STBIR_FILTER_POINT_SAMPLE ) )
7471   Если ( ( ( input_type == STBIR_TYPE_UINT8_SRGB ) || ( input_type == STBIR_TYPE_UINT8_SRGB_ALPHA ) ) && ( ( output_type == STBIR_TYPE_UINT8_SRGB ) || ( output_type == STBIR_TYPE_UINT8_SRGB_ALPHA ) ) )
7474     Записывает в input_type значение STBIR_TYPE_UINT8
7475     Записывает в output_type значение STBIR_TYPE_UINT8
7480 Если ( info->input_stride_bytes == 0 )
7481   Записывает в info->input_stride_bytes значение info->channels * info->horizontal.scale_info.input_full_size * stbir__type_size[input_type]
7483 Если ( info->output_stride_bytes == 0 )
7484   Записывает в info->output_stride_bytes значение info->channels * info->horizontal.scale_info.output_sub_size * stbir__type_size[output_type]
7487 Записывает в info->output_data значение ( (char*) resize->output_pixels ) + ( (size_t) info->offset_y * (size_t) resize->output_stride_in_bytes ) + ( info->offset_x * info->channels * stbir__type_size[output_type] )
7489 Записывает в info->in_pixels_cb значение resize->input_cb
7490 Записывает в info->user_data значение resize->user_data
7491 Записывает в info->out_pixels_cb значение resize->output_cb
7494 Если ( ( input_type == STBIR_TYPE_UINT8 ) || ( input_type == STBIR_TYPE_UINT16 ) )
7496   Объявляет — int non_scaled = 0;
7499   Если ( ( !info->alpha_weight ) && ( !info->alpha_unweight ) )
7500     Если ( ( ( input_type == STBIR_TYPE_UINT8 ) && ( output_type == STBIR_TYPE_UINT8 ) ) || ( ( input_type == STBIR_TYPE_UINT16 ) && ( output_type == STBIR_TYPE_UINT16 ) ) )
7501       Записывает в non_scaled значение 1
7503   Если ( info->input_pixel_layout_internal <= STBIRI_4CHANNEL )
7504     Записывает в decode_pixels значение decode_simple_scaled_or_not[ input_type == STBIR_TYPE_UINT16 ][ non_scaled ]
7505   Иначе
7506     Записывает в decode_pixels значение decode_alphas_scaled_or_not[ ( info->input_pixel_layout_internal - STBIRI_RGBA ) % ( STBIRI_AR-STBIRI_RGBA+1 ) ][ input_type == STBIR_TYPE_UINT16 ][ non_scaled ]
7508 Иначе
7510   Если ( info->input_pixel_layout_internal <= STBIRI_4CHANNEL )
7511     Записывает в decode_pixels значение decode_simple[ input_type - STBIR_TYPE_UINT8_SRGB ]
7512   Иначе
7513     Записывает в decode_pixels значение decode_alphas[ ( info->input_pixel_layout_internal - STBIRI_RGBA ) % ( STBIRI_AR-STBIRI_RGBA+1 ) ][ input_type - STBIR_TYPE_UINT8_SRGB ]
7517 Если ( ( output_type == STBIR_TYPE_UINT8 ) || ( output_type == STBIR_TYPE_UINT16 ) )
7519   Объявляет — int non_scaled = 0;
7522   Если ( ( !info->alpha_weight ) && ( !info->alpha_unweight ) )
7523     Если ( ( ( input_type == STBIR_TYPE_UINT8 ) && ( output_type == STBIR_TYPE_UINT8 ) ) || ( ( input_type == STBIR_TYPE_UINT16 ) && ( output_type == STBIR_TYPE_UINT16 ) ) )
7524       Записывает в non_scaled значение 1
7526   Если ( info->output_pixel_layout_internal <= STBIRI_4CHANNEL )
7527     Записывает в encode_pixels значение encode_simple_scaled_or_not[ output_type == STBIR_TYPE_UINT16 ][ non_scaled ]
7528   Иначе
7529     Записывает в encode_pixels значение encode_alphas_scaled_or_not[ ( info->output_pixel_layout_internal - STBIRI_RGBA ) % ( STBIRI_AR-STBIRI_RGBA+1 ) ][ output_type == STBIR_TYPE_UINT16 ][ non_scaled ]
7531 Иначе
7533   Если ( info->output_pixel_layout_internal <= STBIRI_4CHANNEL )
7534     Записывает в encode_pixels значение encode_simple[ output_type - STBIR_TYPE_UINT8_SRGB ]
7535   Иначе
7536     Записывает в encode_pixels значение encode_alphas[ ( info->output_pixel_layout_internal - STBIRI_RGBA ) % ( STBIRI_AR-STBIRI_RGBA+1 ) ][ output_type - STBIR_TYPE_UINT8_SRGB ]
7539 Записывает в info->input_type значение input_type
7540 Записывает в info->output_type значение output_type
7541 Записывает в info->decode_pixels значение decode_pixels
7542 Записывает в info->encode_pixels значение encode_pixels
```

<a id="sym-2106191"></a>

## stbir__clip

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7545 · function

```
void stbir__clip(int * outx,int * outsubw,int outw,double * u0,double * u1)
```

AST · строки 7545–7568

```
7547 Объявляет — double per, adj;
7548 Объявляет — int over;
7551 Если ( *outx < 0 )
7553   Записывает в per значение ( (double)*outx ) / ( (double)*outsubw )
7554   Записывает в adj значение per * ( *u1 - *u0 )
7555   Обновляет *u0 операцией -= с adj
7556   Записывает в *outx значение 0
7560 Записывает в over значение outw - ( *outx + *outsubw )
7561 Если ( over < 0 )
7563   Записывает в per значение ( (double)over ) / ( (double)*outsubw )
7564   Записывает в adj значение per * ( *u1 - *u0 )
7565   Обновляет *u1 операцией += с adj
7566   Записывает в *outsubw значение outw - *outx
```

<a id="sym-2106192"></a>

## stbir__double_to_rational

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7571 · function

```
int stbir__double_to_rational(double f,stbir_uint32 limit,stbir_uint32 * numer,stbir_uint32 * denom,int limit_denom)
```

AST · строки 7571–7646

```
7573 Объявляет — double err;
7574 Объявляет — stbir_uint64 top, bot;
7575 Объявляет — stbir_uint64 numer_last = 0;
7576 Объявляет — stbir_uint64 denom_last = 1;
7577 Объявляет — stbir_uint64 numer_estimate = 1;
7578 Объявляет — stbir_uint64 denom_estimate = 0;
7581 Записывает в top значение (stbir_uint64)( f * (double)(1 << 25) )
7582 Записывает в bot значение 1 << 25
7585 Цикл — for(;;)
7587   Объявляет — stbir_uint64 est, temp;
7590   Если ( ( ( limit_denom ) ? denom_estimate : numer_estimate ) >= limit )
7591     Выходит из ближайшего цикла или switch — break;
7594   Если ( denom_estimate )
7596     Записывает в err значение ( (double)numer_estimate / (double)denom_estimate ) - f
7597     Если ( err < 0.0 )
7597       Записывает в err значение -err
7598     Если ( err < ( 1.0 / (double)(1<<24) ) )
7601       Записывает в *numer значение (stbir_uint32) numer_estimate
7602       Записывает в *denom значение (stbir_uint32) denom_estimate
7603       Возвращает 1
7608   Если ( bot == 0 )
7609     Выходит из ближайшего цикла или switch — break;
7612   Записывает в est значение top / bot
7613   Записывает в temp значение top % bot
7614   Записывает в top значение bot
7615   Записывает в bot значение temp
7618   Записывает в temp значение est * denom_estimate + denom_last
7619   Записывает в denom_last значение denom_estimate
7620   Записывает в denom_estimate значение temp
7623   Записывает в temp значение est * numer_estimate + numer_last
7624   Записывает в numer_last значение numer_estimate
7625   Записывает в numer_estimate значение temp
7629 Если ( limit_denom )
7631   Записывает в numer_estimate значение (stbir_uint64)( f * (double)limit + 0.5 )
7632   Записывает в denom_estimate значение limit
7634 Иначе
7636   Записывает в numer_estimate значение limit
7637   Записывает в denom_estimate значение (stbir_uint64)( ( (double)limit / f ) + 0.5 )
7640 Записывает в *numer значение (stbir_uint32) numer_estimate
7641 Записывает в *denom значение (stbir_uint32) denom_estimate
7643 Записывает в err значение ( denom_estimate ) ? ( ( (double)(stbir_uint32)numer_estimate / (double)(stbir_uint32)denom_estimate ) - f ) : 1.0
7644 Если ( err < 0.0 )
7644   Записывает в err значение -err
7645 Возвращает ( err < ( 1.0 / (double)(1<<24) ) ) ? 1 : 0
```

<a id="sym-2106193"></a>

## stbir__calculate_region_transform

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7648 · function

```
int stbir__calculate_region_transform(stbir__scale_info * scale_info,int output_full_range,int * output_offset,int output_sub_range,int input_full_range,double input_s0,double input_s1)
```

AST · строки 7648–7695

```
7650 Объявляет — double output_range, input_range, output_s, input_s, ratio, scale;
7652 Записывает в input_s значение input_s1 - input_s0
7655 Если ( ( output_full_range == 0 ) || ( input_full_range == 0 ) || ( output_sub_range == 0 ) || ( input_s <= stbir__small_float ) )
7657   Возвращает 0
7660 Если ( ( *output_offset >= output_full_range ) || ( ( *output_offset + output_sub_range ) <= 0 ) || ( input_s0 >= (1.0f-stbir__small_float) ) || ( input_s1 <= stbir__small_float ) )
7661   Возвращает 0
7663 Записывает в output_range значение (double)output_full_range
7664 Записывает в input_range значение (double)input_full_range
7666 Записывает в output_s значение ( (double)output_sub_range) / output_range
7669 Записывает в ratio значение output_s / input_s
7672 Записывает в scale значение ( output_range / input_range ) * ratio
7673 Записывает в scale_info->scale значение (float)scale
7674 Записывает в scale_info->inv_scale значение (float)( 1.0 / scale )
7677 Вызывает stbir__clip( output_offset, &output_sub_range, output_full_range, &input_s0, &input_s1 )
7680 Записывает в input_s значение input_s1 - input_s0
7683 Если ( input_s <= stbir__small_float )
7684   Возвращает 0
7687 Записывает в scale_info->pixel_shift значение (float) ( input_s0 * ratio * output_range )
7689 Записывает в scale_info->scale_is_rational значение stbir__double_to_rational( scale, ( scale <= 1.0 ) ? output_full_range : input_full_range, &scale_info->scale_numerator, &scale_info->scale_denominator, ( scale >= 1.0 ) )
7691 Записывает в scale_info->input_full_size значение input_full_range
7692 Записывает в scale_info->output_sub_size значение output_sub_range
7694 Возвращает 1
```

<a id="sym-2106194"></a>

## stbir__init_and_set_layout

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7698 · function

```
void stbir__init_and_set_layout(STBIR_RESIZE * resize,stbir_pixel_layout pixel_layout,stbir_datatype data_type)
```

AST · строки 7698–7718

```
7700 Записывает в resize->input_cb значение 0
7701 Записывает в resize->output_cb значение 0
7702 Записывает в resize->user_data значение resize
7703 Записывает в resize->samplers значение 0
7704 Записывает в resize->called_alloc значение 0
7705 Записывает в resize->horizontal_filter значение STBIR_FILTER_DEFAULT
7706 Записывает в resize->horizontal_filter_kernel значение 0
7706 Записывает в resize->horizontal_filter_support значение 0
7707 Записывает в resize->vertical_filter значение STBIR_FILTER_DEFAULT
7708 Записывает в resize->vertical_filter_kernel значение 0
7708 Записывает в resize->vertical_filter_support значение 0
7709 Записывает в resize->horizontal_edge значение STBIR_EDGE_CLAMP
7710 Записывает в resize->vertical_edge значение STBIR_EDGE_CLAMP
7711 Записывает в resize->input_s0 значение 0
7711 Записывает в resize->input_t0 значение 0
7711 Записывает в resize->input_s1 значение 1
7711 Записывает в resize->input_t1 значение 1
7712 Записывает в resize->output_subx значение 0
7712 Записывает в resize->output_suby значение 0
7712 Записывает в resize->output_subw значение resize->output_w
7712 Записывает в resize->output_subh значение resize->output_h
7713 Записывает в resize->input_data_type значение data_type
7714 Записывает в resize->output_data_type значение data_type
7715 Записывает в resize->input_pixel_layout_public значение pixel_layout
7716 Записывает в resize->output_pixel_layout_public значение pixel_layout
7717 Записывает в resize->needs_rebuild значение 1
```

<a id="sym-2106195"></a>

## stbir_resize_init

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7720 · function

```
STBIRDEF void stbir_resize_init(STBIR_RESIZE * resize,const void * input_pixels,int input_w,int input_h,int input_stride_in_bytes,void * output_pixels,int output_w,int output_h,int output_stride_in_bytes,stbir_pixel_layout pixel_layout,stbir_datatype data_type)
```

AST · строки 7720–7736

```
7725 Записывает в resize->input_pixels значение input_pixels
7726 Записывает в resize->input_w значение input_w
7727 Записывает в resize->input_h значение input_h
7728 Записывает в resize->input_stride_in_bytes значение input_stride_in_bytes
7729 Записывает в resize->output_pixels значение output_pixels
7730 Записывает в resize->output_w значение output_w
7731 Записывает в resize->output_h значение output_h
7732 Записывает в resize->output_stride_in_bytes значение output_stride_in_bytes
7733 Записывает в resize->fast_alpha значение 0
7735 Вызывает stbir__init_and_set_layout( resize, pixel_layout, data_type )
```

<a id="sym-2106196"></a>

## stbir_set_datatypes

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7739 · function

```
STBIRDEF void stbir_set_datatypes(STBIR_RESIZE * resize,stbir_datatype input_type,stbir_datatype output_type)
```

AST · строки 7739–7745

```
7741 Записывает в resize->input_data_type значение input_type
7742 Записывает в resize->output_data_type значение output_type
7743 Если ( ( resize->samplers ) && ( !resize->needs_rebuild ) )
7744   Вызывает stbir__update_info_from_resize( resize->samplers, resize )
```

<a id="sym-2106197"></a>

## stbir_set_pixel_callbacks

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7747 · function

```
STBIRDEF void stbir_set_pixel_callbacks(STBIR_RESIZE * resize,stbir_input_callback * input_cb,stbir_output_callback * output_cb)
```

AST · строки 7747–7757

```
7749 Записывает в resize->input_cb значение input_cb
7750 Записывает в resize->output_cb значение output_cb
7752 Если ( ( resize->samplers ) && ( !resize->needs_rebuild ) )
7754   Записывает в resize->samplers->in_pixels_cb значение input_cb
7755   Записывает в resize->samplers->out_pixels_cb значение output_cb
```

<a id="sym-2106198"></a>

## stbir_set_user_data

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7759 · function

```
STBIRDEF void stbir_set_user_data(STBIR_RESIZE * resize,void * user_data)
```

AST · строки 7759–7764

```
7761 Записывает в resize->user_data значение user_data
7762 Если ( ( resize->samplers ) && ( !resize->needs_rebuild ) )
7763   Записывает в resize->samplers->user_data значение user_data
```

<a id="sym-2106199"></a>

## stbir_set_buffer_ptrs

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7766 · function

```
STBIRDEF void stbir_set_buffer_ptrs(STBIR_RESIZE * resize,const void * input_pixels,int input_stride_in_bytes,void * output_pixels,int output_stride_in_bytes)
```

AST · строки 7766–7774

```
7768 Записывает в resize->input_pixels значение input_pixels
7769 Записывает в resize->input_stride_in_bytes значение input_stride_in_bytes
7770 Записывает в resize->output_pixels значение output_pixels
7771 Записывает в resize->output_stride_in_bytes значение output_stride_in_bytes
7772 Если ( ( resize->samplers ) && ( !resize->needs_rebuild ) )
7773   Вызывает stbir__update_info_from_resize( resize->samplers, resize )
```

<a id="sym-2106200"></a>

## stbir_set_edgemodes

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7777 · function

```
STBIRDEF int stbir_set_edgemodes(STBIR_RESIZE * resize,stbir_edge horizontal_edge,stbir_edge vertical_edge)
```

AST · строки 7777–7783

```
7779 Записывает в resize->horizontal_edge значение horizontal_edge
7780 Записывает в resize->vertical_edge значение vertical_edge
7781 Записывает в resize->needs_rebuild значение 1
7782 Возвращает 1
```

<a id="sym-2106201"></a>

## stbir_set_filters

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7785 · function

```
STBIRDEF int stbir_set_filters(STBIR_RESIZE * resize,stbir_filter horizontal_filter,stbir_filter vertical_filter)
```

AST · строки 7785–7791

```
7787 Записывает в resize->horizontal_filter значение horizontal_filter
7788 Записывает в resize->vertical_filter значение vertical_filter
7789 Записывает в resize->needs_rebuild значение 1
7790 Возвращает 1
```

<a id="sym-2106202"></a>

## stbir_set_filter_callbacks

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7793 · function

```
STBIRDEF int stbir_set_filter_callbacks(STBIR_RESIZE * resize,stbir__kernel_callback * horizontal_filter,stbir__support_callback * horizontal_support,stbir__kernel_callback * vertical_filter,stbir__support_callback * vertical_support)
```

AST · строки 7793–7799

```
7795 Записывает в resize->horizontal_filter_kernel значение horizontal_filter
7795 Записывает в resize->horizontal_filter_support значение horizontal_support
7796 Записывает в resize->vertical_filter_kernel значение vertical_filter
7796 Записывает в resize->vertical_filter_support значение vertical_support
7797 Записывает в resize->needs_rebuild значение 1
7798 Возвращает 1
```

<a id="sym-2106203"></a>

## stbir_set_pixel_layouts

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7801 · function

```
STBIRDEF int stbir_set_pixel_layouts(STBIR_RESIZE * resize,stbir_pixel_layout input_pixel_layout,stbir_pixel_layout output_pixel_layout)
```

AST · строки 7801–7807

```
7803 Записывает в resize->input_pixel_layout_public значение input_pixel_layout
7804 Записывает в resize->output_pixel_layout_public значение output_pixel_layout
7805 Записывает в resize->needs_rebuild значение 1
7806 Возвращает 1
```

<a id="sym-2106204"></a>

## stbir_set_non_pm_alpha_speed_over_quality

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7810 · function

```
STBIRDEF int stbir_set_non_pm_alpha_speed_over_quality(STBIR_RESIZE * resize,int non_pma_alpha_speed_over_quality)
```

AST · строки 7810–7815

```
7812 Записывает в resize->fast_alpha значение non_pma_alpha_speed_over_quality
7813 Записывает в resize->needs_rebuild значение 1
7814 Возвращает 1
```

<a id="sym-2106205"></a>

## stbir_set_input_subrect

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7817 · function

```
STBIRDEF int stbir_set_input_subrect(STBIR_RESIZE * resize,double s0,double t0,double s1,double t1)
```

AST · строки 7817–7833

```
7819 Записывает в resize->input_s0 значение s0
7820 Записывает в resize->input_t0 значение t0
7821 Записывает в resize->input_s1 значение s1
7822 Записывает в resize->input_t1 значение t1
7823 Записывает в resize->needs_rebuild значение 1
7826 Если ( ( s1 < stbir__small_float ) || ( (s1-s0) < stbir__small_float ) || ( t1 < stbir__small_float ) || ( (t1-t0) < stbir__small_float ) || ( s0 > (1.0f-stbir__small_float) ) || ( t0 > (1.0f-stbir__small_float) ) )
7830   Возвращает 0
7832 Возвращает 1
```

<a id="sym-2106206"></a>

## stbir_set_output_pixel_subrect

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7835 · function

```
STBIRDEF int stbir_set_output_pixel_subrect(STBIR_RESIZE * resize,int subx,int suby,int subw,int subh)
```

AST · строки 7835–7848

```
7837 Записывает в resize->output_subx значение subx
7838 Записывает в resize->output_suby значение suby
7839 Записывает в resize->output_subw значение subw
7840 Записывает в resize->output_subh значение subh
7841 Записывает в resize->needs_rebuild значение 1
7844 Если ( ( subx >= resize->output_w ) || ( ( subx + subw ) <= 0 ) || ( suby >= resize->output_h ) || ( ( suby + subh ) <= 0 ) || ( subw == 0 ) || ( subh == 0 ) )
7845   Возвращает 0
7847 Возвращает 1
```

<a id="sym-2106207"></a>

## stbir_set_pixel_subrect

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7850 · function

```
STBIRDEF int stbir_set_pixel_subrect(STBIR_RESIZE * resize,int subx,int suby,int subw,int subh)
```

AST · строки 7850–7874

```
7852 Объявляет — double s0, t0, s1, t1;
7854 Записывает в s0 значение ( (double)subx ) / ( (double)resize->output_w )
7855 Записывает в t0 значение ( (double)suby ) / ( (double)resize->output_h )
7856 Записывает в s1 значение ( (double)(subx+subw) ) / ( (double)resize->output_w )
7857 Записывает в t1 значение ( (double)(suby+subh) ) / ( (double)resize->output_h )
7859 Записывает в resize->input_s0 значение s0
7860 Записывает в resize->input_t0 значение t0
7861 Записывает в resize->input_s1 значение s1
7862 Записывает в resize->input_t1 значение t1
7863 Записывает в resize->output_subx значение subx
7864 Записывает в resize->output_suby значение suby
7865 Записывает в resize->output_subw значение subw
7866 Записывает в resize->output_subh значение subh
7867 Записывает в resize->needs_rebuild значение 1
7870 Если ( ( subx >= resize->output_w ) || ( ( subx + subw ) <= 0 ) || ( suby >= resize->output_h ) || ( ( suby + subh ) <= 0 ) || ( subw == 0 ) || ( subh == 0 ) )
7871   Возвращает 0
7873 Возвращает 1
```

<a id="sym-2106208"></a>

## stbir__perform_build

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7876 · function

```
int stbir__perform_build(STBIR_RESIZE * resize,int splits)
```

AST с фрагментами · строки 7876–7947

```
7878 Объявляет — stbir__contributors conservative = { 0, 0 };
7879 Объявляет — stbir__sampler horizontal, vertical;
7880 Объявляет — int new_output_subx, new_output_suby;
7881 Объявляет — stbir__info * out_info;
7882 Ветка препроцессора — #ifdef STBIR_PROFILE
7883   Объявляет — stbir__info profile_infod;
7884   Объявляет — stbir__info * profile_info = &profile_infod;
7888 Если ( resize->samplers )
7889   Возвращает 0
7891 Операция — #define STBIR_RETURN_ERROR_AND_ASSERT( exp ) STBIR_ASSERT( !(exp) ); if (exp) return 0;
7892 Вызывает STBIR_RETURN_ERROR_AND_ASSERT( (unsigned)resize->horizontal_filter >= STBIR_FILTER_OTHER)
7893 Вызывает STBIR_RETURN_ERROR_AND_ASSERT( (unsigned)resize->vertical_filter >= STBIR_FILTER_OTHER)
7894 Операция — #undef STBIR_RETURN_ERROR_AND_ASSERT
7896 Если ( splits <= 0 )
7897   Возвращает 0
7899 Вызывает STBIR_PROFILE_BUILD_FIRST_START( build )
7901 Записывает в new_output_subx значение resize->output_subx
7902 Записывает в new_output_suby значение resize->output_suby
7905 Если ( !stbir__calculate_region_transform( &horizontal.scale_info, resize->output_w, &new_output_subx, resize->output_subw, resize->input_w, resize->input_s0, resize->input_s1 ) )
7906   Возвращает 0
7909 Если ( !stbir__calculate_region_transform( &vertical.scale_info, resize->output_h, &new_output_suby, resize->output_subh, resize->input_h, resize->input_t0, resize->input_t1 ) )
7910   Возвращает 0
7913 Если ( ( horizontal.scale_info.output_sub_size == 0 ) || ( vertical.scale_info.output_sub_size == 0 ) )
7914   Возвращает 0
7916 Вызывает stbir__set_sampler(&horizontal, resize->horizontal_filter, resize->horizontal_filter_kernel, resize->horizontal_filter_support, resize->horizontal_edge, &horizontal.scale_info, 1, resize->user_data )
7917 Вызывает stbir__get_conservative_extents( &horizontal, &conservative, resize->user_data )
7918 Вызывает stbir__set_sampler(&vertical, resize->vertical_filter, resize->vertical_filter_kernel, resize->vertical_filter_support, resize->vertical_edge, &vertical.scale_info, 0, resize->user_data )
7920 Если ( ( vertical.scale_info.output_sub_size / splits ) < STBIR_FORCE_MINIMUM_SCANLINES_FOR_SPLITS )
7922   Записывает в splits значение vertical.scale_info.output_sub_size / STBIR_FORCE_MINIMUM_SCANLINES_FOR_SPLITS
7923   Если ( splits == 0 )
7923     Записывает в splits значение 1
7926 Вызывает STBIR_PROFILE_BUILD_START( alloc )
7927 Записывает в out_info значение stbir__alloc_internal_mem_and_build_samplers( &horizontal, &vertical, &conservative, resize->input_pixel_layout_public, resize->output_pixel_layout_public, splits, new_output_subx, new_output_suby, resize->fast_alpha, resize->user_data STBIR_ONLY_PROFILE_BUILD_SET_INFO )
7928 Вызывает STBIR_PROFILE_BUILD_END( alloc )
7929 Вызывает STBIR_PROFILE_BUILD_END( build )
7931 Если ( out_info )
7933   Записывает в resize->splits значение splits
7934   Записывает в resize->samplers значение out_info
7935   Записывает в resize->needs_rebuild значение 0
7936   Ветка препроцессора — #ifdef STBIR_PROFILE
7937     Вызывает STBIR_MEMCPY( &out_info->profile, &profile_infod.profile, sizeof( out_info->profile ) )
7941   Вызывает stbir__update_info_from_resize( out_info, resize )
7943   Возвращает splits
7946 Возвращает 0
```

<a id="sym-2106209"></a>

## stbir_free_samplers

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7949 · function

```
STBIRDEF void stbir_free_samplers(STBIR_RESIZE * resize)
```

AST · строки 7949–7957

```
7951 Если ( resize->samplers )
7953   Вызывает stbir__free_internal_mem( resize->samplers )
7954   Записывает в resize->samplers значение 0
7955   Записывает в resize->called_alloc значение 0
```

<a id="sym-2106210"></a>

## stbir_build_samplers_with_splits

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7959 · function

```
STBIRDEF int stbir_build_samplers_with_splits(STBIR_RESIZE * resize,int splits)
```

AST · строки 7959–7973

```
7961 Если ( ( resize->samplers == 0 ) || ( resize->needs_rebuild ) )
7963   Если ( resize->samplers )
7964     Вызывает stbir_free_samplers( resize )
7966   Записывает в resize->called_alloc значение 1
7967   Возвращает stbir__perform_build( resize, splits )
7970 Вызывает STBIR_PROFILE_BUILD_CLEAR( resize->samplers )
7972 Возвращает 1
```

<a id="sym-2106211"></a>

## stbir_build_samplers

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7975 · function

```
STBIRDEF int stbir_build_samplers(STBIR_RESIZE * resize)
```

Возвращает результат stbir_build_samplers_with_splits с аргументами  resize, 1 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7975–7978

```
7977 Возвращает stbir_build_samplers_with_splits( resize, 1 )
```

<a id="sym-2106212"></a>

## stbir_resize_extended

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 7980 · function

```
STBIRDEF int stbir_resize_extended(STBIR_RESIZE * resize)
```

AST · строки 7980–8022

```
7982 Объявляет — int result;
7984 Если ( ( resize->samplers == 0 ) || ( resize->needs_rebuild ) )
7986   Объявляет — int alloc_state = resize->called_alloc;
7988   Если ( resize->samplers )
7990     Вызывает stbir__free_internal_mem( resize->samplers )
7991     Записывает в resize->samplers значение 0
7994   Если ( !stbir_build_samplers( resize ) )
7995     Возвращает 0
7997   Записывает в resize->called_alloc значение alloc_state
8002   Если ( resize->samplers == 0 )
8003     Возвращает 1
8005 Иначе
8008   Вызывает STBIR_PROFILE_BUILD_CLEAR( resize->samplers )
8012 Записывает в result значение stbir__perform_resize( resize->samplers, 0, resize->splits )
8015 Если ( !resize->called_alloc )
8017   Вызывает stbir_free_samplers( resize )
8018   Записывает в resize->samplers значение 0
8021 Возвращает result
```

<a id="sym-2106213"></a>

## stbir_resize_extended_split

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8024 · function

```
STBIRDEF int stbir_resize_extended_split(STBIR_RESIZE * resize,int split_start,int split_count)
```

AST · строки 8024–8041

```
8026 Вызывает STBIR_ASSERT( resize->samplers )
8029 Если ( ( split_start == -1 ) || ( ( split_start == 0 ) && ( split_count == resize->splits ) ) )
8030   Возвращает stbir_resize_extended( resize )
8033 Если ( ( resize->samplers == 0 ) || ( resize->needs_rebuild ) )
8034   Возвращает 0
8036 Если ( ( split_start >= resize->splits ) || ( split_start < 0 ) || ( ( split_start + split_count ) > resize->splits ) || ( split_count <= 0 ) )
8037   Возвращает 0
8040 Возвращает stbir__perform_resize( resize->samplers, split_start, split_count )
```

<a id="sym-2106214"></a>

## stbir_quick_resize_helper

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8044 · function

```
void * stbir_quick_resize_helper(const void * input_pixels,int input_w,int input_h,int input_stride_in_bytes,void * output_pixels,int output_w,int output_h,int output_stride_in_bytes,stbir_pixel_layout pixel_layout,stbir_datatype data_type,stbir_edge edge,stbir_filter filter)
```

AST · строки 8044–8116

```
8048 Объявляет — STBIR_RESIZE resize;
8049 Объявляет — int scanline_output_in_bytes;
8050 Объявляет — int positive_output_stride_in_bytes;
8051 Объявляет — void * start_ptr;
8052 Объявляет — void * free_ptr;
8054 Записывает в scanline_output_in_bytes значение output_w * stbir__type_size[ data_type ] * stbir__pixel_channels[ stbir__pixel_layout_convert_public_to_internal[ pixel_layout ] ]
8055 Если ( scanline_output_in_bytes == 0 )
8056   Возвращает 0
8059 Если ( output_stride_in_bytes == 0 )
8060   Записывает в output_stride_in_bytes значение scanline_output_in_bytes
8063 Записывает в positive_output_stride_in_bytes значение output_stride_in_bytes
8064 Если ( positive_output_stride_in_bytes < 0 )
8065   Записывает в positive_output_stride_in_bytes значение -positive_output_stride_in_bytes
8068 Если ( positive_output_stride_in_bytes < scanline_output_in_bytes )
8069   Возвращает 0
8071 Записывает в start_ptr значение output_pixels
8072 Записывает в free_ptr значение 0
8075 Если ( output_pixels == 0 )
8077   Объявляет — size_t size;
8078   Объявляет — char * ptr;
8080   Записывает в size значение (size_t)positive_output_stride_in_bytes * (size_t)output_h
8081   Если ( size == 0 )
8082     Возвращает 0
8084   Записывает в ptr значение (char*) STBIR_MALLOC( size, 0 )
8085   Если ( ptr == 0 )
8086     Возвращает 0
8088   Записывает в free_ptr значение ptr
8091   Если ( output_stride_in_bytes < 0 )
8092     Записывает в start_ptr значение ptr + ( (size_t)positive_output_stride_in_bytes * (size_t)( output_h - 1 ) )
8093   Иначе
8094     Записывает в start_ptr значение ptr
8098 Вызывает stbir_resize_init( &resize, input_pixels, input_w, input_h, input_stride_in_bytes, start_ptr, output_w, output_h, output_stride_in_bytes, pixel_layout, data_type )
8103 Записывает в resize.horizontal_edge значение edge
8104 Записывает в resize.vertical_edge значение edge
8105 Записывает в resize.horizontal_filter значение filter
8106 Записывает в resize.vertical_filter значение filter
8108 Если ( !stbir_resize_extended( &resize ) )
8110   Если ( free_ptr )
8111     Вызывает STBIR_FREE( free_ptr, 0 )
8112   Возвращает 0
8115 Возвращает (free_ptr) ? free_ptr : start_ptr
```

<a id="sym-2106215"></a>

## stbir_resize_uint8_linear

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8120 · function

```
STBIRDEF unsigned char * stbir_resize_uint8_linear(const unsigned char * input_pixels,int input_w,int input_h,int input_stride_in_bytes,unsigned char * output_pixels,int output_w,int output_h,int output_stride_in_bytes,stbir_pixel_layout pixel_layout)
```

AST · строки 8120–8127

```
8124 Возвращает (unsigned char *) stbir_quick_resize_helper( input_pixels , input_w , input_h, input_stride_in_bytes, output_pixels, output_w, output_h, output_stride_in_bytes, pixel_layout, STBIR_TYPE_UINT8, STBIR_EDGE_CLAMP, STBIR_FILTER_DEFAULT )
```

<a id="sym-2106216"></a>

## stbir_resize_uint8_srgb

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8129 · function

```
STBIRDEF unsigned char * stbir_resize_uint8_srgb(const unsigned char * input_pixels,int input_w,int input_h,int input_stride_in_bytes,unsigned char * output_pixels,int output_w,int output_h,int output_stride_in_bytes,stbir_pixel_layout pixel_layout)
```

AST · строки 8129–8136

```
8133 Возвращает (unsigned char *) stbir_quick_resize_helper( input_pixels , input_w , input_h, input_stride_in_bytes, output_pixels, output_w, output_h, output_stride_in_bytes, pixel_layout, STBIR_TYPE_UINT8_SRGB, STBIR_EDGE_CLAMP, STBIR_FILTER_DEFAULT )
```

<a id="sym-2106217"></a>

## stbir_resize_float_linear

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8139 · function

```
STBIRDEF float * stbir_resize_float_linear(const float * input_pixels,int input_w,int input_h,int input_stride_in_bytes,float * output_pixels,int output_w,int output_h,int output_stride_in_bytes,stbir_pixel_layout pixel_layout)
```

AST · строки 8139–8146

```
8143 Возвращает (float *) stbir_quick_resize_helper( input_pixels , input_w , input_h, input_stride_in_bytes, output_pixels, output_w, output_h, output_stride_in_bytes, pixel_layout, STBIR_TYPE_FLOAT, STBIR_EDGE_CLAMP, STBIR_FILTER_DEFAULT )
```

<a id="sym-2106218"></a>

## stbir_resize

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8149 · function

```
STBIRDEF void * stbir_resize(const void * input_pixels,int input_w,int input_h,int input_stride_in_bytes,void * output_pixels,int output_w,int output_h,int output_stride_in_bytes,stbir_pixel_layout pixel_layout,stbir_datatype data_type,stbir_edge edge,stbir_filter filter)
```

AST · строки 8149–8157

```
8154 Возвращает (void *) stbir_quick_resize_helper( input_pixels , input_w , input_h, input_stride_in_bytes, output_pixels, output_w, output_h, output_stride_in_bytes, pixel_layout, data_type, edge, filter )
```

<a id="sym-2106219"></a>

## stbir_resize_build_profile_info

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8161 · function

```
STBIRDEF void stbir_resize_build_profile_info(STBIR_PROFILE_INFO * info,STBIR_RESIZE const * resize)
```

AST · строки 8161–8177

```
8163 Объявляет — static char const * bdescriptions[6] = { "Building", "Allocating", "Horizontal sampler", "Vertical sampler", "Coefficient cleanup", "Coefficient pivot" } ;
8164 Объявляет — stbir__info* samp = resize->samplers;
8165 Объявляет — int i;
8167 Операция — typedef int testa[ (STBIR__ARRAY_SIZE( bdescriptions ) == (STBIR__ARRAY_SIZE( samp->profile.array )-1) )?1:-1];
8168 Операция — typedef int testb[ (sizeof( samp->profile.array ) == (sizeof(samp->profile.named)) )?1:-1];
8169 Операция — typedef int testc[ (sizeof( info->clocks ) >= (sizeof(samp->profile.named)) )?1:-1];
8171 Цикл — for( i = 0 ; i < STBIR__ARRAY_SIZE( bdescriptions ) ; i++)
8172   Записывает в info->clocks[i] значение samp->profile.array[i+1]
8174 Записывает в info->total_clocks значение samp->profile.named.total
8175 Записывает в info->descriptions значение bdescriptions
8176 Записывает в info->count значение STBIR__ARRAY_SIZE( bdescriptions )
```

<a id="sym-2106220"></a>

## stbir_resize_split_profile_info

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8179 · function

```
STBIRDEF void stbir_resize_split_profile_info(STBIR_PROFILE_INFO * info,STBIR_RESIZE const * resize,int split_start,int split_count)
```

AST · строки 8179–8217

```
8181 Объявляет — static char const * descriptions[7] = { "Looping", "Vertical sampling", "Horizontal sampling", "Scanline input", "Scanline output", "Alpha weighting", "Alpha unweighting" };
8182 Объявляет — stbir__per_split_info * split_info;
8183 Объявляет — int s, i;
8185 Операция — typedef int testa[ (STBIR__ARRAY_SIZE( descriptions ) == (STBIR__ARRAY_SIZE( split_info->profile.array )-1) )?1:-1];
8186 Операция — typedef int testb[ (sizeof( split_info->profile.array ) == (sizeof(split_info->profile.named)) )?1:-1];
8187 Операция — typedef int testc[ (sizeof( info->clocks ) >= (sizeof(split_info->profile.named)) )?1:-1];
8189 Если ( split_start == -1 )
8191   Записывает в split_start значение 0
8192   Записывает в split_count значение resize->samplers->splits
8195 Если ( ( split_start >= resize->splits ) || ( split_start < 0 ) || ( ( split_start + split_count ) > resize->splits ) || ( split_count <= 0 ) )
8197   Записывает в info->total_clocks значение 0
8198   Записывает в info->descriptions значение 0
8199   Записывает в info->count значение 0
8200   Завершает вызов без значения
8203 Записывает в split_info значение resize->samplers->split_info + split_start
8206 Цикл — for( i = 0 ; i < STBIR__ARRAY_SIZE( descriptions ) ; i++ )
8208   Объявляет — stbir_uint64 sum = 0;
8209   Цикл — for( s = 0 ; s < split_count ; s++ )
8210     Обновляет sum операцией += с split_info[s].profile.array[i+1]
8211   Записывает в info->clocks[i] значение sum
8214 Записывает в info->total_clocks значение split_info->profile.named.total
8215 Записывает в info->descriptions значение descriptions
8216 Записывает в info->count значение STBIR__ARRAY_SIZE( descriptions )
```

<a id="sym-2106221"></a>

## stbir_resize_extended_profile_info

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8219 · function

```
STBIRDEF void stbir_resize_extended_profile_info(STBIR_PROFILE_INFO * info,STBIR_RESIZE const * resize)
```

Передаёт управление stbir_resize_split_profile_info с аргументами  info, resize, -1, 0 . Сам вызов записан как отдельная инструкция.

AST · строки 8219–8222

```
8221 Вызывает stbir_resize_split_profile_info( info, resize, -1, 0 )
```

<a id="sym-2106222"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8293 · function

```
float * STBIR__CODER_NAME(stbir__decode_uint8_linear_scaled)
```

AST с фрагментами · строки 8293–8393

```
8295 Объявляет — float STBIR_STREAMOUT_PTR( * ) decode = decodep;
8296 Объявляет — float * decode_end = (float*) decode + width_times_channels;
8297 Объявляет — unsigned char const * input = (unsigned char const*)inputp;
8299 Ветка препроцессора — #ifdef STBIR_SIMD
8300   Объявляет — unsigned char const * end_input_m16 = input + width_times_channels - 16;
8301   Если ( width_times_channels >= 16 )
8303     Обновляет decode_end операцией -= с 16
8304     Объявляет — STBIR_NO_UNROLL_LOOP_START_INF_FOR for(;
8305     Операция — ;
8305     Фрагмент с неоднозначным синтаксисом — )
8307     Ветка препроцессора — #ifdef STBIR_SIMD8
8308       Объявляет — stbir__simdi i;
8308       Объявляет — stbir__simdi8 o0,o1;
8309       Объявляет — stbir__simdf8 of0, of1;
8310       Вызывает STBIR_NO_UNROLL(decode)
8311       Вызывает stbir__simdi_load( i, input )
8312       Вызывает stbir__simdi8_expand_u8_to_u32( o0, o1, i )
8313       Вызывает stbir__simdi8_convert_i32_to_float( of0, o0 )
8314       Вызывает stbir__simdi8_convert_i32_to_float( of1, o1 )
8315       Вызывает stbir__simdf8_mult( of0, of0, STBIR_max_uint8_as_float_inverted8)
8316       Вызывает stbir__simdf8_mult( of1, of1, STBIR_max_uint8_as_float_inverted8)
8317       Вызывает stbir__decode_simdf8_flip( of0 )
8318       Вызывает stbir__decode_simdf8_flip( of1 )
8319       Вызывает stbir__simdf8_store( decode + 0, of0 )
8320       Вызывает stbir__simdf8_store( decode + 8, of1 )
8321       Ветка препроцессора — #else
8322         Объявляет — stbir__simdi i, o0, o1, o2, o3;
8323         Объявляет — stbir__simdf of0, of1, of2, of3;
8324         Вызывает STBIR_NO_UNROLL(decode)
8325         Вызывает stbir__simdi_load( i, input )
8326         Вызывает stbir__simdi_expand_u8_to_u32( o0,o1,o2,o3,i)
8327         Вызывает stbir__simdi_convert_i32_to_float( of0, o0 )
8328         Вызывает stbir__simdi_convert_i32_to_float( of1, o1 )
8329         Вызывает stbir__simdi_convert_i32_to_float( of2, o2 )
8330         Вызывает stbir__simdi_convert_i32_to_float( of3, o3 )
8331         Вызывает stbir__simdf_mult( of0, of0, STBIR__CONSTF(STBIR_max_uint8_as_float_inverted) )
8332         Вызывает stbir__simdf_mult( of1, of1, STBIR__CONSTF(STBIR_max_uint8_as_float_inverted) )
8333         Вызывает stbir__simdf_mult( of2, of2, STBIR__CONSTF(STBIR_max_uint8_as_float_inverted) )
8334         Вызывает stbir__simdf_mult( of3, of3, STBIR__CONSTF(STBIR_max_uint8_as_float_inverted) )
8335         Вызывает stbir__decode_simdf4_flip( of0 )
8336         Вызывает stbir__decode_simdf4_flip( of1 )
8337         Вызывает stbir__decode_simdf4_flip( of2 )
8338         Вызывает stbir__decode_simdf4_flip( of3 )
8339         Вызывает stbir__simdf_store( decode + 0, of0 )
8340         Вызывает stbir__simdf_store( decode + 4, of1 )
8341         Вызывает stbir__simdf_store( decode + 8, of2 )
8342         Вызывает stbir__simdf_store( decode + 12, of3 )
8344     Обновляет decode операцией += с 16
8345     Обновляет input операцией += с 16
8346     Если ( decode <= decode_end )
8347       Переходит к следующей итерации — continue;
8348     Если ( decode == ( decode_end + 16 ) )
8349       Выходит из ближайшего цикла или switch — break;
8350     Записывает в decode значение decode_end
8351     Записывает в input значение end_input_m16
8353     Возвращает decode_end + 16
8358 Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
8359   Обновляет decode операцией += с 4
8360   Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( decode <= decode_end )
8363   Вызывает STBIR_SIMD_NO_UNROLL(decode)
8364   Записывает в decode[0-4] значение ((float)(input[stbir__decode_order0])) * stbir__max_uint8_as_float_inverted
8365   Записывает в decode[1-4] значение ((float)(input[stbir__decode_order1])) * stbir__max_uint8_as_float_inverted
8366   Записывает в decode[2-4] значение ((float)(input[stbir__decode_order2])) * stbir__max_uint8_as_float_inverted
8367   Записывает в decode[3-4] значение ((float)(input[stbir__decode_order3])) * stbir__max_uint8_as_float_inverted
8368   Обновляет decode операцией += с 4
8369   Обновляет input операцией += с 4
8371   Обновляет decode операцией -= с 4
8375 Ветка препроцессора — #if stbir__coder_min_num < 4
8376   Объявляет — STBIR_NO_UNROLL_LOOP_START while( decode < decode_end )
8379   Вызывает STBIR_NO_UNROLL(decode)
8380   Записывает в decode[0] значение ((float)(input[stbir__decode_order0])) * stbir__max_uint8_as_float_inverted
8381   Ветка препроцессора — #if stbir__coder_min_num >= 2
8382     Записывает в decode[1] значение ((float)(input[stbir__decode_order1])) * stbir__max_uint8_as_float_inverted
8384   Ветка препроцессора — #if stbir__coder_min_num >= 3
8385     Записывает в decode[2] значение ((float)(input[stbir__decode_order2])) * stbir__max_uint8_as_float_inverted
8387   Обновляет decode операцией += с stbir__coder_min_num
8388   Обновляет input операцией += с stbir__coder_min_num
8392 Возвращает decode_end
```

<a id="sym-2106223"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8395 · function

```
void STBIR__CODER_NAME(stbir__encode_uint8_linear_scaled)
```

AST с фрагментами · строки 8395–8510

```
8397 Объявляет — unsigned char STBIR_SIMD_STREAMOUT_PTR( * ) output = (unsigned char *) outputp;
8398 Объявляет — unsigned char * end_output = ( (unsigned char *) output ) + width_times_channels;
8400 Ветка препроцессора — #ifdef STBIR_SIMD
8401   Если ( width_times_channels >= stbir__simdfX_float_count*2 )
8403     Объявляет — float const * end_encode_m8 = encode + width_times_channels - stbir__simdfX_float_count*2;
8404     Обновляет end_output операцией -= с stbir__simdfX_float_count*2
8405     Объявляет — STBIR_NO_UNROLL_LOOP_START_INF_FOR for(;
8406     Операция — ;
8406     Фрагмент с неоднозначным синтаксисом — )
8408     Объявляет — stbir__simdfX e0, e1;
8409     Объявляет — stbir__simdi i;
8410     Вызывает STBIR_SIMD_NO_UNROLL(encode)
8411     Вызывает stbir__simdfX_madd_mem( e0, STBIR_simd_point5X, STBIR_max_uint8_as_floatX, encode )
8412     Вызывает stbir__simdfX_madd_mem( e1, STBIR_simd_point5X, STBIR_max_uint8_as_floatX, encode+stbir__simdfX_float_count )
8413     Вызывает stbir__encode_simdfX_unflip( e0 )
8414     Вызывает stbir__encode_simdfX_unflip( e1 )
8415     Ветка препроцессора — #ifdef STBIR_SIMD8
8416       Вызывает stbir__simdf8_pack_to_16bytes( i, e0, e1 )
8417       Вызывает stbir__simdi_store( output, i )
8418       Ветка препроцессора — #else
8419         Вызывает stbir__simdf_pack_to_8bytes( i, e0, e1 )
8420         Вызывает stbir__simdi_store2( output, i )
8422     Обновляет encode операцией += с stbir__simdfX_float_count*2
8423     Обновляет output операцией += с stbir__simdfX_float_count*2
8424     Если ( output <= end_output )
8425       Переходит к следующей итерации — continue;
8426     Если ( output == ( end_output + stbir__simdfX_float_count*2 ) )
8427       Выходит из ближайшего цикла или switch — break;
8428     Записывает в output значение end_output
8429     Записывает в encode значение end_encode_m8
8431     Завершает вызов без значения
8435   Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
8436     Обновляет output операцией += с 4
8437     Объявляет — STBIR_NO_UNROLL_LOOP_START while( output <= end_output )
8440     Объявляет — stbir__simdf e0;
8441     Объявляет — stbir__simdi i0;
8442     Вызывает STBIR_NO_UNROLL(encode)
8443     Вызывает stbir__simdf_load( e0, encode )
8444     Вызывает stbir__simdf_madd( e0, STBIR__CONSTF(STBIR_simd_point5), STBIR__CONSTF(STBIR_max_uint8_as_float), e0 )
8445     Вызывает stbir__encode_simdf4_unflip( e0 )
8446     Вызывает stbir__simdf_pack_to_8bytes( i0, e0, e0 )
8447     Записывает в *(int*)(output-4) значение stbir__simdi_to_int( i0 )
8448     Обновляет output операцией += с 4
8449     Обновляет encode операцией += с 4
8451     Обновляет output операцией -= с 4
8455   Ветка препроцессора — #if stbir__coder_min_num < 4
8456     Объявляет — STBIR_NO_UNROLL_LOOP_START while( output < end_output )
8459     Объявляет — stbir__simdf e0;
8460     Вызывает STBIR_NO_UNROLL(encode)
8461     Вызывает stbir__simdf_madd1_mem( e0, STBIR__CONSTF(STBIR_simd_point5), STBIR__CONSTF(STBIR_max_uint8_as_float), encode+stbir__encode_order0 )
8461     Записывает в output[0] значение stbir__simdf_convert_float_to_uint8( e0 )
8462     Ветка препроцессора — #if stbir__coder_min_num >= 2
8463       Вызывает stbir__simdf_madd1_mem( e0, STBIR__CONSTF(STBIR_simd_point5), STBIR__CONSTF(STBIR_max_uint8_as_float), encode+stbir__encode_order1 )
8463       Записывает в output[1] значение stbir__simdf_convert_float_to_uint8( e0 )
8465     Ветка препроцессора — #if stbir__coder_min_num >= 3
8466       Вызывает stbir__simdf_madd1_mem( e0, STBIR__CONSTF(STBIR_simd_point5), STBIR__CONSTF(STBIR_max_uint8_as_float), encode+stbir__encode_order2 )
8466       Записывает в output[2] значение stbir__simdf_convert_float_to_uint8( e0 )
8468     Обновляет output операцией += с stbir__coder_min_num
8469     Обновляет encode операцией += с stbir__coder_min_num
8473   Ветка препроцессора — #else
8476     Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
8477       Обновляет output операцией += с 4
8478       Цикл с условием — while( output <= end_output )
8480         Объявляет — float f;
8481         Записывает в f значение encode[stbir__encode_order0] * stbir__max_uint8_as_float + 0.5f
8481         Вызывает STBIR_CLAMP(f, 0, 255)
8481         Записывает в output[0-4] значение (unsigned char)f
8482         Записывает в f значение encode[stbir__encode_order1] * stbir__max_uint8_as_float + 0.5f
8482         Вызывает STBIR_CLAMP(f, 0, 255)
8482         Записывает в output[1-4] значение (unsigned char)f
8483         Записывает в f значение encode[stbir__encode_order2] * stbir__max_uint8_as_float + 0.5f
8483         Вызывает STBIR_CLAMP(f, 0, 255)
8483         Записывает в output[2-4] значение (unsigned char)f
8484         Записывает в f значение encode[stbir__encode_order3] * stbir__max_uint8_as_float + 0.5f
8484         Вызывает STBIR_CLAMP(f, 0, 255)
8484         Записывает в output[3-4] значение (unsigned char)f
8485         Обновляет output операцией += с 4
8486         Обновляет encode операцией += с 4
8488       Обновляет output операцией -= с 4
8492     Ветка препроцессора — #if stbir__coder_min_num < 4
8493       Объявляет — STBIR_NO_UNROLL_LOOP_START while( output < end_output )
8496       Объявляет — float f;
8497       Вызывает STBIR_NO_UNROLL(encode)
8498       Записывает в f значение encode[stbir__encode_order0] * stbir__max_uint8_as_float + 0.5f
8498       Вызывает STBIR_CLAMP(f, 0, 255)
8498       Записывает в output[0] значение (unsigned char)f
8499       Ветка препроцессора — #if stbir__coder_min_num >= 2
8500         Записывает в f значение encode[stbir__encode_order1] * stbir__max_uint8_as_float + 0.5f
8500         Вызывает STBIR_CLAMP(f, 0, 255)
8500         Записывает в output[1] значение (unsigned char)f
8502       Ветка препроцессора — #if stbir__coder_min_num >= 3
8503         Записывает в f значение encode[stbir__encode_order2] * stbir__max_uint8_as_float + 0.5f
8503         Вызывает STBIR_CLAMP(f, 0, 255)
8503         Записывает в output[2] значение (unsigned char)f
8505       Обновляет output операцией += с stbir__coder_min_num
8506       Обновляет encode операцией += с stbir__coder_min_num
```

<a id="sym-2106224"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8512 · function

```
float * STBIR__CODER_NAME(stbir__decode_uint8_linear)
```

AST с фрагментами · строки 8512–8605

```
8514 Объявляет — float STBIR_STREAMOUT_PTR( * ) decode = decodep;
8515 Объявляет — float * decode_end = (float*) decode + width_times_channels;
8516 Объявляет — unsigned char const * input = (unsigned char const*)inputp;
8518 Ветка препроцессора — #ifdef STBIR_SIMD
8519   Объявляет — unsigned char const * end_input_m16 = input + width_times_channels - 16;
8520   Если ( width_times_channels >= 16 )
8522     Обновляет decode_end операцией -= с 16
8523     Объявляет — STBIR_NO_UNROLL_LOOP_START_INF_FOR for(;
8524     Операция — ;
8524     Фрагмент с неоднозначным синтаксисом — )
8526     Ветка препроцессора — #ifdef STBIR_SIMD8
8527       Объявляет — stbir__simdi i;
8527       Объявляет — stbir__simdi8 o0,o1;
8528       Объявляет — stbir__simdf8 of0, of1;
8529       Вызывает STBIR_NO_UNROLL(decode)
8530       Вызывает stbir__simdi_load( i, input )
8531       Вызывает stbir__simdi8_expand_u8_to_u32( o0, o1, i )
8532       Вызывает stbir__simdi8_convert_i32_to_float( of0, o0 )
8533       Вызывает stbir__simdi8_convert_i32_to_float( of1, o1 )
8534       Вызывает stbir__decode_simdf8_flip( of0 )
8535       Вызывает stbir__decode_simdf8_flip( of1 )
8536       Вызывает stbir__simdf8_store( decode + 0, of0 )
8537       Вызывает stbir__simdf8_store( decode + 8, of1 )
8538       Ветка препроцессора — #else
8539         Объявляет — stbir__simdi i, o0, o1, o2, o3;
8540         Объявляет — stbir__simdf of0, of1, of2, of3;
8541         Вызывает STBIR_NO_UNROLL(decode)
8542         Вызывает stbir__simdi_load( i, input )
8543         Вызывает stbir__simdi_expand_u8_to_u32( o0,o1,o2,o3,i)
8544         Вызывает stbir__simdi_convert_i32_to_float( of0, o0 )
8545         Вызывает stbir__simdi_convert_i32_to_float( of1, o1 )
8546         Вызывает stbir__simdi_convert_i32_to_float( of2, o2 )
8547         Вызывает stbir__simdi_convert_i32_to_float( of3, o3 )
8548         Вызывает stbir__decode_simdf4_flip( of0 )
8549         Вызывает stbir__decode_simdf4_flip( of1 )
8550         Вызывает stbir__decode_simdf4_flip( of2 )
8551         Вызывает stbir__decode_simdf4_flip( of3 )
8552         Вызывает stbir__simdf_store( decode + 0, of0 )
8553         Вызывает stbir__simdf_store( decode + 4, of1 )
8554         Вызывает stbir__simdf_store( decode + 8, of2 )
8555         Вызывает stbir__simdf_store( decode + 12, of3 )
8557     Обновляет decode операцией += с 16
8558     Обновляет input операцией += с 16
8559     Если ( decode <= decode_end )
8560       Переходит к следующей итерации — continue;
8561     Если ( decode == ( decode_end + 16 ) )
8562       Выходит из ближайшего цикла или switch — break;
8563     Записывает в decode значение decode_end
8564     Записывает в input значение end_input_m16
8566     Возвращает decode_end + 16
8571 Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
8572   Обновляет decode операцией += с 4
8573   Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( decode <= decode_end )
8576   Вызывает STBIR_SIMD_NO_UNROLL(decode)
8577   Записывает в decode[0-4] значение ((float)(input[stbir__decode_order0]))
8578   Записывает в decode[1-4] значение ((float)(input[stbir__decode_order1]))
8579   Записывает в decode[2-4] значение ((float)(input[stbir__decode_order2]))
8580   Записывает в decode[3-4] значение ((float)(input[stbir__decode_order3]))
8581   Обновляет decode операцией += с 4
8582   Обновляет input операцией += с 4
8584   Обновляет decode операцией -= с 4
8588 Ветка препроцессора — #if stbir__coder_min_num < 4
8589   Объявляет — STBIR_NO_UNROLL_LOOP_START while( decode < decode_end )
8592   Вызывает STBIR_NO_UNROLL(decode)
8593   Записывает в decode[0] значение ((float)(input[stbir__decode_order0]))
8594   Ветка препроцессора — #if stbir__coder_min_num >= 2
8595     Записывает в decode[1] значение ((float)(input[stbir__decode_order1]))
8597   Ветка препроцессора — #if stbir__coder_min_num >= 3
8598     Записывает в decode[2] значение ((float)(input[stbir__decode_order2]))
8600   Обновляет decode операцией += с stbir__coder_min_num
8601   Обновляет input операцией += с stbir__coder_min_num
8604 Возвращает decode_end
```

<a id="sym-2106225"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8607 · function

```
void STBIR__CODER_NAME(stbir__encode_uint8_linear)
```

AST с фрагментами · строки 8607–8704

```
8609 Объявляет — unsigned char STBIR_SIMD_STREAMOUT_PTR( * ) output = (unsigned char *) outputp;
8610 Объявляет — unsigned char * end_output = ( (unsigned char *) output ) + width_times_channels;
8612 Ветка препроцессора — #ifdef STBIR_SIMD
8613   Если ( width_times_channels >= stbir__simdfX_float_count*2 )
8615     Объявляет — float const * end_encode_m8 = encode + width_times_channels - stbir__simdfX_float_count*2;
8616     Обновляет end_output операцией -= с stbir__simdfX_float_count*2
8617     Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START_INF_FOR for(;
8618     Операция — ;
8618     Фрагмент с неоднозначным синтаксисом — )
8620     Объявляет — stbir__simdfX e0, e1;
8621     Объявляет — stbir__simdi i;
8622     Вызывает STBIR_SIMD_NO_UNROLL(encode)
8623     Вызывает stbir__simdfX_add_mem( e0, STBIR_simd_point5X, encode )
8624     Вызывает stbir__simdfX_add_mem( e1, STBIR_simd_point5X, encode+stbir__simdfX_float_count )
8625     Вызывает stbir__encode_simdfX_unflip( e0 )
8626     Вызывает stbir__encode_simdfX_unflip( e1 )
8627     Ветка препроцессора — #ifdef STBIR_SIMD8
8628       Вызывает stbir__simdf8_pack_to_16bytes( i, e0, e1 )
8629       Вызывает stbir__simdi_store( output, i )
8630       Ветка препроцессора — #else
8631         Вызывает stbir__simdf_pack_to_8bytes( i, e0, e1 )
8632         Вызывает stbir__simdi_store2( output, i )
8634     Обновляет encode операцией += с stbir__simdfX_float_count*2
8635     Обновляет output операцией += с stbir__simdfX_float_count*2
8636     Если ( output <= end_output )
8637       Переходит к следующей итерации — continue;
8638     Если ( output == ( end_output + stbir__simdfX_float_count*2 ) )
8639       Выходит из ближайшего цикла или switch — break;
8640     Записывает в output значение end_output
8641     Записывает в encode значение end_encode_m8
8643     Завершает вызов без значения
8647   Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
8648     Обновляет output операцией += с 4
8649     Объявляет — STBIR_NO_UNROLL_LOOP_START while( output <= end_output )
8652     Объявляет — stbir__simdf e0;
8653     Объявляет — stbir__simdi i0;
8654     Вызывает STBIR_NO_UNROLL(encode)
8655     Вызывает stbir__simdf_load( e0, encode )
8656     Вызывает stbir__simdf_add( e0, STBIR__CONSTF(STBIR_simd_point5), e0 )
8657     Вызывает stbir__encode_simdf4_unflip( e0 )
8658     Вызывает stbir__simdf_pack_to_8bytes( i0, e0, e0 )
8659     Записывает в *(int*)(output-4) значение stbir__simdi_to_int( i0 )
8660     Обновляет output операцией += с 4
8661     Обновляет encode операцией += с 4
8663     Обновляет output операцией -= с 4
8666   Ветка препроцессора — #else
8669     Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
8670       Обновляет output операцией += с 4
8671       Цикл с условием — while( output <= end_output )
8673         Объявляет — float f;
8674         Записывает в f значение encode[stbir__encode_order0] + 0.5f
8674         Вызывает STBIR_CLAMP(f, 0, 255)
8674         Записывает в output[0-4] значение (unsigned char)f
8675         Записывает в f значение encode[stbir__encode_order1] + 0.5f
8675         Вызывает STBIR_CLAMP(f, 0, 255)
8675         Записывает в output[1-4] значение (unsigned char)f
8676         Записывает в f значение encode[stbir__encode_order2] + 0.5f
8676         Вызывает STBIR_CLAMP(f, 0, 255)
8676         Записывает в output[2-4] значение (unsigned char)f
8677         Записывает в f значение encode[stbir__encode_order3] + 0.5f
8677         Вызывает STBIR_CLAMP(f, 0, 255)
8677         Записывает в output[3-4] значение (unsigned char)f
8678         Обновляет output операцией += с 4
8679         Обновляет encode операцией += с 4
8681       Обновляет output операцией -= с 4
8687 Ветка препроцессора — #if stbir__coder_min_num < 4
8688   Объявляет — STBIR_NO_UNROLL_LOOP_START while( output < end_output )
8691   Объявляет — float f;
8692   Вызывает STBIR_NO_UNROLL(encode)
8693   Записывает в f значение encode[stbir__encode_order0] + 0.5f
8693   Вызывает STBIR_CLAMP(f, 0, 255)
8693   Записывает в output[0] значение (unsigned char)f
8694   Ветка препроцессора — #if stbir__coder_min_num >= 2
8695     Записывает в f значение encode[stbir__encode_order1] + 0.5f
8695     Вызывает STBIR_CLAMP(f, 0, 255)
8695     Записывает в output[1] значение (unsigned char)f
8697   Ветка препроцессора — #if stbir__coder_min_num >= 3
8698     Записывает в f значение encode[stbir__encode_order2] + 0.5f
8698     Вызывает STBIR_CLAMP(f, 0, 255)
8698     Записывает в output[2] значение (unsigned char)f
8700   Обновляет output операцией += с stbir__coder_min_num
8701   Обновляет encode операцией += с stbir__coder_min_num
```

<a id="sym-2106226"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8706 · function

```
float * STBIR__CODER_NAME(stbir__decode_uint8_srgb)
```

AST с фрагментами · строки 8706–8745

```
8708 Объявляет — float STBIR_STREAMOUT_PTR( * ) decode = decodep;
8709 Объявляет — float * decode_end = (float*) decode + width_times_channels;
8710 Объявляет — unsigned char const * input = (unsigned char const *)inputp;
8713 Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
8714   Обновляет decode операцией += с 4
8715   Цикл с условием — while( decode <= decode_end )
8717     Записывает в decode[0-4] значение stbir__srgb_uchar_to_linear_float[ input[ stbir__decode_order0 ] ]
8718     Записывает в decode[1-4] значение stbir__srgb_uchar_to_linear_float[ input[ stbir__decode_order1 ] ]
8719     Записывает в decode[2-4] значение stbir__srgb_uchar_to_linear_float[ input[ stbir__decode_order2 ] ]
8720     Записывает в decode[3-4] значение stbir__srgb_uchar_to_linear_float[ input[ stbir__decode_order3 ] ]
8721     Обновляет decode операцией += с 4
8722     Обновляет input операцией += с 4
8724   Обновляет decode операцией -= с 4
8728 Ветка препроцессора — #if stbir__coder_min_num < 4
8729   Объявляет — STBIR_NO_UNROLL_LOOP_START while( decode < decode_end )
8732   Вызывает STBIR_NO_UNROLL(decode)
8733   Записывает в decode[0] значение stbir__srgb_uchar_to_linear_float[ input[ stbir__decode_order0 ] ]
8734   Ветка препроцессора — #if stbir__coder_min_num >= 2
8735     Записывает в decode[1] значение stbir__srgb_uchar_to_linear_float[ input[ stbir__decode_order1 ] ]
8737   Ветка препроцессора — #if stbir__coder_min_num >= 3
8738     Записывает в decode[2] значение stbir__srgb_uchar_to_linear_float[ input[ stbir__decode_order2 ] ]
8740   Обновляет decode операцией += с stbir__coder_min_num
8741   Обновляет input операцией += с stbir__coder_min_num
8744 Возвращает decode_end
```

<a id="sym-2106227"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8810 · function

```
void STBIR__CODER_NAME(stbir__encode_uint8_srgb)
```

AST с фрагментами · строки 8810–8893

```
8812 Объявляет — unsigned char STBIR_SIMD_STREAMOUT_PTR( * ) output = (unsigned char*) outputp;
8813 Объявляет — unsigned char * end_output = ( (unsigned char*) output ) + width_times_channels;
8815 Ветка препроцессора — #ifdef STBIR_SIMD
8817   Если ( width_times_channels >= 16 )
8819     Объявляет — float const * end_encode_m16 = encode + width_times_channels - 16;
8820     Обновляет end_output операцией -= с 16
8821     Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START_INF_FOR for(;
8822     Операция — ;
8822     Фрагмент с неоднозначным синтаксисом — )
8824     Объявляет — stbir__simdf f0, f1, f2, f3;
8825     Объявляет — stbir__simdi i0, i1, i2, i3;
8826     Вызывает STBIR_SIMD_NO_UNROLL(encode)
8828     Вызывает stbir__simdf_load4_transposed( f0, f1, f2, f3, encode )
8830     Вызывает stbir__min_max_shift20( i0, f0 )
8831     Вызывает stbir__min_max_shift20( i1, f1 )
8832     Вызывает stbir__min_max_shift20( i2, f2 )
8833     Вызывает stbir__min_max_shift20( i3, f3 )
8835     Вызывает stbir__simdi_table_lookup4( i0, i1, i2, i3, ( fp32_to_srgb8_tab4 - (127-13)*8 ) )
8837     Вызывает stbir__linear_to_srgb_finish( i0, f0 )
8838     Вызывает stbir__linear_to_srgb_finish( i1, f1 )
8839     Вызывает stbir__linear_to_srgb_finish( i2, f2 )
8840     Вызывает stbir__linear_to_srgb_finish( i3, f3 )
8842     Вызывает stbir__interleave_pack_and_store_16_u8( output, STBIR_strs_join1(i, ,stbir__encode_order0), STBIR_strs_join1(i, ,stbir__encode_order1), STBIR_strs_join1(i, ,stbir__encode_order2), STBIR_strs_join1(i, ,stbir__encode_order3) )
8844     Обновляет encode операцией += с 16
8845     Обновляет output операцией += с 16
8846     Если ( output <= end_output )
8847       Переходит к следующей итерации — continue;
8848     Если ( output == ( end_output + 16 ) )
8849       Выходит из ближайшего цикла или switch — break;
8850     Записывает в output значение end_output
8851     Записывает в encode значение end_encode_m16
8853     Завершает вызов без значения
8858 Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
8859   Обновляет output операцией += с 4
8860   Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while ( output <= end_output )
8863   Вызывает STBIR_SIMD_NO_UNROLL(encode)
8865   Записывает в output[0-4] значение stbir__linear_to_srgb_uchar( encode[stbir__encode_order0] )
8866   Записывает в output[1-4] значение stbir__linear_to_srgb_uchar( encode[stbir__encode_order1] )
8867   Записывает в output[2-4] значение stbir__linear_to_srgb_uchar( encode[stbir__encode_order2] )
8868   Записывает в output[3-4] значение stbir__linear_to_srgb_uchar( encode[stbir__encode_order3] )
8870   Обновляет output операцией += с 4
8871   Обновляет encode операцией += с 4
8873   Обновляет output операцией -= с 4
8877 Ветка препроцессора — #if stbir__coder_min_num < 4
8878   Объявляет — STBIR_NO_UNROLL_LOOP_START while( output < end_output )
8881   Вызывает STBIR_NO_UNROLL(encode)
8882   Записывает в output[0] значение stbir__linear_to_srgb_uchar( encode[stbir__encode_order0] )
8883   Ветка препроцессора — #if stbir__coder_min_num >= 2
8884     Записывает в output[1] значение stbir__linear_to_srgb_uchar( encode[stbir__encode_order1] )
8886   Ветка препроцессора — #if stbir__coder_min_num >= 3
8887     Записывает в output[2] значение stbir__linear_to_srgb_uchar( encode[stbir__encode_order2] )
8889   Обновляет output операцией += с stbir__coder_min_num
8890   Обновляет encode операцией += с stbir__coder_min_num
```

<a id="sym-2106228"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8897 · function

```
float * STBIR__CODER_NAME(stbir__decode_uint8_srgb4_linearalpha)
```

AST с фрагментами · строки 8897–8912

```
8899 Объявляет — float STBIR_STREAMOUT_PTR( * ) decode = decodep;
8900 Объявляет — float * decode_end = (float*) decode + width_times_channels;
8901 Объявляет — unsigned char const * input = (unsigned char const *)inputp;
8903 Тело цикла — do
8904   Записывает в decode[0] значение stbir__srgb_uchar_to_linear_float[ input[stbir__decode_order0] ]
8905   Записывает в decode[1] значение stbir__srgb_uchar_to_linear_float[ input[stbir__decode_order1] ]
8906   Записывает в decode[2] значение stbir__srgb_uchar_to_linear_float[ input[stbir__decode_order2] ]
8907   Записывает в decode[3] значение ( (float) input[stbir__decode_order3] ) * stbir__max_uint8_as_float_inverted
8908   Обновляет input операцией += с 4
8909   Обновляет decode операцией += с 4
8903 Условие продолжения — ( decode < decode_end )
8911 Возвращает decode_end
```

<a id="sym-2106229"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8915 · function

```
void STBIR__CODER_NAME(stbir__encode_uint8_srgb4_linearalpha)
```

AST с фрагментами · строки 8915–8978

```
8917 Объявляет — unsigned char STBIR_SIMD_STREAMOUT_PTR( * ) output = (unsigned char*) outputp;
8918 Объявляет — unsigned char * end_output = ( (unsigned char*) output ) + width_times_channels;
8920 Ветка препроцессора — #ifdef STBIR_SIMD
8922   Если ( width_times_channels >= 16 )
8924     Объявляет — float const * end_encode_m16 = encode + width_times_channels - 16;
8925     Обновляет end_output операцией -= с 16
8926     Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START_INF_FOR for(;
8927     Операция — ;
8927     Фрагмент с неоднозначным синтаксисом — )
8929     Объявляет — stbir__simdf f0, f1, f2, f3;
8930     Объявляет — stbir__simdi i0, i1, i2, i3;
8932     Вызывает STBIR_SIMD_NO_UNROLL(encode)
8933     Вызывает stbir__simdf_load4_transposed( f0, f1, f2, f3, encode )
8935     Вызывает stbir__min_max_shift20( i0, f0 )
8936     Вызывает stbir__min_max_shift20( i1, f1 )
8937     Вызывает stbir__min_max_shift20( i2, f2 )
8938     Вызывает stbir__scale_and_convert( i3, f3 )
8940     Вызывает stbir__simdi_table_lookup3( i0, i1, i2, ( fp32_to_srgb8_tab4 - (127-13)*8 ) )
8942     Вызывает stbir__linear_to_srgb_finish( i0, f0 )
8943     Вызывает stbir__linear_to_srgb_finish( i1, f1 )
8944     Вызывает stbir__linear_to_srgb_finish( i2, f2 )
8946     Вызывает stbir__interleave_pack_and_store_16_u8( output, STBIR_strs_join1(i, ,stbir__encode_order0), STBIR_strs_join1(i, ,stbir__encode_order1), STBIR_strs_join1(i, ,stbir__encode_order2), STBIR_strs_join1(i, ,stbir__encode_order3) )
8948     Обновляет output операцией += с 16
8949     Обновляет encode операцией += с 16
8951     Если ( output <= end_output )
8952       Переходит к следующей итерации — continue;
8953     Если ( output == ( end_output + 16 ) )
8954       Выходит из ближайшего цикла или switch — break;
8955     Записывает в output значение end_output
8956     Записывает в encode значение end_encode_m16
8958     Завершает вызов без значения
8962 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
8977 Цикл с условием — while( output < end_output )
8977   Операция — ;
```

<a id="sym-2106230"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 8984 · function

```
float * STBIR__CODER_NAME(stbir__decode_uint8_srgb2_linearalpha)
```

AST с фрагментами · строки 8984–9007

```
8986 Объявляет — float STBIR_STREAMOUT_PTR( * ) decode = decodep;
8987 Объявляет — float * decode_end = (float*) decode + width_times_channels;
8988 Объявляет — unsigned char const * input = (unsigned char const *)inputp;
8990 Обновляет decode операцией += с 4
8991 Цикл с условием — while( decode <= decode_end )
8993   Записывает в decode[0-4] значение stbir__srgb_uchar_to_linear_float[ input[stbir__decode_order0] ]
8994   Записывает в decode[1-4] значение ( (float) input[stbir__decode_order1] ) * stbir__max_uint8_as_float_inverted
8995   Записывает в decode[2-4] значение stbir__srgb_uchar_to_linear_float[ input[stbir__decode_order0+2] ]
8996   Записывает в decode[3-4] значение ( (float) input[stbir__decode_order1+2] ) * stbir__max_uint8_as_float_inverted
8997   Обновляет input операцией += с 4
8998   Обновляет decode операцией += с 4
9000 Обновляет decode операцией -= с 4
9001 Если ( decode < decode_end )
9003   Записывает в decode[0] значение stbir__srgb_uchar_to_linear_float[ input[stbir__decode_order0] ]
9004   Записывает в decode[1] значение ( (float) input[stbir__decode_order1] ) * stbir__max_uint8_as_float_inverted
9006 Возвращает decode_end
```

<a id="sym-2106231"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 9009 · function

```
void STBIR__CODER_NAME(stbir__encode_uint8_srgb2_linearalpha)
```

AST с фрагментами · строки 9009–9068

```
9011 Объявляет — unsigned char STBIR_SIMD_STREAMOUT_PTR( * ) output = (unsigned char*) outputp;
9012 Объявляет — unsigned char * end_output = ( (unsigned char*) output ) + width_times_channels;
9014 Ветка препроцессора — #ifdef STBIR_SIMD
9016   Если ( width_times_channels >= 16 )
9018     Объявляет — float const * end_encode_m16 = encode + width_times_channels - 16;
9019     Обновляет end_output операцией -= с 16
9020     Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START_INF_FOR for(;
9021     Операция — ;
9021     Фрагмент с неоднозначным синтаксисом — )
9023     Объявляет — stbir__simdf f0, f1, f2, f3;
9024     Объявляет — stbir__simdi i0, i1, i2, i3;
9026     Вызывает STBIR_SIMD_NO_UNROLL(encode)
9027     Вызывает stbir__simdf_load4_transposed( f0, f1, f2, f3, encode )
9029     Вызывает stbir__min_max_shift20( i0, f0 )
9030     Вызывает stbir__scale_and_convert( i1, f1 )
9031     Вызывает stbir__min_max_shift20( i2, f2 )
9032     Вызывает stbir__scale_and_convert( i3, f3 )
9034     Вызывает stbir__simdi_table_lookup2( i0, i2, ( fp32_to_srgb8_tab4 - (127-13)*8 ) )
9036     Вызывает stbir__linear_to_srgb_finish( i0, f0 )
9037     Вызывает stbir__linear_to_srgb_finish( i2, f2 )
9039     Вызывает stbir__interleave_pack_and_store_16_u8( output, STBIR_strs_join1(i, ,stbir__encode_order0), STBIR_strs_join1(i, ,stbir__encode_order1), STBIR_strs_join1(i, ,stbir__encode_order2), STBIR_strs_join1(i, ,stbir__encode_order3) )
9041     Обновляет output операцией += с 16
9042     Обновляет encode операцией += с 16
9043     Если ( output <= end_output )
9044       Переходит к следующей итерации — continue;
9045     Если ( output == ( end_output + 16 ) )
9046       Выходит из ближайшего цикла или switch — break;
9047     Записывает в output значение end_output
9048     Записывает в encode значение end_encode_m16
9050     Завершает вызов без значения
9054 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
9067 Цикл с условием — while( output < end_output )
9067   Операция — ;
```

<a id="sym-2106232"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 9072 · function

```
float * STBIR__CODER_NAME(stbir__decode_uint16_linear_scaled)
```

AST с фрагментами · строки 9072–9159

```
9074 Объявляет — float STBIR_STREAMOUT_PTR( * ) decode = decodep;
9075 Объявляет — float * decode_end = (float*) decode + width_times_channels;
9076 Объявляет — unsigned short const * input = (unsigned short const *)inputp;
9078 Ветка препроцессора — #ifdef STBIR_SIMD
9079   Объявляет — unsigned short const * end_input_m8 = input + width_times_channels - 8;
9080   Если ( width_times_channels >= 8 )
9082     Обновляет decode_end операцией -= с 8
9083     Объявляет — STBIR_NO_UNROLL_LOOP_START_INF_FOR for(;
9084     Операция — ;
9084     Фрагмент с неоднозначным синтаксисом — )
9086     Ветка препроцессора — #ifdef STBIR_SIMD8
9087       Объявляет — stbir__simdi i;
9087       Объявляет — stbir__simdi8 o;
9088       Объявляет — stbir__simdf8 of;
9089       Вызывает STBIR_NO_UNROLL(decode)
9090       Вызывает stbir__simdi_load( i, input )
9091       Вызывает stbir__simdi8_expand_u16_to_u32( o, i )
9092       Вызывает stbir__simdi8_convert_i32_to_float( of, o )
9093       Вызывает stbir__simdf8_mult( of, of, STBIR_max_uint16_as_float_inverted8)
9094       Вызывает stbir__decode_simdf8_flip( of )
9095       Вызывает stbir__simdf8_store( decode + 0, of )
9096       Ветка препроцессора — #else
9097         Объявляет — stbir__simdi i, o0, o1;
9098         Объявляет — stbir__simdf of0, of1;
9099         Вызывает STBIR_NO_UNROLL(decode)
9100         Вызывает stbir__simdi_load( i, input )
9101         Вызывает stbir__simdi_expand_u16_to_u32( o0,o1,i )
9102         Вызывает stbir__simdi_convert_i32_to_float( of0, o0 )
9103         Вызывает stbir__simdi_convert_i32_to_float( of1, o1 )
9104         Вызывает stbir__simdf_mult( of0, of0, STBIR__CONSTF(STBIR_max_uint16_as_float_inverted) )
9105         Вызывает stbir__simdf_mult( of1, of1, STBIR__CONSTF(STBIR_max_uint16_as_float_inverted))
9106         Вызывает stbir__decode_simdf4_flip( of0 )
9107         Вызывает stbir__decode_simdf4_flip( of1 )
9108         Вызывает stbir__simdf_store( decode + 0, of0 )
9109         Вызывает stbir__simdf_store( decode + 4, of1 )
9111     Обновляет decode операцией += с 8
9112     Обновляет input операцией += с 8
9113     Если ( decode <= decode_end )
9114       Переходит к следующей итерации — continue;
9115     Если ( decode == ( decode_end + 8 ) )
9116       Выходит из ближайшего цикла или switch — break;
9117     Записывает в decode значение decode_end
9118     Записывает в input значение end_input_m8
9120     Возвращает decode_end + 8
9125 Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
9126   Обновляет decode операцией += с 4
9127   Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( decode <= decode_end )
9130   Вызывает STBIR_SIMD_NO_UNROLL(decode)
9131   Записывает в decode[0-4] значение ((float)(input[stbir__decode_order0])) * stbir__max_uint16_as_float_inverted
9132   Записывает в decode[1-4] значение ((float)(input[stbir__decode_order1])) * stbir__max_uint16_as_float_inverted
9133   Записывает в decode[2-4] значение ((float)(input[stbir__decode_order2])) * stbir__max_uint16_as_float_inverted
9134   Записывает в decode[3-4] значение ((float)(input[stbir__decode_order3])) * stbir__max_uint16_as_float_inverted
9135   Обновляет decode операцией += с 4
9136   Обновляет input операцией += с 4
9138   Обновляет decode операцией -= с 4
9142 Ветка препроцессора — #if stbir__coder_min_num < 4
9143   Объявляет — STBIR_NO_UNROLL_LOOP_START while( decode < decode_end )
9146   Вызывает STBIR_NO_UNROLL(decode)
9147   Записывает в decode[0] значение ((float)(input[stbir__decode_order0])) * stbir__max_uint16_as_float_inverted
9148   Ветка препроцессора — #if stbir__coder_min_num >= 2
9149     Записывает в decode[1] значение ((float)(input[stbir__decode_order1])) * stbir__max_uint16_as_float_inverted
9151   Ветка препроцессора — #if stbir__coder_min_num >= 3
9152     Записывает в decode[2] значение ((float)(input[stbir__decode_order2])) * stbir__max_uint16_as_float_inverted
9154   Обновляет decode операцией += с stbir__coder_min_num
9155   Обновляет input операцией += с stbir__coder_min_num
9158 Возвращает decode_end
```

<a id="sym-2106233"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 9162 · function

```
void STBIR__CODER_NAME(stbir__encode_uint16_linear_scaled)
```

AST с фрагментами · строки 9162–9276

```
9164 Объявляет — unsigned short STBIR_SIMD_STREAMOUT_PTR( * ) output = (unsigned short*) outputp;
9165 Объявляет — unsigned short * end_output = ( (unsigned short*) output ) + width_times_channels;
9167 Ветка препроцессора — #ifdef STBIR_SIMD
9169   Если ( width_times_channels >= stbir__simdfX_float_count*2 )
9171     Объявляет — float const * end_encode_m8 = encode + width_times_channels - stbir__simdfX_float_count*2;
9172     Обновляет end_output операцией -= с stbir__simdfX_float_count*2
9173     Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START_INF_FOR for(;
9174     Операция — ;
9174     Фрагмент с неоднозначным синтаксисом — )
9176     Объявляет — stbir__simdfX e0, e1;
9177     Объявляет — stbir__simdiX i;
9178     Вызывает STBIR_SIMD_NO_UNROLL(encode)
9179     Вызывает stbir__simdfX_madd_mem( e0, STBIR_simd_point5X, STBIR_max_uint16_as_floatX, encode )
9180     Вызывает stbir__simdfX_madd_mem( e1, STBIR_simd_point5X, STBIR_max_uint16_as_floatX, encode+stbir__simdfX_float_count )
9181     Вызывает stbir__encode_simdfX_unflip( e0 )
9182     Вызывает stbir__encode_simdfX_unflip( e1 )
9183     Вызывает stbir__simdfX_pack_to_words( i, e0, e1 )
9184     Вызывает stbir__simdiX_store( output, i )
9185     Обновляет encode операцией += с stbir__simdfX_float_count*2
9186     Обновляет output операцией += с stbir__simdfX_float_count*2
9187     Если ( output <= end_output )
9188       Переходит к следующей итерации — continue;
9189     Если ( output == ( end_output + stbir__simdfX_float_count*2 ) )
9190       Выходит из ближайшего цикла или switch — break;
9191     Записывает в output значение end_output
9192     Записывает в encode значение end_encode_m8
9194     Завершает вызов без значения
9199   Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
9200     Обновляет output операцией += с 4
9201     Объявляет — STBIR_NO_UNROLL_LOOP_START while( output <= end_output )
9204     Объявляет — stbir__simdf e;
9205     Объявляет — stbir__simdi i;
9206     Вызывает STBIR_NO_UNROLL(encode)
9207     Вызывает stbir__simdf_load( e, encode )
9208     Вызывает stbir__simdf_madd( e, STBIR__CONSTF(STBIR_simd_point5), STBIR__CONSTF(STBIR_max_uint16_as_float), e )
9209     Вызывает stbir__encode_simdf4_unflip( e )
9210     Вызывает stbir__simdf_pack_to_8words( i, e, e )
9211     Вызывает stbir__simdi_store2( output-4, i )
9212     Обновляет output операцией += с 4
9213     Обновляет encode операцией += с 4
9215     Обновляет output операцией -= с 4
9219   Ветка препроцессора — #if stbir__coder_min_num < 4
9220     Объявляет — STBIR_NO_UNROLL_LOOP_START while( output < end_output )
9223     Объявляет — stbir__simdf e;
9224     Вызывает STBIR_NO_UNROLL(encode)
9225     Вызывает stbir__simdf_madd1_mem( e, STBIR__CONSTF(STBIR_simd_point5), STBIR__CONSTF(STBIR_max_uint16_as_float), encode+stbir__encode_order0 )
9225     Записывает в output[0] значение stbir__simdf_convert_float_to_short( e )
9226     Ветка препроцессора — #if stbir__coder_min_num >= 2
9227       Вызывает stbir__simdf_madd1_mem( e, STBIR__CONSTF(STBIR_simd_point5), STBIR__CONSTF(STBIR_max_uint16_as_float), encode+stbir__encode_order1 )
9227       Записывает в output[1] значение stbir__simdf_convert_float_to_short( e )
9229     Ветка препроцессора — #if stbir__coder_min_num >= 3
9230       Вызывает stbir__simdf_madd1_mem( e, STBIR__CONSTF(STBIR_simd_point5), STBIR__CONSTF(STBIR_max_uint16_as_float), encode+stbir__encode_order2 )
9230       Записывает в output[2] значение stbir__simdf_convert_float_to_short( e )
9232     Обновляет output операцией += с stbir__coder_min_num
9233     Обновляет encode операцией += с stbir__coder_min_num
9237   Ветка препроцессора — #else
9240     Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
9241       Обновляет output операцией += с 4
9242       Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( output <= end_output )
9245       Объявляет — float f;
9246       Вызывает STBIR_SIMD_NO_UNROLL(encode)
9247       Записывает в f значение encode[stbir__encode_order0] * stbir__max_uint16_as_float + 0.5f
9247       Вызывает STBIR_CLAMP(f, 0, 65535)
9247       Записывает в output[0-4] значение (unsigned short)f
9248       Записывает в f значение encode[stbir__encode_order1] * stbir__max_uint16_as_float + 0.5f
9248       Вызывает STBIR_CLAMP(f, 0, 65535)
9248       Записывает в output[1-4] значение (unsigned short)f
9249       Записывает в f значение encode[stbir__encode_order2] * stbir__max_uint16_as_float + 0.5f
9249       Вызывает STBIR_CLAMP(f, 0, 65535)
9249       Записывает в output[2-4] значение (unsigned short)f
9250       Записывает в f значение encode[stbir__encode_order3] * stbir__max_uint16_as_float + 0.5f
9250       Вызывает STBIR_CLAMP(f, 0, 65535)
9250       Записывает в output[3-4] значение (unsigned short)f
9251       Обновляет output операцией += с 4
9252       Обновляет encode операцией += с 4
9254       Обновляет output операцией -= с 4
9258     Ветка препроцессора — #if stbir__coder_min_num < 4
9259       Объявляет — STBIR_NO_UNROLL_LOOP_START while( output < end_output )
9262       Объявляет — float f;
9263       Вызывает STBIR_NO_UNROLL(encode)
9264       Записывает в f значение encode[stbir__encode_order0] * stbir__max_uint16_as_float + 0.5f
9264       Вызывает STBIR_CLAMP(f, 0, 65535)
9264       Записывает в output[0] значение (unsigned short)f
9265       Ветка препроцессора — #if stbir__coder_min_num >= 2
9266         Записывает в f значение encode[stbir__encode_order1] * stbir__max_uint16_as_float + 0.5f
9266         Вызывает STBIR_CLAMP(f, 0, 65535)
9266         Записывает в output[1] значение (unsigned short)f
9268       Ветка препроцессора — #if stbir__coder_min_num >= 3
9269         Записывает в f значение encode[stbir__encode_order2] * stbir__max_uint16_as_float + 0.5f
9269         Вызывает STBIR_CLAMP(f, 0, 65535)
9269         Записывает в output[2] значение (unsigned short)f
9271       Обновляет output операцией += с stbir__coder_min_num
9272       Обновляет encode операцией += с stbir__coder_min_num
```

<a id="sym-2106234"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 9278 · function

```
float * STBIR__CODER_NAME(stbir__decode_uint16_linear)
```

AST с фрагментами · строки 9278–9362

```
9280 Объявляет — float STBIR_STREAMOUT_PTR( * ) decode = decodep;
9281 Объявляет — float * decode_end = (float*) decode + width_times_channels;
9282 Объявляет — unsigned short const * input = (unsigned short const *)inputp;
9284 Ветка препроцессора — #ifdef STBIR_SIMD
9285   Объявляет — unsigned short const * end_input_m8 = input + width_times_channels - 8;
9286   Если ( width_times_channels >= 8 )
9288     Обновляет decode_end операцией -= с 8
9289     Объявляет — STBIR_NO_UNROLL_LOOP_START_INF_FOR for(;
9290     Операция — ;
9290     Фрагмент с неоднозначным синтаксисом — )
9292     Ветка препроцессора — #ifdef STBIR_SIMD8
9293       Объявляет — stbir__simdi i;
9293       Объявляет — stbir__simdi8 o;
9294       Объявляет — stbir__simdf8 of;
9295       Вызывает STBIR_NO_UNROLL(decode)
9296       Вызывает stbir__simdi_load( i, input )
9297       Вызывает stbir__simdi8_expand_u16_to_u32( o, i )
9298       Вызывает stbir__simdi8_convert_i32_to_float( of, o )
9299       Вызывает stbir__decode_simdf8_flip( of )
9300       Вызывает stbir__simdf8_store( decode + 0, of )
9301       Ветка препроцессора — #else
9302         Объявляет — stbir__simdi i, o0, o1;
9303         Объявляет — stbir__simdf of0, of1;
9304         Вызывает STBIR_NO_UNROLL(decode)
9305         Вызывает stbir__simdi_load( i, input )
9306         Вызывает stbir__simdi_expand_u16_to_u32( o0, o1, i )
9307         Вызывает stbir__simdi_convert_i32_to_float( of0, o0 )
9308         Вызывает stbir__simdi_convert_i32_to_float( of1, o1 )
9309         Вызывает stbir__decode_simdf4_flip( of0 )
9310         Вызывает stbir__decode_simdf4_flip( of1 )
9311         Вызывает stbir__simdf_store( decode + 0, of0 )
9312         Вызывает stbir__simdf_store( decode + 4, of1 )
9314     Обновляет decode операцией += с 8
9315     Обновляет input операцией += с 8
9316     Если ( decode <= decode_end )
9317       Переходит к следующей итерации — continue;
9318     Если ( decode == ( decode_end + 8 ) )
9319       Выходит из ближайшего цикла или switch — break;
9320     Записывает в decode значение decode_end
9321     Записывает в input значение end_input_m8
9323     Возвращает decode_end + 8
9328 Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
9329   Обновляет decode операцией += с 4
9330   Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( decode <= decode_end )
9333   Вызывает STBIR_SIMD_NO_UNROLL(decode)
9334   Записывает в decode[0-4] значение ((float)(input[stbir__decode_order0]))
9335   Записывает в decode[1-4] значение ((float)(input[stbir__decode_order1]))
9336   Записывает в decode[2-4] значение ((float)(input[stbir__decode_order2]))
9337   Записывает в decode[3-4] значение ((float)(input[stbir__decode_order3]))
9338   Обновляет decode операцией += с 4
9339   Обновляет input операцией += с 4
9341   Обновляет decode операцией -= с 4
9345 Ветка препроцессора — #if stbir__coder_min_num < 4
9346   Объявляет — STBIR_NO_UNROLL_LOOP_START while( decode < decode_end )
9349   Вызывает STBIR_NO_UNROLL(decode)
9350   Записывает в decode[0] значение ((float)(input[stbir__decode_order0]))
9351   Ветка препроцессора — #if stbir__coder_min_num >= 2
9352     Записывает в decode[1] значение ((float)(input[stbir__decode_order1]))
9354   Ветка препроцессора — #if stbir__coder_min_num >= 3
9355     Записывает в decode[2] значение ((float)(input[stbir__decode_order2]))
9357   Обновляет decode операцией += с stbir__coder_min_num
9358   Обновляет input операцией += с stbir__coder_min_num
9361 Возвращает decode_end
```

<a id="sym-2106235"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 9364 · function

```
void STBIR__CODER_NAME(stbir__encode_uint16_linear)
```

AST с фрагментами · строки 9364–9460

```
9366 Объявляет — unsigned short STBIR_SIMD_STREAMOUT_PTR( * ) output = (unsigned short*) outputp;
9367 Объявляет — unsigned short * end_output = ( (unsigned short*) output ) + width_times_channels;
9369 Ветка препроцессора — #ifdef STBIR_SIMD
9371   Если ( width_times_channels >= stbir__simdfX_float_count*2 )
9373     Объявляет — float const * end_encode_m8 = encode + width_times_channels - stbir__simdfX_float_count*2;
9374     Обновляет end_output операцией -= с stbir__simdfX_float_count*2
9375     Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START_INF_FOR for(;
9376     Операция — ;
9376     Фрагмент с неоднозначным синтаксисом — )
9378     Объявляет — stbir__simdfX e0, e1;
9379     Объявляет — stbir__simdiX i;
9380     Вызывает STBIR_SIMD_NO_UNROLL(encode)
9381     Вызывает stbir__simdfX_add_mem( e0, STBIR_simd_point5X, encode )
9382     Вызывает stbir__simdfX_add_mem( e1, STBIR_simd_point5X, encode+stbir__simdfX_float_count )
9383     Вызывает stbir__encode_simdfX_unflip( e0 )
9384     Вызывает stbir__encode_simdfX_unflip( e1 )
9385     Вызывает stbir__simdfX_pack_to_words( i, e0, e1 )
9386     Вызывает stbir__simdiX_store( output, i )
9387     Обновляет encode операцией += с stbir__simdfX_float_count*2
9388     Обновляет output операцией += с stbir__simdfX_float_count*2
9389     Если ( output <= end_output )
9390       Переходит к следующей итерации — continue;
9391     Если ( output == ( end_output + stbir__simdfX_float_count*2 ) )
9392       Выходит из ближайшего цикла или switch — break;
9393     Записывает в output значение end_output
9394     Записывает в encode значение end_encode_m8
9396     Завершает вызов без значения
9401   Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
9402     Обновляет output операцией += с 4
9403     Объявляет — STBIR_NO_UNROLL_LOOP_START while( output <= end_output )
9406     Объявляет — stbir__simdf e;
9407     Объявляет — stbir__simdi i;
9408     Вызывает STBIR_NO_UNROLL(encode)
9409     Вызывает stbir__simdf_load( e, encode )
9410     Вызывает stbir__simdf_add( e, STBIR__CONSTF(STBIR_simd_point5), e )
9411     Вызывает stbir__encode_simdf4_unflip( e )
9412     Вызывает stbir__simdf_pack_to_8words( i, e, e )
9413     Вызывает stbir__simdi_store2( output-4, i )
9414     Обновляет output операцией += с 4
9415     Обновляет encode операцией += с 4
9417     Обновляет output операцией -= с 4
9420   Ветка препроцессора — #else
9423     Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
9424       Обновляет output операцией += с 4
9425       Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( output <= end_output )
9428       Объявляет — float f;
9429       Вызывает STBIR_SIMD_NO_UNROLL(encode)
9430       Записывает в f значение encode[stbir__encode_order0] + 0.5f
9430       Вызывает STBIR_CLAMP(f, 0, 65535)
9430       Записывает в output[0-4] значение (unsigned short)f
9431       Записывает в f значение encode[stbir__encode_order1] + 0.5f
9431       Вызывает STBIR_CLAMP(f, 0, 65535)
9431       Записывает в output[1-4] значение (unsigned short)f
9432       Записывает в f значение encode[stbir__encode_order2] + 0.5f
9432       Вызывает STBIR_CLAMP(f, 0, 65535)
9432       Записывает в output[2-4] значение (unsigned short)f
9433       Записывает в f значение encode[stbir__encode_order3] + 0.5f
9433       Вызывает STBIR_CLAMP(f, 0, 65535)
9433       Записывает в output[3-4] значение (unsigned short)f
9434       Обновляет output операцией += с 4
9435       Обновляет encode операцией += с 4
9437       Обновляет output операцией -= с 4
9443 Ветка препроцессора — #if stbir__coder_min_num < 4
9444   Объявляет — STBIR_NO_UNROLL_LOOP_START while( output < end_output )
9447   Объявляет — float f;
9448   Вызывает STBIR_NO_UNROLL(encode)
9449   Записывает в f значение encode[stbir__encode_order0] + 0.5f
9449   Вызывает STBIR_CLAMP(f, 0, 65535)
9449   Записывает в output[0] значение (unsigned short)f
9450   Ветка препроцессора — #if stbir__coder_min_num >= 2
9451     Записывает в f значение encode[stbir__encode_order1] + 0.5f
9451     Вызывает STBIR_CLAMP(f, 0, 65535)
9451     Записывает в output[1] значение (unsigned short)f
9453   Ветка препроцессора — #if stbir__coder_min_num >= 3
9454     Записывает в f значение encode[stbir__encode_order2] + 0.5f
9454     Вызывает STBIR_CLAMP(f, 0, 65535)
9454     Записывает в output[2] значение (unsigned short)f
9456   Обновляет output операцией += с stbir__coder_min_num
9457   Обновляет encode операцией += с stbir__coder_min_num
```

<a id="sym-2106236"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 9462 · function

```
float * STBIR__CODER_NAME(stbir__decode_half_float_linear)
```

AST с фрагментами · строки 9462–9547

```
9464 Объявляет — float STBIR_STREAMOUT_PTR( * ) decode = decodep;
9465 Объявляет — float * decode_end = (float*) decode + width_times_channels;
9466 Объявляет — stbir__FP16 const * input = (stbir__FP16 const *)inputp;
9468 Ветка препроцессора — #ifdef STBIR_SIMD
9469   Если ( width_times_channels >= 8 )
9471     Объявляет — stbir__FP16 const * end_input_m8 = input + width_times_channels - 8;
9472     Обновляет decode_end операцией -= с 8
9473     Объявляет — STBIR_NO_UNROLL_LOOP_START_INF_FOR for(;
9474     Операция — ;
9474     Фрагмент с неоднозначным синтаксисом — )
9476     Вызывает STBIR_NO_UNROLL(decode)
9478     Вызывает stbir__half_to_float_SIMD( decode, input )
9479     Ветка препроцессора — #ifdef stbir__decode_swizzle
9480       Ветка препроцессора — #ifdef STBIR_SIMD8
9482         Объявляет — stbir__simdf8 of;
9483         Вызывает stbir__simdf8_load( of, decode )
9484         Вызывает stbir__decode_simdf8_flip( of )
9485         Вызывает stbir__simdf8_store( decode, of )
9487         Ветка препроцессора — #else
9489           Объявляет — stbir__simdf of0,of1;
9490           Вызывает stbir__simdf_load( of0, decode )
9491           Вызывает stbir__simdf_load( of1, decode+4 )
9492           Вызывает stbir__decode_simdf4_flip( of0 )
9493           Вызывает stbir__decode_simdf4_flip( of1 )
9494           Вызывает stbir__simdf_store( decode, of0 )
9495           Вызывает stbir__simdf_store( decode+4, of1 )
9499     Обновляет decode операцией += с 8
9500     Обновляет input операцией += с 8
9501     Если ( decode <= decode_end )
9502       Переходит к следующей итерации — continue;
9503     Если ( decode == ( decode_end + 8 ) )
9504       Выходит из ближайшего цикла или switch — break;
9505     Записывает в decode значение decode_end
9506     Записывает в input значение end_input_m8
9508     Возвращает decode_end + 8
9513 Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
9514   Обновляет decode операцией += с 4
9515   Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( decode <= decode_end )
9518   Вызывает STBIR_SIMD_NO_UNROLL(decode)
9519   Записывает в decode[0-4] значение stbir__half_to_float(input[stbir__decode_order0])
9520   Записывает в decode[1-4] значение stbir__half_to_float(input[stbir__decode_order1])
9521   Записывает в decode[2-4] значение stbir__half_to_float(input[stbir__decode_order2])
9522   Записывает в decode[3-4] значение stbir__half_to_float(input[stbir__decode_order3])
9523   Обновляет decode операцией += с 4
9524   Обновляет input операцией += с 4
9526   Обновляет decode операцией -= с 4
9530 Ветка препроцессора — #if stbir__coder_min_num < 4
9531   Объявляет — STBIR_NO_UNROLL_LOOP_START while( decode < decode_end )
9534   Вызывает STBIR_NO_UNROLL(decode)
9535   Записывает в decode[0] значение stbir__half_to_float(input[stbir__decode_order0])
9536   Ветка препроцессора — #if stbir__coder_min_num >= 2
9537     Записывает в decode[1] значение stbir__half_to_float(input[stbir__decode_order1])
9539   Ветка препроцессора — #if stbir__coder_min_num >= 3
9540     Записывает в decode[2] значение stbir__half_to_float(input[stbir__decode_order2])
9542   Обновляет decode операцией += с stbir__coder_min_num
9543   Обновляет input операцией += с stbir__coder_min_num
9546 Возвращает decode_end
```

<a id="sym-2106237"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 9549 · function

```
void STBIR__CODER_NAME(stbir__encode_half_float_linear)
```

AST с фрагментами · строки 9549–9631

```
9551 Объявляет — stbir__FP16 STBIR_SIMD_STREAMOUT_PTR( * ) output = (stbir__FP16*) outputp;
9552 Объявляет — stbir__FP16 * end_output = ( (stbir__FP16*) output ) + width_times_channels;
9554 Ветка препроцессора — #ifdef STBIR_SIMD
9555   Если ( width_times_channels >= 8 )
9557     Объявляет — float const * end_encode_m8 = encode + width_times_channels - 8;
9558     Обновляет end_output операцией -= с 8
9559     Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START_INF_FOR for(;
9560     Операция — ;
9560     Фрагмент с неоднозначным синтаксисом — )
9562     Вызывает STBIR_SIMD_NO_UNROLL(encode)
9563     Ветка препроцессора — #ifdef stbir__decode_swizzle
9564       Ветка препроцессора — #ifdef STBIR_SIMD8
9566         Объявляет — stbir__simdf8 of;
9567         Вызывает stbir__simdf8_load( of, encode )
9568         Вызывает stbir__encode_simdf8_unflip( of )
9569         Вызывает stbir__float_to_half_SIMD( output, (float*)&of )
9571         Ветка препроцессора — #else
9573           Объявляет — stbir__simdf of[2];
9574           Вызывает stbir__simdf_load( of[0], encode )
9575           Вызывает stbir__simdf_load( of[1], encode+4 )
9576           Вызывает stbir__encode_simdf4_unflip( of[0] )
9577           Вызывает stbir__encode_simdf4_unflip( of[1] )
9578           Вызывает stbir__float_to_half_SIMD( output, (float*)of )
9581       Ветка препроцессора — #else
9582         Вызывает stbir__float_to_half_SIMD( output, encode )
9584     Обновляет encode операцией += с 8
9585     Обновляет output операцией += с 8
9586     Если ( output <= end_output )
9587       Переходит к следующей итерации — continue;
9588     Если ( output == ( end_output + 8 ) )
9589       Выходит из ближайшего цикла или switch — break;
9590     Записывает в output значение end_output
9591     Записывает в encode значение end_encode_m8
9593     Завершает вызов без значения
9598 Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
9599   Обновляет output операцией += с 4
9600   Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( output <= end_output )
9603   Вызывает STBIR_SIMD_NO_UNROLL(output)
9604   Записывает в output[0-4] значение stbir__float_to_half(encode[stbir__encode_order0])
9605   Записывает в output[1-4] значение stbir__float_to_half(encode[stbir__encode_order1])
9606   Записывает в output[2-4] значение stbir__float_to_half(encode[stbir__encode_order2])
9607   Записывает в output[3-4] значение stbir__float_to_half(encode[stbir__encode_order3])
9608   Обновляет output операцией += с 4
9609   Обновляет encode операцией += с 4
9611   Обновляет output операцией -= с 4
9615 Ветка препроцессора — #if stbir__coder_min_num < 4
9616   Объявляет — STBIR_NO_UNROLL_LOOP_START while( output < end_output )
9619   Вызывает STBIR_NO_UNROLL(output)
9620   Записывает в output[0] значение stbir__float_to_half(encode[stbir__encode_order0])
9621   Ветка препроцессора — #if stbir__coder_min_num >= 2
9622     Записывает в output[1] значение stbir__float_to_half(encode[stbir__encode_order1])
9624   Ветка препроцессора — #if stbir__coder_min_num >= 3
9625     Записывает в output[2] значение stbir__float_to_half(encode[stbir__encode_order2])
9627   Обновляет output операцией += с stbir__coder_min_num
9628   Обновляет encode операцией += с stbir__coder_min_num
```

<a id="sym-2106238"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 9633 · function

```
float * STBIR__CODER_NAME(stbir__decode_float_linear)
```

AST с фрагментами · строки 9633–9735

```
9635 Ветка препроцессора — #ifdef stbir__decode_swizzle
9636   Объявляет — float STBIR_STREAMOUT_PTR( * ) decode = decodep;
9637   Объявляет — float * decode_end = (float*) decode + width_times_channels;
9638   Объявляет — float const * input = (float const *)inputp;
9640   Ветка препроцессора — #ifdef STBIR_SIMD
9641     Если ( width_times_channels >= 16 )
9643       Объявляет — float const * end_input_m16 = input + width_times_channels - 16;
9644       Обновляет decode_end операцией -= с 16
9645       Объявляет — STBIR_NO_UNROLL_LOOP_START_INF_FOR for(;
9646       Операция — ;
9646       Фрагмент с неоднозначным синтаксисом — )
9648       Вызывает STBIR_NO_UNROLL(decode)
9649       Ветка препроцессора — #ifdef stbir__decode_swizzle
9650         Ветка препроцессора — #ifdef STBIR_SIMD8
9652           Объявляет — stbir__simdf8 of0,of1;
9653           Вызывает stbir__simdf8_load( of0, input )
9654           Вызывает stbir__simdf8_load( of1, input+8 )
9655           Вызывает stbir__decode_simdf8_flip( of0 )
9656           Вызывает stbir__decode_simdf8_flip( of1 )
9657           Вызывает stbir__simdf8_store( decode, of0 )
9658           Вызывает stbir__simdf8_store( decode+8, of1 )
9660           Ветка препроцессора — #else
9662             Объявляет — stbir__simdf of0,of1,of2,of3;
9663             Вызывает stbir__simdf_load( of0, input )
9664             Вызывает stbir__simdf_load( of1, input+4 )
9665             Вызывает stbir__simdf_load( of2, input+8 )
9666             Вызывает stbir__simdf_load( of3, input+12 )
9667             Вызывает stbir__decode_simdf4_flip( of0 )
9668             Вызывает stbir__decode_simdf4_flip( of1 )
9669             Вызывает stbir__decode_simdf4_flip( of2 )
9670             Вызывает stbir__decode_simdf4_flip( of3 )
9671             Вызывает stbir__simdf_store( decode, of0 )
9672             Вызывает stbir__simdf_store( decode+4, of1 )
9673             Вызывает stbir__simdf_store( decode+8, of2 )
9674             Вызывает stbir__simdf_store( decode+12, of3 )
9678       Обновляет decode операцией += с 16
9679       Обновляет input операцией += с 16
9680       Если ( decode <= decode_end )
9681         Переходит к следующей итерации — continue;
9682       Если ( decode == ( decode_end + 16 ) )
9683         Выходит из ближайшего цикла или switch — break;
9684       Записывает в decode значение decode_end
9685       Записывает в input значение end_input_m16
9687       Возвращает decode_end + 16
9692   Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
9693     Обновляет decode операцией += с 4
9694     Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( decode <= decode_end )
9697     Вызывает STBIR_SIMD_NO_UNROLL(decode)
9698     Записывает в decode[0-4] значение input[stbir__decode_order0]
9699     Записывает в decode[1-4] значение input[stbir__decode_order1]
9700     Записывает в decode[2-4] значение input[stbir__decode_order2]
9701     Записывает в decode[3-4] значение input[stbir__decode_order3]
9702     Обновляет decode операцией += с 4
9703     Обновляет input операцией += с 4
9705     Обновляет decode операцией -= с 4
9709   Ветка препроцессора — #if stbir__coder_min_num < 4
9710     Объявляет — STBIR_NO_UNROLL_LOOP_START while( decode < decode_end )
9713     Вызывает STBIR_NO_UNROLL(decode)
9714     Записывает в decode[0] значение input[stbir__decode_order0]
9715     Ветка препроцессора — #if stbir__coder_min_num >= 2
9716       Записывает в decode[1] значение input[stbir__decode_order1]
9718     Ветка препроцессора — #if stbir__coder_min_num >= 3
9719       Записывает в decode[2] значение input[stbir__decode_order2]
9721     Обновляет decode операцией += с stbir__coder_min_num
9722     Обновляет input операцией += с stbir__coder_min_num
9725   Возвращает decode_end
9727   Ветка препроцессора — #else
9729     Если ( (void*)decodep != inputp )
9730       Вызывает STBIR_MEMCPY( decodep, inputp, width_times_channels * sizeof( float ) )
9732     Возвращает decodep + width_times_channels
```

<a id="sym-2106239"></a>

## STBIR__CODER_NAME

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 9737 · function

```
void STBIR__CODER_NAME(stbir__encode_float_linear)
```

AST с фрагментами · строки 9737–9870

```
9739 Ветка препроцессора — #if !defined( STBIR_FLOAT_HIGH_CLAMP ) && !defined(STBIR_FLOAT_LOW_CLAMP) && !defined(stbir__decode_swizzle)
9741   Если ( (void*)outputp != (void*) encode )
9742     Вызывает STBIR_MEMCPY( outputp, encode, width_times_channels * sizeof( float ) )
9744   Ветка препроцессора — #else
9746     Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = (float*) outputp;
9747     Объявляет — float * end_output = ( (float*) output ) + width_times_channels;
9749     Ветка препроцессора — #ifdef STBIR_FLOAT_HIGH_CLAMP
9750       Операция — #define stbir_scalar_hi_clamp( v ) if ( v > STBIR_FLOAT_HIGH_CLAMP ) v = STBIR_FLOAT_HIGH_CLAMP;
9751       Ветка препроцессора — #else
9752         Операция — #define stbir_scalar_hi_clamp( v )
9754     Ветка препроцессора — #ifdef STBIR_FLOAT_LOW_CLAMP
9755       Операция — #define stbir_scalar_lo_clamp( v ) if ( v < STBIR_FLOAT_LOW_CLAMP ) v = STBIR_FLOAT_LOW_CLAMP;
9756       Ветка препроцессора — #else
9757         Операция — #define stbir_scalar_lo_clamp( v )
9760     Ветка препроцессора — #ifdef STBIR_SIMD
9762       Ветка препроцессора — #ifdef STBIR_FLOAT_HIGH_CLAMP
9763         Объявляет — const stbir__simdfX high_clamp = stbir__simdf_frepX(STBIR_FLOAT_HIGH_CLAMP);
9765       Ветка препроцессора — #ifdef STBIR_FLOAT_LOW_CLAMP
9766         Объявляет — const stbir__simdfX low_clamp = stbir__simdf_frepX(STBIR_FLOAT_LOW_CLAMP);
9769       Если ( width_times_channels >= ( stbir__simdfX_float_count * 2 ) )
9771         Объявляет — float const * end_encode_m8 = encode + width_times_channels - ( stbir__simdfX_float_count * 2 );
9772         Обновляет end_output операцией -= с ( stbir__simdfX_float_count * 2 )
9773         Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START_INF_FOR for(;
9774         Операция — ;
9774         Фрагмент с неоднозначным синтаксисом — )
9776         Объявляет — stbir__simdfX e0, e1;
9777         Вызывает STBIR_SIMD_NO_UNROLL(encode)
9778         Вызывает stbir__simdfX_load( e0, encode )
9779         Вызывает stbir__simdfX_load( e1, encode+stbir__simdfX_float_count )
9780         Ветка препроцессора — #ifdef STBIR_FLOAT_HIGH_CLAMP
9781           Вызывает stbir__simdfX_min( e0, e0, high_clamp )
9782           Вызывает stbir__simdfX_min( e1, e1, high_clamp )
9784         Ветка препроцессора — #ifdef STBIR_FLOAT_LOW_CLAMP
9785           Вызывает stbir__simdfX_max( e0, e0, low_clamp )
9786           Вызывает stbir__simdfX_max( e1, e1, low_clamp )
9788         Вызывает stbir__encode_simdfX_unflip( e0 )
9789         Вызывает stbir__encode_simdfX_unflip( e1 )
9790         Вызывает stbir__simdfX_store( output, e0 )
9791         Вызывает stbir__simdfX_store( output+stbir__simdfX_float_count, e1 )
9792         Обновляет encode операцией += с stbir__simdfX_float_count * 2
9793         Обновляет output операцией += с stbir__simdfX_float_count * 2
9794         Если ( output <= end_output )
9795           Переходит к следующей итерации — continue;
9796         Если ( output == ( end_output + ( stbir__simdfX_float_count * 2 ) ) )
9797           Выходит из ближайшего цикла или switch — break;
9798         Записывает в output значение end_output
9799         Записывает в encode значение end_encode_m8
9801         Завершает вызов без значения
9805       Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
9806         Обновляет output операцией += с 4
9807         Объявляет — STBIR_NO_UNROLL_LOOP_START while( output <= end_output )
9810         Объявляет — stbir__simdf e0;
9811         Вызывает STBIR_NO_UNROLL(encode)
9812         Вызывает stbir__simdf_load( e0, encode )
9813         Ветка препроцессора — #ifdef STBIR_FLOAT_HIGH_CLAMP
9814           Вызывает stbir__simdf_min( e0, e0, high_clamp )
9816         Ветка препроцессора — #ifdef STBIR_FLOAT_LOW_CLAMP
9817           Вызывает stbir__simdf_max( e0, e0, low_clamp )
9819         Вызывает stbir__encode_simdf4_unflip( e0 )
9820         Вызывает stbir__simdf_store( output-4, e0 )
9821         Обновляет output операцией += с 4
9822         Обновляет encode операцией += с 4
9824         Обновляет output операцией -= с 4
9827       Ветка препроцессора — #else
9830         Ветка препроцессора — #if stbir__coder_min_num != 3 // doesn't divide cleanly by four
9831           Обновляет output операцией += с 4
9832           Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while( output <= end_output )
9835           Объявляет — float e;
9836           Вызывает STBIR_SIMD_NO_UNROLL(encode)
9837           Записывает в e значение encode[ stbir__encode_order0 ]
9837           Вызывает stbir_scalar_hi_clamp( e )
9837           Вызывает stbir_scalar_lo_clamp( e )
9837           Записывает в output[0-4] значение e
9838           Записывает в e значение encode[ stbir__encode_order1 ]
9838           Вызывает stbir_scalar_hi_clamp( e )
9838           Вызывает stbir_scalar_lo_clamp( e )
9838           Записывает в output[1-4] значение e
9839           Записывает в e значение encode[ stbir__encode_order2 ]
9839           Вызывает stbir_scalar_hi_clamp( e )
9839           Вызывает stbir_scalar_lo_clamp( e )
9839           Записывает в output[2-4] значение e
9840           Записывает в e значение encode[ stbir__encode_order3 ]
9840           Вызывает stbir_scalar_hi_clamp( e )
9840           Вызывает stbir_scalar_lo_clamp( e )
9840           Записывает в output[3-4] значение e
9841           Обновляет output операцией += с 4
9842           Обновляет encode операцией += с 4
9844           Обновляет output операцией -= с 4
9851     Ветка препроцессора — #if stbir__coder_min_num < 4
9852       Объявляет — STBIR_NO_UNROLL_LOOP_START while( output < end_output )
9855       Объявляет — float e;
9856       Вызывает STBIR_NO_UNROLL(encode)
9857       Записывает в e значение encode[ stbir__encode_order0 ]
9857       Вызывает stbir_scalar_hi_clamp( e )
9857       Вызывает stbir_scalar_lo_clamp( e )
9857       Записывает в output[0] значение e
9858       Ветка препроцессора — #if stbir__coder_min_num >= 2
9859         Записывает в e значение encode[ stbir__encode_order1 ]
9859         Вызывает stbir_scalar_hi_clamp( e )
9859         Вызывает stbir_scalar_lo_clamp( e )
9859         Записывает в output[1] значение e
9861       Ветка препроцессора — #if stbir__coder_min_num >= 3
9862         Записывает в e значение encode[ stbir__encode_order2 ]
9862         Вызывает stbir_scalar_hi_clamp( e )
9862         Вызывает stbir_scalar_lo_clamp( e )
9862         Записывает в output[2] значение e
9864       Обновляет output операцией += с stbir__coder_min_num
9865       Обновляет encode операцией += с stbir__coder_min_num
```

<a id="sym-2106240"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 9942 · function

```
void STBIR_chans(stbir__vertical_scatter_with_,_coeffs)
```

AST с фрагментами · строки 9942–10112

```
9944 Фрагмент с неоднозначным синтаксисом — stbIF0( float STBIR_SIMD_STREAMOUT_PTR( * ) output0 = outputs[0]
9944 Операция — ;
9944 Объявляет — float c0s = vertical_coefficients[0];
9944 Фрагмент с неоднозначным синтаксисом — ) stbIF1( float STBIR_SIMD_STREAMOUT_PTR( * ) output1 = outputs[1]
9945 Операция — ;
9945 Объявляет — float c1s = vertical_coefficients[1];
9945 Фрагмент с неоднозначным синтаксисом — ) stbIF2( float STBIR_SIMD_STREAMOUT_PTR( * ) output2 = outputs[2]
9946 Операция — ;
9946 Объявляет — float c2s = vertical_coefficients[2];
9946 Фрагмент с неоднозначным синтаксисом — ) stbIF3( float STBIR_SIMD_STREAMOUT_PTR( * ) output3 = outputs[3]
9947 Операция — ;
9947 Объявляет — float c3s = vertical_coefficients[3];
9947 Фрагмент с неоднозначным синтаксисом — ) stbIF4( float STBIR_SIMD_STREAMOUT_PTR( * ) output4 = outputs[4]
9948 Операция — ;
9948 Объявляет — float c4s = vertical_coefficients[4];
9948 Фрагмент с неоднозначным синтаксисом — ) stbIF5( float STBIR_SIMD_STREAMOUT_PTR( * ) output5 = outputs[5]
9949 Операция — ;
9949 Объявляет — float c5s = vertical_coefficients[5];
9949 Фрагмент с неоднозначным синтаксисом — ) stbIF6( float STBIR_SIMD_STREAMOUT_PTR( * ) output6 = outputs[6]
9950 Операция — ;
9950 Объявляет — float c6s = vertical_coefficients[6];
9950 Фрагмент с неоднозначным синтаксисом — ) stbIF7( float STBIR_SIMD_STREAMOUT_PTR( * ) output7 = outputs[7]
9951 Операция — ;
9951 Объявляет — float c7s = vertical_coefficients[7];
9951 Фрагмент с неоднозначным синтаксисом — )
9953 Ветка препроцессора — #ifdef STBIR_SIMD
9955   Фрагмент с неоднозначным синтаксисом — stbIF0(stbir__simdfX c0 = stbir__simdf_frepX( c0s ); ) stbIF1(stbir__simdfX c1 = stbir__simdf_frepX( c1s ); ) stbIF2(stbir__simdfX c2 = stbir__simdf_frepX( c2s ); ) stbIF3(stbir__simdfX c3 = stbir__simdf_frepX( c3s ); ) stbIF4(stbir__simdfX c4 = stbir__simdf_frepX( c4s ); ) stbIF5(stbir__simdfX c5 = stbir__simdf_frepX( c5s ); ) stbIF6(stbir__simdfX c6 = stbir__simdf_frepX( c6s ); ) stbIF7(stbir__simdfX c7 = stbir__simdf_frepX( c7s ); ) STBIR_SIMD_NO_UNROLL_LOOP_START while ( ( (char*)input_end - (char*) input ) >= (16*stbir__simdfX_float_count) )
9966   Объявляет — stbir__simdfX o0, o1, o2, o3, r0, r1, r2, r3;
9967   Вызывает STBIR_SIMD_NO_UNROLL(output0)
9969   Вызывает stbir__simdfX_load( r0, input )
9969   Вызывает stbir__simdfX_load( r1, input+stbir__simdfX_float_count )
9969   Вызывает stbir__simdfX_load( r2, input+(2*stbir__simdfX_float_count) )
9969   Вызывает stbir__simdfX_load( r3, input+(3*stbir__simdfX_float_count) )
9971   Ветка препроцессора — #ifdef STB_IMAGE_RESIZE_VERTICAL_CONTINUE
9972     Объявляет — stbIF0( stbir__simdfX_load( o0, output0 );
9972     Вызывает stbir__simdfX_load( o1, output0+stbir__simdfX_float_count )
9972     Вызывает stbir__simdfX_load( o2, output0+(2*stbir__simdfX_float_count) )
9972     Вызывает stbir__simdfX_load( o3, output0+(3*stbir__simdfX_float_count) )
9973     Вызывает stbir__simdfX_madd( o0, o0, r0, c0 )
9973     Вызывает stbir__simdfX_madd( o1, o1, r1, c0 )
9973     Вызывает stbir__simdfX_madd( o2, o2, r2, c0 )
9973     Вызывает stbir__simdfX_madd( o3, o3, r3, c0 )
9974     Вызывает stbir__simdfX_store( output0, o0 )
9974     Вызывает stbir__simdfX_store( output0+stbir__simdfX_float_count, o1 )
9974     Вызывает stbir__simdfX_store( output0+(2*stbir__simdfX_float_count), o2 )
9974     Вызывает stbir__simdfX_store( output0+(3*stbir__simdfX_float_count), o3 )
9974     Фрагмент с неоднозначным синтаксисом — ) stbIF1( stbir__simdfX_load( o0, output1 )
9975     Операция — ;
9975     Вызывает stbir__simdfX_load( o1, output1+stbir__simdfX_float_count )
9975     Вызывает stbir__simdfX_load( o2, output1+(2*stbir__simdfX_float_count) )
9975     Вызывает stbir__simdfX_load( o3, output1+(3*stbir__simdfX_float_count) )
9976     Вызывает stbir__simdfX_madd( o0, o0, r0, c1 )
9976     Вызывает stbir__simdfX_madd( o1, o1, r1, c1 )
9976     Вызывает stbir__simdfX_madd( o2, o2, r2, c1 )
9976     Вызывает stbir__simdfX_madd( o3, o3, r3, c1 )
9977     Вызывает stbir__simdfX_store( output1, o0 )
9977     Вызывает stbir__simdfX_store( output1+stbir__simdfX_float_count, o1 )
9977     Вызывает stbir__simdfX_store( output1+(2*stbir__simdfX_float_count), o2 )
9977     Вызывает stbir__simdfX_store( output1+(3*stbir__simdfX_float_count), o3 )
9977     Фрагмент с неоднозначным синтаксисом — ) stbIF2( stbir__simdfX_load( o0, output2 )
9978     Операция — ;
9978     Вызывает stbir__simdfX_load( o1, output2+stbir__simdfX_float_count )
9978     Вызывает stbir__simdfX_load( o2, output2+(2*stbir__simdfX_float_count) )
9978     Вызывает stbir__simdfX_load( o3, output2+(3*stbir__simdfX_float_count) )
9979     Вызывает stbir__simdfX_madd( o0, o0, r0, c2 )
9979     Вызывает stbir__simdfX_madd( o1, o1, r1, c2 )
9979     Вызывает stbir__simdfX_madd( o2, o2, r2, c2 )
9979     Вызывает stbir__simdfX_madd( o3, o3, r3, c2 )
9980     Вызывает stbir__simdfX_store( output2, o0 )
9980     Вызывает stbir__simdfX_store( output2+stbir__simdfX_float_count, o1 )
9980     Вызывает stbir__simdfX_store( output2+(2*stbir__simdfX_float_count), o2 )
9980     Вызывает stbir__simdfX_store( output2+(3*stbir__simdfX_float_count), o3 )
9980     Фрагмент с неоднозначным синтаксисом — ) stbIF3( stbir__simdfX_load( o0, output3 )
9981     Операция — ;
9981     Вызывает stbir__simdfX_load( o1, output3+stbir__simdfX_float_count )
9981     Вызывает stbir__simdfX_load( o2, output3+(2*stbir__simdfX_float_count) )
9981     Вызывает stbir__simdfX_load( o3, output3+(3*stbir__simdfX_float_count) )
9982     Вызывает stbir__simdfX_madd( o0, o0, r0, c3 )
9982     Вызывает stbir__simdfX_madd( o1, o1, r1, c3 )
9982     Вызывает stbir__simdfX_madd( o2, o2, r2, c3 )
9982     Вызывает stbir__simdfX_madd( o3, o3, r3, c3 )
9983     Вызывает stbir__simdfX_store( output3, o0 )
9983     Вызывает stbir__simdfX_store( output3+stbir__simdfX_float_count, o1 )
9983     Вызывает stbir__simdfX_store( output3+(2*stbir__simdfX_float_count), o2 )
9983     Вызывает stbir__simdfX_store( output3+(3*stbir__simdfX_float_count), o3 )
9983     Фрагмент с неоднозначным синтаксисом — ) stbIF4( stbir__simdfX_load( o0, output4 )
9984     Операция — ;
9984     Вызывает stbir__simdfX_load( o1, output4+stbir__simdfX_float_count )
9984     Вызывает stbir__simdfX_load( o2, output4+(2*stbir__simdfX_float_count) )
9984     Вызывает stbir__simdfX_load( o3, output4+(3*stbir__simdfX_float_count) )
9985     Вызывает stbir__simdfX_madd( o0, o0, r0, c4 )
9985     Вызывает stbir__simdfX_madd( o1, o1, r1, c4 )
9985     Вызывает stbir__simdfX_madd( o2, o2, r2, c4 )
9985     Вызывает stbir__simdfX_madd( o3, o3, r3, c4 )
9986     Вызывает stbir__simdfX_store( output4, o0 )
9986     Вызывает stbir__simdfX_store( output4+stbir__simdfX_float_count, o1 )
9986     Вызывает stbir__simdfX_store( output4+(2*stbir__simdfX_float_count), o2 )
9986     Вызывает stbir__simdfX_store( output4+(3*stbir__simdfX_float_count), o3 )
9986     Фрагмент с неоднозначным синтаксисом — ) stbIF5( stbir__simdfX_load( o0, output5 )
9987     Операция — ;
9987     Вызывает stbir__simdfX_load( o1, output5+stbir__simdfX_float_count )
9987     Вызывает stbir__simdfX_load( o2, output5+(2*stbir__simdfX_float_count))
9987     Вызывает stbir__simdfX_load( o3, output5+(3*stbir__simdfX_float_count) )
9988     Вызывает stbir__simdfX_madd( o0, o0, r0, c5 )
9988     Вызывает stbir__simdfX_madd( o1, o1, r1, c5 )
9988     Вызывает stbir__simdfX_madd( o2, o2, r2, c5 )
9988     Вызывает stbir__simdfX_madd( o3, o3, r3, c5 )
9989     Вызывает stbir__simdfX_store( output5, o0 )
9989     Вызывает stbir__simdfX_store( output5+stbir__simdfX_float_count, o1 )
9989     Вызывает stbir__simdfX_store( output5+(2*stbir__simdfX_float_count), o2 )
9989     Вызывает stbir__simdfX_store( output5+(3*stbir__simdfX_float_count), o3 )
9989     Фрагмент с неоднозначным синтаксисом — ) stbIF6( stbir__simdfX_load( o0, output6 )
9990     Операция — ;
9990     Вызывает stbir__simdfX_load( o1, output6+stbir__simdfX_float_count )
9990     Вызывает stbir__simdfX_load( o2, output6+(2*stbir__simdfX_float_count) )
9990     Вызывает stbir__simdfX_load( o3, output6+(3*stbir__simdfX_float_count) )
9991     Вызывает stbir__simdfX_madd( o0, o0, r0, c6 )
9991     Вызывает stbir__simdfX_madd( o1, o1, r1, c6 )
9991     Вызывает stbir__simdfX_madd( o2, o2, r2, c6 )
9991     Вызывает stbir__simdfX_madd( o3, o3, r3, c6 )
9992     Вызывает stbir__simdfX_store( output6, o0 )
9992     Вызывает stbir__simdfX_store( output6+stbir__simdfX_float_count, o1 )
9992     Вызывает stbir__simdfX_store( output6+(2*stbir__simdfX_float_count), o2 )
9992     Вызывает stbir__simdfX_store( output6+(3*stbir__simdfX_float_count), o3 )
9992     Фрагмент с неоднозначным синтаксисом — ) stbIF7( stbir__simdfX_load( o0, output7 )
9993     Операция — ;
9993     Вызывает stbir__simdfX_load( o1, output7+stbir__simdfX_float_count )
9993     Вызывает stbir__simdfX_load( o2, output7+(2*stbir__simdfX_float_count) )
9993     Вызывает stbir__simdfX_load( o3, output7+(3*stbir__simdfX_float_count) )
9994     Вызывает stbir__simdfX_madd( o0, o0, r0, c7 )
9994     Вызывает stbir__simdfX_madd( o1, o1, r1, c7 )
9994     Вызывает stbir__simdfX_madd( o2, o2, r2, c7 )
9994     Вызывает stbir__simdfX_madd( o3, o3, r3, c7 )
9995     Вызывает stbir__simdfX_store( output7, o0 )
9995     Вызывает stbir__simdfX_store( output7+stbir__simdfX_float_count, o1 )
9995     Вызывает stbir__simdfX_store( output7+(2*stbir__simdfX_float_count), o2 )
9995     Вызывает stbir__simdfX_store( output7+(3*stbir__simdfX_float_count), o3 )
9995     Фрагмент с неоднозначным синтаксисом — )
9996     Ветка препроцессора — #else
9997       Объявляет — stbIF0( stbir__simdfX_mult( o0, r0, c0 );
9997       Вызывает stbir__simdfX_mult( o1, r1, c0 )
9997       Вызывает stbir__simdfX_mult( o2, r2, c0 )
9997       Вызывает stbir__simdfX_mult( o3, r3, c0 )
9998       Вызывает stbir__simdfX_store( output0, o0 )
9998       Вызывает stbir__simdfX_store( output0+stbir__simdfX_float_count, o1 )
9998       Вызывает stbir__simdfX_store( output0+(2*stbir__simdfX_float_count), o2 )
9998       Вызывает stbir__simdfX_store( output0+(3*stbir__simdfX_float_count), o3 )
9998       Фрагмент с неоднозначным синтаксисом — ) stbIF1( stbir__simdfX_mult( o0, r0, c1 )
9999       Операция — ;
9999       Вызывает stbir__simdfX_mult( o1, r1, c1 )
9999       Вызывает stbir__simdfX_mult( o2, r2, c1 )
9999       Вызывает stbir__simdfX_mult( o3, r3, c1 )
10000       Вызывает stbir__simdfX_store( output1, o0 )
10000       Вызывает stbir__simdfX_store( output1+stbir__simdfX_float_count, o1 )
10000       Вызывает stbir__simdfX_store( output1+(2*stbir__simdfX_float_count), o2 )
10000       Вызывает stbir__simdfX_store( output1+(3*stbir__simdfX_float_count), o3 )
10000       Фрагмент с неоднозначным синтаксисом — ) stbIF2( stbir__simdfX_mult( o0, r0, c2 )
10001       Операция — ;
10001       Вызывает stbir__simdfX_mult( o1, r1, c2 )
10001       Вызывает stbir__simdfX_mult( o2, r2, c2 )
10001       Вызывает stbir__simdfX_mult( o3, r3, c2 )
10002       Вызывает stbir__simdfX_store( output2, o0 )
10002       Вызывает stbir__simdfX_store( output2+stbir__simdfX_float_count, o1 )
10002       Вызывает stbir__simdfX_store( output2+(2*stbir__simdfX_float_count), o2 )
10002       Вызывает stbir__simdfX_store( output2+(3*stbir__simdfX_float_count), o3 )
10002       Фрагмент с неоднозначным синтаксисом — ) stbIF3( stbir__simdfX_mult( o0, r0, c3 )
10003       Операция — ;
10003       Вызывает stbir__simdfX_mult( o1, r1, c3 )
10003       Вызывает stbir__simdfX_mult( o2, r2, c3 )
10003       Вызывает stbir__simdfX_mult( o3, r3, c3 )
10004       Вызывает stbir__simdfX_store( output3, o0 )
10004       Вызывает stbir__simdfX_store( output3+stbir__simdfX_float_count, o1 )
10004       Вызывает stbir__simdfX_store( output3+(2*stbir__simdfX_float_count), o2 )
10004       Вызывает stbir__simdfX_store( output3+(3*stbir__simdfX_float_count), o3 )
10004       Фрагмент с неоднозначным синтаксисом — ) stbIF4( stbir__simdfX_mult( o0, r0, c4 )
10005       Операция — ;
10005       Вызывает stbir__simdfX_mult( o1, r1, c4 )
10005       Вызывает stbir__simdfX_mult( o2, r2, c4 )
10005       Вызывает stbir__simdfX_mult( o3, r3, c4 )
10006       Вызывает stbir__simdfX_store( output4, o0 )
10006       Вызывает stbir__simdfX_store( output4+stbir__simdfX_float_count, o1 )
10006       Вызывает stbir__simdfX_store( output4+(2*stbir__simdfX_float_count), o2 )
10006       Вызывает stbir__simdfX_store( output4+(3*stbir__simdfX_float_count), o3 )
10006       Фрагмент с неоднозначным синтаксисом — ) stbIF5( stbir__simdfX_mult( o0, r0, c5 )
10007       Операция — ;
10007       Вызывает stbir__simdfX_mult( o1, r1, c5 )
10007       Вызывает stbir__simdfX_mult( o2, r2, c5 )
10007       Вызывает stbir__simdfX_mult( o3, r3, c5 )
10008       Вызывает stbir__simdfX_store( output5, o0 )
10008       Вызывает stbir__simdfX_store( output5+stbir__simdfX_float_count, o1 )
10008       Вызывает stbir__simdfX_store( output5+(2*stbir__simdfX_float_count), o2 )
10008       Вызывает stbir__simdfX_store( output5+(3*stbir__simdfX_float_count), o3 )
10008       Фрагмент с неоднозначным синтаксисом — ) stbIF6( stbir__simdfX_mult( o0, r0, c6 )
10009       Операция — ;
10009       Вызывает stbir__simdfX_mult( o1, r1, c6 )
10009       Вызывает stbir__simdfX_mult( o2, r2, c6 )
10009       Вызывает stbir__simdfX_mult( o3, r3, c6 )
10010       Вызывает stbir__simdfX_store( output6, o0 )
10010       Вызывает stbir__simdfX_store( output6+stbir__simdfX_float_count, o1 )
10010       Вызывает stbir__simdfX_store( output6+(2*stbir__simdfX_float_count), o2 )
10010       Вызывает stbir__simdfX_store( output6+(3*stbir__simdfX_float_count), o3 )
10010       Фрагмент с неоднозначным синтаксисом — ) stbIF7( stbir__simdfX_mult( o0, r0, c7 )
10011       Операция — ;
10011       Вызывает stbir__simdfX_mult( o1, r1, c7 )
10011       Вызывает stbir__simdfX_mult( o2, r2, c7 )
10011       Вызывает stbir__simdfX_mult( o3, r3, c7 )
10012       Вызывает stbir__simdfX_store( output7, o0 )
10012       Вызывает stbir__simdfX_store( output7+stbir__simdfX_float_count, o1 )
10012       Вызывает stbir__simdfX_store( output7+(2*stbir__simdfX_float_count), o2 )
10012       Вызывает stbir__simdfX_store( output7+(3*stbir__simdfX_float_count), o3 )
10012     Фрагмент с неоднозначным синтаксисом — )
10015   Обновляет input операцией += с (4*stbir__simdfX_float_count)
10016   Вызывает stbIF0( output0 += (4*stbir__simdfX_float_count); )
10016   Вызывает stbIF1( output1 += (4*stbir__simdfX_float_count); )
10016   Вызывает stbIF2( output2 += (4*stbir__simdfX_float_count); )
10016   Вызывает stbIF3( output3 += (4*stbir__simdfX_float_count); )
10016   Вызывает stbIF4( output4 += (4*stbir__simdfX_float_count); )
10016   Вызывает stbIF5( output5 += (4*stbir__simdfX_float_count); )
10016   Вызывает stbIF6( output6 += (4*stbir__simdfX_float_count); )
10016   Вызывает stbIF7( output7 += (4*stbir__simdfX_float_count); )
10018   Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while ( ( (char*)input_end - (char*) input ) >= 16 )
10021   Объявляет — stbir__simdf o0, r0;
10022   Вызывает STBIR_SIMD_NO_UNROLL(output0)
10024   Вызывает stbir__simdf_load( r0, input )
10026   Ветка препроцессора — #ifdef STB_IMAGE_RESIZE_VERTICAL_CONTINUE
10027     Объявляет — stbIF0( stbir__simdf_load( o0, output0 );
10027     Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c0 ) )
10027     Вызывает stbir__simdf_store( output0, o0 )
10027     Фрагмент с неоднозначным синтаксисом — ) stbIF1( stbir__simdf_load( o0, output1 )
10028     Операция — ;
10028     Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c1 ) )
10028     Вызывает stbir__simdf_store( output1, o0 )
10028     Фрагмент с неоднозначным синтаксисом — ) stbIF2( stbir__simdf_load( o0, output2 )
10029     Операция — ;
10029     Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c2 ) )
10029     Вызывает stbir__simdf_store( output2, o0 )
10029     Фрагмент с неоднозначным синтаксисом — ) stbIF3( stbir__simdf_load( o0, output3 )
10030     Операция — ;
10030     Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c3 ) )
10030     Вызывает stbir__simdf_store( output3, o0 )
10030     Фрагмент с неоднозначным синтаксисом — ) stbIF4( stbir__simdf_load( o0, output4 )
10031     Операция — ;
10031     Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c4 ) )
10031     Вызывает stbir__simdf_store( output4, o0 )
10031     Фрагмент с неоднозначным синтаксисом — ) stbIF5( stbir__simdf_load( o0, output5 )
10032     Операция — ;
10032     Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c5 ) )
10032     Вызывает stbir__simdf_store( output5, o0 )
10032     Фрагмент с неоднозначным синтаксисом — ) stbIF6( stbir__simdf_load( o0, output6 )
10033     Операция — ;
10033     Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c6 ) )
10033     Вызывает stbir__simdf_store( output6, o0 )
10033     Фрагмент с неоднозначным синтаксисом — ) stbIF7( stbir__simdf_load( o0, output7 )
10034     Операция — ;
10034     Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c7 ) )
10034     Вызывает stbir__simdf_store( output7, o0 )
10034     Фрагмент с неоднозначным синтаксисом — )
10035     Ветка препроцессора — #else
10036       Объявляет — stbIF0( stbir__simdf_mult( o0, r0, stbir__if_simdf8_cast_to_simdf4( c0 ) );
10036       Вызывает stbir__simdf_store( output0, o0 )
10036       Фрагмент с неоднозначным синтаксисом — ) stbIF1( stbir__simdf_mult( o0, r0, stbir__if_simdf8_cast_to_simdf4( c1 ) )
10037       Операция — ;
10037       Вызывает stbir__simdf_store( output1, o0 )
10037       Фрагмент с неоднозначным синтаксисом — ) stbIF2( stbir__simdf_mult( o0, r0, stbir__if_simdf8_cast_to_simdf4( c2 ) )
10038       Операция — ;
10038       Вызывает stbir__simdf_store( output2, o0 )
10038       Фрагмент с неоднозначным синтаксисом — ) stbIF3( stbir__simdf_mult( o0, r0, stbir__if_simdf8_cast_to_simdf4( c3 ) )
10039       Операция — ;
10039       Вызывает stbir__simdf_store( output3, o0 )
10039       Фрагмент с неоднозначным синтаксисом — ) stbIF4( stbir__simdf_mult( o0, r0, stbir__if_simdf8_cast_to_simdf4( c4 ) )
10040       Операция — ;
10040       Вызывает stbir__simdf_store( output4, o0 )
10040       Фрагмент с неоднозначным синтаксисом — ) stbIF5( stbir__simdf_mult( o0, r0, stbir__if_simdf8_cast_to_simdf4( c5 ) )
10041       Операция — ;
10041       Вызывает stbir__simdf_store( output5, o0 )
10041       Фрагмент с неоднозначным синтаксисом — ) stbIF6( stbir__simdf_mult( o0, r0, stbir__if_simdf8_cast_to_simdf4( c6 ) )
10042       Операция — ;
10042       Вызывает stbir__simdf_store( output6, o0 )
10042       Фрагмент с неоднозначным синтаксисом — ) stbIF7( stbir__simdf_mult( o0, r0, stbir__if_simdf8_cast_to_simdf4( c7 ) )
10043       Операция — ;
10043       Вызывает stbir__simdf_store( output7, o0 )
10043     Фрагмент с неоднозначным синтаксисом — )
10046   Обновляет input операцией += с 4
10047   Вызывает stbIF0( output0 += 4; )
10047   Вызывает stbIF1( output1 += 4; )
10047   Вызывает stbIF2( output2 += 4; )
10047   Вызывает stbIF3( output3 += 4; )
10047   Вызывает stbIF4( output4 += 4; )
10047   Вызывает stbIF5( output5 += 4; )
10047   Вызывает stbIF6( output6 += 4; )
10047   Вызывает stbIF7( output7 += 4; )
10050   Ветка препроцессора — #else
10051     Объявляет — STBIR_NO_UNROLL_LOOP_START while ( ( (char*)input_end - (char*) input ) >= 16 )
10054     Объявляет — float r0, r1, r2, r3;
10055     Вызывает STBIR_NO_UNROLL(input)
10057     Операция — r0 = input[0], r1 = input[1], r2 = input[2], r3 = input[3]
10059     Ветка препроцессора — #ifdef STB_IMAGE_RESIZE_VERTICAL_CONTINUE
10060       Вызывает stbIF0( output0[0] += ( r0 * c0s )
10060       Обновляет output0[1] операцией += с ( r1 * c0s )
10060       Обновляет output0[2] операцией += с ( r2 * c0s )
10060       Обновляет output0[3] операцией += с ( r3 * c0s )
10060       Фрагмент с неоднозначным синтаксисом — ) stbIF1( output1[0] += ( r0 * c1s )
10061       Операция — ;
10061       Обновляет output1[1] операцией += с ( r1 * c1s )
10061       Обновляет output1[2] операцией += с ( r2 * c1s )
10061       Обновляет output1[3] операцией += с ( r3 * c1s )
10061       Фрагмент с неоднозначным синтаксисом — ) stbIF2( output2[0] += ( r0 * c2s )
10062       Операция — ;
10062       Обновляет output2[1] операцией += с ( r1 * c2s )
10062       Обновляет output2[2] операцией += с ( r2 * c2s )
10062       Обновляет output2[3] операцией += с ( r3 * c2s )
10062       Фрагмент с неоднозначным синтаксисом — ) stbIF3( output3[0] += ( r0 * c3s )
10063       Операция — ;
10063       Обновляет output3[1] операцией += с ( r1 * c3s )
10063       Обновляет output3[2] операцией += с ( r2 * c3s )
10063       Обновляет output3[3] операцией += с ( r3 * c3s )
10063       Фрагмент с неоднозначным синтаксисом — ) stbIF4( output4[0] += ( r0 * c4s )
10064       Операция — ;
10064       Обновляет output4[1] операцией += с ( r1 * c4s )
10064       Обновляет output4[2] операцией += с ( r2 * c4s )
10064       Обновляет output4[3] операцией += с ( r3 * c4s )
10064       Фрагмент с неоднозначным синтаксисом — ) stbIF5( output5[0] += ( r0 * c5s )
10065       Операция — ;
10065       Обновляет output5[1] операцией += с ( r1 * c5s )
10065       Обновляет output5[2] операцией += с ( r2 * c5s )
10065       Обновляет output5[3] операцией += с ( r3 * c5s )
10065       Фрагмент с неоднозначным синтаксисом — ) stbIF6( output6[0] += ( r0 * c6s )
10066       Операция — ;
10066       Обновляет output6[1] операцией += с ( r1 * c6s )
10066       Обновляет output6[2] операцией += с ( r2 * c6s )
10066       Обновляет output6[3] операцией += с ( r3 * c6s )
10066       Фрагмент с неоднозначным синтаксисом — ) stbIF7( output7[0] += ( r0 * c7s )
10067       Операция — ;
10067       Обновляет output7[1] операцией += с ( r1 * c7s )
10067       Обновляет output7[2] операцией += с ( r2 * c7s )
10067       Обновляет output7[3] операцией += с ( r3 * c7s )
10067       Фрагмент с неоднозначным синтаксисом — )
10068       Ветка препроцессора — #else
10069         Вызывает stbIF0( output0[0] = ( r0 * c0s )
10069         Записывает в output0[1] значение ( r1 * c0s )
10069         Записывает в output0[2] значение ( r2 * c0s )
10069         Записывает в output0[3] значение ( r3 * c0s )
10069         Фрагмент с неоднозначным синтаксисом — ) stbIF1( output1[0] = ( r0 * c1s )
10070         Операция — ;
10070         Записывает в output1[1] значение ( r1 * c1s )
10070         Записывает в output1[2] значение ( r2 * c1s )
10070         Записывает в output1[3] значение ( r3 * c1s )
10070         Фрагмент с неоднозначным синтаксисом — ) stbIF2( output2[0] = ( r0 * c2s )
10071         Операция — ;
10071         Записывает в output2[1] значение ( r1 * c2s )
10071         Записывает в output2[2] значение ( r2 * c2s )
10071         Записывает в output2[3] значение ( r3 * c2s )
10071         Фрагмент с неоднозначным синтаксисом — ) stbIF3( output3[0] = ( r0 * c3s )
10072         Операция — ;
10072         Записывает в output3[1] значение ( r1 * c3s )
10072         Записывает в output3[2] значение ( r2 * c3s )
10072         Записывает в output3[3] значение ( r3 * c3s )
10072         Фрагмент с неоднозначным синтаксисом — ) stbIF4( output4[0] = ( r0 * c4s )
10073         Операция — ;
10073         Записывает в output4[1] значение ( r1 * c4s )
10073         Записывает в output4[2] значение ( r2 * c4s )
10073         Записывает в output4[3] значение ( r3 * c4s )
10073         Фрагмент с неоднозначным синтаксисом — ) stbIF5( output5[0] = ( r0 * c5s )
10074         Операция — ;
10074         Записывает в output5[1] значение ( r1 * c5s )
10074         Записывает в output5[2] значение ( r2 * c5s )
10074         Записывает в output5[3] значение ( r3 * c5s )
10074         Фрагмент с неоднозначным синтаксисом — ) stbIF6( output6[0] = ( r0 * c6s )
10075         Операция — ;
10075         Записывает в output6[1] значение ( r1 * c6s )
10075         Записывает в output6[2] значение ( r2 * c6s )
10075         Записывает в output6[3] значение ( r3 * c6s )
10075         Фрагмент с неоднозначным синтаксисом — ) stbIF7( output7[0] = ( r0 * c7s )
10076         Операция — ;
10076         Записывает в output7[1] значение ( r1 * c7s )
10076         Записывает в output7[2] значение ( r2 * c7s )
10076         Записывает в output7[3] значение ( r3 * c7s )
10076       Фрагмент с неоднозначным синтаксисом — )
10079     Обновляет input операцией += с 4
10080     Вызывает stbIF0( output0 += 4; )
10080     Вызывает stbIF1( output1 += 4; )
10080     Вызывает stbIF2( output2 += 4; )
10080     Вызывает stbIF3( output3 += 4; )
10080     Вызывает stbIF4( output4 += 4; )
10080     Вызывает stbIF5( output5 += 4; )
10080     Вызывает stbIF6( output6 += 4; )
10080     Вызывает stbIF7( output7 += 4; )
10083 Объявляет — STBIR_NO_UNROLL_LOOP_START while ( input < input_end )
10086 Объявляет — float r = input[0];
10087 Вызывает STBIR_NO_UNROLL(output0)
10089 Ветка препроцессора — #ifdef STB_IMAGE_RESIZE_VERTICAL_CONTINUE
10090   Вызывает stbIF0( output0[0] += ( r * c0s ); )
10091   Вызывает stbIF1( output1[0] += ( r * c1s ); )
10092   Вызывает stbIF2( output2[0] += ( r * c2s ); )
10093   Вызывает stbIF3( output3[0] += ( r * c3s ); )
10094   Вызывает stbIF4( output4[0] += ( r * c4s ); )
10095   Вызывает stbIF5( output5[0] += ( r * c5s ); )
10096   Вызывает stbIF6( output6[0] += ( r * c6s ); )
10097   Вызывает stbIF7( output7[0] += ( r * c7s ); )
10098   Ветка препроцессора — #else
10099     Вызывает stbIF0( output0[0] = ( r * c0s ); )
10100     Вызывает stbIF1( output1[0] = ( r * c1s ); )
10101     Вызывает stbIF2( output2[0] = ( r * c2s ); )
10102     Вызывает stbIF3( output3[0] = ( r * c3s ); )
10103     Вызывает stbIF4( output4[0] = ( r * c4s ); )
10104     Вызывает stbIF5( output5[0] = ( r * c5s ); )
10105     Вызывает stbIF6( output6[0] = ( r * c6s ); )
10106     Вызывает stbIF7( output7[0] = ( r * c7s ); )
10109 Операция — ++input
10110 Вызывает stbIF0( ++output0; )
10110 Вызывает stbIF1( ++output1; )
10110 Вызывает stbIF2( ++output2; )
10110 Вызывает stbIF3( ++output3; )
10110 Вызывает stbIF4( ++output4; )
10110 Вызывает stbIF5( ++output5; )
10110 Вызывает stbIF6( ++output6; )
10110 Вызывает stbIF7( ++output7; )
```

<a id="sym-2106241"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10114 · function

```
void STBIR_chans(stbir__vertical_gather_with_,_coeffs)
```

AST с фрагментами · строки 10114–10260

```
10116 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = outputp;
10118 Фрагмент с неоднозначным синтаксисом — stbIF0( float const * input0 = inputs[0]
10118 Операция — ;
10118 Объявляет — float c0s = vertical_coefficients[0];
10118 Фрагмент с неоднозначным синтаксисом — ) stbIF1( float const * input1 = inputs[1]
10119 Операция — ;
10119 Объявляет — float c1s = vertical_coefficients[1];
10119 Фрагмент с неоднозначным синтаксисом — ) stbIF2( float const * input2 = inputs[2]
10120 Операция — ;
10120 Объявляет — float c2s = vertical_coefficients[2];
10120 Фрагмент с неоднозначным синтаксисом — ) stbIF3( float const * input3 = inputs[3]
10121 Операция — ;
10121 Объявляет — float c3s = vertical_coefficients[3];
10121 Фрагмент с неоднозначным синтаксисом — ) stbIF4( float const * input4 = inputs[4]
10122 Операция — ;
10122 Объявляет — float c4s = vertical_coefficients[4];
10122 Фрагмент с неоднозначным синтаксисом — ) stbIF5( float const * input5 = inputs[5]
10123 Операция — ;
10123 Объявляет — float c5s = vertical_coefficients[5];
10123 Фрагмент с неоднозначным синтаксисом — ) stbIF6( float const * input6 = inputs[6]
10124 Операция — ;
10124 Объявляет — float c6s = vertical_coefficients[6];
10124 Фрагмент с неоднозначным синтаксисом — ) stbIF7( float const * input7 = inputs[7]
10125 Операция — ;
10125 Объявляет — float c7s = vertical_coefficients[7];
10125 Фрагмент с неоднозначным синтаксисом — )
10127 Ветка препроцессора — #if ( STBIR__vertical_channels == 1 ) && !defined(STB_IMAGE_RESIZE_VERTICAL_CONTINUE)
10129   Если ( ( c0s >= (1.0f-0.000001f) ) && ( c0s <= (1.0f+0.000001f) ) )
10131     Вызывает STBIR_MEMCPY( output, input0, (char*)input0_end - (char*)input0 )
10132     Завершает вызов без значения
10136 Ветка препроцессора — #ifdef STBIR_SIMD
10138   Фрагмент с неоднозначным синтаксисом — stbIF0(stbir__simdfX c0 = stbir__simdf_frepX( c0s ); ) stbIF1(stbir__simdfX c1 = stbir__simdf_frepX( c1s ); ) stbIF2(stbir__simdfX c2 = stbir__simdf_frepX( c2s ); ) stbIF3(stbir__simdfX c3 = stbir__simdf_frepX( c3s ); ) stbIF4(stbir__simdfX c4 = stbir__simdf_frepX( c4s ); ) stbIF5(stbir__simdfX c5 = stbir__simdf_frepX( c5s ); ) stbIF6(stbir__simdfX c6 = stbir__simdf_frepX( c6s ); ) stbIF7(stbir__simdfX c7 = stbir__simdf_frepX( c7s ); ) STBIR_SIMD_NO_UNROLL_LOOP_START while ( ( (char*)input0_end - (char*) input0 ) >= (16*stbir__simdfX_float_count) )
10150   Объявляет — stbir__simdfX o0, o1, o2, o3, r0, r1, r2, r3;
10151   Вызывает STBIR_SIMD_NO_UNROLL(output)
10154   Вызывает stbIF0( stbir__prefetch( input0 + (16*stbir__simdfX_float_count) ); )
10155   Вызывает stbIF1( stbir__prefetch( input1 + (16*stbir__simdfX_float_count) ); )
10156   Вызывает stbIF2( stbir__prefetch( input2 + (16*stbir__simdfX_float_count) ); )
10157   Вызывает stbIF3( stbir__prefetch( input3 + (16*stbir__simdfX_float_count) ); )
10158   Вызывает stbIF4( stbir__prefetch( input4 + (16*stbir__simdfX_float_count) ); )
10159   Вызывает stbIF5( stbir__prefetch( input5 + (16*stbir__simdfX_float_count) ); )
10160   Вызывает stbIF6( stbir__prefetch( input6 + (16*stbir__simdfX_float_count) ); )
10161   Вызывает stbIF7( stbir__prefetch( input7 + (16*stbir__simdfX_float_count) ); )
10163   Ветка препроцессора — #ifdef STB_IMAGE_RESIZE_VERTICAL_CONTINUE
10164     Объявляет — stbIF0( stbir__simdfX_load( o0, output );
10164     Вызывает stbir__simdfX_load( o1, output+stbir__simdfX_float_count )
10164     Вызывает stbir__simdfX_load( o2, output+(2*stbir__simdfX_float_count) )
10164     Вызывает stbir__simdfX_load( o3, output+(3*stbir__simdfX_float_count) )
10165     Вызывает stbir__simdfX_load( r0, input0 )
10165     Вызывает stbir__simdfX_load( r1, input0+stbir__simdfX_float_count )
10165     Вызывает stbir__simdfX_load( r2, input0+(2*stbir__simdfX_float_count) )
10165     Вызывает stbir__simdfX_load( r3, input0+(3*stbir__simdfX_float_count) )
10166     Вызывает stbir__simdfX_madd( o0, o0, r0, c0 )
10166     Вызывает stbir__simdfX_madd( o1, o1, r1, c0 )
10166     Вызывает stbir__simdfX_madd( o2, o2, r2, c0 )
10166     Вызывает stbir__simdfX_madd( o3, o3, r3, c0 )
10166     Фрагмент с неоднозначным синтаксисом — )
10167     Ветка препроцессора — #else
10168       Объявляет — stbIF0( stbir__simdfX_load( r0, input0 );
10168       Вызывает stbir__simdfX_load( r1, input0+stbir__simdfX_float_count )
10168       Вызывает stbir__simdfX_load( r2, input0+(2*stbir__simdfX_float_count) )
10168       Вызывает stbir__simdfX_load( r3, input0+(3*stbir__simdfX_float_count) )
10169       Вызывает stbir__simdfX_mult( o0, r0, c0 )
10169       Вызывает stbir__simdfX_mult( o1, r1, c0 )
10169       Вызывает stbir__simdfX_mult( o2, r2, c0 )
10169       Вызывает stbir__simdfX_mult( o3, r3, c0 )
10169     Фрагмент с неоднозначным синтаксисом — )
10172   Объявляет — stbIF1( stbir__simdfX_load( r0, input1 );
10172   Вызывает stbir__simdfX_load( r1, input1+stbir__simdfX_float_count )
10172   Вызывает stbir__simdfX_load( r2, input1+(2*stbir__simdfX_float_count) )
10172   Вызывает stbir__simdfX_load( r3, input1+(3*stbir__simdfX_float_count) )
10173   Вызывает stbir__simdfX_madd( o0, o0, r0, c1 )
10173   Вызывает stbir__simdfX_madd( o1, o1, r1, c1 )
10173   Вызывает stbir__simdfX_madd( o2, o2, r2, c1 )
10173   Вызывает stbir__simdfX_madd( o3, o3, r3, c1 )
10173   Фрагмент с неоднозначным синтаксисом — ) stbIF2( stbir__simdfX_load( r0, input2 )
10174   Операция — ;
10174   Вызывает stbir__simdfX_load( r1, input2+stbir__simdfX_float_count )
10174   Вызывает stbir__simdfX_load( r2, input2+(2*stbir__simdfX_float_count) )
10174   Вызывает stbir__simdfX_load( r3, input2+(3*stbir__simdfX_float_count) )
10175   Вызывает stbir__simdfX_madd( o0, o0, r0, c2 )
10175   Вызывает stbir__simdfX_madd( o1, o1, r1, c2 )
10175   Вызывает stbir__simdfX_madd( o2, o2, r2, c2 )
10175   Вызывает stbir__simdfX_madd( o3, o3, r3, c2 )
10175   Фрагмент с неоднозначным синтаксисом — ) stbIF3( stbir__simdfX_load( r0, input3 )
10176   Операция — ;
10176   Вызывает stbir__simdfX_load( r1, input3+stbir__simdfX_float_count )
10176   Вызывает stbir__simdfX_load( r2, input3+(2*stbir__simdfX_float_count) )
10176   Вызывает stbir__simdfX_load( r3, input3+(3*stbir__simdfX_float_count) )
10177   Вызывает stbir__simdfX_madd( o0, o0, r0, c3 )
10177   Вызывает stbir__simdfX_madd( o1, o1, r1, c3 )
10177   Вызывает stbir__simdfX_madd( o2, o2, r2, c3 )
10177   Вызывает stbir__simdfX_madd( o3, o3, r3, c3 )
10177   Фрагмент с неоднозначным синтаксисом — ) stbIF4( stbir__simdfX_load( r0, input4 )
10178   Операция — ;
10178   Вызывает stbir__simdfX_load( r1, input4+stbir__simdfX_float_count )
10178   Вызывает stbir__simdfX_load( r2, input4+(2*stbir__simdfX_float_count) )
10178   Вызывает stbir__simdfX_load( r3, input4+(3*stbir__simdfX_float_count) )
10179   Вызывает stbir__simdfX_madd( o0, o0, r0, c4 )
10179   Вызывает stbir__simdfX_madd( o1, o1, r1, c4 )
10179   Вызывает stbir__simdfX_madd( o2, o2, r2, c4 )
10179   Вызывает stbir__simdfX_madd( o3, o3, r3, c4 )
10179   Фрагмент с неоднозначным синтаксисом — ) stbIF5( stbir__simdfX_load( r0, input5 )
10180   Операция — ;
10180   Вызывает stbir__simdfX_load( r1, input5+stbir__simdfX_float_count )
10180   Вызывает stbir__simdfX_load( r2, input5+(2*stbir__simdfX_float_count) )
10180   Вызывает stbir__simdfX_load( r3, input5+(3*stbir__simdfX_float_count) )
10181   Вызывает stbir__simdfX_madd( o0, o0, r0, c5 )
10181   Вызывает stbir__simdfX_madd( o1, o1, r1, c5 )
10181   Вызывает stbir__simdfX_madd( o2, o2, r2, c5 )
10181   Вызывает stbir__simdfX_madd( o3, o3, r3, c5 )
10181   Фрагмент с неоднозначным синтаксисом — ) stbIF6( stbir__simdfX_load( r0, input6 )
10182   Операция — ;
10182   Вызывает stbir__simdfX_load( r1, input6+stbir__simdfX_float_count )
10182   Вызывает stbir__simdfX_load( r2, input6+(2*stbir__simdfX_float_count) )
10182   Вызывает stbir__simdfX_load( r3, input6+(3*stbir__simdfX_float_count) )
10183   Вызывает stbir__simdfX_madd( o0, o0, r0, c6 )
10183   Вызывает stbir__simdfX_madd( o1, o1, r1, c6 )
10183   Вызывает stbir__simdfX_madd( o2, o2, r2, c6 )
10183   Вызывает stbir__simdfX_madd( o3, o3, r3, c6 )
10183   Фрагмент с неоднозначным синтаксисом — ) stbIF7( stbir__simdfX_load( r0, input7 )
10184   Операция — ;
10184   Вызывает stbir__simdfX_load( r1, input7+stbir__simdfX_float_count )
10184   Вызывает stbir__simdfX_load( r2, input7+(2*stbir__simdfX_float_count) )
10184   Вызывает stbir__simdfX_load( r3, input7+(3*stbir__simdfX_float_count) )
10185   Вызывает stbir__simdfX_madd( o0, o0, r0, c7 )
10185   Вызывает stbir__simdfX_madd( o1, o1, r1, c7 )
10185   Вызывает stbir__simdfX_madd( o2, o2, r2, c7 )
10185   Вызывает stbir__simdfX_madd( o3, o3, r3, c7 )
10185   Фрагмент с неоднозначным синтаксисом — )
10187   Вызывает stbir__simdfX_store( output, o0 )
10187   Вызывает stbir__simdfX_store( output+stbir__simdfX_float_count, o1 )
10187   Вызывает stbir__simdfX_store( output+(2*stbir__simdfX_float_count), o2 )
10187   Вызывает stbir__simdfX_store( output+(3*stbir__simdfX_float_count), o3 )
10188   Обновляет output операцией += с (4*stbir__simdfX_float_count)
10189   Вызывает stbIF0( input0 += (4*stbir__simdfX_float_count); )
10189   Вызывает stbIF1( input1 += (4*stbir__simdfX_float_count); )
10189   Вызывает stbIF2( input2 += (4*stbir__simdfX_float_count); )
10189   Вызывает stbIF3( input3 += (4*stbir__simdfX_float_count); )
10189   Вызывает stbIF4( input4 += (4*stbir__simdfX_float_count); )
10189   Вызывает stbIF5( input5 += (4*stbir__simdfX_float_count); )
10189   Вызывает stbIF6( input6 += (4*stbir__simdfX_float_count); )
10189   Вызывает stbIF7( input7 += (4*stbir__simdfX_float_count); )
10192   Объявляет — STBIR_SIMD_NO_UNROLL_LOOP_START while ( ( (char*)input0_end - (char*) input0 ) >= 16 )
10195   Объявляет — stbir__simdf o0, r0;
10196   Вызывает STBIR_SIMD_NO_UNROLL(output)
10198   Ветка препроцессора — #ifdef STB_IMAGE_RESIZE_VERTICAL_CONTINUE
10199     Объявляет — stbIF0( stbir__simdf_load( o0, output );
10199     Вызывает stbir__simdf_load( r0, input0 )
10199     Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c0 ) )
10199     Фрагмент с неоднозначным синтаксисом — )
10200     Ветка препроцессора — #else
10201       Объявляет — stbIF0( stbir__simdf_load( r0, input0 );
10201       Вызывает stbir__simdf_mult( o0, r0, stbir__if_simdf8_cast_to_simdf4( c0 ) )
10201     Фрагмент с неоднозначным синтаксисом — )
10203   Объявляет — stbIF1( stbir__simdf_load( r0, input1 );
10203   Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c1 ) )
10203   Фрагмент с неоднозначным синтаксисом — ) stbIF2( stbir__simdf_load( r0, input2 )
10204   Операция — ;
10204   Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c2 ) )
10204   Фрагмент с неоднозначным синтаксисом — ) stbIF3( stbir__simdf_load( r0, input3 )
10205   Операция — ;
10205   Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c3 ) )
10205   Фрагмент с неоднозначным синтаксисом — ) stbIF4( stbir__simdf_load( r0, input4 )
10206   Операция — ;
10206   Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c4 ) )
10206   Фрагмент с неоднозначным синтаксисом — ) stbIF5( stbir__simdf_load( r0, input5 )
10207   Операция — ;
10207   Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c5 ) )
10207   Фрагмент с неоднозначным синтаксисом — ) stbIF6( stbir__simdf_load( r0, input6 )
10208   Операция — ;
10208   Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c6 ) )
10208   Фрагмент с неоднозначным синтаксисом — ) stbIF7( stbir__simdf_load( r0, input7 )
10209   Операция — ;
10209   Вызывает stbir__simdf_madd( o0, o0, r0, stbir__if_simdf8_cast_to_simdf4( c7 ) )
10209   Фрагмент с неоднозначным синтаксисом — )
10211   Вызывает stbir__simdf_store( output, o0 )
10212   Обновляет output операцией += с 4
10213   Вызывает stbIF0( input0 += 4; )
10213   Вызывает stbIF1( input1 += 4; )
10213   Вызывает stbIF2( input2 += 4; )
10213   Вызывает stbIF3( input3 += 4; )
10213   Вызывает stbIF4( input4 += 4; )
10213   Вызывает stbIF5( input5 += 4; )
10213   Вызывает stbIF6( input6 += 4; )
10213   Вызывает stbIF7( input7 += 4; )
10216   Ветка препроцессора — #else
10217     Объявляет — STBIR_NO_UNROLL_LOOP_START while ( ( (char*)input0_end - (char*) input0 ) >= 16 )
10220     Объявляет — float o0, o1, o2, o3;
10221     Вызывает STBIR_NO_UNROLL(output)
10222     Ветка препроцессора — #ifdef STB_IMAGE_RESIZE_VERTICAL_CONTINUE
10223       Вызывает stbIF0( o0 = output[0] + input0[0] * c0s
10223       Записывает в o1 значение output[1] + input0[1] * c0s
10223       Записывает в o2 значение output[2] + input0[2] * c0s
10223       Записывает в o3 значение output[3] + input0[3] * c0s
10223       Фрагмент с неоднозначным синтаксисом — )
10224       Ветка препроцессора — #else
10225         Вызывает stbIF0( o0 = input0[0] * c0s
10225         Записывает в o1 значение input0[1] * c0s
10225         Записывает в o2 значение input0[2] * c0s
10225         Записывает в o3 значение input0[3] * c0s
10225       Фрагмент с неоднозначным синтаксисом — )
10227     Вызывает stbIF1( o0 += input1[0] * c1s
10227     Обновляет o1 операцией += с input1[1] * c1s
10227     Обновляет o2 операцией += с input1[2] * c1s
10227     Обновляет o3 операцией += с input1[3] * c1s
10227     Фрагмент с неоднозначным синтаксисом — ) stbIF2( o0 += input2[0] * c2s
10228     Операция — ;
10228     Обновляет o1 операцией += с input2[1] * c2s
10228     Обновляет o2 операцией += с input2[2] * c2s
10228     Обновляет o3 операцией += с input2[3] * c2s
10228     Фрагмент с неоднозначным синтаксисом — ) stbIF3( o0 += input3[0] * c3s
10229     Операция — ;
10229     Обновляет o1 операцией += с input3[1] * c3s
10229     Обновляет o2 операцией += с input3[2] * c3s
10229     Обновляет o3 операцией += с input3[3] * c3s
10229     Фрагмент с неоднозначным синтаксисом — ) stbIF4( o0 += input4[0] * c4s
10230     Операция — ;
10230     Обновляет o1 операцией += с input4[1] * c4s
10230     Обновляет o2 операцией += с input4[2] * c4s
10230     Обновляет o3 операцией += с input4[3] * c4s
10230     Фрагмент с неоднозначным синтаксисом — ) stbIF5( o0 += input5[0] * c5s
10231     Операция — ;
10231     Обновляет o1 операцией += с input5[1] * c5s
10231     Обновляет o2 операцией += с input5[2] * c5s
10231     Обновляет o3 операцией += с input5[3] * c5s
10231     Фрагмент с неоднозначным синтаксисом — ) stbIF6( o0 += input6[0] * c6s
10232     Операция — ;
10232     Обновляет o1 операцией += с input6[1] * c6s
10232     Обновляет o2 операцией += с input6[2] * c6s
10232     Обновляет o3 операцией += с input6[3] * c6s
10232     Фрагмент с неоднозначным синтаксисом — ) stbIF7( o0 += input7[0] * c7s
10233     Операция — ;
10233     Обновляет o1 операцией += с input7[1] * c7s
10233     Обновляет o2 операцией += с input7[2] * c7s
10233     Обновляет o3 операцией += с input7[3] * c7s
10233     Фрагмент с неоднозначным синтаксисом — )
10234     Записывает в output[0] значение o0
10234     Записывает в output[1] значение o1
10234     Записывает в output[2] значение o2
10234     Записывает в output[3] значение o3
10235     Обновляет output операцией += с 4
10236     Вызывает stbIF0( input0 += 4; )
10236     Вызывает stbIF1( input1 += 4; )
10236     Вызывает stbIF2( input2 += 4; )
10236     Вызывает stbIF3( input3 += 4; )
10236     Вызывает stbIF4( input4 += 4; )
10236     Вызывает stbIF5( input5 += 4; )
10236     Вызывает stbIF6( input6 += 4; )
10236     Вызывает stbIF7( input7 += 4; )
10239 Объявляет — STBIR_NO_UNROLL_LOOP_START while ( input0 < input0_end )
10242 Объявляет — float o0;
10243 Вызывает STBIR_NO_UNROLL(output)
10244 Ветка препроцессора — #ifdef STB_IMAGE_RESIZE_VERTICAL_CONTINUE
10245   Вызывает stbIF0( o0 = output[0] + input0[0] * c0s; )
10246   Ветка препроцессора — #else
10247     Вызывает stbIF0( o0 = input0[0] * c0s; )
10249 Вызывает stbIF1( o0 += input1[0] * c1s; )
10250 Вызывает stbIF2( o0 += input2[0] * c2s; )
10251 Вызывает stbIF3( o0 += input3[0] * c3s; )
10252 Вызывает stbIF4( o0 += input4[0] * c4s; )
10253 Вызывает stbIF5( o0 += input5[0] * c5s; )
10254 Вызывает stbIF6( o0 += input6[0] * c6s; )
10255 Записывает в stbIF7( o0 += input7[0] * c7s; ) output[0] значение o0
10257 Операция — ++output
10258 Вызывает stbIF0( ++input0; )
10258 Вызывает stbIF1( ++input1; )
10258 Вызывает stbIF2( ++input2; )
10258 Вызывает stbIF3( ++input3; )
10258 Вызывает stbIF4( ++input4; )
10258 Вызывает stbIF5( ++input5; )
10258 Вызывает stbIF6( ++input6; )
10258 Вызывает stbIF7( ++input7; )
```

<a id="sym-2106242"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10328 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_1_coeff)
```

AST с фрагментами · строки 10328–10339

```
10330 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10331 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10332 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10338 Цикл с условием — while ( output < output_end )
10338   Операция — ;
```

<a id="sym-2106243"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10341 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_2_coeffs)
```

AST с фрагментами · строки 10341–10352

```
10343 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10344 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10345 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10351 Цикл с условием — while ( output < output_end )
10351   Операция — ;
```

<a id="sym-2106244"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10354 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_3_coeffs)
```

AST с фрагментами · строки 10354–10365

```
10356 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10357 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10358 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10364 Цикл с условием — while ( output < output_end )
10364   Операция — ;
```

<a id="sym-2106245"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10367 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_4_coeffs)
```

AST с фрагментами · строки 10367–10378

```
10369 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10370 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10371 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10377 Цикл с условием — while ( output < output_end )
10377   Операция — ;
```

<a id="sym-2106246"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10380 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_5_coeffs)
```

AST с фрагментами · строки 10380–10392

```
10382 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10383 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10384 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10391 Цикл с условием — while ( output < output_end )
10391   Операция — ;
```

<a id="sym-2106247"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10394 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_6_coeffs)
```

AST с фрагментами · строки 10394–10406

```
10396 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10397 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10398 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10405 Цикл с условием — while ( output < output_end )
10405   Операция — ;
```

<a id="sym-2106248"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10408 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_7_coeffs)
```

AST с фрагментами · строки 10408–10422

```
10410 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10411 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10412 Вызывает stbir__3_coeff_setup()
10413 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10421 Цикл с условием — while ( output < output_end )
10421   Операция — ;
```

<a id="sym-2106249"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10424 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_8_coeffs)
```

AST с фрагментами · строки 10424–10436

```
10426 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10427 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10428 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10435 Цикл с условием — while ( output < output_end )
10435   Операция — ;
```

<a id="sym-2106250"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10438 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_9_coeffs)
```

AST с фрагментами · строки 10438–10451

```
10440 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10441 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10442 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10450 Цикл с условием — while ( output < output_end )
10450   Операция — ;
```

<a id="sym-2106251"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10453 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_10_coeffs)
```

AST с фрагментами · строки 10453–10466

```
10455 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10456 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10457 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10465 Цикл с условием — while ( output < output_end )
10465   Операция — ;
```

<a id="sym-2106252"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10468 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_11_coeffs)
```

AST с фрагментами · строки 10468–10482

```
10470 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10471 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10472 Вызывает stbir__3_coeff_setup()
10473 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10481 Цикл с условием — while ( output < output_end )
10481   Операция — ;
```

<a id="sym-2106253"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10484 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_12_coeffs)
```

AST с фрагментами · строки 10484–10497

```
10486 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10487 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10488 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10496 Цикл с условием — while ( output < output_end )
10496   Операция — ;
```

<a id="sym-2106254"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10499 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_n_coeffs_mod0)
```

AST с фрагментами · строки 10499–10519

```
10501 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10502 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10503 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10518 Цикл с условием — while ( output < output_end )
10518   Операция — ;
```

<a id="sym-2106255"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10521 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_n_coeffs_mod1)
```

AST с фрагментами · строки 10521–10542

```
10523 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10524 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10525 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10541 Цикл с условием — while ( output < output_end )
10541   Операция — ;
```

<a id="sym-2106256"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10544 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_n_coeffs_mod2)
```

AST с фрагментами · строки 10544–10566

```
10546 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10547 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10548 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10565 Цикл с условием — while ( output < output_end )
10565   Операция — ;
```

<a id="sym-2106257"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10568 · function

```
void STBIR_chans(stbir__horizontal_gather_,_channels_with_n_coeffs_mod3)
```

AST с фрагментами · строки 10568–10591

```
10570 Объявляет — float const * output_end = output_buffer + output_sub_size * STBIR__horizontal_channels;
10571 Объявляет — float STBIR_SIMD_STREAMOUT_PTR( * ) output = output_buffer;
10572 Вызывает stbir__3_coeff_setup()
10573 Вложенное определение — STBIR_SIMD_NO_UNROLL_LOOP_START
10590 Цикл с условием — while ( output < output_end )
10590   Операция — ;
```

<a id="sym-2106258"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10593 · prototype

```
stbir__horizontal_gather_channels_func * STBIR_chans(stbir__horizontal_gather_,_channels_with_n_coeffs_funcs)
```

[Одноимённые определения макроса](macros.md#macro-1836)

<a id="sym-2106259"></a>

## STBIR_chans

Source/ThirdParty/stb_image_resize/stb_image_resize2.h, строка 10601 · prototype

```
stbir__horizontal_gather_channels_func * STBIR_chans(stbir__horizontal_gather_,_channels_funcs)
```

[Одноимённые определения макроса](macros.md#macro-1836)

<a id="sym-2106260"></a>

## vkquality::GLESUtil::GetGLESVersionString

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/gles_util.cpp, строка 23 · function

```
std::string vkquality::GLESUtil::GetGLESVersionString()
```

AST · строки 23–85

```
24 Объявляет — std::string result_string;
25 Объявляет — EGLDisplay egl_display = eglGetDisplay(EGL_DEFAULT_DISPLAY);
26 Если (!eglInitialize(egl_display, nullptr, nullptr))
27   Возвращает result_string
30 Объявляет — EGLConfig egl_config;
32 Объявляет — constexpr EGLint config_attributes[] = {EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 8, EGL_SURFACE_TYPE, EGL_WINDOW_BIT | EGL_PBUFFER_BIT, EGL_NONE};
39 Объявляет — EGLint config_count;
40 Если (eglChooseConfig(egl_display, config_attributes, &egl_config, 1, &config_count) != EGL_TRUE)
41   Возвращает result_string
42 Если (config_count != 1)
43   Возвращает result_string
45 Объявляет — EGLint surfaceType = 0;
46 Вызывает eglGetConfigAttrib(egl_display, egl_config, EGL_SURFACE_TYPE, &surfaceType)
47 Объявляет — bool supports_pbuffers = (surfaceType & EGL_PBUFFER_BIT) != 0;
48 Объявляет — EGLint bindToTextureRGBA = 0;
49 Вызывает eglGetConfigAttrib(egl_display, egl_config, EGL_BIND_TO_TEXTURE_RGBA, &bindToTextureRGBA)
50 Объявляет — bool supports_bind_tex_image = (bindToTextureRGBA == EGL_TRUE);
52 Объявляет — const EGLint pbuffer_attributes[] = { EGL_WIDTH, 64, EGL_HEIGHT, 64, EGL_TEXTURE_FORMAT, supports_pbuffers ? EGL_TEXTURE_RGBA : EGL_NO_TEXTURE, EGL_TEXTURE_TARGET, supports_bind_tex_image ? EGL_TEXTURE_2D : EGL_NO_TEXTURE, EGL_NONE, EGL_NONE, };
60 Объявляет — EGLSurface egl_surface = eglCreatePbufferSurface(egl_display, egl_config, pbuffer_attributes);
60 Операция — ;
61 Объявляет — const EGLint eglError = eglGetError();
62 Если (eglError != EGL_SUCCESS)
64   Возвращает result_string
66 Объявляет — const EGLint context_attribs[] = {EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE};
67 Объявляет — EGLContext egl_context = eglCreateContext(egl_display, egl_config, nullptr, context_attribs);
68 Если (eglError != EGL_SUCCESS)
70   Вызывает eglDestroySurface(egl_display, egl_surface)
71   Возвращает result_string
74 Если (eglMakeCurrent(egl_display, egl_surface, egl_surface, egl_context) == EGL_TRUE)
75   Записывает в result_string значение reinterpret_cast<const char*>(glGetString(GL_VERSION))
76   Вызывает eglTerminate(egl_display)
79 Вызывает eglMakeCurrent(egl_display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT)
80 Вызывает eglDestroyContext(egl_display, egl_context)
81 Вызывает eglDestroySurface(egl_display, egl_surface)
82 Вызывает eglTerminate(egl_display)
84 Возвращает result_string
```

<a id="sym-2106261"></a>

## vkquality::GLESUtil::GetGLESVersionString

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/gles_util.h, строка 26 · prototype

```
std::string vkquality::GLESUtil::GetGLESVersionString()
```

[Разбор связанной реализации](symbols-2107.md#sym-2106260)

<a id="sym-2106262"></a>

## vkQuality_initialize

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality.h, строка 173 · prototype

```
vkQualityInitResult vkQuality_initialize(JNIEnv * env,AAssetManager * asset_manager,const char * storage_path,const char * asset_filename)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106269)

Комментарий исходника

```
@brief Initialize VkQuality, constructing internal resources.
@param env The JNIEnv attached to the thread calling the function.
@param asset_manager A pointer to an active NDK Asset Manager instance.
Passing nullptr will disable lookup of the quality data file from the
app bundle.
@param storage_path An absolute path to a storage directory. This
directory is assumed to exist and be writable using standard file i/o.
A recommendation cache file will be written in this directory. VkQuality
will look for the quality data file in this directory before looking
in the application bundle. Passing nullptr will disable recommendation caching
and quality data file lookup outside the application bundle.
@param asset_filename The name of the quality data file. This can be a partial
path, but must exist in either the app bundle assets, or in the directory
referenced by `storage_path`
@return `kSuccess` if successful, otherwise an error code relating
to initialization failure.
@see vkQuality_destroy
```

<a id="sym-2106263"></a>

## vkQuality_initializeFlags

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality.h, строка 198 · prototype

```
vkQualityInitResult vkQuality_initializeFlags(JNIEnv * env,AAssetManager * asset_manager,const char * storage_path,const char * asset_filename,int32_t flags)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106270)

Комментарий исходника

```
@brief Initialize VkQuality, constructing internal resources.
@param env The JNIEnv attached to the thread calling the function.
@param asset_manager A pointer to an active NDK Asset Manager instance.
Passing nullptr will disable lookup of the quality data file from the
app bundle.
@param storage_path An absolute path to a storage directory. This
directory is assumed to exist and be writable using standard file i/o.
A recommendation cache file will be written in this directory. VkQuality
will look for the quality data file in this directory before looking
in the application bundle. Passing nullptr will disable recommendation caching
and quality data file lookup outside the application bundle.
@param asset_filename The name of the quality data file. This can be a partial
path, but must exist in either the app bundle assets, or in the directory
referenced by `storage_path`
@param flags A bit field of ::vkQualityInitFlags enum values specifying
initialization flags to alter default behavior
@return `kSuccess` if successful, otherwise an error code relating
to initialization failure.
@see vkQuality_destroy
```

<a id="sym-2106264"></a>

## vkQuality_initializeFlagsInfo

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality.h, строка 229 · prototype

```
vkQualityInitResult vkQuality_initializeFlagsInfo(JNIEnv * env,AAssetManager * asset_manager,const char * storage_path,const char * asset_filename,const vkqGraphicsAPIInfo * api_info,int32_t flags)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106271)

Комментарий исходника

```
@brief Initialize VkQuality, constructing internal resources.
@param env The JNIEnv attached to the thread calling the function.
@param asset_manager A pointer to an active NDK Asset Manager instance.
Passing nullptr will disable lookup of the quality data file from the
app bundle.
@param storage_path An absolute path to a storage directory. This
directory is assumed to exist and be writable using standard file i/o.
A recommendation cache file will be written in this directory. VkQuality
will look for the quality data file in this directory before looking
in the application bundle. Passing nullptr will disable recommendation caching
and quality data file lookup outside the application bundle.
@param asset_filename The name of the quality data file. This can be a partial
path, but must exist in either the app bundle assets, or in the directory
referenced by `storage_path`
@param api_info An optional pointer to a ::GraphicsAPIInfo structure that
can be used to pass API driver/version information to the library. If this
data is provided for a given API, VkQuality will skip initializing the API to
retrieve API information itself and use the provided values for recommendations.
Pointer lifetime is only expected to be valid until function return.
@param flags A bit field of ::vkQualityInitFlags enum values specifying
initialization flags to alter default behavior
@return `kSuccess` if successful, otherwise an error code relating
to initialization failure.
@see vkQuality_destroy
```

<a id="sym-2106265"></a>

## vkQuality_destroy

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality.h, строка 240 · prototype

```
void vkQuality_destroy(JNIEnv * env)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106272)

Комментарий исходника

```
@brief Destroy resources that VkQuality has created.
@param env The JNIEnv attached to the thread calling the function.
@see vkQuality_initialize
```

<a id="sym-2106266"></a>

## vkQuality_getRecommendation

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality.h, строка 246 · prototype

```
vkQualityRecommendation vkQuality_getRecommendation()
```

[Разбор связанной реализации](symbols-2107.md#sym-2106273)

Комментарий исходника

```
@brief Retrieve a graphics API recommendation for the running device
@return An recommendation defined by the ::vkQualityRecommendation enum
```

<a id="sym-2106267"></a>

## VKQUALITY_VERSION_SYMBOL

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 44 · prototype

```
void VKQUALITY_VERSION_SYMBOL()
```

[Разбор связанной реализации](symbols-2107.md#sym-2106278)

<a id="sym-2106268"></a>

## VkQuality_getVersion

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 47 · function

```
uint32_t VkQuality_getVersion()
```

AST · строки 47–49

```
48 Возвращает VKQUALITY_PACKED_VERSION
```

<a id="sym-2106269"></a>

## vkQuality_initialize

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 51 · function

```
vkQualityInitResult vkQuality_initialize(JNIEnv * env,AAssetManager * asset_manager,const char * storage_path,const char * asset_filename)
```

Возвращает результат vkquality::VkQualityManager::Init с аргументами env, asset_manager, storage_path, asset_filename, nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–56

```
54 Возвращает vkquality::VkQualityManager::Init(env, asset_manager, storage_path, asset_filename, nullptr, 0)
```

<a id="sym-2106270"></a>

## vkQuality_initializeFlags

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 58 · function

```
vkQualityInitResult vkQuality_initializeFlags(JNIEnv * env,AAssetManager * asset_manager,const char * storage_path,const char * asset_filename,int32_t flags)
```

Возвращает результат vkquality::VkQualityManager::Init с аргументами env, asset_manager, storage_path, asset_filename, nullptr, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–64

```
62 Возвращает vkquality::VkQualityManager::Init(env, asset_manager, storage_path, asset_filename, nullptr, flags)
```

<a id="sym-2106271"></a>

## vkQuality_initializeFlagsInfo

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 66 · function

```
vkQualityInitResult vkQuality_initializeFlagsInfo(JNIEnv * env,AAssetManager * asset_manager,const char * storage_path,const char * asset_filename,const vkqGraphicsAPIInfo * api_info,int32_t flags)
```

Возвращает результат vkquality::VkQualityManager::Init с аргументами env, asset_manager, storage_path, asset_filename, api_info, flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–73

```
71 Возвращает vkquality::VkQualityManager::Init(env, asset_manager, storage_path, asset_filename, api_info, flags)
```

<a id="sym-2106272"></a>

## vkQuality_destroy

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 75 · function

```
void vkQuality_destroy(JNIEnv * env)
```

Передаёт управление vkquality::VkQualityManager::DestroyInstance с аргументами env. Сам вызов записан как отдельная инструкция.

AST · строки 75–77

```
76 Вызывает vkquality::VkQualityManager::DestroyInstance(env)
```

<a id="sym-2106273"></a>

## vkQuality_getRecommendation

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 79 · function

```
vkQualityRecommendation vkQuality_getRecommendation()
```

Возвращает результат vkquality::VkQualityManager::GetQualityRecommendation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–81

```
80 Возвращает vkquality::VkQualityManager::GetQualityRecommendation()
```

<a id="sym-2106274"></a>

## Java_com_google_android_games_vkquality_VKQuality_startVkQualityFlags

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 84 · function

```
JNIEXPORT jint JNICALL Java_com_google_android_games_vkquality_VKQuality_startVkQualityFlags(JNIEnv * env,jobject activity,jobject jasset_manager,jstring jstorage_path,jstring jdata_filename,jint flags)
```

AST · строки 84–102

```
88 Объявляет — auto path_cstr = env->GetStringUTFChars(jstorage_path, nullptr);
89 Объявляет — auto path_length = env->GetStringUTFLength(jstorage_path);
90 Объявляет — std::string storage_path(path_cstr, path_length);
91 Вызывает env->ReleaseStringUTFChars(jstorage_path, path_cstr)
93 Объявляет — auto data_cstr = env->GetStringUTFChars(jdata_filename, nullptr);
94 Объявляет — auto data_length = env->GetStringUTFLength(jdata_filename);
95 Объявляет — std::string data_filename(data_cstr, data_length);
96 Вызывает env->ReleaseStringUTFChars(jdata_filename, data_cstr)
98 Объявляет — AAssetManager *asset_manager = AAssetManager_fromJava(env, jasset_manager);
100 Возвращает vkQuality_initializeFlags(env, asset_manager, storage_path.c_str(), data_filename.c_str(), flags)
```

<a id="sym-2106275"></a>

## Java_com_google_android_games_vkquality_VKQuality_startVkQuality

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 105 · function

```
JNIEXPORT jint JNICALL Java_com_google_android_games_vkquality_VKQuality_startVkQuality(JNIEnv * env,jobject activity,jobject jasset_manager,jstring jstorage_path,jstring jdata_filename)
```

Возвращает результат Java_com_google_android_games_vkquality_VKQuality_startVkQualityFlags с аргументами env, activity, jasset_manager, jstorage_path, jdata_filename, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–112

```
108 Возвращает Java_com_google_android_games_vkquality_VKQuality_startVkQualityFlags(env, activity, jasset_manager, jstorage_path, jdata_filename, 0)
```

<a id="sym-2106276"></a>

## Java_com_google_android_games_vkquality_VKQuality_getVkQuality

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 115 · function

```
JNIEXPORT jint JNICALL Java_com_google_android_games_vkquality_VKQuality_getVkQuality(JNIEnv * env,jobject activity)
```

Возвращает результат vkQuality_getRecommendation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает vkQuality_getRecommendation()
```

<a id="sym-2106277"></a>

## Java_com_google_android_games_vkquality_VKQuality_stopVkQuality

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 121 · function

```
JNIEXPORT void JNICALL Java_com_google_android_games_vkquality_VKQuality_stopVkQuality(JNIEnv * env,jobject activity)
```

Передаёт управление vkQuality_destroy с аргументами env. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает vkQuality_destroy(env)
```

<a id="sym-2106278"></a>

## VKQUALITY_VERSION_SYMBOL

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_c.cpp, строка 126 · function

```
void VKQUALITY_VERSION_SYMBOL()
```

AST · строки 126–131

```
126 Пустое тело функции.
```

<a id="sym-2106279"></a>

## VkQuality_getVersion

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 34 · prototype

```
uint32_t VkQuality_getVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-2106280"></a>

## vkquality::VkQualityManager::Init

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 52 · function

```
vkQualityInitResult vkquality::VkQualityManager::Init(JNIEnv * env,AAssetManager * asset_manager,const char * storage_path,const char * asset_filename,const vkqGraphicsAPIInfo * api_info,int32_t flags)
```

AST · строки 52–71

```
57 Объявляет — std::lock_guard<std::mutex> lock(instance_mutex_);
58 Если (instance_ != nullptr)
60   Возвращает kErrorInitializationFailure
63 Записывает в instance_ значение std::make_unique<VkQualityManager>(env, asset_manager, storage_path, asset_filename, api_info, flags, ConstructorTag{})
67 Если (instance_ == nullptr)
68   Возвращает kErrorInitializationFailure
70 Возвращает instance_->StartRecommendation()
```

<a id="sym-2106281"></a>

## vkquality::VkQualityManager::GetInstance

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 73 · function

```
VkQualityManager * vkquality::VkQualityManager::GetInstance()
```

AST · строки 73–76

```
74 Объявляет — std::lock_guard<std::mutex> lock(instance_mutex_);
75 Возвращает instance_.get()
```

<a id="sym-2106282"></a>

## vkquality::VkQualityManager::DestroyInstance

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 78 · function

```
void vkquality::VkQualityManager::DestroyInstance(JNIEnv *)
```

AST · строки 78–81

```
79 Объявляет — std::lock_guard<std::mutex> lock(instance_mutex_);
80 Вызывает instance_.reset()
```

<a id="sym-2106283"></a>

## vkquality::VkQualityManager::GetQualityRecommendation

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 83 · function

```
vkQualityRecommendation vkquality::VkQualityManager::GetQualityRecommendation()
```

AST · строки 83–89

```
84 Объявляет — VkQualityManager* mgr = VkQualityManager::GetInstance();
85 Если (mgr == nullptr)
86   Возвращает kRecommendationErrorNotInitialized
88 Возвращает mgr->quality_recommendation_
```

<a id="sym-2106284"></a>

## vkquality::VkQualityManager::VkQualityManager

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 91 · function

```
vkquality::VkQualityManager::VkQualityManager(JNIEnv * env,AAssetManager * asset_manager,const char * storage_path,const char * asset_filename,const vkqGraphicsAPIInfo * api_info,int32_t flags,ConstructorTag)
```

AST · строки 91–105

```
95 Инициализирует — :asset_manager_(asset_manager) ,env_(env) ,asset_filename_(asset_filename) ,storage_path_() ,api_info_(api_info) ,flags_(flags)
102 Если (storage_path != nullptr)
103   Записывает в storage_path_ значение storage_path
```

<a id="sym-2106285"></a>

## vkquality::VkQualityManager::GetStaticStringField

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 107 · function

```
std::string vkquality::VkQualityManager::GetStaticStringField(JNIEnv * env,jclass clz,const char * name)
```

AST · строки 107–128

```
109 Объявляет — jfieldID field_id = env->GetStaticFieldID(clz, name, "Ljava/lang/String;");
110 Если (env->ExceptionCheck())
111   Вызывает env->ExceptionClear()
112   Вызывает ALOGE("Failed to get string field %s", name)
113   Возвращает ""
116 Объявляет — auto jstr = reinterpret_cast<jstring>(env->GetStaticObjectField(clz, field_id));
117 Если (env->ExceptionCheck())
118   Вызывает env->ExceptionClear()
119   Вызывает ALOGE("Failed to get string %s", name)
120   Возвращает ""
122 Объявляет — auto cstr = env->GetStringUTFChars(jstr, nullptr);
123 Объявляет — auto length = env->GetStringUTFLength(jstr);
124 Объявляет — std::string ret_value(cstr, length);
125 Вызывает env->ReleaseStringUTFChars(jstr, cstr)
126 Вызывает env->DeleteLocalRef(jstr)
127 Возвращает ret_value
```

<a id="sym-2106286"></a>

## vkquality::VkQualityManager::InitDeviceInfo

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 130 · function

```
vkQualityInitResult vkquality::VkQualityManager::InitDeviceInfo(JNIEnv * env,DeviceInfo & device_info,const vkqGraphicsAPIInfo * api_info)
```

AST · строки 130–164

```
132 Объявляет — jclass build_class = env->FindClass(kAndroidBuildClass);
133 Если (env->ExceptionCheck())
134   Вызывает env->ExceptionClear()
135   Вызывает ALOGE("Failed to get Build class")
136   Возвращает kErrorInitializationFailure
139 Записывает в device_info.brand значение GetStaticStringField(env, build_class, kBrandField)
140 Если (device_info.brand.empty())
140   Возвращает kErrorInitializationFailure
142 Записывает в device_info.device значение GetStaticStringField(env, build_class, kDeviceField)
143 Если (device_info.device.empty())
143   Возвращает kErrorInitializationFailure
145 Записывает в device_info.api_level значение android_get_device_api_level()
147 Если (api_info != nullptr && api_info->gles_version_string != nullptr)
148   Записывает в device_info.gles_version значение api_info->gles_version_string
149 Иначе
150   Записывает в device_info.gles_version значение GLESUtil::GetGLESVersionString()
154 Если (device_info.api_level >= kMinSoCAPI)
155   Записывает в device_info.soc значение GetStaticStringField(env, build_class, kSoCField)
156   Если (device_info.soc.empty())
156     Возвращает kErrorInitializationFailure
159 Если (api_info != nullptr && api_info->vk_physical_device_properties != nullptr)
160   Возвращает VulkanUtil::CopyDeviceVulkanInfo(device_info, api_info->vk_physical_device_properties)
163 Возвращает VulkanUtil::GetDeviceVulkanInfo(device_info)
```

<a id="sym-2106287"></a>

## vkquality::VkQualityManager::LoadCache

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 166 · function

```
bool vkquality::VkQualityManager::LoadCache(const DeviceInfo & device_info)
```

AST · строки 166–192

```
167 Если (storage_path_.empty())
168   Возвращает false
170 Объявляет — bool loaded_cache = false;
171 Объявляет — size_t cache_size = 0;
172 Объявляет — void *cache_bytes = nullptr;
173 Объявляет — auto result = LoadFile(nullptr, storage_path_, kCacheFilename, cache_size, &cache_bytes);
174 Если (result == kSuccess && cache_bytes != nullptr)
175   Если (cache_size == sizeof(CacheFile))
176     Объявляет — const CacheFile &cache_file = *(reinterpret_cast<CacheFile *>(cache_bytes));
177     Если (cache_file.schema_version == kCacheSchemaVersion)
178       Если (cache_file.device_id == device_info.vk_device_id && cache_file.vendor_id == device_info.vk_vendor_id && cache_file.driver_version == device_info.vk_driver_version)
181         Записывает в cache_list_version_ значение cache_file.list_version
182         Записывает в cache_recommendation_ значение static_cast<vkQualityRecommendation>(cache_file.recommendation)
183         Записывает в loaded_cache значение true
188 Если (cache_bytes != nullptr)
189   Вызывает free(cache_bytes)
191 Возвращает loaded_cache
```

<a id="sym-2106288"></a>

## vkquality::VkQualityManager::SaveCache

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 194 · function

```
void vkquality::VkQualityManager::SaveCache(const DeviceInfo & device_info)
```

AST · строки 194–203

```
195 Объявляет — CacheFile cache_file {kCacheSchemaVersion, cache_list_version_, quality_recommendation_, device_info.vk_device_id, device_info.vk_vendor_id, device_info.vk_driver_version, 0, 0};
202 Вызывает SaveFile(storage_path_, kCacheFilename, sizeof(cache_file), &cache_file)
```

<a id="sym-2106289"></a>

## vkquality::VkQualityManager::LoadFile

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 205 · function

```
vkQualityInitResult vkquality::VkQualityManager::LoadFile(AAssetManager * asset_manager,const std::string & storage_path,const std::string & file_name,size_t & file_size,void ** file_bytes)
```

AST · строки 205–257

```
210 Если (!storage_path.empty())
211   Объявляет — std::string full_path = storage_path + "/" + file_name;
212   Объявляет — FILE *fp = fopen(full_path.c_str(), "rb");
213   Если (fp != nullptr)
214     Объявляет — struct stat fileStats{};
215     Объявляет — int statResult = fstat(fileno(fp), &fileStats);
216     Если (statResult == 0)
217       Записывает в file_size значение fileStats.st_size
219     Если (file_size == 0)
220       Вызывает fclose(fp)
221       Возвращает kErrorInvalidDataFile
223     Записывает в *file_bytes значение malloc(file_size + 1)
224     Если (*file_bytes == nullptr)
225       Вызывает fclose(fp)
226       Возвращает kErrorInitializationFailure
228     Вызывает fread((*file_bytes), file_size, 1, fp)
229     Вызывает fclose(fp)
234 Если (*file_bytes == nullptr && asset_manager != nullptr)
235   Объявляет — AAsset *json_asset = AAssetManager_open(asset_manager, file_name.c_str(), AASSET_MODE_STREAMING);
236   Если (json_asset != nullptr)
237     Записывает в file_size значение AAsset_getLength(json_asset)
238     Если (file_size == 0)
239       Вызывает AAsset_close(json_asset)
240       Возвращает kErrorInvalidDataFile
242     Записывает в *file_bytes значение malloc(file_size + 1)
243     Если ((*file_bytes) == nullptr)
244       Вызывает AAsset_close(json_asset)
245       Возвращает kErrorInitializationFailure
247     Вызывает AAsset_read(json_asset, (*file_bytes), file_size)
248     Вызывает AAsset_close(json_asset)
252 Если ((*file_bytes) == nullptr)
253   Возвращает kErrorMissingDataFile
256 Возвращает kSuccess
```

<a id="sym-2106290"></a>

## vkquality::VkQualityManager::SaveFile

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 259 · function

```
bool vkquality::VkQualityManager::SaveFile(const std::string & storage_path,const std::string & file_name,const size_t file_size,const void * file_bytes)
```

AST · строки 259–276

```
262 Если (storage_path.empty())
263   Возвращает false
266 Объявляет — std::string full_path = storage_path + "/" + file_name;
267 Объявляет — size_t count_written;
268 Объявляет — FILE *fp = fopen(full_path.c_str(), "wb");
269 Если (fp != nullptr)
270   Записывает в count_written значение fwrite(file_bytes, file_size, 1, fp)
271   Вызывает fclose(fp)
272 Иначе
273   Возвращает false
275 Возвращает ((count_written * file_size) == file_size)
```

<a id="sym-2106291"></a>

## vkquality::VkQualityManager::StartRecommendation

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.cpp, строка 278 · function

```
vkQualityInitResult vkquality::VkQualityManager::StartRecommendation()
```

AST · строки 278–356

```
279 Если (android_get_device_api_level() < __ANDROID_API_Q__)
281   Записывает в quality_recommendation_ значение kRecommendationGLESBecauseOldDevice
282   Возвращает kSuccess
285 Объявляет — DeviceInfo device_info;
286 Объявляет — vkQualityInitResult result = InitDeviceInfo(env_, device_info, api_info_);
287 Если (result != kSuccess)
288   Возвращает result
291 Если (device_info.vk_api_version < VulkanUtil::GetMinimumRecommendedVulkanVersion())
293   Записывает в quality_recommendation_ значение kRecommendationGLESBecauseOldDevice
294   Возвращает kSuccess
300 Объявляет — bool loaded_cache = LoadCache(device_info);
302 Если (asset_filename_.find(".vkq") != std::string::npos)
303   Объявляет — size_t vkq_size = 0;
304   Объявляет — void *vkq_bytes = nullptr;
305   Записывает в result значение LoadFile(asset_manager_, storage_path_, asset_filename_, vkq_size, &vkq_bytes)
306   Если (result == kSuccess)
307     Объявляет — const VkQualityPredictionFile::FileParseResult parse_result = prediction_file_.ParseFileData(vkq_bytes, vkq_size, VkQuality_getVersion());
309     Если (parse_result != VkQualityPredictionFile::kFileParseResult_Success)
310       Вызывает ALOGE("Parsing VkQuality data file failed for reason: %s", prediction_file_.GetParseErrorString().c_str())
312       Вызывает free(vkq_bytes)
313       Если (parse_result == VkQualityPredictionFile::kFileParseResult_Error_LibraryTooOldForFile)
314         Возвращает kErrorInvalidDataVersion
316       Возвращает kErrorInvalidDataFile
317     Иначе
318       Если (loaded_cache && cache_list_version_ == prediction_file_.GetListVersion())
319         Записывает в quality_recommendation_ значение cache_recommendation_
320       Иначе
321         Объявляет — VkQualityPredictionFile::FileMatchResult match_result = prediction_file_.FindDeviceMatch(device_info, flags_);
324         Выбор ветви — switch (match_result)
325           Ветка VkQualityPredictionFile::kFileMatch_ExactDevice
326           Ветка VkQualityPredictionFile::kFileMatch_BrandWildcard
327             Записывает в quality_recommendation_ значение kRecommendationVulkanBecauseDeviceMatch
328             Выходит из ближайшего цикла или switch — break;
329           Ветка VkQualityPredictionFile::kFileMatch_DeviceOldVersion
330             Записывает в quality_recommendation_ значение kRecommendationGLESBecauseOldDriver
331             Выходит из ближайшего цикла или switch — break;
332           Ветка VkQualityPredictionFile::kFileMatch_DriverAllow
333           Ветка VkQualityPredictionFile::kFileMatch_GpuAllow
334             Записывает в quality_recommendation_ значение kRecommendationVulkanBecausePredictionMatch
335             Выходит из ближайшего цикла или switch — break;
336           Ветка VkQualityPredictionFile::kFileMatch_DriverDeny
337           Ветка VkQualityPredictionFile::kFileMatch_GpuDeny
338             Записывает в quality_recommendation_ значение kRecommendationGLESBecausePredictionMatch
339             Выходит из ближайшего цикла или switch — break;
340           Ветка default
341             Записывает в quality_recommendation_ значение kRecommendationGLESBecauseNoDeviceMatch
344         Если (quality_recommendation_ == kRecommendationGLESBecauseNoDeviceMatch && device_info.api_level >= prediction_file_.GetFutureAndroidAPILevel())
346           Записывает в quality_recommendation_ значение kRecommendationVulkanBecauseFutureAndroid
348         Записывает в cache_list_version_ значение prediction_file_.GetListVersion()
349         Вызывает SaveCache(device_info)
355 Возвращает result
```

<a id="sym-2106292"></a>

## vkquality::VkQualityManager::VkQualityManager

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 50 · prototype

```
vkquality::VkQualityManager::VkQualityManager(JNIEnv * env,AAssetManager * asset_manager,const char * storage_path,const char * asset_filename,const vkqGraphicsAPIInfo * api_info,int32_t flags,ConstructorTag)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106284)

<a id="sym-2106293"></a>

## vkquality::VkQualityManager::~VkQualityManager

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 55 · prototype

```
vkquality::VkQualityManager::~VkQualityManager()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2106294"></a>

## vkquality::VkQualityManager::Init

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 57 · prototype

```
vkQualityInitResult vkquality::VkQualityManager::Init(JNIEnv * env,AAssetManager * asset_manager,const char * storage_path,const char * asset_filename,const vkqGraphicsAPIInfo * api_info,int32_t flags)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106280)

<a id="sym-2106295"></a>

## vkquality::VkQualityManager::DestroyInstance

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 63 · prototype

```
void vkquality::VkQualityManager::DestroyInstance(JNIEnv * env)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106282)

<a id="sym-2106296"></a>

## vkquality::VkQualityManager::GetQualityRecommendation

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 65 · prototype

```
vkQualityRecommendation vkquality::VkQualityManager::GetQualityRecommendation()
```

[Разбор связанной реализации](symbols-2107.md#sym-2106283)

<a id="sym-2106297"></a>

## vkquality::VkQualityManager::GetInstance

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 69 · prototype

```
VkQualityManager * vkquality::VkQualityManager::GetInstance()
```

[Разбор связанной реализации](symbols-2107.md#sym-2106281)

<a id="sym-2106298"></a>

## vkquality::VkQualityManager::GetStaticStringField

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 71 · prototype

```
std::string vkquality::VkQualityManager::GetStaticStringField(JNIEnv * env,jclass clz,const char * name)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106285)

<a id="sym-2106299"></a>

## vkquality::VkQualityManager::InitDeviceInfo

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 74 · prototype

```
vkQualityInitResult vkquality::VkQualityManager::InitDeviceInfo(JNIEnv * env,DeviceInfo & device_info,const vkqGraphicsAPIInfo * api_info)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106286)

<a id="sym-2106300"></a>

## vkquality::VkQualityManager::LoadCache

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 77 · prototype

```
bool vkquality::VkQualityManager::LoadCache(const DeviceInfo & device_info)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106287)

<a id="sym-2106301"></a>

## vkquality::VkQualityManager::SaveCache

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 79 · prototype

```
void vkquality::VkQualityManager::SaveCache(const DeviceInfo & device_info)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106288)

<a id="sym-2106302"></a>

## vkquality::VkQualityManager::LoadFile

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 81 · prototype

```
vkQualityInitResult vkquality::VkQualityManager::LoadFile(AAssetManager * asset_manager,const std::string & storage_path,const std::string & file_name,size_t & file_size,void ** file_bytes)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106289)

<a id="sym-2106303"></a>

## vkquality::VkQualityManager::SaveFile

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 86 · prototype

```
bool vkquality::VkQualityManager::SaveFile(const std::string & storage_path,const std::string & file_name,const size_t file_size,const void * file_bytes)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106290)

<a id="sym-2106304"></a>

## vkquality::VkQualityManager::StartRecommendation

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 90 · prototype

```
vkQualityInitResult vkquality::VkQualityManager::StartRecommendation()
```

[Разбор связанной реализации](symbols-2107.md#sym-2106291)

<a id="sym-2106305"></a>

## vkquality::VkQualityManager::GUARDED_BY

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_manager.h, строка 107 · prototype

```
std::unique_ptr<VkQualityManager> instance_ vkquality::VkQualityManager::GUARDED_BY(instance_mutex_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-2106306"></a>

## vkquality::VkQualityMatching::CountWildcards

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_matching.cpp, строка 25 · function

```
size_t vkquality::VkQualityMatching::CountWildcards(const char * str,size_t * string_length,size_t * offset_array)
```

AST · строки 25–37

```
27 Объявляет — size_t offset = 0;
28 Объявляет — size_t wildcard_count = 0;
29 Цикл с условием — while (str[offset] != '\0')
30   Если (str[offset] == '*' && wildcard_count < kMaxWildcards)
31     Записывает в offset_array[wildcard_count++] значение offset
33   Операция — ++offset
35 Записывает в *string_length значение offset
36 Возвращает wildcard_count
```

<a id="sym-2106307"></a>

## vkquality::VkQualityMatching::WildcardsMatch

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_matching.cpp, строка 39 · function

```
VkQualityMatching::StringMatchResult vkquality::VkQualityMatching::WildcardsMatch(const std::string_view & a,const std::string_view & b,const size_t wildcard_count,const size_t wildcard_length,const size_t * wildcard_offsets)
```

AST · строки 39–74

```
43 Объявляет — std::vector<char> temp_string;
44 Вызывает temp_string.reserve(wildcard_length + 1)
45 Объявляет — char *substring = temp_string.data();
47 Объявляет — size_t current_index = 0;
48 Объявляет — size_t substring_index = 0;
51 Если (b[current_index] != '*')
52   Цикл с условием — while(current_index < wildcard_length && b[current_index] != '*')
53     Записывает в substring[substring_index++] значение b[current_index++]
55   Записывает в substring[substring_index] значение '\0'
56   Если (strstr(a.data(), substring) != a.data())
57     Возвращает VkQualityMatching::kStringMatch_None
60 Объявляет — size_t finished_wildcards = 0;
61 Цикл с условием — while (finished_wildcards < wildcard_count)
62   Записывает в substring_index значение 0
63   Операция — ++current_index
64   Цикл с условием — while(current_index < wildcard_length && b[current_index] != '*')
65     Записывает в substring[substring_index++] значение b[current_index++]
67   Записывает в substring[substring_index] значение '\0'
68   Если (strstr(a.data(), substring) == nullptr)
69     Возвращает VkQualityMatching::kStringMatch_None
70   Операция — ++finished_wildcards
73 Возвращает VkQualityMatching::kStringMatch_Substring
```

<a id="sym-2106308"></a>

## vkquality::VkQualityMatching::StringMatches

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_matching.cpp, строка 76 · function

```
VkQualityMatching::StringMatchResult vkquality::VkQualityMatching::StringMatches(const std::string_view & a,const std::string_view & b)
```

AST · строки 76–118

```
78 Объявляет — const size_t a_length = a.length();
79 Объявляет — const size_t b_length = b.length();
80 Если (a_length == 0 || b_length == 0)
81   Возвращает kStringMatch_None
91 Объявляет — size_t wildcard_length = 0;
92 Объявляет — size_t wildcard_offsets[kMaxWildcards];
93 Объявляет — size_t wildcard_count = CountWildcards(b.data(), &wildcard_length, wildcard_offsets);
94 Если (wildcard_count > 1 || (wildcard_count == 1 && b[0] != '*'))
95   Возвращает WildcardsMatch(a, b, wildcard_count, wildcard_length, wildcard_offsets)
98 Если (b[0] == '^' && b_length > 1)
100   Объявляет — const char *compare = b.data() + 1;
101   Если (strstr(a.data(), compare) == a.data())
102     Возвращает kStringMatch_Substring_Start
104 Иначе
104   Если (b[0] == '*' && b_length > 1)
106     Объявляет — const char *compare = b.data() + 1;
107     Если (strstr(a.data(), compare) != nullptr)
108       Возвращает kStringMatch_Substring
110   Иначе
112     Если (a == b)
113       Возвращает kStringMatch_Exact
117 Возвращает kStringMatch_None
```

<a id="sym-2106309"></a>

## vkquality::VkQualityMatching::CheckDeviceMatch

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_matching.cpp, строка 120 · function

```
VkQualityPredictionFile::FileMatchResult vkquality::VkQualityMatching::CheckDeviceMatch(const DeviceInfo & device_info,const std::string_view & brand,const std::string_view & device,const uint32_t min_api,const uint32_t min_driver)
```

AST · строки 120–160

```
126 Объявляет — VkQualityPredictionFile::FileMatchResult result = VkQualityPredictionFile::kFileMatch_None;
127 Объявляет — bool version_too_old = false;
130 Если (brand.empty())
131   Возвращает VkQualityPredictionFile::kFileMatch_None
134 Если (min_api > 0 && device_info.api_level < min_api)
135   Записывает в version_too_old значение true
138 Если (min_driver > 0 && device_info.vk_driver_version < min_driver)
139   Записывает в version_too_old значение true
142 Если (device.empty())
143   Объявляет — std::string_view brand_view(device_info.brand);
144   Если (brand_view == brand && !version_too_old)
145     Возвращает VkQualityPredictionFile::kFileMatch_BrandWildcard
147 Иначе
148   Объявляет — std::string_view brand_view(device_info.brand);
149   Объявляет — std::string_view device_view(device_info.device);
150   Если (brand_view == brand && device_view == device)
151     Если (version_too_old)
152       Возвращает VkQualityPredictionFile::kFileMatch_DeviceOldVersion
153     Иначе
154       Возвращает VkQualityPredictionFile::kFileMatch_ExactDevice
159 Возвращает result
```

<a id="sym-2106310"></a>

## vkquality::VkQualityMatching::CheckGpuMatch

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_matching.cpp, строка 162 · function

```
VkQualityPredictionFile::FileMatchResult vkquality::VkQualityMatching::CheckGpuMatch(const DeviceInfo & device_info,const std::string_view & device,const uint32_t device_id,const uint32_t vendor_id,const uint32_t min_api,const uint32_t min_driver,const VkQualityPredictionFile::FileMatchResult match_result)
```

AST · строки 162–203

```
172 Если ((device_id == 0 || vendor_id == 0) && device.empty())
173   Возвращает VkQualityPredictionFile::kFileMatch_None
176 Если (match_result == VkQualityPredictionFile::kFileMatch_GpuAllow)
177   Если (min_driver > 0 && device_info.vk_driver_version < min_driver)
178     Возвращает VkQualityPredictionFile::kFileMatch_None
180   Если (min_api > 0 && device_info.api_level < min_api)
181     Возвращает VkQualityPredictionFile::kFileMatch_None
183 Иначе
184   Если (min_driver > 0 && device_info.vk_driver_version > min_driver)
185     Возвращает VkQualityPredictionFile::kFileMatch_None
187   Если (min_api > 0 && device_info.api_level > min_api)
188     Возвращает VkQualityPredictionFile::kFileMatch_None
192 Если (device_id == device_info.vk_device_id && vendor_id == device_info.vk_vendor_id)
194   Возвращает match_result
197 Если (VkQualityMatching::StringMatches(device_info.vk_device_name, device) != VkQualityMatching::kStringMatch_None)
199   Возвращает match_result
202 Возвращает VkQualityPredictionFile::kFileMatch_None
```

<a id="sym-2106311"></a>

## vkquality::VkQualityMatching::CountWildcards

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_matching.h, строка 34 · prototype

```
size_t vkquality::VkQualityMatching::CountWildcards(const char * str,size_t * string_length,size_t * offset_array)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106306)

<a id="sym-2106312"></a>

## vkquality::VkQualityMatching::WildcardsMatch

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_matching.h, строка 36 · prototype

```
StringMatchResult vkquality::VkQualityMatching::WildcardsMatch(const std::string_view & a,const std::string_view & b,const size_t wildcard_count,const size_t wildcard_length,const size_t * wildcard_offsets)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106307)

<a id="sym-2106313"></a>

## vkquality::VkQualityMatching::StringMatches

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_matching.h, строка 41 · prototype

```
StringMatchResult vkquality::VkQualityMatching::StringMatches(const std::string_view & a,const std::string_view & b)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106308)

<a id="sym-2106314"></a>

## vkquality::VkQualityMatching::CheckDeviceMatch

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_matching.h, строка 43 · prototype

```
VkQualityPredictionFile::FileMatchResult vkquality::VkQualityMatching::CheckDeviceMatch(const DeviceInfo & device_info,const std::string_view & brand,const std::string_view & device,const uint32_t min_api,const uint32_t min_driver)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106309)

<a id="sym-2106315"></a>

## vkquality::VkQualityMatching::CheckGpuMatch

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_matching.h, строка 50 · prototype

```
VkQualityPredictionFile::FileMatchResult vkquality::VkQualityMatching::CheckGpuMatch(const DeviceInfo & device_info,const std::string_view & device,const uint32_t device_id,const uint32_t vendor_id,const uint32_t min_api,const uint32_t min_driver,const VkQualityPredictionFile::FileMatchResult match_result)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106310)

<a id="sym-2106316"></a>

## vkquality::str_fmt

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 28 · function

```
const std::string vkquality::str_fmt(const char * const fmt_string,...)
```

AST · строки 28–40

```
29 Объявляет — va_list va_args;
30 Вызывает va_start(va_args, fmt_string)
31 Объявляет — va_list va_args_copy;
32 Вызывает va_copy(va_args_copy, va_args)
33 Объявляет — const int formatted_length = std::vsnprintf(NULL, 0, fmt_string, va_args_copy);
34 Вызывает va_end(va_args_copy)
36 Объявляет — std::vector<char> format_buffer(formatted_length + 1);
37 Вызывает std::vsnprintf(format_buffer.data(), format_buffer.size(), fmt_string, va_args)
38 Вызывает va_end(va_args)
39 Возвращает std::string(format_buffer.data(), formatted_length)
```

<a id="sym-2106317"></a>

## vkquality::CheckOffsetListValidity

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 42 · function

```
bool vkquality::CheckOffsetListValidity(const uint32_t * offset_list,const uint32_t offset_count,const size_t file_size)
```

AST · строки 42–51

```
44 Цикл — for (uint32_t i = 0; i < offset_count; ++i)
45   Объявляет — size_t offset = offset_list[i];
46   Если (offset >= file_size)
47     Возвращает false
50 Возвращает true
```

<a id="sym-2106318"></a>

## vkquality::VkQualityPredictionFile::VkQualityPredictionFile

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 53 · function

```
vkquality::VkQualityPredictionFile::VkQualityPredictionFile()
```

AST · строки 53–55

```
54 Записывает в file_parse_error_ значение "No error"
```

<a id="sym-2106319"></a>

## vkquality::VkQualityPredictionFile::~VkQualityPredictionFile

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 57 · function

```
vkquality::VkQualityPredictionFile::~VkQualityPredictionFile()
```

AST · строки 57–61

```
58 Если (file_header_ != nullptr)
59   Вызывает free(const_cast<VkQualityFileHeader *>(file_header_))
```

<a id="sym-2106320"></a>

## vkquality::VkQualityPredictionFile::ValidateFile

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 63 · function

```
VkQualityPredictionFile::FileParseResult vkquality::VkQualityPredictionFile::ValidateFile(void * file_data,const size_t file_size,const uint32_t library_version)
```

AST · строки 63–162

```
65 Объявляет — const VkQualityFileHeader *header = reinterpret_cast<const VkQualityFileHeader *>(file_data);
68 Если (file_size < sizeof(VkQualityFileHeader))
69   Записывает в file_parse_error_ значение str_fmt("File size (%d) smaller than header size: %d", (int)file_size, (int)sizeof(VkQualityFileHeader))
71   Возвращает kFileParseResult_Error_TooSmall
73 Если (header->file_identifier != kVkQuality_File_Identifier)
74   Записывает в file_parse_error_ значение "File identifier invalid"
75   Возвращает kFileParseResult_Error_InvalidIdentifier
77 Если (header->library_minimum_version > library_version)
78   Записывает в file_parse_error_ значение str_fmt("File minimum library version is %x, but library is %x", header->library_minimum_version, library_version)
80   Возвращает kFileParseResult_Error_LibraryTooOldForFile
83 Объявляет — const size_t device_list_size = header->device_list_count * sizeof(VkQualityDeviceAllowListEntry);
84 Объявляет — const size_t device_list_end = header->device_list_offset + device_list_size;
85 Если (device_list_end > file_size)
86   Записывает в file_parse_error_ значение "Invalid file: Device list overflows end of file"
87   Возвращает kFileParseResult_Error_DeviceListOverflow
90 Объявляет — const size_t driver_allow_list_size = header->driver_allow_count * sizeof(VkQualityDriverFingerprintEntry);
92 Объявляет — const size_t driver_allow_list_end = header->driver_allow_offset + driver_allow_list_size;
93 Если (driver_allow_list_end > file_size)
94   Записывает в file_parse_error_ значение "Invalid file: driver allow list overflows end of file"
95   Возвращает kFileParseResult_Error_DriverAllowOverflow
98 Объявляет — const size_t driver_deny_list_size = header->driver_deny_count * sizeof(VkQualityDriverFingerprintEntry);
100 Объявляет — const size_t driver_deny_list_end = header->driver_deny_offset + driver_deny_list_size;
101 Если (driver_deny_list_end > file_size)
102   Записывает в file_parse_error_ значение "Invalid file: driver deny list overflows end of file"
103   Возвращает kFileParseResult_Error_DriverDenyOverflow
106 Объявляет — const size_t gpu_allow_list_size = header->gpu_allow_predict_count * sizeof(VkQualityGpuPredictEntry);
108 Объявляет — const size_t gpu_allow_list_end = header->gpu_allow_predict_offset + gpu_allow_list_size;
109 Если (gpu_allow_list_end > file_size)
110   Записывает в file_parse_error_ значение "Invalid file: GPU allow list overflows end of file"
111   Возвращает kFileParseResult_Error_GpuAllowOverflow
114 Объявляет — const size_t gpu_deny_list_size = header->gpu_deny_predict_count * sizeof(VkQualityGpuPredictEntry);
116 Объявляет — const size_t gpu_deny_list_end = header->gpu_deny_predict_offset + gpu_deny_list_size;
117 Если (gpu_deny_list_end > file_size)
118   Записывает в file_parse_error_ значение "Invalid file: GPU deny list overflows end of file"
119   Возвращает kFileParseResult_Error_GpuDenyOverflow
122 Объявляет — const size_t soc_allow_list_size = header->soc_allow_count * sizeof(VkQualityDriverSoCEntry);
124 Объявляет — const size_t soc_allow_list_end = header->soc_allow_offset + soc_allow_list_size;
125 Если (soc_allow_list_end > file_size)
126   Записывает в file_parse_error_ значение "Invalid file: SoC allow list overflows end of file"
127   Возвращает kFileParseResult_Error_SoCAllowOverflow
130 Объявляет — const size_t soc_deny_list_size = header->soc_deny_count * sizeof(VkQualityDriverSoCEntry);
132 Объявляет — const size_t soc_deny_list_end = header->soc_deny_offset + soc_deny_list_size;
133 Если (soc_deny_list_end > file_size)
134   Записывает в file_parse_error_ значение "Invalid file: soc deny list overflows end of file"
135   Возвращает kFileParseResult_Error_SoCDenyOverflow
140 Объявляет — const size_t string_offset_list_size = header->string_table_count * sizeof(uint32_t);
141 Объявляет — const size_t string_offset_list_end = header->string_table_offset + string_offset_list_size;
142 Если (string_offset_list_end > file_size)
143   Записывает в file_parse_error_ значение "Invalid file: string table offset list overflows end of file"
144   Возвращает kFileParseResult_Error_StringOffsetOverflow
146 Объявляет — const uint8_t *file_start = reinterpret_cast<const uint8_t *>(file_data);
147 Объявляет — const uint32_t *string_offsets = reinterpret_cast<const uint32_t *>( (file_start + header->string_table_offset));
149 Если (!CheckOffsetListValidity(string_offsets, header->device_list_count, file_size))
150   Записывает в file_parse_error_ значение "Invalid file: String offset table entry overflows end of file"
151   Возвращает kFileParseResult_Error_StringOffsetOverflow
154 Объявляет — const size_t shortcut_offset_list_size = VkQualityPredictionFile::kShortcut_Offset_Count * sizeof(uint32_t);
155 Объявляет — const size_t shortcut_offset_list_end = header->device_list_shortcuts_offset + shortcut_offset_list_size;
156 Если (shortcut_offset_list_end > file_size)
157   Записывает в file_parse_error_ значение "Invalid file: shortcut offset list overflows end of file"
158   Возвращает kFileParseResult_Error_ShortcutOverflow
161 Возвращает kFileParseResult_Success
```

<a id="sym-2106321"></a>

## vkquality::VkQualityPredictionFile::ParseFileData

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 164 · function

```
VkQualityPredictionFile::FileParseResult vkquality::VkQualityPredictionFile::ParseFileData(void * file_data,const size_t file_size,const uint32_t library_version)
```

AST · строки 164–197

```
166 Объявляет — VkQualityPredictionFile::FileParseResult result = ValidateFile(file_data, file_size, library_version);
169 Если (result != kFileParseResult_Success)
170   Возвращает result
173 Записывает в total_file_size_ значение file_size
174 Записывает в file_header_ значение reinterpret_cast<const VkQualityFileHeader *>(file_data)
175 Объявляет — const uint8_t *file_start = reinterpret_cast<const uint8_t *>(file_data);
177 Записывает в string_offset_table_ значение reinterpret_cast<const uint32_t *>( (file_start + file_header_->string_table_offset))
179 Записывает в device_shortcut_table_ значение reinterpret_cast<const uint32_t *>( (file_start + file_header_->device_list_shortcuts_offset))
181 Записывает в device_table_ значение reinterpret_cast<const VkQualityDeviceAllowListEntry *>( (file_start + file_header_->device_list_offset))
183 Записывает в driver_allow_table_ значение reinterpret_cast<const VkQualityDriverFingerprintEntry *>( (file_start + file_header_->driver_allow_offset))
185 Записывает в driver_deny_table_ значение reinterpret_cast<const VkQualityDriverFingerprintEntry *>(( file_start + file_header_->driver_deny_offset))
187 Записывает в gpu_allow_table_ значение reinterpret_cast<const VkQualityGpuPredictEntry *>( (file_start + file_header_->gpu_allow_predict_offset))
189 Записывает в gpu_deny_table_ значение reinterpret_cast<const VkQualityGpuPredictEntry *>(( file_start + file_header_->gpu_deny_predict_offset))
191 Записывает в soc_allow_table_ значение reinterpret_cast<const VkQualityDriverSoCEntry *>( (file_start + file_header_->soc_allow_offset))
193 Записывает в soc_deny_table_ значение reinterpret_cast<const VkQualityDriverSoCEntry *>(( file_start + file_header_->soc_deny_offset))
196 Возвращает result
```

<a id="sym-2106322"></a>

## vkquality::VkQualityPredictionFile::FindDeviceMatch

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 199 · function

```
VkQualityPredictionFile::FileMatchResult vkquality::VkQualityPredictionFile::FindDeviceMatch(const DeviceInfo & device_info,const int32_t flags)
```

AST · строки 199–218

```
203 Объявляет — FileMatchResult result = kFileMatch_None;
204 Если ((flags & kInitFlagSkipFingerprintRecommendationCheck) == 0)
205   Записывает в result значение SearchDriverLists(device_info)
206   Если (result != kFileMatch_None)
207     Возвращает result
211 Записывает в result значение SearchDeviceList(device_info)
212 Если (result == kFileMatch_None)
214   Записывает в result значение SearchGpuLists(device_info)
217 Возвращает result
```

<a id="sym-2106323"></a>

## vkquality::VkQualityPredictionFile::SearchDeviceList

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 220 · function

```
VkQualityPredictionFile::FileMatchResult vkquality::VkQualityPredictionFile::SearchDeviceList(const DeviceInfo & device_info)
```

AST · строки 220–247

```
225 Объявляет — uint32_t letter_index = 26;
226 Объявляет — const char brand_first_letter = toupper(device_info.brand.c_str()[0]);
227 Если (brand_first_letter >= 'A' && brand_first_letter <= 'Z')
228   Записывает в letter_index значение brand_first_letter - 'A'
230 Объявляет — const uint32_t start_device_table_index = device_shortcut_table_[letter_index];
232 Цикл — for (uint32_t i = start_device_table_index; i < file_header_->device_list_count; ++i)
233   Объявляет — const char *brand_string = GetString(device_table_[i].brand_string_index);
234   Объявляет — const char *device_string = GetString(device_table_[i].device_string_index);
235   Объявляет — std::string_view brand_view(brand_string);
236   Объявляет — std::string_view device_view(device_string);
237   Объявляет — FileMatchResult result = VkQualityMatching::CheckDeviceMatch(device_info, brand_view, device_view, device_table_[i].min_api_version, device_table_[i].min_driver_version);
242   Если (result != kFileMatch_None)
243     Возвращает result
246 Возвращает kFileMatch_None
```

<a id="sym-2106324"></a>

## vkquality::VkQualityPredictionFile::SearchDriverLists

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 249 · function

```
VkQualityPredictionFile::FileMatchResult vkquality::VkQualityPredictionFile::SearchDriverLists(const DeviceInfo & device_info)
```

AST · строки 249–256

```
251 Объявляет — FileMatchResult result = SearchDriverList(device_info, kFileMatch_DriverAllow);
252 Если (result == kFileMatch_None)
253   Записывает в result значение SearchDriverList(device_info, kFileMatch_DriverDeny)
255 Возвращает result
```

<a id="sym-2106325"></a>

## vkquality::VkQualityPredictionFile::SearchDriverList

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 258 · function

```
VkQualityPredictionFile::FileMatchResult vkquality::VkQualityPredictionFile::SearchDriverList(const DeviceInfo & device_info,const FileMatchResult match_result)
```

AST · строки 258–306

```
260 Если (device_info.soc.empty())
263   Возвращает kFileMatch_None
270 Объявляет — uint32_t driver_count;
271 Объявляет — uint32_t soc_count;
272 Объявляет — const VkQualityDriverFingerprintEntry *driver_table;
273 Объявляет — const VkQualityDriverSoCEntry *soc_table;
274 Если (match_result == kFileMatch_DriverAllow)
275   Записывает в driver_count значение file_header_->driver_allow_count
276   Записывает в driver_table значение driver_allow_table_
277   Записывает в soc_count значение file_header_->soc_allow_count
278   Записывает в soc_table значение soc_allow_table_
279 Иначе
279   Если (match_result == kFileMatch_DriverDeny)
280     Записывает в driver_count значение file_header_->driver_deny_count
281     Записывает в driver_table значение driver_deny_table_
282     Записывает в soc_count значение file_header_->soc_deny_count
283     Записывает в soc_table значение soc_deny_table_
284   Иначе
285     Возвращает kFileMatch_None
288 Цикл — for (uint32_t soc_index = 0; soc_index < soc_count; ++soc_index)
289   Объявляет — const char *soc_string = GetString(soc_table[soc_index].soc_string_index);
290   Если (strcasecmp(soc_string, device_info.soc.c_str()) == 0)
291     Объявляет — const uint32_t fingerprint_offset = soc_table[soc_index].soc_fingerprint_offset;
292     Объявляет — const uint32_t fingerprint_count = soc_table[soc_index].soc_fingerprint_count;
293     Цикл — for (uint32_t driver_index = fingerprint_offset; driver_index < (fingerprint_offset + fingerprint_count); ++driver_index)
295       Объявляет — const char *fingerprint_string = GetString(driver_table[driver_index].driver_version_string_index);
297       Если (strcmp(fingerprint_string, device_info.gles_version.c_str()) == 0)
298         Возвращает match_result
301     Возвращает kFileMatch_None
305 Возвращает kFileMatch_None
```

<a id="sym-2106326"></a>

## vkquality::VkQualityPredictionFile::SearchGpuLists

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 308 · function

```
VkQualityPredictionFile::FileMatchResult vkquality::VkQualityPredictionFile::SearchGpuLists(const DeviceInfo & device_info)
```

AST · строки 308–316

```
311 Объявляет — FileMatchResult result = SearchGpuList(device_info, kFileMatch_GpuAllow);
312 Если (result == kFileMatch_None)
313   Записывает в result значение SearchGpuList(device_info, kFileMatch_GpuDeny)
315 Возвращает result
```

<a id="sym-2106327"></a>

## vkquality::VkQualityPredictionFile::SearchGpuList

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 318 · function

```
VkQualityPredictionFile::FileMatchResult vkquality::VkQualityPredictionFile::SearchGpuList(const DeviceInfo & device_info,const FileMatchResult match_result)
```

AST · строки 318–349

```
321 Объявляет — const VkQualityGpuPredictEntry *gpu_table;
322 Объявляет — uint32_t table_count;
323 Если (match_result == kFileMatch_GpuAllow)
324   Записывает в gpu_table значение gpu_allow_table_
325   Записывает в table_count значение file_header_->gpu_allow_predict_count
326 Иначе
326   Если (match_result == kFileMatch_GpuDeny)
327     Записывает в gpu_table значение gpu_deny_table_
328     Записывает в table_count значение file_header_->gpu_deny_predict_count
329   Иначе
330     Возвращает kFileMatch_None
333 Цикл — for (uint32_t i = 0; i < table_count; ++i)
334   Объявляет — const char *device_string = GetString(gpu_table[i].device_name_string_index);
335   Объявляет — std::string_view device_view(device_string);
336   Объявляет — FileMatchResult result = VkQualityMatching::CheckGpuMatch(device_info, device_string, gpu_table[i].device_id, gpu_table[i].vendor_id, gpu_table[i].min_api_version, gpu_table[i].min_driver_version, match_result);
343   Если (result == match_result)
344     Возвращает result
348 Возвращает kFileMatch_None
```

<a id="sym-2106328"></a>

## vkquality::VkQualityPredictionFile::GetString

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.cpp, строка 351 · function

```
const char * vkquality::VkQualityPredictionFile::GetString(const uint32_t string_index)
```

AST · строки 351–368

```
354 Если (string_index >= file_header_->string_table_count)
355   Возвращает &kNullString
357 Объявляет — uint32_t string_offset_start = string_offset_table_[string_index];
358 Если (string_offset_start > total_file_size_)
359   Возвращает &kNullString
361 Объявляет — const size_t max_possible_length = total_file_size_ - string_offset_start;
362 Объявляет — const char *string_base = reinterpret_cast<const char *>(file_header_) + string_offset_start;
363 Объявляет — const size_t string_length = strnlen(string_base, max_possible_length);
364 Если (string_length == max_possible_length)
365   Возвращает &kNullString
367 Возвращает string_base
```

<a id="sym-2106329"></a>

## vkquality::VkQualityPredictionFile::VkQualityPredictionFile

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 58 · prototype

```
vkquality::VkQualityPredictionFile::VkQualityPredictionFile()
```

[Разбор связанной реализации](symbols-2107.md#sym-2106318)

<a id="sym-2106330"></a>

## vkquality::VkQualityPredictionFile::~VkQualityPredictionFile

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 59 · prototype

```
vkquality::VkQualityPredictionFile::~VkQualityPredictionFile()
```

[Разбор связанной реализации](symbols-2107.md#sym-2106319)

<a id="sym-2106331"></a>

## vkquality::VkQualityPredictionFile::ParseFileData

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 61 · prototype

```
FileParseResult vkquality::VkQualityPredictionFile::ParseFileData(void * file_data,const size_t file_size,const uint32_t library_version)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106321)

<a id="sym-2106332"></a>

## vkquality::VkQualityPredictionFile::FindDeviceMatch

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 64 · prototype

```
FileMatchResult vkquality::VkQualityPredictionFile::FindDeviceMatch(const DeviceInfo & device_info,const int32_t flags)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106322)

<a id="sym-2106333"></a>

## vkquality::VkQualityPredictionFile::GetListVersion

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 66 · function

```
uint32_t vkquality::VkQualityPredictionFile::GetListVersion() const
```

AST · строки 66–66

```
66 Возвращает file_header_->list_version
```

<a id="sym-2106334"></a>

## vkquality::VkQualityPredictionFile::GetFutureAndroidAPILevel

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 68 · function

```
int32_t vkquality::VkQualityPredictionFile::GetFutureAndroidAPILevel() const
```

AST · строки 68–70

```
69 Возвращает file_header_->min_future_vulkan_recommendation_api
```

<a id="sym-2106335"></a>

## vkquality::VkQualityPredictionFile::GetParseErrorString

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 72 · function

```
const std::string & vkquality::VkQualityPredictionFile::GetParseErrorString() const
```

Границы Ctags · строки 72–72

```
72 Возвращает file_parse_error_
```

<a id="sym-2106336"></a>

## vkquality::VkQualityPredictionFile::GetString

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 75 · prototype

```
const char * vkquality::VkQualityPredictionFile::GetString(const uint32_t string_index)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106328)

<a id="sym-2106337"></a>

## vkquality::VkQualityPredictionFile::ValidateFile

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 77 · prototype

```
FileParseResult vkquality::VkQualityPredictionFile::ValidateFile(void * file_data,const size_t file_size,const uint32_t library_version)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106320)

<a id="sym-2106338"></a>

## vkquality::VkQualityPredictionFile::SearchDeviceList

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 80 · prototype

```
FileMatchResult vkquality::VkQualityPredictionFile::SearchDeviceList(const DeviceInfo & device_info)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106323)

<a id="sym-2106339"></a>

## vkquality::VkQualityPredictionFile::SearchDriverLists

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 81 · prototype

```
FileMatchResult vkquality::VkQualityPredictionFile::SearchDriverLists(const DeviceInfo & device_info)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106324)

<a id="sym-2106340"></a>

## vkquality::VkQualityPredictionFile::SearchDriverList

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 82 · prototype

```
FileMatchResult vkquality::VkQualityPredictionFile::SearchDriverList(const DeviceInfo & device_info,const FileMatchResult match_result)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106325)

<a id="sym-2106341"></a>

## vkquality::VkQualityPredictionFile::SearchGpuLists

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 84 · prototype

```
FileMatchResult vkquality::VkQualityPredictionFile::SearchGpuLists(const DeviceInfo & device_info)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106326)

<a id="sym-2106342"></a>

## vkquality::VkQualityPredictionFile::SearchGpuList

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_prediction_file.h, строка 85 · prototype

```
FileMatchResult vkquality::VkQualityPredictionFile::SearchGpuList(const DeviceInfo & device_info,const FileMatchResult match_result)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106327)

<a id="sym-2106343"></a>

## MemoryBuffer::MemoryBuffer

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 34 · prototype

```
MemoryBuffer::MemoryBuffer(const size_t buffer_size=kDefaultBufferSize,bool free_destruct=false)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106351)

<a id="sym-2106344"></a>

## MemoryBuffer::~MemoryBuffer

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 35 · prototype

```
MemoryBuffer::~MemoryBuffer()
```

[Разбор связанной реализации](symbols-2107.md#sym-2106352)

<a id="sym-2106345"></a>

## MemoryBuffer::GetPtr

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 36 · function

```
void * MemoryBuffer::GetPtr()
```

AST · строки 36–36

```
36 Возвращает buffer_
```

<a id="sym-2106346"></a>

## MemoryBuffer::GetUsedSize

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 37 · function

```
size_t MemoryBuffer::GetUsedSize()
```

AST · строки 37–37

```
37 Возвращает cursor_
```

<a id="sym-2106347"></a>

## MemoryBuffer::GetTotalSize

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 38 · function

```
size_t MemoryBuffer::GetTotalSize()
```

AST · строки 38–38

```
38 Возвращает size_
```

<a id="sym-2106348"></a>

## MemoryBuffer::Push

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 39 · prototype

```
size_t MemoryBuffer::Push(void * data,const size_t size)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106353)

<a id="sym-2106349"></a>

## MemoryBuffer::PushZero

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 40 · prototype

```
size_t MemoryBuffer::PushZero(const size_t size)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106354)

<a id="sym-2106350"></a>

## MemoryBuffer::PushString

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 41 · prototype

```
size_t MemoryBuffer::PushString(const char * str)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106355)

<a id="sym-2106351"></a>

## MemoryBuffer::MemoryBuffer

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 49 · function

```
MemoryBuffer::MemoryBuffer(const size_t buffer_size,bool free_destruct)
```

AST · строки 49–54

```
50 Записывает в buffer_ значение malloc(buffer_size)
51 Записывает в size_ значение buffer_size
52 Записывает в cursor_ значение 0
53 Записывает в free_on_destruct_ значение free_destruct
```

<a id="sym-2106352"></a>

## MemoryBuffer::~MemoryBuffer

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 56 · function

```
MemoryBuffer::~MemoryBuffer()
```

AST · строки 56–60

```
57 Если (buffer_ != nullptr && free_on_destruct_)
58   Вызывает free(buffer_)
```

<a id="sym-2106353"></a>

## MemoryBuffer::Push

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 62 · function

```
size_t MemoryBuffer::Push(void * data,const size_t size)
```

AST · строки 62–71

```
63 Объявляет — size_t old_cursor = cursor_;
64 Если (cursor_ + size <= size_)
65   Объявляет — uint8_t *base = static_cast<uint8_t *>(buffer_);
66   Обновляет base операцией += с cursor_
67   Вызывает memcpy(base, data, size)
68   Обновляет cursor_ операцией += с size
70 Возвращает old_cursor
```

<a id="sym-2106354"></a>

## MemoryBuffer::PushZero

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 73 · function

```
size_t MemoryBuffer::PushZero(const size_t size)
```

AST · строки 73–82

```
74 Объявляет — size_t old_cursor = cursor_;
75 Если (cursor_ + size <= size_)
76   Объявляет — uint8_t *base = static_cast<uint8_t *>(buffer_);
77   Обновляет base операцией += с cursor_
78   Вызывает memset(base, 0, size)
79   Обновляет cursor_ операцией += с size
81 Возвращает old_cursor
```

<a id="sym-2106355"></a>

## MemoryBuffer::PushString

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 84 · function

```
size_t MemoryBuffer::PushString(const char * string_input)
```

AST · строки 84–94

```
85 Объявляет — size_t old_cursor = cursor_;
86 Объявляет — size_t string_length = strlen(string_input) + 1;
87 Если (cursor_ + string_length <= size_)
88   Объявляет — uint8_t *base = static_cast<uint8_t *>(buffer_);
89   Обновляет base операцией += с cursor_
90   Вызывает memcpy(base, string_input, string_length)
91   Обновляет cursor_ операцией += с string_length
93 Возвращает old_cursor
```

<a id="sym-2106356"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 100 · function

```
TEST(MemoryBufferTests,Validity)
```

AST · строки 100–123

```
102 Объявляет — MemoryBuffer memory_buffer(256);
103 Вызывает EXPECT_EQ(memory_buffer.GetTotalSize(), 256)
104 Вызывает EXPECT_EQ(memory_buffer.GetUsedSize(), 0)
105 Объявляет — void* start = memory_buffer.GetPtr();
106 Вызывает EXPECT_NE(start, nullptr)
107 Объявляет — static constexpr uint32_t kTestBuffer1[4] = {0x12345678, 0x87654321, 0x0d0d0d0d, 0x11223344};
108 Вызывает EXPECT_EQ(memory_buffer.Push((void*)kTestBuffer1, sizeof(kTestBuffer1)), 0)
109 Вызывает EXPECT_EQ(memory_buffer.GetUsedSize(), 16)
110 Объявляет — void* too_big = malloc(512);
111 Вызывает EXPECT_EQ(memory_buffer.Push(too_big, 512), 16)
112 Вызывает EXPECT_EQ(memory_buffer.GetUsedSize(), 16)
113 Вызывает EXPECT_EQ(memory_buffer.PushZero(16), 16)
114 Вызывает EXPECT_EQ(memory_buffer.GetUsedSize(), 32)
115 Объявляет — const char *buffer_string_test = "Test String";
116 Вызывает EXPECT_EQ(memory_buffer.PushString(buffer_string_test), 32)
117 Вызывает EXPECT_EQ(memory_buffer.GetUsedSize(), 44)
118 Объявляет — size_t remaining_size = 256 - memory_buffer.GetUsedSize();
119 Вызывает EXPECT_EQ(memory_buffer.PushZero(remaining_size), 44)
120 Вызывает EXPECT_EQ(memory_buffer.GetUsedSize(), 256)
121 Вызывает EXPECT_EQ(memory_buffer.PushString(buffer_string_test), 256)
122 Вызывает free(too_big)
```

<a id="sym-2106357"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 277 · function

```
TEST(VkQualityTestNE,NotEmpty)
```

AST · строки 277–279

```
278 Вызывает EXPECT_NE(sizeof(VkQualityFileHeader), 0)
```

<a id="sym-2106358"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 283 · function

```
TEST(VkQualityTestValidity,Validity)
```

AST · строки 283–288

```
285 Объявляет — const size_t fh_size = sizeof(VkQualityFileHeader);
286 Вызывает EXPECT_EQ(fh_size, 88)
287 Вызывает EXPECT_NE(fh_size, 0)
```

<a id="sym-2106359"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 321 · function

```
TEST(VkQualityPartialStringMatchTest,Validity)
```

AST · строки 321–341

```
323 Объявляет — bool all_matched = true;
324 Цикл — for (size_t full_index = 0; full_index < kTestMatchPartialFullStringsCount; ++full_index)
325   Объявляет — bool found_partial_match = false;
326   Цикл — for (size_t sub_index = 0; sub_index < kTestMatchPartialSubStringsCount; ++sub_index)
327     Объявляет — VkQualityMatching::StringMatchResult result = VkQualityMatching::StringMatches(kTestMatchPartialFullStrings[full_index], kTestMatchPartialSubStrings[sub_index]);
330     Если (result == VkQualityMatching::kStringMatch_Substring || result == VkQualityMatching::kStringMatch_Substring_Start)
332       Записывает в found_partial_match значение true
333       Выходит из ближайшего цикла или switch — break;
336   Если (!found_partial_match)
337     Записывает в all_matched значение false
340 Вызывает EXPECT_EQ(all_matched, true)
```

<a id="sym-2106360"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 346 · function

```
TEST(VkQualityFileParseSizeCheck,Validity)
```

AST · строки 346–353

```
348 Объявляет — VkQualityPredictionFile file;
349 Объявляет — void *ptr = (void*)kTooSmallBuffer;
350 Объявляет — const auto result = file.ParseFileData(ptr, sizeof(kTooSmallBuffer), kValidVersion);
352 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_TooSmall)
```

<a id="sym-2106361"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 357 · function

```
TEST(VkQualityFileParseIdentifierCheck,Validity)
```

AST · строки 357–381

```
359 Объявляет — VkQualityFileHeader header { 0, kValidVersion, kValidVersion, 1, 36, 0, 0, 0, 0, 0, 0, 0, 0, 0 };
376 Объявляет — VkQualityPredictionFile file;
378 Объявляет — const auto result = file.ParseFileData(&header, sizeof(header), kValidVersion);
380 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_InvalidIdentifier)
```

<a id="sym-2106362"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 383 · function

```
TEST(VkQualityFileParseHeaderVersionCheck,Validity)
```

AST · строки 383–390

```
385 Объявляет — VkQualityPredictionFile file;
386 Объявляет — void *ptr = (void*)&kGoodHeaderTemplate;
387 Объявляет — const auto result = file.ParseFileData(ptr, sizeof(kGoodHeaderTemplate), kOldVersion);
389 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_LibraryTooOldForFile)
```

<a id="sym-2106363"></a>

## ConstructValidFile

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 395 · function

```
void ConstructValidFile(MemoryBuffer & memory_buffer)
```

AST · строки 395–478

```
396 Вызывает EXPECT_EQ(memory_buffer.GetTotalSize(), MemoryBuffer::kDefaultBufferSize)
397 Объявляет — void *zero_buffer = malloc(1024*1024);
398 Вызывает memset(zero_buffer, 0, 1024*1024)
400 Вызывает memory_buffer.Push((void*)&kGoodHeaderTemplate, sizeof(VkQualityFileHeader))
401 Вызывает EXPECT_EQ(memory_buffer.GetUsedSize(), sizeof(VkQualityFileHeader))
402 Объявляет — uint8_t *base = reinterpret_cast<uint8_t *>(memory_buffer.GetPtr());
403 Объявляет — VkQualityFileHeader *header = reinterpret_cast<VkQualityFileHeader*>(base);
404 Записывает в header->device_list_count значение kDefaultDeviceListCount
405 Записывает в header->driver_allow_count значение kDefaultFingerprintAllowListCount
406 Записывает в header->driver_deny_count значение kDefaultFingerprintDenyListCount
407 Записывает в header->gpu_allow_predict_count значение kDefaultGpuAllowCount
408 Записывает в header->gpu_deny_predict_count значение kDefaultGpuDenyCount
409 Записывает в header->soc_allow_count значение kDefaultSocAllowListCount
410 Записывает в header->soc_deny_count значение kDefaultSocDenyListCount
411 Записывает в header->string_table_count значение kTestStringTableCount
413 Записывает в header->device_list_shortcuts_offset значение 0x7FFFFFFF
414 Записывает в header->device_list_offset значение 0x7FFFFFFF
415 Записывает в header->driver_allow_offset значение 0x7FFFFFFF
416 Записывает в header->driver_deny_offset значение 0x7FFFFFFF
417 Записывает в header->gpu_allow_predict_offset значение 0x7FFFFFFF
418 Записывает в header->gpu_deny_predict_offset значение 0x7FFFFFFF
419 Записывает в header->soc_allow_offset значение 0x7FFFFFFF
420 Записывает в header->soc_deny_offset значение 0x7FFFFFFF
421 Записывает в header->string_table_offset значение 0x7FFFFFFF
423 Объявляет — size_t device_list_offset = PUSH_BUFFER(kDefaultDeviceList);
424 Записывает в header->device_list_offset значение static_cast<uint32_t>(device_list_offset)
425 Объявляет — size_t device_list_size = memory_buffer.GetUsedSize() - device_list_offset;
426 Вызывает EXPECT_EQ(device_list_size, header->device_list_count * sizeof(VkQualityDeviceAllowListEntry))
428 Объявляет — size_t driver_allow_list_offset = PUSH_BUFFER(kDefaultFingerprintAllowList);
429 Записывает в header->driver_allow_offset значение static_cast<uint32_t>(driver_allow_list_offset)
430 Объявляет — size_t driver_allow_list_size = memory_buffer.GetUsedSize() - driver_allow_list_offset;
431 Вызывает EXPECT_EQ(driver_allow_list_size, header->driver_allow_count * sizeof(VkQualityDriverFingerprintEntry))
434 Объявляет — size_t driver_deny_list_offset = PUSH_BUFFER(kDefaultFingerprintDenyList);
435 Записывает в header->driver_deny_offset значение static_cast<uint32_t>(driver_deny_list_offset)
436 Объявляет — size_t driver_deny_list_size = memory_buffer.GetUsedSize() - driver_deny_list_offset;
437 Вызывает EXPECT_EQ(driver_deny_list_size, header->driver_deny_count * sizeof(VkQualityDriverFingerprintEntry))
440 Объявляет — size_t gpu_allow_offset = PUSH_BUFFER(kDefaultGpuAllowList);
441 Записывает в header->gpu_allow_predict_offset значение static_cast<uint32_t>(gpu_allow_offset)
442 Объявляет — size_t allow_list_size = memory_buffer.GetUsedSize() - gpu_allow_offset;
443 Вызывает EXPECT_EQ(allow_list_size, header->gpu_allow_predict_count * sizeof(VkQualityGpuPredictEntry))
445 Объявляет — size_t gpu_deny_offset = PUSH_BUFFER(kDefaultGpuDenyList);
446 Записывает в header->gpu_deny_predict_offset значение static_cast<uint32_t>(gpu_deny_offset)
447 Объявляет — size_t deny_list_size = memory_buffer.GetUsedSize() - gpu_deny_offset;
448 Вызывает EXPECT_EQ(deny_list_size, header->gpu_deny_predict_count * sizeof(VkQualityGpuPredictEntry))
450 Объявляет — size_t soc_allow_list_offset = PUSH_BUFFER(kDefaultSocAllowList);
451 Записывает в header->soc_allow_offset значение static_cast<uint32_t>(soc_allow_list_offset)
452 Объявляет — size_t soc_allow_list_size = memory_buffer.GetUsedSize() - soc_allow_list_offset;
453 Вызывает EXPECT_EQ(soc_allow_list_size, header->soc_allow_count * sizeof(VkQualityDriverSoCEntry))
456 Объявляет — size_t soc_deny_list_offset = PUSH_BUFFER(kDefaultSocDenyList);
457 Записывает в header->soc_deny_offset значение static_cast<uint32_t>(soc_deny_list_offset)
458 Объявляет — size_t soc_deny_list_size = memory_buffer.GetUsedSize() - soc_deny_list_offset;
459 Вызывает EXPECT_EQ(soc_deny_list_size, header->soc_deny_count * sizeof(VkQualityDriverSoCEntry))
462 Объявляет — const size_t string_offset_size = sizeof(uint32_t) * header->string_table_count;
463 Объявляет — const size_t strings_offset = PUSH_ZERO(string_offset_size);
464 Записывает в header->string_table_offset значение static_cast<uint32_t>(strings_offset)
465 Объявляет — uint32_t *string_offsets = reinterpret_cast<uint32_t *>(base + strings_offset);
466 Цикл — for (uint32_t i = 0; i < header->string_table_count; ++i)
467   Объявляет — const char *test_string = kTestStrings[i];
468   Объявляет — const size_t string_offset = PUSH_STRING(test_string);
469   Записывает в string_offsets[i] значение string_offset
473 Объявляет — const size_t zero_shortcut_size = sizeof(uint32_t) * VkQualityPredictionFile::kShortcut_Offset_Count;
474 Объявляет — const size_t shortcut_offset = PUSH_ZERO(zero_shortcut_size);
475 Записывает в header->device_list_shortcuts_offset значение static_cast<uint32_t>(shortcut_offset)
477 Вызывает free(zero_buffer)
```

<a id="sym-2106364"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 480 · function

```
TEST(VkQualityFileParseHeaderValid,Validity)
```

AST · строки 480–491

```
482 Объявляет — MemoryBuffer memory_buffer;
483 Вызывает ConstructValidFile(memory_buffer)
485 Объявляет — VkQualityPredictionFile file;
486 Объявляет — const auto result = file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion);
488 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Success)
```

<a id="sym-2106365"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 494 · function

```
TEST(VkQualityFileParseHeaderOffsetCounts,Validity)
```

AST · строки 494–562

```
496 Объявляет — MemoryBuffer memory_buffer;
497 Вызывает ConstructValidFile(memory_buffer)
499 Объявляет — uint8_t *base = reinterpret_cast<uint8_t *>(memory_buffer.GetPtr());
500 Объявляет — VkQualityFileHeader *header = reinterpret_cast<VkQualityFileHeader*>(base);
502 Объявляет — VkQualityPredictionFile file;
505 Объявляет — uint32_t old_count;
507 Записывает в old_count значение header->device_list_count
508 Записывает в header->device_list_count значение 0x7FFFFFFF
509 Объявляет — auto result = file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion);
511 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_DeviceListOverflow)
512 Записывает в header->device_list_count значение old_count
514 Записывает в old_count значение header->driver_allow_count
515 Записывает в header->driver_allow_count значение 0x7FFFFFFF
516 Записывает в result значение file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion)
518 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_DriverAllowOverflow)
519 Записывает в header->driver_allow_count значение old_count
521 Записывает в old_count значение header->driver_deny_count
522 Записывает в header->driver_deny_count значение 0x7FFFFFFF
523 Записывает в result значение file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion)
525 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_DriverDenyOverflow)
526 Записывает в header->driver_deny_count значение old_count
528 Записывает в old_count значение header->gpu_allow_predict_count
529 Записывает в header->gpu_allow_predict_count значение 0x7FFFFFFF
530 Записывает в result значение file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion)
532 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_GpuAllowOverflow)
533 Записывает в header->gpu_allow_predict_count значение old_count
535 Записывает в old_count значение header->gpu_deny_predict_count
536 Записывает в header->gpu_deny_predict_count значение 0x7FFFFFFF
537 Записывает в result значение file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion)
539 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_GpuDenyOverflow)
540 Записывает в header->gpu_deny_predict_count значение old_count
542 Записывает в old_count значение header->soc_allow_count
543 Записывает в header->soc_allow_count значение 0x7FFFFFFF
544 Записывает в result значение file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion)
546 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_SoCAllowOverflow)
547 Записывает в header->soc_allow_count значение old_count
549 Записывает в old_count значение header->soc_deny_count
550 Записывает в header->soc_deny_count значение 0x7FFFFFFF
551 Записывает в result значение file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion)
553 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_SoCDenyOverflow)
554 Записывает в header->soc_deny_count значение old_count
556 Записывает в old_count значение header->string_table_count
557 Записывает в header->string_table_count значение 0x7FFFFFFF
558 Записывает в result значение file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion)
560 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_StringOffsetOverflow)
561 Записывает в header->string_table_count значение old_count
```

<a id="sym-2106366"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 565 · function

```
TEST(VkQualityFileParseHeaderOffsetTables,Validity)
```

AST · строки 565–585

```
567 Объявляет — MemoryBuffer memory_buffer;
568 Вызывает ConstructValidFile(memory_buffer)
570 Объявляет — uint8_t *base = reinterpret_cast<uint8_t *>(memory_buffer.GetPtr());
571 Объявляет — VkQualityFileHeader *header = reinterpret_cast<VkQualityFileHeader*>(base);
573 Объявляет — VkQualityPredictionFile file;
576 Объявляет — uint32_t old_offset;
578 Объявляет — uint32_t *string_offsets = reinterpret_cast<uint32_t *>((base + header->string_table_offset));
579 Записывает в old_offset значение *string_offsets
580 Записывает в *string_offsets значение 0x7FFFFFFF
581 Объявляет — auto result = file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion);
583 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileParseResult_Error_StringOffsetOverflow)
584 Записывает в *string_offsets значение old_offset
```

<a id="sym-2106367"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 587 · function

```
TEST(VkQualityStringComparison,Validity)
```

AST · строки 587–614

```
589 Объявляет — std::string start = "Match Me A";
591 Объявляет — std::string exact_b = "Not a match";
592 Объявляет — std::string exact_c = "Match Me A";
593 Объявляет — std::string exact_d = "match me a";
594 Объявляет — auto result = VkQualityMatching::StringMatches(start, exact_b);
595 Вызывает EXPECT_EQ(result, VkQualityMatching::kStringMatch_None)
596 Записывает в result значение VkQualityMatching::StringMatches(start, exact_c)
597 Вызывает EXPECT_EQ(result, VkQualityMatching::kStringMatch_Exact)
598 Записывает в result значение VkQualityMatching::StringMatches(start, exact_d)
599 Вызывает EXPECT_EQ(result, VkQualityMatching::kStringMatch_None)
601 Объявляет — std::string start_a = "^ Me A";
602 Объявляет — std::string start_b = "^Match Me";
603 Записывает в result значение VkQualityMatching::StringMatches(start, start_a)
604 Вызывает EXPECT_EQ(result, VkQualityMatching::kStringMatch_None)
605 Записывает в result значение VkQualityMatching::StringMatches(start, start_b)
606 Вызывает EXPECT_EQ(result, VkQualityMatching::kStringMatch_Substring_Start)
608 Объявляет — std::string subs_a = "*Be A";
609 Объявляет — std::string subs_b = "* Me ";
610 Записывает в result значение VkQualityMatching::StringMatches(start, subs_a)
611 Вызывает EXPECT_EQ(result, VkQualityMatching::kStringMatch_None)
612 Записывает в result значение VkQualityMatching::StringMatches(start, subs_b)
613 Вызывает EXPECT_EQ(result, VkQualityMatching::kStringMatch_Substring)
```

<a id="sym-2106368"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 616 · function

```
TEST(VkQualityDeviceMatchTests,Validity)
```

AST · строки 616–693

```
618 Объявляет — DeviceInfo device_info { "moogle", "nixel 5", "genericsoc", "mobilegpu a8", "genericfingerprint", 30, VK_API_VERSION_1_1, 0x3330000, 0x10000, 0x4440000 };
631 Объявляет — auto result = VkQualityMatching::CheckDeviceMatch(device_info, "meowphone", "kibbleplus", 0, 0);
633 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
634 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "nixel 6", 0, 0)
636 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
637 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "voogle", "nixel 5", 0, 0)
639 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
641 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "nixel 5", 0, 0)
643 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_ExactDevice)
644 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "nixel 5", device_info.api_level, 0)
646 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_ExactDevice)
647 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "nixel 5", 0, device_info.vk_driver_version)
649 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_ExactDevice)
650 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "nixel 5", device_info.api_level, device_info.vk_driver_version)
653 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_ExactDevice)
655 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "nixel 5", device_info.api_level + 1, 0)
658 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_DeviceOldVersion)
659 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "nixel 5", 0, device_info.vk_driver_version + 1)
662 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_DeviceOldVersion)
663 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "nixel 5", device_info.api_level + 1, device_info.vk_driver_version + 1)
666 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_DeviceOldVersion)
668 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "", 0, 0)
670 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_BrandWildcard)
671 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "", device_info.api_level, 0)
673 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_BrandWildcard)
674 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "", 0, device_info.vk_driver_version)
676 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_BrandWildcard)
677 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "", device_info.api_level, device_info.vk_driver_version)
680 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_BrandWildcard)
682 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "", device_info.api_level + 1, 0)
684 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
685 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "", 0, device_info.vk_driver_version + 1)
687 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
688 Записывает в result значение VkQualityMatching::CheckDeviceMatch(device_info, "moogle", "", device_info.api_level + 1, device_info.vk_driver_version + 1)
691 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
```

<a id="sym-2106369"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 695 · function

```
TEST(VkQualityGpuTests,Validity)
```

AST · строки 695–836

```
697 Объявляет — DeviceInfo device_info { "moogle", "nixel 5", "genericdoc", "mobilegpu a8", "genericfingerprint", 30, VK_API_VERSION_1_1, 0x3330000, 0x10000, 0x4440000 };
710 Объявляет — auto result = VkQualityMatching::CheckGpuMatch(device_info, "desktopgpu", 0x123, 0x456, 0, 0, VkQualityPredictionFile::kFileMatch_GpuAllow);
717 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
719 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "desktopgpu", 0, 0, 0, 0, VkQualityPredictionFile::kFileMatch_GpuAllow)
726 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
728 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "", 0x123, 0x456, 0, 0, VkQualityPredictionFile::kFileMatch_GpuAllow)
735 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
737 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "mobilegpu a8", 0, 0, 0, 0, VkQualityPredictionFile::kFileMatch_GpuAllow)
744 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_GpuAllow)
746 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "^mobilegpu a8", 0, 0, 0, 0, VkQualityPredictionFile::kFileMatch_GpuAllow)
753 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_GpuAllow)
755 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "mobilegpu a8", 0, 0, device_info.api_level, device_info.vk_driver_version, VkQualityPredictionFile::kFileMatch_GpuAllow)
762 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_GpuAllow)
764 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "mobilegpu a8", 0, 0, device_info.api_level + 1, device_info.vk_driver_version, VkQualityPredictionFile::kFileMatch_GpuAllow)
771 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
773 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "mobilegpu a8", 0, 0, device_info.api_level, device_info.vk_driver_version + 1, VkQualityPredictionFile::kFileMatch_GpuAllow)
780 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
782 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "mobilegpu a8", 0, 0, device_info.api_level + 1, device_info.vk_driver_version + 1, VkQualityPredictionFile::kFileMatch_GpuAllow)
789 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
791 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "", device_info.vk_device_id, device_info.vk_vendor_id, 0, 0, VkQualityPredictionFile::kFileMatch_GpuAllow)
798 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_GpuAllow)
800 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "", device_info.vk_device_id, device_info.vk_vendor_id, device_info.api_level, device_info.vk_driver_version, VkQualityPredictionFile::kFileMatch_GpuAllow)
807 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_GpuAllow)
809 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "", device_info.vk_device_id, device_info.vk_vendor_id, device_info.api_level + 1, device_info.vk_driver_version, VkQualityPredictionFile::kFileMatch_GpuAllow)
816 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
818 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "", device_info.vk_device_id, device_info.vk_vendor_id, device_info.api_level, device_info.vk_driver_version + 1, VkQualityPredictionFile::kFileMatch_GpuAllow)
825 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
827 Записывает в result значение VkQualityMatching::CheckGpuMatch(device_info, "", device_info.vk_device_id, device_info.vk_vendor_id, device_info.api_level + 1, device_info.vk_driver_version + 1, VkQualityPredictionFile::kFileMatch_GpuAllow)
834 Вызывает EXPECT_EQ(result, VkQualityPredictionFile::kFileMatch_None)
```

<a id="sym-2106370"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 838 · function

```
TEST(VkQualityRecommendationTests,Validity)
```

AST · строки 838–938

```
840 Объявляет — DeviceInfo device_info { "google", "pixel3.14", "genericsoc", "gGPU", "genericfingerprint", kDefaultMinAndroidApi, VK_API_VERSION_1_3, 0x111, kFakeGpuVendor_Google_MinDriverVersion, kFakeGpuVendorId_Google };
853 Объявляет — MemoryBuffer memory_buffer;
854 Вызывает ConstructValidFile(memory_buffer)
856 Объявляет — VkQualityPredictionFile file;
857 Объявляет — const auto parse_result = file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion);
859 Вызывает EXPECT_EQ(parse_result, VkQualityPredictionFile::kFileParseResult_Success)
861 Объявляет — auto recommendation = file.FindDeviceMatch(device_info, 0);
862 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_ExactDevice)
864 Обновляет device_info.vk_driver_version операцией -= с 1
865 Записывает в recommendation значение file.FindDeviceMatch(device_info, 0)
866 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_DeviceOldVersion)
868 Записывает в device_info.vk_driver_version значение kFakeGpuVendor_Google_MinDriverVersion
869 Обновляет device_info.api_level операцией -= с 1
870 Записывает в recommendation значение file.FindDeviceMatch(device_info, 0)
871 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_DeviceOldVersion)
874 Объявляет — DeviceInfo device_info_brand { "google", "", "genericsoc", "gGPU", "genericfingerprint", kDefaultMinAndroidApi + 1, VK_API_VERSION_1_3, 0x111, kFakeGpuVendor_Google_MinDriverVersion, kFakeGpuVendorId_Google };
886 Записывает в recommendation значение file.FindDeviceMatch(device_info_brand, 0)
887 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_BrandWildcard)
890 Объявляет — DeviceInfo device_info_gpu_allow { "fakebrand", "fakefone", "genericsoc", "9dfx doovoo 500", "genericfingerprint", kDefaultMinAndroidApi, VK_API_VERSION_1_3, 0x333, kFakeGpuVendor_9dfx_MinDriverVersion, kFakeGpuVendorId_9dfx };
902 Записывает в recommendation значение file.FindDeviceMatch(device_info_gpu_allow, 0)
903 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_GpuAllow)
905 Обновляет device_info_gpu_allow.vk_driver_version операцией -= с 1
906 Записывает в recommendation значение file.FindDeviceMatch(device_info_gpu_allow, 0)
907 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_None)
909 Записывает в device_info_gpu_allow.vk_driver_version значение kFakeGpuVendor_Google_MinDriverVersion
910 Обновляет device_info_gpu_allow.api_level операцией -= с 1
911 Записывает в recommendation значение file.FindDeviceMatch(device_info_gpu_allow, 0)
912 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_None)
915 Объявляет — DeviceInfo device_info_gpu_deny { "notrealbrand", "notrealfone", "genericsoc", "zmistake XL", "genericfingerprint", kDefaultMinAndroidApi, VK_API_VERSION_1_3, 0x222, kFakeGpuVendor_ZMistake_MinDriverVersion, kFakeGpuVendorId_ZMistake };
927 Записывает в recommendation значение file.FindDeviceMatch(device_info_gpu_deny, 0)
928 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_GpuDeny)
930 Обновляет device_info_gpu_deny.vk_driver_version операцией += с 1
931 Записывает в recommendation значение file.FindDeviceMatch(device_info_gpu_deny, 0)
932 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_None)
934 Записывает в device_info_gpu_deny.vk_driver_version значение kFakeGpuVendor_Google_MinDriverVersion
935 Обновляет device_info_gpu_deny.api_level операцией += с 1
936 Записывает в recommendation значение file.FindDeviceMatch(device_info_gpu_deny, 0)
937 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_None)
```

<a id="sym-2106371"></a>

## TEST

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vkquality_tests.cpp, строка 940 · function

```
TEST(VkQualityFingerprintTests,Validity)
```

AST · строки 940–986

```
941 Объявляет — MemoryBuffer memory_buffer;
942 Вызывает ConstructValidFile(memory_buffer)
944 Объявляет — VkQualityPredictionFile file;
945 Объявляет — const auto parse_result = file.ParseFileData(memory_buffer.GetPtr(), memory_buffer.GetUsedSize(), kValidVersion);
947 Вызывает EXPECT_EQ(parse_result, VkQualityPredictionFile::kFileParseResult_Success)
950 Объявляет — DeviceInfo fingerprint_allow { "google", "pixel3.14", "zzSoC456", "gGPU", "zzzFingerprintCGood", kDefaultMinAndroidApi, VK_API_VERSION_1_3, 0x111, kFakeGpuVendor_Google_MinDriverVersion, kFakeGpuVendorId_Google };
964 Объявляет — auto recommendation = file.FindDeviceMatch(fingerprint_allow, kInitFlagSkipFingerprintRecommendationCheck);
966 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_ExactDevice)
967 Записывает в recommendation значение file.FindDeviceMatch(fingerprint_allow,0)
968 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_DriverAllow)
971 Объявляет — DeviceInfo fingerprint_deny { "google", "pixel3.14", "zzSoC123", "gGPU", "zzzFingerprintABad", kDefaultMinAndroidApi, VK_API_VERSION_1_3, 0x111, kFakeGpuVendor_Google_MinDriverVersion, kFakeGpuVendorId_Google };
983 Записывает в recommendation значение file.FindDeviceMatch(fingerprint_deny,0)
984 Вызывает EXPECT_EQ(recommendation, VkQualityPredictionFile::kFileMatch_DriverDeny)
```

<a id="sym-2106372"></a>

## vkquality::VulkanUtil::GetVulkanApiVersionForApiLevel

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vulkan_util.cpp, строка 26 · function

```
uint32_t vkquality::VulkanUtil::GetVulkanApiVersionForApiLevel(const int device_api_level)
```

AST · строки 26–33

```
27 Если (device_api_level >= kMinimum_vk13_api_level)
28   Возвращает VK_API_VERSION_1_3
29 Иначе
29   Если (device_api_level >= kMinimum_vk11_api_level)
30     Возвращает VK_API_VERSION_1_1
32 Возвращает VK_API_VERSION_1_0
```

<a id="sym-2106373"></a>

## vkquality::VulkanUtil::CopyDeviceVulkanInfo

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vulkan_util.cpp, строка 35 · function

```
vkQualityInitResult vkquality::VulkanUtil::CopyDeviceVulkanInfo(DeviceInfo & device_info,void * vk_physical_device_properties)
```

AST · строки 35–49

```
37 Если (vk_physical_device_properties == nullptr)
38   Возвращает kErrorNoVulkan
40 Объявляет — const VkPhysicalDeviceProperties &device_properties = *(reinterpret_cast<const VkPhysicalDeviceProperties *>( vk_physical_device_properties));
43 Записывает в device_info.vk_api_version значение device_properties.apiVersion
44 Записывает в device_info.vk_driver_version значение device_properties.driverVersion
45 Записывает в device_info.vk_device_id значение device_properties.deviceID
46 Записывает в device_info.vk_vendor_id значение device_properties.vendorID
47 Записывает в device_info.vk_device_name значение device_properties.deviceName
48 Возвращает kSuccess
```

<a id="sym-2106374"></a>

## vkquality::VulkanUtil::GetDeviceVulkanInfo

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vulkan_util.cpp, строка 51 · function

```
vkQualityInitResult vkquality::VulkanUtil::GetDeviceVulkanInfo(DeviceInfo & device_info)
```

AST · строки 51–159

```
52 Объявляет — void *lib_vulkan = dlopen("libvulkan.so", RTLD_NOW | RTLD_LOCAL);
53 Если (lib_vulkan == nullptr)
54   Возвращает kErrorNoVulkan
57 Объявляет — auto vkCreateInstance = reinterpret_cast<PFN_vkCreateInstance>( dlsym(lib_vulkan, "vkCreateInstance"));
59 Если (vkCreateInstance == nullptr)
60   Вызывает dlclose(lib_vulkan)
61   Возвращает kErrorNoVulkan
63 Объявляет — auto vkDestroyInstance = reinterpret_cast<PFN_vkDestroyInstance>( dlsym(lib_vulkan, "vkDestroyInstance"));
65 Если (vkDestroyInstance == nullptr)
66   Вызывает dlclose(lib_vulkan)
67   Возвращает kErrorNoVulkan
69 Объявляет — auto vkEnumeratePhysicalDevices = reinterpret_cast<PFN_vkEnumeratePhysicalDevices>( dlsym(lib_vulkan, "vkEnumeratePhysicalDevices"));
72 Если (vkEnumeratePhysicalDevices == nullptr)
73   Вызывает dlclose(lib_vulkan)
74   Возвращает kErrorNoVulkan
76 Объявляет — auto vkGetPhysicalDeviceQueueFamilyProperties = reinterpret_cast<PFN_vkGetPhysicalDeviceQueueFamilyProperties>( dlsym(lib_vulkan, "vkGetPhysicalDeviceQueueFamilyProperties"));
79 Если (vkGetPhysicalDeviceQueueFamilyProperties == nullptr)
80   Вызывает dlclose(lib_vulkan)
81   Возвращает kErrorNoVulkan
83 Объявляет — auto vkGetPhysicalDeviceProperties = reinterpret_cast<PFN_vkGetPhysicalDeviceProperties>( dlsym(lib_vulkan, "vkGetPhysicalDeviceProperties"));
86 Если (vkGetPhysicalDeviceProperties == nullptr)
87   Вызывает dlclose(lib_vulkan)
88   Возвращает kErrorNoVulkan
91 Объявляет — VkApplicationInfo app_info{};
92 Записывает в app_info.sType значение VK_STRUCTURE_TYPE_APPLICATION_INFO
93 Записывает в app_info.pApplicationName значение "vkQuality"
94 Записывает в app_info.applicationVersion значение VK_MAKE_VERSION(1, 0, 0)
95 Записывает в app_info.pEngineName значение "AGDK"
96 Записывает в app_info.engineVersion значение VK_MAKE_VERSION(1, 0, 0)
97 Записывает в app_info.apiVersion значение VulkanUtil::GetVulkanApiVersionForApiLevel(device_info.api_level)
99 Объявляет — VkInstanceCreateInfo create_info{};
100 Записывает в create_info.sType значение VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO
101 Записывает в create_info.pApplicationInfo значение &app_info
102 Записывает в create_info.enabledExtensionCount значение 0
103 Записывает в create_info.ppEnabledExtensionNames значение nullptr
104 Записывает в create_info.pApplicationInfo значение &app_info
105 Записывает в create_info.enabledLayerCount значение 0
106 Записывает в create_info.ppEnabledLayerNames значение nullptr
107 Записывает в create_info.pNext значение nullptr
109 Объявляет — VkInstance vk_instance;
110 Объявляет — VkResult result = vkCreateInstance(&create_info, nullptr, &vk_instance);
111 Если (result != VK_SUCCESS)
112   Вызывает dlclose(lib_vulkan)
113   Возвращает kErrorNoVulkan
116 Объявляет — uint32_t device_count = 0;
117 Записывает в result значение vkEnumeratePhysicalDevices(vk_instance, &device_count, nullptr)
118 Если (result != VK_SUCCESS || device_count == 0)
119   Вызывает vkDestroyInstance(vk_instance, nullptr)
120   Вызывает dlclose(lib_vulkan)
121   Возвращает kErrorNoVulkan
123 Объявляет — std::vector<VkPhysicalDevice> physical_devices(device_count);
124 Вызывает vkEnumeratePhysicalDevices(vk_instance, &device_count, physical_devices.data())
126 Объявляет — bool found_graphics_device = false;
127 Перебор — for (VkPhysicalDevice physical_device : physical_devices)
128   Объявляет — uint32_t queue_family_count = 0;
129   Вызывает vkGetPhysicalDeviceQueueFamilyProperties(physical_device, &queue_family_count, nullptr)
131   Объявляет — std::vector<VkQueueFamilyProperties> queue_families(queue_family_count);
132   Вызывает vkGetPhysicalDeviceQueueFamilyProperties(physical_device, &queue_family_count, queue_families.data())
135   Перебор — for (const auto &queue_family : queue_families)
136     Если (queue_family.queueFlags & VK_QUEUE_GRAPHICS_BIT)
137       Записывает в found_graphics_device значение true
138       Выходит из ближайшего цикла или switch — break;
141   Если (found_graphics_device)
142     Объявляет — VkPhysicalDeviceProperties device_properties{};
143     Вызывает vkGetPhysicalDeviceProperties(physical_device, &device_properties)
144     Записывает в device_info.vk_api_version значение device_properties.apiVersion
145     Записывает в device_info.vk_driver_version значение device_properties.driverVersion
146     Записывает в device_info.vk_device_id значение device_properties.deviceID
147     Записывает в device_info.vk_vendor_id значение device_properties.vendorID
148     Записывает в device_info.vk_device_name значение device_properties.deviceName
149     Выходит из ближайшего цикла или switch — break;
152 Вызывает vkDestroyInstance(vk_instance, nullptr)
154 Вызывает dlclose(lib_vulkan)
155 Если (!found_graphics_device)
156   Возвращает kErrorNoVulkan
158 Возвращает kSuccess
```

<a id="sym-2106375"></a>

## vkquality::VulkanUtil::GetFutureApiLevelRecommendation

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vulkan_util.cpp, строка 161 · function

```
int vkquality::VulkanUtil::GetFutureApiLevelRecommendation()
```

AST · строки 161–163

```
162 Возвращает kMinimum_vk_always_api_level
```

<a id="sym-2106376"></a>

## vkquality::VulkanUtil::GetMinimumRecommendedVulkanVersion

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vulkan_util.cpp, строка 165 · function

```
uint32_t vkquality::VulkanUtil::GetMinimumRecommendedVulkanVersion()
```

AST · строки 165–167

```
166 Возвращает VK_API_VERSION_1_1
```

<a id="sym-2106377"></a>

## vkquality::VulkanUtil::CopyDeviceVulkanInfo

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vulkan_util.h, строка 26 · prototype

```
vkQualityInitResult vkquality::VulkanUtil::CopyDeviceVulkanInfo(DeviceInfo & device_info,void * vk_physical_device_properties)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106373)

<a id="sym-2106378"></a>

## vkquality::VulkanUtil::GetDeviceVulkanInfo

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vulkan_util.h, строка 28 · prototype

```
vkQualityInitResult vkquality::VulkanUtil::GetDeviceVulkanInfo(DeviceInfo & device_info)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106374)

<a id="sym-2106379"></a>

## vkquality::VulkanUtil::GetMinimumRecommendedVulkanVersion

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vulkan_util.h, строка 29 · prototype

```
uint32_t vkquality::VulkanUtil::GetMinimumRecommendedVulkanVersion()
```

[Разбор связанной реализации](symbols-2107.md#sym-2106376)

<a id="sym-2106380"></a>

## vkquality::VulkanUtil::GetVulkanApiVersionForApiLevel

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vulkan_util.h, строка 30 · prototype

```
uint32_t vkquality::VulkanUtil::GetVulkanApiVersionForApiLevel(const int device_api_level)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106372)

<a id="sym-2106381"></a>

## vkquality::VulkanUtil::GetFutureApiLevelRecommendation

Source/ThirdParty/vkquality/vkq_library/vkquality/src/main/cpp/vulkan_util.h, строка 31 · prototype

```
int vkquality::VulkanUtil::GetFutureApiLevelRecommendation()
```

[Разбор связанной реализации](symbols-2107.md#sym-2106375)

<a id="sym-2106382"></a>

## bench_hash

Source/ThirdParty/xxhash/tests/bench/benchHash.h, строка 56 · prototype

```
double bench_hash(BMK_benchFn_t hashfn,BMK_benchMode benchMode,size_t size,BMK_sizeMode sizeMode,unsigned total_time_ms,unsigned iter_time_ms)
```

Комментарий исходника

```
bench_hash():
Returns speed expressed as nb hashes per second.
total_time_ms: time spent benchmarking the hash function with given parameters
iter_time_ms: time spent for one round. If multiple rounds are run,
              bench_hash() will report the speed of best round.
```

<a id="sym-2106383"></a>

## BMK_benchFunction

Source/ThirdParty/xxhash/tests/bench/benchfn.h, строка 110 · prototype

```
BMK_runOutcome_t BMK_benchFunction(BMK_benchParams_t params,unsigned nbLoops)
```

Комментарий исходника

```
BMK_benchFunction() :
This function benchmarks benchFn and initFn, providing a result.

params : see description of BMK_benchParams_t above.
nbLoops: defines number of times benchFn is run over the full set of blocks.
         Minimum value is 1. A 0 is interpreted as a 1.

@return: can express either an error or a successful result.
         Use BMK_isSuccessful_runOutcome() to check if benchmark was successful.
         If yes, extract the result with BMK_extract_runTime(),
         it will contain :
             .sumOfReturn : the sum of all return values of benchFn through all of blocks
             .nanoSecPerRun : time per run of benchFn + (time for initFn / nbLoops)
         .sumOfReturn is generally intended for functions which return a # of bytes written into dstBuffer,
             in which case, this value will be the total amount of bytes written into dstBuffer.

blockResults : when provided (!= NULL), and when benchmark is successful,
               params.blockResults contains all return values of `benchFn` over all blocks.
               when provided (!= NULL), and when benchmark failed,
               params.blockResults contains return values of `benchFn` over all blocks preceding and including the failed block.
```

<a id="sym-2106384"></a>

## BMK_isSuccessful_runOutcome

Source/ThirdParty/xxhash/tests/bench/benchfn.h, строка 115 · prototype

```
int BMK_isSuccessful_runOutcome(BMK_runOutcome_t outcome)
```

Комментарий исходника

```
check first if the benchmark was successful or not
```

<a id="sym-2106385"></a>

## BMK_extract_runTime

Source/ThirdParty/xxhash/tests/bench/benchfn.h, строка 121 · prototype

```
BMK_runTime_t BMK_extract_runTime(BMK_runOutcome_t outcome)
```

Комментарий исходника

```
If the benchmark was successful, extract the result.
note : this function will abort() program execution if benchmark failed !
       always check if benchmark was successful first !
```

<a id="sym-2106386"></a>

## BMK_extract_errorResult

Source/ThirdParty/xxhash/tests/bench/benchfn.h, строка 129 · prototype

```
size_t BMK_extract_errorResult(BMK_runOutcome_t outcome)
```

Комментарий исходника

```
when benchmark failed, it means one invocation of `benchFn` failed.
The failure was detected by `errorFn`, operating on return values of `benchFn`.
Returns the faulty return value.
note : this function will abort() program execution if benchmark did not failed.
       always check if benchmark failed first !
```

<a id="sym-2106387"></a>

## BMK_benchTimedFn

Source/ThirdParty/xxhash/tests/bench/benchfn.h, строка 146 · prototype

```
BMK_runOutcome_t BMK_benchTimedFn(BMK_timedFnState_t * timedFnState,BMK_benchParams_t params)
```

Комментарий исходника

```
BMK_benchTimedFn() :
Similar to BMK_benchFunction(), most arguments being identical.
Automatically determines `nbLoops` so that each result is regularly produced at interval of about run_ms.
Note : minimum `nbLoops` is 1, therefore a run may last more than run_ms, and possibly even more than total_ms.
Usage - initialize timedFnState, select benchmark duration (total_ms) and each measurement duration (run_ms)
        call BMK_benchTimedFn() repetitively, each measurement is supposed to last about run_ms
        Check if total time budget is spent or exceeded, using BMK_isCompleted_TimedFn()
```

<a id="sym-2106388"></a>

## BMK_isCompleted_TimedFn

Source/ThirdParty/xxhash/tests/bench/benchfn.h, строка 151 · prototype

```
int BMK_isCompleted_TimedFn(const BMK_timedFnState_t * timedFnState)
```

Комментарий исходника

```
Tells if duration of all benchmark runs has exceeded total_ms
```

<a id="sym-2106389"></a>

## BMK_createTimedFnState

Source/ThirdParty/xxhash/tests/bench/benchfn.h, строка 158 · prototype

```
BMK_timedFnState_t * BMK_createTimedFnState(unsigned total_ms,unsigned run_ms)
```

Комментарий исходника

```
BMK_createTimedFnState() and BMK_resetTimedFnState() :
Create/Set BMK_timedFnState_t for next benchmark session,
which shall last a minimum of total_ms milliseconds,
producing intermediate results, paced at interval of (approximately) run_ms.
```

<a id="sym-2106390"></a>

## BMK_resetTimedFnState

Source/ThirdParty/xxhash/tests/bench/benchfn.h, строка 159 · prototype

```
void BMK_resetTimedFnState(BMK_timedFnState_t * timedFnState,unsigned total_ms,unsigned run_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106391"></a>

## BMK_freeTimedFnState

Source/ThirdParty/xxhash/tests/bench/benchfn.h, строка 160 · prototype

```
void BMK_freeTimedFnState(BMK_timedFnState_t * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106392"></a>

## BMK_initStatic_timedFnState

Source/ThirdParty/xxhash/tests/bench/benchfn.h, строка 176 · prototype

```
BMK_timedFnState_t * BMK_initStatic_timedFnState(void * buffer,size_t size,unsigned total_ms,unsigned run_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106393"></a>

## bench_largeInput

Source/ThirdParty/xxhash/tests/bench/bhDisplay.h, строка 47 · prototype

```
void bench_largeInput(Bench_Entry const * hashDescTable,int nbHashes,int sizeLogMin,int sizeLogMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106394"></a>

## bench_throughput_smallInputs

Source/ThirdParty/xxhash/tests/bench/bhDisplay.h, строка 49 · prototype

```
void bench_throughput_smallInputs(Bench_Entry const * hashDescTable,int nbHashes,size_t sizeMin,size_t sizeMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106395"></a>

## bench_throughput_randomInputLength

Source/ThirdParty/xxhash/tests/bench/bhDisplay.h, строка 50 · prototype

```
void bench_throughput_randomInputLength(Bench_Entry const * hashDescTable,int nbHashes,size_t sizeMin,size_t sizeMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106396"></a>

## bench_latency_smallInputs

Source/ThirdParty/xxhash/tests/bench/bhDisplay.h, строка 52 · prototype

```
void bench_latency_smallInputs(Bench_Entry const * hashDescTable,int nbHashes,size_t sizeMin,size_t sizeMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106397"></a>

## bench_latency_randomInputLength

Source/ThirdParty/xxhash/tests/bench/bhDisplay.h, строка 53 · prototype

```
void bench_latency_randomInputLength(Bench_Entry const * hashDescTable,int nbHashes,size_t sizeMin,size_t sizeMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106398"></a>

## XXH32_wrapper

Source/ThirdParty/xxhash/tests/bench/hashes.h, строка 69 · function

```
size_t XXH32_wrapper(const void * src,size_t srcSize,void * dst,size_t dstCapacity,void * customPayload)
```

AST · строки 69–73

```
71 Операция — (void)dst
71 Операция — (void)dstCapacity
71 Операция — (void)customPayload
72 Возвращает (size_t) XXH32(src, srcSize, 0)
```

<a id="sym-2106399"></a>

## XXH64_wrapper

Source/ThirdParty/xxhash/tests/bench/hashes.h, строка 76 · function

```
size_t XXH64_wrapper(const void * src,size_t srcSize,void * dst,size_t dstCapacity,void * customPayload)
```

AST · строки 76–80

```
78 Операция — (void)dst
78 Операция — (void)dstCapacity
78 Операция — (void)customPayload
79 Возвращает (size_t) XXH64(src, srcSize, 0)
```

<a id="sym-2106400"></a>

## xxh3_wrapper

Source/ThirdParty/xxhash/tests/bench/hashes.h, строка 83 · function

```
size_t xxh3_wrapper(const void * src,size_t srcSize,void * dst,size_t dstCapacity,void * customPayload)
```

AST · строки 83–87

```
85 Операция — (void)dst
85 Операция — (void)dstCapacity
85 Операция — (void)customPayload
86 Возвращает (size_t) XXH3_64bits(src, srcSize)
```

<a id="sym-2106401"></a>

## XXH128_wrapper

Source/ThirdParty/xxhash/tests/bench/hashes.h, строка 90 · function

```
size_t XXH128_wrapper(const void * src,size_t srcSize,void * dst,size_t dstCapacity,void * customPayload)
```

AST · строки 90–94

```
92 Операция — (void)dst
92 Операция — (void)dstCapacity
92 Операция — (void)customPayload
93 Возвращает (size_t) XXH3_128bits(src, srcSize).low64
```

<a id="sym-2106402"></a>

## UTIL_getTime

Source/ThirdParty/xxhash/tests/bench/timefn.h, строка 74 · prototype

```
UTIL_time_t UTIL_getTime(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106403"></a>

## UTIL_getSpanTimeMicro

Source/ThirdParty/xxhash/tests/bench/timefn.h, строка 75 · prototype

```
PTime UTIL_getSpanTimeMicro(UTIL_time_t clockStart,UTIL_time_t clockEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106404"></a>

## UTIL_getSpanTimeNano

Source/ThirdParty/xxhash/tests/bench/timefn.h, строка 76 · prototype

```
PTime UTIL_getSpanTimeNano(UTIL_time_t clockStart,UTIL_time_t clockEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106405"></a>

## UTIL_clockSpanMicro

Source/ThirdParty/xxhash/tests/bench/timefn.h, строка 79 · prototype

```
PTime UTIL_clockSpanMicro(UTIL_time_t clockStart)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106406"></a>

## UTIL_clockSpanNano

Source/ThirdParty/xxhash/tests/bench/timefn.h, строка 80 · prototype

```
PTime UTIL_clockSpanNano(UTIL_time_t clockStart)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106407"></a>

## UTIL_waitForNextTick

Source/ThirdParty/xxhash/tests/bench/timefn.h, строка 82 · prototype

```
void UTIL_waitForNextTick(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106408"></a>

## badsum32

Source/ThirdParty/xxhash/tests/collisions/allcodecs/dummy.h, строка 38 · prototype

```
unsigned badsum32(const void * input,size_t len,unsigned seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106409"></a>

## uniHash32

Source/ThirdParty/xxhash/tests/collisions/hashes.h, строка 43 · function

```
UniHash uniHash32(uint64_t v32)
```

AST · строки 43–47

```
44 Объявляет — UniHash unih;
45 Записывает в unih.h64 значение v32
46 Возвращает unih
```

<a id="sym-2106410"></a>

## uniHash64

Source/ThirdParty/xxhash/tests/collisions/hashes.h, строка 49 · function

```
UniHash uniHash64(uint64_t v64)
```

AST · строки 49–53

```
50 Объявляет — UniHash unih;
51 Записывает в unih.h64 значение v64
52 Возвращает unih
```

<a id="sym-2106411"></a>

## uniHash128

Source/ThirdParty/xxhash/tests/collisions/hashes.h, строка 55 · function

```
UniHash uniHash128(XXH128_hash_t v128)
```

AST · строки 55–59

```
56 Объявляет — UniHash unih;
57 Записывает в unih.h128 значение v128
58 Возвращает unih
```

<a id="sym-2106412"></a>

## XXH3_wrapper

Source/ThirdParty/xxhash/tests/collisions/hashes.h, строка 64 · function

```
UniHash XXH3_wrapper(const void * data,size_t size)
```

AST · строки 64–67

```
66 Возвращает uniHash64( XXH3_64bits(data, size) )
```

<a id="sym-2106413"></a>

## XXH128_wrapper

Source/ThirdParty/xxhash/tests/collisions/hashes.h, строка 69 · function

```
UniHash XXH128_wrapper(const void * data,size_t size)
```

AST · строки 69–72

```
71 Возвращает uniHash128( XXH3_128bits(data, size) )
```

<a id="sym-2106414"></a>

## XXH128l_wrapper

Source/ThirdParty/xxhash/tests/collisions/hashes.h, строка 74 · function

```
UniHash XXH128l_wrapper(const void * data,size_t size)
```

AST · строки 74–77

```
76 Возвращает uniHash64( XXH3_128bits(data, size).low64 )
```

<a id="sym-2106415"></a>

## XXH128h_wrapper

Source/ThirdParty/xxhash/tests/collisions/hashes.h, строка 79 · function

```
UniHash XXH128h_wrapper(const void * data,size_t size)
```

AST · строки 79–82

```
81 Возвращает uniHash64( XXH3_128bits(data, size).high64 )
```

<a id="sym-2106416"></a>

## XXH64_wrapper

Source/ThirdParty/xxhash/tests/collisions/hashes.h, строка 84 · function

```
UniHash XXH64_wrapper(const void * data,size_t size)
```

AST · строки 84–87

```
86 Возвращает uniHash64 ( XXH64(data, size, 0) )
```

<a id="sym-2106417"></a>

## XXH32_wrapper

Source/ThirdParty/xxhash/tests/collisions/hashes.h, строка 89 · function

```
UniHash XXH32_wrapper(const void * data,size_t size)
```

AST · строки 89–92

```
91 Возвращает uniHash32( XXH32(data, size, 0) )
```

<a id="sym-2106418"></a>

## badsum32_wrapper

Source/ThirdParty/xxhash/tests/collisions/hashes.h, строка 98 · function

```
UniHash badsum32_wrapper(const void * data,size_t size)
```

AST · строки 98–101

```
100 Возвращает uniHash32( badsum32(data, size, 0) )
```

<a id="sym-2106419"></a>

## POOL_create

Source/ThirdParty/xxhash/tests/collisions/pool.h, строка 29 · prototype

```
POOL_ctx * POOL_create(size_t numThreads,size_t queueSize)
```

Комментарий исходника

```
! POOL_create() :
 Create a thread pool with at most `numThreads` threads.
`numThreads` must be at least 1.
 The maximum number of queued jobs before blocking is `queueSize`.
@return : POOL_ctx pointer on success, else NULL.
```

<a id="sym-2106420"></a>

## POOL_free

Source/ThirdParty/xxhash/tests/collisions/pool.h, строка 34 · prototype

```
void POOL_free(POOL_ctx * ctx)
```

Комментарий исходника

```
! POOL_free() :
 Free a thread pool returned by POOL_create().
```

<a id="sym-2106421"></a>

## POOL_resize

Source/ThirdParty/xxhash/tests/collisions/pool.h, строка 45 · prototype

```
int POOL_resize(POOL_ctx * ctx,size_t numThreads)
```

Комментарий исходника

```
! POOL_resize() :
 Expands or shrinks pool's number of threads.
 This is more efficient than releasing + creating a new context,
 since it tries to preserve and re-use existing threads.
`numThreads` must be at least 1.
@return : 0 when resize was successful,
          !0 (typically 1) if there is an error.
   note : only numThreads can be resized, queueSize remains unchanged.
```

<a id="sym-2106422"></a>

## POOL_sizeof

Source/ThirdParty/xxhash/tests/collisions/pool.h, строка 51 · prototype

```
size_t POOL_sizeof(POOL_ctx * ctx)
```

Комментарий исходника

```
! POOL_sizeof() :
@return threadpool memory usage
 note : compatible with NULL (returns 0 in this case)
```

<a id="sym-2106423"></a>

## POOL_add

Source/ThirdParty/xxhash/tests/collisions/pool.h, строка 64 · prototype

```
void POOL_add(POOL_ctx * ctx,POOL_function function,void * opaque)
```

Комментарий исходника

```
! POOL_add() :
 Add the job `function(opaque)` to the thread pool. `ctx` must be valid.
 Possibly blocks until there is room in the queue.
 Note : The function may be executed asynchronously,
        therefore, `opaque` must live until function has been completed.
```

<a id="sym-2106424"></a>

## POOL_tryAdd

Source/ThirdParty/xxhash/tests/collisions/pool.h, строка 72 · prototype

```
int POOL_tryAdd(POOL_ctx * ctx,POOL_function function,void * opaque)
```

Комментарий исходника

```
! POOL_tryAdd() :
 Add the job `function(opaque)` to thread pool _if_ a worker is available.
 Returns immediately even if not (does not block).
@return : 1 if successful, 0 if not.
```

<a id="sym-2106425"></a>

## ZSTD_pthread_create

Source/ThirdParty/xxhash/tests/collisions/threading.h, строка 69 · prototype

```
int ZSTD_pthread_create(ZSTD_pthread_t * thread,const void * unused,void * (* start_routine)(void *),void * arg)
```

[Одноимённые определения макроса](macros.md#macro-2057)

<a id="sym-2106426"></a>

## ZSTD_pthread_join

Source/ThirdParty/xxhash/tests/collisions/threading.h, строка 72 · prototype

```
int ZSTD_pthread_join(ZSTD_pthread_t thread,void ** value_ptr)
```

[Одноимённые определения макроса](macros.md#macro-2058)

<a id="sym-2106427"></a>

## XXH3_64bits_dispatch

Source/ThirdParty/xxhash/xxh_x86dispatch.h, строка 44 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_dispatch(const void * input,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106428"></a>

## XXH3_64bits_withSeed_dispatch

Source/ThirdParty/xxhash/xxh_x86dispatch.h, строка 45 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_withSeed_dispatch(const void * input,size_t len,XXH64_hash_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106429"></a>

## XXH3_64bits_withSecret_dispatch

Source/ThirdParty/xxhash/xxh_x86dispatch.h, строка 46 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_withSecret_dispatch(const void * input,size_t len,const void * secret,size_t secretLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106430"></a>

## XXH3_64bits_update_dispatch

Source/ThirdParty/xxhash/xxh_x86dispatch.h, строка 47 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_update_dispatch(XXH3_state_t * state,const void * input,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106431"></a>

## XXH3_128bits_dispatch

Source/ThirdParty/xxhash/xxh_x86dispatch.h, строка 49 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_dispatch(const void * input,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106432"></a>

## XXH3_128bits_withSeed_dispatch

Source/ThirdParty/xxhash/xxh_x86dispatch.h, строка 50 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_withSeed_dispatch(const void * input,size_t len,XXH64_hash_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106433"></a>

## XXH3_128bits_withSecret_dispatch

Source/ThirdParty/xxhash/xxh_x86dispatch.h, строка 51 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_withSecret_dispatch(const void * input,size_t len,const void * secret,size_t secretLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106434"></a>

## XXH3_128bits_update_dispatch

Source/ThirdParty/xxhash/xxh_x86dispatch.h, строка 52 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_update_dispatch(XXH3_state_t * state,const void * input,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106435"></a>

## XXH_versionNumber

Source/ThirdParty/xxhash/xxhash.h, строка 255 · prototype

```
XXH_PUBLIC_API unsigned XXH_versionNumber(void)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106492)

<a id="sym-2106436"></a>

## XXH32

Source/ThirdParty/xxhash/xxhash.h, строка 297 · prototype

```
XXH_PUBLIC_API XXH32_hash_t XXH32(const void * input,size_t length,XXH32_hash_t seed)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106497)

Комментарий исходника

```
!
XXH32():
 Calculate the 32-bit hash of sequence "length" bytes stored at memory address "input".
 The memory between input & input+length must be valid (allocated and read-accessible).
 "seed" can be used to alter the result predictably.
 Speed on Core 2 Duo @ 3 GHz (single thread, SMHasher benchmark): 5.4 GB/s

Note: XXH3 provides competitive speed for both 32-bit and 64-bit systems,
and offers true 64/128 bit hash results. It provides a superior level of
dispersion, and greatly reduces the risks of collisions.
```

<a id="sym-2106437"></a>

## XXH32_createState

Source/ThirdParty/xxhash/xxhash.h, строка 325 · prototype

```
XXH_PUBLIC_API XXH32_state_t * XXH32_createState(void)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106498)

<a id="sym-2106438"></a>

## XXH32_freeState

Source/ThirdParty/xxhash/xxhash.h, строка 326 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH32_freeState(XXH32_state_t * statePtr)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106499)

<a id="sym-2106439"></a>

## XXH32_copyState

Source/ThirdParty/xxhash/xxhash.h, строка 327 · prototype

```
XXH_PUBLIC_API void XXH32_copyState(XXH32_state_t * dst_state,const XXH32_state_t * src_state)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106500)

<a id="sym-2106440"></a>

## XXH32_reset

Source/ThirdParty/xxhash/xxhash.h, строка 329 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH32_reset(XXH32_state_t * statePtr,XXH32_hash_t seed)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106501)

<a id="sym-2106441"></a>

## XXH32_update

Source/ThirdParty/xxhash/xxhash.h, строка 330 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH32_update(XXH32_state_t * statePtr,const void * input,size_t length)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106502)

<a id="sym-2106442"></a>

## XXH32_digest

Source/ThirdParty/xxhash/xxhash.h, строка 331 · prototype

```
XXH_PUBLIC_API XXH32_hash_t XXH32_digest(const XXH32_state_t * statePtr)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106503)

<a id="sym-2106443"></a>

## XXH32_canonicalFromHash

Source/ThirdParty/xxhash/xxhash.h, строка 355 · prototype

```
XXH_PUBLIC_API void XXH32_canonicalFromHash(XXH32_canonical_t * dst,XXH32_hash_t hash)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106504)

<a id="sym-2106444"></a>

## XXH32_hashFromCanonical

Source/ThirdParty/xxhash/xxhash.h, строка 356 · prototype

```
XXH_PUBLIC_API XXH32_hash_t XXH32_hashFromCanonical(const XXH32_canonical_t * src)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106505)

<a id="sym-2106445"></a>

## XXH64

Source/ThirdParty/xxhash/xxhash.h, строка 386 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH64(const void * input,size_t length,XXH64_hash_t seed)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106520)

Комментарий исходника

```
!
XXH64():
Returns the 64-bit hash of sequence of length @length stored at memory
address @input.
@seed can be used to alter the result predictably.

This function usually runs faster on 64-bit systems, but slower on 32-bit
systems (see benchmark).

Note: XXH3 provides competitive speed for both 32-bit and 64-bit systems,
and offers true 64/128 bit hash results. It provides a superior level of
dispersion, and greatly reduces the risks of collisions.
```

<a id="sym-2106446"></a>

## XXH64_createState

Source/ThirdParty/xxhash/xxhash.h, строка 390 · prototype

```
XXH_PUBLIC_API XXH64_state_t * XXH64_createState(void)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106521)

<a id="sym-2106447"></a>

## XXH64_freeState

Source/ThirdParty/xxhash/xxhash.h, строка 391 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH64_freeState(XXH64_state_t * statePtr)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106522)

<a id="sym-2106448"></a>

## XXH64_copyState

Source/ThirdParty/xxhash/xxhash.h, строка 392 · prototype

```
XXH_PUBLIC_API void XXH64_copyState(XXH64_state_t * dst_state,const XXH64_state_t * src_state)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106523)

<a id="sym-2106449"></a>

## XXH64_reset

Source/ThirdParty/xxhash/xxhash.h, строка 394 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH64_reset(XXH64_state_t * statePtr,XXH64_hash_t seed)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106524)

<a id="sym-2106450"></a>

## XXH64_update

Source/ThirdParty/xxhash/xxhash.h, строка 395 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH64_update(XXH64_state_t * statePtr,const void * input,size_t length)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106525)

<a id="sym-2106451"></a>

## XXH64_digest

Source/ThirdParty/xxhash/xxhash.h, строка 396 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH64_digest(const XXH64_state_t * statePtr)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106526)

<a id="sym-2106452"></a>

## XXH64_canonicalFromHash

Source/ThirdParty/xxhash/xxhash.h, строка 400 · prototype

```
XXH_PUBLIC_API void XXH64_canonicalFromHash(XXH64_canonical_t * dst,XXH64_hash_t hash)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106527)

<a id="sym-2106453"></a>

## XXH64_hashFromCanonical

Source/ThirdParty/xxhash/xxhash.h, строка 401 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH64_hashFromCanonical(const XXH64_canonical_t * src)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106528)

<a id="sym-2106454"></a>

## XXH3_64bits

Source/ThirdParty/xxhash/xxhash.h, строка 462 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits(const void * data,size_t len)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106572)

Комментарий исходника

```
XXH3_64bits():
default 64-bit variant, using default secret and default seed of 0.
It's the fastest variant.
```

<a id="sym-2106455"></a>

## XXH3_64bits_withSeed

Source/ThirdParty/xxhash/xxhash.h, строка 471 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_withSeed(const void * data,size_t len,XXH64_hash_t seed)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106574)

Комментарий исходника

```
XXH3_64bits_withSeed():
This variant generates a custom secret on the fly
based on default secret altered using the `seed` value.
While this operation is decently fast, note that it's not completely free.
Note: seed==0 produces the same results as XXH3_64bits().
```

<a id="sym-2106456"></a>

## XXH3_64bits_withSecret

Source/ThirdParty/xxhash/xxhash.h, строка 487 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_withSecret(const void * data,size_t len,const void * secret,size_t secretSize)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106573)

<a id="sym-2106457"></a>

## XXH3_createState

Source/ThirdParty/xxhash/xxhash.h, строка 498 · prototype

```
XXH_PUBLIC_API XXH3_state_t * XXH3_createState(void)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106577)

<a id="sym-2106458"></a>

## XXH3_freeState

Source/ThirdParty/xxhash/xxhash.h, строка 499 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_freeState(XXH3_state_t * statePtr)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106578)

<a id="sym-2106459"></a>

## XXH3_copyState

Source/ThirdParty/xxhash/xxhash.h, строка 500 · prototype

```
XXH_PUBLIC_API void XXH3_copyState(XXH3_state_t * dst_state,const XXH3_state_t * src_state)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106579)

<a id="sym-2106460"></a>

## XXH3_64bits_reset

Source/ThirdParty/xxhash/xxhash.h, строка 507 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset(XXH3_state_t * statePtr)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106581)

Комментарий исходника

```
XXH3_64bits_reset():
Initialize with default parameters.
digest will be equivalent to `XXH3_64bits()`.
```

<a id="sym-2106461"></a>

## XXH3_64bits_reset_withSeed

Source/ThirdParty/xxhash/xxhash.h, строка 513 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset_withSeed(XXH3_state_t * statePtr,XXH64_hash_t seed)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106583)

Комментарий исходника

```
XXH3_64bits_reset_withSeed():
Generate a custom secret from `seed`, and store it into `statePtr`.
digest will be equivalent to `XXH3_64bits_withSeed()`.
```

<a id="sym-2106462"></a>

## XXH3_64bits_reset_withSecret

Source/ThirdParty/xxhash/xxhash.h, строка 523 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset_withSecret(XXH3_state_t * statePtr,const void * secret,size_t secretSize)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106582)

Комментарий исходника

```
XXH3_64bits_reset_withSecret():
`secret` is referenced, it _must outlive_ the hash streaming session.
Similar to one-shot API, `secretSize` must be >= `XXH3_SECRET_SIZE_MIN`,
and the quality of produced hash values depends on secret's entropy
(secret's content should look like a bunch of random bytes).
When in doubt about the randomness of a candidate `secret`,
consider employing `XXH3_generateSecret()` instead (see below).
```

<a id="sym-2106463"></a>

## XXH3_64bits_update

Source/ThirdParty/xxhash/xxhash.h, строка 525 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_update(XXH3_state_t * statePtr,const void * input,size_t length)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106586)

<a id="sym-2106464"></a>

## XXH3_64bits_digest

Source/ThirdParty/xxhash/xxhash.h, строка 526 · prototype

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_digest(const XXH3_state_t * statePtr)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106588)

<a id="sym-2106465"></a>

## XXH3_128bits

Source/ThirdParty/xxhash/xxhash.h, строка 541 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits(const void * data,size_t len)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106603)

<a id="sym-2106466"></a>

## XXH3_128bits_withSeed

Source/ThirdParty/xxhash/xxhash.h, строка 542 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_withSeed(const void * data,size_t len,XXH64_hash_t seed)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106605)

<a id="sym-2106467"></a>

## XXH3_128bits_withSecret

Source/ThirdParty/xxhash/xxhash.h, строка 543 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_withSecret(const void * data,size_t len,const void * secret,size_t secretSize)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106604)

<a id="sym-2106468"></a>

## XXH3_128bits_reset

Source/ThirdParty/xxhash/xxhash.h, строка 558 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset(XXH3_state_t * statePtr)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106608)

<a id="sym-2106469"></a>

## XXH3_128bits_reset_withSeed

Source/ThirdParty/xxhash/xxhash.h, строка 559 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset_withSeed(XXH3_state_t * statePtr,XXH64_hash_t seed)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106610)

<a id="sym-2106470"></a>

## XXH3_128bits_reset_withSecret

Source/ThirdParty/xxhash/xxhash.h, строка 560 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset_withSecret(XXH3_state_t * statePtr,const void * secret,size_t secretSize)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106609)

<a id="sym-2106471"></a>

## XXH3_128bits_update

Source/ThirdParty/xxhash/xxhash.h, строка 562 · prototype

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_update(XXH3_state_t * statePtr,const void * input,size_t length)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106611)

<a id="sym-2106472"></a>

## XXH3_128bits_digest

Source/ThirdParty/xxhash/xxhash.h, строка 563 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_digest(const XXH3_state_t * statePtr)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106612)

<a id="sym-2106473"></a>

## XXH128_isEqual

Source/ThirdParty/xxhash/xxhash.h, строка 573 · prototype

```
XXH_PUBLIC_API int XXH128_isEqual(XXH128_hash_t h1,XXH128_hash_t h2)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106613)

Комментарий исходника

```
!
XXH128_isEqual():
Return: 1 if `h1` and `h2` are equal, 0 if they are not.
```

<a id="sym-2106474"></a>

## XXH128_cmp

Source/ThirdParty/xxhash/xxhash.h, строка 584 · prototype

```
XXH_PUBLIC_API int XXH128_cmp(const void * h128_1,const void * h128_2)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106614)

Комментарий исходника

```
!
XXH128_cmp():

This comparator is compatible with stdlib's `qsort()`/`bsearch()`.

return: >0 if *h128_1  > *h128_2
        =0 if *h128_1 == *h128_2
        <0 if *h128_1  < *h128_2
```

<a id="sym-2106475"></a>

## XXH128_canonicalFromHash

Source/ThirdParty/xxhash/xxhash.h, строка 589 · prototype

```
XXH_PUBLIC_API void XXH128_canonicalFromHash(XXH128_canonical_t * dst,XXH128_hash_t hash)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106615)

<a id="sym-2106476"></a>

## XXH128_hashFromCanonical

Source/ThirdParty/xxhash/xxhash.h, строка 590 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH128_hashFromCanonical(const XXH128_canonical_t * src)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106616)

<a id="sym-2106477"></a>

## XXH3_generateSecret

Source/ThirdParty/xxhash/xxhash.h, строка 726 · prototype

```
XXH_PUBLIC_API void XXH3_generateSecret(void * secretBuffer,const void * customSeed,size_t customSeedSize)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106589)

Комментарий исходника

```
XXH3_generateSecret():

Derive a high-entropy secret from any user-defined content, named customSeed.
The generated secret can be used in combination with `*_withSecret()` functions.
The `_withSecret()` variants are useful to provide a higher level of protection than 64-bit seed,
as it becomes much more difficult for an external actor to guess how to impact the calculation logic.

The function accepts as input a custom seed of any length and any content,
and derives from it a high-entropy secret of length XXH3_SECRET_DEFAULT_SIZE
into an already allocated buffer secretBuffer.
The generated secret is _always_ XXH_SECRET_DEFAULT_SIZE bytes long.

The generated secret can then be used with any `*_withSecret()` variant.
Functions `XXH3_128bits_withSecret()`, `XXH3_64bits_withSecret()`,
`XXH3_128bits_reset_withSecret()` and `XXH3_64bits_reset_withSecret()`
are part of this list. They all accept a `secret` parameter
which must be very long for implementation reasons (>= XXH3_SECRET_SIZE_MIN)
_and_ feature very high entropy (consist of random-looking bytes).
These conditions can be a high bar to meet, so
this function can be used to generate a secret of proper quality.

customSeed can be anything. It can have any size, even small ones,
and its content can be anything, even stupidly "low entropy" source such as a bunch of zeroes.
The resulting `secret` will nonetheless provide all expected qualities.

Supplying NULL as the customSeed copies the default secret into `secretBuffer`.
When customSeedSize > 0, supplying NULL as customSeed is undefined behavior.
```

<a id="sym-2106478"></a>

## XXH128

Source/ThirdParty/xxhash/xxhash.h, строка 730 · prototype

```
XXH_PUBLIC_API XXH128_hash_t XXH128(const void * data,size_t len,XXH64_hash_t seed)
```

[Разбор связанной реализации](symbols-2107.md#sym-2106606)

Комментарий исходника

```
simple short-cut to pre-selected XXH3_128bits variant
```

<a id="sym-2106479"></a>

## XXH_malloc

Source/ThirdParty/xxhash/xxhash.h, строка 909 · function

```
void * XXH_malloc(size_t s)
```

Возвращает результат malloc с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–909

```
909 Возвращает malloc(s)
```

<a id="sym-2106480"></a>

## XXH_free

Source/ThirdParty/xxhash/xxhash.h, строка 910 · function

```
void XXH_free(void * p)
```

Передаёт управление free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 910–910

```
910 Вызывает free(p)
```

<a id="sym-2106481"></a>

## XXH_memcpy

Source/ThirdParty/xxhash/xxhash.h, строка 914 · function

```
void * XXH_memcpy(void * dest,const void * src,size_t size)
```

Возвращает результат memcpy с аргументами dest,src,size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–917

```
916 Возвращает memcpy(dest,src,size)
```

<a id="sym-2106482"></a>

## XXH_read32

Source/ThirdParty/xxhash/xxhash.h, строка 1012 · function

```
xxh_u32 XXH_read32(const void * memPtr)
```

AST · строки 1012–1012

```
1012 Возвращает *(const xxh_u32*) memPtr
```

<a id="sym-2106483"></a>

## XXH_read32

Source/ThirdParty/xxhash/xxhash.h, строка 1025 · function

```
xxh_u32 XXH_read32(const void * ptr)
```

AST · строки 1025–1029

```
1027 Операция — typedef union { xxh_u32 u32; } __attribute__((packed)) xxh_unalign;
1028 Возвращает ((const xxh_unalign*)ptr)->u32
```

<a id="sym-2106484"></a>

## XXH_read32

Source/ThirdParty/xxhash/xxhash.h, строка 1037 · function

```
xxh_u32 XXH_read32(const void * memPtr)
```

AST · строки 1037–1042

```
1039 Объявляет — xxh_u32 val;
1040 Вызывает memcpy(&val, memPtr, sizeof(val))
1041 Возвращает val
```

<a id="sym-2106485"></a>

## XXH_isLittleEndian

Source/ThirdParty/xxhash/xxhash.h, строка 1074 · function

```
int XXH_isLittleEndian(void)
```

AST · строки 1074–1082

```
1080 Объявляет — const union { xxh_u32 u; xxh_u8 c[4]; } one = { 1 };
1081 Возвращает one.c[0]
```

<a id="sym-2106486"></a>

## XXH_swap32

Source/ThirdParty/xxhash/xxhash.h, строка 1119 · function

```
xxh_u32 XXH_swap32(xxh_u32 x)
```

AST · строки 1119–1125

```
1121 Возвращает ((x << 24) & 0xff000000 ) | ((x << 8) & 0x00ff0000 ) | ((x >> 8) & 0x0000ff00 ) | ((x >> 24) & 0x000000ff )
```

<a id="sym-2106487"></a>

## XXH_readLE32

Source/ThirdParty/xxhash/xxhash.h, строка 1141 · function

```
XXH_FORCE_INLINE xxh_u32 XXH_readLE32(const void * memPtr)
```

AST · строки 1141–1148

```
1143 Объявляет — const xxh_u8* bytePtr = (const xxh_u8 *)memPtr;
1144 Возвращает bytePtr[0] | ((xxh_u32)bytePtr[1] << 8) | ((xxh_u32)bytePtr[2] << 16) | ((xxh_u32)bytePtr[3] << 24)
```

<a id="sym-2106488"></a>

## XXH_readBE32

Source/ThirdParty/xxhash/xxhash.h, строка 1150 · function

```
XXH_FORCE_INLINE xxh_u32 XXH_readBE32(const void * memPtr)
```

AST · строки 1150–1157

```
1152 Объявляет — const xxh_u8* bytePtr = (const xxh_u8 *)memPtr;
1153 Возвращает bytePtr[3] | ((xxh_u32)bytePtr[2] << 8) | ((xxh_u32)bytePtr[1] << 16) | ((xxh_u32)bytePtr[0] << 24)
```

<a id="sym-2106489"></a>

## XXH_readLE32

Source/ThirdParty/xxhash/xxhash.h, строка 1160 · function

```
XXH_FORCE_INLINE xxh_u32 XXH_readLE32(const void * ptr)
```

AST · строки 1160–1163

```
1162 Возвращает XXH_CPU_LITTLE_ENDIAN ? XXH_read32(ptr) : XXH_swap32(XXH_read32(ptr))
```

<a id="sym-2106490"></a>

## XXH_readBE32

Source/ThirdParty/xxhash/xxhash.h, строка 1165 · function

```
xxh_u32 XXH_readBE32(const void * ptr)
```

AST · строки 1165–1168

```
1167 Возвращает XXH_CPU_LITTLE_ENDIAN ? XXH_swap32(XXH_read32(ptr)) : XXH_read32(ptr)
```

<a id="sym-2106491"></a>

## XXH_readLE32_align

Source/ThirdParty/xxhash/xxhash.h, строка 1172 · function

```
XXH_FORCE_INLINE xxh_u32 XXH_readLE32_align(const void * ptr,XXH_alignment align)
```

AST · строки 1172–1179

```
1174 Если (align==XXH_unaligned)
1175   Возвращает XXH_readLE32(ptr)
1176 Иначе
1177   Возвращает XXH_CPU_LITTLE_ENDIAN ? *(const xxh_u32*)ptr : XXH_swap32(*(const xxh_u32*)ptr)
```

<a id="sym-2106492"></a>

## XXH_versionNumber

Source/ThirdParty/xxhash/xxhash.h, строка 1185 · function

```
XXH_PUBLIC_API unsigned XXH_versionNumber(void)
```

AST · строки 1185–1185

```
1185 Возвращает XXH_VERSION_NUMBER
```

<a id="sym-2106493"></a>

## XXH32_round

Source/ThirdParty/xxhash/xxhash.h, строка 1205 · function

```
xxh_u32 XXH32_round(xxh_u32 acc,xxh_u32 input)
```

AST · строки 1205–1259

```
1207 Обновляет acc операцией += с input * XXH_PRIME32_2
1208 Записывает в acc значение XXH_rotl32(acc, 13)
1209 Обновляет acc операцией *= с XXH_PRIME32_1
1210 Ветка препроцессора — #if defined(__GNUC__) && defined(__SSE4_1__) && !defined(XXH_ENABLE_AUTOVECTORIZE)
1256   Операция — __asm__("" : "+r" (acc))
1258 Возвращает acc
```

<a id="sym-2106494"></a>

## XXH32_avalanche

Source/ThirdParty/xxhash/xxhash.h, строка 1262 · function

```
xxh_u32 XXH32_avalanche(xxh_u32 h32)
```

AST · строки 1262–1270

```
1264 Обновляет h32 операцией ^= с h32 >> 15
1265 Обновляет h32 операцией *= с XXH_PRIME32_2
1266 Обновляет h32 операцией ^= с h32 >> 13
1267 Обновляет h32 операцией *= с XXH_PRIME32_3
1268 Обновляет h32 операцией ^= с h32 >> 16
1269 Возвращает (h32)
```

<a id="sym-2106495"></a>

## XXH32_finalize

Source/ThirdParty/xxhash/xxhash.h, строка 1275 · function

```
xxh_u32 XXH32_finalize(xxh_u32 h32,const xxh_u8 * ptr,size_t len,XXH_alignment align)
```

AST · строки 1275–1343

```
1277 Операция — #define XXH_PROCESS1 do { \ h32 += (*ptr++) * XXH_PRIME32_5; \ h32 = XXH_rotl32(h32, 11) * XXH_PRIME32_1; \ } while (0)
1282 Операция — #define XXH_PROCESS4 do { \ h32 += XXH_get32bits(ptr) * XXH_PRIME32_3; \ ptr += 4; \ h32 = XXH_rotl32(h32, 17) * XXH_PRIME32_4; \ } while (0)
1289 Если (XXH_REROLL)
1290   Обновляет len операцией &= с 15
1291   Цикл с условием — while (len >= 4)
1292     Операция — XXH_PROCESS4
1293     Обновляет len операцией -= с 4
1295   Цикл с условием — while (len > 0)
1296     Операция — XXH_PROCESS1
1297     Операция — --len
1299   Возвращает XXH32_avalanche(h32)
1300 Иначе
1301   Выбор ветви — switch(len&15) /* or switch(bEnd - p) */
1302     Ветка 12
1302       Операция — XXH_PROCESS4
1304     Ветка 8
1304       Операция — XXH_PROCESS4
1306     Ветка 4
1306       Операция — XXH_PROCESS4
1307       Возвращает XXH32_avalanche(h32)
1309     Ветка 13
1309       Операция — XXH_PROCESS4
1311     Ветка 9
1311       Операция — XXH_PROCESS4
1313     Ветка 5
1313       Операция — XXH_PROCESS4
1314       Операция — XXH_PROCESS1
1315       Возвращает XXH32_avalanche(h32)
1317     Ветка 14
1317       Операция — XXH_PROCESS4
1319     Ветка 10
1319       Операция — XXH_PROCESS4
1321     Ветка 6
1321       Операция — XXH_PROCESS4
1322       Операция — XXH_PROCESS1
1323       Операция — XXH_PROCESS1
1324       Возвращает XXH32_avalanche(h32)
1326     Ветка 15
1326       Операция — XXH_PROCESS4
1328     Ветка 11
1328       Операция — XXH_PROCESS4
1330     Ветка 7
1330       Операция — XXH_PROCESS4
1332     Ветка 3
1332       Операция — XXH_PROCESS1
1334     Ветка 2
1334       Операция — XXH_PROCESS1
1336     Ветка 1
1336       Операция — XXH_PROCESS1
1338     Ветка 0
1338       Возвращает XXH32_avalanche(h32)
1340   Вызывает XXH_ASSERT(0)
1341   Возвращает h32
```

<a id="sym-2106496"></a>

## XXH32_endian_align

Source/ThirdParty/xxhash/xxhash.h, строка 1354 · function

```
XXH_FORCE_INLINE xxh_u32 XXH32_endian_align(const xxh_u8 * input,size_t len,xxh_u32 seed,XXH_alignment align)
```

AST · строки 1354–1389

```
1356 Объявляет — const xxh_u8* bEnd = input + len;
1357 Объявляет — xxh_u32 h32;
1359 Ветка препроцессора — #if defined(XXH_ACCEPT_NULL_INPUT_POINTER) && (XXH_ACCEPT_NULL_INPUT_POINTER>=1)
1360   Если (input==NULL)
1361     Записывает в len значение 0
1362     Записывает в bEnd значение input=(const xxh_u8*)(size_t)16
1366 Если (len>=16)
1367   Объявляет — const xxh_u8* const limit = bEnd - 15;
1368   Объявляет — xxh_u32 v1 = seed + XXH_PRIME32_1 + XXH_PRIME32_2;
1369   Объявляет — xxh_u32 v2 = seed + XXH_PRIME32_2;
1370   Объявляет — xxh_u32 v3 = seed + 0;
1371   Объявляет — xxh_u32 v4 = seed - XXH_PRIME32_1;
1373   Тело цикла — do
1374     Записывает в v1 значение XXH32_round(v1, XXH_get32bits(input))
1374     Обновляет input операцией += с 4
1375     Записывает в v2 значение XXH32_round(v2, XXH_get32bits(input))
1375     Обновляет input операцией += с 4
1376     Записывает в v3 значение XXH32_round(v3, XXH_get32bits(input))
1376     Обновляет input операцией += с 4
1377     Записывает в v4 значение XXH32_round(v4, XXH_get32bits(input))
1377     Обновляет input операцией += с 4
1373   Условие продолжения — (input < limit)
1380   Записывает в h32 значение XXH_rotl32(v1, 1) + XXH_rotl32(v2, 7) + XXH_rotl32(v3, 12) + XXH_rotl32(v4, 18)
1382 Иначе
1383   Записывает в h32 значение seed + XXH_PRIME32_5
1386 Обновляет h32 операцией += с (xxh_u32)len
1388 Возвращает XXH32_finalize(h32, input, len&15, align)
```

<a id="sym-2106497"></a>

## XXH32

Source/ThirdParty/xxhash/xxhash.h, строка 1392 · function

```
XXH_PUBLIC_API XXH32_hash_t XXH32(const void * input,size_t len,XXH32_hash_t seed)
```

Границы Ctags · строки 1392–1410

```
1394 Ветка препроцессора — #if 0
1396   Объявляет — XXH32_state_t state;
1397   Вызывает XXH32_reset(&state, seed)
1398   Вызывает XXH32_update(&state, (const xxh_u8*)input, len)
1399   Возвращает XXH32_digest(&state)
1401   Ветка препроцессора — #else
1403     Если (XXH_FORCE_ALIGN_CHECK)
1404       Если ((((size_t)input) & 3) == 0)
1405         Возвращает XXH32_endian_align((const xxh_u8*)input, len, seed, XXH_aligned)
1408     Возвращает XXH32_endian_align((const xxh_u8*)input, len, seed, XXH_unaligned)
```

<a id="sym-2106498"></a>

## XXH32_createState

Source/ThirdParty/xxhash/xxhash.h, строка 1416 · function

```
XXH_PUBLIC_API XXH32_state_t * XXH32_createState(void)
```

Границы Ctags · строки 1416–1419

```
1418 Возвращает (XXH32_state_t*)XXH_malloc(sizeof(XXH32_state_t))
```

<a id="sym-2106499"></a>

## XXH32_freeState

Source/ThirdParty/xxhash/xxhash.h, строка 1420 · function

```
XXH_PUBLIC_API XXH_errorcode XXH32_freeState(XXH32_state_t * statePtr)
```

AST · строки 1420–1424

```
1422 Вызывает XXH_free(statePtr)
1423 Возвращает XXH_OK
```

<a id="sym-2106500"></a>

## XXH32_copyState

Source/ThirdParty/xxhash/xxhash.h, строка 1426 · function

```
XXH_PUBLIC_API void XXH32_copyState(XXH32_state_t * dstState,const XXH32_state_t * srcState)
```

AST · строки 1426–1429

```
1428 Вызывает memcpy(dstState, srcState, sizeof(*dstState))
```

<a id="sym-2106501"></a>

## XXH32_reset

Source/ThirdParty/xxhash/xxhash.h, строка 1431 · function

```
XXH_PUBLIC_API XXH_errorcode XXH32_reset(XXH32_state_t * statePtr,XXH32_hash_t seed)
```

AST · строки 1431–1442

```
1433 Объявляет — XXH32_state_t state;
1434 Вызывает memset(&state, 0, sizeof(state))
1435 Записывает в state.v1 значение seed + XXH_PRIME32_1 + XXH_PRIME32_2
1436 Записывает в state.v2 значение seed + XXH_PRIME32_2
1437 Записывает в state.v3 значение seed + 0
1438 Записывает в state.v4 значение seed - XXH_PRIME32_1
1440 Вызывает memcpy(statePtr, &state, sizeof(state) - sizeof(state.reserved))
1441 Возвращает XXH_OK
```

<a id="sym-2106502"></a>

## XXH32_update

Source/ThirdParty/xxhash/xxhash.h, строка 1446 · function

```
XXH_PUBLIC_API XXH_errorcode XXH32_update(XXH32_state_t * state,const void * input,size_t len)
```

AST с фрагментами · строки 1446–1506

```
1448 Если (input==NULL)
1448   Операция — 
1449 Ветка препроцессора — #if defined(XXH_ACCEPT_NULL_INPUT_POINTER) && (XXH_ACCEPT_NULL_INPUT_POINTER>=1)
1450   Возвращает XXH_OK
1451   Ветка препроцессора — #else
1452     Возвращает XXH_ERROR
1455 Объявляет — const xxh_u8* p = (const xxh_u8*)input;
1456 Объявляет — const xxh_u8* const bEnd = p + len;
1458 Обновляет state->total_len_32 операцией += с (XXH32_hash_t)len
1459 Обновляет state->large_len операцией |= с (XXH32_hash_t)((len>=16) | (state->total_len_32>=16))
1461 Если (state->memsize + len < 16)
1462   Вызывает XXH_memcpy((xxh_u8*)(state->mem32) + state->memsize, input, len)
1463   Обновляет state->memsize операцией += с (XXH32_hash_t)len
1464   Возвращает XXH_OK
1467 Если (state->memsize)
1468   Вызывает XXH_memcpy((xxh_u8*)(state->mem32) + state->memsize, input, 16-state->memsize)
1469   Объявляет — const xxh_u32* p32 = state->mem32;
1470   Записывает в state->v1 значение XXH32_round(state->v1, XXH_readLE32(p32))
1470   Операция — p32++
1471   Записывает в state->v2 значение XXH32_round(state->v2, XXH_readLE32(p32))
1471   Операция — p32++
1472   Записывает в state->v3 значение XXH32_round(state->v3, XXH_readLE32(p32))
1472   Операция — p32++
1473   Записывает в state->v4 значение XXH32_round(state->v4, XXH_readLE32(p32))
1475   Обновляет p операцией += с 16-state->memsize
1476   Записывает в state->memsize значение 0
1479 Если (p <= bEnd-16)
1480   Объявляет — const xxh_u8* const limit = bEnd - 16;
1481   Объявляет — xxh_u32 v1 = state->v1;
1482   Объявляет — xxh_u32 v2 = state->v2;
1483   Объявляет — xxh_u32 v3 = state->v3;
1484   Объявляет — xxh_u32 v4 = state->v4;
1486   Тело цикла — do
1487     Записывает в v1 значение XXH32_round(v1, XXH_readLE32(p))
1487     Обновляет p операцией += с 4
1488     Записывает в v2 значение XXH32_round(v2, XXH_readLE32(p))
1488     Обновляет p операцией += с 4
1489     Записывает в v3 значение XXH32_round(v3, XXH_readLE32(p))
1489     Обновляет p операцией += с 4
1490     Записывает в v4 значение XXH32_round(v4, XXH_readLE32(p))
1490     Обновляет p операцией += с 4
1486   Условие продолжения — (p<=limit)
1493   Записывает в state->v1 значение v1
1494   Записывает в state->v2 значение v2
1495   Записывает в state->v3 значение v3
1496   Записывает в state->v4 значение v4
1499 Если (p < bEnd)
1500   Вызывает XXH_memcpy(state->mem32, p, (size_t)(bEnd-p))
1501   Записывает в state->memsize значение (unsigned)(bEnd-p)
1505 Возвращает XXH_OK
```

<a id="sym-2106503"></a>

## XXH32_digest

Source/ThirdParty/xxhash/xxhash.h, строка 1509 · function

```
XXH_PUBLIC_API XXH32_hash_t XXH32_digest(const XXH32_state_t * state)
```

AST · строки 1509–1525

```
1511 Объявляет — xxh_u32 h32;
1513 Если (state->large_len)
1514   Записывает в h32 значение XXH_rotl32(state->v1, 1) + XXH_rotl32(state->v2, 7) + XXH_rotl32(state->v3, 12) + XXH_rotl32(state->v4, 18)
1518 Иначе
1519   Записывает в h32 значение state->v3 /* == seed */ + XXH_PRIME32_5
1522 Обновляет h32 операцией += с state->total_len_32
1524 Возвращает XXH32_finalize(h32, (const xxh_u8*)state->mem32, state->memsize, XXH_aligned)
```

<a id="sym-2106504"></a>

## XXH32_canonicalFromHash

Source/ThirdParty/xxhash/xxhash.h, строка 1543 · function

```
XXH_PUBLIC_API void XXH32_canonicalFromHash(XXH32_canonical_t * dst,XXH32_hash_t hash)
```

AST · строки 1543–1548

```
1545 Вызывает XXH_STATIC_ASSERT(sizeof(XXH32_canonical_t) == sizeof(XXH32_hash_t))
1546 Если (XXH_CPU_LITTLE_ENDIAN)
1546   Записывает в hash значение XXH_swap32(hash)
1547 Вызывает memcpy(dst, &hash, sizeof(*dst))
```

<a id="sym-2106505"></a>

## XXH32_hashFromCanonical

Source/ThirdParty/xxhash/xxhash.h, строка 1550 · function

```
XXH_PUBLIC_API XXH32_hash_t XXH32_hashFromCanonical(const XXH32_canonical_t * src)
```

Возвращает результат XXH_readBE32 с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1550–1553

```
1552 Возвращает XXH_readBE32(src)
```

<a id="sym-2106506"></a>

## XXH_read64

Source/ThirdParty/xxhash/xxhash.h, строка 1607 · function

```
xxh_u64 XXH_read64(const void * memPtr)
```

AST · строки 1607–1607

```
1607 Возвращает *(const xxh_u64*) memPtr
```

<a id="sym-2106507"></a>

## XXH_read64

Source/ThirdParty/xxhash/xxhash.h, строка 1620 · function

```
xxh_u64 XXH_read64(const void * ptr)
```

AST · строки 1620–1624

```
1622 Операция — typedef union { xxh_u32 u32; xxh_u64 u64; } __attribute__((packed)) xxh_unalign64;
1623 Возвращает ((const xxh_unalign64*)ptr)->u64
```

<a id="sym-2106508"></a>

## XXH_read64

Source/ThirdParty/xxhash/xxhash.h, строка 1632 · function

```
xxh_u64 XXH_read64(const void * memPtr)
```

AST · строки 1632–1637

```
1634 Объявляет — xxh_u64 val;
1635 Вызывает memcpy(&val, memPtr, sizeof(val))
1636 Возвращает val
```

<a id="sym-2106509"></a>

## XXH_swap64

Source/ThirdParty/xxhash/xxhash.h, строка 1646 · function

```
xxh_u64 XXH_swap64(xxh_u64 x)
```

AST · строки 1646–1656

```
1648 Возвращает ((x << 56) & 0xff00000000000000ULL) | ((x << 40) & 0x00ff000000000000ULL) | ((x << 24) & 0x0000ff0000000000ULL) | ((x << 8) & 0x000000ff00000000ULL) | ((x >> 8) & 0x00000000ff000000ULL) | ((x >> 24) & 0x0000000000ff0000ULL) | ((x >> 40) & 0x000000000000ff00ULL) | ((x >> 56) & 0x00000000000000ffULL)
```

<a id="sym-2106510"></a>

## XXH_readLE64

Source/ThirdParty/xxhash/xxhash.h, строка 1663 · function

```
XXH_FORCE_INLINE xxh_u64 XXH_readLE64(const void * memPtr)
```

AST · строки 1663–1674

```
1665 Объявляет — const xxh_u8* bytePtr = (const xxh_u8 *)memPtr;
1666 Возвращает bytePtr[0] | ((xxh_u64)bytePtr[1] << 8) | ((xxh_u64)bytePtr[2] << 16) | ((xxh_u64)bytePtr[3] << 24) | ((xxh_u64)bytePtr[4] << 32) | ((xxh_u64)bytePtr[5] << 40) | ((xxh_u64)bytePtr[6] << 48) | ((xxh_u64)bytePtr[7] << 56)
```

<a id="sym-2106511"></a>

## XXH_readBE64

Source/ThirdParty/xxhash/xxhash.h, строка 1676 · function

```
XXH_FORCE_INLINE xxh_u64 XXH_readBE64(const void * memPtr)
```

AST · строки 1676–1687

```
1678 Объявляет — const xxh_u8* bytePtr = (const xxh_u8 *)memPtr;
1679 Возвращает bytePtr[7] | ((xxh_u64)bytePtr[6] << 8) | ((xxh_u64)bytePtr[5] << 16) | ((xxh_u64)bytePtr[4] << 24) | ((xxh_u64)bytePtr[3] << 32) | ((xxh_u64)bytePtr[2] << 40) | ((xxh_u64)bytePtr[1] << 48) | ((xxh_u64)bytePtr[0] << 56)
```

<a id="sym-2106512"></a>

## XXH_readLE64

Source/ThirdParty/xxhash/xxhash.h, строка 1690 · function

```
XXH_FORCE_INLINE xxh_u64 XXH_readLE64(const void * ptr)
```

AST · строки 1690–1693

```
1692 Возвращает XXH_CPU_LITTLE_ENDIAN ? XXH_read64(ptr) : XXH_swap64(XXH_read64(ptr))
```

<a id="sym-2106513"></a>

## XXH_readBE64

Source/ThirdParty/xxhash/xxhash.h, строка 1695 · function

```
xxh_u64 XXH_readBE64(const void * ptr)
```

AST · строки 1695–1698

```
1697 Возвращает XXH_CPU_LITTLE_ENDIAN ? XXH_swap64(XXH_read64(ptr)) : XXH_read64(ptr)
```

<a id="sym-2106514"></a>

## XXH_readLE64_align

Source/ThirdParty/xxhash/xxhash.h, строка 1702 · function

```
XXH_FORCE_INLINE xxh_u64 XXH_readLE64_align(const void * ptr,XXH_alignment align)
```

AST · строки 1702–1708

```
1704 Если (align==XXH_unaligned)
1705   Возвращает XXH_readLE64(ptr)
1706 Иначе
1707   Возвращает XXH_CPU_LITTLE_ENDIAN ? *(const xxh_u64*)ptr : XXH_swap64(*(const xxh_u64*)ptr)
```

<a id="sym-2106515"></a>

## XXH64_round

Source/ThirdParty/xxhash/xxhash.h, строка 1727 · function

```
xxh_u64 XXH64_round(xxh_u64 acc,xxh_u64 input)
```

AST · строки 1727–1733

```
1729 Обновляет acc операцией += с input * XXH_PRIME64_2
1730 Записывает в acc значение XXH_rotl64(acc, 31)
1731 Обновляет acc операцией *= с XXH_PRIME64_1
1732 Возвращает acc
```

<a id="sym-2106516"></a>

## XXH64_mergeRound

Source/ThirdParty/xxhash/xxhash.h, строка 1735 · function

```
xxh_u64 XXH64_mergeRound(xxh_u64 acc,xxh_u64 val)
```

AST · строки 1735–1741

```
1737 Записывает в val значение XXH64_round(0, val)
1738 Обновляет acc операцией ^= с val
1739 Записывает в acc значение acc * XXH_PRIME64_1 + XXH_PRIME64_4
1740 Возвращает acc
```

<a id="sym-2106517"></a>

## XXH64_avalanche

Source/ThirdParty/xxhash/xxhash.h, строка 1743 · function

```
xxh_u64 XXH64_avalanche(xxh_u64 h64)
```

AST · строки 1743–1751

```
1745 Обновляет h64 операцией ^= с h64 >> 33
1746 Обновляет h64 операцией *= с XXH_PRIME64_2
1747 Обновляет h64 операцией ^= с h64 >> 29
1748 Обновляет h64 операцией *= с XXH_PRIME64_3
1749 Обновляет h64 операцией ^= с h64 >> 32
1750 Возвращает h64
```

<a id="sym-2106518"></a>

## XXH64_finalize

Source/ThirdParty/xxhash/xxhash.h, строка 1757 · function

```
xxh_u64 XXH64_finalize(xxh_u64 h64,const xxh_u8 * ptr,size_t len,XXH_alignment align)
```

AST · строки 1757–1879

```
1759 Операция — #define XXH_PROCESS1_64 do { \ h64 ^= (*ptr++) * XXH_PRIME64_5; \ h64 = XXH_rotl64(h64, 11) * XXH_PRIME64_1; \ } while (0)
1764 Операция — #define XXH_PROCESS4_64 do { \ h64 ^= (xxh_u64)(XXH_get32bits(ptr)) * XXH_PRIME64_1; \ ptr += 4; \ h64 = XXH_rotl64(h64, 23) * XXH_PRIME64_2 + XXH_PRIME64_3; \ } while (0)
1770 Операция — #define XXH_PROCESS8_64 do { \ xxh_u64 const k1 = XXH64_round(0, XXH_get64bits(ptr)); \ ptr += 8; \ h64 ^= k1; \ h64 = XXH_rotl64(h64,27) * XXH_PRIME64_1 + XXH_PRIME64_4; \ } while (0)
1778 Если (XXH_REROLL || XXH_REROLL_XXH64)
1779   Обновляет len операцией &= с 31
1780   Цикл с условием — while (len >= 8)
1781     Операция — XXH_PROCESS8_64
1782     Обновляет len операцией -= с 8
1784   Если (len >= 4)
1785     Операция — XXH_PROCESS4_64
1786     Обновляет len операцией -= с 4
1788   Цикл с условием — while (len > 0)
1789     Операция — XXH_PROCESS1_64
1790     Операция — --len
1792   Возвращает XXH64_avalanche(h64)
1793 Иначе
1794   Выбор ветви — switch(len & 31)
1795     Ветка 24
1795       Операция — XXH_PROCESS8_64
1797     Ветка 16
1797       Операция — XXH_PROCESS8_64
1799     Ветка 8
1799       Операция — XXH_PROCESS8_64
1800       Возвращает XXH64_avalanche(h64)
1802     Ветка 28
1802       Операция — XXH_PROCESS8_64
1804     Ветка 20
1804       Операция — XXH_PROCESS8_64
1806     Ветка 12
1806       Операция — XXH_PROCESS8_64
1808     Ветка 4
1808       Операция — XXH_PROCESS4_64
1809       Возвращает XXH64_avalanche(h64)
1811     Ветка 25
1811       Операция — XXH_PROCESS8_64
1813     Ветка 17
1813       Операция — XXH_PROCESS8_64
1815     Ветка 9
1815       Операция — XXH_PROCESS8_64
1816       Операция — XXH_PROCESS1_64
1817       Возвращает XXH64_avalanche(h64)
1819     Ветка 29
1819       Операция — XXH_PROCESS8_64
1821     Ветка 21
1821       Операция — XXH_PROCESS8_64
1823     Ветка 13
1823       Операция — XXH_PROCESS8_64
1825     Ветка 5
1825       Операция — XXH_PROCESS4_64
1826       Операция — XXH_PROCESS1_64
1827       Возвращает XXH64_avalanche(h64)
1829     Ветка 26
1829       Операция — XXH_PROCESS8_64
1831     Ветка 18
1831       Операция — XXH_PROCESS8_64
1833     Ветка 10
1833       Операция — XXH_PROCESS8_64
1834       Операция — XXH_PROCESS1_64
1835       Операция — XXH_PROCESS1_64
1836       Возвращает XXH64_avalanche(h64)
1838     Ветка 30
1838       Операция — XXH_PROCESS8_64
1840     Ветка 22
1840       Операция — XXH_PROCESS8_64
1842     Ветка 14
1842       Операция — XXH_PROCESS8_64
1844     Ветка 6
1844       Операция — XXH_PROCESS4_64
1845       Операция — XXH_PROCESS1_64
1846       Операция — XXH_PROCESS1_64
1847       Возвращает XXH64_avalanche(h64)
1849     Ветка 27
1849       Операция — XXH_PROCESS8_64
1851     Ветка 19
1851       Операция — XXH_PROCESS8_64
1853     Ветка 11
1853       Операция — XXH_PROCESS8_64
1854       Операция — XXH_PROCESS1_64
1855       Операция — XXH_PROCESS1_64
1856       Операция — XXH_PROCESS1_64
1857       Возвращает XXH64_avalanche(h64)
1859     Ветка 31
1859       Операция — XXH_PROCESS8_64
1861     Ветка 23
1861       Операция — XXH_PROCESS8_64
1863     Ветка 15
1863       Операция — XXH_PROCESS8_64
1865     Ветка 7
1865       Операция — XXH_PROCESS4_64
1867     Ветка 3
1867       Операция — XXH_PROCESS1_64
1869     Ветка 2
1869       Операция — XXH_PROCESS1_64
1871     Ветка 1
1871       Операция — XXH_PROCESS1_64
1873     Ветка 0
1873       Возвращает XXH64_avalanche(h64)
1877 Вызывает XXH_ASSERT(0)
1878 Возвращает 0
```

<a id="sym-2106519"></a>

## XXH64_endian_align

Source/ThirdParty/xxhash/xxhash.h, строка 1892 · function

```
XXH_FORCE_INLINE xxh_u64 XXH64_endian_align(const xxh_u8 * input,size_t len,xxh_u64 seed,XXH_alignment align)
```

AST · строки 1892–1931

```
1894 Объявляет — const xxh_u8* bEnd = input + len;
1895 Объявляет — xxh_u64 h64;
1897 Ветка препроцессора — #if defined(XXH_ACCEPT_NULL_INPUT_POINTER) && (XXH_ACCEPT_NULL_INPUT_POINTER>=1)
1898   Если (input==NULL)
1899     Записывает в len значение 0
1900     Записывает в bEnd значение input=(const xxh_u8*)(size_t)32
1904 Если (len>=32)
1905   Объявляет — const xxh_u8* const limit = bEnd - 32;
1906   Объявляет — xxh_u64 v1 = seed + XXH_PRIME64_1 + XXH_PRIME64_2;
1907   Объявляет — xxh_u64 v2 = seed + XXH_PRIME64_2;
1908   Объявляет — xxh_u64 v3 = seed + 0;
1909   Объявляет — xxh_u64 v4 = seed - XXH_PRIME64_1;
1911   Тело цикла — do
1912     Записывает в v1 значение XXH64_round(v1, XXH_get64bits(input))
1912     Обновляет input операцией += с 8
1913     Записывает в v2 значение XXH64_round(v2, XXH_get64bits(input))
1913     Обновляет input операцией += с 8
1914     Записывает в v3 значение XXH64_round(v3, XXH_get64bits(input))
1914     Обновляет input операцией += с 8
1915     Записывает в v4 значение XXH64_round(v4, XXH_get64bits(input))
1915     Обновляет input операцией += с 8
1911   Условие продолжения — (input<=limit)
1918   Записывает в h64 значение XXH_rotl64(v1, 1) + XXH_rotl64(v2, 7) + XXH_rotl64(v3, 12) + XXH_rotl64(v4, 18)
1919   Записывает в h64 значение XXH64_mergeRound(h64, v1)
1920   Записывает в h64 значение XXH64_mergeRound(h64, v2)
1921   Записывает в h64 значение XXH64_mergeRound(h64, v3)
1922   Записывает в h64 значение XXH64_mergeRound(h64, v4)
1924 Иначе
1925   Записывает в h64 значение seed + XXH_PRIME64_5
1928 Обновляет h64 операцией += с (xxh_u64) len
1930 Возвращает XXH64_finalize(h64, input, len, align)
```

<a id="sym-2106520"></a>

## XXH64

Source/ThirdParty/xxhash/xxhash.h, строка 1934 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH64(const void * input,size_t len,XXH64_hash_t seed)
```

Границы Ctags · строки 1934–1953

```
1936 Ветка препроцессора — #if 0
1938   Объявляет — XXH64_state_t state;
1939   Вызывает XXH64_reset(&state, seed)
1940   Вызывает XXH64_update(&state, (const xxh_u8*)input, len)
1941   Возвращает XXH64_digest(&state)
1943   Ветка препроцессора — #else
1945     Если (XXH_FORCE_ALIGN_CHECK)
1946       Если ((((size_t)input) & 7)==0)
1947         Возвращает XXH64_endian_align((const xxh_u8*)input, len, seed, XXH_aligned)
1950     Возвращает XXH64_endian_align((const xxh_u8*)input, len, seed, XXH_unaligned)
```

<a id="sym-2106521"></a>

## XXH64_createState

Source/ThirdParty/xxhash/xxhash.h, строка 1957 · function

```
XXH_PUBLIC_API XXH64_state_t * XXH64_createState(void)
```

Границы Ctags · строки 1957–1960

```
1959 Возвращает (XXH64_state_t*)XXH_malloc(sizeof(XXH64_state_t))
```

<a id="sym-2106522"></a>

## XXH64_freeState

Source/ThirdParty/xxhash/xxhash.h, строка 1961 · function

```
XXH_PUBLIC_API XXH_errorcode XXH64_freeState(XXH64_state_t * statePtr)
```

AST · строки 1961–1965

```
1963 Вызывает XXH_free(statePtr)
1964 Возвращает XXH_OK
```

<a id="sym-2106523"></a>

## XXH64_copyState

Source/ThirdParty/xxhash/xxhash.h, строка 1967 · function

```
XXH_PUBLIC_API void XXH64_copyState(XXH64_state_t * dstState,const XXH64_state_t * srcState)
```

AST · строки 1967–1970

```
1969 Вызывает memcpy(dstState, srcState, sizeof(*dstState))
```

<a id="sym-2106524"></a>

## XXH64_reset

Source/ThirdParty/xxhash/xxhash.h, строка 1972 · function

```
XXH_PUBLIC_API XXH_errorcode XXH64_reset(XXH64_state_t * statePtr,XXH64_hash_t seed)
```

AST · строки 1972–1983

```
1974 Объявляет — XXH64_state_t state;
1975 Вызывает memset(&state, 0, sizeof(state))
1976 Записывает в state.v1 значение seed + XXH_PRIME64_1 + XXH_PRIME64_2
1977 Записывает в state.v2 значение seed + XXH_PRIME64_2
1978 Записывает в state.v3 значение seed + 0
1979 Записывает в state.v4 значение seed - XXH_PRIME64_1
1981 Вызывает memcpy(statePtr, &state, sizeof(state) - sizeof(state.reserved64))
1982 Возвращает XXH_OK
```

<a id="sym-2106525"></a>

## XXH64_update

Source/ThirdParty/xxhash/xxhash.h, строка 1986 · function

```
XXH_PUBLIC_API XXH_errorcode XXH64_update(XXH64_state_t * state,const void * input,size_t len)
```

AST с фрагментами · строки 1986–2043

```
1988 Если (input==NULL)
1988   Операция — 
1989 Ветка препроцессора — #if defined(XXH_ACCEPT_NULL_INPUT_POINTER) && (XXH_ACCEPT_NULL_INPUT_POINTER>=1)
1990   Возвращает XXH_OK
1991   Ветка препроцессора — #else
1992     Возвращает XXH_ERROR
1995 Объявляет — const xxh_u8* p = (const xxh_u8*)input;
1996 Объявляет — const xxh_u8* const bEnd = p + len;
1998 Обновляет state->total_len операцией += с len
2000 Если (state->memsize + len < 32)
2001   Вызывает XXH_memcpy(((xxh_u8*)state->mem64) + state->memsize, input, len)
2002   Обновляет state->memsize операцией += с (xxh_u32)len
2003   Возвращает XXH_OK
2006 Если (state->memsize)
2007   Вызывает XXH_memcpy(((xxh_u8*)state->mem64) + state->memsize, input, 32-state->memsize)
2008   Записывает в state->v1 значение XXH64_round(state->v1, XXH_readLE64(state->mem64+0))
2009   Записывает в state->v2 значение XXH64_round(state->v2, XXH_readLE64(state->mem64+1))
2010   Записывает в state->v3 значение XXH64_round(state->v3, XXH_readLE64(state->mem64+2))
2011   Записывает в state->v4 значение XXH64_round(state->v4, XXH_readLE64(state->mem64+3))
2012   Обновляет p операцией += с 32-state->memsize
2013   Записывает в state->memsize значение 0
2016 Если (p+32 <= bEnd)
2017   Объявляет — const xxh_u8* const limit = bEnd - 32;
2018   Объявляет — xxh_u64 v1 = state->v1;
2019   Объявляет — xxh_u64 v2 = state->v2;
2020   Объявляет — xxh_u64 v3 = state->v3;
2021   Объявляет — xxh_u64 v4 = state->v4;
2023   Тело цикла — do
2024     Записывает в v1 значение XXH64_round(v1, XXH_readLE64(p))
2024     Обновляет p операцией += с 8
2025     Записывает в v2 значение XXH64_round(v2, XXH_readLE64(p))
2025     Обновляет p операцией += с 8
2026     Записывает в v3 значение XXH64_round(v3, XXH_readLE64(p))
2026     Обновляет p операцией += с 8
2027     Записывает в v4 значение XXH64_round(v4, XXH_readLE64(p))
2027     Обновляет p операцией += с 8
2023   Условие продолжения — (p<=limit)
2030   Записывает в state->v1 значение v1
2031   Записывает в state->v2 значение v2
2032   Записывает в state->v3 значение v3
2033   Записывает в state->v4 значение v4
2036 Если (p < bEnd)
2037   Вызывает XXH_memcpy(state->mem64, p, (size_t)(bEnd-p))
2038   Записывает в state->memsize значение (unsigned)(bEnd-p)
2042 Возвращает XXH_OK
```

<a id="sym-2106526"></a>

## XXH64_digest

Source/ThirdParty/xxhash/xxhash.h, строка 2046 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH64_digest(const XXH64_state_t * state)
```

AST · строки 2046–2068

```
2048 Объявляет — xxh_u64 h64;
2050 Если (state->total_len >= 32)
2051   Объявляет — xxh_u64 const v1 = state->v1;
2052   Объявляет — xxh_u64 const v2 = state->v2;
2053   Объявляет — xxh_u64 const v3 = state->v3;
2054   Объявляет — xxh_u64 const v4 = state->v4;
2056   Записывает в h64 значение XXH_rotl64(v1, 1) + XXH_rotl64(v2, 7) + XXH_rotl64(v3, 12) + XXH_rotl64(v4, 18)
2057   Записывает в h64 значение XXH64_mergeRound(h64, v1)
2058   Записывает в h64 значение XXH64_mergeRound(h64, v2)
2059   Записывает в h64 значение XXH64_mergeRound(h64, v3)
2060   Записывает в h64 значение XXH64_mergeRound(h64, v4)
2061 Иначе
2062   Записывает в h64 значение state->v3 /*seed*/ + XXH_PRIME64_5
2065 Обновляет h64 операцией += с (xxh_u64) state->total_len
2067 Возвращает XXH64_finalize(h64, (const xxh_u8*)state->mem64, (size_t)state->total_len, XXH_aligned)
```

<a id="sym-2106527"></a>

## XXH64_canonicalFromHash

Source/ThirdParty/xxhash/xxhash.h, строка 2073 · function

```
XXH_PUBLIC_API void XXH64_canonicalFromHash(XXH64_canonical_t * dst,XXH64_hash_t hash)
```

AST · строки 2073–2078

```
2075 Вызывает XXH_STATIC_ASSERT(sizeof(XXH64_canonical_t) == sizeof(XXH64_hash_t))
2076 Если (XXH_CPU_LITTLE_ENDIAN)
2076   Записывает в hash значение XXH_swap64(hash)
2077 Вызывает memcpy(dst, &hash, sizeof(*dst))
```

<a id="sym-2106528"></a>

## XXH64_hashFromCanonical

Source/ThirdParty/xxhash/xxhash.h, строка 2080 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH64_hashFromCanonical(const XXH64_canonical_t * src)
```

Возвращает результат XXH_readBE64 с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2080–2083

```
2082 Возвращает XXH_readBE64(src)
```

<a id="sym-2106529"></a>

## XXH_vec_revb

Source/ThirdParty/xxhash/xxhash.h, строка 2436 · function

```
XXH_FORCE_INLINE xxh_u64x2 XXH_vec_revb(xxh_u64x2 val)
```

AST · строки 2436–2441

```
2438 Объявляет — xxh_u8x16 const vByteSwap = { 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01, 0x00, 0x0F, 0x0E, 0x0D, 0x0C, 0x0B, 0x0A, 0x09, 0x08 };
2440 Возвращает vec_perm(val, val, vByteSwap)
```

<a id="sym-2106530"></a>

## XXH_vec_loadu

Source/ThirdParty/xxhash/xxhash.h, строка 2448 · function

```
XXH_FORCE_INLINE xxh_u64x2 XXH_vec_loadu(const void * ptr)
```

AST · строки 2448–2456

```
2450 Объявляет — xxh_u64x2 ret;
2451 Вызывает memcpy(&ret, ptr, sizeof(xxh_u64x2))
2452 Ветка препроцессора — # if XXH_VSX_BE
2453   Записывает в ret значение XXH_vec_revb(ret)
2455 Возвращает ret
```

<a id="sym-2106531"></a>

## XXH_vec_mulo

Source/ThirdParty/xxhash/xxhash.h, строка 2475 · function

```
XXH_FORCE_INLINE xxh_u64x2 XXH_vec_mulo(xxh_u32x4 a,xxh_u32x4 b)
```

AST · строки 2475–2480

```
2477 Объявляет — xxh_u64x2 result;
2478 Операция — __asm__("vmulouw %0, %1, %2" : "=v" (result) : "v" (a), "v" (b))
2479 Возвращает result
```

<a id="sym-2106532"></a>

## XXH_vec_mule

Source/ThirdParty/xxhash/xxhash.h, строка 2481 · function

```
XXH_FORCE_INLINE xxh_u64x2 XXH_vec_mule(xxh_u32x4 a,xxh_u32x4 b)
```

AST · строки 2481–2486

```
2483 Объявляет — xxh_u64x2 result;
2484 Операция — __asm__("vmuleuw %0, %1, %2" : "=v" (result) : "v" (a), "v" (b))
2485 Возвращает result
```

<a id="sym-2106533"></a>

## XXH_mult64to128

Source/ThirdParty/xxhash/xxhash.h, строка 2574 · function

```
XXH128_hash_t XXH_mult64to128(xxh_u64 lhs,xxh_u64 rhs)
```

AST · строки 2574–2680

```
2591 Ветка препроцессора — #if defined(__GNUC__) && !defined(__wasm__) \
2595   Объявляет — __uint128_t const product = (__uint128_t)lhs * (__uint128_t)rhs;
2596   Объявляет — XXH128_hash_t r128;
2597   Записывает в r128.low64 значение (xxh_u64)(product)
2598   Записывает в r128.high64 значение (xxh_u64)(product >> 64)
2599   Возвращает r128
2608   Ветка препроцессора — #elif defined(_M_X64) || defined(_M_IA64)
2610     Ветка препроцессора — #ifndef _MSC_VER
2611       Операция — # pragma intrinsic(_umul128)
2613     Объявляет — xxh_u64 product_high;
2614     Объявляет — xxh_u64 const product_low = _umul128(lhs, rhs, &product_high);
2615     Объявляет — XXH128_hash_t r128;
2616     Записывает в r128.low64 значение product_low
2617     Записывает в r128.high64 значение product_high
2618     Возвращает r128
2620     Ветка препроцессора — #else
2665       Объявляет — xxh_u64 const lo_lo = XXH_mult32to64(lhs & 0xFFFFFFFF, rhs & 0xFFFFFFFF);
2666       Объявляет — xxh_u64 const hi_lo = XXH_mult32to64(lhs >> 32, rhs & 0xFFFFFFFF);
2667       Объявляет — xxh_u64 const lo_hi = XXH_mult32to64(lhs & 0xFFFFFFFF, rhs >> 32);
2668       Объявляет — xxh_u64 const hi_hi = XXH_mult32to64(lhs >> 32, rhs >> 32);
2671       Объявляет — xxh_u64 const cross = (lo_lo >> 32) + (hi_lo & 0xFFFFFFFF) + lo_hi;
2672       Объявляет — xxh_u64 const upper = (hi_lo >> 32) + (cross >> 32) + hi_hi;
2673       Объявляет — xxh_u64 const lower = (cross << 32) | (lo_lo & 0xFFFFFFFF);
2675       Объявляет — XXH128_hash_t r128;
2676       Записывает в r128.low64 значение lower
2677       Записывает в r128.high64 значение upper
2678       Возвращает r128
```

<a id="sym-2106534"></a>

## XXH3_mul128_fold64

Source/ThirdParty/xxhash/xxhash.h, строка 2689 · function

```
xxh_u64 XXH3_mul128_fold64(xxh_u64 lhs,xxh_u64 rhs)
```

AST · строки 2689–2693

```
2691 Объявляет — XXH128_hash_t product = XXH_mult64to128(lhs, rhs);
2692 Возвращает product.low64 ^ product.high64
```

<a id="sym-2106535"></a>

## XXH_xorshift64

Source/ThirdParty/xxhash/xxhash.h, строка 2696 · function

```
XXH_FORCE_INLINE xxh_u64 XXH_xorshift64(xxh_u64 v64,int shift)
```

AST · строки 2696–2700

```
2698 Вызывает XXH_ASSERT(0 <= shift && shift < 64)
2699 Возвращает v64 ^ (v64 >> shift)
```

<a id="sym-2106536"></a>

## XXH3_avalanche

Source/ThirdParty/xxhash/xxhash.h, строка 2706 · function

```
XXH64_hash_t XXH3_avalanche(xxh_u64 h64)
```

AST · строки 2706–2712

```
2708 Записывает в h64 значение XXH_xorshift64(h64, 37)
2709 Обновляет h64 операцией *= с 0x165667919E3779F9ULL
2710 Записывает в h64 значение XXH_xorshift64(h64, 32)
2711 Возвращает h64
```

<a id="sym-2106537"></a>

## XXH3_rrmxmx

Source/ThirdParty/xxhash/xxhash.h, строка 2719 · function

```
XXH64_hash_t XXH3_rrmxmx(xxh_u64 h64,xxh_u64 len)
```

AST · строки 2719–2727

```
2722 Обновляет h64 операцией ^= с XXH_rotl64(h64, 49) ^ XXH_rotl64(h64, 24)
2723 Обновляет h64 операцией *= с 0x9FB21C651E98DF25ULL
2724 Обновляет h64 операцией ^= с (h64 >> 35) + len
2725 Обновляет h64 операцией *= с 0x9FB21C651E98DF25ULL
2726 Возвращает XXH_xorshift64(h64, 28)
```

<a id="sym-2106538"></a>

## XXH3_len_1to3_64b

Source/ThirdParty/xxhash/xxhash.h, строка 2764 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_len_1to3_64b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 2764–2783

```
2766 Вызывает XXH_ASSERT(input != NULL)
2767 Вызывает XXH_ASSERT(1 <= len && len <= 3)
2768 Вызывает XXH_ASSERT(secret != NULL)
2774 Объявляет — xxh_u8 const c1 = input[0];
2775 Объявляет — xxh_u8 const c2 = input[len >> 1];
2776 Объявляет — xxh_u8 const c3 = input[len - 1];
2777 Объявляет — xxh_u32 const combined = ((xxh_u32)c1 << 16) | ((xxh_u32)c2 << 24) | ((xxh_u32)c3 << 0) | ((xxh_u32)len << 8);
2779 Объявляет — xxh_u64 const bitflip = (XXH_readLE32(secret) ^ XXH_readLE32(secret+4)) + seed;
2780 Объявляет — xxh_u64 const keyed = (xxh_u64)combined ^ bitflip;
2781 Возвращает XXH64_avalanche(keyed)
```

<a id="sym-2106539"></a>

## XXH3_len_4to8_64b

Source/ThirdParty/xxhash/xxhash.h, строка 2786 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_len_4to8_64b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 2786–2799

```
2788 Вызывает XXH_ASSERT(input != NULL)
2789 Вызывает XXH_ASSERT(secret != NULL)
2790 Вызывает XXH_ASSERT(4 <= len && len < 8)
2791 Обновляет seed операцией ^= с (xxh_u64)XXH_swap32((xxh_u32)seed) << 32
2792 Объявляет — xxh_u32 const input1 = XXH_readLE32(input);
2793 Объявляет — xxh_u32 const input2 = XXH_readLE32(input + len - 4);
2794 Объявляет — xxh_u64 const bitflip = (XXH_readLE64(secret+8) ^ XXH_readLE64(secret+16)) - seed;
2795 Объявляет — xxh_u64 const input64 = input2 + (((xxh_u64)input1) << 32);
2796 Объявляет — xxh_u64 const keyed = input64 ^ bitflip;
2797 Возвращает XXH3_rrmxmx(keyed, len)
```

<a id="sym-2106540"></a>

## XXH3_len_9to16_64b

Source/ThirdParty/xxhash/xxhash.h, строка 2802 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_len_9to16_64b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 2802–2816

```
2804 Вызывает XXH_ASSERT(input != NULL)
2805 Вызывает XXH_ASSERT(secret != NULL)
2806 Вызывает XXH_ASSERT(8 <= len && len <= 16)
2807 Объявляет — xxh_u64 const bitflip1 = (XXH_readLE64(secret+24) ^ XXH_readLE64(secret+32)) + seed;
2808 Объявляет — xxh_u64 const bitflip2 = (XXH_readLE64(secret+40) ^ XXH_readLE64(secret+48)) - seed;
2809 Объявляет — xxh_u64 const input_lo = XXH_readLE64(input) ^ bitflip1;
2810 Объявляет — xxh_u64 const input_hi = XXH_readLE64(input + len - 8) ^ bitflip2;
2811 Объявляет — xxh_u64 const acc = len + XXH_swap64(input_lo) + input_hi + XXH3_mul128_fold64(input_lo, input_hi);
2814 Возвращает XXH3_avalanche(acc)
```

<a id="sym-2106541"></a>

## XXH3_len_0to16_64b

Source/ThirdParty/xxhash/xxhash.h, строка 2819 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_len_0to16_64b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 2819–2827

```
2821 Вызывает XXH_ASSERT(len <= 16)
2822 Если (XXH_likely(len > 8))
2822   Возвращает XXH3_len_9to16_64b(input, len, secret, seed)
2823 Если (XXH_likely(len >= 4))
2823   Возвращает XXH3_len_4to8_64b(input, len, secret, seed)
2824 Если (len)
2824   Возвращает XXH3_len_1to3_64b(input, len, secret, seed)
2825 Возвращает XXH64_avalanche(seed ^ (XXH_readLE64(secret+56) ^ XXH_readLE64(secret+64)))
```

<a id="sym-2106542"></a>

## XXH3_mix16B

Source/ThirdParty/xxhash/xxhash.h, строка 2855 · function

```
XXH_FORCE_INLINE xxh_u64 XXH3_mix16B(const xxh_u8 * XXH_RESTRICT input,const xxh_u8 * XXH_RESTRICT secret,xxh_u64 seed64)
```

AST · строки 2855–2885

```
2858 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__) /* GCC, not Clang */ \
2876   Операция — __asm__ ("" : "+r" (seed64))
2878 Объявляет — xxh_u64 const input_lo = XXH_readLE64(input);
2879 Объявляет — xxh_u64 const input_hi = XXH_readLE64(input+8);
2880 Возвращает XXH3_mul128_fold64( input_lo ^ (XXH_readLE64(secret) + seed64), input_hi ^ (XXH_readLE64(secret+8) - seed64) )
```

<a id="sym-2106543"></a>

## XXH3_len_17to128_64b

Source/ThirdParty/xxhash/xxhash.h, строка 2889 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_len_17to128_64b(const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize,XXH64_hash_t seed)
```

AST · строки 2889–2914

```
2893 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
2893 Операция — (void)secretSize
2894 Вызывает XXH_ASSERT(16 < len && len <= 128)
2896 Объявляет — xxh_u64 acc = len * XXH_PRIME64_1;
2897 Если (len > 32)
2898   Если (len > 64)
2899     Если (len > 96)
2900       Обновляет acc операцией += с XXH3_mix16B(input+48, secret+96, seed)
2901       Обновляет acc операцией += с XXH3_mix16B(input+len-64, secret+112, seed)
2903     Обновляет acc операцией += с XXH3_mix16B(input+32, secret+64, seed)
2904     Обновляет acc операцией += с XXH3_mix16B(input+len-48, secret+80, seed)
2906   Обновляет acc операцией += с XXH3_mix16B(input+16, secret+32, seed)
2907   Обновляет acc операцией += с XXH3_mix16B(input+len-32, secret+48, seed)
2909 Обновляет acc операцией += с XXH3_mix16B(input+0, secret+0, seed)
2910 Обновляет acc операцией += с XXH3_mix16B(input+len-16, secret+16, seed)
2912 Возвращает XXH3_avalanche(acc)
```

<a id="sym-2106544"></a>

## XXH3_len_129to240_64b

Source/ThirdParty/xxhash/xxhash.h, строка 2919 · function

```
XXH_NO_INLINE XXH64_hash_t XXH3_len_129to240_64b(const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize,XXH64_hash_t seed)
```

AST · строки 2919–2969

```
2923 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
2923 Операция — (void)secretSize
2924 Вызывает XXH_ASSERT(128 < len && len <= XXH3_MIDSIZE_MAX)
2926 Операция — #define XXH3_MIDSIZE_STARTOFFSET 3
2927 Операция — #define XXH3_MIDSIZE_LASTOFFSET 17
2929 Объявляет — xxh_u64 acc = len * XXH_PRIME64_1;
2930 Объявляет — int const nbRounds = (int)len / 16;
2931 Объявляет — int i;
2932 Цикл — for (i=0; i<8; i++)
2933   Обновляет acc операцией += с XXH3_mix16B(input+(16*i), secret+(16*i), seed)
2935 Записывает в acc значение XXH3_avalanche(acc)
2936 Вызывает XXH_ASSERT(nbRounds >= 8)
2937 Ветка препроцессора — #if defined(__clang__) /* Clang */ \
2960   Операция — #pragma clang loop vectorize(disable)
2962 Цикл — for (i=8 ; i < nbRounds; i++)
2963   Обновляет acc операцией += с XXH3_mix16B(input+(16*i), secret+(16*(i-8)) + XXH3_MIDSIZE_STARTOFFSET, seed)
2966 Обновляет acc операцией += с XXH3_mix16B(input + len - 16, secret + XXH3_SECRET_SIZE_MIN - XXH3_MIDSIZE_LASTOFFSET, seed)
2967 Возвращает XXH3_avalanche(acc)
```

<a id="sym-2106545"></a>

## XXH_writeLE64

Source/ThirdParty/xxhash/xxhash.h, строка 2983 · function

```
XXH_FORCE_INLINE void XXH_writeLE64(void * dst,xxh_u64 v64)
```

AST · строки 2983–2987

```
2985 Если (!XXH_CPU_LITTLE_ENDIAN)
2985   Записывает в v64 значение XXH_swap64(v64)
2986 Вызывает memcpy(dst, &v64, sizeof(v64))
```

<a id="sym-2106546"></a>

## XXH3_accumulate_512_avx512

Source/ThirdParty/xxhash/xxhash.h, строка 3033 · function

```
XXH_FORCE_INLINE XXH_TARGET_AVX512 void XXH3_accumulate_512_avx512(void * XXH_RESTRICT acc,const void * XXH_RESTRICT input,const void * XXH_RESTRICT secret)
```

AST с фрагментами · строки 3033–3058

```
3037 Вызывает XXH_ALIGN(64)
3037 Объявляет — __m512i* const xacc = (__m512i *) acc;
3038 Вызывает XXH_ASSERT((((size_t)acc) & 63) == 0)
3039 Вызывает XXH_STATIC_ASSERT(XXH_STRIPE_LEN == sizeof(__m512i))
3043 Объявляет — __m512i const data_vec = _mm512_loadu_si512 (input);
3045 Объявляет — __m512i const key_vec = _mm512_loadu_si512 (secret);
3047 Объявляет — __m512i const data_key = _mm512_xor_si512 (data_vec, key_vec);
3049 Объявляет — __m512i const data_key_lo = _mm512_shuffle_epi32 (data_key, (_MM_PERM_ENUM)_MM_SHUFFLE(0, 3, 0, 1));
3051 Объявляет — __m512i const product = _mm512_mul_epu32 (data_key, data_key_lo);
3053 Объявляет — __m512i const data_swap = _mm512_shuffle_epi32(data_vec, (_MM_PERM_ENUM)_MM_SHUFFLE(1, 0, 3, 2));
3054 Объявляет — __m512i const sum = _mm512_add_epi64(*xacc, data_swap);
3056 Записывает в *xacc значение _mm512_add_epi64(product, sum)
```

<a id="sym-2106547"></a>

## XXH3_scrambleAcc_avx512

Source/ThirdParty/xxhash/xxhash.h, строка 3082 · function

```
XXH_FORCE_INLINE XXH_TARGET_AVX512 void XXH3_scrambleAcc_avx512(void * XXH_RESTRICT acc,const void * XXH_RESTRICT secret)
```

AST с фрагментами · строки 3082–3103

```
3084 Вызывает XXH_ASSERT((((size_t)acc) & 63) == 0)
3085 Вызывает XXH_STATIC_ASSERT(XXH_STRIPE_LEN == sizeof(__m512i))
3086 Вызывает XXH_ALIGN(64)
3086 Объявляет — __m512i* const xacc = (__m512i*) acc;
3087 Объявляет — const __m512i prime32 = _mm512_set1_epi32((int)XXH_PRIME32_1);
3090 Объявляет — __m512i const acc_vec = *xacc;
3091 Объявляет — __m512i const shifted = _mm512_srli_epi64 (acc_vec, 47);
3092 Объявляет — __m512i const data_vec = _mm512_xor_si512 (acc_vec, shifted);
3094 Объявляет — __m512i const key_vec = _mm512_loadu_si512 (secret);
3095 Объявляет — __m512i const data_key = _mm512_xor_si512 (data_vec, key_vec);
3098 Объявляет — __m512i const data_key_hi = _mm512_shuffle_epi32 (data_key, (_MM_PERM_ENUM)_MM_SHUFFLE(0, 3, 0, 1));
3099 Объявляет — __m512i const prod_lo = _mm512_mul_epu32 (data_key, prime32);
3100 Объявляет — __m512i const prod_hi = _mm512_mul_epu32 (data_key_hi, prime32);
3101 Записывает в *xacc значение _mm512_add_epi64(prod_lo, _mm512_slli_epi64(prod_hi, 32))
```

<a id="sym-2106548"></a>

## XXH3_initCustomSecret_avx512

Source/ThirdParty/xxhash/xxhash.h, строка 3106 · function

```
XXH_FORCE_INLINE XXH_TARGET_AVX512 void XXH3_initCustomSecret_avx512(void * XXH_RESTRICT customSecret,xxh_u64 seed64)
```

AST с фрагментами · строки 3106–3128

```
3108 Вызывает XXH_STATIC_ASSERT((XXH_SECRET_DEFAULT_SIZE & 63) == 0)
3109 Вызывает XXH_STATIC_ASSERT(XXH_SEC_ALIGN == 64)
3110 Вызывает XXH_ASSERT(((size_t)customSecret & 63) == 0)
3111 Операция — (void)(&XXH_writeLE64)
3112 Объявляет — int const nbRounds = XXH_SECRET_DEFAULT_SIZE / sizeof(__m512i);
3113 Объявляет — __m512i const seed = _mm512_mask_set1_epi64(_mm512_set1_epi64((xxh_i64)seed64), 0xAA, -(xxh_i64)seed64);
3115 Вызывает XXH_ALIGN(64)
3115 Объявляет — const __m512i* const src = (const __m512i*) XXH3_kSecret;
3116 Вызывает XXH_ALIGN(64)
3116 Объявляет — __m512i* const dest = ( __m512i*) customSecret;
3117 Объявляет — int i;
3118 Цикл — for (i=0; i < nbRounds; ++i)
3121   Объявляет — union { XXH_ALIGN(64) const __m512i* cp; XXH_ALIGN(64) void* p; } remote_const_void;
3125   Записывает в remote_const_void.cp значение src + i
3126   Записывает в dest[i] значение _mm512_add_epi64(_mm512_stream_load_si512(remote_const_void.p), seed)
```

<a id="sym-2106549"></a>

## XXH3_accumulate_512_avx2

Source/ThirdParty/xxhash/xxhash.h, строка 3139 · function

```
XXH_FORCE_INLINE XXH_TARGET_AVX2 void XXH3_accumulate_512_avx2(void * XXH_RESTRICT acc,const void * XXH_RESTRICT input,const void * XXH_RESTRICT secret)
```

AST с фрагментами · строки 3139–3170

```
3143 Вызывает XXH_ASSERT((((size_t)acc) & 31) == 0)
3144 Вызывает XXH_ALIGN(32)
3144 Объявляет — __m256i* const xacc = (__m256i *) acc;
3147 Объявляет — const __m256i* const xinput = (const __m256i *) input;
3150 Объявляет — const __m256i* const xsecret = (const __m256i *) secret;
3152 Объявляет — size_t i;
3153 Цикл — for (i=0; i < XXH_STRIPE_LEN/sizeof(__m256i); i++)
3155   Объявляет — __m256i const data_vec = _mm256_loadu_si256 (xinput+i);
3157   Объявляет — __m256i const key_vec = _mm256_loadu_si256 (xsecret+i);
3159   Объявляет — __m256i const data_key = _mm256_xor_si256 (data_vec, key_vec);
3161   Объявляет — __m256i const data_key_lo = _mm256_shuffle_epi32 (data_key, _MM_SHUFFLE(0, 3, 0, 1));
3163   Объявляет — __m256i const product = _mm256_mul_epu32 (data_key, data_key_lo);
3165   Объявляет — __m256i const data_swap = _mm256_shuffle_epi32(data_vec, _MM_SHUFFLE(1, 0, 3, 2));
3166   Объявляет — __m256i const sum = _mm256_add_epi64(xacc[i], data_swap);
3168   Записывает в xacc[i] значение _mm256_add_epi64(product, sum)
```

<a id="sym-2106550"></a>

## XXH3_scrambleAcc_avx2

Source/ThirdParty/xxhash/xxhash.h, строка 3173 · function

```
XXH_FORCE_INLINE XXH_TARGET_AVX2 void XXH3_scrambleAcc_avx2(void * XXH_RESTRICT acc,const void * XXH_RESTRICT secret)
```

AST с фрагментами · строки 3173–3199

```
3175 Вызывает XXH_ASSERT((((size_t)acc) & 31) == 0)
3176 Вызывает XXH_ALIGN(32)
3176 Объявляет — __m256i* const xacc = (__m256i*) acc;
3179 Объявляет — const __m256i* const xsecret = (const __m256i *) secret;
3180 Объявляет — const __m256i prime32 = _mm256_set1_epi32((int)XXH_PRIME32_1);
3182 Объявляет — size_t i;
3183 Цикл — for (i=0; i < XXH_STRIPE_LEN/sizeof(__m256i); i++)
3185   Объявляет — __m256i const acc_vec = xacc[i];
3186   Объявляет — __m256i const shifted = _mm256_srli_epi64 (acc_vec, 47);
3187   Объявляет — __m256i const data_vec = _mm256_xor_si256 (acc_vec, shifted);
3189   Объявляет — __m256i const key_vec = _mm256_loadu_si256 (xsecret+i);
3190   Объявляет — __m256i const data_key = _mm256_xor_si256 (data_vec, key_vec);
3193   Объявляет — __m256i const data_key_hi = _mm256_shuffle_epi32 (data_key, _MM_SHUFFLE(0, 3, 0, 1));
3194   Объявляет — __m256i const prod_lo = _mm256_mul_epu32 (data_key, prime32);
3195   Объявляет — __m256i const prod_hi = _mm256_mul_epu32 (data_key_hi, prime32);
3196   Записывает в xacc[i] значение _mm256_add_epi64(prod_lo, _mm256_slli_epi64(prod_hi, 32))
```

<a id="sym-2106551"></a>

## XXH3_initCustomSecret_avx2

Source/ThirdParty/xxhash/xxhash.h, строка 3201 · function

```
XXH_FORCE_INLINE XXH_TARGET_AVX2 void XXH3_initCustomSecret_avx2(void * XXH_RESTRICT customSecret,xxh_u64 seed64)
```

AST с фрагментами · строки 3201–3234

```
3203 Вызывает XXH_STATIC_ASSERT((XXH_SECRET_DEFAULT_SIZE & 31) == 0)
3204 Вызывает XXH_STATIC_ASSERT((XXH_SECRET_DEFAULT_SIZE / sizeof(__m256i)) == 6)
3205 Вызывает XXH_STATIC_ASSERT(XXH_SEC_ALIGN <= 64)
3206 Операция — (void)(&XXH_writeLE64)
3207 Вызывает XXH_PREFETCH(customSecret)
3208 Объявляет — __m256i const seed = _mm256_set_epi64x(-(xxh_i64)seed64, (xxh_i64)seed64, -(xxh_i64)seed64, (xxh_i64)seed64);
3210 Вызывает XXH_ALIGN(64)
3210 Объявляет — const __m256i* const src = (const __m256i*) XXH3_kSecret;
3211 Операция — XXH_ALIGN(64) __m256i* dest = ( __m256i*) customSecret
3213 Ветка препроцессора — # if defined(__GNUC__) || defined(__clang__)
3223   Операция — __asm__("" : "+r" (dest))
3227 Записывает в dest[0] значение _mm256_add_epi64(_mm256_stream_load_si256(src+0), seed)
3228 Записывает в dest[1] значение _mm256_add_epi64(_mm256_stream_load_si256(src+1), seed)
3229 Записывает в dest[2] значение _mm256_add_epi64(_mm256_stream_load_si256(src+2), seed)
3230 Записывает в dest[3] значение _mm256_add_epi64(_mm256_stream_load_si256(src+3), seed)
3231 Записывает в dest[4] значение _mm256_add_epi64(_mm256_stream_load_si256(src+4), seed)
3232 Записывает в dest[5] значение _mm256_add_epi64(_mm256_stream_load_si256(src+5), seed)
```

<a id="sym-2106552"></a>

## XXH3_accumulate_512_sse2

Source/ThirdParty/xxhash/xxhash.h, строка 3245 · function

```
XXH_FORCE_INLINE XXH_TARGET_SSE2 void XXH3_accumulate_512_sse2(void * XXH_RESTRICT acc,const void * XXH_RESTRICT input,const void * XXH_RESTRICT secret)
```

AST с фрагментами · строки 3245–3277

```
3250 Вызывает XXH_ASSERT((((size_t)acc) & 15) == 0)
3251 Вызывает XXH_ALIGN(16)
3251 Объявляет — __m128i* const xacc = (__m128i *) acc;
3254 Объявляет — const __m128i* const xinput = (const __m128i *) input;
3257 Объявляет — const __m128i* const xsecret = (const __m128i *) secret;
3259 Объявляет — size_t i;
3260 Цикл — for (i=0; i < XXH_STRIPE_LEN/sizeof(__m128i); i++)
3262   Объявляет — __m128i const data_vec = _mm_loadu_si128 (xinput+i);
3264   Объявляет — __m128i const key_vec = _mm_loadu_si128 (xsecret+i);
3266   Объявляет — __m128i const data_key = _mm_xor_si128 (data_vec, key_vec);
3268   Объявляет — __m128i const data_key_lo = _mm_shuffle_epi32 (data_key, _MM_SHUFFLE(0, 3, 0, 1));
3270   Объявляет — __m128i const product = _mm_mul_epu32 (data_key, data_key_lo);
3272   Объявляет — __m128i const data_swap = _mm_shuffle_epi32(data_vec, _MM_SHUFFLE(1,0,3,2));
3273   Объявляет — __m128i const sum = _mm_add_epi64(xacc[i], data_swap);
3275   Записывает в xacc[i] значение _mm_add_epi64(product, sum)
```

<a id="sym-2106553"></a>

## XXH3_scrambleAcc_sse2

Source/ThirdParty/xxhash/xxhash.h, строка 3280 · function

```
XXH_FORCE_INLINE XXH_TARGET_SSE2 void XXH3_scrambleAcc_sse2(void * XXH_RESTRICT acc,const void * XXH_RESTRICT secret)
```

AST с фрагментами · строки 3280–3306

```
3282 Вызывает XXH_ASSERT((((size_t)acc) & 15) == 0)
3283 Вызывает XXH_ALIGN(16)
3283 Объявляет — __m128i* const xacc = (__m128i*) acc;
3286 Объявляет — const __m128i* const xsecret = (const __m128i *) secret;
3287 Объявляет — const __m128i prime32 = _mm_set1_epi32((int)XXH_PRIME32_1);
3289 Объявляет — size_t i;
3290 Цикл — for (i=0; i < XXH_STRIPE_LEN/sizeof(__m128i); i++)
3292   Объявляет — __m128i const acc_vec = xacc[i];
3293   Объявляет — __m128i const shifted = _mm_srli_epi64 (acc_vec, 47);
3294   Объявляет — __m128i const data_vec = _mm_xor_si128 (acc_vec, shifted);
3296   Объявляет — __m128i const key_vec = _mm_loadu_si128 (xsecret+i);
3297   Объявляет — __m128i const data_key = _mm_xor_si128 (data_vec, key_vec);
3300   Объявляет — __m128i const data_key_hi = _mm_shuffle_epi32 (data_key, _MM_SHUFFLE(0, 3, 0, 1));
3301   Объявляет — __m128i const prod_lo = _mm_mul_epu32 (data_key, prime32);
3302   Объявляет — __m128i const prod_hi = _mm_mul_epu32 (data_key_hi, prime32);
3303   Записывает в xacc[i] значение _mm_add_epi64(prod_lo, _mm_slli_epi64(prod_hi, 32))
```

<a id="sym-2106554"></a>

## XXH3_initCustomSecret_sse2

Source/ThirdParty/xxhash/xxhash.h, строка 3308 · function

```
XXH_FORCE_INLINE XXH_TARGET_SSE2 void XXH3_initCustomSecret_sse2(void * XXH_RESTRICT customSecret,xxh_u64 seed64)
```

AST с фрагментами · строки 3308–3337

```
3310 Вызывает XXH_STATIC_ASSERT((XXH_SECRET_DEFAULT_SIZE & 15) == 0)
3311 Операция — (void)(&XXH_writeLE64)
3312 Объявляет — int const nbRounds = XXH_SECRET_DEFAULT_SIZE / sizeof(__m128i);
3314 Ветка препроцессора — # if defined(_MSC_VER) && defined(_M_IX86) && _MSC_VER < 1900
3316   Вызывает XXH_ALIGN(16)
3316   Объявляет — const xxh_i64 seed64x2[2] = { (xxh_i64)seed64, -(xxh_i64)seed64 };
3317   Объявляет — __m128i const seed = _mm_load_si128((__m128i const*)seed64x2);
3318   Ветка препроцессора — # else
3319     Объявляет — __m128i const seed = _mm_set_epi64x(-(xxh_i64)seed64, (xxh_i64)seed64);
3321 Объявляет — int i;
3323 Вызывает XXH_ALIGN(64)
3323 Объявляет — const float* const src = (float const*) XXH3_kSecret;
3324 Операция — XXH_ALIGN(XXH_SEC_ALIGN) __m128i* dest = (__m128i*) customSecret
3325 Ветка препроцессора — # if defined(__GNUC__) || defined(__clang__)
3331   Операция — __asm__("" : "+r" (dest))
3334 Цикл — for (i=0; i < nbRounds; ++i)
3335   Записывает в dest[i] значение _mm_add_epi64(_mm_castps_si128(_mm_load_ps(src+i*4)), seed)
```

<a id="sym-2106555"></a>

## XXH3_accumulate_512_neon

Source/ThirdParty/xxhash/xxhash.h, строка 3344 · function

```
XXH_FORCE_INLINE void XXH3_accumulate_512_neon(void * XXH_RESTRICT acc,const void * XXH_RESTRICT input,const void * XXH_RESTRICT secret)
```

AST с фрагментами · строки 3344–3378

```
3348 Вызывает XXH_ASSERT((((size_t)acc) & 15) == 0)
3350 Вызывает XXH_ALIGN(16)
3350 Объявляет — uint64x2_t* const xacc = (uint64x2_t *) acc;
3352 Объявляет — uint8_t const* const xinput = (const uint8_t *) input;
3353 Объявляет — uint8_t const* const xsecret = (const uint8_t *) secret;
3355 Объявляет — size_t i;
3356 Цикл — for (i=0; i < XXH_STRIPE_LEN / sizeof(uint64x2_t); i++)
3358   Объявляет — uint8x16_t data_vec = vld1q_u8(xinput + (i * 16));
3360   Объявляет — uint8x16_t key_vec = vld1q_u8(xsecret + (i * 16));
3361   Объявляет — uint64x2_t data_key;
3362   Объявляет — uint32x2_t data_key_lo, data_key_hi;
3364   Объявляет — uint64x2_t const data64 = vreinterpretq_u64_u8(data_vec);
3365   Объявляет — uint64x2_t const swapped = vextq_u64(data64, data64, 1);
3366   Записывает в xacc[i] значение vaddq_u64 (xacc[i], swapped)
3368   Записывает в data_key значение vreinterpretq_u64_u8(veorq_u8(data_vec, key_vec))
3372   Вызывает XXH_SPLIT_IN_PLACE(data_key, data_key_lo, data_key_hi)
3374   Записывает в xacc[i] значение vmlal_u32 (xacc[i], data_key_lo, data_key_hi)
```

<a id="sym-2106556"></a>

## XXH3_scrambleAcc_neon

Source/ThirdParty/xxhash/xxhash.h, строка 3381 · function

```
XXH_FORCE_INLINE void XXH3_scrambleAcc_neon(void * XXH_RESTRICT acc,const void * XXH_RESTRICT secret)
```

AST · строки 3381–3431

```
3383 Вызывает XXH_ASSERT((((size_t)acc) & 15) == 0)
3385 Объявляет — uint64x2_t* xacc = (uint64x2_t*) acc;
3386 Объявляет — uint8_t const* xsecret = (uint8_t const*) secret;
3387 Объявляет — uint32x2_t prime = vdup_n_u32 (XXH_PRIME32_1);
3389 Объявляет — size_t i;
3390 Цикл — for (i=0; i < XXH_STRIPE_LEN/sizeof(uint64x2_t); i++)
3392   Объявляет — uint64x2_t acc_vec = xacc[i];
3393   Объявляет — uint64x2_t shifted = vshrq_n_u64 (acc_vec, 47);
3394   Объявляет — uint64x2_t data_vec = veorq_u64 (acc_vec, shifted);
3397   Объявляет — uint8x16_t key_vec = vld1q_u8(xsecret + (i * 16));
3398   Объявляет — uint64x2_t data_key = veorq_u64(data_vec, vreinterpretq_u64_u8(key_vec));
3401   Объявляет — uint32x2_t data_key_lo, data_key_hi;
3405   Вызывает XXH_SPLIT_IN_PLACE(data_key, data_key_lo, data_key_hi)
3424   Объявляет — uint64x2_t prod_hi = vmull_u32 (data_key_hi, prime);
3426   Записывает в xacc[i] значение vshlq_n_u64(prod_hi, 32)
3428   Записывает в xacc[i] значение vmlal_u32(xacc[i], data_key_lo, prime)
```

<a id="sym-2106557"></a>

## XXH3_accumulate_512_vsx

Source/ThirdParty/xxhash/xxhash.h, строка 3438 · function

```
XXH_FORCE_INLINE void XXH3_accumulate_512_vsx(void * XXH_RESTRICT acc,const void * XXH_RESTRICT input,const void * XXH_RESTRICT secret)
```

AST · строки 3438–3466

```
3442 Объявляет — xxh_u64x2* const xacc = (xxh_u64x2*) acc;
3443 Объявляет — xxh_u64x2 const* const xinput = (xxh_u64x2 const*) input;
3444 Объявляет — xxh_u64x2 const* const xsecret = (xxh_u64x2 const*) secret;
3445 Объявляет — xxh_u64x2 const v32 = { 32, 32 };
3446 Объявляет — size_t i;
3447 Цикл — for (i = 0; i < XXH_STRIPE_LEN / sizeof(xxh_u64x2); i++)
3449   Объявляет — xxh_u64x2 const data_vec = XXH_vec_loadu(xinput + i);
3451   Объявляет — xxh_u64x2 const key_vec = XXH_vec_loadu(xsecret + i);
3452   Объявляет — xxh_u64x2 const data_key = data_vec ^ key_vec;
3454   Объявляет — xxh_u32x4 const shuffled = (xxh_u32x4)vec_rl(data_key, v32);
3456   Объявляет — xxh_u64x2 const product = XXH_vec_mulo((xxh_u32x4)data_key, shuffled);
3457   Обновляет xacc[i] операцией += с product
3460   Ветка препроцессора — #ifdef __s390x__
3461     Обновляет xacc[i] операцией += с vec_permi(data_vec, data_vec, 2)
3462     Ветка препроцессора — #else
3463       Обновляет xacc[i] операцией += с vec_xxpermdi(data_vec, data_vec, 2)
```

<a id="sym-2106558"></a>

## XXH3_scrambleAcc_vsx

Source/ThirdParty/xxhash/xxhash.h, строка 3469 · function

```
XXH_FORCE_INLINE void XXH3_scrambleAcc_vsx(void * XXH_RESTRICT acc,const void * XXH_RESTRICT secret)
```

AST · строки 3469–3496

```
3471 Вызывает XXH_ASSERT((((size_t)acc) & 15) == 0)
3473 Объявляет — xxh_u64x2* const xacc = (xxh_u64x2*) acc;
3474 Объявляет — const xxh_u64x2* const xsecret = (const xxh_u64x2*) secret;
3476 Объявляет — xxh_u64x2 const v32 = { 32, 32 };
3477 Объявляет — xxh_u64x2 const v47 = { 47, 47 };
3478 Объявляет — xxh_u32x4 const prime = { XXH_PRIME32_1, XXH_PRIME32_1, XXH_PRIME32_1, XXH_PRIME32_1 };
3479 Объявляет — size_t i;
3480 Цикл — for (i = 0; i < XXH_STRIPE_LEN / sizeof(xxh_u64x2); i++)
3482   Объявляет — xxh_u64x2 const acc_vec = xacc[i];
3483   Объявляет — xxh_u64x2 const data_vec = acc_vec ^ (acc_vec >> v47);
3486   Объявляет — xxh_u64x2 const key_vec = XXH_vec_loadu(xsecret + i);
3487   Объявляет — xxh_u64x2 const data_key = data_vec ^ key_vec;
3491   Объявляет — xxh_u64x2 const prod_even = XXH_vec_mule((xxh_u32x4)data_key, prime);
3493   Объявляет — xxh_u64x2 const prod_odd = XXH_vec_mulo((xxh_u32x4)data_key, prime);
3494   Записывает в xacc[i] значение prod_odd + (prod_even << v32)
```

<a id="sym-2106559"></a>

## XXH3_accumulate_512_scalar

Source/ThirdParty/xxhash/xxhash.h, строка 3503 · function

```
XXH_FORCE_INLINE void XXH3_accumulate_512_scalar(void * XXH_RESTRICT acc,const void * XXH_RESTRICT input,const void * XXH_RESTRICT secret)
```

AST с фрагментами · строки 3503–3518

```
3507 Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
3507 Объявляет — xxh_u64* const xacc = (xxh_u64*) acc;
3508 Объявляет — const xxh_u8* const xinput = (const xxh_u8*) input;
3509 Объявляет — const xxh_u8* const xsecret = (const xxh_u8*) secret;
3510 Объявляет — size_t i;
3511 Вызывает XXH_ASSERT(((size_t)acc & (XXH_ACC_ALIGN-1)) == 0)
3512 Цикл — for (i=0; i < XXH_ACC_NB; i++)
3513   Объявляет — xxh_u64 const data_val = XXH_readLE64(xinput + 8*i);
3514   Объявляет — xxh_u64 const data_key = data_val ^ XXH_readLE64(xsecret + i*8);
3515   Обновляет xacc[i ^ 1] операцией += с data_val
3516   Обновляет xacc[i] операцией += с XXH_mult32to64(data_key & 0xFFFFFFFF, data_key >> 32)
```

<a id="sym-2106560"></a>

## XXH3_scrambleAcc_scalar

Source/ThirdParty/xxhash/xxhash.h, строка 3521 · function

```
XXH_FORCE_INLINE void XXH3_scrambleAcc_scalar(void * XXH_RESTRICT acc,const void * XXH_RESTRICT secret)
```

AST с фрагментами · строки 3521–3535

```
3523 Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
3523 Объявляет — xxh_u64* const xacc = (xxh_u64*) acc;
3524 Объявляет — const xxh_u8* const xsecret = (const xxh_u8*) secret;
3525 Объявляет — size_t i;
3526 Вызывает XXH_ASSERT((((size_t)acc) & (XXH_ACC_ALIGN-1)) == 0)
3527 Цикл — for (i=0; i < XXH_ACC_NB; i++)
3528   Объявляет — xxh_u64 const key64 = XXH_readLE64(xsecret + 8*i);
3529   Объявляет — xxh_u64 acc64 = xacc[i];
3530   Записывает в acc64 значение XXH_xorshift64(acc64, 47)
3531   Обновляет acc64 операцией ^= с key64
3532   Обновляет acc64 операцией *= с XXH_PRIME32_1
3533   Записывает в xacc[i] значение acc64
```

<a id="sym-2106561"></a>

## XXH3_initCustomSecret_scalar

Source/ThirdParty/xxhash/xxhash.h, строка 3538 · function

```
XXH_FORCE_INLINE void XXH3_initCustomSecret_scalar(void * XXH_RESTRICT customSecret,xxh_u64 seed64)
```

AST · строки 3538–3599

```
3545 Объявляет — const xxh_u8* kSecretPtr = XXH3_kSecret;
3546 Вызывает XXH_STATIC_ASSERT((XXH_SECRET_DEFAULT_SIZE & 15) == 0)
3548 Ветка препроцессора — #if defined(__clang__) && defined(__aarch64__)
3577   Операция — __asm__("" : "+r" (kSecretPtr))
3583 Вызывает XXH_ASSERT(kSecretPtr == XXH3_kSecret)
3585 Объявляет — int const nbRounds = XXH_SECRET_DEFAULT_SIZE / 16;
3586 Объявляет — int i;
3587 Цикл — for (i=0; i < nbRounds; i++)
3594   Объявляет — xxh_u64 lo = XXH_readLE64(kSecretPtr + 16*i) + seed64;
3595   Объявляет — xxh_u64 hi = XXH_readLE64(kSecretPtr + 16*i + 8) - seed64;
3596   Вызывает XXH_writeLE64((xxh_u8*)customSecret + 16*i, lo)
3597   Вызывает XXH_writeLE64((xxh_u8*)customSecret + 16*i + 8, hi)
```

<a id="sym-2106562"></a>

## XXH3_accumulate

Source/ThirdParty/xxhash/xxhash.h, строка 3665 · function

```
XXH_FORCE_INLINE void XXH3_accumulate(xxh_u64 * XXH_RESTRICT acc,const xxh_u8 * XXH_RESTRICT input,const xxh_u8 * XXH_RESTRICT secret,size_t nbStripes,XXH3_f_accumulate_512 f_acc512)
```

Границы Ctags · строки 3665–3679

```
3671 Объявляет — size_t n;
3672 Цикл — for (n = 0; n < nbStripes; n++ )
3673   Объявляет — const xxh_u8* const in = input + n*XXH_STRIPE_LEN;
3674   Вызывает XXH_PREFETCH(in + XXH_PREFETCH_DIST)
3675   Вызывает f_acc512(acc, in, secret + n*XXH_SECRET_CONSUME_RATE)
```

<a id="sym-2106563"></a>

## XXH3_hashLong_internal_loop

Source/ThirdParty/xxhash/xxhash.h, строка 3682 · function

```
XXH_FORCE_INLINE void XXH3_hashLong_internal_loop(xxh_u64 * XXH_RESTRICT acc,const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize,XXH3_f_accumulate_512 f_acc512,XXH3_f_scrambleAcc f_scramble)
```

Границы Ctags · строки 3682–3712

```
3688 Объявляет — size_t const nbStripesPerBlock = (secretSize - XXH_STRIPE_LEN) / XXH_SECRET_CONSUME_RATE;
3689 Объявляет — size_t const block_len = XXH_STRIPE_LEN * nbStripesPerBlock;
3690 Объявляет — size_t const nb_blocks = (len - 1) / block_len;
3692 Объявляет — size_t n;
3694 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
3696 Цикл — for (n = 0; n < nb_blocks; n++)
3697   Вызывает XXH3_accumulate(acc, input + n*block_len, secret, nbStripesPerBlock, f_acc512)
3698   Вызывает f_scramble(acc, secret + secretSize - XXH_STRIPE_LEN)
3702 Вызывает XXH_ASSERT(len > XXH_STRIPE_LEN)
3703 Объявляет — size_t const nbStripes = ((len - 1) - (block_len * nb_blocks)) / XXH_STRIPE_LEN;
3704 Вызывает XXH_ASSERT(nbStripes <= (secretSize / XXH_SECRET_CONSUME_RATE))
3705 Вызывает XXH3_accumulate(acc, input + nb_blocks*block_len, secret, nbStripes, f_acc512)
3708 Объявляет — const xxh_u8* const p = input + len - XXH_STRIPE_LEN;
3709 Операция — #define XXH_SECRET_LASTACC_START 7 /* not aligned on 8, last secret is different from acc & scrambler */
3710 Вызывает f_acc512(acc, p, secret + secretSize - XXH_STRIPE_LEN - XXH_SECRET_LASTACC_START)
```

<a id="sym-2106564"></a>

## XXH3_mix2Accs

Source/ThirdParty/xxhash/xxhash.h, строка 3715 · function

```
XXH_FORCE_INLINE xxh_u64 XXH3_mix2Accs(const xxh_u64 * XXH_RESTRICT acc,const xxh_u8 * XXH_RESTRICT secret)
```

AST · строки 3715–3720

```
3717 Возвращает XXH3_mul128_fold64( acc[0] ^ XXH_readLE64(secret), acc[1] ^ XXH_readLE64(secret+8) )
```

<a id="sym-2106565"></a>

## XXH3_mergeAccs

Source/ThirdParty/xxhash/xxhash.h, строка 3723 · function

```
XXH64_hash_t XXH3_mergeAccs(const xxh_u64 * XXH_RESTRICT acc,const xxh_u8 * XXH_RESTRICT secret,xxh_u64 start)
```

AST · строки 3723–3747

```
3725 Объявляет — xxh_u64 result64 = start;
3726 Объявляет — size_t i = 0;
3728 Цикл — for (i = 0; i < 4; i++)
3729   Обновляет result64 операцией += с XXH3_mix2Accs(acc+2*i, secret + 16*i)
3730   Ветка препроцессора — #if defined(__clang__) /* Clang */ \
3742     Операция — __asm__("" : "+r" (result64))
3746 Возвращает XXH3_avalanche(result64)
```

<a id="sym-2106566"></a>

## XXH3_hashLong_64b_internal

Source/ThirdParty/xxhash/xxhash.h, строка 3753 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_hashLong_64b_internal(const void * XXH_RESTRICT input,size_t len,const void * XXH_RESTRICT secret,size_t secretSize,XXH3_f_accumulate_512 f_acc512,XXH3_f_scrambleAcc f_scramble)
```

AST с фрагментами · строки 3753–3768

```
3758 Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
3758 Объявляет — xxh_u64 acc[XXH_ACC_NB] = XXH3_INIT_ACC;
3760 Вызывает XXH3_hashLong_internal_loop(acc, (const xxh_u8*)input, len, (const xxh_u8*)secret, secretSize, f_acc512, f_scramble)
3763 Вызывает XXH_STATIC_ASSERT(sizeof(acc) == 64)
3765 Операция — #define XXH_SECRET_MERGEACCS_START 11
3766 Вызывает XXH_ASSERT(secretSize >= sizeof(acc) + XXH_SECRET_MERGEACCS_START)
3767 Возвращает XXH3_mergeAccs(acc, (const xxh_u8*)secret + XXH_SECRET_MERGEACCS_START, (xxh_u64)len * XXH_PRIME64_1)
```

<a id="sym-2106567"></a>

## XXH3_hashLong_64b_withSecret

Source/ThirdParty/xxhash/xxhash.h, строка 3774 · function

```
XXH_NO_INLINE XXH64_hash_t XXH3_hashLong_64b_withSecret(const void * XXH_RESTRICT input,size_t len,XXH64_hash_t seed64,const xxh_u8 * XXH_RESTRICT secret,size_t secretLen)
```

AST · строки 3774–3779

```
3777 Операция — (void)seed64
3778 Возвращает XXH3_hashLong_64b_internal(input, len, secret, secretLen, XXH3_accumulate_512, XXH3_scrambleAcc)
```

<a id="sym-2106568"></a>

## XXH3_hashLong_64b_default

Source/ThirdParty/xxhash/xxhash.h, строка 3789 · function

```
XXH_NO_INLINE XXH64_hash_t XXH3_hashLong_64b_default(const void * XXH_RESTRICT input,size_t len,XXH64_hash_t seed64,const xxh_u8 * XXH_RESTRICT secret,size_t secretLen)
```

AST · строки 3789–3794

```
3792 Операция — (void)seed64
3792 Операция — (void)secret
3792 Операция — (void)secretLen
3793 Возвращает XXH3_hashLong_64b_internal(input, len, XXH3_kSecret, sizeof(XXH3_kSecret), XXH3_accumulate_512, XXH3_scrambleAcc)
```

<a id="sym-2106569"></a>

## XXH3_hashLong_64b_withSeed_internal

Source/ThirdParty/xxhash/xxhash.h, строка 3808 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_hashLong_64b_withSeed_internal(const void * input,size_t len,XXH64_hash_t seed,XXH3_f_accumulate_512 f_acc512,XXH3_f_scrambleAcc f_scramble,XXH3_f_initCustomSecret f_initSec)
```

AST с фрагментами · строки 3808–3823

```
3814 Если (seed == 0)
3815   Возвращает XXH3_hashLong_64b_internal(input, len, XXH3_kSecret, sizeof(XXH3_kSecret), f_acc512, f_scramble)
3818 Вызывает XXH_ALIGN(XXH_SEC_ALIGN)
3818 Объявляет — xxh_u8 secret[XXH_SECRET_DEFAULT_SIZE];
3819 Вызывает f_initSec(secret, seed)
3820 Возвращает XXH3_hashLong_64b_internal(input, len, secret, sizeof(secret), f_acc512, f_scramble)
```

<a id="sym-2106570"></a>

## XXH3_hashLong_64b_withSeed

Source/ThirdParty/xxhash/xxhash.h, строка 3829 · function

```
XXH_NO_INLINE XXH64_hash_t XXH3_hashLong_64b_withSeed(const void * input,size_t len,XXH64_hash_t seed,const xxh_u8 * secret,size_t secretLen)
```

AST · строки 3829–3835

```
3832 Операция — (void)secret
3832 Операция — (void)secretLen
3833 Возвращает XXH3_hashLong_64b_withSeed_internal(input, len, seed, XXH3_accumulate_512, XXH3_scrambleAcc, XXH3_initCustomSecret)
```

<a id="sym-2106571"></a>

## XXH3_64bits_internal

Source/ThirdParty/xxhash/xxhash.h, строка 3842 · function

```
XXH_FORCE_INLINE XXH64_hash_t XXH3_64bits_internal(const void * XXH_RESTRICT input,size_t len,XXH64_hash_t seed64,const void * XXH_RESTRICT secret,size_t secretLen,XXH3_hashLong64_f f_hashLong)
```

AST · строки 3842–3861

```
3846 Вызывает XXH_ASSERT(secretLen >= XXH3_SECRET_SIZE_MIN)
3854 Если (len <= 16)
3855   Возвращает XXH3_len_0to16_64b((const xxh_u8*)input, len, (const xxh_u8*)secret, seed64)
3856 Если (len <= 128)
3857   Возвращает XXH3_len_17to128_64b((const xxh_u8*)input, len, (const xxh_u8*)secret, secretLen, seed64)
3858 Если (len <= XXH3_MIDSIZE_MAX)
3859   Возвращает XXH3_len_129to240_64b((const xxh_u8*)input, len, (const xxh_u8*)secret, secretLen, seed64)
3860 Возвращает f_hashLong(input, len, seed64, (const xxh_u8*)secret, secretLen)
```

<a id="sym-2106572"></a>

## XXH3_64bits

Source/ThirdParty/xxhash/xxhash.h, строка 3866 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits(const void * input,size_t len)
```

AST · строки 3866–3869

```
3868 Возвращает XXH3_64bits_internal(input, len, 0, XXH3_kSecret, sizeof(XXH3_kSecret), XXH3_hashLong_64b_default)
```

<a id="sym-2106573"></a>

## XXH3_64bits_withSecret

Source/ThirdParty/xxhash/xxhash.h, строка 3872 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_withSecret(const void * input,size_t len,const void * secret,size_t secretSize)
```

Возвращает результат XXH3_64bits_internal с аргументами input, len, 0, secret, secretSize, XXH3_hashLong_64b_withSecret. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3872–3875

```
3874 Возвращает XXH3_64bits_internal(input, len, 0, secret, secretSize, XXH3_hashLong_64b_withSecret)
```

<a id="sym-2106574"></a>

## XXH3_64bits_withSeed

Source/ThirdParty/xxhash/xxhash.h, строка 3878 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_withSeed(const void * input,size_t len,XXH64_hash_t seed)
```

AST · строки 3878–3881

```
3880 Возвращает XXH3_64bits_internal(input, len, seed, XXH3_kSecret, sizeof(XXH3_kSecret), XXH3_hashLong_64b_withSeed)
```

<a id="sym-2106575"></a>

## XXH_alignedMalloc

Source/ThirdParty/xxhash/xxhash.h, строка 3909 · function

```
void * XXH_alignedMalloc(size_t s,size_t align)
```

AST · строки 3909–3935

```
3911 Вызывает XXH_ASSERT(align <= 128 && align >= 8)
3912 Вызывает XXH_ASSERT((align & (align-1)) == 0)
3913 Вызывает XXH_ASSERT(s != 0 && s < (s + align))
3915 Объявляет — xxh_u8* base = (xxh_u8*)XXH_malloc(s + align);
3916 Если (base != NULL)
3923   Объявляет — size_t offset = align - ((size_t)base & (align - 1));
3925   Объявляет — xxh_u8* ptr = base + offset;
3927   Вызывает XXH_ASSERT((size_t)ptr % align == 0)
3930   Записывает в ptr[-1] значение (xxh_u8)offset
3931   Возвращает ptr
3933 Возвращает NULL
```

<a id="sym-2106576"></a>

## XXH_alignedFree

Source/ThirdParty/xxhash/xxhash.h, строка 3940 · function

```
void XXH_alignedFree(void * p)
```

AST · строки 3940–3950

```
3942 Если (p != NULL)
3943   Объявляет — xxh_u8* ptr = (xxh_u8*)p;
3945   Объявляет — xxh_u8 offset = ptr[-1];
3947   Объявляет — xxh_u8* base = ptr - offset;
3948   Вызывает XXH_free(base)
```

<a id="sym-2106577"></a>

## XXH3_createState

Source/ThirdParty/xxhash/xxhash.h, строка 3951 · function

```
XXH_PUBLIC_API XXH3_state_t * XXH3_createState(void)
```

Границы Ctags · строки 3951–3957

```
3953 Объявляет — XXH3_state_t* const state = (XXH3_state_t*)XXH_alignedMalloc(sizeof(XXH3_state_t), 64);
3954 Если (state==NULL)
3954   Возвращает NULL
3955 Вызывает XXH3_INITSTATE(state)
3956 Возвращает state
```

<a id="sym-2106578"></a>

## XXH3_freeState

Source/ThirdParty/xxhash/xxhash.h, строка 3959 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_freeState(XXH3_state_t * statePtr)
```

AST · строки 3959–3963

```
3961 Вызывает XXH_alignedFree(statePtr)
3962 Возвращает XXH_OK
```

<a id="sym-2106579"></a>

## XXH3_copyState

Source/ThirdParty/xxhash/xxhash.h, строка 3966 · function

```
XXH_PUBLIC_API void XXH3_copyState(XXH3_state_t * dst_state,const XXH3_state_t * src_state)
```

AST · строки 3966–3969

```
3968 Вызывает memcpy(dst_state, src_state, sizeof(*dst_state))
```

<a id="sym-2106580"></a>

## XXH3_64bits_reset_internal

Source/ThirdParty/xxhash/xxhash.h, строка 3972 · function

```
void XXH3_64bits_reset_internal(XXH3_state_t * statePtr,XXH64_hash_t seed,const void * secret,size_t secretSize)
```

AST · строки 3972–3995

```
3976 Объявляет — size_t const initStart = offsetof(XXH3_state_t, bufferedSize);
3977 Объявляет — size_t const initLength = offsetof(XXH3_state_t, nbStripesPerBlock) - initStart;
3978 Вызывает XXH_ASSERT(offsetof(XXH3_state_t, nbStripesPerBlock) > initStart)
3979 Вызывает XXH_ASSERT(statePtr != NULL)
3981 Вызывает memset((char*)statePtr + initStart, 0, initLength)
3982 Записывает в statePtr->acc[0] значение XXH_PRIME32_3
3983 Записывает в statePtr->acc[1] значение XXH_PRIME64_1
3984 Записывает в statePtr->acc[2] значение XXH_PRIME64_2
3985 Записывает в statePtr->acc[3] значение XXH_PRIME64_3
3986 Записывает в statePtr->acc[4] значение XXH_PRIME64_4
3987 Записывает в statePtr->acc[5] значение XXH_PRIME32_2
3988 Записывает в statePtr->acc[6] значение XXH_PRIME64_5
3989 Записывает в statePtr->acc[7] значение XXH_PRIME32_1
3990 Записывает в statePtr->seed значение seed
3991 Записывает в statePtr->extSecret значение (const unsigned char*)secret
3992 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
3993 Записывает в statePtr->secretLimit значение secretSize - XXH_STRIPE_LEN
3994 Записывает в statePtr->nbStripesPerBlock значение statePtr->secretLimit / XXH_SECRET_CONSUME_RATE
```

<a id="sym-2106581"></a>

## XXH3_64bits_reset

Source/ThirdParty/xxhash/xxhash.h, строка 3998 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset(XXH3_state_t * statePtr)
```

AST · строки 3998–4003

```
4000 Если (statePtr == NULL)
4000   Возвращает XXH_ERROR
4001 Вызывает XXH3_64bits_reset_internal(statePtr, 0, XXH3_kSecret, XXH_SECRET_DEFAULT_SIZE)
4002 Возвращает XXH_OK
```

<a id="sym-2106582"></a>

## XXH3_64bits_reset_withSecret

Source/ThirdParty/xxhash/xxhash.h, строка 4006 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset_withSecret(XXH3_state_t * statePtr,const void * secret,size_t secretSize)
```

AST · строки 4006–4013

```
4008 Если (statePtr == NULL)
4008   Возвращает XXH_ERROR
4009 Вызывает XXH3_64bits_reset_internal(statePtr, 0, secret, secretSize)
4010 Если (secret == NULL)
4010   Возвращает XXH_ERROR
4011 Если (secretSize < XXH3_SECRET_SIZE_MIN)
4011   Возвращает XXH_ERROR
4012 Возвращает XXH_OK
```

<a id="sym-2106583"></a>

## XXH3_64bits_reset_withSeed

Source/ThirdParty/xxhash/xxhash.h, строка 4016 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_reset_withSeed(XXH3_state_t * statePtr,XXH64_hash_t seed)
```

AST · строки 4016–4023

```
4018 Если (statePtr == NULL)
4018   Возвращает XXH_ERROR
4019 Если (seed==0)
4019   Возвращает XXH3_64bits_reset(statePtr)
4020 Если (seed != statePtr->seed)
4020   Вызывает XXH3_initCustomSecret(statePtr->customSecret, seed)
4021 Вызывает XXH3_64bits_reset_internal(statePtr, seed, NULL, XXH_SECRET_DEFAULT_SIZE)
4022 Возвращает XXH_OK
```

<a id="sym-2106584"></a>

## XXH3_consumeStripes

Source/ThirdParty/xxhash/xxhash.h, строка 4031 · function

```
PGO_LINK_DISABLE_WARNINGS XXH_FORCE_INLINE void XXH3_consumeStripes(xxh_u64 * XXH_RESTRICT acc,size_t * XXH_RESTRICT nbStripesSoFarPtr,size_t nbStripesPerBlock,const xxh_u8 * XXH_RESTRICT input,size_t nbStripes,const xxh_u8 * XXH_RESTRICT secret,size_t secretLimit,XXH3_f_accumulate_512 f_acc512,XXH3_f_scrambleAcc f_scramble)
```

Границы Ctags · строки 4031–4052

```
4038 Вызывает XXH_ASSERT(nbStripes <= nbStripesPerBlock)
4039 Вызывает XXH_ASSERT(*nbStripesSoFarPtr < nbStripesPerBlock)
4040 Если (nbStripesPerBlock - *nbStripesSoFarPtr <= nbStripes)
4042   Объявляет — size_t const nbStripesToEndofBlock = nbStripesPerBlock - *nbStripesSoFarPtr;
4043   Объявляет — size_t const nbStripesAfterBlock = nbStripes - nbStripesToEndofBlock;
4044   Вызывает XXH3_accumulate(acc, input, secret + nbStripesSoFarPtr[0] * XXH_SECRET_CONSUME_RATE, nbStripesToEndofBlock, f_acc512)
4045   Вызывает f_scramble(acc, secret + secretLimit)
4046   Вызывает XXH3_accumulate(acc, input + nbStripesToEndofBlock * XXH_STRIPE_LEN, secret, nbStripesAfterBlock, f_acc512)
4047   Записывает в *nbStripesSoFarPtr значение nbStripesAfterBlock
4048 Иначе
4049   Вызывает XXH3_accumulate(acc, input, secret + nbStripesSoFarPtr[0] * XXH_SECRET_CONSUME_RATE, nbStripes, f_acc512)
4050   Обновляет *nbStripesSoFarPtr операцией += с nbStripes
```

<a id="sym-2106585"></a>

## XXH3_update

Source/ThirdParty/xxhash/xxhash.h, строка 4059 · function

```
PGO_LINK_ENABLE_WARNINGS XXH_FORCE_INLINE XXH_errorcode XXH3_update(XXH3_state_t * state,const xxh_u8 * input,size_t len,XXH3_f_accumulate_512 f_acc512,XXH3_f_scrambleAcc f_scramble)
```

AST с фрагментами · строки 4059–4125

```
4064 Если (input==NULL)
4064   Операция — 
4065 Ветка препроцессора — #if defined(XXH_ACCEPT_NULL_INPUT_POINTER) && (XXH_ACCEPT_NULL_INPUT_POINTER>=1)
4066   Возвращает XXH_OK
4067   Ветка препроцессора — #else
4068     Возвращает XXH_ERROR
4071 Объявляет — const xxh_u8* const bEnd = input + len;
4072 Объявляет — const unsigned char* const secret = (state->extSecret == NULL) ? state->customSecret : state->extSecret;
4074 Обновляет state->totalLen операцией += с len
4076 Если (state->bufferedSize + len <= XXH3_INTERNALBUFFER_SIZE)
4077   Вызывает XXH_memcpy(state->buffer + state->bufferedSize, input, len)
4078   Обновляет state->bufferedSize операцией += с (XXH32_hash_t)len
4079   Возвращает XXH_OK
4083 Операция — #define XXH3_INTERNALBUFFER_STRIPES (XXH3_INTERNALBUFFER_SIZE / XXH_STRIPE_LEN)
4084 Вызывает XXH_STATIC_ASSERT(XXH3_INTERNALBUFFER_SIZE % XXH_STRIPE_LEN == 0)
4090 Если (state->bufferedSize)
4091   Объявляет — size_t const loadSize = XXH3_INTERNALBUFFER_SIZE - state->bufferedSize;
4092   Вызывает XXH_memcpy(state->buffer + state->bufferedSize, input, loadSize)
4093   Обновляет input операцией += с loadSize
4094   Вызывает XXH3_consumeStripes(state->acc, &state->nbStripesSoFar, state->nbStripesPerBlock, state->buffer, XXH3_INTERNALBUFFER_STRIPES, secret, state->secretLimit, f_acc512, f_scramble)
4099   Записывает в state->bufferedSize значение 0
4101 Вызывает XXH_ASSERT(input < bEnd)
4104 Если (input+XXH3_INTERNALBUFFER_SIZE < bEnd)
4105   Объявляет — const xxh_u8* const limit = bEnd - XXH3_INTERNALBUFFER_SIZE;
4106   Тело цикла — do
4107     Вызывает XXH3_consumeStripes(state->acc, &state->nbStripesSoFar, state->nbStripesPerBlock, input, XXH3_INTERNALBUFFER_STRIPES, secret, state->secretLimit, f_acc512, f_scramble)
4112     Обновляет input операцией += с XXH3_INTERNALBUFFER_SIZE
4106   Условие продолжения — (input<limit)
4115   Вызывает memcpy(state->buffer + sizeof(state->buffer) - XXH_STRIPE_LEN, input - XXH_STRIPE_LEN, XXH_STRIPE_LEN)
4117 Вызывает XXH_ASSERT(input < bEnd)
4120 Вызывает XXH_memcpy(state->buffer, input, (size_t)(bEnd-input))
4121 Записывает в state->bufferedSize значение (XXH32_hash_t)(bEnd-input)
4124 Возвращает XXH_OK
```

<a id="sym-2106586"></a>

## XXH3_64bits_update

Source/ThirdParty/xxhash/xxhash.h, строка 4128 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_64bits_update(XXH3_state_t * state,const void * input,size_t len)
```

AST · строки 4128–4132

```
4130 Возвращает XXH3_update(state, (const xxh_u8*)input, len, XXH3_accumulate_512, XXH3_scrambleAcc)
```

<a id="sym-2106587"></a>

## XXH3_digest_long

Source/ThirdParty/xxhash/xxhash.h, строка 4136 · function

```
XXH_FORCE_INLINE void XXH3_digest_long(XXH64_hash_t * acc,const XXH3_state_t * state,const unsigned char * secret)
```

AST · строки 4136–4167

```
4144 Вызывает memcpy(acc, state->acc, sizeof(state->acc))
4145 Если (state->bufferedSize >= XXH_STRIPE_LEN)
4146   Объявляет — size_t const nbStripes = (state->bufferedSize - 1) / XXH_STRIPE_LEN;
4147   Объявляет — size_t nbStripesSoFar = state->nbStripesSoFar;
4148   Вызывает XXH3_consumeStripes(acc, &nbStripesSoFar, state->nbStripesPerBlock, state->buffer, nbStripes, secret, state->secretLimit, XXH3_accumulate_512, XXH3_scrambleAcc)
4154   Вызывает XXH3_accumulate_512(acc, state->buffer + state->bufferedSize - XXH_STRIPE_LEN, secret + state->secretLimit - XXH_SECRET_LASTACC_START)
4157 Иначе
4158   Объявляет — xxh_u8 lastStripe[XXH_STRIPE_LEN];
4159   Объявляет — size_t const catchupSize = XXH_STRIPE_LEN - state->bufferedSize;
4160   Вызывает XXH_ASSERT(state->bufferedSize > 0)
4161   Вызывает memcpy(lastStripe, state->buffer + sizeof(state->buffer) - catchupSize, catchupSize)
4162   Вызывает memcpy(lastStripe + catchupSize, state->buffer, state->bufferedSize)
4163   Вызывает XXH3_accumulate_512(acc, lastStripe, secret + state->secretLimit - XXH_SECRET_LASTACC_START)
```

<a id="sym-2106588"></a>

## XXH3_64bits_digest

Source/ThirdParty/xxhash/xxhash.h, строка 4169 · function

```
XXH_PUBLIC_API XXH64_hash_t XXH3_64bits_digest(const XXH3_state_t * state)
```

AST с фрагментами · строки 4169–4184

```
4171 Объявляет — const unsigned char* const secret = (state->extSecret == NULL) ? state->customSecret : state->extSecret;
4172 Если (state->totalLen > XXH3_MIDSIZE_MAX)
4173   Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
4173   Объявляет — XXH64_hash_t acc[XXH_ACC_NB];
4174   Вызывает XXH3_digest_long(acc, state, secret)
4175   Возвращает XXH3_mergeAccs(acc, secret + XXH_SECRET_MERGEACCS_START, (xxh_u64)state->totalLen * XXH_PRIME64_1)
4180 Если (state->seed)
4181   Возвращает XXH3_64bits_withSeed(state->buffer, (size_t)state->totalLen, state->seed)
4182 Возвращает XXH3_64bits_withSecret(state->buffer, (size_t)(state->totalLen), secret, state->secretLimit + XXH_STRIPE_LEN)
```

<a id="sym-2106589"></a>

## XXH3_generateSecret

Source/ThirdParty/xxhash/xxhash.h, строка 4190 · function

```
XXH_PUBLIC_API void XXH3_generateSecret(void * secretBuffer,const void * customSeed,size_t customSeedSize)
```

AST · строки 4190–4229

```
4192 Вызывает XXH_ASSERT(secretBuffer != NULL)
4193 Если (customSeedSize == 0)
4194   Вызывает memcpy(secretBuffer, XXH3_kSecret, XXH_SECRET_DEFAULT_SIZE)
4195   Завершает вызов без значения
4197 Вызывает XXH_ASSERT(customSeed != NULL)
4199 Объявляет — size_t const segmentSize = sizeof(XXH128_hash_t);
4200 Объявляет — size_t const nbSegments = XXH_SECRET_DEFAULT_SIZE / segmentSize;
4201 Объявляет — XXH128_canonical_t scrambler;
4202 Объявляет — XXH64_hash_t seeds[12];
4203 Объявляет — size_t segnb;
4204 Вызывает XXH_ASSERT(nbSegments == 12)
4205 Вызывает XXH_ASSERT(segmentSize * nbSegments == XXH_SECRET_DEFAULT_SIZE)
4206 Вызывает XXH128_canonicalFromHash(&scrambler, XXH128(customSeed, customSeedSize, 0))
4211 Объявляет — size_t toFill = XXH_MIN(customSeedSize, sizeof(seeds));
4212 Объявляет — size_t filled = toFill;
4213 Вызывает memcpy(seeds, customSeed, toFill)
4214 Цикл с условием — while (filled < sizeof(seeds))
4215   Записывает в toFill значение XXH_MIN(filled, sizeof(seeds) - filled)
4216   Вызывает memcpy((char*)seeds + filled, seeds, toFill)
4217   Обновляет filled операцией += с toFill
4221 Вызывает memcpy(secretBuffer, &scrambler, sizeof(scrambler))
4222 Цикл — for (segnb=1; segnb < nbSegments; segnb++)
4223   Объявляет — size_t const segmentStart = segnb * segmentSize;
4224   Объявляет — XXH128_canonical_t segment;
4225   Вызывает XXH128_canonicalFromHash(&segment, XXH128(&scrambler, sizeof(scrambler), XXH_readLE64(seeds + segnb) + segnb) )
4227   Вызывает memcpy((char*)secretBuffer + segmentStart, &segment, sizeof(segment))
```

<a id="sym-2106590"></a>

## XXH3_len_1to3_128b

Source/ThirdParty/xxhash/xxhash.h, строка 4250 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_len_1to3_128b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 4250–4276

```
4253 Вызывает XXH_ASSERT(input != NULL)
4254 Вызывает XXH_ASSERT(1 <= len && len <= 3)
4255 Вызывает XXH_ASSERT(secret != NULL)
4261 Объявляет — xxh_u8 const c1 = input[0];
4262 Объявляет — xxh_u8 const c2 = input[len >> 1];
4263 Объявляет — xxh_u8 const c3 = input[len - 1];
4264 Объявляет — xxh_u32 const combinedl = ((xxh_u32)c1 <<16) | ((xxh_u32)c2 << 24) | ((xxh_u32)c3 << 0) | ((xxh_u32)len << 8);
4266 Объявляет — xxh_u32 const combinedh = XXH_rotl32(XXH_swap32(combinedl), 13);
4267 Объявляет — xxh_u64 const bitflipl = (XXH_readLE32(secret) ^ XXH_readLE32(secret+4)) + seed;
4268 Объявляет — xxh_u64 const bitfliph = (XXH_readLE32(secret+8) ^ XXH_readLE32(secret+12)) - seed;
4269 Объявляет — xxh_u64 const keyed_lo = (xxh_u64)combinedl ^ bitflipl;
4270 Объявляет — xxh_u64 const keyed_hi = (xxh_u64)combinedh ^ bitfliph;
4271 Объявляет — XXH128_hash_t h128;
4272 Записывает в h128.low64 значение XXH64_avalanche(keyed_lo)
4273 Записывает в h128.high64 значение XXH64_avalanche(keyed_hi)
4274 Возвращает h128
```

<a id="sym-2106591"></a>

## XXH3_len_4to8_128b

Source/ThirdParty/xxhash/xxhash.h, строка 4279 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_len_4to8_128b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 4279–4303

```
4281 Вызывает XXH_ASSERT(input != NULL)
4282 Вызывает XXH_ASSERT(secret != NULL)
4283 Вызывает XXH_ASSERT(4 <= len && len <= 8)
4284 Обновляет seed операцией ^= с (xxh_u64)XXH_swap32((xxh_u32)seed) << 32
4285 Объявляет — xxh_u32 const input_lo = XXH_readLE32(input);
4286 Объявляет — xxh_u32 const input_hi = XXH_readLE32(input + len - 4);
4287 Объявляет — xxh_u64 const input_64 = input_lo + ((xxh_u64)input_hi << 32);
4288 Объявляет — xxh_u64 const bitflip = (XXH_readLE64(secret+16) ^ XXH_readLE64(secret+24)) + seed;
4289 Объявляет — xxh_u64 const keyed = input_64 ^ bitflip;
4292 Объявляет — XXH128_hash_t m128 = XXH_mult64to128(keyed, XXH_PRIME64_1 + (len << 2));
4294 Обновляет m128.high64 операцией += с (m128.low64 << 1)
4295 Обновляет m128.low64 операцией ^= с (m128.high64 >> 3)
4297 Записывает в m128.low64 значение XXH_xorshift64(m128.low64, 35)
4298 Обновляет m128.low64 операцией *= с 0x9FB21C651E98DF25ULL
4299 Записывает в m128.low64 значение XXH_xorshift64(m128.low64, 28)
4300 Записывает в m128.high64 значение XXH3_avalanche(m128.high64)
4301 Возвращает m128
```

<a id="sym-2106592"></a>

## XXH3_len_9to16_128b

Source/ThirdParty/xxhash/xxhash.h, строка 4306 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_len_9to16_128b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 4306–4375

```
4308 Вызывает XXH_ASSERT(input != NULL)
4309 Вызывает XXH_ASSERT(secret != NULL)
4310 Вызывает XXH_ASSERT(9 <= len && len <= 16)
4311 Объявляет — xxh_u64 const bitflipl = (XXH_readLE64(secret+32) ^ XXH_readLE64(secret+40)) - seed;
4312 Объявляет — xxh_u64 const bitfliph = (XXH_readLE64(secret+48) ^ XXH_readLE64(secret+56)) + seed;
4313 Объявляет — xxh_u64 const input_lo = XXH_readLE64(input);
4314 Объявляет — xxh_u64 input_hi = XXH_readLE64(input + len - 8);
4315 Объявляет — XXH128_hash_t m128 = XXH_mult64to128(input_lo ^ input_hi ^ bitflipl, XXH_PRIME64_1);
4320 Обновляет m128.low64 операцией += с (xxh_u64)(len - 1) << 54
4321 Обновляет input_hi операцией ^= с bitfliph
4329 Если (sizeof(void *) < sizeof(xxh_u64))
4336   Обновляет m128.high64 операцией += с (input_hi & 0xFFFFFFFF00000000ULL) + XXH_mult32to64((xxh_u32)input_hi, XXH_PRIME32_2)
4337 Иначе
4362   Обновляет m128.high64 операцией += с input_hi + XXH_mult32to64((xxh_u32)input_hi, XXH_PRIME32_2 - 1)
4365 Обновляет m128.low64 операцией ^= с XXH_swap64(m128.high64)
4368 Объявляет — XXH128_hash_t h128 = XXH_mult64to128(m128.low64, XXH_PRIME64_2);
4369 Обновляет h128.high64 операцией += с m128.high64 * XXH_PRIME64_2
4371 Записывает в h128.low64 значение XXH3_avalanche(h128.low64)
4372 Записывает в h128.high64 значение XXH3_avalanche(h128.high64)
4373 Возвращает h128
```

<a id="sym-2106593"></a>

## XXH3_len_0to16_128b

Source/ThirdParty/xxhash/xxhash.h, строка 4381 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_len_0to16_128b(const xxh_u8 * input,size_t len,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 4381–4394

```
4383 Вызывает XXH_ASSERT(len <= 16)
4384 Если (len > 8)
4384   Возвращает XXH3_len_9to16_128b(input, len, secret, seed)
4385 Если (len >= 4)
4385   Возвращает XXH3_len_4to8_128b(input, len, secret, seed)
4386 Если (len)
4386   Возвращает XXH3_len_1to3_128b(input, len, secret, seed)
4387 Объявляет — XXH128_hash_t h128;
4388 Объявляет — xxh_u64 const bitflipl = XXH_readLE64(secret+64) ^ XXH_readLE64(secret+72);
4389 Объявляет — xxh_u64 const bitfliph = XXH_readLE64(secret+80) ^ XXH_readLE64(secret+88);
4390 Записывает в h128.low64 значение XXH64_avalanche(seed ^ bitflipl)
4391 Записывает в h128.high64 значение XXH64_avalanche( seed ^ bitfliph)
4392 Возвращает h128
```

<a id="sym-2106594"></a>

## XXH128_mix32B

Source/ThirdParty/xxhash/xxhash.h, строка 4400 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH128_mix32B(XXH128_hash_t acc,const xxh_u8 * input_1,const xxh_u8 * input_2,const xxh_u8 * secret,XXH64_hash_t seed)
```

AST · строки 4400–4408

```
4403 Обновляет acc.low64 операцией += с XXH3_mix16B (input_1, secret+0, seed)
4404 Обновляет acc.low64 операцией ^= с XXH_readLE64(input_2) + XXH_readLE64(input_2 + 8)
4405 Обновляет acc.high64 операцией += с XXH3_mix16B (input_2, secret+16, seed)
4406 Обновляет acc.high64 операцией ^= с XXH_readLE64(input_1) + XXH_readLE64(input_1 + 8)
4407 Возвращает acc
```

<a id="sym-2106595"></a>

## XXH3_len_17to128_128b

Source/ThirdParty/xxhash/xxhash.h, строка 4412 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_len_17to128_128b(const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize,XXH64_hash_t seed)
```

AST · строки 4412–4442

```
4416 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
4416 Операция — (void)secretSize
4417 Вызывает XXH_ASSERT(16 < len && len <= 128)
4419 Объявляет — XXH128_hash_t acc;
4420 Записывает в acc.low64 значение len * XXH_PRIME64_1
4421 Записывает в acc.high64 значение 0
4422 Если (len > 32)
4423   Если (len > 64)
4424     Если (len > 96)
4425       Записывает в acc значение XXH128_mix32B(acc, input+48, input+len-64, secret+96, seed)
4427     Записывает в acc значение XXH128_mix32B(acc, input+32, input+len-48, secret+64, seed)
4429   Записывает в acc значение XXH128_mix32B(acc, input+16, input+len-32, secret+32, seed)
4431 Записывает в acc значение XXH128_mix32B(acc, input, input+len-16, secret, seed)
4432 Объявляет — XXH128_hash_t h128;
4433 Записывает в h128.low64 значение acc.low64 + acc.high64
4434 Записывает в h128.high64 значение (acc.low64 * XXH_PRIME64_1) + (acc.high64 * XXH_PRIME64_4) + ((len - seed) * XXH_PRIME64_2)
4437 Записывает в h128.low64 значение XXH3_avalanche(h128.low64)
4438 Записывает в h128.high64 значение (XXH64_hash_t)0 - XXH3_avalanche(h128.high64)
4439 Возвращает h128
```

<a id="sym-2106596"></a>

## XXH3_len_129to240_128b

Source/ThirdParty/xxhash/xxhash.h, строка 4445 · function

```
XXH_NO_INLINE XXH128_hash_t XXH3_len_129to240_128b(const xxh_u8 * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize,XXH64_hash_t seed)
```

AST · строки 4445–4491

```
4449 Вызывает XXH_ASSERT(secretSize >= XXH3_SECRET_SIZE_MIN)
4449 Операция — (void)secretSize
4450 Вызывает XXH_ASSERT(128 < len && len <= XXH3_MIDSIZE_MAX)
4452 Объявляет — XXH128_hash_t acc;
4453 Объявляет — int const nbRounds = (int)len / 32;
4454 Объявляет — int i;
4455 Записывает в acc.low64 значение len * XXH_PRIME64_1
4456 Записывает в acc.high64 значение 0
4457 Цикл — for (i=0; i<4; i++)
4458   Записывает в acc значение XXH128_mix32B(acc, input + (32 * i), input + (32 * i) + 16, secret + (32 * i), seed)
4464 Записывает в acc.low64 значение XXH3_avalanche(acc.low64)
4465 Записывает в acc.high64 значение XXH3_avalanche(acc.high64)
4466 Вызывает XXH_ASSERT(nbRounds >= 4)
4467 Цикл — for (i=4 ; i < nbRounds; i++)
4468   Записывает в acc значение XXH128_mix32B(acc, input + (32 * i), input + (32 * i) + 16, secret + XXH3_MIDSIZE_STARTOFFSET + (32 * (i - 4)), seed)
4475 Записывает в acc значение XXH128_mix32B(acc, input + len - 16, input + len - 32, secret + XXH3_SECRET_SIZE_MIN - XXH3_MIDSIZE_LASTOFFSET - 16, 0ULL - seed)
4481 Объявляет — XXH128_hash_t h128;
4482 Записывает в h128.low64 значение acc.low64 + acc.high64
4483 Записывает в h128.high64 значение (acc.low64 * XXH_PRIME64_1) + (acc.high64 * XXH_PRIME64_4) + ((len - seed) * XXH_PRIME64_2)
4486 Записывает в h128.low64 значение XXH3_avalanche(h128.low64)
4487 Записывает в h128.high64 значение (XXH64_hash_t)0 - XXH3_avalanche(h128.high64)
4488 Возвращает h128
```

<a id="sym-2106597"></a>

## XXH3_hashLong_128b_internal

Source/ThirdParty/xxhash/xxhash.h, строка 4494 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_hashLong_128b_internal(const void * XXH_RESTRICT input,size_t len,const xxh_u8 * XXH_RESTRICT secret,size_t secretSize,XXH3_f_accumulate_512 f_acc512,XXH3_f_scrambleAcc f_scramble)
```

AST с фрагментами · строки 4494–4516

```
4499 Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
4499 Объявляет — xxh_u64 acc[XXH_ACC_NB] = XXH3_INIT_ACC;
4501 Вызывает XXH3_hashLong_internal_loop(acc, (const xxh_u8*)input, len, secret, secretSize, f_acc512, f_scramble)
4504 Вызывает XXH_STATIC_ASSERT(sizeof(acc) == 64)
4505 Вызывает XXH_ASSERT(secretSize >= sizeof(acc) + XXH_SECRET_MERGEACCS_START)
4506 Объявляет — XXH128_hash_t h128;
4507 Записывает в h128.low64 значение XXH3_mergeAccs(acc, secret + XXH_SECRET_MERGEACCS_START, (xxh_u64)len * XXH_PRIME64_1)
4510 Записывает в h128.high64 значение XXH3_mergeAccs(acc, secret + secretSize - sizeof(acc) - XXH_SECRET_MERGEACCS_START, ~((xxh_u64)len * XXH_PRIME64_2))
4514 Возвращает h128
```

<a id="sym-2106598"></a>

## XXH3_hashLong_128b_default

Source/ThirdParty/xxhash/xxhash.h, строка 4522 · function

```
XXH_NO_INLINE XXH128_hash_t XXH3_hashLong_128b_default(const void * XXH_RESTRICT input,size_t len,XXH64_hash_t seed64,const void * XXH_RESTRICT secret,size_t secretLen)
```

AST · строки 4522–4529

```
4526 Операция — (void)seed64
4526 Операция — (void)secret
4526 Операция — (void)secretLen
4527 Возвращает XXH3_hashLong_128b_internal(input, len, XXH3_kSecret, sizeof(XXH3_kSecret), XXH3_accumulate_512, XXH3_scrambleAcc)
```

<a id="sym-2106599"></a>

## XXH3_hashLong_128b_withSecret

Source/ThirdParty/xxhash/xxhash.h, строка 4535 · function

```
XXH_NO_INLINE XXH128_hash_t XXH3_hashLong_128b_withSecret(const void * XXH_RESTRICT input,size_t len,XXH64_hash_t seed64,const void * XXH_RESTRICT secret,size_t secretLen)
```

AST · строки 4535–4542

```
4539 Операция — (void)seed64
4540 Возвращает XXH3_hashLong_128b_internal(input, len, (const xxh_u8*)secret, secretLen, XXH3_accumulate_512, XXH3_scrambleAcc)
```

<a id="sym-2106600"></a>

## XXH3_hashLong_128b_withSeed_internal

Source/ThirdParty/xxhash/xxhash.h, строка 4545 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_hashLong_128b_withSeed_internal(const void * XXH_RESTRICT input,size_t len,XXH64_hash_t seed64,XXH3_f_accumulate_512 f_acc512,XXH3_f_scrambleAcc f_scramble,XXH3_f_initCustomSecret f_initSec)
```

AST с фрагментами · строки 4545–4560

```
4551 Если (seed64 == 0)
4552   Возвращает XXH3_hashLong_128b_internal(input, len, XXH3_kSecret, sizeof(XXH3_kSecret), f_acc512, f_scramble)
4555 Вызывает XXH_ALIGN(XXH_SEC_ALIGN)
4555 Объявляет — xxh_u8 secret[XXH_SECRET_DEFAULT_SIZE];
4556 Вызывает f_initSec(secret, seed64)
4557 Возвращает XXH3_hashLong_128b_internal(input, len, (const xxh_u8*)secret, sizeof(secret), f_acc512, f_scramble)
```

<a id="sym-2106601"></a>

## XXH3_hashLong_128b_withSeed

Source/ThirdParty/xxhash/xxhash.h, строка 4566 · function

```
XXH_NO_INLINE XXH128_hash_t XXH3_hashLong_128b_withSeed(const void * input,size_t len,XXH64_hash_t seed64,const void * XXH_RESTRICT secret,size_t secretLen)
```

AST · строки 4566–4572

```
4569 Операция — (void)secret
4569 Операция — (void)secretLen
4570 Возвращает XXH3_hashLong_128b_withSeed_internal(input, len, seed64, XXH3_accumulate_512, XXH3_scrambleAcc, XXH3_initCustomSecret)
```

<a id="sym-2106602"></a>

## XXH3_128bits_internal

Source/ThirdParty/xxhash/xxhash.h, строка 4578 · function

```
XXH_FORCE_INLINE XXH128_hash_t XXH3_128bits_internal(const void * input,size_t len,XXH64_hash_t seed64,const void * XXH_RESTRICT secret,size_t secretLen,XXH3_hashLong128_f f_hl128)
```

AST · строки 4578–4596

```
4582 Вызывает XXH_ASSERT(secretLen >= XXH3_SECRET_SIZE_MIN)
4589 Если (len <= 16)
4590   Возвращает XXH3_len_0to16_128b((const xxh_u8*)input, len, (const xxh_u8*)secret, seed64)
4591 Если (len <= 128)
4592   Возвращает XXH3_len_17to128_128b((const xxh_u8*)input, len, (const xxh_u8*)secret, secretLen, seed64)
4593 Если (len <= XXH3_MIDSIZE_MAX)
4594   Возвращает XXH3_len_129to240_128b((const xxh_u8*)input, len, (const xxh_u8*)secret, secretLen, seed64)
4595 Возвращает f_hl128(input, len, seed64, secret, secretLen)
```

<a id="sym-2106603"></a>

## XXH3_128bits

Source/ThirdParty/xxhash/xxhash.h, строка 4601 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits(const void * input,size_t len)
```

AST · строки 4601–4606

```
4603 Возвращает XXH3_128bits_internal(input, len, 0, XXH3_kSecret, sizeof(XXH3_kSecret), XXH3_hashLong_128b_default)
```

<a id="sym-2106604"></a>

## XXH3_128bits_withSecret

Source/ThirdParty/xxhash/xxhash.h, строка 4609 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_withSecret(const void * input,size_t len,const void * secret,size_t secretSize)
```

AST · строки 4609–4614

```
4611 Возвращает XXH3_128bits_internal(input, len, 0, (const xxh_u8*)secret, secretSize, XXH3_hashLong_128b_withSecret)
```

<a id="sym-2106605"></a>

## XXH3_128bits_withSeed

Source/ThirdParty/xxhash/xxhash.h, строка 4617 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_withSeed(const void * input,size_t len,XXH64_hash_t seed)
```

AST · строки 4617–4622

```
4619 Возвращает XXH3_128bits_internal(input, len, seed, XXH3_kSecret, sizeof(XXH3_kSecret), XXH3_hashLong_128b_withSeed)
```

<a id="sym-2106606"></a>

## XXH128

Source/ThirdParty/xxhash/xxhash.h, строка 4625 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH128(const void * input,size_t len,XXH64_hash_t seed)
```

Возвращает результат XXH3_128bits_withSeed с аргументами input, len, seed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4625–4628

```
4627 Возвращает XXH3_128bits_withSeed(input, len, seed)
```

<a id="sym-2106607"></a>

## XXH3_128bits_reset_internal

Source/ThirdParty/xxhash/xxhash.h, строка 4639 · function

```
void XXH3_128bits_reset_internal(XXH3_state_t * statePtr,XXH64_hash_t seed,const void * secret,size_t secretSize)
```

Передаёт управление XXH3_64bits_reset_internal с аргументами statePtr, seed, secret, secretSize. Сам вызов записан как отдельная инструкция.

AST · строки 4639–4644

```
4643 Вызывает XXH3_64bits_reset_internal(statePtr, seed, secret, secretSize)
```

<a id="sym-2106608"></a>

## XXH3_128bits_reset

Source/ThirdParty/xxhash/xxhash.h, строка 4647 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset(XXH3_state_t * statePtr)
```

AST · строки 4647–4652

```
4649 Если (statePtr == NULL)
4649   Возвращает XXH_ERROR
4650 Вызывает XXH3_128bits_reset_internal(statePtr, 0, XXH3_kSecret, XXH_SECRET_DEFAULT_SIZE)
4651 Возвращает XXH_OK
```

<a id="sym-2106609"></a>

## XXH3_128bits_reset_withSecret

Source/ThirdParty/xxhash/xxhash.h, строка 4655 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset_withSecret(XXH3_state_t * statePtr,const void * secret,size_t secretSize)
```

AST · строки 4655–4662

```
4657 Если (statePtr == NULL)
4657   Возвращает XXH_ERROR
4658 Вызывает XXH3_128bits_reset_internal(statePtr, 0, secret, secretSize)
4659 Если (secret == NULL)
4659   Возвращает XXH_ERROR
4660 Если (secretSize < XXH3_SECRET_SIZE_MIN)
4660   Возвращает XXH_ERROR
4661 Возвращает XXH_OK
```

<a id="sym-2106610"></a>

## XXH3_128bits_reset_withSeed

Source/ThirdParty/xxhash/xxhash.h, строка 4665 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_reset_withSeed(XXH3_state_t * statePtr,XXH64_hash_t seed)
```

AST · строки 4665–4672

```
4667 Если (statePtr == NULL)
4667   Возвращает XXH_ERROR
4668 Если (seed==0)
4668   Возвращает XXH3_128bits_reset(statePtr)
4669 Если (seed != statePtr->seed)
4669   Вызывает XXH3_initCustomSecret(statePtr->customSecret, seed)
4670 Вызывает XXH3_128bits_reset_internal(statePtr, seed, NULL, XXH_SECRET_DEFAULT_SIZE)
4671 Возвращает XXH_OK
```

<a id="sym-2106611"></a>

## XXH3_128bits_update

Source/ThirdParty/xxhash/xxhash.h, строка 4675 · function

```
XXH_PUBLIC_API XXH_errorcode XXH3_128bits_update(XXH3_state_t * state,const void * input,size_t len)
```

AST · строки 4675–4679

```
4677 Возвращает XXH3_update(state, (const xxh_u8*)input, len, XXH3_accumulate_512, XXH3_scrambleAcc)
```

<a id="sym-2106612"></a>

## XXH3_128bits_digest

Source/ThirdParty/xxhash/xxhash.h, строка 4681 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH3_128bits_digest(const XXH3_state_t * state)
```

AST с фрагментами · строки 4681–4704

```
4683 Объявляет — const unsigned char* const secret = (state->extSecret == NULL) ? state->customSecret : state->extSecret;
4684 Если (state->totalLen > XXH3_MIDSIZE_MAX)
4685   Вызывает XXH_ALIGN(XXH_ACC_ALIGN)
4685   Объявляет — XXH64_hash_t acc[XXH_ACC_NB];
4686   Вызывает XXH3_digest_long(acc, state, secret)
4687   Вызывает XXH_ASSERT(state->secretLimit + XXH_STRIPE_LEN >= sizeof(acc) + XXH_SECRET_MERGEACCS_START)
4688   Объявляет — XXH128_hash_t h128;
4689   Записывает в h128.low64 значение XXH3_mergeAccs(acc, secret + XXH_SECRET_MERGEACCS_START, (xxh_u64)state->totalLen * XXH_PRIME64_1)
4692   Записывает в h128.high64 значение XXH3_mergeAccs(acc, secret + state->secretLimit + XXH_STRIPE_LEN - sizeof(acc) - XXH_SECRET_MERGEACCS_START, ~((xxh_u64)state->totalLen * XXH_PRIME64_2))
4696   Возвращает h128
4700 Если (state->seed)
4701   Возвращает XXH3_128bits_withSeed(state->buffer, (size_t)state->totalLen, state->seed)
4702 Возвращает XXH3_128bits_withSecret(state->buffer, (size_t)(state->totalLen), secret, state->secretLimit + XXH_STRIPE_LEN)
```

<a id="sym-2106613"></a>

## XXH128_isEqual

Source/ThirdParty/xxhash/xxhash.h, строка 4711 · function

```
XXH_PUBLIC_API int XXH128_isEqual(XXH128_hash_t h1,XXH128_hash_t h2)
```

AST · строки 4711–4715

```
4714 Возвращает !(memcmp(&h1, &h2, sizeof(h1)))
```

<a id="sym-2106614"></a>

## XXH128_cmp

Source/ThirdParty/xxhash/xxhash.h, строка 4721 · function

```
XXH_PUBLIC_API int XXH128_cmp(const void * h128_1,const void * h128_2)
```

AST · строки 4721–4729

```
4723 Объявляет — XXH128_hash_t const h1 = *(const XXH128_hash_t*)h128_1;
4724 Объявляет — XXH128_hash_t const h2 = *(const XXH128_hash_t*)h128_2;
4725 Объявляет — int const hcmp = (h1.high64 > h2.high64) - (h2.high64 > h1.high64);
4727 Если (hcmp)
4727   Возвращает hcmp
4728 Возвращает (h1.low64 > h2.low64) - (h2.low64 > h1.low64)
```

<a id="sym-2106615"></a>

## XXH128_canonicalFromHash

Source/ThirdParty/xxhash/xxhash.h, строка 4734 · function

```
XXH_PUBLIC_API void XXH128_canonicalFromHash(XXH128_canonical_t * dst,XXH128_hash_t hash)
```

AST · строки 4734–4743

```
4736 Вызывает XXH_STATIC_ASSERT(sizeof(XXH128_canonical_t) == sizeof(XXH128_hash_t))
4737 Если (XXH_CPU_LITTLE_ENDIAN)
4738   Записывает в hash.high64 значение XXH_swap64(hash.high64)
4739   Записывает в hash.low64 значение XXH_swap64(hash.low64)
4741 Вызывает memcpy(dst, &hash.high64, sizeof(hash.high64))
4742 Вызывает memcpy((char*)dst + sizeof(hash.high64), &hash.low64, sizeof(hash.low64))
```

<a id="sym-2106616"></a>

## XXH128_hashFromCanonical

Source/ThirdParty/xxhash/xxhash.h, строка 4746 · function

```
XXH_PUBLIC_API XXH128_hash_t XXH128_hashFromCanonical(const XXH128_canonical_t * src)
```

AST · строки 4746–4752

```
4748 Объявляет — XXH128_hash_t h;
4749 Записывает в h.high64 значение XXH_readBE64(src)
4750 Записывает в h.low64 значение XXH_readBE64(src->digest + 8)
4751 Возвращает h
```

<a id="sym-2106617"></a>

## fill_fopen64_filefunc

Source/ThirdParty/zlib/1.3/include/minizip/ioapi.h, строка 176 · prototype

```
void fill_fopen64_filefunc(zlib_filefunc64_def * pzlib_filefunc_def)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106618"></a>

## fill_fopen_filefunc

Source/ThirdParty/zlib/1.3/include/minizip/ioapi.h, строка 177 · prototype

```
void fill_fopen_filefunc(zlib_filefunc_def * pzlib_filefunc_def)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106619"></a>

## call_zopen64

Source/ThirdParty/zlib/1.3/include/minizip/ioapi.h, строка 196 · prototype

```
voidpf call_zopen64(const zlib_filefunc64_32_def * pfilefunc,const void * filename,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106620"></a>

## call_zseek64

Source/ThirdParty/zlib/1.3/include/minizip/ioapi.h, строка 197 · prototype

```
long call_zseek64(const zlib_filefunc64_32_def * pfilefunc,voidpf filestream,ZPOS64_T offset,int origin)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106621"></a>

## call_ztell64

Source/ThirdParty/zlib/1.3/include/minizip/ioapi.h, строка 198 · prototype

```
ZPOS64_T call_ztell64(const zlib_filefunc64_32_def * pfilefunc,voidpf filestream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106622"></a>

## fill_zlib_filefunc64_32_def_from_filefunc32

Source/ThirdParty/zlib/1.3/include/minizip/ioapi.h, строка 200 · prototype

```
void fill_zlib_filefunc64_32_def_from_filefunc32(zlib_filefunc64_32_def * p_filefunc64_32,const zlib_filefunc_def * p_filefunc32)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106623"></a>

## unzStringFileNameCompare

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 153 · prototype

```
int ZEXPORT unzStringFileNameCompare(const char * fileName1,const char * fileName2,int iCaseSensitivity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106624"></a>

## unzOpen

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 166 · prototype

```
unzFile ZEXPORT unzOpen(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106625"></a>

## unzOpen64

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 167 · prototype

```
unzFile ZEXPORT unzOpen64(const void * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106626"></a>

## unzOpen2

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 184 · prototype

```
unzFile ZEXPORT unzOpen2(const char * path,zlib_filefunc_def * pzlib_filefunc_def)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106627"></a>

## unzOpen2_64

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 191 · prototype

```
unzFile ZEXPORT unzOpen2_64(const void * path,zlib_filefunc64_def * pzlib_filefunc_def)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106628"></a>

## unzClose

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 198 · prototype

```
int ZEXPORT unzClose(unzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106629"></a>

## unzGetGlobalInfo

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 205 · prototype

```
int ZEXPORT unzGetGlobalInfo(unzFile file,unz_global_info * pglobal_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106630"></a>

## unzGetGlobalInfo64

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 208 · prototype

```
int ZEXPORT unzGetGlobalInfo64(unzFile file,unz_global_info64 * pglobal_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106631"></a>

## unzGetGlobalComment

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 216 · prototype

```
int ZEXPORT unzGetGlobalComment(unzFile file,char * szComment,uLong uSizeBuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106632"></a>

## unzGoToFirstFile

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 229 · prototype

```
int ZEXPORT unzGoToFirstFile(unzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106633"></a>

## unzGoToNextFile

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 235 · prototype

```
int ZEXPORT unzGoToNextFile(unzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106634"></a>

## unzLocateFile

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 242 · prototype

```
int ZEXPORT unzLocateFile(unzFile file,const char * szFileName,int iCaseSensitivity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106635"></a>

## unzGetFilePos

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 264 · prototype

```
int ZEXPORT unzGetFilePos(unzFile file,unz_file_pos * file_pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106636"></a>

## unzGoToFilePos

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 268 · prototype

```
int ZEXPORT unzGoToFilePos(unzFile file,unz_file_pos * file_pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106637"></a>

## unzGetFilePos64

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 278 · prototype

```
int ZEXPORT unzGetFilePos64(unzFile file,unz64_file_pos * file_pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106638"></a>

## unzGoToFilePos64

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 282 · prototype

```
int ZEXPORT unzGoToFilePos64(unzFile file,const unz64_file_pos * file_pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106639"></a>

## unzGetCurrentFileInfo64

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 288 · prototype

```
int ZEXPORT unzGetCurrentFileInfo64(unzFile file,unz_file_info64 * pfile_info,char * szFileName,uLong fileNameBufferSize,void * extraField,uLong extraFieldBufferSize,char * szComment,uLong commentBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106640"></a>

## unzGetCurrentFileInfo

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 297 · prototype

```
int ZEXPORT unzGetCurrentFileInfo(unzFile file,unz_file_info * pfile_info,char * szFileName,uLong fileNameBufferSize,void * extraField,uLong extraFieldBufferSize,char * szComment,uLong commentBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106641"></a>

## unzGetCurrentFileZStreamPos64

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 321 · prototype

```
ZPOS64_T ZEXPORT unzGetCurrentFileZStreamPos64(unzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106642"></a>

## unzOpenCurrentFile

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 331 · prototype

```
int ZEXPORT unzOpenCurrentFile(unzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106643"></a>

## unzOpenCurrentFilePassword

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 337 · prototype

```
int ZEXPORT unzOpenCurrentFilePassword(unzFile file,const char * password)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106644"></a>

## unzOpenCurrentFile2

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 345 · prototype

```
int ZEXPORT unzOpenCurrentFile2(unzFile file,int * method,int * level,int raw)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106645"></a>

## unzOpenCurrentFile3

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 358 · prototype

```
int ZEXPORT unzOpenCurrentFile3(unzFile file,int * method,int * level,int raw,const char * password)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106646"></a>

## unzCloseCurrentFile

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 373 · prototype

```
int ZEXPORT unzCloseCurrentFile(unzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106647"></a>

## unzReadCurrentFile

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 379 · prototype

```
int ZEXPORT unzReadCurrentFile(unzFile file,voidp buf,unsigned len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106648"></a>

## unztell

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 393 · prototype

```
z_off_t ZEXPORT unztell(unzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106649"></a>

## unztell64

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 395 · prototype

```
ZPOS64_T ZEXPORT unztell64(unzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106650"></a>

## unzeof

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 400 · prototype

```
int ZEXPORT unzeof(unzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106651"></a>

## unzGetLocalExtrafield

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 405 · prototype

```
int ZEXPORT unzGetLocalExtrafield(unzFile file,voidp buf,unsigned len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106652"></a>

## unzGetOffset64

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 424 · prototype

```
ZPOS64_T ZEXPORT unzGetOffset64(unzFile file)
```

Комментарий исходника

```
Get the current file offset
```

<a id="sym-2106653"></a>

## unzGetOffset

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 425 · prototype

```
uLong ZEXPORT unzGetOffset(unzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106654"></a>

## unzSetOffset64

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 428 · prototype

```
int ZEXPORT unzSetOffset64(unzFile file,ZPOS64_T pos)
```

Комментарий исходника

```
Set the current file offset
```

<a id="sym-2106655"></a>

## unzSetOffset

Source/ThirdParty/zlib/1.3/include/minizip/unzip.h, строка 429 · prototype

```
int ZEXPORT unzSetOffset(unzFile file,uLong pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106656"></a>

## zipOpen

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 116 · prototype

```
zipFile ZEXPORT zipOpen(const char * pathname,int append)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106657"></a>

## zipOpen64

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 117 · prototype

```
zipFile ZEXPORT zipOpen64(const void * pathname,int append)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106658"></a>

## zipOpen2

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 137 · prototype

```
zipFile ZEXPORT zipOpen2(const char * pathname,int append,zipcharpc * globalcomment,zlib_filefunc_def * pzlib_filefunc_def)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106659"></a>

## zipOpen2_64

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 142 · prototype

```
zipFile ZEXPORT zipOpen2_64(const void * pathname,int append,zipcharpc * globalcomment,zlib_filefunc64_def * pzlib_filefunc_def)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106660"></a>

## zipOpen3

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 147 · prototype

```
zipFile ZEXPORT zipOpen3(const void * pathname,int append,zipcharpc * globalcomment,zlib_filefunc64_32_def * pzlib_filefunc64_32_def)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106661"></a>

## zipOpenNewFileInZip

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 152 · prototype

```
int ZEXPORT zipOpenNewFileInZip(zipFile file,const char * filename,const zip_fileinfo * zipfi,const void * extrafield_local,uInt size_extrafield_local,const void * extrafield_global,uInt size_extrafield_global,const char * comment,int method,int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106662"></a>

## zipOpenNewFileInZip64

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 163 · prototype

```
int ZEXPORT zipOpenNewFileInZip64(zipFile file,const char * filename,const zip_fileinfo * zipfi,const void * extrafield_local,uInt size_extrafield_local,const void * extrafield_global,uInt size_extrafield_global,const char * comment,int method,int level,int zip64)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106663"></a>

## zipOpenNewFileInZip2

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 192 · prototype

```
int ZEXPORT zipOpenNewFileInZip2(zipFile file,const char * filename,const zip_fileinfo * zipfi,const void * extrafield_local,uInt size_extrafield_local,const void * extrafield_global,uInt size_extrafield_global,const char * comment,int method,int level,int raw)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106664"></a>

## zipOpenNewFileInZip2_64

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 205 · prototype

```
int ZEXPORT zipOpenNewFileInZip2_64(zipFile file,const char * filename,const zip_fileinfo * zipfi,const void * extrafield_local,uInt size_extrafield_local,const void * extrafield_global,uInt size_extrafield_global,const char * comment,int method,int level,int raw,int zip64)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106665"></a>

## zipOpenNewFileInZip3

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 221 · prototype

```
int ZEXPORT zipOpenNewFileInZip3(zipFile file,const char * filename,const zip_fileinfo * zipfi,const void * extrafield_local,uInt size_extrafield_local,const void * extrafield_global,uInt size_extrafield_global,const char * comment,int method,int level,int raw,int windowBits,int memLevel,int strategy,const char * password,uLong crcForCrypting)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106666"></a>

## zipOpenNewFileInZip3_64

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 238 · prototype

```
int ZEXPORT zipOpenNewFileInZip3_64(zipFile file,const char * filename,const zip_fileinfo * zipfi,const void * extrafield_local,uInt size_extrafield_local,const void * extrafield_global,uInt size_extrafield_global,const char * comment,int method,int level,int raw,int windowBits,int memLevel,int strategy,const char * password,uLong crcForCrypting,int zip64)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106667"></a>

## zipOpenNewFileInZip4

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 263 · prototype

```
int ZEXPORT zipOpenNewFileInZip4(zipFile file,const char * filename,const zip_fileinfo * zipfi,const void * extrafield_local,uInt size_extrafield_local,const void * extrafield_global,uInt size_extrafield_global,const char * comment,int method,int level,int raw,int windowBits,int memLevel,int strategy,const char * password,uLong crcForCrypting,uLong versionMadeBy,uLong flagBase)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106668"></a>

## zipOpenNewFileInZip4_64

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 283 · prototype

```
int ZEXPORT zipOpenNewFileInZip4_64(zipFile file,const char * filename,const zip_fileinfo * zipfi,const void * extrafield_local,uInt size_extrafield_local,const void * extrafield_global,uInt size_extrafield_global,const char * comment,int method,int level,int raw,int windowBits,int memLevel,int strategy,const char * password,uLong crcForCrypting,uLong versionMadeBy,uLong flagBase,int zip64)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106669"></a>

## zipWriteInFileInZip

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 309 · prototype

```
int ZEXPORT zipWriteInFileInZip(zipFile file,const void * buf,unsigned len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106670"></a>

## zipCloseFileInZip

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 316 · prototype

```
int ZEXPORT zipCloseFileInZip(zipFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106671"></a>

## zipCloseFileInZipRaw

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 321 · prototype

```
int ZEXPORT zipCloseFileInZipRaw(zipFile file,uLong uncompressed_size,uLong crc32)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106672"></a>

## zipCloseFileInZipRaw64

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 325 · prototype

```
int ZEXPORT zipCloseFileInZipRaw64(zipFile file,ZPOS64_T uncompressed_size,uLong crc32)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106673"></a>

## zipClose

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 335 · prototype

```
int ZEXPORT zipClose(zipFile file,const char * global_comment)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106674"></a>

## zipRemoveExtraInfoBlock

Source/ThirdParty/zlib/1.3/include/minizip/zip.h, строка 342 · prototype

```
int ZEXPORT zipRemoveExtraInfoBlock(char * pData,int * dataLen,short sHeader)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106675"></a>

## zlibVersion

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 220 · prototype

```
ZEXTERN const char * ZEXPORT zlibVersion(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106676"></a>

## deflate

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 250 · prototype

```
ZEXTERN int ZEXPORT deflate(z_streamp strm,int flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106677"></a>

## deflateEnd

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 363 · prototype

```
ZEXTERN int ZEXPORT deflateEnd(z_streamp strm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106678"></a>

## inflate

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 401 · prototype

```
ZEXTERN int ZEXPORT inflate(z_streamp strm,int flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106679"></a>

## inflateEnd

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 521 · prototype

```
ZEXTERN int ZEXPORT inflateEnd(z_streamp strm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106680"></a>

## deflateSetDictionary

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 611 · prototype

```
ZEXTERN int ZEXPORT deflateSetDictionary(z_streamp strm,const Bytef * dictionary,uInt dictLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106681"></a>

## deflateGetDictionary

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 655 · prototype

```
ZEXTERN int ZEXPORT deflateGetDictionary(z_streamp strm,Bytef * dictionary,uInt * dictLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106682"></a>

## deflateCopy

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 677 · prototype

```
ZEXTERN int ZEXPORT deflateCopy(z_streamp dest,z_streamp source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106683"></a>

## deflateReset

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 695 · prototype

```
ZEXTERN int ZEXPORT deflateReset(z_streamp strm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106684"></a>

## deflateParams

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 706 · prototype

```
ZEXTERN int ZEXPORT deflateParams(z_streamp strm,int level,int strategy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106685"></a>

## deflateTune

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 744 · prototype

```
ZEXTERN int ZEXPORT deflateTune(z_streamp strm,int good_length,int max_lazy,int nice_length,int max_chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106686"></a>

## deflateBound

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 761 · prototype

```
ZEXTERN uLong ZEXPORT deflateBound(z_streamp strm,uLong sourceLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106687"></a>

## deflatePending

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 776 · prototype

```
ZEXTERN int ZEXPORT deflatePending(z_streamp strm,unsigned * pending,int * bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106688"></a>

## deflatePrime

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 791 · prototype

```
ZEXTERN int ZEXPORT deflatePrime(z_streamp strm,int bits,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106689"></a>

## deflateSetHeader

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 808 · prototype

```
ZEXTERN int ZEXPORT deflateSetHeader(z_streamp strm,gz_headerp head)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106690"></a>

## inflateSetDictionary

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 888 · prototype

```
ZEXTERN int ZEXPORT inflateSetDictionary(z_streamp strm,const Bytef * dictionary,uInt dictLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106691"></a>

## inflateGetDictionary

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 911 · prototype

```
ZEXTERN int ZEXPORT inflateGetDictionary(z_streamp strm,Bytef * dictionary,uInt * dictLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106692"></a>

## inflateSync

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 926 · prototype

```
ZEXTERN int ZEXPORT inflateSync(z_streamp strm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106693"></a>

## inflateCopy

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 945 · prototype

```
ZEXTERN int ZEXPORT inflateCopy(z_streamp dest,z_streamp source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106694"></a>

## inflateReset

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 961 · prototype

```
ZEXTERN int ZEXPORT inflateReset(z_streamp strm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106695"></a>

## inflateReset2

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 972 · prototype

```
ZEXTERN int ZEXPORT inflateReset2(z_streamp strm,int windowBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106696"></a>

## inflatePrime

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 986 · prototype

```
ZEXTERN int ZEXPORT inflatePrime(z_streamp strm,int bits,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106697"></a>

## inflateMark

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1007 · prototype

```
ZEXTERN long ZEXPORT inflateMark(z_streamp strm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106698"></a>

## inflateGetHeader

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1035 · prototype

```
ZEXTERN int ZEXPORT inflateGetHeader(z_streamp strm,gz_headerp head)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106699"></a>

## inflateBack

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1101 · prototype

```
ZEXTERN int ZEXPORT inflateBack(z_streamp strm,in_func in,void FAR * in_desc,out_func out,void FAR * out_desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106700"></a>

## inflateBackEnd

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1171 · prototype

```
ZEXTERN int ZEXPORT inflateBackEnd(z_streamp strm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106701"></a>

## zlibCompileFlags

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1179 · prototype

```
ZEXTERN uLong ZEXPORT zlibCompileFlags(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106702"></a>

## compress

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1232 · prototype

```
ZEXTERN int ZEXPORT compress(Bytef * dest,uLongf * destLen,const Bytef * source,uLong sourceLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106703"></a>

## compress2

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1247 · prototype

```
ZEXTERN int ZEXPORT compress2(Bytef * dest,uLongf * destLen,const Bytef * source,uLong sourceLen,int level)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106704"></a>

## compressBound

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1263 · prototype

```
ZEXTERN uLong ZEXPORT compressBound(uLong sourceLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106705"></a>

## uncompress

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1270 · prototype

```
ZEXTERN int ZEXPORT uncompress(Bytef * dest,uLongf * destLen,const Bytef * source,uLong sourceLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106706"></a>

## uncompress2

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1288 · prototype

```
ZEXTERN int ZEXPORT uncompress2(Bytef * dest,uLongf * destLen,const Bytef * source,uLong * sourceLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106707"></a>

## gzdopen

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1345 · prototype

```
ZEXTERN gzFile ZEXPORT gzdopen(int fd,const char * mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106708"></a>

## gzbuffer

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1368 · prototype

```
ZEXTERN int ZEXPORT gzbuffer(gzFile file,unsigned size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106709"></a>

## gzsetparams

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1384 · prototype

```
ZEXTERN int ZEXPORT gzsetparams(gzFile file,int level,int strategy)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106710"></a>

## gzread

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1395 · prototype

```
ZEXTERN int ZEXPORT gzread(gzFile file,voidp buf,unsigned len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106711"></a>

## gzfread

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1425 · prototype

```
ZEXTERN z_size_t ZEXPORT gzfread(voidp buf,z_size_t size,z_size_t nitems,gzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106712"></a>

## gzwrite

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1451 · prototype

```
ZEXTERN int ZEXPORT gzwrite(gzFile file,voidpc buf,unsigned len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106713"></a>

## gzfwrite

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1457 · prototype

```
ZEXTERN z_size_t ZEXPORT gzfwrite(voidpc buf,z_size_t size,z_size_t nitems,gzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106714"></a>

## gzprintf

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1471 · prototype

```
ZEXTERN int ZEXPORTVA gzprintf(gzFile file,const char * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106715"></a>

## gzputs

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1486 · prototype

```
ZEXTERN int ZEXPORT gzputs(gzFile file,const char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106716"></a>

## gzgets

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1494 · prototype

```
ZEXTERN char * ZEXPORT gzgets(gzFile file,char * buf,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106717"></a>

## gzputc

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1508 · prototype

```
ZEXTERN int ZEXPORT gzputc(gzFile file,int c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106718"></a>

## gzgetc

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1514 · prototype

```
ZEXTERN int ZEXPORT gzgetc(gzFile file)
```

[Одноимённые определения макроса](macros.md#macro-2303)

<a id="sym-2106719"></a>

## gzungetc

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1523 · prototype

```
ZEXTERN int ZEXPORT gzungetc(int c,gzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106720"></a>

## gzflush

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1535 · prototype

```
ZEXTERN int ZEXPORT gzflush(gzFile file,int flush)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106721"></a>

## gzrewind

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1570 · prototype

```
ZEXTERN int ZEXPORT gzrewind(gzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106722"></a>

## gzeof

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1598 · prototype

```
ZEXTERN int ZEXPORT gzeof(gzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106723"></a>

## gzdirect

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1613 · prototype

```
ZEXTERN int ZEXPORT gzdirect(gzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106724"></a>

## gzclose

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1634 · prototype

```
ZEXTERN int ZEXPORT gzclose(gzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106725"></a>

## gzclose_r

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1647 · prototype

```
ZEXTERN int ZEXPORT gzclose_r(gzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106726"></a>

## gzclose_w

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1648 · prototype

```
ZEXTERN int ZEXPORT gzclose_w(gzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106727"></a>

## gzerror

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1659 · prototype

```
ZEXTERN const char * ZEXPORT gzerror(gzFile file,int * errnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106728"></a>

## gzclearerr

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1675 · prototype

```
ZEXTERN void ZEXPORT gzclearerr(gzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106729"></a>

## adler32

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1692 · prototype

```
ZEXTERN uLong ZEXPORT adler32(uLong adler,const Bytef * buf,uInt len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106730"></a>

## adler32_z

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1712 · prototype

```
ZEXTERN uLong ZEXPORT adler32_z(uLong adler,const Bytef * buf,z_size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106731"></a>

## crc32

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1730 · prototype

```
ZEXTERN uLong ZEXPORT crc32(uLong crc,const Bytef * buf,uInt len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106732"></a>

## crc32_z

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1748 · prototype

```
ZEXTERN uLong ZEXPORT crc32_z(uLong crc,const Bytef * buf,z_size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106733"></a>

## crc32_combine_op

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1771 · prototype

```
ZEXTERN uLong ZEXPORT crc32_combine_op(uLong crc1,uLong crc2,uLong op)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106734"></a>

## deflateInit_

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1784 · prototype

```
ZEXTERN int ZEXPORT deflateInit_(z_streamp strm,int level,const char * version,int stream_size)
```

Комментарий исходника

```
deflateInit and inflateInit are macros to allow checking the zlib version
and the compiler's view of z_stream:
```

<a id="sym-2106735"></a>

## inflateInit_

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1786 · prototype

```
ZEXTERN int ZEXPORT inflateInit_(z_streamp strm,const char * version,int stream_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106736"></a>

## deflateInit2_

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1788 · prototype

```
ZEXTERN int ZEXPORT deflateInit2_(z_streamp strm,int level,int method,int windowBits,int memLevel,int strategy,const char * version,int stream_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106737"></a>

## inflateInit2_

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1792 · prototype

```
ZEXTERN int ZEXPORT inflateInit2_(z_streamp strm,int windowBits,const char * version,int stream_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106738"></a>

## inflateBackInit_

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1794 · prototype

```
ZEXTERN int ZEXPORT inflateBackInit_(z_streamp strm,int windowBits,unsigned char FAR * window,const char * version,int stream_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106739"></a>

## gzgetc_

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1842 · prototype

```
ZEXTERN int ZEXPORT gzgetc_(gzFile file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106740"></a>

## gzopen64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1859 · prototype

```
ZEXTERN gzFile ZEXPORT gzopen64(const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106741"></a>

## gzseek64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1860 · prototype

```
ZEXTERN z_off64_t ZEXPORT gzseek64(gzFile,z_off64_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106742"></a>

## gztell64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1861 · prototype

```
ZEXTERN z_off64_t ZEXPORT gztell64(gzFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106743"></a>

## gzoffset64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1862 · prototype

```
ZEXTERN z_off64_t ZEXPORT gzoffset64(gzFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106744"></a>

## adler32_combine64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1863 · prototype

```
ZEXTERN uLong ZEXPORT adler32_combine64(uLong,uLong,z_off64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106745"></a>

## crc32_combine64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1864 · prototype

```
ZEXTERN uLong ZEXPORT crc32_combine64(uLong,uLong,z_off64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106746"></a>

## crc32_combine_gen64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1865 · prototype

```
ZEXTERN uLong ZEXPORT crc32_combine_gen64(z_off64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106747"></a>

## gzopen64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1887 · prototype

```
ZEXTERN gzFile ZEXPORT gzopen64(const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106748"></a>

## gzseek64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1888 · prototype

```
ZEXTERN z_off_t ZEXPORT gzseek64(gzFile,z_off_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106749"></a>

## gztell64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1889 · prototype

```
ZEXTERN z_off_t ZEXPORT gztell64(gzFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106750"></a>

## gzoffset64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1890 · prototype

```
ZEXTERN z_off_t ZEXPORT gzoffset64(gzFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106751"></a>

## adler32_combine64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1891 · prototype

```
ZEXTERN uLong ZEXPORT adler32_combine64(uLong,uLong,z_off_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106752"></a>

## crc32_combine64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1892 · prototype

```
ZEXTERN uLong ZEXPORT crc32_combine64(uLong,uLong,z_off_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106753"></a>

## crc32_combine_gen64

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1893 · prototype

```
ZEXTERN uLong ZEXPORT crc32_combine_gen64(z_off_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106754"></a>

## gzopen

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1896 · prototype

```
ZEXTERN gzFile ZEXPORT gzopen(const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106755"></a>

## gzseek

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1897 · prototype

```
ZEXTERN z_off_t ZEXPORT gzseek(gzFile,z_off_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106756"></a>

## gztell

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1898 · prototype

```
ZEXTERN z_off_t ZEXPORT gztell(gzFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106757"></a>

## gzoffset

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1899 · prototype

```
ZEXTERN z_off_t ZEXPORT gzoffset(gzFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106758"></a>

## adler32_combine

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1900 · prototype

```
ZEXTERN uLong ZEXPORT adler32_combine(uLong,uLong,z_off_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106759"></a>

## crc32_combine

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1901 · prototype

```
ZEXTERN uLong ZEXPORT crc32_combine(uLong,uLong,z_off_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106760"></a>

## crc32_combine_gen

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1902 · prototype

```
ZEXTERN uLong ZEXPORT crc32_combine_gen(z_off_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106761"></a>

## adler32_combine

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1907 · prototype

```
ZEXTERN uLong ZEXPORT adler32_combine(uLong,uLong,z_off_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106762"></a>

## crc32_combine

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1908 · prototype

```
ZEXTERN uLong ZEXPORT crc32_combine(uLong,uLong,z_off_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106763"></a>

## crc32_combine_gen

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1909 · prototype

```
ZEXTERN uLong ZEXPORT crc32_combine_gen(z_off_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106764"></a>

## zError

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1914 · prototype

```
ZEXTERN const char * ZEXPORT zError(int)
```

Комментарий исходника

```
undocumented functions
```

<a id="sym-2106765"></a>

## inflateSyncPoint

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1915 · prototype

```
ZEXTERN int ZEXPORT inflateSyncPoint(z_streamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106766"></a>

## get_crc_table

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1916 · prototype

```
ZEXTERN const z_crc_t FAR * ZEXPORT get_crc_table(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106767"></a>

## inflateUndermine

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1917 · prototype

```
ZEXTERN int ZEXPORT inflateUndermine(z_streamp,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106768"></a>

## inflateValidate

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1918 · prototype

```
ZEXTERN int ZEXPORT inflateValidate(z_streamp,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106769"></a>

## inflateCodesUsed

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1919 · prototype

```
ZEXTERN unsigned long ZEXPORT inflateCodesUsed(z_streamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106770"></a>

## inflateResetKeep

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1920 · prototype

```
ZEXTERN int ZEXPORT inflateResetKeep(z_streamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106771"></a>

## deflateResetKeep

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1921 · prototype

```
ZEXTERN int ZEXPORT deflateResetKeep(z_streamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106772"></a>

## gzopen_w

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1923 · prototype

```
ZEXTERN gzFile ZEXPORT gzopen_w(const wchar_t * path,const char * mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106773"></a>

## gzvprintf

Source/ThirdParty/zlib/1.3/include/zlib.h, строка 1928 · prototype

```
ZEXTERN int ZEXPORTVA gzvprintf(gzFile file,const char * format,va_list va)
```

Реализация для этой записи пока не установлена.

<a id="sym-2106774"></a>

## __init__

Plugins/AI/MLAdapter/Source/python/tests/mock_server.py, строка 9 · function

```
__init__(self)
```

AST · строки 9–12

```
11 Записывает в self.__dict__[Client.FUNCNAME_LIST_FUNCTIONS] значение self._list_functions
12 Записывает в self.__dict__[Client.FUNCNAME_PING] значение self._ping
```

<a id="sym-2106775"></a>

## sum

Plugins/AI/MLAdapter/Source/python/tests/mock_server.py, строка 14 · function

```
sum(self, x, y)
```

AST · строки 14–15

```
15 Возвращает x + y
```

<a id="sym-2106776"></a>

## foo

Plugins/AI/MLAdapter/Source/python/tests/mock_server.py, строка 17 · function

```
foo(self)
```

AST · строки 17–18

```
18 Возвращает True
```

<a id="sym-2106777"></a>

## _ping

Plugins/AI/MLAdapter/Source/python/tests/mock_server.py, строка 20 · function

```
_ping(self)
```

AST · строки 20–21

```
21 Возвращает True
```

<a id="sym-2106778"></a>

## _list_functions

Plugins/AI/MLAdapter/Source/python/tests/mock_server.py, строка 23 · function

```
_list_functions(self)
```

AST · строки 23–24

```
24 Возвращает [Client.FUNCNAME_LIST_FUNCTIONS, Client.FUNCNAME_PING, 'foo', 'sum', 'non_implemented']
```

<a id="sym-2106779"></a>

## __init__

Plugins/AI/MLAdapter/Source/python/tests/mock_server.py, строка 28 · function

```
__init__(self, port, dispatcher=MockFunctions())
```

AST · строки 28–34

```
29 Вызывает super(MockServer, self).__init__(dispatcher, pack_encoding=None)
30 Вызывает self.listen(msgpackrpc.Address(utils.LOCALHOST, port))
32 Операция — import threading
33 Записывает в self._thread значение threading.Thread(target=self.start)
34 Вызывает self._thread.start()
```

<a id="sym-2106780"></a>

## close

Plugins/AI/MLAdapter/Source/python/tests/mock_server.py, строка 36 · function

```
close(self)
```

AST · строки 36–39

```
38 Вызывает self.stop()
39 Вызывает self._thread.join(timeout=0.01)
```

<a id="sym-2106781"></a>

## __enter__

Plugins/AI/MLAdapter/Source/python/tests/mock_server.py, строка 41 · function

```
__enter__(self)
```

AST · строки 41–42

```
42 Возвращает self
```

<a id="sym-2106782"></a>

## __exit__

Plugins/AI/MLAdapter/Source/python/tests/mock_server.py, строка 44 · function

```
__exit__(self, exc_type, exc_val, exc_tb)
```

AST файла · строки 44–47

```
46 Вызывает self.stop()
47 Вызывает self._thread.join(timeout=0.01)
```

<a id="sym-2106783"></a>

## launch_env

Plugins/AI/MLAdapter/Source/python/tests/test_all_env.py, строка 16 · function

```
launch_env(env_name)
```

AST · строки 16–26

```
17 Защищённый блок — try
18   Записывает в env значение gym.make(env_name, server_port=None, timeout=10)
19   Обработчик исключения — except gym.error.Error
20     Вызывает print('{}: FAILED TO LAUNCH'.format(env_name))
21     Завершает вызов без значения
22 Вызывает env.reset()
23 Цикл с условием — while not env.game_over
24   Вызывает env.step(random_action(env))
25 Вызывает print('{}: done'.format(env_name))
26 Вызывает env.close()
```

<a id="sym-2106784"></a>

## test_free_socket

Plugins/AI/MLAdapter/Source/python/tests/test_client.py, строка 12 · function

```
test_free_socket(self)
```

AST · строки 12–15

```
13 Записывает в port значение utils.find_available_port()
14 Вызывает self.assertTrue(port > 0)
15 Вызывает self.assertTrue(utils.is_port_available(port))
```

<a id="sym-2106785"></a>

## test_connection_timeout

Plugins/AI/MLAdapter/Source/python/tests/test_client.py, строка 19 · function

```
test_connection_timeout(self)
```

AST · строки 19–22

```
20 Записывает в c значение Client(timeout=0.01, server_port=None)
21 В контексте — with self.assertRaises(ConnectionTimeoutError)
22   Вызывает c.call('foo')
```

<a id="sym-2106786"></a>

## test_reconnection_limit

Plugins/AI/MLAdapter/Source/python/tests/test_client.py, строка 24 · function

```
test_reconnection_limit(self)
```

AST · строки 24–30

```
25 Записывает в timeout значение 1024
26 Записывает в c значение Client(timeout=timeout, server_port=None, reconnect_limit=1)
27 Записывает в time_start значение time()
28 В контексте — with self.assertRaises(ReconnectionLimitReached)
29   Вызывает c.ensure_connection()
30 Вызывает self.assertLess(time() - time_start, timeout)
```

<a id="sym-2106787"></a>

## test_reconnect_to_new

Plugins/AI/MLAdapter/Source/python/tests/test_client.py, строка 32 · function

```
test_reconnect_to_new(self)
```

AST · строки 32–41

```
33 Записывает в c значение Client(server_port=None, reconnect_limit=100)
34 Операция — import concurrent.futures
35 В контексте — with concurrent.futures.ThreadPoolExecutor() as executor: # calling rpc function before the server is launched. The call should just hang in there waiting for the # server to come on line (up until set limit of reconnect attempts)
38   Записывает в future значение executor.submit(c.call, 'sum', 1, 2)
39   В контексте — with MockServer(c.address.port) as s
40     Записывает в return_value значение future.result()
41     Вызывает self.assertEqual(return_value, 3)
```

<a id="sym-2106788"></a>

## test_rcp_functions

Plugins/AI/MLAdapter/Source/python/tests/test_client.py, строка 43 · function

```
test_rcp_functions(self)
```

AST · строки 43–52

```
44 Записывает в c значение Client()
45 В контексте — with MockServer(c.address.port) as s
46   Вызывает self.assertTrue(c.call('foo'))
47   В контексте — with self.assertRaises(RPCError)
48     Вызывает c.call('not_existing')
50   Вызывает c.add_functions()
51   Вызывает self.assertTrue(c.call(Client.FUNCNAME_PING))
52   Вызывает self.assertTrue(c.call('sum', 1, 2) == c.sum(1, 2))
```

<a id="sym-2106789"></a>

## equal

Plugins/AI/MLAdapter/Source/python/tests/test_env_core.py, строка 11 · function

```
equal(a, b)
```

AST · строки 11–21

```
12 Если '__eq__' in a.__class__.__dict__
13   Возвращает a == b
15 Если a.__class__ != b.__class__
16   Возвращает False
18 Цикл — for key in a.__dict__
19   Если a.__dict__[key] != b.__dict__[key]
20     Возвращает False
21 Возвращает True
```

<a id="sym-2106790"></a>

## random_string

Plugins/AI/MLAdapter/Source/python/tests/test_env_core.py, строка 24 · function

```
random_string(length)
```

AST · строки 24–26

```
25 Записывает в letters значение string.ascii_letters
26 Возвращает ''.join(random.choice(letters) for _ in range(length))
```

<a id="sym-2106791"></a>

## test_creation_from_json

Plugins/AI/MLAdapter/Source/python/tests/test_env_core.py, строка 30 · function

```
test_creation_from_json(self)
```

AST · строки 30–37

```
31 Записывает в from_json значение AgentConfig.from_json('{}')
32 Записывает в default значение AgentConfig()
33 Вызывает self.assertTrue(equal(from_json, default))
34 Вызывает self.assertEqual(default.as_json, from_json.as_json)
36 В контексте — with self.assertRaises(json.JSONDecodeError)
37   Вызывает AgentConfig.from_json('{')
```

<a id="sym-2106792"></a>

## test_configuring

Plugins/AI/MLAdapter/Source/python/tests/test_env_core.py, строка 39 · function

```
test_configuring(self)
```

AST · строки 39–62

```
40 Записывает в c значение AgentConfig()
41 В контексте — with self.assertRaises(ValueError)
42   Вызывает c.add_sensor('sensor1', 'param1')
44 Вызывает self.assertTrue(len(c.sensors) == 0)
45 Вызывает c.add_sensor('sensor1', {'param1': 'value1'})
46 Вызывает self.assertTrue(len(c.sensors) == 1)
47 Вызывает self.assertEqual(c.sensors['sensor1']['params'], {'param1': 'value1'})
48 Вызывает c.add_sensor('sensor1', {'param2': 'value2'})
49 Вызывает self.assertTrue(len(c.sensors) == 1)
50 Вызывает self.assertEqual(c.sensors['sensor1']['params'], {'param2': 'value2'})
51 В контексте — with self.assertRaises(KeyError)
52   Записывает в tmp значение c.sensors['sensor1']['params']['param1']
54 Вызывает self.assertTrue(len(c.actuators) == 0)
55 Вызывает c.add_actuator('actuator1', {'param1': 'value1'})
56 Вызывает self.assertTrue(len(c.actuators) == 1)
57 Вызывает self.assertEqual(c.actuators['actuator1']['params'], {'param1': 'value1'})
58 Вызывает c.add_actuator('actuator1', {'param2': 'value2'})
59 Вызывает self.assertTrue(len(c.actuators) == 1)
60 Вызывает self.assertEqual(c.actuators['actuator1']['params'], {'param2': 'value2'})
61 В контексте — with self.assertRaises(KeyError)
62   Записывает в tmp значение c.actuators['actuator1']['params']['param1']
```

<a id="sym-2106793"></a>

## test_export_to_json

Plugins/AI/MLAdapter/Source/python/tests/test_env_core.py, строка 64 · function

```
test_export_to_json(self)
```

AST · строки 64–83

```
65 Записывает в labels значение [random_string(10) for _ in range(6)]
66 Записывает в c значение AgentConfig()
67 Записывает в c.avatarClassName значение 'Foo'
68 Записывает в c.agentClassName значение 'Bar'
69 Вызывает c.add_sensor(labels[0], {labels[1]: labels[2]})
70 Вызывает c.add_actuator(labels[3], {labels[4]: labels[5]})
71 Записывает в as_json значение c.as_json
72 Вызывает self.assertTrue(as_json)
73 Вызывает self.assertIn('Foo', as_json)
74 Вызывает self.assertIn('Bar', as_json)
75 Записывает в c.avatarClassName значение ''
76 Записывает в as_json значение c.as_json
77 Вызывает self.assertNotIn('Foo', as_json)
78 Вызывает self.assertIn('Bar', as_json)
79 Цикл — for s in labels
80   Вызывает self.assertIn(s, as_json)
82 Записывает в d значение AgentConfig.from_json(as_json)
83 Вызывает self.assertTrue(equal(c, d))
```

<a id="sym-2106794"></a>

## test_no_auto_connect

Plugins/AI/MLAdapter/Source/python/tests/test_env_core.py, строка 87 · function

```
test_no_auto_connect(self)
```

AST · строки 87–93

```
88 Записывает в env значение UnrealEnv(auto_connect=False)
89 Вызывает self.assertFalse(env.is_connected())
90 В контексте — with self.assertRaises(NotConnected)
91   Вызывает env.reset()
92 Вызывает env.close()
93 Вызывает self.assertIsNone(env.conn)
```

<a id="sym-2106795"></a>

## test_environment_variables

Plugins/AI/MLAdapter/Source/python/tests/test_run_params.py, строка 11 · function

```
test_environment_variables(self)
```

AST · строки 11–16

```
12 Операция — import os
13 Вызывает self.assertIsNotNone(runner.UEDEVBINKEY)
14 Вызывает self.assertNotEqual(runner.UEDEVBINKEY, '')
15 Вызывает self.assertIn(runner.UEDEVBINKEY, os.environ)
16 Вызывает self.assertTrue(os.path.isdir(os.environ[runner.UEDEVBINKEY]))
```

<a id="sym-2106796"></a>

## test_exec_path

Plugins/AI/MLAdapter/Source/python/tests/test_run_params.py, строка 18 · function

```
test_exec_path(self)
```

AST · строки 18–28

```
19 Операция — import os
20 Записывает в bin_path значение os.environ[runner.UEDEVBINKEY]
21 Вызывает self.assertIn(bin_path, runner._get_exec_path())
22 Вызывает runner.set_executable('')
23 Вызывает self.assertNotIn(bin_path, runner._get_exec_path())
24 Вызывает runner.set_executable('foobar')
25 Вызывает self.assertIn('foobar', runner._get_exec_path())
26 Вызывает runner.set_executable(None)
27 Вызывает self.assertNotIn('foobar', runner._get_exec_path())
28 Вызывает self.assertIn(bin_path, runner._get_exec_path())
```

<a id="sym-2106797"></a>

## test_creation

Plugins/AI/MLAdapter/Source/python/tests/test_run_params.py, строка 32 · function

```
test_creation(self)
```

AST · строки 32–34

```
33 Записывает в params значение UEParams.from_args(None)
34 Вызывает self.assertIsNotNone(params)
```

<a id="sym-2106798"></a>

## test_setting_default_map

Plugins/AI/MLAdapter/Source/python/tests/test_run_params.py, строка 36 · function

```
test_setting_default_map(self)
```

AST · строки 36–48

```
37 Записывает в old_map_name значение 'foo'
38 Записывает в new_map_name значение 'bar'
40 Записывает в params значение UEParams.from_args(None)
41 Вызывает self.assertEqual(params.map_name, '')
42 Вызывает params.set_default_map_name(new_map_name)
43 Вызывает self.assertEqual(params.map_name, new_map_name)
45 Записывает в params значение UEParams(map_name=old_map_name)
46 Вызывает self.assertEqual(params.map_name, old_map_name)
47 Вызывает params.set_default_map_name(new_map_name)
48 Вызывает self.assertEqual(params.map_name, new_map_name)
```

<a id="sym-2106799"></a>

## test_options

Plugins/AI/MLAdapter/Source/python/tests/test_run_params.py, строка 50 · function

```
test_options(self)
```

AST · строки 50–80

```
51 Записывает в option_name значение 'foobar'
54 Записывает в params значение UEParams()
55 Вызывает self.assertNotIn(option_name, params.as_command_line())
56 Вызывает params.add_option(option_name)
57 Вызывает self.assertIn(option_name, params.as_command_line())
60 Записывает в params2 значение UEParams()
61 Вызывает params2.set_enable_option(option_name, True)
62 Вызывает self.assertEqual(params.as_command_line(), params2.as_command_line())
65 Вызывает params.set_enable_option(option_name, False)
66 Вызывает self.assertNotIn(option_name, params.as_command_line())
68 Цикл — for _ in range(10)
69   Вызывает params.set_enable_option(option_name, True)
70 Вызывает self.assertIn(option_name, params.as_command_line())
71 Вызывает params.set_enable_option(option_name, False)
72 Вызывает self.assertNotIn(option_name, params.as_command_line())
75 Записывает в options значение [option_name+str(i) for i in range(10)]
76 Записывает в params значение UEParams()
77 Вызывает params.add_option(options)
78 Записывает в cmd значение params.as_command_line()
79 Цикл — for o in options
80   Вызывает self.assertIn(o, cmd)
```

<a id="sym-2106800"></a>

## test_params

Plugins/AI/MLAdapter/Source/python/tests/test_run_params.py, строка 82 · function

```
test_params(self)
```

AST · строки 82–105

```
83 Записывает в param_name значение 'foobar'
84 Записывает в param_value значение 'baz'
85 Записывает в param_value2 значение 'qux'
88 Записывает в params значение UEParams()
89 Вызывает self.assertNotIn(param_name, params.as_command_line())
90 Вызывает self.assertNotIn(param_value, params.as_command_line())
91 Вызывает params.add_param(param_name, param_value)
92 Вызывает self.assertIn(param_name, params.as_command_line())
93 Вызывает self.assertIn(param_value, params.as_command_line())
96 Вызывает params.add_param(param_name, param_value2)
97 Вызывает self.assertIn(param_name, params.as_command_line())
98 Вызывает self.assertIn(param_value2, params.as_command_line())
99 Вызывает self.assertNotIn(param_value, params.as_command_line())
102 Вызывает params.remove_param(param_name)
103 Вызывает self.assertNotIn(param_name, params.as_command_line())
104 Вызывает self.assertNotIn(param_value2, params.as_command_line())
105 Вызывает self.assertNotIn(param_value, params.as_command_line())
```

<a id="sym-2106801"></a>

## test_command_line_construction

Plugins/AI/MLAdapter/Source/python/tests/test_run_params.py, строка 107 · function

```
test_command_line_construction(self)
```

AST · строки 107–115

```
108 Записывает в map_name значение 'foobar'
109 Записывает в custom_value значение 'bazqux'
110 Записывает в params значение UEParams(map_name=map_name, custom=custom_value)
111 Записывает в cmd значение params.as_command_line()
112 Вызывает self.assertIsNotNone(cmd)
113 Вызывает self.assertTrue(len(cmd) > 0)
114 Вызывает self.assertIn(map_name, cmd)
115 Вызывает self.assertIn(custom_value, cmd)
```

<a id="sym-2106802"></a>

## test_running

Plugins/AI/MLAdapter/Source/python/tests/test_run_params.py, строка 119 · function

```
test_running(self)
```

AST · строки 119–128

```
120 Записывает в logging_level значение logger.get_level()
122 Вызывает logger.set_level(logger.DISABLED)
123 Вызывает runner.set_executable('')
124 В контексте — with self.assertRaises(FailedToLaunch)
125   Вызывает UERunner.run(None, UEParams(), None)
126 Вызывает runner.set_executable(None)
128 Вызывает logger.set_level(logging_level)
```

<a id="sym-2106803"></a>

## test_invalid_json

Plugins/AI/MLAdapter/Source/python/tests/test_spaces.py, строка 24 · function

```
test_invalid_json(self)
```

AST · строки 24–28

```
25 Вызывает self.assertIsNone(spaces.gym_space_from_mladapter(''))
26 Вызывает self.assertIsNone(spaces.gym_space_from_mladapter(None))
27 В контексте — with self.assertRaises(json.JSONDecodeError)
28   Вызывает spaces.gym_space_from_mladapter('notjson')
```

<a id="sym-2106804"></a>

## test_invalid_parameters

Plugins/AI/MLAdapter/Source/python/tests/test_spaces.py, строка 30 · function

```
test_invalid_parameters(self)
```

AST · строки 30–34

```
31 В контексте — with self.assertRaises(TypeError)
32   Вызывает spaces.gym_space_from_list({'0': '0'})
33 В контексте — with self.assertRaises(TypeError)
34   Вызывает spaces.gym_space_from_list(1)
```

<a id="sym-2106805"></a>

## test_space_creation

Plugins/AI/MLAdapter/Source/python/tests/test_spaces.py, строка 36 · function

```
test_space_creation(self)
```

AST · строки 36–46

```
37 Записывает в space_samples значение [(('Discrete', 12), Discrete(12)), (('MultiDiscrete', 64), MultiDiscrete(64)), (('Box', (-2, 2, 7)), Box(-2, 2, shape=(7,)))]
41 Цикл — for sample in space_samples
42   Вызывает self.assertEqual(spaces.create_space(*sample[0]), sample[1])
44 Цикл — for sample in json_samples
45   Записывает в space значение spaces.gym_space_from_mladapter(sample[0])
46   Вызывает self.assertEqual(sample[1], space)
```

<a id="sym-2106806"></a>

## __init__

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/client.py, строка 21 · function

```
__init__(self, server_address=LOCALHOST, server_port=DEFAULT_PORT, timeout=DEFAULT_TIMEOUT, reconnect_limit=1024, **kwargs)
```

AST · строки 21–28

```
23 Если server_port is None
24   Записывает в server_port значение find_available_port(server_address)
26 Записывает в address значение msgpackrpc.Address(server_address, server_port)
28 Вызывает super().__init__(address, timeout=timeout, pack_encoding=None, reconnect_limit=reconnect_limit, **kwargs)
```

<a id="sym-2106807"></a>

## ensure_connection

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/client.py, строка 31 · function

```
ensure_connection(self)
```

AST · строки 31–39

```
32 Вызывает logger.info('attempting connection at at port {}:{}'.format(self.address.host, self.address.port))
33 Защищённый блок — try
34   Вызывает self.call(Client.FUNCNAME_PING)
35   Обработчик исключения — except TransportError as e: # a bit hacky, but if underlying CODEs change unit tests will catch it
37     Если e.CODE == 'Retry connection over the limit'
38       Выбрасывает исключение — raise ReconnectionLimitReached
39     Выбрасывает исключение — raise
```

<a id="sym-2106808"></a>

## _add_function

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/client.py, строка 41 · function

```
_add_function(self, function_name)
```

AST · строки 41–42

```
42 Записывает в self.__dict__[function_name] значение lambda *args: self.call(function_name, *args)
```

<a id="sym-2106809"></a>

## add_functions

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/client.py, строка 44 · function

```
add_functions(self)
```

AST · строки 44–49

```
45 Вызывает self.ensure_connection()
46 Записывает в function_list значение self.call(Client.FUNCNAME_LIST_FUNCTIONS)
47 Цикл — for fname in map(lambda x: x.decode('utf-8'), function_list)
48   Вызывает self._add_function(fname)
49 Вызывает logger.debug('Functions bound: {}'.format(function_list))
```

<a id="sym-2106810"></a>

## connect

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/client.py, строка 52 · function

```
connect(cls)
```

AST · строки 52–54

```
53 Операция — """ Returns an instance of the default client"""
54 Возвращает cls()
```

<a id="sym-2106811"></a>

## connected

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/client.py, строка 57 · function

```
connected(self)
```

AST · строки 57–59

```
59 Возвращает self._transport._connecting > 0 and not self._transport._closed
```

<a id="sym-2106812"></a>

## __init__

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 21 · function

```
__init__(self, config={})
```

AST · строки 21–30

```
22 Записывает в self.sensors значение {}
23 Записывает в self.actuators значение {}
24 Записывает в self.avatarClassName значение 'PlayerController'
25 Записывает в self.agentClassName значение ''
26 Записывает в self.bAutoRequestNewAvatarUponClearingPrev значение True
27 Записывает в self.bAvatarClassExact значение False
29 Если config
30   Записывает в self.__dict__ значение config
```

<a id="sym-2106813"></a>

## add_sensor

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 32 · function

```
add_sensor(self, sensor_name, sensor_params={})
```

AST · строки 32–35

```
33 Если type(sensor_params) != dict
34   Выбрасывает исключение — raise ValueError('sensor_params must be a dict')
35 Записывает в self.sensors[sensor_name] значение {'params': sensor_params}
```

<a id="sym-2106814"></a>

## add_actuator

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 37 · function

```
add_actuator(self, actuator_name, actuator_params={})
```

AST · строки 37–40

```
38 Если type(actuator_params) != dict
39   Выбрасывает исключение — raise ValueError('sensor_params must be a dict')
40 Записывает в self.actuators[actuator_name] значение {'params': actuator_params}
```

<a id="sym-2106815"></a>

## as_json

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 43 · function

```
as_json(self)
```

AST · строки 43–44

```
44 Возвращает json.dumps(self, default=lambda x: x.__dict__)
```

<a id="sym-2106816"></a>

## from_json

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 47 · function

```
from_json(self, json_string)
```

AST · строки 47–50

```
48 Если type(json_string) == bytes
49   Записывает в json_string значение json_string.decode('utf-8')
50 Возвращает AgentConfig(json.loads(json_string))
```

<a id="sym-2106817"></a>

## __init__

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 56 · function

```
__init__(self, server_address=LOCALHOST, server_port=DEFAULT_PORT, agent_config=None, reacquire=True, realtime=False, auto_connect=True, timeout=DEFAULT_TIMEOUT, ue_params=None, project_name=None, use_preconfigured_agent=False, action_duration_seconds=None)
```

AST · строки 56–91

```
61 Записывает в self._project_name значение project_name or self.__class__.PROJECT_NAME
63 Если not use_preconfigured_agent and agent_config is None
64   Записывает в agent_config значение self.__class__.default_agent_config()
66 Записывает в self.__agent_config значение agent_config
67 Записывает в self.__rpc_client значение Client(server_address, server_port, timeout)
68 Записывает в server_port значение self.__rpc_client.address.port
69 Записывает в self._debug_id значение server_port
70 Записывает в self.__server_port значение server_port
71 Записывает в self._realtime значение None
72 Записывает в self._action_duration_seconds значение action_duration_seconds
74 Записывает в self.__engine_process значение None
75 Если ue_params is not None
76   Защищённый блок — try
77     Записывает в self.__engine_process значение UERunner.run(self._project_name, ue_params, server_port)
78     Обработчик исключения — except FailedToLaunch: # failed to launch the engine
80       Вызывает self.__rpc_client.close()
81       Записывает в self.__rpc_client значение None
82       Выбрасывает исключение — raise
84 Записывает в self._frames_step значение 1
86 Записывает в self._steps_performed значение 0
87 Записывает в self.name значение 'Not connected yet'
89 Вызывает self._set_realtime(realtime)
90 Если auto_connect
91   Вызывает self.connect(reacquire)
```

<a id="sym-2106818"></a>

## connect

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 93 · function

```
connect(self, reacquire=True)
```

AST · строки 93–108

```
96 Защищённый блок — try
97   Вызывает self.__rpc_client.ensure_connection()
98   Обработчик исключения — except (ReconnectionLimitReached, ConnectionTimeoutError)
99     Если self.__engine_process and self.__engine_process.poll() is not None
100       Выбрасывает исключение — raise UnrealEngineInstanceNoLongerRunning
101     Выбрасывает исключение — raise UnableToReachRPCServer
103 Вызывает self.__rpc_client.add_functions()
104 Записывает в self.name значение self.__rpc_client.get_name().decode('utf-8')
105 Вызывает logger.info('connected to {} at port {}'.format(self.name, self.__server_port))
107 Вызывает self._setup_agents(reacquire)
108 Вызывает self._set_realtime(self._realtime)
```

<a id="sym-2106819"></a>

## is_connected

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 110 · function

```
is_connected(self)
```

AST · строки 110–111

```
111 Возвращает self.__rpc_client and self.__rpc_client.connected
```

<a id="sym-2106820"></a>

## _setup_agents

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 113 · function

```
_setup_agents(self, reacquire)
```

AST · строки 113–132

```
115 Записывает в self.__agent_id значение self.__rpc_client.get_recent_agent() if reacquire else INVALID_ID
116 Если self.__agent_id == INVALID_ID
117   Записывает в self.__agent_id значение self._new_agent(self.__agent_config)
118 Иначе, если self.__agent_config
119   Вызывает self.__rpc_client.configure_agent(self.__agent_id, self.__agent_config.as_json)
121 Записывает в self.action_space значение None
122 Записывает в self.observation_space значение None
123 Если self.__agent_id != INVALID_ID
124   Записывает в response значение self.__rpc_client.desc_action_space(self.__agent_id)
125   Записывает в action_space значение spaces.gym_space_from_mladapter(response)
126   Если action_space is not None and (type(action_space) != list or len(action_space) > 0)
127     Записывает в self.action_space значение action_space
129   Записывает в response значение self.__rpc_client.desc_observation_space(self.__agent_id)
130   Записывает в observation_space значение spaces.gym_space_from_mladapter(response)
131   Если observation_space is not None and (type(observation_space) != list or len(observation_space) > 0)
132     Записывает в self.observation_space значение observation_space
```

<a id="sym-2106821"></a>

## _new_agent

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 134 · function

```
_new_agent(self, agent_config)
```

AST · строки 134–137

```
135 Если agent_config
136   Возвращает self.__rpc_client.create_agent(agent_config.as_json)
137 Возвращает self.__rpc_client.add_agent()
```

<a id="sym-2106822"></a>

## __del__

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 139 · function

```
__del__(self)
```

AST · строки 139–140

```
140 Вызывает self.close()
```

<a id="sym-2106823"></a>

## render

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 142 · function

```
render(self)
```

AST · строки 142–144

```
144 Операция — pass
```

<a id="sym-2106824"></a>

## _set_realtime

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 146 · function

```
_set_realtime(self, realtime)
```

AST · строки 146–160

```
147 Записывает в self._realtime значение realtime
149 Если not realtime
150   Записывает в self._world_step_impl значение self._tick_world
151 Иначе, если self._action_duration_seconds != None
152   Записывает в self._world_step_impl значение self.wait_for_action_duration
153 Иначе
154   Записывает в self._world_step_impl значение lambda: None
156 Если hasattr(self.__rpc_client, 'enable_manual_world_tick')
157   Вызывает self.__rpc_client.enable_manual_world_tick(not realtime)
159 Если hasattr(self.__rpc_client, 'enable_action_duration') and self._action_duration_seconds != None
160   Вызывает self.__rpc_client.enable_action_duration(self.__agent_id, True, self._action_duration_seconds)
```

<a id="sym-2106825"></a>

## _get_observation

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 162 · function

```
_get_observation(self)
```

AST · строки 162–164

```
163 Записывает в raw_obs значение self.__rpc_client.get_observations(self.__agent_id)
164 Возвращает gym.spaces.unflatten(self.observation_space, raw_obs)
```

<a id="sym-2106826"></a>

## _tick_world

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 166 · function

```
_tick_world(self)
```

AST · строки 166–167

```
167 Вызывает self.__rpc_client.request_world_tick(self._frames_step, True)
```

<a id="sym-2106827"></a>

## wait_for_action_duration

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 169 · function

```
wait_for_action_duration(self)
```

AST · строки 169–170

```
170 Вызывает self.__rpc_client.wait_for_action_duration(self.__agent_id)
```

<a id="sym-2106828"></a>

## reset

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 172 · function

```
reset(self, wait_action=None, skip_time=1)
```

AST · строки 172–184

```
173 Если not self.is_connected()
174   Выбрасывает исключение — raise NotConnected
175 Вызывает logger.debug('{}: reset'.format(self._debug_id))
176 Вызывает self.__rpc_client.reset()
178 Цикл с условием — while not self.__rpc_client.is_ready()
179   Если self.action_space is not None
180     Вызывает self.__rpc_client.act(self.__agent_id, self.wrap_action( self.action_space.sample() if wait_action is None else wait_action))
182   Вызывает self.skip(skip_time)
183 Записывает в self._steps_performed значение 0
184 Возвращает self._get_observation()
```

<a id="sym-2106829"></a>

## close

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 186 · function

```
close(self, shutdown=True)
```

AST · строки 186–206

```
187 Операция — """ Disconnects this environment from the simulation.
    Args:
        shutdown (bool): if True will shut down the simulation as well.
    """
191 Вызывает logger.debug('{}: close(shutdown={})'.format(self._debug_id, shutdown))
192 Если self.is_connected()
193   Защищённый блок — try
194     Вызывает logger.info('Closing connection on port {}'.format(self.__server_port))
195     Если not self._realtime
197       Вызывает self.__rpc_client.enable_manual_world_tick(False)
198     Вызывает self.__rpc_client.close()
199     Обработчик исключения — except msgpackrpc.error.TimeoutError
200       Вызывает logger.debug( "msgpackrpc.error.TimeoutError occurred. Ignoring due to the environment being closed anyway.")
202 Записывает в self.__rpc_client значение None
204 Если shutdown
205   Вызывает UERunner.stop(self.__engine_process)
206   Записывает в self.__engine_process значение None
```

<a id="sym-2106830"></a>

## _agent_id

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 209 · function

```
_agent_id(self)
```

AST · строки 209–210

```
210 Возвращает self.__agent_id
```

<a id="sym-2106831"></a>

## conn

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 213 · function

```
conn(self)
```

AST · строки 213–214

```
214 Возвращает self.__rpc_client
```

<a id="sym-2106832"></a>

## game_over

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 217 · function

```
game_over(self)
```

AST · строки 217–218

```
218 Возвращает self.is_finished()
```

<a id="sym-2106833"></a>

## is_finished

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 220 · function

```
is_finished(self)
```

AST · строки 220–221

```
221 Возвращает self.__rpc_client.is_finished(self.__agent_id)
```

<a id="sym-2106834"></a>

## skip

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 223 · function

```
skip(self, interval)
```

AST · строки 223–229

```
224 Если self._realtime
225   Вызывает time.sleep(interval)
226 Иначе
228   Вызывает self.__rpc_client.request_world_tick(int(interval), True)
229   Обновляет self._steps_performed операцией += с interval
```

<a id="sym-2106835"></a>

## wrap_action

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 231 · function

```
wrap_action(self, action)
```

AST · строки 231–232

```
232 Возвращает list(map(float, gym.spaces.flatten(self.action_space, action)))
```

<a id="sym-2106836"></a>

## get_reward

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 234 · function

```
get_reward(self)
```

AST · строки 234–235

```
235 Возвращает self.__rpc_client.get_reward(self.__agent_id)
```

<a id="sym-2106837"></a>

## step

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 237 · function

```
step(self, action=None)
```

AST · строки 237–250

```
238 Операция — """
    :param action: action that will be passed over to the RPC server. If action is None then 'act' won't get called
    """
241 Если self.action_space is not None and action is not None
242   Операция — assert self.action_space.contains(action)
243   Записывает в action значение self.wrap_action(action)
244   Вызывает self.__rpc_client.act(self.__agent_id, action)
246 Обновляет self._steps_performed операцией += с 1
247 Вызывает self._world_step_impl()
248 Записывает в observation значение self._get_observation()
249 Записывает в reward значение self.get_reward()
250 Возвращает observation, reward, self.game_over, {}
```

<a id="sym-2106838"></a>

## default_agent_config

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 253 · function

```
default_agent_config()
```

AST · строки 253–257

```
254 Операция — """
    Override this static function to supply your environment-specific agent config
    """
257 Возвращает None
```

<a id="sym-2106839"></a>

## __init__

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 266 · function

```
__init__(self, agent_count=1, agent_configs=[None], **kwargs)
```

AST · строки 266–278

```
268 Операция — assert agent_configs is None or type(agent_configs) == list, 'agent_configs needs to be a list'
270 Записывает в self.__agent_configs значение agent_configs if (agent_configs is not None and len(agent_configs) != 0) \ else [kwargs['agent_config'] for _ in range(agent_count)]
273 Вызывает super(UnrealEnvMultiAgent, self).__init__(**kwargs)
275 Если type(agent_configs) is not list
276   Записывает в agent_configs значение [agent_configs]
277 Иначе, если len(agent_configs) == 0
278   Записывает в agent_configs значение [None]
```

<a id="sym-2106840"></a>

## reset

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 280 · function

```
reset(self, wait_action=None, skip_time=1)
```

AST · строки 280–295

```
281 Вызывает logger.debug('{}: reset'.format(self._debug_id))
282 Вызывает self.conn.reset()
284 Записывает в obs_n значение []
285 Цикл — for agent_id in self.__agent_ids: # wait until game says it's not over
287   Цикл с условием — while not self.conn.is_ready()
288     Если self.action_space is not None
289       Вызывает self.conn.act(agent_id, self.wrap_action(self.action_space.sample() if wait_action is None else wait_action))
291     Вызывает self.skip(skip_time)
292 Вызывает obs_n.append(self._get_observation(agent_id))
295 Возвращает obs_n[0] if len(self.__agent_ids) == 1 else obs_n
```

<a id="sym-2106841"></a>

## step

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 298 · function

```
step(self, actions=None)
```

AST · строки 298–309

```
299 Операция — """
    :param action: action that will be passed over to the RPC server. Note that the value of None is valid only
        if self.action_space is empty (the receiving agent doesn't have any actuators)
        Note2: len(actions) needs to be equal len(self.__agent_ids)
    """
304 Если actions is not None
305   Вызывает self.conn.batch_act(self.__agent_ids, actions)
306 Вызывает self._world_step_impl()
307 Записывает в last_observation значение self.get_observation()
308 Записывает в reward значение self.get_reward()
309 Возвращает last_observation, reward, self.game_over, {}
```

<a id="sym-2106842"></a>

## get_reward

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 312 · function

```
get_reward(self)
```

AST · строки 312–313

```
313 Возвращает self.conn.batch_get_reward(self.__agent_ids)
```

<a id="sym-2106843"></a>

## get_observation

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 316 · function

```
get_observation(self)
```

AST · строки 316–318

```
317 Записывает в raw_obs значение self.conn.batch_get_observations(self.__agent_ids)
318 Возвращает [gym.spaces.unflatten(self.observation_space, ob) for ob in raw_obs]
```

<a id="sym-2106844"></a>

## get_reward

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 321 · function

```
get_reward(self)
```

AST · строки 321–322

```
322 Возвращает self.conn.batch_get_rewards(self.__agent_ids)
```

<a id="sym-2106845"></a>

## is_finished

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 325 · function

```
is_finished(self)
```

AST · строки 325–327

```
326 Операция — """ returns a list of 'is finished' values for all agents"""
327 Возвращает self.conn.batch_is_finished(self.__agent_ids)
```

<a id="sym-2106846"></a>

## _setup_agents

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 330 · function

```
_setup_agents(self, reacquire)
```

AST · строки 330–363

```
331 Записывает в self.__agent_ids значение []
332 Если reacquire
334   Записывает в current_agent_ids значение self.conn.get_all_agent_ids()
335   Цикл — for agent_id, agent_config in zip(current_agent_ids, self.__agent_configs)
336     Операция — assert agent_id != INVALID_ID
337     Вызывает self.conn.configure_agent(agent_id, agent_config.as_json)
338     Вызывает self.__agent_ids.append(agent_id)
341 Записывает в reacquired_count значение len(self.__agent_ids)
342 Цикл — for i in range(reacquired_count, len(self.__agent_configs))
343   Вызывает self.__agent_ids.append(self._new_agent(self.__agent_configs[i]))
346 Если self.action_space is None
347   Цикл — for agent_id in self.__agent_ids
348     Записывает в response значение self.conn.desc_action_space(agent_id)
349     Записывает в action_space значение spaces.gym_space_from_mladapter(response)
350     Если action_space is not None
352       Записывает в self.action_space значение action_space
353       Выходит из ближайшего цикла или switch — break
356 Если self.observation_space is None
357   Цикл — for agent_id in self.__agent_ids
358     Записывает в response значение self.conn.desc_observation_space(agent_id)
359     Записывает в observation_space значение spaces.gym_space_from_mladapter(response)
360     Если observation_space is not None
362       Записывает в self.observation_space значение observation_space
363       Выходит из ближайшего цикла или switch — break
```

<a id="sym-2106847"></a>

## _agent_id

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/core.py, строка 365 · function

```
_agent_id(self)
```

AST · строки 365–367

```
366 Операция — assert False, 'using agent_id is meaningless in UnrealEnvMultiAgent'
367 Возвращает INVALID_ID
```

<a id="sym-2106848"></a>

## __init__

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/envs/action_rpg.py, строка 11 · function

```
__init__(self, ue_params=None, **kwargs)
```

AST · строки 11–25

```
12 Записывает в self.health_sensor_index значение None
13 Записывает в self._last_obs значение None
15 Если ue_params is not None
16   Вызывает ue_params.set_default_map_name('ActionRPG_P')
18 Вызывает super().__init__(ue_params=ue_params, **kwargs)
20 Записывает в response значение self.conn.desc_observation_space(self._agent_id)
21 Если type(response) == str or type(response) == bytes
22   Записывает в response значение dict_from_json(response)
24 Записывает в observations_desc значение dict_from_json(response)
25 Записывает в self.health_sensor_index значение list(observations_desc.keys()).index('Attribute')
```

<a id="sym-2106849"></a>

## _get_observation

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/envs/action_rpg.py, строка 27 · function

```
_get_observation(self)
```

AST · строки 27–29

```
28 Записывает в self._last_obs значение super()._get_observation()
29 Возвращает self._last_obs
```

<a id="sym-2106850"></a>

## reset

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/envs/action_rpg.py, строка 31 · function

```
reset(self, wait_action=None, skip_time=1)
```

AST · строки 31–35

```
33 Вызывает self.skip(5)
34 Записывает в ret значение super().reset(wait_action, skip_time)
35 Возвращает ret
```

<a id="sym-2106851"></a>

## get_reward

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/envs/action_rpg.py, строка 37 · function

```
get_reward(self)
```

AST · строки 37–38

```
38 Возвращает self._steps_performed
```

<a id="sym-2106852"></a>

## default_agent_config

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/envs/action_rpg.py, строка 41 · function

```
default_agent_config()
```

AST · строки 41–48

```
42 Записывает в agent_config значение AgentConfig()
43 Вызывает agent_config.add_sensor('AIPerception', {'mode': 'rotator', 'count': 3, 'sort': 'distance', 'peripheral_angle': 180})
45 Вызывает agent_config.add_sensor('Attribute', {'attributes': 'health, mana'})
46 Вызывает agent_config.add_actuator('InputKey', {'ignore_keys': 'esc, backspace', 'ignore_actions': 'pause, inventory'})
47 Записывает в agent_config.avatarClassName значение 'bp_playercharacter_c'
48 Возвращает agent_config
```

<a id="sym-2106853"></a>

## __init__

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/envs/platformer.py, строка 16 · function

```
__init__(self, ue_params=None, **kwargs)
```

AST · строки 16–41

```
18 Если ue_params is not None
19   Вызывает ue_params.set_default_map_name('Platformer_StreetSection')
21 Если 'timeout' not in kwargs
22   Записывает в kwargs['timeout'] значение 120
23 Вызывает super(PlatformerGame, self).__init__(ue_params=ue_params, **kwargs)
26 Записывает в self.obs_low значение np.array([-1.5250578e+04, 2.6320000e+03, -1.2890797e+02, -2.0756834e+01, -5.6499330e-04, -2.6066665e+03], self.observation_space.dtype)
28 Записывает в shape значение self.obs_low.shape
29 Записывает в self.observation_space.low значение np.zeros(shape)
31 Записывает в self.obs_high значение np.array([4.6085508e+04, 2.6369165e+03, 3.1607444e+03, 1.5097178e+03, 1.7980594e-04, 2.1533333e+03], self.observation_space.dtype)
33 Записывает в self.observation_space.high значение np.ones(shape)
36 Обновляет self.action_space.n операцией -= с 1
38 Записывает в self.obs_span значение self.obs_high - self.obs_low
39 Записывает в self._prev_projected_finish значение 0
41 Записывает в self._last_observations значение []
```

<a id="sym-2106854"></a>

## wrap_action

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/envs/platformer.py, строка 43 · function

```
wrap_action(self, action)
```

AST · строки 43–48

```
44 Операция — """
    got to add a '0' at the end to account for all the actions the server is expecting
    (we did remove 1 element in the constructor)
    """
48 Возвращает super().wrap_action(action) + [0.0]
```

<a id="sym-2106855"></a>

## _get_observation

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/envs/platformer.py, строка 50 · function

```
_get_observation(self)
```

AST · строки 50–56

```
53 Записывает в obs значение super()._get_observation()
54 Записывает в obs значение (obs - self.obs_low) / self.obs_span
55 Записывает в self._last_observations значение obs
56 Возвращает obs
```

<a id="sym-2106856"></a>

## reset

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/envs/platformer.py, строка 58 · function

```
reset(self, wait_action=None)
```

AST · строки 58–71

```
59 Цикл с условием — while not self.conn.is_ready()
60   Вызывает self.conn.act(self._agent_id, self.wrap_action(self.action_space.sample() if wait_action is None else wait_action))
62   Вызывает self.skip(1)
64 Вызывает self.conn.reset()
66 Цикл с условием — while not self.conn.is_ready()
67   Вызывает self.conn.act(self._agent_id, self.wrap_action(self.action_space.sample() if wait_action is None else wait_action))
69   Вызывает self.skip(1)
71 Возвращает self._get_observation()
```

<a id="sym-2106857"></a>

## get_reward

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/envs/platformer.py, строка 73 · function

```
get_reward(self)
```

AST · строки 73–89

```
74 Операция — """
    Raw 'get_reward' call to PlatformerGame retrieves current run time. The function is transforming the reward
    to be related to the projected finish time with current progress on the track
    """
78 Записывает в threshold значение 0.001
79 Записывает в pct_traveled значение max(min(self._last_observations[0], 1.0), 0.0)
80 Записывает в current_time значение super().get_reward()
81 Записывает в projected_finish значение current_time / max(threshold, pct_traveled)
83 Если pct_traveled < threshold
84   Записывает в reward значение 0
85 Иначе
86   Записывает в reward значение min((-(projected_finish - self._prev_projected_finish)), 1)
88 Записывает в self._prev_projected_finish значение projected_finish
89 Возвращает reward
```

<a id="sym-2106858"></a>

## default_agent_config

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/envs/platformer.py, строка 92 · function

```
default_agent_config()
```

AST · строки 92–96

```
93 Записывает в agent_config значение AgentConfig()
94 Вызывает agent_config.add_actuator('InputKey')
95 Вызывает agent_config.add_sensor('Movement', {'location': 'absolute'})
96 Возвращает agent_config
```

<a id="sym-2106859"></a>

## debug

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/logger.py, строка 14 · function

```
debug(msg, *args)
```

AST · строки 14–15

```
15 Вызывает logger.debug('unreal.mladapter: ' + msg, *args)
```

<a id="sym-2106860"></a>

## info

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/logger.py, строка 17 · function

```
info(msg, *args)
```

AST · строки 17–18

```
18 Вызывает logger.info('unreal.mladapter: ' + msg, *args)
```

<a id="sym-2106861"></a>

## warn

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/logger.py, строка 20 · function

```
warn(msg, *args)
```

AST · строки 20–21

```
21 Вызывает logger.warn('unreal.mladapter: ' + msg, *args)
```

<a id="sym-2106862"></a>

## error

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/logger.py, строка 23 · function

```
error(msg, *args)
```

AST · строки 23–24

```
24 Вызывает logger.error('unreal.mladapter: ' + msg, *args)
```

<a id="sym-2106863"></a>

## get_level

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/logger.py, строка 26 · function

```
get_level()
```

AST · строки 26–27

```
27 Возвращает logger.MIN_LEVEL
```

<a id="sym-2106864"></a>

## set_debug

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 21 · function

```
set_debug(debug, config='')
```

AST · строки 21–28

```
22 Операция — global EXEC_NAME
23 Операция — global __DEBUG
24 Записывает в __DEBUG значение debug
25 Если __DEBUG
26   Записывает в EXEC_NAME значение f'UnrealEditor-Win64-Debug{config}.exe'
27 Иначе
28   Записывает в EXEC_NAME значение 'UnrealEditor.exe'
```

<a id="sym-2106865"></a>

## is_debug

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 34 · function

```
is_debug()
```

AST · строки 34–36

```
35 Операция — global __DEBUG
36 Возвращает __DEBUG
```

<a id="sym-2106866"></a>

## set_executable

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 39 · function

```
set_executable(exec_name)
```

AST · строки 39–41

```
40 Операция — global _EXECUTABLE_OVERRIDE
41 Записывает в _EXECUTABLE_OVERRIDE значение exec_name
```

<a id="sym-2106867"></a>

## _get_exec_path

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 44 · function

```
_get_exec_path()
```

AST · строки 44–52

```
45 Записывает в binaries_path значение '.'
46 Если UEDEVBINKEY not in os.environ
47   Если _EXECUTABLE_OVERRIDE is None
48     Вызывает logger.warn("'{}' environment variable couldn't be found, falling back to current directory as binaries \
directory. Set '{}' environment variable or use '--exec' command line parameter".format(UEDEVBINKEY, UEDEVBINKEY))
50 Иначе
51   Записывает в binaries_path значение os.environ[UEDEVBINKEY]
52 Возвращает os.path.join(binaries_path, EXEC_NAME) if _EXECUTABLE_OVERRIDE is None else _EXECUTABLE_OVERRIDE
```

<a id="sym-2106868"></a>

## __init__

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 61 · function

```
__init__(self, map_name='', rendering=True, sound=True, single_thread=False, fixed_time_step=False, custom='')
```

AST · строки 61–69

```
62 Записывает в self.__options значение [UEParams.WINDOW, UEParams.GAME, UEParams.UNATTENDED]
63 Записывает в self.__params значение {'resx': 320, 'resy': 240, 'fps': DEFAULT_FPS}
64 Записывает в self.map_name значение map_name
65 Записывает в self.custom значение custom
66 Вызывает self.fixed_time_step(fixed_time_step)
67 Вызывает self.rendering(rendering)
68 Вызывает self.sound(sound)
69 Вызывает self.single_thread(single_thread)
```

<a id="sym-2106869"></a>

## from_args

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 72 · function

```
from_args(cls, args)
```

AST · строки 72–80

```
73 Записывает в params значение cls()
74 Если args is not None
75   Вызывает params.rendering(not hasattr(args, 'norendering') or args.norendering == 0)
76   Вызывает params.single_thread(hasattr(args, 'nothreads') and args.nothreads == 1)
77   Вызывает params.sound(not hasattr(args, 'nosound') or args.nosound == 0)
78   Если hasattr(args, 'resx') and hasattr(args, 'resy')
79     Вызывает params.resolution(args.resx, args.resy)
80 Возвращает params
```

<a id="sym-2106870"></a>

## set_default_map_name

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 82 · function

```
set_default_map_name(self, name)
```

AST · строки 82–83

```
83 Записывает в self.map_name значение name
```

<a id="sym-2106871"></a>

## resolution

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 85 · function

```
resolution(self, x, y)
```

AST · строки 85–87

```
86 Записывает в self.__params['resx'] значение x
87 Записывает в self.__params['resy'] значение y
```

<a id="sym-2106872"></a>

## rendering

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 89 · function

```
rendering(self, enabled)
```

AST · строки 89–90

```
90 Вызывает self.set_enable_option('nullrhi', not enabled)
```

<a id="sym-2106873"></a>

## single_thread

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 92 · function

```
single_thread(self, enabled)
```

AST · строки 92–94

```
93 Вызывает self.set_enable_option('onethread', enabled)
94 Вызывает self.set_enable_option('ReduceThreadUsage', enabled)
```

<a id="sym-2106874"></a>

## fixed_time_step

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 96 · function

```
fixed_time_step(self, enabled)
```

AST · строки 96–97

```
97 Вызывает self.set_enable_option(UEParams.FIXED_TIME_STEP, enabled)
```

<a id="sym-2106875"></a>

## sound

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 99 · function

```
sound(self, enabled)
```

AST · строки 99–100

```
100 Вызывает self.set_enable_option('nosound', not enabled)
```

<a id="sym-2106876"></a>

## deterministic

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 102 · function

```
deterministic(self, enabled)
```

AST · строки 102–103

```
103 Вызывает self.set_enable_option('deterministic', enabled)
```

<a id="sym-2106877"></a>

## as_command_line

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 105 · function

```
as_command_line(self)
```

AST · строки 105–111

```
106 Записывает в cmdline значение self.map_name
107 Цикл — for o in self.__options
108   Обновляет cmdline операцией += с ' -{}'.format(o)
109 Цикл — for k, v in self.__params.items()
110   Обновляет cmdline операцией += с ' -{}={}'.format(k, v)
111 Возвращает cmdline + ' ' + self.custom
```

<a id="sym-2106878"></a>

## set_enable_option

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 113 · function

```
set_enable_option(self, option, enabled)
```

AST · строки 113–118

```
114 Если enabled
115   Если option not in self.__options
116     Вызывает self.__options.append(option)
117 Иначе, если option in self.__options
118   Вызывает self.__options.remove(option)
```

<a id="sym-2106879"></a>

## add_option

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 120 · function

```
add_option(self, options)
```

AST · строки 120–124

```
121 Если type(options) is not list
122   Записывает в options значение [options]
123 Цикл — for o in options
124   Вызывает self.set_enable_option(o, True)
```

<a id="sym-2106880"></a>

## add_param

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 126 · function

```
add_param(self, param, value)
```

AST · строки 126–127

```
127 Записывает в self.__params[param] значение value
```

<a id="sym-2106881"></a>

## remove_param

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 129 · function

```
remove_param(self, param)
```

AST · строки 129–131

```
130 Если param in self.__params
131   Операция — del self.__params[param]
```

<a id="sym-2106882"></a>

## copy

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 133 · function

```
copy(self)
```

AST · строки 133–134

```
134 Возвращает copy.deepcopy(self)
```

<a id="sym-2106883"></a>

## run

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 139 · function

```
run(project_name, ue_params, server_port)
```

AST · строки 139–149

```
140 Вызывает ue_params.add_param('MLAdapterPort', '{}'.format(server_port))
141 Если is_debug()
142   Вызывает ue_params.add_option('debug')
143 Записывает в commandline значение '{} {} {}'.format(_get_exec_path(), project_name, ue_params.as_command_line())
144 Вызывает logger.info('Launching UnrealEngine instance with commandline:\n\t {}'.format(commandline))
145 Защищённый блок — try
146   Возвращает Popen(commandline)
147   Обработчик исключения — except (FileNotFoundError, OSError)
148     Вызывает logger.error('Failed to launch the executable. Please verify the executable\'s path')
149     Выбрасывает исключение — raise FailedToLaunch
```

<a id="sym-2106884"></a>

## stop

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/runner.py, строка 152 · function

```
stop(engine_subprocess: Popen)
```

AST · строки 152–154

```
153 Если engine_subprocess is not None
154   Вызывает engine_subprocess.terminate()
```

<a id="sym-2106885"></a>

## create_space

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/spaces.py, строка 8 · function

```
create_space(type_name, params)
```

AST · строки 8–23

```
9 Операция — assert type(type_name) == str
10 Если type_name == 'Discrete'
11   Возвращает gym.spaces.Discrete(params)
12 Иначе, если type_name == 'MultiDiscrete'
13   Возвращает gym.spaces.MultiDiscrete(params)
14 Иначе, если type_name == 'Box'
15   Операция — assert len(params) >= 3
16   Записывает в low значение params[0]
17   Записывает в high значение params[1]
18   Записывает в shape значение params[2:]
19   Возвращает gym.spaces.Box(low, high, shape=shape)
20 Иначе, если type_name == 'Tuple'
21   Возвращает gym_space_from_mladapter(params)
22 Иначе
23   Возвращает gym.spaces.Dict({type_name: gym_space_from_mladapter(params)})
```

<a id="sym-2106886"></a>

## gym_space_from_mladapter

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/spaces.py, строка 26 · function

```
gym_space_from_mladapter(data)
```

AST · строки 26–29

```
27 Если type(data) == str or type(data) == bytes
28   Записывает в data значение dict_from_json(data)
29 Возвращает gym_space_from_list(data) if data is not None else None
```

<a id="sym-2106887"></a>

## gym_space_from_list

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/spaces.py, строка 32 · function

```
gym_space_from_list(data)
```

AST · строки 32–56

```
35 Если type(data) == OrderedDict
36   Записывает в data значение list(data.values())
38 Если type(data) != list
39   Выбрасывает исключение — raise TypeError('Only OrderedDict and list are supported while data is of type {}'.format(type(data)))
40   Возвращает None
42 Если len(data) == 0
43   Возвращает None
45 Записывает в spaces значение []
46 Цикл — for d in data
47   Если type(d) == OrderedDict
48     Цикл — for k, v in d.items()
49       Вызывает spaces.append(create_space(k, v))
50   Иначе
51     Вызывает spaces.append(gym_space_from_mladapter(d))
53 Если len(spaces) == 1
54   Возвращает spaces[0]
55 Иначе
56   Возвращает gym.spaces.Tuple(tuple(spaces))
```

<a id="sym-2106888"></a>

## dict_from_json

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/utils.py, строка 13 · function

```
dict_from_json(data)
```

AST · строки 13–26

```
14 Если type(data) == bytes
15   Записывает в data значение data.decode('utf8')
16 Если type(data) == str
17   Если not data
18     Записывает в data значение None
19   Иначе
21     Записывает в data значение json.loads(data, object_pairs_hook=OrderedDict)
22     Если type(data) == OrderedDict
23       Цикл — for key in data: # at this point data[key] is a string and we need the structure represented by it
25         Записывает в data[key] значение dict_from_json(data[key])
26 Возвращает data
```

<a id="sym-2106889"></a>

## is_port_available

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/utils.py, строка 29 · function

```
is_port_available(port, host=LOCALHOST)
```

AST · строки 29–32

```
30 Операция — import socket
31 В контексте — with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s
32   Возвращает s.connect_ex((host, port)) != 0
```

<a id="sym-2106890"></a>

## find_available_port

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/utils.py, строка 35 · function

```
find_available_port(host=LOCALHOST)
```

AST · строки 35–40

```
36 Операция — import socket
37 В контексте — with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s
38   Вызывает s.bind((host, 0))
39   Вызывает s.listen(1)
40   Возвращает s.getsockname()[1]
```

<a id="sym-2106891"></a>

## random_action

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/utils.py, строка 43 · function

```
random_action(env)
```

AST · строки 43–44

```
44 Возвращает env.action_space.sample() if env.action_space else None
```

<a id="sym-2106892"></a>

## __init__

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/utils.py, строка 48 · function

```
__init__(self, **kwargs)
```

AST · строки 48–57

```
49 Вызывает super().__init__(kwargs)
50 Вызывает self.add_argument('--env', type=str, default='UnrealEngine-ActionRPG-v0', help='environment ID')
51 Вызывает self.add_argument('--nothreads', type=int, default=0)
52 Вызывает self.add_argument('--norendering', type=int, default=0)
53 Вызывает self.add_argument('--nosound', type=int, default=0)
54 Вызывает self.add_argument('--resx', type=int, default=800)
55 Вызывает self.add_argument('--resy', type=int, default=600)
56 Вызывает self.add_argument('--exec', type=str, default=None)
57 Вызывает self.add_argument('--port', type=int, default=DEFAULT_PORT)
```

<a id="sym-2106893"></a>

## parse_args

Plugins/AI/MLAdapter/Source/python/unreal/mladapter/utils.py, строка 59 · function

```
parse_args(self, **kwargs)
```

AST · строки 59–66

```
60 Записывает в args значение super().parse_args(**kwargs)
62 Если args.exec is not None
63   Операция — from unreal.mladapter.runner import set_executable
64   Вызывает set_executable(args.exec)
66 Возвращает args
```

<a id="sym-2106894"></a>

## __call__

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_add_items_to_array.py, строка 12 · function

```
__call__(self, in_node)
```

AST · строки 12–25

```
14 Записывает в workflow значение unreal.RigVMUserWorkflow()
15 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.NODE_CONTEXT
16 Записывает в workflow.title значение 'Add Selected Items to Array'
17 Записывает в workflow.tooltip значение 'Select bones, controls or nulls and then right click add'
18 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow)
22 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
25 Возвращает [workflow]
```

<a id="sym-2106895"></a>

## perform_user_workflow

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_add_items_to_array.py, строка 27 · function

```
perform_user_workflow(self, in_options, in_controller)
```

AST · строки 27–60

```
30 Если len(in_options.selection) < 1
31   Вызывает in_options.report_error('No selected items. Please select any items in the hirearchy')
32   Возвращает False
34 Записывает в node значение in_options.subject
37 Записывает в items_pin значение node.find_pin("Value").get_pin_path()
38 Записывает в array_size значение (node.find_pin("Value").get_array_size() - 1)
40 Цикл — for selected_item in in_options.selection
42   Цикл — for i in range(array_size, -1, -1)
43     Записывает в x значение i
46     Если selected_item.name == node.find_pin('Value.' + str(x) + '.Name').get_default_value()
47       Выходит из ближайшего цикла или switch — break
48   Если selected_item.name == node.find_pin('Value.' + str(x) + '.Name').get_default_value()
49     Операция — pass
50   Иначе
52     Записывает в new_pin значение in_controller.add_array_pin(items_pin, '', True, True)
54     Вызывает in_controller.set_pin_default_value(new_pin + '.Name', selected_item.name, True)
56     Вызывает in_controller.set_pin_default_value(new_pin + '.Type', selected_item.type.name, True)
58     Вызывает in_controller.set_pin_expansion(new_pin, True)
60 Возвращает True
```

<a id="sym-2106896"></a>

## register

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_add_items_to_array.py, строка 63 · function

```
register(cls)
```

AST · строки 63–76

```
65 Записывает в function_name значение 'DISPATCH_RigVMDispatch_Constant::Value:TArray<FRigElementKey>'
68 Записывает в provider_callback значение unreal.RigVMUserWorkflowProvider()
69 Вызывает provider_callback.bind_callable(cls())
72 Записывает в handle значение unreal.RigVMUserWorkflowRegistry.get().register_provider_for_function(function_name, provider_callback)
76 Записывает в cls._provider_handles[handle] значение provider_callback
```

<a id="sym-2106897"></a>

## unregister

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_add_items_to_array.py, строка 79 · function

```
unregister(cls)
```

AST файла · строки 79–82

```
80 Цикл — for (handle, provider) in cls._provider_handles
81   Вызывает unreal.RigVMUserWorkflowRegistry.get().unregister_provider(handle)
82 Записывает в cls._provider_handles значение {}
```

<a id="sym-2106898"></a>

## __call__

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_aim_bone.py, строка 13 · function

```
__call__(self, in_node)
```

AST · строки 13–26

```
15 Записывает в workflow значение unreal.RigVMUserWorkflow()
16 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.NODE_CONTEXT
17 Записывает в workflow.title значение 'Configure from Selection'
18 Записывает в workflow.tooltip значение 'Configure the primary and secondary targets based on the selected elements'
19 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow)
23 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
26 Возвращает [workflow]
```

<a id="sym-2106899"></a>

## perform_user_workflow

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_aim_bone.py, строка 28 · function

```
perform_user_workflow(self, in_options, in_controller)
```

AST · строки 28–76

```
30 Если not len(in_options.selection) in range(2, 4)
31   Вызывает in_options.report_error('Please select aiming element, primary target (and optionally secondary target)!')
32   Возвращает False
34 Записывает в node значение in_options.subject
37 Записывает в a значение in_options.hierarchy.get_global_transform(in_options.selection[0])
38 Записывает в b значение in_options.hierarchy.get_global_transform(in_options.selection[1])
39 Записывает в primary_local значение b.make_relative(a)
40 Записывает в primary_axis значение primary_local.translation.normal()
43 Записывает в new_defaults значение unreal.RigUnit_AimItem()
47 Вызывает new_defaults.import_text(node.get_struct_default_value())
51 Записывает в new_defaults.item значение in_options.selection[0]
52 Записывает в new_defaults.primary значение unreal.RigUnit_AimItem_Target()
53 Записывает в new_defaults.secondary значение unreal.RigUnit_AimItem_Target()
56 Записывает в new_defaults.primary.weight значение 1
57 Записывает в new_defaults.primary.axis значение primary_axis
58 Записывает в new_defaults.primary.target значение unreal.Vector(0)
59 Записывает в new_defaults.primary.space значение in_options.selection[1]
60 Записывает в new_defaults.primary.kind значение unreal.ControlRigVectorKind.LOCATION
63 Если len(in_options.selection) == 2
64   Записывает в new_defaults.secondary.weight значение 0
65 Иначе
66   Записывает в c значение in_options.hierarchy.get_global_transform(in_options.selection[2])
67   Записывает в secondary_axis значение c.make_relative(a).translation.normal()
68   Записывает в secondary_axis значение -secondary_axis.cross(primary_axis).cross(primary_axis).normal()
70   Записывает в new_defaults.secondary.weight значение 1
71   Записывает в new_defaults.secondary.axis значение secondary_axis
72   Записывает в new_defaults.secondary.target значение unreal.Vector(0)
73   Записывает в new_defaults.secondary.space значение in_options.selection[2]
74   Записывает в new_defaults.secondary.kind значение unreal.ControlRigVectorKind.LOCATION
76 Возвращает in_controller.set_unit_node_defaults(node, new_defaults.export_text())
```

<a id="sym-2106900"></a>

## register

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_aim_bone.py, строка 79 · function

```
register(cls)
```

AST · строки 79–92

```
81 Записывает в unit_struct значение unreal.RigUnit_AimItem.static_struct()
84 Записывает в provider_callback значение unreal.RigVMUserWorkflowProvider()
85 Вызывает provider_callback.bind_callable(cls())
88 Записывает в handle значение unreal.RigVMUserWorkflowRegistry.get().register_provider(unit_struct, provider_callback)
92 Записывает в cls.provider_handles[handle] значение provider_callback
```

<a id="sym-2106901"></a>

## unregister

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_aim_bone.py, строка 95 · function

```
unregister(cls)
```

AST · строки 95–98

```
96 Цикл — for (handle, provider) in cls.provider_handles
97   Вызывает unreal.RigVMUserWorkflowRegistry.get().unregister_provider(handle)
98 Записывает в cls.provider_handles значение {}
```

<a id="sym-2106902"></a>

## __call__

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_create_shortcuts.py, строка 14 · function

```
__call__(self, in_node)
```

AST · строки 14–27

```
16 Записывает в workflow значение unreal.RigVMUserWorkflow()
17 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.NODE_CONTEXT
18 Записывает в workflow.title значение 'Create Shortcuts for Inputs'
19 Записывает в workflow.tooltip значение 'Create Shortcuts for Inputs'
20 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow)
24 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
27 Возвращает [workflow]
```

<a id="sym-2106903"></a>

## perform_user_workflow

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_create_shortcuts.py, строка 29 · function

```
perform_user_workflow(self, in_options, in_controller)
```

AST · строки 29–73

```
31 Записывает в node значение in_options.subject
32 Записывает в hierarchy значение in_options.hierarchy
34 Цикл — for link in node.get_links(): # We only consider pins linked to the Entry node of the function
36   Если link.get_source_node().__class__ != unreal.RigVMFunctionEntryNode
37     Переходит к следующей итерации — continue
39   Если link.get_target_pin().get_pin_path().endswith(".ExecutePin")
40     Переходит к следующей итерации — continue
43   Записывает в source_pin значение link.get_source_pin()
44   Записывает в target_pin значение link.get_target_pin()
47   Записывает в sub_pin_name значение None
48   Если source_pin.get_parent_pin()
49     Записывает в sub_pin_name значение source_pin.get_display_name()
50     Записывает в source_pin значение source_pin.get_parent_pin()
53   Записывает в variable_name значение source_pin.get_display_name()
54   Записывает в cpp_type значение source_pin.get_cpp_type()
55   Записывает в cpp_type_object значение source_pin.get_cpp_type_object()
56   Записывает в is_getter значение True
57   Записывает в default_value значение source_pin.get_default_value()
58   Записывает в position значение node.get_position() + unreal.Vector2D(-200, target_pin.get_pin_index()*20)
59   Записывает в variable_node значение in_controller.add_variable_node(variable_name, cpp_type, cpp_type_object, is_getter, default_value, position)
62   Если sub_pin_name
63     Цикл — for sub_pin in variable_node.find_pin("Value").get_sub_pins()
64       Если sub_pin.get_display_name() == sub_pin_name
65         Записывает в variable_pin значение sub_pin
66         Выходит из ближайшего цикла или switch — break
67   Иначе
68     Записывает в variable_pin значение variable_node.find_pin("Value")
71   Вызывает in_controller.add_link(variable_pin.get_pin_path(), target_pin.get_pin_path())
73 Возвращает True
```

<a id="sym-2106904"></a>

## register

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_create_shortcuts.py, строка 76 · function

```
register(cls)
```

AST · строки 76–90

```
79 Записывает в unit_struct значение None
82 Записывает в provider_callback значение unreal.RigVMUserWorkflowProvider()
83 Вызывает provider_callback.bind_callable(cls())
86 Записывает в handle значение unreal.RigVMUserWorkflowRegistry.get().register_provider(unit_struct, provider_callback)
90 Записывает в cls.provider_handles[handle] значение provider_callback
```

<a id="sym-2106905"></a>

## unregister

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_create_shortcuts.py, строка 93 · function

```
unregister(cls)
```

AST · строки 93–96

```
94 Цикл — for (handle, provider) in cls.provider_handles
95   Вызывает unreal.RigVMUserWorkflowRegistry.get().unregister_provider(handle)
96 Записывает в cls.provider_handles значение {}
```

<a id="sym-2106906"></a>

## __call__

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_deformation_rig_preset.py, строка 12 · function

```
__call__(self, in_node)
```

AST · строки 12–65

```
13 Записывает в workflows значение []
16 Записывает в workflow значение unreal.RigVMUserWorkflow()
17 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.PIN_CONTEXT
18 Записывает в workflow.title значение 'Set to M_LRG'
19 Записывает в workflow.tooltip значение 'Set default values to M_LRG preset values'
20 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow_M_LRG)
24 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
25 Вызывает workflows.append(workflow)
29 Записывает в workflow значение unreal.RigVMUserWorkflow()
30 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.PIN_CONTEXT
31 Записывает в workflow.title значение 'Set to M_MED'
32 Записывает в workflow.tooltip значение 'Set default values to M_MED preset values'
33 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow_M_MED)
37 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
38 Вызывает workflows.append(workflow)
41 Записывает в workflow значение unreal.RigVMUserWorkflow()
42 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.PIN_CONTEXT
43 Записывает в workflow.title значение 'Set to F_LRG'
44 Записывает в workflow.tooltip значение 'Set default values to F_LRG preset values'
45 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow_F_LRG)
49 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
50 Вызывает workflows.append(workflow)
53 Записывает в workflow значение unreal.RigVMUserWorkflow()
54 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.PIN_CONTEXT
55 Записывает в workflow.title значение 'Set to F_MED'
56 Записывает в workflow.tooltip значение 'Set default values to F_MED preset values'
57 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow_F_MED)
61 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
62 Вызывает workflows.append(workflow)
65 Возвращает workflows
```

<a id="sym-2106907"></a>

## get_preset_value

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_deformation_rig_preset.py, строка 67 · function

```
get_preset_value(self, body_type=None)
```

AST · строки 67–162

```
68 Записывает в M_LRG_dict значение {'UpperArmUp':'Translation=(X=0.0,Y=0.0,Z=8.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'UpperArmFwdFr':'Translation=(X=0.0,Y=10.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'UpperArmFwdBk':'Translation=(X=0.0,Y=-6.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'UpperArmBk':'Translation=(X=0.0,Y=-4.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'ElbowIn':'Translation=(X=0.0,Y=9.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'ElbowOut':'Translation=(X=0.0,Y=-2.0,Z=0.0),Scale3D=(X=0.750000,Y=1.0,Z=1.0)', 'WristUp':'Translation=(X=0.0,Y=9.0,Z=0.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'WristDown':'Translation=(X=0.0,Y=-6.0,Z=0.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'Groin':'Translation=(X=-3.0,Y=12.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'Glute':'Translation=(X=-7.0,Y=0.0,Z=0.0),Scale3D=(X=1.0,Y=1.50,Z=1.0)', 'KneeIn':'Translation=(X=0.0,Y=-12.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'KneeOut':'Translation=(X=0.0,Y=3.0,Z=0.0),Scale3D=(X=1.50,Y=1.0,Z=1.50)', 'Bicep':'Translation=(X=-3.0,Y=4.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'Lat':'Translation=(X=0.0,Y=0.0,Z=10.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'Pec':'Translation=(X=0.0,Y=2.0,Z=3.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)' }
85 Записывает в M_MED_dict значение {'UpperArmUp':'Translation=(X=0.0,Y=0.0,Z=8.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'UpperArmFwdFr':'Translation=(X=0.0,Y=10.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'UpperArmFwdBk':'Translation=(X=0.0,Y=-6.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'UpperArmBk': 'Translation=(X=0.0,Y=-4.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'ElbowIn':'Translation=(X=0.0,Y=9.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'ElbowOut':'Translation=(X=0.0,Y=-2.0,Z=0.0),Scale3D=(X=0.750000,Y=1.0,Z=1.0)', 'WristUp':'Translation=(X=0.0,Y=5.0,Z=0.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'WristDown':'Translation=(X=0.0,Y=-6.0,Z=0.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'Groin':'Translation=(X=-3.0,Y=12.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'Glute':'Translation=(X=-7.0,Y=0.0,Z=0.0),Scale3D=(X=1.0,Y=1.50,Z=1.0)', 'KneeIn':'Translation=(X=0.0,Y=-12.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'KneeOut':'Translation=(X=0.0,Y=3.0,Z=0.0),Scale3D=(X=1.50,Y=1.0,Z=1.50)', 'Bicep':'Translation=(X=-3.0,Y=4.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'Lat':'Translation=(X=0.0,Y=0.0,Z=10.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'Pec':'Translation=(X=0.0,Y=2.0,Z=3.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)' }
102 Записывает в F_LRG_dict значение {'UpperArmUp': 'Translation=(X=0.0,Y=0.0,Z=8.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'UpperArmFwdFr': 'Translation=(X=0.0,Y=10.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'UpperArmFwdBk': 'Translation=(X=0.0,Y=-6.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'UpperArmBk': 'Translation=(X=0.0,Y=-7.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'ElbowIn': 'Translation=(X=0.0,Y=9.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'ElbowOut': 'Translation=(X=0.0,Y=-2.5,Z=0.0),Scale3D=(X=0.6,Y=1.0,Z=1.0)', 'WristUp': 'Translation=(X=0.0,Y=7.0,Z=0.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'WristDown': 'Translation=(X=0.0,Y=-6.0,Z=0.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'Groin': 'Translation=(X=0.0,Y=8.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'Glute': 'Translation=(X=-5.0,Y=0.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'KneeIn': 'Translation=(X=0.0,Y=-14.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'KneeOut': 'Translation=(X=0.0,Y=2.5,Z=0.0),Scale3D=(X=1.25,Y=1.0,Z=1.25)', 'Bicep': 'Translation=(X=-3.0,Y=4.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'Lat': 'Translation=(X=0.0,Y=0.0,Z=10.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'Pec': 'Translation=(X=0.0,Y=2.0,Z=3.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)' }
119 Записывает в F_MED_dict значение {'UpperArmUp': 'Translation=(X=0.0,Y=0.0,Z=8.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'UpperArmFwdFr': 'Translation=(X=0.0,Y=10.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'UpperArmFwdBk': 'Translation=(X=0.0,Y=-5.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'UpperArmBk': 'Translation=(X=0.0,Y=-4.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'ElbowIn': 'Translation=(X=0.0,Y=8.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'ElbowOut': 'Translation=(X=0.0,Y=-2.0,Z=0.0),Scale3D=(X=0.750000,Y=1.0,Z=1.0)', 'WristUp': 'Translation=(X=0.0,Y=5.0,Z=0.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'WristDown': 'Translation=(X=0.0,Y=-6.0,Z=0.0),Scale3D=(X=0.70,Y=1.0,Z=1.0)', 'Groin': 'Translation=(X=-3.0,Y=10.0,Z=0.0),Scale3D=(X=0.60,Y=1.0,Z=1.0)', 'Glute': 'Translation=(X=-3.0,Y=0.0,Z=0.0),Scale3D=(X=1.0,Y=1.25,Z=1.0)', 'KneeIn': 'Translation=(X=0.0,Y=-10.0,Z=0.0),Scale3D=(X=0.50,Y=1.0,Z=1.0)', 'KneeOut': 'Translation=(X=0.0,Y=2.0,Z=0.0),Scale3D=(X=1.2,Y=1.0,Z=1.2)', 'Bicep': 'Translation=(X=-3.0,Y=4.0,Z=0.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'Lat': 'Translation=(X=0.0,Y=0.0,Z=10.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)', 'Pec': 'Translation=(X=0.0,Y=2.0,Z=3.0),Scale3D=(X=1.0,Y=1.0,Z=1.0)' }
136 Записывает в val_dict значение {}
137 Если body_type == 'M_LRG'
138   Записывает в val_dict значение M_LRG_dict
139 Иначе, если body_type == 'M_MED'
140   Записывает в val_dict значение M_MED_dict
141 Иначе, если body_type == 'F_LRG'
142   Записывает в val_dict значение F_LRG_dict
143 Иначе, если body_type == 'F_MED'
144   Записывает в val_dict значение F_MED_dict
146 Записывает в vals значение '(UpperArmUp=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {UpperArmUp}),' \ 'UpperArmFwdFr=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {UpperArmFwdFr}),' \ 'UpperArmFwdBk=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {UpperArmFwdBk}),' \ 'UpperArmBk=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {UpperArmBk}),' \ 'ElbowIn=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {ElbowIn}),' \ 'ElbowOut=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {ElbowOut}),' \ 'WristUp=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {WristUp}),' \ 'WristDown=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {WristDown}),' \ 'Groin=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {Groin}),' \ 'Glute=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {Glute}),' \ 'KneeIn=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {KneeIn}),' \ 'KneeOut=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {KneeOut}),' \ 'Bicep=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {Bicep}),' \ 'Lat=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {Lat}),' \ 'Pec=(Rotation=(X=0.0,Y=-0.0,Z=0.0,W=1.0), {Pec}))'''.format(**val_dict)
162 Возвращает vals
```

<a id="sym-2106908"></a>

## perform_user_workflow_M_LRG

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_deformation_rig_preset.py, строка 164 · function

```
perform_user_workflow_M_LRG(self, in_options, in_controller)
```

AST · строки 164–174

```
167 Записывает в node значение in_options.subject
168 Записывает в node_name значение node.get_node().get_name()
169 Записывает в pin_name значение 'Value'
171 Вызывает print('setting "{}" to "M_LRG" preset.'.format(pin_name))
172 Вызывает in_controller.set_pin_default_value('{}.{}'.format(node_name, pin_name), self.get_preset_value(body_type='M_LRG'), True)
174 Возвращает True
```

<a id="sym-2106909"></a>

## perform_user_workflow_M_MED

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_deformation_rig_preset.py, строка 176 · function

```
perform_user_workflow_M_MED(self, in_options, in_controller)
```

AST · строки 176–185

```
178 Записывает в node значение in_options.subject
179 Записывает в node_name значение node.get_node().get_name()
180 Записывает в pin_name значение 'Value'
182 Вызывает print('setting "{}" to "M_MED" preset.'.format(pin_name))
183 Вызывает in_controller.set_pin_default_value('{}.{}'.format(node_name, pin_name), self.get_preset_value(body_type='M_MED'), True)
185 Возвращает True
```

<a id="sym-2106910"></a>

## perform_user_workflow_F_LRG

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_deformation_rig_preset.py, строка 187 · function

```
perform_user_workflow_F_LRG(self, in_options, in_controller)
```

AST · строки 187–196

```
189 Записывает в node значение in_options.subject
190 Записывает в node_name значение node.get_node().get_name()
191 Записывает в pin_name значение 'Value'
193 Вызывает print('setting "{}" to "F_LRG" preset.'.format(pin_name))
194 Вызывает in_controller.set_pin_default_value('{}.{}'.format(node_name, pin_name), self.get_preset_value(body_type='F_LRG'), True)
196 Возвращает True
```

<a id="sym-2106911"></a>

## perform_user_workflow_F_MED

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_deformation_rig_preset.py, строка 198 · function

```
perform_user_workflow_F_MED(self, in_options, in_controller)
```

AST · строки 198–207

```
200 Записывает в node значение in_options.subject
201 Записывает в node_name значение node.get_node().get_name()
202 Записывает в pin_name значение 'Value'
204 Вызывает print('setting "{}" to "F_MED" preset.'.format(pin_name))
205 Вызывает in_controller.set_pin_default_value('{}.{}'.format(node_name, pin_name), self.get_preset_value(body_type='F_MED'), True)
207 Возвращает True
```

<a id="sym-2106912"></a>

## register

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_deformation_rig_preset.py, строка 210 · function

```
register(cls)
```

AST · строки 210–229

```
211 Вызывает print ('registering {}'.format(cls))
214 Записывает в unit_struct значение None
215 Защищённый блок — try
216   Записывает в unit_struct значение unreal.RigUnit_FortDeformRig.static_struct()
217   Обработчик исключения — except
218     Операция — pass
221 Записывает в provider_callback значение unreal.RigVMUserWorkflowProvider()
222 Вызывает provider_callback.bind_callable(cls())
225 Записывает в handle значение unreal.RigVMUserWorkflowRegistry.get().register_provider(unit_struct, provider_callback)
229 Записывает в cls._provider_handles[handle] значение provider_callback
```

<a id="sym-2106913"></a>

## unregister

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_deformation_rig_preset.py, строка 232 · function

```
unregister(cls)
```

AST · строки 232–236

```
233 Вызывает print('unregistering {}'.format(cls))
234 Цикл — for handle in cls._provider_handles
235   Вызывает unreal.RigVMUserWorkflowRegistry.get().unregister_provider(handle)
236 Записывает в cls._provider_handles значение {}
```

<a id="sym-2106914"></a>

## __call__

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_parent_constraint.py, строка 13 · function

```
__call__(self, in_node)
```

AST · строки 13–26

```
15 Записывает в workflow значение unreal.RigVMUserWorkflow()
16 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.NODE_CONTEXT
17 Записывает в workflow.title значение 'Configure Child and Parents from Selection'
18 Записывает в workflow.tooltip значение 'Configure the child and the parents based on the selected elements'
19 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow)
23 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
26 Возвращает [workflow]
```

<a id="sym-2106915"></a>

## perform_user_workflow

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_parent_constraint.py, строка 28 · function

```
perform_user_workflow(self, in_options, in_controller)
```

AST · строки 28–82

```
30 Если not len(in_options.selection) > 1
32   Если len(in_options.selection) <= 0
34     Вызывает in_options.report_error('No selected items. Please selection any item in the hierarchy')
36   Вызывает in_options.report_error('Driven item only selected. Please select driven item and all drivers in the hierarchy to configure the Parent Constraint node')
38   Возвращает False
40 Записывает в node значение in_options.subject
43 Записывает в child_key значение in_options.selection[0]
44 Записывает в parent_keys значение in_options.selection[1:]
45 Вызывает print(child_key)
46 Вызывает print(parent_keys)
49 Записывает в new_defaults значение unreal.RigUnit_ParentConstraint()
53 Вызывает new_defaults.import_text(node.get_struct_default_value())
55 Записывает в parents значение []
57 Цикл — for parent_key in parent_keys
59   Записывает в parent значение unreal.ConstraintParent()
60   Записывает в parent.item значение parent_key
61   Записывает в parent.weight значение 1.0
63   Вызывает parents.append(parent)
66 Записывает в new_defaults.child значение child_key
68 Записывает в new_defaults.parents значение parents
70 Если in_controller.set_unit_node_defaults(node, new_defaults.export_text())
72   Вызывает in_controller.set_pin_expansion(node.find_pin("Parents").get_pin_path(), True)
74   Цикл — for sub_pin in node.find_pin("Parents").get_sub_pins()
76     Вызывает in_controller.set_pin_expansion(sub_pin.get_pin_path(), True)
78     Цикл — for child_pin in sub_pin.get_sub_pins()
80       Вызывает in_controller.set_pin_expansion(child_pin.get_pin_path(), True)
82   Возвращает True
```

<a id="sym-2106916"></a>

## register

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_parent_constraint.py, строка 85 · function

```
register(cls)
```

AST · строки 85–98

```
87 Записывает в unit_struct значение unreal.RigUnit_ParentConstraint.static_struct()
90 Записывает в provider_callback значение unreal.RigVMUserWorkflowProvider()
91 Вызывает provider_callback.bind_callable(cls())
94 Записывает в handle значение unreal.RigVMUserWorkflowRegistry.get().register_provider(unit_struct, provider_callback)
98 Записывает в cls.provider_handles[handle] значение provider_callback
```

<a id="sym-2106917"></a>

## unregister

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_parent_constraint.py, строка 101 · function

```
unregister(cls)
```

AST · строки 101–104

```
102 Цикл — for (handle, provider) in cls.provider_handles
103   Вызывает unreal.RigVMUserWorkflowRegistry.get().unregister_provider(handle)
104 Записывает в cls.provider_handles значение {}
```

<a id="sym-2106918"></a>

## __call__

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_reverse_array.py, строка 12 · function

```
__call__(self, in_node)
```

AST · строки 12–25

```
14 Записывает в workflow значение unreal.RigVMUserWorkflow()
15 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.NODE_CONTEXT
16 Записывает в workflow.title значение 'Reverse Array'
17 Записывает в workflow.tooltip значение 'Reverse Item Array'
18 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow)
22 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
25 Возвращает [workflow]
```

<a id="sym-2106919"></a>

## perform_user_workflow

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_reverse_array.py, строка 27 · function

```
perform_user_workflow(self, in_options, in_controller)
```

AST · строки 27–74

```
29 Записывает в node значение in_options.subject
32 Записывает в items_pin значение node.find_pin("Value").get_pin_path()
33 Записывает в array_size значение node.find_pin("Value").get_array_size() - 1
34 Записывает в item_name значение []
35 Записывает в item_type значение []
40 Цикл — for i in range(array_size, -1, -1)
41   Вызывает item_name.append( in_controller.get_pin_default_value( node.find_pin("Value." + str(i) + ".Name").get_pin_path() ) )
46   Вызывает item_type.append( in_controller.get_pin_default_value( node.find_pin("Value." + str(i) + ".Type").get_pin_path() ) )
53 Вызывает in_controller.clear_array_pin(items_pin)
56 Записывает в x значение 0
57 Цикл с условием — while x <= array_size
58   Записывает в new_pin значение in_controller.add_array_pin( array_pin_path = items_pin, default_value = '', setup_undo_redo = True, print_python_command = True )
62   Вызывает in_controller.set_pin_default_value( pin_path = new_pin + '.Name', default_value = item_name[x], resize_arrays = True )
66   Вызывает in_controller.set_pin_default_value( pin_path = new_pin + '.Type', default_value = item_type[x], resize_arrays = True )
70   Вызывает in_controller.set_pin_expansion( pin_path = new_pin, is_expanded = True )
73   Обновляет x операцией += с 1
74 Возвращает True
```

<a id="sym-2106920"></a>

## register

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_reverse_array.py, строка 77 · function

```
register(cls)
```

AST · строки 77–90

```
79 Записывает в function_name значение 'DISPATCH_RigVMDispatch_Constant::Value:TArray<FRigElementKey>'
82 Записывает в provider_callback значение unreal.RigVMUserWorkflowProvider()
83 Вызывает provider_callback.bind_callable(cls())
86 Записывает в handle значение unreal.RigVMUserWorkflowRegistry.get().register_provider_for_function(function_name, provider_callback)
90 Записывает в cls._provider_handles[handle] значение provider_callback
```

<a id="sym-2106921"></a>

## unregister

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_reverse_array.py, строка 93 · function

```
unregister(cls)
```

AST файла · строки 93–96

```
94 Цикл — for (handle, provider) in cls._provider_handles
95   Вызывает unreal.RigVMUserWorkflowRegistry.get().unregister_provider(handle)
96 Записывает в cls._provider_handles значение {}
```

<a id="sym-2106922"></a>

## __call__

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_rivet_constraint.py, строка 16 · function

```
__call__(self, in_node)
```

AST · строки 16–29

```
18 Записывает в workflow значение unreal.RigVMUserWorkflow()
19 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.NODE_CONTEXT
20 Записывает в workflow.title значение 'Set Parents from Closest Weights'
21 Записывает в workflow.tooltip значение 'Set Parents from Closest Weights'
22 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow)
26 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
29 Возвращает [workflow]
```

<a id="sym-2106923"></a>

## perform_user_workflow

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_rivet_constraint.py, строка 31 · function

```
perform_user_workflow(self, in_options, in_controller)
```

AST · строки 31–75

```
33 Записывает в node значение in_options.subject
34 Записывает в hierarchy значение in_options.hierarchy
35 Записывает в control_rig_bp значение get_control_rig_bp(hierarchy)
36 Если not control_rig_bp
37   Вызывает print("No Control Rig BP found")
38   Возвращает False
40 Записывает в mesh значение control_rig_bp.get_preview_mesh()
42 Записывает в child значение get_RigElementKey_from_string(node.find_pin("Child").get_default_value())
43 Если not child
44   Вызывает print("No Child available")
45   Возвращает False
46 Записывает в position значение hierarchy.get_global_transform(child).translation
49 Записывает в parents значение []
50 Цикл — for bone_weight in get_closest_weights(mesh, position)
51   Записывает в parent значение unreal.ConstraintParent()
52   Записывает в parent.item значение hierarchy.get_key(bone_weight.bone_index)
53   Записывает в parent.weight значение bone_weight.weight
54   Вызывает parents.append(parent)
57 Записывает в new_defaults значение unreal.RigUnit_ParentConstraint()
61 Вызывает new_defaults.import_text(node.get_struct_default_value())
62 Записывает в new_defaults.parents значение parents
64 Если in_controller.set_unit_node_defaults(node, new_defaults.export_text())
65   Вызывает in_controller.set_pin_expansion(node.find_pin("Parents").get_pin_path(), True)
67   Цикл — for sub_pin in node.find_pin("Parents").get_sub_pins()
68     Вызывает in_controller.set_pin_expansion(sub_pin.get_pin_path(), True)
70     Цикл — for child_pin in sub_pin.get_sub_pins()
71       Вызывает in_controller.set_pin_expansion(child_pin.get_pin_path(), True)
73   Возвращает True
75 Возвращает True
```

<a id="sym-2106924"></a>

## register

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_rivet_constraint.py, строка 78 · function

```
register(cls)
```

AST · строки 78–91

```
80 Записывает в unit_struct значение unreal.RigUnit_ParentConstraint.static_struct()
83 Записывает в provider_callback значение unreal.RigVMUserWorkflowProvider()
84 Вызывает provider_callback.bind_callable(cls())
87 Записывает в handle значение unreal.RigVMUserWorkflowRegistry.get().register_provider(unit_struct, provider_callback)
91 Записывает в cls.provider_handles[handle] значение provider_callback
```

<a id="sym-2106925"></a>

## unregister

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_rivet_constraint.py, строка 94 · function

```
unregister(cls)
```

AST · строки 94–97

```
95 Цикл — for (handle, provider) in cls.provider_handles.items()
96   Вызывает unreal.RigVMUserWorkflowRegistry.get().unregister_provider(handle)
97 Записывает в cls.provider_handles значение {}
```

<a id="sym-2106926"></a>

## get_control_rig_bp

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_rivet_constraint.py, строка 99 · function

```
get_control_rig_bp(hierarchy)
```

AST · строки 99–108

```
104 Записывает в class_name значение hierarchy.get_outer().get_name().split("_C_")[0]
105 Записывает в bps значение unreal.ControlRigBlueprint.get_currently_open_rig_blueprints()
106 Цикл — for bp in bps
107   Если bp.get_name() == class_name
108     Возвращает bp
```

<a id="sym-2106927"></a>

## get_RigElementKey_from_string

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_rivet_constraint.py, строка 110 · function

```
get_RigElementKey_from_string(text)
```

AST · строки 110–127

```
113 Записывает в pattern значение r'Type=(?P<type>\w+),Name="(?P<name>[^"]+)"'
116 Записывает в match значение re.search(pattern, text)
119 Если match
120   Записывает в type_value значение match.group('type')
121   Записывает в type_value значение get_RigElementType_from_string(type_value)
122   Записывает в name_value значение match.group('name')
124   Если name_value == "None"
125     Завершает вызов без значения
127   Возвращает unreal.RigElementKey(type_value, name_value)
```

<a id="sym-2106928"></a>

## get_RigElementType_from_string

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_rivet_constraint.py, строка 129 · function

```
get_RigElementType_from_string(text)
```

AST · строки 129–144

```
130 Записывает в rig_element_types значение { 'None': unreal.RigElementType.NONE, 'Bone': unreal.RigElementType.BONE, 'Control': unreal.RigElementType.CONTROL, 'Curve': unreal.RigElementType.CURVE, 'Reference': unreal.RigElementType.REFERENCE, 'Connector': unreal.RigElementType.CONNECTOR, 'Socket': unreal.RigElementType.SOCKET, 'All': unreal.RigElementType.ALL, }
140 Защищённый блок — try
141   Возвращает rig_element_types[text]
142   Обработчик исключения — except KeyError
143     Вызывает print(f"Unknown RigElementType: {text}")
144     Возвращает None
```

<a id="sym-2106929"></a>

## scale_weigths

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_rivet_constraint.py, строка 147 · function

```
scale_weigths(weights, factor)
```

AST · строки 147–155

```
148 Записывает в out_weights значение []
150 Цикл — for w in weights
151   Обновляет w.weight операцией *= с factor
152   Если w.weight > 1e-4
153     Вызывает out_weights.append(w)
155 Возвращает out_weights
```

<a id="sym-2106930"></a>

## add_weights

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_rivet_constraint.py, строка 157 · function

```
add_weights(weights_a, weights_b)
```

AST · строки 157–172

```
159 Записывает в out_weights значение weights_a
160 Записывает в index_map значение [w.bone_index for w in out_weights]
162 Цикл — for w in weights_b
163   Если w.bone_index in index_map
164     Записывает в index значение index_map.index(w.bone_index)
165     Записывает в existing_weights значение out_weights[index]
166     Обновляет existing_weights.weight операцией += с w.weight
167     Записывает в out_weights[index] значение existing_weights
168   Иначе
169     Если w.weight > 1e-4
170       Вызывает out_weights.append(w)
172 Возвращает out_weights
```

<a id="sym-2106931"></a>

## get_closest_weights

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_rivet_constraint.py, строка 174 · function

```
get_closest_weights(mesh, position)
```

AST · строки 174–198

```
176 Записывает в dynamic_mesh значение unreal.DynamicMesh()
177 Записывает в options значение unreal.GeometryScriptCopyMeshFromAssetOptions()
178 Записывает в requested_lod значение unreal.GeometryScriptMeshReadLOD()
179 Вызывает unreal.GeometryScript_AssetUtils.copy_mesh_from_skeletal_mesh(mesh, dynamic_mesh, options, requested_lod)
182 Записывает в bvh значение dynamic_mesh.build_bvh_for_mesh()[1]
183 Записывает в options значение unreal.GeometryScriptSpatialQueryOptions()
184 Записывает в triangle значение dynamic_mesh.find_nearest_point_on_mesh(bvh, position, options)[1]
187 Записывает в vertex_indices значение dynamic_mesh.get_triangle_indices(triangle.triangle_id)[0]
188 Записывает в weights_a значение dynamic_mesh.get_vertex_bone_weights(vertex_indices.x)[1]
189 Записывает в weights_b значение dynamic_mesh.get_vertex_bone_weights(vertex_indices.y)[1]
190 Записывает в weights_c значение dynamic_mesh.get_vertex_bone_weights(vertex_indices.z)[1]
193 Записывает в weights_a значение scale_weigths(weights_a, triangle.bary_coords.x)
194 Записывает в weights_b значение scale_weigths(weights_b, triangle.bary_coords.y)
195 Записывает в weights_c значение scale_weigths(weights_c, triangle.bary_coords.z)
197 Записывает в result значение add_weights(weights_a, weights_b)
198 Возвращает add_weights(result, weights_c)
```

<a id="sym-2106932"></a>

## __call__

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_set_control_shape.py, строка 13 · function

```
__call__(self, in_pin)
```

AST · строки 13–51

```
15 Записывает в workflow значение unreal.RigVMUserWorkflow()
16 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.PIN_CONTEXT
17 Записывает в workflow.title значение 'Set control shape from bone'
18 Записывает в workflow.tooltip значение 'Set the shape of the created control based on the linked shape library and bone name/transform'
19 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow)
22 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
26 Если not hasattr(in_pin, 'get_node')
27   Возвращает [unreal.RigVMUserWorkflow()]
29 Записывает в in_node значение in_pin.get_node()
31 Записывает в pin_path значение in_pin.get_pin_path()
34 Записывает в eligible_subpaths значение ['.Control Settings']
35 Записывает в found значение False
36 Цикл — for subpath in eligible_subpaths
37   Если subpath in pin_path
38     Записывает в found значение True
39     Выходит из ближайшего цикла или switch — break
40 Если not found
41   Возвращает [unreal.RigVMUserWorkflow()]
44 Если in_node.find_pin('Bone.Name') and \ (in_node.find_pin('Control Settings.Shape.Transform') or in_node.find_pin('Control Settings.Transform')) and \ (in_node.find_pin('Control Settings.Shape.Name') or in_node.find_pin('Control Settings.Name'))
48   Возвращает [workflow]
51 Возвращает [unreal.RigVMUserWorkflow()]
```

<a id="sym-2106933"></a>

## perform_user_workflow

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_set_control_shape.py, строка 54 · function

```
perform_user_workflow(self, in_options, in_controller)
```

AST · строки 54–147

```
56 Записывает в bp значение in_controller.get_outer()
57 Записывает в rig_hier значение bp.get_hierarchy_controller().get_hierarchy()
59 Записывает в node значение in_options.subject.get_node()
61 Записывает в bone_name_pin значение node.find_pin('Bone.Name')
62 Записывает в bone_name значение bone_name_pin.get_default_value()
63 Записывает в bone_pin значение node.find_pin('Bone')
65 Записывает в bone_key значение unreal.RigElementKey(name=bone_name, type=unreal.RigElementType.BONE)
66 Записывает в bone значение rig_hier.find_bone(bone_key)
69 Записывает в shape_lib значение bp.get_editor_property('shape_libraries')[-1]
71 Записывает в shape_names значение [str(x.shape_name) for x in shape_lib.get_editor_property('shapes')]
72 Записывает в shape_name значение None
73 Если bone_name in shape_names
74   Записывает в shape_name значение bone_name
75 Иначе
78   Записывает в bp_name значение bp.get_name()
80   Если bp_name.startswith('CR_')
81     Записывает в pfx значение bp_name.replace('CR_','SM_')+'_'
82     Записывает в shape_name_with_pfx значение pfx + bone_name
84     Если shape_name_with_pfx in shape_names
85       Записывает в shape_name значение shape_name_with_pfx
87 Если not shape_name
88   Вызывает print('Shape name not found matching bone %s' % bone)
89   Завершает вызов без значения
91 Записывает в new_shape_name значение '%s.%s' % (shape_lib.get_name(), shape_name)
93 Записывает в control_name_pin значение node.find_pin('Control Settings.Shape.Name') or node.find_pin('Control Settings.Name')
94 Если control_name_pin
95   Вызывает in_controller.set_pin_default_value(control_name_pin.get_pin_path(), new_shape_name)
97 Иначе
98   Вызывает print('Pin not found to set control name')
99   Завершает вызов без значения
101 Записывает в control_trans_pin значение node.find_pin('Control Settings.Shape.Transform.Translation') or node.find_pin('Control Settings.Transform.Translation')
102 Записывает в control_scale_pin значение node.find_pin('Control Settings.Shape.Transform.Scale3D') or node.find_pin('Control Settings.Transform.Scale3D')
104 Если control_trans_pin
105   Записывает в position значение bone.pose.initial.global_.transform.translation
108   Записывает в CoM_pin значение node.find_pin('Center of Mass')
109   Записывает в upAxis_pin значение node.find_pin('Up Axis')
111   Если CoM_pin and CoM_pin.get_default_value() == 'true'
112     Записывает в dimensions_pin значение [p for p in node.get_pins() if p.get_name().endswith('k Dimensions')]
113     Если dimensions_pin
114       Записывает в z_pin значение dimensions_pin[0].find_sub_pin('Z')
115       Записывает в height значение float(z_pin.get_default_value())
116     Иначе
117       Записывает в height значение 1.
118     Записывает в height_offset значение height * 3.2
120     Если upAxis_pin
122       Записывает в upAxis значение int(upAxis_pin.get_default_value()[-1])
123       Если upAxis == 0
124         Обновляет position.x операцией += с height_offset
125       Если upAxis == 1
126         Обновляет position.z операцией += с height_offset
127       Если upAxis == 2
128         Обновляет position.z операцией += с height_offset
129       Если upAxis == 3
130         Обновляет position.x операцией -= с height_offset
131       Если upAxis == 4
132         Обновляет position.y операцией -= с height_offset
133       Если upAxis == 5
134         Обновляет position.z операцией -= с height_offset
135     Иначе
136       Обновляет position.z операцией -= с height_offset
138   Цикл — for axis in 'xyz'
139     Записывает в pos_pin значение control_trans_pin.find_sub_pin('%s' % axis.upper())
140     Вызывает in_controller.set_pin_default_value(pos_pin.get_pin_path(), str(round(-1. * getattr(position, axis), 3)))
141     Записывает в scl_pin значение control_scale_pin.find_sub_pin('%s' % axis.upper())
142     Вызывает in_controller.set_pin_default_value(scl_pin.get_pin_path(), '1')
144 Вызывает bp.request_auto_vm_recompilation()
146 Вызывает print('Please recompile %s to see control shape updates reflected in the viewport.' % bp.get_name())
147 Возвращает True
```

<a id="sym-2106934"></a>

## register

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_set_control_shape.py, строка 151 · function

```
register(cls)
```

AST · строки 151–165

```
154 Записывает в unit_struct значение None
157 Записывает в provider_callback значение unreal.RigVMUserWorkflowProvider()
158 Вызывает provider_callback.bind_callable(cls())
161 Записывает в handle значение unreal.RigVMUserWorkflowRegistry.get().register_provider(unit_struct, provider_callback)
165 Записывает в cls.provider_handles[handle] значение provider_callback
```

<a id="sym-2106935"></a>

## unregister

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_set_control_shape.py, строка 168 · function

```
unregister(cls)
```

AST · строки 168–171

```
169 Цикл — for handle in cls.provider_handles
170   Вызывает unreal.RigVMUserWorkflowRegistry.get().unregister_provider(handle)
171 Записывает в cls.provider_handles значение {}
```

<a id="sym-2106936"></a>

## _reregister

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_set_control_shape.py, строка 175 · function

```
_reregister()
```

AST файла · строки 175–180

```
178 Вызывает ControlRigWorkflows.workflow_set_control_shape.provider.unregister()
179 Вызывает reload(ControlRigWorkflows.workflow_set_control_shape)
180 Вызывает ControlRigWorkflows.workflow_set_control_shape.provider.register()
```

<a id="sym-2106937"></a>

## __call__

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_sort_array.py, строка 12 · function

```
__call__(self, in_node)
```

AST · строки 12–25

```
14 Записывает в workflow значение unreal.RigVMUserWorkflow()
15 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.NODE_CONTEXT
16 Записывает в workflow.title значение 'Sort Array'
17 Записывает в workflow.tooltip значение 'Sort Item Array'
18 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow)
22 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
25 Возвращает [workflow]
```

<a id="sym-2106938"></a>

## perform_user_workflow

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_sort_array.py, строка 27 · function

```
perform_user_workflow(self, in_options, in_controller)
```

AST · строки 27–71

```
29 Записывает в node значение in_options.subject
32 Записывает в items_pin значение node.find_pin("Value").get_pin_path()
33 Записывает в array_size значение node.find_pin("Value").get_array_size() - 1
34 Записывает в items значение dict()
36 Цикл — for i in range(array_size, -1, -1)
37   Записывает в pin_name значение in_controller.get_pin_default_value( node.find_pin("Value." + str(i) + ".Name").get_pin_path() )
41   Записывает в pin_type значение in_controller.get_pin_default_value( node.find_pin("Value." + str(i) + ".Type").get_pin_path() )
44   Записывает в items[i] значение {pin_name: pin_type}
47 Записывает в sorted_items значение dict(sorted(items.items(), key=lambda x: list(x[1].keys())[0]))
50 Вызывает in_controller.clear_array_pin(items_pin)
53 Цикл — for index, data in sorted_items.items()
54   Цикл — for pin_name, pin_type in data.items()
55     Записывает в new_pin значение in_controller.add_array_pin( array_pin_path = items_pin, default_value = '', setup_undo_redo = True, print_python_command = True )
59     Вызывает in_controller.set_pin_default_value( pin_path = new_pin + '.Name', default_value = pin_name, resize_arrays = True )
63     Вызывает in_controller.set_pin_default_value( pin_path = new_pin + '.Type', default_value = pin_type, resize_arrays = True )
67     Вызывает in_controller.set_pin_expansion( pin_path = new_pin, is_expanded = True )
71 Возвращает True
```

<a id="sym-2106939"></a>

## register

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_sort_array.py, строка 74 · function

```
register(cls)
```

AST · строки 74–86

```
75 Записывает в function_name значение 'DISPATCH_RigVMDispatch_Constant::Value:TArray<FRigElementKey>'
78 Записывает в provider_callback значение unreal.RigVMUserWorkflowProvider()
79 Вызывает provider_callback.bind_callable(cls())
82 Записывает в handle значение unreal.RigVMUserWorkflowRegistry.get().register_provider_for_function(function_name, provider_callback)
86 Записывает в cls._provider_handles[handle] значение provider_callback
```

<a id="sym-2106940"></a>

## unregister

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_sort_array.py, строка 89 · function

```
unregister(cls)
```

AST файла · строки 89–92

```
90 Цикл — for (handle, provider) in cls._provider_handles
91   Вызывает unreal.RigVMUserWorkflowRegistry.get().unregister_provider(handle)
92 Записывает в cls._provider_handles значение {}
```

<a id="sym-2106941"></a>

## __call__

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_two_bone_ik.py, строка 13 · function

```
__call__(self, in_node)
```

AST · строки 13–26

```
15 Записывает в workflow значение unreal.RigVMUserWorkflow()
16 Записывает в workflow.type значение unreal.RigVMUserWorkflowType.NODE_CONTEXT
17 Записывает в workflow.title значение 'Configure from Selection'
18 Записывает в workflow.tooltip значение 'Configure the primary and secondary targets based on the selected elements'
19 Вызывает workflow.on_perform_workflow.bind_callable(self.perform_user_workflow)
23 Записывает в workflow.options_class значение unreal.ControlRigWorkflowOptions.static_class()
26 Возвращает [workflow]
```

<a id="sym-2106942"></a>

## perform_user_workflow

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_two_bone_ik.py, строка 28 · function

```
perform_user_workflow(self, in_options, in_controller)
```

AST · строки 28–108

```
30 Если not len(in_options.selection) in range(3, 6)
31   Вызывает in_options.report_error('Please select bone A, bone B, the effector (and optionally effector control and the pole vector control)!')
32   Возвращает False
34 Записывает в node значение in_options.subject
37 Записывает в bone_a_key значение in_options.selection[0]
38 Записывает в bone_b_key значение in_options.selection[1]
39 Записывает в effector_bone_key значение in_options.selection[2] if len(in_options.selection) == 5 else unreal.RigElementKey()
40 Записывает в effector_ctrl_key значение in_options.selection[3] if len(in_options.selection) == 5 else in_options.selection[2]
41 Записывает в pole_ctrl_key значение (in_options.selection[4] if len(in_options.selection) == 5 else in_options.selection[3]) if len(in_options.selection) > 3 else unreal.RigElementKey()
44 Записывает в bone_a значение in_options.hierarchy.get_global_transform(bone_a_key)
45 Записывает в bone_b значение in_options.hierarchy.get_global_transform(bone_b_key)
46 Записывает в effector значение in_options.hierarchy.get_global_transform(effector_ctrl_key)
47 Записывает в primary_axis значение bone_b.make_relative(bone_a).translation.normal()
50 Записывает в new_defaults значение unreal.RigUnit_TwoBoneIKSimplePerItem()
54 Вызывает new_defaults.import_text(node.get_struct_default_value())
57 Записывает в new_defaults.item_a значение bone_a_key
58 Записывает в new_defaults.item_b значение bone_b_key
59 Если effector_bone_key.name is None or effector_ctrl_key.type == unreal.RigElementType.BONE
60   Записывает в new_defaults.effector_item значение effector_ctrl_key if effector_bone_key.name is None else effector_bone_key
61 Иначе
62   Записывает в new_defaults.effector_item значение unreal.RigElementKey(unreal.RigElementType.BONE)
65 Записывает в new_defaults.effector значение effector
66 Записывает в new_defaults.primary_axis значение primary_axis
67 Записывает в new_defaults.item_a_length значение bone_b.make_relative(bone_a).translation.length()
68 Записывает в new_defaults.item_b_length значение effector.make_relative(bone_b).translation.length()
71 Если pole_ctrl_key.name is None
72   Записывает в new_defaults.secondary_axis_weight значение 0
73   Записывает в new_defaults.pole_vector значение (bone_b.translation * 3 - bone_a.translation - effector.translation).normal()
74   Записывает в new_defaults.pole_vector_kind значение unreal.ControlRigVectorKind.LOCATION
75   Записывает в new_defaults.pole_vector_space значение unreal.RigElementKey(unreal.RigElementType.BONE)
76 Иначе
77   Записывает в pole_vector значение in_options.hierarchy.get_global_transform(pole_ctrl_key)
78   Записывает в secondary_axis значение pole_vector.make_relative(bone_b).translation
79   Записывает в secondary_axis значение secondary_axis - primary_axis * primary_axis.dot(secondary_axis)
80   Записывает в new_defaults.secondary_axis_weight значение 1
81   Записывает в new_defaults.secondary_axis значение secondary_axis
82   Записывает в new_defaults.pole_vector значение unreal.Vector(0)
83   Записывает в new_defaults.pole_vector_kind значение unreal.ControlRigVectorKind.LOCATION
84   Записывает в new_defaults.pole_vector_space значение pole_ctrl_key
87 Если not in_controller.set_unit_node_defaults(node, new_defaults.export_text())
88   Возвращает False
91 Если not effector_ctrl_key.name is None
94   Записывает в get_transform_defaults значение unreal.RigUnit_GetTransform()
95   Записывает в get_transform_defaults.item значение effector_ctrl_key
96   Записывает в get_transform_defaults.space значение unreal.BoneGetterSetterMode.GLOBAL_SPACE
97   Записывает в get_transform_defaults.initial значение False
100   Записывает в get_transform_node значение in_controller.add_unit_node_with_defaults(get_transform_defaults.static_struct(), get_transform_defaults.export_text(), 'Execute', node.get_position() + unreal.Vector2D(-340, 200))
101   Если get_transform_node is None
102     Возвращает False
105   Если not in_controller.add_link(get_transform_node.find_pin('Transform').get_pin_path(), node.find_pin('Effector').get_pin_path())
106     Возвращает False
108 Возвращает True
```

<a id="sym-2106943"></a>

## register

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_two_bone_ik.py, строка 111 · function

```
register(cls)
```

AST · строки 111–124

```
113 Записывает в unit_struct значение unreal.RigUnit_TwoBoneIKSimplePerItem.static_struct()
116 Записывает в provider_callback значение unreal.RigVMUserWorkflowProvider()
117 Вызывает provider_callback.bind_callable(cls())
120 Записывает в handle значение unreal.RigVMUserWorkflowRegistry.get().register_provider(unit_struct, provider_callback)
124 Записывает в cls.provider_handles[handle] значение provider_callback
```

<a id="sym-2106944"></a>

## unregister

Plugins/Animation/ControlRig/Content/Python/ControlRigWorkflows/workflow_two_bone_ik.py, строка 127 · function

```
unregister(cls)
```

AST · строки 127–130

```
128 Цикл — for (handle, provider) in cls.provider_handles
129   Вызывает unreal.RigVMUserWorkflowRegistry.get().unregister_provider(handle)
130 Записывает в cls.provider_handles значение {}
```

<a id="sym-2106945"></a>

## __init__

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 16 · function

```
__init__(self, hierarchy = None, key: unreal.RigElementKey = unreal.RigElementKey())
```

AST · строки 16–21

```
17 Если not hierarchy is None and not type(hierarchy) is hierarchy_wrapper
18   Вызывает print(hierarchy)
19   Выбрасывает исключение — raise Exception("Passed hierarchy is not a hierarchy_wrapper")
20 Записывает в self.__hierarchy значение hierarchy
21 Записывает в self.__key значение key
```

<a id="sym-2106946"></a>

## __str__

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 23 · function

```
__str__(self)
```

AST · строки 23–24

```
24 Возвращает self.get_key().export_text()
```

<a id="sym-2106947"></a>

## __eq__

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 26 · function

```
__eq__(self, other)
```

AST · строки 26–28

```
27 Возвращает self.get_key().export_text() == other.get_key().export_text() and \ self.get_hierarchy() == other.get_hierarchy()
```

<a id="sym-2106948"></a>

## __ne__

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 30 · function

```
__ne__(self, other)
```

AST · строки 30–31

```
31 Возвращает not self.__eq__(other)
```

<a id="sym-2106949"></a>

## is_valid

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 34 · function

```
is_valid(self)
```

AST · строки 34–36

```
35 Возвращает not self.__hierarchy is None and \ not self.__key is None
```

<a id="sym-2106950"></a>

## reset

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 39 · function

```
reset(self)
```

AST · строки 39–41

```
40 Записывает в self.__hierarchy значение None
41 Записывает в self.__key значение unreal.RigElementKey()
```

<a id="sym-2106951"></a>

## rename

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 45 · function

```
str rename(self, name: str)
```

AST · строки 45–52

```
46 Если not self.is_valid()
47   Возвращает False
48 Записывает в new_key значение self.__hierarchy.get_core_controller().rename_element(self.get_key(), name)
49 Если new_key.export_text() == self.get_key().export_text()
50   Возвращает False
51 Записывает в self.__key значение new_key
52 Возвращает self.get_name()
```

<a id="sym-2106952"></a>

## get_hierarchy

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 55 · function

```
get_hierarchy(self)
```

AST · строки 55–56

```
56 Возвращает self.__hierarchy
```

<a id="sym-2106953"></a>

## get_key

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 59 · function

```
get_key(self)
```

AST · строки 59–60

```
60 Возвращает self.__key
```

<a id="sym-2106954"></a>

## _get_element

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 64 · function

```
_get_element(self, element_or_key)
```

AST · строки 64–69

```
65 Если type(element_or_key) is unreal.RigElementKey
66   Возвращает element_wrapper(self, key)
67 Если type(element_or_key) is element_wrapper
68   Возвращает element_or_key
69 Выбрасывает исключение — raise Exception('Passed element_or_key is neither an unreal.RigElementKey nor an element_wrapper')
```

<a id="sym-2106955"></a>

## _get_key

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 73 · function

```
_get_key(self, element_or_key)
```

AST · строки 73–78

```
74 Если type(element_or_key) is unreal.RigElementKey
75   Возвращает element_or_key
76 Если type(element_or_key) is element_wrapper
77   Возвращает element_or_key.get_key()
78 Выбрасывает исключение — raise Exception('Passed element_or_key is neither an unreal.RigElementKey nor an element_wrapper')
```

<a id="sym-2106956"></a>

## get_name

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 81 · function

```
get_name(self)
```

AST · строки 81–82

```
82 Возвращает self.get_key().name
```

<a id="sym-2106957"></a>

## get_display_name

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 85 · function

```
get_display_name(self)
```

AST · строки 85–93

```
86 Если not self.is_valid()
87   Возвращает None
88 Если self.get_type() == unreal.RigElementType.CONTROL
89   Записывает в settings значение self.get_control_settings()
90   Вызывает print(settings)
91   Если not settings.display_name is None and not settings.display_name.is_none()
92     Возвращает settings.display_name
93 Возвращает self.get_name()
```

<a id="sym-2106958"></a>

## get_type

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 96 · function

```
get_type(self)
```

AST · строки 96–97

```
97 Возвращает self.get_key().type
```

<a id="sym-2106959"></a>

## get_parent

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 100 · function

```
object get_parent(self)
```

AST · строки 100–106

```
101 Если not self.is_valid()
102   Возвращает None
103 Записывает в parent_key значение self.__hierarchy.get_core_hierarchy().get_first_parent(self.__key)
104 Если parent_key.type == unreal.RigElementType.NONE
105   Возвращает None
106 Возвращает element_wrapper(self.__hierarchy, parent_key)
```

<a id="sym-2106960"></a>

## get_parents

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 109 · function

```
list get_parents(self)
```

AST · строки 109–116

```
110 Если not self.is_valid()
111   Возвращает []
112 Записывает в parent_keys значение self.__hierarchy.get_core_hierarchy().get_parents(self.__key)
113 Записывает в parents значение []
114 Цикл — for parent_key in parent_keys
115   Обновляет parents операцией += с [element_wrapper(self.__hierarchy, parent_key)]
116 Возвращает parents
```

<a id="sym-2106961"></a>

## set_parent

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 119 · function

```
bool set_parent(self, parent, maintain_global: bool = True)
```

AST · строки 119–125

```
120 Если not self.is_valid()
121   Возвращает False
122 Записывает в parent значение element_wrapper._get_element(parent)
123 Если not self.get_hierarchy() == parent.get_hierarchy()
124   Возвращает False
125 Возвращает self.__hierarchy.get_core_controller().set_parent(self.get_key(), parent.get_key(), maintain_global)
```

<a id="sym-2106962"></a>

## add_parent

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 128 · function

```
bool add_parent(self, parent, weight: float = 0.0, maintain_global: bool = True)
```

AST · строки 128–134

```
129 Если not self.is_valid()
130   Возвращает False
131 Записывает в parent значение element_wrapper._get_element(parent)
132 Если not self.get_hierarchy() == parent.get_hierarchy()
133   Возвращает False
134 Возвращает self.__hierarchy.get_core_controller().add_parent(self.get_key(), parent.get_key(), weight, maintain_global)
```

<a id="sym-2106963"></a>

## remove_parent

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 137 · function

```
bool remove_parent(self, parent, maintain_global: bool = True)
```

AST · строки 137–143

```
138 Если not self.is_valid()
139   Возвращает False
140 Записывает в parent значение element_wrapper._get_element(parent)
141 Если not self.get_hierarchy() == parent.get_hierarchy()
142   Возвращает False
143 Возвращает self.__hierarchy.get_core_controller().remove_parent(self.get_key(), parent.get_key(), maintain_global)
```

<a id="sym-2106964"></a>

## get_parent_weight

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 146 · function

```
unreal.RigElementWeight get_parent_weight(self, parent, initial: bool = False)
```

AST · строки 146–152

```
147 Если not self.is_valid()
148   Возвращает None
149 Записывает в parent значение element_wrapper._get_element(parent)
150 Если not self.get_hierarchy() == parent.get_hierarchy()
151   Возвращает None
152 Возвращает self.__hierarchy.get_core_hierarchy().get_parent_weight(self.__key, parent.get_key(), initial)
```

<a id="sym-2106965"></a>

## set_parent_weight

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 155 · function

```
set_parent_weight(self, parent, weight: unreal.RigElementWeight, initial: bool = False)
```

AST · строки 155–161

```
156 Если not self.is_valid()
157   Завершает вызов без значения
158 Записывает в parent значение element_wrapper._get_element(parent)
159 Если not self.get_hierarchy() == parent.get_hierarchy()
160   Завершает вызов без значения
161 Вызывает self.__hierarchy.get_core_hierarchy().set_parent_weight(self.__key, parent.get_key(), weight, initial)
```

<a id="sym-2106966"></a>

## get_children

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 164 · function

```
list get_children(self)
```

AST · строки 164–171

```
165 Если not self.is_valid()
166   Возвращает []
167 Записывает в child_keys значение self.__hierarchy.get_core_hierarchy().get_children(self.__key)
168 Записывает в children значение []
169 Цикл — for child_key in child_keys
170   Обновляет children операцией += с [element_wrapper(self.__hierarchy, child_key)]
171 Возвращает children
```

<a id="sym-2106967"></a>

## get_local_transform

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 174 · function

```
get_local_transform(self, initial: bool = False)
```

AST · строки 174–177

```
175 Если not self.is_valid()
176   Возвращает None
177 Возвращает self.__hierarchy.get_core_hierarchy().get_local_transform(self.__key, initial)
```

<a id="sym-2106968"></a>

## set_local_transform

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 180 · function

```
set_local_transform(self, transform: unreal.Transform, initial: bool = False)
```

AST · строки 180–183

```
181 Если not self.is_valid() or transform is None
182   Завершает вызов без значения
183 Вызывает self.__hierarchy.get_core_hierarchy().set_local_transform(self.__key, transform, initial)
```

<a id="sym-2106969"></a>

## get_global_transform

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 186 · function

```
get_global_transform(self, initial: bool = False)
```

AST · строки 186–189

```
187 Если not self.is_valid()
188   Возвращает None
189 Возвращает self.__hierarchy.get_core_hierarchy().get_global_transform(self.__key, initial)
```

<a id="sym-2106970"></a>

## set_global_transform

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 192 · function

```
set_global_transform(self, transform: unreal.Transform, initial: bool = False)
```

AST · строки 192–195

```
193 Если not self.is_valid() or transform is None
194   Завершает вызов без значения
195 Вызывает self.__hierarchy.get_core_hierarchy().set_global_transform(self.__key, transform, initial)
```

<a id="sym-2106971"></a>

## get_offset_transform

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 198 · function

```
get_offset_transform(self, initial: bool = False)
```

AST · строки 198–203

```
199 Если not self.is_valid()
200   Возвращает None
201 Если not self.get_type() == unreal.RigElementType.CONTROL
202   Выбрасывает исключение — raise Exception('Calling get_offset_transform on element '+str(self)+', this is only valid for controls.')
203 Возвращает self.__hierarchy.get_core_hierarchy().get_control_offset_transform(self.__key, initial)
```

<a id="sym-2106972"></a>

## set_offset_transform

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 206 · function

```
set_offset_transform(self, transform: unreal.Transform, initial: bool = False)
```

AST · строки 206–211

```
207 Если not self.is_valid() or transform is None
208   Завершает вызов без значения
209 Если not self.get_type() == unreal.RigElementType.CONTROL
210   Выбрасывает исключение — raise Exception('Calling set_offset_transform on element '+str(self)+', this is only valid for controls.')
211 Вызывает self.__hierarchy.get_core_hierarchy().set_control_offset_transform(self.__key, transform, initial)
```

<a id="sym-2106973"></a>

## get_shape_transform

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 214 · function

```
get_shape_transform(self, initial: bool = False)
```

AST · строки 214–219

```
215 Если not self.is_valid()
216   Возвращает None
217 Если not self.get_type() == unreal.RigElementType.CONTROL
218   Выбрасывает исключение — raise Exception('Calling get_shape_transform on element '+str(self)+', this is only valid for controls.')
219 Возвращает self.__hierarchy.get_core_hierarchy().get_control_shape_transform(self.__key, initial)
```

<a id="sym-2106974"></a>

## set_shape_transform

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 222 · function

```
set_shape_transform(self, transform: unreal.Transform, initial: bool = False)
```

AST · строки 222–227

```
223 Если not self.is_valid() or transform is None
224   Завершает вызов без значения
225 Если not self.get_type() == unreal.RigElementType.CONTROL
226   Выбрасывает исключение — raise Exception('Calling set_shape_transform on element '+str(self)+', this is only valid for controls.')
227 Вызывает self.__hierarchy.get_core_hierarchy().set_control_shape_transform(self.__key, transform, initial)
```

<a id="sym-2106975"></a>

## get_control_value

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 230 · function

```
get_control_value(self, value_type: unreal.RigControlValueType = unreal.RigControlValueType.CURRENT)
```

AST · строки 230–237

```
231 Если not self.is_valid()
232   Возвращает None
233 Если not self.get_type() == unreal.RigElementType.CONTROL
234   Выбрасывает исключение — raise Exception('Calling get_control_value on element '+str(self)+', this is only valid for controls.')
235 Записывает в settings значение self.get_control_settings()
236 Записывает в control_value значение self.__hierarchy.get_core_hierarchy().get_control_value(self.__key, value_type)
237 Возвращает hierarchy_wrapper_utils.control_value_to_python_value(control_value, settings.control_type)
```

<a id="sym-2106976"></a>

## set_control_value

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 240 · function

```
set_control_value(self, value, value_type: unreal.RigControlValueType = unreal.RigControlValueType.CURRENT)
```

AST · строки 240–252

```
241 Если not self.is_valid()
242   Завершает вызов без значения
243 Если not self.get_type() == unreal.RigElementType.CONTROL
244   Выбрасывает исключение — raise Exception('Calling get_control_value on element '+str(self)+', this is only valid for controls.')
245 Записывает в settings значение self.get_control_settings()
246 Записывает в control_value значение hierarchy_wrapper_utils.python_value_to_control_value(value)
247 Если control_value is None
248   Выбрасывает исключение — raise Exception('Invalid control value '+str(value))
249 Записывает в control_type значение hierarchy_wrapper_utils.python_value_to_control_type(value)
250 Если not control_type == settings.control_type
251   Выбрасывает исключение — raise Exception('Type of value ' + str(control_type) + ' does not match settings.control_type ' + str(settings.control_type))
252 Вызывает self.__hierarchy.get_core_hierarchy().set_control_value(self.__key, control_value, value_type)
```

<a id="sym-2106977"></a>

## get_control_settings

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 255 · function

```
unreal.RigControlSettings get_control_settings(self)
```

AST · строки 255–260

```
256 Если not self.is_valid()
257   Возвращает None
258 Если not self.get_type() == unreal.RigElementType.CONTROL
259   Выбрасывает исключение — raise Exception('Calling get_shape_transform on element '+str(self)+', this is only valid for controls.')
260 Возвращает self.__hierarchy.get_core_controller().get_control_settings(self.get_key())
```

<a id="sym-2106978"></a>

## set_control_settings

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 263 · function

```
unreal.RigControlSettings set_control_settings(self, settings: unreal.RigControlSettings)
```

AST · строки 263–268

```
264 Если not self.is_valid() or settings is None
265   Возвращает None
266 Если not self.get_type() == unreal.RigElementType.CONTROL
267   Выбрасывает исключение — raise Exception('Calling get_shape_transform on element '+str(self)+', this is only valid for controls.')
268 Вызывает self.__hierarchy.get_core_controller().set_control_settings(self.get_key(), settings)
```

<a id="sym-2106979"></a>

## get_animation_channels

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 271 · function

```
list get_animation_channels(self)
```

AST · строки 271–278

```
272 Если not self.is_valid()
273   Возвращает None
274 Возвращает list(filter( \ lambda child: ( \ child.get_type() == unreal.RigElementType.CONTROL and \ child.get_control_settings().animation_type == unreal.RigControlAnimationType.ANIMATION_CHANNEL \ ), self.get_children()))
```

<a id="sym-2106980"></a>

## __init__

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 288 · function

```
__init__(self, hierarchy_or_blueprint)
```

AST · строки 288–297

```
290 Если type(hierarchy_or_blueprint) is unreal.RigHierarchy
291   Записывает в self.__hierarchy значение hierarchy_or_blueprint
292 Иначе, если type(hierarchy_or_blueprint) is unreal.ControlRigBlueprint
293   Записывает в self.__hierarchy значение hierarchy_or_blueprint.get_hierarchy()
294 Иначе
295   Выбрасывает исключение — raise Exception('hierarchy_or_blueprint needs to be a RigHierarchy or a ControlRigBlueprint')
297 Записывает в self.__controller значение self.__hierarchy.get_controller()
```

<a id="sym-2106981"></a>

## __eq__

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 299 · function

```
__eq__(self, other)
```

AST · строки 299–300

```
300 Возвращает self.get_core_hierarchy() == other.get_core_hierarchy()
```

<a id="sym-2106982"></a>

## __ne__

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 302 · function

```
__ne__(self, other)
```

AST · строки 302–303

```
303 Возвращает not self.__eq__(other)
```

<a id="sym-2106983"></a>

## is_valid

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 306 · function

```
is_valid(self)
```

AST · строки 306–308

```
307 Возвращает not self.__hierarchy is None and \ not self.__controller is None
```

<a id="sym-2106984"></a>

## get_core_hierarchy

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 311 · function

```
unreal.RigHierarchy get_core_hierarchy(self)
```

AST · строки 311–312

```
312 Возвращает self.__hierarchy
```

<a id="sym-2106985"></a>

## get_core_controller

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 315 · function

```
unreal.RigHierarchyController get_core_controller(self)
```

AST · строки 315–316

```
316 Возвращает self.__controller
```

<a id="sym-2106986"></a>

## get_elements

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 319 · function

```
list get_elements(self)
```

AST · строки 319–326

```
320 Если not self.is_valid()
321   Возвращает []
322 Записывает в keys значение self.__hierarchy.get_all_keys(True)
323 Записывает в elements значение []
324 Цикл — for key in keys
325   Обновляет elements операцией += с [element_wrapper(self, key)]
326 Возвращает elements
```

<a id="sym-2106987"></a>

## contains_element

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 329 · function

```
bool contains_element(self, key: unreal.RigElementKey)
```

AST · строки 329–332

```
330 Если not self.is_valid() or key is None
331   Возвращает False
332 Возвращает self.__hierarchy.contains(key)
```

<a id="sym-2106988"></a>

## get_element

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 335 · function

```
object get_element(self, key: unreal.RigElementKey)
```

AST · строки 335–338

```
336 Если not self.contains_element(key)
337   Возвращает None
338 Возвращает element_wrapper(self, key)
```

<a id="sym-2106989"></a>

## add_bone

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 341 · function

```
object add_bone(self, name: str, parent = None, transform: unreal.Transform = unreal.Transform(), transform_is_global: bool = True)
```

AST · строки 341–348

```
342 Если not self.is_valid()
343   Возвращает None
344 Если parent is None
345   Записывает в parent значение element_wrapper()
346 Записывает в parent значение element_wrapper._get_element(parent)
347 Записывает в key значение self.__controller.add_bone(name, parent.get_key(), transform, transform_is_global)
348 Возвращает element_wrapper(self, key)
```

<a id="sym-2106990"></a>

## add_control

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 351 · function

```
object add_control(self, name: str, parent = None, settings: unreal.RigControlSettings = unreal.RigControlSettings(), value = None, offset_transform: unreal.Transform = unreal.Transform(), shape_transform: unreal.Transform = unreal.Transform())
```

AST · строки 351–369

```
352 Если not self.is_valid()
353   Возвращает None
354 Если parent is None
355   Записывает в parent значение element_wrapper()
356 Записывает в parent значение element_wrapper._get_element(parent)
357 Если value is None
358   Записывает в value значение hierarchy_wrapper_utils.get_default_control_value(settings.control_type)
359 Записывает в control_type значение hierarchy_wrapper_utils.python_value_to_control_type(value)
360 Если not control_type == settings.control_type
361   Выбрасывает исключение — raise Exception('Type of value ' + str(control_type) + ' does not match settings.control_type ' + str(settings.control_type))
362 Записывает в control_value значение hierarchy_wrapper_utils.python_value_to_control_value(value)
363 Если control_value is None
364   Выбрасывает исключение — raise Exception('Provided value is not compatible (needs to be bool, float, int, Vector2D, Vector, Rotator or EulerTransform')
365 Записывает в key значение self.__controller.add_control(name, parent.get_key(), settings, control_value)
366 Записывает в element значение element_wrapper(self, key)
367 Вызывает element.set_offset_transform(offset_transform, True)
368 Вызывает element.set_shape_transform(shape_transform, True)
369 Возвращает element
```

<a id="sym-2106991"></a>

## add_null

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 372 · function

```
object add_null(self, name: str, parent = None, transform: unreal.Transform = unreal.Transform(), transform_is_global: bool = True)
```

AST · строки 372–379

```
373 Если not self.is_valid()
374   Возвращает None
375 Если parent is None
376   Записывает в parent значение element_wrapper()
377 Записывает в parent значение element_wrapper._get_element(parent)
378 Записывает в key значение self.__controller.add_null(name, parent.get_key(), transform, transform_is_global)
379 Возвращает element_wrapper(self, key)
```

<a id="sym-2106992"></a>

## remove_element

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 382 · function

```
bool remove_element(self, element)
```

AST · строки 382–391

```
383 Если not self.is_valid()
384   Возвращает False
385 Записывает в key значение element_wrapper._get_key(element)
386 Если not self.contains_element(key)
387   Возвращает False
388 Если self.__controller.remove_element(key)
389   Вызывает element.reset()
390   Возвращает True
391 Возвращает False
```

<a id="sym-2106993"></a>

## get_default_control_value

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 396 · function

```
get_default_control_value(self, value_type: unreal.RigControlType)
```

AST · строки 396–412

```
397 Если value_type is unreal.RigControlType.BOOL
398   Возвращает False
399 Если value_type is unreal.RigControlType.FLOAT
400   Возвращает 0.0
401 Если value_type is unreal.RigControlType.INTEGER
402   Возвращает 0
403 Если value_type is unreal.RigControlType.VECTOR2D
404   Возвращает unreal.Vector2D()
405 Если value_type is unreal.RigControlType.POSITION or \ value_type is unreal.RigControlType.SCALE
407   Возвращает unreal.Vector()
408 Если value_type is unreal.RigControlType.ROTATOR
409   Возвращает unreal.Rotator()
410 Если value_type is unreal.RigControlType.EULER_TRANSFORM
411   Возвращает unreal.EulerTransform()
412 Возвращает None
```

<a id="sym-2106994"></a>

## control_value_to_python_value

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 415 · function

```
control_value_to_python_value(self, value: unreal.RigControlValue, value_type: unreal.RigControlType)
```

AST · строки 415–433

```
416 Если value is None
417   Возвращает get_default_control_value(value_type)
418 Если value_type is unreal.RigControlType.BOOL
419   Возвращает unreal.RigHierarchy.get_bool_from_control_value(value)
420 Если value_type is unreal.RigControlType.FLOAT
421   Возвращает unreal.RigHierarchy.get_float_from_control_value(value)
422 Если value_type is unreal.RigControlType.INTEGER
423   Возвращает unreal.RigHierarchy.get_int_from_control_value(value)
424 Если value_type is unreal.RigControlType.VECTOR2D
425   Возвращает unreal.RigHierarchy.get_vector2d_from_control_value(value)
426 Если value_type is unreal.RigControlType.POSITION or \ value_type is unreal.RigControlType.SCALE
428   Возвращает unreal.RigHierarchy.get_vector_from_control_value(value)
429 Если value_type is unreal.RigControlType.ROTATOR
430   Возвращает unreal.RigHierarchy.get_rotator_from_control_value(value)
431 Если value_type is unreal.RigControlType.EULER_TRANSFORM
432   Возвращает unreal.RigHierarchy.get_euler_transform_from_control_value(value)
433 Возвращает None
```

<a id="sym-2106995"></a>

## python_value_to_control_value

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 436 · function

```
unreal.RigControlValue python_value_to_control_value(self, value)
```

AST · строки 436–451

```
437 Если type(value) is bool
438   Возвращает unreal.RigHierarchy.make_control_value_from_bool(value)
439 Если type(value) is float
440   Возвращает unreal.RigHierarchy.make_control_value_from_float(value)
441 Если type(value) is int
442   Возвращает unreal.RigHierarchy.make_control_value_from_int(value)
443 Если type(value) is unreal.Vector2D
444   Возвращает unreal.RigHierarchy.make_control_value_from_vector2d(value)
445 Если type(value) is unreal.Vector
446   Возвращает unreal.RigHierarchy.make_control_value_from_vector(value)
447 Если type(value) is unreal.Rotator
448   Возвращает unreal.RigHierarchy.make_control_value_from_rotator(value)
449 Если type(value) is unreal.EulerTransform
450   Возвращает unreal.RigHierarchy.make_control_value_from_euler_transform(value)
451 Возвращает None
```

<a id="sym-2106996"></a>

## python_value_to_control_type

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/__init__.py, строка 454 · function

```
unreal.RigControlValue python_value_to_control_type(self, value)
```

AST · строки 454–469

```
455 Если type(value) is bool
456   Возвращает unreal.RigControlType.BOOL
457 Если type(value) is float
458   Возвращает unreal.RigControlType.FLOAT
459 Если type(value) is int
460   Возвращает unreal.RigControlType.INTEGER
461 Если type(value) is unreal.Vector2D
462   Возвращает unreal.RigControlType.VECTOR2D
463 Если type(value) is unreal.Vector
464   Возвращает unreal.RigControlType.POSITION
465 Если type(value) is unreal.Rotator
466   Возвращает unreal.RigControlType.ROTATOR
467 Если type(value) is unreal.EulerTransform
468   Возвращает unreal.RigControlType.EULER_TRANSFORM
469 Возвращает None
```

<a id="sym-2106997"></a>

## setup_menus

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/add_controls_for_selected.py, строка 30 · function

```
setup_menus()
```

AST · строки 30–42

```
31 Операция — '''Creates the menu entry and adds to Right Click Context Menu on Rig Hierarchy'''
32 Если hasattr(unreal, 'ControlRigBlueprintLibrary')
33   Вызывает unreal.ControlRigBlueprintLibrary.setup_all_editor_menus()
35 Записывает в menu значение tool_menus.extend_menu("ControlRigEditor.RigHierarchy.ContextMenu.NewElement")
37 Вызывает menu.add_section("Python", "Python", insert_type=unreal.ToolMenuInsertType.AFTER)
38 Записывает в entry значение add_controls_for_selected()
39 Вызывает entry.init_entry(menu_owner, "ControlRigEditor.RigHierarchy.ContextMenu.NewElement", "Python", "AddControlsForSelected", "Add Controls For Selected")
42 Вызывает menu.add_menu_entry_object(entry)
```

<a id="sym-2106998"></a>

## _post_init

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/add_controls_for_selected.py, строка 61 · function

```
_post_init(self)
```

AST · строки 61–65

```
62 Операция — '''Set default class values after initialization'''
63 Записывает в self.output_format значение ControlOutputFormat.HIERARCHY
64 Записывает в self.suffix значение "_ctrl"
65 Записывает в self.invoke_settings_with_alt значение False
```

<a id="sym-2106999"></a>

## get_label

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/add_controls_for_selected.py, строка 79 · function

```
get_label(self, context)
```

AST · строки 79–90

```
80 Операция — '''
    Override function for label of menu entry item

    With Alt button down, a different label will display
    '''
85 Записывает в control_rig_context значение context.find_by_class( unreal.ControlRigContextMenuContext)
87 Если control_rig_context.is_alt_down()
88   Возвращает "Add Controls For Selected Options"
89 Иначе
90   Возвращает "Add Controls For Selected"
```

<a id="sym-2107000"></a>

## get_tool_tip

Plugins/Animation/ControlRig/Content/Python/RigHierarchy/add_controls_for_selected.py, строка 93 · function

```
get_tool_tip(self, context)
```

AST · строки 93–95

```
94 Операция — '''Override function for tool tip hover text'''
95 Возвращает "Add Controls from selected Bones, Alt+Click to access additional settings\nPython Script found in: Engine/Plugins/Animation/ControlRig/Content/Python/RigHierarchy"
```

