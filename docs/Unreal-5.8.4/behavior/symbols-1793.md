# Записи 1792001–1793000

[По модулям](README.md) · [Предыдущий том](symbols-1792.md) · [Следующий том](symbols-1794.md)

<a id="sym-1792001"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 62 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::ptrue(const Packet8cf & a)
```

Границы Ctags · строки 62–62

```
62 Возвращает Packet8cf(ptrue(Packet16f(a.v)))
```

<a id="sym-1792002"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 63 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::padd(const Packet8cf & a,const Packet8cf & b)
```

Границы Ctags · строки 63–63

```
63 Возвращает Packet8cf(_mm512_add_ps(a.v,b.v))
```

<a id="sym-1792003"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 64 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::psub(const Packet8cf & a,const Packet8cf & b)
```

Границы Ctags · строки 64–64

```
64 Возвращает Packet8cf(_mm512_sub_ps(a.v,b.v))
```

<a id="sym-1792004"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 65 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::pnegate(const Packet8cf & a)
```

AST · строки 65–68

```
67 Возвращает Packet8cf(pnegate(a.v))
```

<a id="sym-1792005"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 69 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::pconj(const Packet8cf & a)
```

AST · строки 69–75

```
71 Объявляет — const __m512 mask = _mm512_castsi512_ps(_mm512_setr_epi32( 0x00000000,0x80000000,0x00000000,0x80000000,0x00000000,0x80000000,0x00000000,0x80000000, 0x00000000,0x80000000,0x00000000,0x80000000,0x00000000,0x80000000,0x00000000,0x80000000));
74 Возвращает Packet8cf(pxor(a.v,mask))
```

<a id="sym-1792006"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 77 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::pmul(const Packet8cf & a,const Packet8cf & b)
```

Границы Ctags · строки 77–81

```
79 Объявляет — __m512 tmp2 = _mm512_mul_ps(_mm512_movehdup_ps(a.v), _mm512_permute_ps(b.v, _MM_SHUFFLE(2,3,0,1)));
80 Возвращает Packet8cf(_mm512_fmaddsub_ps(_mm512_moveldup_ps(a.v), b.v, tmp2))
```

<a id="sym-1792007"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 83 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::pand(const Packet8cf & a,const Packet8cf & b)
```

Границы Ctags · строки 83–83

```
83 Возвращает Packet8cf(pand(a.v,b.v))
```

<a id="sym-1792008"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 84 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::por(const Packet8cf & a,const Packet8cf & b)
```

Границы Ctags · строки 84–84

```
84 Возвращает Packet8cf(por(a.v,b.v))
```

<a id="sym-1792009"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 85 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::pxor(const Packet8cf & a,const Packet8cf & b)
```

Границы Ctags · строки 85–85

```
85 Возвращает Packet8cf(pxor(a.v,b.v))
```

<a id="sym-1792010"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 86 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::pandnot(const Packet8cf & a,const Packet8cf & b)
```

Границы Ctags · строки 86–86

```
86 Возвращает Packet8cf(pandnot(a.v,b.v))
```

<a id="sym-1792011"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 89 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::pcmp_eq(const Packet8cf & a,const Packet8cf & b)
```

AST · строки 89–92

```
90 Объявляет — __m512 eq = pcmp_eq<Packet16f>(a.v, b.v);
91 Возвращает Packet8cf(pand(eq, _mm512_permute_ps(eq, 0xB1)))
```

<a id="sym-1792012"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 94 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::pload(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 94–94

```
94 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet8cf(pload<Packet16f>(&numext::real_ref(*from)));
```

<a id="sym-1792013"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 95 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::ploadu(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 95–95

```
95 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet8cf(ploadu<Packet16f>(&numext::real_ref(*from)));
```

<a id="sym-1792014"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 98 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::pset1(const std::complex<float> & from)
```

Границы Ctags · строки 98–101

```
100 Возвращает Packet8cf(_mm512_castpd_ps(pload1<Packet8d>((const double*)(const void*)&from)))
```

<a id="sym-1792015"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 103 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::ploaddup(const std::complex<float> * from)
```

Границы Ctags · строки 103–106

```
105 Возвращает Packet8cf( _mm512_castpd_ps( ploaddup<Packet8d>((const double*)(const void*)from )) )
```

<a id="sym-1792016"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 107 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::ploadquad(const std::complex<float> * from)
```

AST · строки 107–110

```
109 Возвращает Packet8cf( _mm512_castpd_ps( ploadquad<Packet8d>((const double*)(const void*)from )) )
```

<a id="sym-1792017"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 112 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<float> * to,const Packet8cf & from)
```

AST · строки 112–112

```
112 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore(&numext::real_ref(*to), from.v);
```

<a id="sym-1792018"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 113 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<float> * to,const Packet8cf & from)
```

AST · строки 113–113

```
113 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu(&numext::real_ref(*to), from.v);
```

<a id="sym-1792019"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 115 · function

```
EIGEN_DEVICE_FUNC Packet8cf Eigen::internal::pgather(const std::complex<float> * from,Index stride)
```

Границы Ctags · строки 115–118

```
117 Возвращает Packet8cf(_mm512_castpd_ps(pgather<double,Packet8d>((const double*)(const void*)from, stride)))
```

<a id="sym-1792020"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 120 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<float> * to,const Packet8cf & from,Index stride)
```

AST · строки 120–123

```
122 Вызывает pscatter((double*)(void*)to, _mm512_castps_pd(from.v), stride)
```

<a id="sym-1792021"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 125 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::pfirst(const Packet8cf & a)
```

Границы Ctags · строки 125–128

```
127 Возвращает pfirst(Packet2cf(_mm512_castps512_ps128(a.v)))
```

<a id="sym-1792022"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 130 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::preverse(const Packet8cf & a)
```

AST · строки 130–134

```
131 Возвращает Packet8cf(_mm512_castsi512_ps( _mm512_permutexvar_epi64( _mm512_set_epi32(0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6, 0, 7), _mm512_castps_si512(a.v))))
```

<a id="sym-1792023"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 136 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux(const Packet8cf & a)
```

Границы Ctags · строки 136–140

```
138 Возвращает predux(padd(Packet4cf(extract256<0>(a.v)), Packet4cf(extract256<1>(a.v))))
```

<a id="sym-1792024"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 142 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux_mul(const Packet8cf & a)
```

Границы Ctags · строки 142–146

```
144 Возвращает predux_mul(pmul(Packet4cf(extract256<0>(a.v)), Packet4cf(extract256<1>(a.v))))
```

<a id="sym-1792025"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 149 · function

```
EIGEN_STRONG_INLINE Packet4cf Eigen::internal::predux_half_dowto4(const Packet8cf & a)
```

AST · строки 149–154

```
150 Объявляет — __m256 lane0 = extract256<0>(a.v);
151 Объявляет — __m256 lane1 = extract256<1>(a.v);
152 Объявляет — __m256 res = _mm256_add_ps(lane0, lane1);
153 Возвращает Packet4cf(res)
```

<a id="sym-1792026"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 156 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet8cf,Packet16f)
```

Границы Ctags · строки 156–165

```
160 Объявляет — Packet8cf num = pmul(a, pconj(b));
161 Объявляет — __m512 tmp = _mm512_mul_ps(b.v, b.v);
162 Объявляет — __m512 tmp2 = _mm512_shuffle_ps(tmp,tmp,0xB1);
163 Объявляет — __m512 denom = _mm512_add_ps(tmp, tmp2);
164 Возвращает Packet8cf(_mm512_div_ps(num.v, denom))
```

<a id="sym-1792027"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 167 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::pcplxflip(const Packet8cf & x)
```

AST · строки 167–170

```
169 Возвращает Packet8cf(_mm512_shuffle_ps(x.v, x.v, _MM_SHUFFLE(2, 3, 0 ,1)))
```

<a id="sym-1792028"></a>

## Eigen::internal::Packet4cd::Packet4cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 175 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet4cd::Packet4cd()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-1792029"></a>

## Eigen::internal::Packet4cd::Packet4cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 176 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet4cd::Packet4cd(const __m512d & a)
```

Границы Ctags · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1792030"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 217 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::padd(const Packet4cd & a,const Packet4cd & b)
```

Границы Ctags · строки 217–217

```
217 Возвращает Packet4cd(_mm512_add_pd(a.v,b.v))
```

<a id="sym-1792031"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 218 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::psub(const Packet4cd & a,const Packet4cd & b)
```

Границы Ctags · строки 218–218

```
218 Возвращает Packet4cd(_mm512_sub_pd(a.v,b.v))
```

<a id="sym-1792032"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 219 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::pnegate(const Packet4cd & a)
```

AST · строки 219–219

```
219 Возвращает Packet4cd(pnegate(a.v))
```

<a id="sym-1792033"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 220 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::pconj(const Packet4cd & a)
```

AST · строки 220–226

```
222 Объявляет — const __m512d mask = _mm512_castsi512_pd( _mm512_set_epi32(0x80000000,0x0,0x0,0x0,0x80000000,0x0,0x0,0x0, 0x80000000,0x0,0x0,0x0,0x80000000,0x0,0x0,0x0));
225 Возвращает Packet4cd(pxor(a.v,mask))
```

<a id="sym-1792034"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 228 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::pmul(const Packet4cd & a,const Packet4cd & b)
```

Границы Ctags · строки 228–235

```
230 Объявляет — __m512d tmp1 = _mm512_shuffle_pd(a.v,a.v,0x0);
231 Объявляет — __m512d tmp2 = _mm512_shuffle_pd(a.v,a.v,0xFF);
232 Объявляет — __m512d tmp3 = _mm512_shuffle_pd(b.v,b.v,0x55);
233 Объявляет — __m512d odd = _mm512_mul_pd(tmp2, tmp3);
234 Возвращает Packet4cd(_mm512_fmaddsub_pd(tmp1, b.v, odd))
```

<a id="sym-1792035"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 237 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::ptrue(const Packet4cd & a)
```

Границы Ctags · строки 237–237

```
237 Возвращает Packet4cd(ptrue(Packet8d(a.v)))
```

<a id="sym-1792036"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 238 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::pand(const Packet4cd & a,const Packet4cd & b)
```

Границы Ctags · строки 238–238

```
238 Возвращает Packet4cd(pand(a.v,b.v))
```

<a id="sym-1792037"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 239 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::por(const Packet4cd & a,const Packet4cd & b)
```

Границы Ctags · строки 239–239

```
239 Возвращает Packet4cd(por(a.v,b.v))
```

<a id="sym-1792038"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 240 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::pxor(const Packet4cd & a,const Packet4cd & b)
```

Границы Ctags · строки 240–240

```
240 Возвращает Packet4cd(pxor(a.v,b.v))
```

<a id="sym-1792039"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 241 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::pandnot(const Packet4cd & a,const Packet4cd & b)
```

Границы Ctags · строки 241–241

```
241 Возвращает Packet4cd(pandnot(a.v,b.v))
```

<a id="sym-1792040"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 244 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::pcmp_eq(const Packet4cd & a,const Packet4cd & b)
```

AST · строки 244–247

```
245 Объявляет — __m512d eq = pcmp_eq<Packet8d>(a.v, b.v);
246 Возвращает Packet4cd(pand(eq, _mm512_permute_pd(eq, 0x55)))
```

<a id="sym-1792041"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 249 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::pload(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 249–250

```
250 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet4cd(pload<Packet8d>((const double*)from));
```

<a id="sym-1792042"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 251 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::ploadu(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 251–252

```
252 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet4cd(ploadu<Packet8d>((const double*)from));
```

<a id="sym-1792043"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 254 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::pset1(const std::complex<double> & from)
```

Границы Ctags · строки 254–261

```
256 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
257   Возвращает Packet4cd(_mm512_broadcast_f64x2(pset1<Packet1cd>(from).v))
258   Ветка препроцессора — #else
259     Возвращает Packet4cd(_mm512_castps_pd(_mm512_broadcast_f32x4( _mm_castpd_ps(pset1<Packet1cd>(from).v))))
```

<a id="sym-1792044"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 263 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::ploaddup(const std::complex<double> * from)
```

Границы Ctags · строки 263–266

```
264 Возвращает Packet4cd(_mm512_insertf64x4( _mm512_castpd256_pd512(ploaddup<Packet2cd>(from).v), ploaddup<Packet2cd>(from+1).v, 1))
```

<a id="sym-1792045"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 268 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<double> * to,const Packet4cd & from)
```

AST · строки 268–268

```
268 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore((double*)to, from.v);
```

<a id="sym-1792046"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 269 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<double> * to,const Packet4cd & from)
```

AST · строки 269–269

```
269 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu((double*)to, from.v);
```

<a id="sym-1792047"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 271 · function

```
EIGEN_DEVICE_FUNC Packet4cd Eigen::internal::pgather(const std::complex<double> * from,Index stride)
```

Границы Ctags · строки 271–276

```
273 Возвращает Packet4cd(_mm512_insertf64x4(_mm512_castpd256_pd512( _mm256_insertf128_pd(_mm256_castpd128_pd256(ploadu<Packet1cd>(from+0*stride).v), ploadu<Packet1cd>(from+1*stride).v,1)), _mm256_insertf128_pd(_mm256_castpd128_pd256(ploadu<Packet1cd>(from+2*stride).v), ploadu<Packet1cd>(from+3*stride).v,1), 1))
```

<a id="sym-1792048"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 278 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<double> * to,const Packet4cd & from,Index stride)
```

AST · строки 278–286

```
280 Объявляет — __m512i fromi = _mm512_castpd_si512(from.v);
281 Объявляет — double* tod = (double*)(void*)to;
282 Вызывает _mm_storeu_pd(tod+0*stride, _mm_castsi128_pd(_mm512_extracti32x4_epi32(fromi,0)) )
283 Вызывает _mm_storeu_pd(tod+2*stride, _mm_castsi128_pd(_mm512_extracti32x4_epi32(fromi,1)) )
284 Вызывает _mm_storeu_pd(tod+4*stride, _mm_castsi128_pd(_mm512_extracti32x4_epi32(fromi,2)) )
285 Вызывает _mm_storeu_pd(tod+6*stride, _mm_castsi128_pd(_mm512_extracti32x4_epi32(fromi,3)) )
```

<a id="sym-1792049"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 288 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::pfirst(const Packet4cd & a)
```

Границы Ctags с фрагментами · строки 288–294

```
290 Объявляет — __m128d low = extract128<0>(a.v);
291 Объявляет — EIGEN_ALIGN16 double res[2];
292 Вызывает _mm_store_pd(res, low)
293 Возвращает std::complex<double>(res[0],res[1])
```

<a id="sym-1792050"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 296 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::preverse(const Packet4cd & a)
```

AST · строки 296–298

```
297 Возвращает Packet4cd(_mm512_shuffle_f64x2(a.v, a.v, (shuffle_mask<3,2,1,0>::mask)))
```

<a id="sym-1792051"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 300 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux(const Packet4cd & a)
```

Границы Ctags · строки 300–304

```
302 Возвращает predux(padd(Packet2cd(_mm512_extractf64x4_pd(a.v,0)), Packet2cd(_mm512_extractf64x4_pd(a.v,1))))
```

<a id="sym-1792052"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 306 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux_mul(const Packet4cd & a)
```

Границы Ctags · строки 306–310

```
308 Возвращает predux_mul(pmul(Packet2cd(_mm512_extractf64x4_pd(a.v,0)), Packet2cd(_mm512_extractf64x4_pd(a.v,1))))
```

<a id="sym-1792053"></a>

## Eigen::internal::conj_helper::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 314 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::conj_helper::pmadd(const Packet4cd & x,const Packet4cd & y,const Packet4cd & c) const
```

AST · строки 314–315

```
315 Возвращает padd(pmul(x,y),c)
```

<a id="sym-1792054"></a>

## Eigen::internal::conj_helper::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 317 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::conj_helper::pmul(const Packet4cd & a,const Packet4cd & b) const
```

AST · строки 317–320

```
319 Возвращает internal::pmul(a, pconj(b))
```

<a id="sym-1792055"></a>

## Eigen::internal::conj_helper::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 325 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::conj_helper::pmadd(const Packet4cd & x,const Packet4cd & y,const Packet4cd & c) const
```

AST · строки 325–326

```
326 Возвращает padd(pmul(x,y),c)
```

<a id="sym-1792056"></a>

## Eigen::internal::conj_helper::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 328 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::conj_helper::pmul(const Packet4cd & a,const Packet4cd & b) const
```

AST · строки 328–331

```
330 Возвращает internal::pmul(pconj(a), b)
```

<a id="sym-1792057"></a>

## Eigen::internal::conj_helper::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 336 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::conj_helper::pmadd(const Packet4cd & x,const Packet4cd & y,const Packet4cd & c) const
```

AST · строки 336–337

```
337 Возвращает padd(pmul(x,y),c)
```

<a id="sym-1792058"></a>

## Eigen::internal::conj_helper::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 339 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::conj_helper::pmul(const Packet4cd & a,const Packet4cd & b) const
```

AST · строки 339–342

```
341 Возвращает pconj(internal::pmul(a, b))
```

<a id="sym-1792059"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 345 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet4cd,Packet8d)
```

Границы Ctags · строки 345–353

```
349 Объявляет — Packet4cd num = pmul(a, pconj(b));
350 Объявляет — __m512d tmp = _mm512_mul_pd(b.v, b.v);
351 Объявляет — __m512d denom = padd(_mm512_permute_pd(tmp,0x55), tmp);
352 Возвращает Packet4cd(_mm512_div_pd(num.v, denom))
```

<a id="sym-1792060"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 355 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::pcplxflip(const Packet4cd & x)
```

AST · строки 355–358

```
357 Возвращает Packet4cd(_mm512_permute_pd(x.v,0x55))
```

<a id="sym-1792061"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 361 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8cf,4> & kernel)
```

AST · строки 361–373

```
362 Объявляет — PacketBlock<Packet8d,4> pb;
364 Записывает в pb.packet[0] значение _mm512_castps_pd(kernel.packet[0].v)
365 Записывает в pb.packet[1] значение _mm512_castps_pd(kernel.packet[1].v)
366 Записывает в pb.packet[2] значение _mm512_castps_pd(kernel.packet[2].v)
367 Записывает в pb.packet[3] значение _mm512_castps_pd(kernel.packet[3].v)
368 Вызывает ptranspose(pb)
369 Записывает в kernel.packet[0].v значение _mm512_castpd_ps(pb.packet[0])
370 Записывает в kernel.packet[1].v значение _mm512_castpd_ps(pb.packet[1])
371 Записывает в kernel.packet[2].v значение _mm512_castpd_ps(pb.packet[2])
372 Записывает в kernel.packet[3].v значение _mm512_castpd_ps(pb.packet[3])
```

<a id="sym-1792062"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 376 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8cf,8> & kernel)
```

AST · строки 376–396

```
377 Объявляет — PacketBlock<Packet8d,8> pb;
379 Записывает в pb.packet[0] значение _mm512_castps_pd(kernel.packet[0].v)
380 Записывает в pb.packet[1] значение _mm512_castps_pd(kernel.packet[1].v)
381 Записывает в pb.packet[2] значение _mm512_castps_pd(kernel.packet[2].v)
382 Записывает в pb.packet[3] значение _mm512_castps_pd(kernel.packet[3].v)
383 Записывает в pb.packet[4] значение _mm512_castps_pd(kernel.packet[4].v)
384 Записывает в pb.packet[5] значение _mm512_castps_pd(kernel.packet[5].v)
385 Записывает в pb.packet[6] значение _mm512_castps_pd(kernel.packet[6].v)
386 Записывает в pb.packet[7] значение _mm512_castps_pd(kernel.packet[7].v)
387 Вызывает ptranspose(pb)
388 Записывает в kernel.packet[0].v значение _mm512_castpd_ps(pb.packet[0])
389 Записывает в kernel.packet[1].v значение _mm512_castpd_ps(pb.packet[1])
390 Записывает в kernel.packet[2].v значение _mm512_castpd_ps(pb.packet[2])
391 Записывает в kernel.packet[3].v значение _mm512_castpd_ps(pb.packet[3])
392 Записывает в kernel.packet[4].v значение _mm512_castpd_ps(pb.packet[4])
393 Записывает в kernel.packet[5].v значение _mm512_castpd_ps(pb.packet[5])
394 Записывает в kernel.packet[6].v значение _mm512_castpd_ps(pb.packet[6])
395 Записывает в kernel.packet[7].v значение _mm512_castpd_ps(pb.packet[7])
```

<a id="sym-1792063"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 399 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet4cd,4> & kernel)
```

AST · строки 399–409

```
400 Объявляет — __m512d T0 = _mm512_shuffle_f64x2(kernel.packet[0].v, kernel.packet[1].v, (shuffle_mask<0,1,0,1>::mask));
401 Объявляет — __m512d T1 = _mm512_shuffle_f64x2(kernel.packet[0].v, kernel.packet[1].v, (shuffle_mask<2,3,2,3>::mask));
402 Объявляет — __m512d T2 = _mm512_shuffle_f64x2(kernel.packet[2].v, kernel.packet[3].v, (shuffle_mask<0,1,0,1>::mask));
403 Объявляет — __m512d T3 = _mm512_shuffle_f64x2(kernel.packet[2].v, kernel.packet[3].v, (shuffle_mask<2,3,2,3>::mask));
405 Записывает в kernel.packet[3] значение Packet4cd(_mm512_shuffle_f64x2(T1, T3, (shuffle_mask<1,3,1,3>::mask)))
406 Записывает в kernel.packet[2] значение Packet4cd(_mm512_shuffle_f64x2(T1, T3, (shuffle_mask<0,2,0,2>::mask)))
407 Записывает в kernel.packet[1] значение Packet4cd(_mm512_shuffle_f64x2(T0, T2, (shuffle_mask<1,3,1,3>::mask)))
408 Записывает в kernel.packet[0] значение Packet4cd(_mm512_shuffle_f64x2(T0, T2, (shuffle_mask<0,2,0,2>::mask)))
```

<a id="sym-1792064"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 411 · function

```
EIGEN_STRONG_INLINE Packet4cd Eigen::internal::psqrt(const Packet4cd & a)
```

Границы Ctags · строки 411–413

```
412 Возвращает psqrt_complex<Packet4cd>(a)
```

<a id="sym-1792065"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/Complex.h, строка 415 · function

```
EIGEN_STRONG_INLINE Packet8cf Eigen::internal::psqrt(const Packet8cf & a)
```

Границы Ctags · строки 415–417

```
416 Возвращает psqrt_complex<Packet8cf>(a)
```

<a id="sym-1792066"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 40 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet16f Eigen::internal::plog(const Packet16f & _x)
```

Возвращает результат plog_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает plog_float(_x)
```

<a id="sym-1792067"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 46 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8d Eigen::internal::plog(const Packet8d & _x)
```

Возвращает результат plog_double с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–48

```
47 Возвращает plog_double(_x)
```

<a id="sym-1792068"></a>

## Eigen::internal::F16_PACKET_FUNCTION

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 50 · function

```
Eigen::internal::F16_PACKET_FUNCTION(Packet16f,Packet16h,plog)
```

Возвращает результат plog2_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 50–57

```
56 Возвращает plog2_float(_x)
```

<a id="sym-1792069"></a>

## Eigen::internal::plog2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 61 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8d Eigen::internal::plog2(const Packet8d & _x)
```

Возвращает результат plog2_double с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–63

```
62 Возвращает plog2_double(_x)
```

<a id="sym-1792070"></a>

## Eigen::internal::F16_PACKET_FUNCTION

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 65 · function

```
Eigen::internal::F16_PACKET_FUNCTION(Packet16f,Packet16h,plog2)
```

Границы Ctags · строки 65–120

```
74 Вызывает _EIGEN_DECLARE_CONST_Packet16f(1, 1.0f)
75 Вызывает _EIGEN_DECLARE_CONST_Packet16f(half, 0.5f)
76 Вызывает _EIGEN_DECLARE_CONST_Packet16f(127, 127.0f)
78 Вызывает _EIGEN_DECLARE_CONST_Packet16f(exp_hi, 88.3762626647950f)
79 Вызывает _EIGEN_DECLARE_CONST_Packet16f(exp_lo, -88.3762626647949f)
81 Вызывает _EIGEN_DECLARE_CONST_Packet16f(cephes_LOG2EF, 1.44269504088896341f)
83 Вызывает _EIGEN_DECLARE_CONST_Packet16f(cephes_exp_p0, 1.9875691500E-4f)
84 Вызывает _EIGEN_DECLARE_CONST_Packet16f(cephes_exp_p1, 1.3981999507E-3f)
85 Вызывает _EIGEN_DECLARE_CONST_Packet16f(cephes_exp_p2, 8.3334519073E-3f)
86 Вызывает _EIGEN_DECLARE_CONST_Packet16f(cephes_exp_p3, 4.1665795894E-2f)
87 Вызывает _EIGEN_DECLARE_CONST_Packet16f(cephes_exp_p4, 1.6666665459E-1f)
88 Вызывает _EIGEN_DECLARE_CONST_Packet16f(cephes_exp_p5, 5.0000001201E-1f)
91 Объявляет — Packet16f x = pmax(pmin(_x, p16f_exp_hi), p16f_exp_lo);
95 Объявляет — Packet16f m = _mm512_floor_ps(pmadd(x, p16f_cephes_LOG2EF, p16f_half));
99 Вызывает _EIGEN_DECLARE_CONST_Packet16f(nln2, -0.6931471805599453f)
100 Объявляет — Packet16f r = _mm512_fmadd_ps(m, p16f_nln2, x);
101 Объявляет — Packet16f r2 = pmul(r, r);
102 Объявляет — Packet16f r3 = pmul(r2, r);
105 Объявляет — Packet16f y, y1, y2;
106 Записывает в y значение pmadd(p16f_cephes_exp_p0, r, p16f_cephes_exp_p1)
107 Записывает в y1 значение pmadd(p16f_cephes_exp_p3, r, p16f_cephes_exp_p4)
108 Записывает в y2 значение padd(r, p16f_1)
109 Записывает в y значение pmadd(y, r, p16f_cephes_exp_p2)
110 Записывает в y1 значение pmadd(y1, r, p16f_cephes_exp_p5)
111 Записывает в y значение pmadd(y, r3, y1)
112 Записывает в y значение pmadd(y, r2, y2)
115 Объявляет — Packet16i emm0 = _mm512_cvttps_epi32(padd(m, p16f_127));
116 Записывает в emm0 значение _mm512_slli_epi32(emm0, 23)
119 Возвращает pmax(pmul(y, _mm512_castsi512_ps(emm0)), _x)
```

<a id="sym-1792071"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 124 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8d Eigen::internal::pexp(const Packet8d & _x)
```

Возвращает результат pexp_double с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает pexp_double(_x)
```

<a id="sym-1792072"></a>

## Eigen::internal::F16_PACKET_FUNCTION

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 128 · function

```
Eigen::internal::F16_PACKET_FUNCTION(Packet16f,Packet16h,pexp)
```

Границы Ctags · строки 128–137

```
133 Объявляет — Packet16f fexponent;
134 Объявляет — const Packet16h out = float2half(pfrexp<Packet16f>(half2float(a), fexponent));
135 Записывает в exponent значение float2half(fexponent)
136 Возвращает out
```

<a id="sym-1792073"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 140 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pldexp(const Packet16h & a,const Packet16h & exponent)
```

AST · строки 140–142

```
141 Возвращает float2half(pldexp<Packet16f>(half2float(a), half2float(exponent)))
```

<a id="sym-1792074"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 145 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pfrexp(const Packet16bf & a,Packet16bf & exponent)
```

AST · строки 145–150

```
146 Объявляет — Packet16f fexponent;
147 Объявляет — const Packet16bf out = F32ToBf16(pfrexp<Packet16f>(Bf16ToF32(a), fexponent));
148 Записывает в exponent значение F32ToBf16(fexponent)
149 Возвращает out
```

<a id="sym-1792075"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 153 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pldexp(const Packet16bf & a,const Packet16bf & exponent)
```

AST · строки 153–155

```
154 Возвращает F32ToBf16(pldexp<Packet16f>(Bf16ToF32(a), Bf16ToF32(exponent)))
```

<a id="sym-1792076"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 166 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet16f Eigen::internal::psqrt(const Packet16f & _x)
```

AST · строки 166–180

```
167 Объявляет — Packet16f neg_half = pmul(_x, pset1<Packet16f>(-.5f));
168 Объявляет — __mmask16 denormal_mask = _mm512_kand( _mm512_cmp_ps_mask(_x, pset1<Packet16f>((std::numeric_limits<float>::min)()), _CMP_LT_OQ), _mm512_cmp_ps_mask(_x, _mm512_setzero_ps(), _CMP_GE_OQ));
173 Объявляет — Packet16f x = _mm512_rsqrt14_ps(_x);
176 Записывает в x значение pmul(x, pmadd(neg_half, pmul(x, x), pset1<Packet16f>(1.5f)))
179 Возвращает _mm512_mask_blend_ps(denormal_mask, pmul(_x,x), _mm512_setzero_ps())
```

<a id="sym-1792077"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 184 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet8d Eigen::internal::psqrt(const Packet8d & _x)
```

AST · строки 184–200

```
185 Объявляет — Packet8d neg_half = pmul(_x, pset1<Packet8d>(-.5));
186 Объявляет — __mmask16 denormal_mask = _mm512_kand( _mm512_cmp_pd_mask(_x, pset1<Packet8d>((std::numeric_limits<double>::min)()), _CMP_LT_OQ), _mm512_cmp_pd_mask(_x, _mm512_setzero_pd(), _CMP_GE_OQ));
191 Объявляет — Packet8d x = _mm512_rsqrt14_pd(_x);
194 Записывает в x значение pmul(x, pmadd(neg_half, pmul(x, x), pset1<Packet8d>(1.5)))
197 Записывает в x значение pmul(x, pmadd(neg_half, pmul(x, x), pset1<Packet8d>(1.5)))
199 Возвращает _mm512_mask_blend_pd(denormal_mask, pmul(_x,x), _mm512_setzero_pd())
```

<a id="sym-1792078"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 203 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::psqrt(const Packet16f & x)
```

Возвращает результат _mm512_sqrt_ps с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203–205

```
204 Возвращает _mm512_sqrt_ps(x)
```

<a id="sym-1792079"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 208 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::psqrt(const Packet8d & x)
```

Возвращает результат _mm512_sqrt_pd с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 208–210

```
209 Возвращает _mm512_sqrt_pd(x)
```

<a id="sym-1792080"></a>

## Eigen::internal::F16_PACKET_FUNCTION

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 213 · function

```
Eigen::internal::F16_PACKET_FUNCTION(Packet16f,Packet16h,psqrt)
```

Возвращает результат _mm512_rsqrt28_ps с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 213–222

```
221 Возвращает _mm512_rsqrt28_ps(x)
```

<a id="sym-1792081"></a>

## Eigen::internal::F16_PACKET_FUNCTION

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 263 · function

```
Eigen::internal::F16_PACKET_FUNCTION(Packet16f,Packet16h,prsqrt)
```

Границы Ctags · строки 263–304

```
271 Вызывает _EIGEN_DECLARE_CONST_Packet8d(one_point_five, 1.5)
272 Вызывает _EIGEN_DECLARE_CONST_Packet8d(minus_half, -0.5)
273 Вызывает _EIGEN_DECLARE_CONST_Packet8d_FROM_INT64(inf, 0x7ff0000000000000LL)
275 Объявляет — Packet8d neg_half = pmul(_x, p8d_minus_half);
278 Объявляет — __mmask8 inf_mask = _mm512_cmp_pd_mask(_x, p8d_inf, _CMP_EQ_OQ);
279 Объявляет — __mmask8 not_pos_mask = _mm512_cmp_pd_mask(_x, _mm512_setzero_pd(), _CMP_LE_OQ);
280 Объявляет — __mmask8 not_finite_pos_mask = not_pos_mask | inf_mask;
284 Ветка препроцессора — #if defined(EIGEN_VECTORIZE_AVX512ER)
285   Объявляет — Packet8d y_approx = _mm512_rsqrt28_pd(_x);
286   Ветка препроцессора — #else
287     Объявляет — Packet8d y_approx = _mm512_rsqrt14_pd(_x);
296 Объявляет — Packet8d y_newton = pmul(y_approx, pmadd(neg_half, pmul(y_approx, y_approx), p8d_one_point_five));
297 Ветка препроцессора — #if !defined(EIGEN_VECTORIZE_AVX512ER)
298   Записывает в y_newton значение pmul(y_newton, pmadd(y_newton, pmul(neg_half, y_newton), p8d_one_point_five))
303 Возвращает _mm512_mask_blend_pd(not_finite_pos_mask, y_newton, y_approx)
```

<a id="sym-1792082"></a>

## Eigen::internal::plog1p

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 314 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet16f Eigen::internal::plog1p(const Packet16f & _x)
```

Возвращает результат generic_plog1p с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–316

```
315 Возвращает generic_plog1p(_x)
```

<a id="sym-1792083"></a>

## Eigen::internal::F16_PACKET_FUNCTION

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 318 · function

```
Eigen::internal::F16_PACKET_FUNCTION(Packet16f,Packet16h,plog1p)
```

Возвращает результат generic_expm1 с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 318–324

```
323 Возвращает generic_expm1(_x)
```

<a id="sym-1792084"></a>

## Eigen::internal::F16_PACKET_FUNCTION

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 326 · function

```
Eigen::internal::F16_PACKET_FUNCTION(Packet16f,Packet16h,pexpm1)
```

Возвращает результат psin_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 326–336

```
335 Возвращает psin_float(_x)
```

<a id="sym-1792085"></a>

## Eigen::internal::pcos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 340 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet16f Eigen::internal::pcos(const Packet16f & _x)
```

Возвращает результат pcos_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–342

```
341 Возвращает pcos_float(_x)
```

<a id="sym-1792086"></a>

## Eigen::internal::ptanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/MathFunctions.h, строка 346 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet16f Eigen::internal::ptanh(const Packet16f & _x)
```

Возвращает результат internal::generic_fast_tanh_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–348

```
347 Возвращает internal::generic_fast_tanh_float(_x)
```

<a id="sym-1792087"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 197 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pset1(const float & from)
```

Возвращает результат _mm512_set1_ps с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 197–199

```
198 Возвращает _mm512_set1_ps(from)
```

<a id="sym-1792088"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 201 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pset1(const double & from)
```

Возвращает результат _mm512_set1_pd с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 201–203

```
202 Возвращает _mm512_set1_pd(from)
```

<a id="sym-1792089"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 205 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::pset1(const int & from)
```

Возвращает результат _mm512_set1_epi32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 205–207

```
206 Возвращает _mm512_set1_epi32(from)
```

<a id="sym-1792090"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 210 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pset1frombits(unsigned int from)
```

AST · строки 210–212

```
211 Возвращает _mm512_castsi512_ps(_mm512_set1_epi32(from))
```

<a id="sym-1792091"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 215 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pset1frombits(const numext::uint64_t from)
```

AST · строки 215–217

```
216 Возвращает _mm512_castsi512_pd(_mm512_set1_epi64(from))
```

<a id="sym-1792092"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 219 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pzero(const Packet16f &)
```

Возвращает результат _mm512_setzero_ps без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает _mm512_setzero_ps()
```

<a id="sym-1792093"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 220 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pzero(const Packet8d &)
```

Возвращает результат _mm512_setzero_pd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает _mm512_setzero_pd()
```

<a id="sym-1792094"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 221 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::pzero(const Packet16i &)
```

Возвращает результат _mm512_setzero_si512 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает _mm512_setzero_si512()
```

<a id="sym-1792095"></a>

## Eigen::internal::peven_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 223 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::peven_mask(const Packet16f &)
```

AST · строки 223–226

```
224 Возвращает _mm512_castsi512_ps(_mm512_set_epi32(0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1))
```

<a id="sym-1792096"></a>

## Eigen::internal::peven_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 227 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::peven_mask(const Packet16i &)
```

Возвращает результат _mm512_set_epi32 с аргументами 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
228 Возвращает _mm512_set_epi32(0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1, 0, -1)
```

<a id="sym-1792097"></a>

## Eigen::internal::peven_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 231 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::peven_mask(const Packet8d &)
```

AST · строки 231–234

```
232 Возвращает _mm512_castsi512_pd(_mm512_set_epi32(0, 0, -1, -1, 0, 0, -1, -1, 0, 0, -1, -1, 0, 0, -1, -1))
```

<a id="sym-1792098"></a>

## Eigen::internal::pload1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 237 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pload1(const float * from)
```

Границы Ctags · строки 237–239

```
238 Возвращает _mm512_broadcastss_ps(_mm_load_ps1(from))
```

<a id="sym-1792099"></a>

## Eigen::internal::pload1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 241 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pload1(const double * from)
```

Возвращает результат _mm512_set1_pd с аргументами *from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 241–243

```
242 Возвращает _mm512_set1_pd(*from)
```

<a id="sym-1792100"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 246 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::plset(const float & a)
```

Границы Ctags · строки 246–251

```
247 Возвращает _mm512_add_ps( _mm512_set1_ps(a), _mm512_set_ps(15.0f, 14.0f, 13.0f, 12.0f, 11.0f, 10.0f, 9.0f, 8.0f, 7.0f, 6.0f, 5.0f, 4.0f, 3.0f, 2.0f, 1.0f, 0.0f))
```

<a id="sym-1792101"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 253 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::plset(const double & a)
```

Границы Ctags · строки 253–256

```
254 Возвращает _mm512_add_pd(_mm512_set1_pd(a), _mm512_set_pd(7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0, 0.0))
```

<a id="sym-1792102"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 259 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::padd(const Packet16f & a,const Packet16f & b)
```

Возвращает результат _mm512_add_ps с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 259–262

```
261 Возвращает _mm512_add_ps(a, b)
```

<a id="sym-1792103"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 264 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::padd(const Packet8d & a,const Packet8d & b)
```

Возвращает результат _mm512_add_pd с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–267

```
266 Возвращает _mm512_add_pd(a, b)
```

<a id="sym-1792104"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 269 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::padd(const Packet16i & a,const Packet16i & b)
```

Возвращает результат _mm512_add_epi32 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 269–272

```
271 Возвращает _mm512_add_epi32(a, b)
```

<a id="sym-1792105"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 275 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::psub(const Packet16f & a,const Packet16f & b)
```

Возвращает результат _mm512_sub_ps с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 275–278

```
277 Возвращает _mm512_sub_ps(a, b)
```

<a id="sym-1792106"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 280 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::psub(const Packet8d & a,const Packet8d & b)
```

Возвращает результат _mm512_sub_pd с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 280–283

```
282 Возвращает _mm512_sub_pd(a, b)
```

<a id="sym-1792107"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 285 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::psub(const Packet16i & a,const Packet16i & b)
```

Возвращает результат _mm512_sub_epi32 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 285–288

```
287 Возвращает _mm512_sub_epi32(a, b)
```

<a id="sym-1792108"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 291 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pnegate(const Packet16f & a)
```

AST · строки 291–293

```
292 Возвращает _mm512_sub_ps(_mm512_set1_ps(0.0), a)
```

<a id="sym-1792109"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 295 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pnegate(const Packet8d & a)
```

AST · строки 295–297

```
296 Возвращает _mm512_sub_pd(_mm512_set1_pd(0.0), a)
```

<a id="sym-1792110"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 300 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pconj(const Packet16f & a)
```

AST · строки 300–302

```
301 Возвращает a
```

<a id="sym-1792111"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 304 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pconj(const Packet8d & a)
```

AST · строки 304–306

```
305 Возвращает a
```

<a id="sym-1792112"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 308 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::pconj(const Packet16i & a)
```

AST · строки 308–310

```
309 Возвращает a
```

<a id="sym-1792113"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 313 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pmul(const Packet16f & a,const Packet16f & b)
```

Возвращает результат _mm512_mul_ps с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 313–316

```
315 Возвращает _mm512_mul_ps(a, b)
```

<a id="sym-1792114"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 318 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pmul(const Packet8d & a,const Packet8d & b)
```

Возвращает результат _mm512_mul_pd с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 318–321

```
320 Возвращает _mm512_mul_pd(a, b)
```

<a id="sym-1792115"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 323 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::pmul(const Packet16i & a,const Packet16i & b)
```

Возвращает результат _mm512_mullo_epi32 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 323–326

```
325 Возвращает _mm512_mullo_epi32(a, b)
```

<a id="sym-1792116"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 329 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pdiv(const Packet16f & a,const Packet16f & b)
```

Возвращает результат _mm512_div_ps с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 329–332

```
331 Возвращает _mm512_div_ps(a, b)
```

<a id="sym-1792117"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 334 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pdiv(const Packet8d & a,const Packet8d & b)
```

Возвращает результат _mm512_div_pd с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 334–337

```
336 Возвращает _mm512_div_pd(a, b)
```

<a id="sym-1792118"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 341 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pmadd(const Packet16f & a,const Packet16f & b,const Packet16f & c)
```

Возвращает результат _mm512_fmadd_ps с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает _mm512_fmadd_ps(a, b, c)
```

<a id="sym-1792119"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 346 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pmadd(const Packet8d & a,const Packet8d & b,const Packet8d & c)
```

Возвращает результат _mm512_fmadd_pd с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает _mm512_fmadd_pd(a, b, c)
```

<a id="sym-1792120"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 353 · function

```
EIGEN_DEVICE_FUNC Packet16f Eigen::internal::pselect(const Packet16f & mask,const Packet16f & a,const Packet16f & b)
```

AST · строки 353–359

```
356 Объявляет — __mmask16 mask16 = _mm512_cmp_epi32_mask( _mm512_castps_si512(mask), _mm512_setzero_epi32(), _MM_CMPINT_EQ);
358 Возвращает _mm512_mask_blend_ps(mask16, a, b)
```

<a id="sym-1792121"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 362 · function

```
EIGEN_DEVICE_FUNC Packet8d Eigen::internal::pselect(const Packet8d & mask,const Packet8d & a,const Packet8d & b)
```

AST · строки 362–368

```
365 Объявляет — __mmask8 mask8 = _mm512_cmp_epi64_mask(_mm512_castpd_si512(mask), _mm512_setzero_epi32(), _MM_CMPINT_EQ);
367 Возвращает _mm512_mask_blend_pd(mask8, a, b)
```

<a id="sym-1792122"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 371 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pmin(const Packet16f & a,const Packet16f & b)
```

Возвращает результат _mm512_min_ps с аргументами b, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 371–375

```
374 Возвращает _mm512_min_ps(b, a)
```

<a id="sym-1792123"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 377 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pmin(const Packet8d & a,const Packet8d & b)
```

Возвращает результат _mm512_min_pd с аргументами b, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 377–381

```
380 Возвращает _mm512_min_pd(b, a)
```

<a id="sym-1792124"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 384 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pmax(const Packet16f & a,const Packet16f & b)
```

Возвращает результат _mm512_max_ps с аргументами b, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 384–388

```
387 Возвращает _mm512_max_ps(b, a)
```

<a id="sym-1792125"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 390 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pmax(const Packet8d & a,const Packet8d & b)
```

Возвращает результат _mm512_max_pd с аргументами b, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 390–394

```
393 Возвращает _mm512_max_pd(b, a)
```

<a id="sym-1792126"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 398 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pmin(const Packet16f & a,const Packet16f & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmin<Packet16f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 398–400

```
399 Возвращает pminmax_propagate_numbers(a, b, pmin<Packet16f>)
```

<a id="sym-1792127"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 402 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pmin(const Packet8d & a,const Packet8d & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmin<Packet8d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 402–404

```
403 Возвращает pminmax_propagate_numbers(a, b, pmin<Packet8d>)
```

<a id="sym-1792128"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 406 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pmax(const Packet16f & a,const Packet16f & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmax<Packet16f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 406–408

```
407 Возвращает pminmax_propagate_numbers(a, b, pmax<Packet16f>)
```

<a id="sym-1792129"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 410 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pmax(const Packet8d & a,const Packet8d & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmax<Packet8d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 410–412

```
411 Возвращает pminmax_propagate_numbers(a, b, pmax<Packet8d>)
```

<a id="sym-1792130"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 414 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pmin(const Packet16f & a,const Packet16f & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmin<Packet16f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 414–416

```
415 Возвращает pminmax_propagate_nan(a, b, pmin<Packet16f>)
```

<a id="sym-1792131"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 418 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pmin(const Packet8d & a,const Packet8d & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmin<Packet8d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 418–420

```
419 Возвращает pminmax_propagate_nan(a, b, pmin<Packet8d>)
```

<a id="sym-1792132"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 422 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pmax(const Packet16f & a,const Packet16f & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmax<Packet16f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 422–424

```
423 Возвращает pminmax_propagate_nan(a, b, pmax<Packet16f>)
```

<a id="sym-1792133"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 426 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pmax(const Packet8d & a,const Packet8d & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmax<Packet8d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 426–428

```
427 Возвращает pminmax_propagate_nan(a, b, pmax<Packet8d>)
```

<a id="sym-1792134"></a>

## Eigen::internal::extract256

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 432 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::extract256(Packet16f x)
```

Возвращает результат _mm512_extractf32x8_ps с аргументами x,I_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–432

```
432 Возвращает _mm512_extractf32x8_ps(x,I_)
```

<a id="sym-1792135"></a>

## Eigen::internal::extract128

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 433 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::extract128(Packet8d x)
```

Возвращает результат _mm512_extractf64x2_pd с аргументами x,I_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–433

```
433 Возвращает _mm512_extractf64x2_pd(x,I_)
```

<a id="sym-1792136"></a>

## Eigen::internal::cat256

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 434 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::cat256(Packet8f a,Packet8f b)
```

AST · строки 434–434

```
434 Возвращает _mm512_insertf32x8(_mm512_castps256_ps512(a),b,1)
```

<a id="sym-1792137"></a>

## Eigen::internal::extract256

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 437 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::extract256(Packet16f x)
```

AST · строки 437–439

```
438 Возвращает _mm256_castsi256_ps(_mm512_extracti64x4_epi64( _mm512_castps_si512(x),I_))
```

<a id="sym-1792138"></a>

## Eigen::internal::extract128

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 442 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::extract128(Packet8d x)
```

AST · строки 442–444

```
443 Возвращает _mm_castsi128_pd(_mm512_extracti32x4_epi32( _mm512_castpd_si512(x),I_))
```

<a id="sym-1792139"></a>

## Eigen::internal::cat256

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 446 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::cat256(Packet8f a,Packet8f b)
```

AST · строки 446–449

```
447 Возвращает _mm512_castsi512_ps(_mm512_inserti64x4(_mm512_castsi256_si512(_mm256_castps_si256(a)), _mm256_castps_si256(b),1))
```

<a id="sym-1792140"></a>

## Eigen::internal::Pack32To16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 454 · function

```
EIGEN_STRONG_INLINE __m256i Eigen::internal::Pack32To16(Packet16f rf)
```

AST · строки 454–469

```
462 Объявляет — __m256i lo = _mm256_castps_si256(extract256<0>(rf));
463 Объявляет — __m256i hi = _mm256_castps_si256(extract256<1>(rf));
464 Объявляет — __m128i result_lo = _mm_packs_epi32(_mm256_extractf128_si256(lo, 0), _mm256_extractf128_si256(lo, 1));
466 Объявляет — __m128i result_hi = _mm_packs_epi32(_mm256_extractf128_si256(hi, 0), _mm256_extractf128_si256(hi, 1));
468 Возвращает _mm256_insertf128_si256(_mm256_castsi128_si256(result_lo), result_hi, 1)
```

<a id="sym-1792141"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 472 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pcmp_eq(const Packet16f & a,const Packet16f & b)
```

AST · строки 472–476

```
473 Объявляет — __mmask16 mask = _mm512_cmp_ps_mask(a, b, _CMP_EQ_OQ);
474 Возвращает _mm512_castsi512_ps( _mm512_mask_set1_epi32(_mm512_set1_epi32(0), mask, 0xffffffffu))
```

<a id="sym-1792142"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 477 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pcmp_le(const Packet16f & a,const Packet16f & b)
```

AST · строки 477–481

```
478 Объявляет — __mmask16 mask = _mm512_cmp_ps_mask(a, b, _CMP_LE_OQ);
479 Возвращает _mm512_castsi512_ps( _mm512_mask_set1_epi32(_mm512_set1_epi32(0), mask, 0xffffffffu))
```

<a id="sym-1792143"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 483 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pcmp_lt(const Packet16f & a,const Packet16f & b)
```

AST · строки 483–487

```
484 Объявляет — __mmask16 mask = _mm512_cmp_ps_mask(a, b, _CMP_LT_OQ);
485 Возвращает _mm512_castsi512_ps( _mm512_mask_set1_epi32(_mm512_set1_epi32(0), mask, 0xffffffffu))
```

<a id="sym-1792144"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 489 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pcmp_lt_or_nan(const Packet16f & a,const Packet16f & b)
```

AST · строки 489–493

```
490 Объявляет — __mmask16 mask = _mm512_cmp_ps_mask(a, b, _CMP_NGE_UQ);
491 Возвращает _mm512_castsi512_ps( _mm512_mask_set1_epi32(_mm512_set1_epi32(0), mask, 0xffffffffu))
```

<a id="sym-1792145"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 495 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::pcmp_eq(const Packet16i & a,const Packet16i & b)
```

AST · строки 495–498

```
496 Объявляет — __mmask16 mask = _mm512_cmp_epi32_mask(a, b, _CMP_EQ_OQ);
497 Возвращает _mm512_mask_set1_epi32(_mm512_set1_epi32(0), mask, 0xffffffffu)
```

<a id="sym-1792146"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 502 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pcmp_eq(const Packet8d & a,const Packet8d & b)
```

AST · строки 502–506

```
503 Объявляет — __mmask8 mask = _mm512_cmp_pd_mask(a, b, _CMP_EQ_OQ);
504 Возвращает _mm512_castsi512_pd( _mm512_mask_set1_epi64(_mm512_set1_epi64(0), mask, 0xffffffffffffffffu))
```

<a id="sym-1792147"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 508 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pcmp_le(const Packet8d & a,const Packet8d & b)
```

AST · строки 508–512

```
509 Объявляет — __mmask8 mask = _mm512_cmp_pd_mask(a, b, _CMP_LE_OQ);
510 Возвращает _mm512_castsi512_pd( _mm512_mask_set1_epi64(_mm512_set1_epi64(0), mask, 0xffffffffffffffffu))
```

<a id="sym-1792148"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 514 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pcmp_lt(const Packet8d & a,const Packet8d & b)
```

AST · строки 514–518

```
515 Объявляет — __mmask8 mask = _mm512_cmp_pd_mask(a, b, _CMP_LT_OQ);
516 Возвращает _mm512_castsi512_pd( _mm512_mask_set1_epi64(_mm512_set1_epi64(0), mask, 0xffffffffffffffffu))
```

<a id="sym-1792149"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 520 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pcmp_lt_or_nan(const Packet8d & a,const Packet8d & b)
```

AST · строки 520–524

```
521 Объявляет — __mmask8 mask = _mm512_cmp_pd_mask(a, b, _CMP_NGE_UQ);
522 Возвращает _mm512_castsi512_pd( _mm512_mask_set1_epi64(_mm512_set1_epi64(0), mask, 0xffffffffffffffffu))
```

<a id="sym-1792150"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 526 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::print(const Packet16f & a)
```

Возвращает результат _mm512_roundscale_ps с аргументами a, _MM_FROUND_CUR_DIRECTION. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 526–526

```
526 Возвращает _mm512_roundscale_ps(a, _MM_FROUND_CUR_DIRECTION)
```

<a id="sym-1792151"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 527 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::print(const Packet8d & a)
```

Возвращает результат _mm512_roundscale_pd с аргументами a, _MM_FROUND_CUR_DIRECTION. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 527–527

```
527 Возвращает _mm512_roundscale_pd(a, _MM_FROUND_CUR_DIRECTION)
```

<a id="sym-1792152"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 529 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pceil(const Packet16f & a)
```

Возвращает результат _mm512_roundscale_ps с аргументами a, _MM_FROUND_TO_POS_INF. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 529–529

```
529 Возвращает _mm512_roundscale_ps(a, _MM_FROUND_TO_POS_INF)
```

<a id="sym-1792153"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 530 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pceil(const Packet8d & a)
```

Возвращает результат _mm512_roundscale_pd с аргументами a, _MM_FROUND_TO_POS_INF. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 530–530

```
530 Возвращает _mm512_roundscale_pd(a, _MM_FROUND_TO_POS_INF)
```

<a id="sym-1792154"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 532 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pfloor(const Packet16f & a)
```

Возвращает результат _mm512_roundscale_ps с аргументами a, _MM_FROUND_TO_NEG_INF. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 532–532

```
532 Возвращает _mm512_roundscale_ps(a, _MM_FROUND_TO_NEG_INF)
```

<a id="sym-1792155"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 533 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pfloor(const Packet8d & a)
```

Возвращает результат _mm512_roundscale_pd с аргументами a, _MM_FROUND_TO_NEG_INF. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 533–533

```
533 Возвращает _mm512_roundscale_pd(a, _MM_FROUND_TO_NEG_INF)
```

<a id="sym-1792156"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 536 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::ptrue(const Packet16i &)
```

Возвращает результат _mm512_set1_epi32 с аргументами 0xffffffffu. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 536–538

```
537 Возвращает _mm512_set1_epi32(0xffffffffu)
```

<a id="sym-1792157"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 541 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::ptrue(const Packet16f & a)
```

Границы Ctags · строки 541–543

```
542 Возвращает _mm512_castsi512_ps(ptrue<Packet16i>(_mm512_castps_si512(a)))
```

<a id="sym-1792158"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 546 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::ptrue(const Packet8d & a)
```

Границы Ctags · строки 546–548

```
547 Возвращает _mm512_castsi512_pd(ptrue<Packet16i>(_mm512_castpd_si512(a)))
```

<a id="sym-1792159"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 551 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::pand(const Packet16i & a,const Packet16i & b)
```

Возвращает результат _mm512_and_si512 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 551–554

```
553 Возвращает _mm512_and_si512(a,b)
```

<a id="sym-1792160"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 557 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pand(const Packet16f & a,const Packet16f & b)
```

Границы Ctags · строки 557–564

```
559 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
560   Возвращает _mm512_and_ps(a, b)
561   Ветка препроцессора — #else
562     Возвращает _mm512_castsi512_ps(pand(_mm512_castps_si512(a),_mm512_castps_si512(b)))
```

<a id="sym-1792161"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 566 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pand(const Packet8d & a,const Packet8d & b)
```

Границы Ctags · строки 566–580

```
568 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
569   Возвращает _mm512_and_pd(a, b)
570   Ветка препроцессора — #else
571     Объявляет — Packet8d res = _mm512_undefined_pd();
572     Объявляет — Packet4d lane0_a = _mm512_extractf64x4_pd(a, 0);
573     Объявляет — Packet4d lane0_b = _mm512_extractf64x4_pd(b, 0);
574     Записывает в res значение _mm512_insertf64x4(res, _mm256_and_pd(lane0_a, lane0_b), 0)
576     Объявляет — Packet4d lane1_a = _mm512_extractf64x4_pd(a, 1);
577     Объявляет — Packet4d lane1_b = _mm512_extractf64x4_pd(b, 1);
578     Возвращает _mm512_insertf64x4(res, _mm256_and_pd(lane1_a, lane1_b), 1)
```

<a id="sym-1792162"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 583 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::por(const Packet16i & a,const Packet16i & b)
```

Возвращает результат _mm512_or_si512 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 583–585

```
584 Возвращает _mm512_or_si512(a, b)
```

<a id="sym-1792163"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 588 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::por(const Packet16f & a,const Packet16f & b)
```

Границы Ctags · строки 588–594

```
589 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
590   Возвращает _mm512_or_ps(a, b)
591   Ветка препроцессора — #else
592     Возвращает _mm512_castsi512_ps(por(_mm512_castps_si512(a),_mm512_castps_si512(b)))
```

<a id="sym-1792164"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 597 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::por(const Packet8d & a,const Packet8d & b)
```

Границы Ctags · строки 597–604

```
599 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
600   Возвращает _mm512_or_pd(a, b)
601   Ветка препроцессора — #else
602     Возвращает _mm512_castsi512_pd(por(_mm512_castpd_si512(a),_mm512_castpd_si512(b)))
```

<a id="sym-1792165"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 607 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::pxor(const Packet16i & a,const Packet16i & b)
```

Возвращает результат _mm512_xor_si512 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 607–609

```
608 Возвращает _mm512_xor_si512(a, b)
```

<a id="sym-1792166"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 612 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pxor(const Packet16f & a,const Packet16f & b)
```

Границы Ctags · строки 612–618

```
613 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
614   Возвращает _mm512_xor_ps(a, b)
615   Ветка препроцессора — #else
616     Возвращает _mm512_castsi512_ps(pxor(_mm512_castps_si512(a),_mm512_castps_si512(b)))
```

<a id="sym-1792167"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 621 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pxor(const Packet8d & a,const Packet8d & b)
```

Границы Ctags · строки 621–627

```
622 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
623   Возвращает _mm512_xor_pd(a, b)
624   Ветка препроцессора — #else
625     Возвращает _mm512_castsi512_pd(pxor(_mm512_castpd_si512(a),_mm512_castpd_si512(b)))
```

<a id="sym-1792168"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 630 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::pandnot(const Packet16i & a,const Packet16i & b)
```

Возвращает результат _mm512_andnot_si512 с аргументами b, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 630–632

```
631 Возвращает _mm512_andnot_si512(b, a)
```

<a id="sym-1792169"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 635 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pandnot(const Packet16f & a,const Packet16f & b)
```

Границы Ctags · строки 635–641

```
636 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
637   Возвращает _mm512_andnot_ps(b, a)
638   Ветка препроцессора — #else
639     Возвращает _mm512_castsi512_ps(pandnot(_mm512_castps_si512(a),_mm512_castps_si512(b)))
```

<a id="sym-1792170"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 643 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pandnot(const Packet8d & a,const Packet8d & b)
```

Границы Ctags · строки 643–649

```
644 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
645   Возвращает _mm512_andnot_pd(b, a)
646   Ветка препроцессора — #else
647     Возвращает _mm512_castsi512_pd(pandnot(_mm512_castpd_si512(a),_mm512_castpd_si512(b)))
```

<a id="sym-1792171"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 651 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pround(const Packet16f & a)
```

Границы Ctags · строки 651–657

```
654 Объявляет — const Packet16f mask = pset1frombits<Packet16f>(static_cast<numext::uint32_t>(0x80000000u));
655 Объявляет — const Packet16f prev0dot5 = pset1frombits<Packet16f>(static_cast<numext::uint32_t>(0x3EFFFFFFu));
656 Возвращает _mm512_roundscale_ps(padd(por(pand(a, mask), prev0dot5), a), _MM_FROUND_TO_ZERO)
```

<a id="sym-1792172"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 658 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pround(const Packet8d & a)
```

Границы Ctags · строки 658–664

```
661 Объявляет — const Packet8d mask = pset1frombits<Packet8d>(static_cast<numext::uint64_t>(0x8000000000000000ull));
662 Объявляет — const Packet8d prev0dot5 = pset1frombits<Packet8d>(static_cast<numext::uint64_t>(0x3FDFFFFFFFFFFFFFull));
663 Возвращает _mm512_roundscale_pd(padd(por(pand(a, mask), prev0dot5), a), _MM_FROUND_TO_ZERO)
```

<a id="sym-1792173"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 666 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::parithmetic_shift_right(Packet16i a)
```

Возвращает результат _mm512_srai_epi32 с аргументами a, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–668

```
667 Возвращает _mm512_srai_epi32(a, N)
```

<a id="sym-1792174"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 670 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::plogical_shift_right(Packet16i a)
```

Возвращает результат _mm512_srli_epi32 с аргументами a, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–672

```
671 Возвращает _mm512_srli_epi32(a, N)
```

<a id="sym-1792175"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 674 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::plogical_shift_left(Packet16i a)
```

Возвращает результат _mm512_slli_epi32 с аргументами a, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–676

```
675 Возвращает _mm512_slli_epi32(a, N)
```

<a id="sym-1792176"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 679 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pload(const float * from)
```

Границы Ctags с фрагментами · строки 679–681

```
680 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return _mm512_load_ps(from);
```

<a id="sym-1792177"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 683 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pload(const double * from)
```

Границы Ctags с фрагментами · строки 683–685

```
684 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return _mm512_load_pd(from);
```

<a id="sym-1792178"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 687 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::pload(const int * from)
```

Границы Ctags с фрагментами · строки 687–690

```
688 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return _mm512_load_si512( reinterpret_cast<const __m512i*>(from));
```

<a id="sym-1792179"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 693 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::ploadu(const float * from)
```

Границы Ctags с фрагментами · строки 693–695

```
694 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm512_loadu_ps(from);
```

<a id="sym-1792180"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 697 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::ploadu(const double * from)
```

Границы Ctags с фрагментами · строки 697–699

```
698 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm512_loadu_pd(from);
```

<a id="sym-1792181"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 701 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::ploadu(const int * from)
```

Границы Ctags с фрагментами · строки 701–704

```
702 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm512_loadu_si512( reinterpret_cast<const __m512i*>(from));
```

<a id="sym-1792182"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 707 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::ploadu(const float * from,uint16_t umask)
```

Границы Ctags с фрагментами · строки 707–710

```
708 Объявляет — __mmask16 mask = static_cast<__mmask16>(umask);
709 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm512_maskz_loadu_ps(mask, from);
```

<a id="sym-1792183"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 715 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::ploaddup(const float * from)
```

Границы Ctags · строки 715–722

```
718 Объявляет — __m256i low_half = _mm256_loadu_si256(reinterpret_cast<const __m256i*>(from));
719 Объявляет — __m512 even_elements = _mm512_castsi512_ps(_mm512_cvtepu32_epi64(low_half));
720 Объявляет — __m512 pairs = _mm512_permute_ps(even_elements, _MM_SHUFFLE(2, 2, 0, 0));
721 Возвращает pairs
```

<a id="sym-1792184"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 729 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::ploaddup(const double * from)
```

AST · строки 729–736

```
730 Объявляет — __m512d x = _mm512_setzero_pd();
731 Записывает в x значение _mm512_insertf64x2(x, _mm_loaddup_pd(&from[0]), 0)
732 Записывает в x значение _mm512_insertf64x2(x, _mm_loaddup_pd(&from[1]), 1)
733 Записывает в x значение _mm512_insertf64x2(x, _mm_loaddup_pd(&from[2]), 2)
734 Записывает в x значение _mm512_insertf64x2(x, _mm_loaddup_pd(&from[3]), 3)
735 Возвращает x
```

<a id="sym-1792185"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 739 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::ploaddup(const double * from)
```

AST · строки 739–746

```
740 Объявляет — __m512d x = _mm512_setzero_pd();
741 Записывает в x значение _mm512_mask_broadcastsd_pd(x, 0x3<<0, _mm_load_sd(from+0))
742 Записывает в x значение _mm512_mask_broadcastsd_pd(x, 0x3<<2, _mm_load_sd(from+1))
743 Записывает в x значение _mm512_mask_broadcastsd_pd(x, 0x3<<4, _mm_load_sd(from+2))
744 Записывает в x значение _mm512_mask_broadcastsd_pd(x, 0x3<<6, _mm_load_sd(from+3))
745 Возвращает x
```

<a id="sym-1792186"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 752 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::ploadquad(const float * from)
```

AST · строки 752–756

```
753 Объявляет — Packet16f tmp = _mm512_castps128_ps512(ploadu<Packet4f>(from));
754 Объявляет — const Packet16i scatter_mask = _mm512_set_epi32(3,3,3,3, 2,2,2,2, 1,1,1,1, 0,0,0,0);
755 Возвращает _mm512_permutexvar_ps(scatter_mask, tmp)
```

<a id="sym-1792187"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 761 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::ploadquad(const double * from)
```

AST · строки 761–767

```
762 Объявляет — __m256d lane0 = _mm256_set1_pd(*from);
763 Объявляет — __m256d lane1 = _mm256_set1_pd(*(from+1));
764 Объявляет — __m512d tmp = _mm512_undefined_pd();
765 Записывает в tmp значение _mm512_insertf64x4(tmp, lane0, 0)
766 Возвращает _mm512_insertf64x4(tmp, lane1, 1)
```

<a id="sym-1792188"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 770 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(float * to,const Packet16f & from)
```

AST · строки 770–772

```
771 Объявляет — EIGEN_DEBUG_ALIGNED_STORE _mm512_store_ps(to, from);
```

<a id="sym-1792189"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 774 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(double * to,const Packet8d & from)
```

AST · строки 774–776

```
775 Объявляет — EIGEN_DEBUG_ALIGNED_STORE _mm512_store_pd(to, from);
```

<a id="sym-1792190"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 778 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int * to,const Packet16i & from)
```

AST · строки 778–781

```
779 Объявляет — EIGEN_DEBUG_ALIGNED_STORE _mm512_storeu_si512(reinterpret_cast<__m512i*>(to), from);
```

<a id="sym-1792191"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 784 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(float * to,const Packet16f & from)
```

AST · строки 784–786

```
785 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE _mm512_storeu_ps(to, from);
```

<a id="sym-1792192"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 788 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(double * to,const Packet8d & from)
```

AST · строки 788–790

```
789 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE _mm512_storeu_pd(to, from);
```

<a id="sym-1792193"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 792 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int * to,const Packet16i & from)
```

AST · строки 792–795

```
793 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE _mm512_storeu_si512( reinterpret_cast<__m512i*>(to), from);
```

<a id="sym-1792194"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 797 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(float * to,const Packet16f & from,uint16_t umask)
```

AST с фрагментами · строки 797–800

```
798 Объявляет — __mmask16 mask = static_cast<__mmask16>(umask);
799 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE return _mm512_mask_storeu_ps(to, mask, from);
```

<a id="sym-1792195"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 803 · function

```
EIGEN_DEVICE_FUNC Packet16f Eigen::internal::pgather(const float * from,Index stride)
```

Границы Ctags · строки 803–811

```
805 Объявляет — Packet16i stride_vector = _mm512_set1_epi32(convert_index<int>(stride));
806 Объявляет — Packet16i stride_multiplier = _mm512_set_epi32(15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0);
808 Объявляет — Packet16i indices = _mm512_mullo_epi32(stride_vector, stride_multiplier);
810 Возвращает _mm512_i32gather_ps(indices, from, 4)
```

<a id="sym-1792196"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 813 · function

```
EIGEN_DEVICE_FUNC Packet8d Eigen::internal::pgather(const double * from,Index stride)
```

Границы Ctags · строки 813–820

```
815 Объявляет — Packet8i stride_vector = _mm256_set1_epi32(convert_index<int>(stride));
816 Объявляет — Packet8i stride_multiplier = _mm256_set_epi32(7, 6, 5, 4, 3, 2, 1, 0);
817 Объявляет — Packet8i indices = _mm256_mullo_epi32(stride_vector, stride_multiplier);
819 Возвращает _mm512_i32gather_pd(indices, from, 8)
```

<a id="sym-1792197"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 823 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(float * to,const Packet16f & from,Index stride)
```

AST · строки 823–831

```
826 Объявляет — Packet16i stride_vector = _mm512_set1_epi32(convert_index<int>(stride));
827 Объявляет — Packet16i stride_multiplier = _mm512_set_epi32(15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0);
829 Объявляет — Packet16i indices = _mm512_mullo_epi32(stride_vector, stride_multiplier);
830 Вызывает _mm512_i32scatter_ps(to, indices, from, 4)
```

<a id="sym-1792198"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 833 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(double * to,const Packet8d & from,Index stride)
```

AST · строки 833–840

```
836 Объявляет — Packet8i stride_vector = _mm256_set1_epi32(convert_index<int>(stride));
837 Объявляет — Packet8i stride_multiplier = _mm256_set_epi32(7, 6, 5, 4, 3, 2, 1, 0);
838 Объявляет — Packet8i indices = _mm256_mullo_epi32(stride_vector, stride_multiplier);
839 Вызывает _mm512_i32scatter_pd(to, indices, from, 8)
```

<a id="sym-1792199"></a>

## Eigen::internal::pstore1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 843 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore1(float * to,const float & a)
```

AST · строки 843–846

```
844 Объявляет — Packet16f pa = pset1<Packet16f>(a);
845 Вызывает pstore(to, pa)
```

<a id="sym-1792200"></a>

## Eigen::internal::pstore1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 848 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore1(double * to,const double & a)
```

AST · строки 848–851

```
849 Объявляет — Packet8d pa = pset1<Packet8d>(a);
850 Вызывает pstore(to, pa)
```

<a id="sym-1792201"></a>

## Eigen::internal::pstore1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 853 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore1(int * to,const int & a)
```

AST · строки 853–856

```
854 Объявляет — Packet16i pa = pset1<Packet16i>(a);
855 Вызывает pstore(to, pa)
```

<a id="sym-1792202"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 858 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const float * addr)
```

AST · строки 858–858

```
858 Вызывает _mm_prefetch((SsePrefetchPtrType)(addr), _MM_HINT_T0)
```

<a id="sym-1792203"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 859 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const double * addr)
```

AST · строки 859–859

```
859 Вызывает _mm_prefetch((SsePrefetchPtrType)(addr), _MM_HINT_T0)
```

<a id="sym-1792204"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 860 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const int * addr)
```

AST · строки 860–860

```
860 Вызывает _mm_prefetch((SsePrefetchPtrType)(addr), _MM_HINT_T0)
```

<a id="sym-1792205"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 863 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::pfirst(const Packet16f & a)
```

AST · строки 863–865

```
864 Возвращает _mm_cvtss_f32(_mm512_extractf32x4_ps(a, 0))
```

<a id="sym-1792206"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 867 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::pfirst(const Packet8d & a)
```

AST · строки 867–869

```
868 Возвращает _mm_cvtsd_f64(_mm256_extractf128_pd(_mm512_extractf64x4_pd(a, 0), 0))
```

<a id="sym-1792207"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 871 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::pfirst(const Packet16i & a)
```

AST · строки 871–873

```
872 Возвращает _mm_extract_epi32(_mm512_extracti32x4_epi32(a, 0), 0)
```

<a id="sym-1792208"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 875 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::preverse(const Packet16f & a)
```

AST · строки 875–878

```
877 Возвращает _mm512_permutexvar_ps(_mm512_set_epi32(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15), a)
```

<a id="sym-1792209"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 880 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::preverse(const Packet8d & a)
```

AST · строки 880–883

```
882 Возвращает _mm512_permutexvar_pd(_mm512_set_epi32(0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6, 0, 7), a)
```

<a id="sym-1792210"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 885 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pabs(const Packet16f & a)
```

AST · строки 885–889

```
888 Возвращает _mm512_castsi512_ps(_mm512_and_si512(_mm512_castps_si512(a), _mm512_set1_epi32(0x7fffffff)))
```

<a id="sym-1792211"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 891 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pabs(const Packet8d & a)
```

AST · строки 891–895

```
893 Возвращает _mm512_castsi512_pd(_mm512_and_si512(_mm512_castpd_si512(a), _mm512_set1_epi64(0x7fffffffffffffff)))
```

<a id="sym-1792212"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 898 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pfrexp(const Packet16f & a,Packet16f & exponent)
```

Возвращает результат pfrexp_generic с аргументами a, exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 898–900

```
899 Возвращает pfrexp_generic(a, exponent)
```

<a id="sym-1792213"></a>

## Eigen::internal::pfrexp_generic_get_biased_exponent

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 905 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pfrexp_generic_get_biased_exponent(const Packet8d & a)
```

AST · строки 905–912

```
906 Объявляет — const Packet8d cst_exp_mask = pset1frombits<Packet8d>(static_cast<uint64_t>(0x7ff0000000000000ull));
907 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
908   Возвращает _mm512_cvtepi64_pd(_mm512_srli_epi64(_mm512_castpd_si512(pand(a, cst_exp_mask)), 52))
909   Ветка препроцессора — #else
910     Возвращает _mm512_cvtepi32_pd(_mm512_cvtepi64_epi32(_mm512_srli_epi64(_mm512_castpd_si512(pand(a, cst_exp_mask)), 52)))
```

<a id="sym-1792214"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 915 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pfrexp(const Packet8d & a,Packet8d & exponent)
```

Возвращает результат pfrexp_generic с аргументами a, exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 915–917

```
916 Возвращает pfrexp_generic(a, exponent)
```

<a id="sym-1792215"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 919 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pldexp(const Packet16f & a,const Packet16f & exponent)
```

Возвращает результат pldexp_generic с аргументами a, exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 919–921

```
920 Возвращает pldexp_generic(a, exponent)
```

<a id="sym-1792216"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 923 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pldexp(const Packet8d & a,const Packet8d & exponent)
```

Границы Ctags · строки 923–948

```
925 Объявляет — const Packet8d max_exponent = pset1<Packet8d>(2099.0);
926 Объявляет — const Packet8i e = _mm512_cvtpd_epi32(pmin(pmax(exponent, pnegate(max_exponent)), max_exponent));
929 Объявляет — const Packet8i bias = pset1<Packet8i>(1023);
930 Объявляет — Packet8i b = parithmetic_shift_right<2>(e);
933 Объявляет — const Packet8i permute_idx = _mm256_setr_epi32(0, 4, 1, 5, 2, 6, 3, 7);
934 Объявляет — Packet8i hi = _mm256_permutevar8x32_epi32(padd(b, bias), permute_idx);
935 Объявляет — Packet8i lo = _mm256_slli_epi64(hi, 52);
936 Записывает в hi значение _mm256_slli_epi64(_mm256_srli_epi64(hi, 32), 52)
937 Объявляет — Packet8d c = _mm512_castsi512_pd(_mm512_inserti64x4(_mm512_castsi256_si512(lo), hi, 1));
938 Объявляет — Packet8d out = pmul(pmul(pmul(a, c), c), c);
941 Записывает в b значение psub(psub(psub(e, b), b), b)
942 Записывает в hi значение _mm256_permutevar8x32_epi32(padd(b, bias), permute_idx)
943 Записывает в lo значение _mm256_slli_epi64(hi, 52)
944 Записывает в hi значение _mm256_slli_epi64(_mm256_srli_epi64(hi, 32), 52)
945 Записывает в c значение _mm512_castsi512_pd(_mm512_inserti64x4(_mm512_castsi256_si512(lo), hi, 1))
946 Записывает в out значение pmul(out, c)
947 Возвращает out
```

<a id="sym-1792217"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 978 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux(const Packet16f & a)
```

AST · строки 978–994

```
979 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
980   Объявляет — __m256 lane0 = _mm512_extractf32x8_ps(a, 0);
981   Объявляет — __m256 lane1 = _mm512_extractf32x8_ps(a, 1);
982   Объявляет — Packet8f x = _mm256_add_ps(lane0, lane1);
983   Возвращает predux<Packet8f>(x)
984   Ветка препроцессора — #else
985     Объявляет — __m128 lane0 = _mm512_extractf32x4_ps(a, 0);
986     Объявляет — __m128 lane1 = _mm512_extractf32x4_ps(a, 1);
987     Объявляет — __m128 lane2 = _mm512_extractf32x4_ps(a, 2);
988     Объявляет — __m128 lane3 = _mm512_extractf32x4_ps(a, 3);
989     Объявляет — __m128 sum = _mm_add_ps(_mm_add_ps(lane0, lane1), _mm_add_ps(lane2, lane3));
990     Записывает в sum значение _mm_hadd_ps(sum, sum)
991     Записывает в sum значение _mm_hadd_ps(sum, _mm_permute_ps(sum, 1))
992     Возвращает _mm_cvtss_f32(sum)
```

<a id="sym-1792218"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 996 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux(const Packet8d & a)
```

AST · строки 996–1002

```
997 Объявляет — __m256d lane0 = _mm512_extractf64x4_pd(a, 0);
998 Объявляет — __m256d lane1 = _mm512_extractf64x4_pd(a, 1);
999 Объявляет — __m256d sum = _mm256_add_pd(lane0, lane1);
1000 Объявляет — __m256d tmp0 = _mm256_hadd_pd(sum, _mm256_permute2f128_pd(sum, sum, 1));
1001 Возвращает _mm_cvtsd_f64(_mm256_castpd256_pd128(_mm256_hadd_pd(tmp0, tmp0)))
```

<a id="sym-1792219"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1005 · function

```
EIGEN_STRONG_INLINE Packet8f Eigen::internal::predux_half_dowto4(const Packet16f & a)
```

AST · строки 1005–1019

```
1006 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512DQ
1007   Объявляет — __m256 lane0 = _mm512_extractf32x8_ps(a, 0);
1008   Объявляет — __m256 lane1 = _mm512_extractf32x8_ps(a, 1);
1009   Возвращает _mm256_add_ps(lane0, lane1)
1010   Ветка препроцессора — #else
1011     Объявляет — __m128 lane0 = _mm512_extractf32x4_ps(a, 0);
1012     Объявляет — __m128 lane1 = _mm512_extractf32x4_ps(a, 1);
1013     Объявляет — __m128 lane2 = _mm512_extractf32x4_ps(a, 2);
1014     Объявляет — __m128 lane3 = _mm512_extractf32x4_ps(a, 3);
1015     Объявляет — __m128 sum0 = _mm_add_ps(lane0, lane2);
1016     Объявляет — __m128 sum1 = _mm_add_ps(lane1, lane3);
1017     Возвращает _mm256_insertf128_ps(_mm256_castps128_ps256(sum0), sum1, 1)
```

<a id="sym-1792220"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1021 · function

```
EIGEN_STRONG_INLINE Packet4d Eigen::internal::predux_half_dowto4(const Packet8d & a)
```

AST · строки 1021–1025

```
1022 Объявляет — __m256d lane0 = _mm512_extractf64x4_pd(a, 0);
1023 Объявляет — __m256d lane1 = _mm512_extractf64x4_pd(a, 1);
1024 Возвращает _mm256_add_pd(lane0, lane1)
```

<a id="sym-1792221"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1028 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_mul(const Packet16f & a)
```

AST · строки 1028–1046

```
1030 Ветка препроцессора — #if 0
1031   Объявляет — Packet8f lane0 = _mm512_extractf32x8_ps(a, 0);
1032   Объявляет — Packet8f lane1 = _mm512_extractf32x8_ps(a, 1);
1033   Объявляет — Packet8f res = pmul(lane0, lane1);
1034   Записывает в res значение pmul(res, _mm256_permute2f128_ps(res, res, 1))
1035   Записывает в res значение pmul(res, _mm_permute_ps(res, _MM_SHUFFLE(0, 0, 3, 2)))
1036   Возвращает pfirst(pmul(res, _mm_permute_ps(res, _MM_SHUFFLE(0, 0, 0, 1))))
1037   Ветка препроцессора — #else
1038     Объявляет — __m128 lane0 = _mm512_extractf32x4_ps(a, 0);
1039     Объявляет — __m128 lane1 = _mm512_extractf32x4_ps(a, 1);
1040     Объявляет — __m128 lane2 = _mm512_extractf32x4_ps(a, 2);
1041     Объявляет — __m128 lane3 = _mm512_extractf32x4_ps(a, 3);
1042     Объявляет — __m128 res = pmul(pmul(lane0, lane1), pmul(lane2, lane3));
1043     Записывает в res значение pmul(res, _mm_permute_ps(res, _MM_SHUFFLE(0, 0, 3, 2)))
1044     Возвращает pfirst(pmul(res, _mm_permute_ps(res, _MM_SHUFFLE(0, 0, 0, 1))))
```

<a id="sym-1792222"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1048 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_mul(const Packet8d & a)
```

AST · строки 1048–1054

```
1049 Объявляет — __m256d lane0 = _mm512_extractf64x4_pd(a, 0);
1050 Объявляет — __m256d lane1 = _mm512_extractf64x4_pd(a, 1);
1051 Объявляет — __m256d res = pmul(lane0, lane1);
1052 Записывает в res значение pmul(res, _mm256_permute2f128_pd(res, res, 1))
1053 Возвращает pfirst(pmul(res, _mm256_shuffle_pd(res, res, 1)))
```

<a id="sym-1792223"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1057 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_min(const Packet16f & a)
```

AST · строки 1057–1065

```
1058 Объявляет — __m128 lane0 = _mm512_extractf32x4_ps(a, 0);
1059 Объявляет — __m128 lane1 = _mm512_extractf32x4_ps(a, 1);
1060 Объявляет — __m128 lane2 = _mm512_extractf32x4_ps(a, 2);
1061 Объявляет — __m128 lane3 = _mm512_extractf32x4_ps(a, 3);
1062 Объявляет — __m128 res = _mm_min_ps(_mm_min_ps(lane0, lane1), _mm_min_ps(lane2, lane3));
1063 Записывает в res значение _mm_min_ps(res, _mm_permute_ps(res, _MM_SHUFFLE(0, 0, 3, 2)))
1064 Возвращает pfirst(_mm_min_ps(res, _mm_permute_ps(res, _MM_SHUFFLE(0, 0, 0, 1))))
```

<a id="sym-1792224"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1067 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_min(const Packet8d & a)
```

AST · строки 1067–1073

```
1068 Объявляет — __m256d lane0 = _mm512_extractf64x4_pd(a, 0);
1069 Объявляет — __m256d lane1 = _mm512_extractf64x4_pd(a, 1);
1070 Объявляет — __m256d res = _mm256_min_pd(lane0, lane1);
1071 Записывает в res значение _mm256_min_pd(res, _mm256_permute2f128_pd(res, res, 1))
1072 Возвращает pfirst(_mm256_min_pd(res, _mm256_shuffle_pd(res, res, 1)))
```

<a id="sym-1792225"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1076 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_max(const Packet16f & a)
```

AST · строки 1076–1084

```
1077 Объявляет — __m128 lane0 = _mm512_extractf32x4_ps(a, 0);
1078 Объявляет — __m128 lane1 = _mm512_extractf32x4_ps(a, 1);
1079 Объявляет — __m128 lane2 = _mm512_extractf32x4_ps(a, 2);
1080 Объявляет — __m128 lane3 = _mm512_extractf32x4_ps(a, 3);
1081 Объявляет — __m128 res = _mm_max_ps(_mm_max_ps(lane0, lane1), _mm_max_ps(lane2, lane3));
1082 Записывает в res значение _mm_max_ps(res, _mm_permute_ps(res, _MM_SHUFFLE(0, 0, 3, 2)))
1083 Возвращает pfirst(_mm_max_ps(res, _mm_permute_ps(res, _MM_SHUFFLE(0, 0, 0, 1))))
```

<a id="sym-1792226"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1087 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_max(const Packet8d & a)
```

AST · строки 1087–1093

```
1088 Объявляет — __m256d lane0 = _mm512_extractf64x4_pd(a, 0);
1089 Объявляет — __m256d lane1 = _mm512_extractf64x4_pd(a, 1);
1090 Объявляет — __m256d res = _mm256_max_pd(lane0, lane1);
1091 Записывает в res значение _mm256_max_pd(res, _mm256_permute2f128_pd(res, res, 1))
1092 Возвращает pfirst(_mm256_max_pd(res, _mm256_shuffle_pd(res, res, 1)))
```

<a id="sym-1792227"></a>

## Eigen::internal::predux_any

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1095 · function

```
EIGEN_STRONG_INLINE bool Eigen::internal::predux_any(const Packet16f & x)
```

AST · строки 1095–1100

```
1097 Объявляет — Packet16i xi = _mm512_castps_si512(x);
1098 Объявляет — __mmask16 tmp = _mm512_test_epi32_mask(xi,xi);
1099 Возвращает !_mm512_kortestz(tmp,tmp)
```

<a id="sym-1792228"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1107 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet16f,16> & kernel)
```

AST · строки 1107–1217

```
1108 Объявляет — __m512 T0 = _mm512_unpacklo_ps(kernel.packet[0], kernel.packet[1]);
1109 Объявляет — __m512 T1 = _mm512_unpackhi_ps(kernel.packet[0], kernel.packet[1]);
1110 Объявляет — __m512 T2 = _mm512_unpacklo_ps(kernel.packet[2], kernel.packet[3]);
1111 Объявляет — __m512 T3 = _mm512_unpackhi_ps(kernel.packet[2], kernel.packet[3]);
1112 Объявляет — __m512 T4 = _mm512_unpacklo_ps(kernel.packet[4], kernel.packet[5]);
1113 Объявляет — __m512 T5 = _mm512_unpackhi_ps(kernel.packet[4], kernel.packet[5]);
1114 Объявляет — __m512 T6 = _mm512_unpacklo_ps(kernel.packet[6], kernel.packet[7]);
1115 Объявляет — __m512 T7 = _mm512_unpackhi_ps(kernel.packet[6], kernel.packet[7]);
1116 Объявляет — __m512 T8 = _mm512_unpacklo_ps(kernel.packet[8], kernel.packet[9]);
1117 Объявляет — __m512 T9 = _mm512_unpackhi_ps(kernel.packet[8], kernel.packet[9]);
1118 Объявляет — __m512 T10 = _mm512_unpacklo_ps(kernel.packet[10], kernel.packet[11]);
1119 Объявляет — __m512 T11 = _mm512_unpackhi_ps(kernel.packet[10], kernel.packet[11]);
1120 Объявляет — __m512 T12 = _mm512_unpacklo_ps(kernel.packet[12], kernel.packet[13]);
1121 Объявляет — __m512 T13 = _mm512_unpackhi_ps(kernel.packet[12], kernel.packet[13]);
1122 Объявляет — __m512 T14 = _mm512_unpacklo_ps(kernel.packet[14], kernel.packet[15]);
1123 Объявляет — __m512 T15 = _mm512_unpackhi_ps(kernel.packet[14], kernel.packet[15]);
1124 Объявляет — __m512 S0 = _mm512_shuffle_ps(T0, T2, _MM_SHUFFLE(1, 0, 1, 0));
1125 Объявляет — __m512 S1 = _mm512_shuffle_ps(T0, T2, _MM_SHUFFLE(3, 2, 3, 2));
1126 Объявляет — __m512 S2 = _mm512_shuffle_ps(T1, T3, _MM_SHUFFLE(1, 0, 1, 0));
1127 Объявляет — __m512 S3 = _mm512_shuffle_ps(T1, T3, _MM_SHUFFLE(3, 2, 3, 2));
1128 Объявляет — __m512 S4 = _mm512_shuffle_ps(T4, T6, _MM_SHUFFLE(1, 0, 1, 0));
1129 Объявляет — __m512 S5 = _mm512_shuffle_ps(T4, T6, _MM_SHUFFLE(3, 2, 3, 2));
1130 Объявляет — __m512 S6 = _mm512_shuffle_ps(T5, T7, _MM_SHUFFLE(1, 0, 1, 0));
1131 Объявляет — __m512 S7 = _mm512_shuffle_ps(T5, T7, _MM_SHUFFLE(3, 2, 3, 2));
1132 Объявляет — __m512 S8 = _mm512_shuffle_ps(T8, T10, _MM_SHUFFLE(1, 0, 1, 0));
1133 Объявляет — __m512 S9 = _mm512_shuffle_ps(T8, T10, _MM_SHUFFLE(3, 2, 3, 2));
1134 Объявляет — __m512 S10 = _mm512_shuffle_ps(T9, T11, _MM_SHUFFLE(1, 0, 1, 0));
1135 Объявляет — __m512 S11 = _mm512_shuffle_ps(T9, T11, _MM_SHUFFLE(3, 2, 3, 2));
1136 Объявляет — __m512 S12 = _mm512_shuffle_ps(T12, T14, _MM_SHUFFLE(1, 0, 1, 0));
1137 Объявляет — __m512 S13 = _mm512_shuffle_ps(T12, T14, _MM_SHUFFLE(3, 2, 3, 2));
1138 Объявляет — __m512 S14 = _mm512_shuffle_ps(T13, T15, _MM_SHUFFLE(1, 0, 1, 0));
1139 Объявляет — __m512 S15 = _mm512_shuffle_ps(T13, T15, _MM_SHUFFLE(3, 2, 3, 2));
1141 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S0, S0)
1142 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S1, S1)
1143 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S2, S2)
1144 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S3, S3)
1145 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S4, S4)
1146 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S5, S5)
1147 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S6, S6)
1148 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S7, S7)
1149 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S8, S8)
1150 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S9, S9)
1151 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S10, S10)
1152 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S11, S11)
1153 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S12, S12)
1154 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S13, S13)
1155 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S14, S14)
1156 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S15, S15)
1158 Объявляет — PacketBlock<Packet8f, 32> tmp;
1160 Записывает в tmp.packet[0] значение _mm256_permute2f128_ps(S0_0, S4_0, 0x20)
1161 Записывает в tmp.packet[1] значение _mm256_permute2f128_ps(S1_0, S5_0, 0x20)
1162 Записывает в tmp.packet[2] значение _mm256_permute2f128_ps(S2_0, S6_0, 0x20)
1163 Записывает в tmp.packet[3] значение _mm256_permute2f128_ps(S3_0, S7_0, 0x20)
1164 Записывает в tmp.packet[4] значение _mm256_permute2f128_ps(S0_0, S4_0, 0x31)
1165 Записывает в tmp.packet[5] значение _mm256_permute2f128_ps(S1_0, S5_0, 0x31)
1166 Записывает в tmp.packet[6] значение _mm256_permute2f128_ps(S2_0, S6_0, 0x31)
1167 Записывает в tmp.packet[7] значение _mm256_permute2f128_ps(S3_0, S7_0, 0x31)
1169 Записывает в tmp.packet[8] значение _mm256_permute2f128_ps(S0_1, S4_1, 0x20)
1170 Записывает в tmp.packet[9] значение _mm256_permute2f128_ps(S1_1, S5_1, 0x20)
1171 Записывает в tmp.packet[10] значение _mm256_permute2f128_ps(S2_1, S6_1, 0x20)
1172 Записывает в tmp.packet[11] значение _mm256_permute2f128_ps(S3_1, S7_1, 0x20)
1173 Записывает в tmp.packet[12] значение _mm256_permute2f128_ps(S0_1, S4_1, 0x31)
1174 Записывает в tmp.packet[13] значение _mm256_permute2f128_ps(S1_1, S5_1, 0x31)
1175 Записывает в tmp.packet[14] значение _mm256_permute2f128_ps(S2_1, S6_1, 0x31)
1176 Записывает в tmp.packet[15] значение _mm256_permute2f128_ps(S3_1, S7_1, 0x31)
1179 Записывает в tmp.packet[16] значение _mm256_permute2f128_ps(S8_0, S12_0, 0x20)
1180 Записывает в tmp.packet[17] значение _mm256_permute2f128_ps(S9_0, S13_0, 0x20)
1181 Записывает в tmp.packet[18] значение _mm256_permute2f128_ps(S10_0, S14_0, 0x20)
1182 Записывает в tmp.packet[19] значение _mm256_permute2f128_ps(S11_0, S15_0, 0x20)
1183 Записывает в tmp.packet[20] значение _mm256_permute2f128_ps(S8_0, S12_0, 0x31)
1184 Записывает в tmp.packet[21] значение _mm256_permute2f128_ps(S9_0, S13_0, 0x31)
1185 Записывает в tmp.packet[22] значение _mm256_permute2f128_ps(S10_0, S14_0, 0x31)
1186 Записывает в tmp.packet[23] значение _mm256_permute2f128_ps(S11_0, S15_0, 0x31)
1188 Записывает в tmp.packet[24] значение _mm256_permute2f128_ps(S8_1, S12_1, 0x20)
1189 Записывает в tmp.packet[25] значение _mm256_permute2f128_ps(S9_1, S13_1, 0x20)
1190 Записывает в tmp.packet[26] значение _mm256_permute2f128_ps(S10_1, S14_1, 0x20)
1191 Записывает в tmp.packet[27] значение _mm256_permute2f128_ps(S11_1, S15_1, 0x20)
1192 Записывает в tmp.packet[28] значение _mm256_permute2f128_ps(S8_1, S12_1, 0x31)
1193 Записывает в tmp.packet[29] значение _mm256_permute2f128_ps(S9_1, S13_1, 0x31)
1194 Записывает в tmp.packet[30] значение _mm256_permute2f128_ps(S10_1, S14_1, 0x31)
1195 Записывает в tmp.packet[31] значение _mm256_permute2f128_ps(S11_1, S15_1, 0x31)
1198 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 0, 16)
1199 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 1, 16)
1200 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 2, 16)
1201 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 3, 16)
1203 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 4, 16)
1204 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 5, 16)
1205 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 6, 16)
1206 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 7, 16)
1208 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 8, 16)
1209 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 9, 16)
1210 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 10, 16)
1211 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 11, 16)
1213 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 12, 16)
1214 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 13, 16)
1215 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 14, 16)
1216 Вызывает PACK_OUTPUT(kernel.packet, tmp.packet, 15, 16)
```

<a id="sym-1792229"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1222 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet16f,4> & kernel)
```

AST · строки 1222–1254

```
1223 Объявляет — __m512 T0 = _mm512_unpacklo_ps(kernel.packet[0], kernel.packet[1]);
1224 Объявляет — __m512 T1 = _mm512_unpackhi_ps(kernel.packet[0], kernel.packet[1]);
1225 Объявляет — __m512 T2 = _mm512_unpacklo_ps(kernel.packet[2], kernel.packet[3]);
1226 Объявляет — __m512 T3 = _mm512_unpackhi_ps(kernel.packet[2], kernel.packet[3]);
1228 Объявляет — __m512 S0 = _mm512_shuffle_ps(T0, T2, _MM_SHUFFLE(1, 0, 1, 0));
1229 Объявляет — __m512 S1 = _mm512_shuffle_ps(T0, T2, _MM_SHUFFLE(3, 2, 3, 2));
1230 Объявляет — __m512 S2 = _mm512_shuffle_ps(T1, T3, _MM_SHUFFLE(1, 0, 1, 0));
1231 Объявляет — __m512 S3 = _mm512_shuffle_ps(T1, T3, _MM_SHUFFLE(3, 2, 3, 2));
1233 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S0, S0)
1234 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S1, S1)
1235 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S2, S2)
1236 Вызывает EIGEN_EXTRACT_8f_FROM_16f(S3, S3)
1238 Объявляет — PacketBlock<Packet8f, 8> tmp;
1240 Записывает в tmp.packet[0] значение _mm256_permute2f128_ps(S0_0, S1_0, 0x20)
1241 Записывает в tmp.packet[1] значение _mm256_permute2f128_ps(S2_0, S3_0, 0x20)
1242 Записывает в tmp.packet[2] значение _mm256_permute2f128_ps(S0_0, S1_0, 0x31)
1243 Записывает в tmp.packet[3] значение _mm256_permute2f128_ps(S2_0, S3_0, 0x31)
1245 Записывает в tmp.packet[4] значение _mm256_permute2f128_ps(S0_1, S1_1, 0x20)
1246 Записывает в tmp.packet[5] значение _mm256_permute2f128_ps(S2_1, S3_1, 0x20)
1247 Записывает в tmp.packet[6] значение _mm256_permute2f128_ps(S0_1, S1_1, 0x31)
1248 Записывает в tmp.packet[7] значение _mm256_permute2f128_ps(S2_1, S3_1, 0x31)
1250 Вызывает PACK_OUTPUT_2(kernel.packet, tmp.packet, 0, 1)
1251 Вызывает PACK_OUTPUT_2(kernel.packet, tmp.packet, 1, 1)
1252 Вызывает PACK_OUTPUT_2(kernel.packet, tmp.packet, 2, 1)
1253 Вызывает PACK_OUTPUT_2(kernel.packet, tmp.packet, 3, 1)
```

<a id="sym-1792230"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1265 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8d,4> & kernel)
```

AST · строки 1265–1295

```
1266 Объявляет — __m512d T0 = _mm512_shuffle_pd(kernel.packet[0], kernel.packet[1], 0);
1267 Объявляет — __m512d T1 = _mm512_shuffle_pd(kernel.packet[0], kernel.packet[1], 0xff);
1268 Объявляет — __m512d T2 = _mm512_shuffle_pd(kernel.packet[2], kernel.packet[3], 0);
1269 Объявляет — __m512d T3 = _mm512_shuffle_pd(kernel.packet[2], kernel.packet[3], 0xff);
1271 Объявляет — PacketBlock<Packet4d, 8> tmp;
1273 Записывает в tmp.packet[0] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T0, 0), _mm512_extractf64x4_pd(T2, 0), 0x20)
1275 Записывает в tmp.packet[1] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T1, 0), _mm512_extractf64x4_pd(T3, 0), 0x20)
1277 Записывает в tmp.packet[2] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T0, 0), _mm512_extractf64x4_pd(T2, 0), 0x31)
1279 Записывает в tmp.packet[3] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T1, 0), _mm512_extractf64x4_pd(T3, 0), 0x31)
1282 Записывает в tmp.packet[4] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T0, 1), _mm512_extractf64x4_pd(T2, 1), 0x20)
1284 Записывает в tmp.packet[5] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T1, 1), _mm512_extractf64x4_pd(T3, 1), 0x20)
1286 Записывает в tmp.packet[6] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T0, 1), _mm512_extractf64x4_pd(T2, 1), 0x31)
1288 Записывает в tmp.packet[7] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T1, 1), _mm512_extractf64x4_pd(T3, 1), 0x31)
1291 Вызывает PACK_OUTPUT_D(kernel.packet, tmp.packet, 0, 1)
1292 Вызывает PACK_OUTPUT_D(kernel.packet, tmp.packet, 1, 1)
1293 Вызывает PACK_OUTPUT_D(kernel.packet, tmp.packet, 2, 1)
1294 Вызывает PACK_OUTPUT_D(kernel.packet, tmp.packet, 3, 1)
```

<a id="sym-1792231"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1297 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8d,8> & kernel)
```

AST · строки 1297–1354

```
1298 Объявляет — __m512d T0 = _mm512_unpacklo_pd(kernel.packet[0], kernel.packet[1]);
1299 Объявляет — __m512d T1 = _mm512_unpackhi_pd(kernel.packet[0], kernel.packet[1]);
1300 Объявляет — __m512d T2 = _mm512_unpacklo_pd(kernel.packet[2], kernel.packet[3]);
1301 Объявляет — __m512d T3 = _mm512_unpackhi_pd(kernel.packet[2], kernel.packet[3]);
1302 Объявляет — __m512d T4 = _mm512_unpacklo_pd(kernel.packet[4], kernel.packet[5]);
1303 Объявляет — __m512d T5 = _mm512_unpackhi_pd(kernel.packet[4], kernel.packet[5]);
1304 Объявляет — __m512d T6 = _mm512_unpacklo_pd(kernel.packet[6], kernel.packet[7]);
1305 Объявляет — __m512d T7 = _mm512_unpackhi_pd(kernel.packet[6], kernel.packet[7]);
1307 Объявляет — PacketBlock<Packet4d, 16> tmp;
1309 Записывает в tmp.packet[0] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T0, 0), _mm512_extractf64x4_pd(T2, 0), 0x20)
1311 Записывает в tmp.packet[1] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T1, 0), _mm512_extractf64x4_pd(T3, 0), 0x20)
1313 Записывает в tmp.packet[2] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T0, 0), _mm512_extractf64x4_pd(T2, 0), 0x31)
1315 Записывает в tmp.packet[3] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T1, 0), _mm512_extractf64x4_pd(T3, 0), 0x31)
1318 Записывает в tmp.packet[4] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T0, 1), _mm512_extractf64x4_pd(T2, 1), 0x20)
1320 Записывает в tmp.packet[5] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T1, 1), _mm512_extractf64x4_pd(T3, 1), 0x20)
1322 Записывает в tmp.packet[6] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T0, 1), _mm512_extractf64x4_pd(T2, 1), 0x31)
1324 Записывает в tmp.packet[7] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T1, 1), _mm512_extractf64x4_pd(T3, 1), 0x31)
1327 Записывает в tmp.packet[8] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T4, 0), _mm512_extractf64x4_pd(T6, 0), 0x20)
1329 Записывает в tmp.packet[9] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T5, 0), _mm512_extractf64x4_pd(T7, 0), 0x20)
1331 Записывает в tmp.packet[10] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T4, 0), _mm512_extractf64x4_pd(T6, 0), 0x31)
1333 Записывает в tmp.packet[11] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T5, 0), _mm512_extractf64x4_pd(T7, 0), 0x31)
1336 Записывает в tmp.packet[12] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T4, 1), _mm512_extractf64x4_pd(T6, 1), 0x20)
1338 Записывает в tmp.packet[13] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T5, 1), _mm512_extractf64x4_pd(T7, 1), 0x20)
1340 Записывает в tmp.packet[14] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T4, 1), _mm512_extractf64x4_pd(T6, 1), 0x31)
1342 Записывает в tmp.packet[15] значение _mm256_permute2f128_pd(_mm512_extractf64x4_pd(T5, 1), _mm512_extractf64x4_pd(T7, 1), 0x31)
1345 Вызывает PACK_OUTPUT_SQ_D(kernel.packet, tmp.packet, 0, 8)
1346 Вызывает PACK_OUTPUT_SQ_D(kernel.packet, tmp.packet, 1, 8)
1347 Вызывает PACK_OUTPUT_SQ_D(kernel.packet, tmp.packet, 2, 8)
1348 Вызывает PACK_OUTPUT_SQ_D(kernel.packet, tmp.packet, 3, 8)
1350 Вызывает PACK_OUTPUT_SQ_D(kernel.packet, tmp.packet, 4, 8)
1351 Вызывает PACK_OUTPUT_SQ_D(kernel.packet, tmp.packet, 5, 8)
1352 Вызывает PACK_OUTPUT_SQ_D(kernel.packet, tmp.packet, 6, 8)
1353 Вызывает PACK_OUTPUT_SQ_D(kernel.packet, tmp.packet, 7, 8)
```

<a id="sym-1792232"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1356 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pblend(const Selector<16> &,const Packet16f &,const Packet16f &)
```

AST · строки 1356–1361

```
1359 Вызывает assert(false && "To be implemented")
1360 Возвращает Packet16f()
```

<a id="sym-1792233"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1363 · function

```
EIGEN_STRONG_INLINE Packet8d Eigen::internal::pblend(const Selector<8> & ifPacket,const Packet8d & thenPacket,const Packet8d & elsePacket)
```

AST · строки 1363–1375

```
1366 Объявляет — __mmask8 m = (ifPacket.select[0] ) | (ifPacket.select[1]<<1) | (ifPacket.select[2]<<2) | (ifPacket.select[3]<<3) | (ifPacket.select[4]<<4) | (ifPacket.select[5]<<5) | (ifPacket.select[6]<<6) | (ifPacket.select[7]<<7);
1374 Возвращает _mm512_mask_blend_pd(m, elsePacket, thenPacket)
```

<a id="sym-1792234"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1378 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pset1(const Eigen::half & from)
```

Возвращает результат _mm256_set1_epi16 с аргументами from.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1378–1380

```
1379 Возвращает _mm256_set1_epi16(from.x)
```

<a id="sym-1792235"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1382 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::pfirst(const Packet16h & from)
```

Границы Ctags · строки 1382–1384

```
1383 Возвращает half_impl::raw_uint16_to_half(static_cast<unsigned short>(_mm256_extract_epi16(from, 0)))
```

<a id="sym-1792236"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1386 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pload(const Eigen::half * from)
```

Границы Ctags · строки 1386–1388

```
1387 Возвращает _mm256_load_si256(reinterpret_cast<const __m256i*>(from))
```

<a id="sym-1792237"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1390 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::ploadu(const Eigen::half * from)
```

Границы Ctags · строки 1390–1392

```
1391 Возвращает _mm256_loadu_si256(reinterpret_cast<const __m256i*>(from))
```

<a id="sym-1792238"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1394 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(Eigen::half * to,const Packet16h & from)
```

AST · строки 1394–1398

```
1397 Вызывает _mm256_store_si256((__m256i*)(void*)to, from)
```

<a id="sym-1792239"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1400 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(Eigen::half * to,const Packet16h & from)
```

AST · строки 1400–1404

```
1403 Вызывает _mm256_storeu_si256((__m256i*)(void*)to, from)
```

<a id="sym-1792240"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1407 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::ploaddup(const Eigen::half * from)
```

AST · строки 1407–1417

```
1408 Объявляет — unsigned short a = from[0].x;
1409 Объявляет — unsigned short b = from[1].x;
1410 Объявляет — unsigned short c = from[2].x;
1411 Объявляет — unsigned short d = from[3].x;
1412 Объявляет — unsigned short e = from[4].x;
1413 Объявляет — unsigned short f = from[5].x;
1414 Объявляет — unsigned short g = from[6].x;
1415 Объявляет — unsigned short h = from[7].x;
1416 Возвращает _mm256_set_epi16(h, h, g, g, f, f, e, e, d, d, c, c, b, b, a, a)
```

<a id="sym-1792241"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1420 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::ploadquad(const Eigen::half * from)
```

AST · строки 1420–1426

```
1421 Объявляет — unsigned short a = from[0].x;
1422 Объявляет — unsigned short b = from[1].x;
1423 Объявляет — unsigned short c = from[2].x;
1424 Объявляет — unsigned short d = from[3].x;
1425 Возвращает _mm256_set_epi16(d, d, d, d, c, c, c, c, b, b, b, b, a, a, a, a)
```

<a id="sym-1792242"></a>

## Eigen::internal::half2float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1428 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::half2float(const Packet16h & a)
```

AST с фрагментами · строки 1428–1454

```
1429 Ветка препроцессора — #ifdef EIGEN_HAS_FP16_C
1430   Возвращает _mm512_cvtph_ps(a)
1431   Ветка препроцессора — #else
1432     Объявляет — EIGEN_ALIGN64 half aux[16];
1433     Вызывает pstore(aux, a)
1434     Объявляет — float f0(aux[0]);
1435     Объявляет — float f1(aux[1]);
1436     Объявляет — float f2(aux[2]);
1437     Объявляет — float f3(aux[3]);
1438     Объявляет — float f4(aux[4]);
1439     Объявляет — float f5(aux[5]);
1440     Объявляет — float f6(aux[6]);
1441     Объявляет — float f7(aux[7]);
1442     Объявляет — float f8(aux[8]);
1443     Объявляет — float f9(aux[9]);
1444     Объявляет — float fa(aux[10]);
1445     Объявляет — float fb(aux[11]);
1446     Объявляет — float fc(aux[12]);
1447     Объявляет — float fd(aux[13]);
1448     Объявляет — float fe(aux[14]);
1449     Объявляет — float ff(aux[15]);
1451     Возвращает _mm512_set_ps( ff, fe, fd, fc, fb, fa, f9, f8, f7, f6, f5, f4, f3, f2, f1, f0)
```

<a id="sym-1792243"></a>

## Eigen::internal::float2half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1456 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::float2half(const Packet16f & a)
```

AST с фрагментами · строки 1456–1483

```
1457 Ветка препроцессора — #ifdef EIGEN_HAS_FP16_C
1458   Возвращает _mm512_cvtps_ph(a, _MM_FROUND_TO_NEAREST_INT|_MM_FROUND_NO_EXC)
1459   Ветка препроцессора — #else
1460     Объявляет — EIGEN_ALIGN64 float aux[16];
1461     Вызывает pstore(aux, a)
1462     Объявляет — half h0(aux[0]);
1463     Объявляет — half h1(aux[1]);
1464     Объявляет — half h2(aux[2]);
1465     Объявляет — half h3(aux[3]);
1466     Объявляет — half h4(aux[4]);
1467     Объявляет — half h5(aux[5]);
1468     Объявляет — half h6(aux[6]);
1469     Объявляет — half h7(aux[7]);
1470     Объявляет — half h8(aux[8]);
1471     Объявляет — half h9(aux[9]);
1472     Объявляет — half ha(aux[10]);
1473     Объявляет — half hb(aux[11]);
1474     Объявляет — half hc(aux[12]);
1475     Объявляет — half hd(aux[13]);
1476     Объявляет — half he(aux[14]);
1477     Объявляет — half hf(aux[15]);
1479     Возвращает _mm256_set_epi16( hf.x, he.x, hd.x, hc.x, hb.x, ha.x, h9.x, h8.x, h7.x, h6.x, h5.x, h4.x, h3.x, h2.x, h1.x, h0.x)
```

<a id="sym-1792244"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1485 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::ptrue(const Packet16h & a)
```

AST · строки 1485–1487

```
1486 Возвращает ptrue(Packet8i(a))
```

<a id="sym-1792245"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1490 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pabs(const Packet16h & a)
```

AST · строки 1490–1493

```
1491 Объявляет — const __m256i sign_mask = _mm256_set1_epi16(static_cast<numext::uint16_t>(0x8000));
1492 Возвращает _mm256_andnot_si256(sign_mask, a)
```

<a id="sym-1792246"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1496 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pmin(const Packet16h & a,const Packet16h & b)
```

Границы Ctags · строки 1496–1499

```
1498 Возвращает float2half(pmin<Packet16f>(half2float(a), half2float(b)))
```

<a id="sym-1792247"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1502 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pmax(const Packet16h & a,const Packet16h & b)
```

Границы Ctags · строки 1502–1505

```
1504 Возвращает float2half(pmax<Packet16f>(half2float(a), half2float(b)))
```

<a id="sym-1792248"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1508 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::plset(const half & a)
```

Границы Ctags · строки 1508–1510

```
1509 Возвращает float2half(plset<Packet16f>(static_cast<float>(a)))
```

<a id="sym-1792249"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1512 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::por(const Packet16h & a,const Packet16h & b)
```

AST · строки 1512–1516

```
1515 Возвращает por(Packet8i(a),Packet8i(b))
```

<a id="sym-1792250"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1517 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pxor(const Packet16h & a,const Packet16h & b)
```

AST · строки 1517–1519

```
1518 Возвращает pxor(Packet8i(a),Packet8i(b))
```

<a id="sym-1792251"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1520 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pand(const Packet16h & a,const Packet16h & b)
```

AST · строки 1520–1522

```
1521 Возвращает pand(Packet8i(a),Packet8i(b))
```

<a id="sym-1792252"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1523 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pandnot(const Packet16h & a,const Packet16h & b)
```

AST · строки 1523–1525

```
1524 Возвращает pandnot(Packet8i(a),Packet8i(b))
```

<a id="sym-1792253"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1527 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pselect(const Packet16h & mask,const Packet16h & a,const Packet16h & b)
```

Возвращает результат _mm256_blendv_epi8 с аргументами b, a, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1527–1529

```
1528 Возвращает _mm256_blendv_epi8(b, a, mask)
```

<a id="sym-1792254"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1531 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pround(const Packet16h & a)
```

Границы Ctags · строки 1531–1533

```
1532 Возвращает float2half(pround<Packet16f>(half2float(a)))
```

<a id="sym-1792255"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1535 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::print(const Packet16h & a)
```

Границы Ctags · строки 1535–1537

```
1536 Возвращает float2half(print<Packet16f>(half2float(a)))
```

<a id="sym-1792256"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1539 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pceil(const Packet16h & a)
```

Границы Ctags · строки 1539–1541

```
1540 Возвращает float2half(pceil<Packet16f>(half2float(a)))
```

<a id="sym-1792257"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1543 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pfloor(const Packet16h & a)
```

Границы Ctags · строки 1543–1545

```
1544 Возвращает float2half(pfloor<Packet16f>(half2float(a)))
```

<a id="sym-1792258"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1547 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pcmp_eq(const Packet16h & a,const Packet16h & b)
```

AST · строки 1547–1551

```
1548 Объявляет — Packet16f af = half2float(a);
1549 Объявляет — Packet16f bf = half2float(b);
1550 Возвращает Pack32To16(pcmp_eq(af, bf))
```

<a id="sym-1792259"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1553 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pcmp_le(const Packet16h & a,const Packet16h & b)
```

AST · строки 1553–1555

```
1554 Возвращает Pack32To16(pcmp_le(half2float(a), half2float(b)))
```

<a id="sym-1792260"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1557 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pcmp_lt(const Packet16h & a,const Packet16h & b)
```

AST · строки 1557–1559

```
1558 Возвращает Pack32To16(pcmp_lt(half2float(a), half2float(b)))
```

<a id="sym-1792261"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1561 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pcmp_lt_or_nan(const Packet16h & a,const Packet16h & b)
```

AST · строки 1561–1563

```
1562 Возвращает Pack32To16(pcmp_lt_or_nan(half2float(a), half2float(b)))
```

<a id="sym-1792262"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1565 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pconj(const Packet16h & a)
```

AST · строки 1565–1565

```
1565 Возвращает a
```

<a id="sym-1792263"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1567 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pnegate(const Packet16h & a)
```

AST · строки 1567–1570

```
1568 Объявляет — Packet16h sign_mask = _mm256_set1_epi16(static_cast<unsigned short>(0x8000));
1569 Возвращает _mm256_xor_si256(a, sign_mask)
```

<a id="sym-1792264"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1572 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::padd(const Packet16h & a,const Packet16h & b)
```

Границы Ctags · строки 1572–1577

```
1573 Объявляет — Packet16f af = half2float(a);
1574 Объявляет — Packet16f bf = half2float(b);
1575 Объявляет — Packet16f rf = padd(af, bf);
1576 Возвращает float2half(rf)
```

<a id="sym-1792265"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1579 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::psub(const Packet16h & a,const Packet16h & b)
```

Границы Ctags · строки 1579–1584

```
1580 Объявляет — Packet16f af = half2float(a);
1581 Объявляет — Packet16f bf = half2float(b);
1582 Объявляет — Packet16f rf = psub(af, bf);
1583 Возвращает float2half(rf)
```

<a id="sym-1792266"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1586 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pmul(const Packet16h & a,const Packet16h & b)
```

Границы Ctags · строки 1586–1591

```
1587 Объявляет — Packet16f af = half2float(a);
1588 Объявляет — Packet16f bf = half2float(b);
1589 Объявляет — Packet16f rf = pmul(af, bf);
1590 Возвращает float2half(rf)
```

<a id="sym-1792267"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1593 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pdiv(const Packet16h & a,const Packet16h & b)
```

Границы Ctags · строки 1593–1598

```
1594 Объявляет — Packet16f af = half2float(a);
1595 Объявляет — Packet16f bf = half2float(b);
1596 Объявляет — Packet16f rf = pdiv(af, bf);
1597 Возвращает float2half(rf)
```

<a id="sym-1792268"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1600 · function

```
EIGEN_STRONG_INLINE half Eigen::internal::predux(const Packet16h & from)
```

AST · строки 1600–1603

```
1601 Объявляет — Packet16f from_float = half2float(from);
1602 Возвращает half(predux(from_float))
```

<a id="sym-1792269"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1606 · function

```
EIGEN_STRONG_INLINE Packet8h Eigen::internal::predux_half_dowto4(const Packet16h & a)
```

AST · строки 1606–1610

```
1607 Объявляет — Packet8h lane0 = _mm256_extractf128_si256(a, 0);
1608 Объявляет — Packet8h lane1 = _mm256_extractf128_si256(a, 1);
1609 Возвращает padd<Packet8h>(lane0, lane1)
```

<a id="sym-1792270"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1612 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_max(const Packet16h & a)
```

Границы Ctags · строки 1612–1616

```
1613 Объявляет — Packet16f af = half2float(a);
1614 Объявляет — float reduced = predux_max<Packet16f>(af);
1615 Возвращает Eigen::half(reduced)
```

<a id="sym-1792271"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1618 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_min(const Packet16h & a)
```

Границы Ctags · строки 1618–1622

```
1619 Объявляет — Packet16f af = half2float(a);
1620 Объявляет — float reduced = predux_min<Packet16f>(af);
1621 Возвращает Eigen::half(reduced)
```

<a id="sym-1792272"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1624 · function

```
EIGEN_STRONG_INLINE half Eigen::internal::predux_mul(const Packet16h & from)
```

AST · строки 1624–1627

```
1625 Объявляет — Packet16f from_float = half2float(from);
1626 Возвращает half(predux_mul(from_float))
```

<a id="sym-1792273"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1629 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::preverse(const Packet16h & a)
```

AST · строки 1629–1635

```
1631 Объявляет — __m128i m = _mm_setr_epi8(14,15,12,13,10,11,8,9,6,7,4,5,2,3,0,1);
1632 Возвращает _mm256_insertf128_si256( _mm256_castsi128_si256(_mm_shuffle_epi8(_mm256_extractf128_si256(a,1),m)), _mm_shuffle_epi8(_mm256_extractf128_si256(a,0),m), 1)
```

<a id="sym-1792274"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1637 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pgather(const Eigen::half * from,Index stride)
```

Возвращает результат _mm256_set_epi16 с аргументами  from[15*stride].x, from[14*stride].x, from[13*stride].x, from[12*stride].x, from[11*stride].x, from[10*stride].x, from[9*stride].x, from[8*stride].x, from[7*stride].x, from[6*stride].x, from[5*stride].x, from[4*stride].x, from[3*stride].x, from[2*stride].x, from[1*stride].x, from[0*stride].x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1637–1644

```
1639 Возвращает _mm256_set_epi16( from[15*stride].x, from[14*stride].x, from[13*stride].x, from[12*stride].x, from[11*stride].x, from[10*stride].x, from[9*stride].x, from[8*stride].x, from[7*stride].x, from[6*stride].x, from[5*stride].x, from[4*stride].x, from[3*stride].x, from[2*stride].x, from[1*stride].x, from[0*stride].x)
```

<a id="sym-1792275"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1646 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pscatter(half * to,const Packet16h & from,Index stride)
```

AST с фрагментами · строки 1646–1666

```
1648 Объявляет — EIGEN_ALIGN64 half aux[16];
1649 Вызывает pstore(aux, from)
1650 Записывает в to[stride*0] значение aux[0]
1651 Записывает в to[stride*1] значение aux[1]
1652 Записывает в to[stride*2] значение aux[2]
1653 Записывает в to[stride*3] значение aux[3]
1654 Записывает в to[stride*4] значение aux[4]
1655 Записывает в to[stride*5] значение aux[5]
1656 Записывает в to[stride*6] значение aux[6]
1657 Записывает в to[stride*7] значение aux[7]
1658 Записывает в to[stride*8] значение aux[8]
1659 Записывает в to[stride*9] значение aux[9]
1660 Записывает в to[stride*10] значение aux[10]
1661 Записывает в to[stride*11] значение aux[11]
1662 Записывает в to[stride*12] значение aux[12]
1663 Записывает в to[stride*13] значение aux[13]
1664 Записывает в to[stride*14] значение aux[14]
1665 Записывает в to[stride*15] значение aux[15]
```

<a id="sym-1792276"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1669 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet16h,16> & kernel)
```

AST · строки 1669–1774

```
1670 Объявляет — __m256i a = kernel.packet[0];
1671 Объявляет — __m256i b = kernel.packet[1];
1672 Объявляет — __m256i c = kernel.packet[2];
1673 Объявляет — __m256i d = kernel.packet[3];
1674 Объявляет — __m256i e = kernel.packet[4];
1675 Объявляет — __m256i f = kernel.packet[5];
1676 Объявляет — __m256i g = kernel.packet[6];
1677 Объявляет — __m256i h = kernel.packet[7];
1678 Объявляет — __m256i i = kernel.packet[8];
1679 Объявляет — __m256i j = kernel.packet[9];
1680 Объявляет — __m256i k = kernel.packet[10];
1681 Объявляет — __m256i l = kernel.packet[11];
1682 Объявляет — __m256i m = kernel.packet[12];
1683 Объявляет — __m256i n = kernel.packet[13];
1684 Объявляет — __m256i o = kernel.packet[14];
1685 Объявляет — __m256i p = kernel.packet[15];
1687 Объявляет — __m256i ab_07 = _mm256_unpacklo_epi16(a, b);
1688 Объявляет — __m256i cd_07 = _mm256_unpacklo_epi16(c, d);
1689 Объявляет — __m256i ef_07 = _mm256_unpacklo_epi16(e, f);
1690 Объявляет — __m256i gh_07 = _mm256_unpacklo_epi16(g, h);
1691 Объявляет — __m256i ij_07 = _mm256_unpacklo_epi16(i, j);
1692 Объявляет — __m256i kl_07 = _mm256_unpacklo_epi16(k, l);
1693 Объявляет — __m256i mn_07 = _mm256_unpacklo_epi16(m, n);
1694 Объявляет — __m256i op_07 = _mm256_unpacklo_epi16(o, p);
1696 Объявляет — __m256i ab_8f = _mm256_unpackhi_epi16(a, b);
1697 Объявляет — __m256i cd_8f = _mm256_unpackhi_epi16(c, d);
1698 Объявляет — __m256i ef_8f = _mm256_unpackhi_epi16(e, f);
1699 Объявляет — __m256i gh_8f = _mm256_unpackhi_epi16(g, h);
1700 Объявляет — __m256i ij_8f = _mm256_unpackhi_epi16(i, j);
1701 Объявляет — __m256i kl_8f = _mm256_unpackhi_epi16(k, l);
1702 Объявляет — __m256i mn_8f = _mm256_unpackhi_epi16(m, n);
1703 Объявляет — __m256i op_8f = _mm256_unpackhi_epi16(o, p);
1705 Объявляет — __m256i abcd_03 = _mm256_unpacklo_epi32(ab_07, cd_07);
1706 Объявляет — __m256i abcd_47 = _mm256_unpackhi_epi32(ab_07, cd_07);
1707 Объявляет — __m256i efgh_03 = _mm256_unpacklo_epi32(ef_07, gh_07);
1708 Объявляет — __m256i efgh_47 = _mm256_unpackhi_epi32(ef_07, gh_07);
1709 Объявляет — __m256i ijkl_03 = _mm256_unpacklo_epi32(ij_07, kl_07);
1710 Объявляет — __m256i ijkl_47 = _mm256_unpackhi_epi32(ij_07, kl_07);
1711 Объявляет — __m256i mnop_03 = _mm256_unpacklo_epi32(mn_07, op_07);
1712 Объявляет — __m256i mnop_47 = _mm256_unpackhi_epi32(mn_07, op_07);
1714 Объявляет — __m256i abcd_8b = _mm256_unpacklo_epi32(ab_8f, cd_8f);
1715 Объявляет — __m256i abcd_cf = _mm256_unpackhi_epi32(ab_8f, cd_8f);
1716 Объявляет — __m256i efgh_8b = _mm256_unpacklo_epi32(ef_8f, gh_8f);
1717 Объявляет — __m256i efgh_cf = _mm256_unpackhi_epi32(ef_8f, gh_8f);
1718 Объявляет — __m256i ijkl_8b = _mm256_unpacklo_epi32(ij_8f, kl_8f);
1719 Объявляет — __m256i ijkl_cf = _mm256_unpackhi_epi32(ij_8f, kl_8f);
1720 Объявляет — __m256i mnop_8b = _mm256_unpacklo_epi32(mn_8f, op_8f);
1721 Объявляет — __m256i mnop_cf = _mm256_unpackhi_epi32(mn_8f, op_8f);
1723 Объявляет — __m256i abcdefgh_01 = _mm256_unpacklo_epi64(abcd_03, efgh_03);
1724 Объявляет — __m256i abcdefgh_23 = _mm256_unpackhi_epi64(abcd_03, efgh_03);
1725 Объявляет — __m256i ijklmnop_01 = _mm256_unpacklo_epi64(ijkl_03, mnop_03);
1726 Объявляет — __m256i ijklmnop_23 = _mm256_unpackhi_epi64(ijkl_03, mnop_03);
1727 Объявляет — __m256i abcdefgh_45 = _mm256_unpacklo_epi64(abcd_47, efgh_47);
1728 Объявляет — __m256i abcdefgh_67 = _mm256_unpackhi_epi64(abcd_47, efgh_47);
1729 Объявляет — __m256i ijklmnop_45 = _mm256_unpacklo_epi64(ijkl_47, mnop_47);
1730 Объявляет — __m256i ijklmnop_67 = _mm256_unpackhi_epi64(ijkl_47, mnop_47);
1731 Объявляет — __m256i abcdefgh_89 = _mm256_unpacklo_epi64(abcd_8b, efgh_8b);
1732 Объявляет — __m256i abcdefgh_ab = _mm256_unpackhi_epi64(abcd_8b, efgh_8b);
1733 Объявляет — __m256i ijklmnop_89 = _mm256_unpacklo_epi64(ijkl_8b, mnop_8b);
1734 Объявляет — __m256i ijklmnop_ab = _mm256_unpackhi_epi64(ijkl_8b, mnop_8b);
1735 Объявляет — __m256i abcdefgh_cd = _mm256_unpacklo_epi64(abcd_cf, efgh_cf);
1736 Объявляет — __m256i abcdefgh_ef = _mm256_unpackhi_epi64(abcd_cf, efgh_cf);
1737 Объявляет — __m256i ijklmnop_cd = _mm256_unpacklo_epi64(ijkl_cf, mnop_cf);
1738 Объявляет — __m256i ijklmnop_ef = _mm256_unpackhi_epi64(ijkl_cf, mnop_cf);
1741 Объявляет — __m256i a_p_0 = _mm256_permute2x128_si256(abcdefgh_01, ijklmnop_01, 0x20);
1742 Объявляет — __m256i a_p_1 = _mm256_permute2x128_si256(abcdefgh_23, ijklmnop_23, 0x20);
1743 Объявляет — __m256i a_p_2 = _mm256_permute2x128_si256(abcdefgh_45, ijklmnop_45, 0x20);
1744 Объявляет — __m256i a_p_3 = _mm256_permute2x128_si256(abcdefgh_67, ijklmnop_67, 0x20);
1745 Объявляет — __m256i a_p_4 = _mm256_permute2x128_si256(abcdefgh_89, ijklmnop_89, 0x20);
1746 Объявляет — __m256i a_p_5 = _mm256_permute2x128_si256(abcdefgh_ab, ijklmnop_ab, 0x20);
1747 Объявляет — __m256i a_p_6 = _mm256_permute2x128_si256(abcdefgh_cd, ijklmnop_cd, 0x20);
1748 Объявляет — __m256i a_p_7 = _mm256_permute2x128_si256(abcdefgh_ef, ijklmnop_ef, 0x20);
1749 Объявляет — __m256i a_p_8 = _mm256_permute2x128_si256(abcdefgh_01, ijklmnop_01, 0x31);
1750 Объявляет — __m256i a_p_9 = _mm256_permute2x128_si256(abcdefgh_23, ijklmnop_23, 0x31);
1751 Объявляет — __m256i a_p_a = _mm256_permute2x128_si256(abcdefgh_45, ijklmnop_45, 0x31);
1752 Объявляет — __m256i a_p_b = _mm256_permute2x128_si256(abcdefgh_67, ijklmnop_67, 0x31);
1753 Объявляет — __m256i a_p_c = _mm256_permute2x128_si256(abcdefgh_89, ijklmnop_89, 0x31);
1754 Объявляет — __m256i a_p_d = _mm256_permute2x128_si256(abcdefgh_ab, ijklmnop_ab, 0x31);
1755 Объявляет — __m256i a_p_e = _mm256_permute2x128_si256(abcdefgh_cd, ijklmnop_cd, 0x31);
1756 Объявляет — __m256i a_p_f = _mm256_permute2x128_si256(abcdefgh_ef, ijklmnop_ef, 0x31);
1758 Записывает в kernel.packet[0] значение a_p_0
1759 Записывает в kernel.packet[1] значение a_p_1
1760 Записывает в kernel.packet[2] значение a_p_2
1761 Записывает в kernel.packet[3] значение a_p_3
1762 Записывает в kernel.packet[4] значение a_p_4
1763 Записывает в kernel.packet[5] значение a_p_5
1764 Записывает в kernel.packet[6] значение a_p_6
1765 Записывает в kernel.packet[7] значение a_p_7
1766 Записывает в kernel.packet[8] значение a_p_8
1767 Записывает в kernel.packet[9] значение a_p_9
1768 Записывает в kernel.packet[10] значение a_p_a
1769 Записывает в kernel.packet[11] значение a_p_b
1770 Записывает в kernel.packet[12] значение a_p_c
1771 Записывает в kernel.packet[13] значение a_p_d
1772 Записывает в kernel.packet[14] значение a_p_e
1773 Записывает в kernel.packet[15] значение a_p_f
```

<a id="sym-1792277"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1777 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet16h,8> & kernel)
```

AST с фрагментами · строки 1777–1807

```
1778 Объявляет — EIGEN_ALIGN64 half in[8][16];
1779 Вызывает pstore<half>(in[0], kernel.packet[0])
1780 Вызывает pstore<half>(in[1], kernel.packet[1])
1781 Вызывает pstore<half>(in[2], kernel.packet[2])
1782 Вызывает pstore<half>(in[3], kernel.packet[3])
1783 Вызывает pstore<half>(in[4], kernel.packet[4])
1784 Вызывает pstore<half>(in[5], kernel.packet[5])
1785 Вызывает pstore<half>(in[6], kernel.packet[6])
1786 Вызывает pstore<half>(in[7], kernel.packet[7])
1788 Объявляет — EIGEN_ALIGN64 half out[8][16];
1790 Цикл — for (int i = 0; i < 8; ++i)
1791   Цикл — for (int j = 0; j < 8; ++j)
1792     Записывает в out[i][j] значение in[j][2*i]
1794   Цикл — for (int j = 0; j < 8; ++j)
1795     Записывает в out[i][j+8] значение in[j][2*i+1]
1799 Записывает в kernel.packet[0] значение pload<Packet16h>(out[0])
1800 Записывает в kernel.packet[1] значение pload<Packet16h>(out[1])
1801 Записывает в kernel.packet[2] значение pload<Packet16h>(out[2])
1802 Записывает в kernel.packet[3] значение pload<Packet16h>(out[3])
1803 Записывает в kernel.packet[4] значение pload<Packet16h>(out[4])
1804 Записывает в kernel.packet[5] значение pload<Packet16h>(out[5])
1805 Записывает в kernel.packet[6] значение pload<Packet16h>(out[6])
1806 Записывает в kernel.packet[7] значение pload<Packet16h>(out[7])
```

<a id="sym-1792278"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1810 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet16h,4> & kernel)
```

AST с фрагментами · строки 1810–1838

```
1811 Объявляет — EIGEN_ALIGN64 half in[4][16];
1812 Вызывает pstore<half>(in[0], kernel.packet[0])
1813 Вызывает pstore<half>(in[1], kernel.packet[1])
1814 Вызывает pstore<half>(in[2], kernel.packet[2])
1815 Вызывает pstore<half>(in[3], kernel.packet[3])
1817 Объявляет — EIGEN_ALIGN64 half out[4][16];
1819 Цикл — for (int i = 0; i < 4; ++i)
1820   Цикл — for (int j = 0; j < 4; ++j)
1821     Записывает в out[i][j] значение in[j][4*i]
1823   Цикл — for (int j = 0; j < 4; ++j)
1824     Записывает в out[i][j+4] значение in[j][4*i+1]
1826   Цикл — for (int j = 0; j < 4; ++j)
1827     Записывает в out[i][j+8] значение in[j][4*i+2]
1829   Цикл — for (int j = 0; j < 4; ++j)
1830     Записывает в out[i][j+12] значение in[j][4*i+3]
1834 Записывает в kernel.packet[0] значение pload<Packet16h>(out[0])
1835 Записывает в kernel.packet[1] значение pload<Packet16h>(out[1])
1836 Записывает в kernel.packet[2] значение pload<Packet16h>(out[2])
1837 Записывает в kernel.packet[3] значение pload<Packet16h>(out[3])
```

<a id="sym-1792279"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1883 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pset1(const bfloat16 & from)
```

Возвращает результат _mm256_set1_epi16 с аргументами from.value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1883–1885

```
1884 Возвращает _mm256_set1_epi16(from.value)
```

<a id="sym-1792280"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1888 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::pfirst(const Packet16bf & from)
```

Границы Ctags · строки 1888–1892

```
1889 Объявляет — bfloat16 t;
1890 Записывает в t.value значение static_cast<unsigned short>(_mm256_extract_epi16(from, 0))
1891 Возвращает t
```

<a id="sym-1792281"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1895 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pload(const bfloat16 * from)
```

Границы Ctags · строки 1895–1897

```
1896 Возвращает _mm256_load_si256(reinterpret_cast<const __m256i*>(from))
```

<a id="sym-1792282"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1900 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::ploadu(const bfloat16 * from)
```

Границы Ctags · строки 1900–1902

```
1901 Возвращает _mm256_loadu_si256(reinterpret_cast<const __m256i*>(from))
```

<a id="sym-1792283"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1905 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(bfloat16 * to,const Packet16bf & from)
```

AST · строки 1905–1908

```
1907 Вызывает _mm256_store_si256(reinterpret_cast<__m256i*>(to), from)
```

<a id="sym-1792284"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1911 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(bfloat16 * to,const Packet16bf & from)
```

AST · строки 1911–1914

```
1913 Вызывает _mm256_storeu_si256(reinterpret_cast<__m256i*>(to), from)
```

<a id="sym-1792285"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1917 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::ploaddup(const bfloat16 * from)
```

AST · строки 1917–1928

```
1918 Объявляет — Packet16bf r;
1919 Объявляет — unsigned short a = from[0].value;
1920 Объявляет — unsigned short b = from[1].value;
1921 Объявляет — unsigned short c = from[2].value;
1922 Объявляет — unsigned short d = from[3].value;
1923 Объявляет — unsigned short e = from[4].value;
1924 Объявляет — unsigned short f = from[5].value;
1925 Объявляет — unsigned short g = from[6].value;
1926 Объявляет — unsigned short h = from[7].value;
1927 Возвращает _mm256_set_epi16(h, h, g, g, f, f, e, e, d, d, c, c, b, b, a, a)
```

<a id="sym-1792286"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1931 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::ploadquad(const bfloat16 * from)
```

AST · строки 1931–1938

```
1932 Объявляет — Packet16bf r;
1933 Объявляет — unsigned short a = from[0].value;
1934 Объявляет — unsigned short b = from[1].value;
1935 Объявляет — unsigned short c = from[2].value;
1936 Объявляет — unsigned short d = from[3].value;
1937 Возвращает _mm256_set_epi16(d, d, d, d, c, c, c, c, b, b, b, b, a, a, a, a)
```

<a id="sym-1792287"></a>

## Eigen::internal::Bf16ToF32

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1940 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::Bf16ToF32(const Packet16bf & a)
```

AST · строки 1940–1942

```
1941 Возвращает _mm512_castsi512_ps(_mm512_slli_epi32(_mm512_cvtepu16_epi32(a), 16))
```

<a id="sym-1792288"></a>

## Eigen::internal::F32ToBf16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1945 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::F32ToBf16(const Packet16f & a)
```

AST · строки 1945–1977

```
1946 Объявляет — Packet16bf r;
1948 Ветка препроцессора — #if defined(EIGEN_VECTORIZE_AVX512BF16) && EIGEN_GNUC_AT_LEAST(10, 1)
1952   Записывает в r значение (__m256i)(_mm512_cvtneps_pbh(a))
1954   Ветка препроцессора — #else
1955     Объявляет — __m512i t;
1956     Объявляет — __m512i input = _mm512_castps_si512(a);
1957     Объявляет — __m512i nan = _mm512_set1_epi32(0x7fc0);
1960     Записывает в t значение _mm512_and_si512(_mm512_srli_epi32(input, 16), _mm512_set1_epi32(1))
1962     Записывает в t значение _mm512_add_epi32(t, _mm512_set1_epi32(0x7fff))
1964     Записывает в t значение _mm512_add_epi32(t, input)
1966     Записывает в t значение _mm512_srli_epi32(t, 16)
1969     Объявляет — __mmask16 mask = _mm512_cmp_ps_mask(a, a, _CMP_ORD_Q);
1971     Записывает в t значение _mm512_mask_blend_epi32(mask, nan, t)
1973     Записывает в r значение _mm512_cvtepi32_epi16(t)
1976 Возвращает r
```

<a id="sym-1792289"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1980 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::ptrue(const Packet16bf & a)
```

AST · строки 1980–1982

```
1981 Возвращает ptrue<Packet8i>(a)
```

<a id="sym-1792290"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1985 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::por(const Packet16bf & a,const Packet16bf & b)
```

AST · строки 1985–1987

```
1986 Возвращает por<Packet8i>(a, b)
```

<a id="sym-1792291"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1990 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pxor(const Packet16bf & a,const Packet16bf & b)
```

AST · строки 1990–1992

```
1991 Возвращает pxor<Packet8i>(a, b)
```

<a id="sym-1792292"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 1995 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pand(const Packet16bf & a,const Packet16bf & b)
```

AST · строки 1995–1997

```
1996 Возвращает pand<Packet8i>(a, b)
```

<a id="sym-1792293"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2000 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pandnot(const Packet16bf & a,const Packet16bf & b)
```

AST · строки 2000–2003

```
2002 Возвращает pandnot<Packet8i>(a, b)
```

<a id="sym-1792294"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2006 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pselect(const Packet16bf & mask,const Packet16bf & a,const Packet16bf & b)
```

Возвращает результат _mm256_blendv_epi8 с аргументами b, a, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2006–2012

```
2011 Возвращает _mm256_blendv_epi8(b, a, mask)
```

<a id="sym-1792295"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2014 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pround(const Packet16bf & a)
```

Границы Ctags · строки 2014–2017

```
2016 Возвращает F32ToBf16(pround<Packet16f>(Bf16ToF32(a)))
```

<a id="sym-1792296"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2019 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::print(const Packet16bf & a)
```

Границы Ctags · строки 2019–2021

```
2020 Возвращает F32ToBf16(print<Packet16f>(Bf16ToF32(a)))
```

<a id="sym-1792297"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2023 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pceil(const Packet16bf & a)
```

Границы Ctags · строки 2023–2025

```
2024 Возвращает F32ToBf16(pceil<Packet16f>(Bf16ToF32(a)))
```

<a id="sym-1792298"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2027 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pfloor(const Packet16bf & a)
```

Границы Ctags · строки 2027–2029

```
2028 Возвращает F32ToBf16(pfloor<Packet16f>(Bf16ToF32(a)))
```

<a id="sym-1792299"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2032 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pcmp_eq(const Packet16bf & a,const Packet16bf & b)
```

AST · строки 2032–2035

```
2034 Возвращает Pack32To16(pcmp_eq(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1792300"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2038 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pcmp_le(const Packet16bf & a,const Packet16bf & b)
```

AST · строки 2038–2041

```
2040 Возвращает Pack32To16(pcmp_le(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1792301"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2044 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pcmp_lt(const Packet16bf & a,const Packet16bf & b)
```

AST · строки 2044–2047

```
2046 Возвращает Pack32To16(pcmp_lt(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1792302"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2050 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pcmp_lt_or_nan(const Packet16bf & a,const Packet16bf & b)
```

AST · строки 2050–2053

```
2052 Возвращает Pack32To16(pcmp_lt_or_nan(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1792303"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2056 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pnegate(const Packet16bf & a)
```

AST · строки 2056–2059

```
2057 Объявляет — Packet16bf sign_mask = _mm256_set1_epi16(static_cast<unsigned short>(0x8000));
2058 Возвращает _mm256_xor_si256(a, sign_mask)
```

<a id="sym-1792304"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2062 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pconj(const Packet16bf & a)
```

AST · строки 2062–2064

```
2063 Возвращает a
```

<a id="sym-1792305"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2067 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pabs(const Packet16bf & a)
```

AST · строки 2067–2070

```
2068 Объявляет — const __m256i sign_mask = _mm256_set1_epi16(static_cast<numext::uint16_t>(0x8000));
2069 Возвращает _mm256_andnot_si256(sign_mask, a)
```

<a id="sym-1792306"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2073 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::padd(const Packet16bf & a,const Packet16bf & b)
```

Границы Ctags · строки 2073–2076

```
2075 Возвращает F32ToBf16(padd<Packet16f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1792307"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2079 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::psub(const Packet16bf & a,const Packet16bf & b)
```

Границы Ctags · строки 2079–2082

```
2081 Возвращает F32ToBf16(psub<Packet16f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1792308"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2085 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pmul(const Packet16bf & a,const Packet16bf & b)
```

Границы Ctags · строки 2085–2088

```
2087 Возвращает F32ToBf16(pmul<Packet16f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1792309"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2091 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pdiv(const Packet16bf & a,const Packet16bf & b)
```

Границы Ctags · строки 2091–2094

```
2093 Возвращает F32ToBf16(pdiv<Packet16f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1792310"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2097 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pmin(const Packet16bf & a,const Packet16bf & b)
```

Границы Ctags · строки 2097–2100

```
2099 Возвращает F32ToBf16(pmin<Packet16f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1792311"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2103 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pmax(const Packet16bf & a,const Packet16bf & b)
```

Границы Ctags · строки 2103–2106

```
2105 Возвращает F32ToBf16(pmax<Packet16f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1792312"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2109 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::plset(const bfloat16 & a)
```

Границы Ctags · строки 2109–2111

```
2110 Возвращает F32ToBf16(plset<Packet16f>(static_cast<float>(a)))
```

<a id="sym-1792313"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2114 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::predux_half_dowto4(const Packet16bf & a)
```

AST · строки 2114–2118

```
2115 Объявляет — Packet8bf lane0 = _mm256_extractf128_si256(a, 0);
2116 Объявляет — Packet8bf lane1 = _mm256_extractf128_si256(a, 1);
2117 Возвращает padd<Packet8bf>(lane0, lane1)
```

<a id="sym-1792314"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2121 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux(const Packet16bf & p)
```

Границы Ctags · строки 2121–2123

```
2122 Возвращает static_cast<bfloat16>(predux<Packet16f>(Bf16ToF32(p)))
```

<a id="sym-1792315"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2126 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_mul(const Packet16bf & from)
```

AST · строки 2126–2128

```
2127 Возвращает static_cast<bfloat16>(predux_mul<Packet16f>(Bf16ToF32(from)))
```

<a id="sym-1792316"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2131 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_min(const Packet16bf & from)
```

AST · строки 2131–2133

```
2132 Возвращает static_cast<bfloat16>(predux_min<Packet16f>(Bf16ToF32(from)))
```

<a id="sym-1792317"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2136 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_max(const Packet16bf & from)
```

AST · строки 2136–2138

```
2137 Возвращает static_cast<bfloat16>(predux_max<Packet16f>(Bf16ToF32(from)))
```

<a id="sym-1792318"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2141 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::preverse(const Packet16bf & a)
```

AST · строки 2141–2150

```
2142 Объявляет — __m256i m = _mm256_setr_epi8(14,15,12,13,10,11,8,9,6,7,4,5,2,3,0,1, 14,15,12,13,10,11,8,9,6,7,4,5,2,3,0,1);
2145 Объявляет — Packet16bf res;
2147 Записывает в res значение _mm256_permute2x128_si256(a, a, 1)
2149 Возвращает _mm256_shuffle_epi8(res, m)
```

<a id="sym-1792319"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2153 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pgather(const bfloat16 * from,Index stride)
```

Возвращает результат _mm256_set_epi16 с аргументами  from[15*stride].value, from[14*stride].value, from[13*stride].value, from[12*stride].value, from[11*stride].value, from[10*stride].value, from[9*stride].value, from[8*stride].value, from[7*stride].value, from[6*stride].value, from[5*stride].value, from[4*stride].value, from[3*stride].value, from[2*stride].value, from[1*stride].value, from[0*stride].value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2153–2160

```
2155 Возвращает _mm256_set_epi16( from[15*stride].value, from[14*stride].value, from[13*stride].value, from[12*stride].value, from[11*stride].value, from[10*stride].value, from[9*stride].value, from[8*stride].value, from[7*stride].value, from[6*stride].value, from[5*stride].value, from[4*stride].value, from[3*stride].value, from[2*stride].value, from[1*stride].value, from[0*stride].value)
```

<a id="sym-1792320"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2163 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pscatter(bfloat16 * to,const Packet16bf & from,Index stride)
```

AST с фрагментами · строки 2163–2184

```
2166 Объявляет — EIGEN_ALIGN64 bfloat16 aux[16];
2167 Вызывает pstore(aux, from)
2168 Записывает в to[stride*0] значение aux[0]
2169 Записывает в to[stride*1] значение aux[1]
2170 Записывает в to[stride*2] значение aux[2]
2171 Записывает в to[stride*3] значение aux[3]
2172 Записывает в to[stride*4] значение aux[4]
2173 Записывает в to[stride*5] значение aux[5]
2174 Записывает в to[stride*6] значение aux[6]
2175 Записывает в to[stride*7] значение aux[7]
2176 Записывает в to[stride*8] значение aux[8]
2177 Записывает в to[stride*9] значение aux[9]
2178 Записывает в to[stride*10] значение aux[10]
2179 Записывает в to[stride*11] значение aux[11]
2180 Записывает в to[stride*12] значение aux[12]
2181 Записывает в to[stride*13] значение aux[13]
2182 Записывает в to[stride*14] значение aux[14]
2183 Записывает в to[stride*15] значение aux[15]
```

<a id="sym-1792321"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2186 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet16bf,16> & kernel)
```

AST · строки 2186–2274

```
2187 Объявляет — __m256i a = kernel.packet[0];
2188 Объявляет — __m256i b = kernel.packet[1];
2189 Объявляет — __m256i c = kernel.packet[2];
2190 Объявляет — __m256i d = kernel.packet[3];
2191 Объявляет — __m256i e = kernel.packet[4];
2192 Объявляет — __m256i f = kernel.packet[5];
2193 Объявляет — __m256i g = kernel.packet[6];
2194 Объявляет — __m256i h = kernel.packet[7];
2195 Объявляет — __m256i i = kernel.packet[8];
2196 Объявляет — __m256i j = kernel.packet[9];
2197 Объявляет — __m256i k = kernel.packet[10];
2198 Объявляет — __m256i l = kernel.packet[11];
2199 Объявляет — __m256i m = kernel.packet[12];
2200 Объявляет — __m256i n = kernel.packet[13];
2201 Объявляет — __m256i o = kernel.packet[14];
2202 Объявляет — __m256i p = kernel.packet[15];
2204 Объявляет — __m256i ab_07 = _mm256_unpacklo_epi16(a, b);
2205 Объявляет — __m256i cd_07 = _mm256_unpacklo_epi16(c, d);
2206 Объявляет — __m256i ef_07 = _mm256_unpacklo_epi16(e, f);
2207 Объявляет — __m256i gh_07 = _mm256_unpacklo_epi16(g, h);
2208 Объявляет — __m256i ij_07 = _mm256_unpacklo_epi16(i, j);
2209 Объявляет — __m256i kl_07 = _mm256_unpacklo_epi16(k, l);
2210 Объявляет — __m256i mn_07 = _mm256_unpacklo_epi16(m, n);
2211 Объявляет — __m256i op_07 = _mm256_unpacklo_epi16(o, p);
2213 Объявляет — __m256i ab_8f = _mm256_unpackhi_epi16(a, b);
2214 Объявляет — __m256i cd_8f = _mm256_unpackhi_epi16(c, d);
2215 Объявляет — __m256i ef_8f = _mm256_unpackhi_epi16(e, f);
2216 Объявляет — __m256i gh_8f = _mm256_unpackhi_epi16(g, h);
2217 Объявляет — __m256i ij_8f = _mm256_unpackhi_epi16(i, j);
2218 Объявляет — __m256i kl_8f = _mm256_unpackhi_epi16(k, l);
2219 Объявляет — __m256i mn_8f = _mm256_unpackhi_epi16(m, n);
2220 Объявляет — __m256i op_8f = _mm256_unpackhi_epi16(o, p);
2222 Объявляет — __m256i abcd_03 = _mm256_unpacklo_epi32(ab_07, cd_07);
2223 Объявляет — __m256i abcd_47 = _mm256_unpackhi_epi32(ab_07, cd_07);
2224 Объявляет — __m256i efgh_03 = _mm256_unpacklo_epi32(ef_07, gh_07);
2225 Объявляет — __m256i efgh_47 = _mm256_unpackhi_epi32(ef_07, gh_07);
2226 Объявляет — __m256i ijkl_03 = _mm256_unpacklo_epi32(ij_07, kl_07);
2227 Объявляет — __m256i ijkl_47 = _mm256_unpackhi_epi32(ij_07, kl_07);
2228 Объявляет — __m256i mnop_03 = _mm256_unpacklo_epi32(mn_07, op_07);
2229 Объявляет — __m256i mnop_47 = _mm256_unpackhi_epi32(mn_07, op_07);
2231 Объявляет — __m256i abcd_8b = _mm256_unpacklo_epi32(ab_8f, cd_8f);
2232 Объявляет — __m256i abcd_cf = _mm256_unpackhi_epi32(ab_8f, cd_8f);
2233 Объявляет — __m256i efgh_8b = _mm256_unpacklo_epi32(ef_8f, gh_8f);
2234 Объявляет — __m256i efgh_cf = _mm256_unpackhi_epi32(ef_8f, gh_8f);
2235 Объявляет — __m256i ijkl_8b = _mm256_unpacklo_epi32(ij_8f, kl_8f);
2236 Объявляет — __m256i ijkl_cf = _mm256_unpackhi_epi32(ij_8f, kl_8f);
2237 Объявляет — __m256i mnop_8b = _mm256_unpacklo_epi32(mn_8f, op_8f);
2238 Объявляет — __m256i mnop_cf = _mm256_unpackhi_epi32(mn_8f, op_8f);
2240 Объявляет — __m256i abcdefgh_01 = _mm256_unpacklo_epi64(abcd_03, efgh_03);
2241 Объявляет — __m256i abcdefgh_23 = _mm256_unpackhi_epi64(abcd_03, efgh_03);
2242 Объявляет — __m256i ijklmnop_01 = _mm256_unpacklo_epi64(ijkl_03, mnop_03);
2243 Объявляет — __m256i ijklmnop_23 = _mm256_unpackhi_epi64(ijkl_03, mnop_03);
2244 Объявляет — __m256i abcdefgh_45 = _mm256_unpacklo_epi64(abcd_47, efgh_47);
2245 Объявляет — __m256i abcdefgh_67 = _mm256_unpackhi_epi64(abcd_47, efgh_47);
2246 Объявляет — __m256i ijklmnop_45 = _mm256_unpacklo_epi64(ijkl_47, mnop_47);
2247 Объявляет — __m256i ijklmnop_67 = _mm256_unpackhi_epi64(ijkl_47, mnop_47);
2248 Объявляет — __m256i abcdefgh_89 = _mm256_unpacklo_epi64(abcd_8b, efgh_8b);
2249 Объявляет — __m256i abcdefgh_ab = _mm256_unpackhi_epi64(abcd_8b, efgh_8b);
2250 Объявляет — __m256i ijklmnop_89 = _mm256_unpacklo_epi64(ijkl_8b, mnop_8b);
2251 Объявляет — __m256i ijklmnop_ab = _mm256_unpackhi_epi64(ijkl_8b, mnop_8b);
2252 Объявляет — __m256i abcdefgh_cd = _mm256_unpacklo_epi64(abcd_cf, efgh_cf);
2253 Объявляет — __m256i abcdefgh_ef = _mm256_unpackhi_epi64(abcd_cf, efgh_cf);
2254 Объявляет — __m256i ijklmnop_cd = _mm256_unpacklo_epi64(ijkl_cf, mnop_cf);
2255 Объявляет — __m256i ijklmnop_ef = _mm256_unpackhi_epi64(ijkl_cf, mnop_cf);
2258 Записывает в kernel.packet[0] значение _mm256_permute2x128_si256(abcdefgh_01, ijklmnop_01, 0x20)
2259 Записывает в kernel.packet[1] значение _mm256_permute2x128_si256(abcdefgh_23, ijklmnop_23, 0x20)
2260 Записывает в kernel.packet[2] значение _mm256_permute2x128_si256(abcdefgh_45, ijklmnop_45, 0x20)
2261 Записывает в kernel.packet[3] значение _mm256_permute2x128_si256(abcdefgh_67, ijklmnop_67, 0x20)
2262 Записывает в kernel.packet[4] значение _mm256_permute2x128_si256(abcdefgh_89, ijklmnop_89, 0x20)
2263 Записывает в kernel.packet[5] значение _mm256_permute2x128_si256(abcdefgh_ab, ijklmnop_ab, 0x20)
2264 Записывает в kernel.packet[6] значение _mm256_permute2x128_si256(abcdefgh_cd, ijklmnop_cd, 0x20)
2265 Записывает в kernel.packet[7] значение _mm256_permute2x128_si256(abcdefgh_ef, ijklmnop_ef, 0x20)
2266 Записывает в kernel.packet[8] значение _mm256_permute2x128_si256(abcdefgh_01, ijklmnop_01, 0x31)
2267 Записывает в kernel.packet[9] значение _mm256_permute2x128_si256(abcdefgh_23, ijklmnop_23, 0x31)
2268 Записывает в kernel.packet[10] значение _mm256_permute2x128_si256(abcdefgh_45, ijklmnop_45, 0x31)
2269 Записывает в kernel.packet[11] значение _mm256_permute2x128_si256(abcdefgh_67, ijklmnop_67, 0x31)
2270 Записывает в kernel.packet[12] значение _mm256_permute2x128_si256(abcdefgh_89, ijklmnop_89, 0x31)
2271 Записывает в kernel.packet[13] значение _mm256_permute2x128_si256(abcdefgh_ab, ijklmnop_ab, 0x31)
2272 Записывает в kernel.packet[14] значение _mm256_permute2x128_si256(abcdefgh_cd, ijklmnop_cd, 0x31)
2273 Записывает в kernel.packet[15] значение _mm256_permute2x128_si256(abcdefgh_ef, ijklmnop_ef, 0x31)
```

<a id="sym-1792322"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/PacketMath.h, строка 2276 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet16bf,4> & kernel)
```

AST · строки 2276–2297

```
2277 Объявляет — __m256i a = kernel.packet[0];
2278 Объявляет — __m256i b = kernel.packet[1];
2279 Объявляет — __m256i c = kernel.packet[2];
2280 Объявляет — __m256i d = kernel.packet[3];
2282 Объявляет — __m256i ab_07 = _mm256_unpacklo_epi16(a, b);
2283 Объявляет — __m256i cd_07 = _mm256_unpacklo_epi16(c, d);
2284 Объявляет — __m256i ab_8f = _mm256_unpackhi_epi16(a, b);
2285 Объявляет — __m256i cd_8f = _mm256_unpackhi_epi16(c, d);
2287 Объявляет — __m256i abcd_03 = _mm256_unpacklo_epi32(ab_07, cd_07);
2288 Объявляет — __m256i abcd_47 = _mm256_unpackhi_epi32(ab_07, cd_07);
2289 Объявляет — __m256i abcd_8b = _mm256_unpacklo_epi32(ab_8f, cd_8f);
2290 Объявляет — __m256i abcd_cf = _mm256_unpackhi_epi32(ab_8f, cd_8f);
2293 Записывает в kernel.packet[0] значение _mm256_permute2x128_si256(abcd_03, abcd_47, 0x20)
2294 Записывает в kernel.packet[1] значение _mm256_permute2x128_si256(abcd_8b, abcd_cf, 0x20)
2295 Записывает в kernel.packet[2] значение _mm256_permute2x128_si256(abcd_03, abcd_47, 0x31)
2296 Записывает в kernel.packet[3] значение _mm256_permute2x128_si256(abcd_8b, abcd_cf, 0x31)
```

<a id="sym-1792323"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/TypeCasting.h, строка 17 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::pcast(const Packet16f & a)
```

Возвращает результат _mm512_cvttps_epi32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–19

```
18 Возвращает _mm512_cvttps_epi32(a)
```

<a id="sym-1792324"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/TypeCasting.h, строка 21 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pcast(const Packet16i & a)
```

Возвращает результат _mm512_cvtepi32_ps с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–23

```
22 Возвращает _mm512_cvtepi32_ps(a)
```

<a id="sym-1792325"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/TypeCasting.h, строка 25 · function

```
EIGEN_STRONG_INLINE Packet16i Eigen::internal::preinterpret(const Packet16f & a)
```

Возвращает результат _mm512_castps_si512 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–27

```
26 Возвращает _mm512_castps_si512(a)
```

<a id="sym-1792326"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/TypeCasting.h, строка 29 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::preinterpret(const Packet16i & a)
```

Возвращает результат _mm512_castsi512_ps с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–31

```
30 Возвращает _mm512_castsi512_ps(a)
```

<a id="sym-1792327"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/TypeCasting.h, строка 42 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pcast(const Packet16h & a)
```

Возвращает результат half2float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–44

```
43 Возвращает half2float(a)
```

<a id="sym-1792328"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/TypeCasting.h, строка 55 · function

```
EIGEN_STRONG_INLINE Packet16h Eigen::internal::pcast(const Packet16f & a)
```

Возвращает результат float2half с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–57

```
56 Возвращает float2half(a)
```

<a id="sym-1792329"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/TypeCasting.h, строка 68 · function

```
EIGEN_STRONG_INLINE Packet16f Eigen::internal::pcast(const Packet16bf & a)
```

Возвращает результат Bf16ToF32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–70

```
69 Возвращает Bf16ToF32(a)
```

<a id="sym-1792330"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AVX512/TypeCasting.h, строка 81 · function

```
EIGEN_STRONG_INLINE Packet16bf Eigen::internal::pcast(const Packet16f & a)
```

Возвращает результат F32ToBf16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–83

```
82 Возвращает F32ToBf16(a)
```

<a id="sym-1792331"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 32 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1792332"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 33 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf(const Packet4f & a)
```

Границы Ctags · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1792333"></a>

## Eigen::internal::Packet2cf::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 35 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::Packet2cf::pmul(const Packet2cf & a,const Packet2cf & b)
```

AST · строки 35–52

```
37 Объявляет — Packet4f v1, v2;
40 Записывает в v1 значение vec_perm(a.v, a.v, p16uc_PSET32_WODD)
42 Записывает в v2 значение vec_perm(a.v, a.v, p16uc_PSET32_WEVEN)
44 Записывает в v1 значение vec_madd(v1, b.v, p4f_ZERO)
46 Записывает в v2 значение vec_madd(v2, b.v, p4f_ZERO)
47 Записывает в v2 значение reinterpret_cast<Packet4f>(pxor(v2, reinterpret_cast<Packet4f>(p4ui_CONJ_XOR)))
49 Записывает в v2 значение vec_perm(v2, v2, p16uc_COMPLEX32_REV)
51 Возвращает Packet2cf(padd<Packet4f>(v1, v2))
```

<a id="sym-1792334"></a>

## Eigen::internal::Packet2cf::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 54 · function

```
EIGEN_STRONG_INLINE Packet2cf & Eigen::internal::Packet2cf::operator *=(const Packet2cf & b)
```

Границы Ctags · строки 54–57

```
55 Записывает в v значение pmul(Packet2cf(*this), b).v
56 Возвращает *this
```

<a id="sym-1792335"></a>

## Eigen::internal::Packet2cf::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 58 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::Packet2cf::operator *(const Packet2cf & b) const
```

AST · строки 58–60

```
59 Возвращает Packet2cf(*this) *= b
```

<a id="sym-1792336"></a>

## Eigen::internal::Packet2cf::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 62 · function

```
EIGEN_STRONG_INLINE Packet2cf & Eigen::internal::Packet2cf::operator +=(const Packet2cf & b)
```

Границы Ctags · строки 62–65

```
63 Записывает в v значение padd(v, b.v)
64 Возвращает *this
```

<a id="sym-1792337"></a>

## Eigen::internal::Packet2cf::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 66 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::Packet2cf::operator +(const Packet2cf & b) const
```

AST · строки 66–68

```
67 Возвращает Packet2cf(*this) += b
```

<a id="sym-1792338"></a>

## Eigen::internal::Packet2cf::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 69 · function

```
EIGEN_STRONG_INLINE Packet2cf & Eigen::internal::Packet2cf::operator -=(const Packet2cf & b)
```

Границы Ctags · строки 69–72

```
70 Записывает в v значение psub(v, b.v)
71 Возвращает *this
```

<a id="sym-1792339"></a>

## Eigen::internal::Packet2cf::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 73 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::Packet2cf::operator -(const Packet2cf & b) const
```

AST · строки 73–75

```
74 Возвращает Packet2cf(*this) -= b
```

<a id="sym-1792340"></a>

## Eigen::internal::Packet2cf::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 76 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::Packet2cf::operator -(void) const
```

Возвращает результат Packet2cf с аргументами -v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–78

```
77 Возвращает Packet2cf(-v)
```

<a id="sym-1792341"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 112 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pset1(const std::complex<float> & from)
```

Границы Ctags · строки 112–121

```
114 Объявляет — Packet2cf res;
115 Если ((std::ptrdiff_t(&from) % 16) == 0)
116   Записывает в res.v значение pload<Packet4f>((const float *)&from)
117 Иначе
118   Записывает в res.v значение ploadu<Packet4f>((const float *)&from)
119 Записывает в res.v значение vec_perm(res.v, res.v, p16uc_PSET64_HI)
120 Возвращает res
```

<a id="sym-1792342"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 123 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pload(const std::complex<float> * from)
```

Границы Ctags · строки 123–123

```
123 Возвращает Packet2cf(pload<Packet4f>((const float *) from))
```

<a id="sym-1792343"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 124 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::ploadu(const std::complex<float> * from)
```

Границы Ctags · строки 124–124

```
124 Возвращает Packet2cf(ploadu<Packet4f>((const float*) from))
```

<a id="sym-1792344"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 125 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::ploaddup(const std::complex<float> * from)
```

Границы Ctags · строки 125–125

```
125 Возвращает pset1<Packet2cf>(*from)
```

<a id="sym-1792345"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 127 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<float> * to,const Packet2cf & from)
```

AST · строки 127–127

```
127 Вызывает pstore((float*)to, from.v)
```

<a id="sym-1792346"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 128 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<float> * to,const Packet2cf & from)
```

AST · строки 128–128

```
128 Вызывает pstoreu((float*)to, from.v)
```

<a id="sym-1792347"></a>

## Eigen::internal::pload2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 130 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pload2(const std::complex<float> * from0,const std::complex<float> * from1)
```

AST · строки 130–147

```
132 Объявляет — Packet4f res0, res1;
133 Ветка препроцессора — #ifdef __VSX__
134   Операция — __asm__ ("lxsdx %x0,%y1" : "=wa" (res0) : "Z" (*from0))
135   Операция — __asm__ ("lxsdx %x0,%y1" : "=wa" (res1) : "Z" (*from1))
136   Ветка препроцессора — #ifdef _BIG_ENDIAN
137     Операция — __asm__ ("xxpermdi %x0, %x1, %x2, 0" : "=wa" (res0) : "wa" (res0), "wa" (res1))
138     Ветка препроцессора — #else
139       Операция — __asm__ ("xxpermdi %x0, %x2, %x1, 0" : "=wa" (res0) : "wa" (res0), "wa" (res1))
141   Ветка препроцессора — #else
142     Записывает в *reinterpret_cast<std::complex<float> *>(&res0) значение *from0
143     Записывает в *reinterpret_cast<std::complex<float> *>(&res1) значение *from1
144     Записывает в res0 значение vec_perm(res0, res1, p16uc_TRANSPOSE64_HI)
146 Возвращает Packet2cf(res0)
```

<a id="sym-1792348"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 149 · function

```
EIGEN_DEVICE_FUNC Packet2cf Eigen::internal::pgather(const std::complex<float> * from,Index stride)
```

Границы Ctags с фрагментами · строки 149–155

```
151 Объявляет — EIGEN_ALIGN16 std::complex<float> af[2];
152 Записывает в af[0] значение from[0*stride]
153 Записывает в af[1] значение from[1*stride]
154 Возвращает pload<Packet2cf>(af)
```

<a id="sym-1792349"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 156 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<float> * to,const Packet2cf & from,Index stride)
```

AST с фрагментами · строки 156–162

```
158 Объявляет — EIGEN_ALIGN16 std::complex<float> af[2];
159 Вызывает pstore<std::complex<float> >((std::complex<float> *) af, from)
160 Записывает в to[0*stride] значение af[0]
161 Записывает в to[1*stride] значение af[1]
```

<a id="sym-1792350"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 164 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::padd(const Packet2cf & a,const Packet2cf & b)
```

Возвращает результат Packet2cf с аргументами a.v + b.v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164–164

```
164 Возвращает Packet2cf(a.v + b.v)
```

<a id="sym-1792351"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 165 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::psub(const Packet2cf & a,const Packet2cf & b)
```

Возвращает результат Packet2cf с аргументами a.v - b.v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 165–165

```
165 Возвращает Packet2cf(a.v - b.v)
```

<a id="sym-1792352"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 166 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pnegate(const Packet2cf & a)
```

AST · строки 166–166

```
166 Возвращает Packet2cf(pnegate(a.v))
```

<a id="sym-1792353"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 167 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pconj(const Packet2cf & a)
```

AST · строки 167–167

```
167 Возвращает Packet2cf(pxor<Packet4f>(a.v, reinterpret_cast<Packet4f>(p4ui_CONJ_XOR)))
```

<a id="sym-1792354"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 169 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pand(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 169–169

```
169 Возвращает Packet2cf(pand<Packet4f>(a.v, b.v))
```

<a id="sym-1792355"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 170 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::por(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 170–170

```
170 Возвращает Packet2cf(por<Packet4f>(a.v, b.v))
```

<a id="sym-1792356"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 171 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pxor(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 171–171

```
171 Возвращает Packet2cf(pxor<Packet4f>(a.v, b.v))
```

<a id="sym-1792357"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 172 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pandnot(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 172–172

```
172 Возвращает Packet2cf(pandnot<Packet4f>(a.v, b.v))
```

<a id="sym-1792358"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 174 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const std::complex<float> * addr)
```

Передаёт управление EIGEN_PPC_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 174–174

```
174 Вызывает EIGEN_PPC_PREFETCH(addr)
```

<a id="sym-1792359"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 176 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::pfirst(const Packet2cf & a)
```

Границы Ctags с фрагментами · строки 176–182

```
178 Объявляет — EIGEN_ALIGN16 std::complex<float> res[2];
179 Вызывает pstore((float *)&res, a.v)
181 Возвращает res[0]
```

<a id="sym-1792360"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 184 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::preverse(const Packet2cf & a)
```

AST · строки 184–189

```
186 Объявляет — Packet4f rev_a;
187 Записывает в rev_a значение vec_perm(a.v, a.v, p16uc_COMPLEX32_REV2)
188 Возвращает Packet2cf(rev_a)
```

<a id="sym-1792361"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 191 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux(const Packet2cf & a)
```

Границы Ctags · строки 191–197

```
193 Объявляет — Packet4f b;
194 Записывает в b значение vec_sld(a.v, a.v, 8)
195 Записывает в b значение padd<Packet4f>(a.v, b)
196 Возвращает pfirst<Packet2cf>(Packet2cf(b))
```

<a id="sym-1792362"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 199 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux_mul(const Packet2cf & a)
```

Границы Ctags · строки 199–207

```
201 Объявляет — Packet4f b;
202 Объявляет — Packet2cf prod;
203 Записывает в b значение vec_sld(a.v, a.v, 8)
204 Записывает в prod значение pmul<Packet2cf>(a, Packet2cf(b))
206 Возвращает pfirst<Packet2cf>(prod)
```

<a id="sym-1792363"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 209 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet2cf,Packet4f)
```

Границы Ctags · строки 209–217

```
214 Объявляет — Packet2cf res = pmul(a, pconj(b));
215 Объявляет — Packet4f s = pmul<Packet4f>(b.v, b.v);
216 Возвращает Packet2cf(pdiv(res.v, padd<Packet4f>(s, vec_perm(s, s, p16uc_COMPLEX32_REV))))
```

<a id="sym-1792364"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 219 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcplxflip(const Packet2cf & x)
```

AST · строки 219–222

```
221 Возвращает Packet2cf(vec_perm(x.v, x.v, p16uc_COMPLEX32_REV))
```

<a id="sym-1792365"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 224 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet2cf,2> & kernel)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_COMPLEX32_ALTIVEC_H
```

AST · строки 224–229

```
226 Объявляет — Packet4f tmp = vec_perm(kernel.packet[0].v, kernel.packet[1].v, p16uc_TRANSPOSE64_HI);
227 Записывает в kernel.packet[1].v значение vec_perm(kernel.packet[0].v, kernel.packet[1].v, p16uc_TRANSPOSE64_LO)
228 Записывает в kernel.packet[0].v значение tmp
```

<a id="sym-1792366"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 231 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcmp_eq(const Packet2cf & a,const Packet2cf & b)
```

AST · строки 231–234

```
232 Объявляет — Packet4f eq = reinterpret_cast<Packet4f>(vec_cmpeq(a.v,b.v));
233 Возвращает Packet2cf(vec_and(eq, vec_perm(eq, eq, p16uc_COMPLEX32_REV)))
```

<a id="sym-1792367"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 237 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pblend(const Selector<2> & ifPacket,const Packet2cf & thenPacket,const Packet2cf & elsePacket)
```

AST · строки 237–241

```
238 Объявляет — Packet2cf result;
239 Записывает в result.v значение reinterpret_cast<Packet4f>(pblend<Packet2d>(ifPacket, reinterpret_cast<Packet2d>(thenPacket.v), reinterpret_cast<Packet2d>(elsePacket.v)))
240 Возвращает result
```

<a id="sym-1792368"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 244 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::psqrt(const Packet2cf & a)
```

Границы Ctags · строки 244–247

```
246 Возвращает psqrt_complex<Packet2cf>(a)
```

<a id="sym-1792369"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 253 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd()
```

AST · строки 253–253

```
253 Пустое тело функции.
```

<a id="sym-1792370"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 254 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd(const Packet2d & a)
```

Границы Ctags · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-1792371"></a>

## Eigen::internal::Packet1cd::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 256 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::Packet1cd::pmul(const Packet1cd & a,const Packet1cd & b)
```

AST · строки 256–272

```
258 Объявляет — Packet2d a_re, a_im, v1, v2;
261 Записывает в a_re значение vec_perm(a.v, a.v, p16uc_PSET64_HI)
263 Записывает в a_im значение vec_perm(a.v, a.v, p16uc_PSET64_LO)
265 Записывает в v1 значение vec_madd(a_re, b.v, p2d_ZERO)
267 Записывает в v2 значение vec_madd(a_im, b.v, p2d_ZERO)
268 Записывает в v2 значение reinterpret_cast<Packet2d>(vec_sld(reinterpret_cast<Packet4ui>(v2), reinterpret_cast<Packet4ui>(v2), 8))
269 Записывает в v2 значение pxor(v2, reinterpret_cast<Packet2d>(p2ul_CONJ_XOR1))
271 Возвращает Packet1cd(padd<Packet2d>(v1, v2))
```

<a id="sym-1792372"></a>

## Eigen::internal::Packet1cd::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 274 · function

```
EIGEN_STRONG_INLINE Packet1cd & Eigen::internal::Packet1cd::operator *=(const Packet1cd & b)
```

Границы Ctags · строки 274–277

```
275 Записывает в v значение pmul(Packet1cd(*this), b).v
276 Возвращает *this
```

<a id="sym-1792373"></a>

## Eigen::internal::Packet1cd::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 278 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::Packet1cd::operator *(const Packet1cd & b) const
```

AST · строки 278–280

```
279 Возвращает Packet1cd(*this) *= b
```

<a id="sym-1792374"></a>

## Eigen::internal::Packet1cd::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 282 · function

```
EIGEN_STRONG_INLINE Packet1cd & Eigen::internal::Packet1cd::operator +=(const Packet1cd & b)
```

Границы Ctags · строки 282–285

```
283 Записывает в v значение padd(v, b.v)
284 Возвращает *this
```

<a id="sym-1792375"></a>

## Eigen::internal::Packet1cd::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 286 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::Packet1cd::operator +(const Packet1cd & b) const
```

AST · строки 286–288

```
287 Возвращает Packet1cd(*this) += b
```

<a id="sym-1792376"></a>

## Eigen::internal::Packet1cd::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 289 · function

```
EIGEN_STRONG_INLINE Packet1cd & Eigen::internal::Packet1cd::operator -=(const Packet1cd & b)
```

Границы Ctags · строки 289–292

```
290 Записывает в v значение psub(v, b.v)
291 Возвращает *this
```

<a id="sym-1792377"></a>

## Eigen::internal::Packet1cd::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 293 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::Packet1cd::operator -(const Packet1cd & b) const
```

AST · строки 293–295

```
294 Возвращает Packet1cd(*this) -= b
```

<a id="sym-1792378"></a>

## Eigen::internal::Packet1cd::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 296 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::Packet1cd::operator -(void) const
```

Возвращает результат Packet1cd с аргументами -v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–298

```
297 Возвращает Packet1cd(-v)
```

<a id="sym-1792379"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 329 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pload(const std::complex<double> * from)
```

Границы Ctags · строки 329–329

```
329 Возвращает Packet1cd(pload<Packet2d>((const double*)from))
```

<a id="sym-1792380"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 330 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::ploadu(const std::complex<double> * from)
```

Границы Ctags · строки 330–330

```
330 Возвращает Packet1cd(ploadu<Packet2d>((const double*)from))
```

<a id="sym-1792381"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 331 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<double> * to,const Packet1cd & from)
```

AST · строки 331–331

```
331 Вызывает pstore((double*)to, from.v)
```

<a id="sym-1792382"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 332 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<double> * to,const Packet1cd & from)
```

AST · строки 332–332

```
332 Вызывает pstoreu((double*)to, from.v)
```

<a id="sym-1792383"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 334 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pset1(const std::complex<double> & from)
```

Границы Ctags · строки 334–335

```
335 Возвращает ploadu<Packet1cd>(&from)
```

<a id="sym-1792384"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 337 · function

```
EIGEN_DEVICE_FUNC Packet1cd Eigen::internal::pgather(const std::complex<double> * from,Index)
```

Границы Ctags · строки 337–340

```
339 Возвращает pload<Packet1cd>(from)
```

<a id="sym-1792385"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 341 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<double> * to,const Packet1cd & from,Index)
```

AST · строки 341–344

```
343 Вызывает pstore<std::complex<double> >(to, from)
```

<a id="sym-1792386"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 346 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::padd(const Packet1cd & a,const Packet1cd & b)
```

Возвращает результат Packet1cd с аргументами a.v + b.v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 346–346

```
346 Возвращает Packet1cd(a.v + b.v)
```

<a id="sym-1792387"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 347 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::psub(const Packet1cd & a,const Packet1cd & b)
```

Возвращает результат Packet1cd с аргументами a.v - b.v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 347–347

```
347 Возвращает Packet1cd(a.v - b.v)
```

<a id="sym-1792388"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 348 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pnegate(const Packet1cd & a)
```

AST · строки 348–348

```
348 Возвращает Packet1cd(pnegate(Packet2d(a.v)))
```

<a id="sym-1792389"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 349 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pconj(const Packet1cd & a)
```

AST · строки 349–349

```
349 Возвращает Packet1cd(pxor(a.v, reinterpret_cast<Packet2d>(p2ul_CONJ_XOR2)))
```

<a id="sym-1792390"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 351 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pand(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 351–351

```
351 Возвращает Packet1cd(pand(a.v,b.v))
```

<a id="sym-1792391"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 352 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::por(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 352–352

```
352 Возвращает Packet1cd(por(a.v,b.v))
```

<a id="sym-1792392"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 353 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pxor(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 353–353

```
353 Возвращает Packet1cd(pxor(a.v,b.v))
```

<a id="sym-1792393"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 354 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pandnot(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 354–354

```
354 Возвращает Packet1cd(pandnot(a.v, b.v))
```

<a id="sym-1792394"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 356 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::ploaddup(const std::complex<double> * from)
```

Границы Ctags · строки 356–356

```
356 Возвращает pset1<Packet1cd>(*from)
```

<a id="sym-1792395"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 358 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const std::complex<double> * addr)
```

Передаёт управление EIGEN_PPC_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 358–358

```
358 Вызывает EIGEN_PPC_PREFETCH(addr)
```

<a id="sym-1792396"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 360 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::pfirst(const Packet1cd & a)
```

Границы Ctags с фрагментами · строки 360–366

```
362 Объявляет — EIGEN_ALIGN16 std::complex<double> res[2];
363 Вызывает pstore<std::complex<double> >(res, a)
365 Возвращает res[0]
```

<a id="sym-1792397"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 368 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::preverse(const Packet1cd & a)
```

AST · строки 368–368

```
368 Возвращает a
```

<a id="sym-1792398"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 370 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux(const Packet1cd & a)
```

Возвращает результат pfirst с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 370–370

```
370 Возвращает pfirst(a)
```

<a id="sym-1792399"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 372 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux_mul(const Packet1cd & a)
```

Возвращает результат pfirst с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 372–372

```
372 Возвращает pfirst(a)
```

<a id="sym-1792400"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 374 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet1cd,Packet2d)
```

Границы Ctags · строки 374–382

```
379 Объявляет — Packet1cd res = pmul(a,pconj(b));
380 Объявляет — Packet2d s = pmul<Packet2d>(b.v, b.v);
381 Возвращает Packet1cd(pdiv(res.v, padd<Packet2d>(s, vec_perm(s, s, p16uc_REVERSE64))))
```

<a id="sym-1792401"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 384 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pcplxflip(const Packet1cd & x)
```

AST · строки 384–387

```
386 Возвращает Packet1cd(preverse(Packet2d(x.v)))
```

<a id="sym-1792402"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 389 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet1cd,2> & kernel)
```

AST · строки 389–394

```
391 Объявляет — Packet2d tmp = vec_perm(kernel.packet[0].v, kernel.packet[1].v, p16uc_TRANSPOSE64_HI);
392 Записывает в kernel.packet[1].v значение vec_perm(kernel.packet[0].v, kernel.packet[1].v, p16uc_TRANSPOSE64_LO)
393 Записывает в kernel.packet[0].v значение tmp
```

<a id="sym-1792403"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 396 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pcmp_eq(const Packet1cd & a,const Packet1cd & b)
```

AST · строки 396–405

```
399 Объявляет — Packet2d eq = reinterpret_cast<Packet2d>(vec_cmpeq(a.v,b.v));
402 Объявляет — Packet2d eq_swapped = reinterpret_cast<Packet2d>(vec_sld(reinterpret_cast<Packet4ui>(eq), reinterpret_cast<Packet4ui>(eq), 8));
404 Возвращает Packet1cd(vec_and(eq, eq_swapped))
```

<a id="sym-1792404"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/Complex.h, строка 407 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::psqrt(const Packet1cd & a)
```

Границы Ctags · строки 407–410

```
409 Возвращает psqrt_complex<Packet1cd>(a)
```

<a id="sym-1792405"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MathFunctions.h, строка 20 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::plog(const Packet4f & _x)
```

Возвращает результат plog_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает plog_float(_x)
```

<a id="sym-1792406"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MathFunctions.h, строка 26 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::pexp(const Packet4f & _x)
```

Возвращает результат pexp_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает pexp_float(_x)
```

<a id="sym-1792407"></a>

## Eigen::internal::psin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MathFunctions.h, строка 32 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::psin(const Packet4f & _x)
```

Возвращает результат psin_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает psin_float(_x)
```

<a id="sym-1792408"></a>

## Eigen::internal::pcos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MathFunctions.h, строка 38 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::pcos(const Packet4f & _x)
```

Возвращает результат pcos_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает pcos_float(_x)
```

<a id="sym-1792409"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MathFunctions.h, строка 45 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::prsqrt(const Packet4f & x)
```

Возвращает результат vec_rsqrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает vec_rsqrt(x)
```

<a id="sym-1792410"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MathFunctions.h, строка 54 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::prsqrt(const Packet2d & x)
```

Возвращает результат vec_rsqrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает vec_rsqrt(x)
```

<a id="sym-1792411"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MathFunctions.h, строка 61 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::psqrt(const Packet4f & x)
```

Возвращает результат vec_sqrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает vec_sqrt(x)
```

<a id="sym-1792412"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MathFunctions.h, строка 67 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::psqrt(const Packet2d & x)
```

Возвращает результат vec_sqrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает vec_sqrt(x)
```

<a id="sym-1792413"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MathFunctions.h, строка 73 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::pexp(const Packet2d & _x)
```

Возвращает результат pexp_double с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает pexp_double(_x)
```

<a id="sym-1792414"></a>

## Eigen::internal::ptanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MathFunctions.h, строка 82 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::ptanh(const Packet4f & x)
```

Возвращает результат internal::generic_fast_tanh_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–84

```
83 Возвращает internal::generic_fast_tanh_float(x)
```

<a id="sym-1792415"></a>

## Eigen::internal::getAdjointVal

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 120 · function

```
EIGEN_ALWAYS_INLINE std::complex<Scalar> Eigen::internal::getAdjointVal(Index i,Index j,const_blas_data_mapper<std::complex<Scalar>,Index,StorageOrder> & dt)
```

Границы Ctags · строки 120–136

```
122 Объявляет — std::complex<Scalar> v;
123 Если (i < j)
125   Вызывает v.real( dt(j,i).real())
126   Вызывает v.imag(-dt(j,i).imag())
127 Иначе
127   Если (i > j)
129     Вызывает v.real( dt(i,j).real())
130     Вызывает v.imag( dt(i,j).imag())
131   Иначе
132     Вызывает v.real( dt(i,j).real())
133     Вызывает v.imag((Scalar)0.0)
135 Возвращает v
```

<a id="sym-1792416"></a>

## Eigen::internal::symm_pack_complex_rhs_helper

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 139 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::symm_pack_complex_rhs_helper(std::complex<Scalar> * blockB,const std::complex<Scalar> * _rhs,Index rhsStride,Index rows,Index cols,Index k2)
```

AST · строки 139–186

```
141 Объявляет — const Index depth = k2 + rows;
142 Объявляет — const_blas_data_mapper<std::complex<Scalar>, Index, StorageOrder> rhs(_rhs, rhsStride);
143 Объявляет — const Index vectorSize = N*quad_traits<Scalar>::vectorsize;
144 Объявляет — const Index vectorDelta = vectorSize * rows;
145 Объявляет — Scalar* blockBf = reinterpret_cast<Scalar *>(blockB);
147 Объявляет — Index rir = 0, rii, j = 0;
148 Цикл — for(; j + vectorSize <= cols; j+=vectorSize)
150   Записывает в rii значение rir + vectorDelta
152   Цикл — for(Index i = k2; i < depth; i++)
154     Цикл — for(Index k = 0; k < vectorSize; k++)
156       Объявляет — std::complex<Scalar> v = getAdjointVal<Scalar, Index, StorageOrder>(i, j + k, rhs);
158       Записывает в blockBf[rir + k] значение v.real()
159       Записывает в blockBf[rii + k] значение v.imag()
161     Обновляет rir операцией += с vectorSize
162     Обновляет rii операцией += с vectorSize
165   Обновляет rir операцией += с vectorDelta
167 Если (j < cols)
169   Записывает в rii значение rir + ((cols - j) * rows)
171   Цикл — for(Index i = k2; i < depth; i++)
173     Объявляет — Index k = j;
174     Цикл — for(; k < cols; k++)
176       Объявляет — std::complex<Scalar> v = getAdjointVal<Scalar, Index, StorageOrder>(i, k, rhs);
178       Записывает в blockBf[rir] значение v.real()
179       Записывает в blockBf[rii] значение v.imag()
181       Обновляет rir операцией += с 1
182       Обновляет rii операцией += с 1
```

<a id="sym-1792417"></a>

## Eigen::internal::symm_pack_complex_lhs_helper

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 189 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::symm_pack_complex_lhs_helper(std::complex<Scalar> * blockA,const std::complex<Scalar> * _lhs,Index lhsStride,Index cols,Index rows)
```

AST · строки 189–237

```
191 Объявляет — const Index depth = cols;
192 Объявляет — const_blas_data_mapper<std::complex<Scalar>, Index, StorageOrder> lhs(_lhs, lhsStride);
193 Объявляет — const Index vectorSize = quad_traits<Scalar>::vectorsize;
194 Объявляет — const Index vectorDelta = vectorSize * depth;
195 Объявляет — Scalar* blockAf = (Scalar *)(blockA);
197 Объявляет — Index rir = 0, rii, j = 0;
198 Цикл — for(; j + vectorSize <= rows; j+=vectorSize)
200   Записывает в rii значение rir + vectorDelta
202   Цикл — for(Index i = 0; i < depth; i++)
204     Цикл — for(Index k = 0; k < vectorSize; k++)
206       Объявляет — std::complex<Scalar> v = getAdjointVal<Scalar, Index, StorageOrder>(j+k, i, lhs);
208       Записывает в blockAf[rir + k] значение v.real()
209       Записывает в blockAf[rii + k] значение v.imag()
211     Обновляет rir операцией += с vectorSize
212     Обновляет rii операцией += с vectorSize
215   Обновляет rir операцией += с vectorDelta
218 Если (j < rows)
220   Записывает в rii значение rir + ((rows - j) * depth)
222   Цикл — for(Index i = 0; i < depth; i++)
224     Объявляет — Index k = j;
225     Цикл — for(; k < rows; k++)
227       Объявляет — std::complex<Scalar> v = getAdjointVal<Scalar, Index, StorageOrder>(k, i, lhs);
229       Записывает в blockAf[rir] значение v.real()
230       Записывает в blockAf[rii] значение v.imag()
232       Обновляет rir операцией += с 1
233       Обновляет rii операцией += с 1
```

<a id="sym-1792418"></a>

## Eigen::internal::symm_pack_rhs_helper

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 240 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::symm_pack_rhs_helper(Scalar * blockB,const Scalar * _rhs,Index rhsStride,Index rows,Index cols,Index k2)
```

AST · строки 240–278

```
242 Объявляет — const Index depth = k2 + rows;
243 Объявляет — const_blas_data_mapper<Scalar, Index, StorageOrder> rhs(_rhs, rhsStride);
244 Объявляет — const Index vectorSize = quad_traits<Scalar>::vectorsize;
246 Объявляет — Index ri = 0, j = 0;
247 Цикл — for(; j + N*vectorSize <= cols; j+=N*vectorSize)
249   Объявляет — Index i = k2;
250   Цикл — for(; i < depth; i++)
252     Цикл — for(Index k = 0; k < N*vectorSize; k++)
254       Если (i <= j+k)
255         Записывает в blockB[ri + k] значение rhs(j+k, i)
256       Иначе
257         Записывает в blockB[ri + k] значение rhs(i, j+k)
259     Обновляет ri операцией += с N*vectorSize
263 Если (j < cols)
265   Цикл — for(Index i = k2; i < depth; i++)
267     Объявляет — Index k = j;
268     Цикл — for(; k < cols; k++)
270       Если (k <= i)
271         Записывает в blockB[ri] значение rhs(i, k)
272       Иначе
273         Записывает в blockB[ri] значение rhs(k, i)
274       Обновляет ri операцией += с 1
```

<a id="sym-1792419"></a>

## Eigen::internal::symm_pack_lhs_helper

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 281 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::symm_pack_lhs_helper(Scalar * blockA,const Scalar * _lhs,Index lhsStride,Index cols,Index rows)
```

AST · строки 281–320

```
283 Объявляет — const Index depth = cols;
284 Объявляет — const_blas_data_mapper<Scalar, Index, StorageOrder> lhs(_lhs, lhsStride);
285 Объявляет — const Index vectorSize = quad_traits<Scalar>::vectorsize;
287 Объявляет — Index ri = 0, j = 0;
288 Цикл — for(; j + vectorSize <= rows; j+=vectorSize)
290   Объявляет — Index i = 0;
292   Цикл — for(; i < depth; i++)
294     Цикл — for(Index k = 0; k < vectorSize; k++)
296       Если (i <= j+k)
297         Записывает в blockA[ri + k] значение lhs(j+k, i)
298       Иначе
299         Записывает в blockA[ri + k] значение lhs(i, j+k)
301     Обновляет ri операцией += с vectorSize
305 Если (j < rows)
307   Цикл — for(Index i = 0; i < depth; i++)
309     Объявляет — Index k = j;
310     Цикл — for(; k < rows; k++)
312       Если (i <= k)
313         Записывает в blockA[ri] значение lhs(k, i)
314       Иначе
315         Записывает в blockA[ri] значение lhs(i, k)
316       Обновляет ri операцией += с 1
```

<a id="sym-1792420"></a>

## Eigen::internal::symm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 325 · function

```
void Eigen::internal::symm_pack_rhs::operator ()(std::complex<float> * blockB,const std::complex<float> * _rhs,Index rhsStride,Index rows,Index cols,Index k2)
```

AST · строки 325–328

```
327 Вызывает symm_pack_complex_rhs_helper<float, Index, StorageOrder, 1>(blockB, _rhs, rhsStride, rows, cols, k2)
```

<a id="sym-1792421"></a>

## Eigen::internal::symm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 334 · function

```
void Eigen::internal::symm_pack_lhs::operator ()(std::complex<float> * blockA,const std::complex<float> * _lhs,Index lhsStride,Index cols,Index rows)
```

AST · строки 334–337

```
336 Вызывает symm_pack_complex_lhs_helper<float, Index, StorageOrder>(blockA, _lhs, lhsStride, cols, rows)
```

<a id="sym-1792422"></a>

## Eigen::internal::symm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 345 · function

```
void Eigen::internal::symm_pack_rhs::operator ()(std::complex<double> * blockB,const std::complex<double> * _rhs,Index rhsStride,Index rows,Index cols,Index k2)
```

AST · строки 345–348

```
347 Вызывает symm_pack_complex_rhs_helper<double, Index, StorageOrder, 2>(blockB, _rhs, rhsStride, rows, cols, k2)
```

<a id="sym-1792423"></a>

## Eigen::internal::symm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 354 · function

```
void Eigen::internal::symm_pack_lhs::operator ()(std::complex<double> * blockA,const std::complex<double> * _lhs,Index lhsStride,Index cols,Index rows)
```

AST · строки 354–357

```
356 Вызывает symm_pack_complex_lhs_helper<double, Index, StorageOrder>(blockA, _lhs, lhsStride, cols, rows)
```

<a id="sym-1792424"></a>

## Eigen::internal::symm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 364 · function

```
void Eigen::internal::symm_pack_rhs::operator ()(float * blockB,const float * _rhs,Index rhsStride,Index rows,Index cols,Index k2)
```

AST · строки 364–367

```
366 Вызывает symm_pack_rhs_helper<float, Index, StorageOrder, 1>(blockB, _rhs, rhsStride, rows, cols, k2)
```

<a id="sym-1792425"></a>

## Eigen::internal::symm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 373 · function

```
void Eigen::internal::symm_pack_lhs::operator ()(float * blockA,const float * _lhs,Index lhsStride,Index cols,Index rows)
```

AST · строки 373–376

```
375 Вызывает symm_pack_lhs_helper<float, Index, StorageOrder>(blockA, _lhs, lhsStride, cols, rows)
```

<a id="sym-1792426"></a>

## Eigen::internal::symm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 383 · function

```
void Eigen::internal::symm_pack_rhs::operator ()(double * blockB,const double * _rhs,Index rhsStride,Index rows,Index cols,Index k2)
```

AST · строки 383–386

```
385 Вызывает symm_pack_rhs_helper<double, Index, StorageOrder, 2>(blockB, _rhs, rhsStride, rows, cols, k2)
```

<a id="sym-1792427"></a>

## Eigen::internal::symm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 392 · function

```
void Eigen::internal::symm_pack_lhs::operator ()(double * blockA,const double * _lhs,Index lhsStride,Index cols,Index rows)
```

AST · строки 392–395

```
394 Вызывает symm_pack_lhs_helper<double, Index, StorageOrder>(blockA, _lhs, lhsStride, cols, rows)
```

<a id="sym-1792428"></a>

## Eigen::internal::storeBlock

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 410 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::storeBlock(Scalar * to,PacketBlock<Packet,4> & block)
```

AST · строки 410–417

```
412 Объявляет — const Index size = 16 / sizeof(Scalar);
413 Вызывает pstore<Scalar>(to + (0 * size), block.packet[0])
414 Вызывает pstore<Scalar>(to + (1 * size), block.packet[1])
415 Вызывает pstore<Scalar>(to + (2 * size), block.packet[2])
416 Вызывает pstore<Scalar>(to + (3 * size), block.packet[3])
```

<a id="sym-1792429"></a>

## Eigen::internal::storeBlock

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 420 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::storeBlock(Scalar * to,PacketBlock<Packet,2> & block)
```

AST · строки 420–425

```
422 Объявляет — const Index size = 16 / sizeof(Scalar);
423 Вызывает pstore<Scalar>(to + (0 * size), block.packet[0])
424 Вызывает pstore<Scalar>(to + (1 * size), block.packet[1])
```

<a id="sym-1792430"></a>

## Eigen::internal::dhs_cpack::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 430 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::dhs_cpack::operator ()(std::complex<Scalar> * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

AST · строки 430–567

```
432 Объявляет — const Index vectorSize = quad_traits<Scalar>::vectorsize;
433 Объявляет — const Index vectorDelta = vectorSize * ((PanelMode) ? stride : depth);
434 Объявляет — Index rir = ((PanelMode) ? (vectorSize*offset) : 0), rii;
435 Объявляет — Scalar* blockAt = reinterpret_cast<Scalar *>(blockA);
436 Объявляет — Index j = 0;
438 Цикл — for(; j + vectorSize <= rows; j+=vectorSize)
440   Объявляет — Index i = 0;
442   Записывает в rii значение rir + vectorDelta
444   Цикл — for(; i + vectorSize <= depth; i+=vectorSize)
446     Объявляет — PacketBlock<Packet,4> blockr, blocki;
447     Объявляет — PacketBlock<PacketC,8> cblock;
449     Если (UseLhs)
450       Вызывает bload<DataMapper, PacketC, Index, 2, 0, StorageOrder>(cblock, lhs, j, i)
451     Иначе
452       Вызывает bload<DataMapper, PacketC, Index, 2, 0, StorageOrder>(cblock, lhs, i, j)
455     Записывает в blockr.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[4].v, p16uc_GETREAL32)
456     Записывает в blockr.packet[1] значение vec_perm(cblock.packet[1].v, cblock.packet[5].v, p16uc_GETREAL32)
457     Записывает в blockr.packet[2] значение vec_perm(cblock.packet[2].v, cblock.packet[6].v, p16uc_GETREAL32)
458     Записывает в blockr.packet[3] значение vec_perm(cblock.packet[3].v, cblock.packet[7].v, p16uc_GETREAL32)
460     Записывает в blocki.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[4].v, p16uc_GETIMAG32)
461     Записывает в blocki.packet[1] значение vec_perm(cblock.packet[1].v, cblock.packet[5].v, p16uc_GETIMAG32)
462     Записывает в blocki.packet[2] значение vec_perm(cblock.packet[2].v, cblock.packet[6].v, p16uc_GETIMAG32)
463     Записывает в blocki.packet[3] значение vec_perm(cblock.packet[3].v, cblock.packet[7].v, p16uc_GETIMAG32)
465     Если (Conjugate)
467       Записывает в blocki.packet[0] значение -blocki.packet[0]
468       Записывает в blocki.packet[1] значение -blocki.packet[1]
469       Записывает в blocki.packet[2] значение -blocki.packet[2]
470       Записывает в blocki.packet[3] значение -blocki.packet[3]
473     Если (((StorageOrder == RowMajor) && UseLhs) || (((StorageOrder == ColMajor) && !UseLhs)))
475       Вызывает ptranspose(blockr)
476       Вызывает ptranspose(blocki)
479     Вызывает storeBlock<Scalar, Packet, Index>(blockAt + rir, blockr)
480     Вызывает storeBlock<Scalar, Packet, Index>(blockAt + rii, blocki)
482     Обновляет rir операцией += с 4*vectorSize
483     Обновляет rii операцией += с 4*vectorSize
485   Цикл — for(; i < depth; i++)
487     Объявляет — PacketBlock<Packet,1> blockr, blocki;
488     Объявляет — PacketBlock<PacketC,2> cblock;
490     Если (((StorageOrder == ColMajor) && UseLhs) || (((StorageOrder == RowMajor) && !UseLhs)))
492       Если (UseLhs)
493         Записывает в cblock.packet[0] значение lhs.template loadPacket<PacketC>(j + 0, i)
494         Записывает в cblock.packet[1] значение lhs.template loadPacket<PacketC>(j + 2, i)
495       Иначе
496         Записывает в cblock.packet[0] значение lhs.template loadPacket<PacketC>(i, j + 0)
497         Записывает в cblock.packet[1] значение lhs.template loadPacket<PacketC>(i, j + 2)
499     Иначе
500       Объявляет — std::complex<Scalar> lhs0, lhs1;
501       Если (UseLhs)
502         Записывает в lhs0 значение lhs(j + 0, i)
503         Записывает в lhs1 значение lhs(j + 1, i)
504         Записывает в cblock.packet[0] значение pload2(&lhs0, &lhs1)
505         Записывает в lhs0 значение lhs(j + 2, i)
506         Записывает в lhs1 значение lhs(j + 3, i)
507         Записывает в cblock.packet[1] значение pload2(&lhs0, &lhs1)
508       Иначе
509         Записывает в lhs0 значение lhs(i, j + 0)
510         Записывает в lhs1 значение lhs(i, j + 1)
511         Записывает в cblock.packet[0] значение pload2(&lhs0, &lhs1)
512         Записывает в lhs0 значение lhs(i, j + 2)
513         Записывает в lhs1 значение lhs(i, j + 3)
514         Записывает в cblock.packet[1] значение pload2(&lhs0, &lhs1)
518     Записывает в blockr.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[1].v, p16uc_GETREAL32)
519     Записывает в blocki.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[1].v, p16uc_GETIMAG32)
521     Если (Conjugate)
523       Записывает в blocki.packet[0] значение -blocki.packet[0]
526     Вызывает pstore<Scalar>(blockAt + rir, blockr.packet[0])
527     Вызывает pstore<Scalar>(blockAt + rii, blocki.packet[0])
529     Обновляет rir операцией += с vectorSize
530     Обновляет rii операцией += с vectorSize
533   Обновляет rir операцией += с ((PanelMode) ? (vectorSize*(2*stride - depth)) : vectorDelta)
536 Если (j < rows)
538   Если (PanelMode)
538     Обновляет rir операцией += с (offset*(rows - j - vectorSize))
539   Записывает в rii значение rir + (((PanelMode) ? stride : depth) * (rows - j))
541   Цикл — for(Index i = 0; i < depth; i++)
543     Объявляет — Index k = j;
544     Цикл — for(; k < rows; k++)
546       Если (UseLhs)
547         Записывает в blockAt[rir] значение lhs(k, i).real()
549         Если (Conjugate)
550           Записывает в blockAt[rii] значение -lhs(k, i).imag()
551         Иначе
552           Записывает в blockAt[rii] значение lhs(k, i).imag()
553       Иначе
554         Записывает в blockAt[rir] значение lhs(i, k).real()
556         Если (Conjugate)
557           Записывает в blockAt[rii] значение -lhs(i, k).imag()
558         Иначе
559           Записывает в blockAt[rii] значение lhs(i, k).imag()
562       Обновляет rir операцией += с 1
563       Обновляет rii операцией += с 1
```

<a id="sym-1792431"></a>

## Eigen::internal::dhs_pack::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 573 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::dhs_pack::operator ()(Scalar * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

AST · строки 573–651

```
575 Объявляет — const Index vectorSize = quad_traits<Scalar>::vectorsize;
576 Объявляет — Index ri = 0, j = 0;
578 Цикл — for(; j + vectorSize <= rows; j+=vectorSize)
580   Объявляет — Index i = 0;
582   Если (PanelMode)
582     Обновляет ri операцией += с vectorSize*offset
584   Цикл — for(; i + vectorSize <= depth; i+=vectorSize)
586     Объявляет — PacketBlock<Packet,4> block;
588     Если (UseLhs)
589       Вызывает bload<DataMapper, Packet, Index, 4, 0, StorageOrder>(block, lhs, j, i)
590     Иначе
591       Вызывает bload<DataMapper, Packet, Index, 4, 0, StorageOrder>(block, lhs, i, j)
593     Если (((StorageOrder == RowMajor) && UseLhs) || ((StorageOrder == ColMajor) && !UseLhs))
595       Вызывает ptranspose(block)
598     Вызывает storeBlock<Scalar, Packet, Index>(blockA + ri, block)
600     Обновляет ri операцией += с 4*vectorSize
602   Цикл — for(; i < depth; i++)
604     Если (((StorageOrder == RowMajor) && UseLhs) || ((StorageOrder == ColMajor) && !UseLhs))
606       Если (UseLhs)
607         Записывает в blockA[ri+0] значение lhs(j+0, i)
608         Записывает в blockA[ri+1] значение lhs(j+1, i)
609         Записывает в blockA[ri+2] значение lhs(j+2, i)
610         Записывает в blockA[ri+3] значение lhs(j+3, i)
611       Иначе
612         Записывает в blockA[ri+0] значение lhs(i, j+0)
613         Записывает в blockA[ri+1] значение lhs(i, j+1)
614         Записывает в blockA[ri+2] значение lhs(i, j+2)
615         Записывает в blockA[ri+3] значение lhs(i, j+3)
617     Иначе
618       Объявляет — Packet lhsV;
619       Если (UseLhs)
620         Записывает в lhsV значение lhs.template loadPacket<Packet>(j, i)
621       Иначе
622         Записывает в lhsV значение lhs.template loadPacket<Packet>(i, j)
624       Вызывает pstore<Scalar>(blockA + ri, lhsV)
627     Обновляет ri операцией += с vectorSize
630   Если (PanelMode)
630     Обновляет ri операцией += с vectorSize*(stride - offset - depth)
633 Если (j < rows)
635   Если (PanelMode)
635     Обновляет ri операцией += с offset*(rows - j)
637   Цикл — for(Index i = 0; i < depth; i++)
639     Объявляет — Index k = j;
640     Цикл — for(; k < rows; k++)
642       Если (UseLhs)
643         Записывает в blockA[ri] значение lhs(k, i)
644       Иначе
645         Записывает в blockA[ri] значение lhs(i, k)
647       Обновляет ri операцией += с 1
```

<a id="sym-1792432"></a>

## Eigen::internal::dhs_pack::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 658 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::dhs_pack::operator ()(double * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

AST · строки 658–718

```
660 Объявляет — const Index vectorSize = quad_traits<double>::vectorsize;
661 Объявляет — Index ri = 0, j = 0;
663 Цикл — for(; j + vectorSize <= rows; j+=vectorSize)
665   Объявляет — Index i = 0;
667   Если (PanelMode)
667     Обновляет ri операцией += с vectorSize*offset
669   Цикл — for(; i + vectorSize <= depth; i+=vectorSize)
671     Объявляет — PacketBlock<Packet2d,2> block;
672     Если (StorageOrder == RowMajor)
674       Записывает в block.packet[0] значение lhs.template loadPacket<Packet2d>(j + 0, i)
675       Записывает в block.packet[1] значение lhs.template loadPacket<Packet2d>(j + 1, i)
677       Вызывает ptranspose(block)
678     Иначе
679       Записывает в block.packet[0] значение lhs.template loadPacket<Packet2d>(j, i + 0)
680       Записывает в block.packet[1] значение lhs.template loadPacket<Packet2d>(j, i + 1)
683     Вызывает storeBlock<double, Packet2d, Index>(blockA + ri, block)
685     Обновляет ri операцией += с 2*vectorSize
687   Цикл — for(; i < depth; i++)
689     Если (StorageOrder == RowMajor)
691       Записывает в blockA[ri+0] значение lhs(j+0, i)
692       Записывает в blockA[ri+1] значение lhs(j+1, i)
693     Иначе
694       Объявляет — Packet2d lhsV = lhs.template loadPacket<Packet2d>(j, i);
695       Вызывает pstore<double>(blockA + ri, lhsV)
698     Обновляет ri операцией += с vectorSize
701   Если (PanelMode)
701     Обновляет ri операцией += с vectorSize*(stride - offset - depth)
704 Если (j < rows)
706   Если (PanelMode)
706     Обновляет ri операцией += с offset*(rows - j)
708   Цикл — for(Index i = 0; i < depth; i++)
710     Объявляет — Index k = j;
711     Цикл — for(; k < rows; k++)
713       Записывает в blockA[ri] значение lhs(k, i)
714       Обновляет ri операцией += с 1
```

<a id="sym-1792433"></a>

## Eigen::internal::dhs_pack::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 725 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::dhs_pack::operator ()(double * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride,Index offset)
```

AST · строки 725–805

```
727 Объявляет — const Index vectorSize = quad_traits<double>::vectorsize;
728 Объявляет — Index ri = 0, j = 0;
730 Цикл — for(; j + 2*vectorSize <= cols; j+=2*vectorSize)
732   Объявляет — Index i = 0;
734   Если (PanelMode)
734     Обновляет ri операцией += с offset*(2*vectorSize)
736   Цикл — for(; i + vectorSize <= depth; i+=vectorSize)
738     Объявляет — PacketBlock<Packet2d,4> block;
739     Если (StorageOrder == ColMajor)
741       Объявляет — PacketBlock<Packet2d,2> block1, block2;
742       Записывает в block1.packet[0] значение rhs.template loadPacket<Packet2d>(i, j + 0)
743       Записывает в block1.packet[1] значение rhs.template loadPacket<Packet2d>(i, j + 1)
744       Записывает в block2.packet[0] значение rhs.template loadPacket<Packet2d>(i, j + 2)
745       Записывает в block2.packet[1] значение rhs.template loadPacket<Packet2d>(i, j + 3)
747       Вызывает ptranspose(block1)
748       Вызывает ptranspose(block2)
750       Вызывает pstore<double>(blockB + ri , block1.packet[0])
751       Вызывает pstore<double>(blockB + ri + 2, block2.packet[0])
752       Вызывает pstore<double>(blockB + ri + 4, block1.packet[1])
753       Вызывает pstore<double>(blockB + ri + 6, block2.packet[1])
754     Иначе
755       Записывает в block.packet[0] значение rhs.template loadPacket<Packet2d>(i + 0, j + 0)
756       Записывает в block.packet[1] значение rhs.template loadPacket<Packet2d>(i + 0, j + 2)
757       Записывает в block.packet[2] значение rhs.template loadPacket<Packet2d>(i + 1, j + 0)
758       Записывает в block.packet[3] значение rhs.template loadPacket<Packet2d>(i + 1, j + 2)
760       Вызывает storeBlock<double, Packet2d, Index>(blockB + ri, block)
763     Обновляет ri операцией += с 4*vectorSize
765   Цикл — for(; i < depth; i++)
767     Если (StorageOrder == ColMajor)
769       Записывает в blockB[ri+0] значение rhs(i, j+0)
770       Записывает в blockB[ri+1] значение rhs(i, j+1)
772       Обновляет ri операцией += с vectorSize
774       Записывает в blockB[ri+0] значение rhs(i, j+2)
775       Записывает в blockB[ri+1] значение rhs(i, j+3)
776     Иначе
777       Объявляет — Packet2d rhsV = rhs.template loadPacket<Packet2d>(i, j);
778       Вызывает pstore<double>(blockB + ri, rhsV)
780       Обновляет ri операцией += с vectorSize
782       Записывает в rhsV значение rhs.template loadPacket<Packet2d>(i, j + 2)
783       Вызывает pstore<double>(blockB + ri, rhsV)
785     Обновляет ri операцией += с vectorSize
788   Если (PanelMode)
788     Обновляет ri операцией += с (2*vectorSize)*(stride - offset - depth)
791 Если (j < cols)
793   Если (PanelMode)
793     Обновляет ri операцией += с offset*(cols - j)
795   Цикл — for(Index i = 0; i < depth; i++)
797     Объявляет — Index k = j;
798     Цикл — for(; k < cols; k++)
800       Записывает в blockB[ri] значение rhs(i, k)
801       Обновляет ri операцией += с 1
```

<a id="sym-1792434"></a>

## Eigen::internal::dhs_cpack::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 812 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::dhs_cpack::operator ()(std::complex<double> * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

AST · строки 812–918

```
814 Объявляет — const Index vectorSize = quad_traits<double>::vectorsize;
815 Объявляет — const Index vectorDelta = vectorSize * ((PanelMode) ? stride : depth);
816 Объявляет — Index rir = ((PanelMode) ? (vectorSize*offset) : 0), rii;
817 Объявляет — double* blockAt = reinterpret_cast<double *>(blockA);
818 Объявляет — Index j = 0;
820 Цикл — for(; j + vectorSize <= rows; j+=vectorSize)
822   Объявляет — Index i = 0;
824   Записывает в rii значение rir + vectorDelta
826   Цикл — for(; i + vectorSize <= depth; i+=vectorSize)
828     Объявляет — PacketBlock<Packet,2> blockr, blocki;
829     Объявляет — PacketBlock<PacketC,4> cblock;
831     Если (StorageOrder == ColMajor)
833       Записывает в cblock.packet[0] значение lhs.template loadPacket<PacketC>(j, i + 0)
834       Записывает в cblock.packet[1] значение lhs.template loadPacket<PacketC>(j, i + 1)
836       Записывает в cblock.packet[2] значение lhs.template loadPacket<PacketC>(j + 1, i + 0)
837       Записывает в cblock.packet[3] значение lhs.template loadPacket<PacketC>(j + 1, i + 1)
839       Записывает в blockr.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[2].v, p16uc_GETREAL64)
840       Записывает в blockr.packet[1] значение vec_perm(cblock.packet[1].v, cblock.packet[3].v, p16uc_GETREAL64)
842       Записывает в blocki.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[2].v, p16uc_GETIMAG64)
843       Записывает в blocki.packet[1] значение vec_perm(cblock.packet[1].v, cblock.packet[3].v, p16uc_GETIMAG64)
844     Иначе
845       Записывает в cblock.packet[0] значение lhs.template loadPacket<PacketC>(j + 0, i)
846       Записывает в cblock.packet[1] значение lhs.template loadPacket<PacketC>(j + 1, i)
848       Записывает в cblock.packet[2] значение lhs.template loadPacket<PacketC>(j + 0, i + 1)
849       Записывает в cblock.packet[3] значение lhs.template loadPacket<PacketC>(j + 1, i + 1)
851       Записывает в blockr.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[1].v, p16uc_GETREAL64)
852       Записывает в blockr.packet[1] значение vec_perm(cblock.packet[2].v, cblock.packet[3].v, p16uc_GETREAL64)
854       Записывает в blocki.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[1].v, p16uc_GETIMAG64)
855       Записывает в blocki.packet[1] значение vec_perm(cblock.packet[2].v, cblock.packet[3].v, p16uc_GETIMAG64)
858     Если (Conjugate)
860       Записывает в blocki.packet[0] значение -blocki.packet[0]
861       Записывает в blocki.packet[1] значение -blocki.packet[1]
864     Вызывает storeBlock<double, Packet, Index>(blockAt + rir, blockr)
865     Вызывает storeBlock<double, Packet, Index>(blockAt + rii, blocki)
867     Обновляет rir операцией += с 2*vectorSize
868     Обновляет rii операцией += с 2*vectorSize
870   Цикл — for(; i < depth; i++)
872     Объявляет — PacketBlock<Packet,1> blockr, blocki;
873     Объявляет — PacketBlock<PacketC,2> cblock;
875     Записывает в cblock.packet[0] значение lhs.template loadPacket<PacketC>(j + 0, i)
876     Записывает в cblock.packet[1] значение lhs.template loadPacket<PacketC>(j + 1, i)
878     Записывает в blockr.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[1].v, p16uc_GETREAL64)
879     Записывает в blocki.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[1].v, p16uc_GETIMAG64)
881     Если (Conjugate)
883       Записывает в blocki.packet[0] значение -blocki.packet[0]
886     Вызывает pstore<double>(blockAt + rir, blockr.packet[0])
887     Вызывает pstore<double>(blockAt + rii, blocki.packet[0])
889     Обновляет rir операцией += с vectorSize
890     Обновляет rii операцией += с vectorSize
893   Обновляет rir операцией += с ((PanelMode) ? (vectorSize*(2*stride - depth)) : vectorDelta)
896 Если (j < rows)
898   Если (PanelMode)
898     Обновляет rir операцией += с (offset*(rows - j - vectorSize))
899   Записывает в rii значение rir + (((PanelMode) ? stride : depth) * (rows - j))
901   Цикл — for(Index i = 0; i < depth; i++)
903     Объявляет — Index k = j;
904     Цикл — for(; k < rows; k++)
906       Записывает в blockAt[rir] значение lhs(k, i).real()
908       Если (Conjugate)
909         Записывает в blockAt[rii] значение -lhs(k, i).imag()
910       Иначе
911         Записывает в blockAt[rii] значение lhs(k, i).imag()
913       Обновляет rir операцией += с 1
914       Обновляет rii операцией += с 1
```

<a id="sym-1792435"></a>

## Eigen::internal::dhs_cpack::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 925 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::dhs_cpack::operator ()(std::complex<double> * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride,Index offset)
```

AST · строки 925–990

```
927 Объявляет — const Index vectorSize = quad_traits<double>::vectorsize;
928 Объявляет — const Index vectorDelta = 2*vectorSize * ((PanelMode) ? stride : depth);
929 Объявляет — Index rir = ((PanelMode) ? (2*vectorSize*offset) : 0), rii;
930 Объявляет — double* blockBt = reinterpret_cast<double *>(blockB);
931 Объявляет — Index j = 0;
933 Цикл — for(; j + 2*vectorSize <= cols; j+=2*vectorSize)
935   Объявляет — Index i = 0;
937   Записывает в rii значение rir + vectorDelta
939   Цикл — for(; i < depth; i++)
941     Объявляет — PacketBlock<PacketC,4> cblock;
942     Объявляет — PacketBlock<Packet,2> blockr, blocki;
944     Вызывает bload<DataMapper, PacketC, Index, 2, 0, ColMajor>(cblock, rhs, i, j)
946     Записывает в blockr.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[1].v, p16uc_GETREAL64)
947     Записывает в blockr.packet[1] значение vec_perm(cblock.packet[2].v, cblock.packet[3].v, p16uc_GETREAL64)
949     Записывает в blocki.packet[0] значение vec_perm(cblock.packet[0].v, cblock.packet[1].v, p16uc_GETIMAG64)
950     Записывает в blocki.packet[1] значение vec_perm(cblock.packet[2].v, cblock.packet[3].v, p16uc_GETIMAG64)
952     Если (Conjugate)
954       Записывает в blocki.packet[0] значение -blocki.packet[0]
955       Записывает в blocki.packet[1] значение -blocki.packet[1]
958     Вызывает storeBlock<double, Packet, Index>(blockBt + rir, blockr)
959     Вызывает storeBlock<double, Packet, Index>(blockBt + rii, blocki)
961     Обновляет rir операцией += с 2*vectorSize
962     Обновляет rii операцией += с 2*vectorSize
965   Обновляет rir операцией += с ((PanelMode) ? (2*vectorSize*(2*stride - depth)) : vectorDelta)
968 Если (j < cols)
970   Если (PanelMode)
970     Обновляет rir операцией += с (offset*(cols - j - 2*vectorSize))
971   Записывает в rii значение rir + (((PanelMode) ? stride : depth) * (cols - j))
973   Цикл — for(Index i = 0; i < depth; i++)
975     Объявляет — Index k = j;
976     Цикл — for(; k < cols; k++)
978       Записывает в blockBt[rir] значение rhs(i, k).real()
980       Если (Conjugate)
981         Записывает в blockBt[rii] значение -rhs(i, k).imag()
982       Иначе
983         Записывает в blockBt[rii] значение rhs(i, k).imag()
985       Обновляет rir операцией += с 1
986       Обновляет rii операцией += с 1
```

<a id="sym-1792436"></a>

## Eigen::internal::pger_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 999 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pger_common(PacketBlock<Packet,4> * acc,const Packet & lhsV,const Packet * rhsV)
```

AST · строки 999–1013

```
1001 Если (NegativeAccumulate)
1003   Записывает в acc->packet[0] значение vec_nmsub(lhsV, rhsV[0], acc->packet[0])
1004   Записывает в acc->packet[1] значение vec_nmsub(lhsV, rhsV[1], acc->packet[1])
1005   Записывает в acc->packet[2] значение vec_nmsub(lhsV, rhsV[2], acc->packet[2])
1006   Записывает в acc->packet[3] значение vec_nmsub(lhsV, rhsV[3], acc->packet[3])
1007 Иначе
1008   Записывает в acc->packet[0] значение vec_madd(lhsV, rhsV[0], acc->packet[0])
1009   Записывает в acc->packet[1] значение vec_madd(lhsV, rhsV[1], acc->packet[1])
1010   Записывает в acc->packet[2] значение vec_madd(lhsV, rhsV[2], acc->packet[2])
1011   Записывает в acc->packet[3] значение vec_madd(lhsV, rhsV[3], acc->packet[3])
```

<a id="sym-1792437"></a>

## Eigen::internal::pger_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1016 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pger_common(PacketBlock<Packet,1> * acc,const Packet & lhsV,const Packet * rhsV)
```

AST · строки 1016–1024

```
1018 Если (NegativeAccumulate)
1020   Записывает в acc->packet[0] значение vec_nmsub(lhsV, rhsV[0], acc->packet[0])
1021 Иначе
1022   Записывает в acc->packet[0] значение vec_madd(lhsV, rhsV[0], acc->packet[0])
```

<a id="sym-1792438"></a>

## Eigen::internal::pger

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1027 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pger(PacketBlock<Packet,N> * acc,const Scalar * lhs,const Packet * rhsV)
```

AST · строки 1027–1032

```
1029 Объявляет — Packet lhsV = pload<Packet>(lhs);
1031 Вызывает pger_common<Packet, NegativeAccumulate>(acc, lhsV, rhsV)
```

<a id="sym-1792439"></a>

## Eigen::internal::loadPacketRemaining

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1035 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::loadPacketRemaining(const Scalar * lhs,Packet & lhsV,Index remaining_rows)
```

AST · строки 1035–1045

```
1037 Ветка препроцессора — #ifdef _ARCH_PWR9
1038   Записывает в lhsV значение vec_xl_len((Scalar *)lhs, remaining_rows * sizeof(Scalar))
1039   Ветка препроцессора — #else
1040     Объявляет — Index i = 0;
1041     Тело цикла — do
1042       Записывает в lhsV[i] значение lhs[i]
1041     Условие продолжения — (++i < remaining_rows)
```

<a id="sym-1792440"></a>

## Eigen::internal::pger

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1048 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pger(PacketBlock<Packet,N> * acc,const Scalar * lhs,const Packet * rhsV,Index remaining_rows)
```

AST · строки 1048–1054

```
1050 Объявляет — Packet lhsV;
1051 Вызывает loadPacketRemaining<Scalar, Packet, Index>(lhs, lhsV, remaining_rows)
1053 Вызывает pger_common<Packet, NegativeAccumulate>(acc, lhsV, rhsV)
```

<a id="sym-1792441"></a>

## Eigen::internal::pgerc_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1058 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pgerc_common(PacketBlock<Packet,N> * accReal,PacketBlock<Packet,N> * accImag,const Packet & lhsV,const Packet & lhsVi,const Packet * rhsV,const Packet * rhsVi)
```

AST · строки 1058–1074

```
1060 Вызывает pger_common<Packet, false>(accReal, lhsV, rhsV)
1061 Если (LhsIsReal)
1063   Вызывает pger_common<Packet, ConjugateRhs>(accImag, lhsV, rhsVi)
1064   Вызывает EIGEN_UNUSED_VARIABLE(lhsVi)
1065 Иначе
1066   Если (!RhsIsReal)
1067     Вызывает pger_common<Packet, ConjugateLhs == ConjugateRhs>(accReal, lhsVi, rhsVi)
1068     Вызывает pger_common<Packet, ConjugateRhs>(accImag, lhsV, rhsVi)
1069   Иначе
1070     Вызывает EIGEN_UNUSED_VARIABLE(rhsVi)
1072   Вызывает pger_common<Packet, ConjugateLhs>(accImag, lhsVi, rhsV)
```

<a id="sym-1792442"></a>

## Eigen::internal::pgerc

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1077 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pgerc(PacketBlock<Packet,N> * accReal,PacketBlock<Packet,N> * accImag,const Scalar * lhs_ptr,const Scalar * lhs_ptr_imag,const Packet * rhsV,const Packet * rhsVi)
```

AST · строки 1077–1085

```
1079 Объявляет — Packet lhsV = ploadLhs<Scalar, Packet>(lhs_ptr);
1080 Объявляет — Packet lhsVi;
1081 Если (!LhsIsReal)
1081   Записывает в lhsVi значение ploadLhs<Scalar, Packet>(lhs_ptr_imag)
1082 Иначе
1082   Вызывает EIGEN_UNUSED_VARIABLE(lhs_ptr_imag)
1084 Вызывает pgerc_common<N, Packet, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(accReal, accImag, lhsV, lhsVi, rhsV, rhsVi)
```

<a id="sym-1792443"></a>

## Eigen::internal::loadPacketRemaining

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1088 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::loadPacketRemaining(const Scalar * lhs_ptr,const Scalar * lhs_ptr_imag,Packet & lhsV,Packet & lhsVi,Index remaining_rows)
```

AST · строки 1088–1102

```
1090 Ветка препроцессора — #ifdef _ARCH_PWR9
1091   Записывает в lhsV значение vec_xl_len((Scalar *)lhs_ptr, remaining_rows * sizeof(Scalar))
1092   Если (!LhsIsReal)
1092     Записывает в lhsVi значение vec_xl_len((Scalar *)lhs_ptr_imag, remaining_rows * sizeof(Scalar))
1093   Иначе
1093     Вызывает EIGEN_UNUSED_VARIABLE(lhs_ptr_imag)
1094   Ветка препроцессора — #else
1095     Объявляет — Index i = 0;
1096     Тело цикла — do
1097       Записывает в lhsV[i] значение lhs_ptr[i]
1098       Если (!LhsIsReal)
1098         Записывает в lhsVi[i] значение lhs_ptr_imag[i]
1096     Условие продолжения — (++i < remaining_rows)
1100     Если (LhsIsReal)
1100       Вызывает EIGEN_UNUSED_VARIABLE(lhs_ptr_imag)
```

<a id="sym-1792444"></a>

## Eigen::internal::pgerc

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1105 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pgerc(PacketBlock<Packet,N> * accReal,PacketBlock<Packet,N> * accImag,const Scalar * lhs_ptr,const Scalar * lhs_ptr_imag,const Packet * rhsV,const Packet * rhsVi,Index remaining_rows)
```

AST · строки 1105–1111

```
1107 Объявляет — Packet lhsV, lhsVi;
1108 Вызывает loadPacketRemaining<Scalar, Packet, Index, LhsIsReal>(lhs_ptr, lhs_ptr_imag, lhsV, lhsVi, remaining_rows)
1110 Вызывает pgerc_common<N, Packet, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(accReal, accImag, lhsV, lhsVi, rhsV, rhsVi)
```

<a id="sym-1792445"></a>

## Eigen::internal::ploadLhs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1114 · function

```
EIGEN_ALWAYS_INLINE Packet Eigen::internal::ploadLhs(const Scalar * lhs)
```

AST · строки 1114–1117

```
1116 Возвращает ploadu<Packet>(lhs)
```

<a id="sym-1792446"></a>

## Eigen::internal::bsetzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1121 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bsetzero(PacketBlock<Packet,4> & acc)
```

AST · строки 1121–1127

```
1123 Записывает в acc.packet[0] значение pset1<Packet>((Scalar)0)
1124 Записывает в acc.packet[1] значение pset1<Packet>((Scalar)0)
1125 Записывает в acc.packet[2] значение pset1<Packet>((Scalar)0)
1126 Записывает в acc.packet[3] значение pset1<Packet>((Scalar)0)
```

<a id="sym-1792447"></a>

## Eigen::internal::bsetzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1130 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bsetzero(PacketBlock<Packet,1> & acc)
```

AST · строки 1130–1133

```
1132 Записывает в acc.packet[0] значение pset1<Packet>((Scalar)0)
```

<a id="sym-1792448"></a>

## Eigen::internal::bscale

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1137 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bscale(PacketBlock<Packet,4> & acc,PacketBlock<Packet,4> & accZ,const Packet & pAlpha)
```

AST · строки 1137–1143

```
1139 Записывает в acc.packet[0] значение pmadd(pAlpha, accZ.packet[0], acc.packet[0])
1140 Записывает в acc.packet[1] значение pmadd(pAlpha, accZ.packet[1], acc.packet[1])
1141 Записывает в acc.packet[2] значение pmadd(pAlpha, accZ.packet[2], acc.packet[2])
1142 Записывает в acc.packet[3] значение pmadd(pAlpha, accZ.packet[3], acc.packet[3])
```

<a id="sym-1792449"></a>

## Eigen::internal::bscale

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1146 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bscale(PacketBlock<Packet,1> & acc,PacketBlock<Packet,1> & accZ,const Packet & pAlpha)
```

AST · строки 1146–1149

```
1148 Записывает в acc.packet[0] значение pmadd(pAlpha, accZ.packet[0], acc.packet[0])
```

<a id="sym-1792450"></a>

## Eigen::internal::bscalec_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1152 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bscalec_common(PacketBlock<Packet,4> & acc,PacketBlock<Packet,4> & accZ,const Packet & pAlpha)
```

AST · строки 1152–1158

```
1154 Записывает в acc.packet[0] значение pmul<Packet>(accZ.packet[0], pAlpha)
1155 Записывает в acc.packet[1] значение pmul<Packet>(accZ.packet[1], pAlpha)
1156 Записывает в acc.packet[2] значение pmul<Packet>(accZ.packet[2], pAlpha)
1157 Записывает в acc.packet[3] значение pmul<Packet>(accZ.packet[3], pAlpha)
```

<a id="sym-1792451"></a>

## Eigen::internal::bscalec_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1161 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bscalec_common(PacketBlock<Packet,1> & acc,PacketBlock<Packet,1> & accZ,const Packet & pAlpha)
```

AST · строки 1161–1164

```
1163 Записывает в acc.packet[0] значение pmul<Packet>(accZ.packet[0], pAlpha)
```

<a id="sym-1792452"></a>

## Eigen::internal::bscalec

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1168 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bscalec(PacketBlock<Packet,N> & aReal,PacketBlock<Packet,N> & aImag,const Packet & bReal,const Packet & bImag,PacketBlock<Packet,N> & cReal,PacketBlock<Packet,N> & cImag)
```

AST · строки 1168–1177

```
1170 Вызывает bscalec_common<Packet>(cReal, aReal, bReal)
1172 Вызывает bscalec_common<Packet>(cImag, aImag, bReal)
1174 Вызывает pger_common<Packet, true>(&cReal, bImag, aImag.packet)
1176 Вызывает pger_common<Packet, false>(&cImag, bImag, aReal.packet)
```

<a id="sym-1792453"></a>

## Eigen::internal::band

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1180 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::band(PacketBlock<Packet,4> & acc,const Packet & pMask)
```

AST · строки 1180–1186

```
1182 Записывает в acc.packet[0] значение pand(acc.packet[0], pMask)
1183 Записывает в acc.packet[1] значение pand(acc.packet[1], pMask)
1184 Записывает в acc.packet[2] значение pand(acc.packet[2], pMask)
1185 Записывает в acc.packet[3] значение pand(acc.packet[3], pMask)
```

<a id="sym-1792454"></a>

## Eigen::internal::bscalec

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1189 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bscalec(PacketBlock<Packet,4> & aReal,PacketBlock<Packet,4> & aImag,const Packet & bReal,const Packet & bImag,PacketBlock<Packet,4> & cReal,PacketBlock<Packet,4> & cImag,const Packet & pMask)
```

AST · строки 1189–1195

```
1191 Вызывает band<Packet>(aReal, pMask)
1192 Вызывает band<Packet>(aImag, pMask)
1194 Вызывает bscalec<Packet,4>(aReal, aImag, bReal, bImag, cReal, cImag)
```

<a id="sym-1792455"></a>

## Eigen::internal::bload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1199 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bload(PacketBlock<Packet,4> & acc,const DataMapper & res,Index row,Index col)
```

AST · строки 1199–1212

```
1201 Если (StorageOrder == RowMajor)
1202   Записывает в acc.packet[0] значение res.template loadPacket<Packet>(row + 0, col + N*accCols)
1203   Записывает в acc.packet[1] значение res.template loadPacket<Packet>(row + 1, col + N*accCols)
1204   Записывает в acc.packet[2] значение res.template loadPacket<Packet>(row + 2, col + N*accCols)
1205   Записывает в acc.packet[3] значение res.template loadPacket<Packet>(row + 3, col + N*accCols)
1206 Иначе
1207   Записывает в acc.packet[0] значение res.template loadPacket<Packet>(row + N*accCols, col + 0)
1208   Записывает в acc.packet[1] значение res.template loadPacket<Packet>(row + N*accCols, col + 1)
1209   Записывает в acc.packet[2] значение res.template loadPacket<Packet>(row + N*accCols, col + 2)
1210   Записывает в acc.packet[3] значение res.template loadPacket<Packet>(row + N*accCols, col + 3)
```

<a id="sym-1792456"></a>

## Eigen::internal::bload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1216 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bload(PacketBlock<Packet,8> & acc,const DataMapper & res,Index row,Index col)
```

AST · строки 1216–1237

```
1218 Если (StorageOrder == RowMajor)
1219   Записывает в acc.packet[0] значение res.template loadPacket<Packet>(row + 0, col + N*accCols)
1220   Записывает в acc.packet[1] значение res.template loadPacket<Packet>(row + 1, col + N*accCols)
1221   Записывает в acc.packet[2] значение res.template loadPacket<Packet>(row + 2, col + N*accCols)
1222   Записывает в acc.packet[3] значение res.template loadPacket<Packet>(row + 3, col + N*accCols)
1223   Записывает в acc.packet[4] значение res.template loadPacket<Packet>(row + 0, col + (N+1)*accCols)
1224   Записывает в acc.packet[5] значение res.template loadPacket<Packet>(row + 1, col + (N+1)*accCols)
1225   Записывает в acc.packet[6] значение res.template loadPacket<Packet>(row + 2, col + (N+1)*accCols)
1226   Записывает в acc.packet[7] значение res.template loadPacket<Packet>(row + 3, col + (N+1)*accCols)
1227 Иначе
1228   Записывает в acc.packet[0] значение res.template loadPacket<Packet>(row + N*accCols, col + 0)
1229   Записывает в acc.packet[1] значение res.template loadPacket<Packet>(row + N*accCols, col + 1)
1230   Записывает в acc.packet[2] значение res.template loadPacket<Packet>(row + N*accCols, col + 2)
1231   Записывает в acc.packet[3] значение res.template loadPacket<Packet>(row + N*accCols, col + 3)
1232   Записывает в acc.packet[4] значение res.template loadPacket<Packet>(row + (N+1)*accCols, col + 0)
1233   Записывает в acc.packet[5] значение res.template loadPacket<Packet>(row + (N+1)*accCols, col + 1)
1234   Записывает в acc.packet[6] значение res.template loadPacket<Packet>(row + (N+1)*accCols, col + 2)
1235   Записывает в acc.packet[7] значение res.template loadPacket<Packet>(row + (N+1)*accCols, col + 3)
```

<a id="sym-1792457"></a>

## Eigen::internal::bload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1240 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bload(PacketBlock<Packet,2> & acc,const DataMapper & res,Index row,Index col)
```

AST · строки 1240–1244

```
1242 Записывает в acc.packet[0] значение res.template loadPacket<Packet>(row + N*accCols, col + 0)
1243 Записывает в acc.packet[1] значение res.template loadPacket<Packet>(row + (N+1)*accCols, col + 0)
```

<a id="sym-1792458"></a>

## Eigen::internal::bmask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1253 · function

```
EIGEN_ALWAYS_INLINE Packet Eigen::internal::bmask(const int remaining_rows)
```

AST · строки 1253–1264

```
1255 Если (remaining_rows == 0)
1256   Возвращает pset1<Packet>(float(0.0))
1257 Иначе
1258   Выбор ветви — switch (remaining_rows)
1259     Ветка 1
1259       Возвращает Packet(mask41)
1260     Ветка 2
1260       Возвращает Packet(mask42)
1261     Ветка default
1261       Возвращает Packet(mask43)
```

<a id="sym-1792459"></a>

## Eigen::internal::bmask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1267 · function

```
EIGEN_ALWAYS_INLINE Packet2d Eigen::internal::bmask(const int remaining_rows)
```

Границы Ctags · строки 1267–1274

```
1269 Если (remaining_rows == 0)
1270   Возвращает pset1<Packet2d>(double(0.0))
1271 Иначе
1272   Возвращает Packet2d(mask21)
```

<a id="sym-1792460"></a>

## Eigen::internal::bscale

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1277 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bscale(PacketBlock<Packet,4> & acc,PacketBlock<Packet,4> & accZ,const Packet & pAlpha,const Packet & pMask)
```

AST · строки 1277–1282

```
1279 Вызывает band<Packet>(accZ, pMask)
1281 Вызывает bscale<Packet>(acc, accZ, pAlpha)
```

<a id="sym-1792461"></a>

## Eigen::internal::pbroadcast4_old

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1285 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pbroadcast4_old(const __UNPACK_TYPE__ (Packet)* a,Packet & a0,Packet & a1,Packet & a2,Packet & a3)
```

AST · строки 1285–1288

```
1287 Вызывает pbroadcast4<Packet>(a, a0, a1, a2, a3)
```

<a id="sym-1792462"></a>

## Eigen::internal::pbroadcast4_old

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1291 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pbroadcast4_old(const double * a,Packet2d & a0,Packet2d & a1,Packet2d & a2,Packet2d & a3)
```

AST · строки 1291–1299

```
1293 Записывает в a1 значение pload<Packet2d>(a)
1294 Записывает в a3 значение pload<Packet2d>(a + 2)
1295 Записывает в a0 значение vec_splat(a1, 0)
1296 Записывает в a1 значение vec_splat(a1, 1)
1297 Записывает в a2 значение vec_splat(a3, 0)
1298 Записывает в a3 значение vec_splat(a3, 1)
```

<a id="sym-1792463"></a>

## Eigen::internal::MICRO_EXTRA_COL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1305 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::MICRO_EXTRA_COL(const Scalar * & lhs_ptr,const Scalar * & rhs_ptr,PacketBlock<Packet,1> & accZero,Index remaining_rows,Index remaining_cols)
```

AST · строки 1305–1317

```
1312 Объявляет — Packet rhsV[1];
1313 Записывает в rhsV[0] значение pset1<Packet>(rhs_ptr[0])
1314 Вызывает pger<1,Scalar, Packet, false>(&accZero, lhs_ptr, rhsV)
1315 Обновляет lhs_ptr операцией += с remaining_rows
1316 Обновляет rhs_ptr операцией += с remaining_cols
```

<a id="sym-1792464"></a>

## Eigen::internal::gemm_extra_col

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1320 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_extra_col(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index row,Index col,Index remaining_rows,Index remaining_cols,const Packet & pAlpha)
```

AST · строки 1320–1366

```
1333 Объявляет — const Scalar* rhs_ptr = rhs_base;
1334 Объявляет — const Scalar* lhs_ptr = lhs_base + row*strideA + remaining_rows*offsetA;
1335 Объявляет — PacketBlock<Packet,1> accZero;
1337 Вызывает bsetzero<Scalar, Packet>(accZero)
1339 Объявляет — Index remaining_depth = (depth & -accRows);
1340 Объявляет — Index k = 0;
1341 Цикл — for(; k + PEEL <= remaining_depth; k+= PEEL)
1343   Вызывает EIGEN_POWER_PREFETCH(rhs_ptr)
1344   Вызывает EIGEN_POWER_PREFETCH(lhs_ptr)
1345   Цикл — for (int l = 0; l < PEEL; l++)
1346     Вызывает MICRO_EXTRA_COL<Scalar, Packet, Index>(lhs_ptr, rhs_ptr, accZero, remaining_rows, remaining_cols)
1349 Цикл — for(; k < remaining_depth; k++)
1351   Вызывает MICRO_EXTRA_COL<Scalar, Packet, Index>(lhs_ptr, rhs_ptr, accZero, remaining_rows, remaining_cols)
1353 Цикл — for(; k < depth; k++)
1355   Объявляет — Packet rhsV[1];
1356   Записывает в rhsV[0] значение pset1<Packet>(rhs_ptr[0])
1357   Вызывает pger<1, Scalar, Packet, Index, false>(&accZero, lhs_ptr, rhsV, remaining_rows)
1358   Обновляет lhs_ptr операцией += с remaining_rows
1359   Обновляет rhs_ptr операцией += с remaining_cols
1362 Записывает в accZero.packet[0] значение vec_mul(pAlpha, accZero.packet[0])
1363 Цикл — for(Index i = 0; i < remaining_rows; i++)
1364   Обновляет res(row + i, col) операцией += с accZero.packet[0][i]
```

<a id="sym-1792465"></a>

## Eigen::internal::MICRO_EXTRA_ROW

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1369 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::MICRO_EXTRA_ROW(const Scalar * & lhs_ptr,const Scalar * & rhs_ptr,PacketBlock<Packet,4> & accZero,Index remaining_rows)
```

AST · строки 1369–1380

```
1375 Объявляет — Packet rhsV[4];
1376 Вызывает pbroadcast4<Packet>(rhs_ptr, rhsV[0], rhsV[1], rhsV[2], rhsV[3])
1377 Вызывает pger<4, Scalar, Packet, false>(&accZero, lhs_ptr, rhsV)
1378 Обновляет lhs_ptr операцией += с remaining_rows
1379 Обновляет rhs_ptr операцией += с accRows
```

<a id="sym-1792466"></a>

## Eigen::internal::gemm_extra_row

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1383 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_extra_row(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index row,Index col,Index rows,Index cols,Index remaining_rows,const Packet & pAlpha,const Packet & pMask)
```

AST · строки 1383–1445

```
1398 Объявляет — const Scalar* rhs_ptr = rhs_base;
1399 Объявляет — const Scalar* lhs_ptr = lhs_base + row*strideA + remaining_rows*offsetA;
1400 Объявляет — PacketBlock<Packet,4> accZero, acc;
1402 Вызывает bsetzero<Scalar, Packet>(accZero)
1404 Объявляет — Index remaining_depth = (col + accRows < cols) ? depth : (depth & -accRows);
1405 Объявляет — Index k = 0;
1406 Цикл — for(; k + PEEL <= remaining_depth; k+= PEEL)
1408   Вызывает EIGEN_POWER_PREFETCH(rhs_ptr)
1409   Вызывает EIGEN_POWER_PREFETCH(lhs_ptr)
1410   Цикл — for (int l = 0; l < PEEL; l++)
1411     Вызывает MICRO_EXTRA_ROW<Scalar, Packet, Index, accRows>(lhs_ptr, rhs_ptr, accZero, remaining_rows)
1414 Цикл — for(; k < remaining_depth; k++)
1416   Вызывает MICRO_EXTRA_ROW<Scalar, Packet, Index, accRows>(lhs_ptr, rhs_ptr, accZero, remaining_rows)
1419 Если ((remaining_depth == depth) && (rows >= accCols))
1421   Цикл — for(Index j = 0; j < 4; j++)
1422     Записывает в acc.packet[j] значение res.template loadPacket<Packet>(row, col + j)
1424   Вызывает bscale<Packet>(acc, accZero, pAlpha, pMask)
1425   Вызывает res.template storePacketBlock<Packet,4>(row, col, acc)
1426 Иначе
1427   Цикл — for(; k < depth; k++)
1429     Объявляет — Packet rhsV[4];
1430     Вызывает pbroadcast4<Packet>(rhs_ptr, rhsV[0], rhsV[1], rhsV[2], rhsV[3])
1431     Вызывает pger<4, Scalar, Packet, Index, false>(&accZero, lhs_ptr, rhsV, remaining_rows)
1432     Обновляет lhs_ptr операцией += с remaining_rows
1433     Обновляет rhs_ptr операцией += с accRows
1436   Цикл — for(Index j = 0; j < 4; j++)
1437     Записывает в accZero.packet[j] значение vec_mul(pAlpha, accZero.packet[j])
1439   Цикл — for(Index j = 0; j < 4; j++)
1440     Цикл — for(Index i = 0; i < remaining_rows; i++)
1441       Обновляет res(row + i, col + j) операцией += с accZero.packet[j][i]
```

<a id="sym-1792467"></a>

## Eigen::internal::gemm_unrolled_iteration

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1561 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_unrolled_iteration(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index & row,Index col,const Packet & pAlpha)
```

AST с фрагментами · строки 1561–1594

```
1572 Объявляет — const Scalar* rhs_ptr = rhs_base;
1573 Объявляет — const Scalar* lhs_ptr0 = NULL, * lhs_ptr1 = NULL, * lhs_ptr2 = NULL, * lhs_ptr3 = NULL, * lhs_ptr4 = NULL, * lhs_ptr5 = NULL, * lhs_ptr6 = NULL, * lhs_ptr7 = NULL;
1574 Объявляет — PacketBlock<Packet,4> accZero0, accZero1, accZero2, accZero3, accZero4, accZero5, accZero6, accZero7;
1575 Объявляет — PacketBlock<Packet,4> acc;
1577 Объявляет — MICRO_SRC_PTR MICRO_DST_PTR Index k = 0;
1581 Цикл — for(; k + PEEL <= depth; k+= PEEL)
1583   Вызывает EIGEN_POWER_PREFETCH(rhs_ptr)
1584   Объявляет — MICRO_PREFETCH MICRO_ONE_PEEL4
1587 Цикл — for(; k < depth; k++)
1589   Операция — MICRO_ONE4
1591 Объявляет — MICRO_STORE row += unroll_factor*accCols;
```

<a id="sym-1792468"></a>

## Eigen::internal::gemm_unrolled_col_iteration

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1597 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_unrolled_col_iteration(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index & row,Index col,Index remaining_cols,const Packet & pAlpha)
```

AST с фрагментами · строки 1597–1631

```
1609 Объявляет — const Scalar* rhs_ptr = rhs_base;
1610 Объявляет — const Scalar* lhs_ptr0 = NULL, * lhs_ptr1 = NULL, * lhs_ptr2 = NULL, * lhs_ptr3 = NULL, * lhs_ptr4 = NULL, * lhs_ptr5 = NULL, * lhs_ptr6 = NULL, *lhs_ptr7 = NULL;
1611 Объявляет — PacketBlock<Packet,1> accZero0, accZero1, accZero2, accZero3, accZero4, accZero5, accZero6, accZero7;
1612 Объявляет — PacketBlock<Packet,1> acc;
1614 Объявляет — MICRO_SRC_PTR MICRO_DST_PTR Index k = 0;
1618 Цикл — for(; k + PEEL <= depth; k+= PEEL)
1620   Вызывает EIGEN_POWER_PREFETCH(rhs_ptr)
1621   Объявляет — MICRO_PREFETCH MICRO_ONE_PEEL1
1624 Цикл — for(; k < depth; k++)
1626   Операция — MICRO_ONE1
1628 Объявляет — MICRO_COL_STORE row += unroll_factor*accCols;
```

<a id="sym-1792469"></a>

## Eigen::internal::gemm_unrolled_col

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1634 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_unrolled_col(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index & row,Index rows,Index col,Index remaining_cols,const Packet & pAlpha)
```

AST · строки 1634–1691

```
1647 Операция — #define MAX_UNROLL 6
1648 Цикл с условием — while(row + MAX_UNROLL*accCols <= rows)
1649   Вызывает gemm_unrolled_col_iteration<MAX_UNROLL, Scalar, Packet, DataMapper, Index, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, remaining_cols, pAlpha)
1651 Выбор ветви — switch( (rows-row)/accCols )
1652   Ветка препроцессора — #if MAX_UNROLL > 7
1653     Ветка 7
1654       Вызывает gemm_unrolled_col_iteration<7, Scalar, Packet, DataMapper, Index, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, remaining_cols, pAlpha)
1655       Выходит из ближайшего цикла или switch — break;
1657   Ветка препроцессора — #if MAX_UNROLL > 6
1658     Ветка 6
1659       Вызывает gemm_unrolled_col_iteration<6, Scalar, Packet, DataMapper, Index, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, remaining_cols, pAlpha)
1660       Выходит из ближайшего цикла или switch — break;
1662   Ветка препроцессора — #if MAX_UNROLL > 5
1663     Ветка 5
1664       Вызывает gemm_unrolled_col_iteration<5, Scalar, Packet, DataMapper, Index, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, remaining_cols, pAlpha)
1665       Выходит из ближайшего цикла или switch — break;
1667   Ветка препроцессора — #if MAX_UNROLL > 4
1668     Ветка 4
1669       Вызывает gemm_unrolled_col_iteration<4, Scalar, Packet, DataMapper, Index, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, remaining_cols, pAlpha)
1670       Выходит из ближайшего цикла или switch — break;
1672   Ветка препроцессора — #if MAX_UNROLL > 3
1673     Ветка 3
1674       Вызывает gemm_unrolled_col_iteration<3, Scalar, Packet, DataMapper, Index, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, remaining_cols, pAlpha)
1675       Выходит из ближайшего цикла или switch — break;
1677   Ветка препроцессора — #if MAX_UNROLL > 2
1678     Ветка 2
1679       Вызывает gemm_unrolled_col_iteration<2, Scalar, Packet, DataMapper, Index, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, remaining_cols, pAlpha)
1680       Выходит из ближайшего цикла или switch — break;
1682   Ветка препроцессора — #if MAX_UNROLL > 1
1683     Ветка 1
1684       Вызывает gemm_unrolled_col_iteration<1, Scalar, Packet, DataMapper, Index, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, remaining_cols, pAlpha)
1685       Выходит из ближайшего цикла или switch — break;
1687   Ветка default
1688     Выходит из ближайшего цикла или switch — break;
1690 Операция — #undef MAX_UNROLL
```

<a id="sym-1792470"></a>

## Eigen::internal::gemm

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1697 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm(const DataMapper & res,const Scalar * blockA,const Scalar * blockB,Index rows,Index depth,Index cols,Scalar alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 1697–1784

```
1699 Объявляет — const Index remaining_rows = rows % accCols;
1700 Объявляет — const Index remaining_cols = cols % accRows;
1702 Если ( strideA == -1 )
1702   Записывает в strideA значение depth
1703 Если ( strideB == -1 )
1703   Записывает в strideB значение depth
1705 Объявляет — const Packet pAlpha = pset1<Packet>(alpha);
1706 Объявляет — const Packet pMask = bmask<Packet>((const int)(remaining_rows));
1708 Объявляет — Index col = 0;
1709 Цикл — for(; col + accRows <= cols; col += accRows)
1711   Объявляет — const Scalar* rhs_base = blockB + col*strideB + accRows*offsetB;
1712   Объявляет — const Scalar* lhs_base = blockA;
1713   Объявляет — Index row = 0;
1715   Операция — #define MAX_UNROLL 6
1716   Цикл с условием — while(row + MAX_UNROLL*accCols <= rows)
1717     Вызывает gemm_unrolled_iteration<MAX_UNROLL, Scalar, Packet, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
1719   Выбор ветви — switch( (rows-row)/accCols )
1720     Ветка препроцессора — #if MAX_UNROLL > 7
1721       Ветка 7
1722         Вызывает gemm_unrolled_iteration<7, Scalar, Packet, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
1723         Выходит из ближайшего цикла или switch — break;
1725     Ветка препроцессора — #if MAX_UNROLL > 6
1726       Ветка 6
1727         Вызывает gemm_unrolled_iteration<6, Scalar, Packet, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
1728         Выходит из ближайшего цикла или switch — break;
1730     Ветка препроцессора — #if MAX_UNROLL > 5
1731       Ветка 5
1732         Вызывает gemm_unrolled_iteration<5, Scalar, Packet, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
1733         Выходит из ближайшего цикла или switch — break;
1735     Ветка препроцессора — #if MAX_UNROLL > 4
1736       Ветка 4
1737         Вызывает gemm_unrolled_iteration<4, Scalar, Packet, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
1738         Выходит из ближайшего цикла или switch — break;
1740     Ветка препроцессора — #if MAX_UNROLL > 3
1741       Ветка 3
1742         Вызывает gemm_unrolled_iteration<3, Scalar, Packet, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
1743         Выходит из ближайшего цикла или switch — break;
1745     Ветка препроцессора — #if MAX_UNROLL > 2
1746       Ветка 2
1747         Вызывает gemm_unrolled_iteration<2, Scalar, Packet, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
1748         Выходит из ближайшего цикла или switch — break;
1750     Ветка препроцессора — #if MAX_UNROLL > 1
1751       Ветка 1
1752         Вызывает gemm_unrolled_iteration<1, Scalar, Packet, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
1753         Выходит из ближайшего цикла или switch — break;
1755     Ветка default
1756       Выходит из ближайшего цикла или switch — break;
1758   Операция — #undef MAX_UNROLL
1760   Если (remaining_rows > 0)
1762     Вызывает gemm_extra_row<Scalar, Packet, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, rows, cols, remaining_rows, pAlpha, pMask)
1766 Если (remaining_cols > 0)
1768   Объявляет — const Scalar* rhs_base = blockB + col*strideB + remaining_cols*offsetB;
1769   Объявляет — const Scalar* lhs_base = blockA;
1771   Цикл — for(; col < cols; col++)
1773     Объявляет — Index row = 0;
1775     Вызывает gemm_unrolled_col<Scalar, Packet, DataMapper, Index, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, rows, col, remaining_cols, pAlpha)
1777     Если (remaining_rows > 0)
1779       Вызывает gemm_extra_col<Scalar, Packet, DataMapper, Index, accRows>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, remaining_rows, remaining_cols, pAlpha)
1781     Операция — rhs_base++
```

<a id="sym-1792471"></a>

## Eigen::internal::MICRO_COMPLEX_EXTRA_COL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1794 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::MICRO_COMPLEX_EXTRA_COL(const Scalar * & lhs_ptr_real,const Scalar * & lhs_ptr_imag,const Scalar * & rhs_ptr_real,const Scalar * & rhs_ptr_imag,PacketBlock<Packet,1> & accReal,PacketBlock<Packet,1> & accImag,Index remaining_rows,Index remaining_cols)
```

AST · строки 1794–1811

```
1801 Объявляет — Packet rhsV[1], rhsVi[1];
1802 Записывает в rhsV[0] значение pset1<Packet>(rhs_ptr_real[0])
1803 Если (!RhsIsReal)
1803   Записывает в rhsVi[0] значение pset1<Packet>(rhs_ptr_imag[0])
1804 Вызывает pgerc<1, Scalar, Packet, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(&accReal, &accImag, lhs_ptr_real, lhs_ptr_imag, rhsV, rhsVi)
1805 Обновляет lhs_ptr_real операцией += с remaining_rows
1806 Если (!LhsIsReal)
1806   Обновляет lhs_ptr_imag операцией += с remaining_rows
1807 Иначе
1807   Вызывает EIGEN_UNUSED_VARIABLE(lhs_ptr_imag)
1808 Обновляет rhs_ptr_real операцией += с remaining_cols
1809 Если (!RhsIsReal)
1809   Обновляет rhs_ptr_imag операцией += с remaining_cols
1810 Иначе
1810   Вызывает EIGEN_UNUSED_VARIABLE(rhs_ptr_imag)
```

<a id="sym-1792472"></a>

## Eigen::internal::gemm_complex_extra_col

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1814 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_complex_extra_col(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index strideB,Index row,Index col,Index remaining_rows,Index remaining_cols,const Packet & pAlphaReal,const Packet & pAlphaImag)
```

AST · строки 1814–1890

```
1829 Объявляет — const Scalar* rhs_ptr_real = rhs_base;
1830 Объявляет — const Scalar* rhs_ptr_imag;
1831 Если (!RhsIsReal)
1831   Записывает в rhs_ptr_imag значение rhs_base + remaining_cols*strideB
1832 Иначе
1832   Вызывает EIGEN_UNUSED_VARIABLE(rhs_ptr_imag)
1833 Объявляет — const Scalar* lhs_ptr_real = lhs_base + advanceRows*row*strideA + remaining_rows*offsetA;
1834 Объявляет — const Scalar* lhs_ptr_imag;
1835 Если (!LhsIsReal)
1835   Записывает в lhs_ptr_imag значение lhs_ptr_real + remaining_rows*strideA
1836 Иначе
1836   Вызывает EIGEN_UNUSED_VARIABLE(lhs_ptr_imag)
1837 Объявляет — PacketBlock<Packet,1> accReal, accImag;
1838 Объявляет — PacketBlock<Packet,1> taccReal, taccImag;
1839 Объявляет — PacketBlock<Packetc,1> acc0, acc1;
1841 Вызывает bsetzero<Scalar, Packet>(accReal)
1842 Вызывает bsetzero<Scalar, Packet>(accImag)
1844 Объявляет — Index remaining_depth = (depth & -accRows);
1845 Объявляет — Index k = 0;
1846 Цикл — for(; k + PEEL_COMPLEX <= remaining_depth; k+= PEEL_COMPLEX)
1848   Вызывает EIGEN_POWER_PREFETCH(rhs_ptr_real)
1849   Если (!RhsIsReal)
1850     Вызывает EIGEN_POWER_PREFETCH(rhs_ptr_imag)
1852   Вызывает EIGEN_POWER_PREFETCH(lhs_ptr_real)
1853   Если (!LhsIsReal)
1854     Вызывает EIGEN_POWER_PREFETCH(lhs_ptr_imag)
1856   Цикл — for (int l = 0; l < PEEL_COMPLEX; l++)
1857     Вызывает MICRO_COMPLEX_EXTRA_COL<Scalar, Packet, Index, accRows, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(lhs_ptr_real, lhs_ptr_imag, rhs_ptr_real, rhs_ptr_imag, accReal, accImag, remaining_rows, remaining_cols)
1860 Цикл — for(; k < remaining_depth; k++)
1862   Вызывает MICRO_COMPLEX_EXTRA_COL<Scalar, Packet, Index, accRows, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(lhs_ptr_real, lhs_ptr_imag, rhs_ptr_real, rhs_ptr_imag, accReal, accImag, remaining_rows, remaining_cols)
1865 Цикл — for(; k < depth; k++)
1867   Объявляет — Packet rhsV[1], rhsVi[1];
1868   Записывает в rhsV[0] значение pset1<Packet>(rhs_ptr_real[0])
1869   Если (!RhsIsReal)
1869     Записывает в rhsVi[0] значение pset1<Packet>(rhs_ptr_imag[0])
1870   Вызывает pgerc<1, Scalar, Packet, Index, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(&accReal, &accImag, lhs_ptr_real, lhs_ptr_imag, rhsV, rhsVi, remaining_rows)
1871   Обновляет lhs_ptr_real операцией += с remaining_rows
1872   Если (!LhsIsReal)
1872     Обновляет lhs_ptr_imag операцией += с remaining_rows
1873   Обновляет rhs_ptr_real операцией += с remaining_cols
1874   Если (!RhsIsReal)
1874     Обновляет rhs_ptr_imag операцией += с remaining_cols
1877 Вызывает bscalec<Packet,1>(accReal, accImag, pAlphaReal, pAlphaImag, taccReal, taccImag)
1878 Вызывает bcouple_common<Packet, Packetc>(taccReal, taccImag, acc0, acc1)
1880 Если ((sizeof(Scalar) == sizeof(float)) && (remaining_rows == 1))
1882   Обновляет res(row + 0, col + 0) операцией += с pfirst<Packetc>(acc0.packet[0])
1883 Иначе
1884   Обновляет acc0.packet[0] операцией += с res.template loadPacket<Packetc>(row + 0, col + 0)
1885   Вызывает res.template storePacketBlock<Packetc,1>(row + 0, col + 0, acc0)
1886   Если (remaining_rows > accColsC)
1887     Обновляет res(row + accColsC, col + 0) операцией += с pfirst<Packetc>(acc1.packet[0])
```

<a id="sym-1792473"></a>

## Eigen::internal::MICRO_COMPLEX_EXTRA_ROW

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1893 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::MICRO_COMPLEX_EXTRA_ROW(const Scalar * & lhs_ptr_real,const Scalar * & lhs_ptr_imag,const Scalar * & rhs_ptr_real,const Scalar * & rhs_ptr_imag,PacketBlock<Packet,4> & accReal,PacketBlock<Packet,4> & accImag,Index remaining_rows)
```

AST · строки 1893–1909

```
1899 Объявляет — Packet rhsV[4], rhsVi[4];
1900 Вызывает pbroadcast4_old<Packet>(rhs_ptr_real, rhsV[0], rhsV[1], rhsV[2], rhsV[3])
1901 Если (!RhsIsReal)
1901   Вызывает pbroadcast4_old<Packet>(rhs_ptr_imag, rhsVi[0], rhsVi[1], rhsVi[2], rhsVi[3])
1902 Вызывает pgerc<4, Scalar, Packet, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(&accReal, &accImag, lhs_ptr_real, lhs_ptr_imag, rhsV, rhsVi)
1903 Обновляет lhs_ptr_real операцией += с remaining_rows
1904 Если (!LhsIsReal)
1904   Обновляет lhs_ptr_imag операцией += с remaining_rows
1905 Иначе
1905   Вызывает EIGEN_UNUSED_VARIABLE(lhs_ptr_imag)
1906 Обновляет rhs_ptr_real операцией += с accRows
1907 Если (!RhsIsReal)
1907   Обновляет rhs_ptr_imag операцией += с accRows
1908 Иначе
1908   Вызывает EIGEN_UNUSED_VARIABLE(rhs_ptr_imag)
```

<a id="sym-1792474"></a>

## Eigen::internal::gemm_complex_extra_row

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 1912 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_complex_extra_row(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index strideB,Index row,Index col,Index rows,Index cols,Index remaining_rows,const Packet & pAlphaReal,const Packet & pAlphaImag,const Packet & pMask)
```

AST · строки 1912–2005

```
1929 Объявляет — const Scalar* rhs_ptr_real = rhs_base;
1930 Объявляет — const Scalar* rhs_ptr_imag;
1931 Если (!RhsIsReal)
1931   Записывает в rhs_ptr_imag значение rhs_base + accRows*strideB
1932 Иначе
1932   Вызывает EIGEN_UNUSED_VARIABLE(rhs_ptr_imag)
1933 Объявляет — const Scalar* lhs_ptr_real = lhs_base + advanceRows*row*strideA + remaining_rows*offsetA;
1934 Объявляет — const Scalar* lhs_ptr_imag;
1935 Если (!LhsIsReal)
1935   Записывает в lhs_ptr_imag значение lhs_ptr_real + remaining_rows*strideA
1936 Иначе
1936   Вызывает EIGEN_UNUSED_VARIABLE(lhs_ptr_imag)
1937 Объявляет — PacketBlock<Packet,4> accReal, accImag;
1938 Объявляет — PacketBlock<Packet,4> taccReal, taccImag;
1939 Объявляет — PacketBlock<Packetc,4> acc0, acc1;
1940 Объявляет — PacketBlock<Packetc,8> tRes;
1942 Вызывает bsetzero<Scalar, Packet>(accReal)
1943 Вызывает bsetzero<Scalar, Packet>(accImag)
1945 Объявляет — Index remaining_depth = (col + accRows < cols) ? depth : (depth & -accRows);
1946 Объявляет — Index k = 0;
1947 Цикл — for(; k + PEEL_COMPLEX <= remaining_depth; k+= PEEL_COMPLEX)
1949   Вызывает EIGEN_POWER_PREFETCH(rhs_ptr_real)
1950   Если (!RhsIsReal)
1951     Вызывает EIGEN_POWER_PREFETCH(rhs_ptr_imag)
1953   Вызывает EIGEN_POWER_PREFETCH(lhs_ptr_real)
1954   Если (!LhsIsReal)
1955     Вызывает EIGEN_POWER_PREFETCH(lhs_ptr_imag)
1957   Цикл — for (int l = 0; l < PEEL_COMPLEX; l++)
1958     Вызывает MICRO_COMPLEX_EXTRA_ROW<Scalar, Packet, Index, accRows, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(lhs_ptr_real, lhs_ptr_imag, rhs_ptr_real, rhs_ptr_imag, accReal, accImag, remaining_rows)
1961 Цикл — for(; k < remaining_depth; k++)
1963   Вызывает MICRO_COMPLEX_EXTRA_ROW<Scalar, Packet, Index, accRows, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(lhs_ptr_real, lhs_ptr_imag, rhs_ptr_real, rhs_ptr_imag, accReal, accImag, remaining_rows)
1966 Если ((remaining_depth == depth) && (rows >= accCols))
1968   Вызывает bload<DataMapper, Packetc, Index, accColsC, 0, ColMajor>(tRes, res, row, col)
1969   Вызывает bscalec<Packet>(accReal, accImag, pAlphaReal, pAlphaImag, taccReal, taccImag, pMask)
1970   Вызывает bcouple<Packet, Packetc>(taccReal, taccImag, tRes, acc0, acc1)
1971   Вызывает res.template storePacketBlock<Packetc,4>(row + 0, col, acc0)
1972   Вызывает res.template storePacketBlock<Packetc,4>(row + accColsC, col, acc1)
1973 Иначе
1974   Цикл — for(; k < depth; k++)
1976     Объявляет — Packet rhsV[4], rhsVi[4];
1977     Вызывает pbroadcast4_old<Packet>(rhs_ptr_real, rhsV[0], rhsV[1], rhsV[2], rhsV[3])
1978     Если (!RhsIsReal)
1978       Вызывает pbroadcast4_old<Packet>(rhs_ptr_imag, rhsVi[0], rhsVi[1], rhsVi[2], rhsVi[3])
1979     Вызывает pgerc<4, Scalar, Packet, Index, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(&accReal, &accImag, lhs_ptr_real, lhs_ptr_imag, rhsV, rhsVi, remaining_rows)
1980     Обновляет lhs_ptr_real операцией += с remaining_rows
1981     Если (!LhsIsReal)
1981       Обновляет lhs_ptr_imag операцией += с remaining_rows
1982     Обновляет rhs_ptr_real операцией += с accRows
1983     Если (!RhsIsReal)
1983       Обновляет rhs_ptr_imag операцией += с accRows
1986   Вызывает bscalec<Packet,4>(accReal, accImag, pAlphaReal, pAlphaImag, taccReal, taccImag)
1987   Вызывает bcouple_common<Packet, Packetc>(taccReal, taccImag, acc0, acc1)
1989   Если ((sizeof(Scalar) == sizeof(float)) && (remaining_rows == 1))
1991     Цикл — for(Index j = 0; j < 4; j++)
1992       Обновляет res(row + 0, col + j) операцией += с pfirst<Packetc>(acc0.packet[j])
1994   Иначе
1995     Цикл — for(Index j = 0; j < 4; j++)
1996       Объявляет — PacketBlock<Packetc,1> acc2;
1997       Записывает в acc2.packet[0] значение res.template loadPacket<Packetc>(row + 0, col + j) + acc0.packet[j]
1998       Вызывает res.template storePacketBlock<Packetc,1>(row + 0, col + j, acc2)
1999       Если (remaining_rows > accColsC)
2000         Обновляет res(row + accColsC, col + j) операцией += с pfirst<Packetc>(acc1.packet[j])
```

<a id="sym-1792475"></a>

## Eigen::internal::gemm_complex_unrolled_iteration

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2163 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_complex_unrolled_iteration(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index strideB,Index & row,Index col,const Packet & pAlphaReal,const Packet & pAlphaImag)
```

AST с фрагментами · строки 2163–2213

```
2176 Объявляет — const Scalar* rhs_ptr_real = rhs_base;
2177 Объявляет — const Scalar* rhs_ptr_imag;
2178 Если (!RhsIsReal)
2179   Записывает в rhs_ptr_imag значение rhs_base + accRows*strideB
2180 Иначе
2181   Вызывает EIGEN_UNUSED_VARIABLE(rhs_ptr_imag)
2183 Объявляет — const Scalar* lhs_ptr_real0 = NULL, * lhs_ptr_imag0 = NULL, * lhs_ptr_real1 = NULL, * lhs_ptr_imag1 = NULL;
2184 Объявляет — const Scalar* lhs_ptr_real2 = NULL, * lhs_ptr_imag2 = NULL, * lhs_ptr_real3 = NULL, * lhs_ptr_imag3 = NULL;
2185 Объявляет — const Scalar* lhs_ptr_real4 = NULL, * lhs_ptr_imag4 = NULL;
2186 Объявляет — PacketBlock<Packet,4> accReal0, accImag0, accReal1, accImag1;
2187 Объявляет — PacketBlock<Packet,4> accReal2, accImag2, accReal3, accImag3;
2188 Объявляет — PacketBlock<Packet,4> accReal4, accImag4;
2189 Объявляет — PacketBlock<Packet,4> taccReal, taccImag;
2190 Объявляет — PacketBlock<Packetc,4> acc0, acc1;
2191 Объявляет — PacketBlock<Packetc,8> tRes;
2193 Объявляет — MICRO_COMPLEX_SRC_PTR MICRO_COMPLEX_DST_PTR Index k = 0;
2197 Цикл — for(; k + PEEL_COMPLEX <= depth; k+= PEEL_COMPLEX)
2199   Вызывает EIGEN_POWER_PREFETCH(rhs_ptr_real)
2200   Если (!RhsIsReal)
2201     Вызывает EIGEN_POWER_PREFETCH(rhs_ptr_imag)
2203   Объявляет — MICRO_COMPLEX_PREFETCH MICRO_COMPLEX_ONE_PEEL4
2206 Цикл — for(; k < depth; k++)
2208   Операция — MICRO_COMPLEX_ONE4
2210 Объявляет — MICRO_COMPLEX_STORE row += unroll_factor*accCols;
```

<a id="sym-1792476"></a>

## Eigen::internal::gemm_complex_unrolled_col_iteration

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2216 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_complex_unrolled_col_iteration(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index strideB,Index & row,Index col,Index remaining_cols,const Packet & pAlphaReal,const Packet & pAlphaImag)
```

AST с фрагментами · строки 2216–2267

```
2230 Объявляет — const Scalar* rhs_ptr_real = rhs_base;
2231 Объявляет — const Scalar* rhs_ptr_imag;
2232 Если (!RhsIsReal)
2233   Записывает в rhs_ptr_imag значение rhs_base + remaining_cols*strideB
2234 Иначе
2235   Вызывает EIGEN_UNUSED_VARIABLE(rhs_ptr_imag)
2237 Объявляет — const Scalar* lhs_ptr_real0 = NULL, * lhs_ptr_imag0 = NULL, * lhs_ptr_real1 = NULL, * lhs_ptr_imag1 = NULL;
2238 Объявляет — const Scalar* lhs_ptr_real2 = NULL, * lhs_ptr_imag2 = NULL, * lhs_ptr_real3 = NULL, * lhs_ptr_imag3 = NULL;
2239 Объявляет — const Scalar* lhs_ptr_real4 = NULL, * lhs_ptr_imag4 = NULL;
2240 Объявляет — PacketBlock<Packet,1> accReal0, accImag0, accReal1, accImag1;
2241 Объявляет — PacketBlock<Packet,1> accReal2, accImag2, accReal3, accImag3;
2242 Объявляет — PacketBlock<Packet,1> accReal4, accImag4;
2243 Объявляет — PacketBlock<Packet,1> taccReal, taccImag;
2244 Объявляет — PacketBlock<Packetc,1> acc0, acc1;
2245 Объявляет — PacketBlock<Packetc,2> tRes;
2247 Объявляет — MICRO_COMPLEX_SRC_PTR MICRO_COMPLEX_DST_PTR Index k = 0;
2251 Цикл — for(; k + PEEL_COMPLEX <= depth; k+= PEEL_COMPLEX)
2253   Вызывает EIGEN_POWER_PREFETCH(rhs_ptr_real)
2254   Если (!RhsIsReal)
2255     Вызывает EIGEN_POWER_PREFETCH(rhs_ptr_imag)
2257   Объявляет — MICRO_COMPLEX_PREFETCH MICRO_COMPLEX_ONE_PEEL1
2260 Цикл — for(; k < depth; k++)
2262   Операция — MICRO_COMPLEX_ONE1
2264 Объявляет — MICRO_COMPLEX_COL_STORE row += unroll_factor*accCols;
```

<a id="sym-1792477"></a>

## Eigen::internal::gemm_complex_unrolled_col

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2270 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_complex_unrolled_col(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index strideB,Index & row,Index rows,Index col,Index remaining_cols,const Packet & pAlphaReal,const Packet & pAlphaImag)
```

AST · строки 2270–2314

```
2285 Операция — #define MAX_COMPLEX_UNROLL 3
2286 Цикл с условием — while(row + MAX_COMPLEX_UNROLL*accCols <= rows)
2287   Вызывает gemm_complex_unrolled_col_iteration<MAX_COMPLEX_UNROLL, Scalar, Packet, Packetc, DataMapper, Index, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, remaining_cols, pAlphaReal, pAlphaImag)
2289 Выбор ветви — switch( (rows-row)/accCols )
2290   Ветка препроцессора — #if MAX_COMPLEX_UNROLL > 4
2291     Ветка 4
2292       Вызывает gemm_complex_unrolled_col_iteration<4, Scalar, Packet, Packetc, DataMapper, Index, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, remaining_cols, pAlphaReal, pAlphaImag)
2293       Выходит из ближайшего цикла или switch — break;
2295   Ветка препроцессора — #if MAX_COMPLEX_UNROLL > 3
2296     Ветка 3
2297       Вызывает gemm_complex_unrolled_col_iteration<3, Scalar, Packet, Packetc, DataMapper, Index, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, remaining_cols, pAlphaReal, pAlphaImag)
2298       Выходит из ближайшего цикла или switch — break;
2300   Ветка препроцессора — #if MAX_COMPLEX_UNROLL > 2
2301     Ветка 2
2302       Вызывает gemm_complex_unrolled_col_iteration<2, Scalar, Packet, Packetc, DataMapper, Index, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, remaining_cols, pAlphaReal, pAlphaImag)
2303       Выходит из ближайшего цикла или switch — break;
2305   Ветка препроцессора — #if MAX_COMPLEX_UNROLL > 1
2306     Ветка 1
2307       Вызывает gemm_complex_unrolled_col_iteration<1, Scalar, Packet, Packetc, DataMapper, Index, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, remaining_cols, pAlphaReal, pAlphaImag)
2308       Выходит из ближайшего цикла или switch — break;
2310   Ветка default
2311     Выходит из ближайшего цикла или switch — break;
2313 Операция — #undef MAX_COMPLEX_UNROLL
```

<a id="sym-1792478"></a>

## Eigen::internal::gemm_complex

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2317 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_complex(const DataMapper & res,const LhsScalar * blockAc,const RhsScalar * blockBc,Index rows,Index depth,Index cols,Scalarc alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 2317–2393

```
2319 Объявляет — const Index remaining_rows = rows % accCols;
2320 Объявляет — const Index remaining_cols = cols % accRows;
2322 Если ( strideA == -1 )
2322   Записывает в strideA значение depth
2323 Если ( strideB == -1 )
2323   Записывает в strideB значение depth
2325 Объявляет — const Packet pAlphaReal = pset1<Packet>(alpha.real());
2326 Объявляет — const Packet pAlphaImag = pset1<Packet>(alpha.imag());
2327 Объявляет — const Packet pMask = bmask<Packet>((const int)(remaining_rows));
2329 Объявляет — const Scalar* blockA = (Scalar *) blockAc;
2330 Объявляет — const Scalar* blockB = (Scalar *) blockBc;
2332 Объявляет — Index col = 0;
2333 Цикл — for(; col + accRows <= cols; col += accRows)
2335   Объявляет — const Scalar* rhs_base = blockB + advanceCols*col*strideB + accRows*offsetB;
2336   Объявляет — const Scalar* lhs_base = blockA;
2337   Объявляет — Index row = 0;
2339   Операция — #define MAX_COMPLEX_UNROLL 3
2340   Цикл с условием — while(row + MAX_COMPLEX_UNROLL*accCols <= rows)
2341     Вызывает gemm_complex_unrolled_iteration<MAX_COMPLEX_UNROLL, Scalar, Packet, Packetc, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, pAlphaReal, pAlphaImag)
2343   Выбор ветви — switch( (rows-row)/accCols )
2344     Ветка препроцессора — #if MAX_COMPLEX_UNROLL > 4
2345       Ветка 4
2346         Вызывает gemm_complex_unrolled_iteration<4, Scalar, Packet, Packetc, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, pAlphaReal, pAlphaImag)
2347         Выходит из ближайшего цикла или switch — break;
2349     Ветка препроцессора — #if MAX_COMPLEX_UNROLL > 3
2350       Ветка 3
2351         Вызывает gemm_complex_unrolled_iteration<3, Scalar, Packet, Packetc, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, pAlphaReal, pAlphaImag)
2352         Выходит из ближайшего цикла или switch — break;
2354     Ветка препроцессора — #if MAX_COMPLEX_UNROLL > 2
2355       Ветка 2
2356         Вызывает gemm_complex_unrolled_iteration<2, Scalar, Packet, Packetc, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, pAlphaReal, pAlphaImag)
2357         Выходит из ближайшего цикла или switch — break;
2359     Ветка препроцессора — #if MAX_COMPLEX_UNROLL > 1
2360       Ветка 1
2361         Вызывает gemm_complex_unrolled_iteration<1, Scalar, Packet, Packetc, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, pAlphaReal, pAlphaImag)
2362         Выходит из ближайшего цикла или switch — break;
2364     Ветка default
2365       Выходит из ближайшего цикла или switch — break;
2367   Операция — #undef MAX_COMPLEX_UNROLL
2369   Если (remaining_rows > 0)
2371     Вызывает gemm_complex_extra_row<Scalar, Packet, Packetc, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, rows, cols, remaining_rows, pAlphaReal, pAlphaImag, pMask)
2375 Если (remaining_cols > 0)
2377   Объявляет — const Scalar* rhs_base = blockB + advanceCols*col*strideB + remaining_cols*offsetB;
2378   Объявляет — const Scalar* lhs_base = blockA;
2380   Цикл — for(; col < cols; col++)
2382     Объявляет — Index row = 0;
2384     Вызывает gemm_complex_unrolled_col<Scalar, Packet, Packetc, DataMapper, Index, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, rows, col, remaining_cols, pAlphaReal, pAlphaImag)
2386     Если (remaining_rows > 0)
2388       Вызывает gemm_complex_extra_col<Scalar, Packet, Packetc, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, remaining_rows, remaining_cols, pAlphaReal, pAlphaImag)
2390     Операция — rhs_base++
```

<a id="sym-1792479"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2405 · prototype

```
void Eigen::internal::gemm_pack_lhs::operator ()(double * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride=0,Index offset=0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792480) · [вариант 2](symbols-1793.md#sym-1792482)

<a id="sym-1792480"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2410 · function

```
void Eigen::internal::gemm_pack_lhs::operator ()(double * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIX_PRODUCT_ALTIVEC_H
```

AST · строки 2410–2414

```
2412 Объявляет — dhs_pack<double, Index, DataMapper, Packet2d, ColMajor, PanelMode, true> pack;
2413 Вызывает pack(blockA, lhs, depth, rows, stride, offset)
```

<a id="sym-1792481"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2419 · prototype

```
void Eigen::internal::gemm_pack_lhs::operator ()(double * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride=0,Index offset=0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792480) · [вариант 2](symbols-1793.md#sym-1792482)

<a id="sym-1792482"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2424 · function

```
void Eigen::internal::gemm_pack_lhs::operator ()(double * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIX_PRODUCT_ALTIVEC_H
```

AST · строки 2424–2428

```
2426 Объявляет — dhs_pack<double, Index, DataMapper, Packet2d, RowMajor, PanelMode, true> pack;
2427 Вызывает pack(blockA, lhs, depth, rows, stride, offset)
```

<a id="sym-1792483"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2434 · prototype

```
void Eigen::internal::gemm_pack_rhs::operator ()(double * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride=0,Index offset=0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792484) · [вариант 2](symbols-1793.md#sym-1792486)

<a id="sym-1792484"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2439 · function

```
void Eigen::internal::gemm_pack_rhs::operator ()(double * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride,Index offset)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIX_PRODUCT_ALTIVEC_H
#if EIGEN_ALTIVEC_USE_CUSTOM_PACK
```

AST · строки 2439–2443

```
2441 Объявляет — dhs_pack<double, Index, DataMapper, Packet2d, ColMajor, PanelMode, false> pack;
2442 Вызывает pack(blockB, rhs, depth, cols, stride, offset)
```

<a id="sym-1792485"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2448 · prototype

```
void Eigen::internal::gemm_pack_rhs::operator ()(double * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride=0,Index offset=0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792484) · [вариант 2](symbols-1793.md#sym-1792486)

<a id="sym-1792486"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2453 · function

```
void Eigen::internal::gemm_pack_rhs::operator ()(double * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride,Index offset)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIX_PRODUCT_ALTIVEC_H
#if EIGEN_ALTIVEC_USE_CUSTOM_PACK
```

AST · строки 2453–2457

```
2455 Объявляет — dhs_pack<double, Index, DataMapper, Packet2d, RowMajor, PanelMode, false> pack;
2456 Вызывает pack(blockB, rhs, depth, cols, stride, offset)
```

<a id="sym-1792487"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2463 · prototype

```
void Eigen::internal::gemm_pack_lhs::operator ()(float * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride=0,Index offset=0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792488) · [вариант 2](symbols-1793.md#sym-1792490)

<a id="sym-1792488"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2468 · function

```
void Eigen::internal::gemm_pack_lhs::operator ()(float * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIX_PRODUCT_ALTIVEC_H
```

AST · строки 2468–2472

```
2470 Объявляет — dhs_pack<float, Index, DataMapper, Packet4f, RowMajor, PanelMode, true> pack;
2471 Вызывает pack(blockA, lhs, depth, rows, stride, offset)
```

<a id="sym-1792489"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2477 · prototype

```
void Eigen::internal::gemm_pack_lhs::operator ()(float * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride=0,Index offset=0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792488) · [вариант 2](symbols-1793.md#sym-1792490)

<a id="sym-1792490"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2482 · function

```
void Eigen::internal::gemm_pack_lhs::operator ()(float * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIX_PRODUCT_ALTIVEC_H
```

AST · строки 2482–2486

```
2484 Объявляет — dhs_pack<float, Index, DataMapper, Packet4f, ColMajor, PanelMode, true> pack;
2485 Вызывает pack(blockA, lhs, depth, rows, stride, offset)
```

<a id="sym-1792491"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2491 · prototype

```
void Eigen::internal::gemm_pack_lhs::operator ()(std::complex<float> * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride=0,Index offset=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792492"></a>

## Eigen::internal::gemm_pack_lhs::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2496 · function

```
void Eigen::internal::gemm_pack_lhs::complex::operator ()(std::complex<float> * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

AST · строки 2496–2500

```
2498 Объявляет — dhs_cpack<float, Index, DataMapper, Packet4f, Packet2cf, RowMajor, Conjugate, PanelMode, true> pack;
2499 Вызывает pack(blockA, lhs, depth, rows, stride, offset)
```

<a id="sym-1792493"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2505 · prototype

```
void Eigen::internal::gemm_pack_lhs::operator ()(std::complex<float> * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride=0,Index offset=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792494"></a>

## Eigen::internal::gemm_pack_lhs::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2510 · function

```
void Eigen::internal::gemm_pack_lhs::complex::operator ()(std::complex<float> * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

AST · строки 2510–2514

```
2512 Объявляет — dhs_cpack<float, Index, DataMapper, Packet4f, Packet2cf, ColMajor, Conjugate, PanelMode, true> pack;
2513 Вызывает pack(blockA, lhs, depth, rows, stride, offset)
```

<a id="sym-1792495"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2520 · prototype

```
void Eigen::internal::gemm_pack_rhs::operator ()(float * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride=0,Index offset=0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792496) · [вариант 2](symbols-1793.md#sym-1792498)

<a id="sym-1792496"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2525 · function

```
void Eigen::internal::gemm_pack_rhs::operator ()(float * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride,Index offset)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIX_PRODUCT_ALTIVEC_H
#if EIGEN_ALTIVEC_USE_CUSTOM_PACK
```

AST · строки 2525–2529

```
2527 Объявляет — dhs_pack<float, Index, DataMapper, Packet4f, ColMajor, PanelMode, false> pack;
2528 Вызывает pack(blockB, rhs, depth, cols, stride, offset)
```

<a id="sym-1792497"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2534 · prototype

```
void Eigen::internal::gemm_pack_rhs::operator ()(float * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride=0,Index offset=0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792496) · [вариант 2](symbols-1793.md#sym-1792498)

<a id="sym-1792498"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2539 · function

```
void Eigen::internal::gemm_pack_rhs::operator ()(float * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride,Index offset)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIX_PRODUCT_ALTIVEC_H
#if EIGEN_ALTIVEC_USE_CUSTOM_PACK
```

AST · строки 2539–2543

```
2541 Объявляет — dhs_pack<float, Index, DataMapper, Packet4f, RowMajor, PanelMode, false> pack;
2542 Вызывает pack(blockB, rhs, depth, cols, stride, offset)
```

<a id="sym-1792499"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2549 · prototype

```
void Eigen::internal::gemm_pack_rhs::operator ()(std::complex<float> * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride=0,Index offset=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792500"></a>

## Eigen::internal::gemm_pack_rhs::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2554 · function

```
void Eigen::internal::gemm_pack_rhs::complex::operator ()(std::complex<float> * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride,Index offset)
```

AST · строки 2554–2558

```
2556 Объявляет — dhs_cpack<float, Index, DataMapper, Packet4f, Packet2cf, ColMajor, Conjugate, PanelMode, false> pack;
2557 Вызывает pack(blockB, rhs, depth, cols, stride, offset)
```

<a id="sym-1792501"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2563 · prototype

```
void Eigen::internal::gemm_pack_rhs::operator ()(std::complex<float> * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride=0,Index offset=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792502"></a>

## Eigen::internal::gemm_pack_rhs::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2568 · function

```
void Eigen::internal::gemm_pack_rhs::complex::operator ()(std::complex<float> * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride,Index offset)
```

AST · строки 2568–2572

```
2570 Объявляет — dhs_cpack<float, Index, DataMapper, Packet4f, Packet2cf, RowMajor, Conjugate, PanelMode, false> pack;
2571 Вызывает pack(blockB, rhs, depth, cols, stride, offset)
```

<a id="sym-1792503"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2577 · prototype

```
void Eigen::internal::gemm_pack_lhs::operator ()(std::complex<double> * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride=0,Index offset=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792504"></a>

## Eigen::internal::gemm_pack_lhs::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2582 · function

```
void Eigen::internal::gemm_pack_lhs::complex::operator ()(std::complex<double> * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

AST · строки 2582–2586

```
2584 Объявляет — dhs_cpack<double, Index, DataMapper, Packet2d, Packet1cd, RowMajor, Conjugate, PanelMode, true> pack;
2585 Вызывает pack(blockA, lhs, depth, rows, stride, offset)
```

<a id="sym-1792505"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2591 · prototype

```
void Eigen::internal::gemm_pack_lhs::operator ()(std::complex<double> * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride=0,Index offset=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792506"></a>

## Eigen::internal::gemm_pack_lhs::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2596 · function

```
void Eigen::internal::gemm_pack_lhs::complex::operator ()(std::complex<double> * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

AST · строки 2596–2600

```
2598 Объявляет — dhs_cpack<double, Index, DataMapper, Packet2d, Packet1cd, ColMajor, Conjugate, PanelMode, true> pack;
2599 Вызывает pack(blockA, lhs, depth, rows, stride, offset)
```

<a id="sym-1792507"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2605 · prototype

```
void Eigen::internal::gemm_pack_rhs::operator ()(std::complex<double> * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride=0,Index offset=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792508"></a>

## Eigen::internal::gemm_pack_rhs::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2610 · function

```
void Eigen::internal::gemm_pack_rhs::complex::operator ()(std::complex<double> * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride,Index offset)
```

AST · строки 2610–2614

```
2612 Объявляет — dhs_cpack<double, Index, DataMapper, Packet2d, Packet1cd, ColMajor, Conjugate, PanelMode, false> pack;
2613 Вызывает pack(blockB, rhs, depth, cols, stride, offset)
```

<a id="sym-1792509"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2619 · prototype

```
void Eigen::internal::gemm_pack_rhs::operator ()(std::complex<double> * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride=0,Index offset=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792510"></a>

## Eigen::internal::gemm_pack_rhs::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2624 · function

```
void Eigen::internal::gemm_pack_rhs::complex::operator ()(std::complex<double> * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride,Index offset)
```

AST · строки 2624–2628

```
2626 Объявляет — dhs_cpack<double, Index, DataMapper, Packet2d, Packet1cd, RowMajor, Conjugate, PanelMode, false> pack;
2627 Вызывает pack(blockB, rhs, depth, cols, stride, offset)
```

<a id="sym-1792511"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2637 · prototype

```
void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const float * blockA,const float * blockB,Index rows,Index depth,Index cols,float alpha,Index strideA=-1,Index strideB=-1,Index offsetA=0,Index offsetB=0)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792512)

<a id="sym-1792512"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2644 · function

```
void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const float * blockA,const float * blockB,Index rows,Index depth,Index cols,float alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 2644–2666

```
2648 Объявляет — const Index accRows = quad_traits<float>::rows;
2649 Объявляет — const Index accCols = quad_traits<float>::size;
2650 Объявляет — void (*gemm_function)(const DataMapper&, const float*, const float*, Index, Index, Index, float, Index, Index, Index, Index);
2652 Ветка препроцессора — #ifdef EIGEN_ALTIVEC_MMA_ONLY
2654   Записывает в gemm_function значение &Eigen::internal::gemmMMA<float, Index, Packet, RhsPacket, DataMapper, accRows, accCols>
2655   Ветка препроцессора — #elif defined(ALTIVEC_MMA_SUPPORT) && !defined(EIGEN_ALTIVEC_DISABLE_MMA)
2656     Если (__builtin_cpu_supports ("arch_3_1") && __builtin_cpu_supports ("mma"))
2657       Записывает в gemm_function значение &Eigen::internal::gemmMMA<float, Index, Packet, RhsPacket, DataMapper, accRows, accCols>
2659     Иначе
2660       Записывает в gemm_function значение &Eigen::internal::gemm<float, Index, Packet, RhsPacket, DataMapper, accRows, accCols>
2662     Ветка препроцессора — #else
2663       Записывает в gemm_function значение &Eigen::internal::gemm<float, Index, Packet, RhsPacket, DataMapper, accRows, accCols>
2665 Вызывает gemm_function(res, blockA, blockB, rows, depth, cols, alpha, strideA, strideB, offsetA, offsetB)
```

<a id="sym-1792513"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2675 · prototype

```
void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const std::complex<float> * blockA,const std::complex<float> * blockB,Index rows,Index depth,Index cols,std::complex<float> alpha,Index strideA=-1,Index strideB=-1,Index offsetA=0,Index offsetB=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792514"></a>

## Eigen::internal::gebp_kernel::complex::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2682 · function

```
void Eigen::internal::gebp_kernel::complex::complex::operator ()(const DataMapper & res,const std::complex<float> * blockA,const std::complex<float> * blockB,Index rows,Index depth,Index cols,std::complex<float> alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 2682–2705

```
2686 Объявляет — const Index accRows = quad_traits<float>::rows;
2687 Объявляет — const Index accCols = quad_traits<float>::size;
2688 Объявляет — void (*gemm_function)(const DataMapper&, const std::complex<float>*, const std::complex<float>*, Index, Index, Index, std::complex<float>, Index, Index, Index, Index);
2691 Ветка препроцессора — #ifdef EIGEN_ALTIVEC_MMA_ONLY
2693   Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<std::complex<float>, std::complex<float>, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, false>
2694   Ветка препроцессора — #elif defined(ALTIVEC_MMA_SUPPORT) && !defined(EIGEN_ALTIVEC_DISABLE_MMA)
2695     Если (__builtin_cpu_supports ("arch_3_1") && __builtin_cpu_supports ("mma"))
2696       Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<std::complex<float>, std::complex<float>, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, false>
2698     Иначе
2699       Записывает в gemm_function значение &Eigen::internal::gemm_complex<std::complex<float>, std::complex<float>, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, false>
2701     Ветка препроцессора — #else
2702       Записывает в gemm_function значение &Eigen::internal::gemm_complex<std::complex<float>, std::complex<float>, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, false>
2704 Вызывает gemm_function(res, blockA, blockB, rows, depth, cols, alpha, strideA, strideB, offsetA, offsetB)
```

<a id="sym-1792515"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2714 · prototype

```
void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const float * blockA,const std::complex<float> * blockB,Index rows,Index depth,Index cols,std::complex<float> alpha,Index strideA=-1,Index strideB=-1,Index offsetA=0,Index offsetB=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792516"></a>

## Eigen::internal::gebp_kernel::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2721 · function

```
void Eigen::internal::gebp_kernel::complex::operator ()(const DataMapper & res,const float * blockA,const std::complex<float> * blockB,Index rows,Index depth,Index cols,std::complex<float> alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 2721–2743

```
2725 Объявляет — const Index accRows = quad_traits<float>::rows;
2726 Объявляет — const Index accCols = quad_traits<float>::size;
2727 Объявляет — void (*gemm_function)(const DataMapper&, const float*, const std::complex<float>*, Index, Index, Index, std::complex<float>, Index, Index, Index, Index);
2729 Ветка препроцессора — #ifdef EIGEN_ALTIVEC_MMA_ONLY
2731   Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<float, std::complex<float>, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, true, false>
2732   Ветка препроцессора — #elif defined(ALTIVEC_MMA_SUPPORT) && !defined(EIGEN_ALTIVEC_DISABLE_MMA)
2733     Если (__builtin_cpu_supports ("arch_3_1") && __builtin_cpu_supports ("mma"))
2734       Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<float, std::complex<float>, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, true, false>
2736     Иначе
2737       Записывает в gemm_function значение &Eigen::internal::gemm_complex<float, std::complex<float>, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, true, false>
2739     Ветка препроцессора — #else
2740       Записывает в gemm_function значение &Eigen::internal::gemm_complex<float, std::complex<float>, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, true, false>
2742 Вызывает gemm_function(res, blockA, blockB, rows, depth, cols, alpha, strideA, strideB, offsetA, offsetB)
```

<a id="sym-1792517"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2752 · prototype

```
void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const std::complex<float> * blockA,const float * blockB,Index rows,Index depth,Index cols,std::complex<float> alpha,Index strideA=-1,Index strideB=-1,Index offsetA=0,Index offsetB=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792518"></a>

## Eigen::internal::gebp_kernel::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2759 · function

```
void Eigen::internal::gebp_kernel::complex::operator ()(const DataMapper & res,const std::complex<float> * blockA,const float * blockB,Index rows,Index depth,Index cols,std::complex<float> alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 2759–2781

```
2763 Объявляет — const Index accRows = quad_traits<float>::rows;
2764 Объявляет — const Index accCols = quad_traits<float>::size;
2765 Объявляет — void (*gemm_function)(const DataMapper&, const std::complex<float>*, const float*, Index, Index, Index, std::complex<float>, Index, Index, Index, Index);
2767 Ветка препроцессора — #ifdef EIGEN_ALTIVEC_MMA_ONLY
2769   Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<std::complex<float>, float, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, true>
2770   Ветка препроцессора — #elif defined(ALTIVEC_MMA_SUPPORT) && !defined(EIGEN_ALTIVEC_DISABLE_MMA)
2771     Если (__builtin_cpu_supports ("arch_3_1") && __builtin_cpu_supports ("mma"))
2772       Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<std::complex<float>, float, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, true>
2774     Иначе
2775       Записывает в gemm_function значение &Eigen::internal::gemm_complex<std::complex<float>, float, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, true>
2777     Ветка препроцессора — #else
2778       Записывает в gemm_function значение &Eigen::internal::gemm_complex<std::complex<float>, float, std::complex<float>, float, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, true>
2780 Вызывает gemm_function(res, blockA, blockB, rows, depth, cols, alpha, strideA, strideB, offsetA, offsetB)
```

<a id="sym-1792519"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2789 · prototype

```
void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const double * blockA,const double * blockB,Index rows,Index depth,Index cols,double alpha,Index strideA=-1,Index strideB=-1,Index offsetA=0,Index offsetB=0)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792520)

<a id="sym-1792520"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2796 · function

```
void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const double * blockA,const double * blockB,Index rows,Index depth,Index cols,double alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 2796–2818

```
2800 Объявляет — const Index accRows = quad_traits<double>::rows;
2801 Объявляет — const Index accCols = quad_traits<double>::size;
2802 Объявляет — void (*gemm_function)(const DataMapper&, const double*, const double*, Index, Index, Index, double, Index, Index, Index, Index);
2804 Ветка препроцессора — #ifdef EIGEN_ALTIVEC_MMA_ONLY
2806   Записывает в gemm_function значение &Eigen::internal::gemmMMA<double, Index, Packet, RhsPacket, DataMapper, accRows, accCols>
2807   Ветка препроцессора — #elif defined(ALTIVEC_MMA_SUPPORT) && !defined(EIGEN_ALTIVEC_DISABLE_MMA)
2808     Если (__builtin_cpu_supports ("arch_3_1") && __builtin_cpu_supports ("mma"))
2809       Записывает в gemm_function значение &Eigen::internal::gemmMMA<double, Index, Packet, RhsPacket, DataMapper, accRows, accCols>
2811     Иначе
2812       Записывает в gemm_function значение &Eigen::internal::gemm<double, Index, Packet, RhsPacket, DataMapper, accRows, accCols>
2814     Ветка препроцессора — #else
2815       Записывает в gemm_function значение &Eigen::internal::gemm<double, Index, Packet, RhsPacket, DataMapper, accRows, accCols>
2817 Вызывает gemm_function(res, blockA, blockB, rows, depth, cols, alpha, strideA, strideB, offsetA, offsetB)
```

<a id="sym-1792521"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2827 · prototype

```
void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const std::complex<double> * blockA,const std::complex<double> * blockB,Index rows,Index depth,Index cols,std::complex<double> alpha,Index strideA=-1,Index strideB=-1,Index offsetA=0,Index offsetB=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792522"></a>

## Eigen::internal::gebp_kernel::complex::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2834 · function

```
void Eigen::internal::gebp_kernel::complex::complex::operator ()(const DataMapper & res,const std::complex<double> * blockA,const std::complex<double> * blockB,Index rows,Index depth,Index cols,std::complex<double> alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 2834–2856

```
2838 Объявляет — const Index accRows = quad_traits<double>::rows;
2839 Объявляет — const Index accCols = quad_traits<double>::size;
2840 Объявляет — void (*gemm_function)(const DataMapper&, const std::complex<double>*, const std::complex<double>*, Index, Index, Index, std::complex<double>, Index, Index, Index, Index);
2842 Ветка препроцессора — #ifdef EIGEN_ALTIVEC_MMA_ONLY
2844   Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<std::complex<double>, std::complex<double>, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, false>
2845   Ветка препроцессора — #elif defined(ALTIVEC_MMA_SUPPORT) && !defined(EIGEN_ALTIVEC_DISABLE_MMA)
2846     Если (__builtin_cpu_supports ("arch_3_1") && __builtin_cpu_supports ("mma"))
2847       Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<std::complex<double>, std::complex<double>, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, false>
2849     Иначе
2850       Записывает в gemm_function значение &Eigen::internal::gemm_complex<std::complex<double>, std::complex<double>, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, false>
2852     Ветка препроцессора — #else
2853       Записывает в gemm_function значение &Eigen::internal::gemm_complex<std::complex<double>, std::complex<double>, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, false>
2855 Вызывает gemm_function(res, blockA, blockB, rows, depth, cols, alpha, strideA, strideB, offsetA, offsetB)
```

<a id="sym-1792523"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2865 · prototype

```
void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const std::complex<double> * blockA,const double * blockB,Index rows,Index depth,Index cols,std::complex<double> alpha,Index strideA=-1,Index strideB=-1,Index offsetA=0,Index offsetB=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792524"></a>

## Eigen::internal::gebp_kernel::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2872 · function

```
void Eigen::internal::gebp_kernel::complex::operator ()(const DataMapper & res,const std::complex<double> * blockA,const double * blockB,Index rows,Index depth,Index cols,std::complex<double> alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 2872–2894

```
2876 Объявляет — const Index accRows = quad_traits<double>::rows;
2877 Объявляет — const Index accCols = quad_traits<double>::size;
2878 Объявляет — void (*gemm_function)(const DataMapper&, const std::complex<double>*, const double*, Index, Index, Index, std::complex<double>, Index, Index, Index, Index);
2880 Ветка препроцессора — #ifdef EIGEN_ALTIVEC_MMA_ONLY
2882   Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<std::complex<double>, double, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, true>
2883   Ветка препроцессора — #elif defined(ALTIVEC_MMA_SUPPORT) && !defined(EIGEN_ALTIVEC_DISABLE_MMA)
2884     Если (__builtin_cpu_supports ("arch_3_1") && __builtin_cpu_supports ("mma"))
2885       Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<std::complex<double>, double, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, true>
2887     Иначе
2888       Записывает в gemm_function значение &Eigen::internal::gemm_complex<std::complex<double>, double, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, true>
2890     Ветка препроцессора — #else
2891       Записывает в gemm_function значение &Eigen::internal::gemm_complex<std::complex<double>, double, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, false, true>
2893 Вызывает gemm_function(res, blockA, blockB, rows, depth, cols, alpha, strideA, strideB, offsetA, offsetB)
```

<a id="sym-1792525"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2903 · prototype

```
void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const double * blockA,const std::complex<double> * blockB,Index rows,Index depth,Index cols,std::complex<double> alpha,Index strideA=-1,Index strideB=-1,Index offsetA=0,Index offsetB=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1792526"></a>

## Eigen::internal::gebp_kernel::complex::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProduct.h, строка 2910 · function

```
void Eigen::internal::gebp_kernel::complex::operator ()(const DataMapper & res,const double * blockA,const std::complex<double> * blockB,Index rows,Index depth,Index cols,std::complex<double> alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 2910–2932

```
2914 Объявляет — const Index accRows = quad_traits<double>::rows;
2915 Объявляет — const Index accCols = quad_traits<double>::size;
2916 Объявляет — void (*gemm_function)(const DataMapper&, const double*, const std::complex<double>*, Index, Index, Index, std::complex<double>, Index, Index, Index, Index);
2918 Ветка препроцессора — #ifdef EIGEN_ALTIVEC_MMA_ONLY
2920   Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<double, std::complex<double>, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, true, false>
2921   Ветка препроцессора — #elif defined(ALTIVEC_MMA_SUPPORT) && !defined(EIGEN_ALTIVEC_DISABLE_MMA)
2922     Если (__builtin_cpu_supports ("arch_3_1") && __builtin_cpu_supports ("mma"))
2923       Записывает в gemm_function значение &Eigen::internal::gemm_complexMMA<double, std::complex<double>, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, true, false>
2925     Иначе
2926       Записывает в gemm_function значение &Eigen::internal::gemm_complex<double, std::complex<double>, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, true, false>
2928     Ветка препроцессора — #else
2929       Записывает в gemm_function значение &Eigen::internal::gemm_complex<double, std::complex<double>, std::complex<double>, double, Index, Packet, Packetc, RhsPacket, DataMapper, accRows, accCols, ConjugateLhs, ConjugateRhs, true, false>
2931 Вызывает gemm_function(res, blockA, blockB, rows, depth, cols, alpha, strideA, strideB, offsetA, offsetB)
```

<a id="sym-1792527"></a>

## Eigen::internal::gemm_extra_col

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 13 · prototype

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_extra_col(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index row,Index col,Index remaining_rows,Index remaining_cols,const Packet & pAlpha)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792464)

<a id="sym-1792528"></a>

## Eigen::internal::gemm_extra_row

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 27 · prototype

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_extra_row(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index row,Index col,Index rows,Index cols,Index remaining_rows,const Packet & pAlpha,const Packet & pMask)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792466)

<a id="sym-1792529"></a>

## Eigen::internal::gemm_unrolled_col

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 43 · prototype

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_unrolled_col(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index & row,Index rows,Index col,Index remaining_cols,const Packet & pAlpha)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792469)

<a id="sym-1792530"></a>

## Eigen::internal::bmask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 57 · prototype

```
EIGEN_ALWAYS_INLINE Packet Eigen::internal::bmask(const int remaining_rows)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792458)

<a id="sym-1792531"></a>

## Eigen::internal::gemm_complex_extra_col

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 60 · prototype

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_complex_extra_col(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index strideB,Index row,Index col,Index remaining_rows,Index remaining_cols,const Packet & pAlphaReal,const Packet & pAlphaImag)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792472)

<a id="sym-1792532"></a>

## Eigen::internal::gemm_complex_extra_row

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 76 · prototype

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_complex_extra_row(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index strideB,Index row,Index col,Index rows,Index cols,Index remaining_rows,const Packet & pAlphaReal,const Packet & pAlphaImag,const Packet & pMask)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792474)

<a id="sym-1792533"></a>

## Eigen::internal::gemm_complex_unrolled_col

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 94 · prototype

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_complex_unrolled_col(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index strideB,Index & row,Index rows,Index col,Index remaining_cols,const Packet & pAlphaReal,const Packet & pAlphaImag)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792477)

<a id="sym-1792534"></a>

## Eigen::internal::ploadLhs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 110 · prototype

```
EIGEN_ALWAYS_INLINE Packet Eigen::internal::ploadLhs(const Scalar * lhs)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792445)

<a id="sym-1792535"></a>

## Eigen::internal::bload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 113 · prototype

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bload(PacketBlock<Packet,4> & acc,const DataMapper & res,Index row,Index col)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792455)

<a id="sym-1792536"></a>

## Eigen::internal::bload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 116 · prototype

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bload(PacketBlock<Packet,8> & acc,const DataMapper & res,Index row,Index col)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792456)

<a id="sym-1792537"></a>

## Eigen::internal::bscale

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 119 · prototype

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bscale(PacketBlock<Packet,4> & acc,PacketBlock<Packet,4> & accZ,const Packet & pAlpha)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792448)

<a id="sym-1792538"></a>

## Eigen::internal::bscalec

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 122 · prototype

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bscalec(PacketBlock<Packet,N> & aReal,PacketBlock<Packet,N> & aImag,const Packet & bReal,const Packet & bImag,PacketBlock<Packet,N> & cReal,PacketBlock<Packet,N> & cImag)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792452)

<a id="sym-1792539"></a>

## Eigen::internal::bcouple_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 144 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bcouple_common(PacketBlock<Packet,4> & taccReal,PacketBlock<Packet,4> & taccImag,PacketBlock<Packetc,4> & acc1,PacketBlock<Packetc,4> & acc2)
```

AST · строки 144–155

```
146 Записывает в acc1.packet[0].v значение vec_perm(taccReal.packet[0], taccImag.packet[0], p16uc_SETCOMPLEX32_FIRST)
147 Записывает в acc1.packet[1].v значение vec_perm(taccReal.packet[1], taccImag.packet[1], p16uc_SETCOMPLEX32_FIRST)
148 Записывает в acc1.packet[2].v значение vec_perm(taccReal.packet[2], taccImag.packet[2], p16uc_SETCOMPLEX32_FIRST)
149 Записывает в acc1.packet[3].v значение vec_perm(taccReal.packet[3], taccImag.packet[3], p16uc_SETCOMPLEX32_FIRST)
151 Записывает в acc2.packet[0].v значение vec_perm(taccReal.packet[0], taccImag.packet[0], p16uc_SETCOMPLEX32_SECOND)
152 Записывает в acc2.packet[1].v значение vec_perm(taccReal.packet[1], taccImag.packet[1], p16uc_SETCOMPLEX32_SECOND)
153 Записывает в acc2.packet[2].v значение vec_perm(taccReal.packet[2], taccImag.packet[2], p16uc_SETCOMPLEX32_SECOND)
154 Записывает в acc2.packet[3].v значение vec_perm(taccReal.packet[3], taccImag.packet[3], p16uc_SETCOMPLEX32_SECOND)
```

<a id="sym-1792540"></a>

## Eigen::internal::bcouple

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 158 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bcouple(PacketBlock<Packet,4> & taccReal,PacketBlock<Packet,4> & taccImag,PacketBlock<Packetc,8> & tRes,PacketBlock<Packetc,4> & acc1,PacketBlock<Packetc,4> & acc2)
```

AST · строки 158–171

```
160 Вызывает bcouple_common<Packet, Packetc>(taccReal, taccImag, acc1, acc2)
162 Записывает в acc1.packet[0] значение padd<Packetc>(tRes.packet[0], acc1.packet[0])
163 Записывает в acc1.packet[1] значение padd<Packetc>(tRes.packet[1], acc1.packet[1])
164 Записывает в acc1.packet[2] значение padd<Packetc>(tRes.packet[2], acc1.packet[2])
165 Записывает в acc1.packet[3] значение padd<Packetc>(tRes.packet[3], acc1.packet[3])
167 Записывает в acc2.packet[0] значение padd<Packetc>(tRes.packet[4], acc2.packet[0])
168 Записывает в acc2.packet[1] значение padd<Packetc>(tRes.packet[5], acc2.packet[1])
169 Записывает в acc2.packet[2] значение padd<Packetc>(tRes.packet[6], acc2.packet[2])
170 Записывает в acc2.packet[3] значение padd<Packetc>(tRes.packet[7], acc2.packet[3])
```

<a id="sym-1792541"></a>

## Eigen::internal::bcouple_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 174 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bcouple_common(PacketBlock<Packet,1> & taccReal,PacketBlock<Packet,1> & taccImag,PacketBlock<Packetc,1> & acc1,PacketBlock<Packetc,1> & acc2)
```

AST · строки 174–179

```
176 Записывает в acc1.packet[0].v значение vec_perm(taccReal.packet[0], taccImag.packet[0], p16uc_SETCOMPLEX32_FIRST)
178 Записывает в acc2.packet[0].v значение vec_perm(taccReal.packet[0], taccImag.packet[0], p16uc_SETCOMPLEX32_SECOND)
```

<a id="sym-1792542"></a>

## Eigen::internal::bcouple

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 182 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bcouple(PacketBlock<Packet,1> & taccReal,PacketBlock<Packet,1> & taccImag,PacketBlock<Packetc,2> & tRes,PacketBlock<Packetc,1> & acc1,PacketBlock<Packetc,1> & acc2)
```

AST · строки 182–189

```
184 Вызывает bcouple_common<Packet, Packetc>(taccReal, taccImag, acc1, acc2)
186 Записывает в acc1.packet[0] значение padd<Packetc>(tRes.packet[0], acc1.packet[0])
188 Записывает в acc2.packet[0] значение padd<Packetc>(tRes.packet[1], acc2.packet[0])
```

<a id="sym-1792543"></a>

## Eigen::internal::bcouple_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 192 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bcouple_common(PacketBlock<Packet2d,4> & taccReal,PacketBlock<Packet2d,4> & taccImag,PacketBlock<Packet1cd,4> & acc1,PacketBlock<Packet1cd,4> & acc2)
```

AST · строки 192–203

```
194 Записывает в acc1.packet[0].v значение vec_perm(taccReal.packet[0], taccImag.packet[0], p16uc_SETCOMPLEX64_FIRST)
195 Записывает в acc1.packet[1].v значение vec_perm(taccReal.packet[1], taccImag.packet[1], p16uc_SETCOMPLEX64_FIRST)
196 Записывает в acc1.packet[2].v значение vec_perm(taccReal.packet[2], taccImag.packet[2], p16uc_SETCOMPLEX64_FIRST)
197 Записывает в acc1.packet[3].v значение vec_perm(taccReal.packet[3], taccImag.packet[3], p16uc_SETCOMPLEX64_FIRST)
199 Записывает в acc2.packet[0].v значение vec_perm(taccReal.packet[0], taccImag.packet[0], p16uc_SETCOMPLEX64_SECOND)
200 Записывает в acc2.packet[1].v значение vec_perm(taccReal.packet[1], taccImag.packet[1], p16uc_SETCOMPLEX64_SECOND)
201 Записывает в acc2.packet[2].v значение vec_perm(taccReal.packet[2], taccImag.packet[2], p16uc_SETCOMPLEX64_SECOND)
202 Записывает в acc2.packet[3].v значение vec_perm(taccReal.packet[3], taccImag.packet[3], p16uc_SETCOMPLEX64_SECOND)
```

<a id="sym-1792544"></a>

## Eigen::internal::bcouple_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 206 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bcouple_common(PacketBlock<Packet2d,1> & taccReal,PacketBlock<Packet2d,1> & taccImag,PacketBlock<Packet1cd,1> & acc1,PacketBlock<Packet1cd,1> & acc2)
```

AST · строки 206–211

```
208 Записывает в acc1.packet[0].v значение vec_perm(taccReal.packet[0], taccImag.packet[0], p16uc_SETCOMPLEX64_FIRST)
210 Записывает в acc2.packet[0].v значение vec_perm(taccReal.packet[0], taccImag.packet[0], p16uc_SETCOMPLEX64_SECOND)
```

<a id="sym-1792545"></a>

## Eigen::internal::ploadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductCommon.h, строка 215 · function

```
EIGEN_ALWAYS_INLINE Packet Eigen::internal::ploadRhs(const Scalar * rhs)
```

AST · строки 215–218

```
217 Возвращает ploadu<Packet>(rhs)
```

<a id="sym-1792546"></a>

## Eigen::internal::bsetzeroMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 27 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::bsetzeroMMA(__vector_quad * acc)
```

Передаёт управление __builtin_mma_xxsetaccz с аргументами acc. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает __builtin_mma_xxsetaccz(acc)
```

<a id="sym-1792547"></a>

## Eigen::internal::storeAccumulator

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 33 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::storeAccumulator(Index i,Index j,const DataMapper & data,const Packet & alpha,__vector_quad * acc)
```

AST · строки 33–44

```
35 Объявляет — PacketBlock<Packet, 4> result;
36 Вызывает __builtin_mma_disassemble_acc(&result.packet, acc)
38 Объявляет — PacketBlock<Packet, 4> tRes;
39 Вызывает bload<DataMapper, Packet, Index, accCols, 0, ColMajor>(tRes, data, i, j)
41 Вызывает bscale<Packet>(tRes, result, alpha)
43 Вызывает data.template storePacketBlock<Packet, 4>(i, j, tRes)
```

<a id="sym-1792548"></a>

## Eigen::internal::storeComplexAccumulator

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 47 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::storeComplexAccumulator(Index i,Index j,const DataMapper & data,const Packet & alphaReal,const Packet & alphaImag,__vector_quad * accReal,__vector_quad * accImag)
```

AST · строки 47–64

```
49 Объявляет — PacketBlock<Packet, 4> resultReal, resultImag;
50 Вызывает __builtin_mma_disassemble_acc(&resultReal.packet, accReal)
51 Вызывает __builtin_mma_disassemble_acc(&resultImag.packet, accImag)
53 Объявляет — PacketBlock<Packetc, 8> tRes;
54 Вызывает bload<DataMapper, Packetc, Index, accColsC, N, ColMajor>(tRes, data, i, j)
56 Объявляет — PacketBlock<Packet,4> taccReal, taccImag;
57 Вызывает bscalec<Packet,4>(resultReal, resultImag, alphaReal, alphaImag, taccReal, taccImag)
59 Объявляет — PacketBlock<Packetc, 4> acc1, acc2;
60 Вызывает bcouple<Packet, Packetc>(taccReal, taccImag, tRes, acc1, acc2)
62 Вызывает data.template storePacketBlock<Packetc, 4>(i + N*accColsC, j, acc1)
63 Вызывает data.template storePacketBlock<Packetc, 4>(i + (N+1)*accColsC, j, acc2)
```

<a id="sym-1792549"></a>

## Eigen::internal::pgerMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 68 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pgerMMA(__vector_quad * acc,const RhsPacket & a,const LhsPacket & b)
```

AST с фрагментами · строки 68–76

```
70 Если (NegativeAccumulate)
72   Вызывает __builtin_mma_xvf32gernp(acc, (__vector unsigned char)a, (__vector unsigned char)b)
73 Иначе
74   Вызывает __builtin_mma_xvf32gerpp(acc, (__vector unsigned char)a, (__vector unsigned char)b)
```

<a id="sym-1792550"></a>

## Eigen::internal::pgerMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 79 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pgerMMA(__vector_quad * acc,const PacketBlock<Packet2d,2> & a,const Packet2d & b)
```

AST с фрагментами · строки 79–88

```
81 Объявляет — __vector_pair* a0 = (__vector_pair *)(&a.packet[0]);
82 Если (NegativeAccumulate)
84   Вызывает __builtin_mma_xvf64gernp(acc, *a0, (__vector unsigned char)b)
85 Иначе
86   Вызывает __builtin_mma_xvf64gerpp(acc, *a0, (__vector unsigned char)b)
```

<a id="sym-1792551"></a>

## Eigen::internal::pgerMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 91 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pgerMMA(__vector_quad * acc,const __vector_pair & a,const Packet2d & b)
```

AST с фрагментами · строки 91–99

```
93 Если (NegativeAccumulate)
95   Вызывает __builtin_mma_xvf64gernp(acc, (__vector_pair)a, (__vector unsigned char)b)
96 Иначе
97   Вызывает __builtin_mma_xvf64gerpp(acc, (__vector_pair)a, (__vector unsigned char)b)
```

<a id="sym-1792552"></a>

## Eigen::internal::pgerMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 102 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pgerMMA(__vector_quad *,const __vector_pair &,const Packet4f &)
```

AST · строки 102–105

```
103 Пустое тело функции.
```

<a id="sym-1792553"></a>

## Eigen::internal::pgercMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 108 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::pgercMMA(__vector_quad * accReal,__vector_quad * accImag,const Packet & lhsV,const Packet & lhsVi,const RhsPacket & rhsV,const RhsPacket & rhsVi)
```

AST · строки 108–122

```
110 Вызывает pgerMMA<Packet, RhsPacket, false>(accReal, rhsV, lhsV)
111 Если (LhsIsReal)
112   Вызывает pgerMMA<Packet, RhsPacket, ConjugateRhs>(accImag, rhsVi, lhsV)
113 Иначе
114   Если (!RhsIsReal)
115     Вызывает pgerMMA<Packet, RhsPacket, ConjugateLhs == ConjugateRhs>(accReal, rhsVi, lhsVi)
116     Вызывает pgerMMA<Packet, RhsPacket, ConjugateRhs>(accImag, rhsVi, lhsV)
117   Иначе
118     Вызывает EIGEN_UNUSED_VARIABLE(rhsVi)
120   Вызывает pgerMMA<Packet, RhsPacket, ConjugateLhs>(accImag, rhsV, lhsVi)
```

<a id="sym-1792554"></a>

## Eigen::internal::ploadRhsMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 126 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::ploadRhsMMA(const Scalar * rhs,Packet & rhsV)
```

AST · строки 126–129

```
128 Записывает в rhsV значение ploadRhs<Scalar, Packet>((const Scalar*)(rhs))
```

<a id="sym-1792555"></a>

## Eigen::internal::ploadRhsMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 132 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::ploadRhsMMA(const double * rhs,PacketBlock<Packet2d,2> & rhsV)
```

AST · строки 132–136

```
134 Записывает в rhsV.packet[0] значение ploadRhs<double, Packet2d>((const double *)((Packet2d *)rhs ))
135 Записывает в rhsV.packet[1] значение ploadRhs<double, Packet2d>((const double *)(((Packet2d *)rhs) + 1))
```

<a id="sym-1792556"></a>

## Eigen::internal::ploadRhsMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 139 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::ploadRhsMMA(const double * rhs,__vector_pair & rhsV)
```

AST с фрагментами · строки 139–148

```
141 Ветка препроцессора — #if EIGEN_COMP_LLVM
142   Вызывает __builtin_vsx_assemble_pair(&rhsV, (__vector unsigned char)(ploadRhs<double, Packet2d>((const double *)(((Packet2d *)rhs) + 1))), (__vector unsigned char)(ploadRhs<double, Packet2d>((const double *)((Packet2d *)rhs ))))
145   Ветка препроцессора — #else
146     Операция — __asm__ ("lxvp %x0,%1" : "=wa" (rhsV) : "Y" (*rhs))
```

<a id="sym-1792557"></a>

## Eigen::internal::ploadRhsMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 151 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::ploadRhsMMA(const float *,__vector_pair &)
```

AST · строки 151–154

```
152 Пустое тело функции.
```

<a id="sym-1792558"></a>

## Eigen::internal::gemm_unrolled_MMA_iteration

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 247 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_unrolled_MMA_iteration(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index & row,Index col,const Packet & pAlpha)
```

AST с фрагментами · строки 247–279

```
258 Объявляет — const Scalar* rhs_ptr = rhs_base;
259 Объявляет — const Scalar* lhs_ptr0 = NULL, * lhs_ptr1 = NULL, * lhs_ptr2 = NULL, * lhs_ptr3 = NULL, * lhs_ptr4 = NULL, * lhs_ptr5 = NULL, * lhs_ptr6 = NULL, * lhs_ptr7 = NULL;
260 Объявляет — __vector_quad accZero0, accZero1, accZero2, accZero3, accZero4, accZero5, accZero6, accZero7;
262 Объявляет — MICRO_MMA_SRC_PTR MICRO_MMA_DST_PTR Index k = 0;
266 Цикл — for(; k + PEEL_MMA <= depth; k+= PEEL_MMA)
268   Вызывает EIGEN_POWER_PREFETCH(rhs_ptr)
269   Объявляет — MICRO_MMA_PREFETCH MICRO_MMA_ONE_PEEL
272 Цикл — for(; k < depth; k++)
274   Операция — MICRO_MMA_ONE
276 Объявляет — MICRO_MMA_STORE row += unroll_factor*accCols;
```

<a id="sym-1792559"></a>

## Eigen::internal::gemmMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 282 · function

```
void Eigen::internal::gemmMMA(const DataMapper & res,const Scalar * blockA,const Scalar * blockB,Index rows,Index depth,Index cols,Scalar alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 282–369

```
284 Объявляет — const Index remaining_rows = rows % accCols;
285 Объявляет — const Index remaining_cols = cols % accRows;
287 Если ( strideA == -1 )
287   Записывает в strideA значение depth
288 Если ( strideB == -1 )
288   Записывает в strideB значение depth
290 Объявляет — const Packet pAlpha = pset1<Packet>(alpha);
291 Объявляет — const Packet pMask = bmask<Packet>((const int)(remaining_rows));
293 Объявляет — Index col = 0;
294 Цикл — for(; col + accRows <= cols; col += accRows)
296   Объявляет — const Scalar* rhs_base = blockB + col*strideB + accRows*offsetB;
297   Объявляет — const Scalar* lhs_base = blockA;
299   Объявляет — Index row = 0;
300   Операция — #define MAX_MMA_UNROLL 7
301   Цикл с условием — while(row + MAX_MMA_UNROLL*accCols <= rows)
302     Вызывает gemm_unrolled_MMA_iteration<MAX_MMA_UNROLL, Scalar, Packet, RhsPacket, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
304   Выбор ветви — switch( (rows-row)/accCols )
305     Ветка препроцессора — #if MAX_MMA_UNROLL > 7
306       Ветка 7
307         Вызывает gemm_unrolled_MMA_iteration<7, Scalar, Packet, RhsPacket, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
308         Выходит из ближайшего цикла или switch — break;
310     Ветка препроцессора — #if MAX_MMA_UNROLL > 6
311       Ветка 6
312         Вызывает gemm_unrolled_MMA_iteration<6, Scalar, Packet, RhsPacket, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
313         Выходит из ближайшего цикла или switch — break;
315     Ветка препроцессора — #if MAX_MMA_UNROLL > 5
316       Ветка 5
317         Вызывает gemm_unrolled_MMA_iteration<5, Scalar, Packet, RhsPacket, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
318         Выходит из ближайшего цикла или switch — break;
320     Ветка препроцессора — #if MAX_MMA_UNROLL > 4
321       Ветка 4
322         Вызывает gemm_unrolled_MMA_iteration<4, Scalar, Packet, RhsPacket, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
323         Выходит из ближайшего цикла или switch — break;
325     Ветка препроцессора — #if MAX_MMA_UNROLL > 3
326       Ветка 3
327         Вызывает gemm_unrolled_MMA_iteration<3, Scalar, Packet, RhsPacket, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
328         Выходит из ближайшего цикла или switch — break;
330     Ветка препроцессора — #if MAX_MMA_UNROLL > 2
331       Ветка 2
332         Вызывает gemm_unrolled_MMA_iteration<2, Scalar, Packet, RhsPacket, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
333         Выходит из ближайшего цикла или switch — break;
335     Ветка препроцессора — #if MAX_MMA_UNROLL > 1
336       Ветка 1
337         Вызывает gemm_unrolled_MMA_iteration<1, Scalar, Packet, RhsPacket, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, pAlpha)
338         Выходит из ближайшего цикла или switch — break;
340     Ветка default
341       Выходит из ближайшего цикла или switch — break;
343   Операция — #undef MAX_MMA_UNROLL
345   Если (remaining_rows > 0)
347     Вызывает gemm_extra_row<Scalar, Packet, DataMapper, Index, accRows, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, rows, cols, remaining_rows, pAlpha, pMask)
351 Если (remaining_cols > 0)
353   Объявляет — const Scalar* rhs_base = blockB + col*strideB + remaining_cols*offsetB;
354   Объявляет — const Scalar* lhs_base = blockA;
356   Цикл — for(; col < cols; col++)
358     Объявляет — Index row = 0;
360     Вызывает gemm_unrolled_col<Scalar, Packet, DataMapper, Index, accCols>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, rows, col, remaining_cols, pAlpha)
362     Если (remaining_rows > 0)
364       Вызывает gemm_extra_col<Scalar, Packet, DataMapper, Index, accRows>(res, lhs_base, rhs_base, depth, strideA, offsetA, row, col, remaining_rows, remaining_cols, pAlpha)
366     Операция — rhs_base++
```

<a id="sym-1792560"></a>

## Eigen::internal::gemm_complex_unrolled_MMA_iteration

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 493 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gemm_complex_unrolled_MMA_iteration(const DataMapper & res,const Scalar * lhs_base,const Scalar * rhs_base,Index depth,Index strideA,Index offsetA,Index strideB,Index & row,Index col,const Packet & pAlphaReal,const Packet & pAlphaImag)
```

AST с фрагментами · строки 493–538

```
506 Объявляет — const Scalar* rhs_ptr_real = rhs_base;
507 Объявляет — const Scalar* rhs_ptr_imag;
508 Если (!RhsIsReal)
509   Записывает в rhs_ptr_imag значение rhs_base + accRows*strideB
510 Иначе
511   Вызывает EIGEN_UNUSED_VARIABLE(rhs_ptr_imag)
513 Объявляет — const Scalar* lhs_ptr_real0 = NULL, * lhs_ptr_imag0 = NULL, * lhs_ptr_real1 = NULL, * lhs_ptr_imag1 = NULL;
514 Объявляет — const Scalar* lhs_ptr_real2 = NULL, * lhs_ptr_imag2 = NULL, * lhs_ptr_real3 = NULL, * lhs_ptr_imag3 = NULL;
515 Объявляет — const Scalar* lhs_ptr_real4 = NULL, * lhs_ptr_imag4 = NULL;
516 Объявляет — __vector_quad accReal0, accImag0, accReal1, accImag1, accReal2, accImag2, accReal3, accImag3, accReal4, accImag4;
518 Объявляет — MICRO_COMPLEX_MMA_SRC_PTR MICRO_COMPLEX_MMA_DST_PTR Index k = 0;
522 Цикл — for(; k + PEEL_COMPLEX_MMA <= depth; k+= PEEL_COMPLEX_MMA)
524   Вызывает EIGEN_POWER_PREFETCH(rhs_ptr_real)
525   Если (!RhsIsReal)
526     Вызывает EIGEN_POWER_PREFETCH(rhs_ptr_imag)
528   Объявляет — MICRO_COMPLEX_MMA_PREFETCH MICRO_COMPLEX_MMA_ONE_PEEL
531 Цикл — for(; k < depth; k++)
533   Операция — MICRO_COMPLEX_MMA_ONE
535 Объявляет — MICRO_COMPLEX_MMA_STORE row += unroll_factor*accCols;
```

<a id="sym-1792561"></a>

## Eigen::internal::gemm_complexMMA

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/MatrixProductMMA.h, строка 541 · function

```
void Eigen::internal::gemm_complexMMA(const DataMapper & res,const LhsScalar * blockAc,const RhsScalar * blockBc,Index rows,Index depth,Index cols,Scalarc alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST · строки 541–617

```
543 Объявляет — const Index remaining_rows = rows % accCols;
544 Объявляет — const Index remaining_cols = cols % accRows;
546 Если ( strideA == -1 )
546   Записывает в strideA значение depth
547 Если ( strideB == -1 )
547   Записывает в strideB значение depth
549 Объявляет — const Packet pAlphaReal = pset1<Packet>(alpha.real());
550 Объявляет — const Packet pAlphaImag = pset1<Packet>(alpha.imag());
551 Объявляет — const Packet pMask = bmask<Packet>((const int)(remaining_rows));
553 Объявляет — const Scalar* blockA = (Scalar *) blockAc;
554 Объявляет — const Scalar* blockB = (Scalar *) blockBc;
556 Объявляет — Index col = 0;
557 Цикл — for(; col + accRows <= cols; col += accRows)
559   Объявляет — const Scalar* rhs_base = blockB + advanceCols*col*strideB + accRows*offsetB;
560   Объявляет — const Scalar* lhs_base = blockA;
561   Объявляет — Index row = 0;
563   Операция — #define MAX_COMPLEX_MMA_UNROLL 4
564   Цикл с условием — while(row + MAX_COMPLEX_MMA_UNROLL*accCols <= rows)
565     Вызывает gemm_complex_unrolled_MMA_iteration<MAX_COMPLEX_MMA_UNROLL, Scalar, Packet, Packetc, RhsPacket, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, pAlphaReal, pAlphaImag)
567   Выбор ветви — switch( (rows-row)/accCols )
568     Ветка препроцессора — #if MAX_COMPLEX_MMA_UNROLL > 4
569       Ветка 4
570         Вызывает gemm_complex_unrolled_MMA_iteration<4, Scalar, Packet, Packetc, RhsPacket, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, pAlphaReal, pAlphaImag)
571         Выходит из ближайшего цикла или switch — break;
573     Ветка препроцессора — #if MAX_COMPLEX_MMA_UNROLL > 3
574       Ветка 3
575         Вызывает gemm_complex_unrolled_MMA_iteration<3, Scalar, Packet, Packetc, RhsPacket, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, pAlphaReal, pAlphaImag)
576         Выходит из ближайшего цикла или switch — break;
578     Ветка препроцессора — #if MAX_COMPLEX_MMA_UNROLL > 2
579       Ветка 2
580         Вызывает gemm_complex_unrolled_MMA_iteration<2, Scalar, Packet, Packetc, RhsPacket, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, pAlphaReal, pAlphaImag)
581         Выходит из ближайшего цикла или switch — break;
583     Ветка препроцессора — #if MAX_COMPLEX_MMA_UNROLL > 1
584       Ветка 1
585         Вызывает gemm_complex_unrolled_MMA_iteration<1, Scalar, Packet, Packetc, RhsPacket, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, pAlphaReal, pAlphaImag)
586         Выходит из ближайшего цикла или switch — break;
588     Ветка default
589       Выходит из ближайшего цикла или switch — break;
591   Операция — #undef MAX_COMPLEX_MMA_UNROLL
593   Если (remaining_rows > 0)
595     Вызывает gemm_complex_extra_row<Scalar, Packet, Packetc, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, rows, cols, remaining_rows, pAlphaReal, pAlphaImag, pMask)
599 Если (remaining_cols > 0)
601   Объявляет — const Scalar* rhs_base = blockB + advanceCols*col*strideB + remaining_cols*offsetB;
602   Объявляет — const Scalar* lhs_base = blockA;
604   Цикл — for(; col < cols; col++)
606     Объявляет — Index row = 0;
608     Вызывает gemm_complex_unrolled_col<Scalar, Packet, Packetc, DataMapper, Index, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, rows, col, remaining_cols, pAlphaReal, pAlphaImag)
610     Если (remaining_rows > 0)
612       Вызывает gemm_complex_extra_col<Scalar, Packet, Packetc, DataMapper, Index, accRows, accCols, ConjugateLhs, ConjugateRhs, LhsIsReal, RhsIsReal>(res, lhs_base, rhs_base, depth, strideA, offsetA, strideB, row, col, remaining_rows, remaining_cols, pAlphaReal, pAlphaImag)
614     Операция — rhs_base++
```

<a id="sym-1792562"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 371 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & s,const Packet16c & v)
```

Границы Ctags · строки 371–381

```
373 Объявляет — union { Packet16c v; signed char n[16]; } vt;
377 Записывает в vt.v значение v
378 Цикл — for (int i=0; i< 16; i++)
379   Операция — s << vt.n[i] << ", "
380 Возвращает s
```

<a id="sym-1792563"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 383 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & s,const Packet16uc & v)
```

Границы Ctags · строки 383–393

```
385 Объявляет — union { Packet16uc v; unsigned char n[16]; } vt;
389 Записывает в vt.v значение v
390 Цикл — for (int i=0; i< 16; i++)
391   Операция — s << vt.n[i] << ", "
392 Возвращает s
```

<a id="sym-1792564"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 395 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & s,const Packet4f & v)
```

Границы Ctags · строки 395–404

```
397 Объявляет — union { Packet4f v; float n[4]; } vt;
401 Записывает в vt.v значение v
402 Операция — s << vt.n[0] << ", " << vt.n[1] << ", " << vt.n[2] << ", " << vt.n[3]
403 Возвращает s
```

<a id="sym-1792565"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 406 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & s,const Packet4i & v)
```

Границы Ctags · строки 406–415

```
408 Объявляет — union { Packet4i v; int n[4]; } vt;
412 Записывает в vt.v значение v
413 Операция — s << vt.n[0] << ", " << vt.n[1] << ", " << vt.n[2] << ", " << vt.n[3]
414 Возвращает s
```

<a id="sym-1792566"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 417 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & s,const Packet4ui & v)
```

Границы Ctags · строки 417–426

```
419 Объявляет — union { Packet4ui v; unsigned int n[4]; } vt;
423 Записывает в vt.v значение v
424 Операция — s << vt.n[0] << ", " << vt.n[1] << ", " << vt.n[2] << ", " << vt.n[3]
425 Возвращает s
```

<a id="sym-1792567"></a>

## Eigen::internal::pload_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 429 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::pload_common(const __UNPACK_TYPE__ (Packet)* from)
```

AST с фрагментами · строки 429–440

```
433 Вызывает EIGEN_UNUSED_VARIABLE(from)
434 Операция — EIGEN_DEBUG_ALIGNED_LOAD
435 Ветка препроцессора — #ifdef __VSX__
436   Возвращает vec_xl(0, const_cast<__UNPACK_TYPE__(Packet)*>(from))
437   Ветка препроцессора — #else
438     Возвращает vec_ld(0, from)
```

<a id="sym-1792568"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 443 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pload(const float * from)
```

Границы Ctags · строки 443–446

```
445 Возвращает pload_common<Packet4f>(from)
```

<a id="sym-1792569"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 448 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pload(const int * from)
```

Границы Ctags · строки 448–451

```
450 Возвращает pload_common<Packet4i>(from)
```

<a id="sym-1792570"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 453 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pload(const short int * from)
```

Границы Ctags · строки 453–456

```
455 Возвращает pload_common<Packet8s>(from)
```

<a id="sym-1792571"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 458 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pload(const unsigned short int * from)
```

Границы Ctags · строки 458–461

```
460 Возвращает pload_common<Packet8us>(from)
```

<a id="sym-1792572"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 463 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pload(const signed char * from)
```

Границы Ctags · строки 463–466

```
465 Возвращает pload_common<Packet16c>(from)
```

<a id="sym-1792573"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 468 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pload(const unsigned char * from)
```

Границы Ctags · строки 468–471

```
470 Возвращает pload_common<Packet16uc>(from)
```

<a id="sym-1792574"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 473 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pload(const bfloat16 * from)
```

Границы Ctags · строки 473–476

```
475 Возвращает pload_common<Packet8us>(reinterpret_cast<const unsigned short int*>(from))
```

<a id="sym-1792575"></a>

## Eigen::internal::pstore_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 479 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore_common(__UNPACK_TYPE__ (Packet)* to,const Packet & from)
```

Границы Ctags с фрагментами · строки 479–489

```
482 Вызывает EIGEN_UNUSED_VARIABLE(to)
483 Операция — EIGEN_DEBUG_ALIGNED_STORE
484 Ветка препроцессора — #ifdef __VSX__
485   Вызывает vec_xst(from, 0, to)
486   Ветка препроцессора — #else
487     Вызывает vec_st(from, 0, to)
```

<a id="sym-1792576"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 491 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(float * to,const Packet4f & from)
```

AST · строки 491–494

```
493 Вызывает pstore_common<Packet4f>(to, from)
```

<a id="sym-1792577"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 496 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int * to,const Packet4i & from)
```

AST · строки 496–499

```
498 Вызывает pstore_common<Packet4i>(to, from)
```

<a id="sym-1792578"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 501 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(short int * to,const Packet8s & from)
```

AST · строки 501–504

```
503 Вызывает pstore_common<Packet8s>(to, from)
```

<a id="sym-1792579"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 506 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(unsigned short int * to,const Packet8us & from)
```

AST · строки 506–509

```
508 Вызывает pstore_common<Packet8us>(to, from)
```

<a id="sym-1792580"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 511 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(bfloat16 * to,const Packet8bf & from)
```

AST · строки 511–514

```
513 Вызывает pstore_common<Packet8us>(reinterpret_cast<unsigned short int*>(to), from)
```

<a id="sym-1792581"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 516 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(signed char * to,const Packet16c & from)
```

AST · строки 516–519

```
518 Вызывает pstore_common<Packet16c>(to, from)
```

<a id="sym-1792582"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 521 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(unsigned char * to,const Packet16uc & from)
```

AST · строки 521–524

```
523 Вызывает pstore_common<Packet16uc>(to, from)
```

<a id="sym-1792583"></a>

## Eigen::internal::pset1_size4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 527 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::pset1_size4(const __UNPACK_TYPE__ (Packet)& from)
```

AST · строки 527–531

```
529 Объявляет — Packet v = {from, from, from, from};
530 Возвращает v
```

<a id="sym-1792584"></a>

## Eigen::internal::pset1_size8

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 534 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::pset1_size8(const __UNPACK_TYPE__ (Packet)& from)
```

AST · строки 534–538

```
536 Объявляет — Packet v = {from, from, from, from, from, from, from, from};
537 Возвращает v
```

<a id="sym-1792585"></a>

## Eigen::internal::pset1_size16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 541 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::pset1_size16(const __UNPACK_TYPE__ (Packet)& from)
```

AST · строки 541–545

```
543 Объявляет — Packet v = {from, from, from, from, from, from, from, from, from, from, from, from, from, from, from, from};
544 Возвращает v
```

<a id="sym-1792586"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 547 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pset1(const float & from)
```

Границы Ctags · строки 547–549

```
548 Возвращает pset1_size4<Packet4f>(from)
```

<a id="sym-1792587"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 551 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pset1(const int & from)
```

Границы Ctags · строки 551–553

```
552 Возвращает pset1_size4<Packet4i>(from)
```

<a id="sym-1792588"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 555 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pset1(const short int & from)
```

Границы Ctags · строки 555–557

```
556 Возвращает pset1_size8<Packet8s>(from)
```

<a id="sym-1792589"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 559 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pset1(const unsigned short int & from)
```

Границы Ctags · строки 559–561

```
560 Возвращает pset1_size8<Packet8us>(from)
```

<a id="sym-1792590"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 563 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pset1(const signed char & from)
```

Границы Ctags · строки 563–565

```
564 Возвращает pset1_size16<Packet16c>(from)
```

<a id="sym-1792591"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 567 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pset1(const unsigned char & from)
```

Границы Ctags · строки 567–569

```
568 Возвращает pset1_size16<Packet16uc>(from)
```

<a id="sym-1792592"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 571 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pset1frombits(unsigned int from)
```

AST · строки 571–573

```
572 Возвращает reinterpret_cast<Packet4f>(pset1<Packet4i>(from))
```

<a id="sym-1792593"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 575 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pset1(const bfloat16 & from)
```

Границы Ctags · строки 575–577

```
576 Возвращает pset1_size8<Packet8us>(reinterpret_cast<const unsigned short int&>(from))
```

<a id="sym-1792594"></a>

## Eigen::internal::pbroadcast4_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 580 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pbroadcast4_common(const __UNPACK_TYPE__ (Packet)* a,Packet & a0,Packet & a1,Packet & a2,Packet & a3)
```

AST · строки 580–588

```
583 Записывает в a3 значение pload<Packet>(a)
584 Записывает в a0 значение vec_splat(a3, 0)
585 Записывает в a1 значение vec_splat(a3, 1)
586 Записывает в a2 значение vec_splat(a3, 2)
587 Записывает в a3 значение vec_splat(a3, 3)
```

<a id="sym-1792595"></a>

## Eigen::internal::pbroadcast4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 591 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pbroadcast4(const float * a,Packet4f & a0,Packet4f & a1,Packet4f & a2,Packet4f & a3)
```

AST · строки 591–595

```
594 Вызывает pbroadcast4_common<Packet4f>(a, a0, a1, a2, a3)
```

<a id="sym-1792596"></a>

## Eigen::internal::pbroadcast4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 597 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pbroadcast4(const int * a,Packet4i & a0,Packet4i & a1,Packet4i & a2,Packet4i & a3)
```

AST · строки 597–601

```
600 Вызывает pbroadcast4_common<Packet4i>(a, a0, a1, a2, a3)
```

<a id="sym-1792597"></a>

## Eigen::internal::pgather_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 603 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pgather_common(const __UNPACK_TYPE__ (Packet)* from,Index stride)
```

AST с фрагментами · строки 603–611

```
605 Объявляет — EIGEN_ALIGN16 __UNPACK_TYPE__(Packet)
605 Операция — a[4]
606 Записывает в a[0] значение from[0*stride]
607 Записывает в a[1] значение from[1*stride]
608 Записывает в a[2] значение from[2*stride]
609 Записывает в a[3] значение from[3*stride]
610 Возвращает pload<Packet>(a)
```

<a id="sym-1792598"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 613 · function

```
EIGEN_DEVICE_FUNC Packet4f Eigen::internal::pgather(const float * from,Index stride)
```

Границы Ctags · строки 613–616

```
615 Возвращает pgather_common<Packet4f>(from, stride)
```

<a id="sym-1792599"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 618 · function

```
EIGEN_DEVICE_FUNC Packet4i Eigen::internal::pgather(const int * from,Index stride)
```

Границы Ctags · строки 618–621

```
620 Возвращает pgather_common<Packet4i>(from, stride)
```

<a id="sym-1792600"></a>

## Eigen::internal::pgather_size8

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 623 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pgather_size8(const __UNPACK_TYPE__ (Packet)* from,Index stride)
```

AST с фрагментами · строки 623–635

```
625 Объявляет — EIGEN_ALIGN16 __UNPACK_TYPE__(Packet)
625 Операция — a[8]
626 Записывает в a[0] значение from[0*stride]
627 Записывает в a[1] значение from[1*stride]
628 Записывает в a[2] значение from[2*stride]
629 Записывает в a[3] значение from[3*stride]
630 Записывает в a[4] значение from[4*stride]
631 Записывает в a[5] значение from[5*stride]
632 Записывает в a[6] значение from[6*stride]
633 Записывает в a[7] значение from[7*stride]
634 Возвращает pload<Packet>(a)
```

<a id="sym-1792601"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 637 · function

```
EIGEN_DEVICE_FUNC Packet8s Eigen::internal::pgather(const short int * from,Index stride)
```

Границы Ctags · строки 637–640

```
639 Возвращает pgather_size8<Packet8s>(from, stride)
```

<a id="sym-1792602"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 642 · function

```
EIGEN_DEVICE_FUNC Packet8us Eigen::internal::pgather(const unsigned short int * from,Index stride)
```

Границы Ctags · строки 642–645

```
644 Возвращает pgather_size8<Packet8us>(from, stride)
```

<a id="sym-1792603"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 647 · function

```
EIGEN_DEVICE_FUNC Packet8bf Eigen::internal::pgather(const bfloat16 * from,Index stride)
```

Границы Ctags · строки 647–650

```
649 Возвращает pgather_size8<Packet8bf>(from, stride)
```

<a id="sym-1792604"></a>

## Eigen::internal::pgather_size16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 652 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pgather_size16(const __UNPACK_TYPE__ (Packet)* from,Index stride)
```

AST с фрагментами · строки 652–672

```
654 Объявляет — EIGEN_ALIGN16 __UNPACK_TYPE__(Packet)
654 Операция — a[16]
655 Записывает в a[0] значение from[0*stride]
656 Записывает в a[1] значение from[1*stride]
657 Записывает в a[2] значение from[2*stride]
658 Записывает в a[3] значение from[3*stride]
659 Записывает в a[4] значение from[4*stride]
660 Записывает в a[5] значение from[5*stride]
661 Записывает в a[6] значение from[6*stride]
662 Записывает в a[7] значение from[7*stride]
663 Записывает в a[8] значение from[8*stride]
664 Записывает в a[9] значение from[9*stride]
665 Записывает в a[10] значение from[10*stride]
666 Записывает в a[11] значение from[11*stride]
667 Записывает в a[12] значение from[12*stride]
668 Записывает в a[13] значение from[13*stride]
669 Записывает в a[14] значение from[14*stride]
670 Записывает в a[15] значение from[15*stride]
671 Возвращает pload<Packet>(a)
```

<a id="sym-1792605"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 675 · function

```
EIGEN_DEVICE_FUNC Packet16c Eigen::internal::pgather(const signed char * from,Index stride)
```

Границы Ctags · строки 675–678

```
677 Возвращает pgather_size16<Packet16c>(from, stride)
```

<a id="sym-1792606"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 680 · function

```
EIGEN_DEVICE_FUNC Packet16uc Eigen::internal::pgather(const unsigned char * from,Index stride)
```

Границы Ctags · строки 680–683

```
682 Возвращает pgather_size16<Packet16uc>(from, stride)
```

<a id="sym-1792607"></a>

## Eigen::internal::pscatter_size4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 685 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter_size4(__UNPACK_TYPE__ (Packet)* to,const Packet & from,Index stride)
```

Границы Ctags с фрагментами · строки 685–693

```
687 Объявляет — EIGEN_ALIGN16 __UNPACK_TYPE__(Packet)
687 Операция — a[4]
688 Вызывает pstore<__UNPACK_TYPE__(Packet)>(a, from)
689 Записывает в to[0*stride] значение a[0]
690 Записывает в to[1*stride] значение a[1]
691 Записывает в to[2*stride] значение a[2]
692 Записывает в to[3*stride] значение a[3]
```

<a id="sym-1792608"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 695 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(float * to,const Packet4f & from,Index stride)
```

AST · строки 695–698

```
697 Вызывает pscatter_size4<Packet4f>(to, from, stride)
```

<a id="sym-1792609"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 700 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(int * to,const Packet4i & from,Index stride)
```

AST · строки 700–703

```
702 Вызывает pscatter_size4<Packet4i>(to, from, stride)
```

<a id="sym-1792610"></a>

## Eigen::internal::pscatter_size8

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 705 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter_size8(__UNPACK_TYPE__ (Packet)* to,const Packet & from,Index stride)
```

Границы Ctags с фрагментами · строки 705–717

```
707 Объявляет — EIGEN_ALIGN16 __UNPACK_TYPE__(Packet)
707 Операция — a[8]
708 Вызывает pstore<__UNPACK_TYPE__(Packet)>(a, from)
709 Записывает в to[0*stride] значение a[0]
710 Записывает в to[1*stride] значение a[1]
711 Записывает в to[2*stride] значение a[2]
712 Записывает в to[3*stride] значение a[3]
713 Записывает в to[4*stride] значение a[4]
714 Записывает в to[5*stride] значение a[5]
715 Записывает в to[6*stride] значение a[6]
716 Записывает в to[7*stride] значение a[7]
```

<a id="sym-1792611"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 720 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(short int * to,const Packet8s & from,Index stride)
```

AST · строки 720–723

```
722 Вызывает pscatter_size8<Packet8s>(to, from, stride)
```

<a id="sym-1792612"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 725 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(unsigned short int * to,const Packet8us & from,Index stride)
```

AST · строки 725–728

```
727 Вызывает pscatter_size8<Packet8us>(to, from, stride)
```

<a id="sym-1792613"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 730 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(bfloat16 * to,const Packet8bf & from,Index stride)
```

AST · строки 730–733

```
732 Вызывает pscatter_size8<Packet8bf>(to, from, stride)
```

<a id="sym-1792614"></a>

## Eigen::internal::pscatter_size16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 735 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter_size16(__UNPACK_TYPE__ (Packet)* to,const Packet & from,Index stride)
```

Границы Ctags с фрагментами · строки 735–755

```
737 Объявляет — EIGEN_ALIGN16 __UNPACK_TYPE__(Packet)
737 Операция — a[16]
738 Вызывает pstore<__UNPACK_TYPE__(Packet)>(a, from)
739 Записывает в to[0*stride] значение a[0]
740 Записывает в to[1*stride] значение a[1]
741 Записывает в to[2*stride] значение a[2]
742 Записывает в to[3*stride] значение a[3]
743 Записывает в to[4*stride] значение a[4]
744 Записывает в to[5*stride] значение a[5]
745 Записывает в to[6*stride] значение a[6]
746 Записывает в to[7*stride] значение a[7]
747 Записывает в to[8*stride] значение a[8]
748 Записывает в to[9*stride] значение a[9]
749 Записывает в to[10*stride] значение a[10]
750 Записывает в to[11*stride] значение a[11]
751 Записывает в to[12*stride] значение a[12]
752 Записывает в to[13*stride] значение a[13]
753 Записывает в to[14*stride] значение a[14]
754 Записывает в to[15*stride] значение a[15]
```

<a id="sym-1792615"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 757 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(signed char * to,const Packet16c & from,Index stride)
```

AST · строки 757–760

```
759 Вызывает pscatter_size16<Packet16c>(to, from, stride)
```

<a id="sym-1792616"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 762 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(unsigned char * to,const Packet16uc & from,Index stride)
```

AST · строки 762–765

```
764 Вызывает pscatter_size16<Packet16uc>(to, from, stride)
```

<a id="sym-1792617"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 767 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::plset(const float & a)
```

Границы Ctags · строки 767–767

```
767 Возвращает pset1<Packet4f>(a) + p4f_COUNTDOWN
```

<a id="sym-1792618"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 768 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::plset(const int & a)
```

Границы Ctags · строки 768–768

```
768 Возвращает pset1<Packet4i>(a) + p4i_COUNTDOWN
```

<a id="sym-1792619"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 769 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::plset(const short int & a)
```

Границы Ctags · строки 769–769

```
769 Возвращает pset1<Packet8s>(a) + p8s_COUNTDOWN
```

<a id="sym-1792620"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 770 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::plset(const unsigned short int & a)
```

Границы Ctags · строки 770–770

```
770 Возвращает pset1<Packet8us>(a) + p8us_COUNTDOWN
```

<a id="sym-1792621"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 771 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::plset(const signed char & a)
```

Границы Ctags · строки 771–771

```
771 Возвращает pset1<Packet16c>(a) + p16c_COUNTDOWN
```

<a id="sym-1792622"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 772 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::plset(const unsigned char & a)
```

Границы Ctags · строки 772–772

```
772 Возвращает pset1<Packet16uc>(a) + p16uc_COUNTDOWN
```

<a id="sym-1792623"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 774 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::padd(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 774–774

```
774 Возвращает a + b
```

<a id="sym-1792624"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 775 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::padd(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 775–775

```
775 Возвращает a + b
```

<a id="sym-1792625"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 776 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::padd(const Packet4ui & a,const Packet4ui & b)
```

Границы Ctags · строки 776–776

```
776 Возвращает a + b
```

<a id="sym-1792626"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 777 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::padd(const Packet8s & a,const Packet8s & b)
```

Границы Ctags · строки 777–777

```
777 Возвращает a + b
```

<a id="sym-1792627"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 778 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::padd(const Packet8us & a,const Packet8us & b)
```

Границы Ctags · строки 778–778

```
778 Возвращает a + b
```

<a id="sym-1792628"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 779 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::padd(const Packet16c & a,const Packet16c & b)
```

Границы Ctags · строки 779–779

```
779 Возвращает a + b
```

<a id="sym-1792629"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 780 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::padd(const Packet16uc & a,const Packet16uc & b)
```

Границы Ctags · строки 780–780

```
780 Возвращает a + b
```

<a id="sym-1792630"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 782 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::psub(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 782–782

```
782 Возвращает a - b
```

<a id="sym-1792631"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 783 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::psub(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 783–783

```
783 Возвращает a - b
```

<a id="sym-1792632"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 784 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::psub(const Packet8s & a,const Packet8s & b)
```

Границы Ctags · строки 784–784

```
784 Возвращает a - b
```

<a id="sym-1792633"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 785 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::psub(const Packet8us & a,const Packet8us & b)
```

Границы Ctags · строки 785–785

```
785 Возвращает a - b
```

<a id="sym-1792634"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 786 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::psub(const Packet16c & a,const Packet16c & b)
```

Границы Ctags · строки 786–786

```
786 Возвращает a - b
```

<a id="sym-1792635"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 787 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::psub(const Packet16uc & a,const Packet16uc & b)
```

Границы Ctags · строки 787–787

```
787 Возвращает a - b
```

<a id="sym-1792636"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 789 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pnegate(const Packet4f & a)
```

AST · строки 789–789

```
789 Возвращает p4f_ZERO - a
```

<a id="sym-1792637"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 790 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pnegate(const Packet4i & a)
```

AST · строки 790–790

```
790 Возвращает p4i_ZERO - a
```

<a id="sym-1792638"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 792 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pconj(const Packet4f & a)
```

AST · строки 792–792

```
792 Возвращает a
```

<a id="sym-1792639"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 793 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pconj(const Packet4i & a)
```

AST · строки 793–793

```
793 Возвращает a
```

<a id="sym-1792640"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 795 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmul(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vec_madd с аргументами a,b, p4f_MZERO. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 795–795

```
795 Возвращает vec_madd(a,b, p4f_MZERO)
```

<a id="sym-1792641"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 796 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmul(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 796–796

```
796 Возвращает a * b
```

<a id="sym-1792642"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 797 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pmul(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vec_mul с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 797–797

```
797 Возвращает vec_mul(a,b)
```

<a id="sym-1792643"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 798 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pmul(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vec_mul с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 798–798

```
798 Возвращает vec_mul(a,b)
```

<a id="sym-1792644"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 799 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pmul(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vec_mul с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 799–799

```
799 Возвращает vec_mul(a,b)
```

<a id="sym-1792645"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 800 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pmul(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vec_mul с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 800–800

```
800 Возвращает vec_mul(a,b)
```

<a id="sym-1792646"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 803 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pdiv(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 803–819

```
805 Ветка препроцессора — #ifndef __VSX__ // VSX actually provides a div instruction
806   Объявляет — Packet4f t, y_0, y_1;
809   Записывает в y_0 значение vec_re(b)
812   Записывает в t значение vec_nmsub(y_0, b, p4f_ONE)
813   Записывает в y_1 значение vec_madd(y_0, t, y_0)
815   Возвращает vec_madd(a, y_1, p4f_MZERO)
816   Ветка препроцессора — #else
817     Возвращает vec_div(a, b)
```

<a id="sym-1792647"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 821 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pdiv(const Packet4i &,const Packet4i &)
```

Границы Ctags · строки 821–824

```
822 Вызывает eigen_assert(false && "packet integer division are not supported by AltiVec")
823 Возвращает pset1<Packet4i>(0)
```

<a id="sym-1792648"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 827 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmadd(const Packet4f & a,const Packet4f & b,const Packet4f & c)
```

Возвращает результат vec_madd с аргументами a,b,c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–827

```
827 Возвращает vec_madd(a,b,c)
```

<a id="sym-1792649"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 828 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmadd(const Packet4i & a,const Packet4i & b,const Packet4i & c)
```

AST · строки 828–828

```
828 Возвращает a*b + c
```

<a id="sym-1792650"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 829 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pmadd(const Packet8s & a,const Packet8s & b,const Packet8s & c)
```

Возвращает результат vec_madd с аргументами a,b,c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–829

```
829 Возвращает vec_madd(a,b,c)
```

<a id="sym-1792651"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 830 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pmadd(const Packet8us & a,const Packet8us & b,const Packet8us & c)
```

Возвращает результат vec_madd с аргументами a,b,c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–830

```
830 Возвращает vec_madd(a,b,c)
```

<a id="sym-1792652"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 832 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmin(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 832–842

```
834 Ветка препроцессора — #ifdef __VSX__
836   Объявляет — Packet4f ret;
837   Операция — __asm__ ("xvcmpgesp %x0,%x1,%x2\n\txxsel %x0,%x1,%x2,%x0" : "=&wa" (ret) : "wa" (a), "wa" (b))
838   Возвращает ret
839   Ветка препроцессора — #else
840     Возвращает vec_min(a, b)
```

<a id="sym-1792653"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 843 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmin(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vec_min с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 843–843

```
843 Возвращает vec_min(a, b)
```

<a id="sym-1792654"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 844 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pmin(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vec_min с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 844–844

```
844 Возвращает vec_min(a, b)
```

<a id="sym-1792655"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 845 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pmin(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vec_min с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 845–845

```
845 Возвращает vec_min(a, b)
```

<a id="sym-1792656"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 846 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pmin(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vec_min с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 846–846

```
846 Возвращает vec_min(a, b)
```

<a id="sym-1792657"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 847 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pmin(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vec_min с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 847–847

```
847 Возвращает vec_min(a, b)
```

<a id="sym-1792658"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 850 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmax(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 850–860

```
852 Ветка препроцессора — #ifdef __VSX__
854   Объявляет — Packet4f ret;
855   Операция — __asm__ ("xvcmpgtsp %x0,%x2,%x1\n\txxsel %x0,%x1,%x2,%x0" : "=&wa" (ret) : "wa" (a), "wa" (b))
856   Возвращает ret
857   Ветка препроцессора — #else
858     Возвращает vec_max(a, b)
```

<a id="sym-1792659"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 861 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmax(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vec_max с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 861–861

```
861 Возвращает vec_max(a, b)
```

<a id="sym-1792660"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 862 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pmax(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vec_max с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 862–862

```
862 Возвращает vec_max(a, b)
```

<a id="sym-1792661"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 863 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pmax(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vec_max с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 863–863

```
863 Возвращает vec_max(a, b)
```

<a id="sym-1792662"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 864 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pmax(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vec_max с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 864–864

```
864 Возвращает vec_max(a, b)
```

<a id="sym-1792663"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 865 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pmax(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vec_max с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 865–865

```
865 Возвращает vec_max(a, b)
```

<a id="sym-1792664"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 867 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_le(const Packet4f & a,const Packet4f & b)
```

AST · строки 867–867

```
867 Возвращает reinterpret_cast<Packet4f>(vec_cmple(a,b))
```

<a id="sym-1792665"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 868 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_lt(const Packet4f & a,const Packet4f & b)
```

AST · строки 868–868

```
868 Возвращает reinterpret_cast<Packet4f>(vec_cmplt(a,b))
```

<a id="sym-1792666"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 869 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_eq(const Packet4f & a,const Packet4f & b)
```

AST · строки 869–869

```
869 Возвращает reinterpret_cast<Packet4f>(vec_cmpeq(a,b))
```

<a id="sym-1792667"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 870 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_lt_or_nan(const Packet4f & a,const Packet4f & b)
```

AST · строки 870–873

```
871 Объявляет — Packet4f c = reinterpret_cast<Packet4f>(vec_cmpge(a,b));
872 Возвращает vec_nor(c,c)
```

<a id="sym-1792668"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 875 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcmp_le(const Packet4i & a,const Packet4i & b)
```

AST · строки 875–875

```
875 Возвращает reinterpret_cast<Packet4i>(vec_cmple(a,b))
```

<a id="sym-1792669"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 876 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcmp_lt(const Packet4i & a,const Packet4i & b)
```

AST · строки 876–876

```
876 Возвращает reinterpret_cast<Packet4i>(vec_cmplt(a,b))
```

<a id="sym-1792670"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 877 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcmp_eq(const Packet4i & a,const Packet4i & b)
```

AST · строки 877–877

```
877 Возвращает reinterpret_cast<Packet4i>(vec_cmpeq(a,b))
```

<a id="sym-1792671"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 878 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcmp_le(const Packet8s & a,const Packet8s & b)
```

AST · строки 878–878

```
878 Возвращает reinterpret_cast<Packet8s>(vec_cmple(a,b))
```

<a id="sym-1792672"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 879 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcmp_lt(const Packet8s & a,const Packet8s & b)
```

AST · строки 879–879

```
879 Возвращает reinterpret_cast<Packet8s>(vec_cmplt(a,b))
```

<a id="sym-1792673"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 880 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcmp_eq(const Packet8s & a,const Packet8s & b)
```

AST · строки 880–880

```
880 Возвращает reinterpret_cast<Packet8s>(vec_cmpeq(a,b))
```

<a id="sym-1792674"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 881 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcmp_le(const Packet8us & a,const Packet8us & b)
```

AST · строки 881–881

```
881 Возвращает reinterpret_cast<Packet8us>(vec_cmple(a,b))
```

<a id="sym-1792675"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 882 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcmp_lt(const Packet8us & a,const Packet8us & b)
```

AST · строки 882–882

```
882 Возвращает reinterpret_cast<Packet8us>(vec_cmplt(a,b))
```

<a id="sym-1792676"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 883 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcmp_eq(const Packet8us & a,const Packet8us & b)
```

AST · строки 883–883

```
883 Возвращает reinterpret_cast<Packet8us>(vec_cmpeq(a,b))
```

<a id="sym-1792677"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 884 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcmp_le(const Packet16c & a,const Packet16c & b)
```

AST · строки 884–884

```
884 Возвращает reinterpret_cast<Packet16c>(vec_cmple(a,b))
```

<a id="sym-1792678"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 885 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcmp_lt(const Packet16c & a,const Packet16c & b)
```

AST · строки 885–885

```
885 Возвращает reinterpret_cast<Packet16c>(vec_cmplt(a,b))
```

<a id="sym-1792679"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 886 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcmp_eq(const Packet16c & a,const Packet16c & b)
```

AST · строки 886–886

```
886 Возвращает reinterpret_cast<Packet16c>(vec_cmpeq(a,b))
```

<a id="sym-1792680"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 887 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcmp_le(const Packet16uc & a,const Packet16uc & b)
```

AST · строки 887–887

```
887 Возвращает reinterpret_cast<Packet16uc>(vec_cmple(a,b))
```

<a id="sym-1792681"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 888 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcmp_lt(const Packet16uc & a,const Packet16uc & b)
```

AST · строки 888–888

```
888 Возвращает reinterpret_cast<Packet16uc>(vec_cmplt(a,b))
```

<a id="sym-1792682"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 889 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcmp_eq(const Packet16uc & a,const Packet16uc & b)
```

AST · строки 889–889

```
889 Возвращает reinterpret_cast<Packet16uc>(vec_cmpeq(a,b))
```

<a id="sym-1792683"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 891 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pand(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vec_and с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 891–891

```
891 Возвращает vec_and(a, b)
```

<a id="sym-1792684"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 892 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pand(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vec_and с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 892–892

```
892 Возвращает vec_and(a, b)
```

<a id="sym-1792685"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 893 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pand(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vec_and с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 893–893

```
893 Возвращает vec_and(a, b)
```

<a id="sym-1792686"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 894 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pand(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vec_and с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 894–894

```
894 Возвращает vec_and(a, b)
```

<a id="sym-1792687"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 895 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pand(const Packet8bf & a,const Packet8bf & b)
```

Границы Ctags · строки 895–897

```
896 Возвращает pand<Packet8us>(a, b)
```

<a id="sym-1792688"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 900 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::por(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vec_or с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 900–900

```
900 Возвращает vec_or(a, b)
```

<a id="sym-1792689"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 901 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::por(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vec_or с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 901–901

```
901 Возвращает vec_or(a, b)
```

<a id="sym-1792690"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 902 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::por(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vec_or с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 902–902

```
902 Возвращает vec_or(a, b)
```

<a id="sym-1792691"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 903 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::por(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vec_or с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 903–903

```
903 Возвращает vec_or(a, b)
```

<a id="sym-1792692"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 904 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::por(const Packet8bf & a,const Packet8bf & b)
```

Границы Ctags · строки 904–906

```
905 Возвращает por<Packet8us>(a, b)
```

<a id="sym-1792693"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 908 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pxor(const Packet4f & a,const Packet4f & b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_PACKET_MATH_ALTIVEC_H
```

Возвращает результат vec_xor с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 908–908

```
908 Возвращает vec_xor(a, b)
```

<a id="sym-1792694"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 909 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pxor(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vec_xor с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 909–909

```
909 Возвращает vec_xor(a, b)
```

<a id="sym-1792695"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 910 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pxor(const Packet8bf & a,const Packet8bf & b)
```

Границы Ctags · строки 910–912

```
911 Возвращает pxor<Packet8us>(a, b)
```

<a id="sym-1792696"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 914 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pandnot(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vec_andc с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 914–914

```
914 Возвращает vec_andc(a, b)
```

<a id="sym-1792697"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 915 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pandnot(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vec_andc с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 915–915

```
915 Возвращает vec_andc(a, b)
```

<a id="sym-1792698"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 917 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pselect(const Packet4f & mask,const Packet4f & a,const Packet4f & b)
```

AST · строки 917–919

```
918 Возвращает vec_sel(b, a, reinterpret_cast<Packet4ui>(mask))
```

<a id="sym-1792699"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 921 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pround(const Packet4f & a)
```

Границы Ctags · строки 921–937

```
923 Объявляет — Packet4f t = vec_add(reinterpret_cast<Packet4f>(vec_or(vec_and(reinterpret_cast<Packet4ui>(a), p4ui_SIGN), p4ui_PREV0DOT5)), a);
924 Объявляет — Packet4f res;
926 Ветка препроцессора — #ifdef __VSX__
927   Операция — __asm__("xvrspiz %x0, %x1\n\t" : "=&wa" (res) : "wa" (t))
930   Ветка препроцессора — #else
931     Операция — __asm__("vrfiz %0, %1\n\t" : "=v" (res) : "v" (t))
936 Возвращает res
```

<a id="sym-1792700"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 938 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pceil(const Packet4f & a)
```

Возвращает результат vec_ceil с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 938–938

```
938 Возвращает vec_ceil(a)
```

<a id="sym-1792701"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 939 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pfloor(const Packet4f & a)
```

Возвращает результат vec_floor с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 939–939

```
939 Возвращает vec_floor(a)
```

<a id="sym-1792702"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 940 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::print(const Packet4f & a)
```

Границы Ctags · строки 940–949

```
942 Объявляет — Packet4f res;
944 Операция — __asm__("xvrspic %x0, %x1\n\t" : "=&wa" (res) : "wa" (a))
948 Возвращает res
```

<a id="sym-1792703"></a>

## Eigen::internal::ploadu_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 951 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::ploadu_common(const __UNPACK_TYPE__ (Packet)* from)
```

AST с фрагментами · строки 951–966

```
953 Операция — EIGEN_DEBUG_ALIGNED_LOAD
954 Ветка препроцессора — #ifdef _BIG_ENDIAN
955   Объявляет — Packet16uc MSQ, LSQ;
956   Объявляет — Packet16uc mask;
957   Записывает в MSQ значение vec_ld(0, (unsigned char *)from)
958   Записывает в LSQ значение vec_ld(15, (unsigned char *)from)
959   Записывает в mask значение vec_lvsl(0, from)
961   Возвращает (Packet) vec_perm(MSQ, LSQ, mask)
962   Ветка препроцессора — #else
963     Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vec_xl(0, const_cast<__UNPACK_TYPE__(Packet)*>(from));
```

<a id="sym-1792704"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 968 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::ploadu(const float * from)
```

Границы Ctags · строки 968–971

```
970 Возвращает ploadu_common<Packet4f>(from)
```

<a id="sym-1792705"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 972 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::ploadu(const int * from)
```

Границы Ctags · строки 972–975

```
974 Возвращает ploadu_common<Packet4i>(from)
```

<a id="sym-1792706"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 976 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::ploadu(const short int * from)
```

Границы Ctags · строки 976–979

```
978 Возвращает ploadu_common<Packet8s>(from)
```

<a id="sym-1792707"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 980 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::ploadu(const unsigned short int * from)
```

Границы Ctags · строки 980–983

```
982 Возвращает ploadu_common<Packet8us>(from)
```

<a id="sym-1792708"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 984 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::ploadu(const bfloat16 * from)
```

Границы Ctags · строки 984–987

```
986 Возвращает ploadu_common<Packet8us>(reinterpret_cast<const unsigned short int*>(from))
```

<a id="sym-1792709"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 988 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::ploadu(const signed char * from)
```

Границы Ctags · строки 988–991

```
990 Возвращает ploadu_common<Packet16c>(from)
```

<a id="sym-1792710"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 992 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::ploadu(const unsigned char * from)
```

Границы Ctags · строки 992–995

```
994 Возвращает ploadu_common<Packet16uc>(from)
```

<a id="sym-1792711"></a>

## Eigen::internal::ploaddup_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 997 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::ploaddup_common(const __UNPACK_TYPE__ (Packet)* from)
```

AST · строки 997–1003

```
999 Объявляет — Packet p;
1000 Если ((std::ptrdiff_t(from) % 16) == 0)
1000   Записывает в p значение pload<Packet>(from)
1001 Иначе
1001   Записывает в p значение ploadu<Packet>(from)
1002 Возвращает vec_perm(p, p, p16uc_DUPLICATE32_HI)
```

<a id="sym-1792712"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1004 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::ploaddup(const float * from)
```

AST · строки 1004–1007

```
1006 Возвращает ploaddup_common<Packet4f>(from)
```

<a id="sym-1792713"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1008 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::ploaddup(const int * from)
```

AST · строки 1008–1011

```
1010 Возвращает ploaddup_common<Packet4i>(from)
```

<a id="sym-1792714"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1013 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::ploaddup(const short int * from)
```

AST · строки 1013–1019

```
1015 Объявляет — Packet8s p;
1016 Если ((std::ptrdiff_t(from) % 16) == 0)
1016   Записывает в p значение pload<Packet8s>(from)
1017 Иначе
1017   Записывает в p значение ploadu<Packet8s>(from)
1018 Возвращает vec_perm(p, p, p16uc_DUPLICATE16_HI)
```

<a id="sym-1792715"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1021 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::ploaddup(const unsigned short int * from)
```

Границы Ctags · строки 1021–1027

```
1023 Объявляет — Packet8us p;
1024 Если ((std::ptrdiff_t(from) % 16) == 0)
1024   Записывает в p значение pload<Packet8us>(from)
1025 Иначе
1025   Записывает в p значение ploadu<Packet8us>(from)
1026 Возвращает vec_perm(p, p, p16uc_DUPLICATE16_HI)
```

<a id="sym-1792716"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1029 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::ploadquad(const short int * from)
```

AST · строки 1029–1035

```
1031 Объявляет — Packet8s p;
1032 Если ((std::ptrdiff_t(from) % 16) == 0)
1032   Записывает в p значение pload<Packet8s>(from)
1033 Иначе
1033   Записывает в p значение ploadu<Packet8s>(from)
1034 Возвращает vec_perm(p, p, p16uc_QUADRUPLICATE16_HI)
```

<a id="sym-1792717"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1037 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::ploadquad(const unsigned short int * from)
```

AST · строки 1037–1043

```
1039 Объявляет — Packet8us p;
1040 Если ((std::ptrdiff_t(from) % 16) == 0)
1040   Записывает в p значение pload<Packet8us>(from)
1041 Иначе
1041   Записывает в p значение ploadu<Packet8us>(from)
1042 Возвращает vec_perm(p, p, p16uc_QUADRUPLICATE16_HI)
```

<a id="sym-1792718"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1045 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::ploadquad(const bfloat16 * from)
```

AST · строки 1045–1048

```
1047 Возвращает ploadquad<Packet8us>(reinterpret_cast<const unsigned short int*>(from))
```

<a id="sym-1792719"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1050 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::ploaddup(const signed char * from)
```

Границы Ctags · строки 1050–1056

```
1052 Объявляет — Packet16c p;
1053 Если ((std::ptrdiff_t(from) % 16) == 0)
1053   Записывает в p значение pload<Packet16c>(from)
1054 Иначе
1054   Записывает в p значение ploadu<Packet16c>(from)
1055 Возвращает vec_perm(p, p, p16uc_DUPLICATE8_HI)
```

<a id="sym-1792720"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1058 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::ploaddup(const unsigned char * from)
```

Границы Ctags · строки 1058–1064

```
1060 Объявляет — Packet16uc p;
1061 Если ((std::ptrdiff_t(from) % 16) == 0)
1061   Записывает в p значение pload<Packet16uc>(from)
1062 Иначе
1062   Записывает в p значение ploadu<Packet16uc>(from)
1063 Возвращает vec_perm(p, p, p16uc_DUPLICATE8_HI)
```

<a id="sym-1792721"></a>

## Eigen::internal::pstoreu_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1066 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu_common(__UNPACK_TYPE__ (Packet)* to,const Packet & from)
```

Границы Ctags с фрагментами · строки 1066–1087

```
1068 Операция — EIGEN_DEBUG_UNALIGNED_STORE
1069 Ветка препроцессора — #ifdef _BIG_ENDIAN
1072   Объявляет — Packet16uc MSQ, LSQ, edges;
1073   Объявляет — Packet16uc edgeAlign, align;
1075   Записывает в MSQ значение vec_ld(0, (unsigned char *)to)
1076   Записывает в LSQ значение vec_ld(15, (unsigned char *)to)
1077   Записывает в edgeAlign значение vec_lvsl(0, to)
1078   Записывает в edges значение vec_perm(LSQ,MSQ,edgeAlign)
1079   Записывает в align значение vec_lvsr( 0, to )
1080   Записывает в MSQ значение vec_perm(edges,(Packet16uc)from,align)
1081   Записывает в LSQ значение vec_perm((Packet16uc)from,edges,align)
1082   Вызывает vec_st( LSQ, 15, (unsigned char *)to )
1083   Вызывает vec_st( MSQ, 0, (unsigned char *)to )
1084   Ветка препроцессора — #else
1085     Вызывает vec_xst(from, 0, to)
```

<a id="sym-1792722"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1088 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(float * to,const Packet4f & from)
```

AST · строки 1088–1091

```
1090 Вызывает pstoreu_common<Packet4f>(to, from)
```

<a id="sym-1792723"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1092 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int * to,const Packet4i & from)
```

AST · строки 1092–1095

```
1094 Вызывает pstoreu_common<Packet4i>(to, from)
```

<a id="sym-1792724"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1096 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(short int * to,const Packet8s & from)
```

AST · строки 1096–1099

```
1098 Вызывает pstoreu_common<Packet8s>(to, from)
```

<a id="sym-1792725"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1100 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(unsigned short int * to,const Packet8us & from)
```

AST · строки 1100–1103

```
1102 Вызывает pstoreu_common<Packet8us>(to, from)
```

<a id="sym-1792726"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1104 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(bfloat16 * to,const Packet8bf & from)
```

AST · строки 1104–1107

```
1106 Вызывает pstoreu_common<Packet8us>(reinterpret_cast<unsigned short int*>(to), from)
```

<a id="sym-1792727"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1108 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(signed char * to,const Packet16c & from)
```

AST · строки 1108–1111

```
1110 Вызывает pstoreu_common<Packet16c>(to, from)
```

<a id="sym-1792728"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1112 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(unsigned char * to,const Packet16uc & from)
```

AST · строки 1112–1115

```
1114 Вызывает pstoreu_common<Packet16uc>(to, from)
```

<a id="sym-1792729"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1117 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const float * addr)
```

Передаёт управление EIGEN_PPC_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 1117–1117

```
1117 Вызывает EIGEN_PPC_PREFETCH(addr)
```

<a id="sym-1792730"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1118 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const int * addr)
```

Передаёт управление EIGEN_PPC_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 1118–1118

```
1118 Вызывает EIGEN_PPC_PREFETCH(addr)
```

<a id="sym-1792731"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1120 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::pfirst(const Packet4f & a)
```

AST с фрагментами · строки 1120–1120

```
1120 Объявляет — EIGEN_ALIGN16 float x;
1120 Вызывает vec_ste(a, 0, &x)
1120 Возвращает x
```

<a id="sym-1792732"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1121 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::pfirst(const Packet4i & a)
```

AST с фрагментами · строки 1121–1121

```
1121 Объявляет — EIGEN_ALIGN16 int x;
1121 Вызывает vec_ste(a, 0, &x)
1121 Возвращает x
```

<a id="sym-1792733"></a>

## Eigen::internal::__UNPACK_TYPE__

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1123 · function

```
EIGEN_STRONG_INLINE Eigen::internal::__UNPACK_TYPE__(Packet)
```

Границы Ctags с фрагментами · строки 1123–1127

```
1124 Объявляет — EIGEN_ALIGN16 __UNPACK_TYPE__(Packet) x;
1125 Вызывает vec_ste(a, 0, &x)
1126 Возвращает x
```

<a id="sym-1792734"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1129 · function

```
EIGEN_STRONG_INLINE short int Eigen::internal::pfirst(const Packet8s & a)
```

AST · строки 1129–1131

```
1130 Возвращает pfirst_common<Packet8s>(a)
```

<a id="sym-1792735"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1133 · function

```
EIGEN_STRONG_INLINE unsigned short int Eigen::internal::pfirst(const Packet8us & a)
```

AST · строки 1133–1135

```
1134 Возвращает pfirst_common<Packet8us>(a)
```

<a id="sym-1792736"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1137 · function

```
EIGEN_STRONG_INLINE signed char Eigen::internal::pfirst(const Packet16c & a)
```

AST · строки 1137–1140

```
1139 Возвращает pfirst_common<Packet16c>(a)
```

<a id="sym-1792737"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1142 · function

```
EIGEN_STRONG_INLINE unsigned char Eigen::internal::pfirst(const Packet16uc & a)
```

AST · строки 1142–1145

```
1144 Возвращает pfirst_common<Packet16uc>(a)
```

<a id="sym-1792738"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1147 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::preverse(const Packet4f & a)
```

AST · строки 1147–1150

```
1149 Возвращает reinterpret_cast<Packet4f>(vec_perm(reinterpret_cast<Packet16uc>(a), reinterpret_cast<Packet16uc>(a), p16uc_REVERSE32))
```

<a id="sym-1792739"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1151 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::preverse(const Packet4i & a)
```

AST · строки 1151–1154

```
1153 Возвращает reinterpret_cast<Packet4i>(vec_perm(reinterpret_cast<Packet16uc>(a), reinterpret_cast<Packet16uc>(a), p16uc_REVERSE32))
```

<a id="sym-1792740"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1155 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::preverse(const Packet8s & a)
```

AST · строки 1155–1158

```
1157 Возвращает reinterpret_cast<Packet8s>(vec_perm(reinterpret_cast<Packet16uc>(a), reinterpret_cast<Packet16uc>(a), p16uc_REVERSE16))
```

<a id="sym-1792741"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1159 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::preverse(const Packet8us & a)
```

AST · строки 1159–1162

```
1161 Возвращает reinterpret_cast<Packet8us>(vec_perm(reinterpret_cast<Packet16uc>(a), reinterpret_cast<Packet16uc>(a), p16uc_REVERSE16))
```

<a id="sym-1792742"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1163 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::preverse(const Packet16c & a)
```

Возвращает результат vec_perm с аргументами a, a, p16uc_REVERSE8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1166

```
1165 Возвращает vec_perm(a, a, p16uc_REVERSE8)
```

<a id="sym-1792743"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1167 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::preverse(const Packet16uc & a)
```

Возвращает результат vec_perm с аргументами a, a, p16uc_REVERSE8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1167–1170

```
1169 Возвращает vec_perm(a, a, p16uc_REVERSE8)
```

<a id="sym-1792744"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1171 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::preverse(const Packet8bf & a)
```

AST · строки 1171–1174

```
1173 Возвращает preverse<Packet8us>(a)
```

<a id="sym-1792745"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1176 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pabs(const Packet4f & a)
```

Возвращает результат vec_abs с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1176–1176

```
1176 Возвращает vec_abs(a)
```

<a id="sym-1792746"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1177 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pabs(const Packet4i & a)
```

Возвращает результат vec_abs с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1177–1177

```
1177 Возвращает vec_abs(a)
```

<a id="sym-1792747"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1178 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pabs(const Packet8s & a)
```

Возвращает результат vec_abs с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1178–1178

```
1178 Возвращает vec_abs(a)
```

<a id="sym-1792748"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1179 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pabs(const Packet8us & a)
```

AST · строки 1179–1179

```
1179 Возвращает a
```

<a id="sym-1792749"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1180 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pabs(const Packet16c & a)
```

Возвращает результат vec_abs с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1180–1180

```
1180 Возвращает vec_abs(a)
```

<a id="sym-1792750"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1181 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pabs(const Packet16uc & a)
```

AST · строки 1181–1181

```
1181 Возвращает a
```

<a id="sym-1792751"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1182 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pabs(const Packet8bf & a)
```

AST · строки 1182–1185

```
1183 Вызывает _EIGEN_DECLARE_CONST_FAST_Packet8us(abs_mask,0x7FFF)
1184 Возвращает pand<Packet8us>(p8us_abs_mask, a)
```

<a id="sym-1792752"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1187 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::parithmetic_shift_right(const Packet4i & a)
```

AST · строки 1187–1188

```
1188 Возвращает vec_sra(a,reinterpret_cast<Packet4ui>(pset1<Packet4i>(N)))
```

<a id="sym-1792753"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1189 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::plogical_shift_right(const Packet4i & a)
```

AST · строки 1189–1190

```
1190 Возвращает vec_sr(a,reinterpret_cast<Packet4ui>(pset1<Packet4i>(N)))
```

<a id="sym-1792754"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1191 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::plogical_shift_left(const Packet4i & a)
```

AST · строки 1191–1192

```
1192 Возвращает vec_sl(a,reinterpret_cast<Packet4ui>(pset1<Packet4i>(N)))
```

<a id="sym-1792755"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1193 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::plogical_shift_left(const Packet4f & a)
```

AST с фрагментами · строки 1193–1198

```
1195 Фрагмент с неоднозначным синтаксисом — const _EIGEN_DECLARE_CONST_FAST_Packet4ui(mask, N)
1195 Операция — ;
1196 Объявляет — Packet4ui r = vec_sl(reinterpret_cast<Packet4ui>(a), p4ui_mask);
1197 Возвращает reinterpret_cast<Packet4f>(r)
```

<a id="sym-1792756"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1200 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::plogical_shift_right(const Packet4f & a)
```

AST с фрагментами · строки 1200–1205

```
1202 Фрагмент с неоднозначным синтаксисом — const _EIGEN_DECLARE_CONST_FAST_Packet4ui(mask, N)
1202 Операция — ;
1203 Объявляет — Packet4ui r = vec_sr(reinterpret_cast<Packet4ui>(a), p4ui_mask);
1204 Возвращает reinterpret_cast<Packet4f>(r)
```

<a id="sym-1792757"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1207 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::plogical_shift_right(const Packet4ui & a)
```

AST с фрагментами · строки 1207–1211

```
1209 Фрагмент с неоднозначным синтаксисом — const _EIGEN_DECLARE_CONST_FAST_Packet4ui(mask, N)
1209 Операция — ;
1210 Возвращает vec_sr(a, p4ui_mask)
```

<a id="sym-1792758"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1213 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::plogical_shift_left(const Packet4ui & a)
```

AST с фрагментами · строки 1213–1217

```
1215 Фрагмент с неоднозначным синтаксисом — const _EIGEN_DECLARE_CONST_FAST_Packet4ui(mask, N)
1215 Операция — ;
1216 Возвращает vec_sl(a, p4ui_mask)
```

<a id="sym-1792759"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1219 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::plogical_shift_left(const Packet8us & a)
```

AST с фрагментами · строки 1219–1223

```
1221 Фрагмент с неоднозначным синтаксисом — const _EIGEN_DECLARE_CONST_FAST_Packet8us(mask, N)
1221 Операция — ;
1222 Возвращает vec_sl(a, p8us_mask)
```

<a id="sym-1792760"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1224 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::plogical_shift_right(const Packet8us & a)
```

AST с фрагментами · строки 1224–1228

```
1226 Фрагмент с неоднозначным синтаксисом — const _EIGEN_DECLARE_CONST_FAST_Packet8us(mask, N)
1226 Операция — ;
1227 Возвращает vec_sr(a, p8us_mask)
```

<a id="sym-1792761"></a>

## Eigen::internal::Bf16ToF32Even

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1230 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::Bf16ToF32Even(const Packet8bf & bf)
```

AST · строки 1230–1232

```
1231 Возвращает plogical_shift_left<16>(reinterpret_cast<Packet4f>(bf.m_val))
```

<a id="sym-1792762"></a>

## Eigen::internal::Bf16ToF32Odd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1234 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::Bf16ToF32Odd(const Packet8bf & bf)
```

AST с фрагментами · строки 1234–1240

```
1235 Фрагмент с неоднозначным синтаксисом — const _EIGEN_DECLARE_CONST_FAST_Packet4ui(high_mask, 0xFFFF0000); return pand<Packet4f>( reinterpret_cast<Packet4f>(bf.m_val), reinterpret_cast<Packet4f>(p4ui_high_mask) )
1239 Операция — ;
```

<a id="sym-1792763"></a>

## Eigen::internal::F32ToBf16Bool

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1244 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::F32ToBf16Bool(Packet4f even,Packet4f odd)
```

AST с фрагментами · строки 1244–1250

```
1245 Фрагмент с неоднозначным синтаксисом — const _EIGEN_DECLARE_CONST_FAST_Packet4ui(high_mask, 0xFFFF0000); Packet4f bf_odd, bf_even; bf_odd = pand(reinterpret_cast<Packet4f>(p4ui_high_mask), odd); bf_even = plogical_shift_right<16>(even); return reinterpret_cast<Packet8us>(por<Packet4f>(bf_even, bf_odd))
1249 Операция — ;
```

<a id="sym-1792764"></a>

## Eigen::internal::F32ToBf16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1252 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::F32ToBf16(Packet4f p4f)
```

AST с фрагментами · строки 1252–1290

```
1253 Объявляет — Packet4ui input = reinterpret_cast<Packet4ui>(p4f);
1254 Объявляет — Packet4ui lsb = plogical_shift_right<16>(input);
1255 Записывает в lsb значение pand<Packet4ui>(lsb, reinterpret_cast<Packet4ui>(p4i_ONE))
1257 Вызывает _EIGEN_DECLARE_CONST_FAST_Packet4ui(BIAS,0x7FFFu)
1258 Объявляет — Packet4ui rounding_bias = padd<Packet4ui>(lsb, p4ui_BIAS);
1259 Записывает в input значение padd<Packet4ui>(input, rounding_bias)
1262 Фрагмент с неоднозначным синтаксисом — const _EIGEN_DECLARE_CONST_FAST_Packet4ui(exp_mask, 0x7F800000); Packet4ui exp = pand<Packet4ui>(p4ui_exp_mask, reinterpret_cast<Packet4ui>(p4f)); const _EIGEN_DECLARE_CONST_FAST_Packet4ui(mantissa_mask, 0x7FFFFF); Packet4ui mantissa = pand<Packet4ui>(p4ui_mantissa_mask, reinterpret_cast<Packet4ui>(p4f)); const _EIGEN_DECLARE_CONST_FAST_Packet4ui(max_exp, 0x7F800000); Packet4bi is_max_exp = vec_cmpeq(exp, p4ui_max_exp); Packet4bi is_zero_exp = vec_cmpeq(exp, reinterpret_cast<Packet4ui>(p4i_ZERO)); Packet4bi is_mant_zero = vec_cmpeq(mantissa, reinterpret_cast<Packet4ui>(p4i_ZERO)); Packet4ui nan_selector = pandnot<Packet4ui>( reinterpret_cast<Packet4ui>(is_max_exp), reinterpret_cast<Packet4ui>(is_mant_zero) ); Packet4ui subnormal_selector = pandnot<Packet4ui>( reinterpret_cast<Packet4ui>(is_zero_exp), reinterpret_cast<Packet4ui>(is_mant_zero) ); const _EIGEN_DECLARE_CONST_FAST_Packet4ui(nan, 0x7FC00000); input = vec_sel(input, p4ui_nan, nan_selector); input = vec_sel(input, reinterpret_cast<Packet4ui>(p4f), subnormal_selector); //Test NaN and Subnormal - End input = plogical_shift_right<16>(input); return reinterpret_cast<Packet8us>(input)
1289 Операция — ;
```

<a id="sym-1792765"></a>

## Eigen::internal::F32ToBf16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1292 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::F32ToBf16(Packet4f even,Packet4f odd)
```

AST · строки 1292–1298

```
1293 Объявляет — Packet4f bf_odd, bf_even;
1294 Записывает в bf_odd значение reinterpret_cast<Packet4f>(F32ToBf16(odd).m_val)
1295 Записывает в bf_odd значение plogical_shift_left<16>(bf_odd)
1296 Записывает в bf_even значение reinterpret_cast<Packet4f>(F32ToBf16(even).m_val)
1297 Возвращает reinterpret_cast<Packet8us>(por<Packet4f>(bf_even, bf_odd))
```

<a id="sym-1792766"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1324 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::padd(const Packet8bf & a,const Packet8bf & b)
```

Передаёт управление BF16_TO_F32_BINARY_OP_WRAPPER с аргументами padd<Packet4f>, a, b. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1324–1326

```
1325 Вызывает BF16_TO_F32_BINARY_OP_WRAPPER(padd<Packet4f>, a, b)
```

<a id="sym-1792767"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1328 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pmul(const Packet8bf & a,const Packet8bf & b)
```

Передаёт управление BF16_TO_F32_BINARY_OP_WRAPPER с аргументами pmul<Packet4f>, a, b. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1328–1330

```
1329 Вызывает BF16_TO_F32_BINARY_OP_WRAPPER(pmul<Packet4f>, a, b)
```

<a id="sym-1792768"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1332 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pdiv(const Packet8bf & a,const Packet8bf & b)
```

Передаёт управление BF16_TO_F32_BINARY_OP_WRAPPER с аргументами pdiv<Packet4f>, a, b. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1332–1334

```
1333 Вызывает BF16_TO_F32_BINARY_OP_WRAPPER(pdiv<Packet4f>, a, b)
```

<a id="sym-1792769"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1336 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pnegate(const Packet8bf & a)
```

Передаёт управление BF16_TO_F32_UNARY_OP_WRAPPER с аргументами pnegate<Packet4f>, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1336–1338

```
1337 Вызывает BF16_TO_F32_UNARY_OP_WRAPPER(pnegate<Packet4f>, a)
```

<a id="sym-1792770"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1340 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::psub(const Packet8bf & a,const Packet8bf & b)
```

Передаёт управление BF16_TO_F32_BINARY_OP_WRAPPER с аргументами psub<Packet4f>, a, b. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1340–1342

```
1341 Вызывает BF16_TO_F32_BINARY_OP_WRAPPER(psub<Packet4f>, a, b)
```

<a id="sym-1792771"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1344 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::psqrt(const Packet8bf & a)
```

Передаёт управление BF16_TO_F32_UNARY_OP_WRAPPER с аргументами vec_sqrt, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1344–1346

```
1345 Вызывает BF16_TO_F32_UNARY_OP_WRAPPER(vec_sqrt, a)
```

<a id="sym-1792772"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1347 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::prsqrt(const Packet8bf & a)
```

Передаёт управление BF16_TO_F32_UNARY_OP_WRAPPER с аргументами prsqrt<Packet4f>, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1347–1349

```
1348 Вызывает BF16_TO_F32_UNARY_OP_WRAPPER(prsqrt<Packet4f>, a)
```

<a id="sym-1792773"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1350 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pexp(const Packet8bf & a)
```

Передаёт управление BF16_TO_F32_UNARY_OP_WRAPPER с аргументами pexp_float, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1350–1352

```
1351 Вызывает BF16_TO_F32_UNARY_OP_WRAPPER(pexp_float, a)
```

<a id="sym-1792774"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1354 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pldexp(const Packet4f & a,const Packet4f & exponent)
```

Возвращает результат pldexp_generic с аргументами a,exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1354–1356

```
1355 Возвращает pldexp_generic(a,exponent)
```

<a id="sym-1792775"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1357 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pldexp(const Packet8bf & a,const Packet8bf & exponent)
```

Передаёт управление BF16_TO_F32_BINARY_OP_WRAPPER с аргументами pldexp<Packet4f>, a, exponent. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1357–1359

```
1358 Вызывает BF16_TO_F32_BINARY_OP_WRAPPER(pldexp<Packet4f>, a, exponent)
```

<a id="sym-1792776"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1361 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pfrexp(const Packet4f & a,Packet4f & exponent)
```

Возвращает результат pfrexp_generic с аргументами a,exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1361–1363

```
1362 Возвращает pfrexp_generic(a,exponent)
```

<a id="sym-1792777"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1364 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pfrexp(const Packet8bf & a,Packet8bf & e)
```

Границы Ctags · строки 1364–1373

```
1365 Объявляет — Packet4f a_even = Bf16ToF32Even(a);
1366 Объявляет — Packet4f a_odd = Bf16ToF32Odd(a);
1367 Объявляет — Packet4f e_even;
1368 Объявляет — Packet4f e_odd;
1369 Объявляет — Packet4f op_even = pfrexp<Packet4f>(a_even, e_even);
1370 Объявляет — Packet4f op_odd = pfrexp<Packet4f>(a_odd, e_odd);
1371 Записывает в e значение F32ToBf16(e_even, e_odd)
1372 Возвращает F32ToBf16(op_even, op_odd)
```

<a id="sym-1792778"></a>

## Eigen::internal::psin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1375 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::psin(const Packet8bf & a)
```

Передаёт управление BF16_TO_F32_UNARY_OP_WRAPPER с аргументами psin_float, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1375–1377

```
1376 Вызывает BF16_TO_F32_UNARY_OP_WRAPPER(psin_float, a)
```

<a id="sym-1792779"></a>

## Eigen::internal::pcos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1378 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pcos(const Packet8bf & a)
```

Передаёт управление BF16_TO_F32_UNARY_OP_WRAPPER с аргументами pcos_float, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1378–1380

```
1379 Вызывает BF16_TO_F32_UNARY_OP_WRAPPER(pcos_float, a)
```

<a id="sym-1792780"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1381 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::plog(const Packet8bf & a)
```

Передаёт управление BF16_TO_F32_UNARY_OP_WRAPPER с аргументами plog_float, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1381–1383

```
1382 Вызывает BF16_TO_F32_UNARY_OP_WRAPPER(plog_float, a)
```

<a id="sym-1792781"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1384 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pfloor(const Packet8bf & a)
```

Передаёт управление BF16_TO_F32_UNARY_OP_WRAPPER с аргументами pfloor<Packet4f>, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1384–1386

```
1385 Вызывает BF16_TO_F32_UNARY_OP_WRAPPER(pfloor<Packet4f>, a)
```

<a id="sym-1792782"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1387 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pceil(const Packet8bf & a)
```

Передаёт управление BF16_TO_F32_UNARY_OP_WRAPPER с аргументами pceil<Packet4f>, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1387–1389

```
1388 Вызывает BF16_TO_F32_UNARY_OP_WRAPPER(pceil<Packet4f>, a)
```

<a id="sym-1792783"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1390 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pround(const Packet8bf & a)
```

Передаёт управление BF16_TO_F32_UNARY_OP_WRAPPER с аргументами pround<Packet4f>, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1390–1392

```
1391 Вызывает BF16_TO_F32_UNARY_OP_WRAPPER(pround<Packet4f>, a)
```

<a id="sym-1792784"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1393 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::print(const Packet8bf & a)
```

Передаёт управление BF16_TO_F32_UNARY_OP_WRAPPER с аргументами print<Packet4f>, a. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1393–1395

```
1394 Вызывает BF16_TO_F32_UNARY_OP_WRAPPER(print<Packet4f>, a)
```

<a id="sym-1792785"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1396 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pmadd(const Packet8bf & a,const Packet8bf & b,const Packet8bf & c)
```

AST · строки 1396–1406

```
1397 Объявляет — Packet4f a_even = Bf16ToF32Even(a);
1398 Объявляет — Packet4f a_odd = Bf16ToF32Odd(a);
1399 Объявляет — Packet4f b_even = Bf16ToF32Even(b);
1400 Объявляет — Packet4f b_odd = Bf16ToF32Odd(b);
1401 Объявляет — Packet4f c_even = Bf16ToF32Even(c);
1402 Объявляет — Packet4f c_odd = Bf16ToF32Odd(c);
1403 Объявляет — Packet4f pmadd_even = pmadd<Packet4f>(a_even, b_even, c_even);
1404 Объявляет — Packet4f pmadd_odd = pmadd<Packet4f>(a_odd, b_odd, c_odd);
1405 Возвращает F32ToBf16(pmadd_even, pmadd_odd)
```

<a id="sym-1792786"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1408 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pmin(const Packet8bf & a,const Packet8bf & b)
```

Передаёт управление BF16_TO_F32_BINARY_OP_WRAPPER с аргументами pmin<Packet4f>, a, b. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1408–1410

```
1409 Вызывает BF16_TO_F32_BINARY_OP_WRAPPER(pmin<Packet4f>, a, b)
```

<a id="sym-1792787"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1412 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pmax(const Packet8bf & a,const Packet8bf & b)
```

Передаёт управление BF16_TO_F32_BINARY_OP_WRAPPER с аргументами pmax<Packet4f>, a, b. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1412–1414

```
1413 Вызывает BF16_TO_F32_BINARY_OP_WRAPPER(pmax<Packet4f>, a, b)
```

<a id="sym-1792788"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1416 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pcmp_lt(const Packet8bf & a,const Packet8bf & b)
```

Передаёт управление BF16_TO_F32_BINARY_OP_WRAPPER_BOOL с аргументами pcmp_lt<Packet4f>, a, b. Сам вызов записан как отдельная инструкция.

AST · строки 1416–1418

```
1417 Вызывает BF16_TO_F32_BINARY_OP_WRAPPER_BOOL(pcmp_lt<Packet4f>, a, b)
```

<a id="sym-1792789"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1419 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pcmp_lt_or_nan(const Packet8bf & a,const Packet8bf & b)
```

Передаёт управление BF16_TO_F32_BINARY_OP_WRAPPER_BOOL с аргументами pcmp_lt_or_nan<Packet4f>, a, b. Сам вызов записан как отдельная инструкция.

AST · строки 1419–1421

```
1420 Вызывает BF16_TO_F32_BINARY_OP_WRAPPER_BOOL(pcmp_lt_or_nan<Packet4f>, a, b)
```

<a id="sym-1792790"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1422 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pcmp_le(const Packet8bf & a,const Packet8bf & b)
```

Передаёт управление BF16_TO_F32_BINARY_OP_WRAPPER_BOOL с аргументами pcmp_le<Packet4f>, a, b. Сам вызов записан как отдельная инструкция.

AST · строки 1422–1424

```
1423 Вызывает BF16_TO_F32_BINARY_OP_WRAPPER_BOOL(pcmp_le<Packet4f>, a, b)
```

<a id="sym-1792791"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1425 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pcmp_eq(const Packet8bf & a,const Packet8bf & b)
```

Передаёт управление BF16_TO_F32_BINARY_OP_WRAPPER_BOOL с аргументами pcmp_eq<Packet4f>, a, b. Сам вызов записан как отдельная инструкция.

AST · строки 1425–1427

```
1426 Вызывает BF16_TO_F32_BINARY_OP_WRAPPER_BOOL(pcmp_eq<Packet4f>, a, b)
```

<a id="sym-1792792"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1429 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::pfirst(const Packet8bf & a)
```

AST · строки 1429–1431

```
1430 Возвращает Eigen::bfloat16_impl::raw_uint16_to_bfloat16((pfirst<Packet8us>(a)))
```

<a id="sym-1792793"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1433 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::ploaddup(const bfloat16 * from)
```

Границы Ctags · строки 1433–1436

```
1435 Возвращает ploaddup<Packet8us>(reinterpret_cast<const unsigned short int*>(from))
```

<a id="sym-1792794"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1438 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::plset(const bfloat16 & a)
```

Границы Ctags · строки 1438–1442

```
1439 Объявляет — bfloat16 countdown[8] = { bfloat16(0), bfloat16(1), bfloat16(2), bfloat16(3), bfloat16(4), bfloat16(5), bfloat16(6), bfloat16(7) };
1441 Возвращает padd<Packet8bf>(pset1<Packet8bf>(a), pload<Packet8bf>(countdown))
```

<a id="sym-1792795"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1444 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux(const Packet4f & a)
```

AST · строки 1444–1452

```
1446 Объявляет — Packet4f b, sum;
1447 Записывает в b значение vec_sld(a, a, 8)
1448 Записывает в sum значение a + b
1449 Записывает в b значение vec_sld(sum, sum, 4)
1450 Обновляет sum операцией += с b
1451 Возвращает pfirst(sum)
```

<a id="sym-1792796"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1454 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::predux(const Packet4i & a)
```

AST · строки 1454–1464

```
1456 Объявляет — Packet4i sum;
1457 Записывает в sum значение vec_sums(a, p4i_ZERO)
1458 Ветка препроцессора — #ifdef _BIG_ENDIAN
1459   Записывает в sum значение vec_sld(sum, p4i_ZERO, 12)
1460   Ветка препроцессора — #else
1461     Записывает в sum значение vec_sld(p4i_ZERO, sum, 4)
1463 Возвращает pfirst(sum)
```

<a id="sym-1792797"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1466 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux(const Packet8bf & a)
```

Границы Ctags · строки 1466–1472

```
1468 Объявляет — float redux_even = predux<Packet4f>(Bf16ToF32Even(a));
1469 Объявляет — float redux_odd = predux<Packet4f>(Bf16ToF32Odd(a));
1470 Объявляет — float f32_result = redux_even + redux_odd;
1471 Возвращает bfloat16(f32_result)
```

<a id="sym-1792798"></a>

## Eigen::internal::__UNPACK_TYPE__

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1473 · function

```
EIGEN_STRONG_INLINE Eigen::internal::__UNPACK_TYPE__(Packet)
```

Границы Ctags с фрагментами · строки 1473–1487

```
1475 Объявляет — union{ Packet v; __UNPACK_TYPE__(Packet) n[8]; } vt;
1479 Записывает в vt.v значение a
1481 Объявляет — EIGEN_ALIGN16 int first_loader[4] = { vt.n[0], vt.n[1], vt.n[2], vt.n[3] };
1482 Объявляет — EIGEN_ALIGN16 int second_loader[4] = { vt.n[4], vt.n[5], vt.n[6], vt.n[7] };
1483 Объявляет — Packet4i first_half = pload<Packet4i>(first_loader);
1484 Объявляет — Packet4i second_half = pload<Packet4i>(second_loader);
1486 Возвращает static_cast<__UNPACK_TYPE__(Packet)>(predux(first_half) + predux(second_half))
```

<a id="sym-1792799"></a>

## Eigen::internal::__UNPACK_TYPE__::__anon09dc8198140a::__UNPACK_TYPE__

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1477 · prototype

```
Eigen::internal::__UNPACK_TYPE__::__anon09dc8198140a::__UNPACK_TYPE__(Packet)
```

[Одноимённые определения макроса](macros.md#macro-2088)

<a id="sym-1792800"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1489 · function

```
EIGEN_STRONG_INLINE short int Eigen::internal::predux(const Packet8s & a)
```

AST · строки 1489–1492

```
1491 Возвращает predux_size8<Packet8s>(a)
```

<a id="sym-1792801"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1494 · function

```
EIGEN_STRONG_INLINE unsigned short int Eigen::internal::predux(const Packet8us & a)
```

AST · строки 1494–1497

```
1496 Возвращает predux_size8<Packet8us>(a)
```

<a id="sym-1792802"></a>

## Eigen::internal::__UNPACK_TYPE__

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1499 · function

```
EIGEN_STRONG_INLINE Eigen::internal::__UNPACK_TYPE__(Packet)
```

Границы Ctags с фрагментами · строки 1499–1519

```
1501 Объявляет — union{ Packet v; __UNPACK_TYPE__(Packet) n[16]; } vt;
1505 Записывает в vt.v значение a
1507 Объявляет — EIGEN_ALIGN16 int first_loader[4] = { vt.n[0], vt.n[1], vt.n[2], vt.n[3] };
1508 Объявляет — EIGEN_ALIGN16 int second_loader[4] = { vt.n[4], vt.n[5], vt.n[6], vt.n[7] };
1509 Объявляет — EIGEN_ALIGN16 int third_loader[4] = { vt.n[8], vt.n[9], vt.n[10], vt.n[11] };
1510 Объявляет — EIGEN_ALIGN16 int fourth_loader[4] = { vt.n[12], vt.n[13], vt.n[14], vt.n[15] };
1512 Объявляет — Packet4i first_quarter = pload<Packet4i>(first_loader);
1513 Объявляет — Packet4i second_quarter = pload<Packet4i>(second_loader);
1514 Объявляет — Packet4i third_quarter = pload<Packet4i>(third_loader);
1515 Объявляет — Packet4i fourth_quarter = pload<Packet4i>(fourth_loader);
1517 Возвращает static_cast<__UNPACK_TYPE__(Packet)>(predux(first_quarter) + predux(second_quarter) + predux(third_quarter) + predux(fourth_quarter))
```

<a id="sym-1792803"></a>

## Eigen::internal::__UNPACK_TYPE__::__anon09dc8198150a::__UNPACK_TYPE__

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1503 · prototype

```
Eigen::internal::__UNPACK_TYPE__::__anon09dc8198150a::__UNPACK_TYPE__(Packet)
```

[Одноимённые определения макроса](macros.md#macro-2088)

<a id="sym-1792804"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1521 · function

```
EIGEN_STRONG_INLINE signed char Eigen::internal::predux(const Packet16c & a)
```

AST · строки 1521–1524

```
1523 Возвращает predux_size16<Packet16c>(a)
```

<a id="sym-1792805"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1526 · function

```
EIGEN_STRONG_INLINE unsigned char Eigen::internal::predux(const Packet16uc & a)
```

AST · строки 1526–1529

```
1528 Возвращает predux_size16<Packet16uc>(a)
```

<a id="sym-1792806"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1533 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_mul(const Packet4f & a)
```

AST · строки 1533–1538

```
1535 Объявляет — Packet4f prod;
1536 Записывает в prod значение pmul(a, vec_sld(a, a, 8))
1537 Возвращает pfirst(pmul(prod, vec_sld(prod, prod, 4)))
```

<a id="sym-1792807"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1540 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::predux_mul(const Packet4i & a)
```

AST с фрагментами · строки 1540–1545

```
1542 Объявляет — EIGEN_ALIGN16 int aux[4];
1543 Вызывает pstore(aux, a)
1544 Возвращает aux[0] * aux[1] * aux[2] * aux[3]
```

<a id="sym-1792808"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1547 · function

```
EIGEN_STRONG_INLINE short int Eigen::internal::predux_mul(const Packet8s & a)
```

AST · строки 1547–1556

```
1549 Объявляет — Packet8s pair, quad, octo;
1551 Записывает в pair значение vec_mul(a, vec_sld(a, a, 8))
1552 Записывает в quad значение vec_mul(pair, vec_sld(pair, pair, 4))
1553 Записывает в octo значение vec_mul(quad, vec_sld(quad, quad, 2))
1555 Возвращает pfirst(octo)
```

<a id="sym-1792809"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1558 · function

```
EIGEN_STRONG_INLINE unsigned short int Eigen::internal::predux_mul(const Packet8us & a)
```

AST · строки 1558–1567

```
1560 Объявляет — Packet8us pair, quad, octo;
1562 Записывает в pair значение vec_mul(a, vec_sld(a, a, 8))
1563 Записывает в quad значение vec_mul(pair, vec_sld(pair, pair, 4))
1564 Записывает в octo значение vec_mul(quad, vec_sld(quad, quad, 2))
1566 Возвращает pfirst(octo)
```

<a id="sym-1792810"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1569 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_mul(const Packet8bf & a)
```

AST · строки 1569–1575

```
1571 Объявляет — float redux_even = predux_mul<Packet4f>(Bf16ToF32Even(a));
1572 Объявляет — float redux_odd = predux_mul<Packet4f>(Bf16ToF32Odd(a));
1573 Объявляет — float f32_result = redux_even * redux_odd;
1574 Возвращает bfloat16(f32_result)
```

<a id="sym-1792811"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1578 · function

```
EIGEN_STRONG_INLINE signed char Eigen::internal::predux_mul(const Packet16c & a)
```

AST · строки 1578–1588

```
1580 Объявляет — Packet16c pair, quad, octo, result;
1582 Записывает в pair значение vec_mul(a, vec_sld(a, a, 8))
1583 Записывает в quad значение vec_mul(pair, vec_sld(pair, pair, 4))
1584 Записывает в octo значение vec_mul(quad, vec_sld(quad, quad, 2))
1585 Записывает в result значение vec_mul(octo, vec_sld(octo, octo, 1))
1587 Возвращает pfirst(result)
```

<a id="sym-1792812"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1590 · function

```
EIGEN_STRONG_INLINE unsigned char Eigen::internal::predux_mul(const Packet16uc & a)
```

AST · строки 1590–1600

```
1592 Объявляет — Packet16uc pair, quad, octo, result;
1594 Записывает в pair значение vec_mul(a, vec_sld(a, a, 8))
1595 Записывает в quad значение vec_mul(pair, vec_sld(pair, pair, 4))
1596 Записывает в octo значение vec_mul(quad, vec_sld(quad, quad, 2))
1597 Записывает в result значение vec_mul(octo, vec_sld(octo, octo, 1))
1599 Возвращает pfirst(result)
```

<a id="sym-1792813"></a>

## Eigen::internal::__UNPACK_TYPE__

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1604 · function

```
EIGEN_STRONG_INLINE Eigen::internal::__UNPACK_TYPE__(Packet)
```

Границы Ctags · строки 1604–1610

```
1606 Объявляет — Packet b, res;
1607 Записывает в b значение vec_min(a, vec_sld(a, a, 8))
1608 Записывает в res значение vec_min(b, vec_sld(b, b, 4))
1609 Возвращает pfirst(res)
```

<a id="sym-1792814"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1613 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_min(const Packet4f & a)
```

AST · строки 1613–1616

```
1615 Возвращает predux_min4<Packet4f>(a)
```

<a id="sym-1792815"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1618 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::predux_min(const Packet4i & a)
```

AST · строки 1618–1621

```
1620 Возвращает predux_min4<Packet4i>(a)
```

<a id="sym-1792816"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1623 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_min(const Packet8bf & a)
```

AST · строки 1623–1629

```
1625 Объявляет — float redux_even = predux_min<Packet4f>(Bf16ToF32Even(a));
1626 Объявляет — float redux_odd = predux_min<Packet4f>(Bf16ToF32Odd(a));
1627 Объявляет — float f32_result = (std::min)(redux_even, redux_odd);
1628 Возвращает bfloat16(f32_result)
```

<a id="sym-1792817"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1631 · function

```
EIGEN_STRONG_INLINE short int Eigen::internal::predux_min(const Packet8s & a)
```

AST · строки 1631–1644

```
1633 Объявляет — Packet8s pair, quad, octo;
1636 Записывает в pair значение vec_min(a, vec_sld(a, a, 8))
1639 Записывает в quad значение vec_min(pair, vec_sld(pair, pair, 4))
1642 Записывает в octo значение vec_min(quad, vec_sld(quad, quad, 2))
1643 Возвращает pfirst(octo)
```

<a id="sym-1792818"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1646 · function

```
EIGEN_STRONG_INLINE unsigned short int Eigen::internal::predux_min(const Packet8us & a)
```

AST · строки 1646–1659

```
1648 Объявляет — Packet8us pair, quad, octo;
1651 Записывает в pair значение vec_min(a, vec_sld(a, a, 8))
1654 Записывает в quad значение vec_min(pair, vec_sld(pair, pair, 4))
1657 Записывает в octo значение vec_min(quad, vec_sld(quad, quad, 2))
1658 Возвращает pfirst(octo)
```

<a id="sym-1792819"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1661 · function

```
EIGEN_STRONG_INLINE signed char Eigen::internal::predux_min(const Packet16c & a)
```

AST · строки 1661–1671

```
1663 Объявляет — Packet16c pair, quad, octo, result;
1665 Записывает в pair значение vec_min(a, vec_sld(a, a, 8))
1666 Записывает в quad значение vec_min(pair, vec_sld(pair, pair, 4))
1667 Записывает в octo значение vec_min(quad, vec_sld(quad, quad, 2))
1668 Записывает в result значение vec_min(octo, vec_sld(octo, octo, 1))
1670 Возвращает pfirst(result)
```

<a id="sym-1792820"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1673 · function

```
EIGEN_STRONG_INLINE unsigned char Eigen::internal::predux_min(const Packet16uc & a)
```

AST · строки 1673–1683

```
1675 Объявляет — Packet16uc pair, quad, octo, result;
1677 Записывает в pair значение vec_min(a, vec_sld(a, a, 8))
1678 Записывает в quad значение vec_min(pair, vec_sld(pair, pair, 4))
1679 Записывает в octo значение vec_min(quad, vec_sld(quad, quad, 2))
1680 Записывает в result значение vec_min(octo, vec_sld(octo, octo, 1))
1682 Возвращает pfirst(result)
```

<a id="sym-1792821"></a>

## Eigen::internal::__UNPACK_TYPE__

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1685 · function

```
EIGEN_STRONG_INLINE Eigen::internal::__UNPACK_TYPE__(Packet)
```

Границы Ctags · строки 1685–1691

```
1687 Объявляет — Packet b, res;
1688 Записывает в b значение vec_max(a, vec_sld(a, a, 8))
1689 Записывает в res значение vec_max(b, vec_sld(b, b, 4))
1690 Возвращает pfirst(res)
```

<a id="sym-1792822"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1693 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_max(const Packet4f & a)
```

AST · строки 1693–1696

```
1695 Возвращает predux_max4<Packet4f>(a)
```

<a id="sym-1792823"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1698 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::predux_max(const Packet4i & a)
```

AST · строки 1698–1701

```
1700 Возвращает predux_max4<Packet4i>(a)
```

<a id="sym-1792824"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1703 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_max(const Packet8bf & a)
```

AST · строки 1703–1709

```
1705 Объявляет — float redux_even = predux_max<Packet4f>(Bf16ToF32Even(a));
1706 Объявляет — float redux_odd = predux_max<Packet4f>(Bf16ToF32Odd(a));
1707 Объявляет — float f32_result = (std::max)(redux_even, redux_odd);
1708 Возвращает bfloat16(f32_result)
```

<a id="sym-1792825"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1711 · function

```
EIGEN_STRONG_INLINE short int Eigen::internal::predux_max(const Packet8s & a)
```

AST · строки 1711–1724

```
1713 Объявляет — Packet8s pair, quad, octo;
1716 Записывает в pair значение vec_max(a, vec_sld(a, a, 8))
1719 Записывает в quad значение vec_max(pair, vec_sld(pair, pair, 4))
1722 Записывает в octo значение vec_max(quad, vec_sld(quad, quad, 2))
1723 Возвращает pfirst(octo)
```

<a id="sym-1792826"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1726 · function

```
EIGEN_STRONG_INLINE unsigned short int Eigen::internal::predux_max(const Packet8us & a)
```

AST · строки 1726–1739

```
1728 Объявляет — Packet8us pair, quad, octo;
1731 Записывает в pair значение vec_max(a, vec_sld(a, a, 8))
1734 Записывает в quad значение vec_max(pair, vec_sld(pair, pair, 4))
1737 Записывает в octo значение vec_max(quad, vec_sld(quad, quad, 2))
1738 Возвращает pfirst(octo)
```

<a id="sym-1792827"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1741 · function

```
EIGEN_STRONG_INLINE signed char Eigen::internal::predux_max(const Packet16c & a)
```

AST · строки 1741–1751

```
1743 Объявляет — Packet16c pair, quad, octo, result;
1745 Записывает в pair значение vec_max(a, vec_sld(a, a, 8))
1746 Записывает в quad значение vec_max(pair, vec_sld(pair, pair, 4))
1747 Записывает в octo значение vec_max(quad, vec_sld(quad, quad, 2))
1748 Записывает в result значение vec_max(octo, vec_sld(octo, octo, 1))
1750 Возвращает pfirst(result)
```

<a id="sym-1792828"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1753 · function

```
EIGEN_STRONG_INLINE unsigned char Eigen::internal::predux_max(const Packet16uc & a)
```

AST · строки 1753–1763

```
1755 Объявляет — Packet16uc pair, quad, octo, result;
1757 Записывает в pair значение vec_max(a, vec_sld(a, a, 8))
1758 Записывает в quad значение vec_max(pair, vec_sld(pair, pair, 4))
1759 Записывает в octo значение vec_max(quad, vec_sld(quad, quad, 2))
1760 Записывает в result значение vec_max(octo, vec_sld(octo, octo, 1))
1762 Возвращает pfirst(result)
```

<a id="sym-1792829"></a>

## Eigen::internal::predux_any

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1765 · function

```
EIGEN_STRONG_INLINE bool Eigen::internal::predux_any(const Packet4f & x)
```

AST · строки 1765–1768

```
1767 Возвращает vec_any_ne(x, pzero(x))
```

<a id="sym-1792830"></a>

## Eigen::internal::ptranpose_common

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1771 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranpose_common(PacketBlock<T,4> & kernel)
```

AST · строки 1771–1781

```
1772 Объявляет — T t0, t1, t2, t3;
1773 Записывает в t0 значение vec_mergeh(kernel.packet[0], kernel.packet[2])
1774 Записывает в t1 значение vec_mergel(kernel.packet[0], kernel.packet[2])
1775 Записывает в t2 значение vec_mergeh(kernel.packet[1], kernel.packet[3])
1776 Записывает в t3 значение vec_mergel(kernel.packet[1], kernel.packet[3])
1777 Записывает в kernel.packet[0] значение vec_mergeh(t0, t2)
1778 Записывает в kernel.packet[1] значение vec_mergel(t0, t2)
1779 Записывает в kernel.packet[2] значение vec_mergeh(t1, t3)
1780 Записывает в kernel.packet[3] значение vec_mergel(t1, t3)
```

<a id="sym-1792831"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1784 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet4f,4> & kernel)
```

AST · строки 1784–1786

```
1785 Вызывает ptranpose_common<Packet4f>(kernel)
```

<a id="sym-1792832"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1789 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet4i,4> & kernel)
```

AST · строки 1789–1791

```
1790 Вызывает ptranpose_common<Packet4i>(kernel)
```

<a id="sym-1792833"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1794 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8s,4> & kernel)
```

AST · строки 1794–1804

```
1795 Объявляет — Packet8s t0, t1, t2, t3;
1796 Записывает в t0 значение vec_mergeh(kernel.packet[0], kernel.packet[2])
1797 Записывает в t1 значение vec_mergel(kernel.packet[0], kernel.packet[2])
1798 Записывает в t2 значение vec_mergeh(kernel.packet[1], kernel.packet[3])
1799 Записывает в t3 значение vec_mergel(kernel.packet[1], kernel.packet[3])
1800 Записывает в kernel.packet[0] значение vec_mergeh(t0, t2)
1801 Записывает в kernel.packet[1] значение vec_mergel(t0, t2)
1802 Записывает в kernel.packet[2] значение vec_mergeh(t1, t3)
1803 Записывает в kernel.packet[3] значение vec_mergel(t1, t3)
```

<a id="sym-1792834"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1807 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8us,4> & kernel)
```

AST · строки 1807–1817

```
1808 Объявляет — Packet8us t0, t1, t2, t3;
1809 Записывает в t0 значение vec_mergeh(kernel.packet[0], kernel.packet[2])
1810 Записывает в t1 значение vec_mergel(kernel.packet[0], kernel.packet[2])
1811 Записывает в t2 значение vec_mergeh(kernel.packet[1], kernel.packet[3])
1812 Записывает в t3 значение vec_mergel(kernel.packet[1], kernel.packet[3])
1813 Записывает в kernel.packet[0] значение vec_mergeh(t0, t2)
1814 Записывает в kernel.packet[1] значение vec_mergel(t0, t2)
1815 Записывает в kernel.packet[2] значение vec_mergeh(t1, t3)
1816 Записывает в kernel.packet[3] значение vec_mergel(t1, t3)
```

<a id="sym-1792835"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1821 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8bf,4> & kernel)
```

AST · строки 1821–1832

```
1822 Объявляет — Packet8us t0, t1, t2, t3;
1824 Записывает в t0 значение vec_mergeh(kernel.packet[0].m_val, kernel.packet[2].m_val)
1825 Записывает в t1 значение vec_mergel(kernel.packet[0].m_val, kernel.packet[2].m_val)
1826 Записывает в t2 значение vec_mergeh(kernel.packet[1].m_val, kernel.packet[3].m_val)
1827 Записывает в t3 значение vec_mergel(kernel.packet[1].m_val, kernel.packet[3].m_val)
1828 Записывает в kernel.packet[0] значение vec_mergeh(t0, t2)
1829 Записывает в kernel.packet[1] значение vec_mergel(t0, t2)
1830 Записывает в kernel.packet[2] значение vec_mergeh(t1, t3)
1831 Записывает в kernel.packet[3] значение vec_mergel(t1, t3)
```

<a id="sym-1792836"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1835 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet16c,4> & kernel)
```

AST · строки 1835–1845

```
1836 Объявляет — Packet16c t0, t1, t2, t3;
1837 Записывает в t0 значение vec_mergeh(kernel.packet[0], kernel.packet[2])
1838 Записывает в t1 значение vec_mergel(kernel.packet[0], kernel.packet[2])
1839 Записывает в t2 значение vec_mergeh(kernel.packet[1], kernel.packet[3])
1840 Записывает в t3 значение vec_mergel(kernel.packet[1], kernel.packet[3])
1841 Записывает в kernel.packet[0] значение vec_mergeh(t0, t2)
1842 Записывает в kernel.packet[1] значение vec_mergel(t0, t2)
1843 Записывает в kernel.packet[2] значение vec_mergeh(t1, t3)
1844 Записывает в kernel.packet[3] значение vec_mergel(t1, t3)
```

<a id="sym-1792837"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1849 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet16uc,4> & kernel)
```

AST · строки 1849–1859

```
1850 Объявляет — Packet16uc t0, t1, t2, t3;
1851 Записывает в t0 значение vec_mergeh(kernel.packet[0], kernel.packet[2])
1852 Записывает в t1 значение vec_mergel(kernel.packet[0], kernel.packet[2])
1853 Записывает в t2 значение vec_mergeh(kernel.packet[1], kernel.packet[3])
1854 Записывает в t3 значение vec_mergel(kernel.packet[1], kernel.packet[3])
1855 Записывает в kernel.packet[0] значение vec_mergeh(t0, t2)
1856 Записывает в kernel.packet[1] значение vec_mergel(t0, t2)
1857 Записывает в kernel.packet[2] значение vec_mergeh(t1, t3)
1858 Записывает в kernel.packet[3] значение vec_mergel(t1, t3)
```

<a id="sym-1792838"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1862 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8s,8> & kernel)
```

AST · строки 1862–1890

```
1863 Объявляет — Packet8s v[8], sum[8];
1865 Записывает в v[0] значение vec_mergeh(kernel.packet[0], kernel.packet[4])
1866 Записывает в v[1] значение vec_mergel(kernel.packet[0], kernel.packet[4])
1867 Записывает в v[2] значение vec_mergeh(kernel.packet[1], kernel.packet[5])
1868 Записывает в v[3] значение vec_mergel(kernel.packet[1], kernel.packet[5])
1869 Записывает в v[4] значение vec_mergeh(kernel.packet[2], kernel.packet[6])
1870 Записывает в v[5] значение vec_mergel(kernel.packet[2], kernel.packet[6])
1871 Записывает в v[6] значение vec_mergeh(kernel.packet[3], kernel.packet[7])
1872 Записывает в v[7] значение vec_mergel(kernel.packet[3], kernel.packet[7])
1873 Записывает в sum[0] значение vec_mergeh(v[0], v[4])
1874 Записывает в sum[1] значение vec_mergel(v[0], v[4])
1875 Записывает в sum[2] значение vec_mergeh(v[1], v[5])
1876 Записывает в sum[3] значение vec_mergel(v[1], v[5])
1877 Записывает в sum[4] значение vec_mergeh(v[2], v[6])
1878 Записывает в sum[5] значение vec_mergel(v[2], v[6])
1879 Записывает в sum[6] значение vec_mergeh(v[3], v[7])
1880 Записывает в sum[7] значение vec_mergel(v[3], v[7])
1882 Записывает в kernel.packet[0] значение vec_mergeh(sum[0], sum[4])
1883 Записывает в kernel.packet[1] значение vec_mergel(sum[0], sum[4])
1884 Записывает в kernel.packet[2] значение vec_mergeh(sum[1], sum[5])
1885 Записывает в kernel.packet[3] значение vec_mergel(sum[1], sum[5])
1886 Записывает в kernel.packet[4] значение vec_mergeh(sum[2], sum[6])
1887 Записывает в kernel.packet[5] значение vec_mergel(sum[2], sum[6])
1888 Записывает в kernel.packet[6] значение vec_mergeh(sum[3], sum[7])
1889 Записывает в kernel.packet[7] значение vec_mergel(sum[3], sum[7])
```

<a id="sym-1792839"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1893 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8us,8> & kernel)
```

AST · строки 1893–1921

```
1894 Объявляет — Packet8us v[8], sum[8];
1896 Записывает в v[0] значение vec_mergeh(kernel.packet[0], kernel.packet[4])
1897 Записывает в v[1] значение vec_mergel(kernel.packet[0], kernel.packet[4])
1898 Записывает в v[2] значение vec_mergeh(kernel.packet[1], kernel.packet[5])
1899 Записывает в v[3] значение vec_mergel(kernel.packet[1], kernel.packet[5])
1900 Записывает в v[4] значение vec_mergeh(kernel.packet[2], kernel.packet[6])
1901 Записывает в v[5] значение vec_mergel(kernel.packet[2], kernel.packet[6])
1902 Записывает в v[6] значение vec_mergeh(kernel.packet[3], kernel.packet[7])
1903 Записывает в v[7] значение vec_mergel(kernel.packet[3], kernel.packet[7])
1904 Записывает в sum[0] значение vec_mergeh(v[0], v[4])
1905 Записывает в sum[1] значение vec_mergel(v[0], v[4])
1906 Записывает в sum[2] значение vec_mergeh(v[1], v[5])
1907 Записывает в sum[3] значение vec_mergel(v[1], v[5])
1908 Записывает в sum[4] значение vec_mergeh(v[2], v[6])
1909 Записывает в sum[5] значение vec_mergel(v[2], v[6])
1910 Записывает в sum[6] значение vec_mergeh(v[3], v[7])
1911 Записывает в sum[7] значение vec_mergel(v[3], v[7])
1913 Записывает в kernel.packet[0] значение vec_mergeh(sum[0], sum[4])
1914 Записывает в kernel.packet[1] значение vec_mergel(sum[0], sum[4])
1915 Записывает в kernel.packet[2] значение vec_mergeh(sum[1], sum[5])
1916 Записывает в kernel.packet[3] значение vec_mergel(sum[1], sum[5])
1917 Записывает в kernel.packet[4] значение vec_mergeh(sum[2], sum[6])
1918 Записывает в kernel.packet[5] значение vec_mergel(sum[2], sum[6])
1919 Записывает в kernel.packet[6] значение vec_mergeh(sum[3], sum[7])
1920 Записывает в kernel.packet[7] значение vec_mergel(sum[3], sum[7])
```

<a id="sym-1792840"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1924 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet8bf,8> & kernel)
```

AST · строки 1924–1952

```
1925 Объявляет — Packet8bf v[8], sum[8];
1927 Записывает в v[0] значение vec_mergeh(kernel.packet[0].m_val, kernel.packet[4].m_val)
1928 Записывает в v[1] значение vec_mergel(kernel.packet[0].m_val, kernel.packet[4].m_val)
1929 Записывает в v[2] значение vec_mergeh(kernel.packet[1].m_val, kernel.packet[5].m_val)
1930 Записывает в v[3] значение vec_mergel(kernel.packet[1].m_val, kernel.packet[5].m_val)
1931 Записывает в v[4] значение vec_mergeh(kernel.packet[2].m_val, kernel.packet[6].m_val)
1932 Записывает в v[5] значение vec_mergel(kernel.packet[2].m_val, kernel.packet[6].m_val)
1933 Записывает в v[6] значение vec_mergeh(kernel.packet[3].m_val, kernel.packet[7].m_val)
1934 Записывает в v[7] значение vec_mergel(kernel.packet[3].m_val, kernel.packet[7].m_val)
1935 Записывает в sum[0] значение vec_mergeh(v[0].m_val, v[4].m_val)
1936 Записывает в sum[1] значение vec_mergel(v[0].m_val, v[4].m_val)
1937 Записывает в sum[2] значение vec_mergeh(v[1].m_val, v[5].m_val)
1938 Записывает в sum[3] значение vec_mergel(v[1].m_val, v[5].m_val)
1939 Записывает в sum[4] значение vec_mergeh(v[2].m_val, v[6].m_val)
1940 Записывает в sum[5] значение vec_mergel(v[2].m_val, v[6].m_val)
1941 Записывает в sum[6] значение vec_mergeh(v[3].m_val, v[7].m_val)
1942 Записывает в sum[7] значение vec_mergel(v[3].m_val, v[7].m_val)
1944 Записывает в kernel.packet[0] значение vec_mergeh(sum[0].m_val, sum[4].m_val)
1945 Записывает в kernel.packet[1] значение vec_mergel(sum[0].m_val, sum[4].m_val)
1946 Записывает в kernel.packet[2] значение vec_mergeh(sum[1].m_val, sum[5].m_val)
1947 Записывает в kernel.packet[3] значение vec_mergel(sum[1].m_val, sum[5].m_val)
1948 Записывает в kernel.packet[4] значение vec_mergeh(sum[2].m_val, sum[6].m_val)
1949 Записывает в kernel.packet[5] значение vec_mergel(sum[2].m_val, sum[6].m_val)
1950 Записывает в kernel.packet[6] значение vec_mergeh(sum[3].m_val, sum[7].m_val)
1951 Записывает в kernel.packet[7] значение vec_mergel(sum[3].m_val, sum[7].m_val)
```

<a id="sym-1792841"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 1955 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet16c,16> & kernel)
```

AST · строки 1955–2025

```
1956 Объявляет — Packet16c step1[16], step2[16], step3[16];
1958 Записывает в step1[0] значение vec_mergeh(kernel.packet[0], kernel.packet[8])
1959 Записывает в step1[1] значение vec_mergel(kernel.packet[0], kernel.packet[8])
1960 Записывает в step1[2] значение vec_mergeh(kernel.packet[1], kernel.packet[9])
1961 Записывает в step1[3] значение vec_mergel(kernel.packet[1], kernel.packet[9])
1962 Записывает в step1[4] значение vec_mergeh(kernel.packet[2], kernel.packet[10])
1963 Записывает в step1[5] значение vec_mergel(kernel.packet[2], kernel.packet[10])
1964 Записывает в step1[6] значение vec_mergeh(kernel.packet[3], kernel.packet[11])
1965 Записывает в step1[7] значение vec_mergel(kernel.packet[3], kernel.packet[11])
1966 Записывает в step1[8] значение vec_mergeh(kernel.packet[4], kernel.packet[12])
1967 Записывает в step1[9] значение vec_mergel(kernel.packet[4], kernel.packet[12])
1968 Записывает в step1[10] значение vec_mergeh(kernel.packet[5], kernel.packet[13])
1969 Записывает в step1[11] значение vec_mergel(kernel.packet[5], kernel.packet[13])
1970 Записывает в step1[12] значение vec_mergeh(kernel.packet[6], kernel.packet[14])
1971 Записывает в step1[13] значение vec_mergel(kernel.packet[6], kernel.packet[14])
1972 Записывает в step1[14] значение vec_mergeh(kernel.packet[7], kernel.packet[15])
1973 Записывает в step1[15] значение vec_mergel(kernel.packet[7], kernel.packet[15])
1975 Записывает в step2[0] значение vec_mergeh(step1[0], step1[8])
1976 Записывает в step2[1] значение vec_mergel(step1[0], step1[8])
1977 Записывает в step2[2] значение vec_mergeh(step1[1], step1[9])
1978 Записывает в step2[3] значение vec_mergel(step1[1], step1[9])
1979 Записывает в step2[4] значение vec_mergeh(step1[2], step1[10])
1980 Записывает в step2[5] значение vec_mergel(step1[2], step1[10])
1981 Записывает в step2[6] значение vec_mergeh(step1[3], step1[11])
1982 Записывает в step2[7] значение vec_mergel(step1[3], step1[11])
1983 Записывает в step2[8] значение vec_mergeh(step1[4], step1[12])
1984 Записывает в step2[9] значение vec_mergel(step1[4], step1[12])
1985 Записывает в step2[10] значение vec_mergeh(step1[5], step1[13])
1986 Записывает в step2[11] значение vec_mergel(step1[5], step1[13])
1987 Записывает в step2[12] значение vec_mergeh(step1[6], step1[14])
1988 Записывает в step2[13] значение vec_mergel(step1[6], step1[14])
1989 Записывает в step2[14] значение vec_mergeh(step1[7], step1[15])
1990 Записывает в step2[15] значение vec_mergel(step1[7], step1[15])
1992 Записывает в step3[0] значение vec_mergeh(step2[0], step2[8])
1993 Записывает в step3[1] значение vec_mergel(step2[0], step2[8])
1994 Записывает в step3[2] значение vec_mergeh(step2[1], step2[9])
1995 Записывает в step3[3] значение vec_mergel(step2[1], step2[9])
1996 Записывает в step3[4] значение vec_mergeh(step2[2], step2[10])
1997 Записывает в step3[5] значение vec_mergel(step2[2], step2[10])
1998 Записывает в step3[6] значение vec_mergeh(step2[3], step2[11])
1999 Записывает в step3[7] значение vec_mergel(step2[3], step2[11])
2000 Записывает в step3[8] значение vec_mergeh(step2[4], step2[12])
2001 Записывает в step3[9] значение vec_mergel(step2[4], step2[12])
2002 Записывает в step3[10] значение vec_mergeh(step2[5], step2[13])
2003 Записывает в step3[11] значение vec_mergel(step2[5], step2[13])
2004 Записывает в step3[12] значение vec_mergeh(step2[6], step2[14])
2005 Записывает в step3[13] значение vec_mergel(step2[6], step2[14])
2006 Записывает в step3[14] значение vec_mergeh(step2[7], step2[15])
2007 Записывает в step3[15] значение vec_mergel(step2[7], step2[15])
2009 Записывает в kernel.packet[0] значение vec_mergeh(step3[0], step3[8])
2010 Записывает в kernel.packet[1] значение vec_mergel(step3[0], step3[8])
2011 Записывает в kernel.packet[2] значение vec_mergeh(step3[1], step3[9])
2012 Записывает в kernel.packet[3] значение vec_mergel(step3[1], step3[9])
2013 Записывает в kernel.packet[4] значение vec_mergeh(step3[2], step3[10])
2014 Записывает в kernel.packet[5] значение vec_mergel(step3[2], step3[10])
2015 Записывает в kernel.packet[6] значение vec_mergeh(step3[3], step3[11])
2016 Записывает в kernel.packet[7] значение vec_mergel(step3[3], step3[11])
2017 Записывает в kernel.packet[8] значение vec_mergeh(step3[4], step3[12])
2018 Записывает в kernel.packet[9] значение vec_mergel(step3[4], step3[12])
2019 Записывает в kernel.packet[10] значение vec_mergeh(step3[5], step3[13])
2020 Записывает в kernel.packet[11] значение vec_mergel(step3[5], step3[13])
2021 Записывает в kernel.packet[12] значение vec_mergeh(step3[6], step3[14])
2022 Записывает в kernel.packet[13] значение vec_mergel(step3[6], step3[14])
2023 Записывает в kernel.packet[14] значение vec_mergeh(step3[7], step3[15])
2024 Записывает в kernel.packet[15] значение vec_mergel(step3[7], step3[15])
```

<a id="sym-1792842"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2028 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet16uc,16> & kernel)
```

AST · строки 2028–2098

```
2029 Объявляет — Packet16uc step1[16], step2[16], step3[16];
2031 Записывает в step1[0] значение vec_mergeh(kernel.packet[0], kernel.packet[8])
2032 Записывает в step1[1] значение vec_mergel(kernel.packet[0], kernel.packet[8])
2033 Записывает в step1[2] значение vec_mergeh(kernel.packet[1], kernel.packet[9])
2034 Записывает в step1[3] значение vec_mergel(kernel.packet[1], kernel.packet[9])
2035 Записывает в step1[4] значение vec_mergeh(kernel.packet[2], kernel.packet[10])
2036 Записывает в step1[5] значение vec_mergel(kernel.packet[2], kernel.packet[10])
2037 Записывает в step1[6] значение vec_mergeh(kernel.packet[3], kernel.packet[11])
2038 Записывает в step1[7] значение vec_mergel(kernel.packet[3], kernel.packet[11])
2039 Записывает в step1[8] значение vec_mergeh(kernel.packet[4], kernel.packet[12])
2040 Записывает в step1[9] значение vec_mergel(kernel.packet[4], kernel.packet[12])
2041 Записывает в step1[10] значение vec_mergeh(kernel.packet[5], kernel.packet[13])
2042 Записывает в step1[11] значение vec_mergel(kernel.packet[5], kernel.packet[13])
2043 Записывает в step1[12] значение vec_mergeh(kernel.packet[6], kernel.packet[14])
2044 Записывает в step1[13] значение vec_mergel(kernel.packet[6], kernel.packet[14])
2045 Записывает в step1[14] значение vec_mergeh(kernel.packet[7], kernel.packet[15])
2046 Записывает в step1[15] значение vec_mergel(kernel.packet[7], kernel.packet[15])
2048 Записывает в step2[0] значение vec_mergeh(step1[0], step1[8])
2049 Записывает в step2[1] значение vec_mergel(step1[0], step1[8])
2050 Записывает в step2[2] значение vec_mergeh(step1[1], step1[9])
2051 Записывает в step2[3] значение vec_mergel(step1[1], step1[9])
2052 Записывает в step2[4] значение vec_mergeh(step1[2], step1[10])
2053 Записывает в step2[5] значение vec_mergel(step1[2], step1[10])
2054 Записывает в step2[6] значение vec_mergeh(step1[3], step1[11])
2055 Записывает в step2[7] значение vec_mergel(step1[3], step1[11])
2056 Записывает в step2[8] значение vec_mergeh(step1[4], step1[12])
2057 Записывает в step2[9] значение vec_mergel(step1[4], step1[12])
2058 Записывает в step2[10] значение vec_mergeh(step1[5], step1[13])
2059 Записывает в step2[11] значение vec_mergel(step1[5], step1[13])
2060 Записывает в step2[12] значение vec_mergeh(step1[6], step1[14])
2061 Записывает в step2[13] значение vec_mergel(step1[6], step1[14])
2062 Записывает в step2[14] значение vec_mergeh(step1[7], step1[15])
2063 Записывает в step2[15] значение vec_mergel(step1[7], step1[15])
2065 Записывает в step3[0] значение vec_mergeh(step2[0], step2[8])
2066 Записывает в step3[1] значение vec_mergel(step2[0], step2[8])
2067 Записывает в step3[2] значение vec_mergeh(step2[1], step2[9])
2068 Записывает в step3[3] значение vec_mergel(step2[1], step2[9])
2069 Записывает в step3[4] значение vec_mergeh(step2[2], step2[10])
2070 Записывает в step3[5] значение vec_mergel(step2[2], step2[10])
2071 Записывает в step3[6] значение vec_mergeh(step2[3], step2[11])
2072 Записывает в step3[7] значение vec_mergel(step2[3], step2[11])
2073 Записывает в step3[8] значение vec_mergeh(step2[4], step2[12])
2074 Записывает в step3[9] значение vec_mergel(step2[4], step2[12])
2075 Записывает в step3[10] значение vec_mergeh(step2[5], step2[13])
2076 Записывает в step3[11] значение vec_mergel(step2[5], step2[13])
2077 Записывает в step3[12] значение vec_mergeh(step2[6], step2[14])
2078 Записывает в step3[13] значение vec_mergel(step2[6], step2[14])
2079 Записывает в step3[14] значение vec_mergeh(step2[7], step2[15])
2080 Записывает в step3[15] значение vec_mergel(step2[7], step2[15])
2082 Записывает в kernel.packet[0] значение vec_mergeh(step3[0], step3[8])
2083 Записывает в kernel.packet[1] значение vec_mergel(step3[0], step3[8])
2084 Записывает в kernel.packet[2] значение vec_mergeh(step3[1], step3[9])
2085 Записывает в kernel.packet[3] значение vec_mergel(step3[1], step3[9])
2086 Записывает в kernel.packet[4] значение vec_mergeh(step3[2], step3[10])
2087 Записывает в kernel.packet[5] значение vec_mergel(step3[2], step3[10])
2088 Записывает в kernel.packet[6] значение vec_mergeh(step3[3], step3[11])
2089 Записывает в kernel.packet[7] значение vec_mergel(step3[3], step3[11])
2090 Записывает в kernel.packet[8] значение vec_mergeh(step3[4], step3[12])
2091 Записывает в kernel.packet[9] значение vec_mergel(step3[4], step3[12])
2092 Записывает в kernel.packet[10] значение vec_mergeh(step3[5], step3[13])
2093 Записывает в kernel.packet[11] значение vec_mergel(step3[5], step3[13])
2094 Записывает в kernel.packet[12] значение vec_mergeh(step3[6], step3[14])
2095 Записывает в kernel.packet[13] значение vec_mergel(step3[6], step3[14])
2096 Записывает в kernel.packet[14] значение vec_mergeh(step3[7], step3[15])
2097 Записывает в kernel.packet[15] значение vec_mergel(step3[7], step3[15])
```

<a id="sym-1792843"></a>

## Eigen::internal::pblend4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2101 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::pblend4(const Selector<4> & ifPacket,const Packet & thenPacket,const Packet & elsePacket)
```

AST · строки 2101–2105

```
2102 Объявляет — Packet4ui select = { ifPacket.select[0], ifPacket.select[1], ifPacket.select[2], ifPacket.select[3] };
2103 Объявляет — Packet4ui mask = reinterpret_cast<Packet4ui>(vec_cmpeq(reinterpret_cast<Packet4ui>(select), reinterpret_cast<Packet4ui>(p4i_ONE)));
2104 Возвращает vec_sel(elsePacket, thenPacket, mask)
```

<a id="sym-1792844"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2107 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pblend(const Selector<4> & ifPacket,const Packet4i & thenPacket,const Packet4i & elsePacket)
```

AST · строки 2107–2109

```
2108 Возвращает pblend4<Packet4i>(ifPacket, thenPacket, elsePacket)
```

<a id="sym-1792845"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2111 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pblend(const Selector<4> & ifPacket,const Packet4f & thenPacket,const Packet4f & elsePacket)
```

AST · строки 2111–2113

```
2112 Возвращает pblend4<Packet4f>(ifPacket, thenPacket, elsePacket)
```

<a id="sym-1792846"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2115 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pblend(const Selector<8> & ifPacket,const Packet8s & thenPacket,const Packet8s & elsePacket)
```

AST · строки 2115–2121

```
2116 Объявляет — Packet8us select = { ifPacket.select[0], ifPacket.select[1], ifPacket.select[2], ifPacket.select[3], ifPacket.select[4], ifPacket.select[5], ifPacket.select[6], ifPacket.select[7] };
2118 Объявляет — Packet8us mask = reinterpret_cast<Packet8us>(vec_cmpeq(select, p8us_ONE));
2119 Объявляет — Packet8s result = vec_sel(elsePacket, thenPacket, mask);
2120 Возвращает result
```

<a id="sym-1792847"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2123 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pblend(const Selector<8> & ifPacket,const Packet8us & thenPacket,const Packet8us & elsePacket)
```

AST · строки 2123–2128

```
2124 Объявляет — Packet8us select = { ifPacket.select[0], ifPacket.select[1], ifPacket.select[2], ifPacket.select[3], ifPacket.select[4], ifPacket.select[5], ifPacket.select[6], ifPacket.select[7] };
2126 Объявляет — Packet8us mask = reinterpret_cast<Packet8us>(vec_cmpeq(reinterpret_cast<Packet8us>(select), p8us_ONE));
2127 Возвращает vec_sel(elsePacket, thenPacket, mask)
```

<a id="sym-1792848"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2130 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pblend(const Selector<8> & ifPacket,const Packet8bf & thenPacket,const Packet8bf & elsePacket)
```

AST · строки 2130–2132

```
2131 Возвращает pblend<Packet8us>(ifPacket, thenPacket, elsePacket)
```

<a id="sym-1792849"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2134 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pblend(const Selector<16> & ifPacket,const Packet16c & thenPacket,const Packet16c & elsePacket)
```

AST · строки 2134–2142

```
2135 Объявляет — Packet16uc select = { ifPacket.select[0], ifPacket.select[1], ifPacket.select[2], ifPacket.select[3], ifPacket.select[4], ifPacket.select[5], ifPacket.select[6], ifPacket.select[7], ifPacket.select[8], ifPacket.select[9], ifPacket.select[10], ifPacket.select[11], ifPacket.select[12], ifPacket.select[13], ifPacket.select[14], ifPacket.select[15] };
2140 Объявляет — Packet16uc mask = reinterpret_cast<Packet16uc>(vec_cmpeq(reinterpret_cast<Packet16uc>(select), p16uc_ONE));
2141 Возвращает vec_sel(elsePacket, thenPacket, mask)
```

<a id="sym-1792850"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2144 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pblend(const Selector<16> & ifPacket,const Packet16uc & thenPacket,const Packet16uc & elsePacket)
```

AST · строки 2144–2152

```
2145 Объявляет — Packet16uc select = { ifPacket.select[0], ifPacket.select[1], ifPacket.select[2], ifPacket.select[3], ifPacket.select[4], ifPacket.select[5], ifPacket.select[6], ifPacket.select[7], ifPacket.select[8], ifPacket.select[9], ifPacket.select[10], ifPacket.select[11], ifPacket.select[12], ifPacket.select[13], ifPacket.select[14], ifPacket.select[15] };
2150 Объявляет — Packet16uc mask = reinterpret_cast<Packet16uc>(vec_cmpeq(reinterpret_cast<Packet16uc>(select), p16uc_ONE));
2151 Возвращает vec_sel(elsePacket, thenPacket, mask)
```

<a id="sym-1792851"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2190 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet4f & a)
```

Возвращает результат vec_cts с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2190–2192

```
2191 Возвращает vec_cts(a,0)
```

<a id="sym-1792852"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2194 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcast(const Packet4f & a)
```

Возвращает результат vec_ctu с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2194–2196

```
2195 Возвращает vec_ctu(a,0)
```

<a id="sym-1792853"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2198 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet4i & a)
```

Возвращает результат vec_ctf с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2198–2200

```
2199 Возвращает vec_ctf(a,0)
```

<a id="sym-1792854"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2202 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet4ui & a)
```

Возвращает результат vec_ctf с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2202–2204

```
2203 Возвращает vec_ctf(a,0)
```

<a id="sym-1792855"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2206 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcast(const Packet8bf & a)
```

Границы Ctags с фрагментами · строки 2206–2230

```
2207 Объявляет — Packet4f float_even = Bf16ToF32Even(a);
2208 Объявляет — Packet4f float_odd = Bf16ToF32Odd(a);
2209 Объявляет — Packet4ui int_even = pcast<Packet4f, Packet4ui>(float_even);
2210 Объявляет — Packet4ui int_odd = pcast<Packet4f, Packet4ui>(float_odd);
2211 Вложенное определение — const _EIGEN_DECLARE_CONST_FAST_Packet4ui(low_mask, 0x0000FFFF);
2221 Если (vec_any_gt(int_odd, p4ui_low_mask))
2222   Записывает в overflow_selector значение vec_cmpgt(int_odd, p4ui_low_mask)
2223   Записывает в low_odd значение vec_sel(low_even, p4ui_low_mask, overflow_selector)
2226 Записывает в low_odd значение plogical_shift_left<16>(low_odd)
2228 Объявляет — Packet4ui int_final = por<Packet4ui>(low_even, low_odd);
2229 Возвращает reinterpret_cast<Packet8us>(int_final)
```

<a id="sym-1792856"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2232 · function

```
EIGEN_STRONG_INLINE Packet8bf Eigen::internal::pcast(const Packet8us & a)
```

Границы Ctags с фрагментами · строки 2232–2241

```
2234 Фрагмент с неоднозначным синтаксисом — const _EIGEN_DECLARE_CONST_FAST_Packet4ui(low_mask, 0x0000FFFF); Packet4ui int_cast = reinterpret_cast<Packet4ui>(a); Packet4ui int_even = pand<Packet4ui>(int_cast, p4ui_low_mask); Packet4ui int_odd = plogical_shift_right<16>(int_cast); Packet4f float_even = pcast<Packet4ui, Packet4f>(int_even); Packet4f float_odd = pcast<Packet4ui, Packet4f>(int_odd); return F32ToBf16(float_even, float_odd)
2240 Операция — ;
```

<a id="sym-1792857"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2244 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::preinterpret(const Packet4f & a)
```

AST · строки 2244–2246

```
2245 Возвращает reinterpret_cast<Packet4i>(a)
```

<a id="sym-1792858"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2248 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::preinterpret(const Packet4i & a)
```

AST · строки 2248–2250

```
2249 Возвращает reinterpret_cast<Packet4f>(a)
```

<a id="sym-1792859"></a>

## Eigen::internal::vec_splat_dbl

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2280 · function

```
Packet2d Eigen::internal::vec_splat_dbl(Packet2d & a)
```

Возвращает результат vec_splat с аргументами a, index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2280–2283

```
2282 Возвращает vec_splat(a, index)
```

<a id="sym-1792860"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2319 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & s,const Packet2l & v)
```

Границы Ctags · строки 2319–2328

```
2321 Объявляет — union { Packet2l v; int64_t n[2]; } vt;
2325 Записывает в vt.v значение v
2326 Операция — s << vt.n[0] << ", " << vt.n[1]
2327 Возвращает s
```

<a id="sym-1792861"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2330 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & s,const Packet2d & v)
```

Границы Ctags · строки 2330–2339

```
2332 Объявляет — union { Packet2d v; double n[2]; } vt;
2336 Записывает в vt.v значение v
2337 Операция — s << vt.n[0] << ", " << vt.n[1]
2338 Возвращает s
```

<a id="sym-1792862"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2342 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pload(const double * from)
```

Границы Ctags с фрагментами · строки 2342–2346

```
2344 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vec_xl(0, const_cast<double *>(from));
```

<a id="sym-1792863"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2348 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(double * to,const Packet2d & from)
```

AST · строки 2348–2352

```
2350 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vec_xst(from, 0, to);
```

<a id="sym-1792864"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2354 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pset1(const double & from)
```

Границы Ctags · строки 2354–2357

```
2355 Объявляет — Packet2d v = {from, from};
2356 Возвращает v
```

<a id="sym-1792865"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2359 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pset1frombits(unsigned long from)
```

AST · строки 2359–2362

```
2360 Объявляет — Packet2l v = {static_cast<long long>(from), static_cast<long long>(from)};
2361 Возвращает reinterpret_cast<Packet2d>(v)
```

<a id="sym-1792866"></a>

## Eigen::internal::pbroadcast4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2365 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pbroadcast4(const double * a,Packet2d & a0,Packet2d & a1,Packet2d & a2,Packet2d & a3)
```

AST · строки 2365–2373

```
2369 Записывает в a0 значение pset1<Packet2d>(a[0])
2370 Записывает в a1 значение pset1<Packet2d>(a[1])
2371 Записывает в a2 значение pset1<Packet2d>(a[2])
2372 Записывает в a3 значение pset1<Packet2d>(a[3])
```

<a id="sym-1792867"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2375 · function

```
EIGEN_DEVICE_FUNC Packet2d Eigen::internal::pgather(const double * from,Index stride)
```

Границы Ctags с фрагментами · строки 2375–2381

```
2377 Объявляет — EIGEN_ALIGN16 double af[2];
2378 Записывает в af[0] значение from[0*stride]
2379 Записывает в af[1] значение from[1*stride]
2380 Возвращает pload<Packet2d>(af)
```

<a id="sym-1792868"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2382 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(double * to,const Packet2d & from,Index stride)
```

AST с фрагментами · строки 2382–2388

```
2384 Объявляет — EIGEN_ALIGN16 double af[2];
2385 Вызывает pstore<double>(af, from)
2386 Записывает в to[0*stride] значение af[0]
2387 Записывает в to[1*stride] значение af[1]
```

<a id="sym-1792869"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2390 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::plset(const double & a)
```

Границы Ctags · строки 2390–2390

```
2390 Возвращает pset1<Packet2d>(a) + p2d_COUNTDOWN
```

<a id="sym-1792870"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2392 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::padd(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 2392–2392

```
2392 Возвращает a + b
```

<a id="sym-1792871"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2394 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::psub(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 2394–2394

```
2394 Возвращает a - b
```

<a id="sym-1792872"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2396 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pnegate(const Packet2d & a)
```

AST · строки 2396–2396

```
2396 Возвращает p2d_ZERO - a
```

<a id="sym-1792873"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2398 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pconj(const Packet2d & a)
```

AST · строки 2398–2398

```
2398 Возвращает a
```

<a id="sym-1792874"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2400 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmul(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vec_madd с аргументами a,b,p2d_MZERO. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2400–2400

```
2400 Возвращает vec_madd(a,b,p2d_MZERO)
```

<a id="sym-1792875"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2401 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pdiv(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vec_div с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2401–2401

```
2401 Возвращает vec_div(a,b)
```

<a id="sym-1792876"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2404 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmadd(const Packet2d & a,const Packet2d & b,const Packet2d & c)
```

Возвращает результат vec_madd с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2404–2404

```
2404 Возвращает vec_madd(a, b, c)
```

<a id="sym-1792877"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2406 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmin(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 2406–2412

```
2409 Объявляет — Packet2d ret;
2410 Операция — __asm__ ("xvcmpgedp %x0,%x1,%x2\n\txxsel %x0,%x1,%x2,%x0" : "=&wa" (ret) : "wa" (a), "wa" (b))
2411 Возвращает ret
```

<a id="sym-1792878"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2414 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmax(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 2414–2420

```
2417 Объявляет — Packet2d ret;
2418 Операция — __asm__ ("xvcmpgtdp %x0,%x2,%x1\n\txxsel %x0,%x1,%x2,%x0" : "=&wa" (ret) : "wa" (a), "wa" (b))
2419 Возвращает ret
```

<a id="sym-1792879"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2422 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_le(const Packet2d & a,const Packet2d & b)
```

AST · строки 2422–2422

```
2422 Возвращает reinterpret_cast<Packet2d>(vec_cmple(a,b))
```

<a id="sym-1792880"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2423 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_lt(const Packet2d & a,const Packet2d & b)
```

AST · строки 2423–2423

```
2423 Возвращает reinterpret_cast<Packet2d>(vec_cmplt(a,b))
```

<a id="sym-1792881"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2424 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_eq(const Packet2d & a,const Packet2d & b)
```

AST · строки 2424–2424

```
2424 Возвращает reinterpret_cast<Packet2d>(vec_cmpeq(a,b))
```

<a id="sym-1792882"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2425 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_lt_or_nan(const Packet2d & a,const Packet2d & b)
```

AST · строки 2425–2428

```
2426 Объявляет — Packet2d c = reinterpret_cast<Packet2d>(vec_cmpge(a,b));
2427 Возвращает vec_nor(c,c)
```

<a id="sym-1792883"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2430 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pand(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vec_and с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2430–2430

```
2430 Возвращает vec_and(a, b)
```

<a id="sym-1792884"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2432 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::por(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vec_or с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2432–2432

```
2432 Возвращает vec_or(a, b)
```

<a id="sym-1792885"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2434 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pxor(const Packet2d & a,const Packet2d & b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_PACKET_MATH_ALTIVEC_H
#ifdef __VSX__
```

Возвращает результат vec_xor с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2434–2434

```
2434 Возвращает vec_xor(a, b)
```

<a id="sym-1792886"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2436 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pandnot(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 2436–2436

```
2436 Возвращает vec_and(a, vec_nor(b, b))
```

<a id="sym-1792887"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2438 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pround(const Packet2d & a)
```

Границы Ctags · строки 2438–2448

```
2440 Объявляет — Packet2d t = vec_add(reinterpret_cast<Packet2d>(vec_or(vec_and(reinterpret_cast<Packet2ul>(a), p2ul_SIGN), p2ul_PREV0DOT5)), a);
2441 Объявляет — Packet2d res;
2443 Операция — __asm__("xvrdpiz %x0, %x1\n\t" : "=&wa" (res) : "wa" (t))
2447 Возвращает res
```

<a id="sym-1792888"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2449 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pceil(const Packet2d & a)
```

Возвращает результат vec_ceil с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2449–2449

```
2449 Возвращает vec_ceil(a)
```

<a id="sym-1792889"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2450 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pfloor(const Packet2d & a)
```

Возвращает результат vec_floor с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2450–2450

```
2450 Возвращает vec_floor(a)
```

<a id="sym-1792890"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2451 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::print(const Packet2d & a)
```

Границы Ctags · строки 2451–2460

```
2453 Объявляет — Packet2d res;
2455 Операция — __asm__("xvrdpic %x0, %x1\n\t" : "=&wa" (res) : "wa" (a))
2459 Возвращает res
```

<a id="sym-1792891"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2462 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::ploadu(const double * from)
```

Границы Ctags с фрагментами · строки 2462–2466

```
2464 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vec_xl(0, const_cast<double*>(from));
```

<a id="sym-1792892"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2468 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::ploaddup(const double * from)
```

AST · строки 2468–2474

```
2470 Объявляет — Packet2d p;
2471 Если ((std::ptrdiff_t(from) % 16) == 0)
2471   Записывает в p значение pload<Packet2d>(from)
2472 Иначе
2472   Записывает в p значение ploadu<Packet2d>(from)
2473 Возвращает vec_splat_dbl<0>(p)
```

<a id="sym-1792893"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2476 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(double * to,const Packet2d & from)
```

AST · строки 2476–2480

```
2478 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vec_xst(from, 0, to);
```

<a id="sym-1792894"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2482 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const double * addr)
```

Передаёт управление EIGEN_PPC_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 2482–2482

```
2482 Вызывает EIGEN_PPC_PREFETCH(addr)
```

<a id="sym-1792895"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2484 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::pfirst(const Packet2d & a)
```

AST с фрагментами · строки 2484–2484

```
2484 Объявляет — EIGEN_ALIGN16 double x[2];
2484 Вызывает pstore<double>(x, a)
2484 Возвращает x[0]
```

<a id="sym-1792896"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2486 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::preverse(const Packet2d & a)
```

AST · строки 2486–2489

```
2488 Возвращает reinterpret_cast<Packet2d>(vec_perm(reinterpret_cast<Packet16uc>(a), reinterpret_cast<Packet16uc>(a), p16uc_REVERSE64))
```

<a id="sym-1792897"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2490 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pabs(const Packet2d & a)
```

Возвращает результат vec_abs с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2490–2490

```
2490 Возвращает vec_abs(a)
```

<a id="sym-1792898"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2499 · function

```
Packet2l Eigen::internal::pcast(const Packet2d & x)
```

AST · строки 2499–2510

```
2500 Ветка препроцессора — #if EIGEN_GNUC_AT_LEAST(5, 4) || \
2502   Возвращает vec_cts(x, 0)
2503   Ветка препроцессора — #else
2504     Объявляет — double tmp[2];
2505     Вызывает memcpy(tmp, &x, sizeof(tmp))
2506     Объявляет — Packet2l l = { static_cast<long long>(tmp[0]), static_cast<long long>(tmp[1]) };
2508     Возвращает l
```

<a id="sym-1792899"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2513 · function

```
Packet2d Eigen::internal::pcast(const Packet2l & x)
```

AST · строки 2513–2519

```
2514 Объявляет — unsigned long long tmp[2];
2515 Вызывает memcpy(tmp, &x, sizeof(tmp))
2516 Объявляет — Packet2d d = { static_cast<double>(tmp[0]), static_cast<double>(tmp[1]) };
2518 Возвращает d
```

<a id="sym-1792900"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2531 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::plogical_shift_left(const Packet2l & a)
```

AST · строки 2531–2534

```
2532 Объявляет — const Packet2ul shift = { N, N };
2533 Возвращает vec_sl(a, shift)
```

<a id="sym-1792901"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2537 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::plogical_shift_right(const Packet2l & a)
```

AST · строки 2537–2540

```
2538 Объявляет — const Packet2ul shift = { N, N };
2539 Возвращает vec_sr(a, shift)
```

<a id="sym-1792902"></a>

## Eigen::internal::shift_even_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2546 · function

```
EIGEN_ALWAYS_INLINE Packet4i Eigen::internal::shift_even_left(const Packet4i & a)
```

AST · строки 2546–2555

```
2547 Объявляет — static const Packet16uc perm = { 0x14, 0x15, 0x16, 0x17, 0x00, 0x01, 0x02, 0x03, 0x1c, 0x1d, 0x1e, 0x1f, 0x08, 0x09, 0x0a, 0x0b };
2550 Ветка препроцессора — #ifdef _BIG_ENDIAN
2551   Возвращает vec_perm(p4i_ZERO, a, perm)
2552   Ветка препроцессора — #else
2553     Возвращает vec_perm(a, p4i_ZERO, perm)
```

<a id="sym-1792903"></a>

## Eigen::internal::shift_odd_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2559 · function

```
EIGEN_ALWAYS_INLINE Packet4i Eigen::internal::shift_odd_right(const Packet4i & a)
```

AST · строки 2559–2568

```
2560 Объявляет — static const Packet16uc perm = { 0x04, 0x05, 0x06, 0x07, 0x10, 0x11, 0x12, 0x13, 0x0c, 0x0d, 0x0e, 0x0f, 0x18, 0x19, 0x1a, 0x1b };
2563 Ветка препроцессора — #ifdef _BIG_ENDIAN
2564   Возвращает vec_perm(p4i_ZERO, a, perm)
2565   Ветка препроцессора — #else
2566     Возвращает vec_perm(a, p4i_ZERO, perm)
```

<a id="sym-1792904"></a>

## Eigen::internal::plogical_shift_left_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2575 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::plogical_shift_left_impl::run(const Packet2l & a)
```

AST · строки 2575–2584

```
2576 Объявляет — static const unsigned n = static_cast<unsigned>(N);
2577 Объявляет — const Packet4ui shift = {n, n, n, n};
2578 Объявляет — const Packet4i ai = reinterpret_cast<Packet4i>(a);
2579 Объявляет — static const unsigned m = static_cast<unsigned>(32 - N);
2580 Объявляет — const Packet4ui shift_right = {m, m, m, m};
2581 Объявляет — const Packet4i out_hi = vec_sl(ai, shift);
2582 Объявляет — const Packet4i out_lo = shift_even_left(vec_sr(ai, shift_right));
2583 Возвращает reinterpret_cast<Packet2l>(por<Packet4i>(out_hi, out_lo))
```

<a id="sym-1792905"></a>

## Eigen::internal::plogical_shift_left_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2589 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::plogical_shift_left_impl::run(const Packet2l & a)
```

AST · строки 2589–2594

```
2590 Объявляет — static const unsigned m = static_cast<unsigned>(N - 32);
2591 Объявляет — const Packet4ui shift = {m, m, m, m};
2592 Объявляет — const Packet4i ai = reinterpret_cast<Packet4i>(a);
2593 Возвращает reinterpret_cast<Packet2l>(shift_even_left(vec_sl(ai, shift)))
```

<a id="sym-1792906"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2598 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::plogical_shift_left(const Packet2l & a)
```

AST · строки 2598–2600

```
2599 Возвращает plogical_shift_left_impl<N>::run(a)
```

<a id="sym-1792907"></a>

## Eigen::internal::plogical_shift_right_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2607 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::plogical_shift_right_impl::run(const Packet2l & a)
```

AST · строки 2607–2616

```
2608 Объявляет — static const unsigned n = static_cast<unsigned>(N);
2609 Объявляет — const Packet4ui shift = {n, n, n, n};
2610 Объявляет — const Packet4i ai = reinterpret_cast<Packet4i>(a);
2611 Объявляет — static const unsigned m = static_cast<unsigned>(32 - N);
2612 Объявляет — const Packet4ui shift_left = {m, m, m, m};
2613 Объявляет — const Packet4i out_lo = vec_sr(ai, shift);
2614 Объявляет — const Packet4i out_hi = shift_odd_right(vec_sl(ai, shift_left));
2615 Возвращает reinterpret_cast<Packet2l>(por<Packet4i>(out_hi, out_lo))
```

<a id="sym-1792908"></a>

## Eigen::internal::plogical_shift_right_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2621 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::plogical_shift_right_impl::run(const Packet2l & a)
```

AST · строки 2621–2626

```
2622 Объявляет — static const unsigned m = static_cast<unsigned>(N - 32);
2623 Объявляет — const Packet4ui shift = {m, m, m, m};
2624 Объявляет — const Packet4i ai = reinterpret_cast<Packet4i>(a);
2625 Возвращает reinterpret_cast<Packet2l>(shift_odd_right(vec_sr(ai, shift)))
```

<a id="sym-1792909"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2630 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::plogical_shift_right(const Packet2l & a)
```

AST · строки 2630–2632

```
2631 Возвращает plogical_shift_right_impl<N>::run(a)
```

<a id="sym-1792910"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2635 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pldexp(const Packet2d & a,const Packet2d & exponent)
```

Границы Ctags · строки 2635–2649

```
2637 Объявляет — const Packet2d max_exponent = pset1<Packet2d>(2099.0);
2638 Объявляет — const Packet2l e = pcast<Packet2d, Packet2l>(pmin(pmax(exponent, pnegate(max_exponent)), max_exponent));
2641 Объявляет — const Packet2l bias = { 1023, 1023 };
2642 Объявляет — Packet2l b = plogical_shift_right<2>(e);
2643 Объявляет — Packet2d c = reinterpret_cast<Packet2d>(plogical_shift_left<52>(b + bias));
2644 Объявляет — Packet2d out = pmul(pmul(pmul(a, c), c), c);
2645 Записывает в b значение psub(psub(psub(e, b), b), b)
2646 Записывает в c значение reinterpret_cast<Packet2d>(plogical_shift_left<52>(b + bias))
2647 Записывает в out значение pmul(out, c)
2648 Возвращает out
```

<a id="sym-1792911"></a>

## Eigen::internal::pfrexp_generic_get_biased_exponent

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2655 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pfrexp_generic_get_biased_exponent(const Packet2d & a)
```

AST · строки 2655–2657

```
2656 Возвращает pcast<Packet2l, Packet2d>(plogical_shift_right<52>(reinterpret_cast<Packet2l>(pabs(a))))
```

<a id="sym-1792912"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2659 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pfrexp(const Packet2d & a,Packet2d & exponent)
```

Возвращает результат pfrexp_generic с аргументами a, exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2659–2661

```
2660 Возвращает pfrexp_generic(a, exponent)
```

<a id="sym-1792913"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2663 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux(const Packet2d & a)
```

AST · строки 2663–2669

```
2665 Объявляет — Packet2d b, sum;
2666 Записывает в b значение reinterpret_cast<Packet2d>(vec_sld(reinterpret_cast<Packet4f>(a), reinterpret_cast<Packet4f>(a), 8))
2667 Записывает в sum значение a + b
2668 Возвращает pfirst<Packet2d>(sum)
```

<a id="sym-1792914"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2673 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_mul(const Packet2d & a)
```

AST · строки 2673–2676

```
2675 Возвращает pfirst(pmul(a, reinterpret_cast<Packet2d>(vec_sld(reinterpret_cast<Packet4ui>(a), reinterpret_cast<Packet4ui>(a), 8))))
```

<a id="sym-1792915"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2679 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_min(const Packet2d & a)
```

AST · строки 2679–2682

```
2681 Возвращает pfirst(pmin(a, reinterpret_cast<Packet2d>(vec_sld(reinterpret_cast<Packet4ui>(a), reinterpret_cast<Packet4ui>(a), 8))))
```

<a id="sym-1792916"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2685 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_max(const Packet2d & a)
```

AST · строки 2685–2688

```
2687 Возвращает pfirst(pmax(a, reinterpret_cast<Packet2d>(vec_sld(reinterpret_cast<Packet4ui>(a), reinterpret_cast<Packet4ui>(a), 8))))
```

<a id="sym-1792917"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2691 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet2d,2> & kernel)
```

AST · строки 2691–2697

```
2692 Объявляет — Packet2d t0, t1;
2693 Записывает в t0 значение vec_perm(kernel.packet[0], kernel.packet[1], p16uc_TRANSPOSE64_HI)
2694 Записывает в t1 значение vec_perm(kernel.packet[0], kernel.packet[1], p16uc_TRANSPOSE64_LO)
2695 Записывает в kernel.packet[0] значение t0
2696 Записывает в kernel.packet[1] значение t1
```

<a id="sym-1792918"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/AltiVec/PacketMath.h, строка 2699 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pblend(const Selector<2> & ifPacket,const Packet2d & thenPacket,const Packet2d & elsePacket)
```

AST · строки 2699–2703

```
2700 Объявляет — Packet2l select = { ifPacket.select[0], ifPacket.select[1] };
2701 Объявляет — Packet2bl mask = reinterpret_cast<Packet2bl>( vec_cmpeq(reinterpret_cast<Packet2d>(select), reinterpret_cast<Packet2d>(p2l_ONE)) );
2702 Возвращает vec_sel(elsePacket, thenPacket, mask)
```

<a id="sym-1792919"></a>

## Eigen::complex_operator_detail::complex_multiply

Source/ThirdParty/Eigen/Eigen/src/Core/arch/CUDA/Complex.h, строка 53 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::complex<T> Eigen::complex_operator_detail::complex_multiply(const std::complex<T> & a,const std::complex<T> & b)
```

AST · строки 53–61

```
54 Объявляет — const T a_real = numext::real(a);
55 Объявляет — const T a_imag = numext::imag(a);
56 Объявляет — const T b_real = numext::real(b);
57 Объявляет — const T b_imag = numext::imag(b);
58 Возвращает std::complex<T>( a_real * b_real - a_imag * b_imag, a_imag * b_real + a_real * b_imag)
```

<a id="sym-1792920"></a>

## Eigen::complex_operator_detail::complex_divide_fast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/CUDA/Complex.h, строка 65 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::complex<T> Eigen::complex_operator_detail::complex_divide_fast(const std::complex<T> & a,const std::complex<T> & b)
```

AST · строки 65–73

```
66 Объявляет — const T a_real = numext::real(a);
67 Объявляет — const T a_imag = numext::imag(a);
68 Объявляет — const T b_real = numext::real(b);
69 Объявляет — const T b_imag = numext::imag(b);
70 Объявляет — const T norm = (b_real * b_real + b_imag * b_imag);
71 Возвращает std::complex<T>((a_real * b_real + a_imag * b_imag) / norm, (a_imag * b_real - a_real * b_imag) / norm)
```

<a id="sym-1792921"></a>

## Eigen::complex_operator_detail::complex_divide_stable

Source/ThirdParty/Eigen/Eigen/src/Core/arch/CUDA/Complex.h, строка 77 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::complex<T> Eigen::complex_operator_detail::complex_divide_stable(const std::complex<T> & a,const std::complex<T> & b)
```

AST · строки 77–90

```
78 Объявляет — const T a_real = numext::real(a);
79 Объявляет — const T a_imag = numext::imag(a);
80 Объявляет — const T b_real = numext::real(b);
81 Объявляет — const T b_imag = numext::imag(b);
84 Объявляет — const bool scale_imag = numext::abs(b_imag) <= numext::abs(b_real);
85 Объявляет — const T rscale = scale_imag ? T(1) : b_real / b_imag;
86 Объявляет — const T iscale = scale_imag ? b_imag / b_real : T(1);
87 Объявляет — const T denominator = b_real * rscale + b_imag * iscale;
88 Возвращает std::complex<T>((a_real * rscale + a_imag * iscale) / denominator, (a_imag * rscale - a_real * iscale) / denominator)
```

<a id="sym-1792922"></a>

## Eigen::complex_operator_detail::complex_divide

Source/ThirdParty/Eigen/Eigen/src/Core/arch/CUDA/Complex.h, строка 94 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::complex<T> Eigen::complex_operator_detail::complex_divide(const std::complex<T> & a,const std::complex<T> & b)
```

AST · строки 94–100

```
95 Ветка препроцессора — #if EIGEN_FAST_MATH
96   Возвращает complex_divide_fast(a, b)
97   Ветка препроцессора — #else
98     Возвращает complex_divide_stable(a, b)
```

<a id="sym-1792923"></a>

## Eigen::bfloat16_impl::__bfloat16_raw::__bfloat16_raw

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 34 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::bfloat16_impl::__bfloat16_raw::__bfloat16_raw()
```

Границы Ctags · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1792924"></a>

## Eigen::bfloat16_impl::__bfloat16_raw::__bfloat16_raw

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 35 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::bfloat16_impl::__bfloat16_raw::__bfloat16_raw(unsigned short raw)
```

AST · строки 35–35

```
35 Инициализирует — : value(raw)
35 Пустое тело функции.
```

<a id="sym-1792925"></a>

## Eigen::bfloat16_impl::raw_uint16_to_bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 39 · prototype

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR __bfloat16_raw Eigen::bfloat16_impl::raw_uint16_to_bfloat16(unsigned short value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1430](symbols-1793.md#sym-1792792) · [строка 115](symbols-1793.md#sym-1792939) · [строка 116](symbols-1793.md#sym-1792940) · [строка 117](symbols-1793.md#sym-1792941)

<a id="sym-1792926"></a>

## Eigen::bfloat16_impl::float_to_bfloat16_rtne

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 41 · prototype

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC __bfloat16_raw Eigen::bfloat16_impl::float_to_bfloat16_rtne(float ff)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792973) · [вариант 2](symbols-1793.md#sym-1792974)

<a id="sym-1792927"></a>

## Eigen::bfloat16_impl::float_to_bfloat16_rtne

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 45 · prototype

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC __bfloat16_raw Eigen::bfloat16_impl::float_to_bfloat16_rtne(float ff)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792973) · [вариант 2](symbols-1793.md#sym-1792974)

Комментарий исходника

```
Forward declarations of template specializations, to avoid Visual C++ 2019 errors, saying:
> error C2908: explicit specialization; 'float_to_bfloat16_rtne' has already been instantiated
```

<a id="sym-1792928"></a>

## Eigen::bfloat16_impl::float_to_bfloat16_rtne

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 47 · prototype

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC __bfloat16_raw Eigen::bfloat16_impl::float_to_bfloat16_rtne(float ff)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792973) · [вариант 2](symbols-1793.md#sym-1792974)

<a id="sym-1792929"></a>

## Eigen::bfloat16_impl::bfloat16_to_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 48 · prototype

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC float Eigen::bfloat16_impl::bfloat16_to_float(__bfloat16_raw h)
```

[Разбор связанной реализации](symbols-1793.md#sym-1792975)

<a id="sym-1792930"></a>

## Eigen::bfloat16_impl::bfloat16_base::bfloat16_base

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 51 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::bfloat16_impl::bfloat16_base::bfloat16_base()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1792931"></a>

## Eigen::bfloat16_impl::bfloat16_base::bfloat16_base

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 52 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::bfloat16_impl::bfloat16_base::bfloat16_base(const __bfloat16_raw & h)
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1792932"></a>

## Eigen::bfloat16::bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 62 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::bfloat16::bfloat16()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1792933"></a>

## Eigen::bfloat16::bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 64 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::bfloat16::bfloat16(const __bfloat16_raw & h)
```

Границы Ctags · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1792934"></a>

## Eigen::bfloat16::bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 66 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::bfloat16::bfloat16(bool b)
```

AST · строки 66–67

```
67 Инициализирует — : bfloat16_impl::bfloat16_base(bfloat16_impl::raw_uint16_to_bfloat16(b ? 0x3f80 : 0))
67 Пустое тело функции.
```

<a id="sym-1792935"></a>

## Eigen::bfloat16::bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 70 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::bfloat16::bfloat16(T val)
```

AST · строки 70–71

```
71 Инициализирует — : bfloat16_impl::bfloat16_base(bfloat16_impl::float_to_bfloat16_rtne<internal::is_integral<T>::value>(static_cast<float>(val)))
71 Пустое тело функции.
```

<a id="sym-1792936"></a>

## Eigen::bfloat16::bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 73 · function

```
EIGEN_DEVICE_FUNC Eigen::bfloat16::bfloat16(float f)
```

AST · строки 73–74

```
74 Инициализирует — : bfloat16_impl::bfloat16_base(bfloat16_impl::float_to_bfloat16_rtne<false>(f))
74 Пустое тело функции.
```

<a id="sym-1792937"></a>

## Eigen::bfloat16::bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 79 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::bfloat16::bfloat16(const std::complex<RealScalar> & val)
```

AST · строки 79–80

```
80 Инициализирует — : bfloat16_impl::bfloat16_base(bfloat16_impl::float_to_bfloat16_rtne<false>(static_cast<float>(val.real())))
80 Пустое тело функции.
```

<a id="sym-1792938"></a>

## Eigen::bfloat16::operator float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 82 · function

```
EIGEN_DEVICE_FUNC Eigen::bfloat16::operator float() const
```

Возвращает результат bfloat16_impl::bfloat16_to_float с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–84

```
83 Возвращает bfloat16_impl::bfloat16_to_float(*this)
```

<a id="sym-1792939"></a>

## std::numeric_limits::Eigen::bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 115 · function

```
std::numeric_limits::Eigen::bfloat16(min)
```

Возвращает результат Eigen::bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x0080. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает Eigen::bfloat16_impl::raw_uint16_to_bfloat16(0x0080)
```

<a id="sym-1792940"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 116 · function

```
Eigen::bfloat16 std::numeric_limits::lowest()
```

Возвращает результат Eigen::bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0xff7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает Eigen::bfloat16_impl::raw_uint16_to_bfloat16(0xff7f)
```

<a id="sym-1792941"></a>

## std::numeric_limits::Eigen::bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 117 · function

```
std::numeric_limits::Eigen::bfloat16(max)
```

Возвращает результат Eigen::bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x7f7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает Eigen::bfloat16_impl::raw_uint16_to_bfloat16(0x7f7f)
```

<a id="sym-1792942"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 118 · function

```
Eigen::bfloat16 std::numeric_limits::epsilon()
```

Возвращает результат Eigen::bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x3c00. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает Eigen::bfloat16_impl::raw_uint16_to_bfloat16(0x3c00)
```

<a id="sym-1792943"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 119 · function

```
Eigen::bfloat16 std::numeric_limits::round_error()
```

Возвращает результат Eigen::bfloat16 с аргументами 0x3f00. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает Eigen::bfloat16(0x3f00)
```

<a id="sym-1792944"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 120 · function

```
Eigen::bfloat16 std::numeric_limits::infinity()
```

Возвращает результат Eigen::bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x7f80. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает Eigen::bfloat16_impl::raw_uint16_to_bfloat16(0x7f80)
```

<a id="sym-1792945"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 121 · function

```
Eigen::bfloat16 std::numeric_limits::quiet_NaN()
```

Возвращает результат Eigen::bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x7fc0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает Eigen::bfloat16_impl::raw_uint16_to_bfloat16(0x7fc0)
```

<a id="sym-1792946"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 122 · function

```
Eigen::bfloat16 std::numeric_limits::signaling_NaN()
```

Возвращает результат Eigen::bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x7f81. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает Eigen::bfloat16_impl::raw_uint16_to_bfloat16(0x7f81)
```

<a id="sym-1792947"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 123 · function

```
Eigen::bfloat16 std::numeric_limits::denorm_min()
```

Возвращает результат Eigen::bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x0001. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает Eigen::bfloat16_impl::raw_uint16_to_bfloat16(0x0001)
```

<a id="sym-1792948"></a>

## Eigen::bfloat16_impl::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 161 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator +(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 161–163

```
162 Возвращает bfloat16(float(a) + float(b))
```

<a id="sym-1792949"></a>

## Eigen::bfloat16_impl::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 164 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator +(const bfloat16 & a,const int & b)
```

AST · строки 164–166

```
165 Возвращает bfloat16(float(a) + static_cast<float>(b))
```

<a id="sym-1792950"></a>

## Eigen::bfloat16_impl::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 167 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator +(const int & a,const bfloat16 & b)
```

AST · строки 167–169

```
168 Возвращает bfloat16(static_cast<float>(a) + float(b))
```

<a id="sym-1792951"></a>

## Eigen::bfloat16_impl::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 170 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator *(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 170–172

```
171 Возвращает bfloat16(float(a) * float(b))
```

<a id="sym-1792952"></a>

## Eigen::bfloat16_impl::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 173 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator -(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 173–175

```
174 Возвращает bfloat16(float(a) - float(b))
```

<a id="sym-1792953"></a>

## Eigen::bfloat16_impl::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 176 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator /(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 176–178

```
177 Возвращает bfloat16(float(a) / float(b))
```

<a id="sym-1792954"></a>

## Eigen::bfloat16_impl::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 179 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator -(const bfloat16 & a)
```

AST · строки 179–183

```
180 Объявляет — bfloat16 result;
181 Записывает в result.value значение a.value ^ 0x8000
182 Возвращает result
```

<a id="sym-1792955"></a>

## Eigen::bfloat16_impl::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 184 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 & Eigen::bfloat16_impl::operator +=(bfloat16 & a,const bfloat16 & b)
```

Границы Ctags · строки 184–187

```
185 Записывает в a значение bfloat16(float(a) + float(b))
186 Возвращает a
```

<a id="sym-1792956"></a>

## Eigen::bfloat16_impl::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 188 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 & Eigen::bfloat16_impl::operator *=(bfloat16 & a,const bfloat16 & b)
```

Границы Ctags · строки 188–191

```
189 Записывает в a значение bfloat16(float(a) * float(b))
190 Возвращает a
```

<a id="sym-1792957"></a>

## Eigen::bfloat16_impl::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 192 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 & Eigen::bfloat16_impl::operator -=(bfloat16 & a,const bfloat16 & b)
```

Границы Ctags · строки 192–195

```
193 Записывает в a значение bfloat16(float(a) - float(b))
194 Возвращает a
```

<a id="sym-1792958"></a>

## Eigen::bfloat16_impl::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 196 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 & Eigen::bfloat16_impl::operator /=(bfloat16 & a,const bfloat16 & b)
```

Границы Ctags · строки 196–199

```
197 Записывает в a значение bfloat16(float(a) / float(b))
198 Возвращает a
```

<a id="sym-1792959"></a>

## Eigen::bfloat16_impl::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 200 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator ++(bfloat16 & a)
```

AST · строки 200–203

```
201 Обновляет a операцией += с bfloat16(1)
202 Возвращает a
```

<a id="sym-1792960"></a>

## Eigen::bfloat16_impl::operator --

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 204 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator --(bfloat16 & a)
```

AST · строки 204–207

```
205 Обновляет a операцией -= с bfloat16(1)
206 Возвращает a
```

<a id="sym-1792961"></a>

## Eigen::bfloat16_impl::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 208 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator ++(bfloat16 & a,int)
```

AST · строки 208–212

```
209 Объявляет — bfloat16 original_value = a;
210 Операция — ++a
211 Возвращает original_value
```

<a id="sym-1792962"></a>

## Eigen::bfloat16_impl::operator --

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 213 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator --(bfloat16 & a,int)
```

AST · строки 213–217

```
214 Объявляет — bfloat16 original_value = a;
215 Операция — --a
216 Возвращает original_value
```

<a id="sym-1792963"></a>

## Eigen::bfloat16_impl::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 218 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::bfloat16_impl::operator ==(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 218–220

```
219 Возвращает numext::equal_strict(float(a),float(b))
```

<a id="sym-1792964"></a>

## Eigen::bfloat16_impl::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 221 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::bfloat16_impl::operator !=(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 221–223

```
222 Возвращает numext::not_equal_strict(float(a), float(b))
```

<a id="sym-1792965"></a>

## Eigen::bfloat16_impl::operator <

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 224 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::bfloat16_impl::operator <(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 224–226

```
225 Возвращает float(a) < float(b)
```

<a id="sym-1792966"></a>

## Eigen::bfloat16_impl::operator <=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 227 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::bfloat16_impl::operator <=(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 227–229

```
228 Возвращает float(a) <= float(b)
```

<a id="sym-1792967"></a>

## Eigen::bfloat16_impl::operator >

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 230 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::bfloat16_impl::operator >(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 230–232

```
231 Возвращает float(a) > float(b)
```

<a id="sym-1792968"></a>

## Eigen::bfloat16_impl::operator >=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 233 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::bfloat16_impl::operator >=(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 233–235

```
234 Возвращает float(a) >= float(b)
```

<a id="sym-1792969"></a>

## Eigen::bfloat16_impl::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 244 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::operator /(const bfloat16 & a,Index b)
```

AST · строки 244–246

```
245 Возвращает bfloat16(static_cast<float>(a) / static_cast<float>(b))
```

<a id="sym-1792970"></a>

## Eigen::bfloat16_impl::truncate_to_bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 248 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC __bfloat16_raw Eigen::bfloat16_impl::truncate_to_bfloat16(const float v)
```

AST с фрагментами · строки 248–261

```
249 Объявляет — __bfloat16_raw output;
250 Фрагмент с неоднозначным синтаксисом — if (Eigen::numext::isnan EIGEN_NOT_A_MACRO(v))
251 Записывает в output.value значение std::signbit(v) ? 0xFFC0: 0x7FC0
252 Возвращает output
254 Объявляет — const uint16_t* p = reinterpret_cast<const uint16_t*>(&v);
255 Ветка препроцессора — #if defined(__BYTE_ORDER__) && __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
256   Записывает в output.value значение p[0]
257   Ветка препроцессора — #else
258     Записывает в output.value значение p[1]
260 Возвращает output
```

<a id="sym-1792971"></a>

## Eigen::bfloat16_impl::raw_uint16_to_bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 263 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR __bfloat16_raw Eigen::bfloat16_impl::raw_uint16_to_bfloat16(numext::uint16_t value)
```

Возвращает результат __bfloat16_raw с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–265

```
264 Возвращает __bfloat16_raw(value)
```

<a id="sym-1792972"></a>

## Eigen::bfloat16_impl::raw_bfloat16_as_uint16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 267 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR numext::uint16_t Eigen::bfloat16_impl::raw_bfloat16_as_uint16(const __bfloat16_raw & bf)
```

Границы Ctags · строки 267–269

```
268 Возвращает bf.value
```

<a id="sym-1792973"></a>

## Eigen::bfloat16_impl::float_to_bfloat16_rtne

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 274 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC __bfloat16_raw Eigen::bfloat16_impl::float_to_bfloat16_rtne(float ff)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_BFLOAT16_H
```

AST с фрагментами · строки 274–441

```
275 Ветка препроцессора — #if (defined(EIGEN_HAS_CUDA_BF16) && defined(EIGEN_HAS_HIP_BF16))
277   Ветка препроцессора — #else
278     Объявляет — __bfloat16_raw output;
280     Фрагмент с неоднозначным синтаксисом — if (Eigen::numext::isnan EIGEN_NOT_A_MACRO(ff))
286     Записывает в output.value значение std::signbit(ff) ? 0xFFC0: 0x7FC0
287     Операция — else { // Fast rounding algorithm that rounds a half value to nearest even. This // reduces expected error when we convert a large number of floats. Here // is how it works: // // Definitions: // To convert a float 32 to bfloat16, a float 32 can be viewed as 32 bits // with the following tags: // // Sign | Exp (8 bits) | Frac (23 bits) // S EEEEEEEE FFFFFFLRTTTTTTTTTTTTTTT // // S: Sign bit. // E: Exponent bits. // F: First 6 bits of fraction. // L: Least significant bit of resulting bfloat16 if we truncate away the // rest of the float32. This is also the 7th bit of fraction // R: Rounding bit, 8th bit of fraction. // T: Sticky bits, rest of fraction, 15 bits. // // To round half to nearest even, there are 3 cases where we want to round // down (simply truncate the result of the bits away, which consists of // rounding bit and sticky bits) and two cases where we want to round up // (truncate then add one to the result). // // The fast converting algorithm simply adds lsb (L) to 0x7fff (15 bits of // 1s) as the rounding bias, adds the rounding bias to the input, then // truncates the last 16 bits away. // // To understand how it works, we can analyze this algorithm case by case: // // 1. L = 0, R = 0: // Expect: round down, this is less than half value. // // Algorithm: // - Rounding bias: 0x7fff + 0 = 0x7fff // - Adding rounding bias to input may create any carry, depending on // whether there is any value set to 1 in T bits. // - R may be set to 1 if there is a carry. // - L remains 0. // - Note that this case also handles Inf and -Inf, where all fraction // bits, including L, R and Ts are all 0. The output remains Inf after // this algorithm. // // 2. L = 1, R = 0: // Expect: round down, this is less than half value. // // Algorithm: // - Rounding bias: 0x7fff + 1 = 0x8000 // - Adding rounding bias to input doesn't change sticky bits but
    //   adds 1 to rounding bit.
    //   - L remains 1.
    //
    // 3. L = 0, R = 1, all of T are 0:
    //   Expect: round down, this is exactly at half, the result is already
    //   even (L=0).
    //
    //   Algorithm:
    //   - Rounding bias: 0x7fff + 0 = 0x7fff
    //   - Adding rounding bias to input sets all sticky bits to 1, but
    //   doesn't create a carry. // - R remains 1. // - L remains 0. // // 4. L = 1, R = 1: // Expect: round up, this is exactly at half, the result needs to be // round to the next even number. // // Algorithm: // - Rounding bias: 0x7fff + 1 = 0x8000 // - Adding rounding bias to input doesn't change sticky bits, but
    //   creates a carry from rounding bit.
    //   - The carry sets L to 0, creates another carry bit and propagate
    //   forward to F bits.
    //   - If all the F bits are 1, a carry then propagates to the exponent
    //   bits, which then creates the minimum value with the next exponent
    //   value. Note that we won't have the case where exponents are all 1, // since that's either a NaN (handled in the other if condition) or inf // (handled in case 1). // // 5. L = 0, R = 1, any of T is 1: // Expect: round up, this is greater than half. // // Algorithm: // - Rounding bias: 0x7fff + 0 = 0x7fff // - Adding rounding bias to input creates a carry from sticky bits, // sets rounding bit to 0, then create another carry. // - The second carry sets L to 1. // // Examples: // // Exact half value that is already even: // Input: // Sign | Exp (8 bit) | Frac (first 7 bit) | Frac (last 16 bit) // S E E E E E E E E F F F F F F L RTTTTTTTTTTTTTTT // 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 1000000000000000 // // This falls into case 3. We truncate the rest of 16 bits and no // carry is created into F and L: // // Output: // Sign | Exp (8 bit) | Frac (first 7 bit) // S E E E E E E E E F F F F F F L // 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 // // Exact half value, round to next even number: // Input: // Sign | Exp (8 bit) | Frac (first 7 bit) | Frac (last 16 bit) // S E E E E E E E E F F F F F F L RTTTTTTTTTTTTTTT // 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 1000000000000000 // // This falls into case 4. We create a carry from R and T, // which then propagates into L and F: // // Output: // Sign | Exp (8 bit) | Frac (first 7 bit) // S E E E E E E E E F F F F F F L // 0 0 0 0 0 0 0 0 0 0 0 0 0 0 1 0 // // // Max denormal value round to min normal value: // Input: // Sign | Exp (8 bit) | Frac (first 7 bit) | Frac (last 16 bit) // S E E E E E E E E F F F F F F L RTTTTTTTTTTTTTTT // 0 0 0 0 0 0 0 0 0 1 1 1 1 1 1 1 1111111111111111 // // This falls into case 4. We create a carry from R and T, // propagate into L and F, which then propagates into exponent // bits: // // Output: // Sign | Exp (8 bit) | Frac (first 7 bit) // S E E E E E E E E F F F F F F L // 0 0 0 0 0 0 0 0 1 0 0 0 0 0 0 0 // // Max normal value round to Inf: // Input: // Sign | Exp (8 bit) | Frac (first 7 bit) | Frac (last 16 bit) // S E E E E E E E E F F F F F F L RTTTTTTTTTTTTTTT // 0 1 1 1 1 1 1 1 0 1 1 1 1 1 1 1 1111111111111111 // // This falls into case 4. We create a carry from R and T, // propagate into L and F, which then propagates into exponent // bits: // // Sign | Exp (8 bit) | Frac (first 7 bit) // S E E E E E E E E F F F F F F L // 0 1 1 1 1 1 1 1 1 0 0 0 0 0 0 0 // At this point, ff must be either a normal float, or +/-infinity. output = float_to_bfloat16_rtne<true>(ff); }
439     Возвращает output
```

<a id="sym-1792974"></a>

## Eigen::bfloat16_impl::float_to_bfloat16_rtne

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 448 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC __bfloat16_raw Eigen::bfloat16_impl::float_to_bfloat16_rtne(float ff)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_BFLOAT16_H
```

AST · строки 448–462

```
449 Ветка препроцессора — #if (defined(EIGEN_HAS_CUDA_BF16) && defined(EIGEN_HAS_HIP_BF16))
451   Ветка препроцессора — #else
452     Объявляет — numext::uint32_t input = numext::bit_cast<numext::uint32_t>(ff);
453     Объявляет — __bfloat16_raw output;
456     Объявляет — numext::uint32_t lsb = (input >> 16) & 1;
457     Объявляет — numext::uint32_t rounding_bias = 0x7fff + lsb;
458     Обновляет input операцией += с rounding_bias
459     Записывает в output.value значение static_cast<numext::uint16_t>(input >> 16)
460     Возвращает output
```

<a id="sym-1792975"></a>

## Eigen::bfloat16_impl::bfloat16_to_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 464 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC float Eigen::bfloat16_impl::bfloat16_to_float(__bfloat16_raw h)
```

AST · строки 464–473

```
465 Объявляет — float result = 0;
466 Объявляет — unsigned short* q = reinterpret_cast<unsigned short*>(&result);
467 Ветка препроцессора — #if defined(__BYTE_ORDER__) && __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
468   Записывает в q[0] значение h.value
469   Ветка препроцессора — #else
470     Записывает в q[1] значение h.value
472 Возвращает result
```

<a id="sym-1792976"></a>

## Eigen::bfloat16_impl::EIGEN_USING_STD

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 477 · prototype

```
Eigen::bfloat16_impl::EIGEN_USING_STD(isinf)
```

[Одноимённые определения макроса](macros.md#macro-500)

<a id="sym-1792977"></a>

## Eigen::bfloat16_impl::EIGEN_USING_STD

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 481 · prototype

```
Eigen::bfloat16_impl::EIGEN_USING_STD(isnan)
```

[Одноимённые определения макроса](macros.md#macro-500)

<a id="sym-1792978"></a>

## Eigen::bfloat16_impl::abs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 488 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::abs(const bfloat16 & a)
```

AST · строки 488–492

```
489 Объявляет — bfloat16 result;
490 Записывает в result.value значение a.value & 0x7FFF
491 Возвращает result
```

<a id="sym-1792979"></a>

## Eigen::bfloat16_impl::exp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 493 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::exp(const bfloat16 & a)
```

AST · строки 493–495

```
494 Возвращает bfloat16(::expf(float(a)))
```

<a id="sym-1792980"></a>

## Eigen::bfloat16_impl::expm1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 496 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::expm1(const bfloat16 & a)
```

AST · строки 496–498

```
497 Возвращает bfloat16(numext::expm1(float(a)))
```

<a id="sym-1792981"></a>

## Eigen::bfloat16_impl::log

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 499 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::log(const bfloat16 & a)
```

AST · строки 499–501

```
500 Возвращает bfloat16(::logf(float(a)))
```

<a id="sym-1792982"></a>

## Eigen::bfloat16_impl::log1p

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 502 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::log1p(const bfloat16 & a)
```

AST · строки 502–504

```
503 Возвращает bfloat16(numext::log1p(float(a)))
```

<a id="sym-1792983"></a>

## Eigen::bfloat16_impl::log10

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 505 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::log10(const bfloat16 & a)
```

AST · строки 505–507

```
506 Возвращает bfloat16(::log10f(float(a)))
```

<a id="sym-1792984"></a>

## Eigen::bfloat16_impl::log2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 508 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::log2(const bfloat16 & a)
```

AST · строки 508–510

```
509 Возвращает bfloat16(static_cast<float>(EIGEN_LOG2E) * ::logf(float(a)))
```

<a id="sym-1792985"></a>

## Eigen::bfloat16_impl::sqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 511 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::sqrt(const bfloat16 & a)
```

AST · строки 511–513

```
512 Возвращает bfloat16(::sqrtf(float(a)))
```

<a id="sym-1792986"></a>

## Eigen::bfloat16_impl::pow

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 514 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::pow(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 514–516

```
515 Возвращает bfloat16(::powf(float(a), float(b)))
```

<a id="sym-1792987"></a>

## Eigen::bfloat16_impl::sin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 517 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::sin(const bfloat16 & a)
```

AST · строки 517–519

```
518 Возвращает bfloat16(::sinf(float(a)))
```

<a id="sym-1792988"></a>

## Eigen::bfloat16_impl::cos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 520 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::cos(const bfloat16 & a)
```

AST · строки 520–522

```
521 Возвращает bfloat16(::cosf(float(a)))
```

<a id="sym-1792989"></a>

## Eigen::bfloat16_impl::tan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 523 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::tan(const bfloat16 & a)
```

AST · строки 523–525

```
524 Возвращает bfloat16(::tanf(float(a)))
```

<a id="sym-1792990"></a>

## Eigen::bfloat16_impl::asin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 526 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::asin(const bfloat16 & a)
```

AST · строки 526–528

```
527 Возвращает bfloat16(::asinf(float(a)))
```

<a id="sym-1792991"></a>

## Eigen::bfloat16_impl::acos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 529 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::acos(const bfloat16 & a)
```

AST · строки 529–531

```
530 Возвращает bfloat16(::acosf(float(a)))
```

<a id="sym-1792992"></a>

## Eigen::bfloat16_impl::atan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 532 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::atan(const bfloat16 & a)
```

AST · строки 532–534

```
533 Возвращает bfloat16(::atanf(float(a)))
```

<a id="sym-1792993"></a>

## Eigen::bfloat16_impl::sinh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 535 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::sinh(const bfloat16 & a)
```

AST · строки 535–537

```
536 Возвращает bfloat16(::sinhf(float(a)))
```

<a id="sym-1792994"></a>

## Eigen::bfloat16_impl::cosh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 538 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::cosh(const bfloat16 & a)
```

AST · строки 538–540

```
539 Возвращает bfloat16(::coshf(float(a)))
```

<a id="sym-1792995"></a>

## Eigen::bfloat16_impl::tanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 541 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::tanh(const bfloat16 & a)
```

AST · строки 541–543

```
542 Возвращает bfloat16(::tanhf(float(a)))
```

<a id="sym-1792996"></a>

## Eigen::bfloat16_impl::asinh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 545 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::asinh(const bfloat16 & a)
```

AST · строки 545–547

```
546 Возвращает bfloat16(::asinhf(float(a)))
```

<a id="sym-1792997"></a>

## Eigen::bfloat16_impl::acosh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 548 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::acosh(const bfloat16 & a)
```

AST · строки 548–550

```
549 Возвращает bfloat16(::acoshf(float(a)))
```

<a id="sym-1792998"></a>

## Eigen::bfloat16_impl::atanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 551 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::atanh(const bfloat16 & a)
```

AST · строки 551–553

```
552 Возвращает bfloat16(::atanhf(float(a)))
```

<a id="sym-1792999"></a>

## Eigen::bfloat16_impl::floor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 555 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::floor(const bfloat16 & a)
```

AST · строки 555–557

```
556 Возвращает bfloat16(::floorf(float(a)))
```

<a id="sym-1793000"></a>

## Eigen::bfloat16_impl::ceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 558 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::ceil(const bfloat16 & a)
```

AST · строки 558–560

```
559 Возвращает bfloat16(::ceilf(float(a)))
```

