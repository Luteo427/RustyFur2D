# Записи 705001–706000

[По модулям](README.md) · [Предыдущий том](symbols-0705.md) · [Следующий том](symbols-0707.md)

<a id="sym-705001"></a>

## cv::v_reduce_sum4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1252 · function

```
v_float32x8 cv::v_reduce_sum4(const v_float32x8 & a,const v_float32x8 & b,const v_float32x8 & c,const v_float32x8 & d)
```

AST · строки 1252–1258

```
1255 Объявляет — __m256 ab = _mm256_hadd_ps(a.val, b.val);
1256 Объявляет — __m256 cd = _mm256_hadd_ps(c.val, d.val);
1257 Возвращает v_float32x8(_mm256_hadd_ps(ab, cd))
```

<a id="sym-705002"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1260 · function

```
unsigned cv::v_reduce_sad(const v_uint8x32 & a,const v_uint8x32 & b)
```

AST · строки 1260–1265

```
1262 Объявляет — __m256i half = _mm256_sad_epu8(a.val, b.val);
1263 Объявляет — __m128i quarter = _mm_add_epi32(_v256_extract_low(half), _v256_extract_high(half));
1264 Возвращает (unsigned)_mm_cvtsi128_si32(_mm_add_epi32(quarter, _mm_unpackhi_epi64(quarter, quarter)))
```

<a id="sym-705003"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1266 · function

```
unsigned cv::v_reduce_sad(const v_int8x32 & a,const v_int8x32 & b)
```

AST · строки 1266–1272

```
1268 Объявляет — __m256i half = _mm256_set1_epi8(0x7f);
1269 Записывает в half значение _mm256_sad_epu8(_mm256_add_epi8(a.val, half), _mm256_add_epi8(b.val, half))
1270 Объявляет — __m128i quarter = _mm_add_epi32(_v256_extract_low(half), _v256_extract_high(half));
1271 Возвращает (unsigned)_mm_cvtsi128_si32(_mm_add_epi32(quarter, _mm_unpackhi_epi64(quarter, quarter)))
```

<a id="sym-705004"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1273 · function

```
unsigned cv::v_reduce_sad(const v_uint16x16 & a,const v_uint16x16 & b)
```

AST · строки 1273–1278

```
1275 Объявляет — v_uint32x8 l, h;
1276 Вызывает v_expand(v_add_wrap(a - b, b - a), l, h)
1277 Возвращает v_reduce_sum(l + h)
```

<a id="sym-705005"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1279 · function

```
unsigned cv::v_reduce_sad(const v_int16x16 & a,const v_int16x16 & b)
```

AST · строки 1279–1284

```
1281 Объявляет — v_uint32x8 l, h;
1282 Вызывает v_expand(v_reinterpret_as_u16(v_sub_wrap(v_max(a, b), v_min(a, b))), l, h)
1283 Возвращает v_reduce_sum(l + h)
```

<a id="sym-705006"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1285 · function

```
unsigned cv::v_reduce_sad(const v_uint32x8 & a,const v_uint32x8 & b)
```

AST · строки 1285–1288

```
1287 Возвращает v_reduce_sum(v_max(a, b) - v_min(a, b))
```

<a id="sym-705007"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1289 · function

```
unsigned cv::v_reduce_sad(const v_int32x8 & a,const v_int32x8 & b)
```

AST · строки 1289–1293

```
1291 Объявляет — v_int32x8 m = a < b;
1292 Возвращает v_reduce_sum(v_reinterpret_as_u32(((a - b) ^ m) - m))
```

<a id="sym-705008"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1294 · function

```
float cv::v_reduce_sad(const v_float32x8 & a,const v_float32x8 & b)
```

AST · строки 1294–1297

```
1296 Возвращает v_reduce_sum((a - b) & v_float32x8(_mm256_castsi256_ps(_mm256_set1_epi32(0x7fffffff))))
```

<a id="sym-705009"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1300 · function

```
v_uint8x32 cv::v_popcount(const v_uint8x32 & a)
```

AST · строки 1300–1307

```
1302 Объявляет — __m256i _popcnt_table = _mm256_setr_epi8(0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4);
1304 Объявляет — __m256i _popcnt_mask = _mm256_set1_epi8(0x0F);
1305 Возвращает v_uint8x32(_mm256_add_epi8(_mm256_shuffle_epi8(_popcnt_table, _mm256_and_si256( a.val , _popcnt_mask)), _mm256_shuffle_epi8(_popcnt_table, _mm256_and_si256(_mm256_srli_epi16(a.val, 4), _popcnt_mask))))
```

<a id="sym-705010"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1308 · function

```
v_uint16x16 cv::v_popcount(const v_uint16x16 & a)
```

AST · строки 1308–1313

```
1310 Объявляет — v_uint8x32 p = v_popcount(v_reinterpret_as_u8(a));
1311 Обновляет p операцией += с v_rotate_right<1>(p)
1312 Возвращает v_reinterpret_as_u16(p) & v256_setall_u16(0x00ff)
```

<a id="sym-705011"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1314 · function

```
v_uint32x8 cv::v_popcount(const v_uint32x8 & a)
```

AST · строки 1314–1320

```
1316 Объявляет — v_uint8x32 p = v_popcount(v_reinterpret_as_u8(a));
1317 Обновляет p операцией += с v_rotate_right<1>(p)
1318 Обновляет p операцией += с v_rotate_right<2>(p)
1319 Возвращает v_reinterpret_as_u32(p) & v256_setall_u32(0x000000ff)
```

<a id="sym-705012"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1321 · function

```
v_uint64x4 cv::v_popcount(const v_uint64x4 & a)
```

AST · строки 1321–1324

```
1323 Возвращает v_uint64x4(_mm256_sad_epu8(v_popcount(v_reinterpret_as_u8(a)).val, _mm256_setzero_si256()))
```

<a id="sym-705013"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1325 · function

```
v_uint8x32 cv::v_popcount(const v_int8x32 & a)
```

AST · строки 1325–1326

```
1326 Возвращает v_popcount(v_reinterpret_as_u8(a))
```

<a id="sym-705014"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1327 · function

```
v_uint16x16 cv::v_popcount(const v_int16x16 & a)
```

AST · строки 1327–1328

```
1328 Возвращает v_popcount(v_reinterpret_as_u16(a))
```

<a id="sym-705015"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1329 · function

```
v_uint32x8 cv::v_popcount(const v_int32x8 & a)
```

AST · строки 1329–1330

```
1330 Возвращает v_popcount(v_reinterpret_as_u32(a))
```

<a id="sym-705016"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1331 · function

```
v_uint64x4 cv::v_popcount(const v_int64x4 & a)
```

AST · строки 1331–1332

```
1332 Возвращает v_popcount(v_reinterpret_as_u64(a))
```

<a id="sym-705017"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1335 · function

```
int cv::v_signmask(const v_int8x32 & a)
```

Возвращает результат _mm256_movemask_epi8 с аргументами a.val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1335–1336

```
1336 Возвращает _mm256_movemask_epi8(a.val)
```

<a id="sym-705018"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1337 · function

```
int cv::v_signmask(const v_uint8x32 & a)
```

AST · строки 1337–1338

```
1338 Возвращает v_signmask(v_reinterpret_as_s8(a))
```

<a id="sym-705019"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1340 · function

```
int cv::v_signmask(const v_int16x16 & a)
```

AST · строки 1340–1341

```
1341 Возвращает v_signmask(v_pack(a, a)) & 0xFFFF
```

<a id="sym-705020"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1342 · function

```
int cv::v_signmask(const v_uint16x16 & a)
```

AST · строки 1342–1343

```
1343 Возвращает v_signmask(v_reinterpret_as_s16(a))
```

<a id="sym-705021"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1345 · function

```
int cv::v_signmask(const v_float32x8 & a)
```

Возвращает результат _mm256_movemask_ps с аргументами a.val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1345–1346

```
1346 Возвращает _mm256_movemask_ps(a.val)
```

<a id="sym-705022"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1347 · function

```
int cv::v_signmask(const v_float64x4 & a)
```

Возвращает результат _mm256_movemask_pd с аргументами a.val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1347–1348

```
1348 Возвращает _mm256_movemask_pd(a.val)
```

<a id="sym-705023"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1350 · function

```
int cv::v_signmask(const v_int32x8 & a)
```

AST · строки 1350–1351

```
1351 Возвращает v_signmask(v_reinterpret_as_f32(a))
```

<a id="sym-705024"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1352 · function

```
int cv::v_signmask(const v_uint32x8 & a)
```

AST · строки 1352–1353

```
1353 Возвращает v_signmask(v_reinterpret_as_f32(a))
```

<a id="sym-705025"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1355 · function

```
int cv::v_signmask(const v_int64x4 & a)
```

AST · строки 1355–1356

```
1356 Возвращает v_signmask(v_reinterpret_as_f64(a))
```

<a id="sym-705026"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1357 · function

```
int cv::v_signmask(const v_uint64x4 & a)
```

AST · строки 1357–1358

```
1358 Возвращает v_signmask(v_reinterpret_as_f64(a))
```

<a id="sym-705027"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1360 · function

```
int cv::v_scan_forward(const v_int8x32 & a)
```

AST · строки 1360–1360

```
1360 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a)))
```

<a id="sym-705028"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1361 · function

```
int cv::v_scan_forward(const v_uint8x32 & a)
```

AST · строки 1361–1361

```
1361 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a)))
```

<a id="sym-705029"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1362 · function

```
int cv::v_scan_forward(const v_int16x16 & a)
```

AST · строки 1362–1362

```
1362 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 2
```

<a id="sym-705030"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1363 · function

```
int cv::v_scan_forward(const v_uint16x16 & a)
```

AST · строки 1363–1363

```
1363 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 2
```

<a id="sym-705031"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1364 · function

```
int cv::v_scan_forward(const v_int32x8 & a)
```

AST · строки 1364–1364

```
1364 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 4
```

<a id="sym-705032"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1365 · function

```
int cv::v_scan_forward(const v_uint32x8 & a)
```

AST · строки 1365–1365

```
1365 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 4
```

<a id="sym-705033"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1366 · function

```
int cv::v_scan_forward(const v_float32x8 & a)
```

AST · строки 1366–1366

```
1366 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 4
```

<a id="sym-705034"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1367 · function

```
int cv::v_scan_forward(const v_int64x4 & a)
```

AST · строки 1367–1367

```
1367 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 8
```

<a id="sym-705035"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1368 · function

```
int cv::v_scan_forward(const v_uint64x4 & a)
```

AST · строки 1368–1368

```
1368 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 8
```

<a id="sym-705036"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1369 · function

```
int cv::v_scan_forward(const v_float64x4 & a)
```

AST · строки 1369–1369

```
1369 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 8
```

<a id="sym-705037"></a>

## cv::OPENCV_HAL_IMPL_AVX_CHECK_SHORT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1387 · function

```
cv::OPENCV_HAL_IMPL_AVX_CHECK_SHORT(v_uint16x16)
```

Границы Ctags · строки 1387–1423

```
1422 Возвращает a * b + c
```

<a id="sym-705038"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1425 · function

```
v_int32x8 cv::v_muladd(const v_int32x8 & a,const v_int32x8 & b,const v_int32x8 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1425–1428

```
1427 Возвращает v_fma(a, b, c)
```

<a id="sym-705039"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1430 · function

```
v_float32x8 cv::v_invsqrt(const v_float32x8 & x)
```

AST · строки 1430–1437

```
1432 Объявляет — v_float32x8 half = x * v256_setall_f32(0.5);
1433 Объявляет — v_float32x8 t = v_float32x8(_mm256_rsqrt_ps(x.val));
1435 Обновляет t операцией *= с v256_setall_f32(1.5) - ((t * t) * half)
1436 Возвращает t
```

<a id="sym-705040"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1439 · function

```
v_float64x4 cv::v_invsqrt(const v_float64x4 & x)
```

AST · строки 1439–1442

```
1441 Возвращает v256_setall_f64(1.) / v_sqrt(x)
```

<a id="sym-705041"></a>

## cv::OPENCV_HAL_IMPL_AVX_ABS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1449 · function

```
cv::OPENCV_HAL_IMPL_AVX_ABS(int8x32,epi8)
```

Границы Ctags · строки 1449–1454

```
1454 Возвращает x & v_float32x8(_mm256_castsi256_ps(_mm256_set1_epi32(0x7fffffff)))
```

<a id="sym-705042"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1455 · function

```
v_float64x4 cv::v_abs(const v_float64x4 & x)
```

AST · строки 1455–1456

```
1456 Возвращает x & v_float64x4(_mm256_castsi256_pd(_mm256_srli_epi64(_mm256_set1_epi64x(-1), 1)))
```

<a id="sym-705043"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1459 · function

```
v_uint8x32 cv::v_absdiff(const v_uint8x32 & a,const v_uint8x32 & b)
```

Возвращает результат v_add_wrap с аргументами a - b, b - a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1459–1460

```
1460 Возвращает v_add_wrap(a - b, b - a)
```

<a id="sym-705044"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1461 · function

```
v_uint16x16 cv::v_absdiff(const v_uint16x16 & a,const v_uint16x16 & b)
```

Возвращает результат v_add_wrap с аргументами a - b, b - a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1461–1462

```
1462 Возвращает v_add_wrap(a - b, b - a)
```

<a id="sym-705045"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1463 · function

```
v_uint32x8 cv::v_absdiff(const v_uint32x8 & a,const v_uint32x8 & b)
```

AST · строки 1463–1464

```
1464 Возвращает v_max(a, b) - v_min(a, b)
```

<a id="sym-705046"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1466 · function

```
v_uint8x32 cv::v_absdiff(const v_int8x32 & a,const v_int8x32 & b)
```

AST · строки 1466–1471

```
1468 Объявляет — v_int8x32 d = v_sub_wrap(a, b);
1469 Объявляет — v_int8x32 m = a < b;
1470 Возвращает v_reinterpret_as_u8(v_sub_wrap(d ^ m, m))
```

<a id="sym-705047"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1473 · function

```
v_uint16x16 cv::v_absdiff(const v_int16x16 & a,const v_int16x16 & b)
```

AST · строки 1473–1474

```
1474 Возвращает v_reinterpret_as_u16(v_sub_wrap(v_max(a, b), v_min(a, b)))
```

<a id="sym-705048"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1476 · function

```
v_uint32x8 cv::v_absdiff(const v_int32x8 & a,const v_int32x8 & b)
```

AST · строки 1476–1481

```
1478 Объявляет — v_int32x8 d = a - b;
1479 Объявляет — v_int32x8 m = a < b;
1480 Возвращает v_reinterpret_as_u32((d ^ m) - m)
```

<a id="sym-705049"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1483 · function

```
v_float32x8 cv::v_absdiff(const v_float32x8 & a,const v_float32x8 & b)
```

Возвращает результат v_abs с аргументами a - b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1483–1484

```
1484 Возвращает v_abs(a - b)
```

<a id="sym-705050"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1486 · function

```
v_float64x4 cv::v_absdiff(const v_float64x4 & a,const v_float64x4 & b)
```

Возвращает результат v_abs с аргументами a - b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1486–1487

```
1487 Возвращает v_abs(a - b)
```

<a id="sym-705051"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1490 · function

```
v_int8x32 cv::v_absdiffs(const v_int8x32 & a,const v_int8x32 & b)
```

AST · строки 1490–1495

```
1492 Объявляет — v_int8x32 d = a - b;
1493 Объявляет — v_int8x32 m = a < b;
1494 Возвращает (d ^ m) - m
```

<a id="sym-705052"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1496 · function

```
v_int16x16 cv::v_absdiffs(const v_int16x16 & a,const v_int16x16 & b)
```

AST · строки 1496–1497

```
1497 Возвращает v_max(a, b) - v_min(a, b)
```

<a id="sym-705053"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1502 · function

```
v_int32x8 cv::v_round(const v_float32x8 & a)
```

AST · строки 1502–1503

```
1503 Возвращает v_int32x8(_mm256_cvtps_epi32(a.val))
```

<a id="sym-705054"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1505 · function

```
v_int32x8 cv::v_round(const v_float64x4 & a)
```

AST · строки 1505–1506

```
1506 Возвращает v_int32x8(_mm256_castsi128_si256(_mm256_cvtpd_epi32(a.val)))
```

<a id="sym-705055"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1508 · function

```
v_int32x8 cv::v_round(const v_float64x4 & a,const v_float64x4 & b)
```

AST · строки 1508–1512

```
1510 Объявляет — __m128i ai = _mm256_cvtpd_epi32(a.val), bi = _mm256_cvtpd_epi32(b.val);
1511 Возвращает v_int32x8(_v256_combine(ai, bi))
```

<a id="sym-705056"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1514 · function

```
v_int32x8 cv::v_trunc(const v_float32x8 & a)
```

AST · строки 1514–1515

```
1515 Возвращает v_int32x8(_mm256_cvttps_epi32(a.val))
```

<a id="sym-705057"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1517 · function

```
v_int32x8 cv::v_trunc(const v_float64x4 & a)
```

AST · строки 1517–1518

```
1518 Возвращает v_int32x8(_mm256_castsi128_si256(_mm256_cvttpd_epi32(a.val)))
```

<a id="sym-705058"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1520 · function

```
v_int32x8 cv::v_floor(const v_float32x8 & a)
```

AST · строки 1520–1521

```
1521 Возвращает v_int32x8(_mm256_cvttps_epi32(_mm256_floor_ps(a.val)))
```

<a id="sym-705059"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1523 · function

```
v_int32x8 cv::v_floor(const v_float64x4 & a)
```

AST · строки 1523–1524

```
1524 Возвращает v_trunc(v_float64x4(_mm256_floor_pd(a.val)))
```

<a id="sym-705060"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1526 · function

```
v_int32x8 cv::v_ceil(const v_float32x8 & a)
```

AST · строки 1526–1527

```
1527 Возвращает v_int32x8(_mm256_cvttps_epi32(_mm256_ceil_ps(a.val)))
```

<a id="sym-705061"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1529 · function

```
v_int32x8 cv::v_ceil(const v_float64x4 & a)
```

AST · строки 1529–1530

```
1530 Возвращает v_trunc(v_float64x4(_mm256_ceil_pd(a.val)))
```

<a id="sym-705062"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1533 · function

```
v_float32x8 cv::v_cvt_f32(const v_int32x8 & a)
```

AST · строки 1533–1534

```
1534 Возвращает v_float32x8(_mm256_cvtepi32_ps(a.val))
```

<a id="sym-705063"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1536 · function

```
v_float32x8 cv::v_cvt_f32(const v_float64x4 & a)
```

AST · строки 1536–1537

```
1537 Возвращает v_float32x8(_mm256_castps128_ps256(_mm256_cvtpd_ps(a.val)))
```

<a id="sym-705064"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1539 · function

```
v_float32x8 cv::v_cvt_f32(const v_float64x4 & a,const v_float64x4 & b)
```

AST · строки 1539–1543

```
1541 Объявляет — __m128 af = _mm256_cvtpd_ps(a.val), bf = _mm256_cvtpd_ps(b.val);
1542 Возвращает v_float32x8(_v256_combine(af, bf))
```

<a id="sym-705065"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1545 · function

```
v_float64x4 cv::v_cvt_f64(const v_int32x8 & a)
```

AST · строки 1545–1546

```
1546 Возвращает v_float64x4(_mm256_cvtepi32_pd(_v256_extract_low(a.val)))
```

<a id="sym-705066"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1548 · function

```
v_float64x4 cv::v_cvt_f64_high(const v_int32x8 & a)
```

AST · строки 1548–1549

```
1549 Возвращает v_float64x4(_mm256_cvtepi32_pd(_v256_extract_high(a.val)))
```

<a id="sym-705067"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1551 · function

```
v_float64x4 cv::v_cvt_f64(const v_float32x8 & a)
```

AST · строки 1551–1552

```
1552 Возвращает v_float64x4(_mm256_cvtps_pd(_v256_extract_low(a.val)))
```

<a id="sym-705068"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1554 · function

```
v_float64x4 cv::v_cvt_f64_high(const v_float32x8 & a)
```

AST · строки 1554–1555

```
1555 Возвращает v_float64x4(_mm256_cvtps_pd(_v256_extract_high(a.val)))
```

<a id="sym-705069"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1558 · function

```
v_float64x4 cv::v_cvt_f64(const v_int64x4 & v)
```

AST · строки 1558–1577

```
1561 Объявляет — __m256i magic_i_lo = _mm256_set1_epi64x(0x4330000000000000);
1562 Объявляет — __m256i magic_i_hi32 = _mm256_set1_epi64x(0x4530000080000000);
1563 Объявляет — __m256i magic_i_all = _mm256_set1_epi64x(0x4530000080100000);
1564 Объявляет — __m256d magic_d_all = _mm256_castsi256_pd(magic_i_all);
1567 Объявляет — __m256i v_lo = _mm256_blend_epi32(magic_i_lo, v.val, 0x55);
1569 Объявляет — __m256i v_hi = _mm256_srli_epi64(v.val, 32);
1571 Записывает в v_hi значение _mm256_xor_si256(v_hi, magic_i_hi32)
1573 Объявляет — __m256d v_hi_dbl = _mm256_sub_pd(_mm256_castsi256_pd(v_hi), magic_d_all);
1575 Объявляет — __m256d result = _mm256_add_pd(v_hi_dbl, _mm256_castsi256_pd(v_lo));
1576 Возвращает v_float64x4(result)
```

<a id="sym-705070"></a>

## cv::v256_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1581 · function

```
v_int8x32 cv::v256_lut(const schar * tab,const int * idx)
```

AST · строки 1581–1587

```
1583 Возвращает v_int8x32(_mm256_setr_epi8(tab[idx[ 0]], tab[idx[ 1]], tab[idx[ 2]], tab[idx[ 3]], tab[idx[ 4]], tab[idx[ 5]], tab[idx[ 6]], tab[idx[ 7]], tab[idx[ 8]], tab[idx[ 9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]], tab[idx[16]], tab[idx[17]], tab[idx[18]], tab[idx[19]], tab[idx[20]], tab[idx[21]], tab[idx[22]], tab[idx[23]], tab[idx[24]], tab[idx[25]], tab[idx[26]], tab[idx[27]], tab[idx[28]], tab[idx[29]], tab[idx[30]], tab[idx[31]]))
```

<a id="sym-705071"></a>

## cv::v256_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1588 · function

```
v_int8x32 cv::v256_lut_pairs(const schar * tab,const int * idx)
```

AST · строки 1588–1594

```
1590 Возвращает v_int8x32(_mm256_setr_epi16(*(const short*)(tab + idx[ 0]), *(const short*)(tab + idx[ 1]), *(const short*)(tab + idx[ 2]), *(const short*)(tab + idx[ 3]), *(const short*)(tab + idx[ 4]), *(const short*)(tab + idx[ 5]), *(const short*)(tab + idx[ 6]), *(const short*)(tab + idx[ 7]), *(const short*)(tab + idx[ 8]), *(const short*)(tab + idx[ 9]), *(const short*)(tab + idx[10]), *(const short*)(tab + idx[11]), *(const short*)(tab + idx[12]), *(const short*)(tab + idx[13]), *(const short*)(tab + idx[14]), *(const short*)(tab + idx[15])))
```

<a id="sym-705072"></a>

## cv::v256_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1595 · function

```
v_int8x32 cv::v256_lut_quads(const schar * tab,const int * idx)
```

AST · строки 1595–1598

```
1597 Возвращает v_int8x32(_mm256_i32gather_epi32((const int*)tab, _mm256_loadu_si256((const __m256i*)idx), 1))
```

<a id="sym-705073"></a>

## cv::v256_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1599 · function

```
v_uint8x32 cv::v256_lut(const uchar * tab,const int * idx)
```

AST · строки 1599–1599

```
1599 Возвращает v_reinterpret_as_u8(v256_lut((const schar *)tab, idx))
```

<a id="sym-705074"></a>

## cv::v256_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1600 · function

```
v_uint8x32 cv::v256_lut_pairs(const uchar * tab,const int * idx)
```

AST · строки 1600–1600

```
1600 Возвращает v_reinterpret_as_u8(v256_lut_pairs((const schar *)tab, idx))
```

<a id="sym-705075"></a>

## cv::v256_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1601 · function

```
v_uint8x32 cv::v256_lut_quads(const uchar * tab,const int * idx)
```

AST · строки 1601–1601

```
1601 Возвращает v_reinterpret_as_u8(v256_lut_quads((const schar *)tab, idx))
```

<a id="sym-705076"></a>

## cv::v256_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1603 · function

```
v_int16x16 cv::v256_lut(const short * tab,const int * idx)
```

AST · строки 1603–1607

```
1605 Возвращает v_int16x16(_mm256_setr_epi16(tab[idx[0]], tab[idx[1]], tab[idx[ 2]], tab[idx[ 3]], tab[idx[ 4]], tab[idx[ 5]], tab[idx[ 6]], tab[idx[ 7]], tab[idx[8]], tab[idx[9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]]))
```

<a id="sym-705077"></a>

## cv::v256_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1608 · function

```
v_int16x16 cv::v256_lut_pairs(const short * tab,const int * idx)
```

AST · строки 1608–1611

```
1610 Возвращает v_int16x16(_mm256_i32gather_epi32((const int*)tab, _mm256_loadu_si256((const __m256i*)idx), 2))
```

<a id="sym-705078"></a>

## cv::v256_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1612 · function

```
v_int16x16 cv::v256_lut_quads(const short * tab,const int * idx)
```

AST · строки 1612–1619

```
1614 Ветка препроцессора — #if defined(__GNUC__)
1615   Возвращает v_int16x16(_mm256_i32gather_epi64((const long long int*)tab, _mm_loadu_si128((const __m128i*)idx), 2))
1616   Ветка препроцессора — #else
1617     Возвращает v_int16x16(_mm256_i32gather_epi64((const int64*)tab, _mm_loadu_si128((const __m128i*)idx), 2))
```

<a id="sym-705079"></a>

## cv::v256_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1620 · function

```
v_uint16x16 cv::v256_lut(const ushort * tab,const int * idx)
```

AST · строки 1620–1620

```
1620 Возвращает v_reinterpret_as_u16(v256_lut((const short *)tab, idx))
```

<a id="sym-705080"></a>

## cv::v256_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1621 · function

```
v_uint16x16 cv::v256_lut_pairs(const ushort * tab,const int * idx)
```

AST · строки 1621–1621

```
1621 Возвращает v_reinterpret_as_u16(v256_lut_pairs((const short *)tab, idx))
```

<a id="sym-705081"></a>

## cv::v256_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1622 · function

```
v_uint16x16 cv::v256_lut_quads(const ushort * tab,const int * idx)
```

AST · строки 1622–1622

```
1622 Возвращает v_reinterpret_as_u16(v256_lut_quads((const short *)tab, idx))
```

<a id="sym-705082"></a>

## cv::v256_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1624 · function

```
v_int32x8 cv::v256_lut(const int * tab,const int * idx)
```

AST · строки 1624–1627

```
1626 Возвращает v_int32x8(_mm256_i32gather_epi32(tab, _mm256_loadu_si256((const __m256i*)idx), 4))
```

<a id="sym-705083"></a>

## cv::v256_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1628 · function

```
v_int32x8 cv::v256_lut_pairs(const int * tab,const int * idx)
```

AST · строки 1628–1635

```
1630 Ветка препроцессора — #if defined(__GNUC__)
1631   Возвращает v_int32x8(_mm256_i32gather_epi64((const long long int*)tab, _mm_loadu_si128((const __m128i*)idx), 4))
1632   Ветка препроцессора — #else
1633     Возвращает v_int32x8(_mm256_i32gather_epi64((const int64*)tab, _mm_loadu_si128((const __m128i*)idx), 4))
```

<a id="sym-705084"></a>

## cv::v256_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1636 · function

```
v_int32x8 cv::v256_lut_quads(const int * tab,const int * idx)
```

AST · строки 1636–1639

```
1638 Возвращает v_int32x8(_v256_combine(_mm_loadu_si128((const __m128i*)(tab + idx[0])), _mm_loadu_si128((const __m128i*)(tab + idx[1]))))
```

<a id="sym-705085"></a>

## cv::v256_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1640 · function

```
v_uint32x8 cv::v256_lut(const unsigned * tab,const int * idx)
```

AST · строки 1640–1640

```
1640 Возвращает v_reinterpret_as_u32(v256_lut((const int *)tab, idx))
```

<a id="sym-705086"></a>

## cv::v256_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1641 · function

```
v_uint32x8 cv::v256_lut_pairs(const unsigned * tab,const int * idx)
```

AST · строки 1641–1641

```
1641 Возвращает v_reinterpret_as_u32(v256_lut_pairs((const int *)tab, idx))
```

<a id="sym-705087"></a>

## cv::v256_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1642 · function

```
v_uint32x8 cv::v256_lut_quads(const unsigned * tab,const int * idx)
```

AST · строки 1642–1642

```
1642 Возвращает v_reinterpret_as_u32(v256_lut_quads((const int *)tab, idx))
```

<a id="sym-705088"></a>

## cv::v256_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1644 · function

```
v_int64x4 cv::v256_lut(const int64 * tab,const int * idx)
```

AST · строки 1644–1651

```
1646 Ветка препроцессора — #if defined(__GNUC__)
1647   Возвращает v_int64x4(_mm256_i32gather_epi64((const long long int*)tab, _mm_loadu_si128((const __m128i*)idx), 8))
1648   Ветка препроцессора — #else
1649     Возвращает v_int64x4(_mm256_i32gather_epi64(tab, _mm_loadu_si128((const __m128i*)idx), 8))
```

<a id="sym-705089"></a>

## cv::v256_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1652 · function

```
v_int64x4 cv::v256_lut_pairs(const int64 * tab,const int * idx)
```

AST · строки 1652–1655

```
1654 Возвращает v_int64x4(_v256_combine(_mm_loadu_si128((const __m128i*)(tab + idx[0])), _mm_loadu_si128((const __m128i*)(tab + idx[1]))))
```

<a id="sym-705090"></a>

## cv::v256_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1656 · function

```
v_uint64x4 cv::v256_lut(const uint64 * tab,const int * idx)
```

AST · строки 1656–1656

```
1656 Возвращает v_reinterpret_as_u64(v256_lut((const int64 *)tab, idx))
```

<a id="sym-705091"></a>

## cv::v256_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1657 · function

```
v_uint64x4 cv::v256_lut_pairs(const uint64 * tab,const int * idx)
```

AST · строки 1657–1657

```
1657 Возвращает v_reinterpret_as_u64(v256_lut_pairs((const int64 *)tab, idx))
```

<a id="sym-705092"></a>

## cv::v256_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1659 · function

```
v_float32x8 cv::v256_lut(const float * tab,const int * idx)
```

AST · строки 1659–1662

```
1661 Возвращает v_float32x8(_mm256_i32gather_ps(tab, _mm256_loadu_si256((const __m256i*)idx), 4))
```

<a id="sym-705093"></a>

## cv::v256_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1663 · function

```
v_float32x8 cv::v256_lut_pairs(const float * tab,const int * idx)
```

AST · строки 1663–1663

```
1663 Возвращает v_reinterpret_as_f32(v256_lut_pairs((const int *)tab, idx))
```

<a id="sym-705094"></a>

## cv::v256_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1664 · function

```
v_float32x8 cv::v256_lut_quads(const float * tab,const int * idx)
```

AST · строки 1664–1664

```
1664 Возвращает v_reinterpret_as_f32(v256_lut_quads((const int *)tab, idx))
```

<a id="sym-705095"></a>

## cv::v256_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1666 · function

```
v_float64x4 cv::v256_lut(const double * tab,const int * idx)
```

AST · строки 1666–1669

```
1668 Возвращает v_float64x4(_mm256_i32gather_pd(tab, _mm_loadu_si128((const __m128i*)idx), 8))
```

<a id="sym-705096"></a>

## cv::v256_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1670 · function

```
v_float64x4 cv::v256_lut_pairs(const double * tab,const int * idx)
```

AST · строки 1670–1670

```
1670 Возвращает v_float64x4(_v256_combine(_mm_loadu_pd(tab + idx[0]), _mm_loadu_pd(tab + idx[1])))
```

<a id="sym-705097"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1672 · function

```
v_int32x8 cv::v_lut(const int * tab,const v_int32x8 & idxvec)
```

AST · строки 1672–1675

```
1674 Возвращает v_int32x8(_mm256_i32gather_epi32(tab, idxvec.val, 4))
```

<a id="sym-705098"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1677 · function

```
v_uint32x8 cv::v_lut(const unsigned * tab,const v_int32x8 & idxvec)
```

AST · строки 1677–1680

```
1679 Возвращает v_reinterpret_as_u32(v_lut((const int *)tab, idxvec))
```

<a id="sym-705099"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1682 · function

```
v_float32x8 cv::v_lut(const float * tab,const v_int32x8 & idxvec)
```

AST · строки 1682–1685

```
1684 Возвращает v_float32x8(_mm256_i32gather_ps(tab, idxvec.val, 4))
```

<a id="sym-705100"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1687 · function

```
v_float64x4 cv::v_lut(const double * tab,const v_int32x8 & idxvec)
```

AST · строки 1687–1690

```
1689 Возвращает v_float64x4(_mm256_i32gather_pd(tab, _mm256_castsi256_si128(idxvec.val), 8))
```

<a id="sym-705101"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1692 · function

```
void cv::v_lut_deinterleave(const float * tab,const v_int32x8 & idxvec,v_float32x8 & x,v_float32x8 & y)
```

AST с фрагментами · строки 1692–1714

```
1694 Объявляет — int CV_DECL_ALIGNED(32)
1694 Операция — idx[8]
1695 Вызывает v_store_aligned(idx, idxvec)
1696 Объявляет — __m128 z = _mm_setzero_ps();
1697 Объявляет — __m128 xy01, xy45, xy23, xy67;
1698 Записывает в xy01 значение _mm_loadl_pi(z, (const __m64*)(tab + idx[0]))
1699 Записывает в xy01 значение _mm_loadh_pi(xy01, (const __m64*)(tab + idx[1]))
1700 Записывает в xy45 значение _mm_loadl_pi(z, (const __m64*)(tab + idx[4]))
1701 Записывает в xy45 значение _mm_loadh_pi(xy45, (const __m64*)(tab + idx[5]))
1702 Объявляет — __m256 xy0145 = _v256_combine(xy01, xy45);
1703 Записывает в xy23 значение _mm_loadl_pi(z, (const __m64*)(tab + idx[2]))
1704 Записывает в xy23 значение _mm_loadh_pi(xy23, (const __m64*)(tab + idx[3]))
1705 Записывает в xy67 значение _mm_loadl_pi(z, (const __m64*)(tab + idx[6]))
1706 Записывает в xy67 значение _mm_loadh_pi(xy67, (const __m64*)(tab + idx[7]))
1707 Объявляет — __m256 xy2367 = _v256_combine(xy23, xy67);
1709 Объявляет — __m256 xxyy0145 = _mm256_unpacklo_ps(xy0145, xy2367);
1710 Объявляет — __m256 xxyy2367 = _mm256_unpackhi_ps(xy0145, xy2367);
1712 Записывает в x значение v_float32x8(_mm256_unpacklo_ps(xxyy0145, xxyy2367))
1713 Записывает в y значение v_float32x8(_mm256_unpackhi_ps(xxyy0145, xxyy2367))
```

<a id="sym-705102"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1716 · function

```
void cv::v_lut_deinterleave(const double * tab,const v_int32x8 & idxvec,v_float64x4 & x,v_float64x4 & y)
```

AST с фрагментами · строки 1716–1729

```
1718 Объявляет — int CV_DECL_ALIGNED(32)
1718 Операция — idx[4]
1719 Вызывает v_store_low(idx, idxvec)
1720 Объявляет — __m128d xy0 = _mm_loadu_pd(tab + idx[0]);
1721 Объявляет — __m128d xy2 = _mm_loadu_pd(tab + idx[2]);
1722 Объявляет — __m128d xy1 = _mm_loadu_pd(tab + idx[1]);
1723 Объявляет — __m128d xy3 = _mm_loadu_pd(tab + idx[3]);
1724 Объявляет — __m256d xy02 = _v256_combine(xy0, xy2);
1725 Объявляет — __m256d xy13 = _v256_combine(xy1, xy3);
1727 Записывает в x значение v_float64x4(_mm256_unpacklo_pd(xy02, xy13))
1728 Записывает в y значение v_float64x4(_mm256_unpackhi_pd(xy02, xy13))
```

<a id="sym-705103"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1731 · function

```
v_int8x32 cv::v_interleave_pairs(const v_int8x32 & vec)
```

AST · строки 1731–1734

```
1733 Возвращает v_int8x32(_mm256_shuffle_epi8(vec.val, _mm256_set_epi64x(0x0f0d0e0c0b090a08, 0x0705060403010200, 0x0f0d0e0c0b090a08, 0x0705060403010200)))
```

<a id="sym-705104"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1735 · function

```
v_uint8x32 cv::v_interleave_pairs(const v_uint8x32 & vec)
```

AST · строки 1735–1735

```
1735 Возвращает v_reinterpret_as_u8(v_interleave_pairs(v_reinterpret_as_s8(vec)))
```

<a id="sym-705105"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1736 · function

```
v_int8x32 cv::v_interleave_quads(const v_int8x32 & vec)
```

AST · строки 1736–1739

```
1738 Возвращает v_int8x32(_mm256_shuffle_epi8(vec.val, _mm256_set_epi64x(0x0f0b0e0a0d090c08, 0x0703060205010400, 0x0f0b0e0a0d090c08, 0x0703060205010400)))
```

<a id="sym-705106"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1740 · function

```
v_uint8x32 cv::v_interleave_quads(const v_uint8x32 & vec)
```

AST · строки 1740–1740

```
1740 Возвращает v_reinterpret_as_u8(v_interleave_quads(v_reinterpret_as_s8(vec)))
```

<a id="sym-705107"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1742 · function

```
v_int16x16 cv::v_interleave_pairs(const v_int16x16 & vec)
```

AST · строки 1742–1745

```
1744 Возвращает v_int16x16(_mm256_shuffle_epi8(vec.val, _mm256_set_epi64x(0x0f0e0b0a0d0c0908, 0x0706030205040100, 0x0f0e0b0a0d0c0908, 0x0706030205040100)))
```

<a id="sym-705108"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1746 · function

```
v_uint16x16 cv::v_interleave_pairs(const v_uint16x16 & vec)
```

AST · строки 1746–1746

```
1746 Возвращает v_reinterpret_as_u16(v_interleave_pairs(v_reinterpret_as_s16(vec)))
```

<a id="sym-705109"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1747 · function

```
v_int16x16 cv::v_interleave_quads(const v_int16x16 & vec)
```

AST · строки 1747–1750

```
1749 Возвращает v_int16x16(_mm256_shuffle_epi8(vec.val, _mm256_set_epi64x(0x0f0e07060d0c0504, 0x0b0a030209080100, 0x0f0e07060d0c0504, 0x0b0a030209080100)))
```

<a id="sym-705110"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1751 · function

```
v_uint16x16 cv::v_interleave_quads(const v_uint16x16 & vec)
```

AST · строки 1751–1751

```
1751 Возвращает v_reinterpret_as_u16(v_interleave_quads(v_reinterpret_as_s16(vec)))
```

<a id="sym-705111"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1753 · function

```
v_int32x8 cv::v_interleave_pairs(const v_int32x8 & vec)
```

AST · строки 1753–1756

```
1755 Возвращает v_int32x8(_mm256_shuffle_epi32(vec.val, _MM_SHUFFLE(3, 1, 2, 0)))
```

<a id="sym-705112"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1757 · function

```
v_uint32x8 cv::v_interleave_pairs(const v_uint32x8 & vec)
```

AST · строки 1757–1757

```
1757 Возвращает v_reinterpret_as_u32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-705113"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1758 · function

```
v_float32x8 cv::v_interleave_pairs(const v_float32x8 & vec)
```

AST · строки 1758–1758

```
1758 Возвращает v_reinterpret_as_f32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-705114"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1760 · function

```
v_int8x32 cv::v_pack_triplets(const v_int8x32 & vec)
```

AST · строки 1760–1764

```
1762 Возвращает v_int8x32(_mm256_permutevar8x32_epi32(_mm256_shuffle_epi8(vec.val, _mm256_broadcastsi128_si256(_mm_set_epi64x(0xffffff0f0e0d0c0a, 0x0908060504020100))), _mm256_set_epi64x(0x0000000700000007, 0x0000000600000005, 0x0000000400000002, 0x0000000100000000)))
```

<a id="sym-705115"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1765 · function

```
v_uint8x32 cv::v_pack_triplets(const v_uint8x32 & vec)
```

AST · строки 1765–1765

```
1765 Возвращает v_reinterpret_as_u8(v_pack_triplets(v_reinterpret_as_s8(vec)))
```

<a id="sym-705116"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1767 · function

```
v_int16x16 cv::v_pack_triplets(const v_int16x16 & vec)
```

AST · строки 1767–1771

```
1769 Возвращает v_int16x16(_mm256_permutevar8x32_epi32(_mm256_shuffle_epi8(vec.val, _mm256_broadcastsi128_si256(_mm_set_epi64x(0xffff0f0e0d0c0b0a, 0x0908050403020100))), _mm256_set_epi64x(0x0000000700000007, 0x0000000600000005, 0x0000000400000002, 0x0000000100000000)))
```

<a id="sym-705117"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1772 · function

```
v_uint16x16 cv::v_pack_triplets(const v_uint16x16 & vec)
```

AST · строки 1772–1772

```
1772 Возвращает v_reinterpret_as_u16(v_pack_triplets(v_reinterpret_as_s16(vec)))
```

<a id="sym-705118"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1774 · function

```
v_int32x8 cv::v_pack_triplets(const v_int32x8 & vec)
```

AST · строки 1774–1777

```
1776 Возвращает v_int32x8(_mm256_permutevar8x32_epi32(vec.val, _mm256_set_epi64x(0x0000000700000007, 0x0000000600000005, 0x0000000400000002, 0x0000000100000000)))
```

<a id="sym-705119"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1778 · function

```
v_uint32x8 cv::v_pack_triplets(const v_uint32x8 & vec)
```

AST · строки 1778–1778

```
1778 Возвращает v_reinterpret_as_u32(v_pack_triplets(v_reinterpret_as_s32(vec)))
```

<a id="sym-705120"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1779 · function

```
v_float32x8 cv::v_pack_triplets(const v_float32x8 & vec)
```

AST · строки 1779–1782

```
1781 Возвращает v_float32x8(_mm256_permutevar8x32_ps(vec.val, _mm256_set_epi64x(0x0000000700000007, 0x0000000600000005, 0x0000000400000002, 0x0000000100000000)))
```

<a id="sym-705121"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1789 · function

```
v_int32x8 cv::v_dotprod(const v_int16x16 & a,const v_int16x16 & b)
```

AST · строки 1789–1790

```
1790 Возвращает v_int32x8(_mm256_madd_epi16(a.val, b.val))
```

<a id="sym-705122"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1791 · function

```
v_int32x8 cv::v_dotprod(const v_int16x16 & a,const v_int16x16 & b,const v_int32x8 & c)
```

AST · строки 1791–1792

```
1792 Возвращает v_dotprod(a, b) + c
```

<a id="sym-705123"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1795 · function

```
v_int64x4 cv::v_dotprod(const v_int32x8 & a,const v_int32x8 & b)
```

AST · строки 1795–1800

```
1797 Объявляет — __m256i even = _mm256_mul_epi32(a.val, b.val);
1798 Объявляет — __m256i odd = _mm256_mul_epi32(_mm256_srli_epi64(a.val, 32), _mm256_srli_epi64(b.val, 32));
1799 Возвращает v_int64x4(_mm256_add_epi64(even, odd))
```

<a id="sym-705124"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1801 · function

```
v_int64x4 cv::v_dotprod(const v_int32x8 & a,const v_int32x8 & b,const v_int64x4 & c)
```

AST · строки 1801–1802

```
1802 Возвращает v_dotprod(a, b) + c
```

<a id="sym-705125"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1805 · function

```
v_uint32x8 cv::v_dotprod_expand(const v_uint8x32 & a,const v_uint8x32 & b)
```

AST · строки 1805–1817

```
1807 Объявляет — __m256i even_m = _mm256_set1_epi32(0xFF00FF00);
1808 Объявляет — __m256i even_a = _mm256_blendv_epi8(a.val, _mm256_setzero_si256(), even_m);
1809 Объявляет — __m256i odd_a = _mm256_srli_epi16(a.val, 8);
1811 Объявляет — __m256i even_b = _mm256_blendv_epi8(b.val, _mm256_setzero_si256(), even_m);
1812 Объявляет — __m256i odd_b = _mm256_srli_epi16(b.val, 8);
1814 Объявляет — __m256i prod0 = _mm256_madd_epi16(even_a, even_b);
1815 Объявляет — __m256i prod1 = _mm256_madd_epi16(odd_a, odd_b);
1816 Возвращает v_uint32x8(_mm256_add_epi32(prod0, prod1))
```

<a id="sym-705126"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1818 · function

```
v_uint32x8 cv::v_dotprod_expand(const v_uint8x32 & a,const v_uint8x32 & b,const v_uint32x8 & c)
```

AST · строки 1818–1819

```
1819 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705127"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1821 · function

```
v_int32x8 cv::v_dotprod_expand(const v_int8x32 & a,const v_int8x32 & b)
```

AST · строки 1821–1832

```
1823 Объявляет — __m256i even_a = _mm256_srai_epi16(_mm256_bslli_epi128(a.val, 1), 8);
1824 Объявляет — __m256i odd_a = _mm256_srai_epi16(a.val, 8);
1826 Объявляет — __m256i even_b = _mm256_srai_epi16(_mm256_bslli_epi128(b.val, 1), 8);
1827 Объявляет — __m256i odd_b = _mm256_srai_epi16(b.val, 8);
1829 Объявляет — __m256i prod0 = _mm256_madd_epi16(even_a, even_b);
1830 Объявляет — __m256i prod1 = _mm256_madd_epi16(odd_a, odd_b);
1831 Возвращает v_int32x8(_mm256_add_epi32(prod0, prod1))
```

<a id="sym-705128"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1833 · function

```
v_int32x8 cv::v_dotprod_expand(const v_int8x32 & a,const v_int8x32 & b,const v_int32x8 & c)
```

AST · строки 1833–1834

```
1834 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705129"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1837 · function

```
v_uint64x4 cv::v_dotprod_expand(const v_uint16x16 & a,const v_uint16x16 & b)
```

AST · строки 1837–1856

```
1839 Объявляет — __m256i mullo = _mm256_mullo_epi16(a.val, b.val);
1840 Объявляет — __m256i mulhi = _mm256_mulhi_epu16(a.val, b.val);
1841 Объявляет — __m256i mul0 = _mm256_unpacklo_epi16(mullo, mulhi);
1842 Объявляет — __m256i mul1 = _mm256_unpackhi_epi16(mullo, mulhi);
1844 Объявляет — __m256i p02 = _mm256_blend_epi32(mul0, _mm256_setzero_si256(), 0xAA);
1845 Объявляет — __m256i p13 = _mm256_srli_epi64(mul0, 32);
1846 Объявляет — __m256i p46 = _mm256_blend_epi32(mul1, _mm256_setzero_si256(), 0xAA);
1847 Объявляет — __m256i p57 = _mm256_srli_epi64(mul1, 32);
1849 Объявляет — __m256i p15_ = _mm256_add_epi64(p02, p13);
1850 Объявляет — __m256i p9d_ = _mm256_add_epi64(p46, p57);
1852 Возвращает v_uint64x4(_mm256_add_epi64( _mm256_unpacklo_epi64(p15_, p9d_), _mm256_unpackhi_epi64(p15_, p9d_) ))
```

<a id="sym-705130"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1857 · function

```
v_uint64x4 cv::v_dotprod_expand(const v_uint16x16 & a,const v_uint16x16 & b,const v_uint64x4 & c)
```

AST · строки 1857–1858

```
1858 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705131"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1860 · function

```
v_int64x4 cv::v_dotprod_expand(const v_int16x16 & a,const v_int16x16 & b)
```

AST · строки 1860–1872

```
1862 Объявляет — __m256i prod = _mm256_madd_epi16(a.val, b.val);
1863 Объявляет — __m256i sign = _mm256_srai_epi32(prod, 31);
1865 Объявляет — __m256i lo = _mm256_unpacklo_epi32(prod, sign);
1866 Объявляет — __m256i hi = _mm256_unpackhi_epi32(prod, sign);
1868 Возвращает v_int64x4(_mm256_add_epi64( _mm256_unpacklo_epi64(lo, hi), _mm256_unpackhi_epi64(lo, hi) ))
```

<a id="sym-705132"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1873 · function

```
v_int64x4 cv::v_dotprod_expand(const v_int16x16 & a,const v_int16x16 & b,const v_int64x4 & c)
```

AST · строки 1873–1874

```
1874 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705133"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1877 · function

```
v_float64x4 cv::v_dotprod_expand(const v_int32x8 & a,const v_int32x8 & b)
```

AST · строки 1877–1878

```
1878 Возвращает v_cvt_f64(v_dotprod(a, b))
```

<a id="sym-705134"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1879 · function

```
v_float64x4 cv::v_dotprod_expand(const v_int32x8 & a,const v_int32x8 & b,const v_float64x4 & c)
```

AST · строки 1879–1880

```
1880 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705135"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1885 · function

```
v_int32x8 cv::v_dotprod_fast(const v_int16x16 & a,const v_int16x16 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1885–1886

```
1886 Возвращает v_dotprod(a, b)
```

<a id="sym-705136"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1887 · function

```
v_int32x8 cv::v_dotprod_fast(const v_int16x16 & a,const v_int16x16 & b,const v_int32x8 & c)
```

Возвращает результат v_dotprod с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1887–1888

```
1888 Возвращает v_dotprod(a, b, c)
```

<a id="sym-705137"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1891 · function

```
v_int64x4 cv::v_dotprod_fast(const v_int32x8 & a,const v_int32x8 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1891–1892

```
1892 Возвращает v_dotprod(a, b)
```

<a id="sym-705138"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1893 · function

```
v_int64x4 cv::v_dotprod_fast(const v_int32x8 & a,const v_int32x8 & b,const v_int64x4 & c)
```

Возвращает результат v_dotprod с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1893–1894

```
1894 Возвращает v_dotprod(a, b, c)
```

<a id="sym-705139"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1897 · function

```
v_uint32x8 cv::v_dotprod_expand_fast(const v_uint8x32 & a,const v_uint8x32 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1897–1898

```
1898 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705140"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1899 · function

```
v_uint32x8 cv::v_dotprod_expand_fast(const v_uint8x32 & a,const v_uint8x32 & b,const v_uint32x8 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1899–1900

```
1900 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705141"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1902 · function

```
v_int32x8 cv::v_dotprod_expand_fast(const v_int8x32 & a,const v_int8x32 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1902–1903

```
1903 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705142"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1904 · function

```
v_int32x8 cv::v_dotprod_expand_fast(const v_int8x32 & a,const v_int8x32 & b,const v_int32x8 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1904–1905

```
1905 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705143"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1908 · function

```
v_uint64x4 cv::v_dotprod_expand_fast(const v_uint16x16 & a,const v_uint16x16 & b)
```

AST · строки 1908–1924

```
1910 Объявляет — __m256i mullo = _mm256_mullo_epi16(a.val, b.val);
1911 Объявляет — __m256i mulhi = _mm256_mulhi_epu16(a.val, b.val);
1912 Объявляет — __m256i mul0 = _mm256_unpacklo_epi16(mullo, mulhi);
1913 Объявляет — __m256i mul1 = _mm256_unpackhi_epi16(mullo, mulhi);
1915 Объявляет — __m256i p02 = _mm256_blend_epi32(mul0, _mm256_setzero_si256(), 0xAA);
1916 Объявляет — __m256i p13 = _mm256_srli_epi64(mul0, 32);
1917 Объявляет — __m256i p46 = _mm256_blend_epi32(mul1, _mm256_setzero_si256(), 0xAA);
1918 Объявляет — __m256i p57 = _mm256_srli_epi64(mul1, 32);
1920 Объявляет — __m256i p15_ = _mm256_add_epi64(p02, p13);
1921 Объявляет — __m256i p9d_ = _mm256_add_epi64(p46, p57);
1923 Возвращает v_uint64x4(_mm256_add_epi64(p15_, p9d_))
```

<a id="sym-705144"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1925 · function

```
v_uint64x4 cv::v_dotprod_expand_fast(const v_uint16x16 & a,const v_uint16x16 & b,const v_uint64x4 & c)
```

AST · строки 1925–1926

```
1926 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-705145"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1928 · function

```
v_int64x4 cv::v_dotprod_expand_fast(const v_int16x16 & a,const v_int16x16 & b)
```

AST · строки 1928–1935

```
1930 Объявляет — __m256i prod = _mm256_madd_epi16(a.val, b.val);
1931 Объявляет — __m256i sign = _mm256_srai_epi32(prod, 31);
1932 Объявляет — __m256i lo = _mm256_unpacklo_epi32(prod, sign);
1933 Объявляет — __m256i hi = _mm256_unpackhi_epi32(prod, sign);
1934 Возвращает v_int64x4(_mm256_add_epi64(lo, hi))
```

<a id="sym-705146"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1936 · function

```
v_int64x4 cv::v_dotprod_expand_fast(const v_int16x16 & a,const v_int16x16 & b,const v_int64x4 & c)
```

AST · строки 1936–1937

```
1937 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-705147"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1940 · function

```
v_float64x4 cv::v_dotprod_expand_fast(const v_int32x8 & a,const v_int32x8 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1940–1941

```
1941 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705148"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1942 · function

```
v_float64x4 cv::v_dotprod_expand_fast(const v_int32x8 & a,const v_int32x8 & b,const v_float64x4 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1942–1943

```
1943 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705149"></a>

## cv::v_matmul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1948 · function

```
v_float32x8 cv::v_matmul(const v_float32x8 & v,const v_float32x8 & m0,const v_float32x8 & m1,const v_float32x8 & m2,const v_float32x8 & m3)
```

AST · строки 1948–1957

```
1952 Объявляет — v_float32x8 v04 = OPENCV_HAL_AVX_SPLAT2_PS(v, 0);
1953 Объявляет — v_float32x8 v15 = OPENCV_HAL_AVX_SPLAT2_PS(v, 1);
1954 Объявляет — v_float32x8 v26 = OPENCV_HAL_AVX_SPLAT2_PS(v, 2);
1955 Объявляет — v_float32x8 v37 = OPENCV_HAL_AVX_SPLAT2_PS(v, 3);
1956 Возвращает v_fma(v04, m0, v_fma(v15, m1, v_fma(v26, m2, v37 * m3)))
```

<a id="sym-705150"></a>

## cv::v_matmuladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1959 · function

```
v_float32x8 cv::v_matmuladd(const v_float32x8 & v,const v_float32x8 & m0,const v_float32x8 & m1,const v_float32x8 & m2,const v_float32x8 & a)
```

AST · строки 1959–1967

```
1963 Объявляет — v_float32x8 v04 = OPENCV_HAL_AVX_SPLAT2_PS(v, 0);
1964 Объявляет — v_float32x8 v15 = OPENCV_HAL_AVX_SPLAT2_PS(v, 1);
1965 Объявляет — v_float32x8 v26 = OPENCV_HAL_AVX_SPLAT2_PS(v, 2);
1966 Возвращает v_fma(v04, m0, v_fma(v15, m1, v_fma(v26, m2, a)))
```

<a id="sym-705151"></a>

## cv::OPENCV_HAL_IMPL_AVX_TRANSPOSE4x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 1984 · function

```
cv::OPENCV_HAL_IMPL_AVX_TRANSPOSE4x4(v_uint32x8,epi32,OPENCV_HAL_NOP,OPENCV_HAL_NOP)
```

Границы Ctags · строки 1984–2027

```
2027 Возвращает v_int8x32(_v256_shuffle_odd_64(_mm256_packs_epi16(a.val, b.val)))
```

<a id="sym-705152"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2029 · function

```
v_uint8x32 cv::v_pack(const v_uint16x16 & a,const v_uint16x16 & b)
```

AST · строки 2029–2035

```
2031 Объявляет — __m256i t = _mm256_set1_epi16(255);
2032 Объявляет — __m256i a1 = _mm256_min_epu16(a.val, t);
2033 Объявляет — __m256i b1 = _mm256_min_epu16(b.val, t);
2034 Возвращает v_uint8x32(_v256_shuffle_odd_64(_mm256_packus_epi16(a1, b1)))
```

<a id="sym-705153"></a>

## cv::v_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2037 · function

```
v_uint8x32 cv::v_pack_u(const v_int16x16 & a,const v_int16x16 & b)
```

AST · строки 2037–2040

```
2039 Возвращает v_uint8x32(_v256_shuffle_odd_64(_mm256_packus_epi16(a.val, b.val)))
```

<a id="sym-705154"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2042 · function

```
void cv::v_pack_store(schar * ptr,const v_int16x16 & a)
```

AST · строки 2042–2043

```
2043 Вызывает v_store_low(ptr, v_pack(a, a))
```

<a id="sym-705155"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2045 · function

```
void cv::v_pack_store(uchar * ptr,const v_uint16x16 & a)
```

AST · строки 2045–2051

```
2047 Объявляет — const __m256i m = _mm256_set1_epi16(255);
2048 Объявляет — __m256i am = _mm256_min_epu16(a.val, m);
2049 Записывает в am значение _v256_shuffle_odd_64(_mm256_packus_epi16(am, am))
2050 Вызывает v_store_low(ptr, v_uint8x32(am))
```

<a id="sym-705156"></a>

## cv::v_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2053 · function

```
void cv::v_pack_u_store(uchar * ptr,const v_int16x16 & a)
```

AST · строки 2053–2054

```
2054 Вызывает v_store_low(ptr, v_pack_u(a, a))
```

<a id="sym-705157"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2057 · function

```
v_uint8x32 cv::v_rshr_pack(const v_uint16x16 & a,const v_uint16x16 & b)
```

AST · строки 2057–2063

```
2060 Объявляет — v_uint16x16 delta = v256_setall_u16((short)(1 << (n-1)));
2061 Возвращает v_pack_u(v_reinterpret_as_s16((a + delta) >> n), v_reinterpret_as_s16((b + delta) >> n))
```

<a id="sym-705158"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2066 · function

```
void cv::v_rshr_pack_store(uchar * ptr,const v_uint16x16 & a)
```

AST · строки 2066–2070

```
2068 Объявляет — v_uint16x16 delta = v256_setall_u16((short)(1 << (n-1)));
2069 Вызывает v_pack_u_store(ptr, v_reinterpret_as_s16((a + delta) >> n))
```

<a id="sym-705159"></a>

## cv::v_rshr_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2073 · function

```
v_uint8x32 cv::v_rshr_pack_u(const v_int16x16 & a,const v_int16x16 & b)
```

AST · строки 2073–2077

```
2075 Объявляет — v_int16x16 delta = v256_setall_s16((short)(1 << (n-1)));
2076 Возвращает v_pack_u((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705160"></a>

## cv::v_rshr_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2080 · function

```
void cv::v_rshr_pack_u_store(uchar * ptr,const v_int16x16 & a)
```

AST · строки 2080–2084

```
2082 Объявляет — v_int16x16 delta = v256_setall_s16((short)(1 << (n-1)));
2083 Вызывает v_pack_u_store(ptr, (a + delta) >> n)
```

<a id="sym-705161"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2087 · function

```
v_int8x32 cv::v_rshr_pack(const v_int16x16 & a,const v_int16x16 & b)
```

AST · строки 2087–2091

```
2089 Объявляет — v_int16x16 delta = v256_setall_s16((short)(1 << (n-1)));
2090 Возвращает v_pack((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705162"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2094 · function

```
void cv::v_rshr_pack_store(schar * ptr,const v_int16x16 & a)
```

AST · строки 2094–2098

```
2096 Объявляет — v_int16x16 delta = v256_setall_s16((short)(1 << (n-1)));
2097 Вызывает v_pack_store(ptr, (a + delta) >> n)
```

<a id="sym-705163"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2101 · function

```
v_int16x16 cv::v_pack(const v_int32x8 & a,const v_int32x8 & b)
```

AST · строки 2101–2102

```
2102 Возвращает v_int16x16(_v256_shuffle_odd_64(_mm256_packs_epi32(a.val, b.val)))
```

<a id="sym-705164"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2104 · function

```
v_uint16x16 cv::v_pack(const v_uint32x8 & a,const v_uint32x8 & b)
```

AST · строки 2104–2105

```
2105 Возвращает v_uint16x16(_v256_shuffle_odd_64(_v256_packs_epu32(a.val, b.val)))
```

<a id="sym-705165"></a>

## cv::v_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2107 · function

```
v_uint16x16 cv::v_pack_u(const v_int32x8 & a,const v_int32x8 & b)
```

AST · строки 2107–2108

```
2108 Возвращает v_uint16x16(_v256_shuffle_odd_64(_mm256_packus_epi32(a.val, b.val)))
```

<a id="sym-705166"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2110 · function

```
void cv::v_pack_store(short * ptr,const v_int32x8 & a)
```

AST · строки 2110–2111

```
2111 Вызывает v_store_low(ptr, v_pack(a, a))
```

<a id="sym-705167"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2113 · function

```
void cv::v_pack_store(ushort * ptr,const v_uint32x8 & a)
```

AST · строки 2113–2119

```
2115 Объявляет — const __m256i m = _mm256_set1_epi32(65535);
2116 Объявляет — __m256i am = _mm256_min_epu32(a.val, m);
2117 Записывает в am значение _v256_shuffle_odd_64(_mm256_packus_epi32(am, am))
2118 Вызывает v_store_low(ptr, v_uint16x16(am))
```

<a id="sym-705168"></a>

## cv::v_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2121 · function

```
void cv::v_pack_u_store(ushort * ptr,const v_int32x8 & a)
```

AST · строки 2121–2122

```
2122 Вызывает v_store_low(ptr, v_pack_u(a, a))
```

<a id="sym-705169"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2126 · function

```
v_uint16x16 cv::v_rshr_pack(const v_uint32x8 & a,const v_uint32x8 & b)
```

AST · строки 2126–2132

```
2129 Объявляет — v_uint32x8 delta = v256_setall_u32(1 << (n-1));
2130 Возвращает v_pack_u(v_reinterpret_as_s32((a + delta) >> n), v_reinterpret_as_s32((b + delta) >> n))
```

<a id="sym-705170"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2135 · function

```
void cv::v_rshr_pack_store(ushort * ptr,const v_uint32x8 & a)
```

AST · строки 2135–2139

```
2137 Объявляет — v_uint32x8 delta = v256_setall_u32(1 << (n-1));
2138 Вызывает v_pack_u_store(ptr, v_reinterpret_as_s32((a + delta) >> n))
```

<a id="sym-705171"></a>

## cv::v_rshr_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2142 · function

```
v_uint16x16 cv::v_rshr_pack_u(const v_int32x8 & a,const v_int32x8 & b)
```

AST · строки 2142–2146

```
2144 Объявляет — v_int32x8 delta = v256_setall_s32(1 << (n-1));
2145 Возвращает v_pack_u((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705172"></a>

## cv::v_rshr_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2149 · function

```
void cv::v_rshr_pack_u_store(ushort * ptr,const v_int32x8 & a)
```

AST · строки 2149–2153

```
2151 Объявляет — v_int32x8 delta = v256_setall_s32(1 << (n-1));
2152 Вызывает v_pack_u_store(ptr, (a + delta) >> n)
```

<a id="sym-705173"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2156 · function

```
v_int16x16 cv::v_rshr_pack(const v_int32x8 & a,const v_int32x8 & b)
```

AST · строки 2156–2160

```
2158 Объявляет — v_int32x8 delta = v256_setall_s32(1 << (n-1));
2159 Возвращает v_pack((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705174"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2163 · function

```
void cv::v_rshr_pack_store(short * ptr,const v_int32x8 & a)
```

AST · строки 2163–2167

```
2165 Объявляет — v_int32x8 delta = v256_setall_s32(1 << (n-1));
2166 Вызывает v_pack_store(ptr, (a + delta) >> n)
```

<a id="sym-705175"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2171 · function

```
v_uint32x8 cv::v_pack(const v_uint64x4 & a,const v_uint64x4 & b)
```

AST · строки 2171–2177

```
2173 Объявляет — __m256i a0 = _mm256_shuffle_epi32(a.val, _MM_SHUFFLE(0, 0, 2, 0));
2174 Объявляет — __m256i b0 = _mm256_shuffle_epi32(b.val, _MM_SHUFFLE(0, 0, 2, 0));
2175 Объявляет — __m256i ab = _mm256_unpacklo_epi64(a0, b0);
2176 Возвращает v_uint32x8(_v256_shuffle_odd_64(ab))
```

<a id="sym-705176"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2179 · function

```
v_int32x8 cv::v_pack(const v_int64x4 & a,const v_int64x4 & b)
```

AST · строки 2179–2180

```
2180 Возвращает v_reinterpret_as_s32(v_pack(v_reinterpret_as_u64(a), v_reinterpret_as_u64(b)))
```

<a id="sym-705177"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2182 · function

```
void cv::v_pack_store(unsigned * ptr,const v_uint64x4 & a)
```

AST · строки 2182–2186

```
2184 Объявляет — __m256i a0 = _mm256_shuffle_epi32(a.val, _MM_SHUFFLE(0, 0, 2, 0));
2185 Вызывает v_store_low(ptr, v_uint32x8(_v256_shuffle_odd_64(a0)))
```

<a id="sym-705178"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2188 · function

```
void cv::v_pack_store(int * ptr,const v_int64x4 & b)
```

AST · строки 2188–2189

```
2189 Вызывает v_pack_store((unsigned*)ptr, v_reinterpret_as_u64(b))
```

<a id="sym-705179"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2192 · function

```
v_uint32x8 cv::v_rshr_pack(const v_uint64x4 & a,const v_uint64x4 & b)
```

AST · строки 2192–2196

```
2194 Объявляет — v_uint64x4 delta = v256_setall_u64((uint64)1 << (n-1));
2195 Возвращает v_pack((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705180"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2199 · function

```
void cv::v_rshr_pack_store(unsigned * ptr,const v_uint64x4 & a)
```

AST · строки 2199–2203

```
2201 Объявляет — v_uint64x4 delta = v256_setall_u64((uint64)1 << (n-1));
2202 Вызывает v_pack_store(ptr, (a + delta) >> n)
```

<a id="sym-705181"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2206 · function

```
v_int32x8 cv::v_rshr_pack(const v_int64x4 & a,const v_int64x4 & b)
```

AST · строки 2206–2210

```
2208 Объявляет — v_int64x4 delta = v256_setall_s64((int64)1 << (n-1));
2209 Возвращает v_pack((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705182"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2213 · function

```
void cv::v_rshr_pack_store(int * ptr,const v_int64x4 & a)
```

AST · строки 2213–2217

```
2215 Объявляет — v_int64x4 delta = v256_setall_s64((int64)1 << (n-1));
2216 Вызывает v_pack_store(ptr, (a + delta) >> n)
```

<a id="sym-705183"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2220 · function

```
v_uint8x32 cv::v_pack_b(const v_uint16x16 & a,const v_uint16x16 & b)
```

AST · строки 2220–2224

```
2222 Объявляет — __m256i ab = _mm256_packs_epi16(a.val, b.val);
2223 Возвращает v_uint8x32(_v256_shuffle_odd_64(ab))
```

<a id="sym-705184"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2226 · function

```
v_uint8x32 cv::v_pack_b(const v_uint32x8 & a,const v_uint32x8 & b,const v_uint32x8 & c,const v_uint32x8 & d)
```

AST · строки 2226–2234

```
2229 Объявляет — __m256i ab = _mm256_packs_epi32(a.val, b.val);
2230 Объявляет — __m256i cd = _mm256_packs_epi32(c.val, d.val);
2232 Объявляет — __m256i abcd = _v256_shuffle_odd_64(_mm256_packs_epi16(ab, cd));
2233 Возвращает v_uint8x32(_mm256_shuffle_epi32(abcd, _MM_SHUFFLE(3, 1, 2, 0)))
```

<a id="sym-705185"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2236 · function

```
v_uint8x32 cv::v_pack_b(const v_uint64x4 & a,const v_uint64x4 & b,const v_uint64x4 & c,const v_uint64x4 & d,const v_uint64x4 & e,const v_uint64x4 & f,const v_uint64x4 & g,const v_uint64x4 & h)
```

AST · строки 2236–2251

```
2240 Объявляет — __m256i ab = _mm256_packs_epi32(a.val, b.val);
2241 Объявляет — __m256i cd = _mm256_packs_epi32(c.val, d.val);
2242 Объявляет — __m256i ef = _mm256_packs_epi32(e.val, f.val);
2243 Объявляет — __m256i gh = _mm256_packs_epi32(g.val, h.val);
2245 Объявляет — __m256i abcd = _mm256_packs_epi32(ab, cd);
2246 Объявляет — __m256i efgh = _mm256_packs_epi32(ef, gh);
2247 Объявляет — __m256i pkall = _v256_shuffle_odd_64(_mm256_packs_epi16(abcd, efgh));
2249 Объявляет — __m256i rev = _mm256_alignr_epi8(pkall, pkall, 8);
2250 Возвращает v_uint8x32(_mm256_unpacklo_epi16(pkall, rev))
```

<a id="sym-705186"></a>

## cv::OPENCV_HAL_IMPL_AVX_EXTRACT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2263 · function

```
v_uint8x32 cv::OPENCV_HAL_IMPL_AVX_EXTRACT(v_int8x32)
```

Границы Ctags · строки 2263–2277

```
2276 Возвращает (uchar)_v256_extract_epi8<i>(a.val)
```

<a id="sym-705187"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2280 · function

```
schar cv::v_extract_n(v_int8x32 a)
```

AST · строки 2280–2283

```
2282 Возвращает (schar)v_extract_n<i>(v_reinterpret_as_u8(a))
```

<a id="sym-705188"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2286 · function

```
ushort cv::v_extract_n(v_uint16x16 a)
```

AST · строки 2286–2289

```
2288 Возвращает (ushort)_v256_extract_epi16<i>(a.val)
```

<a id="sym-705189"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2292 · function

```
short cv::v_extract_n(v_int16x16 a)
```

AST · строки 2292–2295

```
2294 Возвращает (short)v_extract_n<i>(v_reinterpret_as_u16(a))
```

<a id="sym-705190"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2298 · function

```
uint cv::v_extract_n(v_uint32x8 a)
```

AST · строки 2298–2301

```
2300 Возвращает (uint)_v256_extract_epi32<i>(a.val)
```

<a id="sym-705191"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2304 · function

```
int cv::v_extract_n(v_int32x8 a)
```

AST · строки 2304–2307

```
2306 Возвращает (int)v_extract_n<i>(v_reinterpret_as_u32(a))
```

<a id="sym-705192"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2310 · function

```
uint64 cv::v_extract_n(v_uint64x4 a)
```

AST · строки 2310–2313

```
2312 Возвращает (uint64)_v256_extract_epi64<i>(a.val)
```

<a id="sym-705193"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2316 · function

```
int64 cv::v_extract_n(v_int64x4 v)
```

AST · строки 2316–2319

```
2318 Возвращает (int64)v_extract_n<i>(v_reinterpret_as_u64(v))
```

<a id="sym-705194"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2322 · function

```
float cv::v_extract_n(v_float32x8 v)
```

AST · строки 2322–2327

```
2324 Объявляет — union { uint iv; float fv; } d;
2325 Записывает в d.iv значение v_extract_n<i>(v_reinterpret_as_u32(v))
2326 Возвращает d.fv
```

<a id="sym-705195"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2330 · function

```
double cv::v_extract_n(v_float64x4 v)
```

AST · строки 2330–2335

```
2332 Объявляет — union { uint64 iv; double dv; } d;
2333 Записывает в d.iv значение v_extract_n<i>(v_reinterpret_as_u64(v))
2334 Возвращает d.dv
```

<a id="sym-705196"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2338 · function

```
v_uint32x8 cv::v_broadcast_element(v_uint32x8 a)
```

AST · строки 2338–2342

```
2340 Объявляет — static const __m256i perm = _mm256_set1_epi32((char)i);
2341 Возвращает v_uint32x8(_mm256_permutevar8x32_epi32(a.val, perm))
```

<a id="sym-705197"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2345 · function

```
v_int32x8 cv::v_broadcast_element(const v_int32x8 & a)
```

AST · строки 2345–2346

```
2346 Возвращает v_reinterpret_as_s32(v_broadcast_element<i>(v_reinterpret_as_u32(a)))
```

<a id="sym-705198"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2349 · function

```
v_float32x8 cv::v_broadcast_element(const v_float32x8 & a)
```

AST · строки 2349–2350

```
2350 Возвращает v_reinterpret_as_f32(v_broadcast_element<i>(v_reinterpret_as_u32(a)))
```

<a id="sym-705199"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2355 · function

```
void cv::v_load_deinterleave(const uchar * ptr,v_uint8x32 & a,v_uint8x32 & b)
```

AST · строки 2355–2370

```
2357 Объявляет — __m256i ab0 = _mm256_loadu_si256((const __m256i*)ptr);
2358 Объявляет — __m256i ab1 = _mm256_loadu_si256((const __m256i*)(ptr + 32));
2360 Объявляет — const __m256i sh = _mm256_setr_epi8(0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15);
2362 Объявляет — __m256i p0 = _mm256_shuffle_epi8(ab0, sh);
2363 Объявляет — __m256i p1 = _mm256_shuffle_epi8(ab1, sh);
2364 Объявляет — __m256i pl = _mm256_permute2x128_si256(p0, p1, 0 + 2*16);
2365 Объявляет — __m256i ph = _mm256_permute2x128_si256(p0, p1, 1 + 3*16);
2366 Объявляет — __m256i a0 = _mm256_unpacklo_epi64(pl, ph);
2367 Объявляет — __m256i b0 = _mm256_unpackhi_epi64(pl, ph);
2368 Записывает в a значение v_uint8x32(a0)
2369 Записывает в b значение v_uint8x32(b0)
```

<a id="sym-705200"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2372 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x16 & a,v_uint16x16 & b)
```

AST · строки 2372–2387

```
2374 Объявляет — __m256i ab0 = _mm256_loadu_si256((const __m256i*)ptr);
2375 Объявляет — __m256i ab1 = _mm256_loadu_si256((const __m256i*)(ptr + 16));
2377 Объявляет — const __m256i sh = _mm256_setr_epi8(0, 1, 4, 5, 8, 9, 12, 13, 2, 3, 6, 7, 10, 11, 14, 15, 0, 1, 4, 5, 8, 9, 12, 13, 2, 3, 6, 7, 10, 11, 14, 15);
2379 Объявляет — __m256i p0 = _mm256_shuffle_epi8(ab0, sh);
2380 Объявляет — __m256i p1 = _mm256_shuffle_epi8(ab1, sh);
2381 Объявляет — __m256i pl = _mm256_permute2x128_si256(p0, p1, 0 + 2*16);
2382 Объявляет — __m256i ph = _mm256_permute2x128_si256(p0, p1, 1 + 3*16);
2383 Объявляет — __m256i a0 = _mm256_unpacklo_epi64(pl, ph);
2384 Объявляет — __m256i b0 = _mm256_unpackhi_epi64(pl, ph);
2385 Записывает в a значение v_uint16x16(a0)
2386 Записывает в b значение v_uint16x16(b0)
```

<a id="sym-705201"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2389 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x8 & a,v_uint32x8 & b)
```

AST · строки 2389–2403

```
2391 Объявляет — __m256i ab0 = _mm256_loadu_si256((const __m256i*)ptr);
2392 Объявляет — __m256i ab1 = _mm256_loadu_si256((const __m256i*)(ptr + 8));
2394 Операция — enum { sh = 0+2*4+1*16+3*64 }
2395 Объявляет — __m256i p0 = _mm256_shuffle_epi32(ab0, sh);
2396 Объявляет — __m256i p1 = _mm256_shuffle_epi32(ab1, sh);
2397 Объявляет — __m256i pl = _mm256_permute2x128_si256(p0, p1, 0 + 2*16);
2398 Объявляет — __m256i ph = _mm256_permute2x128_si256(p0, p1, 1 + 3*16);
2399 Объявляет — __m256i a0 = _mm256_unpacklo_epi64(pl, ph);
2400 Объявляет — __m256i b0 = _mm256_unpackhi_epi64(pl, ph);
2401 Записывает в a значение v_uint32x8(a0)
2402 Записывает в b значение v_uint32x8(b0)
```

<a id="sym-705202"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2405 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x4 & a,v_uint64x4 & b)
```

AST · строки 2405–2416

```
2407 Объявляет — __m256i ab0 = _mm256_loadu_si256((const __m256i*)ptr);
2408 Объявляет — __m256i ab1 = _mm256_loadu_si256((const __m256i*)(ptr + 4));
2410 Объявляет — __m256i pl = _mm256_permute2x128_si256(ab0, ab1, 0 + 2*16);
2411 Объявляет — __m256i ph = _mm256_permute2x128_si256(ab0, ab1, 1 + 3*16);
2412 Объявляет — __m256i a0 = _mm256_unpacklo_epi64(pl, ph);
2413 Объявляет — __m256i b0 = _mm256_unpackhi_epi64(pl, ph);
2414 Записывает в a значение v_uint64x4(a0)
2415 Записывает в b значение v_uint64x4(b0)
```

<a id="sym-705203"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2418 · function

```
void cv::v_load_deinterleave(const uchar * ptr,v_uint8x32 & a,v_uint8x32 & b,v_uint8x32 & c)
```

AST · строки 2418–2450

```
2420 Объявляет — __m256i bgr0 = _mm256_loadu_si256((const __m256i*)ptr);
2421 Объявляет — __m256i bgr1 = _mm256_loadu_si256((const __m256i*)(ptr + 32));
2422 Объявляет — __m256i bgr2 = _mm256_loadu_si256((const __m256i*)(ptr + 64));
2424 Объявляет — __m256i s02_low = _mm256_permute2x128_si256(bgr0, bgr2, 0 + 2*16);
2425 Объявляет — __m256i s02_high = _mm256_permute2x128_si256(bgr0, bgr2, 1 + 3*16);
2427 Объявляет — const __m256i m0 = _mm256_setr_epi8(0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0);
2429 Объявляет — const __m256i m1 = _mm256_setr_epi8(0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1);
2432 Объявляет — __m256i b0 = _mm256_blendv_epi8(_mm256_blendv_epi8(s02_low, s02_high, m0), bgr1, m1);
2433 Объявляет — __m256i g0 = _mm256_blendv_epi8(_mm256_blendv_epi8(s02_high, s02_low, m1), bgr1, m0);
2434 Объявляет — __m256i r0 = _mm256_blendv_epi8(_mm256_blendv_epi8(bgr1, s02_low, m0), s02_high, m1);
2436 Объявляет — const __m256i sh_b = _mm256_setr_epi8(0, 3, 6, 9, 12, 15, 2, 5, 8, 11, 14, 1, 4, 7, 10, 13, 0, 3, 6, 9, 12, 15, 2, 5, 8, 11, 14, 1, 4, 7, 10, 13), sh_g = _mm256_setr_epi8(1, 4, 7, 10, 13, 0, 3, 6, 9, 12, 15, 2, 5, 8, 11, 14, 1, 4, 7, 10, 13, 0, 3, 6, 9, 12, 15, 2, 5, 8, 11, 14), sh_r = _mm256_setr_epi8(2, 5, 8, 11, 14, 1, 4, 7, 10, 13, 0, 3, 6, 9, 12, 15, 2, 5, 8, 11, 14, 1, 4, 7, 10, 13, 0, 3, 6, 9, 12, 15);
2443 Записывает в b0 значение _mm256_shuffle_epi8(b0, sh_b)
2444 Записывает в g0 значение _mm256_shuffle_epi8(g0, sh_g)
2445 Записывает в r0 значение _mm256_shuffle_epi8(r0, sh_r)
2447 Записывает в a значение v_uint8x32(b0)
2448 Записывает в b значение v_uint8x32(g0)
2449 Записывает в c значение v_uint8x32(r0)
```

<a id="sym-705204"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2452 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x16 & a,v_uint16x16 & b,v_uint16x16 & c)
```

AST · строки 2452–2481

```
2454 Объявляет — __m256i bgr0 = _mm256_loadu_si256((const __m256i*)ptr);
2455 Объявляет — __m256i bgr1 = _mm256_loadu_si256((const __m256i*)(ptr + 16));
2456 Объявляет — __m256i bgr2 = _mm256_loadu_si256((const __m256i*)(ptr + 32));
2458 Объявляет — __m256i s02_low = _mm256_permute2x128_si256(bgr0, bgr2, 0 + 2*16);
2459 Объявляет — __m256i s02_high = _mm256_permute2x128_si256(bgr0, bgr2, 1 + 3*16);
2461 Объявляет — const __m256i m0 = _mm256_setr_epi8(0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0);
2463 Объявляет — const __m256i m1 = _mm256_setr_epi8(0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0);
2465 Объявляет — __m256i b0 = _mm256_blendv_epi8(_mm256_blendv_epi8(s02_low, s02_high, m0), bgr1, m1);
2466 Объявляет — __m256i g0 = _mm256_blendv_epi8(_mm256_blendv_epi8(bgr1, s02_low, m0), s02_high, m1);
2467 Объявляет — __m256i r0 = _mm256_blendv_epi8(_mm256_blendv_epi8(s02_high, s02_low, m1), bgr1, m0);
2468 Объявляет — const __m256i sh_b = _mm256_setr_epi8(0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5, 10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5, 10, 11);
2470 Объявляет — const __m256i sh_g = _mm256_setr_epi8(2, 3, 8, 9, 14, 15, 4, 5, 10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5, 10, 11, 0, 1, 6, 7, 12, 13);
2472 Объявляет — const __m256i sh_r = _mm256_setr_epi8(4, 5, 10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5, 10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15);
2474 Записывает в b0 значение _mm256_shuffle_epi8(b0, sh_b)
2475 Записывает в g0 значение _mm256_shuffle_epi8(g0, sh_g)
2476 Записывает в r0 значение _mm256_shuffle_epi8(r0, sh_r)
2478 Записывает в a значение v_uint16x16(b0)
2479 Записывает в b значение v_uint16x16(g0)
2480 Записывает в c значение v_uint16x16(r0)
```

<a id="sym-705205"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2483 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x8 & a,v_uint32x8 & b,v_uint32x8 & c)
```

AST · строки 2483–2503

```
2485 Объявляет — __m256i bgr0 = _mm256_loadu_si256((const __m256i*)ptr);
2486 Объявляет — __m256i bgr1 = _mm256_loadu_si256((const __m256i*)(ptr + 8));
2487 Объявляет — __m256i bgr2 = _mm256_loadu_si256((const __m256i*)(ptr + 16));
2489 Объявляет — __m256i s02_low = _mm256_permute2x128_si256(bgr0, bgr2, 0 + 2*16);
2490 Объявляет — __m256i s02_high = _mm256_permute2x128_si256(bgr0, bgr2, 1 + 3*16);
2492 Объявляет — __m256i b0 = _mm256_blend_epi32(_mm256_blend_epi32(s02_low, s02_high, 0x24), bgr1, 0x92);
2493 Объявляет — __m256i g0 = _mm256_blend_epi32(_mm256_blend_epi32(s02_high, s02_low, 0x92), bgr1, 0x24);
2494 Объявляет — __m256i r0 = _mm256_blend_epi32(_mm256_blend_epi32(bgr1, s02_low, 0x24), s02_high, 0x92);
2496 Записывает в b0 значение _mm256_shuffle_epi32(b0, 0x6c)
2497 Записывает в g0 значение _mm256_shuffle_epi32(g0, 0xb1)
2498 Записывает в r0 значение _mm256_shuffle_epi32(r0, 0xc6)
2500 Записывает в a значение v_uint32x8(b0)
2501 Записывает в b значение v_uint32x8(g0)
2502 Записывает в c значение v_uint32x8(r0)
```

<a id="sym-705206"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2505 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x4 & a,v_uint64x4 & b,v_uint64x4 & c)
```

AST · строки 2505–2521

```
2507 Объявляет — __m256i bgr0 = _mm256_loadu_si256((const __m256i*)ptr);
2508 Объявляет — __m256i bgr1 = _mm256_loadu_si256((const __m256i*)(ptr + 4));
2509 Объявляет — __m256i bgr2 = _mm256_loadu_si256((const __m256i*)(ptr + 8));
2511 Объявляет — __m256i s01 = _mm256_blend_epi32(bgr0, bgr1, 0xf0);
2512 Объявляет — __m256i s12 = _mm256_blend_epi32(bgr1, bgr2, 0xf0);
2513 Объявляет — __m256i s20r = _mm256_permute4x64_epi64(_mm256_blend_epi32(bgr2, bgr0, 0xf0), 0x1b);
2514 Объявляет — __m256i b0 = _mm256_unpacklo_epi64(s01, s20r);
2515 Объявляет — __m256i g0 = _mm256_alignr_epi8(s12, s01, 8);
2516 Объявляет — __m256i r0 = _mm256_unpackhi_epi64(s20r, s12);
2518 Записывает в a значение v_uint64x4(b0)
2519 Записывает в b значение v_uint64x4(g0)
2520 Записывает в c значение v_uint64x4(r0)
```

<a id="sym-705207"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2523 · function

```
void cv::v_load_deinterleave(const uchar * ptr,v_uint8x32 & a,v_uint8x32 & b,v_uint8x32 & c,v_uint8x32 & d)
```

AST · строки 2523–2556

```
2525 Объявляет — __m256i bgr0 = _mm256_loadu_si256((const __m256i*)ptr);
2526 Объявляет — __m256i bgr1 = _mm256_loadu_si256((const __m256i*)(ptr + 32));
2527 Объявляет — __m256i bgr2 = _mm256_loadu_si256((const __m256i*)(ptr + 64));
2528 Объявляет — __m256i bgr3 = _mm256_loadu_si256((const __m256i*)(ptr + 96));
2529 Объявляет — const __m256i sh = _mm256_setr_epi8(0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15, 0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15);
2532 Объявляет — __m256i p0 = _mm256_shuffle_epi8(bgr0, sh);
2533 Объявляет — __m256i p1 = _mm256_shuffle_epi8(bgr1, sh);
2534 Объявляет — __m256i p2 = _mm256_shuffle_epi8(bgr2, sh);
2535 Объявляет — __m256i p3 = _mm256_shuffle_epi8(bgr3, sh);
2537 Объявляет — __m256i p01l = _mm256_unpacklo_epi32(p0, p1);
2538 Объявляет — __m256i p01h = _mm256_unpackhi_epi32(p0, p1);
2539 Объявляет — __m256i p23l = _mm256_unpacklo_epi32(p2, p3);
2540 Объявляет — __m256i p23h = _mm256_unpackhi_epi32(p2, p3);
2542 Объявляет — __m256i pll = _mm256_permute2x128_si256(p01l, p23l, 0 + 2*16);
2543 Объявляет — __m256i plh = _mm256_permute2x128_si256(p01l, p23l, 1 + 3*16);
2544 Объявляет — __m256i phl = _mm256_permute2x128_si256(p01h, p23h, 0 + 2*16);
2545 Объявляет — __m256i phh = _mm256_permute2x128_si256(p01h, p23h, 1 + 3*16);
2547 Объявляет — __m256i b0 = _mm256_unpacklo_epi32(pll, plh);
2548 Объявляет — __m256i g0 = _mm256_unpackhi_epi32(pll, plh);
2549 Объявляет — __m256i r0 = _mm256_unpacklo_epi32(phl, phh);
2550 Объявляет — __m256i a0 = _mm256_unpackhi_epi32(phl, phh);
2552 Записывает в a значение v_uint8x32(b0)
2553 Записывает в b значение v_uint8x32(g0)
2554 Записывает в c значение v_uint8x32(r0)
2555 Записывает в d значение v_uint8x32(a0)
```

<a id="sym-705208"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2558 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x16 & a,v_uint16x16 & b,v_uint16x16 & c,v_uint16x16 & d)
```

AST · строки 2558–2590

```
2560 Объявляет — __m256i bgr0 = _mm256_loadu_si256((const __m256i*)ptr);
2561 Объявляет — __m256i bgr1 = _mm256_loadu_si256((const __m256i*)(ptr + 16));
2562 Объявляет — __m256i bgr2 = _mm256_loadu_si256((const __m256i*)(ptr + 32));
2563 Объявляет — __m256i bgr3 = _mm256_loadu_si256((const __m256i*)(ptr + 48));
2564 Объявляет — const __m256i sh = _mm256_setr_epi8(0, 1, 8, 9, 2, 3, 10, 11, 4, 5, 12, 13, 6, 7, 14, 15, 0, 1, 8, 9, 2, 3, 10, 11, 4, 5, 12, 13, 6, 7, 14, 15);
2566 Объявляет — __m256i p0 = _mm256_shuffle_epi8(bgr0, sh);
2567 Объявляет — __m256i p1 = _mm256_shuffle_epi8(bgr1, sh);
2568 Объявляет — __m256i p2 = _mm256_shuffle_epi8(bgr2, sh);
2569 Объявляет — __m256i p3 = _mm256_shuffle_epi8(bgr3, sh);
2571 Объявляет — __m256i p01l = _mm256_unpacklo_epi32(p0, p1);
2572 Объявляет — __m256i p01h = _mm256_unpackhi_epi32(p0, p1);
2573 Объявляет — __m256i p23l = _mm256_unpacklo_epi32(p2, p3);
2574 Объявляет — __m256i p23h = _mm256_unpackhi_epi32(p2, p3);
2576 Объявляет — __m256i pll = _mm256_permute2x128_si256(p01l, p23l, 0 + 2*16);
2577 Объявляет — __m256i plh = _mm256_permute2x128_si256(p01l, p23l, 1 + 3*16);
2578 Объявляет — __m256i phl = _mm256_permute2x128_si256(p01h, p23h, 0 + 2*16);
2579 Объявляет — __m256i phh = _mm256_permute2x128_si256(p01h, p23h, 1 + 3*16);
2581 Объявляет — __m256i b0 = _mm256_unpacklo_epi32(pll, plh);
2582 Объявляет — __m256i g0 = _mm256_unpackhi_epi32(pll, plh);
2583 Объявляет — __m256i r0 = _mm256_unpacklo_epi32(phl, phh);
2584 Объявляет — __m256i a0 = _mm256_unpackhi_epi32(phl, phh);
2586 Записывает в a значение v_uint16x16(b0)
2587 Записывает в b значение v_uint16x16(g0)
2588 Записывает в c значение v_uint16x16(r0)
2589 Записывает в d значение v_uint16x16(a0)
```

<a id="sym-705209"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2592 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x8 & a,v_uint32x8 & b,v_uint32x8 & c,v_uint32x8 & d)
```

AST · строки 2592–2618

```
2594 Объявляет — __m256i p0 = _mm256_loadu_si256((const __m256i*)ptr);
2595 Объявляет — __m256i p1 = _mm256_loadu_si256((const __m256i*)(ptr + 8));
2596 Объявляет — __m256i p2 = _mm256_loadu_si256((const __m256i*)(ptr + 16));
2597 Объявляет — __m256i p3 = _mm256_loadu_si256((const __m256i*)(ptr + 24));
2599 Объявляет — __m256i p01l = _mm256_unpacklo_epi32(p0, p1);
2600 Объявляет — __m256i p01h = _mm256_unpackhi_epi32(p0, p1);
2601 Объявляет — __m256i p23l = _mm256_unpacklo_epi32(p2, p3);
2602 Объявляет — __m256i p23h = _mm256_unpackhi_epi32(p2, p3);
2604 Объявляет — __m256i pll = _mm256_permute2x128_si256(p01l, p23l, 0 + 2*16);
2605 Объявляет — __m256i plh = _mm256_permute2x128_si256(p01l, p23l, 1 + 3*16);
2606 Объявляет — __m256i phl = _mm256_permute2x128_si256(p01h, p23h, 0 + 2*16);
2607 Объявляет — __m256i phh = _mm256_permute2x128_si256(p01h, p23h, 1 + 3*16);
2609 Объявляет — __m256i b0 = _mm256_unpacklo_epi32(pll, plh);
2610 Объявляет — __m256i g0 = _mm256_unpackhi_epi32(pll, plh);
2611 Объявляет — __m256i r0 = _mm256_unpacklo_epi32(phl, phh);
2612 Объявляет — __m256i a0 = _mm256_unpackhi_epi32(phl, phh);
2614 Записывает в a значение v_uint32x8(b0)
2615 Записывает в b значение v_uint32x8(g0)
2616 Записывает в c значение v_uint32x8(r0)
2617 Записывает в d значение v_uint32x8(a0)
```

<a id="sym-705210"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2620 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x4 & a,v_uint64x4 & b,v_uint64x4 & c,v_uint64x4 & d)
```

AST · строки 2620–2641

```
2622 Объявляет — __m256i bgra0 = _mm256_loadu_si256((const __m256i*)ptr);
2623 Объявляет — __m256i bgra1 = _mm256_loadu_si256((const __m256i*)(ptr + 4));
2624 Объявляет — __m256i bgra2 = _mm256_loadu_si256((const __m256i*)(ptr + 8));
2625 Объявляет — __m256i bgra3 = _mm256_loadu_si256((const __m256i*)(ptr + 12));
2627 Объявляет — __m256i l02 = _mm256_permute2x128_si256(bgra0, bgra2, 0 + 2*16);
2628 Объявляет — __m256i h02 = _mm256_permute2x128_si256(bgra0, bgra2, 1 + 3*16);
2629 Объявляет — __m256i l13 = _mm256_permute2x128_si256(bgra1, bgra3, 0 + 2*16);
2630 Объявляет — __m256i h13 = _mm256_permute2x128_si256(bgra1, bgra3, 1 + 3*16);
2632 Объявляет — __m256i b0 = _mm256_unpacklo_epi64(l02, l13);
2633 Объявляет — __m256i g0 = _mm256_unpackhi_epi64(l02, l13);
2634 Объявляет — __m256i r0 = _mm256_unpacklo_epi64(h02, h13);
2635 Объявляет — __m256i a0 = _mm256_unpackhi_epi64(h02, h13);
2637 Записывает в a значение v_uint64x4(b0)
2638 Записывает в b значение v_uint64x4(g0)
2639 Записывает в c значение v_uint64x4(r0)
2640 Записывает в d значение v_uint64x4(a0)
```

<a id="sym-705211"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2645 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x32 & x,const v_uint8x32 & y,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2645–2669

```
2648 Объявляет — __m256i xy_l = _mm256_unpacklo_epi8(x.val, y.val);
2649 Объявляет — __m256i xy_h = _mm256_unpackhi_epi8(x.val, y.val);
2651 Объявляет — __m256i xy0 = _mm256_permute2x128_si256(xy_l, xy_h, 0 + 2*16);
2652 Объявляет — __m256i xy1 = _mm256_permute2x128_si256(xy_l, xy_h, 1 + 3*16);
2654 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2656   Вызывает _mm256_stream_si256((__m256i*)ptr, xy0)
2657   Вызывает _mm256_stream_si256((__m256i*)(ptr + 32), xy1)
2659 Иначе
2659   Если ( mode == hal::STORE_ALIGNED )
2661     Вызывает _mm256_store_si256((__m256i*)ptr, xy0)
2662     Вызывает _mm256_store_si256((__m256i*)(ptr + 32), xy1)
2664   Иначе
2666     Вызывает _mm256_storeu_si256((__m256i*)ptr, xy0)
2667     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 32), xy1)
```

<a id="sym-705212"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2671 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x16 & x,const v_uint16x16 & y,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2671–2695

```
2674 Объявляет — __m256i xy_l = _mm256_unpacklo_epi16(x.val, y.val);
2675 Объявляет — __m256i xy_h = _mm256_unpackhi_epi16(x.val, y.val);
2677 Объявляет — __m256i xy0 = _mm256_permute2x128_si256(xy_l, xy_h, 0 + 2*16);
2678 Объявляет — __m256i xy1 = _mm256_permute2x128_si256(xy_l, xy_h, 1 + 3*16);
2680 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2682   Вызывает _mm256_stream_si256((__m256i*)ptr, xy0)
2683   Вызывает _mm256_stream_si256((__m256i*)(ptr + 16), xy1)
2685 Иначе
2685   Если ( mode == hal::STORE_ALIGNED )
2687     Вызывает _mm256_store_si256((__m256i*)ptr, xy0)
2688     Вызывает _mm256_store_si256((__m256i*)(ptr + 16), xy1)
2690   Иначе
2692     Вызывает _mm256_storeu_si256((__m256i*)ptr, xy0)
2693     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 16), xy1)
```

<a id="sym-705213"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2697 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x8 & x,const v_uint32x8 & y,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2697–2721

```
2700 Объявляет — __m256i xy_l = _mm256_unpacklo_epi32(x.val, y.val);
2701 Объявляет — __m256i xy_h = _mm256_unpackhi_epi32(x.val, y.val);
2703 Объявляет — __m256i xy0 = _mm256_permute2x128_si256(xy_l, xy_h, 0 + 2*16);
2704 Объявляет — __m256i xy1 = _mm256_permute2x128_si256(xy_l, xy_h, 1 + 3*16);
2706 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2708   Вызывает _mm256_stream_si256((__m256i*)ptr, xy0)
2709   Вызывает _mm256_stream_si256((__m256i*)(ptr + 8), xy1)
2711 Иначе
2711   Если ( mode == hal::STORE_ALIGNED )
2713     Вызывает _mm256_store_si256((__m256i*)ptr, xy0)
2714     Вызывает _mm256_store_si256((__m256i*)(ptr + 8), xy1)
2716   Иначе
2718     Вызывает _mm256_storeu_si256((__m256i*)ptr, xy0)
2719     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 8), xy1)
```

<a id="sym-705214"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2723 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x4 & x,const v_uint64x4 & y,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2723–2747

```
2726 Объявляет — __m256i xy_l = _mm256_unpacklo_epi64(x.val, y.val);
2727 Объявляет — __m256i xy_h = _mm256_unpackhi_epi64(x.val, y.val);
2729 Объявляет — __m256i xy0 = _mm256_permute2x128_si256(xy_l, xy_h, 0 + 2*16);
2730 Объявляет — __m256i xy1 = _mm256_permute2x128_si256(xy_l, xy_h, 1 + 3*16);
2732 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2734   Вызывает _mm256_stream_si256((__m256i*)ptr, xy0)
2735   Вызывает _mm256_stream_si256((__m256i*)(ptr + 4), xy1)
2737 Иначе
2737   Если ( mode == hal::STORE_ALIGNED )
2739     Вызывает _mm256_store_si256((__m256i*)ptr, xy0)
2740     Вызывает _mm256_store_si256((__m256i*)(ptr + 4), xy1)
2742   Иначе
2744     Вызывает _mm256_storeu_si256((__m256i*)ptr, xy0)
2745     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 4), xy1)
```

<a id="sym-705215"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2749 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x32 & a,const v_uint8x32 & b,const v_uint8x32 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2749–2797

```
2752 Объявляет — const __m256i sh_b = _mm256_setr_epi8( 0, 11, 6, 1, 12, 7, 2, 13, 8, 3, 14, 9, 4, 15, 10, 5, 0, 11, 6, 1, 12, 7, 2, 13, 8, 3, 14, 9, 4, 15, 10, 5);
2755 Объявляет — const __m256i sh_g = _mm256_setr_epi8( 5, 0, 11, 6, 1, 12, 7, 2, 13, 8, 3, 14, 9, 4, 15, 10, 5, 0, 11, 6, 1, 12, 7, 2, 13, 8, 3, 14, 9, 4, 15, 10);
2758 Объявляет — const __m256i sh_r = _mm256_setr_epi8( 10, 5, 0, 11, 6, 1, 12, 7, 2, 13, 8, 3, 14, 9, 4, 15, 10, 5, 0, 11, 6, 1, 12, 7, 2, 13, 8, 3, 14, 9, 4, 15);
2762 Объявляет — __m256i b0 = _mm256_shuffle_epi8(a.val, sh_b);
2763 Объявляет — __m256i g0 = _mm256_shuffle_epi8(b.val, sh_g);
2764 Объявляет — __m256i r0 = _mm256_shuffle_epi8(c.val, sh_r);
2766 Объявляет — const __m256i m0 = _mm256_setr_epi8(0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0);
2768 Объявляет — const __m256i m1 = _mm256_setr_epi8(0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0);
2771 Объявляет — __m256i p0 = _mm256_blendv_epi8(_mm256_blendv_epi8(b0, g0, m0), r0, m1);
2772 Объявляет — __m256i p1 = _mm256_blendv_epi8(_mm256_blendv_epi8(g0, r0, m0), b0, m1);
2773 Объявляет — __m256i p2 = _mm256_blendv_epi8(_mm256_blendv_epi8(r0, b0, m0), g0, m1);
2775 Объявляет — __m256i bgr0 = _mm256_permute2x128_si256(p0, p1, 0 + 2*16);
2776 Объявляет — __m256i bgr1 = _mm256_permute2x128_si256(p2, p0, 0 + 3*16);
2777 Объявляет — __m256i bgr2 = _mm256_permute2x128_si256(p1, p2, 1 + 3*16);
2779 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2781   Вызывает _mm256_stream_si256((__m256i*)ptr, bgr0)
2782   Вызывает _mm256_stream_si256((__m256i*)(ptr + 32), bgr1)
2783   Вызывает _mm256_stream_si256((__m256i*)(ptr + 64), bgr2)
2785 Иначе
2785   Если ( mode == hal::STORE_ALIGNED )
2787     Вызывает _mm256_store_si256((__m256i*)ptr, bgr0)
2788     Вызывает _mm256_store_si256((__m256i*)(ptr + 32), bgr1)
2789     Вызывает _mm256_store_si256((__m256i*)(ptr + 64), bgr2)
2791   Иначе
2793     Вызывает _mm256_storeu_si256((__m256i*)ptr, bgr0)
2794     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 32), bgr1)
2795     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 64), bgr2)
```

<a id="sym-705216"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2799 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x16 & a,const v_uint16x16 & b,const v_uint16x16 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2799–2847

```
2802 Объявляет — const __m256i sh_b = _mm256_setr_epi8( 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5, 10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5, 10, 11);
2805 Объявляет — const __m256i sh_g = _mm256_setr_epi8( 10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5, 10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5);
2808 Объявляет — const __m256i sh_r = _mm256_setr_epi8( 4, 5, 10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5, 10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15);
2812 Объявляет — __m256i b0 = _mm256_shuffle_epi8(a.val, sh_b);
2813 Объявляет — __m256i g0 = _mm256_shuffle_epi8(b.val, sh_g);
2814 Объявляет — __m256i r0 = _mm256_shuffle_epi8(c.val, sh_r);
2816 Объявляет — const __m256i m0 = _mm256_setr_epi8(0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0);
2818 Объявляет — const __m256i m1 = _mm256_setr_epi8(0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0);
2821 Объявляет — __m256i p0 = _mm256_blendv_epi8(_mm256_blendv_epi8(b0, g0, m0), r0, m1);
2822 Объявляет — __m256i p1 = _mm256_blendv_epi8(_mm256_blendv_epi8(g0, r0, m0), b0, m1);
2823 Объявляет — __m256i p2 = _mm256_blendv_epi8(_mm256_blendv_epi8(r0, b0, m0), g0, m1);
2825 Объявляет — __m256i bgr0 = _mm256_permute2x128_si256(p0, p2, 0 + 2*16);
2827 Объявляет — __m256i bgr2 = _mm256_permute2x128_si256(p0, p2, 1 + 3*16);
2829 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2831   Вызывает _mm256_stream_si256((__m256i*)ptr, bgr0)
2832   Вызывает _mm256_stream_si256((__m256i*)(ptr + 16), p1)
2833   Вызывает _mm256_stream_si256((__m256i*)(ptr + 32), bgr2)
2835 Иначе
2835   Если ( mode == hal::STORE_ALIGNED )
2837     Вызывает _mm256_store_si256((__m256i*)ptr, bgr0)
2838     Вызывает _mm256_store_si256((__m256i*)(ptr + 16), p1)
2839     Вызывает _mm256_store_si256((__m256i*)(ptr + 32), bgr2)
2841   Иначе
2843     Вызывает _mm256_storeu_si256((__m256i*)ptr, bgr0)
2844     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 16), p1)
2845     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 32), bgr2)
```

<a id="sym-705217"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2849 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x8 & a,const v_uint32x8 & b,const v_uint32x8 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2849–2882

```
2852 Объявляет — __m256i b0 = _mm256_shuffle_epi32(a.val, 0x6c);
2853 Объявляет — __m256i g0 = _mm256_shuffle_epi32(b.val, 0xb1);
2854 Объявляет — __m256i r0 = _mm256_shuffle_epi32(c.val, 0xc6);
2856 Объявляет — __m256i p0 = _mm256_blend_epi32(_mm256_blend_epi32(b0, g0, 0x92), r0, 0x24);
2857 Объявляет — __m256i p1 = _mm256_blend_epi32(_mm256_blend_epi32(g0, r0, 0x92), b0, 0x24);
2858 Объявляет — __m256i p2 = _mm256_blend_epi32(_mm256_blend_epi32(r0, b0, 0x92), g0, 0x24);
2860 Объявляет — __m256i bgr0 = _mm256_permute2x128_si256(p0, p1, 0 + 2*16);
2862 Объявляет — __m256i bgr2 = _mm256_permute2x128_si256(p0, p1, 1 + 3*16);
2864 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2866   Вызывает _mm256_stream_si256((__m256i*)ptr, bgr0)
2867   Вызывает _mm256_stream_si256((__m256i*)(ptr + 8), p2)
2868   Вызывает _mm256_stream_si256((__m256i*)(ptr + 16), bgr2)
2870 Иначе
2870   Если ( mode == hal::STORE_ALIGNED )
2872     Вызывает _mm256_store_si256((__m256i*)ptr, bgr0)
2873     Вызывает _mm256_store_si256((__m256i*)(ptr + 8), p2)
2874     Вызывает _mm256_store_si256((__m256i*)(ptr + 16), bgr2)
2876   Иначе
2878     Вызывает _mm256_storeu_si256((__m256i*)ptr, bgr0)
2879     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 8), p2)
2880     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 16), bgr2)
```

<a id="sym-705218"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2884 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x4 & a,const v_uint64x4 & b,const v_uint64x4 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2884–2913

```
2887 Объявляет — __m256i s01 = _mm256_unpacklo_epi64(a.val, b.val);
2888 Объявляет — __m256i s12 = _mm256_unpackhi_epi64(b.val, c.val);
2889 Объявляет — __m256i s20 = _mm256_blend_epi32(c.val, a.val, 0xcc);
2891 Объявляет — __m256i bgr0 = _mm256_permute2x128_si256(s01, s20, 0 + 2*16);
2892 Объявляет — __m256i bgr1 = _mm256_blend_epi32(s01, s12, 0x0f);
2893 Объявляет — __m256i bgr2 = _mm256_permute2x128_si256(s20, s12, 1 + 3*16);
2895 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2897   Вызывает _mm256_stream_si256((__m256i*)ptr, bgr0)
2898   Вызывает _mm256_stream_si256((__m256i*)(ptr + 4), bgr1)
2899   Вызывает _mm256_stream_si256((__m256i*)(ptr + 8), bgr2)
2901 Иначе
2901   Если ( mode == hal::STORE_ALIGNED )
2903     Вызывает _mm256_store_si256((__m256i*)ptr, bgr0)
2904     Вызывает _mm256_store_si256((__m256i*)(ptr + 4), bgr1)
2905     Вызывает _mm256_store_si256((__m256i*)(ptr + 8), bgr2)
2907   Иначе
2909     Вызывает _mm256_storeu_si256((__m256i*)ptr, bgr0)
2910     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 4), bgr1)
2911     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 8), bgr2)
```

<a id="sym-705219"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2915 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x32 & a,const v_uint8x32 & b,const v_uint8x32 & c,const v_uint8x32 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2915–2955

```
2919 Объявляет — __m256i bg0 = _mm256_unpacklo_epi8(a.val, b.val);
2920 Объявляет — __m256i bg1 = _mm256_unpackhi_epi8(a.val, b.val);
2921 Объявляет — __m256i ra0 = _mm256_unpacklo_epi8(c.val, d.val);
2922 Объявляет — __m256i ra1 = _mm256_unpackhi_epi8(c.val, d.val);
2924 Объявляет — __m256i bgra0_ = _mm256_unpacklo_epi16(bg0, ra0);
2925 Объявляет — __m256i bgra1_ = _mm256_unpackhi_epi16(bg0, ra0);
2926 Объявляет — __m256i bgra2_ = _mm256_unpacklo_epi16(bg1, ra1);
2927 Объявляет — __m256i bgra3_ = _mm256_unpackhi_epi16(bg1, ra1);
2929 Объявляет — __m256i bgra0 = _mm256_permute2x128_si256(bgra0_, bgra1_, 0 + 2*16);
2930 Объявляет — __m256i bgra2 = _mm256_permute2x128_si256(bgra0_, bgra1_, 1 + 3*16);
2931 Объявляет — __m256i bgra1 = _mm256_permute2x128_si256(bgra2_, bgra3_, 0 + 2*16);
2932 Объявляет — __m256i bgra3 = _mm256_permute2x128_si256(bgra2_, bgra3_, 1 + 3*16);
2934 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2936   Вызывает _mm256_stream_si256((__m256i*)ptr, bgra0)
2937   Вызывает _mm256_stream_si256((__m256i*)(ptr + 32), bgra1)
2938   Вызывает _mm256_stream_si256((__m256i*)(ptr + 64), bgra2)
2939   Вызывает _mm256_stream_si256((__m256i*)(ptr + 96), bgra3)
2941 Иначе
2941   Если ( mode == hal::STORE_ALIGNED )
2943     Вызывает _mm256_store_si256((__m256i*)ptr, bgra0)
2944     Вызывает _mm256_store_si256((__m256i*)(ptr + 32), bgra1)
2945     Вызывает _mm256_store_si256((__m256i*)(ptr + 64), bgra2)
2946     Вызывает _mm256_store_si256((__m256i*)(ptr + 96), bgra3)
2948   Иначе
2950     Вызывает _mm256_storeu_si256((__m256i*)ptr, bgra0)
2951     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 32), bgra1)
2952     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 64), bgra2)
2953     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 96), bgra3)
```

<a id="sym-705220"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2957 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x16 & a,const v_uint16x16 & b,const v_uint16x16 & c,const v_uint16x16 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2957–2997

```
2961 Объявляет — __m256i bg0 = _mm256_unpacklo_epi16(a.val, b.val);
2962 Объявляет — __m256i bg1 = _mm256_unpackhi_epi16(a.val, b.val);
2963 Объявляет — __m256i ra0 = _mm256_unpacklo_epi16(c.val, d.val);
2964 Объявляет — __m256i ra1 = _mm256_unpackhi_epi16(c.val, d.val);
2966 Объявляет — __m256i bgra0_ = _mm256_unpacklo_epi32(bg0, ra0);
2967 Объявляет — __m256i bgra1_ = _mm256_unpackhi_epi32(bg0, ra0);
2968 Объявляет — __m256i bgra2_ = _mm256_unpacklo_epi32(bg1, ra1);
2969 Объявляет — __m256i bgra3_ = _mm256_unpackhi_epi32(bg1, ra1);
2971 Объявляет — __m256i bgra0 = _mm256_permute2x128_si256(bgra0_, bgra1_, 0 + 2*16);
2972 Объявляет — __m256i bgra2 = _mm256_permute2x128_si256(bgra0_, bgra1_, 1 + 3*16);
2973 Объявляет — __m256i bgra1 = _mm256_permute2x128_si256(bgra2_, bgra3_, 0 + 2*16);
2974 Объявляет — __m256i bgra3 = _mm256_permute2x128_si256(bgra2_, bgra3_, 1 + 3*16);
2976 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2978   Вызывает _mm256_stream_si256((__m256i*)ptr, bgra0)
2979   Вызывает _mm256_stream_si256((__m256i*)(ptr + 16), bgra1)
2980   Вызывает _mm256_stream_si256((__m256i*)(ptr + 32), bgra2)
2981   Вызывает _mm256_stream_si256((__m256i*)(ptr + 48), bgra3)
2983 Иначе
2983   Если ( mode == hal::STORE_ALIGNED )
2985     Вызывает _mm256_store_si256((__m256i*)ptr, bgra0)
2986     Вызывает _mm256_store_si256((__m256i*)(ptr + 16), bgra1)
2987     Вызывает _mm256_store_si256((__m256i*)(ptr + 32), bgra2)
2988     Вызывает _mm256_store_si256((__m256i*)(ptr + 48), bgra3)
2990   Иначе
2992     Вызывает _mm256_storeu_si256((__m256i*)ptr, bgra0)
2993     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 16), bgra1)
2994     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 32), bgra2)
2995     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 48), bgra3)
```

<a id="sym-705221"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 2999 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x8 & a,const v_uint32x8 & b,const v_uint32x8 & c,const v_uint32x8 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2999–3039

```
3003 Объявляет — __m256i bg0 = _mm256_unpacklo_epi32(a.val, b.val);
3004 Объявляет — __m256i bg1 = _mm256_unpackhi_epi32(a.val, b.val);
3005 Объявляет — __m256i ra0 = _mm256_unpacklo_epi32(c.val, d.val);
3006 Объявляет — __m256i ra1 = _mm256_unpackhi_epi32(c.val, d.val);
3008 Объявляет — __m256i bgra0_ = _mm256_unpacklo_epi64(bg0, ra0);
3009 Объявляет — __m256i bgra1_ = _mm256_unpackhi_epi64(bg0, ra0);
3010 Объявляет — __m256i bgra2_ = _mm256_unpacklo_epi64(bg1, ra1);
3011 Объявляет — __m256i bgra3_ = _mm256_unpackhi_epi64(bg1, ra1);
3013 Объявляет — __m256i bgra0 = _mm256_permute2x128_si256(bgra0_, bgra1_, 0 + 2*16);
3014 Объявляет — __m256i bgra2 = _mm256_permute2x128_si256(bgra0_, bgra1_, 1 + 3*16);
3015 Объявляет — __m256i bgra1 = _mm256_permute2x128_si256(bgra2_, bgra3_, 0 + 2*16);
3016 Объявляет — __m256i bgra3 = _mm256_permute2x128_si256(bgra2_, bgra3_, 1 + 3*16);
3018 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
3020   Вызывает _mm256_stream_si256((__m256i*)ptr, bgra0)
3021   Вызывает _mm256_stream_si256((__m256i*)(ptr + 8), bgra1)
3022   Вызывает _mm256_stream_si256((__m256i*)(ptr + 16), bgra2)
3023   Вызывает _mm256_stream_si256((__m256i*)(ptr + 24), bgra3)
3025 Иначе
3025   Если ( mode == hal::STORE_ALIGNED )
3027     Вызывает _mm256_store_si256((__m256i*)ptr, bgra0)
3028     Вызывает _mm256_store_si256((__m256i*)(ptr + 8), bgra1)
3029     Вызывает _mm256_store_si256((__m256i*)(ptr + 16), bgra2)
3030     Вызывает _mm256_store_si256((__m256i*)(ptr + 24), bgra3)
3032   Иначе
3034     Вызывает _mm256_storeu_si256((__m256i*)ptr, bgra0)
3035     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 8), bgra1)
3036     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 16), bgra2)
3037     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 24), bgra3)
```

<a id="sym-705222"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 3041 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x4 & a,const v_uint64x4 & b,const v_uint64x4 & c,const v_uint64x4 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 3041–3076

```
3045 Объявляет — __m256i bg0 = _mm256_unpacklo_epi64(a.val, b.val);
3046 Объявляет — __m256i bg1 = _mm256_unpackhi_epi64(a.val, b.val);
3047 Объявляет — __m256i ra0 = _mm256_unpacklo_epi64(c.val, d.val);
3048 Объявляет — __m256i ra1 = _mm256_unpackhi_epi64(c.val, d.val);
3050 Объявляет — __m256i bgra0 = _mm256_permute2x128_si256(bg0, ra0, 0 + 2*16);
3051 Объявляет — __m256i bgra1 = _mm256_permute2x128_si256(bg1, ra1, 0 + 2*16);
3052 Объявляет — __m256i bgra2 = _mm256_permute2x128_si256(bg0, ra0, 1 + 3*16);
3053 Объявляет — __m256i bgra3 = _mm256_permute2x128_si256(bg1, ra1, 1 + 3*16);
3055 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
3057   Вызывает _mm256_stream_si256((__m256i*)ptr, bgra0)
3058   Вызывает _mm256_stream_si256((__m256i*)(ptr + 4), bgra1)
3059   Вызывает _mm256_stream_si256((__m256i*)(ptr + 8), bgra2)
3060   Вызывает _mm256_stream_si256((__m256i*)(ptr + 12), bgra3)
3062 Иначе
3062   Если ( mode == hal::STORE_ALIGNED )
3064     Вызывает _mm256_store_si256((__m256i*)ptr, bgra0)
3065     Вызывает _mm256_store_si256((__m256i*)(ptr + 4), bgra1)
3066     Вызывает _mm256_store_si256((__m256i*)(ptr + 8), bgra2)
3067     Вызывает _mm256_store_si256((__m256i*)(ptr + 12), bgra3)
3069   Иначе
3071     Вызывает _mm256_storeu_si256((__m256i*)ptr, bgra0)
3072     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 4), bgra1)
3073     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 8), bgra2)
3074     Вызывает _mm256_storeu_si256((__m256i*)(ptr + 12), bgra3)
```

<a id="sym-705223"></a>

## cv::OPENCV_HAL_IMPL_AVX_LOADSTORE_INTERLEAVE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 3129 · function

```
cv::OPENCV_HAL_IMPL_AVX_LOADSTORE_INTERLEAVE(v_int8x32,schar,s8,v_uint8x32,uchar,u8)
```

Границы Ctags с фрагментами · строки 3129–3150

```
3142 Ветка препроцессора — #if CV_FP16
3143   Возвращает v_float32x8(_mm256_cvtph_ps(_mm_loadu_si128((const __m128i*)ptr)))
3144   Ветка препроцессора — #else
3145     Объявляет — float CV_DECL_ALIGNED(32)
3145     Операция — buf[8]
3146     Цикл — for (int i = 0; i < 8; i++)
3147       Записывает в buf[i] значение (float)ptr[i]
3148     Возвращает v256_load_aligned(buf)
```

<a id="sym-705224"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 3152 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x8 & a)
```

AST с фрагментами · строки 3152–3163

```
3154 Ветка препроцессора — #if CV_FP16
3155   Объявляет — __m128i ah = _mm256_cvtps_ph(a.val, 0);
3156   Вызывает _mm_storeu_si128((__m128i*)ptr, ah)
3157   Ветка препроцессора — #else
3158     Объявляет — float CV_DECL_ALIGNED(32)
3158     Операция — buf[8]
3159     Вызывает v_store_aligned(buf, a)
3160     Цикл — for (int i = 0; i < 8; i++)
3161       Записывает в ptr[i] значение float16_t(buf[i])
```

<a id="sym-705225"></a>

## cv::v256_cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx.hpp, строка 3169 · function

```
void cv::v256_cleanup()
```

Передаёт управление _mm256_zeroall без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3169–3169

```
3169 Вызывает _mm256_zeroall()
```

<a id="sym-705226"></a>

## __anon4a9997a20111::_v512_combine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 68 · function

```
__m512i __anon4a9997a20111::_v512_combine(const __m256i & lo,const __m256i & hi)
```

AST · строки 68–69

```
69 Возвращает _mm512_inserti32x8(_mm512_castsi256_si512(lo), hi, 1)
```

<a id="sym-705227"></a>

## __anon4a9997a20111::_v512_combine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 71 · function

```
__m512 __anon4a9997a20111::_v512_combine(const __m256 & lo,const __m256 & hi)
```

AST · строки 71–72

```
72 Возвращает _mm512_insertf32x8(_mm512_castps256_ps512(lo), hi, 1)
```

<a id="sym-705228"></a>

## __anon4a9997a20111::_v512_combine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 74 · function

```
__m512d __anon4a9997a20111::_v512_combine(const __m256d & lo,const __m256d & hi)
```

AST · строки 74–75

```
75 Возвращает _mm512_insertf64x4(_mm512_castpd256_pd512(lo), hi, 1)
```

<a id="sym-705229"></a>

## __anon4a9997a20111::_v_cvtsi512_si32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 77 · function

```
int __anon4a9997a20111::_v_cvtsi512_si32(const __m512i & a)
```

AST · строки 77–78

```
78 Возвращает _mm_cvtsi128_si32(_mm512_castsi512_si128(a))
```

<a id="sym-705230"></a>

## __anon4a9997a20111::_v512_extract_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 80 · function

```
__m256i __anon4a9997a20111::_v512_extract_high(const __m512i & v)
```

Возвращает результат _mm512_extracti32x8_epi32 с аргументами v, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–81

```
81 Возвращает _mm512_extracti32x8_epi32(v, 1)
```

<a id="sym-705231"></a>

## __anon4a9997a20111::_v512_extract_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 83 · function

```
__m256 __anon4a9997a20111::_v512_extract_high(const __m512 & v)
```

Возвращает результат _mm512_extractf32x8_ps с аргументами v, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–84

```
84 Возвращает _mm512_extractf32x8_ps(v, 1)
```

<a id="sym-705232"></a>

## __anon4a9997a20111::_v512_extract_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 86 · function

```
__m256d __anon4a9997a20111::_v512_extract_high(const __m512d & v)
```

Возвращает результат _mm512_extractf64x4_pd с аргументами v, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–87

```
87 Возвращает _mm512_extractf64x4_pd(v, 1)
```

<a id="sym-705233"></a>

## __anon4a9997a20111::_v512_extract_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 89 · function

```
__m256i __anon4a9997a20111::_v512_extract_low(const __m512i & v)
```

Возвращает результат _mm512_castsi512_si256 с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–90

```
90 Возвращает _mm512_castsi512_si256(v)
```

<a id="sym-705234"></a>

## __anon4a9997a20111::_v512_extract_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 92 · function

```
__m256 __anon4a9997a20111::_v512_extract_low(const __m512 & v)
```

Возвращает результат _mm512_castps512_ps256 с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–93

```
93 Возвращает _mm512_castps512_ps256(v)
```

<a id="sym-705235"></a>

## __anon4a9997a20111::_v512_extract_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 95 · function

```
__m256d __anon4a9997a20111::_v512_extract_low(const __m512d & v)
```

Возвращает результат _mm512_castpd512_pd256 с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–96

```
96 Возвращает _mm512_castpd512_pd256(v)
```

<a id="sym-705236"></a>

## __anon4a9997a20111::_v512_insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 98 · function

```
__m512i __anon4a9997a20111::_v512_insert(const __m512i & a,const __m256i & b)
```

Возвращает результат _mm512_inserti32x8 с аргументами a, b, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–99

```
99 Возвращает _mm512_inserti32x8(a, b, 0)
```

<a id="sym-705237"></a>

## __anon4a9997a20111::_v512_insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 101 · function

```
__m512 __anon4a9997a20111::_v512_insert(const __m512 & a,const __m256 & b)
```

Возвращает результат _mm512_insertf32x8 с аргументами a, b, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–102

```
102 Возвращает _mm512_insertf32x8(a, b, 0)
```

<a id="sym-705238"></a>

## __anon4a9997a20111::_v512_insert

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 104 · function

```
__m512d __anon4a9997a20111::_v512_insert(const __m512d & a,const __m256d & b)
```

Возвращает результат _mm512_insertf64x4 с аргументами a, b, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–105

```
105 Возвращает _mm512_insertf64x4(a, b, 0)
```

<a id="sym-705239"></a>

## cv::v_uint8x64::v_uint8x64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 124 · function

```
cv::v_uint8x64::v_uint8x64(__m512i v)
```

AST · строки 124–124

```
124 Инициализирует — : val(v)
124 Пустое тело функции.
```

<a id="sym-705240"></a>

## cv::v_uint8x64::v_uint8x64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 125 · function

```
cv::v_uint8x64::v_uint8x64(uchar v0,uchar v1,uchar v2,uchar v3,uchar v4,uchar v5,uchar v6,uchar v7,uchar v8,uchar v9,uchar v10,uchar v11,uchar v12,uchar v13,uchar v14,uchar v15,uchar v16,uchar v17,uchar v18,uchar v19,uchar v20,uchar v21,uchar v22,uchar v23,uchar v24,uchar v25,uchar v26,uchar v27,uchar v28,uchar v29,uchar v30,uchar v31,uchar v32,uchar v33,uchar v34,uchar v35,uchar v36,uchar v37,uchar v38,uchar v39,uchar v40,uchar v41,uchar v42,uchar v43,uchar v44,uchar v45,uchar v46,uchar v47,uchar v48,uchar v49,uchar v50,uchar v51,uchar v52,uchar v53,uchar v54,uchar v55,uchar v56,uchar v57,uchar v58,uchar v59,uchar v60,uchar v61,uchar v62,uchar v63)
```

AST · строки 125–146

```
142 Записывает в val значение _v512_set_epu8(v63, v62, v61, v60, v59, v58, v57, v56, v55, v54, v53, v52, v51, v50, v49, v48, v47, v46, v45, v44, v43, v42, v41, v40, v39, v38, v37, v36, v35, v34, v33, v32, v31, v30, v29, v28, v27, v26, v25, v24, v23, v22, v21, v20, v19, v18, v17, v16, v15, v14, v13, v12, v11, v10, v9, v8, v7, v6, v5, v4, v3, v2, v1, v0)
```

<a id="sym-705241"></a>

## cv::v_uint8x64::v_uint8x64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 147 · function

```
cv::v_uint8x64::v_uint8x64()
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-705242"></a>

## cv::v_uint8x64::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 149 · function

```
v_uint8x64 cv::v_uint8x64::zero()
```

AST · строки 149–149

```
149 Возвращает v_uint8x64(_mm512_setzero_si512())
```

<a id="sym-705243"></a>

## cv::v_uint8x64::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 151 · function

```
uchar cv::v_uint8x64::get0() const
```

AST · строки 151–151

```
151 Возвращает (uchar)_v_cvtsi512_si32(val)
```

<a id="sym-705244"></a>

## cv::v_int8x64::v_int8x64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 160 · function

```
cv::v_int8x64::v_int8x64(__m512i v)
```

AST · строки 160–160

```
160 Инициализирует — : val(v)
160 Пустое тело функции.
```

<a id="sym-705245"></a>

## cv::v_int8x64::v_int8x64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 161 · function

```
cv::v_int8x64::v_int8x64(schar v0,schar v1,schar v2,schar v3,schar v4,schar v5,schar v6,schar v7,schar v8,schar v9,schar v10,schar v11,schar v12,schar v13,schar v14,schar v15,schar v16,schar v17,schar v18,schar v19,schar v20,schar v21,schar v22,schar v23,schar v24,schar v25,schar v26,schar v27,schar v28,schar v29,schar v30,schar v31,schar v32,schar v33,schar v34,schar v35,schar v36,schar v37,schar v38,schar v39,schar v40,schar v41,schar v42,schar v43,schar v44,schar v45,schar v46,schar v47,schar v48,schar v49,schar v50,schar v51,schar v52,schar v53,schar v54,schar v55,schar v56,schar v57,schar v58,schar v59,schar v60,schar v61,schar v62,schar v63)
```

AST · строки 161–182

```
178 Записывает в val значение _v512_set_epi8(v63, v62, v61, v60, v59, v58, v57, v56, v55, v54, v53, v52, v51, v50, v49, v48, v47, v46, v45, v44, v43, v42, v41, v40, v39, v38, v37, v36, v35, v34, v33, v32, v31, v30, v29, v28, v27, v26, v25, v24, v23, v22, v21, v20, v19, v18, v17, v16, v15, v14, v13, v12, v11, v10, v9, v8, v7, v6, v5, v4, v3, v2, v1, v0)
```

<a id="sym-705246"></a>

## cv::v_int8x64::v_int8x64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 183 · function

```
cv::v_int8x64::v_int8x64()
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-705247"></a>

## cv::v_int8x64::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 185 · function

```
v_int8x64 cv::v_int8x64::zero()
```

AST · строки 185–185

```
185 Возвращает v_int8x64(_mm512_setzero_si512())
```

<a id="sym-705248"></a>

## cv::v_int8x64::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 187 · function

```
schar cv::v_int8x64::get0() const
```

AST · строки 187–187

```
187 Возвращает (schar)_v_cvtsi512_si32(val)
```

<a id="sym-705249"></a>

## cv::v_uint16x32::v_uint16x32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 196 · function

```
cv::v_uint16x32::v_uint16x32(__m512i v)
```

AST · строки 196–196

```
196 Инициализирует — : val(v)
196 Пустое тело функции.
```

<a id="sym-705250"></a>

## cv::v_uint16x32::v_uint16x32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 197 · function

```
cv::v_uint16x32::v_uint16x32(ushort v0,ushort v1,ushort v2,ushort v3,ushort v4,ushort v5,ushort v6,ushort v7,ushort v8,ushort v9,ushort v10,ushort v11,ushort v12,ushort v13,ushort v14,ushort v15,ushort v16,ushort v17,ushort v18,ushort v19,ushort v20,ushort v21,ushort v22,ushort v23,ushort v24,ushort v25,ushort v26,ushort v27,ushort v28,ushort v29,ushort v30,ushort v31)
```

AST · строки 197–208

```
206 Записывает в val значение _v512_set_epu16(v31, v30, v29, v28, v27, v26, v25, v24, v23, v22, v21, v20, v19, v18, v17, v16, v15, v14, v13, v12, v11, v10, v9, v8, v7, v6, v5, v4, v3, v2, v1, v0)
```

<a id="sym-705251"></a>

## cv::v_uint16x32::v_uint16x32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 209 · function

```
cv::v_uint16x32::v_uint16x32()
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-705252"></a>

## cv::v_uint16x32::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 211 · function

```
v_uint16x32 cv::v_uint16x32::zero()
```

AST · строки 211–211

```
211 Возвращает v_uint16x32(_mm512_setzero_si512())
```

<a id="sym-705253"></a>

## cv::v_uint16x32::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 213 · function

```
ushort cv::v_uint16x32::get0() const
```

AST · строки 213–213

```
213 Возвращает (ushort)_v_cvtsi512_si32(val)
```

<a id="sym-705254"></a>

## cv::v_int16x32::v_int16x32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 222 · function

```
cv::v_int16x32::v_int16x32(__m512i v)
```

AST · строки 222–222

```
222 Инициализирует — : val(v)
222 Пустое тело функции.
```

<a id="sym-705255"></a>

## cv::v_int16x32::v_int16x32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 223 · function

```
cv::v_int16x32::v_int16x32(short v0,short v1,short v2,short v3,short v4,short v5,short v6,short v7,short v8,short v9,short v10,short v11,short v12,short v13,short v14,short v15,short v16,short v17,short v18,short v19,short v20,short v21,short v22,short v23,short v24,short v25,short v26,short v27,short v28,short v29,short v30,short v31)
```

AST · строки 223–232

```
228 Записывает в val значение _v512_set_epu16((ushort)v31, (ushort)v30, (ushort)v29, (ushort)v28, (ushort)v27, (ushort)v26, (ushort)v25, (ushort)v24, (ushort)v23, (ushort)v22, (ushort)v21, (ushort)v20, (ushort)v19, (ushort)v18, (ushort)v17, (ushort)v16, (ushort)v15, (ushort)v14, (ushort)v13, (ushort)v12, (ushort)v11, (ushort)v10, (ushort)v9 , (ushort)v8, (ushort)v7 , (ushort)v6 , (ushort)v5 , (ushort)v4 , (ushort)v3 , (ushort)v2 , (ushort)v1 , (ushort)v0)
```

<a id="sym-705256"></a>

## cv::v_int16x32::v_int16x32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 233 · function

```
cv::v_int16x32::v_int16x32()
```

AST · строки 233–233

```
233 Пустое тело функции.
```

<a id="sym-705257"></a>

## cv::v_int16x32::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 235 · function

```
v_int16x32 cv::v_int16x32::zero()
```

AST · строки 235–235

```
235 Возвращает v_int16x32(_mm512_setzero_si512())
```

<a id="sym-705258"></a>

## cv::v_int16x32::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 237 · function

```
short cv::v_int16x32::get0() const
```

AST · строки 237–237

```
237 Возвращает (short)_v_cvtsi512_si32(val)
```

<a id="sym-705259"></a>

## cv::v_uint32x16::v_uint32x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 246 · function

```
cv::v_uint32x16::v_uint32x16(__m512i v)
```

AST · строки 246–246

```
246 Инициализирует — : val(v)
246 Пустое тело функции.
```

<a id="sym-705260"></a>

## cv::v_uint32x16::v_uint32x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 247 · function

```
cv::v_uint32x16::v_uint32x16(unsigned v0,unsigned v1,unsigned v2,unsigned v3,unsigned v4,unsigned v5,unsigned v6,unsigned v7,unsigned v8,unsigned v9,unsigned v10,unsigned v11,unsigned v12,unsigned v13,unsigned v14,unsigned v15)
```

AST · строки 247–254

```
252 Записывает в val значение _mm512_setr_epi32((int)v0, (int)v1, (int)v2, (int)v3, (int)v4, (int)v5, (int)v6, (int)v7, (int)v8, (int)v9, (int)v10, (int)v11, (int)v12, (int)v13, (int)v14, (int)v15)
```

<a id="sym-705261"></a>

## cv::v_uint32x16::v_uint32x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 255 · function

```
cv::v_uint32x16::v_uint32x16()
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-705262"></a>

## cv::v_uint32x16::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 257 · function

```
v_uint32x16 cv::v_uint32x16::zero()
```

AST · строки 257–257

```
257 Возвращает v_uint32x16(_mm512_setzero_si512())
```

<a id="sym-705263"></a>

## cv::v_uint32x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 259 · function

```
unsigned cv::v_uint32x16::get0() const
```

AST · строки 259–259

```
259 Возвращает (unsigned)_v_cvtsi512_si32(val)
```

<a id="sym-705264"></a>

## cv::v_int32x16::v_int32x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 268 · function

```
cv::v_int32x16::v_int32x16(__m512i v)
```

AST · строки 268–268

```
268 Инициализирует — : val(v)
268 Пустое тело функции.
```

<a id="sym-705265"></a>

## cv::v_int32x16::v_int32x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 269 · function

```
cv::v_int32x16::v_int32x16(int v0,int v1,int v2,int v3,int v4,int v5,int v6,int v7,int v8,int v9,int v10,int v11,int v12,int v13,int v14,int v15)
```

AST · строки 269–273

```
272 Записывает в val значение _mm512_setr_epi32(v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15)
```

<a id="sym-705266"></a>

## cv::v_int32x16::v_int32x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 274 · function

```
cv::v_int32x16::v_int32x16()
```

AST · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-705267"></a>

## cv::v_int32x16::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 276 · function

```
v_int32x16 cv::v_int32x16::zero()
```

AST · строки 276–276

```
276 Возвращает v_int32x16(_mm512_setzero_si512())
```

<a id="sym-705268"></a>

## cv::v_int32x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 278 · function

```
int cv::v_int32x16::get0() const
```

Возвращает результат _v_cvtsi512_si32 с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает _v_cvtsi512_si32(val)
```

<a id="sym-705269"></a>

## cv::v_float32x16::v_float32x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 287 · function

```
cv::v_float32x16::v_float32x16(__m512 v)
```

AST · строки 287–287

```
287 Инициализирует — : val(v)
287 Пустое тело функции.
```

<a id="sym-705270"></a>

## cv::v_float32x16::v_float32x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 288 · function

```
cv::v_float32x16::v_float32x16(float v0,float v1,float v2,float v3,float v4,float v5,float v6,float v7,float v8,float v9,float v10,float v11,float v12,float v13,float v14,float v15)
```

AST · строки 288–292

```
291 Записывает в val значение _mm512_setr_ps(v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15)
```

<a id="sym-705271"></a>

## cv::v_float32x16::v_float32x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 293 · function

```
cv::v_float32x16::v_float32x16()
```

AST · строки 293–293

```
293 Пустое тело функции.
```

<a id="sym-705272"></a>

## cv::v_float32x16::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 295 · function

```
v_float32x16 cv::v_float32x16::zero()
```

AST · строки 295–295

```
295 Возвращает v_float32x16(_mm512_setzero_ps())
```

<a id="sym-705273"></a>

## cv::v_float32x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 297 · function

```
float cv::v_float32x16::get0() const
```

AST · строки 297–297

```
297 Возвращает _mm_cvtss_f32(_mm512_castps512_ps128(val))
```

<a id="sym-705274"></a>

## cv::v_uint64x8::v_uint64x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 306 · function

```
cv::v_uint64x8::v_uint64x8(__m512i v)
```

AST · строки 306–306

```
306 Инициализирует — : val(v)
306 Пустое тело функции.
```

<a id="sym-705275"></a>

## cv::v_uint64x8::v_uint64x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 307 · function

```
cv::v_uint64x8::v_uint64x8(uint64 v0,uint64 v1,uint64 v2,uint64 v3,uint64 v4,uint64 v5,uint64 v6,uint64 v7)
```

AST · строки 307–308

```
308 Записывает в val значение _mm512_setr_epi64((int64)v0, (int64)v1, (int64)v2, (int64)v3, (int64)v4, (int64)v5, (int64)v6, (int64)v7)
```

<a id="sym-705276"></a>

## cv::v_uint64x8::v_uint64x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 309 · function

```
cv::v_uint64x8::v_uint64x8()
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-705277"></a>

## cv::v_uint64x8::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 311 · function

```
v_uint64x8 cv::v_uint64x8::zero()
```

AST · строки 311–311

```
311 Возвращает v_uint64x8(_mm512_setzero_si512())
```

<a id="sym-705278"></a>

## cv::v_uint64x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 313 · function

```
uint64 cv::v_uint64x8::get0() const
```

AST · строки 313–322

```
315 Ветка препроцессора — #if defined __x86_64__ || defined _M_X64
316   Возвращает (uint64)_mm_cvtsi128_si64(_mm512_castsi512_si128(val))
317   Ветка препроцессора — #else
318     Объявляет — int a = _mm_cvtsi128_si32(_mm512_castsi512_si128(val));
319     Объявляет — int b = _mm_cvtsi128_si32(_mm512_castsi512_si128(_mm512_srli_epi64(val, 32)));
320     Возвращает (unsigned)a | ((uint64)(unsigned)b << 32)
```

<a id="sym-705279"></a>

## cv::v_int64x8::v_int64x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 331 · function

```
cv::v_int64x8::v_int64x8(__m512i v)
```

AST · строки 331–331

```
331 Инициализирует — : val(v)
331 Пустое тело функции.
```

<a id="sym-705280"></a>

## cv::v_int64x8::v_int64x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 332 · function

```
cv::v_int64x8::v_int64x8(int64 v0,int64 v1,int64 v2,int64 v3,int64 v4,int64 v5,int64 v6,int64 v7)
```

AST · строки 332–333

```
333 Записывает в val значение _mm512_setr_epi64(v0, v1, v2, v3, v4, v5, v6, v7)
```

<a id="sym-705281"></a>

## cv::v_int64x8::v_int64x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 334 · function

```
cv::v_int64x8::v_int64x8()
```

AST · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-705282"></a>

## cv::v_int64x8::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 336 · function

```
v_int64x8 cv::v_int64x8::zero()
```

AST · строки 336–336

```
336 Возвращает v_int64x8(_mm512_setzero_si512())
```

<a id="sym-705283"></a>

## cv::v_int64x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 338 · function

```
int64 cv::v_int64x8::get0() const
```

AST · строки 338–347

```
340 Ветка препроцессора — #if defined __x86_64__ || defined _M_X64
341   Возвращает (int64)_mm_cvtsi128_si64(_mm512_castsi512_si128(val))
342   Ветка препроцессора — #else
343     Объявляет — int a = _mm_cvtsi128_si32(_mm512_castsi512_si128(val));
344     Объявляет — int b = _mm_cvtsi128_si32(_mm512_castsi512_si128(_mm512_srli_epi64(val, 32)));
345     Возвращает (int64)((unsigned)a | ((uint64)(unsigned)b << 32))
```

<a id="sym-705284"></a>

## cv::v_float64x8::v_float64x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 356 · function

```
cv::v_float64x8::v_float64x8(__m512d v)
```

AST · строки 356–356

```
356 Инициализирует — : val(v)
356 Пустое тело функции.
```

<a id="sym-705285"></a>

## cv::v_float64x8::v_float64x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 357 · function

```
cv::v_float64x8::v_float64x8(double v0,double v1,double v2,double v3,double v4,double v5,double v6,double v7)
```

AST · строки 357–358

```
358 Записывает в val значение _mm512_setr_pd(v0, v1, v2, v3, v4, v5, v6, v7)
```

<a id="sym-705286"></a>

## cv::v_float64x8::v_float64x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 359 · function

```
cv::v_float64x8::v_float64x8()
```

AST · строки 359–359

```
359 Пустое тело функции.
```

<a id="sym-705287"></a>

## cv::v_float64x8::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 361 · function

```
v_float64x8 cv::v_float64x8::zero()
```

AST · строки 361–361

```
361 Возвращает v_float64x8(_mm512_setzero_pd())
```

<a id="sym-705288"></a>

## cv::v_float64x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 363 · function

```
double cv::v_float64x8::get0() const
```

AST · строки 363–363

```
363 Возвращает _mm_cvtsd_f64(_mm512_castpd512_pd128(val))
```

<a id="sym-705289"></a>

## cv::OPENCV_HAL_IMPL_AVX512_LOADSTORE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 404 · function

```
cv::OPENCV_HAL_IMPL_AVX512_LOADSTORE(v_uint8x64,uchar)
```

Границы Ctags · строки 404–499

```
499 Возвращает a
```

<a id="sym-705290"></a>

## cv::v_reinterpret_as_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 500 · function

```
v_float32x16 cv::v_reinterpret_as_f32(const v_float64x8 & a)
```

AST · строки 500–501

```
501 Возвращает v_float32x16(_mm512_castpd_ps(a.val))
```

<a id="sym-705291"></a>

## cv::v_reinterpret_as_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 503 · function

```
v_float64x8 cv::v_reinterpret_as_f64(const v_float64x8 & a)
```

AST · строки 503–504

```
504 Возвращает a
```

<a id="sym-705292"></a>

## cv::v_reinterpret_as_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 505 · function

```
v_float64x8 cv::v_reinterpret_as_f64(const v_float32x16 & a)
```

AST · строки 505–506

```
506 Возвращает v_float64x8(_mm512_castps_pd(a.val))
```

<a id="sym-705293"></a>

## cv::v512_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 509 · function

```
v_float32x16 cv::v512_load_expand(const float16_t * ptr)
```

AST · строки 509–512

```
511 Возвращает v_float32x16(_mm512_cvtph_ps(_mm256_loadu_si256((const __m256i*)ptr)))
```

<a id="sym-705294"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 514 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x16 & a)
```

AST · строки 514–518

```
516 Объявляет — __m256i ah = _mm512_cvtps_ph(a.val, 0);
517 Вызывает _mm256_storeu_si256((__m256i*)ptr, ah)
```

<a id="sym-705295"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 521 · function

```
void cv::v_zip(const v_int8x64 & a,const v_int8x64 & b,v_int8x64 & ab0,v_int8x64 & ab1)
```

AST · строки 521–540

```
523 Ветка препроцессора — #if CV_AVX_512VBMI
524   Объявляет — __m512i mask0 = _v512_set_epu8( 95, 31, 94, 30, 93, 29, 92, 28, 91, 27, 90, 26, 89, 25, 88, 24, 87, 23, 86, 22, 85, 21, 84, 20, 83, 19, 82, 18, 81, 17, 80, 16, 79, 15, 78, 14, 77, 13, 76, 12, 75, 11, 74, 10, 73, 9, 72, 8, 71, 7, 70, 6, 69, 5, 68, 4, 67, 3, 66, 2, 65, 1, 64, 0);
528   Записывает в ab0 значение v_int8x64(_mm512_permutex2var_epi8(a.val, mask0, b.val))
529   Объявляет — __m512i mask1 = _v512_set_epu8(127, 63, 126, 62, 125, 61, 124, 60, 123, 59, 122, 58, 121, 57, 120, 56, 119, 55, 118, 54, 117, 53, 116, 52, 115, 51, 114, 50, 113, 49, 112, 48, 111, 47, 110, 46, 109, 45, 108, 44, 107, 43, 106, 42, 105, 41, 104, 40, 103, 39, 102, 38, 101, 37, 100, 36, 99, 35, 98, 34, 97, 33, 96, 32);
533   Записывает в ab1 значение v_int8x64(_mm512_permutex2var_epi8(a.val, mask1, b.val))
534   Ветка препроцессора — #else
535     Объявляет — __m512i low = _mm512_unpacklo_epi8(a.val, b.val);
536     Объявляет — __m512i high = _mm512_unpackhi_epi8(a.val, b.val);
537     Записывает в ab0 значение v_int8x64(_mm512_permutex2var_epi64(low, _v512_set_epu64(11, 10, 3, 2, 9, 8, 1, 0), high))
538     Записывает в ab1 значение v_int8x64(_mm512_permutex2var_epi64(low, _v512_set_epu64(15, 14, 7, 6, 13, 12, 5, 4), high))
```

<a id="sym-705296"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 541 · function

```
void cv::v_zip(const v_int16x32 & a,const v_int16x32 & b,v_int16x32 & ab0,v_int16x32 & ab1)
```

AST · строки 541–549

```
543 Объявляет — __m512i mask0 = _v512_set_epu16(47, 15, 46, 14, 45, 13, 44, 12, 43, 11, 42, 10, 41, 9, 40, 8, 39, 7, 38, 6, 37, 5, 36, 4, 35, 3, 34, 2, 33, 1, 32, 0);
545 Записывает в ab0 значение v_int16x32(_mm512_permutex2var_epi16(a.val, mask0, b.val))
546 Объявляет — __m512i mask1 = _v512_set_epu16(63, 31, 62, 30, 61, 29, 60, 28, 59, 27, 58, 26, 57, 25, 56, 24, 55, 23, 54, 22, 53, 21, 52, 20, 51, 19, 50, 18, 49, 17, 48, 16);
548 Записывает в ab1 значение v_int16x32(_mm512_permutex2var_epi16(a.val, mask1, b.val))
```

<a id="sym-705297"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 550 · function

```
void cv::v_zip(const v_int32x16 & a,const v_int32x16 & b,v_int32x16 & ab0,v_int32x16 & ab1)
```

AST · строки 550–556

```
552 Объявляет — __m512i mask0 = _v512_set_epu32(23, 7, 22, 6, 21, 5, 20, 4, 19, 3, 18, 2, 17, 1, 16, 0);
553 Записывает в ab0 значение v_int32x16(_mm512_permutex2var_epi32(a.val, mask0, b.val))
554 Объявляет — __m512i mask1 = _v512_set_epu32(31, 15, 30, 14, 29, 13, 28, 12, 27, 11, 26, 10, 25, 9, 24, 8);
555 Записывает в ab1 значение v_int32x16(_mm512_permutex2var_epi32(a.val, mask1, b.val))
```

<a id="sym-705298"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 557 · function

```
void cv::v_zip(const v_int64x8 & a,const v_int64x8 & b,v_int64x8 & ab0,v_int64x8 & ab1)
```

AST · строки 557–563

```
559 Объявляет — __m512i mask0 = _v512_set_epu64(11, 3, 10, 2, 9, 1, 8, 0);
560 Записывает в ab0 значение v_int64x8(_mm512_permutex2var_epi64(a.val, mask0, b.val))
561 Объявляет — __m512i mask1 = _v512_set_epu64(15, 7, 14, 6, 13, 5, 12, 4);
562 Записывает в ab1 значение v_int64x8(_mm512_permutex2var_epi64(a.val, mask1, b.val))
```

<a id="sym-705299"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 565 · function

```
void cv::v_zip(const v_uint8x64 & a,const v_uint8x64 & b,v_uint8x64 & ab0,v_uint8x64 & ab1)
```

AST · строки 565–571

```
567 Объявляет — v_int8x64 i0, i1;
568 Вызывает v_zip(v_reinterpret_as_s8(a), v_reinterpret_as_s8(b), i0, i1)
569 Записывает в ab0 значение v_reinterpret_as_u8(i0)
570 Записывает в ab1 значение v_reinterpret_as_u8(i1)
```

<a id="sym-705300"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 572 · function

```
void cv::v_zip(const v_uint16x32 & a,const v_uint16x32 & b,v_uint16x32 & ab0,v_uint16x32 & ab1)
```

AST · строки 572–578

```
574 Объявляет — v_int16x32 i0, i1;
575 Вызывает v_zip(v_reinterpret_as_s16(a), v_reinterpret_as_s16(b), i0, i1)
576 Записывает в ab0 значение v_reinterpret_as_u16(i0)
577 Записывает в ab1 значение v_reinterpret_as_u16(i1)
```

<a id="sym-705301"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 579 · function

```
void cv::v_zip(const v_uint32x16 & a,const v_uint32x16 & b,v_uint32x16 & ab0,v_uint32x16 & ab1)
```

AST · строки 579–585

```
581 Объявляет — v_int32x16 i0, i1;
582 Вызывает v_zip(v_reinterpret_as_s32(a), v_reinterpret_as_s32(b), i0, i1)
583 Записывает в ab0 значение v_reinterpret_as_u32(i0)
584 Записывает в ab1 значение v_reinterpret_as_u32(i1)
```

<a id="sym-705302"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 586 · function

```
void cv::v_zip(const v_uint64x8 & a,const v_uint64x8 & b,v_uint64x8 & ab0,v_uint64x8 & ab1)
```

AST · строки 586–592

```
588 Объявляет — v_int64x8 i0, i1;
589 Вызывает v_zip(v_reinterpret_as_s64(a), v_reinterpret_as_s64(b), i0, i1)
590 Записывает в ab0 значение v_reinterpret_as_u64(i0)
591 Записывает в ab1 значение v_reinterpret_as_u64(i1)
```

<a id="sym-705303"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 593 · function

```
void cv::v_zip(const v_float32x16 & a,const v_float32x16 & b,v_float32x16 & ab0,v_float32x16 & ab1)
```

AST · строки 593–599

```
595 Объявляет — v_int32x16 i0, i1;
596 Вызывает v_zip(v_reinterpret_as_s32(a), v_reinterpret_as_s32(b), i0, i1)
597 Записывает в ab0 значение v_reinterpret_as_f32(i0)
598 Записывает в ab1 значение v_reinterpret_as_f32(i1)
```

<a id="sym-705304"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 600 · function

```
void cv::v_zip(const v_float64x8 & a,const v_float64x8 & b,v_float64x8 & ab0,v_float64x8 & ab1)
```

AST · строки 600–606

```
602 Объявляет — v_int64x8 i0, i1;
603 Вызывает v_zip(v_reinterpret_as_s64(a), v_reinterpret_as_s64(b), i0, i1)
604 Записывает в ab0 значение v_reinterpret_as_f64(i0)
605 Записывает в ab1 значение v_reinterpret_as_f64(i1)
```

<a id="sym-705305"></a>

## cv::OPENCV_HAL_IMPL_AVX512_COMBINE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 621 · function

```
cv::OPENCV_HAL_IMPL_AVX512_COMBINE(v_uint8x64,epi8)
```

Границы Ctags · строки 621–659

```
654 Объявляет — __m512i ad = _mm512_srai_epi16(a.val, 8);
655 Объявляет — __m512i bd = _mm512_srai_epi16(b.val, 8);
656 Объявляет — __m512i p0 = _mm512_mullo_epi16(a.val, b.val);
657 Объявляет — __m512i p1 = _mm512_slli_epi16(_mm512_mullo_epi16(ad, bd), 8);
658 Возвращает v_uint8x64(_mm512_mask_blend_epi8(0xAAAAAAAAAAAAAAAA, p0, p1))
```

<a id="sym-705306"></a>

## cv::v_mul_wrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 660 · function

```
v_int8x64 cv::v_mul_wrap(const v_int8x64 & a,const v_int8x64 & b)
```

AST · строки 660–663

```
662 Возвращает v_reinterpret_as_s8(v_mul_wrap(v_reinterpret_as_u8(a), v_reinterpret_as_u8(b)))
```

<a id="sym-705307"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 705 · function

```
cv::operator *(const v_uint8x64 & a,const v_uint8x64 & b)
```

AST · строки 705–710

```
707 Объявляет — v_uint16x32 c, d;
708 Вызывает v_mul_expand(a, b, c, d)
709 Возвращает v_pack(c, d)
```

<a id="sym-705308"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 711 · function

```
v_int8x64 cv::operator *(const v_int8x64 & a,const v_int8x64 & b)
```

AST · строки 711–716

```
713 Объявляет — v_int16x32 c, d;
714 Вызывает v_mul_expand(a, b, c, d)
715 Возвращает v_pack(c, d)
```

<a id="sym-705309"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 717 · function

```
v_uint16x32 cv::operator *(const v_uint16x32 & a,const v_uint16x32 & b)
```

AST · строки 717–726

```
719 Объявляет — __m512i pl = _mm512_mullo_epi16(a.val, b.val);
720 Объявляет — __m512i ph = _mm512_mulhi_epu16(a.val, b.val);
721 Объявляет — __m512i p0 = _mm512_unpacklo_epi16(pl, ph);
722 Объявляет — __m512i p1 = _mm512_unpackhi_epi16(pl, ph);
724 Объявляет — const __m512i m = _mm512_set1_epi32(65535);
725 Возвращает v_uint16x32(_mm512_packus_epi32(_mm512_min_epu32(p0, m), _mm512_min_epu32(p1, m)))
```

<a id="sym-705310"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 727 · function

```
v_int16x32 cv::operator *(const v_int16x32 & a,const v_int16x32 & b)
```

AST · строки 727–734

```
729 Объявляет — __m512i pl = _mm512_mullo_epi16(a.val, b.val);
730 Объявляет — __m512i ph = _mm512_mulhi_epi16(a.val, b.val);
731 Объявляет — __m512i p0 = _mm512_unpacklo_epi16(pl, ph);
732 Объявляет — __m512i p1 = _mm512_unpackhi_epi16(pl, ph);
733 Возвращает v_int16x32(_mm512_packs_epi32(p0, p1))
```

<a id="sym-705311"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 736 · function

```
v_uint8x64 & cv::operator *=(v_uint8x64 & a,const v_uint8x64 & b)
```

Границы Ctags · строки 736–737

```
737 Записывает в a значение a * b
737 Возвращает a
```

<a id="sym-705312"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 738 · function

```
v_int8x64 & cv::operator *=(v_int8x64 & a,const v_int8x64 & b)
```

Границы Ctags · строки 738–739

```
739 Записывает в a значение a * b
739 Возвращает a
```

<a id="sym-705313"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 740 · function

```
v_uint16x32 & cv::operator *=(v_uint16x32 & a,const v_uint16x32 & b)
```

Границы Ctags · строки 740–741

```
741 Записывает в a значение a * b
741 Возвращает a
```

<a id="sym-705314"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 742 · function

```
v_int16x32 & cv::operator *=(v_int16x32 & a,const v_int16x32 & b)
```

Границы Ctags · строки 742–743

```
743 Записывает в a значение a * b
743 Возвращает a
```

<a id="sym-705315"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 745 · function

```
v_int16x32 cv::v_mul_hi(const v_int16x32 & a,const v_int16x32 & b)
```

AST · строки 745–745

```
745 Возвращает v_int16x32(_mm512_mulhi_epi16(a.val, b.val))
```

<a id="sym-705316"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 746 · function

```
v_uint16x32 cv::v_mul_hi(const v_uint16x32 & a,const v_uint16x32 & b)
```

AST · строки 746–746

```
746 Возвращает v_uint16x32(_mm512_mulhi_epu16(a.val, b.val))
```

<a id="sym-705317"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 749 · function

```
void cv::v_mul_expand(const v_uint8x64 & a,const v_uint8x64 & b,v_uint16x32 & c,v_uint16x32 & d)
```

AST · строки 749–757

```
752 Объявляет — v_uint16x32 a0, a1, b0, b1;
753 Вызывает v_expand(a, a0, a1)
754 Вызывает v_expand(b, b0, b1)
755 Записывает в c значение v_mul_wrap(a0, b0)
756 Записывает в d значение v_mul_wrap(a1, b1)
```

<a id="sym-705318"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 759 · function

```
void cv::v_mul_expand(const v_int8x64 & a,const v_int8x64 & b,v_int16x32 & c,v_int16x32 & d)
```

AST · строки 759–767

```
762 Объявляет — v_int16x32 a0, a1, b0, b1;
763 Вызывает v_expand(a, a0, a1)
764 Вызывает v_expand(b, b0, b1)
765 Записывает в c значение v_mul_wrap(a0, b0)
766 Записывает в d значение v_mul_wrap(a1, b1)
```

<a id="sym-705319"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 769 · function

```
void cv::v_mul_expand(const v_int16x32 & a,const v_int16x32 & b,v_int32x16 & c,v_int32x16 & d)
```

AST · строки 769–777

```
772 Объявляет — v_int16x32 v0, v1;
773 Вызывает v_zip(v_mul_wrap(a, b), v_mul_hi(a, b), v0, v1)
775 Записывает в c значение v_reinterpret_as_s32(v0)
776 Записывает в d значение v_reinterpret_as_s32(v1)
```

<a id="sym-705320"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 779 · function

```
void cv::v_mul_expand(const v_uint16x32 & a,const v_uint16x32 & b,v_uint32x16 & c,v_uint32x16 & d)
```

AST · строки 779–787

```
782 Объявляет — v_uint16x32 v0, v1;
783 Вызывает v_zip(v_mul_wrap(a, b), v_mul_hi(a, b), v0, v1)
785 Записывает в c значение v_reinterpret_as_u32(v0)
786 Записывает в d значение v_reinterpret_as_u32(v1)
```

<a id="sym-705321"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 789 · function

```
void cv::v_mul_expand(const v_uint32x16 & a,const v_uint32x16 & b,v_uint64x8 & c,v_uint64x8 & d)
```

AST · строки 789–794

```
792 Вызывает v_zip(v_uint64x8(_mm512_mul_epu32(a.val, b.val)), v_uint64x8(_mm512_mul_epu32(_mm512_srli_epi64(a.val, 32), _mm512_srli_epi64(b.val, 32))), c, d)
```

<a id="sym-705322"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 796 · function

```
void cv::v_mul_expand(const v_int32x16 & a,const v_int32x16 & b,v_int64x8 & c,v_int64x8 & d)
```

AST · строки 796–801

```
799 Вызывает v_zip(v_int64x8(_mm512_mul_epi32(a.val, b.val)), v_int64x8(_mm512_mul_epi32(_mm512_srli_epi64(a.val, 32), _mm512_srli_epi64(b.val, 32))), c, d)
```

<a id="sym-705323"></a>

## cv::OPENCV_HAL_IMPL_AVX512_SHIFT_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 826 · function

```
cv::OPENCV_HAL_IMPL_AVX512_SHIFT_OP(v_uint16x32,v_int16x32,epi16)
```

Границы Ctags · строки 826–904

```
904 Возвращает v_float32x16(_mm512_castsi512_ps(_mm512_maskz_set1_epi32(_mm512_cmp_ps_mask(a.val, a.val, _CMP_ORD_Q), (int)-1)))
```

<a id="sym-705324"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 905 · function

```
v_float64x8 cv::v_not_nan(const v_float64x8 & a)
```

AST · строки 905–906

```
906 Возвращает v_float64x8(_mm512_castsi512_pd(_mm512_maskz_set1_epi64(_mm512_cmp_pd_mask(a.val, a.val, _CMP_ORD_Q), (int64)-1)))
```

<a id="sym-705325"></a>

## cv::__anon4a9997a20c11::_v_rotate_right::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 933 · function

```
v_int8x64 cv::__anon4a9997a20c11::_v_rotate_right::eval(const v_int8x64 &,const v_int8x64 &)
```

Возвращает результат v_int8x64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 933–933

```
933 Возвращает v_int8x64()
```

<a id="sym-705326"></a>

## cv::__anon4a9997a20c11::_v_rotate_right::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 935 · function

```
v_int8x64 cv::__anon4a9997a20c11::_v_rotate_right::eval(const v_int8x64 & a,const v_int8x64 & b)
```

AST · строки 935–939

```
937 Возвращает v_int8x64(_mm512_or_si512(_mm512_srli_epi32(_mm512_alignr_epi32(b.val, a.val, imm32 ), imm4 *8), _mm512_slli_epi32(_mm512_alignr_epi32(b.val, a.val, imm32 + 1), (4-imm4)*8)))
```

<a id="sym-705327"></a>

## cv::__anon4a9997a20c11::_v_rotate_right::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 941 · function

```
v_int8x64 cv::__anon4a9997a20c11::_v_rotate_right::eval(const v_int8x64 & a,const v_int8x64 & b)
```

AST · строки 941–945

```
943 Возвращает v_int8x64(_mm512_or_si512(_mm512_srli_epi32(_mm512_alignr_epi32(b.val, a.val, 15), imm4 *8), _mm512_slli_epi32( b.val, (4-imm4)*8)))
```

<a id="sym-705328"></a>

## cv::__anon4a9997a20c11::_v_rotate_right::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 947 · function

```
v_int8x64 cv::__anon4a9997a20c11::_v_rotate_right::eval(const v_int8x64 &,const v_int8x64 & b)
```

AST · строки 947–951

```
949 Возвращает v_int8x64(_mm512_or_si512(_mm512_srli_epi32(_mm512_alignr_epi32(_mm512_setzero_si512(), b.val, imm32 - 16), imm4 *8), _mm512_slli_epi32(_mm512_alignr_epi32(_mm512_setzero_si512(), b.val, imm32 - 15), (4-imm4)*8)))
```

<a id="sym-705329"></a>

## cv::__anon4a9997a20c11::_v_rotate_right::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 953 · function

```
v_int8x64 cv::__anon4a9997a20c11::_v_rotate_right::eval(const v_int8x64 &,const v_int8x64 & b)
```

AST · строки 953–954

```
954 Возвращает v_int8x64(_mm512_srli_epi32(_mm512_alignr_epi32(_mm512_setzero_si512(), b.val, 15), imm4*8))
```

<a id="sym-705330"></a>

## cv::__anon4a9997a20c11::_v_rotate_right::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 956 · function

```
v_int8x64 cv::__anon4a9997a20c11::_v_rotate_right::eval(const v_int8x64 & a,const v_int8x64 & b)
```

AST · строки 956–957

```
957 Возвращает v_int8x64(_mm512_alignr_epi32(b.val, a.val, imm32))
```

<a id="sym-705331"></a>

## cv::__anon4a9997a20c11::_v_rotate_right::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 959 · function

```
v_int8x64 cv::__anon4a9997a20c11::_v_rotate_right::eval(const v_int8x64 & a,const v_int8x64 &)
```

AST · строки 959–959

```
959 Возвращает a
```

<a id="sym-705332"></a>

## cv::__anon4a9997a20c11::_v_rotate_right::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 961 · function

```
v_int8x64 cv::__anon4a9997a20c11::_v_rotate_right::eval(const v_int8x64 &,const v_int8x64 & b)
```

AST · строки 961–962

```
962 Возвращает v_int8x64(_mm512_alignr_epi32(_mm512_setzero_si512(), b.val, imm32 - 16))
```

<a id="sym-705333"></a>

## cv::__anon4a9997a20c11::_v_rotate_right::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 964 · function

```
v_int8x64 cv::__anon4a9997a20c11::_v_rotate_right::eval(const v_int8x64 &,const v_int8x64 & b)
```

AST · строки 964–964

```
964 Возвращает b
```

<a id="sym-705334"></a>

## cv::__anon4a9997a20c11::_v_rotate_right::eval

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 966 · function

```
v_int8x64 cv::__anon4a9997a20c11::_v_rotate_right::eval(const v_int8x64 &,const v_int8x64 &)
```

Возвращает результат v_int8x64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–966

```
966 Возвращает v_int8x64()
```

<a id="sym-705335"></a>

## cv::v_rotate_right

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 968 · function

```
v_int8x64 cv::v_rotate_right(const v_int8x64 & a,const v_int8x64 & b)
```

AST с фрагментами · строки 968–984

```
970 Фрагмент с неоднозначным синтаксисом — return imm >= 128 ? v_int8x64() :
971 Ветка препроцессора — #if CV_AVX_512VBMI
972   Вызывает v_int8x64(_mm512_permutex2var_epi8(a.val, _v512_set_epu8(0x3f + imm, 0x3e + imm, 0x3d + imm, 0x3c + imm, 0x3b + imm, 0x3a + imm, 0x39 + imm, 0x38 + imm, 0x37 + imm, 0x36 + imm, 0x35 + imm, 0x34 + imm, 0x33 + imm, 0x32 + imm, 0x31 + imm, 0x30 + imm, 0x2f + imm, 0x2e + imm, 0x2d + imm, 0x2c + imm, 0x2b + imm, 0x2a + imm, 0x29 + imm, 0x28 + imm, 0x27 + imm, 0x26 + imm, 0x25 + imm, 0x24 + imm, 0x23 + imm, 0x22 + imm, 0x21 + imm, 0x20 + imm, 0x1f + imm, 0x1e + imm, 0x1d + imm, 0x1c + imm, 0x1b + imm, 0x1a + imm, 0x19 + imm, 0x18 + imm, 0x17 + imm, 0x16 + imm, 0x15 + imm, 0x14 + imm, 0x13 + imm, 0x12 + imm, 0x11 + imm, 0x10 + imm, 0x0f + imm, 0x0e + imm, 0x0d + imm, 0x0c + imm, 0x0b + imm, 0x0a + imm, 0x09 + imm, 0x08 + imm, 0x07 + imm, 0x06 + imm, 0x05 + imm, 0x04 + imm, 0x03 + imm, 0x02 + imm, 0x01 + imm, 0x00 + imm), b.val))
981   Ветка препроцессора — #else
982     Вызывает _v_rotate_right<imm%4!=0, imm%4, (imm/4 > 15), imm/4>::eval(a, b)
```

<a id="sym-705336"></a>

## cv::v_rotate_left

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 986 · function

```
v_int8x64 cv::v_rotate_left(const v_int8x64 & a,const v_int8x64 & b)
```

AST · строки 986–1004

```
988 Если (imm == 0)
988   Возвращает a
989 Если (imm == 64)
989   Возвращает b
990 Если (imm >= 128)
990   Возвращает v_int8x64()
991 Ветка препроцессора — #if CV_AVX_512VBMI
992   Возвращает v_int8x64(_mm512_permutex2var_epi8(b.val, _v512_set_epi8(0x7f - imm,0x7e - imm,0x7d - imm,0x7c - imm,0x7b - imm,0x7a - imm,0x79 - imm,0x78 - imm, 0x77 - imm,0x76 - imm,0x75 - imm,0x74 - imm,0x73 - imm,0x72 - imm,0x71 - imm,0x70 - imm, 0x6f - imm,0x6e - imm,0x6d - imm,0x6c - imm,0x6b - imm,0x6a - imm,0x69 - imm,0x68 - imm, 0x67 - imm,0x66 - imm,0x65 - imm,0x64 - imm,0x63 - imm,0x62 - imm,0x61 - imm,0x60 - imm, 0x5f - imm,0x5e - imm,0x5d - imm,0x5c - imm,0x5b - imm,0x5a - imm,0x59 - imm,0x58 - imm, 0x57 - imm,0x56 - imm,0x55 - imm,0x54 - imm,0x53 - imm,0x52 - imm,0x51 - imm,0x50 - imm, 0x4f - imm,0x4e - imm,0x4d - imm,0x4c - imm,0x4b - imm,0x4a - imm,0x49 - imm,0x48 - imm, 0x47 - imm,0x46 - imm,0x45 - imm,0x44 - imm,0x43 - imm,0x42 - imm,0x41 - imm,0x40 - imm), a.val))
1001   Ветка препроцессора — #else
1002     Возвращает imm < 64 ? v_rotate_right<64 - imm>(b, a) : v_rotate_right<128 - imm>(v512_setzero_s8(), b)
```

<a id="sym-705337"></a>

## cv::v_rotate_right

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1006 · function

```
v_int8x64 cv::v_rotate_right(const v_int8x64 & a)
```

AST · строки 1006–1023

```
1008 Если (imm == 0)
1008   Возвращает a
1009 Если (imm >= 64)
1009   Возвращает v_int8x64()
1010 Ветка препроцессора — #if CV_AVX_512VBMI
1011   Возвращает v_int8x64(_mm512_maskz_permutexvar_epi8(0xFFFFFFFFFFFFFFFF >> imm, _v512_set_epu8(0x3f + imm,0x3e + imm,0x3d + imm,0x3c + imm,0x3b + imm,0x3a + imm,0x39 + imm,0x38 + imm, 0x37 + imm,0x36 + imm,0x35 + imm,0x34 + imm,0x33 + imm,0x32 + imm,0x31 + imm,0x30 + imm, 0x2f + imm,0x2e + imm,0x2d + imm,0x2c + imm,0x2b + imm,0x2a + imm,0x29 + imm,0x28 + imm, 0x27 + imm,0x26 + imm,0x25 + imm,0x24 + imm,0x23 + imm,0x22 + imm,0x21 + imm,0x20 + imm, 0x1f + imm,0x1e + imm,0x1d + imm,0x1c + imm,0x1b + imm,0x1a + imm,0x19 + imm,0x18 + imm, 0x17 + imm,0x16 + imm,0x15 + imm,0x14 + imm,0x13 + imm,0x12 + imm,0x11 + imm,0x10 + imm, 0x0f + imm,0x0e + imm,0x0d + imm,0x0c + imm,0x0b + imm,0x0a + imm,0x09 + imm,0x08 + imm, 0x07 + imm,0x06 + imm,0x05 + imm,0x04 + imm,0x03 + imm,0x02 + imm,0x01 + imm,0x00 + imm), a.val))
1020   Ветка препроцессора — #else
1021     Возвращает v_rotate_right<imm>(a, v512_setzero_s8())
```

<a id="sym-705338"></a>

## cv::v_rotate_left

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1025 · function

```
v_int8x64 cv::v_rotate_left(const v_int8x64 & a)
```

AST · строки 1025–1042

```
1027 Если (imm == 0)
1027   Возвращает a
1028 Если (imm >= 64)
1028   Возвращает v_int8x64()
1029 Ветка препроцессора — #if CV_AVX_512VBMI
1030   Возвращает v_int8x64(_mm512_maskz_permutexvar_epi8(0xFFFFFFFFFFFFFFFF << imm, _v512_set_epi8(0x3f - imm,0x3e - imm,0x3d - imm,0x3c - imm,0x3b - imm,0x3a - imm,0x39 - imm,0x38 - imm, 0x37 - imm,0x36 - imm,0x35 - imm,0x34 - imm,0x33 - imm,0x32 - imm,0x31 - imm,0x30 - imm, 0x2f - imm,0x2e - imm,0x2d - imm,0x2c - imm,0x2b - imm,0x2a - imm,0x29 - imm,0x28 - imm, 0x27 - imm,0x26 - imm,0x25 - imm,0x24 - imm,0x23 - imm,0x22 - imm,0x21 - imm,0x20 - imm, 0x1f - imm,0x1e - imm,0x1d - imm,0x1c - imm,0x1b - imm,0x1a - imm,0x19 - imm,0x18 - imm, 0x17 - imm,0x16 - imm,0x15 - imm,0x14 - imm,0x13 - imm,0x12 - imm,0x11 - imm,0x10 - imm, 0x0f - imm,0x0e - imm,0x0d - imm,0x0c - imm,0x0b - imm,0x0a - imm,0x09 - imm,0x08 - imm, 0x07 - imm,0x06 - imm,0x05 - imm,0x04 - imm,0x03 - imm,0x02 - imm,0x01 - imm,0x00 - imm), a.val))
1039   Ветка препроцессора — #else
1040     Возвращает v_rotate_right<64 - imm>(v512_setzero_s8(), a)
```

<a id="sym-705339"></a>

## cv::OPENCV_HAL_IMPL_AVX512_ROTATE_PM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1090 · function

```
cv::OPENCV_HAL_IMPL_AVX512_ROTATE_PM(v_uint8x64,u8)
```

Границы Ctags · строки 1090–1120

```
1103 Ветка препроцессора — #if CV_AVX_512VBMI
1104   Объявляет — static const __m512i perm = _mm512_set_epi32( 0x00010203, 0x04050607, 0x08090a0b, 0x0c0d0e0f, 0x10111213, 0x14151617, 0x18191a1b, 0x1c1d1e1f, 0x20212223, 0x24252627, 0x28292a2b, 0x2c2d2e2f, 0x30313233, 0x34353637, 0x38393a3b, 0x3c3d3e3f);
1109   Возвращает v_uint8x64(_mm512_permutexvar_epi8(perm, a.val))
1110   Ветка препроцессора — #else
1111     Объявляет — static const __m512i shuf = _mm512_set_epi32( 0x00010203, 0x04050607, 0x08090a0b, 0x0c0d0e0f, 0x00010203, 0x04050607, 0x08090a0b, 0x0c0d0e0f, 0x00010203, 0x04050607, 0x08090a0b, 0x0c0d0e0f, 0x00010203, 0x04050607, 0x08090a0b, 0x0c0d0e0f);
1116     Объявляет — static const __m512i perm = _mm512_set_epi64(1, 0, 3, 2, 5, 4, 7, 6);
1117     Объявляет — __m512i vec = _mm512_shuffle_epi8(a.val, shuf);
1118     Возвращает v_uint8x64(_mm512_permutexvar_epi64(perm, vec))
```

<a id="sym-705340"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1122 · function

```
v_int8x64 cv::v_reverse(const v_int8x64 & a)
```

AST · строки 1122–1123

```
1123 Возвращает v_reinterpret_as_s8(v_reverse(v_reinterpret_as_u8(a)))
```

<a id="sym-705341"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1125 · function

```
v_uint16x32 cv::v_reverse(const v_uint16x32 & a)
```

AST · строки 1125–1144

```
1127 Ветка препроцессора — #if CV_AVX_512VBMI
1128   Объявляет — static const __m512i perm = _mm512_set_epi32( 0x00000001, 0x00020003, 0x00040005, 0x00060007, 0x00080009, 0x000a000b, 0x000c000d, 0x000e000f, 0x00100011, 0x00120013, 0x00140015, 0x00160017, 0x00180019, 0x001a001b, 0x001c001d, 0x001e001f);
1133   Возвращает v_uint16x32(_mm512_permutexvar_epi16(perm, a.val))
1134   Ветка препроцессора — #else
1135     Объявляет — static const __m512i shuf = _mm512_set_epi32( 0x01000302, 0x05040706, 0x09080b0a, 0x0d0c0f0e, 0x01000302, 0x05040706, 0x09080b0a, 0x0d0c0f0e, 0x01000302, 0x05040706, 0x09080b0a, 0x0d0c0f0e, 0x01000302, 0x05040706, 0x09080b0a, 0x0d0c0f0e);
1140     Объявляет — static const __m512i perm = _mm512_set_epi64(1, 0, 3, 2, 5, 4, 7, 6);
1141     Объявляет — __m512i vec = _mm512_shuffle_epi8(a.val, shuf);
1142     Возвращает v_uint16x32(_mm512_permutexvar_epi64(perm, vec))
```

<a id="sym-705342"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1146 · function

```
v_int16x32 cv::v_reverse(const v_int16x32 & a)
```

AST · строки 1146–1147

```
1147 Возвращает v_reinterpret_as_s16(v_reverse(v_reinterpret_as_u16(a)))
```

<a id="sym-705343"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1149 · function

```
v_uint32x16 cv::v_reverse(const v_uint32x16 & a)
```

AST · строки 1149–1153

```
1151 Объявляет — static const __m512i perm = _mm512_set_epi32(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13,14, 15);
1152 Возвращает v_uint32x16(_mm512_permutexvar_epi32(perm, a.val))
```

<a id="sym-705344"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1155 · function

```
v_int32x16 cv::v_reverse(const v_int32x16 & a)
```

AST · строки 1155–1156

```
1156 Возвращает v_reinterpret_as_s32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-705345"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1158 · function

```
v_float32x16 cv::v_reverse(const v_float32x16 & a)
```

AST · строки 1158–1159

```
1159 Возвращает v_reinterpret_as_f32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-705346"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1161 · function

```
v_uint64x8 cv::v_reverse(const v_uint64x8 & a)
```

AST · строки 1161–1165

```
1163 Объявляет — static const __m512i perm = _mm512_set_epi64(0, 1, 2, 3, 4, 5, 6, 7);
1164 Возвращает v_uint64x8(_mm512_permutexvar_epi64(perm, a.val))
```

<a id="sym-705347"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1167 · function

```
v_int64x8 cv::v_reverse(const v_int64x8 & a)
```

AST · строки 1167–1168

```
1168 Возвращает v_reinterpret_as_s64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-705348"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1170 · function

```
v_float64x8 cv::v_reverse(const v_float64x8 & a)
```

AST · строки 1170–1171

```
1171 Возвращает v_reinterpret_as_f64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-705349"></a>

## cv::OPENCV_HAL_IMPL_AVX512_REDUCE_8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1183 · function

```
cv::OPENCV_HAL_IMPL_AVX512_REDUCE_8(uint64,min,v_uint64x8,min_epu64,min)
```

Границы Ctags · строки 1183–1228

```
1224 Объявляет — __m256 half = _mm256_add_ps(_v512_extract_low(a.val), _v512_extract_high(a.val));
1225 Объявляет — __m128 quarter = _mm_add_ps(_mm256_castps256_ps128(half), _mm256_extractf128_ps(half, 1));
1226 Записывает в quarter значение _mm_hadd_ps(quarter, quarter)
1227 Возвращает _mm_cvtss_f32(_mm_hadd_ps(quarter, quarter))
```

<a id="sym-705350"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1229 · function

```
int cv::v_reduce_sum(const v_int32x16 & a)
```

AST · строки 1229–1235

```
1231 Объявляет — __m256i half = _mm256_add_epi32(_v512_extract_low(a.val), _v512_extract_high(a.val));
1232 Объявляет — __m128i quarter = _mm_add_epi32(_mm256_castsi256_si128(half), _mm256_extracti128_si256(half, 1));
1233 Записывает в quarter значение _mm_hadd_epi32(quarter, quarter)
1234 Возвращает _mm_cvtsi128_si32(_mm_hadd_epi32(quarter, quarter))
```

<a id="sym-705351"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1236 · function

```
uint cv::v_reduce_sum(const v_uint32x16 & a)
```

AST · строки 1236–1237

```
1237 Возвращает (uint)v_reduce_sum(v_reinterpret_as_s32(a))
```

<a id="sym-705352"></a>

## cv::OPENCV_HAL_IMPL_AVX512_REDUCE_32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1247 · function

```
cv::OPENCV_HAL_IMPL_AVX512_REDUCE_32(ushort,min,v_uint16x32,min_epu16)
```

Границы Ctags · строки 1247–1253

```
1253 Возвращает v_reduce_sum(v_expand_low(a) + v_expand_high(a))
```

<a id="sym-705353"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1254 · function

```
uint cv::v_reduce_sum(const v_uint16x32 & a)
```

AST · строки 1254–1255

```
1255 Возвращает v_reduce_sum(v_expand_low(a) + v_expand_high(a))
```

<a id="sym-705354"></a>

## cv::OPENCV_HAL_IMPL_AVX512_REDUCE_64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1266 · function

```
cv::OPENCV_HAL_IMPL_AVX512_REDUCE_64(uchar,min,v_uint8x64,min_epu8)
```

Границы Ctags · строки 1266–1291

```
1286 Объявляет — __m256 abl = _mm256_hadd_ps(_v512_extract_low(a.val), _v512_extract_low(b.val));
1287 Объявляет — __m256 abh = _mm256_hadd_ps(_v512_extract_high(a.val), _v512_extract_high(b.val));
1288 Объявляет — __m256 cdl = _mm256_hadd_ps(_v512_extract_low(c.val), _v512_extract_low(d.val));
1289 Объявляет — __m256 cdh = _mm256_hadd_ps(_v512_extract_high(c.val), _v512_extract_high(d.val));
1290 Возвращает v_float32x16(_v512_combine(_mm256_hadd_ps(abl, cdl), _mm256_hadd_ps(abh, cdh)))
```

<a id="sym-705355"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1293 · function

```
unsigned cv::v_reduce_sad(const v_uint8x64 & a,const v_uint8x64 & b)
```

AST · строки 1293–1299

```
1295 Объявляет — __m512i val = _mm512_sad_epu8(a.val, b.val);
1296 Объявляет — __m256i half = _mm256_add_epi32(_v512_extract_low(val), _v512_extract_high(val));
1297 Объявляет — __m128i quarter = _mm_add_epi32(_mm256_castsi256_si128(half), _mm256_extracti128_si256(half, 1));
1298 Возвращает (unsigned)_mm_cvtsi128_si32(_mm_add_epi32(quarter, _mm_unpackhi_epi64(quarter, quarter)))
```

<a id="sym-705356"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1300 · function

```
unsigned cv::v_reduce_sad(const v_int8x64 & a,const v_int8x64 & b)
```

AST · строки 1300–1307

```
1302 Объявляет — __m512i val = _mm512_set1_epi8(-128);
1303 Записывает в val значение _mm512_sad_epu8(_mm512_add_epi8(a.val, val), _mm512_add_epi8(b.val, val))
1304 Объявляет — __m256i half = _mm256_add_epi32(_v512_extract_low(val), _v512_extract_high(val));
1305 Объявляет — __m128i quarter = _mm_add_epi32(_mm256_castsi256_si128(half), _mm256_extracti128_si256(half, 1));
1306 Возвращает (unsigned)_mm_cvtsi128_si32(_mm_add_epi32(quarter, _mm_unpackhi_epi64(quarter, quarter)))
```

<a id="sym-705357"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1308 · function

```
unsigned cv::v_reduce_sad(const v_uint16x32 & a,const v_uint16x32 & b)
```

AST · строки 1308–1309

```
1309 Возвращает v_reduce_sum(v_add_wrap(a - b, b - a))
```

<a id="sym-705358"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1310 · function

```
unsigned cv::v_reduce_sad(const v_int16x32 & a,const v_int16x32 & b)
```

AST · строки 1310–1311

```
1311 Возвращает v_reduce_sum(v_reinterpret_as_u16(v_sub_wrap(v_max(a, b), v_min(a, b))))
```

<a id="sym-705359"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1312 · function

```
unsigned cv::v_reduce_sad(const v_uint32x16 & a,const v_uint32x16 & b)
```

AST · строки 1312–1313

```
1313 Возвращает v_reduce_sum(v_max(a, b) - v_min(a, b))
```

<a id="sym-705360"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1314 · function

```
unsigned cv::v_reduce_sad(const v_int32x16 & a,const v_int32x16 & b)
```

AST · строки 1314–1315

```
1315 Возвращает v_reduce_sum(v_reinterpret_as_u32(v_max(a, b) - v_min(a, b)))
```

<a id="sym-705361"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1316 · function

```
float cv::v_reduce_sad(const v_float32x16 & a,const v_float32x16 & b)
```

AST · строки 1316–1317

```
1317 Возвращает v_reduce_sum((a - b) & v_float32x16(_mm512_castsi512_ps(_mm512_set1_epi32(0x7fffffff))))
```

<a id="sym-705362"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1318 · function

```
double cv::v_reduce_sad(const v_float64x8 & a,const v_float64x8 & b)
```

AST · строки 1318–1319

```
1319 Возвращает v_reduce_sum((a - b) & v_float64x8(_mm512_castsi512_pd(_mm512_set1_epi64(0x7fffffffffffffff))))
```

<a id="sym-705363"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1322 · function

```
v_uint8x64 cv::v_popcount(const v_int8x64 & a)
```

AST · строки 1322–1343

```
1324 Ветка препроцессора — #if CV_AVX_512BITALG
1325   Возвращает v_uint8x64(_mm512_popcnt_epi8(a.val))
1326   Ветка препроцессора — #elif CV_AVX_512VBMI
1327     Объявляет — __m512i _popcnt_table0 = _v512_set_epu8(7, 6, 6, 5, 6, 5, 5, 4, 6, 5, 5, 4, 5, 4, 4, 3, 5, 4, 4, 3, 4, 3, 3, 2, 4, 3, 3, 2, 3, 2, 2, 1, 5, 4, 4, 3, 4, 3, 3, 2, 4, 3, 3, 2, 3, 2, 2, 1, 4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0);
1331     Объявляет — __m512i _popcnt_table1 = _v512_set_epu8(7, 6, 6, 5, 6, 5, 5, 4, 6, 5, 5, 4, 5, 4, 4, 3, 6, 5, 5, 4, 5, 4, 4, 3, 5, 4, 4, 3, 4, 3, 3, 2, 6, 5, 5, 4, 5, 4, 4, 3, 5, 4, 4, 3, 4, 3, 3, 2, 5, 4, 4, 3, 4, 3, 3, 2, 4, 3, 3, 2, 3, 2, 2, 1);
1335     Возвращает v_uint8x64(_mm512_sub_epi8(_mm512_permutex2var_epi8(_popcnt_table0, a.val, _popcnt_table1), _mm512_movm_epi8(_mm512_movepi8_mask(a.val))))
1336     Ветка препроцессора — #else
1337       Объявляет — __m512i _popcnt_table = _mm512_set4_epi32(0x04030302, 0x03020201, 0x03020201, 0x02010100);
1338       Объявляет — __m512i _popcnt_mask = _mm512_set1_epi8(0x0F);
1340       Возвращает v_uint8x64(_mm512_add_epi8(_mm512_shuffle_epi8(_popcnt_table, _mm512_and_si512( a.val, _popcnt_mask)), _mm512_shuffle_epi8(_popcnt_table, _mm512_and_si512(_mm512_srli_epi16(a.val, 4), _popcnt_mask))))
```

<a id="sym-705364"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1344 · function

```
v_uint16x32 cv::v_popcount(const v_int16x32 & a)
```

AST · строки 1344–1357

```
1346 Ветка препроцессора — #if CV_AVX_512BITALG
1347   Возвращает v_uint16x32(_mm512_popcnt_epi16(a.val))
1348   Ветка препроцессора — #elif CV_AVX_512VPOPCNTDQ
1349     Объявляет — __m512i zero = _mm512_setzero_si512();
1350     Возвращает v_uint16x32(_mm512_packs_epi32(_mm512_popcnt_epi32(_mm512_unpacklo_epi16(a.val, zero)), _mm512_popcnt_epi32(_mm512_unpackhi_epi16(a.val, zero))))
1352     Ветка препроцессора — #else
1353       Объявляет — v_uint8x64 p = v_popcount(v_reinterpret_as_s8(a));
1354       Обновляет p операцией += с v_rotate_right<1>(p)
1355       Возвращает v_reinterpret_as_u16(p) & v512_setall_u16(0x00ff)
```

<a id="sym-705365"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1358 · function

```
v_uint32x16 cv::v_popcount(const v_int32x16 & a)
```

AST · строки 1358–1368

```
1360 Ветка препроцессора — #if CV_AVX_512VPOPCNTDQ
1361   Возвращает v_uint32x16(_mm512_popcnt_epi32(a.val))
1362   Ветка препроцессора — #else
1363     Объявляет — v_uint8x64 p = v_popcount(v_reinterpret_as_s8(a));
1364     Обновляет p операцией += с v_rotate_right<1>(p)
1365     Обновляет p операцией += с v_rotate_right<2>(p)
1366     Возвращает v_reinterpret_as_u32(p) & v512_setall_u32(0x000000ff)
```

<a id="sym-705366"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1369 · function

```
v_uint64x8 cv::v_popcount(const v_int64x8 & a)
```

AST · строки 1369–1376

```
1371 Ветка препроцессора — #if CV_AVX_512VPOPCNTDQ
1372   Возвращает v_uint64x8(_mm512_popcnt_epi64(a.val))
1373   Ветка препроцессора — #else
1374     Возвращает v_uint64x8(_mm512_sad_epu8(v_popcount(v_reinterpret_as_s8(a)).val, _mm512_setzero_si512()))
```

<a id="sym-705367"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1379 · function

```
v_uint8x64 cv::v_popcount(const v_uint8x64 & a)
```

AST · строки 1379–1379

```
1379 Возвращает v_popcount(v_reinterpret_as_s8 (a))
```

<a id="sym-705368"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1380 · function

```
v_uint16x32 cv::v_popcount(const v_uint16x32 & a)
```

AST · строки 1380–1380

```
1380 Возвращает v_popcount(v_reinterpret_as_s16(a))
```

<a id="sym-705369"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1381 · function

```
v_uint32x16 cv::v_popcount(const v_uint32x16 & a)
```

AST · строки 1381–1381

```
1381 Возвращает v_popcount(v_reinterpret_as_s32(a))
```

<a id="sym-705370"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1382 · function

```
v_uint64x8 cv::v_popcount(const v_uint64x8 & a)
```

AST · строки 1382–1382

```
1382 Возвращает v_popcount(v_reinterpret_as_s64(a))
```

<a id="sym-705371"></a>

## cv::OPENCV_HAL_IMPL_AVX512_MULADD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1410 · function

```
cv::OPENCV_HAL_IMPL_AVX512_MULADD(v_float32x16,ps)
```

Границы Ctags · строки 1410–1416

```
1416 Возвращает a * b + c
```

<a id="sym-705372"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1417 · function

```
v_int32x16 cv::v_muladd(const v_int32x16 & a,const v_int32x16 & b,const v_int32x16 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1417–1418

```
1418 Возвращает v_fma(a, b, c)
```

<a id="sym-705373"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1420 · function

```
v_float32x16 cv::v_invsqrt(const v_float32x16 & x)
```

AST · строки 1420–1430

```
1422 Ветка препроцессора — #if CV_AVX_512ER
1423   Возвращает v_float32x16(_mm512_rsqrt28_ps(x.val))
1424   Ветка препроцессора — #else
1425     Объявляет — v_float32x16 half = x * v512_setall_f32(0.5);
1426     Объявляет — v_float32x16 t = v_float32x16(_mm512_rsqrt14_ps(x.val));
1427     Обновляет t операцией *= с v512_setall_f32(1.5) - ((t * t) * half)
1428     Возвращает t
```

<a id="sym-705374"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1432 · function

```
v_float64x8 cv::v_invsqrt(const v_float64x8 & x)
```

AST · строки 1432–1444

```
1434 Ветка препроцессора — #if CV_AVX_512ER
1435   Возвращает v_float64x8(_mm512_rsqrt28_pd(x.val))
1436   Ветка препроцессора — #else
1437     Возвращает v512_setall_f64(1.) / v_sqrt(x)
```

<a id="sym-705375"></a>

## cv::OPENCV_HAL_IMPL_AVX512_ABS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1451 · function

```
cv::OPENCV_HAL_IMPL_AVX512_ABS(v_int8x64,v_uint8x64,epi8)
```

Границы Ctags · строки 1451–1465

```
1458 Ветка препроцессора — #ifdef _mm512_abs_pd
1459   Возвращает v_float32x16(_mm512_abs_ps(x.val))
1460   Ветка препроцессора — #else
1461     Возвращает v_float32x16(_mm512_castsi512_ps(_mm512_and_si512(_mm512_castps_si512(x.val), _v512_set_epu64(0x7FFFFFFF7FFFFFFF, 0x7FFFFFFF7FFFFFFF, 0x7FFFFFFF7FFFFFFF, 0x7FFFFFFF7FFFFFFF, 0x7FFFFFFF7FFFFFFF, 0x7FFFFFFF7FFFFFFF, 0x7FFFFFFF7FFFFFFF, 0x7FFFFFFF7FFFFFFF))))
```

<a id="sym-705376"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1467 · function

```
v_float64x8 cv::v_abs(const v_float64x8 & x)
```

AST · строки 1467–1481

```
1469 Ветка препроцессора — #ifdef _mm512_abs_pd
1470   Ветка препроцессора — #if defined __GNUC__ && (__GNUC__ < 7 || (__GNUC__ == 7 && __GNUC_MINOR__ <= 3) || (__GNUC__ == 8 && __GNUC_MINOR__ <= 2))
1472     Возвращает v_float64x8(_mm512_abs_pd(_mm512_castpd_ps(x.val)))
1473     Ветка препроцессора — #else
1474       Возвращает v_float64x8(_mm512_abs_pd(x.val))
1476   Ветка препроцессора — #else
1477     Возвращает v_float64x8(_mm512_castsi512_pd(_mm512_and_si512(_mm512_castpd_si512(x.val), _v512_set_epu64(0x7FFFFFFFFFFFFFFF, 0x7FFFFFFFFFFFFFFF, 0x7FFFFFFFFFFFFFFF, 0x7FFFFFFFFFFFFFFF, 0x7FFFFFFFFFFFFFFF, 0x7FFFFFFFFFFFFFFF, 0x7FFFFFFFFFFFFFFF, 0x7FFFFFFFFFFFFFFF))))
```

<a id="sym-705377"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1484 · function

```
v_uint8x64 cv::v_absdiff(const v_uint8x64 & a,const v_uint8x64 & b)
```

Возвращает результат v_add_wrap с аргументами a - b, b - a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1484–1485

```
1485 Возвращает v_add_wrap(a - b, b - a)
```

<a id="sym-705378"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1486 · function

```
v_uint16x32 cv::v_absdiff(const v_uint16x32 & a,const v_uint16x32 & b)
```

Возвращает результат v_add_wrap с аргументами a - b, b - a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1486–1487

```
1487 Возвращает v_add_wrap(a - b, b - a)
```

<a id="sym-705379"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1488 · function

```
v_uint32x16 cv::v_absdiff(const v_uint32x16 & a,const v_uint32x16 & b)
```

AST · строки 1488–1489

```
1489 Возвращает v_max(a, b) - v_min(a, b)
```

<a id="sym-705380"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1491 · function

```
v_uint8x64 cv::v_absdiff(const v_int8x64 & a,const v_int8x64 & b)
```

AST · строки 1491–1496

```
1493 Объявляет — v_int8x64 d = v_sub_wrap(a, b);
1494 Объявляет — v_int8x64 m = a < b;
1495 Возвращает v_reinterpret_as_u8(v_sub_wrap(d ^ m, m))
```

<a id="sym-705381"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1498 · function

```
v_uint16x32 cv::v_absdiff(const v_int16x32 & a,const v_int16x32 & b)
```

AST · строки 1498–1499

```
1499 Возвращает v_reinterpret_as_u16(v_sub_wrap(v_max(a, b), v_min(a, b)))
```

<a id="sym-705382"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1501 · function

```
v_uint32x16 cv::v_absdiff(const v_int32x16 & a,const v_int32x16 & b)
```

AST · строки 1501–1506

```
1503 Объявляет — v_int32x16 d = a - b;
1504 Объявляет — v_int32x16 m = a < b;
1505 Возвращает v_reinterpret_as_u32((d ^ m) - m)
```

<a id="sym-705383"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1508 · function

```
v_float32x16 cv::v_absdiff(const v_float32x16 & a,const v_float32x16 & b)
```

Возвращает результат v_abs с аргументами a - b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1508–1509

```
1509 Возвращает v_abs(a - b)
```

<a id="sym-705384"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1511 · function

```
v_float64x8 cv::v_absdiff(const v_float64x8 & a,const v_float64x8 & b)
```

Возвращает результат v_abs с аргументами a - b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1511–1512

```
1512 Возвращает v_abs(a - b)
```

<a id="sym-705385"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1515 · function

```
v_int8x64 cv::v_absdiffs(const v_int8x64 & a,const v_int8x64 & b)
```

AST · строки 1515–1520

```
1517 Объявляет — v_int8x64 d = a - b;
1518 Объявляет — v_int8x64 m = a < b;
1519 Возвращает (d ^ m) - m
```

<a id="sym-705386"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1521 · function

```
v_int16x32 cv::v_absdiffs(const v_int16x32 & a,const v_int16x32 & b)
```

AST · строки 1521–1522

```
1522 Возвращает v_max(a, b) - v_min(a, b)
```

<a id="sym-705387"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1527 · function

```
v_int32x16 cv::v_round(const v_float32x16 & a)
```

AST · строки 1527–1528

```
1528 Возвращает v_int32x16(_mm512_cvtps_epi32(a.val))
```

<a id="sym-705388"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1530 · function

```
v_int32x16 cv::v_round(const v_float64x8 & a)
```

AST · строки 1530–1531

```
1531 Возвращает v_int32x16(_mm512_castsi256_si512(_mm512_cvtpd_epi32(a.val)))
```

<a id="sym-705389"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1533 · function

```
v_int32x16 cv::v_round(const v_float64x8 & a,const v_float64x8 & b)
```

AST · строки 1533–1534

```
1534 Возвращает v_int32x16(_v512_combine(_mm512_cvtpd_epi32(a.val), _mm512_cvtpd_epi32(b.val)))
```

<a id="sym-705390"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1536 · function

```
v_int32x16 cv::v_trunc(const v_float32x16 & a)
```

AST · строки 1536–1537

```
1537 Возвращает v_int32x16(_mm512_cvttps_epi32(a.val))
```

<a id="sym-705391"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1539 · function

```
v_int32x16 cv::v_trunc(const v_float64x8 & a)
```

AST · строки 1539–1540

```
1540 Возвращает v_int32x16(_mm512_castsi256_si512(_mm512_cvttpd_epi32(a.val)))
```

<a id="sym-705392"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1543 · function

```
v_int32x16 cv::v_floor(const v_float32x16 & a)
```

AST · строки 1543–1544

```
1544 Возвращает v_int32x16(_mm512_cvt_roundps_epi32(a.val, _MM_FROUND_TO_NEG_INF | _MM_FROUND_NO_EXC))
```

<a id="sym-705393"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1546 · function

```
v_int32x16 cv::v_floor(const v_float64x8 & a)
```

AST · строки 1546–1547

```
1547 Возвращает v_int32x16(_mm512_castsi256_si512(_mm512_cvt_roundpd_epi32(a.val, _MM_FROUND_TO_NEG_INF | _MM_FROUND_NO_EXC)))
```

<a id="sym-705394"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1549 · function

```
v_int32x16 cv::v_ceil(const v_float32x16 & a)
```

AST · строки 1549–1550

```
1550 Возвращает v_int32x16(_mm512_cvt_roundps_epi32(a.val, _MM_FROUND_TO_POS_INF | _MM_FROUND_NO_EXC))
```

<a id="sym-705395"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1552 · function

```
v_int32x16 cv::v_ceil(const v_float64x8 & a)
```

AST · строки 1552–1553

```
1553 Возвращает v_int32x16(_mm512_castsi256_si512(_mm512_cvt_roundpd_epi32(a.val, _MM_FROUND_TO_POS_INF | _MM_FROUND_NO_EXC)))
```

<a id="sym-705396"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1555 · function

```
v_int32x16 cv::v_floor(const v_float32x16 & a)
```

AST · строки 1555–1556

```
1556 Возвращает v_int32x16(_mm512_cvtps_epi32(_mm512_roundscale_ps(a.val, 1)))
```

<a id="sym-705397"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1558 · function

```
v_int32x16 cv::v_floor(const v_float64x8 & a)
```

AST · строки 1558–1559

```
1559 Возвращает v_int32x16(_mm512_castsi256_si512(_mm512_cvtpd_epi32(_mm512_roundscale_pd(a.val, 1))))
```

<a id="sym-705398"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1561 · function

```
v_int32x16 cv::v_ceil(const v_float32x16 & a)
```

AST · строки 1561–1562

```
1562 Возвращает v_int32x16(_mm512_cvtps_epi32(_mm512_roundscale_ps(a.val, 2)))
```

<a id="sym-705399"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1564 · function

```
v_int32x16 cv::v_ceil(const v_float64x8 & a)
```

AST · строки 1564–1565

```
1565 Возвращает v_int32x16(_mm512_castsi256_si512(_mm512_cvtpd_epi32(_mm512_roundscale_pd(a.val, 2))))
```

<a id="sym-705400"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1569 · function

```
v_float32x16 cv::v_cvt_f32(const v_int32x16 & a)
```

AST · строки 1569–1570

```
1570 Возвращает v_float32x16(_mm512_cvtepi32_ps(a.val))
```

<a id="sym-705401"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1572 · function

```
v_float32x16 cv::v_cvt_f32(const v_float64x8 & a)
```

AST · строки 1572–1573

```
1573 Возвращает v_float32x16(_mm512_cvtpd_pslo(a.val))
```

<a id="sym-705402"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1575 · function

```
v_float32x16 cv::v_cvt_f32(const v_float64x8 & a,const v_float64x8 & b)
```

AST · строки 1575–1576

```
1576 Возвращает v_float32x16(_v512_combine(_mm512_cvtpd_ps(a.val), _mm512_cvtpd_ps(b.val)))
```

<a id="sym-705403"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1578 · function

```
v_float64x8 cv::v_cvt_f64(const v_int32x16 & a)
```

AST · строки 1578–1579

```
1579 Возвращает v_float64x8(_mm512_cvtepi32_pd(_v512_extract_low(a.val)))
```

<a id="sym-705404"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1581 · function

```
v_float64x8 cv::v_cvt_f64_high(const v_int32x16 & a)
```

AST · строки 1581–1582

```
1582 Возвращает v_float64x8(_mm512_cvtepi32_pd(_v512_extract_high(a.val)))
```

<a id="sym-705405"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1584 · function

```
v_float64x8 cv::v_cvt_f64(const v_float32x16 & a)
```

AST · строки 1584–1585

```
1585 Возвращает v_float64x8(_mm512_cvtps_pd(_v512_extract_low(a.val)))
```

<a id="sym-705406"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1587 · function

```
v_float64x8 cv::v_cvt_f64_high(const v_float32x16 & a)
```

AST · строки 1587–1588

```
1588 Возвращает v_float64x8(_mm512_cvtps_pd(_v512_extract_high(a.val)))
```

<a id="sym-705407"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1591 · function

```
v_float64x8 cv::v_cvt_f64(const v_int64x8 & v)
```

AST · строки 1591–1614

```
1593 Ветка препроцессора — #if CV_AVX_512DQ
1594   Возвращает v_float64x8(_mm512_cvtepi64_pd(v.val))
1595   Ветка препроцессора — #else
1597     Объявляет — __m512i magic_i_lo = _mm512_set1_epi64(0x4330000000000000);
1598     Объявляет — __m512i magic_i_hi32 = _mm512_set1_epi64(0x4530000080000000);
1599     Объявляет — __m512i magic_i_all = _mm512_set1_epi64(0x4530000080100000);
1600     Объявляет — __m512d magic_d_all = _mm512_castsi512_pd(magic_i_all);
1603     Объявляет — __m512i v_lo = _mm512_mask_blend_epi32(0x5555, magic_i_lo, v.val);
1605     Объявляет — __m512i v_hi = _mm512_srli_epi64(v.val, 32);
1607     Записывает в v_hi значение _mm512_xor_si512(v_hi, magic_i_hi32)
1609     Объявляет — __m512d v_hi_dbl = _mm512_sub_pd(_mm512_castsi512_pd(v_hi), magic_d_all);
1611     Объявляет — __m512d result = _mm512_add_pd(v_hi_dbl, _mm512_castsi512_pd(v_lo));
1612     Возвращает v_float64x8(result)
```

<a id="sym-705408"></a>

## cv::v512_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1618 · function

```
v_int8x64 cv::v512_lut(const schar * tab,const int * idx)
```

AST · строки 1618–1625

```
1620 Объявляет — __m128i p0 = _mm512_cvtepi32_epi8(_mm512_i32gather_epi32(_mm512_loadu_si512((const __m512i*)idx ), (const int *)tab, 1));
1621 Объявляет — __m128i p1 = _mm512_cvtepi32_epi8(_mm512_i32gather_epi32(_mm512_loadu_si512((const __m512i*)idx + 1), (const int *)tab, 1));
1622 Объявляет — __m128i p2 = _mm512_cvtepi32_epi8(_mm512_i32gather_epi32(_mm512_loadu_si512((const __m512i*)idx + 2), (const int *)tab, 1));
1623 Объявляет — __m128i p3 = _mm512_cvtepi32_epi8(_mm512_i32gather_epi32(_mm512_loadu_si512((const __m512i*)idx + 3), (const int *)tab, 1));
1624 Возвращает v_int8x64(_mm512_inserti32x4(_mm512_inserti32x4(_mm512_inserti32x4(_mm512_castsi128_si512(p0), p1, 1), p2, 2), p3, 3))
```

<a id="sym-705409"></a>

## cv::v512_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1626 · function

```
v_int8x64 cv::v512_lut_pairs(const schar * tab,const int * idx)
```

AST · строки 1626–1631

```
1628 Объявляет — __m256i p0 = _mm512_cvtepi32_epi16(_mm512_i32gather_epi32(_mm512_loadu_si512((const __m512i*)idx ), (const int *)tab, 1));
1629 Объявляет — __m256i p1 = _mm512_cvtepi32_epi16(_mm512_i32gather_epi32(_mm512_loadu_si512((const __m512i*)idx + 1), (const int *)tab, 1));
1630 Возвращает v_int8x64(_v512_combine(p0, p1))
```

<a id="sym-705410"></a>

## cv::v512_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1632 · function

```
v_int8x64 cv::v512_lut_quads(const schar * tab,const int * idx)
```

AST · строки 1632–1635

```
1634 Возвращает v_int8x64(_mm512_i32gather_epi32(_mm512_loadu_si512((const __m512i*)idx), (const int *)tab, 1))
```

<a id="sym-705411"></a>

## cv::v512_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1636 · function

```
v_uint8x64 cv::v512_lut(const uchar * tab,const int * idx)
```

AST · строки 1636–1636

```
1636 Возвращает v_reinterpret_as_u8(v512_lut((const schar *)tab, idx))
```

<a id="sym-705412"></a>

## cv::v512_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1637 · function

```
v_uint8x64 cv::v512_lut_pairs(const uchar * tab,const int * idx)
```

AST · строки 1637–1637

```
1637 Возвращает v_reinterpret_as_u8(v512_lut_pairs((const schar *)tab, idx))
```

<a id="sym-705413"></a>

## cv::v512_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1638 · function

```
v_uint8x64 cv::v512_lut_quads(const uchar * tab,const int * idx)
```

AST · строки 1638–1638

```
1638 Возвращает v_reinterpret_as_u8(v512_lut_quads((const schar *)tab, idx))
```

<a id="sym-705414"></a>

## cv::v512_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1640 · function

```
v_int16x32 cv::v512_lut(const short * tab,const int * idx)
```

AST · строки 1640–1645

```
1642 Объявляет — __m256i p0 = _mm512_cvtepi32_epi16(_mm512_i32gather_epi32(_mm512_loadu_si512((const __m512i*)idx ), (const int *)tab, 2));
1643 Объявляет — __m256i p1 = _mm512_cvtepi32_epi16(_mm512_i32gather_epi32(_mm512_loadu_si512((const __m512i*)idx + 1), (const int *)tab, 2));
1644 Возвращает v_int16x32(_v512_combine(p0, p1))
```

<a id="sym-705415"></a>

## cv::v512_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1646 · function

```
v_int16x32 cv::v512_lut_pairs(const short * tab,const int * idx)
```

AST · строки 1646–1649

```
1648 Возвращает v_int16x32(_mm512_i32gather_epi32(_mm512_loadu_si512((const __m512i*)idx), (const int *)tab, 2))
```

<a id="sym-705416"></a>

## cv::v512_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1650 · function

```
v_int16x32 cv::v512_lut_quads(const short * tab,const int * idx)
```

AST · строки 1650–1657

```
1652 Ветка препроцессора — #if defined(__GNUC__)
1653   Возвращает v_int16x32(_mm512_i32gather_epi64(_mm256_loadu_si256((const __m256i*)idx), (const long long int*)tab, 2))
1654   Ветка препроцессора — #else
1655     Возвращает v_int16x32(_mm512_i32gather_epi64(_mm256_loadu_si256((const __m256i*)idx), (const int64*)tab, 2))
```

<a id="sym-705417"></a>

## cv::v512_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1658 · function

```
v_uint16x32 cv::v512_lut(const ushort * tab,const int * idx)
```

AST · строки 1658–1658

```
1658 Возвращает v_reinterpret_as_u16(v512_lut((const short *)tab, idx))
```

<a id="sym-705418"></a>

## cv::v512_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1659 · function

```
v_uint16x32 cv::v512_lut_pairs(const ushort * tab,const int * idx)
```

AST · строки 1659–1659

```
1659 Возвращает v_reinterpret_as_u16(v512_lut_pairs((const short *)tab, idx))
```

<a id="sym-705419"></a>

## cv::v512_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1660 · function

```
v_uint16x32 cv::v512_lut_quads(const ushort * tab,const int * idx)
```

AST · строки 1660–1660

```
1660 Возвращает v_reinterpret_as_u16(v512_lut_quads((const short *)tab, idx))
```

<a id="sym-705420"></a>

## cv::v512_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1662 · function

```
v_int32x16 cv::v512_lut(const int * tab,const int * idx)
```

AST · строки 1662–1665

```
1664 Возвращает v_int32x16(_mm512_i32gather_epi32(_mm512_loadu_si512((const __m512i*)idx), tab, 4))
```

<a id="sym-705421"></a>

## cv::v512_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1666 · function

```
v_int32x16 cv::v512_lut_pairs(const int * tab,const int * idx)
```

AST · строки 1666–1673

```
1668 Ветка препроцессора — #if defined(__GNUC__)
1669   Возвращает v_int32x16(_mm512_i32gather_epi64(_mm256_loadu_si256((const __m256i*)idx), (const long long int*)tab, 4))
1670   Ветка препроцессора — #else
1671     Возвращает v_int32x16(_mm512_i32gather_epi64(_mm256_loadu_si256((const __m256i*)idx), (const int64*)tab, 4))
```

<a id="sym-705422"></a>

## cv::v512_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1674 · function

```
v_int32x16 cv::v512_lut_quads(const int * tab,const int * idx)
```

AST · строки 1674–1681

```
1676 Возвращает v_int32x16(_mm512_inserti32x4(_mm512_inserti32x4(_mm512_inserti32x4(_mm512_castsi128_si512( _mm_loadu_si128((const __m128i*)(tab + idx[0]))), _mm_loadu_si128((const __m128i*)(tab + idx[1])), 1), _mm_loadu_si128((const __m128i*)(tab + idx[2])), 2), _mm_loadu_si128((const __m128i*)(tab + idx[3])), 3))
```

<a id="sym-705423"></a>

## cv::v512_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1682 · function

```
v_uint32x16 cv::v512_lut(const unsigned * tab,const int * idx)
```

AST · строки 1682–1682

```
1682 Возвращает v_reinterpret_as_u32(v512_lut((const int *)tab, idx))
```

<a id="sym-705424"></a>

## cv::v512_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1683 · function

```
v_uint32x16 cv::v512_lut_pairs(const unsigned * tab,const int * idx)
```

AST · строки 1683–1683

```
1683 Возвращает v_reinterpret_as_u32(v512_lut_pairs((const int *)tab, idx))
```

<a id="sym-705425"></a>

## cv::v512_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1684 · function

```
v_uint32x16 cv::v512_lut_quads(const unsigned * tab,const int * idx)
```

AST · строки 1684–1684

```
1684 Возвращает v_reinterpret_as_u32(v512_lut_quads((const int *)tab, idx))
```

<a id="sym-705426"></a>

## cv::v512_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1686 · function

```
v_int64x8 cv::v512_lut(const int64 * tab,const int * idx)
```

AST · строки 1686–1693

```
1688 Ветка препроцессора — #if defined(__GNUC__)
1689   Возвращает v_int64x8(_mm512_i32gather_epi64(_mm256_loadu_si256((const __m256i*)idx), (const long long int*)tab, 8))
1690   Ветка препроцессора — #else
1691     Возвращает v_int64x8(_mm512_i32gather_epi64(_mm256_loadu_si256((const __m256i*)idx), tab , 8))
```

<a id="sym-705427"></a>

## cv::v512_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1694 · function

```
v_int64x8 cv::v512_lut_pairs(const int64 * tab,const int * idx)
```

AST · строки 1694–1701

```
1696 Возвращает v_int64x8(_mm512_inserti32x4(_mm512_inserti32x4(_mm512_inserti32x4(_mm512_castsi128_si512( _mm_loadu_si128((const __m128i*)(tab + idx[0]))), _mm_loadu_si128((const __m128i*)(tab + idx[1])), 1), _mm_loadu_si128((const __m128i*)(tab + idx[2])), 2), _mm_loadu_si128((const __m128i*)(tab + idx[3])), 3))
```

<a id="sym-705428"></a>

## cv::v512_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1702 · function

```
v_uint64x8 cv::v512_lut(const uint64 * tab,const int * idx)
```

AST · строки 1702–1702

```
1702 Возвращает v_reinterpret_as_u64(v512_lut((const int64 *)tab, idx))
```

<a id="sym-705429"></a>

## cv::v512_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1703 · function

```
v_uint64x8 cv::v512_lut_pairs(const uint64 * tab,const int * idx)
```

AST · строки 1703–1703

```
1703 Возвращает v_reinterpret_as_u64(v512_lut_pairs((const int64 *)tab, idx))
```

<a id="sym-705430"></a>

## cv::v512_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1705 · function

```
v_float32x16 cv::v512_lut(const float * tab,const int * idx)
```

AST · строки 1705–1708

```
1707 Возвращает v_float32x16(_mm512_i32gather_ps(_mm512_loadu_si512((const __m512i*)idx), tab, 4))
```

<a id="sym-705431"></a>

## cv::v512_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1709 · function

```
v_float32x16 cv::v512_lut_pairs(const float * tab,const int * idx)
```

AST · строки 1709–1709

```
1709 Возвращает v_reinterpret_as_f32(v512_lut_pairs((const int *)tab, idx))
```

<a id="sym-705432"></a>

## cv::v512_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1710 · function

```
v_float32x16 cv::v512_lut_quads(const float * tab,const int * idx)
```

AST · строки 1710–1710

```
1710 Возвращает v_reinterpret_as_f32(v512_lut_quads((const int *)tab, idx))
```

<a id="sym-705433"></a>

## cv::v512_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1712 · function

```
v_float64x8 cv::v512_lut(const double * tab,const int * idx)
```

AST · строки 1712–1715

```
1714 Возвращает v_float64x8(_mm512_i32gather_pd(_mm256_loadu_si256((const __m256i*)idx), tab, 8))
```

<a id="sym-705434"></a>

## cv::v512_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1716 · function

```
v_float64x8 cv::v512_lut_pairs(const double * tab,const int * idx)
```

AST · строки 1716–1723

```
1718 Возвращает v_float64x8(_mm512_insertf64x2(_mm512_insertf64x2(_mm512_insertf64x2(_mm512_castpd128_pd512( _mm_loadu_pd(tab + idx[0])), _mm_loadu_pd(tab + idx[1]), 1), _mm_loadu_pd(tab + idx[2]), 2), _mm_loadu_pd(tab + idx[3]), 3))
```

<a id="sym-705435"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1725 · function

```
v_int32x16 cv::v_lut(const int * tab,const v_int32x16 & idxvec)
```

AST · строки 1725–1728

```
1727 Возвращает v_int32x16(_mm512_i32gather_epi32(idxvec.val, tab, 4))
```

<a id="sym-705436"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1730 · function

```
v_uint32x16 cv::v_lut(const unsigned * tab,const v_int32x16 & idxvec)
```

AST · строки 1730–1733

```
1732 Возвращает v_reinterpret_as_u32(v_lut((const int *)tab, idxvec))
```

<a id="sym-705437"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1735 · function

```
v_float32x16 cv::v_lut(const float * tab,const v_int32x16 & idxvec)
```

AST · строки 1735–1738

```
1737 Возвращает v_float32x16(_mm512_i32gather_ps(idxvec.val, tab, 4))
```

<a id="sym-705438"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1740 · function

```
v_float64x8 cv::v_lut(const double * tab,const v_int32x16 & idxvec)
```

AST · строки 1740–1743

```
1742 Возвращает v_float64x8(_mm512_i32gather_pd(_v512_extract_low(idxvec.val), tab, 8))
```

<a id="sym-705439"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1745 · function

```
void cv::v_lut_deinterleave(const float * tab,const v_int32x16 & idxvec,v_float32x16 & x,v_float32x16 & y)
```

AST · строки 1745–1749

```
1747 Записывает в x.val значение _mm512_i32gather_ps(idxvec.val, tab, 4)
1748 Записывает в y.val значение _mm512_i32gather_ps(idxvec.val, &tab[1], 4)
```

<a id="sym-705440"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1751 · function

```
void cv::v_lut_deinterleave(const double * tab,const v_int32x16 & idxvec,v_float64x8 & x,v_float64x8 & y)
```

AST · строки 1751–1755

```
1753 Записывает в x.val значение _mm512_i32gather_pd(_v512_extract_low(idxvec.val), tab, 8)
1754 Записывает в y.val значение _mm512_i32gather_pd(_v512_extract_low(idxvec.val), &tab[1], 8)
```

<a id="sym-705441"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1757 · function

```
v_int8x64 cv::v_interleave_pairs(const v_int8x64 & vec)
```

AST · строки 1757–1760

```
1759 Возвращает v_int8x64(_mm512_shuffle_epi8(vec.val, _mm512_set4_epi32(0x0f0d0e0c, 0x0b090a08, 0x07050604, 0x03010200)))
```

<a id="sym-705442"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1761 · function

```
v_uint8x64 cv::v_interleave_pairs(const v_uint8x64 & vec)
```

AST · строки 1761–1761

```
1761 Возвращает v_reinterpret_as_u8(v_interleave_pairs(v_reinterpret_as_s8(vec)))
```

<a id="sym-705443"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1762 · function

```
v_int8x64 cv::v_interleave_quads(const v_int8x64 & vec)
```

AST · строки 1762–1765

```
1764 Возвращает v_int8x64(_mm512_shuffle_epi8(vec.val, _mm512_set4_epi32(0x0f0b0e0a, 0x0d090c08, 0x07030602, 0x05010400)))
```

<a id="sym-705444"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1766 · function

```
v_uint8x64 cv::v_interleave_quads(const v_uint8x64 & vec)
```

AST · строки 1766–1766

```
1766 Возвращает v_reinterpret_as_u8(v_interleave_quads(v_reinterpret_as_s8(vec)))
```

<a id="sym-705445"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1768 · function

```
v_int16x32 cv::v_interleave_pairs(const v_int16x32 & vec)
```

AST · строки 1768–1771

```
1770 Возвращает v_int16x32(_mm512_shuffle_epi8(vec.val, _mm512_set4_epi32(0x0f0e0b0a, 0x0d0c0908, 0x07060302, 0x05040100)))
```

<a id="sym-705446"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1772 · function

```
v_uint16x32 cv::v_interleave_pairs(const v_uint16x32 & vec)
```

AST · строки 1772–1772

```
1772 Возвращает v_reinterpret_as_u16(v_interleave_pairs(v_reinterpret_as_s16(vec)))
```

<a id="sym-705447"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1773 · function

```
v_int16x32 cv::v_interleave_quads(const v_int16x32 & vec)
```

AST · строки 1773–1776

```
1775 Возвращает v_int16x32(_mm512_shuffle_epi8(vec.val, _mm512_set4_epi32(0x0f0e0706, 0x0d0c0504, 0x0b0a0302, 0x09080100)))
```

<a id="sym-705448"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1777 · function

```
v_uint16x32 cv::v_interleave_quads(const v_uint16x32 & vec)
```

AST · строки 1777–1777

```
1777 Возвращает v_reinterpret_as_u16(v_interleave_quads(v_reinterpret_as_s16(vec)))
```

<a id="sym-705449"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1779 · function

```
v_int32x16 cv::v_interleave_pairs(const v_int32x16 & vec)
```

AST · строки 1779–1782

```
1781 Возвращает v_int32x16(_mm512_shuffle_epi32(vec.val, _MM_PERM_ACBD))
```

<a id="sym-705450"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1783 · function

```
v_uint32x16 cv::v_interleave_pairs(const v_uint32x16 & vec)
```

AST · строки 1783–1783

```
1783 Возвращает v_reinterpret_as_u32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-705451"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1784 · function

```
v_float32x16 cv::v_interleave_pairs(const v_float32x16 & vec)
```

AST · строки 1784–1784

```
1784 Возвращает v_reinterpret_as_f32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-705452"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1786 · function

```
v_int8x64 cv::v_pack_triplets(const v_int8x64 & vec)
```

AST · строки 1786–1791

```
1788 Возвращает v_int8x64(_mm512_permutexvar_epi32(_v512_set_epu64(0x0000000f0000000f, 0x0000000f0000000f, 0x0000000e0000000d, 0x0000000c0000000a, 0x0000000900000008, 0x0000000600000005, 0x0000000400000002, 0x0000000100000000), _mm512_shuffle_epi8(vec.val, _mm512_set4_epi32(0xffffff0f, 0x0e0d0c0a, 0x09080605, 0x04020100))))
```

<a id="sym-705453"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1792 · function

```
v_uint8x64 cv::v_pack_triplets(const v_uint8x64 & vec)
```

AST · строки 1792–1792

```
1792 Возвращает v_reinterpret_as_u8(v_pack_triplets(v_reinterpret_as_s8(vec)))
```

<a id="sym-705454"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1794 · function

```
v_int16x32 cv::v_pack_triplets(const v_int16x32 & vec)
```

AST · строки 1794–1798

```
1796 Возвращает v_int16x32(_mm512_permutexvar_epi16(_v512_set_epu64(0x001f001f001f001f, 0x001f001f001f001f, 0x001e001d001c001a, 0x0019001800160015, 0x0014001200110010, 0x000e000d000c000a, 0x0009000800060005, 0x0004000200010000), vec.val))
```

<a id="sym-705455"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1799 · function

```
v_uint16x32 cv::v_pack_triplets(const v_uint16x32 & vec)
```

AST · строки 1799–1799

```
1799 Возвращает v_reinterpret_as_u16(v_pack_triplets(v_reinterpret_as_s16(vec)))
```

<a id="sym-705456"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1801 · function

```
v_int32x16 cv::v_pack_triplets(const v_int32x16 & vec)
```

AST · строки 1801–1805

```
1803 Возвращает v_int32x16(_mm512_permutexvar_epi32(_v512_set_epu64(0x0000000f0000000f, 0x0000000f0000000f, 0x0000000e0000000d, 0x0000000c0000000a, 0x0000000900000008, 0x0000000600000005, 0x0000000400000002, 0x0000000100000000), vec.val))
```

<a id="sym-705457"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1806 · function

```
v_uint32x16 cv::v_pack_triplets(const v_uint32x16 & vec)
```

AST · строки 1806–1806

```
1806 Возвращает v_reinterpret_as_u32(v_pack_triplets(v_reinterpret_as_s32(vec)))
```

<a id="sym-705458"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1807 · function

```
v_float32x16 cv::v_pack_triplets(const v_float32x16 & vec)
```

AST · строки 1807–1811

```
1809 Возвращает v_float32x16(_mm512_permutexvar_ps(_v512_set_epu64(0x0000000f0000000f, 0x0000000f0000000f, 0x0000000e0000000d, 0x0000000c0000000a, 0x0000000900000008, 0x0000000600000005, 0x0000000400000002, 0x0000000100000000), vec.val))
```

<a id="sym-705459"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1818 · function

```
v_int32x16 cv::v_dotprod(const v_int16x32 & a,const v_int16x32 & b)
```

AST · строки 1818–1819

```
1819 Возвращает v_int32x16(_mm512_madd_epi16(a.val, b.val))
```

<a id="sym-705460"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1820 · function

```
v_int32x16 cv::v_dotprod(const v_int16x32 & a,const v_int16x32 & b,const v_int32x16 & c)
```

AST · строки 1820–1821

```
1821 Возвращает v_dotprod(a, b) + c
```

<a id="sym-705461"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1824 · function

```
v_int64x8 cv::v_dotprod(const v_int32x16 & a,const v_int32x16 & b)
```

AST · строки 1824–1829

```
1826 Объявляет — __m512i even = _mm512_mul_epi32(a.val, b.val);
1827 Объявляет — __m512i odd = _mm512_mul_epi32(_mm512_srli_epi64(a.val, 32), _mm512_srli_epi64(b.val, 32));
1828 Возвращает v_int64x8(_mm512_add_epi64(even, odd))
```

<a id="sym-705462"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1830 · function

```
v_int64x8 cv::v_dotprod(const v_int32x16 & a,const v_int32x16 & b,const v_int64x8 & c)
```

AST · строки 1830–1831

```
1831 Возвращает v_dotprod(a, b) + c
```

<a id="sym-705463"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1834 · function

```
v_uint32x16 cv::v_dotprod_expand(const v_uint8x64 & a,const v_uint8x64 & b)
```

AST · строки 1834–1845

```
1836 Объявляет — __m512i even_a = _mm512_mask_blend_epi8(0xAAAAAAAAAAAAAAAA, a.val, _mm512_setzero_si512());
1837 Объявляет — __m512i odd_a = _mm512_srli_epi16(a.val, 8);
1839 Объявляет — __m512i even_b = _mm512_mask_blend_epi8(0xAAAAAAAAAAAAAAAA, b.val, _mm512_setzero_si512());
1840 Объявляет — __m512i odd_b = _mm512_srli_epi16(b.val, 8);
1842 Объявляет — __m512i prod0 = _mm512_madd_epi16(even_a, even_b);
1843 Объявляет — __m512i prod1 = _mm512_madd_epi16(odd_a, odd_b);
1844 Возвращает v_uint32x16(_mm512_add_epi32(prod0, prod1))
```

<a id="sym-705464"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1846 · function

```
v_uint32x16 cv::v_dotprod_expand(const v_uint8x64 & a,const v_uint8x64 & b,const v_uint32x16 & c)
```

AST · строки 1846–1847

```
1847 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705465"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1849 · function

```
v_int32x16 cv::v_dotprod_expand(const v_int8x64 & a,const v_int8x64 & b)
```

AST · строки 1849–1860

```
1851 Объявляет — __m512i even_a = _mm512_srai_epi16(_mm512_bslli_epi128(a.val, 1), 8);
1852 Объявляет — __m512i odd_a = _mm512_srai_epi16(a.val, 8);
1854 Объявляет — __m512i even_b = _mm512_srai_epi16(_mm512_bslli_epi128(b.val, 1), 8);
1855 Объявляет — __m512i odd_b = _mm512_srai_epi16(b.val, 8);
1857 Объявляет — __m512i prod0 = _mm512_madd_epi16(even_a, even_b);
1858 Объявляет — __m512i prod1 = _mm512_madd_epi16(odd_a, odd_b);
1859 Возвращает v_int32x16(_mm512_add_epi32(prod0, prod1))
```

<a id="sym-705466"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1861 · function

```
v_int32x16 cv::v_dotprod_expand(const v_int8x64 & a,const v_int8x64 & b,const v_int32x16 & c)
```

AST · строки 1861–1862

```
1862 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705467"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1865 · function

```
v_uint64x8 cv::v_dotprod_expand(const v_uint16x32 & a,const v_uint16x32 & b)
```

AST · строки 1865–1884

```
1867 Объявляет — __m512i mullo = _mm512_mullo_epi16(a.val, b.val);
1868 Объявляет — __m512i mulhi = _mm512_mulhi_epu16(a.val, b.val);
1869 Объявляет — __m512i mul0 = _mm512_unpacklo_epi16(mullo, mulhi);
1870 Объявляет — __m512i mul1 = _mm512_unpackhi_epi16(mullo, mulhi);
1872 Объявляет — __m512i p02 = _mm512_mask_blend_epi32(0xAAAA, mul0, _mm512_setzero_si512());
1873 Объявляет — __m512i p13 = _mm512_srli_epi64(mul0, 32);
1874 Объявляет — __m512i p46 = _mm512_mask_blend_epi32(0xAAAA, mul1, _mm512_setzero_si512());
1875 Объявляет — __m512i p57 = _mm512_srli_epi64(mul1, 32);
1877 Объявляет — __m512i p15_ = _mm512_add_epi64(p02, p13);
1878 Объявляет — __m512i p9d_ = _mm512_add_epi64(p46, p57);
1880 Возвращает v_uint64x8(_mm512_add_epi64( _mm512_unpacklo_epi64(p15_, p9d_), _mm512_unpackhi_epi64(p15_, p9d_) ))
```

<a id="sym-705468"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1885 · function

```
v_uint64x8 cv::v_dotprod_expand(const v_uint16x32 & a,const v_uint16x32 & b,const v_uint64x8 & c)
```

AST · строки 1885–1886

```
1886 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705469"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1888 · function

```
v_int64x8 cv::v_dotprod_expand(const v_int16x32 & a,const v_int16x32 & b)
```

AST · строки 1888–1894

```
1890 Объявляет — __m512i prod = _mm512_madd_epi16(a.val, b.val);
1891 Объявляет — __m512i even = _mm512_srai_epi64(_mm512_bslli_epi128(prod, 4), 32);
1892 Объявляет — __m512i odd = _mm512_srai_epi64(prod, 32);
1893 Возвращает v_int64x8(_mm512_add_epi64(even, odd))
```

<a id="sym-705470"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1895 · function

```
v_int64x8 cv::v_dotprod_expand(const v_int16x32 & a,const v_int16x32 & b,const v_int64x8 & c)
```

AST · строки 1895–1896

```
1896 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705471"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1899 · function

```
v_float64x8 cv::v_dotprod_expand(const v_int32x16 & a,const v_int32x16 & b)
```

AST · строки 1899–1900

```
1900 Возвращает v_cvt_f64(v_dotprod(a, b))
```

<a id="sym-705472"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1901 · function

```
v_float64x8 cv::v_dotprod_expand(const v_int32x16 & a,const v_int32x16 & b,const v_float64x8 & c)
```

AST · строки 1901–1902

```
1902 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705473"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1907 · function

```
v_int32x16 cv::v_dotprod_fast(const v_int16x32 & a,const v_int16x32 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1907–1908

```
1908 Возвращает v_dotprod(a, b)
```

<a id="sym-705474"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1909 · function

```
v_int32x16 cv::v_dotprod_fast(const v_int16x32 & a,const v_int16x32 & b,const v_int32x16 & c)
```

Возвращает результат v_dotprod с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1909–1910

```
1910 Возвращает v_dotprod(a, b, c)
```

<a id="sym-705475"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1913 · function

```
v_int64x8 cv::v_dotprod_fast(const v_int32x16 & a,const v_int32x16 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1913–1914

```
1914 Возвращает v_dotprod(a, b)
```

<a id="sym-705476"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1915 · function

```
v_int64x8 cv::v_dotprod_fast(const v_int32x16 & a,const v_int32x16 & b,const v_int64x8 & c)
```

Возвращает результат v_dotprod с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1915–1916

```
1916 Возвращает v_dotprod(a, b, c)
```

<a id="sym-705477"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1919 · function

```
v_uint32x16 cv::v_dotprod_expand_fast(const v_uint8x64 & a,const v_uint8x64 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1919–1920

```
1920 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705478"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1921 · function

```
v_uint32x16 cv::v_dotprod_expand_fast(const v_uint8x64 & a,const v_uint8x64 & b,const v_uint32x16 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1921–1922

```
1922 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705479"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1924 · function

```
v_int32x16 cv::v_dotprod_expand_fast(const v_int8x64 & a,const v_int8x64 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1924–1925

```
1925 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705480"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1926 · function

```
v_int32x16 cv::v_dotprod_expand_fast(const v_int8x64 & a,const v_int8x64 & b,const v_int32x16 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1926–1927

```
1927 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705481"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1930 · function

```
v_uint64x8 cv::v_dotprod_expand_fast(const v_uint16x32 & a,const v_uint16x32 & b)
```

AST · строки 1930–1945

```
1932 Объявляет — __m512i mullo = _mm512_mullo_epi16(a.val, b.val);
1933 Объявляет — __m512i mulhi = _mm512_mulhi_epu16(a.val, b.val);
1934 Объявляет — __m512i mul0 = _mm512_unpacklo_epi16(mullo, mulhi);
1935 Объявляет — __m512i mul1 = _mm512_unpackhi_epi16(mullo, mulhi);
1937 Объявляет — __m512i p02 = _mm512_mask_blend_epi32(0xAAAA, mul0, _mm512_setzero_si512());
1938 Объявляет — __m512i p13 = _mm512_srli_epi64(mul0, 32);
1939 Объявляет — __m512i p46 = _mm512_mask_blend_epi32(0xAAAA, mul1, _mm512_setzero_si512());
1940 Объявляет — __m512i p57 = _mm512_srli_epi64(mul1, 32);
1942 Объявляет — __m512i p15_ = _mm512_add_epi64(p02, p13);
1943 Объявляет — __m512i p9d_ = _mm512_add_epi64(p46, p57);
1944 Возвращает v_uint64x8(_mm512_add_epi64(p15_, p9d_))
```

<a id="sym-705482"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1946 · function

```
v_uint64x8 cv::v_dotprod_expand_fast(const v_uint16x32 & a,const v_uint16x32 & b,const v_uint64x8 & c)
```

AST · строки 1946–1947

```
1947 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-705483"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1949 · function

```
v_int64x8 cv::v_dotprod_expand_fast(const v_int16x32 & a,const v_int16x32 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1949–1950

```
1950 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705484"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1951 · function

```
v_int64x8 cv::v_dotprod_expand_fast(const v_int16x32 & a,const v_int16x32 & b,const v_int64x8 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1951–1952

```
1952 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705485"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1955 · function

```
v_float64x8 cv::v_dotprod_expand_fast(const v_int32x16 & a,const v_int32x16 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1955–1956

```
1956 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705486"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1957 · function

```
v_float64x8 cv::v_dotprod_expand_fast(const v_int32x16 & a,const v_int32x16 & b,const v_float64x8 & c)
```

AST · строки 1957–1958

```
1958 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705487"></a>

## cv::v_matmul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1964 · function

```
v_float32x16 cv::v_matmul(const v_float32x16 & v,const v_float32x16 & m0,const v_float32x16 & m1,const v_float32x16 & m2,const v_float32x16 & m3)
```

AST · строки 1964–1973

```
1968 Объявляет — v_float32x16 v04 = OPENCV_HAL_AVX512_SPLAT2_PS(v, 0);
1969 Объявляет — v_float32x16 v15 = OPENCV_HAL_AVX512_SPLAT2_PS(v, 1);
1970 Объявляет — v_float32x16 v26 = OPENCV_HAL_AVX512_SPLAT2_PS(v, 2);
1971 Объявляет — v_float32x16 v37 = OPENCV_HAL_AVX512_SPLAT2_PS(v, 3);
1972 Возвращает v_fma(v04, m0, v_fma(v15, m1, v_fma(v26, m2, v37 * m3)))
```

<a id="sym-705488"></a>

## cv::v_matmuladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 1975 · function

```
v_float32x16 cv::v_matmuladd(const v_float32x16 & v,const v_float32x16 & m0,const v_float32x16 & m1,const v_float32x16 & m2,const v_float32x16 & a)
```

AST · строки 1975–1983

```
1979 Объявляет — v_float32x16 v04 = OPENCV_HAL_AVX512_SPLAT2_PS(v, 0);
1980 Объявляет — v_float32x16 v15 = OPENCV_HAL_AVX512_SPLAT2_PS(v, 1);
1981 Объявляет — v_float32x16 v26 = OPENCV_HAL_AVX512_SPLAT2_PS(v, 2);
1982 Возвращает v_fma(v04, m0, v_fma(v15, m1, v_fma(v26, m2, a)))
```

<a id="sym-705489"></a>

## cv::OPENCV_HAL_IMPL_AVX512_TRANSPOSE4x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2000 · function

```
cv::OPENCV_HAL_IMPL_AVX512_TRANSPOSE4x4(v_uint32x16,epi32,OPENCV_HAL_NOP,OPENCV_HAL_NOP)
```

Границы Ctags · строки 2000–2043

```
2043 Возвращает v_int8x64(_mm512_permutexvar_epi64(_v512_set_epu64(7, 5, 3, 1, 6, 4, 2, 0), _mm512_packs_epi16(a.val, b.val)))
```

<a id="sym-705490"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2045 · function

```
v_uint8x64 cv::v_pack(const v_uint16x32 & a,const v_uint16x32 & b)
```

AST · строки 2045–2049

```
2047 Объявляет — const __m512i t = _mm512_set1_epi16(255);
2048 Возвращает v_uint8x64(_v512_combine(_mm512_cvtepi16_epi8(_mm512_min_epu16(a.val, t)), _mm512_cvtepi16_epi8(_mm512_min_epu16(b.val, t))))
```

<a id="sym-705491"></a>

## cv::v_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2051 · function

```
v_uint8x64 cv::v_pack_u(const v_int16x32 & a,const v_int16x32 & b)
```

AST · строки 2051–2054

```
2053 Возвращает v_uint8x64(_mm512_permutexvar_epi64(_v512_set_epu64(7, 5, 3, 1, 6, 4, 2, 0), _mm512_packus_epi16(a.val, b.val)))
```

<a id="sym-705492"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2056 · function

```
void cv::v_pack_store(schar * ptr,const v_int16x32 & a)
```

AST · строки 2056–2057

```
2057 Вызывает v_store_low(ptr, v_pack(a, a))
```

<a id="sym-705493"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2059 · function

```
void cv::v_pack_store(uchar * ptr,const v_uint16x32 & a)
```

AST · строки 2059–2063

```
2061 Объявляет — const __m512i m = _mm512_set1_epi16(255);
2062 Вызывает _mm256_storeu_si256((__m256i*)ptr, _mm512_cvtepi16_epi8(_mm512_min_epu16(a.val, m)))
```

<a id="sym-705494"></a>

## cv::v_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2065 · function

```
void cv::v_pack_u_store(uchar * ptr,const v_int16x32 & a)
```

AST · строки 2065–2066

```
2066 Вызывает v_store_low(ptr, v_pack_u(a, a))
```

<a id="sym-705495"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2069 · function

```
v_uint8x64 cv::v_rshr_pack(const v_uint16x32 & a,const v_uint16x32 & b)
```

AST · строки 2069–2075

```
2072 Объявляет — v_uint16x32 delta = v512_setall_u16((short)(1 << (n-1)));
2073 Возвращает v_pack_u(v_reinterpret_as_s16((a + delta) >> n), v_reinterpret_as_s16((b + delta) >> n))
```

<a id="sym-705496"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2078 · function

```
void cv::v_rshr_pack_store(uchar * ptr,const v_uint16x32 & a)
```

AST · строки 2078–2082

```
2080 Объявляет — v_uint16x32 delta = v512_setall_u16((short)(1 << (n-1)));
2081 Вызывает v_pack_u_store(ptr, v_reinterpret_as_s16((a + delta) >> n))
```

<a id="sym-705497"></a>

## cv::v_rshr_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2085 · function

```
v_uint8x64 cv::v_rshr_pack_u(const v_int16x32 & a,const v_int16x32 & b)
```

AST · строки 2085–2089

```
2087 Объявляет — v_int16x32 delta = v512_setall_s16((short)(1 << (n-1)));
2088 Возвращает v_pack_u((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705498"></a>

## cv::v_rshr_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2092 · function

```
void cv::v_rshr_pack_u_store(uchar * ptr,const v_int16x32 & a)
```

AST · строки 2092–2096

```
2094 Объявляет — v_int16x32 delta = v512_setall_s16((short)(1 << (n-1)));
2095 Вызывает v_pack_u_store(ptr, (a + delta) >> n)
```

<a id="sym-705499"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2099 · function

```
v_int8x64 cv::v_rshr_pack(const v_int16x32 & a,const v_int16x32 & b)
```

AST · строки 2099–2103

```
2101 Объявляет — v_int16x32 delta = v512_setall_s16((short)(1 << (n-1)));
2102 Возвращает v_pack((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705500"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2106 · function

```
void cv::v_rshr_pack_store(schar * ptr,const v_int16x32 & a)
```

AST · строки 2106–2110

```
2108 Объявляет — v_int16x32 delta = v512_setall_s16((short)(1 << (n-1)));
2109 Вызывает v_pack_store(ptr, (a + delta) >> n)
```

<a id="sym-705501"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2113 · function

```
v_int16x32 cv::v_pack(const v_int32x16 & a,const v_int32x16 & b)
```

AST · строки 2113–2114

```
2114 Возвращает v_int16x32(_mm512_permutexvar_epi64(_v512_set_epu64(7, 5, 3, 1, 6, 4, 2, 0), _mm512_packs_epi32(a.val, b.val)))
```

<a id="sym-705502"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2116 · function

```
v_uint16x32 cv::v_pack(const v_uint32x16 & a,const v_uint32x16 & b)
```

AST · строки 2116–2120

```
2118 Объявляет — const __m512i m = _mm512_set1_epi32(65535);
2119 Возвращает v_uint16x32(_v512_combine(_mm512_cvtepi32_epi16(_mm512_min_epu32(a.val, m)), _mm512_cvtepi32_epi16(_mm512_min_epu32(b.val, m))))
```

<a id="sym-705503"></a>

## cv::v_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2122 · function

```
v_uint16x32 cv::v_pack_u(const v_int32x16 & a,const v_int32x16 & b)
```

AST · строки 2122–2123

```
2123 Возвращает v_uint16x32(_mm512_permutexvar_epi64(_v512_set_epu64(7, 5, 3, 1, 6, 4, 2, 0), _mm512_packus_epi32(a.val, b.val)))
```

<a id="sym-705504"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2125 · function

```
void cv::v_pack_store(short * ptr,const v_int32x16 & a)
```

AST · строки 2125–2126

```
2126 Вызывает v_store_low(ptr, v_pack(a, a))
```

<a id="sym-705505"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2128 · function

```
void cv::v_pack_store(ushort * ptr,const v_uint32x16 & a)
```

AST · строки 2128–2132

```
2130 Объявляет — const __m512i m = _mm512_set1_epi32(65535);
2131 Вызывает _mm256_storeu_si256((__m256i*)ptr, _mm512_cvtepi32_epi16(_mm512_min_epu32(a.val, m)))
```

<a id="sym-705506"></a>

## cv::v_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2134 · function

```
void cv::v_pack_u_store(ushort * ptr,const v_int32x16 & a)
```

AST · строки 2134–2135

```
2135 Вызывает v_store_low(ptr, v_pack_u(a, a))
```

<a id="sym-705507"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2139 · function

```
v_uint16x32 cv::v_rshr_pack(const v_uint32x16 & a,const v_uint32x16 & b)
```

AST · строки 2139–2144

```
2141 Объявляет — v_uint32x16 delta = v512_setall_u32(1 << (n-1));
2142 Возвращает v_pack_u(v_reinterpret_as_s32((a + delta) >> n), v_reinterpret_as_s32((b + delta) >> n))
```

<a id="sym-705508"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2147 · function

```
void cv::v_rshr_pack_store(ushort * ptr,const v_uint32x16 & a)
```

AST · строки 2147–2151

```
2149 Объявляет — v_uint32x16 delta = v512_setall_u32(1 << (n-1));
2150 Вызывает v_pack_u_store(ptr, v_reinterpret_as_s32((a + delta) >> n))
```

<a id="sym-705509"></a>

## cv::v_rshr_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2154 · function

```
v_uint16x32 cv::v_rshr_pack_u(const v_int32x16 & a,const v_int32x16 & b)
```

AST · строки 2154–2158

```
2156 Объявляет — v_int32x16 delta = v512_setall_s32(1 << (n-1));
2157 Возвращает v_pack_u((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705510"></a>

## cv::v_rshr_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2161 · function

```
void cv::v_rshr_pack_u_store(ushort * ptr,const v_int32x16 & a)
```

AST · строки 2161–2165

```
2163 Объявляет — v_int32x16 delta = v512_setall_s32(1 << (n-1));
2164 Вызывает v_pack_u_store(ptr, (a + delta) >> n)
```

<a id="sym-705511"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2168 · function

```
v_int16x32 cv::v_rshr_pack(const v_int32x16 & a,const v_int32x16 & b)
```

AST · строки 2168–2172

```
2170 Объявляет — v_int32x16 delta = v512_setall_s32(1 << (n-1));
2171 Возвращает v_pack((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705512"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2175 · function

```
void cv::v_rshr_pack_store(short * ptr,const v_int32x16 & a)
```

AST · строки 2175–2179

```
2177 Объявляет — v_int32x16 delta = v512_setall_s32(1 << (n-1));
2178 Вызывает v_pack_store(ptr, (a + delta) >> n)
```

<a id="sym-705513"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2183 · function

```
v_uint32x16 cv::v_pack(const v_uint64x8 & a,const v_uint64x8 & b)
```

AST · строки 2183–2184

```
2184 Возвращает v_uint32x16(_v512_combine(_mm512_cvtepi64_epi32(a.val), _mm512_cvtepi64_epi32(b.val)))
```

<a id="sym-705514"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2186 · function

```
v_int32x16 cv::v_pack(const v_int64x8 & a,const v_int64x8 & b)
```

AST · строки 2186–2187

```
2187 Возвращает v_reinterpret_as_s32(v_pack(v_reinterpret_as_u64(a), v_reinterpret_as_u64(b)))
```

<a id="sym-705515"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2189 · function

```
void cv::v_pack_store(unsigned * ptr,const v_uint64x8 & a)
```

AST · строки 2189–2190

```
2190 Вызывает _mm256_storeu_si256((__m256i*)ptr, _mm512_cvtepi64_epi32(a.val))
```

<a id="sym-705516"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2192 · function

```
void cv::v_pack_store(int * ptr,const v_int64x8 & b)
```

AST · строки 2192–2193

```
2193 Вызывает v_pack_store((unsigned*)ptr, v_reinterpret_as_u64(b))
```

<a id="sym-705517"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2196 · function

```
v_uint32x16 cv::v_rshr_pack(const v_uint64x8 & a,const v_uint64x8 & b)
```

AST · строки 2196–2200

```
2198 Объявляет — v_uint64x8 delta = v512_setall_u64((uint64)1 << (n-1));
2199 Возвращает v_pack((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705518"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2203 · function

```
void cv::v_rshr_pack_store(unsigned * ptr,const v_uint64x8 & a)
```

AST · строки 2203–2207

```
2205 Объявляет — v_uint64x8 delta = v512_setall_u64((uint64)1 << (n-1));
2206 Вызывает v_pack_store(ptr, (a + delta) >> n)
```

<a id="sym-705519"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2210 · function

```
v_int32x16 cv::v_rshr_pack(const v_int64x8 & a,const v_int64x8 & b)
```

AST · строки 2210–2214

```
2212 Объявляет — v_int64x8 delta = v512_setall_s64((int64)1 << (n-1));
2213 Возвращает v_pack((a + delta) >> n, (b + delta) >> n)
```

<a id="sym-705520"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2217 · function

```
void cv::v_rshr_pack_store(int * ptr,const v_int64x8 & a)
```

AST · строки 2217–2221

```
2219 Объявляет — v_int64x8 delta = v512_setall_s64((int64)1 << (n-1));
2220 Вызывает v_pack_store(ptr, (a + delta) >> n)
```

<a id="sym-705521"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2224 · function

```
v_uint8x64 cv::v_pack_b(const v_uint16x32 & a,const v_uint16x32 & b)
```

AST · строки 2224–2225

```
2225 Возвращает v_uint8x64(_mm512_permutexvar_epi64(_v512_set_epu64(7, 5, 3, 1, 6, 4, 2, 0), _mm512_packs_epi16(a.val, b.val)))
```

<a id="sym-705522"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2227 · function

```
v_uint8x64 cv::v_pack_b(const v_uint32x16 & a,const v_uint32x16 & b,const v_uint32x16 & c,const v_uint32x16 & d)
```

AST · строки 2227–2234

```
2230 Объявляет — __m512i ab = _mm512_packs_epi32(a.val, b.val);
2231 Объявляет — __m512i cd = _mm512_packs_epi32(c.val, d.val);
2233 Возвращает v_uint8x64(_mm512_permutexvar_epi32(_v512_set_epu32(15, 11, 7, 3, 14, 10, 6, 2, 13, 9, 5, 1, 12, 8, 4, 0), _mm512_packs_epi16(ab, cd)))
```

<a id="sym-705523"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2236 · function

```
v_uint8x64 cv::v_pack_b(const v_uint64x8 & a,const v_uint64x8 & b,const v_uint64x8 & c,const v_uint64x8 & d,const v_uint64x8 & e,const v_uint64x8 & f,const v_uint64x8 & g,const v_uint64x8 & h)
```

AST · строки 2236–2250

```
2240 Объявляет — __m512i ab = _mm512_packs_epi32(a.val, b.val);
2241 Объявляет — __m512i cd = _mm512_packs_epi32(c.val, d.val);
2242 Объявляет — __m512i ef = _mm512_packs_epi32(e.val, f.val);
2243 Объявляет — __m512i gh = _mm512_packs_epi32(g.val, h.val);
2245 Объявляет — __m512i abcd = _mm512_packs_epi32(ab, cd);
2246 Объявляет — __m512i efgh = _mm512_packs_epi32(ef, gh);
2248 Возвращает v_uint8x64(_mm512_permutexvar_epi16(_v512_set_epu16(31, 23, 15, 7, 30, 22, 14, 6, 29, 21, 13, 5, 28, 20, 12, 4, 27, 19, 11, 3, 26, 18, 10, 2, 25, 17, 9, 1, 24, 16, 8, 0), _mm512_packs_epi16(abcd, efgh)))
```

<a id="sym-705524"></a>

## cv::OPENCV_HAL_IMPL_AVX512_EXTRACT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2262 · function

```
v_uint8x64 cv::OPENCV_HAL_IMPL_AVX512_EXTRACT(v_int8x64)
```

Границы Ctags · строки 2262–2291

```
2289 Объявляет — static const __m512i perm = _mm512_set1_epi32((char)i);
2290 Возвращает v_uint32x16(_mm512_permutexvar_epi32(perm, a.val))
```

<a id="sym-705525"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2294 · function

```
v_int32x16 cv::v_broadcast_element(const v_int32x16 & a)
```

AST · строки 2294–2295

```
2295 Возвращает v_reinterpret_as_s32(v_broadcast_element<i>(v_reinterpret_as_u32(a)))
```

<a id="sym-705526"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2298 · function

```
v_float32x16 cv::v_broadcast_element(const v_float32x16 & a)
```

AST · строки 2298–2299

```
2299 Возвращает v_reinterpret_as_f32(v_broadcast_element<i>(v_reinterpret_as_u32(a)))
```

<a id="sym-705527"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2304 · function

```
void cv::v_load_deinterleave(const uchar * ptr,v_uint8x64 & a,v_uint8x64 & b)
```

AST · строки 2304–2328

```
2306 Объявляет — __m512i ab0 = _mm512_loadu_si512((const __m512i*)ptr);
2307 Объявляет — __m512i ab1 = _mm512_loadu_si512((const __m512i*)(ptr + 64));
2308 Ветка препроцессора — #if CV_AVX_512VBMI
2309   Объявляет — __m512i mask0 = _v512_set_epu8(126, 124, 122, 120, 118, 116, 114, 112, 110, 108, 106, 104, 102, 100, 98, 96, 94, 92, 90, 88, 86, 84, 82, 80, 78, 76, 74, 72, 70, 68, 66, 64, 62, 60, 58, 56, 54, 52, 50, 48, 46, 44, 42, 40, 38, 36, 34, 32, 30, 28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 6, 4, 2, 0);
2313   Объявляет — __m512i mask1 = _v512_set_epu8(127, 125, 123, 121, 119, 117, 115, 113, 111, 109, 107, 105, 103, 101, 99, 97, 95, 93, 91, 89, 87, 85, 83, 81, 79, 77, 75, 73, 71, 69, 67, 65, 63, 61, 59, 57, 55, 53, 51, 49, 47, 45, 43, 41, 39, 37, 35, 33, 31, 29, 27, 25, 23, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 1);
2317   Записывает в a значение v_uint8x64(_mm512_permutex2var_epi8(ab0, mask0, ab1))
2318   Записывает в b значение v_uint8x64(_mm512_permutex2var_epi8(ab0, mask1, ab1))
2319   Ветка препроцессора — #else
2320     Объявляет — __m512i mask0 = _mm512_set4_epi32(0x0f0d0b09, 0x07050301, 0x0e0c0a08, 0x06040200);
2321     Объявляет — __m512i a0b0 = _mm512_shuffle_epi8(ab0, mask0);
2322     Объявляет — __m512i a1b1 = _mm512_shuffle_epi8(ab1, mask0);
2323     Объявляет — __m512i mask1 = _v512_set_epu64(14, 12, 10, 8, 6, 4, 2, 0);
2324     Объявляет — __m512i mask2 = _v512_set_epu64(15, 13, 11, 9, 7, 5, 3, 1);
2325     Записывает в a значение v_uint8x64(_mm512_permutex2var_epi64(a0b0, mask1, a1b1))
2326     Записывает в b значение v_uint8x64(_mm512_permutex2var_epi64(a0b0, mask2, a1b1))
```

<a id="sym-705528"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2330 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x32 & a,v_uint16x32 & b)
```

AST · строки 2330–2340

```
2332 Объявляет — __m512i ab0 = _mm512_loadu_si512((const __m512i*)ptr);
2333 Объявляет — __m512i ab1 = _mm512_loadu_si512((const __m512i*)(ptr + 32));
2334 Объявляет — __m512i mask0 = _v512_set_epu16(62, 60, 58, 56, 54, 52, 50, 48, 46, 44, 42, 40, 38, 36, 34, 32, 30, 28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 6, 4, 2, 0);
2336 Объявляет — __m512i mask1 = _v512_set_epu16(63, 61, 59, 57, 55, 53, 51, 49, 47, 45, 43, 41, 39, 37, 35, 33, 31, 29, 27, 25, 23, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 1);
2338 Записывает в a значение v_uint16x32(_mm512_permutex2var_epi16(ab0, mask0, ab1))
2339 Записывает в b значение v_uint16x32(_mm512_permutex2var_epi16(ab0, mask1, ab1))
```

<a id="sym-705529"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2342 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x16 & a,v_uint32x16 & b)
```

AST · строки 2342–2350

```
2344 Объявляет — __m512i ab0 = _mm512_loadu_si512((const __m512i*)ptr);
2345 Объявляет — __m512i ab1 = _mm512_loadu_si512((const __m512i*)(ptr + 16));
2346 Объявляет — __m512i mask0 = _v512_set_epu32(30, 28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 6, 4, 2, 0);
2347 Объявляет — __m512i mask1 = _v512_set_epu32(31, 29, 27, 25, 23, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 1);
2348 Записывает в a значение v_uint32x16(_mm512_permutex2var_epi32(ab0, mask0, ab1))
2349 Записывает в b значение v_uint32x16(_mm512_permutex2var_epi32(ab0, mask1, ab1))
```

<a id="sym-705530"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2352 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x8 & a,v_uint64x8 & b)
```

AST · строки 2352–2360

```
2354 Объявляет — __m512i ab0 = _mm512_loadu_si512((const __m512i*)ptr);
2355 Объявляет — __m512i ab1 = _mm512_loadu_si512((const __m512i*)(ptr + 8));
2356 Объявляет — __m512i mask0 = _v512_set_epu64(14, 12, 10, 8, 6, 4, 2, 0);
2357 Объявляет — __m512i mask1 = _v512_set_epu64(15, 13, 11, 9, 7, 5, 3, 1);
2358 Записывает в a значение v_uint64x8(_mm512_permutex2var_epi64(ab0, mask0, ab1))
2359 Записывает в b значение v_uint64x8(_mm512_permutex2var_epi64(ab0, mask1, ab1))
```

<a id="sym-705531"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2362 · function

```
void cv::v_load_deinterleave(const uchar * ptr,v_uint8x64 & a,v_uint8x64 & b,v_uint8x64 & c)
```

AST · строки 2362–2414

```
2364 Объявляет — __m512i bgr0 = _mm512_loadu_si512((const __m512i*)ptr);
2365 Объявляет — __m512i bgr1 = _mm512_loadu_si512((const __m512i*)(ptr + 64));
2366 Объявляет — __m512i bgr2 = _mm512_loadu_si512((const __m512i*)(ptr + 128));
2368 Ветка препроцессора — #if CV_AVX_512VBMI2
2369   Объявляет — __m512i mask0 = _v512_set_epu8(126, 123, 120, 117, 114, 111, 108, 105, 102, 99, 96, 93, 90, 87, 84, 81, 78, 75, 72, 69, 66, 63, 60, 57, 54, 51, 48, 45, 42, 39, 36, 33, 30, 27, 24, 21, 18, 15, 12, 9, 6, 3, 0, 62, 59, 56, 53, 50, 47, 44, 41, 38, 35, 32, 29, 26, 23, 20, 17, 14, 11, 8, 5, 2);
2373   Объявляет — __m512i r0b01 = _mm512_permutex2var_epi8(bgr0, mask0, bgr1);
2374   Объявляет — __m512i b1g12 = _mm512_permutex2var_epi8(bgr1, mask0, bgr2);
2375   Объявляет — __m512i r12b2 = _mm512_permutex2var_epi8(bgr1, _v512_set_epu8(125, 122, 119, 116, 113, 110, 107, 104, 101, 98, 95, 92, 89, 86, 83, 80, 77, 74, 71, 68, 65, 127, 124, 121, 118, 115, 112, 109, 106, 103, 100, 97, 94, 91, 88, 85, 82, 79, 76, 73, 70, 67, 64, 61, 58, 55, 52, 49, 46, 43, 40, 37, 34, 31, 28, 25, 22, 19, 16, 13, 10, 7, 4, 1), bgr2);
2380   Записывает в a значение v_uint8x64(_mm512_mask_compress_epi8(r12b2, 0xffffffffffe00000, r0b01))
2381   Записывает в b значение v_uint8x64(_mm512_mask_compress_epi8(b1g12, 0x2492492492492492, bgr0))
2382   Записывает в c значение v_uint8x64(_mm512_mask_expand_epi8(r0b01, 0xffffffffffe00000, r12b2))
2383   Ветка препроцессора — #elif CV_AVX_512VBMI
2384     Объявляет — __m512i b0g0b1 = _mm512_mask_blend_epi8(0xb6db6db6db6db6db, bgr1, bgr0);
2385     Объявляет — __m512i g1r1g2 = _mm512_mask_blend_epi8(0xb6db6db6db6db6db, bgr2, bgr1);
2386     Объявляет — __m512i r2b2r0 = _mm512_mask_blend_epi8(0xb6db6db6db6db6db, bgr0, bgr2);
2387     Записывает в a значение v_uint8x64(_mm512_permutex2var_epi8(b0g0b1, _v512_set_epu8(125, 122, 119, 116, 113, 110, 107, 104, 101, 98, 95, 92, 89, 86, 83, 80, 77, 74, 71, 68, 65, 63, 61, 60, 58, 57, 55, 54, 52, 51, 49, 48, 46, 45, 43, 42, 40, 39, 37, 36, 34, 33, 31, 30, 28, 27, 25, 24, 23, 21, 20, 18, 17, 15, 14, 12, 11, 9, 8, 6, 5, 3, 2, 0), bgr2))
2391     Записывает в b значение v_uint8x64(_mm512_permutex2var_epi8(g1r1g2, _v512_set_epu8( 63, 61, 60, 58, 57, 55, 54, 52, 51, 49, 48, 46, 45, 43, 42, 40, 39, 37, 36, 34, 33, 31, 30, 28, 27, 25, 24, 23, 21, 20, 18, 17, 15, 14, 12, 11, 9, 8, 6, 5, 3, 2, 0, 126, 123, 120, 117, 114, 111, 108, 105, 102, 99, 96, 93, 90, 87, 84, 81, 78, 75, 72, 69, 66), bgr0))
2395     Записывает в c значение v_uint8x64(_mm512_permutex2var_epi8(r2b2r0, _v512_set_epu8( 63, 60, 57, 54, 51, 48, 45, 42, 39, 36, 33, 30, 27, 24, 21, 18, 15, 12, 9, 6, 3, 0, 125, 122, 119, 116, 113, 110, 107, 104, 101, 98, 95, 92, 89, 86, 83, 80, 77, 74, 71, 68, 65, 62, 59, 56, 53, 50, 47, 44, 41, 38, 35, 32, 29, 26, 23, 20, 17, 14, 11, 8, 5, 2), bgr1))
2399     Ветка препроцессора — #else
2400       Объявляет — __m512i mask0 = _v512_set_epu16(61, 58, 55, 52, 49, 46, 43, 40, 37, 34, 63, 60, 57, 54, 51, 48, 45, 42, 39, 36, 33, 30, 27, 24, 21, 18, 15, 12, 9, 6, 3, 0);
2402       Объявляет — __m512i b01g1 = _mm512_permutex2var_epi16(bgr0, mask0, bgr1);
2403       Объявляет — __m512i r12b2 = _mm512_permutex2var_epi16(bgr1, mask0, bgr2);
2404       Объявляет — __m512i g20r0 = _mm512_permutex2var_epi16(bgr2, mask0, bgr0);
2406       Объявляет — __m512i b0g0 = _mm512_mask_blend_epi32(0xf800, b01g1, r12b2);
2407       Объявляет — __m512i r0b1 = _mm512_permutex2var_epi16(bgr1, _v512_set_epu16(42, 41, 40, 39, 38, 37, 36, 35, 34, 33, 32, 29, 26, 23, 20, 17, 14, 11, 8, 5, 2, 53, 52, 51, 50, 49, 48, 47, 46, 45, 44, 43), g20r0);
2409       Объявляет — __m512i g1r1 = _mm512_alignr_epi32(r12b2, g20r0, 11);
2410       Записывает в a значение v_uint8x64(_mm512_mask_blend_epi8(0xAAAAAAAAAAAAAAAA, b0g0, r0b1))
2411       Записывает в c значение v_uint8x64(_mm512_mask_blend_epi8(0xAAAAAAAAAAAAAAAA, r0b1, g1r1))
2412       Записывает в b значение v_uint8x64(_mm512_shuffle_epi8(_mm512_mask_blend_epi8(0xAAAAAAAAAAAAAAAA, g1r1, b0g0), _mm512_set4_epi32(0x0e0f0c0d, 0x0a0b0809, 0x06070405, 0x02030001)))
```

<a id="sym-705532"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2416 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x32 & a,v_uint16x32 & b,v_uint16x32 & c)
```

AST · строки 2416–2432

```
2418 Объявляет — __m512i bgr0 = _mm512_loadu_si512((const __m512i*)ptr);
2419 Объявляет — __m512i bgr1 = _mm512_loadu_si512((const __m512i*)(ptr + 32));
2420 Объявляет — __m512i bgr2 = _mm512_loadu_si512((const __m512i*)(ptr + 64));
2422 Объявляет — __m512i mask0 = _v512_set_epu16(61, 58, 55, 52, 49, 46, 43, 40, 37, 34, 63, 60, 57, 54, 51, 48, 45, 42, 39, 36, 33, 30, 27, 24, 21, 18, 15, 12, 9, 6, 3, 0);
2424 Объявляет — __m512i b01g1 = _mm512_permutex2var_epi16(bgr0, mask0, bgr1);
2425 Объявляет — __m512i r12b2 = _mm512_permutex2var_epi16(bgr1, mask0, bgr2);
2426 Объявляет — __m512i g20r0 = _mm512_permutex2var_epi16(bgr2, mask0, bgr0);
2428 Записывает в a значение v_uint16x32(_mm512_mask_blend_epi32(0xf800, b01g1, r12b2))
2429 Записывает в b значение v_uint16x32(_mm512_permutex2var_epi16(bgr1, _v512_set_epu16(42, 41, 40, 39, 38, 37, 36, 35, 34, 33, 32, 29, 26, 23, 20, 17, 14, 11, 8, 5, 2, 53, 52, 51, 50, 49, 48, 47, 46, 45, 44, 43), g20r0))
2431 Записывает в c значение v_uint16x32(_mm512_alignr_epi32(r12b2, g20r0, 11))
```

<a id="sym-705533"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2434 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x16 & a,v_uint32x16 & b,v_uint32x16 & c)
```

AST · строки 2434–2448

```
2436 Объявляет — __m512i bgr0 = _mm512_loadu_si512((const __m512i*)ptr);
2437 Объявляет — __m512i bgr1 = _mm512_loadu_si512((const __m512i*)(ptr + 16));
2438 Объявляет — __m512i bgr2 = _mm512_loadu_si512((const __m512i*)(ptr + 32));
2440 Объявляет — __m512i mask0 = _v512_set_epu32(29, 26, 23, 20, 17, 30, 27, 24, 21, 18, 15, 12, 9, 6, 3, 0);
2441 Объявляет — __m512i b01r1 = _mm512_permutex2var_epi32(bgr0, mask0, bgr1);
2442 Объявляет — __m512i g12b2 = _mm512_permutex2var_epi32(bgr1, mask0, bgr2);
2443 Объявляет — __m512i r20g0 = _mm512_permutex2var_epi32(bgr2, mask0, bgr0);
2445 Записывает в a значение v_uint32x16(_mm512_mask_blend_epi32(0xf800, b01r1, g12b2))
2446 Записывает в b значение v_uint32x16(_mm512_alignr_epi32(g12b2, r20g0, 11))
2447 Записывает в c значение v_uint32x16(_mm512_permutex2var_epi32(bgr1, _v512_set_epu32(21, 20, 19, 18, 17, 16, 13, 10, 7, 4, 1, 26, 25, 24, 23, 22), r20g0))
```

<a id="sym-705534"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2450 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x8 & a,v_uint64x8 & b,v_uint64x8 & c)
```

AST · строки 2450–2464

```
2452 Объявляет — __m512i bgr0 = _mm512_loadu_si512((const __m512i*)ptr);
2453 Объявляет — __m512i bgr1 = _mm512_loadu_si512((const __m512i*)(ptr + 8));
2454 Объявляет — __m512i bgr2 = _mm512_loadu_si512((const __m512i*)(ptr + 16));
2456 Объявляет — __m512i mask0 = _v512_set_epu64(13, 10, 15, 12, 9, 6, 3, 0);
2457 Объявляет — __m512i b01g1 = _mm512_permutex2var_epi64(bgr0, mask0, bgr1);
2458 Объявляет — __m512i r12b2 = _mm512_permutex2var_epi64(bgr1, mask0, bgr2);
2459 Объявляет — __m512i g20r0 = _mm512_permutex2var_epi64(bgr2, mask0, bgr0);
2461 Записывает в a значение v_uint64x8(_mm512_mask_blend_epi64(0xc0, b01g1, r12b2))
2462 Записывает в c значение v_uint64x8(_mm512_alignr_epi64(r12b2, g20r0, 6))
2463 Записывает в b значение v_uint64x8(_mm512_permutex2var_epi64(bgr1, _v512_set_epu64(10, 9, 8, 5, 2, 13, 12, 11), g20r0))
```

<a id="sym-705535"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2466 · function

```
void cv::v_load_deinterleave(const uchar * ptr,v_uint8x64 & a,v_uint8x64 & b,v_uint8x64 & c,v_uint8x64 & d)
```

AST · строки 2466–2512

```
2468 Объявляет — __m512i bgra0 = _mm512_loadu_si512((const __m512i*)ptr);
2469 Объявляет — __m512i bgra1 = _mm512_loadu_si512((const __m512i*)(ptr + 64));
2470 Объявляет — __m512i bgra2 = _mm512_loadu_si512((const __m512i*)(ptr + 128));
2471 Объявляет — __m512i bgra3 = _mm512_loadu_si512((const __m512i*)(ptr + 192));
2473 Ветка препроцессора — #if CV_AVX_512VBMI
2474   Объявляет — __m512i mask0 = _v512_set_epu8(126, 124, 122, 120, 118, 116, 114, 112, 110, 108, 106, 104, 102, 100, 98, 96, 94, 92, 90, 88, 86, 84, 82, 80, 78, 76, 74, 72, 70, 68, 66, 64, 62, 60, 58, 56, 54, 52, 50, 48, 46, 44, 42, 40, 38, 36, 34, 32, 30, 28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 6, 4, 2, 0);
2478   Объявляет — __m512i mask1 = _v512_set_epu8(127, 125, 123, 121, 119, 117, 115, 113, 111, 109, 107, 105, 103, 101, 99, 97, 95, 93, 91, 89, 87, 85, 83, 81, 79, 77, 75, 73, 71, 69, 67, 65, 63, 61, 59, 57, 55, 53, 51, 49, 47, 45, 43, 41, 39, 37, 35, 33, 31, 29, 27, 25, 23, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 1);
2483   Объявляет — __m512i br01 = _mm512_permutex2var_epi8(bgra0, mask0, bgra1);
2484   Объявляет — __m512i ga01 = _mm512_permutex2var_epi8(bgra0, mask1, bgra1);
2485   Объявляет — __m512i br23 = _mm512_permutex2var_epi8(bgra2, mask0, bgra3);
2486   Объявляет — __m512i ga23 = _mm512_permutex2var_epi8(bgra2, mask1, bgra3);
2488   Записывает в a значение v_uint8x64(_mm512_permutex2var_epi8(br01, mask0, br23))
2489   Записывает в c значение v_uint8x64(_mm512_permutex2var_epi8(br01, mask1, br23))
2490   Записывает в b значение v_uint8x64(_mm512_permutex2var_epi8(ga01, mask0, ga23))
2491   Записывает в d значение v_uint8x64(_mm512_permutex2var_epi8(ga01, mask1, ga23))
2492   Ветка препроцессора — #else
2493     Объявляет — __m512i mask = _mm512_set4_epi32(0x0f0b0703, 0x0e0a0602, 0x0d090501, 0x0c080400);
2494     Объявляет — __m512i b0g0r0a0 = _mm512_shuffle_epi8(bgra0, mask);
2495     Объявляет — __m512i b1g1r1a1 = _mm512_shuffle_epi8(bgra1, mask);
2496     Объявляет — __m512i b2g2r2a2 = _mm512_shuffle_epi8(bgra2, mask);
2497     Объявляет — __m512i b3g3r3a3 = _mm512_shuffle_epi8(bgra3, mask);
2499     Объявляет — __m512i mask0 = _v512_set_epu32(30, 28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 6, 4, 2, 0);
2500     Объявляет — __m512i mask1 = _v512_set_epu32(31, 29, 27, 25, 23, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 1);
2502     Объявляет — __m512i br01 = _mm512_permutex2var_epi32(b0g0r0a0, mask0, b1g1r1a1);
2503     Объявляет — __m512i ga01 = _mm512_permutex2var_epi32(b0g0r0a0, mask1, b1g1r1a1);
2504     Объявляет — __m512i br23 = _mm512_permutex2var_epi32(b2g2r2a2, mask0, b3g3r3a3);
2505     Объявляет — __m512i ga23 = _mm512_permutex2var_epi32(b2g2r2a2, mask1, b3g3r3a3);
2507     Записывает в a значение v_uint8x64(_mm512_permutex2var_epi32(br01, mask0, br23))
2508     Записывает в c значение v_uint8x64(_mm512_permutex2var_epi32(br01, mask1, br23))
2509     Записывает в b значение v_uint8x64(_mm512_permutex2var_epi32(ga01, mask0, ga23))
2510     Записывает в d значение v_uint8x64(_mm512_permutex2var_epi32(ga01, mask1, ga23))
```

<a id="sym-705536"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2514 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x32 & a,v_uint16x32 & b,v_uint16x32 & c,v_uint16x32 & d)
```

AST · строки 2514–2535

```
2516 Объявляет — __m512i bgra0 = _mm512_loadu_si512((const __m512i*)ptr);
2517 Объявляет — __m512i bgra1 = _mm512_loadu_si512((const __m512i*)(ptr + 32));
2518 Объявляет — __m512i bgra2 = _mm512_loadu_si512((const __m512i*)(ptr + 64));
2519 Объявляет — __m512i bgra3 = _mm512_loadu_si512((const __m512i*)(ptr + 96));
2521 Объявляет — __m512i mask0 = _v512_set_epu16(62, 60, 58, 56, 54, 52, 50, 48, 46, 44, 42, 40, 38, 36, 34, 32, 30, 28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 6, 4, 2, 0);
2523 Объявляет — __m512i mask1 = _v512_set_epu16(63, 61, 59, 57, 55, 53, 51, 49, 47, 45, 43, 41, 39, 37, 35, 33, 31, 29, 27, 25, 23, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 1);
2526 Объявляет — __m512i br01 = _mm512_permutex2var_epi16(bgra0, mask0, bgra1);
2527 Объявляет — __m512i ga01 = _mm512_permutex2var_epi16(bgra0, mask1, bgra1);
2528 Объявляет — __m512i br23 = _mm512_permutex2var_epi16(bgra2, mask0, bgra3);
2529 Объявляет — __m512i ga23 = _mm512_permutex2var_epi16(bgra2, mask1, bgra3);
2531 Записывает в a значение v_uint16x32(_mm512_permutex2var_epi16(br01, mask0, br23))
2532 Записывает в c значение v_uint16x32(_mm512_permutex2var_epi16(br01, mask1, br23))
2533 Записывает в b значение v_uint16x32(_mm512_permutex2var_epi16(ga01, mask0, ga23))
2534 Записывает в d значение v_uint16x32(_mm512_permutex2var_epi16(ga01, mask1, ga23))
```

<a id="sym-705537"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2537 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x16 & a,v_uint32x16 & b,v_uint32x16 & c,v_uint32x16 & d)
```

AST · строки 2537–2556

```
2539 Объявляет — __m512i bgra0 = _mm512_loadu_si512((const __m512i*)ptr);
2540 Объявляет — __m512i bgra1 = _mm512_loadu_si512((const __m512i*)(ptr + 16));
2541 Объявляет — __m512i bgra2 = _mm512_loadu_si512((const __m512i*)(ptr + 32));
2542 Объявляет — __m512i bgra3 = _mm512_loadu_si512((const __m512i*)(ptr + 48));
2544 Объявляет — __m512i mask0 = _v512_set_epu32(30, 28, 26, 24, 22, 20, 18, 16, 14, 12, 10, 8, 6, 4, 2, 0);
2545 Объявляет — __m512i mask1 = _v512_set_epu32(31, 29, 27, 25, 23, 21, 19, 17, 15, 13, 11, 9, 7, 5, 3, 1);
2547 Объявляет — __m512i br01 = _mm512_permutex2var_epi32(bgra0, mask0, bgra1);
2548 Объявляет — __m512i ga01 = _mm512_permutex2var_epi32(bgra0, mask1, bgra1);
2549 Объявляет — __m512i br23 = _mm512_permutex2var_epi32(bgra2, mask0, bgra3);
2550 Объявляет — __m512i ga23 = _mm512_permutex2var_epi32(bgra2, mask1, bgra3);
2552 Записывает в a значение v_uint32x16(_mm512_permutex2var_epi32(br01, mask0, br23))
2553 Записывает в c значение v_uint32x16(_mm512_permutex2var_epi32(br01, mask1, br23))
2554 Записывает в b значение v_uint32x16(_mm512_permutex2var_epi32(ga01, mask0, ga23))
2555 Записывает в d значение v_uint32x16(_mm512_permutex2var_epi32(ga01, mask1, ga23))
```

<a id="sym-705538"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2558 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x8 & a,v_uint64x8 & b,v_uint64x8 & c,v_uint64x8 & d)
```

AST · строки 2558–2577

```
2560 Объявляет — __m512i bgra0 = _mm512_loadu_si512((const __m512i*)ptr);
2561 Объявляет — __m512i bgra1 = _mm512_loadu_si512((const __m512i*)(ptr + 8));
2562 Объявляет — __m512i bgra2 = _mm512_loadu_si512((const __m512i*)(ptr + 16));
2563 Объявляет — __m512i bgra3 = _mm512_loadu_si512((const __m512i*)(ptr + 24));
2565 Объявляет — __m512i mask0 = _v512_set_epu64(14, 12, 10, 8, 6, 4, 2, 0);
2566 Объявляет — __m512i mask1 = _v512_set_epu64(15, 13, 11, 9, 7, 5, 3, 1);
2568 Объявляет — __m512i br01 = _mm512_permutex2var_epi64(bgra0, mask0, bgra1);
2569 Объявляет — __m512i ga01 = _mm512_permutex2var_epi64(bgra0, mask1, bgra1);
2570 Объявляет — __m512i br23 = _mm512_permutex2var_epi64(bgra2, mask0, bgra3);
2571 Объявляет — __m512i ga23 = _mm512_permutex2var_epi64(bgra2, mask1, bgra3);
2573 Записывает в a значение v_uint64x8(_mm512_permutex2var_epi64(br01, mask0, br23))
2574 Записывает в c значение v_uint64x8(_mm512_permutex2var_epi64(br01, mask1, br23))
2575 Записывает в b значение v_uint64x8(_mm512_permutex2var_epi64(ga01, mask0, ga23))
2576 Записывает в d значение v_uint64x8(_mm512_permutex2var_epi64(ga01, mask1, ga23))
```

<a id="sym-705539"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2581 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x64 & x,const v_uint8x64 & y,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2581–2601

```
2584 Объявляет — v_uint8x64 low, high;
2585 Вызывает v_zip(x, y, low, high)
2586 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2588   Вызывает _mm512_stream_si512((__m512i*)ptr, low.val)
2589   Вызывает _mm512_stream_si512((__m512i*)(ptr + 64), high.val)
2591 Иначе
2591   Если ( mode == hal::STORE_ALIGNED )
2593     Вызывает _mm512_store_si512((__m512i*)ptr, low.val)
2594     Вызывает _mm512_store_si512((__m512i*)(ptr + 64), high.val)
2596   Иначе
2598     Вызывает _mm512_storeu_si512((__m512i*)ptr, low.val)
2599     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 64), high.val)
```

<a id="sym-705540"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2603 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x32 & x,const v_uint16x32 & y,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2603–2623

```
2606 Объявляет — v_uint16x32 low, high;
2607 Вызывает v_zip(x, y, low, high)
2608 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2610   Вызывает _mm512_stream_si512((__m512i*)ptr, low.val)
2611   Вызывает _mm512_stream_si512((__m512i*)(ptr + 32), high.val)
2613 Иначе
2613   Если ( mode == hal::STORE_ALIGNED )
2615     Вызывает _mm512_store_si512((__m512i*)ptr, low.val)
2616     Вызывает _mm512_store_si512((__m512i*)(ptr + 32), high.val)
2618   Иначе
2620     Вызывает _mm512_storeu_si512((__m512i*)ptr, low.val)
2621     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 32), high.val)
```

<a id="sym-705541"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2625 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x16 & x,const v_uint32x16 & y,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2625–2645

```
2628 Объявляет — v_uint32x16 low, high;
2629 Вызывает v_zip(x, y, low, high)
2630 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2632   Вызывает _mm512_stream_si512((__m512i*)ptr, low.val)
2633   Вызывает _mm512_stream_si512((__m512i*)(ptr + 16), high.val)
2635 Иначе
2635   Если ( mode == hal::STORE_ALIGNED )
2637     Вызывает _mm512_store_si512((__m512i*)ptr, low.val)
2638     Вызывает _mm512_store_si512((__m512i*)(ptr + 16), high.val)
2640   Иначе
2642     Вызывает _mm512_storeu_si512((__m512i*)ptr, low.val)
2643     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 16), high.val)
```

<a id="sym-705542"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2647 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x8 & x,const v_uint64x8 & y,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2647–2667

```
2650 Объявляет — v_uint64x8 low, high;
2651 Вызывает v_zip(x, y, low, high)
2652 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2654   Вызывает _mm512_stream_si512((__m512i*)ptr, low.val)
2655   Вызывает _mm512_stream_si512((__m512i*)(ptr + 8), high.val)
2657 Иначе
2657   Если ( mode == hal::STORE_ALIGNED )
2659     Вызывает _mm512_store_si512((__m512i*)ptr, low.val)
2660     Вызывает _mm512_store_si512((__m512i*)(ptr + 8), high.val)
2662   Иначе
2664     Вызывает _mm512_storeu_si512((__m512i*)ptr, low.val)
2665     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 8), high.val)
```

<a id="sym-705543"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2669 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x64 & a,const v_uint8x64 & b,const v_uint8x64 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2669–2731

```
2672 Ветка препроцессора — #if CV_AVX_512VBMI
2673   Объявляет — __m512i mask0 = _v512_set_epu8(127, 84, 20, 126, 83, 19, 125, 82, 18, 124, 81, 17, 123, 80, 16, 122, 79, 15, 121, 78, 14, 120, 77, 13, 119, 76, 12, 118, 75, 11, 117, 74, 10, 116, 73, 9, 115, 72, 8, 114, 71, 7, 113, 70, 6, 112, 69, 5, 111, 68, 4, 110, 67, 3, 109, 66, 2, 108, 65, 1, 107, 64, 0, 106);
2677   Объявляет — __m512i mask1 = _v512_set_epu8( 21, 42, 105, 20, 41, 104, 19, 40, 103, 18, 39, 102, 17, 38, 101, 16, 37, 100, 15, 36, 99, 14, 35, 98, 13, 34, 97, 12, 33, 96, 11, 32, 95, 10, 31, 94, 9, 30, 93, 8, 29, 92, 7, 28, 91, 6, 27, 90, 5, 26, 89, 4, 25, 88, 3, 24, 87, 2, 23, 86, 1, 22, 85, 0);
2681   Объявляет — __m512i mask2 = _v512_set_epu8(106, 127, 63, 105, 126, 62, 104, 125, 61, 103, 124, 60, 102, 123, 59, 101, 122, 58, 100, 121, 57, 99, 120, 56, 98, 119, 55, 97, 118, 54, 96, 117, 53, 95, 116, 52, 94, 115, 51, 93, 114, 50, 92, 113, 49, 91, 112, 48, 90, 111, 47, 89, 110, 46, 88, 109, 45, 87, 108, 44, 86, 107, 43, 85);
2685   Объявляет — __m512i r2g0r0 = _mm512_permutex2var_epi8(b.val, mask0, c.val);
2686   Объявляет — __m512i b0r1b1 = _mm512_permutex2var_epi8(a.val, mask1, c.val);
2687   Объявляет — __m512i g1b2g2 = _mm512_permutex2var_epi8(a.val, mask2, b.val);
2689   Объявляет — __m512i bgr0 = _mm512_mask_blend_epi8(0x9249249249249249, r2g0r0, b0r1b1);
2690   Объявляет — __m512i bgr1 = _mm512_mask_blend_epi8(0x9249249249249249, b0r1b1, g1b2g2);
2691   Объявляет — __m512i bgr2 = _mm512_mask_blend_epi8(0x9249249249249249, g1b2g2, r2g0r0);
2692   Ветка препроцессора — #else
2693     Объявляет — __m512i g1g0 = _mm512_shuffle_epi8(b.val, _mm512_set4_epi32(0x0e0f0c0d, 0x0a0b0809, 0x06070405, 0x02030001));
2694     Объявляет — __m512i b0g0 = _mm512_mask_blend_epi8(0xAAAAAAAAAAAAAAAA, a.val, g1g0);
2695     Объявляет — __m512i r0b1 = _mm512_mask_blend_epi8(0xAAAAAAAAAAAAAAAA, c.val, a.val);
2696     Объявляет — __m512i g1r1 = _mm512_mask_blend_epi8(0xAAAAAAAAAAAAAAAA, g1g0, c.val);
2698     Объявляет — __m512i mask0 = _v512_set_epu16(42, 10, 31, 41, 9, 30, 40, 8, 29, 39, 7, 28, 38, 6, 27, 37, 5, 26, 36, 4, 25, 35, 3, 24, 34, 2, 23, 33, 1, 22, 32, 0);
2700     Объявляет — __m512i mask1 = _v512_set_epu16(21, 52, 41, 20, 51, 40, 19, 50, 39, 18, 49, 38, 17, 48, 37, 16, 47, 36, 15, 46, 35, 14, 45, 34, 13, 44, 33, 12, 43, 32, 11, 42);
2702     Объявляет — __m512i mask2 = _v512_set_epu16(63, 31, 20, 62, 30, 19, 61, 29, 18, 60, 28, 17, 59, 27, 16, 58, 26, 15, 57, 25, 14, 56, 24, 13, 55, 23, 12, 54, 22, 11, 53, 21);
2704     Объявляет — __m512i b0g0b2 = _mm512_permutex2var_epi16(b0g0, mask0, r0b1);
2705     Объявляет — __m512i r1b1r0 = _mm512_permutex2var_epi16(b0g0, mask1, g1r1);
2706     Объявляет — __m512i g2r2g1 = _mm512_permutex2var_epi16(r0b1, mask2, g1r1);
2708     Объявляет — __m512i bgr0 = _mm512_mask_blend_epi16(0x24924924, b0g0b2, r1b1r0);
2709     Объявляет — __m512i bgr1 = _mm512_mask_blend_epi16(0x24924924, r1b1r0, g2r2g1);
2710     Объявляет — __m512i bgr2 = _mm512_mask_blend_epi16(0x24924924, g2r2g1, b0g0b2);
2713 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2715   Вызывает _mm512_stream_si512((__m512i*)ptr, bgr0)
2716   Вызывает _mm512_stream_si512((__m512i*)(ptr + 64), bgr1)
2717   Вызывает _mm512_stream_si512((__m512i*)(ptr + 128), bgr2)
2719 Иначе
2719   Если ( mode == hal::STORE_ALIGNED )
2721     Вызывает _mm512_store_si512((__m512i*)ptr, bgr0)
2722     Вызывает _mm512_store_si512((__m512i*)(ptr + 64), bgr1)
2723     Вызывает _mm512_store_si512((__m512i*)(ptr + 128), bgr2)
2725   Иначе
2727     Вызывает _mm512_storeu_si512((__m512i*)ptr, bgr0)
2728     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 64), bgr1)
2729     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 128), bgr2)
```

<a id="sym-705544"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2733 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x32 & a,const v_uint16x32 & b,const v_uint16x32 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2733–2768

```
2736 Объявляет — __m512i mask0 = _v512_set_epu16(42, 10, 31, 41, 9, 30, 40, 8, 29, 39, 7, 28, 38, 6, 27, 37, 5, 26, 36, 4, 25, 35, 3, 24, 34, 2, 23, 33, 1, 22, 32, 0);
2738 Объявляет — __m512i mask1 = _v512_set_epu16(21, 52, 41, 20, 51, 40, 19, 50, 39, 18, 49, 38, 17, 48, 37, 16, 47, 36, 15, 46, 35, 14, 45, 34, 13, 44, 33, 12, 43, 32, 11, 42);
2740 Объявляет — __m512i mask2 = _v512_set_epu16(63, 31, 20, 62, 30, 19, 61, 29, 18, 60, 28, 17, 59, 27, 16, 58, 26, 15, 57, 25, 14, 56, 24, 13, 55, 23, 12, 54, 22, 11, 53, 21);
2742 Объявляет — __m512i b0g0b2 = _mm512_permutex2var_epi16(a.val, mask0, b.val);
2743 Объявляет — __m512i r1b1r0 = _mm512_permutex2var_epi16(a.val, mask1, c.val);
2744 Объявляет — __m512i g2r2g1 = _mm512_permutex2var_epi16(b.val, mask2, c.val);
2746 Объявляет — __m512i bgr0 = _mm512_mask_blend_epi16(0x24924924, b0g0b2, r1b1r0);
2747 Объявляет — __m512i bgr1 = _mm512_mask_blend_epi16(0x24924924, r1b1r0, g2r2g1);
2748 Объявляет — __m512i bgr2 = _mm512_mask_blend_epi16(0x24924924, g2r2g1, b0g0b2);
2750 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2752   Вызывает _mm512_stream_si512((__m512i*)ptr, bgr0)
2753   Вызывает _mm512_stream_si512((__m512i*)(ptr + 32), bgr1)
2754   Вызывает _mm512_stream_si512((__m512i*)(ptr + 64), bgr2)
2756 Иначе
2756   Если ( mode == hal::STORE_ALIGNED )
2758     Вызывает _mm512_store_si512((__m512i*)ptr, bgr0)
2759     Вызывает _mm512_store_si512((__m512i*)(ptr + 32), bgr1)
2760     Вызывает _mm512_store_si512((__m512i*)(ptr + 64), bgr2)
2762   Иначе
2764     Вызывает _mm512_storeu_si512((__m512i*)ptr, bgr0)
2765     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 32), bgr1)
2766     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 64), bgr2)
```

<a id="sym-705545"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2770 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x16 & a,const v_uint32x16 & b,const v_uint32x16 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2770–2800

```
2773 Объявляет — __m512i mask0 = _v512_set_epu32(26, 31, 15, 25, 30, 14, 24, 29, 13, 23, 28, 12, 22, 27, 11, 21);
2774 Объявляет — __m512i mask1 = _v512_set_epu32(31, 10, 25, 30, 9, 24, 29, 8, 23, 28, 7, 22, 27, 6, 21, 26);
2775 Объявляет — __m512i g1b2g2 = _mm512_permutex2var_epi32(a.val, mask0, b.val);
2776 Объявляет — __m512i r2r1b1 = _mm512_permutex2var_epi32(a.val, mask1, c.val);
2778 Объявляет — __m512i bgr0 = _mm512_mask_expand_epi32(_mm512_mask_expand_epi32(_mm512_maskz_expand_epi32(0x9249, a.val), 0x2492, b.val), 0x4924, c.val);
2779 Объявляет — __m512i bgr1 = _mm512_mask_blend_epi32(0x9249, r2r1b1, g1b2g2);
2780 Объявляет — __m512i bgr2 = _mm512_mask_blend_epi32(0x9249, g1b2g2, r2r1b1);
2782 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2784   Вызывает _mm512_stream_si512((__m512i*)ptr, bgr0)
2785   Вызывает _mm512_stream_si512((__m512i*)(ptr + 16), bgr1)
2786   Вызывает _mm512_stream_si512((__m512i*)(ptr + 32), bgr2)
2788 Иначе
2788   Если ( mode == hal::STORE_ALIGNED )
2790     Вызывает _mm512_store_si512((__m512i*)ptr, bgr0)
2791     Вызывает _mm512_store_si512((__m512i*)(ptr + 16), bgr1)
2792     Вызывает _mm512_store_si512((__m512i*)(ptr + 32), bgr2)
2794   Иначе
2796     Вызывает _mm512_storeu_si512((__m512i*)ptr, bgr0)
2797     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 16), bgr1)
2798     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 32), bgr2)
```

<a id="sym-705546"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2802 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x8 & a,const v_uint64x8 & b,const v_uint64x8 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2802–2832

```
2805 Объявляет — __m512i mask0 = _v512_set_epu64( 5, 12, 7, 4, 11, 6, 3, 10);
2806 Объявляет — __m512i mask1 = _v512_set_epu64(15, 7, 4, 14, 6, 3, 13, 5);
2807 Объявляет — __m512i r1b1b2 = _mm512_permutex2var_epi64(a.val, mask0, c.val);
2808 Объявляет — __m512i g2r2g1 = _mm512_permutex2var_epi64(b.val, mask1, c.val);
2810 Объявляет — __m512i bgr0 = _mm512_mask_expand_epi64(_mm512_mask_expand_epi64(_mm512_maskz_expand_epi64(0x49, a.val), 0x92, b.val), 0x24, c.val);
2811 Объявляет — __m512i bgr1 = _mm512_mask_blend_epi64(0xdb, g2r2g1, r1b1b2);
2812 Объявляет — __m512i bgr2 = _mm512_mask_blend_epi64(0xdb, r1b1b2, g2r2g1);
2814 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2816   Вызывает _mm512_stream_si512((__m512i*)ptr, bgr0)
2817   Вызывает _mm512_stream_si512((__m512i*)(ptr + 8), bgr1)
2818   Вызывает _mm512_stream_si512((__m512i*)(ptr + 16), bgr2)
2820 Иначе
2820   Если ( mode == hal::STORE_ALIGNED )
2822     Вызывает _mm512_store_si512((__m512i*)ptr, bgr0)
2823     Вызывает _mm512_store_si512((__m512i*)(ptr + 8), bgr1)
2824     Вызывает _mm512_store_si512((__m512i*)(ptr + 16), bgr2)
2826   Иначе
2828     Вызывает _mm512_storeu_si512((__m512i*)ptr, bgr0)
2829     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 8), bgr1)
2830     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 16), bgr2)
```

<a id="sym-705547"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2834 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x64 & a,const v_uint8x64 & b,const v_uint8x64 & c,const v_uint8x64 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2834–2866

```
2838 Объявляет — v_uint8x64 br01, br23, ga01, ga23;
2839 Вызывает v_zip(a, c, br01, br23)
2840 Вызывает v_zip(b, d, ga01, ga23)
2841 Объявляет — v_uint8x64 bgra0, bgra1, bgra2, bgra3;
2842 Вызывает v_zip(br01, ga01, bgra0, bgra1)
2843 Вызывает v_zip(br23, ga23, bgra2, bgra3)
2845 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2847   Вызывает _mm512_stream_si512((__m512i*)ptr, bgra0.val)
2848   Вызывает _mm512_stream_si512((__m512i*)(ptr + 64), bgra1.val)
2849   Вызывает _mm512_stream_si512((__m512i*)(ptr + 128), bgra2.val)
2850   Вызывает _mm512_stream_si512((__m512i*)(ptr + 192), bgra3.val)
2852 Иначе
2852   Если ( mode == hal::STORE_ALIGNED )
2854     Вызывает _mm512_store_si512((__m512i*)ptr, bgra0.val)
2855     Вызывает _mm512_store_si512((__m512i*)(ptr + 64), bgra1.val)
2856     Вызывает _mm512_store_si512((__m512i*)(ptr + 128), bgra2.val)
2857     Вызывает _mm512_store_si512((__m512i*)(ptr + 192), bgra3.val)
2859   Иначе
2861     Вызывает _mm512_storeu_si512((__m512i*)ptr, bgra0.val)
2862     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 64), bgra1.val)
2863     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 128), bgra2.val)
2864     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 192), bgra3.val)
```

<a id="sym-705548"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2868 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x32 & a,const v_uint16x32 & b,const v_uint16x32 & c,const v_uint16x32 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2868–2900

```
2872 Объявляет — v_uint16x32 br01, br23, ga01, ga23;
2873 Вызывает v_zip(a, c, br01, br23)
2874 Вызывает v_zip(b, d, ga01, ga23)
2875 Объявляет — v_uint16x32 bgra0, bgra1, bgra2, bgra3;
2876 Вызывает v_zip(br01, ga01, bgra0, bgra1)
2877 Вызывает v_zip(br23, ga23, bgra2, bgra3)
2879 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2881   Вызывает _mm512_stream_si512((__m512i*)ptr, bgra0.val)
2882   Вызывает _mm512_stream_si512((__m512i*)(ptr + 32), bgra1.val)
2883   Вызывает _mm512_stream_si512((__m512i*)(ptr + 64), bgra2.val)
2884   Вызывает _mm512_stream_si512((__m512i*)(ptr + 96), bgra3.val)
2886 Иначе
2886   Если ( mode == hal::STORE_ALIGNED )
2888     Вызывает _mm512_store_si512((__m512i*)ptr, bgra0.val)
2889     Вызывает _mm512_store_si512((__m512i*)(ptr + 32), bgra1.val)
2890     Вызывает _mm512_store_si512((__m512i*)(ptr + 64), bgra2.val)
2891     Вызывает _mm512_store_si512((__m512i*)(ptr + 96), bgra3.val)
2893   Иначе
2895     Вызывает _mm512_storeu_si512((__m512i*)ptr, bgra0.val)
2896     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 32), bgra1.val)
2897     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 64), bgra2.val)
2898     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 96), bgra3.val)
```

<a id="sym-705549"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2902 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x16 & a,const v_uint32x16 & b,const v_uint32x16 & c,const v_uint32x16 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2902–2934

```
2906 Объявляет — v_uint32x16 br01, br23, ga01, ga23;
2907 Вызывает v_zip(a, c, br01, br23)
2908 Вызывает v_zip(b, d, ga01, ga23)
2909 Объявляет — v_uint32x16 bgra0, bgra1, bgra2, bgra3;
2910 Вызывает v_zip(br01, ga01, bgra0, bgra1)
2911 Вызывает v_zip(br23, ga23, bgra2, bgra3)
2913 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2915   Вызывает _mm512_stream_si512((__m512i*)ptr, bgra0.val)
2916   Вызывает _mm512_stream_si512((__m512i*)(ptr + 16), bgra1.val)
2917   Вызывает _mm512_stream_si512((__m512i*)(ptr + 32), bgra2.val)
2918   Вызывает _mm512_stream_si512((__m512i*)(ptr + 48), bgra3.val)
2920 Иначе
2920   Если ( mode == hal::STORE_ALIGNED )
2922     Вызывает _mm512_store_si512((__m512i*)ptr, bgra0.val)
2923     Вызывает _mm512_store_si512((__m512i*)(ptr + 16), bgra1.val)
2924     Вызывает _mm512_store_si512((__m512i*)(ptr + 32), bgra2.val)
2925     Вызывает _mm512_store_si512((__m512i*)(ptr + 48), bgra3.val)
2927   Иначе
2929     Вызывает _mm512_storeu_si512((__m512i*)ptr, bgra0.val)
2930     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 16), bgra1.val)
2931     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 32), bgra2.val)
2932     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 48), bgra3.val)
```

<a id="sym-705550"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 2936 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x8 & a,const v_uint64x8 & b,const v_uint64x8 & c,const v_uint64x8 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2936–2968

```
2940 Объявляет — v_uint64x8 br01, br23, ga01, ga23;
2941 Вызывает v_zip(a, c, br01, br23)
2942 Вызывает v_zip(b, d, ga01, ga23)
2943 Объявляет — v_uint64x8 bgra0, bgra1, bgra2, bgra3;
2944 Вызывает v_zip(br01, ga01, bgra0, bgra1)
2945 Вызывает v_zip(br23, ga23, bgra2, bgra3)
2947 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2949   Вызывает _mm512_stream_si512((__m512i*)ptr, bgra0.val)
2950   Вызывает _mm512_stream_si512((__m512i*)(ptr + 8), bgra1.val)
2951   Вызывает _mm512_stream_si512((__m512i*)(ptr + 16), bgra2.val)
2952   Вызывает _mm512_stream_si512((__m512i*)(ptr + 24), bgra3.val)
2954 Иначе
2954   Если ( mode == hal::STORE_ALIGNED )
2956     Вызывает _mm512_store_si512((__m512i*)ptr, bgra0.val)
2957     Вызывает _mm512_store_si512((__m512i*)(ptr + 8), bgra1.val)
2958     Вызывает _mm512_store_si512((__m512i*)(ptr + 16), bgra2.val)
2959     Вызывает _mm512_store_si512((__m512i*)(ptr + 24), bgra3.val)
2961   Иначе
2963     Вызывает _mm512_storeu_si512((__m512i*)ptr, bgra0.val)
2964     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 8), bgra1.val)
2965     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 16), bgra2.val)
2966     Вызывает _mm512_storeu_si512((__m512i*)(ptr + 24), bgra3.val)
```

<a id="sym-705551"></a>

## cv::OPENCV_HAL_IMPL_AVX512_LOADSTORE_INTERLEAVE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3021 · function

```
cv::OPENCV_HAL_IMPL_AVX512_LOADSTORE_INTERLEAVE(v_int8x64,schar,s8,v_uint8x64,uchar,u8)
```

Границы Ctags · строки 3021–3031

```
3031 Возвращает (int64)_mm512_movepi8_mask(a.val)
```

<a id="sym-705552"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3032 · function

```
int cv::v_signmask(const v_int16x32 & a)
```

AST · строки 3032–3032

```
3032 Возвращает (int)_mm512_cmp_epi16_mask(a.val, _mm512_setzero_si512(), _MM_CMPINT_LT)
```

<a id="sym-705553"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3033 · function

```
int cv::v_signmask(const v_int32x16 & a)
```

AST · строки 3033–3033

```
3033 Возвращает (int)_mm512_cmp_epi32_mask(a.val, _mm512_setzero_si512(), _MM_CMPINT_LT)
```

<a id="sym-705554"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3034 · function

```
int cv::v_signmask(const v_int64x8 & a)
```

AST · строки 3034–3034

```
3034 Возвращает (int)_mm512_cmp_epi64_mask(a.val, _mm512_setzero_si512(), _MM_CMPINT_LT)
```

<a id="sym-705555"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3036 · function

```
int64 cv::v_signmask(const v_uint8x64 & a)
```

AST · строки 3036–3036

```
3036 Возвращает v_signmask(v_reinterpret_as_s8(a))
```

<a id="sym-705556"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3037 · function

```
int cv::v_signmask(const v_uint16x32 & a)
```

AST · строки 3037–3037

```
3037 Возвращает v_signmask(v_reinterpret_as_s16(a))
```

<a id="sym-705557"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3038 · function

```
int cv::v_signmask(const v_uint32x16 & a)
```

AST · строки 3038–3038

```
3038 Возвращает v_signmask(v_reinterpret_as_s32(a))
```

<a id="sym-705558"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3039 · function

```
int cv::v_signmask(const v_uint64x8 & a)
```

AST · строки 3039–3039

```
3039 Возвращает v_signmask(v_reinterpret_as_s64(a))
```

<a id="sym-705559"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3040 · function

```
int cv::v_signmask(const v_float32x16 & a)
```

AST · строки 3040–3040

```
3040 Возвращает v_signmask(v_reinterpret_as_s32(a))
```

<a id="sym-705560"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3041 · function

```
int cv::v_signmask(const v_float64x8 & a)
```

AST · строки 3041–3041

```
3041 Возвращает v_signmask(v_reinterpret_as_s64(a))
```

<a id="sym-705561"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3044 · function

```
bool cv::v_check_all(const v_int8x64 & a)
```

AST · строки 3044–3044

```
3044 Возвращает !(bool)_mm512_cmp_epi8_mask(a.val, _mm512_setzero_si512(), _MM_CMPINT_NLT)
```

<a id="sym-705562"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3045 · function

```
bool cv::v_check_any(const v_int8x64 & a)
```

AST · строки 3045–3045

```
3045 Возвращает (bool)_mm512_movepi8_mask(a.val)
```

<a id="sym-705563"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3046 · function

```
bool cv::v_check_all(const v_int16x32 & a)
```

AST · строки 3046–3046

```
3046 Возвращает !(bool)_mm512_cmp_epi16_mask(a.val, _mm512_setzero_si512(), _MM_CMPINT_NLT)
```

<a id="sym-705564"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3047 · function

```
bool cv::v_check_any(const v_int16x32 & a)
```

AST · строки 3047–3047

```
3047 Возвращает (bool)_mm512_cmp_epi16_mask(a.val, _mm512_setzero_si512(), _MM_CMPINT_LT)
```

<a id="sym-705565"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3048 · function

```
bool cv::v_check_all(const v_int32x16 & a)
```

AST · строки 3048–3048

```
3048 Возвращает !(bool)_mm512_cmp_epi32_mask(a.val, _mm512_setzero_si512(), _MM_CMPINT_NLT)
```

<a id="sym-705566"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3049 · function

```
bool cv::v_check_any(const v_int32x16 & a)
```

AST · строки 3049–3049

```
3049 Возвращает (bool)_mm512_cmp_epi32_mask(a.val, _mm512_setzero_si512(), _MM_CMPINT_LT)
```

<a id="sym-705567"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3050 · function

```
bool cv::v_check_all(const v_int64x8 & a)
```

AST · строки 3050–3050

```
3050 Возвращает !(bool)_mm512_cmp_epi64_mask(a.val, _mm512_setzero_si512(), _MM_CMPINT_NLT)
```

<a id="sym-705568"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3051 · function

```
bool cv::v_check_any(const v_int64x8 & a)
```

AST · строки 3051–3051

```
3051 Возвращает (bool)_mm512_cmp_epi64_mask(a.val, _mm512_setzero_si512(), _MM_CMPINT_LT)
```

<a id="sym-705569"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3053 · function

```
bool cv::v_check_all(const v_float32x16 & a)
```

AST · строки 3053–3053

```
3053 Возвращает v_check_all(v_reinterpret_as_s32(a))
```

<a id="sym-705570"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3054 · function

```
bool cv::v_check_any(const v_float32x16 & a)
```

AST · строки 3054–3054

```
3054 Возвращает v_check_any(v_reinterpret_as_s32(a))
```

<a id="sym-705571"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3055 · function

```
bool cv::v_check_all(const v_float64x8 & a)
```

AST · строки 3055–3055

```
3055 Возвращает v_check_all(v_reinterpret_as_s64(a))
```

<a id="sym-705572"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3056 · function

```
bool cv::v_check_any(const v_float64x8 & a)
```

AST · строки 3056–3056

```
3056 Возвращает v_check_any(v_reinterpret_as_s64(a))
```

<a id="sym-705573"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3057 · function

```
bool cv::v_check_all(const v_uint8x64 & a)
```

AST · строки 3057–3057

```
3057 Возвращает v_check_all(v_reinterpret_as_s8(a))
```

<a id="sym-705574"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3058 · function

```
bool cv::v_check_all(const v_uint16x32 & a)
```

AST · строки 3058–3058

```
3058 Возвращает v_check_all(v_reinterpret_as_s16(a))
```

<a id="sym-705575"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3059 · function

```
bool cv::v_check_all(const v_uint32x16 & a)
```

AST · строки 3059–3059

```
3059 Возвращает v_check_all(v_reinterpret_as_s32(a))
```

<a id="sym-705576"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3060 · function

```
bool cv::v_check_all(const v_uint64x8 & a)
```

AST · строки 3060–3060

```
3060 Возвращает v_check_all(v_reinterpret_as_s64(a))
```

<a id="sym-705577"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3061 · function

```
bool cv::v_check_any(const v_uint8x64 & a)
```

AST · строки 3061–3061

```
3061 Возвращает v_check_any(v_reinterpret_as_s8(a))
```

<a id="sym-705578"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3062 · function

```
bool cv::v_check_any(const v_uint16x32 & a)
```

AST · строки 3062–3062

```
3062 Возвращает v_check_any(v_reinterpret_as_s16(a))
```

<a id="sym-705579"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3063 · function

```
bool cv::v_check_any(const v_uint32x16 & a)
```

AST · строки 3063–3063

```
3063 Возвращает v_check_any(v_reinterpret_as_s32(a))
```

<a id="sym-705580"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3064 · function

```
bool cv::v_check_any(const v_uint64x8 & a)
```

AST · строки 3064–3064

```
3064 Возвращает v_check_any(v_reinterpret_as_s64(a))
```

<a id="sym-705581"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3066 · function

```
int cv::v_scan_forward(const v_int8x64 & a)
```

AST · строки 3066–3071

```
3068 Объявляет — int64 mask = _mm512_movepi8_mask(a.val);
3069 Объявляет — int mask32 = (int)mask;
3070 Возвращает mask != 0 ? mask32 != 0 ? trailingZeros32(mask32) : 32 + trailingZeros32((int)(mask >> 32)) : 0
```

<a id="sym-705582"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3072 · function

```
int cv::v_scan_forward(const v_uint8x64 & a)
```

AST · строки 3072–3072

```
3072 Возвращает v_scan_forward(v_reinterpret_as_s8(a))
```

<a id="sym-705583"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3073 · function

```
int cv::v_scan_forward(const v_int16x32 & a)
```

AST · строки 3073–3073

```
3073 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s16(a)))
```

<a id="sym-705584"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3074 · function

```
int cv::v_scan_forward(const v_uint16x32 & a)
```

AST · строки 3074–3074

```
3074 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s16(a)))
```

<a id="sym-705585"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3075 · function

```
int cv::v_scan_forward(const v_int32x16 & a)
```

AST · строки 3075–3075

```
3075 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s16(a))) / 2
```

<a id="sym-705586"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3076 · function

```
int cv::v_scan_forward(const v_uint32x16 & a)
```

AST · строки 3076–3076

```
3076 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s16(a))) / 2
```

<a id="sym-705587"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3077 · function

```
int cv::v_scan_forward(const v_float32x16 & a)
```

AST · строки 3077–3077

```
3077 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s16(a))) / 2
```

<a id="sym-705588"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3078 · function

```
int cv::v_scan_forward(const v_int64x8 & a)
```

AST · строки 3078–3078

```
3078 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s16(a))) / 4
```

<a id="sym-705589"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3079 · function

```
int cv::v_scan_forward(const v_uint64x8 & a)
```

AST · строки 3079–3079

```
3079 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s16(a))) / 4
```

<a id="sym-705590"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3080 · function

```
int cv::v_scan_forward(const v_float64x8 & a)
```

AST · строки 3080–3080

```
3080 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s16(a))) / 4
```

<a id="sym-705591"></a>

## cv::v512_cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_avx512.hpp, строка 3082 · function

```
void cv::v512_cleanup()
```

Передаёт управление _mm256_zeroall без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3082–3082

```
3082 Вызывает _mm256_zeroall()
```

<a id="sym-705592"></a>

## cv::v_reg::v_reg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 379 · function

```
cv::v_reg::v_reg(const _Tp * ptr)
```

AST · строки 379–379

```
379 Цикл — for( int i = 0; i < n; i++ )
379   Записывает в s[i] значение ptr[i]
```

<a id="sym-705593"></a>

## cv::v_reg::v_reg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 384 · function

```
cv::v_reg::v_reg(_Tp s0,_Tp s1)
```

AST · строки 384–384

```
384 Записывает в s[0] значение s0
384 Записывает в s[1] значение s1
```

<a id="sym-705594"></a>

## cv::v_reg::v_reg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 389 · function

```
cv::v_reg::v_reg(_Tp s0,_Tp s1,_Tp s2,_Tp s3)
```

AST · строки 389–389

```
389 Записывает в s[0] значение s0
389 Записывает в s[1] значение s1
389 Записывает в s[2] значение s2
389 Записывает в s[3] значение s3
```

<a id="sym-705595"></a>

## cv::v_reg::v_reg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 394 · function

```
cv::v_reg::v_reg(_Tp s0,_Tp s1,_Tp s2,_Tp s3,_Tp s4,_Tp s5,_Tp s6,_Tp s7)
```

AST · строки 394–399

```
397 Записывает в s[0] значение s0
397 Записывает в s[1] значение s1
397 Записывает в s[2] значение s2
397 Записывает в s[3] значение s3
398 Записывает в s[4] значение s4
398 Записывает в s[5] значение s5
398 Записывает в s[6] значение s6
398 Записывает в s[7] значение s7
```

<a id="sym-705596"></a>

## cv::v_reg::v_reg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 404 · function

```
cv::v_reg::v_reg(_Tp s0,_Tp s1,_Tp s2,_Tp s3,_Tp s4,_Tp s5,_Tp s6,_Tp s7,_Tp s8,_Tp s9,_Tp s10,_Tp s11,_Tp s12,_Tp s13,_Tp s14,_Tp s15)
```

AST · строки 404–413

```
409 Записывает в s[0] значение s0
409 Записывает в s[1] значение s1
409 Записывает в s[2] значение s2
409 Записывает в s[3] значение s3
410 Записывает в s[4] значение s4
410 Записывает в s[5] значение s5
410 Записывает в s[6] значение s6
410 Записывает в s[7] значение s7
411 Записывает в s[8] значение s8
411 Записывает в s[9] значение s9
411 Записывает в s[10] значение s10
411 Записывает в s[11] значение s11
412 Записывает в s[12] значение s12
412 Записывает в s[13] значение s13
412 Записывает в s[14] значение s14
412 Записывает в s[15] значение s15
```

<a id="sym-705597"></a>

## cv::v_reg::v_reg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 418 · function

```
cv::v_reg::v_reg()
```

AST · строки 418–418

```
418 Пустое тело функции.
```

<a id="sym-705598"></a>

## cv::v_reg::v_reg

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 421 · function

```
cv::v_reg::v_reg(const v_reg<_Tp,n> & r)
```

AST · строки 421–425

```
423 Цикл — for( int i = 0; i < n; i++ )
424   Записывает в s[i] значение r.s[i]
```

<a id="sym-705599"></a>

## cv::v_reg::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 436 · function

```
_Tp cv::v_reg::get0() const
```

Возвращает результат индексирования s значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа s.

AST · строки 436–436

```
436 Возвращает s[0]
```

<a id="sym-705600"></a>

## cv::v_reg::get

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 439 · function

```
_Tp cv::v_reg::get(const int i) const
```

Возвращает результат индексирования s значением i. Проверка допустимости индекса внутри оператора [] зависит от типа s.

AST · строки 439–439

```
439 Возвращает s[i]
```

<a id="sym-705601"></a>

## cv::v_reg::high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 440 · function

```
v_reg<_Tp,n> cv::v_reg::high() const
```

AST · строки 440–450

```
442 Объявляет — v_reg<_Tp, n> c;
443 Объявляет — int i;
444 Цикл — for( i = 0; i < n/2; i++ )
446   Записывает в c.s[i] значение s[i+(n/2)]
447   Записывает в c.s[i+(n/2)] значение 0
449 Возвращает c
```

<a id="sym-705602"></a>

## cv::v_reg::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 452 · function

```
v_reg<_Tp,n> cv::v_reg::zero()
```

AST · строки 452–458

```
454 Объявляет — v_reg<_Tp, n> c;
455 Цикл — for( int i = 0; i < n; i++ )
456   Записывает в c.s[i] значение (_Tp)0
457 Возвращает c
```

<a id="sym-705603"></a>

## cv::v_reg::all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 460 · function

```
v_reg<_Tp,n> cv::v_reg::all(_Tp s)
```

AST · строки 460–466

```
462 Объявляет — v_reg<_Tp, n> c;
463 Цикл — for( int i = 0; i < n; i++ )
464   Записывает в c.s[i] значение s
465 Возвращает c
```

<a id="sym-705604"></a>

## cv::v_reg::reinterpret_as

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 468 · function

```
v_reg<_Tp2,n2> cv::v_reg::reinterpret_as() const
```

AST · строки 468–474

```
470 Объявляет — size_t bytes = std::min(sizeof(_Tp2)*n2, sizeof(_Tp)*n);
471 Объявляет — v_reg<_Tp2, n2> c;
472 Вызывает std::memcpy(&c.s[0], &s[0], bytes)
473 Возвращает c
```

<a id="sym-705605"></a>

## cv::v_reg::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 476 · function

```
v_reg & cv::v_reg::operator =(const v_reg<_Tp,n> & r)
```

Границы Ctags · строки 476–481

```
478 Цикл — for( int i = 0; i < n; i++ )
479   Записывает в s[i] значение r.s[i]
480 Возвращает *this
```

<a id="sym-705606"></a>

## cv::operator +

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 572 · prototype

```
CV_INLINE v_reg<_Tp,n> cv::operator +(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Add values

For all types.
```

<a id="sym-705607"></a>

## cv::operator +=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 573 · prototype

```
CV_INLINE v_reg<_Tp,n> & cv::operator +=(v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Add values

For all types.
```

<a id="sym-705608"></a>

## cv::operator -

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 578 · prototype

```
CV_INLINE v_reg<_Tp,n> cv::operator -(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Subtract values

For all types.
```

<a id="sym-705609"></a>

## cv::operator -=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 579 · prototype

```
CV_INLINE v_reg<_Tp,n> & cv::operator -=(v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Subtract values

For all types.
```

<a id="sym-705610"></a>

## cv::operator *

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 584 · prototype

```
CV_INLINE v_reg<_Tp,n> cv::operator *(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Multiply values

For 16- and 32-bit integer types and floating types.
```

<a id="sym-705611"></a>

## cv::operator *=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 585 · prototype

```
CV_INLINE v_reg<_Tp,n> & cv::operator *=(v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Multiply values

For 16- and 32-bit integer types and floating types.
```

<a id="sym-705612"></a>

## cv::operator /

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 590 · prototype

```
CV_INLINE v_reg<_Tp,n> cv::operator /(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Divide values

For floating types only.
```

<a id="sym-705613"></a>

## cv::operator /=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 591 · prototype

```
CV_INLINE v_reg<_Tp,n> & cv::operator /=(v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Divide values

For floating types only.
```

<a id="sym-705614"></a>

## cv::operator &

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 597 · prototype

```
CV_INLINE v_reg<_Tp,n> cv::operator &(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Bitwise AND

Only for integer types.
```

<a id="sym-705615"></a>

## cv::operator &=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 598 · prototype

```
CV_INLINE v_reg<_Tp,n> & cv::operator &=(v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Bitwise AND

Only for integer types.
```

<a id="sym-705616"></a>

## cv::operator |

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 603 · prototype

```
CV_INLINE v_reg<_Tp,n> cv::operator |(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Bitwise OR

Only for integer types.
```

<a id="sym-705617"></a>

## cv::operator |=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 604 · prototype

```
CV_INLINE v_reg<_Tp,n> & cv::operator |=(v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Bitwise OR

Only for integer types.
```

<a id="sym-705618"></a>

## cv::operator ^

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 609 · prototype

```
CV_INLINE v_reg<_Tp,n> cv::operator ^(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Bitwise XOR

Only for integer types.
```

<a id="sym-705619"></a>

## cv::operator ^=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 610 · prototype

```
CV_INLINE v_reg<_Tp,n> & cv::operator ^=(v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Комментарий исходника

```
@brief Bitwise XOR

Only for integer types.
```

<a id="sym-705620"></a>

## cv::operator ~

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 615 · prototype

```
CV_INLINE v_reg<_Tp,n> cv::operator ~(const v_reg<_Tp,n> & a)
```

Комментарий исходника

```
@brief Bitwise NOT

Only for integer types.
```

<a id="sym-705621"></a>

## cv::OPENCV_HAL_IMPL_MATH_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 721 · prototype

```
cv::OPENCV_HAL_IMPL_MATH_FUNC(v_sqrt,std::sqrt,_Tp)
```

[Одноимённые определения макроса](macros.md#macro-1605)

Комментарий исходника

```
@brief Square root of elements

Only for floating point types.
```

<a id="sym-705622"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 827 · function

```
v_reg<typename V_TypeTraits<_Tp>::abs_type,n> cv::v_popcount(const v_reg<_Tp,n> & a)
```

AST · строки 827–833

```
829 Объявляет — v_reg<typename V_TypeTraits<_Tp>::abs_type, n> b = v_reg<typename V_TypeTraits<_Tp>::abs_type, n>::zero();
830 Цикл — for (int i = 0; i < n*(int)sizeof(_Tp); i++)
831   Обновляет b.s[i/sizeof(_Tp)] операцией += с popCountTable[v_reinterpret_as_u8(a).s[i]]
832 Возвращает b
```

<a id="sym-705623"></a>

## cv::v_minmax

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 838 · function

```
void cv::v_minmax(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,v_reg<_Tp,n> & minval,v_reg<_Tp,n> & maxval)
```

AST · строки 838–846

```
841 Цикл — for( int i = 0; i < n; i++ )
843   Записывает в minval.s[i] значение std::min(a.s[i], b.s[i])
844   Записывает в maxval.s[i] значение std::max(a.s[i], b.s[i])
```

<a id="sym-705624"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 893 · function

```
cv::v_not_nan(const v_reg<float,n> & a)
```

AST · строки 893–900

```
895 Операция — typedef typename V_TypeTraits<float>::int_type itype;
896 Объявляет — v_reg<float, n> c;
897 Цикл — for (int i = 0; i < n; i++)
898   Записывает в c.s[i] значение V_TypeTraits<float>::reinterpret_from_int((itype)-(int)(a.s[i] == a.s[i]))
899 Возвращает c
```

<a id="sym-705625"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 902 · function

```
v_reg<double,n> cv::v_not_nan(const v_reg<double,n> & a)
```

AST · строки 902–909

```
904 Операция — typedef typename V_TypeTraits<double>::int_type itype;
905 Объявляет — v_reg<double, n> c;
906 Цикл — for (int i = 0; i < n; i++)
907   Записывает в c.s[i] значение V_TypeTraits<double>::reinterpret_from_int((itype)-(int)(a.s[i] == a.s[i]))
908 Возвращает c
```

<a id="sym-705626"></a>

## cv::_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 940 · function

```
cv::_absdiff(T a,T b)
```

AST · строки 940–943

```
942 Возвращает a > b ? a - b : b - a
```

<a id="sym-705627"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 956 · function

```
v_reg<typename V_TypeTraits<_Tp>::abs_type,n> cv::v_absdiff(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 956–968

```
958 Операция — typedef typename V_TypeTraits<_Tp>::abs_type rtype;
959 Объявляет — v_reg<rtype, n> c;
960 Объявляет — const rtype mask = (rtype)(std::numeric_limits<_Tp>::is_signed ? (1 << (sizeof(rtype)*8 - 1)) : 0);
961 Цикл — for( int i = 0; i < n; i++ )
963   Объявляет — rtype ua = a.s[i] ^ mask;
964   Объявляет — rtype ub = b.s[i] ^ mask;
965   Записывает в c.s[i] значение _absdiff(ua, ub)
967 Возвращает c
```

<a id="sym-705628"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 973 · function

```
v_reg<float,n> cv::v_absdiff(const v_reg<float,n> & a,const v_reg<float,n> & b)
```

AST · строки 973–979

```
975 Объявляет — v_reg<float, n> c;
976 Цикл — for( int i = 0; i < c.nlanes; i++ )
977   Записывает в c.s[i] значение _absdiff(a.s[i], b.s[i])
978 Возвращает c
```

<a id="sym-705629"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 984 · function

```
v_reg<double,n> cv::v_absdiff(const v_reg<double,n> & a,const v_reg<double,n> & b)
```

AST · строки 984–990

```
986 Объявляет — v_reg<double, n> c;
987 Цикл — for( int i = 0; i < c.nlanes; i++ )
988   Записывает в c.s[i] значение _absdiff(a.s[i], b.s[i])
989 Возвращает c
```

<a id="sym-705630"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 997 · function

```
v_reg<_Tp,n> cv::v_absdiffs(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 997–1003

```
999 Объявляет — v_reg<_Tp, n> c;
1000 Цикл — for( int i = 0; i < n; i++)
1001   Записывает в c.s[i] значение saturate_cast<_Tp>(std::abs(a.s[i] - b.s[i]))
1002 Возвращает c
```

<a id="sym-705631"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1010 · function

```
v_reg<_Tp,n> cv::v_invsqrt(const v_reg<_Tp,n> & a)
```

AST · строки 1010–1016

```
1012 Объявляет — v_reg<_Tp, n> c;
1013 Цикл — for( int i = 0; i < n; i++ )
1014   Записывает в c.s[i] значение 1.f/std::sqrt(a.s[i])
1015 Возвращает c
```

<a id="sym-705632"></a>

## cv::v_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1023 · function

```
v_reg<_Tp,n> cv::v_magnitude(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 1023–1029

```
1025 Объявляет — v_reg<_Tp, n> c;
1026 Цикл — for( int i = 0; i < n; i++ )
1027   Записывает в c.s[i] значение std::sqrt(a.s[i]*a.s[i] + b.s[i]*b.s[i])
1028 Возвращает c
```

<a id="sym-705633"></a>

## cv::v_sqr_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1036 · function

```
v_reg<_Tp,n> cv::v_sqr_magnitude(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 1036–1042

```
1038 Объявляет — v_reg<_Tp, n> c;
1039 Цикл — for( int i = 0; i < n; i++ )
1040   Записывает в c.s[i] значение a.s[i]*a.s[i] + b.s[i]*b.s[i]
1041 Возвращает c
```

<a id="sym-705634"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1049 · function

```
v_reg<_Tp,n> cv::v_fma(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,const v_reg<_Tp,n> & c)
```

AST · строки 1049–1056

```
1052 Объявляет — v_reg<_Tp, n> d;
1053 Цикл — for( int i = 0; i < n; i++ )
1054   Записывает в d.s[i] значение a.s[i]*b.s[i] + c.s[i]
1055 Возвращает d
```

<a id="sym-705635"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1060 · function

```
v_reg<_Tp,n> cv::v_muladd(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,const v_reg<_Tp,n> & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1060–1064

```
1063 Возвращает v_fma(a, b, c)
```

<a id="sym-705636"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1080 · function

```
v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> cv::v_dotprod(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 1080–1087

```
1082 Операция — typedef typename V_TypeTraits<_Tp>::w_type w_type;
1083 Объявляет — v_reg<w_type, n/2> c;
1084 Цикл — for( int i = 0; i < (n/2); i++ )
1085   Записывает в c.s[i] значение (w_type)a.s[i*2]*b.s[i*2] + (w_type)a.s[i*2+1]*b.s[i*2+1]
1086 Возвращает c
```

<a id="sym-705637"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1101 · function

```
v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> cv::v_dotprod(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,const v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> & c)
```

AST · строки 1101–1109

```
1104 Операция — typedef typename V_TypeTraits<_Tp>::w_type w_type;
1105 Объявляет — v_reg<w_type, n/2> s;
1106 Цикл — for( int i = 0; i < (n/2); i++ )
1107   Записывает в s.s[i] значение (w_type)a.s[i*2]*b.s[i*2] + (w_type)a.s[i*2+1]*b.s[i*2+1] + c.s[i]
1108 Возвращает s
```

<a id="sym-705638"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1119 · function

```
v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> cv::v_dotprod_fast(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1119–1120

```
1120 Возвращает v_dotprod(a, b)
```

<a id="sym-705639"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1127 · function

```
v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> cv::v_dotprod_fast(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,const v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> & c)
```

Возвращает результат v_dotprod с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1127–1129

```
1129 Возвращает v_dotprod(a, b, c)
```

<a id="sym-705640"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1145 · function

```
v_reg<typename V_TypeTraits<_Tp>::q_type,n/4> cv::v_dotprod_expand(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 1145–1153

```
1147 Операция — typedef typename V_TypeTraits<_Tp>::q_type q_type;
1148 Объявляет — v_reg<q_type, n/4> s;
1149 Цикл — for( int i = 0; i < (n/4); i++ )
1150   Записывает в s.s[i] значение (q_type)a.s[i*4 ]*b.s[i*4 ] + (q_type)a.s[i*4 + 1]*b.s[i*4 + 1] + (q_type)a.s[i*4 + 2]*b.s[i*4 + 2] + (q_type)a.s[i*4 + 3]*b.s[i*4 + 3]
1152 Возвращает s
```

<a id="sym-705641"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1167 · function

```
v_reg<typename V_TypeTraits<_Tp>::q_type,n/4> cv::v_dotprod_expand(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,const v_reg<typename V_TypeTraits<_Tp>::q_type,n/4> & c)
```

AST · строки 1167–1176

```
1170 Операция — typedef typename V_TypeTraits<_Tp>::q_type q_type;
1171 Объявляет — v_reg<q_type, n/4> s;
1172 Цикл — for( int i = 0; i < (n/4); i++ )
1173   Записывает в s.s[i] значение (q_type)a.s[i*4 ]*b.s[i*4 ] + (q_type)a.s[i*4 + 1]*b.s[i*4 + 1] + (q_type)a.s[i*4 + 2]*b.s[i*4 + 2] + (q_type)a.s[i*4 + 3]*b.s[i*4 + 3] + c.s[i]
1175 Возвращает s
```

<a id="sym-705642"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1188 · function

```
v_reg<typename V_TypeTraits<_Tp>::q_type,n/4> cv::v_dotprod_expand_fast(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1188–1189

```
1189 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705643"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1196 · function

```
v_reg<typename V_TypeTraits<_Tp>::q_type,n/4> cv::v_dotprod_expand_fast(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,const v_reg<typename V_TypeTraits<_Tp>::q_type,n/4> & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1196–1198

```
1198 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705644"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1219 · function

```
void cv::v_mul_expand(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> & c,v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> & d)
```

AST · строки 1219–1229

```
1223 Операция — typedef typename V_TypeTraits<_Tp>::w_type w_type;
1224 Цикл — for( int i = 0; i < (n/2); i++ )
1226   Записывает в c.s[i] значение (w_type)a.s[i]*b.s[i]
1227   Записывает в d.s[i] значение (w_type)a.s[i+(n/2)]*b.s[i+(n/2)]
```

<a id="sym-705645"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1236 · function

```
v_reg<_Tp,n> cv::v_mul_hi(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 1236–1243

```
1238 Операция — typedef typename V_TypeTraits<_Tp>::w_type w_type;
1239 Объявляет — v_reg<_Tp, n> c;
1240 Цикл — for (int i = 0; i < n; i++)
1241   Записывает в c.s[i] значение (_Tp)(((w_type)a.s[i] * b.s[i]) >> sizeof(_Tp)*8)
1242 Возвращает c
```

<a id="sym-705646"></a>

## cv::v_hsum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1246 · function

```
void cv::v_hsum(const v_reg<_Tp,n> & a,v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> & c)
```

AST · строки 1246–1254

```
1249 Операция — typedef typename V_TypeTraits<_Tp>::w_type w_type;
1250 Цикл — for( int i = 0; i < (n/2); i++ )
1252   Записывает в c.s[i] значение (w_type)a.s[i*2] + a.s[i*2+1]
```

<a id="sym-705647"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1338 · function

```
cv::v_reduce_sum(const v_reg<_Tp,n> & a)
```

AST · строки 1338–1344

```
1340 Объявляет — typename V_TypeTraits<_Tp>::sum_type c = a.s[0];
1341 Цикл — for( int i = 1; i < n; i++ )
1342   Обновляет c операцией += с a.s[i]
1343 Возвращает c
```

<a id="sym-705648"></a>

## cv::v_reduce_sum4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1356 · function

```
v_reg<float,n> cv::v_reduce_sum4(const v_reg<float,n> & a,const v_reg<float,n> & b,const v_reg<float,n> & c,const v_reg<float,n> & d)
```

AST · строки 1356–1368

```
1359 Объявляет — v_reg<float, n> r;
1360 Цикл — for(int i = 0; i < (n/4); i++)
1362   Записывает в r.s[i*4 + 0] значение a.s[i*4 + 0] + a.s[i*4 + 1] + a.s[i*4 + 2] + a.s[i*4 + 3]
1363   Записывает в r.s[i*4 + 1] значение b.s[i*4 + 0] + b.s[i*4 + 1] + b.s[i*4 + 2] + b.s[i*4 + 3]
1364   Записывает в r.s[i*4 + 2] значение c.s[i*4 + 0] + c.s[i*4 + 1] + c.s[i*4 + 2] + c.s[i*4 + 3]
1365   Записывает в r.s[i*4 + 3] значение d.s[i*4 + 0] + d.s[i*4 + 1] + d.s[i*4 + 2] + d.s[i*4 + 3]
1367 Возвращает r
```

<a id="sym-705649"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1377 · function

```
V_TypeTraits<typename V_TypeTraits<_Tp>::abs_type>::sum_type cv::v_reduce_sad(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 1377–1383

```
1379 Объявляет — typename V_TypeTraits< typename V_TypeTraits<_Tp>::abs_type >::sum_type c = _absdiff(a.s[0], b.s[0]);
1380 Цикл — for (int i = 1; i < n; i++)
1381   Обновляет c операцией += с _absdiff(a.s[i], b.s[i])
1382 Возвращает c
```

<a id="sym-705650"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1395 · function

```
int cv::v_signmask(const v_reg<_Tp,n> & a)
```

AST · строки 1395–1401

```
1397 Объявляет — int mask = 0;
1398 Цикл — for( int i = 0; i < n; i++ )
1399   Обновляет mask операцией |= с (V_TypeTraits<_Tp>::reinterpret_int(a.s[i]) < 0) << i
1400 Возвращает mask
```

<a id="sym-705651"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1412 · function

```
int cv::v_scan_forward(const v_reg<_Tp,n> & a)
```

AST · строки 1412–1418

```
1414 Цикл — for (int i = 0; i < n; i++)
1415   Если (V_TypeTraits<_Tp>::reinterpret_int(a.s[i]) < 0)
1416     Возвращает i
1417 Возвращает 0
```

<a id="sym-705652"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1424 · function

```
bool cv::v_check_all(const v_reg<_Tp,n> & a)
```

AST · строки 1424–1430

```
1426 Цикл — for( int i = 0; i < n; i++ )
1427   Если ( V_TypeTraits<_Tp>::reinterpret_int(a.s[i]) >= 0 )
1428     Возвращает false
1429 Возвращает true
```

<a id="sym-705653"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1436 · function

```
bool cv::v_check_any(const v_reg<_Tp,n> & a)
```

AST · строки 1436–1442

```
1438 Цикл — for( int i = 0; i < n; i++ )
1439   Если ( V_TypeTraits<_Tp>::reinterpret_int(a.s[i]) < 0 )
1440     Возвращает true
1441 Возвращает false
```

<a id="sym-705654"></a>

## cv::v_select

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1454 · function

```
v_reg<_Tp,n> cv::v_select(const v_reg<_Tp,n> & mask,const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 1454–1467

```
1457 Операция — typedef V_TypeTraits<_Tp> Traits;
1458 Операция — typedef typename Traits::int_type int_type;
1459 Объявляет — v_reg<_Tp, n> c;
1460 Цикл — for( int i = 0; i < n; i++ )
1462   Объявляет — int_type m = Traits::reinterpret_int(mask.s[i]);
1463   Вызывает CV_DbgAssert(m == 0 || m == (~(int_type)0))
1464   Записывает в c.s[i] значение m ? a.s[i] : b.s[i]
1466 Возвращает c
```

<a id="sym-705655"></a>

## cv::v_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1477 · function

```
void cv::v_expand(const v_reg<_Tp,n> & a,v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> & b0,v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> & b1)
```

AST · строки 1477–1486

```
1481 Цикл — for( int i = 0; i < (n/2); i++ )
1483   Записывает в b0.s[i] значение a.s[i]
1484   Записывает в b1.s[i] значение a.s[i+(n/2)]
```

<a id="sym-705656"></a>

## cv::v_expand_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1499 · function

```
v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> cv::v_expand_low(const v_reg<_Tp,n> & a)
```

AST · строки 1499–1505

```
1501 Объявляет — v_reg<typename V_TypeTraits<_Tp>::w_type, n/2> b;
1502 Цикл — for( int i = 0; i < (n/2); i++ )
1503   Записывает в b.s[i] значение a.s[i]
1504 Возвращает b
```

<a id="sym-705657"></a>

## cv::v_expand_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1518 · function

```
v_reg<typename V_TypeTraits<_Tp>::w_type,n/2> cv::v_expand_high(const v_reg<_Tp,n> & a)
```

AST · строки 1518–1524

```
1520 Объявляет — v_reg<typename V_TypeTraits<_Tp>::w_type, n/2> b;
1521 Цикл — for( int i = 0; i < (n/2); i++ )
1522   Записывает в b.s[i] значение a.s[i+(n/2)]
1523 Возвращает b
```

<a id="sym-705658"></a>

## cv::v_reinterpret_as_int

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1528 · function

```
v_reg<typename V_TypeTraits<_Tp>::int_type,n> cv::v_reinterpret_as_int(const v_reg<_Tp,n> & a)
```

AST · строки 1528–1534

```
1530 Объявляет — v_reg<typename V_TypeTraits<_Tp>::int_type, n> c;
1531 Цикл — for( int i = 0; i < n; i++ )
1532   Записывает в c.s[i] значение V_TypeTraits<_Tp>::reinterpret_int(a.s[i])
1533 Возвращает c
```

<a id="sym-705659"></a>

## cv::v_reinterpret_as_uint

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1537 · function

```
v_reg<typename V_TypeTraits<_Tp>::uint_type,n> cv::v_reinterpret_as_uint(const v_reg<_Tp,n> & a)
```

AST · строки 1537–1543

```
1539 Объявляет — v_reg<typename V_TypeTraits<_Tp>::uint_type, n> c;
1540 Цикл — for( int i = 0; i < n; i++ )
1541   Записывает в c.s[i] значение V_TypeTraits<_Tp>::reinterpret_uint(a.s[i])
1542 Возвращает c
```

<a id="sym-705660"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1557 · function

```
void cv::v_zip(const v_reg<_Tp,n> & a0,const v_reg<_Tp,n> & a1,v_reg<_Tp,n> & b0,v_reg<_Tp,n> & b1)
```

AST · строки 1557–1571

```
1560 Объявляет — int i;
1561 Цикл — for( i = 0; i < n/2; i++ )
1563   Записывает в b0.s[i*2] значение a0.s[i]
1564   Записывает в b0.s[i*2+1] значение a1.s[i]
1566 Цикл — for( ; i < n; i++ )
1568   Записывает в b1.s[i*2-n] значение a0.s[i]
1569   Записывает в b1.s[i*2-n+1] значение a1.s[i]
```

<a id="sym-705661"></a>

## cv::v_load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1587 · function

```
v_reg<_Tp,simd128_width/sizeof (_Tp)> cv::v_load(const _Tp * ptr)
```

AST · строки 1587–1593

```
1589 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1590   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
1592 Возвращает v_reg<_Tp, simd128_width / sizeof(_Tp)>(ptr)
```

<a id="sym-705662"></a>

## cv::v256_load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1611 · function

```
v_reg<_Tp,simd256_width/sizeof (_Tp)> cv::v256_load(const _Tp * ptr)
```

AST · строки 1611–1617

```
1613 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1614   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
1616 Возвращает v_reg<_Tp, simd256_width / sizeof(_Tp)>(ptr)
```

<a id="sym-705663"></a>

## cv::v512_load

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1636 · function

```
v_reg<_Tp,simd512_width/sizeof (_Tp)> cv::v512_load(const _Tp * ptr)
```

AST · строки 1636–1642

```
1638 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1639   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
1641 Возвращает v_reg<_Tp, simd512_width / sizeof(_Tp)>(ptr)
```

<a id="sym-705664"></a>

## cv::v_load_aligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1652 · function

```
v_reg<_Tp,simd128_width/sizeof (_Tp)> cv::v_load_aligned(const _Tp * ptr)
```

AST · строки 1652–1656

```
1654 Вызывает CV_Assert(isAligned<sizeof(v_reg<_Tp, simd128_width / sizeof(_Tp)>)>(ptr))
1655 Возвращает v_reg<_Tp, simd128_width / sizeof(_Tp)>(ptr)
```

<a id="sym-705665"></a>

## cv::v256_load_aligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1667 · function

```
v_reg<_Tp,simd256_width/sizeof (_Tp)> cv::v256_load_aligned(const _Tp * ptr)
```

AST · строки 1667–1671

```
1669 Вызывает CV_Assert(isAligned<sizeof(v_reg<_Tp, simd256_width / sizeof(_Tp)>)>(ptr))
1670 Возвращает v_reg<_Tp, simd256_width / sizeof(_Tp)>(ptr)
```

<a id="sym-705666"></a>

## cv::v512_load_aligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1683 · function

```
v_reg<_Tp,simd512_width/sizeof (_Tp)> cv::v512_load_aligned(const _Tp * ptr)
```

AST · строки 1683–1687

```
1685 Вызывает CV_Assert(isAligned<sizeof(v_reg<_Tp, simd512_width / sizeof(_Tp)>)>(ptr))
1686 Возвращает v_reg<_Tp, simd512_width / sizeof(_Tp)>(ptr)
```

<a id="sym-705667"></a>

## cv::v_load_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1702 · function

```
v_reg<_Tp,simd128_width/sizeof (_Tp)> cv::v_load_low(const _Tp * ptr)
```

AST · строки 1702–1713

```
1704 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1705   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
1707 Объявляет — v_reg<_Tp, simd128_width / sizeof(_Tp)> c;
1708 Цикл — for( int i = 0; i < c.nlanes/2; i++ )
1710   Записывает в c.s[i] значение ptr[i]
1712 Возвращает c
```

<a id="sym-705668"></a>

## cv::v256_load_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1729 · function

```
v_reg<_Tp,simd256_width/sizeof (_Tp)> cv::v256_load_low(const _Tp * ptr)
```

AST · строки 1729–1740

```
1731 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1732   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
1734 Объявляет — v_reg<_Tp, simd256_width / sizeof(_Tp)> c;
1735 Цикл — for (int i = 0; i < c.nlanes / 2; i++)
1737   Записывает в c.s[i] значение ptr[i]
1739 Возвращает c
```

<a id="sym-705669"></a>

## cv::v512_load_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1757 · function

```
v_reg<_Tp,simd512_width/sizeof (_Tp)> cv::v512_load_low(const _Tp * ptr)
```

AST · строки 1757–1768

```
1759 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1760   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
1762 Объявляет — v_reg<_Tp, simd512_width / sizeof(_Tp)> c;
1763 Цикл — for (int i = 0; i < c.nlanes / 2; i++)
1765   Записывает в c.s[i] значение ptr[i]
1767 Возвращает c
```

<a id="sym-705670"></a>

## cv::v_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1784 · function

```
v_reg<_Tp,simd128_width/sizeof (_Tp)> cv::v_load_halves(const _Tp * loptr,const _Tp * hiptr)
```

AST · строки 1784–1797

```
1786 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1787   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(loptr))
1788   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(hiptr))
1790 Объявляет — v_reg<_Tp, simd128_width / sizeof(_Tp)> c;
1791 Цикл — for( int i = 0; i < c.nlanes/2; i++ )
1793   Записывает в c.s[i] значение loptr[i]
1794   Записывает в c.s[i+c.nlanes/2] значение hiptr[i]
1796 Возвращает c
```

<a id="sym-705671"></a>

## cv::v256_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1814 · function

```
v_reg<_Tp,simd256_width/sizeof (_Tp)> cv::v256_load_halves(const _Tp * loptr,const _Tp * hiptr)
```

AST · строки 1814–1827

```
1816 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1817   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(loptr))
1818   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(hiptr))
1820 Объявляет — v_reg<_Tp, simd256_width / sizeof(_Tp)> c;
1821 Цикл — for (int i = 0; i < c.nlanes / 2; i++)
1823   Записывает в c.s[i] значение loptr[i]
1824   Записывает в c.s[i + c.nlanes / 2] значение hiptr[i]
1826 Возвращает c
```

<a id="sym-705672"></a>

## cv::v512_load_halves

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1845 · function

```
v_reg<_Tp,simd512_width/sizeof (_Tp)> cv::v512_load_halves(const _Tp * loptr,const _Tp * hiptr)
```

AST · строки 1845–1858

```
1847 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1848   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(loptr))
1849   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(hiptr))
1851 Объявляет — v_reg<_Tp, simd512_width / sizeof(_Tp)> c;
1852 Цикл — for (int i = 0; i < c.nlanes / 2; i++)
1854   Записывает в c.s[i] значение loptr[i]
1855   Записывает в c.s[i + c.nlanes / 2] значение hiptr[i]
1857 Возвращает c
```

<a id="sym-705673"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1875 · function

```
v_reg<typename V_TypeTraits<_Tp>::w_type,simd128_width/sizeof (typename V_TypeTraits<_Tp>::w_type)> cv::v_load_expand(const _Tp * ptr)
```

AST · строки 1875–1887

```
1877 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1878   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
1880 Операция — typedef typename V_TypeTraits<_Tp>::w_type w_type;
1881 Объявляет — v_reg<w_type, simd128_width / sizeof(w_type)> c;
1882 Цикл — for( int i = 0; i < c.nlanes; i++ )
1884   Записывает в c.s[i] значение ptr[i]
1886 Возвращает c
```

<a id="sym-705674"></a>

## cv::v256_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1905 · function

```
v_reg<typename V_TypeTraits<_Tp>::w_type,simd256_width/sizeof (typename V_TypeTraits<_Tp>::w_type)> cv::v256_load_expand(const _Tp * ptr)
```

AST · строки 1905–1917

```
1907 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1908   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
1910 Операция — typedef typename V_TypeTraits<_Tp>::w_type w_type;
1911 Объявляет — v_reg<w_type, simd256_width / sizeof(w_type)> c;
1912 Цикл — for (int i = 0; i < c.nlanes; i++)
1914   Записывает в c.s[i] значение ptr[i]
1916 Возвращает c
```

<a id="sym-705675"></a>

## cv::v512_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1936 · function

```
v_reg<typename V_TypeTraits<_Tp>::w_type,simd512_width/sizeof (typename V_TypeTraits<_Tp>::w_type)> cv::v512_load_expand(const _Tp * ptr)
```

AST · строки 1936–1948

```
1938 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1939   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
1941 Операция — typedef typename V_TypeTraits<_Tp>::w_type w_type;
1942 Объявляет — v_reg<w_type, simd512_width / sizeof(w_type)> c;
1943 Цикл — for (int i = 0; i < c.nlanes; i++)
1945   Записывает в c.s[i] значение ptr[i]
1947 Возвращает c
```

<a id="sym-705676"></a>

## cv::v_load_expand_q

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1964 · function

```
v_reg<typename V_TypeTraits<_Tp>::q_type,simd128_width/sizeof (typename V_TypeTraits<_Tp>::q_type)> cv::v_load_expand_q(const _Tp * ptr)
```

AST · строки 1964–1976

```
1966 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1967   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
1969 Операция — typedef typename V_TypeTraits<_Tp>::q_type q_type;
1970 Объявляет — v_reg<q_type, simd128_width / sizeof(q_type)> c;
1971 Цикл — for( int i = 0; i < c.nlanes; i++ )
1973   Записывает в c.s[i] значение ptr[i]
1975 Возвращает c
```

<a id="sym-705677"></a>

## cv::v256_load_expand_q

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 1993 · function

```
v_reg<typename V_TypeTraits<_Tp>::q_type,simd256_width/sizeof (typename V_TypeTraits<_Tp>::q_type)> cv::v256_load_expand_q(const _Tp * ptr)
```

AST · строки 1993–2005

```
1995 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
1996   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
1998 Операция — typedef typename V_TypeTraits<_Tp>::q_type q_type;
1999 Объявляет — v_reg<q_type, simd256_width / sizeof(q_type)> c;
2000 Цикл — for (int i = 0; i < c.nlanes; i++)
2002   Записывает в c.s[i] значение ptr[i]
2004 Возвращает c
```

<a id="sym-705678"></a>

## cv::v512_load_expand_q

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2023 · function

```
v_reg<typename V_TypeTraits<_Tp>::q_type,simd512_width/sizeof (typename V_TypeTraits<_Tp>::q_type)> cv::v512_load_expand_q(const _Tp * ptr)
```

AST · строки 2023–2035

```
2025 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
2026   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
2028 Операция — typedef typename V_TypeTraits<_Tp>::q_type q_type;
2029 Объявляет — v_reg<q_type, simd512_width / sizeof(q_type)> c;
2030 Цикл — for (int i = 0; i < c.nlanes; i++)
2032   Записывает в c.s[i] значение ptr[i]
2034 Возвращает c
```

<a id="sym-705679"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2046 · function

```
void cv::v_load_deinterleave(const _Tp * ptr,v_reg<_Tp,n> & a,v_reg<_Tp,n> & b)
```

AST · строки 2046–2058

```
2049 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
2050   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
2052 Объявляет — int i, i2;
2053 Цикл — for( i = i2 = 0; i < n; i++, i2 += 2 )
2055   Записывает в a.s[i] значение ptr[i2]
2056   Записывает в b.s[i] значение ptr[i2+1]
```

<a id="sym-705680"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2068 · function

```
void cv::v_load_deinterleave(const _Tp * ptr,v_reg<_Tp,n> & a,v_reg<_Tp,n> & b,v_reg<_Tp,n> & c)
```

AST · строки 2068–2081

```
2071 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
2072   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
2074 Объявляет — int i, i3;
2075 Цикл — for( i = i3 = 0; i < n; i++, i3 += 3 )
2077   Записывает в a.s[i] значение ptr[i3]
2078   Записывает в b.s[i] значение ptr[i3+1]
2079   Записывает в c.s[i] значение ptr[i3+2]
```

<a id="sym-705681"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2092 · function

```
void cv::v_load_deinterleave(const _Tp * ptr,v_reg<_Tp,n> & a,v_reg<_Tp,n> & b,v_reg<_Tp,n> & c,v_reg<_Tp,n> & d)
```

AST · строки 2092–2107

```
2096 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
2097   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
2099 Объявляет — int i, i4;
2100 Цикл — for( i = i4 = 0; i < n; i++, i4 += 4 )
2102   Записывает в a.s[i] значение ptr[i4]
2103   Записывает в b.s[i] значение ptr[i4+1]
2104   Записывает в c.s[i] значение ptr[i4+2]
2105   Записывает в d.s[i] значение ptr[i4+3]
```

<a id="sym-705682"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2118 · function

```
void cv::v_store_interleave(_Tp * ptr,const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2118–2131

```
2122 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
2123   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
2125 Объявляет — int i, i2;
2126 Цикл — for( i = i2 = 0; i < n; i++, i2 += 2 )
2128   Записывает в ptr[i2] значение a.s[i]
2129   Записывает в ptr[i2+1] значение b.s[i]
```

<a id="sym-705683"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2142 · function

```
void cv::v_store_interleave(_Tp * ptr,const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,const v_reg<_Tp,n> & c,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2142–2156

```
2146 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
2147   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
2149 Объявляет — int i, i3;
2150 Цикл — for( i = i3 = 0; i < n; i++, i3 += 3 )
2152   Записывает в ptr[i3] значение a.s[i]
2153   Записывает в ptr[i3+1] значение b.s[i]
2154   Записывает в ptr[i3+2] значение c.s[i]
```

<a id="sym-705684"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2166 · function

```
void cv::v_store_interleave(_Tp * ptr,const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,const v_reg<_Tp,n> & c,const v_reg<_Tp,n> & d,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2166–2182

```
2171 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
2172   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
2174 Объявляет — int i, i4;
2175 Цикл — for( i = i4 = 0; i < n; i++, i4 += 4 )
2177   Записывает в ptr[i4] значение a.s[i]
2178   Записывает в ptr[i4+1] значение b.s[i]
2179   Записывает в ptr[i4+2] значение c.s[i]
2180   Записывает в ptr[i4+3] значение d.s[i]
```

<a id="sym-705685"></a>

## cv::v_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2193 · function

```
void cv::v_store(_Tp * ptr,const v_reg<_Tp,n> & a)
```

AST · строки 2193–2200

```
2195 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
2196   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
2198 Цикл — for( int i = 0; i < n; i++ )
2199   Записывает в ptr[i] значение a.s[i]
```

<a id="sym-705686"></a>

## cv::v_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2203 · function

```
void cv::v_store(_Tp * ptr,const v_reg<_Tp,n> & a,hal::StoreMode)
```

AST · строки 2203–2209

```
2205 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
2206   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
2208 Вызывает v_store(ptr, a)
```

<a id="sym-705687"></a>

## cv::v_store_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2219 · function

```
void cv::v_store_low(_Tp * ptr,const v_reg<_Tp,n> & a)
```

AST · строки 2219–2226

```
2221 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
2222   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
2224 Цикл — for( int i = 0; i < (n/2); i++ )
2225   Записывает в ptr[i] значение a.s[i]
```

<a id="sym-705688"></a>

## cv::v_store_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2236 · function

```
void cv::v_store_high(_Tp * ptr,const v_reg<_Tp,n> & a)
```

AST · строки 2236–2243

```
2238 Ветка препроцессора — #if CV_STRONG_ALIGNMENT
2239   Вызывает CV_Assert(isAligned<sizeof(_Tp)>(ptr))
2241 Цикл — for( int i = 0; i < (n/2); i++ )
2242   Записывает в ptr[i] значение a.s[i+(n/2)]
```

<a id="sym-705689"></a>

## cv::v_store_aligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2254 · function

```
void cv::v_store_aligned(_Tp * ptr,const v_reg<_Tp,n> & a)
```

AST · строки 2254–2258

```
2256 Вызывает CV_Assert(isAligned<sizeof(v_reg<_Tp, n>)>(ptr))
2257 Вызывает v_store(ptr, a)
```

<a id="sym-705690"></a>

## cv::v_store_aligned_nocache

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2261 · function

```
void cv::v_store_aligned_nocache(_Tp * ptr,const v_reg<_Tp,n> & a)
```

AST · строки 2261–2265

```
2263 Вызывает CV_Assert(isAligned<sizeof(v_reg<_Tp, n>)>(ptr))
2264 Вызывает v_store(ptr, a)
```

<a id="sym-705691"></a>

## cv::v_store_aligned

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2268 · function

```
void cv::v_store_aligned(_Tp * ptr,const v_reg<_Tp,n> & a,hal::StoreMode)
```

AST · строки 2268–2272

```
2270 Вызывает CV_Assert(isAligned<sizeof(v_reg<_Tp, n>)>(ptr))
2271 Вызывает v_store(ptr, a)
```

<a id="sym-705692"></a>

## cv::v_combine_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2285 · function

```
v_reg<_Tp,n> cv::v_combine_low(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 2285–2294

```
2287 Объявляет — v_reg<_Tp, n> c;
2288 Цикл — for( int i = 0; i < (n/2); i++ )
2290   Записывает в c.s[i] значение a.s[i]
2291   Записывает в c.s[i+(n/2)] значение b.s[i]
2293 Возвращает c
```

<a id="sym-705693"></a>

## cv::v_combine_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2307 · function

```
v_reg<_Tp,n> cv::v_combine_high(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 2307–2316

```
2309 Объявляет — v_reg<_Tp, n> c;
2310 Цикл — for( int i = 0; i < (n/2); i++ )
2312   Записывает в c.s[i] значение a.s[i+(n/2)]
2313   Записывает в c.s[i+(n/2)] значение b.s[i+(n/2)]
2315 Возвращает c
```

<a id="sym-705694"></a>

## cv::v_recombine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2325 · function

```
void cv::v_recombine(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b,v_reg<_Tp,n> & low,v_reg<_Tp,n> & high)
```

AST · строки 2325–2335

```
2328 Цикл — for( int i = 0; i < (n/2); i++ )
2330   Записывает в low.s[i] значение a.s[i]
2331   Записывает в low.s[i+(n/2)] значение b.s[i]
2332   Записывает в high.s[i] значение a.s[i+(n/2)]
2333   Записывает в high.s[i+(n/2)] значение b.s[i+(n/2)]
```

<a id="sym-705695"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2346 · function

```
v_reg<_Tp,n> cv::v_reverse(const v_reg<_Tp,n> & a)
```

AST · строки 2346–2352

```
2348 Объявляет — v_reg<_Tp, n> c;
2349 Цикл — for( int i = 0; i < n; i++ )
2350   Записывает в c.s[i] значение a.s[n-i-1]
2351 Возвращает c
```

<a id="sym-705696"></a>

## cv::v_extract

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2374 · function

```
v_reg<_Tp,n> cv::v_extract(const v_reg<_Tp,n> & a,const v_reg<_Tp,n> & b)
```

AST · строки 2374–2384

```
2376 Объявляет — v_reg<_Tp, n> r;
2377 Объявляет — const int shift = n - s;
2378 Объявляет — int i = 0;
2379 Цикл — for (; i < shift; ++i)
2380   Записывает в r.s[i] значение a.s[i+s]
2381 Цикл — for (; i < n; ++i)
2382   Записывает в r.s[i] значение b.s[i-shift]
2383 Возвращает r
```

<a id="sym-705697"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2400 · function

```
_Tp cv::v_extract_n(const v_reg<_Tp,n> & v)
```

AST · строки 2400–2404

```
2402 Вызывает CV_DbgAssert(s >= 0 && s < n)
2403 Возвращает v.s[s]
```

<a id="sym-705698"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2416 · function

```
v_reg<_Tp,n> cv::v_broadcast_element(const v_reg<_Tp,n> & a)
```

AST · строки 2416–2420

```
2418 Вызывает CV_DbgAssert(i >= 0 && i < n)
2419 Возвращает v_reg<_Tp, n>::all(a.s[i])
```

<a id="sym-705699"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2427 · function

```
v_reg<int,n> cv::v_round(const v_reg<float,n> & a)
```

AST · строки 2427–2433

```
2429 Объявляет — v_reg<int, n> c;
2430 Цикл — for( int i = 0; i < n; i++ )
2431   Записывает в c.s[i] значение cvRound(a.s[i])
2432 Возвращает c
```

<a id="sym-705700"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2436 · function

```
v_reg<int,n * 2> cv::v_round(const v_reg<double,n> & a,const v_reg<double,n> & b)
```

AST · строки 2436–2445

```
2438 Объявляет — v_reg<int, n*2> c;
2439 Цикл — for( int i = 0; i < n; i++ )
2441   Записывает в c.s[i] значение cvRound(a.s[i])
2442   Записывает в c.s[i+n] значение cvRound(b.s[i])
2444 Возвращает c
```

<a id="sym-705701"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2452 · function

```
v_reg<int,n> cv::v_floor(const v_reg<float,n> & a)
```

AST · строки 2452–2458

```
2454 Объявляет — v_reg<int, n> c;
2455 Цикл — for( int i = 0; i < n; i++ )
2456   Записывает в c.s[i] значение cvFloor(a.s[i])
2457 Возвращает c
```

<a id="sym-705702"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2465 · function

```
v_reg<int,n> cv::v_ceil(const v_reg<float,n> & a)
```

AST · строки 2465–2471

```
2467 Объявляет — v_reg<int, n> c;
2468 Цикл — for( int i = 0; i < n; i++ )
2469   Записывает в c.s[i] значение cvCeil(a.s[i])
2470 Возвращает c
```

<a id="sym-705703"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2478 · function

```
v_reg<int,n> cv::v_trunc(const v_reg<float,n> & a)
```

AST · строки 2478–2484

```
2480 Объявляет — v_reg<int, n> c;
2481 Цикл — for( int i = 0; i < n; i++ )
2482   Записывает в c.s[i] значение (int)(a.s[i])
2483 Возвращает c
```

<a id="sym-705704"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2487 · function

```
v_reg<int,n * 2> cv::v_round(const v_reg<double,n> & a)
```

AST · строки 2487–2496

```
2489 Объявляет — v_reg<int, n*2> c;
2490 Цикл — for( int i = 0; i < n; i++ )
2492   Записывает в c.s[i] значение cvRound(a.s[i])
2493   Записывает в c.s[i+n] значение 0
2495 Возвращает c
```

<a id="sym-705705"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2499 · function

```
v_reg<int,n * 2> cv::v_floor(const v_reg<double,n> & a)
```

AST · строки 2499–2508

```
2501 Объявляет — v_reg<int, n*2> c;
2502 Цикл — for( int i = 0; i < n; i++ )
2504   Записывает в c.s[i] значение cvFloor(a.s[i])
2505   Записывает в c.s[i+n] значение 0
2507 Возвращает c
```

<a id="sym-705706"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2511 · function

```
v_reg<int,n * 2> cv::v_ceil(const v_reg<double,n> & a)
```

AST · строки 2511–2520

```
2513 Объявляет — v_reg<int, n*2> c;
2514 Цикл — for( int i = 0; i < n; i++ )
2516   Записывает в c.s[i] значение cvCeil(a.s[i])
2517   Записывает в c.s[i+n] значение 0
2519 Возвращает c
```

<a id="sym-705707"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2523 · function

```
v_reg<int,n * 2> cv::v_trunc(const v_reg<double,n> & a)
```

AST · строки 2523–2532

```
2525 Объявляет — v_reg<int, n*2> c;
2526 Цикл — for( int i = 0; i < n; i++ )
2528   Записывает в c.s[i] значение (int)(a.s[i])
2529   Записывает в c.s[i+n] значение 0
2531 Возвращает c
```

<a id="sym-705708"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2537 · function

```
v_reg<float,n> cv::v_cvt_f32(const v_reg<int,n> & a)
```

AST · строки 2537–2543

```
2539 Объявляет — v_reg<float, n> c;
2540 Цикл — for( int i = 0; i < n; i++ )
2541   Записывает в c.s[i] значение (float)a.s[i]
2542 Возвращает c
```

<a id="sym-705709"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2548 · function

```
v_reg<float,n * 2> cv::v_cvt_f32(const v_reg<double,n> & a)
```

AST · строки 2548–2557

```
2550 Объявляет — v_reg<float, n*2> c;
2551 Цикл — for( int i = 0; i < n; i++ )
2553   Записывает в c.s[i] значение (float)a.s[i]
2554   Записывает в c.s[i+n] значение 0
2556 Возвращает c
```

<a id="sym-705710"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2562 · function

```
v_reg<float,n * 2> cv::v_cvt_f32(const v_reg<double,n> & a,const v_reg<double,n> & b)
```

AST · строки 2562–2571

```
2564 Объявляет — v_reg<float, n*2> c;
2565 Цикл — for( int i = 0; i < n; i++ )
2567   Записывает в c.s[i] значение (float)a.s[i]
2568   Записывает в c.s[i+n] значение (float)b.s[i]
2570 Возвращает c
```

<a id="sym-705711"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2576 · function

```
CV_INLINE v_reg<double,n/2> cv::v_cvt_f64(const v_reg<int,n> & a)
```

AST · строки 2576–2582

```
2578 Объявляет — v_reg<double, (n/2)> c;
2579 Цикл — for( int i = 0; i < (n/2); i++ )
2580   Записывает в c.s[i] значение (double)a.s[i]
2581 Возвращает c
```

<a id="sym-705712"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2587 · function

```
CV_INLINE v_reg<double,(n/2)> cv::v_cvt_f64_high(const v_reg<int,n> & a)
```

AST · строки 2587–2593

```
2589 Объявляет — v_reg<double, (n/2)> c;
2590 Цикл — for( int i = 0; i < (n/2); i++ )
2591   Записывает в c.s[i] значение (double)a.s[i + (n/2)]
2592 Возвращает c
```

<a id="sym-705713"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2598 · function

```
CV_INLINE v_reg<double,(n/2)> cv::v_cvt_f64(const v_reg<float,n> & a)
```

AST · строки 2598–2604

```
2600 Объявляет — v_reg<double, (n/2)> c;
2601 Цикл — for( int i = 0; i < (n/2); i++ )
2602   Записывает в c.s[i] значение (double)a.s[i]
2603 Возвращает c
```

<a id="sym-705714"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2609 · function

```
CV_INLINE v_reg<double,(n/2)> cv::v_cvt_f64_high(const v_reg<float,n> & a)
```

AST · строки 2609–2615

```
2611 Объявляет — v_reg<double, (n/2)> c;
2612 Цикл — for( int i = 0; i < (n/2); i++ )
2613   Записывает в c.s[i] значение (double)a.s[i + (n/2)]
2614 Возвращает c
```

<a id="sym-705715"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2620 · function

```
CV_INLINE v_reg<double,n> cv::v_cvt_f64(const v_reg<int64,n> & a)
```

AST · строки 2620–2626

```
2622 Объявляет — v_reg<double, n> c;
2623 Цикл — for( int i = 0; i < n; i++ )
2624   Записывает в c.s[i] значение (double)a.s[i]
2625 Возвращает c
```

<a id="sym-705716"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2629 · function

```
v_reg<_Tp,simd128_width/sizeof (_Tp)> cv::v_lut(const _Tp * tab,const int * idx)
```

AST · строки 2629–2635

```
2631 Объявляет — v_reg<_Tp, simd128_width / sizeof(_Tp)> c;
2632 Цикл — for (int i = 0; i < c.nlanes; i++)
2633   Записывает в c.s[i] значение tab[idx[i]]
2634 Возвращает c
```

<a id="sym-705717"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2636 · function

```
v_reg<_Tp,simd128_width/sizeof (_Tp)> cv::v_lut_pairs(const _Tp * tab,const int * idx)
```

AST · строки 2636–2642

```
2638 Объявляет — v_reg<_Tp, simd128_width / sizeof(_Tp)> c;
2639 Цикл — for (int i = 0; i < c.nlanes; i++)
2640   Записывает в c.s[i] значение tab[idx[i / 2] + i % 2]
2641 Возвращает c
```

<a id="sym-705718"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2643 · function

```
v_reg<_Tp,simd128_width/sizeof (_Tp)> cv::v_lut_quads(const _Tp * tab,const int * idx)
```

AST · строки 2643–2649

```
2645 Объявляет — v_reg<_Tp, simd128_width / sizeof(_Tp)> c;
2646 Цикл — for (int i = 0; i < c.nlanes; i++)
2647   Записывает в c.s[i] значение tab[idx[i / 4] + i % 4]
2648 Возвращает c
```

<a id="sym-705719"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2651 · function

```
v_reg<int,n> cv::v_lut(const int * tab,const v_reg<int,n> & idx)
```

AST · строки 2651–2657

```
2653 Объявляет — v_reg<int, n> c;
2654 Цикл — for( int i = 0; i < n; i++ )
2655   Записывает в c.s[i] значение tab[idx.s[i]]
2656 Возвращает c
```

<a id="sym-705720"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2659 · function

```
v_reg<unsigned,n> cv::v_lut(const unsigned * tab,const v_reg<int,n> & idx)
```

AST · строки 2659–2665

```
2661 Объявляет — v_reg<int, n> c;
2662 Цикл — for (int i = 0; i < n; i++)
2663   Записывает в c.s[i] значение tab[idx.s[i]]
2664 Возвращает c
```

<a id="sym-705721"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2667 · function

```
v_reg<float,n> cv::v_lut(const float * tab,const v_reg<int,n> & idx)
```

AST · строки 2667–2673

```
2669 Объявляет — v_reg<float, n> c;
2670 Цикл — for( int i = 0; i < n; i++ )
2671   Записывает в c.s[i] значение tab[idx.s[i]]
2672 Возвращает c
```

<a id="sym-705722"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2675 · function

```
v_reg<double,n/2> cv::v_lut(const double * tab,const v_reg<int,n> & idx)
```

AST · строки 2675–2681

```
2677 Объявляет — v_reg<double, n/2> c;
2678 Цикл — for( int i = 0; i < n/2; i++ )
2679   Записывает в c.s[i] значение tab[idx.s[i]]
2680 Возвращает c
```

<a id="sym-705723"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2684 · function

```
void cv::v_lut_deinterleave(const float * tab,const v_reg<int,n> & idx,v_reg<float,n> & x,v_reg<float,n> & y)
```

AST · строки 2684–2693

```
2687 Цикл — for( int i = 0; i < n; i++ )
2689   Объявляет — int j = idx.s[i];
2690   Записывает в x.s[i] значение tab[j]
2691   Записывает в y.s[i] значение tab[j+1]
```

<a id="sym-705724"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2695 · function

```
void cv::v_lut_deinterleave(const double * tab,const v_reg<int,n * 2> & idx,v_reg<double,n> & x,v_reg<double,n> & y)
```

AST · строки 2695–2704

```
2698 Цикл — for( int i = 0; i < n; i++ )
2700   Объявляет — int j = idx.s[i];
2701   Записывает в x.s[i] значение tab[j]
2702   Записывает в y.s[i] значение tab[j+1]
```

<a id="sym-705725"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2706 · function

```
v_reg<_Tp,n> cv::v_interleave_pairs(const v_reg<_Tp,n> & vec)
```

AST · строки 2706–2717

```
2708 Объявляет — v_reg<_Tp, n> c;
2709 Цикл — for (int i = 0; i < n/4; i++)
2711   Записывает в c.s[4*i ] значение vec.s[4*i ]
2712   Записывает в c.s[4*i+1] значение vec.s[4*i+2]
2713   Записывает в c.s[4*i+2] значение vec.s[4*i+1]
2714   Записывает в c.s[4*i+3] значение vec.s[4*i+3]
2716 Возвращает c
```

<a id="sym-705726"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2719 · function

```
v_reg<_Tp,n> cv::v_interleave_quads(const v_reg<_Tp,n> & vec)
```

AST · строки 2719–2734

```
2721 Объявляет — v_reg<_Tp, n> c;
2722 Цикл — for (int i = 0; i < n/8; i++)
2724   Записывает в c.s[8*i ] значение vec.s[8*i ]
2725   Записывает в c.s[8*i+1] значение vec.s[8*i+4]
2726   Записывает в c.s[8*i+2] значение vec.s[8*i+1]
2727   Записывает в c.s[8*i+3] значение vec.s[8*i+5]
2728   Записывает в c.s[8*i+4] значение vec.s[8*i+2]
2729   Записывает в c.s[8*i+5] значение vec.s[8*i+6]
2730   Записывает в c.s[8*i+6] значение vec.s[8*i+3]
2731   Записывает в c.s[8*i+7] значение vec.s[8*i+7]
2733 Возвращает c
```

<a id="sym-705727"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2736 · function

```
v_reg<_Tp,n> cv::v_pack_triplets(const v_reg<_Tp,n> & vec)
```

AST · строки 2736–2746

```
2738 Объявляет — v_reg<_Tp, n> c;
2739 Цикл — for (int i = 0; i < n/4; i++)
2741   Записывает в c.s[3*i ] значение vec.s[4*i ]
2742   Записывает в c.s[3*i+1] значение vec.s[4*i+1]
2743   Записывает в c.s[3*i+2] значение vec.s[4*i+2]
2745 Возвращает c
```

<a id="sym-705728"></a>

## cv::v_transpose4x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2764 · function

```
void cv::v_transpose4x4(v_reg<_Tp,n> & a0,const v_reg<_Tp,n> & a1,const v_reg<_Tp,n> & a2,const v_reg<_Tp,n> & a3,v_reg<_Tp,n> & b0,v_reg<_Tp,n> & b1,v_reg<_Tp,n> & b2,v_reg<_Tp,n> & b3)
```

AST · строки 2764–2780

```
2769 Цикл — for (int i = 0; i < n / 4; i++)
2771   Записывает в b0.s[0 + i*4] значение a0.s[0 + i*4]
2771   Записывает в b0.s[1 + i*4] значение a1.s[0 + i*4]
2772   Записывает в b0.s[2 + i*4] значение a2.s[0 + i*4]
2772   Записывает в b0.s[3 + i*4] значение a3.s[0 + i*4]
2773   Записывает в b1.s[0 + i*4] значение a0.s[1 + i*4]
2773   Записывает в b1.s[1 + i*4] значение a1.s[1 + i*4]
2774   Записывает в b1.s[2 + i*4] значение a2.s[1 + i*4]
2774   Записывает в b1.s[3 + i*4] значение a3.s[1 + i*4]
2775   Записывает в b2.s[0 + i*4] значение a0.s[2 + i*4]
2775   Записывает в b2.s[1 + i*4] значение a1.s[2 + i*4]
2776   Записывает в b2.s[2 + i*4] значение a2.s[2 + i*4]
2776   Записывает в b2.s[3 + i*4] значение a3.s[2 + i*4]
2777   Записывает в b3.s[0 + i*4] значение a0.s[3 + i*4]
2777   Записывает в b3.s[1 + i*4] значение a1.s[3 + i*4]
2778   Записывает в b3.s[2 + i*4] значение a2.s[3 + i*4]
2778   Записывает в b3.s[3 + i*4] значение a3.s[3 + i*4]
```

<a id="sym-705729"></a>

## cv::OPENCV_HAL_IMPL_C_INIT_ZERO

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 2790 · function

```
cv::OPENCV_HAL_IMPL_C_INIT_ZERO(v_uint8x16,v,u8)
```

Границы Ctags · строки 2790–3091

```
3086 Цикл — for (int i = 0; i < n; ++i)
3088   Записывает в mptr[i] значение (_Tpm)a.s[i]
3089   Записывает в mptr[i + n] значение (_Tpm)b.s[i]
```

<a id="sym-705730"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3114 · function

```
v_reg<uchar,2* n> cv::v_pack_b(const v_reg<ushort,n> & a,const v_reg<ushort,n> & b)
```

AST · строки 3114–3119

```
3116 Объявляет — v_reg<uchar, 2*n> mask;
3117 Вызывает _pack_b(mask.s, a, b)
3118 Возвращает mask
```

<a id="sym-705731"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3137 · function

```
v_reg<uchar,4* n> cv::v_pack_b(const v_reg<unsigned,n> & a,const v_reg<unsigned,n> & b,const v_reg<unsigned,n> & c,const v_reg<unsigned,n> & d)
```

AST · строки 3137–3144

```
3140 Объявляет — v_reg<uchar, 4*n> mask;
3141 Вызывает _pack_b(mask.s, a, b)
3142 Вызывает _pack_b(mask.s + 2*n, c, d)
3143 Возвращает mask
```

<a id="sym-705732"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3166 · function

```
v_reg<uchar,8* n> cv::v_pack_b(const v_reg<uint64,n> & a,const v_reg<uint64,n> & b,const v_reg<uint64,n> & c,const v_reg<uint64,n> & d,const v_reg<uint64,n> & e,const v_reg<uint64,n> & f,const v_reg<uint64,n> & g,const v_reg<uint64,n> & h)
```

AST · строки 3166–3177

```
3171 Объявляет — v_reg<uchar, 8*n> mask;
3172 Вызывает _pack_b(mask.s, a, b)
3173 Вызывает _pack_b(mask.s + 2*n, c, d)
3174 Вызывает _pack_b(mask.s + 4*n, e, f)
3175 Вызывает _pack_b(mask.s + 6*n, g, h)
3176 Возвращает mask
```

<a id="sym-705733"></a>

## cv::v_matmul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3196 · function

```
v_reg<float,n> cv::v_matmul(const v_reg<float,n> & v,const v_reg<float,n> & a,const v_reg<float,n> & b,const v_reg<float,n> & c,const v_reg<float,n> & d)
```

AST · строки 3196–3209

```
3200 Объявляет — v_reg<float, n> res;
3201 Цикл — for (int i = 0; i < n / 4; i++)
3203   Записывает в res.s[0 + i*4] значение v.s[0 + i*4] * a.s[0 + i*4] + v.s[1 + i*4] * b.s[0 + i*4] + v.s[2 + i*4] * c.s[0 + i*4] + v.s[3 + i*4] * d.s[0 + i*4]
3204   Записывает в res.s[1 + i*4] значение v.s[0 + i*4] * a.s[1 + i*4] + v.s[1 + i*4] * b.s[1 + i*4] + v.s[2 + i*4] * c.s[1 + i*4] + v.s[3 + i*4] * d.s[1 + i*4]
3205   Записывает в res.s[2 + i*4] значение v.s[0 + i*4] * a.s[2 + i*4] + v.s[1 + i*4] * b.s[2 + i*4] + v.s[2 + i*4] * c.s[2 + i*4] + v.s[3 + i*4] * d.s[2 + i*4]
3206   Записывает в res.s[3 + i*4] значение v.s[0 + i*4] * a.s[3 + i*4] + v.s[1 + i*4] * b.s[3 + i*4] + v.s[2 + i*4] * c.s[3 + i*4] + v.s[3 + i*4] * d.s[3 + i*4]
3208 Возвращает res
```

<a id="sym-705734"></a>

## cv::v_matmuladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3226 · function

```
v_reg<float,n> cv::v_matmuladd(const v_reg<float,n> & v,const v_reg<float,n> & a,const v_reg<float,n> & b,const v_reg<float,n> & c,const v_reg<float,n> & d)
```

AST · строки 3226–3239

```
3230 Объявляет — v_reg<float, n> res;
3231 Цикл — for (int i = 0; i < n / 4; i++)
3233   Записывает в res.s[0 + i * 4] значение v.s[0 + i * 4] * a.s[0 + i * 4] + v.s[1 + i * 4] * b.s[0 + i * 4] + v.s[2 + i * 4] * c.s[0 + i * 4] + d.s[0 + i * 4]
3234   Записывает в res.s[1 + i * 4] значение v.s[0 + i * 4] * a.s[1 + i * 4] + v.s[1 + i * 4] * b.s[1 + i * 4] + v.s[2 + i * 4] * c.s[1 + i * 4] + d.s[1 + i * 4]
3235   Записывает в res.s[2 + i * 4] значение v.s[0 + i * 4] * a.s[2 + i * 4] + v.s[1 + i * 4] * b.s[2 + i * 4] + v.s[2 + i * 4] * c.s[2 + i * 4] + d.s[2 + i * 4]
3236   Записывает в res.s[3 + i * 4] значение v.s[0 + i * 4] * a.s[3 + i * 4] + v.s[1 + i * 4] * b.s[3 + i * 4] + v.s[2 + i * 4] * c.s[3 + i * 4] + d.s[3 + i * 4]
3238 Возвращает res
```

<a id="sym-705735"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3242 · function

```
v_reg<double,n/2> cv::v_dotprod_expand(const v_reg<int,n> & a,const v_reg<int,n> & b)
```

AST · строки 3242–3243

```
3243 Возвращает v_fma(v_cvt_f64(a), v_cvt_f64(b), v_cvt_f64_high(a) * v_cvt_f64_high(b))
```

<a id="sym-705736"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3244 · function

```
v_reg<double,n/2> cv::v_dotprod_expand(const v_reg<int,n> & a,const v_reg<int,n> & b,const v_reg<double,n/2> & c)
```

AST · строки 3244–3246

```
3246 Возвращает v_fma(v_cvt_f64(a), v_cvt_f64(b), v_fma(v_cvt_f64_high(a), v_cvt_f64_high(b), c))
```

<a id="sym-705737"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3248 · function

```
v_reg<double,n/2> cv::v_dotprod_expand_fast(const v_reg<int,n> & a,const v_reg<int,n> & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3248–3249

```
3249 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705738"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3250 · function

```
v_reg<double,n/2> cv::v_dotprod_expand_fast(const v_reg<int,n> & a,const v_reg<int,n> & b,const v_reg<double,n/2> & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3250–3252

```
3252 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705739"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3257 · function

```
v_reg<float,simd128_width/sizeof (float)> cv::v_load_expand(const float16_t * ptr)
```

AST · строки 3257–3265

```
3259 Объявляет — v_reg<float, simd128_width / sizeof(float)> v;
3260 Цикл — for( int i = 0; i < v.nlanes; i++ )
3262   Записывает в v.s[i] значение ptr[i]
3264 Возвращает v
```

<a id="sym-705740"></a>

## cv::v256_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3268 · function

```
v_reg<float,simd256_width/sizeof (float)> cv::v256_load_expand(const float16_t * ptr)
```

AST · строки 3268–3276

```
3270 Объявляет — v_reg<float, simd256_width / sizeof(float)> v;
3271 Цикл — for (int i = 0; i < v.nlanes; i++)
3273   Записывает в v.s[i] значение ptr[i]
3275 Возвращает v
```

<a id="sym-705741"></a>

## cv::v512_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3280 · function

```
v_reg<float,simd512_width/sizeof (float)> cv::v512_load_expand(const float16_t * ptr)
```

AST · строки 3280–3288

```
3282 Объявляет — v_reg<float, simd512_width / sizeof(float)> v;
3283 Цикл — for (int i = 0; i < v.nlanes; i++)
3285   Записывает в v.s[i] значение ptr[i]
3287 Возвращает v
```

<a id="sym-705742"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3292 · function

```
void cv::v_pack_store(float16_t * ptr,const v_reg<float,n> & v)
```

AST · строки 3292–3298

```
3294 Цикл — for( int i = 0; i < v.nlanes; i++ )
3296   Записывает в ptr[i] значение float16_t(v.s[i])
```

<a id="sym-705743"></a>

## cv::v_cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3300 · function

```
void cv::v_cleanup()
```

AST · строки 3300–3300

```
3300 Пустое тело функции.
```

<a id="sym-705744"></a>

## cv::v256_cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3302 · function

```
void cv::v256_cleanup()
```

AST · строки 3302–3302

```
3302 Пустое тело функции.
```

<a id="sym-705745"></a>

## cv::v512_cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_cpp.hpp, строка 3305 · function

```
void cv::v512_cleanup()
```

AST · строки 3305–3305

```
3305 Пустое тело функции.
```

<a id="sym-705746"></a>

## cv::v_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 94 · prototype

```
CV_CPU_OPTIMIZATION_HAL_NAMESPACE_BEGIN void cv::v_expand(const __CV_V_UINT8 &,__CV_V_UINT16 &,__CV_V_UINT16 &)
```

Употребления имени в той же области · [строка 783](symbols-0705.md#sym-704967) · [строка 793](symbols-0705.md#sym-704968) · [строка 1276](symbols-0706.md#sym-705004) · [строка 1282](symbols-0706.md#sym-705005)

Комментарий исходника

```
Expansion
```

<a id="sym-705747"></a>

## cv::v_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 95 · prototype

```
void cv::v_expand(const __CV_V_INT8 &,__CV_V_INT16 &,__CV_V_INT16 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 783](symbols-0705.md#sym-704967) · [строка 793](symbols-0705.md#sym-704968) · [строка 1276](symbols-0706.md#sym-705004) · [строка 1282](symbols-0706.md#sym-705005)

<a id="sym-705748"></a>

## cv::v_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 96 · prototype

```
void cv::v_expand(const __CV_V_UINT16 &,__CV_V_UINT32 &,__CV_V_UINT32 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 783](symbols-0705.md#sym-704967) · [строка 793](symbols-0705.md#sym-704968) · [строка 1276](symbols-0706.md#sym-705004) · [строка 1282](symbols-0706.md#sym-705005)

<a id="sym-705749"></a>

## cv::v_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 97 · prototype

```
void cv::v_expand(const __CV_V_INT16 &,__CV_V_INT32 &,__CV_V_INT32 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 783](symbols-0705.md#sym-704967) · [строка 793](symbols-0705.md#sym-704968) · [строка 1276](symbols-0706.md#sym-705004) · [строка 1282](symbols-0706.md#sym-705005)

<a id="sym-705750"></a>

## cv::v_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 98 · prototype

```
void cv::v_expand(const __CV_V_UINT32 &,__CV_V_UINT64 &,__CV_V_UINT64 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 783](symbols-0705.md#sym-704967) · [строка 793](symbols-0705.md#sym-704968) · [строка 1276](symbols-0706.md#sym-705004) · [строка 1282](symbols-0706.md#sym-705005)

<a id="sym-705751"></a>

## cv::v_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 99 · prototype

```
void cv::v_expand(const __CV_V_INT32 &,__CV_V_INT64 &,__CV_V_INT64 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 783](symbols-0705.md#sym-704967) · [строка 793](symbols-0705.md#sym-704968) · [строка 1276](symbols-0706.md#sym-705004) · [строка 1282](symbols-0706.md#sym-705005)

<a id="sym-705752"></a>

## cv::v_expand_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 101 · prototype

```
__CV_V_UINT16 cv::v_expand_low(const __CV_V_UINT8 &)
```

Комментарий исходника

```
Low Expansion
```

<a id="sym-705753"></a>

## cv::v_expand_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 102 · prototype

```
__CV_V_INT16 cv::v_expand_low(const __CV_V_INT8 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705754"></a>

## cv::v_expand_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 103 · prototype

```
__CV_V_UINT32 cv::v_expand_low(const __CV_V_UINT16 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705755"></a>

## cv::v_expand_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 104 · prototype

```
__CV_V_INT32 cv::v_expand_low(const __CV_V_INT16 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705756"></a>

## cv::v_expand_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 105 · prototype

```
__CV_V_UINT64 cv::v_expand_low(const __CV_V_UINT32 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705757"></a>

## cv::v_expand_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 106 · prototype

```
__CV_V_INT64 cv::v_expand_low(const __CV_V_INT32 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705758"></a>

## cv::v_expand_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 108 · prototype

```
__CV_V_UINT16 cv::v_expand_high(const __CV_V_UINT8 &)
```

Комментарий исходника

```
High Expansion
```

<a id="sym-705759"></a>

## cv::v_expand_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 109 · prototype

```
__CV_V_INT16 cv::v_expand_high(const __CV_V_INT8 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705760"></a>

## cv::v_expand_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 110 · prototype

```
__CV_V_UINT32 cv::v_expand_high(const __CV_V_UINT16 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705761"></a>

## cv::v_expand_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 111 · prototype

```
__CV_V_INT32 cv::v_expand_high(const __CV_V_INT16 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705762"></a>

## cv::v_expand_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 112 · prototype

```
__CV_V_UINT64 cv::v_expand_high(const __CV_V_UINT32 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705763"></a>

## cv::v_expand_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 113 · prototype

```
__CV_V_INT64 cv::v_expand_high(const __CV_V_INT32 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705764"></a>

## cv::__CV_VX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 115 · prototype

```
__CV_V_UINT16 cv::__CV_VX(load_expand)
```

[Одноимённые определения макроса](macros.md#macro-2087)

Комментарий исходника

```
Load & Low Expansion
```

<a id="sym-705765"></a>

## cv::__CV_VX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 116 · prototype

```
__CV_V_INT16 cv::__CV_VX(load_expand)
```

[Одноимённые определения макроса](macros.md#macro-2087)

<a id="sym-705766"></a>

## cv::__CV_VX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 117 · prototype

```
__CV_V_UINT32 cv::__CV_VX(load_expand)
```

[Одноимённые определения макроса](macros.md#macro-2087)

<a id="sym-705767"></a>

## cv::__CV_VX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 118 · prototype

```
__CV_V_INT32 cv::__CV_VX(load_expand)
```

[Одноимённые определения макроса](macros.md#macro-2087)

<a id="sym-705768"></a>

## cv::__CV_VX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 119 · prototype

```
__CV_V_UINT64 cv::__CV_VX(load_expand)
```

[Одноимённые определения макроса](macros.md#macro-2087)

<a id="sym-705769"></a>

## cv::__CV_VX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 120 · prototype

```
__CV_V_INT64 cv::__CV_VX(load_expand)
```

[Одноимённые определения макроса](macros.md#macro-2087)

<a id="sym-705770"></a>

## cv::__CV_VX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 122 · prototype

```
__CV_V_UINT32 cv::__CV_VX(load_expand_q)
```

[Одноимённые определения макроса](macros.md#macro-2087)

Комментарий исходника

```
Load lower 8-bit and expand into 32-bit
```

<a id="sym-705771"></a>

## cv::__CV_VX

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 123 · prototype

```
__CV_V_INT32 cv::__CV_VX(load_expand_q)
```

[Одноимённые определения макроса](macros.md#macro-2087)

<a id="sym-705772"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 126 · prototype

```
__CV_V_UINT8 cv::v_pack(const __CV_V_UINT16 &,const __CV_V_UINT16 &)
```

Употребления имени в той же области · [строка 714](symbols-0705.md#sym-704957) · [строка 720](symbols-0705.md#sym-704958) · [строка 2090](symbols-0706.md#sym-705161) · [строка 2159](symbols-0706.md#sym-705173)

Комментарий исходника

```
Saturating Pack
```

<a id="sym-705773"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 127 · prototype

```
__CV_V_INT8 cv::v_pack(const __CV_V_INT16 &,const __CV_V_INT16 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 714](symbols-0705.md#sym-704957) · [строка 720](symbols-0705.md#sym-704958) · [строка 2090](symbols-0706.md#sym-705161) · [строка 2159](symbols-0706.md#sym-705173)

<a id="sym-705774"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 128 · prototype

```
__CV_V_UINT16 cv::v_pack(const __CV_V_UINT32 &,const __CV_V_UINT32 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 714](symbols-0705.md#sym-704957) · [строка 720](symbols-0705.md#sym-704958) · [строка 2090](symbols-0706.md#sym-705161) · [строка 2159](symbols-0706.md#sym-705173)

<a id="sym-705775"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 129 · prototype

```
__CV_V_INT16 cv::v_pack(const __CV_V_INT32 &,const __CV_V_INT32 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 714](symbols-0705.md#sym-704957) · [строка 720](symbols-0705.md#sym-704958) · [строка 2090](symbols-0706.md#sym-705161) · [строка 2159](symbols-0706.md#sym-705173)

<a id="sym-705776"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 131 · prototype

```
__CV_V_UINT32 cv::v_pack(const __CV_V_UINT64 &,const __CV_V_UINT64 &)
```

Употребления имени в той же области · [строка 714](symbols-0705.md#sym-704957) · [строка 720](symbols-0705.md#sym-704958) · [строка 2090](symbols-0706.md#sym-705161) · [строка 2159](symbols-0706.md#sym-705173)

Комментарий исходника

```
Non-saturating Pack
```

<a id="sym-705777"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 132 · prototype

```
__CV_V_INT32 cv::v_pack(const __CV_V_INT64 &,const __CV_V_INT64 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 714](symbols-0705.md#sym-704957) · [строка 720](symbols-0705.md#sym-704958) · [строка 2090](symbols-0706.md#sym-705161) · [строка 2159](symbols-0706.md#sym-705173)

<a id="sym-705778"></a>

## cv::v_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 134 · prototype

```
__CV_V_UINT8 cv::v_pack_u(const __CV_V_INT16 &,const __CV_V_INT16 &)
```

Употребления имени в той же области · [строка 2061](symbols-0706.md#sym-705157) · [строка 2076](symbols-0706.md#sym-705159) · [строка 2130](symbols-0706.md#sym-705169) · [строка 2145](symbols-0706.md#sym-705171)

Комментарий исходника

```
Pack signed integers with unsigned saturation
```

<a id="sym-705779"></a>

## cv::v_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 135 · prototype

```
__CV_V_UINT16 cv::v_pack_u(const __CV_V_INT32 &,const __CV_V_INT32 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2061](symbols-0706.md#sym-705157) · [строка 2076](symbols-0706.md#sym-705159) · [строка 2130](symbols-0706.md#sym-705169) · [строка 2145](symbols-0706.md#sym-705171)

<a id="sym-705780"></a>

## cv::v_mul_wrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 142 · prototype

```
Tvec cv::v_mul_wrap(const Tvec & a,const Tvec & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-705781"></a>

## cv::v_mul_wrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 144 · prototype

```
__CV_V_UINT8 cv::v_mul_wrap(const __CV_V_UINT8 &,const __CV_V_UINT8 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705782"></a>

## cv::v_mul_wrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 145 · prototype

```
__CV_V_INT8 cv::v_mul_wrap(const __CV_V_INT8 &,const __CV_V_INT8 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705783"></a>

## cv::v_mul_wrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 146 · prototype

```
__CV_V_UINT16 cv::v_mul_wrap(const __CV_V_UINT16 &,const __CV_V_UINT16 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705784"></a>

## cv::v_mul_wrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 147 · prototype

```
__CV_V_INT16 cv::v_mul_wrap(const __CV_V_INT16 &,const __CV_V_INT16 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-705785"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 153 · prototype

```
void cv::v_mul_expand(const Tvec & a,const Tvec & b,Twvec & c,Twvec & d)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 713](symbols-0705.md#sym-704957) · [строка 719](symbols-0705.md#sym-704958) · [строка 708](symbols-0706.md#sym-705307) · [строка 714](symbols-0706.md#sym-705308)

<a id="sym-705786"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 155 · prototype

```
void cv::v_mul_expand(const __CV_V_UINT8 &,const __CV_V_UINT8 &,__CV_V_UINT16 &,__CV_V_UINT16 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 713](symbols-0705.md#sym-704957) · [строка 719](symbols-0705.md#sym-704958) · [строка 708](symbols-0706.md#sym-705307) · [строка 714](symbols-0706.md#sym-705308)

<a id="sym-705787"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 156 · prototype

```
void cv::v_mul_expand(const __CV_V_INT8 &,const __CV_V_INT8 &,__CV_V_INT16 &,__CV_V_INT16 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 713](symbols-0705.md#sym-704957) · [строка 719](symbols-0705.md#sym-704958) · [строка 708](symbols-0706.md#sym-705307) · [строка 714](symbols-0706.md#sym-705308)

<a id="sym-705788"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 157 · prototype

```
void cv::v_mul_expand(const __CV_V_UINT16 &,const __CV_V_UINT16 &,__CV_V_UINT32 &,__CV_V_UINT32 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 713](symbols-0705.md#sym-704957) · [строка 719](symbols-0705.md#sym-704958) · [строка 708](symbols-0706.md#sym-705307) · [строка 714](symbols-0706.md#sym-705308)

<a id="sym-705789"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 158 · prototype

```
void cv::v_mul_expand(const __CV_V_INT16 &,const __CV_V_INT16 &,__CV_V_INT32 &,__CV_V_INT32 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 713](symbols-0705.md#sym-704957) · [строка 719](symbols-0705.md#sym-704958) · [строка 708](symbols-0706.md#sym-705307) · [строка 714](symbols-0706.md#sym-705308)

<a id="sym-705790"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 159 · prototype

```
void cv::v_mul_expand(const __CV_V_UINT32 &,const __CV_V_UINT32 &,__CV_V_UINT64 &,__CV_V_UINT64 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 713](symbols-0705.md#sym-704957) · [строка 719](symbols-0705.md#sym-704958) · [строка 708](symbols-0706.md#sym-705307) · [строка 714](symbols-0706.md#sym-705308)

<a id="sym-705791"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 160 · prototype

```
void cv::v_mul_expand(const __CV_V_INT32 &,const __CV_V_INT32 &,__CV_V_INT64 &,__CV_V_INT64 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 713](symbols-0705.md#sym-704957) · [строка 719](symbols-0705.md#sym-704958) · [строка 708](symbols-0706.md#sym-705307) · [строка 714](symbols-0706.md#sym-705308)

<a id="sym-705792"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 164 · prototype

```
__CV_V_FLOAT32 cv::v_cvt_f32(const __CV_V_INT32 & a)
```

Комментарий исходника

```
Conversions
```

<a id="sym-705793"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 165 · prototype

```
__CV_V_FLOAT32 cv::v_cvt_f32(const __CV_V_FLOAT64 & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-705794"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 166 · prototype

```
__CV_V_FLOAT32 cv::v_cvt_f32(const __CV_V_FLOAT64 & a,const __CV_V_FLOAT64 & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-705795"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 167 · prototype

```
__CV_V_FLOAT64 cv::v_cvt_f64(const __CV_V_INT32 & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1878](symbols-0706.md#sym-705133) · [строка 1900](symbols-0706.md#sym-705471) · [строка 553](symbols-0706.md#sym-705864) · [строка 766](symbols-0707.md#sym-706088)

<a id="sym-705796"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 168 · prototype

```
__CV_V_FLOAT64 cv::v_cvt_f64_high(const __CV_V_INT32 & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-705797"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 169 · prototype

```
__CV_V_FLOAT64 cv::v_cvt_f64(const __CV_V_FLOAT32 & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1878](symbols-0706.md#sym-705133) · [строка 1900](symbols-0706.md#sym-705471) · [строка 553](symbols-0706.md#sym-705864) · [строка 766](symbols-0707.md#sym-706088)

<a id="sym-705798"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 170 · prototype

```
__CV_V_FLOAT64 cv::v_cvt_f64_high(const __CV_V_FLOAT32 & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-705799"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_forward.hpp, строка 171 · prototype

```
__CV_V_FLOAT64 cv::v_cvt_f64(const __CV_V_INT64 & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1878](symbols-0706.md#sym-705133) · [строка 1900](symbols-0706.md#sym-705471) · [строка 553](symbols-0706.md#sym-705864) · [строка 766](symbols-0707.md#sym-706088)

<a id="sym-705800"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 28 · function

```
cv::v_uint8x16::v_uint8x16()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-705801"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 29 · function

```
cv::v_uint8x16::v_uint8x16(v16u8 v)
```

AST · строки 29–29

```
29 Инициализирует — : val(v)
29 Пустое тело функции.
```

<a id="sym-705802"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 30 · function

```
cv::v_uint8x16::v_uint8x16(uchar v0,uchar v1,uchar v2,uchar v3,uchar v4,uchar v5,uchar v6,uchar v7,uchar v8,uchar v9,uchar v10,uchar v11,uchar v12,uchar v13,uchar v14,uchar v15)
```

AST · строки 30–35

```
33 Объявляет — uchar v[] = {v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15};
34 Записывает в val значение msa_ld1q_u8(v)
```

<a id="sym-705803"></a>

## cv::v_uint8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 37 · function

```
uchar cv::v_uint8x16::get0() const
```

Возвращает результат msa_getq_lane_u8 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает msa_getq_lane_u8(val, 0)
```

<a id="sym-705804"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 50 · function

```
cv::v_int8x16::v_int8x16()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-705805"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 51 · function

```
cv::v_int8x16::v_int8x16(v16i8 v)
```

AST · строки 51–51

```
51 Инициализирует — : val(v)
51 Пустое тело функции.
```

<a id="sym-705806"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 52 · function

```
cv::v_int8x16::v_int8x16(schar v0,schar v1,schar v2,schar v3,schar v4,schar v5,schar v6,schar v7,schar v8,schar v9,schar v10,schar v11,schar v12,schar v13,schar v14,schar v15)
```

AST · строки 52–57

```
55 Объявляет — schar v[] = {v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15};
56 Записывает в val значение msa_ld1q_s8(v)
```

<a id="sym-705807"></a>

## cv::v_int8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 59 · function

```
schar cv::v_int8x16::get0() const
```

Возвращает результат msa_getq_lane_s8 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает msa_getq_lane_s8(val, 0)
```

<a id="sym-705808"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 72 · function

```
cv::v_uint16x8::v_uint16x8()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-705809"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 73 · function

```
cv::v_uint16x8::v_uint16x8(v8u16 v)
```

AST · строки 73–73

```
73 Инициализирует — : val(v)
73 Пустое тело функции.
```

<a id="sym-705810"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 74 · function

```
cv::v_uint16x8::v_uint16x8(ushort v0,ushort v1,ushort v2,ushort v3,ushort v4,ushort v5,ushort v6,ushort v7)
```

AST · строки 74–78

```
76 Объявляет — ushort v[] = {v0, v1, v2, v3, v4, v5, v6, v7};
77 Записывает в val значение msa_ld1q_u16(v)
```

<a id="sym-705811"></a>

## cv::v_uint16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 80 · function

```
ushort cv::v_uint16x8::get0() const
```

Возвращает результат msa_getq_lane_u16 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает msa_getq_lane_u16(val, 0)
```

<a id="sym-705812"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 93 · function

```
cv::v_int16x8::v_int16x8()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-705813"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 94 · function

```
cv::v_int16x8::v_int16x8(v8i16 v)
```

AST · строки 94–94

```
94 Инициализирует — : val(v)
94 Пустое тело функции.
```

<a id="sym-705814"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 95 · function

```
cv::v_int16x8::v_int16x8(short v0,short v1,short v2,short v3,short v4,short v5,short v6,short v7)
```

AST · строки 95–99

```
97 Объявляет — short v[] = {v0, v1, v2, v3, v4, v5, v6, v7};
98 Записывает в val значение msa_ld1q_s16(v)
```

<a id="sym-705815"></a>

## cv::v_int16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 101 · function

```
short cv::v_int16x8::get0() const
```

Возвращает результат msa_getq_lane_s16 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает msa_getq_lane_s16(val, 0)
```

<a id="sym-705816"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 114 · function

```
cv::v_uint32x4::v_uint32x4()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-705817"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 115 · function

```
cv::v_uint32x4::v_uint32x4(v4u32 v)
```

AST · строки 115–115

```
115 Инициализирует — : val(v)
115 Пустое тело функции.
```

<a id="sym-705818"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 116 · function

```
cv::v_uint32x4::v_uint32x4(unsigned int v0,unsigned int v1,unsigned int v2,unsigned int v3)
```

AST · строки 116–120

```
118 Объявляет — unsigned int v[] = {v0, v1, v2, v3};
119 Записывает в val значение msa_ld1q_u32(v)
```

<a id="sym-705819"></a>

## cv::v_uint32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 122 · function

```
unsigned int cv::v_uint32x4::get0() const
```

Возвращает результат msa_getq_lane_u32 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает msa_getq_lane_u32(val, 0)
```

<a id="sym-705820"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 135 · function

```
cv::v_int32x4::v_int32x4()
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-705821"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 136 · function

```
cv::v_int32x4::v_int32x4(v4i32 v)
```

AST · строки 136–136

```
136 Инициализирует — : val(v)
136 Пустое тело функции.
```

<a id="sym-705822"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 137 · function

```
cv::v_int32x4::v_int32x4(int v0,int v1,int v2,int v3)
```

AST · строки 137–141

```
139 Объявляет — int v[] = {v0, v1, v2, v3};
140 Записывает в val значение msa_ld1q_s32(v)
```

<a id="sym-705823"></a>

## cv::v_int32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 143 · function

```
int cv::v_int32x4::get0() const
```

Возвращает результат msa_getq_lane_s32 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает msa_getq_lane_s32(val, 0)
```

<a id="sym-705824"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 156 · function

```
cv::v_float32x4::v_float32x4()
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-705825"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 157 · function

```
cv::v_float32x4::v_float32x4(v4f32 v)
```

AST · строки 157–157

```
157 Инициализирует — : val(v)
157 Пустое тело функции.
```

<a id="sym-705826"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 158 · function

```
cv::v_float32x4::v_float32x4(float v0,float v1,float v2,float v3)
```

AST · строки 158–162

```
160 Объявляет — float v[] = {v0, v1, v2, v3};
161 Записывает в val значение msa_ld1q_f32(v)
```

<a id="sym-705827"></a>

## cv::v_float32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 164 · function

```
float cv::v_float32x4::get0() const
```

Возвращает результат msa_getq_lane_f32 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает msa_getq_lane_f32(val, 0)
```

<a id="sym-705828"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 177 · function

```
cv::v_uint64x2::v_uint64x2()
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-705829"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 178 · function

```
cv::v_uint64x2::v_uint64x2(v2u64 v)
```

AST · строки 178–178

```
178 Инициализирует — : val(v)
178 Пустое тело функции.
```

<a id="sym-705830"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 179 · function

```
cv::v_uint64x2::v_uint64x2(uint64 v0,uint64 v1)
```

AST · строки 179–183

```
181 Объявляет — uint64 v[] = {v0, v1};
182 Записывает в val значение msa_ld1q_u64(v)
```

<a id="sym-705831"></a>

## cv::v_uint64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 185 · function

```
uint64 cv::v_uint64x2::get0() const
```

Возвращает результат msa_getq_lane_u64 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает msa_getq_lane_u64(val, 0)
```

<a id="sym-705832"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 198 · function

```
cv::v_int64x2::v_int64x2()
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-705833"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 199 · function

```
cv::v_int64x2::v_int64x2(v2i64 v)
```

AST · строки 199–199

```
199 Инициализирует — : val(v)
199 Пустое тело функции.
```

<a id="sym-705834"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 200 · function

```
cv::v_int64x2::v_int64x2(int64 v0,int64 v1)
```

AST · строки 200–204

```
202 Объявляет — int64 v[] = {v0, v1};
203 Записывает в val значение msa_ld1q_s64(v)
```

<a id="sym-705835"></a>

## cv::v_int64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 206 · function

```
int64 cv::v_int64x2::get0() const
```

Возвращает результат msa_getq_lane_s64 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает msa_getq_lane_s64(val, 0)
```

<a id="sym-705836"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 219 · function

```
cv::v_float64x2::v_float64x2()
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-705837"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 220 · function

```
cv::v_float64x2::v_float64x2(v2f64 v)
```

AST · строки 220–220

```
220 Инициализирует — : val(v)
220 Пустое тело функции.
```

<a id="sym-705838"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 221 · function

```
cv::v_float64x2::v_float64x2(double v0,double v1)
```

AST · строки 221–225

```
223 Объявляет — double v[] = {v0, v1};
224 Записывает в val значение msa_ld1q_f64(v)
```

<a id="sym-705839"></a>

## cv::v_float64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 227 · function

```
double cv::v_float64x2::get0() const
```

Возвращает результат msa_getq_lane_f64 с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает msa_getq_lane_f64(val, 0)
```

<a id="sym-705840"></a>

## cv::OPENCV_HAL_IMPL_MSA_INIT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 249 · function

```
cv::OPENCV_HAL_IMPL_MSA_INIT(uint8x16,uchar,u8)
```

Границы Ctags · строки 249–306

```
305 Возвращает v_uint8x16(msa_pack_u16(a.val, b.val))
```

<a id="sym-705841"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 308 · function

```
v_uint8x16 cv::v_pack_b(const v_uint32x4 & a,const v_uint32x4 & b,const v_uint32x4 & c,const v_uint32x4 & d)
```

AST · строки 308–312

```
311 Возвращает v_uint8x16(msa_pack_u16(msa_pack_u32(a.val, b.val), msa_pack_u32(c.val, d.val)))
```

<a id="sym-705842"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 314 · function

```
v_uint8x16 cv::v_pack_b(const v_uint64x2 & a,const v_uint64x2 & b,const v_uint64x2 & c,const v_uint64x2 & d,const v_uint64x2 & e,const v_uint64x2 & f,const v_uint64x2 & g,const v_uint64x2 & h)
```

AST · строки 314–321

```
318 Объявляет — v8u16 abcd = msa_pack_u32(msa_pack_u64(a.val, b.val), msa_pack_u64(c.val, d.val));
319 Объявляет — v8u16 efgh = msa_pack_u32(msa_pack_u64(e.val, f.val), msa_pack_u64(g.val, h.val));
320 Возвращает v_uint8x16(msa_pack_u16(abcd, efgh))
```

<a id="sym-705843"></a>

## cv::v_matmul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 323 · function

```
v_float32x4 cv::v_matmul(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & m3)
```

AST · строки 323–333

```
327 Объявляет — v4f32 v0 = v.val;
328 Объявляет — v4f32 res = msa_mulq_lane_f32(m0.val, v0, 0);
329 Записывает в res значение msa_mlaq_lane_f32(res, m1.val, v0, 1)
330 Записывает в res значение msa_mlaq_lane_f32(res, m2.val, v0, 2)
331 Записывает в res значение msa_mlaq_lane_f32(res, m3.val, v0, 3)
332 Возвращает v_float32x4(res)
```

<a id="sym-705844"></a>

## cv::v_matmuladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 335 · function

```
v_float32x4 cv::v_matmuladd(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & a)
```

AST · строки 335–345

```
339 Объявляет — v4f32 v0 = v.val;
340 Объявляет — v4f32 res = msa_mulq_lane_f32(m0.val, v0, 0);
341 Записывает в res значение msa_mlaq_lane_f32(res, m1.val, v0, 1)
342 Записывает в res значение msa_mlaq_lane_f32(res, m2.val, v0, 2)
343 Записывает в res значение msa_addq_f32(res, a.val)
344 Возвращает v_float32x4(res)
```

<a id="sym-705845"></a>

## cv::OPENCV_HAL_IMPL_MSA_MUL_SAT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 396 · function

```
cv::OPENCV_HAL_IMPL_MSA_MUL_SAT(v_int8x16,v_int16x8)
```

Границы Ctags · строки 396–411

```
405 Объявляет — v16i8 a_lo, a_hi, b_lo, b_hi;
407 Вызывает ILVRL_B2_SB(a.val, msa_dupq_n_s8(0), a_lo, a_hi)
408 Вызывает ILVRL_B2_SB(b.val, msa_dupq_n_s8(0), b_lo, b_hi)
409 Записывает в c.val значение msa_mulq_s16(msa_paddlq_s8(a_lo), msa_paddlq_s8(b_lo))
410 Записывает в d.val значение msa_mulq_s16(msa_paddlq_s8(a_hi), msa_paddlq_s8(b_hi))
```

<a id="sym-705846"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 413 · function

```
void cv::v_mul_expand(const v_uint8x16 & a,const v_uint8x16 & b,v_uint16x8 & c,v_uint16x8 & d)
```

AST · строки 413–422

```
416 Объявляет — v16u8 a_lo, a_hi, b_lo, b_hi;
418 Вызывает ILVRL_B2_UB(a.val, msa_dupq_n_u8(0), a_lo, a_hi)
419 Вызывает ILVRL_B2_UB(b.val, msa_dupq_n_u8(0), b_lo, b_hi)
420 Записывает в c.val значение msa_mulq_u16(msa_paddlq_u8(a_lo), msa_paddlq_u8(b_lo))
421 Записывает в d.val значение msa_mulq_u16(msa_paddlq_u8(a_hi), msa_paddlq_u8(b_hi))
```

<a id="sym-705847"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 424 · function

```
void cv::v_mul_expand(const v_int16x8 & a,const v_int16x8 & b,v_int32x4 & c,v_int32x4 & d)
```

AST · строки 424–433

```
427 Объявляет — v8i16 a_lo, a_hi, b_lo, b_hi;
429 Вызывает ILVRL_H2_SH(a.val, msa_dupq_n_s16(0), a_lo, a_hi)
430 Вызывает ILVRL_H2_SH(b.val, msa_dupq_n_s16(0), b_lo, b_hi)
431 Записывает в c.val значение msa_mulq_s32(msa_paddlq_s16(a_lo), msa_paddlq_s16(b_lo))
432 Записывает в d.val значение msa_mulq_s32(msa_paddlq_s16(a_hi), msa_paddlq_s16(b_hi))
```

<a id="sym-705848"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 435 · function

```
void cv::v_mul_expand(const v_uint16x8 & a,const v_uint16x8 & b,v_uint32x4 & c,v_uint32x4 & d)
```

AST · строки 435–444

```
438 Объявляет — v8u16 a_lo, a_hi, b_lo, b_hi;
440 Вызывает ILVRL_H2_UH(a.val, msa_dupq_n_u16(0), a_lo, a_hi)
441 Вызывает ILVRL_H2_UH(b.val, msa_dupq_n_u16(0), b_lo, b_hi)
442 Записывает в c.val значение msa_mulq_u32(msa_paddlq_u16(a_lo), msa_paddlq_u16(b_lo))
443 Записывает в d.val значение msa_mulq_u32(msa_paddlq_u16(a_hi), msa_paddlq_u16(b_hi))
```

<a id="sym-705849"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 446 · function

```
void cv::v_mul_expand(const v_uint32x4 & a,const v_uint32x4 & b,v_uint64x2 & c,v_uint64x2 & d)
```

AST · строки 446–455

```
449 Объявляет — v4u32 a_lo, a_hi, b_lo, b_hi;
451 Вызывает ILVRL_W2_UW(a.val, msa_dupq_n_u32(0), a_lo, a_hi)
452 Вызывает ILVRL_W2_UW(b.val, msa_dupq_n_u32(0), b_lo, b_hi)
453 Записывает в c.val значение msa_mulq_u64(msa_paddlq_u32(a_lo), msa_paddlq_u32(b_lo))
454 Записывает в d.val значение msa_mulq_u64(msa_paddlq_u32(a_hi), msa_paddlq_u32(b_hi))
```

<a id="sym-705850"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 457 · function

```
v_int16x8 cv::v_mul_hi(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 457–466

```
459 Объявляет — v8i16 a_lo, a_hi, b_lo, b_hi;
461 Вызывает ILVRL_H2_SH(a.val, msa_dupq_n_s16(0), a_lo, a_hi)
462 Вызывает ILVRL_H2_SH(b.val, msa_dupq_n_s16(0), b_lo, b_hi)
464 Возвращает v_int16x8(msa_packr_s32(msa_mulq_s32(msa_paddlq_s16(a_lo), msa_paddlq_s16(b_lo)), msa_mulq_s32(msa_paddlq_s16(a_hi), msa_paddlq_s16(b_hi)), 16))
```

<a id="sym-705851"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 468 · function

```
v_uint16x8 cv::v_mul_hi(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 468–477

```
470 Объявляет — v8u16 a_lo, a_hi, b_lo, b_hi;
472 Вызывает ILVRL_H2_UH(a.val, msa_dupq_n_u16(0), a_lo, a_hi)
473 Вызывает ILVRL_H2_UH(b.val, msa_dupq_n_u16(0), b_lo, b_hi)
475 Возвращает v_uint16x8(msa_packr_u32(msa_mulq_u32(msa_paddlq_u16(a_lo), msa_paddlq_u16(b_lo)), msa_mulq_u32(msa_paddlq_u16(a_hi), msa_paddlq_u16(b_hi)), 16))
```

<a id="sym-705852"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 482 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 482–483

```
483 Возвращает v_int32x4(msa_dotp_s_w(a.val, b.val))
```

<a id="sym-705853"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 484 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 484–485

```
485 Возвращает v_int32x4(msa_dpadd_s_w(c.val , a.val, b.val))
```

<a id="sym-705854"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 488 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 488–489

```
489 Возвращает v_int64x2(msa_dotp_s_d(a.val, b.val))
```

<a id="sym-705855"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 490 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

AST · строки 490–491

```
491 Возвращает v_int64x2(msa_dpadd_s_d(c.val , a.val, b.val))
```

<a id="sym-705856"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 494 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 494–502

```
496 Объявляет — v8u16 even_a = msa_shrq_n_u16(msa_shlq_n_u16(MSA_TPV_REINTERPRET(v8u16, a.val), 8), 8);
497 Объявляет — v8u16 odd_a = msa_shrq_n_u16(MSA_TPV_REINTERPRET(v8u16, a.val), 8);
498 Объявляет — v8u16 even_b = msa_shrq_n_u16(msa_shlq_n_u16(MSA_TPV_REINTERPRET(v8u16, b.val), 8), 8);
499 Объявляет — v8u16 odd_b = msa_shrq_n_u16(MSA_TPV_REINTERPRET(v8u16, b.val), 8);
500 Объявляет — v4u32 prod = msa_dotp_u_w(even_a, even_b);
501 Возвращает v_uint32x4(msa_dpadd_u_w(prod, odd_a, odd_b))
```

<a id="sym-705857"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 503 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 503–511

```
505 Объявляет — v8u16 even_a = msa_shrq_n_u16(msa_shlq_n_u16(MSA_TPV_REINTERPRET(v8u16, a.val), 8), 8);
506 Объявляет — v8u16 odd_a = msa_shrq_n_u16(MSA_TPV_REINTERPRET(v8u16, a.val), 8);
507 Объявляет — v8u16 even_b = msa_shrq_n_u16(msa_shlq_n_u16(MSA_TPV_REINTERPRET(v8u16, b.val), 8), 8);
508 Объявляет — v8u16 odd_b = msa_shrq_n_u16(MSA_TPV_REINTERPRET(v8u16, b.val), 8);
509 Объявляет — v4u32 prod = msa_dpadd_u_w(c.val, even_a, even_b);
510 Возвращает v_uint32x4(msa_dpadd_u_w(prod, odd_a, odd_b))
```

<a id="sym-705858"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 513 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 513–517

```
515 Объявляет — v8i16 prod = msa_dotp_s_h(a.val, b.val);
516 Возвращает v_int32x4(msa_hadd_s32(prod, prod))
```

<a id="sym-705859"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 518 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 518–520

```
520 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705860"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 523 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 523–531

```
525 Объявляет — v4u32 even_a = msa_shrq_n_u32(msa_shlq_n_u32(MSA_TPV_REINTERPRET(v4u32, a.val), 16), 16);
526 Объявляет — v4u32 odd_a = msa_shrq_n_u32(MSA_TPV_REINTERPRET(v4u32, a.val), 16);
527 Объявляет — v4u32 even_b = msa_shrq_n_u32(msa_shlq_n_u32(MSA_TPV_REINTERPRET(v4u32, b.val), 16), 16);
528 Объявляет — v4u32 odd_b = msa_shrq_n_u32(MSA_TPV_REINTERPRET(v4u32, b.val), 16);
529 Объявляет — v2u64 prod = msa_dotp_u_d(even_a, even_b);
530 Возвращает v_uint64x2(msa_dpadd_u_d(prod, odd_a, odd_b))
```

<a id="sym-705861"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 532 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

AST · строки 532–541

```
535 Объявляет — v4u32 even_a = msa_shrq_n_u32(msa_shlq_n_u32(MSA_TPV_REINTERPRET(v4u32, a.val), 16), 16);
536 Объявляет — v4u32 odd_a = msa_shrq_n_u32(MSA_TPV_REINTERPRET(v4u32, a.val), 16);
537 Объявляет — v4u32 even_b = msa_shrq_n_u32(msa_shlq_n_u32(MSA_TPV_REINTERPRET(v4u32, b.val), 16), 16);
538 Объявляет — v4u32 odd_b = msa_shrq_n_u32(MSA_TPV_REINTERPRET(v4u32, b.val), 16);
539 Объявляет — v2u64 prod = msa_dpadd_u_d(c.val, even_a, even_b);
540 Возвращает v_uint64x2(msa_dpadd_u_d(prod, odd_a, odd_b))
```

<a id="sym-705862"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 543 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 543–547

```
545 Объявляет — v4i32 prod = msa_dotp_s_w(a.val, b.val);
546 Возвращает v_int64x2(msa_hadd_s64(prod, prod))
```

<a id="sym-705863"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 548 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 548–549

```
549 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705864"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 552 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 552–553

```
553 Возвращает v_cvt_f64(v_dotprod(a, b))
```

<a id="sym-705865"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 554 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

AST · строки 554–555

```
555 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-705866"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 561 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–562

```
562 Возвращает v_dotprod(a, b)
```

<a id="sym-705867"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 563 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

Возвращает результат v_dotprod с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–564

```
564 Возвращает v_dotprod(a, b, c)
```

<a id="sym-705868"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 567 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–568

```
568 Возвращает v_dotprod(a, b)
```

<a id="sym-705869"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 569 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

Возвращает результат v_dotprod с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–570

```
570 Возвращает v_dotprod(a, b, c)
```

<a id="sym-705870"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 573 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–574

```
574 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705871"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 575 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–576

```
576 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705872"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 577 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–578

```
578 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705873"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 579 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–580

```
580 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705874"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 583 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–584

```
584 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705875"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 585 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–586

```
586 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705876"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 587 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–588

```
588 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705877"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 589 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–590

```
590 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705878"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 593 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–594

```
594 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-705879"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 595 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–596

```
596 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-705880"></a>

## cv::OPENCV_HAL_IMPL_MSA_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 689 · function

```
cv::OPENCV_HAL_IMPL_MSA_BIN_FUNC(v_uint8x16,v_min,msa_minq_u8)
```

Границы Ctags · строки 689–732

```
732 Возвращает v_float32x4(MSA_TPV_REINTERPRET(v4f32, msa_ceqq_f32(a.val, a.val)))
```

<a id="sym-705881"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 733 · function

```
v_float64x2 cv::v_not_nan(const v_float64x2 & a)
```

AST · строки 733–734

```
734 Возвращает v_float64x2(MSA_TPV_REINTERPRET(v2f64, msa_ceqq_f64(a.val, a.val)))
```

<a id="sym-705882"></a>

## cv::OPENCV_HAL_IMPL_MSA_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 736 · function

```
cv::OPENCV_HAL_IMPL_MSA_BIN_FUNC(v_uint8x16,v_add_wrap,msa_addq_u8)
```

Границы Ctags · строки 736–774

```
772 Объявляет — v_float32x4 x(msa_mlaq_f32(msa_mulq_f32(a.val, a.val), b.val, b.val));
773 Возвращает v_sqrt(x)
```

<a id="sym-705883"></a>

## cv::v_sqr_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 776 · function

```
v_float32x4 cv::v_sqr_magnitude(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 776–779

```
778 Возвращает v_float32x4(msa_mlaq_f32(msa_mulq_f32(a.val, a.val), b.val, b.val))
```

<a id="sym-705884"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 781 · function

```
v_float32x4 cv::v_fma(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c)
```

AST · строки 781–784

```
783 Возвращает v_float32x4(msa_mlaq_f32(c.val, a.val, b.val))
```

<a id="sym-705885"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 786 · function

```
v_int32x4 cv::v_fma(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

AST · строки 786–789

```
788 Возвращает v_int32x4(msa_mlaq_s32(c.val, a.val, b.val))
```

<a id="sym-705886"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 791 · function

```
v_float32x4 cv::v_muladd(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–794

```
793 Возвращает v_fma(a, b, c)
```

<a id="sym-705887"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 796 · function

```
v_int32x4 cv::v_muladd(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 796–799

```
798 Возвращает v_fma(a, b, c)
```

<a id="sym-705888"></a>

## cv::v_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 801 · function

```
v_float64x2 cv::v_magnitude(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 801–805

```
803 Объявляет — v_float64x2 x(msa_mlaq_f64(msa_mulq_f64(a.val, a.val), b.val, b.val));
804 Возвращает v_sqrt(x)
```

<a id="sym-705889"></a>

## cv::v_sqr_magnitude

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 807 · function

```
v_float64x2 cv::v_sqr_magnitude(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 807–810

```
809 Возвращает v_float64x2(msa_mlaq_f64(msa_mulq_f64(a.val, a.val), b.val, b.val))
```

<a id="sym-705890"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 812 · function

```
v_float64x2 cv::v_fma(const v_float64x2 & a,const v_float64x2 & b,const v_float64x2 & c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_HAL_INTRIN_MSA_HPP
```

AST · строки 812–815

```
814 Возвращает v_float64x2(msa_mlaq_f64(c.val, a.val, b.val))
```

<a id="sym-705891"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 817 · function

```
v_float64x2 cv::v_muladd(const v_float64x2 & a,const v_float64x2 & b,const v_float64x2 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–820

```
819 Возвращает v_fma(a, b, c)
```

<a id="sym-705892"></a>

## cv::OPENCV_HAL_IMPL_MSA_SHIFT_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 835 · function

```
cv::OPENCV_HAL_IMPL_MSA_SHIFT_OP(v_uint8x16,u8,schar,s8)
```

Границы Ctags · строки 835–930

```
928 Объявляет — v_uint8x16 c = v_uint8x16((v16u8)__builtin_msa_vshf_b((v16i8)((v2i64){0x08090A0B0C0D0E0F, 0x0001020304050607}), msa_dupq_n_s8(0), (v16i8)a.val));
929 Возвращает c
```

<a id="sym-705893"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 932 · function

```
v_int8x16 cv::v_reverse(const v_int8x16 & a)
```

AST · строки 932–933

```
933 Возвращает v_reinterpret_as_s8(v_reverse(v_reinterpret_as_u8(a)))
```

<a id="sym-705894"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 935 · function

```
v_uint16x8 cv::v_reverse(const v_uint16x8 & a)
```

AST · строки 935–939

```
937 Объявляет — v_uint16x8 c = v_uint16x8((v8u16)__builtin_msa_vshf_h((v8i16)((v2i64){0x0004000500060007, 0x0000000100020003}), msa_dupq_n_s16(0), (v8i16)a.val));
938 Возвращает c
```

<a id="sym-705895"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 941 · function

```
v_int16x8 cv::v_reverse(const v_int16x8 & a)
```

AST · строки 941–942

```
942 Возвращает v_reinterpret_as_s16(v_reverse(v_reinterpret_as_u16(a)))
```

<a id="sym-705896"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 944 · function

```
v_uint32x4 cv::v_reverse(const v_uint32x4 & a)
```

AST · строки 944–952

```
946 Объявляет — v_uint32x4 c;
947 Записывает в c.val[0] значение a.val[3]
948 Записывает в c.val[1] значение a.val[2]
949 Записывает в c.val[2] значение a.val[1]
950 Записывает в c.val[3] значение a.val[0]
951 Возвращает c
```

<a id="sym-705897"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 954 · function

```
v_int32x4 cv::v_reverse(const v_int32x4 & a)
```

AST · строки 954–955

```
955 Возвращает v_reinterpret_as_s32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-705898"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 957 · function

```
v_float32x4 cv::v_reverse(const v_float32x4 & a)
```

AST · строки 957–958

```
958 Возвращает v_reinterpret_as_f32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-705899"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 960 · function

```
v_uint64x2 cv::v_reverse(const v_uint64x2 & a)
```

AST · строки 960–966

```
962 Объявляет — v_uint64x2 c;
963 Записывает в c.val[0] значение a.val[1]
964 Записывает в c.val[1] значение a.val[0]
965 Возвращает c
```

<a id="sym-705900"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 968 · function

```
v_int64x2 cv::v_reverse(const v_int64x2 & a)
```

AST · строки 968–969

```
969 Возвращает v_reinterpret_as_s64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-705901"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 971 · function

```
v_float64x2 cv::v_reverse(const v_float64x2 & a)
```

AST · строки 971–972

```
972 Возвращает v_reinterpret_as_f64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-705902"></a>

## cv::OPENCV_HAL_IMPL_MSA_REDUCE_OP_8U

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 987 · function

```
cv::OPENCV_HAL_IMPL_MSA_REDUCE_OP_8U(max,std::max)
```

Границы Ctags · строки 987–1049

```
1049 Возвращает (uint64)(msa_getq_lane_u64(a.val, 0) + msa_getq_lane_u64(a.val, 1))
```

<a id="sym-705903"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1050 · function

```
int64 cv::v_reduce_sum(const v_int64x2 & a)
```

AST · строки 1050–1051

```
1051 Возвращает (int64)(msa_getq_lane_s64(a.val, 0) + msa_getq_lane_s64(a.val, 1))
```

<a id="sym-705904"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1052 · function

```
double cv::v_reduce_sum(const v_float64x2 & a)
```

AST · строки 1052–1055

```
1054 Возвращает msa_getq_lane_f64(a.val, 0) + msa_getq_lane_f64(a.val, 1)
```

<a id="sym-705905"></a>

## cv::v_reduce_sum4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1058 · function

```
v_float32x4 cv::v_reduce_sum4(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c,const v_float32x4 & d)
```

AST · строки 1058–1068

```
1061 Объявляет — v4f32 u0 = msa_addq_f32(MSA_TPV_REINTERPRET(v4f32, msa_ilvevq_s32(MSA_TPV_REINTERPRET(v4i32, b.val), MSA_TPV_REINTERPRET(v4i32, a.val))), MSA_TPV_REINTERPRET(v4f32, msa_ilvodq_s32(MSA_TPV_REINTERPRET(v4i32, b.val), MSA_TPV_REINTERPRET(v4i32, a.val))));
1063 Объявляет — v4f32 u1 = msa_addq_f32(MSA_TPV_REINTERPRET(v4f32, msa_ilvevq_s32(MSA_TPV_REINTERPRET(v4i32, d.val), MSA_TPV_REINTERPRET(v4i32, c.val))), MSA_TPV_REINTERPRET(v4f32, msa_ilvodq_s32(MSA_TPV_REINTERPRET(v4i32, d.val), MSA_TPV_REINTERPRET(v4i32, c.val))));
1066 Возвращает v_float32x4(msa_addq_f32(MSA_TPV_REINTERPRET(v4f32, msa_ilvrq_s64(MSA_TPV_REINTERPRET(v2i64, u1), MSA_TPV_REINTERPRET(v2i64, u0))), MSA_TPV_REINTERPRET(v4f32, msa_ilvlq_s64(MSA_TPV_REINTERPRET(v2i64, u1), MSA_TPV_REINTERPRET(v2i64, u0)))))
```

<a id="sym-705906"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1070 · function

```
unsigned cv::v_reduce_sad(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 1070–1076

```
1072 Объявляет — v16u8 t0 = msa_abdq_u8(a.val, b.val);
1073 Объявляет — v8u16 t1 = msa_paddlq_u8(t0);
1074 Объявляет — v4u32 t2 = msa_paddlq_u16(t1);
1075 Возвращает msa_sum_u32(t2)
```

<a id="sym-705907"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1077 · function

```
unsigned cv::v_reduce_sad(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1077–1083

```
1079 Объявляет — v16u8 t0 = MSA_TPV_REINTERPRET(v16u8, msa_abdq_s8(a.val, b.val));
1080 Объявляет — v8u16 t1 = msa_paddlq_u8(t0);
1081 Объявляет — v4u32 t2 = msa_paddlq_u16(t1);
1082 Возвращает msa_sum_u32(t2)
```

<a id="sym-705908"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1084 · function

```
unsigned cv::v_reduce_sad(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 1084–1089

```
1086 Объявляет — v8u16 t0 = msa_abdq_u16(a.val, b.val);
1087 Объявляет — v4u32 t1 = msa_paddlq_u16(t0);
1088 Возвращает msa_sum_u32(t1)
```

<a id="sym-705909"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1090 · function

```
unsigned cv::v_reduce_sad(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1090–1095

```
1092 Объявляет — v8u16 t0 = MSA_TPV_REINTERPRET(v8u16, msa_abdq_s16(a.val, b.val));
1093 Объявляет — v4u32 t1 = msa_paddlq_u16(t0);
1094 Возвращает msa_sum_u32(t1)
```

<a id="sym-705910"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1096 · function

```
unsigned cv::v_reduce_sad(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 1096–1100

```
1098 Объявляет — v4u32 t0 = msa_abdq_u32(a.val, b.val);
1099 Возвращает msa_sum_u32(t0)
```

<a id="sym-705911"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1101 · function

```
unsigned cv::v_reduce_sad(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1101–1105

```
1103 Объявляет — v4u32 t0 = MSA_TPV_REINTERPRET(v4u32, msa_abdq_s32(a.val, b.val));
1104 Возвращает msa_sum_u32(t0)
```

<a id="sym-705912"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1106 · function

```
float cv::v_reduce_sad(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1106–1110

```
1108 Объявляет — v4f32 t0 = msa_abdq_f32(a.val, b.val);
1109 Возвращает msa_sum_f32(t0)
```

<a id="sym-705913"></a>

## cv::OPENCV_HAL_IMPL_MSA_POPCOUNT_SIZE8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1120 · function

```
v_uint8x16 cv::OPENCV_HAL_IMPL_MSA_POPCOUNT_SIZE8(v_int8x16)
```

Границы Ctags · строки 1120–1157

```
1151 Объявляет — v8i8 m0 = msa_create_s8(CV_BIG_UINT(0x0706050403020100));
1152 Объявляет — v16u8 v0 = msa_shlq_u8(msa_shrq_n_u8(a.val, 7), msa_combine_s8(m0, m0));
1153 Объявляет — v8u16 v1 = msa_paddlq_u8(v0);
1154 Объявляет — v4u32 v2 = msa_paddlq_u16(v1);
1155 Объявляет — v2u64 v3 = msa_paddlq_u32(v2);
1156 Возвращает (int)msa_getq_lane_u64(v3, 0) + ((int)msa_getq_lane_u64(v3, 1) << 8)
```

<a id="sym-705914"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1158 · function

```
int cv::v_signmask(const v_int8x16 & a)
```

AST · строки 1158–1159

```
1159 Возвращает v_signmask(v_reinterpret_as_u8(a))
```

<a id="sym-705915"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1161 · function

```
int cv::v_signmask(const v_uint16x8 & a)
```

AST · строки 1161–1168

```
1163 Объявляет — v4i16 m0 = msa_create_s16(CV_BIG_UINT(0x0003000200010000));
1164 Объявляет — v8u16 v0 = msa_shlq_u16(msa_shrq_n_u16(a.val, 15), msa_combine_s16(m0, m0));
1165 Объявляет — v4u32 v1 = msa_paddlq_u16(v0);
1166 Объявляет — v2u64 v2 = msa_paddlq_u32(v1);
1167 Возвращает (int)msa_getq_lane_u64(v2, 0) + ((int)msa_getq_lane_u64(v2, 1) << 4)
```

<a id="sym-705916"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1169 · function

```
int cv::v_signmask(const v_int16x8 & a)
```

AST · строки 1169–1170

```
1170 Возвращает v_signmask(v_reinterpret_as_u16(a))
```

<a id="sym-705917"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1172 · function

```
int cv::v_signmask(const v_uint32x4 & a)
```

AST · строки 1172–1178

```
1174 Объявляет — v2i32 m0 = msa_create_s32(CV_BIG_UINT(0x0000000100000000));
1175 Объявляет — v4u32 v0 = msa_shlq_u32(msa_shrq_n_u32(a.val, 31), msa_combine_s32(m0, m0));
1176 Объявляет — v2u64 v1 = msa_paddlq_u32(v0);
1177 Возвращает (int)msa_getq_lane_u64(v1, 0) + ((int)msa_getq_lane_u64(v1, 1) << 2)
```

<a id="sym-705918"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1179 · function

```
int cv::v_signmask(const v_int32x4 & a)
```

AST · строки 1179–1180

```
1180 Возвращает v_signmask(v_reinterpret_as_u32(a))
```

<a id="sym-705919"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1181 · function

```
int cv::v_signmask(const v_float32x4 & a)
```

AST · строки 1181–1182

```
1182 Возвращает v_signmask(v_reinterpret_as_u32(a))
```

<a id="sym-705920"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1184 · function

```
int cv::v_signmask(const v_uint64x2 & a)
```

AST · строки 1184–1188

```
1186 Объявляет — v2u64 v0 = msa_shrq_n_u64(a.val, 63);
1187 Возвращает (int)msa_getq_lane_u64(v0, 0) + ((int)msa_getq_lane_u64(v0, 1) << 1)
```

<a id="sym-705921"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1189 · function

```
int cv::v_signmask(const v_int64x2 & a)
```

AST · строки 1189–1190

```
1190 Возвращает v_signmask(v_reinterpret_as_u64(a))
```

<a id="sym-705922"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1191 · function

```
int cv::v_signmask(const v_float64x2 & a)
```

AST · строки 1191–1192

```
1192 Возвращает v_signmask(v_reinterpret_as_u64(a))
```

<a id="sym-705923"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1194 · function

```
int cv::v_scan_forward(const v_int8x16 & a)
```

AST · строки 1194–1194

```
1194 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-705924"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1195 · function

```
int cv::v_scan_forward(const v_uint8x16 & a)
```

AST · строки 1195–1195

```
1195 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-705925"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1196 · function

```
int cv::v_scan_forward(const v_int16x8 & a)
```

AST · строки 1196–1196

```
1196 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-705926"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1197 · function

```
int cv::v_scan_forward(const v_uint16x8 & a)
```

AST · строки 1197–1197

```
1197 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-705927"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1198 · function

```
int cv::v_scan_forward(const v_int32x4 & a)
```

AST · строки 1198–1198

```
1198 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-705928"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1199 · function

```
int cv::v_scan_forward(const v_uint32x4 & a)
```

AST · строки 1199–1199

```
1199 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-705929"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1200 · function

```
int cv::v_scan_forward(const v_float32x4 & a)
```

AST · строки 1200–1200

```
1200 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-705930"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1201 · function

```
int cv::v_scan_forward(const v_int64x2 & a)
```

AST · строки 1201–1201

```
1201 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-705931"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1202 · function

```
int cv::v_scan_forward(const v_uint64x2 & a)
```

AST · строки 1202–1202

```
1202 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-705932"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1203 · function

```
int cv::v_scan_forward(const v_float64x2 & a)
```

AST · строки 1203–1203

```
1203 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-705933"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1224 · function

```
cv::v_check_all(const v_int8x16 & a)
```

AST · строки 1224–1225

```
1225 Возвращает v_check_all(v_reinterpret_as_u8(a))
```

<a id="sym-705934"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1226 · function

```
bool cv::v_check_all(const v_int16x8 & a)
```

AST · строки 1226–1227

```
1227 Возвращает v_check_all(v_reinterpret_as_u16(a))
```

<a id="sym-705935"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1228 · function

```
bool cv::v_check_all(const v_int32x4 & a)
```

AST · строки 1228–1229

```
1229 Возвращает v_check_all(v_reinterpret_as_u32(a))
```

<a id="sym-705936"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1230 · function

```
bool cv::v_check_all(const v_float32x4 & a)
```

AST · строки 1230–1231

```
1231 Возвращает v_check_all(v_reinterpret_as_u32(a))
```

<a id="sym-705937"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1233 · function

```
bool cv::v_check_any(const v_int8x16 & a)
```

AST · строки 1233–1234

```
1234 Возвращает v_check_any(v_reinterpret_as_u8(a))
```

<a id="sym-705938"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1235 · function

```
bool cv::v_check_any(const v_int16x8 & a)
```

AST · строки 1235–1236

```
1236 Возвращает v_check_any(v_reinterpret_as_u16(a))
```

<a id="sym-705939"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1237 · function

```
bool cv::v_check_any(const v_int32x4 & a)
```

AST · строки 1237–1238

```
1238 Возвращает v_check_any(v_reinterpret_as_u32(a))
```

<a id="sym-705940"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1239 · function

```
bool cv::v_check_any(const v_float32x4 & a)
```

AST · строки 1239–1240

```
1240 Возвращает v_check_any(v_reinterpret_as_u32(a))
```

<a id="sym-705941"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1242 · function

```
bool cv::v_check_all(const v_int64x2 & a)
```

AST · строки 1242–1243

```
1243 Возвращает v_check_all(v_reinterpret_as_u64(a))
```

<a id="sym-705942"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1244 · function

```
bool cv::v_check_all(const v_float64x2 & a)
```

AST · строки 1244–1245

```
1245 Возвращает v_check_all(v_reinterpret_as_u64(a))
```

<a id="sym-705943"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1246 · function

```
bool cv::v_check_any(const v_int64x2 & a)
```

AST · строки 1246–1247

```
1247 Возвращает v_check_any(v_reinterpret_as_u64(a))
```

<a id="sym-705944"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1248 · function

```
bool cv::v_check_any(const v_float64x2 & a)
```

AST · строки 1248–1249

```
1249 Возвращает v_check_any(v_reinterpret_as_u64(a))
```

<a id="sym-705945"></a>

## cv::OPENCV_HAL_IMPL_MSA_SELECT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1259 · function

```
cv::OPENCV_HAL_IMPL_MSA_SELECT(v_uint8x16,v16u8,v16u8)
```

Границы Ctags · строки 1259–1301

```
1300 Возвращает v_uint32x4((v4u32){ptr[0], ptr[1], ptr[2], ptr[3]})
```

<a id="sym-705946"></a>

## cv::v_load_expand_q

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1303 · function

```
v_int32x4 cv::v_load_expand_q(const schar * ptr)
```

AST · строки 1303–1306

```
1305 Возвращает v_int32x4((v4i32){ptr[0], ptr[1], ptr[2], ptr[3]})
```

<a id="sym-705947"></a>

## cv::OPENCV_HAL_IMPL_MSA_UNPACKS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1329 · function

```
cv::OPENCV_HAL_IMPL_MSA_UNPACKS(v_uint8x16,v16u8,v16i8,s8)
```

Границы Ctags · строки 1329–1361

```
1360 Возвращает v_int32x4(msa_cvttintq_s32_f32(a.val))
```

<a id="sym-705948"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1363 · function

```
v_int32x4 cv::v_floor(const v_float32x4 & a)
```

AST · строки 1363–1367

```
1365 Объявляет — v4i32 a1 = msa_cvttintq_s32_f32(a.val);
1366 Возвращает v_int32x4(msa_addq_s32(a1, MSA_TPV_REINTERPRET(v4i32, msa_cgtq_f32(msa_cvtfintq_f32_s32(a1), a.val))))
```

<a id="sym-705949"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1369 · function

```
v_int32x4 cv::v_ceil(const v_float32x4 & a)
```

AST · строки 1369–1373

```
1371 Объявляет — v4i32 a1 = msa_cvttintq_s32_f32(a.val);
1372 Возвращает v_int32x4(msa_subq_s32(a1, MSA_TPV_REINTERPRET(v4i32, msa_cgtq_f32(a.val, msa_cvtfintq_f32_s32(a1)))))
```

<a id="sym-705950"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1375 · function

```
v_int32x4 cv::v_trunc(const v_float32x4 & a)
```

AST · строки 1375–1378

```
1377 Возвращает v_int32x4(msa_cvttruncq_s32_f32(a.val))
```

<a id="sym-705951"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1380 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a)
```

AST · строки 1380–1383

```
1382 Возвращает v_int32x4(msa_pack_s64(msa_cvttintq_s64_f64(a.val), msa_dupq_n_s64(0)))
```

<a id="sym-705952"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1385 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1385–1388

```
1387 Возвращает v_int32x4(msa_pack_s64(msa_cvttintq_s64_f64(a.val), msa_cvttintq_s64_f64(b.val)))
```

<a id="sym-705953"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1390 · function

```
v_int32x4 cv::v_floor(const v_float64x2 & a)
```

AST · строки 1390–1394

```
1392 Объявляет — v2f64 a1 = msa_cvtrintq_f64(a.val);
1393 Возвращает v_int32x4(msa_pack_s64(msa_addq_s64(msa_cvttruncq_s64_f64(a1), MSA_TPV_REINTERPRET(v2i64, msa_cgtq_f64(a1, a.val))), msa_dupq_n_s64(0)))
```

<a id="sym-705954"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1396 · function

```
v_int32x4 cv::v_ceil(const v_float64x2 & a)
```

AST · строки 1396–1400

```
1398 Объявляет — v2f64 a1 = msa_cvtrintq_f64(a.val);
1399 Возвращает v_int32x4(msa_pack_s64(msa_subq_s64(msa_cvttruncq_s64_f64(a1), MSA_TPV_REINTERPRET(v2i64, msa_cgtq_f64(a.val, a1))), msa_dupq_n_s64(0)))
```

<a id="sym-705955"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1402 · function

```
v_int32x4 cv::v_trunc(const v_float64x2 & a)
```

AST · строки 1402–1405

```
1404 Возвращает v_int32x4(msa_pack_s64(msa_cvttruncq_s64_f64(a.val), msa_dupq_n_s64(0)))
```

<a id="sym-705956"></a>

## cv::OPENCV_HAL_IMPL_MSA_TRANSPOSE4x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1423 · function

```
cv::OPENCV_HAL_IMPL_MSA_TRANSPOSE4x4(v_uint32x4,v4u32,v4i32,s32)
```

Границы Ctags · строки 1423–1473

```
1472 Возвращает v_float32x4(msa_cvtfintq_f32_s32(a.val))
```

<a id="sym-705957"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1475 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a)
```

AST · строки 1475–1478

```
1477 Возвращает v_float32x4(msa_cvtfq_f32_f64(a.val, msa_dupq_n_f64(0.0f)))
```

<a id="sym-705958"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1480 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1480–1483

```
1482 Возвращает v_float32x4(msa_cvtfq_f32_f64(a.val, b.val))
```

<a id="sym-705959"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1485 · function

```
v_float64x2 cv::v_cvt_f64(const v_int32x4 & a)
```

AST · строки 1485–1488

```
1487 Возвращает v_float64x2(msa_cvtflq_f64_f32(msa_cvtfintq_f32_s32(a.val)))
```

<a id="sym-705960"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1490 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_int32x4 & a)
```

AST · строки 1490–1493

```
1492 Возвращает v_float64x2(msa_cvtfhq_f64_f32(msa_cvtfintq_f32_s32(a.val)))
```

<a id="sym-705961"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1495 · function

```
v_float64x2 cv::v_cvt_f64(const v_float32x4 & a)
```

AST · строки 1495–1498

```
1497 Возвращает v_float64x2(msa_cvtflq_f64_f32(a.val))
```

<a id="sym-705962"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1500 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_float32x4 & a)
```

AST · строки 1500–1503

```
1502 Возвращает v_float64x2(msa_cvtfhq_f64_f32(a.val))
```

<a id="sym-705963"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1505 · function

```
v_float64x2 cv::v_cvt_f64(const v_int64x2 & a)
```

AST · строки 1505–1508

```
1507 Возвращает v_float64x2(msa_cvtfintq_f64_s64(a.val))
```

<a id="sym-705964"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1511 · function

```
v_int8x16 cv::v_lut(const schar * tab,const int * idx)
```

AST с фрагментами · строки 1511–1533

```
1513 Объявляет — schar CV_DECL_ALIGNED(32)
1513 Записывает в elems[16] значение { tab[idx[ 0]], tab[idx[ 1]], tab[idx[ 2]], tab[idx[ 3]], tab[idx[ 4]], tab[idx[ 5]], tab[idx[ 6]], tab[idx[ 7]], tab[idx[ 8]], tab[idx[ 9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]] }
1532 Возвращает v_int8x16(msa_ld1q_s8(elems))
```

<a id="sym-705965"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1534 · function

```
v_int8x16 cv::v_lut_pairs(const schar * tab,const int * idx)
```

AST с фрагментами · строки 1534–1556

```
1536 Объявляет — schar CV_DECL_ALIGNED(32)
1536 Записывает в elems[16] значение { tab[idx[0]], tab[idx[0] + 1], tab[idx[1]], tab[idx[1] + 1], tab[idx[2]], tab[idx[2] + 1], tab[idx[3]], tab[idx[3] + 1], tab[idx[4]], tab[idx[4] + 1], tab[idx[5]], tab[idx[5] + 1], tab[idx[6]], tab[idx[6] + 1], tab[idx[7]], tab[idx[7] + 1] }
1555 Возвращает v_int8x16(msa_ld1q_s8(elems))
```

<a id="sym-705966"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1557 · function

```
v_int8x16 cv::v_lut_quads(const schar * tab,const int * idx)
```

AST с фрагментами · строки 1557–1579

```
1559 Объявляет — schar CV_DECL_ALIGNED(32)
1559 Записывает в elems[16] значение { tab[idx[0]], tab[idx[0] + 1], tab[idx[0] + 2], tab[idx[0] + 3], tab[idx[1]], tab[idx[1] + 1], tab[idx[1] + 2], tab[idx[1] + 3], tab[idx[2]], tab[idx[2] + 1], tab[idx[2] + 2], tab[idx[2] + 3], tab[idx[3]], tab[idx[3] + 1], tab[idx[3] + 2], tab[idx[3] + 3] }
1578 Возвращает v_int8x16(msa_ld1q_s8(elems))
```

<a id="sym-705967"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1580 · function

```
v_uint8x16 cv::v_lut(const uchar * tab,const int * idx)
```

AST · строки 1580–1580

```
1580 Возвращает v_reinterpret_as_u8(v_lut((schar*)tab, idx))
```

<a id="sym-705968"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1581 · function

```
v_uint8x16 cv::v_lut_pairs(const uchar * tab,const int * idx)
```

AST · строки 1581–1581

```
1581 Возвращает v_reinterpret_as_u8(v_lut_pairs((schar*)tab, idx))
```

<a id="sym-705969"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1582 · function

```
v_uint8x16 cv::v_lut_quads(const uchar * tab,const int * idx)
```

AST · строки 1582–1582

```
1582 Возвращает v_reinterpret_as_u8(v_lut_quads((schar*)tab, idx))
```

<a id="sym-705970"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1585 · function

```
v_int16x8 cv::v_lut(const short * tab,const int * idx)
```

AST с фрагментами · строки 1585–1599

```
1587 Объявляет — short CV_DECL_ALIGNED(32)
1587 Записывает в elems[8] значение { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]], tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]] }
1598 Возвращает v_int16x8(msa_ld1q_s16(elems))
```

<a id="sym-705971"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1600 · function

```
v_int16x8 cv::v_lut_pairs(const short * tab,const int * idx)
```

AST с фрагментами · строки 1600–1614

```
1602 Объявляет — short CV_DECL_ALIGNED(32)
1602 Записывает в elems[8] значение { tab[idx[0]], tab[idx[0] + 1], tab[idx[1]], tab[idx[1] + 1], tab[idx[2]], tab[idx[2] + 1], tab[idx[3]], tab[idx[3] + 1] }
1613 Возвращает v_int16x8(msa_ld1q_s16(elems))
```

<a id="sym-705972"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1615 · function

```
v_int16x8 cv::v_lut_quads(const short * tab,const int * idx)
```

AST · строки 1615–1618

```
1617 Возвращает v_int16x8(msa_combine_s16(msa_ld1_s16(tab + idx[0]), msa_ld1_s16(tab + idx[1])))
```

<a id="sym-705973"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1619 · function

```
v_uint16x8 cv::v_lut(const ushort * tab,const int * idx)
```

AST · строки 1619–1619

```
1619 Возвращает v_reinterpret_as_u16(v_lut((short*)tab, idx))
```

<a id="sym-705974"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1620 · function

```
v_uint16x8 cv::v_lut_pairs(const ushort * tab,const int * idx)
```

AST · строки 1620–1620

```
1620 Возвращает v_reinterpret_as_u16(v_lut_pairs((short*)tab, idx))
```

<a id="sym-705975"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1621 · function

```
v_uint16x8 cv::v_lut_quads(const ushort * tab,const int * idx)
```

AST · строки 1621–1621

```
1621 Возвращает v_reinterpret_as_u16(v_lut_quads((short*)tab, idx))
```

<a id="sym-705976"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1623 · function

```
v_int32x4 cv::v_lut(const int * tab,const int * idx)
```

AST с фрагментами · строки 1623–1633

```
1625 Объявляет — int CV_DECL_ALIGNED(32)
1625 Записывает в elems[4] значение { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]] }
1632 Возвращает v_int32x4(msa_ld1q_s32(elems))
```

<a id="sym-705977"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1634 · function

```
v_int32x4 cv::v_lut_pairs(const int * tab,const int * idx)
```

AST · строки 1634–1637

```
1636 Возвращает v_int32x4(msa_combine_s32(msa_ld1_s32(tab + idx[0]), msa_ld1_s32(tab + idx[1])))
```

<a id="sym-705978"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1638 · function

```
v_int32x4 cv::v_lut_quads(const int * tab,const int * idx)
```

AST · строки 1638–1641

```
1640 Возвращает v_int32x4(msa_ld1q_s32(tab + idx[0]))
```

<a id="sym-705979"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1642 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const int * idx)
```

AST · строки 1642–1642

```
1642 Возвращает v_reinterpret_as_u32(v_lut((int*)tab, idx))
```

<a id="sym-705980"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1643 · function

```
v_uint32x4 cv::v_lut_pairs(const unsigned * tab,const int * idx)
```

AST · строки 1643–1643

```
1643 Возвращает v_reinterpret_as_u32(v_lut_pairs((int*)tab, idx))
```

<a id="sym-705981"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1644 · function

```
v_uint32x4 cv::v_lut_quads(const unsigned * tab,const int * idx)
```

AST · строки 1644–1644

```
1644 Возвращает v_reinterpret_as_u32(v_lut_quads((int*)tab, idx))
```

<a id="sym-705982"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1646 · function

```
v_int64x2 cv::v_lut(const int64_t * tab,const int * idx)
```

AST · строки 1646–1649

```
1648 Возвращает v_int64x2(msa_combine_s64(msa_create_s64(tab[idx[0]]), msa_create_s64(tab[idx[1]])))
```

<a id="sym-705983"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1650 · function

```
v_int64x2 cv::v_lut_pairs(const int64_t * tab,const int * idx)
```

AST · строки 1650–1653

```
1652 Возвращает v_int64x2(msa_ld1q_s64(tab + idx[0]))
```

<a id="sym-705984"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1654 · function

```
v_uint64x2 cv::v_lut(const uint64_t * tab,const int * idx)
```

AST · строки 1654–1654

```
1654 Возвращает v_reinterpret_as_u64(v_lut((const int64_t *)tab, idx))
```

<a id="sym-705985"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1655 · function

```
v_uint64x2 cv::v_lut_pairs(const uint64_t * tab,const int * idx)
```

AST · строки 1655–1655

```
1655 Возвращает v_reinterpret_as_u64(v_lut_pairs((const int64_t *)tab, idx))
```

<a id="sym-705986"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1657 · function

```
v_float32x4 cv::v_lut(const float * tab,const int * idx)
```

AST с фрагментами · строки 1657–1667

```
1659 Объявляет — float CV_DECL_ALIGNED(32)
1659 Записывает в elems[4] значение { tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]] }
1666 Возвращает v_float32x4(msa_ld1q_f32(elems))
```

<a id="sym-705987"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1668 · function

```
v_float32x4 cv::v_lut_pairs(const float * tab,const int * idx)
```

AST с фрагментами · строки 1668–1676

```
1670 Объявляет — uint64 CV_DECL_ALIGNED(32)
1670 Записывает в elems[2] значение { *(uint64*)(tab + idx[0]), *(uint64*)(tab + idx[1]) }
1675 Возвращает v_float32x4(MSA_TPV_REINTERPRET(v4f32, msa_ld1q_u64(elems)))
```

<a id="sym-705988"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1677 · function

```
v_float32x4 cv::v_lut_quads(const float * tab,const int * idx)
```

AST · строки 1677–1680

```
1679 Возвращает v_float32x4(msa_ld1q_f32(tab + idx[0]))
```

<a id="sym-705989"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1682 · function

```
v_int32x4 cv::v_lut(const int * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 1682–1688

```
1684 Объявляет — int CV_DECL_ALIGNED(32)
1684 Операция — idx[4]
1685 Вызывает v_store_aligned(idx, idxvec)
1687 Возвращает v_int32x4(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]])
```

<a id="sym-705990"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1690 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 1690–1700

```
1692 Объявляет — unsigned CV_DECL_ALIGNED(32)
1692 Записывает в elems[4] значение { tab[msa_getq_lane_s32(idxvec.val, 0)], tab[msa_getq_lane_s32(idxvec.val, 1)], tab[msa_getq_lane_s32(idxvec.val, 2)], tab[msa_getq_lane_s32(idxvec.val, 3)] }
1699 Возвращает v_uint32x4(msa_ld1q_u32(elems))
```

<a id="sym-705991"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1702 · function

```
v_float32x4 cv::v_lut(const float * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 1702–1708

```
1704 Объявляет — int CV_DECL_ALIGNED(32)
1704 Операция — idx[4]
1705 Вызывает v_store_aligned(idx, idxvec)
1707 Возвращает v_float32x4(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]])
```

<a id="sym-705992"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1710 · function

```
void cv::v_lut_deinterleave(const float * tab,const v_int32x4 & idxvec,v_float32x4 & x,v_float32x4 & y)
```

AST с фрагментами · строки 1710–1719

```
1712 Объявляет — int CV_DECL_ALIGNED(32)
1712 Операция — idx[4]
1713 Вызывает v_store_aligned(idx, idxvec)
1715 Объявляет — v4f32 xy02 = msa_combine_f32(msa_ld1_f32(tab + idx[0]), msa_ld1_f32(tab + idx[2]));
1716 Объявляет — v4f32 xy13 = msa_combine_f32(msa_ld1_f32(tab + idx[1]), msa_ld1_f32(tab + idx[3]));
1717 Записывает в x значение v_float32x4(MSA_TPV_REINTERPRET(v4f32, msa_ilvevq_s32(MSA_TPV_REINTERPRET(v4i32, xy13), MSA_TPV_REINTERPRET(v4i32, xy02))))
1718 Записывает в y значение v_float32x4(MSA_TPV_REINTERPRET(v4f32, msa_ilvodq_s32(MSA_TPV_REINTERPRET(v4i32, xy13), MSA_TPV_REINTERPRET(v4i32, xy02))))
```

<a id="sym-705993"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1721 · function

```
v_int8x16 cv::v_interleave_pairs(const v_int8x16 & vec)
```

AST · строки 1721–1725

```
1723 Объявляет — v_int8x16 c = v_int8x16(__builtin_msa_vshf_b((v16i8)((v2i64){0x0705060403010200, 0x0F0D0E0C0B090A08}), msa_dupq_n_s8(0), vec.val));
1724 Возвращает c
```

<a id="sym-705994"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1726 · function

```
v_uint8x16 cv::v_interleave_pairs(const v_uint8x16 & vec)
```

AST · строки 1726–1727

```
1727 Возвращает v_reinterpret_as_u8(v_interleave_pairs(v_reinterpret_as_s8(vec)))
```

<a id="sym-705995"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1728 · function

```
v_int8x16 cv::v_interleave_quads(const v_int8x16 & vec)
```

AST · строки 1728–1732

```
1730 Объявляет — v_int8x16 c = v_int8x16(__builtin_msa_vshf_b((v16i8)((v2i64){0x0703060205010400, 0x0F0B0E0A0D090C08}), msa_dupq_n_s8(0), vec.val));
1731 Возвращает c
```

<a id="sym-705996"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1733 · function

```
v_uint8x16 cv::v_interleave_quads(const v_uint8x16 & vec)
```

AST · строки 1733–1733

```
1733 Возвращает v_reinterpret_as_u8(v_interleave_quads(v_reinterpret_as_s8(vec)))
```

<a id="sym-705997"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1735 · function

```
v_int16x8 cv::v_interleave_pairs(const v_int16x8 & vec)
```

AST · строки 1735–1739

```
1737 Объявляет — v_int16x8 c = v_int16x8(__builtin_msa_vshf_h((v8i16)((v2i64){0x0003000100020000, 0x0007000500060004}), msa_dupq_n_s16(0), vec.val));
1738 Возвращает c
```

<a id="sym-705998"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1741 · function

```
v_uint16x8 cv::v_interleave_pairs(const v_uint16x8 & vec)
```

AST · строки 1741–1741

```
1741 Возвращает v_reinterpret_as_u16(v_interleave_pairs(v_reinterpret_as_s16(vec)))
```

<a id="sym-705999"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1743 · function

```
v_int16x8 cv::v_interleave_quads(const v_int16x8 & vec)
```

AST · строки 1743–1747

```
1745 Объявляет — v_int16x8 c = v_int16x8(__builtin_msa_vshf_h((v8i16)((v2i64){0x0005000100040000, 0x0007000300060002}), msa_dupq_n_s16(0), vec.val));
1746 Возвращает c
```

<a id="sym-706000"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_msa.hpp, строка 1749 · function

```
v_uint16x8 cv::v_interleave_quads(const v_uint16x8 & vec)
```

AST · строки 1749–1749

```
1749 Возвращает v_reinterpret_as_u16(v_interleave_quads(v_reinterpret_as_s16(vec)))
```

