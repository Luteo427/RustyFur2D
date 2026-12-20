# Записи 2080001–2081000

[По модулям](README.md) · [Предыдущий том](symbols-2080.md) · [Следующий том](symbols-2082.md)

<a id="sym-2080001"></a>

## ParallelManager::complete_task_assignment

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal_entry.h, строка 211 · function

```
void ParallelManager::complete_task_assignment(unsigned int count)
```

AST · строки 211–222

```
215 Объявляет — std::unique_lock<std::mutex> lck(m_lock);
216 Обновляет this->m_done_count операцией += с count
217 Если (m_done_count == m_task_count)
219   Вызывает lck.unlock()
220   Вызывает m_complete.notify_all()
```

<a id="sym-2080002"></a>

## ParallelManager::wait

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal_entry.h, строка 227 · function

```
void ParallelManager::wait()
```

AST · строки 227–231

```
229 Объявляет — std::unique_lock<std::mutex> lck(m_lock);
230 Вызывает m_complete.wait(lck, [this]{ return m_done_count == m_task_count; })
```

<a id="sym-2080003"></a>

## ParallelManager::wait::__anoncf646e340102

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal_entry.h, строка 230 · function

```
ParallelManager::wait::__anoncf646e340102
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — [this]
230 Возвращает m_done_count == m_task_count
```

<a id="sym-2080004"></a>

## ParallelManager::term

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_internal_entry.h, строка 242 · function

```
void ParallelManager::term(std::function<void (void)> term_func)
```

AST · строки 242–250

```
244 Объявляет — std::lock_guard<std::mutex> lck(m_lock);
245 Если (!m_term_done)
247   Вызывает term_func()
248   Записывает в m_term_done значение true
```

<a id="sym-2080005"></a>

## astc::fabs

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 121 · function

```
float astc::fabs(float v)
```

Возвращает результат std::fabs с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает std::fabs(v)
```

<a id="sym-2080006"></a>

## astc::isnan

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 133 · function

```
bool astc::isnan(float v)
```

Результат определяет оператор != для левого операнда v и правого операнда v.

AST · строки 133–136

```
135 Возвращает v != v
```

<a id="sym-2080007"></a>

## astc::min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 149 · function

```
T astc::min(T p,T q)
```

AST · строки 149–152

```
151 Возвращает p < q ? p : q
```

<a id="sym-2080008"></a>

## astc::min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 166 · function

```
T astc::min(T p,T q,T r)
```

AST · строки 166–169

```
168 Возвращает min(min(p, q), r)
```

<a id="sym-2080009"></a>

## astc::min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 184 · function

```
T astc::min(T p,T q,T r,T s)
```

AST · строки 184–187

```
186 Возвращает min(min(p, q), min(r, s))
```

<a id="sym-2080010"></a>

## astc::max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 200 · function

```
T astc::max(T p,T q)
```

AST · строки 200–203

```
202 Возвращает p > q ? p : q
```

<a id="sym-2080011"></a>

## astc::max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 217 · function

```
T astc::max(T p,T q,T r)
```

AST · строки 217–220

```
219 Возвращает max(max(p, q), r)
```

<a id="sym-2080012"></a>

## astc::max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 235 · function

```
T astc::max(T p,T q,T r,T s)
```

AST · строки 235–238

```
237 Возвращает max(max(p, q), max(r, s))
```

<a id="sym-2080013"></a>

## astc::clamp

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 252 · function

```
T astc::clamp(T v,T mn,T mx)
```

AST · строки 252–259

```
256 Если (v > mx)
256   Возвращает mx
257 Если (v > mn)
257   Возвращает v
258 Возвращает mn
```

<a id="sym-2080014"></a>

## astc::clamp1f

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 270 · function

```
float astc::clamp1f(float v)
```

Возвращает результат astc::clamp с аргументами v, 0.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает astc::clamp(v, 0.0f, 1.0f)
```

<a id="sym-2080015"></a>

## astc::clamp255f

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 284 · function

```
float astc::clamp255f(float v)
```

Возвращает результат astc::clamp с аргументами v, 0.0f, 255.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает astc::clamp(v, 0.0f, 255.0f)
```

<a id="sym-2080016"></a>

## astc::flt_rd

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 296 · function

```
float astc::flt_rd(float v)
```

Возвращает результат std::floor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает std::floor(v)
```

<a id="sym-2080017"></a>

## astc::flt2int_rtn

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 308 · function

```
int astc::flt2int_rtn(float v)
```

AST · строки 308–312

```
311 Возвращает static_cast<int>(v + 0.5f)
```

<a id="sym-2080018"></a>

## astc::flt2int_rd

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 321 · function

```
int astc::flt2int_rd(float v)
```

AST · строки 321–324

```
323 Возвращает static_cast<int>(v)
```

<a id="sym-2080019"></a>

## astc::float_as_int

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 333 · function

```
int astc::float_as_int(float v)
```

AST · строки 333–338

```
335 Объявляет — union { int a; float b; } u;
336 Записывает в u.b значение v
337 Возвращает u.a
```

<a id="sym-2080020"></a>

## astc::int_as_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 347 · function

```
float astc::int_as_float(int v)
```

AST · строки 347–352

```
349 Объявляет — union { int a; float b; } u;
350 Записывает в u.a значение v
351 Возвращает u.b
```

<a id="sym-2080021"></a>

## astc::rsqrt

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 361 · function

```
float astc::rsqrt(float v)
```

AST · строки 361–364

```
363 Возвращает 1.0f / std::sqrt(v)
```

<a id="sym-2080022"></a>

## astc::sqrt

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 373 · function

```
float astc::sqrt(float v)
```

Возвращает результат std::sqrt с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает std::sqrt(v)
```

<a id="sym-2080023"></a>

## astc::frexp

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 386 · function

```
float astc::frexp(float v,int * expo)
```

AST · строки 386–393

```
388 Объявляет — if32 p;
389 Записывает в p.f значение v
390 Записывает в *expo значение ((p.u >> 23) & 0xFF) - 126
391 Записывает в p.u значение (p.u & 0x807fffff) | 0x3f000000
392 Возвращает p.f
```

<a id="sym-2080024"></a>

## astc::rand_init

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 406 · prototype

```
void astc::rand_init(uint64_t state[2])
```

Комментарий исходника

```
@brief Initialize the seed structure for a random number generator.

Important note: For the purposes of ASTC we want sets of random numbers to
use the codec, but we want the same seed value across instances and threads
to ensure that image output is stable across compressor runs and across
platforms. Every PRNG created by this call will therefore return the same
sequence of values ...

@param state The state structure to initialize.
```

<a id="sym-2080025"></a>

## astc::rand

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 417 · prototype

```
uint64_t astc::rand(uint64_t state[2])
```

Комментарий исходника

```
@brief Return the next random number from the generator.

This RNG is an implementation of the "xoroshoro-128+ 1.0" PRNG, based on the
public-domain implementation given by David Blackman & Sebastiano Vigna at
http://vigna.di.unimi.it/xorshift/xoroshiro128plus.c

@param state The state structure to use/update.
```

<a id="sym-2080026"></a>

## float_to_sf16

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 426 · prototype

```
uint16_t float_to_sf16(float val)
```

Комментарий исходника

```
narrowing float->float conversions
```

<a id="sym-2080027"></a>

## sf16_to_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_mathlib.h, строка 427 · prototype

```
float sf16_to_float(uint16_t val)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1020](symbols-2081.md#sym-2080391) · [строка 1008](symbols-2081.md#sym-2080492) · [строка 1043](symbols-2083.md#sym-2082359) · [строка 1013](symbols-2083.md#sym-2082462)

<a id="sym-2080028"></a>

## round_down_to_simd_multiple_8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 164 · function

```
ASTCENC_SIMD_INLINE unsigned int round_down_to_simd_multiple_8(unsigned int count)
```

AST · строки 164–167

```
166 Возвращает count & static_cast<unsigned int>(~(8 - 1))
```

<a id="sym-2080029"></a>

## round_down_to_simd_multiple_4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 176 · function

```
ASTCENC_SIMD_INLINE unsigned int round_down_to_simd_multiple_4(unsigned int count)
```

AST · строки 176–179

```
178 Возвращает count & static_cast<unsigned int>(~(4 - 1))
```

<a id="sym-2080030"></a>

## round_down_to_simd_multiple_vla

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 190 · function

```
ASTCENC_SIMD_INLINE unsigned int round_down_to_simd_multiple_vla(unsigned int count)
```

AST · строки 190–193

```
192 Возвращает count & static_cast<unsigned int>(~(ASTCENC_SIMD_WIDTH - 1))
```

<a id="sym-2080031"></a>

## round_up_to_simd_multiple_vla

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 204 · function

```
ASTCENC_SIMD_INLINE unsigned int round_up_to_simd_multiple_vla(unsigned int count)
```

AST · строки 204–208

```
206 Объявляет — unsigned int multiples = (count + ASTCENC_SIMD_WIDTH - 1) / ASTCENC_SIMD_WIDTH;
207 Возвращает multiples * ASTCENC_SIMD_WIDTH
```

<a id="sym-2080032"></a>

## change_sign

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 213 · function

```
ASTCENC_SIMD_INLINE vfloat change_sign(vfloat a,vfloat b)
```

AST · строки 213–220

```
215 Объявляет — vint ia = float_as_int(a);
216 Объявляет — vint ib = float_as_int(b);
217 Объявляет — vint sign_mask(static_cast<int>(0x80000000));
218 Объявляет — vint r = ia ^ (ib & sign_mask);
219 Возвращает int_as_float(r)
```

<a id="sym-2080033"></a>

## atan

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 227 · function

```
ASTCENC_SIMD_INLINE vfloat atan(vfloat x)
```

AST · строки 227–234

```
229 Объявляет — vmask c = abs(x) > vfloat(1.0f);
230 Объявляет — vfloat z = change_sign(vfloat(astc::PI_OVER_TWO), x);
231 Объявляет — vfloat y = select(x, vfloat(1.0f) / x, c);
232 Записывает в y значение y / (y * y * vfloat(0.28f) + vfloat(1.0f))
233 Возвращает select(y, z - y, c)
```

<a id="sym-2080034"></a>

## atan2

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 239 · function

```
ASTCENC_SIMD_INLINE vfloat atan2(vfloat y,vfloat x)
```

AST · строки 239–244

```
241 Объявляет — vfloat z = atan(abs(y / x));
242 Объявляет — vmask xmask = vmask(float_as_int(x).m);
243 Возвращает change_sign(select_msb(z, vfloat(astc::PI) - z, xmask), y)
```

<a id="sym-2080035"></a>

## unit4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 249 · function

```
ASTCENC_SIMD_INLINE vfloat4 unit4()
```

Возвращает результат vfloat4 с аргументами 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает vfloat4(0.5f)
```

<a id="sym-2080036"></a>

## unit3

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 257 · function

```
ASTCENC_SIMD_INLINE vfloat4 unit3()
```

AST · строки 257–261

```
259 Объявляет — float val = 0.577350258827209473f;
260 Возвращает vfloat4(val, val, val, 0.0f)
```

<a id="sym-2080037"></a>

## unit2

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 266 · function

```
ASTCENC_SIMD_INLINE vfloat4 unit2()
```

AST · строки 266–270

```
268 Объявляет — float val = 0.707106769084930420f;
269 Возвращает vfloat4(val, val, 0.0f, 0.0f)
```

<a id="sym-2080038"></a>

## vfloat3

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 275 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat3(float a,float b,float c)
```

Возвращает результат vfloat4 с аргументами a, b, c, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает vfloat4(a, b, c, 0.0f)
```

<a id="sym-2080039"></a>

## vfloat2

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 283 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat2(float a,float b)
```

Возвращает результат vfloat4 с аргументами a, b, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает vfloat4(a, b, 0.0f, 0.0f)
```

<a id="sym-2080040"></a>

## normalize

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 291 · function

```
ASTCENC_SIMD_INLINE vfloat4 normalize(vfloat4 a)
```

AST · строки 291–295

```
293 Объявляет — vfloat4 length = dot(a, a);
294 Возвращает a / sqrt(length)
```

<a id="sym-2080041"></a>

## normalize_safe

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 300 · function

```
ASTCENC_SIMD_INLINE vfloat4 normalize_safe(vfloat4 a,vfloat4 safe)
```

AST · строки 300–309

```
302 Объявляет — vfloat4 length = dot(a, a);
303 Если (length.lane<0>() != 0.0f)
305   Возвращает a / sqrt(length)
308 Возвращает safe
```

<a id="sym-2080042"></a>

## exp2

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 326 · function

```
ASTCENC_SIMD_INLINE vfloat4 exp2(vfloat4 x)
```

AST · строки 326–346

```
328 Записывает в x значение clamp(-126.99999f, 129.0f, x)
330 Объявляет — vint4 ipart = float_to_int(x - 0.5f);
331 Объявляет — vfloat4 fpart = x - int_to_float(ipart);
334 Объявляет — vfloat4 iexp = int_as_float(lsl<23>(ipart + 127));
337 Объявляет — vfloat4 fexp = POLY5(fpart, 9.9999994e-1f, 6.9315308e-1f, 2.4015361e-1f, 5.5826318e-2f, 8.9893397e-3f, 1.8775767e-3f);
345 Возвращает iexp * fexp
```

<a id="sym-2080043"></a>

## log2

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 354 · function

```
ASTCENC_SIMD_INLINE vfloat4 log2(vfloat4 x)
```

AST · строки 354–378

```
356 Объявляет — vint4 exp(0x7F800000);
357 Объявляет — vint4 mant(0x007FFFFF);
358 Объявляет — vint4 one(0x3F800000);
360 Объявляет — vint4 i = float_as_int(x);
362 Объявляет — vfloat4 e = int_to_float(lsr<23>(i & exp) - 127);
364 Объявляет — vfloat4 m = int_as_float((i & mant) | one);
367 Объявляет — vfloat4 p = POLY4(m, 2.8882704548164776201f, -2.52074962577807006663f, 1.48116647521213171641f, -0.465725644288844778798f, 0.0596515482674574969533f);
375 Записывает в p значение p * (m - 1.0f)
377 Возвращает p + e
```

<a id="sym-2080044"></a>

## pow

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 385 · function

```
ASTCENC_SIMD_INLINE vfloat4 pow(vfloat4 x,vfloat4 y)
```

AST · строки 385–392

```
387 Объявляет — vmask4 zero_mask = y == vfloat4(0.0f);
388 Объявляет — vfloat4 estimate = exp2(log2(x) * y);
391 Возвращает select(estimate, vfloat4(1.0f), zero_mask)
```

<a id="sym-2080045"></a>

## clz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 399 · function

```
ASTCENC_SIMD_INLINE vint4 clz(vint4 a)
```

AST · строки 399–414

```
406 Записывает в a значение (~lsr<8>(a)) & a
407 Записывает в a значение float_as_int(int_to_float(a))
410 Записывает в a значение vint4(127 + 31) - lsr<23>(a)
413 Возвращает clamp(0, 32, a)
```

<a id="sym-2080046"></a>

## two_to_the_n

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 421 · function

```
ASTCENC_SIMD_INLINE vint4 two_to_the_n(vint4 a)
```

AST · строки 421–436

```
424 Вызывает assert(all(a < vint4(31)))
430 Объявляет — vint4 exp = a + 127;
431 Записывает в exp значение lsl<23>(exp)
434 Объявляет — vfloat4 f = int_as_float(exp);
435 Возвращает float_to_int(f)
```

<a id="sym-2080047"></a>

## unorm16_to_sf16

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 441 · function

```
ASTCENC_SIMD_INLINE vint4 unorm16_to_sf16(vint4 p)
```

AST · строки 441–470

```
443 Объявляет — vint4 fp16_one = vint4(0x3C00);
444 Объявляет — vint4 fp16_small = lsl<8>(p);
446 Объявляет — vmask4 is_one = p == vint4(0xFFFF);
447 Объявляет — vmask4 is_small = p < vint4(4);
451 Ветка препроцессора — #if !defined(__clang__) && defined(_MSC_VER)
452   Объявляет — vint4 a = (~lsr<8>(p)) & p;
453   Записывает в a значение float_as_int(int_to_float(a))
454   Записывает в a значение vint4(127 + 31) - lsr<23>(a)
455   Объявляет — vint4 lz = clamp(0, 32, a) - 16;
456   Ветка препроцессора — #else
457     Объявляет — vint4 lz = clz(p) - 16;
460 Записывает в p значение p * two_to_the_n(lz + 1)
461 Записывает в p значение p & vint4(0xFFFF)
463 Записывает в p значение lsr<6>(p)
465 Записывает в p значение p | lsl<10>(vint4(14) - lz)
467 Объявляет — vint4 r = select(p, fp16_one, is_one);
468 Записывает в r значение select(r, fp16_small, is_small)
469 Возвращает r
```

<a id="sym-2080048"></a>

## lns_to_sf16

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 475 · function

```
ASTCENC_SIMD_INLINE vint4 lns_to_sf16(vint4 p)
```

AST · строки 475–494

```
477 Объявляет — vint4 mc = p & 0x7FF;
478 Объявляет — vint4 ec = lsr<11>(p);
480 Объявляет — vint4 mc_512 = mc * 3;
481 Объявляет — vmask4 mask_512 = mc < vint4(512);
483 Объявляет — vint4 mc_1536 = mc * 4 - 512;
484 Объявляет — vmask4 mask_1536 = mc < vint4(1536);
486 Объявляет — vint4 mc_else = mc * 5 - 2048;
488 Объявляет — vint4 mt = mc_else;
489 Записывает в mt значение select(mt, mc_1536, mask_1536)
490 Записывает в mt значение select(mt, mc_512, mask_512)
492 Объявляет — vint4 res = lsl<10>(ec) | lsr<3>(mt);
493 Возвращает min(res, vint4(0x7BFF))
```

<a id="sym-2080049"></a>

## frexp

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 504 · function

```
ASTCENC_SIMD_INLINE vfloat4 frexp(vfloat4 a,vint4 & exp)
```

AST · строки 504–515

```
507 Объявляет — vint4 ai = float_as_int(a);
510 Записывает в exp значение (lsr<23>(ai) & 0xFF) - 126
513 Объявляет — vint4 manti = (ai & static_cast<int>(0x807FFFFF)) | 0x3F000000;
514 Возвращает int_as_float(manti)
```

<a id="sym-2080050"></a>

## float_to_lns

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 520 · function

```
ASTCENC_SIMD_INLINE vfloat4 float_to_lns(vfloat4 a)
```

AST · строки 520–558

```
522 Объявляет — vint4 exp;
523 Объявляет — vfloat4 mant = frexp(a, exp);
526 Объявляет — vmask4 mask_underflow_nan = ~(a > vfloat4(1.0f / 67108864.0f));
527 Объявляет — vmask4 mask_infinity = a >= vfloat4(65536.0f);
530 Объявляет — vmask4 exp_lt_m13 = exp < vint4(-13);
532 Объявляет — vfloat4 a1a = a * 33554432.0f;
533 Объявляет — vint4 expa = vint4::zero();
535 Объявляет — vfloat4 a1b = (mant - 0.5f) * 4096;
536 Объявляет — vint4 expb = exp + 14;
538 Записывает в a значение select(a1b, a1a, exp_lt_m13)
539 Записывает в exp значение select(expb, expa, exp_lt_m13)
541 Объявляет — vmask4 a_lt_384 = a < vfloat4(384.0f);
542 Объявляет — vmask4 a_lt_1408 = a <= vfloat4(1408.0f);
544 Объявляет — vfloat4 a2a = a * (4.0f / 3.0f);
545 Объявляет — vfloat4 a2b = a + 128.0f;
546 Объявляет — vfloat4 a2c = (a + 512.0f) * (4.0f / 5.0f);
548 Записывает в a значение a2c
549 Записывает в a значение select(a, a2b, a_lt_1408)
550 Записывает в a значение select(a, a2a, a_lt_384)
552 Записывает в a значение a + (int_to_float(exp) * 2048.0f) + 1.0f
554 Записывает в a значение select(a, vfloat4(65535.0f), mask_infinity)
555 Записывает в a значение select(a, vfloat4::zero(), mask_underflow_nan)
557 Возвращает a
```

<a id="sym-2080051"></a>

## astc::pow

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib.h, строка 563 · function

```
ASTCENC_SIMD_INLINE float astc::pow(float x,float y)
```

AST · строки 563–566

```
565 Возвращает pow(vfloat4(x), vfloat4(y)).lane<0>()
```

<a id="sym-2080052"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 54 · prototype

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2080053"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 62 · function

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8(const float * p)
```

AST · строки 62–65

```
64 Записывает в m значение _mm256_loadu_ps(p)
```

<a id="sym-2080054"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 72 · function

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8(float a)
```

AST · строки 72–75

```
74 Записывает в m значение _mm256_set1_ps(a)
```

<a id="sym-2080055"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 82 · function

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8(float a,float b,float c,float d,float e,float f,float g,float h)
```

AST · строки 82–87

```
86 Записывает в m значение _mm256_set_ps(h, g, f, e, d, c, b, a)
```

<a id="sym-2080056"></a>

## vfloat8::vfloat8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 92 · function

```
ASTCENC_SIMD_INLINE vfloat8::vfloat8(__m256 a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в m значение a
```

<a id="sym-2080057"></a>

## vfloat8::lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 100 · function

```
ASTCENC_SIMD_INLINE float vfloat8::lane() const
```

AST · строки 100–109

```
102 Ветка препроцессора — #if !defined(__clang__) && defined(_MSC_VER)
103   Возвращает m.m256_f32[l]
104   Ветка препроцессора — #else
105     Объявляет — union { __m256 m; float f[8]; } cvt;
106     Записывает в cvt.m значение m
107     Возвращает cvt.f[l]
```

<a id="sym-2080058"></a>

## vfloat8::zero

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 114 · function

```
ASTCENC_SIMD_INLINE vfloat8 vfloat8::zero()
```

AST · строки 114–117

```
116 Возвращает vfloat8(_mm256_setzero_ps())
```

<a id="sym-2080059"></a>

## vfloat8::load1

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 122 · function

```
ASTCENC_SIMD_INLINE vfloat8 vfloat8::load1(const float * p)
```

AST · строки 122–125

```
124 Возвращает vfloat8(_mm256_broadcast_ss(p))
```

<a id="sym-2080060"></a>

## vfloat8::loada

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 130 · function

```
ASTCENC_SIMD_INLINE vfloat8 vfloat8::loada(const float * p)
```

AST · строки 130–133

```
132 Возвращает vfloat8(_mm256_load_ps(p))
```

<a id="sym-2080061"></a>

## vfloat8::lane_id

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 138 · function

```
ASTCENC_SIMD_INLINE vfloat8 vfloat8::lane_id()
```

AST · строки 138–141

```
140 Возвращает vfloat8(_mm256_set_ps(7, 6, 5, 4, 3, 2, 1, 0))
```

<a id="sym-2080062"></a>

## vint8::vint8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 161 · prototype

```
ASTCENC_SIMD_INLINE vint8::vint8()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2080063"></a>

## vint8::vint8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 169 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(const int * p)
```

AST · строки 169–172

```
171 Записывает в m значение _mm256_loadu_si256(reinterpret_cast<const __m256i*>(p))
```

<a id="sym-2080064"></a>

## vint8::vint8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 177 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(const uint8_t * p)
```

AST · строки 177–181

```
180 Записывает в m значение _mm256_cvtepu8_epi32(_mm_cvtsi64_si128(*reinterpret_cast<const long long*>(p)))
```

<a id="sym-2080065"></a>

## vint8::vint8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 188 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(int a)
```

AST · строки 188–191

```
190 Записывает в m значение _mm256_set1_epi32(a)
```

<a id="sym-2080066"></a>

## vint8::vint8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 198 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(int a,int b,int c,int d,int e,int f,int g,int h)
```

AST · строки 198–203

```
202 Записывает в m значение _mm256_set_epi32(h, g, f, e, d, c, b, a)
```

<a id="sym-2080067"></a>

## vint8::vint8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 208 · function

```
ASTCENC_SIMD_INLINE vint8::vint8(__m256i a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–211

```
210 Записывает в m значение a
```

<a id="sym-2080068"></a>

## vint8::lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 216 · function

```
ASTCENC_SIMD_INLINE int vint8::lane() const
```

AST · строки 216–225

```
218 Ветка препроцессора — #if !defined(__clang__) && defined(_MSC_VER)
219   Возвращает m.m256i_i32[l]
220   Ветка препроцессора — #else
221     Объявляет — union { __m256i m; int f[8]; } cvt;
222     Записывает в cvt.m значение m
223     Возвращает cvt.f[l]
```

<a id="sym-2080069"></a>

## vint8::zero

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 230 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::zero()
```

AST · строки 230–233

```
232 Возвращает vint8(_mm256_setzero_si256())
```

<a id="sym-2080070"></a>

## vint8::load1

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 238 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::load1(const int * p)
```

AST · строки 238–242

```
240 Объявляет — __m128i a = _mm_set1_epi32(*p);
241 Возвращает vint8(_mm256_broadcastd_epi32(a))
```

<a id="sym-2080071"></a>

## vint8::loada

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 247 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::loada(const int * p)
```

AST · строки 247–250

```
249 Возвращает vint8(_mm256_load_si256(reinterpret_cast<const __m256i*>(p)))
```

<a id="sym-2080072"></a>

## vint8::lane_id

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 255 · function

```
ASTCENC_SIMD_INLINE vint8 vint8::lane_id()
```

AST · строки 255–258

```
257 Возвращает vint8(_mm256_set_epi32(7, 6, 5, 4, 3, 2, 1, 0))
```

<a id="sym-2080073"></a>

## vmask8::vmask8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 278 · function

```
ASTCENC_SIMD_INLINE vmask8::vmask8(__m256 a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–281

```
280 Записывает в m значение a
```

<a id="sym-2080074"></a>

## vmask8::vmask8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 286 · function

```
ASTCENC_SIMD_INLINE vmask8::vmask8(__m256i a)
```

AST · строки 286–289

```
288 Записывает в m значение _mm256_castsi256_ps(a)
```

<a id="sym-2080075"></a>

## vmask8::vmask8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 294 · function

```
ASTCENC_SIMD_INLINE vmask8::vmask8(bool a)
```

AST · строки 294–298

```
296 Объявляет — vint8 mask(a == false ? 0 : -1);
297 Записывает в m значение _mm256_castsi256_ps(mask.m)
```

<a id="sym-2080076"></a>

## operator |

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 313 · function

```
ASTCENC_SIMD_INLINE vmask8 operator |(vmask8 a,vmask8 b)
```

AST · строки 313–316

```
315 Возвращает vmask8(_mm256_or_ps(a.m, b.m))
```

<a id="sym-2080077"></a>

## operator &

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 321 · function

```
ASTCENC_SIMD_INLINE vmask8 operator &(vmask8 a,vmask8 b)
```

AST · строки 321–324

```
323 Возвращает vmask8(_mm256_and_ps(a.m, b.m))
```

<a id="sym-2080078"></a>

## operator ^

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 329 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ^(vmask8 a,vmask8 b)
```

AST · строки 329–332

```
331 Возвращает vmask8(_mm256_xor_ps(a.m, b.m))
```

<a id="sym-2080079"></a>

## operator ~

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 337 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ~(vmask8 a)
```

AST · строки 337–340

```
339 Возвращает vmask8(_mm256_xor_si256(_mm256_castps_si256(a.m), _mm256_set1_epi32(-1)))
```

<a id="sym-2080080"></a>

## mask

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 347 · function

```
ASTCENC_SIMD_INLINE unsigned int mask(vmask8 a)
```

AST · строки 347–350

```
349 Возвращает static_cast<unsigned int>(_mm256_movemask_ps(a.m))
```

<a id="sym-2080081"></a>

## any

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 355 · function

```
ASTCENC_SIMD_INLINE bool any(vmask8 a)
```

AST · строки 355–358

```
357 Возвращает mask(a) != 0
```

<a id="sym-2080082"></a>

## all

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 363 · function

```
ASTCENC_SIMD_INLINE bool all(vmask8 a)
```

AST · строки 363–366

```
365 Возвращает mask(a) == 0xFF
```

<a id="sym-2080083"></a>

## operator +

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 374 · function

```
ASTCENC_SIMD_INLINE vint8 operator +(vint8 a,vint8 b)
```

AST · строки 374–377

```
376 Возвращает vint8(_mm256_add_epi32(a.m, b.m))
```

<a id="sym-2080084"></a>

## operator +=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 382 · function

```
ASTCENC_SIMD_INLINE vint8 & operator +=(vint8 & a,const vint8 & b)
```

Границы Ctags · строки 382–386

```
384 Записывает в a значение a + b
385 Возвращает a
```

<a id="sym-2080085"></a>

## operator -

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 391 · function

```
ASTCENC_SIMD_INLINE vint8 operator -(vint8 a,vint8 b)
```

AST · строки 391–394

```
393 Возвращает vint8(_mm256_sub_epi32(a.m, b.m))
```

<a id="sym-2080086"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 399 · function

```
ASTCENC_SIMD_INLINE vint8 operator *(vint8 a,vint8 b)
```

AST · строки 399–402

```
401 Возвращает vint8(_mm256_mullo_epi32(a.m, b.m))
```

<a id="sym-2080087"></a>

## operator ~

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 407 · function

```
ASTCENC_SIMD_INLINE vint8 operator ~(vint8 a)
```

AST · строки 407–410

```
409 Возвращает vint8(_mm256_xor_si256(a.m, _mm256_set1_epi32(-1)))
```

<a id="sym-2080088"></a>

## operator |

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 415 · function

```
ASTCENC_SIMD_INLINE vint8 operator |(vint8 a,vint8 b)
```

AST · строки 415–418

```
417 Возвращает vint8(_mm256_or_si256(a.m, b.m))
```

<a id="sym-2080089"></a>

## operator &

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 423 · function

```
ASTCENC_SIMD_INLINE vint8 operator &(vint8 a,vint8 b)
```

AST · строки 423–426

```
425 Возвращает vint8(_mm256_and_si256(a.m, b.m))
```

<a id="sym-2080090"></a>

## operator ^

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 431 · function

```
ASTCENC_SIMD_INLINE vint8 operator ^(vint8 a,vint8 b)
```

AST · строки 431–434

```
433 Возвращает vint8(_mm256_xor_si256(a.m, b.m))
```

<a id="sym-2080091"></a>

## operator ==

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 439 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ==(vint8 a,vint8 b)
```

AST · строки 439–442

```
441 Возвращает vmask8(_mm256_cmpeq_epi32(a.m, b.m))
```

<a id="sym-2080092"></a>

## operator !=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 447 · function

```
ASTCENC_SIMD_INLINE vmask8 operator !=(vint8 a,vint8 b)
```

AST · строки 447–450

```
449 Возвращает ~vmask8(_mm256_cmpeq_epi32(a.m, b.m))
```

<a id="sym-2080093"></a>

## operator <

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 455 · function

```
ASTCENC_SIMD_INLINE vmask8 operator <(vint8 a,vint8 b)
```

AST · строки 455–458

```
457 Возвращает vmask8(_mm256_cmpgt_epi32(b.m, a.m))
```

<a id="sym-2080094"></a>

## operator >

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 463 · function

```
ASTCENC_SIMD_INLINE vmask8 operator >(vint8 a,vint8 b)
```

AST · строки 463–466

```
465 Возвращает vmask8(_mm256_cmpgt_epi32(a.m, b.m))
```

<a id="sym-2080095"></a>

## lsl

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 471 · function

```
ASTCENC_SIMD_INLINE vint8 lsl(vint8 a)
```

AST · строки 471–474

```
473 Возвращает vint8(_mm256_slli_epi32(a.m, s))
```

<a id="sym-2080096"></a>

## asr

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 479 · function

```
ASTCENC_SIMD_INLINE vint8 asr(vint8 a)
```

AST · строки 479–482

```
481 Возвращает vint8(_mm256_srai_epi32(a.m, s))
```

<a id="sym-2080097"></a>

## lsr

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 487 · function

```
ASTCENC_SIMD_INLINE vint8 lsr(vint8 a)
```

AST · строки 487–490

```
489 Возвращает vint8(_mm256_srli_epi32(a.m, s))
```

<a id="sym-2080098"></a>

## min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 495 · function

```
ASTCENC_SIMD_INLINE vint8 min(vint8 a,vint8 b)
```

AST · строки 495–498

```
497 Возвращает vint8(_mm256_min_epi32(a.m, b.m))
```

<a id="sym-2080099"></a>

## max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 503 · function

```
ASTCENC_SIMD_INLINE vint8 max(vint8 a,vint8 b)
```

AST · строки 503–506

```
505 Возвращает vint8(_mm256_max_epi32(a.m, b.m))
```

<a id="sym-2080100"></a>

## hmin

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 511 · function

```
ASTCENC_SIMD_INLINE vint8 hmin(vint8 a)
```

AST · строки 511–521

```
513 Объявляет — __m128i m = _mm_min_epi32(_mm256_extracti128_si256(a.m, 0), _mm256_extracti128_si256(a.m, 1));
514 Записывает в m значение _mm_min_epi32(m, _mm_shuffle_epi32(m, _MM_SHUFFLE(0,0,3,2)))
515 Записывает в m значение _mm_min_epi32(m, _mm_shuffle_epi32(m, _MM_SHUFFLE(0,0,0,1)))
516 Записывает в m значение _mm_shuffle_epi32(m, _MM_SHUFFLE(0,0,0,0))
518 Объявляет — __m256i r = astcenc_mm256_set_m128i(m, m);
519 Объявляет — vint8 vmin(r);
520 Возвращает vmin
```

<a id="sym-2080101"></a>

## hmax

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 526 · function

```
ASTCENC_SIMD_INLINE vint8 hmax(vint8 a)
```

AST · строки 526–536

```
528 Объявляет — __m128i m = _mm_max_epi32(_mm256_extracti128_si256(a.m, 0), _mm256_extracti128_si256(a.m, 1));
529 Записывает в m значение _mm_max_epi32(m, _mm_shuffle_epi32(m, _MM_SHUFFLE(0,0,3,2)))
530 Записывает в m значение _mm_max_epi32(m, _mm_shuffle_epi32(m, _MM_SHUFFLE(0,0,0,1)))
531 Записывает в m значение _mm_shuffle_epi32(m, _MM_SHUFFLE(0,0,0,0))
533 Объявляет — __m256i r = astcenc_mm256_set_m128i(m, m);
534 Объявляет — vint8 vmax(r);
535 Возвращает vmax
```

<a id="sym-2080102"></a>

## storea

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 541 · function

```
ASTCENC_SIMD_INLINE void storea(vint8 a,int * p)
```

AST · строки 541–544

```
543 Вызывает _mm256_store_si256(reinterpret_cast<__m256i*>(p), a.m)
```

<a id="sym-2080103"></a>

## store

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 549 · function

```
ASTCENC_SIMD_INLINE void store(vint8 a,int * p)
```

AST · строки 549–552

```
551 Вызывает _mm256_storeu_si256(reinterpret_cast<__m256i*>(p), a.m)
```

<a id="sym-2080104"></a>

## store_nbytes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 557 · function

```
ASTCENC_SIMD_INLINE void store_nbytes(vint8 a,uint8_t * p)
```

AST · строки 557–563

```
562 Вызывает _mm_storel_epi64(reinterpret_cast<__m128i*>(p), _mm256_extracti128_si256(a.m, 0))
```

<a id="sym-2080105"></a>

## gatheri

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 568 · function

```
ASTCENC_SIMD_INLINE vint8 gatheri(const int * base,vint8 indices)
```

AST · строки 568–571

```
570 Возвращает vint8(_mm256_i32gather_epi32(base, indices.m, 4))
```

<a id="sym-2080106"></a>

## pack_low_bytes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 576 · function

```
ASTCENC_SIMD_INLINE vint8 pack_low_bytes(vint8 v)
```

AST · строки 576–589

```
578 Объявляет — __m256i shuf = _mm256_set_epi8(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 28, 24, 20, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 12, 8, 4, 0);
582 Объявляет — __m256i a = _mm256_shuffle_epi8(v.m, shuf);
583 Объявляет — __m128i a0 = _mm256_extracti128_si256(a, 0);
584 Объявляет — __m128i a1 = _mm256_extracti128_si256(a, 1);
585 Объявляет — __m128i b = _mm_unpacklo_epi32(a0, a1);
587 Объявляет — __m256i r = astcenc_mm256_set_m128i(b, b);
588 Возвращает vint8(r)
```

<a id="sym-2080107"></a>

## select

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 594 · function

```
ASTCENC_SIMD_INLINE vint8 select(vint8 a,vint8 b,vmask8 cond)
```

AST · строки 594–598

```
596 Объявляет — __m256i condi = _mm256_castps_si256(cond.m);
597 Возвращает vint8(_mm256_blendv_epi8(a.m, b.m, condi))
```

<a id="sym-2080108"></a>

## operator +

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 607 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator +(vfloat8 a,vfloat8 b)
```

AST · строки 607–610

```
609 Возвращает vfloat8(_mm256_add_ps(a.m, b.m))
```

<a id="sym-2080109"></a>

## operator +=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 615 · function

```
ASTCENC_SIMD_INLINE vfloat8 & operator +=(vfloat8 & a,const vfloat8 & b)
```

Границы Ctags · строки 615–619

```
617 Записывает в a значение a + b
618 Возвращает a
```

<a id="sym-2080110"></a>

## operator -

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 624 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator -(vfloat8 a,vfloat8 b)
```

AST · строки 624–627

```
626 Возвращает vfloat8(_mm256_sub_ps(a.m, b.m))
```

<a id="sym-2080111"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 632 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator *(vfloat8 a,vfloat8 b)
```

AST · строки 632–635

```
634 Возвращает vfloat8(_mm256_mul_ps(a.m, b.m))
```

<a id="sym-2080112"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 640 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator *(vfloat8 a,float b)
```

AST · строки 640–643

```
642 Возвращает vfloat8(_mm256_mul_ps(a.m, _mm256_set1_ps(b)))
```

<a id="sym-2080113"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 648 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator *(float a,vfloat8 b)
```

AST · строки 648–651

```
650 Возвращает vfloat8(_mm256_mul_ps(_mm256_set1_ps(a), b.m))
```

<a id="sym-2080114"></a>

## operator /

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 656 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator /(vfloat8 a,vfloat8 b)
```

AST · строки 656–659

```
658 Возвращает vfloat8(_mm256_div_ps(a.m, b.m))
```

<a id="sym-2080115"></a>

## operator /

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 664 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator /(vfloat8 a,float b)
```

AST · строки 664–667

```
666 Возвращает vfloat8(_mm256_div_ps(a.m, _mm256_set1_ps(b)))
```

<a id="sym-2080116"></a>

## operator /

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 673 · function

```
ASTCENC_SIMD_INLINE vfloat8 operator /(float a,vfloat8 b)
```

AST · строки 673–676

```
675 Возвращает vfloat8(_mm256_div_ps(_mm256_set1_ps(a), b.m))
```

<a id="sym-2080117"></a>

## operator ==

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 682 · function

```
ASTCENC_SIMD_INLINE vmask8 operator ==(vfloat8 a,vfloat8 b)
```

AST · строки 682–685

```
684 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_EQ_OQ))
```

<a id="sym-2080118"></a>

## operator !=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 690 · function

```
ASTCENC_SIMD_INLINE vmask8 operator !=(vfloat8 a,vfloat8 b)
```

AST · строки 690–693

```
692 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_NEQ_OQ))
```

<a id="sym-2080119"></a>

## operator <

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 698 · function

```
ASTCENC_SIMD_INLINE vmask8 operator <(vfloat8 a,vfloat8 b)
```

AST · строки 698–701

```
700 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_LT_OQ))
```

<a id="sym-2080120"></a>

## operator >

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 706 · function

```
ASTCENC_SIMD_INLINE vmask8 operator >(vfloat8 a,vfloat8 b)
```

AST · строки 706–709

```
708 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_GT_OQ))
```

<a id="sym-2080121"></a>

## operator <=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 714 · function

```
ASTCENC_SIMD_INLINE vmask8 operator <=(vfloat8 a,vfloat8 b)
```

AST · строки 714–717

```
716 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_LE_OQ))
```

<a id="sym-2080122"></a>

## operator >=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 722 · function

```
ASTCENC_SIMD_INLINE vmask8 operator >=(vfloat8 a,vfloat8 b)
```

AST · строки 722–725

```
724 Возвращает vmask8(_mm256_cmp_ps(a.m, b.m, _CMP_GE_OQ))
```

<a id="sym-2080123"></a>

## min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 732 · function

```
ASTCENC_SIMD_INLINE vfloat8 min(vfloat8 a,vfloat8 b)
```

AST · строки 732–735

```
734 Возвращает vfloat8(_mm256_min_ps(a.m, b.m))
```

<a id="sym-2080124"></a>

## min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 742 · function

```
ASTCENC_SIMD_INLINE vfloat8 min(vfloat8 a,float b)
```

AST · строки 742–745

```
744 Возвращает min(a, vfloat8(b))
```

<a id="sym-2080125"></a>

## max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 752 · function

```
ASTCENC_SIMD_INLINE vfloat8 max(vfloat8 a,vfloat8 b)
```

AST · строки 752–755

```
754 Возвращает vfloat8(_mm256_max_ps(a.m, b.m))
```

<a id="sym-2080126"></a>

## max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 762 · function

```
ASTCENC_SIMD_INLINE vfloat8 max(vfloat8 a,float b)
```

AST · строки 762–765

```
764 Возвращает max(a, vfloat8(b))
```

<a id="sym-2080127"></a>

## clamp

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 773 · function

```
ASTCENC_SIMD_INLINE vfloat8 clamp(float min,float max,vfloat8 a)
```

AST · строки 773–779

```
776 Записывает в a.m значение _mm256_max_ps(a.m, _mm256_set1_ps(min))
777 Записывает в a.m значение _mm256_min_ps(a.m, _mm256_set1_ps(max))
778 Возвращает a
```

<a id="sym-2080128"></a>

## clampz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 787 · function

```
ASTCENC_SIMD_INLINE vfloat8 clampz(float max,vfloat8 a)
```

AST · строки 787–792

```
789 Записывает в a.m значение _mm256_max_ps(a.m, _mm256_setzero_ps())
790 Записывает в a.m значение _mm256_min_ps(a.m, _mm256_set1_ps(max))
791 Возвращает a
```

<a id="sym-2080129"></a>

## clampzo

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 799 · function

```
ASTCENC_SIMD_INLINE vfloat8 clampzo(vfloat8 a)
```

AST · строки 799–804

```
801 Записывает в a.m значение _mm256_max_ps(a.m, _mm256_setzero_ps())
802 Записывает в a.m значение _mm256_min_ps(a.m, _mm256_set1_ps(1.0f))
803 Возвращает a
```

<a id="sym-2080130"></a>

## abs

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 809 · function

```
ASTCENC_SIMD_INLINE vfloat8 abs(vfloat8 a)
```

AST · строки 809–813

```
811 Объявляет — __m256 msk = _mm256_castsi256_ps(_mm256_set1_epi32(0x7fffffff));
812 Возвращает vfloat8(_mm256_and_ps(a.m, msk))
```

<a id="sym-2080131"></a>

## round

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 818 · function

```
ASTCENC_SIMD_INLINE vfloat8 round(vfloat8 a)
```

AST · строки 818–822

```
820 Объявляет — constexpr int flags = _MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC;
821 Возвращает vfloat8(_mm256_round_ps(a.m, flags))
```

<a id="sym-2080132"></a>

## hmin

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 827 · function

```
ASTCENC_SIMD_INLINE vfloat8 hmin(vfloat8 a)
```

AST · строки 827–845

```
829 Объявляет — __m128 vlow = _mm256_castps256_ps128(a.m);
830 Объявляет — __m128 vhigh = _mm256_extractf128_ps(a.m, 1);
831 Записывает в vlow значение _mm_min_ps(vlow, vhigh)
834 Объявляет — __m128 shuf = _mm_shuffle_ps(vlow, vlow, _MM_SHUFFLE(2, 3, 0, 1));
835 Объявляет — __m128 mins = _mm_min_ps(vlow, shuf);
836 Записывает в shuf значение _mm_movehl_ps(shuf, mins)
837 Записывает в mins значение _mm_min_ss(mins, shuf)
842 Объявляет — __m256 r = _mm256_insertf128_ps(_mm256_castps128_ps256(mins), mins, 1);
844 Возвращает vfloat8(_mm256_permute_ps(r, 0))
```

<a id="sym-2080133"></a>

## hmin_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 850 · function

```
ASTCENC_SIMD_INLINE float hmin_s(vfloat8 a)
```

AST · строки 850–853

```
852 Возвращает hmin(a).lane<0>()
```

<a id="sym-2080134"></a>

## hmax

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 858 · function

```
ASTCENC_SIMD_INLINE vfloat8 hmax(vfloat8 a)
```

AST · строки 858–875

```
860 Объявляет — __m128 vlow = _mm256_castps256_ps128(a.m);
861 Объявляет — __m128 vhigh = _mm256_extractf128_ps(a.m, 1);
862 Записывает в vhigh значение _mm_max_ps(vlow, vhigh)
865 Объявляет — __m128 shuf = _mm_shuffle_ps(vhigh, vhigh, _MM_SHUFFLE(2, 3, 0, 1));
866 Объявляет — __m128 maxs = _mm_max_ps(vhigh, shuf);
867 Записывает в shuf значение _mm_movehl_ps(shuf,maxs)
868 Записывает в maxs значение _mm_max_ss(maxs, shuf)
873 Объявляет — __m256 r = _mm256_insertf128_ps(_mm256_castps128_ps256(maxs), maxs, 1);
874 Возвращает vfloat8(_mm256_permute_ps(r, 0))
```

<a id="sym-2080135"></a>

## hmax_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 880 · function

```
ASTCENC_SIMD_INLINE float hmax_s(vfloat8 a)
```

AST · строки 880–883

```
882 Возвращает hmax(a).lane<0>()
```

<a id="sym-2080136"></a>

## hadd_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 888 · function

```
ASTCENC_SIMD_INLINE float hadd_s(vfloat8 a)
```

AST · строки 888–894

```
891 Объявляет — vfloat4 lo(_mm256_extractf128_ps(a.m, 0));
892 Объявляет — vfloat4 hi(_mm256_extractf128_ps(a.m, 1));
893 Возвращает hadd_s(lo) + hadd_s(hi)
```

<a id="sym-2080137"></a>

## select

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 899 · function

```
ASTCENC_SIMD_INLINE vfloat8 select(vfloat8 a,vfloat8 b,vmask8 cond)
```

AST · строки 899–902

```
901 Возвращает vfloat8(_mm256_blendv_ps(a.m, b.m, cond.m))
```

<a id="sym-2080138"></a>

## select_msb

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 907 · function

```
ASTCENC_SIMD_INLINE vfloat8 select_msb(vfloat8 a,vfloat8 b,vmask8 cond)
```

AST · строки 907–910

```
909 Возвращает vfloat8(_mm256_blendv_ps(a.m, b.m, cond.m))
```

<a id="sym-2080139"></a>

## haccumulate

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 917 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat4 & accum,vfloat8 a)
```

AST · строки 917–924

```
919 Объявляет — vfloat4 lo(_mm256_extractf128_ps(a.m, 0));
920 Вызывает haccumulate(accum, lo)
922 Объявляет — vfloat4 hi(_mm256_extractf128_ps(a.m, 1));
923 Вызывает haccumulate(accum, hi)
```

<a id="sym-2080140"></a>

## haccumulate

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 931 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat8 & accum,vfloat8 a)
```

AST · строки 931–934

```
933 Обновляет accum операцией += с a
```

<a id="sym-2080141"></a>

## haccumulate

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 941 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat4 & accum,vfloat8 a,vmask8 m)
```

AST · строки 941–945

```
943 Записывает в a значение select(vfloat8::zero(), a, m)
944 Вызывает haccumulate(accum, a)
```

<a id="sym-2080142"></a>

## haccumulate

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 952 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat8 & accum,vfloat8 a,vmask8 m)
```

AST · строки 952–956

```
954 Записывает в a значение select(vfloat8::zero(), a, m)
955 Вызывает haccumulate(accum, a)
```

<a id="sym-2080143"></a>

## sqrt

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 961 · function

```
ASTCENC_SIMD_INLINE vfloat8 sqrt(vfloat8 a)
```

AST · строки 961–964

```
963 Возвращает vfloat8(_mm256_sqrt_ps(a.m))
```

<a id="sym-2080144"></a>

## gatherf

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 969 · function

```
ASTCENC_SIMD_INLINE vfloat8 gatherf(const float * base,vint8 indices)
```

AST · строки 969–972

```
971 Возвращает vfloat8(_mm256_i32gather_ps(base, indices.m, 4))
```

<a id="sym-2080145"></a>

## store

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 977 · function

```
ASTCENC_SIMD_INLINE void store(vfloat8 a,float * p)
```

Передаёт управление _mm256_storeu_ps с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 977–980

```
979 Вызывает _mm256_storeu_ps(p, a.m)
```

<a id="sym-2080146"></a>

## storea

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 985 · function

```
ASTCENC_SIMD_INLINE void storea(vfloat8 a,float * p)
```

Передаёт управление _mm256_store_ps с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 985–988

```
987 Вызывает _mm256_store_ps(p, a.m)
```

<a id="sym-2080147"></a>

## float_to_int

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 993 · function

```
ASTCENC_SIMD_INLINE vint8 float_to_int(vfloat8 a)
```

AST · строки 993–996

```
995 Возвращает vint8(_mm256_cvttps_epi32(a.m))
```

<a id="sym-2080148"></a>

## float_to_int_rtn

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1001 · function

```
ASTCENC_SIMD_INLINE vint8 float_to_int_rtn(vfloat8 a)
```

AST · строки 1001–1005

```
1003 Записывает в a значение round(a)
1004 Возвращает vint8(_mm256_cvttps_epi32(a.m))
```

<a id="sym-2080149"></a>

## int_to_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1011 · function

```
ASTCENC_SIMD_INLINE vfloat8 int_to_float(vint8 a)
```

AST · строки 1011–1014

```
1013 Возвращает vfloat8(_mm256_cvtepi32_ps(a.m))
```

<a id="sym-2080150"></a>

## float_as_int

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1023 · function

```
ASTCENC_SIMD_INLINE vint8 float_as_int(vfloat8 a)
```

AST · строки 1023–1026

```
1025 Возвращает vint8(_mm256_castps_si256(a.m))
```

<a id="sym-2080151"></a>

## int_as_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1035 · function

```
ASTCENC_SIMD_INLINE vfloat8 int_as_float(vint8 a)
```

AST · строки 1035–1038

```
1037 Возвращает vfloat8(_mm256_castsi256_ps(a.m))
```

<a id="sym-2080152"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1043 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint8 & t0p)
```

AST · строки 1043–1048

```
1046 Объявляет — __m128i t0n = t0.m;
1047 Записывает в t0p значение vint8(astcenc_mm256_set_m128i(t0n, t0n))
```

<a id="sym-2080153"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1053 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint4 t1,vint8 & t0p,vint8 & t1p)
```

AST · строки 1053–1061

```
1056 Объявляет — __m128i t0n = t0.m;
1057 Записывает в t0p значение vint8(astcenc_mm256_set_m128i(t0n, t0n))
1059 Объявляет — __m128i t1n = _mm_xor_si128(t0.m, t1.m);
1060 Записывает в t1p значение vint8(astcenc_mm256_set_m128i(t1n, t1n))
```

<a id="sym-2080154"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1066 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint4 t1,vint4 t2,vint4 t3,vint8 & t0p,vint8 & t1p,vint8 & t2p,vint8 & t3p)
```

AST · строки 1066–1082

```
1071 Объявляет — __m128i t0n = t0.m;
1072 Записывает в t0p значение vint8(astcenc_mm256_set_m128i(t0n, t0n))
1074 Объявляет — __m128i t1n = _mm_xor_si128(t0.m, t1.m);
1075 Записывает в t1p значение vint8(astcenc_mm256_set_m128i(t1n, t1n))
1077 Объявляет — __m128i t2n = _mm_xor_si128(t1.m, t2.m);
1078 Записывает в t2p значение vint8(astcenc_mm256_set_m128i(t2n, t2n))
1080 Объявляет — __m128i t3n = _mm_xor_si128(t2.m, t3.m);
1081 Записывает в t3p значение vint8(astcenc_mm256_set_m128i(t3n, t3n))
```

<a id="sym-2080155"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1087 · function

```
ASTCENC_SIMD_INLINE vint8 vtable_8bt_32bi(vint8 t0,vint8 idx)
```

AST · строки 1087–1094

```
1090 Объявляет — __m256i idxx = _mm256_or_si256(idx.m, _mm256_set1_epi32(static_cast<int>(0xFFFFFF00)));
1092 Объявляет — __m256i result = _mm256_shuffle_epi8(t0.m, idxx);
1093 Возвращает vint8(result)
```

<a id="sym-2080156"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1099 · function

```
ASTCENC_SIMD_INLINE vint8 vtable_8bt_32bi(vint8 t0,vint8 t1,vint8 idx)
```

AST · строки 1099–1110

```
1102 Объявляет — __m256i idxx = _mm256_or_si256(idx.m, _mm256_set1_epi32(static_cast<int>(0xFFFFFF00)));
1104 Объявляет — __m256i result = _mm256_shuffle_epi8(t0.m, idxx);
1105 Записывает в idxx значение _mm256_sub_epi8(idxx, _mm256_set1_epi8(16))
1107 Объявляет — __m256i result2 = _mm256_shuffle_epi8(t1.m, idxx);
1108 Записывает в result значение _mm256_xor_si256(result, result2)
1109 Возвращает vint8(result)
```

<a id="sym-2080157"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1115 · function

```
ASTCENC_SIMD_INLINE vint8 vtable_8bt_32bi(vint8 t0,vint8 t1,vint8 t2,vint8 t3,vint8 idx)
```

AST · строки 1115–1135

```
1118 Объявляет — __m256i idxx = _mm256_or_si256(idx.m, _mm256_set1_epi32(static_cast<int>(0xFFFFFF00)));
1120 Объявляет — __m256i result = _mm256_shuffle_epi8(t0.m, idxx);
1121 Записывает в idxx значение _mm256_sub_epi8(idxx, _mm256_set1_epi8(16))
1123 Объявляет — __m256i result2 = _mm256_shuffle_epi8(t1.m, idxx);
1124 Записывает в result значение _mm256_xor_si256(result, result2)
1125 Записывает в idxx значение _mm256_sub_epi8(idxx, _mm256_set1_epi8(16))
1127 Записывает в result2 значение _mm256_shuffle_epi8(t2.m, idxx)
1128 Записывает в result значение _mm256_xor_si256(result, result2)
1129 Записывает в idxx значение _mm256_sub_epi8(idxx, _mm256_set1_epi8(16))
1131 Записывает в result2 значение _mm256_shuffle_epi8(t3.m, idxx)
1132 Записывает в result значение _mm256_xor_si256(result, result2)
1134 Возвращает vint8(result)
```

<a id="sym-2080158"></a>

## interleave_rgba8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1145 · function

```
ASTCENC_SIMD_INLINE vint8 interleave_rgba8(vint8 r,vint8 g,vint8 b,vint8 a)
```

AST · строки 1145–1148

```
1147 Возвращает r + lsl<8>(g) + lsl<16>(b) + lsl<24>(a)
```

<a id="sym-2080159"></a>

## store_lanes_masked

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1155 · function

```
ASTCENC_SIMD_INLINE void store_lanes_masked(int * base,vint8 data,vmask8 mask)
```

AST · строки 1155–1158

```
1157 Вызывает _mm256_maskstore_epi32(base, _mm256_castps_si256(mask.m), data.m)
```

<a id="sym-2080160"></a>

## print

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1163 · function

```
ASTCENC_SIMD_INLINE void print(vint8 a)
```

AST · строки 1163–1169

```
1165 Объявляет — alignas(ASTCENC_VECALIGN) int v[8];
1166 Вызывает storea(a, v)
1167 Вызывает printf("v8_i32:\n  %8d %8d %8d %8d %8d %8d %8d %8d\n", v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
```

<a id="sym-2080161"></a>

## printx

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1174 · function

```
ASTCENC_SIMD_INLINE void printx(vint8 a)
```

AST · строки 1174–1180

```
1176 Объявляет — alignas(ASTCENC_VECALIGN) int v[8];
1177 Вызывает storea(a, v)
1178 Вызывает printf("v8_i32:\n  %08x %08x %08x %08x %08x %08x %08x %08x\n", v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
```

<a id="sym-2080162"></a>

## print

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1185 · function

```
ASTCENC_SIMD_INLINE void print(vfloat8 a)
```

AST · строки 1185–1194

```
1187 Объявляет — alignas(ASTCENC_VECALIGN) float v[8];
1188 Вызывает storea(a, v)
1189 Вызывает printf("v8_f32:\n  %0.4f %0.4f %0.4f %0.4f %0.4f %0.4f %0.4f %0.4f\n", static_cast<double>(v[0]), static_cast<double>(v[1]), static_cast<double>(v[2]), static_cast<double>(v[3]), static_cast<double>(v[4]), static_cast<double>(v[5]), static_cast<double>(v[6]), static_cast<double>(v[7]))
```

<a id="sym-2080163"></a>

## print

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_avx2_8.h, строка 1199 · function

```
ASTCENC_SIMD_INLINE void print(vmask8 a)
```

AST · строки 1199–1202

```
1201 Вызывает print(select(vint8(0), vint8(1), a))
```

<a id="sym-2080164"></a>

## any

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 42 · function

```
ASTCENC_SIMD_INLINE bool any(vmask4 a)
```

AST · строки 42–45

```
44 Возвращает mask(a) != 0
```

<a id="sym-2080165"></a>

## all

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 50 · function

```
ASTCENC_SIMD_INLINE bool all(vmask4 a)
```

AST · строки 50–53

```
52 Возвращает mask(a) == 0xF
```

<a id="sym-2080166"></a>

## operator +

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 62 · function

```
ASTCENC_SIMD_INLINE vint4 operator +(vint4 a,int b)
```

AST · строки 62–65

```
64 Возвращает a + vint4(b)
```

<a id="sym-2080167"></a>

## operator +=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 70 · function

```
ASTCENC_SIMD_INLINE vint4 & operator +=(vint4 & a,const vint4 & b)
```

Границы Ctags · строки 70–74

```
72 Записывает в a значение a + b
73 Возвращает a
```

<a id="sym-2080168"></a>

## operator -

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 79 · function

```
ASTCENC_SIMD_INLINE vint4 operator -(vint4 a,int b)
```

AST · строки 79–82

```
81 Возвращает a - vint4(b)
```

<a id="sym-2080169"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 87 · function

```
ASTCENC_SIMD_INLINE vint4 operator *(vint4 a,int b)
```

AST · строки 87–90

```
89 Возвращает a * vint4(b)
```

<a id="sym-2080170"></a>

## operator |

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 95 · function

```
ASTCENC_SIMD_INLINE vint4 operator |(vint4 a,int b)
```

AST · строки 95–98

```
97 Возвращает a | vint4(b)
```

<a id="sym-2080171"></a>

## operator &

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 103 · function

```
ASTCENC_SIMD_INLINE vint4 operator &(vint4 a,int b)
```

AST · строки 103–106

```
105 Возвращает a & vint4(b)
```

<a id="sym-2080172"></a>

## operator ^

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 111 · function

```
ASTCENC_SIMD_INLINE vint4 operator ^(vint4 a,int b)
```

AST · строки 111–114

```
113 Возвращает a ^ vint4(b)
```

<a id="sym-2080173"></a>

## clamp

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 119 · function

```
ASTCENC_SIMD_INLINE vint4 clamp(int minv,int maxv,vint4 a)
```

AST · строки 119–122

```
121 Возвращает min(max(a, vint4(minv)), vint4(maxv))
```

<a id="sym-2080174"></a>

## hadd_rgb_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 127 · function

```
ASTCENC_SIMD_INLINE int hadd_rgb_s(vint4 a)
```

AST · строки 127–130

```
129 Возвращает a.lane<0>() + a.lane<1>() + a.lane<2>()
```

<a id="sym-2080175"></a>

## operator +=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 139 · function

```
ASTCENC_SIMD_INLINE vfloat4 & operator +=(vfloat4 & a,const vfloat4 & b)
```

Границы Ctags · строки 139–143

```
141 Записывает в a значение a + b
142 Возвращает a
```

<a id="sym-2080176"></a>

## operator +

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 148 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator +(vfloat4 a,float b)
```

AST · строки 148–151

```
150 Возвращает a + vfloat4(b)
```

<a id="sym-2080177"></a>

## operator -

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 156 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator -(vfloat4 a,float b)
```

AST · строки 156–159

```
158 Возвращает a - vfloat4(b)
```

<a id="sym-2080178"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 164 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator *(vfloat4 a,float b)
```

AST · строки 164–167

```
166 Возвращает a * vfloat4(b)
```

<a id="sym-2080179"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 172 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator *(float a,vfloat4 b)
```

AST · строки 172–175

```
174 Возвращает vfloat4(a) * b
```

<a id="sym-2080180"></a>

## operator /

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 180 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator /(vfloat4 a,float b)
```

AST · строки 180–183

```
182 Возвращает a / vfloat4(b)
```

<a id="sym-2080181"></a>

## operator /

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 188 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator /(float a,vfloat4 b)
```

AST · строки 188–191

```
190 Возвращает vfloat4(a) / b
```

<a id="sym-2080182"></a>

## min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 198 · function

```
ASTCENC_SIMD_INLINE vfloat4 min(vfloat4 a,float b)
```

AST · строки 198–201

```
200 Возвращает min(a, vfloat4(b))
```

<a id="sym-2080183"></a>

## max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 208 · function

```
ASTCENC_SIMD_INLINE vfloat4 max(vfloat4 a,float b)
```

AST · строки 208–211

```
210 Возвращает max(a, vfloat4(b))
```

<a id="sym-2080184"></a>

## clamp

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 219 · function

```
ASTCENC_SIMD_INLINE vfloat4 clamp(float minv,float maxv,vfloat4 a)
```

AST · строки 219–223

```
222 Возвращает min(max(a, minv), maxv)
```

<a id="sym-2080185"></a>

## clampz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 231 · function

```
ASTCENC_SIMD_INLINE vfloat4 clampz(float maxv,vfloat4 a)
```

AST · строки 231–235

```
234 Возвращает min(max(a, vfloat4::zero()), maxv)
```

<a id="sym-2080186"></a>

## clampzo

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 242 · function

```
ASTCENC_SIMD_INLINE vfloat4 clampzo(vfloat4 a)
```

AST · строки 242–246

```
245 Возвращает min(max(a, vfloat4::zero()), 1.0f)
```

<a id="sym-2080187"></a>

## hmin_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 251 · function

```
ASTCENC_SIMD_INLINE float hmin_s(vfloat4 a)
```

AST · строки 251–254

```
253 Возвращает hmin(a).lane<0>()
```

<a id="sym-2080188"></a>

## hmin_rgb_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 259 · function

```
ASTCENC_SIMD_INLINE float hmin_rgb_s(vfloat4 a)
```

AST · строки 259–263

```
261 Операция — a.set_lane<3>(a.lane<0>())
262 Возвращает hmin_s(a)
```

<a id="sym-2080189"></a>

## hmax_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 268 · function

```
ASTCENC_SIMD_INLINE float hmax_s(vfloat4 a)
```

AST · строки 268–271

```
270 Возвращает hmax(a).lane<0>()
```

<a id="sym-2080190"></a>

## haccumulate

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 276 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat4 & accum,vfloat4 a)
```

AST · строки 276–279

```
278 Записывает в accum значение accum + a
```

<a id="sym-2080191"></a>

## haccumulate

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 284 · function

```
ASTCENC_SIMD_INLINE void haccumulate(vfloat4 & accum,vfloat4 a,vmask4 m)
```

AST · строки 284–288

```
286 Записывает в a значение select(vfloat4::zero(), a, m)
287 Вызывает haccumulate(accum, a)
```

<a id="sym-2080192"></a>

## hadd_rgb_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 293 · function

```
ASTCENC_SIMD_INLINE float hadd_rgb_s(vfloat4 a)
```

AST · строки 293–296

```
295 Возвращает a.lane<0>() + a.lane<1>() + a.lane<2>()
```

<a id="sym-2080193"></a>

## dot_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 303 · function

```
ASTCENC_SIMD_INLINE float dot_s(vfloat4 a,vfloat4 b)
```

AST · строки 303–307

```
305 Объявляет — vfloat4 m = a * b;
306 Возвращает hadd_s(m)
```

<a id="sym-2080194"></a>

## dot

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 312 · function

```
ASTCENC_SIMD_INLINE vfloat4 dot(vfloat4 a,vfloat4 b)
```

AST · строки 312–316

```
314 Объявляет — vfloat4 m = a * b;
315 Возвращает vfloat4(hadd_s(m))
```

<a id="sym-2080195"></a>

## dot3_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 321 · function

```
ASTCENC_SIMD_INLINE float dot3_s(vfloat4 a,vfloat4 b)
```

AST · строки 321–325

```
323 Объявляет — vfloat4 m = a * b;
324 Возвращает hadd_rgb_s(m)
```

<a id="sym-2080196"></a>

## dot3

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 330 · function

```
ASTCENC_SIMD_INLINE vfloat4 dot3(vfloat4 a,vfloat4 b)
```

AST · строки 330–335

```
332 Объявляет — vfloat4 m = a * b;
333 Объявляет — float d3 = hadd_rgb_s(m);
334 Возвращает vfloat4(d3, d3, d3, 0.0f)
```

<a id="sym-2080197"></a>

## popcount

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 348 · function

```
int popcount(uint64_t v)
```

AST · строки 348–360

```
350 Объявляет — uint64_t mask1 = 0x5555555555555555ULL;
351 Объявляет — uint64_t mask2 = 0x3333333333333333ULL;
352 Объявляет — uint64_t mask3 = 0x0F0F0F0F0F0F0F0FULL;
353 Обновляет v операцией -= с (v >> 1) & mask1
354 Записывает в v значение (v & mask2) + ((v >> 2) & mask2)
355 Обновляет v операцией += с v >> 4
356 Обновляет v операцией &= с mask3
357 Обновляет v операцией *= с 0x0101010101010101ULL
358 Обновляет v операцией >>= с 56
359 Возвращает static_cast<int>(v)
```

<a id="sym-2080198"></a>

## bit_transfer_signed

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 370 · function

```
ASTCENC_SIMD_INLINE void bit_transfer_signed(vint4 & input0,vint4 & input1)
```

AST · строки 370–379

```
374 Записывает в input1 значение lsr<1>(input1) | (input0 & 0x80)
375 Записывает в input0 значение lsr<1>(input0) & 0x3F
377 Объявляет — vmask4 mask = (input0 & 0x20) != vint4::zero();
378 Записывает в input0 значение select(input0, input0 - 0x40, mask)
```

<a id="sym-2080199"></a>

## print

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 384 · function

```
ASTCENC_SIMD_INLINE void print(vint4 a)
```

AST · строки 384–390

```
386 Объявляет — alignas(16) int v[4];
387 Вызывает storea(a, v)
388 Вызывает printf("v4_i32:\n  %8d %8d %8d %8d\n", v[0], v[1], v[2], v[3])
```

<a id="sym-2080200"></a>

## printx

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 395 · function

```
ASTCENC_SIMD_INLINE void printx(vint4 a)
```

AST · строки 395–401

```
397 Объявляет — alignas(16) int v[4];
398 Вызывает storea(a, v)
399 Вызывает printf("v4_i32:\n  %08x %08x %08x %08x\n", v[0], v[1], v[2], v[3])
```

<a id="sym-2080201"></a>

## print

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 406 · function

```
ASTCENC_SIMD_INLINE void print(vfloat4 a)
```

AST · строки 406–413

```
408 Объявляет — alignas(16) float v[4];
409 Вызывает storea(a, v)
410 Вызывает printf("v4_f32:\n  %0.4f %0.4f %0.4f %0.4f\n", static_cast<double>(v[0]), static_cast<double>(v[1]), static_cast<double>(v[2]), static_cast<double>(v[3]))
```

<a id="sym-2080202"></a>

## print

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_common_4.h, строка 418 · function

```
ASTCENC_SIMD_INLINE void print(vmask4 a)
```

AST · строки 418–421

```
420 Вызывает print(select(vint4(0), vint4(1), a))
```

<a id="sym-2080203"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 54 · prototype

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2080204"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 62 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(const float * p)
```

AST · строки 62–65

```
64 Записывает в m значение vld1q_f32(p)
```

<a id="sym-2080205"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 72 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float a)
```

AST · строки 72–75

```
74 Записывает в m значение vdupq_n_f32(a)
```

<a id="sym-2080206"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 82 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float a,float b,float c,float d)
```

AST · строки 82–86

```
84 Объявляет — float v[4] { a, b, c, d };
85 Записывает в m значение vld1q_f32(v)
```

<a id="sym-2080207"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 91 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float32x4_t a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в m значение a
```

<a id="sym-2080208"></a>

## vfloat4::lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 99 · function

```
ASTCENC_SIMD_INLINE float vfloat4::lane() const
```

Возвращает результат vgetq_lane_f32 с аргументами m, l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает vgetq_lane_f32(m, l)
```

<a id="sym-2080209"></a>

## vfloat4::set_lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 107 · function

```
ASTCENC_SIMD_INLINE void vfloat4::set_lane(float a)
```

AST · строки 107–110

```
109 Записывает в m значение vld1q_lane_f32(&a, m, l)
```

<a id="sym-2080210"></a>

## vfloat4::zero

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 115 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::zero()
```

AST · строки 115–118

```
117 Возвращает vfloat4(vdupq_n_f32(0.0f))
```

<a id="sym-2080211"></a>

## vfloat4::load1

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 123 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::load1(const float * p)
```

AST · строки 123–126

```
125 Возвращает vfloat4(vdupq_n_f32(*p))
```

<a id="sym-2080212"></a>

## vfloat4::loada

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 131 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::loada(const float * p)
```

AST · строки 131–134

```
133 Возвращает vfloat4(vld1q_f32(p))
```

<a id="sym-2080213"></a>

## vfloat4::lane_id

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 139 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::lane_id()
```

AST · строки 139–143

```
141 Объявляет — alignas(16) float data[4] { 0.0f, 1.0f, 2.0f, 3.0f };
142 Возвращает vfloat4(vld1q_f32(data))
```

<a id="sym-2080214"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 148 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 148–151

```
150 Возвращает vfloat4(lane<l0>(), lane<l1>(), 0.0f, 0.0f)
```

<a id="sym-2080215"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 156 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 156–159

```
158 Возвращает vfloat4(lane<l0>(), lane<l1>(), lane<l2>(), 0.0f)
```

<a id="sym-2080216"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 164 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 164–167

```
166 Возвращает vfloat4(lane<l0>(), lane<l1>(), lane<l2>(), lane<l3>())
```

<a id="sym-2080217"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 187 · prototype

```
ASTCENC_SIMD_INLINE vint4::vint4()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2080218"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 195 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const int * p)
```

AST · строки 195–198

```
197 Записывает в m значение vld1q_s32(p)
```

<a id="sym-2080219"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 203 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const uint8_t * p)
```

AST · строки 203–210

```
205 Объявляет — uint32x2_t t8 {};
207 Записывает в t8 значение vld1_lane_u32(reinterpret_cast<const uint32_t*>(p), t8, 0)
208 Объявляет — uint16x4_t t16 = vget_low_u16(vmovl_u8(vreinterpret_u8_u32(t8)));
209 Записывает в m значение vreinterpretq_s32_u32(vmovl_u16(t16))
```

<a id="sym-2080220"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 217 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a)
```

AST · строки 217–220

```
219 Записывает в m значение vdupq_n_s32(a)
```

<a id="sym-2080221"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 227 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a,int b,int c,int d)
```

AST · строки 227–231

```
229 Объявляет — int v[4] { a, b, c, d };
230 Записывает в m значение vld1q_s32(v)
```

<a id="sym-2080222"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 236 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int32x4_t a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 236–239

```
238 Записывает в m значение a
```

<a id="sym-2080223"></a>

## vint4::lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 244 · function

```
ASTCENC_SIMD_INLINE int vint4::lane() const
```

Возвращает результат vgetq_lane_s32 с аргументами m, l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает vgetq_lane_s32(m, l)
```

<a id="sym-2080224"></a>

## vint4::set_lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 252 · function

```
ASTCENC_SIMD_INLINE void vint4::set_lane(int a)
```

AST · строки 252–255

```
254 Записывает в m значение vld1q_lane_s32(&a, m, l)
```

<a id="sym-2080225"></a>

## vint4::zero

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 260 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::zero()
```

Возвращает результат vint4 с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает vint4(0)
```

<a id="sym-2080226"></a>

## vint4::load1

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 268 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::load1(const int * p)
```

Возвращает результат vint4 с аргументами *p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает vint4(*p)
```

<a id="sym-2080227"></a>

## vint4::loada

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 276 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::loada(const int * p)
```

Возвращает результат vint4 с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает vint4(p)
```

<a id="sym-2080228"></a>

## vint4::lane_id

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 284 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::lane_id()
```

AST · строки 284–288

```
286 Объявляет — alignas(16) static const int data[4] { 0, 1, 2, 3 };
287 Возвращает vint4(vld1q_s32(data))
```

<a id="sym-2080229"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 308 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(uint32x4_t a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–311

```
310 Записывает в m значение a
```

<a id="sym-2080230"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 317 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(int32x4_t a)
```

AST · строки 317–320

```
319 Записывает в m значение vreinterpretq_u32_s32(a)
```

<a id="sym-2080231"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 326 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a)
```

AST · строки 326–329

```
328 Записывает в m значение vreinterpretq_u32_s32(vdupq_n_s32(a == true ? -1 : 0))
```

<a id="sym-2080232"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 336 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a,bool b,bool c,bool d)
```

AST · строки 336–347

```
338 Объявляет — int v[4] { a == true ? -1 : 0, b == true ? -1 : 0, c == true ? -1 : 0, d == true ? -1 : 0 };
345 Объявляет — int32x4_t ms = vld1q_s32(v);
346 Записывает в m значение vreinterpretq_u32_s32(ms)
```

<a id="sym-2080233"></a>

## vmask4::lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 352 · function

```
ASTCENC_SIMD_INLINE uint32_t vmask4::lane() const
```

Возвращает результат vgetq_lane_u32 с аргументами m, l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает vgetq_lane_u32(m, l)
```

<a id="sym-2080234"></a>

## operator |

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 370 · function

```
ASTCENC_SIMD_INLINE vmask4 operator |(vmask4 a,vmask4 b)
```

AST · строки 370–373

```
372 Возвращает vmask4(vorrq_u32(a.m, b.m))
```

<a id="sym-2080235"></a>

## operator &

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 378 · function

```
ASTCENC_SIMD_INLINE vmask4 operator &(vmask4 a,vmask4 b)
```

AST · строки 378–381

```
380 Возвращает vmask4(vandq_u32(a.m, b.m))
```

<a id="sym-2080236"></a>

## operator ^

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 386 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ^(vmask4 a,vmask4 b)
```

AST · строки 386–389

```
388 Возвращает vmask4(veorq_u32(a.m, b.m))
```

<a id="sym-2080237"></a>

## operator ~

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 394 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ~(vmask4 a)
```

AST · строки 394–397

```
396 Возвращает vmask4(vmvnq_u32(a.m))
```

<a id="sym-2080238"></a>

## mask

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 404 · function

```
ASTCENC_SIMD_INLINE unsigned int mask(vmask4 a)
```

AST · строки 404–411

```
406 Объявляет — static const int shifta[4] { 0, 1, 2, 3 };
407 Объявляет — static const int32x4_t shift = vld1q_s32(shifta);
409 Объявляет — uint32x4_t tmp = vshrq_n_u32(a.m, 31);
410 Возвращает vaddvq_u32(vshlq_u32(tmp, shift))
```

<a id="sym-2080239"></a>

## operator +

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 420 · function

```
ASTCENC_SIMD_INLINE vint4 operator +(vint4 a,vint4 b)
```

AST · строки 420–423

```
422 Возвращает vint4(vaddq_s32(a.m, b.m))
```

<a id="sym-2080240"></a>

## operator -

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 428 · function

```
ASTCENC_SIMD_INLINE vint4 operator -(vint4 a,vint4 b)
```

AST · строки 428–431

```
430 Возвращает vint4(vsubq_s32(a.m, b.m))
```

<a id="sym-2080241"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 436 · function

```
ASTCENC_SIMD_INLINE vint4 operator *(vint4 a,vint4 b)
```

AST · строки 436–439

```
438 Возвращает vint4(vmulq_s32(a.m, b.m))
```

<a id="sym-2080242"></a>

## operator ~

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 444 · function

```
ASTCENC_SIMD_INLINE vint4 operator ~(vint4 a)
```

AST · строки 444–447

```
446 Возвращает vint4(vmvnq_s32(a.m))
```

<a id="sym-2080243"></a>

## operator |

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 452 · function

```
ASTCENC_SIMD_INLINE vint4 operator |(vint4 a,vint4 b)
```

AST · строки 452–455

```
454 Возвращает vint4(vorrq_s32(a.m, b.m))
```

<a id="sym-2080244"></a>

## operator &

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 460 · function

```
ASTCENC_SIMD_INLINE vint4 operator &(vint4 a,vint4 b)
```

AST · строки 460–463

```
462 Возвращает vint4(vandq_s32(a.m, b.m))
```

<a id="sym-2080245"></a>

## operator ^

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 468 · function

```
ASTCENC_SIMD_INLINE vint4 operator ^(vint4 a,vint4 b)
```

AST · строки 468–471

```
470 Возвращает vint4(veorq_s32(a.m, b.m))
```

<a id="sym-2080246"></a>

## operator ==

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 476 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vint4 a,vint4 b)
```

AST · строки 476–479

```
478 Возвращает vmask4(vceqq_s32(a.m, b.m))
```

<a id="sym-2080247"></a>

## operator !=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 484 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vint4 a,vint4 b)
```

AST · строки 484–487

```
486 Возвращает ~vmask4(vceqq_s32(a.m, b.m))
```

<a id="sym-2080248"></a>

## operator <

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 492 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vint4 a,vint4 b)
```

AST · строки 492–495

```
494 Возвращает vmask4(vcltq_s32(a.m, b.m))
```

<a id="sym-2080249"></a>

## operator >

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 500 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vint4 a,vint4 b)
```

AST · строки 500–503

```
502 Возвращает vmask4(vcgtq_s32(a.m, b.m))
```

<a id="sym-2080250"></a>

## lsl

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 508 · function

```
ASTCENC_SIMD_INLINE vint4 lsl(vint4 a)
```

AST · строки 508–511

```
510 Возвращает vint4(vshlq_s32(a.m, vdupq_n_s32(s)))
```

<a id="sym-2080251"></a>

## lsr

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 516 · function

```
ASTCENC_SIMD_INLINE vint4 lsr(vint4 a)
```

AST · строки 516–521

```
518 Объявляет — uint32x4_t ua = vreinterpretq_u32_s32(a.m);
519 Записывает в ua значение vshlq_u32(ua, vdupq_n_s32(-s))
520 Возвращает vint4(vreinterpretq_s32_u32(ua))
```

<a id="sym-2080252"></a>

## asr

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 526 · function

```
ASTCENC_SIMD_INLINE vint4 asr(vint4 a)
```

AST · строки 526–529

```
528 Возвращает vint4(vshlq_s32(a.m, vdupq_n_s32(-s)))
```

<a id="sym-2080253"></a>

## min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 534 · function

```
ASTCENC_SIMD_INLINE vint4 min(vint4 a,vint4 b)
```

AST · строки 534–537

```
536 Возвращает vint4(vminq_s32(a.m, b.m))
```

<a id="sym-2080254"></a>

## max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 542 · function

```
ASTCENC_SIMD_INLINE vint4 max(vint4 a,vint4 b)
```

AST · строки 542–545

```
544 Возвращает vint4(vmaxq_s32(a.m, b.m))
```

<a id="sym-2080255"></a>

## hmin

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 550 · function

```
ASTCENC_SIMD_INLINE vint4 hmin(vint4 a)
```

AST · строки 550–553

```
552 Возвращает vint4(vminvq_s32(a.m))
```

<a id="sym-2080256"></a>

## hmax

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 558 · function

```
ASTCENC_SIMD_INLINE vint4 hmax(vint4 a)
```

AST · строки 558–561

```
560 Возвращает vint4(vmaxvq_s32(a.m))
```

<a id="sym-2080257"></a>

## hadd_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 566 · function

```
ASTCENC_SIMD_INLINE int hadd_s(vint4 a)
```

AST · строки 566–570

```
568 Объявляет — int32x2_t t = vadd_s32(vget_high_s32(a.m), vget_low_s32(a.m));
569 Возвращает vget_lane_s32(vpadd_s32(t, t), 0)
```

<a id="sym-2080258"></a>

## storea

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 575 · function

```
ASTCENC_SIMD_INLINE void storea(vint4 a,int * p)
```

Передаёт управление vst1q_s32 с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 575–578

```
577 Вызывает vst1q_s32(p, a.m)
```

<a id="sym-2080259"></a>

## store

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 583 · function

```
ASTCENC_SIMD_INLINE void store(vint4 a,int * p)
```

Передаёт управление vst1q_s32 с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 583–586

```
585 Вызывает vst1q_s32(p, a.m)
```

<a id="sym-2080260"></a>

## store_nbytes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 591 · function

```
ASTCENC_SIMD_INLINE void store_nbytes(vint4 a,uint8_t * p)
```

AST · строки 591–594

```
593 Вызывает vst1q_lane_s32(reinterpret_cast<int32_t*>(p), a.m, 0)
```

<a id="sym-2080261"></a>

## gatheri

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 599 · function

```
ASTCENC_SIMD_INLINE vint4 gatheri(const int * base,vint4 indices)
```

AST · строки 599–609

```
601 Объявляет — alignas(16) int idx[4];
602 Вызывает storea(indices, idx)
603 Объявляет — alignas(16) int vals[4];
604 Записывает в vals[0] значение base[idx[0]]
605 Записывает в vals[1] значение base[idx[1]]
606 Записывает в vals[2] значение base[idx[2]]
607 Записывает в vals[3] значение base[idx[3]]
608 Возвращает vint4(vals)
```

<a id="sym-2080262"></a>

## pack_low_bytes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 614 · function

```
ASTCENC_SIMD_INLINE vint4 pack_low_bytes(vint4 a)
```

AST · строки 614–622

```
616 Объявляет — alignas(16) uint8_t shuf[16] { 0, 4, 8, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 };
619 Объявляет — uint8x16_t idx = vld1q_u8(shuf);
620 Объявляет — int8x16_t av = vreinterpretq_s8_s32(a.m);
621 Возвращает vint4(vreinterpretq_s32_s8(vqtbl1q_s8(av, idx)))
```

<a id="sym-2080263"></a>

## select

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 627 · function

```
ASTCENC_SIMD_INLINE vint4 select(vint4 a,vint4 b,vmask4 cond)
```

AST · строки 627–630

```
629 Возвращает vint4(vbslq_s32(cond.m, b.m, a.m))
```

<a id="sym-2080264"></a>

## operator +

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 639 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator +(vfloat4 a,vfloat4 b)
```

AST · строки 639–642

```
641 Возвращает vfloat4(vaddq_f32(a.m, b.m))
```

<a id="sym-2080265"></a>

## operator -

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 647 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator -(vfloat4 a,vfloat4 b)
```

AST · строки 647–650

```
649 Возвращает vfloat4(vsubq_f32(a.m, b.m))
```

<a id="sym-2080266"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 655 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator *(vfloat4 a,vfloat4 b)
```

AST · строки 655–658

```
657 Возвращает vfloat4(vmulq_f32(a.m, b.m))
```

<a id="sym-2080267"></a>

## operator /

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 663 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator /(vfloat4 a,vfloat4 b)
```

AST · строки 663–666

```
665 Возвращает vfloat4(vdivq_f32(a.m, b.m))
```

<a id="sym-2080268"></a>

## operator ==

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 671 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vfloat4 a,vfloat4 b)
```

AST · строки 671–674

```
673 Возвращает vmask4(vceqq_f32(a.m, b.m))
```

<a id="sym-2080269"></a>

## operator !=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 679 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vfloat4 a,vfloat4 b)
```

AST · строки 679–682

```
681 Возвращает vmask4(vmvnq_u32(vceqq_f32(a.m, b.m)))
```

<a id="sym-2080270"></a>

## operator <

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 687 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vfloat4 a,vfloat4 b)
```

AST · строки 687–690

```
689 Возвращает vmask4(vcltq_f32(a.m, b.m))
```

<a id="sym-2080271"></a>

## operator >

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 695 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vfloat4 a,vfloat4 b)
```

AST · строки 695–698

```
697 Возвращает vmask4(vcgtq_f32(a.m, b.m))
```

<a id="sym-2080272"></a>

## operator <=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 703 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <=(vfloat4 a,vfloat4 b)
```

AST · строки 703–706

```
705 Возвращает vmask4(vcleq_f32(a.m, b.m))
```

<a id="sym-2080273"></a>

## operator >=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 711 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >=(vfloat4 a,vfloat4 b)
```

AST · строки 711–714

```
713 Возвращает vmask4(vcgeq_f32(a.m, b.m))
```

<a id="sym-2080274"></a>

## min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 721 · function

```
ASTCENC_SIMD_INLINE vfloat4 min(vfloat4 a,vfloat4 b)
```

AST · строки 721–725

```
724 Возвращает vfloat4(vminnmq_f32(a.m, b.m))
```

<a id="sym-2080275"></a>

## max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 732 · function

```
ASTCENC_SIMD_INLINE vfloat4 max(vfloat4 a,vfloat4 b)
```

AST · строки 732–736

```
735 Возвращает vfloat4(vmaxnmq_f32(a.m, b.m))
```

<a id="sym-2080276"></a>

## abs

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 741 · function

```
ASTCENC_SIMD_INLINE vfloat4 abs(vfloat4 a)
```

AST · строки 741–746

```
743 Объявляет — float32x4_t zero = vdupq_n_f32(0.0f);
744 Объявляет — float32x4_t inv = vsubq_f32(zero, a.m);
745 Возвращает vfloat4(vmaxq_f32(a.m, inv))
```

<a id="sym-2080277"></a>

## round

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 751 · function

```
ASTCENC_SIMD_INLINE vfloat4 round(vfloat4 a)
```

AST · строки 751–754

```
753 Возвращает vfloat4(vrndnq_f32(a.m))
```

<a id="sym-2080278"></a>

## hmin

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 759 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmin(vfloat4 a)
```

AST · строки 759–762

```
761 Возвращает vfloat4(vminvq_f32(a.m))
```

<a id="sym-2080279"></a>

## hmax

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 767 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmax(vfloat4 a)
```

AST · строки 767–770

```
769 Возвращает vfloat4(vmaxvq_f32(a.m))
```

<a id="sym-2080280"></a>

## hadd_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 775 · function

```
ASTCENC_SIMD_INLINE float hadd_s(vfloat4 a)
```

AST · строки 775–781

```
779 Объявляет — float32x2_t t = vadd_f32(vget_high_f32(a.m), vget_low_f32(a.m));
780 Возвращает vget_lane_f32(vpadd_f32(t, t), 0)
```

<a id="sym-2080281"></a>

## sqrt

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 786 · function

```
ASTCENC_SIMD_INLINE vfloat4 sqrt(vfloat4 a)
```

AST · строки 786–789

```
788 Возвращает vfloat4(vsqrtq_f32(a.m))
```

<a id="sym-2080282"></a>

## select

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 794 · function

```
ASTCENC_SIMD_INLINE vfloat4 select(vfloat4 a,vfloat4 b,vmask4 cond)
```

AST · строки 794–797

```
796 Возвращает vfloat4(vbslq_f32(cond.m, b.m, a.m))
```

<a id="sym-2080283"></a>

## select_msb

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 802 · function

```
ASTCENC_SIMD_INLINE vfloat4 select_msb(vfloat4 a,vfloat4 b,vmask4 cond)
```

AST · строки 802–807

```
804 Объявляет — static const uint32x4_t msb = vdupq_n_u32(0x80000000u);
805 Объявляет — uint32x4_t mask = vcgeq_u32(cond.m, msb);
806 Возвращает vfloat4(vbslq_f32(mask, b.m, a.m))
```

<a id="sym-2080284"></a>

## gatherf

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 812 · function

```
ASTCENC_SIMD_INLINE vfloat4 gatherf(const float * base,vint4 indices)
```

AST · строки 812–822

```
814 Объявляет — alignas(16) int idx[4];
815 Вызывает storea(indices, idx)
816 Объявляет — alignas(16) float vals[4];
817 Записывает в vals[0] значение base[idx[0]]
818 Записывает в vals[1] значение base[idx[1]]
819 Записывает в vals[2] значение base[idx[2]]
820 Записывает в vals[3] значение base[idx[3]]
821 Возвращает vfloat4(vals)
```

<a id="sym-2080285"></a>

## store

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 827 · function

```
ASTCENC_SIMD_INLINE void store(vfloat4 a,float * p)
```

Передаёт управление vst1q_f32 с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 827–830

```
829 Вызывает vst1q_f32(p, a.m)
```

<a id="sym-2080286"></a>

## storea

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 835 · function

```
ASTCENC_SIMD_INLINE void storea(vfloat4 a,float * p)
```

Передаёт управление vst1q_f32 с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 835–838

```
837 Вызывает vst1q_f32(p, a.m)
```

<a id="sym-2080287"></a>

## float_to_int

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 843 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int(vfloat4 a)
```

AST · строки 843–846

```
845 Возвращает vint4(vcvtq_s32_f32(a.m))
```

<a id="sym-2080288"></a>

## float_to_int_rtn

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 851 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int_rtn(vfloat4 a)
```

AST · строки 851–855

```
853 Записывает в a значение round(a)
854 Возвращает vint4(vcvtq_s32_f32(a.m))
```

<a id="sym-2080289"></a>

## int_to_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 860 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_to_float(vint4 a)
```

AST · строки 860–863

```
862 Возвращает vfloat4(vcvtq_f32_s32(a.m))
```

<a id="sym-2080290"></a>

## float_to_float16

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 868 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_float16(vfloat4 a)
```

AST · строки 868–877

```
871 Объявляет — float16x4_t f16 = vcvt_f16_f32(a.m);
874 Объявляет — uint16x4_t u16 = vreinterpret_u16_f16(f16);
875 Объявляет — uint32x4_t u32 = vmovl_u16(u16);
876 Возвращает vint4(vreinterpretq_s32_u32(u32))
```

<a id="sym-2080291"></a>

## float_to_float16

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 882 · function

```
uint16_t float_to_float16(float a)
```

AST · строки 882–886

```
884 Объявляет — vfloat4 av(a);
885 Возвращает static_cast<uint16_t>(float_to_float16(av).lane<0>())
```

<a id="sym-2080292"></a>

## float16_to_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 891 · function

```
ASTCENC_SIMD_INLINE vfloat4 float16_to_float(vint4 a)
```

AST · строки 891–900

```
894 Объявляет — uint32x4_t u32 = vreinterpretq_u32_s32(a.m);
895 Объявляет — uint16x4_t u16 = vmovn_u32(u32);
896 Объявляет — float16x4_t f16 = vreinterpret_f16_u16(u16);
899 Возвращает vfloat4(vcvt_f32_f16(f16))
```

<a id="sym-2080293"></a>

## float16_to_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 905 · function

```
ASTCENC_SIMD_INLINE float float16_to_float(uint16_t a)
```

AST · строки 905–909

```
907 Объявляет — vint4 av(a);
908 Возвращает float16_to_float(av).lane<0>()
```

<a id="sym-2080294"></a>

## float_as_int

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 918 · function

```
ASTCENC_SIMD_INLINE vint4 float_as_int(vfloat4 a)
```

AST · строки 918–921

```
920 Возвращает vint4(vreinterpretq_s32_f32(a.m))
```

<a id="sym-2080295"></a>

## int_as_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 930 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_as_float(vint4 v)
```

AST · строки 930–933

```
932 Возвращает vfloat4(vreinterpretq_f32_s32(v.m))
```

<a id="sym-2080296"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 938 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint4 & t0p)
```

Выполняет присваивание t0p из t0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 938–941

```
940 Записывает в t0p значение t0
```

<a id="sym-2080297"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 947 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint4 t1,vint4 & t0p,vint4 & t1p)
```

AST · строки 947–951

```
949 Записывает в t0p значение t0
950 Записывает в t1p значение t1
```

<a id="sym-2080298"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 956 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint4 t1,vint4 t2,vint4 t3,vint4 & t0p,vint4 & t1p,vint4 & t2p,vint4 & t3p)
```

AST · строки 956–964

```
960 Записывает в t0p значение t0
961 Записывает в t1p значение t1
962 Записывает в t2p значение t2
963 Записывает в t3p значение t3
```

<a id="sym-2080299"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 969 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_8bt_32bi(vint4 t0,vint4 idx)
```

AST · строки 969–980

```
971 Объявляет — int8x16_t table { vreinterpretq_s8_s32(t0.m) };
976 Объявляет — int32x4_t idx_masked = vorrq_s32(idx.m, vdupq_n_s32(0xFFFFFF00));
977 Объявляет — uint8x16_t idx_bytes = vreinterpretq_u8_s32(idx_masked);
979 Возвращает vint4(vreinterpretq_s32_s8(vqtbl1q_s8(table, idx_bytes)))
```

<a id="sym-2080300"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 985 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_8bt_32bi(vint4 t0,vint4 t1,vint4 idx)
```

AST · строки 985–997

```
987 Объявляет — int8x16x2_t table { vreinterpretq_s8_s32(t0.m), vreinterpretq_s8_s32(t1.m) };
993 Объявляет — int32x4_t idx_masked = vorrq_s32(idx.m, vdupq_n_s32(0xFFFFFF00));
994 Объявляет — uint8x16_t idx_bytes = vreinterpretq_u8_s32(idx_masked);
996 Возвращает vint4(vreinterpretq_s32_s8(vqtbl2q_s8(table, idx_bytes)))
```

<a id="sym-2080301"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 1002 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_8bt_32bi(vint4 t0,vint4 t1,vint4 t2,vint4 t3,vint4 idx)
```

AST · строки 1002–1016

```
1004 Объявляет — int8x16x4_t table { vreinterpretq_s8_s32(t0.m), vreinterpretq_s8_s32(t1.m), vreinterpretq_s8_s32(t2.m), vreinterpretq_s8_s32(t3.m) };
1012 Объявляет — int32x4_t idx_masked = vorrq_s32(idx.m, vdupq_n_s32(0xFFFFFF00));
1013 Объявляет — uint8x16_t idx_bytes = vreinterpretq_u8_s32(idx_masked);
1015 Возвращает vint4(vreinterpretq_s32_s8(vqtbl4q_s8(table, idx_bytes)))
```

<a id="sym-2080302"></a>

## interleave_rgba8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 1026 · function

```
ASTCENC_SIMD_INLINE vint4 interleave_rgba8(vint4 r,vint4 g,vint4 b,vint4 a)
```

AST · строки 1026–1029

```
1028 Возвращает r + lsl<8>(g) + lsl<16>(b) + lsl<24>(a)
```

<a id="sym-2080303"></a>

## store_lanes_masked

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 1036 · function

```
ASTCENC_SIMD_INLINE void store_lanes_masked(int * base,vint4 data,vmask4 mask)
```

AST · строки 1036–1057

```
1038 Если (mask.lane<3>())
1040   Вызывает store(data, base)
1042 Иначе
1042   Если (mask.lane<2>())
1044     Записывает в base[0] значение data.lane<0>()
1045     Записывает в base[1] значение data.lane<1>()
1046     Записывает в base[2] значение data.lane<2>()
1048   Иначе
1048     Если (mask.lane<1>())
1050       Записывает в base[0] значение data.lane<0>()
1051       Записывает в base[1] значение data.lane<1>()
1053     Иначе
1053       Если (mask.lane<0>())
1055         Записывает в base[0] значение data.lane<0>()
```

<a id="sym-2080304"></a>

## popcount

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_neon_4.h, строка 1068 · function

```
ASTCENC_SIMD_INLINE int popcount(uint64_t v)
```

AST · строки 1068–1071

```
1070 Возвращает static_cast<int>(vaddlv_u8(vcnt_u8(vcreate_u8(v))))
```

<a id="sym-2080305"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 60 · prototype

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2080306"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 68 · function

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

<a id="sym-2080307"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 81 · function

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

<a id="sym-2080308"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 94 · function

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

<a id="sym-2080309"></a>

## vfloat4::lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 105 · function

```
ASTCENC_SIMD_INLINE float vfloat4::lane() const
```

Возвращает результат индексирования m значением l. Проверка допустимости индекса внутри оператора [] зависит от типа m.

AST · строки 105–108

```
107 Возвращает m[l]
```

<a id="sym-2080310"></a>

## vfloat4::set_lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 113 · function

```
ASTCENC_SIMD_INLINE void vfloat4::set_lane(float a)
```

AST · строки 113–116

```
115 Записывает в m[l] значение a
```

<a id="sym-2080311"></a>

## vfloat4::zero

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 121 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::zero()
```

Возвращает результат vfloat4 с аргументами 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает vfloat4(0.0f)
```

<a id="sym-2080312"></a>

## vfloat4::load1

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 129 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::load1(const float * p)
```

Возвращает результат vfloat4 с аргументами *p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает vfloat4(*p)
```

<a id="sym-2080313"></a>

## vfloat4::loada

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 137 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::loada(const float * p)
```

Возвращает результат vfloat4 с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает vfloat4(p)
```

<a id="sym-2080314"></a>

## vfloat4::lane_id

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 145 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::lane_id()
```

Возвращает результат vfloat4 с аргументами 0.0f, 1.0f, 2.0f, 3.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает vfloat4(0.0f, 1.0f, 2.0f, 3.0f)
```

<a id="sym-2080315"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 153 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 153–156

```
155 Возвращает vfloat4(lane<l0>(), lane<l1>(), 0.0f, 0.0f)
```

<a id="sym-2080316"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 161 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 161–164

```
163 Возвращает vfloat4(lane<l0>(), lane<l1>(), lane<l2>(), 0.0f)
```

<a id="sym-2080317"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 169 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 169–172

```
171 Возвращает vfloat4(lane<l0>(), lane<l1>(), lane<l2>(), lane<l3>())
```

<a id="sym-2080318"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 192 · prototype

```
ASTCENC_SIMD_INLINE vint4::vint4()
```

Явное объявление · строки 192–192

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2080319"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 200 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const int * p)
```

AST · строки 200–206

```
202 Записывает в m[0] значение p[0]
203 Записывает в m[1] значение p[1]
204 Записывает в m[2] значение p[2]
205 Записывает в m[3] значение p[3]
```

<a id="sym-2080320"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 211 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const uint8_t * p)
```

AST · строки 211–217

```
213 Записывает в m[0] значение p[0]
214 Записывает в m[1] значение p[1]
215 Записывает в m[2] значение p[2]
216 Записывает в m[3] значение p[3]
```

<a id="sym-2080321"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 224 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a,int b,int c,int d)
```

AST · строки 224–230

```
226 Записывает в m[0] значение a
227 Записывает в m[1] значение b
228 Записывает в m[2] значение c
229 Записывает в m[3] значение d
```

<a id="sym-2080322"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 238 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a)
```

AST · строки 238–244

```
240 Записывает в m[0] значение a
241 Записывает в m[1] значение a
242 Записывает в m[2] значение a
243 Записывает в m[3] значение a
```

<a id="sym-2080323"></a>

## vint4::lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 249 · function

```
ASTCENC_SIMD_INLINE int vint4::lane() const
```

Возвращает результат индексирования m значением l. Проверка допустимости индекса внутри оператора [] зависит от типа m.

AST · строки 249–252

```
251 Возвращает m[l]
```

<a id="sym-2080324"></a>

## vint4::set_lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 257 · function

```
ASTCENC_SIMD_INLINE void vint4::set_lane(int a)
```

AST · строки 257–260

```
259 Записывает в m[l] значение a
```

<a id="sym-2080325"></a>

## vint4::zero

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 265 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::zero()
```

Возвращает результат vint4 с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает vint4(0)
```

<a id="sym-2080326"></a>

## vint4::load1

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 273 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::load1(const int * p)
```

Возвращает результат vint4 с аргументами *p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает vint4(*p)
```

<a id="sym-2080327"></a>

## vint4::loada

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 281 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::loada(const int * p)
```

Возвращает результат vint4 с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает vint4(p)
```

<a id="sym-2080328"></a>

## vint4::lane_id

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 289 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::lane_id()
```

Возвращает результат vint4 с аргументами 0, 1, 2, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает vint4(0, 1, 2, 3)
```

<a id="sym-2080329"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 312 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(int * p)
```

AST · строки 312–318

```
314 Записывает в m[0] значение p[0]
315 Записывает в m[1] значение p[1]
316 Записывает в m[2] значение p[2]
317 Записывает в m[3] значение p[3]
```

<a id="sym-2080330"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 323 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a)
```

AST · строки 323–329

```
325 Записывает в m[0] значение a == false ? 0 : -1
326 Записывает в m[1] значение a == false ? 0 : -1
327 Записывает в m[2] значение a == false ? 0 : -1
328 Записывает в m[3] значение a == false ? 0 : -1
```

<a id="sym-2080331"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 336 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a,bool b,bool c,bool d)
```

AST · строки 336–342

```
338 Записывает в m[0] значение a == false ? 0 : -1
339 Записывает в m[1] значение b == false ? 0 : -1
340 Записывает в m[2] значение c == false ? 0 : -1
341 Записывает в m[3] значение d == false ? 0 : -1
```

<a id="sym-2080332"></a>

## operator |

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 358 · function

```
ASTCENC_SIMD_INLINE vmask4 operator |(vmask4 a,vmask4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] | b.m[0], a.m[1] | b.m[1], a.m[2] | b.m[2], a.m[3] | b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–364

```
360 Возвращает vmask4(a.m[0] | b.m[0], a.m[1] | b.m[1], a.m[2] | b.m[2], a.m[3] | b.m[3])
```

<a id="sym-2080333"></a>

## operator &

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 369 · function

```
ASTCENC_SIMD_INLINE vmask4 operator &(vmask4 a,vmask4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] & b.m[0], a.m[1] & b.m[1], a.m[2] & b.m[2], a.m[3] & b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–375

```
371 Возвращает vmask4(a.m[0] & b.m[0], a.m[1] & b.m[1], a.m[2] & b.m[2], a.m[3] & b.m[3])
```

<a id="sym-2080334"></a>

## operator ^

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 380 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ^(vmask4 a,vmask4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] ^ b.m[0], a.m[1] ^ b.m[1], a.m[2] ^ b.m[2], a.m[3] ^ b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–386

```
382 Возвращает vmask4(a.m[0] ^ b.m[0], a.m[1] ^ b.m[1], a.m[2] ^ b.m[2], a.m[3] ^ b.m[3])
```

<a id="sym-2080335"></a>

## operator ~

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 391 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ~(vmask4 a)
```

Возвращает результат vmask4 с аргументами ~a.m[0], ~a.m[1], ~a.m[2], ~a.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–397

```
393 Возвращает vmask4(~a.m[0], ~a.m[1], ~a.m[2], ~a.m[3])
```

<a id="sym-2080336"></a>

## mask

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 404 · function

```
ASTCENC_SIMD_INLINE unsigned int mask(vmask4 a)
```

AST · строки 404–410

```
406 Возвращает ((a.m[0] >> 31) & 0x1) | ((a.m[1] >> 30) & 0x2) | ((a.m[2] >> 29) & 0x4) | ((a.m[3] >> 28) & 0x8)
```

<a id="sym-2080337"></a>

## operator +

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 419 · function

```
ASTCENC_SIMD_INLINE vint4 operator +(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] + b.m[0], a.m[1] + b.m[1], a.m[2] + b.m[2], a.m[3] + b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–425

```
421 Возвращает vint4(a.m[0] + b.m[0], a.m[1] + b.m[1], a.m[2] + b.m[2], a.m[3] + b.m[3])
```

<a id="sym-2080338"></a>

## operator -

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 430 · function

```
ASTCENC_SIMD_INLINE vint4 operator -(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] - b.m[0], a.m[1] - b.m[1], a.m[2] - b.m[2], a.m[3] - b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–436

```
432 Возвращает vint4(a.m[0] - b.m[0], a.m[1] - b.m[1], a.m[2] - b.m[2], a.m[3] - b.m[3])
```

<a id="sym-2080339"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 441 · function

```
ASTCENC_SIMD_INLINE vint4 operator *(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] * b.m[0], a.m[1] * b.m[1], a.m[2] * b.m[2], a.m[3] * b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–447

```
443 Возвращает vint4(a.m[0] * b.m[0], a.m[1] * b.m[1], a.m[2] * b.m[2], a.m[3] * b.m[3])
```

<a id="sym-2080340"></a>

## operator ~

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 452 · function

```
ASTCENC_SIMD_INLINE vint4 operator ~(vint4 a)
```

Возвращает результат vint4 с аргументами ~a.m[0], ~a.m[1], ~a.m[2], ~a.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–458

```
454 Возвращает vint4(~a.m[0], ~a.m[1], ~a.m[2], ~a.m[3])
```

<a id="sym-2080341"></a>

## operator |

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 463 · function

```
ASTCENC_SIMD_INLINE vint4 operator |(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] | b.m[0], a.m[1] | b.m[1], a.m[2] | b.m[2], a.m[3] | b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–469

```
465 Возвращает vint4(a.m[0] | b.m[0], a.m[1] | b.m[1], a.m[2] | b.m[2], a.m[3] | b.m[3])
```

<a id="sym-2080342"></a>

## operator &

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 474 · function

```
ASTCENC_SIMD_INLINE vint4 operator &(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] & b.m[0], a.m[1] & b.m[1], a.m[2] & b.m[2], a.m[3] & b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–480

```
476 Возвращает vint4(a.m[0] & b.m[0], a.m[1] & b.m[1], a.m[2] & b.m[2], a.m[3] & b.m[3])
```

<a id="sym-2080343"></a>

## operator ^

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 485 · function

```
ASTCENC_SIMD_INLINE vint4 operator ^(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] ^ b.m[0], a.m[1] ^ b.m[1], a.m[2] ^ b.m[2], a.m[3] ^ b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–491

```
487 Возвращает vint4(a.m[0] ^ b.m[0], a.m[1] ^ b.m[1], a.m[2] ^ b.m[2], a.m[3] ^ b.m[3])
```

<a id="sym-2080344"></a>

## operator ==

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 496 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vint4 a,vint4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] == b.m[0], a.m[1] == b.m[1], a.m[2] == b.m[2], a.m[3] == b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–502

```
498 Возвращает vmask4(a.m[0] == b.m[0], a.m[1] == b.m[1], a.m[2] == b.m[2], a.m[3] == b.m[3])
```

<a id="sym-2080345"></a>

## operator !=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 507 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vint4 a,vint4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] != b.m[0], a.m[1] != b.m[1], a.m[2] != b.m[2], a.m[3] != b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–513

```
509 Возвращает vmask4(a.m[0] != b.m[0], a.m[1] != b.m[1], a.m[2] != b.m[2], a.m[3] != b.m[3])
```

<a id="sym-2080346"></a>

## operator <

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 518 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vint4 a,vint4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] < b.m[0], a.m[1] < b.m[1], a.m[2] < b.m[2], a.m[3] < b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–524

```
520 Возвращает vmask4(a.m[0] < b.m[0], a.m[1] < b.m[1], a.m[2] < b.m[2], a.m[3] < b.m[3])
```

<a id="sym-2080347"></a>

## operator >

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 529 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vint4 a,vint4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] > b.m[0], a.m[1] > b.m[1], a.m[2] > b.m[2], a.m[3] > b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–535

```
531 Возвращает vmask4(a.m[0] > b.m[0], a.m[1] > b.m[1], a.m[2] > b.m[2], a.m[3] > b.m[3])
```

<a id="sym-2080348"></a>

## lsl

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 540 · function

```
ASTCENC_SIMD_INLINE vint4 lsl(vint4 a)
```

Возвращает результат vint4 с аргументами a.m[0] << s, a.m[1] << s, a.m[2] << s, a.m[3] << s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–546

```
542 Возвращает vint4(a.m[0] << s, a.m[1] << s, a.m[2] << s, a.m[3] << s)
```

<a id="sym-2080349"></a>

## lsr

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 551 · function

```
ASTCENC_SIMD_INLINE vint4 lsr(vint4 a)
```

AST · строки 551–562

```
553 Объявляет — unsigned int as0 = static_cast<unsigned int>(a.m[0]) >> s;
554 Объявляет — unsigned int as1 = static_cast<unsigned int>(a.m[1]) >> s;
555 Объявляет — unsigned int as2 = static_cast<unsigned int>(a.m[2]) >> s;
556 Объявляет — unsigned int as3 = static_cast<unsigned int>(a.m[3]) >> s;
558 Возвращает vint4(static_cast<int>(as0), static_cast<int>(as1), static_cast<int>(as2), static_cast<int>(as3))
```

<a id="sym-2080350"></a>

## asr

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 567 · function

```
ASTCENC_SIMD_INLINE vint4 asr(vint4 a)
```

Возвращает результат vint4 с аргументами a.m[0] >> s, a.m[1] >> s, a.m[2] >> s, a.m[3] >> s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–573

```
569 Возвращает vint4(a.m[0] >> s, a.m[1] >> s, a.m[2] >> s, a.m[3] >> s)
```

<a id="sym-2080351"></a>

## min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 578 · function

```
ASTCENC_SIMD_INLINE vint4 min(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] < b.m[0] ? a.m[0] : b.m[0], a.m[1] < b.m[1] ? a.m[1] : b.m[1], a.m[2] < b.m[2] ? a.m[2] : b.m[2], a.m[3] < b.m[3] ? a.m[3] : b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–584

```
580 Возвращает vint4(a.m[0] < b.m[0] ? a.m[0] : b.m[0], a.m[1] < b.m[1] ? a.m[1] : b.m[1], a.m[2] < b.m[2] ? a.m[2] : b.m[2], a.m[3] < b.m[3] ? a.m[3] : b.m[3])
```

<a id="sym-2080352"></a>

## max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 589 · function

```
ASTCENC_SIMD_INLINE vint4 max(vint4 a,vint4 b)
```

Возвращает результат vint4 с аргументами a.m[0] > b.m[0] ? a.m[0] : b.m[0], a.m[1] > b.m[1] ? a.m[1] : b.m[1], a.m[2] > b.m[2] ? a.m[2] : b.m[2], a.m[3] > b.m[3] ? a.m[3] : b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–595

```
591 Возвращает vint4(a.m[0] > b.m[0] ? a.m[0] : b.m[0], a.m[1] > b.m[1] ? a.m[1] : b.m[1], a.m[2] > b.m[2] ? a.m[2] : b.m[2], a.m[3] > b.m[3] ? a.m[3] : b.m[3])
```

<a id="sym-2080353"></a>

## hmin

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 600 · function

```
ASTCENC_SIMD_INLINE vint4 hmin(vint4 a)
```

AST · строки 600–605

```
602 Объявляет — int b = std::min(a.m[0], a.m[1]);
603 Объявляет — int c = std::min(a.m[2], a.m[3]);
604 Возвращает vint4(std::min(b, c))
```

<a id="sym-2080354"></a>

## hmax

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 610 · function

```
ASTCENC_SIMD_INLINE vint4 hmax(vint4 a)
```

AST · строки 610–615

```
612 Объявляет — int b = std::max(a.m[0], a.m[1]);
613 Объявляет — int c = std::max(a.m[2], a.m[3]);
614 Возвращает vint4(std::max(b, c))
```

<a id="sym-2080355"></a>

## hadd_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 620 · function

```
ASTCENC_SIMD_INLINE int hadd_s(vint4 a)
```

AST · строки 620–623

```
622 Возвращает a.m[0] + a.m[1] + a.m[2] + a.m[3]
```

<a id="sym-2080356"></a>

## storea

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 628 · function

```
ASTCENC_SIMD_INLINE void storea(vint4 a,int * p)
```

AST · строки 628–634

```
630 Записывает в p[0] значение a.m[0]
631 Записывает в p[1] значение a.m[1]
632 Записывает в p[2] значение a.m[2]
633 Записывает в p[3] значение a.m[3]
```

<a id="sym-2080357"></a>

## store

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 639 · function

```
ASTCENC_SIMD_INLINE void store(vint4 a,int * p)
```

AST · строки 639–645

```
641 Записывает в p[0] значение a.m[0]
642 Записывает в p[1] значение a.m[1]
643 Записывает в p[2] значение a.m[2]
644 Записывает в p[3] значение a.m[3]
```

<a id="sym-2080358"></a>

## store_nbytes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 650 · function

```
ASTCENC_SIMD_INLINE void store_nbytes(vint4 a,uint8_t * p)
```

AST · строки 650–654

```
652 Объявляет — int* pi = reinterpret_cast<int*>(p);
653 Записывает в *pi значение a.m[0]
```

<a id="sym-2080359"></a>

## gatheri

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 659 · function

```
ASTCENC_SIMD_INLINE vint4 gatheri(const int * base,vint4 indices)
```

Возвращает результат vint4 с аргументами base[indices.m[0]], base[indices.m[1]], base[indices.m[2]], base[indices.m[3]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–665

```
661 Возвращает vint4(base[indices.m[0]], base[indices.m[1]], base[indices.m[2]], base[indices.m[3]])
```

<a id="sym-2080360"></a>

## pack_low_bytes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 670 · function

```
ASTCENC_SIMD_INLINE vint4 pack_low_bytes(vint4 a)
```

AST · строки 670–679

```
672 Объявляет — int b0 = a.m[0] & 0xFF;
673 Объявляет — int b1 = a.m[1] & 0xFF;
674 Объявляет — int b2 = a.m[2] & 0xFF;
675 Объявляет — int b3 = a.m[3] & 0xFF;
677 Объявляет — int b = b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
678 Возвращает vint4(b, 0, 0, 0)
```

<a id="sym-2080361"></a>

## select

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 684 · function

```
ASTCENC_SIMD_INLINE vint4 select(vint4 a,vint4 b,vmask4 cond)
```

AST · строки 684–690

```
686 Возвращает vint4((cond.m[0] & static_cast<int>(0x80000000)) ? b.m[0] : a.m[0], (cond.m[1] & static_cast<int>(0x80000000)) ? b.m[1] : a.m[1], (cond.m[2] & static_cast<int>(0x80000000)) ? b.m[2] : a.m[2], (cond.m[3] & static_cast<int>(0x80000000)) ? b.m[3] : a.m[3])
```

<a id="sym-2080362"></a>

## operator +

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 699 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator +(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] + b.m[0], a.m[1] + b.m[1], a.m[2] + b.m[2], a.m[3] + b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–705

```
701 Возвращает vfloat4(a.m[0] + b.m[0], a.m[1] + b.m[1], a.m[2] + b.m[2], a.m[3] + b.m[3])
```

<a id="sym-2080363"></a>

## operator -

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 710 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator -(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] - b.m[0], a.m[1] - b.m[1], a.m[2] - b.m[2], a.m[3] - b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–716

```
712 Возвращает vfloat4(a.m[0] - b.m[0], a.m[1] - b.m[1], a.m[2] - b.m[2], a.m[3] - b.m[3])
```

<a id="sym-2080364"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 721 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator *(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] * b.m[0], a.m[1] * b.m[1], a.m[2] * b.m[2], a.m[3] * b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–727

```
723 Возвращает vfloat4(a.m[0] * b.m[0], a.m[1] * b.m[1], a.m[2] * b.m[2], a.m[3] * b.m[3])
```

<a id="sym-2080365"></a>

## operator /

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 732 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator /(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] / b.m[0], a.m[1] / b.m[1], a.m[2] / b.m[2], a.m[3] / b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–738

```
734 Возвращает vfloat4(a.m[0] / b.m[0], a.m[1] / b.m[1], a.m[2] / b.m[2], a.m[3] / b.m[3])
```

<a id="sym-2080366"></a>

## operator ==

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 743 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] == b.m[0], a.m[1] == b.m[1], a.m[2] == b.m[2], a.m[3] == b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–749

```
745 Возвращает vmask4(a.m[0] == b.m[0], a.m[1] == b.m[1], a.m[2] == b.m[2], a.m[3] == b.m[3])
```

<a id="sym-2080367"></a>

## operator !=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 754 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] != b.m[0], a.m[1] != b.m[1], a.m[2] != b.m[2], a.m[3] != b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–760

```
756 Возвращает vmask4(a.m[0] != b.m[0], a.m[1] != b.m[1], a.m[2] != b.m[2], a.m[3] != b.m[3])
```

<a id="sym-2080368"></a>

## operator <

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 765 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] < b.m[0], a.m[1] < b.m[1], a.m[2] < b.m[2], a.m[3] < b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–771

```
767 Возвращает vmask4(a.m[0] < b.m[0], a.m[1] < b.m[1], a.m[2] < b.m[2], a.m[3] < b.m[3])
```

<a id="sym-2080369"></a>

## operator >

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 776 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] > b.m[0], a.m[1] > b.m[1], a.m[2] > b.m[2], a.m[3] > b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–782

```
778 Возвращает vmask4(a.m[0] > b.m[0], a.m[1] > b.m[1], a.m[2] > b.m[2], a.m[3] > b.m[3])
```

<a id="sym-2080370"></a>

## operator <=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 787 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <=(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] <= b.m[0], a.m[1] <= b.m[1], a.m[2] <= b.m[2], a.m[3] <= b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–793

```
789 Возвращает vmask4(a.m[0] <= b.m[0], a.m[1] <= b.m[1], a.m[2] <= b.m[2], a.m[3] <= b.m[3])
```

<a id="sym-2080371"></a>

## operator >=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 798 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >=(vfloat4 a,vfloat4 b)
```

Возвращает результат vmask4 с аргументами a.m[0] >= b.m[0], a.m[1] >= b.m[1], a.m[2] >= b.m[2], a.m[3] >= b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–804

```
800 Возвращает vmask4(a.m[0] >= b.m[0], a.m[1] >= b.m[1], a.m[2] >= b.m[2], a.m[3] >= b.m[3])
```

<a id="sym-2080372"></a>

## min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 811 · function

```
ASTCENC_SIMD_INLINE vfloat4 min(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] < b.m[0] ? a.m[0] : b.m[0], a.m[1] < b.m[1] ? a.m[1] : b.m[1], a.m[2] < b.m[2] ? a.m[2] : b.m[2], a.m[3] < b.m[3] ? a.m[3] : b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–817

```
813 Возвращает vfloat4(a.m[0] < b.m[0] ? a.m[0] : b.m[0], a.m[1] < b.m[1] ? a.m[1] : b.m[1], a.m[2] < b.m[2] ? a.m[2] : b.m[2], a.m[3] < b.m[3] ? a.m[3] : b.m[3])
```

<a id="sym-2080373"></a>

## max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 824 · function

```
ASTCENC_SIMD_INLINE vfloat4 max(vfloat4 a,vfloat4 b)
```

Возвращает результат vfloat4 с аргументами a.m[0] > b.m[0] ? a.m[0] : b.m[0], a.m[1] > b.m[1] ? a.m[1] : b.m[1], a.m[2] > b.m[2] ? a.m[2] : b.m[2], a.m[3] > b.m[3] ? a.m[3] : b.m[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–830

```
826 Возвращает vfloat4(a.m[0] > b.m[0] ? a.m[0] : b.m[0], a.m[1] > b.m[1] ? a.m[1] : b.m[1], a.m[2] > b.m[2] ? a.m[2] : b.m[2], a.m[3] > b.m[3] ? a.m[3] : b.m[3])
```

<a id="sym-2080374"></a>

## abs

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 835 · function

```
ASTCENC_SIMD_INLINE vfloat4 abs(vfloat4 a)
```

AST · строки 835–841

```
837 Возвращает vfloat4(std::abs(a.m[0]), std::abs(a.m[1]), std::abs(a.m[2]), std::abs(a.m[3]))
```

<a id="sym-2080375"></a>

## round

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 846 · function

```
ASTCENC_SIMD_INLINE vfloat4 round(vfloat4 a)
```

AST · строки 846–853

```
848 Вызывает assert(std::fegetround() == FE_TONEAREST)
849 Возвращает vfloat4(std::nearbyint(a.m[0]), std::nearbyint(a.m[1]), std::nearbyint(a.m[2]), std::nearbyint(a.m[3]))
```

<a id="sym-2080376"></a>

## hmin

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 858 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmin(vfloat4 a)
```

AST · строки 858–863

```
860 Объявляет — float tmp1 = std::min(a.m[0], a.m[1]);
861 Объявляет — float tmp2 = std::min(a.m[2], a.m[3]);
862 Возвращает vfloat4(std::min(tmp1, tmp2))
```

<a id="sym-2080377"></a>

## hmax

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 868 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmax(vfloat4 a)
```

AST · строки 868–873

```
870 Объявляет — float tmp1 = std::max(a.m[0], a.m[1]);
871 Объявляет — float tmp2 = std::max(a.m[2], a.m[3]);
872 Возвращает vfloat4(std::max(tmp1, tmp2))
```

<a id="sym-2080378"></a>

## hadd_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 878 · function

```
ASTCENC_SIMD_INLINE float hadd_s(vfloat4 a)
```

AST · строки 878–882

```
881 Возвращает (a.m[0] + a.m[2]) + (a.m[1] + a.m[3])
```

<a id="sym-2080379"></a>

## sqrt

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 887 · function

```
ASTCENC_SIMD_INLINE vfloat4 sqrt(vfloat4 a)
```

AST · строки 887–893

```
889 Возвращает vfloat4(std::sqrt(a.m[0]), std::sqrt(a.m[1]), std::sqrt(a.m[2]), std::sqrt(a.m[3]))
```

<a id="sym-2080380"></a>

## select

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 898 · function

```
ASTCENC_SIMD_INLINE vfloat4 select(vfloat4 a,vfloat4 b,vmask4 cond)
```

AST · строки 898–904

```
900 Возвращает vfloat4((cond.m[0] & static_cast<int>(0x80000000)) ? b.m[0] : a.m[0], (cond.m[1] & static_cast<int>(0x80000000)) ? b.m[1] : a.m[1], (cond.m[2] & static_cast<int>(0x80000000)) ? b.m[2] : a.m[2], (cond.m[3] & static_cast<int>(0x80000000)) ? b.m[3] : a.m[3])
```

<a id="sym-2080381"></a>

## select_msb

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 909 · function

```
ASTCENC_SIMD_INLINE vfloat4 select_msb(vfloat4 a,vfloat4 b,vmask4 cond)
```

AST · строки 909–915

```
911 Возвращает vfloat4((cond.m[0] & static_cast<int>(0x80000000)) ? b.m[0] : a.m[0], (cond.m[1] & static_cast<int>(0x80000000)) ? b.m[1] : a.m[1], (cond.m[2] & static_cast<int>(0x80000000)) ? b.m[2] : a.m[2], (cond.m[3] & static_cast<int>(0x80000000)) ? b.m[3] : a.m[3])
```

<a id="sym-2080382"></a>

## gatherf

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 920 · function

```
ASTCENC_SIMD_INLINE vfloat4 gatherf(const float * base,vint4 indices)
```

Возвращает результат vfloat4 с аргументами base[indices.m[0]], base[indices.m[1]], base[indices.m[2]], base[indices.m[3]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 920–926

```
922 Возвращает vfloat4(base[indices.m[0]], base[indices.m[1]], base[indices.m[2]], base[indices.m[3]])
```

<a id="sym-2080383"></a>

## store

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 931 · function

```
ASTCENC_SIMD_INLINE void store(vfloat4 a,float * ptr)
```

AST · строки 931–937

```
933 Записывает в ptr[0] значение a.m[0]
934 Записывает в ptr[1] значение a.m[1]
935 Записывает в ptr[2] значение a.m[2]
936 Записывает в ptr[3] значение a.m[3]
```

<a id="sym-2080384"></a>

## storea

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 942 · function

```
ASTCENC_SIMD_INLINE void storea(vfloat4 a,float * ptr)
```

AST · строки 942–948

```
944 Записывает в ptr[0] значение a.m[0]
945 Записывает в ptr[1] значение a.m[1]
946 Записывает в ptr[2] значение a.m[2]
947 Записывает в ptr[3] значение a.m[3]
```

<a id="sym-2080385"></a>

## float_to_int

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 953 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int(vfloat4 a)
```

AST · строки 953–959

```
955 Возвращает vint4(static_cast<int>(a.m[0]), static_cast<int>(a.m[1]), static_cast<int>(a.m[2]), static_cast<int>(a.m[3]))
```

<a id="sym-2080386"></a>

## float_to_int_rtn

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 964 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int_rtn(vfloat4 a)
```

AST · строки 964–970

```
966 Возвращает vint4(static_cast<int>(a.m[0] + 0.5f), static_cast<int>(a.m[1] + 0.5f), static_cast<int>(a.m[2] + 0.5f), static_cast<int>(a.m[3] + 0.5f))
```

<a id="sym-2080387"></a>

## int_to_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 975 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_to_float(vint4 a)
```

AST · строки 975–981

```
977 Возвращает vfloat4(static_cast<float>(a.m[0]), static_cast<float>(a.m[1]), static_cast<float>(a.m[2]), static_cast<float>(a.m[3]))
```

<a id="sym-2080388"></a>

## float_to_float16

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 986 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_float16(vfloat4 a)
```

AST · строки 986–993

```
988 Возвращает vint4( float_to_sf16(a.lane<0>()), float_to_sf16(a.lane<1>()), float_to_sf16(a.lane<2>()), float_to_sf16(a.lane<3>()))
```

<a id="sym-2080389"></a>

## float_to_float16

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 998 · function

```
uint16_t float_to_float16(float a)
```

Возвращает результат float_to_sf16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 998–1001

```
1000 Возвращает float_to_sf16(a)
```

<a id="sym-2080390"></a>

## float16_to_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1006 · function

```
ASTCENC_SIMD_INLINE vfloat4 float16_to_float(vint4 a)
```

AST · строки 1006–1013

```
1008 Возвращает vfloat4( sf16_to_float(static_cast<uint16_t>(a.lane<0>())), sf16_to_float(static_cast<uint16_t>(a.lane<1>())), sf16_to_float(static_cast<uint16_t>(a.lane<2>())), sf16_to_float(static_cast<uint16_t>(a.lane<3>())))
```

<a id="sym-2080391"></a>

## float16_to_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1018 · function

```
ASTCENC_SIMD_INLINE float float16_to_float(uint16_t a)
```

Возвращает результат sf16_to_float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1018–1021

```
1020 Возвращает sf16_to_float(a)
```

<a id="sym-2080392"></a>

## float_as_int

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1030 · function

```
ASTCENC_SIMD_INLINE vint4 float_as_int(vfloat4 a)
```

AST · строки 1030–1035

```
1032 Объявляет — vint4 r;
1033 Вызывает memcpy(r.m, a.m, 4 * 4)
1034 Возвращает r
```

<a id="sym-2080393"></a>

## int_as_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1044 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_as_float(vint4 a)
```

AST · строки 1044–1049

```
1046 Объявляет — vfloat4 r;
1047 Вызывает memcpy(r.m, a.m, 4 * 4)
1048 Возвращает r
```

<a id="sym-2080394"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1054 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint4 & t0p)
```

Выполняет присваивание t0p из t0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1054–1057

```
1056 Записывает в t0p значение t0
```

<a id="sym-2080395"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1062 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint4 t1,vint4 & t0p,vint4 & t1p)
```

AST · строки 1062–1066

```
1064 Записывает в t0p значение t0
1065 Записывает в t1p значение t1
```

<a id="sym-2080396"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1071 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint4 t1,vint4 t2,vint4 t3,vint4 & t0p,vint4 & t1p,vint4 & t2p,vint4 & t3p)
```

AST · строки 1071–1079

```
1075 Записывает в t0p значение t0
1076 Записывает в t1p значение t1
1077 Записывает в t2p значение t2
1078 Записывает в t3p значение t3
```

<a id="sym-2080397"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1084 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_8bt_32bi(vint4 t0,vint4 idx)
```

AST · строки 1084–1093

```
1086 Объявляет — uint8_t table[16];
1087 Вызывает storea(t0, reinterpret_cast<int*>(table + 0))
1089 Возвращает vint4(table[idx.lane<0>()], table[idx.lane<1>()], table[idx.lane<2>()], table[idx.lane<3>()])
```

<a id="sym-2080398"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1099 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_8bt_32bi(vint4 t0,vint4 t1,vint4 idx)
```

AST · строки 1099–1109

```
1101 Объявляет — uint8_t table[32];
1102 Вызывает storea(t0, reinterpret_cast<int*>(table + 0))
1103 Вызывает storea(t1, reinterpret_cast<int*>(table + 16))
1105 Возвращает vint4(table[idx.lane<0>()], table[idx.lane<1>()], table[idx.lane<2>()], table[idx.lane<3>()])
```

<a id="sym-2080399"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1114 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_8bt_32bi(vint4 t0,vint4 t1,vint4 t2,vint4 t3,vint4 idx)
```

AST · строки 1114–1126

```
1116 Объявляет — uint8_t table[64];
1117 Вызывает storea(t0, reinterpret_cast<int*>(table + 0))
1118 Вызывает storea(t1, reinterpret_cast<int*>(table + 16))
1119 Вызывает storea(t2, reinterpret_cast<int*>(table + 32))
1120 Вызывает storea(t3, reinterpret_cast<int*>(table + 48))
1122 Возвращает vint4(table[idx.lane<0>()], table[idx.lane<1>()], table[idx.lane<2>()], table[idx.lane<3>()])
```

<a id="sym-2080400"></a>

## interleave_rgba8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1136 · function

```
ASTCENC_SIMD_INLINE vint4 interleave_rgba8(vint4 r,vint4 g,vint4 b,vint4 a)
```

AST · строки 1136–1139

```
1138 Возвращает r + lsl<8>(g) + lsl<16>(b) + lsl<24>(a)
```

<a id="sym-2080401"></a>

## store_lanes_masked

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_none_4.h, строка 1146 · function

```
ASTCENC_SIMD_INLINE void store_lanes_masked(int * base,vint4 data,vmask4 mask)
```

AST · строки 1146–1167

```
1148 Если (mask.m[3])
1150   Вызывает store(data, base)
1152 Иначе
1152   Если (mask.m[2])
1154     Записывает в base[0] значение data.lane<0>()
1155     Записывает в base[1] значение data.lane<1>()
1156     Записывает в base[2] значение data.lane<2>()
1158   Иначе
1158     Если (mask.m[1])
1160       Записывает в base[0] значение data.lane<0>()
1161       Записывает в base[1] значение data.lane<1>()
1163     Иначе
1163       Если (mask.m[0])
1165         Записывает в base[0] значение data.lane<0>()
```

<a id="sym-2080402"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 55 · prototype

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2080403"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 63 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(const float * p)
```

AST · строки 63–66

```
65 Записывает в m значение _mm_loadu_ps(p)
```

<a id="sym-2080404"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 73 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float a)
```

AST · строки 73–76

```
75 Записывает в m значение _mm_set1_ps(a)
```

<a id="sym-2080405"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 83 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(float a,float b,float c,float d)
```

AST · строки 83–86

```
85 Записывает в m значение _mm_set_ps(d, c, b, a)
```

<a id="sym-2080406"></a>

## vfloat4::vfloat4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 91 · function

```
ASTCENC_SIMD_INLINE vfloat4::vfloat4(__m128 a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в m значение a
```

<a id="sym-2080407"></a>

## vfloat4::lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 99 · function

```
ASTCENC_SIMD_INLINE float vfloat4::lane() const
```

AST · строки 99–102

```
101 Возвращает _mm_cvtss_f32(_mm_shuffle_ps(m, m, l))
```

<a id="sym-2080408"></a>

## vfloat4::set_lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 107 · function

```
ASTCENC_SIMD_INLINE void vfloat4::set_lane(float a)
```

AST · строки 107–118

```
109 Ветка препроцессора — #if ASTCENC_SSE >= 41
110   Объявляет — __m128 v = _mm_set1_ps(a);
111   Записывает в m значение _mm_insert_ps(m, v, l << 6 | l << 4)
112   Ветка препроцессора — #else
113     Объявляет — alignas(16) float idx[4];
114     Вызывает _mm_store_ps(idx, m)
115     Записывает в idx[l] значение a
116     Записывает в m значение _mm_load_ps(idx)
```

<a id="sym-2080409"></a>

## vfloat4::zero

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 123 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::zero()
```

AST · строки 123–126

```
125 Возвращает vfloat4(_mm_setzero_ps())
```

<a id="sym-2080410"></a>

## vfloat4::load1

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 131 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::load1(const float * p)
```

AST · строки 131–134

```
133 Возвращает vfloat4(_mm_load_ps1(p))
```

<a id="sym-2080411"></a>

## vfloat4::loada

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 139 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::loada(const float * p)
```

AST · строки 139–142

```
141 Возвращает vfloat4(_mm_load_ps(p))
```

<a id="sym-2080412"></a>

## vfloat4::lane_id

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 147 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::lane_id()
```

AST · строки 147–150

```
149 Возвращает vfloat4(_mm_set_ps(3, 2, 1, 0))
```

<a id="sym-2080413"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 155 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 155–161

```
157 Объявляет — vfloat4 result(_mm_shuffle_ps(m, m, l0 | l1 << 2));
158 Операция — result.set_lane<2>(0.0f)
159 Операция — result.set_lane<3>(0.0f)
160 Возвращает result
```

<a id="sym-2080414"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 166 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 166–171

```
168 Объявляет — vfloat4 result(_mm_shuffle_ps(m, m, l0 | l1 << 2 | l2 << 4));
169 Операция — result.set_lane<3>(0.0f)
170 Возвращает result
```

<a id="sym-2080415"></a>

## vfloat4::swz

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 176 · function

```
ASTCENC_SIMD_INLINE vfloat4 vfloat4::swz() const
```

AST · строки 176–179

```
178 Возвращает vfloat4(_mm_shuffle_ps(m, m, l0 | l1 << 2 | l2 << 4 | l3 << 6))
```

<a id="sym-2080416"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 199 · prototype

```
ASTCENC_SIMD_INLINE vint4::vint4()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2080417"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 207 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const int * p)
```

AST · строки 207–210

```
209 Записывает в m значение _mm_loadu_si128(reinterpret_cast<const __m128i*>(p))
```

<a id="sym-2080418"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 215 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(const uint8_t * p)
```

AST · строки 215–226

```
218 Объявляет — __m128i t = _mm_cvtsi32_si128(*reinterpret_cast<const int*>(p));
220 Ветка препроцессора — #if ASTCENC_SSE >= 41
221   Записывает в m значение _mm_cvtepu8_epi32(t)
222   Ветка препроцессора — #else
223     Записывает в t значение _mm_unpacklo_epi8(t, _mm_setzero_si128())
224     Записывает в m значение _mm_unpacklo_epi16(t, _mm_setzero_si128())
```

<a id="sym-2080419"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 233 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a)
```

AST · строки 233–236

```
235 Записывает в m значение _mm_set1_epi32(a)
```

<a id="sym-2080420"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 243 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(int a,int b,int c,int d)
```

AST · строки 243–246

```
245 Записывает в m значение _mm_set_epi32(d, c, b, a)
```

<a id="sym-2080421"></a>

## vint4::vint4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 251 · function

```
ASTCENC_SIMD_INLINE vint4::vint4(__m128i a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–254

```
253 Записывает в m значение a
```

<a id="sym-2080422"></a>

## vint4::lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 259 · function

```
ASTCENC_SIMD_INLINE int vint4::lane() const
```

AST · строки 259–262

```
261 Возвращает _mm_cvtsi128_si32(_mm_shuffle_epi32(m, l))
```

<a id="sym-2080423"></a>

## vint4::set_lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 267 · function

```
ASTCENC_SIMD_INLINE void vint4::set_lane(int a)
```

AST · строки 267–277

```
269 Ветка препроцессора — #if ASTCENC_SSE >= 41
270   Записывает в m значение _mm_insert_epi32(m, a, l)
271   Ветка препроцессора — #else
272     Объявляет — alignas(16) int idx[4];
273     Вызывает _mm_store_si128(reinterpret_cast<__m128i*>(idx), m)
274     Записывает в idx[l] значение a
275     Записывает в m значение _mm_load_si128(reinterpret_cast<const __m128i*>(idx))
```

<a id="sym-2080424"></a>

## vint4::zero

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 282 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::zero()
```

AST · строки 282–285

```
284 Возвращает vint4(_mm_setzero_si128())
```

<a id="sym-2080425"></a>

## vint4::load1

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 290 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::load1(const int * p)
```

Возвращает результат vint4 с аргументами *p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает vint4(*p)
```

<a id="sym-2080426"></a>

## vint4::loada

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 298 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::loada(const int * p)
```

AST · строки 298–301

```
300 Возвращает vint4(_mm_load_si128(reinterpret_cast<const __m128i*>(p)))
```

<a id="sym-2080427"></a>

## vint4::lane_id

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 306 · function

```
ASTCENC_SIMD_INLINE vint4 vint4::lane_id()
```

AST · строки 306–309

```
308 Возвращает vint4(_mm_set_epi32(3, 2, 1, 0))
```

<a id="sym-2080428"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 329 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(__m128 a)
```

Выполняет присваивание m из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 329–332

```
331 Записывает в m значение a
```

<a id="sym-2080429"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 337 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(__m128i a)
```

AST · строки 337–340

```
339 Записывает в m значение _mm_castsi128_ps(a)
```

<a id="sym-2080430"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 345 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a)
```

AST · строки 345–349

```
347 Объявляет — vint4 mask(a == false ? 0 : -1);
348 Записывает в m значение _mm_castsi128_ps(mask.m)
```

<a id="sym-2080431"></a>

## vmask4::vmask4

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 356 · function

```
ASTCENC_SIMD_INLINE vmask4::vmask4(bool a,bool b,bool c,bool d)
```

AST · строки 356–364

```
358 Объявляет — vint4 mask(a == false ? 0 : -1, b == false ? 0 : -1, c == false ? 0 : -1, d == false ? 0 : -1);
363 Записывает в m значение _mm_castsi128_ps(mask.m)
```

<a id="sym-2080432"></a>

## vmask4::lane

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 369 · function

```
ASTCENC_SIMD_INLINE float vmask4::lane() const
```

AST · строки 369–372

```
371 Возвращает _mm_cvtss_f32(_mm_shuffle_ps(m, m, l))
```

<a id="sym-2080433"></a>

## operator |

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 387 · function

```
ASTCENC_SIMD_INLINE vmask4 operator |(vmask4 a,vmask4 b)
```

AST · строки 387–390

```
389 Возвращает vmask4(_mm_or_ps(a.m, b.m))
```

<a id="sym-2080434"></a>

## operator &

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 395 · function

```
ASTCENC_SIMD_INLINE vmask4 operator &(vmask4 a,vmask4 b)
```

AST · строки 395–398

```
397 Возвращает vmask4(_mm_and_ps(a.m, b.m))
```

<a id="sym-2080435"></a>

## operator ^

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 403 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ^(vmask4 a,vmask4 b)
```

AST · строки 403–406

```
405 Возвращает vmask4(_mm_xor_ps(a.m, b.m))
```

<a id="sym-2080436"></a>

## operator ~

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 411 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ~(vmask4 a)
```

AST · строки 411–414

```
413 Возвращает vmask4(_mm_xor_si128(_mm_castps_si128(a.m), _mm_set1_epi32(-1)))
```

<a id="sym-2080437"></a>

## mask

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 421 · function

```
ASTCENC_SIMD_INLINE unsigned int mask(vmask4 a)
```

AST · строки 421–424

```
423 Возвращает static_cast<unsigned int>(_mm_movemask_ps(a.m))
```

<a id="sym-2080438"></a>

## operator +

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 433 · function

```
ASTCENC_SIMD_INLINE vint4 operator +(vint4 a,vint4 b)
```

AST · строки 433–436

```
435 Возвращает vint4(_mm_add_epi32(a.m, b.m))
```

<a id="sym-2080439"></a>

## operator -

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 441 · function

```
ASTCENC_SIMD_INLINE vint4 operator -(vint4 a,vint4 b)
```

AST · строки 441–444

```
443 Возвращает vint4(_mm_sub_epi32(a.m, b.m))
```

<a id="sym-2080440"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 449 · function

```
ASTCENC_SIMD_INLINE vint4 operator *(vint4 a,vint4 b)
```

AST · строки 449–463

```
451 Ветка препроцессора — #if ASTCENC_SSE >= 41
452   Возвращает vint4(_mm_mullo_epi32 (a.m, b.m))
453   Ветка препроцессора — #else
454     Объявляет — __m128i t1 = _mm_mul_epu32(a.m, b.m);
455     Объявляет — __m128i t2 = _mm_mul_epu32( _mm_srli_si128(a.m, 4), _mm_srli_si128(b.m, 4));
458     Объявляет — __m128i r = _mm_unpacklo_epi32( _mm_shuffle_epi32(t1, _MM_SHUFFLE (0, 0, 2, 0)), _mm_shuffle_epi32(t2, _MM_SHUFFLE (0, 0, 2, 0)));
461     Возвращает vint4(r)
```

<a id="sym-2080441"></a>

## operator ~

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 468 · function

```
ASTCENC_SIMD_INLINE vint4 operator ~(vint4 a)
```

AST · строки 468–471

```
470 Возвращает vint4(_mm_xor_si128(a.m, _mm_set1_epi32(-1)))
```

<a id="sym-2080442"></a>

## operator |

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 476 · function

```
ASTCENC_SIMD_INLINE vint4 operator |(vint4 a,vint4 b)
```

AST · строки 476–479

```
478 Возвращает vint4(_mm_or_si128(a.m, b.m))
```

<a id="sym-2080443"></a>

## operator &

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 484 · function

```
ASTCENC_SIMD_INLINE vint4 operator &(vint4 a,vint4 b)
```

AST · строки 484–487

```
486 Возвращает vint4(_mm_and_si128(a.m, b.m))
```

<a id="sym-2080444"></a>

## operator ^

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 492 · function

```
ASTCENC_SIMD_INLINE vint4 operator ^(vint4 a,vint4 b)
```

AST · строки 492–495

```
494 Возвращает vint4(_mm_xor_si128(a.m, b.m))
```

<a id="sym-2080445"></a>

## operator ==

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 500 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vint4 a,vint4 b)
```

AST · строки 500–503

```
502 Возвращает vmask4(_mm_cmpeq_epi32(a.m, b.m))
```

<a id="sym-2080446"></a>

## operator !=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 508 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vint4 a,vint4 b)
```

AST · строки 508–511

```
510 Возвращает ~vmask4(_mm_cmpeq_epi32(a.m, b.m))
```

<a id="sym-2080447"></a>

## operator <

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 516 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vint4 a,vint4 b)
```

AST · строки 516–519

```
518 Возвращает vmask4(_mm_cmplt_epi32(a.m, b.m))
```

<a id="sym-2080448"></a>

## operator >

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 524 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vint4 a,vint4 b)
```

AST · строки 524–527

```
526 Возвращает vmask4(_mm_cmpgt_epi32(a.m, b.m))
```

<a id="sym-2080449"></a>

## lsl

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 532 · function

```
ASTCENC_SIMD_INLINE vint4 lsl(vint4 a)
```

AST · строки 532–535

```
534 Возвращает vint4(_mm_slli_epi32(a.m, s))
```

<a id="sym-2080450"></a>

## lsr

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 540 · function

```
ASTCENC_SIMD_INLINE vint4 lsr(vint4 a)
```

AST · строки 540–543

```
542 Возвращает vint4(_mm_srli_epi32(a.m, s))
```

<a id="sym-2080451"></a>

## asr

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 548 · function

```
ASTCENC_SIMD_INLINE vint4 asr(vint4 a)
```

AST · строки 548–551

```
550 Возвращает vint4(_mm_srai_epi32(a.m, s))
```

<a id="sym-2080452"></a>

## min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 556 · function

```
ASTCENC_SIMD_INLINE vint4 min(vint4 a,vint4 b)
```

AST · строки 556–566

```
558 Ветка препроцессора — #if ASTCENC_SSE >= 41
559   Возвращает vint4(_mm_min_epi32(a.m, b.m))
560   Ветка препроцессора — #else
561     Объявляет — vmask4 d = a < b;
562     Объявляет — __m128i ap = _mm_and_si128(_mm_castps_si128(d.m), a.m);
563     Объявляет — __m128i bp = _mm_andnot_si128(_mm_castps_si128(d.m), b.m);
564     Возвращает vint4(_mm_or_si128(ap,bp))
```

<a id="sym-2080453"></a>

## max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 571 · function

```
ASTCENC_SIMD_INLINE vint4 max(vint4 a,vint4 b)
```

AST · строки 571–581

```
573 Ветка препроцессора — #if ASTCENC_SSE >= 41
574   Возвращает vint4(_mm_max_epi32(a.m, b.m))
575   Ветка препроцессора — #else
576     Объявляет — vmask4 d = a > b;
577     Объявляет — __m128i ap = _mm_and_si128(_mm_castps_si128(d.m), a.m);
578     Объявляет — __m128i bp = _mm_andnot_si128(_mm_castps_si128(d.m), b.m);
579     Возвращает vint4(_mm_or_si128(ap,bp))
```

<a id="sym-2080454"></a>

## hmin

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 586 · function

```
ASTCENC_SIMD_INLINE vint4 hmin(vint4 a)
```

AST · строки 586–591

```
588 Записывает в a значение min(a, vint4(_mm_shuffle_epi32(a.m, _MM_SHUFFLE(0, 0, 3, 2))))
589 Записывает в a значение min(a, vint4(_mm_shuffle_epi32(a.m, _MM_SHUFFLE(0, 0, 0, 1))))
590 Возвращает vint4(_mm_shuffle_epi32(a.m, _MM_SHUFFLE(0, 0, 0, 0)))
```

<a id="sym-2080455"></a>

## hmax

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 596 · function

```
ASTCENC_SIMD_INLINE vint4 hmax(vint4 a)
```

AST · строки 596–601

```
598 Записывает в a значение max(a, vint4(_mm_shuffle_epi32(a.m, _MM_SHUFFLE(0, 0, 3, 2))))
599 Записывает в a значение max(a, vint4(_mm_shuffle_epi32(a.m, _MM_SHUFFLE(0, 0, 0, 1))))
600 Возвращает vint4(_mm_shuffle_epi32(a.m, _MM_SHUFFLE(0, 0, 0, 0)))
```

<a id="sym-2080456"></a>

## hadd_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 606 · function

```
ASTCENC_SIMD_INLINE int hadd_s(vint4 a)
```

AST · строки 606–617

```
609 Объявляет — __m128i fold = _mm_castps_si128(_mm_movehl_ps(_mm_castsi128_ps(a.m), _mm_castsi128_ps(a.m)));
611 Объявляет — __m128i t = _mm_add_epi32(a.m, fold);
614 Записывает в t значение _mm_add_epi32(t, _mm_shuffle_epi32(t, 0x55))
616 Возвращает _mm_cvtsi128_si32(t)
```

<a id="sym-2080457"></a>

## storea

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 622 · function

```
ASTCENC_SIMD_INLINE void storea(vint4 a,int * p)
```

AST · строки 622–625

```
624 Вызывает _mm_store_si128(reinterpret_cast<__m128i*>(p), a.m)
```

<a id="sym-2080458"></a>

## store

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 630 · function

```
ASTCENC_SIMD_INLINE void store(vint4 a,int * p)
```

AST · строки 630–634

```
633 Вызывает _mm_storeu_ps(reinterpret_cast<float*>(p), _mm_castsi128_ps(a.m))
```

<a id="sym-2080459"></a>

## store_nbytes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 639 · function

```
ASTCENC_SIMD_INLINE void store_nbytes(vint4 a,uint8_t * p)
```

AST · строки 639–643

```
642 Вызывает _mm_store_ss(reinterpret_cast<float*>(p), _mm_castsi128_ps(a.m))
```

<a id="sym-2080460"></a>

## gatheri

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 648 · function

```
ASTCENC_SIMD_INLINE vint4 gatheri(const int * base,vint4 indices)
```

AST · строки 648–657

```
650 Ветка препроцессора — #if ASTCENC_AVX >= 2
651   Возвращает vint4(_mm_i32gather_epi32(base, indices.m, 4))
652   Ветка препроцессора — #else
653     Объявляет — alignas(16) int idx[4];
654     Вызывает storea(indices, idx)
655     Возвращает vint4(base[idx[0]], base[idx[1]], base[idx[2]], base[idx[3]])
```

<a id="sym-2080461"></a>

## pack_low_bytes

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 662 · function

```
ASTCENC_SIMD_INLINE vint4 pack_low_bytes(vint4 a)
```

AST · строки 662–672

```
664 Ветка препроцессора — #if ASTCENC_SSE >= 41
665   Объявляет — __m128i shuf = _mm_set_epi8(0,0,0,0, 0,0,0,0, 0,0,0,0, 12,8,4,0);
666   Возвращает vint4(_mm_shuffle_epi8(a.m, shuf))
667   Ветка препроцессора — #else
668     Объявляет — __m128i va = _mm_unpacklo_epi8(a.m, _mm_shuffle_epi32(a.m, _MM_SHUFFLE(1,1,1,1)));
669     Объявляет — __m128i vb = _mm_unpackhi_epi8(a.m, _mm_shuffle_epi32(a.m, _MM_SHUFFLE(3,3,3,3)));
670     Возвращает vint4(_mm_unpacklo_epi16(va, vb))
```

<a id="sym-2080462"></a>

## select

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 677 · function

```
ASTCENC_SIMD_INLINE vint4 select(vint4 a,vint4 b,vmask4 cond)
```

AST · строки 677–686

```
679 Объявляет — __m128i condi = _mm_castps_si128(cond.m);
681 Ветка препроцессора — #if ASTCENC_SSE >= 41
682   Возвращает vint4(_mm_blendv_epi8(a.m, b.m, condi))
683   Ветка препроцессора — #else
684     Возвращает vint4(_mm_or_si128(_mm_and_si128(condi, b.m), _mm_andnot_si128(condi, a.m)))
```

<a id="sym-2080463"></a>

## operator +

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 695 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator +(vfloat4 a,vfloat4 b)
```

AST · строки 695–698

```
697 Возвращает vfloat4(_mm_add_ps(a.m, b.m))
```

<a id="sym-2080464"></a>

## operator -

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 703 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator -(vfloat4 a,vfloat4 b)
```

AST · строки 703–706

```
705 Возвращает vfloat4(_mm_sub_ps(a.m, b.m))
```

<a id="sym-2080465"></a>

## operator *

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 711 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator *(vfloat4 a,vfloat4 b)
```

AST · строки 711–714

```
713 Возвращает vfloat4(_mm_mul_ps(a.m, b.m))
```

<a id="sym-2080466"></a>

## operator /

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 719 · function

```
ASTCENC_SIMD_INLINE vfloat4 operator /(vfloat4 a,vfloat4 b)
```

AST · строки 719–722

```
721 Возвращает vfloat4(_mm_div_ps(a.m, b.m))
```

<a id="sym-2080467"></a>

## operator ==

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 727 · function

```
ASTCENC_SIMD_INLINE vmask4 operator ==(vfloat4 a,vfloat4 b)
```

AST · строки 727–730

```
729 Возвращает vmask4(_mm_cmpeq_ps(a.m, b.m))
```

<a id="sym-2080468"></a>

## operator !=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 735 · function

```
ASTCENC_SIMD_INLINE vmask4 operator !=(vfloat4 a,vfloat4 b)
```

AST · строки 735–738

```
737 Возвращает vmask4(_mm_cmpneq_ps(a.m, b.m))
```

<a id="sym-2080469"></a>

## operator <

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 743 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <(vfloat4 a,vfloat4 b)
```

AST · строки 743–746

```
745 Возвращает vmask4(_mm_cmplt_ps(a.m, b.m))
```

<a id="sym-2080470"></a>

## operator >

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 751 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >(vfloat4 a,vfloat4 b)
```

AST · строки 751–754

```
753 Возвращает vmask4(_mm_cmpgt_ps(a.m, b.m))
```

<a id="sym-2080471"></a>

## operator <=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 759 · function

```
ASTCENC_SIMD_INLINE vmask4 operator <=(vfloat4 a,vfloat4 b)
```

AST · строки 759–762

```
761 Возвращает vmask4(_mm_cmple_ps(a.m, b.m))
```

<a id="sym-2080472"></a>

## operator >=

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 767 · function

```
ASTCENC_SIMD_INLINE vmask4 operator >=(vfloat4 a,vfloat4 b)
```

AST · строки 767–770

```
769 Возвращает vmask4(_mm_cmpge_ps(a.m, b.m))
```

<a id="sym-2080473"></a>

## min

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 777 · function

```
ASTCENC_SIMD_INLINE vfloat4 min(vfloat4 a,vfloat4 b)
```

AST · строки 777–781

```
780 Возвращает vfloat4(_mm_min_ps(a.m, b.m))
```

<a id="sym-2080474"></a>

## max

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 788 · function

```
ASTCENC_SIMD_INLINE vfloat4 max(vfloat4 a,vfloat4 b)
```

AST · строки 788–792

```
791 Возвращает vfloat4(_mm_max_ps(a.m, b.m))
```

<a id="sym-2080475"></a>

## abs

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 797 · function

```
ASTCENC_SIMD_INLINE vfloat4 abs(vfloat4 a)
```

AST · строки 797–800

```
799 Возвращает vfloat4(_mm_max_ps(_mm_sub_ps(_mm_setzero_ps(), a.m), a.m))
```

<a id="sym-2080476"></a>

## round

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 805 · function

```
ASTCENC_SIMD_INLINE vfloat4 round(vfloat4 a)
```

AST · строки 805–825

```
807 Ветка препроцессора — #if ASTCENC_SSE >= 41
808   Объявляет — constexpr int flags = _MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC;
809   Возвращает vfloat4(_mm_round_ps(a.m, flags))
810   Ветка препроцессора — #else
811     Объявляет — __m128 v = a.m;
812     Объявляет — __m128 neg_zero = _mm_castsi128_ps(_mm_set1_epi32(static_cast<int>(0x80000000)));
813     Объявляет — __m128 no_fraction = _mm_set1_ps(8388608.0f);
814     Объявляет — __m128 abs_mask = _mm_castsi128_ps(_mm_set1_epi32(0x7FFFFFFF));
815     Объявляет — __m128 sign = _mm_and_ps(v, neg_zero);
816     Объявляет — __m128 s_magic = _mm_or_ps(no_fraction, sign);
817     Объявляет — __m128 r1 = _mm_add_ps(v, s_magic);
818     Записывает в r1 значение _mm_sub_ps(r1, s_magic)
819     Объявляет — __m128 r2 = _mm_and_ps(v, abs_mask);
820     Объявляет — __m128 mask = _mm_cmple_ps(r2, no_fraction);
821     Записывает в r2 значение _mm_andnot_ps(mask, v)
822     Записывает в r1 значение _mm_and_ps(r1, mask)
823     Возвращает vfloat4(_mm_xor_ps(r1, r2))
```

<a id="sym-2080477"></a>

## hmin

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 830 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmin(vfloat4 a)
```

AST · строки 830–835

```
832 Записывает в a значение min(a, vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 3, 2))))
833 Записывает в a значение min(a, vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 0, 1))))
834 Возвращает vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 0, 0)))
```

<a id="sym-2080478"></a>

## hmax

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 840 · function

```
ASTCENC_SIMD_INLINE vfloat4 hmax(vfloat4 a)
```

AST · строки 840–845

```
842 Записывает в a значение max(a, vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 3, 2))))
843 Записывает в a значение max(a, vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 0, 1))))
844 Возвращает vfloat4(_mm_shuffle_ps(a.m, a.m, _MM_SHUFFLE(0, 0, 0, 0)))
```

<a id="sym-2080479"></a>

## hadd_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 850 · function

```
ASTCENC_SIMD_INLINE float hadd_s(vfloat4 a)
```

AST · строки 850–859

```
853 Объявляет — __m128 t = _mm_add_ps(a.m, _mm_movehl_ps(a.m, a.m));
856 Записывает в t значение _mm_add_ss(t, _mm_shuffle_ps(t, t, 0x55))
858 Возвращает _mm_cvtss_f32(t)
```

<a id="sym-2080480"></a>

## sqrt

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 864 · function

```
ASTCENC_SIMD_INLINE vfloat4 sqrt(vfloat4 a)
```

AST · строки 864–867

```
866 Возвращает vfloat4(_mm_sqrt_ps(a.m))
```

<a id="sym-2080481"></a>

## select

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 872 · function

```
ASTCENC_SIMD_INLINE vfloat4 select(vfloat4 a,vfloat4 b,vmask4 cond)
```

AST · строки 872–879

```
874 Ветка препроцессора — #if ASTCENC_SSE >= 41
875   Возвращает vfloat4(_mm_blendv_ps(a.m, b.m, cond.m))
876   Ветка препроцессора — #else
877     Возвращает vfloat4(_mm_or_ps(_mm_and_ps(cond.m, b.m), _mm_andnot_ps(cond.m, a.m)))
```

<a id="sym-2080482"></a>

## select_msb

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 884 · function

```
ASTCENC_SIMD_INLINE vfloat4 select_msb(vfloat4 a,vfloat4 b,vmask4 cond)
```

AST · строки 884–892

```
886 Ветка препроцессора — #if ASTCENC_SSE >= 41
887   Возвращает vfloat4(_mm_blendv_ps(a.m, b.m, cond.m))
888   Ветка препроцессора — #else
889     Объявляет — __m128 d = _mm_castsi128_ps(_mm_srai_epi32(_mm_castps_si128(cond.m), 31));
890     Возвращает vfloat4(_mm_or_ps(_mm_and_ps(d, b.m), _mm_andnot_ps(d, a.m)))
```

<a id="sym-2080483"></a>

## gatherf

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 897 · function

```
ASTCENC_SIMD_INLINE vfloat4 gatherf(const float * base,vint4 indices)
```

AST · строки 897–906

```
899 Ветка препроцессора — #if ASTCENC_AVX >= 2
900   Возвращает vfloat4(_mm_i32gather_ps(base, indices.m, 4))
901   Ветка препроцессора — #else
902     Объявляет — alignas(16) int idx[4];
903     Вызывает storea(indices, idx)
904     Возвращает vfloat4(base[idx[0]], base[idx[1]], base[idx[2]], base[idx[3]])
```

<a id="sym-2080484"></a>

## store

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 911 · function

```
ASTCENC_SIMD_INLINE void store(vfloat4 a,float * p)
```

Передаёт управление _mm_storeu_ps с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 911–914

```
913 Вызывает _mm_storeu_ps(p, a.m)
```

<a id="sym-2080485"></a>

## storea

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 919 · function

```
ASTCENC_SIMD_INLINE void storea(vfloat4 a,float * p)
```

Передаёт управление _mm_store_ps с аргументами p, a.m. Сам вызов записан как отдельная инструкция.

AST · строки 919–922

```
921 Вызывает _mm_store_ps(p, a.m)
```

<a id="sym-2080486"></a>

## float_to_int

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 927 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int(vfloat4 a)
```

AST · строки 927–930

```
929 Возвращает vint4(_mm_cvttps_epi32(a.m))
```

<a id="sym-2080487"></a>

## float_to_int_rtn

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 935 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_int_rtn(vfloat4 a)
```

AST · строки 935–939

```
937 Записывает в a значение round(a)
938 Возвращает vint4(_mm_cvttps_epi32(a.m))
```

<a id="sym-2080488"></a>

## int_to_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 944 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_to_float(vint4 a)
```

AST · строки 944–947

```
946 Возвращает vfloat4(_mm_cvtepi32_ps(a.m))
```

<a id="sym-2080489"></a>

## float_to_float16

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 952 · function

```
ASTCENC_SIMD_INLINE vint4 float_to_float16(vfloat4 a)
```

AST · строки 952–965

```
954 Ветка препроцессора — #if ASTCENC_F16C >= 1
955   Объявляет — __m128i packedf16 = _mm_cvtps_ph(a.m, 0);
956   Объявляет — __m128i f16 = _mm_cvtepu16_epi32(packedf16);
957   Возвращает vint4(f16)
958   Ветка препроцессора — #else
959     Возвращает vint4( float_to_sf16(a.lane<0>()), float_to_sf16(a.lane<1>()), float_to_sf16(a.lane<2>()), float_to_sf16(a.lane<3>()))
```

<a id="sym-2080490"></a>

## float_to_float16

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 970 · function

```
uint16_t float_to_float16(float a)
```

AST · строки 970–978

```
972 Ветка препроцессора — #if ASTCENC_F16C >= 1
973   Объявляет — __m128i f16 = _mm_cvtps_ph(_mm_set1_ps(a), 0);
974   Возвращает static_cast<uint16_t>(_mm_cvtsi128_si32(f16))
975   Ветка препроцессора — #else
976     Возвращает float_to_sf16(a)
```

<a id="sym-2080491"></a>

## float16_to_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 983 · function

```
ASTCENC_SIMD_INLINE vfloat4 float16_to_float(vint4 a)
```

AST · строки 983–996

```
985 Ветка препроцессора — #if ASTCENC_F16C >= 1
986   Объявляет — __m128i packed = _mm_packs_epi32(a.m, a.m);
987   Объявляет — __m128 f32 = _mm_cvtph_ps(packed);
988   Возвращает vfloat4(f32)
989   Ветка препроцессора — #else
990     Возвращает vfloat4( sf16_to_float(static_cast<uint16_t>(a.lane<0>())), sf16_to_float(static_cast<uint16_t>(a.lane<1>())), sf16_to_float(static_cast<uint16_t>(a.lane<2>())), sf16_to_float(static_cast<uint16_t>(a.lane<3>())))
```

<a id="sym-2080492"></a>

## float16_to_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1001 · function

```
ASTCENC_SIMD_INLINE float float16_to_float(uint16_t a)
```

AST · строки 1001–1010

```
1003 Ветка препроцессора — #if ASTCENC_F16C >= 1
1004   Объявляет — __m128i packed = _mm_set1_epi16(static_cast<short>(a));
1005   Объявляет — __m128 f32 = _mm_cvtph_ps(packed);
1006   Возвращает _mm_cvtss_f32(f32)
1007   Ветка препроцессора — #else
1008     Возвращает sf16_to_float(a)
```

<a id="sym-2080493"></a>

## float_as_int

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1019 · function

```
ASTCENC_SIMD_INLINE vint4 float_as_int(vfloat4 a)
```

AST · строки 1019–1022

```
1021 Возвращает vint4(_mm_castps_si128(a.m))
```

<a id="sym-2080494"></a>

## int_as_float

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1031 · function

```
ASTCENC_SIMD_INLINE vfloat4 int_as_float(vint4 v)
```

AST · строки 1031–1034

```
1033 Возвращает vfloat4(_mm_castsi128_ps(v.m))
```

<a id="sym-2080495"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1039 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint4 & t0p)
```

Выполняет присваивание t0p из t0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1039–1042

```
1041 Записывает в t0p значение t0
```

<a id="sym-2080496"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1047 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint4 t1,vint4 & t0p,vint4 & t1p)
```

AST · строки 1047–1056

```
1049 Ветка препроцессора — #if ASTCENC_SSE >= 30
1050   Записывает в t0p значение t0
1051   Записывает в t1p значение t0 ^ t1
1052   Ветка препроцессора — #else
1053     Записывает в t0p значение t0
1054     Записывает в t1p значение t1
```

<a id="sym-2080497"></a>

## vtable_prepare

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1061 · function

```
ASTCENC_SIMD_INLINE void vtable_prepare(vint4 t0,vint4 t1,vint4 t2,vint4 t3,vint4 & t0p,vint4 & t1p,vint4 & t2p,vint4 & t3p)
```

AST · строки 1061–1076

```
1065 Ветка препроцессора — #if ASTCENC_SSE >= 30
1066   Записывает в t0p значение t0
1067   Записывает в t1p значение t0 ^ t1
1068   Записывает в t2p значение t1 ^ t2
1069   Записывает в t3p значение t2 ^ t3
1070   Ветка препроцессора — #else
1071     Записывает в t0p значение t0
1072     Записывает в t1p значение t1
1073     Записывает в t2p значение t2
1074     Записывает в t3p значение t3
```

<a id="sym-2080498"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1081 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_8bt_32bi(vint4 t0,vint4 idx)
```

AST · строки 1081–1098

```
1083 Ветка препроцессора — #if ASTCENC_SSE >= 30
1085   Объявляет — __m128i idxx = _mm_or_si128(idx.m, _mm_set1_epi32(static_cast<int>(0xFFFFFF00)));
1087   Объявляет — __m128i result = _mm_shuffle_epi8(t0.m, idxx);
1088   Возвращает vint4(result)
1089   Ветка препроцессора — #else
1090     Объявляет — alignas(ASTCENC_VECALIGN) uint8_t table[16];
1091     Вызывает storea(t0, reinterpret_cast<int*>(table + 0))
1093     Возвращает vint4(table[idx.lane<0>()], table[idx.lane<1>()], table[idx.lane<2>()], table[idx.lane<3>()])
```

<a id="sym-2080499"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1103 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_8bt_32bi(vint4 t0,vint4 t1,vint4 idx)
```

AST · строки 1103–1126

```
1105 Ветка препроцессора — #if ASTCENC_SSE >= 30
1107   Объявляет — __m128i idxx = _mm_or_si128(idx.m, _mm_set1_epi32(static_cast<int>(0xFFFFFF00)));
1109   Объявляет — __m128i result = _mm_shuffle_epi8(t0.m, idxx);
1110   Записывает в idxx значение _mm_sub_epi8(idxx, _mm_set1_epi8(16))
1112   Объявляет — __m128i result2 = _mm_shuffle_epi8(t1.m, idxx);
1113   Записывает в result значение _mm_xor_si128(result, result2)
1115   Возвращает vint4(result)
1116   Ветка препроцессора — #else
1117     Объявляет — alignas(ASTCENC_VECALIGN) uint8_t table[32];
1118     Вызывает storea(t0, reinterpret_cast<int*>(table + 0))
1119     Вызывает storea(t1, reinterpret_cast<int*>(table + 16))
1121     Возвращает vint4(table[idx.lane<0>()], table[idx.lane<1>()], table[idx.lane<2>()], table[idx.lane<3>()])
```

<a id="sym-2080500"></a>

## vtable_8bt_32bi

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1131 · function

```
ASTCENC_SIMD_INLINE vint4 vtable_8bt_32bi(vint4 t0,vint4 t1,vint4 t2,vint4 t3,vint4 idx)
```

AST · строки 1131–1164

```
1133 Ветка препроцессора — #if ASTCENC_SSE >= 30
1135   Объявляет — __m128i idxx = _mm_or_si128(idx.m, _mm_set1_epi32(static_cast<int>(0xFFFFFF00)));
1137   Объявляет — __m128i result = _mm_shuffle_epi8(t0.m, idxx);
1138   Записывает в idxx значение _mm_sub_epi8(idxx, _mm_set1_epi8(16))
1140   Объявляет — __m128i result2 = _mm_shuffle_epi8(t1.m, idxx);
1141   Записывает в result значение _mm_xor_si128(result, result2)
1142   Записывает в idxx значение _mm_sub_epi8(idxx, _mm_set1_epi8(16))
1144   Записывает в result2 значение _mm_shuffle_epi8(t2.m, idxx)
1145   Записывает в result значение _mm_xor_si128(result, result2)
1146   Записывает в idxx значение _mm_sub_epi8(idxx, _mm_set1_epi8(16))
1148   Записывает в result2 значение _mm_shuffle_epi8(t3.m, idxx)
1149   Записывает в result значение _mm_xor_si128(result, result2)
1151   Возвращает vint4(result)
1152   Ветка препроцессора — #else
1153     Объявляет — alignas(ASTCENC_VECALIGN) uint8_t table[64];
1154     Вызывает storea(t0, reinterpret_cast<int*>(table + 0))
1155     Вызывает storea(t1, reinterpret_cast<int*>(table + 16))
1156     Вызывает storea(t2, reinterpret_cast<int*>(table + 32))
1157     Вызывает storea(t3, reinterpret_cast<int*>(table + 48))
1159     Возвращает vint4(table[idx.lane<0>()], table[idx.lane<1>()], table[idx.lane<2>()], table[idx.lane<3>()])
```

<a id="sym-2080501"></a>

## interleave_rgba8

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1174 · function

```
ASTCENC_SIMD_INLINE vint4 interleave_rgba8(vint4 r,vint4 g,vint4 b,vint4 a)
```

AST · строки 1174–1191

```
1178 Ветка препроцессора — #if defined(__APPLE__)
1179   Объявляет — __m128i value = r.m;
1180   Записывает в value значение _mm_add_epi32(value, _mm_bslli_si128(g.m, 1))
1181   Записывает в value значение _mm_add_epi32(value, _mm_bslli_si128(b.m, 2))
1182   Записывает в value значение _mm_add_epi32(value, _mm_bslli_si128(a.m, 3))
1183   Возвращает vint4(value)
1184   Ветка препроцессора — #else
1185     Объявляет — __m128i value = r.m;
1186     Записывает в value значение _mm_add_epi32(value, _mm_slli_epi32(g.m, 8))
1187     Записывает в value значение _mm_add_epi32(value, _mm_slli_epi32(b.m, 16))
1188     Записывает в value значение _mm_add_epi32(value, _mm_slli_epi32(a.m, 24))
1189     Возвращает vint4(value)
```

<a id="sym-2080502"></a>

## store_lanes_masked

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1198 · function

```
ASTCENC_SIMD_INLINE void store_lanes_masked(int * base,vint4 data,vmask4 mask)
```

AST · строки 1198–1225

```
1200 Ветка препроцессора — #if ASTCENC_AVX >= 2
1201   Вызывает _mm_maskstore_epi32(base, _mm_castps_si128(mask.m), data.m)
1202   Ветка препроцессора — #else
1205     Если (mask.lane<3>() != 0.0f)
1207       Вызывает store(data, base)
1209     Иначе
1209       Если (mask.lane<2>() != 0.0f)
1211         Записывает в base[0] значение data.lane<0>()
1212         Записывает в base[1] значение data.lane<1>()
1213         Записывает в base[2] значение data.lane<2>()
1215       Иначе
1215         Если (mask.lane<1>() != 0.0f)
1217           Записывает в base[0] значение data.lane<0>()
1218           Записывает в base[1] значение data.lane<1>()
1220         Иначе
1220           Если (mask.lane<0>() != 0.0f)
1222             Записывает в base[0] значение data.lane<0>()
```

<a id="sym-2080503"></a>

## dot_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1234 · function

```
ASTCENC_SIMD_INLINE float dot_s(vfloat4 a,vfloat4 b)
```

AST · строки 1234–1237

```
1236 Возвращает _mm_cvtss_f32(_mm_dp_ps(a.m, b.m, 0xFF))
```

<a id="sym-2080504"></a>

## dot

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1242 · function

```
ASTCENC_SIMD_INLINE vfloat4 dot(vfloat4 a,vfloat4 b)
```

AST · строки 1242–1245

```
1244 Возвращает vfloat4(_mm_dp_ps(a.m, b.m, 0xFF))
```

<a id="sym-2080505"></a>

## dot3_s

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1250 · function

```
ASTCENC_SIMD_INLINE float dot3_s(vfloat4 a,vfloat4 b)
```

AST · строки 1250–1253

```
1252 Возвращает _mm_cvtss_f32(_mm_dp_ps(a.m, b.m, 0x77))
```

<a id="sym-2080506"></a>

## dot3

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1258 · function

```
ASTCENC_SIMD_INLINE vfloat4 dot3(vfloat4 a,vfloat4 b)
```

AST · строки 1258–1261

```
1260 Возвращает vfloat4(_mm_dp_ps(a.m, b.m, 0x77))
```

<a id="sym-2080507"></a>

## popcount

Source/ThirdParty/astcenc/4.2.0/Source/astcenc_vecmathlib_sse_4.h, строка 1276 · function

```
ASTCENC_SIMD_INLINE int popcount(uint64_t v)
```

AST · строки 1276–1279

```
1278 Возвращает static_cast<int>(_mm_popcnt_u64(v))
```

<a id="sym-2080508"></a>

## load_ncimage

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 109 · prototype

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

<a id="sym-2080509"></a>

## load_png_with_wuffs

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 125 · prototype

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

<a id="sym-2080510"></a>

## store_ncimage

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 140 · prototype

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

<a id="sym-2080511"></a>

## get_output_filename_enforced_bitness

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 156 · prototype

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

<a id="sym-2080512"></a>

## alloc_image

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 171 · prototype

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

<a id="sym-2080513"></a>

## free_image

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 182 · prototype

```
void free_image(astcenc_image * img)
```

Комментарий исходника

```
@brief Free an image.

@param img   The image to free.
```

<a id="sym-2080514"></a>

## determine_image_components

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 192 · prototype

```
int determine_image_components(const astcenc_image * img)
```

Комментарий исходника

```
@brief Determine the number of active components in an image.

@param img   The image to analyze.

@return The number of active components in the image.
```

<a id="sym-2080515"></a>

## load_cimage

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 203 · prototype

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

<a id="sym-2080516"></a>

## store_cimage

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 215 · prototype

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

<a id="sym-2080517"></a>

## load_ktx_compressed_image

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 228 · prototype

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

<a id="sym-2080518"></a>

## store_ktx_compressed_image

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 242 · prototype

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

<a id="sym-2080519"></a>

## astc_img_from_floatx4_array

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 257 · prototype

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

<a id="sym-2080520"></a>

## astc_img_from_unorm8x4_array

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 273 · prototype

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

<a id="sym-2080521"></a>

## floatx4_array_from_astc_img

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 289 · prototype

```
float * floatx4_array_from_astc_img(const astcenc_image * img,bool y_flip)
```

Комментарий исходника

```
@brief Create a flattened RGBA FLOAT32 data array from an image structure.

The returned data array is allocated with @c new[] and must be freed with a @c delete[] call.

@param img      The input image.
@param y_flip   Should the data in the array be Y flipped?

@return The data array.
```

<a id="sym-2080522"></a>

## unorm8x4_array_from_astc_img

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 303 · prototype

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

<a id="sym-2080523"></a>

## astcenc_print_header

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 314 · prototype

```
void astcenc_print_header()
```

Комментарий исходника

```
@brief Print the tool copyright and version header to stdout.
```

<a id="sym-2080524"></a>

## astcenc_print_shorthelp

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 319 · prototype

```
void astcenc_print_shorthelp()
```

Комментарий исходника

```
@brief Print the tool copyright, version, and short-form help to stdout.
```

<a id="sym-2080525"></a>

## astcenc_print_longhelp

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 324 · prototype

```
void astcenc_print_longhelp()
```

Комментарий исходника

```
@brief Print the tool copyright, version, and long-form help to stdout.
```

<a id="sym-2080526"></a>

## compute_error_metrics

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 337 · prototype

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

<a id="sym-2080527"></a>

## get_time

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 351 · prototype

```
double get_time()
```

Комментарий исходника

```
@brief Get the current time.

@return The current time in seconds since arbitrary epoch.
```

<a id="sym-2080528"></a>

## get_cpu_count

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 358 · prototype

```
int get_cpu_count()
```

Комментарий исходника

```
@brief Get the number of CPU cores.

@return The number of online or onlineable CPU cores in the system.
```

<a id="sym-2080529"></a>

## launch_threads

Source/ThirdParty/astcenc/4.2.0/Source/astcenccli_internal.h, строка 371 · prototype

```
void launch_threads(int thread_count,void (* func)(int,int,void *),void * payload)
```

Комментарий исходника

```
@brief Launch N worker threads and wait for them to complete.

All threads run the same thread function, and have the same thread payload, but are given a
unique thread ID (0 .. N-1) as a parameter to the run function to allow thread-specific behavior.

|* @param thread_count The number of threads to spawn.
@param func         The function to execute. Must have the signature:
                    void (int thread_count, int thread_id, void* payload)
@param payload      Pointer to an opaque thread payload object.
```

<a id="sym-2080530"></a>

## stbi_load_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 420 · prototype

```
STBIDEF stbi_uc * stbi_load_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080651)

<a id="sym-2080531"></a>

## stbi_load_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 421 · prototype

```
STBIDEF stbi_uc * stbi_load_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080652)

<a id="sym-2080532"></a>

## stbi_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 424 · prototype

```
STBIDEF stbi_uc * stbi_load(char const * filename,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080645)

<a id="sym-2080533"></a>

## stbi_load_from_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 425 · prototype

```
STBIDEF stbi_uc * stbi_load_from_file(FILE * f,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080646)

<a id="sym-2080534"></a>

## stbi_load_gif_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 430 · prototype

```
STBIDEF stbi_uc * stbi_load_gif_from_memory(stbi_uc const * buffer,int len,int ** delays,int * x,int * y,int * z,int * comp,int req_comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080653)

<a id="sym-2080535"></a>

## stbi_convert_wchar_to_utf8

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 434 · prototype

```
STBIDEF int stbi_convert_wchar_to_utf8(char * buffer,size_t bufferlen,const wchar_t * input)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080643)

<a id="sym-2080536"></a>

## stbi_load_16_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 442 · prototype

```
STBIDEF stbi_us * stbi_load_16_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080649)

<a id="sym-2080537"></a>

## stbi_load_16_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 443 · prototype

```
STBIDEF stbi_us * stbi_load_16_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080650)

<a id="sym-2080538"></a>

## stbi_load_16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 446 · prototype

```
STBIDEF stbi_us * stbi_load_16(char const * filename,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080648)

<a id="sym-2080539"></a>

## stbi_load_from_file_16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 447 · prototype

```
STBIDEF stbi_us * stbi_load_from_file_16(FILE * f,int * x,int * y,int * channels_in_file,int desired_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2080540"></a>

## stbi_loadf_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 455 · prototype

```
STBIDEF float * stbi_loadf_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080655)

<a id="sym-2080541"></a>

## stbi_loadf_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 456 · prototype

```
STBIDEF float * stbi_loadf_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080656)

<a id="sym-2080542"></a>

## stbi_loadf

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 459 · prototype

```
STBIDEF float * stbi_loadf(char const * filename,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080657)

<a id="sym-2080543"></a>

## stbi_loadf_from_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 460 · prototype

```
STBIDEF float * stbi_loadf_from_file(FILE * f,int * x,int * y,int * channels_in_file,int desired_channels)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080658)

<a id="sym-2080544"></a>

## stbi_hdr_to_ldr_gamma

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 465 · prototype

```
STBIDEF void stbi_hdr_to_ldr_gamma(float gamma)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080665)

<a id="sym-2080545"></a>

## stbi_hdr_to_ldr_scale

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 466 · prototype

```
STBIDEF void stbi_hdr_to_ldr_scale(float scale)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080666)

<a id="sym-2080546"></a>

## stbi_ldr_to_hdr_gamma

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 470 · prototype

```
STBIDEF void stbi_ldr_to_hdr_gamma(float gamma)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080663)

<a id="sym-2080547"></a>

## stbi_ldr_to_hdr_scale

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 471 · prototype

```
STBIDEF void stbi_ldr_to_hdr_scale(float scale)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080664)

<a id="sym-2080548"></a>

## stbi_is_hdr_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 475 · prototype

```
STBIDEF int stbi_is_hdr_from_callbacks(stbi_io_callbacks const * clbk,void * user)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080662)

Комментарий исходника

```
stbi_is_hdr is always defined, but always returns false if STBI_NO_HDR
```

<a id="sym-2080549"></a>

## stbi_is_hdr_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 476 · prototype

```
STBIDEF int stbi_is_hdr_from_memory(stbi_uc const * buffer,int len)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080659)

<a id="sym-2080550"></a>

## stbi_is_hdr

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 478 · prototype

```
STBIDEF int stbi_is_hdr(char const * filename)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080660)

<a id="sym-2080551"></a>

## stbi_is_hdr_from_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 479 · prototype

```
STBIDEF int stbi_is_hdr_from_file(FILE * f)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080661)

<a id="sym-2080552"></a>

## stbi_failure_reason

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 485 · prototype

```
STBIDEF const char * stbi_failure_reason(void)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080617)

Комментарий исходника

```
get a VERY brief reason for failure
on most compilers (and ALL modern mainstream compilers) this is threadsafe
```

<a id="sym-2080553"></a>

## stbi_image_free

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 488 · prototype

```
STBIDEF void stbi_image_free(void * retval_from_stbi_load)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080628)

Комментарий исходника

```
free the loaded image -- this is just free()
```

<a id="sym-2080554"></a>

## stbi_info_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 491 · prototype

```
STBIDEF int stbi_info_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080824)

Комментарий исходника

```
get image dimensions & components without fully decoding
```

<a id="sym-2080555"></a>

## stbi_info_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 492 · prototype

```
STBIDEF int stbi_info_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080825)

<a id="sym-2080556"></a>

## stbi_is_16_bit_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 493 · prototype

```
STBIDEF int stbi_is_16_bit_from_memory(stbi_uc const * buffer,int len)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080826)

<a id="sym-2080557"></a>

## stbi_is_16_bit_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 494 · prototype

```
STBIDEF int stbi_is_16_bit_from_callbacks(stbi_io_callbacks const * clbk,void * user)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080827)

<a id="sym-2080558"></a>

## stbi_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 497 · prototype

```
STBIDEF int stbi_info(char const * filename,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080820)

<a id="sym-2080559"></a>

## stbi_info_from_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 498 · prototype

```
STBIDEF int stbi_info_from_file(FILE * f,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080821)

<a id="sym-2080560"></a>

## stbi_is_16_bit

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 499 · prototype

```
STBIDEF int stbi_is_16_bit(char const * filename)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080822)

<a id="sym-2080561"></a>

## stbi_is_16_bit_from_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 500 · prototype

```
STBIDEF int stbi_is_16_bit_from_file(FILE * f)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080823)

<a id="sym-2080562"></a>

## stbi_set_unpremultiply_on_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 508 · prototype

```
STBIDEF void stbi_set_unpremultiply_on_load(int flag_true_if_should_unpremultiply)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080753)

Комментарий исходника

```
for image formats that explicitly notate that they have premultiplied alpha,
we just return the colors as stored in the file. set this flag to force
unpremultiplication. results are undefined if the unpremultiply overflow.
```

<a id="sym-2080563"></a>

## stbi_convert_iphone_png_to_rgb

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 512 · prototype

```
STBIDEF void stbi_convert_iphone_png_to_rgb(int flag_true_if_should_convert)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080754)

Комментарий исходника

```
indicate whether we should process iphone images back to canonical format,
or just pass them through "as-is"
```

<a id="sym-2080564"></a>

## stbi_set_flip_vertically_on_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 515 · prototype

```
STBIDEF void stbi_set_flip_vertically_on_load(int flag_true_if_should_flip)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080631)

Комментарий исходника

```
flip the image vertically, so the first pixel in the output array is the bottom left
```

<a id="sym-2080565"></a>

## stbi_set_unpremultiply_on_load_thread

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 520 · prototype

```
STBIDEF void stbi_set_unpremultiply_on_load_thread(int flag_true_if_should_unpremultiply)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081429)

Комментарий исходника

```
as above, but only applies to images loaded on the thread that calls the function
this function is only available if your compiler supports thread-local variables;
calling it will fail to link if your compiler doesn't
```

<a id="sym-2080566"></a>

## stbi_convert_iphone_png_to_rgb_thread

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 521 · prototype

```
STBIDEF void stbi_convert_iphone_png_to_rgb_thread(int flag_true_if_should_convert)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080756)

<a id="sym-2080567"></a>

## stbi_set_flip_vertically_on_load_thread

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 522 · prototype

```
STBIDEF void stbi_set_flip_vertically_on_load_thread(int flag_true_if_should_flip)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080632)

<a id="sym-2080568"></a>

## stbi_zlib_decode_malloc_guesssize

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 526 · prototype

```
STBIDEF char * stbi_zlib_decode_malloc_guesssize(const char * buffer,int len,int initial_size,int * outlen)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080739)

<a id="sym-2080569"></a>

## stbi_zlib_decode_malloc_guesssize_headerflag

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 527 · prototype

```
STBIDEF char * stbi_zlib_decode_malloc_guesssize_headerflag(const char * buffer,int len,int initial_size,int * outlen,int parse_header)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080741)

<a id="sym-2080570"></a>

## stbi_zlib_decode_malloc

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 528 · prototype

```
STBIDEF char * stbi_zlib_decode_malloc(const char * buffer,int len,int * outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2080571"></a>

## stbi_zlib_decode_buffer

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 529 · prototype

```
STBIDEF int stbi_zlib_decode_buffer(char * obuffer,int olen,const char * ibuffer,int ilen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2080572"></a>

## stbi_zlib_decode_noheader_malloc

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 531 · prototype

```
STBIDEF char * stbi_zlib_decode_noheader_malloc(const char * buffer,int len,int * outlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2080573"></a>

## stbi_zlib_decode_noheader_buffer

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 532 · prototype

```
STBIDEF int stbi_zlib_decode_noheader_buffer(char * obuffer,int olen,const char * ibuffer,int ilen)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080744)

<a id="sym-2080574"></a>

## stbi__cpuid3

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 729 · function

```
int stbi__cpuid3(void)
```

AST · строки 729–734

```
731 Объявляет — int info[4];
732 Вызывает __cpuid(info,1)
733 Возвращает info[3]
```

<a id="sym-2080575"></a>

## stbi__cpuid3

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 736 · function

```
int stbi__cpuid3(void)
```

AST с фрагментами · строки 736–745

```
738 Объявляет — int res;
739 Фрагмент с неоднозначным синтаксисом — __asm
740 Объявляет — mov eax,1 cpuid mov res,edx
744 Возвращает res
```

<a id="sym-2080576"></a>

## stbi__sse2_available

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 751 · function

```
int stbi__sse2_available(void)
```

AST · строки 751–755

```
753 Объявляет — int info3 = stbi__cpuid3();
754 Возвращает ((info3 >> 26) & 1) != 0
```

<a id="sym-2080577"></a>

## stbi__sse2_available

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 762 · function

```
int stbi__sse2_available(void)
```

AST · строки 762–768

```
767 Возвращает 1
```

<a id="sym-2080578"></a>

## stbi__refill_buffer

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 820 · prototype

```
void stbi__refill_buffer(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080667)

<a id="sym-2080579"></a>

## stbi__start_mem

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 823 · function

```
void stbi__start_mem(stbi__context * s,stbi_uc const * buffer,int len)
```

AST · строки 823–830

```
825 Записывает в s->io.read значение NULL
826 Записывает в s->read_from_callbacks значение 0
827 Записывает в s->callback_already_read значение 0
828 Записывает в s->img_buffer значение s->img_buffer_original = (stbi_uc *) buffer
829 Записывает в s->img_buffer_end значение s->img_buffer_original_end = (stbi_uc *) buffer+len
```

<a id="sym-2080580"></a>

## stbi__start_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 833 · function

```
void stbi__start_callbacks(stbi__context * s,stbi_io_callbacks * c,void * user)
```

AST · строки 833–843

```
835 Записывает в s->io значение *c
836 Записывает в s->io_user_data значение user
837 Записывает в s->buflen значение sizeof(s->buffer_start)
838 Записывает в s->read_from_callbacks значение 1
839 Записывает в s->callback_already_read значение 0
840 Записывает в s->img_buffer значение s->img_buffer_original = s->buffer_start
841 Вызывает stbi__refill_buffer(s)
842 Записывает в s->img_buffer_original_end значение s->img_buffer_end
```

<a id="sym-2080581"></a>

## stbi__stdio_read

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 847 · function

```
int stbi__stdio_read(void * user,char * data,int size)
```

AST · строки 847–850

```
849 Возвращает (int) fread(data,1,size,(FILE*) user)
```

<a id="sym-2080582"></a>

## stbi__stdio_skip

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 852 · function

```
void stbi__stdio_skip(void * user,int n)
```

AST · строки 852–860

```
854 Объявляет — int ch;
855 Вызывает fseek((FILE*) user, n, SEEK_CUR)
856 Записывает в ch значение fgetc((FILE*) user)
857 Если (ch != EOF)
858   Вызывает ungetc(ch, (FILE *) user)
```

<a id="sym-2080583"></a>

## stbi__stdio_eof

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 862 · function

```
int stbi__stdio_eof(void * user)
```

AST · строки 862–865

```
864 Возвращает feof((FILE*) user) || ferror((FILE *) user)
```

<a id="sym-2080584"></a>

## stbi__start_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 874 · function

```
void stbi__start_file(stbi__context * s,FILE * f)
```

AST · строки 874–877

```
876 Вызывает stbi__start_callbacks(s, &stbi__stdio_callbacks, (void *) f)
```

<a id="sym-2080585"></a>

## stbi__rewind

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 883 · function

```
void stbi__rewind(stbi__context * s)
```

AST · строки 883–890

```
888 Записывает в s->img_buffer значение s->img_buffer_original
889 Записывает в s->img_buffer_end значение s->img_buffer_original_end
```

<a id="sym-2080586"></a>

## stbi__jpeg_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 906 · prototype

```
int stbi__jpeg_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080720)

<a id="sym-2080587"></a>

## stbi__jpeg_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 907 · prototype

```
void * stbi__jpeg_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080719)

<a id="sym-2080588"></a>

## stbi__jpeg_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 908 · prototype

```
int stbi__jpeg_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080722)

<a id="sym-2080589"></a>

## stbi__png_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 912 · prototype

```
int stbi__png_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080761)

<a id="sym-2080590"></a>

## stbi__png_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 913 · prototype

```
void * stbi__png_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080760)

<a id="sym-2080591"></a>

## stbi__png_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 914 · prototype

```
int stbi__png_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080763)

<a id="sym-2080592"></a>

## stbi__png_is16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 915 · prototype

```
int stbi__png_is16(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080764)

<a id="sym-2080593"></a>

## stbi__bmp_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 919 · prototype

```
int stbi__bmp_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080766)

<a id="sym-2080594"></a>

## stbi__bmp_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 920 · prototype

```
void * stbi__bmp_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080772)

<a id="sym-2080595"></a>

## stbi__bmp_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 921 · prototype

```
int stbi__bmp_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080806)

<a id="sym-2080596"></a>

## stbi__tga_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 925 · prototype

```
int stbi__tga_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080775)

<a id="sym-2080597"></a>

## stbi__tga_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 926 · prototype

```
void * stbi__tga_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080777)

<a id="sym-2080598"></a>

## stbi__tga_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 927 · prototype

```
int stbi__tga_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080774)

<a id="sym-2080599"></a>

## stbi__psd_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 931 · prototype

```
int stbi__psd_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080778)

<a id="sym-2080600"></a>

## stbi__psd_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 932 · prototype

```
void * stbi__psd_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri,int bpc)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080780)

<a id="sym-2080601"></a>

## stbi__psd_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 933 · prototype

```
int stbi__psd_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080807)

<a id="sym-2080602"></a>

## stbi__psd_is16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 934 · prototype

```
int stbi__psd_is16(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080808)

<a id="sym-2080603"></a>

## stbi__hdr_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 938 · prototype

```
int stbi__hdr_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080801)

<a id="sym-2080604"></a>

## stbi__hdr_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 939 · prototype

```
float * stbi__hdr_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080804)

<a id="sym-2080605"></a>

## stbi__hdr_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 940 · prototype

```
int stbi__hdr_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080805)

<a id="sym-2080606"></a>

## stbi__pic_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 944 · prototype

```
int stbi__pic_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080787)

<a id="sym-2080607"></a>

## stbi__pic_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 945 · prototype

```
void * stbi__pic_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080786)

<a id="sym-2080608"></a>

## stbi__pic_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 946 · prototype

```
int stbi__pic_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080809)

<a id="sym-2080609"></a>

## stbi__gif_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 950 · prototype

```
int stbi__gif_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080789)

<a id="sym-2080610"></a>

## stbi__gif_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 951 · prototype

```
void * stbi__gif_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080798)

<a id="sym-2080611"></a>

## stbi__load_gif_main

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 952 · prototype

```
void * stbi__load_gif_main(stbi__context * s,int ** delays,int * x,int * y,int * z,int * comp,int req_comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080797)

<a id="sym-2080612"></a>

## stbi__gif_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 953 · prototype

```
int stbi__gif_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080799)

<a id="sym-2080613"></a>

## stbi__pnm_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 957 · prototype

```
int stbi__pnm_test(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080810)

<a id="sym-2080614"></a>

## stbi__pnm_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 958 · prototype

```
void * stbi__pnm_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080811)

<a id="sym-2080615"></a>

## stbi__pnm_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 959 · prototype

```
int stbi__pnm_info(stbi__context * s,int * x,int * y,int * comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080816)

<a id="sym-2080616"></a>

## stbi__pnm_is16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 960 · prototype

```
int stbi__pnm_is16(stbi__context * s)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080817)

<a id="sym-2080617"></a>

## stbi_failure_reason

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 969 · function

```
STBIDEF const char * stbi_failure_reason(void)
```

AST · строки 969–972

```
971 Возвращает stbi__g_failure_reason
```

<a id="sym-2080618"></a>

## stbi__err

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 975 · function

```
int stbi__err(const char * str)
```

AST · строки 975–979

```
977 Записывает в stbi__g_failure_reason значение str
978 Возвращает 0
```

<a id="sym-2080619"></a>

## stbi__malloc

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 982 · function

```
void * stbi__malloc(size_t size)
```

Возвращает результат STBI_MALLOC с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 982–985

```
984 Возвращает STBI_MALLOC(size)
```

<a id="sym-2080620"></a>

## stbi__addsizes_valid

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 999 · function

```
int stbi__addsizes_valid(int a,int b)
```

AST · строки 999–1007

```
1001 Если (b < 0)
1001   Возвращает 0
1006 Возвращает a <= INT_MAX - b
```

<a id="sym-2080621"></a>

## stbi__mul2sizes_valid

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1011 · function

```
int stbi__mul2sizes_valid(int a,int b)
```

AST · строки 1011–1017

```
1013 Если (a < 0 || b < 0)
1013   Возвращает 0
1014 Если (b == 0)
1014   Возвращает 1
1016 Возвращает a <= INT_MAX/b
```

<a id="sym-2080622"></a>

## stbi__mad2sizes_valid

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1021 · function

```
int stbi__mad2sizes_valid(int a,int b,int add)
```

AST · строки 1021–1024

```
1023 Возвращает stbi__mul2sizes_valid(a, b) && stbi__addsizes_valid(a*b, add)
```

<a id="sym-2080623"></a>

## stbi__mad3sizes_valid

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1028 · function

```
int stbi__mad3sizes_valid(int a,int b,int c,int add)
```

AST · строки 1028–1032

```
1030 Возвращает stbi__mul2sizes_valid(a, b) && stbi__mul2sizes_valid(a*b, c) && stbi__addsizes_valid(a*b*c, add)
```

<a id="sym-2080624"></a>

## stbi__mad4sizes_valid

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1036 · function

```
int stbi__mad4sizes_valid(int a,int b,int c,int d,int add)
```

AST · строки 1036–1040

```
1038 Возвращает stbi__mul2sizes_valid(a, b) && stbi__mul2sizes_valid(a*b, c) && stbi__mul2sizes_valid(a*b*c, d) && stbi__addsizes_valid(a*b*c*d, add)
```

<a id="sym-2080625"></a>

## stbi__malloc_mad2

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1045 · function

```
void * stbi__malloc_mad2(int a,int b,int add)
```

AST · строки 1045–1049

```
1047 Если (!stbi__mad2sizes_valid(a, b, add))
1047   Возвращает NULL
1048 Возвращает stbi__malloc(a*b + add)
```

<a id="sym-2080626"></a>

## stbi__malloc_mad3

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1052 · function

```
void * stbi__malloc_mad3(int a,int b,int c,int add)
```

AST · строки 1052–1056

```
1054 Если (!stbi__mad3sizes_valid(a, b, c, add))
1054   Возвращает NULL
1055 Возвращает stbi__malloc(a*b*c + add)
```

<a id="sym-2080627"></a>

## stbi__malloc_mad4

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1059 · function

```
void * stbi__malloc_mad4(int a,int b,int c,int d,int add)
```

AST · строки 1059–1063

```
1061 Если (!stbi__mad4sizes_valid(a, b, c, d, add))
1061   Возвращает NULL
1062 Возвращает stbi__malloc(a*b*c*d + add)
```

<a id="sym-2080628"></a>

## stbi_image_free

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1081 · function

```
STBIDEF void stbi_image_free(void * retval_from_stbi_load)
```

Передаёт управление STBI_FREE с аргументами retval_from_stbi_load. Сам вызов записан как отдельная инструкция.

AST · строки 1081–1084

```
1083 Вызывает STBI_FREE(retval_from_stbi_load)
```

<a id="sym-2080629"></a>

## stbi__ldr_to_hdr

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1087 · prototype

```
float * stbi__ldr_to_hdr(stbi_uc * data,int x,int y,int comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080680)

<a id="sym-2080630"></a>

## stbi__hdr_to_ldr

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1091 · prototype

```
stbi_uc * stbi__hdr_to_ldr(float * data,int x,int y,int comp)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080681)

<a id="sym-2080631"></a>

## stbi_set_flip_vertically_on_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1096 · function

```
STBIDEF void stbi_set_flip_vertically_on_load(int flag_true_if_should_flip)
```

Выполняет присваивание stbi__vertically_flip_on_load_global из flag_true_if_should_flip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1096–1099

```
1098 Записывает в stbi__vertically_flip_on_load_global значение flag_true_if_should_flip
```

<a id="sym-2080632"></a>

## stbi_set_flip_vertically_on_load_thread

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1106 · function

```
STBIDEF void stbi_set_flip_vertically_on_load_thread(int flag_true_if_should_flip)
```

AST · строки 1106–1110

```
1108 Записывает в stbi__vertically_flip_on_load_local значение flag_true_if_should_flip
1109 Записывает в stbi__vertically_flip_on_load_set значение 1
```

<a id="sym-2080633"></a>

## stbi__load_main

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1117 · function

```
void * stbi__load_main(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri,int bpc)
```

AST · строки 1117–1168

```
1119 Вызывает memset(ri, 0, sizeof(*ri))
1120 Записывает в ri->bits_per_channel значение 8
1121 Записывает в ri->channel_order значение STBI_ORDER_RGB
1122 Записывает в ri->num_channels значение 0
1126 Ветка препроцессора — #ifndef STBI_NO_PNG
1127   Если (stbi__png_test(s))
1127     Возвращает stbi__png_load(s,x,y,comp,req_comp, ri)
1129 Ветка препроцессора — #ifndef STBI_NO_BMP
1130   Если (stbi__bmp_test(s))
1130     Возвращает stbi__bmp_load(s,x,y,comp,req_comp, ri)
1132 Ветка препроцессора — #ifndef STBI_NO_GIF
1133   Если (stbi__gif_test(s))
1133     Возвращает stbi__gif_load(s,x,y,comp,req_comp, ri)
1135 Ветка препроцессора — #ifndef STBI_NO_PSD
1136   Если (stbi__psd_test(s))
1136     Возвращает stbi__psd_load(s,x,y,comp,req_comp, ri, bpc)
1137   Ветка препроцессора — #else
1138     Вызывает STBI_NOTUSED(bpc)
1140 Ветка препроцессора — #ifndef STBI_NO_PIC
1141   Если (stbi__pic_test(s))
1141     Возвращает stbi__pic_load(s,x,y,comp,req_comp, ri)
1147 Ветка препроцессора — #ifndef STBI_NO_JPEG
1148   Если (stbi__jpeg_test(s))
1148     Возвращает stbi__jpeg_load(s,x,y,comp,req_comp, ri)
1150 Ветка препроцессора — #ifndef STBI_NO_PNM
1151   Если (stbi__pnm_test(s))
1151     Возвращает stbi__pnm_load(s,x,y,comp,req_comp, ri)
1154 Ветка препроцессора — #ifndef STBI_NO_HDR
1155   Если (stbi__hdr_test(s))
1156     Объявляет — float *hdr = stbi__hdr_load(s, x,y,comp,req_comp, ri);
1157     Возвращает stbi__hdr_to_ldr(hdr, *x, *y, req_comp ? req_comp : *comp)
1161 Ветка препроцессора — #ifndef STBI_NO_TGA
1163   Если (stbi__tga_test(s))
1164     Возвращает stbi__tga_load(s,x,y,comp,req_comp, ri)
1167 Возвращает stbi__errpuc("unknown image type", "Image not of any known type, or corrupt")
```

<a id="sym-2080634"></a>

## stbi__convert_16_to_8

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1170 · function

```
stbi_uc * stbi__convert_16_to_8(stbi__uint16 * orig,int w,int h,int channels)
```

AST · строки 1170–1184

```
1172 Объявляет — int i;
1173 Объявляет — int img_len = w * h * channels;
1174 Объявляет — stbi_uc *reduced;
1176 Записывает в reduced значение (stbi_uc *) stbi__malloc(img_len)
1177 Если (reduced == NULL)
1177   Возвращает stbi__errpuc("outofmem", "Out of memory")
1179 Цикл — for (i = 0; i < img_len; ++i)
1180   Записывает в reduced[i] значение (stbi_uc)((orig[i] >> 8) & 0xFF)
1182 Вызывает STBI_FREE(orig)
1183 Возвращает reduced
```

<a id="sym-2080635"></a>

## stbi__convert_8_to_16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1186 · function

```
stbi__uint16 * stbi__convert_8_to_16(stbi_uc * orig,int w,int h,int channels)
```

AST · строки 1186–1200

```
1188 Объявляет — int i;
1189 Объявляет — int img_len = w * h * channels;
1190 Объявляет — stbi__uint16 *enlarged;
1192 Записывает в enlarged значение (stbi__uint16 *) stbi__malloc(img_len*2)
1193 Если (enlarged == NULL)
1193   Возвращает (stbi__uint16 *) stbi__errpuc("outofmem", "Out of memory")
1195 Цикл — for (i = 0; i < img_len; ++i)
1196   Записывает в enlarged[i] значение (stbi__uint16)((orig[i] << 8) + orig[i])
1198 Вызывает STBI_FREE(orig)
1199 Возвращает enlarged
```

<a id="sym-2080636"></a>

## stbi__vertical_flip

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1202 · function

```
void stbi__vertical_flip(void * image,int w,int h,int bytes_per_pixel)
```

AST · строки 1202–1224

```
1204 Объявляет — int row;
1205 Объявляет — size_t bytes_per_row = (size_t)w * bytes_per_pixel;
1206 Объявляет — stbi_uc temp[2048];
1207 Объявляет — stbi_uc *bytes = (stbi_uc *)image;
1209 Цикл — for (row = 0; row < (h>>1); row++)
1210   Объявляет — stbi_uc *row0 = bytes + row*bytes_per_row;
1211   Объявляет — stbi_uc *row1 = bytes + (h - row - 1)*bytes_per_row;
1213   Объявляет — size_t bytes_left = bytes_per_row;
1214   Цикл с условием — while (bytes_left)
1215     Объявляет — size_t bytes_copy = (bytes_left < sizeof(temp)) ? bytes_left : sizeof(temp);
1216     Вызывает memcpy(temp, row0, bytes_copy)
1217     Вызывает memcpy(row0, row1, bytes_copy)
1218     Вызывает memcpy(row1, temp, bytes_copy)
1219     Обновляет row0 операцией += с bytes_copy
1220     Обновляет row1 операцией += с bytes_copy
1221     Обновляет bytes_left операцией -= с bytes_copy
```

<a id="sym-2080637"></a>

## stbi__vertical_flip_slices

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1227 · function

```
void stbi__vertical_flip_slices(void * image,int w,int h,int z,int bytes_per_pixel)
```

AST · строки 1227–1237

```
1229 Объявляет — int slice;
1230 Объявляет — int slice_size = w * h * bytes_per_pixel;
1232 Объявляет — stbi_uc *bytes = (stbi_uc *)image;
1233 Цикл — for (slice = 0; slice < z; ++slice)
1234   Вызывает stbi__vertical_flip(bytes, w, h, bytes_per_pixel)
1235   Обновляет bytes операцией += с slice_size
```

<a id="sym-2080638"></a>

## stbi__load_and_postprocess_8bit

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1240 · function

```
unsigned char * stbi__load_and_postprocess_8bit(stbi__context * s,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1240–1264

```
1242 Объявляет — stbi__result_info ri;
1243 Объявляет — void *result = stbi__load_main(s, x, y, comp, req_comp, &ri, 8);
1245 Если (result == NULL)
1246   Возвращает NULL
1249 Вызывает STBI_ASSERT(ri.bits_per_channel == 8 || ri.bits_per_channel == 16)
1251 Если (ri.bits_per_channel != 8)
1252   Записывает в result значение stbi__convert_16_to_8((stbi__uint16 *) result, *x, *y, req_comp == 0 ? *comp : req_comp)
1253   Записывает в ri.bits_per_channel значение 8
1258 Если (stbi__vertically_flip_on_load)
1259   Объявляет — int channels = req_comp ? req_comp : *comp;
1260   Вызывает stbi__vertical_flip(result, *x, *y, channels * sizeof(stbi_uc))
1263 Возвращает (unsigned char *) result
```

<a id="sym-2080639"></a>

## stbi__load_and_postprocess_16bit

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1266 · function

```
stbi__uint16 * stbi__load_and_postprocess_16bit(stbi__context * s,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1266–1291

```
1268 Объявляет — stbi__result_info ri;
1269 Объявляет — void *result = stbi__load_main(s, x, y, comp, req_comp, &ri, 16);
1271 Если (result == NULL)
1272   Возвращает NULL
1275 Вызывает STBI_ASSERT(ri.bits_per_channel == 8 || ri.bits_per_channel == 16)
1277 Если (ri.bits_per_channel != 16)
1278   Записывает в result значение stbi__convert_8_to_16((stbi_uc *) result, *x, *y, req_comp == 0 ? *comp : req_comp)
1279   Записывает в ri.bits_per_channel значение 16
1285 Если (stbi__vertically_flip_on_load)
1286   Объявляет — int channels = req_comp ? req_comp : *comp;
1287   Вызывает stbi__vertical_flip(result, *x, *y, channels * sizeof(stbi__uint16))
1290 Возвращает (stbi__uint16 *) result
```

<a id="sym-2080640"></a>

## stbi__float_postprocess

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1294 · function

```
void stbi__float_postprocess(float * result,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1294–1300

```
1296 Если (stbi__vertically_flip_on_load && result != NULL)
1297   Объявляет — int channels = req_comp ? req_comp : *comp;
1298   Вызывает stbi__vertical_flip(result, *x, *y, channels * sizeof(float))
```

<a id="sym-2080641"></a>

## MultiByteToWideChar

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1306 · prototype

```
STBI_EXTERN int __stdcall MultiByteToWideChar(unsigned int cp,unsigned long flags,const char * str,int cbmb,wchar_t * widestr,int cchwide)
```

Реализация для этой записи пока не установлена.

<a id="sym-2080642"></a>

## WideCharToMultiByte

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1307 · prototype

```
STBI_EXTERN int __stdcall WideCharToMultiByte(unsigned int cp,unsigned long flags,const wchar_t * widestr,int cchwide,char * str,int cbmb,const char * defchar,int * used_default)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1313](symbols-2081.md#sym-2080643) · [строка 300](symbols-2081.md#sym-2080845) · [строка 1331](symbols-2082.md#sym-2081316) · [строка 300](symbols-2082.md#sym-2081519)

<a id="sym-2080643"></a>

## stbi_convert_wchar_to_utf8

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1311 · function

```
STBIDEF int stbi_convert_wchar_to_utf8(char * buffer,size_t bufferlen,const wchar_t * input)
```

AST · строки 1311–1314

```
1313 Возвращает WideCharToMultiByte(65001 /* UTF8 */, 0, input, -1, buffer, (int) bufferlen, NULL, NULL)
```

<a id="sym-2080644"></a>

## stbi__fopen

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1317 · function

```
FILE * stbi__fopen(char const * filename,char const * mode)
```

AST · строки 1317–1343

```
1319 Объявляет — FILE *f;
1320 Ветка препроцессора — #if defined(_WIN32) && defined(STBI_WINDOWS_UTF8)
1321   Объявляет — wchar_t wMode[64];
1322   Объявляет — wchar_t wFilename[1024];
1323   Если (0 == MultiByteToWideChar(65001 /* UTF8 */, 0, filename, -1, wFilename, sizeof(wFilename)/sizeof(*wFilename)))
1324     Возвращает 0
1326   Если (0 == MultiByteToWideChar(65001 /* UTF8 */, 0, mode, -1, wMode, sizeof(wMode)/sizeof(*wMode)))
1327     Возвращает 0
1329   Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER >= 1400
1330     Если (0 != _wfopen_s(&f, wFilename, wMode))
1331       Записывает в f значение 0
1332     Ветка препроцессора — #else
1333       Записывает в f значение _wfopen(wFilename, wMode)
1336   Ветка препроцессора — #elif defined(_MSC_VER) && _MSC_VER >= 1400
1337     Если (0 != fopen_s(&f, filename, mode))
1338       Записывает в f значение 0
1339     Ветка препроцессора — #else
1340       Записывает в f значение fopen(filename, mode)
1342 Возвращает f
```

<a id="sym-2080645"></a>

## stbi_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1346 · function

```
STBIDEF stbi_uc * stbi_load(char const * filename,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1346–1354

```
1348 Объявляет — FILE *f = stbi__fopen(filename, "rb");
1349 Объявляет — unsigned char *result;
1350 Если (!f)
1350   Возвращает stbi__errpuc("can't fopen", "Unable to open file")
1351 Записывает в result значение stbi_load_from_file(f,x,y,comp,req_comp)
1352 Вызывает fclose(f)
1353 Возвращает result
```

<a id="sym-2080646"></a>

## stbi_load_from_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1356 · function

```
STBIDEF stbi_uc * stbi_load_from_file(FILE * f,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1356–1367

```
1358 Объявляет — unsigned char *result;
1359 Объявляет — stbi__context s;
1360 Вызывает stbi__start_file(&s,f)
1361 Записывает в result значение stbi__load_and_postprocess_8bit(&s,x,y,comp,req_comp)
1362 Если (result)
1364   Вызывает fseek(f, - (int) (s.img_buffer_end - s.img_buffer), SEEK_CUR)
1366 Возвращает result
```

<a id="sym-2080647"></a>

## stbi_load_from_file_16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1369 · function

```
STBIDEF stbi__uint16 * stbi_load_from_file_16(FILE * f,int * x,int * y,int * comp,int req_comp)
```

Границы Ctags · строки 1369–1380

```
1371 Объявляет — stbi__uint16 *result;
1372 Объявляет — stbi__context s;
1373 Вызывает stbi__start_file(&s,f)
1374 Записывает в result значение stbi__load_and_postprocess_16bit(&s,x,y,comp,req_comp)
1375 Если (result)
1377   Вызывает fseek(f, - (int) (s.img_buffer_end - s.img_buffer), SEEK_CUR)
1379 Возвращает result
```

<a id="sym-2080648"></a>

## stbi_load_16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1382 · function

```
STBIDEF stbi_us * stbi_load_16(char const * filename,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1382–1390

```
1384 Объявляет — FILE *f = stbi__fopen(filename, "rb");
1385 Объявляет — stbi__uint16 *result;
1386 Если (!f)
1386   Возвращает (stbi_us *) stbi__errpuc("can't fopen", "Unable to open file")
1387 Записывает в result значение stbi_load_from_file_16(f,x,y,comp,req_comp)
1388 Вызывает fclose(f)
1389 Возвращает result
```

<a id="sym-2080649"></a>

## stbi_load_16_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1395 · function

```
STBIDEF stbi_us * stbi_load_16_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * channels_in_file,int desired_channels)
```

AST · строки 1395–1400

```
1397 Объявляет — stbi__context s;
1398 Вызывает stbi__start_mem(&s,buffer,len)
1399 Возвращает stbi__load_and_postprocess_16bit(&s,x,y,channels_in_file,desired_channels)
```

<a id="sym-2080650"></a>

## stbi_load_16_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1402 · function

```
STBIDEF stbi_us * stbi_load_16_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * channels_in_file,int desired_channels)
```

AST · строки 1402–1407

```
1404 Объявляет — stbi__context s;
1405 Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *)clbk, user)
1406 Возвращает stbi__load_and_postprocess_16bit(&s,x,y,channels_in_file,desired_channels)
```

<a id="sym-2080651"></a>

## stbi_load_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1409 · function

```
STBIDEF stbi_uc * stbi_load_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1409–1414

```
1411 Объявляет — stbi__context s;
1412 Вызывает stbi__start_mem(&s,buffer,len)
1413 Возвращает stbi__load_and_postprocess_8bit(&s,x,y,comp,req_comp)
```

<a id="sym-2080652"></a>

## stbi_load_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1416 · function

```
STBIDEF stbi_uc * stbi_load_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1416–1421

```
1418 Объявляет — stbi__context s;
1419 Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *) clbk, user)
1420 Возвращает stbi__load_and_postprocess_8bit(&s,x,y,comp,req_comp)
```

<a id="sym-2080653"></a>

## stbi_load_gif_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1424 · function

```
STBIDEF stbi_uc * stbi_load_gif_from_memory(stbi_uc const * buffer,int len,int ** delays,int * x,int * y,int * z,int * comp,int req_comp)
```

AST · строки 1424–1436

```
1426 Объявляет — unsigned char *result;
1427 Объявляет — stbi__context s;
1428 Вызывает stbi__start_mem(&s,buffer,len)
1430 Записывает в result значение (unsigned char*) stbi__load_gif_main(&s, delays, x, y, z, comp, req_comp)
1431 Если (stbi__vertically_flip_on_load)
1432   Вызывает stbi__vertical_flip_slices( result, *x, *y, *z, *comp )
1435 Возвращает result
```

<a id="sym-2080654"></a>

## stbi__loadf_main

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1440 · function

```
float * stbi__loadf_main(stbi__context * s,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1440–1456

```
1442 Объявляет — unsigned char *data;
1443 Ветка препроцессора — #ifndef STBI_NO_HDR
1444   Если (stbi__hdr_test(s))
1445     Объявляет — stbi__result_info ri;
1446     Объявляет — float *hdr_data = stbi__hdr_load(s,x,y,comp,req_comp, &ri);
1447     Если (hdr_data)
1448       Вызывает stbi__float_postprocess(hdr_data,x,y,comp,req_comp)
1449     Возвращает hdr_data
1452 Записывает в data значение stbi__load_and_postprocess_8bit(s, x, y, comp, req_comp)
1453 Если (data)
1454   Возвращает stbi__ldr_to_hdr(data, *x, *y, req_comp ? req_comp : *comp)
1455 Возвращает stbi__errpf("unknown image type", "Image not of any known type, or corrupt")
```

<a id="sym-2080655"></a>

## stbi_loadf_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1458 · function

```
STBIDEF float * stbi_loadf_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1458–1463

```
1460 Объявляет — stbi__context s;
1461 Вызывает stbi__start_mem(&s,buffer,len)
1462 Возвращает stbi__loadf_main(&s,x,y,comp,req_comp)
```

<a id="sym-2080656"></a>

## stbi_loadf_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1465 · function

```
STBIDEF float * stbi_loadf_from_callbacks(stbi_io_callbacks const * clbk,void * user,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1465–1470

```
1467 Объявляет — stbi__context s;
1468 Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *) clbk, user)
1469 Возвращает stbi__loadf_main(&s,x,y,comp,req_comp)
```

<a id="sym-2080657"></a>

## stbi_loadf

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1473 · function

```
STBIDEF float * stbi_loadf(char const * filename,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1473–1481

```
1475 Объявляет — float *result;
1476 Объявляет — FILE *f = stbi__fopen(filename, "rb");
1477 Если (!f)
1477   Возвращает stbi__errpf("can't fopen", "Unable to open file")
1478 Записывает в result значение stbi_loadf_from_file(f,x,y,comp,req_comp)
1479 Вызывает fclose(f)
1480 Возвращает result
```

<a id="sym-2080658"></a>

## stbi_loadf_from_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1483 · function

```
STBIDEF float * stbi_loadf_from_file(FILE * f,int * x,int * y,int * comp,int req_comp)
```

AST · строки 1483–1488

```
1485 Объявляет — stbi__context s;
1486 Вызывает stbi__start_file(&s,f)
1487 Возвращает stbi__loadf_main(&s,x,y,comp,req_comp)
```

<a id="sym-2080659"></a>

## stbi_is_hdr_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1497 · function

```
STBIDEF int stbi_is_hdr_from_memory(stbi_uc const * buffer,int len)
```

AST · строки 1497–1508

```
1499 Ветка препроцессора — #ifndef STBI_NO_HDR
1500   Объявляет — stbi__context s;
1501   Вызывает stbi__start_mem(&s,buffer,len)
1502   Возвращает stbi__hdr_test(&s)
1503   Ветка препроцессора — #else
1504     Вызывает STBI_NOTUSED(buffer)
1505     Вызывает STBI_NOTUSED(len)
1506     Возвращает 0
```

<a id="sym-2080660"></a>

## stbi_is_hdr

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1511 · function

```
STBIDEF int stbi_is_hdr(char const * filename)
```

AST · строки 1511–1520

```
1513 Объявляет — FILE *f = stbi__fopen(filename, "rb");
1514 Объявляет — int result=0;
1515 Если (f)
1516   Записывает в result значение stbi_is_hdr_from_file(f)
1517   Вызывает fclose(f)
1519 Возвращает result
```

<a id="sym-2080661"></a>

## stbi_is_hdr_from_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1522 · function

```
STBIDEF int stbi_is_hdr_from_file(FILE * f)
```

AST · строки 1522–1536

```
1524 Ветка препроцессора — #ifndef STBI_NO_HDR
1525   Объявляет — long pos = ftell(f);
1526   Объявляет — int res;
1527   Объявляет — stbi__context s;
1528   Вызывает stbi__start_file(&s,f)
1529   Записывает в res значение stbi__hdr_test(&s)
1530   Вызывает fseek(f, pos, SEEK_SET)
1531   Возвращает res
1532   Ветка препроцессора — #else
1533     Вызывает STBI_NOTUSED(f)
1534     Возвращает 0
```

<a id="sym-2080662"></a>

## stbi_is_hdr_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1539 · function

```
STBIDEF int stbi_is_hdr_from_callbacks(stbi_io_callbacks const * clbk,void * user)
```

AST · строки 1539–1550

```
1541 Ветка препроцессора — #ifndef STBI_NO_HDR
1542   Объявляет — stbi__context s;
1543   Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *) clbk, user)
1544   Возвращает stbi__hdr_test(&s)
1545   Ветка препроцессора — #else
1546     Вызывает STBI_NOTUSED(clbk)
1547     Вызывает STBI_NOTUSED(user)
1548     Возвращает 0
```

<a id="sym-2080663"></a>

## stbi_ldr_to_hdr_gamma

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1555 · function

```
STBIDEF void stbi_ldr_to_hdr_gamma(float gamma)
```

Выполняет присваивание stbi__l2h_gamma из gamma. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1555–1555

```
1555 Записывает в stbi__l2h_gamma значение gamma
```

<a id="sym-2080664"></a>

## stbi_ldr_to_hdr_scale

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1556 · function

```
STBIDEF void stbi_ldr_to_hdr_scale(float scale)
```

Выполняет присваивание stbi__l2h_scale из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1556–1556

```
1556 Записывает в stbi__l2h_scale значение scale
```

<a id="sym-2080665"></a>

## stbi_hdr_to_ldr_gamma

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1561 · function

```
STBIDEF void stbi_hdr_to_ldr_gamma(float gamma)
```

AST · строки 1561–1561

```
1561 Записывает в stbi__h2l_gamma_i значение 1/gamma
```

<a id="sym-2080666"></a>

## stbi_hdr_to_ldr_scale

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1562 · function

```
STBIDEF void stbi_hdr_to_ldr_scale(float scale)
```

AST · строки 1562–1562

```
1562 Записывает в stbi__h2l_scale_i значение 1/scale
```

<a id="sym-2080667"></a>

## stbi__refill_buffer

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1577 · function

```
void stbi__refill_buffer(stbi__context * s)
```

AST · строки 1577–1592

```
1579 Объявляет — int n = (s->io.read)(s->io_user_data,(char*)s->buffer_start,s->buflen);
1580 Обновляет s->callback_already_read операцией += с (int) (s->img_buffer - s->img_buffer_original)
1581 Если (n == 0)
1584   Записывает в s->read_from_callbacks значение 0
1585   Записывает в s->img_buffer значение s->buffer_start
1586   Записывает в s->img_buffer_end значение s->buffer_start+1
1587   Записывает в *s->img_buffer значение 0
1588 Иначе
1589   Записывает в s->img_buffer значение s->buffer_start
1590   Записывает в s->img_buffer_end значение s->buffer_start + n
```

<a id="sym-2080668"></a>

## stbi__get8

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1594 · function

```
stbi_inline stbi_uc stbi__get8(stbi__context * s)
```

AST · строки 1594–1603

```
1596 Если (s->img_buffer < s->img_buffer_end)
1597   Возвращает *s->img_buffer++
1598 Если (s->read_from_callbacks)
1599   Вызывает stbi__refill_buffer(s)
1600   Возвращает *s->img_buffer++
1602 Возвращает 0
```

<a id="sym-2080669"></a>

## stbi__at_eof

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1608 · function

```
stbi_inline int stbi__at_eof(stbi__context * s)
```

AST · строки 1608–1618

```
1610 Если (s->io.read)
1611   Если (!(s->io.eof)(s->io_user_data))
1611     Возвращает 0
1614   Если (s->read_from_callbacks == 0)
1614     Возвращает 1
1617 Возвращает s->img_buffer >= s->img_buffer_end
```

<a id="sym-2080670"></a>

## stbi__skip

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1624 · function

```
void stbi__skip(stbi__context * s,int n)
```

AST · строки 1624–1640

```
1626 Если (n == 0)
1626   Завершает вызов без значения
1627 Если (n < 0)
1628   Записывает в s->img_buffer значение s->img_buffer_end
1629   Завершает вызов без значения
1631 Если (s->io.read)
1632   Объявляет — int blen = (int) (s->img_buffer_end - s->img_buffer);
1633   Если (blen < n)
1634     Записывает в s->img_buffer значение s->img_buffer_end
1635     Вызывает (s->io.skip)(s->io_user_data, n - blen)
1636     Завершает вызов без значения
1639 Обновляет s->img_buffer операцией += с n
```

<a id="sym-2080671"></a>

## stbi__getn

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1646 · function

```
int stbi__getn(stbi__context * s,stbi_uc * buffer,int n)
```

AST · строки 1646–1668

```
1648 Если (s->io.read)
1649   Объявляет — int blen = (int) (s->img_buffer_end - s->img_buffer);
1650   Если (blen < n)
1651     Объявляет — int res, count;
1653     Вызывает memcpy(buffer, s->img_buffer, blen)
1655     Записывает в count значение (s->io.read)(s->io_user_data, (char*) buffer + blen, n - blen)
1656     Записывает в res значение (count == (n-blen))
1657     Записывает в s->img_buffer значение s->img_buffer_end
1658     Возвращает res
1662 Если (s->img_buffer+n <= s->img_buffer_end)
1663   Вызывает memcpy(buffer, s->img_buffer, n)
1664   Обновляет s->img_buffer операцией += с n
1665   Возвращает 1
1666 Иначе
1667   Возвращает 0
```

<a id="sym-2080672"></a>

## stbi__get16be

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1674 · function

```
int stbi__get16be(stbi__context * s)
```

AST · строки 1674–1678

```
1676 Объявляет — int z = stbi__get8(s);
1677 Возвращает (z << 8) + stbi__get8(s)
```

<a id="sym-2080673"></a>

## stbi__get32be

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1684 · function

```
stbi__uint32 stbi__get32be(stbi__context * s)
```

AST · строки 1684–1688

```
1686 Объявляет — stbi__uint32 z = stbi__get16be(s);
1687 Возвращает (z << 16) + stbi__get16be(s)
```

<a id="sym-2080674"></a>

## stbi__get16le

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1694 · function

```
int stbi__get16le(stbi__context * s)
```

AST · строки 1694–1698

```
1696 Объявляет — int z = stbi__get8(s);
1697 Возвращает z + (stbi__get8(s) << 8)
```

<a id="sym-2080675"></a>

## stbi__get32le

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1702 · function

```
stbi__uint32 stbi__get32le(stbi__context * s)
```

AST · строки 1702–1707

```
1704 Объявляет — stbi__uint32 z = stbi__get16le(s);
1705 Обновляет z операцией += с (stbi__uint32)stbi__get16le(s) << 16
1706 Возвращает z
```

<a id="sym-2080676"></a>

## stbi__compute_y

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1726 · function

```
stbi_uc stbi__compute_y(int r,int g,int b)
```

AST · строки 1726–1729

```
1728 Возвращает (stbi_uc) (((r*77) + (g*150) + (29*b)) >> 8)
```

<a id="sym-2080677"></a>

## stbi__convert_format

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1735 · function

```
unsigned char * stbi__convert_format(unsigned char * data,int img_n,int req_comp,unsigned int x,unsigned int y)
```

AST с фрагментами · строки 1735–1777

```
1737 Объявляет — int i,j;
1738 Объявляет — unsigned char *good;
1740 Если (req_comp == img_n)
1740   Возвращает data
1741 Вызывает STBI_ASSERT(req_comp >= 1 && req_comp <= 4)
1743 Записывает в good значение (unsigned char *) stbi__malloc_mad3(req_comp, x, y, 0)
1744 Если (good == NULL)
1745   Вызывает STBI_FREE(data)
1746   Возвращает stbi__errpuc("outofmem", "Out of memory")
1749 Цикл — for (j=0; j < (int) y; ++j)
1750   Объявляет — unsigned char *src = data + j * x * img_n ;
1751   Объявляет — unsigned char *dest = good + j * x * req_comp;
1753   Операция — #define STBI__COMBO(a,b) ((a)*8+(b))
1754   Операция — #define STBI__CASE(a,b) case STBI__COMBO(a,b): for(i=x-1; i >= 0; --i, src += a, dest += b)
1757   Выбор ветви — switch (STBI__COMBO(img_n, req_comp))
1758     Вызывает STBI__CASE(1,2)
1758     Записывает в dest[0] значение src[0]
1758     Записывает в dest[1] значение 255
1758     Выходит из ближайшего цикла или switch — break;
1759     Вызывает STBI__CASE(1,3)
1759     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1759     Выходит из ближайшего цикла или switch — break;
1760     Вызывает STBI__CASE(1,4)
1760     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1760     Записывает в dest[3] значение 255
1760     Выходит из ближайшего цикла или switch — break;
1761     Вызывает STBI__CASE(2,1)
1761     Записывает в dest[0] значение src[0]
1761     Выходит из ближайшего цикла или switch — break;
1762     Вызывает STBI__CASE(2,3)
1762     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1762     Выходит из ближайшего цикла или switch — break;
1763     Вызывает STBI__CASE(2,4)
1763     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1763     Записывает в dest[3] значение src[1]
1763     Выходит из ближайшего цикла или switch — break;
1764     Вызывает STBI__CASE(3,4)
1764     Записывает в dest[0] значение src[0]
1764     Записывает в dest[1] значение src[1]
1764     Записывает в dest[2] значение src[2]
1764     Записывает в dest[3] значение 255
1764     Выходит из ближайшего цикла или switch — break;
1765     Вызывает STBI__CASE(3,1)
1765     Записывает в dest[0] значение stbi__compute_y(src[0],src[1],src[2])
1765     Выходит из ближайшего цикла или switch — break;
1766     Вызывает STBI__CASE(3,2)
1766     Записывает в dest[0] значение stbi__compute_y(src[0],src[1],src[2])
1766     Записывает в dest[1] значение 255
1766     Выходит из ближайшего цикла или switch — break;
1767     Вызывает STBI__CASE(4,1)
1767     Записывает в dest[0] значение stbi__compute_y(src[0],src[1],src[2])
1767     Выходит из ближайшего цикла или switch — break;
1768     Вызывает STBI__CASE(4,2)
1768     Записывает в dest[0] значение stbi__compute_y(src[0],src[1],src[2])
1768     Записывает в dest[1] значение src[3]
1768     Выходит из ближайшего цикла или switch — break;
1769     Вызывает STBI__CASE(4,3)
1769     Записывает в dest[0] значение src[0]
1769     Записывает в dest[1] значение src[1]
1769     Записывает в dest[2] значение src[2]
1769     Выходит из ближайшего цикла или switch — break;
1770     Ветка default
1770       Вызывает STBI_ASSERT(0)
1770       Вызывает STBI_FREE(data)
1770       Вызывает STBI_FREE(good)
1770       Возвращает stbi__errpuc("unsupported", "Unsupported format conversion")
1772   Операция — #undef STBI__CASE
1775 Вызывает STBI_FREE(data)
1776 Возвращает good
```

<a id="sym-2080678"></a>

## stbi__compute_y_16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1783 · function

```
stbi__uint16 stbi__compute_y_16(int r,int g,int b)
```

AST · строки 1783–1786

```
1785 Возвращает (stbi__uint16) (((r*77) + (g*150) + (29*b)) >> 8)
```

<a id="sym-2080679"></a>

## stbi__convert_format16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1792 · function

```
stbi__uint16 * stbi__convert_format16(stbi__uint16 * data,int img_n,int req_comp,unsigned int x,unsigned int y)
```

AST с фрагментами · строки 1792–1834

```
1794 Объявляет — int i,j;
1795 Объявляет — stbi__uint16 *good;
1797 Если (req_comp == img_n)
1797   Возвращает data
1798 Вызывает STBI_ASSERT(req_comp >= 1 && req_comp <= 4)
1800 Записывает в good значение (stbi__uint16 *) stbi__malloc(req_comp * x * y * 2)
1801 Если (good == NULL)
1802   Вызывает STBI_FREE(data)
1803   Возвращает (stbi__uint16 *) stbi__errpuc("outofmem", "Out of memory")
1806 Цикл — for (j=0; j < (int) y; ++j)
1807   Объявляет — stbi__uint16 *src = data + j * x * img_n ;
1808   Объявляет — stbi__uint16 *dest = good + j * x * req_comp;
1810   Операция — #define STBI__COMBO(a,b) ((a)*8+(b))
1811   Операция — #define STBI__CASE(a,b) case STBI__COMBO(a,b): for(i=x-1; i >= 0; --i, src += a, dest += b)
1814   Выбор ветви — switch (STBI__COMBO(img_n, req_comp))
1815     Вызывает STBI__CASE(1,2)
1815     Записывает в dest[0] значение src[0]
1815     Записывает в dest[1] значение 0xffff
1815     Выходит из ближайшего цикла или switch — break;
1816     Вызывает STBI__CASE(1,3)
1816     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1816     Выходит из ближайшего цикла или switch — break;
1817     Вызывает STBI__CASE(1,4)
1817     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1817     Записывает в dest[3] значение 0xffff
1817     Выходит из ближайшего цикла или switch — break;
1818     Вызывает STBI__CASE(2,1)
1818     Записывает в dest[0] значение src[0]
1818     Выходит из ближайшего цикла или switch — break;
1819     Вызывает STBI__CASE(2,3)
1819     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1819     Выходит из ближайшего цикла или switch — break;
1820     Вызывает STBI__CASE(2,4)
1820     Записывает в dest[0] значение dest[1]=dest[2]=src[0]
1820     Записывает в dest[3] значение src[1]
1820     Выходит из ближайшего цикла или switch — break;
1821     Вызывает STBI__CASE(3,4)
1821     Записывает в dest[0] значение src[0]
1821     Записывает в dest[1] значение src[1]
1821     Записывает в dest[2] значение src[2]
1821     Записывает в dest[3] значение 0xffff
1821     Выходит из ближайшего цикла или switch — break;
1822     Вызывает STBI__CASE(3,1)
1822     Записывает в dest[0] значение stbi__compute_y_16(src[0],src[1],src[2])
1822     Выходит из ближайшего цикла или switch — break;
1823     Вызывает STBI__CASE(3,2)
1823     Записывает в dest[0] значение stbi__compute_y_16(src[0],src[1],src[2])
1823     Записывает в dest[1] значение 0xffff
1823     Выходит из ближайшего цикла или switch — break;
1824     Вызывает STBI__CASE(4,1)
1824     Записывает в dest[0] значение stbi__compute_y_16(src[0],src[1],src[2])
1824     Выходит из ближайшего цикла или switch — break;
1825     Вызывает STBI__CASE(4,2)
1825     Записывает в dest[0] значение stbi__compute_y_16(src[0],src[1],src[2])
1825     Записывает в dest[1] значение src[3]
1825     Выходит из ближайшего цикла или switch — break;
1826     Вызывает STBI__CASE(4,3)
1826     Записывает в dest[0] значение src[0]
1826     Записывает в dest[1] значение src[1]
1826     Записывает в dest[2] значение src[2]
1826     Выходит из ближайшего цикла или switch — break;
1827     Ветка default
1827       Вызывает STBI_ASSERT(0)
1827       Вызывает STBI_FREE(data)
1827       Вызывает STBI_FREE(good)
1827       Возвращает (stbi__uint16*) stbi__errpuc("unsupported", "Unsupported format conversion")
1829   Операция — #undef STBI__CASE
1832 Вызывает STBI_FREE(data)
1833 Возвращает good
```

<a id="sym-2080680"></a>

## stbi__ldr_to_hdr

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1838 · function

```
float * stbi__ldr_to_hdr(stbi_uc * data,int x,int y,int comp)
```

AST · строки 1838–1859

```
1840 Объявляет — int i,k,n;
1841 Объявляет — float *output;
1842 Если (!data)
1842   Возвращает NULL
1843 Записывает в output значение (float *) stbi__malloc_mad4(x, y, comp, sizeof(float), 0)
1844 Если (output == NULL)
1844   Вызывает STBI_FREE(data)
1844   Возвращает stbi__errpf("outofmem", "Out of memory")
1846 Если (comp & 1)
1846   Записывает в n значение comp
1846 Иначе
1846   Записывает в n значение comp-1
1847 Цикл — for (i=0; i < x*y; ++i)
1848   Цикл — for (k=0; k < n; ++k)
1849     Записывает в output[i*comp + k] значение (float) (pow(data[i*comp+k]/255.0f, stbi__l2h_gamma) * stbi__l2h_scale)
1852 Если (n < comp)
1853   Цикл — for (i=0; i < x*y; ++i)
1854     Записывает в output[i*comp + n] значение data[i*comp + n]/255.0f
1857 Вызывает STBI_FREE(data)
1858 Возвращает output
```

<a id="sym-2080681"></a>

## stbi__hdr_to_ldr

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1864 · function

```
stbi_uc * stbi__hdr_to_ldr(float * data,int x,int y,int comp)
```

AST · строки 1864–1889

```
1866 Объявляет — int i,k,n;
1867 Объявляет — stbi_uc *output;
1868 Если (!data)
1868   Возвращает NULL
1869 Записывает в output значение (stbi_uc *) stbi__malloc_mad3(x, y, comp, 0)
1870 Если (output == NULL)
1870   Вызывает STBI_FREE(data)
1870   Возвращает stbi__errpuc("outofmem", "Out of memory")
1872 Если (comp & 1)
1872   Записывает в n значение comp
1872 Иначе
1872   Записывает в n значение comp-1
1873 Цикл — for (i=0; i < x*y; ++i)
1874   Цикл — for (k=0; k < n; ++k)
1875     Объявляет — float z = (float) pow(data[i*comp+k]*stbi__h2l_scale_i, stbi__h2l_gamma_i) * 255 + 0.5f;
1876     Если (z < 0)
1876       Записывает в z значение 0
1877     Если (z > 255)
1877       Записывает в z значение 255
1878     Записывает в output[i*comp + k] значение (stbi_uc) stbi__float2int(z)
1880   Если (k < comp)
1881     Объявляет — float z = data[i*comp+k] * 255 + 0.5f;
1882     Если (z < 0)
1882       Записывает в z значение 0
1883     Если (z > 255)
1883       Записывает в z значение 255
1884     Записывает в output[i*comp + k] значение (stbi_uc) stbi__float2int(z)
1887 Вызывает STBI_FREE(data)
1888 Возвращает output
```

<a id="sym-2080682"></a>

## stbi__build_huffman

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 1983 · function

```
int stbi__build_huffman(stbi__huffman * h,int * count)
```

AST · строки 1983–2023

```
1985 Объявляет — int i,j,k=0;
1986 Объявляет — unsigned int code;
1988 Цикл — for (i=0; i < 16; ++i)
1989   Цикл — for (j=0; j < count[i]; ++j)
1990     Записывает в h->size[k++] значение (stbi_uc) (i+1)
1991 Записывает в h->size[k] значение 0
1994 Записывает в code значение 0
1995 Записывает в k значение 0
1996 Цикл — for(j=1; j <= 16; ++j)
1998   Записывает в h->delta[j] значение k - code
1999   Если (h->size[k] == j)
2000     Цикл с условием — while (h->size[k] == j)
2001       Записывает в h->code[k++] значение (stbi__uint16) (code++)
2002     Если (code-1 >= (1u << j))
2002       Возвращает stbi__err("bad code lengths","Corrupt JPEG")
2005   Записывает в h->maxcode[j] значение code << (16-j)
2006   Обновляет code операцией <<= с 1
2008 Записывает в h->maxcode[j] значение 0xffffffff
2011 Вызывает memset(h->fast, 255, 1 << FAST_BITS)
2012 Цикл — for (i=0; i < k; ++i)
2013   Объявляет — int s = h->size[i];
2014   Если (s <= FAST_BITS)
2015     Объявляет — int c = h->code[i] << (FAST_BITS-s);
2016     Объявляет — int m = 1 << (FAST_BITS-s);
2017     Цикл — for (j=0; j < m; ++j)
2018       Записывает в h->fast[c+j] значение (stbi_uc) i
2022 Возвращает 1
```

<a id="sym-2080683"></a>

## stbi__build_fast_ac

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2027 · function

```
void stbi__build_fast_ac(stbi__int16 * fast_ac,stbi__huffman * h)
```

AST · строки 2027–2050

```
2029 Объявляет — int i;
2030 Цикл — for (i=0; i < (1 << FAST_BITS); ++i)
2031   Объявляет — stbi_uc fast = h->fast[i];
2032   Записывает в fast_ac[i] значение 0
2033   Если (fast < 255)
2034     Объявляет — int rs = h->values[fast];
2035     Объявляет — int run = (rs >> 4) & 15;
2036     Объявляет — int magbits = rs & 15;
2037     Объявляет — int len = h->size[fast];
2039     Если (magbits && len + magbits <= FAST_BITS)
2041       Объявляет — int k = ((i << len) & ((1 << FAST_BITS) - 1)) >> (FAST_BITS - magbits);
2042       Объявляет — int m = 1 << (magbits - 1);
2043       Если (k < m)
2043         Обновляет k операцией += с (~0U << magbits) + 1
2045       Если (k >= -128 && k <= 127)
2046         Записывает в fast_ac[i] значение (stbi__int16) ((k * 256) + (run * 16) + (len + magbits))
```

<a id="sym-2080684"></a>

## stbi__grow_buffer_unsafe

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2052 · function

```
void stbi__grow_buffer_unsafe(stbi__jpeg * j)
```

AST · строки 2052–2068

```
2054 Тело цикла — do
2055   Объявляет — unsigned int b = j->nomore ? 0 : stbi__get8(j->s);
2056   Если (b == 0xff)
2057     Объявляет — int c = stbi__get8(j->s);
2058     Цикл с условием — while (c == 0xff)
2058       Записывает в c значение stbi__get8(j->s)
2059     Если (c != 0)
2060       Записывает в j->marker значение (unsigned char) c
2061       Записывает в j->nomore значение 1
2062       Завершает вызов без значения
2065   Обновляет j->code_buffer операцией |= с b << (24 - j->code_bits)
2066   Обновляет j->code_bits операцией += с 8
2054 Условие продолжения — (j->code_bits <= 24)
```

<a id="sym-2080685"></a>

## stbi__jpeg_huff_decode

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2074 · function

```
stbi_inline int stbi__jpeg_huff_decode(stbi__jpeg * j,stbi__huffman * h)
```

AST · строки 2074–2121

```
2076 Объявляет — unsigned int temp;
2077 Объявляет — int c,k;
2079 Если (j->code_bits < 16)
2079   Вызывает stbi__grow_buffer_unsafe(j)
2083 Записывает в c значение (j->code_buffer >> (32 - FAST_BITS)) & ((1 << FAST_BITS)-1)
2084 Записывает в k значение h->fast[c]
2085 Если (k < 255)
2086   Объявляет — int s = h->size[k];
2087   Если (s > j->code_bits)
2088     Возвращает -1
2089   Обновляет j->code_buffer операцией <<= с s
2090   Обновляет j->code_bits операцией -= с s
2091   Возвращает h->values[k]
2100 Записывает в temp значение j->code_buffer >> 16
2101 Цикл — for (k=FAST_BITS+1 ; ; ++k)
2102   Если (temp < h->maxcode[k])
2103     Выходит из ближайшего цикла или switch — break;
2104 Если (k == 17)
2106   Обновляет j->code_bits операцией -= с 16
2107   Возвращает -1
2110 Если (k > j->code_bits)
2111   Возвращает -1
2114 Записывает в c значение ((j->code_buffer >> (32 - k)) & stbi__bmask[k]) + h->delta[k]
2115 Вызывает STBI_ASSERT((((j->code_buffer) >> (32 - h->size[c])) & stbi__bmask[h->size[c]]) == h->code[c])
2118 Обновляет j->code_bits операцией -= с k
2119 Обновляет j->code_buffer операцией <<= с k
2120 Возвращает h->values[c]
```

<a id="sym-2080686"></a>

## stbi__extend_receive

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2128 · function

```
stbi_inline int stbi__extend_receive(stbi__jpeg * j,int n)
```

AST · строки 2128–2140

```
2130 Объявляет — unsigned int k;
2131 Объявляет — int sgn;
2132 Если (j->code_bits < n)
2132   Вызывает stbi__grow_buffer_unsafe(j)
2134 Записывает в sgn значение j->code_buffer >> 31
2135 Записывает в k значение stbi_lrot(j->code_buffer, n)
2136 Записывает в j->code_buffer значение k & ~stbi__bmask[n]
2137 Обновляет k операцией &= с stbi__bmask[n]
2138 Обновляет j->code_bits операцией -= с n
2139 Возвращает k + (stbi__jbias[n] & (sgn - 1))
```

<a id="sym-2080687"></a>

## stbi__jpeg_get_bits

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2143 · function

```
stbi_inline int stbi__jpeg_get_bits(stbi__jpeg * j,int n)
```

AST · строки 2143–2152

```
2145 Объявляет — unsigned int k;
2146 Если (j->code_bits < n)
2146   Вызывает stbi__grow_buffer_unsafe(j)
2147 Записывает в k значение stbi_lrot(j->code_buffer, n)
2148 Записывает в j->code_buffer значение k & ~stbi__bmask[n]
2149 Обновляет k операцией &= с stbi__bmask[n]
2150 Обновляет j->code_bits операцией -= с n
2151 Возвращает k
```

<a id="sym-2080688"></a>

## stbi__jpeg_get_bit

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2154 · function

```
stbi_inline int stbi__jpeg_get_bit(stbi__jpeg * j)
```

AST · строки 2154–2162

```
2156 Объявляет — unsigned int k;
2157 Если (j->code_bits < 1)
2157   Вызывает stbi__grow_buffer_unsafe(j)
2158 Записывает в k значение j->code_buffer
2159 Обновляет j->code_buffer операцией <<= с 1
2160 Операция — --j->code_bits
2161 Возвращает k & 0x80000000
```

<a id="sym-2080689"></a>

## stbi__jpeg_decode_block

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2182 · function

```
int stbi__jpeg_decode_block(stbi__jpeg * j,short data[64],stbi__huffman * hdc,stbi__huffman * hac,stbi__int16 * fac,int b,stbi__uint16 * dequant)
```

AST · строки 2182–2232

```
2184 Объявляет — int diff,dc,k;
2185 Объявляет — int t;
2187 Если (j->code_bits < 16)
2187   Вызывает stbi__grow_buffer_unsafe(j)
2188 Записывает в t значение stbi__jpeg_huff_decode(j, hdc)
2189 Если (t < 0 || t > 15)
2189   Возвращает stbi__err("bad huffman code","Corrupt JPEG")
2192 Вызывает memset(data,0,64*sizeof(data[0]))
2194 Записывает в diff значение t ? stbi__extend_receive(j, t) : 0
2195 Записывает в dc значение j->img_comp[b].dc_pred + diff
2196 Записывает в j->img_comp[b].dc_pred значение dc
2197 Записывает в data[0] значение (short) (dc * dequant[0])
2200 Записывает в k значение 1
2201 Тело цикла — do
2202   Объявляет — unsigned int zig;
2203   Объявляет — int c,r,s;
2204   Если (j->code_bits < 16)
2204     Вызывает stbi__grow_buffer_unsafe(j)
2205   Записывает в c значение (j->code_buffer >> (32 - FAST_BITS)) & ((1 << FAST_BITS)-1)
2206   Записывает в r значение fac[c]
2207   Если (r)
2208     Обновляет k операцией += с (r >> 4) & 15
2209     Записывает в s значение r & 15
2210     Обновляет j->code_buffer операцией <<= с s
2211     Обновляет j->code_bits операцией -= с s
2213     Записывает в zig значение stbi__jpeg_dezigzag[k++]
2214     Записывает в data[zig] значение (short) ((r >> 8) * dequant[zig])
2215   Иначе
2216     Объявляет — int rs = stbi__jpeg_huff_decode(j, hac);
2217     Если (rs < 0)
2217       Возвращает stbi__err("bad huffman code","Corrupt JPEG")
2218     Записывает в s значение rs & 15
2219     Записывает в r значение rs >> 4
2220     Если (s == 0)
2221       Если (rs != 0xf0)
2221         Выходит из ближайшего цикла или switch — break;
2222       Обновляет k операцией += с 16
2223     Иначе
2224       Обновляет k операцией += с r
2226       Записывает в zig значение stbi__jpeg_dezigzag[k++]
2227       Записывает в data[zig] значение (short) (stbi__extend_receive(j,s) * dequant[zig])
2201 Условие продолжения — (k < 64)
2231 Возвращает 1
```

<a id="sym-2080690"></a>

## stbi__jpeg_decode_block_prog_dc

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2234 · function

```
int stbi__jpeg_decode_block_prog_dc(stbi__jpeg * j,short data[64],stbi__huffman * hdc,int b)
```

AST · строки 2234–2258

```
2236 Объявляет — int diff,dc;
2237 Объявляет — int t;
2238 Если (j->spec_end != 0)
2238   Возвращает stbi__err("can't merge dc and ac", "Corrupt JPEG")
2240 Если (j->code_bits < 16)
2240   Вызывает stbi__grow_buffer_unsafe(j)
2242 Если (j->succ_high == 0)
2244   Вызывает memset(data,0,64*sizeof(data[0]))
2245   Записывает в t значение stbi__jpeg_huff_decode(j, hdc)
2246   Если (t < 0 || t > 15)
2246     Возвращает stbi__err("can't merge dc and ac", "Corrupt JPEG")
2247   Записывает в diff значение t ? stbi__extend_receive(j, t) : 0
2249   Записывает в dc значение j->img_comp[b].dc_pred + diff
2250   Записывает в j->img_comp[b].dc_pred значение dc
2251   Записывает в data[0] значение (short) (dc * (1 << j->succ_low))
2252 Иначе
2254   Если (stbi__jpeg_get_bit(j))
2255     Обновляет data[0] операцией += с (short) (1 << j->succ_low)
2257 Возвращает 1
```

<a id="sym-2080691"></a>

## stbi__jpeg_decode_block_prog_ac

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2262 · function

```
int stbi__jpeg_decode_block_prog_ac(stbi__jpeg * j,short data[64],stbi__huffman * hac,stbi__int16 * fac)
```

AST · строки 2262–2379

```
2264 Объявляет — int k;
2265 Если (j->spec_start == 0)
2265   Возвращает stbi__err("can't merge dc and ac", "Corrupt JPEG")
2267 Если (j->succ_high == 0)
2268   Объявляет — int shift = j->succ_low;
2270   Если (j->eob_run)
2271     Операция — --j->eob_run
2272     Возвращает 1
2275   Записывает в k значение j->spec_start
2276   Тело цикла — do
2277     Объявляет — unsigned int zig;
2278     Объявляет — int c,r,s;
2279     Если (j->code_bits < 16)
2279       Вызывает stbi__grow_buffer_unsafe(j)
2280     Записывает в c значение (j->code_buffer >> (32 - FAST_BITS)) & ((1 << FAST_BITS)-1)
2281     Записывает в r значение fac[c]
2282     Если (r)
2283       Обновляет k операцией += с (r >> 4) & 15
2284       Записывает в s значение r & 15
2285       Обновляет j->code_buffer операцией <<= с s
2286       Обновляет j->code_bits операцией -= с s
2287       Записывает в zig значение stbi__jpeg_dezigzag[k++]
2288       Записывает в data[zig] значение (short) ((r >> 8) * (1 << shift))
2289     Иначе
2290       Объявляет — int rs = stbi__jpeg_huff_decode(j, hac);
2291       Если (rs < 0)
2291         Возвращает stbi__err("bad huffman code","Corrupt JPEG")
2292       Записывает в s значение rs & 15
2293       Записывает в r значение rs >> 4
2294       Если (s == 0)
2295         Если (r < 15)
2296           Записывает в j->eob_run значение (1 << r)
2297           Если (r)
2298             Обновляет j->eob_run операцией += с stbi__jpeg_get_bits(j, r)
2299           Операция — --j->eob_run
2300           Выходит из ближайшего цикла или switch — break;
2302         Обновляет k операцией += с 16
2303       Иначе
2304         Обновляет k операцией += с r
2305         Записывает в zig значение stbi__jpeg_dezigzag[k++]
2306         Записывает в data[zig] значение (short) (stbi__extend_receive(j,s) * (1 << shift))
2276   Условие продолжения — (k <= j->spec_end)
2310 Иначе
2313   Объявляет — short bit = (short) (1 << j->succ_low);
2315   Если (j->eob_run)
2316     Операция — --j->eob_run
2317     Цикл — for (k = j->spec_start; k <= j->spec_end; ++k)
2318       Объявляет — short *p = &data[stbi__jpeg_dezigzag[k]];
2319       Если (*p != 0)
2320         Если (stbi__jpeg_get_bit(j))
2321           Если ((*p & bit)==0)
2322             Если (*p > 0)
2323               Обновляет *p операцией += с bit
2324             Иначе
2325               Обновляет *p операцией -= с bit
2328   Иначе
2329     Записывает в k значение j->spec_start
2330     Тело цикла — do
2331       Объявляет — int r,s;
2332       Объявляет — int rs = stbi__jpeg_huff_decode(j, hac);
2333       Если (rs < 0)
2333         Возвращает stbi__err("bad huffman code","Corrupt JPEG")
2334       Записывает в s значение rs & 15
2335       Записывает в r значение rs >> 4
2336       Если (s == 0)
2337         Если (r < 15)
2338           Записывает в j->eob_run значение (1 << r) - 1
2339           Если (r)
2340             Обновляет j->eob_run операцией += с stbi__jpeg_get_bits(j, r)
2341           Записывает в r значение 64
2342         Иначе
2347       Иначе
2348         Если (s != 1)
2348           Возвращает stbi__err("bad huffman code", "Corrupt JPEG")
2350         Если (stbi__jpeg_get_bit(j))
2351           Записывает в s значение bit
2352         Иначе
2353           Записывает в s значение -bit
2357       Цикл с условием — while (k <= j->spec_end)
2358         Объявляет — short *p = &data[stbi__jpeg_dezigzag[k++]];
2359         Если (*p != 0)
2360           Если (stbi__jpeg_get_bit(j))
2361             Если ((*p & bit)==0)
2362               Если (*p > 0)
2363                 Обновляет *p операцией += с bit
2364               Иначе
2365                 Обновляет *p операцией -= с bit
2367         Иначе
2368           Если (r == 0)
2369             Записывает в *p значение (short) s
2370             Выходит из ближайшего цикла или switch — break;
2372           Операция — --r
2330     Условие продолжения — (k <= j->spec_end)
2378 Возвращает 1
```

<a id="sym-2080692"></a>

## stbi__clamp

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2382 · function

```
stbi_inline stbi_uc stbi__clamp(int x)
```

AST · строки 2382–2390

```
2385 Если ((unsigned int) x > 255)
2386   Если (x < 0)
2386     Возвращает 0
2387   Если (x > 255)
2387     Возвращает 255
2389 Возвращает (stbi_uc) x
```

<a id="sym-2080693"></a>

## stbi__idct_block

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2433 · function

```
void stbi__idct_block(stbi_uc * out,int out_stride,short data[64])
```

AST с фрагментами · строки 2433–2490

```
2435 Объявляет — int i,val[64],*v=val;
2436 Объявляет — stbi_uc *o;
2437 Объявляет — short *d = data;
2440 Цикл — for (i=0; i < 8; ++i,++d, ++v)
2442   Если (d[ 8]==0 && d[16]==0 && d[24]==0 && d[32]==0 && d[40]==0 && d[48]==0 && d[56]==0)
2448     Объявляет — int dcterm = d[0]*4;
2449     Записывает в v[0] значение v[8] = v[16] = v[24] = v[32] = v[40] = v[48] = v[56] = dcterm
2450   Иначе
2451     Обновляет STBI__IDCT_1D(d[ 0],d[ 8],d[16],d[24],d[32],d[40],d[48],d[56]) операцией // constants scaled things up by 1<<12; let's bring them back // down, but keep 2 extra bits of precision x0 += с 512
2454     Обновляет x1 операцией += с 512
2454     Обновляет x2 операцией += с 512
2454     Обновляет x3 операцией += с 512
2455     Записывает в v[ 0] значение (x0+t3) >> 10
2456     Записывает в v[56] значение (x0-t3) >> 10
2457     Записывает в v[ 8] значение (x1+t2) >> 10
2458     Записывает в v[48] значение (x1-t2) >> 10
2459     Записывает в v[16] значение (x2+t1) >> 10
2460     Записывает в v[40] значение (x2-t1) >> 10
2461     Записывает в v[24] значение (x3+t0) >> 10
2462     Записывает в v[32] значение (x3-t0) >> 10
2466 Цикл — for (i=0, v=val, o=out; i < 8; ++i,v+=8,o+=out_stride)
2468   Обновляет STBI__IDCT_1D(v[0],v[1],v[2],v[3],v[4],v[5],v[6],v[7]) операцией // constants scaled things up by 1<<12, plus we had 1<<2 from first // loop, plus horizontal and vertical each scale by sqrt(8) so together // we've got an extra 1<<3, so 1<<17 total we need to remove.
      // so we want to round that, which means adding 0.5 * 1<<17,
      // aka 65536. Also, we'll end up with -128 to 127 that we want // to encode as 0..255 by adding 128, so we'll add that before the shift x0 += с 65536 + (128<<17)
2476   Обновляет x1 операцией += с 65536 + (128<<17)
2477   Обновляет x2 операцией += с 65536 + (128<<17)
2478   Обновляет x3 операцией += с 65536 + (128<<17)
2481   Записывает в o[0] значение stbi__clamp((x0+t3) >> 17)
2482   Записывает в o[7] значение stbi__clamp((x0-t3) >> 17)
2483   Записывает в o[1] значение stbi__clamp((x1+t2) >> 17)
2484   Записывает в o[6] значение stbi__clamp((x1-t2) >> 17)
2485   Записывает в o[2] значение stbi__clamp((x2+t1) >> 17)
2486   Записывает в o[5] значение stbi__clamp((x2-t1) >> 17)
2487   Записывает в o[3] значение stbi__clamp((x3+t0) >> 17)
2488   Записывает в o[4] значение stbi__clamp((x3-t0) >> 17)
```

<a id="sym-2080694"></a>

## stbi__idct_simd

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2496 · function

```
void stbi__idct_simd(stbi_uc * out,int out_stride,short data[64])
```

AST с фрагментами · строки 2496–2669

```
2499 Объявляет — __m128i row0, row1, row2, row3, row4, row5, row6, row7;
2500 Объявляет — __m128i tmp;
2503 Операция — #define dct_const(x,y) _mm_setr_epi16((x),(y),(x),(y),(x),(y),(x),(y))
2507 Операция — #define dct_rot(out0,out1, x,y,c0,c1) \ __m128i c0##lo = _mm_unpacklo_epi16((x),(y)); \ __m128i c0##hi = _mm_unpackhi_epi16((x),(y)); \ __m128i out0##_l = _mm_madd_epi16(c0##lo, c0); \ __m128i out0##_h = _mm_madd_epi16(c0##hi, c0); \ __m128i out1##_l = _mm_madd_epi16(c0##lo, c1); \ __m128i out1##_h = _mm_madd_epi16(c0##hi, c1)
2516 Операция — #define dct_widen(out, in) \ __m128i out##_l = _mm_srai_epi32(_mm_unpacklo_epi16(_mm_setzero_si128(), (in)), 4); \ __m128i out##_h = _mm_srai_epi32(_mm_unpackhi_epi16(_mm_setzero_si128(), (in)), 4)
2521 Операция — #define dct_wadd(out, a, b) \ __m128i out##_l = _mm_add_epi32(a##_l, b##_l); \ __m128i out##_h = _mm_add_epi32(a##_h, b##_h)
2526 Операция — #define dct_wsub(out, a, b) \ __m128i out##_l = _mm_sub_epi32(a##_l, b##_l); \ __m128i out##_h = _mm_sub_epi32(a##_h, b##_h)
2531 Операция — #define dct_bfly32o(out0, out1, a,b,bias,s) \ { \ __m128i abiased_l = _mm_add_epi32(a##_l, bias); \ __m128i abiased_h = _mm_add_epi32(a##_h, bias); \ dct_wadd(sum, abiased, b); \ dct_wsub(dif, abiased, b); \ out0 = _mm_packs_epi32(_mm_srai_epi32(sum_l, s), _mm_srai_epi32(sum_h, s)); \ out1 = _mm_packs_epi32(_mm_srai_epi32(dif_l, s), _mm_srai_epi32(dif_h, s)); \ }
2542 Операция — #define dct_interleave8(a, b) \ tmp = a; \ a = _mm_unpacklo_epi8(a, b); \ b = _mm_unpackhi_epi8(tmp, b)
2548 Операция — #define dct_interleave16(a, b) \ tmp = a; \ a = _mm_unpacklo_epi16(a, b); \ b = _mm_unpackhi_epi16(tmp, b)
2553 Операция — #define dct_pass(bias,shift) \ { \ /* even part */
2556 Вызывает dct_rot(t2e,t3e, row2,row6, rot0_0,rot0_1)
2557 Объявляет — __m128i sum04 = _mm_add_epi16(row0, row4);
2558 Объявляет — __m128i dif04 = _mm_sub_epi16(row0, row4);
2559 Вызывает dct_widen(t0e, sum04)
2560 Вызывает dct_widen(t1e, dif04)
2561 Вызывает dct_wadd(x0, t0e, t3e)
2562 Вызывает dct_wsub(x3, t0e, t3e)
2563 Вызывает dct_wadd(x1, t1e, t2e)
2564 Вызывает dct_wsub(x2, t1e, t2e)
2566 Вызывает dct_rot(y0o,y2o, row7,row3, rot2_0,rot2_1)
2567 Вызывает dct_rot(y1o,y3o, row5,row1, rot3_0,rot3_1)
2568 Объявляет — __m128i sum17 = _mm_add_epi16(row1, row7);
2569 Объявляет — __m128i sum35 = _mm_add_epi16(row3, row5);
2570 Вызывает dct_rot(y4o,y5o, sum17,sum35, rot1_0,rot1_1)
2571 Вызывает dct_wadd(x4, y0o, y4o)
2572 Вызывает dct_wadd(x5, y1o, y5o)
2573 Вызывает dct_wadd(x6, y2o, y5o)
2574 Вызывает dct_wadd(x7, y3o, y4o)
2575 Вызывает dct_bfly32o(row0,row7, x0,x7,bias,shift)
2576 Вызывает dct_bfly32o(row1,row6, x1,x6,bias,shift)
2577 Вызывает dct_bfly32o(row2,row5, x2,x5,bias,shift)
2578 Вызывает dct_bfly32o(row3,row4, x3,x4,bias,shift)
```

<a id="sym-2080695"></a>

## stbi__idct_simd

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2677 · function

```
void stbi__idct_simd(stbi_uc * out,int out_stride,short data[64])
```

AST с фрагментами · строки 2677–2877

```
2679 Объявляет — int16x8_t row0, row1, row2, row3, row4, row5, row6, row7;
2681 Объявляет — int16x4_t rot0_0 = vdup_n_s16(stbi__f2f(0.5411961f));
2682 Объявляет — int16x4_t rot0_1 = vdup_n_s16(stbi__f2f(-1.847759065f));
2683 Объявляет — int16x4_t rot0_2 = vdup_n_s16(stbi__f2f( 0.765366865f));
2684 Объявляет — int16x4_t rot1_0 = vdup_n_s16(stbi__f2f( 1.175875602f));
2685 Объявляет — int16x4_t rot1_1 = vdup_n_s16(stbi__f2f(-0.899976223f));
2686 Объявляет — int16x4_t rot1_2 = vdup_n_s16(stbi__f2f(-2.562915447f));
2687 Объявляет — int16x4_t rot2_0 = vdup_n_s16(stbi__f2f(-1.961570560f));
2688 Объявляет — int16x4_t rot2_1 = vdup_n_s16(stbi__f2f(-0.390180644f));
2689 Объявляет — int16x4_t rot3_0 = vdup_n_s16(stbi__f2f( 0.298631336f));
2690 Объявляет — int16x4_t rot3_1 = vdup_n_s16(stbi__f2f( 2.053119869f));
2691 Объявляет — int16x4_t rot3_2 = vdup_n_s16(stbi__f2f( 3.072711026f));
2692 Объявляет — int16x4_t rot3_3 = vdup_n_s16(stbi__f2f( 1.501321110f));
2694 Операция — #define dct_long_mul(out, inq, coeff) \ int32x4_t out##_l = vmull_s16(vget_low_s16(inq), coeff); \ int32x4_t out##_h = vmull_s16(vget_high_s16(inq), coeff)
2698 Операция — #define dct_long_mac(out, acc, inq, coeff) \ int32x4_t out##_l = vmlal_s16(acc##_l, vget_low_s16(inq), coeff); \ int32x4_t out##_h = vmlal_s16(acc##_h, vget_high_s16(inq), coeff)
2702 Операция — #define dct_widen(out, inq) \ int32x4_t out##_l = vshll_n_s16(vget_low_s16(inq), 12); \ int32x4_t out##_h = vshll_n_s16(vget_high_s16(inq), 12)
2707 Операция — #define dct_wadd(out, a, b) \ int32x4_t out##_l = vaddq_s32(a##_l, b##_l); \ int32x4_t out##_h = vaddq_s32(a##_h, b##_h)
2712 Операция — #define dct_wsub(out, a, b) \ int32x4_t out##_l = vsubq_s32(a##_l, b##_l); \ int32x4_t out##_h = vsubq_s32(a##_h, b##_h)
2717 Операция — #define dct_bfly32o(out0,out1, a,b,shiftop,s) \ { \ dct_wadd(sum, a, b); \ dct_wsub(dif, a, b); \ out0 = vcombine_s16(shiftop(sum_l, s), shiftop(sum_h, s)); \ out1 = vcombine_s16(shiftop(dif_l, s), shiftop(dif_h, s)); \ }
2725 Операция — #define dct_pass(shiftop, shift) \ { \ /* even part */ \ int16x8_t sum26 = vaddq_s16(row2, row6); \ dct_long_mul(p1e, sum26, rot0_0); \ dct_long_mac(t2e, p1e, row6, rot0_1); \ dct_long_mac(t3e, p1e, row2, rot0_2); \ int16x8_t sum04 = vaddq_s16(row0, row4); \ int16x8_t dif04 = vsubq_s16(row0, row4); \ dct_widen(t0e, sum04); \ dct_widen(t1e, dif04); \ dct_wadd(x0, t0e, t3e); \ dct_wsub(x3, t0e, t3e); \ dct_wadd(x1, t1e, t2e); \ dct_wsub(x2, t1e, t2e); \ /* odd part */
2741 Объявляет — int16x8_t sum15 = vaddq_s16(row1, row5);
2742 Объявляет — int16x8_t sum17 = vaddq_s16(row1, row7);
2743 Объявляет — int16x8_t sum35 = vaddq_s16(row3, row5);
2744 Объявляет — int16x8_t sum37 = vaddq_s16(row3, row7);
2745 Объявляет — int16x8_t sumodd = vaddq_s16(sum17, sum35);
2746 Вызывает dct_long_mul(p5o, sumodd, rot1_0)
2747 Вызывает dct_long_mac(p1o, p5o, sum17, rot1_1)
2748 Вызывает dct_long_mac(p2o, p5o, sum35, rot1_2)
2749 Вызывает dct_long_mul(p3o, sum37, rot2_0)
2750 Вызывает dct_long_mul(p4o, sum15, rot2_1)
2751 Вызывает dct_wadd(sump13o, p1o, p3o)
2752 Вызывает dct_wadd(sump24o, p2o, p4o)
2753 Вызывает dct_wadd(sump23o, p2o, p3o)
2754 Вызывает dct_wadd(sump14o, p1o, p4o)
2755 Вызывает dct_long_mac(x4, sump13o, row7, rot3_0)
2756 Вызывает dct_long_mac(x5, sump24o, row5, rot3_1)
2757 Вызывает dct_long_mac(x6, sump23o, row3, rot3_2)
2758 Вызывает dct_long_mac(x7, sump14o, row1, rot3_3)
2759 Вызывает dct_bfly32o(row0,row7, x0,x7,shiftop,shift)
2760 Вызывает dct_bfly32o(row1,row6, x1,x6,shiftop,shift)
2761 Вызывает dct_bfly32o(row2,row5, x2,x5,shiftop,shift)
2762 Вызывает dct_bfly32o(row3,row4, x3,x4,shiftop,shift)
```

<a id="sym-2080696"></a>

## stbi__get_marker

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2885 · function

```
stbi_uc stbi__get_marker(stbi__jpeg * j)
```

AST · строки 2885–2894

```
2887 Объявляет — stbi_uc x;
2888 Если (j->marker != STBI__MARKER_none)
2888   Записывает в x значение j->marker
2888   Записывает в j->marker значение STBI__MARKER_none
2888   Возвращает x
2889 Записывает в x значение stbi__get8(j->s)
2890 Если (x != 0xff)
2890   Возвращает STBI__MARKER_none
2891 Цикл с условием — while (x == 0xff)
2892   Записывает в x значение stbi__get8(j->s)
2893 Возвращает x
```

<a id="sym-2080697"></a>

## stbi__jpeg_reset

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2902 · function

```
void stbi__jpeg_reset(stbi__jpeg * j)
```

AST · строки 2902–2913

```
2904 Записывает в j->code_bits значение 0
2905 Записывает в j->code_buffer значение 0
2906 Записывает в j->nomore значение 0
2907 Записывает в j->img_comp[0].dc_pred значение j->img_comp[1].dc_pred = j->img_comp[2].dc_pred = j->img_comp[3].dc_pred = 0
2908 Записывает в j->marker значение STBI__MARKER_none
2909 Записывает в j->todo значение j->restart_interval ? j->restart_interval : 0x7fffffff
2910 Записывает в j->eob_run значение 0
```

<a id="sym-2080698"></a>

## stbi__parse_entropy_coded_data

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 2915 · function

```
int stbi__parse_entropy_coded_data(stbi__jpeg * z)
```

AST · строки 2915–3037

```
2917 Вызывает stbi__jpeg_reset(z)
2918 Если (!z->progressive)
2919   Если (z->scan_n == 1)
2920     Объявляет — int i,j;
2921     Вызывает STBI_SIMD_ALIGN(short, data[64])
2922     Объявляет — int n = z->order[0];
2927     Объявляет — int w = (z->img_comp[n].x+7) >> 3;
2928     Объявляет — int h = (z->img_comp[n].y+7) >> 3;
2929     Цикл — for (j=0; j < h; ++j)
2930       Цикл — for (i=0; i < w; ++i)
2931         Объявляет — int ha = z->img_comp[n].ha;
2932         Если (!stbi__jpeg_decode_block(z, data, z->huff_dc+z->img_comp[n].hd, z->huff_ac+ha, z->fast_ac[ha], n, z->dequant[z->img_comp[n].tq]))
2932           Возвращает 0
2933         Вызывает z->idct_block_kernel(z->img_comp[n].data+z->img_comp[n].w2*j*8+i*8, z->img_comp[n].w2, data)
2935         Если (--z->todo <= 0)
2936           Если (z->code_bits < 24)
2936             Вызывает stbi__grow_buffer_unsafe(z)
2939           Если (!STBI__RESTART(z->marker))
2939             Возвращает 1
2940           Вызывает stbi__jpeg_reset(z)
2944     Возвращает 1
2945   Иначе
2946     Объявляет — int i,j,k,x,y;
2947     Вызывает STBI_SIMD_ALIGN(short, data[64])
2948     Цикл — for (j=0; j < z->img_mcu_y; ++j)
2949       Цикл — for (i=0; i < z->img_mcu_x; ++i)
2951         Цикл — for (k=0; k < z->scan_n; ++k)
2952           Объявляет — int n = z->order[k];
2955           Цикл — for (y=0; y < z->img_comp[n].v; ++y)
2956             Цикл — for (x=0; x < z->img_comp[n].h; ++x)
2957               Объявляет — int x2 = (i*z->img_comp[n].h + x)*8;
2958               Объявляет — int y2 = (j*z->img_comp[n].v + y)*8;
2959               Объявляет — int ha = z->img_comp[n].ha;
2960               Если (!stbi__jpeg_decode_block(z, data, z->huff_dc+z->img_comp[n].hd, z->huff_ac+ha, z->fast_ac[ha], n, z->dequant[z->img_comp[n].tq]))
2960                 Возвращает 0
2961               Вызывает z->idct_block_kernel(z->img_comp[n].data+z->img_comp[n].w2*y2+x2, z->img_comp[n].w2, data)
2967         Если (--z->todo <= 0)
2968           Если (z->code_bits < 24)
2968             Вызывает stbi__grow_buffer_unsafe(z)
2969           Если (!STBI__RESTART(z->marker))
2969             Возвращает 1
2970           Вызывает stbi__jpeg_reset(z)
2974     Возвращает 1
2976 Иначе
2977   Если (z->scan_n == 1)
2978     Объявляет — int i,j;
2979     Объявляет — int n = z->order[0];
2984     Объявляет — int w = (z->img_comp[n].x+7) >> 3;
2985     Объявляет — int h = (z->img_comp[n].y+7) >> 3;
2986     Цикл — for (j=0; j < h; ++j)
2987       Цикл — for (i=0; i < w; ++i)
2988         Объявляет — short *data = z->img_comp[n].coeff + 64 * (i + j * z->img_comp[n].coeff_w);
2989         Если (z->spec_start == 0)
2990           Если (!stbi__jpeg_decode_block_prog_dc(z, data, &z->huff_dc[z->img_comp[n].hd], n))
2991             Возвращает 0
2992         Иначе
2993           Объявляет — int ha = z->img_comp[n].ha;
2994           Если (!stbi__jpeg_decode_block_prog_ac(z, data, &z->huff_ac[ha], z->fast_ac[ha]))
2995             Возвращает 0
2998         Если (--z->todo <= 0)
2999           Если (z->code_bits < 24)
2999             Вызывает stbi__grow_buffer_unsafe(z)
3000           Если (!STBI__RESTART(z->marker))
3000             Возвращает 1
3001           Вызывает stbi__jpeg_reset(z)
3005     Возвращает 1
3006   Иначе
3007     Объявляет — int i,j,k,x,y;
3008     Цикл — for (j=0; j < z->img_mcu_y; ++j)
3009       Цикл — for (i=0; i < z->img_mcu_x; ++i)
3011         Цикл — for (k=0; k < z->scan_n; ++k)
3012           Объявляет — int n = z->order[k];
3015           Цикл — for (y=0; y < z->img_comp[n].v; ++y)
3016             Цикл — for (x=0; x < z->img_comp[n].h; ++x)
3017               Объявляет — int x2 = (i*z->img_comp[n].h + x);
3018               Объявляет — int y2 = (j*z->img_comp[n].v + y);
3019               Объявляет — short *data = z->img_comp[n].coeff + 64 * (x2 + y2 * z->img_comp[n].coeff_w);
3020               Если (!stbi__jpeg_decode_block_prog_dc(z, data, &z->huff_dc[z->img_comp[n].hd], n))
3021                 Возвращает 0
3027         Если (--z->todo <= 0)
3028           Если (z->code_bits < 24)
3028             Вызывает stbi__grow_buffer_unsafe(z)
3029           Если (!STBI__RESTART(z->marker))
3029             Возвращает 1
3030           Вызывает stbi__jpeg_reset(z)
3034     Возвращает 1
```

<a id="sym-2080699"></a>

## stbi__jpeg_dequantize

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3039 · function

```
void stbi__jpeg_dequantize(short * data,stbi__uint16 * dequant)
```

AST · строки 3039–3044

```
3041 Объявляет — int i;
3042 Цикл — for (i=0; i < 64; ++i)
3043   Обновляет data[i] операцией *= с dequant[i]
```

<a id="sym-2080700"></a>

## stbi__jpeg_finish

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3046 · function

```
void stbi__jpeg_finish(stbi__jpeg * z)
```

AST · строки 3046–3063

```
3048 Если (z->progressive)
3050   Объявляет — int i,j,n;
3051   Цикл — for (n=0; n < z->s->img_n; ++n)
3052     Объявляет — int w = (z->img_comp[n].x+7) >> 3;
3053     Объявляет — int h = (z->img_comp[n].y+7) >> 3;
3054     Цикл — for (j=0; j < h; ++j)
3055       Цикл — for (i=0; i < w; ++i)
3056         Объявляет — short *data = z->img_comp[n].coeff + 64 * (i + j * z->img_comp[n].coeff_w);
3057         Вызывает stbi__jpeg_dequantize(data, z->dequant[z->img_comp[n].tq])
3058         Вызывает z->idct_block_kernel(z->img_comp[n].data+z->img_comp[n].w2*j*8+i*8, z->img_comp[n].w2, data)
```

<a id="sym-2080701"></a>

## stbi__process_marker

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3065 · function

```
int stbi__process_marker(stbi__jpeg * z,int m)
```

AST · строки 3065–3165

```
3067 Объявляет — int L;
3068 Выбор ветви — switch (m)
3069   Ветка STBI__MARKER_none
3070     Возвращает stbi__err("expected marker","Corrupt JPEG")
3072   Ветка 0xDD
3073     Если (stbi__get16be(z->s) != 4)
3073       Возвращает stbi__err("bad DRI len","Corrupt JPEG")
3074     Записывает в z->restart_interval значение stbi__get16be(z->s)
3075     Возвращает 1
3077   Ветка 0xDB
3078     Записывает в L значение stbi__get16be(z->s)-2
3079     Цикл с условием — while (L > 0)
3080       Объявляет — int q = stbi__get8(z->s);
3081       Объявляет — int p = q >> 4, sixteen = (p != 0);
3082       Объявляет — int t = q & 15,i;
3083       Если (p != 0 && p != 1)
3083         Возвращает stbi__err("bad DQT type","Corrupt JPEG")
3084       Если (t > 3)
3084         Возвращает stbi__err("bad DQT table","Corrupt JPEG")
3086       Цикл — for (i=0; i < 64; ++i)
3087         Записывает в z->dequant[t][stbi__jpeg_dezigzag[i]] значение (stbi__uint16)(sixteen ? stbi__get16be(z->s) : stbi__get8(z->s))
3088       Обновляет L операцией -= с (sixteen ? 129 : 65)
3090     Возвращает L==0
3092   Ветка 0xC4
3093     Записывает в L значение stbi__get16be(z->s)-2
3094     Цикл с условием — while (L > 0)
3095       Объявляет — stbi_uc *v;
3096       Объявляет — int sizes[16],i,n=0;
3097       Объявляет — int q = stbi__get8(z->s);
3098       Объявляет — int tc = q >> 4;
3099       Объявляет — int th = q & 15;
3100       Если (tc > 1 || th > 3)
3100         Возвращает stbi__err("bad DHT header","Corrupt JPEG")
3101       Цикл — for (i=0; i < 16; ++i)
3102         Записывает в sizes[i] значение stbi__get8(z->s)
3103         Обновляет n операцией += с sizes[i]
3105       Обновляет L операцией -= с 17
3106       Если (tc == 0)
3107         Если (!stbi__build_huffman(z->huff_dc+th, sizes))
3107           Возвращает 0
3108         Записывает в v значение z->huff_dc[th].values
3109       Иначе
3110         Если (!stbi__build_huffman(z->huff_ac+th, sizes))
3110           Возвращает 0
3111         Записывает в v значение z->huff_ac[th].values
3113       Цикл — for (i=0; i < n; ++i)
3114         Записывает в v[i] значение stbi__get8(z->s)
3115       Если (tc != 0)
3116         Вызывает stbi__build_fast_ac(z->fast_ac[th], z->huff_ac + th)
3117       Обновляет L операцией -= с n
3119     Возвращает L==0
3123 Если ((m >= 0xE0 && m <= 0xEF) || m == 0xFE)
3124   Записывает в L значение stbi__get16be(z->s)
3125   Если (L < 2)
3126     Если (m == 0xFE)
3127       Возвращает stbi__err("bad COM len","Corrupt JPEG")
3128     Иначе
3129       Возвращает stbi__err("bad APP len","Corrupt JPEG")
3131   Обновляет L операцией -= с 2
3133   Если (m == 0xE0 && L >= 5)
3134     Объявляет — static const unsigned char tag[5] = {'J','F','I','F','\0'};
3135     Объявляет — int ok = 1;
3136     Объявляет — int i;
3137     Цикл — for (i=0; i < 5; ++i)
3138       Если (stbi__get8(z->s) != tag[i])
3139         Записывает в ok значение 0
3140     Обновляет L операцией -= с 5
3141     Если (ok)
3142       Записывает в z->jfif значение 1
3143   Иначе
3143     Если (m == 0xEE && L >= 12)
3144       Объявляет — static const unsigned char tag[6] = {'A','d','o','b','e','\0'};
3145       Объявляет — int ok = 1;
3146       Объявляет — int i;
3147       Цикл — for (i=0; i < 6; ++i)
3148         Если (stbi__get8(z->s) != tag[i])
3149           Записывает в ok значение 0
3150       Обновляет L операцией -= с 6
3151       Если (ok)
3152         Вызывает stbi__get8(z->s)
3153         Вызывает stbi__get16be(z->s)
3154         Вызывает stbi__get16be(z->s)
3155         Записывает в z->app14_color_transform значение stbi__get8(z->s)
3156         Обновляет L операцией -= с 6
3160   Вызывает stbi__skip(z->s, L)
3161   Возвращает 1
3164 Возвращает stbi__err("unknown marker","Corrupt JPEG")
```

<a id="sym-2080702"></a>

## stbi__process_scan_header

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3168 · function

```
int stbi__process_scan_header(stbi__jpeg * z)
```

AST · строки 3168–3205

```
3170 Объявляет — int i;
3171 Объявляет — int Ls = stbi__get16be(z->s);
3172 Записывает в z->scan_n значение stbi__get8(z->s)
3173 Если (z->scan_n < 1 || z->scan_n > 4 || z->scan_n > (int) z->s->img_n)
3173   Возвращает stbi__err("bad SOS component count","Corrupt JPEG")
3174 Если (Ls != 6+2*z->scan_n)
3174   Возвращает stbi__err("bad SOS len","Corrupt JPEG")
3175 Цикл — for (i=0; i < z->scan_n; ++i)
3176   Объявляет — int id = stbi__get8(z->s), which;
3177   Объявляет — int q = stbi__get8(z->s);
3178   Цикл — for (which = 0; which < z->s->img_n; ++which)
3179     Если (z->img_comp[which].id == id)
3180       Выходит из ближайшего цикла или switch — break;
3181   Если (which == z->s->img_n)
3181     Возвращает 0
3182   Записывает в z->img_comp[which].hd значение q >> 4
3182   Если (z->img_comp[which].hd > 3)
3182     Возвращает stbi__err("bad DC huff","Corrupt JPEG")
3183   Записывает в z->img_comp[which].ha значение q & 15
3183   Если (z->img_comp[which].ha > 3)
3183     Возвращает stbi__err("bad AC huff","Corrupt JPEG")
3184   Записывает в z->order[i] значение which
3188 Объявляет — int aa;
3189 Записывает в z->spec_start значение stbi__get8(z->s)
3190 Записывает в z->spec_end значение stbi__get8(z->s)
3191 Записывает в aa значение stbi__get8(z->s)
3192 Записывает в z->succ_high значение (aa >> 4)
3193 Записывает в z->succ_low значение (aa & 15)
3194 Если (z->progressive)
3195   Если (z->spec_start > 63 || z->spec_end > 63 || z->spec_start > z->spec_end || z->succ_high > 13 || z->succ_low > 13)
3196     Возвращает stbi__err("bad SOS", "Corrupt JPEG")
3197 Иначе
3198   Если (z->spec_start != 0)
3198     Возвращает stbi__err("bad SOS","Corrupt JPEG")
3199   Если (z->succ_high != 0 || z->succ_low != 0)
3199     Возвращает stbi__err("bad SOS","Corrupt JPEG")
3200   Записывает в z->spec_end значение 63
3204 Возвращает 1
```

<a id="sym-2080703"></a>

## stbi__free_jpeg_components

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3207 · function

```
int stbi__free_jpeg_components(stbi__jpeg * z,int ncomp,int why)
```

AST · строки 3207–3227

```
3209 Объявляет — int i;
3210 Цикл — for (i=0; i < ncomp; ++i)
3211   Если (z->img_comp[i].raw_data)
3212     Вызывает STBI_FREE(z->img_comp[i].raw_data)
3213     Записывает в z->img_comp[i].raw_data значение NULL
3214     Записывает в z->img_comp[i].data значение NULL
3216   Если (z->img_comp[i].raw_coeff)
3217     Вызывает STBI_FREE(z->img_comp[i].raw_coeff)
3218     Записывает в z->img_comp[i].raw_coeff значение 0
3219     Записывает в z->img_comp[i].coeff значение 0
3221   Если (z->img_comp[i].linebuf)
3222     Вызывает STBI_FREE(z->img_comp[i].linebuf)
3223     Записывает в z->img_comp[i].linebuf значение NULL
3226 Возвращает why
```

<a id="sym-2080704"></a>

## stbi__process_frame_header

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3229 · function

```
int stbi__process_frame_header(stbi__jpeg * z,int scan)
```

AST · строки 3229–3312

```
3231 Объявляет — stbi__context *s = z->s;
3232 Объявляет — int Lf,p,i,q, h_max=1,v_max=1,c;
3233 Записывает в Lf значение stbi__get16be(s)
3233 Если (Lf < 11)
3233   Возвращает stbi__err("bad SOF len","Corrupt JPEG")
3234 Записывает в p значение stbi__get8(s)
3234 Если (p != 8)
3234   Возвращает stbi__err("only 8-bit","JPEG format not supported: 8-bit only")
3235 Записывает в s->img_y значение stbi__get16be(s)
3235 Если (s->img_y == 0)
3235   Возвращает stbi__err("no header height", "JPEG format not supported: delayed height")
3236 Записывает в s->img_x значение stbi__get16be(s)
3236 Если (s->img_x == 0)
3236   Возвращает stbi__err("0 width","Corrupt JPEG")
3237 Если (s->img_y > STBI_MAX_DIMENSIONS)
3237   Возвращает stbi__err("too large","Very large image (corrupt?)")
3238 Если (s->img_x > STBI_MAX_DIMENSIONS)
3238   Возвращает stbi__err("too large","Very large image (corrupt?)")
3239 Записывает в c значение stbi__get8(s)
3240 Если (c != 3 && c != 1 && c != 4)
3240   Возвращает stbi__err("bad component count","Corrupt JPEG")
3241 Записывает в s->img_n значение c
3242 Цикл — for (i=0; i < c; ++i)
3243   Записывает в z->img_comp[i].data значение NULL
3244   Записывает в z->img_comp[i].linebuf значение NULL
3247 Если (Lf != 8+3*s->img_n)
3247   Возвращает stbi__err("bad SOF len","Corrupt JPEG")
3249 Записывает в z->rgb значение 0
3250 Цикл — for (i=0; i < s->img_n; ++i)
3251   Объявляет — static const unsigned char rgb[3] = { 'R', 'G', 'B' };
3252   Записывает в z->img_comp[i].id значение stbi__get8(s)
3253   Если (s->img_n == 3 && z->img_comp[i].id == rgb[i])
3254     Операция — ++z->rgb
3255   Записывает в q значение stbi__get8(s)
3256   Записывает в z->img_comp[i].h значение (q >> 4)
3256   Если (!z->img_comp[i].h || z->img_comp[i].h > 4)
3256     Возвращает stbi__err("bad H","Corrupt JPEG")
3257   Записывает в z->img_comp[i].v значение q & 15
3257   Если (!z->img_comp[i].v || z->img_comp[i].v > 4)
3257     Возвращает stbi__err("bad V","Corrupt JPEG")
3258   Записывает в z->img_comp[i].tq значение stbi__get8(s)
3258   Если (z->img_comp[i].tq > 3)
3258     Возвращает stbi__err("bad TQ","Corrupt JPEG")
3261 Если (scan != STBI__SCAN_load)
3261   Возвращает 1
3263 Если (!stbi__mad3sizes_valid(s->img_x, s->img_y, s->img_n, 0))
3263   Возвращает stbi__err("too large", "Image too large to decode")
3265 Цикл — for (i=0; i < s->img_n; ++i)
3266   Если (z->img_comp[i].h > h_max)
3266     Записывает в h_max значение z->img_comp[i].h
3267   Если (z->img_comp[i].v > v_max)
3267     Записывает в v_max значение z->img_comp[i].v
3271 Записывает в z->img_h_max значение h_max
3272 Записывает в z->img_v_max значение v_max
3273 Записывает в z->img_mcu_w значение h_max * 8
3274 Записывает в z->img_mcu_h значение v_max * 8
3276 Записывает в z->img_mcu_x значение (s->img_x + z->img_mcu_w-1) / z->img_mcu_w
3277 Записывает в z->img_mcu_y значение (s->img_y + z->img_mcu_h-1) / z->img_mcu_h
3279 Цикл — for (i=0; i < s->img_n; ++i)
3281   Записывает в z->img_comp[i].x значение (s->img_x * z->img_comp[i].h + h_max-1) / h_max
3282   Записывает в z->img_comp[i].y значение (s->img_y * z->img_comp[i].v + v_max-1) / v_max
3290   Записывает в z->img_comp[i].w2 значение z->img_mcu_x * z->img_comp[i].h * 8
3291   Записывает в z->img_comp[i].h2 значение z->img_mcu_y * z->img_comp[i].v * 8
3292   Записывает в z->img_comp[i].coeff значение 0
3293   Записывает в z->img_comp[i].raw_coeff значение 0
3294   Записывает в z->img_comp[i].linebuf значение NULL
3295   Записывает в z->img_comp[i].raw_data значение stbi__malloc_mad2(z->img_comp[i].w2, z->img_comp[i].h2, 15)
3296   Если (z->img_comp[i].raw_data == NULL)
3297     Возвращает stbi__free_jpeg_components(z, i+1, stbi__err("outofmem", "Out of memory"))
3299   Записывает в z->img_comp[i].data значение (stbi_uc*) (((size_t) z->img_comp[i].raw_data + 15) & ~15)
3300   Если (z->progressive)
3302     Записывает в z->img_comp[i].coeff_w значение z->img_comp[i].w2 / 8
3303     Записывает в z->img_comp[i].coeff_h значение z->img_comp[i].h2 / 8
3304     Записывает в z->img_comp[i].raw_coeff значение stbi__malloc_mad3(z->img_comp[i].w2, z->img_comp[i].h2, sizeof(short), 15)
3305     Если (z->img_comp[i].raw_coeff == NULL)
3306       Возвращает stbi__free_jpeg_components(z, i+1, stbi__err("outofmem", "Out of memory"))
3307     Записывает в z->img_comp[i].coeff значение (short*) (((size_t) z->img_comp[i].raw_coeff + 15) & ~15)
3311 Возвращает 1
```

<a id="sym-2080705"></a>

## stbi__decode_jpeg_header

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3323 · function

```
int stbi__decode_jpeg_header(stbi__jpeg * z,int scan)
```

AST · строки 3323–3345

```
3325 Объявляет — int m;
3326 Записывает в z->jfif значение 0
3327 Записывает в z->app14_color_transform значение -1
3328 Записывает в z->marker значение STBI__MARKER_none
3329 Записывает в m значение stbi__get_marker(z)
3330 Если (!stbi__SOI(m))
3330   Возвращает stbi__err("no SOI","Corrupt JPEG")
3331 Если (scan == STBI__SCAN_type)
3331   Возвращает 1
3332 Записывает в m значение stbi__get_marker(z)
3333 Цикл с условием — while (!stbi__SOF(m))
3334   Если (!stbi__process_marker(z,m))
3334     Возвращает 0
3335   Записывает в m значение stbi__get_marker(z)
3336   Цикл с условием — while (m == STBI__MARKER_none)
3338     Если (stbi__at_eof(z->s))
3338       Возвращает stbi__err("no SOF", "Corrupt JPEG")
3339     Записывает в m значение stbi__get_marker(z)
3342 Записывает в z->progressive значение stbi__SOF_progressive(m)
3343 Если (!stbi__process_frame_header(z, scan))
3343   Возвращает 0
3344 Возвращает 1
```

<a id="sym-2080706"></a>

## stbi__decode_jpeg_image

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3348 · function

```
int stbi__decode_jpeg_image(stbi__jpeg * j)
```

AST · строки 3348–3386

```
3350 Объявляет — int m;
3351 Цикл — for (m = 0; m < 4; m++)
3352   Записывает в j->img_comp[m].raw_data значение NULL
3353   Записывает в j->img_comp[m].raw_coeff значение NULL
3355 Записывает в j->restart_interval значение 0
3356 Если (!stbi__decode_jpeg_header(j, STBI__SCAN_load))
3356   Возвращает 0
3357 Записывает в m значение stbi__get_marker(j)
3358 Цикл с условием — while (!stbi__EOI(m))
3359   Если (stbi__SOS(m))
3360     Если (!stbi__process_scan_header(j))
3360       Возвращает 0
3361     Если (!stbi__parse_entropy_coded_data(j))
3361       Возвращает 0
3362     Если (j->marker == STBI__MARKER_none )
3364       Цикл с условием — while (!stbi__at_eof(j->s))
3365         Объявляет — int x = stbi__get8(j->s);
3366         Если (x == 255)
3367           Записывает в j->marker значение stbi__get8(j->s)
3368           Выходит из ближайшего цикла или switch — break;
3373   Иначе
3373     Если (stbi__DNL(m))
3374       Объявляет — int Ld = stbi__get16be(j->s);
3375       Объявляет — stbi__uint32 NL = stbi__get16be(j->s);
3376       Если (Ld != 4)
3376         Возвращает stbi__err("bad DNL len", "Corrupt JPEG")
3377       Если (NL != j->s->img_y)
3377         Возвращает stbi__err("bad DNL height", "Corrupt JPEG")
3378     Иначе
3379       Если (!stbi__process_marker(j, m))
3379         Возвращает 0
3381   Записывает в m значение stbi__get_marker(j)
3383 Если (j->progressive)
3384   Вызывает stbi__jpeg_finish(j)
3385 Возвращает 1
```

<a id="sym-2080707"></a>

## resample_row_1

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3395 · function

```
stbi_uc * resample_row_1(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3395–3402

```
3397 Вызывает STBI_NOTUSED(out)
3398 Вызывает STBI_NOTUSED(in_far)
3399 Вызывает STBI_NOTUSED(w)
3400 Вызывает STBI_NOTUSED(hs)
3401 Возвращает in_near
```

<a id="sym-2080708"></a>

## stbi__resample_row_v_2

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3404 · function

```
stbi_uc * stbi__resample_row_v_2(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3404–3412

```
3407 Объявляет — int i;
3408 Вызывает STBI_NOTUSED(hs)
3409 Цикл — for (i=0; i < w; ++i)
3410   Записывает в out[i] значение stbi__div4(3*in_near[i] + in_far[i] + 2)
3411 Возвращает out
```

<a id="sym-2080709"></a>

## stbi__resample_row_h_2

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3414 · function

```
stbi_uc * stbi__resample_row_h_2(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3414–3440

```
3417 Объявляет — int i;
3418 Объявляет — stbi_uc *input = in_near;
3420 Если (w == 1)
3422   Записывает в out[0] значение out[1] = input[0]
3423   Возвращает out
3426 Записывает в out[0] значение input[0]
3427 Записывает в out[1] значение stbi__div4(input[0]*3 + input[1] + 2)
3428 Цикл — for (i=1; i < w-1; ++i)
3429   Объявляет — int n = 3*input[i]+2;
3430   Записывает в out[i*2+0] значение stbi__div4(n+input[i-1])
3431   Записывает в out[i*2+1] значение stbi__div4(n+input[i+1])
3433 Записывает в out[i*2+0] значение stbi__div4(input[w-2]*3 + input[w-1] + 2)
3434 Записывает в out[i*2+1] значение input[w-1]
3436 Вызывает STBI_NOTUSED(in_far)
3437 Вызывает STBI_NOTUSED(hs)
3439 Возвращает out
```

<a id="sym-2080710"></a>

## stbi__resample_row_hv_2

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3444 · function

```
stbi_uc * stbi__resample_row_hv_2(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3444–3466

```
3447 Объявляет — int i,t0,t1;
3448 Если (w == 1)
3449   Записывает в out[0] значение out[1] = stbi__div4(3*in_near[0] + in_far[0] + 2)
3450   Возвращает out
3453 Записывает в t1 значение 3*in_near[0] + in_far[0]
3454 Записывает в out[0] значение stbi__div4(t1+2)
3455 Цикл — for (i=1; i < w; ++i)
3456   Записывает в t0 значение t1
3457   Записывает в t1 значение 3*in_near[i]+in_far[i]
3458   Записывает в out[i*2-1] значение stbi__div16(3*t0 + t1 + 8)
3459   Записывает в out[i*2 ] значение stbi__div16(3*t1 + t0 + 8)
3461 Записывает в out[w*2-1] значение stbi__div4(t1+2)
3463 Вызывает STBI_NOTUSED(hs)
3465 Возвращает out
```

<a id="sym-2080711"></a>

## stbi__resample_row_hv_2_simd

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3469 · function

```
stbi_uc * stbi__resample_row_hv_2_simd(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3469–3582

```
3472 Объявляет — int i=0,t0,t1;
3474 Если (w == 1)
3475   Записывает в out[0] значение out[1] = stbi__div4(3*in_near[0] + in_far[0] + 2)
3476   Возвращает out
3479 Записывает в t1 значение 3*in_near[0] + in_far[0]
3483 Цикл — for (; i < ((w-1) & ~7); i += 8)
3484   Ветка препроцессора — #if defined(STBI_SSE2)
3487     Объявляет — __m128i zero = _mm_setzero_si128();
3488     Объявляет — __m128i farb = _mm_loadl_epi64((__m128i *) (in_far + i));
3489     Объявляет — __m128i nearb = _mm_loadl_epi64((__m128i *) (in_near + i));
3490     Объявляет — __m128i farw = _mm_unpacklo_epi8(farb, zero);
3491     Объявляет — __m128i nearw = _mm_unpacklo_epi8(nearb, zero);
3492     Объявляет — __m128i diff = _mm_sub_epi16(farw, nearw);
3493     Объявляет — __m128i nears = _mm_slli_epi16(nearw, 2);
3494     Объявляет — __m128i curr = _mm_add_epi16(nears, diff);
3501     Объявляет — __m128i prv0 = _mm_slli_si128(curr, 2);
3502     Объявляет — __m128i nxt0 = _mm_srli_si128(curr, 2);
3503     Объявляет — __m128i prev = _mm_insert_epi16(prv0, t1, 0);
3504     Объявляет — __m128i next = _mm_insert_epi16(nxt0, 3*in_near[i+8] + in_far[i+8], 7);
3510     Объявляет — __m128i bias = _mm_set1_epi16(8);
3511     Объявляет — __m128i curs = _mm_slli_epi16(curr, 2);
3512     Объявляет — __m128i prvd = _mm_sub_epi16(prev, curr);
3513     Объявляет — __m128i nxtd = _mm_sub_epi16(next, curr);
3514     Объявляет — __m128i curb = _mm_add_epi16(curs, bias);
3515     Объявляет — __m128i even = _mm_add_epi16(prvd, curb);
3516     Объявляет — __m128i odd = _mm_add_epi16(nxtd, curb);
3519     Объявляет — __m128i int0 = _mm_unpacklo_epi16(even, odd);
3520     Объявляет — __m128i int1 = _mm_unpackhi_epi16(even, odd);
3521     Объявляет — __m128i de0 = _mm_srli_epi16(int0, 4);
3522     Объявляет — __m128i de1 = _mm_srli_epi16(int1, 4);
3525     Объявляет — __m128i outv = _mm_packus_epi16(de0, de1);
3526     Вызывает _mm_storeu_si128((__m128i *) (out + i*2), outv)
3527     Ветка препроцессора — #elif defined(STBI_NEON)
3530       Объявляет — uint8x8_t farb = vld1_u8(in_far + i);
3531       Объявляет — uint8x8_t nearb = vld1_u8(in_near + i);
3532       Объявляет — int16x8_t diff = vreinterpretq_s16_u16(vsubl_u8(farb, nearb));
3533       Объявляет — int16x8_t nears = vreinterpretq_s16_u16(vshll_n_u8(nearb, 2));
3534       Объявляет — int16x8_t curr = vaddq_s16(nears, diff);
3541       Объявляет — int16x8_t prv0 = vextq_s16(curr, curr, 7);
3542       Объявляет — int16x8_t nxt0 = vextq_s16(curr, curr, 1);
3543       Объявляет — int16x8_t prev = vsetq_lane_s16(t1, prv0, 0);
3544       Объявляет — int16x8_t next = vsetq_lane_s16(3*in_near[i+8] + in_far[i+8], nxt0, 7);
3550       Объявляет — int16x8_t curs = vshlq_n_s16(curr, 2);
3551       Объявляет — int16x8_t prvd = vsubq_s16(prev, curr);
3552       Объявляет — int16x8_t nxtd = vsubq_s16(next, curr);
3553       Объявляет — int16x8_t even = vaddq_s16(curs, prvd);
3554       Объявляет — int16x8_t odd = vaddq_s16(curs, nxtd);
3557       Объявляет — uint8x8x2_t o;
3558       Записывает в o.val[0] значение vqrshrun_n_s16(even, 4)
3559       Записывает в o.val[1] значение vqrshrun_n_s16(odd, 4)
3560       Вызывает vst2_u8(out + i*2, o)
3564   Записывает в t1 значение 3*in_near[i+7] + in_far[i+7]
3567 Записывает в t0 значение t1
3568 Записывает в t1 значение 3*in_near[i] + in_far[i]
3569 Записывает в out[i*2] значение stbi__div16(3*t1 + t0 + 8)
3571 Цикл — for (++i; i < w; ++i)
3572   Записывает в t0 значение t1
3573   Записывает в t1 значение 3*in_near[i]+in_far[i]
3574   Записывает в out[i*2-1] значение stbi__div16(3*t0 + t1 + 8)
3575   Записывает в out[i*2 ] значение stbi__div16(3*t1 + t0 + 8)
3577 Записывает в out[w*2-1] значение stbi__div4(t1+2)
3579 Вызывает STBI_NOTUSED(hs)
3581 Возвращает out
```

<a id="sym-2080712"></a>

## stbi__resample_row_generic

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3585 · function

```
stbi_uc * stbi__resample_row_generic(stbi_uc * out,stbi_uc * in_near,stbi_uc * in_far,int w,int hs)
```

AST · строки 3585–3594

```
3588 Объявляет — int i,j;
3589 Вызывает STBI_NOTUSED(in_far)
3590 Цикл — for (i=0; i < w; ++i)
3591   Цикл — for (j=0; j < hs; ++j)
3592     Записывает в out[i*hs+j] значение in_near[i]
3593 Возвращает out
```

<a id="sym-2080713"></a>

## stbi__YCbCr_to_RGB_row

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3599 · function

```
void stbi__YCbCr_to_RGB_row(stbi_uc * out,const stbi_uc * y,const stbi_uc * pcb,const stbi_uc * pcr,int count,int step)
```

AST · строки 3599–3622

```
3601 Объявляет — int i;
3602 Цикл — for (i=0; i < count; ++i)
3603   Объявляет — int y_fixed = (y[i] << 20) + (1<<19);
3604   Объявляет — int r,g,b;
3605   Объявляет — int cr = pcr[i] - 128;
3606   Объявляет — int cb = pcb[i] - 128;
3607   Записывает в r значение y_fixed + cr* stbi__float2fixed(1.40200f)
3608   Записывает в g значение y_fixed + (cr*-stbi__float2fixed(0.71414f)) + ((cb*-stbi__float2fixed(0.34414f)) & 0xffff0000)
3609   Записывает в b значение y_fixed + cb* stbi__float2fixed(1.77200f)
3610   Обновляет r операцией >>= с 20
3611   Обновляет g операцией >>= с 20
3612   Обновляет b операцией >>= с 20
3613   Если ((unsigned) r > 255)
3613     Если (r < 0)
3613       Записывает в r значение 0
3613     Иначе
3613       Записывает в r значение 255
3614   Если ((unsigned) g > 255)
3614     Если (g < 0)
3614       Записывает в g значение 0
3614     Иначе
3614       Записывает в g значение 255
3615   Если ((unsigned) b > 255)
3615     Если (b < 0)
3615       Записывает в b значение 0
3615     Иначе
3615       Записывает в b значение 255
3616   Записывает в out[0] значение (stbi_uc)r
3617   Записывает в out[1] значение (stbi_uc)g
3618   Записывает в out[2] значение (stbi_uc)b
3619   Записывает в out[3] значение 255
3620   Обновляет out операцией += с step
```

<a id="sym-2080714"></a>

## stbi__YCbCr_to_RGB_simd

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3625 · function

```
void stbi__YCbCr_to_RGB_simd(stbi_uc * out,stbi_uc const * y,stbi_uc const * pcb,stbi_uc const * pcr,int count,int step)
```

AST · строки 3625–3756

```
3627 Объявляет — int i = 0;
3629 Ветка препроцессора — #ifdef STBI_SSE2
3633   Если (step == 4)
3635     Объявляет — __m128i signflip = _mm_set1_epi8(-0x80);
3636     Объявляет — __m128i cr_const0 = _mm_set1_epi16( (short) ( 1.40200f*4096.0f+0.5f));
3637     Объявляет — __m128i cr_const1 = _mm_set1_epi16( - (short) ( 0.71414f*4096.0f+0.5f));
3638     Объявляет — __m128i cb_const0 = _mm_set1_epi16( - (short) ( 0.34414f*4096.0f+0.5f));
3639     Объявляет — __m128i cb_const1 = _mm_set1_epi16( (short) ( 1.77200f*4096.0f+0.5f));
3640     Объявляет — __m128i y_bias = _mm_set1_epi8((char) (unsigned char) 128);
3641     Объявляет — __m128i xw = _mm_set1_epi16(255);
3643     Цикл — for (; i+7 < count; i += 8)
3645       Объявляет — __m128i y_bytes = _mm_loadl_epi64((__m128i *) (y+i));
3646       Объявляет — __m128i cr_bytes = _mm_loadl_epi64((__m128i *) (pcr+i));
3647       Объявляет — __m128i cb_bytes = _mm_loadl_epi64((__m128i *) (pcb+i));
3648       Объявляет — __m128i cr_biased = _mm_xor_si128(cr_bytes, signflip);
3649       Объявляет — __m128i cb_biased = _mm_xor_si128(cb_bytes, signflip);
3652       Объявляет — __m128i yw = _mm_unpacklo_epi8(y_bias, y_bytes);
3653       Объявляет — __m128i crw = _mm_unpacklo_epi8(_mm_setzero_si128(), cr_biased);
3654       Объявляет — __m128i cbw = _mm_unpacklo_epi8(_mm_setzero_si128(), cb_biased);
3657       Объявляет — __m128i yws = _mm_srli_epi16(yw, 4);
3658       Объявляет — __m128i cr0 = _mm_mulhi_epi16(cr_const0, crw);
3659       Объявляет — __m128i cb0 = _mm_mulhi_epi16(cb_const0, cbw);
3660       Объявляет — __m128i cb1 = _mm_mulhi_epi16(cbw, cb_const1);
3661       Объявляет — __m128i cr1 = _mm_mulhi_epi16(crw, cr_const1);
3662       Объявляет — __m128i rws = _mm_add_epi16(cr0, yws);
3663       Объявляет — __m128i gwt = _mm_add_epi16(cb0, yws);
3664       Объявляет — __m128i bws = _mm_add_epi16(yws, cb1);
3665       Объявляет — __m128i gws = _mm_add_epi16(gwt, cr1);
3668       Объявляет — __m128i rw = _mm_srai_epi16(rws, 4);
3669       Объявляет — __m128i bw = _mm_srai_epi16(bws, 4);
3670       Объявляет — __m128i gw = _mm_srai_epi16(gws, 4);
3673       Объявляет — __m128i brb = _mm_packus_epi16(rw, bw);
3674       Объявляет — __m128i gxb = _mm_packus_epi16(gw, xw);
3677       Объявляет — __m128i t0 = _mm_unpacklo_epi8(brb, gxb);
3678       Объявляет — __m128i t1 = _mm_unpackhi_epi8(brb, gxb);
3679       Объявляет — __m128i o0 = _mm_unpacklo_epi16(t0, t1);
3680       Объявляет — __m128i o1 = _mm_unpackhi_epi16(t0, t1);
3683       Вызывает _mm_storeu_si128((__m128i *) (out + 0), o0)
3684       Вызывает _mm_storeu_si128((__m128i *) (out + 16), o1)
3685       Обновляет out операцией += с 32
3690 Ветка препроцессора — #ifdef STBI_NEON
3692   Если (step == 4)
3694     Объявляет — uint8x8_t signflip = vdup_n_u8(0x80);
3695     Объявляет — int16x8_t cr_const0 = vdupq_n_s16( (short) ( 1.40200f*4096.0f+0.5f));
3696     Объявляет — int16x8_t cr_const1 = vdupq_n_s16( - (short) ( 0.71414f*4096.0f+0.5f));
3697     Объявляет — int16x8_t cb_const0 = vdupq_n_s16( - (short) ( 0.34414f*4096.0f+0.5f));
3698     Объявляет — int16x8_t cb_const1 = vdupq_n_s16( (short) ( 1.77200f*4096.0f+0.5f));
3700     Цикл — for (; i+7 < count; i += 8)
3702       Объявляет — uint8x8_t y_bytes = vld1_u8(y + i);
3703       Объявляет — uint8x8_t cr_bytes = vld1_u8(pcr + i);
3704       Объявляет — uint8x8_t cb_bytes = vld1_u8(pcb + i);
3705       Объявляет — int8x8_t cr_biased = vreinterpret_s8_u8(vsub_u8(cr_bytes, signflip));
3706       Объявляет — int8x8_t cb_biased = vreinterpret_s8_u8(vsub_u8(cb_bytes, signflip));
3709       Объявляет — int16x8_t yws = vreinterpretq_s16_u16(vshll_n_u8(y_bytes, 4));
3710       Объявляет — int16x8_t crw = vshll_n_s8(cr_biased, 7);
3711       Объявляет — int16x8_t cbw = vshll_n_s8(cb_biased, 7);
3714       Объявляет — int16x8_t cr0 = vqdmulhq_s16(crw, cr_const0);
3715       Объявляет — int16x8_t cb0 = vqdmulhq_s16(cbw, cb_const0);
3716       Объявляет — int16x8_t cr1 = vqdmulhq_s16(crw, cr_const1);
3717       Объявляет — int16x8_t cb1 = vqdmulhq_s16(cbw, cb_const1);
3718       Объявляет — int16x8_t rws = vaddq_s16(yws, cr0);
3719       Объявляет — int16x8_t gws = vaddq_s16(vaddq_s16(yws, cb0), cr1);
3720       Объявляет — int16x8_t bws = vaddq_s16(yws, cb1);
3723       Объявляет — uint8x8x4_t o;
3724       Записывает в o.val[0] значение vqrshrun_n_s16(rws, 4)
3725       Записывает в o.val[1] значение vqrshrun_n_s16(gws, 4)
3726       Записывает в o.val[2] значение vqrshrun_n_s16(bws, 4)
3727       Записывает в o.val[3] значение vdup_n_u8(255)
3730       Вызывает vst4_u8(out, o)
3731       Обновляет out операцией += с 8*4
3736 Цикл — for (; i < count; ++i)
3737   Объявляет — int y_fixed = (y[i] << 20) + (1<<19);
3738   Объявляет — int r,g,b;
3739   Объявляет — int cr = pcr[i] - 128;
3740   Объявляет — int cb = pcb[i] - 128;
3741   Записывает в r значение y_fixed + cr* stbi__float2fixed(1.40200f)
3742   Записывает в g значение y_fixed + cr*-stbi__float2fixed(0.71414f) + ((cb*-stbi__float2fixed(0.34414f)) & 0xffff0000)
3743   Записывает в b значение y_fixed + cb* stbi__float2fixed(1.77200f)
3744   Обновляет r операцией >>= с 20
3745   Обновляет g операцией >>= с 20
3746   Обновляет b операцией >>= с 20
3747   Если ((unsigned) r > 255)
3747     Если (r < 0)
3747       Записывает в r значение 0
3747     Иначе
3747       Записывает в r значение 255
3748   Если ((unsigned) g > 255)
3748     Если (g < 0)
3748       Записывает в g значение 0
3748     Иначе
3748       Записывает в g значение 255
3749   Если ((unsigned) b > 255)
3749     Если (b < 0)
3749       Записывает в b значение 0
3749     Иначе
3749       Записывает в b значение 255
3750   Записывает в out[0] значение (stbi_uc)r
3751   Записывает в out[1] значение (stbi_uc)g
3752   Записывает в out[2] значение (stbi_uc)b
3753   Записывает в out[3] значение 255
3754   Обновляет out операцией += с step
```

<a id="sym-2080715"></a>

## stbi__setup_jpeg

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3760 · function

```
void stbi__setup_jpeg(stbi__jpeg * j)
```

AST · строки 3760–3779

```
3762 Записывает в j->idct_block_kernel значение stbi__idct_block
3763 Записывает в j->YCbCr_to_RGB_kernel значение stbi__YCbCr_to_RGB_row
3764 Записывает в j->resample_row_hv_2_kernel значение stbi__resample_row_hv_2
3766 Ветка препроцессора — #ifdef STBI_SSE2
3767   Если (stbi__sse2_available())
3768     Записывает в j->idct_block_kernel значение stbi__idct_simd
3769     Записывает в j->YCbCr_to_RGB_kernel значение stbi__YCbCr_to_RGB_simd
3770     Записывает в j->resample_row_hv_2_kernel значение stbi__resample_row_hv_2_simd
3774 Ветка препроцессора — #ifdef STBI_NEON
3775   Записывает в j->idct_block_kernel значение stbi__idct_simd
3776   Записывает в j->YCbCr_to_RGB_kernel значение stbi__YCbCr_to_RGB_simd
3777   Записывает в j->resample_row_hv_2_kernel значение stbi__resample_row_hv_2_simd
```

<a id="sym-2080716"></a>

## stbi__cleanup_jpeg

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3782 · function

```
void stbi__cleanup_jpeg(stbi__jpeg * j)
```

Передаёт управление stbi__free_jpeg_components с аргументами j, j->s->img_n, 0. Сам вызов записан как отдельная инструкция.

AST · строки 3782–3785

```
3784 Вызывает stbi__free_jpeg_components(j, j->s->img_n, 0)
```

<a id="sym-2080717"></a>

## stbi__blinn_8x8

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3798 · function

```
stbi_uc stbi__blinn_8x8(stbi_uc x,stbi_uc y)
```

AST · строки 3798–3802

```
3800 Объявляет — unsigned int t = x*y + 128;
3801 Возвращает (stbi_uc) ((t + (t >>8)) >> 8)
```

<a id="sym-2080718"></a>

## load_jpeg_image

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3804 · function

```
stbi_uc * load_jpeg_image(stbi__jpeg * z,int * out_x,int * out_y,int * comp,int req_comp)
```

AST · строки 3804–3965

```
3806 Объявляет — int n, decode_n, is_rgb;
3807 Записывает в z->s->img_n значение 0
3810 Если (req_comp < 0 || req_comp > 4)
3810   Возвращает stbi__errpuc("bad req_comp", "Internal error")
3813 Если (!stbi__decode_jpeg_image(z))
3813   Вызывает stbi__cleanup_jpeg(z)
3813   Возвращает NULL
3816 Записывает в n значение req_comp ? req_comp : z->s->img_n >= 3 ? 3 : 1
3818 Записывает в is_rgb значение z->s->img_n == 3 && (z->rgb == 3 || (z->app14_color_transform == 0 && !z->jfif))
3820 Если (z->s->img_n == 3 && n < 3 && !is_rgb)
3821   Записывает в decode_n значение 1
3822 Иначе
3823   Записывает в decode_n значение z->s->img_n
3827 Если (decode_n <= 0)
3827   Вызывает stbi__cleanup_jpeg(z)
3827   Возвращает NULL
3831 Объявляет — int k;
3832 Объявляет — unsigned int i,j;
3833 Объявляет — stbi_uc *output;
3834 Объявляет — stbi_uc *coutput[4] = { NULL, NULL, NULL, NULL };
3836 Объявляет — stbi__resample res_comp[4];
3838 Цикл — for (k=0; k < decode_n; ++k)
3839   Объявляет — stbi__resample *r = &res_comp[k];
3843   Записывает в z->img_comp[k].linebuf значение (stbi_uc *) stbi__malloc(z->s->img_x + 3)
3844   Если (!z->img_comp[k].linebuf)
3844     Вызывает stbi__cleanup_jpeg(z)
3844     Возвращает stbi__errpuc("outofmem", "Out of memory")
3846   Записывает в r->hs значение z->img_h_max / z->img_comp[k].h
3847   Записывает в r->vs значение z->img_v_max / z->img_comp[k].v
3848   Записывает в r->ystep значение r->vs >> 1
3849   Записывает в r->w_lores значение (z->s->img_x + r->hs-1) / r->hs
3850   Записывает в r->ypos значение 0
3851   Записывает в r->line0 значение r->line1 = z->img_comp[k].data
3853   Если (r->hs == 1 && r->vs == 1)
3853     Записывает в r->resample значение resample_row_1
3854   Иначе
3854     Если (r->hs == 1 && r->vs == 2)
3854       Записывает в r->resample значение stbi__resample_row_v_2
3855     Иначе
3855       Если (r->hs == 2 && r->vs == 1)
3855         Записывает в r->resample значение stbi__resample_row_h_2
3856       Иначе
3856         Если (r->hs == 2 && r->vs == 2)
3856           Записывает в r->resample значение z->resample_row_hv_2_kernel
3857         Иначе
3857           Записывает в r->resample значение stbi__resample_row_generic
3861 Записывает в output значение (stbi_uc *) stbi__malloc_mad3(n, z->s->img_x, z->s->img_y, 1)
3862 Если (!output)
3862   Вызывает stbi__cleanup_jpeg(z)
3862   Возвращает stbi__errpuc("outofmem", "Out of memory")
3865 Цикл — for (j=0; j < z->s->img_y; ++j)
3866   Объявляет — stbi_uc *out = output + n * z->s->img_x * j;
3867   Цикл — for (k=0; k < decode_n; ++k)
3868     Объявляет — stbi__resample *r = &res_comp[k];
3869     Объявляет — int y_bot = r->ystep >= (r->vs >> 1);
3870     Записывает в coutput[k] значение r->resample(z->img_comp[k].linebuf, y_bot ? r->line1 : r->line0, y_bot ? r->line0 : r->line1, r->w_lores, r->hs)
3874     Если (++r->ystep >= r->vs)
3875       Записывает в r->ystep значение 0
3876       Записывает в r->line0 значение r->line1
3877       Если (++r->ypos < z->img_comp[k].y)
3878         Обновляет r->line1 операцией += с z->img_comp[k].w2
3881   Если (n >= 3)
3882     Объявляет — stbi_uc *y = coutput[0];
3883     Если (z->s->img_n == 3)
3884       Если (is_rgb)
3885         Цикл — for (i=0; i < z->s->img_x; ++i)
3886           Записывает в out[0] значение y[i]
3887           Записывает в out[1] значение coutput[1][i]
3888           Записывает в out[2] значение coutput[2][i]
3889           Записывает в out[3] значение 255
3890           Обновляет out операцией += с n
3892       Иначе
3893         Вызывает z->YCbCr_to_RGB_kernel(out, y, coutput[1], coutput[2], z->s->img_x, n)
3895     Иначе
3895       Если (z->s->img_n == 4)
3896         Если (z->app14_color_transform == 0)
3897           Цикл — for (i=0; i < z->s->img_x; ++i)
3898             Объявляет — stbi_uc m = coutput[3][i];
3899             Записывает в out[0] значение stbi__blinn_8x8(coutput[0][i], m)
3900             Записывает в out[1] значение stbi__blinn_8x8(coutput[1][i], m)
3901             Записывает в out[2] значение stbi__blinn_8x8(coutput[2][i], m)
3902             Записывает в out[3] значение 255
3903             Обновляет out операцией += с n
3905         Иначе
3905           Если (z->app14_color_transform == 2)
3906             Вызывает z->YCbCr_to_RGB_kernel(out, y, coutput[1], coutput[2], z->s->img_x, n)
3907             Цикл — for (i=0; i < z->s->img_x; ++i)
3908               Объявляет — stbi_uc m = coutput[3][i];
3909               Записывает в out[0] значение stbi__blinn_8x8(255 - out[0], m)
3910               Записывает в out[1] значение stbi__blinn_8x8(255 - out[1], m)
3911               Записывает в out[2] значение stbi__blinn_8x8(255 - out[2], m)
3912               Обновляет out операцией += с n
3914           Иначе
3915             Вызывает z->YCbCr_to_RGB_kernel(out, y, coutput[1], coutput[2], z->s->img_x, n)
3917       Иначе
3918         Цикл — for (i=0; i < z->s->img_x; ++i)
3919           Записывает в out[0] значение out[1] = out[2] = y[i]
3920           Записывает в out[3] значение 255
3921           Обновляет out операцией += с n
3923   Иначе
3924     Если (is_rgb)
3925       Если (n == 1)
3926         Цикл — for (i=0; i < z->s->img_x; ++i)
3927           Записывает в *out++ значение stbi__compute_y(coutput[0][i], coutput[1][i], coutput[2][i])
3928       Иначе
3929         Цикл — for (i=0; i < z->s->img_x; ++i, out += 2)
3930           Записывает в out[0] значение stbi__compute_y(coutput[0][i], coutput[1][i], coutput[2][i])
3931           Записывает в out[1] значение 255
3934     Иначе
3934       Если (z->s->img_n == 4 && z->app14_color_transform == 0)
3935         Цикл — for (i=0; i < z->s->img_x; ++i)
3936           Объявляет — stbi_uc m = coutput[3][i];
3937           Объявляет — stbi_uc r = stbi__blinn_8x8(coutput[0][i], m);
3938           Объявляет — stbi_uc g = stbi__blinn_8x8(coutput[1][i], m);
3939           Объявляет — stbi_uc b = stbi__blinn_8x8(coutput[2][i], m);
3940           Записывает в out[0] значение stbi__compute_y(r, g, b)
3941           Записывает в out[1] значение 255
3942           Обновляет out операцией += с n
3944       Иначе
3944         Если (z->s->img_n == 4 && z->app14_color_transform == 2)
3945           Цикл — for (i=0; i < z->s->img_x; ++i)
3946             Записывает в out[0] значение stbi__blinn_8x8(255 - coutput[0][i], coutput[3][i])
3947             Записывает в out[1] значение 255
3948             Обновляет out операцией += с n
3950         Иначе
3951           Объявляет — stbi_uc *y = coutput[0];
3952           Если (n == 1)
3953             Цикл — for (i=0; i < z->s->img_x; ++i)
3953               Записывает в out[i] значение y[i]
3954           Иначе
3955             Цикл — for (i=0; i < z->s->img_x; ++i)
3955               Записывает в *out++ значение y[i]
3955               Записывает в *out++ значение 255
3959 Вызывает stbi__cleanup_jpeg(z)
3960 Записывает в *out_x значение z->s->img_x
3961 Записывает в *out_y значение z->s->img_y
3962 Если (comp)
3962   Записывает в *comp значение z->s->img_n >= 3 ? 3 : 1
3963 Возвращает output
```

<a id="sym-2080719"></a>

## stbi__jpeg_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3967 · function

```
void * stbi__jpeg_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 3967–3978

```
3969 Объявляет — unsigned char* result;
3970 Объявляет — stbi__jpeg* j = (stbi__jpeg*) stbi__malloc(sizeof(stbi__jpeg));
3971 Если (!j)
3971   Возвращает stbi__errpuc("outofmem", "Out of memory")
3972 Вызывает STBI_NOTUSED(ri)
3973 Записывает в j->s значение s
3974 Вызывает stbi__setup_jpeg(j)
3975 Записывает в result значение load_jpeg_image(j, x,y,comp,req_comp)
3976 Вызывает STBI_FREE(j)
3977 Возвращает result
```

<a id="sym-2080720"></a>

## stbi__jpeg_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3980 · function

```
int stbi__jpeg_test(stbi__context * s)
```

AST · строки 3980–3991

```
3982 Объявляет — int r;
3983 Объявляет — stbi__jpeg* j = (stbi__jpeg*)stbi__malloc(sizeof(stbi__jpeg));
3984 Если (!j)
3984   Возвращает stbi__err("outofmem", "Out of memory")
3985 Записывает в j->s значение s
3986 Вызывает stbi__setup_jpeg(j)
3987 Записывает в r значение stbi__decode_jpeg_header(j, STBI__SCAN_type)
3988 Вызывает stbi__rewind(s)
3989 Вызывает STBI_FREE(j)
3990 Возвращает r
```

<a id="sym-2080721"></a>

## stbi__jpeg_info_raw

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 3993 · function

```
int stbi__jpeg_info_raw(stbi__jpeg * j,int * x,int * y,int * comp)
```

AST · строки 3993–4003

```
3995 Если (!stbi__decode_jpeg_header(j, STBI__SCAN_header))
3996   Вызывает stbi__rewind( j->s )
3997   Возвращает 0
3999 Если (x)
3999   Записывает в *x значение j->s->img_x
4000 Если (y)
4000   Записывает в *y значение j->s->img_y
4001 Если (comp)
4001   Записывает в *comp значение j->s->img_n >= 3 ? 3 : 1
4002 Возвращает 1
```

<a id="sym-2080722"></a>

## stbi__jpeg_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4005 · function

```
int stbi__jpeg_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 4005–4014

```
4007 Объявляет — int result;
4008 Объявляет — stbi__jpeg* j = (stbi__jpeg*) (stbi__malloc(sizeof(stbi__jpeg)));
4009 Если (!j)
4009   Возвращает stbi__err("outofmem", "Out of memory")
4010 Записывает в j->s значение s
4011 Записывает в result значение stbi__jpeg_info_raw(j, x, y, comp)
4012 Вызывает STBI_FREE(j)
4013 Возвращает result
```

<a id="sym-2080723"></a>

## stbi__bitreverse16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4043 · function

```
stbi_inline int stbi__bitreverse16(int n)
```

AST · строки 4043–4050

```
4045 Записывает в n значение ((n & 0xAAAA) >> 1) | ((n & 0x5555) << 1)
4046 Записывает в n значение ((n & 0xCCCC) >> 2) | ((n & 0x3333) << 2)
4047 Записывает в n значение ((n & 0xF0F0) >> 4) | ((n & 0x0F0F) << 4)
4048 Записывает в n значение ((n & 0xFF00) >> 8) | ((n & 0x00FF) << 8)
4049 Возвращает n
```

<a id="sym-2080724"></a>

## stbi__bit_reverse

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4052 · function

```
stbi_inline int stbi__bit_reverse(int v,int bits)
```

AST · строки 4052–4058

```
4054 Вызывает STBI_ASSERT(bits <= 16)
4057 Возвращает stbi__bitreverse16(v) >> (16-bits)
```

<a id="sym-2080725"></a>

## stbi__zbuild_huffman

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4060 · function

```
int stbi__zbuild_huffman(stbi__zhuffman * z,const stbi_uc * sizelist,int num)
```

AST · строки 4060–4105

```
4062 Объявляет — int i,k=0;
4063 Объявляет — int code, next_code[16], sizes[17];
4066 Вызывает memset(sizes, 0, sizeof(sizes))
4067 Вызывает memset(z->fast, 0, sizeof(z->fast))
4068 Цикл — for (i=0; i < num; ++i)
4069   Операция — ++sizes[sizelist[i]]
4070 Записывает в sizes[0] значение 0
4071 Цикл — for (i=1; i < 16; ++i)
4072   Если (sizes[i] > (1 << i))
4073     Возвращает stbi__err("bad sizes", "Corrupt PNG")
4074 Записывает в code значение 0
4075 Цикл — for (i=1; i < 16; ++i)
4076   Записывает в next_code[i] значение code
4077   Записывает в z->firstcode[i] значение (stbi__uint16) code
4078   Записывает в z->firstsymbol[i] значение (stbi__uint16) k
4079   Записывает в code значение (code + sizes[i])
4080   Если (sizes[i])
4081     Если (code-1 >= (1 << i))
4081       Возвращает stbi__err("bad codelengths","Corrupt PNG")
4082   Записывает в z->maxcode[i] значение code << (16-i)
4083   Обновляет code операцией <<= с 1
4084   Обновляет k операцией += с sizes[i]
4086 Записывает в z->maxcode[16] значение 0x10000
4087 Цикл — for (i=0; i < num; ++i)
4088   Объявляет — int s = sizelist[i];
4089   Если (s)
4090     Объявляет — int c = next_code[s] - z->firstcode[s] + z->firstsymbol[s];
4091     Объявляет — stbi__uint16 fastv = (stbi__uint16) ((s << 9) | i);
4092     Записывает в z->size [c] значение (stbi_uc ) s
4093     Записывает в z->value[c] значение (stbi__uint16) i
4094     Если (s <= STBI__ZFAST_BITS)
4095       Объявляет — int j = stbi__bit_reverse(next_code[s],s);
4096       Цикл с условием — while (j < (1 << STBI__ZFAST_BITS))
4097         Записывает в z->fast[j] значение fastv
4098         Обновляет j операцией += с (1 << s)
4101     Операция — ++next_code[s]
4104 Возвращает 1
```

<a id="sym-2080726"></a>

## stbi__zeof

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4127 · function

```
stbi_inline int stbi__zeof(stbi__zbuf * z)
```

AST · строки 4127–4130

```
4129 Возвращает (z->zbuffer >= z->zbuffer_end)
```

<a id="sym-2080727"></a>

## stbi__zget8

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4132 · function

```
stbi_inline stbi_uc stbi__zget8(stbi__zbuf * z)
```

AST · строки 4132–4135

```
4134 Возвращает stbi__zeof(z) ? 0 : *z->zbuffer++
```

<a id="sym-2080728"></a>

## stbi__fill_bits

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4137 · function

```
void stbi__fill_bits(stbi__zbuf * z)
```

AST · строки 4137–4147

```
4139 Тело цикла — do
4140   Если (z->code_buffer >= (1U << z->num_bits))
4141     Записывает в z->zbuffer значение z->zbuffer_end
4142     Завершает вызов без значения
4144   Обновляет z->code_buffer операцией |= с (unsigned int) stbi__zget8(z) << z->num_bits
4145   Обновляет z->num_bits операцией += с 8
4139 Условие продолжения — (z->num_bits <= 24)
```

<a id="sym-2080729"></a>

## stbi__zreceive

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4149 · function

```
stbi_inline unsigned int stbi__zreceive(stbi__zbuf * z,int n)
```

AST · строки 4149–4157

```
4151 Объявляет — unsigned int k;
4152 Если (z->num_bits < n)
4152   Вызывает stbi__fill_bits(z)
4153 Записывает в k значение z->code_buffer & ((1 << n) - 1)
4154 Обновляет z->code_buffer операцией >>= с n
4155 Обновляет z->num_bits операцией -= с n
4156 Возвращает k
```

<a id="sym-2080730"></a>

## stbi__zhuffman_decode_slowpath

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4159 · function

```
int stbi__zhuffman_decode_slowpath(stbi__zbuf * a,stbi__zhuffman * z)
```

AST · строки 4159–4176

```
4161 Объявляет — int b,s,k;
4164 Записывает в k значение stbi__bit_reverse(a->code_buffer, 16)
4165 Цикл — for (s=STBI__ZFAST_BITS+1; ; ++s)
4166   Если (k < z->maxcode[s])
4167     Выходит из ближайшего цикла или switch — break;
4168 Если (s >= 16)
4168   Возвращает -1
4170 Записывает в b значение (k >> (16-s)) - z->firstcode[s] + z->firstsymbol[s]
4171 Если (b >= STBI__ZNSYMS)
4171   Возвращает -1
4172 Если (z->size[b] != s)
4172   Возвращает -1
4173 Обновляет a->code_buffer операцией >>= с s
4174 Обновляет a->num_bits операцией -= с s
4175 Возвращает z->value[b]
```

<a id="sym-2080731"></a>

## stbi__zhuffman_decode

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4178 · function

```
stbi_inline int stbi__zhuffman_decode(stbi__zbuf * a,stbi__zhuffman * z)
```

AST · строки 4178–4195

```
4180 Объявляет — int b,s;
4181 Если (a->num_bits < 16)
4182   Если (stbi__zeof(a))
4183     Возвращает -1
4185   Вызывает stbi__fill_bits(a)
4187 Записывает в b значение z->fast[a->code_buffer & STBI__ZFAST_MASK]
4188 Если (b)
4189   Записывает в s значение b >> 9
4190   Обновляет a->code_buffer операцией >>= с s
4191   Обновляет a->num_bits операцией -= с s
4192   Возвращает b & 511
4194 Возвращает stbi__zhuffman_decode_slowpath(a, z)
```

<a id="sym-2080732"></a>

## stbi__zexpand

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4197 · function

```
int stbi__zexpand(stbi__zbuf * z,char * zout,int n)
```

AST · строки 4197–4217

```
4199 Объявляет — char *q;
4200 Объявляет — unsigned int cur, limit, old_limit;
4201 Записывает в z->zout значение zout
4202 Если (!z->z_expandable)
4202   Возвращает stbi__err("output buffer limit","Corrupt PNG")
4203 Записывает в cur значение (unsigned int) (z->zout - z->zout_start)
4204 Записывает в limit значение old_limit = (unsigned) (z->zout_end - z->zout_start)
4205 Если (UINT_MAX - cur < (unsigned) n)
4205   Возвращает stbi__err("outofmem", "Out of memory")
4206 Цикл с условием — while (cur + n > limit)
4207   Если (limit > UINT_MAX / 2)
4207     Возвращает stbi__err("outofmem", "Out of memory")
4208   Обновляет limit операцией *= с 2
4210 Записывает в q значение (char *) STBI_REALLOC_SIZED(z->zout_start, old_limit, limit)
4211 Вызывает STBI_NOTUSED(old_limit)
4212 Если (q == NULL)
4212   Возвращает stbi__err("outofmem", "Out of memory")
4213 Записывает в z->zout_start значение q
4214 Записывает в z->zout значение q + cur
4215 Записывает в z->zout_end значение q + limit
4216 Возвращает 1
```

<a id="sym-2080733"></a>

## stbi__parse_huffman_block

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4233 · function

```
int stbi__parse_huffman_block(stbi__zbuf * a)
```

AST · строки 4233–4273

```
4235 Объявляет — char *zout = a->zout;
4236 Цикл — for(;;)
4237   Объявляет — int z = stbi__zhuffman_decode(a, &a->z_length);
4238   Если (z < 256)
4239     Если (z < 0)
4239       Возвращает stbi__err("bad huffman code","Corrupt PNG")
4240     Если (zout >= a->zout_end)
4241       Если (!stbi__zexpand(a, zout, 1))
4241         Возвращает 0
4242       Записывает в zout значение a->zout
4244     Записывает в *zout++ значение (char) z
4245   Иначе
4246     Объявляет — stbi_uc *p;
4247     Объявляет — int len,dist;
4248     Если (z == 256)
4249       Записывает в a->zout значение zout
4250       Возвращает 1
4252     Обновляет z операцией -= с 257
4253     Записывает в len значение stbi__zlength_base[z]
4254     Если (stbi__zlength_extra[z])
4254       Обновляет len операцией += с stbi__zreceive(a, stbi__zlength_extra[z])
4255     Записывает в z значение stbi__zhuffman_decode(a, &a->z_distance)
4256     Если (z < 0)
4256       Возвращает stbi__err("bad huffman code","Corrupt PNG")
4257     Записывает в dist значение stbi__zdist_base[z]
4258     Если (stbi__zdist_extra[z])
4258       Обновляет dist операцией += с stbi__zreceive(a, stbi__zdist_extra[z])
4259     Если (zout - a->zout_start < dist)
4259       Возвращает stbi__err("bad dist","Corrupt PNG")
4260     Если (zout + len > a->zout_end)
4261       Если (!stbi__zexpand(a, zout, len))
4261         Возвращает 0
4262       Записывает в zout значение a->zout
4264     Записывает в p значение (stbi_uc *) (zout - dist)
4265     Если (dist == 1)
4266       Объявляет — stbi_uc v = *p;
4267       Если (len)
4267         Тело цикла — do
4267           Записывает в *zout++ значение v
4267         Условие продолжения — (--len)
4268     Иначе
4269       Если (len)
4269         Тело цикла — do
4269           Записывает в *zout++ значение *p++
4269         Условие продолжения — (--len)
```

<a id="sym-2080734"></a>

## stbi__compute_huffman_codes

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4275 · function

```
int stbi__compute_huffman_codes(stbi__zbuf * a)
```

AST · строки 4275–4323

```
4277 Объявляет — static const stbi_uc length_dezigzag[19] = { 16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15 };
4278 Объявляет — stbi__zhuffman z_codelength;
4279 Объявляет — stbi_uc lencodes[286+32+137];
4280 Объявляет — stbi_uc codelength_sizes[19];
4281 Объявляет — int i,n;
4283 Объявляет — int hlit = stbi__zreceive(a,5) + 257;
4284 Объявляет — int hdist = stbi__zreceive(a,5) + 1;
4285 Объявляет — int hclen = stbi__zreceive(a,4) + 4;
4286 Объявляет — int ntot = hlit + hdist;
4288 Вызывает memset(codelength_sizes, 0, sizeof(codelength_sizes))
4289 Цикл — for (i=0; i < hclen; ++i)
4290   Объявляет — int s = stbi__zreceive(a,3);
4291   Записывает в codelength_sizes[length_dezigzag[i]] значение (stbi_uc) s
4293 Если (!stbi__zbuild_huffman(&z_codelength, codelength_sizes, 19))
4293   Возвращает 0
4295 Записывает в n значение 0
4296 Цикл с условием — while (n < ntot)
4297   Объявляет — int c = stbi__zhuffman_decode(a, &z_codelength);
4298   Если (c < 0 || c >= 19)
4298     Возвращает stbi__err("bad codelengths", "Corrupt PNG")
4299   Если (c < 16)
4300     Записывает в lencodes[n++] значение (stbi_uc) c
4301   Иначе
4302     Объявляет — stbi_uc fill = 0;
4303     Если (c == 16)
4304       Записывает в c значение stbi__zreceive(a,2)+3
4305       Если (n == 0)
4305         Возвращает stbi__err("bad codelengths", "Corrupt PNG")
4306       Записывает в fill значение lencodes[n-1]
4307     Иначе
4307       Если (c == 17)
4308         Записывает в c значение stbi__zreceive(a,3)+3
4309       Иначе
4309         Если (c == 18)
4310           Записывает в c значение stbi__zreceive(a,7)+11
4311         Иначе
4312           Возвращает stbi__err("bad codelengths", "Corrupt PNG")
4314     Если (ntot - n < c)
4314       Возвращает stbi__err("bad codelengths", "Corrupt PNG")
4315     Вызывает memset(lencodes+n, fill, c)
4316     Обновляет n операцией += с c
4319 Если (n != ntot)
4319   Возвращает stbi__err("bad codelengths","Corrupt PNG")
4320 Если (!stbi__zbuild_huffman(&a->z_length, lencodes, hlit))
4320   Возвращает 0
4321 Если (!stbi__zbuild_huffman(&a->z_distance, lencodes+hlit, hdist))
4321   Возвращает 0
4322 Возвращает 1
```

<a id="sym-2080735"></a>

## stbi__parse_uncompressed_block

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4325 · function

```
int stbi__parse_uncompressed_block(stbi__zbuf * a)
```

AST · строки 4325–4352

```
4327 Объявляет — stbi_uc header[4];
4328 Объявляет — int len,nlen,k;
4329 Если (a->num_bits & 7)
4330   Вызывает stbi__zreceive(a, a->num_bits & 7)
4332 Записывает в k значение 0
4333 Цикл с условием — while (a->num_bits > 0)
4334   Записывает в header[k++] значение (stbi_uc) (a->code_buffer & 255)
4335   Обновляет a->code_buffer операцией >>= с 8
4336   Обновляет a->num_bits операцией -= с 8
4338 Если (a->num_bits < 0)
4338   Возвращает stbi__err("zlib corrupt","Corrupt PNG")
4340 Цикл с условием — while (k < 4)
4341   Записывает в header[k++] значение stbi__zget8(a)
4342 Записывает в len значение header[1] * 256 + header[0]
4343 Записывает в nlen значение header[3] * 256 + header[2]
4344 Если (nlen != (len ^ 0xffff))
4344   Возвращает stbi__err("zlib corrupt","Corrupt PNG")
4345 Если (a->zbuffer + len > a->zbuffer_end)
4345   Возвращает stbi__err("read past buffer","Corrupt PNG")
4346 Если (a->zout + len > a->zout_end)
4347   Если (!stbi__zexpand(a, a->zout, len))
4347     Возвращает 0
4348 Вызывает memcpy(a->zout, a->zbuffer, len)
4349 Обновляет a->zbuffer операцией += с len
4350 Обновляет a->zout операцией += с len
4351 Возвращает 1
```

<a id="sym-2080736"></a>

## stbi__parse_zlib_header

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4354 · function

```
int stbi__parse_zlib_header(stbi__zbuf * a)
```

AST · строки 4354–4366

```
4356 Объявляет — int cmf = stbi__zget8(a);
4357 Объявляет — int cm = cmf & 15;
4359 Объявляет — int flg = stbi__zget8(a);
4360 Если (stbi__zeof(a))
4360   Возвращает stbi__err("bad zlib header","Corrupt PNG")
4361 Если ((cmf*256+flg) % 31 != 0)
4361   Возвращает stbi__err("bad zlib header","Corrupt PNG")
4362 Если (flg & 32)
4362   Возвращает stbi__err("no preset dict","Corrupt PNG")
4363 Если (cm != 8)
4363   Возвращает stbi__err("bad compression","Corrupt PNG")
4365 Возвращает 1
```

<a id="sym-2080737"></a>

## stbi__parse_zlib

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4397 · function

```
int stbi__parse_zlib(stbi__zbuf * a,int parse_header)
```

AST · строки 4397–4423

```
4399 Объявляет — int final, type;
4400 Если (parse_header)
4401   Если (!stbi__parse_zlib_header(a))
4401     Возвращает 0
4402 Записывает в a->num_bits значение 0
4403 Записывает в a->code_buffer значение 0
4404 Тело цикла — do
4405   Записывает в final значение stbi__zreceive(a,1)
4406   Записывает в type значение stbi__zreceive(a,2)
4407   Если (type == 0)
4408     Если (!stbi__parse_uncompressed_block(a))
4408       Возвращает 0
4409   Иначе
4409     Если (type == 3)
4410       Возвращает 0
4411     Иначе
4412       Если (type == 1)
4414         Если (!stbi__zbuild_huffman(&a->z_length , stbi__zdefault_length , STBI__ZNSYMS))
4414           Возвращает 0
4415         Если (!stbi__zbuild_huffman(&a->z_distance, stbi__zdefault_distance, 32))
4415           Возвращает 0
4416       Иначе
4417         Если (!stbi__compute_huffman_codes(a))
4417           Возвращает 0
4419       Если (!stbi__parse_huffman_block(a))
4419         Возвращает 0
4404 Условие продолжения — (!final)
4422 Возвращает 1
```

<a id="sym-2080738"></a>

## stbi__do_zlib

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4425 · function

```
int stbi__do_zlib(stbi__zbuf * a,char * obuf,int olen,int exp,int parse_header)
```

AST · строки 4425–4433

```
4427 Записывает в a->zout_start значение obuf
4428 Записывает в a->zout значение obuf
4429 Записывает в a->zout_end значение obuf + olen
4430 Записывает в a->z_expandable значение exp
4432 Возвращает stbi__parse_zlib(a, parse_header)
```

<a id="sym-2080739"></a>

## stbi_zlib_decode_malloc_guesssize

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4435 · function

```
STBIDEF char * stbi_zlib_decode_malloc_guesssize(const char * buffer,int len,int initial_size,int * outlen)
```

AST · строки 4435–4449

```
4437 Объявляет — stbi__zbuf a;
4438 Объявляет — char *p = (char *) stbi__malloc(initial_size);
4439 Если (p == NULL)
4439   Возвращает NULL
4440 Записывает в a.zbuffer значение (stbi_uc *) buffer
4441 Записывает в a.zbuffer_end значение (stbi_uc *) buffer + len
4442 Если (stbi__do_zlib(&a, p, initial_size, 1, 1))
4443   Если (outlen)
4443     Записывает в *outlen значение (int) (a.zout - a.zout_start)
4444   Возвращает a.zout_start
4445 Иначе
4446   Вызывает STBI_FREE(a.zout_start)
4447   Возвращает NULL
```

<a id="sym-2080740"></a>

## stbi_zlib_decode_malloc

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4451 · function

```
STBIDEF char * stbi_zlib_decode_malloc(char const * buffer,int len,int * outlen)
```

Возвращает результат stbi_zlib_decode_malloc_guesssize с аргументами buffer, len, 16384, outlen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4451–4454

```
4453 Возвращает stbi_zlib_decode_malloc_guesssize(buffer, len, 16384, outlen)
```

<a id="sym-2080741"></a>

## stbi_zlib_decode_malloc_guesssize_headerflag

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4456 · function

```
STBIDEF char * stbi_zlib_decode_malloc_guesssize_headerflag(const char * buffer,int len,int initial_size,int * outlen,int parse_header)
```

AST · строки 4456–4470

```
4458 Объявляет — stbi__zbuf a;
4459 Объявляет — char *p = (char *) stbi__malloc(initial_size);
4460 Если (p == NULL)
4460   Возвращает NULL
4461 Записывает в a.zbuffer значение (stbi_uc *) buffer
4462 Записывает в a.zbuffer_end значение (stbi_uc *) buffer + len
4463 Если (stbi__do_zlib(&a, p, initial_size, 1, parse_header))
4464   Если (outlen)
4464     Записывает в *outlen значение (int) (a.zout - a.zout_start)
4465   Возвращает a.zout_start
4466 Иначе
4467   Вызывает STBI_FREE(a.zout_start)
4468   Возвращает NULL
```

<a id="sym-2080742"></a>

## stbi_zlib_decode_buffer

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4472 · function

```
STBIDEF int stbi_zlib_decode_buffer(char * obuffer,int olen,char const * ibuffer,int ilen)
```

AST · строки 4472–4481

```
4474 Объявляет — stbi__zbuf a;
4475 Записывает в a.zbuffer значение (stbi_uc *) ibuffer
4476 Записывает в a.zbuffer_end значение (stbi_uc *) ibuffer + ilen
4477 Если (stbi__do_zlib(&a, obuffer, olen, 0, 1))
4478   Возвращает (int) (a.zout - a.zout_start)
4479 Иначе
4480   Возвращает -1
```

<a id="sym-2080743"></a>

## stbi_zlib_decode_noheader_malloc

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4483 · function

```
STBIDEF char * stbi_zlib_decode_noheader_malloc(char const * buffer,int len,int * outlen)
```

AST · строки 4483–4497

```
4485 Объявляет — stbi__zbuf a;
4486 Объявляет — char *p = (char *) stbi__malloc(16384);
4487 Если (p == NULL)
4487   Возвращает NULL
4488 Записывает в a.zbuffer значение (stbi_uc *) buffer
4489 Записывает в a.zbuffer_end значение (stbi_uc *) buffer+len
4490 Если (stbi__do_zlib(&a, p, 16384, 1, 0))
4491   Если (outlen)
4491     Записывает в *outlen значение (int) (a.zout - a.zout_start)
4492   Возвращает a.zout_start
4493 Иначе
4494   Вызывает STBI_FREE(a.zout_start)
4495   Возвращает NULL
```

<a id="sym-2080744"></a>

## stbi_zlib_decode_noheader_buffer

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4499 · function

```
STBIDEF int stbi_zlib_decode_noheader_buffer(char * obuffer,int olen,const char * ibuffer,int ilen)
```

AST · строки 4499–4508

```
4501 Объявляет — stbi__zbuf a;
4502 Записывает в a.zbuffer значение (stbi_uc *) ibuffer
4503 Записывает в a.zbuffer_end значение (stbi_uc *) ibuffer + ilen
4504 Если (stbi__do_zlib(&a, obuffer, olen, 0, 0))
4505   Возвращает (int) (a.zout - a.zout_start)
4506 Иначе
4507   Возвращает -1
```

<a id="sym-2080745"></a>

## stbi__get_chunk_header

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4528 · function

```
stbi__pngchunk stbi__get_chunk_header(stbi__context * s)
```

AST · строки 4528–4534

```
4530 Объявляет — stbi__pngchunk c;
4531 Записывает в c.length значение stbi__get32be(s)
4532 Записывает в c.type значение stbi__get32be(s)
4533 Возвращает c
```

<a id="sym-2080746"></a>

## stbi__check_png_header

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4536 · function

```
int stbi__check_png_header(stbi__context * s)
```

AST · строки 4536–4543

```
4538 Объявляет — static const stbi_uc png_sig[8] = { 137,80,78,71,13,10,26,10 };
4539 Объявляет — int i;
4540 Цикл — for (i=0; i < 8; ++i)
4541   Если (stbi__get8(s) != png_sig[i])
4541     Возвращает stbi__err("bad png sig","Not a PNG")
4542 Возвращает 1
```

<a id="sym-2080747"></a>

## stbi__paeth

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4573 · function

```
int stbi__paeth(int a,int b,int c)
```

AST · строки 4573–4582

```
4575 Объявляет — int p = a + b - c;
4576 Объявляет — int pa = abs(p-a);
4577 Объявляет — int pb = abs(p-b);
4578 Объявляет — int pc = abs(p-c);
4579 Если (pa <= pb && pa <= pc)
4579   Возвращает a
4580 Если (pb <= pc)
4580   Возвращает b
4581 Возвращает c
```

<a id="sym-2080748"></a>

## stbi__create_png_image_raw

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4587 · function

```
int stbi__create_png_image_raw(stbi__png * a,stbi_uc * raw,stbi__uint32 raw_len,int out_n,stbi__uint32 x,stbi__uint32 y,int depth,int color)
```

AST с фрагментами · строки 4587–4797

```
4589 Объявляет — int bytes = (depth == 16? 2 : 1);
4590 Объявляет — stbi__context *s = a->s;
4591 Объявляет — stbi__uint32 i,j,stride = x*out_n*bytes;
4592 Объявляет — stbi__uint32 img_len, img_width_bytes;
4593 Объявляет — int k;
4594 Объявляет — int img_n = s->img_n;
4596 Объявляет — int output_bytes = out_n*bytes;
4597 Объявляет — int filter_bytes = img_n*bytes;
4598 Объявляет — int width = x;
4600 Вызывает STBI_ASSERT(out_n == s->img_n || out_n == s->img_n+1)
4601 Записывает в a->out значение (stbi_uc *) stbi__malloc_mad3(x, y, output_bytes, 0)
4602 Если (!a->out)
4602   Возвращает stbi__err("outofmem", "Out of memory")
4604 Если (!stbi__mad3sizes_valid(img_n, x, depth, 7))
4604   Возвращает stbi__err("too large", "Corrupt PNG")
4605 Записывает в img_width_bytes значение (((img_n * x * depth) + 7) >> 3)
4606 Записывает в img_len значение (img_width_bytes + 1) * y
4611 Если (raw_len < img_len)
4611   Возвращает stbi__err("not enough pixels","Corrupt PNG")
4613 Цикл — for (j=0; j < y; ++j)
4614   Объявляет — stbi_uc *cur = a->out + stride*j;
4615   Объявляет — stbi_uc *prior;
4616   Объявляет — int filter = *raw++;
4618   Если (filter > 4)
4619     Возвращает stbi__err("invalid filter","Corrupt PNG")
4621   Если (depth < 8)
4622     Если (img_width_bytes > x)
4622       Возвращает stbi__err("invalid width","Corrupt PNG")
4623     Обновляет cur операцией += с x*out_n - img_width_bytes
4624     Записывает в filter_bytes значение 1
4625     Записывает в width значение img_width_bytes
4627   Записывает в prior значение cur - stride
4630   Если (j == 0)
4630     Записывает в filter значение first_row_filter[filter]
4633   Цикл — for (k=0; k < filter_bytes; ++k)
4634     Выбор ветви — switch (filter)
4635       Ветка STBI__F_none
4635         Записывает в cur[k] значение raw[k]
4635         Выходит из ближайшего цикла или switch — break;
4636       Ветка STBI__F_sub
4636         Записывает в cur[k] значение raw[k]
4636         Выходит из ближайшего цикла или switch — break;
4637       Ветка STBI__F_up
4637         Записывает в cur[k] значение STBI__BYTECAST(raw[k] + prior[k])
4637         Выходит из ближайшего цикла или switch — break;
4638       Ветка STBI__F_avg
4638         Записывает в cur[k] значение STBI__BYTECAST(raw[k] + (prior[k]>>1))
4638         Выходит из ближайшего цикла или switch — break;
4639       Ветка STBI__F_paeth
4639         Записывает в cur[k] значение STBI__BYTECAST(raw[k] + stbi__paeth(0,prior[k],0))
4639         Выходит из ближайшего цикла или switch — break;
4640       Ветка STBI__F_avg_first
4640         Записывает в cur[k] значение raw[k]
4640         Выходит из ближайшего цикла или switch — break;
4641       Ветка STBI__F_paeth_first
4641         Записывает в cur[k] значение raw[k]
4641         Выходит из ближайшего цикла или switch — break;
4645   Если (depth == 8)
4646     Если (img_n != out_n)
4647       Записывает в cur[img_n] значение 255
4648     Обновляет raw операцией += с img_n
4649     Обновляет cur операцией += с out_n
4650     Обновляет prior операцией += с out_n
4651   Иначе
4651     Если (depth == 16)
4652       Если (img_n != out_n)
4653         Записывает в cur[filter_bytes] значение 255
4654         Записывает в cur[filter_bytes+1] значение 255
4656       Обновляет raw операцией += с filter_bytes
4657       Обновляет cur операцией += с output_bytes
4658       Обновляет prior операцией += с output_bytes
4659     Иначе
4660       Обновляет raw операцией += с 1
4661       Обновляет cur операцией += с 1
4662       Обновляет prior операцией += с 1
4666   Если (depth < 8 || img_n == out_n)
4667     Объявляет — int nk = (width - 1)*filter_bytes;
4668     Операция — #define STBI__CASE(f) \ case f: \ for (k=0; k < nk; ++k)
4671     Выбор ветви — switch (filter)
4673       Ветка STBI__F_none
4673         Вызывает memcpy(cur, raw, nk)
4673         Выходит из ближайшего цикла или switch — break;
4674         Объявляет — STBI__CASE(STBI__F_sub) { cur[k] = STBI__BYTECAST(raw[k] + cur[k-filter_bytes]);
4674     Выходит из ближайшего цикла или switch — break;
4675     Вложенное определение — STBI__CASE(STBI__F_up) { cur[k] = STBI__BYTECAST(raw[k] + prior[k]); }
4675     Выходит из ближайшего цикла или switch — break;
4676     Вложенное определение — STBI__CASE(STBI__F_avg) { cur[k] = STBI__BYTECAST(raw[k] + ((prior[k] + cur[k-filter_bytes])>>1)); }
4676     Выходит из ближайшего цикла или switch — break;
4677     Вложенное определение — STBI__CASE(STBI__F_paeth) { cur[k] = STBI__BYTECAST(raw[k] + stbi__paeth(cur[k-filter_bytes],prior[k],prior[k-filter_bytes])); }
4677     Выходит из ближайшего цикла или switch — break;
4678     Вложенное определение — STBI__CASE(STBI__F_avg_first) { cur[k] = STBI__BYTECAST(raw[k] + (cur[k-filter_bytes] >> 1)); }
4678     Выходит из ближайшего цикла или switch — break;
4679     Вложенное определение — STBI__CASE(STBI__F_paeth_first) { cur[k] = STBI__BYTECAST(raw[k] + stbi__paeth(cur[k-filter_bytes],0,0)); }
4679     Выходит из ближайшего цикла или switch — break;
4681   Операция — #undef STBI__CASE
4682   Обновляет raw операцией += с nk
4683 Операция — else { STBI_ASSERT(img_n+1 == out_n)
4685 Операция — #define STBI__CASE(f) \ case f: \ for (i=x-1; i >= 1; --i, cur[filter_bytes]=255,raw+=filter_bytes,cur+=output_bytes,prior+=output_bytes) \ for (k=0; k < filter_bytes; ++k)
4689 Выбор ветви — switch (filter)
4690   Вложенное определение — STBI__CASE(STBI__F_none) { cur[k] = raw[k]; }
4690   Выходит из ближайшего цикла или switch — break;
4691   Вложенное определение — STBI__CASE(STBI__F_sub) { cur[k] = STBI__BYTECAST(raw[k] + cur[k- output_bytes]); }
4691   Выходит из ближайшего цикла или switch — break;
4692   Вложенное определение — STBI__CASE(STBI__F_up) { cur[k] = STBI__BYTECAST(raw[k] + prior[k]); }
4692   Выходит из ближайшего цикла или switch — break;
4693   Вложенное определение — STBI__CASE(STBI__F_avg) { cur[k] = STBI__BYTECAST(raw[k] + ((prior[k] + cur[k- output_bytes])>>1)); }
4693   Выходит из ближайшего цикла или switch — break;
4694   Вложенное определение — STBI__CASE(STBI__F_paeth) { cur[k] = STBI__BYTECAST(raw[k] + stbi__paeth(cur[k- output_bytes],prior[k],prior[k- output_bytes])); }
4694   Выходит из ближайшего цикла или switch — break;
4695   Вложенное определение — STBI__CASE(STBI__F_avg_first) { cur[k] = STBI__BYTECAST(raw[k] + (cur[k- output_bytes] >> 1)); }
4695   Выходит из ближайшего цикла или switch — break;
4696   Вложенное определение — STBI__CASE(STBI__F_paeth_first) { cur[k] = STBI__BYTECAST(raw[k] + stbi__paeth(cur[k- output_bytes],0,0)); }
4696   Выходит из ближайшего цикла или switch — break;
4698 Операция — #undef STBI__CASE
4702 Если (depth == 16)
4703   Записывает в cur значение a->out + stride*j
4704   Цикл — for (i=0; i < x; ++i,cur+=output_bytes)
4705     Записывает в cur[filter_bytes+1] значение 255
```

<a id="sym-2080749"></a>

## stbi__create_png_image

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4799 · function

```
int stbi__create_png_image(stbi__png * a,stbi_uc * image_data,stbi__uint32 image_data_len,int out_n,int depth,int color,int interlaced)
```

AST · строки 4799–4842

```
4801 Объявляет — int bytes = (depth == 16 ? 2 : 1);
4802 Объявляет — int out_bytes = out_n * bytes;
4803 Объявляет — stbi_uc *final;
4804 Объявляет — int p;
4805 Если (!interlaced)
4806   Возвращает stbi__create_png_image_raw(a, image_data, image_data_len, out_n, a->s->img_x, a->s->img_y, depth, color)
4809 Записывает в final значение (stbi_uc *) stbi__malloc_mad3(a->s->img_x, a->s->img_y, out_bytes, 0)
4810 Если (!final)
4810   Возвращает stbi__err("outofmem", "Out of memory")
4811 Цикл — for (p=0; p < 7; ++p)
4812   Объявляет — int xorig[] = { 0,4,0,2,0,1,0 };
4813   Объявляет — int yorig[] = { 0,0,4,0,2,0,1 };
4814   Объявляет — int xspc[] = { 8,8,4,4,2,2,1 };
4815   Объявляет — int yspc[] = { 8,8,8,4,4,2,2 };
4816   Объявляет — int i,j,x,y;
4818   Записывает в x значение (a->s->img_x - xorig[p] + xspc[p]-1) / xspc[p]
4819   Записывает в y значение (a->s->img_y - yorig[p] + yspc[p]-1) / yspc[p]
4820   Если (x && y)
4821     Объявляет — stbi__uint32 img_len = ((((a->s->img_n * x * depth) + 7) >> 3) + 1) * y;
4822     Если (!stbi__create_png_image_raw(a, image_data, image_data_len, out_n, x, y, depth, color))
4823       Вызывает STBI_FREE(final)
4824       Возвращает 0
4826     Цикл — for (j=0; j < y; ++j)
4827       Цикл — for (i=0; i < x; ++i)
4828         Объявляет — int out_y = j*yspc[p]+yorig[p];
4829         Объявляет — int out_x = i*xspc[p]+xorig[p];
4830         Вызывает memcpy(final + out_y*a->s->img_x*out_bytes + out_x*out_bytes, a->out + (j*x+i)*out_bytes, out_bytes)
4834     Вызывает STBI_FREE(a->out)
4835     Обновляет image_data операцией += с img_len
4836     Обновляет image_data_len операцией -= с img_len
4839 Записывает в a->out значение final
4841 Возвращает 1
```

<a id="sym-2080750"></a>

## stbi__compute_transparency

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4844 · function

```
int stbi__compute_transparency(stbi__png * z,stbi_uc tc[3],int out_n)
```

AST · строки 4844–4867

```
4846 Объявляет — stbi__context *s = z->s;
4847 Объявляет — stbi__uint32 i, pixel_count = s->img_x * s->img_y;
4848 Объявляет — stbi_uc *p = z->out;
4852 Вызывает STBI_ASSERT(out_n == 2 || out_n == 4)
4854 Если (out_n == 2)
4855   Цикл — for (i=0; i < pixel_count; ++i)
4856     Записывает в p[1] значение (p[0] == tc[0] ? 0 : 255)
4857     Обновляет p операцией += с 2
4859 Иначе
4860   Цикл — for (i=0; i < pixel_count; ++i)
4861     Если (p[0] == tc[0] && p[1] == tc[1] && p[2] == tc[2])
4862       Записывает в p[3] значение 0
4863     Обновляет p операцией += с 4
4866 Возвращает 1
```

<a id="sym-2080751"></a>

## stbi__compute_transparency16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4869 · function

```
int stbi__compute_transparency16(stbi__png * z,stbi__uint16 tc[3],int out_n)
```

AST · строки 4869–4892

```
4871 Объявляет — stbi__context *s = z->s;
4872 Объявляет — stbi__uint32 i, pixel_count = s->img_x * s->img_y;
4873 Объявляет — stbi__uint16 *p = (stbi__uint16*) z->out;
4877 Вызывает STBI_ASSERT(out_n == 2 || out_n == 4)
4879 Если (out_n == 2)
4880   Цикл — for (i = 0; i < pixel_count; ++i)
4881     Записывает в p[1] значение (p[0] == tc[0] ? 0 : 65535)
4882     Обновляет p операцией += с 2
4884 Иначе
4885   Цикл — for (i = 0; i < pixel_count; ++i)
4886     Если (p[0] == tc[0] && p[1] == tc[1] && p[2] == tc[2])
4887       Записывает в p[3] значение 0
4888     Обновляет p операцией += с 4
4891 Возвращает 1
```

<a id="sym-2080752"></a>

## stbi__expand_png_palette

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4894 · function

```
int stbi__expand_png_palette(stbi__png * a,stbi_uc * palette,int len,int pal_img_n)
```

AST · строки 4894–4929

```
4896 Объявляет — stbi__uint32 i, pixel_count = a->s->img_x * a->s->img_y;
4897 Объявляет — stbi_uc *p, *temp_out, *orig = a->out;
4899 Записывает в p значение (stbi_uc *) stbi__malloc_mad2(pixel_count, pal_img_n, 0)
4900 Если (p == NULL)
4900   Возвращает stbi__err("outofmem", "Out of memory")
4903 Записывает в temp_out значение p
4905 Если (pal_img_n == 3)
4906   Цикл — for (i=0; i < pixel_count; ++i)
4907     Объявляет — int n = orig[i]*4;
4908     Записывает в p[0] значение palette[n ]
4909     Записывает в p[1] значение palette[n+1]
4910     Записывает в p[2] значение palette[n+2]
4911     Обновляет p операцией += с 3
4913 Иначе
4914   Цикл — for (i=0; i < pixel_count; ++i)
4915     Объявляет — int n = orig[i]*4;
4916     Записывает в p[0] значение palette[n ]
4917     Записывает в p[1] значение palette[n+1]
4918     Записывает в p[2] значение palette[n+2]
4919     Записывает в p[3] значение palette[n+3]
4920     Обновляет p операцией += с 4
4923 Вызывает STBI_FREE(a->out)
4924 Записывает в a->out значение temp_out
4926 Вызывает STBI_NOTUSED(len)
4928 Возвращает 1
```

<a id="sym-2080753"></a>

## stbi_set_unpremultiply_on_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4934 · function

```
STBIDEF void stbi_set_unpremultiply_on_load(int flag_true_if_should_unpremultiply)
```

Выполняет присваивание stbi__unpremultiply_on_load_global из flag_true_if_should_unpremultiply. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4934–4937

```
4936 Записывает в stbi__unpremultiply_on_load_global значение flag_true_if_should_unpremultiply
```

<a id="sym-2080754"></a>

## stbi_convert_iphone_png_to_rgb

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4939 · function

```
STBIDEF void stbi_convert_iphone_png_to_rgb(int flag_true_if_should_convert)
```

Выполняет присваивание stbi__de_iphone_flag_global из flag_true_if_should_convert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4939–4942

```
4941 Записывает в stbi__de_iphone_flag_global значение flag_true_if_should_convert
```

<a id="sym-2080755"></a>

## stbi__unpremultiply_on_load_thread

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4951 · function

```
STBIDEF void stbi__unpremultiply_on_load_thread(int flag_true_if_should_unpremultiply)
```

AST · строки 4951–4955

```
4953 Записывает в stbi__unpremultiply_on_load_local значение flag_true_if_should_unpremultiply
4954 Записывает в stbi__unpremultiply_on_load_set значение 1
```

<a id="sym-2080756"></a>

## stbi_convert_iphone_png_to_rgb_thread

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4957 · function

```
STBIDEF void stbi_convert_iphone_png_to_rgb_thread(int flag_true_if_should_convert)
```

AST · строки 4957–4961

```
4959 Записывает в stbi__de_iphone_flag_local значение flag_true_if_should_convert
4960 Записывает в stbi__de_iphone_flag_set значение 1
```

<a id="sym-2080757"></a>

## stbi__de_iphone

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 4971 · function

```
void stbi__de_iphone(stbi__png * z)
```

AST · строки 4971–5012

```
4973 Объявляет — stbi__context *s = z->s;
4974 Объявляет — stbi__uint32 i, pixel_count = s->img_x * s->img_y;
4975 Объявляет — stbi_uc *p = z->out;
4977 Если (s->img_out_n == 3)
4978   Цикл — for (i=0; i < pixel_count; ++i)
4979     Объявляет — stbi_uc t = p[0];
4980     Записывает в p[0] значение p[2]
4981     Записывает в p[2] значение t
4982     Обновляет p операцией += с 3
4984 Иначе
4985   Вызывает STBI_ASSERT(s->img_out_n == 4)
4986   Если (stbi__unpremultiply_on_load)
4988     Цикл — for (i=0; i < pixel_count; ++i)
4989       Объявляет — stbi_uc a = p[3];
4990       Объявляет — stbi_uc t = p[0];
4991       Если (a)
4992         Объявляет — stbi_uc half = a / 2;
4993         Записывает в p[0] значение (p[2] * 255 + half) / a
4994         Записывает в p[1] значение (p[1] * 255 + half) / a
4995         Записывает в p[2] значение ( t * 255 + half) / a
4996       Иначе
4997         Записывает в p[0] значение p[2]
4998         Записывает в p[2] значение t
5000       Обновляет p операцией += с 4
5002   Иначе
5004     Цикл — for (i=0; i < pixel_count; ++i)
5005       Объявляет — stbi_uc t = p[0];
5006       Записывает в p[0] значение p[2]
5007       Записывает в p[2] значение t
5008       Обновляет p операцией += с 4
```

<a id="sym-2080758"></a>

## stbi__parse_png_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5016 · function

```
int stbi__parse_png_file(stbi__png * z,int scan,int req_comp)
```

AST · строки 5016–5190

```
5018 Объявляет — stbi_uc palette[1024], pal_img_n=0;
5019 Объявляет — stbi_uc has_trans=0, tc[3]={0};
5020 Объявляет — stbi__uint16 tc16[3];
5021 Объявляет — stbi__uint32 ioff=0, idata_limit=0, i, pal_len=0;
5022 Объявляет — int first=1,k,interlace=0, color=0, is_iphone=0;
5023 Объявляет — stbi__context *s = z->s;
5025 Записывает в z->expanded значение NULL
5026 Записывает в z->idata значение NULL
5027 Записывает в z->out значение NULL
5029 Если (!stbi__check_png_header(s))
5029   Возвращает 0
5031 Если (scan == STBI__SCAN_type)
5031   Возвращает 1
5033 Цикл — for (;;)
5034   Объявляет — stbi__pngchunk c = stbi__get_chunk_header(s);
5035   Выбор ветви — switch (c.type)
5036     Ветка STBI__PNG_TYPE('C','g','B','I')
5037       Записывает в is_iphone значение 1
5038       Вызывает stbi__skip(s, c.length)
5039       Выходит из ближайшего цикла или switch — break;
5040     Ветка STBI__PNG_TYPE('I','H','D','R')
5041       Объявляет — int comp,filter;
5042       Если (!first)
5042         Возвращает stbi__err("multiple IHDR","Corrupt PNG")
5043       Записывает в first значение 0
5044       Если (c.length != 13)
5044         Возвращает stbi__err("bad IHDR len","Corrupt PNG")
5045       Записывает в s->img_x значение stbi__get32be(s)
5046       Записывает в s->img_y значение stbi__get32be(s)
5047       Если (s->img_y > STBI_MAX_DIMENSIONS)
5047         Возвращает stbi__err("too large","Very large image (corrupt?)")
5048       Если (s->img_x > STBI_MAX_DIMENSIONS)
5048         Возвращает stbi__err("too large","Very large image (corrupt?)")
5049       Записывает в z->depth значение stbi__get8(s)
5049       Если (z->depth != 1 && z->depth != 2 && z->depth != 4 && z->depth != 8 && z->depth != 16)
5049         Возвращает stbi__err("1/2/4/8/16-bit only","PNG not supported: 1/2/4/8/16-bit only")
5050       Записывает в color значение stbi__get8(s)
5050       Если (color > 6)
5050         Возвращает stbi__err("bad ctype","Corrupt PNG")
5051       Если (color == 3 && z->depth == 16)
5051         Возвращает stbi__err("bad ctype","Corrupt PNG")
5052       Если (color == 3)
5052         Записывает в pal_img_n значение 3
5052       Иначе
5052         Если (color & 1)
5052           Возвращает stbi__err("bad ctype","Corrupt PNG")
5053       Записывает в comp значение stbi__get8(s)
5053       Если (comp)
5053         Возвращает stbi__err("bad comp method","Corrupt PNG")
5054       Записывает в filter значение stbi__get8(s)
5054       Если (filter)
5054         Возвращает stbi__err("bad filter method","Corrupt PNG")
5055       Записывает в interlace значение stbi__get8(s)
5055       Если (interlace>1)
5055         Возвращает stbi__err("bad interlace method","Corrupt PNG")
5056       Если (!s->img_x || !s->img_y)
5056         Возвращает stbi__err("0-pixel image","Corrupt PNG")
5057       Если (!pal_img_n)
5058         Записывает в s->img_n значение (color & 2 ? 3 : 1) + (color & 4 ? 1 : 0)
5059         Если ((1 << 30) / s->img_x / s->img_n < s->img_y)
5059           Возвращает stbi__err("too large", "Image too large to decode")
5060         Если (scan == STBI__SCAN_header)
5060           Возвращает 1
5061       Иначе
5064         Записывает в s->img_n значение 1
5065         Если ((1 << 30) / s->img_x / 4 < s->img_y)
5065           Возвращает stbi__err("too large","Corrupt PNG")
5068       Выходит из ближайшего цикла или switch — break;
5071     Ветка STBI__PNG_TYPE('P','L','T','E')
5072       Если (first)
5072         Возвращает stbi__err("first not IHDR", "Corrupt PNG")
5073       Если (c.length > 256*3)
5073         Возвращает stbi__err("invalid PLTE","Corrupt PNG")
5074       Записывает в pal_len значение c.length / 3
5075       Если (pal_len * 3 != c.length)
5075         Возвращает stbi__err("invalid PLTE","Corrupt PNG")
5076       Цикл — for (i=0; i < pal_len; ++i)
5077         Записывает в palette[i*4+0] значение stbi__get8(s)
5078         Записывает в palette[i*4+1] значение stbi__get8(s)
5079         Записывает в palette[i*4+2] значение stbi__get8(s)
5080         Записывает в palette[i*4+3] значение 255
5082       Выходит из ближайшего цикла или switch — break;
5085     Ветка STBI__PNG_TYPE('t','R','N','S')
5086       Если (first)
5086         Возвращает stbi__err("first not IHDR", "Corrupt PNG")
5087       Если (z->idata)
5087         Возвращает stbi__err("tRNS after IDAT","Corrupt PNG")
5088       Если (pal_img_n)
5089         Если (scan == STBI__SCAN_header)
5089           Записывает в s->img_n значение 4
5089           Возвращает 1
5090         Если (pal_len == 0)
5090           Возвращает stbi__err("tRNS before PLTE","Corrupt PNG")
5091         Если (c.length > pal_len)
5091           Возвращает stbi__err("bad tRNS len","Corrupt PNG")
5092         Записывает в pal_img_n значение 4
5093         Цикл — for (i=0; i < c.length; ++i)
5094           Записывает в palette[i*4+3] значение stbi__get8(s)
5095       Иначе
5096         Если (!(s->img_n & 1))
5096           Возвращает stbi__err("tRNS with alpha","Corrupt PNG")
5097         Если (c.length != (stbi__uint32) s->img_n*2)
5097           Возвращает stbi__err("bad tRNS len","Corrupt PNG")
5098         Записывает в has_trans значение 1
5099         Если (z->depth == 16)
5100           Цикл — for (k = 0; k < s->img_n; ++k)
5100             Записывает в tc16[k] значение (stbi__uint16)stbi__get16be(s)
5101         Иначе
5102           Цикл — for (k = 0; k < s->img_n; ++k)
5102             Записывает в tc[k] значение (stbi_uc)(stbi__get16be(s) & 255) * stbi__depth_scale_table[z->depth]
5105       Выходит из ближайшего цикла или switch — break;
5108     Ветка STBI__PNG_TYPE('I','D','A','T')
5109       Если (first)
5109         Возвращает stbi__err("first not IHDR", "Corrupt PNG")
5110       Если (pal_img_n && !pal_len)
5110         Возвращает stbi__err("no PLTE","Corrupt PNG")
5111       Если (scan == STBI__SCAN_header)
5111         Записывает в s->img_n значение pal_img_n
5111         Возвращает 1
5112       Если ((int)(ioff + c.length) < (int)ioff)
5112         Возвращает 0
5113       Если (ioff + c.length > idata_limit)
5114         Объявляет — stbi__uint32 idata_limit_old = idata_limit;
5115         Объявляет — stbi_uc *p;
5116         Если (idata_limit == 0)
5116           Записывает в idata_limit значение c.length > 4096 ? c.length : 4096
5117         Цикл с условием — while (ioff + c.length > idata_limit)
5118           Обновляет idata_limit операцией *= с 2
5119         Вызывает STBI_NOTUSED(idata_limit_old)
5120         Записывает в p значение (stbi_uc *) STBI_REALLOC_SIZED(z->idata, idata_limit_old, idata_limit)
5120         Если (p == NULL)
5120           Возвращает stbi__err("outofmem", "Out of memory")
5121         Записывает в z->idata значение p
5123       Если (!stbi__getn(s, z->idata+ioff,c.length))
5123         Возвращает stbi__err("outofdata","Corrupt PNG")
5124       Обновляет ioff операцией += с c.length
5125       Выходит из ближайшего цикла или switch — break;
5128     Ветка STBI__PNG_TYPE('I','E','N','D')
5129       Объявляет — stbi__uint32 raw_len, bpl;
5130       Если (first)
5130         Возвращает stbi__err("first not IHDR", "Corrupt PNG")
5131       Если (scan != STBI__SCAN_load)
5131         Возвращает 1
5132       Если (z->idata == NULL)
5132         Возвращает stbi__err("no IDAT","Corrupt PNG")
5134       Записывает в bpl значение (s->img_x * z->depth + 7) / 8
5135       Записывает в raw_len значение bpl * s->img_y * s->img_n /* pixels */ + s->img_y
5136       Записывает в z->expanded значение (stbi_uc *) stbi_zlib_decode_malloc_guesssize_headerflag((char *) z->idata, ioff, raw_len, (int *) &raw_len, !is_iphone)
5137       Если (z->expanded == NULL)
5137         Возвращает 0
5138       Вызывает STBI_FREE(z->idata)
5138       Записывает в z->idata значение NULL
5139       Если ((req_comp == s->img_n+1 && req_comp != 3 && !pal_img_n) || has_trans)
5140         Записывает в s->img_out_n значение s->img_n+1
5141       Иначе
5142         Записывает в s->img_out_n значение s->img_n
5143       Если (!stbi__create_png_image(z, z->expanded, raw_len, s->img_out_n, z->depth, color, interlace))
5143         Возвращает 0
5144       Если (has_trans)
5145         Если (z->depth == 16)
5146           Если (!stbi__compute_transparency16(z, tc16, s->img_out_n))
5146             Возвращает 0
5147         Иначе
5148           Если (!stbi__compute_transparency(z, tc, s->img_out_n))
5148             Возвращает 0
5151       Если (is_iphone && stbi__de_iphone_flag && s->img_out_n > 2)
5152         Вызывает stbi__de_iphone(z)
5153       Если (pal_img_n)
5155         Записывает в s->img_n значение pal_img_n
5156         Записывает в s->img_out_n значение pal_img_n
5157         Если (req_comp >= 3)
5157           Записывает в s->img_out_n значение req_comp
5158         Если (!stbi__expand_png_palette(z, palette, pal_len, s->img_out_n))
5159           Возвращает 0
5160       Иначе
5160         Если (has_trans)
5162           Операция — ++s->img_n
5164       Вызывает STBI_FREE(z->expanded)
5164       Записывает в z->expanded значение NULL
5166       Вызывает stbi__get32be(s)
5167       Возвращает 1
5170     Ветка default
5172       Если (first)
5172         Возвращает stbi__err("first not IHDR", "Corrupt PNG")
5173       Если ((c.type & (1 << 29)) == 0)
5174         Ветка препроцессора — #ifndef STBI_NO_FAILURE_STRINGS
5176           Объявляет — static char invalid_chunk[] = "XXXX PNG chunk not known";
5177           Записывает в invalid_chunk[0] значение STBI__BYTECAST(c.type >> 24)
5178           Записывает в invalid_chunk[1] значение STBI__BYTECAST(c.type >> 16)
5179           Записывает в invalid_chunk[2] значение STBI__BYTECAST(c.type >> 8)
5180           Записывает в invalid_chunk[3] значение STBI__BYTECAST(c.type >> 0)
5182         Возвращает stbi__err(invalid_chunk, "PNG not supported: unknown PNG chunk type")
5184       Вызывает stbi__skip(s, c.length)
5185       Выходит из ближайшего цикла или switch — break;
5188   Вызывает stbi__get32be(s)
```

<a id="sym-2080759"></a>

## stbi__do_png

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5192 · function

```
void * stbi__do_png(stbi__png * p,int * x,int * y,int * n,int req_comp,stbi__result_info * ri)
```

AST · строки 5192–5222

```
5194 Объявляет — void *result=NULL;
5195 Если (req_comp < 0 || req_comp > 4)
5195   Возвращает stbi__errpuc("bad req_comp", "Internal error")
5196 Если (stbi__parse_png_file(p, STBI__SCAN_load, req_comp))
5197   Если (p->depth <= 8)
5198     Записывает в ri->bits_per_channel значение 8
5199   Иначе
5199     Если (p->depth == 16)
5200       Записывает в ri->bits_per_channel значение 16
5201     Иначе
5202       Возвращает stbi__errpuc("bad bits_per_channel", "PNG not supported: unsupported color depth")
5203   Записывает в result значение p->out
5204   Записывает в p->out значение NULL
5205   Если (req_comp && req_comp != p->s->img_out_n)
5206     Если (ri->bits_per_channel == 8)
5207       Записывает в result значение stbi__convert_format((unsigned char *) result, p->s->img_out_n, req_comp, p->s->img_x, p->s->img_y)
5208     Иначе
5209       Записывает в result значение stbi__convert_format16((stbi__uint16 *) result, p->s->img_out_n, req_comp, p->s->img_x, p->s->img_y)
5210     Записывает в p->s->img_out_n значение req_comp
5211     Если (result == NULL)
5211       Возвращает result
5213   Записывает в *x значение p->s->img_x
5214   Записывает в *y значение p->s->img_y
5215   Если (n)
5215     Записывает в *n значение p->s->img_n
5217 Вызывает STBI_FREE(p->out)
5217 Записывает в p->out значение NULL
5218 Вызывает STBI_FREE(p->expanded)
5218 Записывает в p->expanded значение NULL
5219 Вызывает STBI_FREE(p->idata)
5219 Записывает в p->idata значение NULL
5221 Возвращает result
```

<a id="sym-2080760"></a>

## stbi__png_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5224 · function

```
void * stbi__png_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 5224–5229

```
5226 Объявляет — stbi__png p;
5227 Записывает в p.s значение s
5228 Возвращает stbi__do_png(&p, x,y,comp,req_comp, ri)
```

<a id="sym-2080761"></a>

## stbi__png_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5231 · function

```
int stbi__png_test(stbi__context * s)
```

AST · строки 5231–5237

```
5233 Объявляет — int r;
5234 Записывает в r значение stbi__check_png_header(s)
5235 Вызывает stbi__rewind(s)
5236 Возвращает r
```

<a id="sym-2080762"></a>

## stbi__png_info_raw

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5239 · function

```
int stbi__png_info_raw(stbi__png * p,int * x,int * y,int * comp)
```

AST · строки 5239–5249

```
5241 Если (!stbi__parse_png_file(p, STBI__SCAN_header, 0))
5242   Вызывает stbi__rewind( p->s )
5243   Возвращает 0
5245 Если (x)
5245   Записывает в *x значение p->s->img_x
5246 Если (y)
5246   Записывает в *y значение p->s->img_y
5247 Если (comp)
5247   Записывает в *comp значение p->s->img_n
5248 Возвращает 1
```

<a id="sym-2080763"></a>

## stbi__png_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5251 · function

```
int stbi__png_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 5251–5256

```
5253 Объявляет — stbi__png p;
5254 Записывает в p.s значение s
5255 Возвращает stbi__png_info_raw(&p, x, y, comp)
```

<a id="sym-2080764"></a>

## stbi__png_is16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5258 · function

```
int stbi__png_is16(stbi__context * s)
```

AST · строки 5258–5269

```
5260 Объявляет — stbi__png p;
5261 Записывает в p.s значение s
5262 Если (!stbi__png_info_raw(&p, NULL, NULL, NULL))
5263   Возвращает 0
5264 Если (p.depth != 16)
5265   Вызывает stbi__rewind(p.s)
5266   Возвращает 0
5268 Возвращает 1
```

<a id="sym-2080765"></a>

## stbi__bmp_test_raw

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5275 · function

```
int stbi__bmp_test_raw(stbi__context * s)
```

AST · строки 5275–5288

```
5277 Объявляет — int r;
5278 Объявляет — int sz;
5279 Если (stbi__get8(s) != 'B')
5279   Возвращает 0
5280 Если (stbi__get8(s) != 'M')
5280   Возвращает 0
5281 Вызывает stbi__get32le(s)
5282 Вызывает stbi__get16le(s)
5283 Вызывает stbi__get16le(s)
5284 Вызывает stbi__get32le(s)
5285 Записывает в sz значение stbi__get32le(s)
5286 Записывает в r значение (sz == 12 || sz == 40 || sz == 56 || sz == 108 || sz == 124)
5287 Возвращает r
```

<a id="sym-2080766"></a>

## stbi__bmp_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5290 · function

```
int stbi__bmp_test(stbi__context * s)
```

AST · строки 5290–5295

```
5292 Объявляет — int r = stbi__bmp_test_raw(s);
5293 Вызывает stbi__rewind(s)
5294 Возвращает r
```

<a id="sym-2080767"></a>

## stbi__high_bit

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5299 · function

```
int stbi__high_bit(unsigned int z)
```

AST · строки 5299–5309

```
5301 Объявляет — int n=0;
5302 Если (z == 0)
5302   Возвращает -1
5303 Если (z >= 0x10000)
5303   Обновляет n операцией += с 16
5303   Обновляет z операцией >>= с 16
5304 Если (z >= 0x00100)
5304   Обновляет n операцией += с 8
5304   Обновляет z операцией >>= с 8
5305 Если (z >= 0x00010)
5305   Обновляет n операцией += с 4
5305   Обновляет z операцией >>= с 4
5306 Если (z >= 0x00004)
5306   Обновляет n операцией += с 2
5306   Обновляет z операцией >>= с 2
5307 Если (z >= 0x00002)
5307   Обновляет n операцией += с 1
5308 Возвращает n
```

<a id="sym-2080768"></a>

## stbi__bitcount

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5311 · function

```
int stbi__bitcount(unsigned int a)
```

AST · строки 5311–5319

```
5313 Записывает в a значение (a & 0x55555555) + ((a >> 1) & 0x55555555)
5314 Записывает в a значение (a & 0x33333333) + ((a >> 2) & 0x33333333)
5315 Записывает в a значение (a + (a >> 4)) & 0x0f0f0f0f
5316 Записывает в a значение (a + (a >> 8))
5317 Записывает в a значение (a + (a >> 16))
5318 Возвращает a & 0xff
```

<a id="sym-2080769"></a>

## stbi__shiftsigned

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5324 · function

```
int stbi__shiftsigned(unsigned int v,int shift,int bits)
```

AST · строки 5324–5342

```
5326 Объявляет — static unsigned int mul_table[9] = { 0, 0xff/*0b11111111*/, 0x55/*0b01010101*/, 0x49/*0b01001001*/, 0x11/*0b00010001*/, 0x21/*0b00100001*/, 0x41/*0b01000001*/, 0x81/*0b10000001*/, 0x01/*0b00000001*/, };
5331 Объявляет — static unsigned int shift_table[9] = { 0, 0,0,1,0,2,4,6,0, };
5334 Если (shift < 0)
5335   Обновляет v операцией <<= с -shift
5336 Иначе
5337   Обновляет v операцией >>= с shift
5338 Вызывает STBI_ASSERT(v < 256)
5339 Обновляет v операцией >>= с (8-bits)
5340 Вызывает STBI_ASSERT(bits >= 0 && bits <= 8)
5341 Возвращает (int) ((unsigned) v * mul_table[bits]) >> shift_table[bits]
```

<a id="sym-2080770"></a>

## stbi__bmp_set_mask_defaults

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5351 · function

```
int stbi__bmp_set_mask_defaults(stbi__bmp_data * info,int compress)
```

AST · строки 5351–5375

```
5354 Если (compress == 3)
5355   Возвращает 1
5357 Если (compress == 0)
5358   Если (info->bpp == 16)
5359     Записывает в info->mr значение 31u << 10
5360     Записывает в info->mg значение 31u << 5
5361     Записывает в info->mb значение 31u << 0
5362   Иначе
5362     Если (info->bpp == 32)
5363       Записывает в info->mr значение 0xffu << 16
5364       Записывает в info->mg значение 0xffu << 8
5365       Записывает в info->mb значение 0xffu << 0
5366       Записывает в info->ma значение 0xffu << 24
5367       Записывает в info->all_a значение 0
5368     Иначе
5370       Записывает в info->mr значение info->mg = info->mb = info->ma = 0
5372   Возвращает 1
5374 Возвращает 0
```

<a id="sym-2080771"></a>

## stbi__bmp_parse_header

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5377 · function

```
void * stbi__bmp_parse_header(stbi__context * s,stbi__bmp_data * info)
```

AST · строки 5377–5457

```
5379 Объявляет — int hsz;
5380 Если (stbi__get8(s) != 'B' || stbi__get8(s) != 'M')
5380   Возвращает stbi__errpuc("not BMP", "Corrupt BMP")
5381 Вызывает stbi__get32le(s)
5382 Вызывает stbi__get16le(s)
5383 Вызывает stbi__get16le(s)
5384 Записывает в info->offset значение stbi__get32le(s)
5385 Записывает в info->hsz значение hsz = stbi__get32le(s)
5386 Записывает в info->mr значение info->mg = info->mb = info->ma = 0
5387 Записывает в info->extra_read значение 14
5389 Если (info->offset < 0)
5389   Возвращает stbi__errpuc("bad BMP", "bad BMP")
5391 Если (hsz != 12 && hsz != 40 && hsz != 56 && hsz != 108 && hsz != 124)
5391   Возвращает stbi__errpuc("unknown BMP", "BMP type not supported: unknown")
5392 Если (hsz == 12)
5393   Записывает в s->img_x значение stbi__get16le(s)
5394   Записывает в s->img_y значение stbi__get16le(s)
5395 Иначе
5396   Записывает в s->img_x значение stbi__get32le(s)
5397   Записывает в s->img_y значение stbi__get32le(s)
5399 Если (stbi__get16le(s) != 1)
5399   Возвращает stbi__errpuc("bad BMP", "bad BMP")
5400 Записывает в info->bpp значение stbi__get16le(s)
5401 Если (hsz != 12)
5402   Объявляет — int compress = stbi__get32le(s);
5403   Если (compress == 1 || compress == 2)
5403     Возвращает stbi__errpuc("BMP RLE", "BMP type not supported: RLE")
5404   Если (compress >= 4)
5404     Возвращает stbi__errpuc("BMP JPEG/PNG", "BMP type not supported: unsupported compression")
5405   Если (compress == 3 && info->bpp != 16 && info->bpp != 32)
5405     Возвращает stbi__errpuc("bad BMP", "bad BMP")
5406   Вызывает stbi__get32le(s)
5407   Вызывает stbi__get32le(s)
5408   Вызывает stbi__get32le(s)
5409   Вызывает stbi__get32le(s)
5410   Вызывает stbi__get32le(s)
5411   Если (hsz == 40 || hsz == 56)
5412     Если (hsz == 56)
5413       Вызывает stbi__get32le(s)
5414       Вызывает stbi__get32le(s)
5415       Вызывает stbi__get32le(s)
5416       Вызывает stbi__get32le(s)
5418     Если (info->bpp == 16 || info->bpp == 32)
5419       Если (compress == 0)
5420         Вызывает stbi__bmp_set_mask_defaults(info, compress)
5421       Иначе
5421         Если (compress == 3)
5422           Записывает в info->mr значение stbi__get32le(s)
5423           Записывает в info->mg значение stbi__get32le(s)
5424           Записывает в info->mb значение stbi__get32le(s)
5425           Обновляет info->extra_read операцией += с 12
5427           Если (info->mr == info->mg && info->mg == info->mb)
5429             Возвращает stbi__errpuc("bad BMP", "bad BMP")
5431         Иначе
5432           Возвращает stbi__errpuc("bad BMP", "bad BMP")
5434   Иначе
5436     Объявляет — int i;
5437     Если (hsz != 108 && hsz != 124)
5438       Возвращает stbi__errpuc("bad BMP", "bad BMP")
5439     Записывает в info->mr значение stbi__get32le(s)
5440     Записывает в info->mg значение stbi__get32le(s)
5441     Записывает в info->mb значение stbi__get32le(s)
5442     Записывает в info->ma значение stbi__get32le(s)
5443     Если (compress != 3)
5444       Вызывает stbi__bmp_set_mask_defaults(info, compress)
5445     Вызывает stbi__get32le(s)
5446     Цикл — for (i=0; i < 12; ++i)
5447       Вызывает stbi__get32le(s)
5448     Если (hsz == 124)
5449       Вызывает stbi__get32le(s)
5450       Вызывает stbi__get32le(s)
5451       Вызывает stbi__get32le(s)
5452       Вызывает stbi__get32le(s)
5456 Возвращает (void *) 1
```

<a id="sym-2080772"></a>

## stbi__bmp_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5460 · function

```
void * stbi__bmp_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 5460–5647

```
5462 Объявляет — stbi_uc *out;
5463 Объявляет — unsigned int mr=0,mg=0,mb=0,ma=0, all_a;
5464 Объявляет — stbi_uc pal[256][4];
5465 Объявляет — int psize=0,i,j,width;
5466 Объявляет — int flip_vertically, pad, target;
5467 Объявляет — stbi__bmp_data info;
5468 Вызывает STBI_NOTUSED(ri)
5470 Записывает в info.all_a значение 255
5471 Если (stbi__bmp_parse_header(s, &info) == NULL)
5472   Возвращает NULL
5474 Записывает в flip_vertically значение ((int) s->img_y) > 0
5475 Записывает в s->img_y значение abs((int) s->img_y)
5477 Если (s->img_y > STBI_MAX_DIMENSIONS)
5477   Возвращает stbi__errpuc("too large","Very large image (corrupt?)")
5478 Если (s->img_x > STBI_MAX_DIMENSIONS)
5478   Возвращает stbi__errpuc("too large","Very large image (corrupt?)")
5480 Записывает в mr значение info.mr
5481 Записывает в mg значение info.mg
5482 Записывает в mb значение info.mb
5483 Записывает в ma значение info.ma
5484 Записывает в all_a значение info.all_a
5486 Если (info.hsz == 12)
5487   Если (info.bpp < 24)
5488     Записывает в psize значение (info.offset - info.extra_read - 24) / 3
5489 Иначе
5490   Если (info.bpp < 16)
5491     Записывает в psize значение (info.offset - info.extra_read - info.hsz) >> 2
5493 Если (psize == 0)
5494   Если (info.offset != s->callback_already_read + (s->img_buffer - s->img_buffer_original))
5495     Возвращает stbi__errpuc("bad offset", "Corrupt BMP")
5499 Если (info.bpp == 24 && ma == 0xff000000)
5500   Записывает в s->img_n значение 3
5501 Иначе
5502   Записывает в s->img_n значение ma ? 4 : 3
5503 Если (req_comp && req_comp >= 3)
5504   Записывает в target значение req_comp
5505 Иначе
5506   Записывает в target значение s->img_n
5509 Если (!stbi__mad3sizes_valid(target, s->img_x, s->img_y, 0))
5510   Возвращает stbi__errpuc("too large", "Corrupt BMP")
5512 Записывает в out значение (stbi_uc *) stbi__malloc_mad3(target, s->img_x, s->img_y, 0)
5513 Если (!out)
5513   Возвращает stbi__errpuc("outofmem", "Out of memory")
5514 Если (info.bpp < 16)
5515   Объявляет — int z=0;
5516   Если (psize == 0 || psize > 256)
5516     Вызывает STBI_FREE(out)
5516     Возвращает stbi__errpuc("invalid", "Corrupt BMP")
5517   Цикл — for (i=0; i < psize; ++i)
5518     Записывает в pal[i][2] значение stbi__get8(s)
5519     Записывает в pal[i][1] значение stbi__get8(s)
5520     Записывает в pal[i][0] значение stbi__get8(s)
5521     Если (info.hsz != 12)
5521       Вызывает stbi__get8(s)
5522     Записывает в pal[i][3] значение 255
5524   Вызывает stbi__skip(s, info.offset - info.extra_read - info.hsz - psize * (info.hsz == 12 ? 3 : 4))
5525   Если (info.bpp == 1)
5525     Записывает в width значение (s->img_x + 7) >> 3
5526   Иначе
5526     Если (info.bpp == 4)
5526       Записывает в width значение (s->img_x + 1) >> 1
5527     Иначе
5527       Если (info.bpp == 8)
5527         Записывает в width значение s->img_x
5528       Иначе
5528         Вызывает STBI_FREE(out)
5528         Возвращает stbi__errpuc("bad bpp", "Corrupt BMP")
5529   Записывает в pad значение (-width)&3
5530   Если (info.bpp == 1)
5531     Цикл — for (j=0; j < (int) s->img_y; ++j)
5532       Объявляет — int bit_offset = 7, v = stbi__get8(s);
5533       Цикл — for (i=0; i < (int) s->img_x; ++i)
5534         Объявляет — int color = (v>>bit_offset)&0x1;
5535         Записывает в out[z++] значение pal[color][0]
5536         Записывает в out[z++] значение pal[color][1]
5537         Записывает в out[z++] значение pal[color][2]
5538         Если (target == 4)
5538           Записывает в out[z++] значение 255
5539         Если (i+1 == (int) s->img_x)
5539           Выходит из ближайшего цикла или switch — break;
5540         Если ((--bit_offset) < 0)
5541           Записывает в bit_offset значение 7
5542           Записывает в v значение stbi__get8(s)
5545       Вызывает stbi__skip(s, pad)
5547   Иначе
5548     Цикл — for (j=0; j < (int) s->img_y; ++j)
5549       Цикл — for (i=0; i < (int) s->img_x; i += 2)
5550         Объявляет — int v=stbi__get8(s),v2=0;
5551         Если (info.bpp == 4)
5552           Записывает в v2 значение v & 15
5553           Обновляет v операцией >>= с 4
5555         Записывает в out[z++] значение pal[v][0]
5556         Записывает в out[z++] значение pal[v][1]
5557         Записывает в out[z++] значение pal[v][2]
5558         Если (target == 4)
5558           Записывает в out[z++] значение 255
5559         Если (i+1 == (int) s->img_x)
5559           Выходит из ближайшего цикла или switch — break;
5560         Записывает в v значение (info.bpp == 8) ? stbi__get8(s) : v2
5561         Записывает в out[z++] значение pal[v][0]
5562         Записывает в out[z++] значение pal[v][1]
5563         Записывает в out[z++] значение pal[v][2]
5564         Если (target == 4)
5564           Записывает в out[z++] значение 255
5566       Вызывает stbi__skip(s, pad)
5569 Иначе
5570   Объявляет — int rshift=0,gshift=0,bshift=0,ashift=0,rcount=0,gcount=0,bcount=0,acount=0;
5571   Объявляет — int z = 0;
5572   Объявляет — int easy=0;
5573   Вызывает stbi__skip(s, info.offset - info.extra_read - info.hsz)
5574   Если (info.bpp == 24)
5574     Записывает в width значение 3 * s->img_x
5575   Иначе
5575     Если (info.bpp == 16)
5575       Записывает в width значение 2*s->img_x
5576     Иначе
5576       Записывает в width значение 0
5577   Записывает в pad значение (-width) & 3
5578   Если (info.bpp == 24)
5579     Записывает в easy значение 1
5580   Иначе
5580     Если (info.bpp == 32)
5581       Если (mb == 0xff && mg == 0xff00 && mr == 0x00ff0000 && ma == 0xff000000)
5582         Записывает в easy значение 2
5584   Если (!easy)
5585     Если (!mr || !mg || !mb)
5585       Вызывает STBI_FREE(out)
5585       Возвращает stbi__errpuc("bad masks", "Corrupt BMP")
5587     Записывает в rshift значение stbi__high_bit(mr)-7
5587     Записывает в rcount значение stbi__bitcount(mr)
5588     Записывает в gshift значение stbi__high_bit(mg)-7
5588     Записывает в gcount значение stbi__bitcount(mg)
5589     Записывает в bshift значение stbi__high_bit(mb)-7
5589     Записывает в bcount значение stbi__bitcount(mb)
5590     Записывает в ashift значение stbi__high_bit(ma)-7
5590     Записывает в acount значение stbi__bitcount(ma)
5591     Если (rcount > 8 || gcount > 8 || bcount > 8 || acount > 8)
5591       Вызывает STBI_FREE(out)
5591       Возвращает stbi__errpuc("bad masks", "Corrupt BMP")
5593   Цикл — for (j=0; j < (int) s->img_y; ++j)
5594     Если (easy)
5595       Цикл — for (i=0; i < (int) s->img_x; ++i)
5596         Объявляет — unsigned char a;
5597         Записывает в out[z+2] значение stbi__get8(s)
5598         Записывает в out[z+1] значение stbi__get8(s)
5599         Записывает в out[z+0] значение stbi__get8(s)
5600         Обновляет z операцией += с 3
5601         Записывает в a значение (easy == 2 ? stbi__get8(s) : 255)
5602         Обновляет all_a операцией |= с a
5603         Если (target == 4)
5603           Записывает в out[z++] значение a
5605     Иначе
5606       Объявляет — int bpp = info.bpp;
5607       Цикл — for (i=0; i < (int) s->img_x; ++i)
5608         Объявляет — stbi__uint32 v = (bpp == 16 ? (stbi__uint32) stbi__get16le(s) : stbi__get32le(s));
5609         Объявляет — unsigned int a;
5610         Записывает в out[z++] значение STBI__BYTECAST(stbi__shiftsigned(v & mr, rshift, rcount))
5611         Записывает в out[z++] значение STBI__BYTECAST(stbi__shiftsigned(v & mg, gshift, gcount))
5612         Записывает в out[z++] значение STBI__BYTECAST(stbi__shiftsigned(v & mb, bshift, bcount))
5613         Записывает в a значение (ma ? stbi__shiftsigned(v & ma, ashift, acount) : 255)
5614         Обновляет all_a операцией |= с a
5615         Если (target == 4)
5615           Записывает в out[z++] значение STBI__BYTECAST(a)
5618     Вызывает stbi__skip(s, pad)
5623 Если (target == 4 && all_a == 0)
5624   Цикл — for (i=4*s->img_x*s->img_y-1; i >= 0; i -= 4)
5625     Записывает в out[i] значение 255
5627 Если (flip_vertically)
5628   Объявляет — stbi_uc t;
5629   Цикл — for (j=0; j < (int) s->img_y>>1; ++j)
5630     Объявляет — stbi_uc *p1 = out + j *s->img_x*target;
5631     Объявляет — stbi_uc *p2 = out + (s->img_y-1-j)*s->img_x*target;
5632     Цикл — for (i=0; i < (int) s->img_x*target; ++i)
5633       Записывает в t значение p1[i]
5633       Записывает в p1[i] значение p2[i]
5633       Записывает в p2[i] значение t
5638 Если (req_comp && req_comp != target)
5639   Записывает в out значение stbi__convert_format(out, target, req_comp, s->img_x, s->img_y)
5640   Если (out == NULL)
5640     Возвращает out
5643 Записывает в *x значение s->img_x
5644 Записывает в *y значение s->img_y
5645 Если (comp)
5645   Записывает в *comp значение s->img_n
5646 Возвращает out
```

<a id="sym-2080773"></a>

## stbi__tga_get_comp

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5654 · function

```
int stbi__tga_get_comp(int bits_per_pixel,int is_grey,int * is_rgb16)
```

AST · строки 5654–5668

```
5657 Если (is_rgb16)
5657   Записывает в *is_rgb16 значение 0
5658 Выбор ветви — switch(bits_per_pixel)
5659   Ветка 8
5659     Возвращает STBI_grey
5660   Ветка 16
5660     Если (is_grey)
5660       Возвращает STBI_grey_alpha
5662   Ветка 15
5662     Если (is_rgb16)
5662       Записывает в *is_rgb16 значение 1
5663     Возвращает STBI_rgb
5664   Ветка 24
5665   Ветка 32
5665     Возвращает bits_per_pixel/8
5666   Ветка default
5666     Возвращает 0
```

<a id="sym-2080774"></a>

## stbi__tga_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5670 · function

```
int stbi__tga_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 5670–5733

```
5672 Объявляет — int tga_w, tga_h, tga_comp, tga_image_type, tga_bits_per_pixel, tga_colormap_bpp;
5673 Объявляет — int sz, tga_colormap_type;
5674 Вызывает stbi__get8(s)
5675 Записывает в tga_colormap_type значение stbi__get8(s)
5676 Если ( tga_colormap_type > 1 )
5677   Вызывает stbi__rewind(s)
5678   Возвращает 0
5680 Записывает в tga_image_type значение stbi__get8(s)
5681 Если ( tga_colormap_type == 1 )
5682   Если (tga_image_type != 1 && tga_image_type != 9)
5683     Вызывает stbi__rewind(s)
5684     Возвращает 0
5686   Вызывает stbi__skip(s,4)
5687   Записывает в sz значение stbi__get8(s)
5688   Если ( (sz != 8) && (sz != 15) && (sz != 16) && (sz != 24) && (sz != 32) )
5689     Вызывает stbi__rewind(s)
5690     Возвращает 0
5692   Вызывает stbi__skip(s,4)
5693   Записывает в tga_colormap_bpp значение sz
5694 Иначе
5695   Если ( (tga_image_type != 2) && (tga_image_type != 3) && (tga_image_type != 10) && (tga_image_type != 11) )
5696     Вызывает stbi__rewind(s)
5697     Возвращает 0
5699   Вызывает stbi__skip(s,9)
5700   Записывает в tga_colormap_bpp значение 0
5702 Записывает в tga_w значение stbi__get16le(s)
5703 Если ( tga_w < 1 )
5704   Вызывает stbi__rewind(s)
5705   Возвращает 0
5707 Записывает в tga_h значение stbi__get16le(s)
5708 Если ( tga_h < 1 )
5709   Вызывает stbi__rewind(s)
5710   Возвращает 0
5712 Записывает в tga_bits_per_pixel значение stbi__get8(s)
5713 Вызывает stbi__get8(s)
5714 Если (tga_colormap_bpp != 0)
5715   Если ((tga_bits_per_pixel != 8) && (tga_bits_per_pixel != 16))
5718     Вызывает stbi__rewind(s)
5719     Возвращает 0
5721   Записывает в tga_comp значение stbi__tga_get_comp(tga_colormap_bpp, 0, NULL)
5722 Иначе
5723   Записывает в tga_comp значение stbi__tga_get_comp(tga_bits_per_pixel, (tga_image_type == 3) || (tga_image_type == 11), NULL)
5725 Если (!tga_comp)
5726   Вызывает stbi__rewind(s)
5727   Возвращает 0
5729 Если (x)
5729   Записывает в *x значение tga_w
5730 Если (y)
5730   Записывает в *y значение tga_h
5731 Если (comp)
5731   Записывает в *comp значение tga_comp
5732 Возвращает 1
```

<a id="sym-2080775"></a>

## stbi__tga_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5735 · function

```
int stbi__tga_test(stbi__context * s)
```

AST · строки 5735–5764

```
5737 Объявляет — int res = 0;
5738 Объявляет — int sz, tga_color_type;
5739 Вызывает stbi__get8(s)
5740 Записывает в tga_color_type значение stbi__get8(s)
5741 Если ( tga_color_type > 1 )
5741   Переходит к метке — goto errorEnd;
5742 Записывает в sz значение stbi__get8(s)
5743 Если ( tga_color_type == 1 )
5744   Если (sz != 1 && sz != 9)
5744     Переходит к метке — goto errorEnd;
5745   Вызывает stbi__skip(s,4)
5746   Записывает в sz значение stbi__get8(s)
5747   Если ( (sz != 8) && (sz != 15) && (sz != 16) && (sz != 24) && (sz != 32) )
5747     Переходит к метке — goto errorEnd;
5748   Вызывает stbi__skip(s,4)
5749 Иначе
5750   Если ( (sz != 2) && (sz != 3) && (sz != 10) && (sz != 11) )
5750     Переходит к метке — goto errorEnd;
5751   Вызывает stbi__skip(s,9)
5753 Если ( stbi__get16le(s) < 1 )
5753   Переходит к метке — goto errorEnd;
5754 Если ( stbi__get16le(s) < 1 )
5754   Переходит к метке — goto errorEnd;
5755 Записывает в sz значение stbi__get8(s)
5756 Если ( (tga_color_type == 1) && (sz != 8) && (sz != 16) )
5756   Переходит к метке — goto errorEnd;
5757 Если ( (sz != 8) && (sz != 15) && (sz != 16) && (sz != 24) && (sz != 32) )
5757   Переходит к метке — goto errorEnd;
5759 Записывает в res значение 1
5761 Операция — errorEnd: stbi__rewind(s);
5763 Возвращает res
```

<a id="sym-2080776"></a>

## stbi__tga_read_rgb16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5767 · function

```
void stbi__tga_read_rgb16(stbi__context * s,stbi_uc * out)
```

AST · строки 5767–5784

```
5769 Объявляет — stbi__uint16 px = (stbi__uint16)stbi__get16le(s);
5770 Объявляет — stbi__uint16 fiveBitMask = 31;
5772 Объявляет — int r = (px >> 10) & fiveBitMask;
5773 Объявляет — int g = (px >> 5) & fiveBitMask;
5774 Объявляет — int b = px & fiveBitMask;
5776 Записывает в out[0] значение (stbi_uc)((r * 255)/31)
5777 Записывает в out[1] значение (stbi_uc)((g * 255)/31)
5778 Записывает в out[2] значение (stbi_uc)((b * 255)/31)
```

<a id="sym-2080777"></a>

## stbi__tga_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5786 · function

```
void * stbi__tga_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 5786–5989

```
5789 Объявляет — int tga_offset = stbi__get8(s);
5790 Объявляет — int tga_indexed = stbi__get8(s);
5791 Объявляет — int tga_image_type = stbi__get8(s);
5792 Объявляет — int tga_is_RLE = 0;
5793 Объявляет — int tga_palette_start = stbi__get16le(s);
5794 Объявляет — int tga_palette_len = stbi__get16le(s);
5795 Объявляет — int tga_palette_bits = stbi__get8(s);
5796 Объявляет — int tga_x_origin = stbi__get16le(s);
5797 Объявляет — int tga_y_origin = stbi__get16le(s);
5798 Объявляет — int tga_width = stbi__get16le(s);
5799 Объявляет — int tga_height = stbi__get16le(s);
5800 Объявляет — int tga_bits_per_pixel = stbi__get8(s);
5801 Объявляет — int tga_comp, tga_rgb16=0;
5802 Объявляет — int tga_inverted = stbi__get8(s);
5805 Объявляет — unsigned char *tga_data;
5806 Объявляет — unsigned char *tga_palette = NULL;
5807 Объявляет — int i, j;
5808 Объявляет — unsigned char raw_data[4] = {0};
5809 Объявляет — int RLE_count = 0;
5810 Объявляет — int RLE_repeating = 0;
5811 Объявляет — int read_next_pixel = 1;
5812 Вызывает STBI_NOTUSED(ri)
5813 Вызывает STBI_NOTUSED(tga_x_origin)
5814 Вызывает STBI_NOTUSED(tga_y_origin)
5816 Если (tga_height > STBI_MAX_DIMENSIONS)
5816   Возвращает stbi__errpuc("too large","Very large image (corrupt?)")
5817 Если (tga_width > STBI_MAX_DIMENSIONS)
5817   Возвращает stbi__errpuc("too large","Very large image (corrupt?)")
5820 Если ( tga_image_type >= 8 )
5822   Обновляет tga_image_type операцией -= с 8
5823   Записывает в tga_is_RLE значение 1
5825 Записывает в tga_inverted значение 1 - ((tga_inverted >> 5) & 1)
5828 Если ( tga_indexed )
5828   Записывает в tga_comp значение stbi__tga_get_comp(tga_palette_bits, 0, &tga_rgb16)
5829 Иначе
5829   Записывает в tga_comp значение stbi__tga_get_comp(tga_bits_per_pixel, (tga_image_type == 3), &tga_rgb16)
5831 Если (!tga_comp)
5832   Возвращает stbi__errpuc("bad format", "Can't find out TGA pixelformat")
5835 Записывает в *x значение tga_width
5836 Записывает в *y значение tga_height
5837 Если (comp)
5837   Записывает в *comp значение tga_comp
5839 Если (!stbi__mad3sizes_valid(tga_width, tga_height, tga_comp, 0))
5840   Возвращает stbi__errpuc("too large", "Corrupt TGA")
5842 Записывает в tga_data значение (unsigned char*)stbi__malloc_mad3(tga_width, tga_height, tga_comp, 0)
5843 Если (!tga_data)
5843   Возвращает stbi__errpuc("outofmem", "Out of memory")
5846 Вызывает stbi__skip(s, tga_offset )
5848 Если ( !tga_indexed && !tga_is_RLE && !tga_rgb16 )
5849   Цикл — for (i=0; i < tga_height; ++i)
5850     Объявляет — int row = tga_inverted ? tga_height -i - 1 : i;
5851     Объявляет — stbi_uc *tga_row = tga_data + row*tga_width*tga_comp;
5852     Вызывает stbi__getn(s, tga_row, tga_width * tga_comp)
5854 Иначе
5856   Если ( tga_indexed)
5858     Если (tga_palette_len == 0)
5859       Вызывает STBI_FREE(tga_data)
5860       Возвращает stbi__errpuc("bad palette", "Corrupt TGA")
5864     Вызывает stbi__skip(s, tga_palette_start )
5866     Записывает в tga_palette значение (unsigned char*)stbi__malloc_mad2(tga_palette_len, tga_comp, 0)
5867     Если (!tga_palette)
5868       Вызывает STBI_FREE(tga_data)
5869       Возвращает stbi__errpuc("outofmem", "Out of memory")
5871     Если (tga_rgb16)
5872       Объявляет — stbi_uc *pal_entry = tga_palette;
5873       Вызывает STBI_ASSERT(tga_comp == STBI_rgb)
5874       Цикл — for (i=0; i < tga_palette_len; ++i)
5875         Вызывает stbi__tga_read_rgb16(s, pal_entry)
5876         Обновляет pal_entry операцией += с tga_comp
5878     Иначе
5878       Если (!stbi__getn(s, tga_palette, tga_palette_len * tga_comp))
5879         Вызывает STBI_FREE(tga_data)
5880         Вызывает STBI_FREE(tga_palette)
5881         Возвращает stbi__errpuc("bad palette", "Corrupt TGA")
5885   Цикл — for (i=0; i < tga_width * tga_height; ++i)
5888     Если ( tga_is_RLE )
5890       Если ( RLE_count == 0 )
5893         Объявляет — int RLE_cmd = stbi__get8(s);
5894         Записывает в RLE_count значение 1 + (RLE_cmd & 127)
5895         Записывает в RLE_repeating значение RLE_cmd >> 7
5896         Записывает в read_next_pixel значение 1
5897       Иначе
5897         Если ( !RLE_repeating )
5899           Записывает в read_next_pixel значение 1
5901     Иначе
5903       Записывает в read_next_pixel значение 1
5906     Если ( read_next_pixel )
5909       Если ( tga_indexed )
5912         Объявляет — int pal_idx = (tga_bits_per_pixel == 8) ? stbi__get8(s) : stbi__get16le(s);
5913         Если ( pal_idx >= tga_palette_len )
5915           Записывает в pal_idx значение 0
5917         Обновляет pal_idx операцией *= с tga_comp
5918         Цикл — for (j = 0; j < tga_comp; ++j)
5919           Записывает в raw_data[j] значение tga_palette[pal_idx+j]
5921       Иначе
5921         Если (tga_rgb16)
5922           Вызывает STBI_ASSERT(tga_comp == STBI_rgb)
5923           Вызывает stbi__tga_read_rgb16(s, raw_data)
5924         Иначе
5926           Цикл — for (j = 0; j < tga_comp; ++j)
5927             Записывает в raw_data[j] значение stbi__get8(s)
5931       Записывает в read_next_pixel значение 0
5935     Цикл — for (j = 0; j < tga_comp; ++j)
5936       Записывает в tga_data[i*tga_comp+j] значение raw_data[j]
5939     Операция — --RLE_count
5942   Если ( tga_inverted )
5944     Цикл — for (j = 0; j*2 < tga_height; ++j)
5946       Объявляет — int index1 = j * tga_width * tga_comp;
5947       Объявляет — int index2 = (tga_height - 1 - j) * tga_width * tga_comp;
5948       Цикл — for (i = tga_width * tga_comp; i > 0; --i)
5950         Объявляет — unsigned char temp = tga_data[index1];
5951         Записывает в tga_data[index1] значение tga_data[index2]
5952         Записывает в tga_data[index2] значение temp
5953         Операция — ++index1
5954         Операция — ++index2
5959   Если ( tga_palette != NULL )
5961     Вызывает STBI_FREE( tga_palette )
5966 Если (tga_comp >= 3 && !tga_rgb16)
5968   Объявляет — unsigned char* tga_pixel = tga_data;
5969   Цикл — for (i=0; i < tga_width * tga_height; ++i)
5971     Объявляет — unsigned char temp = tga_pixel[0];
5972     Записывает в tga_pixel[0] значение tga_pixel[2]
5973     Записывает в tga_pixel[2] значение temp
5974     Обновляет tga_pixel операцией += с tga_comp
5979 Если (req_comp && req_comp != tga_comp)
5980   Записывает в tga_data значение stbi__convert_format(tga_data, tga_comp, req_comp, tga_width, tga_height)
5984 Записывает в tga_palette_start значение tga_palette_len = tga_palette_bits = tga_x_origin = tga_y_origin = 0
5986 Вызывает STBI_NOTUSED(tga_palette_start)
5988 Возвращает tga_data
```

<a id="sym-2080778"></a>

## stbi__psd_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 5996 · function

```
int stbi__psd_test(stbi__context * s)
```

AST · строки 5996–6001

```
5998 Объявляет — int r = (stbi__get32be(s) == 0x38425053);
5999 Вызывает stbi__rewind(s)
6000 Возвращает r
```

<a id="sym-2080779"></a>

## stbi__psd_decode_rle

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6003 · function

```
int stbi__psd_decode_rle(stbi__context * s,stbi_uc * p,int pixelCount)
```

AST · строки 6003–6039

```
6005 Объявляет — int count, nleft, len;
6007 Записывает в count значение 0
6008 Цикл с условием — while ((nleft = pixelCount - count) > 0)
6009   Записывает в len значение stbi__get8(s)
6010   Если (len == 128)
6012   Иначе
6012     Если (len < 128)
6014       Операция — len++
6015       Если (len > nleft)
6015         Возвращает 0
6016       Обновляет count операцией += с len
6017       Цикл с условием — while (len)
6018         Записывает в *p значение stbi__get8(s)
6019         Обновляет p операцией += с 4
6020         Операция — len--
6022     Иначе
6022       Если (len > 128)
6023         Объявляет — stbi_uc val;
6026         Записывает в len значение 257 - len
6027         Если (len > nleft)
6027           Возвращает 0
6028         Записывает в val значение stbi__get8(s)
6029         Обновляет count операцией += с len
6030         Цикл с условием — while (len)
6031           Записывает в *p значение val
6032           Обновляет p операцией += с 4
6033           Операция — len--
6038 Возвращает 1
```

<a id="sym-2080780"></a>

## stbi__psd_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6041 · function

```
void * stbi__psd_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri,int bpc)
```

AST · строки 6041–6240

```
6043 Объявляет — int pixelCount;
6044 Объявляет — int channelCount, compression;
6045 Объявляет — int channel, i;
6046 Объявляет — int bitdepth;
6047 Объявляет — int w,h;
6048 Объявляет — stbi_uc *out;
6049 Вызывает STBI_NOTUSED(ri)
6052 Если (stbi__get32be(s) != 0x38425053)
6053   Возвращает stbi__errpuc("not PSD", "Corrupt PSD image")
6056 Если (stbi__get16be(s) != 1)
6057   Возвращает stbi__errpuc("wrong version", "Unsupported version of PSD image")
6060 Вызывает stbi__skip(s, 6 )
6063 Записывает в channelCount значение stbi__get16be(s)
6064 Если (channelCount < 0 || channelCount > 16)
6065   Возвращает stbi__errpuc("wrong channel count", "Unsupported number of channels in PSD image")
6068 Записывает в h значение stbi__get32be(s)
6069 Записывает в w значение stbi__get32be(s)
6071 Если (h > STBI_MAX_DIMENSIONS)
6071   Возвращает stbi__errpuc("too large","Very large image (corrupt?)")
6072 Если (w > STBI_MAX_DIMENSIONS)
6072   Возвращает stbi__errpuc("too large","Very large image (corrupt?)")
6075 Записывает в bitdepth значение stbi__get16be(s)
6076 Если (bitdepth != 8 && bitdepth != 16)
6077   Возвращает stbi__errpuc("unsupported bit depth", "PSD bit depth is not 8 or 16 bit")
6089 Если (stbi__get16be(s) != 3)
6090   Возвращает stbi__errpuc("wrong color format", "PSD is not in RGB color format")
6093 Вызывает stbi__skip(s,stbi__get32be(s) )
6096 Вызывает stbi__skip(s, stbi__get32be(s) )
6099 Вызывает stbi__skip(s, stbi__get32be(s) )
6105 Записывает в compression значение stbi__get16be(s)
6106 Если (compression > 1)
6107   Возвращает stbi__errpuc("bad compression", "PSD has an unknown compression format")
6110 Если (!stbi__mad3sizes_valid(4, w, h, 0))
6111   Возвращает stbi__errpuc("too large", "Corrupt PSD")
6115 Если (!compression && bitdepth == 16 && bpc == 16)
6116   Записывает в out значение (stbi_uc *) stbi__malloc_mad3(8, w, h, 0)
6117   Записывает в ri->bits_per_channel значение 16
6118 Иначе
6119   Записывает в out значение (stbi_uc *) stbi__malloc(4 * w*h)
6121 Если (!out)
6121   Возвращает stbi__errpuc("outofmem", "Out of memory")
6122 Записывает в pixelCount значение w*h
6128 Если (compression)
6139   Вызывает stbi__skip(s, h * channelCount * 2 )
6142   Цикл — for (channel = 0; channel < 4; channel++)
6143     Объявляет — stbi_uc *p;
6145     Записывает в p значение out+channel
6146     Если (channel >= channelCount)
6148       Цикл — for (i = 0; i < pixelCount; i++, p += 4)
6149         Записывает в *p значение (channel == 3 ? 255 : 0)
6150     Иначе
6152       Если (!stbi__psd_decode_rle(s, p, pixelCount))
6153         Вызывает STBI_FREE(out)
6154         Возвращает stbi__errpuc("corrupt", "bad RLE data")
6159 Иначе
6164   Цикл — for (channel = 0; channel < 4; channel++)
6165     Если (channel >= channelCount)
6167       Если (bitdepth == 16 && bpc == 16)
6168         Объявляет — stbi__uint16 *q = ((stbi__uint16 *) out) + channel;
6169         Объявляет — stbi__uint16 val = channel == 3 ? 65535 : 0;
6170         Цикл — for (i = 0; i < pixelCount; i++, q += 4)
6171           Записывает в *q значение val
6172       Иначе
6173         Объявляет — stbi_uc *p = out+channel;
6174         Объявляет — stbi_uc val = channel == 3 ? 255 : 0;
6175         Цикл — for (i = 0; i < pixelCount; i++, p += 4)
6176           Записывает в *p значение val
6178     Иначе
6179       Если (ri->bits_per_channel == 16)
6180         Объявляет — stbi__uint16 *q = ((stbi__uint16 *) out) + channel;
6181         Цикл — for (i = 0; i < pixelCount; i++, q += 4)
6182           Записывает в *q значение (stbi__uint16) stbi__get16be(s)
6183       Иначе
6184         Объявляет — stbi_uc *p = out+channel;
6185         Если (bitdepth == 16)
6186           Цикл — for (i = 0; i < pixelCount; i++, p += 4)
6187             Записывает в *p значение (stbi_uc) (stbi__get16be(s) >> 8)
6188         Иначе
6189           Цикл — for (i = 0; i < pixelCount; i++, p += 4)
6190             Записывает в *p значение stbi__get8(s)
6198 Если (channelCount >= 4)
6199   Если (ri->bits_per_channel == 16)
6200     Цикл — for (i=0; i < w*h; ++i)
6201       Объявляет — stbi__uint16 *pixel = (stbi__uint16 *) out + 4*i;
6202       Если (pixel[3] != 0 && pixel[3] != 65535)
6203         Объявляет — float a = pixel[3] / 65535.0f;
6204         Объявляет — float ra = 1.0f / a;
6205         Объявляет — float inv_a = 65535.0f * (1 - ra);
6206         Записывает в pixel[0] значение (stbi__uint16) (pixel[0]*ra + inv_a)
6207         Записывает в pixel[1] значение (stbi__uint16) (pixel[1]*ra + inv_a)
6208         Записывает в pixel[2] значение (stbi__uint16) (pixel[2]*ra + inv_a)
6211   Иначе
6212     Цикл — for (i=0; i < w*h; ++i)
6213       Объявляет — unsigned char *pixel = out + 4*i;
6214       Если (pixel[3] != 0 && pixel[3] != 255)
6215         Объявляет — float a = pixel[3] / 255.0f;
6216         Объявляет — float ra = 1.0f / a;
6217         Объявляет — float inv_a = 255.0f * (1 - ra);
6218         Записывает в pixel[0] значение (unsigned char) (pixel[0]*ra + inv_a)
6219         Записывает в pixel[1] значение (unsigned char) (pixel[1]*ra + inv_a)
6220         Записывает в pixel[2] значение (unsigned char) (pixel[2]*ra + inv_a)
6227 Если (req_comp && req_comp != 4)
6228   Если (ri->bits_per_channel == 16)
6229     Записывает в out значение (stbi_uc *) stbi__convert_format16((stbi__uint16 *) out, 4, req_comp, w, h)
6230   Иначе
6231     Записывает в out значение stbi__convert_format(out, 4, req_comp, w, h)
6232   Если (out == NULL)
6232     Возвращает out
6235 Если (comp)
6235   Записывает в *comp значение 4
6236 Записывает в *y значение h
6237 Записывает в *x значение w
6239 Возвращает out
```

<a id="sym-2080781"></a>

## stbi__pic_is4

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6251 · function

```
int stbi__pic_is4(stbi__context * s,const char * str)
```

AST · строки 6251–6259

```
6253 Объявляет — int i;
6254 Цикл — for (i=0; i<4; ++i)
6255   Если (stbi__get8(s) != (stbi_uc)str[i])
6256     Возвращает 0
6258 Возвращает 1
```

<a id="sym-2080782"></a>

## stbi__pic_test_core

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6261 · function

```
int stbi__pic_test_core(stbi__context * s)
```

AST · строки 6261–6275

```
6263 Объявляет — int i;
6265 Если (!stbi__pic_is4(s,"\x53\x80\xF6\x34"))
6266   Возвращает 0
6268 Цикл — for(i=0;i<84;++i)
6269   Вызывает stbi__get8(s)
6271 Если (!stbi__pic_is4(s,"PICT"))
6272   Возвращает 0
6274 Возвращает 1
```

<a id="sym-2080783"></a>

## stbi__readval

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6282 · function

```
stbi_uc * stbi__readval(stbi__context * s,int channel,stbi_uc * dest)
```

AST · строки 6282–6294

```
6284 Объявляет — int mask=0x80, i;
6286 Цикл — for (i=0; i<4; ++i, mask>>=1)
6287   Если (channel & mask)
6288     Если (stbi__at_eof(s))
6288       Возвращает stbi__errpuc("bad file","PIC file too short")
6289     Записывает в dest[i] значение stbi__get8(s)
6293 Возвращает dest
```

<a id="sym-2080784"></a>

## stbi__copyval

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6296 · function

```
void stbi__copyval(int channel,stbi_uc * dest,const stbi_uc * src)
```

AST · строки 6296–6303

```
6298 Объявляет — int mask=0x80,i;
6300 Цикл — for (i=0;i<4; ++i, mask>>=1)
6301   Если (channel&mask)
6302     Записывает в dest[i] значение src[i]
```

<a id="sym-2080785"></a>

## stbi__pic_load_core

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6305 · function

```
stbi_uc * stbi__pic_load_core(stbi__context * s,int width,int height,int * comp,stbi_uc * result)
```

AST · строки 6305–6413

```
6307 Объявляет — int act_comp=0,num_packets=0,y,chained;
6308 Объявляет — stbi__pic_packet packets[10];
6312 Тело цикла — do
6313   Объявляет — stbi__pic_packet *packet;
6315   Если (num_packets==sizeof(packets)/sizeof(packets[0]))
6316     Возвращает stbi__errpuc("bad format","too many packets")
6318   Записывает в packet значение &packets[num_packets++]
6320   Записывает в chained значение stbi__get8(s)
6321   Записывает в packet->size значение stbi__get8(s)
6322   Записывает в packet->type значение stbi__get8(s)
6323   Записывает в packet->channel значение stbi__get8(s)
6325   Обновляет act_comp операцией |= с packet->channel
6327   Если (stbi__at_eof(s))
6327     Возвращает stbi__errpuc("bad file","file too short (reading packets)")
6328   Если (packet->size != 8)
6328     Возвращает stbi__errpuc("bad format","packet isn't 8bpp")
6312 Условие продолжения — (chained)
6331 Записывает в *comp значение (act_comp & 0x10 ? 4 : 3)
6333 Цикл — for(y=0; y<height; ++y)
6334   Объявляет — int packet_idx;
6336   Цикл — for(packet_idx=0; packet_idx < num_packets; ++packet_idx)
6337     Объявляет — stbi__pic_packet *packet = &packets[packet_idx];
6338     Объявляет — stbi_uc *dest = result+y*width*4;
6340     Выбор ветви — switch (packet->type)
6341       Ветка default
6342         Возвращает stbi__errpuc("bad format","packet has bad compression type")
6344       Ветка 0
6345         Объявляет — int x;
6347         Цикл — for(x=0;x<width;++x, dest+=4)
6348           Если (!stbi__readval(s,packet->channel,dest))
6349             Возвращает 0
6350         Выходит из ближайшего цикла или switch — break;
6353       Ветка 1
6355         Объявляет — int left=width, i;
6357         Цикл с условием — while (left>0)
6358           Объявляет — stbi_uc count,value[4];
6360           Записывает в count значение stbi__get8(s)
6361           Если (stbi__at_eof(s))
6361             Возвращает stbi__errpuc("bad file","file too short (pure read count)")
6363           Если (count > left)
6364             Записывает в count значение (stbi_uc) left
6366           Если (!stbi__readval(s,packet->channel,value))
6366             Возвращает 0
6368           Цикл — for(i=0; i<count; ++i,dest+=4)
6369             Вызывает stbi__copyval(packet->channel,dest,value)
6370           Обновляет left операцией -= с count
6373         Выходит из ближайшего цикла или switch — break;
6375       Ветка 2
6376         Объявляет — int left=width;
6377         Цикл с условием — while (left>0)
6378           Объявляет — int count = stbi__get8(s), i;
6379           Если (stbi__at_eof(s))
6379             Возвращает stbi__errpuc("bad file","file too short (mixed read count)")
6381           Если (count >= 128)
6382             Объявляет — stbi_uc value[4];
6384             Если (count==128)
6385               Записывает в count значение stbi__get16be(s)
6386             Иначе
6387               Обновляет count операцией -= с 127
6388             Если (count > left)
6389               Возвращает stbi__errpuc("bad file","scanline overrun")
6391             Если (!stbi__readval(s,packet->channel,value))
6392               Возвращает 0
6394             Цикл — for(i=0;i<count;++i, dest += 4)
6395               Вызывает stbi__copyval(packet->channel,dest,value)
6396           Иначе
6397             Операция — ++count
6398             Если (count>left)
6398               Возвращает stbi__errpuc("bad file","scanline overrun")
6400             Цикл — for(i=0;i<count;++i, dest+=4)
6401               Если (!stbi__readval(s,packet->channel,dest))
6402                 Возвращает 0
6404           Обновляет left операцией -= с count
6406         Выходит из ближайшего цикла или switch — break;
6412 Возвращает result
```

<a id="sym-2080786"></a>

## stbi__pic_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6415 · function

```
void * stbi__pic_load(stbi__context * s,int * px,int * py,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 6415–6454

```
6417 Объявляет — stbi_uc *result;
6418 Объявляет — int i, x,y, internal_comp;
6419 Вызывает STBI_NOTUSED(ri)
6421 Если (!comp)
6421   Записывает в comp значение &internal_comp
6423 Цикл — for (i=0; i<92; ++i)
6424   Вызывает stbi__get8(s)
6426 Записывает в x значение stbi__get16be(s)
6427 Записывает в y значение stbi__get16be(s)
6429 Если (y > STBI_MAX_DIMENSIONS)
6429   Возвращает stbi__errpuc("too large","Very large image (corrupt?)")
6430 Если (x > STBI_MAX_DIMENSIONS)
6430   Возвращает stbi__errpuc("too large","Very large image (corrupt?)")
6432 Если (stbi__at_eof(s))
6432   Возвращает stbi__errpuc("bad file","file too short (pic header)")
6433 Если (!stbi__mad3sizes_valid(x, y, 4, 0))
6433   Возвращает stbi__errpuc("too large", "PIC image too large to decode")
6435 Вызывает stbi__get32be(s)
6436 Вызывает stbi__get16be(s)
6437 Вызывает stbi__get16be(s)
6440 Записывает в result значение (stbi_uc *) stbi__malloc_mad3(x, y, 4, 0)
6441 Если (!result)
6441   Возвращает stbi__errpuc("outofmem", "Out of memory")
6442 Вызывает memset(result, 0xff, x*y*4)
6444 Если (!stbi__pic_load_core(s,x,y,comp, result))
6445   Вызывает STBI_FREE(result)
6446   Записывает в result значение 0
6448 Записывает в *px значение x
6449 Записывает в *py значение y
6450 Если (req_comp == 0)
6450   Записывает в req_comp значение *comp
6451 Записывает в result значение stbi__convert_format(result,4,req_comp,x,y)
6453 Возвращает result
```

<a id="sym-2080787"></a>

## stbi__pic_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6456 · function

```
int stbi__pic_test(stbi__context * s)
```

AST · строки 6456–6461

```
6458 Объявляет — int r = stbi__pic_test_core(s);
6459 Вызывает stbi__rewind(s)
6460 Возвращает r
```

<a id="sym-2080788"></a>

## stbi__gif_test_raw

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6495 · function

```
int stbi__gif_test_raw(stbi__context * s)
```

AST · строки 6495–6503

```
6497 Объявляет — int sz;
6498 Если (stbi__get8(s) != 'G' || stbi__get8(s) != 'I' || stbi__get8(s) != 'F' || stbi__get8(s) != '8')
6498   Возвращает 0
6499 Записывает в sz значение stbi__get8(s)
6500 Если (sz != '9' && sz != '7')
6500   Возвращает 0
6501 Если (stbi__get8(s) != 'a')
6501   Возвращает 0
6502 Возвращает 1
```

<a id="sym-2080789"></a>

## stbi__gif_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6505 · function

```
int stbi__gif_test(stbi__context * s)
```

AST · строки 6505–6510

```
6507 Объявляет — int r = stbi__gif_test_raw(s);
6508 Вызывает stbi__rewind(s)
6509 Возвращает r
```

<a id="sym-2080790"></a>

## stbi__gif_parse_colortable

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6512 · function

```
void stbi__gif_parse_colortable(stbi__context * s,stbi_uc pal[256][4],int num_entries,int transp)
```

AST · строки 6512–6521

```
6514 Объявляет — int i;
6515 Цикл — for (i=0; i < num_entries; ++i)
6516   Записывает в pal[i][2] значение stbi__get8(s)
6517   Записывает в pal[i][1] значение stbi__get8(s)
6518   Записывает в pal[i][0] значение stbi__get8(s)
6519   Записывает в pal[i][3] значение transp == i ? 0 : 255
```

<a id="sym-2080791"></a>

## stbi__gif_header

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6523 · function

```
int stbi__gif_header(stbi__context * s,stbi__gif * g,int * comp,int is_info)
```

AST · строки 6523–6552

```
6525 Объявляет — stbi_uc version;
6526 Если (stbi__get8(s) != 'G' || stbi__get8(s) != 'I' || stbi__get8(s) != 'F' || stbi__get8(s) != '8')
6527   Возвращает stbi__err("not GIF", "Corrupt GIF")
6529 Записывает в version значение stbi__get8(s)
6530 Если (version != '7' && version != '9')
6530   Возвращает stbi__err("not GIF", "Corrupt GIF")
6531 Если (stbi__get8(s) != 'a')
6531   Возвращает stbi__err("not GIF", "Corrupt GIF")
6533 Записывает в stbi__g_failure_reason значение ""
6534 Записывает в g->w значение stbi__get16le(s)
6535 Записывает в g->h значение stbi__get16le(s)
6536 Записывает в g->flags значение stbi__get8(s)
6537 Записывает в g->bgindex значение stbi__get8(s)
6538 Записывает в g->ratio значение stbi__get8(s)
6539 Записывает в g->transparent значение -1
6541 Если (g->w > STBI_MAX_DIMENSIONS)
6541   Возвращает stbi__err("too large","Very large image (corrupt?)")
6542 Если (g->h > STBI_MAX_DIMENSIONS)
6542   Возвращает stbi__err("too large","Very large image (corrupt?)")
6544 Если (comp != 0)
6544   Записывает в *comp значение 4
6546 Если (is_info)
6546   Возвращает 1
6548 Если (g->flags & 0x80)
6549   Вызывает stbi__gif_parse_colortable(s,g->pal, 2 << (g->flags & 7), -1)
6551 Возвращает 1
```

<a id="sym-2080792"></a>

## stbi__gif_info_raw

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6554 · function

```
int stbi__gif_info_raw(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 6554–6567

```
6556 Объявляет — stbi__gif* g = (stbi__gif*) stbi__malloc(sizeof(stbi__gif));
6557 Если (!g)
6557   Возвращает stbi__err("outofmem", "Out of memory")
6558 Если (!stbi__gif_header(s, g, comp, 1))
6559   Вызывает STBI_FREE(g)
6560   Вызывает stbi__rewind( s )
6561   Возвращает 0
6563 Если (x)
6563   Записывает в *x значение g->w
6564 Если (y)
6564   Записывает в *y значение g->h
6565 Вызывает STBI_FREE(g)
6566 Возвращает 1
```

<a id="sym-2080793"></a>

## stbi__out_gif_code

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6569 · function

```
void stbi__out_gif_code(stbi__gif * g,stbi__uint16 code)
```

AST · строки 6569–6604

```
6571 Объявляет — stbi_uc *p, *c;
6572 Объявляет — int idx;
6576 Если (g->codes[code].prefix >= 0)
6577   Вызывает stbi__out_gif_code(g, g->codes[code].prefix)
6579 Если (g->cur_y >= g->max_y)
6579   Завершает вызов без значения
6581 Записывает в idx значение g->cur_x + g->cur_y
6582 Записывает в p значение &g->out[idx]
6583 Записывает в g->history[idx / 4] значение 1
6585 Записывает в c значение &g->color_table[g->codes[code].suffix * 4]
6586 Если (c[3] > 128)
6587   Записывает в p[0] значение c[2]
6588   Записывает в p[1] значение c[1]
6589   Записывает в p[2] значение c[0]
6590   Записывает в p[3] значение c[3]
6592 Обновляет g->cur_x операцией += с 4
6594 Если (g->cur_x >= g->max_x)
6595   Записывает в g->cur_x значение g->start_x
6596   Обновляет g->cur_y операцией += с g->step
6598   Цикл с условием — while (g->cur_y >= g->max_y && g->parse > 0)
6599     Записывает в g->step значение (1 << g->parse) * g->line_size
6600     Записывает в g->cur_y значение g->start_y + (g->step >> 1)
6601     Операция — --g->parse
```

<a id="sym-2080794"></a>

## stbi__process_gif_raster

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6606 · function

```
stbi_uc * stbi__process_gif_raster(stbi__context * s,stbi__gif * g)
```

AST · строки 6606–6689

```
6608 Объявляет — stbi_uc lzw_cs;
6609 Объявляет — stbi__int32 len, init_code;
6610 Объявляет — stbi__uint32 first;
6611 Объявляет — stbi__int32 codesize, codemask, avail, oldcode, bits, valid_bits, clear;
6612 Объявляет — stbi__gif_lzw *p;
6614 Записывает в lzw_cs значение stbi__get8(s)
6615 Если (lzw_cs > 12)
6615   Возвращает NULL
6616 Записывает в clear значение 1 << lzw_cs
6617 Записывает в first значение 1
6618 Записывает в codesize значение lzw_cs + 1
6619 Записывает в codemask значение (1 << codesize) - 1
6620 Записывает в bits значение 0
6621 Записывает в valid_bits значение 0
6622 Цикл — for (init_code = 0; init_code < clear; init_code++)
6623   Записывает в g->codes[init_code].prefix значение -1
6624   Записывает в g->codes[init_code].first значение (stbi_uc) init_code
6625   Записывает в g->codes[init_code].suffix значение (stbi_uc) init_code
6629 Записывает в avail значение clear+2
6630 Записывает в oldcode значение -1
6632 Записывает в len значение 0
6633 Цикл — for(;;)
6634   Если (valid_bits < codesize)
6635     Если (len == 0)
6636       Записывает в len значение stbi__get8(s)
6637       Если (len == 0)
6638         Возвращает g->out
6640     Операция — --len
6641     Обновляет bits операцией |= с (stbi__int32) stbi__get8(s) << valid_bits
6642     Обновляет valid_bits операцией += с 8
6643   Иначе
6644     Объявляет — stbi__int32 code = bits & codemask;
6645     Обновляет bits операцией >>= с codesize
6646     Обновляет valid_bits операцией -= с codesize
6648     Если (code == clear)
6649       Записывает в codesize значение lzw_cs + 1
6650       Записывает в codemask значение (1 << codesize) - 1
6651       Записывает в avail значение clear + 2
6652       Записывает в oldcode значение -1
6653       Записывает в first значение 0
6654     Иначе
6654       Если (code == clear + 1)
6655         Вызывает stbi__skip(s, len)
6656         Цикл с условием — while ((len = stbi__get8(s)) > 0)
6657           Вызывает stbi__skip(s,len)
6658         Возвращает g->out
6659       Иначе
6659         Если (code <= avail)
6660           Если (first)
6661             Возвращает stbi__errpuc("no clear code", "Corrupt GIF")
6664           Если (oldcode >= 0)
6665             Записывает в p значение &g->codes[avail++]
6666             Если (avail > 8192)
6667               Возвращает stbi__errpuc("too many codes", "Corrupt GIF")
6670             Записывает в p->prefix значение (stbi__int16) oldcode
6671             Записывает в p->first значение g->codes[oldcode].first
6672             Записывает в p->suffix значение (code == avail) ? p->first : g->codes[code].first
6673           Иначе
6673             Если (code == avail)
6674               Возвращает stbi__errpuc("illegal code in raster", "Corrupt GIF")
6676           Вызывает stbi__out_gif_code(g, (stbi__uint16) code)
6678           Если ((avail & codemask) == 0 && avail <= 0x0FFF)
6679             Операция — codesize++
6680             Записывает в codemask значение (1 << codesize) - 1
6683           Записывает в oldcode значение code
6684         Иначе
6685           Возвращает stbi__errpuc("illegal code in raster", "Corrupt GIF")
```

<a id="sym-2080795"></a>

## stbi__gif_load_next

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6693 · function

```
stbi_uc * stbi__gif_load_next(stbi__context * s,stbi__gif * g,int * comp,int req_comp,stbi_uc * two_back)
```

AST · строки 6693–6865

```
6695 Объявляет — int dispose;
6696 Объявляет — int first_frame;
6697 Объявляет — int pi;
6698 Объявляет — int pcount;
6699 Вызывает STBI_NOTUSED(req_comp)
6702 Записывает в first_frame значение 0
6703 Если (g->out == 0)
6704   Если (!stbi__gif_header(s, g, comp,0))
6704     Возвращает 0
6705   Если (!stbi__mad3sizes_valid(4, g->w, g->h, 0))
6706     Возвращает stbi__errpuc("too large", "GIF image is too large")
6707   Записывает в pcount значение g->w * g->h
6708   Записывает в g->out значение (stbi_uc *) stbi__malloc(4 * pcount)
6709   Записывает в g->background значение (stbi_uc *) stbi__malloc(4 * pcount)
6710   Записывает в g->history значение (stbi_uc *) stbi__malloc(pcount)
6711   Если (!g->out || !g->background || !g->history)
6712     Возвращает stbi__errpuc("outofmem", "Out of memory")
6717   Вызывает memset(g->out, 0x00, 4 * pcount)
6718   Вызывает memset(g->background, 0x00, 4 * pcount)
6719   Вызывает memset(g->history, 0x00, pcount)
6720   Записывает в first_frame значение 1
6721 Иначе
6723   Записывает в dispose значение (g->eflags & 0x1C) >> 2
6724   Записывает в pcount значение g->w * g->h
6726   Если ((dispose == 3) && (two_back == 0))
6727     Записывает в dispose значение 2
6730   Если (dispose == 3)
6731     Цикл — for (pi = 0; pi < pcount; ++pi)
6732       Если (g->history[pi])
6733         Вызывает memcpy( &g->out[pi * 4], &two_back[pi * 4], 4 )
6736   Иначе
6736     Если (dispose == 2)
6738       Цикл — for (pi = 0; pi < pcount; ++pi)
6739         Если (g->history[pi])
6740           Вызывает memcpy( &g->out[pi * 4], &g->background[pi * 4], 4 )
6743     Иначе
6751   Вызывает memcpy( g->background, g->out, 4 * g->w * g->h )
6755 Вызывает memset( g->history, 0x00, g->w * g->h )
6757 Цикл — for (;;)
6758   Объявляет — int tag = stbi__get8(s);
6759   Выбор ветви — switch (tag)
6760     Ветка 0x2C
6762       Объявляет — stbi__int32 x, y, w, h;
6763       Объявляет — stbi_uc *o;
6765       Записывает в x значение stbi__get16le(s)
6766       Записывает в y значение stbi__get16le(s)
6767       Записывает в w значение stbi__get16le(s)
6768       Записывает в h значение stbi__get16le(s)
6769       Если (((x + w) > (g->w)) || ((y + h) > (g->h)))
6770         Возвращает stbi__errpuc("bad Image Descriptor", "Corrupt GIF")
6772       Записывает в g->line_size значение g->w * 4
6773       Записывает в g->start_x значение x * 4
6774       Записывает в g->start_y значение y * g->line_size
6775       Записывает в g->max_x значение g->start_x + w * 4
6776       Записывает в g->max_y значение g->start_y + h * g->line_size
6777       Записывает в g->cur_x значение g->start_x
6778       Записывает в g->cur_y значение g->start_y
6784       Если (w == 0)
6785         Записывает в g->cur_y значение g->max_y
6787       Записывает в g->lflags значение stbi__get8(s)
6789       Если (g->lflags & 0x40)
6790         Записывает в g->step значение 8 * g->line_size
6791         Записывает в g->parse значение 3
6792       Иначе
6793         Записывает в g->step значение g->line_size
6794         Записывает в g->parse значение 0
6797       Если (g->lflags & 0x80)
6798         Вызывает stbi__gif_parse_colortable(s,g->lpal, 2 << (g->lflags & 7), g->eflags & 0x01 ? g->transparent : -1)
6799         Записывает в g->color_table значение (stbi_uc *) g->lpal
6800       Иначе
6800         Если (g->flags & 0x80)
6801           Записывает в g->color_table значение (stbi_uc *) g->pal
6802         Иначе
6803           Возвращает stbi__errpuc("missing color table", "Corrupt GIF")
6805       Записывает в o значение stbi__process_gif_raster(s, g)
6806       Если (!o)
6806         Возвращает NULL
6809       Записывает в pcount значение g->w * g->h
6810       Если (first_frame && (g->bgindex > 0))
6812         Цикл — for (pi = 0; pi < pcount; ++pi)
6813           Если (g->history[pi] == 0)
6814             Записывает в g->pal[g->bgindex][3] значение 255
6815             Вызывает memcpy( &g->out[pi * 4], &g->pal[g->bgindex], 4 )
6820       Возвращает o
6823     Ветка 0x21
6825       Объявляет — int len;
6826       Объявляет — int ext = stbi__get8(s);
6827       Если (ext == 0xF9)
6828         Записывает в len значение stbi__get8(s)
6829         Если (len == 4)
6830           Записывает в g->eflags значение stbi__get8(s)
6831           Записывает в g->delay значение 10 * stbi__get16le(s)
6834           Если (g->transparent >= 0)
6835             Записывает в g->pal[g->transparent][3] значение 255
6837           Если (g->eflags & 0x01)
6838             Записывает в g->transparent значение stbi__get8(s)
6839             Если (g->transparent >= 0)
6840               Записывает в g->pal[g->transparent][3] значение 0
6842           Иначе
6844             Вызывает stbi__skip(s, 1)
6845             Записывает в g->transparent значение -1
6847         Иначе
6848           Вызывает stbi__skip(s, len)
6849           Выходит из ближайшего цикла или switch — break;
6852       Цикл с условием — while ((len = stbi__get8(s)) != 0)
6853         Вызывает stbi__skip(s, len)
6855       Выходит из ближайшего цикла или switch — break;
6858     Ветка 0x3B
6859       Возвращает (stbi_uc *) s
6861     Ветка default
6862       Возвращает stbi__errpuc("unknown code", "Corrupt GIF")
```

<a id="sym-2080796"></a>

## stbi__load_gif_main_outofmem

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6867 · function

```
void * stbi__load_gif_main_outofmem(stbi__gif * g,stbi_uc * out,int ** delays)
```

AST · строки 6867–6876

```
6869 Вызывает STBI_FREE(g->out)
6870 Вызывает STBI_FREE(g->history)
6871 Вызывает STBI_FREE(g->background)
6873 Если (out)
6873   Вызывает STBI_FREE(out)
6874 Если (delays && *delays)
6874   Вызывает STBI_FREE(*delays)
6875 Возвращает stbi__errpuc("outofmem", "Out of memory")
```

<a id="sym-2080797"></a>

## stbi__load_gif_main

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6878 · function

```
void * stbi__load_gif_main(stbi__context * s,int ** delays,int * x,int * y,int * z,int * comp,int req_comp)
```

AST · строки 6878–6961

```
6880 Если (stbi__gif_test(s))
6881   Объявляет — int layers = 0;
6882   Объявляет — stbi_uc *u = 0;
6883   Объявляет — stbi_uc *out = 0;
6884   Объявляет — stbi_uc *two_back = 0;
6885   Объявляет — stbi__gif g;
6886   Объявляет — int stride;
6887   Объявляет — int out_size = 0;
6888   Объявляет — int delays_size = 0;
6890   Вызывает STBI_NOTUSED(out_size)
6891   Вызывает STBI_NOTUSED(delays_size)
6893   Вызывает memset(&g, 0, sizeof(g))
6894   Если (delays)
6895     Записывает в *delays значение 0
6898   Тело цикла — do
6899     Записывает в u значение stbi__gif_load_next(s, &g, comp, req_comp, two_back)
6900     Если (u == (stbi_uc *) s)
6900       Записывает в u значение 0
6902     Если (u)
6903       Записывает в *x значение g.w
6904       Записывает в *y значение g.h
6905       Операция — ++layers
6906       Записывает в stride значение g.w * g.h * 4
6908       Если (out)
6909         Объявляет — void *tmp = (stbi_uc*) STBI_REALLOC_SIZED( out, out_size, layers * stride );
6910         Если (!tmp)
6911           Возвращает stbi__load_gif_main_outofmem(&g, out, delays)
6912         Иначе
6913           Записывает в out значение (stbi_uc*) tmp
6914           Записывает в out_size значение layers * stride
6917         Если (delays)
6918           Объявляет — int *new_delays = (int*) STBI_REALLOC_SIZED( *delays, delays_size, sizeof(int) * layers );
6919           Если (!new_delays)
6920             Возвращает stbi__load_gif_main_outofmem(&g, out, delays)
6921           Записывает в *delays значение new_delays
6922           Записывает в delays_size значение layers * sizeof(int)
6924       Иначе
6925         Записывает в out значение (stbi_uc*)stbi__malloc( layers * stride )
6926         Если (!out)
6927           Возвращает stbi__load_gif_main_outofmem(&g, out, delays)
6928         Записывает в out_size значение layers * stride
6929         Если (delays)
6930           Записывает в *delays значение (int*) stbi__malloc( layers * sizeof(int) )
6931           Если (!*delays)
6932             Возвращает stbi__load_gif_main_outofmem(&g, out, delays)
6933           Записывает в delays_size значение layers * sizeof(int)
6936       Вызывает memcpy( out + ((layers - 1) * stride), u, stride )
6937       Если (layers >= 2)
6938         Записывает в two_back значение out - 2 * stride
6941       Если (delays)
6942         Записывает в (*delays)[layers - 1U] значение g.delay
6898   Условие продолжения — (u != 0)
6948   Вызывает STBI_FREE(g.out)
6949   Вызывает STBI_FREE(g.history)
6950   Вызывает STBI_FREE(g.background)
6953   Если (req_comp && req_comp != 4)
6954     Записывает в out значение stbi__convert_format(out, 4, req_comp, layers * g.w, g.h)
6956   Записывает в *z значение layers
6957   Возвращает out
6958 Иначе
6959   Возвращает stbi__errpuc("not GIF", "Image was not as a gif type.")
```

<a id="sym-2080798"></a>

## stbi__gif_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6963 · function

```
void * stbi__gif_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 6963–6990

```
6965 Объявляет — stbi_uc *u = 0;
6966 Объявляет — stbi__gif g;
6967 Вызывает memset(&g, 0, sizeof(g))
6968 Вызывает STBI_NOTUSED(ri)
6970 Записывает в u значение stbi__gif_load_next(s, &g, comp, req_comp, 0)
6971 Если (u == (stbi_uc *) s)
6971   Записывает в u значение 0
6972 Если (u)
6973   Записывает в *x значение g.w
6974   Записывает в *y значение g.h
6978   Если (req_comp && req_comp != 4)
6979     Записывает в u значение stbi__convert_format(u, 4, req_comp, g.w, g.h)
6980 Иначе
6980   Если (g.out)
6982     Вызывает STBI_FREE(g.out)
6986 Вызывает STBI_FREE(g.history)
6987 Вызывает STBI_FREE(g.background)
6989 Возвращает u
```

<a id="sym-2080799"></a>

## stbi__gif_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 6992 · function

```
int stbi__gif_info(stbi__context * s,int * x,int * y,int * comp)
```

Возвращает результат stbi__gif_info_raw с аргументами s,x,y,comp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6992–6995

```
6994 Возвращает stbi__gif_info_raw(s,x,y,comp)
```

<a id="sym-2080800"></a>

## stbi__hdr_test_core

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7002 · function

```
int stbi__hdr_test_core(stbi__context * s,const char * signature)
```

AST · строки 7002–7010

```
7004 Объявляет — int i;
7005 Цикл — for (i=0; signature[i]; ++i)
7006   Если (stbi__get8(s) != signature[i])
7007     Возвращает 0
7008 Вызывает stbi__rewind(s)
7009 Возвращает 1
```

<a id="sym-2080801"></a>

## stbi__hdr_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7012 · function

```
int stbi__hdr_test(stbi__context * s)
```

AST · строки 7012–7021

```
7014 Объявляет — int r = stbi__hdr_test_core(s, "#?RADIANCE\n");
7015 Вызывает stbi__rewind(s)
7016 Если (!r)
7017   Записывает в r значение stbi__hdr_test_core(s, "#?RGBE\n")
7018   Вызывает stbi__rewind(s)
7020 Возвращает r
```

<a id="sym-2080802"></a>

## stbi__hdr_gettoken

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7024 · function

```
char * stbi__hdr_gettoken(stbi__context * z,char * buffer)
```

AST · строки 7024–7044

```
7026 Объявляет — int len=0;
7027 Объявляет — char c = '\0';
7029 Записывает в c значение (char) stbi__get8(z)
7031 Цикл с условием — while (!stbi__at_eof(z) && c != '\n')
7032   Записывает в buffer[len++] значение c
7033   Если (len == STBI__HDR_BUFLEN-1)
7035     Цикл с условием — while (!stbi__at_eof(z) && stbi__get8(z) != '\n')
7036       Операция — ;
7037     Выходит из ближайшего цикла или switch — break;
7039   Записывает в c значение (char) stbi__get8(z)
7042 Записывает в buffer[len] значение 0
7043 Возвращает buffer
```

<a id="sym-2080803"></a>

## stbi__hdr_convert

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7046 · function

```
void stbi__hdr_convert(float * output,stbi_uc * input,int req_comp)
```

AST · строки 7046–7071

```
7048 Если ( input[3] != 0 )
7049   Объявляет — float f1;
7051   Записывает в f1 значение (float) ldexp(1.0f, input[3] - (int)(128 + 8))
7052   Если (req_comp <= 2)
7053     Записывает в output[0] значение (input[0] + input[1] + input[2]) * f1 / 3
7054   Иначе
7055     Записывает в output[0] значение input[0] * f1
7056     Записывает в output[1] значение input[1] * f1
7057     Записывает в output[2] значение input[2] * f1
7059   Если (req_comp == 2)
7059     Записывает в output[1] значение 1
7060   Если (req_comp == 4)
7060     Записывает в output[3] значение 1
7061 Иначе
7062   Выбор ветви — switch (req_comp)
7063     Ветка 4
7063       Записывает в output[3] значение 1
7064     Ветка 3
7064       Записывает в output[0] значение output[1] = output[2] = 0
7065       Выходит из ближайшего цикла или switch — break;
7066     Ветка 2
7066       Записывает в output[1] значение 1
7067     Ветка 1
7067       Записывает в output[0] значение 0
7068       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2080804"></a>

## stbi__hdr_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7073 · function

```
float * stbi__hdr_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 7073–7202

```
7075 Объявляет — char buffer[STBI__HDR_BUFLEN];
7076 Объявляет — char *token;
7077 Объявляет — int valid = 0;
7078 Объявляет — int width, height;
7079 Объявляет — stbi_uc *scanline;
7080 Объявляет — float *hdr_data;
7081 Объявляет — int len;
7082 Объявляет — unsigned char count, value;
7083 Объявляет — int i, j, k, c1,c2, z;
7084 Объявляет — const char *headerToken;
7085 Вызывает STBI_NOTUSED(ri)
7088 Записывает в headerToken значение stbi__hdr_gettoken(s,buffer)
7089 Если (strcmp(headerToken, "#?RADIANCE") != 0 && strcmp(headerToken, "#?RGBE") != 0)
7090   Возвращает stbi__errpf("not HDR", "Corrupt HDR image")
7093 Цикл — for(;;)
7094   Записывает в token значение stbi__hdr_gettoken(s,buffer)
7095   Если (token[0] == 0)
7095     Выходит из ближайшего цикла или switch — break;
7096   Если (strcmp(token, "FORMAT=32-bit_rle_rgbe") == 0)
7096     Записывает в valid значение 1
7099 Если (!valid)
7099   Возвращает stbi__errpf("unsupported format", "Unsupported HDR format")
7103 Записывает в token значение stbi__hdr_gettoken(s,buffer)
7104 Если (strncmp(token, "-Y ", 3))
7104   Возвращает stbi__errpf("unsupported data layout", "Unsupported HDR format")
7105 Обновляет token операцией += с 3
7106 Записывает в height значение (int) strtol(token, &token, 10)
7107 Цикл с условием — while (*token == ' ')
7107   Операция — ++token
7108 Если (strncmp(token, "+X ", 3))
7108   Возвращает stbi__errpf("unsupported data layout", "Unsupported HDR format")
7109 Обновляет token операцией += с 3
7110 Записывает в width значение (int) strtol(token, NULL, 10)
7112 Если (height > STBI_MAX_DIMENSIONS)
7112   Возвращает stbi__errpf("too large","Very large image (corrupt?)")
7113 Если (width > STBI_MAX_DIMENSIONS)
7113   Возвращает stbi__errpf("too large","Very large image (corrupt?)")
7115 Записывает в *x значение width
7116 Записывает в *y значение height
7118 Если (comp)
7118   Записывает в *comp значение 3
7119 Если (req_comp == 0)
7119   Записывает в req_comp значение 3
7121 Если (!stbi__mad4sizes_valid(width, height, req_comp, sizeof(float), 0))
7122   Возвращает stbi__errpf("too large", "HDR image is too large")
7125 Записывает в hdr_data значение (float *) stbi__malloc_mad4(width, height, req_comp, sizeof(float), 0)
7126 Если (!hdr_data)
7127   Возвращает stbi__errpf("outofmem", "Out of memory")
7131 Если ( width < 8 || width >= 32768)
7133   Цикл — for (j=0; j < height; ++j)
7134     Цикл — for (i=0; i < width; ++i)
7135       Объявляет — stbi_uc rgbe[4];
7136       Операция — main_decode_loop: stbi__getn(s, rgbe, 4);
7138       Вызывает stbi__hdr_convert(hdr_data + j * width * req_comp + i * req_comp, rgbe, req_comp)
7141 Иначе
7143   Записывает в scanline значение NULL
7145   Цикл — for (j = 0; j < height; ++j)
7146     Записывает в c1 значение stbi__get8(s)
7147     Записывает в c2 значение stbi__get8(s)
7148     Записывает в len значение stbi__get8(s)
7149     Если (c1 != 2 || c2 != 2 || (len & 0x80))
7152       Объявляет — stbi_uc rgbe[4];
7153       Записывает в rgbe[0] значение (stbi_uc) c1
7154       Записывает в rgbe[1] значение (stbi_uc) c2
7155       Записывает в rgbe[2] значение (stbi_uc) len
7156       Записывает в rgbe[3] значение (stbi_uc) stbi__get8(s)
7157       Вызывает stbi__hdr_convert(hdr_data, rgbe, req_comp)
7158       Записывает в i значение 1
7159       Записывает в j значение 0
7160       Вызывает STBI_FREE(scanline)
7161       Переходит к метке — goto main_decode_loop;
7163     Обновляет len операцией <<= с 8
7164     Обновляет len операцией |= с stbi__get8(s)
7165     Если (len != width)
7165       Вызывает STBI_FREE(hdr_data)
7165       Вызывает STBI_FREE(scanline)
7165       Возвращает stbi__errpf("invalid decoded scanline length", "corrupt HDR")
7166     Если (scanline == NULL)
7167       Записывает в scanline значение (stbi_uc *) stbi__malloc_mad2(width, 4, 0)
7168       Если (!scanline)
7169         Вызывает STBI_FREE(hdr_data)
7170         Возвращает stbi__errpf("outofmem", "Out of memory")
7174     Цикл — for (k = 0; k < 4; ++k)
7175       Объявляет — int nleft;
7176       Записывает в i значение 0
7177       Цикл с условием — while ((nleft = width - i) > 0)
7178         Записывает в count значение stbi__get8(s)
7179         Если (count > 128)
7181           Записывает в value значение stbi__get8(s)
7182           Обновляет count операцией -= с 128
7183           Если (count > nleft)
7183             Вызывает STBI_FREE(hdr_data)
7183             Вызывает STBI_FREE(scanline)
7183             Возвращает stbi__errpf("corrupt", "bad RLE data in HDR")
7184           Цикл — for (z = 0; z < count; ++z)
7185             Записывает в scanline[i++ * 4 + k] значение value
7186         Иначе
7188           Если (count > nleft)
7188             Вызывает STBI_FREE(hdr_data)
7188             Вызывает STBI_FREE(scanline)
7188             Возвращает stbi__errpf("corrupt", "bad RLE data in HDR")
7189           Цикл — for (z = 0; z < count; ++z)
7190             Записывает в scanline[i++ * 4 + k] значение stbi__get8(s)
7194     Цикл — for (i=0; i < width; ++i)
7195       Вызывает stbi__hdr_convert(hdr_data+(j*width + i)*req_comp, scanline + i*4, req_comp)
7197   Если (scanline)
7198     Вызывает STBI_FREE(scanline)
7201 Возвращает hdr_data
```

<a id="sym-2080805"></a>

## stbi__hdr_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7204 · function

```
int stbi__hdr_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 7204–7246

```
7206 Объявляет — char buffer[STBI__HDR_BUFLEN];
7207 Объявляет — char *token;
7208 Объявляет — int valid = 0;
7209 Объявляет — int dummy;
7211 Если (!x)
7211   Записывает в x значение &dummy
7212 Если (!y)
7212   Записывает в y значение &dummy
7213 Если (!comp)
7213   Записывает в comp значение &dummy
7215 Если (stbi__hdr_test(s) == 0)
7216   Вызывает stbi__rewind( s )
7217   Возвращает 0
7220 Цикл — for(;;)
7221   Записывает в token значение stbi__hdr_gettoken(s,buffer)
7222   Если (token[0] == 0)
7222     Выходит из ближайшего цикла или switch — break;
7223   Если (strcmp(token, "FORMAT=32-bit_rle_rgbe") == 0)
7223     Записывает в valid значение 1
7226 Если (!valid)
7227   Вызывает stbi__rewind( s )
7228   Возвращает 0
7230 Записывает в token значение stbi__hdr_gettoken(s,buffer)
7231 Если (strncmp(token, "-Y ", 3))
7232   Вызывает stbi__rewind( s )
7233   Возвращает 0
7235 Обновляет token операцией += с 3
7236 Записывает в *y значение (int) strtol(token, &token, 10)
7237 Цикл с условием — while (*token == ' ')
7237   Операция — ++token
7238 Если (strncmp(token, "+X ", 3))
7239   Вызывает stbi__rewind( s )
7240   Возвращает 0
7242 Обновляет token операцией += с 3
7243 Записывает в *x значение (int) strtol(token, NULL, 10)
7244 Записывает в *comp значение 3
7245 Возвращает 1
```

<a id="sym-2080806"></a>

## stbi__bmp_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7250 · function

```
int stbi__bmp_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 7250–7270

```
7252 Объявляет — void *p;
7253 Объявляет — stbi__bmp_data info;
7255 Записывает в info.all_a значение 255
7256 Записывает в p значение stbi__bmp_parse_header(s, &info)
7257 Если (p == NULL)
7258   Вызывает stbi__rewind( s )
7259   Возвращает 0
7261 Если (x)
7261   Записывает в *x значение s->img_x
7262 Если (y)
7262   Записывает в *y значение s->img_y
7263 Если (comp)
7264   Если (info.bpp == 24 && info.ma == 0xff000000)
7265     Записывает в *comp значение 3
7266   Иначе
7267     Записывает в *comp значение info.ma ? 4 : 3
7269 Возвращает 1
```

<a id="sym-2080807"></a>

## stbi__psd_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7274 · function

```
int stbi__psd_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 7274–7307

```
7276 Объявляет — int channelCount, dummy, depth;
7277 Если (!x)
7277   Записывает в x значение &dummy
7278 Если (!y)
7278   Записывает в y значение &dummy
7279 Если (!comp)
7279   Записывает в comp значение &dummy
7280 Если (stbi__get32be(s) != 0x38425053)
7281   Вызывает stbi__rewind( s )
7282   Возвращает 0
7284 Если (stbi__get16be(s) != 1)
7285   Вызывает stbi__rewind( s )
7286   Возвращает 0
7288 Вызывает stbi__skip(s, 6)
7289 Записывает в channelCount значение stbi__get16be(s)
7290 Если (channelCount < 0 || channelCount > 16)
7291   Вызывает stbi__rewind( s )
7292   Возвращает 0
7294 Записывает в *y значение stbi__get32be(s)
7295 Записывает в *x значение stbi__get32be(s)
7296 Записывает в depth значение stbi__get16be(s)
7297 Если (depth != 8 && depth != 16)
7298   Вызывает stbi__rewind( s )
7299   Возвращает 0
7301 Если (stbi__get16be(s) != 3)
7302   Вызывает stbi__rewind( s )
7303   Возвращает 0
7305 Записывает в *comp значение 4
7306 Возвращает 1
```

<a id="sym-2080808"></a>

## stbi__psd_is16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7309 · function

```
int stbi__psd_is16(stbi__context * s)
```

AST · строки 7309–7334

```
7311 Объявляет — int channelCount, depth;
7312 Если (stbi__get32be(s) != 0x38425053)
7313   Вызывает stbi__rewind( s )
7314   Возвращает 0
7316 Если (stbi__get16be(s) != 1)
7317   Вызывает stbi__rewind( s )
7318   Возвращает 0
7320 Вызывает stbi__skip(s, 6)
7321 Записывает в channelCount значение stbi__get16be(s)
7322 Если (channelCount < 0 || channelCount > 16)
7323   Вызывает stbi__rewind( s )
7324   Возвращает 0
7326 Вызывает STBI_NOTUSED(stbi__get32be(s))
7327 Вызывает STBI_NOTUSED(stbi__get32be(s))
7328 Записывает в depth значение stbi__get16be(s)
7329 Если (depth != 16)
7330   Вызывает stbi__rewind( s )
7331   Возвращает 0
7333 Возвращает 1
```

<a id="sym-2080809"></a>

## stbi__pic_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7338 · function

```
int stbi__pic_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 7338–7393

```
7340 Объявляет — int act_comp=0,num_packets=0,chained,dummy;
7341 Объявляет — stbi__pic_packet packets[10];
7343 Если (!x)
7343   Записывает в x значение &dummy
7344 Если (!y)
7344   Записывает в y значение &dummy
7345 Если (!comp)
7345   Записывает в comp значение &dummy
7347 Если (!stbi__pic_is4(s,"\x53\x80\xF6\x34"))
7348   Вызывает stbi__rewind(s)
7349   Возвращает 0
7352 Вызывает stbi__skip(s, 88)
7354 Записывает в *x значение stbi__get16be(s)
7355 Записывает в *y значение stbi__get16be(s)
7356 Если (stbi__at_eof(s))
7357   Вызывает stbi__rewind( s)
7358   Возвращает 0
7360 Если ( (*x) != 0 && (1 << 28) / (*x) < (*y))
7361   Вызывает stbi__rewind( s )
7362   Возвращает 0
7365 Вызывает stbi__skip(s, 8)
7367 Тело цикла — do
7368   Объявляет — stbi__pic_packet *packet;
7370   Если (num_packets==sizeof(packets)/sizeof(packets[0]))
7371     Возвращает 0
7373   Записывает в packet значение &packets[num_packets++]
7374   Записывает в chained значение stbi__get8(s)
7375   Записывает в packet->size значение stbi__get8(s)
7376   Записывает в packet->type значение stbi__get8(s)
7377   Записывает в packet->channel значение stbi__get8(s)
7378   Обновляет act_comp операцией |= с packet->channel
7380   Если (stbi__at_eof(s))
7381     Вызывает stbi__rewind( s )
7382     Возвращает 0
7384   Если (packet->size != 8)
7385     Вызывает stbi__rewind( s )
7386     Возвращает 0
7367 Условие продолжения — (chained)
7390 Записывает в *comp значение (act_comp & 0x10 ? 4 : 3)
7392 Возвращает 1
```

<a id="sym-2080810"></a>

## stbi__pnm_test

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7409 · function

```
int stbi__pnm_test(stbi__context * s)
```

AST · строки 7409–7419

```
7411 Объявляет — char p, t;
7412 Записывает в p значение (char) stbi__get8(s)
7413 Записывает в t значение (char) stbi__get8(s)
7414 Если (p != 'P' || (t != '5' && t != '6'))
7415   Вызывает stbi__rewind( s )
7416   Возвращает 0
7418 Возвращает 1
```

<a id="sym-2080811"></a>

## stbi__pnm_load

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7421 · function

```
void * stbi__pnm_load(stbi__context * s,int * x,int * y,int * comp,int req_comp,stbi__result_info * ri)
```

AST · строки 7421–7449

```
7423 Объявляет — stbi_uc *out;
7424 Вызывает STBI_NOTUSED(ri)
7426 Записывает в ri->bits_per_channel значение stbi__pnm_info(s, (int *)&s->img_x, (int *)&s->img_y, (int *)&s->img_n)
7427 Если (ri->bits_per_channel == 0)
7428   Возвращает 0
7430 Если (s->img_y > STBI_MAX_DIMENSIONS)
7430   Возвращает stbi__errpuc("too large","Very large image (corrupt?)")
7431 Если (s->img_x > STBI_MAX_DIMENSIONS)
7431   Возвращает stbi__errpuc("too large","Very large image (corrupt?)")
7433 Записывает в *x значение s->img_x
7434 Записывает в *y значение s->img_y
7435 Если (comp)
7435   Записывает в *comp значение s->img_n
7437 Если (!stbi__mad4sizes_valid(s->img_n, s->img_x, s->img_y, ri->bits_per_channel / 8, 0))
7438   Возвращает stbi__errpuc("too large", "PNM too large")
7440 Записывает в out значение (stbi_uc *) stbi__malloc_mad4(s->img_n, s->img_x, s->img_y, ri->bits_per_channel / 8, 0)
7441 Если (!out)
7441   Возвращает stbi__errpuc("outofmem", "Out of memory")
7442 Вызывает stbi__getn(s, out, s->img_n * s->img_x * s->img_y * (ri->bits_per_channel / 8))
7444 Если (req_comp && req_comp != s->img_n)
7445   Записывает в out значение stbi__convert_format(out, s->img_n, req_comp, s->img_x, s->img_y)
7446   Если (out == NULL)
7446     Возвращает out
7448 Возвращает out
```

<a id="sym-2080812"></a>

## stbi__pnm_isspace

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7451 · function

```
int stbi__pnm_isspace(char c)
```

AST · строки 7451–7454

```
7453 Возвращает c == ' ' || c == '\t' || c == '\n' || c == '\v' || c == '\f' || c == '\r'
```

<a id="sym-2080813"></a>

## stbi__pnm_skip_whitespace

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7456 · function

```
void stbi__pnm_skip_whitespace(stbi__context * s,char * c)
```

AST · строки 7456–7468

```
7458 Цикл — for (;;)
7459   Цикл с условием — while (!stbi__at_eof(s) && stbi__pnm_isspace(*c))
7460     Записывает в *c значение (char) stbi__get8(s)
7462   Если (stbi__at_eof(s) || *c != '#')
7463     Выходит из ближайшего цикла или switch — break;
7465   Цикл с условием — while (!stbi__at_eof(s) && *c != '\n' && *c != '\r' )
7466     Записывает в *c значение (char) stbi__get8(s)
```

<a id="sym-2080814"></a>

## stbi__pnm_isdigit

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7470 · function

```
int stbi__pnm_isdigit(char c)
```

AST · строки 7470–7473

```
7472 Возвращает c >= '0' && c <= '9'
```

<a id="sym-2080815"></a>

## stbi__pnm_getinteger

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7475 · function

```
int stbi__pnm_getinteger(stbi__context * s,char * c)
```

AST · строки 7475–7485

```
7477 Объявляет — int value = 0;
7479 Цикл с условием — while (!stbi__at_eof(s) && stbi__pnm_isdigit(*c))
7480   Записывает в value значение value*10 + (*c - '0')
7481   Записывает в *c значение (char) stbi__get8(s)
7484 Возвращает value
```

<a id="sym-2080816"></a>

## stbi__pnm_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7487 · function

```
int stbi__pnm_info(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 7487–7524

```
7489 Объявляет — int maxv, dummy;
7490 Объявляет — char c, p, t;
7492 Если (!x)
7492   Записывает в x значение &dummy
7493 Если (!y)
7493   Записывает в y значение &dummy
7494 Если (!comp)
7494   Записывает в comp значение &dummy
7496 Вызывает stbi__rewind(s)
7499 Записывает в p значение (char) stbi__get8(s)
7500 Записывает в t значение (char) stbi__get8(s)
7501 Если (p != 'P' || (t != '5' && t != '6'))
7502   Вызывает stbi__rewind(s)
7503   Возвращает 0
7506 Записывает в *comp значение (t == '6') ? 3 : 1
7508 Записывает в c значение (char) stbi__get8(s)
7509 Вызывает stbi__pnm_skip_whitespace(s, &c)
7511 Записывает в *x значение stbi__pnm_getinteger(s, &c)
7512 Вызывает stbi__pnm_skip_whitespace(s, &c)
7514 Записывает в *y значение stbi__pnm_getinteger(s, &c)
7515 Вызывает stbi__pnm_skip_whitespace(s, &c)
7517 Записывает в maxv значение stbi__pnm_getinteger(s, &c)
7518 Если (maxv > 65535)
7519   Возвращает stbi__err("max value > 65535", "PPM image supports only 8-bit and 16-bit images")
7520 Иначе
7520   Если (maxv > 255)
7521     Возвращает 16
7522   Иначе
7523     Возвращает 8
```

<a id="sym-2080817"></a>

## stbi__pnm_is16

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7526 · function

```
int stbi__pnm_is16(stbi__context * s)
```

AST · строки 7526–7531

```
7528 Если (stbi__pnm_info(s, NULL, NULL, NULL) == 16)
7529   Возвращает 1
7530 Возвращает 0
```

<a id="sym-2080818"></a>

## stbi__info_main

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7534 · function

```
int stbi__info_main(stbi__context * s,int * x,int * y,int * comp)
```

AST · строки 7534–7574

```
7536 Ветка препроцессора — #ifndef STBI_NO_JPEG
7537   Если (stbi__jpeg_info(s, x, y, comp))
7537     Возвращает 1
7540 Ветка препроцессора — #ifndef STBI_NO_PNG
7541   Если (stbi__png_info(s, x, y, comp))
7541     Возвращает 1
7544 Ветка препроцессора — #ifndef STBI_NO_GIF
7545   Если (stbi__gif_info(s, x, y, comp))
7545     Возвращает 1
7548 Ветка препроцессора — #ifndef STBI_NO_BMP
7549   Если (stbi__bmp_info(s, x, y, comp))
7549     Возвращает 1
7552 Ветка препроцессора — #ifndef STBI_NO_PSD
7553   Если (stbi__psd_info(s, x, y, comp))
7553     Возвращает 1
7556 Ветка препроцессора — #ifndef STBI_NO_PIC
7557   Если (stbi__pic_info(s, x, y, comp))
7557     Возвращает 1
7560 Ветка препроцессора — #ifndef STBI_NO_PNM
7561   Если (stbi__pnm_info(s, x, y, comp))
7561     Возвращает 1
7564 Ветка препроцессора — #ifndef STBI_NO_HDR
7565   Если (stbi__hdr_info(s, x, y, comp))
7565     Возвращает 1
7569 Ветка препроцессора — #ifndef STBI_NO_TGA
7570   Если (stbi__tga_info(s, x, y, comp))
7571     Возвращает 1
7573 Возвращает stbi__err("unknown image type", "Image not of any known type, or corrupt")
```

<a id="sym-2080819"></a>

## stbi__is_16_main

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7576 · function

```
int stbi__is_16_main(stbi__context * s)
```

AST · строки 7576–7590

```
7578 Ветка препроцессора — #ifndef STBI_NO_PNG
7579   Если (stbi__png_is16(s))
7579     Возвращает 1
7582 Ветка препроцессора — #ifndef STBI_NO_PSD
7583   Если (stbi__psd_is16(s))
7583     Возвращает 1
7586 Ветка препроцессора — #ifndef STBI_NO_PNM
7587   Если (stbi__pnm_is16(s))
7587     Возвращает 1
7589 Возвращает 0
```

<a id="sym-2080820"></a>

## stbi_info

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7593 · function

```
STBIDEF int stbi_info(char const * filename,int * x,int * y,int * comp)
```

AST · строки 7593–7601

```
7595 Объявляет — FILE *f = stbi__fopen(filename, "rb");
7596 Объявляет — int result;
7597 Если (!f)
7597   Возвращает stbi__err("can't fopen", "Unable to open file")
7598 Записывает в result значение stbi_info_from_file(f, x, y, comp)
7599 Вызывает fclose(f)
7600 Возвращает result
```

<a id="sym-2080821"></a>

## stbi_info_from_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7603 · function

```
STBIDEF int stbi_info_from_file(FILE * f,int * x,int * y,int * comp)
```

AST · строки 7603–7612

```
7605 Объявляет — int r;
7606 Объявляет — stbi__context s;
7607 Объявляет — long pos = ftell(f);
7608 Вызывает stbi__start_file(&s, f)
7609 Записывает в r значение stbi__info_main(&s,x,y,comp)
7610 Вызывает fseek(f,pos,SEEK_SET)
7611 Возвращает r
```

<a id="sym-2080822"></a>

## stbi_is_16_bit

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7614 · function

```
STBIDEF int stbi_is_16_bit(char const * filename)
```

AST · строки 7614–7622

```
7616 Объявляет — FILE *f = stbi__fopen(filename, "rb");
7617 Объявляет — int result;
7618 Если (!f)
7618   Возвращает stbi__err("can't fopen", "Unable to open file")
7619 Записывает в result значение stbi_is_16_bit_from_file(f)
7620 Вызывает fclose(f)
7621 Возвращает result
```

<a id="sym-2080823"></a>

## stbi_is_16_bit_from_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7624 · function

```
STBIDEF int stbi_is_16_bit_from_file(FILE * f)
```

AST · строки 7624–7633

```
7626 Объявляет — int r;
7627 Объявляет — stbi__context s;
7628 Объявляет — long pos = ftell(f);
7629 Вызывает stbi__start_file(&s, f)
7630 Записывает в r значение stbi__is_16_main(&s)
7631 Вызывает fseek(f,pos,SEEK_SET)
7632 Возвращает r
```

<a id="sym-2080824"></a>

## stbi_info_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7636 · function

```
STBIDEF int stbi_info_from_memory(stbi_uc const * buffer,int len,int * x,int * y,int * comp)
```

AST · строки 7636–7641

```
7638 Объявляет — stbi__context s;
7639 Вызывает stbi__start_mem(&s,buffer,len)
7640 Возвращает stbi__info_main(&s,x,y,comp)
```

<a id="sym-2080825"></a>

## stbi_info_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7643 · function

```
STBIDEF int stbi_info_from_callbacks(stbi_io_callbacks const * c,void * user,int * x,int * y,int * comp)
```

AST · строки 7643–7648

```
7645 Объявляет — stbi__context s;
7646 Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *) c, user)
7647 Возвращает stbi__info_main(&s,x,y,comp)
```

<a id="sym-2080826"></a>

## stbi_is_16_bit_from_memory

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7650 · function

```
STBIDEF int stbi_is_16_bit_from_memory(stbi_uc const * buffer,int len)
```

AST · строки 7650–7655

```
7652 Объявляет — stbi__context s;
7653 Вызывает stbi__start_mem(&s,buffer,len)
7654 Возвращает stbi__is_16_main(&s)
```

<a id="sym-2080827"></a>

## stbi_is_16_bit_from_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image.h, строка 7657 · function

```
STBIDEF int stbi_is_16_bit_from_callbacks(stbi_io_callbacks const * c,void * user)
```

AST · строки 7657–7662

```
7659 Объявляет — stbi__context s;
7660 Вызывает stbi__start_callbacks(&s, (stbi_io_callbacks *) c, user)
7661 Возвращает stbi__is_16_main(&s)
```

<a id="sym-2080828"></a>

## stbi_write_png

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 176 · prototype

```
STBIWDEF int stbi_write_png(char const * filename,int w,int h,int comp,const void * data,int stride_in_bytes)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080882)

<a id="sym-2080829"></a>

## stbi_write_bmp

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 177 · prototype

```
STBIWDEF int stbi_write_bmp(char const * filename,int w,int h,int comp,const void * data)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080860)

<a id="sym-2080830"></a>

## stbi_write_tga

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 178 · prototype

```
STBIWDEF int stbi_write_tga(char const * filename,int w,int h,int comp,const void * data)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080863)

<a id="sym-2080831"></a>

## stbi_write_hdr

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 179 · prototype

```
STBIWDEF int stbi_write_hdr(char const * filename,int w,int h,int comp,const float * data)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080870)

<a id="sym-2080832"></a>

## stbi_write_jpg

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 180 · prototype

```
STBIWDEF int stbi_write_jpg(char const * filename,int x,int y,int comp,const void * data,int quality)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080890)

<a id="sym-2080833"></a>

## stbiw_convert_wchar_to_utf8

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 183 · prototype

```
STBIWDEF int stbiw_convert_wchar_to_utf8(char * buffer,size_t bufferlen,const wchar_t * input)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080845)

<a id="sym-2080834"></a>

## stbi_write_png_to_func

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 189 · prototype

```
STBIWDEF int stbi_write_png_to_func(stbi_write_func * func,void * context,int w,int h,int comp,const void * data,int stride_in_bytes)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080883)

<a id="sym-2080835"></a>

## stbi_write_bmp_to_func

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 190 · prototype

```
STBIWDEF int stbi_write_bmp_to_func(stbi_write_func * func,void * context,int w,int h,int comp,const void * data)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080859)

<a id="sym-2080836"></a>

## stbi_write_tga_to_func

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 191 · prototype

```
STBIWDEF int stbi_write_tga_to_func(stbi_write_func * func,void * context,int w,int h,int comp,const void * data)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080862)

<a id="sym-2080837"></a>

## stbi_write_hdr_to_func

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 192 · prototype

```
STBIWDEF int stbi_write_hdr_to_func(stbi_write_func * func,void * context,int w,int h,int comp,const float * data)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080869)

<a id="sym-2080838"></a>

## stbi_write_jpg_to_func

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 193 · prototype

```
STBIWDEF int stbi_write_jpg_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const void * data,int quality)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080889)

<a id="sym-2080839"></a>

## stbi_flip_vertically_on_write

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 195 · prototype

```
STBIWDEF void stbi_flip_vertically_on_write(int flip_boolean)
```

[Разбор связанной реализации](symbols-2081.md#sym-2080840)

<a id="sym-2080840"></a>

## stbi_flip_vertically_on_write

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 262 · function

```
STBIWDEF void stbi_flip_vertically_on_write(int flag)
```

Выполняет присваивание stbi__flip_vertically_on_write из flag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 262–265

```
264 Записывает в stbi__flip_vertically_on_write значение flag
```

<a id="sym-2080841"></a>

## stbi__start_write_callbacks

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 276 · function

```
void stbi__start_write_callbacks(stbi__write_context * s,stbi_write_func * c,void * context)
```

AST · строки 276–280

```
278 Записывает в s->func значение c
279 Записывает в s->context значение context
```

<a id="sym-2080842"></a>

## stbi__stdio_write

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 284 · function

```
void stbi__stdio_write(void * context,void * data,int size)
```

AST · строки 284–287

```
286 Вызывает fwrite(data,1,size,(FILE*) context)
```

<a id="sym-2080843"></a>

## MultiByteToWideChar

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 295 · prototype

```
STBIW_EXTERN int __stdcall MultiByteToWideChar(unsigned int cp,unsigned long flags,const char * str,int cbmb,wchar_t * widestr,int cchwide)
```

Реализация для этой записи пока не установлена.

<a id="sym-2080844"></a>

## WideCharToMultiByte

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 296 · prototype

```
STBIW_EXTERN int __stdcall WideCharToMultiByte(unsigned int cp,unsigned long flags,const wchar_t * widestr,int cchwide,char * str,int cbmb,const char * defchar,int * used_default)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1313](symbols-2081.md#sym-2080643) · [строка 300](symbols-2081.md#sym-2080845) · [строка 1331](symbols-2082.md#sym-2081316) · [строка 300](symbols-2082.md#sym-2081519)

<a id="sym-2080845"></a>

## stbiw_convert_wchar_to_utf8

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 298 · function

```
STBIWDEF int stbiw_convert_wchar_to_utf8(char * buffer,size_t bufferlen,const wchar_t * input)
```

AST · строки 298–301

```
300 Возвращает WideCharToMultiByte(65001 /* UTF8 */, 0, input, -1, buffer, (int) bufferlen, NULL, NULL)
```

<a id="sym-2080846"></a>

## stbiw__fopen

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 304 · function

```
FILE * stbiw__fopen(char const * filename,char const * mode)
```

AST · строки 304–330

```
306 Объявляет — FILE *f;
307 Ветка препроцессора — #if defined(_WIN32) && defined(STBIW_WINDOWS_UTF8)
308   Объявляет — wchar_t wMode[64];
309   Объявляет — wchar_t wFilename[1024];
310   Если (0 == MultiByteToWideChar(65001 /* UTF8 */, 0, filename, -1, wFilename, sizeof(wFilename)/sizeof(*wFilename)))
311     Возвращает 0
313   Если (0 == MultiByteToWideChar(65001 /* UTF8 */, 0, mode, -1, wMode, sizeof(wMode)/sizeof(*wMode)))
314     Возвращает 0
316   Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER >= 1400
317     Если (0 != _wfopen_s(&f, wFilename, wMode))
318       Записывает в f значение 0
319     Ветка препроцессора — #else
320       Записывает в f значение _wfopen(wFilename, wMode)
323   Ветка препроцессора — #elif defined(_MSC_VER) && _MSC_VER >= 1400
324     Если (0 != fopen_s(&f, filename, mode))
325       Записывает в f значение 0
326     Ветка препроцессора — #else
327       Записывает в f значение fopen(filename, mode)
329 Возвращает f
```

<a id="sym-2080847"></a>

## stbi__start_write_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 332 · function

```
int stbi__start_write_file(stbi__write_context * s,const char * filename)
```

AST · строки 332–337

```
334 Объявляет — FILE *f = stbiw__fopen(filename, "wb");
335 Вызывает stbi__start_write_callbacks(s, stbi__stdio_write, (void *) f)
336 Возвращает f != NULL
```

<a id="sym-2080848"></a>

## stbi__end_write_file

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 339 · function

```
void stbi__end_write_file(stbi__write_context * s)
```

AST · строки 339–342

```
341 Вызывает fclose((FILE *)s->context)
```

<a id="sym-2080849"></a>

## stbiw__writefv

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 349 · function

```
void stbiw__writefv(stbi__write_context * s,const char * fmt,va_list v)
```

AST с фрагментами · строки 349–376

```
351 Цикл с условием — while (*fmt)
352   Выбор ветви — switch (*fmt++)
353     Ветка ' '
353       Выходит из ближайшего цикла или switch — break;
354     Ветка '1'
354       Объявляет — unsigned char x = STBIW_UCHAR(va_arg(v, int));
355       Вызывает s->func(s->context,&x,1)
356       Выходит из ближайшего цикла или switch — break;
357     Ветка '2'
357       Объявляет — int x = va_arg(v,int);
358       Объявляет — unsigned char b[2];
359       Записывает в b[0] значение STBIW_UCHAR(x)
360       Записывает в b[1] значение STBIW_UCHAR(x>>8)
361       Вызывает s->func(s->context,b,2)
362       Выходит из ближайшего цикла или switch — break;
363     Ветка '4'
363       Объявляет — stbiw_uint32 x = va_arg(v,int);
364       Объявляет — unsigned char b[4];
365       Записывает в b[0] значение STBIW_UCHAR(x)
366       Записывает в b[1] значение STBIW_UCHAR(x>>8)
367       Записывает в b[2] значение STBIW_UCHAR(x>>16)
368       Записывает в b[3] значение STBIW_UCHAR(x>>24)
369       Вызывает s->func(s->context,b,4)
370       Выходит из ближайшего цикла или switch — break;
371     Ветка default
372       Вызывает STBIW_ASSERT(0)
373       Завершает вызов без значения
```

<a id="sym-2080850"></a>

## stbiw__writef

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 378 · function

```
void stbiw__writef(stbi__write_context * s,const char * fmt,...)
```

AST · строки 378–384

```
380 Объявляет — va_list v;
381 Вызывает va_start(v, fmt)
382 Вызывает stbiw__writefv(s, fmt, v)
383 Вызывает va_end(v)
```

<a id="sym-2080851"></a>

## stbiw__write_flush

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 386 · function

```
void stbiw__write_flush(stbi__write_context * s)
```

AST · строки 386–392

```
388 Если (s->buf_used)
389   Вызывает s->func(s->context, &s->buffer, s->buf_used)
390   Записывает в s->buf_used значение 0
```

<a id="sym-2080852"></a>

## stbiw__putc

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 394 · function

```
void stbiw__putc(stbi__write_context * s,unsigned char c)
```

Передаёт управление s->func с аргументами s->context, &c, 1. Сам вызов записан как отдельная инструкция.

AST · строки 394–397

```
396 Вызывает s->func(s->context, &c, 1)
```

<a id="sym-2080853"></a>

## stbiw__write1

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 399 · function

```
void stbiw__write1(stbi__write_context * s,unsigned char a)
```

AST · строки 399–404

```
401 Если ((size_t)s->buf_used + 1 > sizeof(s->buffer))
402   Вызывает stbiw__write_flush(s)
403 Записывает в s->buffer[s->buf_used++] значение a
```

<a id="sym-2080854"></a>

## stbiw__write3

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 406 · function

```
void stbiw__write3(stbi__write_context * s,unsigned char a,unsigned char b,unsigned char c)
```

AST · строки 406–416

```
408 Объявляет — int n;
409 Если ((size_t)s->buf_used + 3 > sizeof(s->buffer))
410   Вызывает stbiw__write_flush(s)
411 Записывает в n значение s->buf_used
412 Записывает в s->buf_used значение n+3
413 Записывает в s->buffer[n+0] значение a
414 Записывает в s->buffer[n+1] значение b
415 Записывает в s->buffer[n+2] значение c
```

<a id="sym-2080855"></a>

## stbiw__write_pixel

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 418 · function

```
void stbiw__write_pixel(stbi__write_context * s,int rgb_dir,int comp,int write_alpha,int expand_mono,unsigned char * d)
```

AST · строки 418–449

```
420 Объявляет — unsigned char bg[3] = { 255, 0, 255}, px[3];
421 Объявляет — int k;
423 Если (write_alpha < 0)
424   Вызывает stbiw__write1(s, d[comp - 1])
426 Выбор ветви — switch (comp)
427   Ветка 2
428   Ветка 1
429     Если (expand_mono)
430       Вызывает stbiw__write3(s, d[0], d[0], d[0])
431     Иначе
432       Вызывает stbiw__write1(s, d[0])
433     Выходит из ближайшего цикла или switch — break;
434   Ветка 4
435     Если (!write_alpha)
437       Цикл — for (k = 0; k < 3; ++k)
438         Записывает в px[k] значение bg[k] + ((d[k] - bg[k]) * d[3]) / 255
439       Вызывает stbiw__write3(s, px[1 - rgb_dir], px[1], px[1 + rgb_dir])
440       Выходит из ближайшего цикла или switch — break;
443   Ветка 3
444     Вызывает stbiw__write3(s, d[1 - rgb_dir], d[1], d[1 + rgb_dir])
445     Выходит из ближайшего цикла или switch — break;
447 Если (write_alpha > 0)
448   Вызывает stbiw__write1(s, d[comp - 1])
```

<a id="sym-2080856"></a>

## stbiw__write_pixels

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 451 · function

```
void stbiw__write_pixels(stbi__write_context * s,int rgb_dir,int vdir,int x,int y,int comp,void * data,int write_alpha,int scanline_pad,int expand_mono)
```

AST · строки 451–476

```
453 Объявляет — stbiw_uint32 zero = 0;
454 Объявляет — int i,j, j_end;
456 Если (y <= 0)
457   Завершает вызов без значения
459 Если (stbi__flip_vertically_on_write)
460   Обновляет vdir операцией *= с -1
462 Если (vdir < 0)
463   Записывает в j_end значение -1
463   Записывает в j значение y-1
464 Иначе
465   Записывает в j_end значение y
465   Записывает в j значение 0
468 Цикл — for (; j != j_end; j += vdir)
469   Цикл — for (i=0; i < x; ++i)
470     Объявляет — unsigned char *d = (unsigned char *) data + (j*x+i)*comp;
471     Вызывает stbiw__write_pixel(s, rgb_dir, comp, write_alpha, expand_mono, d)
473   Вызывает stbiw__write_flush(s)
474   Вызывает s->func(s->context, &zero, scanline_pad)
```

<a id="sym-2080857"></a>

## stbiw__outfile

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 478 · function

```
int stbiw__outfile(stbi__write_context * s,int rgb_dir,int vdir,int x,int y,int comp,int expand_mono,void * data,int alpha,int pad,const char * fmt,...)
```

AST · строки 478–490

```
480 Если (y < 0 || x < 0)
481   Возвращает 0
482 Иначе
483   Объявляет — va_list v;
484   Вызывает va_start(v, fmt)
485   Вызывает stbiw__writefv(s, fmt, v)
486   Вызывает va_end(v)
487   Вызывает stbiw__write_pixels(s,rgb_dir,vdir,x,y,comp,data,alpha,pad, expand_mono)
488   Возвращает 1
```

<a id="sym-2080858"></a>

## stbi_write_bmp_core

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 492 · function

```
int stbi_write_bmp_core(stbi__write_context * s,int x,int y,int comp,const void * data)
```

AST · строки 492–510

```
494 Если (comp != 4)
496   Объявляет — int pad = (-x*3) & 3;
497   Возвращает stbiw__outfile(s,-1,-1,x,y,comp,1,(void *) data,0,pad, "11 4 22 4" "4 44 22 444444", 'B', 'M', 14+40+(x*3+pad)*y, 0,0, 14+40, // file header 40, x,y, 1,24, 0,0,0,0,0,0)
501 Иначе
505   Возвращает stbiw__outfile(s,-1,-1,x,y,comp,1,(void *)data,1,0, "11 4 22 4" "4 44 22 444444 4444 4 444 444 444 444", 'B', 'M', 14+108+x*y*4, 0, 0, 14+108, // file header 108, x,y, 1,32, 3,0,0,0,0,0, 0xff0000,0xff00,0xff,0xff000000u, 0, 0,0,0, 0,0,0, 0,0,0, 0,0,0)
```

<a id="sym-2080859"></a>

## stbi_write_bmp_to_func

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 512 · function

```
STBIWDEF int stbi_write_bmp_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const void * data)
```

AST · строки 512–517

```
514 Объявляет — stbi__write_context s {};
515 Вызывает stbi__start_write_callbacks(&s, func, context)
516 Возвращает stbi_write_bmp_core(&s, x, y, comp, data)
```

<a id="sym-2080860"></a>

## stbi_write_bmp

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 520 · function

```
STBIWDEF int stbi_write_bmp(char const * filename,int x,int y,int comp,const void * data)
```

AST · строки 520–529

```
522 Объявляет — stbi__write_context s {};
523 Если (stbi__start_write_file(&s,filename))
524   Объявляет — int r = stbi_write_bmp_core(&s, x, y, comp, data);
525   Вызывает stbi__end_write_file(&s)
526   Возвращает r
527 Иначе
528   Возвращает 0
```

<a id="sym-2080861"></a>

## stbi_write_tga_core

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 532 · function

```
int stbi_write_tga_core(stbi__write_context * s,int x,int y,int comp,void * data)
```

AST · строки 532–609

```
534 Объявляет — int has_alpha = (comp == 2 || comp == 4);
535 Объявляет — int colorbytes = has_alpha ? comp-1 : comp;
536 Объявляет — int format = colorbytes < 2 ? 3 : 2;
538 Если (y < 0 || x < 0)
539   Возвращает 0
541 Если (!stbi_write_tga_with_rle)
542   Возвращает stbiw__outfile(s, -1, -1, x, y, comp, 0, (void *) data, has_alpha, 0, "111 221 2222 11", 0, 0, format, 0, 0, 0, 0, 0, x, y, (colorbytes + has_alpha) * 8, has_alpha * 8)
544 Иначе
545   Объявляет — int i,j,k;
546   Объявляет — int jend, jdir;
548   Вызывает stbiw__writef(s, "111 221 2222 11", 0,0,format+8, 0,0,0, 0,0,x,y, (colorbytes + has_alpha) * 8, has_alpha * 8)
550   Если (stbi__flip_vertically_on_write)
551     Записывает в j значение 0
552     Записывает в jend значение y
553     Записывает в jdir значение 1
554   Иначе
555     Записывает в j значение y-1
556     Записывает в jend значение -1
557     Записывает в jdir значение -1
559   Цикл — for (; j != jend; j += jdir)
560     Объявляет — unsigned char *row = (unsigned char *) data + j * x * comp;
561     Объявляет — int len;
563     Цикл — for (i = 0; i < x; i += len)
564       Объявляет — unsigned char *begin = row + i * comp;
565       Объявляет — int diff = 1;
566       Записывает в len значение 1
568       Если (i < x - 1)
569         Операция — ++len
570         Записывает в diff значение memcmp(begin, row + (i + 1) * comp, comp)
571         Если (diff)
572           Объявляет — const unsigned char *prev = begin;
573           Цикл — for (k = i + 2; k < x && len < 128; ++k)
574             Если (memcmp(prev, row + k * comp, comp))
575               Обновляет prev операцией += с comp
576               Операция — ++len
577             Иначе
578               Операция — --len
579               Выходит из ближайшего цикла или switch — break;
582         Иначе
583           Цикл — for (k = i + 2; k < x && len < 128; ++k)
584             Если (!memcmp(begin, row + k * comp, comp))
585               Операция — ++len
586             Иначе
587               Выходит из ближайшего цикла или switch — break;
593       Если (diff)
594         Объявляет — unsigned char header = STBIW_UCHAR(len - 1);
595         Вызывает stbiw__write1(s, header)
596         Цикл — for (k = 0; k < len; ++k)
597           Вызывает stbiw__write_pixel(s, -1, comp, has_alpha, 0, begin + k * comp)
599       Иначе
600         Объявляет — unsigned char header = STBIW_UCHAR(len - 129);
601         Вызывает stbiw__write1(s, header)
602         Вызывает stbiw__write_pixel(s, -1, comp, has_alpha, 0, begin)
606   Вызывает stbiw__write_flush(s)
608 Возвращает 1
```

<a id="sym-2080862"></a>

## stbi_write_tga_to_func

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 611 · function

```
STBIWDEF int stbi_write_tga_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const void * data)
```

AST · строки 611–616

```
613 Объявляет — stbi__write_context s {};
614 Вызывает stbi__start_write_callbacks(&s, func, context)
615 Возвращает stbi_write_tga_core(&s, x, y, comp, (void *) data)
```

<a id="sym-2080863"></a>

## stbi_write_tga

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 619 · function

```
STBIWDEF int stbi_write_tga(char const * filename,int x,int y,int comp,const void * data)
```

AST · строки 619–628

```
621 Объявляет — stbi__write_context s {};
622 Если (stbi__start_write_file(&s,filename))
623   Объявляет — int r = stbi_write_tga_core(&s, x, y, comp, (void *) data);
624   Вызывает stbi__end_write_file(&s)
625   Возвращает r
626 Иначе
627   Возвращает 0
```

<a id="sym-2080864"></a>

## stbiw__linear_to_rgbe

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 639 · function

```
void stbiw__linear_to_rgbe(unsigned char * rgbe,float * linear)
```

AST · строки 639–654

```
641 Объявляет — int exponent;
642 Объявляет — float maxcomp = stbiw__max(linear[0], stbiw__max(linear[1], linear[2]));
644 Если (maxcomp < 1e-32f)
645   Записывает в rgbe[0] значение rgbe[1] = rgbe[2] = rgbe[3] = 0
646 Иначе
647   Объявляет — float normalize = (float) frexp(maxcomp, &exponent) * 256.0f/maxcomp;
649   Записывает в rgbe[0] значение (unsigned char)(linear[0] * normalize)
650   Записывает в rgbe[1] значение (unsigned char)(linear[1] * normalize)
651   Записывает в rgbe[2] значение (unsigned char)(linear[2] * normalize)
652   Записывает в rgbe[3] значение (unsigned char)(exponent + 128)
```

<a id="sym-2080865"></a>

## stbiw__write_run_data

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 656 · function

```
void stbiw__write_run_data(stbi__write_context * s,int length,unsigned char databyte)
```

AST · строки 656–662

```
658 Объявляет — unsigned char lengthbyte = STBIW_UCHAR(length+128);
659 Вызывает STBIW_ASSERT(length+128 <= 255)
660 Вызывает s->func(s->context, &lengthbyte, 1)
661 Вызывает s->func(s->context, &databyte, 1)
```

<a id="sym-2080866"></a>

## stbiw__write_dump_data

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 664 · function

```
void stbiw__write_dump_data(stbi__write_context * s,int length,unsigned char * data)
```

AST · строки 664–670

```
666 Объявляет — unsigned char lengthbyte = STBIW_UCHAR(length);
667 Вызывает STBIW_ASSERT(length <= 128)
668 Вызывает s->func(s->context, &lengthbyte, 1)
669 Вызывает s->func(s->context, data, length)
```

<a id="sym-2080867"></a>

## stbiw__write_hdr_scanline

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 672 · function

```
void stbiw__write_hdr_scanline(stbi__write_context * s,int width,int ncomp,unsigned char * scratch,float * scanline)
```

AST · строки 672–759

```
674 Объявляет — unsigned char scanlineheader[4] = { 2, 2, 0, 0 };
675 Объявляет — unsigned char rgbe[4];
676 Объявляет — float linear[3];
677 Объявляет — int x;
679 Записывает в scanlineheader[2] значение (width&0xff00)>>8
680 Записывает в scanlineheader[3] значение (width&0x00ff)
683 Если (width < 8 || width >= 32768)
684   Цикл — for (x=0; x < width; x++)
685     Выбор ветви — switch (ncomp)
686       Ветка 4
687       Ветка 3
687         Записывает в linear[2] значение scanline[x*ncomp + 2]
688         Записывает в linear[1] значение scanline[x*ncomp + 1]
689         Записывает в linear[0] значение scanline[x*ncomp + 0]
690         Выходит из ближайшего цикла или switch — break;
691       Ветка default
692         Записывает в linear[0] значение linear[1] = linear[2] = scanline[x*ncomp + 0]
693         Выходит из ближайшего цикла или switch — break;
695     Вызывает stbiw__linear_to_rgbe(rgbe, linear)
696     Вызывает s->func(s->context, rgbe, 4)
698 Иначе
699   Объявляет — int c,r;
701   Цикл — for (x=0; x < width; x++)
702     Выбор ветви — switch(ncomp)
703       Ветка 4
704       Ветка 3
704         Записывает в linear[2] значение scanline[x*ncomp + 2]
705         Записывает в linear[1] значение scanline[x*ncomp + 1]
706         Записывает в linear[0] значение scanline[x*ncomp + 0]
707         Выходит из ближайшего цикла или switch — break;
708       Ветка default
709         Записывает в linear[0] значение linear[1] = linear[2] = scanline[x*ncomp + 0]
710         Выходит из ближайшего цикла или switch — break;
712     Вызывает stbiw__linear_to_rgbe(rgbe, linear)
713     Записывает в scratch[x + width*0] значение rgbe[0]
714     Записывает в scratch[x + width*1] значение rgbe[1]
715     Записывает в scratch[x + width*2] значение rgbe[2]
716     Записывает в scratch[x + width*3] значение rgbe[3]
719   Вызывает s->func(s->context, scanlineheader, 4)
722   Цикл — for (c=0; c < 4; c++)
723     Объявляет — unsigned char *comp = &scratch[width*c];
725     Записывает в x значение 0
726     Цикл с условием — while (x < width)
728       Записывает в r значение x
729       Цикл с условием — while (r+2 < width)
730         Если (comp[r] == comp[r+1] && comp[r] == comp[r+2])
731           Выходит из ближайшего цикла или switch — break;
732         Операция — ++r
734       Если (r+2 >= width)
735         Записывает в r значение width
737       Цикл с условием — while (x < r)
738         Объявляет — int len = r-x;
739         Если (len > 128)
739           Записывает в len значение 128
740         Вызывает stbiw__write_dump_data(s, len, &comp[x])
741         Обновляет x операцией += с len
744       Если (r+2 < width)
746         Цикл с условием — while (r < width && comp[r] == comp[x])
747           Операция — ++r
749         Цикл с условием — while (x < r)
750           Объявляет — int len = r-x;
751           Если (len > 127)
751             Записывает в len значение 127
752           Вызывает stbiw__write_run_data(s, len, comp[x])
753           Обновляет x операцией += с len
```

<a id="sym-2080868"></a>

## stbi_write_hdr_core

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 761 · function

```
int stbi_write_hdr_core(stbi__write_context * s,int x,int y,int comp,float * data)
```

AST · строки 761–785

```
763 Если (y <= 0 || x <= 0 || data == NULL)
764   Возвращает 0
765 Иначе
767   Объявляет — unsigned char *scratch = (unsigned char *) STBIW_MALLOC(x*4);
768   Объявляет — int i, len;
769   Объявляет — char buffer[128];
770   Объявляет — char header[] = "#?RADIANCE\n# Written by stb_image_write.h\nFORMAT=32-bit_rle_rgbe\n";
771   Вызывает s->func(s->context, header, sizeof(header)-1)
773   Ветка препроцессора — #ifdef __STDC_LIB_EXT1__
774     Записывает в len значение sprintf_s(buffer, sizeof(buffer), "EXPOSURE=          1.0000000000000\n\n-Y %d +X %d\n", y, x)
775     Ветка препроцессора — #else
776       Записывает в len значение sprintf(buffer, "EXPOSURE=          1.0000000000000\n\n-Y %d +X %d\n", y, x)
778   Вызывает s->func(s->context, buffer, len)
780   Цикл — for(i=0; i < y; i++)
781     Вызывает stbiw__write_hdr_scanline(s, x, comp, scratch, data + comp*x*(stbi__flip_vertically_on_write ? y-1-i : i))
782   Вызывает STBIW_FREE(scratch)
783   Возвращает 1
```

<a id="sym-2080869"></a>

## stbi_write_hdr_to_func

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 787 · function

```
STBIWDEF int stbi_write_hdr_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const float * data)
```

AST · строки 787–792

```
789 Объявляет — stbi__write_context s {};
790 Вызывает stbi__start_write_callbacks(&s, func, context)
791 Возвращает stbi_write_hdr_core(&s, x, y, comp, (float *) data)
```

<a id="sym-2080870"></a>

## stbi_write_hdr

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 794 · function

```
STBIWDEF int stbi_write_hdr(char const * filename,int x,int y,int comp,const float * data)
```

AST · строки 794–803

```
796 Объявляет — stbi__write_context s {};
797 Если (stbi__start_write_file(&s,filename))
798   Объявляет — int r = stbi_write_hdr_core(&s, x, y, comp, (float *) data);
799   Вызывает stbi__end_write_file(&s)
800   Возвращает r
801 Иначе
802   Возвращает 0
```

<a id="sym-2080871"></a>

## stbiw__sbgrowf

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 826 · function

```
void * stbiw__sbgrowf(void ** arr,int increment,int itemsize)
```

AST · строки 826–837

```
828 Объявляет — int m = *arr ? 2*stbiw__sbm(*arr)+increment : increment+1;
829 Объявляет — void *p = STBIW_REALLOC_SIZED(*arr ? stbiw__sbraw(*arr) : 0, *arr ? (stbiw__sbm(*arr)*itemsize + sizeof(int)*2) : 0, itemsize * m + sizeof(int)*2);
830 Вызывает STBIW_ASSERT(p)
831 Если (p)
832   Если (!*arr)
832     Записывает в ((int *) p)[1] значение 0
833   Записывает в *arr значение (void *) ((int *) p + 2)
834   Записывает в stbiw__sbm(*arr) значение m
836 Возвращает *arr
```

<a id="sym-2080872"></a>

## stbiw__zlib_flushf

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 839 · function

```
unsigned char * stbiw__zlib_flushf(unsigned char * data,unsigned int * bitbuffer,int * bitcount)
```

AST · строки 839–847

```
841 Цикл с условием — while (*bitcount >= 8)
842   Вызывает stbiw__sbpush(data, STBIW_UCHAR(*bitbuffer))
843   Обновляет *bitbuffer операцией >>= с 8
844   Обновляет *bitcount операцией -= с 8
846 Возвращает data
```

<a id="sym-2080873"></a>

## stbiw__zlib_bitrev

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 849 · function

```
int stbiw__zlib_bitrev(int code,int codebits)
```

AST · строки 849–857

```
851 Объявляет — int res=0;
852 Цикл с условием — while (codebits--)
853   Записывает в res значение (res << 1) | (code & 1)
854   Обновляет code операцией >>= с 1
856 Возвращает res
```

<a id="sym-2080874"></a>

## stbiw__zlib_countm

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 859 · function

```
unsigned int stbiw__zlib_countm(unsigned char * a,unsigned char * b,int limit)
```

AST · строки 859–865

```
861 Объявляет — int i;
862 Цикл — for (i=0; i < limit && i < 258; ++i)
863   Если (a[i] != b[i])
863     Выходит из ближайшего цикла или switch — break;
864 Возвращает i
```

<a id="sym-2080875"></a>

## stbiw__zhash

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 867 · function

```
unsigned int stbiw__zhash(unsigned char * data)
```

AST · строки 867–877

```
869 Объявляет — stbiw_uint32 hash = data[0] + (data[1] << 8) + (data[2] << 16);
870 Обновляет hash операцией ^= с hash << 3
871 Обновляет hash операцией += с hash >> 5
872 Обновляет hash операцией ^= с hash << 4
873 Обновляет hash операцией += с hash >> 17
874 Обновляет hash операцией ^= с hash << 25
875 Обновляет hash операцией += с hash >> 6
876 Возвращает hash
```

<a id="sym-2080876"></a>

## stbi_zlib_compress

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 895 · function

```
STBIWDEF unsigned char * stbi_zlib_compress(unsigned char * data,int data_len,int * out_len,int quality)
```

AST · строки 895–1022

```
897 Ветка препроцессора — #ifdef STBIW_ZLIB_COMPRESS
899   Возвращает STBIW_ZLIB_COMPRESS(data, data_len, out_len, quality)
900   Ветка препроцессора — #else // use builtin
901     Объявляет — static unsigned short lengthc[] = { 3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258, 259 };
902     Объявляет — static unsigned char lengtheb[]= { 0,0,0,0,0,0,0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0 };
903     Объявляет — static unsigned short distc[] = { 1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577, 32768 };
904     Объявляет — static unsigned char disteb[] = { 0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13 };
905     Объявляет — unsigned int bitbuf=0;
906     Объявляет — int i,j, bitcount=0;
907     Объявляет — unsigned char *out = NULL;
908     Объявляет — unsigned char ***hash_table = (unsigned char***) STBIW_MALLOC(stbiw__ZHASH * sizeof(unsigned char**));
909     Если (hash_table == NULL)
910       Возвращает NULL
911     Если (quality < 5)
911       Записывает в quality значение 5
913     Вызывает stbiw__sbpush(out, 0x78)
914     Вызывает stbiw__sbpush(out, 0x5e)
915     Вызывает stbiw__zlib_add(1,1)
916     Вызывает stbiw__zlib_add(1,2)
918     Цикл — for (i=0; i < stbiw__ZHASH; ++i)
919       Записывает в hash_table[i] значение NULL
921     Записывает в i значение 0
922     Цикл с условием — while (i < data_len-3)
924       Объявляет — int h = stbiw__zhash(data+i)&(stbiw__ZHASH-1), best=3;
925       Объявляет — unsigned char *bestloc = 0;
926       Объявляет — unsigned char **hlist = hash_table[h];
927       Объявляет — int n = stbiw__sbcount(hlist);
928       Цикл — for (j=0; j < n; ++j)
929         Если (hlist[j]-data > i-32768)
930           Объявляет — int d = stbiw__zlib_countm(hlist[j], data+i, data_len-i);
931           Если (d >= best)
931             Записывает в best значение d
931             Записывает в bestloc значение hlist[j]
935       Если (hash_table[h] && stbiw__sbn(hash_table[h]) == 2*quality)
936         Вызывает STBIW_MEMMOVE(hash_table[h], hash_table[h]+quality, sizeof(hash_table[h][0])*quality)
937         Записывает в stbiw__sbn(hash_table[h]) значение quality
939       Вызывает stbiw__sbpush(hash_table[h],data+i)
941       Если (bestloc)
943         Записывает в h значение stbiw__zhash(data+i+1)&(stbiw__ZHASH-1)
944         Записывает в hlist значение hash_table[h]
945         Записывает в n значение stbiw__sbcount(hlist)
946         Цикл — for (j=0; j < n; ++j)
947           Если (hlist[j]-data > i-32767)
948             Объявляет — int e = stbiw__zlib_countm(hlist[j], data+i+1, data_len-i-1);
949             Если (e > best)
950               Записывает в bestloc значение NULL
951               Выходит из ближайшего цикла или switch — break;
957       Если (bestloc)
958         Объявляет — int d = (int) (data+i - bestloc);
959         Вызывает STBIW_ASSERT(d <= 32767 && best <= 258)
960         Цикл — for (j=0; best > lengthc[j+1]-1; ++j)
960           Операция — ;
961         Вызывает stbiw__zlib_huff(j+257)
962         Если (lengtheb[j])
962           Вызывает stbiw__zlib_add(best - lengthc[j], lengtheb[j])
963         Цикл — for (j=0; d > distc[j+1]-1; ++j)
963           Операция — ;
964         Вызывает stbiw__zlib_add(stbiw__zlib_bitrev(j,5),5)
965         Если (disteb[j])
965           Вызывает stbiw__zlib_add(d - distc[j], disteb[j])
966         Обновляет i операцией += с best
967       Иначе
968         Вызывает stbiw__zlib_huffb(data[i])
969         Операция — ++i
973     Цикл — for (;i < data_len; ++i)
974       Вызывает stbiw__zlib_huffb(data[i])
975     Вызывает stbiw__zlib_huff(256)
977     Цикл с условием — while (bitcount)
978       Вызывает stbiw__zlib_add(0,1)
980     Цикл — for (i=0; i < stbiw__ZHASH; ++i)
981       Операция — (void) stbiw__sbfree(hash_table[i])
982     Вызывает STBIW_FREE(hash_table)
985     Если (stbiw__sbn(out) > data_len + 2 + ((data_len+32766)/32767)*5)
986       Записывает в stbiw__sbn(out) значение 2
987       Цикл — for (j = 0; j < data_len;)
988         Объявляет — int blocklen = data_len - j;
989         Если (blocklen > 32767)
989           Записывает в blocklen значение 32767
990         Вызывает stbiw__sbpush(out, data_len - j == blocklen)
991         Вызывает stbiw__sbpush(out, STBIW_UCHAR(blocklen))
992         Вызывает stbiw__sbpush(out, STBIW_UCHAR(blocklen >> 8))
993         Вызывает stbiw__sbpush(out, STBIW_UCHAR(~blocklen))
994         Вызывает stbiw__sbpush(out, STBIW_UCHAR(~blocklen >> 8))
995         Вызывает memcpy(out+stbiw__sbn(out), data+j, blocklen)
996         Обновляет stbiw__sbn(out) операцией += с blocklen
997         Обновляет j операцией += с blocklen
1003     Объявляет — unsigned int s1=1, s2=0;
1004     Объявляет — int blocklen = (int) (data_len % 5552);
1005     Записывает в j значение 0
1006     Цикл с условием — while (j < data_len)
1007       Цикл — for (i=0; i < blocklen; ++i)
1007         Обновляет s1 операцией += с data[j+i]
1007         Обновляет s2 операцией += с s1
1008       Обновляет s1 операцией %= с 65521
1008       Обновляет s2 операцией %= с 65521
1009       Обновляет j операцией += с blocklen
1010       Записывает в blocklen значение 5552
1012     Вызывает stbiw__sbpush(out, STBIW_UCHAR(s2 >> 8))
1013     Вызывает stbiw__sbpush(out, STBIW_UCHAR(s2))
1014     Вызывает stbiw__sbpush(out, STBIW_UCHAR(s1 >> 8))
1015     Вызывает stbiw__sbpush(out, STBIW_UCHAR(s1))
1017     Записывает в *out_len значение stbiw__sbn(out)
1019     Вызывает STBIW_MEMMOVE(stbiw__sbraw(out), out, *out_len)
1020     Возвращает (unsigned char *) stbiw__sbraw(out)
```

<a id="sym-2080877"></a>

## stbiw__crc32

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1024 · function

```
unsigned int stbiw__crc32(unsigned char * buffer,int len)
```

AST · строки 1024–1071

```
1026 Ветка препроцессора — #ifdef STBIW_CRC32
1027   Возвращает STBIW_CRC32(buffer, len)
1028   Ветка препроцессора — #else
1029     Объявляет — static unsigned int crc_table[256] = { 0x00000000, 0x77073096, 0xEE0E612C, 0x990951BA, 0x076DC419, 0x706AF48F, 0xE963A535, 0x9E6495A3, 0x0eDB8832, 0x79DCB8A4, 0xE0D5E91E, 0x97D2D988, 0x09B64C2B, 0x7EB17CBD, 0xE7B82D07, 0x90BF1D91, 0x1DB71064, 0x6AB020F2, 0xF3B97148, 0x84BE41DE, 0x1ADAD47D, 0x6DDDE4EB, 0xF4D4B551, 0x83D385C7, 0x136C9856, 0x646BA8C0, 0xFD62F97A, 0x8A65C9EC, 0x14015C4F, 0x63066CD9, 0xFA0F3D63, 0x8D080DF5, 0x3B6E20C8, 0x4C69105E, 0xD56041E4, 0xA2677172, 0x3C03E4D1, 0x4B04D447, 0xD20D85FD, 0xA50AB56B, 0x35B5A8FA, 0x42B2986C, 0xDBBBC9D6, 0xACBCF940, 0x32D86CE3, 0x45DF5C75, 0xDCD60DCF, 0xABD13D59, 0x26D930AC, 0x51DE003A, 0xC8D75180, 0xBFD06116, 0x21B4F4B5, 0x56B3C423, 0xCFBA9599, 0xB8BDA50F, 0x2802B89E, 0x5F058808, 0xC60CD9B2, 0xB10BE924, 0x2F6F7C87, 0x58684C11, 0xC1611DAB, 0xB6662D3D, 0x76DC4190, 0x01DB7106, 0x98D220BC, 0xEFD5102A, 0x71B18589, 0x06B6B51F, 0x9FBFE4A5, 0xE8B8D433, 0x7807C9A2, 0x0F00F934, 0x9609A88E, 0xE10E9818, 0x7F6A0DBB, 0x086D3D2D, 0x91646C97, 0xE6635C01, 0x6B6B51F4, 0x1C6C6162, 0x856530D8, 0xF262004E, 0x6C0695ED, 0x1B01A57B, 0x8208F4C1, 0xF50FC457, 0x65B0D9C6, 0x12B7E950, 0x8BBEB8EA, 0xFCB9887C, 0x62DD1DDF, 0x15DA2D49, 0x8CD37CF3, 0xFBD44C65, 0x4DB26158, 0x3AB551CE, 0xA3BC0074, 0xD4BB30E2, 0x4ADFA541, 0x3DD895D7, 0xA4D1C46D, 0xD3D6F4FB, 0x4369E96A, 0x346ED9FC, 0xAD678846, 0xDA60B8D0, 0x44042D73, 0x33031DE5, 0xAA0A4C5F, 0xDD0D7CC9, 0x5005713C, 0x270241AA, 0xBE0B1010, 0xC90C2086, 0x5768B525, 0x206F85B3, 0xB966D409, 0xCE61E49F, 0x5EDEF90E, 0x29D9C998, 0xB0D09822, 0xC7D7A8B4, 0x59B33D17, 0x2EB40D81, 0xB7BD5C3B, 0xC0BA6CAD, 0xEDB88320, 0x9ABFB3B6, 0x03B6E20C, 0x74B1D29A, 0xEAD54739, 0x9DD277AF, 0x04DB2615, 0x73DC1683, 0xE3630B12, 0x94643B84, 0x0D6D6A3E, 0x7A6A5AA8, 0xE40ECF0B, 0x9309FF9D, 0x0A00AE27, 0x7D079EB1, 0xF00F9344, 0x8708A3D2, 0x1E01F268, 0x6906C2FE, 0xF762575D, 0x806567CB, 0x196C3671, 0x6E6B06E7, 0xFED41B76, 0x89D32BE0, 0x10DA7A5A, 0x67DD4ACC, 0xF9B9DF6F, 0x8EBEEFF9, 0x17B7BE43, 0x60B08ED5, 0xD6D6A3E8, 0xA1D1937E, 0x38D8C2C4, 0x4FDFF252, 0xD1BB67F1, 0xA6BC5767, 0x3FB506DD, 0x48B2364B, 0xD80D2BDA, 0xAF0A1B4C, 0x36034AF6, 0x41047A60, 0xDF60EFC3, 0xA867DF55, 0x316E8EEF, 0x4669BE79, 0xCB61B38C, 0xBC66831A, 0x256FD2A0, 0x5268E236, 0xCC0C7795, 0xBB0B4703, 0x220216B9, 0x5505262F, 0xC5BA3BBE, 0xB2BD0B28, 0x2BB45A92, 0x5CB36A04, 0xC2D7FFA7, 0xB5D0CF31, 0x2CD99E8B, 0x5BDEAE1D, 0x9B64C2B0, 0xEC63F226, 0x756AA39C, 0x026D930A, 0x9C0906A9, 0xEB0E363F, 0x72076785, 0x05005713, 0x95BF4A82, 0xE2B87A14, 0x7BB12BAE, 0x0CB61B38, 0x92D28E9B, 0xE5D5BE0D, 0x7CDCEFB7, 0x0BDBDF21, 0x86D3D2D4, 0xF1D4E242, 0x68DDB3F8, 0x1FDA836E, 0x81BE16CD, 0xF6B9265B, 0x6FB077E1, 0x18B74777, 0x88085AE6, 0xFF0F6A70, 0x66063BCA, 0x11010B5C, 0x8F659EFF, 0xF862AE69, 0x616BFFD3, 0x166CCF45, 0xA00AE278, 0xD70DD2EE, 0x4E048354, 0x3903B3C2, 0xA7672661, 0xD06016F7, 0x4969474D, 0x3E6E77DB, 0xAED16A4A, 0xD9D65ADC, 0x40DF0B66, 0x37D83BF0, 0xA9BCAE53, 0xDEBB9EC5, 0x47B2CF7F, 0x30B5FFE9, 0xBDBDF21C, 0xCABAC28A, 0x53B39330, 0x24B4A3A6, 0xBAD03605, 0xCDD70693, 0x54DE5729, 0x23D967BF, 0xB3667A2E, 0xC4614AB8, 0x5D681B02, 0x2A6F2B94, 0xB40BBE37, 0xC30C8EA1, 0x5A05DF1B, 0x2D02EF8D };
1065     Объявляет — unsigned int crc = ~0u;
1066     Объявляет — int i;
1067     Цикл — for (i=0; i < len; ++i)
1068       Записывает в crc значение (crc >> 8) ^ crc_table[buffer[i] ^ (crc & 0xff)]
1069     Возвращает ~crc
```

<a id="sym-2080878"></a>

## stbiw__wpcrc

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1077 · function

```
void stbiw__wpcrc(unsigned char ** data,int len)
```

AST · строки 1077–1081

```
1079 Объявляет — unsigned int crc = stbiw__crc32(*data - len - 4, len+4);
1080 Вызывает stbiw__wp32(*data, crc)
```

<a id="sym-2080879"></a>

## stbiw__paeth

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1083 · function

```
unsigned char stbiw__paeth(int a,int b,int c)
```

AST · строки 1083–1089

```
1085 Объявляет — int p = a + b - c, pa = abs(p-a), pb = abs(p-b), pc = abs(p-c);
1086 Если (pa <= pb && pa <= pc)
1086   Возвращает STBIW_UCHAR(a)
1087 Если (pb <= pc)
1087   Возвращает STBIW_UCHAR(b)
1088 Возвращает STBIW_UCHAR(c)
```

<a id="sym-2080880"></a>

## stbiw__encode_png_line

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1092 · function

```
void stbiw__encode_png_line(unsigned char * pixels,int stride_bytes,int width,int height,int y,int n,int filter_type,signed char * line_buffer)
```

AST · строки 1092–1126

```
1094 Объявляет — static int mapping[] = { 0,1,2,3,4 };
1095 Объявляет — static int firstmap[] = { 0,1,0,5,6 };
1096 Объявляет — int *mymap = (y != 0) ? mapping : firstmap;
1097 Объявляет — int i;
1098 Объявляет — int type = mymap[filter_type];
1099 Объявляет — unsigned char *z = pixels + stride_bytes * (stbi__flip_vertically_on_write ? height-1-y : y);
1100 Объявляет — int signed_stride = stbi__flip_vertically_on_write ? -stride_bytes : stride_bytes;
1102 Если (type==0)
1103   Вызывает memcpy(line_buffer, z, width*n)
1104   Завершает вызов без значения
1108 Цикл — for (i = 0; i < n; ++i)
1109   Выбор ветви — switch (type)
1110     Ветка 1
1110       Записывает в line_buffer[i] значение z[i]
1110       Выходит из ближайшего цикла или switch — break;
1111     Ветка 2
1111       Записывает в line_buffer[i] значение z[i] - z[i-signed_stride]
1111       Выходит из ближайшего цикла или switch — break;
1112     Ветка 3
1112       Записывает в line_buffer[i] значение z[i] - (z[i-signed_stride]>>1)
1112       Выходит из ближайшего цикла или switch — break;
1113     Ветка 4
1113       Записывает в line_buffer[i] значение (signed char) (z[i] - stbiw__paeth(0,z[i-signed_stride],0))
1113       Выходит из ближайшего цикла или switch — break;
1114     Ветка 5
1114       Записывает в line_buffer[i] значение z[i]
1114       Выходит из ближайшего цикла или switch — break;
1115     Ветка 6
1115       Записывает в line_buffer[i] значение z[i]
1115       Выходит из ближайшего цикла или switch — break;
1118 Выбор ветви — switch (type)
1119   Ветка 1
1119     Цикл — for (i=n; i < width*n; ++i)
1119       Записывает в line_buffer[i] значение z[i] - z[i-n]
1119     Выходит из ближайшего цикла или switch — break;
1120   Ветка 2
1120     Цикл — for (i=n; i < width*n; ++i)
1120       Записывает в line_buffer[i] значение z[i] - z[i-signed_stride]
1120     Выходит из ближайшего цикла или switch — break;
1121   Ветка 3
1121     Цикл — for (i=n; i < width*n; ++i)
1121       Записывает в line_buffer[i] значение z[i] - ((z[i-n] + z[i-signed_stride])>>1)
1121     Выходит из ближайшего цикла или switch — break;
1122   Ветка 4
1122     Цикл — for (i=n; i < width*n; ++i)
1122       Записывает в line_buffer[i] значение z[i] - stbiw__paeth(z[i-n], z[i-signed_stride], z[i-signed_stride-n])
1122     Выходит из ближайшего цикла или switch — break;
1123   Ветка 5
1123     Цикл — for (i=n; i < width*n; ++i)
1123       Записывает в line_buffer[i] значение z[i] - (z[i-n]>>1)
1123     Выходит из ближайшего цикла или switch — break;
1124   Ветка 6
1124     Цикл — for (i=n; i < width*n; ++i)
1124       Записывает в line_buffer[i] значение z[i] - stbiw__paeth(z[i-n], 0,0)
1124     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2080881"></a>

## stbi_write_png_to_mem

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1128 · function

```
STBIWDEF unsigned char * stbi_write_png_to_mem(const unsigned char * pixels,int stride_bytes,int x,int y,int n,int * out_len)
```

AST · строки 1128–1212

```
1130 Объявляет — int force_filter = stbi_write_force_png_filter;
1131 Объявляет — int ctype[5] = { -1, 0, 4, 2, 6 };
1132 Объявляет — unsigned char sig[8] = { 137,80,78,71,13,10,26,10 };
1133 Объявляет — unsigned char *out,*o, *filt, *zlib;
1134 Объявляет — signed char *line_buffer;
1135 Объявляет — int j,zlen;
1137 Если (stride_bytes == 0)
1138   Записывает в stride_bytes значение x * n
1140 Если (force_filter >= 5)
1141   Записывает в force_filter значение -1
1144 Записывает в filt значение (unsigned char *) STBIW_MALLOC((x*n+1) * y)
1144 Если (!filt)
1144   Возвращает 0
1145 Записывает в line_buffer значение (signed char *) STBIW_MALLOC(x * n)
1145 Если (!line_buffer)
1145   Вызывает STBIW_FREE(filt)
1145   Возвращает 0
1146 Цикл — for (j=0; j < y; ++j)
1147   Объявляет — int filter_type;
1148   Если (force_filter > -1)
1149     Записывает в filter_type значение force_filter
1150     Вызывает stbiw__encode_png_line((unsigned char*)(pixels), stride_bytes, x, y, j, n, force_filter, line_buffer)
1151   Иначе
1152     Объявляет — int best_filter = 0, best_filter_val = 0x7fffffff, est, i;
1153     Цикл — for (filter_type = 0; filter_type < 5; filter_type++)
1154       Вызывает stbiw__encode_png_line((unsigned char*)(pixels), stride_bytes, x, y, j, n, filter_type, line_buffer)
1157       Записывает в est значение 0
1158       Цикл — for (i = 0; i < x*n; ++i)
1159         Обновляет est операцией += с abs((signed char) line_buffer[i])
1161       Если (est < best_filter_val)
1162         Записывает в best_filter_val значение est
1163         Записывает в best_filter значение filter_type
1166     Если (filter_type != best_filter)
1167       Вызывает stbiw__encode_png_line((unsigned char*)(pixels), stride_bytes, x, y, j, n, best_filter, line_buffer)
1168       Записывает в filter_type значение best_filter
1172   Записывает в filt[j*(x*n+1)] значение (unsigned char) filter_type
1173   Вызывает STBIW_MEMMOVE(filt+j*(x*n+1)+1, line_buffer, x*n)
1175 Вызывает STBIW_FREE(line_buffer)
1176 Записывает в zlib значение stbi_zlib_compress(filt, y*( x*n+1), &zlen, stbi_write_png_compression_level)
1177 Вызывает STBIW_FREE(filt)
1178 Если (!zlib)
1178   Возвращает 0
1181 Записывает в out значение (unsigned char *) STBIW_MALLOC(8 + 12+13 + 12+zlen + 12)
1182 Если (!out)
1182   Возвращает 0
1183 Записывает в *out_len значение 8 + 12+13 + 12+zlen + 12
1185 Записывает в o значение out
1186 Вызывает STBIW_MEMMOVE(o,sig,8)
1186 Обновляет o операцией += с 8
1187 Вызывает stbiw__wp32(o, 13)
1188 Вызывает stbiw__wptag(o, "IHDR")
1189 Вызывает stbiw__wp32(o, x)
1190 Вызывает stbiw__wp32(o, y)
1191 Записывает в *o++ значение 8
1192 Записывает в *o++ значение STBIW_UCHAR(ctype[n])
1193 Записывает в *o++ значение 0
1194 Записывает в *o++ значение 0
1195 Записывает в *o++ значение 0
1196 Вызывает stbiw__wpcrc(&o,13)
1198 Вызывает stbiw__wp32(o, zlen)
1199 Вызывает stbiw__wptag(o, "IDAT")
1200 Вызывает STBIW_MEMMOVE(o, zlib, zlen)
1201 Обновляет o операцией += с zlen
1202 Вызывает STBIW_FREE(zlib)
1203 Вызывает stbiw__wpcrc(&o, zlen)
1205 Вызывает stbiw__wp32(o,0)
1206 Вызывает stbiw__wptag(o, "IEND")
1207 Вызывает stbiw__wpcrc(&o,0)
1209 Вызывает STBIW_ASSERT(o == out + *out_len)
1211 Возвращает out
```

<a id="sym-2080882"></a>

## stbi_write_png

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1215 · function

```
STBIWDEF int stbi_write_png(char const * filename,int x,int y,int comp,const void * data,int stride_bytes)
```

AST · строки 1215–1228

```
1217 Объявляет — FILE *f;
1218 Объявляет — int len;
1219 Объявляет — unsigned char *png = stbi_write_png_to_mem((const unsigned char *) data, stride_bytes, x, y, comp, &len);
1220 Если (png == NULL)
1220   Возвращает 0
1222 Записывает в f значение stbiw__fopen(filename, "wb")
1223 Если (!f)
1223   Вызывает STBIW_FREE(png)
1223   Возвращает 0
1224 Вызывает fwrite(png, 1, len, f)
1225 Вызывает fclose(f)
1226 Вызывает STBIW_FREE(png)
1227 Возвращает 1
```

<a id="sym-2080883"></a>

## stbi_write_png_to_func

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1231 · function

```
STBIWDEF int stbi_write_png_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const void * data,int stride_bytes)
```

AST · строки 1231–1239

```
1233 Объявляет — int len;
1234 Объявляет — unsigned char *png = stbi_write_png_to_mem((const unsigned char *) data, stride_bytes, x, y, comp, &len);
1235 Если (png == NULL)
1235   Возвращает 0
1236 Вызывает func(context, png, len)
1237 Вызывает STBIW_FREE(png)
1238 Возвращает 1
```

<a id="sym-2080884"></a>

## stbiw__jpg_writeBits

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1253 · function

```
void stbiw__jpg_writeBits(stbi__write_context * s,int * bitBufP,int * bitCntP,const unsigned short * bs)
```

AST · строки 1253–1268

```
1254 Объявляет — int bitBuf = *bitBufP, bitCnt = *bitCntP;
1255 Обновляет bitCnt операцией += с bs[1]
1256 Обновляет bitBuf операцией |= с bs[0] << (24 - bitCnt)
1257 Цикл с условием — while(bitCnt >= 8)
1258   Объявляет — unsigned char c = (bitBuf >> 16) & 255;
1259   Вызывает stbiw__putc(s, c)
1260   Если (c == 255)
1261     Вызывает stbiw__putc(s, 0)
1263   Обновляет bitBuf операцией <<= с 8
1264   Обновляет bitCnt операцией -= с 8
1266 Записывает в *bitBufP значение bitBuf
1267 Записывает в *bitCntP значение bitCnt
```

<a id="sym-2080885"></a>

## stbiw__jpg_DCT

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1270 · function

```
void stbiw__jpg_DCT(float * d0p,float * d1p,float * d2p,float * d3p,float * d4p,float * d5p,float * d6p,float * d7p)
```

AST · строки 1270–1316

```
1271 Объявляет — float d0 = *d0p, d1 = *d1p, d2 = *d2p, d3 = *d3p, d4 = *d4p, d5 = *d5p, d6 = *d6p, d7 = *d7p;
1272 Объявляет — float z1, z2, z3, z4, z5, z11, z13;
1274 Объявляет — float tmp0 = d0 + d7;
1275 Объявляет — float tmp7 = d0 - d7;
1276 Объявляет — float tmp1 = d1 + d6;
1277 Объявляет — float tmp6 = d1 - d6;
1278 Объявляет — float tmp2 = d2 + d5;
1279 Объявляет — float tmp5 = d2 - d5;
1280 Объявляет — float tmp3 = d3 + d4;
1281 Объявляет — float tmp4 = d3 - d4;
1284 Объявляет — float tmp10 = tmp0 + tmp3;
1285 Объявляет — float tmp13 = tmp0 - tmp3;
1286 Объявляет — float tmp11 = tmp1 + tmp2;
1287 Объявляет — float tmp12 = tmp1 - tmp2;
1289 Записывает в d0 значение tmp10 + tmp11
1290 Записывает в d4 значение tmp10 - tmp11
1292 Записывает в z1 значение (tmp12 + tmp13) * 0.707106781f
1293 Записывает в d2 значение tmp13 + z1
1294 Записывает в d6 значение tmp13 - z1
1297 Записывает в tmp10 значение tmp4 + tmp5
1298 Записывает в tmp11 значение tmp5 + tmp6
1299 Записывает в tmp12 значение tmp6 + tmp7
1302 Записывает в z5 значение (tmp10 - tmp12) * 0.382683433f
1303 Записывает в z2 значение tmp10 * 0.541196100f + z5
1304 Записывает в z4 значение tmp12 * 1.306562965f + z5
1305 Записывает в z3 значение tmp11 * 0.707106781f
1307 Записывает в z11 значение tmp7 + z3
1308 Записывает в z13 значение tmp7 - z3
1310 Записывает в *d5p значение z13 + z2
1311 Записывает в *d3p значение z13 - z2
1312 Записывает в *d1p значение z11 + z4
1313 Записывает в *d7p значение z11 - z4
1315 Записывает в *d0p значение d0
1315 Записывает в *d2p значение d2
1315 Записывает в *d4p значение d4
1315 Записывает в *d6p значение d6
```

<a id="sym-2080886"></a>

## stbiw__jpg_calcBits

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1318 · function

```
void stbiw__jpg_calcBits(int val,unsigned short bits[2])
```

AST · строки 1318–1326

```
1319 Объявляет — int tmp1 = val < 0 ? -val : val;
1320 Записывает в val значение val < 0 ? val-1 : val
1321 Записывает в bits[1] значение 1
1322 Цикл с условием — while(tmp1 >>= 1)
1323   Операция — ++bits[1]
1325 Записывает в bits[0] значение val & ((1<<bits[1])-1)
```

<a id="sym-2080887"></a>

## stbiw__jpg_processDU

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1328 · function

```
int stbiw__jpg_processDU(stbi__write_context * s,int * bitBuf,int * bitCnt,float * CDU,int du_stride,float * fdtbl,int DC,const unsigned short HTDC[256][2],const unsigned short HTAC[256][2])
```

AST · строки 1328–1396

```
1329 Объявляет — const unsigned short EOB[2] = { HTAC[0x00][0], HTAC[0x00][1] };
1330 Объявляет — const unsigned short M16zeroes[2] = { HTAC[0xF0][0], HTAC[0xF0][1] };
1331 Объявляет — int dataOff, i, j, n, diff, end0pos, x, y;
1332 Объявляет — int DU[64];
1335 Цикл — for(dataOff=0, n=du_stride*8; dataOff<n; dataOff+=du_stride)
1336   Вызывает stbiw__jpg_DCT(&CDU[dataOff], &CDU[dataOff+1], &CDU[dataOff+2], &CDU[dataOff+3], &CDU[dataOff+4], &CDU[dataOff+5], &CDU[dataOff+6], &CDU[dataOff+7])
1339 Цикл — for(dataOff=0; dataOff<8; ++dataOff)
1340   Вызывает stbiw__jpg_DCT(&CDU[dataOff], &CDU[dataOff+du_stride], &CDU[dataOff+du_stride*2], &CDU[dataOff+du_stride*3], &CDU[dataOff+du_stride*4], &CDU[dataOff+du_stride*5], &CDU[dataOff+du_stride*6], &CDU[dataOff+du_stride*7])
1344 Цикл — for(y = 0, j=0; y < 8; ++y)
1345   Цикл — for(x = 0; x < 8; ++x,++j)
1346     Объявляет — float v;
1347     Записывает в i значение y*du_stride+x
1348     Записывает в v значение CDU[i]*fdtbl[j]
1351     Записывает в DU[stbiw__jpg_ZigZag[j]] значение (int)(v < 0 ? v - 0.5f : v + 0.5f)
1356 Записывает в diff значение DU[0] - DC
1357 Если (diff == 0)
1358   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, HTDC[0])
1359 Иначе
1360   Объявляет — unsigned short bits[2];
1361   Вызывает stbiw__jpg_calcBits(diff, bits)
1362   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, HTDC[bits[1]])
1363   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, bits)
1366 Записывает в end0pos значение 63
1367 Цикл — for(; (end0pos>0)&&(DU[end0pos]==0); --end0pos)
1370 Если (end0pos == 0)
1371   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, EOB)
1372   Возвращает DU[0]
1374 Цикл — for(i = 1; i <= end0pos; ++i)
1375   Объявляет — int startpos = i;
1376   Объявляет — int nrzeroes;
1377   Объявляет — unsigned short bits[2];
1378   Цикл — for (; DU[i]==0 && i<=end0pos; ++i)
1380   Записывает в nrzeroes значение i-startpos
1381   Если ( nrzeroes >= 16 )
1382     Объявляет — int lng = nrzeroes>>4;
1383     Объявляет — int nrmarker;
1384     Цикл — for (nrmarker=1; nrmarker <= lng; ++nrmarker)
1385       Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, M16zeroes)
1386     Обновляет nrzeroes операцией &= с 15
1388   Вызывает stbiw__jpg_calcBits(DU[i], bits)
1389   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, HTAC[(nrzeroes<<4)+bits[1]])
1390   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, bits)
1392 Если (end0pos != 63)
1393   Вызывает stbiw__jpg_writeBits(s, bitBuf, bitCnt, EOB)
1395 Возвращает DU[0]
```

<a id="sym-2080888"></a>

## stbi_write_jpg_core

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1398 · function

```
int stbi_write_jpg_core(stbi__write_context * s,int width,int height,int comp,const void * data,int quality)
```

AST · строки 1398–1605

```
1400 Объявляет — static const unsigned char std_dc_luminance_nrcodes[] = {0,0,1,5,1,1,1,1,1,1,0,0,0,0,0,0,0};
1401 Объявляет — static const unsigned char std_dc_luminance_values[] = {0,1,2,3,4,5,6,7,8,9,10,11};
1402 Объявляет — static const unsigned char std_ac_luminance_nrcodes[] = {0,0,2,1,3,3,2,4,3,5,5,4,4,0,0,1,0x7d};
1403 Объявляет — static const unsigned char std_ac_luminance_values[] = { 0x01,0x02,0x03,0x00,0x04,0x11,0x05,0x12,0x21,0x31,0x41,0x06,0x13,0x51,0x61,0x07,0x22,0x71,0x14,0x32,0x81,0x91,0xa1,0x08, 0x23,0x42,0xb1,0xc1,0x15,0x52,0xd1,0xf0,0x24,0x33,0x62,0x72,0x82,0x09,0x0a,0x16,0x17,0x18,0x19,0x1a,0x25,0x26,0x27,0x28, 0x29,0x2a,0x34,0x35,0x36,0x37,0x38,0x39,0x3a,0x43,0x44,0x45,0x46,0x47,0x48,0x49,0x4a,0x53,0x54,0x55,0x56,0x57,0x58,0x59, 0x5a,0x63,0x64,0x65,0x66,0x67,0x68,0x69,0x6a,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7a,0x83,0x84,0x85,0x86,0x87,0x88,0x89, 0x8a,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9a,0xa2,0xa3,0xa4,0xa5,0xa6,0xa7,0xa8,0xa9,0xaa,0xb2,0xb3,0xb4,0xb5,0xb6, 0xb7,0xb8,0xb9,0xba,0xc2,0xc3,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xd2,0xd3,0xd4,0xd5,0xd6,0xd7,0xd8,0xd9,0xda,0xe1,0xe2, 0xe3,0xe4,0xe5,0xe6,0xe7,0xe8,0xe9,0xea,0xf1,0xf2,0xf3,0xf4,0xf5,0xf6,0xf7,0xf8,0xf9,0xfa };
1412 Объявляет — static const unsigned char std_dc_chrominance_nrcodes[] = {0,0,3,1,1,1,1,1,1,1,1,1,0,0,0,0,0};
1413 Объявляет — static const unsigned char std_dc_chrominance_values[] = {0,1,2,3,4,5,6,7,8,9,10,11};
1414 Объявляет — static const unsigned char std_ac_chrominance_nrcodes[] = {0,0,2,1,2,4,4,3,4,7,5,4,4,0,1,2,0x77};
1415 Объявляет — static const unsigned char std_ac_chrominance_values[] = { 0x00,0x01,0x02,0x03,0x11,0x04,0x05,0x21,0x31,0x06,0x12,0x41,0x51,0x07,0x61,0x71,0x13,0x22,0x32,0x81,0x08,0x14,0x42,0x91, 0xa1,0xb1,0xc1,0x09,0x23,0x33,0x52,0xf0,0x15,0x62,0x72,0xd1,0x0a,0x16,0x24,0x34,0xe1,0x25,0xf1,0x17,0x18,0x19,0x1a,0x26, 0x27,0x28,0x29,0x2a,0x35,0x36,0x37,0x38,0x39,0x3a,0x43,0x44,0x45,0x46,0x47,0x48,0x49,0x4a,0x53,0x54,0x55,0x56,0x57,0x58, 0x59,0x5a,0x63,0x64,0x65,0x66,0x67,0x68,0x69,0x6a,0x73,0x74,0x75,0x76,0x77,0x78,0x79,0x7a,0x82,0x83,0x84,0x85,0x86,0x87, 0x88,0x89,0x8a,0x92,0x93,0x94,0x95,0x96,0x97,0x98,0x99,0x9a,0xa2,0xa3,0xa4,0xa5,0xa6,0xa7,0xa8,0xa9,0xaa,0xb2,0xb3,0xb4, 0xb5,0xb6,0xb7,0xb8,0xb9,0xba,0xc2,0xc3,0xc4,0xc5,0xc6,0xc7,0xc8,0xc9,0xca,0xd2,0xd3,0xd4,0xd5,0xd6,0xd7,0xd8,0xd9,0xda, 0xe2,0xe3,0xe4,0xe5,0xe6,0xe7,0xe8,0xe9,0xea,0xf2,0xf3,0xf4,0xf5,0xf6,0xf7,0xf8,0xf9,0xfa };
1425 Объявляет — static const unsigned short YDC_HT[256][2] = { {0,2},{2,3},{3,3},{4,3},{5,3},{6,3},{14,4},{30,5},{62,6},{126,7},{254,8},{510,9}};
1426 Объявляет — static const unsigned short UVDC_HT[256][2] = { {0,2},{1,2},{2,2},{6,3},{14,4},{30,5},{62,6},{126,7},{254,8},{510,9},{1022,10},{2046,11}};
1427 Объявляет — static const unsigned short YAC_HT[256][2] = { {10,4},{0,2},{1,2},{4,3},{11,4},{26,5},{120,7},{248,8},{1014,10},{65410,16},{65411,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {12,4},{27,5},{121,7},{502,9},{2038,11},{65412,16},{65413,16},{65414,16},{65415,16},{65416,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {28,5},{249,8},{1015,10},{4084,12},{65417,16},{65418,16},{65419,16},{65420,16},{65421,16},{65422,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {58,6},{503,9},{4085,12},{65423,16},{65424,16},{65425,16},{65426,16},{65427,16},{65428,16},{65429,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {59,6},{1016,10},{65430,16},{65431,16},{65432,16},{65433,16},{65434,16},{65435,16},{65436,16},{65437,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {122,7},{2039,11},{65438,16},{65439,16},{65440,16},{65441,16},{65442,16},{65443,16},{65444,16},{65445,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {123,7},{4086,12},{65446,16},{65447,16},{65448,16},{65449,16},{65450,16},{65451,16},{65452,16},{65453,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {250,8},{4087,12},{65454,16},{65455,16},{65456,16},{65457,16},{65458,16},{65459,16},{65460,16},{65461,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {504,9},{32704,15},{65462,16},{65463,16},{65464,16},{65465,16},{65466,16},{65467,16},{65468,16},{65469,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {505,9},{65470,16},{65471,16},{65472,16},{65473,16},{65474,16},{65475,16},{65476,16},{65477,16},{65478,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {506,9},{65479,16},{65480,16},{65481,16},{65482,16},{65483,16},{65484,16},{65485,16},{65486,16},{65487,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {1017,10},{65488,16},{65489,16},{65490,16},{65491,16},{65492,16},{65493,16},{65494,16},{65495,16},{65496,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {1018,10},{65497,16},{65498,16},{65499,16},{65500,16},{65501,16},{65502,16},{65503,16},{65504,16},{65505,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {2040,11},{65506,16},{65507,16},{65508,16},{65509,16},{65510,16},{65511,16},{65512,16},{65513,16},{65514,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {65515,16},{65516,16},{65517,16},{65518,16},{65519,16},{65520,16},{65521,16},{65522,16},{65523,16},{65524,16},{0,0},{0,0},{0,0},{0,0},{0,0}, {2041,11},{65525,16},{65526,16},{65527,16},{65528,16},{65529,16},{65530,16},{65531,16},{65532,16},{65533,16},{65534,16},{0,0},{0,0},{0,0},{0,0},{0,0} };
1445 Объявляет — static const unsigned short UVAC_HT[256][2] = { {0,2},{1,2},{4,3},{10,4},{24,5},{25,5},{56,6},{120,7},{500,9},{1014,10},{4084,12},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {11,4},{57,6},{246,8},{501,9},{2038,11},{4085,12},{65416,16},{65417,16},{65418,16},{65419,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {26,5},{247,8},{1015,10},{4086,12},{32706,15},{65420,16},{65421,16},{65422,16},{65423,16},{65424,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {27,5},{248,8},{1016,10},{4087,12},{65425,16},{65426,16},{65427,16},{65428,16},{65429,16},{65430,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {58,6},{502,9},{65431,16},{65432,16},{65433,16},{65434,16},{65435,16},{65436,16},{65437,16},{65438,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {59,6},{1017,10},{65439,16},{65440,16},{65441,16},{65442,16},{65443,16},{65444,16},{65445,16},{65446,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {121,7},{2039,11},{65447,16},{65448,16},{65449,16},{65450,16},{65451,16},{65452,16},{65453,16},{65454,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {122,7},{2040,11},{65455,16},{65456,16},{65457,16},{65458,16},{65459,16},{65460,16},{65461,16},{65462,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {249,8},{65463,16},{65464,16},{65465,16},{65466,16},{65467,16},{65468,16},{65469,16},{65470,16},{65471,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {503,9},{65472,16},{65473,16},{65474,16},{65475,16},{65476,16},{65477,16},{65478,16},{65479,16},{65480,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {504,9},{65481,16},{65482,16},{65483,16},{65484,16},{65485,16},{65486,16},{65487,16},{65488,16},{65489,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {505,9},{65490,16},{65491,16},{65492,16},{65493,16},{65494,16},{65495,16},{65496,16},{65497,16},{65498,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {506,9},{65499,16},{65500,16},{65501,16},{65502,16},{65503,16},{65504,16},{65505,16},{65506,16},{65507,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {2041,11},{65508,16},{65509,16},{65510,16},{65511,16},{65512,16},{65513,16},{65514,16},{65515,16},{65516,16},{0,0},{0,0},{0,0},{0,0},{0,0},{0,0}, {16352,14},{65517,16},{65518,16},{65519,16},{65520,16},{65521,16},{65522,16},{65523,16},{65524,16},{65525,16},{0,0},{0,0},{0,0},{0,0},{0,0}, {1018,10},{32707,15},{65526,16},{65527,16},{65528,16},{65529,16},{65530,16},{65531,16},{65532,16},{65533,16},{65534,16},{0,0},{0,0},{0,0},{0,0},{0,0} };
1463 Объявляет — static const int YQT[] = {16,11,10,16,24,40,51,61,12,12,14,19,26,58,60,55,14,13,16,24,40,57,69,56,14,17,22,29,51,87,80,62,18,22, 37,56,68,109,103,77,24,35,55,64,81,104,113,92,49,64,78,87,103,121,120,101,72,92,95,98,112,100,103,99};
1465 Объявляет — static const int UVQT[] = {17,18,24,47,99,99,99,99,18,21,26,66,99,99,99,99,24,26,56,99,99,99,99,99,47,66,99,99,99,99,99,99, 99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99,99};
1467 Объявляет — static const float aasf[] = { 1.0f * 2.828427125f, 1.387039845f * 2.828427125f, 1.306562965f * 2.828427125f, 1.175875602f * 2.828427125f, 1.0f * 2.828427125f, 0.785694958f * 2.828427125f, 0.541196100f * 2.828427125f, 0.275899379f * 2.828427125f };
1470 Объявляет — int row, col, i, k, subsample;
1471 Объявляет — float fdtbl_Y[64], fdtbl_UV[64];
1472 Объявляет — unsigned char YTable[64], UVTable[64];
1474 Если (!data || !width || !height || comp > 4 || comp < 1)
1475   Возвращает 0
1478 Записывает в quality значение quality ? quality : 90
1479 Записывает в subsample значение quality <= 90 ? 1 : 0
1480 Записывает в quality значение quality < 1 ? 1 : quality > 100 ? 100 : quality
1481 Записывает в quality значение quality < 50 ? 5000 / quality : 200 - quality * 2
1483 Цикл — for(i = 0; i < 64; ++i)
1484   Объявляет — int uvti, yti = (YQT[i]*quality+50)/100;
1485   Записывает в YTable[stbiw__jpg_ZigZag[i]] значение (unsigned char) (yti < 1 ? 1 : yti > 255 ? 255 : yti)
1486   Записывает в uvti значение (UVQT[i]*quality+50)/100
1487   Записывает в UVTable[stbiw__jpg_ZigZag[i]] значение (unsigned char) (uvti < 1 ? 1 : uvti > 255 ? 255 : uvti)
1490 Цикл — for(row = 0, k = 0; row < 8; ++row)
1491   Цикл — for(col = 0; col < 8; ++col, ++k)
1492     Записывает в fdtbl_Y[k] значение 1 / (YTable [stbiw__jpg_ZigZag[k]] * aasf[row] * aasf[col])
1493     Записывает в fdtbl_UV[k] значение 1 / (UVTable[stbiw__jpg_ZigZag[k]] * aasf[row] * aasf[col])
1499 Объявляет — static const unsigned char head0[] = { 0xFF,0xD8,0xFF,0xE0,0,0x10,'J','F','I','F',0,1,1,0,0,1,0,1,0,0,0xFF,0xDB,0,0x84,0 };
1500 Объявляет — static const unsigned char head2[] = { 0xFF,0xDA,0,0xC,3,1,0,2,0x11,3,0x11,0,0x3F,0 };
1501 Объявляет — const unsigned char head1[] = { 0xFF,0xC0,0,0x11,8,(unsigned char)(height>>8),STBIW_UCHAR(height),(unsigned char)(width>>8),STBIW_UCHAR(width), 3,1,(unsigned char)(subsample?0x22:0x11),0,2,0x11,1,3,0x11,1,0xFF,0xC4,0x01,0xA2,0 };
1503 Вызывает s->func(s->context, (void*)head0, sizeof(head0))
1504 Вызывает s->func(s->context, (void*)YTable, sizeof(YTable))
1505 Вызывает stbiw__putc(s, 1)
1506 Вызывает s->func(s->context, UVTable, sizeof(UVTable))
1507 Вызывает s->func(s->context, (void*)head1, sizeof(head1))
1508 Вызывает s->func(s->context, (void*)(std_dc_luminance_nrcodes+1), sizeof(std_dc_luminance_nrcodes)-1)
1509 Вызывает s->func(s->context, (void*)std_dc_luminance_values, sizeof(std_dc_luminance_values))
1510 Вызывает stbiw__putc(s, 0x10)
1511 Вызывает s->func(s->context, (void*)(std_ac_luminance_nrcodes+1), sizeof(std_ac_luminance_nrcodes)-1)
1512 Вызывает s->func(s->context, (void*)std_ac_luminance_values, sizeof(std_ac_luminance_values))
1513 Вызывает stbiw__putc(s, 1)
1514 Вызывает s->func(s->context, (void*)(std_dc_chrominance_nrcodes+1), sizeof(std_dc_chrominance_nrcodes)-1)
1515 Вызывает s->func(s->context, (void*)std_dc_chrominance_values, sizeof(std_dc_chrominance_values))
1516 Вызывает stbiw__putc(s, 0x11)
1517 Вызывает s->func(s->context, (void*)(std_ac_chrominance_nrcodes+1), sizeof(std_ac_chrominance_nrcodes)-1)
1518 Вызывает s->func(s->context, (void*)std_ac_chrominance_values, sizeof(std_ac_chrominance_values))
1519 Вызывает s->func(s->context, (void*)head2, sizeof(head2))
1524 Объявляет — static const unsigned short fillBits[] = {0x7F, 7};
1525 Объявляет — int DCY=0, DCU=0, DCV=0;
1526 Объявляет — int bitBuf=0, bitCnt=0;
1528 Объявляет — int ofsG = comp > 2 ? 1 : 0, ofsB = comp > 2 ? 2 : 0;
1529 Объявляет — const unsigned char *dataR = (const unsigned char *)data;
1530 Объявляет — const unsigned char *dataG = dataR + ofsG;
1531 Объявляет — const unsigned char *dataB = dataR + ofsB;
1532 Объявляет — int x, y, pos;
1533 Если (subsample)
1534   Цикл — for(y = 0; y < height; y += 16)
1535     Цикл — for(x = 0; x < width; x += 16)
1536       Объявляет — float Y[256], U[256], V[256];
1537       Цикл — for(row = y, pos = 0; row < y+16; ++row)
1539         Объявляет — int clamped_row = (row < height) ? row : height - 1;
1540         Объявляет — int base_p = (stbi__flip_vertically_on_write ? (height-1-clamped_row) : clamped_row)*width*comp;
1541         Цикл — for(col = x; col < x+16; ++col, ++pos)
1543           Объявляет — int p = base_p + ((col < width) ? col : (width-1))*comp;
1544           Объявляет — float r = dataR[p], g = dataG[p], b = dataB[p];
1545           Записывает в Y[pos] значение +0.29900f*r + 0.58700f*g + 0.11400f*b - 128
1546           Записывает в U[pos] значение -0.16874f*r - 0.33126f*g + 0.50000f*b
1547           Записывает в V[pos] значение +0.50000f*r - 0.41869f*g - 0.08131f*b
1550       Записывает в DCY значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, Y+0, 16, fdtbl_Y, DCY, YDC_HT, YAC_HT)
1551       Записывает в DCY значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, Y+8, 16, fdtbl_Y, DCY, YDC_HT, YAC_HT)
1552       Записывает в DCY значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, Y+128, 16, fdtbl_Y, DCY, YDC_HT, YAC_HT)
1553       Записывает в DCY значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, Y+136, 16, fdtbl_Y, DCY, YDC_HT, YAC_HT)
1557       Объявляет — float subU[64], subV[64];
1558       Объявляет — int yy, xx;
1559       Цикл — for(yy = 0, pos = 0; yy < 8; ++yy)
1560         Цикл — for(xx = 0; xx < 8; ++xx, ++pos)
1561           Объявляет — int j = yy*32+xx*2;
1562           Записывает в subU[pos] значение (U[j+0] + U[j+1] + U[j+16] + U[j+17]) * 0.25f
1563           Записывает в subV[pos] значение (V[j+0] + V[j+1] + V[j+16] + V[j+17]) * 0.25f
1566       Записывает в DCU значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, subU, 8, fdtbl_UV, DCU, UVDC_HT, UVAC_HT)
1567       Записывает в DCV значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, subV, 8, fdtbl_UV, DCV, UVDC_HT, UVAC_HT)
1571 Иначе
1572   Цикл — for(y = 0; y < height; y += 8)
1573     Цикл — for(x = 0; x < width; x += 8)
1574       Объявляет — float Y[64], U[64], V[64];
1575       Цикл — for(row = y, pos = 0; row < y+8; ++row)
1577         Объявляет — int clamped_row = (row < height) ? row : height - 1;
1578         Объявляет — int base_p = (stbi__flip_vertically_on_write ? (height-1-clamped_row) : clamped_row)*width*comp;
1579         Цикл — for(col = x; col < x+8; ++col, ++pos)
1581           Объявляет — int p = base_p + ((col < width) ? col : (width-1))*comp;
1582           Объявляет — float r = dataR[p], g = dataG[p], b = dataB[p];
1583           Записывает в Y[pos] значение +0.29900f*r + 0.58700f*g + 0.11400f*b - 128
1584           Записывает в U[pos] значение -0.16874f*r - 0.33126f*g + 0.50000f*b
1585           Записывает в V[pos] значение +0.50000f*r - 0.41869f*g - 0.08131f*b
1589       Записывает в DCY значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, Y, 8, fdtbl_Y, DCY, YDC_HT, YAC_HT)
1590       Записывает в DCU значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, U, 8, fdtbl_UV, DCU, UVDC_HT, UVAC_HT)
1591       Записывает в DCV значение stbiw__jpg_processDU(s, &bitBuf, &bitCnt, V, 8, fdtbl_UV, DCV, UVDC_HT, UVAC_HT)
1597 Вызывает stbiw__jpg_writeBits(s, &bitBuf, &bitCnt, fillBits)
1601 Вызывает stbiw__putc(s, 0xFF)
1602 Вызывает stbiw__putc(s, 0xD9)
1604 Возвращает 1
```

<a id="sym-2080889"></a>

## stbi_write_jpg_to_func

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1607 · function

```
STBIWDEF int stbi_write_jpg_to_func(stbi_write_func * func,void * context,int x,int y,int comp,const void * data,int quality)
```

AST · строки 1607–1612

```
1609 Объявляет — stbi__write_context s {};
1610 Вызывает stbi__start_write_callbacks(&s, func, context)
1611 Возвращает stbi_write_jpg_core(&s, x, y, comp, (void *) data, quality)
```

<a id="sym-2080890"></a>

## stbi_write_jpg

Source/ThirdParty/astcenc/4.2.0/Source/stb_image_write.h, строка 1616 · function

```
STBIWDEF int stbi_write_jpg(char const * filename,int x,int y,int comp,const void * data,int quality)
```

AST · строки 1616–1625

```
1618 Объявляет — stbi__write_context s {};
1619 Если (stbi__start_write_file(&s,filename))
1620   Объявляет — int r = stbi_write_jpg_core(&s, x, y, comp, data, quality);
1621   Вызывает stbi__end_write_file(&s)
1622   Возвращает r
1623 Иначе
1624   Возвращает 0
```

<a id="sym-2080891"></a>

## LoadEXR

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 287 · prototype

```
int LoadEXR(float ** out_rgba,int * width,int * height,const char * filename,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081178)

Комментарий исходника

```
@deprecated { For backward compatibility. Not recommended to use. }
Loads single-frame OpenEXR image. Assume EXR image contains A(single channel
alpha) or RGB(A) channels.
Application must free image data as returned by `out_rgba`
Result image format is: float x RGBA x width x hight
Returns negative value and may set error string in `err` when there's an
error
```

<a id="sym-2080892"></a>

## LoadEXRWithLayer

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 297 · prototype

```
int LoadEXRWithLayer(float ** out_rgba,int * width,int * height,const char * filename,const char * layer_name,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081179)

Комментарий исходника

```
Loads single-frame OpenEXR image by specifing layer name. Assume EXR image contains A(single channel
alpha) or RGB(A) channels.
Application must free image data as returned by `out_rgba`
Result image format is: float x RGBA x width x hight
Returns negative value and may set error string in `err` when there's an
error
When the specified layer name is not found in the EXR file, the function will return `TINYEXR_ERROR_LAYER_NOT_FOUND`.
```

<a id="sym-2080893"></a>

## EXRLayers

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 309 · prototype

```
int EXRLayers(const char * filename,const char ** layer_names[],int * num_layers,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081177)

Комментарий исходника

```

Get layer infos from EXR file.

@param[out] layer_names List of layer names. Application must free memory after using this.
@param[out] num_layers The number of layers
@param[out] err Error string(wll be filled when the function returns error code). Free it using FreeEXRErrorMessage after using this value.

@return TINYEXR_SUCCEES upon success.
```

<a id="sym-2080894"></a>

## IsEXR

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 316 · prototype

```
int IsEXR(const char * filename)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081180)

Комментарий исходника

```
@deprecated { to be removed. }
Simple wrapper API for ParseEXRHeaderFromFile.
checking given file is a EXR file(by just look up header)
@return TINYEXR_SUCCEES for EXR image, TINYEXR_ERROR_INVALID_HEADER for
others
```

<a id="sym-2080895"></a>

## SaveEXR

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 329 · prototype

```
int SaveEXR(const float * data,const int width,const int height,const int components,const int save_as_fp16,const char * filename,const char ** err)
```

Комментарий исходника

```
@deprecated { to be removed. }
Saves single-frame OpenEXR image. Assume EXR image contains RGB(A) channels.
components must be 1(Grayscale), 3(RGB) or 4(RGBA).
Input image format is: `float x width x height`, or `float x RGB(A) x width x
hight`
Save image as fp16(HALF) format when `save_as_fp16` is positive non-zero
value.
Save image as fp32(FLOAT) format when `save_as_fp16` is 0.
Use ZIP compression by default.
Returns negative value and may set error string in `err` when there's an
error
```

<a id="sym-2080896"></a>

## InitEXRHeader

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 334 · prototype

```
void InitEXRHeader(EXRHeader * exr_header)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081190)

Комментарий исходника

```
Initialize EXRHeader struct
```

<a id="sym-2080897"></a>

## InitEXRImage

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 337 · prototype

```
void InitEXRImage(EXRImage * exr_image)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081188)

Комментарий исходника

```
Initialize EXRImage struct
```

<a id="sym-2080898"></a>

## FreeEXRHeader

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 340 · prototype

```
int FreeEXRHeader(EXRHeader * exr_header)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081191)

Комментарий исходника

```
Free's internal data of EXRHeader struct
```

<a id="sym-2080899"></a>

## FreeEXRImage

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 343 · prototype

```
int FreeEXRImage(EXRImage * exr_image)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081192)

Комментарий исходника

```
Free's internal data of EXRImage struct
```

<a id="sym-2080900"></a>

## FreeEXRErrorMessage

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 346 · prototype

```
void FreeEXRErrorMessage(const char * msg)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081189)

Комментарий исходника

```
Free's error message
```

<a id="sym-2080901"></a>

## ParseEXRVersionFromFile

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 349 · prototype

```
int ParseEXRVersionFromFile(EXRVersion * version,const char * filename)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081197)

Комментарий исходника

```
Parse EXR version header of a file.
```

<a id="sym-2080902"></a>

## ParseEXRVersionFromMemory

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 352 · prototype

```
int ParseEXRVersionFromMemory(EXRVersion * version,const unsigned char * memory,size_t size)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081196)

Комментарий исходника

```
Parse EXR version header from memory-mapped EXR data.
```

<a id="sym-2080903"></a>

## ParseEXRHeaderFromFile

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 358 · prototype

```
int ParseEXRHeaderFromFile(EXRHeader * header,const EXRVersion * version,const char * filename,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081193)

Комментарий исходника

```
Parse single-part OpenEXR header from a file and initialize `EXRHeader`.
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080904"></a>

## ParseEXRHeaderFromMemory

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 364 · prototype

```
int ParseEXRHeaderFromMemory(EXRHeader * header,const EXRVersion * version,const unsigned char * memory,size_t size,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081181)

Комментарий исходника

```
Parse single-part OpenEXR header from a memory and initialize `EXRHeader`.
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080905"></a>

## ParseEXRMultipartHeaderFromFile

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 373 · prototype

```
int ParseEXRMultipartHeaderFromFile(EXRHeader *** headers,int * num_headers,const EXRVersion * version,const char * filename,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081195)

Комментарий исходника

```
Parse multi-part OpenEXR headers from a file and initialize `EXRHeader*`
array.
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080906"></a>

## ParseEXRMultipartHeaderFromMemory

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 383 · prototype

```
int ParseEXRMultipartHeaderFromMemory(EXRHeader *** headers,int * num_headers,const EXRVersion * version,const unsigned char * memory,size_t size,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081194)

Комментарий исходника

```
Parse multi-part OpenEXR headers from a memory and initialize `EXRHeader*`
array
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080907"></a>

## LoadEXRImageFromFile

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 396 · prototype

```
int LoadEXRImageFromFile(EXRImage * image,const EXRHeader * header,const char * filename,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081183)

Комментарий исходника

```
Loads single-part OpenEXR image from a file.
Application must setup `ParseEXRHeaderFromFile` before calling this function.
Application can free EXRImage using `FreeEXRImage`
Returns negative value and may set error string in `err` when there's an
error
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080908"></a>

## LoadEXRImageFromMemory

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 407 · prototype

```
int LoadEXRImageFromMemory(EXRImage * image,const EXRHeader * header,const unsigned char * memory,const size_t size,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081184)

Комментарий исходника

```
Loads single-part OpenEXR image from a memory.
Application must setup `EXRHeader` with
`ParseEXRHeaderFromMemory` before calling this function.
Application can free EXRImage using `FreeEXRImage`
Returns negative value and may set error string in `err` when there's an
error
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080909"></a>

## LoadEXRMultipartImageFromFile

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 419 · prototype

```
int LoadEXRMultipartImageFromFile(EXRImage * images,const EXRHeader ** headers,unsigned int num_parts,const char * filename,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081199)

Комментарий исходника

```
Loads multi-part OpenEXR image from a file.
Application must setup `ParseEXRMultipartHeaderFromFile` before calling this
function.
Application can free EXRImage using `FreeEXRImage`
Returns negative value and may set error string in `err` when there's an
error
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080910"></a>

## LoadEXRMultipartImageFromMemory

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 433 · prototype

```
int LoadEXRMultipartImageFromMemory(EXRImage * images,const EXRHeader ** headers,unsigned int num_parts,const unsigned char * memory,const size_t size,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081198)

Комментарий исходника

```
Loads multi-part OpenEXR image from a memory.
Application must setup `EXRHeader*` array with
`ParseEXRMultipartHeaderFromMemory` before calling this function.
Application can free EXRImage using `FreeEXRImage`
Returns negative value and may set error string in `err` when there's an
error
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080911"></a>

## SaveEXRImageToFile

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 444 · prototype

```
int SaveEXRImageToFile(const EXRImage * image,const EXRHeader * exr_header,const char * filename,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081186)

Комментарий исходника

```
Saves multi-channel, single-frame OpenEXR image to a file.
Returns negative value and may set error string in `err` when there's an
error
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080912"></a>

## SaveEXRImageToMemory

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 455 · prototype

```
size_t SaveEXRImageToMemory(const EXRImage * image,const EXRHeader * exr_header,unsigned char ** memory,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081185)

Комментарий исходника

```
Saves multi-channel, single-frame OpenEXR image to a memory.
Image is compressed using EXRImage.compression value.
Return the number of bytes if success.
Return zero and will set error string in `err` when there's an
error.
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080913"></a>

## LoadDeepEXR

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 465 · prototype

```
int LoadDeepEXR(DeepImage * out_image,const char * filename,const char ** err)
```

Комментарий исходника

```
Loads single-frame OpenEXR deep image.
Application must free memory of variables in DeepImage(image, offset_table)
Returns negative value and may set error string in `err` when there's an
error
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080914"></a>

## LoadEXRFromMemory

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 489 · prototype

```
int LoadEXRFromMemory(float ** out_rgba,int * width,int * height,const unsigned char * memory,size_t size,const char ** err)
```

[Разбор связанной реализации](symbols-2082.md#sym-2081182)

Комментарий исходника

```
For emscripten.
Loads single-frame OpenEXR image from memory. Assume EXR image contains
RGB(A) channels.
Returns negative value and may set error string in `err` when there's an
error
When there was an error message, Application must free `err` with
FreeEXRErrorMessage()
```

<a id="sym-2080915"></a>

## tinyexr::miniz::mz_free

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 957 · prototype

```
void tinyexr::miniz::mz_free(void * p)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080984) · [вариант 2](symbols-2082.md#sym-2081658)

Комментарий исходника

```
mz_free() internally uses the MZ_FREE() macro (which by default calls free()
unless you've modified the MZ_MALLOC macro) to release a block allocated from
the heap.
```

<a id="sym-2080916"></a>

## tinyexr::miniz::mz_adler32

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 962 · prototype

```
mz_ulong tinyexr::miniz::mz_adler32(mz_ulong adler,const unsigned char * ptr,size_t buf_len)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080982) · [вариант 2](symbols-2082.md#sym-2081656)

Комментарий исходника

```
mz_adler32() returns the initial adler-32 value to use when called with
ptr==NULL.
```

<a id="sym-2080917"></a>

## tinyexr::miniz::mz_crc32

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 967 · prototype

```
mz_ulong tinyexr::miniz::mz_crc32(mz_ulong crc,const unsigned char * ptr,size_t buf_len)
```

Комментарий исходника

```
mz_crc32() returns the initial CRC-32 value to use when called with
ptr==NULL.
```

<a id="sym-2080918"></a>

## tinyexr::miniz::mz_version

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1066 · prototype

```
const char * tinyexr::miniz::mz_version(void)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080987) · [вариант 2](symbols-2082.md#sym-2081661)

Комментарий исходника

```
Returns the version string of miniz.c.
```

<a id="sym-2080919"></a>

## tinyexr::miniz::mz_deflateInit

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1081 · prototype

```
int tinyexr::miniz::mz_deflateInit(mz_streamp pStream,int level)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080988) · [вариант 2](symbols-2082.md#sym-2081662)

Комментарий исходника

```
mz_deflateInit() initializes a compressor with default options:
Parameters:
pStream must point to an initialized mz_stream struct.
level must be between [MZ_NO_COMPRESSION, MZ_BEST_COMPRESSION].
level 1 enables a specially optimized compression function that's been
optimized purely for performance, not ratio.
(This special func. is currently only enabled when
MINIZ_USE_UNALIGNED_LOADS_AND_STORES and MINIZ_LITTLE_ENDIAN are defined.)
Return values:
MZ_OK on success.
MZ_STREAM_ERROR if the stream is bogus.
MZ_PARAM_ERROR if the input parameters are bogus.
MZ_MEM_ERROR on out of memory.
```

<a id="sym-2080920"></a>

## tinyexr::miniz::mz_deflateInit2

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1090 · prototype

```
int tinyexr::miniz::mz_deflateInit2(mz_streamp pStream,int level,int method,int window_bits,int mem_level,int strategy)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080989) · [вариант 2](symbols-2082.md#sym-2081663)

Комментарий исходника

```
mz_deflateInit2() is like mz_deflate(), except with more control:
Additional parameters:
method must be MZ_DEFLATED
window_bits must be MZ_DEFAULT_WINDOW_BITS (to wrap the deflate stream with
zlib header/adler-32 footer) or -MZ_DEFAULT_WINDOW_BITS (raw deflate/no
header or footer)
mem_level must be between [1, 9] (it's checked but ignored by miniz.c)
```

<a id="sym-2080921"></a>

## tinyexr::miniz::mz_deflateReset

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1095 · prototype

```
int tinyexr::miniz::mz_deflateReset(mz_streamp pStream)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080990) · [вариант 2](symbols-2082.md#sym-2081664)

Комментарий исходника

```
Quickly resets a compressor without having to reallocate anything. Same as
calling mz_deflateEnd() followed by mz_deflateInit()/mz_deflateInit2().
```

<a id="sym-2080922"></a>

## tinyexr::miniz::mz_deflate

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1115 · prototype

```
int tinyexr::miniz::mz_deflate(mz_streamp pStream,int flush)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080991) · [вариант 2](symbols-2082.md#sym-2081665)

Комментарий исходника

```
mz_deflate() compresses the input to output, consuming as much of the input
and producing as much output as possible.
Parameters:
pStream is the stream to read from and write to. You must initialize/update
the next_in, avail_in, next_out, and avail_out members.
flush may be MZ_NO_FLUSH, MZ_PARTIAL_FLUSH/MZ_SYNC_FLUSH, MZ_FULL_FLUSH, or
MZ_FINISH.
Return values:
MZ_OK on success (when flushing, or if more input is needed but not
available, and/or there's more output to be written but the output buffer
is full).
MZ_STREAM_END if all input has been consumed and all output bytes have been
written. Don't call mz_deflate() on the stream anymore.
MZ_STREAM_ERROR if the stream is bogus.
MZ_PARAM_ERROR if one of the parameters is invalid.
MZ_BUF_ERROR if no forward progress is possible because the input and/or
output buffers are empty. (Fill up the input buffer or free up some output
space and try again.)
```

<a id="sym-2080923"></a>

## tinyexr::miniz::mz_deflateEnd

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1121 · prototype

```
int tinyexr::miniz::mz_deflateEnd(mz_streamp pStream)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080992) · [вариант 2](symbols-2082.md#sym-2081666)

Комментарий исходника

```
mz_deflateEnd() deinitializes a compressor:
Return values:
MZ_OK on success.
MZ_STREAM_ERROR if the stream is bogus.
```

<a id="sym-2080924"></a>

## tinyexr::miniz::mz_deflateBound

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1126 · prototype

```
mz_ulong tinyexr::miniz::mz_deflateBound(mz_streamp pStream,mz_ulong source_len)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080993) · [вариант 2](symbols-2082.md#sym-2081667)

Комментарий исходника

```
mz_deflateBound() returns a (very) conservative upper bound on the amount of
data that could be generated by deflate(), assuming flush is set to only
MZ_NO_FLUSH or MZ_FINISH.
```

<a id="sym-2080925"></a>

## tinyexr::miniz::mz_compress

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1131 · prototype

```
int tinyexr::miniz::mz_compress(unsigned char * pDest,mz_ulong * pDest_len,const unsigned char * pSource,mz_ulong source_len)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080995) · [вариант 2](symbols-2082.md#sym-2081669)

Комментарий исходника

```
Single-call compression functions mz_compress() and mz_compress2():
Returns MZ_OK on success, or one of the error codes from mz_deflate() on
failure.
```

<a id="sym-2080926"></a>

## tinyexr::miniz::mz_compress2

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1133 · prototype

```
int tinyexr::miniz::mz_compress2(unsigned char * pDest,mz_ulong * pDest_len,const unsigned char * pSource,mz_ulong source_len,int level)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080994) · [вариант 2](symbols-2082.md#sym-2081668)

Употребления имени в той же области · [строка 2185](symbols-2081.md#sym-2080995) · [строка 2185](symbols-2082.md#sym-2081669)

<a id="sym-2080927"></a>

## tinyexr::miniz::mz_compressBound

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1138 · prototype

```
mz_ulong tinyexr::miniz::mz_compressBound(mz_ulong source_len)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080996) · [вариант 2](symbols-2082.md#sym-2081670)

Комментарий исходника

```
mz_compressBound() returns a (very) conservative upper bound on the amount of
data that could be generated by calling mz_compress().
```

<a id="sym-2080928"></a>

## tinyexr::miniz::mz_inflateInit

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1141 · prototype

```
int tinyexr::miniz::mz_inflateInit(mz_streamp pStream)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080998) · [вариант 2](symbols-2082.md#sym-2081672)

Комментарий исходника

```
Initializes a decompressor.
```

<a id="sym-2080929"></a>

## tinyexr::miniz::mz_inflateInit2

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1148 · prototype

```
int tinyexr::miniz::mz_inflateInit2(mz_streamp pStream,int window_bits)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080997) · [вариант 2](symbols-2082.md#sym-2081671)

Комментарий исходника

```
mz_inflateInit2() is like mz_inflateInit() with an additional option that
controls the window size and whether or not the stream has been wrapped with
a zlib header/footer:
window_bits must be MZ_DEFAULT_WINDOW_BITS (to parse zlib header/footer) or
-MZ_DEFAULT_WINDOW_BITS (raw deflate).
```

<a id="sym-2080930"></a>

## tinyexr::miniz::mz_inflate

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1176 · prototype

```
int tinyexr::miniz::mz_inflate(mz_streamp pStream,int flush)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2080999) · [вариант 2](symbols-2082.md#sym-2081673)

Комментарий исходника

```
Decompresses the input stream to the output, consuming only as much of the
input as needed, and writing as much to the output as possible.
Parameters:
pStream is the stream to read from and write to. You must initialize/update
the next_in, avail_in, next_out, and avail_out members.
flush may be MZ_NO_FLUSH, MZ_SYNC_FLUSH, or MZ_FINISH.
On the first call, if flush is MZ_FINISH it's assumed the input and output
buffers are both sized large enough to decompress the entire stream in a
single call (this is slightly faster).
MZ_FINISH implies that there are no more source bytes available beside
what's already in the input buffer, and that the output buffer is large
enough to hold the rest of the decompressed data.
Return values:
MZ_OK on success. Either more input is needed but not available, and/or
there's more output to be written but the output buffer is full.
MZ_STREAM_END if all needed input has been consumed and all output bytes
have been written. For zlib streams, the adler-32 of the decompressed data
has also been verified.
MZ_STREAM_ERROR if the stream is bogus.
MZ_DATA_ERROR if the deflate stream is invalid.
MZ_PARAM_ERROR if one of the parameters is invalid.
MZ_BUF_ERROR if no forward progress is possible because the input buffer is
empty but the inflater needs more input to continue, or if the output
buffer is not large enough. Call mz_inflate() again
with more input data, or with more room in the output buffer (except when
using single call decompression, described above).
```

<a id="sym-2080931"></a>

## tinyexr::miniz::mz_inflateEnd

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1179 · prototype

```
int tinyexr::miniz::mz_inflateEnd(mz_streamp pStream)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2081.md#sym-2081000) · [вариант 2](symbols-2082.md#sym-2081674)

Комментарий исходника

```
Deinitializes a decompressor.
```

<a id="sym-2080932"></a>

## tinyexr::miniz::mz_uncompress

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1184 · prototype

```
int tinyexr::miniz::mz_uncompress(unsigned char * pDest,mz_ulong * pDest_len,const unsigned char * pSource,mz_ulong source_len)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081001) · [вариант 2](symbols-2082.md#sym-2081675)

Комментарий исходника

```
Single-call decompression.
Returns MZ_OK on success, or one of the error codes from mz_inflate() on
failure.
```

<a id="sym-2080933"></a>

## tinyexr::miniz::mz_error

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1189 · prototype

```
const char * tinyexr::miniz::mz_error(int err)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081002) · [вариант 2](symbols-2082.md#sym-2081676)

Комментарий исходника

```
Returns a string description of the specified error code, or NULL if the
error code is invalid.
```

<a id="sym-2080934"></a>

## tinyexr::miniz::mz_zip_reader_init

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1370 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_init(mz_zip_archive * pZip,mz_uint64 size,mz_uint32 flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081052) · [вариант 2](symbols-2082.md#sym-2081726)

Комментарий исходника

```
Inits a ZIP archive reader.
These functions read and validate the archive's central directory.
```

<a id="sym-2080935"></a>

## tinyexr::miniz::mz_zip_reader_init_mem

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1372 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_init_mem(mz_zip_archive * pZip,const void * pMem,size_t size,mz_uint32 flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081054) · [вариант 2](symbols-2082.md#sym-2081728)

<a id="sym-2080936"></a>

## tinyexr::miniz::mz_zip_reader_init_file

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1376 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_init_file(mz_zip_archive * pZip,const char * pFilename,mz_uint32 flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081056) · [вариант 2](symbols-2082.md#sym-2081730)

<a id="sym-2080937"></a>

## tinyexr::miniz::mz_zip_reader_get_num_files

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1381 · prototype

```
mz_uint tinyexr::miniz::mz_zip_reader_get_num_files(mz_zip_archive * pZip)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081057) · [вариант 2](symbols-2082.md#sym-2081731)

Комментарий исходника

```
Returns the total number of files in the archive.
```

<a id="sym-2080938"></a>

## tinyexr::miniz::mz_zip_reader_file_stat

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1384 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_file_stat(mz_zip_archive * pZip,mz_uint file_index,mz_zip_archive_file_stat * pStat)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081061) · [вариант 2](symbols-2082.md#sym-2081735)

Комментарий исходника

```
Returns detailed information about an archive file entry.
```

<a id="sym-2080939"></a>

## tinyexr::miniz::mz_zip_reader_is_file_a_directory

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1388 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_is_file_a_directory(mz_zip_archive * pZip,mz_uint file_index)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081060) · [вариант 2](symbols-2082.md#sym-2081734)

Комментарий исходника

```
Determines if an archive file entry is a directory entry.
```

<a id="sym-2080940"></a>

## tinyexr::miniz::mz_zip_reader_is_file_encrypted

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1390 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_is_file_encrypted(mz_zip_archive * pZip,mz_uint file_index)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081059) · [вариант 2](symbols-2082.md#sym-2081733)

<a id="sym-2080941"></a>

## tinyexr::miniz::mz_zip_reader_get_filename

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1397 · prototype

```
mz_uint tinyexr::miniz::mz_zip_reader_get_filename(mz_zip_archive * pZip,mz_uint file_index,char * pFilename,mz_uint filename_buf_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081062) · [вариант 2](symbols-2082.md#sym-2081736)

Комментарий исходника

```
Retrieves the filename of an archive file entry.
Returns the number of bytes written to pFilename, or if filename_buf_size is
0 this function returns the number of bytes needed to fully store the
filename.
```

<a id="sym-2080942"></a>

## tinyexr::miniz::mz_zip_reader_locate_file

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1403 · prototype

```
int tinyexr::miniz::mz_zip_reader_locate_file(mz_zip_archive * pZip,const char * pName,const char * pComment,mz_uint flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081066) · [вариант 2](symbols-2082.md#sym-2081740)

Комментарий исходника

```
Attempts to locates a file in the archive's central directory.
Valid flags: MZ_ZIP_FLAG_CASE_SENSITIVE, MZ_ZIP_FLAG_IGNORE_PATH
Returns -1 if the file cannot be found.
```

<a id="sym-2080943"></a>

## tinyexr::miniz::mz_zip_reader_extract_to_mem_no_alloc

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1407 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_extract_to_mem_no_alloc(mz_zip_archive * pZip,mz_uint file_index,void * pBuf,size_t buf_size,mz_uint flags,void * pUser_read_buf,size_t user_read_buf_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081067) · [вариант 2](symbols-2082.md#sym-2081741)

Комментарий исходника

```
Extracts a archive file to a memory buffer using no memory allocation.
```

<a id="sym-2080944"></a>

## tinyexr::miniz::mz_zip_reader_extract_file_to_mem_no_alloc

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1412 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_extract_file_to_mem_no_alloc(mz_zip_archive * pZip,const char * pFilename,void * pBuf,size_t buf_size,mz_uint flags,void * pUser_read_buf,size_t user_read_buf_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081068) · [вариант 2](symbols-2082.md#sym-2081742)

Употребления имени в той же области · [строка 5626](symbols-2082.md#sym-2081070) · [строка 5626](symbols-2082.md#sym-2081744)

<a id="sym-2080945"></a>

## tinyexr::miniz::mz_zip_reader_extract_to_mem

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1417 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_extract_to_mem(mz_zip_archive * pZip,mz_uint file_index,void * pBuf,size_t buf_size,mz_uint flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081069) · [вариант 2](symbols-2082.md#sym-2081743)

Комментарий исходника

```
Extracts a archive file to a memory buffer.
```

<a id="sym-2080946"></a>

## tinyexr::miniz::mz_zip_reader_extract_file_to_mem

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1420 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_extract_file_to_mem(mz_zip_archive * pZip,const char * pFilename,void * pBuf,size_t buf_size,mz_uint flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081070) · [вариант 2](symbols-2082.md#sym-2081744)

<a id="sym-2080947"></a>

## tinyexr::miniz::mz_zip_reader_extract_to_heap

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1425 · prototype

```
void * tinyexr::miniz::mz_zip_reader_extract_to_heap(mz_zip_archive * pZip,mz_uint file_index,size_t * pSize,mz_uint flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081071) · [вариант 2](symbols-2082.md#sym-2081745)

Комментарий исходника

```
Extracts a archive file to a dynamically allocated heap buffer.
```

<a id="sym-2080948"></a>

## tinyexr::miniz::mz_zip_reader_extract_file_to_heap

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1427 · prototype

```
void * tinyexr::miniz::mz_zip_reader_extract_file_to_heap(mz_zip_archive * pZip,const char * pFilename,size_t * pSize,mz_uint flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081072) · [вариант 2](symbols-2082.md#sym-2081746)

<a id="sym-2080949"></a>

## tinyexr::miniz::mz_zip_reader_extract_to_callback

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1432 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_extract_to_callback(mz_zip_archive * pZip,mz_uint file_index,mz_file_write_func pCallback,void * pOpaque,mz_uint flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081073) · [вариант 2](symbols-2082.md#sym-2081747)

Комментарий исходника

```
Extracts a archive file using a callback function to output the file's data.
```

<a id="sym-2080950"></a>

## tinyexr::miniz::mz_zip_reader_extract_file_to_callback

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1436 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_extract_file_to_callback(mz_zip_archive * pZip,const char * pFilename,mz_file_write_func pCallback,void * pOpaque,mz_uint flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081074) · [вариант 2](symbols-2082.md#sym-2081748)

<a id="sym-2080951"></a>

## tinyexr::miniz::mz_zip_reader_extract_to_file

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1445 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_extract_to_file(mz_zip_archive * pZip,mz_uint file_index,const char * pDst_filename,mz_uint flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081076) · [вариант 2](symbols-2082.md#sym-2081750)

Комментарий исходника

```
Extracts a archive file to a disk file and sets its last accessed and
modified times.
This function only extracts files, not archive directory records.
```

<a id="sym-2080952"></a>

## tinyexr::miniz::mz_zip_reader_extract_file_to_file

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1447 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_extract_file_to_file(mz_zip_archive * pZip,const char * pArchive_filename,const char * pDst_filename,mz_uint flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081078) · [вариант 2](symbols-2082.md#sym-2081752)

<a id="sym-2080953"></a>

## tinyexr::miniz::mz_zip_reader_end

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1455 · prototype

```
mz_bool tinyexr::miniz::mz_zip_reader_end(mz_zip_archive * pZip)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081077) · [вариант 2](symbols-2082.md#sym-2081751)

Комментарий исходника

```
Ends archive reading, freeing all allocations, and closing the input archive
file if mz_zip_reader_init_file() was used.
```

<a id="sym-2080954"></a>

## tinyexr::miniz::mz_zip_writer_init

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1462 · prototype

```
mz_bool tinyexr::miniz::mz_zip_writer_init(mz_zip_archive * pZip,mz_uint64 existing_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081081) · [вариант 2](symbols-2082.md#sym-2081755)

Комментарий исходника

```
Inits a ZIP archive writer.
```

<a id="sym-2080955"></a>

## tinyexr::miniz::mz_zip_writer_init_heap

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1463 · prototype

```
mz_bool tinyexr::miniz::mz_zip_writer_init_heap(mz_zip_archive * pZip,size_t size_to_reserve_at_beginning,size_t initial_allocation_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081083) · [вариант 2](symbols-2082.md#sym-2081757)

<a id="sym-2080956"></a>

## tinyexr::miniz::mz_zip_writer_init_file

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1468 · prototype

```
mz_bool tinyexr::miniz::mz_zip_writer_init_file(mz_zip_archive * pZip,const char * pFilename,mz_uint64 size_to_reserve_at_beginning)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081085) · [вариант 2](symbols-2082.md#sym-2081759)

<a id="sym-2080957"></a>

## tinyexr::miniz::mz_zip_writer_init_from_reader

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1485 · prototype

```
mz_bool tinyexr::miniz::mz_zip_writer_init_from_reader(mz_zip_archive * pZip,const char * pFilename)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081086) · [вариант 2](symbols-2082.md#sym-2081760)

Комментарий исходника

```
Converts a ZIP archive reader object into a writer object, to allow efficient
in-place file appends to occur on an existing archive.
For archives opened using mz_zip_reader_init_file, pFilename must be the
archive's filename so it can be reopened for writing. If the file can't be
reopened, mz_zip_reader_end() will be called.
For archives opened using mz_zip_reader_init_mem, the memory block must be
growable using the realloc callback (which defaults to realloc unless you've
overridden it).
Finally, for archives opened using mz_zip_reader_init, the mz_zip_archive's
user provided m_pWrite function cannot be NULL.
Note: In-place archive modification is not recommended unless you know what
you're doing, because if execution stops or something goes wrong before
the archive is finalized the file's central directory will be hosed.
```

<a id="sym-2080958"></a>

## tinyexr::miniz::mz_zip_writer_add_mem

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1495 · prototype

```
mz_bool tinyexr::miniz::mz_zip_writer_add_mem(mz_zip_archive * pZip,const char * pArchive_name,const void * pBuf,size_t buf_size,mz_uint level_and_flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081087) · [вариант 2](symbols-2082.md#sym-2081761)

Комментарий исходника

```
Adds the contents of a memory buffer to an archive. These functions record
the current local time into the archive.
To add a directory entry, call this method with an archive name ending in a
forwardslash with empty buffer.
level_and_flags - compression level (0-10, see MZ_BEST_SPEED,
MZ_BEST_COMPRESSION, etc.) logically OR'd with zero or more mz_zip_flags, or
just set to MZ_DEFAULT_COMPRESSION.
```

<a id="sym-2080959"></a>

## tinyexr::miniz::mz_zip_writer_add_mem_ex

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1498 · prototype

```
mz_bool tinyexr::miniz::mz_zip_writer_add_mem_ex(mz_zip_archive * pZip,const char * pArchive_name,const void * pBuf,size_t buf_size,const void * pComment,mz_uint16 comment_size,mz_uint level_and_flags,mz_uint64 uncomp_size,mz_uint32 uncomp_crc32)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081095) · [вариант 2](symbols-2082.md#sym-2081769)

Употребления имени в той же области · [строка 6118](symbols-2082.md#sym-2081087) · [строка 6118](symbols-2082.md#sym-2081761)

<a id="sym-2080960"></a>

## tinyexr::miniz::mz_zip_writer_add_file

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1511 · prototype

```
mz_bool tinyexr::miniz::mz_zip_writer_add_file(mz_zip_archive * pZip,const char * pArchive_name,const char * pSrc_filename,const void * pComment,mz_uint16 comment_size,mz_uint level_and_flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081096) · [вариант 2](symbols-2082.md#sym-2081770)

Комментарий исходника

```
Adds the contents of a disk file to an archive. This function also records
the disk file's modified time into the archive.
level_and_flags - compression level (0-10, see MZ_BEST_SPEED,
MZ_BEST_COMPRESSION, etc.) logically OR'd with zero or more mz_zip_flags, or
just set to MZ_DEFAULT_COMPRESSION.
```

<a id="sym-2080961"></a>

## tinyexr::miniz::mz_zip_writer_add_from_zip_reader

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1519 · prototype

```
mz_bool tinyexr::miniz::mz_zip_writer_add_from_zip_reader(mz_zip_archive * pZip,mz_zip_archive * pSource_zip,mz_uint file_index)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081097) · [вариант 2](symbols-2082.md#sym-2081771)

Комментарий исходника

```
Adds a file to an archive by fully cloning the data from another archive.
This function fully clones the source file's compressed data (no
recompression), along with its full filename, extra data, and comment fields.
```

<a id="sym-2080962"></a>

## tinyexr::miniz::mz_zip_writer_finalize_archive

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1529 · prototype

```
mz_bool tinyexr::miniz::mz_zip_writer_finalize_archive(mz_zip_archive * pZip)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081098) · [вариант 2](symbols-2082.md#sym-2081772)

Комментарий исходника

```
Finalizes the archive by writing the central directory records followed by
the end of central directory record.
After an archive is finalized, the only valid call on the mz_zip_archive
struct is mz_zip_writer_end().
An archive must be manually finalized by calling this function for it to be
valid.
```

<a id="sym-2080963"></a>

## tinyexr::miniz::mz_zip_writer_finalize_heap_archive

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1530 · prototype

```
mz_bool tinyexr::miniz::mz_zip_writer_finalize_heap_archive(mz_zip_archive * pZip,void ** pBuf,size_t * pSize)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081099) · [вариант 2](symbols-2082.md#sym-2081773)

<a id="sym-2080964"></a>

## tinyexr::miniz::mz_zip_writer_end

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1536 · prototype

```
mz_bool tinyexr::miniz::mz_zip_writer_end(mz_zip_archive * pZip)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081100) · [вариант 2](symbols-2082.md#sym-2081774)

Комментарий исходника

```
Ends archive writing, freeing all allocations, and closing the output file if
mz_zip_writer_init_file() was used.
Note for the archive to be valid, it must have been finalized before ending.
```

<a id="sym-2080965"></a>

## tinyexr::miniz::mz_zip_add_mem_to_archive_file_in_place

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1545 · prototype

```
mz_bool tinyexr::miniz::mz_zip_add_mem_to_archive_file_in_place(const char * pZip_filename,const char * pArchive_name,const void * pBuf,size_t buf_size,const void * pComment,mz_uint16 comment_size,mz_uint level_and_flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081101) · [вариант 2](symbols-2082.md#sym-2081775)

Комментарий исходника

```
mz_zip_add_mem_to_archive_file_in_place() efficiently (but not atomically)
appends a memory blob to a ZIP archive.
level_and_flags - compression level (0-10, see MZ_BEST_SPEED,
MZ_BEST_COMPRESSION, etc.) logically OR'd with zero or more mz_zip_flags, or
just set to MZ_DEFAULT_COMPRESSION.
```

<a id="sym-2080966"></a>

## tinyexr::miniz::mz_zip_extract_archive_file_to_heap

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1552 · prototype

```
void * tinyexr::miniz::mz_zip_extract_archive_file_to_heap(const char * pZip_filename,const char * pArchive_name,size_t * pSize,mz_uint zip_flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081102) · [вариант 2](symbols-2082.md#sym-2081776)

Комментарий исходника

```
Reads a single file from an archive into a heap block.
Returns NULL on failure.
```

<a id="sym-2080967"></a>

## tinyexr::miniz::tinfl_decompress_mem_to_heap

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1593 · prototype

```
void * tinyexr::miniz::tinfl_decompress_mem_to_heap(const void * pSrc_buf,size_t src_buf_len,size_t * pOut_len,int flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081004) · [вариант 2](symbols-2082.md#sym-2081678)

Комментарий исходника

```
High level decompression functions:
tinfl_decompress_mem_to_heap() decompresses a block in memory to a heap block
allocated via malloc().
On entry:
pSrc_buf, src_buf_len: Pointer and size of the Deflate or zlib source data
to decompress.
On return:
Function returns a pointer to the decompressed data, or NULL on failure.
*pOut_len will be set to the decompressed data's size, which could be larger
than src_buf_len on uncompressible data.
The caller must call mz_free() on the returned block when it's no longer
needed.
```

<a id="sym-2080968"></a>

## tinyexr::miniz::tinfl_decompress_mem_to_mem

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1601 · prototype

```
size_t tinyexr::miniz::tinfl_decompress_mem_to_mem(void * pOut_buf,size_t out_buf_len,const void * pSrc_buf,size_t src_buf_len,int flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081005) · [вариант 2](symbols-2082.md#sym-2081679)

<a id="sym-2080969"></a>

## tinyexr::miniz::tinfl_decompress_mem_to_callback

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1610 · prototype

```
int tinyexr::miniz::tinfl_decompress_mem_to_callback(const void * pIn_buf,size_t * pIn_buf_size,tinfl_put_buf_func_ptr pPut_buf_func,void * pPut_buf_user,int flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081006) · [вариант 2](symbols-2082.md#sym-2081680)

<a id="sym-2080970"></a>

## tinyexr::miniz::tinfl_decompress

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1644 · prototype

```
tinfl_status tinyexr::miniz::tinfl_decompress(tinfl_decompressor * r,const mz_uint8 * pIn_buf_next,size_t * pIn_buf_size,mz_uint8 * pOut_buf_start,mz_uint8 * pOut_buf_next,size_t * pOut_buf_size,const mz_uint32 decomp_flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081003) · [вариант 2](symbols-2082.md#sym-2081677)

Комментарий исходника

```
Main low-level decompressor coroutine function. This is the only function
actually needed for decompression. All the other functions are just
high-level helpers for improved usability.
This is a universal API, i.e. it can be used as a building block to build any
desired higher level decompression API. In the limit case, it can be called
once per every byte input or output.
```

<a id="sym-2080971"></a>

## tinyexr::miniz::tdefl_compress_mem_to_heap

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1745 · prototype

```
void * tinyexr::miniz::tdefl_compress_mem_to_heap(const void * pSrc_buf,size_t src_buf_len,size_t * pOut_len,int flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081031) · [вариант 2](symbols-2082.md#sym-2081705)

Комментарий исходника

```
High level compression functions:
tdefl_compress_mem_to_heap() compresses a block in memory to a heap block
allocated via malloc().
On entry:
pSrc_buf, src_buf_len: Pointer and size of source block to compress.
flags: The max match finder probes (default is 128) logically OR'd against
the above flags. Higher probes are slower but improve compression.
On return:
Function returns a pointer to the compressed data, or NULL on failure.
*pOut_len will be set to the compressed data's size, which could be larger
than src_buf_len on uncompressible data.
The caller must free() the returned block when it's no longer needed.
```

<a id="sym-2080972"></a>

## tinyexr::miniz::tdefl_compress_mem_to_mem

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1751 · prototype

```
size_t tinyexr::miniz::tdefl_compress_mem_to_mem(void * pOut_buf,size_t out_buf_len,const void * pSrc_buf,size_t src_buf_len,int flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081032) · [вариант 2](symbols-2082.md#sym-2081706)

Комментарий исходника

```
tdefl_compress_mem_to_mem() compresses a block in memory to another block in
memory.
Returns 0 on failure.
```

<a id="sym-2080973"></a>

## tinyexr::miniz::tdefl_write_image_to_png_file_in_memory_ex

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1770 · prototype

```
void * tinyexr::miniz::tdefl_write_image_to_png_file_in_memory_ex(const void * pImage,int w,int h,int num_chans,size_t * pLen_out,mz_uint level,mz_bool flip)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081034) · [вариант 2](symbols-2082.md#sym-2081708)

Комментарий исходника

```
Compresses an image to a compressed PNG file in memory.
On entry:
pImage, w, h, and num_chans describe the image to compress. num_chans may be
1, 2, 3, or 4.
The image pitch in bytes per scanline will be w*num_chans. The leftmost
pixel on the top scanline is stored first in memory.
level may range from [0,10], use MZ_NO_COMPRESSION, MZ_BEST_SPEED,
MZ_BEST_COMPRESSION, etc. or a decent default is MZ_DEFAULT_LEVEL
If flip is true, the image will be flipped on the Y axis (useful for OpenGL
apps).
On return:
Function returns a pointer to the compressed data, or NULL on failure.
*pLen_out will be set to the size of the PNG image file.
The caller must mz_free() the returned heap block (which will typically be
larger than *pLen_out) when it's no longer needed.
```

<a id="sym-2080974"></a>

## tinyexr::miniz::tdefl_write_image_to_png_file_in_memory

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1774 · prototype

```
void * tinyexr::miniz::tdefl_write_image_to_png_file_in_memory(const void * pImage,int w,int h,int num_chans,size_t * pLen_out)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081035) · [вариант 2](symbols-2082.md#sym-2081709)

<a id="sym-2080975"></a>

## tinyexr::miniz::tdefl_compress_mem_to_output

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1784 · prototype

```
mz_bool tinyexr::miniz::tdefl_compress_mem_to_output(const void * pBuf,size_t buf_len,tdefl_put_buf_func_ptr pPut_buf_func,void * pPut_buf_user,int flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081029) · [вариант 2](symbols-2082.md#sym-2081703)

Комментарий исходника

```
tdefl_compress_mem_to_output() compresses a block to an output stream. The
above helpers use this function internally.
```

<a id="sym-2080976"></a>

## tinyexr::miniz::tdefl_init

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1881 · prototype

```
tdefl_status tinyexr::miniz::tdefl_init(tdefl_compressor * d,tdefl_put_buf_func_ptr pPut_buf_func,void * pPut_buf_user,int flags)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081026) · [вариант 2](symbols-2082.md#sym-2081700)

Комментарий исходника

```
Initializes the compressor.
There is no corresponding deinit() function because the tdefl API's do not
dynamically allocate memory.
pBut_buf_func: If NULL, output data will be supplied to the specified
callback. In this case, the user should call the tdefl_compress_buffer() API
for compression.
If pBut_buf_func is NULL the user should always call the tdefl_compress()
API.
flags: See the above enums (TDEFL_HUFFMAN_ONLY, TDEFL_WRITE_ZLIB_HEADER,
etc.)
```

<a id="sym-2080977"></a>

## tinyexr::miniz::tdefl_compress

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1888 · prototype

```
tdefl_status tinyexr::miniz::tdefl_compress(tdefl_compressor * d,const void * pIn_buf,size_t * pIn_buf_size,void * pOut_buf,size_t * pOut_buf_size,tdefl_flush flush)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081024) · [вариант 2](symbols-2082.md#sym-2081698)

Комментарий исходника

```
Compresses a block of data, consuming as much of the specified input buffer
as possible, and writing as much compressed data to the specified output
buffer as possible.
```

<a id="sym-2080978"></a>

## tinyexr::miniz::tdefl_compress_buffer

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1895 · prototype

```
tdefl_status tinyexr::miniz::tdefl_compress_buffer(tdefl_compressor * d,const void * pIn_buf,size_t in_buf_size,tdefl_flush flush)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081025) · [вариант 2](symbols-2082.md#sym-2081699)

Комментарий исходника

```
tdefl_compress_buffer() is only usable when the tdefl_init() is called with a
non-NULL tdefl_put_buf_func_ptr.
tdefl_compress_buffer() always consumes the entire input buffer.
```

<a id="sym-2080979"></a>

## tinyexr::miniz::tdefl_get_prev_return_status

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1898 · prototype

```
tdefl_status tinyexr::miniz::tdefl_get_prev_return_status(tdefl_compressor * d)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081027) · [вариант 2](symbols-2082.md#sym-2081701)

<a id="sym-2080980"></a>

## tinyexr::miniz::tdefl_get_adler32

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1899 · prototype

```
mz_uint32 tinyexr::miniz::tdefl_get_adler32(tdefl_compressor * d)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081028) · [вариант 2](symbols-2082.md#sym-2081702)

<a id="sym-2080981"></a>

## tinyexr::miniz::tdefl_create_comp_flags_from_zip_params

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1910 · prototype

```
mz_uint tinyexr::miniz::tdefl_create_comp_flags_from_zip_params(int level,int window_bits,int strategy)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2082.md#sym-2081033) · [вариант 2](symbols-2082.md#sym-2081707)

Комментарий исходника

```
Create tdefl_compress() flags given zlib-style compression parameters.
level may range from [0,10] (where 10 is absolute max compression, but may be
much slower on some files)
window_bits may be -15 (raw deflate) or 15 (zlib)
strategy may be either MZ_DEFAULT_STRATEGY, MZ_FILTERED, MZ_HUFFMAN_ONLY,
MZ_RLE, or MZ_FIXED
```

<a id="sym-2080982"></a>

## tinyexr::miniz::mz_adler32

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1973 · function

```
mz_ulong tinyexr::miniz::mz_adler32(mz_ulong adler,const unsigned char * ptr,size_t buf_len)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
```

AST · строки 1973–1994

```
1974 Объявляет — mz_uint32 i, s1 = (mz_uint32)(adler & 0xffff), s2 = (mz_uint32)(adler >> 16);
1975 Объявляет — size_t block_len = buf_len % 5552;
1976 Если (!ptr)
1976   Возвращает MZ_ADLER32_INIT
1977 Цикл с условием — while (buf_len)
1978   Цикл — for (i = 0; i + 7 < block_len; i += 8, ptr += 8)
1979     Операция — s1 += ptr[0], s2 += s1
1980     Операция — s1 += ptr[1], s2 += s1
1981     Операция — s1 += ptr[2], s2 += s1
1982     Операция — s1 += ptr[3], s2 += s1
1983     Операция — s1 += ptr[4], s2 += s1
1984     Операция — s1 += ptr[5], s2 += s1
1985     Операция — s1 += ptr[6], s2 += s1
1986     Операция — s1 += ptr[7], s2 += s1
1988   Цикл — for (; i < block_len; ++i)
1988     Операция — s1 += *ptr++, s2 += s1
1989   Операция — s1 %= 65521U, s2 %= 65521U
1990   Обновляет buf_len операцией -= с block_len
1991   Записывает в block_len значение 5552
1993 Возвращает (s2 << 16) + s1
```

<a id="sym-2080983"></a>

## tinyexr::miniz::mz_crc32

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 1999 · function

```
mz_ulong tinyexr::miniz::mz_crc32(mz_ulong crc,const mz_uint8 * ptr,size_t buf_len)
```

AST · строки 1999–2013

```
2000 Объявляет — static const mz_uint32 s_crc32[16] = { 0, 0x1db71064, 0x3b6e20c8, 0x26d930ac, 0x76dc4190, 0x6b6b51f4, 0x4db26158, 0x5005713c, 0xedb88320, 0xf00f9344, 0xd6d6a3e8, 0xcb61b38c, 0x9b64c2b0, 0x86d3d2d4, 0xa00ae278, 0xbdbdf21c};
2004 Объявляет — mz_uint32 crcu32 = (mz_uint32)crc;
2005 Если (!ptr)
2005   Возвращает MZ_CRC32_INIT
2006 Записывает в crcu32 значение ~crcu32
2007 Цикл с условием — while (buf_len--)
2008   Объявляет — mz_uint8 b = *ptr++;
2009   Записывает в crcu32 значение (crcu32 >> 4) ^ s_crc32[(crcu32 & 0xF) ^ (b & 0xF)]
2010   Записывает в crcu32 значение (crcu32 >> 4) ^ s_crc32[(crcu32 & 0xF) ^ (b >> 4)]
2012 Возвращает ~crcu32
```

<a id="sym-2080984"></a>

## tinyexr::miniz::mz_free

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2015 · function

```
void tinyexr::miniz::mz_free(void * p)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
```

Передаёт управление MZ_FREE с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 2015–2015

```
2015 Вызывает MZ_FREE(p)
```

<a id="sym-2080985"></a>

## tinyexr::miniz::def_alloc_func

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2019 · function

```
void * tinyexr::miniz::def_alloc_func(void * opaque,size_t items,size_t size)
```

AST · строки 2019–2022

```
2020 Операция — (void)opaque, (void)items, (void)size
2021 Возвращает MZ_MALLOC(items * size)
```

<a id="sym-2080986"></a>

## tinyexr::miniz::def_free_func

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2023 · function

```
void tinyexr::miniz::def_free_func(void * opaque,void * address)
```

AST · строки 2023–2026

```
2024 Операция — (void)opaque, (void)address
2025 Вызывает MZ_FREE(address)
```

<a id="sym-2080987"></a>

## tinyexr::miniz::mz_version

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2033 · function

```
const char * tinyexr::miniz::mz_version(void)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

AST · строки 2033–2033

```
2033 Возвращает MZ_VERSION
```

<a id="sym-2080988"></a>

## tinyexr::miniz::mz_deflateInit

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2035 · function

```
int tinyexr::miniz::mz_deflateInit(mz_streamp pStream,int level)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

Возвращает результат mz_deflateInit2 с аргументами pStream, level, MZ_DEFLATED, MZ_DEFAULT_WINDOW_BITS, 9, MZ_DEFAULT_STRATEGY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2035–2038

```
2036 Возвращает mz_deflateInit2(pStream, level, MZ_DEFLATED, MZ_DEFAULT_WINDOW_BITS, 9, MZ_DEFAULT_STRATEGY)
```

<a id="sym-2080989"></a>

## tinyexr::miniz::mz_deflateInit2

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2040 · function

```
int tinyexr::miniz::mz_deflateInit2(mz_streamp pStream,int level,int method,int window_bits,int mem_level,int strategy)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

AST · строки 2040–2074

```
2042 Объявляет — tdefl_compressor *pComp;
2043 Объявляет — mz_uint comp_flags = TDEFL_COMPUTE_ADLER32 | tdefl_create_comp_flags_from_zip_params(level, window_bits, strategy);
2047 Если (!pStream)
2047   Возвращает MZ_STREAM_ERROR
2048 Если ((method != MZ_DEFLATED) || ((mem_level < 1) || (mem_level > 9)) || ((window_bits != MZ_DEFAULT_WINDOW_BITS) && (-window_bits != MZ_DEFAULT_WINDOW_BITS)))
2051   Возвращает MZ_PARAM_ERROR
2053 Записывает в pStream->data_type значение 0
2054 Записывает в pStream->adler значение MZ_ADLER32_INIT
2055 Записывает в pStream->msg значение NULL
2056 Записывает в pStream->reserved значение 0
2057 Записывает в pStream->total_in значение 0
2058 Записывает в pStream->total_out значение 0
2059 Если (!pStream->zalloc)
2059   Записывает в pStream->zalloc значение def_alloc_func
2060 Если (!pStream->zfree)
2060   Записывает в pStream->zfree значение def_free_func
2062 Записывает в pComp значение (tdefl_compressor *)pStream->zalloc(pStream->opaque, 1, sizeof(tdefl_compressor))
2064 Если (!pComp)
2064   Возвращает MZ_MEM_ERROR
2066 Записывает в pStream->state значение (struct mz_internal_state *)pComp
2068 Если (tdefl_init(pComp, NULL, NULL, comp_flags) != TDEFL_STATUS_OKAY)
2069   Вызывает mz_deflateEnd(pStream)
2070   Возвращает MZ_PARAM_ERROR
2073 Возвращает MZ_OK
```

<a id="sym-2080990"></a>

## tinyexr::miniz::mz_deflateReset

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2076 · function

```
int tinyexr::miniz::mz_deflateReset(mz_streamp pStream)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

AST · строки 2076–2084

```
2077 Если ((!pStream) || (!pStream->state) || (!pStream->zalloc) || (!pStream->zfree))
2079   Возвращает MZ_STREAM_ERROR
2080 Записывает в pStream->total_in значение pStream->total_out = 0
2081 Вызывает tdefl_init((tdefl_compressor *)pStream->state, NULL, NULL, ((tdefl_compressor *)pStream->state)->m_flags)
2083 Возвращает MZ_OK
```

<a id="sym-2080991"></a>

## tinyexr::miniz::mz_deflate

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2086 · function

```
int tinyexr::miniz::mz_deflate(mz_streamp pStream,int flush)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

AST · строки 2086–2137

```
2087 Объявляет — size_t in_bytes, out_bytes;
2088 Объявляет — mz_ulong orig_total_in, orig_total_out;
2089 Объявляет — int mz_status = MZ_OK;
2091 Если ((!pStream) || (!pStream->state) || (flush < 0) || (flush > MZ_FINISH) || (!pStream->next_out))
2093   Возвращает MZ_STREAM_ERROR
2094 Если (!pStream->avail_out)
2094   Возвращает MZ_BUF_ERROR
2096 Если (flush == MZ_PARTIAL_FLUSH)
2096   Записывает в flush значение MZ_SYNC_FLUSH
2098 Если (((tdefl_compressor *)pStream->state)->m_prev_return_status == TDEFL_STATUS_DONE)
2100   Возвращает (flush == MZ_FINISH) ? MZ_STREAM_END : MZ_BUF_ERROR
2102 Записывает в orig_total_in значение pStream->total_in
2103 Записывает в orig_total_out значение pStream->total_out
2104 Цикл — for (;;)
2105   Объявляет — tdefl_status defl_status;
2106   Записывает в in_bytes значение pStream->avail_in
2107   Записывает в out_bytes значение pStream->avail_out
2109   Записывает в defl_status значение tdefl_compress((tdefl_compressor *)pStream->state, pStream->next_in, &in_bytes, pStream->next_out, &out_bytes, (tdefl_flush)flush)
2112   Обновляет pStream->next_in операцией += с (mz_uint)in_bytes
2113   Обновляет pStream->avail_in операцией -= с (mz_uint)in_bytes
2114   Обновляет pStream->total_in операцией += с (mz_uint)in_bytes
2115   Записывает в pStream->adler значение tdefl_get_adler32((tdefl_compressor *)pStream->state)
2117   Обновляет pStream->next_out операцией += с (mz_uint)out_bytes
2118   Обновляет pStream->avail_out операцией -= с (mz_uint)out_bytes
2119   Обновляет pStream->total_out операцией += с (mz_uint)out_bytes
2121   Если (defl_status < 0)
2122     Записывает в mz_status значение MZ_STREAM_ERROR
2123     Выходит из ближайшего цикла или switch — break;
2124   Иначе
2124     Если (defl_status == TDEFL_STATUS_DONE)
2125       Записывает в mz_status значение MZ_STREAM_END
2126       Выходит из ближайшего цикла или switch — break;
2127     Иначе
2127       Если (!pStream->avail_out)
2128         Выходит из ближайшего цикла или switch — break;
2129       Иначе
2129         Если ((!pStream->avail_in) && (flush != MZ_FINISH))
2130           Если ((flush) || (pStream->total_in != orig_total_in) || (pStream->total_out != orig_total_out))
2132             Выходит из ближайшего цикла или switch — break;
2133           Возвращает MZ_BUF_ERROR
2136 Возвращает mz_status
```

<a id="sym-2080992"></a>

## tinyexr::miniz::mz_deflateEnd

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2139 · function

```
int tinyexr::miniz::mz_deflateEnd(mz_streamp pStream)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

AST · строки 2139–2146

```
2140 Если (!pStream)
2140   Возвращает MZ_STREAM_ERROR
2141 Если (pStream->state)
2142   Вызывает pStream->zfree(pStream->opaque, pStream->state)
2143   Записывает в pStream->state значение NULL
2145 Возвращает MZ_OK
```

<a id="sym-2080993"></a>

## tinyexr::miniz::mz_deflateBound

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2148 · function

```
mz_ulong tinyexr::miniz::mz_deflateBound(mz_streamp pStream,mz_ulong source_len)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

AST · строки 2148–2154

```
2149 Операция — (void)pStream
2152 Возвращает MZ_MAX(128 + (source_len * 110) / 100, 128 + source_len + ((source_len / (31 * 1024)) + 1) * 5)
```

<a id="sym-2080994"></a>

## tinyexr::miniz::mz_compress2

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2156 · function

```
int tinyexr::miniz::mz_compress2(unsigned char * pDest,mz_ulong * pDest_len,const unsigned char * pSource,mz_ulong source_len,int level)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

AST · строки 2156–2181

```
2158 Объявляет — int status;
2159 Объявляет — mz_stream stream;
2160 Вызывает memset(&stream, 0, sizeof(stream))
2163 Если ((source_len | *pDest_len) > 0xFFFFFFFFU)
2163   Возвращает MZ_PARAM_ERROR
2165 Записывает в stream.next_in значение pSource
2166 Записывает в stream.avail_in значение (mz_uint32)source_len
2167 Записывает в stream.next_out значение pDest
2168 Записывает в stream.avail_out значение (mz_uint32)*pDest_len
2170 Записывает в status значение mz_deflateInit(&stream, level)
2171 Если (status != MZ_OK)
2171   Возвращает status
2173 Записывает в status значение mz_deflate(&stream, MZ_FINISH)
2174 Если (status != MZ_STREAM_END)
2175   Вызывает mz_deflateEnd(&stream)
2176   Возвращает (status == MZ_OK) ? MZ_BUF_ERROR : status
2179 Записывает в *pDest_len значение stream.total_out
2180 Возвращает mz_deflateEnd(&stream)
```

<a id="sym-2080995"></a>

## tinyexr::miniz::mz_compress

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2183 · function

```
int tinyexr::miniz::mz_compress(unsigned char * pDest,mz_ulong * pDest_len,const unsigned char * pSource,mz_ulong source_len)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

Возвращает результат mz_compress2 с аргументами pDest, pDest_len, pSource, source_len, MZ_DEFAULT_COMPRESSION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2183–2187

```
2185 Возвращает mz_compress2(pDest, pDest_len, pSource, source_len, MZ_DEFAULT_COMPRESSION)
```

<a id="sym-2080996"></a>

## tinyexr::miniz::mz_compressBound

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2189 · function

```
mz_ulong tinyexr::miniz::mz_compressBound(mz_ulong source_len)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

Возвращает результат mz_deflateBound с аргументами NULL, source_len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2189–2191

```
2190 Возвращает mz_deflateBound(NULL, source_len)
```

<a id="sym-2080997"></a>

## tinyexr::miniz::mz_inflateInit2

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2201 · function

```
int tinyexr::miniz::mz_inflateInit2(mz_streamp pStream,int window_bits)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

AST · строки 2201–2232

```
2202 Объявляет — inflate_state *pDecomp;
2203 Если (!pStream)
2203   Возвращает MZ_STREAM_ERROR
2204 Если ((window_bits != MZ_DEFAULT_WINDOW_BITS) && (-window_bits != MZ_DEFAULT_WINDOW_BITS))
2206   Возвращает MZ_PARAM_ERROR
2208 Записывает в pStream->data_type значение 0
2209 Записывает в pStream->adler значение 0
2210 Записывает в pStream->msg значение NULL
2211 Записывает в pStream->total_in значение 0
2212 Записывает в pStream->total_out значение 0
2213 Записывает в pStream->reserved значение 0
2214 Если (!pStream->zalloc)
2214   Записывает в pStream->zalloc значение def_alloc_func
2215 Если (!pStream->zfree)
2215   Записывает в pStream->zfree значение def_free_func
2217 Записывает в pDecomp значение (inflate_state *)pStream->zalloc(pStream->opaque, 1, sizeof(inflate_state))
2219 Если (!pDecomp)
2219   Возвращает MZ_MEM_ERROR
2221 Записывает в pStream->state значение (struct mz_internal_state *)pDecomp
2223 Вызывает tinfl_init(&pDecomp->m_decomp)
2224 Записывает в pDecomp->m_dict_ofs значение 0
2225 Записывает в pDecomp->m_dict_avail значение 0
2226 Записывает в pDecomp->m_last_status значение TINFL_STATUS_NEEDS_MORE_INPUT
2227 Записывает в pDecomp->m_first_call значение 1
2228 Записывает в pDecomp->m_has_flushed значение 0
2229 Записывает в pDecomp->m_window_bits значение window_bits
2231 Возвращает MZ_OK
```

<a id="sym-2080998"></a>

## tinyexr::miniz::mz_inflateInit

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2234 · function

```
int tinyexr::miniz::mz_inflateInit(mz_streamp pStream)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

Возвращает результат mz_inflateInit2 с аргументами pStream, MZ_DEFAULT_WINDOW_BITS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2234–2236

```
2235 Возвращает mz_inflateInit2(pStream, MZ_DEFAULT_WINDOW_BITS)
```

<a id="sym-2080999"></a>

## tinyexr::miniz::mz_inflate

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2238 · function

```
int tinyexr::miniz::mz_inflate(mz_streamp pStream,int flush)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

AST · строки 2238–2353

```
2239 Объявляет — inflate_state *pState;
2240 Объявляет — mz_uint n, first_call, decomp_flags = TINFL_FLAG_COMPUTE_ADLER32;
2241 Объявляет — size_t in_bytes, out_bytes, orig_avail_in;
2242 Объявляет — tinfl_status status;
2244 Если ((!pStream) || (!pStream->state))
2244   Возвращает MZ_STREAM_ERROR
2245 Если (flush == MZ_PARTIAL_FLUSH)
2245   Записывает в flush значение MZ_SYNC_FLUSH
2246 Если ((flush) && (flush != MZ_SYNC_FLUSH) && (flush != MZ_FINISH))
2247   Возвращает MZ_STREAM_ERROR
2249 Записывает в pState значение (inflate_state *)pStream->state
2250 Если (pState->m_window_bits > 0)
2250   Обновляет decomp_flags операцией |= с TINFL_FLAG_PARSE_ZLIB_HEADER
2251 Записывает в orig_avail_in значение pStream->avail_in
2253 Записывает в first_call значение pState->m_first_call
2254 Записывает в pState->m_first_call значение 0
2255 Если (pState->m_last_status < 0)
2255   Возвращает MZ_DATA_ERROR
2257 Если (pState->m_has_flushed && (flush != MZ_FINISH))
2257   Возвращает MZ_STREAM_ERROR
2258 Обновляет pState->m_has_flushed операцией |= с (flush == MZ_FINISH)
2260 Если ((flush == MZ_FINISH) && (first_call))
2263   Обновляет decomp_flags операцией |= с TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF
2264   Записывает в in_bytes значение pStream->avail_in
2265   Записывает в out_bytes значение pStream->avail_out
2266   Записывает в status значение tinfl_decompress(&pState->m_decomp, pStream->next_in, &in_bytes, pStream->next_out, pStream->next_out, &out_bytes, decomp_flags)
2269   Записывает в pState->m_last_status значение status
2270   Обновляет pStream->next_in операцией += с (mz_uint)in_bytes
2271   Обновляет pStream->avail_in операцией -= с (mz_uint)in_bytes
2272   Обновляет pStream->total_in операцией += с (mz_uint)in_bytes
2273   Записывает в pStream->adler значение tinfl_get_adler32(&pState->m_decomp)
2274   Обновляет pStream->next_out операцией += с (mz_uint)out_bytes
2275   Обновляет pStream->avail_out операцией -= с (mz_uint)out_bytes
2276   Обновляет pStream->total_out операцией += с (mz_uint)out_bytes
2278   Если (status < 0)
2279     Возвращает MZ_DATA_ERROR
2280   Иначе
2280     Если (status != TINFL_STATUS_DONE)
2281       Записывает в pState->m_last_status значение TINFL_STATUS_FAILED
2282       Возвращает MZ_BUF_ERROR
2284   Возвращает MZ_STREAM_END
2287 Если (flush != MZ_FINISH)
2287   Обновляет decomp_flags операцией |= с TINFL_FLAG_HAS_MORE_INPUT
2289 Если (pState->m_dict_avail)
2290   Записывает в n значение MZ_MIN(pState->m_dict_avail, pStream->avail_out)
2291   Вызывает memcpy(pStream->next_out, pState->m_dict + pState->m_dict_ofs, n)
2292   Обновляет pStream->next_out операцией += с n
2293   Обновляет pStream->avail_out операцией -= с n
2294   Обновляет pStream->total_out операцией += с n
2295   Обновляет pState->m_dict_avail операцией -= с n
2296   Записывает в pState->m_dict_ofs значение (pState->m_dict_ofs + n) & (TINFL_LZ_DICT_SIZE - 1)
2297   Возвращает ((pState->m_last_status == TINFL_STATUS_DONE) && (!pState->m_dict_avail)) ? MZ_STREAM_END : MZ_OK
2303 Цикл — for (;;)
2304   Записывает в in_bytes значение pStream->avail_in
2305   Записывает в out_bytes значение TINFL_LZ_DICT_SIZE - pState->m_dict_ofs
2307   Записывает в status значение tinfl_decompress( &pState->m_decomp, pStream->next_in, &in_bytes, pState->m_dict, pState->m_dict + pState->m_dict_ofs, &out_bytes, decomp_flags)
2310   Записывает в pState->m_last_status значение status
2312   Обновляет pStream->next_in операцией += с (mz_uint)in_bytes
2313   Обновляет pStream->avail_in операцией -= с (mz_uint)in_bytes
2314   Обновляет pStream->total_in операцией += с (mz_uint)in_bytes
2315   Записывает в pStream->adler значение tinfl_get_adler32(&pState->m_decomp)
2317   Записывает в pState->m_dict_avail значение (mz_uint)out_bytes
2319   Записывает в n значение MZ_MIN(pState->m_dict_avail, pStream->avail_out)
2320   Вызывает memcpy(pStream->next_out, pState->m_dict + pState->m_dict_ofs, n)
2321   Обновляет pStream->next_out операцией += с n
2322   Обновляет pStream->avail_out операцией -= с n
2323   Обновляет pStream->total_out операцией += с n
2324   Обновляет pState->m_dict_avail операцией -= с n
2325   Записывает в pState->m_dict_ofs значение (pState->m_dict_ofs + n) & (TINFL_LZ_DICT_SIZE - 1)
2327   Если (status < 0)
2328     Возвращает MZ_DATA_ERROR
2331   Иначе
2331     Если ((status == TINFL_STATUS_NEEDS_MORE_INPUT) && (!orig_avail_in))
2332       Возвращает MZ_BUF_ERROR
2335     Иначе
2335       Если (flush == MZ_FINISH)
2338         Если (status == TINFL_STATUS_DONE)
2339           Возвращает pState->m_dict_avail ? MZ_BUF_ERROR : MZ_STREAM_END
2343         Иначе
2343           Если (!pStream->avail_out)
2344             Возвращает MZ_BUF_ERROR
2345       Иначе
2345         Если ((status == TINFL_STATUS_DONE) || (!pStream->avail_in) || (!pStream->avail_out) || (pState->m_dict_avail))
2347           Выходит из ближайшего цикла или switch — break;
2350 Возвращает ((status == TINFL_STATUS_DONE) && (!pState->m_dict_avail)) ? MZ_STREAM_END : MZ_OK
```

<a id="sym-2081000"></a>

## tinyexr::miniz::mz_inflateEnd

Source/ThirdParty/astcenc/4.2.0/Source/tinyexr.h, строка 2355 · function

```
int tinyexr::miniz::mz_inflateEnd(mz_streamp pStream)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef TINYEXR_IMPLEMENTATION
#ifndef TINYEXR_IMPLEMENTATION_DEIFNED
#if TINYEXR_USE_MINIZ
#ifndef MINIZ_HEADER_FILE_ONLY
#ifndef MINIZ_NO_ZLIB_APIS
```

AST · строки 2355–2362

```
2356 Если (!pStream)
2356   Возвращает MZ_STREAM_ERROR
2357 Если (pStream->state)
2358   Вызывает pStream->zfree(pStream->opaque, pStream->state)
2359   Записывает в pStream->state значение NULL
2361 Возвращает MZ_OK
```

