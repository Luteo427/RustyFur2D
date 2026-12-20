# Записи 2067001–2068000

[По модулям](README.md) · [Предыдущий том](symbols-2067.md) · [Следующий том](symbols-2069.md)

<a id="sym-2067001"></a>

## absl::crc_internal::V128_Extract64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 190 · function

```
uint64_t absl::crc_internal::V128_Extract64(const V128 l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

AST · строки 190–192

```
191 Возвращает static_cast<uint64_t>(_mm_extract_epi64(l, imm))
```

<a id="sym-2067002"></a>

## absl::crc_internal::V128_Low64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 194 · function

```
int64_t absl::crc_internal::V128_Low64(const V128 l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_cvtsi128_si64 с аргументами l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает _mm_cvtsi128_si64(l)
```

<a id="sym-2067003"></a>

## absl::crc_internal::V128_Add64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 196 · function

```
V128 absl::crc_internal::V128_Add64(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD)
```

Возвращает результат _mm_add_epi64 с аргументами l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–198

```
197 Возвращает _mm_add_epi64(l, r)
```

<a id="sym-2067004"></a>

## absl::crc_internal::CRC32_u8

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 202 · function

```
uint32_t absl::crc_internal::CRC32_u8(uint32_t crc,uint8_t v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

Возвращает результат __crc32cb с аргументами crc, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает __crc32cb(crc, v)
```

<a id="sym-2067005"></a>

## absl::crc_internal::CRC32_u16

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 204 · function

```
uint32_t absl::crc_internal::CRC32_u16(uint32_t crc,uint16_t v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

Возвращает результат __crc32ch с аргументами crc, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–206

```
205 Возвращает __crc32ch(crc, v)
```

<a id="sym-2067006"></a>

## absl::crc_internal::CRC32_u32

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 208 · function

```
uint32_t absl::crc_internal::CRC32_u32(uint32_t crc,uint32_t v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

Возвращает результат __crc32cw с аргументами crc, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–210

```
209 Возвращает __crc32cw(crc, v)
```

<a id="sym-2067007"></a>

## absl::crc_internal::CRC32_u64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 212 · function

```
uint32_t absl::crc_internal::CRC32_u64(uint32_t crc,uint64_t v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

Возвращает результат __crc32cd с аргументами crc, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–214

```
213 Возвращает __crc32cd(crc, v)
```

<a id="sym-2067008"></a>

## absl::crc_internal::V128_Load

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 216 · function

```
V128 absl::crc_internal::V128_Load(const V128 * src)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

AST · строки 216–218

```
217 Возвращает vld1q_u64(reinterpret_cast<const uint64_t*>(src))
```

<a id="sym-2067009"></a>

## absl::crc_internal::V128_LoadU

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 220 · function

```
V128 absl::crc_internal::V128_LoadU(const V128 * src)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

AST · строки 220–222

```
221 Возвращает vld1q_u64(reinterpret_cast<const uint64_t*>(src))
```

<a id="sym-2067010"></a>

## absl::crc_internal::V128_Store

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 224 · function

```
void absl::crc_internal::V128_Store(V128 * dst,V128 data)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

AST · строки 224–226

```
225 Вызывает vst1q_u64(reinterpret_cast<uint64_t*>(dst), data)
```

<a id="sym-2067011"></a>

## absl::crc_internal::V128_PMulHi

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 232 · function

```
V128 absl::crc_internal::V128_PMulHi(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

AST · строки 232–238

```
233 Объявляет — uint64x2_t res;
234 Операция — __asm__ __volatile__("pmull2 %0.1q, %1.2d, %2.2d \n\t" : "=w"(res) : "w"(l), "w"(r))
237 Возвращает res
```

<a id="sym-2067012"></a>

## absl::crc_internal::V128_PMulLow

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 242 · function

```
V128 absl::crc_internal::V128_PMulLow(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

AST · строки 242–248

```
243 Объявляет — uint64x2_t res;
244 Операция — __asm__ __volatile__("pmull %0.1q, %1.1d, %2.1d \n\t" : "=w"(res) : "w"(l), "w"(r))
247 Возвращает res
```

<a id="sym-2067013"></a>

## absl::crc_internal::V128_PMul01

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 250 · function

```
V128 absl::crc_internal::V128_PMul01(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

AST · строки 250–254

```
251 Возвращает reinterpret_cast<V128>(vmull_p64( reinterpret_cast<poly64_t>(vget_high_p64(vreinterpretq_p64_u64(l))), reinterpret_cast<poly64_t>(vget_low_p64(vreinterpretq_p64_u64(r)))))
```

<a id="sym-2067014"></a>

## absl::crc_internal::V128_PMul10

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 256 · function

```
V128 absl::crc_internal::V128_PMul10(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

AST · строки 256–260

```
257 Возвращает reinterpret_cast<V128>(vmull_p64( reinterpret_cast<poly64_t>(vget_low_p64(vreinterpretq_p64_u64(l))), reinterpret_cast<poly64_t>(vget_high_p64(vreinterpretq_p64_u64(r)))))
```

<a id="sym-2067015"></a>

## absl::crc_internal::V128_Xor

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 262 · function

```
V128 absl::crc_internal::V128_Xor(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

Возвращает результат veorq_u64 с аргументами l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает veorq_u64(l, r)
```

<a id="sym-2067016"></a>

## absl::crc_internal::V128_And

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 264 · function

```
V128 absl::crc_internal::V128_And(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

Возвращает результат vandq_u64 с аргументами l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает vandq_u64(l, r)
```

<a id="sym-2067017"></a>

## absl::crc_internal::V128_From64WithZeroFill

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 266 · function

```
V128 absl::crc_internal::V128_From64WithZeroFill(const uint64_t r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

AST · строки 266–269

```
267 Объявляет — constexpr uint64x2_t kZero = {0, 0};
268 Возвращает vsetq_lane_u64(r, kZero, 0)
```

<a id="sym-2067018"></a>

## absl::crc_internal::V128_ShiftRight

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 273 · function

```
V128 absl::crc_internal::V128_ShiftRight(const V128 l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

AST · строки 273–276

```
274 Возвращает vreinterpretq_u64_s8( vextq_s8(vreinterpretq_s8_u64(l), vdupq_n_s8(0), imm))
```

<a id="sym-2067019"></a>

## absl::crc_internal::V128_Extract32

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 279 · function

```
int absl::crc_internal::V128_Extract32(const V128 l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

AST · строки 279–281

```
280 Возвращает vgetq_lane_s32(vreinterpretq_s32_u64(l), imm)
```

<a id="sym-2067020"></a>

## absl::crc_internal::V128_Extract64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 284 · function

```
uint64_t absl::crc_internal::V128_Extract64(const V128 l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

Возвращает результат vgetq_lane_u64 с аргументами l, imm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–286

```
285 Возвращает vgetq_lane_u64(l, imm)
```

<a id="sym-2067021"></a>

## absl::crc_internal::V128_Low64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 288 · function

```
int64_t absl::crc_internal::V128_Low64(const V128 l)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

AST · строки 288–290

```
289 Возвращает vgetq_lane_s64(vreinterpretq_s64_u64(l), 0)
```

<a id="sym-2067022"></a>

## absl::crc_internal::V128_Add64

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32_x86_arm_combined_simd.h, строка 292 · function

```
V128 absl::crc_internal::V128_Add64(const V128 l,const V128 r)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_CRC_INTERNAL_CRC32_X86_ARM_COMBINED_SIMD_H_
#if defined(ABSL_CRC_INTERNAL_HAVE_X86_SIMD) → #elif defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD)
```

Возвращает результат vaddq_u64 с аргументами l, r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает vaddq_u64(l, r)
```

<a id="sym-2067023"></a>

## absl::crc_internal::UnextendCrc32cByZeroes

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32c.h, строка 33 · prototype

```
crc32c_t absl::crc_internal::UnextendCrc32cByZeroes(crc32c_t initial_crc,size_t length)
```

Комментарий исходника

```
Modifies a CRC32 value by removing `length` bytes with a value of 0 from
the end of the string.

This is the inverse operation of ExtendCrc32cByZeroes().

This operation has a runtime cost of O(log(`length`))

Internal implementation detail, exposed for testing only.
```

<a id="sym-2067024"></a>

## absl::crc_internal::ExtendCrc32cInline

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc32c_inline.h, строка 31 · function

```
bool absl::crc_internal::ExtendCrc32cInline(uint32_t * crc,const char * p,size_t n)
```

AST · строки 31–66

```
32 Ветка препроцессора — #if defined(ABSL_CRC_INTERNAL_HAVE_ARM_SIMD) || \
34   Объявляет — constexpr uint32_t kCrc32Xor = 0xffffffffU;
35   Обновляет *crc операцией ^= с kCrc32Xor
36   Если (n & 1)
37     Записывает в *crc значение CRC32_u8(*crc, static_cast<uint8_t>(*p))
38     Операция — n--
39     Операция — p++
41   Если (n & 2)
42     Записывает в *crc значение CRC32_u16(*crc, absl::little_endian::Load16(p))
43     Обновляет n операцией -= с 2
44     Обновляет p операцией += с 2
46   Если (n & 4)
47     Записывает в *crc значение CRC32_u32(*crc, absl::little_endian::Load32(p))
48     Обновляет n операцией -= с 4
49     Обновляет p операцией += с 4
51   Цикл с условием — while (n)
52     Записывает в *crc значение CRC32_u64(*crc, absl::little_endian::Load64(p))
53     Обновляет n операцией -= с 8
54     Обновляет p операцией += с 8
56   Обновляет *crc операцией ^= с kCrc32Xor
57   Возвращает true
58   Ветка препроцессора — #else
60     Вызывает static_cast<void>(crc)
61     Вызывает static_cast<void>(p)
62     Вызывает static_cast<void>(n)
63     Возвращает false
```

<a id="sym-2067025"></a>

## absl::crc_internal::CrcCordState::CrcCordState

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 44 · prototype

```
absl::crc_internal::CrcCordState::CrcCordState()
```

Комментарий исходника

```
Constructors.
```

<a id="sym-2067026"></a>

## absl::crc_internal::CrcCordState::CrcCordState

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 45 · prototype

```
absl::crc_internal::CrcCordState::CrcCordState(const CrcCordState &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067027"></a>

## absl::crc_internal::CrcCordState::CrcCordState

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 46 · prototype

```
absl::crc_internal::CrcCordState::CrcCordState(CrcCordState &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067028"></a>

## absl::crc_internal::CrcCordState::~CrcCordState

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 49 · prototype

```
absl::crc_internal::CrcCordState::~CrcCordState()
```

Комментарий исходника

```
Destructor. Atomically unreferences the data.
```

<a id="sym-2067029"></a>

## absl::crc_internal::CrcCordState::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 52 · prototype

```
CrcCordState & absl::crc_internal::CrcCordState::operator =(const CrcCordState &)
```

Комментарий исходника

```
Copy and move operators.
```

<a id="sym-2067030"></a>

## absl::crc_internal::CrcCordState::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 53 · prototype

```
CrcCordState & absl::crc_internal::CrcCordState::operator =(CrcCordState &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067031"></a>

## absl::crc_internal::CrcCordState::PrefixCrc::PrefixCrc

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 57 · prototype

```
absl::crc_internal::CrcCordState::PrefixCrc::PrefixCrc()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067032"></a>

## absl::crc_internal::CrcCordState::PrefixCrc::PrefixCrc

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 58 · function

```
absl::crc_internal::CrcCordState::PrefixCrc::PrefixCrc(size_t length_arg,absl::crc32c_t crc_arg)
```

AST · строки 58–59

```
59 Инициализирует — : length(length_arg), crc(crc_arg)
59 Пустое тело функции.
```

<a id="sym-2067033"></a>

## absl::crc_internal::CrcCordState::rep

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 90 · function

```
const Rep & absl::crc_internal::CrcCordState::rep() const
```

Границы Ctags · строки 90–90

```
90 Возвращает refcounted_rep_->rep
```

<a id="sym-2067034"></a>

## absl::crc_internal::CrcCordState::mutable_rep

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 96 · function

```
Rep * absl::crc_internal::CrcCordState::mutable_rep()
```

AST · строки 96–104

```
97 Если (refcounted_rep_->count.load(std::memory_order_acquire) != 1)
98   Объявляет — RefcountedRep* copy = new RefcountedRep;
99   Записывает в copy->rep значение refcounted_rep_->rep
100   Вызывает Unref(refcounted_rep_)
101   Записывает в refcounted_rep_ значение copy
103 Возвращает &refcounted_rep_->rep
```

<a id="sym-2067035"></a>

## absl::crc_internal::CrcCordState::Checksum

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 107 · prototype

```
absl::crc32c_t absl::crc_internal::CrcCordState::Checksum() const
```

Комментарий исходника

```
Returns the CRC32C of the entire Cord.
```

<a id="sym-2067036"></a>

## absl::crc_internal::CrcCordState::IsNormalized

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 110 · function

```
bool absl::crc_internal::CrcCordState::IsNormalized() const
```

AST · строки 110–110

```
110 Возвращает rep().removed_prefix.length == 0
```

<a id="sym-2067037"></a>

## absl::crc_internal::CrcCordState::Normalize

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 114 · prototype

```
void absl::crc_internal::CrcCordState::Normalize()
```

Комментарий исходника

```
Normalizes the chunked CRC32C checksum cache by subtracting any removed
prefix from the chunks.
```

<a id="sym-2067038"></a>

## absl::crc_internal::CrcCordState::NumChunks

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 117 · function

```
size_t absl::crc_internal::CrcCordState::NumChunks() const
```

AST · строки 117–117

```
117 Возвращает rep().prefix_crc.size()
```

<a id="sym-2067039"></a>

## absl::crc_internal::CrcCordState::NormalizedPrefixCrcAtNthChunk

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 120 · prototype

```
PrefixCrc absl::crc_internal::CrcCordState::NormalizedPrefixCrcAtNthChunk(size_t n) const
```

Комментарий исходника

```
Helper that returns the (length, crc) of the `n`-th cached chunked.
```

<a id="sym-2067040"></a>

## absl::crc_internal::CrcCordState::Poison

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 124 · prototype

```
void absl::crc_internal::CrcCordState::Poison()
```

Комментарий исходника

```
Poisons all chunks to so that Checksum() will likely be incorrect with high
probability.
```

<a id="sym-2067041"></a>

## absl::crc_internal::CrcCordState::RefSharedEmptyRep

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 138 · prototype

```
RefcountedRep * absl::crc_internal::CrcCordState::RefSharedEmptyRep()
```

Комментарий исходника

```
Adds a reference to the shared global empty `RefcountedRep`, and returns a
pointer to the `RefcountedRep`. This is an optimization to avoid unneeded
allocations when the allocation is unlikely to ever be used. The returned
pointer can be `Unref()`ed when it is no longer needed.  Since the returned
instance will always have a reference counter greater than 1, attempts to
modify it (by calling `mutable_rep()`) will create a new unshared copy.
```

<a id="sym-2067042"></a>

## absl::crc_internal::CrcCordState::Ref

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 140 · function

```
void absl::crc_internal::CrcCordState::Ref(RefcountedRep * r)
```

AST · строки 140–143

```
141 Вызывает assert(r != nullptr)
142 Вызывает r->count.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-2067043"></a>

## absl::crc_internal::CrcCordState::Unref

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_cord_state.h, строка 145 · function

```
void absl::crc_internal::CrcCordState::Unref(RefcountedRep * r)
```

AST · строки 145–150

```
146 Вызывает assert(r != nullptr)
147 Если (r->count.fetch_sub(1, std::memory_order_acq_rel) == 1)
148   Операция — delete r
```

<a id="sym-2067044"></a>

## absl::crc_internal::CRCImpl::CRCImpl

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 67 · prototype

```
absl::crc_internal::CRCImpl::CRCImpl()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067045"></a>

## absl::crc_internal::CRCImpl::~CRCImpl

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 68 · prototype

```
absl::crc_internal::CRCImpl::~CRCImpl()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067046"></a>

## absl::crc_internal::CRCImpl::NewInternal

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 71 · prototype

```
CRCImpl * absl::crc_internal::CRCImpl::NewInternal()
```

Комментарий исходника

```
The internal version of CRC::New().
```

<a id="sym-2067047"></a>

## absl::crc_internal::CRCImpl::FillWordTable

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 76 · prototype

```
void absl::crc_internal::CRCImpl::FillWordTable(uint32_t poly,uint32_t last,int word_size,Uint32By256 * t)
```

Комментарий исходника

```
Fill in a table for updating a CRC by one word of 'word_size' bytes
[last_lo, last_hi] contains the answer if the last bit in the word
is set.
```

<a id="sym-2067048"></a>

## absl::crc_internal::CRCImpl::FillZeroesTable

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 85 · prototype

```
int absl::crc_internal::CRCImpl::FillZeroesTable(uint32_t poly,Uint32By256 * t)
```

Комментарий исходника

```
Build the table for extending by zeroes, returning the number of entries.
For a in {1, 2, ..., ZEROES_BASE-1}, b in {0, 1, 2, 3, ...},
entry j=a-1+(ZEROES_BASE-1)*b
contains a polynomial Pi such that multiplying
a CRC by Pi mod P, where P is the CRC polynomial, is equivalent to
appending a*2**(ZEROES_BASE_LG*b) zero bytes to the original string.
```

<a id="sym-2067049"></a>

## absl::crc_internal::CRCImpl::InitTables

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 87 · prototype

```
void absl::crc_internal::CRCImpl::InitTables()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067050"></a>

## absl::crc_internal::CRCImpl::CRCImpl

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 90 · prototype

```
absl::crc_internal::CRCImpl::CRCImpl(const CRCImpl &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067051"></a>

## absl::crc_internal::CRCImpl::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 91 · prototype

```
CRCImpl & absl::crc_internal::CRCImpl::operator =(const CRCImpl &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067052"></a>

## absl::crc_internal::CRC32::CRC32

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 97 · prototype

```
absl::crc_internal::CRC32::CRC32()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067053"></a>

## absl::crc_internal::CRC32::~CRC32

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 98 · prototype

```
absl::crc_internal::CRC32::~CRC32()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067054"></a>

## absl::crc_internal::CRC32::Extend

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 100 · prototype

```
void absl::crc_internal::CRC32::Extend(uint32_t * crc,const void * bytes,size_t length) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067055"></a>

## absl::crc_internal::CRC32::ExtendByZeroes

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 101 · prototype

```
void absl::crc_internal::CRC32::ExtendByZeroes(uint32_t * crc,size_t length) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067056"></a>

## absl::crc_internal::CRC32::Scramble

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 102 · prototype

```
void absl::crc_internal::CRC32::Scramble(uint32_t * crc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067057"></a>

## absl::crc_internal::CRC32::Unscramble

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 103 · prototype

```
void absl::crc_internal::CRC32::Unscramble(uint32_t * crc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067058"></a>

## absl::crc_internal::CRC32::UnextendByZeroes

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 104 · prototype

```
void absl::crc_internal::CRC32::UnextendByZeroes(uint32_t * crc,size_t length) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067059"></a>

## absl::crc_internal::CRC32::InitTables

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 106 · prototype

```
void absl::crc_internal::CRC32::InitTables()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067060"></a>

## absl::crc_internal::CRC32::ExtendByZeroesImpl

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 119 · prototype

```
void absl::crc_internal::CRC32::ExtendByZeroesImpl(uint32_t * crc,size_t length,const uint32_t zeroes_table[256],const uint32_t poly_table[256])
```

Комментарий исходника

```
Common implementation guts for ExtendByZeroes and UnextendByZeroes().

zeroes_table is a table as returned by FillZeroesTable(), containing
polynomials representing CRCs of strings-of-zeros of various lengths,
and which can be combined by polynomial multiplication.  poly_table is
a table of CRC byte extension values.  These tables are determined by
the generator polynomial.

These will be set to reverse_zeroes_ and reverse_table0_ for Unextend, and
CRC32::zeroes_ and CRC32::table0_ for Extend.
```

<a id="sym-2067061"></a>

## absl::crc_internal::CRC32::CRC32

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 134 · prototype

```
absl::crc_internal::CRC32::CRC32(const CRC32 &)
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067062"></a>

## absl::crc_internal::CRC32::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 135 · prototype

```
CRC32 & absl::crc_internal::CRC32::operator =(const CRC32 &)
```

Явное объявление · строки 135–135

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067063"></a>

## absl::crc_internal::MaskOfLength

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 143 · function

```
T absl::crc_internal::MaskOfLength(int len)
```

AST · строки 143–147

```
146 Возвращает (T(2) << (len - 1)) - 1
```

<a id="sym-2067064"></a>

## absl::crc_internal::RotateRight

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 152 · function

```
T absl::crc_internal::RotateRight(T in,int width,int r)
```

AST · строки 152–154

```
153 Возвращает (in << (width - r)) | ((in >> r) & MaskOfLength<T>(width - r))
```

<a id="sym-2067065"></a>

## absl::crc_internal::RoundUp

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 159 · function

```
const uint8_t * absl::crc_internal::RoundUp(const uint8_t * p)
```

AST · строки 159–164

```
160 Операция — static_assert((alignment & (alignment - 1)) == 0, "alignment is not 2^n");
161 Объявляет — constexpr uintptr_t mask = alignment - 1;
162 Объявляет — const uintptr_t as_uintptr = reinterpret_cast<uintptr_t>(p);
163 Возвращает reinterpret_cast<const uint8_t*>((as_uintptr + mask) & ~mask)
```

<a id="sym-2067066"></a>

## absl::crc_internal::TryNewCRC32AcceleratedX86ARMCombined

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 168 · prototype

```
CRCImpl * absl::crc_internal::TryNewCRC32AcceleratedX86ARMCombined()
```

Комментарий исходника

```
Return a newly created CRC32AcceleratedX86ARMCombined if we can use Intel's
or ARM's CRC acceleration for a given polynomial.  Return nullptr otherwise.
```

<a id="sym-2067067"></a>

## absl::crc_internal::NewCRC32AcceleratedX86ARMCombinedAll

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_internal.h, строка 171 · prototype

```
std::vector<std::unique_ptr<CRCImpl>> absl::crc_internal::NewCRC32AcceleratedX86ARMCombinedAll()
```

Комментарий исходника

```
Return all possible hardware accelerated implementations. For testing only.
```

<a id="sym-2067068"></a>

## absl::crc_internal::CrcMemcpyEngine::~CrcMemcpyEngine

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 40 · prototype

```
absl::crc_internal::CrcMemcpyEngine::~CrcMemcpyEngine()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067069"></a>

## absl::crc_internal::CrcMemcpyEngine::Compute

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 42 · prototype

```
crc32c_t absl::crc_internal::CrcMemcpyEngine::Compute(void * __restrict dst,const void * __restrict src,std::size_t length,crc32c_t initial_crc) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067070"></a>

## absl::crc_internal::CrcMemcpyEngine::CrcMemcpyEngine

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 46 · prototype

```
absl::crc_internal::CrcMemcpyEngine::CrcMemcpyEngine()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067071"></a>

## absl::crc_internal::CrcMemcpy::CrcAndCopy

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 51 · function

```
crc32c_t absl::crc_internal::CrcMemcpy::CrcAndCopy(void * __restrict dst,const void * __restrict src,std::size_t length,crc32c_t initial_crc=crc32c_t{0},bool non_temporal=false)
```

AST · строки 51–58

```
55 Объявляет — static const ArchSpecificEngines engines = GetArchSpecificEngines();
56 Объявляет — auto* engine = non_temporal ? engines.non_temporal : engines.temporal;
57 Возвращает engine->Compute(dst, src, length, initial_crc)
```

<a id="sym-2067072"></a>

## absl::crc_internal::CrcMemcpy::GetTestEngine

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 61 · prototype

```
std::unique_ptr<CrcMemcpyEngine> absl::crc_internal::CrcMemcpy::GetTestEngine(int vector,int integer)
```

Комментарий исходника

```
For testing only: get an architecture-specific engine for tests.
```

<a id="sym-2067073"></a>

## absl::crc_internal::CrcMemcpy::GetArchSpecificEngines

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 70 · prototype

```
ArchSpecificEngines absl::crc_internal::CrcMemcpy::GetArchSpecificEngines()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067074"></a>

## absl::crc_internal::FallbackCrcMemcpyEngine::FallbackCrcMemcpyEngine

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 76 · prototype

```
absl::crc_internal::FallbackCrcMemcpyEngine::FallbackCrcMemcpyEngine()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067075"></a>

## absl::crc_internal::FallbackCrcMemcpyEngine::FallbackCrcMemcpyEngine

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 77 · prototype

```
absl::crc_internal::FallbackCrcMemcpyEngine::FallbackCrcMemcpyEngine(const FallbackCrcMemcpyEngine &)
```

Явное объявление · строки 77–77

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067076"></a>

## absl::crc_internal::FallbackCrcMemcpyEngine::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 78 · prototype

```
FallbackCrcMemcpyEngine absl::crc_internal::FallbackCrcMemcpyEngine::operator =(const FallbackCrcMemcpyEngine &)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067077"></a>

## absl::crc_internal::FallbackCrcMemcpyEngine::Compute

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 80 · prototype

```
crc32c_t absl::crc_internal::FallbackCrcMemcpyEngine::Compute(void * __restrict dst,const void * __restrict src,std::size_t length,crc32c_t initial_crc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067078"></a>

## absl::crc_internal::CrcNonTemporalMemcpyEngine::CrcNonTemporalMemcpyEngine

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 87 · prototype

```
absl::crc_internal::CrcNonTemporalMemcpyEngine::CrcNonTemporalMemcpyEngine()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067079"></a>

## absl::crc_internal::CrcNonTemporalMemcpyEngine::CrcNonTemporalMemcpyEngine

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 88 · prototype

```
absl::crc_internal::CrcNonTemporalMemcpyEngine::CrcNonTemporalMemcpyEngine(const CrcNonTemporalMemcpyEngine &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067080"></a>

## absl::crc_internal::CrcNonTemporalMemcpyEngine::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 89 · prototype

```
CrcNonTemporalMemcpyEngine absl::crc_internal::CrcNonTemporalMemcpyEngine::operator =(const CrcNonTemporalMemcpyEngine &)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067081"></a>

## absl::crc_internal::CrcNonTemporalMemcpyEngine::Compute

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 92 · prototype

```
crc32c_t absl::crc_internal::CrcNonTemporalMemcpyEngine::Compute(void * __restrict dst,const void * __restrict src,std::size_t length,crc32c_t initial_crc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067082"></a>

## absl::crc_internal::CrcNonTemporalMemcpyAVXEngine::CrcNonTemporalMemcpyAVXEngine

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 99 · prototype

```
absl::crc_internal::CrcNonTemporalMemcpyAVXEngine::CrcNonTemporalMemcpyAVXEngine()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067083"></a>

## absl::crc_internal::CrcNonTemporalMemcpyAVXEngine::CrcNonTemporalMemcpyAVXEngine

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 100 · prototype

```
absl::crc_internal::CrcNonTemporalMemcpyAVXEngine::CrcNonTemporalMemcpyAVXEngine(const CrcNonTemporalMemcpyAVXEngine &)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067084"></a>

## absl::crc_internal::CrcNonTemporalMemcpyAVXEngine::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 101 · prototype

```
CrcNonTemporalMemcpyAVXEngine absl::crc_internal::CrcNonTemporalMemcpyAVXEngine::operator =(const CrcNonTemporalMemcpyAVXEngine &)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067085"></a>

## absl::crc_internal::CrcNonTemporalMemcpyAVXEngine::Compute

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 104 · prototype

```
crc32c_t absl::crc_internal::CrcNonTemporalMemcpyAVXEngine::Compute(void * __restrict dst,const void * __restrict src,std::size_t length,crc32c_t initial_crc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067086"></a>

## absl::crc_internal::Crc32CAndCopy

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/crc_memcpy.h, строка 111 · function

```
crc32c_t absl::crc_internal::Crc32CAndCopy(void * __restrict dst,const void * __restrict src,std::size_t length,crc32c_t initial_crc=crc32c_t{0},bool non_temporal=false)
```

Возвращает результат CrcMemcpy::CrcAndCopy с аргументами dst, src, length, initial_crc, non_temporal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–116

```
115 Возвращает CrcMemcpy::CrcAndCopy(dst, src, length, initial_crc, non_temporal)
```

<a id="sym-2067087"></a>

## _mm_sfence

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/non_temporal_arm_intrinsics.h, строка 30 · function

```
void _mm_sfence(void)
```

Передаёт управление __sync_synchronize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–32

```
31 Вызывает __sync_synchronize()
```

<a id="sym-2067088"></a>

## _mm_loadu_si128

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/non_temporal_arm_intrinsics.h, строка 45 · function

```
__m128i _mm_loadu_si128(const __m128i * p)
```

AST · строки 45–48

```
47 Возвращает vreinterpretq_m128i_s32(vld1q_s32((const int32_t *)p))
```

<a id="sym-2067089"></a>

## _mm_stream_si128

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/non_temporal_arm_intrinsics.h, строка 54 · function

```
void _mm_stream_si128(__m128i * p,__m128i a)
```

AST · строки 54–61

```
56 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_nontemporal_store)
57   Вызывает __builtin_nontemporal_store(a, p)
58   Ветка препроцессора — #else
59     Вызывает vst1q_s64((int64_t *)p, vreinterpretq_s64_m128i(a))
```

<a id="sym-2067090"></a>

## _mm_set_epi8

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/non_temporal_arm_intrinsics.h, строка 65 · function

```
__m128i _mm_set_epi8(signed char b15,signed char b14,signed char b13,signed char b12,signed char b11,signed char b10,signed char b9,signed char b8,signed char b7,signed char b6,signed char b5,signed char b4,signed char b3,signed char b2,signed char b1,signed char b0)
```

AST · строки 65–76

```
70 Объявляет — int8_t __attribute__((aligned(16))) data[16] = {(int8_t)b0, (int8_t)b1, (int8_t)b2, (int8_t)b3, (int8_t)b4, (int8_t)b5, (int8_t)b6, (int8_t)b7, (int8_t)b8, (int8_t)b9, (int8_t)b10, (int8_t)b11, (int8_t)b12, (int8_t)b13, (int8_t)b14, (int8_t)b15};
75 Возвращает (__m128i)vld1q_s8(data)
```

<a id="sym-2067091"></a>

## absl::crc_internal::non_temporal_store_memcpy

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/non_temporal_memcpy.h, строка 53 · function

```
void * absl::crc_internal::non_temporal_store_memcpy(void * __restrict dst,const void * __restrict src,size_t len)
```

AST · строки 53–112

```
55 Ветка препроцессора — #if defined(__SSE3__) || defined(__aarch64__) || \
60   Объявляет — uint8_t *d = reinterpret_cast<uint8_t *>(dst);
61   Объявляет — const uint8_t *s = reinterpret_cast<const uint8_t *>(src);
65   Если (reinterpret_cast<uintptr_t>(d) & (kCacheLineSize - 1))
66     Объявляет — uintptr_t bytes_before_alignment_boundary = kCacheLineSize - (reinterpret_cast<uintptr_t>(d) & (kCacheLineSize - 1));
69     Объявляет — size_t header_len = (std::min)(bytes_before_alignment_boundary, len);
70     Вызывает assert(bytes_before_alignment_boundary < kCacheLineSize)
71     Вызывает memcpy(d, s, header_len)
72     Обновляет d операцией += с header_len
73     Обновляет s операцией += с header_len
74     Обновляет len операцией -= с header_len
77   Если (len >= kCacheLineSize)
78     Вызывает _mm_sfence()
79     Объявляет — __m128i *dst_cacheline = reinterpret_cast<__m128i *>(d);
80     Объявляет — const __m128i *src_cacheline = reinterpret_cast<const __m128i *>(s);
81     Объявляет — constexpr int kOpsPerCacheLine = kCacheLineSize / sizeof(__m128i);
82     Объявляет — size_t loops = len / kCacheLineSize;
84     Цикл с условием — while (len >= kCacheLineSize)
85       Объявляет — __m128i temp1, temp2, temp3, temp4;
86       Записывает в temp1 значение _mm_lddqu_si128(src_cacheline + 0)
87       Записывает в temp2 значение _mm_lddqu_si128(src_cacheline + 1)
88       Записывает в temp3 значение _mm_lddqu_si128(src_cacheline + 2)
89       Записывает в temp4 значение _mm_lddqu_si128(src_cacheline + 3)
90       Вызывает _mm_stream_si128(dst_cacheline + 0, temp1)
91       Вызывает _mm_stream_si128(dst_cacheline + 1, temp2)
92       Вызывает _mm_stream_si128(dst_cacheline + 2, temp3)
93       Вызывает _mm_stream_si128(dst_cacheline + 3, temp4)
94       Обновляет src_cacheline операцией += с kOpsPerCacheLine
95       Обновляет dst_cacheline операцией += с kOpsPerCacheLine
96       Обновляет len операцией -= с kCacheLineSize
98     Обновляет d операцией += с loops * kCacheLineSize
99     Обновляет s операцией += с loops * kCacheLineSize
100     Вызывает _mm_sfence()
104   Если (len)
105     Вызывает memcpy(d, s, len)
107   Возвращает dst
108   Ветка препроцессора — #else
110     Возвращает memcpy(dst, src, len)
```

<a id="sym-2067092"></a>

## absl::crc_internal::non_temporal_store_memcpy_avx

Source/ThirdParty/abseil/20240722.0/include/absl/crc/internal/non_temporal_memcpy.h, строка 121 · function

```
void * absl::crc_internal::non_temporal_store_memcpy_avx(void * __restrict dst,const void * __restrict src,size_t len)
```

AST · строки 121–175

```
127 Ветка препроцессора — #if defined(__SSE3__) || (defined(_MSC_VER) && defined(__AVX__))
128   Объявляет — uint8_t *d = reinterpret_cast<uint8_t *>(dst);
129   Объявляет — const uint8_t *s = reinterpret_cast<const uint8_t *>(src);
133   Если (reinterpret_cast<uintptr_t>(d) & (kCacheLineSize - 1))
134     Объявляет — uintptr_t bytes_before_alignment_boundary = kCacheLineSize - (reinterpret_cast<uintptr_t>(d) & (kCacheLineSize - 1));
137     Объявляет — size_t header_len = (std::min)(bytes_before_alignment_boundary, len);
138     Вызывает assert(bytes_before_alignment_boundary < kCacheLineSize)
139     Вызывает memcpy(d, s, header_len)
140     Обновляет d операцией += с header_len
141     Обновляет s операцией += с header_len
142     Обновляет len операцией -= с header_len
145   Если (len >= kCacheLineSize)
146     Вызывает _mm_sfence()
147     Объявляет — __m256i *dst_cacheline = reinterpret_cast<__m256i *>(d);
148     Объявляет — const __m256i *src_cacheline = reinterpret_cast<const __m256i *>(s);
149     Объявляет — constexpr int kOpsPerCacheLine = kCacheLineSize / sizeof(__m256i);
150     Объявляет — size_t loops = len / kCacheLineSize;
152     Цикл с условием — while (len >= kCacheLineSize)
153       Объявляет — __m256i temp1, temp2;
154       Записывает в temp1 значение _mm256_lddqu_si256(src_cacheline + 0)
155       Записывает в temp2 значение _mm256_lddqu_si256(src_cacheline + 1)
156       Вызывает _mm256_stream_si256(dst_cacheline + 0, temp1)
157       Вызывает _mm256_stream_si256(dst_cacheline + 1, temp2)
158       Обновляет src_cacheline операцией += с kOpsPerCacheLine
159       Обновляет dst_cacheline операцией += с kOpsPerCacheLine
160       Обновляет len операцией -= с kCacheLineSize
162     Обновляет d операцией += с loops * kCacheLineSize
163     Обновляет s операцией += с loops * kCacheLineSize
164     Вызывает _mm_sfence()
168   Если (len)
169     Вызывает memcpy(d, s, len)
171   Возвращает dst
172   Ветка препроцессора — #else
173     Возвращает memcpy(dst, src, len)
```

<a id="sym-2067093"></a>

## absl::InstallFailureSignalHandler

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/failure_signal_handler.h, строка 112 · prototype

```
void absl::InstallFailureSignalHandler(const FailureSignalHandlerOptions & options)
```

Комментарий исходника

```
InstallFailureSignalHandler()

Installs a signal handler for the common failure signals `SIGSEGV`, `SIGILL`,
`SIGFPE`, `SIGABRT`, `SIGTERM`, `SIGBUG`, and `SIGTRAP` (provided they exist
on the given platform). The failure signal handler dumps program failure data
useful for debugging in an unspecified format to stderr. This data may
include the program counter, a stacktrace, and register information on some
systems; do not rely on an exact format for the output, as it is subject to
change.
```

<a id="sym-2067094"></a>

## absl::debugging_internal::FailureSignalToString

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/failure_signal_handler.h, строка 115 · prototype

```
const char * absl::debugging_internal::FailureSignalToString(int signo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067095"></a>

## absl::debugging_internal::AddressIsReadable

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/address_is_readable.h, строка 26 · prototype

```
bool absl::debugging_internal::AddressIsReadable(const void * addr)
```

Комментарий исходника

```
Return whether the byte at *addr is readable, without faulting.
Save and restores errno.
```

<a id="sym-2067096"></a>

## absl::debugging_internal::BoundedUtf8LengthSequence::BoundedUtf8LengthSequence

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/bounded_utf8_length_sequence.h, строка 42 · prototype

```
absl::debugging_internal::BoundedUtf8LengthSequence::BoundedUtf8LengthSequence()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067097"></a>

## absl::debugging_internal::BoundedUtf8LengthSequence::InsertAndReturnSumOfPredecessors

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/bounded_utf8_length_sequence.h, строка 53 · function

```
uint32_t absl::debugging_internal::BoundedUtf8LengthSequence::InsertAndReturnSumOfPredecessors(uint32_t index,uint32_t utf8_length)
```

AST · строки 53–103

```
59 Если (index >= max_elements)
59   Записывает в index значение max_elements - 1
60 Если (utf8_length == 0 || utf8_length > 4)
60   Записывает в utf8_length значение 1
62 Объявляет — const uint32_t word_index = index/32;
63 Объявляет — const uint32_t bit_index = 2 * (index % 32);
64 Объявляет — const uint64_t ones_bit = uint64_t{1} << bit_index;
76 Объявляет — const uint64_t odd_bits_mask = 0xaaaaaaaaaaaaaaaa;
77 Объявляет — const uint64_t lower_seminibbles_mask = ones_bit - 1;
78 Объявляет — const uint64_t higher_seminibbles_mask = ~lower_seminibbles_mask;
79 Объявляет — const uint64_t same_word_bits_below_insertion = rep_[word_index] & lower_seminibbles_mask;
81 Объявляет — int full_popcount = absl::popcount(same_word_bits_below_insertion);
82 Объявляет — int odd_popcount = absl::popcount(same_word_bits_below_insertion & odd_bits_mask);
84 Цикл — for (uint32_t j = word_index; j > 0; --j)
85   Объявляет — const uint64_t word_below_insertion = rep_[j - 1];
86   Обновляет full_popcount операцией += с absl::popcount(word_below_insertion)
87   Обновляет odd_popcount операцией += с absl::popcount(word_below_insertion & odd_bits_mask)
89 Объявляет — const uint32_t sum_of_predecessors = index + static_cast<uint32_t>(full_popcount + odd_popcount);
94 Цикл — for (uint32_t j = max_elements/32 - 1; j > word_index; --j)
95   Записывает в rep_[j] значение (rep_[j] << 2) | (rep_[j - 1] >> 62)
97 Записывает в rep_[word_index] значение (rep_[word_index] & lower_seminibbles_mask) | (uint64_t{utf8_length - 1} << bit_index) | ((rep_[word_index] & higher_seminibbles_mask) << 2)
102 Возвращает sum_of_predecessors
```

<a id="sym-2067098"></a>

## absl::debugging_internal::DecodeRustPunycode

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/decode_rust_punycode.h, строка 49 · prototype

```
absl::Nullable<char * > absl::debugging_internal::DecodeRustPunycode(DecodeRustPunycodeOptions options)
```

Комментарий исходника

```
Given Rust Punycode in `punycode_begin .. punycode_end`, writes the
corresponding UTF-8 plaintext into `out_begin .. out_end`, followed by a NUL
character, and returns a pointer to that final NUL on success.  On failure
returns a null pointer, and the contents of `out_begin .. out_end` are
unspecified.

Failure occurs in precisely these cases:
- Any input byte does not match [0-9a-zA-Z_].
- The first input byte is an underscore, but no other underscore appears in
the input.
- The delta sequence does not represent a valid sequence of code-point
insertions.
- The plaintext would contain more than 256 code points.

DecodeRustPunycode is async-signal-safe with bounded runtime and a small
stack footprint, making it suitable for use in demangling Rust symbol names
from a signal handler.
```

<a id="sym-2067099"></a>

## absl::debugging_internal::Demangle

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/demangle.h, строка 64 · prototype

```
bool absl::debugging_internal::Demangle(const char * mangled,char * out,size_t out_size)
```

Комментарий исходника

```
Demangle `mangled`.  On success, return true and write the
demangled symbol name to `out`.  Otherwise, return false.
`out` is modified even if demangling is unsuccessful.

This function provides an alternative to libstdc++'s abi::__cxa_demangle,
which is not async signal safe (it uses malloc internally).  It's intended to
be used in async signal handlers to symbolize stack traces.

Note that this demangler doesn't support full demangling.  More
specifically, it doesn't print types of function parameters and
types of template arguments.  It just skips them.  However, it's
still very useful to extract basic information such as class,
function, constructor, destructor, and operator names.

See the implementation note in demangle.cc if you are interested.

Example:

| Mangled Name  | Demangle    | DemangleString
|---------------|-------------|-----------------------
| _Z1fv         | f()         | f()
| _Z1fi         | f()         | f(int)
| _Z3foo3bar    | foo()       | foo(bar)
| _Z1fIiEvi     | f<>()       | void f<int>(int)
| _ZN1N1fE      | N::f        | N::f
| _ZN3Foo3BarEv | Foo::Bar()  | Foo::Bar()
| _Zrm1XS_"     | operator%() | operator%(X, X)
| _ZN3FooC1Ev   | Foo::Foo()  | Foo::Foo()
| _Z1fSs        | f()         | f(std::basic_string<char,
|               |             |   std::char_traits<char>,
|               |             |   std::allocator<char> >)

See the unit test for more examples.

Demangle also recognizes Rust mangled names by delegating the parsing of
anything that starts with _R to DemangleRustSymbolEncoding (demangle_rust.h).

Note: we might want to write demanglers for ABIs other than Itanium
C++ ABI in the future.
```

<a id="sym-2067100"></a>

## absl::debugging_internal::DemangleString

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/demangle.h, строка 70 · prototype

```
std::string absl::debugging_internal::DemangleString(const char * mangled)
```

Комментарий исходника

```
A wrapper around `abi::__cxa_demangle()`.  On success, returns the demangled
name.  On failure, returns the input mangled name.

This function is not async-signal-safe.
```

<a id="sym-2067101"></a>

## absl::debugging_internal::DemangleRustSymbolEncoding

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/demangle_rust.h, строка 35 · prototype

```
bool absl::debugging_internal::DemangleRustSymbolEncoding(const char * mangled,char * out,size_t out_size)
```

Комментарий исходника

```
Demangle the Rust encoding `mangled`.  On success, return true and write the
demangled symbol name to `out`.  Otherwise, return false, leaving unspecified
contents in `out`.  For example, calling DemangleRustSymbolEncoding with
`mangled = "_RNvC8my_crate7my_func"` will yield `my_crate::my_func` in `out`,
provided `out_size` is large enough for that value and its trailing NUL.

DemangleRustSymbolEncoding is async-signal-safe and runs in bounded C++
call-stack space.  It is suitable for symbolizing stack traces in a signal
handler.
```

<a id="sym-2067102"></a>

## absl::debugging_internal::ElfMemImage::SymbolInfo::ElfW

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 73 · prototype

```
const absl::debugging_internal::ElfMemImage::SymbolInfo::ElfW(Sym)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2067103"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::operator ->

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 80 · prototype

```
const SymbolInfo * absl::debugging_internal::ElfMemImage::SymbolIterator::operator ->() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067104"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 81 · prototype

```
const SymbolInfo & absl::debugging_internal::ElfMemImage::SymbolIterator::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067105"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 82 · prototype

```
SymbolIterator & absl::debugging_internal::ElfMemImage::SymbolIterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067106"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 83 · prototype

```
bool absl::debugging_internal::ElfMemImage::SymbolIterator::operator !=(const SymbolIterator & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067107"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 84 · prototype

```
bool absl::debugging_internal::ElfMemImage::SymbolIterator::operator ==(const SymbolIterator & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067108"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::SymbolIterator

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 86 · prototype

```
absl::debugging_internal::ElfMemImage::SymbolIterator::SymbolIterator(const void * const image,uint32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067109"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::Update

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 87 · prototype

```
void absl::debugging_internal::ElfMemImage::SymbolIterator::Update(uint32_t incr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067110"></a>

## absl::debugging_internal::ElfMemImage::ElfMemImage

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 94 · prototype

```
absl::debugging_internal::ElfMemImage::ElfMemImage(const void * base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067111"></a>

## absl::debugging_internal::ElfMemImage::Init

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 95 · prototype

```
void absl::debugging_internal::ElfMemImage::Init(const void * base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067112"></a>

## absl::debugging_internal::ElfMemImage::IsPresent

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 96 · function

```
bool absl::debugging_internal::ElfMemImage::IsPresent() const
```

Результат определяет оператор != для левого операнда ehdr_ и правого операнда nullptr.

AST · строки 96–96

```
96 Возвращает ehdr_ != nullptr
```

<a id="sym-2067113"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 97 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Phdr)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2067114"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 98 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Sym)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2067115"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 99 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Versym)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2067116"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 100 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Verdef)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2067117"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 101 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Verdaux)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2067118"></a>

## absl::debugging_internal::ElfMemImage::GetDynstr

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 102 · prototype

```
const char * absl::debugging_internal::ElfMemImage::GetDynstr(ElfW (Word)offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067119"></a>

## absl::debugging_internal::ElfMemImage::GetSymAddr

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 103 · prototype

```
const void * absl::debugging_internal::ElfMemImage::GetSymAddr(const ElfW (Sym)* sym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067120"></a>

## absl::debugging_internal::ElfMemImage::GetVerstr

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 104 · prototype

```
const char * absl::debugging_internal::ElfMemImage::GetVerstr(ElfW (Word)offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067121"></a>

## absl::debugging_internal::ElfMemImage::GetNumSymbols

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 105 · prototype

```
uint32_t absl::debugging_internal::ElfMemImage::GetNumSymbols() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067122"></a>

## absl::debugging_internal::ElfMemImage::begin

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 107 · prototype

```
SymbolIterator absl::debugging_internal::ElfMemImage::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067123"></a>

## absl::debugging_internal::ElfMemImage::end

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 108 · prototype

```
SymbolIterator absl::debugging_internal::ElfMemImage::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067124"></a>

## absl::debugging_internal::ElfMemImage::LookupSymbol

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 114 · prototype

```
bool absl::debugging_internal::ElfMemImage::LookupSymbol(const char * name,const char * version,int symbol_type,SymbolInfo * info_out) const
```

Комментарий исходника

```
Look up versioned dynamic symbol in the image.
Returns false if image is not present, or doesn't contain given
symbol/version/type combination.
If info_out is non-null, additional details are filled in.
```

<a id="sym-2067125"></a>

## absl::debugging_internal::ElfMemImage::LookupSymbolByAddress

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 121 · prototype

```
bool absl::debugging_internal::ElfMemImage::LookupSymbolByAddress(const void * address,SymbolInfo * info_out) const
```

Комментарий исходника

```
Find info about symbol (if any) which overlaps given address.
Returns true if symbol was found; false if image isn't present
or doesn't have a symbol overlapping given address.
If info_out is non-null, additional details are filled in.
```

<a id="sym-2067126"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 124 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Ehdr)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2067127"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 125 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Sym)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2067128"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 126 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Versym)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2067129"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/elf_mem_image.h, строка 127 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Verdef)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2067130"></a>

## absl::debugging_internal::RegisterDebugStackTraceHook

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/examine_stack.h, строка 38 · prototype

```
void absl::debugging_internal::RegisterDebugStackTraceHook(SymbolizeUrlEmitter hook)
```

Комментарий исходника

```
Registration of SymbolizeUrlEmitter for use inside of a signal handler.
This is inherently unsafe and must be signal safe code.
```

<a id="sym-2067131"></a>

## absl::debugging_internal::GetDebugStackTraceHook

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/examine_stack.h, строка 39 · prototype

```
SymbolizeUrlEmitter absl::debugging_internal::GetDebugStackTraceHook()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067132"></a>

## absl::debugging_internal::GetProgramCounter

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/examine_stack.h, строка 44 · prototype

```
void * absl::debugging_internal::GetProgramCounter(void * const vuc)
```

Комментарий исходника

```
Returns the program counter from signal context, or nullptr if
unknown. `vuc` is a ucontext_t*. We use void* to avoid the use of
ucontext_t on non-POSIX systems.
```

<a id="sym-2067133"></a>

## absl::debugging_internal::DumpPCAndFrameSizesAndStackTrace

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/examine_stack.h, строка 48 · prototype

```
void absl::debugging_internal::DumpPCAndFrameSizesAndStackTrace(void * const pc,void * const stack[],int frame_sizes[],int depth,int min_dropped_frames,bool symbolize_stacktrace,OutputWriter * writer,void * writer_arg)
```

Комментарий исходника

```
Uses `writer` to dump the program counter, stack trace, and stack
frame sizes.
```

<a id="sym-2067134"></a>

## absl::debugging_internal::DumpStackTrace

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/examine_stack.h, строка 56 · prototype

```
void absl::debugging_internal::DumpStackTrace(int min_dropped_frames,int max_num_frames,bool symbolize_stacktrace,OutputWriter * writer,void * writer_arg)
```

Комментарий исходника

```
Dump current stack trace omitting the topmost `min_dropped_frames` stack
frames.
```

<a id="sym-2067135"></a>

## absl::debugging_internal::GetSignalHandlerStackConsumption

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/stack_consumption.h, строка 42 · prototype

```
int absl::debugging_internal::GetSignalHandlerStackConsumption(void (* signal_handler)(int))
```

Комментарий исходника

```
Returns the stack consumption in bytes for the code exercised by
signal_handler.  To measure stack consumption, signal_handler is registered
as a signal handler, so the code that it exercises must be async-signal
safe.  The argument of signal_handler is an implementation detail of signal
handlers and should ignored by the code for signal_handler.  Use global
variables to pass information between your test code and signal_handler.
```

<a id="sym-2067136"></a>

## absl::debugging_internal::ForEachSection

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/symbolize.h, строка 50 · prototype

```
bool absl::debugging_internal::ForEachSection(int fd,const std::function<bool (absl::string_view name,const ElfW (Shdr)&)> & callback)
```

Комментарий исходника

```
Iterates over all sections, invoking callback on each with the section name
and the section header.

Returns true on success; otherwise returns false in case of errors.

This is not async-signal-safe.
```

<a id="sym-2067137"></a>

## absl::debugging_internal::GetSectionHeaderByName

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/symbolize.h, строка 56 · prototype

```
bool absl::debugging_internal::GetSectionHeaderByName(int fd,const char * name,size_t name_len,ElfW (Shdr)* out)
```

Комментарий исходника

```
Gets the section header for the given name, if it exists. Returns true on
success. Otherwise, returns false.
```

<a id="sym-2067138"></a>

## absl::debugging_internal::InstallSymbolDecorator

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/symbolize.h, строка 110 · prototype

```
int absl::debugging_internal::InstallSymbolDecorator(SymbolDecorator decorator,void * arg)
```

Комментарий исходника

```
Installs a function-pointer as a decorator. Returns a value less than zero
if the system cannot install the decorator. Otherwise, returns a unique
identifier corresponding to the decorator. This identifier can be used to
uninstall the decorator - See RemoveSymbolDecorator() below.
```

<a id="sym-2067139"></a>

## absl::debugging_internal::RemoveSymbolDecorator

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/symbolize.h, строка 114 · prototype

```
bool absl::debugging_internal::RemoveSymbolDecorator(int ticket)
```

Комментарий исходника

```
Removes a previously installed function-pointer decorator. Parameter "ticket"
is the return-value from calling InstallSymbolDecorator().
```

<a id="sym-2067140"></a>

## absl::debugging_internal::RemoveAllSymbolDecorators

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/symbolize.h, строка 118 · prototype

```
bool absl::debugging_internal::RemoveAllSymbolDecorators()
```

Комментарий исходника

```
Remove all installed decorators.  Returns true if successful, false if
symbolization is currently in progress.
```

<a id="sym-2067141"></a>

## absl::debugging_internal::RegisterFileMappingHint

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/symbolize.h, строка 127 · prototype

```
bool absl::debugging_internal::RegisterFileMappingHint(const void * start,const void * end,uint64_t offset,const char * filename)
```

Комментарий исходника

```
Registers an address range to a file mapping.

Preconditions:
start <= end
filename != nullptr

Returns true if the file was successfully registered.
```

<a id="sym-2067142"></a>

## absl::debugging_internal::GetFileMappingHint

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/symbolize.h, строка 134 · prototype

```
bool absl::debugging_internal::GetFileMappingHint(const void ** start,const void ** end,uint64_t * offset,const char ** filename)
```

Комментарий исходника

```
Looks up the file mapping registered by RegisterFileMappingHint for an
address range. If there is one, the file name is stored in *filename and
*start and *end are modified to reflect the registered mapping. Returns
whether any hint was found.
```

<a id="sym-2067143"></a>

## AbslInternalGetFileMappingHint

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/symbolize.h, строка 150 · prototype

```
bool AbslInternalGetFileMappingHint(const void ** start,const void ** end,uint64_t * offset,const char ** filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067144"></a>

## absl::debugging_internal::Utf8ForCodePoint::Utf8ForCodePoint

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/utf8_for_code_point.h, строка 30 · prototype

```
absl::debugging_internal::Utf8ForCodePoint::Utf8ForCodePoint(uint64_t code_point)
```

Комментарий исходника

```
Converts a Unicode code point to the corresponding UTF-8 byte sequence.
Async-signal-safe to support use in symbolizing stack traces from a signal
handler.
```

<a id="sym-2067145"></a>

## absl::debugging_internal::Utf8ForCodePoint::ok

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/utf8_for_code_point.h, строка 33 · function

```
bool absl::debugging_internal::Utf8ForCodePoint::ok() const
```

Результат определяет оператор != для левого операнда length и правого операнда 0.

AST · строки 33–33

```
33 Возвращает length != 0
```

<a id="sym-2067146"></a>

## absl::debugging_internal::VDSOSupport::VDSOSupport

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 63 · prototype

```
absl::debugging_internal::VDSOSupport::VDSOSupport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067147"></a>

## absl::debugging_internal::VDSOSupport::IsPresent

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 79 · function

```
bool absl::debugging_internal::VDSOSupport::IsPresent() const
```

Возвращает результат image_.IsPresent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает image_.IsPresent()
```

<a id="sym-2067148"></a>

## absl::debugging_internal::VDSOSupport::begin

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 82 · function

```
SymbolIterator absl::debugging_internal::VDSOSupport::begin() const
```

Возвращает результат image_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает image_.begin()
```

<a id="sym-2067149"></a>

## absl::debugging_internal::VDSOSupport::end

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 83 · function

```
SymbolIterator absl::debugging_internal::VDSOSupport::end() const
```

Возвращает результат image_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает image_.end()
```

<a id="sym-2067150"></a>

## absl::debugging_internal::VDSOSupport::LookupSymbol

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 89 · prototype

```
bool absl::debugging_internal::VDSOSupport::LookupSymbol(const char * name,const char * version,int symbol_type,SymbolInfo * info_out) const
```

Комментарий исходника

```
Look up versioned dynamic symbol in the kernel VDSO.
Returns false if VDSO is not present, or doesn't contain given
symbol/version/type combination.
If info_out != nullptr, additional details are filled in.
```

<a id="sym-2067151"></a>

## absl::debugging_internal::VDSOSupport::LookupSymbolByAddress

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 96 · prototype

```
bool absl::debugging_internal::VDSOSupport::LookupSymbolByAddress(const void * address,SymbolInfo * info_out) const
```

Комментарий исходника

```
Find info about symbol (if any) which overlaps given address.
Returns true if symbol was found; false if VDSO isn't present
or doesn't have a symbol overlapping given address.
If info_out != nullptr, additional details are filled in.
```

<a id="sym-2067152"></a>

## absl::debugging_internal::VDSOSupport::SetBase

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 102 · prototype

```
const void * absl::debugging_internal::VDSOSupport::SetBase(const void * s)
```

Комментарий исходника

```
Used only for testing. Replace real VDSO base with a mock.
Returns previous value of vdso_base_. After you are done testing,
you are expected to call SetBase() with previous value, in order to
reset state to the way it was.
```

<a id="sym-2067153"></a>

## absl::debugging_internal::VDSOSupport::Init

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 106 · prototype

```
const void * absl::debugging_internal::VDSOSupport::Init()
```

Комментарий исходника

```
Computes vdso_base_ and returns it. Should be called as early as
possible; before any thread creation, chroot or setuid.
```

<a id="sym-2067154"></a>

## absl::debugging_internal::VDSOSupport::InitAndGetCPU

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 128 · prototype

```
long absl::debugging_internal::VDSOSupport::InitAndGetCPU(unsigned * cpu,void * cache,void * unused)
```

Комментарий исходника

```
NOLINT on 'long' because these routines mimic kernel api.
The 'cache' parameter may be used by some versions of the kernel,
and should be nullptr or point to a static buffer containing at
least two 'long's.
```

<a id="sym-2067155"></a>

## absl::debugging_internal::VDSOSupport::GetCPUViaSyscall

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 130 · prototype

```
long absl::debugging_internal::VDSOSupport::GetCPUViaSyscall(unsigned * cpu,void * cache,void * unused)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067156"></a>

## absl::debugging_internal::VDSOSupport::VDSOSupport

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 141 · prototype

```
absl::debugging_internal::VDSOSupport::VDSOSupport(const VDSOSupport &)
```

Явное объявление · строки 141–141

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067157"></a>

## absl::debugging_internal::VDSOSupport::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 142 · prototype

```
VDSOSupport & absl::debugging_internal::VDSOSupport::operator =(const VDSOSupport &)
```

Явное объявление · строки 142–142

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067158"></a>

## absl::debugging_internal::GetCPU

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/internal/vdso_support.h, строка 150 · prototype

```
int absl::debugging_internal::GetCPU()
```

Комментарий исходника

```
Same as sched_getcpu() on later glibc versions.
Return current CPU, using (fast) __vdso_getcpu@LINUX_2.6 if present,
otherwise use syscall(SYS_getcpu,...).
May return -1 with errno == ENOSYS if the kernel doesn't
support SYS_getcpu.
```

<a id="sym-2067159"></a>

## absl::HaveLeakSanitizer

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/leak_check.h, строка 61 · prototype

```
ABSL_NAMESPACE_BEGIN bool absl::HaveLeakSanitizer()
```

Комментарий исходника

```
HaveLeakSanitizer()

Returns true if a leak-checking sanitizer (either ASan or standalone LSan) is
currently built into this target.
```

<a id="sym-2067160"></a>

## absl::LeakCheckerIsActive

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/leak_check.h, строка 67 · prototype

```
bool absl::LeakCheckerIsActive()
```

Комментарий исходника

```
LeakCheckerIsActive()

Returns true if a leak-checking sanitizer (either ASan or standalone LSan) is
currently built into this target and is turned on.
```

<a id="sym-2067161"></a>

## absl::DoIgnoreLeak

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/leak_check.h, строка 73 · prototype

```
void absl::DoIgnoreLeak(const void * ptr)
```

Комментарий исходника

```
DoIgnoreLeak()

Implements `IgnoreLeak()` below. This function should usually
not be called directly; calling `IgnoreLeak()` is preferred.
```

<a id="sym-2067162"></a>

## absl::IgnoreLeak

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/leak_check.h, строка 92 · function

```
T * absl::IgnoreLeak(T * ptr)
```

AST · строки 92–95

```
93 Вызывает DoIgnoreLeak(ptr)
94 Возвращает ptr
```

<a id="sym-2067163"></a>

## absl::FindAndReportLeaks

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/leak_check.h, строка 108 · prototype

```
bool absl::FindAndReportLeaks()
```

Комментарий исходника

```
FindAndReportLeaks()

If any leaks are detected, prints a leak report and returns true.  This
function may be called repeatedly, and does not affect end-of-process leak
checking.

Example:
if (FindAndReportLeaks()) {
... diagnostic already printed. Exit with failure code.
exit(1)
}
```

<a id="sym-2067164"></a>

## absl::LeakCheckDisabler::LeakCheckDisabler

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/leak_check.h, строка 127 · prototype

```
absl::LeakCheckDisabler::LeakCheckDisabler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067165"></a>

## absl::LeakCheckDisabler::LeakCheckDisabler

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/leak_check.h, строка 128 · prototype

```
absl::LeakCheckDisabler::LeakCheckDisabler(const LeakCheckDisabler &)
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067166"></a>

## absl::LeakCheckDisabler::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/leak_check.h, строка 129 · prototype

```
LeakCheckDisabler & absl::LeakCheckDisabler::operator =(const LeakCheckDisabler &)
```

Явное объявление · строки 129–129

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067167"></a>

## absl::LeakCheckDisabler::~LeakCheckDisabler

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/leak_check.h, строка 130 · prototype

```
absl::LeakCheckDisabler::~LeakCheckDisabler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067168"></a>

## absl::RegisterLivePointers

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/leak_check.h, строка 139 · prototype

```
void absl::RegisterLivePointers(const void * ptr,size_t size)
```

Комментарий исходника

```
RegisterLivePointers()

Registers `ptr[0,size-1]` as pointers to memory that is still actively being
referenced and for which leak checking should be ignored. This function is
useful if you store pointers in mapped memory, for memory ranges that we know
are correct but for which normal analysis would flag as leaked code.
```

<a id="sym-2067169"></a>

## absl::UnRegisterLivePointers

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/leak_check.h, строка 145 · prototype

```
void absl::UnRegisterLivePointers(const void * ptr,size_t size)
```

Комментарий исходника

```
UnRegisterLivePointers()

Deregisters the pointers previously marked as active in
`RegisterLivePointers()`, enabling leak checking of those pointers.
```

<a id="sym-2067170"></a>

## absl::GetStackFrames

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/stacktrace.h, строка 81 · prototype

```
ABSL_NAMESPACE_BEGIN int absl::GetStackFrames(void ** result,int * sizes,int max_depth,int skip_count)
```

Комментарий исходника

```
GetStackFrames()

Records program counter values for up to `max_depth` frames, skipping the
most recent `skip_count` stack frames, stores their corresponding values
and sizes in `results` and `sizes` buffers, and returns the number of frames
stored. (Note that the frame generated for the `absl::GetStackFrames()`
routine itself is also skipped.)

Example:

main() { foo(); }
foo() { bar(); }
bar() {
void* result[10];
int sizes[10];
int depth = absl::GetStackFrames(result, sizes, 10, 1);
}

The current stack frame would consist of three function calls: `bar()`,
`foo()`, and then `main()`; however, since the `GetStackFrames()` call sets
`skip_count` to `1`, it will skip the frame for `bar()`, the most recently
invoked function call. It will therefore return 2 and fill `result` with
program counters within the following functions:

result[0]       foo()
result[1]       main()

(Note: in practice, a few more entries after `main()` may be added to account
for startup processes.)

Corresponding stack frame sizes will also be recorded:

sizes[0]       16
sizes[1]       16

(Stack frame sizes of `16` above are just for illustration purposes.)

Stack frame sizes of 0 or less indicate that those frame sizes couldn't
be identified.

This routine may return fewer stack frame entries than are
available. Also note that `result` and `sizes` must both be non-null.
```

<a id="sym-2067171"></a>

## absl::GetStackFramesWithContext

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/stacktrace.h, строка 105 · prototype

```
int absl::GetStackFramesWithContext(void ** result,int * sizes,int max_depth,int skip_count,const void * uc,int * min_dropped_frames)
```

Комментарий исходника

```
GetStackFramesWithContext()

Records program counter values obtained from a signal handler. Records
program counter values for up to `max_depth` frames, skipping the most recent
`skip_count` stack frames, stores their corresponding values and sizes in
`results` and `sizes` buffers, and returns the number of frames stored. (Note
that the frame generated for the `absl::GetStackFramesWithContext()` routine
itself is also skipped.)

The `uc` parameter, if non-null, should be a pointer to a `ucontext_t` value
passed to a signal handler registered via the `sa_sigaction` field of a
`sigaction` struct. (See
http://man7.org/linux/man-pages/man2/sigaction.2.html.) The `uc` value may
help a stack unwinder to provide a better stack trace under certain
conditions. `uc` may safely be null.

The `min_dropped_frames` output parameter, if non-null, points to the
location to note any dropped stack frames, if any, due to buffer limitations
or other reasons. (This value will be set to `0` if no frames were dropped.)
The number of total stack frames is guaranteed to be >= skip_count +
max_depth + *min_dropped_frames.
```

<a id="sym-2067172"></a>

## absl::GetStackTrace

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/stacktrace.h, строка 133 · prototype

```
int absl::GetStackTrace(void ** result,int max_depth,int skip_count)
```

Комментарий исходника

```
GetStackTrace()

Records program counter values for up to `max_depth` frames, skipping the
most recent `skip_count` stack frames, stores their corresponding values
in `results`, and returns the number of frames
stored. Note that this function is similar to `absl::GetStackFrames()`
except that it returns the stack trace only, and not stack frame sizes.

Example:

main() { foo(); }
foo() { bar(); }
bar() {
void* result[10];
int depth = absl::GetStackTrace(result, 10, 1);
}

This produces:

result[0]       foo
result[1]       main
....       ...

`result` must not be null.
```

<a id="sym-2067173"></a>

## absl::GetStackTraceWithContext

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/stacktrace.h, строка 155 · prototype

```
int absl::GetStackTraceWithContext(void ** result,int max_depth,int skip_count,const void * uc,int * min_dropped_frames)
```

Комментарий исходника

```
GetStackTraceWithContext()

Records program counter values obtained from a signal handler. Records
program counter values for up to `max_depth` frames, skipping the most recent
`skip_count` stack frames, stores their corresponding values in `results`,
and returns the number of frames stored. (Note that the frame generated for
the `absl::GetStackFramesWithContext()` routine itself is also skipped.)

The `uc` parameter, if non-null, should be a pointer to a `ucontext_t` value
passed to a signal handler registered via the `sa_sigaction` field of a
`sigaction` struct. (See
http://man7.org/linux/man-pages/man2/sigaction.2.html.) The `uc` value may
help a stack unwinder to provide a better stack trace under certain
conditions. `uc` may safely be null.

The `min_dropped_frames` output parameter, if non-null, points to the
location to note any dropped stack frames, if any, due to buffer limitations
or other reasons. (This value will be set to `0` if no frames were dropped.)
The number of total stack frames is guaranteed to be >= skip_count +
max_depth + *min_dropped_frames.
```

<a id="sym-2067174"></a>

## absl::SetStackUnwinder

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/stacktrace.h, строка 187 · prototype

```
void absl::SetStackUnwinder(int (* unwinder)(void ** pcs,int * sizes,int max_depth,int skip_count,const void * uc,int * min_dropped_frames))
```

Комментарий исходника

```
SetStackUnwinder()

Provides a custom function for unwinding stack frames that will be used in
place of the default stack unwinder when invoking the static
GetStack{Frames,Trace}{,WithContext}() functions above.

The arguments passed to the unwinder function will match the
arguments passed to `absl::GetStackFramesWithContext()` except that sizes
will be non-null iff the caller is interested in frame sizes.

If unwinder is set to null, we revert to the default stack-tracing behavior.

*****************************************************************************
WARNING
*****************************************************************************

absl::SetStackUnwinder is not suitable for general purpose use.  It is
provided for custom runtimes.
Some things to watch out for when calling `absl::SetStackUnwinder()`:

(a) The unwinder may be called from within signal handlers and
therefore must be async-signal-safe.

(b) Even after a custom stack unwinder has been unregistered, other
threads may still be in the process of using that unwinder.
Therefore do not clean up any state that may be needed by an old
unwinder.
*****************************************************************************
```

<a id="sym-2067175"></a>

## absl::DefaultStackUnwinder

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/stacktrace.h, строка 217 · prototype

```
int absl::DefaultStackUnwinder(void ** pcs,int * sizes,int max_depth,int skip_count,const void * uc,int * min_dropped_frames)
```

Комментарий исходника

```
DefaultStackUnwinder()

Records program counter values of up to `max_depth` frames, skipping the most
recent `skip_count` stack frames, and stores their corresponding values in
`pcs`. (Note that the frame generated for this call itself is also skipped.)
This function acts as a generic stack-unwinder; prefer usage of the more
specific `GetStack{Trace,Frames}{,WithContext}()` functions above.

If you have set your own stack unwinder (with the `SetStackUnwinder()`
function above, you can still get the default stack unwinder by calling
`DefaultStackUnwinder()`, which will ignore any previously set stack unwinder
and use the default one instead.

Because this function is generic, only `pcs` is guaranteed to be non-null
upon return. It is legal for `sizes`, `uc`, and `min_dropped_frames` to all
be null when called.

The semantics are the same as the corresponding `GetStack*()` function in the
case where `absl::SetStackUnwinder()` was never called. Equivalents are:

null sizes         |        non-nullptr sizes
|==========================================================|
null uc | GetStackTrace()            | GetStackFrames()            |
non-null uc | GetStackTraceWithContext() | GetStackFramesWithContext() |
|==========================================================|
```

<a id="sym-2067176"></a>

## absl::debugging_internal::StackTraceWorksForTest

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/stacktrace.h, строка 226 · prototype

```
bool absl::debugging_internal::StackTraceWorksForTest()
```

Комментарий исходника

```
Returns true for platforms which are expected to have functioning stack trace
implementations. Intended to be used for tests which want to exclude
verification of logic known to be broken because stack traces are not
working.
```

<a id="sym-2067177"></a>

## absl::InitializeSymbolizer

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/symbolize.h, строка 73 · prototype

```
ABSL_NAMESPACE_BEGIN void absl::InitializeSymbolizer(const char * argv0)
```

Комментарий исходника

```
InitializeSymbolizer()

Initializes the program counter symbolizer, given the path of the program
(typically obtained through `main()`s `argv[0]`). The Abseil symbolizer
allows you to read program counters (instruction pointer values) using their
human-readable names within output such as stack traces.

Example:

int main(int argc, char *argv[]) {
absl::InitializeSymbolizer(argv[0]);
// Now you can use the symbolizer
}
```

<a id="sym-2067178"></a>

## absl::Symbolize

Source/ThirdParty/abseil/20240722.0/include/absl/debugging/symbolize.h, строка 94 · prototype

```
bool absl::Symbolize(const void * pc,char * out,int out_size)
```

Комментарий исходника

```

Symbolize()

Symbolizes a program counter (instruction pointer value) `pc` and, on
success, writes the name to `out`. The symbol name is demangled, if possible.
Note that the symbolized name may be truncated and will be NUL-terminated.
Demangling is supported for symbols generated by GCC 3.x or newer). Returns
`false` on failure.

Example:

// Print a program counter and its symbol name.
static void DumpPCAndSymbol(void *pc) {
char tmp[1024];
const char *symbol = "(unknown)";
if (absl::Symbolize(pc, tmp, sizeof(tmp))) {
symbol = tmp;
}
absl::PrintF("%p  %s\n", pc, symbol);
}
```

<a id="sym-2067179"></a>

## absl::CommandLineFlag::CommandLineFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 72 · prototype

```
absl::CommandLineFlag::CommandLineFlag()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067180"></a>

## absl::CommandLineFlag::CommandLineFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 75 · prototype

```
absl::CommandLineFlag::CommandLineFlag(const CommandLineFlag &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067181"></a>

## absl::CommandLineFlag::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 76 · prototype

```
CommandLineFlag & absl::CommandLineFlag::operator =(const CommandLineFlag &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067182"></a>

## absl::CommandLineFlag::IsOfType

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 82 · function

```
bool absl::CommandLineFlag::IsOfType() const
```

AST · строки 82–84

```
83 Возвращает TypeId() == base_internal::FastTypeId<T>()
```

<a id="sym-2067183"></a>

## absl::CommandLineFlag::TryGet

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 91 · function

```
absl::optional<T> absl::CommandLineFlag::TryGet() const
```

AST · строки 91–124

```
92 Если (IsRetired() || !IsOfType<T>())
93   Возвращает absl::nullopt
111 Операция — union U { T value; U() {} ~U() { value.~T(); } }
116 Объявляет — U u;
118 Вызывает Read(&u.value)
120 Если (IsRetired())
121   Возвращает absl::nullopt
123 Возвращает std::move(u.value)
```

<a id="sym-2067184"></a>

## absl::CommandLineFlag::TryGet::U::U

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 113 · function

```
absl::CommandLineFlag::TryGet::U::U()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-2067185"></a>

## absl::CommandLineFlag::TryGet::U::~U

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 114 · function

```
absl::CommandLineFlag::TryGet::U::~U()
```

AST · строки 114–114

```
114 Вызывает value.~T()
```

<a id="sym-2067186"></a>

## absl::CommandLineFlag::Name

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 129 · prototype

```
absl::string_view absl::CommandLineFlag::Name() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067187"></a>

## absl::CommandLineFlag::Filename

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 134 · prototype

```
std::string absl::CommandLineFlag::Filename() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067188"></a>

## absl::CommandLineFlag::Help

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 139 · prototype

```
std::string absl::CommandLineFlag::Help() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067189"></a>

## absl::CommandLineFlag::IsRetired

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 144 · prototype

```
bool absl::CommandLineFlag::IsRetired() const
```

Комментарий исходника

```
absl::CommandLineFlag::IsRetired()

Returns true iff this object corresponds to retired flag.
```

<a id="sym-2067190"></a>

## absl::CommandLineFlag::DefaultValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 149 · prototype

```
std::string absl::CommandLineFlag::DefaultValue() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067191"></a>

## absl::CommandLineFlag::CurrentValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 154 · prototype

```
std::string absl::CommandLineFlag::CurrentValue() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067192"></a>

## absl::CommandLineFlag::ParseFrom

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 161 · prototype

```
bool absl::CommandLineFlag::ParseFrom(absl::string_view value,std::string * error)
```

Комментарий исходника

```
absl::CommandLineFlag::ParseFrom()

Sets the value of the flag based on specified string `value`. If the flag
was successfully set to new value, it returns true. Otherwise, sets `error`
to indicate the error, leaves the flag unchanged, and returns false.
```

<a id="sym-2067193"></a>

## absl::CommandLineFlag::~CommandLineFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 164 · prototype

```
absl::CommandLineFlag::~CommandLineFlag()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067194"></a>

## absl::CommandLineFlag::ParseFrom

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 177 · prototype

```
bool absl::CommandLineFlag::ParseFrom(absl::string_view value,flags_internal::FlagSettingMode set_mode,flags_internal::ValueSource source,std::string & error)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067195"></a>

## absl::CommandLineFlag::TypeId

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 183 · prototype

```
flags_internal::FlagFastTypeId absl::CommandLineFlag::TypeId() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067196"></a>

## absl::CommandLineFlag::SaveState

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 187 · prototype

```
std::unique_ptr<flags_internal::FlagStateInterface> absl::CommandLineFlag::SaveState()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067197"></a>

## absl::CommandLineFlag::Read

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 191 · prototype

```
void absl::CommandLineFlag::Read(void * dst) const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067198"></a>

## absl::CommandLineFlag::IsSpecifiedOnCommandLine

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 195 · prototype

```
bool absl::CommandLineFlag::IsSpecifiedOnCommandLine() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067199"></a>

## absl::CommandLineFlag::ValidateInputValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 198 · prototype

```
bool absl::CommandLineFlag::ValidateInputValue(absl::string_view value) const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067200"></a>

## absl::CommandLineFlag::CheckDefaultValueParsingRoundtrip

Source/ThirdParty/abseil/20240722.0/include/absl/flags/commandlineflag.h, строка 202 · prototype

```
void absl::CommandLineFlag::CheckDefaultValueParsingRoundtrip() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067201"></a>

## absl::GetFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/flag.h, строка 97 · function

```
ABSL_MUST_USE_RESULT T absl::GetFlag(const absl::Flag<T> & flag)
```

AST · строки 97–99

```
98 Возвращает flags_internal::FlagImplPeer::InvokeGet<T>(flag)
```

<a id="sym-2067202"></a>

## absl::SetFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/flag.h, строка 109 · function

```
void absl::SetFlag(absl::Flag<T> * flag,const T & v)
```

Передаёт управление flags_internal::FlagImplPeer::InvokeSet с аргументами *flag, v. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает flags_internal::FlagImplPeer::InvokeSet(*flag, v)
```

<a id="sym-2067203"></a>

## absl::SetFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/flag.h, строка 117 · function

```
void absl::SetFlag(absl::Flag<T> * flag,const V & v)
```

AST · строки 117–120

```
118 Объявляет — T value(v);
119 Вызывает flags_internal::FlagImplPeer::InvokeSet(*flag, value)
```

<a id="sym-2067204"></a>

## absl::GetFlagReflectionHandle

Source/ThirdParty/abseil/20240722.0/include/absl/flags/flag.h, строка 133 · function

```
const CommandLineFlag & absl::GetFlagReflectionHandle(const absl::Flag<T> & f)
```

Возвращает результат flags_internal::FlagImplPeer::InvokeReflect с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 133–135

```
134 Возвращает flags_internal::FlagImplPeer::InvokeReflect(f)
```

<a id="sym-2067205"></a>

## absl::flags_internal::FlagStateInterface::~FlagStateInterface

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/commandlineflag.h, строка 58 · prototype

```
absl::flags_internal::FlagStateInterface::~FlagStateInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067206"></a>

## absl::flags_internal::FlagStateInterface::Restore

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/commandlineflag.h, строка 61 · prototype

```
void absl::flags_internal::FlagStateInterface::Restore() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2067207"></a>

## absl::GetFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 60 · prototype

```
ABSL_MUST_USE_RESULT T absl::GetFlag(const absl::Flag<T> & flag)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067201)

<a id="sym-2067208"></a>

## absl::SetFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 63 · prototype

```
void absl::SetFlag(absl::Flag<T> * flag,const T & v)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067202)

<a id="sym-2067209"></a>

## absl::SetFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 66 · prototype

```
void absl::SetFlag(absl::Flag<T> * flag,const V & v)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067203)

<a id="sym-2067210"></a>

## absl::GetFlagReflectionHandle

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 69 · prototype

```
const CommandLineFlag & absl::GetFlagReflectionHandle(const absl::Flag<U> & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067211"></a>

## absl::flags_internal::FlagOps

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 93 · prototype

```
void * absl::flags_internal::FlagOps(FlagOp op,const void * v1,void * v2,void * v3)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067315)

Комментарий исходника

```
Forward declaration for Flag value specific operations.
```

<a id="sym-2067212"></a>

## absl::flags_internal::Alloc

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 96 · function

```
void * absl::flags_internal::Alloc(FlagOpFn op)
```

Возвращает результат op с аргументами FlagOp::kAlloc, nullptr, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает op(FlagOp::kAlloc, nullptr, nullptr, nullptr)
```

<a id="sym-2067213"></a>

## absl::flags_internal::Delete

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 100 · function

```
void absl::flags_internal::Delete(FlagOpFn op,void * obj)
```

Передаёт управление op с аргументами FlagOp::kDelete, nullptr, obj, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 100–102

```
101 Вызывает op(FlagOp::kDelete, nullptr, obj, nullptr)
```

<a id="sym-2067214"></a>

## absl::flags_internal::Copy

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 104 · function

```
void absl::flags_internal::Copy(FlagOpFn op,const void * src,void * dst)
```

Передаёт управление op с аргументами FlagOp::kCopy, src, dst, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 104–106

```
105 Вызывает op(FlagOp::kCopy, src, dst, nullptr)
```

<a id="sym-2067215"></a>

## absl::flags_internal::CopyConstruct

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 109 · function

```
void absl::flags_internal::CopyConstruct(FlagOpFn op,const void * src,void * dst)
```

Передаёт управление op с аргументами FlagOp::kCopyConstruct, src, dst, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает op(FlagOp::kCopyConstruct, src, dst, nullptr)
```

<a id="sym-2067216"></a>

## absl::flags_internal::Clone

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 113 · function

```
void * absl::flags_internal::Clone(FlagOpFn op,const void * obj)
```

AST · строки 113–117

```
114 Объявляет — void* res = flags_internal::Alloc(op);
115 Вызывает flags_internal::CopyConstruct(op, obj, res)
116 Возвращает res
```

<a id="sym-2067217"></a>

## absl::flags_internal::Parse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 119 · function

```
bool absl::flags_internal::Parse(FlagOpFn op,absl::string_view text,void * dst,std::string * error)
```

AST · строки 119–122

```
121 Возвращает op(FlagOp::kParse, &text, dst, error) != nullptr
```

<a id="sym-2067218"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 124 · function

```
std::string absl::flags_internal::Unparse(FlagOpFn op,const void * val)
```

AST · строки 124–128

```
125 Объявляет — std::string result;
126 Вызывает op(FlagOp::kUnparse, val, &result, nullptr)
127 Возвращает result
```

<a id="sym-2067219"></a>

## absl::flags_internal::Sizeof

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 130 · function

```
size_t absl::flags_internal::Sizeof(FlagOpFn op)
```

AST · строки 130–135

```
133 Возвращает static_cast<size_t>(reinterpret_cast<intptr_t>( op(FlagOp::kSizeof, nullptr, nullptr, nullptr)))
```

<a id="sym-2067220"></a>

## absl::flags_internal::FastTypeId

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 137 · function

```
FlagFastTypeId absl::flags_internal::FastTypeId(FlagOpFn op)
```

AST · строки 137–140

```
138 Возвращает reinterpret_cast<FlagFastTypeId>( op(FlagOp::kFastTypeId, nullptr, nullptr, nullptr))
```

<a id="sym-2067221"></a>

## absl::flags_internal::RuntimeTypeId

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 142 · function

```
const std::type_info * absl::flags_internal::RuntimeTypeId(FlagOpFn op)
```

AST · строки 142–145

```
143 Возвращает reinterpret_cast<const std::type_info*>( op(FlagOp::kRuntimeTypeId, nullptr, nullptr, nullptr))
```

<a id="sym-2067222"></a>

## absl::flags_internal::ValueOffset

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 150 · function

```
ptrdiff_t absl::flags_internal::ValueOffset(FlagOpFn op)
```

AST · строки 150–155

```
153 Возвращает static_cast<ptrdiff_t>(reinterpret_cast<intptr_t>( op(FlagOp::kValueOffset, nullptr, nullptr, nullptr)))
```

<a id="sym-2067223"></a>

## absl::flags_internal::GenRuntimeTypeId

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 159 · function

```
const std::type_info * absl::flags_internal::GenRuntimeTypeId()
```

AST · строки 159–165

```
160 Ветка препроцессора — #ifdef ABSL_INTERNAL_HAS_RTTI
161   Возвращает &typeid(T)
162   Ветка препроцессора — #else
163     Возвращает nullptr
```

<a id="sym-2067224"></a>

## absl::flags_internal::FixedCharArray::FromLiteralString

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 180 · function

```
FixedCharArray<N> absl::flags_internal::FixedCharArray::FromLiteralString(absl::string_view str,absl::index_sequence<I...>)
```

AST · строки 180–183

```
182 Возвращает (void)str, FixedCharArray<N>({{str[I]..., '\0'}})
```

<a id="sym-2067225"></a>

## absl::flags_internal::HelpStringAsArray

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 187 · function

```
FixedCharArray<N+1> absl::flags_internal::HelpStringAsArray(int)
```

AST · строки 187–190

```
188 Возвращает FixedCharArray<N + 1>::FromLiteralString( Gen::Value(), absl::make_index_sequence<N>{})
```

<a id="sym-2067226"></a>

## absl::flags_internal::HelpStringAsArray

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 193 · function

```
std::false_type absl::flags_internal::HelpStringAsArray(char)
```

AST · строки 193–195

```
194 Возвращает std::false_type{}
```

<a id="sym-2067227"></a>

## absl::flags_internal::FlagHelpMsg::FlagHelpMsg

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 198 · function

```
absl::flags_internal::FlagHelpMsg::FlagHelpMsg(const char * help_msg)
```

AST · строки 198–198

```
198 Инициализирует — : literal(help_msg)
198 Пустое тело функции.
```

<a id="sym-2067228"></a>

## absl::flags_internal::FlagHelpMsg::FlagHelpMsg

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 199 · function

```
absl::flags_internal::FlagHelpMsg::FlagHelpMsg(HelpGenFunc help_gen)
```

AST · строки 199–199

```
199 Инициализирует — : gen_func(help_gen)
199 Пустое тело функции.
```

<a id="sym-2067229"></a>

## absl::flags_internal::HelpArg

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 229 · function

```
FlagHelpArg absl::flags_internal::HelpArg(const FixedCharArray<N> & value)
```

AST · строки 229–231

```
230 Возвращает {FlagHelpMsg(value.value), FlagHelpKind::kLiteral}
```

<a id="sym-2067230"></a>

## absl::flags_internal::HelpArg

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 234 · function

```
FlagHelpArg absl::flags_internal::HelpArg(std::false_type)
```

AST · строки 234–236

```
235 Возвращает {FlagHelpMsg(&Gen::NonConst), FlagHelpKind::kGenFunc}
```

<a id="sym-2067231"></a>

## absl::flags_internal::FlagDefaultSrc::FlagDefaultSrc

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 246 · function

```
absl::flags_internal::FlagDefaultSrc::FlagDefaultSrc(FlagDfltGenFunc gen_func_arg)
```

AST · строки 246–247

```
247 Инициализирует — : gen_func(gen_func_arg)
247 Пустое тело функции.
```

<a id="sym-2067232"></a>

## absl::flags_internal::FlagDefaultSrc::ABSL_FLAGS_INTERNAL_BUILTIN_TYPES

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 252 · prototype

```
absl::flags_internal::FlagDefaultSrc::ABSL_FLAGS_INTERNAL_BUILTIN_TYPES(ABSL_FLAGS_INTERNAL_DFLT_FOR_TYPE)
```

[Одноимённые определения макроса](macros.md#macro-6)

<a id="sym-2067233"></a>

## absl::flags_internal::InitDefaultValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 276 · function

```
T absl::flags_internal::InitDefaultValue(T t)
```

AST · строки 276–278

```
277 Возвращает t
```

<a id="sym-2067234"></a>

## absl::flags_internal::InitDefaultValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 281 · function

```
T absl::flags_internal::InitDefaultValue(EmptyBraces)
```

AST · строки 281–283

```
282 Возвращает T{}
```

<a id="sym-2067235"></a>

## absl::flags_internal::DefaultArg

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 288 · function

```
FlagDefaultArg absl::flags_internal::DefaultArg(int)
```

AST · строки 288–290

```
289 Возвращает {FlagDefaultSrc(GenT{}.value), FlagDefaultKind::kOneWord}
```

<a id="sym-2067236"></a>

## absl::flags_internal::DefaultArg

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 293 · function

```
FlagDefaultArg absl::flags_internal::DefaultArg(char)
```

AST · строки 293–295

```
294 Возвращает {FlagDefaultSrc(&GenT::Gen), FlagDefaultKind::kGenFunc}
```

<a id="sym-2067237"></a>

## absl::flags_internal::StorageKind

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 327 · function

```
FlagValueStorageKind absl::flags_internal::StorageKind()
```

AST · строки 327–335

```
328 Возвращает FlagUseValueAndInitBitStorage<T>::value ? FlagValueStorageKind::kValueAndInitBit : FlagUseOneWordStorage<T>::value ? FlagValueStorageKind::kOneWordAtomic : FlagUseSequenceLockStorage<T>::value ? FlagValueStorageKind::kSequenceLocked : FlagValueStorageKind::kHeapAllocated
```

<a id="sym-2067238"></a>

## absl::flags_internal::FlagOneWordValue::Uninitialized

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 342 · function

```
int64_t absl::flags_internal::FlagOneWordValue::Uninitialized()
```

AST · строки 342–344

```
343 Возвращает static_cast<int64_t>(0xababababababababll)
```

<a id="sym-2067239"></a>

## absl::flags_internal::FlagOneWordValue::FlagOneWordValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 346 · function

```
absl::flags_internal::FlagOneWordValue::FlagOneWordValue()
```

AST · строки 346–346

```
346 Инициализирует — : value(Uninitialized())
346 Пустое тело функции.
```

<a id="sym-2067240"></a>

## absl::flags_internal::FlagOneWordValue::FlagOneWordValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 347 · function

```
absl::flags_internal::FlagOneWordValue::FlagOneWordValue(int64_t v)
```

AST · строки 347–347

```
347 Инициализирует — : value(v)
347 Пустое тело функции.
```

<a id="sym-2067241"></a>

## absl::flags_internal::MaskedPointer::RequiredAlignment

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 374 · function

```
int absl::flags_internal::MaskedPointer::RequiredAlignment()
```

AST · строки 374–374

```
374 Возвращает 4
```

<a id="sym-2067242"></a>

## absl::flags_internal::MaskedPointer::MaskedPointer

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 376 · function

```
absl::flags_internal::MaskedPointer::MaskedPointer(ptr_t rhs)
```

AST · строки 376–376

```
376 Инициализирует — : ptr_(rhs)
376 Пустое тело функции.
```

<a id="sym-2067243"></a>

## absl::flags_internal::MaskedPointer::MaskedPointer

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 377 · prototype

```
absl::flags_internal::MaskedPointer::MaskedPointer(ptr_t rhs,bool is_candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067244"></a>

## absl::flags_internal::MaskedPointer::Ptr

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 379 · function

```
void * absl::flags_internal::MaskedPointer::Ptr() const
```

AST · строки 379–382

```
380 Возвращает reinterpret_cast<void*>(reinterpret_cast<mask_t>(ptr_) & kPtrValueMask)
```

<a id="sym-2067245"></a>

## absl::flags_internal::MaskedPointer::AllowsUnprotectedRead

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 383 · function

```
bool absl::flags_internal::MaskedPointer::AllowsUnprotectedRead() const
```

AST · строки 383–386

```
384 Возвращает (reinterpret_cast<mask_t>(ptr_) & kAllowsUnprotectedRead) == kAllowsUnprotectedRead
```

<a id="sym-2067246"></a>

## absl::flags_internal::MaskedPointer::IsUnprotectedReadCandidate

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 387 · prototype

```
bool absl::flags_internal::MaskedPointer::IsUnprotectedReadCandidate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067247"></a>

## absl::flags_internal::MaskedPointer::HasBeenRead

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 388 · prototype

```
bool absl::flags_internal::MaskedPointer::HasBeenRead() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067248"></a>

## absl::flags_internal::MaskedPointer::Set

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 390 · prototype

```
void absl::flags_internal::MaskedPointer::Set(FlagOpFn op,const void * src,bool is_candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067249"></a>

## absl::flags_internal::MaskedPointer::MarkAsRead

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 391 · prototype

```
void absl::flags_internal::MaskedPointer::MarkAsRead()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067250"></a>

## absl::flags_internal::MaskedPointer::ApplyMask

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 404 · prototype

```
void absl::flags_internal::MaskedPointer::ApplyMask(mask_t mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067251"></a>

## absl::flags_internal::MaskedPointer::CheckMask

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 405 · prototype

```
bool absl::flags_internal::MaskedPointer::CheckMask(mask_t mask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067252"></a>

## absl::flags_internal::FlagMaskedPointerValue::FlagMaskedPointerValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 417 · function

```
absl::flags_internal::FlagMaskedPointerValue::FlagMaskedPointerValue(MaskedPointer::ptr_t initial_buffer)
```

AST · строки 417–418

```
418 Инициализирует — : value(MaskedPointer(initial_buffer))
418 Пустое тело функции.
```

<a id="sym-2067253"></a>

## absl::flags_internal::FlagValue::FlagValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 437 · function

```
absl::flags_internal::FlagValue::FlagValue()
```

AST · строки 437–437

```
437 Инициализирует — : FlagOneWordValue(0)
437 Пустое тело функции.
```

<a id="sym-2067254"></a>

## absl::flags_internal::FlagValue::Get

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 438 · function

```
bool absl::flags_internal::FlagValue::Get(const SequenceLock &,T & dst) const
```

AST · строки 438–449

```
439 Объявляет — int64_t storage = value.load(std::memory_order_acquire);
440 Если (ABSL_PREDICT_FALSE(storage == 0))
443   Операция — static_assert(offsetof(FlagValueAndInitBit<T>, init) == sizeof(T), "Unexpected memory layout of FlagValueAndInitBit");
445   Возвращает false
447 Записывает в dst значение absl::bit_cast<FlagValueAndInitBit<T>>(storage).value
448 Возвращает true
```

<a id="sym-2067255"></a>

## absl::flags_internal::FlagValue::FlagValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 458 · function

```
absl::flags_internal::FlagValue::FlagValue()
```

AST · строки 458–458

```
458 Инициализирует — : FlagOneWordValue()
458 Пустое тело функции.
```

<a id="sym-2067256"></a>

## absl::flags_internal::FlagValue::Get

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 459 · function

```
bool absl::flags_internal::FlagValue::Get(const SequenceLock &,T & dst) const
```

AST · строки 459–466

```
460 Объявляет — int64_t one_word_val = value.load(std::memory_order_acquire);
461 Если (ABSL_PREDICT_FALSE(one_word_val == FlagOneWordValue::Uninitialized()))
462   Возвращает false
464 Вызывает std::memcpy(&dst, static_cast<const void*>(&one_word_val), sizeof(T))
465 Возвращает true
```

<a id="sym-2067257"></a>

## absl::flags_internal::FlagValue::Get

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 477 · function

```
bool absl::flags_internal::FlagValue::Get(const SequenceLock & lock,T & dst) const
```

AST · строки 477–479

```
478 Возвращает lock.TryRead(&dst, value_words, sizeof(T))
```

<a id="sym-2067258"></a>

## absl::flags_internal::FlagValue::FlagValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 530 · function

```
absl::flags_internal::FlagValue::FlagValue()
```

AST · строки 530–530

```
530 Инициализирует — : FlagMaskedPointerValue(&buffer[0])
530 Пустое тело функции.
```

<a id="sym-2067259"></a>

## absl::flags_internal::FlagValue::Get

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 532 · function

```
bool absl::flags_internal::FlagValue::Get(const SequenceLock &,T & dst) const
```

AST · строки 532–540

```
533 Объявляет — MaskedPointer ptr_value = value.load(std::memory_order_acquire);
535 Если (ABSL_PREDICT_TRUE(ptr_value.AllowsUnprotectedRead()))
536   Операция — ::new (static_cast<void*>(&dst)) T(*static_cast<T*>(ptr_value.Ptr()))
537   Возвращает true
539 Возвращает false
```

<a id="sym-2067260"></a>

## absl::flags_internal::DynValueDeleter::DynValueDeleter

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 564 · prototype

```
absl::flags_internal::DynValueDeleter::DynValueDeleter(FlagOpFn op_arg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067261"></a>

## absl::flags_internal::DynValueDeleter::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 565 · prototype

```
void absl::flags_internal::DynValueDeleter::operator ()(void * ptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067262"></a>

## absl::flags_internal::FlagImpl::FlagImpl

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 581 · function

```
absl::flags_internal::FlagImpl::FlagImpl(const char * name,const char * filename,FlagOpFn op,FlagHelpArg help,FlagValueStorageKind value_kind,FlagDefaultArg default_arg)
```

AST · строки 581–595

```
584 Инициализирует — : name_(name), filename_(filename), op_(op), help_(help.source), help_source_kind_(static_cast<uint8_t>(help.kind)), value_storage_kind_(static_cast<uint8_t>(value_kind)), def_kind_(static_cast<uint8_t>(default_arg.kind)), modified_(false), on_command_line_(false), callback_(nullptr), default_value_(default_arg.source), data_guard_{}
595 Пустое тело функции.
```

<a id="sym-2067263"></a>

## absl::flags_internal::FlagImpl::ReadOneWord

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 598 · prototype

```
int64_t absl::flags_internal::FlagImpl::ReadOneWord() const
```

Комментарий исходника

```
Constant access methods
```

<a id="sym-2067264"></a>

## absl::flags_internal::FlagImpl::ReadOneBool

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 599 · prototype

```
bool absl::flags_internal::FlagImpl::ReadOneBool() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067265"></a>

## absl::flags_internal::FlagImpl::Read

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 600 · prototype

```
void absl::flags_internal::FlagImpl::Read(void * dst) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067266"></a>

## absl::flags_internal::FlagImpl::Read

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 601 · function

```
void absl::flags_internal::FlagImpl::Read(bool * value) const
```

Границы Ctags · строки 601–603

```
602 Записывает в *value значение ReadOneBool()
```

<a id="sym-2067267"></a>

## absl::flags_internal::FlagImpl::Read

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 608 · function

```
void absl::flags_internal::FlagImpl::Read(T * value) const
```

Границы Ctags · строки 608–611

```
609 Объявляет — int64_t v = ReadOneWord();
610 Вызывает std::memcpy(value, static_cast<const void*>(&v), sizeof(T))
```

<a id="sym-2067268"></a>

## absl::flags_internal::FlagImpl::Read

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 616 · function

```
void absl::flags_internal::FlagImpl::Read(T * value) const
```

Границы Ctags · строки 616–618

```
617 Записывает в *value значение absl::bit_cast<FlagValueAndInitBit<T>>(ReadOneWord()).value
```

<a id="sym-2067269"></a>

## absl::flags_internal::FlagImpl::Write

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 621 · prototype

```
void absl::flags_internal::FlagImpl::Write(const void * src)
```

Комментарий исходника

```
Mutating access methods
```

<a id="sym-2067270"></a>

## absl::flags_internal::FlagImpl::SetCallback

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 624 · prototype

```
void absl::flags_internal::FlagImpl::SetCallback(const FlagCallbackFunc mutation_callback)
```

Комментарий исходника

```
Interfaces to operate on callbacks.
```

<a id="sym-2067271"></a>

## absl::flags_internal::FlagImpl::InvokeCallback

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 626 · prototype

```
void absl::flags_internal::FlagImpl::InvokeCallback() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067272"></a>

## absl::flags_internal::FlagImpl::AssertValidType

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 634 · prototype

```
void absl::flags_internal::FlagImpl::AssertValidType(FlagFastTypeId type_id,const std::type_info * (* gen_rtti)()) const
```

Комментарий исходника

```
Used in read/write operations to validate source/target has correct type.
For example if flag is declared as absl::Flag<int> FLAGS_foo, a call to
absl::GetFlag(FLAGS_foo) validates that the type of FLAGS_foo is indeed
int. To do that we pass the assumed type id (which is deduced from type
int) as an argument `type_id`, which is in turn is validated against the
type id stored in flag object by flag definition statement.
```

<a id="sym-2067273"></a>

## absl::flags_internal::FlagImpl::DataGuard

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 643 · prototype

```
absl::Mutex * absl::flags_internal::FlagImpl::DataGuard() const
```

Комментарий исходника

```
Ensures that `data_guard_` is initialized and returns it.
```

<a id="sym-2067274"></a>

## absl::flags_internal::FlagImpl::MakeInitValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 646 · prototype

```
std::unique_ptr<void,DynValueDeleter> absl::flags_internal::FlagImpl::MakeInitValue() const
```

Комментарий исходника

```
Returns heap allocated value of type T initialized with default value.
```

<a id="sym-2067275"></a>

## absl::flags_internal::FlagImpl::Init

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 649 · prototype

```
void absl::flags_internal::FlagImpl::Init()
```

Комментарий исходника

```
Flag initialization called via absl::call_once.
```

<a id="sym-2067276"></a>

## absl::flags_internal::FlagImpl::OffsetValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 658 · prototype

```
StorageT * absl::flags_internal::FlagImpl::OffsetValue() const
```

Комментарий исходника

```
This is a shared helper routine which encapsulates most of the magic. Since
it is only used inside the three routines below, which are defined in
flag.cc, we can define it in that file as well.
```

<a id="sym-2067277"></a>

## absl::flags_internal::FlagImpl::AtomicBufferValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 661 · prototype

```
std::atomic<uint64_t> * absl::flags_internal::FlagImpl::AtomicBufferValue() const
```

Комментарий исходника

```
The same as above, but used for sequencelock-protected storage.
```

<a id="sym-2067278"></a>

## absl::flags_internal::FlagImpl::OneWordValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 665 · prototype

```
std::atomic<int64_t> & absl::flags_internal::FlagImpl::OneWordValue() const
```

Комментарий исходника

```
This is an accessor for a value stored as one word atomic. Returns a
mutable reference to an atomic value.
```

<a id="sym-2067279"></a>

## absl::flags_internal::FlagImpl::PtrStorage

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 667 · prototype

```
std::atomic<MaskedPointer> & absl::flags_internal::FlagImpl::PtrStorage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067280"></a>

## absl::flags_internal::FlagImpl::TryParse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 671 · prototype

```
std::unique_ptr<void,DynValueDeleter> absl::flags_internal::FlagImpl::TryParse(absl::string_view value,std::string & err) const
```

Комментарий исходника

```
Attempts to parse supplied `value` string. If parsing is successful,
returns new value. Otherwise returns nullptr.
```

<a id="sym-2067281"></a>

## absl::flags_internal::FlagImpl::StoreValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 675 · prototype

```
void absl::flags_internal::FlagImpl::StoreValue(const void * src,ValueSource source)
```

Комментарий исходника

```
Stores the flag value based on the pointer to the source.
```

<a id="sym-2067282"></a>

## absl::flags_internal::FlagImpl::ReadSequenceLockedData

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 681 · prototype

```
void absl::flags_internal::FlagImpl::ReadSequenceLockedData(void * dst) const
```

Комментарий исходника

```
Copy the flag data, protected by `seq_lock_` into `dst`.

REQUIRES: ValueStorageKind() == kSequenceLocked.
```

<a id="sym-2067283"></a>

## absl::flags_internal::FlagImpl::HelpSourceKind

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 684 · function

```
FlagHelpKind absl::flags_internal::FlagImpl::HelpSourceKind() const
```

AST · строки 684–686

```
685 Возвращает static_cast<FlagHelpKind>(help_source_kind_)
```

<a id="sym-2067284"></a>

## absl::flags_internal::FlagImpl::ValueStorageKind

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 687 · function

```
FlagValueStorageKind absl::flags_internal::FlagImpl::ValueStorageKind() const
```

AST · строки 687–689

```
688 Возвращает static_cast<FlagValueStorageKind>(value_storage_kind_)
```

<a id="sym-2067285"></a>

## absl::flags_internal::FlagImpl::DefaultKind

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 690 · function

```
FlagDefaultKind absl::flags_internal::FlagImpl::DefaultKind() const
```

Границы Ctags · строки 690–693

```
692 Возвращает static_cast<FlagDefaultKind>(def_kind_)
```

<a id="sym-2067286"></a>

## absl::flags_internal::FlagImpl::Name

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 696 · prototype

```
absl::string_view absl::flags_internal::FlagImpl::Name() const
```

Комментарий исходника

```
CommandLineFlag interface implementation
```

<a id="sym-2067287"></a>

## absl::flags_internal::FlagImpl::Filename

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 697 · prototype

```
std::string absl::flags_internal::FlagImpl::Filename() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067288"></a>

## absl::flags_internal::FlagImpl::Help

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 698 · prototype

```
std::string absl::flags_internal::FlagImpl::Help() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067289"></a>

## absl::flags_internal::FlagImpl::TypeId

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 699 · prototype

```
FlagFastTypeId absl::flags_internal::FlagImpl::TypeId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067290"></a>

## absl::flags_internal::FlagImpl::IsSpecifiedOnCommandLine

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 700 · prototype

```
bool absl::flags_internal::FlagImpl::IsSpecifiedOnCommandLine() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067291"></a>

## absl::flags_internal::FlagImpl::DefaultValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 702 · prototype

```
std::string absl::flags_internal::FlagImpl::DefaultValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067292"></a>

## absl::flags_internal::FlagImpl::CurrentValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 703 · prototype

```
std::string absl::flags_internal::FlagImpl::CurrentValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067293"></a>

## absl::flags_internal::FlagImpl::ValidateInputValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 704 · prototype

```
bool absl::flags_internal::FlagImpl::ValidateInputValue(absl::string_view value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067294"></a>

## absl::flags_internal::FlagImpl::CheckDefaultValueParsingRoundtrip

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 706 · prototype

```
void absl::flags_internal::FlagImpl::CheckDefaultValueParsingRoundtrip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067295"></a>

## absl::flags_internal::FlagImpl::ModificationCount

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 709 · prototype

```
int64_t absl::flags_internal::FlagImpl::ModificationCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067296"></a>

## absl::flags_internal::FlagImpl::SaveState

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 714 · prototype

```
std::unique_ptr<FlagStateInterface> absl::flags_internal::FlagImpl::SaveState()
```

Комментарий исходника

```
Interfaces to save and restore flags to/from persistent state.
Returns current flag state or nullptr if flag does not support
saving and restoring a state.
```

<a id="sym-2067297"></a>

## absl::flags_internal::FlagImpl::RestoreState

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 719 · prototype

```
bool absl::flags_internal::FlagImpl::RestoreState(const FlagState & flag_state)
```

Комментарий исходника

```
Restores the flag state to the supplied state object. If there is
nothing to restore returns false. Otherwise returns true.
```

<a id="sym-2067298"></a>

## absl::flags_internal::FlagImpl::ParseFrom

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 722 · prototype

```
bool absl::flags_internal::FlagImpl::ParseFrom(absl::string_view value,FlagSettingMode set_mode,ValueSource source,std::string & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067299"></a>

## absl::flags_internal::FlagImpl::DataGuard

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 761 · prototype

```
FlagCallback * callback_ ABSL_GUARDED_BY (*) absl::flags_internal::FlagImpl::DataGuard()
```

Комментарий исходника

```
Optional flag's callback and absl::Mutex to guard the invocations.
```

<a id="sym-2067300"></a>

## absl::flags_internal::Flag::Flag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 788 · function

```
absl::flags_internal::Flag::Flag(const char * name,const char * filename,FlagHelpArg help,const FlagDefaultArg default_arg)
```

AST · строки 788–792

```
790 Инициализирует — : impl_(name, filename, &FlagOps<T>, help, flags_internal::StorageKind<T>(), default_arg), value_()
792 Пустое тело функции.
```

<a id="sym-2067301"></a>

## absl::flags_internal::Flag::Name

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 795 · function

```
absl::string_view absl::flags_internal::Flag::Name() const
```

Возвращает результат impl_.Name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–795

```
795 Возвращает impl_.Name()
```

<a id="sym-2067302"></a>

## absl::flags_internal::Flag::Filename

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 796 · function

```
std::string absl::flags_internal::Flag::Filename() const
```

Возвращает результат impl_.Filename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 796–796

```
796 Возвращает impl_.Filename()
```

<a id="sym-2067303"></a>

## absl::flags_internal::Flag::Help

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 797 · function

```
std::string absl::flags_internal::Flag::Help() const
```

Возвращает результат impl_.Help без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–797

```
797 Возвращает impl_.Help()
```

<a id="sym-2067304"></a>

## absl::flags_internal::Flag::IsSpecifiedOnCommandLine

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 799 · function

```
bool absl::flags_internal::Flag::IsSpecifiedOnCommandLine() const
```

Возвращает результат impl_.IsSpecifiedOnCommandLine без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 799–801

```
800 Возвращает impl_.IsSpecifiedOnCommandLine()
```

<a id="sym-2067305"></a>

## absl::flags_internal::Flag::DefaultValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 802 · function

```
std::string absl::flags_internal::Flag::DefaultValue() const
```

Возвращает результат impl_.DefaultValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–802

```
802 Возвращает impl_.DefaultValue()
```

<a id="sym-2067306"></a>

## absl::flags_internal::Flag::CurrentValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 803 · function

```
std::string absl::flags_internal::Flag::CurrentValue() const
```

Возвращает результат impl_.CurrentValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–803

```
803 Возвращает impl_.CurrentValue()
```

<a id="sym-2067307"></a>

## absl::flags_internal::Flag::Get

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 810 · function

```
T absl::flags_internal::Flag::Get() const
```

AST · строки 810–827

```
812 Операция — union U { T value; U() {} ~U() { value.~T(); } }
817 Объявляет — U u;
819 Ветка препроцессора — #if !defined(NDEBUG)
820   Вызывает impl_.AssertValidType(base_internal::FastTypeId<T>(), &GenRuntimeTypeId<T>)
823 Если (ABSL_PREDICT_FALSE(!value_.Get(impl_.seq_lock_, u.value)))
824   Вызывает impl_.Read(&u.value)
826 Возвращает std::move(u.value)
```

<a id="sym-2067308"></a>

## absl::flags_internal::Flag::Get::U::U

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 814 · function

```
absl::flags_internal::Flag::Get::U::U()
```

AST · строки 814–814

```
814 Пустое тело функции.
```

<a id="sym-2067309"></a>

## absl::flags_internal::Flag::Get::U::~U

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 815 · function

```
absl::flags_internal::Flag::Get::U::~U()
```

AST · строки 815–815

```
815 Вызывает value.~T()
```

<a id="sym-2067310"></a>

## absl::flags_internal::Flag::Set

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 828 · function

```
void absl::flags_internal::Flag::Set(const T & v)
```

AST · строки 828–831

```
829 Вызывает impl_.AssertValidType(base_internal::FastTypeId<T>(), &GenRuntimeTypeId<T>)
830 Вызывает impl_.Write(&v)
```

<a id="sym-2067311"></a>

## absl::flags_internal::Flag::Reflect

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 834 · function

```
const CommandLineFlag & absl::flags_internal::Flag::Reflect() const
```

Границы Ctags · строки 834–834

```
834 Возвращает impl_
```

<a id="sym-2067312"></a>

## absl::flags_internal::FlagImplPeer::InvokeGet

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 850 · function

```
T absl::flags_internal::FlagImplPeer::InvokeGet(const FlagType & flag)
```

Возвращает результат flag.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–852

```
851 Возвращает flag.Get()
```

<a id="sym-2067313"></a>

## absl::flags_internal::FlagImplPeer::InvokeSet

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 854 · function

```
void absl::flags_internal::FlagImplPeer::InvokeSet(FlagType & flag,const T & v)
```

Передаёт управление flag.Set с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 854–856

```
855 Вызывает flag.Set(v)
```

<a id="sym-2067314"></a>

## absl::flags_internal::FlagImplPeer::InvokeReflect

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 858 · function

```
const CommandLineFlag & absl::flags_internal::FlagImplPeer::InvokeReflect(const FlagType & f)
```

Возвращает результат f.Reflect без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 858–860

```
859 Возвращает f.Reflect()
```

<a id="sym-2067315"></a>

## absl::flags_internal::FlagOps

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 866 · function

```
void * absl::flags_internal::FlagOps(FlagOp op,const void * v1,void * v2,void * v3)
```

AST · строки 866–920

```
867 Операция — struct AlignedSpace { alignas(MaskedPointer::RequiredAlignment()) alignas(T) char buf[sizeof(T)]; }
870 Операция — using Allocator = std::allocator<AlignedSpace>;
871 Выбор ветви — switch (op)
872   Ветка FlagOp::kAlloc
873     Объявляет — Allocator alloc;
874     Возвращает std::allocator_traits<Allocator>::allocate(alloc, 1)
876   Ветка FlagOp::kDelete
877     Объявляет — T* p = static_cast<T*>(v2);
878     Вызывает p->~T()
879     Объявляет — Allocator alloc;
880     Вызывает std::allocator_traits<Allocator>::deallocate( alloc, reinterpret_cast<AlignedSpace*>(p), 1)
882     Возвращает nullptr
884   Ветка FlagOp::kCopy
885     Записывает в *static_cast<T*>(v2) значение *static_cast<const T*>(v1)
886     Возвращает nullptr
887   Ветка FlagOp::kCopyConstruct
888     Операция — new (v2) T(*static_cast<const T*>(v1))
889     Возвращает nullptr
890   Ветка FlagOp::kSizeof
891     Возвращает reinterpret_cast<void*>(static_cast<uintptr_t>(sizeof(T)))
892   Ветка FlagOp::kFastTypeId
893     Возвращает const_cast<void*>(base_internal::FastTypeId<T>())
894   Ветка FlagOp::kRuntimeTypeId
895     Возвращает const_cast<std::type_info*>(GenRuntimeTypeId<T>())
896   Ветка FlagOp::kParse
899     Объявляет — T temp(*static_cast<T*>(v2));
900     Если (!absl::ParseFlag<T>(*static_cast<const absl::string_view*>(v1), &temp, static_cast<std::string*>(v3)))
902       Возвращает nullptr
904     Записывает в *static_cast<T*>(v2) значение std::move(temp)
905     Возвращает v2
907   Ветка FlagOp::kUnparse
908     Записывает в *static_cast<std::string*>(v2) значение absl::UnparseFlag<T>(*static_cast<const T*>(v1))
910     Возвращает nullptr
911   Ветка FlagOp::kValueOffset
914     Объявляет — size_t round_to = alignof(FlagValue<T>);
915     Объявляет — size_t offset = (sizeof(FlagImpl) + round_to - 1) / round_to * round_to;
916     Возвращает reinterpret_cast<void*>(offset)
919 Возвращает nullptr
```

<a id="sym-2067316"></a>

## absl::flags_internal::FlagRegistrar::FlagRegistrar

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 930 · function

```
absl::flags_internal::FlagRegistrar::FlagRegistrar(Flag<T> & flag,const char * filename)
```

AST · строки 930–934

```
931 Инициализирует — : flag_(flag)
932 Если (do_register)
933   Вызывает flags_internal::RegisterCommandLineFlag(flag_.impl_, filename)
```

<a id="sym-2067317"></a>

## absl::flags_internal::FlagRegistrar::OnUpdate

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 936 · function

```
FlagRegistrar absl::flags_internal::FlagRegistrar::OnUpdate(FlagCallbackFunc cb)
```

AST · строки 936–939

```
937 Вызывает flag_.impl_.SetCallback(cb)
938 Возвращает *this
```

<a id="sym-2067318"></a>

## absl::flags_internal::FlagRegistrar::operator FlagRegistrarEmpty

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 944 · function

```
absl::flags_internal::FlagRegistrar::operator FlagRegistrarEmpty() const
```

Границы Ctags · строки 944–944

```
944 Возвращает {}
```

<a id="sym-2067319"></a>

## absl::flags_internal::NumLeakedFlagValues

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/flag.h, строка 952 · prototype

```
uint64_t absl::flags_internal::NumLeakedFlagValues()
```

Комментарий исходника

```

Test only API
```

<a id="sym-2067320"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/parse.h, строка 29 · prototype

```
ABSL_DECLARE_FLAG(std::vector<std::string>,flagfile)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2067321"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/parse.h, строка 30 · prototype

```
ABSL_DECLARE_FLAG(std::vector<std::string>,fromenv)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2067322"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/parse.h, строка 31 · prototype

```
ABSL_DECLARE_FLAG(std::vector<std::string>,tryfromenv)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2067323"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/parse.h, строка 32 · prototype

```
ABSL_DECLARE_FLAG(std::vector<std::string>,undefok)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2067324"></a>

## absl::flags_internal::ParseCommandLineImpl

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/parse.h, строка 50 · prototype

```
std::vector<char * > absl::flags_internal::ParseCommandLineImpl(int argc,char * argv[],UsageFlagsAction usage_flag_action,OnUndefinedFlag undef_flag_action,std::ostream & error_help_output=std::cout)
```

Комментарий исходника

```
This is not a public interface. This interface exists to expose the ability
to change help output stream in case of parsing errors. This is used by
internal unit tests to validate expected outputs.
When this was written, `EXPECT_EXIT` only supported matchers on stderr,
but not on stdout.
```

<a id="sym-2067325"></a>

## absl::flags_internal::WasPresentOnCommandLine

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/parse.h, строка 60 · prototype

```
bool absl::flags_internal::WasPresentOnCommandLine(absl::string_view flag_name)
```

Комментарий исходника

```
Returns true if flag with specified name was either present on the original
command line or specified in flag file present on the original command line.
```

<a id="sym-2067326"></a>

## absl::flags_internal::GetMisspellingHints

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/parse.h, строка 64 · prototype

```
std::vector<std::string> absl::flags_internal::GetMisspellingHints(absl::string_view flag)
```

Комментарий исходника

```
Return existing flags similar to the parameter, in order to help in case of
misspellings.
```

<a id="sym-2067327"></a>

## absl::flags_internal::Basename

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/path_util.h, строка 34 · function

```
absl::string_view absl::flags_internal::Basename(absl::string_view filename)
```

AST · строки 34–40

```
35 Объявляет — auto last_slash_pos = filename.find_last_of("/\\");
37 Возвращает last_slash_pos == absl::string_view::npos ? filename : filename.substr(last_slash_pos + 1)
```

<a id="sym-2067328"></a>

## absl::flags_internal::Package

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/path_util.h, строка 50 · function

```
absl::string_view absl::flags_internal::Package(absl::string_view filename)
```

AST · строки 50–56

```
51 Объявляет — auto last_slash_pos = filename.find_last_of("/\\");
53 Возвращает last_slash_pos == absl::string_view::npos ? absl::string_view() : filename.substr(0, last_slash_pos + 1)
```

<a id="sym-2067329"></a>

## absl::flags_internal::PrivateHandleAccessor::TypeId

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/private_handle_accessor.h, строка 37 · prototype

```
FlagFastTypeId absl::flags_internal::PrivateHandleAccessor::TypeId(const CommandLineFlag & flag)
```

Комментарий исходника

```
Access to CommandLineFlag::TypeId.
```

<a id="sym-2067330"></a>

## absl::flags_internal::PrivateHandleAccessor::SaveState

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/private_handle_accessor.h, строка 40 · prototype

```
std::unique_ptr<FlagStateInterface> absl::flags_internal::PrivateHandleAccessor::SaveState(CommandLineFlag & flag)
```

Комментарий исходника

```
Access to CommandLineFlag::SaveState.
```

<a id="sym-2067331"></a>

## absl::flags_internal::PrivateHandleAccessor::IsSpecifiedOnCommandLine

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/private_handle_accessor.h, строка 43 · prototype

```
bool absl::flags_internal::PrivateHandleAccessor::IsSpecifiedOnCommandLine(const CommandLineFlag & flag)
```

Комментарий исходника

```
Access to CommandLineFlag::IsSpecifiedOnCommandLine.
```

<a id="sym-2067332"></a>

## absl::flags_internal::PrivateHandleAccessor::ValidateInputValue

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/private_handle_accessor.h, строка 46 · prototype

```
bool absl::flags_internal::PrivateHandleAccessor::ValidateInputValue(const CommandLineFlag & flag,absl::string_view value)
```

Комментарий исходника

```
Access to CommandLineFlag::ValidateInputValue.
```

<a id="sym-2067333"></a>

## absl::flags_internal::PrivateHandleAccessor::CheckDefaultValueParsingRoundtrip

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/private_handle_accessor.h, строка 50 · prototype

```
void absl::flags_internal::PrivateHandleAccessor::CheckDefaultValueParsingRoundtrip(const CommandLineFlag & flag)
```

Комментарий исходника

```
Access to CommandLineFlag::CheckDefaultValueParsingRoundtrip.
```

<a id="sym-2067334"></a>

## absl::flags_internal::PrivateHandleAccessor::ParseFrom

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/private_handle_accessor.h, строка 52 · prototype

```
bool absl::flags_internal::PrivateHandleAccessor::ParseFrom(CommandLineFlag & flag,absl::string_view value,flags_internal::FlagSettingMode set_mode,flags_internal::ValueSource source,std::string & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067335"></a>

## absl::flags_internal::ProgramInvocationName

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/program_name.h, строка 34 · prototype

```
std::string absl::flags_internal::ProgramInvocationName()
```

Комментарий исходника

```
Returns program invocation name or "UNKNOWN" if `SetProgramInvocationName()`
is never called. At the moment this is always set to argv[0] as part of
library initialization.
```

<a id="sym-2067336"></a>

## absl::flags_internal::ShortProgramInvocationName

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/program_name.h, строка 40 · prototype

```
std::string absl::flags_internal::ShortProgramInvocationName()
```

Комментарий исходника

```
Returns base name for program invocation name. For example, if
ProgramInvocationName() == "a/b/mybinary"
then
ShortProgramInvocationName() == "mybinary"
```

<a id="sym-2067337"></a>

## absl::flags_internal::SetProgramInvocationName

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/program_name.h, строка 44 · prototype

```
void absl::flags_internal::SetProgramInvocationName(absl::string_view prog_name_str)
```

Комментарий исходника

```
Sets program invocation name to a new value. Should only be called once
during program initialization, before any threads are spawned.
```

<a id="sym-2067338"></a>

## absl::flags_internal::ForEachFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/registry.h, строка 35 · prototype

```
void absl::flags_internal::ForEachFlag(std::function<void (CommandLineFlag &)> visitor)
```

Комментарий исходника

```
Executes specified visitor for each non-retired flag in the registry. While
callback are executed, the registry is locked and can't be changed.
```

<a id="sym-2067339"></a>

## absl::flags_internal::RegisterCommandLineFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/registry.h, строка 39 · prototype

```
bool absl::flags_internal::RegisterCommandLineFlag(CommandLineFlag &,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067340"></a>

## absl::flags_internal::FinalizeRegistry

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/registry.h, строка 41 · prototype

```
void absl::flags_internal::FinalizeRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067341"></a>

## absl::flags_internal::Retire

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/registry.h, строка 76 · prototype

```
void absl::flags_internal::Retire(const char * name,FlagFastTypeId type_id,char * buf)
```

Комментарий исходника

```
Retire flag with name "name" and type indicated by ops.
```

<a id="sym-2067342"></a>

## absl::flags_internal::RetiredFlag::Retire

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/registry.h, строка 85 · function

```
void absl::flags_internal::RetiredFlag::Retire(const char * flag_name)
```

AST · строки 85–87

```
86 Вызывает flags_internal::Retire(flag_name, base_internal::FastTypeId<T>(), buf_)
```

<a id="sym-2067343"></a>

## absl::flags_internal::AlignUp

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/sequence_lock.h, строка 33 · function

```
size_t absl::flags_internal::AlignUp(size_t x,size_t align)
```

AST · строки 33–35

```
34 Возвращает align * ((x + align - 1) / align)
```

<a id="sym-2067344"></a>

## absl::flags_internal::SequenceLock::SequenceLock

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/sequence_lock.h, строка 60 · function

```
absl::flags_internal::SequenceLock::SequenceLock()
```

AST · строки 60–60

```
60 Инициализирует — : lock_(kUninitialized)
60 Пустое тело функции.
```

<a id="sym-2067345"></a>

## absl::flags_internal::SequenceLock::MarkInitialized

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/sequence_lock.h, строка 63 · function

```
void absl::flags_internal::SequenceLock::MarkInitialized()
```

AST · строки 63–66

```
64 Вызывает assert(lock_.load(std::memory_order_relaxed) == kUninitialized)
65 Вызывает lock_.store(0, std::memory_order_release)
```

<a id="sym-2067346"></a>

## absl::flags_internal::SequenceLock::TryRead

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/sequence_lock.h, строка 80 · function

```
bool absl::flags_internal::SequenceLock::TryRead(void * dst,const std::atomic<uint64_t> * src,size_t size) const
```

AST · строки 80–91

```
83 Объявляет — int64_t seq_before = lock_.load(std::memory_order_acquire);
84 Если (ABSL_PREDICT_FALSE(seq_before & 1) == 1)
84   Возвращает false
85 Вызывает RelaxedCopyFromAtomic(dst, src, size)
88 Вызывает std::atomic_thread_fence(std::memory_order_acquire)
89 Объявляет — int64_t seq_after = lock_.load(std::memory_order_relaxed);
90 Возвращает ABSL_PREDICT_TRUE(seq_before == seq_after)
```

<a id="sym-2067347"></a>

## absl::flags_internal::SequenceLock::Write

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/sequence_lock.h, строка 99 · function

```
void absl::flags_internal::SequenceLock::Write(std::atomic<uint64_t> * dst,const void * src,size_t size)
```

AST · строки 99–118

```
104 Объявляет — int64_t orig_seq = lock_.load(std::memory_order_relaxed);
105 Вызывает assert((orig_seq & 1) == 0)
106 Вызывает lock_.store(orig_seq + 1, std::memory_order_relaxed)
113 Вызывает std::atomic_thread_fence(std::memory_order_release)
114 Вызывает RelaxedCopyToAtomic(dst, src, size)
117 Вызывает lock_.store(orig_seq + 2, std::memory_order_release)
```

<a id="sym-2067348"></a>

## absl::flags_internal::SequenceLock::ModificationCount

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/sequence_lock.h, строка 125 · function

```
int64_t absl::flags_internal::SequenceLock::ModificationCount() const
```

AST · строки 125–129

```
126 Объявляет — int64_t val = lock_.load(std::memory_order_relaxed);
127 Вызывает assert(val != kUninitialized && (val & 1) == 0)
128 Возвращает val / 2
```

<a id="sym-2067349"></a>

## absl::flags_internal::SequenceLock::IncrementModificationCount

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/sequence_lock.h, строка 134 · function

```
void absl::flags_internal::SequenceLock::IncrementModificationCount()
```

AST · строки 134–138

```
135 Объявляет — int64_t val = lock_.load(std::memory_order_relaxed);
136 Вызывает assert(val != kUninitialized)
137 Вызывает lock_.store(val + 2, std::memory_order_relaxed)
```

<a id="sym-2067350"></a>

## absl::flags_internal::SequenceLock::RelaxedCopyFromAtomic

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/sequence_lock.h, строка 143 · function

```
void absl::flags_internal::SequenceLock::RelaxedCopyFromAtomic(void * dst,const std::atomic<uint64_t> * src,size_t size)
```

AST · строки 143–157

```
145 Объявляет — char* dst_byte = static_cast<char*>(dst);
146 Цикл с условием — while (size >= sizeof(uint64_t))
147   Объявляет — uint64_t word = src->load(std::memory_order_relaxed);
148   Вызывает std::memcpy(dst_byte, &word, sizeof(word))
149   Обновляет dst_byte операцией += с sizeof(word)
150   Операция — src++
151   Обновляет size операцией -= с sizeof(word)
153 Если (size > 0)
154   Объявляет — uint64_t word = src->load(std::memory_order_relaxed);
155   Вызывает std::memcpy(dst_byte, &word, size)
```

<a id="sym-2067351"></a>

## absl::flags_internal::SequenceLock::RelaxedCopyToAtomic

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/sequence_lock.h, строка 161 · function

```
void absl::flags_internal::SequenceLock::RelaxedCopyToAtomic(std::atomic<uint64_t> * dst,const void * src,size_t size)
```

AST · строки 161–177

```
163 Объявляет — const char* src_byte = static_cast<const char*>(src);
164 Цикл с условием — while (size >= sizeof(uint64_t))
165   Объявляет — uint64_t word;
166   Вызывает std::memcpy(&word, src_byte, sizeof(word))
167   Вызывает dst->store(word, std::memory_order_relaxed)
168   Обновляет src_byte операцией += с sizeof(word)
169   Операция — dst++
170   Обновляет size операцией -= с sizeof(word)
172 Если (size > 0)
173   Объявляет — uint64_t word = 0;
174   Вызывает std::memcpy(&word, src_byte, size)
175   Вызывает dst->store(word, std::memory_order_relaxed)
```

<a id="sym-2067352"></a>

## absl::flags_internal::FlagHelp

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/usage.h, строка 53 · prototype

```
void absl::flags_internal::FlagHelp(std::ostream & out,const CommandLineFlag & flag,HelpFormat format=HelpFormat::kHumanReadable)
```

Комментарий исходника

```
Streams the help message describing `flag` to `out`.
The default value for `flag` is included in the output.
```

<a id="sym-2067353"></a>

## absl::flags_internal::FlagsHelp

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/usage.h, строка 65 · prototype

```
void absl::flags_internal::FlagsHelp(std::ostream & out,absl::string_view filter,HelpFormat format,absl::string_view program_usage_message)
```

Комментарий исходника

```
Produces the help messages for all flags matching the filter. A flag matches
the filter if it is defined in a file with a filename which includes
filter string as a substring. You can use '/' and '.' to restrict the
matching to a specific file names. For example:
FlagsHelp(out, "/path/to/file.");
restricts help to only flags which resides in files named like:
.../path/to/file.<ext>
for any extension 'ext'. If the filter is empty this function produces help
messages for all flags.
```

<a id="sym-2067354"></a>

## absl::flags_internal::HandleUsageFlags

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/usage.h, строка 74 · prototype

```
HelpMode absl::flags_internal::HandleUsageFlags(std::ostream & out,absl::string_view program_usage_message)
```

Комментарий исходника

```
If any of the 'usage' related command line flags (listed on the bottom of
this file) has been set this routine produces corresponding help message in
the specified output stream and returns HelpMode that was handled. Otherwise
it returns HelpMode::kNone.
```

<a id="sym-2067355"></a>

## absl::flags_internal::MaybeExit

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/usage.h, строка 80 · prototype

```
void absl::flags_internal::MaybeExit(HelpMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067356"></a>

## absl::flags_internal::GetFlagsHelpMatchSubstr

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/usage.h, строка 86 · prototype

```
std::string absl::flags_internal::GetFlagsHelpMatchSubstr()
```

Комментарий исходника

```
Returns substring to filter help output (--help=substr argument)
```

<a id="sym-2067357"></a>

## absl::flags_internal::GetFlagsHelpMode

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/usage.h, строка 88 · prototype

```
HelpMode absl::flags_internal::GetFlagsHelpMode()
```

Комментарий исходника

```
Returns the requested help mode.
```

<a id="sym-2067358"></a>

## absl::flags_internal::GetFlagsHelpFormat

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/usage.h, строка 90 · prototype

```
HelpFormat absl::flags_internal::GetFlagsHelpFormat()
```

Комментарий исходника

```
Returns the requested help format.
```

<a id="sym-2067359"></a>

## absl::flags_internal::SetFlagsHelpMatchSubstr

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/usage.h, строка 93 · prototype

```
void absl::flags_internal::SetFlagsHelpMatchSubstr(absl::string_view)
```

Комментарий исходника

```
These are corresponding setters to the attributes above.
```

<a id="sym-2067360"></a>

## absl::flags_internal::SetFlagsHelpMode

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/usage.h, строка 94 · prototype

```
void absl::flags_internal::SetFlagsHelpMode(HelpMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067361"></a>

## absl::flags_internal::SetFlagsHelpFormat

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/usage.h, строка 95 · prototype

```
void absl::flags_internal::SetFlagsHelpFormat(HelpFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067362"></a>

## absl::flags_internal::DeduceUsageFlags

Source/ThirdParty/abseil/20240722.0/include/absl/flags/internal/usage.h, строка 100 · prototype

```
bool absl::flags_internal::DeduceUsageFlags(absl::string_view name,absl::string_view value)
```

Комментарий исходника

```
Deduces usage flags from the input argument in a form --name=value or
--name. argument is already split into name and value before we call this
function.
```

<a id="sym-2067363"></a>

## absl::ParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 220 · prototype

```
ABSL_NAMESPACE_BEGIN bool absl::ParseFlag(absl::string_view input,T * dst,std::string * error)
```

Комментарий исходника

```
Forward declaration to be used inside composable flag parse/unparse
implementations
```

<a id="sym-2067364"></a>

## absl::UnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 222 · prototype

```
std::string absl::UnparseFlag(const T & v)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067402)

<a id="sym-2067365"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 227 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,bool *,std::string *)
```

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

Комментарий исходника

```
Overloads of `AbslParseFlag()` and `AbslUnparseFlag()` for fundamental types.
```

<a id="sym-2067366"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 228 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,short *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067367"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 229 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,unsigned short *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067368"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 230 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,int *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067369"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 231 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,unsigned int *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067370"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 232 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,long *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067371"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 233 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,unsigned long *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067372"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 234 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,long long *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067373"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 235 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,unsigned long long *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067374"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 237 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,absl::int128 *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067375"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 238 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,absl::uint128 *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067376"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 239 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,float *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067377"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 240 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,double *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067378"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 241 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,std::string *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067379"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 242 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,std::vector<std::string> *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 278](symbols-2068.md#sym-2067382)

<a id="sym-2067380"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 245 · function

```
bool absl::flags_internal::AbslParseFlag(absl::string_view text,absl::optional<T> * f,std::string * err)
```

AST · строки 245–256

```
247 Если (text.empty())
248   Записывает в *f значение absl::nullopt
249   Возвращает true
251 Объявляет — T value;
252 Если (!absl::ParseFlag(text, &value, err))
252   Возвращает false
254 Записывает в *f значение std::move(value)
255 Возвращает true
```

<a id="sym-2067381"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 260 · function

```
bool absl::flags_internal::AbslParseFlag(absl::string_view text,std::optional<T> * f,std::string * err)
```

AST · строки 260–271

```
262 Если (text.empty())
263   Записывает в *f значение std::nullopt
264   Возвращает true
266 Объявляет — T value;
267 Если (!absl::ParseFlag(text, &value, err))
267   Возвращает false
269 Записывает в *f значение std::move(value)
270 Возвращает true
```

<a id="sym-2067382"></a>

## absl::flags_internal::InvokeParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 275 · function

```
bool absl::flags_internal::InvokeParseFlag(absl::string_view input,T * dst,std::string * err)
```

Возвращает результат AbslParseFlag с аргументами input, dst, err. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–279

```
278 Возвращает AbslParseFlag(input, dst, err)
```

<a id="sym-2067383"></a>

## absl::flags_internal::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 284 · prototype

```
std::string absl::flags_internal::AbslUnparseFlag(absl::string_view v)
```

Употребления имени в той же области · [строка 303](symbols-2068.md#sym-2067387)

Комментарий исходника

```
Strings and std:: containers do not have the same overload resolution
considerations as fundamental types. Naming these 'AbslUnparseFlag' means we
can avoid the need for additional specializations of Unparse (below).
```

<a id="sym-2067384"></a>

## absl::flags_internal::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 285 · prototype

```
std::string absl::flags_internal::AbslUnparseFlag(const std::vector<std::string> &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 303](symbols-2068.md#sym-2067387)

<a id="sym-2067385"></a>

## absl::flags_internal::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 288 · function

```
std::string absl::flags_internal::AbslUnparseFlag(const absl::optional<T> & f)
```

AST · строки 288–290

```
289 Возвращает f.has_value() ? absl::UnparseFlag(*f) : ""
```

<a id="sym-2067386"></a>

## absl::flags_internal::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 294 · function

```
std::string absl::flags_internal::AbslUnparseFlag(const std::optional<T> & f)
```

AST · строки 294–296

```
295 Возвращает f.has_value() ? absl::UnparseFlag(*f) : ""
```

<a id="sym-2067387"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 300 · function

```
std::string absl::flags_internal::Unparse(const T & v)
```

Возвращает результат AbslUnparseFlag с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–304

```
303 Возвращает AbslUnparseFlag(v)
```

<a id="sym-2067388"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 307 · prototype

```
std::string absl::flags_internal::Unparse(bool v)
```

Комментарий исходника

```
Overloads for builtin types.
```

<a id="sym-2067389"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 308 · prototype

```
std::string absl::flags_internal::Unparse(short v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067390"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 309 · prototype

```
std::string absl::flags_internal::Unparse(unsigned short v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067391"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 310 · prototype

```
std::string absl::flags_internal::Unparse(int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067392"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 311 · prototype

```
std::string absl::flags_internal::Unparse(unsigned int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067393"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 312 · prototype

```
std::string absl::flags_internal::Unparse(long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067394"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 313 · prototype

```
std::string absl::flags_internal::Unparse(unsigned long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067395"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 314 · prototype

```
std::string absl::flags_internal::Unparse(long long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067396"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 315 · prototype

```
std::string absl::flags_internal::Unparse(unsigned long long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067397"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 316 · prototype

```
std::string absl::flags_internal::Unparse(absl::int128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067398"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 317 · prototype

```
std::string absl::flags_internal::Unparse(absl::uint128 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067399"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 318 · prototype

```
std::string absl::flags_internal::Unparse(float v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067400"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 319 · prototype

```
std::string absl::flags_internal::Unparse(double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067401"></a>

## absl::ParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 333 · function

```
bool absl::ParseFlag(absl::string_view input,T * dst,std::string * error)
```

Возвращает результат flags_internal::InvokeParseFlag с аргументами input, dst, error. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–335

```
334 Возвращает flags_internal::InvokeParseFlag(input, dst, error)
```

<a id="sym-2067402"></a>

## absl::UnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 347 · function

```
std::string absl::UnparseFlag(const T & v)
```

Возвращает результат flags_internal::Unparse с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–349

```
348 Возвращает flags_internal::Unparse(v)
```

<a id="sym-2067403"></a>

## absl::AbslParseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 355 · prototype

```
bool absl::AbslParseFlag(absl::string_view,absl::LogSeverity *,std::string *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067404"></a>

## absl::AbslUnparseFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/marshalling.h, строка 356 · prototype

```
std::string absl::AbslUnparseFlag(absl::LogSeverity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067405"></a>

## absl::UnrecognizedFlag::UnrecognizedFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/parse.h, строка 40 · function

```
absl::UnrecognizedFlag::UnrecognizedFlag(Source s,absl::string_view f)
```

AST · строки 40–41

```
41 Инициализирует — : source(s), flag_name(f)
41 Пустое тело функции.
```

<a id="sym-2067406"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/flags/parse.h, строка 49 · function

```
bool absl::operator ==(const UnrecognizedFlag & lhs,const UnrecognizedFlag & rhs)
```

AST · строки 49–52

```
51 Возвращает lhs.source == rhs.source && lhs.flag_name == rhs.flag_name
```

<a id="sym-2067407"></a>

## absl::flags_internal::ParseAbseilFlagsOnlyImpl

Source/ThirdParty/abseil/20240722.0/include/absl/flags/parse.h, строка 56 · prototype

```
HelpMode absl::flags_internal::ParseAbseilFlagsOnlyImpl(int argc,char * argv[],std::vector<char * > & positional_args,std::vector<UnrecognizedFlag> & unrecognized_flags,UsageFlagsAction usage_flag_action)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067408"></a>

## absl::ParseAbseilFlagsOnly

Source/ThirdParty/abseil/20240722.0/include/absl/flags/parse.h, строка 96 · prototype

```
void absl::ParseAbseilFlagsOnly(int argc,char * argv[],std::vector<char * > & positional_args,std::vector<UnrecognizedFlag> & unrecognized_flags)
```

Комментарий исходника

```
ParseAbseilFlagsOnly()

Parses a list of command-line arguments, passed in the `argc` and `argv[]`
parameters, into a set of Abseil Flag values, returning any unparsed
arguments in `positional_args` and `unrecognized_flags` output parameters.

This function classifies all the arguments (including content of the
flagfiles, if any) into one of the following groups:

* arguments specified as "--flag=value" or "--flag value" that match
registered or built-in Abseil Flags. These are "Abseil Flag arguments."
* arguments specified as "--flag" that are unrecognized as Abseil Flags
* arguments that are not specified as "--flag" are positional arguments
* arguments that follow the flag-terminating delimiter (`--`) are also
treated as positional arguments regardless of their syntax.

All of the deduced Abseil Flag arguments are then parsed into their
corresponding flag values. If any syntax errors are found in these arguments,
the binary exits with code 1.

This function also handles Abseil Flags built-in usage flags (e.g. --help)
if any were present on the command line.

All the remaining positional arguments including original program name
(argv[0]) are are returned in the `positional_args` output parameter.

All unrecognized flags that are not otherwise ignored are returned in the
`unrecognized_flags` output parameter. Note that the special `undefok`
flag allows you to specify flags which can be safely ignored; `undefok`
specifies these flags as a comma-separated list. Any unrecognized flags
that appear within `undefok` will therefore be ignored and not included in
the `unrecognized_flag` output parameter.
```

<a id="sym-2067409"></a>

## absl::ReportUnrecognizedFlags

Source/ThirdParty/abseil/20240722.0/include/absl/flags/parse.h, строка 104 · prototype

```
void absl::ReportUnrecognizedFlags(const std::vector<UnrecognizedFlag> & unrecognized_flags)
```

Комментарий исходника

```
ReportUnrecognizedFlags()

Reports an error to `stderr` for all non-ignored unrecognized flags in
the provided `unrecognized_flags` list.
```

<a id="sym-2067410"></a>

## absl::ParseCommandLine

Source/ThirdParty/abseil/20240722.0/include/absl/flags/parse.h, строка 125 · prototype

```
std::vector<char * > absl::ParseCommandLine(int argc,char * argv[])
```

Комментарий исходника

```
ParseCommandLine()

First parses Abseil Flags only from the command line according to the
description in `ParseAbseilFlagsOnly`. In addition this function handles
unrecognized and usage flags.

If any unrecognized flags are located they are reported using
`ReportUnrecognizedFlags`.

If any errors detected during command line parsing, this routine reports a
usage message and aborts the program.

If any built-in usage flags were specified on the command line (e.g.
`--help`), this function reports help messages and then gracefully exits the
program.

This function returns all the remaining positional arguments collected by
`ParseAbseilFlagsOnly`.
```

<a id="sym-2067411"></a>

## absl::FindCommandLineFlag

Source/ThirdParty/abseil/20240722.0/include/absl/flags/reflection.h, строка 44 · prototype

```
absl::CommandLineFlag * absl::FindCommandLineFlag(absl::string_view name)
```

Комментарий исходника

```
FindCommandLineFlag()

Returns the reflection handle of an Abseil flag of the specified name, or
`nullptr` if not found. This function will emit a warning if the name of a
'retired' flag is specified.
```

<a id="sym-2067412"></a>

## absl::GetAllFlags

Source/ThirdParty/abseil/20240722.0/include/absl/flags/reflection.h, строка 48 · prototype

```
absl::flat_hash_map<absl::string_view,absl::CommandLineFlag * > absl::GetAllFlags()
```

Комментарий исходника

```
Returns current state of the Flags registry in a form of mapping from flag
name to a flag reflection handle.
```

<a id="sym-2067413"></a>

## absl::FlagSaver::FlagSaver

Source/ThirdParty/abseil/20240722.0/include/absl/flags/reflection.h, строка 75 · prototype

```
absl::FlagSaver::FlagSaver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067414"></a>

## absl::FlagSaver::~FlagSaver

Source/ThirdParty/abseil/20240722.0/include/absl/flags/reflection.h, строка 76 · prototype

```
absl::FlagSaver::~FlagSaver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067415"></a>

## absl::FlagSaver::FlagSaver

Source/ThirdParty/abseil/20240722.0/include/absl/flags/reflection.h, строка 78 · prototype

```
absl::FlagSaver::FlagSaver(const FlagSaver &)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067416"></a>

## absl::FlagSaver::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/flags/reflection.h, строка 79 · prototype

```
void absl::FlagSaver::operator =(const FlagSaver &)
```

Явное объявление · строки 79–79

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067417"></a>

## absl::SetProgramUsageMessage

Source/ThirdParty/abseil/20240722.0/include/absl/flags/usage.h, строка 35 · prototype

```
ABSL_NAMESPACE_BEGIN void absl::SetProgramUsageMessage(absl::string_view new_usage_message)
```

Комментарий исходника

```
Sets the "usage" message to be used by help reporting routines.
For example:
absl::SetProgramUsageMessage(
absl::StrCat("This program does nothing.  Sample usage:\n", argv[0],
" <uselessarg1> <uselessarg2>"));
Do not include commandline flags in the usage: we do that for you!
Note: Calling SetProgramUsageMessage twice will trigger a call to std::exit.
```

<a id="sym-2067418"></a>

## absl::ProgramUsageMessage

Source/ThirdParty/abseil/20240722.0/include/absl/flags/usage.h, строка 38 · prototype

```
absl::string_view absl::ProgramUsageMessage()
```

Комментарий исходника

```
Returns the usage message set by SetProgramUsageMessage().
```

<a id="sym-2067419"></a>

## absl::SetFlagsUsageConfig

Source/ThirdParty/abseil/20240722.0/include/absl/flags/usage_config.h, строка 114 · prototype

```
void absl::SetFlagsUsageConfig(FlagsUsageConfig usage_config)
```

Комментарий исходника

```
SetFlagsUsageConfig()

Sets the usage reporting configuration callbacks. If any of the callbacks are
not set in usage_config instance, then the default value of the callback is
used.
```

<a id="sym-2067420"></a>

## absl::flags_internal::GetUsageConfig

Source/ThirdParty/abseil/20240722.0/include/absl/flags/usage_config.h, строка 118 · prototype

```
FlagsUsageConfig absl::flags_internal::GetUsageConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067421"></a>

## absl::flags_internal::ReportUsageError

Source/ThirdParty/abseil/20240722.0/include/absl/flags/usage_config.h, строка 120 · prototype

```
void absl::flags_internal::ReportUsageError(absl::string_view msg,bool is_fatal)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067422"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/abseil/20240722.0/include/absl/flags/usage_config.h, строка 130 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalReportFatalUsageError)
```

[Одноимённые определения макроса](macros.md#macro-9)

Комментарий исходника

```
Additional report of fatal usage error message before we std::exit. Error is
fatal if is_fatal argument to ReportUsageError is true.
```

<a id="sym-2067423"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 178 · prototype

```
absl::AnyInvocable::AnyInvocable()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067424"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 179 · function

```
absl::AnyInvocable::AnyInvocable(std::nullptr_t)
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-2067425"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 184 · prototype

```
absl::AnyInvocable::AnyInvocable(AnyInvocable &&)
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067426"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 193 · function

```
absl::AnyInvocable::AnyInvocable(F && f)
```

AST · строки 193–195

```
194 Инициализирует — : Impl(internal_any_invocable::ConversionConstruct(), std::forward<F>(f))
195 Пустое тело функции.
```

<a id="sym-2067427"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 208 · function

```
absl::AnyInvocable::AnyInvocable(absl::in_place_type_t<T>,Args &&...args)
```

AST · строки 208–214

```
209 Инициализирует — : Impl(absl::in_place_type<absl::decay_t<T>>, std::forward<Args>(args)...)
211 Операция — static_assert(std::is_same<T, absl::decay_t<T>>::value, "The explicit template argument of in_place_type is required " "to be an unqualified object type.");
```

<a id="sym-2067428"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 220 · function

```
absl::AnyInvocable::AnyInvocable(absl::in_place_type_t<T>,std::initializer_list<U> ilist,Args &&...args)
```

AST · строки 220–227

```
222 Инициализирует — : Impl(absl::in_place_type<absl::decay_t<T>>, ilist, std::forward<Args>(args)...)
224 Операция — static_assert(std::is_same<T, absl::decay_t<T>>::value, "The explicit template argument of in_place_type is required " "to be an unqualified object type.");
```

<a id="sym-2067429"></a>

## absl::AnyInvocable::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 234 · prototype

```
AnyInvocable & absl::AnyInvocable::operator =(AnyInvocable &&)
```

Явное объявление · строки 234–234

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2067430"></a>

## absl::AnyInvocable::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 238 · function

```
AnyInvocable & absl::AnyInvocable::operator =(std::nullptr_t)
```

Границы Ctags · строки 238–241

```
239 Вызывает this->Clear()
240 Возвращает *this
```

<a id="sym-2067431"></a>

## absl::AnyInvocable::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 250 · function

```
AnyInvocable & absl::AnyInvocable::operator =(F && f)
```

Границы Ctags · строки 250–253

```
251 Записывает в *this значение AnyInvocable(std::forward<F>(f))
252 Возвращает *this
```

<a id="sym-2067432"></a>

## absl::AnyInvocable::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 262 · function

```
AnyInvocable & absl::AnyInvocable::operator =(std::reference_wrapper<F> f)
```

Границы Ctags · строки 262–265

```
263 Записывает в *this значение AnyInvocable(f)
264 Возвращает *this
```

<a id="sym-2067433"></a>

## absl::AnyInvocable::~AnyInvocable

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 270 · prototype

```
absl::AnyInvocable::~AnyInvocable()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067434"></a>

## absl::AnyInvocable::swap

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 275 · function

```
void absl::AnyInvocable::swap(AnyInvocable & other)
```

Передаёт управление std::swap с аргументами *this, other. Сам вызов записан как отдельная инструкция.

AST · строки 275–275

```
275 Вызывает std::swap(*this, other)
```

<a id="sym-2067435"></a>

## absl::AnyInvocable::operator bool

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 290 · function

```
absl::AnyInvocable::operator bool() const
```

Возвращает результат this->HasValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 290–290

```
290 Возвращает this->HasValue()
```

<a id="sym-2067436"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 301 · function

```
bool absl::operator ==(const AnyInvocable & f,std::nullptr_t)
```

AST · строки 301–303

```
302 Возвращает !f.HasValue()
```

<a id="sym-2067437"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 306 · function

```
bool absl::operator ==(std::nullptr_t,const AnyInvocable & f)
```

AST · строки 306–308

```
307 Возвращает !f.HasValue()
```

<a id="sym-2067438"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 311 · function

```
bool absl::operator !=(const AnyInvocable & f,std::nullptr_t)
```

Возвращает результат f.HasValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–313

```
312 Возвращает f.HasValue()
```

<a id="sym-2067439"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 316 · function

```
bool absl::operator !=(std::nullptr_t,const AnyInvocable & f)
```

Возвращает результат f.HasValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–318

```
317 Возвращает f.HasValue()
```

<a id="sym-2067440"></a>

## absl::swap

Source/ThirdParty/abseil/20240722.0/include/absl/functional/any_invocable.h, строка 323 · function

```
void absl::swap(AnyInvocable & f1,AnyInvocable & f2)
```

Передаёт управление f1.swap с аргументами f2. Сам вызов записан как отдельная инструкция.

AST · строки 323–323

```
323 Вызывает f1.swap(f2)
```

<a id="sym-2067441"></a>

## absl::FunctionRef::FunctionRef

Source/ThirdParty/abseil/20240722.0/include/absl/functional/function_ref.h, строка 104 · function

```
absl::FunctionRef::FunctionRef(const F & f ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 104–108

```
105 Инициализирует — : invoker_(&absl::functional_internal::InvokeObject<F, R, Args...>)
106 Вызывает absl::functional_internal::AssertNonNull(f)
107 Записывает в ptr_.obj значение &f
```

<a id="sym-2067442"></a>

## absl::FunctionRef::FunctionRef

Source/ThirdParty/abseil/20240722.0/include/absl/functional/function_ref.h, строка 119 · function

```
absl::FunctionRef::FunctionRef(F * f)
```

AST · строки 119–123

```
120 Инициализирует — : invoker_(&absl::functional_internal::InvokeFunction<F*, R, Args...>)
121 Вызывает assert(f != nullptr)
122 Записывает в ptr_.fun значение reinterpret_cast<decltype(ptr_.fun)>(f)
```

<a id="sym-2067443"></a>

## absl::FunctionRef::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/functional/function_ref.h, строка 127 · prototype

```
FunctionRef & absl::FunctionRef::operator =(const FunctionRef & rhs)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067444"></a>

## absl::FunctionRef::FunctionRef

Source/ThirdParty/abseil/20240722.0/include/absl/functional/function_ref.h, строка 128 · prototype

```
absl::FunctionRef::FunctionRef(const FunctionRef & rhs)
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067445"></a>

## absl::FunctionRef::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/functional/function_ref.h, строка 131 · function

```
R absl::FunctionRef::operator ()(Args...args) const
```

AST · строки 131–133

```
132 Возвращает invoker_(ptr_, std::forward<Args>(args)...)
```

<a id="sym-2067446"></a>

## absl::internal_any_invocable::InvokeR

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 131 · function

```
void absl::internal_any_invocable::InvokeR(F && f,P &&...args)
```

AST · строки 131–133

```
132 Вызывает absl::base_internal::invoke(std::forward<F>(f), std::forward<P>(args)...)
```

<a id="sym-2067447"></a>

## absl::internal_any_invocable::InvokeR

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 137 · function

```
ReturnType absl::internal_any_invocable::InvokeR(F && f,P &&...args)
```

AST · строки 137–148

```
139 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
140   Операция — #pragma GCC diagnostic push
141   Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
143 Возвращает absl::base_internal::invoke(std::forward<F>(f), std::forward<P>(args)...)
145 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(12, 0)
146   Операция — #pragma GCC diagnostic pop
```

<a id="sym-2067448"></a>

## absl::internal_any_invocable::ForwardImpl

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 163 · prototype

```
T absl::internal_any_invocable::ForwardImpl(std::true_type)
```

Комментарий исходника

```


A metafunction that takes a "T" corresponding to a parameter type of the
user's specified function type, and yields the parameter type to use for the
type-erased invoker. In order to prevent observable moves, this must be
either a reference or, if the type is trivial, the original parameter type
itself. Since the parameter type may be incomplete at the point that this
metafunction is used, we can only do this optimization for scalar types
rather than for any trivial type.
```

<a id="sym-2067449"></a>

## absl::internal_any_invocable::ForwardImpl

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 166 · prototype

```
T && absl::internal_any_invocable::ForwardImpl(std::false_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067450"></a>

## absl::internal_any_invocable::ObjectInLocalStorage

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 206 · function

```
T & absl::internal_any_invocable::ObjectInLocalStorage(TypeErasedState * const state)
```

Границы Ctags · строки 206–227

```
208 Ветка препроцессора — #if defined(__cpp_lib_launder) && __cpp_lib_launder >= 201606L
209   Возвращает *std::launder(reinterpret_cast<T*>(&state->storage))
210   Ветка препроцессора — #elif ABSL_HAVE_BUILTIN(__builtin_launder)
211     Возвращает *__builtin_launder(reinterpret_cast<T*>(&state->storage))
212     Ветка препроцессора — #else
217       Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
218         Операция — #pragma GCC diagnostic push
219         Операция — #pragma GCC diagnostic ignored "-Wstrict-aliasing"
221       Возвращает *reinterpret_cast<T*>(&state->storage)
222       Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
223         Операция — #pragma GCC diagnostic pop
```

<a id="sym-2067451"></a>

## absl::internal_any_invocable::EmptyManager

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 244 · function

```
void absl::internal_any_invocable::EmptyManager(FunctionToCall,TypeErasedState *,TypeErasedState *)
```

AST · строки 244–246

```
246 Пустое тело функции.
```

<a id="sym-2067452"></a>

## absl::internal_any_invocable::LocalManagerTrivial

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 250 · function

```
void absl::internal_any_invocable::LocalManagerTrivial(FunctionToCall,TypeErasedState * const from,TypeErasedState * const to)
```

AST · строки 250–270

```
266 Записывает в *to значение *from
```

<a id="sym-2067453"></a>

## absl::internal_any_invocable::LocalManagerNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 275 · function

```
void absl::internal_any_invocable::LocalManagerNontrivial(FunctionToCall operation,TypeErasedState * const from,TypeErasedState * const to)
```

AST · строки 275–295

```
278 Операция — static_assert(IsStoredLocally<T>::value, "Local storage must only be used for supported types.");
280 Операция — static_assert(!std::is_trivially_copyable<T>::value, "Locally stored types must be trivially copyable.");
283 Объявляет — T& from_object = (ObjectInLocalStorage<T>)(from);
285 Выбор ветви — switch (operation)
286   Ветка FunctionToCall::relocate_from_to
288     Операция — ::new (static_cast<void*>(&to->storage)) T(std::move(from_object))
289     Операция — ABSL_FALLTHROUGH_INTENDED
290   Ветка FunctionToCall::dispose
291     Вызывает from_object.~T()
292     Завершает вызов без значения
294 Вызывает ABSL_UNREACHABLE()
```

<a id="sym-2067454"></a>

## absl::internal_any_invocable::LocalInvoker

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 301 · function

```
ReturnType absl::internal_any_invocable::LocalInvoker(TypeErasedState * const state,ForwardedParameterType<P>...args)
```

AST · строки 301–312

```
304 Операция — using RawT = RemoveCVRef<QualTRef>;
305 Операция — static_assert( IsStoredLocally<RawT>::value, "Target object must be in local storage in order to be invoked from it.");
309 Объявляет — auto& f = (ObjectInLocalStorage<RawT>)(state);
310 Возвращает (InvokeR<ReturnType>)(static_cast<QualTRef>(f), static_cast<ForwardedParameterType<P>>(args)...)
```

<a id="sym-2067455"></a>

## absl::internal_any_invocable::RemoteManagerTrivial

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 316 · function

```
void absl::internal_any_invocable::RemoteManagerTrivial(FunctionToCall operation,TypeErasedState * const from,TypeErasedState * const to)
```

AST · строки 316–333

```
319 Выбор ветви — switch (operation)
320   Ветка FunctionToCall::relocate_from_to
322     Записывает в to->remote значение from->remote
323     Завершает вызов без значения
324   Ветка FunctionToCall::dispose
325   Ветка препроцессора — #if defined(__cpp_sized_deallocation)
326     Вызывает ::operator delete(from->remote.target, from->remote.size)
327     Ветка препроцессора — #else // __cpp_sized_deallocation
328       Вызывает ::operator delete(from->remote.target)
330   Завершает вызов без значения
332 Вызывает ABSL_UNREACHABLE()
```

<a id="sym-2067456"></a>

## absl::internal_any_invocable::RemoteManagerNontrivial

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 338 · function

```
void absl::internal_any_invocable::RemoteManagerNontrivial(FunctionToCall operation,TypeErasedState * const from,TypeErasedState * const to)
```

AST · строки 338–355

```
341 Операция — static_assert(!IsStoredLocally<T>::value, "Remote storage must only be used for types that do not " "qualify for local storage.");
345 Выбор ветви — switch (operation)
346   Ветка FunctionToCall::relocate_from_to
348     Записывает в to->remote.target значение from->remote.target
349     Завершает вызов без значения
350   Ветка FunctionToCall::dispose
351     Операция — ::delete static_cast<T*>(from->remote.target)
352     Завершает вызов без значения
354 Вызывает ABSL_UNREACHABLE()
```

<a id="sym-2067457"></a>

## absl::internal_any_invocable::RemoteInvoker

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 359 · function

```
ReturnType absl::internal_any_invocable::RemoteInvoker(TypeErasedState * const state,ForwardedParameterType<P>...args)
```

AST · строки 359–370

```
362 Операция — using RawT = RemoveCVRef<QualTRef>;
363 Операция — static_assert(!IsStoredLocally<RawT>::value, "Target object must be in remote storage in order to be " "invoked from it.");
367 Объявляет — auto& f = *static_cast<RawT*>(state->remote.target);
368 Возвращает (InvokeR<ReturnType>)(static_cast<QualTRef>(f), static_cast<ForwardedParameterType<P>>(args)...)
```

<a id="sym-2067458"></a>

## absl::internal_any_invocable::TrivialDeleter::TrivialDeleter

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 406 · function

```
absl::internal_any_invocable::TrivialDeleter::TrivialDeleter(std::size_t size)
```

AST · строки 406–406

```
406 Инициализирует — : size_(size)
406 Пустое тело функции.
```

<a id="sym-2067459"></a>

## absl::internal_any_invocable::TrivialDeleter::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 408 · function

```
void absl::internal_any_invocable::TrivialDeleter::operator ()(void * target) const
```

AST · строки 408–410

```
409 Вызывает ::operator delete(target, size_)
```

<a id="sym-2067460"></a>

## absl::internal_any_invocable::TrivialDeleter::TrivialDeleter

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 418 · function

```
absl::internal_any_invocable::TrivialDeleter::TrivialDeleter(std::size_t)
```

AST · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-2067461"></a>

## absl::internal_any_invocable::TrivialDeleter::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 420 · function

```
void absl::internal_any_invocable::TrivialDeleter::operator ()(void * target) const
```

AST · строки 420–420

```
420 Вызывает ::operator delete(target)
```

<a id="sym-2067462"></a>

## absl::internal_any_invocable::IsCompatibleConversion

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 427 · function

```
bool absl::internal_any_invocable::IsCompatibleConversion(void *,void *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 427–427

```
427 Возвращает false
```

<a id="sym-2067463"></a>

## absl::internal_any_invocable::IsCompatibleConversion

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 429 · function

```
bool absl::internal_any_invocable::IsCompatibleConversion(CoreImpl<NoExceptSrc,T...> *,CoreImpl<NoExceptDest,T...> *)
```

AST · строки 429–432

```
431 Возвращает !NoExceptDest || NoExceptSrc
```

<a id="sym-2067464"></a>

## absl::internal_any_invocable::CoreImpl::CoreImpl

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 441 · function

```
absl::internal_any_invocable::CoreImpl::CoreImpl()
```

AST · строки 441–441

```
441 Инициализирует — : manager_(EmptyManager), invoker_(nullptr)
441 Пустое тело функции.
```

<a id="sym-2067465"></a>

## absl::internal_any_invocable::CoreImpl::CoreImpl

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 454 · function

```
absl::internal_any_invocable::CoreImpl::CoreImpl(TypedConversionConstruct<QualDecayedTRef>,F && f)
```

AST · строки 454–470

```
455 Операция — using DecayedT = RemoveCVRef<QualDecayedTRef>;
457 Объявляет — constexpr TargetType kTargetType = (std::is_pointer<DecayedT>::value || std::is_member_pointer<DecayedT>::value) ? TargetType::kPointer : IsCompatibleAnyInvocable<DecayedT>::value ? TargetType::kCompatibleAnyInvocable : IsAnyInvocable<DecayedT>::value ? TargetType::kIncompatibleAnyInvocable : TargetType::kOther;
469 Вызывает Initialize<kTargetType, QualDecayedTRef>(std::forward<F>(f))
```

<a id="sym-2067466"></a>

## absl::internal_any_invocable::CoreImpl::CoreImpl

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 476 · function

```
absl::internal_any_invocable::CoreImpl::CoreImpl(absl::in_place_type_t<QualTRef>,Args &&...args)
```

AST · строки 476–478

```
477 Вызывает InitializeStorage<QualTRef>(std::forward<Args>(args)...)
```

<a id="sym-2067467"></a>

## absl::internal_any_invocable::CoreImpl::CoreImpl

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 480 · function

```
absl::internal_any_invocable::CoreImpl::CoreImpl(CoreImpl && other)
```

AST · строки 480–486

```
481 Вызывает other.manager_(FunctionToCall::relocate_from_to, &other.state_, &state_)
482 Записывает в manager_ значение other.manager_
483 Записывает в invoker_ значение other.invoker_
484 Записывает в other.manager_ значение EmptyManager
485 Записывает в other.invoker_ значение nullptr
```

<a id="sym-2067468"></a>

## absl::internal_any_invocable::CoreImpl::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 488 · function

```
CoreImpl & absl::internal_any_invocable::CoreImpl::operator =(CoreImpl && other)
```

Границы Ctags · строки 488–506

```
496 Вызывает Clear()
499 Вызывает other.manager_(FunctionToCall::relocate_from_to, &other.state_, &state_)
500 Записывает в manager_ значение other.manager_
501 Записывает в invoker_ значение other.invoker_
502 Записывает в other.manager_ значение EmptyManager
503 Записывает в other.invoker_ значение nullptr
505 Возвращает *this
```

<a id="sym-2067469"></a>

## absl::internal_any_invocable::CoreImpl::~CoreImpl

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 508 · function

```
absl::internal_any_invocable::CoreImpl::~CoreImpl()
```

Передаёт управление manager_ с аргументами FunctionToCall::dispose, &state_, &state_. Сам вызов записан как отдельная инструкция.

AST · строки 508–508

```
508 Вызывает manager_(FunctionToCall::dispose, &state_, &state_)
```

<a id="sym-2067470"></a>

## absl::internal_any_invocable::CoreImpl::HasValue

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 511 · function

```
bool absl::internal_any_invocable::CoreImpl::HasValue() const
```

Результат определяет оператор != для левого операнда invoker_ и правого операнда nullptr.

AST · строки 511–511

```
511 Возвращает invoker_ != nullptr
```

<a id="sym-2067471"></a>

## absl::internal_any_invocable::CoreImpl::Clear

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 514 · function

```
void absl::internal_any_invocable::CoreImpl::Clear()
```

AST · строки 514–518

```
515 Вызывает manager_(FunctionToCall::dispose, &state_, &state_)
516 Записывает в manager_ значение EmptyManager
517 Записывает в invoker_ значение nullptr
```

<a id="sym-2067472"></a>

## absl::internal_any_invocable::CoreImpl::Initialize

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 522 · function

```
void absl::internal_any_invocable::CoreImpl::Initialize(F && f)
```

AST · строки 522–543

```
528 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
529   Операция — #pragma GCC diagnostic push
530   Операция — #pragma GCC diagnostic ignored "-Wpragmas"
531   Операция — #pragma GCC diagnostic ignored "-Waddress"
532   Операция — #pragma GCC diagnostic ignored "-Wnonnull-compare"
534 Если (static_cast<RemoveCVRef<QualDecayedTRef>>(f) == nullptr)
535   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
536     Операция — #pragma GCC diagnostic pop
538   Записывает в manager_ значение EmptyManager
539   Записывает в invoker_ значение nullptr
540   Завершает вызов без значения
542 Вызывает InitializeStorage<QualDecayedTRef>(std::forward<F>(f))
```

<a id="sym-2067473"></a>

## absl::internal_any_invocable::CoreImpl::Initialize

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 548 · function

```
void absl::internal_any_invocable::CoreImpl::Initialize(F && f)
```

AST · строки 548–556

```
550 Вызывает f.manager_(FunctionToCall::relocate_from_to, &f.state_, &state_)
551 Записывает в manager_ значение f.manager_
552 Записывает в invoker_ значение f.invoker_
554 Записывает в f.manager_ значение EmptyManager
555 Записывает в f.invoker_ значение nullptr
```

<a id="sym-2067474"></a>

## absl::internal_any_invocable::CoreImpl::Initialize

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 561 · function

```
void absl::internal_any_invocable::CoreImpl::Initialize(F && f)
```

AST · строки 561–568

```
562 Если (f.HasValue())
563   Вызывает InitializeStorage<QualDecayedTRef>(std::forward<F>(f))
564 Иначе
565   Записывает в manager_ значение EmptyManager
566   Записывает в invoker_ значение nullptr
```

<a id="sym-2067475"></a>

## absl::internal_any_invocable::CoreImpl::Initialize

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 572 · function

```
void absl::internal_any_invocable::CoreImpl::Initialize(F && f)
```

AST · строки 572–574

```
573 Вызывает InitializeStorage<QualDecayedTRef>(std::forward<F>(f))
```

<a id="sym-2067476"></a>

## absl::internal_any_invocable::CoreImpl::InitializeStorage

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 580 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeStorage(Args &&...args)
```

AST · строки 580–588

```
581 Операция — using RawT = RemoveCVRef<QualTRef>;
582 Операция — ::new (static_cast<void*>(&state_.storage)) RawT(std::forward<Args>(args)...)
585 Записывает в invoker_ значение LocalInvoker<SigIsNoexcept, ReturnType, QualTRef, P...>
587 Вызывает InitializeLocalManager<RawT>()
```

<a id="sym-2067477"></a>

## absl::internal_any_invocable::CoreImpl::InitializeStorage

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 594 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeStorage(Args &&...args)
```

AST · строки 594–599

```
595 Вызывает InitializeRemoteManager<RemoveCVRef<QualTRef>>(std::forward<Args>(args)...)
598 Записывает в invoker_ значение RemoteInvoker<SigIsNoexcept, ReturnType, QualTRef, P...>
```

<a id="sym-2067478"></a>

## absl::internal_any_invocable::CoreImpl::InitializeLocalManager

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 603 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeLocalManager()
```

Выполняет присваивание manager_ из LocalManagerTrivial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 603–605

```
604 Записывает в manager_ значение LocalManagerTrivial
```

<a id="sym-2067479"></a>

## absl::internal_any_invocable::CoreImpl::InitializeLocalManager

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 609 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeLocalManager()
```

AST · строки 609–611

```
610 Записывает в manager_ значение LocalManagerNontrivial<T>
```

<a id="sym-2067480"></a>

## absl::internal_any_invocable::CoreImpl::InitializeRemoteManager

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 621 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeRemoteManager(Args &&...args)
```

AST · строки 621–629

```
623 Объявляет — std::unique_ptr<void, TrivialDeleter> uninitialized_target( ::operator new(sizeof(T)), TrivialDeleter(sizeof(T)));
625 Операция — ::new (uninitialized_target.get()) T(std::forward<Args>(args)...)
626 Записывает в state_.remote.target значение uninitialized_target.release()
627 Записывает в state_.remote.size значение sizeof(T)
628 Записывает в manager_ значение RemoteManagerTrivial
```

<a id="sym-2067481"></a>

## absl::internal_any_invocable::CoreImpl::InitializeRemoteManager

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/any_invocable.h, строка 633 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeRemoteManager(Args &&...args)
```

AST · строки 633–636

```
634 Записывает в state_.remote.target значение ::new T(std::forward<Args>(args)...)
635 Записывает в manager_ значение RemoteManagerNontrivial<T>
```

<a id="sym-2067482"></a>

## absl::functional_internal::Apply

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/front_binder.h, строка 35 · function

```
R absl::functional_internal::Apply(Tuple && bound,absl::index_sequence<Idx...>,Args &&...free)
```

AST · строки 35–39

```
36 Возвращает base_internal::invoke( std::forward<Tuple>(bound).template get<Idx>()..., std::forward<Args>(free)...)
```

<a id="sym-2067483"></a>

## absl::functional_internal::FrontBinder::FrontBinder

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/front_binder.h, строка 50 · function

```
absl::functional_internal::FrontBinder::FrontBinder(absl::in_place_t,Ts &&...ts)
```

AST · строки 50–51

```
51 Инициализирует — : bound_args_(std::forward<Ts>(ts)...)
51 Пустое тело функции.
```

<a id="sym-2067484"></a>

## absl::functional_internal::FrontBinder::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/front_binder.h, строка 55 · function

```
R absl::functional_internal::FrontBinder::operator ()(FreeArgs &&...free_args)
```

AST · строки 55–58

```
56 Возвращает functional_internal::Apply<R>(bound_args_, Idx(), std::forward<FreeArgs>(free_args)...)
```

<a id="sym-2067485"></a>

## absl::functional_internal::FrontBinder::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/front_binder.h, строка 63 · function

```
R absl::functional_internal::FrontBinder::operator ()(FreeArgs &&...free_args) const
```

AST · строки 63–66

```
64 Возвращает functional_internal::Apply<R>(bound_args_, Idx(), std::forward<FreeArgs>(free_args)...)
```

<a id="sym-2067486"></a>

## absl::functional_internal::FrontBinder::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/front_binder.h, строка 70 · function

```
R absl::functional_internal::FrontBinder::operator ()(FreeArgs &&...free_args)
```

AST · строки 70–75

```
73 Возвращает functional_internal::Apply<R>(std::move(bound_args_), Idx(), std::forward<FreeArgs>(free_args)...)
```

<a id="sym-2067487"></a>

## absl::functional_internal::FrontBinder::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/front_binder.h, строка 80 · function

```
R absl::functional_internal::FrontBinder::operator ()(FreeArgs &&...free_args) const
```

AST · строки 80–85

```
83 Возвращает functional_internal::Apply<R>(std::move(bound_args_), Idx(), std::forward<FreeArgs>(free_args)...)
```

<a id="sym-2067488"></a>

## absl::functional_internal::InvokeObject

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/function_ref.h, строка 75 · function

```
R absl::functional_internal::InvokeObject(VoidPtr ptr,typename ForwardT<Args>::type...args)
```

AST · строки 75–79

```
76 Объявляет — auto o = static_cast<const Obj*>(ptr.obj);
77 Возвращает static_cast<R>( absl::base_internal::invoke(*o, std::forward<Args>(args)...))
```

<a id="sym-2067489"></a>

## absl::functional_internal::InvokeFunction

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/function_ref.h, строка 82 · function

```
R absl::functional_internal::InvokeFunction(VoidPtr ptr,typename ForwardT<Args>::type...args)
```

AST · строки 82–86

```
83 Объявляет — auto f = reinterpret_cast<Fun>(ptr.fun);
84 Возвращает static_cast<R>( absl::base_internal::invoke(f, std::forward<Args>(args)...))
```

<a id="sym-2067490"></a>

## absl::functional_internal::AssertNonNull

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/function_ref.h, строка 89 · function

```
void absl::functional_internal::AssertNonNull(const std::function<Sig> & f)
```

AST · строки 89–92

```
90 Вызывает assert(f != nullptr)
91 Операция — (void)f
```

<a id="sym-2067491"></a>

## absl::functional_internal::AssertNonNull

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/function_ref.h, строка 95 · function

```
void absl::functional_internal::AssertNonNull(const AnyInvocable<Sig> & f)
```

AST · строки 95–98

```
96 Вызывает assert(f != nullptr)
97 Операция — (void)f
```

<a id="sym-2067492"></a>

## absl::functional_internal::AssertNonNull

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/function_ref.h, строка 101 · function

```
void absl::functional_internal::AssertNonNull(const F &)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-2067493"></a>

## absl::functional_internal::AssertNonNull

Source/ThirdParty/abseil/20240722.0/include/absl/functional/internal/function_ref.h, строка 104 · function

```
void absl::functional_internal::AssertNonNull(F C::* f)
```

AST · строки 104–107

```
105 Вызывает assert(f != nullptr)
106 Операция — (void)f
```

<a id="sym-2067494"></a>

## absl::Overload::Overload

Source/ThirdParty/abseil/20240722.0/include/absl/functional/overload.h, строка 65 · function

```
absl::Overload::Overload(T...ts)
```

AST · строки 65–65

```
65 Инициализирует — : T(std::move(ts))...
65 Пустое тело функции.
```

<a id="sym-2067495"></a>

## absl::Overload

Source/ThirdParty/abseil/20240722.0/include/absl/functional/overload.h, строка 72 · prototype

```
absl::Overload(T...)
```

Комментарий исходника

```
Before C++20, which added support for CTAD for aggregate types, we must also
teach the compiler how to deduce the template arguments for Overload.
```

<a id="sym-2067496"></a>

## absl::HashOf

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 267 · function

```
size_t absl::HashOf(const Types &...values)
```

AST · строки 267–270

```
268 Объявляет — auto tuple = std::tie(values...);
269 Возвращает absl::Hash<decltype(tuple)>{}(tuple)
```

<a id="sym-2067497"></a>

## absl::HashState::Create

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 324 · function

```
HashState absl::HashState::Create(T * state)
```

AST · строки 324–328

```
325 Объявляет — HashState s;
326 Вызывает s.Init(state)
327 Возвращает s
```

<a id="sym-2067498"></a>

## absl::HashState::HashState

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 330 · prototype

```
absl::HashState::HashState(const HashState &)
```

Явное объявление · строки 330–330

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067499"></a>

## absl::HashState::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 331 · prototype

```
HashState & absl::HashState::operator =(const HashState &)
```

Явное объявление · строки 331–331

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067500"></a>

## absl::HashState::HashState

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 332 · prototype

```
absl::HashState::HashState(HashState &&)
```

Явное объявление · строки 332–332

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067501"></a>

## absl::HashState::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 333 · prototype

```
HashState & absl::HashState::operator =(HashState &&)
```

Явное объявление · строки 333–333

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2067502"></a>

## absl::HashState::combine_contiguous

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 345 · function

```
HashState absl::HashState::combine_contiguous(HashState hash_state,const unsigned char * first,size_t size)
```

AST · строки 345–349

```
347 Вызывает hash_state.combine_contiguous_(hash_state.state_, first, size)
348 Возвращает hash_state
```

<a id="sym-2067503"></a>

## absl::HashState::HashState

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 353 · prototype

```
absl::HashState::HashState()
```

Явное объявление · строки 353–353

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067504"></a>

## absl::HashState::CombineContiguousImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 358 · function

```
void absl::HashState::CombineContiguousImpl(void * p,const unsigned char * first,size_t size)
```

AST · строки 358–362

```
360 Объявляет — T& state = *static_cast<T*>(p);
361 Записывает в state значение T::combine_contiguous(std::move(state), first, size)
```

<a id="sym-2067505"></a>

## absl::HashState::Init

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 365 · function

```
void absl::HashState::Init(T * state)
```

AST · строки 365–369

```
366 Записывает в state_ значение state
367 Записывает в combine_contiguous_ значение &CombineContiguousImpl<T>
368 Записывает в run_combine_unordered_ значение &RunCombineUnorderedImpl<T>
```

<a id="sym-2067506"></a>

## absl::HashState::CombineUnorderedInvoker::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 374 · function

```
void absl::HashState::CombineUnorderedInvoker::operator ()(T inner_state,ConsumerT inner_cb)
```

AST · строки 374–377

```
375 Вызывает f(HashState::Create(&inner_state), [&](HashState& inner_erased) { inner_cb(inner_erased.Real<T>()); })
```

<a id="sym-2067507"></a>

## absl::HashState::CombineUnorderedInvoker::operator ()::__anonea62feaf0102

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 376 · function

```
absl::HashState::CombineUnorderedInvoker::operator ()::__anonea62feaf0102(HashState& inner_erased)
```

Лямбда AST · строки 376–376

```
376 Захват лямбды — [&]
376 Вызывает inner_cb(inner_erased.Real<T>())
```

<a id="sym-2067508"></a>

## absl::HashState::RunCombineUnorderedImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 383 · function

```
HashState absl::HashState::RunCombineUnorderedImpl(HashState state,absl::FunctionRef<void (HashState,absl::FunctionRef<void (HashState &)>)> f)
```

AST · строки 383–394

```
390 Объявляет — T& real_state = state.Real<T>();
391 Записывает в real_state значение T::RunCombineUnordered( std::move(real_state), CombineUnorderedInvoker<HashState>{f})
393 Возвращает state
```

<a id="sym-2067509"></a>

## absl::HashState::RunCombineUnordered

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 397 · function

```
HashState absl::HashState::RunCombineUnordered(HashState state,CombinerT combiner)
```

AST · строки 397–400

```
398 Объявляет — auto* run = state.run_combine_unordered_;
399 Возвращает run(std::move(state), std::ref(combiner))
```

<a id="sym-2067510"></a>

## absl::HashState::Init

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 403 · function

```
void absl::HashState::Init(HashState * state)
```

AST · строки 403–407

```
404 Записывает в state_ значение state->state_
405 Записывает в combine_contiguous_ значение state->combine_contiguous_
406 Записывает в run_combine_unordered_ значение state->run_combine_unordered_
```

<a id="sym-2067511"></a>

## absl::HashState::Real

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash.h, строка 410 · function

```
T & absl::HashState::Real()
```

Границы Ctags · строки 410–412

```
411 Возвращает *static_cast<T*>(state_)
```

<a id="sym-2067512"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 145 · prototype

```
ABSL_NAMESPACE_BEGIN ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(const Container & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067513"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 149 · prototype

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(const Container & values,Eq equals)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067527)

<a id="sym-2067514"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 153 · prototype

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(std::initializer_list<T> values)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067528)

<a id="sym-2067515"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 157 · prototype

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(std::initializer_list<T> values,Eq equals)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067529)

<a id="sym-2067516"></a>

## absl::hash_internal::PrintVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 165 · function

```
std::string absl::hash_internal::PrintVisitor::operator ()(const T * value) const
```

AST · строки 165–167

```
166 Возвращает absl::StrCat("#", index, "(", testing::PrintToString(*value), ")")
```

<a id="sym-2067517"></a>

## absl::hash_internal::EqVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 174 · function

```
bool absl::hash_internal::EqVisitor::operator ()(const T * t,const U * u) const
```

Возвращает результат eq с аргументами *t, *u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–176

```
175 Возвращает eq(*t, *u)
```

<a id="sym-2067518"></a>

## absl::hash_internal::ExpandVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 181 · function

```
SpyHashState absl::hash_internal::ExpandVisitor::operator ()(const T * value) const
```

AST · строки 181–183

```
182 Возвращает SpyHashState::combine(SpyHashState(), *value)
```

<a id="sym-2067519"></a>

## absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 188 · function

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly(const Container & values,Eq equals)
```

AST · строки 188–276

```
189 Операция — using V = typename Container::value_type;
191 Операция — struct Info { const V& value; size_t index; std::string ToString() const { return absl::visit(PrintVisitor{index}, value); } SpyHashState expand() const { return absl::visit(ExpandVisitor{}, value); } }
200 Операция — using EqClass = std::vector<Info>;
201 Объявляет — std::vector<EqClass> classes;
204 Объявляет — size_t i = 0;
205 Перебор — for (const auto& value : values)
206   Объявляет — EqClass* c = nullptr;
207   Перебор — for (auto& eqclass : classes)
208     Если (absl::visit(EqVisitor<Eq>{equals}, value, eqclass[0].value))
209       Записывает в c значение &eqclass
210       Выходит из ближайшего цикла или switch — break;
213   Если (c == nullptr)
214     Вызывает classes.emplace_back()
215     Записывает в c значение &classes.back()
217   Вызывает c->push_back({value, i})
218   Операция — ++i
221   Если (auto error = c->back().expand().error())
222     Возвращает testing::AssertionFailure() << *error
226 Если (classes.size() < 2)
227   Возвращает testing::AssertionFailure() << "At least two equivalence classes are expected."
234 Перебор — for (const auto& c : classes)
237   Объявляет — const SpyHashState expected = c[0].expand();
238   Перебор — for (const Info& v : c)
239     Если (v.expand() != v.expand())
240       Возвращает testing::AssertionFailure() << "Hash expansion for " << v.ToString() << " is non-deterministic."
244     Если (v.expand() != expected)
245       Возвращает testing::AssertionFailure() << "Values " << c[0].ToString() << " and " << v.ToString() << " evaluate as equal but have an unequal hash expansion."
252   Перебор — for (const auto& c2 : classes)
253     Если (&c == &c2)
253       Переходит к следующей итерации — continue;
254     Объявляет — const SpyHashState c2_hash = c2[0].expand();
255     Выбор ветви — switch (SpyHashState::Compare(expected, c2_hash))
256       Ветка SpyHashState::CompareResult::kEqual
257         Возвращает testing::AssertionFailure() << "Values " << c[0].ToString() << " and " << c2[0].ToString() << " evaluate as unequal but have an equal hash expansion."
260       Ветка SpyHashState::CompareResult::kBSuffixA
261         Возвращает testing::AssertionFailure() << "Hash expansion of " << c2[0].ToString() << " is a suffix of the hash expansion of " << c[0].ToString() << "."
265       Ветка SpyHashState::CompareResult::kASuffixB
266         Возвращает testing::AssertionFailure() << "Hash expansion of " << c[0].ToString() << " is a suffix of the hash expansion of " << c2[0].ToString() << "."
270       Ветка SpyHashState::CompareResult::kUnequal
271         Выходит из ближайшего цикла или switch — break;
275 Возвращает testing::AssertionSuccess()
```

<a id="sym-2067520"></a>

## absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly::Info::ToString

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 194 · function

```
std::string absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly::Info::ToString() const
```

Возвращает результат absl::visit с аргументами PrintVisitor{index}, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–196

```
195 Возвращает absl::visit(PrintVisitor{index}, value)
```

<a id="sym-2067521"></a>

## absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly::Info::expand

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 197 · function

```
SpyHashState absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly::Info::expand() const
```

Возвращает результат absl::visit с аргументами ExpandVisitor{}, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает absl::visit(ExpandVisitor{}, value)
```

<a id="sym-2067522"></a>

## absl::hash_internal::ContainerAsVector::Do

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 307 · function

```
Out absl::hash_internal::ContainerAsVector::Do(const Container & values)
```

AST · строки 307–311

```
308 Объявляет — Out out;
309 Перебор — for (const auto& v : values)
309   Вызывает out.push_back(&v)
310 Возвращает out
```

<a id="sym-2067523"></a>

## absl::hash_internal::ContainerAsVector::DoImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 320 · function

```
Out absl::hash_internal::ContainerAsVector::DoImpl(const std::tuple<T...> & tuple,absl::index_sequence<I...>)
```

AST · строки 320–322

```
321 Возвращает Out{&std::get<I>(tuple)...}
```

<a id="sym-2067524"></a>

## absl::hash_internal::ContainerAsVector::Do

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 324 · function

```
Out absl::hash_internal::ContainerAsVector::Do(const std::tuple<T...> & values)
```

AST · строки 324–326

```
325 Возвращает DoImpl(values, absl::index_sequence_for<T...>())
```

<a id="sym-2067525"></a>

## absl::hash_internal::DefaultEquals::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 336 · function

```
bool absl::hash_internal::DefaultEquals::operator ()(const T & t,const U & u) const
```

Результат определяет оператор == для левого операнда t и правого операнда u.

AST · строки 336–338

```
337 Возвращает t == u
```

<a id="sym-2067526"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 345 · function

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(const Container & values)
```

AST · строки 345–349

```
346 Возвращает hash_internal::VerifyTypeImplementsAbslHashCorrectly( hash_internal::ContainerAsVector<Container>::Do(values), hash_internal::DefaultEquals{})
```

<a id="sym-2067527"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 353 · function

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(const Container & values,Eq equals)
```

AST · строки 353–356

```
354 Возвращает hash_internal::VerifyTypeImplementsAbslHashCorrectly( hash_internal::ContainerAsVector<Container>::Do(values), equals)
```

<a id="sym-2067528"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 360 · function

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(std::initializer_list<T> values)
```

AST · строки 360–364

```
361 Возвращает hash_internal::VerifyTypeImplementsAbslHashCorrectly( hash_internal::ContainerAsVector<std::initializer_list<T>>::Do(values), hash_internal::DefaultEquals{})
```

<a id="sym-2067529"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/abseil/20240722.0/include/absl/hash/hash_testing.h, строка 368 · function

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(std::initializer_list<T> values,Eq equals)
```

AST · строки 368–373

```
370 Возвращает hash_internal::VerifyTypeImplementsAbslHashCorrectly( hash_internal::ContainerAsVector<std::initializer_list<T>>::Do(values), equals)
```

<a id="sym-2067530"></a>

## absl::hash_internal::CityHash64

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/city.h, строка 60 · prototype

```
uint64_t absl::hash_internal::CityHash64(const char * s,size_t len)
```

Комментарий исходника

```
Hash function for a byte array.
```

<a id="sym-2067531"></a>

## absl::hash_internal::CityHash64WithSeed

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/city.h, строка 64 · prototype

```
uint64_t absl::hash_internal::CityHash64WithSeed(const char * s,size_t len,uint64_t seed)
```

Комментарий исходника

```
Hash function for a byte array.  For convenience, a 64-bit seed is also
hashed into the result.
```

<a id="sym-2067532"></a>

## absl::hash_internal::CityHash64WithSeeds

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/city.h, строка 68 · prototype

```
uint64_t absl::hash_internal::CityHash64WithSeeds(const char * s,size_t len,uint64_t seed0,uint64_t seed1)
```

Комментарий исходника

```
Hash function for a byte array.  For convenience, two seeds are also
hashed into the result.
```

<a id="sym-2067533"></a>

## absl::hash_internal::CityHash32

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/city.h, строка 72 · prototype

```
uint32_t absl::hash_internal::CityHash32(const char * s,size_t len)
```

Комментарий исходника

```
Hash function for a byte array.  Most useful in 32-bit binaries.
```

<a id="sym-2067534"></a>

## absl::hash_internal::PiecewiseChunkSize

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 90 · function

```
size_t absl::hash_internal::PiecewiseChunkSize()
```

AST · строки 90–90

```
90 Возвращает 1024
```

<a id="sym-2067535"></a>

## absl::hash_internal::PiecewiseCombiner::PiecewiseCombiner

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 114 · function

```
absl::hash_internal::PiecewiseCombiner::PiecewiseCombiner()
```

AST · строки 114–114

```
114 Инициализирует — : position_(0)
114 Пустое тело функции.
```

<a id="sym-2067536"></a>

## absl::hash_internal::PiecewiseCombiner::PiecewiseCombiner

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 115 · prototype

```
absl::hash_internal::PiecewiseCombiner::PiecewiseCombiner(const PiecewiseCombiner &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067537"></a>

## absl::hash_internal::PiecewiseCombiner::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 116 · prototype

```
PiecewiseCombiner & absl::hash_internal::PiecewiseCombiner::operator =(const PiecewiseCombiner &)
```

Явное объявление · строки 116–116

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067538"></a>

## absl::hash_internal::PiecewiseCombiner::add_buffer

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 123 · prototype

```
H absl::hash_internal::PiecewiseCombiner::add_buffer(H state,const unsigned char * data,size_t size)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067622)

Комментарий исходника

```
PiecewiseCombiner::add_buffer()

Appends the given range of bytes to the sequence to be hashed, which may
modify the provided hash state.
```

<a id="sym-2067539"></a>

## absl::hash_internal::PiecewiseCombiner::add_buffer

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 125 · function

```
H absl::hash_internal::PiecewiseCombiner::add_buffer(H state,const char * data,size_t size)
```

AST · строки 125–128

```
126 Возвращает add_buffer(std::move(state), reinterpret_cast<const unsigned char*>(data), size)
```

<a id="sym-2067540"></a>

## absl::hash_internal::PiecewiseCombiner::finalize

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 140 · prototype

```
H absl::hash_internal::PiecewiseCombiner::finalize(H state)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067623)

Комментарий исходника

```
PiecewiseCombiner::finalize()

Finishes combining the hash sequence, which may may modify the provided
hash state.

Once finalize() is called, add_buffer() may no longer be called. The
resulting hash state will be the same as if the pieces passed to
add_buffer() were concatenated into a single flat buffer, and then provided
to H::combine_contiguous().
```

<a id="sym-2067541"></a>

## absl::hash_internal::HashStateBase::combine

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 241 · prototype

```
H absl::hash_internal::HashStateBase::combine(H state,const T & value,const Ts &...values)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067619)

Комментарий исходника

```
HashStateBase::combine()

Combines an arbitrary number of values into a hash state, returning the
updated state.

Each of the value types `T` must be separately hashable by the Abseil
hashing framework.

NOTE:

state = H::combine(std::move(state), value1, value2, value3);

is guaranteed to produce the same hash expansion as:

state = H::combine(std::move(state), value1);
state = H::combine(std::move(state), value2);
state = H::combine(std::move(state), value3);
```

<a id="sym-2067542"></a>

## absl::hash_internal::HashStateBase::combine

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 242 · function

```
H absl::hash_internal::HashStateBase::combine(H state)
```

AST · строки 242–242

```
242 Возвращает state
```

<a id="sym-2067543"></a>

## absl::hash_internal::HashStateBase::combine_contiguous

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 257 · prototype

```
H absl::hash_internal::HashStateBase::combine_contiguous(H state,const T * data,size_t size)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067620)

Комментарий исходника

```
HashStateBase::combine_contiguous()

Combines a contiguous array of `size` elements into a hash state, returning
the updated state.

NOTE:

state = H::combine_contiguous(std::move(state), data, size);

is NOT guaranteed to produce the same hash expansion as a for-loop (it may
perform internal optimizations).  If you need this guarantee, use the
for-loop instead.
```

<a id="sym-2067544"></a>

## absl::hash_internal::HashStateBase::combine_unordered

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 260 · prototype

```
H absl::hash_internal::HashStateBase::combine_unordered(H state,I begin,I end)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067621)

<a id="sym-2067545"></a>

## absl::hash_internal::HashStateBase::CombineUnorderedCallback::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 276 · function

```
void absl::hash_internal::HashStateBase::CombineUnorderedCallback::operator ()(InnerH inner_state,ElementStateConsumer cb)
```

AST · строки 276–281

```
277 Цикл — for (; begin != end; ++begin)
278   Записывает в inner_state значение H::combine(std::move(inner_state), *begin)
279   Вызывает cb(inner_state)
```

<a id="sym-2067546"></a>

## absl::hash_internal::hash_bytes

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 348 · function

```
H absl::hash_internal::hash_bytes(H hash_state,const T & value)
```

AST · строки 348–351

```
349 Объявляет — const unsigned char* start = reinterpret_cast<const unsigned char*>(&value);
350 Возвращает H::combine_contiguous(std::move(hash_state), start, sizeof(value))
```

<a id="sym-2067547"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 367 · function

```
std::enable_if<std::is_same<B,bool>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,B value)
```

AST · строки 367–371

```
369 Возвращает H::combine(std::move(hash_state), static_cast<unsigned char>(value ? 1 : 0))
```

<a id="sym-2067548"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 375 · function

```
std::enable_if<std::is_enum<Enum>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,Enum e)
```

AST · строки 375–384

```
382 Возвращает H::combine(std::move(hash_state), static_cast<typename std::underlying_type<Enum>::type>(e))
```

<a id="sym-2067549"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 390 · function

```
std::enable_if<std::is_same<Float,float>::value||std::is_same<Float,double>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,Float value)
```

AST · строки 390–393

```
391 Возвращает hash_internal::hash_bytes(std::move(hash_state), value == 0 ? 0 : value)
```

<a id="sym-2067550"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 401 · function

```
std::enable_if<std::is_same<LongDouble,long double>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,LongDouble value)
```

AST · строки 401–428

```
402 Объявляет — const int category = std::fpclassify(value);
403 Выбор ветви — switch (category)
404   Ветка FP_INFINITE
406     Записывает в hash_state значение H::combine(std::move(hash_state), std::signbit(value))
407     Выходит из ближайшего цикла или switch — break;
409   Ветка FP_NAN
410   Ветка FP_ZERO
411   Ветка default
413     Выходит из ближайшего цикла или switch — break;
415   Ветка FP_NORMAL
416   Ветка FP_SUBNORMAL
422     Объявляет — int exp;
423     Объявляет — auto mantissa = static_cast<double>(std::frexp(value, &exp));
424     Записывает в hash_state значение H::combine(std::move(hash_state), mantissa, exp)
427 Возвращает H::combine(std::move(hash_state), category)
```

<a id="sym-2067551"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 433 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,T (&)[N])
```

AST · строки 433–441

```
434 Операция — static_assert( sizeof(T) == -1, "Hashing C arrays is not allowed. For string literals, wrap the literal " "in absl::string_view(). To hash the array contents, use " "absl::MakeSpan() or make the array an std::array. To hash the array " "address, use &array[0].");
440 Возвращает hash_state
```

<a id="sym-2067552"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 445 · function

```
std::enable_if_t<std::is_pointer<T>::value,H> absl::hash_internal::AbslHashValue(H hash_state,T ptr)
```

AST · строки 445–453

```
447 Объявляет — auto v = reinterpret_cast<uintptr_t>(ptr);
452 Возвращает H::combine(std::move(hash_state), v, v)
```

<a id="sym-2067553"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 457 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,std::nullptr_t)
```

AST · строки 457–459

```
458 Возвращает H::combine(std::move(hash_state), static_cast<void*>(nullptr))
```

<a id="sym-2067554"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 463 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,T C::* ptr)
```

AST с фрагментами · строки 463–492

```
464 Объявляет — auto salient_ptm_size = [](std::size_t n) -> std::size_t { #if defined(_MSC_VER) // Pointers-to-member-function on MSVC consist of one pointer plus 0, 1, 2, // or 3 ints. In 64-bit mode, they are 8-byte aligned and thus can contain // padding (namely when they have 1 or 3 ints). The value below is a lower // bound on the number of salient, non-padding bytes that we use for // hashing. if (alignof(T C::*) == alignof(int)) { // No padding when all subobjects have the same size as the total // alignment. This happens in 32-bit mode. return n; } else { // Padding for 1 int (size 16) or 3 ints (size 24). // With 2 ints, the size is 16 with no padding, which we pessimize. return n == 24 ? 20 : n == 16 ? 12 : n; } #else // On other platforms, we assume that pointers-to-members do not have // padding. #ifdef __cpp_lib_has_unique_object_representations static_assert(std::has_unique_object_representations<T C::*>::value); #endif // __cpp_lib_has_unique_object_representations return n; #endif };
489 Возвращает H::combine_contiguous(std::move(hash_state), reinterpret_cast<unsigned char*>(&ptr), salient_ptm_size(sizeof ptr))
```

<a id="sym-2067555"></a>

## absl::hash_internal::AbslHashValue::__anonc95b2e3b0102

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 464 · function

```
std::size_t absl::hash_internal::AbslHashValue::__anonc95b2e3b0102(std::size_t n)
```

Лямбда AST с фрагментами · строки 464–488

```
464 Захват лямбды — []
465 Ветка препроцессора — #if defined(_MSC_VER)
471   Если (alignof(T C::*) == alignof(int))
474     Возвращает n
475   Иначе
478     Возвращает n == 24 ? 20 : n == 16 ? 12 : n
480   Ветка препроцессора — #else
483     Ветка препроцессора — #ifdef __cpp_lib_has_unique_object_representations
484       Операция — static_assert(std::has_unique_object_representations<T C::*>::value);
486     Возвращает n
```

<a id="sym-2067556"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 502 · function

```
std::enable_if<is_hashable<T1>::value && is_hashable<T2>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::pair<T1,T2> & p)
```

AST · строки 502–504

```
503 Возвращает H::combine(std::move(hash_state), p.first, p.second)
```

<a id="sym-2067557"></a>

## absl::hash_internal::hash_tuple

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 511 · function

```
H absl::hash_internal::hash_tuple(H hash_state,const Tuple & t,absl::index_sequence<Is...>)
```

AST · строки 511–513

```
512 Возвращает H::combine(std::move(hash_state), std::get<Is>(t)...)
```

<a id="sym-2067558"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 524 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,const std::tuple<Ts...> & t)
```

AST · строки 524–527

```
525 Возвращает hash_internal::hash_tuple(std::move(hash_state), t, absl::make_index_sequence<sizeof...(Ts)>())
```

<a id="sym-2067559"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 535 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,const std::unique_ptr<T,D> & ptr)
```

AST · строки 535–537

```
536 Возвращает H::combine(std::move(hash_state), ptr.get())
```

<a id="sym-2067560"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 541 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,const std::shared_ptr<T> & ptr)
```

AST · строки 541–543

```
542 Возвращает H::combine(std::move(hash_state), ptr.get())
```

<a id="sym-2067561"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 565 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,absl::string_view str)
```

AST · строки 565–569

```
566 Возвращает H::combine( H::combine_contiguous(std::move(hash_state), str.data(), str.size()), str.size())
```

<a id="sym-2067562"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 613 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,const Path & path)
```

AST · строки 613–620

```
619 Возвращает H::combine(std::move(hash_state), std::filesystem::hash_value(path))
```

<a id="sym-2067563"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 630 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::array<T,N> & array)
```

AST · строки 630–634

```
632 Возвращает H::combine_contiguous(std::move(hash_state), array.data(), array.size())
```

<a id="sym-2067564"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 638 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::deque<T,Allocator> & deque)
```

AST · строки 638–646

```
642 Перебор — for (const auto& t : deque)
643   Записывает в hash_state значение H::combine(std::move(hash_state), t)
645 Возвращает H::combine(std::move(hash_state), deque.size())
```

<a id="sym-2067565"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 650 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::forward_list<T,Allocator> & list)
```

AST · строки 650–658

```
652 Объявляет — size_t size = 0;
653 Перебор — for (const T& t : list)
654   Записывает в hash_state значение H::combine(std::move(hash_state), t)
655   Операция — ++size
657 Возвращает H::combine(std::move(hash_state), size)
```

<a id="sym-2067566"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 662 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::list<T,Allocator> & list)
```

AST · строки 662–668

```
664 Перебор — for (const auto& t : list)
665   Записывает в hash_state значение H::combine(std::move(hash_state), t)
667 Возвращает H::combine(std::move(hash_state), list.size())
```

<a id="sym-2067567"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 678 · function

```
std::enable_if<is_hashable<T>::value &&!std::is_same<T,bool>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::vector<T,Allocator> & vector)
```

AST · строки 678–682

```
679 Возвращает H::combine(H::combine_contiguous(std::move(hash_state), vector.data(), vector.size()), vector.size())
```

<a id="sym-2067568"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 696 · function

```
std::enable_if<is_hashable<T>::value && std::is_same<T,bool>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::vector<T,Allocator> & vector)
```

AST · строки 696–703

```
697 Объявляет — typename H::AbslInternalPiecewiseCombiner combiner;
698 Перебор — for (const auto& i : vector)
699   Объявляет — unsigned char c = static_cast<unsigned char>(i);
700   Записывает в hash_state значение combiner.add_buffer(std::move(hash_state), &c, sizeof(c))
702 Возвращает H::combine(combiner.finalize(std::move(hash_state)), vector.size())
```

<a id="sym-2067569"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 715 · function

```
std::enable_if<is_hashable<T>::value && std::is_same<T,bool>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::vector<T,Allocator> & vector)
```

AST · строки 715–719

```
716 Возвращает H::combine(std::move(hash_state), std::hash<std::vector<T, Allocator>>{}(vector), vector.size())
```

<a id="sym-2067570"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 731 · function

```
std::enable_if<is_hashable<Key>::value && is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::map<Key,T,Compare,Allocator> & map)
```

AST · строки 731–736

```
732 Перебор — for (const auto& t : map)
733   Записывает в hash_state значение H::combine(std::move(hash_state), t)
735 Возвращает H::combine(std::move(hash_state), map.size())
```

<a id="sym-2067571"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 743 · function

```
std::enable_if<is_hashable<Key>::value && is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::multimap<Key,T,Compare,Allocator> & map)
```

AST · строки 743–749

```
745 Перебор — for (const auto& t : map)
746   Записывает в hash_state значение H::combine(std::move(hash_state), t)
748 Возвращает H::combine(std::move(hash_state), map.size())
```

<a id="sym-2067572"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 753 · function

```
std::enable_if<is_hashable<Key>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::set<Key,Compare,Allocator> & set)
```

AST · строки 753–759

```
755 Перебор — for (const auto& t : set)
756   Записывает в hash_state значение H::combine(std::move(hash_state), t)
758 Возвращает H::combine(std::move(hash_state), set.size())
```

<a id="sym-2067573"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 763 · function

```
std::enable_if<is_hashable<Key>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::multiset<Key,Compare,Allocator> & set)
```

AST · строки 763–769

```
765 Перебор — for (const auto& t : set)
766   Записывает в hash_state значение H::combine(std::move(hash_state), t)
768 Возвращает H::combine(std::move(hash_state), set.size())
```

<a id="sym-2067574"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 778 · function

```
std::enable_if<is_hashable<Key>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::unordered_set<Key,Hash,KeyEqual,Alloc> & s)
```

AST · строки 778–783

```
780 Возвращает H::combine( H::combine_unordered(std::move(hash_state), s.begin(), s.end()), s.size())
```

<a id="sym-2067575"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 788 · function

```
std::enable_if<is_hashable<Key>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::unordered_multiset<Key,Hash,KeyEqual,Alloc> & s)
```

AST · строки 788–794

```
791 Возвращает H::combine( H::combine_unordered(std::move(hash_state), s.begin(), s.end()), s.size())
```

<a id="sym-2067576"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 801 · function

```
std::enable_if<is_hashable<Key>::value && is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::unordered_map<Key,T,Hash,KeyEqual,Alloc> & s)
```

AST · строки 801–806

```
803 Возвращает H::combine( H::combine_unordered(std::move(hash_state), s.begin(), s.end()), s.size())
```

<a id="sym-2067577"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 813 · function

```
std::enable_if<is_hashable<Key>::value && is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::unordered_multimap<Key,T,Hash,KeyEqual,Alloc> & s)
```

AST · строки 813–818

```
815 Возвращает H::combine( H::combine_unordered(std::move(hash_state), s.begin(), s.end()), s.size())
```

<a id="sym-2067578"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 826 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,std::reference_wrapper<T> opt)
```

AST · строки 826–829

```
828 Возвращает H::combine(std::move(hash_state), opt.get())
```

<a id="sym-2067579"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 833 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const absl::optional<T> & opt)
```

AST · строки 833–837

```
835 Если (opt)
835   Записывает в hash_state значение H::combine(std::move(hash_state), *opt)
836 Возвращает H::combine(std::move(hash_state), opt.has_value())
```

<a id="sym-2067580"></a>

## absl::hash_internal::VariantVisitor::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 844 · function

```
H absl::hash_internal::VariantVisitor::operator ()(const T & t) const
```

AST · строки 844–846

```
845 Возвращает H::combine(std::move(hash_state), t)
```

<a id="sym-2067581"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 852 · function

```
std::enable_if<conjunction<is_hashable<T>...>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const absl::variant<T...> & v)
```

AST · строки 852–857

```
853 Если (!v.valueless_by_exception())
854   Записывает в hash_state значение absl::visit(VariantVisitor<H>{std::move(hash_state)}, v)
856 Возвращает H::combine(std::move(hash_state), v.index())
```

<a id="sym-2067582"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 876 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,const std::bitset<N> & set)
```

AST · строки 876–883

```
877 Объявляет — typename H::AbslInternalPiecewiseCombiner combiner;
878 Цикл — for (size_t i = 0; i < N; i++)
879   Объявляет — unsigned char c = static_cast<unsigned char>(set[i]);
880   Записывает в hash_state значение combiner.add_buffer(std::move(hash_state), &c, sizeof(c))
882 Возвращает H::combine(combiner.finalize(std::move(hash_state)), N)
```

<a id="sym-2067583"></a>

## absl::hash_internal::hash_range_or_bytes

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 895 · function

```
std::enable_if<is_uniquely_represented<T>::value,H>::type absl::hash_internal::hash_range_or_bytes(H hash_state,const T * data,size_t size)
```

AST · строки 895–898

```
896 Объявляет — const auto* bytes = reinterpret_cast<const unsigned char*>(data);
897 Возвращает H::combine_contiguous(std::move(hash_state), bytes, sizeof(T) * size)
```

<a id="sym-2067584"></a>

## absl::hash_internal::hash_range_or_bytes

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 903 · function

```
std::enable_if<!is_uniquely_represented<T>::value,H>::type absl::hash_internal::hash_range_or_bytes(H hash_state,const T * data,size_t size)
```

AST · строки 903–908

```
904 Цикл — for (const auto end = data + size; data < end; ++data)
905   Записывает в hash_state значение H::combine(std::move(hash_state), *data)
907 Возвращает hash_state
```

<a id="sym-2067585"></a>

## absl::hash_internal::HashSelect::State::combine_contiguous

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 929 · prototype

```
State absl::hash_internal::HashSelect::State::combine_contiguous(State hash_state,const unsigned char *,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067586"></a>

## absl::hash_internal::HashSelect::UniquelyRepresentedProbe::Invoke

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 936 · function

```
absl::enable_if_t<is_uniquely_represented<T>::value,H> absl::hash_internal::HashSelect::UniquelyRepresentedProbe::Invoke(H state,const T & value)
```

AST · строки 936–939

```
938 Возвращает hash_internal::hash_bytes(std::move(state), value)
```

<a id="sym-2067587"></a>

## absl::hash_internal::HashSelect::HashValueProbe::Invoke

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 944 · function

```
absl::enable_if_t<std::is_same<H,decltype(AbslHashValue (std::move (state),value)) >::value,H> absl::hash_internal::HashSelect::HashValueProbe::Invoke(H state,const T & value)
```

AST · строки 944–949

```
948 Возвращает AbslHashValue(std::move(state), value)
```

<a id="sym-2067588"></a>

## absl::hash_internal::HashSelect::LegacyHashProbe::Invoke

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 955 · function

```
absl::enable_if_t<std::is_convertible<decltype(ABSL_INTERNAL_LEGACY_HASH_NAMESPACE::hash<T> ()(value)) ,size_t>::value,H> absl::hash_internal::HashSelect::LegacyHashProbe::Invoke(H state,const T & value)
```

AST · строки 955–963

```
960 Возвращает hash_internal::hash_bytes( std::move(state), ABSL_INTERNAL_LEGACY_HASH_NAMESPACE::hash<T>{}(value))
```

<a id="sym-2067589"></a>

## absl::hash_internal::HashSelect::StdHashProbe::Invoke

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 969 · function

```
absl::enable_if_t<type_traits_internal::IsHashable<T>::value,H> absl::hash_internal::HashSelect::StdHashProbe::Invoke(H state,const T & value)
```

AST · строки 969–972

```
971 Возвращает hash_internal::hash_bytes(std::move(state), std::hash<T>{}(value))
```

<a id="sym-2067590"></a>

## absl::hash_internal::HashSelect::Probe::Test

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 980 · prototype

```
std::true_type absl::hash_internal::HashSelect::Probe::Test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067591"></a>

## absl::hash_internal::HashSelect::Probe::Test

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 982 · prototype

```
std::false_type absl::hash_internal::HashSelect::Probe::Test(char)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067592"></a>

## absl::hash_internal::MixingHashState::MixingHashState

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1024 · prototype

```
absl::hash_internal::MixingHashState::MixingHashState(MixingHashState &&)
```

Явное объявление · строки 1024–1024

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067593"></a>

## absl::hash_internal::MixingHashState::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1025 · prototype

```
MixingHashState & absl::hash_internal::MixingHashState::operator =(MixingHashState &&)
```

Явное объявление · строки 1025–1025

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2067594"></a>

## absl::hash_internal::MixingHashState::combine_contiguous

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1031 · function

```
MixingHashState absl::hash_internal::MixingHashState::combine_contiguous(MixingHashState hash_state,const unsigned char * first,size_t size)
```

AST · строки 1031–1037

```
1034 Возвращает MixingHashState( CombineContiguousImpl(hash_state.state_, first, size, std::integral_constant<int, sizeof(size_t)>{}))
```

<a id="sym-2067595"></a>

## absl::hash_internal::MixingHashState::hash

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1048 · function

```
size_t absl::hash_internal::MixingHashState::hash(T value)
```

AST · строки 1048–1051

```
1049 Возвращает static_cast<size_t>( Mix(Seed(), static_cast<std::make_unsigned_t<T>>(value)))
```

<a id="sym-2067596"></a>

## absl::hash_internal::MixingHashState::hash

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1055 · function

```
size_t absl::hash_internal::MixingHashState::hash(const T & value)
```

AST · строки 1055–1057

```
1056 Возвращает static_cast<size_t>(combine(MixingHashState{}, value).state_)
```

<a id="sym-2067597"></a>

## absl::hash_internal::MixingHashState::MixingHashState

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1062 · function

```
absl::hash_internal::MixingHashState::MixingHashState()
```

AST · строки 1062–1062

```
1062 Инициализирует — : state_(Seed())
1062 Пустое тело функции.
```

<a id="sym-2067598"></a>

## absl::hash_internal::MixingHashState::RunCombineUnordered

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1067 · function

```
MixingHashState absl::hash_internal::MixingHashState::RunCombineUnordered(MixingHashState state,CombinerT combiner)
```

AST · строки 1067–1083

```
1069 Объявляет — uint64_t unordered_state = 0;
1070 Вызывает combiner(MixingHashState{}, [&](MixingHashState& inner_state) { // Add the hash state of the element to the running total, but mix the // carry bit back into the low bit. This in intended to avoid losing // entropy to overflow, especially when unordered_multisets contain // multiple copies of the same value. auto element_state = inner_state.state_; unordered_state += element_state; if (unordered_state < element_state) { ++unordered_state; } inner_state = MixingHashState{}; })
1082 Возвращает MixingHashState::combine(std::move(state), unordered_state)
```

<a id="sym-2067599"></a>

## absl::hash_internal::MixingHashState::RunCombineUnordered::__anonc95b2e3b0202

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1070 · function

```
absl::hash_internal::MixingHashState::RunCombineUnordered::__anonc95b2e3b0202(MixingHashState& inner_state)
```

Лямбда AST · строки 1070–1081

```
1070 Захват лямбды — [&]
1075 Объявляет — auto element_state = inner_state.state_;
1076 Обновляет unordered_state операцией += с element_state
1077 Если (unordered_state < element_state)
1078   Операция — ++unordered_state
1080 Записывает в inner_state значение MixingHashState{}
```

<a id="sym-2067600"></a>

## absl::hash_internal::MixingHashState::MixingHashState

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1093 · prototype

```
absl::hash_internal::MixingHashState::MixingHashState(const MixingHashState &)
```

Явное объявление · строки 1093–1093

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067601"></a>

## absl::hash_internal::MixingHashState::MixingHashState

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1095 · function

```
absl::hash_internal::MixingHashState::MixingHashState(uint64_t state)
```

AST · строки 1095–1095

```
1095 Инициализирует — : state_(state)
1095 Пустое тело функции.
```

<a id="sym-2067602"></a>

## absl::hash_internal::MixingHashState::CombineContiguousImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1101 · prototype

```
uint64_t absl::hash_internal::MixingHashState::CombineContiguousImpl(uint64_t state,const unsigned char * first,size_t len,std::integral_constant<int,4>)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067613)

Комментарий исходника

```
Implementation of the base case for combine_contiguous where we actually
mix the bytes into the state.
Dispatch to different implementations of the combine_contiguous depending
on the value of `sizeof(size_t)`.
```

<a id="sym-2067603"></a>

## absl::hash_internal::MixingHashState::CombineContiguousImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1105 · prototype

```
uint64_t absl::hash_internal::MixingHashState::CombineContiguousImpl(uint64_t state,const unsigned char * first,size_t len,std::integral_constant<int,8>)
```

[Разбор связанной реализации](symbols-2068.md#sym-2067614)

<a id="sym-2067604"></a>

## absl::hash_internal::MixingHashState::CombineLargeContiguousImpl32

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1113 · prototype

```
uint64_t absl::hash_internal::MixingHashState::CombineLargeContiguousImpl32(uint64_t state,const unsigned char * first,size_t len)
```

Комментарий исходника

```
Slow dispatch path for calls to CombineContiguousImpl with a size argument
larger than PiecewiseChunkSize().  Has the same effect as calling
CombineContiguousImpl() repeatedly with the chunk stride size.
```

<a id="sym-2067605"></a>

## absl::hash_internal::MixingHashState::CombineLargeContiguousImpl64

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1116 · prototype

```
uint64_t absl::hash_internal::MixingHashState::CombineLargeContiguousImpl64(uint64_t state,const unsigned char * first,size_t len)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1263](symbols-2068.md#sym-2067614)

<a id="sym-2067606"></a>

## absl::hash_internal::MixingHashState::Read9To16

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1123 · function

```
std::pair<uint64_t,uint64_t> absl::hash_internal::MixingHashState::Read9To16(const unsigned char * p,size_t len)
```

AST · строки 1123–1135

```
1125 Объявляет — uint64_t low_mem = absl::base_internal::UnalignedLoad64(p);
1126 Объявляет — uint64_t high_mem = absl::base_internal::UnalignedLoad64(p + len - 8);
1127 Ветка препроцессора — #ifdef ABSL_IS_LITTLE_ENDIAN
1128   Объявляет — uint64_t most_significant = high_mem;
1129   Объявляет — uint64_t least_significant = low_mem;
1130   Ветка препроцессора — #else
1131     Объявляет — uint64_t most_significant = low_mem;
1132     Объявляет — uint64_t least_significant = high_mem;
1134 Возвращает {least_significant, most_significant}
```

<a id="sym-2067607"></a>

## absl::hash_internal::MixingHashState::Read4To8

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1138 · function

```
uint64_t absl::hash_internal::MixingHashState::Read4To8(const unsigned char * p,size_t len)
```

AST · строки 1138–1150

```
1139 Объявляет — uint32_t low_mem = absl::base_internal::UnalignedLoad32(p);
1140 Объявляет — uint32_t high_mem = absl::base_internal::UnalignedLoad32(p + len - 4);
1141 Ветка препроцессора — #ifdef ABSL_IS_LITTLE_ENDIAN
1142   Объявляет — uint32_t most_significant = high_mem;
1143   Объявляет — uint32_t least_significant = low_mem;
1144   Ветка препроцессора — #else
1145     Объявляет — uint32_t most_significant = low_mem;
1146     Объявляет — uint32_t least_significant = high_mem;
1148 Возвращает (static_cast<uint64_t>(most_significant) << (len - 4) * 8) | least_significant
```

<a id="sym-2067608"></a>

## absl::hash_internal::MixingHashState::Read1To3

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1153 · function

```
uint32_t absl::hash_internal::MixingHashState::Read1To3(const unsigned char * p,size_t len)
```

AST · строки 1153–1170

```
1155 Объявляет — unsigned char mem0 = p[0];
1156 Объявляет — unsigned char mem1 = p[len / 2];
1157 Объявляет — unsigned char mem2 = p[len - 1];
1158 Ветка препроцессора — #ifdef ABSL_IS_LITTLE_ENDIAN
1159   Объявляет — unsigned char significant2 = mem2;
1160   Объявляет — unsigned char significant1 = mem1;
1161   Объявляет — unsigned char significant0 = mem0;
1162   Ветка препроцессора — #else
1163     Объявляет — unsigned char significant2 = mem0;
1164     Объявляет — unsigned char significant1 = len == 2 ? mem0 : mem1;
1165     Объявляет — unsigned char significant0 = mem2;
1167 Возвращает static_cast<uint32_t>(significant0 | // (significant1 << (len / 2 * 8)) | // (significant2 << ((len - 1) * 8)))
```

<a id="sym-2067609"></a>

## absl::hash_internal::MixingHashState::Mix

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1172 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE uint64_t absl::hash_internal::MixingHashState::Mix(uint64_t state,uint64_t v)
```

AST · строки 1172–1184

```
1175 Операция — using MultType = absl::conditional_t<sizeof(size_t) == 4, uint64_t, uint128>;
1181 Объявляет — MultType m = state + v;
1182 Обновляет m операцией *= с kMul
1183 Возвращает static_cast<uint64_t>(m ^ (m >> (sizeof(m) * 8 / 2)))
```

<a id="sym-2067610"></a>

## absl::hash_internal::MixingHashState::LowLevelHashImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1188 · prototype

```
uint64_t absl::hash_internal::MixingHashState::LowLevelHashImpl(const unsigned char * data,size_t len)
```

Комментарий исходника

```
An extern to avoid bloat on a direct call to LowLevelHash() with fixed
values for both the seed and salt parameters.
```

<a id="sym-2067611"></a>

## absl::hash_internal::MixingHashState::Hash64

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1190 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE uint64_t absl::hash_internal::MixingHashState::Hash64(const unsigned char * data,size_t len)
```

AST · строки 1190–1197

```
1192 Ветка препроцессора — #ifdef ABSL_HAVE_INTRINSIC_INT128
1193   Возвращает LowLevelHashImpl(data, len)
1194   Ветка препроцессора — #else
1195     Возвращает hash_internal::CityHash64(reinterpret_cast<const char*>(data), len)
```

<a id="sym-2067612"></a>

## absl::hash_internal::MixingHashState::Seed

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1215 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE uint64_t absl::hash_internal::MixingHashState::Seed()
```

AST · строки 1215–1225

```
1216 Ветка препроцессора — #if (!defined(__clang__) || __clang_major__ > 11) && \
1219   Возвращает static_cast<uint64_t>(reinterpret_cast<uintptr_t>(&kSeed))
1220   Ветка препроцессора — #else
1223     Возвращает static_cast<uint64_t>(reinterpret_cast<uintptr_t>(kSeed))
```

<a id="sym-2067613"></a>

## absl::hash_internal::MixingHashState::CombineContiguousImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1232 · function

```
uint64_t absl::hash_internal::MixingHashState::CombineContiguousImpl(uint64_t state,const unsigned char * first,size_t len,std::integral_constant<int,4>)
```

AST · строки 1232–1252

```
1237 Объявляет — uint64_t v;
1238 Если (len > 8)
1239   Если (ABSL_PREDICT_FALSE(len > PiecewiseChunkSize()))
1240     Возвращает CombineLargeContiguousImpl32(state, first, len)
1242   Записывает в v значение hash_internal::CityHash32(reinterpret_cast<const char*>(first), len)
1243 Иначе
1243   Если (len >= 4)
1244     Записывает в v значение Read4To8(first, len)
1245   Иначе
1245     Если (len > 0)
1246       Записывает в v значение Read1To3(first, len)
1247     Иначе
1249       Возвращает state
1251 Возвращает Mix(state, v)
```

<a id="sym-2067614"></a>

## absl::hash_internal::MixingHashState::CombineContiguousImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1255 · function

```
uint64_t absl::hash_internal::MixingHashState::CombineContiguousImpl(uint64_t state,const unsigned char * first,size_t len,std::integral_constant<int,8>)
```

AST · строки 1255–1292

```
1260 Объявляет — uint64_t v;
1261 Если (len > 16)
1262   Если (ABSL_PREDICT_FALSE(len > PiecewiseChunkSize()))
1263     Возвращает CombineLargeContiguousImpl64(state, first, len)
1265   Записывает в v значение Hash64(first, len)
1266 Иначе
1266   Если (len > 8)
1271     Объявляет — auto p = Read9To16(first, len);
1272     Объявляет — uint64_t lo = p.first;
1273     Объявляет — uint64_t hi = p.second;
1276     Записывает в lo значение absl::rotr(lo, 53)
1277     Обновляет state операцией += с kMul
1278     Обновляет lo операцией += с state
1279     Обновляет state операцией ^= с hi
1280     Объявляет — uint128 m = state;
1281     Обновляет m операцией *= с lo
1282     Возвращает static_cast<uint64_t>(m ^ (m >> 64))
1283   Иначе
1283     Если (len >= 4)
1284       Записывает в v значение Read4To8(first, len)
1285     Иначе
1285       Если (len > 0)
1286         Записывает в v значение Read1To3(first, len)
1287       Иначе
1289         Возвращает state
1291 Возвращает Mix(state, v)
```

<a id="sym-2067615"></a>

## absl::hash_internal::PoisonedHash::PoisonedHash

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1302 · prototype

```
absl::hash_internal::PoisonedHash::PoisonedHash()
```

Явное объявление · строки 1302–1302

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067616"></a>

## absl::hash_internal::PoisonedHash::PoisonedHash

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1303 · prototype

```
absl::hash_internal::PoisonedHash::PoisonedHash(const PoisonedHash &)
```

Явное объявление · строки 1303–1303

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067617"></a>

## absl::hash_internal::PoisonedHash::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1304 · prototype

```
PoisonedHash & absl::hash_internal::PoisonedHash::operator =(const PoisonedHash &)
```

Явное объявление · строки 1304–1304

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067618"></a>

## absl::hash_internal::HashImpl::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1309 · function

```
size_t absl::hash_internal::HashImpl::operator ()(const T & value) const
```

Возвращает результат MixingHashState::hash с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1309–1311

```
1310 Возвращает MixingHashState::hash(value)
```

<a id="sym-2067619"></a>

## absl::hash_internal::HashStateBase::combine

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1320 · function

```
H absl::hash_internal::HashStateBase::combine(H state,const T & value,const Ts &...values)
```

AST · строки 1320–1324

```
1321 Возвращает H::combine(hash_internal::HashSelect::template Apply<T>::Invoke( std::move(state), value), values...)
```

<a id="sym-2067620"></a>

## absl::hash_internal::HashStateBase::combine_contiguous

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1329 · function

```
H absl::hash_internal::HashStateBase::combine_contiguous(H state,const T * data,size_t size)
```

AST · строки 1329–1331

```
1330 Возвращает hash_internal::hash_range_or_bytes(std::move(state), data, size)
```

<a id="sym-2067621"></a>

## absl::hash_internal::HashStateBase::combine_unordered

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1336 · function

```
H absl::hash_internal::HashStateBase::combine_unordered(H state,I begin,I end)
```

AST · строки 1336–1339

```
1337 Возвращает H::RunCombineUnordered(std::move(state), CombineUnorderedCallback<I>{begin, end})
```

<a id="sym-2067622"></a>

## absl::hash_internal::PiecewiseCombiner::add_buffer

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1343 · function

```
H absl::hash_internal::PiecewiseCombiner::add_buffer(H state,const unsigned char * data,size_t size)
```

AST · строки 1343–1372

```
1345 Если (position_ + size < PiecewiseChunkSize())
1347   Вызывает memcpy(buf_ + position_, data, size)
1348   Обновляет position_ операцией += с size
1349   Возвращает state
1354 Если (position_ != 0)
1355   Объявляет — const size_t bytes_needed = PiecewiseChunkSize() - position_;
1356   Вызывает memcpy(buf_ + position_, data, bytes_needed)
1357   Записывает в state значение H::combine_contiguous(std::move(state), buf_, PiecewiseChunkSize())
1358   Обновляет data операцией += с bytes_needed
1359   Обновляет size операцией -= с bytes_needed
1363 Цикл с условием — while (size >= PiecewiseChunkSize())
1364   Записывает в state значение H::combine_contiguous(std::move(state), data, PiecewiseChunkSize())
1365   Обновляет data операцией += с PiecewiseChunkSize()
1366   Обновляет size операцией -= с PiecewiseChunkSize()
1369 Вызывает memcpy(buf_, data, size)
1370 Записывает в position_ значение size
1371 Возвращает state
```

<a id="sym-2067623"></a>

## absl::hash_internal::PiecewiseCombiner::finalize

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash.h, строка 1376 · function

```
H absl::hash_internal::PiecewiseCombiner::finalize(H state)
```

AST · строки 1376–1379

```
1378 Возвращает H::combine_contiguous(std::move(state), buf_, position_)
```

<a id="sym-2067624"></a>

## absl::hash_test_internal::TypeErasedValue::TypeErasedValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 38 · prototype

```
absl::hash_test_internal::TypeErasedValue::TypeErasedValue()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067625"></a>

## absl::hash_test_internal::TypeErasedValue::TypeErasedValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 39 · prototype

```
absl::hash_test_internal::TypeErasedValue::TypeErasedValue(const TypeErasedValue &)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067626"></a>

## absl::hash_test_internal::TypeErasedValue::TypeErasedValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 40 · prototype

```
absl::hash_test_internal::TypeErasedValue::TypeErasedValue(TypeErasedValue &&)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067627"></a>

## absl::hash_test_internal::TypeErasedValue::TypeErasedValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 41 · function

```
absl::hash_test_internal::TypeErasedValue::TypeErasedValue(const T & n)
```

AST · строки 41–41

```
41 Инициализирует — : n_(n)
41 Пустое тело функции.
```

<a id="sym-2067628"></a>

## absl::hash_test_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 44 · function

```
H absl::hash_test_internal::AbslHashValue(H hash_state,const TypeErasedValue & v)
```

AST · строки 44–47

```
45 Вызывает v.HashValue(absl::HashState::Create(&hash_state))
46 Возвращает hash_state
```

<a id="sym-2067629"></a>

## absl::hash_test_internal::TypeErasedValue::HashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 49 · function

```
void absl::hash_test_internal::TypeErasedValue::HashValue(absl::HashState state) const
```

AST · строки 49–51

```
50 Вызывает absl::HashState::combine(std::move(state), n_)
```

<a id="sym-2067630"></a>

## absl::hash_test_internal::TypeErasedValue::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 53 · function

```
bool absl::hash_test_internal::TypeErasedValue::operator ==(const TypeErasedValue & rhs) const
```

Результат определяет оператор == для левого операнда n_ и правого операнда rhs.n_.

AST · строки 53–53

```
53 Возвращает n_ == rhs.n_
```

<a id="sym-2067631"></a>

## absl::hash_test_internal::TypeErasedValue::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 54 · function

```
bool absl::hash_test_internal::TypeErasedValue::operator !=(const TypeErasedValue & rhs) const
```

AST · строки 54–54

```
54 Возвращает !(*this == rhs)
```

<a id="sym-2067632"></a>

## absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 66 · prototype

```
absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067633"></a>

## absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 67 · prototype

```
absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer(const TypeErasedContainer &)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067634"></a>

## absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 68 · prototype

```
absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer(TypeErasedContainer &&)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067635"></a>

## absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 69 · function

```
absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer(const T & n)
```

AST · строки 69–69

```
69 Инициализирует — : TypeErasedValue<T>(n)
69 Пустое тело функции.
```

<a id="sym-2067636"></a>

## absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 70 · function

```
absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer(std::initializer_list<value_type> init_list)
```

AST · строки 70–71

```
71 Инициализирует — : TypeErasedContainer(T(init_list.begin(), init_list.end()))
71 Пустое тело функции.
```

<a id="sym-2067637"></a>

## absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/hash_test.h, строка 74 · function

```
absl::hash_test_internal::TypeErasedContainer::TypeErasedContainer(const value_type & v)
```

AST · строки 74–75

```
75 Инициализирует — : TypeErasedContainer(T(&v, &v + 1))
75 Пустое тело функции.
```

<a id="sym-2067638"></a>

## absl::hash_internal::LowLevelHash

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/low_level_hash.h, строка 43 · prototype

```
uint64_t absl::hash_internal::LowLevelHash(const void * data,size_t len,uint64_t seed,const uint64_t salt[5])
```

Комментарий исходника

```
Hash function for a byte array. A 64-bit seed and a set of five 64-bit
integers are hashed into the result.

To allow all hashable types (including string_view and Span) to depend on
this algorithm, we keep the API low-level, with as few dependencies as
possible.
```

<a id="sym-2067639"></a>

## absl::hash_internal::LowLevelHashLenGt16

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/low_level_hash.h, строка 47 · prototype

```
uint64_t absl::hash_internal::LowLevelHashLenGt16(const void * data,size_t len,uint64_t seed,const uint64_t salt[5])
```

Комментарий исходника

```
Same as above except the length must be greater than 16.
```

<a id="sym-2067640"></a>

## absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 44 · function

```
absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl()
```

AST · строки 44–46

```
44 Инициализирует — : error_(std::make_shared<absl::optional<std::string>>())
45 Операция — static_assert(std::is_void<T>::value, "");
```

<a id="sym-2067641"></a>

## absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 49 · prototype

```
absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl(const SpyHashStateImpl &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067642"></a>

## absl::hash_internal::SpyHashStateImpl::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 50 · prototype

```
SpyHashStateImpl & absl::hash_internal::SpyHashStateImpl::operator =(const SpyHashStateImpl &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067643"></a>

## absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 52 · function

```
absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl(SpyHashStateImpl && other)
```

AST · строки 52–54

```
53 Записывает в *this значение std::move(other)
```

<a id="sym-2067644"></a>

## absl::hash_internal::SpyHashStateImpl::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 56 · function

```
SpyHashStateImpl & absl::hash_internal::SpyHashStateImpl::operator =(SpyHashStateImpl && other)
```

Границы Ctags · строки 56–62

```
57 Записывает в hash_representation_ значение std::move(other.hash_representation_)
58 Записывает в error_ значение other.error_
59 Записывает в moved_from_ значение other.moved_from_
60 Записывает в other.moved_from_ значение true
61 Возвращает *this
```

<a id="sym-2067645"></a>

## absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 65 · function

```
absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl(SpyHashStateImpl<U> && other)
```

AST · строки 65–70

```
66 Записывает в hash_representation_ значение std::move(other.hash_representation_)
67 Записывает в error_ значение other.error_
68 Записывает в moved_from_ значение other.moved_from_
69 Записывает в other.moved_from_ значение true
```

<a id="sym-2067646"></a>

## absl::hash_internal::SpyHashStateImpl::combine

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 73 · function

```
SpyHashStateImpl absl::hash_internal::SpyHashStateImpl::combine(SpyHashStateImpl s,const A & a,const Args &...args)
```

AST · строки 73–81

```
79 Записывает в s значение SpyHashStateImpl<A>::HashStateBase::combine(std::move(s), a)
80 Возвращает SpyHashStateImpl::combine(std::move(s), args...)
```

<a id="sym-2067647"></a>

## absl::hash_internal::SpyHashStateImpl::combine

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 82 · function

```
SpyHashStateImpl absl::hash_internal::SpyHashStateImpl::combine(SpyHashStateImpl s)
```

AST · строки 82–89

```
83 Если (direct_absl_hash_value_error_)
84   Записывает в *s.error_ значение "AbslHashValue should not be invoked directly."
85 Иначе
85   Если (s.moved_from_)
86     Записывает в *s.error_ значение "Used moved-from instance of the hash state object."
88 Возвращает s
```

<a id="sym-2067648"></a>

## absl::hash_internal::SpyHashStateImpl::SetDirectAbslHashValueError

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 91 · function

```
void absl::hash_internal::SpyHashStateImpl::SetDirectAbslHashValueError()
```

Выполняет присваивание direct_absl_hash_value_error_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–93

```
92 Записывает в direct_absl_hash_value_error_ значение true
```

<a id="sym-2067649"></a>

## absl::hash_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 97 · function

```
bool absl::hash_internal::operator ==(const SpyHashStateImpl & lhs,const SpyHashStateImpl & rhs)
```

Результат определяет оператор == для левого операнда lhs.hash_representation_ и правого операнда rhs.hash_representation_.

AST · строки 97–100

```
99 Возвращает lhs.hash_representation_ == rhs.hash_representation_
```

<a id="sym-2067650"></a>

## absl::hash_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 102 · function

```
bool absl::hash_internal::operator !=(const SpyHashStateImpl & lhs,const SpyHashStateImpl & rhs)
```

AST · строки 102–105

```
104 Возвращает !(lhs == rhs)
```

<a id="sym-2067651"></a>

## absl::hash_internal::SpyHashStateImpl::Compare

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 114 · function

```
CompareResult absl::hash_internal::SpyHashStateImpl::Compare(const SpyHashStateImpl & a,const SpyHashStateImpl & b)
```

AST · строки 114–122

```
116 Объявляет — const std::string a_flat = absl::StrJoin(a.hash_representation_, "");
117 Объявляет — const std::string b_flat = absl::StrJoin(b.hash_representation_, "");
118 Если (a_flat == b_flat)
118   Возвращает CompareResult::kEqual
119 Если (absl::EndsWith(a_flat, b_flat))
119   Возвращает CompareResult::kBSuffixA
120 Если (absl::EndsWith(b_flat, a_flat))
120   Возвращает CompareResult::kASuffixB
121 Возвращает CompareResult::kUnequal
```

<a id="sym-2067652"></a>

## absl::hash_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 126 · function

```
std::ostream & absl::hash_internal::operator <<(std::ostream & out,const SpyHashStateImpl & hash_state)
```

Границы Ctags · строки 126–144

```
128 Операция — out << "[\n"
129 Перебор — for (auto& s : hash_state.hash_representation_)
130   Объявляет — size_t offset = 0;
131   Перебор — for (char c : s)
132     Если (offset % 16 == 0)
133       Операция — out << absl::StreamFormat("\n0x%04x: ", offset)
135     Если (offset % 2 == 0)
136       Операция — out << " "
138     Операция — out << absl::StreamFormat("%02x", c)
139     Операция — ++offset
141   Операция — out << "\n"
143 Возвращает out << "]"
```

<a id="sym-2067653"></a>

## absl::hash_internal::SpyHashStateImpl::combine_contiguous

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 148 · function

```
SpyHashStateImpl absl::hash_internal::SpyHashStateImpl::combine_contiguous(SpyHashStateImpl hash_state,const unsigned char * begin,size_t size)
```

AST · строки 148–167

```
151 Объявляет — const size_t large_chunk_stride = PiecewiseChunkSize();
155 Цикл с условием — while (size > large_chunk_stride)
156   Записывает в hash_state значение SpyHashStateImpl::combine_contiguous( std::move(hash_state), begin, large_chunk_stride)
158   Обновляет begin операцией += с large_chunk_stride
159   Обновляет size операцией -= с large_chunk_stride
162 Если (size > 0)
163   Вызывает hash_state.hash_representation_.emplace_back( reinterpret_cast<const char*>(begin), size)
166 Возвращает hash_state
```

<a id="sym-2067654"></a>

## absl::hash_internal::SpyHashStateImpl::RunCombineUnordered

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 172 · function

```
SpyHashStateImpl absl::hash_internal::SpyHashStateImpl::RunCombineUnordered(SpyHashStateImpl state,CombinerT combiner)
```

AST · строки 172–187

```
174 Объявляет — UnorderedCombinerCallback cb;
176 Вызывает combiner(SpyHashStateImpl<void>{}, std::ref(cb))
178 Вызывает std::sort(cb.element_hash_representations.begin(), cb.element_hash_representations.end())
180 Вызывает state.hash_representation_.insert(state.hash_representation_.end(), cb.element_hash_representations.begin(), cb.element_hash_representations.end())
183 Если (cb.error && cb.error->has_value())
184   Записывает в state.error_ значение std::move(cb.error)
186 Возвращает state
```

<a id="sym-2067655"></a>

## absl::hash_internal::SpyHashStateImpl::error

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 189 · function

```
absl::optional<std::string> absl::hash_internal::SpyHashStateImpl::error() const
```

AST · строки 189–194

```
190 Если (moved_from_)
191   Возвращает "Returned a moved-from instance of the hash state object."
193 Возвращает *error_
```

<a id="sym-2067656"></a>

## absl::hash_internal::SpyHashStateImpl::UnorderedCombinerCallback::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 206 · function

```
void absl::hash_internal::SpyHashStateImpl::UnorderedCombinerCallback::operator ()(SpyHashStateImpl<U> & inner)
```

AST · строки 206–213

```
207 Вызывает element_hash_representations.push_back( absl::StrJoin(inner.hash_representation_, ""))
209 Если (inner.error_->has_value())
210   Записывает в error значение std::move(inner.error_)
212 Записывает в inner значение SpyHashStateImpl<void>{}
```

<a id="sym-2067657"></a>

## absl::hash_internal::OdrUse::OdrUse

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 234 · function

```
absl::hash_internal::OdrUse::OdrUse()
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-2067658"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/hash/internal/spy_hash_state.h, строка 258 · prototype

```
void absl::hash_internal::AbslHashValue(SpyHashStateImpl<T>,const U &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067659"></a>

## absl::log_internal::DieBecauseNull

Source/ThirdParty/abseil/20240722.0/include/absl/log/die_if_null.h, строка 58 · prototype

```
ABSL_ATTRIBUTE_NOINLINE void absl::log_internal::DieBecauseNull(const char * file,int line,const char * exprtext)
```

Комментарий исходника

```
Crashes the process after logging `exprtext` annotated at the `file` and
`line` location. Called when `ABSL_DIE_IF_NULL` fails. Calling this function
generates less code than its implementation would if inlined, for a slight
code size reduction each time `ABSL_DIE_IF_NULL` is called.
```

<a id="sym-2067660"></a>

## absl::log_internal::DieIfNull

Source/ThirdParty/abseil/20240722.0/include/absl/log/die_if_null.h, строка 63 · function

```
ABSL_MUST_USE_RESULT T absl::log_internal::DieIfNull(const char * file,int line,const char * exprtext,T && t)
```

AST · строки 63–70

```
65 Если (ABSL_PREDICT_FALSE(t == nullptr))
67   Вызывает DieBecauseNull(file, line, exprtext)
69 Возвращает std::forward<T>(t)
```

<a id="sym-2067661"></a>

## absl::MinLogLevel

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 46 · prototype

```
ABSL_NAMESPACE_BEGIN ABSL_MUST_USE_RESULT absl::LogSeverityAtLeast absl::MinLogLevel()
```

Комментарий исходника

```
MinLogLevel()

Returns the value of the Minimum Log Level parameter.
This function is async-signal-safe.
```

<a id="sym-2067662"></a>

## absl::SetMinLogLevel

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 52 · prototype

```
void absl::SetMinLogLevel(absl::LogSeverityAtLeast severity)
```

Комментарий исходника

```
SetMinLogLevel()

Updates the value of Minimum Log Level parameter.
This function is async-signal-safe.
```

<a id="sym-2067663"></a>

## absl::log_internal::ScopedMinLogLevel::ScopedMinLogLevel

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 61 · prototype

```
absl::log_internal::ScopedMinLogLevel::ScopedMinLogLevel(absl::LogSeverityAtLeast severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067664"></a>

## absl::log_internal::ScopedMinLogLevel::ScopedMinLogLevel

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 62 · prototype

```
absl::log_internal::ScopedMinLogLevel::ScopedMinLogLevel(const ScopedMinLogLevel &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067665"></a>

## absl::log_internal::ScopedMinLogLevel::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 63 · prototype

```
ScopedMinLogLevel & absl::log_internal::ScopedMinLogLevel::operator =(const ScopedMinLogLevel &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067666"></a>

## absl::log_internal::ScopedMinLogLevel::~ScopedMinLogLevel

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 64 · prototype

```
absl::log_internal::ScopedMinLogLevel::~ScopedMinLogLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067667"></a>

## absl::StderrThreshold

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 85 · prototype

```
ABSL_MUST_USE_RESULT absl::LogSeverityAtLeast absl::StderrThreshold()
```

Комментарий исходника

```
StderrThreshold()

Returns the value of the Stderr Threshold parameter.
This function is async-signal-safe.
```

<a id="sym-2067668"></a>

## absl::SetStderrThreshold

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 91 · prototype

```
void absl::SetStderrThreshold(absl::LogSeverityAtLeast severity)
```

Комментарий исходника

```
SetStderrThreshold()

Updates the Stderr Threshold parameter.
This function is async-signal-safe.
```

<a id="sym-2067669"></a>

## absl::SetStderrThreshold

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 92 · function

```
void absl::SetStderrThreshold(absl::LogSeverity severity)
```

AST · строки 92–94

```
93 Вызывает absl::SetStderrThreshold(static_cast<absl::LogSeverityAtLeast>(severity))
```

<a id="sym-2067670"></a>

## absl::ScopedStderrThreshold::ScopedStderrThreshold

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 101 · prototype

```
absl::ScopedStderrThreshold::ScopedStderrThreshold(absl::LogSeverityAtLeast severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067671"></a>

## absl::ScopedStderrThreshold::ScopedStderrThreshold

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 102 · prototype

```
absl::ScopedStderrThreshold::ScopedStderrThreshold(const ScopedStderrThreshold &)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067672"></a>

## absl::ScopedStderrThreshold::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 103 · prototype

```
ScopedStderrThreshold & absl::ScopedStderrThreshold::operator =(const ScopedStderrThreshold &)
```

Явное объявление · строки 103–103

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067673"></a>

## absl::ScopedStderrThreshold::~ScopedStderrThreshold

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 104 · prototype

```
absl::ScopedStderrThreshold::~ScopedStderrThreshold()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067674"></a>

## absl::log_internal::ShouldLogBacktraceAt

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 121 · prototype

```
ABSL_MUST_USE_RESULT bool absl::log_internal::ShouldLogBacktraceAt(absl::string_view file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067675"></a>

## absl::SetLogBacktraceLocation

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 130 · prototype

```
void absl::SetLogBacktraceLocation(absl::string_view file,int line)
```

Комментарий исходника

```
SetLogBacktraceLocation()

Sets the location the backtrace should be logged at.  If the specified
location isn't a `LOG` statement, the effect will be the same as
`ClearLogBacktraceLocation` (but less efficient).
```

<a id="sym-2067676"></a>

## absl::ClearLogBacktraceLocation

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 135 · prototype

```
void absl::ClearLogBacktraceLocation()
```

Комментарий исходника

```
ClearLogBacktraceLocation()

Clears the set location so that backtraces will no longer be logged at it.
```

<a id="sym-2067677"></a>

## absl::ShouldPrependLogPrefix

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 148 · prototype

```
ABSL_MUST_USE_RESULT bool absl::ShouldPrependLogPrefix()
```

Комментарий исходника

```
------------------------------------------------------------------------------
Prepend Log Prefix
------------------------------------------------------------------------------

This option tells the logging library that every logged message
should include the prefix (severity, date, time, PID, etc.)

ShouldPrependLogPrefix()

Returns the value of the Prepend Log Prefix option.
This function is async-signal-safe.
```

<a id="sym-2067678"></a>

## absl::EnableLogPrefix

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 154 · prototype

```
void absl::EnableLogPrefix(bool on_off)
```

Комментарий исходника

```
EnableLogPrefix()

Updates the value of the Prepend Log Prefix option.
This function is async-signal-safe.
```

<a id="sym-2067679"></a>

## absl::SetGlobalVLogLevel

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 178 · function

```
int absl::SetGlobalVLogLevel(int threshold)
```

Возвращает результат absl::log_internal::UpdateGlobalVLogLevel с аргументами threshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–180

```
179 Возвращает absl::log_internal::UpdateGlobalVLogLevel(threshold)
```

<a id="sym-2067680"></a>

## absl::SetVLogLevel

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 187 · function

```
int absl::SetVLogLevel(absl::string_view module_pattern,int threshold)
```

Возвращает результат absl::log_internal::PrependVModule с аргументами module_pattern, threshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–189

```
188 Возвращает absl::log_internal::PrependVModule(module_pattern, threshold)
```

<a id="sym-2067681"></a>

## absl::SetAndroidNativeTag

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 205 · prototype

```
void absl::SetAndroidNativeTag(const char * tag)
```

Комментарий исходника

```
SetAndroidNativeTag()

Stores a copy of the string pointed to by `tag` and uses it as the Android
logging tag thereafter. `tag` must not be null.
This function must not be called more than once!
```

<a id="sym-2067682"></a>

## absl::log_internal::GetAndroidNativeTag

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 211 · prototype

```
const char * absl::log_internal::GetAndroidNativeTag()
```

Комментарий исходника

```
GetAndroidNativeTag()

Returns the configured Android logging tag.
```

<a id="sym-2067683"></a>

## absl::log_internal::SetLoggingGlobalsListener

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 217 · prototype

```
void absl::log_internal::SetLoggingGlobalsListener(LoggingGlobalsListener l)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067684"></a>

## absl::log_internal::RawSetMinLogLevel

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 223 · prototype

```
void absl::log_internal::RawSetMinLogLevel(absl::LogSeverityAtLeast severity)
```

Комментарий исходника

```
Internal implementation for the setter routines. These are used
to break circular dependencies between flags and globals. Each "Raw"
routine corresponds to the non-"Raw" counterpart and used to set the
configuration parameter directly without calling back to the listener.
```

<a id="sym-2067685"></a>

## absl::log_internal::RawSetStderrThreshold

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 224 · prototype

```
void absl::log_internal::RawSetStderrThreshold(absl::LogSeverityAtLeast severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067686"></a>

## absl::log_internal::RawEnableLogPrefix

Source/ThirdParty/abseil/20240722.0/include/absl/log/globals.h, строка 225 · prototype

```
void absl::log_internal::RawEnableLogPrefix(bool on_off)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067687"></a>

## absl::InitializeLog

Source/ThirdParty/abseil/20240722.0/include/absl/log/initialize.h, строка 40 · prototype

```
ABSL_NAMESPACE_BEGIN void absl::InitializeLog()
```

Комментарий исходника

```
InitializeLog()

Initializes the Abseil logging library.

Before this function is called, all log messages are directed only to stderr.
After initialization is finished, log messages are directed to all registered
`LogSink`s.

It is an error to call this function twice.

There is no corresponding function to shut down the logging library.
```

<a id="sym-2067688"></a>

## absl::log_internal::AppendTruncated

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/append_truncated.h, строка 30 · function

```
size_t absl::log_internal::AppendTruncated(absl::string_view src,absl::Span<char> & dst)
```

AST · строки 30–35

```
31 Если (src.size() > dst.size())
31   Записывает в src значение src.substr(0, dst.size())
32 Вызывает memcpy(dst.data(), src.data(), src.size())
33 Вызывает dst.remove_prefix(src.size())
34 Возвращает src.size()
```

<a id="sym-2067689"></a>

## absl::log_internal::AppendTruncated

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/append_truncated.h, строка 37 · function

```
size_t absl::log_internal::AppendTruncated(char c,size_t n,absl::Span<char> & dst)
```

AST · строки 37–42

```
38 Если (n > dst.size())
38   Записывает в n значение dst.size()
39 Вызывает memset(dst.data(), c, n)
40 Вызывает dst.remove_prefix(n)
41 Возвращает n
```

<a id="sym-2067690"></a>

## absl::status_internal::MakeCheckFailString

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 169 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION std::string * absl::status_internal::MakeCheckFailString(const absl::Status * status,const char * prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067691"></a>

## absl::log_internal::AsStatus

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 178 · function

```
const absl::Status * absl::log_internal::AsStatus(const absl::Status & s)
```

Применяет унарный оператор & к s и возвращает результат.

AST · строки 178–178

```
178 Возвращает &s
```

<a id="sym-2067692"></a>

## absl::log_internal::AsStatus

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 180 · function

```
const absl::Status * absl::log_internal::AsStatus(const absl::StatusOr<T> & s)
```

AST · строки 180–182

```
181 Возвращает &s.status()
```

<a id="sym-2067693"></a>

## absl::log_internal::CheckOpMessageBuilder::CheckOpMessageBuilder

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 189 · prototype

```
absl::log_internal::CheckOpMessageBuilder::CheckOpMessageBuilder(const char * exprtext)
```

Комментарий исходника

```
Inserts `exprtext` and ` (` to the stream.
```

<a id="sym-2067694"></a>

## absl::log_internal::CheckOpMessageBuilder::~CheckOpMessageBuilder

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 190 · prototype

```
absl::log_internal::CheckOpMessageBuilder::~CheckOpMessageBuilder()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067695"></a>

## absl::log_internal::CheckOpMessageBuilder::ForVar1

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 192 · function

```
std::ostream & absl::log_internal::CheckOpMessageBuilder::ForVar1()
```

Границы Ctags · строки 192–192

```
192 Возвращает stream_
```

<a id="sym-2067696"></a>

## absl::log_internal::CheckOpMessageBuilder::ForVar2

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 194 · prototype

```
std::ostream & absl::log_internal::CheckOpMessageBuilder::ForVar2()
```

Комментарий исходника

```
For inserting the second variable (adds an intermediate ` vs. `).
```

<a id="sym-2067697"></a>

## absl::log_internal::CheckOpMessageBuilder::NewString

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 196 · prototype

```
std::string * absl::log_internal::CheckOpMessageBuilder::NewString()
```

Комментарий исходника

```
Get the result (inserts the closing `)`).
```

<a id="sym-2067698"></a>

## absl::log_internal::MakeCheckOpValueString

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 205 · function

```
void absl::log_internal::MakeCheckOpValueString(std::ostream & os,const T & v)
```

AST · строки 205–207

```
206 Операция — os << log_internal::NullGuard<T>::Guard(v)
```

<a id="sym-2067699"></a>

## absl::log_internal::MakeCheckOpValueString

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 210 · prototype

```
void absl::log_internal::MakeCheckOpValueString(std::ostream & os,char v)
```

Употребления имени в той же области · [строка 345](symbols-2068.md#sym-2067732)

Комментарий исходника

```
Overloads for char types provide readable values for unprintable characters.
```

<a id="sym-2067700"></a>

## absl::log_internal::MakeCheckOpValueString

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 211 · prototype

```
void absl::log_internal::MakeCheckOpValueString(std::ostream & os,signed char v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 345](symbols-2068.md#sym-2067732)

<a id="sym-2067701"></a>

## absl::log_internal::MakeCheckOpValueString

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 212 · prototype

```
void absl::log_internal::MakeCheckOpValueString(std::ostream & os,unsigned char v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 345](symbols-2068.md#sym-2067732)

<a id="sym-2067702"></a>

## absl::log_internal::MakeCheckOpValueString

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 213 · prototype

```
void absl::log_internal::MakeCheckOpValueString(std::ostream & os,const void * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 345](symbols-2068.md#sym-2067732)

<a id="sym-2067703"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 243 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,short value)
```

Комментарий исходника

```
MakeCheckOpString is being specialized for every T and U pair that is being
passed to the CHECK_op macros. However, there is a lot of redundancy in these
specializations that creates unnecessary library and binary bloat.
The number of instantiations tends to be O(n^2) because we have two
independent inputs. This technique works by reducing `n`.

Most user-defined types being passed to CHECK_op end up being printed as a
builtin type. For example, enums tend to be implicitly converted to its
underlying type when calling operator<<, and pointers are printed with the
`const void*` overload.
To reduce the number of instantiations we coerce these values before calling
MakeCheckOpString instead of inside it.

To detect if this coercion is needed, we duplicate all the relevant
operator<< overloads as specified in the standard, just in a different
namespace. If the call to `stream << value` becomes ambiguous, it means that
one of these overloads is the one selected by overload resolution. We then
do overload resolution again just with our overload set to see which one gets
selected. That tells us which type to coerce to.
If the augmented call was not ambiguous, it means that none of these were
selected and we can't coerce the input.

As a secondary step to reduce code duplication, we promote integral types to
their 64-bit variant. This does not change the printed value, but reduces the
number of instantiations even further. Promoting an integer is very cheap at
the call site.
```

<a id="sym-2067704"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 244 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,unsigned short value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067705"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 245 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067706"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 246 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,unsigned int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067707"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 247 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067708"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 248 · prototype

```
uint64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,unsigned long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067709"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 249 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,long long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067710"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 250 · prototype

```
uint64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,unsigned long long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067711"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 251 · prototype

```
float absl::log_internal::detect_specialization::operator <<(std::ostream &,float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067712"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 252 · prototype

```
double absl::log_internal::detect_specialization::operator <<(std::ostream &,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067713"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 253 · prototype

```
long double absl::log_internal::detect_specialization::operator <<(std::ostream &,long double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067714"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 254 · prototype

```
bool absl::log_internal::detect_specialization::operator <<(std::ostream &,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067715"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 255 · prototype

```
const void * absl::log_internal::detect_specialization::operator <<(std::ostream &,const void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067716"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 256 · prototype

```
const void * absl::log_internal::detect_specialization::operator <<(std::ostream &,std::nullptr_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067717"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 264 · prototype

```
char absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,char)
```

Комментарий исходника

```
These `char` overloads are specified like this in the standard, so we have to
write them exactly the same to ensure the call is ambiguous.
If we wrote it in a different way (eg taking std::ostream instead of the
template) then one call might have a higher rank than the other and it would
not be ambiguous.
```

<a id="sym-2067718"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 266 · prototype

```
signed char absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,signed char)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067719"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 268 · prototype

```
unsigned char absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,unsigned char)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067720"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 270 · prototype

```
const char * absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067721"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 272 · prototype

```
const signed char * absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,const signed char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067722"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 275 · prototype

```
const unsigned char * absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,const unsigned char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067723"></a>

## absl::log_internal::detect_specialization::Detect

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 283 · prototype

```
const T & absl::log_internal::detect_specialization::Detect(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067724"></a>

## absl::log_internal::detect_specialization::Detect

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 292 · prototype

```
decltype(detect_specialization::operator<<(std::declval<std::ostream &> (),std::declval<const T &> ())) absl::log_internal::detect_specialization::Detect(char)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067725"></a>

## absl::log_internal::detect_specialization::StringifySink::StringifySink

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 297 · prototype

```
absl::log_internal::detect_specialization::StringifySink::StringifySink(std::ostream & os ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067726"></a>

## absl::log_internal::detect_specialization::StringifySink::Append

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 299 · prototype

```
void absl::log_internal::detect_specialization::StringifySink::Append(absl::string_view text)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067727"></a>

## absl::log_internal::detect_specialization::StringifySink::Append

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 300 · prototype

```
void absl::log_internal::detect_specialization::StringifySink::Append(size_t length,char ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067728"></a>

## absl::log_internal::detect_specialization::StringifyToStreamWrapper::StringifyToStreamWrapper

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 311 · function

```
absl::log_internal::detect_specialization::StringifyToStreamWrapper::StringifyToStreamWrapper(const T & v ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 311–312

```
312 Инициализирует — : v_(v)
312 Пустое тело функции.
```

<a id="sym-2067729"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 314 · function

```
std::ostream & absl::log_internal::detect_specialization::operator <<(std::ostream & os,const StringifyToStreamWrapper & wrapper)
```

Границы Ctags · строки 314–319

```
316 Объявляет — StringifySink sink(os);
317 Вызывает AbslStringify(sink, wrapper.v_)
318 Возвращает os
```

<a id="sym-2067730"></a>

## absl::log_internal::detect_specialization::Detect

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 331 · prototype

```
std::enable_if_t<HasAbslStringify<T>::value,StringifyToStreamWrapper<T>> absl::log_internal::detect_specialization::Detect(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067731"></a>

## absl::log_internal::MakeCheckOpString

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 339 · prototype

```
ABSL_ATTRIBUTE_RETURNS_NONNULL std::string * absl::log_internal::MakeCheckOpString(T1 v1,T2 v2,const char * exprtext)
```

Комментарий исходника

```
Build the error message string.  Specify no inlining for code size.
```

<a id="sym-2067732"></a>

## absl::log_internal::MakeCheckOpString

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 343 · function

```
std::string * absl::log_internal::MakeCheckOpString(T1 v1,T2 v2,const char * exprtext)
```

AST · строки 343–348

```
344 Объявляет — CheckOpMessageBuilder comb(exprtext);
345 Вызывает MakeCheckOpValueString(comb.ForVar1(), v1)
346 Вызывает MakeCheckOpValueString(comb.ForVar2(), v2)
347 Возвращает comb.NewString()
```

<a id="sym-2067733"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 354 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(bool)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067734"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 355 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(int64_t)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067735"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 356 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067736"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 357 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(float)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067737"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 358 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(double)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067738"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 359 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(char)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067739"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 360 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067740"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 361 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const std::string &)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067741"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 362 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const absl::string_view &)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067742"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 363 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const char *)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067743"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 364 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const signed char *)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067744"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 365 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const unsigned char *)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067745"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 366 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const void *)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2067746"></a>

## absl::log_internal::CheckstrcmptrueImpl

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 412 · prototype

```
absl::log_internal::CheckstrcmptrueImpl(const char * s1,const char * s2,const char * exprtext)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067747"></a>

## absl::log_internal::CheckstrcmpfalseImpl

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 414 · prototype

```
std::string * absl::log_internal::CheckstrcmpfalseImpl(const char * s1,const char * s2,const char * exprtext)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067748"></a>

## absl::log_internal::CheckstrcasecmptrueImpl

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 416 · prototype

```
std::string * absl::log_internal::CheckstrcasecmptrueImpl(const char * s1,const char * s2,const char * exprtext)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067749"></a>

## absl::log_internal::CheckstrcasecmpfalseImpl

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 418 · prototype

```
std::string * absl::log_internal::CheckstrcasecmpfalseImpl(const char * s1,const char * s2,const char * exprtext)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067750"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 428 · function

```
const T & absl::log_internal::GetReferenceableValue(const T & t)
```

Границы Ctags · строки 428–430

```
429 Возвращает t
```

<a id="sym-2067751"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 431 · function

```
char absl::log_internal::GetReferenceableValue(char t)
```

AST · строки 431–431

```
431 Возвращает t
```

<a id="sym-2067752"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 432 · function

```
unsigned char absl::log_internal::GetReferenceableValue(unsigned char t)
```

AST · строки 432–434

```
433 Возвращает t
```

<a id="sym-2067753"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 435 · function

```
signed char absl::log_internal::GetReferenceableValue(signed char t)
```

AST · строки 435–435

```
435 Возвращает t
```

<a id="sym-2067754"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 436 · function

```
short absl::log_internal::GetReferenceableValue(short t)
```

AST · строки 436–436

```
436 Возвращает t
```

<a id="sym-2067755"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 437 · function

```
unsigned short absl::log_internal::GetReferenceableValue(unsigned short t)
```

AST · строки 437–440

```
439 Возвращает t
```

<a id="sym-2067756"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 441 · function

```
int absl::log_internal::GetReferenceableValue(int t)
```

AST · строки 441–441

```
441 Возвращает t
```

<a id="sym-2067757"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 442 · function

```
unsigned int absl::log_internal::GetReferenceableValue(unsigned int t)
```

AST · строки 442–444

```
443 Возвращает t
```

<a id="sym-2067758"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 445 · function

```
long absl::log_internal::GetReferenceableValue(long t)
```

AST · строки 445–445

```
445 Возвращает t
```

<a id="sym-2067759"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 446 · function

```
unsigned long absl::log_internal::GetReferenceableValue(unsigned long t)
```

AST · строки 446–449

```
448 Возвращает t
```

<a id="sym-2067760"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 450 · function

```
long long absl::log_internal::GetReferenceableValue(long long t)
```

AST · строки 450–452

```
451 Возвращает t
```

<a id="sym-2067761"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/check_op.h, строка 453 · function

```
unsigned long long absl::log_internal::GetReferenceableValue(unsigned long long t)
```

AST · строки 453–456

```
455 Возвращает t
```

<a id="sym-2067762"></a>

## absl::log_internal::LogEveryNState::ShouldLog

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/conditions.h, строка 195 · prototype

```
bool absl::log_internal::LogEveryNState::ShouldLog(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067763"></a>

## absl::log_internal::LogEveryNState::counter

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/conditions.h, строка 196 · function

```
uint32_t absl::log_internal::LogEveryNState::counter()
```

Возвращает результат counter_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает counter_.load(std::memory_order_relaxed)
```

<a id="sym-2067764"></a>

## absl::log_internal::LogFirstNState::ShouldLog

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/conditions.h, строка 204 · prototype

```
bool absl::log_internal::LogFirstNState::ShouldLog(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067765"></a>

## absl::log_internal::LogFirstNState::counter

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/conditions.h, строка 205 · function

```
uint32_t absl::log_internal::LogFirstNState::counter()
```

Возвращает результат counter_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает counter_.load(std::memory_order_relaxed)
```

<a id="sym-2067766"></a>

## absl::log_internal::LogEveryPow2State::ShouldLog

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/conditions.h, строка 213 · prototype

```
bool absl::log_internal::LogEveryPow2State::ShouldLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067767"></a>

## absl::log_internal::LogEveryPow2State::counter

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/conditions.h, строка 214 · function

```
uint32_t absl::log_internal::LogEveryPow2State::counter()
```

Возвращает результат counter_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает counter_.load(std::memory_order_relaxed)
```

<a id="sym-2067768"></a>

## absl::log_internal::LogEveryNSecState::ShouldLog

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/conditions.h, строка 222 · prototype

```
bool absl::log_internal::LogEveryNSecState::ShouldLog(double seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067769"></a>

## absl::log_internal::LogEveryNSecState::counter

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/conditions.h, строка 223 · function

```
uint32_t absl::log_internal::LogEveryNSecState::counter()
```

Возвращает результат counter_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает counter_.load(std::memory_order_relaxed)
```

<a id="sym-2067770"></a>

## absl::log_internal::AbortQuietly

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/conditions.h, строка 233 · function

```
void absl::log_internal::AbortQuietly()
```

Передаёт управление abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 233–233

```
233 Вызывает abort()
```

<a id="sym-2067771"></a>

## absl::log_internal::ExitQuietly

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/conditions.h, строка 234 · function

```
void absl::log_internal::ExitQuietly()
```

Передаёт управление _exit с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 234–234

```
234 Вызывает _exit(1)
```

<a id="sym-2067772"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/flags.h, строка 38 · prototype

```
ABSL_DECLARE_FLAG(int,stderrthreshold)
```

[Одноимённые определения макроса](macros.md#macro-5)

Комментарий исходника

```
Log messages at this severity or above are sent to stderr in *addition* to
`LogSink`s.  Defaults to `ERROR`.  See log_severity.h for numeric values of
severity levels.
```

<a id="sym-2067773"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/flags.h, строка 43 · prototype

```
ABSL_DECLARE_FLAG(int,minloglevel)
```

[Одноимённые определения макроса](macros.md#macro-5)

Комментарий исходника

```
Log messages at this severity or above are logged; others are discarded.
Defaults to `INFO`, i.e. log all severities.  See log_severity.h for numeric
values of severity levels.
```

<a id="sym-2067774"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/flags.h, строка 47 · prototype

```
ABSL_DECLARE_FLAG(std::string,log_backtrace_at)
```

[Одноимённые определения макроса](macros.md#macro-5)

Комментарий исходника

```
If specified in the form file:linenum, any messages logged from a matching
location will also include a backtrace.
```

<a id="sym-2067775"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/flags.h, строка 51 · prototype

```
ABSL_DECLARE_FLAG(bool,log_prefix)
```

[Одноимённые определения макроса](macros.md#macro-5)

Комментарий исходника

```
If true, the log prefix (severity, date, time, PID, etc.) is prepended to
each message logged. Defaults to true.
```

<a id="sym-2067776"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/flags.h, строка 54 · prototype

```
ABSL_DECLARE_FLAG(int,v)
```

[Одноимённые определения макроса](macros.md#macro-5)

Комментарий исходника

```
Global log verbosity level. Default is 0.
```

<a id="sym-2067777"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/flags.h, строка 57 · prototype

```
ABSL_DECLARE_FLAG(std::string,vmodule)
```

[Одноимённые определения макроса](macros.md#macro-5)

Комментарий исходника

```
Per-module log verbosity level. By default is empty and is unused.
```

<a id="sym-2067778"></a>

## absl::log_internal::FNMatch

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/fnmatch.h, строка 30 · prototype

```
bool absl::log_internal::FNMatch(absl::string_view pattern,absl::string_view str)
```

Комментарий исходника

```
Like POSIX `fnmatch`, but:
* accepts `string_view`
* does not allocate any dynamic memory
* only supports * and ? wildcards and not bracket expressions [...]
* wildcards may match /
* no backslash-escaping
```

<a id="sym-2067779"></a>

## absl::log_internal::IsInitialized

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 36 · prototype

```
bool absl::log_internal::IsInitialized()
```

Комментарий исходника

```
IsInitialized returns true if the logging library is initialized.
This function is async-signal-safe
```

<a id="sym-2067780"></a>

## absl::log_internal::SetInitialized

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 39 · prototype

```
void absl::log_internal::SetInitialized()
```

Комментарий исходника

```
SetLoggingInitialized is called once after logging initialization is done.
```

<a id="sym-2067781"></a>

## absl::log_internal::WriteToStderr

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 43 · prototype

```
void absl::log_internal::WriteToStderr(absl::string_view message,absl::LogSeverity severity)
```

Комментарий исходника

```
Unconditionally write a `message` to stderr. If `severity` exceeds kInfo
we also flush the stderr stream.
```

<a id="sym-2067782"></a>

## absl::log_internal::SetTimeZone

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 47 · prototype

```
void absl::log_internal::SetTimeZone(absl::TimeZone tz)
```

Комментарий исходника

```
Set the TimeZone used for human-friendly times (for example, the log message
prefix) printed by the logging library. This may only be called once.
```

<a id="sym-2067783"></a>

## absl::log_internal::TimeZone

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 52 · prototype

```
const absl::TimeZone * absl::log_internal::TimeZone()
```

Комментарий исходника

```
Returns the TimeZone used for human-friendly times (for example, the log
message prefix) printed by the logging library Returns nullptr prior to
initialization.
```

<a id="sym-2067784"></a>

## absl::log_internal::ShouldSymbolizeLogStackTrace

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 56 · prototype

```
bool absl::log_internal::ShouldSymbolizeLogStackTrace()
```

Комментарий исходника

```
Returns true if stack traces emitted by the logging library should be
symbolized. This function is async-signal-safe.
```

<a id="sym-2067785"></a>

## absl::log_internal::EnableSymbolizeLogStackTrace

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 60 · prototype

```
void absl::log_internal::EnableSymbolizeLogStackTrace(bool on_off)
```

Комментарий исходника

```
Enables or disables symbolization of stack traces emitted by the
logging library. This function is async-signal-safe.
```

<a id="sym-2067786"></a>

## absl::log_internal::MaxFramesInLogStackTrace

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 64 · prototype

```
int absl::log_internal::MaxFramesInLogStackTrace()
```

Комментарий исходника

```
Returns the maximum number of frames that appear in stack traces
emitted by the logging library. This function is async-signal-safe.
```

<a id="sym-2067787"></a>

## absl::log_internal::SetMaxFramesInLogStackTrace

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 68 · prototype

```
void absl::log_internal::SetMaxFramesInLogStackTrace(int max_num_frames)
```

Комментарий исходника

```
Sets the maximum number of frames that appear in stack traces emitted by
the logging library. This function is async-signal-safe.
```

<a id="sym-2067788"></a>

## absl::log_internal::ExitOnDFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 83 · prototype

```
bool absl::log_internal::ExitOnDFatal()
```

Комментарий исходника

```
Determines whether we exit the program for a LOG(DFATAL) message in
debug mode.  It does this by skipping the call to Fail/FailQuietly.
This is intended for testing only.

This can have some effects on LOG(FATAL) as well. Failure messages
are always allocated (rather than sharing a buffer), the crash
reason is not recorded, the "gwq" status message is not updated,
and the stack trace is not recorded.  The LOG(FATAL) *will* still
exit the program. Since this function is used only in testing,
these differences are acceptable.

Additionally, LOG(LEVEL(FATAL)) is indistinguishable from LOG(DFATAL) and
will not terminate the program if SetExitOnDFatal(false) has been called.
```

<a id="sym-2067789"></a>

## absl::log_internal::SetExitOnDFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 86 · prototype

```
void absl::log_internal::SetExitOnDFatal(bool on_off)
```

Комментарий исходника

```
SetExitOnDFatal() sets the ExitOnDFatal() status
```

<a id="sym-2067790"></a>

## absl::log_internal::SuppressSigabortTrace

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 92 · prototype

```
bool absl::log_internal::SuppressSigabortTrace()
```

Комментарий исходника

```
Determines if the logging library should suppress logging of stacktraces in
the `SIGABRT` handler, typically because we just logged a stacktrace as part
of `LOG(FATAL)` and are about to send ourselves a `SIGABRT` to end the
program.
```

<a id="sym-2067791"></a>

## absl::log_internal::SetSuppressSigabortTrace

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/globals.h, строка 95 · prototype

```
bool absl::log_internal::SetSuppressSigabortTrace(bool on_off)
```

Комментарий исходника

```
Sets the SuppressSigabortTrace() status and returns the previous state.
```

<a id="sym-2067792"></a>

## absl::log_internal::FormatLogMessage

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_format.h, строка 47 · prototype

```
std::string absl::log_internal::FormatLogMessage(absl::LogSeverity severity,absl::CivilSecond civil_second,absl::Duration subsecond,log_internal::Tid tid,absl::string_view basename,int line,PrefixFormat format,absl::string_view message)
```

Комментарий исходника

```
Formats log message based on provided data.
```

<a id="sym-2067793"></a>

## absl::log_internal::FormatLogPrefix

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_format.h, строка 70 · prototype

```
size_t absl::log_internal::FormatLogPrefix(absl::LogSeverity severity,absl::Time timestamp,log_internal::Tid tid,absl::string_view basename,int line,PrefixFormat format,absl::Span<char> & buf)
```

Комментарий исходника

```
Formats various entry metadata into a text string meant for use as a
prefix on a log message string.  Writes into `buf`, advances `buf` to point
at the remainder of the buffer (i.e. past any written bytes), and returns the
number of bytes written.

In addition to calling `buf->remove_prefix()` (or the equivalent), this
function may also do `buf->remove_suffix(buf->size())` in cases where no more
bytes (i.e. no message data) should be written into the buffer.  For example,
if the prefix ought to be:
I0926 09:00:00.000000 1234567 foo.cc:123]
`buf` is too small, the function might fill the whole buffer:
I0926 09:00:00.000000 1234
(note the apparrently incorrect thread ID), or it might write less:
I0926 09:00:00.000000
In this case, it might also empty `buf` prior to returning to prevent
message data from being written into the space where a reader would expect to
see a thread ID.
```

<a id="sym-2067794"></a>

## absl::log_internal::LogMessage::LogMessage

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 59 · prototype

```
absl::log_internal::LogMessage::LogMessage(const char * file,int line,absl::LogSeverity severity)
```

Комментарий исходника

```
Used for `LOG`.
```

<a id="sym-2067795"></a>

## absl::log_internal::LogMessage::LogMessage

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 63 · prototype

```
absl::log_internal::LogMessage::LogMessage(const char * file,int line,InfoTag)
```

Комментарий исходника

```
These constructors are slightly smaller/faster to call; the severity is
curried into the function pointer.
```

<a id="sym-2067796"></a>

## absl::log_internal::LogMessage::LogMessage

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 65 · prototype

```
absl::log_internal::LogMessage::LogMessage(const char * file,int line,WarningTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067797"></a>

## absl::log_internal::LogMessage::LogMessage

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 67 · prototype

```
absl::log_internal::LogMessage::LogMessage(const char * file,int line,ErrorTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067798"></a>

## absl::log_internal::LogMessage::LogMessage

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 69 · prototype

```
absl::log_internal::LogMessage::LogMessage(const LogMessage &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067799"></a>

## absl::log_internal::LogMessage::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 70 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator =(const LogMessage &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067800"></a>

## absl::log_internal::LogMessage::AtLocation

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 75 · prototype

```
LogMessage & absl::log_internal::LogMessage::AtLocation(absl::string_view file,int line)
```

Комментарий исходника

```
Overrides the location inferred from the callsite.  The string pointed to
by `file` must be valid until the end of the statement.
```

<a id="sym-2067801"></a>

## absl::log_internal::LogMessage::NoPrefix

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 78 · prototype

```
LogMessage & absl::log_internal::LogMessage::NoPrefix()
```

Комментарий исходника

```
Omits the prefix from this line.  The prefix includes metadata about the
logged data such as source code location and timestamp.
```

<a id="sym-2067802"></a>

## absl::log_internal::LogMessage::WithVerbosity

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 86 · prototype

```
LogMessage & absl::log_internal::LogMessage::WithVerbosity(int verbose_level)
```

Комментарий исходника

```
Sets the verbosity field of the logged message as if it was logged by
`VLOG(verbose_level)`.  Unlike `VLOG`, this method does not affect
evaluation of the statement when the specified `verbose_level` has been
disabled.  The only effect is on `absl::LogSink` implementations which
make use of the `absl::LogSink::verbosity()` value.  The value
`absl::LogEntry::kNoVerbosityLevel` can be specified to mark the message
not verbose.
```

<a id="sym-2067803"></a>

## absl::log_internal::LogMessage::WithTimestamp

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 88 · prototype

```
LogMessage & absl::log_internal::LogMessage::WithTimestamp(absl::Time timestamp)
```

Комментарий исходника

```
Uses the specified timestamp instead of one collected in the constructor.
```

<a id="sym-2067804"></a>

## absl::log_internal::LogMessage::WithThreadID

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 90 · prototype

```
LogMessage & absl::log_internal::LogMessage::WithThreadID(absl::LogEntry::tid_t tid)
```

Комментарий исходника

```
Uses the specified thread ID instead of one collected in the constructor.
```

<a id="sym-2067805"></a>

## absl::log_internal::LogMessage::WithMetadataFrom

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 92 · prototype

```
LogMessage & absl::log_internal::LogMessage::WithMetadataFrom(const absl::LogEntry & entry)
```

Комментарий исходника

```
Copies all metadata (but no data) from the specified `absl::LogEntry`.
```

<a id="sym-2067806"></a>

## absl::log_internal::LogMessage::WithPerror

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 96 · prototype

```
LogMessage & absl::log_internal::LogMessage::WithPerror()
```

Комментарий исходника

```
Appends to the logged message a colon, a space, a textual description of
the current value of `errno` (as by strerror(3)), and the numerical value
of `errno`.
```

<a id="sym-2067807"></a>

## absl::log_internal::LogMessage::ToSinkAlso

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 99 · prototype

```
LogMessage & absl::log_internal::LogMessage::ToSinkAlso(absl::LogSink * sink)
```

Комментарий исходника

```
Sends this message to `*sink` in addition to whatever other sinks it would
otherwise have been sent to.  `sink` must not be null.
```

<a id="sym-2067808"></a>

## absl::log_internal::LogMessage::ToSinkOnly

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 101 · prototype

```
LogMessage & absl::log_internal::LogMessage::ToSinkOnly(absl::LogSink * sink)
```

Комментарий исходника

```
Sends this message to `*sink` and no others.  `sink` must not be null.
```

<a id="sym-2067809"></a>

## absl::log_internal::LogMessage::InternalStream

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 104 · function

```
LogMessage & absl::log_internal::LogMessage::InternalStream()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 104–104

```
104 Возвращает *this
```

<a id="sym-2067810"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 110 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(char v)
```

Границы Ctags с фрагментами · строки 110–110

```
110 Возвращает operator<< <char>(v)
```

<a id="sym-2067811"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 111 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(signed char v)
```

Границы Ctags с фрагментами · строки 111–111

```
111 Возвращает operator<< <signed char>(v)
```

<a id="sym-2067812"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 112 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(unsigned char v)
```

Границы Ctags с фрагментами · строки 112–114

```
113 Возвращает operator<< <unsigned char>(v)
```

<a id="sym-2067813"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 115 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(signed short v)
```

Границы Ctags с фрагментами · строки 115–117

```
116 Возвращает operator<< <signed short>(v)
```

<a id="sym-2067814"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 118 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(signed int v)
```

Границы Ctags с фрагментами · строки 118–118

```
118 Возвращает operator<< <signed int>(v)
```

<a id="sym-2067815"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 119 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(signed long v)
```

Границы Ctags с фрагментами · строки 119–121

```
120 Возвращает operator<< <signed long>(v)
```

<a id="sym-2067816"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 122 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(signed long long v)
```

Границы Ctags с фрагментами · строки 122–124

```
123 Возвращает operator<< <signed long long>(v)
```

<a id="sym-2067817"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 125 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(unsigned short v)
```

Границы Ctags с фрагментами · строки 125–127

```
126 Возвращает operator<< <unsigned short>(v)
```

<a id="sym-2067818"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 128 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(unsigned int v)
```

Границы Ctags с фрагментами · строки 128–130

```
129 Возвращает operator<< <unsigned int>(v)
```

<a id="sym-2067819"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 131 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(unsigned long v)
```

Границы Ctags с фрагментами · строки 131–133

```
132 Возвращает operator<< <unsigned long>(v)
```

<a id="sym-2067820"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 134 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(unsigned long long v)
```

Границы Ctags с фрагментами · строки 134–136

```
135 Возвращает operator<< <unsigned long long>(v)
```

<a id="sym-2067821"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 137 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(void * v)
```

Границы Ctags с фрагментами · строки 137–137

```
137 Возвращает operator<< <void*>(v)
```

<a id="sym-2067822"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 138 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(const void * v)
```

Границы Ctags с фрагментами · строки 138–138

```
138 Возвращает operator<< <const void*>(v)
```

<a id="sym-2067823"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 139 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(float v)
```

Границы Ctags с фрагментами · строки 139–139

```
139 Возвращает operator<< <float>(v)
```

<a id="sym-2067824"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 140 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(double v)
```

Границы Ctags с фрагментами · строки 140–140

```
140 Возвращает operator<< <double>(v)
```

<a id="sym-2067825"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 141 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(bool v)
```

Границы Ctags с фрагментами · строки 141–141

```
141 Возвращает operator<< <bool>(v)
```

<a id="sym-2067826"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 145 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(const std::string & v)
```

Комментарий исходника

```
These overloads are more efficient since no `ostream` is involved.
```

<a id="sym-2067827"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 146 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(absl::string_view v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067828"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 149 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(std::ostream & (* m)(std::ostream & os))
```

Комментарий исходника

```
Handle stream manipulators e.g. std::endl.
```

<a id="sym-2067829"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 150 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(std::ios_base & (* m)(std::ios_base & os))
```

Реализация для этой записи пока не установлена.

<a id="sym-2067830"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 165 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(const char (& buf)[SIZE])
```

[Разбор связанной реализации](symbols-2068.md#sym-2067855)

Комментарий исходника

```
Literal strings.  This allows us to record C string literals as literals in
the logging.proto.Value.

Allow this overload to be inlined to prevent generating instantiations of
this template for every value of `SIZE` encountered in each source code
file. That significantly increases linker input sizes. Inlining is cheap
because the argument to this overload is almost always a string literal so
the call to `strlen` can be replaced at compile time. The overload for
`char[]` below should not be inlined. The compiler typically does not have
the string at compile time and cannot replace the call to `strlen` so
inlining it increases the binary size. See the discussion on
cl/107527369.
```

<a id="sym-2067831"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 169 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(char (& buf)[SIZE])
```

[Разбор связанной реализации](symbols-2068.md#sym-2067856)

Комментарий исходника

```
This prevents non-const `char[]` arrays from looking like literals.
```

<a id="sym-2067832"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 175 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(const T & v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2068.md#sym-2067853) · [вариант 2](symbols-2068.md#sym-2067854)

<a id="sym-2067833"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 182 · prototype

```
LogMessage & absl::log_internal::LogMessage::operator <<(const T & v)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2068.md#sym-2067853) · [вариант 2](symbols-2068.md#sym-2067854)

<a id="sym-2067834"></a>

## absl::log_internal::LogMessage::FailWithoutStackTrace

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 190 · prototype

```
void absl::log_internal::LogMessage::FailWithoutStackTrace()
```

Комментарий исходника

```
Call `abort()` or similar to perform `LOG(FATAL)` crash.  It is assumed
that the caller has already generated and written the trace as appropriate.
```

<a id="sym-2067835"></a>

## absl::log_internal::LogMessage::FailQuietly

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 194 · prototype

```
void absl::log_internal::LogMessage::FailQuietly()
```

Комментарий исходника

```
Similar to `FailWithoutStackTrace()`, but without `abort()`.  Terminates
the process with an error exit code.
```

<a id="sym-2067836"></a>

## absl::log_internal::LogMessage::Flush

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 199 · prototype

```
void absl::log_internal::LogMessage::Flush()
```

Комментарий исходника

```
Dispatches the completed `absl::LogEntry` to applicable `absl::LogSink`s.
This might as well be inlined into `~LogMessage` except that
`~LogMessageFatal` needs to call it early.
```

<a id="sym-2067837"></a>

## absl::log_internal::LogMessage::SetFailQuietly

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 203 · prototype

```
void absl::log_internal::LogMessage::SetFailQuietly()
```

Комментарий исходника

```
After this is called, failures are done as quiet as possible for this log
message.
```

<a id="sym-2067838"></a>

## absl::log_internal::LogMessage::OstreamView::OstreamView

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 217 · prototype

```
absl::log_internal::LogMessage::OstreamView::OstreamView(LogMessageData & message_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067839"></a>

## absl::log_internal::LogMessage::OstreamView::OstreamView

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 219 · prototype

```
absl::log_internal::LogMessage::OstreamView::OstreamView(const OstreamView &)
```

Явное объявление · строки 219–219

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067840"></a>

## absl::log_internal::LogMessage::OstreamView::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 220 · prototype

```
OstreamView & absl::log_internal::LogMessage::OstreamView::operator =(const OstreamView &)
```

Явное объявление · строки 220–220

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067841"></a>

## absl::log_internal::LogMessage::OstreamView::stream

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 221 · prototype

```
std::ostream & absl::log_internal::LogMessage::OstreamView::stream()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067842"></a>

## absl::log_internal::LogMessage::CopyToEncodedBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 235 · prototype

```
void absl::log_internal::LogMessage::CopyToEncodedBuffer(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067843"></a>

## absl::log_internal::LogMessage::CopyToEncodedBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 237 · prototype

```
void absl::log_internal::LogMessage::CopyToEncodedBuffer(char ch,size_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067844"></a>

## absl::log_internal::LogMessage::IsFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 240 · prototype

```
bool absl::log_internal::LogMessage::IsFatal() const
```

Комментарий исходника

```
Returns `true` if the message is fatal or enabled debug-fatal.
```

<a id="sym-2067845"></a>

## absl::log_internal::LogMessage::PrepareToDie

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 243 · prototype

```
void absl::log_internal::LogMessage::PrepareToDie()
```

Комментарий исходника

```
Records some tombstone-type data in anticipation of `Die`.
```

<a id="sym-2067846"></a>

## absl::log_internal::LogMessage::Die

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 244 · prototype

```
void absl::log_internal::LogMessage::Die()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067847"></a>

## absl::log_internal::LogMessage::SendToLog

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 246 · prototype

```
void absl::log_internal::LogMessage::SendToLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067848"></a>

## absl::log_internal::LogMessage::LogBacktraceIfNeeded

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 249 · prototype

```
void absl::log_internal::LogMessage::LogBacktraceIfNeeded()
```

Комментарий исходника

```
Checks `FLAGS_log_backtrace_at` and appends a backtrace if appropriate.
```

<a id="sym-2067849"></a>

## absl::log_internal::StringifySink::StringifySink

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 264 · function

```
absl::log_internal::StringifySink::StringifySink(LogMessage & message)
```

AST · строки 264–264

```
264 Инициализирует — : message_(message)
264 Пустое тело функции.
```

<a id="sym-2067850"></a>

## absl::log_internal::StringifySink::Append

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 266 · function

```
void absl::log_internal::StringifySink::Append(size_t count,char ch)
```

AST · строки 266–269

```
267 Вызывает message_.CopyToEncodedBuffer<LogMessage::StringType::kNotLiteral>(ch, count)
```

<a id="sym-2067851"></a>

## absl::log_internal::StringifySink::Append

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 271 · function

```
void absl::log_internal::StringifySink::Append(absl::string_view v)
```

AST · строки 271–273

```
272 Вызывает message_.CopyToEncodedBuffer<LogMessage::StringType::kNotLiteral>(v)
```

<a id="sym-2067852"></a>

## absl::log_internal::AbslFormatFlush

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 276 · function

```
void absl::log_internal::AbslFormatFlush(StringifySink * sink,absl::string_view v)
```

Передаёт управление sink->Append с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 276–278

```
277 Вызывает sink->Append(v)
```

<a id="sym-2067853"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 287 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(const T & v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_LOG_INTERNAL_LOG_MESSAGE_H_
```

Границы Ctags · строки 287–292

```
288 Объявляет — StringifySink sink(*this);
290 Вызывает AbslStringify(sink, v)
291 Возвращает *this
```

<a id="sym-2067854"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 297 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(const T & v)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_LOG_INTERNAL_LOG_MESSAGE_H_
```

Границы Ctags · строки 297–301

```
298 Объявляет — OstreamView view(*data_);
299 Операция — view.stream() << log_internal::NullGuard<T>().Guard(v)
300 Возвращает *this
```

<a id="sym-2067855"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 304 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(const char (& buf)[SIZE])
```

Границы Ctags · строки 304–307

```
305 Вызывает CopyToEncodedBuffer<StringType::kLiteral>(buf)
306 Возвращает *this
```

<a id="sym-2067856"></a>

## absl::log_internal::LogMessage::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 311 · function

```
LogMessage & absl::log_internal::LogMessage::operator <<(char (& buf)[SIZE])
```

Границы Ctags · строки 311–314

```
312 Вызывает CopyToEncodedBuffer<StringType::kNotLiteral>(buf)
313 Возвращает *this
```

<a id="sym-2067857"></a>

## absl::log_internal::LogMessage::CopyToEncodedBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 340 · prototype

```
void absl::log_internal::LogMessage::CopyToEncodedBuffer(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067858"></a>

## absl::log_internal::LogMessage::CopyToEncodedBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 342 · prototype

```
void absl::log_internal::LogMessage::CopyToEncodedBuffer(absl::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067859"></a>

## absl::log_internal::LogMessage::CopyToEncodedBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 345 · prototype

```
void absl::log_internal::LogMessage::CopyToEncodedBuffer(char ch,size_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067860"></a>

## absl::log_internal::LogMessage::CopyToEncodedBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 347 · prototype

```
void absl::log_internal::LogMessage::CopyToEncodedBuffer(char ch,size_t num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067861"></a>

## absl::log_internal::LogMessageFatal::LogMessageFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 354 · prototype

```
absl::log_internal::LogMessageFatal::LogMessageFatal(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067862"></a>

## absl::log_internal::LogMessageFatal::LogMessageFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 355 · prototype

```
absl::log_internal::LogMessageFatal::LogMessageFatal(const char * file,int line,absl::string_view failure_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067863"></a>

## absl::log_internal::LogMessageFatal::~LogMessageFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 357 · prototype

```
absl::log_internal::LogMessageFatal::~LogMessageFatal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067864"></a>

## absl::log_internal::LogMessageDebugFatal::LogMessageDebugFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 365 · prototype

```
absl::log_internal::LogMessageDebugFatal::LogMessageDebugFatal(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067865"></a>

## absl::log_internal::LogMessageDebugFatal::~LogMessageDebugFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 366 · prototype

```
absl::log_internal::LogMessageDebugFatal::~LogMessageDebugFatal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067866"></a>

## absl::log_internal::LogMessageQuietlyDebugFatal::LogMessageQuietlyDebugFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 374 · prototype

```
absl::log_internal::LogMessageQuietlyDebugFatal::LogMessageQuietlyDebugFatal(const char * file,int line)
```

Комментарий исходника

```
DLOG(QFATAL) calls this instead of LogMessageQuietlyFatal to make sure the
destructor is not [[noreturn]] even if this is always FATAL as this is only
invoked when DLOG() is enabled.
```

<a id="sym-2067867"></a>

## absl::log_internal::LogMessageQuietlyDebugFatal::~LogMessageQuietlyDebugFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 375 · prototype

```
absl::log_internal::LogMessageQuietlyDebugFatal::~LogMessageQuietlyDebugFatal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067868"></a>

## absl::log_internal::LogMessageQuietlyFatal::LogMessageQuietlyFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 381 · prototype

```
absl::log_internal::LogMessageQuietlyFatal::LogMessageQuietlyFatal(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067869"></a>

## absl::log_internal::LogMessageQuietlyFatal::LogMessageQuietlyFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 382 · prototype

```
absl::log_internal::LogMessageQuietlyFatal::LogMessageQuietlyFatal(const char * file,int line,absl::string_view failure_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067870"></a>

## absl::log_internal::LogMessageQuietlyFatal::~LogMessageQuietlyFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 384 · prototype

```
absl::log_internal::LogMessageQuietlyFatal::~LogMessageQuietlyFatal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067871"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_message.h, строка 391 · prototype

```
ABSL_ATTRIBUTE_WEAK void ABSL_INTERNAL_C_SYMBOL(AbslInternalOnFatalLogMessage)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2067872"></a>

## absl::log_internal::ThreadIsLoggingToLogSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_sink_set.h, строка 33 · prototype

```
bool absl::log_internal::ThreadIsLoggingToLogSink()
```

Комментарий исходника

```
Returns true if a globally-registered `LogSink`'s `Send()` is currently
being invoked on this thread.
```

<a id="sym-2067873"></a>

## absl::log_internal::LogToSinks

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_sink_set.h, строка 42 · prototype

```
void absl::log_internal::LogToSinks(const absl::LogEntry & entry,absl::Span<absl::LogSink * > extra_sinks,bool extra_sinks_only)
```

Комментарий исходника

```
This function may log to two sets of sinks:

* If `extra_sinks_only` is true, it will dispatch only to `extra_sinks`.
`LogMessage::ToSinkAlso` and `LogMessage::ToSinkOnly` are used to attach
extra sinks to the entry.
* Otherwise it will also log to the global sinks set. This set is managed
by `absl::AddLogSink` and `absl::RemoveLogSink`.
```

<a id="sym-2067874"></a>

## absl::log_internal::AddLogSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_sink_set.h, строка 46 · prototype

```
void absl::log_internal::AddLogSink(absl::LogSink * sink)
```

Комментарий исходника

```
Implementation for operations with log sink set.
```

<a id="sym-2067875"></a>

## absl::log_internal::RemoveLogSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_sink_set.h, строка 47 · prototype

```
void absl::log_internal::RemoveLogSink(absl::LogSink * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067876"></a>

## absl::log_internal::FlushLogSinks

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/log_sink_set.h, строка 48 · prototype

```
void absl::log_internal::FlushLogSinks()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067877"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullguard.h, строка 45 · function

```
const T & absl::log_internal::NullGuard::Guard(const T & v)
```

Границы Ctags · строки 45–45

```
45 Возвращает v
```

<a id="sym-2067878"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullguard.h, строка 49 · function

```
const char * absl::log_internal::NullGuard::Guard(const char * v)
```

AST · строки 49–49

```
49 Возвращает v ? v : kCharNull.data()
```

<a id="sym-2067879"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullguard.h, строка 53 · function

```
const char * absl::log_internal::NullGuard::Guard(const char * v)
```

AST · строки 53–53

```
53 Возвращает v ? v : kCharNull.data()
```

<a id="sym-2067880"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullguard.h, строка 57 · function

```
const signed char * absl::log_internal::NullGuard::Guard(const signed char * v)
```

AST · строки 57–59

```
58 Возвращает v ? v : kSignedCharNull.data()
```

<a id="sym-2067881"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullguard.h, строка 63 · function

```
const signed char * absl::log_internal::NullGuard::Guard(const signed char * v)
```

AST · строки 63–65

```
64 Возвращает v ? v : kSignedCharNull.data()
```

<a id="sym-2067882"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullguard.h, строка 69 · function

```
const unsigned char * absl::log_internal::NullGuard::Guard(const unsigned char * v)
```

AST · строки 69–71

```
70 Возвращает v ? v : kUnsignedCharNull.data()
```

<a id="sym-2067883"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullguard.h, строка 75 · function

```
const unsigned char * absl::log_internal::NullGuard::Guard(const unsigned char * v)
```

AST · строки 75–77

```
76 Возвращает v ? v : kUnsignedCharNull.data()
```

<a id="sym-2067884"></a>

## absl::log_internal::NullGuard::Guard

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullguard.h, строка 81 · function

```
const char * absl::log_internal::NullGuard::Guard(const std::nullptr_t &)
```

Возвращает результат kCharNull.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает kCharNull.data()
```

<a id="sym-2067885"></a>

## absl::log_internal::NullStream::AtLocation

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 49 · function

```
NullStream & absl::log_internal::NullStream::AtLocation(absl::string_view,int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 49–49

```
49 Возвращает *this
```

<a id="sym-2067886"></a>

## absl::log_internal::NullStream::AtLocation

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 51 · function

```
NullStream & absl::log_internal::NullStream::AtLocation(SourceLocationType)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 51–53

```
52 Возвращает *this
```

<a id="sym-2067887"></a>

## absl::log_internal::NullStream::NoPrefix

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 54 · function

```
NullStream & absl::log_internal::NullStream::NoPrefix()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 54–54

```
54 Возвращает *this
```

<a id="sym-2067888"></a>

## absl::log_internal::NullStream::WithVerbosity

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 55 · function

```
NullStream & absl::log_internal::NullStream::WithVerbosity(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 55–55

```
55 Возвращает *this
```

<a id="sym-2067889"></a>

## absl::log_internal::NullStream::WithTimestamp

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 57 · function

```
NullStream & absl::log_internal::NullStream::WithTimestamp(TimeType)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 57–59

```
58 Возвращает *this
```

<a id="sym-2067890"></a>

## absl::log_internal::NullStream::WithThreadID

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 61 · function

```
NullStream & absl::log_internal::NullStream::WithThreadID(Tid)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 61–63

```
62 Возвращает *this
```

<a id="sym-2067891"></a>

## absl::log_internal::NullStream::WithMetadataFrom

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 65 · function

```
NullStream & absl::log_internal::NullStream::WithMetadataFrom(const LogEntryType &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 65–67

```
66 Возвращает *this
```

<a id="sym-2067892"></a>

## absl::log_internal::NullStream::WithPerror

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 68 · function

```
NullStream & absl::log_internal::NullStream::WithPerror()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 68–68

```
68 Возвращает *this
```

<a id="sym-2067893"></a>

## absl::log_internal::NullStream::ToSinkAlso

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 70 · function

```
NullStream & absl::log_internal::NullStream::ToSinkAlso(LogSinkType *)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 70–72

```
71 Возвращает *this
```

<a id="sym-2067894"></a>

## absl::log_internal::NullStream::ToSinkOnly

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 74 · function

```
NullStream & absl::log_internal::NullStream::ToSinkOnly(LogSinkType *)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 74–76

```
75 Возвращает *this
```

<a id="sym-2067895"></a>

## absl::log_internal::NullStream::OutputToSink

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 78 · function

```
NullStream & absl::log_internal::NullStream::OutputToSink(LogSinkType *,bool)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 78–80

```
79 Возвращает *this
```

<a id="sym-2067896"></a>

## absl::log_internal::NullStream::InternalStream

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 81 · function

```
NullStream & absl::log_internal::NullStream::InternalStream()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 81–81

```
81 Возвращает *this
```

<a id="sym-2067897"></a>

## absl::log_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 84 · function

```
NullStream & absl::log_internal::operator <<(NullStream & str,const T &)
```

Границы Ctags · строки 84–86

```
85 Возвращает str
```

<a id="sym-2067898"></a>

## absl::log_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 87 · function

```
NullStream & absl::log_internal::operator <<(NullStream & str,std::ostream & (*)(std::ostream & os))
```

Границы Ctags · строки 87–90

```
89 Возвращает str
```

<a id="sym-2067899"></a>

## absl::log_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 91 · function

```
NullStream & absl::log_internal::operator <<(NullStream & str,std::ios_base & (*)(std::ios_base & os))
```

Границы Ctags · строки 91–94

```
93 Возвращает str
```

<a id="sym-2067900"></a>

## absl::log_internal::NullStreamMaybeFatal::NullStreamMaybeFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 102 · function

```
absl::log_internal::NullStreamMaybeFatal::NullStreamMaybeFatal(absl::LogSeverity severity)
```

AST · строки 102–103

```
103 Инициализирует — : fatal_(severity == absl::LogSeverity::kFatal)
103 Пустое тело функции.
```

<a id="sym-2067901"></a>

## absl::log_internal::NullStreamMaybeFatal::~NullStreamMaybeFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 104 · function

```
absl::log_internal::NullStreamMaybeFatal::~NullStreamMaybeFatal()
```

AST · строки 104–108

```
105 Если (fatal_)
106   Вызывает _exit(1)
```

<a id="sym-2067902"></a>

## absl::log_internal::NullStreamFatal::NullStreamFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 119 · prototype

```
absl::log_internal::NullStreamFatal::NullStreamFatal()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067903"></a>

## absl::log_internal::NullStreamFatal::~NullStreamFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/nullstream.h, строка 120 · function

```
absl::log_internal::NullStreamFatal::~NullStreamFatal()
```

Передаёт управление _exit с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает _exit(1)
```

<a id="sym-2067904"></a>

## absl::log_internal::EncodeVarint

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 72 · prototype

```
bool absl::log_internal::EncodeVarint(uint64_t tag,uint64_t value,absl::Span<char> * buf)
```

Комментарий исходника

```
Encodes the specified integer as a varint field and returns true if it fits.
Used for int32_t, int64_t, uint32_t, uint64_t, bool, and enum field types.
Consumes up to kMaxVarintSize * 2 bytes (20).
```

<a id="sym-2067905"></a>

## absl::log_internal::EncodeVarint

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 73 · function

```
bool absl::log_internal::EncodeVarint(uint64_t tag,int64_t value,absl::Span<char> * buf)
```

AST · строки 73–75

```
74 Возвращает EncodeVarint(tag, static_cast<uint64_t>(value), buf)
```

<a id="sym-2067906"></a>

## absl::log_internal::EncodeVarint

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 76 · function

```
bool absl::log_internal::EncodeVarint(uint64_t tag,uint32_t value,absl::Span<char> * buf)
```

AST · строки 76–78

```
77 Возвращает EncodeVarint(tag, static_cast<uint64_t>(value), buf)
```

<a id="sym-2067907"></a>

## absl::log_internal::EncodeVarint

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 79 · function

```
bool absl::log_internal::EncodeVarint(uint64_t tag,int32_t value,absl::Span<char> * buf)
```

AST · строки 79–81

```
80 Возвращает EncodeVarint(tag, static_cast<uint64_t>(value), buf)
```

<a id="sym-2067908"></a>

## absl::log_internal::EncodeVarintZigZag

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 87 · function

```
bool absl::log_internal::EncodeVarintZigZag(uint64_t tag,int64_t value,absl::Span<char> * buf)
```

AST · строки 87–92

```
89 Если (value < 0)
90   Возвращает EncodeVarint(tag, 2 * static_cast<uint64_t>(-(value + 1)) + 1, buf)
91 Возвращает EncodeVarint(tag, 2 * static_cast<uint64_t>(value), buf)
```

<a id="sym-2067909"></a>

## absl::log_internal::Encode64Bit

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 97 · prototype

```
bool absl::log_internal::Encode64Bit(uint64_t tag,uint64_t value,absl::Span<char> * buf)
```

Комментарий исходника

```
Encodes the specified integer as a 64-bit field and returns true if it fits.
Used for fixed64 and sfixed64 field types.
Consumes up to kMaxVarintSize + 8 bytes (18).
```

<a id="sym-2067910"></a>

## absl::log_internal::Encode64Bit

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 98 · function

```
bool absl::log_internal::Encode64Bit(uint64_t tag,int64_t value,absl::Span<char> * buf)
```

AST · строки 98–100

```
99 Возвращает Encode64Bit(tag, static_cast<uint64_t>(value), buf)
```

<a id="sym-2067911"></a>

## absl::log_internal::Encode64Bit

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 101 · function

```
bool absl::log_internal::Encode64Bit(uint64_t tag,uint32_t value,absl::Span<char> * buf)
```

AST · строки 101–103

```
102 Возвращает Encode64Bit(tag, static_cast<uint64_t>(value), buf)
```

<a id="sym-2067912"></a>

## absl::log_internal::Encode64Bit

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 104 · function

```
bool absl::log_internal::Encode64Bit(uint64_t tag,int32_t value,absl::Span<char> * buf)
```

AST · строки 104–106

```
105 Возвращает Encode64Bit(tag, static_cast<uint64_t>(value), buf)
```

<a id="sym-2067913"></a>

## absl::log_internal::EncodeDouble

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 111 · function

```
bool absl::log_internal::EncodeDouble(uint64_t tag,double value,absl::Span<char> * buf)
```

AST · строки 111–113

```
112 Возвращает Encode64Bit(tag, absl::bit_cast<uint64_t>(value), buf)
```

<a id="sym-2067914"></a>

## absl::log_internal::Encode32Bit

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 118 · prototype

```
bool absl::log_internal::Encode32Bit(uint64_t tag,uint32_t value,absl::Span<char> * buf)
```

Комментарий исходника

```
Encodes the specified integer as a 32-bit field and returns true if it fits.
Used for fixed32 and sfixed32 field types.
Consumes up to kMaxVarintSize + 4 bytes (14).
```

<a id="sym-2067915"></a>

## absl::log_internal::Encode32Bit

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 119 · function

```
bool absl::log_internal::Encode32Bit(uint64_t tag,int32_t value,absl::Span<char> * buf)
```

AST · строки 119–121

```
120 Возвращает Encode32Bit(tag, static_cast<uint32_t>(value), buf)
```

<a id="sym-2067916"></a>

## absl::log_internal::EncodeFloat

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 126 · function

```
bool absl::log_internal::EncodeFloat(uint64_t tag,float value,absl::Span<char> * buf)
```

AST · строки 126–128

```
127 Возвращает Encode32Bit(tag, absl::bit_cast<uint32_t>(value), buf)
```

<a id="sym-2067917"></a>

## absl::log_internal::EncodeBytes

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 134 · prototype

```
bool absl::log_internal::EncodeBytes(uint64_t tag,absl::Span<const char> value,absl::Span<char> * buf)
```

Комментарий исходника

```
Encodes the specified bytes as a length-delimited field and returns true if
they fit.
Used for string, bytes, message, and packed-repeated field type.
Consumes up to kMaxVarintSize * 2 + value.size() bytes (20 + value.size()).
```

<a id="sym-2067918"></a>

## absl::log_internal::EncodeBytesTruncate

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 142 · prototype

```
bool absl::log_internal::EncodeBytesTruncate(uint64_t tag,absl::Span<const char> value,absl::Span<char> * buf)
```

Комментарий исходника

```
Encodes as many of the specified bytes as will fit as a length-delimited
field and returns true as long as the field header (`tag_type` and `length`)
fits.
Used for string, bytes, message, and packed-repeated field type.
Consumes up to kMaxVarintSize * 2 + value.size() bytes (20 + value.size()).
```

<a id="sym-2067919"></a>

## absl::log_internal::EncodeString

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 149 · function

```
bool absl::log_internal::EncodeString(uint64_t tag,absl::string_view value,absl::Span<char> * buf)
```

Возвращает результат EncodeBytes с аргументами tag, value, buf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает EncodeBytes(tag, value, buf)
```

<a id="sym-2067920"></a>

## absl::log_internal::EncodeStringTruncate

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 159 · function

```
bool absl::log_internal::EncodeStringTruncate(uint64_t tag,absl::string_view value,absl::Span<char> * buf)
```

Возвращает результат EncodeBytesTruncate с аргументами tag, value, buf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает EncodeBytesTruncate(tag, value, buf)
```

<a id="sym-2067921"></a>

## absl::log_internal::EncodeMessageStart

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 172 · prototype

```
ABSL_MUST_USE_RESULT absl::Span<char> absl::log_internal::EncodeMessageStart(uint64_t tag,uint64_t max_size,absl::Span<char> * buf)
```

Комментарий исходника

```
Encodes the header for a length-delimited field containing up to `max_size`
bytes or the number remaining in the buffer, whichever is less.  If the
header fits, a non-nullptr `Span` is returned; this must be passed to
`EncodeMessageLength` after all contents are encoded to finalize the length
field.  If the header does not fit, a nullptr `Span` is returned which is
safe to pass to `EncodeMessageLength` but need not be.
Used for string, bytes, message, and packed-repeated field type.
Consumes up to kMaxVarintSize * 2 bytes (20).
```

<a id="sym-2067922"></a>

## absl::log_internal::EncodeMessageLength

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 179 · prototype

```
void absl::log_internal::EncodeMessageLength(absl::Span<char> msg,const absl::Span<char> * buf)
```

Комментарий исходника

```
Finalizes the length field in `msg` so that it encompasses all data encoded
since the call to `EncodeMessageStart` which returned `msg`.  Does nothing if
`msg` is a `nullptr` `Span`.
```

<a id="sym-2067923"></a>

## absl::log_internal::VarintSize

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 188 · function

```
size_t absl::log_internal::VarintSize(uint64_t value)
```

AST · строки 188–190

```
189 Возвращает value < 128 ? 1 : 1 + VarintSize(value >> 7)
```

<a id="sym-2067924"></a>

## absl::log_internal::MinVarintSize

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 191 · function

```
size_t absl::log_internal::MinVarintSize()
```

AST · строки 191–193

```
192 Возвращает VarintSize((std::numeric_limits<uint64_t>::min)())
```

<a id="sym-2067925"></a>

## absl::log_internal::MaxVarintSize

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 194 · function

```
size_t absl::log_internal::MaxVarintSize()
```

AST · строки 194–196

```
195 Возвращает VarintSize((std::numeric_limits<uint64_t>::max)())
```

<a id="sym-2067926"></a>

## absl::log_internal::MaxVarintForSize

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 198 · function

```
uint64_t absl::log_internal::MaxVarintForSize(size_t size)
```

AST · строки 198–201

```
199 Возвращает size >= 10 ? (std::numeric_limits<uint64_t>::max)() : (static_cast<uint64_t>(1) << size * 7) - 1
```

<a id="sym-2067927"></a>

## absl::log_internal::BufferSizeFor

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 210 · function

```
size_t absl::log_internal::BufferSizeFor()
```

AST · строки 210–210

```
210 Возвращает 0
```

<a id="sym-2067928"></a>

## absl::log_internal::BufferSizeFor

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 212 · function

```
size_t absl::log_internal::BufferSizeFor(WireType type,T...tail)
```

AST · строки 212–219

```
214 Возвращает MaxVarintSize() + (type == WireType::kVarint ? MaxVarintSize() : // type == WireType::k64Bit ? 8 : // type == WireType::k32Bit ? 4 : MaxVarintSize()) + // BufferSizeFor(tail...)
```

<a id="sym-2067929"></a>

## absl::log_internal::ProtoField::DecodeFrom

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 234 · prototype

```
bool absl::log_internal::ProtoField::DecodeFrom(absl::Span<const char> * data)
```

Комментарий исходника

```
Consumes bytes from `data` and returns true if there were any bytes to
decode.
```

<a id="sym-2067930"></a>

## absl::log_internal::ProtoField::tag

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 235 · function

```
uint64_t absl::log_internal::ProtoField::tag() const
```

AST · строки 235–235

```
235 Возвращает tag_
```

<a id="sym-2067931"></a>

## absl::log_internal::ProtoField::type

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 236 · function

```
WireType absl::log_internal::ProtoField::type() const
```

AST · строки 236–236

```
236 Возвращает type_
```

<a id="sym-2067932"></a>

## absl::log_internal::ProtoField::double_value

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 242 · function

```
double absl::log_internal::ProtoField::double_value() const
```

AST · строки 242–242

```
242 Возвращает absl::bit_cast<double>(value_)
```

<a id="sym-2067933"></a>

## absl::log_internal::ProtoField::float_value

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 243 · function

```
float absl::log_internal::ProtoField::float_value() const
```

AST · строки 243–245

```
244 Возвращает absl::bit_cast<float>(static_cast<uint32_t>(value_))
```

<a id="sym-2067934"></a>

## absl::log_internal::ProtoField::int32_value

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 246 · function

```
int32_t absl::log_internal::ProtoField::int32_value() const
```

AST · строки 246–246

```
246 Возвращает static_cast<int32_t>(value_)
```

<a id="sym-2067935"></a>

## absl::log_internal::ProtoField::int64_value

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 247 · function

```
int64_t absl::log_internal::ProtoField::int64_value() const
```

AST · строки 247–247

```
247 Возвращает static_cast<int64_t>(value_)
```

<a id="sym-2067936"></a>

## absl::log_internal::ProtoField::sint32_value

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 248 · function

```
int32_t absl::log_internal::ProtoField::sint32_value() const
```

AST · строки 248–251

```
249 Если (value_ % 2)
249   Возвращает static_cast<int32_t>(0 - ((value_ - 1) / 2) - 1)
250 Возвращает static_cast<int32_t>(value_ / 2)
```

<a id="sym-2067937"></a>

## absl::log_internal::ProtoField::sint64_value

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 252 · function

```
int64_t absl::log_internal::ProtoField::sint64_value() const
```

AST · строки 252–255

```
253 Если (value_ % 2)
253   Возвращает 0 - ((value_ - 1) / 2) - 1
254 Возвращает value_ / 2
```

<a id="sym-2067938"></a>

## absl::log_internal::ProtoField::uint32_value

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 256 · function

```
uint32_t absl::log_internal::ProtoField::uint32_value() const
```

AST · строки 256–256

```
256 Возвращает static_cast<uint32_t>(value_)
```

<a id="sym-2067939"></a>

## absl::log_internal::ProtoField::uint64_value

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 257 · function

```
uint64_t absl::log_internal::ProtoField::uint64_value() const
```

AST · строки 257–257

```
257 Возвращает value_
```

<a id="sym-2067940"></a>

## absl::log_internal::ProtoField::bool_value

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 258 · function

```
bool absl::log_internal::ProtoField::bool_value() const
```

Результат определяет оператор != для левого операнда value_ и правого операнда 0.

AST · строки 258–258

```
258 Возвращает value_ != 0
```

<a id="sym-2067941"></a>

## absl::log_internal::ProtoField::bytes_value

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 265 · function

```
absl::Span<const char> absl::log_internal::ProtoField::bytes_value() const
```

AST · строки 265–265

```
265 Возвращает data_
```

<a id="sym-2067942"></a>

## absl::log_internal::ProtoField::string_value

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 266 · function

```
absl::string_view absl::log_internal::ProtoField::string_value() const
```

AST · строки 266–269

```
267 Объявляет — const auto data = bytes_value();
268 Возвращает absl::string_view(data.data(), data.size())
```

<a id="sym-2067943"></a>

## absl::log_internal::ProtoField::encoded_length

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/proto.h, строка 273 · function

```
uint64_t absl::log_internal::ProtoField::encoded_length() const
```

AST · строки 273–273

```
273 Возвращает value_
```

<a id="sym-2067944"></a>

## absl::log_internal::AsLiteralImpl::AsLiteralImpl

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/structured.h, строка 34 · function

```
absl::log_internal::AsLiteralImpl::AsLiteralImpl(absl::string_view str)
```

AST · строки 34–34

```
34 Инициализирует — : str_(str)
34 Пустое тело функции.
```

<a id="sym-2067945"></a>

## absl::log_internal::AsLiteralImpl::AsLiteralImpl

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/structured.h, строка 35 · prototype

```
absl::log_internal::AsLiteralImpl::AsLiteralImpl(const AsLiteralImpl &)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067946"></a>

## absl::log_internal::AsLiteralImpl::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/structured.h, строка 36 · prototype

```
AsLiteralImpl & absl::log_internal::AsLiteralImpl::operator =(const AsLiteralImpl &)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2067947"></a>

## absl::log_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/structured.h, строка 41 · function

```
std::ostream & absl::log_internal::operator <<(std::ostream & os,AsLiteralImpl as_literal)
```

Границы Ctags · строки 41–43

```
42 Возвращает os << as_literal.str_
```

<a id="sym-2067948"></a>

## absl::log_internal::AsLiteralImpl::AddToMessage

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/structured.h, строка 44 · function

```
void absl::log_internal::AsLiteralImpl::AddToMessage(log_internal::LogMessage & m)
```

AST · строки 44–46

```
45 Вызывает m.CopyToEncodedBuffer<log_internal::LogMessage::StringType::kLiteral>(str_)
```

<a id="sym-2067949"></a>

## absl::log_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/structured.h, строка 47 · function

```
log_internal::LogMessage & absl::log_internal::operator <<(log_internal::LogMessage & m,AsLiteralImpl as_literal)
```

Границы Ctags · строки 47–51

```
49 Вызывает as_literal.AddToMessage(m)
50 Возвращает m
```

<a id="sym-2067950"></a>

## absl::log_internal::WriteToStderr::WriteToStderr

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_actions.h, строка 45 · function

```
absl::log_internal::WriteToStderr::WriteToStderr(absl::string_view m)
```

AST · строки 45–45

```
45 Инициализирует — : message(m)
45 Пустое тело функции.
```

<a id="sym-2067951"></a>

## absl::log_internal::WriteToStderr::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_actions.h, строка 49 · function

```
void absl::log_internal::WriteToStderr::operator ()(const Args &...) const
```

AST · строки 49–51

```
50 Операция — std::cerr << message << std::endl
```

<a id="sym-2067952"></a>

## absl::log_internal::WriteToStderrWithFilename::WriteToStderrWithFilename

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_actions.h, строка 55 · function

```
absl::log_internal::WriteToStderrWithFilename::WriteToStderrWithFilename(absl::string_view m)
```

AST · строки 55–55

```
55 Инициализирует — : message(m)
55 Пустое тело функции.
```

<a id="sym-2067953"></a>

## absl::log_internal::WriteToStderrWithFilename::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_actions.h, строка 59 · prototype

```
void absl::log_internal::WriteToStderrWithFilename::operator ()(const absl::LogEntry & entry) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067954"></a>

## absl::log_internal::WriteEntryToStderr::WriteEntryToStderr

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_actions.h, строка 63 · function

```
absl::log_internal::WriteEntryToStderr::WriteEntryToStderr(absl::string_view m)
```

AST · строки 63–63

```
63 Инициализирует — : message(m)
63 Пустое тело функции.
```

<a id="sym-2067955"></a>

## absl::log_internal::WriteEntryToStderr::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_actions.h, строка 67 · prototype

```
void absl::log_internal::WriteEntryToStderr::operator ()(const absl::LogEntry & entry) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067956"></a>

## absl::log_internal::WriteEntryToStderr::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_actions.h, строка 68 · prototype

```
void absl::log_internal::WriteEntryToStderr::operator ()(absl::LogSeverity,absl::string_view,absl::string_view) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2067957"></a>

## absl::log_internal::DeathTestExpectedLogging

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_actions.h, строка 76 · function

```
WriteEntryToStderr absl::log_internal::DeathTestExpectedLogging()
```

AST · строки 76–78

```
77 Возвращает WriteEntryToStderr{"Mock received expected entry:"}
```

<a id="sym-2067958"></a>

## absl::log_internal::DeathTestUnexpectedLogging

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_actions.h, строка 82 · function

```
WriteEntryToStderr absl::log_internal::DeathTestUnexpectedLogging()
```

AST · строки 82–84

```
83 Возвращает WriteEntryToStderr{"Mock received unexpected entry:"}
```

<a id="sym-2067959"></a>

## absl::log_internal::LoggingEnabledAt

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_helpers.h, строка 43 · prototype

```
bool absl::log_internal::LoggingEnabledAt(absl::LogSeverity severity)
```

Комментарий исходника

```
Returns false if the specified severity level is disabled by
`ABSL_MIN_LOG_LEVEL` or `absl::MinLogLevel()`.
```

<a id="sym-2067960"></a>

## absl::log_internal::DiedOfFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_helpers.h, строка 51 · prototype

```
bool absl::log_internal::DiedOfFatal(int exit_status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067961"></a>

## absl::log_internal::DiedOfQFatal

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_helpers.h, строка 52 · prototype

```
bool absl::log_internal::DiedOfQFatal(int exit_status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067962"></a>

## absl::log_internal::LogTestEnvironment::~LogTestEnvironment

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_helpers.h, строка 62 · prototype

```
absl::log_internal::LogTestEnvironment::~LogTestEnvironment()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2067963"></a>

## absl::log_internal::LogTestEnvironment::SetUp

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_helpers.h, строка 64 · prototype

```
void absl::log_internal::LogTestEnvironment::SetUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067964"></a>

## absl::log_internal::AsString

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 43 · prototype

```
::testing::Matcher<absl::string_view> absl::log_internal::AsString(const::testing::Matcher<const std::string &> & str_matcher)
```

Комментарий исходника

```
In some configurations, Googletest's string matchers (e.g.
`::testing::EndsWith`) need help to match `absl::string_view`.
```

<a id="sym-2067965"></a>

## absl::log_internal::SourceFilename

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 47 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::SourceFilename(const::testing::Matcher<absl::string_view> & source_filename)
```

Комментарий исходника

```
These matchers correspond to the components of `absl::LogEntry`.
```

<a id="sym-2067966"></a>

## absl::log_internal::SourceBasename

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 49 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::SourceBasename(const::testing::Matcher<absl::string_view> & source_basename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067967"></a>

## absl::log_internal::SourceLine

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 55 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::SourceLine(const::testing::Matcher<int> & source_line)
```

Комментарий исходника

```
Be careful with this one; multi-line statements using `__LINE__` evaluate
differently on different platforms.  In particular, the MSVC implementation
of `EXPECT_DEATH` returns the line number of the macro expansion to all lines
within the code block that's expected to die.
```

<a id="sym-2067968"></a>

## absl::log_internal::Prefix

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 57 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::Prefix(const::testing::Matcher<bool> & prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067969"></a>

## absl::log_internal::LogSeverity

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 59 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::LogSeverity(const::testing::Matcher<absl::LogSeverity> & log_severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067970"></a>

## absl::log_internal::Timestamp

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 61 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::Timestamp(const::testing::Matcher<absl::Time> & timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067971"></a>

## absl::log_internal::InMatchWindow

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 65 · prototype

```
::testing::Matcher<absl::Time> absl::log_internal::InMatchWindow()
```

Комментарий исходника

```
Matches if the `LogEntry`'s timestamp falls after the instantiation of this
matcher and before its execution, as is normal when used with EXPECT_CALL.
```

<a id="sym-2067972"></a>

## absl::log_internal::ThreadID

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 66 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::ThreadID(const::testing::Matcher<absl::LogEntry::tid_t> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067973"></a>

## absl::log_internal::TextMessageWithPrefixAndNewline

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 68 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::TextMessageWithPrefixAndNewline(const::testing::Matcher<absl::string_view> & text_message_with_prefix_and_newline)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067974"></a>

## absl::log_internal::TextMessageWithPrefix

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 71 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::TextMessageWithPrefix(const::testing::Matcher<absl::string_view> & text_message_with_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067975"></a>

## absl::log_internal::TextMessage

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 73 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::TextMessage(const::testing::Matcher<absl::string_view> & text_message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067976"></a>

## absl::log_internal::TextPrefix

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 75 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::TextPrefix(const::testing::Matcher<absl::string_view> & text_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067977"></a>

## absl::log_internal::Verbosity

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 77 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::Verbosity(const::testing::Matcher<int> & verbosity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067978"></a>

## absl::log_internal::Stacktrace

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 79 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::Stacktrace(const::testing::Matcher<absl::string_view> & stacktrace)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067979"></a>

## absl::log_internal::MatchesOstream

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 82 · prototype

```
::testing::Matcher<absl::string_view> absl::log_internal::MatchesOstream(const std::ostringstream & stream)
```

Комментарий исходника

```
Behaves as `Eq(stream.str())`, but produces better failure messages.
```

<a id="sym-2067980"></a>

## absl::log_internal::DeathTestValidateExpectations

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 84 · prototype

```
::testing::Matcher<const std::string &> absl::log_internal::DeathTestValidateExpectations()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067981"></a>

## absl::log_internal::RawEncodedMessage

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/test_matchers.h, строка 86 · prototype

```
::testing::Matcher<const absl::LogEntry &> absl::log_internal::RawEncodedMessage(const::testing::Matcher<absl::string_view> & raw_encoded_message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067982"></a>

## absl::log_internal::RegisterAndInitialize

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 48 · prototype

```
int absl::log_internal::RegisterAndInitialize(VLogSite * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2067983"></a>

## absl::log_internal::UpdateVLogSites

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 49 · prototype

```
void absl::log_internal::UpdateVLogSites()
```

Реализация для этой записи пока не установлена.

<a id="sym-2067984"></a>

## absl::log_internal::VLogSite::VLogSite

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 63 · function

```
absl::log_internal::VLogSite::VLogSite(const char * f)
```

AST · строки 63–64

```
64 Инициализирует — : file_(f), v_(kUninitialized), next_(nullptr)
64 Пустое тело функции.
```

<a id="sym-2067985"></a>

## absl::log_internal::VLogSite::VLogSite

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 65 · prototype

```
absl::log_internal::VLogSite::VLogSite(const VLogSite &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2067986"></a>

## absl::log_internal::VLogSite::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 66 · prototype

```
VLogSite & absl::log_internal::VLogSite::operator =(const VLogSite &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2067987"></a>

## absl::log_internal::VLogSite::IsEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 72 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE bool absl::log_internal::VLogSite::IsEnabled(int level)
```

AST · строки 72–93

```
73 Объявляет — int stale_v = v_.load(std::memory_order_relaxed);
74 Если (ABSL_PREDICT_TRUE(level > stale_v))
75   Возвращает false
82 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_constant_p) || defined(__GNUC__)
83   Если (__builtin_constant_p(level))
84     Если (level == 0)
84       Возвращает SlowIsEnabled0(stale_v)
85     Если (level == 1)
85       Возвращает SlowIsEnabled1(stale_v)
86     Если (level == 2)
86       Возвращает SlowIsEnabled2(stale_v)
87     Если (level == 3)
87       Возвращает SlowIsEnabled3(stale_v)
88     Если (level == 4)
88       Возвращает SlowIsEnabled4(stale_v)
89     Если (level == 5)
89       Возвращает SlowIsEnabled5(stale_v)
92 Возвращает SlowIsEnabled(stale_v, level)
```

<a id="sym-2067988"></a>

## absl::log_internal::VLogSite::SlowIsEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 110 · prototype

```
ABSL_ATTRIBUTE_NOINLINE bool absl::log_internal::VLogSite::SlowIsEnabled(int stale_v,int level)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 92](symbols-2068.md#sym-2067987)

<a id="sym-2067989"></a>

## absl::log_internal::VLogSite::SlowIsEnabled0

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 111 · prototype

```
ABSL_ATTRIBUTE_NOINLINE bool absl::log_internal::VLogSite::SlowIsEnabled0(int stale_v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-2068.md#sym-2067987)

<a id="sym-2067990"></a>

## absl::log_internal::VLogSite::SlowIsEnabled1

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 112 · prototype

```
ABSL_ATTRIBUTE_NOINLINE bool absl::log_internal::VLogSite::SlowIsEnabled1(int stale_v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 85](symbols-2068.md#sym-2067987)

<a id="sym-2067991"></a>

## absl::log_internal::VLogSite::SlowIsEnabled2

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 113 · prototype

```
ABSL_ATTRIBUTE_NOINLINE bool absl::log_internal::VLogSite::SlowIsEnabled2(int stale_v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 86](symbols-2068.md#sym-2067987)

<a id="sym-2067992"></a>

## absl::log_internal::VLogSite::SlowIsEnabled3

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 114 · prototype

```
ABSL_ATTRIBUTE_NOINLINE bool absl::log_internal::VLogSite::SlowIsEnabled3(int stale_v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 87](symbols-2068.md#sym-2067987)

<a id="sym-2067993"></a>

## absl::log_internal::VLogSite::SlowIsEnabled4

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 115 · prototype

```
ABSL_ATTRIBUTE_NOINLINE bool absl::log_internal::VLogSite::SlowIsEnabled4(int stale_v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 88](symbols-2068.md#sym-2067987)

<a id="sym-2067994"></a>

## absl::log_internal::VLogSite::SlowIsEnabled5

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 116 · prototype

```
ABSL_ATTRIBUTE_NOINLINE bool absl::log_internal::VLogSite::SlowIsEnabled5(int stale_v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 89](symbols-2068.md#sym-2067987)

<a id="sym-2067995"></a>

## absl::log_internal::VLogLevel

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 128 · prototype

```
int absl::log_internal::VLogLevel(absl::string_view file)
```

Комментарий исходника

```
Returns the current verbose log level of `file`.
Does not allocate memory.
```

<a id="sym-2067996"></a>

## absl::log_internal::RegisterAndInitialize

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 133 · prototype

```
int absl::log_internal::RegisterAndInitialize(VLogSite * v)
```

Комментарий исходника

```
Registers a site `v` to get updated as `vmodule` and `v` change.  Also
initializes the site based on their current values, and returns that result.
Does not allocate memory.
```

<a id="sym-2067997"></a>

## absl::log_internal::UpdateVLogSites

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 136 · prototype

```
void absl::log_internal::UpdateVLogSites()
```

Комментарий исходника

```
Allocates memory.
```

<a id="sym-2067998"></a>

## absl::log_internal::UpdateVModule

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 140 · prototype

```
void absl::log_internal::UpdateVModule(absl::string_view vmodule)
```

Комментарий исходника

```
Completely overwrites the saved value of `vmodule`.
Allocates memory.
```

<a id="sym-2067999"></a>

## absl::log_internal::UpdateGlobalVLogLevel

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 144 · prototype

```
int absl::log_internal::UpdateGlobalVLogLevel(int v)
```

Комментарий исходника

```
Updates the global verbosity level to `v` and returns the prior value.
Allocates memory.
```

<a id="sym-2068000"></a>

## absl::log_internal::PrependVModule

Source/ThirdParty/abseil/20240722.0/include/absl/log/internal/vlog_config.h, строка 150 · prototype

```
int absl::log_internal::PrependVModule(absl::string_view module_pattern,int log_level)
```

Комментарий исходника

```
Atomically prepends `module_pattern=log_level` to the start of vmodule.
Returns the prior value for `module_pattern` if there was an exact match and
`global_v` otherwise.
Allocates memory.
```

