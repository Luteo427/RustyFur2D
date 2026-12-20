# Записи 2101001–2102000

[По модулям](README.md) · [Предыдущий том](symbols-2101.md) · [Следующий том](symbols-2103.md)

<a id="sym-2101001"></a>

## simde_vst1q_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 297 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_lane_u8(uint8_t * ptr,simde_uint8x16_t val,const int lane)
```

Границы Ctags · строки 297–305

```
299 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
300   Вызывает SIMDE_CONSTIFY_16_NO_RESULT_(vst1q_lane_u8, HEDLEY_UNREACHABLE(), lane, ptr, val)
301   Ветка препроцессора — #else
302     Объявляет — simde_uint8x16_private val_ = simde_uint8x16_to_private(val);
303     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2101002"></a>

## simde_vst1q_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 313 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_lane_u16(uint16_t * ptr,simde_uint16x8_t val,const int lane)
```

Границы Ctags · строки 313–321

```
315 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
316   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst1q_lane_u16, HEDLEY_UNREACHABLE(), lane, ptr, val)
317   Ветка препроцессора — #else
318     Объявляет — simde_uint16x8_private val_ = simde_uint16x8_to_private(val);
319     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2101003"></a>

## simde_vst1q_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 329 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_lane_u32(uint32_t * ptr,simde_uint32x4_t val,const int lane)
```

Границы Ctags · строки 329–337

```
331 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
332   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst1q_lane_u32, HEDLEY_UNREACHABLE(), lane, ptr, val)
333   Ветка препроцессора — #else
334     Объявляет — simde_uint32x4_private val_ = simde_uint32x4_to_private(val);
335     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2101004"></a>

## simde_vst1q_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/st1_lane.h, строка 345 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst1q_lane_u64(uint64_t * ptr,simde_uint64x2_t val,const int lane)
```

Границы Ctags · строки 345–353

```
347 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
348   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst1q_lane_u64, HEDLEY_UNREACHABLE(), lane, ptr, val)
349   Ветка препроцессора — #else
350     Объявляет — simde_uint64x2_private val_ = simde_uint64x2_to_private(val);
351     Записывает в *ptr значение val_.values[lane]
```

<a id="sym-2101005"></a>

## simde_vst2_f32

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 43 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_f32(simde_float32_t * ptr,simde_float32x2x2_t val)
```

AST · строки 43–55

```
44 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
45   Вызывает vst2_f32(ptr, val)
46   Ветка препроцессора — #else
47     Объявляет — simde_float32_t buf[4];
48     Объявляет — simde_float32x2_private a_[2] = {simde_float32x2_to_private(val.val[0]), simde_float32x2_to_private(val.val[1])};
50     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
51       Записывает в buf[i] значение a_[i % 2].values[i / 2]
53     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101006"></a>

## simde_vst2_f64

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 63 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_f64(simde_float64_t * ptr,simde_float64x1x2_t val)
```

AST · строки 63–75

```
64 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
65   Вызывает vst2_f64(ptr, val)
66   Ветка препроцессора — #else
67     Объявляет — simde_float64_t buf[2];
68     Объявляет — simde_float64x1_private a_[2] = {simde_float64x1_to_private(val.val[0]), simde_float64x1_to_private(val.val[1])};
70     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
71       Записывает в buf[i] значение a_[i % 2].values[i / 2]
73     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101007"></a>

## simde_vst2_s8

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_s8(int8_t * ptr,simde_int8x8x2_t val)
```

AST · строки 83–95

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
85   Вызывает vst2_s8(ptr, val)
86   Ветка препроцессора — #else
87     Объявляет — int8_t buf[16];
88     Объявляет — simde_int8x8_private a_[2] = {simde_int8x8_to_private(val.val[0]), simde_int8x8_to_private(val.val[1])};
90     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
91       Записывает в buf[i] значение a_[i % 2].values[i / 2]
93     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101008"></a>

## simde_vst2_s16

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 103 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_s16(int16_t * ptr,simde_int16x4x2_t val)
```

AST · строки 103–115

```
104 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
105   Вызывает vst2_s16(ptr, val)
106   Ветка препроцессора — #else
107     Объявляет — int16_t buf[8];
108     Объявляет — simde_int16x4_private a_[2] = {simde_int16x4_to_private(val.val[0]), simde_int16x4_to_private(val.val[1])};
110     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
111       Записывает в buf[i] значение a_[i % 2].values[i / 2]
113     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101009"></a>

## simde_vst2_s32

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_s32(int32_t * ptr,simde_int32x2x2_t val)
```

AST · строки 123–135

```
124 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
125   Вызывает vst2_s32(ptr, val)
126   Ветка препроцессора — #else
127     Объявляет — int32_t buf[4];
128     Объявляет — simde_int32x2_private a_[2] = {simde_int32x2_to_private(val.val[0]), simde_int32x2_to_private(val.val[1])};
130     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
131       Записывает в buf[i] значение a_[i % 2].values[i / 2]
133     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101010"></a>

## simde_vst2_s64

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_s64(int64_t * ptr,simde_int64x1x2_t val)
```

AST · строки 143–155

```
144 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
145   Вызывает vst2_s64(ptr, val)
146   Ветка препроцессора — #else
147     Объявляет — int64_t buf[2];
148     Объявляет — simde_int64x1_private a_[2] = {simde_int64x1_to_private(val.val[0]), simde_int64x1_to_private(val.val[1])};
150     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
151       Записывает в buf[i] значение a_[i % 2].values[i / 2]
153     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101011"></a>

## simde_vst2_u8

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 163 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_u8(uint8_t * ptr,simde_uint8x8x2_t val)
```

AST · строки 163–175

```
164 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
165   Вызывает vst2_u8(ptr, val)
166   Ветка препроцессора — #else
167     Объявляет — uint8_t buf[16];
168     Объявляет — simde_uint8x8_private a_[2] = {simde_uint8x8_to_private(val.val[0]), simde_uint8x8_to_private(val.val[1])};
170     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
171       Записывает в buf[i] значение a_[i % 2].values[i / 2]
173     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101012"></a>

## simde_vst2_u16

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 183 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_u16(uint16_t * ptr,simde_uint16x4x2_t val)
```

AST · строки 183–195

```
184 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
185   Вызывает vst2_u16(ptr, val)
186   Ветка препроцессора — #else
187     Объявляет — uint16_t buf[8];
188     Объявляет — simde_uint16x4_private a_[2] = {simde_uint16x4_to_private(val.val[0]), simde_uint16x4_to_private(val.val[1])};
190     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
191       Записывает в buf[i] значение a_[i % 2].values[i / 2]
193     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101013"></a>

## simde_vst2_u32

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_u32(uint32_t * ptr,simde_uint32x2x2_t val)
```

AST · строки 203–215

```
204 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
205   Вызывает vst2_u32(ptr, val)
206   Ветка препроцессора — #else
207     Объявляет — uint32_t buf[4];
208     Объявляет — simde_uint32x2_private a_[2] = {simde_uint32x2_to_private(val.val[0]), simde_uint32x2_to_private(val.val[1])};
210     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
211       Записывает в buf[i] значение a_[i % 2].values[i / 2]
213     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101014"></a>

## simde_vst2_u64

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 223 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_u64(uint64_t * ptr,simde_uint64x1x2_t val)
```

AST · строки 223–235

```
224 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
225   Вызывает vst2_u64(ptr, val)
226   Ветка препроцессора — #else
227     Объявляет — uint64_t buf[2];
228     Объявляет — simde_uint64x1_private a_[2] = {simde_uint64x1_to_private(val.val[0]), simde_uint64x1_to_private(val.val[1])};
230     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
231       Записывает в buf[i] значение a_[i % 2].values[i / 2]
233     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101015"></a>

## simde_vst2q_f32

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 243 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_f32(simde_float32_t * ptr,simde_float32x4x2_t val)
```

AST · строки 243–251

```
244 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
245   Вызывает vst2q_f32(ptr, val)
246   Ветка препроцессора — #else
247     Объявляет — simde_float32x4x2_t r = simde_vzipq_f32(val.val[0], val.val[1]);
248     Вызывает simde_vst1q_f32(ptr, r.val[0])
249     Вызывает simde_vst1q_f32(ptr+4, r.val[1])
```

<a id="sym-2101016"></a>

## simde_vst2q_f64

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 259 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_f64(simde_float64_t * ptr,simde_float64x2x2_t val)
```

AST · строки 259–271

```
260 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
261   Вызывает vst2q_f64(ptr, val)
262   Ветка препроцессора — #else
263     Объявляет — simde_float64_t buf[4];
264     Объявляет — simde_float64x2_private a_[2] = {simde_float64x2_to_private(val.val[0]), simde_float64x2_to_private(val.val[1])};
266     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
267       Записывает в buf[i] значение a_[i % 2].values[i / 2]
269     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101017"></a>

## simde_vst2q_s8

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_s8(int8_t * ptr,simde_int8x16x2_t val)
```

AST · строки 279–287

```
280 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
281   Вызывает vst2q_s8(ptr, val)
282   Ветка препроцессора — #else
283     Объявляет — simde_int8x16x2_t r = simde_vzipq_s8(val.val[0], val.val[1]);
284     Вызывает simde_vst1q_s8(ptr, r.val[0])
285     Вызывает simde_vst1q_s8(ptr+16, r.val[1])
```

<a id="sym-2101018"></a>

## simde_vst2q_s16

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 295 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_s16(int16_t * ptr,simde_int16x8x2_t val)
```

AST · строки 295–303

```
296 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
297   Вызывает vst2q_s16(ptr, val)
298   Ветка препроцессора — #else
299     Объявляет — simde_int16x8x2_t r = simde_vzipq_s16(val.val[0], val.val[1]);
300     Вызывает simde_vst1q_s16(ptr, r.val[0])
301     Вызывает simde_vst1q_s16(ptr+8, r.val[1])
```

<a id="sym-2101019"></a>

## simde_vst2q_s32

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 311 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_s32(int32_t * ptr,simde_int32x4x2_t val)
```

AST · строки 311–319

```
312 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
313   Вызывает vst2q_s32(ptr, val)
314   Ветка препроцессора — #else
315     Объявляет — simde_int32x4x2_t r = simde_vzipq_s32(val.val[0], val.val[1]);
316     Вызывает simde_vst1q_s32(ptr, r.val[0])
317     Вызывает simde_vst1q_s32(ptr+4, r.val[1])
```

<a id="sym-2101020"></a>

## simde_vst2q_s64

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 327 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_s64(int64_t * ptr,simde_int64x2x2_t val)
```

AST · строки 327–339

```
328 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
329   Вызывает vst2q_s64(ptr, val)
330   Ветка препроцессора — #else
331     Объявляет — int64_t buf[4];
332     Объявляет — simde_int64x2_private a_[2] = {simde_int64x2_to_private(val.val[0]), simde_int64x2_to_private(val.val[1])};
334     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
335       Записывает в buf[i] значение a_[i % 2].values[i / 2]
337     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101021"></a>

## simde_vst2q_u8

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 347 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_u8(uint8_t * ptr,simde_uint8x16x2_t val)
```

AST · строки 347–355

```
348 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
349   Вызывает vst2q_u8(ptr, val)
350   Ветка препроцессора — #else
351     Объявляет — simde_uint8x16x2_t r = simde_vzipq_u8(val.val[0], val.val[1]);
352     Вызывает simde_vst1q_u8(ptr, r.val[0])
353     Вызывает simde_vst1q_u8(ptr+16, r.val[1])
```

<a id="sym-2101022"></a>

## simde_vst2q_u16

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 363 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_u16(uint16_t * ptr,simde_uint16x8x2_t val)
```

AST · строки 363–371

```
364 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
365   Вызывает vst2q_u16(ptr, val)
366   Ветка препроцессора — #else
367     Объявляет — simde_uint16x8x2_t r = simde_vzipq_u16(val.val[0], val.val[1]);
368     Вызывает simde_vst1q_u16(ptr, r.val[0])
369     Вызывает simde_vst1q_u16(ptr+8, r.val[1])
```

<a id="sym-2101023"></a>

## simde_vst2q_u32

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 379 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_u32(uint32_t * ptr,simde_uint32x4x2_t val)
```

AST · строки 379–387

```
380 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
381   Вызывает vst2q_u32(ptr, val)
382   Ветка препроцессора — #else
383     Объявляет — simde_uint32x4x2_t r = simde_vzipq_u32(val.val[0], val.val[1]);
384     Вызывает simde_vst1q_u32(ptr, r.val[0])
385     Вызывает simde_vst1q_u32(ptr+4, r.val[1])
```

<a id="sym-2101024"></a>

## simde_vst2q_u64

Source/ThirdParty/simde/include/simde/arm/neon/st2.h, строка 395 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_u64(uint64_t * ptr,simde_uint64x2x2_t val)
```

AST · строки 395–407

```
396 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
397   Вызывает vst2q_u64(ptr, val)
398   Ветка препроцессора — #else
399     Объявляет — uint64_t buf[4];
400     Объявляет — simde_uint64x2_private a_[2] = {simde_uint64x2_to_private(val.val[0]), simde_uint64x2_to_private(val.val[1])};
402     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 2 ; i++)
403       Записывает в buf[i] значение a_[i % 2].values[i / 2]
405     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101025"></a>

## simde_vst2_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 40 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_lane_s8(int8_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_int8x8x2_t val,const int lane)
```

Границы Ctags · строки 40–51

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst2_lane_s8, HEDLEY_UNREACHABLE(), lane, ptr, val)
44   Ветка препроцессора — #else
45     Объявляет — simde_int8x8_private r;
46     Цикл — for (size_t i = 0 ; i < 2 ; i++)
47       Записывает в r значение simde_int8x8_to_private(val.val[i])
48       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101026"></a>

## simde_vst2_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 59 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_lane_s16(int16_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_int16x4x2_t val,const int lane)
```

Границы Ctags · строки 59–70

```
61 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
62   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst2_lane_s16, HEDLEY_UNREACHABLE(), lane, ptr, val)
63   Ветка препроцессора — #else
64     Объявляет — simde_int16x4_private r;
65     Цикл — for (size_t i = 0 ; i < 2 ; i++)
66       Записывает в r значение simde_int16x4_to_private(val.val[i])
67       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101027"></a>

## simde_vst2_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 78 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_lane_s32(int32_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_int32x2x2_t val,const int lane)
```

Границы Ctags · строки 78–89

```
80 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
81   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst2_lane_s32, HEDLEY_UNREACHABLE(), lane, ptr, val)
82   Ветка препроцессора — #else
83     Объявляет — simde_int32x2_private r;
84     Цикл — for (size_t i = 0 ; i < 2 ; i++)
85       Записывает в r значение simde_int32x2_to_private(val.val[i])
86       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101028"></a>

## simde_vst2_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_lane_s64(int64_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_int64x1x2_t val,const int lane)
```

Границы Ctags с фрагментами · строки 97–109

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
100   Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, lane)
100   Операция — ;
101   Вызывает vst2_lane_s64(ptr, val, 0)
102   Ветка препроцессора — #else
103     Объявляет — simde_int64x1_private r;
104     Цикл — for (size_t i = 0 ; i < 2 ; i++)
105       Записывает в r значение simde_int64x1_to_private(val.val[i])
106       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101029"></a>

## simde_vst2_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 117 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_lane_u8(uint8_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_uint8x8x2_t val,const int lane)
```

Границы Ctags · строки 117–128

```
119 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
120   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst2_lane_u8, HEDLEY_UNREACHABLE(), lane, ptr, val)
121   Ветка препроцессора — #else
122     Объявляет — simde_uint8x8_private r;
123     Цикл — for (size_t i = 0 ; i < 2 ; i++)
124       Записывает в r значение simde_uint8x8_to_private(val.val[i])
125       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101030"></a>

## simde_vst2_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_lane_u16(uint16_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_uint16x4x2_t val,const int lane)
```

Границы Ctags · строки 136–147

```
138 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
139   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst2_lane_u16, HEDLEY_UNREACHABLE(), lane, ptr, val)
140   Ветка препроцессора — #else
141     Объявляет — simde_uint16x4_private r;
142     Цикл — for (size_t i = 0 ; i < 2 ; i++)
143       Записывает в r значение simde_uint16x4_to_private(val.val[i])
144       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101031"></a>

## simde_vst2_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 155 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_lane_u32(uint32_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_uint32x2x2_t val,const int lane)
```

Границы Ctags · строки 155–166

```
157 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
158   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst2_lane_u32, HEDLEY_UNREACHABLE(), lane, ptr, val)
159   Ветка препроцессора — #else
160     Объявляет — simde_uint32x2_private r;
161     Цикл — for (size_t i = 0 ; i < 2 ; i ++)
162       Записывает в r значение simde_uint32x2_to_private(val.val[i])
163       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101032"></a>

## simde_vst2_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_lane_u64(uint64_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_uint64x1x2_t val,const int lane)
```

Границы Ctags с фрагментами · строки 174–186

```
176 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
177   Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, lane)
177   Операция — ;
178   Вызывает vst2_lane_u64(ptr, val, 0)
179   Ветка препроцессора — #else
180     Объявляет — simde_uint64x1_private r;
181     Цикл — for (size_t i = 0 ; i < 2 ; i++)
182       Записывает в r значение simde_uint64x1_to_private(val.val[i])
183       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101033"></a>

## simde_vst2_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 194 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_lane_f32(simde_float32_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_float32x2x2_t val,const int lane)
```

Границы Ctags · строки 194–205

```
196 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
197   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst2_lane_f32, HEDLEY_UNREACHABLE(), lane, ptr, val)
198   Ветка препроцессора — #else
199     Объявляет — simde_float32x2_private r;
200     Цикл — for (size_t i = 0 ; i < 2 ; i ++)
201       Записывает в r значение simde_float32x2_to_private(val.val[i])
202       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101034"></a>

## simde_vst2_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 213 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2_lane_f64(simde_float64_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_float64x1x2_t val,const int lane)
```

Границы Ctags с фрагментами · строки 213–225

```
215 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
216   Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, lane)
216   Операция — ;
217   Вызывает vst2_lane_f64(ptr, val, 0)
218   Ветка препроцессора — #else
219     Объявляет — simde_float64x1_private r;
220     Цикл — for (size_t i = 0 ; i < 2 ; i++)
221       Записывает в r значение simde_float64x1_to_private(val.val[i])
222       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101035"></a>

## simde_vst2q_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 233 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_lane_s8(int8_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_int8x16x2_t val,const int lane)
```

Границы Ctags · строки 233–244

```
235 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
236   Вызывает SIMDE_CONSTIFY_16_NO_RESULT_(vst2q_lane_s8, HEDLEY_UNREACHABLE(), lane, ptr, val)
237   Ветка препроцессора — #else
238     Объявляет — simde_int8x16_private r;
239     Цикл — for (size_t i = 0 ; i < 2 ; i++)
240       Записывает в r значение simde_int8x16_to_private(val.val[i])
241       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101036"></a>

## simde_vst2q_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_lane_s16(int16_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_int16x8x2_t val,const int lane)
```

Границы Ctags · строки 252–263

```
254 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
255   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst2q_lane_s16, HEDLEY_UNREACHABLE(), lane, ptr, val)
256   Ветка препроцессора — #else
257     Объявляет — simde_int16x8_private r;
258     Цикл — for (size_t i = 0 ; i < 2 ; i++)
259       Записывает в r значение simde_int16x8_to_private(val.val[i])
260       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101037"></a>

## simde_vst2q_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 271 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_lane_s32(int32_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_int32x4x2_t val,const int lane)
```

Границы Ctags · строки 271–282

```
273 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
274   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst2q_lane_s32, HEDLEY_UNREACHABLE(), lane, ptr, val)
275   Ветка препроцессора — #else
276     Объявляет — simde_int32x4_private r;
277     Цикл — for (size_t i = 0 ; i < 2 ; i++)
278       Записывает в r значение simde_int32x4_to_private(val.val[i])
279       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101038"></a>

## simde_vst2q_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 290 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_lane_s64(int64_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_int64x2x2_t val,const int lane)
```

Границы Ctags · строки 290–301

```
292 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
293   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst2q_lane_s64, HEDLEY_UNREACHABLE(), lane, ptr, val)
294   Ветка препроцессора — #else
295     Объявляет — simde_int64x2_private r;
296     Цикл — for (size_t i = 0 ; i < 2 ; i++)
297       Записывает в r значение simde_int64x2_to_private(val.val[i])
298       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101039"></a>

## simde_vst2q_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 309 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_lane_u8(uint8_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_uint8x16x2_t val,const int lane)
```

Границы Ctags · строки 309–320

```
311 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
312   Вызывает SIMDE_CONSTIFY_16_NO_RESULT_(vst2q_lane_u8, HEDLEY_UNREACHABLE(), lane, ptr, val)
313   Ветка препроцессора — #else
314     Объявляет — simde_uint8x16_private r;
315     Цикл — for (size_t i = 0 ; i < 2 ; i++)
316       Записывает в r значение simde_uint8x16_to_private(val.val[i])
317       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101040"></a>

## simde_vst2q_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 328 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_lane_u16(uint16_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_uint16x8x2_t val,const int lane)
```

Границы Ctags · строки 328–339

```
330 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
331   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst2q_lane_u16, HEDLEY_UNREACHABLE(), lane, ptr, val)
332   Ветка препроцессора — #else
333     Объявляет — simde_uint16x8_private r;
334     Цикл — for (size_t i = 0 ; i < 2 ; i++)
335       Записывает в r значение simde_uint16x8_to_private(val.val[i])
336       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101041"></a>

## simde_vst2q_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 347 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_lane_u32(uint32_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_uint32x4x2_t val,const int lane)
```

Границы Ctags · строки 347–358

```
349 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
350   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst2q_lane_u32, HEDLEY_UNREACHABLE(), lane, ptr, val)
351   Ветка препроцессора — #else
352     Объявляет — simde_uint32x4_private r;
353     Цикл — for (size_t i = 0 ; i < 2 ; i++)
354       Записывает в r значение simde_uint32x4_to_private(val.val[i])
355       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101042"></a>

## simde_vst2q_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 366 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_lane_u64(uint64_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_uint64x2x2_t val,const int lane)
```

Границы Ctags · строки 366–377

```
368 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
369   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst2q_lane_u64, HEDLEY_UNREACHABLE(), lane, ptr, val)
370   Ветка препроцессора — #else
371     Объявляет — simde_uint64x2_private r;
372     Цикл — for (size_t i = 0 ; i < 2 ; i++)
373       Записывает в r значение simde_uint64x2_to_private(val.val[i])
374       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101043"></a>

## simde_vst2q_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 385 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_lane_f32(simde_float32_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_float32x4x2_t val,const int lane)
```

Границы Ctags · строки 385–396

```
387 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
388   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst2q_lane_f32, HEDLEY_UNREACHABLE(), lane, ptr, val)
389   Ветка препроцессора — #else
390     Объявляет — simde_float32x4_private r;
391     Цикл — for (size_t i = 0 ; i < 2 ; i++)
392       Записывает в r значение simde_float32x4_to_private(val.val[i])
393       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101044"></a>

## simde_vst2q_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/st2_lane.h, строка 404 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst2q_lane_f64(simde_float64_t ptr[HEDLEY_ARRAY_PARAM (2)],simde_float64x2x2_t val,const int lane)
```

Границы Ctags · строки 404–415

```
406 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
407   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst2q_lane_f64, HEDLEY_UNREACHABLE(), lane, ptr, val)
408   Ветка препроцессора — #else
409     Объявляет — simde_float64x2_private r;
410     Цикл — for (size_t i = 0 ; i < 2 ; i++)
411       Записывает в r значение simde_float64x2_to_private(val.val[i])
412       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101045"></a>

## simde_vst3_f32

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 42 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_f32(simde_float32_t ptr[HEDLEY_ARRAY_PARAM (6)],simde_float32x2x3_t val)
```

AST с фрагментами · строки 42–64

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44   Вызывает vst3_f32(ptr, val)
45   Ветка препроцессора — #else
46     Объявляет — simde_float32x2_private a[3] = { simde_float32x2_to_private(val.val[0]), simde_float32x2_to_private(val.val[1]), simde_float32x2_to_private(val.val[2]) };
49     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
50       Обновляет __typeof__(a[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(32, 8, a[0].values, a[1].values, 0, 2)
51       Обновляет __typeof__(a[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(32, 8, a[2].values, a[0].values, 0, 3)
52       Обновляет __typeof__(a[0].values) операцией r3 = с SIMDE_SHUFFLE_VECTOR_(32, 8, a[1].values, a[2].values, 1, 3)
53       Вызывает simde_memcpy(ptr, &r1, sizeof(r1))
54       Вызывает simde_memcpy(&ptr[2], &r2, sizeof(r2))
55       Вызывает simde_memcpy(&ptr[4], &r3, sizeof(r3))
56       Ветка препроцессора — #else
57         Объявляет — simde_float32_t buf[6];
58         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
59           Записывает в buf[i] значение a[i % 3].values[i / 3]
61         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101046"></a>

## simde_vst3_f64

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_f64(simde_float64_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_float64x1x3_t val)
```

AST · строки 72–83

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
74   Вызывает vst3_f64(ptr, val)
75   Ветка препроцессора — #else
76     Объявляет — simde_float64x1_private a_[3] = { simde_float64x1_to_private(val.val[0]), simde_float64x1_to_private(val.val[1]), simde_float64x1_to_private(val.val[2]) };
79     Вызывает simde_memcpy(ptr, &a_[0].values, sizeof(a_[0].values))
80     Вызывает simde_memcpy(&ptr[1], &a_[1].values, sizeof(a_[1].values))
81     Вызывает simde_memcpy(&ptr[2], &a_[2].values, sizeof(a_[2].values))
```

<a id="sym-2101047"></a>

## simde_vst3_s8

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 91 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_s8(int8_t ptr[HEDLEY_ARRAY_PARAM (24)],simde_int8x8x3_t val)
```

AST с фрагментами · строки 91–124

```
92 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
93   Вызывает vst3_s8(ptr, val)
94   Ветка препроцессора — #else
95     Объявляет — simde_int8x8_private a_[3] = { simde_int8x8_to_private(val.val[0]), simde_int8x8_to_private(val.val[1]), simde_int8x8_to_private(val.val[2]) };
98     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && !defined(SIMDE_BUG_GCC_100762)
99       Обновляет __typeof__(a_[0].values) операцией r0 = с SIMDE_SHUFFLE_VECTOR_(8, 8, a_[0].values, a_[1].values, 0, 8, 3, 1, 9, 4, 2, 10)
101       Обновляет __typeof__(a_[0].values) операцией m0 = с SIMDE_SHUFFLE_VECTOR_(8, 8, r0, a_[2].values, 0, 1, 8, 3, 4, 9, 6, 7)
103       Вызывает simde_memcpy(ptr, &m0, sizeof(m0))
105       Обновляет __typeof__(a_[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(8, 8, a_[2].values, a_[1].values, 2, 5, 11, 3, 6, 12, 4, 7)
107       Обновляет __typeof__(a_[0].values) операцией m1 = с SIMDE_SHUFFLE_VECTOR_(8, 8, r1, a_[0].values, 0, 11, 2, 3, 12, 5, 6, 13)
109       Вызывает simde_memcpy(&ptr[8], &m1, sizeof(m1))
111       Обновляет __typeof__(a_[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(8, 8, a_[0].values, a_[2].values, 13, 6, 0, 14, 7, 0, 15, 0)
113       Обновляет __typeof__(a_[0].values) операцией m2 = с SIMDE_SHUFFLE_VECTOR_(8, 8, r2, a_[1].values, 13, 0, 1, 14, 3, 4, 15, 6)
115       Вызывает simde_memcpy(&ptr[16], &m2, sizeof(m2))
116       Ветка препроцессора — #else
117         Объявляет — int8_t buf[24];
118         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
119           Записывает в buf[i] значение a_[i % 3].values[i / 3]
121         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101048"></a>

## simde_vst3_s16

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 132 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_s16(int16_t ptr[HEDLEY_ARRAY_PARAM (12)],simde_int16x4x3_t val)
```

AST с фрагментами · строки 132–165

```
133 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
134   Вызывает vst3_s16(ptr, val)
135   Ветка препроцессора — #else
136     Объявляет — simde_int16x4_private a_[3] = { simde_int16x4_to_private(val.val[0]), simde_int16x4_to_private(val.val[1]), simde_int16x4_to_private(val.val[2]) };
139     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
140       Обновляет __typeof__(a_[0].values) операцией r0 = с SIMDE_SHUFFLE_VECTOR_(16, 8, a_[0].values, a_[1].values, 0, 4, 1, 0)
142       Обновляет __typeof__(a_[0].values) операцией m0 = с SIMDE_SHUFFLE_VECTOR_(16, 8, r0, a_[2].values, 0, 1, 4, 2)
144       Вызывает simde_memcpy(ptr, &m0, sizeof(m0))
146       Обновляет __typeof__(a_[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(16, 8, a_[1].values, a_[2].values, 1, 5, 2, 0)
148       Обновляет __typeof__(a_[0].values) операцией m1 = с SIMDE_SHUFFLE_VECTOR_(16, 8, r1, a_[0].values, 0, 1, 6, 2)
150       Вызывает simde_memcpy(&ptr[4], &m1, sizeof(m1))
152       Обновляет __typeof__(a_[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(16, 8, a_[2].values, a_[0].values, 2, 7, 3, 0)
154       Обновляет __typeof__(a_[0].values) операцией m2 = с SIMDE_SHUFFLE_VECTOR_(16, 8, r2, a_[1].values, 0, 1, 7, 2)
156       Вызывает simde_memcpy(&ptr[8], &m2, sizeof(m2))
157       Ветка препроцессора — #else
158         Объявляет — int16_t buf[12];
159         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
160           Записывает в buf[i] значение a_[i % 3].values[i / 3]
162         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101049"></a>

## simde_vst3_s32

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 173 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_s32(int32_t ptr[HEDLEY_ARRAY_PARAM (6)],simde_int32x2x3_t val)
```

AST с фрагментами · строки 173–195

```
174 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
175   Вызывает vst3_s32(ptr, val)
176   Ветка препроцессора — #else
177     Объявляет — simde_int32x2_private a[3] = { simde_int32x2_to_private(val.val[0]), simde_int32x2_to_private(val.val[1]), simde_int32x2_to_private(val.val[2]) };
180     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && !defined(SIMDE_BUG_GCC_100762)
181       Обновляет __typeof__(a[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(32, 8, a[0].values, a[1].values, 0, 2)
182       Обновляет __typeof__(a[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(32, 8, a[2].values, a[0].values, 0, 3)
183       Обновляет __typeof__(a[0].values) операцией r3 = с SIMDE_SHUFFLE_VECTOR_(32, 8, a[1].values, a[2].values, 1, 3)
184       Вызывает simde_memcpy(ptr, &r1, sizeof(r1))
185       Вызывает simde_memcpy(&ptr[2], &r2, sizeof(r2))
186       Вызывает simde_memcpy(&ptr[4], &r3, sizeof(r3))
187       Ветка препроцессора — #else
188         Объявляет — int32_t buf[6];
189         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
190           Записывает в buf[i] значение a[i % 3].values[i / 3]
192         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101050"></a>

## simde_vst3_s64

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 203 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_s64(int64_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_int64x1x3_t val)
```

AST · строки 203–214

```
204 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
205   Вызывает vst3_s64(ptr, val)
206   Ветка препроцессора — #else
207     Объявляет — simde_int64x1_private a_[3] = { simde_int64x1_to_private(val.val[0]), simde_int64x1_to_private(val.val[1]), simde_int64x1_to_private(val.val[2]) };
210     Вызывает simde_memcpy(ptr, &a_[0].values, sizeof(a_[0].values))
211     Вызывает simde_memcpy(&ptr[1], &a_[1].values, sizeof(a_[1].values))
212     Вызывает simde_memcpy(&ptr[2], &a_[2].values, sizeof(a_[2].values))
```

<a id="sym-2101051"></a>

## simde_vst3_u8

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 222 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_u8(uint8_t ptr[HEDLEY_ARRAY_PARAM (24)],simde_uint8x8x3_t val)
```

AST с фрагментами · строки 222–255

```
223 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
224   Вызывает vst3_u8(ptr, val)
225   Ветка препроцессора — #else
226     Объявляет — simde_uint8x8_private a_[3] = { simde_uint8x8_to_private(val.val[0]), simde_uint8x8_to_private(val.val[1]), simde_uint8x8_to_private(val.val[2]) };
229     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && !defined(SIMDE_BUG_GCC_100762)
230       Обновляет __typeof__(a_[0].values) операцией r0 = с SIMDE_SHUFFLE_VECTOR_(8, 8, a_[0].values, a_[1].values, 0, 8, 3, 1, 9, 4, 2, 10)
232       Обновляет __typeof__(a_[0].values) операцией m0 = с SIMDE_SHUFFLE_VECTOR_(8, 8, r0, a_[2].values, 0, 1, 8, 3, 4, 9, 6, 7)
234       Вызывает simde_memcpy(ptr, &m0, sizeof(m0))
236       Обновляет __typeof__(a_[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(8, 8, a_[2].values, a_[1].values, 2, 5, 11, 3, 6, 12, 4, 7)
238       Обновляет __typeof__(a_[0].values) операцией m1 = с SIMDE_SHUFFLE_VECTOR_(8, 8, r1, a_[0].values, 0, 11, 2, 3, 12, 5, 6, 13)
240       Вызывает simde_memcpy(&ptr[8], &m1, sizeof(m1))
242       Обновляет __typeof__(a_[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(8, 8, a_[0].values, a_[2].values, 13, 6, 0, 14, 7, 0, 15, 0)
244       Обновляет __typeof__(a_[0].values) операцией m2 = с SIMDE_SHUFFLE_VECTOR_(8, 8, r2, a_[1].values, 13, 0, 1, 14, 3, 4, 15, 6)
246       Вызывает simde_memcpy(&ptr[16], &m2, sizeof(m2))
247       Ветка препроцессора — #else
248         Объявляет — uint8_t buf[24];
249         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
250           Записывает в buf[i] значение a_[i % 3].values[i / 3]
252         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101052"></a>

## simde_vst3_u16

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 263 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_u16(uint16_t ptr[HEDLEY_ARRAY_PARAM (12)],simde_uint16x4x3_t val)
```

AST с фрагментами · строки 263–296

```
264 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
265   Вызывает vst3_u16(ptr, val)
266   Ветка препроцессора — #else
267     Объявляет — simde_uint16x4_private a_[3] = { simde_uint16x4_to_private(val.val[0]), simde_uint16x4_to_private(val.val[1]), simde_uint16x4_to_private(val.val[2]) };
270     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
271       Обновляет __typeof__(a_[0].values) операцией r0 = с SIMDE_SHUFFLE_VECTOR_(16, 8, a_[0].values, a_[1].values, 0, 4, 1, 0)
273       Обновляет __typeof__(a_[0].values) операцией m0 = с SIMDE_SHUFFLE_VECTOR_(16, 8, r0, a_[2].values, 0, 1, 4, 2)
275       Вызывает simde_memcpy(ptr, &m0, sizeof(m0))
277       Обновляет __typeof__(a_[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(16, 8, a_[1].values, a_[2].values, 1, 5, 2, 0)
279       Обновляет __typeof__(a_[0].values) операцией m1 = с SIMDE_SHUFFLE_VECTOR_(16, 8, r1, a_[0].values, 0, 1, 6, 2)
281       Вызывает simde_memcpy(&ptr[4], &m1, sizeof(m1))
283       Обновляет __typeof__(a_[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(16, 8, a_[2].values, a_[0].values, 2, 7, 3, 0)
285       Обновляет __typeof__(a_[0].values) операцией m2 = с SIMDE_SHUFFLE_VECTOR_(16, 8, r2, a_[1].values, 0, 1, 7, 2)
287       Вызывает simde_memcpy(&ptr[8], &m2, sizeof(m2))
288       Ветка препроцессора — #else
289         Объявляет — uint16_t buf[12];
290         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
291           Записывает в buf[i] значение a_[i % 3].values[i / 3]
293         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101053"></a>

## simde_vst3_u32

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 304 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_u32(uint32_t ptr[HEDLEY_ARRAY_PARAM (6)],simde_uint32x2x3_t val)
```

AST с фрагментами · строки 304–326

```
305 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
306   Вызывает vst3_u32(ptr, val)
307   Ветка препроцессора — #else
308     Объявляет — simde_uint32x2_private a[3] = { simde_uint32x2_to_private(val.val[0]), simde_uint32x2_to_private(val.val[1]), simde_uint32x2_to_private(val.val[2]) };
311     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && !defined(SIMDE_BUG_GCC_100762)
312       Обновляет __typeof__(a[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(32, 8, a[0].values, a[1].values, 0, 2)
313       Обновляет __typeof__(a[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(32, 8, a[2].values, a[0].values, 0, 3)
314       Обновляет __typeof__(a[0].values) операцией r3 = с SIMDE_SHUFFLE_VECTOR_(32, 8, a[1].values, a[2].values, 1, 3)
315       Вызывает simde_memcpy(ptr, &r1, sizeof(r1))
316       Вызывает simde_memcpy(&ptr[2], &r2, sizeof(r2))
317       Вызывает simde_memcpy(&ptr[4], &r3, sizeof(r3))
318       Ветка препроцессора — #else
319         Объявляет — uint32_t buf[6];
320         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
321           Записывает в buf[i] значение a[i % 3].values[i / 3]
323         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101054"></a>

## simde_vst3_u64

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 334 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_u64(uint64_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_uint64x1x3_t val)
```

AST · строки 334–345

```
335 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
336   Вызывает vst3_u64(ptr, val)
337   Ветка препроцессора — #else
338     Объявляет — simde_uint64x1_private a_[3] = { simde_uint64x1_to_private(val.val[0]), simde_uint64x1_to_private(val.val[1]), simde_uint64x1_to_private(val.val[2]) };
341     Вызывает simde_memcpy(ptr, &a_[0].values, sizeof(a_[0].values))
342     Вызывает simde_memcpy(&ptr[1], &a_[1].values, sizeof(a_[1].values))
343     Вызывает simde_memcpy(&ptr[2], &a_[2].values, sizeof(a_[2].values))
```

<a id="sym-2101055"></a>

## simde_vst3q_f32

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 353 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_f32(simde_float32_t ptr[HEDLEY_ARRAY_PARAM (12)],simde_float32x4x3_t val)
```

AST с фрагментами · строки 353–386

```
354 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
355   Вызывает vst3q_f32(ptr, val)
356   Ветка препроцессора — #else
357     Объявляет — simde_float32x4_private a_[3] = { simde_float32x4_to_private(val.val[0]), simde_float32x4_to_private(val.val[1]), simde_float32x4_to_private(val.val[2]) };
360     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
361       Обновляет __typeof__(a_[0].values) операцией r0 = с SIMDE_SHUFFLE_VECTOR_(32, 16, a_[0].values, a_[1].values, 0, 4, 1, 0)
363       Обновляет __typeof__(a_[0].values) операцией m0 = с SIMDE_SHUFFLE_VECTOR_(32, 16, r0, a_[2].values, 0, 1, 4, 2)
365       Вызывает simde_memcpy(ptr, &m0, sizeof(m0))
367       Обновляет __typeof__(a_[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(32, 16, a_[1].values, a_[2].values, 1, 5, 2, 0)
369       Обновляет __typeof__(a_[0].values) операцией m1 = с SIMDE_SHUFFLE_VECTOR_(32, 16, r1, a_[0].values, 0, 1, 6, 2)
371       Вызывает simde_memcpy(&ptr[4], &m1, sizeof(m1))
373       Обновляет __typeof__(a_[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(32, 16, a_[2].values, a_[0].values, 2, 7, 3, 0)
375       Обновляет __typeof__(a_[0].values) операцией m2 = с SIMDE_SHUFFLE_VECTOR_(32, 16, r2, a_[1].values, 0, 1, 7, 2)
377       Вызывает simde_memcpy(&ptr[8], &m2, sizeof(m2))
378       Ветка препроцессора — #else
379         Объявляет — simde_float32_t buf[12];
380         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
381           Записывает в buf[i] значение a_[i % 3].values[i / 3]
383         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101056"></a>

## simde_vst3q_f64

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 394 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_f64(simde_float64_t ptr[HEDLEY_ARRAY_PARAM (6)],simde_float64x2x3_t val)
```

AST с фрагментами · строки 394–416

```
395 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
396   Вызывает vst3q_f64(ptr, val)
397   Ветка препроцессора — #else
398     Объявляет — simde_float64x2_private a[3] = { simde_float64x2_to_private(val.val[0]), simde_float64x2_to_private(val.val[1]), simde_float64x2_to_private(val.val[2]) };
401     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
402       Обновляет __typeof__(a[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(64, 16, a[0].values, a[1].values, 0, 2)
403       Обновляет __typeof__(a[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(64, 16, a[2].values, a[0].values, 0, 3)
404       Обновляет __typeof__(a[0].values) операцией r3 = с SIMDE_SHUFFLE_VECTOR_(64, 16, a[1].values, a[2].values, 1, 3)
405       Вызывает simde_memcpy(ptr, &r1, sizeof(r1))
406       Вызывает simde_memcpy(&ptr[2], &r2, sizeof(r2))
407       Вызывает simde_memcpy(&ptr[4], &r3, sizeof(r3))
408       Ветка препроцессора — #else
409         Объявляет — simde_float64_t buf[6];
410         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
411           Записывает в buf[i] значение a[i % 3].values[i / 3]
413         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101057"></a>

## simde_vst3q_s8

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 424 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_s8(int8_t ptr[HEDLEY_ARRAY_PARAM (48)],simde_int8x16x3_t val)
```

AST с фрагментами · строки 424–462

```
425 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
426   Вызывает vst3q_s8(ptr, val)
427   Ветка препроцессора — #else
428     Объявляет — simde_int8x16_private a_[3] = { simde_int8x16_to_private(val.val[0]), simde_int8x16_to_private(val.val[1]), simde_int8x16_to_private(val.val[2]) };
431     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
432       Обновляет __typeof__(a_[0].values) операцией r0 = с SIMDE_SHUFFLE_VECTOR_(8, 16, a_[0].values, a_[1].values, 0, 16, 6, 1, 17, 7, 2, 18, 8, 3, 19, 9, 4, 20, 10, 5)
436       Обновляет __typeof__(a_[0].values) операцией m0 = с SIMDE_SHUFFLE_VECTOR_(8, 16, r0, a_[2].values, 0, 1, 16, 3, 4, 17, 6, 7, 18, 9, 10, 19, 12, 13, 20, 15)
438       Вызывает simde_memcpy(ptr, &m0, sizeof(m0))
440       Обновляет __typeof__(a_[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(8, 16, a_[1].values, a_[2].values, 5, 21, 11, 6, 22, 12, 7, 23, 13, 8, 24, 14, 9, 25, 15, 10)
444       Обновляет __typeof__(a_[0].values) операцией m1 = с SIMDE_SHUFFLE_VECTOR_(8, 16, r1, r0, 0, 1, 18, 3, 4, 21, 6, 7, 24, 9, 10, 27, 12, 13, 30, 15)
446       Вызывает simde_memcpy(&ptr[16], &m1, sizeof(m1))
448       Обновляет __typeof__(a_[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(8, 16, a_[2].values, a_[0].values, 10, 27, 0, 11, 28, 0, 12, 29, 0, 13, 30, 0, 14, 31, 0, 15)
451       Обновляет __typeof__(a_[0].values) операцией m2 = с SIMDE_SHUFFLE_VECTOR_(8, 16, r2, r1, 0, 1, 18, 3, 4, 21, 6, 7, 24, 9, 10, 27, 12, 13, 30, 15)
453       Вызывает simde_memcpy(&ptr[32], &m2, sizeof(m2))
454       Ветка препроцессора — #else
455         Объявляет — int8_t buf[48];
456         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
457           Записывает в buf[i] значение a_[i % 3].values[i / 3]
459         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101058"></a>

## simde_vst3q_s16

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 470 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_s16(int16_t ptr[HEDLEY_ARRAY_PARAM (24)],simde_int16x8x3_t val)
```

AST с фрагментами · строки 470–503

```
471 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
472   Вызывает vst3q_s16(ptr, val)
473   Ветка препроцессора — #else
474     Объявляет — simde_int16x8_private a_[3] = { simde_int16x8_to_private(val.val[0]), simde_int16x8_to_private(val.val[1]), simde_int16x8_to_private(val.val[2]) };
477     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
478       Обновляет __typeof__(a_[0].values) операцией r0 = с SIMDE_SHUFFLE_VECTOR_(16, 16, a_[0].values, a_[1].values, 0, 8, 3, 1, 9, 4, 2, 10)
480       Обновляет __typeof__(a_[0].values) операцией m0 = с SIMDE_SHUFFLE_VECTOR_(16, 16, r0, a_[2].values, 0, 1, 8, 3, 4, 9, 6, 7)
482       Вызывает simde_memcpy(ptr, &m0, sizeof(m0))
484       Обновляет __typeof__(a_[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(16, 16, a_[2].values, a_[1].values, 2, 5, 11, 3, 6, 12, 4, 7)
486       Обновляет __typeof__(a_[0].values) операцией m1 = с SIMDE_SHUFFLE_VECTOR_(16, 16, r1, a_[0].values, 0, 11, 2, 3, 12, 5, 6, 13)
488       Вызывает simde_memcpy(&ptr[8], &m1, sizeof(m1))
490       Обновляет __typeof__(a_[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(16, 16, a_[0].values, a_[2].values, 13, 6, 0, 14, 7, 0, 15, 0)
492       Обновляет __typeof__(a_[0].values) операцией m2 = с SIMDE_SHUFFLE_VECTOR_(16, 16, r2, a_[1].values, 13, 0, 1, 14, 3, 4, 15, 6)
494       Вызывает simde_memcpy(&ptr[16], &m2, sizeof(m2))
495       Ветка препроцессора — #else
496         Объявляет — int16_t buf[24];
497         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
498           Записывает в buf[i] значение a_[i % 3].values[i / 3]
500         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101059"></a>

## simde_vst3q_s32

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 511 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_s32(int32_t ptr[HEDLEY_ARRAY_PARAM (12)],simde_int32x4x3_t val)
```

AST с фрагментами · строки 511–544

```
512 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
513   Вызывает vst3q_s32(ptr, val)
514   Ветка препроцессора — #else
515     Объявляет — simde_int32x4_private a_[3] = { simde_int32x4_to_private(val.val[0]), simde_int32x4_to_private(val.val[1]), simde_int32x4_to_private(val.val[2]) };
518     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
519       Обновляет __typeof__(a_[0].values) операцией r0 = с SIMDE_SHUFFLE_VECTOR_(32, 16, a_[0].values, a_[1].values, 0, 4, 1, 0)
521       Обновляет __typeof__(a_[0].values) операцией m0 = с SIMDE_SHUFFLE_VECTOR_(32, 16, r0, a_[2].values, 0, 1, 4, 2)
523       Вызывает simde_memcpy(ptr, &m0, sizeof(m0))
525       Обновляет __typeof__(a_[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(32, 16, a_[1].values, a_[2].values, 1, 5, 2, 0)
527       Обновляет __typeof__(a_[0].values) операцией m1 = с SIMDE_SHUFFLE_VECTOR_(32, 16, r1, a_[0].values, 0, 1, 6, 2)
529       Вызывает simde_memcpy(&ptr[4], &m1, sizeof(m1))
531       Обновляет __typeof__(a_[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(32, 16, a_[2].values, a_[0].values, 2, 7, 3, 0)
533       Обновляет __typeof__(a_[0].values) операцией m2 = с SIMDE_SHUFFLE_VECTOR_(32, 16, r2, a_[1].values, 0, 1, 7, 2)
535       Вызывает simde_memcpy(&ptr[8], &m2, sizeof(m2))
536       Ветка препроцессора — #else
537         Объявляет — int32_t buf[12];
538         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
539           Записывает в buf[i] значение a_[i % 3].values[i / 3]
541         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101060"></a>

## simde_vst3q_s64

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 552 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_s64(int64_t ptr[HEDLEY_ARRAY_PARAM (6)],simde_int64x2x3_t val)
```

AST с фрагментами · строки 552–574

```
553 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
554   Вызывает vst3q_s64(ptr, val)
555   Ветка препроцессора — #else
556     Объявляет — simde_int64x2_private a[3] = { simde_int64x2_to_private(val.val[0]), simde_int64x2_to_private(val.val[1]), simde_int64x2_to_private(val.val[2]) };
559     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
560       Обновляет __typeof__(a[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(64, 16, a[0].values, a[1].values, 0, 2)
561       Обновляет __typeof__(a[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(64, 16, a[2].values, a[0].values, 0, 3)
562       Обновляет __typeof__(a[0].values) операцией r3 = с SIMDE_SHUFFLE_VECTOR_(64, 16, a[1].values, a[2].values, 1, 3)
563       Вызывает simde_memcpy(ptr, &r1, sizeof(r1))
564       Вызывает simde_memcpy(&ptr[2], &r2, sizeof(r2))
565       Вызывает simde_memcpy(&ptr[4], &r3, sizeof(r3))
566       Ветка препроцессора — #else
567         Объявляет — int64_t buf[6];
568         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
569           Записывает в buf[i] значение a[i % 3].values[i / 3]
571         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101061"></a>

## simde_vst3q_u8

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 583 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_u8(uint8_t ptr[HEDLEY_ARRAY_PARAM (48)],simde_uint8x16x3_t val)
```

AST с фрагментами · строки 583–652

```
584 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
585   Вызывает vst3q_u8(ptr, val)
586   Ветка препроцессора — #else
587     Объявляет — simde_uint8x16_private a_[3] = {simde_uint8x16_to_private(val.val[0]), simde_uint8x16_to_private(val.val[1]), simde_uint8x16_to_private(val.val[2])};
590     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
591       Объявляет — v128_t a = a_[0].v128;
592       Объявляет — v128_t b = a_[1].v128;
593       Объявляет — v128_t c = a_[2].v128;
596       Объявляет — v128_t r0 = wasm_i8x16_shuffle(a, b, 0, 16, 6, 1, 17, 7, 2, 18, 8, 3, 19, 9, 4, 20, 10, 5);
599       Объявляет — v128_t m0 = wasm_i8x16_shuffle(r0, c, 0, 1, 16, 3, 4, 17, 6, 7, 18, 9, 10, 19, 12, 13, 20, 15);
601       Вызывает wasm_v128_store(ptr, m0)
605       Объявляет — v128_t r1 = wasm_i8x16_shuffle(b, c, 5, 21, 11, 6, 22, 12, 7, 23, 13, 8, 24, 14, 9, 25, 15, 10);
608       Объявляет — v128_t m1 = wasm_i8x16_shuffle(r1, r0, 0, 1, 18, 3, 4, 21, 6, 7, 24, 9, 10, 27, 12, 13, 30, 15);
610       Вызывает wasm_v128_store(ptr + 16, m1)
614       Объявляет — v128_t r2 = wasm_i8x16_shuffle(c, a, 10, 27, 0, 11, 28, 0, 12, 29, 0, 13, 30, 0, 14, 31, 0, 15);
618       Объявляет — v128_t m2 = wasm_i8x16_shuffle(r2, r1, 0, 1, 18, 3, 4, 21, 6, 7, 24, 9, 10, 27, 12, 13, 30, 15);
620       Вызывает wasm_v128_store(ptr + 32, m2)
621       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
622         Обновляет __typeof__(a_[0].values) операцией r0 = с SIMDE_SHUFFLE_VECTOR_(8, 16, a_[0].values, a_[1].values, 0, 16, 6, 1, 17, 7, 2, 18, 8, 3, 19, 9, 4, 20, 10, 5)
626         Обновляет __typeof__(a_[0].values) операцией m0 = с SIMDE_SHUFFLE_VECTOR_(8, 16, r0, a_[2].values, 0, 1, 16, 3, 4, 17, 6, 7, 18, 9, 10, 19, 12, 13, 20, 15)
628         Вызывает simde_memcpy(ptr, &m0, sizeof(m0))
630         Обновляет __typeof__(a_[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(8, 16, a_[1].values, a_[2].values, 5, 21, 11, 6, 22, 12, 7, 23, 13, 8, 24, 14, 9, 25, 15, 10)
634         Обновляет __typeof__(a_[0].values) операцией m1 = с SIMDE_SHUFFLE_VECTOR_(8, 16, r1, r0, 0, 1, 18, 3, 4, 21, 6, 7, 24, 9, 10, 27, 12, 13, 30, 15)
636         Вызывает simde_memcpy(&ptr[16], &m1, sizeof(m1))
638         Обновляет __typeof__(a_[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(8, 16, a_[2].values, a_[0].values, 10, 27, 0, 11, 28, 0, 12, 29, 0, 13, 30, 0, 14, 31, 0, 15)
641         Обновляет __typeof__(a_[0].values) операцией m2 = с SIMDE_SHUFFLE_VECTOR_(8, 16, r2, r1, 0, 1, 18, 3, 4, 21, 6, 7, 24, 9, 10, 27, 12, 13, 30, 15)
643         Вызывает simde_memcpy(&ptr[32], &m2, sizeof(m2))
644         Ветка препроцессора — #else
645           Объявляет — uint8_t buf[48];
646           Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
647             Записывает в buf[i] значение a_[i % 3].values[i / 3]
649           Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101062"></a>

## simde_vst3q_u16

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 660 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_u16(uint16_t ptr[HEDLEY_ARRAY_PARAM (24)],simde_uint16x8x3_t val)
```

AST с фрагментами · строки 660–694

```
661 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
662   Вызывает vst3q_u16(ptr, val)
663   Ветка препроцессора — #else
664     Объявляет — simde_uint16x8_private a_[3] = { simde_uint16x8_to_private(val.val[0]), simde_uint16x8_to_private(val.val[1]), simde_uint16x8_to_private(val.val[2]) };
668     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
669       Обновляет __typeof__(a_[0].values) операцией r0 = с SIMDE_SHUFFLE_VECTOR_(16, 16, a_[0].values, a_[1].values, 0, 8, 3, 1, 9, 4, 2, 10)
671       Обновляет __typeof__(a_[0].values) операцией m0 = с SIMDE_SHUFFLE_VECTOR_(16, 16, r0, a_[2].values, 0, 1, 8, 3, 4, 9, 6, 7)
673       Вызывает simde_memcpy(ptr, &m0, sizeof(m0))
675       Обновляет __typeof__(a_[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(16, 16, a_[2].values, a_[1].values, 2, 5, 11, 3, 6, 12, 4, 7)
677       Обновляет __typeof__(a_[0].values) операцией m1 = с SIMDE_SHUFFLE_VECTOR_(16, 16, r1, a_[0].values, 0, 11, 2, 3, 12, 5, 6, 13)
679       Вызывает simde_memcpy(&ptr[8], &m1, sizeof(m1))
681       Обновляет __typeof__(a_[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(16, 16, a_[0].values, a_[2].values, 13, 6, 0, 14, 7, 0, 15, 0)
683       Обновляет __typeof__(a_[0].values) операцией m2 = с SIMDE_SHUFFLE_VECTOR_(16, 16, r2, a_[1].values, 13, 0, 1, 14, 3, 4, 15, 6)
685       Вызывает simde_memcpy(&ptr[16], &m2, sizeof(m2))
686       Ветка препроцессора — #else
687         Объявляет — uint16_t buf[24];
688         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
689           Записывает в buf[i] значение a_[i % 3].values[i / 3]
691         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101063"></a>

## simde_vst3q_u32

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 702 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_u32(uint32_t ptr[HEDLEY_ARRAY_PARAM (12)],simde_uint32x4x3_t val)
```

AST с фрагментами · строки 702–736

```
703 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
704   Вызывает vst3q_u32(ptr, val)
705   Ветка препроцессора — #else
706     Объявляет — simde_uint32x4_private a_[3] = { simde_uint32x4_to_private(val.val[0]), simde_uint32x4_to_private(val.val[1]), simde_uint32x4_to_private(val.val[2]) };
710     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
711       Обновляет __typeof__(a_[0].values) операцией r0 = с SIMDE_SHUFFLE_VECTOR_(32, 16, a_[0].values, a_[1].values, 0, 4, 1, 0)
713       Обновляет __typeof__(a_[0].values) операцией m0 = с SIMDE_SHUFFLE_VECTOR_(32, 16, r0, a_[2].values, 0, 1, 4, 2)
715       Вызывает simde_memcpy(ptr, &m0, sizeof(m0))
717       Обновляет __typeof__(a_[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(32, 16, a_[1].values, a_[2].values, 1, 5, 2, 0)
719       Обновляет __typeof__(a_[0].values) операцией m1 = с SIMDE_SHUFFLE_VECTOR_(32, 16, r1, a_[0].values, 0, 1, 6, 2)
721       Вызывает simde_memcpy(&ptr[4], &m1, sizeof(m1))
723       Обновляет __typeof__(a_[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(32, 16, a_[2].values, a_[0].values, 2, 7, 3, 0)
725       Обновляет __typeof__(a_[0].values) операцией m2 = с SIMDE_SHUFFLE_VECTOR_(32, 16, r2, a_[1].values, 0, 1, 7, 2)
727       Вызывает simde_memcpy(&ptr[8], &m2, sizeof(m2))
728       Ветка препроцессора — #else
729         Объявляет — uint32_t buf[12];
730         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
731           Записывает в buf[i] значение a_[i % 3].values[i / 3]
733         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101064"></a>

## simde_vst3q_u64

Source/ThirdParty/simde/include/simde/arm/neon/st3.h, строка 744 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_u64(uint64_t ptr[HEDLEY_ARRAY_PARAM (6)],simde_uint64x2x3_t val)
```

AST с фрагментами · строки 744–766

```
745 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
746   Вызывает vst3q_u64(ptr, val)
747   Ветка препроцессора — #else
748     Объявляет — simde_uint64x2_private a[3] = { simde_uint64x2_to_private(val.val[0]), simde_uint64x2_to_private(val.val[1]), simde_uint64x2_to_private(val.val[2]) };
751     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
752       Обновляет __typeof__(a[0].values) операцией r1 = с SIMDE_SHUFFLE_VECTOR_(64, 16, a[0].values, a[1].values, 0, 2)
753       Обновляет __typeof__(a[0].values) операцией r2 = с SIMDE_SHUFFLE_VECTOR_(64, 16, a[2].values, a[0].values, 0, 3)
754       Обновляет __typeof__(a[0].values) операцией r3 = с SIMDE_SHUFFLE_VECTOR_(64, 16, a[1].values, a[2].values, 1, 3)
755       Вызывает simde_memcpy(ptr, &r1, sizeof(r1))
756       Вызывает simde_memcpy(&ptr[2], &r2, sizeof(r2))
757       Вызывает simde_memcpy(&ptr[4], &r3, sizeof(r3))
758       Ветка препроцессора — #else
759         Объявляет — uint64_t buf[6];
760         Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 3 ; i++)
761           Записывает в buf[i] значение a[i % 3].values[i / 3]
763         Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101065"></a>

## simde_vst3_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 40 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_lane_s8(int8_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_int8x8x3_t val,const int lane)
```

Границы Ctags · строки 40–51

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst3_lane_s8, HEDLEY_UNREACHABLE(), lane, ptr, val)
44   Ветка препроцессора — #else
45     Объявляет — simde_int8x8_private r;
46     Цикл — for (size_t i = 0 ; i < 3 ; i++)
47       Записывает в r значение simde_int8x8_to_private(val.val[i])
48       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101066"></a>

## simde_vst3_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 59 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_lane_s16(int16_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_int16x4x3_t val,const int lane)
```

Границы Ctags · строки 59–70

```
61 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
62   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst3_lane_s16, HEDLEY_UNREACHABLE(), lane, ptr, val)
63   Ветка препроцессора — #else
64     Объявляет — simde_int16x4_private r;
65     Цикл — for (size_t i = 0 ; i < 3 ; i++)
66       Записывает в r значение simde_int16x4_to_private(val.val[i])
67       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101067"></a>

## simde_vst3_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 78 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_lane_s32(int32_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_int32x2x3_t val,const int lane)
```

Границы Ctags · строки 78–89

```
80 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
81   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst3_lane_s32, HEDLEY_UNREACHABLE(), lane, ptr, val)
82   Ветка препроцессора — #else
83     Объявляет — simde_int32x2_private r;
84     Цикл — for (size_t i = 0 ; i < 3 ; i++)
85       Записывает в r значение simde_int32x2_to_private(val.val[i])
86       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101068"></a>

## simde_vst3_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_lane_s64(int64_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_int64x1x3_t val,const int lane)
```

Границы Ctags с фрагментами · строки 97–109

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
100   Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, lane)
100   Операция — ;
101   Вызывает vst3_lane_s64(ptr, val, 0)
102   Ветка препроцессора — #else
103     Объявляет — simde_int64x1_private r;
104     Цикл — for (size_t i = 0 ; i < 3 ; i++)
105       Записывает в r значение simde_int64x1_to_private(val.val[i])
106       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101069"></a>

## simde_vst3_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 117 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_lane_u8(uint8_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_uint8x8x3_t val,const int lane)
```

Границы Ctags · строки 117–128

```
119 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
120   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst3_lane_u8, HEDLEY_UNREACHABLE(), lane, ptr, val)
121   Ветка препроцессора — #else
122     Объявляет — simde_uint8x8_private r;
123     Цикл — for (size_t i = 0 ; i < 3 ; i++)
124       Записывает в r значение simde_uint8x8_to_private(val.val[i])
125       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101070"></a>

## simde_vst3_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_lane_u16(uint16_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_uint16x4x3_t val,const int lane)
```

Границы Ctags · строки 136–147

```
138 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
139   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst3_lane_u16, HEDLEY_UNREACHABLE(), lane, ptr, val)
140   Ветка препроцессора — #else
141     Объявляет — simde_uint16x4_private r;
142     Цикл — for (size_t i = 0 ; i < 3 ; i++)
143       Записывает в r значение simde_uint16x4_to_private(val.val[i])
144       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101071"></a>

## simde_vst3_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 155 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_lane_u32(uint32_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_uint32x2x3_t val,const int lane)
```

Границы Ctags · строки 155–166

```
157 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
158   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst3_lane_u32, HEDLEY_UNREACHABLE(), lane, ptr, val)
159   Ветка препроцессора — #else
160     Объявляет — simde_uint32x2_private r;
161     Цикл — for (size_t i = 0 ; i < 3 ; i++)
162       Записывает в r значение simde_uint32x2_to_private(val.val[i])
163       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101072"></a>

## simde_vst3_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_lane_u64(uint64_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_uint64x1x3_t val,const int lane)
```

Границы Ctags с фрагментами · строки 174–186

```
176 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
177   Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, lane)
177   Операция — ;
178   Вызывает vst3_lane_u64(ptr, val, 0)
179   Ветка препроцессора — #else
180     Объявляет — simde_uint64x1_private r;
181     Цикл — for (size_t i = 0 ; i < 3 ; i++)
182       Записывает в r значение simde_uint64x1_to_private(val.val[i])
183       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101073"></a>

## simde_vst3_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 194 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_lane_f32(simde_float32_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_float32x2x3_t val,const int lane)
```

Границы Ctags · строки 194–205

```
196 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
197   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst3_lane_f32, HEDLEY_UNREACHABLE(), lane, ptr, val)
198   Ветка препроцессора — #else
199     Объявляет — simde_float32x2_private r;
200     Цикл — for (size_t i = 0 ; i < 3 ; i++)
201       Записывает в r значение simde_float32x2_to_private(val.val[i])
202       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101074"></a>

## simde_vst3_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 213 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3_lane_f64(simde_float64_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_float64x1x3_t val,const int lane)
```

Границы Ctags с фрагментами · строки 213–225

```
215 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
216   Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, lane)
216   Операция — ;
217   Вызывает vst3_lane_f64(ptr, val, 0)
218   Ветка препроцессора — #else
219     Объявляет — simde_float64x1_private r;
220     Цикл — for (size_t i = 0 ; i < 3 ; i++)
221       Записывает в r значение simde_float64x1_to_private(val.val[i])
222       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101075"></a>

## simde_vst3q_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 233 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_lane_s8(int8_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_int8x16x3_t val,const int lane)
```

Границы Ctags · строки 233–244

```
235 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
236   Вызывает SIMDE_CONSTIFY_16_NO_RESULT_(vst3q_lane_s8, HEDLEY_UNREACHABLE(), lane, ptr, val)
237   Ветка препроцессора — #else
238     Объявляет — simde_int8x16_private r;
239     Цикл — for (size_t i = 0 ; i < 3 ; i++)
240       Записывает в r значение simde_int8x16_to_private(val.val[i])
241       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101076"></a>

## simde_vst3q_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_lane_s16(int16_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_int16x8x3_t val,const int lane)
```

Границы Ctags · строки 252–263

```
254 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
255   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst3q_lane_s16, HEDLEY_UNREACHABLE(), lane, ptr, val)
256   Ветка препроцессора — #else
257     Объявляет — simde_int16x8_private r;
258     Цикл — for (size_t i = 0 ; i < 3 ; i++)
259       Записывает в r значение simde_int16x8_to_private(val.val[i])
260       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101077"></a>

## simde_vst3q_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 271 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_lane_s32(int32_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_int32x4x3_t val,const int lane)
```

Границы Ctags · строки 271–282

```
273 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
274   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst3q_lane_s32, HEDLEY_UNREACHABLE(), lane, ptr, val)
275   Ветка препроцессора — #else
276     Объявляет — simde_int32x4_private r;
277     Цикл — for (size_t i = 0 ; i < 3 ; i++)
278       Записывает в r значение simde_int32x4_to_private(val.val[i])
279       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101078"></a>

## simde_vst3q_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 290 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_lane_s64(int64_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_int64x2x3_t val,const int lane)
```

Границы Ctags · строки 290–301

```
292 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
293   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst3q_lane_s64, HEDLEY_UNREACHABLE(), lane, ptr, val)
294   Ветка препроцессора — #else
295     Объявляет — simde_int64x2_private r;
296     Цикл — for (size_t i = 0 ; i < 3 ; i++)
297       Записывает в r значение simde_int64x2_to_private(val.val[i])
298       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101079"></a>

## simde_vst3q_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 309 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_lane_u8(uint8_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_uint8x16x3_t val,const int lane)
```

Границы Ctags · строки 309–320

```
311 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
312   Вызывает SIMDE_CONSTIFY_16_NO_RESULT_(vst3q_lane_u8, HEDLEY_UNREACHABLE(), lane, ptr, val)
313   Ветка препроцессора — #else
314     Объявляет — simde_uint8x16_private r;
315     Цикл — for (size_t i = 0 ; i < 3 ; i++)
316       Записывает в r значение simde_uint8x16_to_private(val.val[i])
317       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101080"></a>

## simde_vst3q_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 328 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_lane_u16(uint16_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_uint16x8x3_t val,const int lane)
```

Границы Ctags · строки 328–339

```
330 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
331   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst3q_lane_u16, HEDLEY_UNREACHABLE(), lane, ptr, val)
332   Ветка препроцессора — #else
333     Объявляет — simde_uint16x8_private r;
334     Цикл — for (size_t i = 0 ; i < 3 ; i++)
335       Записывает в r значение simde_uint16x8_to_private(val.val[i])
336       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101081"></a>

## simde_vst3q_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 347 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_lane_u32(uint32_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_uint32x4x3_t val,const int lane)
```

Границы Ctags · строки 347–358

```
349 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
350   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst3q_lane_u32, HEDLEY_UNREACHABLE(), lane, ptr, val)
351   Ветка препроцессора — #else
352     Объявляет — simde_uint32x4_private r;
353     Цикл — for (size_t i = 0 ; i < 3 ; i++)
354       Записывает в r значение simde_uint32x4_to_private(val.val[i])
355       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101082"></a>

## simde_vst3q_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 366 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_lane_u64(uint64_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_uint64x2x3_t val,const int lane)
```

Границы Ctags · строки 366–377

```
368 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
369   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst3q_lane_u64, HEDLEY_UNREACHABLE(), lane, ptr, val)
370   Ветка препроцессора — #else
371     Объявляет — simde_uint64x2_private r;
372     Цикл — for (size_t i = 0 ; i < 3 ; i++)
373       Записывает в r значение simde_uint64x2_to_private(val.val[i])
374       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101083"></a>

## simde_vst3q_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 385 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_lane_f32(simde_float32_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_float32x4x3_t val,const int lane)
```

Границы Ctags · строки 385–396

```
387 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
388   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst3q_lane_f32, HEDLEY_UNREACHABLE(), lane, ptr, val)
389   Ветка препроцессора — #else
390     Объявляет — simde_float32x4_private r;
391     Цикл — for (size_t i = 0 ; i < 3 ; i++)
392       Записывает в r значение simde_float32x4_to_private(val.val[i])
393       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101084"></a>

## simde_vst3q_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/st3_lane.h, строка 404 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst3q_lane_f64(simde_float64_t ptr[HEDLEY_ARRAY_PARAM (3)],simde_float64x2x3_t val,const int lane)
```

AST · строки 404–415

```
406 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
407   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst3q_lane_f64, HEDLEY_UNREACHABLE(), lane, ptr, val)
408   Ветка препроцессора — #else
409     Объявляет — simde_float64x2_private r;
410     Цикл — for (size_t i = 0 ; i < 3 ; i++)
411       Записывает в r значение simde_float64x2_to_private(val.val[i])
412       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101085"></a>

## simde_vst4_f32

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 41 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_f32(simde_float32_t * ptr,simde_float32x2x4_t val)
```

AST · строки 41–53

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Вызывает vst4_f32(ptr, val)
44   Ветка препроцессора — #else
45     Объявляет — simde_float32_t buf[8];
46     Объявляет — simde_float32x2_private a_[4] = { simde_float32x2_to_private(val.val[0]), simde_float32x2_to_private(val.val[1]), simde_float32x2_to_private(val.val[2]), simde_float32x2_to_private(val.val[3]) };
48     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
49       Записывает в buf[i] значение a_[i % 4].values[i / 4]
51     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101086"></a>

## simde_vst4_f64

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 61 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_f64(simde_float64_t * ptr,simde_float64x1x4_t val)
```

AST · строки 61–73

```
62 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
63   Вызывает vst4_f64(ptr, val)
64   Ветка препроцессора — #else
65     Объявляет — simde_float64_t buf[4];
66     Объявляет — simde_float64x1_private a_[4] = { simde_float64x1_to_private(val.val[0]), simde_float64x1_to_private(val.val[1]), simde_float64x1_to_private(val.val[2]), simde_float64x1_to_private(val.val[3]) };
68     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
69       Записывает в buf[i] значение a_[i % 4].values[i / 4]
71     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101087"></a>

## simde_vst4_s8

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_s8(int8_t * ptr,simde_int8x8x4_t val)
```

AST · строки 81–93

```
82 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
83   Вызывает vst4_s8(ptr, val)
84   Ветка препроцессора — #else
85     Объявляет — int8_t buf[32];
86     Объявляет — simde_int8x8_private a_[4] = { simde_int8x8_to_private(val.val[0]), simde_int8x8_to_private(val.val[1]), simde_int8x8_to_private(val.val[2]), simde_int8x8_to_private(val.val[3]) };
88     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
89       Записывает в buf[i] значение a_[i % 4].values[i / 4]
91     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101088"></a>

## simde_vst4_s16

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_s16(int16_t * ptr,simde_int16x4x4_t val)
```

AST · строки 101–113

```
102 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
103   Вызывает vst4_s16(ptr, val)
104   Ветка препроцессора — #else
105     Объявляет — int16_t buf[16];
106     Объявляет — simde_int16x4_private a_[4] = { simde_int16x4_to_private(val.val[0]), simde_int16x4_to_private(val.val[1]), simde_int16x4_to_private(val.val[2]), simde_int16x4_to_private(val.val[3]) };
108     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
109       Записывает в buf[i] значение a_[i % 4].values[i / 4]
111     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101089"></a>

## simde_vst4_s32

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 121 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_s32(int32_t * ptr,simde_int32x2x4_t val)
```

AST · строки 121–133

```
122 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
123   Вызывает vst4_s32(ptr, val)
124   Ветка препроцессора — #else
125     Объявляет — int32_t buf[8];
126     Объявляет — simde_int32x2_private a_[4] = { simde_int32x2_to_private(val.val[0]), simde_int32x2_to_private(val.val[1]), simde_int32x2_to_private(val.val[2]), simde_int32x2_to_private(val.val[3]) };
128     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
129       Записывает в buf[i] значение a_[i % 4].values[i / 4]
131     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101090"></a>

## simde_vst4_s64

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 141 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_s64(int64_t * ptr,simde_int64x1x4_t val)
```

AST · строки 141–153

```
142 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
143   Вызывает vst4_s64(ptr, val)
144   Ветка препроцессора — #else
145     Объявляет — int64_t buf[4];
146     Объявляет — simde_int64x1_private a_[4] = { simde_int64x1_to_private(val.val[0]), simde_int64x1_to_private(val.val[1]), simde_int64x1_to_private(val.val[2]), simde_int64x1_to_private(val.val[3]) };
148     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
149       Записывает в buf[i] значение a_[i % 4].values[i / 4]
151     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101091"></a>

## simde_vst4_u8

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 161 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_u8(uint8_t * ptr,simde_uint8x8x4_t val)
```

AST · строки 161–173

```
162 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
163   Вызывает vst4_u8(ptr, val)
164   Ветка препроцессора — #else
165     Объявляет — uint8_t buf[32];
166     Объявляет — simde_uint8x8_private a_[4] = { simde_uint8x8_to_private(val.val[0]), simde_uint8x8_to_private(val.val[1]), simde_uint8x8_to_private(val.val[2]), simde_uint8x8_to_private(val.val[3]) };
168     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
169       Записывает в buf[i] значение a_[i % 4].values[i / 4]
171     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101092"></a>

## simde_vst4_u16

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 181 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_u16(uint16_t * ptr,simde_uint16x4x4_t val)
```

AST · строки 181–193

```
182 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
183   Вызывает vst4_u16(ptr, val)
184   Ветка препроцессора — #else
185     Объявляет — uint16_t buf[16];
186     Объявляет — simde_uint16x4_private a_[4] = { simde_uint16x4_to_private(val.val[0]), simde_uint16x4_to_private(val.val[1]), simde_uint16x4_to_private(val.val[2]), simde_uint16x4_to_private(val.val[3]) };
188     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
189       Записывает в buf[i] значение a_[i % 4].values[i / 4]
191     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101093"></a>

## simde_vst4_u32

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_u32(uint32_t * ptr,simde_uint32x2x4_t val)
```

AST · строки 201–213

```
202 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
203   Вызывает vst4_u32(ptr, val)
204   Ветка препроцессора — #else
205     Объявляет — uint32_t buf[8];
206     Объявляет — simde_uint32x2_private a_[4] = { simde_uint32x2_to_private(val.val[0]), simde_uint32x2_to_private(val.val[1]), simde_uint32x2_to_private(val.val[2]), simde_uint32x2_to_private(val.val[3]) };
208     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
209       Записывает в buf[i] значение a_[i % 4].values[i / 4]
211     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101094"></a>

## simde_vst4_u64

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 221 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_u64(uint64_t * ptr,simde_uint64x1x4_t val)
```

AST · строки 221–233

```
222 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
223   Вызывает vst4_u64(ptr, val)
224   Ветка препроцессора — #else
225     Объявляет — uint64_t buf[4];
226     Объявляет — simde_uint64x1_private a_[4] = { simde_uint64x1_to_private(val.val[0]), simde_uint64x1_to_private(val.val[1]), simde_uint64x1_to_private(val.val[2]), simde_uint64x1_to_private(val.val[3]) };
228     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
229       Записывает в buf[i] значение a_[i % 4].values[i / 4]
231     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101095"></a>

## simde_vst4q_f32

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 241 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_f32(simde_float32_t * ptr,simde_float32x4x4_t val)
```

AST · строки 241–253

```
242 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
243   Вызывает vst4q_f32(ptr, val)
244   Ветка препроцессора — #else
245     Объявляет — simde_float32_t buf[16];
246     Объявляет — simde_float32x4_private a_[4] = { simde_float32x4_to_private(val.val[0]), simde_float32x4_to_private(val.val[1]), simde_float32x4_to_private(val.val[2]), simde_float32x4_to_private(val.val[3]) };
248     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
249       Записывает в buf[i] значение a_[i % 4].values[i / 4]
251     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101096"></a>

## simde_vst4q_f64

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 261 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_f64(simde_float64_t * ptr,simde_float64x2x4_t val)
```

AST · строки 261–273

```
262 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
263   Вызывает vst4q_f64(ptr, val)
264   Ветка препроцессора — #else
265     Объявляет — simde_float64_t buf[8];
266     Объявляет — simde_float64x2_private a_[4] = { simde_float64x2_to_private(val.val[0]), simde_float64x2_to_private(val.val[1]), simde_float64x2_to_private(val.val[2]), simde_float64x2_to_private(val.val[3]) };
268     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
269       Записывает в buf[i] значение a_[i % 4].values[i / 4]
271     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101097"></a>

## simde_vst4q_s8

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 281 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_s8(int8_t * ptr,simde_int8x16x4_t val)
```

AST · строки 281–293

```
282 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
283   Вызывает vst4q_s8(ptr, val)
284   Ветка препроцессора — #else
285     Объявляет — int8_t buf[64];
286     Объявляет — simde_int8x16_private a_[4] = { simde_int8x16_to_private(val.val[0]), simde_int8x16_to_private(val.val[1]), simde_int8x16_to_private(val.val[2]), simde_int8x16_to_private(val.val[3]) };
288     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
289       Записывает в buf[i] значение a_[i % 4].values[i / 4]
291     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101098"></a>

## simde_vst4q_s16

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 301 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_s16(int16_t * ptr,simde_int16x8x4_t val)
```

AST · строки 301–313

```
302 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
303   Вызывает vst4q_s16(ptr, val)
304   Ветка препроцессора — #else
305     Объявляет — int16_t buf[32];
306     Объявляет — simde_int16x8_private a_[4] = { simde_int16x8_to_private(val.val[0]), simde_int16x8_to_private(val.val[1]), simde_int16x8_to_private(val.val[2]), simde_int16x8_to_private(val.val[3]) };
308     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
309       Записывает в buf[i] значение a_[i % 4].values[i / 4]
311     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101099"></a>

## simde_vst4q_s32

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 321 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_s32(int32_t * ptr,simde_int32x4x4_t val)
```

AST · строки 321–333

```
322 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
323   Вызывает vst4q_s32(ptr, val)
324   Ветка препроцессора — #else
325     Объявляет — int32_t buf[16];
326     Объявляет — simde_int32x4_private a_[4] = { simde_int32x4_to_private(val.val[0]), simde_int32x4_to_private(val.val[1]), simde_int32x4_to_private(val.val[2]), simde_int32x4_to_private(val.val[3]) };
328     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
329       Записывает в buf[i] значение a_[i % 4].values[i / 4]
331     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101100"></a>

## simde_vst4q_s64

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 341 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_s64(int64_t * ptr,simde_int64x2x4_t val)
```

AST · строки 341–353

```
342 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
343   Вызывает vst4q_s64(ptr, val)
344   Ветка препроцессора — #else
345     Объявляет — int64_t buf[8];
346     Объявляет — simde_int64x2_private a_[4] = { simde_int64x2_to_private(val.val[0]), simde_int64x2_to_private(val.val[1]), simde_int64x2_to_private(val.val[2]), simde_int64x2_to_private(val.val[3]) };
348     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
349       Записывает в buf[i] значение a_[i % 4].values[i / 4]
351     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101101"></a>

## simde_vst4q_u8

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 362 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_u8(uint8_t * ptr,simde_uint8x16x4_t val)
```

AST · строки 362–374

```
363 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
364   Вызывает vst4q_u8(ptr, val)
365   Ветка препроцессора — #else
366     Объявляет — uint8_t buf[64];
367     Объявляет — simde_uint8x16_private a_[4] = { simde_uint8x16_to_private(val.val[0]), simde_uint8x16_to_private(val.val[1]), simde_uint8x16_to_private(val.val[2]), simde_uint8x16_to_private(val.val[3]) };
369     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
370       Записывает в buf[i] значение a_[i % 4].values[i / 4]
372     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101102"></a>

## simde_vst4q_u16

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 382 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_u16(uint16_t * ptr,simde_uint16x8x4_t val)
```

AST · строки 382–394

```
383 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
384   Вызывает vst4q_u16(ptr, val)
385   Ветка препроцессора — #else
386     Объявляет — uint16_t buf[32];
387     Объявляет — simde_uint16x8_private a_[4] = { simde_uint16x8_to_private(val.val[0]), simde_uint16x8_to_private(val.val[1]), simde_uint16x8_to_private(val.val[2]), simde_uint16x8_to_private(val.val[3]) };
389     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
390       Записывает в buf[i] значение a_[i % 4].values[i / 4]
392     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101103"></a>

## simde_vst4q_u32

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 402 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_u32(uint32_t * ptr,simde_uint32x4x4_t val)
```

AST · строки 402–414

```
403 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
404   Вызывает vst4q_u32(ptr, val)
405   Ветка препроцессора — #else
406     Объявляет — uint32_t buf[16];
407     Объявляет — simde_uint32x4_private a_[4] = { simde_uint32x4_to_private(val.val[0]), simde_uint32x4_to_private(val.val[1]), simde_uint32x4_to_private(val.val[2]), simde_uint32x4_to_private(val.val[3]) };
409     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
410       Записывает в buf[i] значение a_[i % 4].values[i / 4]
412     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101104"></a>

## simde_vst4q_u64

Source/ThirdParty/simde/include/simde/arm/neon/st4.h, строка 422 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_u64(uint64_t * ptr,simde_uint64x2x4_t val)
```

AST · строки 422–434

```
423 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
424   Вызывает vst4q_u64(ptr, val)
425   Ветка препроцессора — #else
426     Объявляет — uint64_t buf[8];
427     Объявляет — simde_uint64x2_private a_[4] = { simde_uint64x2_to_private(val.val[0]), simde_uint64x2_to_private(val.val[1]), simde_uint64x2_to_private(val.val[2]), simde_uint64x2_to_private(val.val[3]) };
429     Цикл — for (size_t i = 0; i < (sizeof(val.val[0]) / sizeof(*ptr)) * 4 ; i++)
430       Записывает в buf[i] значение a_[i % 4].values[i / 4]
432     Вызывает simde_memcpy(ptr, buf, sizeof(buf))
```

<a id="sym-2101105"></a>

## simde_vst4_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 41 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_BEGIN_DECLS_ SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_lane_s8(int8_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_int8x8x4_t val,const int lane)
```

Границы Ctags · строки 41–52

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst4_lane_s8, HEDLEY_UNREACHABLE(), lane, ptr, val)
45   Ветка препроцессора — #else
46     Объявляет — simde_int8x8_private r;
47     Цикл — for (size_t i = 0 ; i < 4 ; i++)
48       Записывает в r значение simde_int8x8_to_private(val.val[i])
49       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101106"></a>

## simde_vst4_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 60 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_lane_s16(int16_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_int16x4x4_t val,const int lane)
```

Границы Ctags · строки 60–71

```
62 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
63   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst4_lane_s16, HEDLEY_UNREACHABLE(), lane, ptr, val)
64   Ветка препроцессора — #else
65     Объявляет — simde_int16x4_private r;
66     Цикл — for (size_t i = 0 ; i < 4 ; i++)
67       Записывает в r значение simde_int16x4_to_private(val.val[i])
68       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101107"></a>

## simde_vst4_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 79 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_lane_s32(int32_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_int32x2x4_t val,const int lane)
```

Границы Ctags · строки 79–90

```
81 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
82   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst4_lane_s32, HEDLEY_UNREACHABLE(), lane, ptr, val)
83   Ветка препроцессора — #else
84     Объявляет — simde_int32x2_private r;
85     Цикл — for (size_t i = 0 ; i < 4 ; i++)
86       Записывает в r значение simde_int32x2_to_private(val.val[i])
87       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101108"></a>

## simde_vst4_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_lane_s64(int64_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_int64x1x4_t val,const int lane)
```

Границы Ctags · строки 98–110

```
100 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
101   Операция — (void) lane
102   Вызывает vst4_lane_s64(ptr, val, 0)
103   Ветка препроцессора — #else
104     Объявляет — simde_int64x1_private r;
105     Цикл — for (size_t i = 0 ; i < 4 ; i++)
106       Записывает в r значение simde_int64x1_to_private(val.val[i])
107       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101109"></a>

## simde_vst4_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 118 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_lane_u8(uint8_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint8x8x4_t val,const int lane)
```

Границы Ctags · строки 118–129

```
120 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
121   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst4_lane_u8, HEDLEY_UNREACHABLE(), lane, ptr, val)
122   Ветка препроцессора — #else
123     Объявляет — simde_uint8x8_private r;
124     Цикл — for (size_t i = 0 ; i < 4 ; i++)
125       Записывает в r значение simde_uint8x8_to_private(val.val[i])
126       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101110"></a>

## simde_vst4_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_lane_u16(uint16_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint16x4x4_t val,const int lane)
```

Границы Ctags · строки 137–148

```
139 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
140   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst4_lane_u16, HEDLEY_UNREACHABLE(), lane, ptr, val)
141   Ветка препроцессора — #else
142     Объявляет — simde_uint16x4_private r;
143     Цикл — for (size_t i = 0 ; i < 4 ; i++)
144       Записывает в r значение simde_uint16x4_to_private(val.val[i])
145       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101111"></a>

## simde_vst4_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 156 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_lane_u32(uint32_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint32x2x4_t val,const int lane)
```

Границы Ctags · строки 156–167

```
158 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
159   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst4_lane_u32, HEDLEY_UNREACHABLE(), lane, ptr, val)
160   Ветка препроцессора — #else
161     Объявляет — simde_uint32x2_private r;
162     Цикл — for (size_t i = 0 ; i < 4 ; i++)
163       Записывает в r значение simde_uint32x2_to_private(val.val[i])
164       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101112"></a>

## simde_vst4_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_lane_u64(uint64_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint64x1x4_t val,const int lane)
```

Границы Ctags · строки 175–187

```
177 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
178   Операция — (void) lane
179   Вызывает vst4_lane_u64(ptr, val, 0)
180   Ветка препроцессора — #else
181     Объявляет — simde_uint64x1_private r;
182     Цикл — for (size_t i = 0 ; i < 4 ; i++)
183       Записывает в r значение simde_uint64x1_to_private(val.val[i])
184       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101113"></a>

## simde_vst4_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_lane_f32(simde_float32_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_float32x2x4_t val,const int lane)
```

Границы Ctags · строки 195–206

```
197 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
198   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst4_lane_f32, HEDLEY_UNREACHABLE(), lane, ptr, val)
199   Ветка препроцессора — #else
200     Объявляет — simde_float32x2_private r;
201     Цикл — for (size_t i = 0 ; i < 4 ; i++)
202       Записывает в r значение simde_float32x2_to_private(val.val[i])
203       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101114"></a>

## simde_vst4_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 214 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4_lane_f64(simde_float64_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_float64x1x4_t val,const int lane)
```

Границы Ctags · строки 214–226

```
216 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
217   Операция — (void) lane
218   Вызывает vst4_lane_f64(ptr, val, 0)
219   Ветка препроцессора — #else
220     Объявляет — simde_float64x1_private r;
221     Цикл — for (size_t i = 0 ; i < 4 ; i++)
222       Записывает в r значение simde_float64x1_to_private(val.val[i])
223       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101115"></a>

## simde_vst4q_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 234 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_lane_s8(int8_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_int8x16x4_t val,const int lane)
```

Границы Ctags · строки 234–245

```
236 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
237   Вызывает SIMDE_CONSTIFY_16_NO_RESULT_(vst4q_lane_s8, HEDLEY_UNREACHABLE(), lane, ptr, val)
238   Ветка препроцессора — #else
239     Объявляет — simde_int8x16_private r;
240     Цикл — for (size_t i = 0 ; i < 4 ; i++)
241       Записывает в r значение simde_int8x16_to_private(val.val[i])
242       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101116"></a>

## simde_vst4q_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 253 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_lane_s16(int16_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_int16x8x4_t val,const int lane)
```

Границы Ctags · строки 253–264

```
255 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
256   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst4q_lane_s16, HEDLEY_UNREACHABLE(), lane, ptr, val)
257   Ветка препроцессора — #else
258     Объявляет — simde_int16x8_private r;
259     Цикл — for (size_t i = 0 ; i < 4 ; i++)
260       Записывает в r значение simde_int16x8_to_private(val.val[i])
261       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101117"></a>

## simde_vst4q_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 272 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_lane_s32(int32_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_int32x4x4_t val,const int lane)
```

Границы Ctags · строки 272–283

```
274 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
275   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst4q_lane_s32, HEDLEY_UNREACHABLE(), lane, ptr, val)
276   Ветка препроцессора — #else
277     Объявляет — simde_int32x4_private r;
278     Цикл — for (size_t i = 0 ; i < 4 ; i++)
279       Записывает в r значение simde_int32x4_to_private(val.val[i])
280       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101118"></a>

## simde_vst4q_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 291 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_lane_s64(int64_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_int64x2x4_t val,const int lane)
```

Границы Ctags · строки 291–302

```
293 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
294   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst4q_lane_s64, HEDLEY_UNREACHABLE(), lane, ptr, val)
295   Ветка препроцессора — #else
296     Объявляет — simde_int64x2_private r;
297     Цикл — for (size_t i = 0 ; i < 4 ; i++)
298       Записывает в r значение simde_int64x2_to_private(val.val[i])
299       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101119"></a>

## simde_vst4q_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 310 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_lane_u8(uint8_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint8x16x4_t val,const int lane)
```

Границы Ctags · строки 310–321

```
312 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
313   Вызывает SIMDE_CONSTIFY_16_NO_RESULT_(vst4q_lane_u8, HEDLEY_UNREACHABLE(), lane, ptr, val)
314   Ветка препроцессора — #else
315     Объявляет — simde_uint8x16_private r;
316     Цикл — for (size_t i = 0 ; i < 4 ; i++)
317       Записывает в r значение simde_uint8x16_to_private(val.val[i])
318       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101120"></a>

## simde_vst4q_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 329 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_lane_u16(uint16_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint16x8x4_t val,const int lane)
```

Границы Ctags · строки 329–340

```
331 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
332   Вызывает SIMDE_CONSTIFY_8_NO_RESULT_(vst4q_lane_u16, HEDLEY_UNREACHABLE(), lane, ptr, val)
333   Ветка препроцессора — #else
334     Объявляет — simde_uint16x8_private r;
335     Цикл — for (size_t i = 0 ; i < 4 ; i++)
336       Записывает в r значение simde_uint16x8_to_private(val.val[i])
337       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101121"></a>

## simde_vst4q_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 348 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_lane_u32(uint32_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint32x4x4_t val,const int lane)
```

Границы Ctags · строки 348–359

```
350 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
351   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst4q_lane_u32, HEDLEY_UNREACHABLE(), lane, ptr, val)
352   Ветка препроцессора — #else
353     Объявляет — simde_uint32x4_private r;
354     Цикл — for (size_t i = 0 ; i < 4 ; i++)
355       Записывает в r значение simde_uint32x4_to_private(val.val[i])
356       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101122"></a>

## simde_vst4q_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 367 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_lane_u64(uint64_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint64x2x4_t val,const int lane)
```

Границы Ctags · строки 367–378

```
369 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
370   Вызывает SIMDE_CONSTIFY_2_NO_RESULT_(vst4q_lane_u64, HEDLEY_UNREACHABLE(), lane, ptr, val)
371   Ветка препроцессора — #else
372     Объявляет — simde_uint64x2_private r;
373     Цикл — for (size_t i = 0 ; i < 4 ; i++)
374       Записывает в r значение simde_uint64x2_to_private(val.val[i])
375       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101123"></a>

## simde_vst4q_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 386 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_lane_f32(simde_float32_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_float32x4x4_t val,const int lane)
```

Границы Ctags · строки 386–397

```
388 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
389   Вызывает SIMDE_CONSTIFY_4_NO_RESULT_(vst4q_lane_f32, HEDLEY_UNREACHABLE(), lane, ptr, val)
390   Ветка препроцессора — #else
391     Объявляет — simde_float32x4_private r;
392     Цикл — for (size_t i = 0 ; i < 4 ; i++)
393       Записывает в r значение simde_float32x4_to_private(val.val[i])
394       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101124"></a>

## simde_vst4q_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/st4_lane.h, строка 405 · function

```
SIMDE_FUNCTION_ATTRIBUTES void simde_vst4q_lane_f64(simde_float64_t ptr[HEDLEY_ARRAY_PARAM (4)],simde_float64x2x4_t val,const int lane)
```

Границы Ctags · строки 405–417

```
407 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
408   Операция — (void) lane
409   Вызывает vst4q_lane_f64(ptr, val, 0)
410   Ветка препроцессора — #else
411     Объявляет — simde_float64x2_private r;
412     Цикл — for (size_t i = 0 ; i < 4 ; i++)
413       Записывает в r значение simde_float64x2_to_private(val.val[i])
414       Записывает в ptr[i] значение r.values[lane]
```

<a id="sym-2101125"></a>

## simde_vsubd_s64

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 38 · function

```
simde_vsubd_s64(int64_t a,int64_t b)
```

AST · строки 38–44

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
40   Возвращает vsubd_s64(a, b)
41   Ветка препроцессора — #else
42     Возвращает a - b
```

<a id="sym-2101126"></a>

## simde_vsubd_u64

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 52 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vsubd_u64(uint64_t a,uint64_t b)
```

AST · строки 52–58

```
53 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
54   Возвращает vsubd_u64(a, b)
55   Ветка препроцессора — #else
56     Возвращает a - b
```

<a id="sym-2101127"></a>

## simde_vsub_f32

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 66 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vsub_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 66–86

```
67 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
68   Возвращает vsub_f32(a, b)
69   Ветка препроцессора — #else
70     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
75     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
76       Записывает в r_.values значение a_.values - b_.values
77       Ветка препроцессора — #else
78         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
79         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
79         Фрагмент с неоднозначным синтаксисом — i++)
80         Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
84     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2101128"></a>

## simde_vsub_f64

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 94 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vsub_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 94–114

```
95 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
96   Возвращает vsub_f64(a, b)
97   Ветка препроцессора — #else
98     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
103     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
104       Записывает в r_.values значение a_.values - b_.values
105       Ветка препроцессора — #else
106         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
107         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
107         Фрагмент с неоднозначным синтаксисом — i++)
108         Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
112     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2101129"></a>

## simde_vsub_s8

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 122 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vsub_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 122–144

```
123 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
124   Возвращает vsub_s8(a, b)
125   Ветка препроцессора — #else
126     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
131     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
132       Записывает в r_.m64 значение _mm_sub_pi8(a_.m64, b_.m64)
133       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
134         Записывает в r_.values значение a_.values - b_.values
135         Ветка препроцессора — #else
136           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
137           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
137           Фрагмент с неоднозначным синтаксисом — i++)
138           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
142     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2101130"></a>

## simde_vsub_s16

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 152 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vsub_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 152–174

```
153 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
154   Возвращает vsub_s16(a, b)
155   Ветка препроцессора — #else
156     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
161     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
162       Записывает в r_.m64 значение _mm_sub_pi16(a_.m64, b_.m64)
163       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
164         Записывает в r_.values значение a_.values - b_.values
165         Ветка препроцессора — #else
166           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
167           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
167           Фрагмент с неоднозначным синтаксисом — i++)
168           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
172     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2101131"></a>

## simde_vsub_s32

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vsub_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 182–204

```
183 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
184   Возвращает vsub_s32(a, b)
185   Ветка препроцессора — #else
186     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
191     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
192       Записывает в r_.m64 значение _mm_sub_pi32(a_.m64, b_.m64)
193       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
194         Записывает в r_.values значение a_.values - b_.values
195         Ветка препроцессора — #else
196           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
197           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
197           Фрагмент с неоднозначным синтаксисом — i++)
198           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
202     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2101132"></a>

## simde_vsub_s64

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 212 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vsub_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 212–232

```
213 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
214   Возвращает vsub_s64(a, b)
215   Ветка препроцессора — #else
216     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
221     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
222       Записывает в r_.values значение a_.values - b_.values
223       Ветка препроцессора — #else
224         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
225         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
225         Фрагмент с неоднозначным синтаксисом — i++)
226         Записывает в r_.values[i] значение simde_vsubd_s64(a_.values[i], b_.values[i])
230     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2101133"></a>

## simde_vsub_u8

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 240 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vsub_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 240–262

```
241 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
242   Возвращает vsub_u8(a, b)
243   Ветка препроцессора — #else
244     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
249     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
250       Записывает в r_.m64 значение _mm_sub_pi8(a_.m64, b_.m64)
251       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
252         Записывает в r_.values значение a_.values - b_.values
253         Ветка препроцессора — #else
254           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
255           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
255           Фрагмент с неоднозначным синтаксисом — i++)
256           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
260     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101134"></a>

## simde_vsub_u16

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 270 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vsub_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 270–292

```
271 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
272   Возвращает vsub_u16(a, b)
273   Ветка препроцессора — #else
274     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
279     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
280       Записывает в r_.m64 значение _mm_sub_pi16(a_.m64, b_.m64)
281       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
282         Записывает в r_.values значение a_.values - b_.values
283         Ветка препроцессора — #else
284           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
285           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
285           Фрагмент с неоднозначным синтаксисом — i++)
286           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
290     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2101135"></a>

## simde_vsub_u32

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 300 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vsub_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 300–322

```
301 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
302   Возвращает vsub_u32(a, b)
303   Ветка препроцессора — #else
304     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
309     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
310       Записывает в r_.m64 значение _mm_sub_pi32(a_.m64, b_.m64)
311       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
312         Записывает в r_.values значение a_.values - b_.values
313         Ветка препроцессора — #else
314           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
315           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
315           Фрагмент с неоднозначным синтаксисом — i++)
316           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
320     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2101136"></a>

## simde_vsub_u64

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 330 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vsub_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 330–350

```
331 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
332   Возвращает vsub_u64(a, b)
333   Ветка препроцессора — #else
334     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
339     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
340       Записывает в r_.values значение a_.values - b_.values
341       Ветка препроцессора — #else
342         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
343         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
343         Фрагмент с неоднозначным синтаксисом — i++)
344         Записывает в r_.values[i] значение simde_vsubd_u64(a_.values[i], b_.values[i])
348     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2101137"></a>

## simde_vsubq_f32

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 358 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vsubq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 358–388

```
359 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
360   Возвращает vsubq_f32(a, b)
361   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
362     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(float)
362     Операция — a_ , b_, r_
363     Записывает в a_ значение a
364     Записывает в b_ значение b
365     Записывает в r_ значение vec_sub(a_, b_)
366     Возвращает r_
367     Ветка препроцессора — #else
368       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
373       Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
374         Записывает в r_.m128 значение _mm_sub_ps(a_.m128, b_.m128)
375         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
376           Записывает в r_.v128 значение wasm_f32x4_sub(a_.v128, b_.v128)
377           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
378             Записывает в r_.values значение a_.values - b_.values
379             Ветка препроцессора — #else
380               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
381               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
381               Фрагмент с неоднозначным синтаксисом — i++)
382               Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
386       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2101138"></a>

## simde_vsubq_f64

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 396 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vsubq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 396–422

```
397 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
398   Возвращает vsubq_f64(a, b)
399   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
400     Возвращает vec_sub(a, b)
401     Ветка препроцессора — #else
402       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
407       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
408         Записывает в r_.m128d значение _mm_sub_pd(a_.m128d, b_.m128d)
409         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
410           Записывает в r_.v128 значение wasm_f64x2_sub(a_.v128, b_.v128)
411           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
412             Записывает в r_.values значение a_.values - b_.values
413             Ветка препроцессора — #else
414               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
415               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
415               Фрагмент с неоднозначным синтаксисом — i++)
416               Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
420       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2101139"></a>

## simde_vsubq_s8

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 430 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vsubq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 430–456

```
431 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
432   Возвращает vsubq_s8(a, b)
433   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
434     Возвращает vec_sub(a, b)
435     Ветка препроцессора — #else
436       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
441       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
442         Записывает в r_.m128i значение _mm_sub_epi8(a_.m128i, b_.m128i)
443         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
444           Записывает в r_.v128 значение wasm_i8x16_sub(a_.v128, b_.v128)
445           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
446             Записывает в r_.values значение a_.values - b_.values
447             Ветка препроцессора — #else
448               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
449               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
449               Фрагмент с неоднозначным синтаксисом — i++)
450               Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
454       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2101140"></a>

## simde_vsubq_s16

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 464 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vsubq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 464–490

```
465 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
466   Возвращает vsubq_s16(a, b)
467   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
468     Возвращает vec_sub(a, b)
469     Ветка препроцессора — #else
470       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
475       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
476         Записывает в r_.m128i значение _mm_sub_epi16(a_.m128i, b_.m128i)
477         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
478           Записывает в r_.v128 значение wasm_i16x8_sub(a_.v128, b_.v128)
479           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
480             Записывает в r_.values значение a_.values - b_.values
481             Ветка препроцессора — #else
482               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
483               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
483               Фрагмент с неоднозначным синтаксисом — i++)
484               Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
488       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2101141"></a>

## simde_vsubq_s32

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 498 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vsubq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 498–524

```
499 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
500   Возвращает vsubq_s32(a, b)
501   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
502     Возвращает vec_sub(a, b)
503     Ветка препроцессора — #else
504       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
509       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
510         Записывает в r_.m128i значение _mm_sub_epi32(a_.m128i, b_.m128i)
511         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
512           Записывает в r_.v128 значение wasm_i32x4_sub(a_.v128, b_.v128)
513           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
514             Записывает в r_.values значение a_.values - b_.values
515             Ветка препроцессора — #else
516               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
517               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
517               Фрагмент с неоднозначным синтаксисом — i++)
518               Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
522       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2101142"></a>

## simde_vsubq_s64

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 532 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vsubq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 532–558

```
533 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
534   Возвращает vsubq_s64(a, b)
535   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
536     Возвращает vec_sub(a, b)
537     Ветка препроцессора — #else
538       Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
543       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
544         Записывает в r_.m128i значение _mm_sub_epi64(a_.m128i, b_.m128i)
545         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
546           Записывает в r_.v128 значение wasm_i64x2_sub(a_.v128, b_.v128)
547           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
548             Записывает в r_.values значение a_.values - b_.values
549             Ветка препроцессора — #else
550               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
551               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
551               Фрагмент с неоднозначным синтаксисом — i++)
552               Записывает в r_.values[i] значение simde_vsubd_s64(a_.values[i], b_.values[i])
556       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2101143"></a>

## simde_vsubq_u8

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 566 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vsubq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 566–588

```
567 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
568   Возвращает vsubq_u8(a, b)
569   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
570     Возвращает vec_sub(a, b)
571     Ветка препроцессора — #else
572       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
577       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
578         Записывает в r_.values значение a_.values - b_.values
579         Ветка препроцессора — #else
580           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
581           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
581           Фрагмент с неоднозначным синтаксисом — i++)
582           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
586       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2101144"></a>

## simde_vsubq_u16

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 596 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vsubq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 596–618

```
597 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
598   Возвращает vsubq_u16(a, b)
599   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
600     Возвращает vec_sub(a, b)
601     Ветка препроцессора — #else
602       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
607       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
608         Записывает в r_.values значение a_.values - b_.values
609         Ветка препроцессора — #else
610           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
611           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
611           Фрагмент с неоднозначным синтаксисом — i++)
612           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
616       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2101145"></a>

## simde_vsubq_u32

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 626 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vsubq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 626–648

```
627 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
628   Возвращает vsubq_u32(a, b)
629   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
630     Возвращает vec_sub(a, b)
631     Ветка препроцессора — #else
632       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
637       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
638         Записывает в r_.values значение a_.values - b_.values
639         Ветка препроцессора — #else
640           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
641           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
641           Фрагмент с неоднозначным синтаксисом — i++)
642           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
646       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2101146"></a>

## simde_vsubq_u64

Source/ThirdParty/simde/include/simde/arm/neon/sub.h, строка 656 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vsubq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 656–678

```
657 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
658   Возвращает vsubq_u64(a, b)
659   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
660     Возвращает vec_sub(a, b)
661     Ветка препроцессора — #else
662       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
667       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
668         Записывает в r_.values значение a_.values - b_.values
669         Ветка препроцессора — #else
670           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
671           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
671           Фрагмент с неоднозначным синтаксисом — i++)
672           Записывает в r_.values[i] значение simde_vsubd_u64(a_.values[i], b_.values[i])
676       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101147"></a>

## simde_vsubhn_s16

Source/ThirdParty/simde/include/simde/arm/neon/subhn.h, строка 42 · function

```
simde_vsubhn_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 42–62

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44   Возвращает vsubhn_s16(a, b)
45   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
46     Объявляет — simde_int8x8_private r_;
47     Объявляет — simde_int8x16_private tmp_ = simde_int8x16_to_private( simde_vreinterpretq_s8_s16( simde_vsubq_s16(a, b) ) );
53     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
54       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3, 5, 7, 9, 11, 13, 15)
55       Ветка препроцессора — #else
56         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2, 4, 6, 8, 10, 12, 14)
58     Возвращает simde_int8x8_from_private(r_)
59     Ветка препроцессора — #else
60       Возвращает simde_vmovn_s16(simde_vshrq_n_s16(simde_vsubq_s16(a, b), 8))
```

<a id="sym-2101148"></a>

## simde_vsubhn_s32

Source/ThirdParty/simde/include/simde/arm/neon/subhn.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vsubhn_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 70–90

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
72   Возвращает vsubhn_s32(a, b)
73   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
74     Объявляет — simde_int16x4_private r_;
75     Объявляет — simde_int16x8_private tmp_ = simde_int16x8_to_private( simde_vreinterpretq_s16_s32( simde_vsubq_s32(a, b) ) );
81     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
82       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3, 5, 7)
83       Ветка препроцессора — #else
84         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2, 4, 6)
86     Возвращает simde_int16x4_from_private(r_)
87     Ветка препроцессора — #else
88       Возвращает simde_vmovn_s32(simde_vshrq_n_s32(simde_vsubq_s32(a, b), 16))
```

<a id="sym-2101149"></a>

## simde_vsubhn_s64

Source/ThirdParty/simde/include/simde/arm/neon/subhn.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vsubhn_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST · строки 98–118

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Возвращает vsubhn_s64(a, b)
101   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
102     Объявляет — simde_int32x2_private r_;
103     Объявляет — simde_int32x4_private tmp_ = simde_int32x4_to_private( simde_vreinterpretq_s32_s64( simde_vsubq_s64(a, b) ) );
109     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
110       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3)
111       Ветка препроцессора — #else
112         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2)
114     Возвращает simde_int32x2_from_private(r_)
115     Ветка препроцессора — #else
116       Возвращает simde_vmovn_s64(simde_vshrq_n_s64(simde_vsubq_s64(a, b), 32))
```

<a id="sym-2101150"></a>

## simde_vsubhn_u16

Source/ThirdParty/simde/include/simde/arm/neon/subhn.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vsubhn_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 126–146

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
128   Возвращает vsubhn_u16(a, b)
129   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
130     Объявляет — simde_uint8x8_private r_;
131     Объявляет — simde_uint8x16_private tmp_ = simde_uint8x16_to_private( simde_vreinterpretq_u8_u16( simde_vsubq_u16(a, b) ) );
137     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
138       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3, 5, 7, 9, 11, 13, 15)
139       Ветка препроцессора — #else
140         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2, 4, 6, 8, 10, 12, 14)
142     Возвращает simde_uint8x8_from_private(r_)
143     Ветка препроцессора — #else
144       Возвращает simde_vmovn_u16(simde_vshrq_n_u16(simde_vsubq_u16(a, b), 8))
```

<a id="sym-2101151"></a>

## simde_vsubhn_u32

Source/ThirdParty/simde/include/simde/arm/neon/subhn.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vsubhn_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 154–174

```
155 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
156   Возвращает vsubhn_u32(a, b)
157   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
158     Объявляет — simde_uint16x4_private r_;
159     Объявляет — simde_uint16x8_private tmp_ = simde_uint16x8_to_private( simde_vreinterpretq_u16_u32( simde_vsubq_u32(a, b) ) );
165     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
166       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3, 5, 7)
167       Ветка препроцессора — #else
168         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2, 4, 6)
170     Возвращает simde_uint16x4_from_private(r_)
171     Ветка препроцессора — #else
172       Возвращает simde_vmovn_u32(simde_vshrq_n_u32(simde_vsubq_u32(a, b), 16))
```

<a id="sym-2101152"></a>

## simde_vsubhn_u64

Source/ThirdParty/simde/include/simde/arm/neon/subhn.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vsubhn_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST · строки 182–202

```
183 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
184   Возвращает vsubhn_u64(a, b)
185   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
186     Объявляет — simde_uint32x2_private r_;
187     Объявляет — simde_uint32x4_private tmp_ = simde_uint32x4_to_private( simde_vreinterpretq_u32_u64( simde_vsubq_u64(a, b) ) );
193     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
194       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3)
195       Ветка препроцессора — #else
196         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2)
198     Возвращает simde_uint32x2_from_private(r_)
199     Ветка препроцессора — #else
200       Возвращает simde_vmovn_u64(simde_vshrq_n_u64(simde_vsubq_u64(a, b), 32))
```

<a id="sym-2101153"></a>

## simde_vsubl_s8

Source/ThirdParty/simde/include/simde/arm/neon/subl.h, строка 42 · function

```
simde_vsubl_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 42–48

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44   Возвращает vsubl_s8(a, b)
45   Ветка препроцессора — #else
46     Возвращает simde_vsubq_s16(simde_vmovl_s8(a), simde_vmovl_s8(b))
```

<a id="sym-2101154"></a>

## simde_vsubl_s16

Source/ThirdParty/simde/include/simde/arm/neon/subl.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vsubl_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 56–62

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
58   Возвращает vsubl_s16(a, b)
59   Ветка препроцессора — #else
60     Возвращает simde_vsubq_s32(simde_vmovl_s16(a), simde_vmovl_s16(b))
```

<a id="sym-2101155"></a>

## simde_vsubl_s32

Source/ThirdParty/simde/include/simde/arm/neon/subl.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vsubl_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 70–76

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
72   Возвращает vsubl_s32(a, b)
73   Ветка препроцессора — #else
74     Возвращает simde_vsubq_s64(simde_vmovl_s32(a), simde_vmovl_s32(b))
```

<a id="sym-2101156"></a>

## simde_vsubl_u8

Source/ThirdParty/simde/include/simde/arm/neon/subl.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vsubl_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
86   Возвращает vsubl_u8(a, b)
87   Ветка препроцессора — #else
88     Возвращает simde_vsubq_u16(simde_vmovl_u8(a), simde_vmovl_u8(b))
```

<a id="sym-2101157"></a>

## simde_vsubl_u16

Source/ThirdParty/simde/include/simde/arm/neon/subl.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vsubl_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Возвращает vsubl_u16(a, b)
101   Ветка препроцессора — #else
102     Возвращает simde_vsubq_u32(simde_vmovl_u16(a), simde_vmovl_u16(b))
```

<a id="sym-2101158"></a>

## simde_vsubl_u32

Source/ThirdParty/simde/include/simde/arm/neon/subl.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vsubl_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
114   Возвращает vsubl_u32(a, b)
115   Ветка препроцессора — #else
116     Возвращает simde_vsubq_u64(simde_vmovl_u32(a), simde_vmovl_u32(b))
```

<a id="sym-2101159"></a>

## simde_vsubl_high_s8

Source/ThirdParty/simde/include/simde/arm/neon/subl_high.h, строка 41 · function

```
simde_vsubl_high_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
43   Возвращает vsubl_high_s8(a, b)
44   Ветка препроцессора — #else
45     Возвращает simde_vsubq_s16(simde_vmovl_high_s8(a), simde_vmovl_high_s8(b))
```

<a id="sym-2101160"></a>

## simde_vsubl_high_s16

Source/ThirdParty/simde/include/simde/arm/neon/subl_high.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vsubl_high_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
57   Возвращает vsubl_high_s16(a, b)
58   Ветка препроцессора — #else
59     Возвращает simde_vsubq_s32(simde_vmovl_high_s16(a), simde_vmovl_high_s16(b))
```

<a id="sym-2101161"></a>

## simde_vsubl_high_s32

Source/ThirdParty/simde/include/simde/arm/neon/subl_high.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vsubl_high_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
71   Возвращает vsubl_high_s32(a, b)
72   Ветка препроцессора — #else
73     Возвращает simde_vsubq_s64(simde_vmovl_high_s32(a), simde_vmovl_high_s32(b))
```

<a id="sym-2101162"></a>

## simde_vsubl_high_u8

Source/ThirdParty/simde/include/simde/arm/neon/subl_high.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vsubl_high_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
85   Возвращает vsubl_high_u8(a, b)
86   Ветка препроцессора — #else
87     Возвращает simde_vsubq_u16(simde_vmovl_high_u8(a), simde_vmovl_high_u8(b))
```

<a id="sym-2101163"></a>

## simde_vsubl_high_u16

Source/ThirdParty/simde/include/simde/arm/neon/subl_high.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vsubl_high_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
99   Возвращает vsubl_high_u16(a, b)
100   Ветка препроцессора — #else
101     Возвращает simde_vsubq_u32(simde_vmovl_high_u16(a), simde_vmovl_high_u16(b))
```

<a id="sym-2101164"></a>

## simde_vsubl_high_u32

Source/ThirdParty/simde/include/simde/arm/neon/subl_high.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vsubl_high_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
113   Возвращает vsubl_high_u32(a, b)
114   Ветка препроцессора — #else
115     Возвращает simde_vsubq_u64(simde_vmovl_high_u32(a), simde_vmovl_high_u32(b))
```

<a id="sym-2101165"></a>

## simde_vsubw_s8

Source/ThirdParty/simde/include/simde/arm/neon/subw.h, строка 40 · function

```
simde_vsubw_s8(simde_int16x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 40–62

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
42   Возвращает vsubw_s8(a, b)
43   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
44     Возвращает simde_vsubq_s16(a, simde_vmovl_s8(b))
45     Ветка препроцессора — #else
46       Объявляет — simde_int16x8_private r_;
47       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
48       Объявляет — simde_int8x8_private b_ = simde_int8x8_to_private(b);
50       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
51         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
52         Обновляет r_.values операцией -= с a_.values
53         Ветка препроцессора — #else
54           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
55           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
55           Фрагмент с неоднозначным синтаксисом — i++)
56           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
60       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2101166"></a>

## simde_vsubw_s16

Source/ThirdParty/simde/include/simde/arm/neon/subw.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vsubw_s16(simde_int32x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 70–92

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
72   Возвращает vsubw_s16(a, b)
73   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
74     Возвращает simde_vsubq_s32(a, simde_vmovl_s16(b))
75     Ветка препроцессора — #else
76       Объявляет — simde_int32x4_private r_;
77       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
78       Объявляет — simde_int16x4_private b_ = simde_int16x4_to_private(b);
80       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
81         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
82         Обновляет r_.values операцией -= с a_.values
83         Ветка препроцессора — #else
84           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
85           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
85           Фрагмент с неоднозначным синтаксисом — i++)
86           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
90       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2101167"></a>

## simde_vsubw_s32

Source/ThirdParty/simde/include/simde/arm/neon/subw.h, строка 100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vsubw_s32(simde_int64x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 100–122

```
101 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
102   Возвращает vsubw_s32(a, b)
103   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
104     Возвращает simde_vsubq_s64(a, simde_vmovl_s32(b))
105     Ветка препроцессора — #else
106       Объявляет — simde_int64x2_private r_;
107       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
108       Объявляет — simde_int32x2_private b_ = simde_int32x2_to_private(b);
110       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
111         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
112         Обновляет r_.values операцией -= с a_.values
113         Ветка препроцессора — #else
114           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
115           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
115           Фрагмент с неоднозначным синтаксисом — i++)
116           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
120       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2101168"></a>

## simde_vsubw_u8

Source/ThirdParty/simde/include/simde/arm/neon/subw.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vsubw_u8(simde_uint16x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 130–152

```
131 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
132   Возвращает vsubw_u8(a, b)
133   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
134     Возвращает simde_vsubq_u16(a, simde_vmovl_u8(b))
135     Ветка препроцессора — #else
136       Объявляет — simde_uint16x8_private r_;
137       Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
138       Объявляет — simde_uint8x8_private b_ = simde_uint8x8_to_private(b);
140       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
141         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
142         Обновляет r_.values операцией -= с a_.values
143         Ветка препроцессора — #else
144           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
145           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
145           Фрагмент с неоднозначным синтаксисом — i++)
146           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
150       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2101169"></a>

## simde_vsubw_u16

Source/ThirdParty/simde/include/simde/arm/neon/subw.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vsubw_u16(simde_uint32x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 160–182

```
161 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
162   Возвращает vsubw_u16(a, b)
163   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
164     Возвращает simde_vsubq_u32(a, simde_vmovl_u16(b))
165     Ветка препроцессора — #else
166       Объявляет — simde_uint32x4_private r_;
167       Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
168       Объявляет — simde_uint16x4_private b_ = simde_uint16x4_to_private(b);
170       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
171         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
172         Обновляет r_.values операцией -= с a_.values
173         Ветка препроцессора — #else
174           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
175           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
175           Фрагмент с неоднозначным синтаксисом — i++)
176           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
180       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2101170"></a>

## simde_vsubw_u32

Source/ThirdParty/simde/include/simde/arm/neon/subw.h, строка 190 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vsubw_u32(simde_uint64x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 190–212

```
191 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
192   Возвращает vsubw_u32(a, b)
193   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
194     Возвращает simde_vsubq_u64(a, simde_vmovl_u32(b))
195     Ветка препроцессора — #else
196       Объявляет — simde_uint64x2_private r_;
197       Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
198       Объявляет — simde_uint32x2_private b_ = simde_uint32x2_to_private(b);
200       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
201         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
202         Обновляет r_.values операцией -= с a_.values
203         Ветка препроцессора — #else
204           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
205           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
205           Фрагмент с неоднозначным синтаксисом — i++)
206           Записывает в r_.values[i] значение a_.values[i] - b_.values[i]
210       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101171"></a>

## simde_vsubw_high_s8

Source/ThirdParty/simde/include/simde/arm/neon/subw_high.h, строка 40 · function

```
simde_vsubw_high_s8(simde_int16x8_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 40–62

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
42   Возвращает vsubw_high_s8(a, b)
43   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
44     Возвращает simde_vsubq_s16(a, simde_vmovl_high_s8(b))
45     Ветка препроцессора — #else
46       Объявляет — simde_int16x8_private r_;
47       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
48       Объявляет — simde_int8x16_private b_ = simde_int8x16_to_private(b);
50       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
51         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
52         Обновляет r_.values операцией -= с a_.values
53         Ветка препроцессора — #else
54           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
55           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
55           Фрагмент с неоднозначным синтаксисом — i++)
56           Записывает в r_.values[i] значение a_.values[i] - b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
60       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2101172"></a>

## simde_vsubw_high_s16

Source/ThirdParty/simde/include/simde/arm/neon/subw_high.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vsubw_high_s16(simde_int32x4_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 70–92

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
72   Возвращает vsubw_high_s16(a, b)
73   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
74     Возвращает simde_vsubq_s32(a, simde_vmovl_high_s16(b))
75     Ветка препроцессора — #else
76       Объявляет — simde_int32x4_private r_;
77       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
78       Объявляет — simde_int16x8_private b_ = simde_int16x8_to_private(b);
80       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
81         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
82         Обновляет r_.values операцией -= с a_.values
83         Ветка препроцессора — #else
84           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
85           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
85           Фрагмент с неоднозначным синтаксисом — i++)
86           Записывает в r_.values[i] значение a_.values[i] - b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
90       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2101173"></a>

## simde_vsubw_high_s32

Source/ThirdParty/simde/include/simde/arm/neon/subw_high.h, строка 100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vsubw_high_s32(simde_int64x2_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 100–122

```
101 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
102   Возвращает vsubw_high_s32(a, b)
103   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
104     Возвращает simde_vsubq_s64(a, simde_vmovl_high_s32(b))
105     Ветка препроцессора — #else
106       Объявляет — simde_int64x2_private r_;
107       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
108       Объявляет — simde_int32x4_private b_ = simde_int32x4_to_private(b);
110       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
111         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
112         Обновляет r_.values операцией -= с a_.values
113         Ветка препроцессора — #else
114           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
115           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
115           Фрагмент с неоднозначным синтаксисом — i++)
116           Записывает в r_.values[i] значение a_.values[i] - b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
120       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2101174"></a>

## simde_vsubw_high_u8

Source/ThirdParty/simde/include/simde/arm/neon/subw_high.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vsubw_high_u8(simde_uint16x8_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 130–152

```
131 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
132   Возвращает vsubw_high_u8(a, b)
133   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
134     Возвращает simde_vsubq_u16(a, simde_vmovl_high_u8(b))
135     Ветка препроцессора — #else
136       Объявляет — simde_uint16x8_private r_;
137       Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
138       Объявляет — simde_uint8x16_private b_ = simde_uint8x16_to_private(b);
140       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
141         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
142         Обновляет r_.values операцией -= с a_.values
143         Ветка препроцессора — #else
144           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
145           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
145           Фрагмент с неоднозначным синтаксисом — i++)
146           Записывает в r_.values[i] значение a_.values[i] - b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
150       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2101175"></a>

## simde_vsubw_high_u16

Source/ThirdParty/simde/include/simde/arm/neon/subw_high.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vsubw_high_u16(simde_uint32x4_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 160–182

```
161 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
162   Возвращает vsubw_high_u16(a, b)
163   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
164     Возвращает simde_vsubq_u32(a, simde_vmovl_high_u16(b))
165     Ветка препроцессора — #else
166       Объявляет — simde_uint32x4_private r_;
167       Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
168       Объявляет — simde_uint16x8_private b_ = simde_uint16x8_to_private(b);
170       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
171         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
172         Обновляет r_.values операцией -= с a_.values
173         Ветка препроцессора — #else
174           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
175           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
175           Фрагмент с неоднозначным синтаксисом — i++)
176           Записывает в r_.values[i] значение a_.values[i] - b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
180       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2101176"></a>

## simde_vsubw_high_u32

Source/ThirdParty/simde/include/simde/arm/neon/subw_high.h, строка 190 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vsubw_high_u32(simde_uint64x2_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 190–212

```
191 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
192   Возвращает vsubw_high_u32(a, b)
193   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
194     Возвращает simde_vsubq_u64(a, simde_vmovl_high_u32(b))
195     Ветка препроцессора — #else
196       Объявляет — simde_uint64x2_private r_;
197       Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
198       Объявляет — simde_uint32x4_private b_ = simde_uint32x4_to_private(b);
200       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
201         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
202         Обновляет r_.values операцией -= с a_.values
203         Ветка препроцессора — #else
204           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
205           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
205           Фрагмент с неоднозначным синтаксисом — i++)
206           Записывает в r_.values[i] значение a_.values[i] - b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
210       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101177"></a>

## simde_vtbl1_u8

Source/ThirdParty/simde/include/simde/arm/neon/tbl.h, строка 41 · function

```
simde_vtbl1_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 41–71

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vtbl1_u8(a, b)
44   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
45     Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(simde_vcombine_u8(a, a)), b_ = simde_uint8x16_to_private(simde_vcombine_u8(b, b));
50     Записывает в r_.v128 значение wasm_i8x16_swizzle(a_.v128, b_.v128)
51     Записывает в r_.v128 значение wasm_v128_and(r_.v128, wasm_u8x16_lt(b_.v128, wasm_i8x16_splat(8)))
53     Возвращает simde_vget_low_u8(simde_uint8x16_from_private(r_))
54     Ветка препроцессора — #else
55       Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
60       Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
61         Записывает в r_.m64 значение _mm_shuffle_pi8(a_.m64, _mm_or_si64(b_.m64, _mm_cmpgt_pi8(b_.m64, _mm_set1_pi8(7))))
62         Ветка препроцессора — #else
63           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
64           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
64           Фрагмент с неоднозначным синтаксисом — i++)
65           Записывает в r_.values[i] значение (b_.values[i] < 8) ? a_.values[b_.values[i]] : 0
69       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101178"></a>

## simde_vtbl1_s8

Source/ThirdParty/simde/include/simde/arm/neon/tbl.h, строка 79 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vtbl1_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 79–85

```
80 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
81   Возвращает vtbl1_s8(a, b)
82   Ветка препроцессора — #else
83     Возвращает simde_vreinterpret_s8_u8(simde_vtbl1_u8(simde_vreinterpret_u8_s8(a), simde_vreinterpret_u8_s8(b)))
```

<a id="sym-2101179"></a>

## simde_vtbl2_u8

Source/ThirdParty/simde/include/simde/arm/neon/tbl.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vtbl2_u8(simde_uint8x8x2_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 95–118

```
96 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
97   Возвращает vtbl2_u8(a, b)
98   Ветка препроцессора — #else
99     Объявляет — simde_uint8x8_private r_, a_[2] = { simde_uint8x8_to_private(a.val[0]), simde_uint8x8_to_private(a.val[1]) }, b_ = simde_uint8x8_to_private(b);
104     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
105       Объявляет — __m128i a128 = _mm_set_epi64(a_[1].m64, a_[0].m64);
106       Объявляет — __m128i b128 = _mm_set1_epi64(b_.m64);
107       Объявляет — __m128i r128 = _mm_shuffle_epi8(a128, _mm_or_si128(b128, _mm_cmpgt_epi8(b128, _mm_set1_epi8(15))));
108       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
109       Ветка препроцессора — #else
110         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
111         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
111         Фрагмент с неоднозначным синтаксисом — i++)
112         Записывает в r_.values[i] значение (b_.values[i] < 16) ? a_[b_.values[i] / 8].values[b_.values[i] & 7] : 0
116     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101180"></a>

## simde_vtbl2_s8

Source/ThirdParty/simde/include/simde/arm/neon/tbl.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vtbl2_s8(simde_int8x8x2_t a,simde_int8x8_t b)
```

AST · строки 126–134

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
128   Возвращает vtbl2_s8(a, b)
129   Ветка препроцессора — #else
130     Объявляет — simde_uint8x8x2_t a_;
131     Вызывает simde_memcpy(&a_, &a, sizeof(a_))
132     Возвращает simde_vreinterpret_s8_u8(simde_vtbl2_u8(a_, simde_vreinterpret_u8_s8(b)))
```

<a id="sym-2101181"></a>

## simde_vtbl3_u8

Source/ThirdParty/simde/include/simde/arm/neon/tbl.h, строка 142 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vtbl3_u8(simde_uint8x8x3_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 142–167

```
143 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
144   Возвращает vtbl3_u8(a, b)
145   Ветка препроцессора — #else
146     Объявляет — simde_uint8x8_private r_, a_[3] = { simde_uint8x8_to_private(a.val[0]), simde_uint8x8_to_private(a.val[1]), simde_uint8x8_to_private(a.val[2]) }, b_ = simde_uint8x8_to_private(b);
151     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
152       Объявляет — __m128i b128 = _mm_set1_epi64(b_.m64);
153       Записывает в b128 значение _mm_or_si128(b128, _mm_cmpgt_epi8(b128, _mm_set1_epi8(23)))
154       Объявляет — __m128i r128_01 = _mm_shuffle_epi8(_mm_set_epi64(a_[1].m64, a_[0].m64), b128);
155       Объявляет — __m128i r128_2 = _mm_shuffle_epi8(_mm_set1_epi64(a_[2].m64), b128);
156       Объявляет — __m128i r128 = _mm_blendv_epi8(r128_01, r128_2, _mm_slli_epi32(b128, 3));
157       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
158       Ветка препроцессора — #else
159         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
160         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
160         Фрагмент с неоднозначным синтаксисом — i++)
161         Записывает в r_.values[i] значение (b_.values[i] < 24) ? a_[b_.values[i] / 8].values[b_.values[i] & 7] : 0
165     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101182"></a>

## simde_vtbl3_s8

Source/ThirdParty/simde/include/simde/arm/neon/tbl.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vtbl3_s8(simde_int8x8x3_t a,simde_int8x8_t b)
```

AST · строки 175–183

```
176 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
177   Возвращает vtbl3_s8(a, b)
178   Ветка препроцессора — #else
179     Объявляет — simde_uint8x8x3_t a_;
180     Вызывает simde_memcpy(&a_, &a, sizeof(a_))
181     Возвращает simde_vreinterpret_s8_u8(simde_vtbl3_u8(a_, simde_vreinterpret_u8_s8(b)))
```

<a id="sym-2101183"></a>

## simde_vtbl4_u8

Source/ThirdParty/simde/include/simde/arm/neon/tbl.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vtbl4_u8(simde_uint8x8x4_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 191–216

```
192 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
193   Возвращает vtbl4_u8(a, b)
194   Ветка препроцессора — #else
195     Объявляет — simde_uint8x8_private r_, a_[4] = { simde_uint8x8_to_private(a.val[0]), simde_uint8x8_to_private(a.val[1]), simde_uint8x8_to_private(a.val[2]), simde_uint8x8_to_private(a.val[3]) }, b_ = simde_uint8x8_to_private(b);
200     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
201       Объявляет — __m128i b128 = _mm_set1_epi64(b_.m64);
202       Записывает в b128 значение _mm_or_si128(b128, _mm_cmpgt_epi8(b128, _mm_set1_epi8(31)))
203       Объявляет — __m128i r128_01 = _mm_shuffle_epi8(_mm_set_epi64(a_[1].m64, a_[0].m64), b128);
204       Объявляет — __m128i r128_23 = _mm_shuffle_epi8(_mm_set_epi64(a_[3].m64, a_[2].m64), b128);
205       Объявляет — __m128i r128 = _mm_blendv_epi8(r128_01, r128_23, _mm_slli_epi32(b128, 3));
206       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
207       Ветка препроцессора — #else
208         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
209         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
209         Фрагмент с неоднозначным синтаксисом — i++)
210         Записывает в r_.values[i] значение (b_.values[i] < 32) ? a_[b_.values[i] / 8].values[b_.values[i] & 7] : 0
214     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101184"></a>

## simde_vtbl4_s8

Source/ThirdParty/simde/include/simde/arm/neon/tbl.h, строка 224 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vtbl4_s8(simde_int8x8x4_t a,simde_int8x8_t b)
```

AST · строки 224–232

```
225 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
226   Возвращает vtbl4_s8(a, b)
227   Ветка препроцессора — #else
228     Объявляет — simde_uint8x8x4_t a_;
229     Вызывает simde_memcpy(&a_, &a, sizeof(a_))
230     Возвращает simde_vreinterpret_s8_u8(simde_vtbl4_u8(a_, simde_vreinterpret_u8_s8(b)))
```

<a id="sym-2101185"></a>

## simde_vtbx1_u8

Source/ThirdParty/simde/include/simde/arm/neon/tbx.h, строка 40 · function

```
simde_vtbx1_u8(simde_uint8x8_t a,simde_uint8x8_t b,simde_uint8x8_t c)
```

AST с фрагментами · строки 40–67

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
42   Возвращает vtbx1_u8(a, b, c)
43   Ветка препроцессора — #else
44     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b), c_ = simde_uint8x8_to_private(c);
50     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
51       Объявляет — __m128i a128 = _mm_set1_epi64(a_.m64);
52       Объявляет — __m128i b128 = _mm_set1_epi64(b_.m64);
53       Объявляет — __m128i c128 = _mm_set1_epi64(c_.m64);
54       Записывает в c128 значение _mm_or_si128(c128, _mm_cmpgt_epi8(c128, _mm_set1_epi8(7)))
55       Объявляет — __m128i r128 = _mm_shuffle_epi8(b128, c128);
56       Записывает в r128 значение _mm_blendv_epi8(r128, a128, c128)
57       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
58       Ветка препроцессора — #else
59         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
60         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
60         Фрагмент с неоднозначным синтаксисом — i++)
61         Записывает в r_.values[i] значение (c_.values[i] < 8) ? b_.values[c_.values[i]] : a_.values[i]
65     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101186"></a>

## simde_vtbx1_s8

Source/ThirdParty/simde/include/simde/arm/neon/tbx.h, строка 75 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vtbx1_s8(simde_int8x8_t a,simde_int8x8_t b,simde_int8x8_t c)
```

AST · строки 75–81

```
76 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
77   Возвращает vtbx1_s8(a, b, c)
78   Ветка препроцессора — #else
79     Возвращает simde_vreinterpret_s8_u8(simde_vtbx1_u8(simde_vreinterpret_u8_s8(a), simde_vreinterpret_u8_s8(b), simde_vreinterpret_u8_s8(c)))
```

<a id="sym-2101187"></a>

## simde_vtbx2_u8

Source/ThirdParty/simde/include/simde/arm/neon/tbx.h, строка 91 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vtbx2_u8(simde_uint8x8_t a,simde_uint8x8x2_t b,simde_uint8x8_t c)
```

AST с фрагментами · строки 91–118

```
92 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
93   Возвращает vtbx2_u8(a, b, c)
94   Ветка препроцессора — #else
95     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_[2] = { simde_uint8x8_to_private(b.val[0]), simde_uint8x8_to_private(b.val[1]) }, c_ = simde_uint8x8_to_private(c);
101     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
102       Объявляет — __m128i a128 = _mm_set1_epi64(a_.m64);
103       Объявляет — __m128i b128 = _mm_set_epi64(b_[1].m64, b_[0].m64);
104       Объявляет — __m128i c128 = _mm_set1_epi64(c_.m64);
105       Записывает в c128 значение _mm_or_si128(c128, _mm_cmpgt_epi8(c128, _mm_set1_epi8(15)))
106       Объявляет — __m128i r128 = _mm_shuffle_epi8(b128, c128);
107       Записывает в r128 значение _mm_blendv_epi8(r128, a128, c128)
108       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
109       Ветка препроцессора — #else
110         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
111         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
111         Фрагмент с неоднозначным синтаксисом — i++)
112         Записывает в r_.values[i] значение (c_.values[i] < 16) ? b_[c_.values[i] / 8].values[c_.values[i] & 7] : a_.values[i]
116     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101188"></a>

## simde_vtbx2_s8

Source/ThirdParty/simde/include/simde/arm/neon/tbx.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vtbx2_s8(simde_int8x8_t a,simde_int8x8x2_t b,simde_int8x8_t c)
```

AST · строки 126–136

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
128   Возвращает vtbx2_s8(a, b, c)
129   Ветка препроцессора — #else
130     Объявляет — simde_uint8x8x2_t b_;
131     Вызывает simde_memcpy(&b_, &b, sizeof(b_))
132     Возвращает simde_vreinterpret_s8_u8(simde_vtbx2_u8(simde_vreinterpret_u8_s8(a), b_, simde_vreinterpret_u8_s8(c)))
```

<a id="sym-2101189"></a>

## simde_vtbx3_u8

Source/ThirdParty/simde/include/simde/arm/neon/tbx.h, строка 144 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vtbx3_u8(simde_uint8x8_t a,simde_uint8x8x3_t b,simde_uint8x8_t c)
```

AST с фрагментами · строки 144–172

```
145 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
146   Возвращает vtbx3_u8(a, b, c)
147   Ветка препроцессора — #else
148     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_[3] = { simde_uint8x8_to_private(b.val[0]), simde_uint8x8_to_private(b.val[1]), simde_uint8x8_to_private(b.val[2]) }, c_ = simde_uint8x8_to_private(c);
154     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
155       Объявляет — __m128i a128 = _mm_set1_epi64(a_.m64);
156       Объявляет — __m128i c128 = _mm_set1_epi64(c_.m64);
157       Записывает в c128 значение _mm_or_si128(c128, _mm_cmpgt_epi8(c128, _mm_set1_epi8(23)))
158       Объявляет — __m128i r128_01 = _mm_shuffle_epi8(_mm_set_epi64(b_[1].m64, b_[0].m64), c128);
159       Объявляет — __m128i r128_2 = _mm_shuffle_epi8(_mm_set1_epi64(b_[2].m64), c128);
160       Объявляет — __m128i r128 = _mm_blendv_epi8(r128_01, r128_2, _mm_slli_epi32(c128, 3));
161       Записывает в r128 значение _mm_blendv_epi8(r128, a128, c128)
162       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
163       Ветка препроцессора — #else
164         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
165         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
165         Фрагмент с неоднозначным синтаксисом — i++)
166         Записывает в r_.values[i] значение (c_.values[i] < 24) ? b_[c_.values[i] / 8].values[c_.values[i] & 7] : a_.values[i]
170     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101190"></a>

## simde_vtbx3_s8

Source/ThirdParty/simde/include/simde/arm/neon/tbx.h, строка 180 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vtbx3_s8(simde_int8x8_t a,simde_int8x8x3_t b,simde_int8x8_t c)
```

AST · строки 180–190

```
181 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
182   Возвращает vtbx3_s8(a, b, c)
183   Ветка препроцессора — #else
184     Объявляет — simde_uint8x8x3_t b_;
185     Вызывает simde_memcpy(&b_, &b, sizeof(b_))
186     Возвращает simde_vreinterpret_s8_u8(simde_vtbx3_u8(simde_vreinterpret_u8_s8(a), b_, simde_vreinterpret_u8_s8(c)))
```

<a id="sym-2101191"></a>

## simde_vtbx4_u8

Source/ThirdParty/simde/include/simde/arm/neon/tbx.h, строка 198 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vtbx4_u8(simde_uint8x8_t a,simde_uint8x8x4_t b,simde_uint8x8_t c)
```

AST с фрагментами · строки 198–226

```
199 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
200   Возвращает vtbx4_u8(a, b, c)
201   Ветка препроцессора — #else
202     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_[4] = { simde_uint8x8_to_private(b.val[0]), simde_uint8x8_to_private(b.val[1]), simde_uint8x8_to_private(b.val[2]), simde_uint8x8_to_private(b.val[3]) }, c_ = simde_uint8x8_to_private(c);
208     Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
209       Объявляет — __m128i a128 = _mm_set1_epi64(a_.m64);
210       Объявляет — __m128i c128 = _mm_set1_epi64(c_.m64);
211       Записывает в c128 значение _mm_or_si128(c128, _mm_cmpgt_epi8(c128, _mm_set1_epi8(31)))
212       Объявляет — __m128i r128_01 = _mm_shuffle_epi8(_mm_set_epi64(b_[1].m64, b_[0].m64), c128);
213       Объявляет — __m128i r128_23 = _mm_shuffle_epi8(_mm_set_epi64(b_[3].m64, b_[2].m64), c128);
214       Объявляет — __m128i r128 = _mm_blendv_epi8(r128_01, r128_23, _mm_slli_epi32(c128, 3));
215       Записывает в r128 значение _mm_blendv_epi8(r128, a128, c128)
216       Записывает в r_.m64 значение _mm_movepi64_pi64(r128)
217       Ветка препроцессора — #else
218         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
219         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
219         Фрагмент с неоднозначным синтаксисом — i++)
220         Записывает в r_.values[i] значение (c_.values[i] < 32) ? b_[c_.values[i] / 8].values[c_.values[i] & 7] : a_.values[i]
224     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101192"></a>

## simde_vtbx4_s8

Source/ThirdParty/simde/include/simde/arm/neon/tbx.h, строка 234 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vtbx4_s8(simde_int8x8_t a,simde_int8x8x4_t b,simde_int8x8_t c)
```

AST · строки 234–244

```
235 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
236   Возвращает vtbx4_s8(a, b, c)
237   Ветка препроцессора — #else
238     Объявляет — simde_uint8x8x4_t b_;
239     Вызывает simde_memcpy(&b_, &b, sizeof(b_))
240     Возвращает simde_vreinterpret_s8_u8(simde_vtbx4_u8(simde_vreinterpret_u8_s8(a), b_, simde_vreinterpret_u8_s8(c)))
```

<a id="sym-2101193"></a>

## simde_vtrn_f32

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 41 · function

```
simde_vtrn_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST · строки 41–48

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vtrn_f32(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde_float32x2x2_t r = { { simde_vtrn1_f32(a, b), simde_vtrn2_f32(a, b) } };
46     Возвращает r
```

<a id="sym-2101194"></a>

## simde_vtrn_s8

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8x2_t simde_vtrn_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 56–63

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
58   Возвращает vtrn_s8(a, b)
59   Ветка препроцессора — #else
60     Объявляет — simde_int8x8x2_t r = { { simde_vtrn1_s8(a, b), simde_vtrn2_s8(a, b) } };
61     Возвращает r
```

<a id="sym-2101195"></a>

## simde_vtrn_s16

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4x2_t simde_vtrn_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 71–78

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
73   Возвращает vtrn_s16(a, b)
74   Ветка препроцессора — #else
75     Объявляет — simde_int16x4x2_t r = { { simde_vtrn1_s16(a, b), simde_vtrn2_s16(a, b) } };
76     Возвращает r
```

<a id="sym-2101196"></a>

## simde_vtrn_s32

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2x2_t simde_vtrn_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 86–93

```
87 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
88   Возвращает vtrn_s32(a, b)
89   Ветка препроцессора — #else
90     Объявляет — simde_int32x2x2_t r = { { simde_vtrn1_s32(a, b), simde_vtrn2_s32(a, b) } };
91     Возвращает r
```

<a id="sym-2101197"></a>

## simde_vtrn_u8

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8x2_t simde_vtrn_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 101–108

```
102 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
103   Возвращает vtrn_u8(a, b)
104   Ветка препроцессора — #else
105     Объявляет — simde_uint8x8x2_t r = { { simde_vtrn1_u8(a, b), simde_vtrn2_u8(a, b) } };
106     Возвращает r
```

<a id="sym-2101198"></a>

## simde_vtrn_u16

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4x2_t simde_vtrn_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 116–123

```
117 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
118   Возвращает vtrn_u16(a, b)
119   Ветка препроцессора — #else
120     Объявляет — simde_uint16x4x2_t r = { { simde_vtrn1_u16(a, b), simde_vtrn2_u16(a, b) } };
121     Возвращает r
```

<a id="sym-2101199"></a>

## simde_vtrn_u32

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2x2_t simde_vtrn_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 131–138

```
132 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
133   Возвращает vtrn_u32(a, b)
134   Ветка препроцессора — #else
135     Объявляет — simde_uint32x2x2_t r = { { simde_vtrn1_u32(a, b), simde_vtrn2_u32(a, b) } };
136     Возвращает r
```

<a id="sym-2101200"></a>

## simde_vtrnq_f32

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 146 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4x2_t simde_vtrnq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST · строки 146–153

```
147 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
148   Возвращает vtrnq_f32(a, b)
149   Ветка препроцессора — #else
150     Объявляет — simde_float32x4x2_t r = { { simde_vtrn1q_f32(a, b), simde_vtrn2q_f32(a, b) } };
151     Возвращает r
```

<a id="sym-2101201"></a>

## simde_vtrnq_s8

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 161 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16x2_t simde_vtrnq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 161–168

```
162 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
163   Возвращает vtrnq_s8(a, b)
164   Ветка препроцессора — #else
165     Объявляет — simde_int8x16x2_t r = { { simde_vtrn1q_s8(a, b), simde_vtrn2q_s8(a, b) } };
166     Возвращает r
```

<a id="sym-2101202"></a>

## simde_vtrnq_s16

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 176 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8x2_t simde_vtrnq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 176–183

```
177 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
178   Возвращает vtrnq_s16(a, b)
179   Ветка препроцессора — #else
180     Объявляет — simde_int16x8x2_t r = { { simde_vtrn1q_s16(a, b), simde_vtrn2q_s16(a, b) } };
181     Возвращает r
```

<a id="sym-2101203"></a>

## simde_vtrnq_s32

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4x2_t simde_vtrnq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 191–198

```
192 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
193   Возвращает vtrnq_s32(a, b)
194   Ветка препроцессора — #else
195     Объявляет — simde_int32x4x2_t r = { { simde_vtrn1q_s32(a, b), simde_vtrn2q_s32(a, b) } };
196     Возвращает r
```

<a id="sym-2101204"></a>

## simde_vtrnq_u8

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16x2_t simde_vtrnq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 206–213

```
207 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
208   Возвращает vtrnq_u8(a, b)
209   Ветка препроцессора — #else
210     Объявляет — simde_uint8x16x2_t r = { { simde_vtrn1q_u8(a, b), simde_vtrn2q_u8(a, b) } };
211     Возвращает r
```

<a id="sym-2101205"></a>

## simde_vtrnq_u16

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 221 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8x2_t simde_vtrnq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 221–228

```
222 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
223   Возвращает vtrnq_u16(a, b)
224   Ветка препроцессора — #else
225     Объявляет — simde_uint16x8x2_t r = { { simde_vtrn1q_u16(a, b), simde_vtrn2q_u16(a, b) } };
226     Возвращает r
```

<a id="sym-2101206"></a>

## simde_vtrnq_u32

Source/ThirdParty/simde/include/simde/arm/neon/trn.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4x2_t simde_vtrnq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 236–243

```
237 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
238   Возвращает vtrnq_u32(a, b)
239   Ветка препроцессора — #else
240     Объявляет — simde_uint32x4x2_t r = { { simde_vtrn1q_u32(a, b), simde_vtrn2q_u32(a, b) } };
241     Возвращает r
```

<a id="sym-2101207"></a>

## simde_vtrn1_f32

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 39 · function

```
simde_vtrn1_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 39–58

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Возвращает vtrn1_f32(a, b)
42   Ветка препроцессора — #else
43     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
48     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
49     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50     Операция — i < halfway_point
50     Фрагмент с неоднозначным синтаксисом — i++)
51     Объявляет — const size_t idx = i << 1;
52     Записывает в r_.values[idx] значение a_.values[idx]
53     Записывает в r_.values[idx | 1] значение b_.values[idx]
56     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2101208"></a>

## simde_vtrn1_s8

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 66 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vtrn1_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 66–85

```
67 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
68   Возвращает vtrn1_s8(a, b)
69   Ветка препроцессора — #else
70     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
75     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
76     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
77     Операция — i < halfway_point
77     Фрагмент с неоднозначным синтаксисом — i++)
78     Объявляет — const size_t idx = i << 1;
79     Записывает в r_.values[idx] значение a_.values[idx]
80     Записывает в r_.values[idx | 1] значение b_.values[idx]
83     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2101209"></a>

## simde_vtrn1_s16

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 93 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vtrn1_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 93–112

```
94 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
95   Возвращает vtrn1_s16(a, b)
96   Ветка препроцессора — #else
97     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
102     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
103     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
104     Операция — i < halfway_point
104     Фрагмент с неоднозначным синтаксисом — i++)
105     Объявляет — const size_t idx = i << 1;
106     Записывает в r_.values[idx] значение a_.values[idx]
107     Записывает в r_.values[idx | 1] значение b_.values[idx]
110     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2101210"></a>

## simde_vtrn1_s32

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vtrn1_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 120–139

```
121 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
122   Возвращает vtrn1_s32(a, b)
123   Ветка препроцессора — #else
124     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
129     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
130     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
131     Операция — i < halfway_point
131     Фрагмент с неоднозначным синтаксисом — i++)
132     Объявляет — const size_t idx = i << 1;
133     Записывает в r_.values[idx] значение a_.values[idx]
134     Записывает в r_.values[idx | 1] значение b_.values[idx]
137     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2101211"></a>

## simde_vtrn1_u8

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 147 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vtrn1_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 147–166

```
148 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
149   Возвращает vtrn1_u8(a, b)
150   Ветка препроцессора — #else
151     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
156     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
157     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
158     Операция — i < halfway_point
158     Фрагмент с неоднозначным синтаксисом — i++)
159     Объявляет — const size_t idx = i << 1;
160     Записывает в r_.values[idx] значение a_.values[idx]
161     Записывает в r_.values[idx | 1] значение b_.values[idx]
164     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101212"></a>

## simde_vtrn1_u16

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vtrn1_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 174–193

```
175 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
176   Возвращает vtrn1_u16(a, b)
177   Ветка препроцессора — #else
178     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
183     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
184     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
185     Операция — i < halfway_point
185     Фрагмент с неоднозначным синтаксисом — i++)
186     Объявляет — const size_t idx = i << 1;
187     Записывает в r_.values[idx] значение a_.values[idx]
188     Записывает в r_.values[idx | 1] значение b_.values[idx]
191     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2101213"></a>

## simde_vtrn1_u32

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vtrn1_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 201–220

```
202 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
203   Возвращает vtrn1_u32(a, b)
204   Ветка препроцессора — #else
205     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
210     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
211     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
212     Операция — i < halfway_point
212     Фрагмент с неоднозначным синтаксисом — i++)
213     Объявляет — const size_t idx = i << 1;
214     Записывает в r_.values[idx] значение a_.values[idx]
215     Записывает в r_.values[idx | 1] значение b_.values[idx]
218     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2101214"></a>

## simde_vtrn1q_f32

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 228 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vtrn1q_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 228–247

```
229 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
230   Возвращает vtrn1q_f32(a, b)
231   Ветка препроцессора — #else
232     Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
237     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
238     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
239     Операция — i < halfway_point
239     Фрагмент с неоднозначным синтаксисом — i++)
240     Объявляет — const size_t idx = i << 1;
241     Записывает в r_.values[idx] значение a_.values[idx]
242     Записывает в r_.values[idx | 1] значение b_.values[idx]
245     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2101215"></a>

## simde_vtrn1q_f64

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 255 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vtrn1q_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 255–274

```
256 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
257   Возвращает vtrn1q_f64(a, b)
258   Ветка препроцессора — #else
259     Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
264     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
265     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
266     Операция — i < halfway_point
266     Фрагмент с неоднозначным синтаксисом — i++)
267     Объявляет — const size_t idx = i << 1;
268     Записывает в r_.values[idx] значение a_.values[idx]
269     Записывает в r_.values[idx | 1] значение b_.values[idx]
272     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2101216"></a>

## simde_vtrn1q_s8

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 282 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vtrn1q_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 282–301

```
283 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
284   Возвращает vtrn1q_s8(a, b)
285   Ветка препроцессора — #else
286     Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
291     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
292     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
293     Операция — i < halfway_point
293     Фрагмент с неоднозначным синтаксисом — i++)
294     Объявляет — const size_t idx = i << 1;
295     Записывает в r_.values[idx] значение a_.values[idx]
296     Записывает в r_.values[idx | 1] значение b_.values[idx]
299     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2101217"></a>

## simde_vtrn1q_s16

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 309 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vtrn1q_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 309–328

```
310 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
311   Возвращает vtrn1q_s16(a, b)
312   Ветка препроцессора — #else
313     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
318     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
319     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
320     Операция — i < halfway_point
320     Фрагмент с неоднозначным синтаксисом — i++)
321     Объявляет — const size_t idx = i << 1;
322     Записывает в r_.values[idx] значение a_.values[idx]
323     Записывает в r_.values[idx | 1] значение b_.values[idx]
326     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2101218"></a>

## simde_vtrn1q_s32

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 336 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vtrn1q_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 336–355

```
337 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
338   Возвращает vtrn1q_s32(a, b)
339   Ветка препроцессора — #else
340     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
345     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
346     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
347     Операция — i < halfway_point
347     Фрагмент с неоднозначным синтаксисом — i++)
348     Объявляет — const size_t idx = i << 1;
349     Записывает в r_.values[idx] значение a_.values[idx]
350     Записывает в r_.values[idx | 1] значение b_.values[idx]
353     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2101219"></a>

## simde_vtrn1q_s64

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 363 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vtrn1q_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 363–382

```
364 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
365   Возвращает vtrn1q_s64(a, b)
366   Ветка препроцессора — #else
367     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
372     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
373     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
374     Операция — i < halfway_point
374     Фрагмент с неоднозначным синтаксисом — i++)
375     Объявляет — const size_t idx = i << 1;
376     Записывает в r_.values[idx] значение a_.values[idx]
377     Записывает в r_.values[idx | 1] значение b_.values[idx]
380     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2101220"></a>

## simde_vtrn1q_u8

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 391 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vtrn1q_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 391–410

```
392 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
393   Возвращает vtrn1q_u8(a, b)
394   Ветка препроцессора — #else
395     Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
400     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
401     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
402     Операция — i < halfway_point
402     Фрагмент с неоднозначным синтаксисом — i++)
403     Объявляет — const size_t idx = i << 1;
404     Записывает в r_.values[idx] значение a_.values[idx]
405     Записывает в r_.values[idx | 1] значение b_.values[idx]
408     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2101221"></a>

## simde_vtrn1q_u16

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 418 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vtrn1q_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 418–437

```
419 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
420   Возвращает vtrn1q_u16(a, b)
421   Ветка препроцессора — #else
422     Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
427     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
428     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
429     Операция — i < halfway_point
429     Фрагмент с неоднозначным синтаксисом — i++)
430     Объявляет — const size_t idx = i << 1;
431     Записывает в r_.values[idx] значение a_.values[idx]
432     Записывает в r_.values[idx | 1] значение b_.values[idx]
435     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2101222"></a>

## simde_vtrn1q_u32

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 445 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vtrn1q_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 445–464

```
446 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
447   Возвращает vtrn1q_u32(a, b)
448   Ветка препроцессора — #else
449     Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
454     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
455     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
456     Операция — i < halfway_point
456     Фрагмент с неоднозначным синтаксисом — i++)
457     Объявляет — const size_t idx = i << 1;
458     Записывает в r_.values[idx] значение a_.values[idx]
459     Записывает в r_.values[idx | 1] значение b_.values[idx]
462     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2101223"></a>

## simde_vtrn1q_u64

Source/ThirdParty/simde/include/simde/arm/neon/trn1.h, строка 472 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vtrn1q_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 472–491

```
473 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
474   Возвращает vtrn1q_u64(a, b)
475   Ветка препроцессора — #else
476     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
481     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
482     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
483     Операция — i < halfway_point
483     Фрагмент с неоднозначным синтаксисом — i++)
484     Объявляет — const size_t idx = i << 1;
485     Записывает в r_.values[idx] значение a_.values[idx]
486     Записывает в r_.values[idx | 1] значение b_.values[idx]
489     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101224"></a>

## simde_vtrn2_f32

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 39 · function

```
simde_vtrn2_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 39–58

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Возвращает vtrn2_f32(a, b)
42   Ветка препроцессора — #else
43     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
48     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
49     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50     Операция — i < halfway_point
50     Фрагмент с неоднозначным синтаксисом — i++)
51     Объявляет — const size_t idx = i << 1;
52     Записывает в r_.values[idx] значение a_.values[idx | 1]
53     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
56     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2101225"></a>

## simde_vtrn2_s8

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 66 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vtrn2_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 66–85

```
67 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
68   Возвращает vtrn2_s8(a, b)
69   Ветка препроцессора — #else
70     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
75     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
76     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
77     Операция — i < halfway_point
77     Фрагмент с неоднозначным синтаксисом — i++)
78     Объявляет — const size_t idx = i << 1;
79     Записывает в r_.values[idx] значение a_.values[idx | 1]
80     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
83     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2101226"></a>

## simde_vtrn2_s16

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 93 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vtrn2_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 93–112

```
94 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
95   Возвращает vtrn2_s16(a, b)
96   Ветка препроцессора — #else
97     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
102     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
103     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
104     Операция — i < halfway_point
104     Фрагмент с неоднозначным синтаксисом — i++)
105     Объявляет — const size_t idx = i << 1;
106     Записывает в r_.values[idx] значение a_.values[idx | 1]
107     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
110     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2101227"></a>

## simde_vtrn2_s32

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vtrn2_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 120–139

```
121 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
122   Возвращает vtrn2_s32(a, b)
123   Ветка препроцессора — #else
124     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
129     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
130     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
131     Операция — i < halfway_point
131     Фрагмент с неоднозначным синтаксисом — i++)
132     Объявляет — const size_t idx = i << 1;
133     Записывает в r_.values[idx] значение a_.values[idx | 1]
134     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
137     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2101228"></a>

## simde_vtrn2_u8

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 147 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vtrn2_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 147–166

```
148 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
149   Возвращает vtrn2_u8(a, b)
150   Ветка препроцессора — #else
151     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
156     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
157     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
158     Операция — i < halfway_point
158     Фрагмент с неоднозначным синтаксисом — i++)
159     Объявляет — const size_t idx = i << 1;
160     Записывает в r_.values[idx] значение a_.values[idx | 1]
161     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
164     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101229"></a>

## simde_vtrn2_u16

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vtrn2_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 174–193

```
175 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
176   Возвращает vtrn2_u16(a, b)
177   Ветка препроцессора — #else
178     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
183     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
184     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
185     Операция — i < halfway_point
185     Фрагмент с неоднозначным синтаксисом — i++)
186     Объявляет — const size_t idx = i << 1;
187     Записывает в r_.values[idx] значение a_.values[idx | 1]
188     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
191     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2101230"></a>

## simde_vtrn2_u32

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vtrn2_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 201–220

```
202 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
203   Возвращает vtrn2_u32(a, b)
204   Ветка препроцессора — #else
205     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
210     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
211     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
212     Операция — i < halfway_point
212     Фрагмент с неоднозначным синтаксисом — i++)
213     Объявляет — const size_t idx = i << 1;
214     Записывает в r_.values[idx] значение a_.values[idx | 1]
215     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
218     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2101231"></a>

## simde_vtrn2q_f32

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 228 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vtrn2q_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 228–247

```
229 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
230   Возвращает vtrn2q_f32(a, b)
231   Ветка препроцессора — #else
232     Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
237     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
238     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
239     Операция — i < halfway_point
239     Фрагмент с неоднозначным синтаксисом — i++)
240     Объявляет — const size_t idx = i << 1;
241     Записывает в r_.values[idx] значение a_.values[idx | 1]
242     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
245     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2101232"></a>

## simde_vtrn2q_f64

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 255 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vtrn2q_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 255–274

```
256 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
257   Возвращает vtrn2q_f64(a, b)
258   Ветка препроцессора — #else
259     Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
264     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
265     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
266     Операция — i < halfway_point
266     Фрагмент с неоднозначным синтаксисом — i++)
267     Объявляет — const size_t idx = i << 1;
268     Записывает в r_.values[idx] значение a_.values[idx | 1]
269     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
272     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2101233"></a>

## simde_vtrn2q_s8

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 282 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vtrn2q_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 282–301

```
283 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
284   Возвращает vtrn2q_s8(a, b)
285   Ветка препроцессора — #else
286     Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
291     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
292     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
293     Операция — i < halfway_point
293     Фрагмент с неоднозначным синтаксисом — i++)
294     Объявляет — const size_t idx = i << 1;
295     Записывает в r_.values[idx] значение a_.values[idx | 1]
296     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
299     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2101234"></a>

## simde_vtrn2q_s16

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 309 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vtrn2q_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 309–328

```
310 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
311   Возвращает vtrn2q_s16(a, b)
312   Ветка препроцессора — #else
313     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
318     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
319     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
320     Операция — i < halfway_point
320     Фрагмент с неоднозначным синтаксисом — i++)
321     Объявляет — const size_t idx = i << 1;
322     Записывает в r_.values[idx] значение a_.values[idx | 1]
323     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
326     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2101235"></a>

## simde_vtrn2q_s32

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 336 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vtrn2q_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 336–355

```
337 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
338   Возвращает vtrn2q_s32(a, b)
339   Ветка препроцессора — #else
340     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
345     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
346     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
347     Операция — i < halfway_point
347     Фрагмент с неоднозначным синтаксисом — i++)
348     Объявляет — const size_t idx = i << 1;
349     Записывает в r_.values[idx] значение a_.values[idx | 1]
350     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
353     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2101236"></a>

## simde_vtrn2q_s64

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 363 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vtrn2q_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 363–382

```
364 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
365   Возвращает vtrn2q_s64(a, b)
366   Ветка препроцессора — #else
367     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
372     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
373     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
374     Операция — i < halfway_point
374     Фрагмент с неоднозначным синтаксисом — i++)
375     Объявляет — const size_t idx = i << 1;
376     Записывает в r_.values[idx] значение a_.values[idx | 1]
377     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
380     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2101237"></a>

## simde_vtrn2q_u8

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 390 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vtrn2q_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 390–409

```
391 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
392   Возвращает vtrn2q_u8(a, b)
393   Ветка препроцессора — #else
394     Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
399     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
400     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
401     Операция — i < halfway_point
401     Фрагмент с неоднозначным синтаксисом — i++)
402     Объявляет — const size_t idx = i << 1;
403     Записывает в r_.values[idx] значение a_.values[idx | 1]
404     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
407     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2101238"></a>

## simde_vtrn2q_u16

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 417 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vtrn2q_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 417–436

```
418 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
419   Возвращает vtrn2q_u16(a, b)
420   Ветка препроцессора — #else
421     Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
426     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
427     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
428     Операция — i < halfway_point
428     Фрагмент с неоднозначным синтаксисом — i++)
429     Объявляет — const size_t idx = i << 1;
430     Записывает в r_.values[idx] значение a_.values[idx | 1]
431     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
434     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2101239"></a>

## simde_vtrn2q_u32

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 444 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vtrn2q_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 444–463

```
445 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
446   Возвращает vtrn2q_u32(a, b)
447   Ветка препроцессора — #else
448     Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
453     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
454     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
455     Операция — i < halfway_point
455     Фрагмент с неоднозначным синтаксисом — i++)
456     Объявляет — const size_t idx = i << 1;
457     Записывает в r_.values[idx] значение a_.values[idx | 1]
458     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
461     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2101240"></a>

## simde_vtrn2q_u64

Source/ThirdParty/simde/include/simde/arm/neon/trn2.h, строка 471 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vtrn2q_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 471–490

```
472 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
473   Возвращает vtrn2q_u64(a, b)
474   Ветка препроцессора — #else
475     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
480     Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
481     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
482     Операция — i < halfway_point
482     Фрагмент с неоднозначным синтаксисом — i++)
483     Объявляет — const size_t idx = i << 1;
484     Записывает в r_.values[idx] значение a_.values[idx | 1]
485     Записывает в r_.values[idx | 1] значение b_.values[idx | 1]
488     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101241"></a>

## simde_vtstd_s64

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 47 · function

```
simde_vtstd_s64(int64_t a,int64_t b)
```

AST с фрагментами · строки 47–53

```
48 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
49   Возвращает HEDLEY_STATIC_CAST(uint64_t, vtstd_s64(a, b))
50   Ветка препроцессора — #else
51     Возвращает ((a & b) != 0) ? UINT64_MAX : 0
```

<a id="sym-2101242"></a>

## simde_vtstd_u64

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 61 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vtstd_u64(uint64_t a,uint64_t b)
```

AST с фрагментами · строки 61–67

```
62 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
63   Возвращает HEDLEY_STATIC_CAST(uint64_t, vtstd_u64(a, b))
64   Ветка препроцессора — #else
65     Возвращает ((a & b) != 0) ? UINT64_MAX : 0
```

<a id="sym-2101243"></a>

## simde_vtstq_s8

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 75 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vtstq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 75–99

```
76 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
77   Возвращает vtstq_s8(a, b)
78   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
79     Возвращает simde_vmvnq_u8(simde_vceqzq_s8(simde_vandq_s8(a, b)))
80     Ветка препроцессора — #else
81       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
84       Объявляет — simde_uint8x16_private r_;
86       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
87         Записывает в r_.v128 значение wasm_i8x16_ne(wasm_v128_and(a_.v128, b_.v128), wasm_i8x16_splat(0))
88         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
89           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
90           Ветка препроцессора — #else
91             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
92             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
92             Фрагмент с неоднозначным синтаксисом — i++)
93             Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT8_MAX : 0
97       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2101244"></a>

## simde_vtstq_s16

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 107 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vtstq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 107–131

```
108 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
109   Возвращает vtstq_s16(a, b)
110   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
111     Возвращает simde_vmvnq_u16(simde_vceqzq_s16(simde_vandq_s16(a, b)))
112     Ветка препроцессора — #else
113       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
116       Объявляет — simde_uint16x8_private r_;
118       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
119         Записывает в r_.v128 значение wasm_i16x8_ne(wasm_v128_and(a_.v128, b_.v128), wasm_i16x8_splat(0))
120         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
121           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
122           Ветка препроцессора — #else
123             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
124             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
124             Фрагмент с неоднозначным синтаксисом — i++)
125             Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT16_MAX : 0
129       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2101245"></a>

## simde_vtstq_s32

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vtstq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 139–163

```
140 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
141   Возвращает vtstq_s32(a, b)
142   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
143     Возвращает simde_vmvnq_u32(simde_vceqzq_s32(simde_vandq_s32(a, b)))
144     Ветка препроцессора — #else
145       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
148       Объявляет — simde_uint32x4_private r_;
150       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
151         Записывает в r_.v128 значение wasm_i32x4_ne(wasm_v128_and(a_.v128, b_.v128), wasm_i32x4_splat(0))
152         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
153           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
154           Ветка препроцессора — #else
155             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
156             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
156             Фрагмент с неоднозначным синтаксисом — i++)
157             Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT32_MAX : 0
161       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2101246"></a>

## simde_vtstq_s64

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 171 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vtstq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 171–193

```
172 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
173   Возвращает vtstq_s64(a, b)
174   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
175     Возвращает simde_vceqzq_u64(simde_vceqzq_s64(simde_vandq_s64(a, b)))
176     Ветка препроцессора — #else
177       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
180       Объявляет — simde_uint64x2_private r_;
182       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
183         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
184         Ветка препроцессора — #else
185           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
186           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
186           Фрагмент с неоднозначным синтаксисом — i++)
187           Записывает в r_.values[i] значение simde_vtstd_s64(a_.values[i], b_.values[i])
191       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101247"></a>

## simde_vtstq_u8

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vtstq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 201–225

```
202 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
203   Возвращает vtstq_u8(a, b)
204   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
205     Возвращает simde_vmvnq_u8(simde_vceqzq_u8(simde_vandq_u8(a, b)))
206     Ветка препроцессора — #else
207       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
212       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
213         Записывает в r_.v128 значение wasm_i8x16_ne(wasm_v128_and(a_.v128, b_.v128), wasm_i8x16_splat(0))
214         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
215           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
216           Ветка препроцессора — #else
217             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
218             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
218             Фрагмент с неоднозначным синтаксисом — i++)
219             Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT8_MAX : 0
223       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2101248"></a>

## simde_vtstq_u16

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 233 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vtstq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 233–257

```
234 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
235   Возвращает vtstq_u16(a, b)
236   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
237     Возвращает simde_vmvnq_u16(simde_vceqzq_u16(simde_vandq_u16(a, b)))
238     Ветка препроцессора — #else
239       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
244       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
245         Записывает в r_.v128 значение wasm_i16x8_ne(wasm_v128_and(a_.v128, b_.v128), wasm_i16x8_splat(0))
246         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
247           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
248           Ветка препроцессора — #else
249             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
250             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
250             Фрагмент с неоднозначным синтаксисом — i++)
251             Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT16_MAX : 0
255       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2101249"></a>

## simde_vtstq_u32

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 265 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vtstq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 265–289

```
266 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
267   Возвращает vtstq_u32(a, b)
268   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
269     Возвращает simde_vmvnq_u32(simde_vceqzq_u32(simde_vandq_u32(a, b)))
270     Ветка препроцессора — #else
271       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
276       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
277         Записывает в r_.v128 значение wasm_i32x4_ne(wasm_v128_and(a_.v128, b_.v128), wasm_i32x4_splat(0))
278         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
279           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
280           Ветка препроцессора — #else
281             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
282             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
282             Фрагмент с неоднозначным синтаксисом — i++)
283             Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT32_MAX : 0
287       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2101250"></a>

## simde_vtstq_u64

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 297 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vtstq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 297–319

```
298 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
299   Возвращает vtstq_u64(a, b)
300   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
301     Возвращает simde_vceqzq_u64(simde_vceqzq_u64(simde_vandq_u64(a, b)))
302     Ветка препроцессора — #else
303       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
308       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
309         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
310         Ветка препроцессора — #else
311           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
312           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
312           Фрагмент с неоднозначным синтаксисом — i++)
313           Записывает в r_.values[i] значение simde_vtstd_u64(a_.values[i], b_.values[i])
317       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101251"></a>

## simde_vtst_s8

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 327 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vtst_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 327–349

```
328 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
329   Возвращает vtst_s8(a, b)
330   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
331     Возвращает simde_vmvn_u8(simde_vceqz_s8(simde_vand_s8(a, b)))
332     Ветка препроцессора — #else
333       Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
336       Объявляет — simde_uint8x8_private r_;
338       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
339         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
340         Ветка препроцессора — #else
341           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
342           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
342           Фрагмент с неоднозначным синтаксисом — i++)
343           Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT8_MAX : 0
347       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101252"></a>

## simde_vtst_s16

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 357 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vtst_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 357–379

```
358 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
359   Возвращает vtst_s16(a, b)
360   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
361     Возвращает simde_vmvn_u16(simde_vceqz_s16(simde_vand_s16(a, b)))
362     Ветка препроцессора — #else
363       Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
366       Объявляет — simde_uint16x4_private r_;
368       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
369         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
370         Ветка препроцессора — #else
371           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
372           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
372           Фрагмент с неоднозначным синтаксисом — i++)
373           Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT16_MAX : 0
377       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2101253"></a>

## simde_vtst_s32

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 387 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vtst_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 387–409

```
388 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
389   Возвращает vtst_s32(a, b)
390   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
391     Возвращает simde_vmvn_u32(simde_vceqz_s32(simde_vand_s32(a, b)))
392     Ветка препроцессора — #else
393       Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
396       Объявляет — simde_uint32x2_private r_;
398       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
399         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
400         Ветка препроцессора — #else
401           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
402           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
402           Фрагмент с неоднозначным синтаксисом — i++)
403           Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT32_MAX : 0
407       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2101254"></a>

## simde_vtst_s64

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 417 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vtst_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 417–439

```
418 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
419   Возвращает vtst_s64(a, b)
420   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
421     Возвращает simde_vceqz_u64(simde_vceqz_s64(simde_vand_s64(a, b)))
422     Ветка препроцессора — #else
423       Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
426       Объявляет — simde_uint64x1_private r_;
428       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
429         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
430         Ветка препроцессора — #else
431           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
432           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
432           Фрагмент с неоднозначным синтаксисом — i++)
433           Записывает в r_.values[i] значение simde_vtstd_s64(a_.values[i], b_.values[i])
437       Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2101255"></a>

## simde_vtst_u8

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 447 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vtst_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 447–469

```
448 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
449   Возвращает vtst_u8(a, b)
450   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
451     Возвращает simde_vmvn_u8(simde_vceqz_u8(simde_vand_u8(a, b)))
452     Ветка препроцессора — #else
453       Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
458       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
459         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
460         Ветка препроцессора — #else
461           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
462           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
462           Фрагмент с неоднозначным синтаксисом — i++)
463           Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT8_MAX : 0
467       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101256"></a>

## simde_vtst_u16

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 477 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vtst_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 477–499

```
478 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
479   Возвращает vtst_u16(a, b)
480   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
481     Возвращает simde_vmvn_u16(simde_vceqz_u16(simde_vand_u16(a, b)))
482     Ветка препроцессора — #else
483       Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
488       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
489         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
490         Ветка препроцессора — #else
491           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
492           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
492           Фрагмент с неоднозначным синтаксисом — i++)
493           Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT16_MAX : 0
497       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2101257"></a>

## simde_vtst_u32

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 507 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vtst_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 507–529

```
508 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
509   Возвращает vtst_u32(a, b)
510   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
511     Возвращает simde_vmvn_u32(simde_vceqz_u32(simde_vand_u32(a, b)))
512     Ветка препроцессора — #else
513       Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
518       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
519         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
520         Ветка препроцессора — #else
521           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
522           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
522           Фрагмент с неоднозначным синтаксисом — i++)
523           Записывает в r_.values[i] значение ((a_.values[i] & b_.values[i]) != 0) ? UINT32_MAX : 0
527       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2101258"></a>

## simde_vtst_u64

Source/ThirdParty/simde/include/simde/arm/neon/tst.h, строка 537 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vtst_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 537–559

```
538 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
539   Возвращает vtst_u64(a, b)
540   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
541     Возвращает simde_vceqz_u64(simde_vceqz_u64(simde_vand_u64(a, b)))
542     Ветка препроцессора — #else
543       Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
548       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
549         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values & b_.values) != 0)
550         Ветка препроцессора — #else
551           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
552           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
552           Фрагмент с неоднозначным синтаксисом — i++)
553           Записывает в r_.values[i] значение simde_vtstd_u64(a_.values[i], b_.values[i])
557       Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2101259"></a>

## simde_vuqaddb_s8

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 49 · function

```
simde_vuqaddb_s8(int8_t a,uint8_t b)
```

AST с фрагментами · строки 49–60

```
50 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
51   Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_GIT_4EC445B8)
52     Возвращает vuqaddb_s8(a, HEDLEY_STATIC_CAST(int8_t, b))
53     Ветка препроцессора — #else
54       Возвращает vuqaddb_s8(a, b)
56   Ветка препроцессора — #else
57     Объявляет — int16_t r_ = HEDLEY_STATIC_CAST(int16_t, a) + HEDLEY_STATIC_CAST(int16_t, b);
58     Возвращает (r_ < INT8_MIN) ? INT8_MIN : ((r_ > INT8_MAX) ? INT8_MAX : HEDLEY_STATIC_CAST(int8_t, r_))
```

<a id="sym-2101260"></a>

## simde_vuqaddh_s16

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vuqaddh_s16(int16_t a,uint16_t b)
```

AST с фрагментами · строки 68–79

```
69 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
70   Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_GIT_4EC445B8)
71     Возвращает vuqaddh_s16(a, HEDLEY_STATIC_CAST(int16_t, b))
72     Ветка препроцессора — #else
73       Возвращает vuqaddh_s16(a, b)
75   Ветка препроцессора — #else
76     Объявляет — int32_t r_ = HEDLEY_STATIC_CAST(int32_t, a) + HEDLEY_STATIC_CAST(int32_t, b);
77     Возвращает (r_ < INT16_MIN) ? INT16_MIN : ((r_ > INT16_MAX) ? INT16_MAX : HEDLEY_STATIC_CAST(int16_t, r_))
```

<a id="sym-2101261"></a>

## simde_vuqadds_s32

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vuqadds_s32(int32_t a,uint32_t b)
```

AST с фрагментами · строки 87–98

```
88 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
89   Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_GIT_4EC445B8)
90     Возвращает vuqadds_s32(a, HEDLEY_STATIC_CAST(int32_t, b))
91     Ветка препроцессора — #else
92       Возвращает vuqadds_s32(a, b)
94   Ветка препроцессора — #else
95     Объявляет — int64_t r_ = HEDLEY_STATIC_CAST(int64_t, a) + HEDLEY_STATIC_CAST(int64_t, b);
96     Возвращает (r_ < INT32_MIN) ? INT32_MIN : ((r_ > INT32_MAX) ? INT32_MAX : HEDLEY_STATIC_CAST(int32_t, r_))
```

<a id="sym-2101262"></a>

## simde_vuqaddd_s64

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 106 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vuqaddd_s64(int64_t a,uint64_t b)
```

AST с фрагментами · строки 106–135

```
107 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
108   Ветка препроцессора — #if defined(SIMDE_BUG_CLANG_GIT_4EC445B8)
109     Возвращает vuqaddd_s64(a, HEDLEY_STATIC_CAST(int64_t, b))
110     Ветка препроцессора — #else
111       Возвращает vuqaddd_s64(a, b)
113   Ветка препроцессора — #else
117     Объявляет — int64_t r;
119     Если (a < 0)
120       Объявляет — uint64_t na = HEDLEY_STATIC_CAST(uint64_t, -a);
121       Если (na > b)
122         Объявляет — uint64_t t = na - b;
123         Записывает в r значение (t > (HEDLEY_STATIC_CAST(uint64_t, INT64_MAX) + 1)) ? INT64_MIN : -HEDLEY_STATIC_CAST(int64_t, t)
124       Иначе
125         Объявляет — uint64_t t = b - na;
126         Записывает в r значение (t > (HEDLEY_STATIC_CAST(uint64_t, INT64_MAX) )) ? INT64_MAX : HEDLEY_STATIC_CAST(int64_t, t)
128     Иначе
129       Объявляет — uint64_t ua = HEDLEY_STATIC_CAST(uint64_t, a);
130       Записывает в r значение ((INT64_MAX - ua) < b) ? INT64_MAX : HEDLEY_STATIC_CAST(int64_t, ua + b)
133     Возвращает r
```

<a id="sym-2101263"></a>

## simde_vuqadd_s8

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vuqadd_s8(simde_int8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 143–159

```
144 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
145   Возвращает vuqadd_s8(a, b)
146   Ветка препроцессора — #else
147     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
150     Объявляет — simde_uint8x8_private b_ = simde_uint8x8_to_private(b);
152     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
153     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
153     Фрагмент с неоднозначным синтаксисом — i++)
154     Записывает в r_.values[i] значение simde_vuqaddb_s8(a_.values[i], b_.values[i])
157     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2101264"></a>

## simde_vuqadd_s16

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 167 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vuqadd_s16(simde_int16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 167–183

```
168 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
169   Возвращает vuqadd_s16(a, b)
170   Ветка препроцессора — #else
171     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
174     Объявляет — simde_uint16x4_private b_ = simde_uint16x4_to_private(b);
176     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
177     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
177     Фрагмент с неоднозначным синтаксисом — i++)
178     Записывает в r_.values[i] значение simde_vuqaddh_s16(a_.values[i], b_.values[i])
181     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2101265"></a>

## simde_vuqadd_s32

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vuqadd_s32(simde_int32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 191–207

```
192 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
193   Возвращает vuqadd_s32(a, b)
194   Ветка препроцессора — #else
195     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a);
198     Объявляет — simde_uint32x2_private b_ = simde_uint32x2_to_private(b);
200     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
201     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
201     Фрагмент с неоднозначным синтаксисом — i++)
202     Записывает в r_.values[i] значение simde_vuqadds_s32(a_.values[i], b_.values[i])
205     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2101266"></a>

## simde_vuqadd_s64

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 215 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vuqadd_s64(simde_int64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 215–231

```
216 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
217   Возвращает vuqadd_s64(a, b)
218   Ветка препроцессора — #else
219     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a);
222     Объявляет — simde_uint64x1_private b_ = simde_uint64x1_to_private(b);
224     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
225     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
225     Фрагмент с неоднозначным синтаксисом — i++)
226     Записывает в r_.values[i] значение simde_vuqaddd_s64(a_.values[i], b_.values[i])
229     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2101267"></a>

## simde_vuqaddq_s8

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 239 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vuqaddq_s8(simde_int8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 239–255

```
240 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
241   Возвращает vuqaddq_s8(a, b)
242   Ветка препроцессора — #else
243     Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
246     Объявляет — simde_uint8x16_private b_ = simde_uint8x16_to_private(b);
248     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
249     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
249     Фрагмент с неоднозначным синтаксисом — i++)
250     Записывает в r_.values[i] значение simde_vuqaddb_s8(a_.values[i], b_.values[i])
253     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2101268"></a>

## simde_vuqaddq_s16

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 263 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vuqaddq_s16(simde_int16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 263–279

```
264 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
265   Возвращает vuqaddq_s16(a, b)
266   Ветка препроцессора — #else
267     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
270     Объявляет — simde_uint16x8_private b_ = simde_uint16x8_to_private(b);
272     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
273     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
273     Фрагмент с неоднозначным синтаксисом — i++)
274     Записывает в r_.values[i] значение simde_vuqaddh_s16(a_.values[i], b_.values[i])
277     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2101269"></a>

## simde_vuqaddq_s32

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 287 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vuqaddq_s32(simde_int32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 287–303

```
288 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
289   Возвращает vuqaddq_s32(a, b)
290   Ветка препроцессора — #else
291     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a);
294     Объявляет — simde_uint32x4_private b_ = simde_uint32x4_to_private(b);
296     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
297     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
297     Фрагмент с неоднозначным синтаксисом — i++)
298     Записывает в r_.values[i] значение simde_vuqadds_s32(a_.values[i], b_.values[i])
301     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2101270"></a>

## simde_vuqaddq_s64

Source/ThirdParty/simde/include/simde/arm/neon/uqadd.h, строка 311 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vuqaddq_s64(simde_int64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 311–327

```
312 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
313   Возвращает vuqaddq_s64(a, b)
314   Ветка препроцессора — #else
315     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a);
318     Объявляет — simde_uint64x2_private b_ = simde_uint64x2_to_private(b);
320     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
321     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
321     Фрагмент с неоднозначным синтаксисом — i++)
322     Записывает в r_.values[i] значение simde_vuqaddd_s64(a_.values[i], b_.values[i])
325     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2101271"></a>

## simde_vuzp_f32

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 41 · function

```
simde_vuzp_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST · строки 41–48

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vuzp_f32(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde_float32x2x2_t r = { { simde_vuzp1_f32(a, b), simde_vuzp2_f32(a, b) } };
46     Возвращает r
```

<a id="sym-2101272"></a>

## simde_vuzp_s8

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8x2_t simde_vuzp_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 56–63

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
58   Возвращает vuzp_s8(a, b)
59   Ветка препроцессора — #else
60     Объявляет — simde_int8x8x2_t r = { { simde_vuzp1_s8(a, b), simde_vuzp2_s8(a, b) } };
61     Возвращает r
```

<a id="sym-2101273"></a>

## simde_vuzp_s16

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4x2_t simde_vuzp_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 71–78

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
73   Возвращает vuzp_s16(a, b)
74   Ветка препроцессора — #else
75     Объявляет — simde_int16x4x2_t r = { { simde_vuzp1_s16(a, b), simde_vuzp2_s16(a, b) } };
76     Возвращает r
```

<a id="sym-2101274"></a>

## simde_vuzp_s32

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2x2_t simde_vuzp_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 86–93

```
87 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
88   Возвращает vuzp_s32(a, b)
89   Ветка препроцессора — #else
90     Объявляет — simde_int32x2x2_t r = { { simde_vuzp1_s32(a, b), simde_vuzp2_s32(a, b) } };
91     Возвращает r
```

<a id="sym-2101275"></a>

## simde_vuzp_u8

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8x2_t simde_vuzp_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 101–108

```
102 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
103   Возвращает vuzp_u8(a, b)
104   Ветка препроцессора — #else
105     Объявляет — simde_uint8x8x2_t r = { { simde_vuzp1_u8(a, b), simde_vuzp2_u8(a, b) } };
106     Возвращает r
```

<a id="sym-2101276"></a>

## simde_vuzp_u16

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4x2_t simde_vuzp_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 116–123

```
117 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
118   Возвращает vuzp_u16(a, b)
119   Ветка препроцессора — #else
120     Объявляет — simde_uint16x4x2_t r = { { simde_vuzp1_u16(a, b), simde_vuzp2_u16(a, b) } };
121     Возвращает r
```

<a id="sym-2101277"></a>

## simde_vuzp_u32

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2x2_t simde_vuzp_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 131–138

```
132 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
133   Возвращает vuzp_u32(a, b)
134   Ветка препроцессора — #else
135     Объявляет — simde_uint32x2x2_t r = { { simde_vuzp1_u32(a, b), simde_vuzp2_u32(a, b) } };
136     Возвращает r
```

<a id="sym-2101278"></a>

## simde_vuzpq_f32

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 146 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4x2_t simde_vuzpq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST · строки 146–153

```
147 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
148   Возвращает vuzpq_f32(a, b)
149   Ветка препроцессора — #else
150     Объявляет — simde_float32x4x2_t r = { { simde_vuzp1q_f32(a, b), simde_vuzp2q_f32(a, b) } };
151     Возвращает r
```

<a id="sym-2101279"></a>

## simde_vuzpq_s8

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 161 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16x2_t simde_vuzpq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 161–168

```
162 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
163   Возвращает vuzpq_s8(a, b)
164   Ветка препроцессора — #else
165     Объявляет — simde_int8x16x2_t r = { { simde_vuzp1q_s8(a, b), simde_vuzp2q_s8(a, b) } };
166     Возвращает r
```

<a id="sym-2101280"></a>

## simde_vuzpq_s16

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 176 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8x2_t simde_vuzpq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 176–183

```
177 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
178   Возвращает vuzpq_s16(a, b)
179   Ветка препроцессора — #else
180     Объявляет — simde_int16x8x2_t r = { { simde_vuzp1q_s16(a, b), simde_vuzp2q_s16(a, b) } };
181     Возвращает r
```

<a id="sym-2101281"></a>

## simde_vuzpq_s32

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4x2_t simde_vuzpq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 191–198

```
192 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
193   Возвращает vuzpq_s32(a, b)
194   Ветка препроцессора — #else
195     Объявляет — simde_int32x4x2_t r = { { simde_vuzp1q_s32(a, b), simde_vuzp2q_s32(a, b) } };
196     Возвращает r
```

<a id="sym-2101282"></a>

## simde_vuzpq_u8

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16x2_t simde_vuzpq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 206–213

```
207 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
208   Возвращает vuzpq_u8(a, b)
209   Ветка препроцессора — #else
210     Объявляет — simde_uint8x16x2_t r = { { simde_vuzp1q_u8(a, b), simde_vuzp2q_u8(a, b) } };
211     Возвращает r
```

<a id="sym-2101283"></a>

## simde_vuzpq_u16

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 221 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8x2_t simde_vuzpq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 221–228

```
222 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
223   Возвращает vuzpq_u16(a, b)
224   Ветка препроцессора — #else
225     Объявляет — simde_uint16x8x2_t r = { { simde_vuzp1q_u16(a, b), simde_vuzp2q_u16(a, b) } };
226     Возвращает r
```

<a id="sym-2101284"></a>

## simde_vuzpq_u32

Source/ThirdParty/simde/include/simde/arm/neon/uzp.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4x2_t simde_vuzpq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 236–243

```
237 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
238   Возвращает vuzpq_u32(a, b)
239   Ветка препроцессора — #else
240     Объявляет — simde_uint32x4x2_t r = { { simde_vuzp1q_u32(a, b), simde_vuzp2q_u32(a, b) } };
241     Возвращает r
```

<a id="sym-2101285"></a>

## simde_vuzp1_f32

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 39 · function

```
simde_vuzp1_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 39–65

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Возвращает vuzp1_f32(a, b)
42   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43     Объявляет — float32x2x2_t t = vuzp_f32(a, b);
44     Возвращает t.val[0]
45     Ветка препроцессора — #else
46       Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
51       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
52         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 0, 2)
53         Ветка препроцессора — #else
54           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
55           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
56           Операция — i < halfway_point
56           Фрагмент с неоднозначным синтаксисом — i++)
57           Объявляет — const size_t idx = i << 1;
58           Записывает в r_.values[ i ] значение a_.values[idx]
59           Записывает в r_.values[i + halfway_point] значение b_.values[idx]
63       Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2101286"></a>

## simde_vuzp1_s8

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vuzp1_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 73–99

```
74 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
75   Возвращает vuzp1_s8(a, b)
76   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
77     Объявляет — int8x8x2_t t = vuzp_s8(a, b);
78     Возвращает t.val[0]
79     Ветка препроцессора — #else
80       Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
85       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
86         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.values, b_.values, 0, 2, 4, 6, 8, 10, 12, 14)
87         Ветка препроцессора — #else
88           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
89           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
90           Операция — i < halfway_point
90           Фрагмент с неоднозначным синтаксисом — i++)
91           Объявляет — const size_t idx = i << 1;
92           Записывает в r_.values[ i ] значение a_.values[idx]
93           Записывает в r_.values[i + halfway_point] значение b_.values[idx]
97       Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2101287"></a>

## simde_vuzp1_s16

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 107 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vuzp1_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 107–133

```
108 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
109   Возвращает vuzp1_s16(a, b)
110   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
111     Объявляет — int16x4x2_t t = vuzp_s16(a, b);
112     Возвращает t.val[0]
113     Ветка препроцессора — #else
114       Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
119       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
120         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.values, b_.values, 0, 2, 4, 6)
121         Ветка препроцессора — #else
122           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
123           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
124           Операция — i < halfway_point
124           Фрагмент с неоднозначным синтаксисом — i++)
125           Объявляет — const size_t idx = i << 1;
126           Записывает в r_.values[ i ] значение a_.values[idx]
127           Записывает в r_.values[i + halfway_point] значение b_.values[idx]
131       Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2101288"></a>

## simde_vuzp1_s32

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 141 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vuzp1_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 141–167

```
142 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
143   Возвращает vuzp1_s32(a, b)
144   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
145     Объявляет — int32x2x2_t t = vuzp_s32(a, b);
146     Возвращает t.val[0]
147     Ветка препроцессора — #else
148       Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
153       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
154         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 0, 2)
155         Ветка препроцессора — #else
156           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
157           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
158           Операция — i < halfway_point
158           Фрагмент с неоднозначным синтаксисом — i++)
159           Объявляет — const size_t idx = i << 1;
160           Записывает в r_.values[ i ] значение a_.values[idx]
161           Записывает в r_.values[i + halfway_point] значение b_.values[idx]
165       Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2101289"></a>

## simde_vuzp1_u8

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vuzp1_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 175–201

```
176 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
177   Возвращает vuzp1_u8(a, b)
178   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
179     Объявляет — uint8x8x2_t t = vuzp_u8(a, b);
180     Возвращает t.val[0]
181     Ветка препроцессора — #else
182       Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
187       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
188         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.values, b_.values, 0, 2, 4, 6, 8, 10, 12, 14)
189         Ветка препроцессора — #else
190           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
191           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
192           Операция — i < halfway_point
192           Фрагмент с неоднозначным синтаксисом — i++)
193           Объявляет — const size_t idx = i << 1;
194           Записывает в r_.values[ i ] значение a_.values[idx]
195           Записывает в r_.values[i + halfway_point] значение b_.values[idx]
199       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101290"></a>

## simde_vuzp1_u16

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 209 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vuzp1_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 209–235

```
210 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
211   Возвращает vuzp1_u16(a, b)
212   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
213     Объявляет — uint16x4x2_t t = vuzp_u16(a, b);
214     Возвращает t.val[0]
215     Ветка препроцессора — #else
216       Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
221       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
222         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.values, b_.values, 0, 2, 4, 6)
223         Ветка препроцессора — #else
224           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
225           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
226           Операция — i < halfway_point
226           Фрагмент с неоднозначным синтаксисом — i++)
227           Объявляет — const size_t idx = i << 1;
228           Записывает в r_.values[ i ] значение a_.values[idx]
229           Записывает в r_.values[i + halfway_point] значение b_.values[idx]
233       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2101291"></a>

## simde_vuzp1_u32

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 243 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vuzp1_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 243–269

```
244 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
245   Возвращает vuzp1_u32(a, b)
246   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
247     Объявляет — uint32x2x2_t t = vuzp_u32(a, b);
248     Возвращает t.val[0]
249     Ветка препроцессора — #else
250       Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
255       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
256         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 0, 2)
257         Ветка препроцессора — #else
258           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
259           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
260           Операция — i < halfway_point
260           Фрагмент с неоднозначным синтаксисом — i++)
261           Объявляет — const size_t idx = i << 1;
262           Записывает в r_.values[ i ] значение a_.values[idx]
263           Записывает в r_.values[i + halfway_point] значение b_.values[idx]
267       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2101292"></a>

## simde_vuzp1q_f32

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 277 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vuzp1q_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 277–307

```
278 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
279   Возвращает vuzp1q_f32(a, b)
280   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
281     Объявляет — float32x4x2_t t = vuzpq_f32(a, b);
282     Возвращает t.val[0]
283     Ветка препроцессора — #else
284       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
289       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
290         Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 0, 2, 4, 6)
291         Ветка препроцессора — #elif defined(SIMDE_X86_SSE_NATIVE)
292           Записывает в r_.m128 значение _mm_shuffle_ps(a_.m128, b_.m128, 0x88)
293           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
294             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 0, 2, 4, 6)
295             Ветка препроцессора — #else
296               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
297               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
298               Операция — i < halfway_point
298               Фрагмент с неоднозначным синтаксисом — i++)
299               Объявляет — const size_t idx = i << 1;
300               Записывает в r_.values[ i ] значение a_.values[idx]
301               Записывает в r_.values[i + halfway_point] значение b_.values[idx]
305       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2101293"></a>

## simde_vuzp1q_f64

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 315 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vuzp1q_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 315–342

```
316 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
317   Возвращает vuzp1q_f64(a, b)
318   Ветка препроцессора — #else
319     Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
324     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
325       Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 0, 2)
326       Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
327         Записывает в r_.m128d значение _mm_castps_pd(_mm_movelh_ps(_mm_castpd_ps(a_.m128d), _mm_castpd_ps(b_.m128d)))
328         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
329           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 0, 2)
330           Ветка препроцессора — #else
331             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
332             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
333             Операция — i < halfway_point
333             Фрагмент с неоднозначным синтаксисом — i++)
334             Объявляет — const size_t idx = i << 1;
335             Записывает в r_.values[ i ] значение a_.values[idx]
336             Записывает в r_.values[i + halfway_point] значение b_.values[idx]
340     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2101294"></a>

## simde_vuzp1q_s8

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 350 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vuzp1q_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 350–378

```
351 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
352   Возвращает vuzp1q_s8(a, b)
353   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
354     Объявляет — int8x16x2_t t = vuzpq_s8(a, b);
355     Возвращает t.val[0]
356     Ветка препроцессора — #else
357       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
362       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
363         Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, b_.v128, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30)
364         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
365           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, b_.values, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30)
366           Ветка препроцессора — #else
367             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
368             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
369             Операция — i < halfway_point
369             Фрагмент с неоднозначным синтаксисом — i++)
370             Объявляет — const size_t idx = i << 1;
371             Записывает в r_.values[ i ] значение a_.values[idx]
372             Записывает в r_.values[i + halfway_point] значение b_.values[idx]
376       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2101295"></a>

## simde_vuzp1q_s16

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 386 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vuzp1q_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 386–414

```
387 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
388   Возвращает vuzp1q_s16(a, b)
389   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
390     Объявляет — int16x8x2_t t = vuzpq_s16(a, b);
391     Возвращает t.val[0]
392     Ветка препроцессора — #else
393       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
398       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
399         Записывает в r_.v128 значение wasm_i16x8_shuffle(a_.v128, b_.v128, 0, 2, 4, 6, 8, 10, 12, 14)
400         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
401           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, b_.values, 0, 2, 4, 6, 8, 10, 12, 14)
402           Ветка препроцессора — #else
403             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
404             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
405             Операция — i < halfway_point
405             Фрагмент с неоднозначным синтаксисом — i++)
406             Объявляет — const size_t idx = i << 1;
407             Записывает в r_.values[ i ] значение a_.values[idx]
408             Записывает в r_.values[i + halfway_point] значение b_.values[idx]
412       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2101296"></a>

## simde_vuzp1q_s32

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 422 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vuzp1q_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 422–452

```
423 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
424   Возвращает vuzp1q_s32(a, b)
425   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
426     Объявляет — int32x4x2_t t = vuzpq_s32(a, b);
427     Возвращает t.val[0]
428     Ветка препроцессора — #else
429       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
434       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
435         Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 0, 2, 4, 6)
436         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
437           Записывает в r_.m128i значение _mm_castps_si128(_mm_shuffle_ps(_mm_castsi128_ps(a_.m128i), _mm_castsi128_ps(b_.m128i), 0x88))
438           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
439             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 0, 2, 4, 6)
440             Ветка препроцессора — #else
441               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
442               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
443               Операция — i < halfway_point
443               Фрагмент с неоднозначным синтаксисом — i++)
444               Объявляет — const size_t idx = i << 1;
445               Записывает в r_.values[ i ] значение a_.values[idx]
446               Записывает в r_.values[i + halfway_point] значение b_.values[idx]
450       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2101297"></a>

## simde_vuzp1q_s64

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 460 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vuzp1q_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 460–487

```
461 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
462   Возвращает vuzp1q_s64(a, b)
463   Ветка препроцессора — #else
464     Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
469     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
470       Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 0, 2)
471       Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
472         Записывает в r_.m128i значение _mm_castps_si128(_mm_movelh_ps(_mm_castsi128_ps(a_.m128i), _mm_castsi128_ps(b_.m128i)))
473         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
474           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 0, 2)
475           Ветка препроцессора — #else
476             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
477             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
478             Операция — i < halfway_point
478             Фрагмент с неоднозначным синтаксисом — i++)
479             Объявляет — const size_t idx = i << 1;
480             Записывает в r_.values[ i ] значение a_.values[idx]
481             Записывает в r_.values[i + halfway_point] значение b_.values[idx]
485     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2101298"></a>

## simde_vuzp1q_u8

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 496 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vuzp1q_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 496–524

```
497 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
498   Возвращает vuzp1q_u8(a, b)
499   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
500     Объявляет — uint8x16x2_t t = vuzpq_u8(a, b);
501     Возвращает t.val[0]
502     Ветка препроцессора — #else
503       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
508       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
509         Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, b_.v128, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30)
510         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
511           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, b_.values, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30)
512           Ветка препроцессора — #else
513             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
514             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
515             Операция — i < halfway_point
515             Фрагмент с неоднозначным синтаксисом — i++)
516             Объявляет — const size_t idx = i << 1;
517             Записывает в r_.values[ i ] значение a_.values[idx]
518             Записывает в r_.values[i + halfway_point] значение b_.values[idx]
522       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2101299"></a>

## simde_vuzp1q_u16

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 532 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vuzp1q_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 532–560

```
533 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
534   Возвращает vuzp1q_u16(a, b)
535   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
536     Объявляет — uint16x8x2_t t = vuzpq_u16(a, b);
537     Возвращает t.val[0]
538     Ветка препроцессора — #else
539       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
544       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
545         Записывает в r_.v128 значение wasm_i16x8_shuffle(a_.v128, b_.v128, 0, 2, 4, 6, 8, 10, 12, 14)
546         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
547           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, b_.values, 0, 2, 4, 6, 8, 10, 12, 14)
548           Ветка препроцессора — #else
549             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
550             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
551             Операция — i < halfway_point
551             Фрагмент с неоднозначным синтаксисом — i++)
552             Объявляет — const size_t idx = i << 1;
553             Записывает в r_.values[ i ] значение a_.values[idx]
554             Записывает в r_.values[i + halfway_point] значение b_.values[idx]
558       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2101300"></a>

## simde_vuzp1q_u32

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 568 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vuzp1q_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 568–598

```
569 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
570   Возвращает vuzp1q_u32(a, b)
571   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
572     Объявляет — uint32x4x2_t t = vuzpq_u32(a, b);
573     Возвращает t.val[0]
574     Ветка препроцессора — #else
575       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
580       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
581         Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 0, 2, 4, 6)
582         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
583           Записывает в r_.m128i значение _mm_castps_si128(_mm_shuffle_ps(_mm_castsi128_ps(a_.m128i), _mm_castsi128_ps(b_.m128i), 0x88))
584           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
585             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 0, 2, 4, 6)
586             Ветка препроцессора — #else
587               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
588               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
589               Операция — i < halfway_point
589               Фрагмент с неоднозначным синтаксисом — i++)
590               Объявляет — const size_t idx = i << 1;
591               Записывает в r_.values[ i ] значение a_.values[idx]
592               Записывает в r_.values[i + halfway_point] значение b_.values[idx]
596       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2101301"></a>

## simde_vuzp1q_u64

Source/ThirdParty/simde/include/simde/arm/neon/uzp1.h, строка 606 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vuzp1q_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 606–634

```
607 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
608   Возвращает vuzp1q_u64(a, b)
609   Ветка препроцессора — #else
610     Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
615     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
616       Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 0, 2)
617       Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
619         Записывает в r_.m128i значение _mm_castps_si128(_mm_movelh_ps(_mm_castsi128_ps(a_.m128i), _mm_castsi128_ps(b_.m128i)))
620         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
621           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 0, 2)
622           Ветка препроцессора — #else
623             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
624             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
625             Операция — i < halfway_point
625             Фрагмент с неоднозначным синтаксисом — i++)
626             Объявляет — const size_t idx = i << 1;
627             Записывает в r_.values[ i ] значение a_.values[idx]
628             Записывает в r_.values[i + halfway_point] значение b_.values[idx]
632     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101302"></a>

## simde_vuzp2_f32

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 39 · function

```
simde_vuzp2_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 39–65

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Возвращает vuzp2_f32(a, b)
42   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43     Объявляет — float32x2x2_t t = vuzp_f32(a, b);
44     Возвращает t.val[1]
45     Ветка препроцессора — #else
46       Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
51       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
52         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 1, 3)
53         Ветка препроцессора — #else
54           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
55           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
56           Операция — i < halfway_point
56           Фрагмент с неоднозначным синтаксисом — i++)
57           Объявляет — const size_t idx = i << 1;
58           Записывает в r_.values[ i ] значение a_.values[idx | 1]
59           Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
63       Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2101303"></a>

## simde_vuzp2_s8

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vuzp2_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 73–99

```
74 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
75   Возвращает vuzp2_s8(a, b)
76   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
77     Объявляет — int8x8x2_t t = vuzp_s8(a, b);
78     Возвращает t.val[1]
79     Ветка препроцессора — #else
80       Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
85       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
86         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.values, b_.values, 1, 3, 5, 7, 9, 11, 13, 15)
87         Ветка препроцессора — #else
88           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
89           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
90           Операция — i < halfway_point
90           Фрагмент с неоднозначным синтаксисом — i++)
91           Объявляет — const size_t idx = i << 1;
92           Записывает в r_.values[ i ] значение a_.values[idx | 1]
93           Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
97       Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2101304"></a>

## simde_vuzp2_s16

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 107 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vuzp2_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 107–133

```
108 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
109   Возвращает vuzp2_s16(a, b)
110   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
111     Объявляет — int16x4x2_t t = vuzp_s16(a, b);
112     Возвращает t.val[1]
113     Ветка препроцессора — #else
114       Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
119       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
120         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.values, b_.values, 1, 3, 5, 7)
121         Ветка препроцессора — #else
122           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
123           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
124           Операция — i < halfway_point
124           Фрагмент с неоднозначным синтаксисом — i++)
125           Объявляет — const size_t idx = i << 1;
126           Записывает в r_.values[ i ] значение a_.values[idx | 1]
127           Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
131       Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2101305"></a>

## simde_vuzp2_s32

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 141 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vuzp2_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 141–167

```
142 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
143   Возвращает vuzp2_s32(a, b)
144   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
145     Объявляет — int32x2x2_t t = vuzp_s32(a, b);
146     Возвращает t.val[1]
147     Ветка препроцессора — #else
148       Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
153       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
154         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 1, 3)
155         Ветка препроцессора — #else
156           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
157           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
158           Операция — i < halfway_point
158           Фрагмент с неоднозначным синтаксисом — i++)
159           Объявляет — const size_t idx = i << 1;
160           Записывает в r_.values[ i ] значение a_.values[idx | 1]
161           Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
165       Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2101306"></a>

## simde_vuzp2_u8

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vuzp2_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 175–201

```
176 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
177   Возвращает vuzp2_u8(a, b)
178   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
179     Объявляет — uint8x8x2_t t = vuzp_u8(a, b);
180     Возвращает t.val[1]
181     Ветка препроцессора — #else
182       Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
187       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
188         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.values, b_.values, 1, 3, 5, 7, 9, 11, 13, 15)
189         Ветка препроцессора — #else
190           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
191           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
192           Операция — i < halfway_point
192           Фрагмент с неоднозначным синтаксисом — i++)
193           Объявляет — const size_t idx = i << 1;
194           Записывает в r_.values[ i ] значение a_.values[idx | 1]
195           Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
199       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101307"></a>

## simde_vuzp2_u16

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 209 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vuzp2_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 209–235

```
210 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
211   Возвращает vuzp2_u16(a, b)
212   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
213     Объявляет — uint16x4x2_t t = vuzp_u16(a, b);
214     Возвращает t.val[1]
215     Ветка препроцессора — #else
216       Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
221       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
222         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.values, b_.values, 1, 3, 5, 7)
223         Ветка препроцессора — #else
224           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
225           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
226           Операция — i < halfway_point
226           Фрагмент с неоднозначным синтаксисом — i++)
227           Объявляет — const size_t idx = i << 1;
228           Записывает в r_.values[ i ] значение a_.values[idx | 1]
229           Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
233       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2101308"></a>

## simde_vuzp2_u32

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 243 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vuzp2_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 243–269

```
244 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
245   Возвращает vuzp2_u32(a, b)
246   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
247     Объявляет — uint32x2x2_t t = vuzp_u32(a, b);
248     Возвращает t.val[1]
249     Ветка препроцессора — #else
250       Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
255       Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
256         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 1, 3)
257         Ветка препроцессора — #else
258           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
259           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
260           Операция — i < halfway_point
260           Фрагмент с неоднозначным синтаксисом — i++)
261           Объявляет — const size_t idx = i << 1;
262           Записывает в r_.values[ i ] значение a_.values[idx | 1]
263           Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
267       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2101309"></a>

## simde_vuzp2q_f32

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 277 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vuzp2q_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 277–307

```
278 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
279   Возвращает vuzp2q_f32(a, b)
280   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
281     Объявляет — float32x4x2_t t = vuzpq_f32(a, b);
282     Возвращает t.val[1]
283     Ветка препроцессора — #else
284       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
289       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
290         Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 1, 3, 5, 7)
291         Ветка препроцессора — #elif defined(SIMDE_X86_SSE_NATIVE)
292           Записывает в r_.m128 значение _mm_shuffle_ps(a_.m128, b_.m128, 0xdd)
293           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
294             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 1, 3, 5, 7)
295             Ветка препроцессора — #else
296               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
297               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
298               Операция — i < halfway_point
298               Фрагмент с неоднозначным синтаксисом — i++)
299               Объявляет — const size_t idx = i << 1;
300               Записывает в r_.values[ i ] значение a_.values[idx | 1]
301               Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
305       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2101310"></a>

## simde_vuzp2q_f64

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 315 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vuzp2q_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 315–344

```
316 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
317   Возвращает vuzp2q_f64(a, b)
318   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
319     Возвращает vec_mergel(a, b)
320     Ветка препроцессора — #else
321       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
326       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
327         Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 1, 3)
328         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
329           Записывает в r_.m128d значение _mm_unpackhi_pd(a_.m128d, b_.m128d)
330           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
331             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 1, 3)
332             Ветка препроцессора — #else
333               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
334               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
335               Операция — i < halfway_point
335               Фрагмент с неоднозначным синтаксисом — i++)
336               Объявляет — const size_t idx = i << 1;
337               Записывает в r_.values[ i ] значение a_.values[idx | 1]
338               Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
342       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2101311"></a>

## simde_vuzp2q_s8

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 352 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vuzp2q_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 352–380

```
353 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
354   Возвращает vuzp2q_s8(a, b)
355   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
356     Объявляет — int8x16x2_t t = vuzpq_s8(a, b);
357     Возвращает t.val[1]
358     Ветка препроцессора — #else
359       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
364       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
365         Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, b_.v128, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31)
366         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
367           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, b_.values, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31)
368           Ветка препроцессора — #else
369             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
370             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
371             Операция — i < halfway_point
371             Фрагмент с неоднозначным синтаксисом — i++)
372             Объявляет — const size_t idx = i << 1;
373             Записывает в r_.values[ i ] значение a_.values[idx | 1]
374             Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
378       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2101312"></a>

## simde_vuzp2q_s16

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 388 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vuzp2q_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 388–416

```
389 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
390   Возвращает vuzp2q_s16(a, b)
391   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
392     Объявляет — int16x8x2_t t = vuzpq_s16(a, b);
393     Возвращает t.val[1]
394     Ветка препроцессора — #else
395       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
400       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
401         Записывает в r_.v128 значение wasm_i16x8_shuffle(a_.v128, b_.v128, 1, 3, 5, 7, 9, 11, 13, 15)
402         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
403           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, b_.values, 1, 3, 5, 7, 9, 11, 13, 15)
404           Ветка препроцессора — #else
405             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
406             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
407             Операция — i < halfway_point
407             Фрагмент с неоднозначным синтаксисом — i++)
408             Объявляет — const size_t idx = i << 1;
409             Записывает в r_.values[ i ] значение a_.values[idx | 1]
410             Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
414       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2101313"></a>

## simde_vuzp2q_s32

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 424 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vuzp2q_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 424–454

```
425 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
426   Возвращает vuzp2q_s32(a, b)
427   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
428     Объявляет — int32x4x2_t t = vuzpq_s32(a, b);
429     Возвращает t.val[1]
430     Ветка препроцессора — #else
431       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
436       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
437         Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 1, 3, 5, 7)
438         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
439           Записывает в r_.m128i значение _mm_castps_si128(_mm_shuffle_ps(_mm_castsi128_ps(a_.m128i), _mm_castsi128_ps(b_.m128i), 0xdd))
440           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
441             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 1, 3, 5, 7)
442             Ветка препроцессора — #else
443               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
444               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
445               Операция — i < halfway_point
445               Фрагмент с неоднозначным синтаксисом — i++)
446               Объявляет — const size_t idx = i << 1;
447               Записывает в r_.values[ i ] значение a_.values[idx | 1]
448               Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
452       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2101314"></a>

## simde_vuzp2q_s64

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 462 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vuzp2q_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 462–491

```
463 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
464   Возвращает vuzp2q_s64(a, b)
465   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
466     Возвращает vec_mergel(a, b)
467     Ветка препроцессора — #else
468       Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
473       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
474         Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 1, 3)
475         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
476           Записывает в r_.m128i значение _mm_unpackhi_epi64(a_.m128i, b_.m128i)
477           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
478             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 1, 3)
479             Ветка препроцессора — #else
480               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
481               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
482               Операция — i < halfway_point
482               Фрагмент с неоднозначным синтаксисом — i++)
483               Объявляет — const size_t idx = i << 1;
484               Записывает в r_.values[ i ] значение a_.values[idx | 1]
485               Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
489       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2101315"></a>

## simde_vuzp2q_u8

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 499 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vuzp2q_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 499–527

```
500 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
501   Возвращает vuzp2q_u8(a, b)
502   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
503     Объявляет — uint8x16x2_t t = vuzpq_u8(a, b);
504     Возвращает t.val[1]
505     Ветка препроцессора — #else
506       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
511       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
512         Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, b_.v128, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31)
513         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
514           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, b_.values, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31)
515           Ветка препроцессора — #else
516             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
517             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
518             Операция — i < halfway_point
518             Фрагмент с неоднозначным синтаксисом — i++)
519             Объявляет — const size_t idx = i << 1;
520             Записывает в r_.values[ i ] значение a_.values[idx | 1]
521             Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
525       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2101316"></a>

## simde_vuzp2q_u16

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 535 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vuzp2q_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 535–563

```
536 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
537   Возвращает vuzp2q_u16(a, b)
538   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
539     Объявляет — uint16x8x2_t t = vuzpq_u16(a, b);
540     Возвращает t.val[1]
541     Ветка препроцессора — #else
542       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
547       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
548         Записывает в r_.v128 значение wasm_i16x8_shuffle(a_.v128, b_.v128, 1, 3, 5, 7, 9, 11, 13, 15)
549         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
550           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, b_.values, 1, 3, 5, 7, 9, 11, 13, 15)
551           Ветка препроцессора — #else
552             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
553             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
554             Операция — i < halfway_point
554             Фрагмент с неоднозначным синтаксисом — i++)
555             Объявляет — const size_t idx = i << 1;
556             Записывает в r_.values[ i ] значение a_.values[idx | 1]
557             Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
561       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2101317"></a>

## simde_vuzp2q_u32

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 571 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vuzp2q_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 571–601

```
572 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
573   Возвращает vuzp2q_u32(a, b)
574   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
575     Объявляет — uint32x4x2_t t = vuzpq_u32(a, b);
576     Возвращает t.val[1]
577     Ветка препроцессора — #else
578       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
583       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
584         Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 1, 3, 5, 7)
585         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
586           Записывает в r_.m128i значение _mm_castps_si128(_mm_shuffle_ps(_mm_castsi128_ps(a_.m128i), _mm_castsi128_ps(b_.m128i), 0xdd))
587           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
588             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 1, 3, 5, 7)
589             Ветка препроцессора — #else
590               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
591               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
592               Операция — i < halfway_point
592               Фрагмент с неоднозначным синтаксисом — i++)
593               Объявляет — const size_t idx = i << 1;
594               Записывает в r_.values[ i ] значение a_.values[idx | 1]
595               Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
599       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2101318"></a>

## simde_vuzp2q_u64

Source/ThirdParty/simde/include/simde/arm/neon/uzp2.h, строка 609 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vuzp2q_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 609–638

```
610 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
611   Возвращает vuzp2q_u64(a, b)
612   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
613     Возвращает vec_mergel(a, b)
614     Ветка препроцессора — #else
615       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
620       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
621         Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 1, 3)
622         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
623           Записывает в r_.m128i значение _mm_unpackhi_epi64(a_.m128i, b_.m128i)
624           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
625             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 1, 3)
626             Ветка препроцессора — #else
627               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
628               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
629               Операция — i < halfway_point
629               Фрагмент с неоднозначным синтаксисом — i++)
630               Объявляет — const size_t idx = i << 1;
631               Записывает в r_.values[ i ] значение a_.values[idx | 1]
632               Записывает в r_.values[i + halfway_point] значение b_.values[idx | 1]
636       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101319"></a>

## simde_vxarq_u64

Source/ThirdParty/simde/include/simde/arm/neon/xar.h, строка 39 · function

```
simde_vxarq_u64(simde_uint64x2_t a,simde_uint64x2_t b,const int d)
```

Границы Ctags с фрагментами · строки 39–51

```
41 Объявляет — simde_uint64x2_private r_, t = simde_uint64x2_to_private(simde_veorq_u64(a,b));
45 Объявляет — SIMDE_VECTORIZE for (size_t i=0 ;
46 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
46 Фрагмент с неоднозначным синтаксисом — i++)
47 Записывает в r_.values[i] значение ((t.values[i] >> d) | (t.values[i] << (64 - d)))
50 Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101320"></a>

## simde_vzip_f32

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 41 · function

```
simde_vzip_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST · строки 41–48

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vzip_f32(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde_float32x2x2_t r = { { simde_vzip1_f32(a, b), simde_vzip2_f32(a, b) } };
46     Возвращает r
```

<a id="sym-2101321"></a>

## simde_vzip_s8

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8x2_t simde_vzip_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 56–63

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
58   Возвращает vzip_s8(a, b)
59   Ветка препроцессора — #else
60     Объявляет — simde_int8x8x2_t r = { { simde_vzip1_s8(a, b), simde_vzip2_s8(a, b) } };
61     Возвращает r
```

<a id="sym-2101322"></a>

## simde_vzip_s16

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4x2_t simde_vzip_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 71–78

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
73   Возвращает vzip_s16(a, b)
74   Ветка препроцессора — #else
75     Объявляет — simde_int16x4x2_t r = { { simde_vzip1_s16(a, b), simde_vzip2_s16(a, b) } };
76     Возвращает r
```

<a id="sym-2101323"></a>

## simde_vzip_s32

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2x2_t simde_vzip_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 86–93

```
87 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
88   Возвращает vzip_s32(a, b)
89   Ветка препроцессора — #else
90     Объявляет — simde_int32x2x2_t r = { { simde_vzip1_s32(a, b), simde_vzip2_s32(a, b) } };
91     Возвращает r
```

<a id="sym-2101324"></a>

## simde_vzip_u8

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8x2_t simde_vzip_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 101–108

```
102 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
103   Возвращает vzip_u8(a, b)
104   Ветка препроцессора — #else
105     Объявляет — simde_uint8x8x2_t r = { { simde_vzip1_u8(a, b), simde_vzip2_u8(a, b) } };
106     Возвращает r
```

<a id="sym-2101325"></a>

## simde_vzip_u16

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4x2_t simde_vzip_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 116–123

```
117 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
118   Возвращает vzip_u16(a, b)
119   Ветка препроцессора — #else
120     Объявляет — simde_uint16x4x2_t r = { { simde_vzip1_u16(a, b), simde_vzip2_u16(a, b) } };
121     Возвращает r
```

<a id="sym-2101326"></a>

## simde_vzip_u32

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2x2_t simde_vzip_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 131–138

```
132 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
133   Возвращает vzip_u32(a, b)
134   Ветка препроцессора — #else
135     Объявляет — simde_uint32x2x2_t r = { { simde_vzip1_u32(a, b), simde_vzip2_u32(a, b) } };
136     Возвращает r
```

<a id="sym-2101327"></a>

## simde_vzipq_f32

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 146 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4x2_t simde_vzipq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST · строки 146–153

```
147 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
148   Возвращает vzipq_f32(a, b)
149   Ветка препроцессора — #else
150     Объявляет — simde_float32x4x2_t r = { { simde_vzip1q_f32(a, b), simde_vzip2q_f32(a, b) } };
151     Возвращает r
```

<a id="sym-2101328"></a>

## simde_vzipq_s8

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 161 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16x2_t simde_vzipq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 161–168

```
162 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
163   Возвращает vzipq_s8(a, b)
164   Ветка препроцессора — #else
165     Объявляет — simde_int8x16x2_t r = { { simde_vzip1q_s8(a, b), simde_vzip2q_s8(a, b) } };
166     Возвращает r
```

<a id="sym-2101329"></a>

## simde_vzipq_s16

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 176 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8x2_t simde_vzipq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 176–183

```
177 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
178   Возвращает vzipq_s16(a, b)
179   Ветка препроцессора — #else
180     Объявляет — simde_int16x8x2_t r = { { simde_vzip1q_s16(a, b), simde_vzip2q_s16(a, b) } };
181     Возвращает r
```

<a id="sym-2101330"></a>

## simde_vzipq_s32

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4x2_t simde_vzipq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 191–198

```
192 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
193   Возвращает vzipq_s32(a, b)
194   Ветка препроцессора — #else
195     Объявляет — simde_int32x4x2_t r = { { simde_vzip1q_s32(a, b), simde_vzip2q_s32(a, b) } };
196     Возвращает r
```

<a id="sym-2101331"></a>

## simde_vzipq_u8

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16x2_t simde_vzipq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 206–213

```
207 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
208   Возвращает vzipq_u8(a, b)
209   Ветка препроцессора — #else
210     Объявляет — simde_uint8x16x2_t r = { { simde_vzip1q_u8(a, b), simde_vzip2q_u8(a, b) } };
211     Возвращает r
```

<a id="sym-2101332"></a>

## simde_vzipq_u16

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 221 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8x2_t simde_vzipq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 221–228

```
222 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
223   Возвращает vzipq_u16(a, b)
224   Ветка препроцессора — #else
225     Объявляет — simde_uint16x8x2_t r = { { simde_vzip1q_u16(a, b), simde_vzip2q_u16(a, b) } };
226     Возвращает r
```

<a id="sym-2101333"></a>

## simde_vzipq_u32

Source/ThirdParty/simde/include/simde/arm/neon/zip.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4x2_t simde_vzipq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 236–243

```
237 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
238   Возвращает vzipq_u32(a, b)
239   Ветка препроцессора — #else
240     Объявляет — simde_uint32x4x2_t r = { { simde_vzip1q_u32(a, b), simde_vzip2q_u32(a, b) } };
241     Возвращает r
```

<a id="sym-2101334"></a>

## simde_vzip1_f32

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 39 · function

```
simde_vzip1_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 39–66

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Возвращает vzip1_f32(a, b)
42   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43     Объявляет — float32x2x2_t tmp = vzip_f32(a, b);
44     Возвращает tmp.val[0]
45     Ветка препроцессора — #else
46       Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
51       Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
52         Записывает в r_.m64 значение _mm_unpacklo_pi32(a_.m64, b_.m64)
53         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
54           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 0, 2)
55           Ветка препроцессора — #else
56             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
57             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
58             Операция — i < halfway_point
58             Фрагмент с неоднозначным синтаксисом — i++)
59             Записывает в r_.values[2 * i ] значение a_.values[i]
60             Записывает в r_.values[2 * i + 1] значение b_.values[i]
64       Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2101335"></a>

## simde_vzip1_s8

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vzip1_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 74–101

```
75 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
76   Возвращает vzip1_s8(a, b)
77   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
78     Объявляет — int8x8x2_t tmp = vzip_s8(a, b);
79     Возвращает tmp.val[0]
80     Ветка препроцессора — #else
81       Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
86       Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
87         Записывает в r_.m64 значение _mm_unpacklo_pi8(a_.m64, b_.m64)
88         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
89           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.values, b_.values, 0, 8, 1, 9, 2, 10, 3, 11)
90           Ветка препроцессора — #else
91             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
92             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
93             Операция — i < halfway_point
93             Фрагмент с неоднозначным синтаксисом — i++)
94             Записывает в r_.values[2 * i ] значение a_.values[i]
95             Записывает в r_.values[2 * i + 1] значение b_.values[i]
99       Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2101336"></a>

## simde_vzip1_s16

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vzip1_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 109–136

```
110 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
111   Возвращает vzip1_s16(a, b)
112   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
113     Объявляет — int16x4x2_t tmp = vzip_s16(a, b);
114     Возвращает tmp.val[0]
115     Ветка препроцессора — #else
116       Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
121       Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
122         Записывает в r_.m64 значение _mm_unpacklo_pi16(a_.m64, b_.m64)
123         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
124           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.values, b_.values, 0, 4, 1, 5)
125           Ветка препроцессора — #else
126             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
127             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
128             Операция — i < halfway_point
128             Фрагмент с неоднозначным синтаксисом — i++)
129             Записывает в r_.values[2 * i ] значение a_.values[i]
130             Записывает в r_.values[2 * i + 1] значение b_.values[i]
134       Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2101337"></a>

## simde_vzip1_s32

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 144 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vzip1_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 144–171

```
145 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
146   Возвращает vzip1_s32(a, b)
147   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
148     Объявляет — int32x2x2_t tmp = vzip_s32(a, b);
149     Возвращает tmp.val[0]
150     Ветка препроцессора — #else
151       Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
156       Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
157         Записывает в r_.m64 значение _mm_unpacklo_pi32(a_.m64, b_.m64)
158         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
159           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 0, 2)
160           Ветка препроцессора — #else
161             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
162             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
163             Операция — i < halfway_point
163             Фрагмент с неоднозначным синтаксисом — i++)
164             Записывает в r_.values[2 * i ] значение a_.values[i]
165             Записывает в r_.values[2 * i + 1] значение b_.values[i]
169       Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2101338"></a>

## simde_vzip1_u8

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 179 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vzip1_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 179–206

```
180 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
181   Возвращает vzip1_u8(a, b)
182   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
183     Объявляет — uint8x8x2_t tmp = vzip_u8(a, b);
184     Возвращает tmp.val[0]
185     Ветка препроцессора — #else
186       Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
191       Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
192         Записывает в r_.m64 значение _mm_unpacklo_pi8(a_.m64, b_.m64)
193         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
194           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.values, b_.values, 0, 8, 1, 9, 2, 10, 3, 11)
195           Ветка препроцессора — #else
196             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
197             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
198             Операция — i < halfway_point
198             Фрагмент с неоднозначным синтаксисом — i++)
199             Записывает в r_.values[2 * i ] значение a_.values[i]
200             Записывает в r_.values[2 * i + 1] значение b_.values[i]
204       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101339"></a>

## simde_vzip1_u16

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 214 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vzip1_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 214–241

```
215 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
216   Возвращает vzip1_u16(a, b)
217   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
218     Объявляет — uint16x4x2_t tmp = vzip_u16(a, b);
219     Возвращает tmp.val[0]
220     Ветка препроцессора — #else
221       Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
226       Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
227         Записывает в r_.m64 значение _mm_unpacklo_pi16(a_.m64, b_.m64)
228         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
229           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.values, b_.values, 0, 4, 1, 5)
230           Ветка препроцессора — #else
231             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
232             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
233             Операция — i < halfway_point
233             Фрагмент с неоднозначным синтаксисом — i++)
234             Записывает в r_.values[2 * i ] значение a_.values[i]
235             Записывает в r_.values[2 * i + 1] значение b_.values[i]
239       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2101340"></a>

## simde_vzip1_u32

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 249 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vzip1_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 249–276

```
250 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
251   Возвращает vzip1_u32(a, b)
252   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
253     Объявляет — uint32x2x2_t tmp = vzip_u32(a, b);
254     Возвращает tmp.val[0]
255     Ветка препроцессора — #else
256       Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
261       Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
262         Записывает в r_.m64 значение _mm_unpacklo_pi32(a_.m64, b_.m64)
263         Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
264           Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 0, 2)
265           Ветка препроцессора — #else
266             Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
267             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
268             Операция — i < halfway_point
268             Фрагмент с неоднозначным синтаксисом — i++)
269             Записывает в r_.values[2 * i ] значение a_.values[i]
270             Записывает в r_.values[2 * i + 1] значение b_.values[i]
274       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2101341"></a>

## simde_vzip1q_f32

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 284 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vzip1q_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 284–315

```
285 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
286   Возвращает vzip1q_f32(a, b)
287   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
288     Объявляет — float32x2x2_t tmp = vzip_f32(vget_low_f32(a), vget_low_f32(b));
289     Возвращает vcombine_f32(tmp.val[0], tmp.val[1])
290     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
291       Возвращает vec_mergeh(a, b)
292       Ветка препроцессора — #else
293         Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
298         Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
299           Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 0, 4, 1, 5)
300           Ветка препроцессора — #elif defined(SIMDE_X86_SSE_NATIVE)
301             Записывает в r_.m128 значение _mm_unpacklo_ps(a_.m128, b_.m128)
302             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
303               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 0, 4, 1, 5)
304               Ветка препроцессора — #else
305                 Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
306                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
307                 Операция — i < halfway_point
307                 Фрагмент с неоднозначным синтаксисом — i++)
308                 Записывает в r_.values[2 * i ] значение a_.values[i]
309                 Записывает в r_.values[2 * i + 1] значение b_.values[i]
313         Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2101342"></a>

## simde_vzip1q_f64

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 323 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vzip1q_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 323–351

```
324 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
325   Возвращает vzip1q_f64(a, b)
326   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
327     Возвращает vec_mergeh(a, b)
328     Ветка препроцессора — #else
329       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
334       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
335         Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 0, 2)
336         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
337           Записывает в r_.m128d значение _mm_unpacklo_pd(a_.m128d, b_.m128d)
338           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
339             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 0, 2)
340             Ветка препроцессора — #else
341               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
342               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
343               Операция — i < halfway_point
343               Фрагмент с неоднозначным синтаксисом — i++)
344               Записывает в r_.values[2 * i ] значение a_.values[i]
345               Записывает в r_.values[2 * i + 1] значение b_.values[i]
349       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2101343"></a>

## simde_vzip1q_s8

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 359 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vzip1q_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 359–390

```
360 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
361   Возвращает vzip1q_s8(a, b)
362   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
363     Объявляет — int8x8x2_t tmp = vzip_s8(vget_low_s8(a), vget_low_s8(b));
364     Возвращает vcombine_s8(tmp.val[0], tmp.val[1])
365     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
366       Возвращает vec_mergeh(a, b)
367       Ветка препроцессора — #else
368         Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
373         Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
374           Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, b_.v128, 0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23)
375           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
376             Записывает в r_.m128i значение _mm_unpacklo_epi8(a_.m128i, b_.m128i)
377             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
378               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, b_.values, 0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23)
379               Ветка препроцессора — #else
380                 Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
381                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
382                 Операция — i < halfway_point
382                 Фрагмент с неоднозначным синтаксисом — i++)
383                 Записывает в r_.values[2 * i ] значение a_.values[i]
384                 Записывает в r_.values[2 * i + 1] значение b_.values[i]
388         Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2101344"></a>

## simde_vzip1q_s16

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 398 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vzip1q_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 398–429

```
399 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
400   Возвращает vzip1q_s16(a, b)
401   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
402     Объявляет — int16x4x2_t tmp = vzip_s16(vget_low_s16(a), vget_low_s16(b));
403     Возвращает vcombine_s16(tmp.val[0], tmp.val[1])
404     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
405       Возвращает vec_mergeh(a, b)
406       Ветка препроцессора — #else
407         Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
412         Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
413           Записывает в r_.v128 значение wasm_i16x8_shuffle(a_.v128, b_.v128, 0, 8, 1, 9, 2, 10, 3, 11)
414           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
415             Записывает в r_.m128i значение _mm_unpacklo_epi16(a_.m128i, b_.m128i)
416             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
417               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, b_.values, 0, 8, 1, 9, 2, 10, 3, 11)
418               Ветка препроцессора — #else
419                 Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
420                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
421                 Операция — i < halfway_point
421                 Фрагмент с неоднозначным синтаксисом — i++)
422                 Записывает в r_.values[2 * i ] значение a_.values[i]
423                 Записывает в r_.values[2 * i + 1] значение b_.values[i]
427         Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2101345"></a>

## simde_vzip1q_s32

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 437 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vzip1q_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 437–468

```
438 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
439   Возвращает vzip1q_s32(a, b)
440   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
441     Объявляет — int32x2x2_t tmp = vzip_s32(vget_low_s32(a), vget_low_s32(b));
442     Возвращает vcombine_s32(tmp.val[0], tmp.val[1])
443     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
444       Возвращает vec_mergeh(a, b)
445       Ветка препроцессора — #else
446         Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
451         Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
452           Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 0, 4, 1, 5)
453           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
454             Записывает в r_.m128i значение _mm_unpacklo_epi32(a_.m128i, b_.m128i)
455             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
456               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 0, 4, 1, 5)
457               Ветка препроцессора — #else
458                 Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
459                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
460                 Операция — i < halfway_point
460                 Фрагмент с неоднозначным синтаксисом — i++)
461                 Записывает в r_.values[2 * i ] значение a_.values[i]
462                 Записывает в r_.values[2 * i + 1] значение b_.values[i]
466         Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2101346"></a>

## simde_vzip1q_s64

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 476 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vzip1q_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 476–504

```
477 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
478   Возвращает vzip1q_s64(a, b)
479   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
480     Возвращает vec_mergeh(a, b)
481     Ветка препроцессора — #else
482       Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
487       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
488         Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 0, 2)
489         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
490           Записывает в r_.m128i значение _mm_unpacklo_epi64(a_.m128i, b_.m128i)
491           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
492             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 0, 2)
493             Ветка препроцессора — #else
494               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
495               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
496               Операция — i < halfway_point
496               Фрагмент с неоднозначным синтаксисом — i++)
497               Записывает в r_.values[2 * i ] значение a_.values[i]
498               Записывает в r_.values[2 * i + 1] значение b_.values[i]
502       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2101347"></a>

## simde_vzip1q_u8

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 513 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vzip1q_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 513–544

```
514 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
515   Возвращает vzip1q_u8(a, b)
516   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
517     Объявляет — uint8x8x2_t tmp = vzip_u8(vget_low_u8(a), vget_low_u8(b));
518     Возвращает vcombine_u8(tmp.val[0], tmp.val[1])
519     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
520       Возвращает vec_mergeh(a, b)
521       Ветка препроцессора — #else
522         Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
527         Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
528           Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, b_.v128, 0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23)
529           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
530             Записывает в r_.m128i значение _mm_unpacklo_epi8(a_.m128i, b_.m128i)
531             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
532               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, b_.values, 0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23)
533               Ветка препроцессора — #else
534                 Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
535                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
536                 Операция — i < halfway_point
536                 Фрагмент с неоднозначным синтаксисом — i++)
537                 Записывает в r_.values[2 * i ] значение a_.values[i]
538                 Записывает в r_.values[2 * i + 1] значение b_.values[i]
542         Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2101348"></a>

## simde_vzip1q_u16

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 552 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vzip1q_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 552–583

```
553 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
554   Возвращает vzip1q_u16(a, b)
555   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
556     Объявляет — uint16x4x2_t tmp = vzip_u16(vget_low_u16(a), vget_low_u16(b));
557     Возвращает vcombine_u16(tmp.val[0], tmp.val[1])
558     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
559       Возвращает vec_mergeh(a, b)
560       Ветка препроцессора — #else
561         Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
566         Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
567           Записывает в r_.v128 значение wasm_i16x8_shuffle(a_.v128, b_.v128, 0, 8, 1, 9, 2, 10, 3, 11)
568           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
569             Записывает в r_.m128i значение _mm_unpacklo_epi16(a_.m128i, b_.m128i)
570             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
571               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, b_.values, 0, 8, 1, 9, 2, 10, 3, 11)
572               Ветка препроцессора — #else
573                 Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
574                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
575                 Операция — i < halfway_point
575                 Фрагмент с неоднозначным синтаксисом — i++)
576                 Записывает в r_.values[2 * i ] значение a_.values[i]
577                 Записывает в r_.values[2 * i + 1] значение b_.values[i]
581         Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2101349"></a>

## simde_vzip1q_u32

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 591 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vzip1q_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 591–622

```
592 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
593   Возвращает vzip1q_u32(a, b)
594   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
595     Объявляет — uint32x2x2_t tmp = vzip_u32(vget_low_u32(a), vget_low_u32(b));
596     Возвращает vcombine_u32(tmp.val[0], tmp.val[1])
597     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
598       Возвращает vec_mergeh(a, b)
599       Ветка препроцессора — #else
600         Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
605         Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
606           Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 0, 4, 1, 5)
607           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
608             Записывает в r_.m128i значение _mm_unpacklo_epi32(a_.m128i, b_.m128i)
609             Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
610               Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 0, 4, 1, 5)
611               Ветка препроцессора — #else
612                 Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
613                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
614                 Операция — i < halfway_point
614                 Фрагмент с неоднозначным синтаксисом — i++)
615                 Записывает в r_.values[2 * i ] значение a_.values[i]
616                 Записывает в r_.values[2 * i + 1] значение b_.values[i]
620         Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2101350"></a>

## simde_vzip1q_u64

Source/ThirdParty/simde/include/simde/arm/neon/zip1.h, строка 630 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vzip1q_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 630–658

```
631 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
632   Возвращает vzip1q_u64(a, b)
633   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
634     Возвращает vec_mergeh(a, b)
635     Ветка препроцессора — #else
636       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
641       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
642         Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 0, 2)
643         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
644           Записывает в r_.m128i значение _mm_unpacklo_epi64(a_.m128i, b_.m128i)
645           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
646             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 0, 2)
647             Ветка препроцессора — #else
648               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
649               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
650               Операция — i < halfway_point
650               Фрагмент с неоднозначным синтаксисом — i++)
651               Записывает в r_.values[2 * i ] значение a_.values[i]
652               Записывает в r_.values[2 * i + 1] значение b_.values[i]
656       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101351"></a>

## simde_vzip2_f32

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 39 · function

```
simde_vzip2_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 39–63

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Возвращает vzip2_f32(a, b)
42   Ветка препроцессора — #else
43     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
48     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
49       Записывает в r_.m64 значение _mm_unpackhi_pi32(a_.m64, b_.m64)
50       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
51         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 1, 3)
52         Ветка препроцессора — #else
53           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
54           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
55           Операция — i < halfway_point
55           Фрагмент с неоднозначным синтаксисом — i++)
56           Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
57           Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
61     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2101352"></a>

## simde_vzip2_s8

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vzip2_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 71–95

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
73   Возвращает vzip2_s8(a, b)
74   Ветка препроцессора — #else
75     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
80     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
81       Записывает в r_.m64 значение _mm_unpackhi_pi8(a_.m64, b_.m64)
82       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
83         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.values, b_.values, 4, 12, 5, 13, 6, 14, 7, 15)
84         Ветка препроцессора — #else
85           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
86           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
87           Операция — i < halfway_point
87           Фрагмент с неоднозначным синтаксисом — i++)
88           Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
89           Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
93     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2101353"></a>

## simde_vzip2_s16

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 103 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vzip2_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 103–127

```
104 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
105   Возвращает vzip2_s16(a, b)
106   Ветка препроцессора — #else
107     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
112     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
113       Записывает в r_.m64 значение _mm_unpackhi_pi16(a_.m64, b_.m64)
114       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
115         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.values, b_.values, 2, 6, 3, 7)
116         Ветка препроцессора — #else
117           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
118           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
119           Операция — i < halfway_point
119           Фрагмент с неоднозначным синтаксисом — i++)
120           Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
121           Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
125     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2101354"></a>

## simde_vzip2_s32

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 135 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vzip2_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 135–159

```
136 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
137   Возвращает vzip2_s32(a, b)
138   Ветка препроцессора — #else
139     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
144     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
145       Записывает в r_.m64 значение _mm_unpackhi_pi32(a_.m64, b_.m64)
146       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
147         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 1, 3)
148         Ветка препроцессора — #else
149           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
150           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
151           Операция — i < halfway_point
151           Фрагмент с неоднозначным синтаксисом — i++)
152           Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
153           Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
157     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2101355"></a>

## simde_vzip2_u8

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 167 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vzip2_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 167–191

```
168 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
169   Возвращает vzip2_u8(a, b)
170   Ветка препроцессора — #else
171     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
176     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
177       Записывает в r_.m64 значение _mm_unpackhi_pi8(a_.m64, b_.m64)
178       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
179         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 8, a_.values, b_.values, 4, 12, 5, 13, 6, 14, 7, 15)
180         Ветка препроцессора — #else
181           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
182           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
183           Операция — i < halfway_point
183           Фрагмент с неоднозначным синтаксисом — i++)
184           Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
185           Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
189     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2101356"></a>

## simde_vzip2_u16

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 199 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vzip2_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 199–223

```
200 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
201   Возвращает vzip2_u16(a, b)
202   Ветка препроцессора — #else
203     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
208     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
209       Записывает в r_.m64 значение _mm_unpackhi_pi16(a_.m64, b_.m64)
210       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
211         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 8, a_.values, b_.values, 2, 6, 3, 7)
212         Ветка препроцессора — #else
213           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
214           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
215           Операция — i < halfway_point
215           Фрагмент с неоднозначным синтаксисом — i++)
216           Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
217           Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
221     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2101357"></a>

## simde_vzip2_u32

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 231 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vzip2_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 231–255

```
232 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
233   Возвращает vzip2_u32(a, b)
234   Ветка препроцессора — #else
235     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
240     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
241       Записывает в r_.m64 значение _mm_unpackhi_pi32(a_.m64, b_.m64)
242       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
243         Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, b_.values, 1, 3)
244         Ветка препроцессора — #else
245           Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
246           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
247           Операция — i < halfway_point
247           Фрагмент с неоднозначным синтаксисом — i++)
248           Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
249           Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
253     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2101358"></a>

## simde_vzip2q_f32

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 263 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vzip2q_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 263–291

```
264 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
265   Возвращает vzip2q_f32(a, b)
266   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
267     Возвращает vec_mergel(a, b)
268     Ветка препроцессора — #else
269       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
274       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
275         Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 2, 6, 3, 7)
276         Ветка препроцессора — #elif defined(SIMDE_X86_SSE_NATIVE)
277           Записывает в r_.m128 значение _mm_unpackhi_ps(a_.m128, b_.m128)
278           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
279             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 2, 6, 3, 7)
280             Ветка препроцессора — #else
281               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
282               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
283               Операция — i < halfway_point
283               Фрагмент с неоднозначным синтаксисом — i++)
284               Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
285               Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
289       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2101359"></a>

## simde_vzip2q_f64

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 299 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vzip2q_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 299–327

```
300 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
301   Возвращает vzip2q_f64(a, b)
302   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
303     Возвращает vec_mergel(a, b)
304     Ветка препроцессора — #else
305       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
310       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
311         Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 1, 3)
312         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
313           Записывает в r_.m128d значение _mm_unpackhi_pd(a_.m128d, b_.m128d)
314           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
315             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 1, 3)
316             Ветка препроцессора — #else
317               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
318               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
319               Операция — i < halfway_point
319               Фрагмент с неоднозначным синтаксисом — i++)
320               Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
321               Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
325       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2101360"></a>

## simde_vzip2q_s8

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 335 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vzip2q_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 335–363

```
336 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
337   Возвращает vzip2q_s8(a, b)
338   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
339     Возвращает vec_mergel(a, b)
340     Ветка препроцессора — #else
341       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
346       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
347         Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, b_.v128, 8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31)
348         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
349           Записывает в r_.m128i значение _mm_unpackhi_epi8(a_.m128i, b_.m128i)
350           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
351             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, b_.values, 8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31)
352             Ветка препроцессора — #else
353               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
354               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
355               Операция — i < halfway_point
355               Фрагмент с неоднозначным синтаксисом — i++)
356               Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
357               Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
361       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2101361"></a>

## simde_vzip2q_s16

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 371 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vzip2q_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 371–399

```
372 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
373   Возвращает vzip2q_s16(a, b)
374   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
375     Возвращает vec_mergel(a, b)
376     Ветка препроцессора — #else
377       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
382       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
383         Записывает в r_.v128 значение wasm_i16x8_shuffle(a_.v128, b_.v128, 4, 12, 5, 13, 6, 14, 7, 15)
384         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
385           Записывает в r_.m128i значение _mm_unpackhi_epi16(a_.m128i, b_.m128i)
386           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
387             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, b_.values, 4, 12, 5, 13, 6, 14, 7, 15)
388             Ветка препроцессора — #else
389               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
390               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
391               Операция — i < halfway_point
391               Фрагмент с неоднозначным синтаксисом — i++)
392               Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
393               Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
397       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2101362"></a>

## simde_vzip2q_s32

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 407 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vzip2q_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 407–435

```
408 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
409   Возвращает vzip2q_s32(a, b)
410   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
411     Возвращает vec_mergel(a, b)
412     Ветка препроцессора — #else
413       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
418       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
419         Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 2, 6, 3, 7)
420         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
421           Записывает в r_.m128i значение _mm_unpackhi_epi32(a_.m128i, b_.m128i)
422           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
423             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 2, 6, 3, 7)
424             Ветка препроцессора — #else
425               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
426               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
427               Операция — i < halfway_point
427               Фрагмент с неоднозначным синтаксисом — i++)
428               Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
429               Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
433       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2101363"></a>

## simde_vzip2q_s64

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 443 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vzip2q_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 443–471

```
444 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
445   Возвращает vzip2q_s64(a, b)
446   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
447     Возвращает vec_mergel(a, b)
448     Ветка препроцессора — #else
449       Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
454       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
455         Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 1, 3)
456         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
457           Записывает в r_.m128i значение _mm_unpackhi_epi64(a_.m128i, b_.m128i)
458           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
459             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 1, 3)
460             Ветка препроцессора — #else
461               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
462               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
463               Операция — i < halfway_point
463               Фрагмент с неоднозначным синтаксисом — i++)
464               Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
465               Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
469       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2101364"></a>

## simde_vzip2q_u8

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 480 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vzip2q_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 480–508

```
481 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
482   Возвращает vzip2q_u8(a, b)
483   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
484     Возвращает vec_mergel(a, b)
485     Ветка препроцессора — #else
486       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
491       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
492         Записывает в r_.v128 значение wasm_i8x16_shuffle(a_.v128, b_.v128, 8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31)
493         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
494           Записывает в r_.m128i значение _mm_unpackhi_epi8(a_.m128i, b_.m128i)
495           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
496             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, b_.values, 8, 24, 9, 25, 10, 26, 11, 27, 12, 28, 13, 29, 14, 30, 15, 31)
497             Ветка препроцессора — #else
498               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
499               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
500               Операция — i < halfway_point
500               Фрагмент с неоднозначным синтаксисом — i++)
501               Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
502               Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
506       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2101365"></a>

## simde_vzip2q_u16

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 516 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vzip2q_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 516–544

```
517 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
518   Возвращает vzip2q_u16(a, b)
519   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
520     Возвращает vec_mergel(a, b)
521     Ветка препроцессора — #else
522       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
527       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
528         Записывает в r_.v128 значение wasm_i16x8_shuffle(a_.v128, b_.v128, 4, 12, 5, 13, 6, 14, 7, 15)
529         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
530           Записывает в r_.m128i значение _mm_unpackhi_epi16(a_.m128i, b_.m128i)
531           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
532             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, b_.values, 4, 12, 5, 13, 6, 14, 7, 15)
533             Ветка препроцессора — #else
534               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
535               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
536               Операция — i < halfway_point
536               Фрагмент с неоднозначным синтаксисом — i++)
537               Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
538               Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
542       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2101366"></a>

## simde_vzip2q_u32

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 552 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vzip2q_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 552–580

```
553 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
554   Возвращает vzip2q_u32(a, b)
555   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
556     Возвращает vec_mergel(a, b)
557     Ветка препроцессора — #else
558       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
563       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
564         Записывает в r_.v128 значение wasm_i32x4_shuffle(a_.v128, b_.v128, 2, 6, 3, 7)
565         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
566           Записывает в r_.m128i значение _mm_unpackhi_epi32(a_.m128i, b_.m128i)
567           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
568             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, b_.values, 2, 6, 3, 7)
569             Ветка препроцессора — #else
570               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
571               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
572               Операция — i < halfway_point
572               Фрагмент с неоднозначным синтаксисом — i++)
573               Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
574               Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
578       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2101367"></a>

## simde_vzip2q_u64

Source/ThirdParty/simde/include/simde/arm/neon/zip2.h, строка 588 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vzip2q_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 588–616

```
589 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
590   Возвращает vzip2q_u64(a, b)
591   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
592     Возвращает vec_mergel(a, b)
593     Ветка препроцессора — #else
594       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
599       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
600         Записывает в r_.v128 значение wasm_i64x2_shuffle(a_.v128, b_.v128, 1, 3)
601         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
602           Записывает в r_.m128i значение _mm_unpackhi_epi64(a_.m128i, b_.m128i)
603           Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
604             Записывает в r_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, b_.values, 1, 3)
605             Ветка препроцессора — #else
606               Объявляет — const size_t halfway_point = sizeof(r_.values) / sizeof(r_.values[0]) / 2;
607               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
608               Операция — i < halfway_point
608               Фрагмент с неоднозначным синтаксисом — i++)
609               Записывает в r_.values[(2 * i) ] значение a_.values[halfway_point + i]
610               Записывает в r_.values[(2 * i) + 1] значение b_.values[halfway_point + i]
614       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2101368"></a>

## simde_svadd_s8_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 39 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_s8_x(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST с фрагментами · строки 39–77

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
41   Возвращает svadd_s8_x(pg, op1, op2)
42   Ветка препроцессора — #else
43     Объявляет — simde_svint8_t r;
44     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
44     Операция — ;
46     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
47       Записывает в r.neon значение vaddq_s8(op1.neon, op2.neon)
48       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
49         Записывает в r.m512i значение _mm512_add_epi8(op1.m512i, op2.m512i)
50         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
51           Записывает в r.m256i[0] значение _mm256_add_epi8(op1.m256i[0], op2.m256i[0])
52           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
53             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
54               Записывает в r.m256i[i] значение _mm256_add_epi8(op1.m256i[i], op2.m256i[i])
56             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
57               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
58                 Записывает в r.m128i[i] значение _mm_add_epi8(op1.m128i[i], op2.m128i[i])
60               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
61                 Записывает в r.altivec значение vec_add(op1.altivec, op2.altivec)
62                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
63                   Записывает в r.altivec значение op1.altivec + op2.altivec
64                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
65                     Записывает в r.v128 значение wasm_i8x16_add(op1.v128, op2.v128)
66                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
67                       Записывает в r.values значение op1.values + op2.values
68                       Ветка препроцессора — #else
69                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
70                         Операция — i
70                         Фрагмент с неоднозначным синтаксисом — i++)
71                         Записывает в r.values[i] значение op1.values[i] + op2.values[i]
75     Возвращает r
```

<a id="sym-2101369"></a>

## simde_svadd_s8_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 85 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_s8_z(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST · строки 85–91

```
86 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
87   Возвращает svadd_s8_z(pg, op1, op2)
88   Ветка препроцессора — #else
89     Возвращает simde_x_svsel_s8_z(pg, simde_svadd_s8_x(pg, op1, op2))
```

<a id="sym-2101370"></a>

## simde_svadd_s8_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_s8_m(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST · строки 99–105

```
100 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
101   Возвращает svadd_s8_m(pg, op1, op2)
102   Ветка препроцессора — #else
103     Возвращает simde_svsel_s8(pg, simde_svadd_s8_x(pg, op1, op2), op1)
```

<a id="sym-2101371"></a>

## simde_svadd_n_s8_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 113 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_n_s8_x(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

AST · строки 113–119

```
114 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
115   Возвращает svadd_n_s8_x(pg, op1, op2)
116   Ветка препроцессора — #else
117     Возвращает simde_svadd_s8_x(pg, op1, simde_svdup_n_s8(op2))
```

<a id="sym-2101372"></a>

## simde_svadd_n_s8_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 127 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_n_s8_z(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

AST · строки 127–133

```
128 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
129   Возвращает svadd_n_s8_z(pg, op1, op2)
130   Ветка препроцессора — #else
131     Возвращает simde_svadd_s8_z(pg, op1, simde_svdup_n_s8(op2))
```

<a id="sym-2101373"></a>

## simde_svadd_n_s8_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 141 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_n_s8_m(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

AST · строки 141–147

```
142 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
143   Возвращает svadd_n_s8_m(pg, op1, op2)
144   Ветка препроцессора — #else
145     Возвращает simde_svadd_s8_m(pg, op1, simde_svdup_n_s8(op2))
```

<a id="sym-2101374"></a>

## simde_svadd_s16_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 155 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_s16_x(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

AST с фрагментами · строки 155–193

```
156 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
157   Возвращает svadd_s16_x(pg, op1, op2)
158   Ветка препроцессора — #else
159     Объявляет — simde_svint16_t r;
160     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
160     Операция — ;
162     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
163       Записывает в r.neon значение vaddq_s16(op1.neon, op2.neon)
164       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
165         Записывает в r.m512i значение _mm512_add_epi16(op1.m512i, op2.m512i)
166         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
167           Записывает в r.m256i[0] значение _mm256_add_epi16(op1.m256i[0], op2.m256i[0])
168           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
169             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
170               Записывает в r.m256i[i] значение _mm256_add_epi16(op1.m256i[i], op2.m256i[i])
172             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
173               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
174                 Записывает в r.m128i[i] значение _mm_add_epi16(op1.m128i[i], op2.m128i[i])
176               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
177                 Записывает в r.altivec значение vec_add(op1.altivec, op2.altivec)
178                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
179                   Записывает в r.altivec значение op1.altivec + op2.altivec
180                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
181                     Записывает в r.v128 значение wasm_i16x8_add(op1.v128, op2.v128)
182                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
183                       Записывает в r.values значение op1.values + op2.values
184                       Ветка препроцессора — #else
185                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
186                         Операция — i
186                         Фрагмент с неоднозначным синтаксисом — i++)
187                         Записывает в r.values[i] значение op1.values[i] + op2.values[i]
191     Возвращает r
```

<a id="sym-2101375"></a>

## simde_svadd_s16_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_s16_z(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

AST · строки 201–207

```
202 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
203   Возвращает svadd_s16_z(pg, op1, op2)
204   Ветка препроцессора — #else
205     Возвращает simde_x_svsel_s16_z(pg, simde_svadd_s16_x(pg, op1, op2))
```

<a id="sym-2101376"></a>

## simde_svadd_s16_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 215 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_s16_m(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

AST · строки 215–221

```
216 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
217   Возвращает svadd_s16_m(pg, op1, op2)
218   Ветка препроцессора — #else
219     Возвращает simde_svsel_s16(pg, simde_svadd_s16_x(pg, op1, op2), op1)
```

<a id="sym-2101377"></a>

## simde_svadd_n_s16_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 229 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_n_s16_x(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

AST · строки 229–235

```
230 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
231   Возвращает svadd_n_s16_x(pg, op1, op2)
232   Ветка препроцессора — #else
233     Возвращает simde_svadd_s16_x(pg, op1, simde_svdup_n_s16(op2))
```

<a id="sym-2101378"></a>

## simde_svadd_n_s16_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 243 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_n_s16_z(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

AST · строки 243–249

```
244 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
245   Возвращает svadd_n_s16_z(pg, op1, op2)
246   Ветка препроцессора — #else
247     Возвращает simde_svadd_s16_z(pg, op1, simde_svdup_n_s16(op2))
```

<a id="sym-2101379"></a>

## simde_svadd_n_s16_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 257 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_n_s16_m(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

AST · строки 257–263

```
258 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
259   Возвращает svadd_n_s16_m(pg, op1, op2)
260   Ветка препроцессора — #else
261     Возвращает simde_svadd_s16_m(pg, op1, simde_svdup_n_s16(op2))
```

<a id="sym-2101380"></a>

## simde_svadd_s32_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 271 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_s32_x(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

AST с фрагментами · строки 271–309

```
272 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
273   Возвращает svadd_s32_x(pg, op1, op2)
274   Ветка препроцессора — #else
275     Объявляет — simde_svint32_t r;
276     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
276     Операция — ;
278     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
279       Записывает в r.neon значение vaddq_s32(op1.neon, op2.neon)
280       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
281         Записывает в r.m512i значение _mm512_add_epi32(op1.m512i, op2.m512i)
282         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
283           Записывает в r.m256i[0] значение _mm256_add_epi32(op1.m256i[0], op2.m256i[0])
284           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
285             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
286               Записывает в r.m256i[i] значение _mm256_add_epi32(op1.m256i[i], op2.m256i[i])
288             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
289               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
290                 Записывает в r.m128i[i] значение _mm_add_epi32(op1.m128i[i], op2.m128i[i])
292               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
293                 Записывает в r.altivec значение vec_add(op1.altivec, op2.altivec)
294                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
295                   Записывает в r.altivec значение op1.altivec + op2.altivec
296                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
297                     Записывает в r.v128 значение wasm_i32x4_add(op1.v128, op2.v128)
298                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
299                       Записывает в r.values значение op1.values + op2.values
300                       Ветка препроцессора — #else
301                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
302                         Операция — i
302                         Фрагмент с неоднозначным синтаксисом — i++)
303                         Записывает в r.values[i] значение op1.values[i] + op2.values[i]
307     Возвращает r
```

<a id="sym-2101381"></a>

## simde_svadd_s32_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 317 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_s32_z(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

AST · строки 317–323

```
318 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
319   Возвращает svadd_s32_z(pg, op1, op2)
320   Ветка препроцессора — #else
321     Возвращает simde_x_svsel_s32_z(pg, simde_svadd_s32_x(pg, op1, op2))
```

<a id="sym-2101382"></a>

## simde_svadd_s32_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 331 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_s32_m(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

AST · строки 331–337

```
332 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
333   Возвращает svadd_s32_m(pg, op1, op2)
334   Ветка препроцессора — #else
335     Возвращает simde_svsel_s32(pg, simde_svadd_s32_x(pg, op1, op2), op1)
```

<a id="sym-2101383"></a>

## simde_svadd_n_s32_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 345 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_n_s32_x(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

AST · строки 345–351

```
346 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
347   Возвращает svadd_n_s32_x(pg, op1, op2)
348   Ветка препроцессора — #else
349     Возвращает simde_svadd_s32_x(pg, op1, simde_svdup_n_s32(op2))
```

<a id="sym-2101384"></a>

## simde_svadd_n_s32_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 359 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_n_s32_z(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

AST · строки 359–365

```
360 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
361   Возвращает svadd_n_s32_z(pg, op1, op2)
362   Ветка препроцессора — #else
363     Возвращает simde_svadd_s32_z(pg, op1, simde_svdup_n_s32(op2))
```

<a id="sym-2101385"></a>

## simde_svadd_n_s32_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 373 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_n_s32_m(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

AST · строки 373–379

```
374 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
375   Возвращает svadd_n_s32_m(pg, op1, op2)
376   Ветка препроцессора — #else
377     Возвращает simde_svadd_s32_m(pg, op1, simde_svdup_n_s32(op2))
```

<a id="sym-2101386"></a>

## simde_svadd_s64_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 387 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_s64_x(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

AST с фрагментами · строки 387–425

```
388 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
389   Возвращает svadd_s64_x(pg, op1, op2)
390   Ветка препроцессора — #else
391     Объявляет — simde_svint64_t r;
392     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
392     Операция — ;
394     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
395       Записывает в r.neon значение vaddq_s64(op1.neon, op2.neon)
396       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
397         Записывает в r.m512i значение _mm512_add_epi64(op1.m512i, op2.m512i)
398         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
399           Записывает в r.m256i[0] значение _mm256_add_epi64(op1.m256i[0], op2.m256i[0])
400           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
401             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
402               Записывает в r.m256i[i] значение _mm256_add_epi64(op1.m256i[i], op2.m256i[i])
404             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
405               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
406                 Записывает в r.m128i[i] значение _mm_add_epi64(op1.m128i[i], op2.m128i[i])
408               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
409                 Записывает в r.altivec значение vec_add(op1.altivec, op2.altivec)
410                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
411                   Записывает в r.altivec значение op1.altivec + op2.altivec
412                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
413                     Записывает в r.v128 значение wasm_i64x2_add(op1.v128, op2.v128)
414                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
415                       Записывает в r.values значение op1.values + op2.values
416                       Ветка препроцессора — #else
417                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
418                         Операция — i
418                         Фрагмент с неоднозначным синтаксисом — i++)
419                         Записывает в r.values[i] значение op1.values[i] + op2.values[i]
423     Возвращает r
```

<a id="sym-2101387"></a>

## simde_svadd_s64_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 433 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_s64_z(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

AST · строки 433–439

```
434 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
435   Возвращает svadd_s64_z(pg, op1, op2)
436   Ветка препроцессора — #else
437     Возвращает simde_x_svsel_s64_z(pg, simde_svadd_s64_x(pg, op1, op2))
```

<a id="sym-2101388"></a>

## simde_svadd_s64_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 447 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_s64_m(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

AST · строки 447–453

```
448 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
449   Возвращает svadd_s64_m(pg, op1, op2)
450   Ветка препроцессора — #else
451     Возвращает simde_svsel_s64(pg, simde_svadd_s64_x(pg, op1, op2), op1)
```

<a id="sym-2101389"></a>

## simde_svadd_n_s64_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 461 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_n_s64_x(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

AST · строки 461–467

```
462 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
463   Возвращает svadd_n_s64_x(pg, op1, op2)
464   Ветка препроцессора — #else
465     Возвращает simde_svadd_s64_x(pg, op1, simde_svdup_n_s64(op2))
```

<a id="sym-2101390"></a>

## simde_svadd_n_s64_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 475 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_n_s64_z(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

AST · строки 475–481

```
476 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
477   Возвращает svadd_n_s64_z(pg, op1, op2)
478   Ветка препроцессора — #else
479     Возвращает simde_svadd_s64_z(pg, op1, simde_svdup_n_s64(op2))
```

<a id="sym-2101391"></a>

## simde_svadd_n_s64_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 489 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_n_s64_m(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

AST · строки 489–495

```
490 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
491   Возвращает svadd_n_s64_m(pg, op1, op2)
492   Ветка препроцессора — #else
493     Возвращает simde_svadd_s64_m(pg, op1, simde_svdup_n_s64(op2))
```

<a id="sym-2101392"></a>

## simde_svadd_u8_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 503 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_u8_x(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST с фрагментами · строки 503–541

```
504 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
505   Возвращает svadd_u8_x(pg, op1, op2)
506   Ветка препроцессора — #else
507     Объявляет — simde_svuint8_t r;
508     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
508     Операция — ;
510     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
511       Записывает в r.neon значение vaddq_u8(op1.neon, op2.neon)
512       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
513         Записывает в r.m512i значение _mm512_add_epi8(op1.m512i, op2.m512i)
514         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
515           Записывает в r.m256i[0] значение _mm256_add_epi8(op1.m256i[0], op2.m256i[0])
516           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
517             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
518               Записывает в r.m256i[i] значение _mm256_add_epi8(op1.m256i[i], op2.m256i[i])
520             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
521               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
522                 Записывает в r.m128i[i] значение _mm_add_epi8(op1.m128i[i], op2.m128i[i])
524               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
525                 Записывает в r.altivec значение vec_add(op1.altivec, op2.altivec)
526                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
527                   Записывает в r.altivec значение op1.altivec + op2.altivec
528                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
529                     Записывает в r.v128 значение wasm_i8x16_add(op1.v128, op2.v128)
530                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
531                       Записывает в r.values значение op1.values + op2.values
532                       Ветка препроцессора — #else
533                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
534                         Операция — i
534                         Фрагмент с неоднозначным синтаксисом — i++)
535                         Записывает в r.values[i] значение op1.values[i] + op2.values[i]
539     Возвращает r
```

<a id="sym-2101393"></a>

## simde_svadd_u8_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 549 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_u8_z(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 549–555

```
550 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
551   Возвращает svadd_u8_z(pg, op1, op2)
552   Ветка препроцессора — #else
553     Возвращает simde_x_svsel_u8_z(pg, simde_svadd_u8_x(pg, op1, op2))
```

<a id="sym-2101394"></a>

## simde_svadd_u8_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 563 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_u8_m(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 563–569

```
564 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
565   Возвращает svadd_u8_m(pg, op1, op2)
566   Ветка препроцессора — #else
567     Возвращает simde_svsel_u8(pg, simde_svadd_u8_x(pg, op1, op2), op1)
```

<a id="sym-2101395"></a>

## simde_svadd_n_u8_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 577 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_n_u8_x(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

AST · строки 577–583

```
578 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
579   Возвращает svadd_n_u8_x(pg, op1, op2)
580   Ветка препроцессора — #else
581     Возвращает simde_svadd_u8_x(pg, op1, simde_svdup_n_u8(op2))
```

<a id="sym-2101396"></a>

## simde_svadd_n_u8_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 591 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_n_u8_z(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

AST · строки 591–597

```
592 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
593   Возвращает svadd_n_u8_z(pg, op1, op2)
594   Ветка препроцессора — #else
595     Возвращает simde_svadd_u8_z(pg, op1, simde_svdup_n_u8(op2))
```

<a id="sym-2101397"></a>

## simde_svadd_n_u8_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 605 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_n_u8_m(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

AST · строки 605–611

```
606 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
607   Возвращает svadd_n_u8_m(pg, op1, op2)
608   Ветка препроцессора — #else
609     Возвращает simde_svadd_u8_m(pg, op1, simde_svdup_n_u8(op2))
```

<a id="sym-2101398"></a>

## simde_svadd_u16_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 619 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_u16_x(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

AST с фрагментами · строки 619–657

```
620 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
621   Возвращает svadd_u16_x(pg, op1, op2)
622   Ветка препроцессора — #else
623     Объявляет — simde_svuint16_t r;
624     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
624     Операция — ;
626     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
627       Записывает в r.neon значение vaddq_u16(op1.neon, op2.neon)
628       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
629         Записывает в r.m512i значение _mm512_add_epi16(op1.m512i, op2.m512i)
630         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
631           Записывает в r.m256i[0] значение _mm256_add_epi16(op1.m256i[0], op2.m256i[0])
632           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
633             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
634               Записывает в r.m256i[i] значение _mm256_add_epi16(op1.m256i[i], op2.m256i[i])
636             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
637               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
638                 Записывает в r.m128i[i] значение _mm_add_epi16(op1.m128i[i], op2.m128i[i])
640               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
641                 Записывает в r.altivec значение vec_add(op1.altivec, op2.altivec)
642                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
643                   Записывает в r.altivec значение op1.altivec + op2.altivec
644                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
645                     Записывает в r.v128 значение wasm_i16x8_add(op1.v128, op2.v128)
646                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
647                       Записывает в r.values значение op1.values + op2.values
648                       Ветка препроцессора — #else
649                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
650                         Операция — i
650                         Фрагмент с неоднозначным синтаксисом — i++)
651                         Записывает в r.values[i] значение op1.values[i] + op2.values[i]
655     Возвращает r
```

<a id="sym-2101399"></a>

## simde_svadd_u16_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 665 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_u16_z(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

AST · строки 665–671

```
666 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
667   Возвращает svadd_u16_z(pg, op1, op2)
668   Ветка препроцессора — #else
669     Возвращает simde_x_svsel_u16_z(pg, simde_svadd_u16_x(pg, op1, op2))
```

<a id="sym-2101400"></a>

## simde_svadd_u16_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 679 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_u16_m(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

AST · строки 679–685

```
680 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
681   Возвращает svadd_u16_m(pg, op1, op2)
682   Ветка препроцессора — #else
683     Возвращает simde_svsel_u16(pg, simde_svadd_u16_x(pg, op1, op2), op1)
```

<a id="sym-2101401"></a>

## simde_svadd_n_u16_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 693 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_n_u16_x(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

AST · строки 693–699

```
694 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
695   Возвращает svadd_n_u16_x(pg, op1, op2)
696   Ветка препроцессора — #else
697     Возвращает simde_svadd_u16_x(pg, op1, simde_svdup_n_u16(op2))
```

<a id="sym-2101402"></a>

## simde_svadd_n_u16_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 707 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_n_u16_z(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

AST · строки 707–713

```
708 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
709   Возвращает svadd_n_u16_z(pg, op1, op2)
710   Ветка препроцессора — #else
711     Возвращает simde_svadd_u16_z(pg, op1, simde_svdup_n_u16(op2))
```

<a id="sym-2101403"></a>

## simde_svadd_n_u16_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 721 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_n_u16_m(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

AST · строки 721–727

```
722 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
723   Возвращает svadd_n_u16_m(pg, op1, op2)
724   Ветка препроцессора — #else
725     Возвращает simde_svadd_u16_m(pg, op1, simde_svdup_n_u16(op2))
```

<a id="sym-2101404"></a>

## simde_svadd_u32_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 735 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_u32_x(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

AST с фрагментами · строки 735–773

```
736 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
737   Возвращает svadd_u32_x(pg, op1, op2)
738   Ветка препроцессора — #else
739     Объявляет — simde_svuint32_t r;
740     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
740     Операция — ;
742     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
743       Записывает в r.neon значение vaddq_u32(op1.neon, op2.neon)
744       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
745         Записывает в r.m512i значение _mm512_add_epi32(op1.m512i, op2.m512i)
746         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
747           Записывает в r.m256i[0] значение _mm256_add_epi32(op1.m256i[0], op2.m256i[0])
748           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
749             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
750               Записывает в r.m256i[i] значение _mm256_add_epi32(op1.m256i[i], op2.m256i[i])
752             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
753               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
754                 Записывает в r.m128i[i] значение _mm_add_epi32(op1.m128i[i], op2.m128i[i])
756               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
757                 Записывает в r.altivec значение vec_add(op1.altivec, op2.altivec)
758                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
759                   Записывает в r.altivec значение op1.altivec + op2.altivec
760                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
761                     Записывает в r.v128 значение wasm_i32x4_add(op1.v128, op2.v128)
762                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
763                       Записывает в r.values значение op1.values + op2.values
764                       Ветка препроцессора — #else
765                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
766                         Операция — i
766                         Фрагмент с неоднозначным синтаксисом — i++)
767                         Записывает в r.values[i] значение op1.values[i] + op2.values[i]
771     Возвращает r
```

<a id="sym-2101405"></a>

## simde_svadd_u32_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 781 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_u32_z(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

AST · строки 781–787

```
782 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
783   Возвращает svadd_u32_z(pg, op1, op2)
784   Ветка препроцессора — #else
785     Возвращает simde_x_svsel_u32_z(pg, simde_svadd_u32_x(pg, op1, op2))
```

<a id="sym-2101406"></a>

## simde_svadd_u32_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 795 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_u32_m(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

AST · строки 795–801

```
796 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
797   Возвращает svadd_u32_m(pg, op1, op2)
798   Ветка препроцессора — #else
799     Возвращает simde_svsel_u32(pg, simde_svadd_u32_x(pg, op1, op2), op1)
```

<a id="sym-2101407"></a>

## simde_svadd_n_u32_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 809 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_n_u32_x(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

AST · строки 809–815

```
810 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
811   Возвращает svadd_n_u32_x(pg, op1, op2)
812   Ветка препроцессора — #else
813     Возвращает simde_svadd_u32_x(pg, op1, simde_svdup_n_u32(op2))
```

<a id="sym-2101408"></a>

## simde_svadd_n_u32_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 823 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_n_u32_z(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

AST · строки 823–829

```
824 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
825   Возвращает svadd_n_u32_z(pg, op1, op2)
826   Ветка препроцессора — #else
827     Возвращает simde_svadd_u32_z(pg, op1, simde_svdup_n_u32(op2))
```

<a id="sym-2101409"></a>

## simde_svadd_n_u32_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 837 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_n_u32_m(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

AST · строки 837–843

```
838 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
839   Возвращает svadd_n_u32_m(pg, op1, op2)
840   Ветка препроцессора — #else
841     Возвращает simde_svadd_u32_m(pg, op1, simde_svdup_n_u32(op2))
```

<a id="sym-2101410"></a>

## simde_svadd_u64_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 851 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_u64_x(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

AST с фрагментами · строки 851–889

```
852 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
853   Возвращает svadd_u64_x(pg, op1, op2)
854   Ветка препроцессора — #else
855     Объявляет — simde_svuint64_t r;
856     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
856     Операция — ;
858     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
859       Записывает в r.neon значение vaddq_u64(op1.neon, op2.neon)
860       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
861         Записывает в r.m512i значение _mm512_add_epi64(op1.m512i, op2.m512i)
862         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
863           Записывает в r.m256i[0] значение _mm256_add_epi64(op1.m256i[0], op2.m256i[0])
864           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
865             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
866               Записывает в r.m256i[i] значение _mm256_add_epi64(op1.m256i[i], op2.m256i[i])
868             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
869               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
870                 Записывает в r.m128i[i] значение _mm_add_epi64(op1.m128i[i], op2.m128i[i])
872               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
873                 Записывает в r.altivec значение vec_add(op1.altivec, op2.altivec)
874                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
875                   Записывает в r.altivec значение op1.altivec + op2.altivec
876                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
877                     Записывает в r.v128 значение wasm_i64x2_add(op1.v128, op2.v128)
878                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
879                       Записывает в r.values значение op1.values + op2.values
880                       Ветка препроцессора — #else
881                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
882                         Операция — i
882                         Фрагмент с неоднозначным синтаксисом — i++)
883                         Записывает в r.values[i] значение op1.values[i] + op2.values[i]
887     Возвращает r
```

<a id="sym-2101411"></a>

## simde_svadd_u64_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 897 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_u64_z(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

AST · строки 897–903

```
898 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
899   Возвращает svadd_u64_z(pg, op1, op2)
900   Ветка препроцессора — #else
901     Возвращает simde_x_svsel_u64_z(pg, simde_svadd_u64_x(pg, op1, op2))
```

<a id="sym-2101412"></a>

## simde_svadd_u64_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 911 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_u64_m(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

AST · строки 911–917

```
912 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
913   Возвращает svadd_u64_m(pg, op1, op2)
914   Ветка препроцессора — #else
915     Возвращает simde_svsel_u64(pg, simde_svadd_u64_x(pg, op1, op2), op1)
```

<a id="sym-2101413"></a>

## simde_svadd_n_u64_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 925 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_n_u64_x(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

AST · строки 925–931

```
926 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
927   Возвращает svadd_n_u64_x(pg, op1, op2)
928   Ветка препроцессора — #else
929     Возвращает simde_svadd_u64_x(pg, op1, simde_svdup_n_u64(op2))
```

<a id="sym-2101414"></a>

## simde_svadd_n_u64_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 939 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_n_u64_z(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

AST · строки 939–945

```
940 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
941   Возвращает svadd_n_u64_z(pg, op1, op2)
942   Ветка препроцессора — #else
943     Возвращает simde_svadd_u64_z(pg, op1, simde_svdup_n_u64(op2))
```

<a id="sym-2101415"></a>

## simde_svadd_n_u64_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 953 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_n_u64_m(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

AST · строки 953–959

```
954 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
955   Возвращает svadd_n_u64_m(pg, op1, op2)
956   Ветка препроцессора — #else
957     Возвращает simde_svadd_u64_m(pg, op1, simde_svdup_n_u64(op2))
```

<a id="sym-2101416"></a>

## simde_svadd_f32_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 967 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_f32_x(simde_svbool_t pg,simde_svfloat32_t op1,simde_svfloat32_t op2)
```

AST с фрагментами · строки 967–1005

```
968 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
969   Возвращает svadd_f32_x(pg, op1, op2)
970   Ветка препроцессора — #else
971     Объявляет — simde_svfloat32_t r;
972     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
972     Операция — ;
974     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
975       Записывает в r.neon значение vaddq_f32(op1.neon, op2.neon)
976       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
977         Записывает в r.m512 значение _mm512_add_ps(op1.m512, op2.m512)
978         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
979           Записывает в r.m256[0] значение _mm256_add_ps(op1.m256[0], op2.m256[0])
980           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
981             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256) / sizeof(r.m256[0])) ; i++)
982               Записывает в r.m256[i] значение _mm256_add_ps(op1.m256[i], op2.m256[i])
984             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
985               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128) / sizeof(r.m128[0])) ; i++)
986                 Записывает в r.m128[i] значение _mm_add_ps(op1.m128[i], op2.m128[i])
988               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
989                 Записывает в r.altivec значение vec_add(op1.altivec, op2.altivec)
990                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
991                   Записывает в r.altivec значение op1.altivec + op2.altivec
992                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
993                     Записывает в r.v128 значение wasm_f32x4_add(op1.v128, op2.v128)
994                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
995                       Записывает в r.values значение op1.values + op2.values
996                       Ветка препроцессора — #else
997                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
998                         Операция — i
998                         Фрагмент с неоднозначным синтаксисом — i++)
999                         Записывает в r.values[i] значение op1.values[i] + op2.values[i]
1003     Возвращает r
```

<a id="sym-2101417"></a>

## simde_svadd_f32_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1013 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_f32_z(simde_svbool_t pg,simde_svfloat32_t op1,simde_svfloat32_t op2)
```

AST · строки 1013–1019

```
1014 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
1015   Возвращает svadd_f32_z(pg, op1, op2)
1016   Ветка препроцессора — #else
1017     Возвращает simde_x_svsel_f32_z(pg, simde_svadd_f32_x(pg, op1, op2))
```

<a id="sym-2101418"></a>

## simde_svadd_f32_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1027 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_f32_m(simde_svbool_t pg,simde_svfloat32_t op1,simde_svfloat32_t op2)
```

AST · строки 1027–1033

```
1028 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
1029   Возвращает svadd_f32_m(pg, op1, op2)
1030   Ветка препроцессора — #else
1031     Возвращает simde_svsel_f32(pg, simde_svadd_f32_x(pg, op1, op2), op1)
```

<a id="sym-2101419"></a>

## simde_svadd_n_f32_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1041 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_n_f32_x(simde_svbool_t pg,simde_svfloat32_t op1,simde_float32 op2)
```

AST · строки 1041–1047

```
1042 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
1043   Возвращает svadd_n_f32_x(pg, op1, op2)
1044   Ветка препроцессора — #else
1045     Возвращает simde_svadd_f32_x(pg, op1, simde_svdup_n_f32(op2))
```

<a id="sym-2101420"></a>

## simde_svadd_n_f32_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1055 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_n_f32_z(simde_svbool_t pg,simde_svfloat32_t op1,simde_float32 op2)
```

AST · строки 1055–1061

```
1056 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
1057   Возвращает svadd_n_f32_z(pg, op1, op2)
1058   Ветка препроцессора — #else
1059     Возвращает simde_svadd_f32_z(pg, op1, simde_svdup_n_f32(op2))
```

<a id="sym-2101421"></a>

## simde_svadd_n_f32_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1069 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_n_f32_m(simde_svbool_t pg,simde_svfloat32_t op1,simde_float32 op2)
```

AST · строки 1069–1075

```
1070 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
1071   Возвращает svadd_n_f32_m(pg, op1, op2)
1072   Ветка препроцессора — #else
1073     Возвращает simde_svadd_f32_m(pg, op1, simde_svdup_n_f32(op2))
```

<a id="sym-2101422"></a>

## simde_svadd_f64_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1083 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_f64_x(simde_svbool_t pg,simde_svfloat64_t op1,simde_svfloat64_t op2)
```

AST с фрагментами · строки 1083–1121

```
1084 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
1085   Возвращает svadd_f64_x(pg, op1, op2)
1086   Ветка препроцессора — #else
1087     Объявляет — simde_svfloat64_t r;
1088     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
1088     Операция — ;
1090     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1091       Записывает в r.neon значение vaddq_f64(op1.neon, op2.neon)
1092       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
1093         Записывает в r.m512d значение _mm512_add_pd(op1.m512d, op2.m512d)
1094         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
1095           Записывает в r.m256d[0] значение _mm256_add_pd(op1.m256d[0], op2.m256d[0])
1096           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
1097             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256d) / sizeof(r.m256d[0])) ; i++)
1098               Записывает в r.m256d[i] значение _mm256_add_pd(op1.m256d[i], op2.m256d[i])
1100             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
1101               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128d) / sizeof(r.m128d[0])) ; i++)
1102                 Записывает в r.m128d[i] значение _mm_add_pd(op1.m128d[i], op2.m128d[i])
1104               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
1105                 Записывает в r.altivec значение vec_add(op1.altivec, op2.altivec)
1106                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
1107                   Записывает в r.altivec значение op1.altivec + op2.altivec
1108                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
1109                     Записывает в r.v128 значение wasm_f64x2_add(op1.v128, op2.v128)
1110                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
1111                       Записывает в r.values значение op1.values + op2.values
1112                       Ветка препроцессора — #else
1113                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
1114                         Операция — i
1114                         Фрагмент с неоднозначным синтаксисом — i++)
1115                         Записывает в r.values[i] значение op1.values[i] + op2.values[i]
1119     Возвращает r
```

<a id="sym-2101423"></a>

## simde_svadd_f64_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_f64_z(simde_svbool_t pg,simde_svfloat64_t op1,simde_svfloat64_t op2)
```

AST · строки 1129–1135

```
1130 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
1131   Возвращает svadd_f64_z(pg, op1, op2)
1132   Ветка препроцессора — #else
1133     Возвращает simde_x_svsel_f64_z(pg, simde_svadd_f64_x(pg, op1, op2))
```

<a id="sym-2101424"></a>

## simde_svadd_f64_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_f64_m(simde_svbool_t pg,simde_svfloat64_t op1,simde_svfloat64_t op2)
```

AST · строки 1143–1149

```
1144 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
1145   Возвращает svadd_f64_m(pg, op1, op2)
1146   Ветка препроцессора — #else
1147     Возвращает simde_svsel_f64(pg, simde_svadd_f64_x(pg, op1, op2), op1)
```

<a id="sym-2101425"></a>

## simde_svadd_n_f64_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1157 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_n_f64_x(simde_svbool_t pg,simde_svfloat64_t op1,simde_float64 op2)
```

AST · строки 1157–1163

```
1158 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
1159   Возвращает svadd_n_f64_x(pg, op1, op2)
1160   Ветка препроцессора — #else
1161     Возвращает simde_svadd_f64_x(pg, op1, simde_svdup_n_f64(op2))
```

<a id="sym-2101426"></a>

## simde_svadd_n_f64_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1171 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_n_f64_z(simde_svbool_t pg,simde_svfloat64_t op1,simde_float64 op2)
```

AST · строки 1171–1177

```
1172 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
1173   Возвращает svadd_n_f64_z(pg, op1, op2)
1174   Ветка препроцессора — #else
1175     Возвращает simde_svadd_f64_z(pg, op1, simde_svdup_n_f64(op2))
```

<a id="sym-2101427"></a>

## simde_svadd_n_f64_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1185 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_n_f64_m(simde_svbool_t pg,simde_svfloat64_t op1,simde_float64 op2)
```

AST · строки 1185–1191

```
1186 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
1187   Возвращает svadd_n_f64_m(pg, op1, op2)
1188   Ветка препроцессора — #else
1189     Возвращает simde_svadd_f64_m(pg, op1, simde_svdup_n_f64(op2))
```

<a id="sym-2101428"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1198 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_x(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST · строки 1198–1198

```
1198 Возвращает simde_svadd_s8_x (pg, op1, op2)
```

<a id="sym-2101429"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1199 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_x(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

AST · строки 1199–1199

```
1199 Возвращает simde_svadd_s16_x (pg, op1, op2)
```

<a id="sym-2101430"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1200 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_x(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

AST · строки 1200–1200

```
1200 Возвращает simde_svadd_s32_x (pg, op1, op2)
```

<a id="sym-2101431"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_x(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

AST · строки 1201–1201

```
1201 Возвращает simde_svadd_s64_x (pg, op1, op2)
```

<a id="sym-2101432"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1202 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_x(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 1202–1202

```
1202 Возвращает simde_svadd_u8_x (pg, op1, op2)
```

<a id="sym-2101433"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1203 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_x(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

AST · строки 1203–1203

```
1203 Возвращает simde_svadd_u16_x (pg, op1, op2)
```

<a id="sym-2101434"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1204 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_x(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

AST · строки 1204–1204

```
1204 Возвращает simde_svadd_u32_x (pg, op1, op2)
```

<a id="sym-2101435"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1205 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_x(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

AST · строки 1205–1205

```
1205 Возвращает simde_svadd_u64_x (pg, op1, op2)
```

<a id="sym-2101436"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_x(simde_svbool_t pg,simde_svfloat32_t op1,simde_svfloat32_t op2)
```

AST · строки 1206–1206

```
1206 Возвращает simde_svadd_f32_x (pg, op1, op2)
```

<a id="sym-2101437"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1207 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_x(simde_svbool_t pg,simde_svfloat64_t op1,simde_svfloat64_t op2)
```

AST · строки 1207–1207

```
1207 Возвращает simde_svadd_f64_x (pg, op1, op2)
```

<a id="sym-2101438"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1209 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_z(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST · строки 1209–1209

```
1209 Возвращает simde_svadd_s8_z (pg, op1, op2)
```

<a id="sym-2101439"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1210 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_z(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

AST · строки 1210–1210

```
1210 Возвращает simde_svadd_s16_z (pg, op1, op2)
```

<a id="sym-2101440"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1211 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_z(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

AST · строки 1211–1211

```
1211 Возвращает simde_svadd_s32_z (pg, op1, op2)
```

<a id="sym-2101441"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1212 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_z(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

AST · строки 1212–1212

```
1212 Возвращает simde_svadd_s64_z (pg, op1, op2)
```

<a id="sym-2101442"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1213 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_z(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 1213–1213

```
1213 Возвращает simde_svadd_u8_z (pg, op1, op2)
```

<a id="sym-2101443"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1214 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_z(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

AST · строки 1214–1214

```
1214 Возвращает simde_svadd_u16_z (pg, op1, op2)
```

<a id="sym-2101444"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1215 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_z(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

AST · строки 1215–1215

```
1215 Возвращает simde_svadd_u32_z (pg, op1, op2)
```

<a id="sym-2101445"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1216 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_z(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

AST · строки 1216–1216

```
1216 Возвращает simde_svadd_u64_z (pg, op1, op2)
```

<a id="sym-2101446"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1217 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_z(simde_svbool_t pg,simde_svfloat32_t op1,simde_svfloat32_t op2)
```

AST · строки 1217–1217

```
1217 Возвращает simde_svadd_f32_z (pg, op1, op2)
```

<a id="sym-2101447"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1218 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_z(simde_svbool_t pg,simde_svfloat64_t op1,simde_svfloat64_t op2)
```

AST · строки 1218–1218

```
1218 Возвращает simde_svadd_f64_z (pg, op1, op2)
```

<a id="sym-2101448"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1220 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_m(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST · строки 1220–1220

```
1220 Возвращает simde_svadd_s8_m (pg, op1, op2)
```

<a id="sym-2101449"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1221 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_m(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

AST · строки 1221–1221

```
1221 Возвращает simde_svadd_s16_m (pg, op1, op2)
```

<a id="sym-2101450"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1222 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_m(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

AST · строки 1222–1222

```
1222 Возвращает simde_svadd_s32_m (pg, op1, op2)
```

<a id="sym-2101451"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1223 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_m(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

AST · строки 1223–1223

```
1223 Возвращает simde_svadd_s64_m (pg, op1, op2)
```

<a id="sym-2101452"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1224 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_m(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 1224–1224

```
1224 Возвращает simde_svadd_u8_m (pg, op1, op2)
```

<a id="sym-2101453"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1225 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_m(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

AST · строки 1225–1225

```
1225 Возвращает simde_svadd_u16_m (pg, op1, op2)
```

<a id="sym-2101454"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1226 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_m(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

AST · строки 1226–1226

```
1226 Возвращает simde_svadd_u32_m (pg, op1, op2)
```

<a id="sym-2101455"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1227 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_m(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

AST · строки 1227–1227

```
1227 Возвращает simde_svadd_u64_m (pg, op1, op2)
```

<a id="sym-2101456"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1228 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_m(simde_svbool_t pg,simde_svfloat32_t op1,simde_svfloat32_t op2)
```

AST · строки 1228–1228

```
1228 Возвращает simde_svadd_f32_m (pg, op1, op2)
```

<a id="sym-2101457"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1229 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_m(simde_svbool_t pg,simde_svfloat64_t op1,simde_svfloat64_t op2)
```

AST · строки 1229–1229

```
1229 Возвращает simde_svadd_f64_m (pg, op1, op2)
```

<a id="sym-2101458"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1231 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_x(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

AST · строки 1231–1231

```
1231 Возвращает simde_svadd_n_s8_x (pg, op1, op2)
```

<a id="sym-2101459"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1232 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_x(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

Возвращает результат simde_svadd_n_s16_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1232–1232

```
1232 Возвращает simde_svadd_n_s16_x(pg, op1, op2)
```

<a id="sym-2101460"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1233 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_x(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

Возвращает результат simde_svadd_n_s32_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1233–1233

```
1233 Возвращает simde_svadd_n_s32_x(pg, op1, op2)
```

<a id="sym-2101461"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1234 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_x(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

Возвращает результат simde_svadd_n_s64_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1234–1234

```
1234 Возвращает simde_svadd_n_s64_x(pg, op1, op2)
```

<a id="sym-2101462"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1235 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_x(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

AST · строки 1235–1235

```
1235 Возвращает simde_svadd_n_u8_x (pg, op1, op2)
```

<a id="sym-2101463"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_x(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

Возвращает результат simde_svadd_n_u16_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1236–1236

```
1236 Возвращает simde_svadd_n_u16_x(pg, op1, op2)
```

<a id="sym-2101464"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1237 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_x(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

Возвращает результат simde_svadd_n_u32_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1237–1237

```
1237 Возвращает simde_svadd_n_u32_x(pg, op1, op2)
```

<a id="sym-2101465"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1238 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_x(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

Возвращает результат simde_svadd_n_u64_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1238–1238

```
1238 Возвращает simde_svadd_n_u64_x(pg, op1, op2)
```

<a id="sym-2101466"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1239 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_x(simde_svbool_t pg,simde_svfloat32_t op1,simde_float32 op2)
```

Возвращает результат simde_svadd_n_f32_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1239–1239

```
1239 Возвращает simde_svadd_n_f32_x(pg, op1, op2)
```

<a id="sym-2101467"></a>

## simde_svadd_x

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1240 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_x(simde_svbool_t pg,simde_svfloat64_t op1,simde_float64 op2)
```

Возвращает результат simde_svadd_n_f64_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1240–1240

```
1240 Возвращает simde_svadd_n_f64_x(pg, op1, op2)
```

<a id="sym-2101468"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1242 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_z(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

AST · строки 1242–1242

```
1242 Возвращает simde_svadd_n_s8_z (pg, op1, op2)
```

<a id="sym-2101469"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1243 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_z(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

Возвращает результат simde_svadd_n_s16_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1243–1243

```
1243 Возвращает simde_svadd_n_s16_z(pg, op1, op2)
```

<a id="sym-2101470"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1244 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_z(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

Возвращает результат simde_svadd_n_s32_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1244–1244

```
1244 Возвращает simde_svadd_n_s32_z(pg, op1, op2)
```

<a id="sym-2101471"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_z(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

Возвращает результат simde_svadd_n_s64_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1245–1245

```
1245 Возвращает simde_svadd_n_s64_z(pg, op1, op2)
```

<a id="sym-2101472"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1246 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_z(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

AST · строки 1246–1246

```
1246 Возвращает simde_svadd_n_u8_z (pg, op1, op2)
```

<a id="sym-2101473"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_z(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

Возвращает результат simde_svadd_n_u16_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1247–1247

```
1247 Возвращает simde_svadd_n_u16_z(pg, op1, op2)
```

<a id="sym-2101474"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1248 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_z(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

Возвращает результат simde_svadd_n_u32_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1248–1248

```
1248 Возвращает simde_svadd_n_u32_z(pg, op1, op2)
```

<a id="sym-2101475"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1249 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_z(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

Возвращает результат simde_svadd_n_u64_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1249–1249

```
1249 Возвращает simde_svadd_n_u64_z(pg, op1, op2)
```

<a id="sym-2101476"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1250 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_z(simde_svbool_t pg,simde_svfloat32_t op1,simde_float32 op2)
```

Возвращает результат simde_svadd_n_f32_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1250–1250

```
1250 Возвращает simde_svadd_n_f32_z(pg, op1, op2)
```

<a id="sym-2101477"></a>

## simde_svadd_z

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1251 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_z(simde_svbool_t pg,simde_svfloat64_t op1,simde_float64 op2)
```

Возвращает результат simde_svadd_n_f64_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1251–1251

```
1251 Возвращает simde_svadd_n_f64_z(pg, op1, op2)
```

<a id="sym-2101478"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1253 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svadd_m(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

AST · строки 1253–1253

```
1253 Возвращает simde_svadd_n_s8_m (pg, op1, op2)
```

<a id="sym-2101479"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1254 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svadd_m(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

Возвращает результат simde_svadd_n_s16_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1254–1254

```
1254 Возвращает simde_svadd_n_s16_m(pg, op1, op2)
```

<a id="sym-2101480"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1255 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svadd_m(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

Возвращает результат simde_svadd_n_s32_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1255–1255

```
1255 Возвращает simde_svadd_n_s32_m(pg, op1, op2)
```

<a id="sym-2101481"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1256 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svadd_m(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

Возвращает результат simde_svadd_n_s64_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1256–1256

```
1256 Возвращает simde_svadd_n_s64_m(pg, op1, op2)
```

<a id="sym-2101482"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1257 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svadd_m(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

AST · строки 1257–1257

```
1257 Возвращает simde_svadd_n_u8_m (pg, op1, op2)
```

<a id="sym-2101483"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1258 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svadd_m(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

Возвращает результат simde_svadd_n_u16_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1258–1258

```
1258 Возвращает simde_svadd_n_u16_m(pg, op1, op2)
```

<a id="sym-2101484"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1259 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svadd_m(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

Возвращает результат simde_svadd_n_u32_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1259–1259

```
1259 Возвращает simde_svadd_n_u32_m(pg, op1, op2)
```

<a id="sym-2101485"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1260 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svadd_m(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

Возвращает результат simde_svadd_n_u64_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1260–1260

```
1260 Возвращает simde_svadd_n_u64_m(pg, op1, op2)
```

<a id="sym-2101486"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1261 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svadd_m(simde_svbool_t pg,simde_svfloat32_t op1,simde_float32 op2)
```

Возвращает результат simde_svadd_n_f32_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1261–1261

```
1261 Возвращает simde_svadd_n_f32_m(pg, op1, op2)
```

<a id="sym-2101487"></a>

## simde_svadd_m

Source/ThirdParty/simde/include/simde/arm/sve/add.h, строка 1262 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svadd_m(simde_svbool_t pg,simde_svfloat64_t op1,simde_float64 op2)
```

Возвращает результат simde_svadd_n_f64_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1262–1262

```
1262 Возвращает simde_svadd_n_f64_m(pg, op1, op2)
```

<a id="sym-2101488"></a>

## simde_svand_s8_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 38 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_s8_x(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST с фрагментами · строки 38–76

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
40   Возвращает svand_s8_x(pg, op1, op2)
41   Ветка препроцессора — #else
42     Объявляет — simde_svint8_t r;
43     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
43     Операция — ;
45     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
46       Записывает в r.neon значение vandq_s8(op1.neon, op2.neon)
47       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
48         Записывает в r.m512i значение _mm512_and_si512(op1.m512i, op2.m512i)
49         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
50           Записывает в r.m256i[0] значение _mm256_and_si256(op1.m256i[0], op2.m256i[0])
51           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
52             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
53               Записывает в r.m256i[i] значение _mm256_and_si256(op1.m256i[i], op2.m256i[i])
55             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
56               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
57                 Записывает в r.m128i[i] значение _mm_and_si128(op1.m128i[i], op2.m128i[i])
59               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
60                 Записывает в r.altivec значение vec_and(op1.altivec, op2.altivec)
61                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
62                   Записывает в r.altivec значение op1.altivec & op2.altivec
63                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
64                     Записывает в r.v128 значение wasm_v128_and(op1.v128, op2.v128)
65                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
66                       Записывает в r.values значение op1.values & op2.values
67                       Ветка препроцессора — #else
68                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
69                         Операция — i
69                         Фрагмент с неоднозначным синтаксисом — i++)
70                         Записывает в r.values[i] значение op1.values[i] & op2.values[i]
74     Возвращает r
```

<a id="sym-2101489"></a>

## simde_svand_s8_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_s8_z(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
86   Возвращает svand_s8_z(pg, op1, op2)
87   Ветка препроцессора — #else
88     Возвращает simde_x_svsel_s8_z(pg, simde_svand_s8_x(pg, op1, op2))
```

<a id="sym-2101490"></a>

## simde_svand_s8_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_s8_m(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
100   Возвращает svand_s8_m(pg, op1, op2)
101   Ветка препроцессора — #else
102     Возвращает simde_svsel_s8(pg, simde_svand_s8_x(pg, op1, op2), op1)
```

<a id="sym-2101491"></a>

## simde_svand_n_s8_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_n_s8_z(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
114   Возвращает svand_n_s8_z(pg, op1, op2)
115   Ветка препроцессора — #else
116     Возвращает simde_svand_s8_z(pg, op1, simde_svdup_n_s8(op2))
```

<a id="sym-2101492"></a>

## simde_svand_n_s8_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_n_s8_m(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

AST · строки 126–132

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
128   Возвращает svand_n_s8_m(pg, op1, op2)
129   Ветка препроцессора — #else
130     Возвращает simde_svand_s8_m(pg, op1, simde_svdup_n_s8(op2))
```

<a id="sym-2101493"></a>

## simde_svand_n_s8_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 140 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_n_s8_x(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

AST · строки 140–146

```
141 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
142   Возвращает svand_n_s8_x(pg, op1, op2)
143   Ветка препроцессора — #else
144     Возвращает simde_svand_s8_x(pg, op1, simde_svdup_n_s8(op2))
```

<a id="sym-2101494"></a>

## simde_svand_s16_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_s16_x(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

AST с фрагментами · строки 154–192

```
155 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
156   Возвращает svand_s16_x(pg, op1, op2)
157   Ветка препроцессора — #else
158     Объявляет — simde_svint16_t r;
159     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
159     Операция — ;
161     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
162       Записывает в r.neon значение vandq_s16(op1.neon, op2.neon)
163       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
164         Записывает в r.m512i значение _mm512_and_si512(op1.m512i, op2.m512i)
165         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
166           Записывает в r.m256i[0] значение _mm256_and_si256(op1.m256i[0], op2.m256i[0])
167           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
168             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
169               Записывает в r.m256i[i] значение _mm256_and_si256(op1.m256i[i], op2.m256i[i])
171             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
172               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
173                 Записывает в r.m128i[i] значение _mm_and_si128(op1.m128i[i], op2.m128i[i])
175               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
176                 Записывает в r.altivec значение vec_and(op1.altivec, op2.altivec)
177                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
178                   Записывает в r.altivec значение op1.altivec & op2.altivec
179                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
180                     Записывает в r.v128 значение wasm_v128_and(op1.v128, op2.v128)
181                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
182                       Записывает в r.values значение op1.values & op2.values
183                       Ветка препроцессора — #else
184                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
185                         Операция — i
185                         Фрагмент с неоднозначным синтаксисом — i++)
186                         Записывает в r.values[i] значение op1.values[i] & op2.values[i]
190     Возвращает r
```

<a id="sym-2101495"></a>

## simde_svand_s16_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 200 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_s16_z(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

AST · строки 200–206

```
201 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
202   Возвращает svand_s16_z(pg, op1, op2)
203   Ветка препроцессора — #else
204     Возвращает simde_x_svsel_s16_z(pg, simde_svand_s16_x(pg, op1, op2))
```

<a id="sym-2101496"></a>

## simde_svand_s16_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 214 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_s16_m(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

AST · строки 214–220

```
215 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
216   Возвращает svand_s16_m(pg, op1, op2)
217   Ветка препроцессора — #else
218     Возвращает simde_svsel_s16(pg, simde_svand_s16_x(pg, op1, op2), op1)
```

<a id="sym-2101497"></a>

## simde_svand_n_s16_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 228 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_n_s16_z(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

AST · строки 228–234

```
229 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
230   Возвращает svand_n_s16_z(pg, op1, op2)
231   Ветка препроцессора — #else
232     Возвращает simde_svand_s16_z(pg, op1, simde_svdup_n_s16(op2))
```

<a id="sym-2101498"></a>

## simde_svand_n_s16_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 242 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_n_s16_m(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

AST · строки 242–248

```
243 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
244   Возвращает svand_n_s16_m(pg, op1, op2)
245   Ветка препроцессора — #else
246     Возвращает simde_svand_s16_m(pg, op1, simde_svdup_n_s16(op2))
```

<a id="sym-2101499"></a>

## simde_svand_n_s16_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 256 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_n_s16_x(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

AST · строки 256–262

```
257 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
258   Возвращает svand_n_s16_x(pg, op1, op2)
259   Ветка препроцессора — #else
260     Возвращает simde_svand_s16_x(pg, op1, simde_svdup_n_s16(op2))
```

<a id="sym-2101500"></a>

## simde_svand_s32_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 270 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_s32_x(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

AST с фрагментами · строки 270–308

```
271 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
272   Возвращает svand_s32_x(pg, op1, op2)
273   Ветка препроцессора — #else
274     Объявляет — simde_svint32_t r;
275     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
275     Операция — ;
277     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
278       Записывает в r.neon значение vandq_s32(op1.neon, op2.neon)
279       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
280         Записывает в r.m512i значение _mm512_and_si512(op1.m512i, op2.m512i)
281         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
282           Записывает в r.m256i[0] значение _mm256_and_si256(op1.m256i[0], op2.m256i[0])
283           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
284             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
285               Записывает в r.m256i[i] значение _mm256_and_si256(op1.m256i[i], op2.m256i[i])
287             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
288               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
289                 Записывает в r.m128i[i] значение _mm_and_si128(op1.m128i[i], op2.m128i[i])
291               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
292                 Записывает в r.altivec значение vec_and(op1.altivec, op2.altivec)
293                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
294                   Записывает в r.altivec значение op1.altivec & op2.altivec
295                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
296                     Записывает в r.v128 значение wasm_v128_and(op1.v128, op2.v128)
297                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
298                       Записывает в r.values значение op1.values & op2.values
299                       Ветка препроцессора — #else
300                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
301                         Операция — i
301                         Фрагмент с неоднозначным синтаксисом — i++)
302                         Записывает в r.values[i] значение op1.values[i] & op2.values[i]
306     Возвращает r
```

<a id="sym-2101501"></a>

## simde_svand_s32_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 316 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_s32_z(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

AST · строки 316–333

```
317 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
318   Возвращает svand_s32_z(pg, op1, op2)
319   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && ((SIMDE_ARM_SVE_VECTOR_SIZE >= 512) || defined(SIMDE_X86_AVX512VL_NATIVE)) \
321     Объявляет — simde_svint32_t r;
323     Ветка препроцессора — #if SIMDE_ARM_SVE_VECTOR_SIZE >= 512
324       Записывает в r.m512i значение _mm512_maskz_and_epi32(simde_svbool_to_mmask16(pg), op1.m512i, op2.m512i)
325       Ветка препроцессора — #else
326         Записывает в r.m256i[0] значение _mm256_maskz_and_epi32(simde_svbool_to_mmask8(pg), op1.m256i[0], op2.m256i[0])
329     Возвращает r
330     Ветка препроцессора — #else
331       Возвращает simde_x_svsel_s32_z(pg, simde_svand_s32_x(pg, op1, op2))
```

<a id="sym-2101502"></a>

## simde_svand_s32_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 341 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_s32_m(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

AST · строки 341–358

```
342 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
343   Возвращает svand_s32_m(pg, op1, op2)
344   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && ((SIMDE_ARM_SVE_VECTOR_SIZE >= 512) || defined(SIMDE_X86_AVX512VL_NATIVE)) \
346     Объявляет — simde_svint32_t r;
348     Ветка препроцессора — #if SIMDE_ARM_SVE_VECTOR_SIZE >= 512
349       Записывает в r.m512i значение _mm512_mask_and_epi32(op1.m512i, simde_svbool_to_mmask16(pg), op1.m512i, op2.m512i)
350       Ветка препроцессора — #else
351         Записывает в r.m256i[0] значение _mm256_mask_and_epi32(op1.m256i[0], simde_svbool_to_mmask8(pg), op1.m256i[0], op2.m256i[0])
354     Возвращает r
355     Ветка препроцессора — #else
356       Возвращает simde_svsel_s32(pg, simde_svand_s32_x(pg, op1, op2), op1)
```

<a id="sym-2101503"></a>

## simde_svand_n_s32_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 366 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_n_s32_z(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

AST · строки 366–372

```
367 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
368   Возвращает svand_n_s32_z(pg, op1, op2)
369   Ветка препроцессора — #else
370     Возвращает simde_svand_s32_z(pg, op1, simde_svdup_n_s32(op2))
```

<a id="sym-2101504"></a>

## simde_svand_n_s32_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 380 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_n_s32_m(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

AST · строки 380–386

```
381 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
382   Возвращает svand_n_s32_m(pg, op1, op2)
383   Ветка препроцессора — #else
384     Возвращает simde_svand_s32_m(pg, op1, simde_svdup_n_s32(op2))
```

<a id="sym-2101505"></a>

## simde_svand_n_s32_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 394 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_n_s32_x(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

AST · строки 394–400

```
395 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
396   Возвращает svand_n_s32_x(pg, op1, op2)
397   Ветка препроцессора — #else
398     Возвращает simde_svand_s32_x(pg, op1, simde_svdup_n_s32(op2))
```

<a id="sym-2101506"></a>

## simde_svand_s64_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 408 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_s64_x(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

AST с фрагментами · строки 408–446

```
409 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
410   Возвращает svand_s64_x(pg, op1, op2)
411   Ветка препроцессора — #else
412     Объявляет — simde_svint64_t r;
413     Фрагмент с неоднозначным синтаксисом — HEDLEY_STATIC_CAST(void, pg)
413     Операция — ;
415     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
416       Записывает в r.neon значение vandq_s64(op1.neon, op2.neon)
417       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
418         Записывает в r.m512i значение _mm512_and_si512(op1.m512i, op2.m512i)
419         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
420           Записывает в r.m256i[0] значение _mm256_and_si256(op1.m256i[0], op2.m256i[0])
421           Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
422             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
423               Записывает в r.m256i[i] значение _mm256_and_si256(op1.m256i[i], op2.m256i[i])
425             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
426               Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
427                 Записывает в r.m128i[i] значение _mm_and_si128(op1.m128i[i], op2.m128i[i])
429               Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
430                 Записывает в r.altivec значение vec_and(op1.altivec, op2.altivec)
431                 Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
432                   Записывает в r.altivec значение op1.altivec & op2.altivec
433                   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
434                     Записывает в r.v128 значение wasm_v128_and(op1.v128, op2.v128)
435                     Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
436                       Записывает в r.values значение op1.values & op2.values
437                       Ветка препроцессора — #else
438                         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
439                         Операция — i
439                         Фрагмент с неоднозначным синтаксисом — i++)
440                         Записывает в r.values[i] значение op1.values[i] & op2.values[i]
444     Возвращает r
```

<a id="sym-2101507"></a>

## simde_svand_s64_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 454 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_s64_z(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

AST · строки 454–471

```
455 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
456   Возвращает svand_s64_z(pg, op1, op2)
457   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && ((SIMDE_ARM_SVE_VECTOR_SIZE >= 512) || defined(SIMDE_X86_AVX512VL_NATIVE)) \
459     Объявляет — simde_svint64_t r;
461     Ветка препроцессора — #if SIMDE_ARM_SVE_VECTOR_SIZE >= 512
462       Записывает в r.m512i значение _mm512_maskz_and_epi64(simde_svbool_to_mmask8(pg), op1.m512i, op2.m512i)
463       Ветка препроцессора — #else
464         Записывает в r.m256i[0] значение _mm256_maskz_and_epi64(simde_svbool_to_mmask4(pg), op1.m256i[0], op2.m256i[0])
467     Возвращает r
468     Ветка препроцессора — #else
469       Возвращает simde_x_svsel_s64_z(pg, simde_svand_s64_x(pg, op1, op2))
```

<a id="sym-2101508"></a>

## simde_svand_s64_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 479 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_s64_m(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

AST · строки 479–496

```
480 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
481   Возвращает svand_s64_m(pg, op1, op2)
482   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && ((SIMDE_ARM_SVE_VECTOR_SIZE >= 512) || defined(SIMDE_X86_AVX512VL_NATIVE)) \
484     Объявляет — simde_svint64_t r;
486     Ветка препроцессора — #if SIMDE_ARM_SVE_VECTOR_SIZE >= 512
487       Записывает в r.m512i значение _mm512_mask_and_epi64(op1.m512i, simde_svbool_to_mmask8(pg), op1.m512i, op2.m512i)
488       Ветка препроцессора — #else
489         Записывает в r.m256i[0] значение _mm256_mask_and_epi64(op1.m256i[0], simde_svbool_to_mmask4(pg), op1.m256i[0], op2.m256i[0])
492     Возвращает r
493     Ветка препроцессора — #else
494       Возвращает simde_svsel_s64(pg, simde_svand_s64_x(pg, op1, op2), op1)
```

<a id="sym-2101509"></a>

## simde_svand_n_s64_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 504 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_n_s64_z(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

AST · строки 504–510

```
505 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
506   Возвращает svand_n_s64_z(pg, op1, op2)
507   Ветка препроцессора — #else
508     Возвращает simde_svand_s64_z(pg, op1, simde_svdup_n_s64(op2))
```

<a id="sym-2101510"></a>

## simde_svand_n_s64_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 518 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_n_s64_m(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

AST · строки 518–524

```
519 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
520   Возвращает svand_n_s64_m(pg, op1, op2)
521   Ветка препроцессора — #else
522     Возвращает simde_svand_s64_m(pg, op1, simde_svdup_n_s64(op2))
```

<a id="sym-2101511"></a>

## simde_svand_n_s64_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 532 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_n_s64_x(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

AST · строки 532–538

```
533 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
534   Возвращает svand_n_s64_x(pg, op1, op2)
535   Ветка препроцессора — #else
536     Возвращает simde_svand_s64_x(pg, op1, simde_svdup_n_s64(op2))
```

<a id="sym-2101512"></a>

## simde_svand_u8_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 546 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_u8_z(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 546–552

```
547 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
548   Возвращает svand_u8_z(pg, op1, op2)
549   Ветка препроцессора — #else
550     Возвращает simde_svreinterpret_u8_s8(simde_svand_s8_z(pg, simde_svreinterpret_s8_u8(op1), simde_svreinterpret_s8_u8(op2)))
```

<a id="sym-2101513"></a>

## simde_svand_u8_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 560 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_u8_m(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 560–566

```
561 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
562   Возвращает svand_u8_m(pg, op1, op2)
563   Ветка препроцессора — #else
564     Возвращает simde_svreinterpret_u8_s8(simde_svand_s8_m(pg, simde_svreinterpret_s8_u8(op1), simde_svreinterpret_s8_u8(op2)))
```

<a id="sym-2101514"></a>

## simde_svand_u8_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 574 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_u8_x(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 574–580

```
575 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
576   Возвращает svand_u8_x(pg, op1, op2)
577   Ветка препроцессора — #else
578     Возвращает simde_svreinterpret_u8_s8(simde_svand_s8_x(pg, simde_svreinterpret_s8_u8(op1), simde_svreinterpret_s8_u8(op2)))
```

<a id="sym-2101515"></a>

## simde_svand_n_u8_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 588 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_n_u8_z(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

AST · строки 588–594

```
589 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
590   Возвращает svand_n_u8_z(pg, op1, op2)
591   Ветка препроцессора — #else
592     Возвращает simde_svand_u8_z(pg, op1, simde_svdup_n_u8(op2))
```

<a id="sym-2101516"></a>

## simde_svand_n_u8_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 602 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_n_u8_m(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

AST · строки 602–608

```
603 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
604   Возвращает svand_n_u8_m(pg, op1, op2)
605   Ветка препроцессора — #else
606     Возвращает simde_svand_u8_m(pg, op1, simde_svdup_n_u8(op2))
```

<a id="sym-2101517"></a>

## simde_svand_n_u8_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 616 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_n_u8_x(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

AST · строки 616–622

```
617 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
618   Возвращает svand_n_u8_x(pg, op1, op2)
619   Ветка препроцессора — #else
620     Возвращает simde_svand_u8_x(pg, op1, simde_svdup_n_u8(op2))
```

<a id="sym-2101518"></a>

## simde_svand_u16_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 630 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_u16_z(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

AST · строки 630–636

```
631 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
632   Возвращает svand_u16_z(pg, op1, op2)
633   Ветка препроцессора — #else
634     Возвращает simde_svreinterpret_u16_s16(simde_svand_s16_z(pg, simde_svreinterpret_s16_u16(op1), simde_svreinterpret_s16_u16(op2)))
```

<a id="sym-2101519"></a>

## simde_svand_u16_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 644 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_u16_m(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

AST · строки 644–650

```
645 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
646   Возвращает svand_u16_m(pg, op1, op2)
647   Ветка препроцессора — #else
648     Возвращает simde_svreinterpret_u16_s16(simde_svand_s16_m(pg, simde_svreinterpret_s16_u16(op1), simde_svreinterpret_s16_u16(op2)))
```

<a id="sym-2101520"></a>

## simde_svand_u16_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 658 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_u16_x(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

AST · строки 658–664

```
659 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
660   Возвращает svand_u16_x(pg, op1, op2)
661   Ветка препроцессора — #else
662     Возвращает simde_svreinterpret_u16_s16(simde_svand_s16_x(pg, simde_svreinterpret_s16_u16(op1), simde_svreinterpret_s16_u16(op2)))
```

<a id="sym-2101521"></a>

## simde_svand_n_u16_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 672 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_n_u16_z(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

AST · строки 672–678

```
673 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
674   Возвращает svand_n_u16_z(pg, op1, op2)
675   Ветка препроцессора — #else
676     Возвращает simde_svand_u16_z(pg, op1, simde_svdup_n_u16(op2))
```

<a id="sym-2101522"></a>

## simde_svand_n_u16_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 686 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_n_u16_m(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

AST · строки 686–692

```
687 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
688   Возвращает svand_n_u16_m(pg, op1, op2)
689   Ветка препроцессора — #else
690     Возвращает simde_svand_u16_m(pg, op1, simde_svdup_n_u16(op2))
```

<a id="sym-2101523"></a>

## simde_svand_n_u16_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 700 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_n_u16_x(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

AST · строки 700–706

```
701 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
702   Возвращает svand_n_u16_x(pg, op1, op2)
703   Ветка препроцессора — #else
704     Возвращает simde_svand_u16_x(pg, op1, simde_svdup_n_u16(op2))
```

<a id="sym-2101524"></a>

## simde_svand_u32_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 714 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_u32_z(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

AST · строки 714–720

```
715 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
716   Возвращает svand_u32_z(pg, op1, op2)
717   Ветка препроцессора — #else
718     Возвращает simde_svreinterpret_u32_s32(simde_svand_s32_z(pg, simde_svreinterpret_s32_u32(op1), simde_svreinterpret_s32_u32(op2)))
```

<a id="sym-2101525"></a>

## simde_svand_u32_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 728 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_u32_m(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

AST · строки 728–734

```
729 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
730   Возвращает svand_u32_m(pg, op1, op2)
731   Ветка препроцессора — #else
732     Возвращает simde_svreinterpret_u32_s32(simde_svand_s32_m(pg, simde_svreinterpret_s32_u32(op1), simde_svreinterpret_s32_u32(op2)))
```

<a id="sym-2101526"></a>

## simde_svand_u32_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 742 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_u32_x(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

AST · строки 742–748

```
743 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
744   Возвращает svand_u32_x(pg, op1, op2)
745   Ветка препроцессора — #else
746     Возвращает simde_svreinterpret_u32_s32(simde_svand_s32_x(pg, simde_svreinterpret_s32_u32(op1), simde_svreinterpret_s32_u32(op2)))
```

<a id="sym-2101527"></a>

## simde_svand_n_u32_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 756 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_n_u32_z(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

AST · строки 756–762

```
757 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
758   Возвращает svand_n_u32_z(pg, op1, op2)
759   Ветка препроцессора — #else
760     Возвращает simde_svand_u32_z(pg, op1, simde_svdup_n_u32(op2))
```

<a id="sym-2101528"></a>

## simde_svand_n_u32_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 770 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_n_u32_m(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

AST · строки 770–776

```
771 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
772   Возвращает svand_n_u32_m(pg, op1, op2)
773   Ветка препроцессора — #else
774     Возвращает simde_svand_u32_m(pg, op1, simde_svdup_n_u32(op2))
```

<a id="sym-2101529"></a>

## simde_svand_n_u32_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 784 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_n_u32_x(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

AST · строки 784–790

```
785 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
786   Возвращает svand_n_u32_x(pg, op1, op2)
787   Ветка препроцессора — #else
788     Возвращает simde_svand_u32_x(pg, op1, simde_svdup_n_u32(op2))
```

<a id="sym-2101530"></a>

## simde_svand_u64_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 798 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_u64_z(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

AST · строки 798–804

```
799 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
800   Возвращает svand_u64_z(pg, op1, op2)
801   Ветка препроцессора — #else
802     Возвращает simde_svreinterpret_u64_s64(simde_svand_s64_z(pg, simde_svreinterpret_s64_u64(op1), simde_svreinterpret_s64_u64(op2)))
```

<a id="sym-2101531"></a>

## simde_svand_u64_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 812 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_u64_m(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

AST · строки 812–818

```
813 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
814   Возвращает svand_u64_m(pg, op1, op2)
815   Ветка препроцессора — #else
816     Возвращает simde_svreinterpret_u64_s64(simde_svand_s64_m(pg, simde_svreinterpret_s64_u64(op1), simde_svreinterpret_s64_u64(op2)))
```

<a id="sym-2101532"></a>

## simde_svand_u64_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 826 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_u64_x(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

AST · строки 826–832

```
827 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
828   Возвращает svand_u64_x(pg, op1, op2)
829   Ветка препроцессора — #else
830     Возвращает simde_svreinterpret_u64_s64(simde_svand_s64_x(pg, simde_svreinterpret_s64_u64(op1), simde_svreinterpret_s64_u64(op2)))
```

<a id="sym-2101533"></a>

## simde_svand_n_u64_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 840 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_n_u64_z(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

AST · строки 840–846

```
841 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
842   Возвращает svand_n_u64_z(pg, op1, op2)
843   Ветка препроцессора — #else
844     Возвращает simde_svand_u64_z(pg, op1, simde_svdup_n_u64(op2))
```

<a id="sym-2101534"></a>

## simde_svand_n_u64_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 854 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_n_u64_m(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

AST · строки 854–860

```
855 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
856   Возвращает svand_n_u64_m(pg, op1, op2)
857   Ветка препроцессора — #else
858     Возвращает simde_svand_u64_m(pg, op1, simde_svdup_n_u64(op2))
```

<a id="sym-2101535"></a>

## simde_svand_n_u64_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 868 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_n_u64_x(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

AST · строки 868–874

```
869 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
870   Возвращает svand_n_u64_x(pg, op1, op2)
871   Ветка препроцессора — #else
872     Возвращает simde_svand_u64_x(pg, op1, simde_svdup_n_u64(op2))
```

<a id="sym-2101536"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 881 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_z(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST · строки 881–881

```
881 Возвращает simde_svand_s8_z (pg, op1, op2)
```

<a id="sym-2101537"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 882 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_z(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

Возвращает результат simde_svand_s16_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–882

```
882 Возвращает simde_svand_s16_z(pg, op1, op2)
```

<a id="sym-2101538"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 883 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_z(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

Возвращает результат simde_svand_s32_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–883

```
883 Возвращает simde_svand_s32_z(pg, op1, op2)
```

<a id="sym-2101539"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 884 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_z(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

Возвращает результат simde_svand_s64_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–884

```
884 Возвращает simde_svand_s64_z(pg, op1, op2)
```

<a id="sym-2101540"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 885 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_z(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 885–885

```
885 Возвращает simde_svand_u8_z (pg, op1, op2)
```

<a id="sym-2101541"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 886 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_z(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

Возвращает результат simde_svand_u16_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–886

```
886 Возвращает simde_svand_u16_z(pg, op1, op2)
```

<a id="sym-2101542"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 887 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_z(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

Возвращает результат simde_svand_u32_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 887–887

```
887 Возвращает simde_svand_u32_z(pg, op1, op2)
```

<a id="sym-2101543"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 888 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_z(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

Возвращает результат simde_svand_u64_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–888

```
888 Возвращает simde_svand_u64_z(pg, op1, op2)
```

<a id="sym-2101544"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 890 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_m(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST · строки 890–890

```
890 Возвращает simde_svand_s8_m (pg, op1, op2)
```

<a id="sym-2101545"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 891 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_m(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

Возвращает результат simde_svand_s16_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–891

```
891 Возвращает simde_svand_s16_m(pg, op1, op2)
```

<a id="sym-2101546"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 892 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_m(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

Возвращает результат simde_svand_s32_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–892

```
892 Возвращает simde_svand_s32_m(pg, op1, op2)
```

<a id="sym-2101547"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 893 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_m(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

Возвращает результат simde_svand_s64_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–893

```
893 Возвращает simde_svand_s64_m(pg, op1, op2)
```

<a id="sym-2101548"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 894 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_m(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 894–894

```
894 Возвращает simde_svand_u8_m (pg, op1, op2)
```

<a id="sym-2101549"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 895 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_m(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

Возвращает результат simde_svand_u16_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 895–895

```
895 Возвращает simde_svand_u16_m(pg, op1, op2)
```

<a id="sym-2101550"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 896 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_m(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

Возвращает результат simde_svand_u32_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 896–896

```
896 Возвращает simde_svand_u32_m(pg, op1, op2)
```

<a id="sym-2101551"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 897 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_m(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

Возвращает результат simde_svand_u64_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–897

```
897 Возвращает simde_svand_u64_m(pg, op1, op2)
```

<a id="sym-2101552"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 899 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_x(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST · строки 899–899

```
899 Возвращает simde_svand_s8_x (pg, op1, op2)
```

<a id="sym-2101553"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 900 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_x(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

Возвращает результат simde_svand_s16_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 900–900

```
900 Возвращает simde_svand_s16_x(pg, op1, op2)
```

<a id="sym-2101554"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 901 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_x(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

Возвращает результат simde_svand_s32_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–901

```
901 Возвращает simde_svand_s32_x(pg, op1, op2)
```

<a id="sym-2101555"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 902 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_x(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

Возвращает результат simde_svand_s64_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–902

```
902 Возвращает simde_svand_s64_x(pg, op1, op2)
```

<a id="sym-2101556"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 903 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_x(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 903–903

```
903 Возвращает simde_svand_u8_x (pg, op1, op2)
```

<a id="sym-2101557"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 904 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_x(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

Возвращает результат simde_svand_u16_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–904

```
904 Возвращает simde_svand_u16_x(pg, op1, op2)
```

<a id="sym-2101558"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 905 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_x(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

Возвращает результат simde_svand_u32_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 905–905

```
905 Возвращает simde_svand_u32_x(pg, op1, op2)
```

<a id="sym-2101559"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 906 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_x(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

Возвращает результат simde_svand_u64_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 906–906

```
906 Возвращает simde_svand_u64_x(pg, op1, op2)
```

<a id="sym-2101560"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 908 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_z(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

Возвращает результат simde_svand_n_s8_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 908–908

```
908 Возвращает simde_svand_n_s8_z(pg, op1, op2)
```

<a id="sym-2101561"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 909 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_z(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

Возвращает результат simde_svand_n_s16_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–909

```
909 Возвращает simde_svand_n_s16_z(pg, op1, op2)
```

<a id="sym-2101562"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 910 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_z(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

Возвращает результат simde_svand_n_s32_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–910

```
910 Возвращает simde_svand_n_s32_z(pg, op1, op2)
```

<a id="sym-2101563"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 911 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_z(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

Возвращает результат simde_svand_n_s64_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 911–911

```
911 Возвращает simde_svand_n_s64_z(pg, op1, op2)
```

<a id="sym-2101564"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 912 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_z(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

Возвращает результат simde_svand_n_u8_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–912

```
912 Возвращает simde_svand_n_u8_z(pg, op1, op2)
```

<a id="sym-2101565"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 913 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_z(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

Возвращает результат simde_svand_n_u16_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 913–913

```
913 Возвращает simde_svand_n_u16_z(pg, op1, op2)
```

<a id="sym-2101566"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 914 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_z(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

Возвращает результат simde_svand_n_u32_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–914

```
914 Возвращает simde_svand_n_u32_z(pg, op1, op2)
```

<a id="sym-2101567"></a>

## simde_svand_z

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 915 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_z(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

Возвращает результат simde_svand_n_u64_z с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–915

```
915 Возвращает simde_svand_n_u64_z(pg, op1, op2)
```

<a id="sym-2101568"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 917 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_m(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

Возвращает результат simde_svand_n_s8_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 917–917

```
917 Возвращает simde_svand_n_s8_m(pg, op1, op2)
```

<a id="sym-2101569"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 918 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_m(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

Возвращает результат simde_svand_n_s16_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 918–918

```
918 Возвращает simde_svand_n_s16_m(pg, op1, op2)
```

<a id="sym-2101570"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 919 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_m(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

Возвращает результат simde_svand_n_s32_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–919

```
919 Возвращает simde_svand_n_s32_m(pg, op1, op2)
```

<a id="sym-2101571"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 920 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_m(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

Возвращает результат simde_svand_n_s64_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 920–920

```
920 Возвращает simde_svand_n_s64_m(pg, op1, op2)
```

<a id="sym-2101572"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 921 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_m(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

Возвращает результат simde_svand_n_u8_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 921–921

```
921 Возвращает simde_svand_n_u8_m(pg, op1, op2)
```

<a id="sym-2101573"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 922 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_m(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

Возвращает результат simde_svand_n_u16_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–922

```
922 Возвращает simde_svand_n_u16_m(pg, op1, op2)
```

<a id="sym-2101574"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 923 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_m(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

Возвращает результат simde_svand_n_u32_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 923–923

```
923 Возвращает simde_svand_n_u32_m(pg, op1, op2)
```

<a id="sym-2101575"></a>

## simde_svand_m

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 924 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_m(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

Возвращает результат simde_svand_n_u64_m с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 924–924

```
924 Возвращает simde_svand_n_u64_m(pg, op1, op2)
```

<a id="sym-2101576"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 926 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svand_x(simde_svbool_t pg,simde_svint8_t op1,int8_t op2)
```

Возвращает результат simde_svand_n_s8_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 926–926

```
926 Возвращает simde_svand_n_s8_x(pg, op1, op2)
```

<a id="sym-2101577"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 927 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svand_x(simde_svbool_t pg,simde_svint16_t op1,int16_t op2)
```

Возвращает результат simde_svand_n_s16_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–927

```
927 Возвращает simde_svand_n_s16_x(pg, op1, op2)
```

<a id="sym-2101578"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 928 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svand_x(simde_svbool_t pg,simde_svint32_t op1,int32_t op2)
```

Возвращает результат simde_svand_n_s32_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–928

```
928 Возвращает simde_svand_n_s32_x(pg, op1, op2)
```

<a id="sym-2101579"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 929 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svand_x(simde_svbool_t pg,simde_svint64_t op1,int64_t op2)
```

Возвращает результат simde_svand_n_s64_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–929

```
929 Возвращает simde_svand_n_s64_x(pg, op1, op2)
```

<a id="sym-2101580"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 930 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svand_x(simde_svbool_t pg,simde_svuint8_t op1,uint8_t op2)
```

Возвращает результат simde_svand_n_u8_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 930–930

```
930 Возвращает simde_svand_n_u8_x(pg, op1, op2)
```

<a id="sym-2101581"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 931 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svand_x(simde_svbool_t pg,simde_svuint16_t op1,uint16_t op2)
```

Возвращает результат simde_svand_n_u16_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 931–931

```
931 Возвращает simde_svand_n_u16_x(pg, op1, op2)
```

<a id="sym-2101582"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 932 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svand_x(simde_svbool_t pg,simde_svuint32_t op1,uint32_t op2)
```

Возвращает результат simde_svand_n_u32_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–932

```
932 Возвращает simde_svand_n_u32_x(pg, op1, op2)
```

<a id="sym-2101583"></a>

## simde_svand_x

Source/ThirdParty/simde/include/simde/arm/sve/and.h, строка 933 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svand_x(simde_svbool_t pg,simde_svuint64_t op1,uint64_t op2)
```

Возвращает результат simde_svand_n_u64_x с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 933–933

```
933 Возвращает simde_svand_n_u64_x(pg, op1, op2)
```

<a id="sym-2101584"></a>

## simde_svcmplt_s8

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 37 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt_s8(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

AST с фрагментами · строки 37–72

```
38 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
39   Возвращает svcmplt_s8(pg, op1, op2)
40   Ветка препроцессора — #else
41     Объявляет — simde_svbool_t r;
43     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
45       Записывает в r значение simde_svbool_from_mmask64(_mm512_mask_cmplt_epi8_mask(simde_svbool_to_mmask64(pg), op1.m512i, op2.m512i))
46       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
48         Записывает в r значение simde_svbool_from_mmask32(_mm256_mask_cmplt_epi8_mask(simde_svbool_to_mmask32(pg), op1.m256i[0], op2.m256i[0]))
49         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
50           Записывает в r.neon_i8 значение vandq_s8(pg.neon_i8, vreinterpretq_s8_u8(vcltq_s8(op1.neon, op2.neon)))
51           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
52             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
53               Записывает в r.m128i[i] значение _mm_and_si128(pg.m128i[i], _mm_cmplt_epi8(op1.m128i[i], op2.m128i[i]))
55             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
56               Записывает в r.altivec_b8 значение vec_and(pg.altivec_b8, vec_cmplt(op1.altivec, op2.altivec))
57               Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
58                 Записывает в r.altivec_b8 значение pg.altivec_b8 & vec_cmplt(op1.altivec, op2.altivec)
59                 Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
60                   Записывает в r.v128 значение wasm_v128_and(pg.v128, wasm_i8x16_lt(op1.v128, op2.v128))
61                   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
62                     Записывает в r.values_i8 значение pg.values_i8 & HEDLEY_REINTERPRET_CAST(__typeof__(r.values_i8), op1.values < op2.values)
63                     Ветка препроцессора — #else
64                       Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
65                       Операция — i
65                       Фрагмент с неоднозначным синтаксисом — i++)
66                       Записывает в r.values_i8[i] значение pg.values_i8[i] & ((op1.values[i] < op2.values[i]) ? ~INT8_C(0) : INT8_C(0))
70     Возвращает r
```

<a id="sym-2101585"></a>

## simde_svcmplt_s16

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 80 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt_s16(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

AST с фрагментами · строки 80–115

```
81 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
82   Возвращает svcmplt_s16(pg, op1, op2)
83   Ветка препроцессора — #else
84     Объявляет — simde_svbool_t r;
86     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
88       Записывает в r значение simde_svbool_from_mmask32(_mm512_mask_cmplt_epi16_mask(simde_svbool_to_mmask32(pg), op1.m512i, op2.m512i))
89       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
91         Записывает в r значение simde_svbool_from_mmask16(_mm256_mask_cmplt_epi16_mask(simde_svbool_to_mmask16(pg), op1.m256i[0], op2.m256i[0]))
92         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
93           Записывает в r.neon_i16 значение vandq_s16(pg.neon_i16, vreinterpretq_s16_u16(vcltq_s16(op1.neon, op2.neon)))
94           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
95             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
96               Записывает в r.m128i[i] значение _mm_and_si128(pg.m128i[i], _mm_cmplt_epi16(op1.m128i[i], op2.m128i[i]))
98             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
99               Записывает в r.altivec_b16 значение vec_and(pg.altivec_b16, vec_cmplt(op1.altivec, op2.altivec))
100               Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
101                 Записывает в r.altivec_b16 значение pg.altivec_b16 & vec_cmplt(op1.altivec, op2.altivec)
102                 Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
103                   Записывает в r.v128 значение wasm_v128_and(pg.v128, wasm_i16x8_lt(op1.v128, op2.v128))
104                   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
105                     Записывает в r.values_i16 значение pg.values_i16 & HEDLEY_REINTERPRET_CAST(__typeof__(r.values_i16), op1.values < op2.values)
106                     Ветка препроцессора — #else
107                       Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
108                       Операция — i
108                       Фрагмент с неоднозначным синтаксисом — i++)
109                       Записывает в r.values_i16[i] значение pg.values_i16[i] & ((op1.values[i] < op2.values[i]) ? ~INT16_C(0) : INT16_C(0))
113     Возвращает r
```

<a id="sym-2101586"></a>

## simde_svcmplt_s32

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt_s32(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

AST с фрагментами · строки 123–158

```
124 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
125   Возвращает svcmplt_s32(pg, op1, op2)
126   Ветка препроцессора — #else
127     Объявляет — simde_svbool_t r;
129     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
131       Записывает в r значение simde_svbool_from_mmask16(_mm512_mask_cmplt_epi32_mask(simde_svbool_to_mmask16(pg), op1.m512i, op2.m512i))
132       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
134         Записывает в r значение simde_svbool_from_mmask8(_mm256_mask_cmplt_epi32_mask(simde_svbool_to_mmask8(pg), op1.m256i[0], op2.m256i[0]))
135         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
136           Записывает в r.neon_i32 значение vandq_s32(pg.neon_i32, vreinterpretq_s32_u32(vcltq_s32(op1.neon, op2.neon)))
137           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
138             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
139               Записывает в r.m128i[i] значение _mm_and_si128(pg.m128i[i], _mm_cmplt_epi32(op1.m128i[i], op2.m128i[i]))
141             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
142               Записывает в r.altivec_b32 значение vec_and(pg.altivec_b32, vec_cmplt(op1.altivec, op2.altivec))
143               Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
144                 Записывает в r.altivec_b32 значение pg.altivec_b32 & vec_cmplt(op1.altivec, op2.altivec)
145                 Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
146                   Записывает в r.v128 значение wasm_v128_and(pg.v128, wasm_i32x4_lt(op1.v128, op2.v128))
147                   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
148                     Записывает в r.values_i32 значение pg.values_i32 & HEDLEY_REINTERPRET_CAST(__typeof__(r.values_i32), op1.values < op2.values)
149                     Ветка препроцессора — #else
150                       Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
151                       Операция — i
151                       Фрагмент с неоднозначным синтаксисом — i++)
152                       Записывает в r.values_i32[i] значение pg.values_i32[i] & ((op1.values[i] < op2.values[i]) ? ~INT32_C(0) : INT32_C(0))
156     Возвращает r
```

<a id="sym-2101587"></a>

## simde_svcmplt_s64

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 166 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt_s64(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

AST с фрагментами · строки 166–197

```
167 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
168   Возвращает svcmplt_s64(pg, op1, op2)
169   Ветка препроцессора — #else
170     Объявляет — simde_svbool_t r;
172     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
174       Записывает в r значение simde_svbool_from_mmask8(_mm512_mask_cmplt_epi64_mask(simde_svbool_to_mmask8(pg), op1.m512i, op2.m512i))
175       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
177         Записывает в r значение simde_svbool_from_mmask4(_mm256_mask_cmplt_epi64_mask(simde_svbool_to_mmask4(pg), op1.m256i[0], op2.m256i[0]))
178         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A64V8_NATIVE)
179           Записывает в r.neon_i64 значение vandq_s64(pg.neon_i64, vreinterpretq_s64_u64(vcltq_s64(op1.neon, op2.neon)))
180           Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
181             Записывает в r.altivec_b64 значение vec_and(pg.altivec_b64, vec_cmplt(op1.altivec, op2.altivec))
182             Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
183               Записывает в r.altivec_b64 значение pg.altivec_b64 & vec_cmplt(op1.altivec, op2.altivec)
184               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE) && defined(SIMDE_WASM_TODO)
185                 Записывает в r.v128 значение wasm_v128_and(pg.v128, wasm_i64x2_lt(op1.v128, op2.v128))
186                 Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
187                   Записывает в r.values_i64 значение pg.values_i64 & HEDLEY_REINTERPRET_CAST(__typeof__(r.values_i64), op1.values < op2.values)
188                   Ветка препроцессора — #else
189                     Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
190                     Операция — i
190                     Фрагмент с неоднозначным синтаксисом — i++)
191                     Записывает в r.values_i64[i] значение pg.values_i64[i] & ((op1.values[i] < op2.values[i]) ? ~INT64_C(0) : INT64_C(0))
195     Возвращает r
```

<a id="sym-2101588"></a>

## simde_svcmplt_u8

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 205 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt_u8(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

AST с фрагментами · строки 205–236

```
206 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
207   Возвращает svcmplt_u8(pg, op1, op2)
208   Ветка препроцессора — #else
209     Объявляет — simde_svbool_t r;
211     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
213       Записывает в r значение simde_svbool_from_mmask64(_mm512_mask_cmplt_epu8_mask(simde_svbool_to_mmask64(pg), op1.m512i, op2.m512i))
214       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
216         Записывает в r значение simde_svbool_from_mmask32(_mm256_mask_cmplt_epu8_mask(simde_svbool_to_mmask32(pg), op1.m256i[0], op2.m256i[0]))
217         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
218           Записывает в r.neon_u8 значение vandq_u8(pg.neon_u8, vcltq_u8(op1.neon, op2.neon))
219           Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
220             Записывает в r.altivec_b8 значение vec_and(pg.altivec_b8, vec_cmplt(op1.altivec, op2.altivec))
221             Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
222               Записывает в r.altivec_b8 значение pg.altivec_b8 & vec_cmplt(op1.altivec, op2.altivec)
223               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
224                 Записывает в r.v128 значение wasm_v128_and(pg.v128, wasm_u8x16_lt(op1.v128, op2.v128))
225                 Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
226                   Записывает в r.values_u8 значение pg.values_u8 & HEDLEY_REINTERPRET_CAST(__typeof__(r.values_u8), op1.values < op2.values)
227                   Ветка препроцессора — #else
228                     Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
229                     Операция — i
229                     Фрагмент с неоднозначным синтаксисом — i++)
230                     Записывает в r.values_u8[i] значение pg.values_u8[i] & ((op1.values[i] < op2.values[i]) ? ~UINT8_C(0) : UINT8_C(0))
234     Возвращает r
```

<a id="sym-2101589"></a>

## simde_svcmplt_u16

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 244 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt_u16(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

AST с фрагментами · строки 244–275

```
245 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
246   Возвращает svcmplt_u16(pg, op1, op2)
247   Ветка препроцессора — #else
248     Объявляет — simde_svbool_t r;
250     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
252       Записывает в r значение simde_svbool_from_mmask32(_mm512_mask_cmplt_epu16_mask(simde_svbool_to_mmask32(pg), op1.m512i, op2.m512i))
253       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
255         Записывает в r значение simde_svbool_from_mmask16(_mm256_mask_cmplt_epu16_mask(simde_svbool_to_mmask16(pg), op1.m256i[0], op2.m256i[0]))
256         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
257           Записывает в r.neon_u16 значение vandq_u16(pg.neon_u16, vcltq_u16(op1.neon, op2.neon))
258           Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
259             Записывает в r.altivec_b16 значение vec_and(pg.altivec_b16, vec_cmplt(op1.altivec, op2.altivec))
260             Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
261               Записывает в r.altivec_b16 значение pg.altivec_b16 & vec_cmplt(op1.altivec, op2.altivec)
262               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
263                 Записывает в r.v128 значение wasm_v128_and(pg.v128, wasm_u16x8_lt(op1.v128, op2.v128))
264                 Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
265                   Записывает в r.values_u16 значение pg.values_u16 & HEDLEY_REINTERPRET_CAST(__typeof__(r.values_u16), op1.values < op2.values)
266                   Ветка препроцессора — #else
267                     Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
268                     Операция — i
268                     Фрагмент с неоднозначным синтаксисом — i++)
269                     Записывает в r.values_u16[i] значение pg.values_u16[i] & ((op1.values[i] < op2.values[i]) ? ~UINT16_C(0) : UINT16_C(0))
273     Возвращает r
```

<a id="sym-2101590"></a>

## simde_svcmplt_u32

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 283 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt_u32(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

AST с фрагментами · строки 283–314

```
284 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
285   Возвращает svcmplt_u32(pg, op1, op2)
286   Ветка препроцессора — #else
287     Объявляет — simde_svbool_t r;
289     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
291       Записывает в r значение simde_svbool_from_mmask16(_mm512_mask_cmplt_epu32_mask(simde_svbool_to_mmask16(pg), op1.m512i, op2.m512i))
292       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
294         Записывает в r значение simde_svbool_from_mmask8(_mm256_mask_cmplt_epu32_mask(simde_svbool_to_mmask8(pg), op1.m256i[0], op2.m256i[0]))
295         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
296           Записывает в r.neon_u32 значение vandq_u32(pg.neon_u32, vcltq_u32(op1.neon, op2.neon))
297           Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
298             Записывает в r.altivec_b32 значение vec_and(pg.altivec_b32, vec_cmplt(op1.altivec, op2.altivec))
299             Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
300               Записывает в r.altivec_b32 значение pg.altivec_b32 & vec_cmplt(op1.altivec, op2.altivec)
301               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
302                 Записывает в r.v128 значение wasm_v128_and(pg.v128, wasm_u32x4_lt(op1.v128, op2.v128))
303                 Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
304                   Записывает в r.values_u32 значение pg.values_u32 & HEDLEY_REINTERPRET_CAST(__typeof__(r.values_u32), op1.values < op2.values)
305                   Ветка препроцессора — #else
306                     Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
307                     Операция — i
307                     Фрагмент с неоднозначным синтаксисом — i++)
308                     Записывает в r.values_u32[i] значение pg.values_u32[i] & ((op1.values[i] < op2.values[i]) ? ~UINT32_C(0) : UINT32_C(0))
312     Возвращает r
```

<a id="sym-2101591"></a>

## simde_svcmplt_u64

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 322 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt_u64(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

AST с фрагментами · строки 322–353

```
323 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
324   Возвращает svcmplt_u64(pg, op1, op2)
325   Ветка препроцессора — #else
326     Объявляет — simde_svbool_t r;
328     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
330       Записывает в r значение simde_svbool_from_mmask8(_mm512_mask_cmplt_epu64_mask(simde_svbool_to_mmask8(pg), op1.m512i, op2.m512i))
331       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
333         Записывает в r значение simde_svbool_from_mmask4(_mm256_mask_cmplt_epu64_mask(simde_svbool_to_mmask4(pg), op1.m256i[0], op2.m256i[0]))
334         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A64V8_NATIVE)
335           Записывает в r.neon_u64 значение vandq_u64(pg.neon_u64, vcltq_u64(op1.neon, op2.neon))
336           Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
337             Записывает в r.altivec_b64 значение vec_and(pg.altivec_b64, vec_cmplt(op1.altivec, op2.altivec))
338             Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
339               Записывает в r.altivec_b64 значение pg.altivec_b64 & vec_cmplt(op1.altivec, op2.altivec)
340               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE) && defined(SIMDE_WASM_TODO)
341                 Записывает в r.v128 значение wasm_v128_and(pg.v128, wasm_u64x2_lt(op1.v128, op2.v128))
342                 Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
343                   Записывает в r.values_u64 значение pg.values_u64 & HEDLEY_REINTERPRET_CAST(__typeof__(r.values_u64), op1.values < op2.values)
344                   Ветка препроцессора — #else
345                     Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
346                     Операция — i
346                     Фрагмент с неоднозначным синтаксисом — i++)
347                     Записывает в r.values_u64[i] значение pg.values_u64[i] & ((op1.values[i] < op2.values[i]) ? ~UINT64_C(0) : UINT64_C(0))
351     Возвращает r
```

<a id="sym-2101592"></a>

## simde_svcmplt_f32

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 361 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt_f32(simde_svbool_t pg,simde_svfloat32_t op1,simde_svfloat32_t op2)
```

AST с фрагментами · строки 361–396

```
362 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
363   Возвращает svcmplt_f32(pg, op1, op2)
364   Ветка препроцессора — #else
365     Объявляет — simde_svbool_t r;
367     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
369       Записывает в r значение simde_svbool_from_mmask16(_mm512_mask_cmp_ps_mask(simde_svbool_to_mmask16(pg), op1.m512, op2.m512, _CMP_LT_OQ))
370       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
372         Записывает в r значение simde_svbool_from_mmask8(_mm256_mask_cmp_ps_mask(simde_svbool_to_mmask8(pg), op1.m256[0], op2.m256[0], _CMP_LT_OQ))
373         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
374           Записывает в r.neon_u32 значение vandq_u32(pg.neon_u32, vcltq_f32(op1.neon, op2.neon))
375           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
376             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
377               Записывает в r.m128i[i] значение _mm_castps_si128(_mm_and_ps(_mm_castsi128_ps(pg.m128i[i]), _mm_cmplt_ps(op1.m128[i], op2.m128[i])))
379             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
380               Записывает в r.altivec_b32 значение vec_and(pg.altivec_b32, vec_cmplt(op1.altivec, op2.altivec))
381               Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
382                 Записывает в r.altivec_b32 значение pg.altivec_b32 & vec_cmplt(op1.altivec, op2.altivec)
383                 Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
384                   Записывает в r.v128 значение wasm_v128_and(pg.v128, wasm_f32x4_lt(op1.v128, op2.v128))
385                   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
386                     Записывает в r.values_i32 значение pg.values_i32 & HEDLEY_REINTERPRET_CAST(__typeof__(r.values_i32), op1.values < op2.values)
387                     Ветка препроцессора — #else
388                       Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
389                       Операция — i
389                       Фрагмент с неоднозначным синтаксисом — i++)
390                       Записывает в r.values_i32[i] значение pg.values_i32[i] & ((op1.values[i] < op2.values[i]) ? ~INT32_C(0) : INT32_C(0))
394     Возвращает r
```

<a id="sym-2101593"></a>

## simde_svcmplt_f64

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 404 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt_f64(simde_svbool_t pg,simde_svfloat64_t op1,simde_svfloat64_t op2)
```

AST с фрагментами · строки 404–437

```
405 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
406   Возвращает svcmplt_f64(pg, op1, op2)
407   Ветка препроцессора — #else
408     Объявляет — simde_svbool_t r;
410     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
412       Записывает в r значение simde_svbool_from_mmask8(_mm512_mask_cmp_pd_mask(simde_svbool_to_mmask8(pg), op1.m512d, op2.m512d, _CMP_LT_OQ))
413       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
415         Записывает в r значение simde_svbool_from_mmask4(_mm256_mask_cmp_pd_mask(simde_svbool_to_mmask4(pg), op1.m256d[0], op2.m256d[0], _CMP_LT_OQ))
416         Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A64V8_NATIVE)
417           Записывает в r.neon_u64 значение vandq_u64(pg.neon_u64, vcltq_f64(op1.neon, op2.neon))
418           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
419             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
420               Записывает в r.m128i[i] значение _mm_castpd_si128(_mm_and_pd(_mm_castsi128_pd(pg.m128i[i]), _mm_cmplt_pd(op1.m128d[i], op2.m128d[i])))
422             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
423               Записывает в r.altivec_b64 значение pg.altivec_b64 & vec_cmplt(op1.altivec, op2.altivec)
424               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE) && defined(SIMDE_WASM_TODO)
425                 Записывает в r.v128 значение wasm_v128_and(pg.v128, wasm_f64x2_lt(op1.v128, op2.v128))
426                 Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
427                   Записывает в r.values_i64 значение pg.values_i64 & HEDLEY_REINTERPRET_CAST(__typeof__(r.values_i64), op1.values < op2.values)
428                   Ветка препроцессора — #else
429                     Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
430                     Операция — i
430                     Фрагмент с неоднозначным синтаксисом — i++)
431                     Записывает в r.values_i64[i] значение pg.values_i64[i] & ((op1.values[i] < op2.values[i]) ? ~INT64_C(0) : INT64_C(0))
435     Возвращает r
```

<a id="sym-2101594"></a>

## simde_svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 444 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt(simde_svbool_t pg,simde_svint8_t op1,simde_svint8_t op2)
```

Возвращает результат simde_svcmplt_s8 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–444

```
444 Возвращает simde_svcmplt_s8(pg, op1, op2)
```

<a id="sym-2101595"></a>

## simde_svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 445 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt(simde_svbool_t pg,simde_svint16_t op1,simde_svint16_t op2)
```

Возвращает результат simde_svcmplt_s16 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–445

```
445 Возвращает simde_svcmplt_s16(pg, op1, op2)
```

<a id="sym-2101596"></a>

## simde_svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 446 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt(simde_svbool_t pg,simde_svint32_t op1,simde_svint32_t op2)
```

Возвращает результат simde_svcmplt_s32 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–446

```
446 Возвращает simde_svcmplt_s32(pg, op1, op2)
```

<a id="sym-2101597"></a>

## simde_svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 447 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt(simde_svbool_t pg,simde_svint64_t op1,simde_svint64_t op2)
```

Возвращает результат simde_svcmplt_s64 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–447

```
447 Возвращает simde_svcmplt_s64(pg, op1, op2)
```

<a id="sym-2101598"></a>

## simde_svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 448 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt(simde_svbool_t pg,simde_svuint8_t op1,simde_svuint8_t op2)
```

Возвращает результат simde_svcmplt_u8 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–448

```
448 Возвращает simde_svcmplt_u8(pg, op1, op2)
```

<a id="sym-2101599"></a>

## simde_svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 449 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt(simde_svbool_t pg,simde_svuint16_t op1,simde_svuint16_t op2)
```

Возвращает результат simde_svcmplt_u16 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–449

```
449 Возвращает simde_svcmplt_u16(pg, op1, op2)
```

<a id="sym-2101600"></a>

## simde_svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 450 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt(simde_svbool_t pg,simde_svuint32_t op1,simde_svuint32_t op2)
```

Возвращает результат simde_svcmplt_u32 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–450

```
450 Возвращает simde_svcmplt_u32(pg, op1, op2)
```

<a id="sym-2101601"></a>

## simde_svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 451 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt(simde_svbool_t pg,simde_svuint64_t op1,simde_svuint64_t op2)
```

Возвращает результат simde_svcmplt_u64 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает simde_svcmplt_u64(pg, op1, op2)
```

<a id="sym-2101602"></a>

## simde_svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 452 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt(simde_svbool_t pg,simde_svfloat32_t op1,simde_svfloat32_t op2)
```

Возвращает результат simde_svcmplt_f32 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–452

```
452 Возвращает simde_svcmplt_f32(pg, op1, op2)
```

<a id="sym-2101603"></a>

## simde_svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 453 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svcmplt(simde_svbool_t pg,simde_svfloat64_t op1,simde_svfloat64_t op2)
```

Возвращает результат simde_svcmplt_f64 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–453

```
453 Возвращает simde_svcmplt_f64(pg, op1, op2)
```

<a id="sym-2101604"></a>

## svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 456 · function

```
SIMDE_FUNCTION_ATTRIBUTES svbool_t svcmplt(svbool_t pg,svint8_t op1,svint8_t op2)
```

Возвращает результат svcmplt_s8 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–456

```
456 Возвращает svcmplt_s8(pg, op1, op2)
```

<a id="sym-2101605"></a>

## svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 457 · function

```
SIMDE_FUNCTION_ATTRIBUTES svbool_t svcmplt(svbool_t pg,svint16_t op1,svint16_t op2)
```

Возвращает результат svcmplt_s16 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–457

```
457 Возвращает svcmplt_s16(pg, op1, op2)
```

<a id="sym-2101606"></a>

## svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 458 · function

```
SIMDE_FUNCTION_ATTRIBUTES svbool_t svcmplt(svbool_t pg,svint32_t op1,svint32_t op2)
```

Возвращает результат svcmplt_s32 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–458

```
458 Возвращает svcmplt_s32(pg, op1, op2)
```

<a id="sym-2101607"></a>

## svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 459 · function

```
SIMDE_FUNCTION_ATTRIBUTES svbool_t svcmplt(svbool_t pg,svint64_t op1,svint64_t op2)
```

Возвращает результат svcmplt_s64 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–459

```
459 Возвращает svcmplt_s64(pg, op1, op2)
```

<a id="sym-2101608"></a>

## svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 460 · function

```
SIMDE_FUNCTION_ATTRIBUTES svbool_t svcmplt(svbool_t pg,svuint8_t op1,svuint8_t op2)
```

Возвращает результат svcmplt_u8 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–460

```
460 Возвращает svcmplt_u8(pg, op1, op2)
```

<a id="sym-2101609"></a>

## svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 461 · function

```
SIMDE_FUNCTION_ATTRIBUTES svbool_t svcmplt(svbool_t pg,svuint16_t op1,svuint16_t op2)
```

Возвращает результат svcmplt_u16 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–461

```
461 Возвращает svcmplt_u16(pg, op1, op2)
```

<a id="sym-2101610"></a>

## svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 462 · function

```
SIMDE_FUNCTION_ATTRIBUTES svbool_t svcmplt(svbool_t pg,svuint32_t op1,svuint32_t op2)
```

Возвращает результат svcmplt_u32 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–462

```
462 Возвращает svcmplt_u32(pg, op1, op2)
```

<a id="sym-2101611"></a>

## svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 463 · function

```
SIMDE_FUNCTION_ATTRIBUTES svbool_t svcmplt(svbool_t pg,svuint64_t op1,svuint64_t op2)
```

Возвращает результат svcmplt_u64 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–463

```
463 Возвращает svcmplt_u64(pg, op1, op2)
```

<a id="sym-2101612"></a>

## svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 464 · function

```
SIMDE_FUNCTION_ATTRIBUTES svbool_t svcmplt(svbool_t pg,svfloat32_t op1,svfloat32_t op2)
```

Возвращает результат svcmplt_f32 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает svcmplt_f32(pg, op1, op2)
```

<a id="sym-2101613"></a>

## svcmplt

Source/ThirdParty/simde/include/simde/arm/sve/cmplt.h, строка 465 · function

```
SIMDE_FUNCTION_ATTRIBUTES svbool_t svcmplt(svbool_t pg,svfloat64_t op1,svfloat64_t op2)
```

Возвращает результат svcmplt_f64 с аргументами pg, op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–465

```
465 Возвращает svcmplt_f64(pg, op1, op2)
```

<a id="sym-2101614"></a>

## simde_svcntb

Source/ThirdParty/simde/include/simde/arm/sve/cnt.h, строка 37 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_svcntb(void)
```

AST · строки 37–43

```
38 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
39   Возвращает svcntb()
40   Ветка препроцессора — #else
41     Возвращает sizeof(simde_svint8_t) / sizeof(int8_t)
```

<a id="sym-2101615"></a>

## simde_svcnth

Source/ThirdParty/simde/include/simde/arm/sve/cnt.h, строка 51 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_svcnth(void)
```

AST · строки 51–57

```
52 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
53   Возвращает svcnth()
54   Ветка препроцессора — #else
55     Возвращает sizeof(simde_svint16_t) / sizeof(int16_t)
```

<a id="sym-2101616"></a>

## simde_svcntw

Source/ThirdParty/simde/include/simde/arm/sve/cnt.h, строка 65 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_svcntw(void)
```

AST · строки 65–71

```
66 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
67   Возвращает svcntw()
68   Ветка препроцессора — #else
69     Возвращает sizeof(simde_svint32_t) / sizeof(int32_t)
```

<a id="sym-2101617"></a>

## simde_svcntd

Source/ThirdParty/simde/include/simde/arm/sve/cnt.h, строка 79 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_svcntd(void)
```

AST · строки 79–85

```
80 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
81   Возвращает svcntd()
82   Ветка препроцессора — #else
83     Возвращает sizeof(simde_svint64_t) / sizeof(int64_t)
```

<a id="sym-2101618"></a>

## simde_svdup_n_s8

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 39 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svdup_n_s8(int8_t op)
```

AST с фрагментами · строки 39–70

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
41   Возвращает svdup_n_s8(op)
42   Ветка препроцессора — #else
43     Объявляет — simde_svint8_t r;
45     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
46       Записывает в r.neon значение vdupq_n_s8(op)
47       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
48         Записывает в r.m512i значение _mm512_set1_epi8(op)
49         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
50           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
51             Записывает в r.m256i[i] значение _mm256_set1_epi8(op)
53           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
54             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
55               Записывает в r.m128i[i] значение _mm_set1_epi8(op)
57             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
58               Записывает в r.altivec значение vec_splats(op)
59               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
60                 Записывает в r.v128 значение wasm_i8x16_splat(op)
61                 Ветка препроцессора — #else
62                   Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
63                   Операция — i
63                   Фрагмент с неоднозначным синтаксисом — i++)
64                   Записывает в r.values[i] значение op
68     Возвращает r
```

<a id="sym-2101619"></a>

## simde_svdup_s8

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 78 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svdup_s8(int8_t op)
```

Возвращает результат simde_svdup_n_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает simde_svdup_n_s8(op)
```

<a id="sym-2101620"></a>

## simde_svdup_n_s8_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svdup_n_s8_z(simde_svbool_t pg,int8_t op)
```

AST · строки 88–94

```
89 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
90   Возвращает svdup_n_s8_z(pg, op)
91   Ветка препроцессора — #else
92     Возвращает simde_x_svsel_s8_z(pg, simde_svdup_n_s8(op))
```

<a id="sym-2101621"></a>

## simde_svdup_s8_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svdup_s8_z(simde_svbool_t pg,int8_t op)
```

Возвращает результат simde_svdup_n_s8_z с аргументами pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–104

```
103 Возвращает simde_svdup_n_s8_z(pg, op)
```

<a id="sym-2101622"></a>

## simde_svdup_n_s8_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svdup_n_s8_m(simde_svint8_t inactive,simde_svbool_t pg,int8_t op)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
114   Возвращает svdup_n_s8_m(inactive, pg, op)
115   Ветка препроцессора — #else
116     Возвращает simde_svsel_s8(pg, simde_svdup_n_s8(op), inactive)
```

<a id="sym-2101623"></a>

## simde_svdup_s8_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svdup_s8_m(simde_svint8_t inactive,simde_svbool_t pg,int8_t op)
```

Возвращает результат simde_svdup_n_s8_m с аргументами inactive, pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–128

```
127 Возвращает simde_svdup_n_s8_m(inactive, pg, op)
```

<a id="sym-2101624"></a>

## simde_svdup_n_s16

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svdup_n_s16(int16_t op)
```

AST с фрагментами · строки 136–167

```
137 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
138   Возвращает svdup_n_s16(op)
139   Ветка препроцессора — #else
140     Объявляет — simde_svint16_t r;
142     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
143       Записывает в r.neon значение vdupq_n_s16(op)
144       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
145         Записывает в r.m512i значение _mm512_set1_epi16(op)
146         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
147           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
148             Записывает в r.m256i[i] значение _mm256_set1_epi16(op)
150           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
151             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
152               Записывает в r.m128i[i] значение _mm_set1_epi16(op)
154             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
155               Записывает в r.altivec значение vec_splats(op)
156               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
157                 Записывает в r.v128 значение wasm_i16x8_splat(op)
158                 Ветка препроцессора — #else
159                   Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
160                   Операция — i
160                   Фрагмент с неоднозначным синтаксисом — i++)
161                   Записывает в r.values[i] значение op
165     Возвращает r
```

<a id="sym-2101625"></a>

## simde_svdup_s16

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svdup_s16(int16_t op)
```

Возвращает результат simde_svdup_n_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–177

```
176 Возвращает simde_svdup_n_s16(op)
```

<a id="sym-2101626"></a>

## simde_svdup_n_s16_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 185 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svdup_n_s16_z(simde_svbool_t pg,int16_t op)
```

AST · строки 185–191

```
186 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
187   Возвращает svdup_n_s16_z(pg, op)
188   Ветка препроцессора — #else
189     Возвращает simde_x_svsel_s16_z(pg, simde_svdup_n_s16(op))
```

<a id="sym-2101627"></a>

## simde_svdup_s16_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 199 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svdup_s16_z(simde_svbool_t pg,int8_t op)
```

Возвращает результат simde_svdup_n_s16_z с аргументами pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–201

```
200 Возвращает simde_svdup_n_s16_z(pg, op)
```

<a id="sym-2101628"></a>

## simde_svdup_n_s16_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 209 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svdup_n_s16_m(simde_svint16_t inactive,simde_svbool_t pg,int16_t op)
```

AST · строки 209–215

```
210 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
211   Возвращает svdup_n_s16_m(inactive, pg, op)
212   Ветка препроцессора — #else
213     Возвращает simde_svsel_s16(pg, simde_svdup_n_s16(op), inactive)
```

<a id="sym-2101629"></a>

## simde_svdup_s16_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 223 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svdup_s16_m(simde_svint16_t inactive,simde_svbool_t pg,int16_t op)
```

Возвращает результат simde_svdup_n_s16_m с аргументами inactive, pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает simde_svdup_n_s16_m(inactive, pg, op)
```

<a id="sym-2101630"></a>

## simde_svdup_n_s32

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 233 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svdup_n_s32(int32_t op)
```

AST с фрагментами · строки 233–264

```
234 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
235   Возвращает svdup_n_s32(op)
236   Ветка препроцессора — #else
237     Объявляет — simde_svint32_t r;
239     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
240       Записывает в r.neon значение vdupq_n_s32(op)
241       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
242         Записывает в r.m512i значение _mm512_set1_epi32(op)
243         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
244           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
245             Записывает в r.m256i[i] значение _mm256_set1_epi32(op)
247           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
248             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
249               Записывает в r.m128i[i] значение _mm_set1_epi32(op)
251             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
252               Записывает в r.altivec значение vec_splats(op)
253               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
254                 Записывает в r.v128 значение wasm_i32x4_splat(op)
255                 Ветка препроцессора — #else
256                   Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
257                   Операция — i
257                   Фрагмент с неоднозначным синтаксисом — i++)
258                   Записывает в r.values[i] значение op
262     Возвращает r
```

<a id="sym-2101631"></a>

## simde_svdup_s32

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 272 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svdup_s32(int8_t op)
```

Возвращает результат simde_svdup_n_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–274

```
273 Возвращает simde_svdup_n_s32(op)
```

<a id="sym-2101632"></a>

## simde_svdup_n_s32_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 282 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svdup_n_s32_z(simde_svbool_t pg,int32_t op)
```

AST · строки 282–288

```
283 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
284   Возвращает svdup_n_s32_z(pg, op)
285   Ветка препроцессора — #else
286     Возвращает simde_x_svsel_s32_z(pg, simde_svdup_n_s32(op))
```

<a id="sym-2101633"></a>

## simde_svdup_s32_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 296 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svdup_s32_z(simde_svbool_t pg,int32_t op)
```

Возвращает результат simde_svdup_n_s32_z с аргументами pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–298

```
297 Возвращает simde_svdup_n_s32_z(pg, op)
```

<a id="sym-2101634"></a>

## simde_svdup_n_s32_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 306 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svdup_n_s32_m(simde_svint32_t inactive,simde_svbool_t pg,int32_t op)
```

AST · строки 306–312

```
307 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
308   Возвращает svdup_n_s32_m(inactive, pg, op)
309   Ветка препроцессора — #else
310     Возвращает simde_svsel_s32(pg, simde_svdup_n_s32(op), inactive)
```

<a id="sym-2101635"></a>

## simde_svdup_s32_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 320 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svdup_s32_m(simde_svint32_t inactive,simde_svbool_t pg,int32_t op)
```

Возвращает результат simde_svdup_n_s32_m с аргументами inactive, pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–322

```
321 Возвращает simde_svdup_n_s32_m(inactive, pg, op)
```

<a id="sym-2101636"></a>

## simde_svdup_n_s64

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 330 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svdup_n_s64(int64_t op)
```

AST с фрагментами · строки 330–361

```
331 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
332   Возвращает svdup_n_s64(op)
333   Ветка препроцессора — #else
334     Объявляет — simde_svint64_t r;
336     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
337       Записывает в r.neon значение vdupq_n_s64(op)
338       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
339         Записывает в r.m512i значение _mm512_set1_epi64(op)
340         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
341           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
342             Записывает в r.m256i[i] значение _mm256_set1_epi64x(op)
344           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
345             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
346               Записывает в r.m128i[i] значение _mm_set1_epi64x(op)
348             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
349               Записывает в r.altivec значение vec_splats(HEDLEY_STATIC_CAST(signed long long int, op))
350               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
351                 Записывает в r.v128 значение wasm_i64x2_splat(op)
352                 Ветка препроцессора — #else
353                   Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
354                   Операция — i
354                   Фрагмент с неоднозначным синтаксисом — i++)
355                   Записывает в r.values[i] значение op
359     Возвращает r
```

<a id="sym-2101637"></a>

## simde_svdup_s64

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 369 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svdup_s64(int64_t op)
```

Возвращает результат simde_svdup_n_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–371

```
370 Возвращает simde_svdup_n_s64(op)
```

<a id="sym-2101638"></a>

## simde_svdup_n_s64_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 379 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svdup_n_s64_z(simde_svbool_t pg,int64_t op)
```

AST · строки 379–385

```
380 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
381   Возвращает svdup_n_s64_z(pg, op)
382   Ветка препроцессора — #else
383     Возвращает simde_x_svsel_s64_z(pg, simde_svdup_n_s64(op))
```

<a id="sym-2101639"></a>

## simde_svdup_s64_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 393 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svdup_s64_z(simde_svbool_t pg,int64_t op)
```

Возвращает результат simde_svdup_n_s64_z с аргументами pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–395

```
394 Возвращает simde_svdup_n_s64_z(pg, op)
```

<a id="sym-2101640"></a>

## simde_svdup_n_s64_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 403 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svdup_n_s64_m(simde_svint64_t inactive,simde_svbool_t pg,int64_t op)
```

AST · строки 403–409

```
404 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
405   Возвращает svdup_n_s64_m(inactive, pg, op)
406   Ветка препроцессора — #else
407     Возвращает simde_svsel_s64(pg, simde_svdup_n_s64(op), inactive)
```

<a id="sym-2101641"></a>

## simde_svdup_s64_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 417 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svdup_s64_m(simde_svint64_t inactive,simde_svbool_t pg,int64_t op)
```

Возвращает результат simde_svdup_n_s64_m с аргументами inactive, pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–419

```
418 Возвращает simde_svdup_n_s64_m(inactive, pg, op)
```

<a id="sym-2101642"></a>

## simde_svdup_n_u8

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 427 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svdup_n_u8(uint8_t op)
```

AST с фрагментами · строки 427–458

```
428 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
429   Возвращает svdup_n_u8(op)
430   Ветка препроцессора — #else
431     Объявляет — simde_svuint8_t r;
433     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
434       Записывает в r.neon значение vdupq_n_u8(op)
435       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
436         Записывает в r.m512i значение _mm512_set1_epi8(HEDLEY_STATIC_CAST(int8_t, op))
437         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
438           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
439             Записывает в r.m256i[i] значение _mm256_set1_epi8(HEDLEY_STATIC_CAST(int8_t, op))
441           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
442             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
443               Записывает в r.m128i[i] значение _mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, op))
445             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
446               Записывает в r.altivec значение vec_splats(op)
447               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
448                 Записывает в r.v128 значение wasm_i8x16_splat(HEDLEY_STATIC_CAST(int8_t, op))
449                 Ветка препроцессора — #else
450                   Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
451                   Операция — i
451                   Фрагмент с неоднозначным синтаксисом — i++)
452                   Записывает в r.values[i] значение op
456     Возвращает r
```

<a id="sym-2101643"></a>

## simde_svdup_u8

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 466 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svdup_u8(uint8_t op)
```

Возвращает результат simde_svdup_n_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–468

```
467 Возвращает simde_svdup_n_u8(op)
```

<a id="sym-2101644"></a>

## simde_svdup_n_u8_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 476 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svdup_n_u8_z(simde_svbool_t pg,uint8_t op)
```

AST · строки 476–482

```
477 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
478   Возвращает svdup_n_u8_z(pg, op)
479   Ветка препроцессора — #else
480     Возвращает simde_x_svsel_u8_z(pg, simde_svdup_n_u8(op))
```

<a id="sym-2101645"></a>

## simde_svdup_u8_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 490 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svdup_u8_z(simde_svbool_t pg,uint8_t op)
```

Возвращает результат simde_svdup_n_u8_z с аргументами pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–492

```
491 Возвращает simde_svdup_n_u8_z(pg, op)
```

<a id="sym-2101646"></a>

## simde_svdup_n_u8_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 500 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svdup_n_u8_m(simde_svuint8_t inactive,simde_svbool_t pg,uint8_t op)
```

AST · строки 500–506

```
501 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
502   Возвращает svdup_n_u8_m(inactive, pg, op)
503   Ветка препроцессора — #else
504     Возвращает simde_svsel_u8(pg, simde_svdup_n_u8(op), inactive)
```

<a id="sym-2101647"></a>

## simde_svdup_u8_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 514 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svdup_u8_m(simde_svuint8_t inactive,simde_svbool_t pg,uint8_t op)
```

Возвращает результат simde_svdup_n_u8_m с аргументами inactive, pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–516

```
515 Возвращает simde_svdup_n_u8_m(inactive, pg, op)
```

<a id="sym-2101648"></a>

## simde_svdup_n_u16

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 524 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svdup_n_u16(uint16_t op)
```

AST с фрагментами · строки 524–555

```
525 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
526   Возвращает svdup_n_u16(op)
527   Ветка препроцессора — #else
528     Объявляет — simde_svuint16_t r;
530     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
531       Записывает в r.neon значение vdupq_n_u16(op)
532       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
533         Записывает в r.m512i значение _mm512_set1_epi16(HEDLEY_STATIC_CAST(int16_t, op))
534         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
535           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
536             Записывает в r.m256i[i] значение _mm256_set1_epi16(HEDLEY_STATIC_CAST(int16_t, op))
538           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
539             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
540               Записывает в r.m128i[i] значение _mm_set1_epi16(HEDLEY_STATIC_CAST(int16_t, op))
542             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
543               Записывает в r.altivec значение vec_splats(op)
544               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
545                 Записывает в r.v128 значение wasm_i16x8_splat(HEDLEY_STATIC_CAST(int16_t, op))
546                 Ветка препроцессора — #else
547                   Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
548                   Операция — i
548                   Фрагмент с неоднозначным синтаксисом — i++)
549                   Записывает в r.values[i] значение op
553     Возвращает r
```

<a id="sym-2101649"></a>

## simde_svdup_u16

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 563 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svdup_u16(uint16_t op)
```

Возвращает результат simde_svdup_n_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–565

```
564 Возвращает simde_svdup_n_u16(op)
```

<a id="sym-2101650"></a>

## simde_svdup_n_u16_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 573 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svdup_n_u16_z(simde_svbool_t pg,uint16_t op)
```

AST · строки 573–579

```
574 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
575   Возвращает svdup_n_u16_z(pg, op)
576   Ветка препроцессора — #else
577     Возвращает simde_x_svsel_u16_z(pg, simde_svdup_n_u16(op))
```

<a id="sym-2101651"></a>

## simde_svdup_u16_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 587 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svdup_u16_z(simde_svbool_t pg,uint8_t op)
```

Возвращает результат simde_svdup_n_u16_z с аргументами pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–589

```
588 Возвращает simde_svdup_n_u16_z(pg, op)
```

<a id="sym-2101652"></a>

## simde_svdup_n_u16_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 597 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svdup_n_u16_m(simde_svuint16_t inactive,simde_svbool_t pg,uint16_t op)
```

AST · строки 597–603

```
598 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
599   Возвращает svdup_n_u16_m(inactive, pg, op)
600   Ветка препроцессора — #else
601     Возвращает simde_svsel_u16(pg, simde_svdup_n_u16(op), inactive)
```

<a id="sym-2101653"></a>

## simde_svdup_u16_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 611 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svdup_u16_m(simde_svuint16_t inactive,simde_svbool_t pg,uint16_t op)
```

Возвращает результат simde_svdup_n_u16_m с аргументами inactive, pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–613

```
612 Возвращает simde_svdup_n_u16_m(inactive, pg, op)
```

<a id="sym-2101654"></a>

## simde_svdup_n_u32

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 621 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svdup_n_u32(uint32_t op)
```

AST с фрагментами · строки 621–652

```
622 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
623   Возвращает svdup_n_u32(op)
624   Ветка препроцессора — #else
625     Объявляет — simde_svuint32_t r;
627     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
628       Записывает в r.neon значение vdupq_n_u32(op)
629       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
630         Записывает в r.m512i значение _mm512_set1_epi32(HEDLEY_STATIC_CAST(int32_t, op))
631         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
632           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
633             Записывает в r.m256i[i] значение _mm256_set1_epi32(HEDLEY_STATIC_CAST(int32_t, op))
635           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
636             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
637               Записывает в r.m128i[i] значение _mm_set1_epi32(HEDLEY_STATIC_CAST(int32_t, op))
639             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
640               Записывает в r.altivec значение vec_splats(op)
641               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
642                 Записывает в r.v128 значение wasm_i32x4_splat(HEDLEY_STATIC_CAST(int32_t, op))
643                 Ветка препроцессора — #else
644                   Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
645                   Операция — i
645                   Фрагмент с неоднозначным синтаксисом — i++)
646                   Записывает в r.values[i] значение op
650     Возвращает r
```

<a id="sym-2101655"></a>

## simde_svdup_u32

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 660 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svdup_u32(uint8_t op)
```

Возвращает результат simde_svdup_n_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–662

```
661 Возвращает simde_svdup_n_u32(op)
```

<a id="sym-2101656"></a>

## simde_svdup_n_u32_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 670 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svdup_n_u32_z(simde_svbool_t pg,uint32_t op)
```

AST · строки 670–676

```
671 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
672   Возвращает svdup_n_u32_z(pg, op)
673   Ветка препроцессора — #else
674     Возвращает simde_x_svsel_u32_z(pg, simde_svdup_n_u32(op))
```

<a id="sym-2101657"></a>

## simde_svdup_u32_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 684 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svdup_u32_z(simde_svbool_t pg,uint32_t op)
```

Возвращает результат simde_svdup_n_u32_z с аргументами pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–686

```
685 Возвращает simde_svdup_n_u32_z(pg, op)
```

<a id="sym-2101658"></a>

## simde_svdup_n_u32_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 694 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svdup_n_u32_m(simde_svuint32_t inactive,simde_svbool_t pg,uint32_t op)
```

AST · строки 694–700

```
695 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
696   Возвращает svdup_n_u32_m(inactive, pg, op)
697   Ветка препроцессора — #else
698     Возвращает simde_svsel_u32(pg, simde_svdup_n_u32(op), inactive)
```

<a id="sym-2101659"></a>

## simde_svdup_u32_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 708 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svdup_u32_m(simde_svuint32_t inactive,simde_svbool_t pg,uint32_t op)
```

Возвращает результат simde_svdup_n_u32_m с аргументами inactive, pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–710

```
709 Возвращает simde_svdup_n_u32_m(inactive, pg, op)
```

<a id="sym-2101660"></a>

## simde_svdup_n_u64

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 718 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svdup_n_u64(uint64_t op)
```

AST с фрагментами · строки 718–749

```
719 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
720   Возвращает svdup_n_u64(op)
721   Ветка препроцессора — #else
722     Объявляет — simde_svuint64_t r;
724     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
725       Записывает в r.neon значение vdupq_n_u64(op)
726       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
727         Записывает в r.m512i значение _mm512_set1_epi64(HEDLEY_STATIC_CAST(int64_t, op))
728         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
729           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
730             Записывает в r.m256i[i] значение _mm256_set1_epi64x(HEDLEY_STATIC_CAST(int64_t, op))
732           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
733             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
734               Записывает в r.m128i[i] значение _mm_set1_epi64x(HEDLEY_STATIC_CAST(int64_t, op))
736             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
737               Записывает в r.altivec значение vec_splats(HEDLEY_STATIC_CAST(unsigned long long int, op))
738               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
739                 Записывает в r.v128 значение wasm_i64x2_splat(HEDLEY_STATIC_CAST(int64_t, op))
740                 Ветка препроцессора — #else
741                   Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
742                   Операция — i
742                   Фрагмент с неоднозначным синтаксисом — i++)
743                   Записывает в r.values[i] значение op
747     Возвращает r
```

<a id="sym-2101661"></a>

## simde_svdup_u64

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 757 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svdup_u64(uint64_t op)
```

Возвращает результат simde_svdup_n_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–759

```
758 Возвращает simde_svdup_n_u64(op)
```

<a id="sym-2101662"></a>

## simde_svdup_n_u64_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 767 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svdup_n_u64_z(simde_svbool_t pg,uint64_t op)
```

AST · строки 767–773

```
768 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
769   Возвращает svdup_n_u64_z(pg, op)
770   Ветка препроцессора — #else
771     Возвращает simde_x_svsel_u64_z(pg, simde_svdup_n_u64(op))
```

<a id="sym-2101663"></a>

## simde_svdup_u64_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 781 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svdup_u64_z(simde_svbool_t pg,uint64_t op)
```

Возвращает результат simde_svdup_n_u64_z с аргументами pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–783

```
782 Возвращает simde_svdup_n_u64_z(pg, op)
```

<a id="sym-2101664"></a>

## simde_svdup_n_u64_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 791 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svdup_n_u64_m(simde_svuint64_t inactive,simde_svbool_t pg,uint64_t op)
```

AST · строки 791–797

```
792 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
793   Возвращает svdup_n_u64_m(inactive, pg, op)
794   Ветка препроцессора — #else
795     Возвращает simde_svsel_u64(pg, simde_svdup_n_u64(op), inactive)
```

<a id="sym-2101665"></a>

## simde_svdup_u64_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 805 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svdup_u64_m(simde_svuint64_t inactive,simde_svbool_t pg,uint64_t op)
```

Возвращает результат simde_svdup_n_u64_m с аргументами inactive, pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–807

```
806 Возвращает simde_svdup_n_u64_m(inactive, pg, op)
```

<a id="sym-2101666"></a>

## simde_svdup_n_f32

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 815 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svdup_n_f32(simde_float32 op)
```

AST с фрагментами · строки 815–846

```
816 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
817   Возвращает svdup_n_f32(op)
818   Ветка препроцессора — #else
819     Объявляет — simde_svfloat32_t r;
821     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
822       Записывает в r.neon значение vdupq_n_f32(op)
823       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
824         Записывает в r.m512 значение _mm512_set1_ps(op)
825         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
826           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256) / sizeof(r.m256[0])) ; i++)
827             Записывает в r.m256[i] значение _mm256_set1_ps(op)
829           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
830             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128) / sizeof(r.m128[0])) ; i++)
831               Записывает в r.m128[i] значение _mm_set1_ps(op)
833             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
834               Записывает в r.altivec значение vec_splats(op)
835               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
836                 Записывает в r.v128 значение wasm_f32x4_splat(op)
837                 Ветка препроцессора — #else
838                   Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
839                   Операция — i
839                   Фрагмент с неоднозначным синтаксисом — i++)
840                   Записывает в r.values[i] значение op
844     Возвращает r
```

<a id="sym-2101667"></a>

## simde_svdup_f32

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 854 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svdup_f32(int8_t op)
```

Возвращает результат simde_svdup_n_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–856

```
855 Возвращает simde_svdup_n_f32(op)
```

<a id="sym-2101668"></a>

## simde_svdup_n_f32_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 864 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svdup_n_f32_z(simde_svbool_t pg,simde_float32 op)
```

AST · строки 864–870

```
865 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
866   Возвращает svdup_n_f32_z(pg, op)
867   Ветка препроцессора — #else
868     Возвращает simde_x_svsel_f32_z(pg, simde_svdup_n_f32(op))
```

<a id="sym-2101669"></a>

## simde_svdup_f32_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 878 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svdup_f32_z(simde_svbool_t pg,simde_float32 op)
```

Возвращает результат simde_svdup_n_f32_z с аргументами pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 878–880

```
879 Возвращает simde_svdup_n_f32_z(pg, op)
```

<a id="sym-2101670"></a>

## simde_svdup_n_f32_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 888 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svdup_n_f32_m(simde_svfloat32_t inactive,simde_svbool_t pg,simde_float32_t op)
```

AST · строки 888–894

```
889 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
890   Возвращает svdup_n_f32_m(inactive, pg, op)
891   Ветка препроцессора — #else
892     Возвращает simde_svsel_f32(pg, simde_svdup_n_f32(op), inactive)
```

<a id="sym-2101671"></a>

## simde_svdup_f32_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 902 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svdup_f32_m(simde_svfloat32_t inactive,simde_svbool_t pg,simde_float32_t op)
```

Возвращает результат simde_svdup_n_f32_m с аргументами inactive, pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–904

```
903 Возвращает simde_svdup_n_f32_m(inactive, pg, op)
```

<a id="sym-2101672"></a>

## simde_svdup_n_f64

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 912 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svdup_n_f64(simde_float64 op)
```

AST с фрагментами · строки 912–943

```
913 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
914   Возвращает svdup_n_f64(op)
915   Ветка препроцессора — #else
916     Объявляет — simde_svfloat64_t r;
918     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
919       Записывает в r.neon значение vdupq_n_f64(op)
920       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
921         Записывает в r.m512d значение _mm512_set1_pd(op)
922         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
923           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256d) / sizeof(r.m256d[0])) ; i++)
924             Записывает в r.m256d[i] значение _mm256_set1_pd(op)
926           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
927             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128d) / sizeof(r.m128d[0])) ; i++)
928               Записывает в r.m128d[i] значение _mm_set1_pd(op)
930             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
931               Записывает в r.altivec значение vec_splats(op)
932               Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
933                 Записывает в r.v128 значение wasm_f64x2_splat(op)
934                 Ветка препроцессора — #else
935                   Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
936                   Операция — i
936                   Фрагмент с неоднозначным синтаксисом — i++)
937                   Записывает в r.values[i] значение op
941     Возвращает r
```

<a id="sym-2101673"></a>

## simde_svdup_f64

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 951 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svdup_f64(simde_float64 op)
```

Возвращает результат simde_svdup_n_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 951–953

```
952 Возвращает simde_svdup_n_f64(op)
```

<a id="sym-2101674"></a>

## simde_svdup_n_f64_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 961 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svdup_n_f64_z(simde_svbool_t pg,simde_float64 op)
```

AST · строки 961–967

```
962 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
963   Возвращает svdup_n_f64_z(pg, op)
964   Ветка препроцессора — #else
965     Возвращает simde_x_svsel_f64_z(pg, simde_svdup_n_f64(op))
```

<a id="sym-2101675"></a>

## simde_svdup_f64_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 975 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svdup_f64_z(simde_svbool_t pg,simde_float64 op)
```

Возвращает результат simde_svdup_n_f64_z с аргументами pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 975–977

```
976 Возвращает simde_svdup_n_f64_z(pg, op)
```

<a id="sym-2101676"></a>

## simde_svdup_n_f64_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 985 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svdup_n_f64_m(simde_svfloat64_t inactive,simde_svbool_t pg,simde_float64_t op)
```

AST · строки 985–991

```
986 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
987   Возвращает svdup_n_f64_m(inactive, pg, op)
988   Ветка препроцессора — #else
989     Возвращает simde_svsel_f64(pg, simde_svdup_n_f64(op), inactive)
```

<a id="sym-2101677"></a>

## simde_svdup_f64_m

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 999 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svdup_f64_m(simde_svfloat64_t inactive,simde_svbool_t pg,simde_float64_t op)
```

Возвращает результат simde_svdup_n_f64_m с аргументами inactive, pg, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 999–1001

```
1000 Возвращает simde_svdup_n_f64_m(inactive, pg, op)
```

<a id="sym-2101678"></a>

## simde_svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1008 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svdup_n(int8_t op)
```

AST · строки 1008–1008

```
1008 Возвращает simde_svdup_n_s8 ( op)
```

<a id="sym-2101679"></a>

## simde_svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1009 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svdup(int8_t op)
```

AST · строки 1009–1009

```
1009 Возвращает simde_svdup_n_s8 ( op)
```

<a id="sym-2101680"></a>

## simde_svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1010 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svdup_n_z(simde_svbool_t pg,int8_t op)
```

AST · строки 1010–1010

```
1010 Возвращает simde_svdup_n_s8_z (pg, op)
```

<a id="sym-2101681"></a>

## simde_svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1011 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svdup_z(simde_svbool_t pg,int8_t op)
```

AST · строки 1011–1011

```
1011 Возвращает simde_svdup_n_s8_z (pg, op)
```

<a id="sym-2101682"></a>

## simde_svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1012 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svdup_n(int16_t op)
```

AST · строки 1012–1012

```
1012 Возвращает simde_svdup_n_s16 ( op)
```

<a id="sym-2101683"></a>

## simde_svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1013 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svdup(int16_t op)
```

AST · строки 1013–1013

```
1013 Возвращает simde_svdup_n_s16 ( op)
```

<a id="sym-2101684"></a>

## simde_svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1014 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svdup_n_z(simde_svbool_t pg,int16_t op)
```

AST · строки 1014–1014

```
1014 Возвращает simde_svdup_n_s16_z (pg, op)
```

<a id="sym-2101685"></a>

## simde_svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1015 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svdup_z(simde_svbool_t pg,int16_t op)
```

AST · строки 1015–1015

```
1015 Возвращает simde_svdup_n_s16_z (pg, op)
```

<a id="sym-2101686"></a>

## simde_svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1016 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svdup_n(int32_t op)
```

AST · строки 1016–1016

```
1016 Возвращает simde_svdup_n_s32 ( op)
```

<a id="sym-2101687"></a>

## simde_svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1017 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svdup(int32_t op)
```

AST · строки 1017–1017

```
1017 Возвращает simde_svdup_n_s32 ( op)
```

<a id="sym-2101688"></a>

## simde_svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1018 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svdup_n_z(simde_svbool_t pg,int32_t op)
```

AST · строки 1018–1018

```
1018 Возвращает simde_svdup_n_s32_z (pg, op)
```

<a id="sym-2101689"></a>

## simde_svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1019 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svdup_z(simde_svbool_t pg,int32_t op)
```

AST · строки 1019–1019

```
1019 Возвращает simde_svdup_n_s32_z (pg, op)
```

<a id="sym-2101690"></a>

## simde_svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1020 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svdup_n(int64_t op)
```

AST · строки 1020–1020

```
1020 Возвращает simde_svdup_n_s64 ( op)
```

<a id="sym-2101691"></a>

## simde_svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1021 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svdup(int64_t op)
```

AST · строки 1021–1021

```
1021 Возвращает simde_svdup_n_s64 ( op)
```

<a id="sym-2101692"></a>

## simde_svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1022 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svdup_n_z(simde_svbool_t pg,int64_t op)
```

AST · строки 1022–1022

```
1022 Возвращает simde_svdup_n_s64_z (pg, op)
```

<a id="sym-2101693"></a>

## simde_svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1023 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svdup_z(simde_svbool_t pg,int64_t op)
```

AST · строки 1023–1023

```
1023 Возвращает simde_svdup_n_s64_z (pg, op)
```

<a id="sym-2101694"></a>

## simde_svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1024 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svdup_n(uint8_t op)
```

AST · строки 1024–1024

```
1024 Возвращает simde_svdup_n_u8 ( op)
```

<a id="sym-2101695"></a>

## simde_svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1025 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svdup(uint8_t op)
```

AST · строки 1025–1025

```
1025 Возвращает simde_svdup_n_u8 ( op)
```

<a id="sym-2101696"></a>

## simde_svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1026 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svdup_n_z(simde_svbool_t pg,uint8_t op)
```

AST · строки 1026–1026

```
1026 Возвращает simde_svdup_n_u8_z (pg, op)
```

<a id="sym-2101697"></a>

## simde_svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1027 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svdup_z(simde_svbool_t pg,uint8_t op)
```

AST · строки 1027–1027

```
1027 Возвращает simde_svdup_n_u8_z (pg, op)
```

<a id="sym-2101698"></a>

## simde_svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1028 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svdup_n(uint16_t op)
```

AST · строки 1028–1028

```
1028 Возвращает simde_svdup_n_u16 ( op)
```

<a id="sym-2101699"></a>

## simde_svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1029 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svdup(uint16_t op)
```

AST · строки 1029–1029

```
1029 Возвращает simde_svdup_n_u16 ( op)
```

<a id="sym-2101700"></a>

## simde_svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1030 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svdup_n_z(simde_svbool_t pg,uint16_t op)
```

AST · строки 1030–1030

```
1030 Возвращает simde_svdup_n_u16_z (pg, op)
```

<a id="sym-2101701"></a>

## simde_svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1031 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svdup_z(simde_svbool_t pg,uint16_t op)
```

AST · строки 1031–1031

```
1031 Возвращает simde_svdup_n_u16_z (pg, op)
```

<a id="sym-2101702"></a>

## simde_svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1032 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svdup_n(uint32_t op)
```

AST · строки 1032–1032

```
1032 Возвращает simde_svdup_n_u32 ( op)
```

<a id="sym-2101703"></a>

## simde_svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1033 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svdup(uint32_t op)
```

AST · строки 1033–1033

```
1033 Возвращает simde_svdup_n_u32 ( op)
```

<a id="sym-2101704"></a>

## simde_svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1034 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svdup_n_z(simde_svbool_t pg,uint32_t op)
```

AST · строки 1034–1034

```
1034 Возвращает simde_svdup_n_u32_z (pg, op)
```

<a id="sym-2101705"></a>

## simde_svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1035 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svdup_z(simde_svbool_t pg,uint32_t op)
```

AST · строки 1035–1035

```
1035 Возвращает simde_svdup_n_u32_z (pg, op)
```

<a id="sym-2101706"></a>

## simde_svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1036 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svdup_n(uint64_t op)
```

AST · строки 1036–1036

```
1036 Возвращает simde_svdup_n_u64 ( op)
```

<a id="sym-2101707"></a>

## simde_svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1037 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svdup(uint64_t op)
```

AST · строки 1037–1037

```
1037 Возвращает simde_svdup_n_u64 ( op)
```

<a id="sym-2101708"></a>

## simde_svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1038 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svdup_n_z(simde_svbool_t pg,uint64_t op)
```

AST · строки 1038–1038

```
1038 Возвращает simde_svdup_n_u64_z (pg, op)
```

<a id="sym-2101709"></a>

## simde_svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1039 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svdup_z(simde_svbool_t pg,uint64_t op)
```

AST · строки 1039–1039

```
1039 Возвращает simde_svdup_n_u64_z (pg, op)
```

<a id="sym-2101710"></a>

## simde_svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1040 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svdup_n(simde_float32 op)
```

AST · строки 1040–1040

```
1040 Возвращает simde_svdup_n_f32 ( op)
```

<a id="sym-2101711"></a>

## simde_svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1041 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svdup(simde_float32 op)
```

AST · строки 1041–1041

```
1041 Возвращает simde_svdup_n_f32 ( op)
```

<a id="sym-2101712"></a>

## simde_svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1042 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svdup_n_z(simde_svbool_t pg,simde_float32 op)
```

AST · строки 1042–1042

```
1042 Возвращает simde_svdup_n_f32_z (pg, op)
```

<a id="sym-2101713"></a>

## simde_svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1043 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svdup_z(simde_svbool_t pg,simde_float32 op)
```

AST · строки 1043–1043

```
1043 Возвращает simde_svdup_n_f32_z (pg, op)
```

<a id="sym-2101714"></a>

## simde_svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1044 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svdup_n(simde_float64 op)
```

AST · строки 1044–1044

```
1044 Возвращает simde_svdup_n_f64 ( op)
```

<a id="sym-2101715"></a>

## simde_svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1045 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svdup(simde_float64 op)
```

AST · строки 1045–1045

```
1045 Возвращает simde_svdup_n_f64 ( op)
```

<a id="sym-2101716"></a>

## simde_svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1046 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svdup_n_z(simde_svbool_t pg,simde_float64 op)
```

AST · строки 1046–1046

```
1046 Возвращает simde_svdup_n_f64_z (pg, op)
```

<a id="sym-2101717"></a>

## simde_svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1047 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svdup_z(simde_svbool_t pg,simde_float64 op)
```

AST · строки 1047–1047

```
1047 Возвращает simde_svdup_n_f64_z (pg, op)
```

<a id="sym-2101718"></a>

## svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1050 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint8_t svdup_n(int8_t op)
```

Границы Ctags · строки 1050–1050

```
1050 Возвращает svdup_n_s8 ( op)
```

<a id="sym-2101719"></a>

## svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1051 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint8_t svdup(int8_t op)
```

Границы Ctags · строки 1051–1051

```
1051 Возвращает svdup_n_s8 ( op)
```

<a id="sym-2101720"></a>

## svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1052 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint8_t svdup_n_z(svbool_t pg,int8_t op)
```

AST · строки 1052–1052

```
1052 Возвращает svdup_n_s8_z (pg, op)
```

<a id="sym-2101721"></a>

## svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1053 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint8_t svdup_z(svbool_t pg,int8_t op)
```

Границы Ctags · строки 1053–1053

```
1053 Возвращает svdup_n_s8_z (pg, op)
```

<a id="sym-2101722"></a>

## svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1054 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint16_t svdup_n(int16_t op)
```

Границы Ctags · строки 1054–1054

```
1054 Возвращает svdup_n_s16 ( op)
```

<a id="sym-2101723"></a>

## svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1055 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint16_t svdup(int16_t op)
```

Границы Ctags · строки 1055–1055

```
1055 Возвращает svdup_n_s16 ( op)
```

<a id="sym-2101724"></a>

## svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1056 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint16_t svdup_n_z(svbool_t pg,int16_t op)
```

AST · строки 1056–1056

```
1056 Возвращает svdup_n_s16_z (pg, op)
```

<a id="sym-2101725"></a>

## svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1057 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint16_t svdup_z(svbool_t pg,int16_t op)
```

Границы Ctags · строки 1057–1057

```
1057 Возвращает svdup_n_s16_z (pg, op)
```

<a id="sym-2101726"></a>

## svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1058 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint32_t svdup_n(int32_t op)
```

Границы Ctags · строки 1058–1058

```
1058 Возвращает svdup_n_s32 ( op)
```

<a id="sym-2101727"></a>

## svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1059 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint32_t svdup(int32_t op)
```

Границы Ctags · строки 1059–1059

```
1059 Возвращает svdup_n_s32 ( op)
```

<a id="sym-2101728"></a>

## svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1060 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint32_t svdup_n_z(svbool_t pg,int32_t op)
```

AST · строки 1060–1060

```
1060 Возвращает svdup_n_s32_z (pg, op)
```

<a id="sym-2101729"></a>

## svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1061 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint32_t svdup_z(svbool_t pg,int32_t op)
```

Границы Ctags · строки 1061–1061

```
1061 Возвращает svdup_n_s32_z (pg, op)
```

<a id="sym-2101730"></a>

## svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1062 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint64_t svdup_n(int64_t op)
```

Границы Ctags · строки 1062–1062

```
1062 Возвращает svdup_n_s64 ( op)
```

<a id="sym-2101731"></a>

## svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1063 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint64_t svdup(int64_t op)
```

Границы Ctags · строки 1063–1063

```
1063 Возвращает svdup_n_s64 ( op)
```

<a id="sym-2101732"></a>

## svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1064 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint64_t svdup_n_z(svbool_t pg,int64_t op)
```

AST · строки 1064–1064

```
1064 Возвращает svdup_n_s64_z (pg, op)
```

<a id="sym-2101733"></a>

## svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1065 · function

```
SIMDE_FUNCTION_ATTRIBUTES svint64_t svdup_z(svbool_t pg,int64_t op)
```

Границы Ctags · строки 1065–1065

```
1065 Возвращает svdup_n_s64_z (pg, op)
```

<a id="sym-2101734"></a>

## svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1066 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint8_t svdup_n(uint8_t op)
```

Границы Ctags · строки 1066–1066

```
1066 Возвращает svdup_n_u8 ( op)
```

<a id="sym-2101735"></a>

## svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1067 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint8_t svdup(uint8_t op)
```

Границы Ctags · строки 1067–1067

```
1067 Возвращает svdup_n_u8 ( op)
```

<a id="sym-2101736"></a>

## svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1068 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint8_t svdup_n_z(svbool_t pg,uint8_t op)
```

AST · строки 1068–1068

```
1068 Возвращает svdup_n_u8_z (pg, op)
```

<a id="sym-2101737"></a>

## svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1069 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint8_t svdup_z(svbool_t pg,uint8_t op)
```

Границы Ctags · строки 1069–1069

```
1069 Возвращает svdup_n_u8_z (pg, op)
```

<a id="sym-2101738"></a>

## svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1070 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint16_t svdup_n(uint16_t op)
```

Границы Ctags · строки 1070–1070

```
1070 Возвращает svdup_n_u16 ( op)
```

<a id="sym-2101739"></a>

## svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1071 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint16_t svdup(uint16_t op)
```

Границы Ctags · строки 1071–1071

```
1071 Возвращает svdup_n_u16 ( op)
```

<a id="sym-2101740"></a>

## svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1072 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint16_t svdup_n_z(svbool_t pg,uint16_t op)
```

AST · строки 1072–1072

```
1072 Возвращает svdup_n_u16_z (pg, op)
```

<a id="sym-2101741"></a>

## svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1073 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint16_t svdup_z(svbool_t pg,uint16_t op)
```

Границы Ctags · строки 1073–1073

```
1073 Возвращает svdup_n_u16_z (pg, op)
```

<a id="sym-2101742"></a>

## svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1074 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint32_t svdup_n(uint32_t op)
```

Границы Ctags · строки 1074–1074

```
1074 Возвращает svdup_n_u32 ( op)
```

<a id="sym-2101743"></a>

## svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1075 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint32_t svdup(uint32_t op)
```

Границы Ctags · строки 1075–1075

```
1075 Возвращает svdup_n_u32 ( op)
```

<a id="sym-2101744"></a>

## svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1076 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint32_t svdup_n_z(svbool_t pg,uint32_t op)
```

AST · строки 1076–1076

```
1076 Возвращает svdup_n_u32_z (pg, op)
```

<a id="sym-2101745"></a>

## svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1077 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint32_t svdup_z(svbool_t pg,uint32_t op)
```

Границы Ctags · строки 1077–1077

```
1077 Возвращает svdup_n_u32_z (pg, op)
```

<a id="sym-2101746"></a>

## svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1078 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint64_t svdup_n(uint64_t op)
```

Границы Ctags · строки 1078–1078

```
1078 Возвращает svdup_n_u64 ( op)
```

<a id="sym-2101747"></a>

## svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1079 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint64_t svdup(uint64_t op)
```

Границы Ctags · строки 1079–1079

```
1079 Возвращает svdup_n_u64 ( op)
```

<a id="sym-2101748"></a>

## svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1080 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint64_t svdup_n_z(svbool_t pg,uint64_t op)
```

AST · строки 1080–1080

```
1080 Возвращает svdup_n_u64_z (pg, op)
```

<a id="sym-2101749"></a>

## svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1081 · function

```
SIMDE_FUNCTION_ATTRIBUTES svuint64_t svdup_z(svbool_t pg,uint64_t op)
```

Границы Ctags · строки 1081–1081

```
1081 Возвращает svdup_n_u64_z (pg, op)
```

<a id="sym-2101750"></a>

## svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1082 · function

```
SIMDE_FUNCTION_ATTRIBUTES svfloat32_t svdup_n(simde_float32 op)
```

Границы Ctags · строки 1082–1082

```
1082 Возвращает svdup_n_f32 ( op)
```

<a id="sym-2101751"></a>

## svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1083 · function

```
SIMDE_FUNCTION_ATTRIBUTES svfloat32_t svdup(simde_float32 op)
```

Границы Ctags · строки 1083–1083

```
1083 Возвращает svdup_n_f32 ( op)
```

<a id="sym-2101752"></a>

## svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1084 · function

```
SIMDE_FUNCTION_ATTRIBUTES svfloat32_t svdup_n_z(svbool_t pg,simde_float32 op)
```

AST · строки 1084–1084

```
1084 Возвращает svdup_n_f32_z (pg, op)
```

<a id="sym-2101753"></a>

## svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1085 · function

```
SIMDE_FUNCTION_ATTRIBUTES svfloat32_t svdup_z(svbool_t pg,simde_float32 op)
```

Границы Ctags · строки 1085–1085

```
1085 Возвращает svdup_n_f32_z (pg, op)
```

<a id="sym-2101754"></a>

## svdup_n

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1086 · function

```
SIMDE_FUNCTION_ATTRIBUTES svfloat64_t svdup_n(simde_float64 op)
```

Границы Ctags · строки 1086–1086

```
1086 Возвращает svdup_n_f64 ( op)
```

<a id="sym-2101755"></a>

## svdup

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1087 · function

```
SIMDE_FUNCTION_ATTRIBUTES svfloat64_t svdup(simde_float64 op)
```

Границы Ctags · строки 1087–1087

```
1087 Возвращает svdup_n_f64 ( op)
```

<a id="sym-2101756"></a>

## svdup_n_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1088 · function

```
SIMDE_FUNCTION_ATTRIBUTES svfloat64_t svdup_n_z(svbool_t pg,simde_float64 op)
```

AST · строки 1088–1088

```
1088 Возвращает svdup_n_f64_z (pg, op)
```

<a id="sym-2101757"></a>

## svdup_z

Source/ThirdParty/simde/include/simde/arm/sve/dup.h, строка 1089 · function

```
SIMDE_FUNCTION_ATTRIBUTES svfloat64_t svdup_z(svbool_t pg,simde_float64 op)
```

Границы Ctags · строки 1089–1089

```
1089 Возвращает svdup_n_f64_z (pg, op)
```

<a id="sym-2101758"></a>

## simde_svld1_s8

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 49 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svld1_s8(simde_svbool_t pg,const int8_t * base)
```

AST с фрагментами · строки 49–69

```
50 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
51   Возвращает svld1_s8(pg, base)
52   Ветка препроцессора — #else
53     Объявляет — simde_svint8_t r;
55     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
57       Записывает в r.m512i значение _mm512_maskz_loadu_epi8(simde_svbool_to_mmask64(pg), base)
58       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
60         Записывает в r.m256i[0] значение _mm256_maskz_loadu_epi8(simde_svbool_to_mmask32(pg), base)
61         Ветка препроцессора — #else
62           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntb()) ; i++)
63             Записывает в r.values[i] значение pg.values_i8[i] ? base[i] : INT8_C(0)
67     Возвращает r
```

<a id="sym-2101759"></a>

## simde_svld1_s16

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svld1_s16(simde_svbool_t pg,const int16_t * base)
```

AST с фрагментами · строки 77–97

```
78 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
79   Возвращает svld1_s16(pg, base)
80   Ветка препроцессора — #else
81     Объявляет — simde_svint16_t r;
83     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
85       Записывает в r.m512i значение _mm512_maskz_loadu_epi16(simde_svbool_to_mmask32(pg), base)
86       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
88         Записывает в r.m256i[0] значение _mm256_maskz_loadu_epi16(simde_svbool_to_mmask16(pg), base)
89         Ветка препроцессора — #else
90           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcnth()) ; i++)
91             Записывает в r.values[i] значение pg.values_i16[i] ? base[i] : INT16_C(0)
95     Возвращает r
```

<a id="sym-2101760"></a>

## simde_svld1_s32

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 105 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svld1_s32(simde_svbool_t pg,const int32_t * base)
```

AST с фрагментами · строки 105–125

```
106 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
107   Возвращает svld1_s32(pg, base)
108   Ветка препроцессора — #else
109     Объявляет — simde_svint32_t r;
111     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
113       Записывает в r.m512i значение _mm512_maskz_loadu_epi32(simde_svbool_to_mmask16(pg), base)
114       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
116         Записывает в r.m256i[0] значение _mm256_maskz_loadu_epi32(simde_svbool_to_mmask8(pg), base)
117         Ветка препроцессора — #else
118           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntw()) ; i++)
119             Записывает в r.values[i] значение pg.values_i32[i] ? base[i] : INT32_C(0)
123     Возвращает r
```

<a id="sym-2101761"></a>

## simde_svld1_s64

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 133 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svld1_s64(simde_svbool_t pg,const int64_t * base)
```

AST с фрагментами · строки 133–153

```
134 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
135   Возвращает svld1_s64(pg, base)
136   Ветка препроцессора — #else
137     Объявляет — simde_svint64_t r;
139     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
141       Записывает в r.m512i значение _mm512_maskz_loadu_epi64(simde_svbool_to_mmask8(pg), base)
142       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
144         Записывает в r.m256i[0] значение _mm256_maskz_loadu_epi64(simde_svbool_to_mmask4(pg), base)
145         Ветка препроцессора — #else
146           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntd()) ; i++)
147             Записывает в r.values[i] значение pg.values_i64[i] ? base[i] : INT64_C(0)
151     Возвращает r
```

<a id="sym-2101762"></a>

## simde_svld1_u8

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 161 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svld1_u8(simde_svbool_t pg,const uint8_t * base)
```

AST с фрагментами · строки 161–181

```
162 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
163   Возвращает svld1_u8(pg, base)
164   Ветка препроцессора — #else
165     Объявляет — simde_svuint8_t r;
167     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
169       Записывает в r.m512i значение _mm512_maskz_loadu_epi8(simde_svbool_to_mmask64(pg), base)
170       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
172         Записывает в r.m256i[0] значение _mm256_maskz_loadu_epi8(simde_svbool_to_mmask32(pg), base)
173         Ветка препроцессора — #else
174           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntb()) ; i++)
175             Записывает в r.values[i] значение pg.values_i8[i] ? base[i] : UINT8_C(0)
179     Возвращает r
```

<a id="sym-2101763"></a>

## simde_svld1_u16

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 189 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svld1_u16(simde_svbool_t pg,const uint16_t * base)
```

AST с фрагментами · строки 189–209

```
190 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
191   Возвращает svld1_u16(pg, base)
192   Ветка препроцессора — #else
193     Объявляет — simde_svuint16_t r;
195     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
197       Записывает в r.m512i значение _mm512_maskz_loadu_epi16(simde_svbool_to_mmask32(pg), base)
198       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
200         Записывает в r.m256i[0] значение _mm256_maskz_loadu_epi16(simde_svbool_to_mmask16(pg), base)
201         Ветка препроцессора — #else
202           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcnth()) ; i++)
203             Записывает в r.values[i] значение pg.values_i16[i] ? base[i] : UINT16_C(0)
207     Возвращает r
```

<a id="sym-2101764"></a>

## simde_svld1_u32

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 217 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svld1_u32(simde_svbool_t pg,const uint32_t * base)
```

AST с фрагментами · строки 217–237

```
218 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
219   Возвращает svld1_u32(pg, base)
220   Ветка препроцессора — #else
221     Объявляет — simde_svuint32_t r;
223     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
225       Записывает в r.m512i значение _mm512_maskz_loadu_epi32(simde_svbool_to_mmask16(pg), base)
226       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
228         Записывает в r.m256i[0] значение _mm256_maskz_loadu_epi32(simde_svbool_to_mmask8(pg), base)
229         Ветка препроцессора — #else
230           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntw()) ; i++)
231             Записывает в r.values[i] значение pg.values_i32[i] ? base[i] : UINT32_C(0)
235     Возвращает r
```

<a id="sym-2101765"></a>

## simde_svld1_u64

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svld1_u64(simde_svbool_t pg,const uint64_t * base)
```

AST с фрагментами · строки 245–265

```
246 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
247   Возвращает svld1_u64(pg, base)
248   Ветка препроцессора — #else
249     Объявляет — simde_svuint64_t r;
251     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
253       Записывает в r.m512i значение _mm512_maskz_loadu_epi64(simde_svbool_to_mmask8(pg), base)
254       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
256         Записывает в r.m256i[0] значение _mm256_maskz_loadu_epi64(simde_svbool_to_mmask4(pg), base)
257         Ветка препроцессора — #else
258           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntd()) ; i++)
259             Записывает в r.values[i] значение pg.values_i64[i] ? base[i] : UINT64_C(0)
263     Возвращает r
```

<a id="sym-2101766"></a>

## simde_svld1_f32

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 273 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svld1_f32(simde_svbool_t pg,const simde_float32 * base)
```

AST с фрагментами · строки 273–293

```
274 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
275   Возвращает svld1_f32(pg, base)
276   Ветка препроцессора — #else
277     Объявляет — simde_svfloat32_t r;
279     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
281       Записывает в r.m512 значение _mm512_maskz_loadu_ps(simde_svbool_to_mmask16(pg), base)
282       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
284         Записывает в r.m256[0] значение _mm256_maskz_loadu_ps(simde_svbool_to_mmask8(pg), base)
285         Ветка препроцессора — #else
286           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntw()) ; i++)
287             Записывает в r.values[i] значение pg.values_i32[i] ? base[i] : SIMDE_FLOAT32_C(0.0)
291     Возвращает r
```

<a id="sym-2101767"></a>

## simde_svld1_f64

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 301 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svld1_f64(simde_svbool_t pg,const simde_float64 * base)
```

AST с фрагментами · строки 301–321

```
302 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
303   Возвращает svld1_f64(pg, base)
304   Ветка препроцессора — #else
305     Объявляет — simde_svfloat64_t r;
307     Ветка препроцессора — #if defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512) \
309       Записывает в r.m512d значение _mm512_maskz_loadu_pd(simde_svbool_to_mmask8(pg), base)
310       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE) \
312         Записывает в r.m256d[0] значение _mm256_maskz_loadu_pd(simde_svbool_to_mmask4(pg), base)
313         Ветка препроцессора — #else
314           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntd()) ; i++)
315             Записывает в r.values[i] значение pg.values_i64[i] ? base[i] : SIMDE_FLOAT64_C(0.0)
319     Возвращает r
```

<a id="sym-2101768"></a>

## simde_svld1

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 328 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svld1(simde_svbool_t pg,const int8_t * base)
```

AST · строки 328–328

```
328 Возвращает simde_svld1_s8 (pg, base)
```

<a id="sym-2101769"></a>

## simde_svld1

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 329 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svld1(simde_svbool_t pg,const int16_t * base)
```

Возвращает результат simde_svld1_s16 с аргументами pg, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–329

```
329 Возвращает simde_svld1_s16(pg, base)
```

<a id="sym-2101770"></a>

## simde_svld1

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 330 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svld1(simde_svbool_t pg,const int32_t * base)
```

Возвращает результат simde_svld1_s32 с аргументами pg, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–330

```
330 Возвращает simde_svld1_s32(pg, base)
```

<a id="sym-2101771"></a>

## simde_svld1

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 331 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svld1(simde_svbool_t pg,const int64_t * base)
```

Возвращает результат simde_svld1_s64 с аргументами pg, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает simde_svld1_s64(pg, base)
```

<a id="sym-2101772"></a>

## simde_svld1

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 332 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svld1(simde_svbool_t pg,const uint8_t * base)
```

AST · строки 332–332

```
332 Возвращает simde_svld1_u8 (pg, base)
```

<a id="sym-2101773"></a>

## simde_svld1

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 333 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svld1(simde_svbool_t pg,const uint16_t * base)
```

Возвращает результат simde_svld1_u16 с аргументами pg, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–333

```
333 Возвращает simde_svld1_u16(pg, base)
```

<a id="sym-2101774"></a>

## simde_svld1

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 334 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svld1(simde_svbool_t pg,const uint32_t * base)
```

Возвращает результат simde_svld1_u32 с аргументами pg, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает simde_svld1_u32(pg, base)
```

<a id="sym-2101775"></a>

## simde_svld1

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 335 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svld1(simde_svbool_t pg,const uint64_t * base)
```

Возвращает результат simde_svld1_u64 с аргументами pg, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–335

```
335 Возвращает simde_svld1_u64(pg, base)
```

<a id="sym-2101776"></a>

## simde_svld1

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 336 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svld1(simde_svbool_t pg,const simde_float32 * base)
```

Возвращает результат simde_svld1_f32 с аргументами pg, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает simde_svld1_f32(pg, base)
```

<a id="sym-2101777"></a>

## simde_svld1

Source/ThirdParty/simde/include/simde/arm/sve/ld1.h, строка 337 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svld1(simde_svbool_t pg,const simde_float64 * base)
```

Возвращает результат simde_svld1_f64 с аргументами pg, base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает simde_svld1_f64(pg, base)
```

<a id="sym-2101778"></a>

## simde_svptest_first

Source/ThirdParty/simde/include/simde/arm/sve/ptest.h, строка 38 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_FUNCTION_ATTRIBUTES simde_bool simde_svptest_first(simde_svbool_t pg,simde_svbool_t op)
```

AST с фрагментами · строки 38–64

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
40   Возвращает svptest_first(pg, op)
41   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (!defined(HEDLEY_MSVC_VERSION) || HEDLEY_MSVC_VERSION_CHECK(19,20,0))
42     Если (HEDLEY_LIKELY(pg.value & 1))
43       Возвращает op.value & 1
45     Если (pg.value == 0 || op.value == 0)
46       Возвращает 0
48     Ветка препроцессора — #if defined(_MSC_VER)
49       Объявляет — unsigned long r = 0;
50       Вызывает _BitScanForward64(&r, HEDLEY_STATIC_CAST(uint64_t, pg.value))
51       Возвращает (op.value >> r) & 1
52       Ветка препроцессора — #else
53         Возвращает (op.value >> __builtin_ctzll(HEDLEY_STATIC_CAST(unsigned long long, pg.value))) & 1
55     Ветка препроцессора — #else
56       Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntb()) ; i++)
57         Если (pg.values_i8[i])
58           Возвращает !!op.values_i8[i]
62       Возвращает 0
```

<a id="sym-2101779"></a>

## simde_svptrue_b8

Source/ThirdParty/simde/include/simde/arm/sve/ptrue.h, строка 38 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svptrue_b8(void)
```

AST с фрагментами · строки 38–60

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
40   Возвращает svptrue_b8()
41   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (!defined(HEDLEY_MSVC_VERSION) || HEDLEY_MSVC_VERSION_CHECK(19,20,0))
42     Объявляет — simde_svbool_t r;
44     Ветка препроцессора — #if SIMDE_ARM_SVE_VECTOR_SIZE >= 512
45       Записывает в r значение simde_svbool_from_mmask64(HEDLEY_STATIC_CAST(__mmask64, ~UINT64_C(0)))
46       Ветка препроцессора — #else
47         Записывает в r значение simde_svbool_from_mmask32(HEDLEY_STATIC_CAST(__mmask32, ~UINT32_C(0)))
50     Возвращает r
51     Ветка препроцессора — #else
52       Объявляет — simde_svint8_t r;
54       Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntb()) ; i++)
55         Записывает в r.values[i] значение ~INT8_C(0)
58       Возвращает simde_svbool_from_svint8(r)
```

<a id="sym-2101780"></a>

## simde_svptrue_b16

Source/ThirdParty/simde/include/simde/arm/sve/ptrue.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svptrue_b16(void)
```

AST с фрагментами · строки 68–90

```
69 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
70   Возвращает svptrue_b16()
71   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (!defined(HEDLEY_MSVC_VERSION) || HEDLEY_MSVC_VERSION_CHECK(19,20,0))
72     Объявляет — simde_svbool_t r;
74     Ветка препроцессора — #if SIMDE_ARM_SVE_VECTOR_SIZE >= 512
75       Записывает в r значение simde_svbool_from_mmask32(HEDLEY_STATIC_CAST(__mmask32, ~UINT32_C(0)))
76       Ветка препроцессора — #else
77         Записывает в r значение simde_svbool_from_mmask16(HEDLEY_STATIC_CAST(__mmask16, ~UINT16_C(0)))
80     Возвращает r
81     Ветка препроцессора — #else
82       Объявляет — simde_svint16_t r;
84       Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcnth()) ; i++)
85         Записывает в r.values[i] значение ~INT16_C(0)
88       Возвращает simde_svbool_from_svint16(r)
```

<a id="sym-2101781"></a>

## simde_svptrue_b32

Source/ThirdParty/simde/include/simde/arm/sve/ptrue.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svptrue_b32(void)
```

AST с фрагментами · строки 98–120

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
100   Возвращает svptrue_b32()
101   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (!defined(HEDLEY_MSVC_VERSION) || HEDLEY_MSVC_VERSION_CHECK(19,20,0))
102     Объявляет — simde_svbool_t r;
104     Ветка препроцессора — #if SIMDE_ARM_SVE_VECTOR_SIZE >= 512
105       Записывает в r значение simde_svbool_from_mmask32(HEDLEY_STATIC_CAST(__mmask16, ~UINT16_C(0)))
106       Ветка препроцессора — #else
107         Записывает в r значение simde_svbool_from_mmask8(HEDLEY_STATIC_CAST(__mmask8, ~UINT8_C(0)))
110     Возвращает r
111     Ветка препроцессора — #else
112       Объявляет — simde_svint32_t r;
114       Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntw()) ; i++)
115         Записывает в r.values[i] значение ~INT32_C(0)
118       Возвращает simde_svbool_from_svint32(r)
```

<a id="sym-2101782"></a>

## simde_svptrue_b64

Source/ThirdParty/simde/include/simde/arm/sve/ptrue.h, строка 128 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svbool_t simde_svptrue_b64(void)
```

AST с фрагментами · строки 128–150

```
129 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
130   Возвращает svptrue_b64()
131   Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (!defined(HEDLEY_MSVC_VERSION) || HEDLEY_MSVC_VERSION_CHECK(19,20,0))
132     Объявляет — simde_svbool_t r;
134     Ветка препроцессора — #if SIMDE_ARM_SVE_VECTOR_SIZE >= 512
135       Записывает в r значение simde_svbool_from_mmask8(HEDLEY_STATIC_CAST(__mmask8, ~UINT8_C(0)))
136       Ветка препроцессора — #else
137         Записывает в r значение simde_svbool_from_mmask4(HEDLEY_STATIC_CAST(__mmask8, ~UINT8_C(0)))
140     Возвращает r
141     Ветка препроцессора — #else
142       Объявляет — simde_svint64_t r;
144       Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, simde_svcntd()) ; i++)
145         Записывает в r.values[i] значение ~INT64_C(0)
148       Возвращает simde_svbool_from_svint64(r)
```

<a id="sym-2101783"></a>

## simde_svqadd_s8

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 39 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svqadd_s8(simde_svint8_t op1,simde_svint8_t op2)
```

AST с фрагментами · строки 39–76

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
41   Возвращает svqadd_s8(op1, op2)
42   Ветка препроцессора — #else
43     Объявляет — simde_svint8_t r;
45     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
46       Записывает в r.neon значение vqaddq_s8(op1.neon, op2.neon)
47       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
48         Записывает в r.m512i значение _mm512_adds_epi8(op1.m512i, op2.m512i)
49         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
50           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
51             Записывает в r.m256i[i] значение _mm256_adds_epi8(op1.m256i[i], op2.m256i[i])
53           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
54             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
55               Записывает в r.m128i[i] значение _mm_adds_epi8(op1.m128i[i], op2.m128i[i])
57             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
58               Записывает в r.altivec значение vec_adds(op1.altivec, op2.altivec)
59               Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
60                 Записывает в r.altivec значение vec_packs( vec_unpackh(op1.altivec) + vec_unpackh(op2.altivec), vec_unpackl(op1.altivec) + vec_unpackl(op2.altivec) )
65                 Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
66                   Записывает в r.v128 значение wasm_i8x16_add_sat(op1.v128, op2.v128)
67                   Ветка препроцессора — #else
68                     Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
69                     Операция — i
69                     Фрагмент с неоднозначным синтаксисом — i++)
70                     Записывает в r.values[i] значение simde_math_adds_i8(op1.values[i], op2.values[i])
74     Возвращает r
```

<a id="sym-2101784"></a>

## simde_svqadd_n_s8

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svqadd_n_s8(simde_svint8_t op1,int8_t op2)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
86   Возвращает svqadd_n_s8(op1, op2)
87   Ветка препроцессора — #else
88     Возвращает simde_svqadd_s8(op1, simde_svdup_n_s8(op2))
```

<a id="sym-2101785"></a>

## simde_svqadd_s16

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svqadd_s16(simde_svint16_t op1,simde_svint16_t op2)
```

AST с фрагментами · строки 98–135

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
100   Возвращает svqadd_s16(op1, op2)
101   Ветка препроцессора — #else
102     Объявляет — simde_svint16_t r;
104     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
105       Записывает в r.neon значение vqaddq_s16(op1.neon, op2.neon)
106       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
107         Записывает в r.m512i значение _mm512_adds_epi16(op1.m512i, op2.m512i)
108         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
109           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
110             Записывает в r.m256i[i] значение _mm256_adds_epi16(op1.m256i[i], op2.m256i[i])
112           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
113             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
114               Записывает в r.m128i[i] значение _mm_adds_epi16(op1.m128i[i], op2.m128i[i])
116             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
117               Записывает в r.altivec значение vec_adds(op1.altivec, op2.altivec)
118               Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
119                 Записывает в r.altivec значение vec_packs( vec_unpackh(op1.altivec) + vec_unpackh(op2.altivec), vec_unpackl(op1.altivec) + vec_unpackl(op2.altivec) )
124                 Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
125                   Записывает в r.v128 значение wasm_i16x8_add_sat(op1.v128, op2.v128)
126                   Ветка препроцессора — #else
127                     Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
128                     Операция — i
128                     Фрагмент с неоднозначным синтаксисом — i++)
129                     Записывает в r.values[i] значение simde_math_adds_i16(op1.values[i], op2.values[i])
133     Возвращает r
```

<a id="sym-2101786"></a>

## simde_svqadd_n_s16

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svqadd_n_s16(simde_svint16_t op1,int16_t op2)
```

AST · строки 143–149

```
144 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
145   Возвращает svqadd_n_s16(op1, op2)
146   Ветка препроцессора — #else
147     Возвращает simde_svqadd_s16(op1, simde_svdup_n_s16(op2))
```

<a id="sym-2101787"></a>

## simde_svqadd_s32

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 157 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svqadd_s32(simde_svint32_t op1,simde_svint32_t op2)
```

AST с фрагментами · строки 157–190

```
158 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
159   Возвращает svqadd_s32(op1, op2)
160   Ветка препроцессора — #else
161     Объявляет — simde_svint32_t r;
163     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
164       Записывает в r.neon значение vqaddq_s32(op1.neon, op2.neon)
165       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
166         Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
167           Записывает в r.m256i[i] значение _mm512_cvtsepi64_epi32(_mm512_add_epi64(_mm512_cvtepi32_epi64(op1.m256i[i]), _mm512_cvtepi32_epi64(op2.m256i[i])))
169         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE)
170           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
171             Записывает в r.m128i[i] значение _mm256_cvtsepi64_epi32(_mm256_add_epi64(_mm256_cvtepi32_epi64(op1.m128i[i]), _mm256_cvtepi32_epi64(op2.m128i[i])))
173           Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
174             Записывает в r.altivec значение vec_adds(op1.altivec, op2.altivec)
175             Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
176               Записывает в r.altivec значение vec_packs( vec_unpackh(op1.altivec) + vec_unpackh(op2.altivec), vec_unpackl(op1.altivec) + vec_unpackl(op2.altivec) )
181               Ветка препроцессора — #else
182                 Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
183                 Операция — i
183                 Фрагмент с неоднозначным синтаксисом — i++)
184                 Записывает в r.values[i] значение simde_math_adds_i32(op1.values[i], op2.values[i])
188     Возвращает r
```

<a id="sym-2101788"></a>

## simde_svqadd_n_s32

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 198 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svqadd_n_s32(simde_svint32_t op1,int32_t op2)
```

AST · строки 198–204

```
199 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
200   Возвращает svqadd_n_s32(op1, op2)
201   Ветка препроцессора — #else
202     Возвращает simde_svqadd_s32(op1, simde_svdup_n_s32(op2))
```

<a id="sym-2101789"></a>

## simde_svqadd_s64

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 212 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svqadd_s64(simde_svint64_t op1,simde_svint64_t op2)
```

AST с фрагментами · строки 212–229

```
213 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
214   Возвращает svqadd_s64(op1, op2)
215   Ветка препроцессора — #else
216     Объявляет — simde_svint64_t r;
218     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
219       Записывает в r.neon значение vqaddq_s64(op1.neon, op2.neon)
220       Ветка препроцессора — #else
221         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
222         Операция — i
222         Фрагмент с неоднозначным синтаксисом — i++)
223         Записывает в r.values[i] значение simde_math_adds_i64(op1.values[i], op2.values[i])
227     Возвращает r
```

<a id="sym-2101790"></a>

## simde_svqadd_n_s64

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 237 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svqadd_n_s64(simde_svint64_t op1,int64_t op2)
```

AST · строки 237–243

```
238 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
239   Возвращает svqadd_n_s64(op1, op2)
240   Ветка препроцессора — #else
241     Возвращает simde_svqadd_s64(op1, simde_svdup_n_s64(op2))
```

<a id="sym-2101791"></a>

## simde_svqadd_u8

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 251 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svqadd_u8(simde_svuint8_t op1,simde_svuint8_t op2)
```

AST с фрагментами · строки 251–288

```
252 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
253   Возвращает svqadd_u8(op1, op2)
254   Ветка препроцессора — #else
255     Объявляет — simde_svuint8_t r;
257     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
258       Записывает в r.neon значение vqaddq_u8(op1.neon, op2.neon)
259       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
260         Записывает в r.m512i значение _mm512_adds_epu8(op1.m512i, op2.m512i)
261         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
262           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
263             Записывает в r.m256i[i] значение _mm256_adds_epu8(op1.m256i[i], op2.m256i[i])
265           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
266             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
267               Записывает в r.m128i[i] значение _mm_adds_epu8(op1.m128i[i], op2.m128i[i])
269             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
270               Записывает в r.altivec значение vec_adds(op1.altivec, op2.altivec)
271               Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
272                 Записывает в r.altivec значение vec_packs( vec_unpackh(op1.altivec) + vec_unpackh(op2.altivec), vec_unpackl(op1.altivec) + vec_unpackl(op2.altivec) )
277                 Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
278                   Записывает в r.v128 значение wasm_u8x16_add_sat(op1.v128, op2.v128)
279                   Ветка препроцессора — #else
280                     Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
281                     Операция — i
281                     Фрагмент с неоднозначным синтаксисом — i++)
282                     Записывает в r.values[i] значение simde_math_adds_u8(op1.values[i], op2.values[i])
286     Возвращает r
```

<a id="sym-2101792"></a>

## simde_svqadd_n_u8

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 296 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svqadd_n_u8(simde_svuint8_t op1,uint8_t op2)
```

AST · строки 296–302

```
297 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
298   Возвращает svqadd_n_u8(op1, op2)
299   Ветка препроцессора — #else
300     Возвращает simde_svqadd_u8(op1, simde_svdup_n_u8(op2))
```

<a id="sym-2101793"></a>

## simde_svqadd_u16

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 310 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svqadd_u16(simde_svuint16_t op1,simde_svuint16_t op2)
```

AST с фрагментами · строки 310–347

```
311 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
312   Возвращает svqadd_u16(op1, op2)
313   Ветка препроцессора — #else
314     Объявляет — simde_svuint16_t r;
316     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
317       Записывает в r.neon значение vqaddq_u16(op1.neon, op2.neon)
318       Ветка препроцессора — #elif defined(SIMDE_X86_AVX512BW_NATIVE) && (SIMDE_ARM_SVE_VECTOR_SIZE >= 512)
319         Записывает в r.m512i значение _mm512_adds_epu16(op1.m512i, op2.m512i)
320         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
321           Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m256i) / sizeof(r.m256i[0])) ; i++)
322             Записывает в r.m256i[i] значение _mm256_adds_epu16(op1.m256i[i], op2.m256i[i])
324           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
325             Цикл — for (int i = 0 ; i < HEDLEY_STATIC_CAST(int, sizeof(r.m128i) / sizeof(r.m128i[0])) ; i++)
326               Записывает в r.m128i[i] значение _mm_adds_epu16(op1.m128i[i], op2.m128i[i])
328             Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
329               Записывает в r.altivec значение vec_adds(op1.altivec, op2.altivec)
330               Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
331                 Записывает в r.altivec значение vec_packs( vec_unpackh(op1.altivec) + vec_unpackh(op2.altivec), vec_unpackl(op1.altivec) + vec_unpackl(op2.altivec) )
336                 Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
337                   Записывает в r.v128 значение wasm_u16x8_add_sat(op1.v128, op2.v128)
338                   Ветка препроцессора — #else
339                     Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
340                     Операция — i
340                     Фрагмент с неоднозначным синтаксисом — i++)
341                     Записывает в r.values[i] значение simde_math_adds_u16(op1.values[i], op2.values[i])
345     Возвращает r
```

<a id="sym-2101794"></a>

## simde_svqadd_n_u16

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 355 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svqadd_n_u16(simde_svuint16_t op1,uint16_t op2)
```

AST · строки 355–361

```
356 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
357   Возвращает svqadd_n_u16(op1, op2)
358   Ветка препроцессора — #else
359     Возвращает simde_svqadd_u16(op1, simde_svdup_n_u16(op2))
```

<a id="sym-2101795"></a>

## simde_svqadd_u32

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 369 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svqadd_u32(simde_svuint32_t op1,simde_svuint32_t op2)
```

AST с фрагментами · строки 369–394

```
370 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
371   Возвращает svqadd_u32(op1, op2)
372   Ветка препроцессора — #else
373     Объявляет — simde_svuint32_t r;
375     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
376       Записывает в r.neon значение vqaddq_u32(op1.neon, op2.neon)
377       Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
378         Записывает в r.altivec значение vec_adds(op1.altivec, op2.altivec)
379         Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
380           Записывает в r.altivec значение vec_packs( vec_unpackh(op1.altivec) + vec_unpackh(op2.altivec), vec_unpackl(op1.altivec) + vec_unpackl(op2.altivec) )
385           Ветка препроцессора — #else
386             Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
387             Операция — i
387             Фрагмент с неоднозначным синтаксисом — i++)
388             Записывает в r.values[i] значение simde_math_adds_u32(op1.values[i], op2.values[i])
392     Возвращает r
```

<a id="sym-2101796"></a>

## simde_svqadd_n_u32

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 402 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svqadd_n_u32(simde_svuint32_t op1,uint32_t op2)
```

AST · строки 402–408

```
403 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
404   Возвращает svqadd_n_u32(op1, op2)
405   Ветка препроцессора — #else
406     Возвращает simde_svqadd_u32(op1, simde_svdup_n_u32(op2))
```

<a id="sym-2101797"></a>

## simde_svqadd_u64

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 416 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svqadd_u64(simde_svuint64_t op1,simde_svuint64_t op2)
```

AST с фрагментами · строки 416–433

```
417 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
418   Возвращает svqadd_u64(op1, op2)
419   Ветка препроцессора — #else
420     Объявляет — simde_svuint64_t r;
422     Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
423       Записывает в r.neon значение vqaddq_u64(op1.neon, op2.neon)
424       Ветка препроцессора — #else
425         Объявляет — SIMDE_VECTORIZE for (int i = 0 ;
426         Операция — i
426         Фрагмент с неоднозначным синтаксисом — i++)
427         Записывает в r.values[i] значение simde_math_adds_u64(op1.values[i], op2.values[i])
431     Возвращает r
```

<a id="sym-2101798"></a>

## simde_svqadd_n_u64

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 441 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svqadd_n_u64(simde_svuint64_t op1,uint64_t op2)
```

AST · строки 441–447

```
442 Ветка препроцессора — #if defined(SIMDE_ARM_SVE_NATIVE)
443   Возвращает svqadd_n_u64(op1, op2)
444   Ветка препроцессора — #else
445     Возвращает simde_svqadd_u64(op1, simde_svdup_n_u64(op2))
```

<a id="sym-2101799"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 454 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svqadd(simde_svint8_t op1,simde_svint8_t op2)
```

AST · строки 454–454

```
454 Возвращает simde_svqadd_s8 (op1, op2)
```

<a id="sym-2101800"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 455 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svqadd(simde_svint16_t op1,simde_svint16_t op2)
```

AST · строки 455–455

```
455 Возвращает simde_svqadd_s16 (op1, op2)
```

<a id="sym-2101801"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 456 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svqadd(simde_svint32_t op1,simde_svint32_t op2)
```

AST · строки 456–456

```
456 Возвращает simde_svqadd_s32 (op1, op2)
```

<a id="sym-2101802"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 457 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svqadd(simde_svint64_t op1,simde_svint64_t op2)
```

AST · строки 457–457

```
457 Возвращает simde_svqadd_s64 (op1, op2)
```

<a id="sym-2101803"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 458 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svqadd(simde_svuint8_t op1,simde_svuint8_t op2)
```

AST · строки 458–458

```
458 Возвращает simde_svqadd_u8 (op1, op2)
```

<a id="sym-2101804"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 459 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svqadd(simde_svuint16_t op1,simde_svuint16_t op2)
```

AST · строки 459–459

```
459 Возвращает simde_svqadd_u16 (op1, op2)
```

<a id="sym-2101805"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 460 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svqadd(simde_svuint32_t op1,simde_svuint32_t op2)
```

AST · строки 460–460

```
460 Возвращает simde_svqadd_u32 (op1, op2)
```

<a id="sym-2101806"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 461 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svqadd(simde_svuint64_t op1,simde_svuint64_t op2)
```

AST · строки 461–461

```
461 Возвращает simde_svqadd_u64 (op1, op2)
```

<a id="sym-2101807"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 463 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svqadd(simde_svint8_t op1,int8_t op2)
```

AST · строки 463–463

```
463 Возвращает simde_svqadd_n_s8 (op1, op2)
```

<a id="sym-2101808"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 464 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svqadd(simde_svint16_t op1,int16_t op2)
```

Возвращает результат simde_svqadd_n_s16 с аргументами op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает simde_svqadd_n_s16(op1, op2)
```

<a id="sym-2101809"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 465 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svqadd(simde_svint32_t op1,int32_t op2)
```

Возвращает результат simde_svqadd_n_s32 с аргументами op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–465

```
465 Возвращает simde_svqadd_n_s32(op1, op2)
```

<a id="sym-2101810"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 466 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svqadd(simde_svint64_t op1,int64_t op2)
```

Возвращает результат simde_svqadd_n_s64 с аргументами op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–466

```
466 Возвращает simde_svqadd_n_s64(op1, op2)
```

<a id="sym-2101811"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 467 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svqadd(simde_svuint8_t op1,uint8_t op2)
```

AST · строки 467–467

```
467 Возвращает simde_svqadd_n_u8 (op1, op2)
```

<a id="sym-2101812"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 468 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svqadd(simde_svuint16_t op1,uint16_t op2)
```

Возвращает результат simde_svqadd_n_u16 с аргументами op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–468

```
468 Возвращает simde_svqadd_n_u16(op1, op2)
```

<a id="sym-2101813"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 469 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svqadd(simde_svuint32_t op1,uint32_t op2)
```

Возвращает результат simde_svqadd_n_u32 с аргументами op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–469

```
469 Возвращает simde_svqadd_n_u32(op1, op2)
```

<a id="sym-2101814"></a>

## simde_svqadd

Source/ThirdParty/simde/include/simde/arm/sve/qadd.h, строка 470 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svqadd(simde_svuint64_t op1,uint64_t op2)
```

Возвращает результат simde_svqadd_n_u64 с аргументами op1, op2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает simde_svqadd_n_u64(op1, op2)
```

<a id="sym-2101815"></a>

## simde_svreinterpret_s8_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 36 · function

```
HEDLEY_DIAGNOSTIC_PUSH SIMDE_DISABLE_UNWANTED_DIAGNOSTICS SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8_s16(simde_svint16_t op)
```

Возвращает результат svreinterpret_s8_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает svreinterpret_s8_s16(op)
```

<a id="sym-2101816"></a>

## simde_svreinterpret_s8_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 37 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8_s32(simde_svint32_t op)
```

Возвращает результат svreinterpret_s8_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает svreinterpret_s8_s32(op)
```

<a id="sym-2101817"></a>

## simde_svreinterpret_s8_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 38 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8_s64(simde_svint64_t op)
```

Возвращает результат svreinterpret_s8_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает svreinterpret_s8_s64(op)
```

<a id="sym-2101818"></a>

## simde_svreinterpret_s8_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 39 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8_u8(simde_svuint8_t op)
```

Возвращает результат svreinterpret_s8_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает svreinterpret_s8_u8(op)
```

<a id="sym-2101819"></a>

## simde_svreinterpret_s8_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 40 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8_u16(simde_svuint16_t op)
```

Возвращает результат svreinterpret_s8_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает svreinterpret_s8_u16(op)
```

<a id="sym-2101820"></a>

## simde_svreinterpret_s8_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 41 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8_u32(simde_svuint32_t op)
```

Возвращает результат svreinterpret_s8_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает svreinterpret_s8_u32(op)
```

<a id="sym-2101821"></a>

## simde_svreinterpret_s8_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 42 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8_u64(simde_svuint64_t op)
```

Возвращает результат svreinterpret_s8_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает svreinterpret_s8_u64(op)
```

<a id="sym-2101822"></a>

## simde_svreinterpret_s8_f16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 43 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8_f16(simde_svfloat16_t op)
```

Возвращает результат svreinterpret_s8_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает svreinterpret_s8_f16(op)
```

<a id="sym-2101823"></a>

## simde_svreinterpret_s8_f32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 44 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8_f32(simde_svfloat32_t op)
```

Возвращает результат svreinterpret_s8_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает svreinterpret_s8_f32(op)
```

<a id="sym-2101824"></a>

## simde_svreinterpret_s8_f64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 45 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8_f64(simde_svfloat64_t op)
```

Возвращает результат svreinterpret_s8_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает svreinterpret_s8_f64(op)
```

<a id="sym-2101825"></a>

## simde_svreinterpret_s16_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 46 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16_s8(simde_svint8_t op)
```

Возвращает результат svreinterpret_s16_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает svreinterpret_s16_s8(op)
```

<a id="sym-2101826"></a>

## simde_svreinterpret_s16_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 47 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16_s32(simde_svint32_t op)
```

Возвращает результат svreinterpret_s16_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает svreinterpret_s16_s32(op)
```

<a id="sym-2101827"></a>

## simde_svreinterpret_s16_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 48 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16_s64(simde_svint64_t op)
```

Возвращает результат svreinterpret_s16_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает svreinterpret_s16_s64(op)
```

<a id="sym-2101828"></a>

## simde_svreinterpret_s16_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 49 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16_u8(simde_svuint8_t op)
```

Возвращает результат svreinterpret_s16_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает svreinterpret_s16_u8(op)
```

<a id="sym-2101829"></a>

## simde_svreinterpret_s16_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 50 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16_u16(simde_svuint16_t op)
```

Возвращает результат svreinterpret_s16_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает svreinterpret_s16_u16(op)
```

<a id="sym-2101830"></a>

## simde_svreinterpret_s16_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 51 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16_u32(simde_svuint32_t op)
```

Возвращает результат svreinterpret_s16_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает svreinterpret_s16_u32(op)
```

<a id="sym-2101831"></a>

## simde_svreinterpret_s16_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 52 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16_u64(simde_svuint64_t op)
```

Возвращает результат svreinterpret_s16_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает svreinterpret_s16_u64(op)
```

<a id="sym-2101832"></a>

## simde_svreinterpret_s16_f16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16_f16(simde_svfloat16_t op)
```

Возвращает результат svreinterpret_s16_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает svreinterpret_s16_f16(op)
```

<a id="sym-2101833"></a>

## simde_svreinterpret_s16_f32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16_f32(simde_svfloat32_t op)
```

Возвращает результат svreinterpret_s16_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает svreinterpret_s16_f32(op)
```

<a id="sym-2101834"></a>

## simde_svreinterpret_s16_f64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16_f64(simde_svfloat64_t op)
```

Возвращает результат svreinterpret_s16_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает svreinterpret_s16_f64(op)
```

<a id="sym-2101835"></a>

## simde_svreinterpret_s32_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32_s8(simde_svint8_t op)
```

Возвращает результат svreinterpret_s32_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает svreinterpret_s32_s8(op)
```

<a id="sym-2101836"></a>

## simde_svreinterpret_s32_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32_s16(simde_svint16_t op)
```

Возвращает результат svreinterpret_s32_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает svreinterpret_s32_s16(op)
```

<a id="sym-2101837"></a>

## simde_svreinterpret_s32_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 58 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32_s64(simde_svint64_t op)
```

Возвращает результат svreinterpret_s32_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает svreinterpret_s32_s64(op)
```

<a id="sym-2101838"></a>

## simde_svreinterpret_s32_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 59 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32_u8(simde_svuint8_t op)
```

Возвращает результат svreinterpret_s32_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает svreinterpret_s32_u8(op)
```

<a id="sym-2101839"></a>

## simde_svreinterpret_s32_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 60 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32_u16(simde_svuint16_t op)
```

Возвращает результат svreinterpret_s32_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает svreinterpret_s32_u16(op)
```

<a id="sym-2101840"></a>

## simde_svreinterpret_s32_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 61 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32_u32(simde_svuint32_t op)
```

Возвращает результат svreinterpret_s32_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает svreinterpret_s32_u32(op)
```

<a id="sym-2101841"></a>

## simde_svreinterpret_s32_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 62 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32_u64(simde_svuint64_t op)
```

Возвращает результат svreinterpret_s32_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает svreinterpret_s32_u64(op)
```

<a id="sym-2101842"></a>

## simde_svreinterpret_s32_f16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 63 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32_f16(simde_svfloat16_t op)
```

Возвращает результат svreinterpret_s32_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает svreinterpret_s32_f16(op)
```

<a id="sym-2101843"></a>

## simde_svreinterpret_s32_f32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 64 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32_f32(simde_svfloat32_t op)
```

Возвращает результат svreinterpret_s32_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает svreinterpret_s32_f32(op)
```

<a id="sym-2101844"></a>

## simde_svreinterpret_s32_f64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 65 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32_f64(simde_svfloat64_t op)
```

Возвращает результат svreinterpret_s32_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает svreinterpret_s32_f64(op)
```

<a id="sym-2101845"></a>

## simde_svreinterpret_s64_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 66 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64_s8(simde_svint8_t op)
```

Возвращает результат svreinterpret_s64_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает svreinterpret_s64_s8(op)
```

<a id="sym-2101846"></a>

## simde_svreinterpret_s64_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64_s16(simde_svint16_t op)
```

Возвращает результат svreinterpret_s64_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает svreinterpret_s64_s16(op)
```

<a id="sym-2101847"></a>

## simde_svreinterpret_s64_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64_s32(simde_svint32_t op)
```

Возвращает результат svreinterpret_s64_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает svreinterpret_s64_s32(op)
```

<a id="sym-2101848"></a>

## simde_svreinterpret_s64_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64_u8(simde_svuint8_t op)
```

Возвращает результат svreinterpret_s64_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает svreinterpret_s64_u8(op)
```

<a id="sym-2101849"></a>

## simde_svreinterpret_s64_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64_u16(simde_svuint16_t op)
```

Возвращает результат svreinterpret_s64_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает svreinterpret_s64_u16(op)
```

<a id="sym-2101850"></a>

## simde_svreinterpret_s64_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64_u32(simde_svuint32_t op)
```

Возвращает результат svreinterpret_s64_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает svreinterpret_s64_u32(op)
```

<a id="sym-2101851"></a>

## simde_svreinterpret_s64_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64_u64(simde_svuint64_t op)
```

Возвращает результат svreinterpret_s64_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает svreinterpret_s64_u64(op)
```

<a id="sym-2101852"></a>

## simde_svreinterpret_s64_f16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64_f16(simde_svfloat16_t op)
```

Возвращает результат svreinterpret_s64_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает svreinterpret_s64_f16(op)
```

<a id="sym-2101853"></a>

## simde_svreinterpret_s64_f32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64_f32(simde_svfloat32_t op)
```

Возвращает результат svreinterpret_s64_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает svreinterpret_s64_f32(op)
```

<a id="sym-2101854"></a>

## simde_svreinterpret_s64_f64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 75 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64_f64(simde_svfloat64_t op)
```

Возвращает результат svreinterpret_s64_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает svreinterpret_s64_f64(op)
```

<a id="sym-2101855"></a>

## simde_svreinterpret_u8_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 76 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8_s8(simde_svint8_t op)
```

Возвращает результат svreinterpret_u8_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает svreinterpret_u8_s8(op)
```

<a id="sym-2101856"></a>

## simde_svreinterpret_u8_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8_s16(simde_svint16_t op)
```

Возвращает результат svreinterpret_u8_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает svreinterpret_u8_s16(op)
```

<a id="sym-2101857"></a>

## simde_svreinterpret_u8_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 78 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8_s32(simde_svint32_t op)
```

Возвращает результат svreinterpret_u8_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает svreinterpret_u8_s32(op)
```

<a id="sym-2101858"></a>

## simde_svreinterpret_u8_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 79 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8_s64(simde_svint64_t op)
```

Возвращает результат svreinterpret_u8_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает svreinterpret_u8_s64(op)
```

<a id="sym-2101859"></a>

## simde_svreinterpret_u8_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 80 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8_u16(simde_svuint16_t op)
```

Возвращает результат svreinterpret_u8_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает svreinterpret_u8_u16(op)
```

<a id="sym-2101860"></a>

## simde_svreinterpret_u8_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8_u32(simde_svuint32_t op)
```

Возвращает результат svreinterpret_u8_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает svreinterpret_u8_u32(op)
```

<a id="sym-2101861"></a>

## simde_svreinterpret_u8_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8_u64(simde_svuint64_t op)
```

Возвращает результат svreinterpret_u8_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает svreinterpret_u8_u64(op)
```

<a id="sym-2101862"></a>

## simde_svreinterpret_u8_f16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8_f16(simde_svfloat16_t op)
```

Возвращает результат svreinterpret_u8_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает svreinterpret_u8_f16(op)
```

<a id="sym-2101863"></a>

## simde_svreinterpret_u8_f32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8_f32(simde_svfloat32_t op)
```

Возвращает результат svreinterpret_u8_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает svreinterpret_u8_f32(op)
```

<a id="sym-2101864"></a>

## simde_svreinterpret_u8_f64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 85 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8_f64(simde_svfloat64_t op)
```

Возвращает результат svreinterpret_u8_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает svreinterpret_u8_f64(op)
```

<a id="sym-2101865"></a>

## simde_svreinterpret_u16_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16_s8(simde_svint8_t op)
```

Возвращает результат svreinterpret_u16_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает svreinterpret_u16_s8(op)
```

<a id="sym-2101866"></a>

## simde_svreinterpret_u16_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16_s16(simde_svint16_t op)
```

Возвращает результат svreinterpret_u16_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает svreinterpret_u16_s16(op)
```

<a id="sym-2101867"></a>

## simde_svreinterpret_u16_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16_s32(simde_svint32_t op)
```

Возвращает результат svreinterpret_u16_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает svreinterpret_u16_s32(op)
```

<a id="sym-2101868"></a>

## simde_svreinterpret_u16_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 89 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16_s64(simde_svint64_t op)
```

Возвращает результат svreinterpret_u16_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает svreinterpret_u16_s64(op)
```

<a id="sym-2101869"></a>

## simde_svreinterpret_u16_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 90 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16_u8(simde_svuint8_t op)
```

Возвращает результат svreinterpret_u16_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает svreinterpret_u16_u8(op)
```

<a id="sym-2101870"></a>

## simde_svreinterpret_u16_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 91 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16_u32(simde_svuint32_t op)
```

Возвращает результат svreinterpret_u16_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает svreinterpret_u16_u32(op)
```

<a id="sym-2101871"></a>

## simde_svreinterpret_u16_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 92 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16_u64(simde_svuint64_t op)
```

Возвращает результат svreinterpret_u16_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает svreinterpret_u16_u64(op)
```

<a id="sym-2101872"></a>

## simde_svreinterpret_u16_f16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 93 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16_f16(simde_svfloat16_t op)
```

Возвращает результат svreinterpret_u16_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает svreinterpret_u16_f16(op)
```

<a id="sym-2101873"></a>

## simde_svreinterpret_u16_f32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 94 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16_f32(simde_svfloat32_t op)
```

Возвращает результат svreinterpret_u16_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает svreinterpret_u16_f32(op)
```

<a id="sym-2101874"></a>

## simde_svreinterpret_u16_f64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16_f64(simde_svfloat64_t op)
```

Возвращает результат svreinterpret_u16_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает svreinterpret_u16_f64(op)
```

<a id="sym-2101875"></a>

## simde_svreinterpret_u32_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32_s8(simde_svint8_t op)
```

Возвращает результат svreinterpret_u32_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает svreinterpret_u32_s8(op)
```

<a id="sym-2101876"></a>

## simde_svreinterpret_u32_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32_s16(simde_svint16_t op)
```

Возвращает результат svreinterpret_u32_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает svreinterpret_u32_s16(op)
```

<a id="sym-2101877"></a>

## simde_svreinterpret_u32_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32_s32(simde_svint32_t op)
```

Возвращает результат svreinterpret_u32_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает svreinterpret_u32_s32(op)
```

<a id="sym-2101878"></a>

## simde_svreinterpret_u32_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32_s64(simde_svint64_t op)
```

Возвращает результат svreinterpret_u32_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает svreinterpret_u32_s64(op)
```

<a id="sym-2101879"></a>

## simde_svreinterpret_u32_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32_u8(simde_svuint8_t op)
```

Возвращает результат svreinterpret_u32_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает svreinterpret_u32_u8(op)
```

<a id="sym-2101880"></a>

## simde_svreinterpret_u32_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32_u16(simde_svuint16_t op)
```

Возвращает результат svreinterpret_u32_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает svreinterpret_u32_u16(op)
```

<a id="sym-2101881"></a>

## simde_svreinterpret_u32_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32_u64(simde_svuint64_t op)
```

Возвращает результат svreinterpret_u32_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает svreinterpret_u32_u64(op)
```

<a id="sym-2101882"></a>

## simde_svreinterpret_u32_f16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 103 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32_f16(simde_svfloat16_t op)
```

Возвращает результат svreinterpret_u32_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает svreinterpret_u32_f16(op)
```

<a id="sym-2101883"></a>

## simde_svreinterpret_u32_f32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 104 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32_f32(simde_svfloat32_t op)
```

Возвращает результат svreinterpret_u32_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает svreinterpret_u32_f32(op)
```

<a id="sym-2101884"></a>

## simde_svreinterpret_u32_f64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 105 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32_f64(simde_svfloat64_t op)
```

Возвращает результат svreinterpret_u32_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает svreinterpret_u32_f64(op)
```

<a id="sym-2101885"></a>

## simde_svreinterpret_u64_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 106 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64_s8(simde_svint8_t op)
```

Возвращает результат svreinterpret_u64_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает svreinterpret_u64_s8(op)
```

<a id="sym-2101886"></a>

## simde_svreinterpret_u64_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 107 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64_s16(simde_svint16_t op)
```

Возвращает результат svreinterpret_u64_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает svreinterpret_u64_s16(op)
```

<a id="sym-2101887"></a>

## simde_svreinterpret_u64_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 108 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64_s32(simde_svint32_t op)
```

Возвращает результат svreinterpret_u64_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает svreinterpret_u64_s32(op)
```

<a id="sym-2101888"></a>

## simde_svreinterpret_u64_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64_s64(simde_svint64_t op)
```

Возвращает результат svreinterpret_u64_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает svreinterpret_u64_s64(op)
```

<a id="sym-2101889"></a>

## simde_svreinterpret_u64_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 110 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64_u8(simde_svuint8_t op)
```

Возвращает результат svreinterpret_u64_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает svreinterpret_u64_u8(op)
```

<a id="sym-2101890"></a>

## simde_svreinterpret_u64_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64_u16(simde_svuint16_t op)
```

Возвращает результат svreinterpret_u64_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает svreinterpret_u64_u16(op)
```

<a id="sym-2101891"></a>

## simde_svreinterpret_u64_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64_u32(simde_svuint32_t op)
```

Возвращает результат svreinterpret_u64_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает svreinterpret_u64_u32(op)
```

<a id="sym-2101892"></a>

## simde_svreinterpret_u64_f16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 113 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64_f16(simde_svfloat16_t op)
```

Возвращает результат svreinterpret_u64_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает svreinterpret_u64_f16(op)
```

<a id="sym-2101893"></a>

## simde_svreinterpret_u64_f32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64_f32(simde_svfloat32_t op)
```

Возвращает результат svreinterpret_u64_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает svreinterpret_u64_f32(op)
```

<a id="sym-2101894"></a>

## simde_svreinterpret_u64_f64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64_f64(simde_svfloat64_t op)
```

Возвращает результат svreinterpret_u64_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает svreinterpret_u64_f64(op)
```

<a id="sym-2101895"></a>

## simde_svreinterpret_f16_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat16_t simde_svreinterpret_f16_s8(simde_svint8_t op)
```

Возвращает результат svreinterpret_f16_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает svreinterpret_f16_s8(op)
```

<a id="sym-2101896"></a>

## simde_svreinterpret_f16_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 117 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat16_t simde_svreinterpret_f16_s16(simde_svint16_t op)
```

Возвращает результат svreinterpret_f16_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает svreinterpret_f16_s16(op)
```

<a id="sym-2101897"></a>

## simde_svreinterpret_f16_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 118 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat16_t simde_svreinterpret_f16_s32(simde_svint32_t op)
```

Возвращает результат svreinterpret_f16_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает svreinterpret_f16_s32(op)
```

<a id="sym-2101898"></a>

## simde_svreinterpret_f16_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 119 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat16_t simde_svreinterpret_f16_s64(simde_svint64_t op)
```

Возвращает результат svreinterpret_f16_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает svreinterpret_f16_s64(op)
```

<a id="sym-2101899"></a>

## simde_svreinterpret_f16_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat16_t simde_svreinterpret_f16_u8(simde_svuint8_t op)
```

Возвращает результат svreinterpret_f16_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает svreinterpret_f16_u8(op)
```

<a id="sym-2101900"></a>

## simde_svreinterpret_f16_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 121 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat16_t simde_svreinterpret_f16_u16(simde_svuint16_t op)
```

Возвращает результат svreinterpret_f16_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает svreinterpret_f16_u16(op)
```

<a id="sym-2101901"></a>

## simde_svreinterpret_f16_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 122 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat16_t simde_svreinterpret_f16_u32(simde_svuint32_t op)
```

Возвращает результат svreinterpret_f16_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает svreinterpret_f16_u32(op)
```

<a id="sym-2101902"></a>

## simde_svreinterpret_f16_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat16_t simde_svreinterpret_f16_u64(simde_svuint64_t op)
```

Возвращает результат svreinterpret_f16_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает svreinterpret_f16_u64(op)
```

<a id="sym-2101903"></a>

## simde_svreinterpret_f16_f32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 124 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat16_t simde_svreinterpret_f16_f32(simde_svfloat32_t op)
```

Возвращает результат svreinterpret_f16_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает svreinterpret_f16_f32(op)
```

<a id="sym-2101904"></a>

## simde_svreinterpret_f16_f64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat16_t simde_svreinterpret_f16_f64(simde_svfloat64_t op)
```

Возвращает результат svreinterpret_f16_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает svreinterpret_f16_f64(op)
```

<a id="sym-2101905"></a>

## simde_svreinterpret_f32_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svreinterpret_f32_s8(simde_svint8_t op)
```

Возвращает результат svreinterpret_f32_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает svreinterpret_f32_s8(op)
```

<a id="sym-2101906"></a>

## simde_svreinterpret_f32_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 127 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svreinterpret_f32_s16(simde_svint16_t op)
```

Возвращает результат svreinterpret_f32_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает svreinterpret_f32_s16(op)
```

<a id="sym-2101907"></a>

## simde_svreinterpret_f32_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 128 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svreinterpret_f32_s32(simde_svint32_t op)
```

Возвращает результат svreinterpret_f32_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает svreinterpret_f32_s32(op)
```

<a id="sym-2101908"></a>

## simde_svreinterpret_f32_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svreinterpret_f32_s64(simde_svint64_t op)
```

Возвращает результат svreinterpret_f32_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает svreinterpret_f32_s64(op)
```

<a id="sym-2101909"></a>

## simde_svreinterpret_f32_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svreinterpret_f32_u8(simde_svuint8_t op)
```

Возвращает результат svreinterpret_f32_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает svreinterpret_f32_u8(op)
```

<a id="sym-2101910"></a>

## simde_svreinterpret_f32_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svreinterpret_f32_u16(simde_svuint16_t op)
```

Возвращает результат svreinterpret_f32_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает svreinterpret_f32_u16(op)
```

<a id="sym-2101911"></a>

## simde_svreinterpret_f32_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 132 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svreinterpret_f32_u32(simde_svuint32_t op)
```

Возвращает результат svreinterpret_f32_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает svreinterpret_f32_u32(op)
```

<a id="sym-2101912"></a>

## simde_svreinterpret_f32_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 133 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svreinterpret_f32_u64(simde_svuint64_t op)
```

Возвращает результат svreinterpret_f32_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает svreinterpret_f32_u64(op)
```

<a id="sym-2101913"></a>

## simde_svreinterpret_f32_f16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 134 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svreinterpret_f32_f16(simde_svfloat16_t op)
```

Возвращает результат svreinterpret_f32_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает svreinterpret_f32_f16(op)
```

<a id="sym-2101914"></a>

## simde_svreinterpret_f32_f64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 135 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat32_t simde_svreinterpret_f32_f64(simde_svfloat64_t op)
```

Возвращает результат svreinterpret_f32_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает svreinterpret_f32_f64(op)
```

<a id="sym-2101915"></a>

## simde_svreinterpret_f64_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svreinterpret_f64_s8(simde_svint8_t op)
```

Возвращает результат svreinterpret_f64_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает svreinterpret_f64_s8(op)
```

<a id="sym-2101916"></a>

## simde_svreinterpret_f64_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svreinterpret_f64_s16(simde_svint16_t op)
```

Возвращает результат svreinterpret_f64_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает svreinterpret_f64_s16(op)
```

<a id="sym-2101917"></a>

## simde_svreinterpret_f64_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svreinterpret_f64_s32(simde_svint32_t op)
```

Возвращает результат svreinterpret_f64_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает svreinterpret_f64_s32(op)
```

<a id="sym-2101918"></a>

## simde_svreinterpret_f64_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svreinterpret_f64_s64(simde_svint64_t op)
```

Возвращает результат svreinterpret_f64_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает svreinterpret_f64_s64(op)
```

<a id="sym-2101919"></a>

## simde_svreinterpret_f64_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 140 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svreinterpret_f64_u8(simde_svuint8_t op)
```

Возвращает результат svreinterpret_f64_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает svreinterpret_f64_u8(op)
```

<a id="sym-2101920"></a>

## simde_svreinterpret_f64_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 141 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svreinterpret_f64_u16(simde_svuint16_t op)
```

Возвращает результат svreinterpret_f64_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает svreinterpret_f64_u16(op)
```

<a id="sym-2101921"></a>

## simde_svreinterpret_f64_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 142 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svreinterpret_f64_u32(simde_svuint32_t op)
```

Возвращает результат svreinterpret_f64_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает svreinterpret_f64_u32(op)
```

<a id="sym-2101922"></a>

## simde_svreinterpret_f64_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svreinterpret_f64_u64(simde_svuint64_t op)
```

Возвращает результат svreinterpret_f64_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает svreinterpret_f64_u64(op)
```

<a id="sym-2101923"></a>

## simde_svreinterpret_f64_f16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 144 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svreinterpret_f64_f16(simde_svfloat16_t op)
```

Возвращает результат svreinterpret_f64_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает svreinterpret_f64_f16(op)
```

<a id="sym-2101924"></a>

## simde_svreinterpret_f64_f32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 145 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svfloat64_t simde_svreinterpret_f64_f32(simde_svfloat32_t op)
```

Возвращает результат svreinterpret_f64_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает svreinterpret_f64_f32(op)
```

<a id="sym-2101925"></a>

## simde_svreinterpret_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 260 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8(simde_svint16_t op)
```

Возвращает результат simde_svreinterpret_s8_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает simde_svreinterpret_s8_s16(op)
```

<a id="sym-2101926"></a>

## simde_svreinterpret_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 261 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8(simde_svint32_t op)
```

Возвращает результат simde_svreinterpret_s8_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает simde_svreinterpret_s8_s32(op)
```

<a id="sym-2101927"></a>

## simde_svreinterpret_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 262 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8(simde_svint64_t op)
```

Возвращает результат simde_svreinterpret_s8_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–262

```
262 Возвращает simde_svreinterpret_s8_s64(op)
```

<a id="sym-2101928"></a>

## simde_svreinterpret_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 263 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8(simde_svuint8_t op)
```

Возвращает результат simde_svreinterpret_s8_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает simde_svreinterpret_s8_u8(op)
```

<a id="sym-2101929"></a>

## simde_svreinterpret_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 264 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8(simde_svuint16_t op)
```

Возвращает результат simde_svreinterpret_s8_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает simde_svreinterpret_s8_u16(op)
```

<a id="sym-2101930"></a>

## simde_svreinterpret_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 265 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8(simde_svuint32_t op)
```

Возвращает результат simde_svreinterpret_s8_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–265

```
265 Возвращает simde_svreinterpret_s8_u32(op)
```

<a id="sym-2101931"></a>

## simde_svreinterpret_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 266 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8(simde_svuint64_t op)
```

Возвращает результат simde_svreinterpret_s8_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает simde_svreinterpret_s8_u64(op)
```

<a id="sym-2101932"></a>

## simde_svreinterpret_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 267 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8(simde_svfloat16_t op)
```

Возвращает результат simde_svreinterpret_s8_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–267

```
267 Возвращает simde_svreinterpret_s8_f16(op)
```

<a id="sym-2101933"></a>

## simde_svreinterpret_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 268 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8(simde_svfloat32_t op)
```

Возвращает результат simde_svreinterpret_s8_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает simde_svreinterpret_s8_f32(op)
```

<a id="sym-2101934"></a>

## simde_svreinterpret_s8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 269 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint8_t simde_svreinterpret_s8(simde_svfloat64_t op)
```

Возвращает результат simde_svreinterpret_s8_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает simde_svreinterpret_s8_f64(op)
```

<a id="sym-2101935"></a>

## simde_svreinterpret_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 270 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16(simde_svint8_t op)
```

Возвращает результат simde_svreinterpret_s16_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–270

```
270 Возвращает simde_svreinterpret_s16_s8(op)
```

<a id="sym-2101936"></a>

## simde_svreinterpret_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 271 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16(simde_svint32_t op)
```

Возвращает результат simde_svreinterpret_s16_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает simde_svreinterpret_s16_s32(op)
```

<a id="sym-2101937"></a>

## simde_svreinterpret_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 272 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16(simde_svint64_t op)
```

Возвращает результат simde_svreinterpret_s16_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–272

```
272 Возвращает simde_svreinterpret_s16_s64(op)
```

<a id="sym-2101938"></a>

## simde_svreinterpret_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 273 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16(simde_svuint8_t op)
```

Возвращает результат simde_svreinterpret_s16_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает simde_svreinterpret_s16_u8(op)
```

<a id="sym-2101939"></a>

## simde_svreinterpret_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 274 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16(simde_svuint16_t op)
```

Возвращает результат simde_svreinterpret_s16_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает simde_svreinterpret_s16_u16(op)
```

<a id="sym-2101940"></a>

## simde_svreinterpret_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 275 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16(simde_svuint32_t op)
```

Возвращает результат simde_svreinterpret_s16_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–275

```
275 Возвращает simde_svreinterpret_s16_u32(op)
```

<a id="sym-2101941"></a>

## simde_svreinterpret_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 276 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16(simde_svuint64_t op)
```

Возвращает результат simde_svreinterpret_s16_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает simde_svreinterpret_s16_u64(op)
```

<a id="sym-2101942"></a>

## simde_svreinterpret_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 277 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16(simde_svfloat16_t op)
```

Возвращает результат simde_svreinterpret_s16_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает simde_svreinterpret_s16_f16(op)
```

<a id="sym-2101943"></a>

## simde_svreinterpret_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 278 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16(simde_svfloat32_t op)
```

Возвращает результат simde_svreinterpret_s16_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает simde_svreinterpret_s16_f32(op)
```

<a id="sym-2101944"></a>

## simde_svreinterpret_s16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint16_t simde_svreinterpret_s16(simde_svfloat64_t op)
```

Возвращает результат simde_svreinterpret_s16_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает simde_svreinterpret_s16_f64(op)
```

<a id="sym-2101945"></a>

## simde_svreinterpret_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32(simde_svint8_t op)
```

Возвращает результат simde_svreinterpret_s32_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает simde_svreinterpret_s32_s8(op)
```

<a id="sym-2101946"></a>

## simde_svreinterpret_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 281 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32(simde_svint16_t op)
```

Возвращает результат simde_svreinterpret_s32_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает simde_svreinterpret_s32_s16(op)
```

<a id="sym-2101947"></a>

## simde_svreinterpret_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 282 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32(simde_svint64_t op)
```

Возвращает результат simde_svreinterpret_s32_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает simde_svreinterpret_s32_s64(op)
```

<a id="sym-2101948"></a>

## simde_svreinterpret_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 283 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32(simde_svuint8_t op)
```

Возвращает результат simde_svreinterpret_s32_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает simde_svreinterpret_s32_u8(op)
```

<a id="sym-2101949"></a>

## simde_svreinterpret_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 284 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32(simde_svuint16_t op)
```

Возвращает результат simde_svreinterpret_s32_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает simde_svreinterpret_s32_u16(op)
```

<a id="sym-2101950"></a>

## simde_svreinterpret_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 285 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32(simde_svuint32_t op)
```

Возвращает результат simde_svreinterpret_s32_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает simde_svreinterpret_s32_u32(op)
```

<a id="sym-2101951"></a>

## simde_svreinterpret_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 286 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32(simde_svuint64_t op)
```

Возвращает результат simde_svreinterpret_s32_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает simde_svreinterpret_s32_u64(op)
```

<a id="sym-2101952"></a>

## simde_svreinterpret_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 287 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32(simde_svfloat16_t op)
```

Возвращает результат simde_svreinterpret_s32_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает simde_svreinterpret_s32_f16(op)
```

<a id="sym-2101953"></a>

## simde_svreinterpret_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 288 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32(simde_svfloat32_t op)
```

Возвращает результат simde_svreinterpret_s32_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает simde_svreinterpret_s32_f32(op)
```

<a id="sym-2101954"></a>

## simde_svreinterpret_s32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 289 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint32_t simde_svreinterpret_s32(simde_svfloat64_t op)
```

Возвращает результат simde_svreinterpret_s32_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–289

```
289 Возвращает simde_svreinterpret_s32_f64(op)
```

<a id="sym-2101955"></a>

## simde_svreinterpret_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 290 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64(simde_svint8_t op)
```

Возвращает результат simde_svreinterpret_s64_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–290

```
290 Возвращает simde_svreinterpret_s64_s8(op)
```

<a id="sym-2101956"></a>

## simde_svreinterpret_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 291 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64(simde_svint16_t op)
```

Возвращает результат simde_svreinterpret_s64_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает simde_svreinterpret_s64_s16(op)
```

<a id="sym-2101957"></a>

## simde_svreinterpret_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 292 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64(simde_svint32_t op)
```

Возвращает результат simde_svreinterpret_s64_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает simde_svreinterpret_s64_s32(op)
```

<a id="sym-2101958"></a>

## simde_svreinterpret_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 293 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64(simde_svuint8_t op)
```

Возвращает результат simde_svreinterpret_s64_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает simde_svreinterpret_s64_u8(op)
```

<a id="sym-2101959"></a>

## simde_svreinterpret_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 294 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64(simde_svuint16_t op)
```

Возвращает результат simde_svreinterpret_s64_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает simde_svreinterpret_s64_u16(op)
```

<a id="sym-2101960"></a>

## simde_svreinterpret_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 295 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64(simde_svuint32_t op)
```

Возвращает результат simde_svreinterpret_s64_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает simde_svreinterpret_s64_u32(op)
```

<a id="sym-2101961"></a>

## simde_svreinterpret_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 296 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64(simde_svuint64_t op)
```

Возвращает результат simde_svreinterpret_s64_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает simde_svreinterpret_s64_u64(op)
```

<a id="sym-2101962"></a>

## simde_svreinterpret_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 297 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64(simde_svfloat16_t op)
```

Возвращает результат simde_svreinterpret_s64_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–297

```
297 Возвращает simde_svreinterpret_s64_f16(op)
```

<a id="sym-2101963"></a>

## simde_svreinterpret_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 298 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64(simde_svfloat32_t op)
```

Возвращает результат simde_svreinterpret_s64_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает simde_svreinterpret_s64_f32(op)
```

<a id="sym-2101964"></a>

## simde_svreinterpret_s64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 299 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svint64_t simde_svreinterpret_s64(simde_svfloat64_t op)
```

Возвращает результат simde_svreinterpret_s64_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает simde_svreinterpret_s64_f64(op)
```

<a id="sym-2101965"></a>

## simde_svreinterpret_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 300 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8(simde_svint8_t op)
```

Возвращает результат simde_svreinterpret_u8_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает simde_svreinterpret_u8_s8(op)
```

<a id="sym-2101966"></a>

## simde_svreinterpret_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 301 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8(simde_svint16_t op)
```

Возвращает результат simde_svreinterpret_u8_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает simde_svreinterpret_u8_s16(op)
```

<a id="sym-2101967"></a>

## simde_svreinterpret_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 302 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8(simde_svint32_t op)
```

Возвращает результат simde_svreinterpret_u8_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает simde_svreinterpret_u8_s32(op)
```

<a id="sym-2101968"></a>

## simde_svreinterpret_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 303 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8(simde_svint64_t op)
```

Возвращает результат simde_svreinterpret_u8_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает simde_svreinterpret_u8_s64(op)
```

<a id="sym-2101969"></a>

## simde_svreinterpret_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 304 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8(simde_svuint16_t op)
```

Возвращает результат simde_svreinterpret_u8_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает simde_svreinterpret_u8_u16(op)
```

<a id="sym-2101970"></a>

## simde_svreinterpret_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 305 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8(simde_svuint32_t op)
```

Возвращает результат simde_svreinterpret_u8_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает simde_svreinterpret_u8_u32(op)
```

<a id="sym-2101971"></a>

## simde_svreinterpret_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 306 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8(simde_svuint64_t op)
```

Возвращает результат simde_svreinterpret_u8_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–306

```
306 Возвращает simde_svreinterpret_u8_u64(op)
```

<a id="sym-2101972"></a>

## simde_svreinterpret_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 307 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8(simde_svfloat16_t op)
```

Возвращает результат simde_svreinterpret_u8_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–307

```
307 Возвращает simde_svreinterpret_u8_f16(op)
```

<a id="sym-2101973"></a>

## simde_svreinterpret_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 308 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8(simde_svfloat32_t op)
```

Возвращает результат simde_svreinterpret_u8_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–308

```
308 Возвращает simde_svreinterpret_u8_f32(op)
```

<a id="sym-2101974"></a>

## simde_svreinterpret_u8

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 309 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint8_t simde_svreinterpret_u8(simde_svfloat64_t op)
```

Возвращает результат simde_svreinterpret_u8_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает simde_svreinterpret_u8_f64(op)
```

<a id="sym-2101975"></a>

## simde_svreinterpret_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 310 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16(simde_svint8_t op)
```

Возвращает результат simde_svreinterpret_u16_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает simde_svreinterpret_u16_s8(op)
```

<a id="sym-2101976"></a>

## simde_svreinterpret_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 311 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16(simde_svint16_t op)
```

Возвращает результат simde_svreinterpret_u16_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–311

```
311 Возвращает simde_svreinterpret_u16_s16(op)
```

<a id="sym-2101977"></a>

## simde_svreinterpret_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 312 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16(simde_svint32_t op)
```

Возвращает результат simde_svreinterpret_u16_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает simde_svreinterpret_u16_s32(op)
```

<a id="sym-2101978"></a>

## simde_svreinterpret_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 313 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16(simde_svint64_t op)
```

Возвращает результат simde_svreinterpret_u16_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–313

```
313 Возвращает simde_svreinterpret_u16_s64(op)
```

<a id="sym-2101979"></a>

## simde_svreinterpret_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 314 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16(simde_svuint8_t op)
```

Возвращает результат simde_svreinterpret_u16_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–314

```
314 Возвращает simde_svreinterpret_u16_u8(op)
```

<a id="sym-2101980"></a>

## simde_svreinterpret_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 315 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16(simde_svuint32_t op)
```

Возвращает результат simde_svreinterpret_u16_u32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–315

```
315 Возвращает simde_svreinterpret_u16_u32(op)
```

<a id="sym-2101981"></a>

## simde_svreinterpret_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 316 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16(simde_svuint64_t op)
```

Возвращает результат simde_svreinterpret_u16_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–316

```
316 Возвращает simde_svreinterpret_u16_u64(op)
```

<a id="sym-2101982"></a>

## simde_svreinterpret_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 317 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16(simde_svfloat16_t op)
```

Возвращает результат simde_svreinterpret_u16_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает simde_svreinterpret_u16_f16(op)
```

<a id="sym-2101983"></a>

## simde_svreinterpret_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 318 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16(simde_svfloat32_t op)
```

Возвращает результат simde_svreinterpret_u16_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–318

```
318 Возвращает simde_svreinterpret_u16_f32(op)
```

<a id="sym-2101984"></a>

## simde_svreinterpret_u16

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 319 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint16_t simde_svreinterpret_u16(simde_svfloat64_t op)
```

Возвращает результат simde_svreinterpret_u16_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает simde_svreinterpret_u16_f64(op)
```

<a id="sym-2101985"></a>

## simde_svreinterpret_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 320 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32(simde_svint8_t op)
```

Возвращает результат simde_svreinterpret_u32_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает simde_svreinterpret_u32_s8(op)
```

<a id="sym-2101986"></a>

## simde_svreinterpret_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 321 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32(simde_svint16_t op)
```

Возвращает результат simde_svreinterpret_u32_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает simde_svreinterpret_u32_s16(op)
```

<a id="sym-2101987"></a>

## simde_svreinterpret_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 322 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32(simde_svint32_t op)
```

Возвращает результат simde_svreinterpret_u32_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–322

```
322 Возвращает simde_svreinterpret_u32_s32(op)
```

<a id="sym-2101988"></a>

## simde_svreinterpret_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 323 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32(simde_svint64_t op)
```

Возвращает результат simde_svreinterpret_u32_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–323

```
323 Возвращает simde_svreinterpret_u32_s64(op)
```

<a id="sym-2101989"></a>

## simde_svreinterpret_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 324 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32(simde_svuint8_t op)
```

Возвращает результат simde_svreinterpret_u32_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–324

```
324 Возвращает simde_svreinterpret_u32_u8(op)
```

<a id="sym-2101990"></a>

## simde_svreinterpret_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 325 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32(simde_svuint16_t op)
```

Возвращает результат simde_svreinterpret_u32_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–325

```
325 Возвращает simde_svreinterpret_u32_u16(op)
```

<a id="sym-2101991"></a>

## simde_svreinterpret_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 326 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32(simde_svuint64_t op)
```

Возвращает результат simde_svreinterpret_u32_u64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает simde_svreinterpret_u32_u64(op)
```

<a id="sym-2101992"></a>

## simde_svreinterpret_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 327 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32(simde_svfloat16_t op)
```

Возвращает результат simde_svreinterpret_u32_f16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–327

```
327 Возвращает simde_svreinterpret_u32_f16(op)
```

<a id="sym-2101993"></a>

## simde_svreinterpret_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 328 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32(simde_svfloat32_t op)
```

Возвращает результат simde_svreinterpret_u32_f32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–328

```
328 Возвращает simde_svreinterpret_u32_f32(op)
```

<a id="sym-2101994"></a>

## simde_svreinterpret_u32

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 329 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint32_t simde_svreinterpret_u32(simde_svfloat64_t op)
```

Возвращает результат simde_svreinterpret_u32_f64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–329

```
329 Возвращает simde_svreinterpret_u32_f64(op)
```

<a id="sym-2101995"></a>

## simde_svreinterpret_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 330 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64(simde_svint8_t op)
```

Возвращает результат simde_svreinterpret_u64_s8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–330

```
330 Возвращает simde_svreinterpret_u64_s8(op)
```

<a id="sym-2101996"></a>

## simde_svreinterpret_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 331 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64(simde_svint16_t op)
```

Возвращает результат simde_svreinterpret_u64_s16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает simde_svreinterpret_u64_s16(op)
```

<a id="sym-2101997"></a>

## simde_svreinterpret_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 332 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64(simde_svint32_t op)
```

Возвращает результат simde_svreinterpret_u64_s32 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–332

```
332 Возвращает simde_svreinterpret_u64_s32(op)
```

<a id="sym-2101998"></a>

## simde_svreinterpret_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 333 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64(simde_svint64_t op)
```

Возвращает результат simde_svreinterpret_u64_s64 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–333

```
333 Возвращает simde_svreinterpret_u64_s64(op)
```

<a id="sym-2101999"></a>

## simde_svreinterpret_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 334 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64(simde_svuint8_t op)
```

Возвращает результат simde_svreinterpret_u64_u8 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает simde_svreinterpret_u64_u8(op)
```

<a id="sym-2102000"></a>

## simde_svreinterpret_u64

Source/ThirdParty/simde/include/simde/arm/sve/reinterpret.h, строка 335 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_svuint64_t simde_svreinterpret_u64(simde_svuint16_t op)
```

Возвращает результат simde_svreinterpret_u64_u16 с аргументами op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–335

```
335 Возвращает simde_svreinterpret_u64_u16(op)
```

