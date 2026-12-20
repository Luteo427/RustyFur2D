# Записи 1795001–1796000

[По модулям](README.md) · [Предыдущий том](symbols-1795.md) · [Следующий том](symbols-1797.md)

<a id="sym-1795001"></a>

## Eigen::internal::peven_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 267 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::peven_mask(const Packet4i &)
```

Возвращает результат _mm_set_epi32 с аргументами 0, -1, 0, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–267

```
267 Возвращает _mm_set_epi32(0, -1, 0, -1)
```

<a id="sym-1795002"></a>

## Eigen::internal::peven_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 268 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::peven_mask(const Packet2d &)
```

AST · строки 268–268

```
268 Возвращает _mm_castsi128_pd(_mm_set_epi32(0, 0, -1, -1))
```

<a id="sym-1795003"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 270 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pzero(const Packet4f &)
```

Возвращает результат _mm_setzero_ps без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–270

```
270 Возвращает _mm_setzero_ps()
```

<a id="sym-1795004"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 271 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pzero(const Packet2d &)
```

Возвращает результат _mm_setzero_pd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает _mm_setzero_pd()
```

<a id="sym-1795005"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 272 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pzero(const Packet4i &)
```

Возвращает результат _mm_setzero_si128 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает _mm_setzero_si128()
```

<a id="sym-1795006"></a>

## Eigen::internal::pload1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 280 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pload1(const float * from)
```

Границы Ctags · строки 280–282

```
281 Возвращает vec4f_swizzle1(_mm_load_ss(from),0,0,0,0)
```

<a id="sym-1795007"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 285 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::plset(const float & a)
```

Границы Ctags · строки 285–285

```
285 Возвращает _mm_add_ps(pset1<Packet4f>(a), _mm_set_ps(3,2,1,0))
```

<a id="sym-1795008"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 286 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::plset(const double & a)
```

Границы Ctags · строки 286–286

```
286 Возвращает _mm_add_pd(pset1<Packet2d>(a),_mm_set_pd(1,0))
```

<a id="sym-1795009"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 287 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::plset(const int & a)
```

Границы Ctags · строки 287–287

```
287 Возвращает _mm_add_epi32(pset1<Packet4i>(a),_mm_set_epi32(3,2,1,0))
```

<a id="sym-1795010"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 289 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::padd(const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_add_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 289–289

```
289 Возвращает _mm_add_ps(a,b)
```

<a id="sym-1795011"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 290 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::padd(const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_add_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 290–290

```
290 Возвращает _mm_add_pd(a,b)
```

<a id="sym-1795012"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 291 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::padd(const Packet4i & a,const Packet4i & b)
```

Возвращает результат _mm_add_epi32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 291–291

```
291 Возвращает _mm_add_epi32(a,b)
```

<a id="sym-1795013"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 293 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::padd(const Packet16b & a,const Packet16b & b)
```

Возвращает результат _mm_or_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 293–293

```
293 Возвращает _mm_or_si128(a,b)
```

<a id="sym-1795014"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 295 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::psub(const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_sub_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 295–295

```
295 Возвращает _mm_sub_ps(a,b)
```

<a id="sym-1795015"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 296 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::psub(const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_sub_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 296–296

```
296 Возвращает _mm_sub_pd(a,b)
```

<a id="sym-1795016"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 297 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::psub(const Packet4i & a,const Packet4i & b)
```

Возвращает результат _mm_sub_epi32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 297–297

```
297 Возвращает _mm_sub_epi32(a,b)
```

<a id="sym-1795017"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 298 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::psub(const Packet16b & a,const Packet16b & b)
```

Возвращает результат _mm_xor_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 298–298

```
298 Возвращает _mm_xor_si128(a,b)
```

<a id="sym-1795018"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 300 · prototype

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pxor(const Packet4f & a,const Packet4f & b)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792693) · [вариант 2](symbols-1794.md#sym-1793530) · [вариант 3](symbols-1795.md#sym-1794077) · [вариант 4](symbols-1796.md#sym-1795055)

Употребления имени в той же области · [строка 741](symbols-1794.md#sym-1793047)

<a id="sym-1795019"></a>

## Eigen::internal::paddsub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 301 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::paddsub(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 301–309

```
303 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE3
304   Возвращает _mm_addsub_ps(a,b)
305   Ветка препроцессора — #else
306     Объявляет — const Packet4f mask = _mm_castsi128_ps(_mm_setr_epi32(0x80000000,0x0,0x80000000,0x0));
307     Возвращает padd(a, pxor(mask, b))
```

<a id="sym-1795020"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 311 · prototype

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pxor(const Packet2d &,const Packet2d &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792885) · [вариант 2](symbols-1794.md#sym-1793593) · [вариант 3](symbols-1795.md#sym-1794601) · [вариант 4](symbols-1796.md#sym-1795056)

Употребления имени в той же области · [строка 741](symbols-1794.md#sym-1793047)

<a id="sym-1795021"></a>

## Eigen::internal::paddsub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 312 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::paddsub(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 312–320

```
314 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE3
315   Возвращает _mm_addsub_pd(a,b)
316   Ветка препроцессора — #else
317     Объявляет — const Packet2d mask = _mm_castsi128_pd(_mm_setr_epi32(0x0,0x80000000,0x0,0x0));
318     Возвращает padd(a, pxor(mask, b))
```

<a id="sym-1795022"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 322 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pnegate(const Packet4f & a)
```

AST · строки 322–326

```
324 Объявляет — const Packet4f mask = _mm_castsi128_ps(_mm_setr_epi32(0x80000000,0x80000000,0x80000000,0x80000000));
325 Возвращает _mm_xor_ps(a,mask)
```

<a id="sym-1795023"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 327 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pnegate(const Packet2d & a)
```

AST · строки 327–331

```
329 Объявляет — const Packet2d mask = _mm_castsi128_pd(_mm_setr_epi32(0x0,0x80000000,0x0,0x80000000));
330 Возвращает _mm_xor_pd(a,mask)
```

<a id="sym-1795024"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 332 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pnegate(const Packet4i & a)
```

AST · строки 332–335

```
334 Возвращает psub(Packet4i(_mm_setr_epi32(0,0,0,0)), a)
```

<a id="sym-1795025"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 337 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::pnegate(const Packet16b & a)
```

AST · строки 337–340

```
339 Возвращает psub(pset1<Packet16b>(false), a)
```

<a id="sym-1795026"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 342 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pconj(const Packet4f & a)
```

AST · строки 342–342

```
342 Возвращает a
```

<a id="sym-1795027"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 343 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pconj(const Packet2d & a)
```

AST · строки 343–343

```
343 Возвращает a
```

<a id="sym-1795028"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 344 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pconj(const Packet4i & a)
```

AST · строки 344–344

```
344 Возвращает a
```

<a id="sym-1795029"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 346 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmul(const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_mul_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 346–346

```
346 Возвращает _mm_mul_ps(a,b)
```

<a id="sym-1795030"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 347 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmul(const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_mul_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 347–347

```
347 Возвращает _mm_mul_pd(a,b)
```

<a id="sym-1795031"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 348 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmul(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 348–362

```
350 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE4_1
351   Возвращает _mm_mullo_epi32(a,b)
352   Ветка препроцессора — #else
354     Возвращает vec4i_swizzle1( vec4i_swizzle2( _mm_mul_epu32(a,b), _mm_mul_epu32(vec4i_swizzle1(a,1,0,3,2), vec4i_swizzle1(b,1,0,3,2)), 0,2,0,2), 0,2,1,3)
```

<a id="sym-1795032"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 364 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::pmul(const Packet16b & a,const Packet16b & b)
```

Возвращает результат _mm_and_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 364–364

```
364 Возвращает _mm_and_si128(a,b)
```

<a id="sym-1795033"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 366 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pdiv(const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_div_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 366–366

```
366 Возвращает _mm_div_ps(a,b)
```

<a id="sym-1795034"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 367 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pdiv(const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_div_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 367–367

```
367 Возвращает _mm_div_pd(a,b)
```

<a id="sym-1795035"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 370 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmadd(const Packet4i & a,const Packet4i & b,const Packet4i & c)
```

AST · строки 370–370

```
370 Возвращает padd(pmul(a,b), c)
```

<a id="sym-1795036"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 372 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmadd(const Packet4f & a,const Packet4f & b,const Packet4f & c)
```

Возвращает результат _mm_fmadd_ps с аргументами a,b,c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает _mm_fmadd_ps(a,b,c)
```

<a id="sym-1795037"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 373 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmadd(const Packet2d & a,const Packet2d & b,const Packet2d & c)
```

Возвращает результат _mm_fmadd_pd с аргументами a,b,c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–373

```
373 Возвращает _mm_fmadd_pd(a,b,c)
```

<a id="sym-1795038"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 377 · function

```
EIGEN_DEVICE_FUNC Packet4f Eigen::internal::pselect(const Packet4f & mask,const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_blendv_ps с аргументами b,a,mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–379

```
378 Возвращает _mm_blendv_ps(b,a,mask)
```

<a id="sym-1795039"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 381 · function

```
EIGEN_DEVICE_FUNC Packet4i Eigen::internal::pselect(const Packet4i & mask,const Packet4i & a,const Packet4i & b)
```

AST · строки 381–383

```
382 Возвращает _mm_castps_si128(_mm_blendv_ps(_mm_castsi128_ps(b),_mm_castsi128_ps(a),_mm_castsi128_ps(mask)))
```

<a id="sym-1795040"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 385 · function

```
EIGEN_DEVICE_FUNC Packet2d Eigen::internal::pselect(const Packet2d & mask,const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_blendv_pd с аргументами b,a,mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–385

```
385 Возвращает _mm_blendv_pd(b,a,mask)
```

<a id="sym-1795041"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 387 · function

```
EIGEN_DEVICE_FUNC Packet16b Eigen::internal::pselect(const Packet16b & mask,const Packet16b & a,const Packet16b & b)
```

Возвращает результат _mm_blendv_epi8 с аргументами b,a,mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–389

```
388 Возвращает _mm_blendv_epi8(b,a,mask)
```

<a id="sym-1795042"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 391 · function

```
EIGEN_DEVICE_FUNC Packet16b Eigen::internal::pselect(const Packet16b & mask,const Packet16b & a,const Packet16b & b)
```

AST · строки 391–395

```
392 Объявляет — Packet16b a_part = _mm_and_si128(mask, a);
393 Объявляет — Packet16b b_part = _mm_andnot_si128(mask, b);
394 Возвращает _mm_or_si128(a_part, b_part)
```

<a id="sym-1795043"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 398 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::ptrue(const Packet4i & a)
```

Возвращает результат _mm_cmpeq_epi32 с аргументами a, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 398–398

```
398 Возвращает _mm_cmpeq_epi32(a, a)
```

<a id="sym-1795044"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 399 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::ptrue(const Packet16b & a)
```

Возвращает результат _mm_cmpeq_epi8 с аргументами a, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 399–399

```
399 Возвращает _mm_cmpeq_epi8(a, a)
```

<a id="sym-1795045"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 401 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::ptrue(const Packet4f & a)
```

AST · строки 401–404

```
402 Объявляет — Packet4i b = _mm_castps_si128(a);
403 Возвращает _mm_castsi128_ps(_mm_cmpeq_epi32(b, b))
```

<a id="sym-1795046"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 406 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::ptrue(const Packet2d & a)
```

AST · строки 406–409

```
407 Объявляет — Packet4i b = _mm_castpd_si128(a);
408 Возвращает _mm_castsi128_pd(_mm_cmpeq_epi32(b, b))
```

<a id="sym-1795047"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 412 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pand(const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_and_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 412–412

```
412 Возвращает _mm_and_ps(a,b)
```

<a id="sym-1795048"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 413 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pand(const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_and_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 413–413

```
413 Возвращает _mm_and_pd(a,b)
```

<a id="sym-1795049"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 414 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pand(const Packet4i & a,const Packet4i & b)
```

Возвращает результат _mm_and_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 414–414

```
414 Возвращает _mm_and_si128(a,b)
```

<a id="sym-1795050"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 415 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::pand(const Packet16b & a,const Packet16b & b)
```

Возвращает результат _mm_and_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 415–415

```
415 Возвращает _mm_and_si128(a,b)
```

<a id="sym-1795051"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 417 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::por(const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_or_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 417–417

```
417 Возвращает _mm_or_ps(a,b)
```

<a id="sym-1795052"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 418 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::por(const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_or_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 418–418

```
418 Возвращает _mm_or_pd(a,b)
```

<a id="sym-1795053"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 419 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::por(const Packet4i & a,const Packet4i & b)
```

Возвращает результат _mm_or_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 419–419

```
419 Возвращает _mm_or_si128(a,b)
```

<a id="sym-1795054"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 420 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::por(const Packet16b & a,const Packet16b & b)
```

Возвращает результат _mm_or_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 420–420

```
420 Возвращает _mm_or_si128(a,b)
```

<a id="sym-1795055"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 422 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pxor(const Packet4f & a,const Packet4f & b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_PACKET_MATH_SSE_H
```

Возвращает результат _mm_xor_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 422–422

```
422 Возвращает _mm_xor_ps(a,b)
```

<a id="sym-1795056"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 423 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pxor(const Packet2d & a,const Packet2d & b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_PACKET_MATH_SSE_H
```

Возвращает результат _mm_xor_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 423–423

```
423 Возвращает _mm_xor_pd(a,b)
```

<a id="sym-1795057"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 424 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pxor(const Packet4i & a,const Packet4i & b)
```

Возвращает результат _mm_xor_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 424–424

```
424 Возвращает _mm_xor_si128(a,b)
```

<a id="sym-1795058"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 425 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::pxor(const Packet16b & a,const Packet16b & b)
```

Возвращает результат _mm_xor_si128 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 425–425

```
425 Возвращает _mm_xor_si128(a,b)
```

<a id="sym-1795059"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 427 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pandnot(const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_andnot_ps с аргументами b,a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 427–427

```
427 Возвращает _mm_andnot_ps(b,a)
```

<a id="sym-1795060"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 428 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pandnot(const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_andnot_pd с аргументами b,a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 428–428

```
428 Возвращает _mm_andnot_pd(b,a)
```

<a id="sym-1795061"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 429 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pandnot(const Packet4i & a,const Packet4i & b)
```

Возвращает результат _mm_andnot_si128 с аргументами b,a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 429–429

```
429 Возвращает _mm_andnot_si128(b,a)
```

<a id="sym-1795062"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 431 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_le(const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_cmple_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–431

```
431 Возвращает _mm_cmple_ps(a,b)
```

<a id="sym-1795063"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 432 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_lt(const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_cmplt_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–432

```
432 Возвращает _mm_cmplt_ps(a,b)
```

<a id="sym-1795064"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 433 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_lt_or_nan(const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_cmpnge_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–433

```
433 Возвращает _mm_cmpnge_ps(a,b)
```

<a id="sym-1795065"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 434 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_eq(const Packet4f & a,const Packet4f & b)
```

Возвращает результат _mm_cmpeq_ps с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–434

```
434 Возвращает _mm_cmpeq_ps(a,b)
```

<a id="sym-1795066"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 436 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_le(const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_cmple_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает _mm_cmple_pd(a,b)
```

<a id="sym-1795067"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 437 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_lt(const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_cmplt_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–437

```
437 Возвращает _mm_cmplt_pd(a,b)
```

<a id="sym-1795068"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 438 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_lt_or_nan(const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_cmpnge_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–438

```
438 Возвращает _mm_cmpnge_pd(a,b)
```

<a id="sym-1795069"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 439 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_eq(const Packet2d & a,const Packet2d & b)
```

Возвращает результат _mm_cmpeq_pd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–439

```
439 Возвращает _mm_cmpeq_pd(a,b)
```

<a id="sym-1795070"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 441 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcmp_lt(const Packet4i & a,const Packet4i & b)
```

Возвращает результат _mm_cmplt_epi32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–441

```
441 Возвращает _mm_cmplt_epi32(a,b)
```

<a id="sym-1795071"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 442 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcmp_eq(const Packet4i & a,const Packet4i & b)
```

Возвращает результат _mm_cmpeq_epi32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–442

```
442 Возвращает _mm_cmpeq_epi32(a,b)
```

<a id="sym-1795072"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 443 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::pcmp_eq(const Packet16b & a,const Packet16b & b)
```

Возвращает результат _mm_cmpeq_epi8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–443

```
443 Возвращает _mm_cmpeq_epi8(a,b)
```

<a id="sym-1795073"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 444 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcmp_le(const Packet4i & a,const Packet4i & b)
```

AST · строки 444–444

```
444 Возвращает por(pcmp_lt(a,b), pcmp_eq(a,b))
```

<a id="sym-1795074"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 446 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmin(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 446–467

```
448 Операция — #define EIGEN_WORKAROUND_GCC_BUG !EIGEN_COMP_CLANG && EIGEN_COMP_GNUC && EIGEN_COMP_GNUC < 63
450 Ветка препроцессора — #if EIGEN_WORKAROUND_GCC_BUG
455   Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX
456     Объявляет — Packet4f res;
457     Операция — asm("vminps %[a], %[b], %[res]" : [res] "=x" (res) : [a] "x" (a), [b] "x" (b))
458     Ветка препроцессора — #else
459       Объявляет — Packet4f res = b;
460       Операция — asm("minps %[a], %[res]" : [res] "+x" (res) : [a] "x" (a))
462   Возвращает res
463   Ветка препроцессора — #else
465     Возвращает _mm_min_ps(b, a)
```

<a id="sym-1795075"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 468 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmin(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 468–486

```
469 Ветка препроцессора — #if EIGEN_WORKAROUND_GCC_BUG
474   Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX
475     Объявляет — Packet2d res;
476     Операция — asm("vminpd %[a], %[b], %[res]" : [res] "=x" (res) : [a] "x" (a), [b] "x" (b))
477     Ветка препроцессора — #else
478       Объявляет — Packet2d res = b;
479       Операция — asm("minpd %[a], %[res]" : [res] "+x" (res) : [a] "x" (a))
481   Возвращает res
482   Ветка препроцессора — #else
484     Возвращает _mm_min_pd(b, a)
```

<a id="sym-1795076"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 487 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmin(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 487–496

```
489 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE4_1
490   Возвращает _mm_min_epi32(a,b)
491   Ветка препроцессора — #else
493     Объявляет — Packet4i mask = _mm_cmplt_epi32(a,b);
494     Возвращает _mm_or_si128(_mm_and_si128(mask,a),_mm_andnot_si128(mask,b))
```

<a id="sym-1795077"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 499 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmax(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 499–517

```
500 Ветка препроцессора — #if EIGEN_WORKAROUND_GCC_BUG
505   Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX
506     Объявляет — Packet4f res;
507     Операция — asm("vmaxps %[a], %[b], %[res]" : [res] "=x" (res) : [a] "x" (a), [b] "x" (b))
508     Ветка препроцессора — #else
509       Объявляет — Packet4f res = b;
510       Операция — asm("maxps %[a], %[res]" : [res] "+x" (res) : [a] "x" (a))
512   Возвращает res
513   Ветка препроцессора — #else
515     Возвращает _mm_max_ps(b, a)
```

<a id="sym-1795078"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 518 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmax(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 518–536

```
519 Ветка препроцессора — #if EIGEN_WORKAROUND_GCC_BUG
524   Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX
525     Объявляет — Packet2d res;
526     Операция — asm("vmaxpd %[a], %[b], %[res]" : [res] "=x" (res) : [a] "x" (a), [b] "x" (b))
527     Ветка препроцессора — #else
528       Объявляет — Packet2d res = b;
529       Операция — asm("maxpd %[a], %[res]" : [res] "+x" (res) : [a] "x" (a))
531   Возвращает res
532   Ветка препроцессора — #else
534     Возвращает _mm_max_pd(b, a)
```

<a id="sym-1795079"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 537 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmax(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 537–546

```
539 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE4_1
540   Возвращает _mm_max_epi32(a,b)
541   Ветка препроцессора — #else
543     Объявляет — Packet4i mask = _mm_cmpgt_epi32(a,b);
544     Возвращает _mm_or_si128(_mm_and_si128(mask,a),_mm_andnot_si128(mask,b))
```

<a id="sym-1795080"></a>

## Eigen::internal::pminmax_propagate_numbers

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 549 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::pminmax_propagate_numbers(const Packet & a,const Packet & b,Op op)
```

AST · строки 549–555

```
552 Объявляет — Packet not_nan_mask_a = pcmp_eq(a, a);
553 Объявляет — Packet m = op(a, b);
554 Возвращает pselect<Packet>(not_nan_mask_a, m, b)
```

<a id="sym-1795081"></a>

## Eigen::internal::pminmax_propagate_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 558 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::pminmax_propagate_nan(const Packet & a,const Packet & b,Op op)
```

AST · строки 558–564

```
561 Объявляет — Packet not_nan_mask_a = pcmp_eq(a, a);
562 Объявляет — Packet m = op(b, a);
563 Возвращает pselect<Packet>(not_nan_mask_a, m, a)
```

<a id="sym-1795082"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 568 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmin(const Packet4f & a,const Packet4f & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmin<Packet4f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 568–570

```
569 Возвращает pminmax_propagate_numbers(a, b, pmin<Packet4f>)
```

<a id="sym-1795083"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 572 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmin(const Packet2d & a,const Packet2d & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmin<Packet2d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 572–574

```
573 Возвращает pminmax_propagate_numbers(a, b, pmin<Packet2d>)
```

<a id="sym-1795084"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 576 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmax(const Packet4f & a,const Packet4f & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmax<Packet4f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 576–578

```
577 Возвращает pminmax_propagate_numbers(a, b, pmax<Packet4f>)
```

<a id="sym-1795085"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 580 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmax(const Packet2d & a,const Packet2d & b)
```

Возвращает результат pminmax_propagate_numbers с аргументами a, b, pmax<Packet2d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 580–582

```
581 Возвращает pminmax_propagate_numbers(a, b, pmax<Packet2d>)
```

<a id="sym-1795086"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 584 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmin(const Packet4f & a,const Packet4f & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmin<Packet4f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 584–586

```
585 Возвращает pminmax_propagate_nan(a, b, pmin<Packet4f>)
```

<a id="sym-1795087"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 588 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmin(const Packet2d & a,const Packet2d & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmin<Packet2d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 588–590

```
589 Возвращает pminmax_propagate_nan(a, b, pmin<Packet2d>)
```

<a id="sym-1795088"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 592 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmax(const Packet4f & a,const Packet4f & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmax<Packet4f>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 592–594

```
593 Возвращает pminmax_propagate_nan(a, b, pmax<Packet4f>)
```

<a id="sym-1795089"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 596 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmax(const Packet2d & a,const Packet2d & b)
```

Возвращает результат pminmax_propagate_nan с аргументами a, b, pmax<Packet2d>. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 596–598

```
597 Возвращает pminmax_propagate_nan(a, b, pmax<Packet2d>)
```

<a id="sym-1795090"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 600 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::parithmetic_shift_right(const Packet4i & a)
```

Возвращает результат _mm_srai_epi32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–600

```
600 Возвращает _mm_srai_epi32(a,N)
```

<a id="sym-1795091"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 601 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::plogical_shift_right(const Packet4i & a)
```

Возвращает результат _mm_srli_epi32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–601

```
601 Возвращает _mm_srli_epi32(a,N)
```

<a id="sym-1795092"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 602 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::plogical_shift_left(const Packet4i & a)
```

Возвращает результат _mm_slli_epi32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–602

```
602 Возвращает _mm_slli_epi32(a,N)
```

<a id="sym-1795093"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 604 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pabs(const Packet4f & a)
```

AST · строки 604–608

```
606 Объявляет — const Packet4f mask = _mm_castsi128_ps(_mm_setr_epi32(0x7FFFFFFF,0x7FFFFFFF,0x7FFFFFFF,0x7FFFFFFF));
607 Возвращает _mm_and_ps(a,mask)
```

<a id="sym-1795094"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 609 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pabs(const Packet2d & a)
```

AST · строки 609–613

```
611 Объявляет — const Packet2d mask = _mm_castsi128_pd(_mm_setr_epi32(0xFFFFFFFF,0x7FFFFFFF,0xFFFFFFFF,0x7FFFFFFF));
612 Возвращает _mm_and_pd(a,mask)
```

<a id="sym-1795095"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 614 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pabs(const Packet4i & a)
```

AST · строки 614–622

```
616 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSSE3
617   Возвращает _mm_abs_epi32(a)
618   Ветка препроцессора — #else
619     Объявляет — Packet4i aux = _mm_srai_epi32(a,31);
620     Возвращает _mm_sub_epi32(_mm_xor_si128(a,aux),aux)
```

<a id="sym-1795096"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 625 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pround(const Packet4f & a)
```

Границы Ctags · строки 625–631

```
628 Объявляет — const Packet4f mask = pset1frombits<Packet4f>(0x80000000u);
629 Объявляет — const Packet4f prev0dot5 = pset1frombits<Packet4f>(0x3EFFFFFFu);
630 Возвращает _mm_round_ps(padd(por(pand(a, mask), prev0dot5), a), _MM_FROUND_TO_ZERO)
```

<a id="sym-1795097"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 633 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pround(const Packet2d & a)
```

Границы Ctags · строки 633–638

```
635 Объявляет — const Packet2d mask = _mm_castsi128_pd(_mm_set_epi64x(0x8000000000000000ull, 0x8000000000000000ull));
636 Объявляет — const Packet2d prev0dot5 = _mm_castsi128_pd(_mm_set_epi64x(0x3FDFFFFFFFFFFFFFull, 0x3FDFFFFFFFFFFFFFull));
637 Возвращает _mm_round_pd(padd(por(pand(a, mask), prev0dot5), a), _MM_FROUND_TO_ZERO)
```

<a id="sym-1795098"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 640 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::print(const Packet4f & a)
```

Возвращает результат _mm_round_ps с аргументами a, _MM_FROUND_CUR_DIRECTION. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 640–640

```
640 Возвращает _mm_round_ps(a, _MM_FROUND_CUR_DIRECTION)
```

<a id="sym-1795099"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 641 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::print(const Packet2d & a)
```

Возвращает результат _mm_round_pd с аргументами a, _MM_FROUND_CUR_DIRECTION. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 641–641

```
641 Возвращает _mm_round_pd(a, _MM_FROUND_CUR_DIRECTION)
```

<a id="sym-1795100"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 643 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pceil(const Packet4f & a)
```

Возвращает результат _mm_ceil_ps с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 643–643

```
643 Возвращает _mm_ceil_ps(a)
```

<a id="sym-1795101"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 644 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pceil(const Packet2d & a)
```

Возвращает результат _mm_ceil_pd с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 644–644

```
644 Возвращает _mm_ceil_pd(a)
```

<a id="sym-1795102"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 646 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pfloor(const Packet4f & a)
```

Возвращает результат _mm_floor_ps с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 646–646

```
646 Возвращает _mm_floor_ps(a)
```

<a id="sym-1795103"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 647 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pfloor(const Packet2d & a)
```

Возвращает результат _mm_floor_pd с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 647–647

```
647 Возвращает _mm_floor_pd(a)
```

<a id="sym-1795104"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 649 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::print(const Packet4f & a)
```

AST · строки 649–661

```
651 Объявляет — const Packet4f limit = pset1<Packet4f>(static_cast<float>(1<<23));
652 Объявляет — const Packet4f abs_a = pabs(a);
653 Объявляет — Packet4f r = padd(abs_a, limit);
655 Вызывает EIGEN_OPTIMIZATION_BARRIER(r)
656 Записывает в r значение psub(r, limit)
658 Записывает в r значение pselect(pcmp_lt(abs_a, limit), pselect(pcmp_lt(a, pzero(a)), pnegate(r), r), a)
660 Возвращает r
```

<a id="sym-1795105"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 663 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::print(const Packet2d & a)
```

AST · строки 663–675

```
665 Объявляет — const Packet2d limit = pset1<Packet2d>(static_cast<double>(1ull<<52));
666 Объявляет — const Packet2d abs_a = pabs(a);
667 Объявляет — Packet2d r = padd(abs_a, limit);
669 Вызывает EIGEN_OPTIMIZATION_BARRIER(r)
670 Записывает в r значение psub(r, limit)
672 Записывает в r значение pselect(pcmp_lt(abs_a, limit), pselect(pcmp_lt(a, pzero(a)), pnegate(r), r), a)
674 Возвращает r
```

<a id="sym-1795106"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 677 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pfloor(const Packet4f & a)
```

Границы Ctags · строки 677–685

```
679 Объявляет — const Packet4f cst_1 = pset1<Packet4f>(1.0f);
680 Объявляет — Packet4f tmp = print<Packet4f>(a);
682 Объявляет — Packet4f mask = _mm_cmpgt_ps(tmp, a);
683 Записывает в mask значение pand(mask, cst_1)
684 Возвращает psub(tmp, mask)
```

<a id="sym-1795107"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 687 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pfloor(const Packet2d & a)
```

Границы Ctags · строки 687–695

```
689 Объявляет — const Packet2d cst_1 = pset1<Packet2d>(1.0);
690 Объявляет — Packet2d tmp = print<Packet2d>(a);
692 Объявляет — Packet2d mask = _mm_cmpgt_pd(tmp, a);
693 Записывает в mask значение pand(mask, cst_1)
694 Возвращает psub(tmp, mask)
```

<a id="sym-1795108"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 697 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pceil(const Packet4f & a)
```

Границы Ctags · строки 697–705

```
699 Объявляет — const Packet4f cst_1 = pset1<Packet4f>(1.0f);
700 Объявляет — Packet4f tmp = print<Packet4f>(a);
702 Объявляет — Packet4f mask = _mm_cmplt_ps(tmp, a);
703 Записывает в mask значение pand(mask, cst_1)
704 Возвращает padd(tmp, mask)
```

<a id="sym-1795109"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 707 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pceil(const Packet2d & a)
```

Границы Ctags · строки 707–715

```
709 Объявляет — const Packet2d cst_1 = pset1<Packet2d>(1.0);
710 Объявляет — Packet2d tmp = print<Packet2d>(a);
712 Объявляет — Packet2d mask = _mm_cmplt_pd(tmp, a);
713 Записывает в mask значение pand(mask, cst_1)
714 Возвращает padd(tmp, mask)
```

<a id="sym-1795110"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 718 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pload(const float * from)
```

Границы Ctags с фрагментами · строки 718–718

```
718 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return _mm_load_ps(from);
```

<a id="sym-1795111"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 719 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pload(const double * from)
```

Границы Ctags с фрагментами · строки 719–719

```
719 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return _mm_load_pd(from);
```

<a id="sym-1795112"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 720 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pload(const int * from)
```

Границы Ctags с фрагментами · строки 720–720

```
720 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return _mm_load_si128(reinterpret_cast<const __m128i*>(from));
```

<a id="sym-1795113"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 721 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::pload(const bool * from)
```

Границы Ctags с фрагментами · строки 721–721

```
721 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return _mm_load_si128(reinterpret_cast<const __m128i*>(from));
```

<a id="sym-1795114"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 724 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::ploadu(const float * from)
```

Границы Ctags с фрагментами · строки 724–735

```
725 Операция — EIGEN_DEBUG_UNALIGNED_LOAD
726 Ветка препроцессора — #if (EIGEN_COMP_MSVC==1600)
729   Объявляет — __m128 res = _mm_loadl_pi(_mm_set1_ps(0.0f), (const __m64*)(from));
730   Записывает в res значение _mm_loadh_pi(res, (const __m64*)(from+2))
731   Возвращает res
732   Ветка препроцессора — #else
733     Возвращает _mm_loadu_ps(from)
```

<a id="sym-1795115"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 739 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::ploadu(const float * from)
```

Границы Ctags с фрагментами · строки 739–743

```
741 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm_loadu_ps(from);
```

<a id="sym-1795116"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 746 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::ploadu(const double * from)
```

Границы Ctags с фрагментами · строки 746–750

```
748 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm_loadu_pd(from);
```

<a id="sym-1795117"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 751 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::ploadu(const int * from)
```

Границы Ctags с фрагментами · строки 751–755

```
753 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm_loadu_si128(reinterpret_cast<const __m128i*>(from));
```

<a id="sym-1795118"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 756 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::ploadu(const bool * from)
```

Границы Ctags с фрагментами · строки 756–759

```
757 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return _mm_loadu_si128(reinterpret_cast<const __m128i*>(from));
```

<a id="sym-1795119"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 762 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::ploaddup(const float * from)
```

AST · строки 762–765

```
764 Возвращает vec4f_swizzle1(_mm_castpd_ps(_mm_load_sd(reinterpret_cast<const double*>(from))), 0, 0, 1, 1)
```

<a id="sym-1795120"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 766 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::ploaddup(const double * from)
```

AST · строки 766–767

```
767 Возвращает pset1<Packet2d>(from[0])
```

<a id="sym-1795121"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 768 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::ploaddup(const int * from)
```

AST · строки 768–773

```
770 Объявляет — Packet4i tmp;
771 Записывает в tmp значение _mm_loadl_epi64(reinterpret_cast<const __m128i*>(from))
772 Возвращает vec4i_swizzle1(tmp, 0, 0, 1, 1)
```

<a id="sym-1795122"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 777 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::ploaddup(const bool * from)
```

Границы Ctags · строки 777–781

```
779 Объявляет — __m128i tmp = _mm_castpd_si128(pload1<Packet2d>(reinterpret_cast<const double*>(from)));
780 Возвращает _mm_unpacklo_epi8(tmp, tmp)
```

<a id="sym-1795123"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 786 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::ploadquad(const bool * from)
```

AST · строки 786–790

```
787 Объявляет — __m128i tmp = _mm_castps_si128(pload1<Packet4f>(reinterpret_cast<const float*>(from)));
788 Записывает в tmp значение _mm_unpacklo_epi8(tmp, tmp)
789 Возвращает _mm_unpacklo_epi16(tmp, tmp)
```

<a id="sym-1795124"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 792 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(float * to,const Packet4f & from)
```

AST · строки 792–792

```
792 Объявляет — EIGEN_DEBUG_ALIGNED_STORE _mm_store_ps(to, from);
```

<a id="sym-1795125"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 793 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(double * to,const Packet2d & from)
```

AST · строки 793–793

```
793 Объявляет — EIGEN_DEBUG_ALIGNED_STORE _mm_store_pd(to, from);
```

<a id="sym-1795126"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 794 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int * to,const Packet4i & from)
```

AST · строки 794–794

```
794 Объявляет — EIGEN_DEBUG_ALIGNED_STORE _mm_store_si128(reinterpret_cast<__m128i*>(to), from);
```

<a id="sym-1795127"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 795 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(bool * to,const Packet16b & from)
```

AST · строки 795–795

```
795 Объявляет — EIGEN_DEBUG_ALIGNED_STORE _mm_store_si128(reinterpret_cast<__m128i*>(to), from);
```

<a id="sym-1795128"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 797 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(double * to,const Packet2d & from)
```

AST · строки 797–797

```
797 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE _mm_storeu_pd(to, from);
```

<a id="sym-1795129"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 798 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(float * to,const Packet4f & from)
```

AST · строки 798–798

```
798 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE _mm_storeu_ps(to, from);
```

<a id="sym-1795130"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 799 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int * to,const Packet4i & from)
```

AST · строки 799–799

```
799 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE _mm_storeu_si128(reinterpret_cast<__m128i*>(to), from);
```

<a id="sym-1795131"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 800 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(bool * to,const Packet16b & from)
```

AST · строки 800–800

```
800 Объявляет — EIGEN_DEBUG_ALIGNED_STORE _mm_storeu_si128(reinterpret_cast<__m128i*>(to), from);
```

<a id="sym-1795132"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 802 · function

```
EIGEN_DEVICE_FUNC Packet4f Eigen::internal::pgather(const float * from,Index stride)
```

Возвращает результат _mm_set_ps с аргументами from[3*stride], from[2*stride], from[1*stride], from[0*stride]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 802–805

```
804 Возвращает _mm_set_ps(from[3*stride], from[2*stride], from[1*stride], from[0*stride])
```

<a id="sym-1795133"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 806 · function

```
EIGEN_DEVICE_FUNC Packet2d Eigen::internal::pgather(const double * from,Index stride)
```

Возвращает результат _mm_set_pd с аргументами from[1*stride], from[0*stride]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 806–809

```
808 Возвращает _mm_set_pd(from[1*stride], from[0*stride])
```

<a id="sym-1795134"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 810 · function

```
EIGEN_DEVICE_FUNC Packet4i Eigen::internal::pgather(const int * from,Index stride)
```

Возвращает результат _mm_set_epi32 с аргументами from[3*stride], from[2*stride], from[1*stride], from[0*stride]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 810–813

```
812 Возвращает _mm_set_epi32(from[3*stride], from[2*stride], from[1*stride], from[0*stride])
```

<a id="sym-1795135"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 815 · function

```
EIGEN_DEVICE_FUNC Packet16b Eigen::internal::pgather(const bool * from,Index stride)
```

Возвращает результат _mm_set_epi8 с аргументами from[15*stride], from[14*stride], from[13*stride], from[12*stride], from[11*stride], from[10*stride], from[9*stride], from[8*stride], from[7*stride], from[6*stride], from[5*stride], from[4*stride], from[3*stride], from[2*stride], from[1*stride], from[0*stride]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 815–821

```
817 Возвращает _mm_set_epi8(from[15*stride], from[14*stride], from[13*stride], from[12*stride], from[11*stride], from[10*stride], from[9*stride], from[8*stride], from[7*stride], from[6*stride], from[5*stride], from[4*stride], from[3*stride], from[2*stride], from[1*stride], from[0*stride])
```

<a id="sym-1795136"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 823 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(float * to,const Packet4f & from,Index stride)
```

AST · строки 823–829

```
825 Записывает в to[stride*0] значение _mm_cvtss_f32(from)
826 Записывает в to[stride*1] значение _mm_cvtss_f32(_mm_shuffle_ps(from, from, 1))
827 Записывает в to[stride*2] значение _mm_cvtss_f32(_mm_shuffle_ps(from, from, 2))
828 Записывает в to[stride*3] значение _mm_cvtss_f32(_mm_shuffle_ps(from, from, 3))
```

<a id="sym-1795137"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 830 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(double * to,const Packet2d & from,Index stride)
```

AST · строки 830–834

```
832 Записывает в to[stride*0] значение _mm_cvtsd_f64(from)
833 Записывает в to[stride*1] значение _mm_cvtsd_f64(_mm_shuffle_pd(from, from, 1))
```

<a id="sym-1795138"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 835 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(int * to,const Packet4i & from,Index stride)
```

AST · строки 835–841

```
837 Записывает в to[stride*0] значение _mm_cvtsi128_si32(from)
838 Записывает в to[stride*1] значение _mm_cvtsi128_si32(_mm_shuffle_epi32(from, 1))
839 Записывает в to[stride*2] значение _mm_cvtsi128_si32(_mm_shuffle_epi32(from, 2))
840 Записывает в to[stride*3] значение _mm_cvtsi128_si32(_mm_shuffle_epi32(from, 3))
```

<a id="sym-1795139"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 842 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(bool * to,const Packet16b & from,Index stride)
```

AST · строки 842–848

```
844 Записывает в to[4*stride*0] значение _mm_cvtsi128_si32(from)
845 Записывает в to[4*stride*1] значение _mm_cvtsi128_si32(_mm_shuffle_epi32(from, 1))
846 Записывает в to[4*stride*2] значение _mm_cvtsi128_si32(_mm_shuffle_epi32(from, 2))
847 Записывает в to[4*stride*3] значение _mm_cvtsi128_si32(_mm_shuffle_epi32(from, 3))
```

<a id="sym-1795140"></a>

## Eigen::internal::pstore1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 852 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore1(float * to,const float & a)
```

AST · строки 852–856

```
854 Объявляет — Packet4f pa = _mm_set_ss(a);
855 Вызывает pstore(to, Packet4f(vec4f_swizzle1(pa,0,0,0,0)))
```

<a id="sym-1795141"></a>

## Eigen::internal::pstore1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 858 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore1(double * to,const double & a)
```

AST · строки 858–862

```
860 Объявляет — Packet2d pa = _mm_set_sd(a);
861 Вызывает pstore(to, Packet2d(vec2d_swizzle1(pa,0,0)))
```

<a id="sym-1795142"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 871 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const float * addr)
```

AST · строки 871–871

```
871 Вызывает _mm_prefetch((SsePrefetchPtrType)(addr), _MM_HINT_T0)
```

<a id="sym-1795143"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 872 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const double * addr)
```

AST · строки 872–872

```
872 Вызывает _mm_prefetch((SsePrefetchPtrType)(addr), _MM_HINT_T0)
```

<a id="sym-1795144"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 873 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const int * addr)
```

AST · строки 873–873

```
873 Вызывает _mm_prefetch((SsePrefetchPtrType)(addr), _MM_HINT_T0)
```

<a id="sym-1795145"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 879 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::pfirst(const Packet4f & a)
```

Возвращает результат индексирования a.m128_f32 значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа a.m128_f32.

AST · строки 879–879

```
879 Возвращает a.m128_f32[0]
```

<a id="sym-1795146"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 880 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::pfirst(const Packet2d & a)
```

Возвращает результат индексирования a.m128d_f64 значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа a.m128d_f64.

AST · строки 880–880

```
880 Возвращает a.m128d_f64[0]
```

<a id="sym-1795147"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 881 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::pfirst(const Packet4i & a)
```

AST · строки 881–881

```
881 Объявляет — int x = _mm_cvtsi128_si32(a);
881 Возвращает x
```

<a id="sym-1795148"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 884 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::pfirst(const Packet4f & a)
```

AST · строки 884–884

```
884 Объявляет — float x = _mm_cvtss_f32(a);
884 Возвращает x
```

<a id="sym-1795149"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 885 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::pfirst(const Packet2d & a)
```

AST · строки 885–885

```
885 Объявляет — double x = _mm_cvtsd_f64(a);
885 Возвращает x
```

<a id="sym-1795150"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 886 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::pfirst(const Packet4i & a)
```

AST · строки 886–886

```
886 Объявляет — int x = _mm_cvtsi128_si32(a);
886 Возвращает x
```

<a id="sym-1795151"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 888 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::pfirst(const Packet4f & a)
```

Возвращает результат _mm_cvtss_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–888

```
888 Возвращает _mm_cvtss_f32(a)
```

<a id="sym-1795152"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 889 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::pfirst(const Packet2d & a)
```

Возвращает результат _mm_cvtsd_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 889–889

```
889 Возвращает _mm_cvtsd_f64(a)
```

<a id="sym-1795153"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 890 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::pfirst(const Packet4i & a)
```

Возвращает результат _mm_cvtsi128_si32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–890

```
890 Возвращает _mm_cvtsi128_si32(a)
```

<a id="sym-1795154"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 892 · function

```
EIGEN_STRONG_INLINE bool Eigen::internal::pfirst(const Packet16b & a)
```

AST · строки 892–892

```
892 Объявляет — int x = _mm_cvtsi128_si32(a);
892 Возвращает static_cast<bool>(x & 1)
```

<a id="sym-1795155"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 894 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::preverse(const Packet4f & a)
```

Возвращает результат _mm_shuffle_ps с аргументами a,a,0x1B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 894–894

```
894 Возвращает _mm_shuffle_ps(a,a,0x1B)
```

<a id="sym-1795156"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 895 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::preverse(const Packet2d & a)
```

Возвращает результат _mm_shuffle_pd с аргументами a,a,0x1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 895–895

```
895 Возвращает _mm_shuffle_pd(a,a,0x1)
```

<a id="sym-1795157"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 896 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::preverse(const Packet4i & a)
```

Возвращает результат _mm_shuffle_epi32 с аргументами a,0x1B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 896–896

```
896 Возвращает _mm_shuffle_epi32(a,0x1B)
```

<a id="sym-1795158"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 897 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::preverse(const Packet16b & a)
```

AST · строки 897–906

```
898 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSSE3
899   Объявляет — __m128i mask = _mm_set_epi8(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
900   Возвращает _mm_shuffle_epi8(a, mask)
901   Ветка препроцессора — #else
902     Объявляет — Packet16b tmp = _mm_shuffle_epi32(a, _MM_SHUFFLE(0, 1, 2, 3));
903     Записывает в tmp значение _mm_shufflehi_epi16(_mm_shufflelo_epi16(tmp, _MM_SHUFFLE(2, 3, 0, 1)), _MM_SHUFFLE(2, 3, 0, 1))
904     Возвращает _mm_or_si128(_mm_slli_epi16(tmp, 8), _mm_srli_epi16(tmp, 8))
```

<a id="sym-1795159"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 908 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pfrexp(const Packet4f & a,Packet4f & exponent)
```

Возвращает результат pfrexp_generic с аргументами a,exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 908–910

```
909 Возвращает pfrexp_generic(a,exponent)
```

<a id="sym-1795160"></a>

## Eigen::internal::pfrexp_generic_get_biased_exponent

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 915 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pfrexp_generic_get_biased_exponent(const Packet2d & a)
```

AST · строки 915–919

```
916 Объявляет — const Packet2d cst_exp_mask = pset1frombits<Packet2d>(static_cast<uint64_t>(0x7ff0000000000000ull));
917 Объявляет — __m128i a_expo = _mm_srli_epi64(_mm_castpd_si128(pand(a, cst_exp_mask)), 52);
918 Возвращает _mm_cvtepi32_pd(vec4i_swizzle1(a_expo, 0, 2, 1, 3))
```

<a id="sym-1795161"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 921 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pfrexp(const Packet2d & a,Packet2d & exponent)
```

Возвращает результат pfrexp_generic с аргументами a, exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 921–923

```
922 Возвращает pfrexp_generic(a, exponent)
```

<a id="sym-1795162"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 925 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pldexp(const Packet4f & a,const Packet4f & exponent)
```

Возвращает результат pldexp_generic с аргументами a,exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 925–927

```
926 Возвращает pldexp_generic(a,exponent)
```

<a id="sym-1795163"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 931 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pldexp(const Packet2d & a,const Packet2d & exponent)
```

Границы Ctags · строки 931–948

```
933 Объявляет — const Packet2d max_exponent = pset1<Packet2d>(2099.0);
934 Объявляет — const Packet2d e = pmin(pmax(exponent, pnegate(max_exponent)), max_exponent);
937 Объявляет — const Packet4i ei = vec4i_swizzle1(_mm_cvtpd_epi32(e), 0, 3, 1, 3);
940 Объявляет — const Packet4i bias = _mm_set_epi32(0, 1023, 0, 1023);
941 Объявляет — Packet4i b = parithmetic_shift_right<2>(ei);
942 Объявляет — Packet2d c = _mm_castsi128_pd(_mm_slli_epi64(padd(b, bias), 52));
943 Объявляет — Packet2d out = pmul(pmul(pmul(a, c), c), c);
944 Записывает в b значение psub(psub(psub(ei, b), b), b)
945 Записывает в c значение _mm_castsi128_pd(_mm_slli_epi64(padd(b, bias), 52))
946 Записывает в out значение pmul(out, c)
947 Возвращает out
```

<a id="sym-1795164"></a>

## Eigen::internal::pbroadcast4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 953 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pbroadcast4(const float * a,Packet4f & a0,Packet4f & a1,Packet4f & a2,Packet4f & a3)
```

AST · строки 953–961

```
956 Записывает в a3 значение pload<Packet4f>(a)
957 Записывает в a0 значение vec4f_swizzle1(a3, 0,0,0,0)
958 Записывает в a1 значение vec4f_swizzle1(a3, 1,1,1,1)
959 Записывает в a2 значение vec4f_swizzle1(a3, 2,2,2,2)
960 Записывает в a3 значение vec4f_swizzle1(a3, 3,3,3,3)
```

<a id="sym-1795165"></a>

## Eigen::internal::pbroadcast4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 963 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pbroadcast4(const double * a,Packet2d & a0,Packet2d & a1,Packet2d & a2,Packet2d & a3)
```

AST · строки 963–979

```
966 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE3
967   Записывает в a0 значение _mm_loaddup_pd(a+0)
968   Записывает в a1 значение _mm_loaddup_pd(a+1)
969   Записывает в a2 значение _mm_loaddup_pd(a+2)
970   Записывает в a3 значение _mm_loaddup_pd(a+3)
971   Ветка препроцессора — #else
972     Записывает в a1 значение pload<Packet2d>(a)
973     Записывает в a0 значение vec2d_swizzle1(a1, 0,0)
974     Записывает в a1 значение vec2d_swizzle1(a1, 1,1)
975     Записывает в a3 значение pload<Packet2d>(a+2)
976     Записывает в a2 значение vec2d_swizzle1(a3, 0,0)
977     Записывает в a3 значение vec2d_swizzle1(a3, 1,1)
```

<a id="sym-1795166"></a>

## Eigen::internal::punpackp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 982 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::punpackp(Packet4f * vecs)
```

AST · строки 982–988

```
984 Записывает в vecs[1] значение _mm_castsi128_ps(_mm_shuffle_epi32(_mm_castps_si128(vecs[0]), 0x55))
985 Записывает в vecs[2] значение _mm_castsi128_ps(_mm_shuffle_epi32(_mm_castps_si128(vecs[0]), 0xAA))
986 Записывает в vecs[3] значение _mm_castsi128_ps(_mm_shuffle_epi32(_mm_castps_si128(vecs[0]), 0xFF))
987 Записывает в vecs[0] значение _mm_castsi128_ps(_mm_shuffle_epi32(_mm_castps_si128(vecs[0]), 0x00))
```

<a id="sym-1795167"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 990 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux(const Packet4f & a)
```

AST · строки 990–1001

```
998 Объявляет — Packet4f tmp = _mm_add_ps(a, _mm_movehl_ps(a,a));
999 Возвращает pfirst<Packet4f>(_mm_add_ss(tmp, _mm_shuffle_ps(tmp,tmp, 1)))
```

<a id="sym-1795168"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1003 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux(const Packet2d & a)
```

AST · строки 1003–1012

```
1010 Возвращает pfirst<Packet2d>(_mm_add_sd(a, _mm_unpackhi_pd(a,a)))
```

<a id="sym-1795169"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1015 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::predux(const Packet4i & a)
```

AST · строки 1015–1019

```
1017 Объявляет — Packet4i tmp0 = _mm_hadd_epi32(a,a);
1018 Возвращает pfirst<Packet4i>(_mm_hadd_epi32(tmp0,tmp0))
```

<a id="sym-1795170"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1022 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::predux(const Packet4i & a)
```

AST · строки 1022–1026

```
1024 Объявляет — Packet4i tmp = _mm_add_epi32(a, _mm_unpackhi_epi64(a,a));
1025 Возвращает pfirst(tmp) + pfirst<Packet4i>(_mm_shuffle_epi32(tmp, 1))
```

<a id="sym-1795171"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1029 · function

```
EIGEN_STRONG_INLINE bool Eigen::internal::predux(const Packet16b & a)
```

AST · строки 1029–1032

```
1030 Объявляет — Packet4i tmp = _mm_or_si128(a, _mm_unpackhi_epi64(a,a));
1031 Возвращает (pfirst(tmp) != 0) || (pfirst<Packet4i>(_mm_shuffle_epi32(tmp, 1)) != 0)
```

<a id="sym-1795172"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1038 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_mul(const Packet4f & a)
```

AST · строки 1038–1042

```
1040 Объявляет — Packet4f tmp = _mm_mul_ps(a, _mm_movehl_ps(a,a));
1041 Возвращает pfirst<Packet4f>(_mm_mul_ss(tmp, _mm_shuffle_ps(tmp,tmp, 1)))
```

<a id="sym-1795173"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1043 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_mul(const Packet2d & a)
```

AST · строки 1043–1046

```
1045 Возвращает pfirst<Packet2d>(_mm_mul_sd(a, _mm_unpackhi_pd(a,a)))
```

<a id="sym-1795174"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1047 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::predux_mul(const Packet4i & a)
```

AST с фрагментами · строки 1047–1055

```
1052 Объявляет — EIGEN_ALIGN16 int aux[4];
1053 Вызывает pstore(aux, a)
1054 Возвращает (aux[0] * aux[1]) * (aux[2] * aux[3])
```

<a id="sym-1795175"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1057 · function

```
EIGEN_STRONG_INLINE bool Eigen::internal::predux_mul(const Packet16b & a)
```

AST · строки 1057–1061

```
1058 Объявляет — Packet4i tmp = _mm_and_si128(a, _mm_unpackhi_epi64(a,a));
1059 Возвращает ((pfirst<Packet4i>(tmp) == 0x01010101) && (pfirst<Packet4i>(_mm_shuffle_epi32(tmp, 1)) == 0x01010101))
```

<a id="sym-1795176"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1064 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_min(const Packet4f & a)
```

AST · строки 1064–1068

```
1066 Объявляет — Packet4f tmp = _mm_min_ps(a, _mm_movehl_ps(a,a));
1067 Возвращает pfirst<Packet4f>(_mm_min_ss(tmp, _mm_shuffle_ps(tmp,tmp, 1)))
```

<a id="sym-1795177"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1069 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_min(const Packet2d & a)
```

AST · строки 1069–1072

```
1071 Возвращает pfirst<Packet2d>(_mm_min_sd(a, _mm_unpackhi_pd(a,a)))
```

<a id="sym-1795178"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1073 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::predux_min(const Packet4i & a)
```

AST с фрагментами · строки 1073–1087

```
1075 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE4_1
1076   Объявляет — Packet4i tmp = _mm_min_epi32(a, _mm_shuffle_epi32(a, _MM_SHUFFLE(0,0,3,2)));
1077   Возвращает pfirst<Packet4i>(_mm_min_epi32(tmp,_mm_shuffle_epi32(tmp, 1)))
1078   Ветка препроцессора — #else
1081     Объявляет — EIGEN_ALIGN16 int aux[4];
1082     Вызывает pstore(aux, a)
1083     Объявляет — int aux0 = aux[0]<aux[1] ? aux[0] : aux[1];
1084     Объявляет — int aux2 = aux[2]<aux[3] ? aux[2] : aux[3];
1085     Возвращает aux0<aux2 ? aux0 : aux2
```

<a id="sym-1795179"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1090 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_max(const Packet4f & a)
```

AST · строки 1090–1094

```
1092 Объявляет — Packet4f tmp = _mm_max_ps(a, _mm_movehl_ps(a,a));
1093 Возвращает pfirst<Packet4f>(_mm_max_ss(tmp, _mm_shuffle_ps(tmp,tmp, 1)))
```

<a id="sym-1795180"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1095 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_max(const Packet2d & a)
```

AST · строки 1095–1098

```
1097 Возвращает pfirst<Packet2d>(_mm_max_sd(a, _mm_unpackhi_pd(a,a)))
```

<a id="sym-1795181"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1099 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::predux_max(const Packet4i & a)
```

AST с фрагментами · строки 1099–1113

```
1101 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE4_1
1102   Объявляет — Packet4i tmp = _mm_max_epi32(a, _mm_shuffle_epi32(a, _MM_SHUFFLE(0,0,3,2)));
1103   Возвращает pfirst<Packet4i>(_mm_max_epi32(tmp,_mm_shuffle_epi32(tmp, 1)))
1104   Ветка препроцессора — #else
1107     Объявляет — EIGEN_ALIGN16 int aux[4];
1108     Вызывает pstore(aux, a)
1109     Объявляет — int aux0 = aux[0]>aux[1] ? aux[0] : aux[1];
1110     Объявляет — int aux2 = aux[2]>aux[3] ? aux[2] : aux[3];
1111     Возвращает aux0>aux2 ? aux0 : aux2
```

<a id="sym-1795182"></a>

## Eigen::internal::predux_any

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1121 · function

```
EIGEN_STRONG_INLINE bool Eigen::internal::predux_any(const Packet4f & x)
```

AST · строки 1121–1124

```
1123 Возвращает _mm_movemask_ps(x) != 0x0
```

<a id="sym-1795183"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1127 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet4f,4> & kernel)
```

Передаёт управление _MM_TRANSPOSE4_PS с аргументами kernel.packet[0], kernel.packet[1], kernel.packet[2], kernel.packet[3]. Сам вызов записан как отдельная инструкция.

AST · строки 1127–1129

```
1128 Вызывает _MM_TRANSPOSE4_PS(kernel.packet[0], kernel.packet[1], kernel.packet[2], kernel.packet[3])
```

<a id="sym-1795184"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1132 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet2d,2> & kernel)
```

AST · строки 1132–1136

```
1133 Объявляет — __m128d tmp = _mm_unpackhi_pd(kernel.packet[0], kernel.packet[1]);
1134 Записывает в kernel.packet[0] значение _mm_unpacklo_pd(kernel.packet[0], kernel.packet[1])
1135 Записывает в kernel.packet[1] значение tmp
```

<a id="sym-1795185"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1139 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet4i,4> & kernel)
```

AST · строки 1139–1149

```
1140 Объявляет — __m128i T0 = _mm_unpacklo_epi32(kernel.packet[0], kernel.packet[1]);
1141 Объявляет — __m128i T1 = _mm_unpacklo_epi32(kernel.packet[2], kernel.packet[3]);
1142 Объявляет — __m128i T2 = _mm_unpackhi_epi32(kernel.packet[0], kernel.packet[1]);
1143 Объявляет — __m128i T3 = _mm_unpackhi_epi32(kernel.packet[2], kernel.packet[3]);
1145 Записывает в kernel.packet[0] значение _mm_unpacklo_epi64(T0, T1)
1146 Записывает в kernel.packet[1] значение _mm_unpackhi_epi64(T0, T1)
1147 Записывает в kernel.packet[2] значение _mm_unpacklo_epi64(T2, T3)
1148 Записывает в kernel.packet[3] значение _mm_unpackhi_epi64(T2, T3)
```

<a id="sym-1795186"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1152 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet16b,4> & kernel)
```

AST · строки 1152–1161

```
1153 Объявляет — __m128i T0 = _mm_unpacklo_epi8(kernel.packet[0], kernel.packet[1]);
1154 Объявляет — __m128i T1 = _mm_unpackhi_epi8(kernel.packet[0], kernel.packet[1]);
1155 Объявляет — __m128i T2 = _mm_unpacklo_epi8(kernel.packet[2], kernel.packet[3]);
1156 Объявляет — __m128i T3 = _mm_unpackhi_epi8(kernel.packet[2], kernel.packet[3]);
1157 Записывает в kernel.packet[0] значение _mm_unpacklo_epi16(T0, T2)
1158 Записывает в kernel.packet[1] значение _mm_unpackhi_epi16(T0, T2)
1159 Записывает в kernel.packet[2] значение _mm_unpacklo_epi16(T1, T3)
1160 Записывает в kernel.packet[3] значение _mm_unpackhi_epi16(T1, T3)
```

<a id="sym-1795187"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1164 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet16b,16> & kernel)
```

AST · строки 1164–1243

```
1176 Объявляет — __m128i t0 = _mm_unpacklo_epi8(kernel.packet[0], kernel.packet[1]);
1177 Объявляет — __m128i t1 = _mm_unpackhi_epi8(kernel.packet[0], kernel.packet[1]);
1178 Объявляет — __m128i t2 = _mm_unpacklo_epi8(kernel.packet[2], kernel.packet[3]);
1179 Объявляет — __m128i t3 = _mm_unpackhi_epi8(kernel.packet[2], kernel.packet[3]);
1180 Объявляет — __m128i t4 = _mm_unpacklo_epi8(kernel.packet[4], kernel.packet[5]);
1181 Объявляет — __m128i t5 = _mm_unpackhi_epi8(kernel.packet[4], kernel.packet[5]);
1182 Объявляет — __m128i t6 = _mm_unpacklo_epi8(kernel.packet[6], kernel.packet[7]);
1183 Объявляет — __m128i t7 = _mm_unpackhi_epi8(kernel.packet[6], kernel.packet[7]);
1184 Объявляет — __m128i t8 = _mm_unpacklo_epi8(kernel.packet[8], kernel.packet[9]);
1185 Объявляет — __m128i t9 = _mm_unpackhi_epi8(kernel.packet[8], kernel.packet[9]);
1186 Объявляет — __m128i ta = _mm_unpacklo_epi8(kernel.packet[10], kernel.packet[11]);
1187 Объявляет — __m128i tb = _mm_unpackhi_epi8(kernel.packet[10], kernel.packet[11]);
1188 Объявляет — __m128i tc = _mm_unpacklo_epi8(kernel.packet[12], kernel.packet[13]);
1189 Объявляет — __m128i td = _mm_unpackhi_epi8(kernel.packet[12], kernel.packet[13]);
1190 Объявляет — __m128i te = _mm_unpacklo_epi8(kernel.packet[14], kernel.packet[15]);
1191 Объявляет — __m128i tf = _mm_unpackhi_epi8(kernel.packet[14], kernel.packet[15]);
1193 Объявляет — __m128i s0 = _mm_unpacklo_epi16(t0, t2);
1194 Объявляет — __m128i s1 = _mm_unpackhi_epi16(t0, t2);
1195 Объявляет — __m128i s2 = _mm_unpacklo_epi16(t1, t3);
1196 Объявляет — __m128i s3 = _mm_unpackhi_epi16(t1, t3);
1197 Объявляет — __m128i s4 = _mm_unpacklo_epi16(t4, t6);
1198 Объявляет — __m128i s5 = _mm_unpackhi_epi16(t4, t6);
1199 Объявляет — __m128i s6 = _mm_unpacklo_epi16(t5, t7);
1200 Объявляет — __m128i s7 = _mm_unpackhi_epi16(t5, t7);
1201 Объявляет — __m128i s8 = _mm_unpacklo_epi16(t8, ta);
1202 Объявляет — __m128i s9 = _mm_unpackhi_epi16(t8, ta);
1203 Объявляет — __m128i sa = _mm_unpacklo_epi16(t9, tb);
1204 Объявляет — __m128i sb = _mm_unpackhi_epi16(t9, tb);
1205 Объявляет — __m128i sc = _mm_unpacklo_epi16(tc, te);
1206 Объявляет — __m128i sd = _mm_unpackhi_epi16(tc, te);
1207 Объявляет — __m128i se = _mm_unpacklo_epi16(td, tf);
1208 Объявляет — __m128i sf = _mm_unpackhi_epi16(td, tf);
1210 Объявляет — __m128i u0 = _mm_unpacklo_epi32(s0, s4);
1211 Объявляет — __m128i u1 = _mm_unpackhi_epi32(s0, s4);
1212 Объявляет — __m128i u2 = _mm_unpacklo_epi32(s1, s5);
1213 Объявляет — __m128i u3 = _mm_unpackhi_epi32(s1, s5);
1214 Объявляет — __m128i u4 = _mm_unpacklo_epi32(s2, s6);
1215 Объявляет — __m128i u5 = _mm_unpackhi_epi32(s2, s6);
1216 Объявляет — __m128i u6 = _mm_unpacklo_epi32(s3, s7);
1217 Объявляет — __m128i u7 = _mm_unpackhi_epi32(s3, s7);
1218 Объявляет — __m128i u8 = _mm_unpacklo_epi32(s8, sc);
1219 Объявляет — __m128i u9 = _mm_unpackhi_epi32(s8, sc);
1220 Объявляет — __m128i ua = _mm_unpacklo_epi32(s9, sd);
1221 Объявляет — __m128i ub = _mm_unpackhi_epi32(s9, sd);
1222 Объявляет — __m128i uc = _mm_unpacklo_epi32(sa, se);
1223 Объявляет — __m128i ud = _mm_unpackhi_epi32(sa, se);
1224 Объявляет — __m128i ue = _mm_unpacklo_epi32(sb, sf);
1225 Объявляет — __m128i uf = _mm_unpackhi_epi32(sb, sf);
1227 Записывает в kernel.packet[0] значение _mm_unpacklo_epi64(u0, u8)
1228 Записывает в kernel.packet[1] значение _mm_unpackhi_epi64(u0, u8)
1229 Записывает в kernel.packet[2] значение _mm_unpacklo_epi64(u1, u9)
1230 Записывает в kernel.packet[3] значение _mm_unpackhi_epi64(u1, u9)
1231 Записывает в kernel.packet[4] значение _mm_unpacklo_epi64(u2, ua)
1232 Записывает в kernel.packet[5] значение _mm_unpackhi_epi64(u2, ua)
1233 Записывает в kernel.packet[6] значение _mm_unpacklo_epi64(u3, ub)
1234 Записывает в kernel.packet[7] значение _mm_unpackhi_epi64(u3, ub)
1235 Записывает в kernel.packet[8] значение _mm_unpacklo_epi64(u4, uc)
1236 Записывает в kernel.packet[9] значение _mm_unpackhi_epi64(u4, uc)
1237 Записывает в kernel.packet[10] значение _mm_unpacklo_epi64(u5, ud)
1238 Записывает в kernel.packet[11] значение _mm_unpackhi_epi64(u5, ud)
1239 Записывает в kernel.packet[12] значение _mm_unpacklo_epi64(u6, ue)
1240 Записывает в kernel.packet[13] значение _mm_unpackhi_epi64(u6, ue)
1241 Записывает в kernel.packet[14] значение _mm_unpacklo_epi64(u7, uf)
1242 Записывает в kernel.packet[15] значение _mm_unpackhi_epi64(u7, uf)
```

<a id="sym-1795188"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1245 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pblend(const Selector<4> & ifPacket,const Packet4i & thenPacket,const Packet4i & elsePacket)
```

AST · строки 1245–1254

```
1246 Объявляет — const __m128i zero = _mm_setzero_si128();
1247 Объявляет — const __m128i select = _mm_set_epi32(ifPacket.select[3], ifPacket.select[2], ifPacket.select[1], ifPacket.select[0]);
1248 Объявляет — __m128i false_mask = _mm_cmpeq_epi32(select, zero);
1249 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE4_1
1250   Возвращает _mm_blendv_epi8(thenPacket, elsePacket, false_mask)
1251   Ветка препроцессора — #else
1252     Возвращает _mm_or_si128(_mm_andnot_si128(false_mask, thenPacket), _mm_and_si128(false_mask, elsePacket))
```

<a id="sym-1795189"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1255 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pblend(const Selector<4> & ifPacket,const Packet4f & thenPacket,const Packet4f & elsePacket)
```

AST · строки 1255–1264

```
1256 Объявляет — const __m128 zero = _mm_setzero_ps();
1257 Объявляет — const __m128 select = _mm_set_ps(ifPacket.select[3], ifPacket.select[2], ifPacket.select[1], ifPacket.select[0]);
1258 Объявляет — __m128 false_mask = _mm_cmpeq_ps(select, zero);
1259 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE4_1
1260   Возвращает _mm_blendv_ps(thenPacket, elsePacket, false_mask)
1261   Ветка препроцессора — #else
1262     Возвращает _mm_or_ps(_mm_andnot_ps(false_mask, thenPacket), _mm_and_ps(false_mask, elsePacket))
```

<a id="sym-1795190"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1265 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pblend(const Selector<2> & ifPacket,const Packet2d & thenPacket,const Packet2d & elsePacket)
```

AST · строки 1265–1274

```
1266 Объявляет — const __m128d zero = _mm_setzero_pd();
1267 Объявляет — const __m128d select = _mm_set_pd(ifPacket.select[1], ifPacket.select[0]);
1268 Объявляет — __m128d false_mask = _mm_cmpeq_pd(select, zero);
1269 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE4_1
1270   Возвращает _mm_blendv_pd(thenPacket, elsePacket, false_mask)
1271   Ветка препроцессора — #else
1272     Возвращает _mm_or_pd(_mm_andnot_pd(false_mask, thenPacket), _mm_and_pd(false_mask, elsePacket))
```

<a id="sym-1795191"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1278 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::pmadd(const float & a,const float & b,const float & c)
```

AST · строки 1278–1280

```
1279 Возвращает ::fmaf(a,b,c)
```

<a id="sym-1795192"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1281 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::pmadd(const double & a,const double & b,const double & c)
```

AST · строки 1281–1283

```
1282 Возвращает ::fma(a,b,c)
```

<a id="sym-1795193"></a>

## _mm_castpd_ps

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1500 · function

```
__m128 _mm_castpd_ps(__m128d x)
```

AST · строки 1500–1500

```
1500 Возвращает reinterpret_cast<__m128&>(x)
```

<a id="sym-1795194"></a>

## _mm_castpd_si128

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1501 · function

```
__m128i _mm_castpd_si128(__m128d x)
```

AST · строки 1501–1501

```
1501 Возвращает reinterpret_cast<__m128i&>(x)
```

<a id="sym-1795195"></a>

## _mm_castps_pd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1502 · function

```
__m128d _mm_castps_pd(__m128 x)
```

AST · строки 1502–1502

```
1502 Возвращает reinterpret_cast<__m128d&>(x)
```

<a id="sym-1795196"></a>

## _mm_castps_si128

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1503 · function

```
__m128i _mm_castps_si128(__m128 x)
```

AST · строки 1503–1503

```
1503 Возвращает reinterpret_cast<__m128i&>(x)
```

<a id="sym-1795197"></a>

## _mm_castsi128_ps

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1504 · function

```
__m128 _mm_castsi128_ps(__m128i x)
```

AST · строки 1504–1504

```
1504 Возвращает reinterpret_cast<__m128&>(x)
```

<a id="sym-1795198"></a>

## _mm_castsi128_pd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 1505 · function

```
__m128d _mm_castsi128_pd(__m128i x)
```

AST · строки 1505–1505

```
1505 Возвращает reinterpret_cast<__m128d&>(x)
```

<a id="sym-1795199"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/TypeCasting.h, строка 55 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet4f & a)
```

Возвращает результат _mm_cvttps_epi32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–57

```
56 Возвращает _mm_cvttps_epi32(a)
```

<a id="sym-1795200"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/TypeCasting.h, строка 59 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet4i & a)
```

Возвращает результат _mm_cvtepi32_ps с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–61

```
60 Возвращает _mm_cvtepi32_ps(a)
```

<a id="sym-1795201"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/TypeCasting.h, строка 63 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 63–65

```
64 Возвращает _mm_shuffle_ps(_mm_cvtpd_ps(a), _mm_cvtpd_ps(b), (1 << 2) | (1 << 6))
```

<a id="sym-1795202"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/TypeCasting.h, строка 67 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcast(const Packet4f & a)
```

Возвращает результат _mm_cvtps_pd с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–70

```
69 Возвращает _mm_cvtps_pd(a)
```

<a id="sym-1795203"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/TypeCasting.h, строка 72 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::preinterpret(const Packet4f & a)
```

Возвращает результат _mm_castps_si128 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает _mm_castps_si128(a)
```

<a id="sym-1795204"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/TypeCasting.h, строка 76 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::preinterpret(const Packet4i & a)
```

Возвращает результат _mm_castsi128_ps с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–78

```
77 Возвращает _mm_castsi128_ps(a)
```

<a id="sym-1795205"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/TypeCasting.h, строка 80 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::preinterpret(const Packet4i & a)
```

Возвращает результат _mm_castsi128_pd с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–82

```
81 Возвращает _mm_castsi128_pd(a)
```

<a id="sym-1795206"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/TypeCasting.h, строка 84 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::preinterpret(const Packet2d & a)
```

Возвращает результат _mm_castpd_si128 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–86

```
85 Возвращает _mm_castpd_si128(a)
```

<a id="sym-1795207"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/MathFunctions.h, строка 17 · function

```
EIGEN_STRONG_INLINE EIGEN_UNUSED PacketXf Eigen::internal::pexp(const PacketXf & x)
```

Возвращает результат pexp_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–19

```
18 Возвращает pexp_float(x)
```

<a id="sym-1795208"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/MathFunctions.h, строка 22 · function

```
EIGEN_STRONG_INLINE EIGEN_UNUSED PacketXf Eigen::internal::plog(const PacketXf & x)
```

Возвращает результат plog_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–24

```
23 Возвращает plog_float(x)
```

<a id="sym-1795209"></a>

## Eigen::internal::psin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/MathFunctions.h, строка 27 · function

```
EIGEN_STRONG_INLINE EIGEN_UNUSED PacketXf Eigen::internal::psin(const PacketXf & x)
```

Возвращает результат psin_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–29

```
28 Возвращает psin_float(x)
```

<a id="sym-1795210"></a>

## Eigen::internal::pcos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/MathFunctions.h, строка 32 · function

```
EIGEN_STRONG_INLINE EIGEN_UNUSED PacketXf Eigen::internal::pcos(const PacketXf & x)
```

Возвращает результат pcos_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–34

```
33 Возвращает pcos_float(x)
```

<a id="sym-1795211"></a>

## Eigen::internal::ptanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/MathFunctions.h, строка 38 · function

```
EIGEN_STRONG_INLINE EIGEN_UNUSED PacketXf Eigen::internal::ptanh(const PacketXf & x)
```

Возвращает результат internal::generic_fast_tanh_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–40

```
39 Возвращает internal::generic_fast_tanh_float(x)
```

<a id="sym-1795212"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 76 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const numext::int32_t * addr)
```

AST · строки 76–79

```
78 Вызывает svprfw(svptrue_b32(), addr, SV_PLDL1KEEP)
```

<a id="sym-1795213"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 82 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pset1(const numext::int32_t & from)
```

Возвращает результат svdup_n_s32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–85

```
84 Возвращает svdup_n_s32(from)
```

<a id="sym-1795214"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 88 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::plset(const numext::int32_t & a)
```

Границы Ctags · строки 88–93

```
90 Объявляет — numext::int32_t c[packet_traits<numext::int32_t>::size];
91 Цикл — for (int i = 0; i < packet_traits<numext::int32_t>::size; i++)
91   Записывает в c[i] значение i
92 Возвращает svadd_s32_z(svptrue_b32(), pset1<PacketXi>(a), svld1_s32(svptrue_b32(), c))
```

<a id="sym-1795215"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 96 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::padd(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 96–99

```
98 Возвращает svadd_s32_z(svptrue_b32(), a, b)
```

<a id="sym-1795216"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 102 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::psub(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 102–105

```
104 Возвращает svsub_s32_z(svptrue_b32(), a, b)
```

<a id="sym-1795217"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 108 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pnegate(const PacketXi & a)
```

AST · строки 108–111

```
110 Возвращает svneg_s32_z(svptrue_b32(), a)
```

<a id="sym-1795218"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 114 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pconj(const PacketXi & a)
```

AST · строки 114–117

```
116 Возвращает a
```

<a id="sym-1795219"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 120 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pmul(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 120–123

```
122 Возвращает svmul_s32_z(svptrue_b32(), a, b)
```

<a id="sym-1795220"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 126 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pdiv(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 126–129

```
128 Возвращает svdiv_s32_z(svptrue_b32(), a, b)
```

<a id="sym-1795221"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 132 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pmadd(const PacketXi & a,const PacketXi & b,const PacketXi & c)
```

AST · строки 132–135

```
134 Возвращает svmla_s32_z(svptrue_b32(), c, a, b)
```

<a id="sym-1795222"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 138 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pmin(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 138–141

```
140 Возвращает svmin_s32_z(svptrue_b32(), a, b)
```

<a id="sym-1795223"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 144 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pmax(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 144–147

```
146 Возвращает svmax_s32_z(svptrue_b32(), a, b)
```

<a id="sym-1795224"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 150 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pcmp_le(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 150–153

```
152 Возвращает svdup_n_s32_z(svcmplt_s32(svptrue_b32(), a, b), 0xffffffffu)
```

<a id="sym-1795225"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 156 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pcmp_lt(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 156–159

```
158 Возвращает svdup_n_s32_z(svcmplt_s32(svptrue_b32(), a, b), 0xffffffffu)
```

<a id="sym-1795226"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 162 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pcmp_eq(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 162–165

```
164 Возвращает svdup_n_s32_z(svcmpeq_s32(svptrue_b32(), a, b), 0xffffffffu)
```

<a id="sym-1795227"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 168 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::ptrue(const PacketXi &)
```

Границы Ctags · строки 168–171

```
170 Возвращает svdup_n_s32_z(svptrue_b32(), 0xffffffffu)
```

<a id="sym-1795228"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 174 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pzero(const PacketXi &)
```

Границы Ctags · строки 174–177

```
176 Возвращает svdup_n_s32_z(svptrue_b32(), 0)
```

<a id="sym-1795229"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 180 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pand(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 180–183

```
182 Возвращает svand_s32_z(svptrue_b32(), a, b)
```

<a id="sym-1795230"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 186 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::por(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 186–189

```
188 Возвращает svorr_s32_z(svptrue_b32(), a, b)
```

<a id="sym-1795231"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 192 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pxor(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 192–195

```
194 Возвращает sveor_s32_z(svptrue_b32(), a, b)
```

<a id="sym-1795232"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 198 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pandnot(const PacketXi & a,const PacketXi & b)
```

Границы Ctags · строки 198–201

```
200 Возвращает svbic_s32_z(svptrue_b32(), a, b)
```

<a id="sym-1795233"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 204 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::parithmetic_shift_right(PacketXi a)
```

AST · строки 204–207

```
206 Возвращает svasrd_n_s32_z(svptrue_b32(), a, N)
```

<a id="sym-1795234"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 210 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::plogical_shift_right(PacketXi a)
```

AST · строки 210–213

```
212 Возвращает svreinterpret_s32_u32(svlsr_u32_z(svptrue_b32(), svreinterpret_u32_s32(a), svdup_n_u32_z(svptrue_b32(), N)))
```

<a id="sym-1795235"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 216 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::plogical_shift_left(PacketXi a)
```

AST · строки 216–219

```
218 Возвращает svlsl_s32_z(svptrue_b32(), a, svdup_n_u32_z(svptrue_b32(), N))
```

<a id="sym-1795236"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 222 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pload(const numext::int32_t * from)
```

Границы Ctags с фрагментами · строки 222–225

```
224 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return svld1_s32(svptrue_b32(), from);
```

<a id="sym-1795237"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 228 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::ploadu(const numext::int32_t * from)
```

Границы Ctags с фрагментами · строки 228–231

```
230 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return svld1_s32(svptrue_b32(), from);
```

<a id="sym-1795238"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 234 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::ploaddup(const numext::int32_t * from)
```

AST · строки 234–239

```
236 Объявляет — svuint32_t indices = svindex_u32(0, 1);
237 Записывает в indices значение svzip1_u32(indices, indices)
238 Возвращает svld1_gather_u32index_s32(svptrue_b32(), from, indices)
```

<a id="sym-1795239"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 242 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::ploadquad(const numext::int32_t * from)
```

AST · строки 242–248

```
244 Объявляет — svuint32_t indices = svindex_u32(0, 1);
245 Записывает в indices значение svzip1_u32(indices, indices)
246 Записывает в indices значение svzip1_u32(indices, indices)
247 Возвращает svld1_gather_u32index_s32(svptrue_b32(), from, indices)
```

<a id="sym-1795240"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 251 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(numext::int32_t * to,const PacketXi & from)
```

AST · строки 251–254

```
253 Объявляет — EIGEN_DEBUG_ALIGNED_STORE svst1_s32(svptrue_b32(), to, from);
```

<a id="sym-1795241"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 257 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(numext::int32_t * to,const PacketXi & from)
```

AST · строки 257–260

```
259 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE svst1_s32(svptrue_b32(), to, from);
```

<a id="sym-1795242"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 263 · function

```
EIGEN_DEVICE_FUNC PacketXi Eigen::internal::pgather(const numext::int32_t * from,Index stride)
```

Границы Ctags · строки 263–268

```
266 Объявляет — svint32_t indices = svindex_s32(0, stride);
267 Возвращает svld1_gather_s32index_s32(svptrue_b32(), from, indices)
```

<a id="sym-1795243"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 271 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(numext::int32_t * to,const PacketXi & from,Index stride)
```

AST · строки 271–276

```
274 Объявляет — svint32_t indices = svindex_s32(0, stride);
275 Вызывает svst1_scatter_s32index_s32(svptrue_b32(), to, indices, from)
```

<a id="sym-1795244"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 279 · function

```
EIGEN_STRONG_INLINE numext::int32_t Eigen::internal::pfirst(const PacketXi & a)
```

Границы Ctags · строки 279–283

```
282 Возвращает svlasta_s32(svpfalse_b(), a)
```

<a id="sym-1795245"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 286 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::preverse(const PacketXi & a)
```

Возвращает результат svrev_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает svrev_s32(a)
```

<a id="sym-1795246"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 292 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pabs(const PacketXi & a)
```

AST · строки 292–295

```
294 Возвращает svabs_s32_z(svptrue_b32(), a)
```

<a id="sym-1795247"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 298 · function

```
EIGEN_STRONG_INLINE numext::int32_t Eigen::internal::predux(const PacketXi & a)
```

Границы Ctags · строки 298–301

```
300 Возвращает static_cast<numext::int32_t>(svaddv_s32(svptrue_b32(), a))
```

<a id="sym-1795248"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 304 · function

```
EIGEN_STRONG_INLINE numext::int32_t Eigen::internal::predux_mul(const PacketXi & a)
```

Границы Ctags · строки 304–336

```
306 Вызывает EIGEN_STATIC_ASSERT((EIGEN_ARM64_SVE_VL % 128 == 0), EIGEN_INTERNAL_ERROR_PLEASE_FILE_A_BUG_REPORT)
310 Объявляет — svint32_t prod = svmul_s32_z(svptrue_b32(), a, svrev_s32(a));
311 Объявляет — svint32_t half_prod;
314 Если (EIGEN_ARM64_SVE_VL >= 2048)
315   Записывает в half_prod значение svtbl_s32(prod, svindex_u32(32, 1))
316   Записывает в prod значение svmul_s32_z(svptrue_b32(), prod, half_prod)
318 Если (EIGEN_ARM64_SVE_VL >= 1024)
319   Записывает в half_prod значение svtbl_s32(prod, svindex_u32(16, 1))
320   Записывает в prod значение svmul_s32_z(svptrue_b32(), prod, half_prod)
322 Если (EIGEN_ARM64_SVE_VL >= 512)
323   Записывает в half_prod значение svtbl_s32(prod, svindex_u32(8, 1))
324   Записывает в prod значение svmul_s32_z(svptrue_b32(), prod, half_prod)
326 Если (EIGEN_ARM64_SVE_VL >= 256)
327   Записывает в half_prod значение svtbl_s32(prod, svindex_u32(4, 1))
328   Записывает в prod значение svmul_s32_z(svptrue_b32(), prod, half_prod)
331 Записывает в half_prod значение svtbl_s32(prod, svindex_u32(2, 1))
332 Записывает в prod значение svmul_s32_z(svptrue_b32(), prod, half_prod)
335 Возвращает pfirst<PacketXi>(prod)
```

<a id="sym-1795249"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 339 · function

```
EIGEN_STRONG_INLINE numext::int32_t Eigen::internal::predux_min(const PacketXi & a)
```

Границы Ctags · строки 339–342

```
341 Возвращает svminv_s32(svptrue_b32(), a)
```

<a id="sym-1795250"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 345 · function

```
EIGEN_STRONG_INLINE numext::int32_t Eigen::internal::predux_max(const PacketXi & a)
```

Границы Ctags · строки 345–348

```
347 Возвращает svmaxv_s32(svptrue_b32(), a)
```

<a id="sym-1795251"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 351 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<PacketXi,N> & kernel)
```

AST · строки 351–363

```
352 Объявляет — int buffer[packet_traits<numext::int32_t>::size * N] = {0};
353 Объявляет — int i = 0;
355 Объявляет — PacketXi stride_index = svindex_s32(0, N);
357 Цикл — for (i = 0; i < N; i++)
358   Вызывает svst1_scatter_s32index_s32(svptrue_b32(), buffer + i, stride_index, kernel.packet[i])
360 Цикл — for (i = 0; i < N; i++)
361   Записывает в kernel.packet[i] значение svld1_s32(svptrue_b32(), buffer + i * packet_traits<numext::int32_t>::size)
```

<a id="sym-1795252"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 424 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pset1(const float & from)
```

Возвращает результат svdup_n_f32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 424–427

```
426 Возвращает svdup_n_f32(from)
```

<a id="sym-1795253"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 430 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pset1frombits(numext::uint32_t from)
```

AST · строки 430–433

```
432 Возвращает svreinterpret_f32_u32(svdup_n_u32_z(svptrue_b32(), from))
```

<a id="sym-1795254"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 436 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::plset(const float & a)
```

Границы Ctags · строки 436–441

```
438 Объявляет — float c[packet_traits<float>::size];
439 Цикл — for (int i = 0; i < packet_traits<float>::size; i++)
439   Записывает в c[i] значение i
440 Возвращает svadd_f32_z(svptrue_b32(), pset1<PacketXf>(a), svld1_f32(svptrue_b32(), c))
```

<a id="sym-1795255"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 444 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::padd(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 444–447

```
446 Возвращает svadd_f32_z(svptrue_b32(), a, b)
```

<a id="sym-1795256"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 450 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::psub(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 450–453

```
452 Возвращает svsub_f32_z(svptrue_b32(), a, b)
```

<a id="sym-1795257"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 456 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pnegate(const PacketXf & a)
```

AST · строки 456–459

```
458 Возвращает svneg_f32_z(svptrue_b32(), a)
```

<a id="sym-1795258"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 462 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pconj(const PacketXf & a)
```

AST · строки 462–465

```
464 Возвращает a
```

<a id="sym-1795259"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 468 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pmul(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 468–471

```
470 Возвращает svmul_f32_z(svptrue_b32(), a, b)
```

<a id="sym-1795260"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 474 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pdiv(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 474–477

```
476 Возвращает svdiv_f32_z(svptrue_b32(), a, b)
```

<a id="sym-1795261"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 480 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pmadd(const PacketXf & a,const PacketXf & b,const PacketXf & c)
```

AST · строки 480–483

```
482 Возвращает svmla_f32_z(svptrue_b32(), c, a, b)
```

<a id="sym-1795262"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 486 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pmin(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 486–489

```
488 Возвращает svmin_f32_z(svptrue_b32(), a, b)
```

<a id="sym-1795263"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 492 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pmin(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 492–495

```
494 Возвращает pmin<PacketXf>(a, b)
```

<a id="sym-1795264"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 498 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pmin(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 498–501

```
500 Возвращает svminnm_f32_z(svptrue_b32(), a, b)
```

<a id="sym-1795265"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 504 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pmax(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 504–507

```
506 Возвращает svmax_f32_z(svptrue_b32(), a, b)
```

<a id="sym-1795266"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 510 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pmax(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 510–513

```
512 Возвращает pmax<PacketXf>(a, b)
```

<a id="sym-1795267"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 516 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pmax(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 516–519

```
518 Возвращает svmaxnm_f32_z(svptrue_b32(), a, b)
```

<a id="sym-1795268"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 524 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pcmp_le(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 524–527

```
526 Возвращает svreinterpret_f32_u32(svdup_n_u32_z(svcmplt_f32(svptrue_b32(), a, b), 0xffffffffu))
```

<a id="sym-1795269"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 530 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pcmp_lt(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 530–533

```
532 Возвращает svreinterpret_f32_u32(svdup_n_u32_z(svcmplt_f32(svptrue_b32(), a, b), 0xffffffffu))
```

<a id="sym-1795270"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 536 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pcmp_eq(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 536–539

```
538 Возвращает svreinterpret_f32_u32(svdup_n_u32_z(svcmpeq_f32(svptrue_b32(), a, b), 0xffffffffu))
```

<a id="sym-1795271"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 545 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pcmp_lt_or_nan(const PacketXf & a,const PacketXf & b)
```

AST · строки 545–548

```
547 Возвращает svreinterpret_f32_u32(svdup_n_u32_z(svnot_b_z(svptrue_b32(), svcmpge_f32(svptrue_b32(), a, b)), 0xffffffffu))
```

<a id="sym-1795272"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 551 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pfloor(const PacketXf & a)
```

Границы Ctags · строки 551–554

```
553 Возвращает svrintm_f32_z(svptrue_b32(), a)
```

<a id="sym-1795273"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 557 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::ptrue(const PacketXf &)
```

Границы Ctags · строки 557–560

```
559 Возвращает svreinterpret_f32_u32(svdup_n_u32_z(svptrue_b32(), 0xffffffffu))
```

<a id="sym-1795274"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 564 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pand(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 564–567

```
566 Возвращает svreinterpret_f32_u32(svand_u32_z(svptrue_b32(), svreinterpret_u32_f32(a), svreinterpret_u32_f32(b)))
```

<a id="sym-1795275"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 570 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::por(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 570–573

```
572 Возвращает svreinterpret_f32_u32(svorr_u32_z(svptrue_b32(), svreinterpret_u32_f32(a), svreinterpret_u32_f32(b)))
```

<a id="sym-1795276"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 576 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pxor(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 576–579

```
578 Возвращает svreinterpret_f32_u32(sveor_u32_z(svptrue_b32(), svreinterpret_u32_f32(a), svreinterpret_u32_f32(b)))
```

<a id="sym-1795277"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 582 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pandnot(const PacketXf & a,const PacketXf & b)
```

Границы Ctags · строки 582–585

```
584 Возвращает svreinterpret_f32_u32(svbic_u32_z(svptrue_b32(), svreinterpret_u32_f32(a), svreinterpret_u32_f32(b)))
```

<a id="sym-1795278"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 588 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pload(const float * from)
```

Границы Ctags с фрагментами · строки 588–591

```
590 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return svld1_f32(svptrue_b32(), from);
```

<a id="sym-1795279"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 594 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::ploadu(const float * from)
```

Границы Ctags с фрагментами · строки 594–597

```
596 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return svld1_f32(svptrue_b32(), from);
```

<a id="sym-1795280"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 600 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::ploaddup(const float * from)
```

AST · строки 600–605

```
602 Объявляет — svuint32_t indices = svindex_u32(0, 1);
603 Записывает в indices значение svzip1_u32(indices, indices)
604 Возвращает svld1_gather_u32index_f32(svptrue_b32(), from, indices)
```

<a id="sym-1795281"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 608 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::ploadquad(const float * from)
```

AST · строки 608–614

```
610 Объявляет — svuint32_t indices = svindex_u32(0, 1);
611 Записывает в indices значение svzip1_u32(indices, indices)
612 Записывает в indices значение svzip1_u32(indices, indices)
613 Возвращает svld1_gather_u32index_f32(svptrue_b32(), from, indices)
```

<a id="sym-1795282"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 617 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(float * to,const PacketXf & from)
```

AST · строки 617–620

```
619 Объявляет — EIGEN_DEBUG_ALIGNED_STORE svst1_f32(svptrue_b32(), to, from);
```

<a id="sym-1795283"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 623 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(float * to,const PacketXf & from)
```

AST · строки 623–626

```
625 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE svst1_f32(svptrue_b32(), to, from);
```

<a id="sym-1795284"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 629 · function

```
EIGEN_DEVICE_FUNC PacketXf Eigen::internal::pgather(const float * from,Index stride)
```

Границы Ctags · строки 629–634

```
632 Объявляет — svint32_t indices = svindex_s32(0, stride);
633 Возвращает svld1_gather_s32index_f32(svptrue_b32(), from, indices)
```

<a id="sym-1795285"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 637 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(float * to,const PacketXf & from,Index stride)
```

AST · строки 637–642

```
640 Объявляет — svint32_t indices = svindex_s32(0, stride);
641 Вызывает svst1_scatter_s32index_f32(svptrue_b32(), to, indices, from)
```

<a id="sym-1795286"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 645 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::pfirst(const PacketXf & a)
```

AST · строки 645–649

```
648 Возвращает svlasta_f32(svpfalse_b(), a)
```

<a id="sym-1795287"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 652 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::preverse(const PacketXf & a)
```

Возвращает результат svrev_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–655

```
654 Возвращает svrev_f32(a)
```

<a id="sym-1795288"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 658 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pabs(const PacketXf & a)
```

AST · строки 658–661

```
660 Возвращает svabs_f32_z(svptrue_b32(), a)
```

<a id="sym-1795289"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 666 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pfrexp(const PacketXf & a,PacketXf & exponent)
```

Возвращает результат pfrexp_generic с аргументами a, exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 666–669

```
668 Возвращает pfrexp_generic(a, exponent)
```

<a id="sym-1795290"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 672 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux(const PacketXf & a)
```

AST · строки 672–675

```
674 Возвращает svaddv_f32(svptrue_b32(), a)
```

<a id="sym-1795291"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 681 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_mul(const PacketXf & a)
```

AST · строки 681–712

```
683 Вызывает EIGEN_STATIC_ASSERT((EIGEN_ARM64_SVE_VL % 128 == 0), EIGEN_INTERNAL_ERROR_PLEASE_FILE_A_BUG_REPORT)
686 Объявляет — svfloat32_t prod = svmul_f32_z(svptrue_b32(), a, svrev_f32(a));
687 Объявляет — svfloat32_t half_prod;
690 Если (EIGEN_ARM64_SVE_VL >= 2048)
691   Записывает в half_prod значение svtbl_f32(prod, svindex_u32(32, 1))
692   Записывает в prod значение svmul_f32_z(svptrue_b32(), prod, half_prod)
694 Если (EIGEN_ARM64_SVE_VL >= 1024)
695   Записывает в half_prod значение svtbl_f32(prod, svindex_u32(16, 1))
696   Записывает в prod значение svmul_f32_z(svptrue_b32(), prod, half_prod)
698 Если (EIGEN_ARM64_SVE_VL >= 512)
699   Записывает в half_prod значение svtbl_f32(prod, svindex_u32(8, 1))
700   Записывает в prod значение svmul_f32_z(svptrue_b32(), prod, half_prod)
702 Если (EIGEN_ARM64_SVE_VL >= 256)
703   Записывает в half_prod значение svtbl_f32(prod, svindex_u32(4, 1))
704   Записывает в prod значение svmul_f32_z(svptrue_b32(), prod, half_prod)
707 Записывает в half_prod значение svtbl_f32(prod, svindex_u32(2, 1))
708 Записывает в prod значение svmul_f32_z(svptrue_b32(), prod, half_prod)
711 Возвращает pfirst<PacketXf>(prod)
```

<a id="sym-1795292"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 715 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_min(const PacketXf & a)
```

AST · строки 715–718

```
717 Возвращает svminv_f32(svptrue_b32(), a)
```

<a id="sym-1795293"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 721 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_max(const PacketXf & a)
```

AST · строки 721–724

```
723 Возвращает svmaxv_f32(svptrue_b32(), a)
```

<a id="sym-1795294"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 727 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<PacketXf,N> & kernel)
```

AST · строки 727–741

```
729 Объявляет — float buffer[packet_traits<float>::size * N] = {0};
730 Объявляет — int i = 0;
732 Объявляет — PacketXi stride_index = svindex_s32(0, N);
734 Цикл — for (i = 0; i < N; i++)
735   Вызывает svst1_scatter_s32index_f32(svptrue_b32(), buffer + i, stride_index, kernel.packet[i])
738 Цикл — for (i = 0; i < N; i++)
739   Записывает в kernel.packet[i] значение svld1_f32(svptrue_b32(), buffer + i * packet_traits<float>::size)
```

<a id="sym-1795295"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/PacketMath.h, строка 744 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pldexp(const PacketXf & a,const PacketXf & exponent)
```

Возвращает результат pldexp_generic с аргументами a, exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 744–747

```
746 Возвращает pldexp_generic(a, exponent)
```

<a id="sym-1795296"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/TypeCasting.h, строка 27 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::pcast(const PacketXi & a)
```

Границы Ctags · строки 27–29

```
28 Возвращает svcvt_f32_s32_z(svptrue_b32(), a)
```

<a id="sym-1795297"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/TypeCasting.h, строка 32 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::pcast(const PacketXf & a)
```

Границы Ctags · строки 32–34

```
33 Возвращает svcvt_s32_f32_z(svptrue_b32(), a)
```

<a id="sym-1795298"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/TypeCasting.h, строка 37 · function

```
EIGEN_STRONG_INLINE PacketXf Eigen::internal::preinterpret(const PacketXi & a)
```

Возвращает результат svreinterpret_f32_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–39

```
38 Возвращает svreinterpret_f32_s32(a)
```

<a id="sym-1795299"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SVE/TypeCasting.h, строка 42 · function

```
EIGEN_STRONG_INLINE PacketXi Eigen::internal::preinterpret(const PacketXf & a)
```

Возвращает результат svreinterpret_s32_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–44

```
43 Возвращает svreinterpret_s32_f32(a)
```

<a id="sym-1795300"></a>

## Eigen::TensorSycl::internal::PacketWrapper::scalarize

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 134 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::TensorSycl::internal::PacketWrapper::scalarize(Index,PacketReturnType &)
```

AST · строки 134–137

```
135 Вызывает eigen_assert(false && "THERE IS NO PACKETIZE VERSION FOR  THE CHOSEN TYPE")
136 Вызывает abort()
```

<a id="sym-1795301"></a>

## Eigen::TensorSycl::internal::PacketWrapper::convert_to_packet_type

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 138 · function

```
EIGEN_DEVICE_FUNC PacketReturnType Eigen::TensorSycl::internal::PacketWrapper::convert_to_packet_type(Scalar in,Scalar)
```

AST · строки 138–141

```
140 Возвращает ::Eigen::internal::template plset<PacketReturnType>(in)
```

<a id="sym-1795302"></a>

## Eigen::TensorSycl::internal::PacketWrapper::set_packet

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 142 · function

```
EIGEN_DEVICE_FUNC void Eigen::TensorSycl::internal::PacketWrapper::set_packet(PacketReturnType,Scalar *)
```

AST · строки 142–145

```
143 Вызывает eigen_assert(false && "THERE IS NO PACKETIZE VERSION FOR  THE CHOSEN TYPE")
144 Вызывает abort()
```

<a id="sym-1795303"></a>

## Eigen::TensorSycl::internal::PacketWrapper::scalarize

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 154 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::TensorSycl::internal::PacketWrapper::scalarize(Index index,PacketReturnType & in)
```

AST · строки 154–170

```
155 Выбор ветви — switch (index)
156   Ветка 0
157     Возвращает in.x()
158   Ветка 1
159     Возвращает in.y()
160   Ветка 2
161     Возвращает in.z()
162   Ветка 3
163     Возвращает in.w()
164   Ветка default
167     Вызывает __builtin_unreachable()
169 Вызывает __builtin_unreachable()
```

<a id="sym-1795304"></a>

## Eigen::TensorSycl::internal::PacketWrapper::convert_to_packet_type

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 172 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorSycl::internal::PacketWrapper::convert_to_packet_type(Scalar in,Scalar other)
```

Возвращает результат PacketReturnType с аргументами in, other, other, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает PacketReturnType(in, other, other, other)
```

<a id="sym-1795305"></a>

## Eigen::TensorSycl::internal::PacketWrapper::set_packet

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 176 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::PacketWrapper::set_packet(PacketReturnType & lhs,Scalar * rhs)
```

AST · строки 176–178

```
177 Записывает в lhs значение PacketReturnType(rhs[0], rhs[1], rhs[2], rhs[3])
```

<a id="sym-1795306"></a>

## Eigen::TensorSycl::internal::PacketWrapper::scalarize

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 186 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::TensorSycl::internal::PacketWrapper::scalarize(Index,PacketReturnType & in)
```

AST · строки 186–188

```
187 Возвращает in
```

<a id="sym-1795307"></a>

## Eigen::TensorSycl::internal::PacketWrapper::convert_to_packet_type

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 189 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorSycl::internal::PacketWrapper::convert_to_packet_type(Scalar in,Scalar)
```

Возвращает результат PacketReturnType с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает PacketReturnType(in)
```

<a id="sym-1795308"></a>

## Eigen::TensorSycl::internal::PacketWrapper::set_packet

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 193 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::PacketWrapper::set_packet(PacketReturnType & lhs,Scalar * rhs)
```

AST · строки 193–195

```
194 Записывает в lhs значение rhs[0]
```

<a id="sym-1795309"></a>

## Eigen::TensorSycl::internal::PacketWrapper::scalarize

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 203 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar Eigen::TensorSycl::internal::PacketWrapper::scalarize(Index index,PacketReturnType & in)
```

AST · строки 203–215

```
204 Выбор ветви — switch (index)
205   Ветка 0
206     Возвращает in.x()
207   Ветка 1
208     Возвращает in.y()
209   Ветка default
212     Вызывает __builtin_unreachable()
214 Вызывает __builtin_unreachable()
```

<a id="sym-1795310"></a>

## Eigen::TensorSycl::internal::PacketWrapper::convert_to_packet_type

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 217 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketReturnType Eigen::TensorSycl::internal::PacketWrapper::convert_to_packet_type(Scalar in,Scalar other)
```

Возвращает результат PacketReturnType с аргументами in, other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает PacketReturnType(in, other)
```

<a id="sym-1795311"></a>

## Eigen::TensorSycl::internal::PacketWrapper::set_packet

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/InteropHeaders.h, строка 221 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::PacketWrapper::set_packet(PacketReturnType & lhs,Scalar * rhs)
```

AST · строки 221–223

```
222 Записывает в lhs значение PacketReturnType(rhs[0], rhs[1])
```

<a id="sym-1795312"></a>

## Eigen::internal::SYCL_PLOADT_RO

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 47 · function

```
global_space Eigen::internal::SYCL_PLOADT_RO(local_space)
```

Границы Ctags · строки 47–56

```
55 Возвращает ploadt_ro<packet_type, Alignment>(from.get_pointer())
```

<a id="sym-1795313"></a>

## Eigen::internal::SYCL_PLOAD

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 70 · function

```
Eigen::internal::SYCL_PLOAD(global_space,Unaligned,u)
```

Границы Ctags · строки 70–121

```
120 Возвращает ploadt<packet_type, Alignment>(from.get_pointer())
```

<a id="sym-1795314"></a>

## Eigen::internal::get_base_packet::get_ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 226 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE packet_type Eigen::internal::get_base_packet::get_ploaddup(sycl_multi_pointer)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1795315"></a>

## Eigen::internal::get_base_packet::get_pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 230 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE packet_type Eigen::internal::get_base_packet::get_pgather(sycl_multi_pointer,Index)
```

AST · строки 230–230

```
230 Пустое тело функции.
```

<a id="sym-1795316"></a>

## Eigen::internal::get_base_packet::get_ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 236 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE cl::sycl::cl_float4 Eigen::internal::get_base_packet::get_ploaddup(sycl_multi_pointer from)
```

Возвращает результат cl::sycl::cl_float4 с аргументами from[0], from[0], from[1], from[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 236–239

```
238 Возвращает cl::sycl::cl_float4(from[0], from[0], from[1], from[1])
```

<a id="sym-1795317"></a>

## Eigen::internal::get_base_packet::get_pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 241 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE cl::sycl::cl_float4 Eigen::internal::get_base_packet::get_pgather(sycl_multi_pointer from,Index stride)
```

Возвращает результат cl::sycl::cl_float4 с аргументами from[0 * stride], from[1 * stride], from[2 * stride], from[3 * stride]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 241–245

```
243 Возвращает cl::sycl::cl_float4(from[0 * stride], from[1 * stride], from[2 * stride], from[3 * stride])
```

<a id="sym-1795318"></a>

## Eigen::internal::get_base_packet::set_pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 248 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::get_base_packet::set_pscatter(sycl_multi_pointer to,const cl::sycl::cl_float4 & from,Index stride)
```

AST · строки 248–255

```
250 Объявляет — auto tmp = stride;
251 Записывает в to[0] значение from.x()
252 Записывает в to[tmp] значение from.y()
253 Записывает в to[tmp += stride] значение from.z()
254 Записывает в to[tmp += stride] значение from.w()
```

<a id="sym-1795319"></a>

## Eigen::internal::get_base_packet::set_plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 256 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE cl::sycl::cl_float4 Eigen::internal::get_base_packet::set_plset(const float & a)
```

Границы Ctags · строки 256–261

```
258 Возвращает cl::sycl::cl_float4(static_cast<float>(a), static_cast<float>(a + 1), static_cast<float>(a + 2), static_cast<float>(a + 3))
```

<a id="sym-1795320"></a>

## Eigen::internal::get_base_packet::get_ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 268 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE cl::sycl::cl_double2 Eigen::internal::get_base_packet::get_ploaddup(const sycl_multi_pointer from)
```

Возвращает результат cl::sycl::cl_double2 с аргументами from[0], from[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–270

```
269 Возвращает cl::sycl::cl_double2(from[0], from[0])
```

<a id="sym-1795321"></a>

## Eigen::internal::get_base_packet::get_pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 273 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE cl::sycl::cl_double2 Eigen::internal::get_base_packet::get_pgather(const sycl_multi_pointer from,Index stride)
```

Возвращает результат cl::sycl::cl_double2 с аргументами from[0 * stride], from[1 * stride]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 273–276

```
275 Возвращает cl::sycl::cl_double2(from[0 * stride], from[1 * stride])
```

<a id="sym-1795322"></a>

## Eigen::internal::get_base_packet::set_pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 279 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::get_base_packet::set_pscatter(sycl_multi_pointer to,const cl::sycl::cl_double2 & from,Index stride)
```

AST · строки 279–283

```
281 Записывает в to[0] значение from.x()
282 Записывает в to[stride] значение from.y()
```

<a id="sym-1795323"></a>

## Eigen::internal::get_base_packet::set_plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 285 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE cl::sycl::cl_double2 Eigen::internal::get_base_packet::set_plset(const double & a)
```

Границы Ctags · строки 285–289

```
287 Возвращает cl::sycl::cl_double2(static_cast<double>(a), static_cast<double>(a + 1))
```

<a id="sym-1795324"></a>

## Eigen::internal::SYCL_PLOAD_DUP

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 305 · function

```
global_space Eigen::internal::SYCL_PLOAD_DUP(local_space)
```

Возвращает результат a.x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 305–409

```
408 Возвращает a.x()
```

<a id="sym-1795325"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 411 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::internal::pfirst(const cl::sycl::cl_double2 & a)
```

Возвращает результат a.x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 411–414

```
413 Возвращает a.x()
```

<a id="sym-1795326"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 417 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE float Eigen::internal::predux(const cl::sycl::cl_float4 & a)
```

Границы Ctags · строки 417–420

```
419 Возвращает a.x() + a.y() + a.z() + a.w()
```

<a id="sym-1795327"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 423 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::internal::predux(const cl::sycl::cl_double2 & a)
```

Границы Ctags · строки 423–426

```
425 Возвращает a.x() + a.y()
```

<a id="sym-1795328"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 429 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE float Eigen::internal::predux_max(const cl::sycl::cl_float4 & a)
```

Границы Ctags · строки 429–433

```
431 Возвращает cl::sycl::fmax(cl::sycl::fmax(a.x(), a.y()), cl::sycl::fmax(a.z(), a.w()))
```

<a id="sym-1795329"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 435 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::internal::predux_max(const cl::sycl::cl_double2 & a)
```

Границы Ctags · строки 435–438

```
437 Возвращает cl::sycl::fmax(a.x(), a.y())
```

<a id="sym-1795330"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 441 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE float Eigen::internal::predux_min(const cl::sycl::cl_float4 & a)
```

Границы Ctags · строки 441–445

```
443 Возвращает cl::sycl::fmin(cl::sycl::fmin(a.x(), a.y()), cl::sycl::fmin(a.z(), a.w()))
```

<a id="sym-1795331"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 447 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::internal::predux_min(const cl::sycl::cl_double2 & a)
```

Границы Ctags · строки 447–450

```
449 Возвращает cl::sycl::fmin(a.x(), a.y())
```

<a id="sym-1795332"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 453 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE float Eigen::internal::predux_mul(const cl::sycl::cl_float4 & a)
```

Границы Ctags · строки 453–456

```
455 Возвращает a.x() * a.y() * a.z() * a.w()
```

<a id="sym-1795333"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 458 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::internal::predux_mul(const cl::sycl::cl_double2 & a)
```

Границы Ctags · строки 458–461

```
460 Возвращает a.x() * a.y()
```

<a id="sym-1795334"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 465 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE cl::sycl::cl_float4 Eigen::internal::pabs(const cl::sycl::cl_float4 & a)
```

AST · строки 465–468

```
466 Возвращает cl::sycl::cl_float4(cl::sycl::fabs(a.x()), cl::sycl::fabs(a.y()), cl::sycl::fabs(a.z()), cl::sycl::fabs(a.w()))
```

<a id="sym-1795335"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 471 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE cl::sycl::cl_double2 Eigen::internal::pabs(const cl::sycl::cl_double2 & a)
```

AST · строки 471–473

```
472 Возвращает cl::sycl::cl_double2(cl::sycl::fabs(a.x()), cl::sycl::fabs(a.y()))
```

<a id="sym-1795336"></a>

## Eigen::internal::sycl_pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 476 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Packet Eigen::internal::sycl_pcmp_le(const Packet & a,const Packet & b)
```

AST · строки 476–481

```
478 Возвращает ((a <= b) .template convert<typename unpacket_traits<Packet>::type, cl::sycl::rounding_mode::automatic>())
```

<a id="sym-1795337"></a>

## Eigen::internal::sycl_pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 484 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Packet Eigen::internal::sycl_pcmp_lt(const Packet & a,const Packet & b)
```

AST · строки 484–489

```
486 Возвращает ((a < b) .template convert<typename unpacket_traits<Packet>::type, cl::sycl::rounding_mode::automatic>())
```

<a id="sym-1795338"></a>

## Eigen::internal::sycl_pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 492 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Packet Eigen::internal::sycl_pcmp_eq(const Packet & a,const Packet & b)
```

AST · строки 492–497

```
494 Возвращает ((a == b) .template convert<typename unpacket_traits<Packet>::type, cl::sycl::rounding_mode::automatic>())
```

<a id="sym-1795339"></a>

## Eigen::internal::vector_as_int

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 528 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename convert_to_integer<typename unpacket_traits<PacketIn>::type>::packet_type Eigen::internal::vector_as_int(const PacketIn & p)
```

AST · строки 528–533

```
529 Возвращает ( p.template convert<typename convert_to_integer< typename unpacket_traits<PacketIn>::type>::type, cl::sycl::rounding_mode::automatic>())
```

<a id="sym-1795340"></a>

## Eigen::internal::convert_vector

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 537 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE packetOut Eigen::internal::convert_vector(const PacketIn & p)
```

AST · строки 537–540

```
538 Возвращает (p.template convert<typename unpacket_traits<packetOut>::type, cl::sycl::rounding_mode::automatic>())
```

<a id="sym-1795341"></a>

## Eigen::internal::SYCL_PAND

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 549 · function

```
cl::sycl::cl_float4 Eigen::internal::SYCL_PAND(cl::sycl::cl_double2)
```

Границы Ctags · строки 549–609

```
586 Объявляет — float tmp = kernel.packet[0].y();
587 Записывает в kernel.packet[0].y() значение kernel.packet[1].x()
588 Записывает в kernel.packet[1].x() значение tmp
590 Записывает в tmp значение kernel.packet[0].z()
591 Записывает в kernel.packet[0].z() значение kernel.packet[2].x()
592 Записывает в kernel.packet[2].x() значение tmp
594 Записывает в tmp значение kernel.packet[0].w()
595 Записывает в kernel.packet[0].w() значение kernel.packet[3].x()
596 Записывает в kernel.packet[3].x() значение tmp
598 Записывает в tmp значение kernel.packet[1].z()
599 Записывает в kernel.packet[1].z() значение kernel.packet[2].y()
600 Записывает в kernel.packet[2].y() значение tmp
602 Записывает в tmp значение kernel.packet[1].w()
603 Записывает в kernel.packet[1].w() значение kernel.packet[3].y()
604 Записывает в kernel.packet[3].y() значение tmp
606 Записывает в tmp значение kernel.packet[2].w()
607 Записывает в kernel.packet[2].w() значение kernel.packet[3].z()
608 Записывает в kernel.packet[3].z() значение tmp
```

<a id="sym-1795342"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 611 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::ptranspose(PacketBlock<cl::sycl::cl_double2,2> & kernel)
```

AST · строки 611–616

```
613 Объявляет — double tmp = kernel.packet[0].y();
614 Записывает в kernel.packet[0].y() значение kernel.packet[1].x()
615 Записывает в kernel.packet[1].x() значение tmp
```

<a id="sym-1795343"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 619 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE cl::sycl::cl_float4 Eigen::internal::pblend(const Selector<unpacket_traits<cl::sycl::cl_float4>::size> & ifPacket,const cl::sycl::cl_float4 & thenPacket,const cl::sycl::cl_float4 & elsePacket)
```

Границы Ctags · строки 619–627

```
623 Объявляет — cl::sycl::cl_int4 condition( ifPacket.select[0] ? 0 : -1, ifPacket.select[1] ? 0 : -1, ifPacket.select[2] ? 0 : -1, ifPacket.select[3] ? 0 : -1);
626 Возвращает cl::sycl::select(thenPacket, elsePacket, condition)
```

<a id="sym-1795344"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 630 · function

```
cl::sycl::cl_double2 Eigen::internal::pblend(const Selector<unpacket_traits<cl::sycl::cl_double2>::size> & ifPacket,const cl::sycl::cl_double2 & thenPacket,const cl::sycl::cl_double2 & elsePacket)
```

AST · строки 630–637

```
634 Объявляет — cl::sycl::cl_long2 condition(ifPacket.select[0] ? 0 : -1, ifPacket.select[1] ? 0 : -1);
636 Возвращает cl::sycl::select(thenPacket, elsePacket, condition)
```

<a id="sym-1795345"></a>

## Eigen::internal::SYCL_PSTORE

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/PacketMath.h, строка 652 · function

```
SYCL_PSTORE () Eigen::internal::SYCL_PSTORE(u)
```

Границы Ctags · строки 652–664

```
663 Вызывает pstoret<scalar, packet_type, Alignment>(to.get_pointer(), from)
```

<a id="sym-1795346"></a>

## Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator void*

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 73 · function

```
Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator void*() const
```

Границы Ctags · строки 73–73

```
73 Возвращает reinterpret_cast<void *>(m_contents)
```

<a id="sym-1795347"></a>

## Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator base_ptr_t

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 78 · function

```
Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator base_ptr_t() const
```

Границы Ctags · строки 78–78

```
78 Возвращает m_contents
```

<a id="sym-1795348"></a>

## Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 84 · function

```
virtual_pointer_t Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator +(size_t off)
```

AST · строки 84–84

```
84 Возвращает m_contents + off
```

<a id="sym-1795349"></a>

## Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator <

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 87 · function

```
bool Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator <(virtual_pointer_t rhs) const
```

AST · строки 87–90

```
88 Возвращает (static_cast<base_ptr_t>(m_contents) < static_cast<base_ptr_t>(rhs.m_contents))
```

<a id="sym-1795350"></a>

## Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator >

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 92 · function

```
bool Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator >(virtual_pointer_t rhs) const
```

AST · строки 92–95

```
93 Возвращает (static_cast<base_ptr_t>(m_contents) > static_cast<base_ptr_t>(rhs.m_contents))
```

<a id="sym-1795351"></a>

## Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 100 · function

```
bool Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator ==(virtual_pointer_t rhs) const
```

AST · строки 100–103

```
101 Возвращает (static_cast<base_ptr_t>(m_contents) == static_cast<base_ptr_t>(rhs.m_contents))
```

<a id="sym-1795352"></a>

## Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 108 · function

```
bool Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::operator !=(virtual_pointer_t rhs) const
```

AST с фрагментами · строки 108–110

```
109 Возвращает !(this->operator==(rhs))
```

<a id="sym-1795353"></a>

## Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::virtual_pointer_t

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 118 · function

```
Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::virtual_pointer_t(const void * ptr)
```

AST · строки 118–119

```
119 Инициализирует — : m_contents(reinterpret_cast<base_ptr_t>(ptr))
119 Пустое тело функции.
```

<a id="sym-1795354"></a>

## Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::virtual_pointer_t

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 125 · function

```
Eigen::TensorSycl::internal::PointerMapper::virtual_pointer_t::virtual_pointer_t(base_ptr_t u)
```

AST · строки 125–125

```
125 Инициализирует — : m_contents(u)
125 Пустое тело функции.
```

<a id="sym-1795355"></a>

## Eigen::TensorSycl::internal::PointerMapper::is_nullptr

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 136 · function

```
bool Eigen::TensorSycl::internal::PointerMapper::is_nullptr(virtual_pointer_t ptr)
```

AST · строки 136–138

```
137 Возвращает (static_cast<void *>(ptr) == nullptr)
```

<a id="sym-1795356"></a>

## Eigen::TensorSycl::internal::PointerMapper::pMapNode_t::pMapNode_t

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 154 · function

```
Eigen::TensorSycl::internal::PointerMapper::pMapNode_t::pMapNode_t(buffer_t b,size_t size,bool f)
```

AST · строки 154–157

```
155 Инициализирует — : m_buffer{b}, m_size{size}, m_free{f}
156 Вызывает m_buffer.set_final_data(nullptr)
```

<a id="sym-1795357"></a>

## Eigen::TensorSycl::internal::PointerMapper::pMapNode_t::operator <=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 159 · function

```
bool Eigen::TensorSycl::internal::PointerMapper::pMapNode_t::operator <=(const pMapNode_t & rhs)
```

AST · строки 159–159

```
159 Возвращает (m_size <= rhs.m_size)
```

<a id="sym-1795358"></a>

## Eigen::TensorSycl::internal::PointerMapper::get_insertion_point

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 171 · function

```
pointerMap_t::iterator Eigen::TensorSycl::internal::PointerMapper::get_insertion_point(size_t requiredSize)
```

AST · строки 171–190

```
172 Объявляет — typename pointerMap_t::iterator retVal;
173 Объявляет — bool reuse = false;
174 Если (!m_freeList.empty())
176   Перебор — for (auto freeElem : m_freeList)
177     Если (freeElem->second.m_size >= requiredSize)
178       Записывает в retVal значение freeElem
179       Записывает в reuse значение true
181       Вызывает m_freeList.erase(freeElem)
182       Выходит из ближайшего цикла или switch — break;
186 Если (!reuse)
187   Записывает в retVal значение std::prev(m_pointerMap.end())
189 Возвращает retVal
```

<a id="sym-1795359"></a>

## Eigen::TensorSycl::internal::PointerMapper::get_node

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 202 · function

```
pointerMap_t::iterator Eigen::TensorSycl::internal::PointerMapper::get_node(const virtual_pointer_t ptr)
```

AST · строки 202–230

```
203 Если (this->count() == 0)
204   Вызывает m_pointerMap.clear()
205   Вызывает EIGEN_THROW_X(std::out_of_range("There are no pointers allocated\n"))
208 Если (is_nullptr(ptr))
209   Вызывает m_pointerMap.clear()
210   Вызывает EIGEN_THROW_X(std::out_of_range("Cannot access null pointer\n"))
214 Объявляет — auto node = m_pointerMap.lower_bound(ptr);
217 Если (node == std::end(m_pointerMap))
218   Операция — --node
219 Иначе
219   Если (node->first != ptr)
220     Если (node == std::begin(m_pointerMap))
221       Вызывает m_pointerMap.clear()
222       Вызывает EIGEN_THROW_X( std::out_of_range("The pointer is not registered in the map\n"))
226     Операция — --node
229 Возвращает node
```

<a id="sym-1795360"></a>

## Eigen::TensorSycl::internal::PointerMapper::get_buffer

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 236 · function

```
cl::sycl::buffer<buffer_data_type,1> Eigen::TensorSycl::internal::PointerMapper::get_buffer(const virtual_pointer_t ptr)
```

AST · строки 236–249

```
238 Операция — using sycl_buffer_t = cl::sycl::buffer<buffer_data_type, 1>;
244 Объявляет — auto node = get_node(ptr);
245 Вызывает eigen_assert(node->first == ptr || node->first < ptr)
246 Вызывает eigen_assert(ptr < static_cast<virtual_pointer_t>(node->second.m_size + node->first))
248 Возвращает *(static_cast<sycl_buffer_t *>(&node->second.m_buffer))
```

<a id="sym-1795361"></a>

## Eigen::TensorSycl::internal::PointerMapper::get_access

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 261 · function

```
cl::sycl::accessor<buffer_data_type,1,access_mode,access_target> Eigen::TensorSycl::internal::PointerMapper::get_access(const virtual_pointer_t ptr)
```

AST · строки 261–264

```
262 Объявляет — auto buf = get_buffer<buffer_data_type>(ptr);
263 Возвращает buf.template get_access<access_mode, access_target>()
```

<a id="sym-1795362"></a>

## Eigen::TensorSycl::internal::PointerMapper::get_access

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 278 · function

```
cl::sycl::accessor<buffer_data_type,1,access_mode,access_target> Eigen::TensorSycl::internal::PointerMapper::get_access(const virtual_pointer_t ptr,cl::sycl::handler & cgh)
```

AST · строки 278–281

```
279 Объявляет — auto buf = get_buffer<buffer_data_type>(ptr);
280 Возвращает buf.template get_access<access_mode, access_target>(cgh)
```

<a id="sym-1795363"></a>

## Eigen::TensorSycl::internal::PointerMapper::get_offset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 286 · function

```
std::ptrdiff_t Eigen::TensorSycl::internal::PointerMapper::get_offset(const virtual_pointer_t ptr)
```

AST · строки 286–294

```
289 Объявляет — auto node = get_node(ptr);
290 Объявляет — auto start = node->first;
291 Вызывает eigen_assert(start == ptr || start < ptr)
292 Вызывает eigen_assert(ptr < start + node->second.m_size)
293 Возвращает (ptr - start)
```

<a id="sym-1795364"></a>

## Eigen::TensorSycl::internal::PointerMapper::get_element_offset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 301 · function

```
size_t Eigen::TensorSycl::internal::PointerMapper::get_element_offset(const virtual_pointer_t ptr)
```

AST · строки 301–303

```
302 Возвращает get_offset(ptr) / sizeof(buffer_data_type)
```

<a id="sym-1795365"></a>

## Eigen::TensorSycl::internal::PointerMapper::PointerMapper

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 308 · function

```
Eigen::TensorSycl::internal::PointerMapper::PointerMapper(base_ptr_t baseAddress=4096)
```

AST · строки 308–313

```
309 Инициализирует — : m_pointerMap{}, m_freeList{}, m_baseAddress{baseAddress}
310 Если (m_baseAddress == 0)
311   Вызывает EIGEN_THROW_X(std::invalid_argument("Base address cannot be zero\n"))
```

<a id="sym-1795366"></a>

## Eigen::TensorSycl::internal::PointerMapper::PointerMapper

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 318 · prototype

```
Eigen::TensorSycl::internal::PointerMapper::PointerMapper(const PointerMapper &)
```

Явное объявление · строки 318–318

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1795367"></a>

## Eigen::TensorSycl::internal::PointerMapper::clear

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 323 · function

```
void Eigen::TensorSycl::internal::PointerMapper::clear()
```

AST · строки 323–326

```
324 Вызывает m_freeList.clear()
325 Вызывает m_pointerMap.clear()
```

<a id="sym-1795368"></a>

## Eigen::TensorSycl::internal::PointerMapper::add_pointer

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 331 · function

```
virtual_pointer_t Eigen::TensorSycl::internal::PointerMapper::add_pointer(const buffer_t & b)
```

Возвращает результат add_pointer_impl с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–333

```
332 Возвращает add_pointer_impl(b)
```

<a id="sym-1795369"></a>

## Eigen::TensorSycl::internal::PointerMapper::add_pointer

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 338 · function

```
virtual_pointer_t Eigen::TensorSycl::internal::PointerMapper::add_pointer(buffer_t && b)
```

Возвращает результат add_pointer_impl с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–340

```
339 Возвращает add_pointer_impl(b)
```

<a id="sym-1795370"></a>

## Eigen::TensorSycl::internal::PointerMapper::fuse_forward

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 348 · function

```
void Eigen::TensorSycl::internal::PointerMapper::fuse_forward(typename pointerMap_t::iterator & node)
```

AST · строки 348–362

```
349 Цикл с условием — while (node != std::prev(m_pointerMap.end()))
352   Объявляет — auto fwd_node = std::next(node);
353   Если (!fwd_node->second.m_free)
354     Выходит из ближайшего цикла или switch — break;
356   Объявляет — auto fwd_size = fwd_node->second.m_size;
357   Вызывает m_freeList.erase(fwd_node)
358   Вызывает m_pointerMap.erase(fwd_node)
360   Обновляет node->second.m_size операцией += с fwd_size
```

<a id="sym-1795371"></a>

## Eigen::TensorSycl::internal::PointerMapper::fuse_backward

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 370 · function

```
void Eigen::TensorSycl::internal::PointerMapper::fuse_backward(typename pointerMap_t::iterator & node)
```

AST · строки 370–387

```
371 Цикл с условием — while (node != m_pointerMap.begin())
374   Объявляет — auto prev_node = std::prev(node);
375   Если (!prev_node->second.m_free)
376     Выходит из ближайшего цикла или switch — break;
378   Обновляет prev_node->second.m_size операцией += с node->second.m_size
381   Вызывает m_freeList.erase(node)
382   Вызывает m_pointerMap.erase(node)
385   Записывает в node значение prev_node
```

<a id="sym-1795372"></a>

## Eigen::TensorSycl::internal::PointerMapper::remove_pointer

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 394 · function

```
void Eigen::TensorSycl::internal::PointerMapper::remove_pointer(const virtual_pointer_t ptr)
```

AST · строки 394–414

```
395 Если (is_nullptr(ptr))
396   Завершает вызов без значения
398 Объявляет — auto node = this->get_node(ptr);
400 Записывает в node->second.m_free значение true
401 Вызывает m_freeList.emplace(node)
405 Вызывает fuse_forward(node)
406 Вызывает fuse_backward(node)
410 Если (node == std::prev(m_pointerMap.end()))
411   Вызывает m_freeList.erase(node)
412   Вызывает m_pointerMap.erase(node)
```

<a id="sym-1795373"></a>

## Eigen::TensorSycl::internal::PointerMapper::count

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 420 · function

```
size_t Eigen::TensorSycl::internal::PointerMapper::count() const
```

AST · строки 420–420

```
420 Возвращает (m_pointerMap.size() - m_freeList.size())
```

<a id="sym-1795374"></a>

## Eigen::TensorSycl::internal::PointerMapper::add_pointer_impl

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 428 · function

```
virtual_pointer_t Eigen::TensorSycl::internal::PointerMapper::add_pointer_impl(BufferT b)
```

AST · строки 428–468

```
429 Объявляет — virtual_pointer_t retVal = nullptr;
430 Объявляет — size_t bufSize = b.get_count();
431 Объявляет — pMapNode_t p{b, bufSize, false};
433 Если (m_pointerMap.empty())
434   Объявляет — virtual_pointer_t initialVal{m_baseAddress};
435   Вызывает m_pointerMap.emplace(initialVal, p)
436   Возвращает initialVal
439 Объявляет — auto lastElemIter = get_insertion_point(bufSize);
441 Если (lastElemIter->second.m_free)
442   Записывает в lastElemIter->second.m_buffer значение b
443   Записывает в lastElemIter->second.m_free значение false
447   Если (lastElemIter->second.m_size > bufSize)
449     Объявляет — auto remainingSize = lastElemIter->second.m_size - bufSize;
450     Объявляет — pMapNode_t p2{b, remainingSize, true};
453     Записывает в lastElemIter->second.m_size значение bufSize
456     Объявляет — auto newFreePtr = lastElemIter->first + bufSize;
457     Объявляет — auto freeNode = m_pointerMap.emplace(newFreePtr, p2).first;
458     Вызывает m_freeList.emplace(freeNode)
461   Записывает в retVal значение lastElemIter->first
462 Иначе
463   Объявляет — size_t lastSize = lastElemIter->second.m_size;
464   Записывает в retVal значение lastElemIter->first + lastSize
465   Вызывает m_pointerMap.emplace(retVal, p)
467 Возвращает retVal
```

<a id="sym-1795375"></a>

## Eigen::TensorSycl::internal::PointerMapper::SortBySize::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 475 · function

```
bool Eigen::TensorSycl::internal::PointerMapper::SortBySize::operator ()(typename pointerMap_t::iterator a,typename pointerMap_t::iterator b) const
```

AST · строки 475–479

```
477 Возвращает ((a->first < b->first) && (a->second <= b->second)) || ((a->first < b->first) && (b->second <= a->second))
```

<a id="sym-1795376"></a>

## Eigen::TensorSycl::internal::PointerMapper::remove_pointer

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 500 · function

```
void Eigen::TensorSycl::internal::PointerMapper::remove_pointer(const virtual_pointer_t ptr)
```

Границы Ctags · строки 500–505

```
501 Если (is_nullptr(ptr))
502   Завершает вызов без значения
504 Вызывает m_pointerMap.erase(this->get_node(ptr))
```

<a id="sym-1795377"></a>

## Eigen::TensorSycl::internal::SYCLmalloc

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 514 · function

```
void * Eigen::TensorSycl::internal::SYCLmalloc(size_t size,PointerMapper & pMap)
```

AST · строки 514–523

```
515 Если (size == 0)
516   Возвращает nullptr
519 Операция — using buffer_t = cl::sycl::buffer<buffer_data_type_t, 1>;
520 Объявляет — auto thePointer = pMap.add_pointer(buffer_t(cl::sycl::range<1>{size}));
522 Возвращает static_cast<void *>(thePointer)
```

<a id="sym-1795378"></a>

## Eigen::TensorSycl::internal::SYCLfree

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 533 · function

```
void Eigen::TensorSycl::internal::SYCLfree(void * ptr,PointerMapper & pMap)
```

AST · строки 533–535

```
534 Вызывает pMap.template remove_pointer<ReUse>(ptr)
```

<a id="sym-1795379"></a>

## Eigen::TensorSycl::internal::SYCLfreeAll

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 541 · function

```
void Eigen::TensorSycl::internal::SYCLfreeAll(PointerMapper & pMap)
```

Передаёт управление pMap.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 541–543

```
542 Вызывает pMap.clear()
```

<a id="sym-1795380"></a>

## Eigen::TensorSycl::internal::RangeAccess::RangeAccess

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 558 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::RangeAccess::RangeAccess(accessor access,size_t offset,std::intptr_t virtual_ptr)
```

Границы Ctags · строки 558–561

```
561 Пустое тело функции.
```

<a id="sym-1795381"></a>

## Eigen::TensorSycl::internal::RangeAccess::RangeAccess

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 568 · function

```
Eigen::TensorSycl::internal::RangeAccess::RangeAccess(std::nullptr_t)
```

AST · строки 568–568

```
568 Инициализирует — : RangeAccess()
568 Пустое тело функции.
```

<a id="sym-1795382"></a>

## Eigen::TensorSycl::internal::RangeAccess::get_pointer

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 570 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ptr_t Eigen::TensorSycl::internal::RangeAccess::get_pointer() const
```

AST · строки 570–572

```
571 Возвращает (access_.get_pointer().get() + offset_)
```

<a id="sym-1795383"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 574 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE self_t & Eigen::TensorSycl::internal::RangeAccess::operator +=(Index offset)
```

Границы Ctags · строки 574–577

```
575 Обновляет offset_ операцией += с (offset)
576 Возвращает *this
```

<a id="sym-1795384"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 579 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE self_t Eigen::TensorSycl::internal::RangeAccess::operator +(Index offset) const
```

Возвращает результат self_t с аргументами access_, offset_ + offset, virtual_ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–581

```
580 Возвращает self_t(access_, offset_ + offset, virtual_ptr_)
```

<a id="sym-1795385"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 583 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE self_t Eigen::TensorSycl::internal::RangeAccess::operator -(Index offset) const
```

Возвращает результат self_t с аргументами access_, offset_ - offset, virtual_ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–585

```
584 Возвращает self_t(access_, offset_ - offset, virtual_ptr_)
```

<a id="sym-1795386"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 587 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE self_t & Eigen::TensorSycl::internal::RangeAccess::operator -=(Index offset)
```

Границы Ctags · строки 587–590

```
588 Обновляет offset_ операцией -= с offset
589 Возвращает *this
```

<a id="sym-1795387"></a>

## Eigen::TensorSycl::internal::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 593 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::TensorSycl::internal::operator ==(const RangeAccess & lhs,std::nullptr_t)
```

AST · строки 593–596

```
595 Возвращает ((lhs.virtual_ptr_ == -1))
```

<a id="sym-1795388"></a>

## Eigen::TensorSycl::internal::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 597 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::TensorSycl::internal::operator !=(const RangeAccess & lhs,std::nullptr_t i)
```

AST · строки 597–600

```
599 Возвращает !(lhs == i)
```

<a id="sym-1795389"></a>

## Eigen::TensorSycl::internal::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 603 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::TensorSycl::internal::operator ==(std::nullptr_t,const RangeAccess & rhs)
```

AST · строки 603–606

```
605 Возвращает ((rhs.virtual_ptr_ == -1))
```

<a id="sym-1795390"></a>

## Eigen::TensorSycl::internal::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 607 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::TensorSycl::internal::operator !=(std::nullptr_t i,const RangeAccess & rhs)
```

AST · строки 607–610

```
609 Возвращает !(i == rhs)
```

<a id="sym-1795391"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 612 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE self_t & Eigen::TensorSycl::internal::RangeAccess::operator ++()
```

Границы Ctags · строки 612–615

```
613 Операция — offset_++
614 Возвращает (*this)
```

<a id="sym-1795392"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 618 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE self_t Eigen::TensorSycl::internal::RangeAccess::operator ++(int i)
```

AST · строки 618–623

```
619 Вызывает EIGEN_UNUSED_VARIABLE(i)
620 Объявляет — self_t temp_iterator(*this);
621 Операция — offset_++
622 Возвращает temp_iterator
```

<a id="sym-1795393"></a>

## Eigen::TensorSycl::internal::RangeAccess::get_size

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 625 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::ptrdiff_t Eigen::TensorSycl::internal::RangeAccess::get_size() const
```

Границы Ctags · строки 625–627

```
626 Возвращает (access_.get_count() - offset_)
```

<a id="sym-1795394"></a>

## Eigen::TensorSycl::internal::RangeAccess::get_offset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 629 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::ptrdiff_t Eigen::TensorSycl::internal::RangeAccess::get_offset() const
```

Границы Ctags · строки 629–631

```
630 Возвращает offset_
```

<a id="sym-1795395"></a>

## Eigen::TensorSycl::internal::RangeAccess::set_offset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 633 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::RangeAccess::set_offset(std::ptrdiff_t offset)
```

Выполняет присваивание offset_ из offset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 633–635

```
634 Записывает в offset_ значение offset
```

<a id="sym-1795396"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 637 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ref_t Eigen::TensorSycl::internal::RangeAccess::operator *() const
```

AST · строки 637–639

```
638 Возвращает *get_pointer()
```

<a id="sym-1795397"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 641 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ref_t Eigen::TensorSycl::internal::RangeAccess::operator *()
```

AST · строки 641–643

```
642 Возвращает *get_pointer()
```

<a id="sym-1795398"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator ->

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 645 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ptr_t Eigen::TensorSycl::internal::RangeAccess::operator ->()
```

Явное объявление · строки 645–645

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1795399"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 647 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ref_t Eigen::TensorSycl::internal::RangeAccess::operator [](int x)
```

AST · строки 647–649

```
648 Возвращает *(get_pointer() + x)
```

<a id="sym-1795400"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 651 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ref_t Eigen::TensorSycl::internal::RangeAccess::operator [](int x) const
```

AST · строки 651–653

```
652 Возвращает *(get_pointer() + x)
```

<a id="sym-1795401"></a>

## Eigen::TensorSycl::internal::RangeAccess::get_virtual_pointer

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 655 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE scalar_t * Eigen::TensorSycl::internal::RangeAccess::get_virtual_pointer() const
```

AST · строки 655–658

```
656 Возвращает reinterpret_cast<scalar_t *>(virtual_ptr_ + (offset_ * sizeof(scalar_t)))
```

<a id="sym-1795402"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator bool

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 660 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::RangeAccess::operator bool() const
```

Границы Ctags · строки 660–662

```
661 Возвращает (virtual_ptr_ != -1)
```

<a id="sym-1795403"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator RangeAccess<AcMd,const T>

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 664 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::RangeAccess::operator RangeAccess<AcMd,const T>()
```

Границы Ctags · строки 664–666

```
665 Возвращает RangeAccess<AcMd, const T>(access_, offset_, virtual_ptr_)
```

<a id="sym-1795404"></a>

## Eigen::TensorSycl::internal::RangeAccess::operator RangeAccess<AcMd,const T>

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 669 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::TensorSycl::internal::RangeAccess::operator RangeAccess<AcMd,const T>() const
```

Границы Ctags · строки 669–671

```
670 Возвращает RangeAccess<AcMd, const T>(access_, offset_, virtual_ptr_)
```

<a id="sym-1795405"></a>

## Eigen::TensorSycl::internal::RangeAccess::bind

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/SyclMemoryModel.h, строка 673 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::TensorSycl::internal::RangeAccess::bind(cl::sycl::handler & cgh) const
```

Передаёт управление cgh.require с аргументами access_. Сам вызов записан как отдельная инструкция.

AST · строки 673–676

```
675 Вызывает cgh.require(access_)
```

<a id="sym-1795406"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/TypeCasting.h, строка 35 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE cl::sycl::cl_int4 Eigen::internal::pcast(const cl::sycl::cl_float4 & a)
```

AST · строки 35–38

```
36 Возвращает a .template convert<cl::sycl::cl_int, cl::sycl::rounding_mode::automatic>()
```

<a id="sym-1795407"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/TypeCasting.h, строка 47 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE cl::sycl::cl_float4 Eigen::internal::pcast(const cl::sycl::cl_int4 & a)
```

AST · строки 47–50

```
48 Возвращает a.template convert<cl::sycl::cl_float, cl::sycl::rounding_mode::automatic>()
```

<a id="sym-1795408"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/TypeCasting.h, строка 59 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE cl::sycl::cl_float4 Eigen::internal::pcast(const cl::sycl::cl_double2 & a,const cl::sycl::cl_double2 & b)
```

AST · строки 59–66

```
61 Объявляет — auto a1 = a.template convert<cl::sycl::cl_float, cl::sycl::rounding_mode::automatic>();
63 Объявляет — auto b1 = b.template convert<cl::sycl::cl_float, cl::sycl::rounding_mode::automatic>();
65 Возвращает cl::sycl::float4(a1.x(), a1.y(), b1.x(), b1.y())
```

<a id="sym-1795409"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SYCL/TypeCasting.h, строка 75 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE cl::sycl::cl_double2 Eigen::internal::pcast(const cl::sycl::cl_float4 & a)
```

AST · строки 75–78

```
77 Возвращает cl::sycl::cl_double2(a.x(), a.y())
```

<a id="sym-1795410"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 27 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1795411"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 28 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd(const Packet2d & a)
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1795412"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 34 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1795413"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 35 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf(const Packet4f & a)
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1795414"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 98 · prototype

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet2cf,2> & kernel)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792365) · [вариант 2](symbols-1796.md#sym-1795467) · [вариант 3](symbols-1796.md#sym-1795477)

Комментарий исходника

```
Forward declaration
```

<a id="sym-1795415"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 101 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pload(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 101–101

```
101 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet1cd(pload<Packet2d>((const double*)from));
```

<a id="sym-1795416"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 102 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::ploadu(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 102–102

```
102 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet1cd(ploadu<Packet2d>((const double*)from));
```

<a id="sym-1795417"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 103 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<double> * to,const Packet1cd & from)
```

AST · строки 103–103

```
103 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore((double*)to, from.v);
```

<a id="sym-1795418"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 104 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<double> * to,const Packet1cd & from)
```

AST · строки 104–104

```
104 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu((double*)to, from.v);
```

<a id="sym-1795419"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 106 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pset1(const std::complex<double> & from)
```

Границы Ctags · строки 106–107

```
107 Возвращает ploadu<Packet1cd>(&from)
```

<a id="sym-1795420"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 109 · function

```
EIGEN_DEVICE_FUNC Packet1cd Eigen::internal::pgather(const std::complex<double> * from,Index stride EIGEN_UNUSED)
```

Границы Ctags · строки 109–112

```
111 Возвращает pload<Packet1cd>(from)
```

<a id="sym-1795421"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 113 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<double> * to,const Packet1cd & from,Index stride EIGEN_UNUSED)
```

AST · строки 113–116

```
115 Вызывает pstore<std::complex<double> >(to, from)
```

<a id="sym-1795422"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 117 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::padd(const Packet1cd & a,const Packet1cd & b)
```

Возвращает результат Packet1cd с аргументами a.v + b.v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 117–117

```
117 Возвращает Packet1cd(a.v + b.v)
```

<a id="sym-1795423"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 118 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::psub(const Packet1cd & a,const Packet1cd & b)
```

Возвращает результат Packet1cd с аргументами a.v - b.v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–118

```
118 Возвращает Packet1cd(a.v - b.v)
```

<a id="sym-1795424"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 119 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pnegate(const Packet1cd & a)
```

AST · строки 119–119

```
119 Возвращает Packet1cd(pnegate(Packet2d(a.v)))
```

<a id="sym-1795425"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 120 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pconj(const Packet1cd & a)
```

AST · строки 120–120

```
120 Возвращает Packet1cd((Packet2d)vec_xor((Packet2d)a.v, (Packet2d)p2ul_CONJ_XOR2))
```

<a id="sym-1795426"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 121 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pmul(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 121–137

```
123 Объявляет — Packet2d a_re, a_im, v1, v2;
126 Записывает в a_re значение vec_perm(a.v, a.v, p16uc_PSET64_HI)
128 Записывает в a_im значение vec_perm(a.v, a.v, p16uc_PSET64_LO)
130 Записывает в v1 значение vec_madd(a_re, b.v, p2d_ZERO)
132 Записывает в v2 значение vec_madd(a_im, b.v, p2d_ZERO)
133 Записывает в v2 значение (Packet2d) vec_sld((Packet4ui)v2, (Packet4ui)v2, 8)
134 Записывает в v2 значение (Packet2d) vec_xor((Packet2d)v2, (Packet2d) p2ul_CONJ_XOR1)
136 Возвращает Packet1cd(v1 + v2)
```

<a id="sym-1795427"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 138 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pand(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 138–138

```
138 Возвращает Packet1cd(vec_and(a.v,b.v))
```

<a id="sym-1795428"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 139 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::por(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 139–139

```
139 Возвращает Packet1cd(vec_or(a.v,b.v))
```

<a id="sym-1795429"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 140 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pxor(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 140–140

```
140 Возвращает Packet1cd(vec_xor(a.v,b.v))
```

<a id="sym-1795430"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 141 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pandnot(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 141–141

```
141 Возвращает Packet1cd(vec_and(a.v, vec_nor(b.v,b.v)))
```

<a id="sym-1795431"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 142 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::ploaddup(const std::complex<double> * from)
```

Границы Ctags · строки 142–142

```
142 Возвращает pset1<Packet1cd>(*from)
```

<a id="sym-1795432"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 143 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pcmp_eq(const Packet1cd & a,const Packet1cd & b)
```

AST · строки 143–147

```
144 Объявляет — Packet2d eq = vec_cmpeq (a.v, b.v);
145 Объявляет — Packet2d tmp = { eq[1], eq[0] };
146 Возвращает (Packet1cd)pand<Packet2d>(eq, tmp)
```

<a id="sym-1795433"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 149 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const std::complex<double> * addr)
```

Передаёт управление EIGEN_ZVECTOR_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 149–149

```
149 Вызывает EIGEN_ZVECTOR_PREFETCH(addr)
```

<a id="sym-1795434"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 151 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::pfirst(const Packet1cd & a)
```

Границы Ctags с фрагментами · строки 151–157

```
153 Объявляет — std::complex<double> EIGEN_ALIGN16 res;
154 Вызывает pstore<std::complex<double> >(&res, a)
156 Возвращает res
```

<a id="sym-1795435"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 159 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::preverse(const Packet1cd & a)
```

AST · строки 159–159

```
159 Возвращает a
```

<a id="sym-1795436"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 160 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux(const Packet1cd & a)
```

Возвращает результат pfirst с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 160–163

```
162 Возвращает pfirst(a)
```

<a id="sym-1795437"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 164 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux_mul(const Packet1cd & a)
```

Возвращает результат pfirst с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164–167

```
166 Возвращает pfirst(a)
```

<a id="sym-1795438"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 168 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet1cd,Packet2d)
```

Границы Ctags · строки 168–176

```
173 Объявляет — Packet1cd res = pmul(a,pconj(b));
174 Объявляет — Packet2d s = vec_madd(b.v, b.v, p2d_ZERO_);
175 Возвращает Packet1cd(pdiv(res.v, s + vec_perm(s, s, p16uc_REVERSE64)))
```

<a id="sym-1795439"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 178 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pcplxflip(const Packet1cd & x)
```

AST · строки 178–181

```
180 Возвращает Packet1cd(preverse(Packet2d(x.v)))
```

<a id="sym-1795440"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 183 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet1cd,2> & kernel)
```

AST · строки 183–188

```
185 Объявляет — Packet2d tmp = vec_perm(kernel.packet[0].v, kernel.packet[1].v, p16uc_TRANSPOSE64_HI);
186 Записывает в kernel.packet[1].v значение vec_perm(kernel.packet[0].v, kernel.packet[1].v, p16uc_TRANSPOSE64_LO)
187 Записывает в kernel.packet[0].v значение tmp
```

<a id="sym-1795441"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 191 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pload(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 191–191

```
191 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet2cf(pload<Packet4f>((const float*)from));
```

<a id="sym-1795442"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 192 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::ploadu(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 192–192

```
192 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet2cf(ploadu<Packet4f>((const float*)from));
```

<a id="sym-1795443"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 193 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<float> * to,const Packet2cf & from)
```

AST · строки 193–193

```
193 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore((float*)to, from.v);
```

<a id="sym-1795444"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 194 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<float> * to,const Packet2cf & from)
```

AST · строки 194–194

```
194 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu((float*)to, from.v);
```

<a id="sym-1795445"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 196 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::pfirst(const Packet2cf & a)
```

Границы Ctags с фрагментами · строки 196–202

```
198 Объявляет — std::complex<float> EIGEN_ALIGN16 res[2];
199 Вызывает pstore<std::complex<float> >(res, a)
201 Возвращает res[0]
```

<a id="sym-1795446"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 206 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pset1(const std::complex<float> & from)
```

Границы Ctags · строки 206–212

```
208 Объявляет — Packet2cf res;
209 Записывает в res.cd[0] значение Packet1cd(vec_ld2f((const float *)&from))
210 Записывает в res.cd[1] значение res.cd[0]
211 Возвращает res
```

<a id="sym-1795447"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 214 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pset1(const std::complex<float> & from)
```

Границы Ctags · строки 214–223

```
216 Объявляет — Packet2cf res;
217 Если ((std::ptrdiff_t(&from) % 16) == 0)
218   Записывает в res.v значение pload<Packet4f>((const float *)&from)
219 Иначе
220   Записывает в res.v значение ploadu<Packet4f>((const float *)&from)
221 Записывает в res.v значение vec_perm(res.v, res.v, p16uc_PSET64_HI)
222 Возвращает res
```

<a id="sym-1795448"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 226 · function

```
EIGEN_DEVICE_FUNC Packet2cf Eigen::internal::pgather(const std::complex<float> * from,Index stride)
```

Границы Ctags с фрагментами · строки 226–232

```
228 Объявляет — std::complex<float> EIGEN_ALIGN16 af[2];
229 Записывает в af[0] значение from[0*stride]
230 Записывает в af[1] значение from[1*stride]
231 Возвращает pload<Packet2cf>(af)
```

<a id="sym-1795449"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 233 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<float> * to,const Packet2cf & from,Index stride)
```

AST с фрагментами · строки 233–239

```
235 Объявляет — std::complex<float> EIGEN_ALIGN16 af[2];
236 Вызывает pstore<std::complex<float> >((std::complex<float> *) af, from)
237 Записывает в to[0*stride] значение af[0]
238 Записывает в to[1*stride] значение af[1]
```

<a id="sym-1795450"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 241 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::padd(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 241–241

```
241 Возвращает Packet2cf(padd<Packet4f>(a.v, b.v))
```

<a id="sym-1795451"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 242 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::psub(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 242–242

```
242 Возвращает Packet2cf(psub<Packet4f>(a.v, b.v))
```

<a id="sym-1795452"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 243 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pnegate(const Packet2cf & a)
```

AST · строки 243–243

```
243 Возвращает Packet2cf(pnegate(Packet4f(a.v)))
```

<a id="sym-1795453"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 245 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pand(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 245–245

```
245 Возвращает Packet2cf(pand<Packet4f>(a.v,b.v))
```

<a id="sym-1795454"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 246 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::por(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 246–246

```
246 Возвращает Packet2cf(por<Packet4f>(a.v,b.v))
```

<a id="sym-1795455"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 247 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pxor(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 247–247

```
247 Возвращает Packet2cf(pxor<Packet4f>(a.v,b.v))
```

<a id="sym-1795456"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 248 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pandnot(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 248–248

```
248 Возвращает Packet2cf(pandnot<Packet4f>(a.v,b.v))
```

<a id="sym-1795457"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 250 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::ploaddup(const std::complex<float> * from)
```

Границы Ctags · строки 250–250

```
250 Возвращает pset1<Packet2cf>(*from)
```

<a id="sym-1795458"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 252 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const std::complex<float> * addr)
```

Передаёт управление EIGEN_ZVECTOR_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 252–252

```
252 Вызывает EIGEN_ZVECTOR_PREFETCH(addr)
```

<a id="sym-1795459"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 257 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcmp_eq(const Packet2cf & a,const Packet2cf & b)
```

AST · строки 257–265

```
258 Объявляет — Packet4f eq = pcmp_eq<Packet4f> (a.v, b.v);
259 Объявляет — Packet2cf res;
260 Объявляет — Packet2d tmp1 = { eq.v4f[0][1], eq.v4f[0][0] };
261 Объявляет — Packet2d tmp2 = { eq.v4f[1][1], eq.v4f[1][0] };
262 Записывает в res.v.v4f[0] значение pand<Packet2d>(eq.v4f[0], tmp1)
263 Записывает в res.v.v4f[1] значение pand<Packet2d>(eq.v4f[1], tmp2)
264 Возвращает res
```

<a id="sym-1795460"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 267 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pconj(const Packet2cf & a)
```

AST · строки 267–273

```
269 Объявляет — Packet2cf res;
270 Записывает в res.v.v4f[0] значение pconj(Packet1cd(reinterpret_cast<Packet2d>(a.v.v4f[0]))).v
271 Записывает в res.v.v4f[1] значение pconj(Packet1cd(reinterpret_cast<Packet2d>(a.v.v4f[1]))).v
272 Возвращает res
```

<a id="sym-1795461"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 275 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pmul(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 275–281

```
277 Объявляет — Packet2cf res;
278 Записывает в res.v.v4f[0] значение pmul(Packet1cd(reinterpret_cast<Packet2d>(a.v.v4f[0])), Packet1cd(reinterpret_cast<Packet2d>(b.v.v4f[0]))).v
279 Записывает в res.v.v4f[1] значение pmul(Packet1cd(reinterpret_cast<Packet2d>(a.v.v4f[1])), Packet1cd(reinterpret_cast<Packet2d>(b.v.v4f[1]))).v
280 Возвращает res
```

<a id="sym-1795462"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 283 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::preverse(const Packet2cf & a)
```

AST · строки 283–289

```
285 Объявляет — Packet2cf res;
286 Записывает в res.cd[0] значение a.cd[1]
287 Записывает в res.cd[1] значение a.cd[0]
288 Возвращает res
```

<a id="sym-1795463"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 291 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux(const Packet2cf & a)
```

Границы Ctags · строки 291–297

```
293 Объявляет — std::complex<float> res;
294 Объявляет — Packet1cd b = padd<Packet1cd>(a.cd[0], a.cd[1]);
295 Вызывает vec_st2f(b.v, (float*)&res)
296 Возвращает res
```

<a id="sym-1795464"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 299 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux_mul(const Packet2cf & a)
```

Границы Ctags · строки 299–305

```
301 Объявляет — std::complex<float> res;
302 Объявляет — Packet1cd b = pmul<Packet1cd>(a.cd[0], a.cd[1]);
303 Вызывает vec_st2f(b.v, (float*)&res)
304 Возвращает res
```

<a id="sym-1795465"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 307 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet2cf,Packet4f)
```

Границы Ctags · строки 307–316

```
312 Объявляет — Packet2cf res;
313 Записывает в res.cd[0] значение pdiv<Packet1cd>(a.cd[0], b.cd[0])
314 Записывает в res.cd[1] значение pdiv<Packet1cd>(a.cd[1], b.cd[1])
315 Возвращает res
```

<a id="sym-1795466"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 318 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcplxflip(const Packet2cf & x)
```

AST · строки 318–324

```
320 Объявляет — Packet2cf res;
321 Записывает в res.cd[0] значение pcplxflip(x.cd[0])
322 Записывает в res.cd[1] значение pcplxflip(x.cd[1])
323 Возвращает res
```

<a id="sym-1795467"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 326 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet2cf,2> & kernel)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_COMPLEX32_ALTIVEC_H
#if !defined(__ARCH__) || (defined(__ARCH__) && __ARCH__ < 12)
```

AST · строки 326–331

```
328 Объявляет — Packet1cd tmp = kernel.packet[0].cd[1];
329 Записывает в kernel.packet[0].cd[1] значение kernel.packet[1].cd[0]
330 Записывает в kernel.packet[1].cd[0] значение tmp
```

<a id="sym-1795468"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 333 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pblend(const Selector<2> & ifPacket,const Packet2cf & thenPacket,const Packet2cf & elsePacket)
```

AST · строки 333–338

```
334 Объявляет — Packet2cf result;
335 Объявляет — const Selector<4> ifPacket4 = { ifPacket.select[0], ifPacket.select[0], ifPacket.select[1], ifPacket.select[1] };
336 Записывает в result.v значение pblend<Packet4f>(ifPacket4, thenPacket.v, elsePacket.v)
337 Возвращает result
```

<a id="sym-1795469"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 340 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcmp_eq(const Packet2cf & a,const Packet2cf & b)
```

AST · строки 340–344

```
341 Объявляет — Packet4f eq = vec_cmpeq (a.v, b.v);
342 Объявляет — Packet4f tmp = { eq[1], eq[0], eq[3], eq[2] };
343 Возвращает (Packet2cf)pand<Packet4f>(eq, tmp)
```

<a id="sym-1795470"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 345 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pconj(const Packet2cf & a)
```

AST · строки 345–345

```
345 Возвращает Packet2cf(pxor<Packet4f>(a.v, reinterpret_cast<Packet4f>(p4ui_CONJ_XOR)))
```

<a id="sym-1795471"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 346 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pmul(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 346–366

```
348 Объявляет — Packet4f a_re, a_im, prod, prod_im;
351 Записывает в a_re значение vec_perm(a.v, a.v, p16uc_PSET32_WODD)
354 Записывает в a_im значение vec_perm(a.v, a.v, p16uc_PSET32_WEVEN)
357 Записывает в prod_im значение a_im * b.v
358 Записывает в prod_im значение pxor<Packet4f>(prod_im, reinterpret_cast<Packet4f>(p4ui_CONJ_XOR))
360 Записывает в prod_im значение vec_perm(prod_im, prod_im, p16uc_COMPLEX32_REV)
363 Записывает в prod значение pmadd<Packet4f>(a_re, b.v, prod_im)
365 Возвращает Packet2cf(prod)
```

<a id="sym-1795472"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 368 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::preverse(const Packet2cf & a)
```

AST · строки 368–373

```
370 Объявляет — Packet4f rev_a;
371 Записывает в rev_a значение vec_perm(a.v, a.v, p16uc_COMPLEX32_REV2)
372 Возвращает Packet2cf(rev_a)
```

<a id="sym-1795473"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 375 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux(const Packet2cf & a)
```

Границы Ctags · строки 375–381

```
377 Объявляет — Packet4f b;
378 Записывает в b значение vec_sld(a.v, a.v, 8)
379 Записывает в b значение padd<Packet4f>(a.v, b)
380 Возвращает pfirst<Packet2cf>(Packet2cf(b))
```

<a id="sym-1795474"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 383 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux_mul(const Packet2cf & a)
```

Границы Ctags · строки 383–391

```
385 Объявляет — Packet4f b;
386 Объявляет — Packet2cf prod;
387 Записывает в b значение vec_sld(a.v, a.v, 8)
388 Записывает в prod значение pmul<Packet2cf>(a, Packet2cf(b))
390 Возвращает pfirst<Packet2cf>(prod)
```

<a id="sym-1795475"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 393 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet2cf,Packet4f)
```

Границы Ctags · строки 393–401

```
398 Объявляет — Packet2cf res = pmul(a, pconj(b));
399 Объявляет — Packet4f s = pmul<Packet4f>(b.v, b.v);
400 Возвращает Packet2cf(pdiv(res.v, padd<Packet4f>(s, vec_perm(s, s, p16uc_COMPLEX32_REV))))
```

<a id="sym-1795476"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 403 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcplxflip(const Packet2cf & x)
```

AST · строки 403–406

```
405 Возвращает Packet2cf(vec_perm(x.v, x.v, p16uc_COMPLEX32_REV))
```

<a id="sym-1795477"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 408 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet2cf,2> & kernel)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_COMPLEX32_ALTIVEC_H
#if !defined(__ARCH__) || (defined(__ARCH__) && __ARCH__ < 12) → #else
```

AST · строки 408–413

```
410 Объявляет — Packet4f tmp = vec_perm(kernel.packet[0].v, kernel.packet[1].v, p16uc_TRANSPOSE64_HI);
411 Записывает в kernel.packet[1].v значение vec_perm(kernel.packet[0].v, kernel.packet[1].v, p16uc_TRANSPOSE64_LO)
412 Записывает в kernel.packet[0].v значение tmp
```

<a id="sym-1795478"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/Complex.h, строка 415 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pblend(const Selector<2> & ifPacket,const Packet2cf & thenPacket,const Packet2cf & elsePacket)
```

AST · строки 415–419

```
416 Объявляет — Packet2cf result;
417 Записывает в result.v значение reinterpret_cast<Packet4f>(pblend<Packet2d>(ifPacket, reinterpret_cast<Packet2d>(thenPacket.v), reinterpret_cast<Packet2d>(elsePacket.v)))
418 Возвращает result
```

<a id="sym-1795479"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/MathFunctions.h, строка 89 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::pexp(const Packet2d & _x)
```

AST · строки 89–137

```
91 Объявляет — Packet2d x = _x;
93 Объявляет — Packet2d tmp, fx;
94 Объявляет — Packet2l emm0;
97 Записывает в x значение pmax(pmin(x, p2d_exp_hi), p2d_exp_lo)
99 Записывает в fx значение pmadd(p2d_cephes_LOG2EF, x, p2d_half)
101 Записывает в fx значение vec_floor(fx)
103 Записывает в tmp значение pmul(fx, p2d_cephes_exp_C1)
104 Объявляет — Packet2d z = pmul(fx, p2d_cephes_exp_C2);
105 Записывает в x значение psub(x, tmp)
106 Записывает в x значение psub(x, z)
108 Объявляет — Packet2d x2 = pmul(x,x);
110 Объявляет — Packet2d px = p2d_cephes_exp_p0;
111 Записывает в px значение pmadd(px, x2, p2d_cephes_exp_p1)
112 Записывает в px значение pmadd(px, x2, p2d_cephes_exp_p2)
113 Записывает в px значение pmul (px, x)
115 Объявляет — Packet2d qx = p2d_cephes_exp_q0;
116 Записывает в qx значение pmadd(qx, x2, p2d_cephes_exp_q1)
117 Записывает в qx значение pmadd(qx, x2, p2d_cephes_exp_q2)
118 Записывает в qx значение pmadd(qx, x2, p2d_cephes_exp_q3)
120 Записывает в x значение pdiv(px,psub(qx,px))
121 Записывает в x значение pmadd(p2d_2,x,p2d_1)
124 Записывает в emm0 значение vec_ctsl(fx, 0)
126 Объявляет — static const Packet2l p2l_1023 = { 1023, 1023 };
127 Объявляет — static const Packet2ul p2ul_52 = { 52, 52 };
129 Записывает в emm0 значение emm0 + p2l_1023
130 Записывает в emm0 значение emm0 << reinterpret_cast<Packet2l>(p2ul_52)
134 Объявляет — Packet2ul isnumber_mask = reinterpret_cast<Packet2ul>(vec_cmpeq(_x, _x));
135 Возвращает vec_sel(_x, pmax(pmul(x, reinterpret_cast<Packet2d>(emm0)), _x), isnumber_mask)
```

<a id="sym-1795480"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/MathFunctions.h, строка 140 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::pexp(const Packet4f & _x)
```

AST · строки 140–184

```
142 Ветка препроцессора — #if !defined(__ARCH__) || (defined(__ARCH__) && __ARCH__ >= 12)
143   Объявляет — Packet4f x = _x;
145   Объявляет — Packet4f tmp, fx;
146   Объявляет — Packet4i emm0;
149   Записывает в x значение pmax(pmin(x, p4f_exp_hi), p4f_exp_lo)
152   Записывает в fx значение pmadd(x, p4f_cephes_LOG2EF, p4f_half)
154   Записывает в fx значение pfloor(fx)
156   Записывает в tmp значение pmul(fx, p4f_cephes_exp_C1)
157   Объявляет — Packet4f z = pmul(fx, p4f_cephes_exp_C2);
158   Записывает в x значение psub(x, tmp)
159   Записывает в x значение psub(x, z)
161   Записывает в z значение pmul(x,x)
163   Объявляет — Packet4f y = p4f_cephes_exp_p0;
164   Записывает в y значение pmadd(y, x, p4f_cephes_exp_p1)
165   Записывает в y значение pmadd(y, x, p4f_cephes_exp_p2)
166   Записывает в y значение pmadd(y, x, p4f_cephes_exp_p3)
167   Записывает в y значение pmadd(y, x, p4f_cephes_exp_p4)
168   Записывает в y значение pmadd(y, x, p4f_cephes_exp_p5)
169   Записывает в y значение pmadd(y, z, x)
170   Записывает в y значение padd(y, p4f_1)
173   Записывает в emm0 значение (Packet4i){ (int)fx[0], (int)fx[1], (int)fx[2], (int)fx[3] }
174   Записывает в emm0 значение emm0 + p4i_0x7f
175   Записывает в emm0 значение emm0 << reinterpret_cast<Packet4i>(p4i_23)
177   Возвращает pmax(pmul(y, reinterpret_cast<Packet4f>(emm0)), _x)
178   Ветка препроцессора — #else
179     Объявляет — Packet4f res;
180     Записывает в res.v4f[0] значение pexp<Packet2d>(_x.v4f[0])
181     Записывает в res.v4f[1] значение pexp<Packet2d>(_x.v4f[1])
182     Возвращает res
```

<a id="sym-1795481"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/MathFunctions.h, строка 187 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::psqrt(const Packet2d & x)
```

Возвращает результат vec_sqrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает vec_sqrt(x)
```

<a id="sym-1795482"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/MathFunctions.h, строка 193 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::psqrt(const Packet4f & x)
```

AST · строки 193–203

```
195 Объявляет — Packet4f res;
196 Ветка препроцессора — #if !defined(__ARCH__) || (defined(__ARCH__) && __ARCH__ >= 12)
197   Записывает в res значение vec_sqrt(x)
198   Ветка препроцессора — #else
199     Записывает в res.v4f[0] значение psqrt<Packet2d>(x.v4f[0])
200     Записывает в res.v4f[1] значение psqrt<Packet2d>(x.v4f[1])
202 Возвращает res
```

<a id="sym-1795483"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/MathFunctions.h, строка 206 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::prsqrt(const Packet2d & x)
```

AST · строки 206–208

```
207 Возвращает pset1<Packet2d>(1.0) / psqrt<Packet2d>(x)
```

<a id="sym-1795484"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/MathFunctions.h, строка 211 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::prsqrt(const Packet4f & x)
```

AST · строки 211–220

```
212 Объявляет — Packet4f res;
213 Ветка препроцессора — #if !defined(__ARCH__) || (defined(__ARCH__) && __ARCH__ >= 12)
214   Записывает в res значение pset1<Packet4f>(1.0) / psqrt<Packet4f>(x)
215   Ветка препроцессора — #else
216     Записывает в res.v4f[0] значение prsqrt<Packet2d>(x.v4f[0])
217     Записывает в res.v4f[1] значение prsqrt<Packet2d>(x.v4f[1])
219 Возвращает res
```

<a id="sym-1795485"></a>

## Eigen::internal::ptanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/ZVector/MathFunctions.h, строка 225 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::ptanh(const Packet4f & x)
```

Возвращает результат internal::generic_fast_tanh_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–227

```
226 Возвращает internal::generic_fast_tanh_float(x)
```

<a id="sym-1795486"></a>

## Eigen::internal::assign_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/AssignmentFunctors.h, строка 23 · function

```
Eigen::internal::assign_op::EIGEN_EMPTY_STRUCT_CTOR(assign_op)
```

Выполняет присваивание a из b. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 23–24

```
24 Записывает в a значение b
```

<a id="sym-1795487"></a>

## Eigen::internal::assign_op::assignPacket

Source/ThirdParty/Eigen/Eigen/src/Core/functors/AssignmentFunctors.h, строка 27 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::assign_op::assignPacket(DstScalar * a,const Packet & b) const
```

AST · строки 27–28

```
28 Вызывает internal::pstoret<DstScalar,Packet,Alignment>(a,b)
```

<a id="sym-1795488"></a>

## Eigen::internal::add_assign_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/AssignmentFunctors.h, строка 48 · function

```
Eigen::internal::add_assign_op::EIGEN_EMPTY_STRUCT_CTOR(add_assign_op)
```

Границы Ctags · строки 48–49

```
49 Обновляет a операцией += с b
```

<a id="sym-1795489"></a>

## Eigen::internal::add_assign_op::assignPacket

Source/ThirdParty/Eigen/Eigen/src/Core/functors/AssignmentFunctors.h, строка 52 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::add_assign_op::assignPacket(DstScalar * a,const Packet & b) const
```

AST · строки 52–53

```
53 Вызывает internal::pstoret<DstScalar,Packet,Alignment>(a,internal::padd(internal::ploadt<Packet,Alignment>(a),b))
```

<a id="sym-1795490"></a>

## Eigen::internal::sub_assign_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/AssignmentFunctors.h, строка 69 · function

```
Eigen::internal::sub_assign_op::EIGEN_EMPTY_STRUCT_CTOR(sub_assign_op)
```

Границы Ctags · строки 69–70

```
70 Обновляет a операцией -= с b
```

<a id="sym-1795491"></a>

## Eigen::internal::sub_assign_op::assignPacket

Source/ThirdParty/Eigen/Eigen/src/Core/functors/AssignmentFunctors.h, строка 73 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::sub_assign_op::assignPacket(DstScalar * a,const Packet & b) const
```

AST · строки 73–74

```
74 Вызывает internal::pstoret<DstScalar,Packet,Alignment>(a,internal::psub(internal::ploadt<Packet,Alignment>(a),b))
```

<a id="sym-1795492"></a>

## Eigen::internal::mul_assign_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/AssignmentFunctors.h, строка 91 · function

```
Eigen::internal::mul_assign_op::EIGEN_EMPTY_STRUCT_CTOR(mul_assign_op)
```

Границы Ctags · строки 91–92

```
92 Обновляет a операцией *= с b
```

<a id="sym-1795493"></a>

## Eigen::internal::mul_assign_op::assignPacket

Source/ThirdParty/Eigen/Eigen/src/Core/functors/AssignmentFunctors.h, строка 95 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::mul_assign_op::assignPacket(DstScalar * a,const Packet & b) const
```

AST · строки 95–96

```
96 Вызывает internal::pstoret<DstScalar,Packet,Alignment>(a,internal::pmul(internal::ploadt<Packet,Alignment>(a),b))
```

<a id="sym-1795494"></a>

## Eigen::internal::div_assign_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/AssignmentFunctors.h, строка 112 · function

```
Eigen::internal::div_assign_op::EIGEN_EMPTY_STRUCT_CTOR(div_assign_op)
```

Границы Ctags · строки 112–113

```
113 Обновляет a операцией /= с b
```

<a id="sym-1795495"></a>

## Eigen::internal::div_assign_op::assignPacket

Source/ThirdParty/Eigen/Eigen/src/Core/functors/AssignmentFunctors.h, строка 116 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::div_assign_op::assignPacket(DstScalar * a,const Packet & b) const
```

AST · строки 116–117

```
117 Вызывает internal::pstoret<DstScalar,Packet,Alignment>(a,internal::pdiv(internal::ploadt<Packet,Alignment>(a),b))
```

<a id="sym-1795496"></a>

## Eigen::internal::swap_assign_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/AssignmentFunctors.h, строка 144 · function

```
Eigen::internal::swap_assign_op::EIGEN_EMPTY_STRUCT_CTOR(swap_assign_op)
```

Границы Ctags · строки 144–154

```
147 Ветка препроцессора — #ifdef EIGEN_GPUCC
149   Объявляет — Scalar t=b;
149   Записывает в const_cast<Scalar&>(b) значение a
149   Записывает в a значение t
150   Ветка препроцессора — #else
151     Объявляет — using std::swap;
152     Вызывает swap(a,const_cast<Scalar&>(b))
```

<a id="sym-1795497"></a>

## Eigen::internal::scalar_sum_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 36 · function

```
Eigen::internal::scalar_sum_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_sum_op)
```

Границы Ctags · строки 36–42

```
42 Возвращает a + b
```

<a id="sym-1795498"></a>

## Eigen::internal::scalar_sum_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 44 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_sum_op::packetOp(const Packet & a,const Packet & b) const
```

Возвращает результат internal::padd с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–45

```
45 Возвращает internal::padd(a,b)
```

<a id="sym-1795499"></a>

## Eigen::internal::scalar_sum_op::predux

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 47 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE result_type Eigen::internal::scalar_sum_op::predux(const Packet & a) const
```

Возвращает результат internal::predux с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–48

```
48 Возвращает internal::predux(a)
```

<a id="sym-1795500"></a>

## Eigen::internal::scalar_sum_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 61 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::internal::scalar_sum_op::operator () (const bool & a,const bool & b) const
```

AST · строки 61–61

```
61 Возвращает a || b
```

<a id="sym-1795501"></a>

## Eigen::internal::scalar_product_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 74 · function

```
Eigen::internal::scalar_product_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_product_op)
```

Границы Ctags · строки 74–80

```
80 Возвращает a * b
```

<a id="sym-1795502"></a>

## Eigen::internal::scalar_product_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 82 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_product_op::packetOp(const Packet & a,const Packet & b) const
```

Возвращает результат internal::pmul с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–83

```
83 Возвращает internal::pmul(a,b)
```

<a id="sym-1795503"></a>

## Eigen::internal::scalar_product_op::predux

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 85 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE result_type Eigen::internal::scalar_product_op::predux(const Packet & a) const
```

Возвращает результат internal::predux_mul с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–86

```
86 Возвращает internal::predux_mul(a)
```

<a id="sym-1795504"></a>

## Eigen::internal::scalar_product_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 98 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE bool Eigen::internal::scalar_product_op::operator () (const bool & a,const bool & b) const
```

AST · строки 98–98

```
98 Возвращает a && b
```

<a id="sym-1795505"></a>

## Eigen::internal::scalar_conj_product_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 116 · function

```
Eigen::internal::scalar_conj_product_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_conj_product_op)
```

Границы Ctags · строки 116–118

```
118 Возвращает conj_helper<LhsScalar,RhsScalar,Conj,false>().pmul(a,b)
```

<a id="sym-1795506"></a>

## Eigen::internal::scalar_conj_product_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 121 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_conj_product_op::packetOp(const Packet & a,const Packet & b) const
```

AST · строки 121–122

```
122 Возвращает conj_helper<Packet,Packet,Conj,false>().pmul(a,b)
```

<a id="sym-1795507"></a>

## Eigen::internal::scalar_min_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 141 · function

```
Eigen::internal::scalar_min_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_min_op)
```

Границы Ctags · строки 141–144

```
143 Возвращает internal::pmin<NaNPropagation>(a, b)
```

<a id="sym-1795508"></a>

## Eigen::internal::scalar_min_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 146 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_min_op::packetOp(const Packet & a,const Packet & b) const
```

AST · строки 146–149

```
148 Возвращает internal::pmin<NaNPropagation>(a,b)
```

<a id="sym-1795509"></a>

## Eigen::internal::scalar_min_op::predux

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 151 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE result_type Eigen::internal::scalar_min_op::predux(const Packet & a) const
```

AST · строки 151–154

```
153 Возвращает internal::predux_min<NaNPropagation>(a)
```

<a id="sym-1795510"></a>

## Eigen::internal::scalar_max_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 174 · function

```
Eigen::internal::scalar_max_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_max_op)
```

Границы Ctags · строки 174–177

```
176 Возвращает internal::pmax<NaNPropagation>(a,b)
```

<a id="sym-1795511"></a>

## Eigen::internal::scalar_max_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 179 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_max_op::packetOp(const Packet & a,const Packet & b) const
```

AST · строки 179–182

```
181 Возвращает internal::pmax<NaNPropagation>(a,b)
```

<a id="sym-1795512"></a>

## Eigen::internal::scalar_max_op::predux

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 184 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE result_type Eigen::internal::scalar_max_op::predux(const Packet & a) const
```

AST · строки 184–187

```
186 Возвращает internal::predux_max<NaNPropagation>(a)
```

<a id="sym-1795513"></a>

## Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 222 · function

```
Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_cmp_op)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

Границы Ctags · строки 222–223

```
223 Возвращает a==b
```

<a id="sym-1795514"></a>

## Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 229 · function

```
Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_cmp_op)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

Границы Ctags · строки 229–230

```
230 Возвращает a<b
```

<a id="sym-1795515"></a>

## Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 236 · function

```
Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_cmp_op)
```

Результат определяет оператор <= для левого операнда a и правого операнда b.

Границы Ctags · строки 236–237

```
237 Возвращает a<=b
```

<a id="sym-1795516"></a>

## Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 243 · function

```
Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_cmp_op)
```

Результат определяет оператор > для левого операнда a и правого операнда b.

Границы Ctags · строки 243–244

```
244 Возвращает a>b
```

<a id="sym-1795517"></a>

## Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 250 · function

```
Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_cmp_op)
```

Результат определяет оператор >= для левого операнда a и правого операнда b.

Границы Ctags · строки 250–251

```
251 Возвращает a>=b
```

<a id="sym-1795518"></a>

## Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 257 · function

```
Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_cmp_op)
```

Границы Ctags · строки 257–258

```
258 Возвращает !(a<=b || b<=a)
```

<a id="sym-1795519"></a>

## Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 264 · function

```
Eigen::internal::scalar_cmp_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_cmp_op)
```

Результат определяет оператор != для левого операнда a и правого операнда b.

Границы Ctags · строки 264–265

```
265 Возвращает a!=b
```

<a id="sym-1795520"></a>

## Eigen::internal::scalar_hypot_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 276 · function

```
Eigen::internal::scalar_hypot_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_hypot_op)
```

Возвращает результат internal::positive_real_hypot с аргументами x,y. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 276–286

```
285 Возвращает internal::positive_real_hypot(x,y)
```

<a id="sym-1795521"></a>

## Eigen::internal::scalar_pow_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 308 · function

```
Eigen::internal::scalar_pow_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_pow_op)
```

Возвращает результат numext::pow с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 308–318

```
318 Возвращает numext::pow(a, b)
```

<a id="sym-1795522"></a>

## Eigen::internal::scalar_pow_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 321 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_pow_op::packetOp(const Packet & a,const Packet & b) const
```

Возвращает результат generic_pow с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает generic_pow(a,b)
```

<a id="sym-1795523"></a>

## Eigen::internal::scalar_difference_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 353 · function

```
Eigen::internal::scalar_difference_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_difference_op)
```

Границы Ctags · строки 353–359

```
359 Возвращает a - b
```

<a id="sym-1795524"></a>

## Eigen::internal::scalar_difference_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 361 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_difference_op::packetOp(const Packet & a,const Packet & b) const
```

Возвращает результат internal::psub с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–362

```
362 Возвращает internal::psub(a,b)
```

<a id="sym-1795525"></a>

## Eigen::internal::scalar_quotient_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 382 · function

```
Eigen::internal::scalar_quotient_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_quotient_op)
```

Границы Ctags · строки 382–388

```
388 Возвращает a / b
```

<a id="sym-1795526"></a>

## Eigen::internal::scalar_quotient_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 390 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_quotient_op::packetOp(const Packet & a,const Packet & b) const
```

Возвращает результат internal::pdiv с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–391

```
391 Возвращает internal::pdiv(a,b)
```

<a id="sym-1795527"></a>

## Eigen::internal::scalar_boolean_and_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 410 · function

```
Eigen::internal::scalar_boolean_and_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_boolean_and_op)
```

Границы Ctags · строки 410–411

```
411 Возвращает a && b
```

<a id="sym-1795528"></a>

## Eigen::internal::scalar_boolean_and_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 413 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_boolean_and_op::packetOp(const Packet & a,const Packet & b) const
```

Возвращает результат internal::pand с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–414

```
414 Возвращает internal::pand(a,b)
```

<a id="sym-1795529"></a>

## Eigen::internal::scalar_boolean_or_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 429 · function

```
Eigen::internal::scalar_boolean_or_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_boolean_or_op)
```

Границы Ctags · строки 429–430

```
430 Возвращает a || b
```

<a id="sym-1795530"></a>

## Eigen::internal::scalar_boolean_or_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 432 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_boolean_or_op::packetOp(const Packet & a,const Packet & b) const
```

Возвращает результат internal::por с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–433

```
433 Возвращает internal::por(a,b)
```

<a id="sym-1795531"></a>

## Eigen::internal::scalar_boolean_xor_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 448 · function

```
Eigen::internal::scalar_boolean_xor_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_boolean_xor_op)
```

Границы Ctags · строки 448–449

```
449 Возвращает a ^ b
```

<a id="sym-1795532"></a>

## Eigen::internal::scalar_boolean_xor_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 451 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_boolean_xor_op::packetOp(const Packet & a,const Packet & b) const
```

Возвращает результат internal::pxor с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–452

```
452 Возвращает internal::pxor(a,b)
```

<a id="sym-1795533"></a>

## Eigen::internal::scalar_absolute_difference_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 471 · function

```
Eigen::internal::scalar_absolute_difference_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_absolute_difference_op)
```

Возвращает результат numext::absdiff с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 471–478

```
478 Возвращает numext::absdiff(a,b)
```

<a id="sym-1795534"></a>

## Eigen::internal::scalar_absolute_difference_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 480 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_absolute_difference_op::packetOp(const Packet & a,const Packet & b) const
```

Возвращает результат internal::pabsdiff с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–481

```
481 Возвращает internal::pabsdiff(a,b)
```

<a id="sym-1795535"></a>

## Eigen::internal::bind1st_op::bind1st_op

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 505 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::bind1st_op::bind1st_op(const first_argument_type & val)
```

Границы Ctags · строки 505–505

```
505 Пустое тело функции.
```

<a id="sym-1795536"></a>

## Eigen::internal::bind1st_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 507 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const result_type Eigen::internal::bind1st_op::operator () (const second_argument_type & b) const
```

AST · строки 507–507

```
507 Возвращает BinaryOp::operator()(m_value,b)
```

<a id="sym-1795537"></a>

## Eigen::internal::bind1st_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 510 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::bind1st_op::packetOp(const Packet & b) const
```

AST · строки 510–511

```
511 Возвращает BinaryOp::packetOp(internal::pset1<Packet>(m_value), b)
```

<a id="sym-1795538"></a>

## Eigen::internal::bind2nd_op::bind2nd_op

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 524 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::bind2nd_op::bind2nd_op(const second_argument_type & val)
```

Границы Ctags · строки 524–524

```
524 Пустое тело функции.
```

<a id="sym-1795539"></a>

## Eigen::internal::bind2nd_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 526 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const result_type Eigen::internal::bind2nd_op::operator () (const first_argument_type & a) const
```

AST · строки 526–526

```
526 Возвращает BinaryOp::operator()(a,m_value)
```

<a id="sym-1795540"></a>

## Eigen::internal::bind2nd_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/BinaryFunctors.h, строка 529 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::bind2nd_op::packetOp(const Packet & a) const
```

AST · строки 529–530

```
530 Возвращает BinaryOp::packetOp(a,internal::pset1<Packet>(m_value))
```

<a id="sym-1795541"></a>

## Eigen::internal::scalar_constant_op::scalar_constant_op

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 19 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::scalar_constant_op::scalar_constant_op(const scalar_constant_op & other)
```

Границы Ctags · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1795542"></a>

## Eigen::internal::scalar_constant_op::scalar_constant_op

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 20 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::scalar_constant_op::scalar_constant_op(const Scalar & other)
```

Границы Ctags · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1795543"></a>

## Eigen::internal::scalar_constant_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 21 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::internal::scalar_constant_op::operator () () const
```

AST · строки 21–21

```
21 Возвращает m_other
```

<a id="sym-1795544"></a>

## Eigen::internal::scalar_constant_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 23 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const PacketType Eigen::internal::scalar_constant_op::packetOp() const
```

AST · строки 23–23

```
23 Возвращает internal::pset1<PacketType>(m_other)
```

<a id="sym-1795545"></a>

## Eigen::internal::scalar_identity_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 32 · function

```
Eigen::internal::scalar_identity_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_identity_op)
```

Границы Ctags · строки 32–34

```
34 Возвращает row==col ? Scalar(1) : Scalar(0)
```

<a id="sym-1795546"></a>

## Eigen::internal::linspaced_op_impl::linspaced_op_impl

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 47 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::linspaced_op_impl::linspaced_op_impl(const Scalar & low,const Scalar & high,Index num_steps)
```

Границы Ctags · строки 47–50

```
50 Пустое тело функции.
```

<a id="sym-1795547"></a>

## Eigen::internal::linspaced_op_impl::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 53 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::internal::linspaced_op_impl::operator () (IndexType i) const
```

AST · строки 53–58

```
54 Если (m_flip)
55   Возвращает (i==0)? m_low : Scalar(m_high - RealScalar(m_size1-i)*m_step)
56 Иначе
57   Возвращает (i==m_size1)? m_high : Scalar(m_low + RealScalar(i)*m_step)
```

<a id="sym-1795548"></a>

## Eigen::internal::linspaced_op_impl::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 61 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::linspaced_op_impl::packetOp(IndexType i) const
```

AST · строки 61–81

```
65 Если (m_flip)
67   Объявляет — Packet pi = plset<Packet>(Scalar(i-m_size1));
68   Объявляет — Packet res = padd(pset1<Packet>(m_high), pmul(pset1<Packet>(m_step), pi));
69   Если (EIGEN_PREDICT_TRUE(i != 0))
69     Возвращает res
70   Объявляет — Packet mask = pcmp_lt(pset1<Packet>(0), plset<Packet>(0));
71   Возвращает pselect<Packet>(mask, res, pset1<Packet>(m_low))
73 Иначе
75   Объявляет — Packet pi = plset<Packet>(Scalar(i));
76   Объявляет — Packet res = padd(pset1<Packet>(m_low), pmul(pset1<Packet>(m_step), pi));
77   Если (EIGEN_PREDICT_TRUE(i != m_size1-unpacket_traits<Packet>::size+1))
77     Возвращает res
78   Объявляет — Packet mask = pcmp_lt(plset<Packet>(0), pset1<Packet>(unpacket_traits<Packet>::size-1));
79   Возвращает pselect<Packet>(mask, res, pset1<Packet>(m_high))
```

<a id="sym-1795549"></a>

## Eigen::internal::linspaced_op_impl::linspaced_op_impl

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 93 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::linspaced_op_impl::linspaced_op_impl(const Scalar & low,const Scalar & high,Index num_steps)
```

Границы Ctags · строки 93–98

```
98 Пустое тело функции.
```

<a id="sym-1795550"></a>

## Eigen::internal::linspaced_op_impl::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 102 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::internal::linspaced_op_impl::operator () (IndexType i) const
```

AST · строки 102–106

```
104 Если (m_use_divisor)
104   Возвращает m_low + convert_index<Scalar>(i)/m_divisor
105 Иначе
105   Возвращает m_low + convert_index<Scalar>(i)*m_multiplier
```

<a id="sym-1795551"></a>

## Eigen::internal::linspaced_op::linspaced_op

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 132 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::linspaced_op::linspaced_op(const Scalar & low,const Scalar & high,Index num_steps)
```

Границы Ctags · строки 132–134

```
134 Пустое тело функции.
```

<a id="sym-1795552"></a>

## Eigen::internal::linspaced_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 137 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::internal::linspaced_op::operator () (IndexType i) const
```

Возвращает результат impl с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает impl(i)
```

<a id="sym-1795553"></a>

## Eigen::internal::linspaced_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/NullaryFunctors.h, строка 140 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::linspaced_op::packetOp(IndexType i) const
```

AST · строки 140–140

```
140 Возвращает impl.template packetOp<Packet>(i)
```

<a id="sym-1795554"></a>

## Eigen::numext::equal_to::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/functors/StlFunctors.h, строка 21 · function

```
EIGEN_DEVICE_FUNC bool Eigen::numext::equal_to::operator ()(const T & lhs,const T & rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 21–23

```
22 Возвращает lhs == rhs
```

<a id="sym-1795555"></a>

## Eigen::numext::not_equal_to::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/functors/StlFunctors.h, строка 29 · function

```
EIGEN_DEVICE_FUNC bool Eigen::numext::not_equal_to::operator ()(const T & lhs,const T & rhs) const
```

Результат определяет оператор != для левого операнда lhs и правого операнда rhs.

AST · строки 29–31

```
30 Возвращает lhs != rhs
```

<a id="sym-1795556"></a>

## Eigen::internal::scalar_opposite_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 23 · function

```
Eigen::internal::scalar_opposite_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_opposite_op)
```

Границы Ctags · строки 23–24

```
24 Возвращает -a
```

<a id="sym-1795557"></a>

## Eigen::internal::scalar_opposite_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 26 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_opposite_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pnegate с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–27

```
27 Возвращает internal::pnegate(a)
```

<a id="sym-1795558"></a>

## Eigen::internal::scalar_abs_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 44 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const result_type Eigen::internal::scalar_abs_op::operator () (const Scalar & a) const
```

Возвращает результат numext::abs с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает numext::abs(a)
```

<a id="sym-1795559"></a>

## Eigen::internal::scalar_abs_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 46 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_abs_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pabs с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–47

```
47 Возвращает internal::pabs(a)
```

<a id="sym-1795560"></a>

## Eigen::internal::abs_knowing_score::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 76 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const result_type Eigen::internal::abs_knowing_score::operator () (const Scalar & a,const Score &) const
```

Возвращает результат numext::abs с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает numext::abs(a)
```

<a id="sym-1795561"></a>

## Eigen::internal::abs_knowing_score::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 83 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const result_type Eigen::internal::abs_knowing_score::operator () (const Scal &,const result_type & a) const
```

AST · строки 83–83

```
83 Возвращает a
```

<a id="sym-1795562"></a>

## Eigen::internal::scalar_abs2_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 95 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const result_type Eigen::internal::scalar_abs2_op::operator () (const Scalar & a) const
```

Возвращает результат numext::abs2 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает numext::abs2(a)
```

<a id="sym-1795563"></a>

## Eigen::internal::scalar_abs2_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 97 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_abs2_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pmul с аргументами a,a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–98

```
98 Возвращает internal::pmul(a,a)
```

<a id="sym-1795564"></a>

## Eigen::internal::scalar_conjugate_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 110 · function

```
Eigen::internal::scalar_conjugate_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_conjugate_op)
```

Возвращает результат numext::conj с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–112

```
112 Возвращает numext::conj(a)
```

<a id="sym-1795565"></a>

## Eigen::internal::scalar_conjugate_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 114 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_conjugate_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pconj с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает internal::pconj(a)
```

<a id="sym-1795566"></a>

## Eigen::internal::scalar_arg_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 141 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const result_type Eigen::internal::scalar_arg_op::operator () (const Scalar & a) const
```

Возвращает результат numext::arg с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает numext::arg(a)
```

<a id="sym-1795567"></a>

## Eigen::internal::scalar_arg_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 143 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_arg_op::packetOp(const Packet & a) const
```

Возвращает результат internal::parg с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–144

```
144 Возвращает internal::parg(a)
```

<a id="sym-1795568"></a>

## Eigen::internal::scalar_cast_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 163 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const NewType Eigen::internal::scalar_cast_op::operator () (const Scalar & a) const
```

AST · строки 163–163

```
163 Возвращает cast<Scalar, NewType>(a)
```

<a id="sym-1795569"></a>

## Eigen::internal::scalar_shift_right_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 176 · function

```
Eigen::internal::scalar_shift_right_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_shift_right_op)
```

Границы Ctags · строки 176–179

```
179 Возвращает a >> N
```

<a id="sym-1795570"></a>

## Eigen::internal::scalar_shift_right_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 181 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_shift_right_op::packetOp(const Packet & a) const
```

AST · строки 181–182

```
182 Возвращает internal::parithmetic_shift_right<N>(a)
```

<a id="sym-1795571"></a>

## Eigen::internal::scalar_shift_left_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 195 · function

```
Eigen::internal::scalar_shift_left_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_shift_left_op)
```

Границы Ctags · строки 195–198

```
198 Возвращает a << N
```

<a id="sym-1795572"></a>

## Eigen::internal::scalar_shift_left_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 200 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Packet Eigen::internal::scalar_shift_left_op::packetOp(const Packet & a) const
```

AST · строки 200–201

```
201 Возвращает internal::plogical_shift_left<N>(a)
```

<a id="sym-1795573"></a>

## Eigen::internal::scalar_real_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 217 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE result_type Eigen::internal::scalar_real_op::operator () (const Scalar & a) const
```

Возвращает результат numext::real с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает numext::real(a)
```

<a id="sym-1795574"></a>

## Eigen::internal::scalar_imag_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 233 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE result_type Eigen::internal::scalar_imag_op::operator () (const Scalar & a) const
```

Возвращает результат numext::imag с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает numext::imag(a)
```

<a id="sym-1795575"></a>

## Eigen::internal::scalar_real_ref_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 249 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE result_type & Eigen::internal::scalar_real_ref_op::operator () (const Scalar & a) const
```

Границы Ctags · строки 249–249

```
249 Возвращает numext::real_ref(*const_cast<Scalar*>(&a))
```

<a id="sym-1795576"></a>

## Eigen::internal::scalar_imag_ref_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 265 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE result_type & Eigen::internal::scalar_imag_ref_op::operator () (const Scalar & a) const
```

Границы Ctags · строки 265–265

```
265 Возвращает numext::imag_ref(*const_cast<Scalar*>(&a))
```

<a id="sym-1795577"></a>

## Eigen::internal::scalar_exp_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 278 · function

```
Eigen::internal::scalar_exp_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_exp_op)
```

Возвращает результат numext::exp с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 278–279

```
279 Возвращает numext::exp(a)
```

<a id="sym-1795578"></a>

## Eigen::internal::scalar_exp_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 281 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_exp_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pexp с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает internal::pexp(a)
```

<a id="sym-1795579"></a>

## Eigen::internal::scalar_expm1_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 318 · function

```
Eigen::internal::scalar_expm1_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_expm1_op)
```

Возвращает результат numext::expm1 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 318–319

```
319 Возвращает numext::expm1(a)
```

<a id="sym-1795580"></a>

## Eigen::internal::scalar_expm1_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 321 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_expm1_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pexpm1 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает internal::pexpm1(a)
```

<a id="sym-1795581"></a>

## Eigen::internal::scalar_log_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 338 · function

```
Eigen::internal::scalar_log_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_log_op)
```

Возвращает результат numext::log с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 338–339

```
339 Возвращает numext::log(a)
```

<a id="sym-1795582"></a>

## Eigen::internal::scalar_log_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 341 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_log_op::packetOp(const Packet & a) const
```

Возвращает результат internal::plog с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–341

```
341 Возвращает internal::plog(a)
```

<a id="sym-1795583"></a>

## Eigen::internal::scalar_log1p_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 369 · function

```
Eigen::internal::scalar_log1p_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_log1p_op)
```

Возвращает результат numext::log1p с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 369–370

```
370 Возвращает numext::log1p(a)
```

<a id="sym-1795584"></a>

## Eigen::internal::scalar_log1p_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 372 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_log1p_op::packetOp(const Packet & a) const
```

Возвращает результат internal::plog1p с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает internal::plog1p(a)
```

<a id="sym-1795585"></a>

## Eigen::internal::scalar_log10_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 389 · function

```
Eigen::internal::scalar_log10_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_log10_op)
```

Границы Ctags с фрагментами · строки 389–390

```
390 Вызывает EIGEN_USING_STD(log10)
390 Возвращает log10(a)
```

<a id="sym-1795586"></a>

## Eigen::internal::scalar_log10_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 392 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_log10_op::packetOp(const Packet & a) const
```

Возвращает результат internal::plog10 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–392

```
392 Возвращает internal::plog10(a)
```

<a id="sym-1795587"></a>

## Eigen::internal::scalar_log2_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 405 · function

```
Eigen::internal::scalar_log2_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_log2_op)
```

Границы Ctags · строки 405–406

```
406 Возвращает Scalar(EIGEN_LOG2E) * numext::log(a)
```

<a id="sym-1795588"></a>

## Eigen::internal::scalar_log2_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 408 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_log2_op::packetOp(const Packet & a) const
```

Возвращает результат internal::plog2 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–408

```
408 Возвращает internal::plog2(a)
```

<a id="sym-1795589"></a>

## Eigen::internal::scalar_sqrt_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 419 · function

```
Eigen::internal::scalar_sqrt_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_sqrt_op)
```

Возвращает результат numext::sqrt с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 419–420

```
420 Возвращает numext::sqrt(a)
```

<a id="sym-1795590"></a>

## Eigen::internal::scalar_sqrt_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 422 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_sqrt_op::packetOp(const Packet & a) const
```

Возвращает результат internal::psqrt с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает internal::psqrt(a)
```

<a id="sym-1795591"></a>

## Eigen::internal::scalar_sqrt_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 443 · function

```
Eigen::internal::scalar_sqrt_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_sqrt_op)
```

Границы Ctags · строки 443–444

```
444 Возвращает a
```

<a id="sym-1795592"></a>

## Eigen::internal::scalar_sqrt_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 446 · function

```
EIGEN_DEPRECATED EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_sqrt_op::packetOp(const Packet & a) const
```

AST · строки 446–446

```
446 Возвращает a
```

<a id="sym-1795593"></a>

## Eigen::internal::scalar_rsqrt_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 458 · function

```
Eigen::internal::scalar_rsqrt_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_rsqrt_op)
```

Возвращает результат numext::rsqrt с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 458–459

```
459 Возвращает numext::rsqrt(a)
```

<a id="sym-1795594"></a>

## Eigen::internal::scalar_rsqrt_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 461 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_rsqrt_op::packetOp(const Packet & a) const
```

Возвращает результат internal::prsqrt с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–461

```
461 Возвращает internal::prsqrt(a)
```

<a id="sym-1795595"></a>

## Eigen::internal::scalar_cos_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 477 · function

```
Eigen::internal::scalar_cos_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_cos_op)
```

Возвращает результат numext::cos с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 477–478

```
478 Возвращает numext::cos(a)
```

<a id="sym-1795596"></a>

## Eigen::internal::scalar_cos_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 480 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_cos_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pcos с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–480

```
480 Возвращает internal::pcos(a)
```

<a id="sym-1795597"></a>

## Eigen::internal::scalar_sin_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 496 · function

```
Eigen::internal::scalar_sin_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_sin_op)
```

Возвращает результат numext::sin с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 496–497

```
497 Возвращает numext::sin(a)
```

<a id="sym-1795598"></a>

## Eigen::internal::scalar_sin_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 499 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_sin_op::packetOp(const Packet & a) const
```

Возвращает результат internal::psin с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–499

```
499 Возвращает internal::psin(a)
```

<a id="sym-1795599"></a>

## Eigen::internal::scalar_tan_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 516 · function

```
Eigen::internal::scalar_tan_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_tan_op)
```

Возвращает результат numext::tan с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 516–517

```
517 Возвращает numext::tan(a)
```

<a id="sym-1795600"></a>

## Eigen::internal::scalar_tan_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 519 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_tan_op::packetOp(const Packet & a) const
```

Возвращает результат internal::ptan с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–519

```
519 Возвращает internal::ptan(a)
```

<a id="sym-1795601"></a>

## Eigen::internal::scalar_acos_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 535 · function

```
Eigen::internal::scalar_acos_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_acos_op)
```

Возвращает результат numext::acos с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 535–536

```
536 Возвращает numext::acos(a)
```

<a id="sym-1795602"></a>

## Eigen::internal::scalar_acos_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 538 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_acos_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pacos с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–538

```
538 Возвращает internal::pacos(a)
```

<a id="sym-1795603"></a>

## Eigen::internal::scalar_asin_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 554 · function

```
Eigen::internal::scalar_asin_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_asin_op)
```

Возвращает результат numext::asin с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 554–555

```
555 Возвращает numext::asin(a)
```

<a id="sym-1795604"></a>

## Eigen::internal::scalar_asin_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 557 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_asin_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pasin с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–557

```
557 Возвращает internal::pasin(a)
```

<a id="sym-1795605"></a>

## Eigen::internal::scalar_atan_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 574 · function

```
Eigen::internal::scalar_atan_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_atan_op)
```

Возвращает результат numext::atan с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 574–575

```
575 Возвращает numext::atan(a)
```

<a id="sym-1795606"></a>

## Eigen::internal::scalar_atan_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 577 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_atan_op::packetOp(const Packet & a) const
```

Возвращает результат internal::patan с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–577

```
577 Возвращает internal::patan(a)
```

<a id="sym-1795607"></a>

## Eigen::internal::scalar_tanh_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 594 · function

```
Eigen::internal::scalar_tanh_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_tanh_op)
```

Возвращает результат numext::tanh с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 594–595

```
595 Возвращает numext::tanh(a)
```

<a id="sym-1795608"></a>

## Eigen::internal::scalar_tanh_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 597 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_tanh_op::packetOp(const Packet & x) const
```

Возвращает результат ptanh с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–597

```
597 Возвращает ptanh(x)
```

<a id="sym-1795609"></a>

## Eigen::internal::scalar_atanh_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 632 · function

```
Eigen::internal::scalar_atanh_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_atanh_op)
```

Возвращает результат numext::atanh с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 632–633

```
633 Возвращает numext::atanh(a)
```

<a id="sym-1795610"></a>

## Eigen::internal::scalar_sinh_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 647 · function

```
Eigen::internal::scalar_sinh_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_sinh_op)
```

Возвращает результат numext::sinh с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 647–648

```
648 Возвращает numext::sinh(a)
```

<a id="sym-1795611"></a>

## Eigen::internal::scalar_sinh_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 650 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_sinh_op::packetOp(const Packet & a) const
```

Возвращает результат internal::psinh с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–650

```
650 Возвращает internal::psinh(a)
```

<a id="sym-1795612"></a>

## Eigen::internal::scalar_asinh_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 668 · function

```
Eigen::internal::scalar_asinh_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_asinh_op)
```

Возвращает результат numext::asinh с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 668–669

```
669 Возвращает numext::asinh(a)
```

<a id="sym-1795613"></a>

## Eigen::internal::scalar_cosh_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 683 · function

```
Eigen::internal::scalar_cosh_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_cosh_op)
```

Возвращает результат numext::cosh с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 683–684

```
684 Возвращает numext::cosh(a)
```

<a id="sym-1795614"></a>

## Eigen::internal::scalar_cosh_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 686 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_cosh_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pcosh с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–686

```
686 Возвращает internal::pcosh(a)
```

<a id="sym-1795615"></a>

## Eigen::internal::scalar_acosh_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 704 · function

```
Eigen::internal::scalar_acosh_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_acosh_op)
```

Возвращает результат numext::acosh с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 704–705

```
705 Возвращает numext::acosh(a)
```

<a id="sym-1795616"></a>

## Eigen::internal::scalar_inverse_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 720 · function

```
Eigen::internal::scalar_inverse_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_inverse_op)
```

Границы Ctags · строки 720–721

```
721 Возвращает Scalar(1)/a
```

<a id="sym-1795617"></a>

## Eigen::internal::scalar_inverse_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 723 · function

```
EIGEN_DEVICE_FUNC const Packet Eigen::internal::scalar_inverse_op::packetOp(const Packet & a) const
```

AST · строки 723–724

```
724 Возвращает internal::pdiv(pset1<Packet>(Scalar(1)),a)
```

<a id="sym-1795618"></a>

## Eigen::internal::scalar_square_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 740 · function

```
Eigen::internal::scalar_square_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_square_op)
```

Границы Ctags · строки 740–741

```
741 Возвращает a*a
```

<a id="sym-1795619"></a>

## Eigen::internal::scalar_square_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 743 · function

```
EIGEN_DEVICE_FUNC const Packet Eigen::internal::scalar_square_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pmul с аргументами a,a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–744

```
744 Возвращает internal::pmul(a,a)
```

<a id="sym-1795620"></a>

## Eigen::internal::scalar_square_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 753 · function

```
Eigen::internal::scalar_square_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_square_op)
```

Границы Ctags · строки 753–754

```
754 Возвращает a
```

<a id="sym-1795621"></a>

## Eigen::internal::scalar_square_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 756 · function

```
EIGEN_DEPRECATED EIGEN_DEVICE_FUNC const Packet Eigen::internal::scalar_square_op::packetOp(const Packet & a) const
```

AST · строки 756–757

```
757 Возвращает a
```

<a id="sym-1795622"></a>

## Eigen::internal::scalar_cube_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 769 · function

```
Eigen::internal::scalar_cube_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_cube_op)
```

Границы Ctags · строки 769–770

```
770 Возвращает a*a*a
```

<a id="sym-1795623"></a>

## Eigen::internal::scalar_cube_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 772 · function

```
EIGEN_DEVICE_FUNC const Packet Eigen::internal::scalar_cube_op::packetOp(const Packet & a) const
```

AST · строки 772–773

```
773 Возвращает internal::pmul(a,pmul(a,a))
```

<a id="sym-1795624"></a>

## Eigen::internal::scalar_cube_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 782 · function

```
Eigen::internal::scalar_cube_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_cube_op)
```

Границы Ctags · строки 782–783

```
783 Возвращает a
```

<a id="sym-1795625"></a>

## Eigen::internal::scalar_cube_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 785 · function

```
EIGEN_DEPRECATED EIGEN_DEVICE_FUNC const Packet Eigen::internal::scalar_cube_op::packetOp(const Packet & a) const
```

AST · строки 785–786

```
786 Возвращает a
```

<a id="sym-1795626"></a>

## Eigen::internal::scalar_round_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 797 · function

```
Eigen::internal::scalar_round_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_round_op)
```

Возвращает результат numext::round с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 797–798

```
798 Возвращает numext::round(a)
```

<a id="sym-1795627"></a>

## Eigen::internal::scalar_round_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 800 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_round_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pround с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–800

```
800 Возвращает internal::pround(a)
```

<a id="sym-1795628"></a>

## Eigen::internal::scalar_floor_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 816 · function

```
Eigen::internal::scalar_floor_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_floor_op)
```

Возвращает результат numext::floor с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 816–817

```
817 Возвращает numext::floor(a)
```

<a id="sym-1795629"></a>

## Eigen::internal::scalar_floor_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 819 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_floor_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pfloor с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–819

```
819 Возвращает internal::pfloor(a)
```

<a id="sym-1795630"></a>

## Eigen::internal::scalar_rint_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 835 · function

```
Eigen::internal::scalar_rint_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_rint_op)
```

Возвращает результат numext::rint с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 835–836

```
836 Возвращает numext::rint(a)
```

<a id="sym-1795631"></a>

## Eigen::internal::scalar_rint_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 838 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_rint_op::packetOp(const Packet & a) const
```

Возвращает результат internal::print с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–838

```
838 Возвращает internal::print(a)
```

<a id="sym-1795632"></a>

## Eigen::internal::scalar_ceil_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 854 · function

```
Eigen::internal::scalar_ceil_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_ceil_op)
```

Возвращает результат numext::ceil с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 854–855

```
855 Возвращает numext::ceil(a)
```

<a id="sym-1795633"></a>

## Eigen::internal::scalar_ceil_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 857 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::scalar_ceil_op::packetOp(const Packet & a) const
```

Возвращает результат internal::pceil с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–857

```
857 Возвращает internal::pceil(a)
```

<a id="sym-1795634"></a>

## Eigen::internal::scalar_isnan_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 875 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE result_type Eigen::internal::scalar_isnan_op::operator () (const Scalar & a) const
```

AST · строки 875–881

```
876 Ветка препроцессора — #if defined(SYCL_DEVICE_ONLY)
877   Возвращает numext::isnan(a)
878   Ветка препроцессора — #else
879     Возвращает (numext::isnan)(a)
```

<a id="sym-1795635"></a>

## Eigen::internal::scalar_isinf_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 899 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE result_type Eigen::internal::scalar_isinf_op::operator () (const Scalar & a) const
```

AST · строки 899–905

```
900 Ветка препроцессора — #if defined(SYCL_DEVICE_ONLY)
901   Возвращает numext::isinf(a)
902   Ветка препроцессора — #else
903     Возвращает (numext::isinf)(a)
```

<a id="sym-1795636"></a>

## Eigen::internal::scalar_isfinite_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 923 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE result_type Eigen::internal::scalar_isfinite_op::operator () (const Scalar & a) const
```

AST · строки 923–929

```
924 Ветка препроцессора — #if defined(SYCL_DEVICE_ONLY)
925   Возвращает numext::isfinite(a)
926   Ветка препроцессора — #else
927     Возвращает (numext::isfinite)(a)
```

<a id="sym-1795637"></a>

## Eigen::internal::scalar_boolean_not_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 946 · function

```
Eigen::internal::scalar_boolean_not_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_boolean_not_op)
```

Возвращает результат применения оператора ! к a.

Границы Ctags · строки 946–947

```
947 Возвращает !a
```

<a id="sym-1795638"></a>

## Eigen::internal::scalar_sign_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 964 · function

```
Eigen::internal::scalar_sign_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_sign_op)
```

Границы Ctags · строки 964–968

```
967 Возвращает Scalar( (a>Scalar(0)) - (a<Scalar(0)) )
```

<a id="sym-1795639"></a>

## Eigen::internal::scalar_sign_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 976 · function

```
Eigen::internal::scalar_sign_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_sign_op)
```

Границы Ctags · строки 976–980

```
979 Возвращает (numext::isnan)(a) ? a : Scalar( (a>Scalar(0)) - (a<Scalar(0)) )
```

<a id="sym-1795640"></a>

## Eigen::internal::scalar_sign_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 988 · function

```
Eigen::internal::scalar_sign_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_sign_op)
```

Границы Ctags · строки 988–997

```
991 Операция — typedef typename NumTraits<Scalar>::Real real_type;
992 Объявляет — real_type aa = numext::abs(a);
993 Если (aa==real_type(0))
994   Возвращает Scalar(0)
995 Записывает в aa значение real_type(1)/aa
996 Возвращает Scalar(a.real()*aa, a.imag()*aa )
```

<a id="sym-1795641"></a>

## Eigen::internal::scalar_logistic_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 1019 · function

```
Eigen::internal::scalar_logistic_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_logistic_op)
```

Возвращает результат packetOp с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1019–1022

```
1021 Возвращает packetOp(x)
```

<a id="sym-1795642"></a>

## Eigen::internal::scalar_logistic_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 1025 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_logistic_op::packetOp(const Packet & x) const
```

AST · строки 1025–1028

```
1026 Объявляет — const Packet one = pset1<Packet>(T(1));
1027 Возвращает pdiv(one, padd(one, pexp(pnegate(x))))
```

<a id="sym-1795643"></a>

## Eigen::internal::scalar_logistic_op::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 1045 · function

```
Eigen::internal::scalar_logistic_op::EIGEN_EMPTY_STRUCT_CTOR(scalar_logistic_op)
```

Возвращает результат packetOp с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1045–1048

```
1047 Возвращает packetOp(x)
```

<a id="sym-1795644"></a>

## Eigen::internal::scalar_logistic_op::packetOp

Source/ThirdParty/Eigen/Eigen/src/Core/functors/UnaryFunctors.h, строка 1051 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::scalar_logistic_op::packetOp(const Packet & _x) const
```

AST · строки 1051–1104

```
1052 Объявляет — const Packet cutoff_lower = pset1<Packet>(-9.f);
1053 Объявляет — const Packet lt_mask = pcmp_lt<Packet>(_x, cutoff_lower);
1054 Объявляет — const bool any_small = predux_any(lt_mask);
1058 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_FMA
1059   Объявляет — const Packet cutoff_upper = pset1<Packet>(15.7243833541870117f);
1060   Ветка препроцессора — #else
1061     Объявляет — const Packet cutoff_upper = pset1<Packet>(15.6437711715698242f);
1063 Объявляет — const Packet x = pmin(_x, cutoff_upper);
1066 Объявляет — const Packet alpha_1 = pset1<Packet>(2.48287947061529e-01f);
1067 Объявляет — const Packet alpha_3 = pset1<Packet>(8.51377133304701e-03f);
1068 Объявляет — const Packet alpha_5 = pset1<Packet>(6.08574864600143e-05f);
1069 Объявляет — const Packet alpha_7 = pset1<Packet>(1.15627324459942e-07f);
1070 Объявляет — const Packet alpha_9 = pset1<Packet>(4.37031012579801e-11f);
1073 Объявляет — const Packet beta_0 = pset1<Packet>(9.93151921023180e-01f);
1074 Объявляет — const Packet beta_2 = pset1<Packet>(1.16817656904453e-01f);
1075 Объявляет — const Packet beta_4 = pset1<Packet>(1.70198817374094e-03f);
1076 Объявляет — const Packet beta_6 = pset1<Packet>(6.29106785017040e-06f);
1077 Объявляет — const Packet beta_8 = pset1<Packet>(5.76102136993427e-09f);
1078 Объявляет — const Packet beta_10 = pset1<Packet>(6.10247389755681e-13f);
1081 Объявляет — const Packet x2 = pmul(x, x);
1084 Объявляет — Packet p = pmadd(x2, alpha_9, alpha_7);
1085 Записывает в p значение pmadd(x2, p, alpha_5)
1086 Записывает в p значение pmadd(x2, p, alpha_3)
1087 Записывает в p значение pmadd(x2, p, alpha_1)
1088 Записывает в p значение pmul(x, p)
1091 Объявляет — Packet q = pmadd(x2, beta_10, beta_8);
1092 Записывает в q значение pmadd(x2, q, beta_6)
1093 Записывает в q значение pmadd(x2, q, beta_4)
1094 Записывает в q значение pmadd(x2, q, beta_2)
1095 Записывает в q значение pmadd(x2, q, beta_0)
1097 Объявляет — const Packet logistic = padd(pdiv(p, q), pset1<Packet>(0.5f));
1098 Если (EIGEN_PREDICT_FALSE(any_small))
1099   Объявляет — const Packet exponential = pexp(_x);
1100   Возвращает pselect(lt_mask, exponential, logistic)
1101 Иначе
1102   Возвращает logistic
```

<a id="sym-1795645"></a>

## Eigen::internal::manage_caching_sizes_helper

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 29 · function

```
std::ptrdiff_t Eigen::internal::manage_caching_sizes_helper(std::ptrdiff_t a,std::ptrdiff_t b)
```

AST · строки 29–32

```
31 Возвращает a<=0 ? b : a
```

<a id="sym-1795646"></a>

## Eigen::internal::CacheSizes::CacheSizes

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 72 · function

```
Eigen::internal::CacheSizes::CacheSizes()
```

AST · строки 72–78

```
72 Инициализирует — : m_l1(-1),m_l2(-1),m_l3(-1)
73 Объявляет — int l1CacheSize, l2CacheSize, l3CacheSize;
74 Вызывает queryCacheSizes(l1CacheSize, l2CacheSize, l3CacheSize)
75 Записывает в m_l1 значение manage_caching_sizes_helper(l1CacheSize, defaultL1CacheSize)
76 Записывает в m_l2 значение manage_caching_sizes_helper(l2CacheSize, defaultL2CacheSize)
77 Записывает в m_l3 значение manage_caching_sizes_helper(l3CacheSize, defaultL3CacheSize)
```

<a id="sym-1795647"></a>

## Eigen::internal::manage_caching_sizes

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 86 · function

```
void Eigen::internal::manage_caching_sizes(Action action,std::ptrdiff_t * l1,std::ptrdiff_t * l2,std::ptrdiff_t * l3)
```

AST · строки 86–109

```
88 Объявляет — static CacheSizes m_cacheSizes;
90 Если (action==SetAction)
93   Вызывает eigen_internal_assert(l1!=0 && l2!=0)
94   Записывает в m_cacheSizes.m_l1 значение *l1
95   Записывает в m_cacheSizes.m_l2 значение *l2
96   Записывает в m_cacheSizes.m_l3 значение *l3
98 Иначе
98   Если (action==GetAction)
100     Вызывает eigen_internal_assert(l1!=0 && l2!=0)
101     Записывает в *l1 значение m_cacheSizes.m_l1
102     Записывает в *l2 значение m_cacheSizes.m_l2
103     Записывает в *l3 значение m_cacheSizes.m_l3
105   Иначе
107     Вызывает eigen_internal_assert(false)
```

<a id="sym-1795648"></a>

## Eigen::internal::evaluateProductBlockingSizesHeuristic

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 124 · function

```
void Eigen::internal::evaluateProductBlockingSizesHeuristic(Index & k,Index & m,Index & n,Index num_threads=1)
```

AST · строки 124–302

```
126 Операция — typedef gebp_traits<LhsScalar,RhsScalar> Traits;
133 Объявляет — std::ptrdiff_t l1, l2, l3;
134 Вызывает manage_caching_sizes(GetAction, &l1, &l2, &l3)
135 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_AVX512
143   Обновляет l1 операцией *= с 4
146 Если (num_threads > 1)
147   Операция — typedef typename Traits::ResScalar ResScalar;
148   Операция — enum { kdiv = KcFactor * (Traits::mr * sizeof(LhsScalar) + Traits::nr * sizeof(RhsScalar)), ksub = Traits::mr * Traits::nr * sizeof(ResScalar), kr = 8, mr = Traits::mr, nr = Traits::nr }
160   Объявляет — const Index k_cache = numext::maxi<Index>(kr, (numext::mini<Index>)((l1-ksub)/kdiv, 320));
161   Если (k_cache < k)
162     Записывает в k значение k_cache - (k_cache % kr)
163     Вызывает eigen_internal_assert(k > 0)
166   Объявляет — const Index n_cache = (l2-l1) / (nr * sizeof(RhsScalar) * k);
167   Объявляет — const Index n_per_thread = numext::div_ceil(n, num_threads);
168   Если (n_cache <= n_per_thread)
170     Вызывает eigen_internal_assert(n_cache >= static_cast<Index>(nr))
171     Записывает в n значение n_cache - (n_cache % nr)
172     Вызывает eigen_internal_assert(n > 0)
173   Иначе
174     Записывает в n значение (numext::mini<Index>)(n, (n_per_thread + nr - 1) - ((n_per_thread + nr - 1) % nr))
177   Если (l3 > l2)
179     Объявляет — const Index m_cache = (l3-l2) / (sizeof(LhsScalar) * k * num_threads);
180     Объявляет — const Index m_per_thread = numext::div_ceil(m, num_threads);
181     Если (m_cache < m_per_thread && m_cache >= static_cast<Index>(mr))
182       Записывает в m значение m_cache - (m_cache % mr)
183       Вызывает eigen_internal_assert(m > 0)
184     Иначе
185       Записывает в m значение (numext::mini<Index>)(m, (m_per_thread + mr - 1) - ((m_per_thread + mr - 1) % mr))
189 Иначе
192   Ветка препроцессора — #ifdef EIGEN_DEBUG_SMALL_PRODUCT_BLOCKS
193     Записывает в l1 значение 9*1024
194     Записывает в l2 значение 32*1024
195     Записывает в l3 значение 512*1024
202   Если ((numext::maxi)(k,(numext::maxi)(m,n))<48)
203     Завершает вызов без значения
205   Операция — typedef typename Traits::ResScalar ResScalar;
206   Операция — enum { k_peeling = 8, k_div = KcFactor * (Traits::mr * sizeof(LhsScalar) + Traits::nr * sizeof(RhsScalar)), k_sub = Traits::mr * Traits::nr * sizeof(ResScalar) }
219   Объявляет — const Index max_kc = numext::maxi<Index>(((l1-k_sub)/k_div) & (~(k_peeling-1)),1);
220   Объявляет — const Index old_k = k;
221   Если (k>max_kc)
226     Записывает в k значение (k%max_kc)==0 ? max_kc : max_kc - k_peeling * ((max_kc-1-(k%max_kc))/(k_peeling*(k/max_kc+1)))
229     Вызывает eigen_internal_assert(((old_k/k) == (old_k/max_kc)) && "the number of sweeps has to remain the same")
238   Ветка препроцессора — #ifdef EIGEN_DEBUG_SMALL_PRODUCT_BLOCKS
239     Объявляет — const Index actual_l2 = l3;
240     Ветка препроцессора — #else
241       Объявляет — const Index actual_l2 = 1572864;
250   Объявляет — Index max_nc;
251   Объявляет — const Index lhs_bytes = m * k * sizeof(LhsScalar);
252   Объявляет — const Index remaining_l1 = l1- k_sub - lhs_bytes;
253   Если (remaining_l1 >= Index(Traits::nr*sizeof(RhsScalar))*k)
256     Записывает в max_nc значение remaining_l1 / (k*sizeof(RhsScalar))
258   Иначе
261     Записывает в max_nc значение (3*actual_l2)/(2*2*max_kc*sizeof(RhsScalar))
264   Объявляет — Index nc = numext::mini<Index>(actual_l2/(2*k*sizeof(RhsScalar)), max_nc) & (~(Traits::nr-1));
265   Если (n>nc)
271     Записывает в n значение (n%nc)==0 ? nc : (nc - Traits::nr * ((nc/*-1*/-(n%nc))/(Traits::nr*(n/nc+1))))
274   Иначе
274     Если (old_k==k)
279       Объявляет — Index problem_size = k*n*sizeof(LhsScalar);
280       Объявляет — Index actual_lm = actual_l2;
281       Объявляет — Index max_mc = m;
282       Если (problem_size<=1024)
286         Записывает в actual_lm значение l1
288       Иначе
288         Если (l3!=0 && problem_size<=32768)
292           Записывает в actual_lm значение l2
293           Записывает в max_mc значение (numext::mini<Index>)(576,max_mc)
295       Объявляет — Index mc = (numext::mini<Index>)(actual_lm/(3*k*sizeof(LhsScalar)), max_mc);
296       Если (mc > Traits::mr)
296         Обновляет mc операцией -= с mc % Traits::mr
297       Иначе
297         Если (mc==0)
297           Завершает вызов без значения
298       Записывает в m значение (m%mc)==0 ? mc : (mc - Traits::mr * ((mc/*-1*/-(m%mc))/(Traits::mr*(m/mc+1))))
```

<a id="sym-1795649"></a>

## Eigen::internal::useSpecificBlockingSizes

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 305 · function

```
bool Eigen::internal::useSpecificBlockingSizes(Index & k,Index & m,Index & n)
```

AST с фрагментами · строки 305–320

```
307 Ветка препроцессора — #ifdef EIGEN_TEST_SPECIFIC_BLOCKING_SIZES
308   Если (EIGEN_TEST_SPECIFIC_BLOCKING_SIZES)
309     Записывает в k значение numext::mini<Index>(k, EIGEN_TEST_SPECIFIC_BLOCKING_SIZE_K)
310     Записывает в m значение numext::mini<Index>(m, EIGEN_TEST_SPECIFIC_BLOCKING_SIZE_M)
311     Записывает в n значение numext::mini<Index>(n, EIGEN_TEST_SPECIFIC_BLOCKING_SIZE_N)
312     Возвращает true
314   Ветка препроцессора — #else
315     Вызывает EIGEN_UNUSED_VARIABLE(k)
316     Вызывает EIGEN_UNUSED_VARIABLE(m)
317     Вызывает EIGEN_UNUSED_VARIABLE(n)
319 Возвращает false
```

<a id="sym-1795650"></a>

## Eigen::internal::computeProductBlockingSizes

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 339 · function

```
void Eigen::internal::computeProductBlockingSizes(Index & k,Index & m,Index & n,Index num_threads=1)
```

AST · строки 339–344

```
341 Если (!useSpecificBlockingSizes(k, m, n))
342   Вызывает evaluateProductBlockingSizesHeuristic<LhsScalar, RhsScalar, KcFactor, Index>(k, m, n, num_threads)
```

<a id="sym-1795651"></a>

## Eigen::internal::computeProductBlockingSizes

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 347 · function

```
void Eigen::internal::computeProductBlockingSizes(Index & k,Index & m,Index & n,Index num_threads=1)
```

AST · строки 347–350

```
349 Вызывает computeProductBlockingSizes<LhsScalar,RhsScalar,1,Index>(k, m, n, num_threads)
```

<a id="sym-1795652"></a>

## Eigen::internal::QuadPacket::get

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 364 · function

```
const Packet & Eigen::internal::QuadPacket::get(const FixedInt<0> &) const
```

Границы Ctags · строки 364–364

```
364 Возвращает B_0
```

<a id="sym-1795653"></a>

## Eigen::internal::QuadPacket::get

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 365 · function

```
const Packet & Eigen::internal::QuadPacket::get(const FixedInt<1> &) const
```

Границы Ctags · строки 365–365

```
365 Возвращает B1
```

<a id="sym-1795654"></a>

## Eigen::internal::QuadPacket::get

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 366 · function

```
const Packet & Eigen::internal::QuadPacket::get(const FixedInt<2> &) const
```

Границы Ctags · строки 366–366

```
366 Возвращает B2
```

<a id="sym-1795655"></a>

## Eigen::internal::QuadPacket::get

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 367 · function

```
const Packet & Eigen::internal::QuadPacket::get(const FixedInt<3> &) const
```

Границы Ctags · строки 367–367

```
367 Возвращает B3
```

<a id="sym-1795656"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 425 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Lhs,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795657"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 426 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Rhs,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795658"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 427 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Res,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795659"></a>

## Eigen::internal::gebp_traits::initAcc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 468 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::initAcc(AccPacket & p)
```

AST · строки 468–471

```
470 Записывает в p значение pset1<ResPacket>(ResScalar(0))
```

<a id="sym-1795660"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 474 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,RhsPacketType & dest) const
```

AST · строки 474–477

```
476 Записывает в dest значение pset1<RhsPacketType>(*b)
```

<a id="sym-1795661"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 479 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,RhsPacketx4 & dest) const
```

Передаёт управление pbroadcast4 с аргументами b, dest.B_0, dest.B1, dest.B2, dest.B3. Сам вызов записан как отдельная инструкция.

AST · строки 479–482

```
481 Вызывает pbroadcast4(b, dest.B_0, dest.B1, dest.B2, dest.B3)
```

<a id="sym-1795662"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 485 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar * b,RhsPacketType & dest) const
```

Передаёт управление loadRhs с аргументами b, dest. Сам вызов записан как отдельная инструкция.

AST · строки 485–488

```
487 Вызывает loadRhs(b, dest)
```

<a id="sym-1795663"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 490 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar *,RhsPacketx4 &) const
```

AST · строки 490–492

```
491 Пустое тело функции.
```

<a id="sym-1795664"></a>

## Eigen::internal::gebp_traits::loadRhsQuad

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 494 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhsQuad(const RhsScalar * b,RhsPacket & dest) const
```

AST · строки 494–497

```
496 Записывает в dest значение ploadquad<RhsPacket>(b)
```

<a id="sym-1795665"></a>

## Eigen::internal::gebp_traits::loadLhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 500 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadLhs(const LhsScalar * a,LhsPacketType & dest) const
```

AST · строки 500–503

```
502 Записывает в dest значение pload<LhsPacketType>(a)
```

<a id="sym-1795666"></a>

## Eigen::internal::gebp_traits::loadLhsUnaligned

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 506 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadLhsUnaligned(const LhsScalar * a,LhsPacketType & dest) const
```

AST · строки 506–509

```
508 Записывает в dest значение ploadu<LhsPacketType>(a)
```

<a id="sym-1795667"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 512 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacketType & a,const RhsPacketType & b,AccPacketType & c,RhsPacketType & tmp,const LaneIdType &) const
```

AST · строки 512–525

```
514 Объявляет — conj_helper<LhsPacketType,RhsPacketType,ConjLhs,ConjRhs> cj;
519 Ветка препроцессора — #ifdef EIGEN_HAS_SINGLE_INSTRUCTION_MADD
520   Вызывает EIGEN_UNUSED_VARIABLE(tmp)
521   Записывает в c значение cj.pmadd(a,b,c)
522   Ветка препроцессора — #else
523     Записывает в tmp значение b
523     Записывает в tmp значение cj.pmul(a,tmp)
523     Записывает в c значение padd(c,tmp)
```

<a id="sym-1795668"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 528 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacketType & a,const RhsPacketx4 & b,AccPacketType & c,RhsPacket & tmp,const LaneIdType & lane) const
```

AST · строки 528–531

```
530 Вызывает madd(a, b.get(lane), c, tmp, lane)
```

<a id="sym-1795669"></a>

## Eigen::internal::gebp_traits::acc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 533 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::acc(const AccPacket & c,const ResPacket & alpha,ResPacket & r) const
```

AST · строки 533–536

```
535 Записывает в r значение pmadd(c,alpha,r)
```

<a id="sym-1795670"></a>

## Eigen::internal::gebp_traits::acc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 539 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::acc(const ResPacketHalf & c,const ResPacketHalf & alpha,ResPacketHalf & r) const
```

AST · строки 539–542

```
541 Записывает в r значение pmadd(c,alpha,r)
```

<a id="sym-1795671"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 554 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Lhs,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795672"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 555 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Rhs,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795673"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 556 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Res,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795674"></a>

## Eigen::internal::gebp_traits::initAcc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 588 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::initAcc(AccPacket & p)
```

AST · строки 588–591

```
590 Записывает в p значение pset1<ResPacket>(ResScalar(0))
```

<a id="sym-1795675"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 594 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,RhsPacketType & dest) const
```

AST · строки 594–597

```
596 Записывает в dest значение pset1<RhsPacketType>(*b)
```

<a id="sym-1795676"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 599 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,RhsPacketx4 & dest) const
```

Передаёт управление pbroadcast4 с аргументами b, dest.B_0, dest.B1, dest.B2, dest.B3. Сам вызов записан как отдельная инструкция.

AST · строки 599–602

```
601 Вызывает pbroadcast4(b, dest.B_0, dest.B1, dest.B2, dest.B3)
```

<a id="sym-1795677"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 605 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar * b,RhsPacketType & dest) const
```

Передаёт управление loadRhs с аргументами b, dest. Сам вызов записан как отдельная инструкция.

AST · строки 605–608

```
607 Вызывает loadRhs(b, dest)
```

<a id="sym-1795678"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 610 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar *,RhsPacketx4 &) const
```

AST · строки 610–611

```
611 Пустое тело функции.
```

<a id="sym-1795679"></a>

## Eigen::internal::gebp_traits::loadRhsQuad

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 613 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhsQuad(const RhsScalar * b,RhsPacket & dest) const
```

AST с фрагментами · строки 613–616

```
615 Фрагмент с неоднозначным синтаксисом — loadRhsQuad_impl(b,dest, typename conditional<RhsPacketSize==16,true_type,false_type>::type())
615 Операция — ;
```

<a id="sym-1795680"></a>

## Eigen::internal::gebp_traits::loadRhsQuad_impl

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 618 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhsQuad_impl(const RhsScalar * b,RhsPacket & dest,const true_type &) const
```

AST · строки 618–624

```
622 Объявляет — RhsScalar tmp[4] = {b[0],b[0],b[1],b[1]};
623 Записывает в dest значение ploadquad<RhsPacket>(tmp)
```

<a id="sym-1795681"></a>

## Eigen::internal::gebp_traits::loadRhsQuad_impl

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 626 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhsQuad_impl(const RhsScalar * b,RhsPacket & dest,const false_type &) const
```

AST · строки 626–630

```
628 Вызывает eigen_internal_assert(RhsPacketSize<=8)
629 Записывает в dest значение pset1<RhsPacket>(*b)
```

<a id="sym-1795682"></a>

## Eigen::internal::gebp_traits::loadLhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 632 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadLhs(const LhsScalar * a,LhsPacket & dest) const
```

AST · строки 632–635

```
634 Записывает в dest значение pload<LhsPacket>(a)
```

<a id="sym-1795683"></a>

## Eigen::internal::gebp_traits::loadLhsUnaligned

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 638 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadLhsUnaligned(const LhsScalar * a,LhsPacketType & dest) const
```

AST · строки 638–641

```
640 Записывает в dest значение ploadu<LhsPacketType>(a)
```

<a id="sym-1795684"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 644 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacketType & a,const RhsPacketType & b,AccPacketType & c,RhsPacketType & tmp,const LaneIdType &) const
```

AST с фрагментами · строки 644–647

```
646 Фрагмент с неоднозначным синтаксисом — madd_impl(a, b, c, tmp, typename conditional<Vectorizable,true_type,false_type>::type())
646 Операция — ;
```

<a id="sym-1795685"></a>

## Eigen::internal::gebp_traits::madd_impl

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 650 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd_impl(const LhsPacketType & a,const RhsPacketType & b,AccPacketType & c,RhsPacketType & tmp,const true_type &) const
```

AST · строки 650–658

```
652 Ветка препроцессора — #ifdef EIGEN_HAS_SINGLE_INSTRUCTION_MADD
653   Вызывает EIGEN_UNUSED_VARIABLE(tmp)
654   Записывает в c.v значение pmadd(a.v,b,c.v)
655   Ветка препроцессора — #else
656     Записывает в tmp значение b
656     Записывает в tmp значение pmul(a.v,tmp)
656     Записывает в c.v значение padd(c.v,tmp)
```

<a id="sym-1795686"></a>

## Eigen::internal::gebp_traits::madd_impl

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 660 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd_impl(const LhsScalar & a,const RhsScalar & b,ResScalar & c,RhsScalar &,const false_type &) const
```

AST · строки 660–663

```
662 Обновляет c операцией += с a * b
```

<a id="sym-1795687"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 666 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacketType & a,const RhsPacketx4 & b,AccPacketType & c,RhsPacket & tmp,const LaneIdType & lane) const
```

AST · строки 666–669

```
668 Вызывает madd(a, b.get(lane), c, tmp, lane)
```

<a id="sym-1795688"></a>

## Eigen::internal::gebp_traits::acc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 672 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::acc(const AccPacketType & c,const ResPacketType & alpha,ResPacketType & r) const
```

AST · строки 672–676

```
674 Объявляет — conj_helper<ResPacketType,ResPacketType,ConjLhs,false> cj;
675 Записывает в r значение cj.pmadd(c,alpha,r)
```

<a id="sym-1795689"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 689 · function

```
DoublePacket<Packet> Eigen::internal::padd(const DoublePacket<Packet> & a,const DoublePacket<Packet> & b)
```

AST · строки 689–695

```
691 Объявляет — DoublePacket<Packet> res;
692 Записывает в res.first значение padd(a.first, b.first)
693 Записывает в res.second значение padd(a.second,b.second)
694 Возвращает res
```

<a id="sym-1795690"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 703 · function

```
const DoublePacket<Packet> & Eigen::internal::predux_half_dowto4(const DoublePacket<Packet> & a,typename enable_if<unpacket_traits<Packet>::size<=8>::type * =0)
```

AST · строки 703–707

```
706 Возвращает a
```

<a id="sym-1795691"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 711 · function

```
DoublePacket<typename unpacket_traits<Packet>::half> Eigen::internal::predux_half_dowto4(const DoublePacket<Packet> & a,typename enable_if<unpacket_traits<Packet>::size==16>::type * =0)
```

AST · строки 711–721

```
715 Объявляет — DoublePacket<typename unpacket_traits<Packet>::half> res;
716 Операция — typedef std::complex<typename unpacket_traits<Packet>::type> Cplx;
717 Операция — typedef typename packet_traits<Cplx>::type CplxPacket;
718 Записывает в res.first значение predux_half_dowto4(CplxPacket(a.first)).v
719 Записывает в res.second значение predux_half_dowto4(CplxPacket(a.second)).v
720 Возвращает res
```

<a id="sym-1795692"></a>

## Eigen::internal::loadQuadToDoublePacket

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 725 · function

```
void Eigen::internal::loadQuadToDoublePacket(const Scalar * b,DoublePacket<RealPacket> & dest,typename enable_if<unpacket_traits<RealPacket>::size<=8>::type * =0)
```

AST · строки 725–730

```
728 Записывает в dest.first значение pset1<RealPacket>(numext::real(*b))
729 Записывает в dest.second значение pset1<RealPacket>(numext::imag(*b))
```

<a id="sym-1795693"></a>

## Eigen::internal::loadQuadToDoublePacket

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 733 · function

```
void Eigen::internal::loadQuadToDoublePacket(const Scalar * b,DoublePacket<RealPacket> & dest,typename enable_if<unpacket_traits<RealPacket>::size==16>::type * =0)
```

AST · строки 733–742

```
737 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
738 Объявляет — RealScalar r[4] = {numext::real(b[0]), numext::real(b[0]), numext::real(b[1]), numext::real(b[1])};
739 Объявляет — RealScalar i[4] = {numext::imag(b[0]), numext::imag(b[0]), numext::imag(b[1]), numext::imag(b[1])};
740 Записывает в dest.first значение ploadquad<RealPacket>(r)
741 Записывает в dest.second значение ploadquad<RealPacket>(i)
```

<a id="sym-1795694"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 766 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Lhs,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795695"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 767 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Rhs,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795696"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 768 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Res,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795697"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 769 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND(Real,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1623)

<a id="sym-1795698"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_SCALAR

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 770 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_SCALAR(_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1625)

<a id="sym-1795699"></a>

## Eigen::internal::gebp_traits::initAcc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 801 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::initAcc(Scalar & p)
```

AST · строки 801–801

```
801 Записывает в p значение Scalar(0)
```

<a id="sym-1795700"></a>

## Eigen::internal::gebp_traits::initAcc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 803 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::initAcc(DoublePacketType & p)
```

AST · строки 803–807

```
805 Записывает в p.first значение pset1<RealPacket>(RealScalar(0))
806 Записывает в p.second значение pset1<RealPacket>(RealScalar(0))
```

<a id="sym-1795701"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 810 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,ScalarPacket & dest) const
```

AST · строки 810–813

```
812 Записывает в dest значение pset1<ScalarPacket>(*b)
```

<a id="sym-1795702"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 817 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,DoublePacket<RealPacketType> & dest) const
```

AST · строки 817–821

```
819 Записывает в dest.first значение pset1<RealPacketType>(numext::real(*b))
820 Записывает в dest.second значение pset1<RealPacketType>(numext::imag(*b))
```

<a id="sym-1795703"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 823 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,RhsPacketx4 & dest) const
```

AST · строки 823–829

```
825 Вызывает loadRhs(b, dest.B_0)
826 Вызывает loadRhs(b + 1, dest.B1)
827 Вызывает loadRhs(b + 2, dest.B2)
828 Вызывает loadRhs(b + 3, dest.B3)
```

<a id="sym-1795704"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 832 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar * b,ScalarPacket & dest) const
```

Передаёт управление loadRhs с аргументами b, dest. Сам вызов записан как отдельная инструкция.

AST · строки 832–835

```
834 Вызывает loadRhs(b, dest)
```

<a id="sym-1795705"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 839 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar * b,DoublePacket<RealPacketType> & dest) const
```

Передаёт управление loadRhs с аргументами b, dest. Сам вызов записан как отдельная инструкция.

AST · строки 839–842

```
841 Вызывает loadRhs(b, dest)
```

<a id="sym-1795706"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 844 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar *,RhsPacketx4 &) const
```

AST · строки 844–844

```
844 Пустое тело функции.
```

<a id="sym-1795707"></a>

## Eigen::internal::gebp_traits::loadRhsQuad

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 846 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhsQuad(const RhsScalar * b,ResPacket & dest) const
```

Передаёт управление loadRhs с аргументами b,dest. Сам вызов записан как отдельная инструкция.

AST · строки 846–849

```
848 Вызывает loadRhs(b,dest)
```

<a id="sym-1795708"></a>

## Eigen::internal::gebp_traits::loadRhsQuad

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 850 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhsQuad(const RhsScalar * b,DoublePacketType & dest) const
```

Передаёт управление loadQuadToDoublePacket с аргументами b,dest. Сам вызов записан как отдельная инструкция.

AST · строки 850–853

```
852 Вызывает loadQuadToDoublePacket(b,dest)
```

<a id="sym-1795709"></a>

## Eigen::internal::gebp_traits::loadLhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 856 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadLhs(const LhsScalar * a,LhsPacket & dest) const
```

AST · строки 856–859

```
858 Записывает в dest значение pload<LhsPacket>((const typename unpacket_traits<LhsPacket>::type*)(a))
```

<a id="sym-1795710"></a>

## Eigen::internal::gebp_traits::loadLhsUnaligned

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 862 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadLhsUnaligned(const LhsScalar * a,LhsPacketType & dest) const
```

AST · строки 862–865

```
864 Записывает в dest значение ploadu<LhsPacketType>((const typename unpacket_traits<LhsPacketType>::type*)(a))
```

<a id="sym-1795711"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 870 · function

```
EIGEN_STRONG_INLINE typename enable_if<!is_same<RhsPacketType,RhsPacketx4>::value>::type Eigen::internal::gebp_traits::madd(const LhsPacketType & a,const RhsPacketType & b,DoublePacket<ResPacketType> & c,TmpType &,const LaneIdType &) const
```

AST · строки 870–874

```
872 Записывает в c.first значение padd(pmul(a,b.first), c.first)
873 Записывает в c.second значение padd(pmul(a,b.second),c.second)
```

<a id="sym-1795712"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 877 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacket & a,const RhsPacket & b,ResPacket & c,RhsPacket &,const LaneIdType &) const
```

AST · строки 877–880

```
879 Записывает в c значение cj.pmadd(a,b,c)
```

<a id="sym-1795713"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 883 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacketType & a,const RhsPacketx4 & b,AccPacketType & c,RhsPacket & tmp,const LaneIdType & lane) const
```

AST · строки 883–886

```
885 Вызывает madd(a, b.get(lane), c, tmp, lane)
```

<a id="sym-1795714"></a>

## Eigen::internal::gebp_traits::acc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 888 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::acc(const Scalar & c,const Scalar & alpha,Scalar & r) const
```

AST · строки 888–888

```
888 Обновляет r операцией += с alpha * c
```

<a id="sym-1795715"></a>

## Eigen::internal::gebp_traits::acc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 891 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::acc(const DoublePacket<RealPacketType> & c,const ResPacketType & alpha,ResPacketType & r) const
```

AST · строки 891–917

```
894 Объявляет — ResPacketType tmp;
895 Если ((!ConjLhs)&&(!ConjRhs))
897   Записывает в tmp значение pcplxflip(pconj(ResPacketType(c.second)))
898   Записывает в tmp значение padd(ResPacketType(c.first),tmp)
900 Иначе
900   Если ((!ConjLhs)&&(ConjRhs))
902     Записывает в tmp значение pconj(pcplxflip(ResPacketType(c.second)))
903     Записывает в tmp значение padd(ResPacketType(c.first),tmp)
905   Иначе
905     Если ((ConjLhs)&&(!ConjRhs))
907       Записывает в tmp значение pcplxflip(ResPacketType(c.second))
908       Записывает в tmp значение padd(pconj(ResPacketType(c.first)),tmp)
910     Иначе
910       Если ((ConjLhs)&&(ConjRhs))
912         Записывает в tmp значение pcplxflip(ResPacketType(c.second))
913         Записывает в tmp значение psub(pconj(ResPacketType(c.first)),tmp)
916 Записывает в r значение pmadd(tmp,alpha,r)
```

<a id="sym-1795716"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 932 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Lhs,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795717"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 933 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Rhs,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795718"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 934 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Res,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795719"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 935 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_PREFIX(_,Real,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795720"></a>

## Eigen::internal::gebp_traits::PACKET_DECL_COND_SCALAR_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 936 · prototype

```
Eigen::internal::gebp_traits::PACKET_DECL_COND_SCALAR_PREFIX(_,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1626)

<a id="sym-1795721"></a>

## Eigen::internal::gebp_traits::initAcc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 968 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::initAcc(AccPacket & p)
```

AST · строки 968–971

```
970 Записывает в p значение pset1<ResPacket>(ResScalar(0))
```

<a id="sym-1795722"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 974 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,RhsPacketType & dest) const
```

AST · строки 974–977

```
976 Записывает в dest значение pset1<RhsPacketType>(*b)
```

<a id="sym-1795723"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 979 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,RhsPacketx4 & dest) const
```

Передаёт управление pbroadcast4 с аргументами b, dest.B_0, dest.B1, dest.B2, dest.B3. Сам вызов записан как отдельная инструкция.

AST · строки 979–982

```
981 Вызывает pbroadcast4(b, dest.B_0, dest.B1, dest.B2, dest.B3)
```

<a id="sym-1795724"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 985 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar * b,RhsPacketType & dest) const
```

Передаёт управление loadRhs с аргументами b, dest. Сам вызов записан как отдельная инструкция.

AST · строки 985–988

```
987 Вызывает loadRhs(b, dest)
```

<a id="sym-1795725"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 990 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar *,RhsPacketx4 &) const
```

AST · строки 990–991

```
991 Пустое тело функции.
```

<a id="sym-1795726"></a>

## Eigen::internal::gebp_traits::loadLhs

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 993 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadLhs(const LhsScalar * a,LhsPacket & dest) const
```

AST · строки 993–996

```
995 Записывает в dest значение ploaddup<LhsPacket>(a)
```

<a id="sym-1795727"></a>

## Eigen::internal::gebp_traits::loadRhsQuad

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 998 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhsQuad(const RhsScalar * b,RhsPacket & dest) const
```

AST · строки 998–1001

```
1000 Записывает в dest значение ploadquad<RhsPacket>(b)
```

<a id="sym-1795728"></a>

## Eigen::internal::gebp_traits::loadLhsUnaligned

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1004 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadLhsUnaligned(const LhsScalar * a,LhsPacketType & dest) const
```

AST · строки 1004–1007

```
1006 Записывает в dest значение ploaddup<LhsPacketType>(a)
```

<a id="sym-1795729"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1010 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacketType & a,const RhsPacketType & b,AccPacketType & c,RhsPacketType & tmp,const LaneIdType &) const
```

AST с фрагментами · строки 1010–1013

```
1012 Фрагмент с неоднозначным синтаксисом — madd_impl(a, b, c, tmp, typename conditional<Vectorizable,true_type,false_type>::type())
1012 Операция — ;
```

<a id="sym-1795730"></a>

## Eigen::internal::gebp_traits::madd_impl

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1016 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd_impl(const LhsPacketType & a,const RhsPacketType & b,AccPacketType & c,RhsPacketType & tmp,const true_type &) const
```

AST · строки 1016–1025

```
1018 Ветка препроцессора — #ifdef EIGEN_HAS_SINGLE_INSTRUCTION_MADD
1019   Вызывает EIGEN_UNUSED_VARIABLE(tmp)
1020   Записывает в c.v значение pmadd(a,b.v,c.v)
1021   Ветка препроцессора — #else
1022     Записывает в tmp значение b
1022     Записывает в tmp.v значение pmul(a,tmp.v)
1022     Записывает в c значение padd(c,tmp)
```

<a id="sym-1795731"></a>

## Eigen::internal::gebp_traits::madd_impl

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1027 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd_impl(const LhsScalar & a,const RhsScalar & b,ResScalar & c,RhsScalar &,const false_type &) const
```

AST · строки 1027–1030

```
1029 Обновляет c операцией += с a * b
```

<a id="sym-1795732"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1033 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacketType & a,const RhsPacketx4 & b,AccPacketType & c,RhsPacket & tmp,const LaneIdType & lane) const
```

AST · строки 1033–1036

```
1035 Вызывает madd(a, b.get(lane), c, tmp, lane)
```

<a id="sym-1795733"></a>

## Eigen::internal::gebp_traits::acc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1039 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::acc(const AccPacketType & c,const ResPacketType & alpha,ResPacketType & r) const
```

AST · строки 1039–1043

```
1041 Объявляет — conj_helper<ResPacketType,ResPacketType,false,ConjRhs> cj;
1042 Записывает в r значение cj.pmadd(alpha,c,r)
```

<a id="sym-1795734"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1104 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const LhsScalar * blockA,const RhsScalar * blockB,Index rows,Index depth,Index cols,ResScalar alpha,Index strideA=-1,Index strideB=-1,Index offsetA=0,Index offsetB=0)
```

[Разбор связанной реализации](symbols-1796.md#sym-1795740)

<a id="sym-1795735"></a>

## Eigen::internal::last_row_process_16_packets::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1122 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::last_row_process_16_packets::operator ()(const DataMapper & res,SwappedTraits & straits,const LhsScalar * blA,const RhsScalar * blB,Index depth,const Index endk,Index i,Index j2,ResScalar alpha,SAccPacket & C0)
```

AST · строки 1122–1136

```
1126 Вызывает EIGEN_UNUSED_VARIABLE(res)
1127 Вызывает EIGEN_UNUSED_VARIABLE(straits)
1128 Вызывает EIGEN_UNUSED_VARIABLE(blA)
1129 Вызывает EIGEN_UNUSED_VARIABLE(blB)
1130 Вызывает EIGEN_UNUSED_VARIABLE(depth)
1131 Вызывает EIGEN_UNUSED_VARIABLE(endk)
1132 Вызывает EIGEN_UNUSED_VARIABLE(i)
1133 Вызывает EIGEN_UNUSED_VARIABLE(j2)
1134 Вызывает EIGEN_UNUSED_VARIABLE(alpha)
1135 Вызывает EIGEN_UNUSED_VARIABLE(C0)
```

<a id="sym-1795736"></a>

## Eigen::internal::last_row_process_16_packets::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1151 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::last_row_process_16_packets::operator ()(const DataMapper & res,SwappedTraits & straits,const LhsScalar * blA,const RhsScalar * blB,Index depth,const Index endk,Index i,Index j2,ResScalar alpha,SAccPacket & C0)
```

AST · строки 1151–1186

```
1155 Операция — typedef typename unpacket_traits<typename unpacket_traits<SResPacket>::half>::half SResPacketQuarter;
1156 Операция — typedef typename unpacket_traits<typename unpacket_traits<SLhsPacket>::half>::half SLhsPacketQuarter;
1157 Операция — typedef typename unpacket_traits<typename unpacket_traits<SRhsPacket>::half>::half SRhsPacketQuarter;
1158 Операция — typedef typename unpacket_traits<typename unpacket_traits<SAccPacket>::half>::half SAccPacketQuarter;
1160 Объявляет — SResPacketQuarter R = res.template gatherPacket<SResPacketQuarter>(i, j2);
1161 Объявляет — SResPacketQuarter alphav = pset1<SResPacketQuarter>(alpha);
1163 Если (depth - endk > 0)
1167   Объявляет — SAccPacketQuarter c0 = predux_half_dowto4(predux_half_dowto4(C0));
1169   Цикл — for (Index kk = endk; kk < depth; kk++)
1171     Объявляет — SLhsPacketQuarter a0;
1172     Объявляет — SRhsPacketQuarter b0;
1173     Вызывает straits.loadLhsUnaligned(blB, a0)
1174     Вызывает straits.loadRhs(blA, b0)
1175     Вызывает straits.madd(a0,b0,c0,b0, fix<0>)
1176     Обновляет blB операцией += с SwappedTraits::LhsProgress/4
1177     Обновляет blA операцией += с 1
1179   Вызывает straits.acc(c0, alphav, R)
1181 Иначе
1183   Вызывает straits.acc(predux_half_dowto4(predux_half_dowto4(C0)), alphav, R)
1185 Вызывает res.scatterPacket(i, j2, R)
```

<a id="sym-1795737"></a>

## Eigen::internal::lhs_process_one_packet::peeled_kc_onestep

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1194 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::lhs_process_one_packet::peeled_kc_onestep(Index K,const LhsScalar * blA,const RhsScalar * blB,GEBPTraits traits,LhsPacket * A0,RhsPacketx4 * rhs_panel,RhsPacket * T0,AccPacket * C0,AccPacket * C1,AccPacket * C2,AccPacket * C3)
```

AST · строки 1194–1208

```
1196 Вызывает EIGEN_ASM_COMMENT("begin step of gebp micro kernel 1X4")
1197 Вызывает EIGEN_ASM_COMMENT("Note: these asm comments work around bug 935!")
1198 Вызывает traits.loadLhs(&blA[(0+1*K)*LhsProgress], *A0)
1199 Вызывает traits.loadRhs(&blB[(0+4*K)*RhsProgress], *rhs_panel)
1200 Вызывает traits.madd(*A0, *rhs_panel, *C0, *T0, fix<0>)
1201 Вызывает traits.madd(*A0, *rhs_panel, *C1, *T0, fix<1>)
1202 Вызывает traits.madd(*A0, *rhs_panel, *C2, *T0, fix<2>)
1203 Вызывает traits.madd(*A0, *rhs_panel, *C3, *T0, fix<3>)
1204 Ветка препроцессора — #if EIGEN_GNUC_AT_LEAST(6,0) && defined(EIGEN_VECTORIZE_SSE)
1205   Операция — __asm__ ("" : "+x,m" (*A0))
1207 Вызывает EIGEN_ASM_COMMENT("end step of gebp micro kernel 1X4")
```

<a id="sym-1795738"></a>

## Eigen::internal::lhs_process_one_packet::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1210 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::lhs_process_one_packet::operator ()(const DataMapper & res,const LhsScalar * blockA,const RhsScalar * blockB,ResScalar alpha,Index peelStart,Index peelEnd,Index strideA,Index strideB,Index offsetA,Index offsetB,int prefetch_res_offset,Index peeled_kc,Index pk,Index cols,Index depth,Index packet_cols4)
```

AST с фрагментами · строки 1210–1381

```
1215 Объявляет — GEBPTraits traits;
1219 Цикл — for(Index i=peelStart; i<peelEnd; i+=LhsProgress)
1222   Цикл — for(Index j2=0; j2<packet_cols4; j2+=nr)
1227     Объявляет — const LhsScalar* blA = &blockA[i*strideA+offsetA*(LhsProgress)];
1228     Вызывает prefetch(&blA[0])
1231     Объявляет — AccPacket C0, C1, C2, C3;
1232     Вызывает traits.initAcc(C0)
1233     Вызывает traits.initAcc(C1)
1234     Вызывает traits.initAcc(C2)
1235     Вызывает traits.initAcc(C3)
1241     Объявляет — AccPacket D0, D1, D2, D3;
1242     Вызывает traits.initAcc(D0)
1243     Вызывает traits.initAcc(D1)
1244     Вызывает traits.initAcc(D2)
1245     Вызывает traits.initAcc(D3)
1247     Объявляет — LinearMapper r0 = res.getLinearMapper(i, j2 + 0);
1248     Объявляет — LinearMapper r1 = res.getLinearMapper(i, j2 + 1);
1249     Объявляет — LinearMapper r2 = res.getLinearMapper(i, j2 + 2);
1250     Объявляет — LinearMapper r3 = res.getLinearMapper(i, j2 + 3);
1252     Вызывает r0.prefetch(prefetch_res_offset)
1253     Вызывает r1.prefetch(prefetch_res_offset)
1254     Вызывает r2.prefetch(prefetch_res_offset)
1255     Вызывает r3.prefetch(prefetch_res_offset)
1258     Объявляет — const RhsScalar* blB = &blockB[j2*strideB+offsetB*nr];
1259     Вызывает prefetch(&blB[0])
1260     Объявляет — LhsPacket A0, A1;
1262     Цикл — for(Index k=0; k<peeled_kc; k+=pk)
1264       Вызывает EIGEN_ASM_COMMENT("begin gebp micro kernel 1/half/quarterX4")
1265       Объявляет — RhsPacketx4 rhs_panel;
1266       Объявляет — RhsPacket T0;
1268       Вызывает internal::prefetch(blB+(48+0))
1269       Вызывает peeled_kc_onestep(0, blA, blB, traits, &A0, &rhs_panel, &T0, &C0, &C1, &C2, &C3)
1270       Вызывает peeled_kc_onestep(1, blA, blB, traits, &A1, &rhs_panel, &T0, &D0, &D1, &D2, &D3)
1271       Вызывает peeled_kc_onestep(2, blA, blB, traits, &A0, &rhs_panel, &T0, &C0, &C1, &C2, &C3)
1272       Вызывает peeled_kc_onestep(3, blA, blB, traits, &A1, &rhs_panel, &T0, &D0, &D1, &D2, &D3)
1273       Вызывает internal::prefetch(blB+(48+16))
1274       Вызывает peeled_kc_onestep(4, blA, blB, traits, &A0, &rhs_panel, &T0, &C0, &C1, &C2, &C3)
1275       Вызывает peeled_kc_onestep(5, blA, blB, traits, &A1, &rhs_panel, &T0, &D0, &D1, &D2, &D3)
1276       Вызывает peeled_kc_onestep(6, blA, blB, traits, &A0, &rhs_panel, &T0, &C0, &C1, &C2, &C3)
1277       Вызывает peeled_kc_onestep(7, blA, blB, traits, &A1, &rhs_panel, &T0, &D0, &D1, &D2, &D3)
1279       Обновляет blB операцией += с pk*4*RhsProgress
1280       Обновляет blA операцией += с pk*LhsProgress
1282       Вызывает EIGEN_ASM_COMMENT("end gebp micro kernel 1/half/quarterX4")
1284     Записывает в C0 значение padd(C0,D0)
1285     Записывает в C1 значение padd(C1,D1)
1286     Записывает в C2 значение padd(C2,D2)
1287     Записывает в C3 значение padd(C3,D3)
1290     Цикл — for(Index k=peeled_kc; k<depth; k++)
1292       Объявляет — RhsPacketx4 rhs_panel;
1293       Объявляет — RhsPacket T0;
1294       Вызывает peeled_kc_onestep(0, blA, blB, traits, &A0, &rhs_panel, &T0, &C0, &C1, &C2, &C3)
1295       Обновляет blB операцией += с 4*RhsProgress
1296       Обновляет blA операцией += с LhsProgress
1299     Объявляет — ResPacket R0, R1;
1300     Объявляет — ResPacket alphav = pset1<ResPacket>(alpha);
1302     Записывает в R0 значение r0.template loadPacket<ResPacket>(0)
1303     Записывает в R1 значение r1.template loadPacket<ResPacket>(0)
1304     Вызывает traits.acc(C0, alphav, R0)
1305     Вызывает traits.acc(C1, alphav, R1)
1306     Вызывает r0.storePacket(0, R0)
1307     Вызывает r1.storePacket(0, R1)
1309     Записывает в R0 значение r2.template loadPacket<ResPacket>(0)
1310     Записывает в R1 значение r3.template loadPacket<ResPacket>(0)
1311     Вызывает traits.acc(C2, alphav, R0)
1312     Вызывает traits.acc(C3, alphav, R1)
1313     Вызывает r2.storePacket(0, R0)
1314     Вызывает r3.storePacket(0, R1)
1318   Цикл — for(Index j2=packet_cols4; j2<cols; j2++)
1321     Объявляет — const LhsScalar* blA = &blockA[i*strideA+offsetA*(LhsProgress)];
1322     Вызывает prefetch(&blA[0])
1325     Объявляет — AccPacket C0;
1326     Вызывает traits.initAcc(C0)
1328     Объявляет — LinearMapper r0 = res.getLinearMapper(i, j2);
1331     Объявляет — const RhsScalar* blB = &blockB[j2*strideB+offsetB];
1332     Объявляет — LhsPacket A0;
1334     Цикл — for(Index k= 0; k<peeled_kc; k+=pk)
1336       Вызывает EIGEN_ASM_COMMENT("begin gebp micro kernel 1/half/quarterX1")
1337       Объявляет — RhsPacket B_0;
1339       Операция — #define EIGEN_GEBGP_ONESTEP(K) \ do { \ EIGEN_ASM_COMMENT("begin step of gebp micro kernel 1/half/quarterX1"); \ EIGEN_ASM_COMMENT("Note: these asm comments work around bug 935!"); \ /* FIXME: why unaligned???? */
1344       Вызывает traits.loadLhsUnaligned(&blA[(0+1*K)*LhsProgress], A0)
1345       Вызывает traits.loadRhs(&blB[(0+K)*RhsProgress], B_0)
1346       Вызывает traits.madd(A0, B_0, C0, B_0, fix<0>)
1347       Вызывает EIGEN_ASM_COMMENT("end step of gebp micro kernel 1/half/quarterX1")
1348     Цикл с условием — while(false)
1348       Операция — ;
1350     Вызывает EIGEN_GEBGP_ONESTEP(0)
1351     Вызывает EIGEN_GEBGP_ONESTEP(1)
1352     Вызывает EIGEN_GEBGP_ONESTEP(2)
1353     Вызывает EIGEN_GEBGP_ONESTEP(3)
1354     Вызывает EIGEN_GEBGP_ONESTEP(4)
1355     Вызывает EIGEN_GEBGP_ONESTEP(5)
1356     Вызывает EIGEN_GEBGP_ONESTEP(6)
1357     Вызывает EIGEN_GEBGP_ONESTEP(7)
1359     Обновляет blB операцией += с pk*RhsProgress
1360     Обновляет blA операцией += с pk*LhsProgress
1362     Вызывает EIGEN_ASM_COMMENT("end gebp micro kernel 1/half/quarterX1")
1366   Цикл — for(Index k=peeled_kc; k<depth; k++)
1368     Объявляет — RhsPacket B_0;
1369     Вызывает EIGEN_GEBGP_ONESTEP(0)
1370     Обновляет blB операцией += с RhsProgress
1371     Обновляет blA операцией += с LhsProgress
1373   Операция — #undef EIGEN_GEBGP_ONESTEP
1374   Объявляет — ResPacket R0;
1375   Объявляет — ResPacket alphav = pset1<ResPacket>(alpha);
1376   Записывает в R0 значение r0.template loadPacket<ResPacket>(0)
1377   Вызывает traits.acc(C0, alphav, R0)
1378   Вызывает r0.storePacket(0, R0)
```

<a id="sym-1795739"></a>

## Eigen::internal::lhs_process_fraction_of_packet::peeled_kc_onestep

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1388 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::lhs_process_fraction_of_packet::peeled_kc_onestep(Index K,const LhsScalar * blA,const RhsScalar * blB,GEBPTraits traits,LhsPacket * A0,RhsPacket * B_0,RhsPacket * B1,RhsPacket * B2,RhsPacket * B3,AccPacket * C0,AccPacket * C1,AccPacket * C2,AccPacket * C3)
```

AST · строки 1388–1399

```
1390 Вызывает EIGEN_ASM_COMMENT("begin step of gebp micro kernel 1X4")
1391 Вызывает EIGEN_ASM_COMMENT("Note: these asm comments work around bug 935!")
1392 Вызывает traits.loadLhsUnaligned(&blA[(0+1*K)*(LhsProgress)], *A0)
1393 Вызывает traits.broadcastRhs(&blB[(0+4*K)*RhsProgress], *B_0, *B1, *B2, *B3)
1394 Вызывает traits.madd(*A0, *B_0, *C0, *B_0)
1395 Вызывает traits.madd(*A0, *B1, *C1, *B1)
1396 Вызывает traits.madd(*A0, *B2, *C2, *B2)
1397 Вызывает traits.madd(*A0, *B3, *C3, *B3)
1398 Вызывает EIGEN_ASM_COMMENT("end step of gebp micro kernel 1X4")
```

<a id="sym-1795740"></a>

## Eigen::internal::gebp_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 1405 · function

```
EIGEN_DONT_INLINE void Eigen::internal::gebp_kernel::operator ()(const DataMapper & res,const LhsScalar * blockA,const RhsScalar * blockB,Index rows,Index depth,Index cols,ResScalar alpha,Index strideA,Index strideB,Index offsetA,Index offsetB)
```

AST с фрагментами · строки 1405–2071

```
1409 Объявляет — Traits traits;
1410 Объявляет — SwappedTraits straits;
1412 Если (strideA==-1)
1412   Записывает в strideA значение depth
1413 Если (strideB==-1)
1413   Записывает в strideB значение depth
1414 Объявляет — conj_helper<LhsScalar,RhsScalar,ConjugateLhs,ConjugateRhs> cj;
1415 Объявляет — Index packet_cols4 = nr>=4 ? (cols/4) * 4 : 0;
1416 Объявляет — const Index peeled_mc3 = mr>=3*Traits::LhsProgress ? (rows/(3*LhsProgress))*(3*LhsProgress) : 0;
1417 Объявляет — const Index peeled_mc2 = mr>=2*Traits::LhsProgress ? peeled_mc3+((rows-peeled_mc3)/(2*LhsProgress))*(2*LhsProgress) : 0;
1418 Объявляет — const Index peeled_mc1 = mr>=1*Traits::LhsProgress ? peeled_mc2+((rows-peeled_mc2)/(1*LhsProgress))*(1*LhsProgress) : 0;
1419 Объявляет — const Index peeled_mc_half = mr>=LhsProgressHalf ? peeled_mc1+((rows-peeled_mc1)/(LhsProgressHalf))*(LhsProgressHalf) : 0;
1420 Объявляет — const Index peeled_mc_quarter = mr>=LhsProgressQuarter ? peeled_mc_half+((rows-peeled_mc_half)/(LhsProgressQuarter))*(LhsProgressQuarter) : 0;
1421 Операция — enum { pk = 8 }
1422 Объявляет — const Index peeled_kc = depth & ~(pk-1);
1423 Объявляет — const int prefetch_res_offset = 32/sizeof(ResScalar);
1429 Если (mr>=3*Traits::LhsProgress)
1436   Объявляет — const Index l1 = defaultL1CacheSize;
1440   Объявляет — const Index actual_panel_rows = (3*LhsProgress) * std::max<Index>(1,( (l1 - sizeof(ResScalar)*mr*nr - depth*nr*sizeof(RhsScalar)) / (depth * sizeof(LhsScalar) * 3*LhsProgress) ));
1441   Цикл — for(Index i1=0; i1<peeled_mc3; i1+=actual_panel_rows)
1443     Объявляет — const Index actual_panel_end = (std::min)(i1+actual_panel_rows, peeled_mc3);
1444     Цикл — for(Index j2=0; j2<packet_cols4; j2+=nr)
1446       Цикл — for(Index i=i1; i<actual_panel_end; i+=3*LhsProgress)
1452         Объявляет — const LhsScalar* blA = &blockA[i*strideA+offsetA*(3*LhsProgress)];
1453         Вызывает prefetch(&blA[0])
1456         Объявляет — AccPacket C0, C1, C2, C3, C4, C5, C6, C7, C8, C9, C10, C11;
1459         Вызывает traits.initAcc(C0)
1459         Вызывает traits.initAcc(C1)
1459         Вызывает traits.initAcc(C2)
1459         Вызывает traits.initAcc(C3)
1460         Вызывает traits.initAcc(C4)
1460         Вызывает traits.initAcc(C5)
1460         Вызывает traits.initAcc(C6)
1460         Вызывает traits.initAcc(C7)
1461         Вызывает traits.initAcc(C8)
1461         Вызывает traits.initAcc(C9)
1461         Вызывает traits.initAcc(C10)
1461         Вызывает traits.initAcc(C11)
1463         Объявляет — LinearMapper r0 = res.getLinearMapper(i, j2 + 0);
1464         Объявляет — LinearMapper r1 = res.getLinearMapper(i, j2 + 1);
1465         Объявляет — LinearMapper r2 = res.getLinearMapper(i, j2 + 2);
1466         Объявляет — LinearMapper r3 = res.getLinearMapper(i, j2 + 3);
1468         Вызывает r0.prefetch(0)
1469         Вызывает r1.prefetch(0)
1470         Вызывает r2.prefetch(0)
1471         Вызывает r3.prefetch(0)
1474         Объявляет — const RhsScalar* blB = &blockB[j2*strideB+offsetB*nr];
1475         Вызывает prefetch(&blB[0])
1476         Объявляет — LhsPacket A0, A1;
1478         Цикл — for(Index k=0; k<peeled_kc; k+=pk)
1480           Вызывает EIGEN_ASM_COMMENT("begin gebp micro kernel 3pX4")
1482           Объявляет — RhsPanel15 rhs_panel;
1483           Объявляет — RhsPacket T0;
1484           Объявляет — LhsPacket A2;
1485           Ветка препроцессора — #if EIGEN_COMP_GNUC_STRICT && EIGEN_ARCH_ARM64 && defined(EIGEN_VECTORIZE_NEON) && !(EIGEN_GNUC_AT_LEAST(9,0))
1489             Операция — #define EIGEN_GEBP_3PX4_REGISTER_ALLOC_WORKAROUND __asm__ ("" : "+w,m" (A0), "+w,m" (A1), "+w,m" (A2));
1490             Ветка препроцессора — #else
1491               Операция — #define EIGEN_GEBP_3PX4_REGISTER_ALLOC_WORKAROUND
1493           Операция — #define EIGEN_GEBP_ONESTEP(K) \ do { \ EIGEN_ASM_COMMENT("begin step of gebp micro kernel 3pX4"); \ EIGEN_ASM_COMMENT("Note: these asm comments work around bug 935!"); \ internal::prefetch(blA + (3 * K + 16) * LhsProgress); \ if (EIGEN_ARCH_ARM || EIGEN_ARCH_MIPS) { \ internal::prefetch(blB + (4 * K + 16) * RhsProgress); \ } /* Bug 953 */
1501           Вызывает traits.loadLhs(&blA[(0 + 3 * K) * LhsProgress], A0)
1502           Вызывает traits.loadLhs(&blA[(1 + 3 * K) * LhsProgress], A1)
1503           Вызывает traits.loadLhs(&blA[(2 + 3 * K) * LhsProgress], A2)
1504           Объявляет — EIGEN_GEBP_3PX4_REGISTER_ALLOC_WORKAROUND \ traits.loadRhs(blB + (0+4*K) * Traits::RhsProgress, rhs_panel);
1506           Вызывает traits.madd(A0, rhs_panel, C0, T0, fix<0>)
1507           Вызывает traits.madd(A1, rhs_panel, C4, T0, fix<0>)
1508           Вызывает traits.madd(A2, rhs_panel, C8, T0, fix<0>)
1509           Вызывает traits.updateRhs(blB + (1+4*K) * Traits::RhsProgress, rhs_panel)
1510           Вызывает traits.madd(A0, rhs_panel, C1, T0, fix<1>)
1511           Вызывает traits.madd(A1, rhs_panel, C5, T0, fix<1>)
1512           Вызывает traits.madd(A2, rhs_panel, C9, T0, fix<1>)
1513           Вызывает traits.updateRhs(blB + (2+4*K) * Traits::RhsProgress, rhs_panel)
1514           Вызывает traits.madd(A0, rhs_panel, C2, T0, fix<2>)
1515           Вызывает traits.madd(A1, rhs_panel, C6, T0, fix<2>)
1516           Вызывает traits.madd(A2, rhs_panel, C10, T0, fix<2>)
1517           Вызывает traits.updateRhs(blB + (3+4*K) * Traits::RhsProgress, rhs_panel)
1518           Вызывает traits.madd(A0, rhs_panel, C3, T0, fix<3>)
1519           Вызывает traits.madd(A1, rhs_panel, C7, T0, fix<3>)
1520           Вызывает traits.madd(A2, rhs_panel, C11, T0, fix<3>)
1521           Вызывает EIGEN_ASM_COMMENT("end step of gebp micro kernel 3pX4")
1522         Цикл с условием — while (false)
1524           Вызывает internal::prefetch(blB)
1525         Вызывает EIGEN_GEBP_ONESTEP(0)
1526         Вызывает EIGEN_GEBP_ONESTEP(1)
1527         Вызывает EIGEN_GEBP_ONESTEP(2)
1528         Вызывает EIGEN_GEBP_ONESTEP(3)
1529         Вызывает EIGEN_GEBP_ONESTEP(4)
1530         Вызывает EIGEN_GEBP_ONESTEP(5)
1531         Вызывает EIGEN_GEBP_ONESTEP(6)
1532         Вызывает EIGEN_GEBP_ONESTEP(7)
1534         Обновляет blB операцией += с pk*4*RhsProgress
1535         Обновляет blA операцией += с pk*3*Traits::LhsProgress
1537         Вызывает EIGEN_ASM_COMMENT("end gebp micro kernel 3pX4")
1540       Цикл — for(Index k=peeled_kc; k<depth; k++)
1542         Объявляет — RhsPanel15 rhs_panel;
1543         Объявляет — RhsPacket T0;
1544         Объявляет — LhsPacket A2;
1545         Вызывает EIGEN_GEBP_ONESTEP(0)
1546         Обновляет blB операцией += с 4*RhsProgress
1547         Обновляет blA операцией += с 3*Traits::LhsProgress
1550       Операция — #undef EIGEN_GEBP_ONESTEP
1552       Объявляет — ResPacket R0, R1, R2;
1553       Объявляет — ResPacket alphav = pset1<ResPacket>(alpha);
1555       Записывает в R0 значение r0.template loadPacket<ResPacket>(0 * Traits::ResPacketSize)
1556       Записывает в R1 значение r0.template loadPacket<ResPacket>(1 * Traits::ResPacketSize)
1557       Записывает в R2 значение r0.template loadPacket<ResPacket>(2 * Traits::ResPacketSize)
1558       Вызывает traits.acc(C0, alphav, R0)
1559       Вызывает traits.acc(C4, alphav, R1)
1560       Вызывает traits.acc(C8, alphav, R2)
1561       Вызывает r0.storePacket(0 * Traits::ResPacketSize, R0)
1562       Вызывает r0.storePacket(1 * Traits::ResPacketSize, R1)
1563       Вызывает r0.storePacket(2 * Traits::ResPacketSize, R2)
1565       Записывает в R0 значение r1.template loadPacket<ResPacket>(0 * Traits::ResPacketSize)
1566       Записывает в R1 значение r1.template loadPacket<ResPacket>(1 * Traits::ResPacketSize)
1567       Записывает в R2 значение r1.template loadPacket<ResPacket>(2 * Traits::ResPacketSize)
1568       Вызывает traits.acc(C1, alphav, R0)
1569       Вызывает traits.acc(C5, alphav, R1)
1570       Вызывает traits.acc(C9, alphav, R2)
1571       Вызывает r1.storePacket(0 * Traits::ResPacketSize, R0)
1572       Вызывает r1.storePacket(1 * Traits::ResPacketSize, R1)
1573       Вызывает r1.storePacket(2 * Traits::ResPacketSize, R2)
1575       Записывает в R0 значение r2.template loadPacket<ResPacket>(0 * Traits::ResPacketSize)
1576       Записывает в R1 значение r2.template loadPacket<ResPacket>(1 * Traits::ResPacketSize)
1577       Записывает в R2 значение r2.template loadPacket<ResPacket>(2 * Traits::ResPacketSize)
1578       Вызывает traits.acc(C2, alphav, R0)
1579       Вызывает traits.acc(C6, alphav, R1)
1580       Вызывает traits.acc(C10, alphav, R2)
1581       Вызывает r2.storePacket(0 * Traits::ResPacketSize, R0)
1582       Вызывает r2.storePacket(1 * Traits::ResPacketSize, R1)
1583       Вызывает r2.storePacket(2 * Traits::ResPacketSize, R2)
1585       Записывает в R0 значение r3.template loadPacket<ResPacket>(0 * Traits::ResPacketSize)
1586       Записывает в R1 значение r3.template loadPacket<ResPacket>(1 * Traits::ResPacketSize)
1587       Записывает в R2 значение r3.template loadPacket<ResPacket>(2 * Traits::ResPacketSize)
1588       Вызывает traits.acc(C3, alphav, R0)
1589       Вызывает traits.acc(C7, alphav, R1)
1590       Вызывает traits.acc(C11, alphav, R2)
1591       Вызывает r3.storePacket(0 * Traits::ResPacketSize, R0)
1592       Вызывает r3.storePacket(1 * Traits::ResPacketSize, R1)
1593       Вызывает r3.storePacket(2 * Traits::ResPacketSize, R2)
1598   Цикл — for(Index j2=packet_cols4; j2<cols; j2++)
1600     Цикл — for(Index i=i1; i<actual_panel_end; i+=3*LhsProgress)
1603       Объявляет — const LhsScalar* blA = &blockA[i*strideA+offsetA*(3*Traits::LhsProgress)];
1604       Вызывает prefetch(&blA[0])
1607       Объявляет — AccPacket C0, C4, C8;
1608       Вызывает traits.initAcc(C0)
1609       Вызывает traits.initAcc(C4)
1610       Вызывает traits.initAcc(C8)
1612       Объявляет — LinearMapper r0 = res.getLinearMapper(i, j2);
1613       Вызывает r0.prefetch(0)
1616       Объявляет — const RhsScalar* blB = &blockB[j2*strideB+offsetB];
1617       Объявляет — LhsPacket A0, A1, A2;
1619       Цикл — for(Index k=0; k<peeled_kc; k+=pk)
1621         Вызывает EIGEN_ASM_COMMENT("begin gebp micro kernel 3pX1")
1622         Объявляет — RhsPacket B_0;
1623         Операция — #define EIGEN_GEBGP_ONESTEP(K) \ do { \ EIGEN_ASM_COMMENT("begin step of gebp micro kernel 3pX1"); \ EIGEN_ASM_COMMENT("Note: these asm comments work around bug 935!"); \ traits.loadLhs(&blA[(0 + 3 * K) * LhsProgress], A0); \ traits.loadLhs(&blA[(1 + 3 * K) * LhsProgress], A1); \ traits.loadLhs(&blA[(2 + 3 * K) * LhsProgress], A2); \ traits.loadRhs(&blB[(0 + K) * RhsProgress], B_0); \ traits.madd(A0, B_0, C0, B_0, fix<0>); \ traits.madd(A1, B_0, C4, B_0, fix<0>); \ traits.madd(A2, B_0, C8, B_0, fix<0>); \ EIGEN_ASM_COMMENT("end step of gebp micro kernel 3pX1"); \ } while (false)
1637         Вызывает EIGEN_GEBGP_ONESTEP(0)
1638         Вызывает EIGEN_GEBGP_ONESTEP(1)
1639         Вызывает EIGEN_GEBGP_ONESTEP(2)
1640         Вызывает EIGEN_GEBGP_ONESTEP(3)
1641         Вызывает EIGEN_GEBGP_ONESTEP(4)
1642         Вызывает EIGEN_GEBGP_ONESTEP(5)
1643         Вызывает EIGEN_GEBGP_ONESTEP(6)
1644         Вызывает EIGEN_GEBGP_ONESTEP(7)
1646         Обновляет blB операцией += с int(pk) * int(RhsProgress)
1647         Обновляет blA операцией += с int(pk) * 3 * int(Traits::LhsProgress)
1649         Вызывает EIGEN_ASM_COMMENT("end gebp micro kernel 3pX1")
1653       Цикл — for(Index k=peeled_kc; k<depth; k++)
1655         Объявляет — RhsPacket B_0;
1656         Вызывает EIGEN_GEBGP_ONESTEP(0)
1657         Обновляет blB операцией += с RhsProgress
1658         Обновляет blA операцией += с 3*Traits::LhsProgress
1660       Операция — #undef EIGEN_GEBGP_ONESTEP
1661       Объявляет — ResPacket R0, R1, R2;
1662       Объявляет — ResPacket alphav = pset1<ResPacket>(alpha);
1664       Записывает в R0 значение r0.template loadPacket<ResPacket>(0 * Traits::ResPacketSize)
1665       Записывает в R1 значение r0.template loadPacket<ResPacket>(1 * Traits::ResPacketSize)
1666       Записывает в R2 значение r0.template loadPacket<ResPacket>(2 * Traits::ResPacketSize)
1667       Вызывает traits.acc(C0, alphav, R0)
1668       Вызывает traits.acc(C4, alphav, R1)
1669       Вызывает traits.acc(C8, alphav, R2)
1670       Вызывает r0.storePacket(0 * Traits::ResPacketSize, R0)
1671       Вызывает r0.storePacket(1 * Traits::ResPacketSize, R1)
1672       Вызывает r0.storePacket(2 * Traits::ResPacketSize, R2)
```

<a id="sym-1795741"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 2092 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::gemm_pack_lhs::operator ()(Scalar * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride=0,Index offset=0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1796.md#sym-1795742) · [вариант 2](symbols-1796.md#sym-1795744)

<a id="sym-1795742"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 2097 · function

```
EIGEN_DONT_INLINE void Eigen::internal::gemm_pack_lhs::operator ()(Scalar * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_GENERAL_BLOCK_PANEL_H
```

AST · строки 2097–2242

```
2099 Операция — typedef typename unpacket_traits<Packet>::half HalfPacket;
2100 Операция — typedef typename unpacket_traits<typename unpacket_traits<Packet>::half>::half QuarterPacket;
2101 Операция — enum { PacketSize = unpacket_traits<Packet>::size, HalfPacketSize = unpacket_traits<HalfPacket>::size, QuarterPacketSize = unpacket_traits<QuarterPacket>::size, HasHalf = (int)HalfPacketSize < (int)PacketSize, HasQuarter = (int)QuarterPacketSize < (int)HalfPacketSize}
2107 Вызывает EIGEN_ASM_COMMENT("EIGEN PRODUCT PACK LHS")
2108 Вызывает EIGEN_UNUSED_VARIABLE(stride)
2109 Вызывает EIGEN_UNUSED_VARIABLE(offset)
2110 Вызывает eigen_assert(((!PanelMode) && stride==0 && offset==0) || (PanelMode && stride>=depth && offset<=stride))
2111 Вызывает eigen_assert( ((Pack1%PacketSize)==0 && Pack1<=4*PacketSize) || (Pack1<=4) )
2112 Объявляет — conj_if<NumTraits<Scalar>::IsComplex && Conjugate> cj;
2113 Объявляет — Index count = 0;
2115 Объявляет — const Index peeled_mc3 = Pack1>=3*PacketSize ? (rows/(3*PacketSize))*(3*PacketSize) : 0;
2116 Объявляет — const Index peeled_mc2 = Pack1>=2*PacketSize ? peeled_mc3+((rows-peeled_mc3)/(2*PacketSize))*(2*PacketSize) : 0;
2117 Объявляет — const Index peeled_mc1 = Pack1>=1*PacketSize ? peeled_mc2+((rows-peeled_mc2)/(1*PacketSize))*(1*PacketSize) : 0;
2118 Объявляет — const Index peeled_mc_half = Pack1>=HalfPacketSize ? peeled_mc1+((rows-peeled_mc1)/(HalfPacketSize))*(HalfPacketSize) : 0;
2119 Объявляет — const Index peeled_mc_quarter = Pack1>=QuarterPacketSize ? (rows/(QuarterPacketSize))*(QuarterPacketSize) : 0;
2120 Объявляет — const Index last_lhs_progress = rows > peeled_mc_quarter ? (rows - peeled_mc_quarter) & ~1 : 0;
2121 Объявляет — const Index peeled_mc0 = Pack2>=PacketSize ? peeled_mc_quarter : Pack2>1 && last_lhs_progress ? (rows/last_lhs_progress)*last_lhs_progress : 0;
2124 Объявляет — Index i=0;
2127 Если (Pack1>=3*PacketSize)
2129   Цикл — for(; i<peeled_mc3; i+=3*PacketSize)
2131     Если (PanelMode)
2131       Обновляет count операцией += с (3*PacketSize) * offset
2133     Цикл — for(Index k=0; k<depth; k++)
2135       Объявляет — Packet A, B, C;
2136       Записывает в A значение lhs.template loadPacket<Packet>(i+0*PacketSize, k)
2137       Записывает в B значение lhs.template loadPacket<Packet>(i+1*PacketSize, k)
2138       Записывает в C значение lhs.template loadPacket<Packet>(i+2*PacketSize, k)
2139       Вызывает pstore(blockA+count, cj.pconj(A))
2139       Обновляет count операцией += с PacketSize
2140       Вызывает pstore(blockA+count, cj.pconj(B))
2140       Обновляет count операцией += с PacketSize
2141       Вызывает pstore(blockA+count, cj.pconj(C))
2141       Обновляет count операцией += с PacketSize
2143     Если (PanelMode)
2143       Обновляет count операцией += с (3*PacketSize) * (stride-offset-depth)
2147 Если (Pack1>=2*PacketSize)
2149   Цикл — for(; i<peeled_mc2; i+=2*PacketSize)
2151     Если (PanelMode)
2151       Обновляет count операцией += с (2*PacketSize) * offset
2153     Цикл — for(Index k=0; k<depth; k++)
2155       Объявляет — Packet A, B;
2156       Записывает в A значение lhs.template loadPacket<Packet>(i+0*PacketSize, k)
2157       Записывает в B значение lhs.template loadPacket<Packet>(i+1*PacketSize, k)
2158       Вызывает pstore(blockA+count, cj.pconj(A))
2158       Обновляет count операцией += с PacketSize
2159       Вызывает pstore(blockA+count, cj.pconj(B))
2159       Обновляет count операцией += с PacketSize
2161     Если (PanelMode)
2161       Обновляет count операцией += с (2*PacketSize) * (stride-offset-depth)
2165 Если (Pack1>=1*PacketSize)
2167   Цикл — for(; i<peeled_mc1; i+=1*PacketSize)
2169     Если (PanelMode)
2169       Обновляет count операцией += с (1*PacketSize) * offset
2171     Цикл — for(Index k=0; k<depth; k++)
2173       Объявляет — Packet A;
2174       Записывает в A значение lhs.template loadPacket<Packet>(i+0*PacketSize, k)
2175       Вызывает pstore(blockA+count, cj.pconj(A))
2176       Обновляет count операцией += с PacketSize
2178     Если (PanelMode)
2178       Обновляет count операцией += с (1*PacketSize) * (stride-offset-depth)
2182 Если (HasHalf && Pack1>=HalfPacketSize)
2184   Цикл — for(; i<peeled_mc_half; i+=HalfPacketSize)
2186     Если (PanelMode)
2186       Обновляет count операцией += с (HalfPacketSize) * offset
2188     Цикл — for(Index k=0; k<depth; k++)
2190       Объявляет — HalfPacket A;
2191       Записывает в A значение lhs.template loadPacket<HalfPacket>(i+0*(HalfPacketSize), k)
2192       Вызывает pstoreu(blockA+count, cj.pconj(A))
2193       Обновляет count операцией += с HalfPacketSize
2195     Если (PanelMode)
2195       Обновляет count операцией += с (HalfPacketSize) * (stride-offset-depth)
2199 Если (HasQuarter && Pack1>=QuarterPacketSize)
2201   Цикл — for(; i<peeled_mc_quarter; i+=QuarterPacketSize)
2203     Если (PanelMode)
2203       Обновляет count операцией += с (QuarterPacketSize) * offset
2205     Цикл — for(Index k=0; k<depth; k++)
2207       Объявляет — QuarterPacket A;
2208       Записывает в A значение lhs.template loadPacket<QuarterPacket>(i+0*(QuarterPacketSize), k)
2209       Вызывает pstoreu(blockA+count, cj.pconj(A))
2210       Обновляет count операцией += с QuarterPacketSize
2212     Если (PanelMode)
2212       Обновляет count операцией += с (QuarterPacketSize) * (stride-offset-depth)
2221 Если (Pack2<PacketSize && Pack2>1)
2223   Цикл — for(; i<peeled_mc0; i+=last_lhs_progress)
2225     Если (PanelMode)
2225       Обновляет count операцией += с last_lhs_progress * offset
2227     Цикл — for(Index k=0; k<depth; k++)
2228       Цикл — for(Index w=0; w<last_lhs_progress; w++)
2229         Записывает в blockA[count++] значение cj(lhs(i+w, k))
2231     Если (PanelMode)
2231       Обновляет count операцией += с last_lhs_progress * (stride-offset-depth)
2235 Цикл — for(; i<rows; i++)
2237   Если (PanelMode)
2237     Обновляет count операцией += с offset
2238   Цикл — for(Index k=0; k<depth; k++)
2239     Записывает в blockA[count++] значение cj(lhs(i, k))
2240   Если (PanelMode)
2240     Обновляет count операцией += с (stride-offset-depth)
```

<a id="sym-1795743"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 2248 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::gemm_pack_lhs::operator ()(Scalar * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride=0,Index offset=0)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1796.md#sym-1795742) · [вариант 2](symbols-1796.md#sym-1795744)

<a id="sym-1795744"></a>

## Eigen::internal::gemm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 2253 · function

```
EIGEN_DONT_INLINE void Eigen::internal::gemm_pack_lhs::operator ()(Scalar * blockA,const DataMapper & lhs,Index depth,Index rows,Index stride,Index offset)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_GENERAL_BLOCK_PANEL_H
```

AST · строки 2253–2367

```
2255 Операция — typedef typename unpacket_traits<Packet>::half HalfPacket;
2256 Операция — typedef typename unpacket_traits<typename unpacket_traits<Packet>::half>::half QuarterPacket;
2257 Операция — enum { PacketSize = unpacket_traits<Packet>::size, HalfPacketSize = unpacket_traits<HalfPacket>::size, QuarterPacketSize = unpacket_traits<QuarterPacket>::size, HasHalf = (int)HalfPacketSize < (int)PacketSize, HasQuarter = (int)QuarterPacketSize < (int)HalfPacketSize}
2263 Вызывает EIGEN_ASM_COMMENT("EIGEN PRODUCT PACK LHS")
2264 Вызывает EIGEN_UNUSED_VARIABLE(stride)
2265 Вызывает EIGEN_UNUSED_VARIABLE(offset)
2266 Вызывает eigen_assert(((!PanelMode) && stride==0 && offset==0) || (PanelMode && stride>=depth && offset<=stride))
2267 Объявляет — conj_if<NumTraits<Scalar>::IsComplex && Conjugate> cj;
2268 Объявляет — Index count = 0;
2269 Объявляет — bool gone_half = false, gone_quarter = false, gone_last = false;
2271 Объявляет — Index i = 0;
2272 Объявляет — int pack = Pack1;
2273 Объявляет — int psize = PacketSize;
2274 Цикл с условием — while(pack>0)
2276   Объявляет — Index remaining_rows = rows-i;
2277   Объявляет — Index peeled_mc = gone_last ? Pack2>1 ? (rows/pack)*pack : 0 : i+(remaining_rows/pack)*pack;
2278   Объявляет — Index starting_pos = i;
2279   Цикл — for(; i<peeled_mc; i+=pack)
2281     Если (PanelMode)
2281       Обновляет count операцией += с pack * offset
2283     Объявляет — Index k=0;
2284     Если (pack>=psize && psize >= QuarterPacketSize)
2286       Объявляет — const Index peeled_k = (depth/psize)*psize;
2287       Цикл — for(; k<peeled_k; k+=psize)
2289         Цикл — for (Index m = 0; m < pack; m += psize)
2291           Если (psize == PacketSize)
2292             Объявляет — PacketBlock<Packet> kernel;
2293             Цикл — for (int p = 0; p < psize; ++p)
2293               Записывает в kernel.packet[p] значение lhs.template loadPacket<Packet>(i+p+m, k)
2294             Вызывает ptranspose(kernel)
2295             Цикл — for (int p = 0; p < psize; ++p)
2295               Вызывает pstore(blockA+count+m+(pack)*p, cj.pconj(kernel.packet[p]))
2296           Иначе
2296             Если (HasHalf && psize == HalfPacketSize)
2297               Записывает в gone_half значение true
2298               Объявляет — PacketBlock<HalfPacket> kernel_half;
2299               Цикл — for (int p = 0; p < psize; ++p)
2299                 Записывает в kernel_half.packet[p] значение lhs.template loadPacket<HalfPacket>(i+p+m, k)
2300               Вызывает ptranspose(kernel_half)
2301               Цикл — for (int p = 0; p < psize; ++p)
2301                 Вызывает pstore(blockA+count+m+(pack)*p, cj.pconj(kernel_half.packet[p]))
2302             Иначе
2302               Если (HasQuarter && psize == QuarterPacketSize)
2303                 Записывает в gone_quarter значение true
2304                 Объявляет — PacketBlock<QuarterPacket> kernel_quarter;
2305                 Цикл — for (int p = 0; p < psize; ++p)
2305                   Записывает в kernel_quarter.packet[p] значение lhs.template loadPacket<QuarterPacket>(i+p+m, k)
2306                 Вызывает ptranspose(kernel_quarter)
2307                 Цикл — for (int p = 0; p < psize; ++p)
2307                   Вызывает pstore(blockA+count+m+(pack)*p, cj.pconj(kernel_quarter.packet[p]))
2310         Обновляет count операцией += с psize*pack
2314     Цикл — for(; k<depth; k++)
2316       Объявляет — Index w=0;
2317       Цикл — for(; w<pack-3; w+=4)
2319         Объявляет — Scalar a(cj(lhs(i+w+0, k))), b(cj(lhs(i+w+1, k))), c(cj(lhs(i+w+2, k))), d(cj(lhs(i+w+3, k)));
2323         Записывает в blockA[count++] значение a
2324         Записывает в blockA[count++] значение b
2325         Записывает в blockA[count++] значение c
2326         Записывает в blockA[count++] значение d
2328       Если (pack%4)
2329         Цикл — for(;w<pack;++w)
2330           Записывает в blockA[count++] значение cj(lhs(i+w, k))
2333     Если (PanelMode)
2333       Обновляет count операцией += с pack * (stride-offset-depth)
2336   Обновляет pack операцией -= с psize
2337   Объявляет — Index left = rows - i;
2338   Если (pack <= 0)
2339     Если (!gone_last && (starting_pos == i || left >= psize/2 || left >= psize/4) && ((psize/2 == HalfPacketSize && HasHalf && !gone_half) || (psize/2 == QuarterPacketSize && HasQuarter && !gone_quarter)))
2343       Обновляет psize операцией /= с 2
2344       Записывает в pack значение psize
2345       Переходит к следующей итерации — continue;
2353     Если (Pack2 < PacketSize && !gone_last)
2354       Записывает в gone_last значение true
2355       Записывает в psize значение pack = left & ~1
2360 Цикл — for(; i<rows; i++)
2362   Если (PanelMode)
2362     Обновляет count операцией += с offset
2363   Цикл — for(Index k=0; k<depth; k++)
2364     Записывает в blockA[count++] значение cj(lhs(i, k))
2365   Если (PanelMode)
2365     Обновляет count операцией += с (stride-offset-depth)
```

<a id="sym-1795745"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 2382 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::gemm_pack_rhs::operator ()(Scalar * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride=0,Index offset=0)
```

[Разбор связанной реализации](symbols-1796.md#sym-1795747)

<a id="sym-1795746"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 2387 · function

```
EIGEN_DONT_INLINE void Eigen::internal::gemm_pack_rhs::operator ()(Scalar * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride,Index offset)
```

AST · строки 2387–2497

```
2389 Вызывает EIGEN_ASM_COMMENT("EIGEN PRODUCT PACK RHS COLMAJOR")
2390 Вызывает EIGEN_UNUSED_VARIABLE(stride)
2391 Вызывает EIGEN_UNUSED_VARIABLE(offset)
2392 Вызывает eigen_assert(((!PanelMode) && stride==0 && offset==0) || (PanelMode && stride>=depth && offset<=stride))
2393 Объявляет — conj_if<NumTraits<Scalar>::IsComplex && Conjugate> cj;
2394 Объявляет — Index packet_cols8 = nr>=8 ? (cols/8) * 8 : 0;
2395 Объявляет — Index packet_cols4 = nr>=4 ? (cols/4) * 4 : 0;
2396 Объявляет — Index count = 0;
2397 Объявляет — const Index peeled_k = (depth/PacketSize)*PacketSize;
2444 Если (nr>=4)
2446   Цикл — for(Index j2=packet_cols8; j2<packet_cols4; j2+=4)
2449     Если (PanelMode)
2449       Обновляет count операцией += с 4 * offset
2450     Объявляет — const LinearMapper dm0 = rhs.getLinearMapper(0, j2 + 0);
2451     Объявляет — const LinearMapper dm1 = rhs.getLinearMapper(0, j2 + 1);
2452     Объявляет — const LinearMapper dm2 = rhs.getLinearMapper(0, j2 + 2);
2453     Объявляет — const LinearMapper dm3 = rhs.getLinearMapper(0, j2 + 3);
2455     Объявляет — Index k=0;
2456     Если ((PacketSize%4)==0)
2458       Цикл — for(; k<peeled_k; k+=PacketSize)
2459         Объявляет — PacketBlock<Packet,(PacketSize%4)==0?4:PacketSize> kernel;
2460         Записывает в kernel.packet[0 ] значение dm0.template loadPacket<Packet>(k)
2461         Записывает в kernel.packet[1%PacketSize] значение dm1.template loadPacket<Packet>(k)
2462         Записывает в kernel.packet[2%PacketSize] значение dm2.template loadPacket<Packet>(k)
2463         Записывает в kernel.packet[3%PacketSize] значение dm3.template loadPacket<Packet>(k)
2464         Вызывает ptranspose(kernel)
2465         Вызывает pstoreu(blockB+count+0*PacketSize, cj.pconj(kernel.packet[0]))
2466         Вызывает pstoreu(blockB+count+1*PacketSize, cj.pconj(kernel.packet[1%PacketSize]))
2467         Вызывает pstoreu(blockB+count+2*PacketSize, cj.pconj(kernel.packet[2%PacketSize]))
2468         Вызывает pstoreu(blockB+count+3*PacketSize, cj.pconj(kernel.packet[3%PacketSize]))
2469         Обновляет count операцией += с 4*PacketSize
2472     Цикл — for(; k<depth; k++)
2474       Записывает в blockB[count+0] значение cj(dm0(k))
2475       Записывает в blockB[count+1] значение cj(dm1(k))
2476       Записывает в blockB[count+2] значение cj(dm2(k))
2477       Записывает в blockB[count+3] значение cj(dm3(k))
2478       Обновляет count операцией += с 4
2481     Если (PanelMode)
2481       Обновляет count операцией += с 4 * (stride-offset-depth)
2486 Цикл — for(Index j2=packet_cols4; j2<cols; ++j2)
2488   Если (PanelMode)
2488     Обновляет count операцией += с offset
2489   Объявляет — const LinearMapper dm0 = rhs.getLinearMapper(0, j2);
2490   Цикл — for(Index k=0; k<depth; k++)
2492     Записывает в blockB[count] значение cj(dm0(k))
2493     Обновляет count операцией += с 1
2495   Если (PanelMode)
2495     Обновляет count операцией += с (stride-offset-depth)
```

<a id="sym-1795747"></a>

## Eigen::internal::gemm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 2510 · function

```
EIGEN_DONT_INLINE void Eigen::internal::gemm_pack_rhs::operator ()(Scalar * blockB,const DataMapper & rhs,Index depth,Index cols,Index stride=0,Index offset=0)
```

AST · строки 2510–2600

```
2512 Вызывает EIGEN_ASM_COMMENT("EIGEN PRODUCT PACK RHS ROWMAJOR")
2513 Вызывает EIGEN_UNUSED_VARIABLE(stride)
2514 Вызывает EIGEN_UNUSED_VARIABLE(offset)
2515 Вызывает eigen_assert(((!PanelMode) && stride==0 && offset==0) || (PanelMode && stride>=depth && offset<=stride))
2516 Объявляет — const bool HasHalf = (int)HalfPacketSize < (int)PacketSize;
2517 Объявляет — const bool HasQuarter = (int)QuarterPacketSize < (int)HalfPacketSize;
2518 Объявляет — conj_if<NumTraits<Scalar>::IsComplex && Conjugate> cj;
2519 Объявляет — Index packet_cols8 = nr>=8 ? (cols/8) * 8 : 0;
2520 Объявляет — Index packet_cols4 = nr>=4 ? (cols/4) * 4 : 0;
2521 Объявляет — Index count = 0;
2556 Если (nr>=4)
2558   Цикл — for(Index j2=packet_cols8; j2<packet_cols4; j2+=4)
2561     Если (PanelMode)
2561       Обновляет count операцией += с 4 * offset
2562     Цикл — for(Index k=0; k<depth; k++)
2564       Если (PacketSize==4)
2565         Объявляет — Packet A = rhs.template loadPacket<Packet>(k, j2);
2566         Вызывает pstoreu(blockB+count, cj.pconj(A))
2567         Обновляет count операцией += с PacketSize
2568       Иначе
2568         Если (HasHalf && HalfPacketSize==4)
2569           Объявляет — HalfPacket A = rhs.template loadPacket<HalfPacket>(k, j2);
2570           Вызывает pstoreu(blockB+count, cj.pconj(A))
2571           Обновляет count операцией += с HalfPacketSize
2572         Иначе
2572           Если (HasQuarter && QuarterPacketSize==4)
2573             Объявляет — QuarterPacket A = rhs.template loadPacket<QuarterPacket>(k, j2);
2574             Вызывает pstoreu(blockB+count, cj.pconj(A))
2575             Обновляет count операцией += с QuarterPacketSize
2576           Иначе
2577             Объявляет — const LinearMapper dm0 = rhs.getLinearMapper(k, j2);
2578             Записывает в blockB[count+0] значение cj(dm0(0))
2579             Записывает в blockB[count+1] значение cj(dm0(1))
2580             Записывает в blockB[count+2] значение cj(dm0(2))
2581             Записывает в blockB[count+3] значение cj(dm0(3))
2582             Обновляет count операцией += с 4
2586     Если (PanelMode)
2586       Обновляет count операцией += с 4 * (stride-offset-depth)
2590 Цикл — for(Index j2=packet_cols4; j2<cols; ++j2)
2592   Если (PanelMode)
2592     Обновляет count операцией += с offset
2593   Цикл — for(Index k=0; k<depth; k++)
2595     Записывает в blockB[count] значение cj(rhs(k, j2))
2596     Обновляет count операцией += с 1
2598   Если (PanelMode)
2598     Обновляет count операцией += с stride-offset-depth
```

<a id="sym-1795748"></a>

## Eigen::l1CacheSize

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 2607 · function

```
std::ptrdiff_t Eigen::l1CacheSize()
```

AST · строки 2607–2612

```
2609 Объявляет — std::ptrdiff_t l1, l2, l3;
2610 Вызывает internal::manage_caching_sizes(GetAction, &l1, &l2, &l3)
2611 Возвращает l1
```

<a id="sym-1795749"></a>

## Eigen::l2CacheSize

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 2616 · function

```
std::ptrdiff_t Eigen::l2CacheSize()
```

AST · строки 2616–2621

```
2618 Объявляет — std::ptrdiff_t l1, l2, l3;
2619 Вызывает internal::manage_caching_sizes(GetAction, &l1, &l2, &l3)
2620 Возвращает l2
```

<a id="sym-1795750"></a>

## Eigen::l3CacheSize

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 2626 · function

```
std::ptrdiff_t Eigen::l3CacheSize()
```

AST · строки 2626–2631

```
2628 Объявляет — std::ptrdiff_t l1, l2, l3;
2629 Вызывает internal::manage_caching_sizes(GetAction, &l1, &l2, &l3)
2630 Возвращает l3
```

<a id="sym-1795751"></a>

## Eigen::setCpuCacheSizes

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralBlockPanelKernel.h, строка 2638 · function

```
void Eigen::setCpuCacheSizes(std::ptrdiff_t l1,std::ptrdiff_t l2,std::ptrdiff_t l3)
```

Передаёт управление internal::manage_caching_sizes с аргументами SetAction, &l1, &l2, &l3. Сам вызов записан как отдельная инструкция.

AST · строки 2638–2641

```
2640 Вызывает internal::manage_caching_sizes(SetAction, &l1, &l2, &l3)
```

<a id="sym-1795752"></a>

## Eigen::internal::general_matrix_matrix_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 30 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::general_matrix_matrix_product::run(Index rows,Index cols,Index depth,const LhsScalar * lhs,Index lhsStride,const RhsScalar * rhs,Index rhsStride,ResScalar * res,Index resIncr,Index resStride,ResScalar alpha,level3_blocking<RhsScalar,LhsScalar> & blocking,GemmParallelInfo<Index> * info=0)
```

AST · строки 30–45

```
40 Вызывает general_matrix_matrix_product<Index, RhsScalar, RhsStorageOrder==RowMajor ? ColMajor : RowMajor, ConjugateRhs, LhsScalar, LhsStorageOrder==RowMajor ? ColMajor : RowMajor, ConjugateLhs, ColMajor,ResInnerStride> ::run(cols,rows,depth,rhs,rhsStride,lhs,lhsStride,res,resIncr,resStride,alpha,blocking,info)
```

<a id="sym-1795753"></a>

## Eigen::internal::general_matrix_matrix_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 61 · function

```
void Eigen::internal::general_matrix_matrix_product::run(Index rows,Index cols,Index depth,const LhsScalar * _lhs,Index lhsStride,const RhsScalar * _rhs,Index rhsStride,ResScalar * _res,Index resIncr,Index resStride,ResScalar alpha,level3_blocking<LhsScalar,RhsScalar> & blocking,GemmParallelInfo<Index> * info=0)
```

AST с фрагментами · строки 61–203

```
69 Операция — typedef const_blas_data_mapper<LhsScalar, Index, LhsStorageOrder> LhsMapper;
70 Операция — typedef const_blas_data_mapper<RhsScalar, Index, RhsStorageOrder> RhsMapper;
71 Операция — typedef blas_data_mapper<typename Traits::ResScalar, Index, ColMajor,Unaligned,ResInnerStride> ResMapper;
72 Объявляет — LhsMapper lhs(_lhs, lhsStride);
73 Объявляет — RhsMapper rhs(_rhs, rhsStride);
74 Объявляет — ResMapper res(_res, resStride, resIncr);
76 Объявляет — Index kc = blocking.kc();
77 Объявляет — Index mc = (std::min)(rows,blocking.mc());
78 Объявляет — Index nc = (std::min)(cols,blocking.nc());
80 Объявляет — gemm_pack_lhs<LhsScalar, Index, LhsMapper, Traits::mr, Traits::LhsProgress, typename Traits::LhsPacket4Packing, LhsStorageOrder> pack_lhs;
81 Объявляет — gemm_pack_rhs<RhsScalar, Index, RhsMapper, Traits::nr, RhsStorageOrder> pack_rhs;
82 Объявляет — gebp_kernel<LhsScalar, RhsScalar, Index, ResMapper, Traits::mr, Traits::nr, ConjugateLhs, ConjugateRhs> gebp;
84 Ветка препроцессора — #ifdef EIGEN_HAS_OPENMP
85   Если (info)
88     Объявляет — int tid = omp_get_thread_num();
89     Объявляет — int threads = omp_get_num_threads();
91     Объявляет — LhsScalar* blockA = blocking.blockA();
92     Вызывает eigen_internal_assert(blockA!=0)
94     Объявляет — std::size_t sizeB = kc*nc;
95     Вызывает ei_declare_aligned_stack_constructed_variable(RhsScalar, blockB, sizeB, 0)
98     Цикл — for(Index k=0; k<depth; k+=kc)
100       Объявляет — const Index actual_kc = (std::min)(k+kc,depth)-k;
104       Вызывает pack_rhs(blockB, rhs.getSubMapper(k,0), actual_kc, nc)
112       Цикл с условием — while(info[tid].users!=0)
113       Записывает в info[tid].users значение threads
115       Вызывает pack_lhs(blockA+info[tid].lhs_start*actual_kc, lhs.getSubMapper(info[tid].lhs_start,k), actual_kc, info[tid].lhs_length)
118       Записывает в info[tid].sync значение k
121       Цикл — for(int shift=0; shift<threads; ++shift)
123         Объявляет — int i = (tid+shift)%threads;
128         Если (shift>0)
129           Цикл с условием — while(info[i].sync!=k)
133         Вызывает gebp(res.getSubMapper(info[i].lhs_start, 0), blockA+info[i].lhs_start*actual_kc, blockB, info[i].lhs_length, actual_kc, nc, alpha)
137       Цикл — for(Index j=nc; j<cols; j+=nc)
139         Объявляет — const Index actual_nc = (std::min)(j+nc,cols)-j;
142         Вызывает pack_rhs(blockB, rhs.getSubMapper(k,j), actual_kc, actual_nc)
145         Вызывает gebp(res.getSubMapper(0, j), blockA, blockB, rows, actual_kc, actual_nc, alpha)
150       Цикл — for(Index i=0; i<threads; ++i)
150         Операция — 
151       Ветка препроцессора — #if !EIGEN_HAS_CXX11_ATOMIC
152         Операция — #pragma omp atomic
154       Обновляет info[i].users операцией -= с 1
157   Фрагмент с неоднозначным синтаксисом — else
160 Вызывает EIGEN_UNUSED_VARIABLE(info)
163 Объявляет — std::size_t sizeA = kc*mc;
164 Объявляет — std::size_t sizeB = kc*nc;
166 Вызывает ei_declare_aligned_stack_constructed_variable(LhsScalar, blockA, sizeA, blocking.blockA())
167 Вызывает ei_declare_aligned_stack_constructed_variable(RhsScalar, blockB, sizeB, blocking.blockB())
169 Объявляет — const bool pack_rhs_once = mc!=rows && kc==depth && nc==cols;
172 Цикл — for(Index i2=0; i2<rows; i2+=mc)
174   Объявляет — const Index actual_mc = (std::min)(i2+mc,rows)-i2;
176   Цикл — for(Index k2=0; k2<depth; k2+=kc)
178     Объявляет — const Index actual_kc = (std::min)(k2+kc,depth)-k2;
184     Вызывает pack_lhs(blockA, lhs.getSubMapper(i2,k2), actual_kc, actual_mc)
187     Цикл — for(Index j2=0; j2<cols; j2+=nc)
189       Объявляет — const Index actual_nc = (std::min)(j2+nc,cols)-j2;
194       Если ((!pack_rhs_once) || i2==0)
195         Вызывает pack_rhs(blockB, rhs.getSubMapper(k2,j2), actual_kc, actual_nc)
198       Вызывает gebp(res.getSubMapper(i2, j2), blockA, blockB, actual_mc, actual_kc, actual_nc, alpha)
```

<a id="sym-1795754"></a>

## Eigen::internal::gemm_functor::gemm_functor

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 215 · function

```
Eigen::internal::gemm_functor::gemm_functor(const Lhs & lhs,const Rhs & rhs,Dest & dest,const Scalar & actualAlpha,BlockingType & blocking)
```

AST · строки 215–217

```
216 Инициализирует — : m_lhs(lhs), m_rhs(rhs), m_dest(dest), m_actualAlpha(actualAlpha), m_blocking(blocking)
217 Пустое тело функции.
```

<a id="sym-1795755"></a>

## Eigen::internal::gemm_functor::initParallelSession

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 219 · function

```
void Eigen::internal::gemm_functor::initParallelSession(Index num_threads) const
```

AST · строки 219–223

```
221 Вызывает m_blocking.initParallel(m_lhs.rows(), m_rhs.cols(), m_lhs.cols(), num_threads)
222 Вызывает m_blocking.allocateA()
```

<a id="sym-1795756"></a>

## Eigen::internal::gemm_functor::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 225 · function

```
void Eigen::internal::gemm_functor::operator () (Index row,Index rows,Index col=0,Index cols=-1,GemmParallelInfo<Index> * info=0) const
```

AST · строки 225–235

```
227 Если (cols==-1)
228   Записывает в cols значение m_rhs.cols()
230 Вызывает Gemm::run(rows, cols, m_lhs.cols(), &m_lhs.coeffRef(row,0), m_lhs.outerStride(), &m_rhs.coeffRef(0,col), m_rhs.outerStride(), (Scalar*)&(m_dest.coeffRef(row,col)), m_dest.innerStride(), m_dest.outerStride(), m_actualAlpha, m_blocking, info)
```

<a id="sym-1795757"></a>

## Eigen::internal::level3_blocking::level3_blocking

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 266 · function

```
Eigen::internal::level3_blocking::level3_blocking()
```

AST · строки 266–268

```
267 Инициализирует — : m_blockA(0), m_blockB(0), m_mc(0), m_nc(0), m_kc(0)
268 Пустое тело функции.
```

<a id="sym-1795758"></a>

## Eigen::internal::level3_blocking::mc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 270 · function

```
Index Eigen::internal::level3_blocking::mc() const
```

AST · строки 270–270

```
270 Возвращает m_mc
```

<a id="sym-1795759"></a>

## Eigen::internal::level3_blocking::nc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 271 · function

```
Index Eigen::internal::level3_blocking::nc() const
```

AST · строки 271–271

```
271 Возвращает m_nc
```

<a id="sym-1795760"></a>

## Eigen::internal::level3_blocking::kc

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 272 · function

```
Index Eigen::internal::level3_blocking::kc() const
```

AST · строки 272–272

```
272 Возвращает m_kc
```

<a id="sym-1795761"></a>

## Eigen::internal::level3_blocking::blockA

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 274 · function

```
LhsScalar * Eigen::internal::level3_blocking::blockA()
```

AST · строки 274–274

```
274 Возвращает m_blockA
```

<a id="sym-1795762"></a>

## Eigen::internal::level3_blocking::blockB

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 275 · function

```
RhsScalar * Eigen::internal::level3_blocking::blockB()
```

AST · строки 275–275

```
275 Возвращает m_blockB
```

<a id="sym-1795763"></a>

## Eigen::internal::gemm_blocking_space::gemm_blocking_space

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 307 · function

```
Eigen::internal::gemm_blocking_space::gemm_blocking_space(Index,Index,Index,Index,bool)
```

AST · строки 307–319

```
309 Записывает в this->m_mc значение ActualRows
310 Записывает в this->m_nc значение ActualCols
311 Записывает в this->m_kc значение MaxDepth
312 Ветка препроцессора — #if EIGEN_MAX_STATIC_ALIGN_BYTES >= EIGEN_DEFAULT_ALIGN_BYTES
313   Записывает в this->m_blockA значение m_staticA
314   Записывает в this->m_blockB значение m_staticB
315   Ветка препроцессора — #else
316     Записывает в this->m_blockA значение reinterpret_cast<LhsScalar*>((internal::UIntPtr(m_staticA) + (EIGEN_DEFAULT_ALIGN_BYTES-1)) & ~std::size_t(EIGEN_DEFAULT_ALIGN_BYTES-1))
317     Записывает в this->m_blockB значение reinterpret_cast<RhsScalar*>((internal::UIntPtr(m_staticB) + (EIGEN_DEFAULT_ALIGN_BYTES-1)) & ~std::size_t(EIGEN_DEFAULT_ALIGN_BYTES-1))
```

<a id="sym-1795764"></a>

## Eigen::internal::gemm_blocking_space::initParallel

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 321 · function

```
void Eigen::internal::gemm_blocking_space::initParallel(Index,Index,Index,Index)
```

AST · строки 321–322

```
322 Пустое тело функции.
```

<a id="sym-1795765"></a>

## Eigen::internal::gemm_blocking_space::allocateA

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 324 · function

```
void Eigen::internal::gemm_blocking_space::allocateA()
```

AST · строки 324–324

```
324 Пустое тело функции.
```

<a id="sym-1795766"></a>

## Eigen::internal::gemm_blocking_space::allocateB

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 325 · function

```
void Eigen::internal::gemm_blocking_space::allocateB()
```

AST · строки 325–325

```
325 Пустое тело функции.
```

<a id="sym-1795767"></a>

## Eigen::internal::gemm_blocking_space::allocateAll

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 326 · function

```
void Eigen::internal::gemm_blocking_space::allocateAll()
```

AST · строки 326–326

```
326 Пустое тело функции.
```

<a id="sym-1795768"></a>

## Eigen::internal::gemm_blocking_space::gemm_blocking_space

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 347 · function

```
Eigen::internal::gemm_blocking_space::gemm_blocking_space(Index rows,Index cols,Index depth,Index num_threads,bool l3_blocking)
```

AST · строки 347–365

```
349 Записывает в this->m_mc значение Transpose ? cols : rows
350 Записывает в this->m_nc значение Transpose ? rows : cols
351 Записывает в this->m_kc значение depth
353 Если (l3_blocking)
355   Вызывает computeProductBlockingSizes<LhsScalar,RhsScalar,KcFactor>(this->m_kc, this->m_mc, this->m_nc, num_threads)
357 Иначе
359   Объявляет — Index n = this->m_nc;
360   Вызывает computeProductBlockingSizes<LhsScalar,RhsScalar,KcFactor>(this->m_kc, this->m_mc, n, num_threads)
363 Записывает в m_sizeA значение this->m_mc * this->m_kc
364 Записывает в m_sizeB значение this->m_kc * this->m_nc
```

<a id="sym-1795769"></a>

## Eigen::internal::gemm_blocking_space::initParallel

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 367 · function

```
void Eigen::internal::gemm_blocking_space::initParallel(Index rows,Index cols,Index depth,Index num_threads)
```

AST · строки 367–378

```
369 Записывает в this->m_mc значение Transpose ? cols : rows
370 Записывает в this->m_nc значение Transpose ? rows : cols
371 Записывает в this->m_kc значение depth
373 Вызывает eigen_internal_assert(this->m_blockA==0 && this->m_blockB==0)
374 Объявляет — Index m = this->m_mc;
375 Вызывает computeProductBlockingSizes<LhsScalar,RhsScalar,KcFactor>(this->m_kc, m, this->m_nc, num_threads)
376 Записывает в m_sizeA значение this->m_mc * this->m_kc
377 Записывает в m_sizeB значение this->m_kc * this->m_nc
```

<a id="sym-1795770"></a>

## Eigen::internal::gemm_blocking_space::allocateA

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 380 · function

```
void Eigen::internal::gemm_blocking_space::allocateA()
```

AST · строки 380–384

```
382 Если (this->m_blockA==0)
383   Записывает в this->m_blockA значение aligned_new<LhsScalar>(m_sizeA)
```

<a id="sym-1795771"></a>

## Eigen::internal::gemm_blocking_space::allocateB

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 386 · function

```
void Eigen::internal::gemm_blocking_space::allocateB()
```

AST · строки 386–390

```
388 Если (this->m_blockB==0)
389   Записывает в this->m_blockB значение aligned_new<RhsScalar>(m_sizeB)
```

<a id="sym-1795772"></a>

## Eigen::internal::gemm_blocking_space::allocateAll

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 392 · function

```
void Eigen::internal::gemm_blocking_space::allocateAll()
```

AST · строки 392–396

```
394 Вызывает allocateA()
395 Вызывает allocateB()
```

<a id="sym-1795773"></a>

## Eigen::internal::gemm_blocking_space::~gemm_blocking_space

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 398 · function

```
Eigen::internal::gemm_blocking_space::~gemm_blocking_space()
```

AST · строки 398–402

```
400 Вызывает aligned_delete(this->m_blockA, m_sizeA)
401 Вызывает aligned_delete(this->m_blockB, m_sizeB)
```

<a id="sym-1795774"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 432 · function

```
void Eigen::internal::generic_product_impl::evalTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 432–447

```
440 Если ((rhs.rows()+dst.rows()+dst.cols())<EIGEN_GEMM_TO_COEFFBASED_THRESHOLD && rhs.rows()>0)
441   Вызывает lazyproduct::eval_dynamic(dst, lhs, rhs, internal::assign_op<typename Dst::Scalar,Scalar>())
442 Иначе
444   Вызывает dst.setZero()
445   Вызывает scaleAndAddTo(dst, lhs, rhs, Scalar(1))
```

<a id="sym-1795775"></a>

## Eigen::internal::generic_product_impl::addTo

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 450 · function

```
void Eigen::internal::generic_product_impl::addTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 450–456

```
452 Если ((rhs.rows()+dst.rows()+dst.cols())<EIGEN_GEMM_TO_COEFFBASED_THRESHOLD && rhs.rows()>0)
453   Вызывает lazyproduct::eval_dynamic(dst, lhs, rhs, internal::add_assign_op<typename Dst::Scalar,Scalar>())
454 Иначе
455   Вызывает scaleAndAddTo(dst,lhs, rhs, Scalar(1))
```

<a id="sym-1795776"></a>

## Eigen::internal::generic_product_impl::subTo

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 459 · function

```
void Eigen::internal::generic_product_impl::subTo(Dst & dst,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 459–465

```
461 Если ((rhs.rows()+dst.rows()+dst.cols())<EIGEN_GEMM_TO_COEFFBASED_THRESHOLD && rhs.rows()>0)
462   Вызывает lazyproduct::eval_dynamic(dst, lhs, rhs, internal::sub_assign_op<typename Dst::Scalar,Scalar>())
463 Иначе
464   Вызывает scaleAndAddTo(dst, lhs, rhs, Scalar(-1))
```

<a id="sym-1795777"></a>

## Eigen::internal::generic_product_impl::scaleAndAddTo

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrix.h, строка 468 · function

```
void Eigen::internal::generic_product_impl::scaleAndAddTo(Dest & dst,const Lhs & a_lhs,const Rhs & a_rhs,const Scalar & alpha)
```

AST · строки 468–510

```
470 Вызывает eigen_assert(dst.rows()==a_lhs.rows() && dst.cols()==a_rhs.cols())
471 Если (a_lhs.cols()==0 || a_lhs.rows()==0 || a_rhs.cols()==0)
472   Завершает вызов без значения
474 Если (dst.cols() == 1)
477   Объявляет — typename Dest::ColXpr dst_vec(dst.col(0));
478   Возвращает internal::generic_product_impl<Lhs,typename Rhs::ConstColXpr,DenseShape,DenseShape,GemvProduct> ::scaleAndAddTo(dst_vec, a_lhs, a_rhs.col(0), alpha)
481 Иначе
481   Если (dst.rows() == 1)
484     Объявляет — typename Dest::RowXpr dst_vec(dst.row(0));
485     Возвращает internal::generic_product_impl<typename Lhs::ConstRowXpr,Rhs,DenseShape,DenseShape,GemvProduct> ::scaleAndAddTo(dst_vec, a_lhs.row(0), a_rhs, alpha)
489 Объявляет — typename internal::add_const_on_value_type<ActualLhsType>::type lhs = LhsBlasTraits::extract(a_lhs);
490 Объявляет — typename internal::add_const_on_value_type<ActualRhsType>::type rhs = RhsBlasTraits::extract(a_rhs);
492 Объявляет — Scalar actualAlpha = combine_scalar_factors(alpha, a_lhs, a_rhs);
494 Операция — typedef internal::gemm_blocking_space<(Dest::Flags&RowMajorBit) ? RowMajor : ColMajor,LhsScalar,RhsScalar, Dest::MaxRowsAtCompileTime,Dest::MaxColsAtCompileTime,MaxDepthAtCompileTime> BlockingType;
497 Операция — typedef internal::gemm_functor< Scalar, Index, internal::general_matrix_matrix_product< Index, LhsScalar, (ActualLhsTypeCleaned::Flags&RowMajorBit) ? RowMajor : ColMajor, bool(LhsBlasTraits::NeedToConjugate), RhsScalar, (ActualRhsTypeCleaned::Flags&RowMajorBit) ? RowMajor : ColMajor, bool(RhsBlasTraits::NeedToConjugate), (Dest::Flags&RowMajorBit) ? RowMajor : ColMajor, Dest::InnerStrideAtCompileTime>, ActualLhsTypeCleaned, ActualRhsTypeCleaned, Dest, BlockingType> GemmFunctor;
507 Объявляет — BlockingType blocking(dst.rows(), dst.cols(), lhs.cols(), 1, true);
508 Вызывает internal::parallelize_gemm<(Dest::MaxRowsAtCompileTime>32 || Dest::MaxRowsAtCompileTime==Dynamic)> (GemmFunctor(lhs, rhs, dst, actualAlpha, blocking), a_lhs.rows(), a_rhs.cols(), a_lhs.cols(), Dest::Flags&RowMajorBit)
```

<a id="sym-1795778"></a>

## Eigen::internal::general_matrix_matrix_triangular_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrixTriangular.h, строка 45 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::general_matrix_matrix_triangular_product::run(Index size,Index depth,const LhsScalar * lhs,Index lhsStride,const RhsScalar * rhs,Index rhsStride,ResScalar * res,Index resIncr,Index resStride,const ResScalar & alpha,level3_blocking<RhsScalar,LhsScalar> & blocking)
```

AST · строки 45–54

```
49 Вызывает general_matrix_matrix_triangular_product<Index, RhsScalar, RhsStorageOrder==RowMajor ? ColMajor : RowMajor, ConjugateRhs, LhsScalar, LhsStorageOrder==RowMajor ? ColMajor : RowMajor, ConjugateLhs, ColMajor, ResInnerStride, UpLo==Lower?Upper:Lower> ::run(size,depth,rhs,rhsStride,lhs,lhsStride,res,resIncr,resStride,alpha,blocking)
```

<a id="sym-1795779"></a>

## Eigen::internal::general_matrix_matrix_triangular_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrixTriangular.h, строка 63 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::general_matrix_matrix_triangular_product::run(Index size,Index depth,const LhsScalar * _lhs,Index lhsStride,const RhsScalar * _rhs,Index rhsStride,ResScalar * _res,Index resIncr,Index resStride,const ResScalar & alpha,level3_blocking<LhsScalar,RhsScalar> & blocking)
```

AST · строки 63–126

```
68 Операция — typedef gebp_traits<LhsScalar,RhsScalar> Traits;
70 Операция — typedef const_blas_data_mapper<LhsScalar, Index, LhsStorageOrder> LhsMapper;
71 Операция — typedef const_blas_data_mapper<RhsScalar, Index, RhsStorageOrder> RhsMapper;
72 Операция — typedef blas_data_mapper<typename Traits::ResScalar, Index, ColMajor, Unaligned, ResInnerStride> ResMapper;
73 Объявляет — LhsMapper lhs(_lhs,lhsStride);
74 Объявляет — RhsMapper rhs(_rhs,rhsStride);
75 Объявляет — ResMapper res(_res, resStride, resIncr);
77 Объявляет — Index kc = blocking.kc();
78 Объявляет — Index mc = (std::min)(size,blocking.mc());
81 Если (mc > Traits::nr)
82   Записывает в mc значение (mc/Traits::nr)*Traits::nr
84 Объявляет — std::size_t sizeA = kc*mc;
85 Объявляет — std::size_t sizeB = kc*size;
87 Вызывает ei_declare_aligned_stack_constructed_variable(LhsScalar, blockA, sizeA, blocking.blockA())
88 Вызывает ei_declare_aligned_stack_constructed_variable(RhsScalar, blockB, sizeB, blocking.blockB())
90 Объявляет — gemm_pack_lhs<LhsScalar, Index, LhsMapper, Traits::mr, Traits::LhsProgress, typename Traits::LhsPacket4Packing, LhsStorageOrder> pack_lhs;
91 Объявляет — gemm_pack_rhs<RhsScalar, Index, RhsMapper, Traits::nr, RhsStorageOrder> pack_rhs;
92 Объявляет — gebp_kernel<LhsScalar, RhsScalar, Index, ResMapper, Traits::mr, Traits::nr, ConjugateLhs, ConjugateRhs> gebp;
93 Объявляет — tribb_kernel<LhsScalar, RhsScalar, Index, Traits::mr, Traits::nr, ConjugateLhs, ConjugateRhs, ResInnerStride, UpLo> sybb;
95 Цикл — for(Index k2=0; k2<depth; k2+=kc)
97   Объявляет — const Index actual_kc = (std::min)(k2+kc,depth)-k2;
100   Вызывает pack_rhs(blockB, rhs.getSubMapper(k2,0), actual_kc, size)
102   Цикл — for(Index i2=0; i2<size; i2+=mc)
104     Объявляет — const Index actual_mc = (std::min)(i2+mc,size)-i2;
106     Вызывает pack_lhs(blockA, lhs.getSubMapper(i2, k2), actual_kc, actual_mc)
112     Если (UpLo==Lower)
113       Вызывает gebp(res.getSubMapper(i2, 0), blockA, blockB, actual_mc, actual_kc, (std::min)(size,i2), alpha, -1, -1, 0, 0)
116     Вызывает sybb(_res+resStride*i2 + resIncr*i2, resIncr, resStride, blockA, blockB + actual_kc*i2, actual_mc, actual_kc, alpha)
118     Если (UpLo==Upper)
120       Объявляет — Index j2 = i2+actual_mc;
121       Вызывает gebp(res.getSubMapper(i2, j2), blockA, blockB+actual_kc*j2, actual_mc, actual_kc, (std::max)(Index(0), size-j2), alpha, -1, -1, 0, 0)
```

<a id="sym-1795780"></a>

## Eigen::internal::tribb_kernel::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrixTriangular.h, строка 147 · function

```
void Eigen::internal::tribb_kernel::operator ()(ResScalar * _res,Index resIncr,Index resStride,const LhsScalar * blockA,const RhsScalar * blockB,Index size,Index depth,const ResScalar & alpha)
```

AST · строки 147–193

```
149 Операция — typedef blas_data_mapper<ResScalar, Index, ColMajor, Unaligned, ResInnerStride> ResMapper;
150 Операция — typedef blas_data_mapper<ResScalar, Index, ColMajor, Unaligned> BufferMapper;
151 Объявляет — ResMapper res(_res, resStride, resIncr);
152 Объявляет — gebp_kernel<LhsScalar, RhsScalar, Index, ResMapper, mr, nr, ConjLhs, ConjRhs> gebp_kernel1;
153 Объявляет — gebp_kernel<LhsScalar, RhsScalar, Index, BufferMapper, mr, nr, ConjLhs, ConjRhs> gebp_kernel2;
155 Объявляет — Matrix<ResScalar,BlockSize,BlockSize,ColMajor> buffer((internal::constructor_without_unaligned_array_assert()));
159 Цикл — for (Index j=0; j<size; j+=BlockSize)
161   Объявляет — Index actualBlockSize = std::min<Index>(BlockSize,size - j);
162   Объявляет — const RhsScalar* actual_b = blockB+j*depth;
164   Если (UpLo==Upper)
165     Вызывает gebp_kernel1(res.getSubMapper(0, j), blockA, actual_b, j, depth, actualBlockSize, alpha, -1, -1, 0, 0)
170   Объявляет — Index i = j;
171   Вызывает buffer.setZero()
173   Вызывает gebp_kernel2(BufferMapper(buffer.data(), BlockSize), blockA+depth*i, actual_b, actualBlockSize, depth, actualBlockSize, alpha, -1, -1, 0, 0)
177   Цикл — for(Index j1=0; j1<actualBlockSize; ++j1)
179     Объявляет — typename ResMapper::LinearMapper r = res.getLinearMapper(i,j+j1);
180     Цикл — for(Index i1=UpLo==Lower ? j1 : 0; UpLo==Lower ? i1<actualBlockSize : i1<=j1; ++i1)
182       Обновляет r(i1) операцией += с buffer(i1,j1)
186   Если (UpLo==Lower)
188     Объявляет — Index i = j+actualBlockSize;
189     Вызывает gebp_kernel1(res.getSubMapper(i, j), blockA+depth*i, actual_b, size-i, depth, actualBlockSize, alpha, -1, -1, 0, 0)
```

<a id="sym-1795781"></a>

## Eigen::general_product_to_triangular_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrixTriangular.h, строка 207 · function

```
void Eigen::general_product_to_triangular_selector::run(MatrixType & mat,const ProductType & prod,const typename MatrixType::Scalar & alpha,bool beta)
```

AST · строки 207–249

```
209 Операция — typedef typename MatrixType::Scalar Scalar;
211 Операция — typedef typename internal::remove_all<typename ProductType::LhsNested>::type Lhs;
212 Операция — typedef internal::blas_traits<Lhs> LhsBlasTraits;
213 Операция — typedef typename LhsBlasTraits::DirectLinearAccessType ActualLhs;
214 Операция — typedef typename internal::remove_all<ActualLhs>::type _ActualLhs;
215 Объявляет — typename internal::add_const_on_value_type<ActualLhs>::type actualLhs = LhsBlasTraits::extract(prod.lhs());
217 Операция — typedef typename internal::remove_all<typename ProductType::RhsNested>::type Rhs;
218 Операция — typedef internal::blas_traits<Rhs> RhsBlasTraits;
219 Операция — typedef typename RhsBlasTraits::DirectLinearAccessType ActualRhs;
220 Операция — typedef typename internal::remove_all<ActualRhs>::type _ActualRhs;
221 Объявляет — typename internal::add_const_on_value_type<ActualRhs>::type actualRhs = RhsBlasTraits::extract(prod.rhs());
223 Объявляет — Scalar actualAlpha = alpha * LhsBlasTraits::extractScalarFactor(prod.lhs().derived()) * RhsBlasTraits::extractScalarFactor(prod.rhs().derived());
225 Если (!beta)
226   Вызывает mat.template triangularView<UpLo>().setZero()
228 Операция — enum { StorageOrder = (internal::traits<MatrixType>::Flags&RowMajorBit) ? RowMajor : ColMajor, UseLhsDirectly = _ActualLhs::InnerStrideAtCompileTime==1, UseRhsDirectly = _ActualRhs::InnerStrideAtCompileTime==1 }
234 Объявляет — internal::gemv_static_vector_if<Scalar,Lhs::SizeAtCompileTime,Lhs::MaxSizeAtCompileTime,!UseLhsDirectly> static_lhs;
235 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, actualLhsPtr, actualLhs.size(), (UseLhsDirectly ? const_cast<Scalar*>(actualLhs.data()) : static_lhs.data()))
237 Если (!UseLhsDirectly)
237   Записывает в Map<typename _ActualLhs::PlainObject>(actualLhsPtr, actualLhs.size()) значение actualLhs
239 Объявляет — internal::gemv_static_vector_if<Scalar,Rhs::SizeAtCompileTime,Rhs::MaxSizeAtCompileTime,!UseRhsDirectly> static_rhs;
240 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, actualRhsPtr, actualRhs.size(), (UseRhsDirectly ? const_cast<Scalar*>(actualRhs.data()) : static_rhs.data()))
242 Если (!UseRhsDirectly)
242   Записывает в Map<typename _ActualRhs::PlainObject>(actualRhsPtr, actualRhs.size()) значение actualRhs
245 Вызывает selfadjoint_rank1_update<Scalar,Index,StorageOrder,UpLo, LhsBlasTraits::NeedToConjugate && NumTraits<Scalar>::IsComplex, RhsBlasTraits::NeedToConjugate && NumTraits<Scalar>::IsComplex> ::run(actualLhs.size(), mat.data(), mat.outerStride(), actualLhsPtr, actualRhsPtr, actualAlpha)
```

<a id="sym-1795782"></a>

## Eigen::general_product_to_triangular_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrixTriangular.h, строка 255 · function

```
void Eigen::general_product_to_triangular_selector::run(MatrixType & mat,const ProductType & prod,const typename MatrixType::Scalar & alpha,bool beta)
```

AST · строки 255–300

```
257 Операция — typedef typename internal::remove_all<typename ProductType::LhsNested>::type Lhs;
258 Операция — typedef internal::blas_traits<Lhs> LhsBlasTraits;
259 Операция — typedef typename LhsBlasTraits::DirectLinearAccessType ActualLhs;
260 Операция — typedef typename internal::remove_all<ActualLhs>::type _ActualLhs;
261 Объявляет — typename internal::add_const_on_value_type<ActualLhs>::type actualLhs = LhsBlasTraits::extract(prod.lhs());
263 Операция — typedef typename internal::remove_all<typename ProductType::RhsNested>::type Rhs;
264 Операция — typedef internal::blas_traits<Rhs> RhsBlasTraits;
265 Операция — typedef typename RhsBlasTraits::DirectLinearAccessType ActualRhs;
266 Операция — typedef typename internal::remove_all<ActualRhs>::type _ActualRhs;
267 Объявляет — typename internal::add_const_on_value_type<ActualRhs>::type actualRhs = RhsBlasTraits::extract(prod.rhs());
269 Объявляет — typename ProductType::Scalar actualAlpha = alpha * LhsBlasTraits::extractScalarFactor(prod.lhs().derived()) * RhsBlasTraits::extractScalarFactor(prod.rhs().derived());
271 Если (!beta)
272   Вызывает mat.template triangularView<UpLo>().setZero()
274 Операция — enum { IsRowMajor = (internal::traits<MatrixType>::Flags&RowMajorBit) ? 1 : 0, LhsIsRowMajor = _ActualLhs::Flags&RowMajorBit ? 1 : 0, RhsIsRowMajor = _ActualRhs::Flags&RowMajorBit ? 1 : 0, SkipDiag = (UpLo&(UnitDiag|ZeroDiag))!=0 }
281 Объявляет — Index size = mat.cols();
282 Если (SkipDiag)
283   Операция — size--
284 Объявляет — Index depth = actualLhs.cols();
286 Операция — typedef internal::gemm_blocking_space<IsRowMajor ? RowMajor : ColMajor,typename Lhs::Scalar,typename Rhs::Scalar, MatrixType::MaxColsAtCompileTime, MatrixType::MaxColsAtCompileTime, _ActualRhs::MaxColsAtCompileTime> BlockingType;
289 Объявляет — BlockingType blocking(size, size, depth, 1, false);
291 Вызывает internal::general_matrix_matrix_triangular_product<Index, typename Lhs::Scalar, LhsIsRowMajor ? RowMajor : ColMajor, LhsBlasTraits::NeedToConjugate, typename Rhs::Scalar, RhsIsRowMajor ? RowMajor : ColMajor, RhsBlasTraits::NeedToConjugate, IsRowMajor ? RowMajor : ColMajor, MatrixType::InnerStrideAtCompileTime, UpLo&(Lower|Upper)> ::run(size, depth, &actualLhs.coeffRef(SkipDiag&&(UpLo&Lower)==Lower ? 1 : 0,0), actualLhs.outerStride(), &actualRhs.coeffRef(0,SkipDiag&&(UpLo&Upper)==Upper ? 1 : 0), actualRhs.outerStride(), mat.data() + (SkipDiag ? (bool(IsRowMajor) != ((UpLo&Lower)==Lower) ? mat.innerStride() : mat.outerStride() ) : 0), mat.innerStride(), mat.outerStride(), actualAlpha, blocking)
```

<a id="sym-1795783"></a>

## Eigen::TriangularViewImpl::_assignProduct

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixMatrixTriangular.h, строка 305 · function

```
EIGEN_DEVICE_FUNC TriangularView<MatrixType,UpLo> & Eigen::TriangularViewImpl::_assignProduct(const ProductType & prod,const Scalar & alpha,bool beta)
```

Границы Ctags · строки 305–313

```
307 Вызывает EIGEN_STATIC_ASSERT((UpLo&UnitDiag)==0, WRITING_TO_TRIANGULAR_PART_WITH_UNIT_DIAGONAL_IS_NOT_SUPPORTED)
308 Вызывает eigen_assert(derived().nestedExpression().rows() == prod.rows() && derived().cols() == prod.cols())
310 Вызывает general_product_to_triangular_selector<MatrixType, ProductType, UpLo, internal::traits<ProductType>::InnerSize==1>::run(derived().nestedExpression().const_cast_derived(), prod, alpha, beta)
312 Возвращает derived()
```

<a id="sym-1795784"></a>

## Eigen::internal::gemv_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixVector.h, строка 44 · prototype

```
Eigen::internal::gemv_traits::PACKET_DECL_COND_PREFIX(_,Lhs,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795785"></a>

## Eigen::internal::gemv_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixVector.h, строка 45 · prototype

```
Eigen::internal::gemv_traits::PACKET_DECL_COND_PREFIX(_,Rhs,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795786"></a>

## Eigen::internal::gemv_traits::PACKET_DECL_COND_PREFIX

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixVector.h, строка 46 · prototype

```
Eigen::internal::gemv_traits::PACKET_DECL_COND_PREFIX(_,Res,_PacketSize)
```

[Одноимённые определения макроса](macros.md#macro-1624)

<a id="sym-1795787"></a>

## Eigen::internal::general_matrix_vector_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixVector.h, строка 99 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_DONT_INLINE void Eigen::internal::general_matrix_vector_product::run(Index rows,Index cols,const LhsMapper & lhs,const RhsMapper & rhs,ResScalar * res,Index resIncr,RhsScalar alpha)
```

[Разбор связанной реализации](symbols-1796.md#sym-1795788)

<a id="sym-1795788"></a>

## Eigen::internal::general_matrix_vector_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixVector.h, строка 108 · function

```
EIGEN_DEVICE_FUNC EIGEN_DONT_INLINE void Eigen::internal::general_matrix_vector_product::run(Index rows,Index cols,const LhsMapper & alhs,const RhsMapper & rhs,ResScalar * res,Index resIncr,RhsScalar alpha)
```

AST · строки 108–285

```
115 Вызывает EIGEN_UNUSED_VARIABLE(resIncr)
116 Вызывает eigen_internal_assert(resIncr==1)
120 Объявляет — LhsMapper lhs(alhs);
122 Объявляет — conj_helper<LhsScalar,RhsScalar,ConjugateLhs,ConjugateRhs> cj;
123 Объявляет — conj_helper<LhsPacket,RhsPacket,ConjugateLhs,ConjugateRhs> pcj;
124 Объявляет — conj_helper<LhsPacketHalf,RhsPacketHalf,ConjugateLhs,ConjugateRhs> pcj_half;
125 Объявляет — conj_helper<LhsPacketQuarter,RhsPacketQuarter,ConjugateLhs,ConjugateRhs> pcj_quarter;
127 Объявляет — const Index lhsStride = lhs.stride();
129 Операция — enum { LhsAlignment = Unaligned, ResPacketSize = Traits::ResPacketSize, ResPacketSizeHalf = HalfTraits::ResPacketSize, ResPacketSizeQuarter = QuarterTraits::ResPacketSize, LhsPacketSize = Traits::LhsPacketSize, HasHalf = (int)ResPacketSizeHalf < (int)ResPacketSize, HasQuarter = (int)ResPacketSizeQuarter < (int)ResPacketSizeHalf }
138 Объявляет — const Index n8 = rows-8*ResPacketSize+1;
139 Объявляет — const Index n4 = rows-4*ResPacketSize+1;
140 Объявляет — const Index n3 = rows-3*ResPacketSize+1;
141 Объявляет — const Index n2 = rows-2*ResPacketSize+1;
142 Объявляет — const Index n1 = rows-1*ResPacketSize+1;
143 Объявляет — const Index n_half = rows-1*ResPacketSizeHalf+1;
144 Объявляет — const Index n_quarter = rows-1*ResPacketSizeQuarter+1;
147 Объявляет — const Index block_cols = cols<128 ? cols : (lhsStride*sizeof(LhsScalar)<32000?16:4);
148 Объявляет — ResPacket palpha = pset1<ResPacket>(alpha);
149 Объявляет — ResPacketHalf palpha_half = pset1<ResPacketHalf>(alpha);
150 Объявляет — ResPacketQuarter palpha_quarter = pset1<ResPacketQuarter>(alpha);
152 Цикл — for(Index j2=0; j2<cols; j2+=block_cols)
154   Объявляет — Index jend = numext::mini(j2+block_cols,cols);
155   Объявляет — Index i=0;
156   Цикл — for(; i<n8; i+=ResPacketSize*8)
158     Объявляет — ResPacket c0 = pset1<ResPacket>(ResScalar(0)), c1 = pset1<ResPacket>(ResScalar(0)), c2 = pset1<ResPacket>(ResScalar(0)), c3 = pset1<ResPacket>(ResScalar(0)), c4 = pset1<ResPacket>(ResScalar(0)), c5 = pset1<ResPacket>(ResScalar(0)), c6 = pset1<ResPacket>(ResScalar(0)), c7 = pset1<ResPacket>(ResScalar(0));
167     Цикл — for(Index j=j2; j<jend; j+=1)
169       Объявляет — RhsPacket b0 = pset1<RhsPacket>(rhs(j,0));
170       Записывает в c0 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*0,j),b0,c0)
171       Записывает в c1 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*1,j),b0,c1)
172       Записывает в c2 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*2,j),b0,c2)
173       Записывает в c3 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*3,j),b0,c3)
174       Записывает в c4 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*4,j),b0,c4)
175       Записывает в c5 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*5,j),b0,c5)
176       Записывает в c6 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*6,j),b0,c6)
177       Записывает в c7 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*7,j),b0,c7)
179     Вызывает pstoreu(res+i+ResPacketSize*0, pmadd(c0,palpha,ploadu<ResPacket>(res+i+ResPacketSize*0)))
180     Вызывает pstoreu(res+i+ResPacketSize*1, pmadd(c1,palpha,ploadu<ResPacket>(res+i+ResPacketSize*1)))
181     Вызывает pstoreu(res+i+ResPacketSize*2, pmadd(c2,palpha,ploadu<ResPacket>(res+i+ResPacketSize*2)))
182     Вызывает pstoreu(res+i+ResPacketSize*3, pmadd(c3,palpha,ploadu<ResPacket>(res+i+ResPacketSize*3)))
183     Вызывает pstoreu(res+i+ResPacketSize*4, pmadd(c4,palpha,ploadu<ResPacket>(res+i+ResPacketSize*4)))
184     Вызывает pstoreu(res+i+ResPacketSize*5, pmadd(c5,palpha,ploadu<ResPacket>(res+i+ResPacketSize*5)))
185     Вызывает pstoreu(res+i+ResPacketSize*6, pmadd(c6,palpha,ploadu<ResPacket>(res+i+ResPacketSize*6)))
186     Вызывает pstoreu(res+i+ResPacketSize*7, pmadd(c7,palpha,ploadu<ResPacket>(res+i+ResPacketSize*7)))
188   Если (i<n4)
190     Объявляет — ResPacket c0 = pset1<ResPacket>(ResScalar(0)), c1 = pset1<ResPacket>(ResScalar(0)), c2 = pset1<ResPacket>(ResScalar(0)), c3 = pset1<ResPacket>(ResScalar(0));
195     Цикл — for(Index j=j2; j<jend; j+=1)
197       Объявляет — RhsPacket b0 = pset1<RhsPacket>(rhs(j,0));
198       Записывает в c0 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*0,j),b0,c0)
199       Записывает в c1 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*1,j),b0,c1)
200       Записывает в c2 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*2,j),b0,c2)
201       Записывает в c3 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*3,j),b0,c3)
203     Вызывает pstoreu(res+i+ResPacketSize*0, pmadd(c0,palpha,ploadu<ResPacket>(res+i+ResPacketSize*0)))
204     Вызывает pstoreu(res+i+ResPacketSize*1, pmadd(c1,palpha,ploadu<ResPacket>(res+i+ResPacketSize*1)))
205     Вызывает pstoreu(res+i+ResPacketSize*2, pmadd(c2,palpha,ploadu<ResPacket>(res+i+ResPacketSize*2)))
206     Вызывает pstoreu(res+i+ResPacketSize*3, pmadd(c3,palpha,ploadu<ResPacket>(res+i+ResPacketSize*3)))
208     Обновляет i операцией += с ResPacketSize*4
210   Если (i<n3)
212     Объявляет — ResPacket c0 = pset1<ResPacket>(ResScalar(0)), c1 = pset1<ResPacket>(ResScalar(0)), c2 = pset1<ResPacket>(ResScalar(0));
216     Цикл — for(Index j=j2; j<jend; j+=1)
218       Объявляет — RhsPacket b0 = pset1<RhsPacket>(rhs(j,0));
219       Записывает в c0 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*0,j),b0,c0)
220       Записывает в c1 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*1,j),b0,c1)
221       Записывает в c2 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*2,j),b0,c2)
223     Вызывает pstoreu(res+i+ResPacketSize*0, pmadd(c0,palpha,ploadu<ResPacket>(res+i+ResPacketSize*0)))
224     Вызывает pstoreu(res+i+ResPacketSize*1, pmadd(c1,palpha,ploadu<ResPacket>(res+i+ResPacketSize*1)))
225     Вызывает pstoreu(res+i+ResPacketSize*2, pmadd(c2,palpha,ploadu<ResPacket>(res+i+ResPacketSize*2)))
227     Обновляет i операцией += с ResPacketSize*3
229   Если (i<n2)
231     Объявляет — ResPacket c0 = pset1<ResPacket>(ResScalar(0)), c1 = pset1<ResPacket>(ResScalar(0));
234     Цикл — for(Index j=j2; j<jend; j+=1)
236       Объявляет — RhsPacket b0 = pset1<RhsPacket>(rhs(j,0));
237       Записывает в c0 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*0,j),b0,c0)
238       Записывает в c1 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+LhsPacketSize*1,j),b0,c1)
240     Вызывает pstoreu(res+i+ResPacketSize*0, pmadd(c0,palpha,ploadu<ResPacket>(res+i+ResPacketSize*0)))
241     Вызывает pstoreu(res+i+ResPacketSize*1, pmadd(c1,palpha,ploadu<ResPacket>(res+i+ResPacketSize*1)))
242     Обновляет i операцией += с ResPacketSize*2
244   Если (i<n1)
246     Объявляет — ResPacket c0 = pset1<ResPacket>(ResScalar(0));
247     Цикл — for(Index j=j2; j<jend; j+=1)
249       Объявляет — RhsPacket b0 = pset1<RhsPacket>(rhs(j,0));
250       Записывает в c0 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+0,j),b0,c0)
252     Вызывает pstoreu(res+i+ResPacketSize*0, pmadd(c0,palpha,ploadu<ResPacket>(res+i+ResPacketSize*0)))
253     Обновляет i операцией += с ResPacketSize
255   Если (HasHalf && i<n_half)
257     Объявляет — ResPacketHalf c0 = pset1<ResPacketHalf>(ResScalar(0));
258     Цикл — for(Index j=j2; j<jend; j+=1)
260       Объявляет — RhsPacketHalf b0 = pset1<RhsPacketHalf>(rhs(j,0));
261       Записывает в c0 значение pcj_half.pmadd(lhs.template load<LhsPacketHalf,LhsAlignment>(i+0,j),b0,c0)
263     Вызывает pstoreu(res+i+ResPacketSizeHalf*0, pmadd(c0,palpha_half,ploadu<ResPacketHalf>(res+i+ResPacketSizeHalf*0)))
264     Обновляет i операцией += с ResPacketSizeHalf
266   Если (HasQuarter && i<n_quarter)
268     Объявляет — ResPacketQuarter c0 = pset1<ResPacketQuarter>(ResScalar(0));
269     Цикл — for(Index j=j2; j<jend; j+=1)
271       Объявляет — RhsPacketQuarter b0 = pset1<RhsPacketQuarter>(rhs(j,0));
272       Записывает в c0 значение pcj_quarter.pmadd(lhs.template load<LhsPacketQuarter,LhsAlignment>(i+0,j),b0,c0)
274     Вызывает pstoreu(res+i+ResPacketSizeQuarter*0, pmadd(c0,palpha_quarter,ploadu<ResPacketQuarter>(res+i+ResPacketSizeQuarter*0)))
275     Обновляет i операцией += с ResPacketSizeQuarter
277   Цикл — for(;i<rows;++i)
279     Объявляет — ResScalar c0(0);
280     Цикл — for(Index j=j2; j<jend; j+=1)
281       Обновляет c0 операцией += с cj.pmul(lhs(i,j), rhs(j,0))
282     Обновляет res[i] операцией += с alpha*c0
```

<a id="sym-1795789"></a>

## Eigen::internal::general_matrix_vector_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixVector.h, строка 318 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_DONT_INLINE void Eigen::internal::general_matrix_vector_product::run(Index rows,Index cols,const LhsMapper & lhs,const RhsMapper & rhs,ResScalar * res,Index resIncr,ResScalar alpha)
```

[Разбор связанной реализации](symbols-1796.md#sym-1795790)

<a id="sym-1795790"></a>

## Eigen::internal::general_matrix_vector_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/GeneralMatrixVector.h, строка 327 · function

```
EIGEN_DEVICE_FUNC EIGEN_DONT_INLINE void Eigen::internal::general_matrix_vector_product::run(Index rows,Index cols,const LhsMapper & alhs,const RhsMapper & rhs,ResScalar * res,Index resIncr,ResScalar alpha)
```

AST · строки 327–512

```
336 Объявляет — LhsMapper lhs(alhs);
338 Вызывает eigen_internal_assert(rhs.stride()==1)
339 Объявляет — conj_helper<LhsScalar,RhsScalar,ConjugateLhs,ConjugateRhs> cj;
340 Объявляет — conj_helper<LhsPacket,RhsPacket,ConjugateLhs,ConjugateRhs> pcj;
341 Объявляет — conj_helper<LhsPacketHalf,RhsPacketHalf,ConjugateLhs,ConjugateRhs> pcj_half;
342 Объявляет — conj_helper<LhsPacketQuarter,RhsPacketQuarter,ConjugateLhs,ConjugateRhs> pcj_quarter;
346 Объявляет — const Index n8 = lhs.stride()*sizeof(LhsScalar)>32000 ? 0 : rows-7;
347 Объявляет — const Index n4 = rows-3;
348 Объявляет — const Index n2 = rows-1;
351 Операция — enum { LhsAlignment = Unaligned, ResPacketSize = Traits::ResPacketSize, ResPacketSizeHalf = HalfTraits::ResPacketSize, ResPacketSizeQuarter = QuarterTraits::ResPacketSize, LhsPacketSize = Traits::LhsPacketSize, LhsPacketSizeHalf = HalfTraits::LhsPacketSize, LhsPacketSizeQuarter = QuarterTraits::LhsPacketSize, HasHalf = (int)ResPacketSizeHalf < (int)ResPacketSize, HasQuarter = (int)ResPacketSizeQuarter < (int)ResPacketSizeHalf }
362 Объявляет — Index i=0;
363 Цикл — for(; i<n8; i+=8)
365   Объявляет — ResPacket c0 = pset1<ResPacket>(ResScalar(0)), c1 = pset1<ResPacket>(ResScalar(0)), c2 = pset1<ResPacket>(ResScalar(0)), c3 = pset1<ResPacket>(ResScalar(0)), c4 = pset1<ResPacket>(ResScalar(0)), c5 = pset1<ResPacket>(ResScalar(0)), c6 = pset1<ResPacket>(ResScalar(0)), c7 = pset1<ResPacket>(ResScalar(0));
374   Объявляет — Index j=0;
375   Цикл — for(; j+LhsPacketSize<=cols; j+=LhsPacketSize)
377     Объявляет — RhsPacket b0 = rhs.template load<RhsPacket, Unaligned>(j,0);
379     Записывает в c0 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+0,j),b0,c0)
380     Записывает в c1 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+1,j),b0,c1)
381     Записывает в c2 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+2,j),b0,c2)
382     Записывает в c3 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+3,j),b0,c3)
383     Записывает в c4 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+4,j),b0,c4)
384     Записывает в c5 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+5,j),b0,c5)
385     Записывает в c6 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+6,j),b0,c6)
386     Записывает в c7 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+7,j),b0,c7)
388   Объявляет — ResScalar cc0 = predux(c0);
389   Объявляет — ResScalar cc1 = predux(c1);
390   Объявляет — ResScalar cc2 = predux(c2);
391   Объявляет — ResScalar cc3 = predux(c3);
392   Объявляет — ResScalar cc4 = predux(c4);
393   Объявляет — ResScalar cc5 = predux(c5);
394   Объявляет — ResScalar cc6 = predux(c6);
395   Объявляет — ResScalar cc7 = predux(c7);
396   Цикл — for(; j<cols; ++j)
398     Объявляет — RhsScalar b0 = rhs(j,0);
400     Обновляет cc0 операцией += с cj.pmul(lhs(i+0,j), b0)
401     Обновляет cc1 операцией += с cj.pmul(lhs(i+1,j), b0)
402     Обновляет cc2 операцией += с cj.pmul(lhs(i+2,j), b0)
403     Обновляет cc3 операцией += с cj.pmul(lhs(i+3,j), b0)
404     Обновляет cc4 операцией += с cj.pmul(lhs(i+4,j), b0)
405     Обновляет cc5 операцией += с cj.pmul(lhs(i+5,j), b0)
406     Обновляет cc6 операцией += с cj.pmul(lhs(i+6,j), b0)
407     Обновляет cc7 операцией += с cj.pmul(lhs(i+7,j), b0)
409   Обновляет res[(i+0)*resIncr] операцией += с alpha*cc0
410   Обновляет res[(i+1)*resIncr] операцией += с alpha*cc1
411   Обновляет res[(i+2)*resIncr] операцией += с alpha*cc2
412   Обновляет res[(i+3)*resIncr] операцией += с alpha*cc3
413   Обновляет res[(i+4)*resIncr] операцией += с alpha*cc4
414   Обновляет res[(i+5)*resIncr] операцией += с alpha*cc5
415   Обновляет res[(i+6)*resIncr] операцией += с alpha*cc6
416   Обновляет res[(i+7)*resIncr] операцией += с alpha*cc7
418 Цикл — for(; i<n4; i+=4)
420   Объявляет — ResPacket c0 = pset1<ResPacket>(ResScalar(0)), c1 = pset1<ResPacket>(ResScalar(0)), c2 = pset1<ResPacket>(ResScalar(0)), c3 = pset1<ResPacket>(ResScalar(0));
425   Объявляет — Index j=0;
426   Цикл — for(; j+LhsPacketSize<=cols; j+=LhsPacketSize)
428     Объявляет — RhsPacket b0 = rhs.template load<RhsPacket, Unaligned>(j,0);
430     Записывает в c0 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+0,j),b0,c0)
431     Записывает в c1 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+1,j),b0,c1)
432     Записывает в c2 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+2,j),b0,c2)
433     Записывает в c3 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+3,j),b0,c3)
435   Объявляет — ResScalar cc0 = predux(c0);
436   Объявляет — ResScalar cc1 = predux(c1);
437   Объявляет — ResScalar cc2 = predux(c2);
438   Объявляет — ResScalar cc3 = predux(c3);
439   Цикл — for(; j<cols; ++j)
441     Объявляет — RhsScalar b0 = rhs(j,0);
443     Обновляет cc0 операцией += с cj.pmul(lhs(i+0,j), b0)
444     Обновляет cc1 операцией += с cj.pmul(lhs(i+1,j), b0)
445     Обновляет cc2 операцией += с cj.pmul(lhs(i+2,j), b0)
446     Обновляет cc3 операцией += с cj.pmul(lhs(i+3,j), b0)
448   Обновляет res[(i+0)*resIncr] операцией += с alpha*cc0
449   Обновляет res[(i+1)*resIncr] операцией += с alpha*cc1
450   Обновляет res[(i+2)*resIncr] операцией += с alpha*cc2
451   Обновляет res[(i+3)*resIncr] операцией += с alpha*cc3
453 Цикл — for(; i<n2; i+=2)
455   Объявляет — ResPacket c0 = pset1<ResPacket>(ResScalar(0)), c1 = pset1<ResPacket>(ResScalar(0));
458   Объявляет — Index j=0;
459   Цикл — for(; j+LhsPacketSize<=cols; j+=LhsPacketSize)
461     Объявляет — RhsPacket b0 = rhs.template load<RhsPacket, Unaligned>(j,0);
463     Записывает в c0 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+0,j),b0,c0)
464     Записывает в c1 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i+1,j),b0,c1)
466   Объявляет — ResScalar cc0 = predux(c0);
467   Объявляет — ResScalar cc1 = predux(c1);
468   Цикл — for(; j<cols; ++j)
470     Объявляет — RhsScalar b0 = rhs(j,0);
472     Обновляет cc0 операцией += с cj.pmul(lhs(i+0,j), b0)
473     Обновляет cc1 операцией += с cj.pmul(lhs(i+1,j), b0)
475   Обновляет res[(i+0)*resIncr] операцией += с alpha*cc0
476   Обновляет res[(i+1)*resIncr] операцией += с alpha*cc1
478 Цикл — for(; i<rows; ++i)
480   Объявляет — ResPacket c0 = pset1<ResPacket>(ResScalar(0));
481   Объявляет — ResPacketHalf c0_h = pset1<ResPacketHalf>(ResScalar(0));
482   Объявляет — ResPacketQuarter c0_q = pset1<ResPacketQuarter>(ResScalar(0));
483   Объявляет — Index j=0;
484   Цикл — for(; j+LhsPacketSize<=cols; j+=LhsPacketSize)
486     Объявляет — RhsPacket b0 = rhs.template load<RhsPacket,Unaligned>(j,0);
487     Записывает в c0 значение pcj.pmadd(lhs.template load<LhsPacket,LhsAlignment>(i,j),b0,c0)
489   Объявляет — ResScalar cc0 = predux(c0);
490   Если (HasHalf)
491     Цикл — for(; j+LhsPacketSizeHalf<=cols; j+=LhsPacketSizeHalf)
493       Объявляет — RhsPacketHalf b0 = rhs.template load<RhsPacketHalf,Unaligned>(j,0);
494       Записывает в c0_h значение pcj_half.pmadd(lhs.template load<LhsPacketHalf,LhsAlignment>(i,j),b0,c0_h)
496     Обновляет cc0 операцией += с predux(c0_h)
498   Если (HasQuarter)
499     Цикл — for(; j+LhsPacketSizeQuarter<=cols; j+=LhsPacketSizeQuarter)
501       Объявляет — RhsPacketQuarter b0 = rhs.template load<RhsPacketQuarter,Unaligned>(j,0);
502       Записывает в c0_q значение pcj_quarter.pmadd(lhs.template load<LhsPacketQuarter,LhsAlignment>(i,j),b0,c0_q)
504     Обновляет cc0 операцией += с predux(c0_q)
506   Цикл — for(; j<cols; ++j)
508     Обновляет cc0 операцией += с cj.pmul(lhs(i,j), rhs(j,0))
510   Обновляет res[i*resIncr] операцией += с alpha*cc0
```

<a id="sym-1795791"></a>

## Eigen::internal::manage_multi_threading

Source/ThirdParty/Eigen/Eigen/src/Core/products/Parallelizer.h, строка 22 · function

```
void Eigen::internal::manage_multi_threading(Action action,int * v)
```

AST с фрагментами · строки 22–48

```
24 Объявляет — static int m_maxThreads = -1;
25 Вызывает EIGEN_UNUSED_VARIABLE(m_maxThreads)
27 Если (action==SetAction)
29   Вызывает eigen_internal_assert(v!=0)
30   Записывает в m_maxThreads значение *v
32 Иначе
32   Если (action==GetAction)
34     Вызывает eigen_internal_assert(v!=0)
35     Ветка препроцессора — #ifdef EIGEN_HAS_OPENMP
36       Если (m_maxThreads>0)
37         Записывает в *v значение m_maxThreads
38       Иначе
39         Записывает в *v значение omp_get_max_threads()
40       Ветка препроцессора — #else
41         Записывает в *v значение 1
44   Иначе
46     Вызывает eigen_internal_assert(false)
```

<a id="sym-1795792"></a>

## Eigen::initParallel

Source/ThirdParty/Eigen/Eigen/src/Core/products/Parallelizer.h, строка 53 · function

```
void Eigen::initParallel()
```

AST · строки 53–59

```
55 Объявляет — int nbt;
56 Вызывает internal::manage_multi_threading(GetAction, &nbt)
57 Объявляет — std::ptrdiff_t l1, l2, l3;
58 Вызывает internal::manage_caching_sizes(GetAction, &l1, &l2, &l3)
```

<a id="sym-1795793"></a>

## Eigen::nbThreads

Source/ThirdParty/Eigen/Eigen/src/Core/products/Parallelizer.h, строка 63 · function

```
int Eigen::nbThreads()
```

AST · строки 63–68

```
65 Объявляет — int ret;
66 Вызывает internal::manage_multi_threading(GetAction, &ret)
67 Возвращает ret
```

<a id="sym-1795794"></a>

## Eigen::setNbThreads

Source/ThirdParty/Eigen/Eigen/src/Core/products/Parallelizer.h, строка 72 · function

```
void Eigen::setNbThreads(int v)
```

Передаёт управление internal::manage_multi_threading с аргументами SetAction, &v. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает internal::manage_multi_threading(SetAction, &v)
```

<a id="sym-1795795"></a>

## Eigen::internal::GemmParallelInfo::GemmParallelInfo

Source/ThirdParty/Eigen/Eigen/src/Core/products/Parallelizer.h, строка 81 · function

```
Eigen::internal::GemmParallelInfo::GemmParallelInfo()
```

AST · строки 81–81

```
81 Инициализирует — : sync(-1), users(0), lhs_start(0), lhs_length(0)
81 Пустое тело функции.
```

<a id="sym-1795796"></a>

## Eigen::internal::parallelize_gemm

Source/ThirdParty/Eigen/Eigen/src/Core/products/Parallelizer.h, строка 100 · function

```
void Eigen::internal::parallelize_gemm(const Functor & func,Index rows,Index cols,Index depth,bool transpose)
```

AST · строки 100–174

```
107 Ветка препроцессора — #if (! defined(EIGEN_HAS_OPENMP)) || defined(EIGEN_USE_BLAS) || ((!EIGEN_HAS_CXX11_ATOMIC) && !(EIGEN_ARCH_i386_OR_x86_64))
112   Вызывает EIGEN_UNUSED_VARIABLE(depth)
113   Вызывает EIGEN_UNUSED_VARIABLE(transpose)
114   Вызывает func(0,rows, 0,cols)
115   Ветка препроцессора — #else
125     Объявляет — Index size = transpose ? rows : cols;
126     Объявляет — Index pb_max_threads = std::max<Index>(1,size / Functor::Traits::nr);
129     Объявляет — double work = static_cast<double>(rows) * static_cast<double>(cols) * static_cast<double>(depth);
131     Объявляет — double kMinTaskSize = 50000;
132     Записывает в pb_max_threads значение std::max<Index>(1, std::min<Index>(pb_max_threads, static_cast<Index>( work / kMinTaskSize ) ))
135     Объявляет — Index threads = std::min<Index>(nbThreads(), pb_max_threads);
140     Если ((!Condition) || (threads==1) || (omp_get_num_threads()>1))
141       Возвращает func(0,rows, 0,cols)
143     Вызывает Eigen::initParallel()
144     Вызывает func.initParallelSession(threads)
146     Если (transpose)
147       Вызывает std::swap(rows,cols)
149     Вызывает ei_declare_aligned_stack_constructed_variable(GemmParallelInfo<Index>,info,threads,0)
151     Операция — #pragma omp parallel num_threads(threads)
153     Объявляет — Index i = omp_get_thread_num();
155     Объявляет — Index actual_threads = omp_get_num_threads();
157     Объявляет — Index blockCols = (cols / actual_threads) & ~Index(0x3);
158     Объявляет — Index blockRows = (rows / actual_threads);
159     Записывает в blockRows значение (blockRows/Functor::Traits::mr)*Functor::Traits::mr
161     Объявляет — Index r0 = i*blockRows;
162     Объявляет — Index actualBlockRows = (i+1==actual_threads) ? rows-r0 : blockRows;
164     Объявляет — Index c0 = i*blockCols;
165     Объявляет — Index actualBlockCols = (i+1==actual_threads) ? cols-c0 : blockCols;
167     Записывает в info[i].lhs_start значение r0
168     Записывает в info[i].lhs_length значение actualBlockRows
170     Если (transpose)
170       Вызывает func(c0, actualBlockCols, 0, rows, info)
171     Иначе
171       Вызывает func(0, rows, c0, actualBlockCols, info)
```

<a id="sym-1795797"></a>

## Eigen::internal::symm_pack_lhs::pack

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixMatrix.h, строка 22 · function

```
void Eigen::internal::symm_pack_lhs::pack(Scalar * blockA,const const_blas_data_mapper<Scalar,Index,StorageOrder> & lhs,Index cols,Index i,Index & count)
```

AST · строки 22–45

```
25 Цикл — for(Index k=0; k<i; k++)
26   Цикл — for(Index w=0; w<BlockRows; w++)
27     Записывает в blockA[count++] значение lhs(i+w,k)
29 Объявляет — Index h = 0;
30 Цикл — for(Index k=i; k<i+BlockRows; k++)
32   Цикл — for(Index w=0; w<h; w++)
33     Записывает в blockA[count++] значение numext::conj(lhs(k, i+w))
35   Записывает в blockA[count++] значение numext::real(lhs(k,k))
37   Цикл — for(Index w=h+1; w<BlockRows; w++)
38     Записывает в blockA[count++] значение lhs(i+w, k)
39   Операция — ++h
42 Цикл — for(Index k=i+BlockRows; k<cols; k++)
43   Цикл — for(Index w=0; w<BlockRows; w++)
44     Записывает в blockA[count++] значение numext::conj(lhs(k, i+w))
```

<a id="sym-1795798"></a>

## Eigen::internal::symm_pack_lhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixMatrix.h, строка 46 · function

```
void Eigen::internal::symm_pack_lhs::operator ()(Scalar * blockA,const Scalar * _lhs,Index lhsStride,Index cols,Index rows)
```

AST · строки 46–97

```
48 Операция — typedef typename unpacket_traits<typename packet_traits<Scalar>::type>::half HalfPacket;
49 Операция — typedef typename unpacket_traits<typename unpacket_traits<typename packet_traits<Scalar>::type>::half>::half QuarterPacket;
50 Операция — enum { PacketSize = packet_traits<Scalar>::size, HalfPacketSize = unpacket_traits<HalfPacket>::size, QuarterPacketSize = unpacket_traits<QuarterPacket>::size, HasHalf = (int)HalfPacketSize < (int)PacketSize, HasQuarter = (int)QuarterPacketSize < (int)HalfPacketSize}
56 Объявляет — const_blas_data_mapper<Scalar,Index,StorageOrder> lhs(_lhs,lhsStride);
57 Объявляет — Index count = 0;
60 Объявляет — const Index peeled_mc3 = Pack1>=3*PacketSize ? (rows/(3*PacketSize))*(3*PacketSize) : 0;
61 Объявляет — const Index peeled_mc2 = Pack1>=2*PacketSize ? peeled_mc3+((rows-peeled_mc3)/(2*PacketSize))*(2*PacketSize) : 0;
62 Объявляет — const Index peeled_mc1 = Pack1>=1*PacketSize ? peeled_mc2+((rows-peeled_mc2)/(1*PacketSize))*(1*PacketSize) : 0;
63 Объявляет — const Index peeled_mc_half = Pack1>=HalfPacketSize ? peeled_mc1+((rows-peeled_mc1)/(HalfPacketSize))*(HalfPacketSize) : 0;
64 Объявляет — const Index peeled_mc_quarter = Pack1>=QuarterPacketSize ? peeled_mc_half+((rows-peeled_mc_half)/(QuarterPacketSize))*(QuarterPacketSize) : 0;
66 Если (Pack1>=3*PacketSize)
67   Цикл — for(Index i=0; i<peeled_mc3; i+=3*PacketSize)
68     Вызывает pack<3*PacketSize>(blockA, lhs, cols, i, count)
70 Если (Pack1>=2*PacketSize)
71   Цикл — for(Index i=peeled_mc3; i<peeled_mc2; i+=2*PacketSize)
72     Вызывает pack<2*PacketSize>(blockA, lhs, cols, i, count)
74 Если (Pack1>=1*PacketSize)
75   Цикл — for(Index i=peeled_mc2; i<peeled_mc1; i+=1*PacketSize)
76     Вызывает pack<1*PacketSize>(blockA, lhs, cols, i, count)
78 Если (HasHalf && Pack1>=HalfPacketSize)
79   Цикл — for(Index i=peeled_mc1; i<peeled_mc_half; i+=HalfPacketSize)
80     Вызывает pack<HalfPacketSize>(blockA, lhs, cols, i, count)
82 Если (HasQuarter && Pack1>=QuarterPacketSize)
83   Цикл — for(Index i=peeled_mc_half; i<peeled_mc_quarter; i+=QuarterPacketSize)
84     Вызывает pack<QuarterPacketSize>(blockA, lhs, cols, i, count)
87 Цикл — for(Index i=peeled_mc_quarter; i<rows; i++)
89   Цикл — for(Index k=0; k<i; k++)
90     Записывает в blockA[count++] значение lhs(i, k)
92   Записывает в blockA[count++] значение numext::real(lhs(i, i))
94   Цикл — for(Index k=i+1; k<cols; k++)
95     Записывает в blockA[count++] значение numext::conj(lhs(k, i))
```

<a id="sym-1795799"></a>

## Eigen::internal::symm_pack_rhs::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixMatrix.h, строка 104 · function

```
void Eigen::internal::symm_pack_rhs::operator ()(Scalar * blockB,const Scalar * _rhs,Index rhsStride,Index rows,Index cols,Index k2)
```

AST · строки 104–288

```
106 Объявляет — Index end_k = k2 + rows;
107 Объявляет — Index count = 0;
108 Объявляет — const_blas_data_mapper<Scalar,Index,StorageOrder> rhs(_rhs,rhsStride);
109 Объявляет — Index packet_cols8 = nr>=8 ? (cols/8) * 8 : 0;
110 Объявляет — Index packet_cols4 = nr>=4 ? (cols/4) * 4 : 0;
113 Цикл — for(Index j2=0; j2<k2; j2+=nr)
115   Цикл — for(Index k=k2; k<end_k; k++)
117     Записывает в blockB[count+0] значение rhs(k,j2+0)
118     Записывает в blockB[count+1] значение rhs(k,j2+1)
119     Если (nr>=4)
121       Записывает в blockB[count+2] значение rhs(k,j2+2)
122       Записывает в blockB[count+3] значение rhs(k,j2+3)
124     Если (nr>=8)
126       Записывает в blockB[count+4] значение rhs(k,j2+4)
127       Записывает в blockB[count+5] значение rhs(k,j2+5)
128       Записывает в blockB[count+6] значение rhs(k,j2+6)
129       Записывает в blockB[count+7] значение rhs(k,j2+7)
131     Обновляет count операцией += с nr
136 Объявляет — Index end8 = nr>=8 ? (std::min)(k2+rows,packet_cols8) : k2;
137 Если (nr>=8)
139   Цикл — for(Index j2=k2; j2<end8; j2+=8)
143     Цикл — for(Index k=k2; k<j2; k++)
145       Записывает в blockB[count+0] значение numext::conj(rhs(j2+0,k))
146       Записывает в blockB[count+1] значение numext::conj(rhs(j2+1,k))
147       Записывает в blockB[count+2] значение numext::conj(rhs(j2+2,k))
148       Записывает в blockB[count+3] значение numext::conj(rhs(j2+3,k))
149       Записывает в blockB[count+4] значение numext::conj(rhs(j2+4,k))
150       Записывает в blockB[count+5] значение numext::conj(rhs(j2+5,k))
151       Записывает в blockB[count+6] значение numext::conj(rhs(j2+6,k))
152       Записывает в blockB[count+7] значение numext::conj(rhs(j2+7,k))
153       Обновляет count операцией += с 8
156     Объявляет — Index h = 0;
157     Цикл — for(Index k=j2; k<j2+8; k++)
160       Цикл — for (Index w=0 ; w<h; ++w)
161         Записывает в blockB[count+w] значение rhs(k,j2+w)
163       Записывает в blockB[count+h] значение numext::real(rhs(k,k))
166       Цикл — for (Index w=h+1 ; w<8; ++w)
167         Записывает в blockB[count+w] значение numext::conj(rhs(j2+w,k))
168       Обновляет count операцией += с 8
169       Операция — ++h
172     Цикл — for(Index k=j2+8; k<end_k; k++)
174       Записывает в blockB[count+0] значение rhs(k,j2+0)
175       Записывает в blockB[count+1] значение rhs(k,j2+1)
176       Записывает в blockB[count+2] значение rhs(k,j2+2)
177       Записывает в blockB[count+3] значение rhs(k,j2+3)
178       Записывает в blockB[count+4] значение rhs(k,j2+4)
179       Записывает в blockB[count+5] значение rhs(k,j2+5)
180       Записывает в blockB[count+6] значение rhs(k,j2+6)
181       Записывает в blockB[count+7] значение rhs(k,j2+7)
182       Обновляет count операцией += с 8
186 Если (nr>=4)
188   Цикл — for(Index j2=end8; j2<(std::min)(k2+rows,packet_cols4); j2+=4)
192     Цикл — for(Index k=k2; k<j2; k++)
194       Записывает в blockB[count+0] значение numext::conj(rhs(j2+0,k))
195       Записывает в blockB[count+1] значение numext::conj(rhs(j2+1,k))
196       Записывает в blockB[count+2] значение numext::conj(rhs(j2+2,k))
197       Записывает в blockB[count+3] значение numext::conj(rhs(j2+3,k))
198       Обновляет count операцией += с 4
201     Объявляет — Index h = 0;
202     Цикл — for(Index k=j2; k<j2+4; k++)
205       Цикл — for (Index w=0 ; w<h; ++w)
206         Записывает в blockB[count+w] значение rhs(k,j2+w)
208       Записывает в blockB[count+h] значение numext::real(rhs(k,k))
211       Цикл — for (Index w=h+1 ; w<4; ++w)
212         Записывает в blockB[count+w] значение numext::conj(rhs(j2+w,k))
213       Обновляет count операцией += с 4
214       Операция — ++h
217     Цикл — for(Index k=j2+4; k<end_k; k++)
219       Записывает в blockB[count+0] значение rhs(k,j2+0)
220       Записывает в blockB[count+1] значение rhs(k,j2+1)
221       Записывает в blockB[count+2] значение rhs(k,j2+2)
222       Записывает в blockB[count+3] значение rhs(k,j2+3)
223       Обновляет count операцией += с 4
229 Если (nr>=8)
231   Цикл — for(Index j2=k2+rows; j2<packet_cols8; j2+=8)
233     Цикл — for(Index k=k2; k<end_k; k++)
235       Записывает в blockB[count+0] значение numext::conj(rhs(j2+0,k))
236       Записывает в blockB[count+1] значение numext::conj(rhs(j2+1,k))
237       Записывает в blockB[count+2] значение numext::conj(rhs(j2+2,k))
238       Записывает в blockB[count+3] значение numext::conj(rhs(j2+3,k))
239       Записывает в blockB[count+4] значение numext::conj(rhs(j2+4,k))
240       Записывает в blockB[count+5] значение numext::conj(rhs(j2+5,k))
241       Записывает в blockB[count+6] значение numext::conj(rhs(j2+6,k))
242       Записывает в blockB[count+7] значение numext::conj(rhs(j2+7,k))
243       Обновляет count операцией += с 8
247 Если (nr>=4)
249   Цикл — for(Index j2=(std::max)(packet_cols8,k2+rows); j2<packet_cols4; j2+=4)
251     Цикл — for(Index k=k2; k<end_k; k++)
253       Записывает в blockB[count+0] значение numext::conj(rhs(j2+0,k))
254       Записывает в blockB[count+1] значение numext::conj(rhs(j2+1,k))
255       Записывает в blockB[count+2] значение numext::conj(rhs(j2+2,k))
256       Записывает в blockB[count+3] значение numext::conj(rhs(j2+3,k))
257       Обновляет count операцией += с 4
263 Цикл — for(Index j2=packet_cols4; j2<cols; ++j2)
266   Объявляет — Index half = (std::min)(end_k,j2);
267   Цикл — for(Index k=k2; k<half; k++)
269     Записывает в blockB[count] значение numext::conj(rhs(j2,k))
270     Обновляет count операцией += с 1
273   Если (half==j2 && half<k2+rows)
275     Записывает в blockB[count] значение numext::real(rhs(j2,j2))
276     Обновляет count операцией += с 1
278   Иначе
279     Операция — half--
282   Цикл — for(Index k=half+1; k<k2+rows; k++)
284     Записывает в blockB[count] значение rhs(k,j2)
285     Обновляет count операцией += с 1
```

<a id="sym-1795800"></a>

## Eigen::internal::product_selfadjoint_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixMatrix.h, строка 307 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::product_selfadjoint_matrix::run(Index rows,Index cols,const Scalar * lhs,Index lhsStride,const Scalar * rhs,Index rhsStride,Scalar * res,Index resIncr,Index resStride,const Scalar & alpha,level3_blocking<Scalar,Scalar> & blocking)
```

AST · строки 307–321

```
314 Вызывает product_selfadjoint_matrix<Scalar, Index, EIGEN_LOGICAL_XOR(RhsSelfAdjoint,RhsStorageOrder==RowMajor) ? ColMajor : RowMajor, RhsSelfAdjoint, NumTraits<Scalar>::IsComplex && EIGEN_LOGICAL_XOR(RhsSelfAdjoint,ConjugateRhs), EIGEN_LOGICAL_XOR(LhsSelfAdjoint,LhsStorageOrder==RowMajor) ? ColMajor : RowMajor, LhsSelfAdjoint, NumTraits<Scalar>::IsComplex && EIGEN_LOGICAL_XOR(LhsSelfAdjoint,ConjugateLhs), ColMajor,ResInnerStride> ::run(cols, rows, rhs, rhsStride, lhs, lhsStride, res, resIncr, resStride, alpha, blocking)
```

<a id="sym-1795801"></a>

## Eigen::internal::product_selfadjoint_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixMatrix.h, строка 331 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::product_selfadjoint_matrix::run(Index rows,Index cols,const Scalar * _lhs,Index lhsStride,const Scalar * _rhs,Index rhsStride,Scalar * res,Index resIncr,Index resStride,const Scalar & alpha,level3_blocking<Scalar,Scalar> & blocking)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1796.md#sym-1795802) · [вариант 2](symbols-1796.md#sym-1795804)

<a id="sym-1795802"></a>

## Eigen::internal::product_selfadjoint_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixMatrix.h, строка 343 · function

```
EIGEN_DONT_INLINE void Eigen::internal::product_selfadjoint_matrix::run(Index rows,Index cols,const Scalar * _lhs,Index lhsStride,const Scalar * _rhs,Index rhsStride,Scalar * _res,Index resIncr,Index resStride,const Scalar & alpha,level3_blocking<Scalar,Scalar> & blocking)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_SELFADJOINT_MATRIX_MATRIX_H
```

AST · строки 343–416

```
350 Объявляет — Index size = rows;
352 Операция — typedef gebp_traits<Scalar,Scalar> Traits;
354 Операция — typedef const_blas_data_mapper<Scalar, Index, LhsStorageOrder> LhsMapper;
355 Операция — typedef const_blas_data_mapper<Scalar, Index, (LhsStorageOrder == RowMajor) ? ColMajor : RowMajor> LhsTransposeMapper;
356 Операция — typedef const_blas_data_mapper<Scalar, Index, RhsStorageOrder> RhsMapper;
357 Операция — typedef blas_data_mapper<typename Traits::ResScalar, Index, ColMajor, Unaligned, ResInnerStride> ResMapper;
358 Объявляет — LhsMapper lhs(_lhs,lhsStride);
359 Объявляет — LhsTransposeMapper lhs_transpose(_lhs,lhsStride);
360 Объявляет — RhsMapper rhs(_rhs,rhsStride);
361 Объявляет — ResMapper res(_res, resStride, resIncr);
363 Объявляет — Index kc = blocking.kc();
364 Объявляет — Index mc = (std::min)(rows,blocking.mc());
366 Записывает в kc значение (std::min)(kc,mc)
367 Объявляет — std::size_t sizeA = kc*mc;
368 Объявляет — std::size_t sizeB = kc*cols;
369 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockA, sizeA, blocking.blockA())
370 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockB, sizeB, blocking.blockB())
372 Объявляет — gebp_kernel<Scalar, Scalar, Index, ResMapper, Traits::mr, Traits::nr, ConjugateLhs, ConjugateRhs> gebp_kernel;
373 Объявляет — symm_pack_lhs<Scalar, Index, Traits::mr, Traits::LhsProgress, LhsStorageOrder> pack_lhs;
374 Объявляет — gemm_pack_rhs<Scalar, Index, RhsMapper, Traits::nr,RhsStorageOrder> pack_rhs;
375 Объявляет — gemm_pack_lhs<Scalar, Index, LhsTransposeMapper, Traits::mr, Traits::LhsProgress, typename Traits::LhsPacket4Packing, LhsStorageOrder==RowMajor?ColMajor:RowMajor, true> pack_lhs_transposed;
377 Цикл — for(Index k2=0; k2<size; k2+=kc)
379   Объявляет — const Index actual_kc = (std::min)(k2+kc,size)-k2;
384   Вызывает pack_rhs(blockB, rhs.getSubMapper(k2,0), actual_kc, cols)
390   Цикл — for(Index i2=0; i2<k2; i2+=mc)
392     Объявляет — const Index actual_mc = (std::min)(i2+mc,k2)-i2;
394     Вызывает pack_lhs_transposed(blockA, lhs_transpose.getSubMapper(i2, k2), actual_kc, actual_mc)
396     Вызывает gebp_kernel(res.getSubMapper(i2, 0), blockA, blockB, actual_mc, actual_kc, cols, alpha)
400   Объявляет — const Index actual_mc = (std::min)(k2+kc,size)-k2;
402   Вызывает pack_lhs(blockA, &lhs(k2,k2), lhsStride, actual_kc, actual_mc)
404   Вызывает gebp_kernel(res.getSubMapper(k2, 0), blockA, blockB, actual_mc, actual_kc, cols, alpha)
407   Цикл — for(Index i2=k2+kc; i2<size; i2+=mc)
409     Объявляет — const Index actual_mc = (std::min)(i2+mc,size)-i2;
410     Вызывает gemm_pack_lhs<Scalar, Index, LhsMapper, Traits::mr, Traits::LhsProgress, typename Traits::LhsPacket4Packing, LhsStorageOrder,false>() (blockA, lhs.getSubMapper(i2, k2), actual_kc, actual_mc)
413     Вызывает gebp_kernel(res.getSubMapper(i2, 0), blockA, blockB, actual_mc, actual_kc, cols, alpha)
```

<a id="sym-1795803"></a>

## Eigen::internal::product_selfadjoint_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixMatrix.h, строка 426 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::product_selfadjoint_matrix::run(Index rows,Index cols,const Scalar * _lhs,Index lhsStride,const Scalar * _rhs,Index rhsStride,Scalar * res,Index resIncr,Index resStride,const Scalar & alpha,level3_blocking<Scalar,Scalar> & blocking)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1796.md#sym-1795802) · [вариант 2](symbols-1796.md#sym-1795804)

<a id="sym-1795804"></a>

## Eigen::internal::product_selfadjoint_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixMatrix.h, строка 438 · function

```
EIGEN_DONT_INLINE void Eigen::internal::product_selfadjoint_matrix::run(Index rows,Index cols,const Scalar * _lhs,Index lhsStride,const Scalar * _rhs,Index rhsStride,Scalar * _res,Index resIncr,Index resStride,const Scalar & alpha,level3_blocking<Scalar,Scalar> & blocking)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_SELFADJOINT_MATRIX_MATRIX_H
```

AST · строки 438–480

```
445 Объявляет — Index size = cols;
447 Операция — typedef gebp_traits<Scalar,Scalar> Traits;
449 Операция — typedef const_blas_data_mapper<Scalar, Index, LhsStorageOrder> LhsMapper;
450 Операция — typedef blas_data_mapper<typename Traits::ResScalar, Index, ColMajor, Unaligned, ResInnerStride> ResMapper;
451 Объявляет — LhsMapper lhs(_lhs,lhsStride);
452 Объявляет — ResMapper res(_res,resStride, resIncr);
454 Объявляет — Index kc = blocking.kc();
455 Объявляет — Index mc = (std::min)(rows,blocking.mc());
456 Объявляет — std::size_t sizeA = kc*mc;
457 Объявляет — std::size_t sizeB = kc*cols;
458 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockA, sizeA, blocking.blockA())
459 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockB, sizeB, blocking.blockB())
461 Объявляет — gebp_kernel<Scalar, Scalar, Index, ResMapper, Traits::mr, Traits::nr, ConjugateLhs, ConjugateRhs> gebp_kernel;
462 Объявляет — gemm_pack_lhs<Scalar, Index, LhsMapper, Traits::mr, Traits::LhsProgress, typename Traits::LhsPacket4Packing, LhsStorageOrder> pack_lhs;
463 Объявляет — symm_pack_rhs<Scalar, Index, Traits::nr,RhsStorageOrder> pack_rhs;
465 Цикл — for(Index k2=0; k2<size; k2+=kc)
467   Объявляет — const Index actual_kc = (std::min)(k2+kc,size)-k2;
469   Вызывает pack_rhs(blockB, _rhs, rhsStride, actual_kc, cols, k2)
472   Цикл — for(Index i2=0; i2<rows; i2+=mc)
474     Объявляет — const Index actual_mc = (std::min)(i2+mc,rows)-i2;
475     Вызывает pack_lhs(blockA, lhs.getSubMapper(i2, k2), actual_kc, actual_mc)
477     Вызывает gebp_kernel(res.getSubMapper(i2, 0), blockA, blockB, actual_mc, actual_kc, cols, alpha)
```

<a id="sym-1795805"></a>

## Eigen::internal::selfadjoint_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixMatrix.h, строка 508 · function

```
void Eigen::internal::selfadjoint_product_impl::run(Dest & dst,const Lhs & a_lhs,const Rhs & a_rhs,const Scalar & alpha)
```

AST · строки 508–537

```
510 Вызывает eigen_assert(dst.rows()==a_lhs.rows() && dst.cols()==a_rhs.cols())
512 Объявляет — typename internal::add_const_on_value_type<ActualLhsType>::type lhs = LhsBlasTraits::extract(a_lhs);
513 Объявляет — typename internal::add_const_on_value_type<ActualRhsType>::type rhs = RhsBlasTraits::extract(a_rhs);
515 Объявляет — Scalar actualAlpha = alpha * LhsBlasTraits::extractScalarFactor(a_lhs) * RhsBlasTraits::extractScalarFactor(a_rhs);
518 Операция — typedef internal::gemm_blocking_space<(Dest::Flags&RowMajorBit) ? RowMajor : ColMajor,Scalar,Scalar, Lhs::MaxRowsAtCompileTime, Rhs::MaxColsAtCompileTime, Lhs::MaxColsAtCompileTime,1> BlockingType;
521 Объявляет — BlockingType blocking(lhs.rows(), rhs.cols(), lhs.cols(), 1, false);
523 Операция — internal::product_selfadjoint_matrix<Scalar, Index, EIGEN_LOGICAL_XOR(LhsIsUpper,internal::traits<Lhs>::Flags &RowMajorBit) ? RowMajor : ColMajor, LhsIsSelfAdjoint, NumTraits<Scalar>::IsComplex && EIGEN_LOGICAL_XOR(LhsIsUpper,bool(LhsBlasTraits::NeedToConjugate)), EIGEN_LOGICAL_XOR(RhsIsUpper,internal::traits<Rhs>::Flags &RowMajorBit) ? RowMajor : ColMajor, RhsIsSelfAdjoint, NumTraits<Scalar>::IsComplex && EIGEN_LOGICAL_XOR(RhsIsUpper,bool(RhsBlasTraits::NeedToConjugate)), internal::traits<Dest>::Flags&RowMajorBit ? RowMajor : ColMajor, Dest::InnerStrideAtCompileTime> ::run( lhs.rows(), rhs.cols(), // sizes &lhs.coeffRef(0,0), lhs.outerStride(), // lhs info &rhs.coeffRef(0,0), rhs.outerStride(), // rhs info &dst.coeffRef(0,0), dst.innerStride(), dst.outerStride(), // result info actualAlpha, blocking // alpha )
```

<a id="sym-1795806"></a>

## Eigen::internal::selfadjoint_matrix_vector_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixVector.h, строка 31 · prototype

```
EIGEN_DONT_INLINE EIGEN_DEVICE_FUNC void Eigen::internal::selfadjoint_matrix_vector_product::run(Index size,const Scalar * lhs,Index lhsStride,const Scalar * rhs,Scalar * res,Scalar alpha)
```

[Разбор связанной реализации](symbols-1796.md#sym-1795807)

<a id="sym-1795807"></a>

## Eigen::internal::selfadjoint_matrix_vector_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixVector.h, строка 41 · function

```
EIGEN_DONT_INLINE EIGEN_DEVICE_FUNC void Eigen::internal::selfadjoint_matrix_vector_product::run(Index size,const Scalar * lhs,Index lhsStride,const Scalar * rhs,Scalar * res,Scalar alpha)
```

AST с фрагментами · строки 41–153

```
48 Операция — typedef typename packet_traits<Scalar>::type Packet;
49 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
50 Объявляет — const Index PacketSize = sizeof(Packet)/sizeof(Scalar);
52 Операция — enum { IsRowMajor = StorageOrder==RowMajor ? 1 : 0, IsLower = UpLo == Lower ? 1 : 0, FirstTriangular = IsRowMajor == IsLower }
58 Объявляет — conj_helper<Scalar,Scalar,NumTraits<Scalar>::IsComplex && EIGEN_LOGICAL_XOR(ConjugateLhs, IsRowMajor), ConjugateRhs> cj0;
59 Объявляет — conj_helper<Scalar,Scalar,NumTraits<Scalar>::IsComplex && EIGEN_LOGICAL_XOR(ConjugateLhs, !IsRowMajor), ConjugateRhs> cj1;
60 Объявляет — conj_helper<RealScalar,Scalar,false, ConjugateRhs> cjd;
62 Объявляет — conj_helper<Packet,Packet,NumTraits<Scalar>::IsComplex && EIGEN_LOGICAL_XOR(ConjugateLhs, IsRowMajor), ConjugateRhs> pcj0;
63 Объявляет — conj_helper<Packet,Packet,NumTraits<Scalar>::IsComplex && EIGEN_LOGICAL_XOR(ConjugateLhs, !IsRowMajor), ConjugateRhs> pcj1;
65 Объявляет — Scalar cjAlpha = ConjugateRhs ? numext::conj(alpha) : alpha;
67 Объявляет — Index bound = numext::maxi(Index(0), size-8) & 0xfffffffe;
68 Если (FirstTriangular)
69   Записывает в bound значение size - bound
71 Цикл — for (Index j=FirstTriangular ? bound : 0; j<(FirstTriangular ? size : bound);j+=2)
74   Объявляет — const Scalar* EIGEN_RESTRICT A0 = lhs + j*lhsStride;
75   Объявляет — const Scalar* EIGEN_RESTRICT A1 = lhs + (j+1)*lhsStride;
77   Объявляет — Scalar t0 = cjAlpha * rhs[j];
78   Объявляет — Packet ptmp0 = pset1<Packet>(t0);
79   Объявляет — Scalar t1 = cjAlpha * rhs[j+1];
80   Объявляет — Packet ptmp1 = pset1<Packet>(t1);
82   Объявляет — Scalar t2(0);
83   Объявляет — Packet ptmp2 = pset1<Packet>(t2);
84   Объявляет — Scalar t3(0);
85   Объявляет — Packet ptmp3 = pset1<Packet>(t3);
87   Объявляет — Index starti = FirstTriangular ? 0 : j+2;
88   Объявляет — Index endi = FirstTriangular ? j : size;
89   Объявляет — Index alignedStart = (starti) + internal::first_default_aligned(&res[starti], endi-starti);
90   Объявляет — Index alignedEnd = alignedStart + ((endi-alignedStart)/(PacketSize))*(PacketSize);
92   Обновляет res[j] операцией += с cjd.pmul(numext::real(A0[j]), t0)
93   Обновляет res[j+1] операцией += с cjd.pmul(numext::real(A1[j+1]), t1)
94   Если (FirstTriangular)
96     Обновляет res[j] операцией += с cj0.pmul(A1[j], t1)
97     Обновляет t3 операцией += с cj1.pmul(A1[j], rhs[j])
99   Иначе
101     Обновляет res[j+1] операцией += с cj0.pmul(A0[j+1],t0)
102     Обновляет t2 операцией += с cj1.pmul(A0[j+1], rhs[j+1])
105   Цикл — for (Index i=starti; i<alignedStart; ++i)
107     Обновляет res[i] операцией += с cj0.pmul(A0[i], t0) + cj0.pmul(A1[i],t1)
108     Обновляет t2 операцией += с cj1.pmul(A0[i], rhs[i])
109     Обновляет t3 операцией += с cj1.pmul(A1[i], rhs[i])
113   Объявляет — const Scalar* EIGEN_RESTRICT a0It = A0 + alignedStart;
114   Объявляет — const Scalar* EIGEN_RESTRICT a1It = A1 + alignedStart;
115   Объявляет — const Scalar* EIGEN_RESTRICT rhsIt = rhs + alignedStart;
116   Операция — Scalar* EIGEN_RESTRICT resIt = res + alignedStart
117   Цикл — for (Index i=alignedStart; i<alignedEnd; i+=PacketSize)
119     Объявляет — Packet A0i = ploadu<Packet>(a0It);
119     Обновляет a0It операцией += с PacketSize
120     Объявляет — Packet A1i = ploadu<Packet>(a1It);
120     Обновляет a1It операцией += с PacketSize
121     Объявляет — Packet Bi = ploadu<Packet>(rhsIt);
121     Обновляет rhsIt операцией += с PacketSize
122     Объявляет — Packet Xi = pload <Packet>(resIt);
124     Записывает в Xi значение pcj0.pmadd(A0i,ptmp0, pcj0.pmadd(A1i,ptmp1,Xi))
125     Записывает в ptmp2 значение pcj1.pmadd(A0i, Bi, ptmp2)
126     Записывает в ptmp3 значение pcj1.pmadd(A1i, Bi, ptmp3)
127     Вызывает pstore(resIt,Xi)
127     Обновляет resIt операцией += с PacketSize
129   Цикл — for (Index i=alignedEnd; i<endi; i++)
131     Обновляет res[i] операцией += с cj0.pmul(A0[i], t0) + cj0.pmul(A1[i],t1)
132     Обновляет t2 операцией += с cj1.pmul(A0[i], rhs[i])
133     Обновляет t3 операцией += с cj1.pmul(A1[i], rhs[i])
136   Обновляет res[j] операцией += с alpha * (t2 + predux(ptmp2))
137   Обновляет res[j+1] операцией += с alpha * (t3 + predux(ptmp3))
139 Цикл — for (Index j=FirstTriangular ? 0 : bound;j<(FirstTriangular ? bound : size);j++)
141   Объявляет — const Scalar* EIGEN_RESTRICT A0 = lhs + j*lhsStride;
143   Объявляет — Scalar t1 = cjAlpha * rhs[j];
144   Объявляет — Scalar t2(0);
145   Обновляет res[j] операцией += с cjd.pmul(numext::real(A0[j]), t1)
146   Цикл — for (Index i=FirstTriangular ? 0 : j+1; i<(FirstTriangular ? j : size); i++)
148     Обновляет res[i] операцией += с cj0.pmul(A0[i], t1)
149     Обновляет t2 операцией += с cj1.pmul(A0[i], rhs[i])
151   Обновляет res[j] операцией += с alpha * t2
```

<a id="sym-1795808"></a>

## Eigen::internal::selfadjoint_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixVector.h, строка 180 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::selfadjoint_product_impl::run(Dest & dest,const Lhs & a_lhs,const Rhs & a_rhs,const Scalar & alpha)
```

AST с фрагментами · строки 180–239

```
182 Операция — typedef typename Dest::Scalar ResScalar;
183 Операция — typedef typename Rhs::Scalar RhsScalar;
184 Операция — typedef Map<Matrix<ResScalar,Dynamic,1>, EIGEN_PLAIN_ENUM_MIN(AlignedMax,internal::packet_traits<ResScalar>::size)> MappedDest;
186 Вызывает eigen_assert(dest.rows()==a_lhs.rows() && dest.cols()==a_rhs.cols())
188 Объявляет — typename internal::add_const_on_value_type<ActualLhsType>::type lhs = LhsBlasTraits::extract(a_lhs);
189 Объявляет — typename internal::add_const_on_value_type<ActualRhsType>::type rhs = RhsBlasTraits::extract(a_rhs);
191 Объявляет — Scalar actualAlpha = alpha * LhsBlasTraits::extractScalarFactor(a_lhs) * RhsBlasTraits::extractScalarFactor(a_rhs);
194 Операция — enum { EvalToDest = (Dest::InnerStrideAtCompileTime==1), UseRhs = (ActualRhsTypeCleaned::InnerStrideAtCompileTime==1) }
199 Объявляет — internal::gemv_static_vector_if<ResScalar,Dest::SizeAtCompileTime,Dest::MaxSizeAtCompileTime,!EvalToDest> static_dest;
200 Объявляет — internal::gemv_static_vector_if<RhsScalar,ActualRhsTypeCleaned::SizeAtCompileTime,ActualRhsTypeCleaned::MaxSizeAtCompileTime,!UseRhs> static_rhs;
202 Вызывает ei_declare_aligned_stack_constructed_variable(ResScalar,actualDestPtr,dest.size(), EvalToDest ? dest.data() : static_dest.data())
205 Вызывает ei_declare_aligned_stack_constructed_variable(RhsScalar,actualRhsPtr,rhs.size(), UseRhs ? const_cast<RhsScalar*>(rhs.data()) : static_rhs.data())
208 Если (!EvalToDest)
210   Ветка препроцессора — #ifdef EIGEN_DENSE_STORAGE_CTOR_PLUGIN
211     Объявляет — Index size = dest.size();
212     Операция — EIGEN_DENSE_STORAGE_CTOR_PLUGIN
214   Записывает в MappedDest(actualDestPtr, dest.size()) значение dest
217 Если (!UseRhs)
219   Ветка препроцессора — #ifdef EIGEN_DENSE_STORAGE_CTOR_PLUGIN
220     Объявляет — Index size = rhs.size();
221     Операция — EIGEN_DENSE_STORAGE_CTOR_PLUGIN
223   Записывает в Map<typename ActualRhsTypeCleaned::PlainObject>(actualRhsPtr, rhs.size()) значение rhs
227 Вызывает internal::selfadjoint_matrix_vector_product<Scalar, Index, (internal::traits<ActualLhsTypeCleaned>::Flags&RowMajorBit) ? RowMajor : ColMajor, int(LhsUpLo), bool(LhsBlasTraits::NeedToConjugate), bool(RhsBlasTraits::NeedToConjugate)>::run ( lhs.rows(), // size &lhs.coeffRef(0,0), lhs.outerStride(), // lhs info actualRhsPtr, // rhs info actualDestPtr, // result info actualAlpha // scale factor )
237 Если (!EvalToDest)
238   Записывает в dest значение MappedDest(actualDestPtr, dest.size())
```

<a id="sym-1795809"></a>

## Eigen::internal::selfadjoint_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointMatrixVector.h, строка 249 · function

```
void Eigen::internal::selfadjoint_product_impl::run(Dest & dest,const Lhs & a_lhs,const Rhs & a_rhs,const Scalar & alpha)
```

AST · строки 249–255

```
252 Объявляет — Transpose<Dest> destT(dest);
253 Вызывает selfadjoint_product_impl<Transpose<const Rhs>, int(RhsUpLo)==Upper ? Lower : Upper, false, Transpose<const Lhs>, 0, true>::run(destT, a_rhs.transpose(), a_lhs.transpose(), alpha)
```

<a id="sym-1795810"></a>

## Eigen::selfadjoint_rank1_update::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointProduct.h, строка 25 · function

```
void Eigen::selfadjoint_rank1_update::run(Index size,Scalar * mat,Index stride,const Scalar * vecX,const Scalar * vecY,const Scalar & alpha)
```

AST · строки 25–35

```
27 Объявляет — internal::conj_if<ConjRhs> cj;
28 Операция — typedef Map<const Matrix<Scalar,Dynamic,1> > OtherMap;
29 Операция — typedef typename internal::conditional<ConjLhs,typename OtherMap::ConjugateReturnType,const OtherMap&>::type ConjLhsType;
30 Цикл — for (Index i=0; i<size; ++i)
32   Обновляет Map<Matrix<Scalar,Dynamic,1> >(mat+stride*i+(UpLo==Lower ? i : 0), (UpLo==Lower ? size-i : (i+1))) операцией += с (alpha * cj(vecY[i])) * ConjLhsType(OtherMap(vecX+(UpLo==Lower ? i : 0),UpLo==Lower ? size-i : (i+1)))
```

<a id="sym-1795811"></a>

## Eigen::selfadjoint_rank1_update::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointProduct.h, строка 41 · function

```
void Eigen::selfadjoint_rank1_update::run(Index size,Scalar * mat,Index stride,const Scalar * vecX,const Scalar * vecY,const Scalar & alpha)
```

AST · строки 41–44

```
43 Вызывает selfadjoint_rank1_update<Scalar,Index,ColMajor,UpLo==Lower?Upper:Lower,ConjRhs,ConjLhs>::run(size,mat,stride,vecY,vecX,alpha)
```

<a id="sym-1795812"></a>

## Eigen::selfadjoint_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointProduct.h, строка 53 · function

```
void Eigen::selfadjoint_product_selector::run(MatrixType & mat,const OtherType & other,const typename MatrixType::Scalar & alpha)
```

AST · строки 53–79

```
55 Операция — typedef typename MatrixType::Scalar Scalar;
56 Операция — typedef internal::blas_traits<OtherType> OtherBlasTraits;
57 Операция — typedef typename OtherBlasTraits::DirectLinearAccessType ActualOtherType;
58 Операция — typedef typename internal::remove_all<ActualOtherType>::type _ActualOtherType;
59 Объявляет — typename internal::add_const_on_value_type<ActualOtherType>::type actualOther = OtherBlasTraits::extract(other.derived());
61 Объявляет — Scalar actualAlpha = alpha * OtherBlasTraits::extractScalarFactor(other.derived());
63 Операция — enum { StorageOrder = (internal::traits<MatrixType>::Flags&RowMajorBit) ? RowMajor : ColMajor, UseOtherDirectly = _ActualOtherType::InnerStrideAtCompileTime==1 }
67 Объявляет — internal::gemv_static_vector_if<Scalar,OtherType::SizeAtCompileTime,OtherType::MaxSizeAtCompileTime,!UseOtherDirectly> static_other;
69 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, actualOtherPtr, other.size(), (UseOtherDirectly ? const_cast<Scalar*>(actualOther.data()) : static_other.data()))
72 Если (!UseOtherDirectly)
73   Записывает в Map<typename _ActualOtherType::PlainObject>(actualOtherPtr, actualOther.size()) значение actualOther
75 Вызывает selfadjoint_rank1_update<Scalar,Index,StorageOrder,UpLo, OtherBlasTraits::NeedToConjugate && NumTraits<Scalar>::IsComplex, (!OtherBlasTraits::NeedToConjugate) && NumTraits<Scalar>::IsComplex> ::run(other.size(), mat.data(), mat.outerStride(), actualOtherPtr, actualOtherPtr, actualAlpha)
```

<a id="sym-1795813"></a>

## Eigen::selfadjoint_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointProduct.h, строка 85 · function

```
void Eigen::selfadjoint_product_selector::run(MatrixType & mat,const OtherType & other,const typename MatrixType::Scalar & alpha)
```

AST · строки 85–116

```
87 Операция — typedef typename MatrixType::Scalar Scalar;
88 Операция — typedef internal::blas_traits<OtherType> OtherBlasTraits;
89 Операция — typedef typename OtherBlasTraits::DirectLinearAccessType ActualOtherType;
90 Операция — typedef typename internal::remove_all<ActualOtherType>::type _ActualOtherType;
91 Объявляет — typename internal::add_const_on_value_type<ActualOtherType>::type actualOther = OtherBlasTraits::extract(other.derived());
93 Объявляет — Scalar actualAlpha = alpha * OtherBlasTraits::extractScalarFactor(other.derived());
95 Операция — enum { IsRowMajor = (internal::traits<MatrixType>::Flags&RowMajorBit) ? 1 : 0, OtherIsRowMajor = _ActualOtherType::Flags&RowMajorBit ? 1 : 0 }
100 Объявляет — Index size = mat.cols();
101 Объявляет — Index depth = actualOther.cols();
103 Операция — typedef internal::gemm_blocking_space<IsRowMajor ? RowMajor : ColMajor,Scalar,Scalar, MatrixType::MaxColsAtCompileTime, MatrixType::MaxColsAtCompileTime, _ActualOtherType::MaxColsAtCompileTime> BlockingType;
106 Объявляет — BlockingType blocking(size, size, depth, 1, false);
109 Вызывает internal::general_matrix_matrix_triangular_product<Index, Scalar, OtherIsRowMajor ? RowMajor : ColMajor, OtherBlasTraits::NeedToConjugate && NumTraits<Scalar>::IsComplex, Scalar, OtherIsRowMajor ? ColMajor : RowMajor, (!OtherBlasTraits::NeedToConjugate) && NumTraits<Scalar>::IsComplex, IsRowMajor ? RowMajor : ColMajor, MatrixType::InnerStrideAtCompileTime, UpLo> ::run(size, depth, actualOther.data(), actualOther.outerStride(), actualOther.data(), actualOther.outerStride(), mat.data(), mat.innerStride(), mat.outerStride(), actualAlpha, blocking)
```

<a id="sym-1795814"></a>

## Eigen::SelfAdjointView::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointProduct.h, строка 124 · function

```
EIGEN_DEVICE_FUNC SelfAdjointView<MatrixType,UpLo> & Eigen::SelfAdjointView::rankUpdate(const MatrixBase<DerivedU> & u,const Scalar & alpha)
```

AST · строки 124–129

```
126 Вызывает selfadjoint_product_selector<MatrixType,DerivedU,UpLo>::run(_expression().const_cast_derived(), u.derived(), alpha)
128 Возвращает *this
```

<a id="sym-1795815"></a>

## Eigen::internal::selfadjoint_rank2_update_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointRank2Update.h, строка 28 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::selfadjoint_rank2_update_selector::run(Scalar * mat,Index stride,const UType & u,const VType & v,const Scalar & alpha)
```

AST · строки 28–37

```
30 Объявляет — const Index size = u.size();
31 Цикл — for (Index i=0; i<size; ++i)
33   Обновляет Map<Matrix<Scalar,Dynamic,1> >(mat+stride*i+i, size-i) операцией += с (numext::conj(alpha) * numext::conj(u.coeff(i))) * v.tail(size-i) + (alpha * numext::conj(v.coeff(i))) * u.tail(size-i)
```

<a id="sym-1795816"></a>

## Eigen::internal::selfadjoint_rank2_update_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointRank2Update.h, строка 43 · function

```
void Eigen::internal::selfadjoint_rank2_update_selector::run(Scalar * mat,Index stride,const UType & u,const VType & v,const Scalar & alpha)
```

AST · строки 43–50

```
45 Объявляет — const Index size = u.size();
46 Цикл — for (Index i=0; i<size; ++i)
47   Обновляет Map<Matrix<Scalar,Dynamic,1> >(mat+stride*i, i+1) операцией += с (numext::conj(alpha) * numext::conj(u.coeff(i))) * v.head(i+1) + (alpha * numext::conj(v.coeff(i))) * u.head(i+1)
```

<a id="sym-1795817"></a>

## Eigen::SelfAdjointView::rankUpdate

Source/ThirdParty/Eigen/Eigen/src/Core/products/SelfadjointRank2Update.h, строка 62 · function

```
EIGEN_DEVICE_FUNC SelfAdjointView<MatrixType,UpLo> & Eigen::SelfAdjointView::rankUpdate(const MatrixBase<DerivedU> & u,const MatrixBase<DerivedV> & v,const Scalar & alpha)
```

AST · строки 62–90

```
64 Операция — typedef internal::blas_traits<DerivedU> UBlasTraits;
65 Операция — typedef typename UBlasTraits::DirectLinearAccessType ActualUType;
66 Операция — typedef typename internal::remove_all<ActualUType>::type _ActualUType;
67 Объявляет — typename internal::add_const_on_value_type<ActualUType>::type actualU = UBlasTraits::extract(u.derived());
69 Операция — typedef internal::blas_traits<DerivedV> VBlasTraits;
70 Операция — typedef typename VBlasTraits::DirectLinearAccessType ActualVType;
71 Операция — typedef typename internal::remove_all<ActualVType>::type _ActualVType;
72 Объявляет — typename internal::add_const_on_value_type<ActualVType>::type actualV = VBlasTraits::extract(v.derived());
77 Операция — enum { IsRowMajor = (internal::traits<MatrixType>::Flags&RowMajorBit) ? 1 : 0 }
78 Объявляет — Scalar actualAlpha = alpha * UBlasTraits::extractScalarFactor(u.derived()) * numext::conj(VBlasTraits::extractScalarFactor(v.derived()));
80 Если (IsRowMajor)
81   Записывает в actualAlpha значение numext::conj(actualAlpha)
83 Операция — typedef typename internal::remove_all<typename internal::conj_expr_if<int(IsRowMajor) ^ int(UBlasTraits::NeedToConjugate), _ActualUType>::type>::type UType;
84 Операция — typedef typename internal::remove_all<typename internal::conj_expr_if<int(IsRowMajor) ^ int(VBlasTraits::NeedToConjugate), _ActualVType>::type>::type VType;
85 Вызывает internal::selfadjoint_rank2_update_selector<Scalar, Index, UType, VType, (IsRowMajor ? int(UpLo==Upper ? Lower : Upper) : UpLo)> ::run(_expression().const_cast_derived().data(),_expression().outerStride(),UType(actualU),VType(actualV),actualAlpha)
89 Возвращает *this
```

<a id="sym-1795818"></a>

## Eigen::internal::product_triangular_matrix_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixMatrix.h, строка 61 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::product_triangular_matrix_matrix::run(Index rows,Index cols,Index depth,const Scalar * lhs,Index lhsStride,const Scalar * rhs,Index rhsStride,Scalar * res,Index resIncr,Index resStride,const Scalar & alpha,level3_blocking<Scalar,Scalar> & blocking)
```

AST · строки 61–77

```
68 Вызывает product_triangular_matrix_matrix<Scalar, Index, (Mode&(UnitDiag|ZeroDiag)) | ((Mode&Upper) ? Lower : Upper), (!LhsIsTriangular), RhsStorageOrder==RowMajor ? ColMajor : RowMajor, ConjugateRhs, LhsStorageOrder==RowMajor ? ColMajor : RowMajor, ConjugateLhs, ColMajor, ResInnerStride> ::run(cols, rows, depth, rhs, rhsStride, lhs, lhsStride, res, resIncr, resStride, alpha, blocking)
```

<a id="sym-1795819"></a>

## Eigen::internal::product_triangular_matrix_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixMatrix.h, строка 97 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::product_triangular_matrix_matrix::run(Index _rows,Index _cols,Index _depth,const Scalar * _lhs,Index lhsStride,const Scalar * _rhs,Index rhsStride,Scalar * res,Index resIncr,Index resStride,const Scalar & alpha,level3_blocking<Scalar,Scalar> & blocking)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1796.md#sym-1795820) · [вариант 2](symbols-1796.md#sym-1795822)

<a id="sym-1795820"></a>

## Eigen::internal::product_triangular_matrix_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixMatrix.h, строка 111 · function

```
EIGEN_DONT_INLINE void Eigen::internal::product_triangular_matrix_matrix::run(Index _rows,Index _cols,Index _depth,const Scalar * _lhs,Index lhsStride,const Scalar * _rhs,Index rhsStride,Scalar * _res,Index resIncr,Index resStride,const Scalar & alpha,level3_blocking<Scalar,Scalar> & blocking)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_TRIANGULAR_MATRIX_MATRIX_H
```

Границы Ctags · строки 111–237

```
119 Объявляет — Index diagSize = (std::min)(_rows,_depth);
120 Объявляет — Index rows = IsLower ? _rows : diagSize;
121 Объявляет — Index depth = IsLower ? diagSize : _depth;
122 Объявляет — Index cols = _cols;
124 Операция — typedef const_blas_data_mapper<Scalar, Index, LhsStorageOrder> LhsMapper;
125 Операция — typedef const_blas_data_mapper<Scalar, Index, RhsStorageOrder> RhsMapper;
126 Операция — typedef blas_data_mapper<typename Traits::ResScalar, Index, ColMajor, Unaligned, ResInnerStride> ResMapper;
127 Объявляет — LhsMapper lhs(_lhs,lhsStride);
128 Объявляет — RhsMapper rhs(_rhs,rhsStride);
129 Объявляет — ResMapper res(_res, resStride, resIncr);
131 Объявляет — Index kc = blocking.kc();
132 Объявляет — Index mc = (std::min)(rows,blocking.mc());
136 Объявляет — Index panelWidth = (std::min)(Index(SmallPanelWidth),(std::min)(kc,mc));
138 Объявляет — std::size_t sizeA = kc*mc;
139 Объявляет — std::size_t sizeB = kc*cols;
141 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockA, sizeA, blocking.blockA())
142 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockB, sizeB, blocking.blockB())
149 Объявляет — internal::constructor_without_unaligned_array_assert a;
150 Объявляет — Matrix<Scalar,SmallPanelWidth,SmallPanelWidth,LhsStorageOrder> triangularBuffer(a);
151 Вызывает triangularBuffer.setZero()
152 Если ((Mode&ZeroDiag)==ZeroDiag)
153   Вызывает triangularBuffer.diagonal().setZero()
154 Иначе
155   Вызывает triangularBuffer.diagonal().setOnes()
157 Объявляет — gebp_kernel<Scalar, Scalar, Index, ResMapper, Traits::mr, Traits::nr, ConjugateLhs, ConjugateRhs> gebp_kernel;
158 Объявляет — gemm_pack_lhs<Scalar, Index, LhsMapper, Traits::mr, Traits::LhsProgress, typename Traits::LhsPacket4Packing, LhsStorageOrder> pack_lhs;
159 Объявляет — gemm_pack_rhs<Scalar, Index, RhsMapper, Traits::nr,RhsStorageOrder> pack_rhs;
161 Цикл — for(Index k2=IsLower ? depth : 0; IsLower ? k2>0 : k2<depth; IsLower ? k2-=kc : k2+=kc)
165   Объявляет — Index actual_kc = (std::min)(IsLower ? k2 : depth-k2, kc);
166   Объявляет — Index actual_k2 = IsLower ? k2-actual_kc : k2;
169   Если ((!IsLower)&&(k2<rows)&&(k2+actual_kc>rows))
171     Записывает в actual_kc значение rows-k2
172     Записывает в k2 значение k2+actual_kc-kc
175   Вызывает pack_rhs(blockB, rhs.getSubMapper(actual_k2,0), actual_kc, cols)
183   Если (IsLower || actual_k2<rows)
186     Цикл — for (Index k1=0; k1<actual_kc; k1+=panelWidth)
188       Объявляет — Index actualPanelWidth = std::min<Index>(actual_kc-k1, panelWidth);
189       Объявляет — Index lengthTarget = IsLower ? actual_kc-k1-actualPanelWidth : k1;
190       Объявляет — Index startBlock = actual_k2+k1;
191       Объявляет — Index blockBOffset = k1;
196       Цикл — for (Index k=0;k<actualPanelWidth;++k)
198         Если (SetDiag)
199           Записывает в triangularBuffer.coeffRef(k,k) значение lhs(startBlock+k,startBlock+k)
200         Цикл — for (Index i=IsLower ? k+1 : 0; IsLower ? i<actualPanelWidth : i<k; ++i)
201           Записывает в triangularBuffer.coeffRef(i,k) значение lhs(startBlock+i,startBlock+k)
203       Вызывает pack_lhs(blockA, LhsMapper(triangularBuffer.data(), triangularBuffer.outerStride()), actualPanelWidth, actualPanelWidth)
205       Вызывает gebp_kernel(res.getSubMapper(startBlock, 0), blockA, blockB, actualPanelWidth, actualPanelWidth, cols, alpha, actualPanelWidth, actual_kc, 0, blockBOffset)
210       Если (lengthTarget>0)
212         Объявляет — Index startTarget = IsLower ? actual_k2+k1+actualPanelWidth : actual_k2;
214         Вызывает pack_lhs(blockA, lhs.getSubMapper(startTarget,startBlock), actualPanelWidth, lengthTarget)
216         Вызывает gebp_kernel(res.getSubMapper(startTarget, 0), blockA, blockB, lengthTarget, actualPanelWidth, cols, alpha, actualPanelWidth, actual_kc, 0, blockBOffset)
224   Объявляет — Index start = IsLower ? k2 : 0;
225   Объявляет — Index end = IsLower ? rows : (std::min)(actual_k2,rows);
226   Цикл — for(Index i2=start; i2<end; i2+=mc)
228     Объявляет — const Index actual_mc = (std::min)(i2+mc,end)-i2;
229     Вызывает gemm_pack_lhs<Scalar, Index, LhsMapper, Traits::mr,Traits::LhsProgress, typename Traits::LhsPacket4Packing, LhsStorageOrder,false>() (blockA, lhs.getSubMapper(i2, actual_k2), actual_kc, actual_mc)
232     Вызывает gebp_kernel(res.getSubMapper(i2, 0), blockA, blockB, actual_mc, actual_kc, cols, alpha, -1, -1, 0, 0)
```

<a id="sym-1795821"></a>

## Eigen::internal::product_triangular_matrix_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixMatrix.h, строка 255 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::product_triangular_matrix_matrix::run(Index _rows,Index _cols,Index _depth,const Scalar * _lhs,Index lhsStride,const Scalar * _rhs,Index rhsStride,Scalar * res,Index resIncr,Index resStride,const Scalar & alpha,level3_blocking<Scalar,Scalar> & blocking)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1796.md#sym-1795820) · [вариант 2](symbols-1796.md#sym-1795822)

<a id="sym-1795822"></a>

## Eigen::internal::product_triangular_matrix_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixMatrix.h, строка 269 · function

```
EIGEN_DONT_INLINE void Eigen::internal::product_triangular_matrix_matrix::run(Index _rows,Index _cols,Index _depth,const Scalar * _lhs,Index lhsStride,const Scalar * _rhs,Index rhsStride,Scalar * _res,Index resIncr,Index resStride,const Scalar & alpha,level3_blocking<Scalar,Scalar> & blocking)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_TRIANGULAR_MATRIX_MATRIX_H
```

Границы Ctags · строки 269–395

```
276 Объявляет — const Index PacketBytes = packet_traits<Scalar>::size*sizeof(Scalar);
278 Объявляет — Index diagSize = (std::min)(_cols,_depth);
279 Объявляет — Index rows = _rows;
280 Объявляет — Index depth = IsLower ? _depth : diagSize;
281 Объявляет — Index cols = IsLower ? diagSize : _cols;
283 Операция — typedef const_blas_data_mapper<Scalar, Index, LhsStorageOrder> LhsMapper;
284 Операция — typedef const_blas_data_mapper<Scalar, Index, RhsStorageOrder> RhsMapper;
285 Операция — typedef blas_data_mapper<typename Traits::ResScalar, Index, ColMajor, Unaligned, ResInnerStride> ResMapper;
286 Объявляет — LhsMapper lhs(_lhs,lhsStride);
287 Объявляет — RhsMapper rhs(_rhs,rhsStride);
288 Объявляет — ResMapper res(_res, resStride, resIncr);
290 Объявляет — Index kc = blocking.kc();
291 Объявляет — Index mc = (std::min)(rows,blocking.mc());
293 Объявляет — std::size_t sizeA = kc*mc;
294 Объявляет — std::size_t sizeB = kc*cols+EIGEN_MAX_ALIGN_BYTES/sizeof(Scalar);
296 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockA, sizeA, blocking.blockA())
297 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockB, sizeB, blocking.blockB())
299 Объявляет — internal::constructor_without_unaligned_array_assert a;
300 Объявляет — Matrix<Scalar,SmallPanelWidth,SmallPanelWidth,RhsStorageOrder> triangularBuffer(a);
301 Вызывает triangularBuffer.setZero()
302 Если ((Mode&ZeroDiag)==ZeroDiag)
303   Вызывает triangularBuffer.diagonal().setZero()
304 Иначе
305   Вызывает triangularBuffer.diagonal().setOnes()
307 Объявляет — gebp_kernel<Scalar, Scalar, Index, ResMapper, Traits::mr, Traits::nr, ConjugateLhs, ConjugateRhs> gebp_kernel;
308 Объявляет — gemm_pack_lhs<Scalar, Index, LhsMapper, Traits::mr, Traits::LhsProgress, typename Traits::LhsPacket4Packing, LhsStorageOrder> pack_lhs;
309 Объявляет — gemm_pack_rhs<Scalar, Index, RhsMapper, Traits::nr,RhsStorageOrder> pack_rhs;
310 Объявляет — gemm_pack_rhs<Scalar, Index, RhsMapper, Traits::nr,RhsStorageOrder,false,true> pack_rhs_panel;
312 Цикл — for(Index k2=IsLower ? 0 : depth; IsLower ? k2<depth : k2>0; IsLower ? k2+=kc : k2-=kc)
316   Объявляет — Index actual_kc = (std::min)(IsLower ? depth-k2 : k2, kc);
317   Объявляет — Index actual_k2 = IsLower ? k2 : k2-actual_kc;
320   Если (IsLower && (k2<cols) && (actual_k2+actual_kc>cols))
322     Записывает в actual_kc значение cols-k2
323     Записывает в k2 значение actual_k2 + actual_kc - kc
327   Объявляет — Index rs = IsLower ? (std::min)(cols,actual_k2) : cols - k2;
329   Объявляет — Index ts = (IsLower && actual_k2>=cols) ? 0 : actual_kc;
331   Объявляет — Scalar* geb = blockB+ts*ts;
332   Записывает в geb значение geb + internal::first_aligned<PacketBytes>(geb,PacketBytes/sizeof(Scalar))
334   Вызывает pack_rhs(geb, rhs.getSubMapper(actual_k2,IsLower ? 0 : k2), actual_kc, rs)
337   Если (ts>0)
339     Цикл — for (Index j2=0; j2<actual_kc; j2+=SmallPanelWidth)
341       Объявляет — Index actualPanelWidth = std::min<Index>(actual_kc-j2, SmallPanelWidth);
342       Объявляет — Index actual_j2 = actual_k2 + j2;
343       Объявляет — Index panelOffset = IsLower ? j2+actualPanelWidth : 0;
344       Объявляет — Index panelLength = IsLower ? actual_kc-j2-actualPanelWidth : j2;
346       Вызывает pack_rhs_panel(blockB+j2*actual_kc, rhs.getSubMapper(actual_k2+panelOffset, actual_j2), panelLength, actualPanelWidth, actual_kc, panelOffset)
352       Цикл — for (Index j=0;j<actualPanelWidth;++j)
354         Если (SetDiag)
355           Записывает в triangularBuffer.coeffRef(j,j) значение rhs(actual_j2+j,actual_j2+j)
356         Цикл — for (Index k=IsLower ? j+1 : 0; IsLower ? k<actualPanelWidth : k<j; ++k)
357           Записывает в triangularBuffer.coeffRef(k,j) значение rhs(actual_j2+k,actual_j2+j)
360       Вызывает pack_rhs_panel(blockB+j2*actual_kc, RhsMapper(triangularBuffer.data(), triangularBuffer.outerStride()), actualPanelWidth, actualPanelWidth, actual_kc, j2)
367   Цикл — for (Index i2=0; i2<rows; i2+=mc)
369     Объявляет — const Index actual_mc = (std::min)(mc,rows-i2);
370     Вызывает pack_lhs(blockA, lhs.getSubMapper(i2, actual_k2), actual_kc, actual_mc)
373     Если (ts>0)
375       Цикл — for (Index j2=0; j2<actual_kc; j2+=SmallPanelWidth)
377         Объявляет — Index actualPanelWidth = std::min<Index>(actual_kc-j2, SmallPanelWidth);
378         Объявляет — Index panelLength = IsLower ? actual_kc-j2 : j2+actualPanelWidth;
379         Объявляет — Index blockOffset = IsLower ? j2 : 0;
381         Вызывает gebp_kernel(res.getSubMapper(i2, actual_k2 + j2), blockA, blockB+j2*actual_kc, actual_mc, panelLength, actualPanelWidth, alpha, actual_kc, actual_kc, // strides blockOffset, blockOffset)
389     Вызывает gebp_kernel(res.getSubMapper(i2, IsLower ? 0 : k2), blockA, geb, actual_mc, actual_kc, rs, alpha, -1, -1, 0, 0)
```

<a id="sym-1795823"></a>

## Eigen::internal::triangular_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixMatrix.h, строка 407 · function

```
void Eigen::internal::triangular_product_impl::run(Dest & dst,const Lhs & a_lhs,const Rhs & a_rhs,const typename Dest::Scalar & alpha)
```

AST · строки 407–465

```
409 Операция — typedef typename Lhs::Scalar LhsScalar;
410 Операция — typedef typename Rhs::Scalar RhsScalar;
411 Операция — typedef typename Dest::Scalar Scalar;
413 Операция — typedef internal::blas_traits<Lhs> LhsBlasTraits;
414 Операция — typedef typename LhsBlasTraits::DirectLinearAccessType ActualLhsType;
415 Операция — typedef typename internal::remove_all<ActualLhsType>::type ActualLhsTypeCleaned;
416 Операция — typedef internal::blas_traits<Rhs> RhsBlasTraits;
417 Операция — typedef typename RhsBlasTraits::DirectLinearAccessType ActualRhsType;
418 Операция — typedef typename internal::remove_all<ActualRhsType>::type ActualRhsTypeCleaned;
420 Объявляет — typename internal::add_const_on_value_type<ActualLhsType>::type lhs = LhsBlasTraits::extract(a_lhs);
421 Объявляет — typename internal::add_const_on_value_type<ActualRhsType>::type rhs = RhsBlasTraits::extract(a_rhs);
423 Объявляет — LhsScalar lhs_alpha = LhsBlasTraits::extractScalarFactor(a_lhs);
424 Объявляет — RhsScalar rhs_alpha = RhsBlasTraits::extractScalarFactor(a_rhs);
425 Объявляет — Scalar actualAlpha = alpha * lhs_alpha * rhs_alpha;
427 Операция — typedef internal::gemm_blocking_space<(Dest::Flags&RowMajorBit) ? RowMajor : ColMajor,Scalar,Scalar, Lhs::MaxRowsAtCompileTime, Rhs::MaxColsAtCompileTime, Lhs::MaxColsAtCompileTime,4> BlockingType;
430 Операция — enum { IsLower = (Mode&Lower) == Lower }
431 Объявляет — Index stripedRows = ((!LhsIsTriangular) || (IsLower)) ? lhs.rows() : (std::min)(lhs.rows(),lhs.cols());
432 Объявляет — Index stripedCols = ((LhsIsTriangular) || (!IsLower)) ? rhs.cols() : (std::min)(rhs.cols(),rhs.rows());
433 Объявляет — Index stripedDepth = LhsIsTriangular ? ((!IsLower) ? lhs.cols() : (std::min)(lhs.cols(),lhs.rows())) : ((IsLower) ? rhs.rows() : (std::min)(rhs.rows(),rhs.cols()));
436 Объявляет — BlockingType blocking(stripedRows, stripedCols, stripedDepth, 1, false);
438 Вызывает internal::product_triangular_matrix_matrix<Scalar, Index, Mode, LhsIsTriangular, (internal::traits<ActualLhsTypeCleaned>::Flags&RowMajorBit) ? RowMajor : ColMajor, LhsBlasTraits::NeedToConjugate, (internal::traits<ActualRhsTypeCleaned>::Flags&RowMajorBit) ? RowMajor : ColMajor, RhsBlasTraits::NeedToConjugate, (internal::traits<Dest >::Flags&RowMajorBit) ? RowMajor : ColMajor, Dest::InnerStrideAtCompileTime> ::run( stripedRows, stripedCols, stripedDepth, // sizes &lhs.coeffRef(0,0), lhs.outerStride(), // lhs info &rhs.coeffRef(0,0), rhs.outerStride(), // rhs info &dst.coeffRef(0,0), dst.innerStride(), dst.outerStride(), // result info actualAlpha, blocking )
452 Если ((Mode&UnitDiag)==UnitDiag)
454   Если (LhsIsTriangular && lhs_alpha!=LhsScalar(1))
456     Объявляет — Index diagSize = (std::min)(lhs.rows(),lhs.cols());
457     Обновляет dst.topRows(diagSize) операцией -= с ((lhs_alpha-LhsScalar(1))*a_rhs).topRows(diagSize)
459   Иначе
459     Если ((!LhsIsTriangular) && rhs_alpha!=RhsScalar(1))
461       Объявляет — Index diagSize = (std::min)(rhs.rows(),rhs.cols());
462       Обновляет dst.leftCols(diagSize) операцией -= с (rhs_alpha-RhsScalar(1))*a_lhs.leftCols(diagSize)
```

<a id="sym-1795824"></a>

## Eigen::internal::triangular_matrix_vector_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixVector.h, строка 29 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::triangular_matrix_vector_product::run(Index _rows,Index _cols,const LhsScalar * _lhs,Index lhsStride,const RhsScalar * _rhs,Index rhsIncr,ResScalar * _res,Index resIncr,const RhsScalar & alpha)
```

[Разбор связанной реализации](symbols-1796.md#sym-1795825)

<a id="sym-1795825"></a>

## Eigen::internal::triangular_matrix_vector_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixVector.h, строка 35 · function

```
EIGEN_DONT_INLINE void Eigen::internal::triangular_matrix_vector_product::run(Index _rows,Index _cols,const LhsScalar * _lhs,Index lhsStride,const RhsScalar * _rhs,Index rhsIncr,ResScalar * _res,Index resIncr,const RhsScalar & alpha)
```

AST · строки 35–89

```
38 Объявляет — static const Index PanelWidth = EIGEN_TUNE_TRIANGULAR_PANEL_WIDTH;
39 Объявляет — Index size = (std::min)(_rows,_cols);
40 Объявляет — Index rows = IsLower ? _rows : (std::min)(_rows,_cols);
41 Объявляет — Index cols = IsLower ? (std::min)(_rows,_cols) : _cols;
43 Операция — typedef Map<const Matrix<LhsScalar,Dynamic,Dynamic,ColMajor>, 0, OuterStride<> > LhsMap;
44 Объявляет — const LhsMap lhs(_lhs,rows,cols,OuterStride<>(lhsStride));
45 Объявляет — typename conj_expr_if<ConjLhs,LhsMap>::type cjLhs(lhs);
47 Операция — typedef Map<const Matrix<RhsScalar,Dynamic,1>, 0, InnerStride<> > RhsMap;
48 Объявляет — const RhsMap rhs(_rhs,cols,InnerStride<>(rhsIncr));
49 Объявляет — typename conj_expr_if<ConjRhs,RhsMap>::type cjRhs(rhs);
51 Операция — typedef Map<Matrix<ResScalar,Dynamic,1> > ResMap;
52 Объявляет — ResMap res(_res,rows);
54 Операция — typedef const_blas_data_mapper<LhsScalar,Index,ColMajor> LhsMapper;
55 Операция — typedef const_blas_data_mapper<RhsScalar,Index,RowMajor> RhsMapper;
57 Цикл — for (Index pi=0; pi<size; pi+=PanelWidth)
59   Объявляет — Index actualPanelWidth = (std::min)(PanelWidth, size-pi);
60   Цикл — for (Index k=0; k<actualPanelWidth; ++k)
62     Объявляет — Index i = pi + k;
63     Объявляет — Index s = IsLower ? ((HasUnitDiag||HasZeroDiag) ? i+1 : i ) : pi;
64     Объявляет — Index r = IsLower ? actualPanelWidth-k : k+1;
65     Если ((!(HasUnitDiag||HasZeroDiag)) || (--r)>0)
66       Обновляет res.segment(s,r) операцией += с (alpha * cjRhs.coeff(i)) * cjLhs.col(i).segment(s,r)
67     Если (HasUnitDiag)
68       Обновляет res.coeffRef(i) операцией += с alpha * cjRhs.coeff(i)
70   Объявляет — Index r = IsLower ? rows - pi - actualPanelWidth : pi;
71   Если (r>0)
73     Объявляет — Index s = IsLower ? pi+actualPanelWidth : 0;
74     Вызывает general_matrix_vector_product<Index,LhsScalar,LhsMapper,ColMajor,ConjLhs,RhsScalar,RhsMapper,ConjRhs,BuiltIn>::run( r, actualPanelWidth, LhsMapper(&lhs.coeffRef(s,pi), lhsStride), RhsMapper(&rhs.coeffRef(pi), rhsIncr), &res.coeffRef(s), resIncr, alpha)
81 Если ((!IsLower) && cols>size)
83   Вызывает general_matrix_vector_product<Index,LhsScalar,LhsMapper,ColMajor,ConjLhs,RhsScalar,RhsMapper,ConjRhs>::run( rows, cols-size, LhsMapper(&lhs.coeffRef(0,size), lhsStride), RhsMapper(&rhs.coeffRef(size), rhsIncr), _res, resIncr, alpha)
```

<a id="sym-1795826"></a>

## Eigen::internal::triangular_matrix_vector_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixVector.h, строка 100 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::triangular_matrix_vector_product::run(Index _rows,Index _cols,const LhsScalar * _lhs,Index lhsStride,const RhsScalar * _rhs,Index rhsIncr,ResScalar * _res,Index resIncr,const ResScalar & alpha)
```

[Разбор связанной реализации](symbols-1796.md#sym-1795827)

<a id="sym-1795827"></a>

## Eigen::internal::triangular_matrix_vector_product::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixVector.h, строка 106 · function

```
EIGEN_DONT_INLINE void Eigen::internal::triangular_matrix_vector_product::run(Index _rows,Index _cols,const LhsScalar * _lhs,Index lhsStride,const RhsScalar * _rhs,Index rhsIncr,ResScalar * _res,Index resIncr,const ResScalar & alpha)
```

AST · строки 106–160

```
109 Объявляет — static const Index PanelWidth = EIGEN_TUNE_TRIANGULAR_PANEL_WIDTH;
110 Объявляет — Index diagSize = (std::min)(_rows,_cols);
111 Объявляет — Index rows = IsLower ? _rows : diagSize;
112 Объявляет — Index cols = IsLower ? diagSize : _cols;
114 Операция — typedef Map<const Matrix<LhsScalar,Dynamic,Dynamic,RowMajor>, 0, OuterStride<> > LhsMap;
115 Объявляет — const LhsMap lhs(_lhs,rows,cols,OuterStride<>(lhsStride));
116 Объявляет — typename conj_expr_if<ConjLhs,LhsMap>::type cjLhs(lhs);
118 Операция — typedef Map<const Matrix<RhsScalar,Dynamic,1> > RhsMap;
119 Объявляет — const RhsMap rhs(_rhs,cols);
120 Объявляет — typename conj_expr_if<ConjRhs,RhsMap>::type cjRhs(rhs);
122 Операция — typedef Map<Matrix<ResScalar,Dynamic,1>, 0, InnerStride<> > ResMap;
123 Объявляет — ResMap res(_res,rows,InnerStride<>(resIncr));
125 Операция — typedef const_blas_data_mapper<LhsScalar,Index,RowMajor> LhsMapper;
126 Операция — typedef const_blas_data_mapper<RhsScalar,Index,RowMajor> RhsMapper;
128 Цикл — for (Index pi=0; pi<diagSize; pi+=PanelWidth)
130   Объявляет — Index actualPanelWidth = (std::min)(PanelWidth, diagSize-pi);
131   Цикл — for (Index k=0; k<actualPanelWidth; ++k)
133     Объявляет — Index i = pi + k;
134     Объявляет — Index s = IsLower ? pi : ((HasUnitDiag||HasZeroDiag) ? i+1 : i);
135     Объявляет — Index r = IsLower ? k+1 : actualPanelWidth-k;
136     Если ((!(HasUnitDiag||HasZeroDiag)) || (--r)>0)
137       Обновляет res.coeffRef(i) операцией += с alpha * (cjLhs.row(i).segment(s,r).cwiseProduct(cjRhs.segment(s,r).transpose())).sum()
138     Если (HasUnitDiag)
139       Обновляет res.coeffRef(i) операцией += с alpha * cjRhs.coeff(i)
141   Объявляет — Index r = IsLower ? pi : cols - pi - actualPanelWidth;
142   Если (r>0)
144     Объявляет — Index s = IsLower ? 0 : pi + actualPanelWidth;
145     Вызывает general_matrix_vector_product<Index,LhsScalar,LhsMapper,RowMajor,ConjLhs,RhsScalar,RhsMapper,ConjRhs,BuiltIn>::run( actualPanelWidth, r, LhsMapper(&lhs.coeffRef(pi,s), lhsStride), RhsMapper(&rhs.coeffRef(s), rhsIncr), &res.coeffRef(pi), resIncr, alpha)
152 Если (IsLower && rows>diagSize)
154   Вызывает general_matrix_vector_product<Index,LhsScalar,LhsMapper,RowMajor,ConjLhs,RhsScalar,RhsMapper,ConjRhs>::run( rows-diagSize, cols, LhsMapper(&lhs.coeffRef(diagSize,0), lhsStride), RhsMapper(&rhs.coeffRef(0), rhsIncr), &res.coeffRef(diagSize), resIncr, alpha)
```

<a id="sym-1795828"></a>

## Eigen::internal::triangular_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixVector.h, строка 176 · function

```
void Eigen::internal::triangular_product_impl::run(Dest & dst,const Lhs & lhs,const Rhs & rhs,const typename Dest::Scalar & alpha)
```

AST · строки 176–181

```
178 Вызывает eigen_assert(dst.rows()==lhs.rows() && dst.cols()==rhs.cols())
180 Вызывает internal::trmv_selector<Mode,(int(internal::traits<Lhs>::Flags)&RowMajorBit) ? RowMajor : ColMajor>::run(lhs, rhs, dst, alpha)
```

<a id="sym-1795829"></a>

## Eigen::internal::triangular_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixVector.h, строка 187 · function

```
void Eigen::internal::triangular_product_impl::run(Dest & dst,const Lhs & lhs,const Rhs & rhs,const typename Dest::Scalar & alpha)
```

AST · строки 187–195

```
189 Вызывает eigen_assert(dst.rows()==lhs.rows() && dst.cols()==rhs.cols())
191 Объявляет — Transpose<Dest> dstT(dst);
192 Вызывает internal::trmv_selector<(Mode & (UnitDiag|ZeroDiag)) | ((Mode & Lower) ? Upper : Lower), (int(internal::traits<Rhs>::Flags)&RowMajorBit) ? ColMajor : RowMajor> ::run(rhs.transpose(),lhs.transpose(), dstT, alpha)
```

<a id="sym-1795830"></a>

## Eigen::internal::trmv_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixVector.h, строка 207 · function

```
void Eigen::internal::trmv_selector::run(const Lhs & lhs,const Rhs & rhs,Dest & dest,const typename Dest::Scalar & alpha)
```

AST с фрагментами · строки 207–284

```
209 Операция — typedef typename Lhs::Scalar LhsScalar;
210 Операция — typedef typename Rhs::Scalar RhsScalar;
211 Операция — typedef typename Dest::Scalar ResScalar;
212 Операция — typedef typename Dest::RealScalar RealScalar;
214 Операция — typedef internal::blas_traits<Lhs> LhsBlasTraits;
215 Операция — typedef typename LhsBlasTraits::DirectLinearAccessType ActualLhsType;
216 Операция — typedef internal::blas_traits<Rhs> RhsBlasTraits;
217 Операция — typedef typename RhsBlasTraits::DirectLinearAccessType ActualRhsType;
219 Операция — typedef Map<Matrix<ResScalar,Dynamic,1>, EIGEN_PLAIN_ENUM_MIN(AlignedMax,internal::packet_traits<ResScalar>::size)> MappedDest;
221 Объявляет — typename internal::add_const_on_value_type<ActualLhsType>::type actualLhs = LhsBlasTraits::extract(lhs);
222 Объявляет — typename internal::add_const_on_value_type<ActualRhsType>::type actualRhs = RhsBlasTraits::extract(rhs);
224 Объявляет — LhsScalar lhs_alpha = LhsBlasTraits::extractScalarFactor(lhs);
225 Объявляет — RhsScalar rhs_alpha = RhsBlasTraits::extractScalarFactor(rhs);
226 Объявляет — ResScalar actualAlpha = alpha * lhs_alpha * rhs_alpha;
228 Операция — enum { // FIXME find a way to allow an inner stride on the result if packet_traits<Scalar>::size==1 // on, the other hand it is good for the cache to pack the vector anyways... EvalToDestAtCompileTime = Dest::InnerStrideAtCompileTime==1, ComplexByReal = (NumTraits<LhsScalar>::IsComplex) && (!NumTraits<RhsScalar>::IsComplex), MightCannotUseDest = (Dest::InnerStrideAtCompileTime!=1) || ComplexByReal }
236 Объявляет — gemv_static_vector_if<ResScalar,Dest::SizeAtCompileTime,Dest::MaxSizeAtCompileTime,MightCannotUseDest> static_dest;
238 Объявляет — bool alphaIsCompatible = (!ComplexByReal) || (numext::imag(actualAlpha)==RealScalar(0));
239 Объявляет — bool evalToDest = EvalToDestAtCompileTime && alphaIsCompatible;
241 Объявляет — RhsScalar compatibleAlpha = get_factor<ResScalar,RhsScalar>::run(actualAlpha);
243 Вызывает ei_declare_aligned_stack_constructed_variable(ResScalar,actualDestPtr,dest.size(), evalToDest ? dest.data() : static_dest.data())
246 Если (!evalToDest)
248   Ветка препроцессора — #ifdef EIGEN_DENSE_STORAGE_CTOR_PLUGIN
249     Объявляет — Index size = dest.size();
250     Операция — EIGEN_DENSE_STORAGE_CTOR_PLUGIN
252   Если (!alphaIsCompatible)
254     Вызывает MappedDest(actualDestPtr, dest.size()).setZero()
255     Записывает в compatibleAlpha значение RhsScalar(1)
257   Иначе
258     Записывает в MappedDest(actualDestPtr, dest.size()) значение dest
261 Вызывает internal::triangular_matrix_vector_product <Index,Mode, LhsScalar, LhsBlasTraits::NeedToConjugate, RhsScalar, RhsBlasTraits::NeedToConjugate, ColMajor> ::run(actualLhs.rows(),actualLhs.cols(), actualLhs.data(),actualLhs.outerStride(), actualRhs.data(),actualRhs.innerStride(), actualDestPtr,1,compatibleAlpha)
271 Если (!evalToDest)
273   Если (!alphaIsCompatible)
274     Обновляет dest операцией += с actualAlpha * MappedDest(actualDestPtr, dest.size())
275   Иначе
276     Записывает в dest значение MappedDest(actualDestPtr, dest.size())
279 Если ( ((Mode&UnitDiag)==UnitDiag) && (lhs_alpha!=LhsScalar(1)) )
281   Объявляет — Index diagSize = (std::min)(lhs.rows(),lhs.cols());
282   Обновляет dest.head(diagSize) операцией -= с (lhs_alpha-LhsScalar(1))*rhs.head(diagSize)
```

<a id="sym-1795831"></a>

## Eigen::internal::trmv_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularMatrixVector.h, строка 290 · function

```
void Eigen::internal::trmv_selector::run(const Lhs & lhs,const Rhs & rhs,Dest & dest,const typename Dest::Scalar & alpha)
```

AST с фрагментами · строки 290–343

```
292 Операция — typedef typename Lhs::Scalar LhsScalar;
293 Операция — typedef typename Rhs::Scalar RhsScalar;
294 Операция — typedef typename Dest::Scalar ResScalar;
296 Операция — typedef internal::blas_traits<Lhs> LhsBlasTraits;
297 Операция — typedef typename LhsBlasTraits::DirectLinearAccessType ActualLhsType;
298 Операция — typedef internal::blas_traits<Rhs> RhsBlasTraits;
299 Операция — typedef typename RhsBlasTraits::DirectLinearAccessType ActualRhsType;
300 Операция — typedef typename internal::remove_all<ActualRhsType>::type ActualRhsTypeCleaned;
302 Объявляет — typename add_const<ActualLhsType>::type actualLhs = LhsBlasTraits::extract(lhs);
303 Объявляет — typename add_const<ActualRhsType>::type actualRhs = RhsBlasTraits::extract(rhs);
305 Объявляет — LhsScalar lhs_alpha = LhsBlasTraits::extractScalarFactor(lhs);
306 Объявляет — RhsScalar rhs_alpha = RhsBlasTraits::extractScalarFactor(rhs);
307 Объявляет — ResScalar actualAlpha = alpha * lhs_alpha * rhs_alpha;
309 Операция — enum { DirectlyUseRhs = ActualRhsTypeCleaned::InnerStrideAtCompileTime==1 }
313 Объявляет — gemv_static_vector_if<RhsScalar,ActualRhsTypeCleaned::SizeAtCompileTime,ActualRhsTypeCleaned::MaxSizeAtCompileTime,!DirectlyUseRhs> static_rhs;
315 Вызывает ei_declare_aligned_stack_constructed_variable(RhsScalar,actualRhsPtr,actualRhs.size(), DirectlyUseRhs ? const_cast<RhsScalar*>(actualRhs.data()) : static_rhs.data())
318 Если (!DirectlyUseRhs)
320   Ветка препроцессора — #ifdef EIGEN_DENSE_STORAGE_CTOR_PLUGIN
321     Объявляет — Index size = actualRhs.size();
322     Операция — EIGEN_DENSE_STORAGE_CTOR_PLUGIN
324   Записывает в Map<typename ActualRhsTypeCleaned::PlainObject>(actualRhsPtr, actualRhs.size()) значение actualRhs
327 Вызывает internal::triangular_matrix_vector_product <Index,Mode, LhsScalar, LhsBlasTraits::NeedToConjugate, RhsScalar, RhsBlasTraits::NeedToConjugate, RowMajor> ::run(actualLhs.rows(),actualLhs.cols(), actualLhs.data(),actualLhs.outerStride(), actualRhsPtr,1, dest.data(),dest.innerStride(), actualAlpha)
338 Если ( ((Mode&UnitDiag)==UnitDiag) && (lhs_alpha!=LhsScalar(1)) )
340   Объявляет — Index diagSize = (std::min)(lhs.rows(),lhs.cols());
341   Обновляет dest.head(diagSize) операцией -= с (lhs_alpha-LhsScalar(1))*rhs.head(diagSize)
```

<a id="sym-1795832"></a>

## Eigen::internal::triangular_solve_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularSolverMatrix.h, строка 21 · function

```
void Eigen::internal::triangular_solve_matrix::run(Index size,Index cols,const Scalar * tri,Index triStride,Scalar * _other,Index otherIncr,Index otherStride,level3_blocking<Scalar,Scalar> & blocking)
```

AST · строки 21–33

```
27 Вызывает triangular_solve_matrix< Scalar, Index, Side==OnTheLeft?OnTheRight:OnTheLeft, (Mode&UnitDiag) | ((Mode&Upper) ? Lower : Upper), NumTraits<Scalar>::IsComplex && Conjugate, TriStorageOrder==RowMajor ? ColMajor : RowMajor, ColMajor, OtherInnerStride> ::run(size, cols, tri, triStride, _other, otherIncr, otherStride, blocking)
```

<a id="sym-1795833"></a>

## Eigen::internal::triangular_solve_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularSolverMatrix.h, строка 41 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::triangular_solve_matrix::run(Index size,Index otherSize,const Scalar * _tri,Index triStride,Scalar * _other,Index otherIncr,Index otherStride,level3_blocking<Scalar,Scalar> & blocking)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1796.md#sym-1795834) · [вариант 2](symbols-1796.md#sym-1795836)

<a id="sym-1795834"></a>

## Eigen::internal::triangular_solve_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularSolverMatrix.h, строка 48 · function

```
EIGEN_DONT_INLINE void Eigen::internal::triangular_solve_matrix::run(Index size,Index otherSize,const Scalar * _tri,Index triStride,Scalar * _other,Index otherIncr,Index otherStride,level3_blocking<Scalar,Scalar> & blocking)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_TRIANGULAR_SOLVER_MATRIX_H
```

AST · строки 48–186

```
54 Объявляет — Index cols = otherSize;
56 Операция — typedef const_blas_data_mapper<Scalar, Index, TriStorageOrder> TriMapper;
57 Операция — typedef blas_data_mapper<Scalar, Index, ColMajor, Unaligned, OtherInnerStride> OtherMapper;
58 Объявляет — TriMapper tri(_tri, triStride);
59 Объявляет — OtherMapper other(_other, otherStride, otherIncr);
61 Операция — typedef gebp_traits<Scalar,Scalar> Traits;
63 Операция — enum { SmallPanelWidth = EIGEN_PLAIN_ENUM_MAX(Traits::mr,Traits::nr), IsLower = (Mode&Lower) == Lower }
68 Объявляет — Index kc = blocking.kc();
69 Объявляет — Index mc = (std::min)(size,blocking.mc());
71 Объявляет — std::size_t sizeA = kc*mc;
72 Объявляет — std::size_t sizeB = kc*cols;
74 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockA, sizeA, blocking.blockA())
75 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockB, sizeB, blocking.blockB())
77 Объявляет — conj_if<Conjugate> conj;
78 Объявляет — gebp_kernel<Scalar, Scalar, Index, OtherMapper, Traits::mr, Traits::nr, Conjugate, false> gebp_kernel;
79 Объявляет — gemm_pack_lhs<Scalar, Index, TriMapper, Traits::mr, Traits::LhsProgress, typename Traits::LhsPacket4Packing, TriStorageOrder> pack_lhs;
80 Объявляет — gemm_pack_rhs<Scalar, Index, OtherMapper, Traits::nr, ColMajor, false, true> pack_rhs;
84 Объявляет — std::ptrdiff_t l1, l2, l3;
85 Вызывает manage_caching_sizes(GetAction, &l1, &l2, &l3)
86 Объявляет — Index subcols = cols>0 ? l2/(4 * sizeof(Scalar) * std::max<Index>(otherStride,size)) : 0;
87 Записывает в subcols значение std::max<Index>((subcols/Traits::nr)*Traits::nr, Traits::nr)
89 Цикл — for(Index k2=IsLower ? 0 : size; IsLower ? k2<size : k2>0; IsLower ? k2+=kc : k2-=kc)
93   Объявляет — const Index actual_kc = (std::min)(IsLower ? size-k2 : k2, kc);
108   Цикл — for(Index j2=0; j2<cols; j2+=subcols)
110     Объявляет — Index actual_cols = (std::min)(cols-j2,subcols);
112     Цикл — for (Index k1=0; k1<actual_kc; k1+=SmallPanelWidth)
114       Объявляет — Index actualPanelWidth = std::min<Index>(actual_kc-k1, SmallPanelWidth);
116       Цикл — for (Index k=0; k<actualPanelWidth; ++k)
119         Объявляет — Index i = IsLower ? k2+k1+k : k2-k1-k-1;
120         Объявляет — Index rs = actualPanelWidth - k - 1;
121         Объявляет — Index s = TriStorageOrder==RowMajor ? (IsLower ? k2+k1 : i+1) : IsLower ? i+1 : i-rs;
124         Объявляет — Scalar a = (Mode & UnitDiag) ? Scalar(1) : Scalar(1)/conj(tri(i,i));
125         Цикл — for (Index j=j2; j<j2+actual_cols; ++j)
127           Если (TriStorageOrder==RowMajor)
129             Объявляет — Scalar b(0);
130             Объявляет — const Scalar* l = &tri(i,s);
131             Объявляет — typename OtherMapper::LinearMapper r = other.getLinearMapper(s,j);
132             Цикл — for (Index i3=0; i3<k; ++i3)
133               Обновляет b операцией += с conj(l[i3]) * r(i3)
135             Записывает в other(i,j) значение (other(i,j) - b)*a
137           Иначе
139             Объявляет — Scalar& otherij = other(i,j);
140             Обновляет otherij операцией *= с a
141             Объявляет — Scalar b = otherij;
142             Объявляет — typename OtherMapper::LinearMapper r = other.getLinearMapper(s,j);
143             Объявляет — typename TriMapper::LinearMapper l = tri.getLinearMapper(s,i);
144             Цикл — for (Index i3=0;i3<rs;++i3)
145               Обновляет r(i3) операцией -= с b * conj(l(i3))
150       Объявляет — Index lengthTarget = actual_kc-k1-actualPanelWidth;
151       Объявляет — Index startBlock = IsLower ? k2+k1 : k2-k1-actualPanelWidth;
152       Объявляет — Index blockBOffset = IsLower ? k1 : lengthTarget;
155       Вызывает pack_rhs(blockB+actual_kc*j2, other.getSubMapper(startBlock,j2), actualPanelWidth, actual_cols, actual_kc, blockBOffset)
158       Если (lengthTarget>0)
160         Объявляет — Index startTarget = IsLower ? k2+k1+actualPanelWidth : k2-actual_kc;
162         Вызывает pack_lhs(blockA, tri.getSubMapper(startTarget,startBlock), actualPanelWidth, lengthTarget)
164         Вызывает gebp_kernel(other.getSubMapper(startTarget,j2), blockA, blockB+actual_kc*j2, lengthTarget, actualPanelWidth, actual_cols, Scalar(-1), actualPanelWidth, actual_kc, 0, blockBOffset)
172   Объявляет — Index start = IsLower ? k2+kc : 0;
173   Объявляет — Index end = IsLower ? size : k2-kc;
174   Цикл — for(Index i2=start; i2<end; i2+=mc)
176     Объявляет — const Index actual_mc = (std::min)(mc,end-i2);
177     Если (actual_mc>0)
179       Вызывает pack_lhs(blockA, tri.getSubMapper(i2, IsLower ? k2 : k2-kc), actual_kc, actual_mc)
181       Вызывает gebp_kernel(other.getSubMapper(i2, 0), blockA, blockB, actual_mc, actual_kc, cols, Scalar(-1), -1, -1, 0, 0)
```

<a id="sym-1795835"></a>

## Eigen::internal::triangular_solve_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularSolverMatrix.h, строка 193 · prototype

```
EIGEN_DONT_INLINE void Eigen::internal::triangular_solve_matrix::run(Index size,Index otherSize,const Scalar * _tri,Index triStride,Scalar * _other,Index otherIncr,Index otherStride,level3_blocking<Scalar,Scalar> & blocking)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1796.md#sym-1795834) · [вариант 2](symbols-1796.md#sym-1795836)

<a id="sym-1795836"></a>

## Eigen::internal::triangular_solve_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularSolverMatrix.h, строка 200 · function

```
EIGEN_DONT_INLINE void Eigen::internal::triangular_solve_matrix::run(Index size,Index otherSize,const Scalar * _tri,Index triStride,Scalar * _other,Index otherIncr,Index otherStride,level3_blocking<Scalar,Scalar> & blocking)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_TRIANGULAR_SOLVER_MATRIX_H
```

AST · строки 200–331

```
206 Объявляет — Index rows = otherSize;
207 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
209 Операция — typedef blas_data_mapper<Scalar, Index, ColMajor, Unaligned, OtherInnerStride> LhsMapper;
210 Операция — typedef const_blas_data_mapper<Scalar, Index, TriStorageOrder> RhsMapper;
211 Объявляет — LhsMapper lhs(_other, otherStride, otherIncr);
212 Объявляет — RhsMapper rhs(_tri, triStride);
214 Операция — typedef gebp_traits<Scalar,Scalar> Traits;
215 Операция — enum { RhsStorageOrder = TriStorageOrder, SmallPanelWidth = EIGEN_PLAIN_ENUM_MAX(Traits::mr,Traits::nr), IsLower = (Mode&Lower) == Lower }
221 Объявляет — Index kc = blocking.kc();
222 Объявляет — Index mc = (std::min)(rows,blocking.mc());
224 Объявляет — std::size_t sizeA = kc*mc;
225 Объявляет — std::size_t sizeB = kc*size;
227 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockA, sizeA, blocking.blockA())
228 Вызывает ei_declare_aligned_stack_constructed_variable(Scalar, blockB, sizeB, blocking.blockB())
230 Объявляет — conj_if<Conjugate> conj;
231 Объявляет — gebp_kernel<Scalar, Scalar, Index, LhsMapper, Traits::mr, Traits::nr, false, Conjugate> gebp_kernel;
232 Объявляет — gemm_pack_rhs<Scalar, Index, RhsMapper, Traits::nr, RhsStorageOrder> pack_rhs;
233 Объявляет — gemm_pack_rhs<Scalar, Index, RhsMapper, Traits::nr, RhsStorageOrder,false,true> pack_rhs_panel;
234 Объявляет — gemm_pack_lhs<Scalar, Index, LhsMapper, Traits::mr, Traits::LhsProgress, typename Traits::LhsPacket4Packing, ColMajor, false, true> pack_lhs_panel;
236 Цикл — for(Index k2=IsLower ? size : 0; IsLower ? k2>0 : k2<size; IsLower ? k2-=kc : k2+=kc)
240   Объявляет — const Index actual_kc = (std::min)(IsLower ? k2 : size-k2, kc);
241   Объявляет — Index actual_k2 = IsLower ? k2-actual_kc : k2 ;
243   Объявляет — Index startPanel = IsLower ? 0 : k2+actual_kc;
244   Объявляет — Index rs = IsLower ? actual_k2 : size - actual_k2 - actual_kc;
245   Объявляет — Scalar* geb = blockB+actual_kc*actual_kc;
247   Если (rs>0)
247     Вызывает pack_rhs(geb, rhs.getSubMapper(actual_k2,startPanel), actual_kc, rs)
252   Цикл — for (Index j2=0; j2<actual_kc; j2+=SmallPanelWidth)
254     Объявляет — Index actualPanelWidth = std::min<Index>(actual_kc-j2, SmallPanelWidth);
255     Объявляет — Index actual_j2 = actual_k2 + j2;
256     Объявляет — Index panelOffset = IsLower ? j2+actualPanelWidth : 0;
257     Объявляет — Index panelLength = IsLower ? actual_kc-j2-actualPanelWidth : j2;
259     Если (panelLength>0)
260       Вызывает pack_rhs_panel(blockB+j2*actual_kc, rhs.getSubMapper(actual_k2+panelOffset, actual_j2), panelLength, actualPanelWidth, actual_kc, panelOffset)
267   Цикл — for(Index i2=0; i2<rows; i2+=mc)
269     Объявляет — const Index actual_mc = (std::min)(mc,rows-i2);
274     Цикл — for (Index j2 = IsLower ? (actual_kc - ((actual_kc%SmallPanelWidth) ? Index(actual_kc%SmallPanelWidth) : Index(SmallPanelWidth))) : 0; IsLower ? j2>=0 : j2<actual_kc; IsLower ? j2-=SmallPanelWidth : j2+=SmallPanelWidth)
281       Объявляет — Index actualPanelWidth = std::min<Index>(actual_kc-j2, SmallPanelWidth);
282       Объявляет — Index absolute_j2 = actual_k2 + j2;
283       Объявляет — Index panelOffset = IsLower ? j2+actualPanelWidth : 0;
284       Объявляет — Index panelLength = IsLower ? actual_kc - j2 - actualPanelWidth : j2;
287       Если (panelLength>0)
289         Вызывает gebp_kernel(lhs.getSubMapper(i2,absolute_j2), blockA, blockB+j2*actual_kc, actual_mc, panelLength, actualPanelWidth, Scalar(-1), actual_kc, actual_kc, // strides panelOffset, panelOffset)
298       Цикл — for (Index k=0; k<actualPanelWidth; ++k)
300         Объявляет — Index j = IsLower ? absolute_j2+actualPanelWidth-k-1 : absolute_j2+k;
302         Объявляет — typename LhsMapper::LinearMapper r = lhs.getLinearMapper(i2,j);
303         Цикл — for (Index k3=0; k3<k; ++k3)
305           Объявляет — Scalar b = conj(rhs(IsLower ? j+1+k3 : absolute_j2+k3,j));
306           Объявляет — typename LhsMapper::LinearMapper a = lhs.getLinearMapper(i2,IsLower ? j+1+k3 : absolute_j2+k3);
307           Цикл — for (Index i=0; i<actual_mc; ++i)
308             Обновляет r(i) операцией -= с a(i) * b
310         Если ((Mode & UnitDiag)==0)
312           Объявляет — Scalar inv_rjj = RealScalar(1)/conj(rhs(j,j));
313           Цикл — for (Index i=0; i<actual_mc; ++i)
314             Обновляет r(i) операцией *= с inv_rjj
319       Вызывает pack_lhs_panel(blockA, lhs.getSubMapper(i2,absolute_j2), actualPanelWidth, actual_mc, actual_kc, j2)
325     Если (rs>0)
326       Вызывает gebp_kernel(lhs.getSubMapper(i2, startPanel), blockA, geb, actual_mc, actual_kc, rs, Scalar(-1), -1, -1, 0, 0)
```

<a id="sym-1795837"></a>

## Eigen::internal::triangular_solve_vector::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularSolverVector.h, строка 20 · function

```
void Eigen::internal::triangular_solve_vector::run(Index size,const LhsScalar * _lhs,Index lhsStride,RhsScalar * rhs)
```

AST · строки 20–26

```
22 Вызывает triangular_solve_vector<LhsScalar,RhsScalar,Index,OnTheLeft, ((Mode&Upper)==Upper ? Lower : Upper) | (Mode&UnitDiag), Conjugate,StorageOrder==RowMajor?ColMajor:RowMajor >::run(size, _lhs, lhsStride, rhs)
```

<a id="sym-1795838"></a>

## Eigen::internal::triangular_solve_vector::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularSolverVector.h, строка 36 · function

```
void Eigen::internal::triangular_solve_vector::run(Index size,const LhsScalar * _lhs,Index lhsStride,RhsScalar * rhs)
```

AST · строки 36–84

```
38 Операция — typedef Map<const Matrix<LhsScalar,Dynamic,Dynamic,RowMajor>, 0, OuterStride<> > LhsMap;
39 Объявляет — const LhsMap lhs(_lhs,size,size,OuterStride<>(lhsStride));
41 Операция — typedef const_blas_data_mapper<LhsScalar,Index,RowMajor> LhsMapper;
42 Операция — typedef const_blas_data_mapper<RhsScalar,Index,ColMajor> RhsMapper;
44 Объявляет — typename internal::conditional< Conjugate, const CwiseUnaryOp<typename internal::scalar_conjugate_op<LhsScalar>,LhsMap>, const LhsMap&> ::type cjLhs(lhs);
49 Объявляет — static const Index PanelWidth = EIGEN_TUNE_TRIANGULAR_PANEL_WIDTH;
50 Цикл — for(Index pi=IsLower ? 0 : size; IsLower ? pi<size : pi>0; IsLower ? pi+=PanelWidth : pi-=PanelWidth)
54   Объявляет — Index actualPanelWidth = (std::min)(IsLower ? size - pi : pi, PanelWidth);
56   Объявляет — Index r = IsLower ? pi : size - pi;
57   Если (r > 0)
62     Объявляет — Index startRow = IsLower ? pi : pi-actualPanelWidth;
63     Объявляет — Index startCol = IsLower ? 0 : pi;
65     Вызывает general_matrix_vector_product<Index,LhsScalar,LhsMapper,RowMajor,Conjugate,RhsScalar,RhsMapper,false>::run( actualPanelWidth, r, LhsMapper(&lhs.coeffRef(startRow,startCol), lhsStride), RhsMapper(rhs + startCol, 1), rhs + startRow, 1, RhsScalar(-1))
73   Цикл — for(Index k=0; k<actualPanelWidth; ++k)
75     Объявляет — Index i = IsLower ? pi+k : pi-k-1;
76     Объявляет — Index s = IsLower ? pi : i+1;
77     Если (k>0)
78       Обновляет rhs[i] операцией -= с (cjLhs.row(i).segment(s,k).transpose().cwiseProduct(Map<const Matrix<RhsScalar,Dynamic,1> >(rhs+s,k))).sum()
80     Если ((!(Mode & UnitDiag)) && numext::not_equal_strict(rhs[i],RhsScalar(0)))
81       Обновляет rhs[i] операцией /= с cjLhs(i,i)
```

<a id="sym-1795839"></a>

## Eigen::internal::triangular_solve_vector::run

Source/ThirdParty/Eigen/Eigen/src/Core/products/TriangularSolverVector.h, строка 94 · function

```
void Eigen::internal::triangular_solve_vector::run(Index size,const LhsScalar * _lhs,Index lhsStride,RhsScalar * rhs)
```

AST · строки 94–141

```
96 Операция — typedef Map<const Matrix<LhsScalar,Dynamic,Dynamic,ColMajor>, 0, OuterStride<> > LhsMap;
97 Объявляет — const LhsMap lhs(_lhs,size,size,OuterStride<>(lhsStride));
98 Операция — typedef const_blas_data_mapper<LhsScalar,Index,ColMajor> LhsMapper;
99 Операция — typedef const_blas_data_mapper<RhsScalar,Index,ColMajor> RhsMapper;
100 Объявляет — typename internal::conditional<Conjugate, const CwiseUnaryOp<typename internal::scalar_conjugate_op<LhsScalar>,LhsMap>, const LhsMap& >::type cjLhs(lhs);
104 Объявляет — static const Index PanelWidth = EIGEN_TUNE_TRIANGULAR_PANEL_WIDTH;
106 Цикл — for(Index pi=IsLower ? 0 : size; IsLower ? pi<size : pi>0; IsLower ? pi+=PanelWidth : pi-=PanelWidth)
110   Объявляет — Index actualPanelWidth = (std::min)(IsLower ? size - pi : pi, PanelWidth);
111   Объявляет — Index startBlock = IsLower ? pi : pi-actualPanelWidth;
112   Объявляет — Index endBlock = IsLower ? pi + actualPanelWidth : 0;
114   Цикл — for(Index k=0; k<actualPanelWidth; ++k)
116     Объявляет — Index i = IsLower ? pi+k : pi-k-1;
117     Если (numext::not_equal_strict(rhs[i],RhsScalar(0)))
119       Если (!(Mode & UnitDiag))
120         Обновляет rhs[i] операцией /= с cjLhs.coeff(i,i)
122       Объявляет — Index r = actualPanelWidth - k - 1;
123       Объявляет — Index s = IsLower ? i+1 : i-r;
124       Если (r>0)
125         Обновляет Map<Matrix<RhsScalar,Dynamic,1> >(rhs+s,r) операцией -= с rhs[i] * cjLhs.col(i).segment(s,r)
128   Объявляет — Index r = IsLower ? size - endBlock : startBlock;
129   Если (r > 0)
134     Вызывает general_matrix_vector_product<Index,LhsScalar,LhsMapper,ColMajor,Conjugate,RhsScalar,RhsMapper,false>::run( r, actualPanelWidth, LhsMapper(&lhs.coeffRef(endBlock,startBlock), lhsStride), RhsMapper(rhs+startBlock, 1), rhs+endBlock, 1, RhsScalar(-1))
```

<a id="sym-1795840"></a>

## Eigen::internal::get_factor::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 43 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE To Eigen::internal::get_factor::run(const From & x)
```

Возвращает результат To с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает To(x)
```

<a id="sym-1795841"></a>

## Eigen::internal::get_factor::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 48 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename NumTraits<Scalar>::Real Eigen::internal::get_factor::run(const Scalar & x)
```

Возвращает результат numext::real с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает numext::real(x)
```

<a id="sym-1795842"></a>

## Eigen::internal::BlasVectorMapper::BlasVectorMapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 55 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::BlasVectorMapper::BlasVectorMapper(Scalar * data)
```

Границы Ctags · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1795843"></a>

## Eigen::internal::BlasVectorMapper::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 57 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Scalar Eigen::internal::BlasVectorMapper::operator ()(Index i) const
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

AST · строки 57–59

```
58 Возвращает m_data[i]
```

<a id="sym-1795844"></a>

## Eigen::internal::BlasVectorMapper::load

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 61 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Packet Eigen::internal::BlasVectorMapper::load(Index i) const
```

AST · строки 61–63

```
62 Возвращает ploadt<Packet, AlignmentType>(m_data + i)
```

<a id="sym-1795845"></a>

## Eigen::internal::BlasVectorMapper::aligned

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 66 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::BlasVectorMapper::aligned(Index i) const
```

AST · строки 66–68

```
67 Возвращает (UIntPtr(m_data+i)%sizeof(Packet))==0
```

<a id="sym-1795846"></a>

## Eigen::internal::BlasLinearMapper::BlasLinearMapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 81 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::BlasLinearMapper::BlasLinearMapper(Scalar * data,Index incr=1)
```

Границы Ctags · строки 81–86

```
84 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(incr)
85 Вызывает eigen_assert(incr==1)
```

<a id="sym-1795847"></a>

## Eigen::internal::BlasLinearMapper::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 88 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::BlasLinearMapper::prefetch(int i) const
```

AST · строки 88–90

```
89 Вызывает internal::prefetch(&operator()(i))
```

<a id="sym-1795848"></a>

## Eigen::internal::BlasLinearMapper::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 92 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Scalar & Eigen::internal::BlasLinearMapper::operator ()(Index i) const
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 92–94

```
93 Возвращает m_data[i]
```

<a id="sym-1795849"></a>

## Eigen::internal::BlasLinearMapper::loadPacket

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 97 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE PacketType Eigen::internal::BlasLinearMapper::loadPacket(Index i) const
```

AST · строки 97–99

```
98 Возвращает ploadt<PacketType, AlignmentType>(m_data + i)
```

<a id="sym-1795850"></a>

## Eigen::internal::BlasLinearMapper::storePacket

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 102 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::BlasLinearMapper::storePacket(Index i,const PacketType & p) const
```

AST · строки 102–104

```
103 Вызывает pstoret<Scalar, PacketType, AlignmentType>(m_data + i, p)
```

<a id="sym-1795851"></a>

## Eigen::internal::PacketBlockManagement::store

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 122 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::PacketBlockManagement::store(Scalar * to,const Index stride,Index i,Index j,const PacketBlock<Packet,n> & block) const
```

AST · строки 122–125

```
123 Вызывает pbm.store(to, stride, i, j, block)
124 Вызывает pstoreu<Scalar>(to + i + (j + idx)*stride, block.packet[idx])
```

<a id="sym-1795852"></a>

## Eigen::internal::PacketBlockManagement::store

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 133 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::PacketBlockManagement::store(Scalar * to,const Index stride,Index i,Index j,const PacketBlock<Packet,n> & block) const
```

AST · строки 133–136

```
134 Вызывает pbm.store(to, stride, i, j, block)
135 Вызывает pstoreu<Scalar>(to + j + (i + idx)*stride, block.packet[idx])
```

<a id="sym-1795853"></a>

## Eigen::internal::PacketBlockManagement::store

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 142 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::PacketBlockManagement::store(Scalar * to,const Index stride,Index i,Index j,const PacketBlock<Packet,n> & block) const
```

AST · строки 142–148

```
143 Вызывает EIGEN_UNUSED_VARIABLE(to)
144 Вызывает EIGEN_UNUSED_VARIABLE(stride)
145 Вызывает EIGEN_UNUSED_VARIABLE(i)
146 Вызывает EIGEN_UNUSED_VARIABLE(j)
147 Вызывает EIGEN_UNUSED_VARIABLE(block)
```

<a id="sym-1795854"></a>

## Eigen::internal::PacketBlockManagement::store

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 154 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::PacketBlockManagement::store(Scalar * to,const Index stride,Index i,Index j,const PacketBlock<Packet,n> & block) const
```

AST · строки 154–160

```
155 Вызывает EIGEN_UNUSED_VARIABLE(to)
156 Вызывает EIGEN_UNUSED_VARIABLE(stride)
157 Вызывает EIGEN_UNUSED_VARIABLE(i)
158 Вызывает EIGEN_UNUSED_VARIABLE(j)
159 Вызывает EIGEN_UNUSED_VARIABLE(block)
```

<a id="sym-1795855"></a>

## Eigen::internal::blas_data_mapper::blas_data_mapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 170 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::blas_data_mapper::blas_data_mapper(Scalar * data,Index stride,Index incr=1)
```

Границы Ctags · строки 170–175

```
173 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(incr)
174 Вызывает eigen_assert(incr==1)
```

<a id="sym-1795856"></a>

## Eigen::internal::blas_data_mapper::getSubMapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 178 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE blas_data_mapper<Scalar,Index,StorageOrder,AlignmentType> Eigen::internal::blas_data_mapper::getSubMapper(Index i,Index j) const
```

AST · строки 178–180

```
179 Возвращает blas_data_mapper<Scalar, Index, StorageOrder, AlignmentType>(&operator()(i, j), m_stride)
```

<a id="sym-1795857"></a>

## Eigen::internal::blas_data_mapper::getLinearMapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 182 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE LinearMapper Eigen::internal::blas_data_mapper::getLinearMapper(Index i,Index j) const
```

AST · строки 182–184

```
183 Возвращает LinearMapper(&operator()(i, j))
```

<a id="sym-1795858"></a>

## Eigen::internal::blas_data_mapper::getVectorMapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 186 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE VectorMapper Eigen::internal::blas_data_mapper::getVectorMapper(Index i,Index j) const
```

AST · строки 186–188

```
187 Возвращает VectorMapper(&operator()(i, j))
```

<a id="sym-1795859"></a>

## Eigen::internal::blas_data_mapper::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 192 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Scalar & Eigen::internal::blas_data_mapper::operator ()(Index i,Index j) const
```

Границы Ctags · строки 192–194

```
193 Возвращает m_data[StorageOrder==RowMajor ? j + i*m_stride : i + j*m_stride]
```

<a id="sym-1795860"></a>

## Eigen::internal::blas_data_mapper::loadPacket

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 197 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE PacketType Eigen::internal::blas_data_mapper::loadPacket(Index i,Index j) const
```

AST · строки 197–199

```
198 Возвращает ploadt<PacketType, AlignmentType>(&operator()(i, j))
```

<a id="sym-1795861"></a>

## Eigen::internal::blas_data_mapper::load

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 202 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE PacketT Eigen::internal::blas_data_mapper::load(Index i,Index j) const
```

AST · строки 202–204

```
203 Возвращает ploadt<PacketT, AlignmentT>(&operator()(i, j))
```

<a id="sym-1795862"></a>

## Eigen::internal::blas_data_mapper::scatterPacket

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 207 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::blas_data_mapper::scatterPacket(Index i,Index j,const SubPacket & p) const
```

AST · строки 207–209

```
208 Вызывает pscatter<Scalar, SubPacket>(&operator()(i, j), p, m_stride)
```

<a id="sym-1795863"></a>

## Eigen::internal::blas_data_mapper::gatherPacket

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 212 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE SubPacket Eigen::internal::blas_data_mapper::gatherPacket(Index i,Index j) const
```

AST · строки 212–214

```
213 Возвращает pgather<Scalar, SubPacket>(&operator()(i, j), m_stride)
```

<a id="sym-1795864"></a>

## Eigen::internal::blas_data_mapper::stride

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 216 · function

```
EIGEN_DEVICE_FUNC const Index Eigen::internal::blas_data_mapper::stride() const
```

AST · строки 216–216

```
216 Возвращает m_stride
```

<a id="sym-1795865"></a>

## Eigen::internal::blas_data_mapper::data

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 217 · function

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::internal::blas_data_mapper::data() const
```

AST · строки 217–217

```
217 Возвращает m_data
```

<a id="sym-1795866"></a>

## Eigen::internal::blas_data_mapper::firstAligned

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 219 · function

```
EIGEN_DEVICE_FUNC Index Eigen::internal::blas_data_mapper::firstAligned(Index size) const
```

AST · строки 219–224

```
220 Если (UIntPtr(m_data)%sizeof(Scalar))
221   Возвращает -1
223 Возвращает internal::first_default_aligned(m_data, size)
```

<a id="sym-1795867"></a>

## Eigen::internal::blas_data_mapper::storePacketBlock

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 227 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::blas_data_mapper::storePacketBlock(Index i,Index j,const PacketBlock<SubPacket,n> & block) const
```

AST · строки 227–230

```
228 Объявляет — PacketBlockManagement<Index, Scalar, SubPacket, n, n-1, StorageOrder> pbm;
229 Вызывает pbm.store(m_data, m_stride, i, j, block)
```

<a id="sym-1795868"></a>

## Eigen::internal::BlasLinearMapper::BlasLinearMapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 243 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::BlasLinearMapper::BlasLinearMapper(Scalar * data,Index incr)
```

Границы Ctags · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1795869"></a>

## Eigen::internal::BlasLinearMapper::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 245 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::BlasLinearMapper::prefetch(int i) const
```

AST · строки 245–247

```
246 Вызывает internal::prefetch(&operator()(i))
```

<a id="sym-1795870"></a>

## Eigen::internal::BlasLinearMapper::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 249 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Scalar & Eigen::internal::BlasLinearMapper::operator ()(Index i) const
```

Границы Ctags · строки 249–251

```
250 Возвращает m_data[i*m_incr.value()]
```

<a id="sym-1795871"></a>

## Eigen::internal::BlasLinearMapper::loadPacket

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 254 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE PacketType Eigen::internal::BlasLinearMapper::loadPacket(Index i) const
```

AST · строки 254–256

```
255 Возвращает pgather<Scalar,PacketType>(m_data + i*m_incr.value(), m_incr.value())
```

<a id="sym-1795872"></a>

## Eigen::internal::BlasLinearMapper::storePacket

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 259 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::BlasLinearMapper::storePacket(Index i,const PacketType & p) const
```

AST · строки 259–261

```
260 Вызывает pscatter<Scalar, PacketType>(m_data + i*m_incr.value(), p, m_incr.value())
```

<a id="sym-1795873"></a>

## Eigen::internal::blas_data_mapper::blas_data_mapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 274 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::internal::blas_data_mapper::blas_data_mapper(Scalar * data,Index stride,Index incr)
```

Границы Ctags · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-1795874"></a>

## Eigen::internal::blas_data_mapper::getSubMapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 277 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE blas_data_mapper Eigen::internal::blas_data_mapper::getSubMapper(Index i,Index j) const
```

AST · строки 277–279

```
278 Возвращает blas_data_mapper(&operator()(i, j), m_stride, m_incr.value())
```

<a id="sym-1795875"></a>

## Eigen::internal::blas_data_mapper::getLinearMapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 281 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE LinearMapper Eigen::internal::blas_data_mapper::getLinearMapper(Index i,Index j) const
```

AST · строки 281–283

```
282 Возвращает LinearMapper(&operator()(i, j), m_incr.value())
```

<a id="sym-1795876"></a>

## Eigen::internal::blas_data_mapper::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 286 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Scalar & Eigen::internal::blas_data_mapper::operator ()(Index i,Index j) const
```

Границы Ctags · строки 286–288

```
287 Возвращает m_data[StorageOrder==RowMajor ? j*m_incr.value() + i*m_stride : i*m_incr.value() + j*m_stride]
```

<a id="sym-1795877"></a>

## Eigen::internal::blas_data_mapper::loadPacket

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 291 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE PacketType Eigen::internal::blas_data_mapper::loadPacket(Index i,Index j) const
```

AST · строки 291–293

```
292 Возвращает pgather<Scalar,PacketType>(&operator()(i, j),m_incr.value())
```

<a id="sym-1795878"></a>

## Eigen::internal::blas_data_mapper::load

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 296 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE PacketT Eigen::internal::blas_data_mapper::load(Index i,Index j) const
```

AST · строки 296–298

```
297 Возвращает pgather<Scalar,PacketT>(&operator()(i, j),m_incr.value())
```

<a id="sym-1795879"></a>

## Eigen::internal::blas_data_mapper::scatterPacket

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 301 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::blas_data_mapper::scatterPacket(Index i,Index j,const SubPacket & p) const
```

AST · строки 301–303

```
302 Вызывает pscatter<Scalar, SubPacket>(&operator()(i, j), p, m_stride)
```

<a id="sym-1795880"></a>

## Eigen::internal::blas_data_mapper::gatherPacket

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 306 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE SubPacket Eigen::internal::blas_data_mapper::gatherPacket(Index i,Index j) const
```

AST · строки 306–308

```
307 Возвращает pgather<Scalar, SubPacket>(&operator()(i, j), m_stride)
```

<a id="sym-1795881"></a>

## Eigen::internal::blas_data_mapper::storePacketBlock_helper::store

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 315 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::blas_data_mapper::storePacketBlock_helper::store(const blas_data_mapper<Scalar,Index,StorageOrder,AlignmentType,Incr> * sup,Index i,Index j,const PacketBlock<SubPacket,n> & block) const
```

AST с фрагментами · строки 315–322

```
316 Вызывает spbh.store(sup, i,j,block)
317 Цикл — for(int l = 0; l < unpacket_traits<SubPacket>::size; l++)
319   Объявляет — ScalarT *v = &sup->operator()(i+l, j+idx);
320   Записывает в *v значение block.packet[idx][l]
```

<a id="sym-1795882"></a>

## Eigen::internal::blas_data_mapper::storePacketBlock_helper::store

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 329 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::blas_data_mapper::storePacketBlock_helper::store(const blas_data_mapper<Scalar,Index,StorageOrder,AlignmentType,Incr> * sup,Index i,Index j,const PacketBlock<SubPacket,n> & block) const
```

AST с фрагментами · строки 329–337

```
330 Вызывает spbh.store(sup,i,j,block)
331 Цикл — for(int l = 0; l < unpacket_traits<SubPacket>::size; l++)
333   Объявляет — std::complex<float> *v = &sup->operator()(i+l, j+idx);
334   Вызывает v->real(block.packet[idx].v[2*l+0])
335   Вызывает v->imag(block.packet[idx].v[2*l+1])
```

<a id="sym-1795883"></a>

## Eigen::internal::blas_data_mapper::storePacketBlock_helper::store

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 344 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::blas_data_mapper::storePacketBlock_helper::store(const blas_data_mapper<Scalar,Index,StorageOrder,AlignmentType,Incr> * sup,Index i,Index j,const PacketBlock<SubPacket,n> & block) const
```

AST с фрагментами · строки 344–352

```
345 Вызывает spbh.store(sup,i,j,block)
346 Цикл — for(int l = 0; l < unpacket_traits<SubPacket>::size; l++)
348   Объявляет — std::complex<double> *v = &sup->operator()(i+l, j+idx);
349   Вызывает v->real(block.packet[idx].v[2*l+0])
350   Вызывает v->imag(block.packet[idx].v[2*l+1])
```

<a id="sym-1795884"></a>

## Eigen::internal::blas_data_mapper::storePacketBlock_helper::store

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 358 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::blas_data_mapper::storePacketBlock_helper::store(const blas_data_mapper<Scalar,Index,StorageOrder,AlignmentType,Incr> *,Index,Index,const PacketBlock<SubPacket,n> &) const
```

AST · строки 358–359

```
358 Пустое тело функции.
```

<a id="sym-1795885"></a>

## Eigen::internal::blas_data_mapper::storePacketBlock_helper::store

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 365 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::blas_data_mapper::storePacketBlock_helper::store(const blas_data_mapper<Scalar,Index,StorageOrder,AlignmentType,Incr> *,Index,Index,const PacketBlock<SubPacket,n> &) const
```

AST · строки 365–366

```
365 Пустое тело функции.
```

<a id="sym-1795886"></a>

## Eigen::internal::blas_data_mapper::storePacketBlock_helper::store

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 372 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::blas_data_mapper::storePacketBlock_helper::store(const blas_data_mapper<Scalar,Index,StorageOrder,AlignmentType,Incr> *,Index,Index,const PacketBlock<SubPacket,n> &) const
```

AST · строки 372–373

```
372 Пустое тело функции.
```

<a id="sym-1795887"></a>

## Eigen::internal::blas_data_mapper::storePacketBlock

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 377 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::blas_data_mapper::storePacketBlock(Index i,Index j,const PacketBlock<SubPacket,n> & block) const
```

AST · строки 377–380

```
378 Объявляет — storePacketBlock_helper<SubPacket, Scalar, n, n-1> spb;
379 Вызывает spb.store(this, i,j,block)
```

<a id="sym-1795888"></a>

## Eigen::internal::const_blas_data_mapper::const_blas_data_mapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 391 · function

```
EIGEN_ALWAYS_INLINE Eigen::internal::const_blas_data_mapper::const_blas_data_mapper(const Scalar * data,Index stride)
```

Границы Ctags · строки 391–391

```
391 Пустое тело функции.
```

<a id="sym-1795889"></a>

## Eigen::internal::const_blas_data_mapper::getSubMapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 393 · function

```
EIGEN_ALWAYS_INLINE const_blas_data_mapper<Scalar,Index,StorageOrder> Eigen::internal::const_blas_data_mapper::getSubMapper(Index i,Index j) const
```

AST с фрагментами · строки 393–395

```
394 Возвращает const_blas_data_mapper<Scalar, Index, StorageOrder>(&(this->operator()(i, j)), this->m_stride)
```

<a id="sym-1795890"></a>

## Eigen::internal::blas_traits::extract

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 421 · function

```
EIGEN_DEVICE_FUNC ExtractType Eigen::internal::blas_traits::extract(const XprType & x)
```

AST · строки 421–421

```
421 Возвращает x
```

<a id="sym-1795891"></a>

## Eigen::internal::blas_traits::extractScalarFactor

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 422 · function

```
EIGEN_DEVICE_FUNC const Scalar Eigen::internal::blas_traits::extractScalarFactor(const XprType &)
```

Возвращает результат Scalar с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–422

```
422 Возвращает Scalar(1)
```

<a id="sym-1795892"></a>

## Eigen::internal::blas_traits::extract

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 438 · function

```
ExtractType Eigen::internal::blas_traits::extract(const XprType & x)
```

AST · строки 438–438

```
438 Возвращает Base::extract(x.nestedExpression())
```

<a id="sym-1795893"></a>

## Eigen::internal::blas_traits::extractScalarFactor

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 439 · function

```
Scalar Eigen::internal::blas_traits::extractScalarFactor(const XprType & x)
```

AST · строки 439–439

```
439 Возвращает conj(Base::extractScalarFactor(x.nestedExpression()))
```

<a id="sym-1795894"></a>

## Eigen::internal::blas_traits::extract

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 453 · function

```
EIGEN_DEVICE_FUNC ExtractType Eigen::internal::blas_traits::extract(const XprType & x)
```

AST · строки 453–453

```
453 Возвращает Base::extract(x.rhs())
```

<a id="sym-1795895"></a>

## Eigen::internal::blas_traits::extractScalarFactor

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 454 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::blas_traits::extractScalarFactor(const XprType & x)
```

AST · строки 454–455

```
455 Возвращает x.lhs().functor().m_other * Base::extractScalarFactor(x.rhs())
```

<a id="sym-1795896"></a>

## Eigen::internal::blas_traits::extract

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 467 · function

```
ExtractType Eigen::internal::blas_traits::extract(const XprType & x)
```

AST · строки 467–467

```
467 Возвращает Base::extract(x.lhs())
```

<a id="sym-1795897"></a>

## Eigen::internal::blas_traits::extractScalarFactor

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 468 · function

```
Scalar Eigen::internal::blas_traits::extractScalarFactor(const XprType & x)
```

AST · строки 468–469

```
469 Возвращает Base::extractScalarFactor(x.lhs()) * x.rhs().functor().m_other
```

<a id="sym-1795898"></a>

## Eigen::internal::blas_traits::extract

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 488 · function

```
ExtractType Eigen::internal::blas_traits::extract(const XprType & x)
```

AST · строки 488–488

```
488 Возвращает Base::extract(x.nestedExpression())
```

<a id="sym-1795899"></a>

## Eigen::internal::blas_traits::extractScalarFactor

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 489 · function

```
Scalar Eigen::internal::blas_traits::extractScalarFactor(const XprType & x)
```

AST · строки 489–490

```
490 Возвращает - Base::extractScalarFactor(x.nestedExpression())
```

<a id="sym-1795900"></a>

## Eigen::internal::blas_traits::extract

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 510 · function

```
ExtractType Eigen::internal::blas_traits::extract(const XprType & x)
```

AST · строки 510–510

```
510 Возвращает ExtractType(Base::extract(x.nestedExpression()))
```

<a id="sym-1795901"></a>

## Eigen::internal::blas_traits::extractScalarFactor

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 511 · function

```
Scalar Eigen::internal::blas_traits::extractScalarFactor(const XprType & x)
```

AST · строки 511–511

```
511 Возвращает Base::extractScalarFactor(x.nestedExpression())
```

<a id="sym-1795902"></a>

## Eigen::internal::extract_data_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 521 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE const typename T::Scalar * Eigen::internal::extract_data_selector::run(const T & m)
```

AST · строки 521–524

```
523 Возвращает blas_traits<T>::extract(m).data()
```

<a id="sym-1795903"></a>

## Eigen::internal::extract_data_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 529 · function

```
T::Scalar * Eigen::internal::extract_data_selector::run(const T &)
```

AST · строки 529–529

```
529 Возвращает 0
```

<a id="sym-1795904"></a>

## Eigen::internal::extract_data

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 533 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE const typename T::Scalar * Eigen::internal::extract_data(const T & m)
```

AST · строки 533–536

```
535 Возвращает extract_data_selector<T>::run(m)
```

<a id="sym-1795905"></a>

## Eigen::internal::combine_scalar_factors_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 545 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE ResScalar Eigen::internal::combine_scalar_factors_impl::run(const Lhs & lhs,const Rhs & rhs)
```

AST · строки 545–548

```
547 Возвращает blas_traits<Lhs>::extractScalarFactor(lhs) * blas_traits<Rhs>::extractScalarFactor(rhs)
```

<a id="sym-1795906"></a>

## Eigen::internal::combine_scalar_factors_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 549 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE ResScalar Eigen::internal::combine_scalar_factors_impl::run(const ResScalar & alpha,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 549–552

```
551 Возвращает alpha * blas_traits<Lhs>::extractScalarFactor(lhs) * blas_traits<Rhs>::extractScalarFactor(rhs)
```

<a id="sym-1795907"></a>

## Eigen::internal::combine_scalar_factors_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 557 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::combine_scalar_factors_impl::run(const Lhs & lhs,const Rhs & rhs)
```

AST · строки 557–560

```
559 Возвращает blas_traits<Lhs>::extractScalarFactor(lhs) && blas_traits<Rhs>::extractScalarFactor(rhs)
```

<a id="sym-1795908"></a>

## Eigen::internal::combine_scalar_factors_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 561 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE bool Eigen::internal::combine_scalar_factors_impl::run(const bool & alpha,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 561–564

```
563 Возвращает alpha && blas_traits<Lhs>::extractScalarFactor(lhs) && blas_traits<Rhs>::extractScalarFactor(rhs)
```

<a id="sym-1795909"></a>

## Eigen::internal::combine_scalar_factors

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 568 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE ResScalar Eigen::internal::combine_scalar_factors(const ResScalar & alpha,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 568–571

```
570 Возвращает combine_scalar_factors_impl<ResScalar,Lhs,Rhs>::run(alpha, lhs, rhs)
```

<a id="sym-1795910"></a>

## Eigen::internal::combine_scalar_factors

Source/ThirdParty/Eigen/Eigen/src/Core/util/BlasUtil.h, строка 573 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE ResScalar Eigen::internal::combine_scalar_factors(const Lhs & lhs,const Rhs & rhs)
```

AST · строки 573–576

```
575 Возвращает combine_scalar_factors_impl<ResScalar,Lhs,Rhs>::run(lhs, rhs)
```

<a id="sym-1795911"></a>

## Eigen::SimdInstructionSetsInUse

Source/ThirdParty/Eigen/Eigen/src/Core/util/ConfigureVectorization.h, строка 476 · function

```
const char * Eigen::SimdInstructionSetsInUse(void)
```

AST · строки 476–506

```
477 Ветка препроцессора — #if defined(EIGEN_VECTORIZE_AVX512)
478   Возвращает "AVX512, FMA, AVX2, AVX, SSE, SSE2, SSE3, SSSE3, SSE4.1, SSE4.2"
479   Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_AVX)
480     Возвращает "AVX SSE, SSE2, SSE3, SSSE3, SSE4.1, SSE4.2"
481     Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_SSE4_2)
482       Возвращает "SSE, SSE2, SSE3, SSSE3, SSE4.1, SSE4.2"
483       Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_SSE4_1)
484         Возвращает "SSE, SSE2, SSE3, SSSE3, SSE4.1"
485         Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_SSSE3)
486           Возвращает "SSE, SSE2, SSE3, SSSE3"
487           Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_SSE3)
488             Возвращает "SSE, SSE2, SSE3"
489             Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_SSE2)
490               Возвращает "SSE, SSE2"
491               Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_ALTIVEC)
492                 Возвращает "AltiVec"
493                 Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_VSX)
494                   Возвращает "VSX"
495                   Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_NEON)
496                     Возвращает "ARM NEON"
497                     Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_SVE)
498                       Возвращает "ARM SVE"
499                       Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_ZVECTOR)
500                         Возвращает "S390X ZVECTOR"
501                         Ветка препроцессора — #elif defined(EIGEN_VECTORIZE_MSA)
502                           Возвращает "MIPS MSA"
503                           Ветка препроцессора — #else
504                             Возвращает "None"
```

<a id="sym-1795912"></a>

## Eigen::DenseShape::debugName

Source/ThirdParty/Eigen/Eigen/src/Core/util/Constants.h, строка 528 · function

```
std::string Eigen::DenseShape::debugName()
```

AST · строки 528–528

```
528 Возвращает "DenseShape"
```

<a id="sym-1795913"></a>

## Eigen::SolverShape::debugName

Source/ThirdParty/Eigen/Eigen/src/Core/util/Constants.h, строка 529 · function

```
std::string Eigen::SolverShape::debugName()
```

AST · строки 529–529

```
529 Возвращает "SolverShape"
```

<a id="sym-1795914"></a>

## Eigen::HomogeneousShape::debugName

Source/ThirdParty/Eigen/Eigen/src/Core/util/Constants.h, строка 530 · function

```
std::string Eigen::HomogeneousShape::debugName()
```

AST · строки 530–530

```
530 Возвращает "HomogeneousShape"
```

<a id="sym-1795915"></a>

## Eigen::DiagonalShape::debugName

Source/ThirdParty/Eigen/Eigen/src/Core/util/Constants.h, строка 531 · function

```
std::string Eigen::DiagonalShape::debugName()
```

AST · строки 531–531

```
531 Возвращает "DiagonalShape"
```

<a id="sym-1795916"></a>

## Eigen::BandShape::debugName

Source/ThirdParty/Eigen/Eigen/src/Core/util/Constants.h, строка 532 · function

```
std::string Eigen::BandShape::debugName()
```

AST · строки 532–532

```
532 Возвращает "BandShape"
```

<a id="sym-1795917"></a>

## Eigen::TriangularShape::debugName

Source/ThirdParty/Eigen/Eigen/src/Core/util/Constants.h, строка 533 · function

```
std::string Eigen::TriangularShape::debugName()
```

AST · строки 533–533

```
533 Возвращает "TriangularShape"
```

<a id="sym-1795918"></a>

## Eigen::SelfAdjointShape::debugName

Source/ThirdParty/Eigen/Eigen/src/Core/util/Constants.h, строка 534 · function

```
std::string Eigen::SelfAdjointShape::debugName()
```

AST · строки 534–534

```
534 Возвращает "SelfAdjointShape"
```

<a id="sym-1795919"></a>

## Eigen::PermutationShape::debugName

Source/ThirdParty/Eigen/Eigen/src/Core/util/Constants.h, строка 535 · function

```
std::string Eigen::PermutationShape::debugName()
```

AST · строки 535–535

```
535 Возвращает "PermutationShape"
```

<a id="sym-1795920"></a>

## Eigen::TranspositionsShape::debugName

Source/ThirdParty/Eigen/Eigen/src/Core/util/Constants.h, строка 536 · function

```
std::string Eigen::TranspositionsShape::debugName()
```

AST · строки 536–536

```
536 Возвращает "TranspositionsShape"
```

<a id="sym-1795921"></a>

## Eigen::SparseShape::debugName

Source/ThirdParty/Eigen/Eigen/src/Core/util/Constants.h, строка 537 · function

```
std::string Eigen::SparseShape::debugName()
```

AST · строки 537–537

```
537 Возвращает "SparseShape"
```

<a id="sym-1795922"></a>

## Eigen::internal::eval_expr_given_size

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 63 · function

```
Index Eigen::internal::eval_expr_given_size(Index x,Index)
```

AST · строки 63–63

```
63 Возвращает x
```

<a id="sym-1795923"></a>

## Eigen::internal::eval_expr_given_size

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 66 · function

```
FixedInt<N> Eigen::internal::eval_expr_given_size(FixedInt<N> x,Index)
```

AST · строки 66–66

```
66 Возвращает x
```

<a id="sym-1795924"></a>

## Eigen::internal::eval_expr_given_size

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 69 · function

```
Index Eigen::internal::eval_expr_given_size(const symbolic::BaseExpr<Derived> & x,Index size)
```

AST · строки 69–72

```
71 Возвращает x.derived().eval(last=size-1)
```

<a id="sym-1795925"></a>

## Eigen::internal::first

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 81 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::first(const T & x)
```

Возвращает результат x.first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–81

```
81 Возвращает x.first()
```

<a id="sym-1795926"></a>

## Eigen::internal::makeIndexedViewCompatible

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 91 · function

```
const T & Eigen::internal::makeIndexedViewCompatible(const T & x,Index,Q)
```

Границы Ctags · строки 91–91

```
91 Возвращает x
```

<a id="sym-1795927"></a>

## Eigen::internal::SingleRange::SingleRange

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 101 · function

```
Eigen::internal::SingleRange::SingleRange(Index val)
```

AST · строки 101–101

```
101 Инициализирует — : m_value(val)
101 Пустое тело функции.
```

<a id="sym-1795928"></a>

## Eigen::internal::SingleRange::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 102 · function

```
Index Eigen::internal::SingleRange::operator [](Index) const
```

AST · строки 102–102

```
102 Возвращает m_value
```

<a id="sym-1795929"></a>

## Eigen::internal::SingleRange::size

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 103 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::SingleRange::size()
```

Границы Ctags · строки 103–103

```
103 Возвращает 1
```

<a id="sym-1795930"></a>

## Eigen::internal::SingleRange::first

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 104 · function

```
Index Eigen::internal::SingleRange::first() const
```

Границы Ctags · строки 104–104

```
104 Возвращает m_value
```

<a id="sym-1795931"></a>

## Eigen::internal::makeIndexedViewCompatible

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 129 · function

```
enable_if<symbolic::is_symbolic<T>::value,SingleRange>::type Eigen::internal::makeIndexedViewCompatible(const T & id,Index size,SpecializedType)
```

Возвращает результат eval_expr_given_size с аргументами id,size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает eval_expr_given_size(id,size)
```

<a id="sym-1795932"></a>

## Eigen::internal::all_t::all_t

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 137 · function

```
Eigen::internal::all_t::all_t()
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1795933"></a>

## Eigen::internal::AllRange::AllRange

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 143 · function

```
Eigen::internal::AllRange::AllRange(Index size=XprSize)
```

AST · строки 143–143

```
143 Инициализирует — : m_size(size)
143 Пустое тело функции.
```

<a id="sym-1795934"></a>

## Eigen::internal::AllRange::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 144 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::AllRange::operator [](Index i) const
```

Границы Ctags · строки 144–144

```
144 Возвращает i
```

<a id="sym-1795935"></a>

## Eigen::internal::AllRange::size

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 145 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::AllRange::size() const
```

Возвращает результат m_size.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145–145

```
145 Возвращает m_size.value()
```

<a id="sym-1795936"></a>

## Eigen::internal::AllRange::first

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 146 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::AllRange::first() const
```

Границы Ctags · строки 146–146

```
146 Возвращает 0
```

<a id="sym-1795937"></a>

## Eigen::internal::makeIndexedViewCompatible

Source/ThirdParty/Eigen/Eigen/src/Core/util/IndexedViewHelper.h, строка 156 · function

```
AllRange<get_fixed_value<XprSizeType>::value> Eigen::internal::makeIndexedViewCompatible(all_t,XprSizeType size,SpecializedType)
```

AST · строки 156–158

```
157 Возвращает AllRange<get_fixed_value<XprSizeType>::value>(size)
```

<a id="sym-1795938"></a>

## Eigen::internal::FixedInt::operator int

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 55 · function

```
EIGEN_CONSTEXPR Eigen::internal::FixedInt::operator int() const
```

Границы Ctags · строки 55–55

```
55 Возвращает value
```

<a id="sym-1795939"></a>

## Eigen::internal::FixedInt::FixedInt

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 56 · function

```
Eigen::internal::FixedInt::FixedInt()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1795940"></a>

## Eigen::internal::FixedInt::FixedInt

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 57 · function

```
Eigen::internal::FixedInt::FixedInt(VariableAndFixedInt<N> other)
```

AST · строки 57–62

```
58 Ветка препроцессора — #ifndef EIGEN_INTERNAL_DEBUGGING
59   Вызывает EIGEN_UNUSED_VARIABLE(other)
61 Вызывает eigen_internal_assert(int(other)==N)
```

<a id="sym-1795941"></a>

## Eigen::internal::FixedInt::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 64 · function

```
FixedInt<-N> Eigen::internal::FixedInt::operator -() const
```

AST · строки 64–64

```
64 Возвращает FixedInt<-N>()
```

<a id="sym-1795942"></a>

## Eigen::internal::FixedInt::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 66 · function

```
FixedInt<N+M> Eigen::internal::FixedInt::operator +(FixedInt<M>) const
```

AST · строки 66–66

```
66 Возвращает FixedInt<N+M>()
```

<a id="sym-1795943"></a>

## Eigen::internal::FixedInt::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 68 · function

```
FixedInt<N-M> Eigen::internal::FixedInt::operator -(FixedInt<M>) const
```

AST · строки 68–68

```
68 Возвращает FixedInt<N-M>()
```

<a id="sym-1795944"></a>

## Eigen::internal::FixedInt::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 70 · function

```
FixedInt<N * M> Eigen::internal::FixedInt::operator *(FixedInt<M>) const
```

AST · строки 70–70

```
70 Возвращает FixedInt<N*M>()
```

<a id="sym-1795945"></a>

## Eigen::internal::FixedInt::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 72 · function

```
FixedInt<N/M> Eigen::internal::FixedInt::operator /(FixedInt<M>) const
```

AST · строки 72–72

```
72 Возвращает FixedInt<N/M>()
```

<a id="sym-1795946"></a>

## Eigen::internal::FixedInt::operator %

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 74 · function

```
FixedInt<N%M> Eigen::internal::FixedInt::operator %(FixedInt<M>) const
```

AST · строки 74–74

```
74 Возвращает FixedInt<N%M>()
```

<a id="sym-1795947"></a>

## Eigen::internal::FixedInt::operator |

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 76 · function

```
FixedInt<N|M> Eigen::internal::FixedInt::operator |(FixedInt<M>) const
```

AST · строки 76–76

```
76 Возвращает FixedInt<N|M>()
```

<a id="sym-1795948"></a>

## Eigen::internal::FixedInt::operator &

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 78 · function

```
FixedInt<N & M> Eigen::internal::FixedInt::operator &(FixedInt<M>) const
```

AST · строки 78–78

```
78 Возвращает FixedInt<N&M>()
```

<a id="sym-1795949"></a>

## Eigen::internal::FixedInt::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 82 · function

```
FixedInt Eigen::internal::FixedInt::operator () () const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 82–82

```
82 Возвращает *this
```

<a id="sym-1795950"></a>

## Eigen::internal::FixedInt::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 84 · function

```
VariableAndFixedInt<N> Eigen::internal::FixedInt::operator () (int val) const
```

AST · строки 84–84

```
84 Возвращает VariableAndFixedInt<N>(val)
```

<a id="sym-1795951"></a>

## Eigen::internal::FixedInt::FixedInt

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 86 · function

```
Eigen::internal::FixedInt::FixedInt(FixedInt<N> (*)())
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1795952"></a>

## Eigen::internal::FixedInt::FixedInt

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 90 · function

```
Eigen::internal::FixedInt::FixedInt(std::integral_constant<int,N>)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1795953"></a>

## Eigen::internal::VariableAndFixedInt::operator int

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 127 · function

```
Eigen::internal::VariableAndFixedInt::operator int() const
```

Границы Ctags · строки 127–127

```
127 Возвращает m_value
```

<a id="sym-1795954"></a>

## Eigen::internal::VariableAndFixedInt::VariableAndFixedInt

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 128 · function

```
Eigen::internal::VariableAndFixedInt::VariableAndFixedInt(int val)
```

Выполняет присваивание m_value из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в m_value значение val
```

<a id="sym-1795955"></a>

## Eigen::internal::get_runtime_value

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 156 · function

```
EIGEN_DEVICE_FUNC Index Eigen::internal::get_runtime_value(const T & x)
```

AST · строки 156–156

```
156 Возвращает x
```

<a id="sym-1795956"></a>

## Eigen::internal::get_runtime_value

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 158 · function

```
EIGEN_DEVICE_FUNC Index Eigen::internal::get_runtime_value(FixedInt<N> (*)())
```

AST · строки 158–158

```
158 Возвращает N
```

<a id="sym-1795957"></a>

## Eigen::fix

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 192 · function

```
internal::FixedInt<N> Eigen::fix()
```

AST · строки 192–192

```
192 Возвращает internal::FixedInt<N>()
```

<a id="sym-1795958"></a>

## Eigen::fix

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 197 · function

```
internal::VariableAndFixedInt<N> Eigen::fix(T val)
```

AST · строки 197–197

```
197 Возвращает internal::VariableAndFixedInt<N>(internal::convert_index<int>(val))
```

<a id="sym-1795959"></a>

## Eigen::fix

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 235 · prototype

```
const auto Eigen::fix()
```

Комментарий исходника

```
\var fix<N>()
\ingroup Core_Module

This \em identifier permits to construct an object embedding a compile-time integer \c N.

\tparam N the compile-time integer value

It is typically used in conjunction with the Eigen::seq and Eigen::seqN functions to pass compile-time values to them:
\code
seqN(10,fix<4>,fix<-3>)   // <=> [10 7 4 1]
\endcode

See also the function fix(int) to pass both a compile-time and runtime value.

In c++14, it is implemented as:
\code
template<int N> static const internal::FixedInt<N> fix{};
\endcode
where internal::FixedInt<N> is an internal template class similar to
<a href="http://en.cppreference.com/w/cpp/types/integral_constant">\c std::integral_constant </a><tt> <int,N> </tt>
Here, \c fix<N> is thus an object of type \c internal::FixedInt<N>.

In c++98/11, it is implemented as a function:
\code
template<int N> inline internal::FixedInt<N> fix();
\endcode
Here internal::FixedInt<N> is thus a pointer to function.

If for some reason you want a true object in c++98 then you can write: \code fix<N>() \endcode which is also valid in c++14.

\sa fix<N>(int), seq, seqN
```

<a id="sym-1795960"></a>

## Eigen::fix

Source/ThirdParty/Eigen/Eigen/src/Core/util/IntegralConstant.h, строка 266 · prototype

```
const auto Eigen::fix(int val)
```

Комментарий исходника

```
\fn fix<N>(int)
\ingroup Core_Module

This function returns an object embedding both a compile-time integer \c N, and a fallback runtime value \a val.

\tparam N the compile-time integer value
\param  val the fallback runtime integer value

This function is a more general version of the \ref fix identifier/function that can be used in template code
where the compile-time value could turn out to actually mean "undefined at compile-time". For positive integers
such as a size or a dimension, this case is identified by Eigen::Dynamic, whereas runtime signed integers
(e.g., an increment/stride) are identified as Eigen::DynamicIndex. In such a case, the runtime value \a val
will be used as a fallback.

A typical use case would be:
\code
template<typename Derived> void foo(const MatrixBase<Derived> &mat) {
  const int N = Derived::RowsAtCompileTime==Dynamic ? Dynamic : Derived::RowsAtCompileTime/2;
  const int n = mat.rows()/2;
  ... mat( seqN(0,fix<N>(n) ) ...;
}
\endcode
In this example, the function Eigen::seqN knows that the second argument is expected to be a size.
If the passed compile-time value N equals Eigen::Dynamic, then the proxy object returned by fix will be dissmissed, and converted to an Eigen::Index of value \c n.
Otherwise, the runtime-value \c n will be dissmissed, and the returned ArithmeticSequence will be of the exact same type as <tt> seqN(0,fix<N>) </tt>.

\sa fix, seqN, class ArithmeticSequence
```

<a id="sym-1795961"></a>

## Eigen::internal::copy_bool

Source/ThirdParty/Eigen/Eigen/src/Core/util/Macros.h, строка 1005 · function

```
bool Eigen::internal::copy_bool(bool b)
```

AST · строки 1005–1005

```
1005 Возвращает b
```

<a id="sym-1795962"></a>

## Eigen::internal::__anona9b8f7a40111::copy_bool

Source/ThirdParty/Eigen/Eigen/src/Core/util/Macros.h, строка 1019 · function

```
EIGEN_DONT_INLINE bool Eigen::internal::__anona9b8f7a40111::copy_bool(bool b)
```

AST · строки 1019–1019

```
1019 Возвращает b
```

<a id="sym-1795963"></a>

## Eigen::internal::assert_fail

Source/ThirdParty/Eigen/Eigen/src/Core/util/Macros.h, строка 1021 · function

```
void Eigen::internal::assert_fail(const char * condition,const char * function,const char * file,int line)
```

AST · строки 1021–1025

```
1023 Операция — std::cerr << "assertion failed: " << condition << " in function " << function << " at " << file << ":" << line << std::endl
1024 Вызывает abort()
```

<a id="sym-1795964"></a>

## Eigen::internal::ignore_unused_variable

Source/ThirdParty/Eigen/Eigen/src/Core/util/Macros.h, строка 1074 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ignore_unused_variable(const T &)
```

AST · строки 1074–1074

```
1074 Пустое тело функции.
```

<a id="sym-1795965"></a>

## Eigen::internal::all

Source/ThirdParty/Eigen/Eigen/src/Core/util/Macros.h, строка 1436 · function

```
bool Eigen::internal::all()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1436–1436

```
1436 Возвращает true
```

<a id="sym-1795966"></a>

## Eigen::internal::all

Source/ThirdParty/Eigen/Eigen/src/Core/util/Macros.h, строка 1439 · function

```
bool Eigen::internal::all(T t,Ts...ts)
```

AST · строки 1439–1439

```
1439 Возвращает t && all(ts...)
```

<a id="sym-1795967"></a>

## FMemory_Malloc

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 25 · prototype

```
void * FMemory_Malloc(std::size_t Size,std::size_t Alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1795968"></a>

## FMemory_Realloc

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 26 · prototype

```
void * FMemory_Realloc(void * Original,std::size_t Size,std::size_t Alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1795969"></a>

## FMemory_Free

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 27 · prototype

```
void FMemory_Free(void * Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1795970"></a>

## Eigen::internal::throw_std_bad_alloc

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 83 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::throw_std_bad_alloc()
```

AST · строки 83–105

```
85 Ветка препроцессора — #ifdef EIGEN_EXCEPTIONS
86   Выбрасывает исключение — throw std::bad_alloc();
87   Ветка препроцессора — #else
88     Объявляет — std::size_t huge = static_cast<std::size_t>(-1);
89     Ветка препроцессора — #if defined(EIGEN_HIPCC)
99       Операция — new int[huge]
100       Ветка препроцессора — #else
101         Объявляет — void* unused = ::operator new(huge);
102         Вызывает EIGEN_UNUSED_VARIABLE(unused)
```

<a id="sym-1795971"></a>

## Eigen::internal::handmade_aligned_malloc

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 116 · function

```
EIGEN_DEVICE_FUNC void * Eigen::internal::handmade_aligned_malloc(std::size_t size,std::size_t alignment=EIGEN_DEFAULT_ALIGN_BYTES)
```

AST с фрагментами · строки 116–129

```
118 Вызывает eigen_assert(alignment >= sizeof(void*) && (alignment & (alignment-1)) == 0 && "Alignment must be at least sizeof(void*) and a power of 2")
120 Вызывает EIGEN_USING_STD(malloc)
122 Объявляет — void *original = EIGEN_STD_MALLOC(size+alignment);
125 Если (original == 0)
125   Возвращает 0
126 Объявляет — void *aligned = reinterpret_cast<void*>((reinterpret_cast<std::size_t>(original) & ~(std::size_t(alignment-1))) + alignment);
127 Записывает в *(reinterpret_cast<void**>(aligned) - 1) значение original
128 Возвращает aligned
```

<a id="sym-1795972"></a>

## Eigen::internal::handmade_aligned_free

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 132 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::handmade_aligned_free(void * ptr)
```

AST с фрагментами · строки 132–140

```
134 Если (ptr)
135   Вызывает EIGEN_USING_STD(free)
137   Вызывает EIGEN_STD_FREE(*(reinterpret_cast<void**>(ptr) - 1))
```

<a id="sym-1795973"></a>

## Eigen::internal::handmade_aligned_realloc

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 147 · function

```
void * Eigen::internal::handmade_aligned_realloc(void * ptr,std::size_t size,std::size_t=0)
```

AST · строки 147–163

```
149 Если (ptr == 0)
149   Возвращает handmade_aligned_malloc(size)
150 Объявляет — void *original = *(reinterpret_cast<void**>(ptr) - 1);
151 Объявляет — std::ptrdiff_t previous_offset = static_cast<char *>(ptr)-static_cast<char *>(original);
153 Записывает в original значение EIGEN_STD_REALLOC(original,size+EIGEN_DEFAULT_ALIGN_BYTES)
155 Если (original == 0)
155   Возвращает 0
156 Объявляет — void *aligned = reinterpret_cast<void*>((reinterpret_cast<std::size_t>(original) & ~(std::size_t(EIGEN_DEFAULT_ALIGN_BYTES-1))) + EIGEN_DEFAULT_ALIGN_BYTES);
157 Объявляет — void *previous_aligned = static_cast<char *>(original)+previous_offset;
158 Если (aligned!=previous_aligned)
159   Вызывает std::memmove(aligned, previous_aligned, size)
161 Записывает в *(reinterpret_cast<void**>(aligned) - 1) значение original
162 Возвращает aligned
```

<a id="sym-1795974"></a>

## Eigen::internal::check_that_malloc_is_allowed

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 170 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::check_that_malloc_is_allowed()
```

AST · строки 170–173

```
172 Вызывает eigen_assert(false && "heap allocation is forbidden (EIGEN_NO_MALLOC is defined)")
```

<a id="sym-1795975"></a>

## Eigen::internal::is_malloc_allowed_impl

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 175 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::is_malloc_allowed_impl(bool update,bool new_value=false)
```

AST · строки 175–181

```
177 Объявляет — static bool value = true;
178 Если (update == 1)
179   Записывает в value значение new_value
180 Возвращает value
```

<a id="sym-1795976"></a>

## Eigen::internal::is_malloc_allowed

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 182 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::is_malloc_allowed()
```

Возвращает результат is_malloc_allowed_impl с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает is_malloc_allowed_impl(false)
```

<a id="sym-1795977"></a>

## Eigen::internal::set_is_malloc_allowed

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 183 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::set_is_malloc_allowed(bool new_value)
```

Возвращает результат is_malloc_allowed_impl с аргументами true, new_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает is_malloc_allowed_impl(true, new_value)
```

<a id="sym-1795978"></a>

## Eigen::internal::check_that_malloc_is_allowed

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 184 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::check_that_malloc_is_allowed()
```

AST · строки 184–187

```
186 Вызывает eigen_assert(is_malloc_allowed() && "heap allocation is forbidden (EIGEN_RUNTIME_NO_MALLOC is defined and g_is_malloc_allowed is false)")
```

<a id="sym-1795979"></a>

## Eigen::internal::check_that_malloc_is_allowed

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 189 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::check_that_malloc_is_allowed()
```

AST · строки 189–190

```
190 Пустое тело функции.
```

<a id="sym-1795980"></a>

## Eigen::internal::aligned_malloc

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 196 · function

```
EIGEN_DEVICE_FUNC void * Eigen::internal::aligned_malloc(std::size_t size)
```

AST с фрагментами · строки 196–219

```
198 Вызывает check_that_malloc_is_allowed()
200 Объявляет — void *result;
201 Ветка препроцессора — #if (EIGEN_DEFAULT_ALIGN_BYTES==0) || EIGEN_MALLOC_ALREADY_ALIGNED
203   Вызывает EIGEN_USING_STD(malloc)
205   Записывает в result значение EIGEN_STD_MALLOC(size)
208   Ветка препроцессора — #if EIGEN_DEFAULT_ALIGN_BYTES==16
209     Вызывает eigen_assert((size<16 || (std::size_t(result)%16)==0) && "System's malloc returned an unaligned pointer. Compile with EIGEN_MALLOC_ALREADY_ALIGNED=0 to fallback to handmade aligned memory allocator.")
211   Ветка препроцессора — #else
212     Записывает в result значение handmade_aligned_malloc(size)
215 Если (!result && size)
216   Вызывает throw_std_bad_alloc()
218 Возвращает result
```

<a id="sym-1795981"></a>

## Eigen::internal::aligned_free

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 222 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::aligned_free(void * ptr)
```

AST с фрагментами · строки 222–234

```
224 Ветка препроцессора — #if (EIGEN_DEFAULT_ALIGN_BYTES==0) || EIGEN_MALLOC_ALREADY_ALIGNED
226   Вызывает EIGEN_USING_STD(free)
228   Вызывает EIGEN_STD_FREE(ptr)
231   Ветка препроцессора — #else
232     Вызывает handmade_aligned_free(ptr)
```

<a id="sym-1795982"></a>

## Eigen::internal::aligned_realloc

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 241 · function

```
void * Eigen::internal::aligned_realloc(void * ptr,std::size_t new_size,std::size_t old_size)
```

AST с фрагментами · строки 241–258

```
243 Операция — EIGEN_UNUSED_VARIABLE(old_size) void *result
246 Ветка препроцессора — #if (EIGEN_DEFAULT_ALIGN_BYTES==0) || EIGEN_MALLOC_ALREADY_ALIGNED
248   Записывает в result значение EIGEN_STD_REALLOC(ptr,new_size)
250   Ветка препроцессора — #else
251     Записывает в result значение handmade_aligned_realloc(ptr,new_size,old_size)
254 Если (!result && new_size)
255   Вызывает throw_std_bad_alloc()
257 Возвращает result
```

<a id="sym-1795983"></a>

## Eigen::internal::conditional_aligned_malloc

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 267 · function

```
EIGEN_DEVICE_FUNC void * Eigen::internal::conditional_aligned_malloc(std::size_t size)
```

Возвращает результат aligned_malloc с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает aligned_malloc(size)
```

<a id="sym-1795984"></a>

## Eigen::internal::conditional_aligned_malloc

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 272 · function

```
EIGEN_DEVICE_FUNC void * Eigen::internal::conditional_aligned_malloc(std::size_t size)
```

AST с фрагментами · строки 272–284

```
274 Вызывает check_that_malloc_is_allowed()
276 Операция — EIGEN_USING_STD(malloc) //@UE BEGIN Replacing std::malloc and std::free with macros. void *result = EIGEN_STD_MALLOC(size)
281 Если (!result && size)
282   Вызывает throw_std_bad_alloc()
283 Возвращает result
```

<a id="sym-1795985"></a>

## Eigen::internal::conditional_aligned_free

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 287 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::conditional_aligned_free(void * ptr)
```

Передаёт управление aligned_free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает aligned_free(ptr)
```

<a id="sym-1795986"></a>

## Eigen::internal::conditional_aligned_free

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 292 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::conditional_aligned_free(void * ptr)
```

AST с фрагментами · строки 292–298

```
294 Вызывает EIGEN_USING_STD(free)
296 Вызывает EIGEN_STD_FREE(ptr)
```

<a id="sym-1795987"></a>

## Eigen::internal::conditional_aligned_realloc

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 300 · function

```
void * Eigen::internal::conditional_aligned_realloc(void * ptr,std::size_t new_size,std::size_t old_size)
```

Возвращает результат aligned_realloc с аргументами ptr, new_size, old_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает aligned_realloc(ptr, new_size, old_size)
```

<a id="sym-1795988"></a>

## Eigen::internal::conditional_aligned_realloc

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 305 · function

```
void * Eigen::internal::conditional_aligned_realloc(void * ptr,std::size_t new_size,std::size_t)
```

Возвращает результат EIGEN_STD_REALLOC с аргументами ptr, new_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–310

```
308 Возвращает EIGEN_STD_REALLOC(ptr, new_size)
```

<a id="sym-1795989"></a>

## Eigen::internal::destruct_elements_of_array

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 319 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::destruct_elements_of_array(T * ptr,std::size_t size)
```

AST · строки 319–324

```
322 Если (ptr)
323   Цикл с условием — while(size)
323     Вызывает ptr[--size].~T()
```

<a id="sym-1795990"></a>

## Eigen::internal::construct_elements_of_array

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 329 · function

```
EIGEN_DEVICE_FUNC T * Eigen::internal::construct_elements_of_array(T * ptr,std::size_t size)
```

AST файла с фрагментами · строки 329–400

```
331 Объявляет — std::size_t i;
332 Объявляет — T* result = NULL;
333 Операция — EIGEN_TRY { for (i = 0; i < size; ++i) ::new (ptr + i) T; result = ptr; } EIGEN_CATCH(...) { destruct_elements_of_array(ptr, i); EIGEN_THROW; } return result; } /***************************************************************************** *** Implementation of aligned new/delete-like functions *** *****************************************************************************/ template<typename T> EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void check_size_for_overflow(std::size_t size) { if(size > std::size_t(-1) / sizeof(T)) throw_std_bad_alloc(); } /** \internal Allocates \a size objects of type T. The returned pointer is guaranteed to have 16 bytes alignment. * On allocation error, the returned pointer is undefined, but a std::bad_alloc is thrown. * The default constructor of T is called. */ template<typename T> EIGEN_DEVICE_FUNC inline T* aligned_new(std::size_t size) { check_size_for_overflow<T>(size); T *result = reinterpret_cast<T*>(aligned_malloc(sizeof(T)*size)); EIGEN_TRY { return construct_elements_of_array(result, size); } EIGEN_CATCH(...) { aligned_free(result); EIGEN_THROW; } return result; } template<typename T, bool Align> EIGEN_DEVICE_FUNC inline T* conditional_aligned_new(std::size_t size) { check_size_for_overflow<T>(size); T *result = reinterpret_cast<T*>(conditional_aligned_malloc<Align>(sizeof(T)*size)); EIGEN_TRY { return construct_elements_of_array(result, size); } EIGEN_CATCH(...) { conditional_aligned_free<Align>(result); EIGEN_THROW; } return result; } /** \internal Deletes objects constructed with aligned_new * The \a size parameters tells on how many objects to call the destructor of T. */ template<typename T> EIGEN_DEVICE_FUNC inline void aligned_delete(T *ptr, std::size_t size) { destruct_elements_of_array<T>(ptr, size)
399 Вызывает Eigen::internal::aligned_free(ptr)
```

<a id="sym-1795991"></a>

## Eigen::internal::check_size_for_overflow

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 351 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::check_size_for_overflow(std::size_t size)
```

AST · строки 351–355

```
353 Если (size > std::size_t(-1) / sizeof(T))
354   Вызывает throw_std_bad_alloc()
```

<a id="sym-1795992"></a>

## Eigen::internal::aligned_new

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 361 · function

```
EIGEN_DEVICE_FUNC T * Eigen::internal::aligned_new(std::size_t size)
```

AST с фрагментами · строки 361–375

```
363 Вызывает check_size_for_overflow<T>(size)
364 Объявляет — T *result = reinterpret_cast<T*>(aligned_malloc(sizeof(T)*size));
365 Операция — EIGEN_TRY { return construct_elements_of_array(result, size)
```

<a id="sym-1795993"></a>

## Eigen::internal::conditional_aligned_new

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 377 · function

```
EIGEN_DEVICE_FUNC T * Eigen::internal::conditional_aligned_new(std::size_t size)
```

AST с фрагментами · строки 377–391

```
379 Вызывает check_size_for_overflow<T>(size)
380 Объявляет — T *result = reinterpret_cast<T*>(conditional_aligned_malloc<Align>(sizeof(T)*size));
381 Операция — EIGEN_TRY { return construct_elements_of_array(result, size)
```

<a id="sym-1795994"></a>

## Eigen::internal::aligned_delete

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 396 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::aligned_delete(T * ptr,std::size_t size)
```

AST · строки 396–400

```
398 Вызывает destruct_elements_of_array<T>(ptr, size)
399 Вызывает Eigen::internal::aligned_free(ptr)
```

<a id="sym-1795995"></a>

## Eigen::internal::conditional_aligned_delete

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 405 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::conditional_aligned_delete(T * ptr,std::size_t size)
```

AST · строки 405–409

```
407 Вызывает destruct_elements_of_array<T>(ptr, size)
408 Вызывает conditional_aligned_free<Align>(ptr)
```

<a id="sym-1795996"></a>

## Eigen::internal::conditional_aligned_realloc_new

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 411 · function

```
EIGEN_DEVICE_FUNC T * Eigen::internal::conditional_aligned_realloc_new(T * pts,std::size_t new_size,std::size_t old_size)
```

AST с фрагментами · строки 411–431

```
413 Вызывает check_size_for_overflow<T>(new_size)
414 Вызывает check_size_for_overflow<T>(old_size)
415 Если (new_size < old_size)
416   Вызывает destruct_elements_of_array(pts+new_size, old_size-new_size)
417 Объявляет — T *result = reinterpret_cast<T*>(conditional_aligned_realloc<Align>(reinterpret_cast<void*>(pts), sizeof(T)*new_size, sizeof(T)*old_size));
418 Если (new_size > old_size)
420   Операция — EIGEN_TRY { construct_elements_of_array(result+old_size, new_size-old_size)
424 Вложенное определение — EIGEN_CATCH(...)
```

<a id="sym-1795997"></a>

## Eigen::internal::conditional_aligned_new_auto

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 434 · function

```
EIGEN_DEVICE_FUNC T * Eigen::internal::conditional_aligned_new_auto(std::size_t size)
```

AST с фрагментами · строки 434–453

```
436 Если (size==0)
437   Возвращает 0
438 Вызывает check_size_for_overflow<T>(size)
439 Объявляет — T *result = reinterpret_cast<T*>(conditional_aligned_malloc<Align>(sizeof(T)*size));
440 Если (NumTraits<T>::RequireInitialization)
442   Операция — EIGEN_TRY { construct_elements_of_array(result, size)
446 Вложенное определение — EIGEN_CATCH(...)
```

<a id="sym-1795998"></a>

## Eigen::internal::conditional_aligned_realloc_new_auto

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 455 · function

```
T * Eigen::internal::conditional_aligned_realloc_new_auto(T * pts,std::size_t new_size,std::size_t old_size)
```

AST с фрагментами · строки 455–475

```
457 Вызывает check_size_for_overflow<T>(new_size)
458 Вызывает check_size_for_overflow<T>(old_size)
459 Если (NumTraits<T>::RequireInitialization && (new_size < old_size))
460   Вызывает destruct_elements_of_array(pts+new_size, old_size-new_size)
461 Объявляет — T *result = reinterpret_cast<T*>(conditional_aligned_realloc<Align>(reinterpret_cast<void*>(pts), sizeof(T)*new_size, sizeof(T)*old_size));
462 Если (NumTraits<T>::RequireInitialization && (new_size > old_size))
464   Операция — EIGEN_TRY { construct_elements_of_array(result+old_size, new_size-old_size)
468 Вложенное определение — EIGEN_CATCH(...)
```

<a id="sym-1795999"></a>

## Eigen::internal::conditional_aligned_delete_auto

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 477 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::conditional_aligned_delete_auto(T * ptr,std::size_t size)
```

AST · строки 477–482

```
479 Если (NumTraits<T>::RequireInitialization)
480   Вызывает destruct_elements_of_array<T>(ptr, size)
481 Вызывает conditional_aligned_free<Align>(ptr)
```

<a id="sym-1796000"></a>

## Eigen::internal::first_aligned

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 504 · function

```
EIGEN_DEVICE_FUNC Index Eigen::internal::first_aligned(const Scalar * array,Index size)
```

AST · строки 504–527

```
506 Объявляет — const Index ScalarSize = sizeof(Scalar);
507 Объявляет — const Index AlignmentSize = Alignment / ScalarSize;
508 Объявляет — const Index AlignmentMask = AlignmentSize-1;
510 Если (AlignmentSize<=1)
514   Возвращает 0
516 Иначе
516   Если ( (UIntPtr(array) & (sizeof(Scalar)-1)) || (Alignment%ScalarSize)!=0)
520     Возвращает size
522   Иначе
524     Объявляет — Index first = (AlignmentSize - (Index((UIntPtr(array)/sizeof(Scalar))) & AlignmentMask)) & AlignmentMask;
525     Возвращает (first < size) ? first : size
```

