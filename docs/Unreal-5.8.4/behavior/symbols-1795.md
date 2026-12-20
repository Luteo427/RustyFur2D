# Записи 1794001–1795000

[По модулям](README.md) · [Предыдущий том](symbols-1794.md) · [Следующий том](symbols-1796.md)

<a id="sym-1794001"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1326 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcmp_le(const Packet2ul & a,const Packet2ul & b)
```

Границы Ctags · строки 1326–1335

```
1328 Ветка препроцессора — #if EIGEN_ARCH_ARM64
1329   Возвращает vcleq_u64(a,b)
1330   Ветка препроцессора — #else
1331     Возвращает vcombine_u64( vdup_n_u64(vgetq_lane_u64(a, 0) <= vgetq_lane_u64(b, 0) ? numext::uint64_t(-1) : 0), vdup_n_u64(vgetq_lane_u64(a, 1) <= vgetq_lane_u64(b, 1) ? numext::uint64_t(-1) : 0))
```

<a id="sym-1794002"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1337 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pcmp_lt(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 1337–1338

```
1338 Возвращает vreinterpret_f32_u32(vclt_f32(a,b))
```

<a id="sym-1794003"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1339 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_lt(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 1339–1340

```
1340 Возвращает vreinterpretq_f32_u32(vcltq_f32(a,b))
```

<a id="sym-1794004"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1341 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pcmp_lt(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 1341–1346

```
1343 Возвращает vget_lane_s32(vreinterpret_s32_u8(vclt_s8( vreinterpret_s8_s32(vdup_n_s32(a)), vreinterpret_s8_s32(vdup_n_s32(b)))), 0)
```

<a id="sym-1794005"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1347 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pcmp_lt(const Packet8c & a,const Packet8c & b)
```

Границы Ctags · строки 1347–1348

```
1348 Возвращает vreinterpret_s8_u8(vclt_s8(a,b))
```

<a id="sym-1794006"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1349 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcmp_lt(const Packet16c & a,const Packet16c & b)
```

Границы Ctags · строки 1349–1350

```
1350 Возвращает vreinterpretq_s8_u8(vcltq_s8(a,b))
```

<a id="sym-1794007"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1351 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pcmp_lt(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 1351–1356

```
1353 Возвращает vget_lane_u32(vreinterpret_u32_u8(vclt_u8( vreinterpret_u8_u32(vdup_n_u32(a)), vreinterpret_u8_u32(vdup_n_u32(b)))), 0)
```

<a id="sym-1794008"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1357 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pcmp_lt(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vclt_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1357–1358

```
1358 Возвращает vclt_u8(a,b)
```

<a id="sym-1794009"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1359 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcmp_lt(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vcltq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1359–1360

```
1360 Возвращает vcltq_u8(a,b)
```

<a id="sym-1794010"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1361 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pcmp_lt(const Packet4s & a,const Packet4s & b)
```

Границы Ctags · строки 1361–1362

```
1362 Возвращает vreinterpret_s16_u16(vclt_s16(a,b))
```

<a id="sym-1794011"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1363 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcmp_lt(const Packet8s & a,const Packet8s & b)
```

Границы Ctags · строки 1363–1364

```
1364 Возвращает vreinterpretq_s16_u16(vcltq_s16(a,b))
```

<a id="sym-1794012"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1365 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pcmp_lt(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vclt_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1365–1366

```
1366 Возвращает vclt_u16(a,b)
```

<a id="sym-1794013"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1367 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcmp_lt(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vcltq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1367–1368

```
1368 Возвращает vcltq_u16(a,b)
```

<a id="sym-1794014"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1369 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pcmp_lt(const Packet2i & a,const Packet2i & b)
```

Границы Ctags · строки 1369–1370

```
1370 Возвращает vreinterpret_s32_u32(vclt_s32(a,b))
```

<a id="sym-1794015"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1371 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcmp_lt(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 1371–1372

```
1372 Возвращает vreinterpretq_s32_u32(vcltq_s32(a,b))
```

<a id="sym-1794016"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1373 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pcmp_lt(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vclt_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1373–1374

```
1374 Возвращает vclt_u32(a,b)
```

<a id="sym-1794017"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1375 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcmp_lt(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vcltq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1375–1376

```
1376 Возвращает vcltq_u32(a,b)
```

<a id="sym-1794018"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1377 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcmp_lt(const Packet2l & a,const Packet2l & b)
```

Границы Ctags · строки 1377–1386

```
1379 Ветка препроцессора — #if EIGEN_ARCH_ARM64
1380   Возвращает vreinterpretq_s64_u64(vcltq_s64(a,b))
1381   Ветка препроцессора — #else
1382     Возвращает vcombine_s64( vdup_n_s64(vgetq_lane_s64(a, 0) < vgetq_lane_s64(b, 0) ? numext::int64_t(-1) : 0), vdup_n_s64(vgetq_lane_s64(a, 1) < vgetq_lane_s64(b, 1) ? numext::int64_t(-1) : 0))
```

<a id="sym-1794019"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1387 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcmp_lt(const Packet2ul & a,const Packet2ul & b)
```

Границы Ctags · строки 1387–1396

```
1389 Ветка препроцессора — #if EIGEN_ARCH_ARM64
1390   Возвращает vcltq_u64(a,b)
1391   Ветка препроцессора — #else
1392     Возвращает vcombine_u64( vdup_n_u64(vgetq_lane_u64(a, 0) < vgetq_lane_u64(b, 0) ? numext::uint64_t(-1) : 0), vdup_n_u64(vgetq_lane_u64(a, 1) < vgetq_lane_u64(b, 1) ? numext::uint64_t(-1) : 0))
```

<a id="sym-1794020"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1398 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pcmp_eq(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 1398–1399

```
1399 Возвращает vreinterpret_f32_u32(vceq_f32(a,b))
```

<a id="sym-1794021"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1400 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_eq(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 1400–1401

```
1401 Возвращает vreinterpretq_f32_u32(vceqq_f32(a,b))
```

<a id="sym-1794022"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1402 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pcmp_eq(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 1402–1407

```
1404 Возвращает vget_lane_s32(vreinterpret_s32_u8(vceq_s8( vreinterpret_s8_s32(vdup_n_s32(a)), vreinterpret_s8_s32(vdup_n_s32(b)))), 0)
```

<a id="sym-1794023"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1408 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pcmp_eq(const Packet8c & a,const Packet8c & b)
```

Границы Ctags · строки 1408–1409

```
1409 Возвращает vreinterpret_s8_u8(vceq_s8(a,b))
```

<a id="sym-1794024"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1410 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcmp_eq(const Packet16c & a,const Packet16c & b)
```

Границы Ctags · строки 1410–1411

```
1411 Возвращает vreinterpretq_s8_u8(vceqq_s8(a,b))
```

<a id="sym-1794025"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1412 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pcmp_eq(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 1412–1417

```
1414 Возвращает vget_lane_u32(vreinterpret_u32_u8(vceq_u8( vreinterpret_u8_u32(vdup_n_u32(a)), vreinterpret_u8_u32(vdup_n_u32(b)))), 0)
```

<a id="sym-1794026"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1418 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pcmp_eq(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vceq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1418–1419

```
1419 Возвращает vceq_u8(a,b)
```

<a id="sym-1794027"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1420 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcmp_eq(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vceqq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1420–1421

```
1421 Возвращает vceqq_u8(a,b)
```

<a id="sym-1794028"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1422 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pcmp_eq(const Packet4s & a,const Packet4s & b)
```

Границы Ctags · строки 1422–1423

```
1423 Возвращает vreinterpret_s16_u16(vceq_s16(a,b))
```

<a id="sym-1794029"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1424 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcmp_eq(const Packet8s & a,const Packet8s & b)
```

Границы Ctags · строки 1424–1425

```
1425 Возвращает vreinterpretq_s16_u16(vceqq_s16(a,b))
```

<a id="sym-1794030"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1426 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pcmp_eq(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vceq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1426–1427

```
1427 Возвращает vceq_u16(a,b)
```

<a id="sym-1794031"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1428 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcmp_eq(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vceqq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1428–1429

```
1429 Возвращает vceqq_u16(a,b)
```

<a id="sym-1794032"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1430 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pcmp_eq(const Packet2i & a,const Packet2i & b)
```

Границы Ctags · строки 1430–1431

```
1431 Возвращает vreinterpret_s32_u32(vceq_s32(a,b))
```

<a id="sym-1794033"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1432 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcmp_eq(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 1432–1433

```
1433 Возвращает vreinterpretq_s32_u32(vceqq_s32(a,b))
```

<a id="sym-1794034"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1434 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pcmp_eq(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vceq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1434–1435

```
1435 Возвращает vceq_u32(a,b)
```

<a id="sym-1794035"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1436 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcmp_eq(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vceqq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1436–1437

```
1437 Возвращает vceqq_u32(a,b)
```

<a id="sym-1794036"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1438 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcmp_eq(const Packet2l & a,const Packet2l & b)
```

Границы Ctags · строки 1438–1447

```
1440 Ветка препроцессора — #if EIGEN_ARCH_ARM64
1441   Возвращает vreinterpretq_s64_u64(vceqq_s64(a,b))
1442   Ветка препроцессора — #else
1443     Возвращает vcombine_s64( vdup_n_s64(vgetq_lane_s64(a, 0) == vgetq_lane_s64(b, 0) ? numext::int64_t(-1) : 0), vdup_n_s64(vgetq_lane_s64(a, 1) == vgetq_lane_s64(b, 1) ? numext::int64_t(-1) : 0))
```

<a id="sym-1794037"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1448 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcmp_eq(const Packet2ul & a,const Packet2ul & b)
```

Границы Ctags · строки 1448–1457

```
1450 Ветка препроцессора — #if EIGEN_ARCH_ARM64
1451   Возвращает vceqq_u64(a,b)
1452   Ветка препроцессора — #else
1453     Возвращает vcombine_u64( vdup_n_u64(vgetq_lane_u64(a, 0) == vgetq_lane_u64(b, 0) ? numext::uint64_t(-1) : 0), vdup_n_u64(vgetq_lane_u64(a, 1) == vgetq_lane_u64(b, 1) ? numext::uint64_t(-1) : 0))
```

<a id="sym-1794038"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1459 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pcmp_lt_or_nan(const Packet2f & a,const Packet2f & b)
```

AST · строки 1459–1460

```
1460 Возвращает vreinterpret_f32_u32(vmvn_u32(vcge_f32(a,b)))
```

<a id="sym-1794039"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1461 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_lt_or_nan(const Packet4f & a,const Packet4f & b)
```

AST · строки 1461–1462

```
1462 Возвращает vreinterpretq_f32_u32(vmvnq_u32(vcgeq_f32(a,b)))
```

<a id="sym-1794040"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1465 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pand(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 1465–1466

```
1466 Возвращает vreinterpret_f32_u32(vand_u32(vreinterpret_u32_f32(a),vreinterpret_u32_f32(b)))
```

<a id="sym-1794041"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1467 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pand(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 1467–1468

```
1468 Возвращает vreinterpretq_f32_u32(vandq_u32(vreinterpretq_u32_f32(a),vreinterpretq_u32_f32(b)))
```

<a id="sym-1794042"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1469 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pand(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 1469–1470

```
1470 Возвращает a & b
```

<a id="sym-1794043"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1471 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pand(const Packet8c & a,const Packet8c & b)
```

Возвращает результат vand_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1471–1472

```
1472 Возвращает vand_s8(a,b)
```

<a id="sym-1794044"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1473 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pand(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vandq_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1473–1474

```
1474 Возвращает vandq_s8(a,b)
```

<a id="sym-1794045"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1475 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pand(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 1475–1476

```
1476 Возвращает a & b
```

<a id="sym-1794046"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1477 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pand(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vand_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1477–1478

```
1478 Возвращает vand_u8(a,b)
```

<a id="sym-1794047"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1479 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pand(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vandq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1479–1480

```
1480 Возвращает vandq_u8(a,b)
```

<a id="sym-1794048"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1481 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pand(const Packet4s & a,const Packet4s & b)
```

Возвращает результат vand_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1481–1481

```
1481 Возвращает vand_s16(a,b)
```

<a id="sym-1794049"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1482 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pand(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vandq_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1482–1482

```
1482 Возвращает vandq_s16(a,b)
```

<a id="sym-1794050"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1483 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pand(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vand_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1483–1484

```
1484 Возвращает vand_u16(a,b)
```

<a id="sym-1794051"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1485 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pand(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vandq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1485–1486

```
1486 Возвращает vandq_u16(a,b)
```

<a id="sym-1794052"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1487 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pand(const Packet2i & a,const Packet2i & b)
```

Возвращает результат vand_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1487–1487

```
1487 Возвращает vand_s32(a,b)
```

<a id="sym-1794053"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1488 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pand(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vandq_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1488–1488

```
1488 Возвращает vandq_s32(a,b)
```

<a id="sym-1794054"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1489 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pand(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vand_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1489–1490

```
1490 Возвращает vand_u32(a,b)
```

<a id="sym-1794055"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1491 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pand(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vandq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1491–1492

```
1492 Возвращает vandq_u32(a,b)
```

<a id="sym-1794056"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1493 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pand(const Packet2l & a,const Packet2l & b)
```

Возвращает результат vandq_s64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1493–1493

```
1493 Возвращает vandq_s64(a,b)
```

<a id="sym-1794057"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1494 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pand(const Packet2ul & a,const Packet2ul & b)
```

Возвращает результат vandq_u64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1494–1495

```
1495 Возвращает vandq_u64(a,b)
```

<a id="sym-1794058"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1497 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::por(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 1497–1498

```
1498 Возвращает vreinterpret_f32_u32(vorr_u32(vreinterpret_u32_f32(a),vreinterpret_u32_f32(b)))
```

<a id="sym-1794059"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1499 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::por(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 1499–1500

```
1500 Возвращает vreinterpretq_f32_u32(vorrq_u32(vreinterpretq_u32_f32(a),vreinterpretq_u32_f32(b)))
```

<a id="sym-1794060"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1501 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::por(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 1501–1502

```
1502 Возвращает a | b
```

<a id="sym-1794061"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1503 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::por(const Packet8c & a,const Packet8c & b)
```

Возвращает результат vorr_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1503–1503

```
1503 Возвращает vorr_s8(a,b)
```

<a id="sym-1794062"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1504 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::por(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vorrq_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1504–1505

```
1505 Возвращает vorrq_s8(a,b)
```

<a id="sym-1794063"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1506 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::por(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 1506–1507

```
1507 Возвращает a | b
```

<a id="sym-1794064"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1508 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::por(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vorr_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1508–1509

```
1509 Возвращает vorr_u8(a,b)
```

<a id="sym-1794065"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1510 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::por(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vorrq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1510–1511

```
1511 Возвращает vorrq_u8(a,b)
```

<a id="sym-1794066"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1512 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::por(const Packet4s & a,const Packet4s & b)
```

Возвращает результат vorr_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1512–1513

```
1513 Возвращает vorr_s16(a,b)
```

<a id="sym-1794067"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1514 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::por(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vorrq_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1514–1515

```
1515 Возвращает vorrq_s16(a,b)
```

<a id="sym-1794068"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1516 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::por(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vorr_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1516–1517

```
1517 Возвращает vorr_u16(a,b)
```

<a id="sym-1794069"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1518 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::por(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vorrq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1518–1519

```
1519 Возвращает vorrq_u16(a,b)
```

<a id="sym-1794070"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1520 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::por(const Packet2i & a,const Packet2i & b)
```

Возвращает результат vorr_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1520–1520

```
1520 Возвращает vorr_s32(a,b)
```

<a id="sym-1794071"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1521 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::por(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vorrq_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1521–1521

```
1521 Возвращает vorrq_s32(a,b)
```

<a id="sym-1794072"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1522 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::por(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vorr_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1522–1523

```
1523 Возвращает vorr_u32(a,b)
```

<a id="sym-1794073"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1524 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::por(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vorrq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1524–1525

```
1525 Возвращает vorrq_u32(a,b)
```

<a id="sym-1794074"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1526 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::por(const Packet2l & a,const Packet2l & b)
```

Возвращает результат vorrq_s64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1526–1527

```
1527 Возвращает vorrq_s64(a,b)
```

<a id="sym-1794075"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1528 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::por(const Packet2ul & a,const Packet2ul & b)
```

Возвращает результат vorrq_u64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1528–1529

```
1529 Возвращает vorrq_u64(a,b)
```

<a id="sym-1794076"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1531 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pxor(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 1531–1532

```
1532 Возвращает vreinterpret_f32_u32(veor_u32(vreinterpret_u32_f32(a),vreinterpret_u32_f32(b)))
```

<a id="sym-1794077"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1533 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pxor(const Packet4f & a,const Packet4f & b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_PACKET_MATH_NEON_H
```

Границы Ctags · строки 1533–1534

```
1534 Возвращает vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(a),vreinterpretq_u32_f32(b)))
```

<a id="sym-1794078"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1535 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pxor(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 1535–1536

```
1536 Возвращает a ^ b
```

<a id="sym-1794079"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1537 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pxor(const Packet8c & a,const Packet8c & b)
```

Возвращает результат veor_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1537–1538

```
1538 Возвращает veor_s8(a,b)
```

<a id="sym-1794080"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1539 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pxor(const Packet16c & a,const Packet16c & b)
```

Возвращает результат veorq_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1539–1540

```
1540 Возвращает veorq_s8(a,b)
```

<a id="sym-1794081"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1541 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pxor(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 1541–1542

```
1542 Возвращает a ^ b
```

<a id="sym-1794082"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1543 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pxor(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат veor_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1543–1544

```
1544 Возвращает veor_u8(a,b)
```

<a id="sym-1794083"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1545 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pxor(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат veorq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1545–1546

```
1546 Возвращает veorq_u8(a,b)
```

<a id="sym-1794084"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1547 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pxor(const Packet4s & a,const Packet4s & b)
```

Возвращает результат veor_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1547–1547

```
1547 Возвращает veor_s16(a,b)
```

<a id="sym-1794085"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1548 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pxor(const Packet8s & a,const Packet8s & b)
```

Возвращает результат veorq_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1548–1548

```
1548 Возвращает veorq_s16(a,b)
```

<a id="sym-1794086"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1549 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pxor(const Packet4us & a,const Packet4us & b)
```

Возвращает результат veor_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1549–1550

```
1550 Возвращает veor_u16(a,b)
```

<a id="sym-1794087"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1551 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pxor(const Packet8us & a,const Packet8us & b)
```

Возвращает результат veorq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1551–1552

```
1552 Возвращает veorq_u16(a,b)
```

<a id="sym-1794088"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1553 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pxor(const Packet2i & a,const Packet2i & b)
```

Возвращает результат veor_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1553–1553

```
1553 Возвращает veor_s32(a,b)
```

<a id="sym-1794089"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1554 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pxor(const Packet4i & a,const Packet4i & b)
```

Возвращает результат veorq_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1554–1554

```
1554 Возвращает veorq_s32(a,b)
```

<a id="sym-1794090"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1555 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pxor(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат veor_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1555–1556

```
1556 Возвращает veor_u32(a,b)
```

<a id="sym-1794091"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1557 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pxor(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат veorq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1557–1558

```
1558 Возвращает veorq_u32(a,b)
```

<a id="sym-1794092"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1559 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pxor(const Packet2l & a,const Packet2l & b)
```

Возвращает результат veorq_s64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1559–1560

```
1560 Возвращает veorq_s64(a,b)
```

<a id="sym-1794093"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1561 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pxor(const Packet2ul & a,const Packet2ul & b)
```

Возвращает результат veorq_u64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1561–1562

```
1562 Возвращает veorq_u64(a,b)
```

<a id="sym-1794094"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1564 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pandnot(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 1564–1565

```
1565 Возвращает vreinterpret_f32_u32(vbic_u32(vreinterpret_u32_f32(a),vreinterpret_u32_f32(b)))
```

<a id="sym-1794095"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1566 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pandnot(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 1566–1567

```
1567 Возвращает vreinterpretq_f32_u32(vbicq_u32(vreinterpretq_u32_f32(a),vreinterpretq_u32_f32(b)))
```

<a id="sym-1794096"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1568 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pandnot(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 1568–1569

```
1569 Возвращает a & ~b
```

<a id="sym-1794097"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1570 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pandnot(const Packet8c & a,const Packet8c & b)
```

Возвращает результат vbic_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1570–1570

```
1570 Возвращает vbic_s8(a,b)
```

<a id="sym-1794098"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1571 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pandnot(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vbicq_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1571–1571

```
1571 Возвращает vbicq_s8(a,b)
```

<a id="sym-1794099"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1572 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pandnot(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 1572–1573

```
1573 Возвращает a & ~b
```

<a id="sym-1794100"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1574 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pandnot(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vbic_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1574–1575

```
1575 Возвращает vbic_u8(a,b)
```

<a id="sym-1794101"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1576 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pandnot(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vbicq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1576–1577

```
1577 Возвращает vbicq_u8(a,b)
```

<a id="sym-1794102"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1578 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pandnot(const Packet4s & a,const Packet4s & b)
```

Возвращает результат vbic_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1578–1579

```
1579 Возвращает vbic_s16(a,b)
```

<a id="sym-1794103"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1580 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pandnot(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vbicq_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1580–1581

```
1581 Возвращает vbicq_s16(a,b)
```

<a id="sym-1794104"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1582 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pandnot(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vbic_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1582–1583

```
1583 Возвращает vbic_u16(a,b)
```

<a id="sym-1794105"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1584 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pandnot(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vbicq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1584–1585

```
1585 Возвращает vbicq_u16(a,b)
```

<a id="sym-1794106"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1586 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pandnot(const Packet2i & a,const Packet2i & b)
```

Возвращает результат vbic_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1586–1587

```
1587 Возвращает vbic_s32(a,b)
```

<a id="sym-1794107"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1588 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pandnot(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vbicq_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1588–1589

```
1589 Возвращает vbicq_s32(a,b)
```

<a id="sym-1794108"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1590 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pandnot(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vbic_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1590–1591

```
1591 Возвращает vbic_u32(a,b)
```

<a id="sym-1794109"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1592 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pandnot(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vbicq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1592–1593

```
1593 Возвращает vbicq_u32(a,b)
```

<a id="sym-1794110"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1594 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pandnot(const Packet2l & a,const Packet2l & b)
```

Возвращает результат vbicq_s64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1594–1595

```
1595 Возвращает vbicq_s64(a,b)
```

<a id="sym-1794111"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1596 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pandnot(const Packet2ul & a,const Packet2ul & b)
```

Возвращает результат vbicq_u64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1596–1597

```
1597 Возвращает vbicq_u64(a,b)
```

<a id="sym-1794112"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1600 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::parithmetic_shift_right(Packet4c & a)
```

AST · строки 1600–1601

```
1601 Возвращает vget_lane_s32(vreinterpret_s32_s8(vshr_n_s8(vreinterpret_s8_s32(vdup_n_s32(a)), N)), 0)
```

<a id="sym-1794113"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1602 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::parithmetic_shift_right(Packet8c a)
```

Возвращает результат vshr_n_s8 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1602–1602

```
1602 Возвращает vshr_n_s8(a,N)
```

<a id="sym-1794114"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1603 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::parithmetic_shift_right(Packet16c a)
```

Возвращает результат vshrq_n_s8 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1603–1603

```
1603 Возвращает vshrq_n_s8(a,N)
```

<a id="sym-1794115"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1604 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::parithmetic_shift_right(Packet4uc & a)
```

AST · строки 1604–1605

```
1605 Возвращает vget_lane_u32(vreinterpret_u32_u8(vshr_n_u8(vreinterpret_u8_u32(vdup_n_u32(a)), N)), 0)
```

<a id="sym-1794116"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1606 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::parithmetic_shift_right(Packet8uc a)
```

Возвращает результат vshr_n_u8 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1606–1606

```
1606 Возвращает vshr_n_u8(a,N)
```

<a id="sym-1794117"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1607 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::parithmetic_shift_right(Packet16uc a)
```

Возвращает результат vshrq_n_u8 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1607–1607

```
1607 Возвращает vshrq_n_u8(a,N)
```

<a id="sym-1794118"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1608 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::parithmetic_shift_right(Packet4s a)
```

Возвращает результат vshr_n_s16 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1608–1608

```
1608 Возвращает vshr_n_s16(a,N)
```

<a id="sym-1794119"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1609 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::parithmetic_shift_right(Packet8s a)
```

Возвращает результат vshrq_n_s16 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1609–1609

```
1609 Возвращает vshrq_n_s16(a,N)
```

<a id="sym-1794120"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1610 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::parithmetic_shift_right(Packet4us a)
```

Возвращает результат vshr_n_u16 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1610–1610

```
1610 Возвращает vshr_n_u16(a,N)
```

<a id="sym-1794121"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1611 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::parithmetic_shift_right(Packet8us a)
```

Возвращает результат vshrq_n_u16 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1611–1611

```
1611 Возвращает vshrq_n_u16(a,N)
```

<a id="sym-1794122"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1612 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::parithmetic_shift_right(Packet2i a)
```

Возвращает результат vshr_n_s32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1612–1612

```
1612 Возвращает vshr_n_s32(a,N)
```

<a id="sym-1794123"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1613 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::parithmetic_shift_right(Packet4i a)
```

Возвращает результат vshrq_n_s32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1613–1613

```
1613 Возвращает vshrq_n_s32(a,N)
```

<a id="sym-1794124"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1614 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::parithmetic_shift_right(Packet2ui a)
```

Возвращает результат vshr_n_u32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1614–1614

```
1614 Возвращает vshr_n_u32(a,N)
```

<a id="sym-1794125"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1615 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::parithmetic_shift_right(Packet4ui a)
```

Возвращает результат vshrq_n_u32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1615–1615

```
1615 Возвращает vshrq_n_u32(a,N)
```

<a id="sym-1794126"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1616 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::parithmetic_shift_right(Packet2l a)
```

Возвращает результат vshrq_n_s64 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1616–1616

```
1616 Возвращает vshrq_n_s64(a,N)
```

<a id="sym-1794127"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1617 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::parithmetic_shift_right(Packet2ul a)
```

Возвращает результат vshrq_n_u64 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1617–1617

```
1617 Возвращает vshrq_n_u64(a,N)
```

<a id="sym-1794128"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1619 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::plogical_shift_right(Packet4c & a)
```

AST · строки 1619–1620

```
1620 Возвращает vget_lane_s32(vreinterpret_s32_u8(vshr_n_u8(vreinterpret_u8_s32(vdup_n_s32(a)), N)), 0)
```

<a id="sym-1794129"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1621 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::plogical_shift_right(Packet8c a)
```

AST · строки 1621–1622

```
1622 Возвращает vreinterpret_s8_u8(vshr_n_u8(vreinterpret_u8_s8(a),N))
```

<a id="sym-1794130"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1623 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::plogical_shift_right(Packet16c a)
```

AST · строки 1623–1624

```
1624 Возвращает vreinterpretq_s8_u8(vshrq_n_u8(vreinterpretq_u8_s8(a),N))
```

<a id="sym-1794131"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1625 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::plogical_shift_right(Packet4uc & a)
```

AST · строки 1625–1626

```
1626 Возвращает vget_lane_u32(vreinterpret_u32_s8(vshr_n_s8(vreinterpret_s8_u32(vdup_n_u32(a)), N)), 0)
```

<a id="sym-1794132"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1627 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::plogical_shift_right(Packet8uc a)
```

Возвращает результат vshr_n_u8 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1627–1627

```
1627 Возвращает vshr_n_u8(a,N)
```

<a id="sym-1794133"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1628 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::plogical_shift_right(Packet16uc a)
```

Возвращает результат vshrq_n_u8 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1628–1628

```
1628 Возвращает vshrq_n_u8(a,N)
```

<a id="sym-1794134"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1629 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::plogical_shift_right(Packet4s a)
```

AST · строки 1629–1630

```
1630 Возвращает vreinterpret_s16_u16(vshr_n_u16(vreinterpret_u16_s16(a),N))
```

<a id="sym-1794135"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1631 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::plogical_shift_right(Packet8s a)
```

AST · строки 1631–1632

```
1632 Возвращает vreinterpretq_s16_u16(vshrq_n_u16(vreinterpretq_u16_s16(a),N))
```

<a id="sym-1794136"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1633 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::plogical_shift_right(Packet4us a)
```

Возвращает результат vshr_n_u16 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1633–1633

```
1633 Возвращает vshr_n_u16(a,N)
```

<a id="sym-1794137"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1634 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::plogical_shift_right(Packet8us a)
```

Возвращает результат vshrq_n_u16 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1634–1634

```
1634 Возвращает vshrq_n_u16(a,N)
```

<a id="sym-1794138"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1635 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::plogical_shift_right(Packet2i a)
```

AST · строки 1635–1636

```
1636 Возвращает vreinterpret_s32_u32(vshr_n_u32(vreinterpret_u32_s32(a),N))
```

<a id="sym-1794139"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1637 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::plogical_shift_right(Packet4i a)
```

AST · строки 1637–1638

```
1638 Возвращает vreinterpretq_s32_u32(vshrq_n_u32(vreinterpretq_u32_s32(a),N))
```

<a id="sym-1794140"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1639 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::plogical_shift_right(Packet2ui a)
```

Возвращает результат vshr_n_u32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1639–1639

```
1639 Возвращает vshr_n_u32(a,N)
```

<a id="sym-1794141"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1640 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::plogical_shift_right(Packet4ui a)
```

Возвращает результат vshrq_n_u32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1640–1640

```
1640 Возвращает vshrq_n_u32(a,N)
```

<a id="sym-1794142"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1641 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::plogical_shift_right(Packet2l a)
```

AST · строки 1641–1642

```
1642 Возвращает vreinterpretq_s64_u64(vshrq_n_u64(vreinterpretq_u64_s64(a),N))
```

<a id="sym-1794143"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1643 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::plogical_shift_right(Packet2ul a)
```

Возвращает результат vshrq_n_u64 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1643–1643

```
1643 Возвращает vshrq_n_u64(a,N)
```

<a id="sym-1794144"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1645 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::plogical_shift_left(Packet4c & a)
```

AST · строки 1645–1646

```
1646 Возвращает vget_lane_s32(vreinterpret_s32_s8(vshl_n_s8(vreinterpret_s8_s32(vdup_n_s32(a)), N)), 0)
```

<a id="sym-1794145"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1647 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::plogical_shift_left(Packet8c a)
```

Возвращает результат vshl_n_s8 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1647–1647

```
1647 Возвращает vshl_n_s8(a,N)
```

<a id="sym-1794146"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1648 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::plogical_shift_left(Packet16c a)
```

Возвращает результат vshlq_n_s8 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1648–1648

```
1648 Возвращает vshlq_n_s8(a,N)
```

<a id="sym-1794147"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1649 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::plogical_shift_left(Packet4uc & a)
```

AST · строки 1649–1650

```
1650 Возвращает vget_lane_u32(vreinterpret_u32_u8(vshl_n_u8(vreinterpret_u8_u32(vdup_n_u32(a)), N)), 0)
```

<a id="sym-1794148"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1651 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::plogical_shift_left(Packet8uc a)
```

Возвращает результат vshl_n_u8 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1651–1651

```
1651 Возвращает vshl_n_u8(a,N)
```

<a id="sym-1794149"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1652 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::plogical_shift_left(Packet16uc a)
```

Возвращает результат vshlq_n_u8 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1652–1652

```
1652 Возвращает vshlq_n_u8(a,N)
```

<a id="sym-1794150"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1653 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::plogical_shift_left(Packet4s a)
```

Возвращает результат vshl_n_s16 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1653–1653

```
1653 Возвращает vshl_n_s16(a,N)
```

<a id="sym-1794151"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1654 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::plogical_shift_left(Packet8s a)
```

Возвращает результат vshlq_n_s16 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1654–1654

```
1654 Возвращает vshlq_n_s16(a,N)
```

<a id="sym-1794152"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1655 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::plogical_shift_left(Packet4us a)
```

Возвращает результат vshl_n_u16 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1655–1655

```
1655 Возвращает vshl_n_u16(a,N)
```

<a id="sym-1794153"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1656 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::plogical_shift_left(Packet8us a)
```

Возвращает результат vshlq_n_u16 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1656–1656

```
1656 Возвращает vshlq_n_u16(a,N)
```

<a id="sym-1794154"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1657 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::plogical_shift_left(Packet2i a)
```

Возвращает результат vshl_n_s32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1657–1657

```
1657 Возвращает vshl_n_s32(a,N)
```

<a id="sym-1794155"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1658 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::plogical_shift_left(Packet4i a)
```

Возвращает результат vshlq_n_s32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1658–1658

```
1658 Возвращает vshlq_n_s32(a,N)
```

<a id="sym-1794156"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1659 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::plogical_shift_left(Packet2ui a)
```

Возвращает результат vshl_n_u32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1659–1659

```
1659 Возвращает vshl_n_u32(a,N)
```

<a id="sym-1794157"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1660 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::plogical_shift_left(Packet4ui a)
```

Возвращает результат vshlq_n_u32 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1660–1660

```
1660 Возвращает vshlq_n_u32(a,N)
```

<a id="sym-1794158"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1661 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::plogical_shift_left(Packet2l a)
```

Возвращает результат vshlq_n_s64 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1661–1661

```
1661 Возвращает vshlq_n_s64(a,N)
```

<a id="sym-1794159"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1662 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::plogical_shift_left(Packet2ul a)
```

Возвращает результат vshlq_n_u64 с аргументами a,N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1662–1662

```
1662 Возвращает vshlq_n_u64(a,N)
```

<a id="sym-1794160"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1664 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pload(const float * from)
```

Границы Ctags с фрагментами · строки 1664–1665

```
1665 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1_f32(from);
```

<a id="sym-1794161"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1666 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pload(const float * from)
```

Границы Ctags с фрагментами · строки 1666–1667

```
1667 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1q_f32(from);
```

<a id="sym-1794162"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1668 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pload(const int8_t * from)
```

Границы Ctags · строки 1668–1673

```
1670 Объявляет — Packet4c res;
1671 Вызывает memcpy(&res, from, sizeof(Packet4c))
1672 Возвращает res
```

<a id="sym-1794163"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1674 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pload(const int8_t * from)
```

Границы Ctags с фрагментами · строки 1674–1675

```
1675 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1_s8(from);
```

<a id="sym-1794164"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1676 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pload(const int8_t * from)
```

Границы Ctags с фрагментами · строки 1676–1677

```
1677 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1q_s8(from);
```

<a id="sym-1794165"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1678 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pload(const uint8_t * from)
```

Границы Ctags · строки 1678–1683

```
1680 Объявляет — Packet4uc res;
1681 Вызывает memcpy(&res, from, sizeof(Packet4uc))
1682 Возвращает res
```

<a id="sym-1794166"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1684 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pload(const uint8_t * from)
```

Границы Ctags с фрагментами · строки 1684–1685

```
1685 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1_u8(from);
```

<a id="sym-1794167"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1686 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pload(const uint8_t * from)
```

Границы Ctags с фрагментами · строки 1686–1687

```
1687 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1q_u8(from);
```

<a id="sym-1794168"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1688 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pload(const int16_t * from)
```

Границы Ctags с фрагментами · строки 1688–1689

```
1689 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1_s16(from);
```

<a id="sym-1794169"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1690 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pload(const int16_t * from)
```

Границы Ctags с фрагментами · строки 1690–1691

```
1691 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1q_s16(from);
```

<a id="sym-1794170"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1692 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pload(const uint16_t * from)
```

Границы Ctags с фрагментами · строки 1692–1693

```
1693 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1_u16(from);
```

<a id="sym-1794171"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1694 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pload(const uint16_t * from)
```

Границы Ctags с фрагментами · строки 1694–1695

```
1695 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1q_u16(from);
```

<a id="sym-1794172"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1696 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pload(const int32_t * from)
```

Границы Ctags с фрагментами · строки 1696–1697

```
1697 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1_s32(from);
```

<a id="sym-1794173"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1698 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pload(const int32_t * from)
```

Границы Ctags с фрагментами · строки 1698–1699

```
1699 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1q_s32(from);
```

<a id="sym-1794174"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1700 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pload(const uint32_t * from)
```

Границы Ctags с фрагментами · строки 1700–1701

```
1701 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1_u32(from);
```

<a id="sym-1794175"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1702 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pload(const uint32_t * from)
```

Границы Ctags с фрагментами · строки 1702–1703

```
1703 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1q_u32(from);
```

<a id="sym-1794176"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1704 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pload(const int64_t * from)
```

Границы Ctags с фрагментами · строки 1704–1705

```
1705 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1q_s64(from);
```

<a id="sym-1794177"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1706 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pload(const uint64_t * from)
```

Границы Ctags с фрагментами · строки 1706–1707

```
1707 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1q_u64(from);
```

<a id="sym-1794178"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1709 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::ploadu(const float * from)
```

Границы Ctags с фрагментами · строки 1709–1710

```
1710 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1_f32(from);
```

<a id="sym-1794179"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1711 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::ploadu(const float * from)
```

Границы Ctags с фрагментами · строки 1711–1712

```
1712 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1q_f32(from);
```

<a id="sym-1794180"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1713 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::ploadu(const int8_t * from)
```

Границы Ctags · строки 1713–1718

```
1715 Объявляет — Packet4c res;
1716 Вызывает memcpy(&res, from, sizeof(Packet4c))
1717 Возвращает res
```

<a id="sym-1794181"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1719 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::ploadu(const int8_t * from)
```

Границы Ctags с фрагментами · строки 1719–1720

```
1720 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1_s8(from);
```

<a id="sym-1794182"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1721 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::ploadu(const int8_t * from)
```

Границы Ctags с фрагментами · строки 1721–1722

```
1722 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1q_s8(from);
```

<a id="sym-1794183"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1723 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::ploadu(const uint8_t * from)
```

Границы Ctags · строки 1723–1728

```
1725 Объявляет — Packet4uc res;
1726 Вызывает memcpy(&res, from, sizeof(Packet4uc))
1727 Возвращает res
```

<a id="sym-1794184"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1729 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::ploadu(const uint8_t * from)
```

Границы Ctags с фрагментами · строки 1729–1730

```
1730 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1_u8(from);
```

<a id="sym-1794185"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1731 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::ploadu(const uint8_t * from)
```

Границы Ctags с фрагментами · строки 1731–1732

```
1732 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1q_u8(from);
```

<a id="sym-1794186"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1733 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::ploadu(const int16_t * from)
```

Границы Ctags с фрагментами · строки 1733–1734

```
1734 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1_s16(from);
```

<a id="sym-1794187"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1735 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::ploadu(const int16_t * from)
```

Границы Ctags с фрагментами · строки 1735–1736

```
1736 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1q_s16(from);
```

<a id="sym-1794188"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1737 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::ploadu(const uint16_t * from)
```

Границы Ctags с фрагментами · строки 1737–1738

```
1738 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1_u16(from);
```

<a id="sym-1794189"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1739 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::ploadu(const uint16_t * from)
```

Границы Ctags с фрагментами · строки 1739–1740

```
1740 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1q_u16(from);
```

<a id="sym-1794190"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1741 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::ploadu(const int32_t * from)
```

Границы Ctags с фрагментами · строки 1741–1742

```
1742 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1_s32(from);
```

<a id="sym-1794191"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1743 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::ploadu(const int32_t * from)
```

Границы Ctags с фрагментами · строки 1743–1744

```
1744 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1q_s32(from);
```

<a id="sym-1794192"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1745 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::ploadu(const uint32_t * from)
```

Границы Ctags с фрагментами · строки 1745–1746

```
1746 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1_u32(from);
```

<a id="sym-1794193"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1747 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::ploadu(const uint32_t * from)
```

Границы Ctags с фрагментами · строки 1747–1748

```
1748 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1q_u32(from);
```

<a id="sym-1794194"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1749 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::ploadu(const int64_t * from)
```

Границы Ctags с фрагментами · строки 1749–1750

```
1750 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1q_s64(from);
```

<a id="sym-1794195"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1751 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::ploadu(const uint64_t * from)
```

Границы Ctags с фрагментами · строки 1751–1752

```
1752 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1q_u64(from);
```

<a id="sym-1794196"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1754 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::ploaddup(const float * from)
```

Возвращает результат vld1_dup_f32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1754–1755

```
1755 Возвращает vld1_dup_f32(from)
```

<a id="sym-1794197"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1756 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::ploaddup(const float * from)
```

AST · строки 1756–1757

```
1757 Возвращает vcombine_f32(vld1_dup_f32(from), vld1_dup_f32(from+1))
```

<a id="sym-1794198"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1758 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::ploaddup(const int8_t * from)
```

AST · строки 1758–1762

```
1760 Объявляет — const int8x8_t a = vreinterpret_s8_s32(vdup_n_s32(pload<Packet4c>(from)));
1761 Возвращает vget_lane_s32(vreinterpret_s32_s8(vzip_s8(a,a).val[0]), 0)
```

<a id="sym-1794199"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1763 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::ploaddup(const int8_t * from)
```

AST · строки 1763–1767

```
1765 Объявляет — const int8x8_t a = vld1_s8(from);
1766 Возвращает vzip_s8(a,a).val[0]
```

<a id="sym-1794200"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1768 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::ploaddup(const int8_t * from)
```

Границы Ctags · строки 1768–1773

```
1770 Объявляет — const int8x8_t a = vld1_s8(from);
1771 Объявляет — const int8x8x2_t b = vzip_s8(a,a);
1772 Возвращает vcombine_s8(b.val[0], b.val[1])
```

<a id="sym-1794201"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1774 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::ploaddup(const uint8_t * from)
```

Границы Ctags · строки 1774–1778

```
1776 Объявляет — const uint8x8_t a = vreinterpret_u8_u32(vdup_n_u32(pload<Packet4uc>(from)));
1777 Возвращает vget_lane_u32(vreinterpret_u32_u8(vzip_u8(a,a).val[0]), 0)
```

<a id="sym-1794202"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1779 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::ploaddup(const uint8_t * from)
```

Границы Ctags · строки 1779–1783

```
1781 Объявляет — const uint8x8_t a = vld1_u8(from);
1782 Возвращает vzip_u8(a,a).val[0]
```

<a id="sym-1794203"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1784 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::ploaddup(const uint8_t * from)
```

Границы Ctags · строки 1784–1789

```
1786 Объявляет — const uint8x8_t a = vld1_u8(from);
1787 Объявляет — const uint8x8x2_t b = vzip_u8(a,a);
1788 Возвращает vcombine_u8(b.val[0], b.val[1])
```

<a id="sym-1794204"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1790 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::ploaddup(const int16_t * from)
```

AST · строки 1790–1794

```
1792 Возвращает vreinterpret_s16_u32(vzip_u32(vreinterpret_u32_s16(vld1_dup_s16(from)), vreinterpret_u32_s16(vld1_dup_s16(from+1))).val[0])
```

<a id="sym-1794205"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1795 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::ploaddup(const int16_t * from)
```

AST · строки 1795–1800

```
1797 Объявляет — const int16x4_t a = vld1_s16(from);
1798 Объявляет — const int16x4x2_t b = vzip_s16(a,a);
1799 Возвращает vcombine_s16(b.val[0], b.val[1])
```

<a id="sym-1794206"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1801 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::ploaddup(const uint16_t * from)
```

Границы Ctags · строки 1801–1805

```
1803 Возвращает vreinterpret_u16_u32(vzip_u32(vreinterpret_u32_u16(vld1_dup_u16(from)), vreinterpret_u32_u16(vld1_dup_u16(from+1))).val[0])
```

<a id="sym-1794207"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1806 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::ploaddup(const uint16_t * from)
```

Границы Ctags · строки 1806–1811

```
1808 Объявляет — const uint16x4_t a = vld1_u16(from);
1809 Объявляет — const uint16x4x2_t b = vzip_u16(a,a);
1810 Возвращает vcombine_u16(b.val[0], b.val[1])
```

<a id="sym-1794208"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1812 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::ploaddup(const int32_t * from)
```

Возвращает результат vld1_dup_s32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1812–1813

```
1813 Возвращает vld1_dup_s32(from)
```

<a id="sym-1794209"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1814 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::ploaddup(const int32_t * from)
```

AST · строки 1814–1815

```
1815 Возвращает vcombine_s32(vld1_dup_s32(from), vld1_dup_s32(from+1))
```

<a id="sym-1794210"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1816 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::ploaddup(const uint32_t * from)
```

Возвращает результат vld1_dup_u32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1816–1817

```
1817 Возвращает vld1_dup_u32(from)
```

<a id="sym-1794211"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1818 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::ploaddup(const uint32_t * from)
```

Границы Ctags · строки 1818–1819

```
1819 Возвращает vcombine_u32(vld1_dup_u32(from), vld1_dup_u32(from+1))
```

<a id="sym-1794212"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1820 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::ploaddup(const int64_t * from)
```

Возвращает результат vld1q_dup_s64 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1820–1821

```
1821 Возвращает vld1q_dup_s64(from)
```

<a id="sym-1794213"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1822 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::ploaddup(const uint64_t * from)
```

Возвращает результат vld1q_dup_u64 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1822–1823

```
1823 Возвращает vld1q_dup_u64(from)
```

<a id="sym-1794214"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1825 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::ploadquad(const float * from)
```

Возвращает результат vld1q_dup_f32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1825–1825

```
1825 Возвращает vld1q_dup_f32(from)
```

<a id="sym-1794215"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1826 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::ploadquad(const int8_t * from)
```

AST · строки 1826–1827

```
1827 Возвращает vget_lane_s32(vreinterpret_s32_s8(vld1_dup_s8(from)), 0)
```

<a id="sym-1794216"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1828 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::ploadquad(const int8_t * from)
```

AST · строки 1828–1833

```
1830 Возвращает vreinterpret_s8_u32(vzip_u32( vreinterpret_u32_s8(vld1_dup_s8(from)), vreinterpret_u32_s8(vld1_dup_s8(from+1))).val[0])
```

<a id="sym-1794217"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1834 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::ploadquad(const int8_t * from)
```

AST · строки 1834–1843

```
1836 Объявляет — const int8x8_t a = vreinterpret_s8_u32(vzip_u32( vreinterpret_u32_s8(vld1_dup_s8(from)), vreinterpret_u32_s8(vld1_dup_s8(from+1))).val[0]);
1839 Объявляет — const int8x8_t b = vreinterpret_s8_u32(vzip_u32( vreinterpret_u32_s8(vld1_dup_s8(from+2)), vreinterpret_u32_s8(vld1_dup_s8(from+3))).val[0]);
1842 Возвращает vcombine_s8(a,b)
```

<a id="sym-1794218"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1844 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::ploadquad(const uint8_t * from)
```

AST · строки 1844–1845

```
1845 Возвращает vget_lane_u32(vreinterpret_u32_u8(vld1_dup_u8(from)), 0)
```

<a id="sym-1794219"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1846 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::ploadquad(const uint8_t * from)
```

AST · строки 1846–1851

```
1848 Возвращает vreinterpret_u8_u32(vzip_u32( vreinterpret_u32_u8(vld1_dup_u8(from)), vreinterpret_u32_u8(vld1_dup_u8(from+1))).val[0])
```

<a id="sym-1794220"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1852 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::ploadquad(const uint8_t * from)
```

Границы Ctags · строки 1852–1861

```
1854 Объявляет — const uint8x8_t a = vreinterpret_u8_u32(vzip_u32( vreinterpret_u32_u8(vld1_dup_u8(from)), vreinterpret_u32_u8(vld1_dup_u8(from+1))).val[0]);
1857 Объявляет — const uint8x8_t b = vreinterpret_u8_u32(vzip_u32( vreinterpret_u32_u8(vld1_dup_u8(from+2)), vreinterpret_u32_u8(vld1_dup_u8(from+3))).val[0]);
1860 Возвращает vcombine_u8(a,b)
```

<a id="sym-1794221"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1862 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::ploadquad(const int16_t * from)
```

AST · строки 1862–1863

```
1863 Возвращает vcombine_s16(vld1_dup_s16(from), vld1_dup_s16(from+1))
```

<a id="sym-1794222"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1864 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::ploadquad(const uint16_t * from)
```

AST · строки 1864–1865

```
1865 Возвращает vcombine_u16(vld1_dup_u16(from), vld1_dup_u16(from+1))
```

<a id="sym-1794223"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1866 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::ploadquad(const int32_t * from)
```

Возвращает результат vld1q_dup_s32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1866–1866

```
1866 Возвращает vld1q_dup_s32(from)
```

<a id="sym-1794224"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1867 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::ploadquad(const uint32_t * from)
```

Возвращает результат vld1q_dup_u32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1867–1867

```
1867 Возвращает vld1q_dup_u32(from)
```

<a id="sym-1794225"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1869 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(float * to,const Packet2f & from)
```

AST · строки 1869–1870

```
1870 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1_f32(to,from);
```

<a id="sym-1794226"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1871 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(float * to,const Packet4f & from)
```

AST · строки 1871–1872

```
1872 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1q_f32(to,from);
```

<a id="sym-1794227"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1873 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int8_t * to,const Packet4c & from)
```

AST · строки 1873–1874

```
1874 Вызывает memcpy(to, &from, sizeof(from))
```

<a id="sym-1794228"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1875 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int8_t * to,const Packet8c & from)
```

AST · строки 1875–1876

```
1876 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1_s8(to,from);
```

<a id="sym-1794229"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1877 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int8_t * to,const Packet16c & from)
```

AST · строки 1877–1878

```
1878 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1q_s8(to,from);
```

<a id="sym-1794230"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1879 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(uint8_t * to,const Packet4uc & from)
```

AST · строки 1879–1880

```
1880 Вызывает memcpy(to, &from, sizeof(from))
```

<a id="sym-1794231"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1881 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(uint8_t * to,const Packet8uc & from)
```

AST · строки 1881–1882

```
1882 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1_u8(to,from);
```

<a id="sym-1794232"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1883 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(uint8_t * to,const Packet16uc & from)
```

AST · строки 1883–1884

```
1884 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1q_u8(to,from);
```

<a id="sym-1794233"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1885 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int16_t * to,const Packet4s & from)
```

AST · строки 1885–1886

```
1886 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1_s16(to,from);
```

<a id="sym-1794234"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1887 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int16_t * to,const Packet8s & from)
```

AST · строки 1887–1888

```
1888 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1q_s16(to,from);
```

<a id="sym-1794235"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1889 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(uint16_t * to,const Packet4us & from)
```

AST · строки 1889–1890

```
1890 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1_u16(to,from);
```

<a id="sym-1794236"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1891 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(uint16_t * to,const Packet8us & from)
```

AST · строки 1891–1892

```
1892 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1q_u16(to,from);
```

<a id="sym-1794237"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1893 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int32_t * to,const Packet2i & from)
```

AST · строки 1893–1894

```
1894 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1_s32(to,from);
```

<a id="sym-1794238"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1895 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int32_t * to,const Packet4i & from)
```

AST · строки 1895–1896

```
1896 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1q_s32(to,from);
```

<a id="sym-1794239"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1897 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(uint32_t * to,const Packet2ui & from)
```

AST · строки 1897–1898

```
1898 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1_u32(to,from);
```

<a id="sym-1794240"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1899 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(uint32_t * to,const Packet4ui & from)
```

AST · строки 1899–1900

```
1900 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1q_u32(to,from);
```

<a id="sym-1794241"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1901 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int64_t * to,const Packet2l & from)
```

AST · строки 1901–1902

```
1902 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1q_s64(to,from);
```

<a id="sym-1794242"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1903 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(uint64_t * to,const Packet2ul & from)
```

AST · строки 1903–1904

```
1904 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1q_u64(to,from);
```

<a id="sym-1794243"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1906 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(float * to,const Packet2f & from)
```

AST · строки 1906–1907

```
1907 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1_f32(to,from);
```

<a id="sym-1794244"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1908 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(float * to,const Packet4f & from)
```

AST · строки 1908–1909

```
1909 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1q_f32(to,from);
```

<a id="sym-1794245"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1910 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int8_t * to,const Packet4c & from)
```

AST · строки 1910–1911

```
1911 Вызывает memcpy(to, &from, sizeof(from))
```

<a id="sym-1794246"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1912 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int8_t * to,const Packet8c & from)
```

AST · строки 1912–1913

```
1913 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1_s8(to,from);
```

<a id="sym-1794247"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1914 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int8_t * to,const Packet16c & from)
```

AST · строки 1914–1915

```
1915 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1q_s8(to,from);
```

<a id="sym-1794248"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1916 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(uint8_t * to,const Packet4uc & from)
```

AST · строки 1916–1917

```
1917 Вызывает memcpy(to, &from, sizeof(from))
```

<a id="sym-1794249"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1918 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(uint8_t * to,const Packet8uc & from)
```

AST · строки 1918–1919

```
1919 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1_u8(to,from);
```

<a id="sym-1794250"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1920 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(uint8_t * to,const Packet16uc & from)
```

AST · строки 1920–1921

```
1921 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1q_u8(to,from);
```

<a id="sym-1794251"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1922 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int16_t * to,const Packet4s & from)
```

AST · строки 1922–1923

```
1923 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1_s16(to,from);
```

<a id="sym-1794252"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1924 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int16_t * to,const Packet8s & from)
```

AST · строки 1924–1925

```
1925 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1q_s16(to,from);
```

<a id="sym-1794253"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1926 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(uint16_t * to,const Packet4us & from)
```

AST · строки 1926–1927

```
1927 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1_u16(to,from);
```

<a id="sym-1794254"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1928 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(uint16_t * to,const Packet8us & from)
```

AST · строки 1928–1929

```
1929 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1q_u16(to,from);
```

<a id="sym-1794255"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1930 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int32_t * to,const Packet2i & from)
```

AST · строки 1930–1931

```
1931 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1_s32(to,from);
```

<a id="sym-1794256"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1932 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int32_t * to,const Packet4i & from)
```

AST · строки 1932–1933

```
1933 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1q_s32(to,from);
```

<a id="sym-1794257"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1934 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(uint32_t * to,const Packet2ui & from)
```

AST · строки 1934–1935

```
1935 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1_u32(to,from);
```

<a id="sym-1794258"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1936 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(uint32_t * to,const Packet4ui & from)
```

AST · строки 1936–1937

```
1937 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1q_u32(to,from);
```

<a id="sym-1794259"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1938 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int64_t * to,const Packet2l & from)
```

AST · строки 1938–1939

```
1939 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1q_s64(to,from);
```

<a id="sym-1794260"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1940 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(uint64_t * to,const Packet2ul & from)
```

AST · строки 1940–1941

```
1941 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1q_u64(to,from);
```

<a id="sym-1794261"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1943 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2f Eigen::internal::pgather(const float * from,Index stride)
```

Границы Ctags · строки 1943–1948

```
1945 Объявляет — Packet2f res = vld1_dup_f32(from);
1946 Записывает в res значение vld1_lane_f32(from + 1*stride, res, 1)
1947 Возвращает res
```

<a id="sym-1794262"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1949 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4f Eigen::internal::pgather(const float * from,Index stride)
```

Границы Ctags · строки 1949–1956

```
1951 Объявляет — Packet4f res = vld1q_dup_f32(from);
1952 Записывает в res значение vld1q_lane_f32(from + 1*stride, res, 1)
1953 Записывает в res значение vld1q_lane_f32(from + 2*stride, res, 2)
1954 Записывает в res значение vld1q_lane_f32(from + 3*stride, res, 3)
1955 Возвращает res
```

<a id="sym-1794263"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1957 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4c Eigen::internal::pgather(const int8_t * from,Index stride)
```

Границы Ctags · строки 1957–1963

```
1959 Объявляет — Packet4c res;
1960 Цикл — for (int i = 0; i != 4; i++)
1961   Записывает в reinterpret_cast<int8_t*>(&res)[i] значение *(from + i * stride)
1962 Возвращает res
```

<a id="sym-1794264"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1964 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8c Eigen::internal::pgather(const int8_t * from,Index stride)
```

Границы Ctags · строки 1964–1975

```
1966 Объявляет — Packet8c res = vld1_dup_s8(from);
1967 Записывает в res значение vld1_lane_s8(from + 1*stride, res, 1)
1968 Записывает в res значение vld1_lane_s8(from + 2*stride, res, 2)
1969 Записывает в res значение vld1_lane_s8(from + 3*stride, res, 3)
1970 Записывает в res значение vld1_lane_s8(from + 4*stride, res, 4)
1971 Записывает в res значение vld1_lane_s8(from + 5*stride, res, 5)
1972 Записывает в res значение vld1_lane_s8(from + 6*stride, res, 6)
1973 Записывает в res значение vld1_lane_s8(from + 7*stride, res, 7)
1974 Возвращает res
```

<a id="sym-1794265"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1976 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet16c Eigen::internal::pgather(const int8_t * from,Index stride)
```

Границы Ctags · строки 1976–1995

```
1978 Объявляет — Packet16c res = vld1q_dup_s8(from);
1979 Записывает в res значение vld1q_lane_s8(from + 1*stride, res, 1)
1980 Записывает в res значение vld1q_lane_s8(from + 2*stride, res, 2)
1981 Записывает в res значение vld1q_lane_s8(from + 3*stride, res, 3)
1982 Записывает в res значение vld1q_lane_s8(from + 4*stride, res, 4)
1983 Записывает в res значение vld1q_lane_s8(from + 5*stride, res, 5)
1984 Записывает в res значение vld1q_lane_s8(from + 6*stride, res, 6)
1985 Записывает в res значение vld1q_lane_s8(from + 7*stride, res, 7)
1986 Записывает в res значение vld1q_lane_s8(from + 8*stride, res, 8)
1987 Записывает в res значение vld1q_lane_s8(from + 9*stride, res, 9)
1988 Записывает в res значение vld1q_lane_s8(from + 10*stride, res, 10)
1989 Записывает в res значение vld1q_lane_s8(from + 11*stride, res, 11)
1990 Записывает в res значение vld1q_lane_s8(from + 12*stride, res, 12)
1991 Записывает в res значение vld1q_lane_s8(from + 13*stride, res, 13)
1992 Записывает в res значение vld1q_lane_s8(from + 14*stride, res, 14)
1993 Записывает в res значение vld1q_lane_s8(from + 15*stride, res, 15)
1994 Возвращает res
```

<a id="sym-1794266"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1996 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pgather(const uint8_t * from,Index stride)
```

Границы Ctags · строки 1996–2002

```
1998 Объявляет — Packet4uc res;
1999 Цикл — for (int i = 0; i != 4; i++)
2000   Записывает в reinterpret_cast<uint8_t*>(&res)[i] значение *(from + i * stride)
2001 Возвращает res
```

<a id="sym-1794267"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2003 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pgather(const uint8_t * from,Index stride)
```

Границы Ctags · строки 2003–2014

```
2005 Объявляет — Packet8uc res = vld1_dup_u8(from);
2006 Записывает в res значение vld1_lane_u8(from + 1*stride, res, 1)
2007 Записывает в res значение vld1_lane_u8(from + 2*stride, res, 2)
2008 Записывает в res значение vld1_lane_u8(from + 3*stride, res, 3)
2009 Записывает в res значение vld1_lane_u8(from + 4*stride, res, 4)
2010 Записывает в res значение vld1_lane_u8(from + 5*stride, res, 5)
2011 Записывает в res значение vld1_lane_u8(from + 6*stride, res, 6)
2012 Записывает в res значение vld1_lane_u8(from + 7*stride, res, 7)
2013 Возвращает res
```

<a id="sym-1794268"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2015 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pgather(const uint8_t * from,Index stride)
```

Границы Ctags · строки 2015–2034

```
2017 Объявляет — Packet16uc res = vld1q_dup_u8(from);
2018 Записывает в res значение vld1q_lane_u8(from + 1*stride, res, 1)
2019 Записывает в res значение vld1q_lane_u8(from + 2*stride, res, 2)
2020 Записывает в res значение vld1q_lane_u8(from + 3*stride, res, 3)
2021 Записывает в res значение vld1q_lane_u8(from + 4*stride, res, 4)
2022 Записывает в res значение vld1q_lane_u8(from + 5*stride, res, 5)
2023 Записывает в res значение vld1q_lane_u8(from + 6*stride, res, 6)
2024 Записывает в res значение vld1q_lane_u8(from + 7*stride, res, 7)
2025 Записывает в res значение vld1q_lane_u8(from + 8*stride, res, 8)
2026 Записывает в res значение vld1q_lane_u8(from + 9*stride, res, 9)
2027 Записывает в res значение vld1q_lane_u8(from + 10*stride, res, 10)
2028 Записывает в res значение vld1q_lane_u8(from + 11*stride, res, 11)
2029 Записывает в res значение vld1q_lane_u8(from + 12*stride, res, 12)
2030 Записывает в res значение vld1q_lane_u8(from + 13*stride, res, 13)
2031 Записывает в res значение vld1q_lane_u8(from + 14*stride, res, 14)
2032 Записывает в res значение vld1q_lane_u8(from + 15*stride, res, 15)
2033 Возвращает res
```

<a id="sym-1794269"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2035 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4s Eigen::internal::pgather(const int16_t * from,Index stride)
```

Границы Ctags · строки 2035–2042

```
2037 Объявляет — Packet4s res = vld1_dup_s16(from);
2038 Записывает в res значение vld1_lane_s16(from + 1*stride, res, 1)
2039 Записывает в res значение vld1_lane_s16(from + 2*stride, res, 2)
2040 Записывает в res значение vld1_lane_s16(from + 3*stride, res, 3)
2041 Возвращает res
```

<a id="sym-1794270"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2043 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8s Eigen::internal::pgather(const int16_t * from,Index stride)
```

Границы Ctags · строки 2043–2054

```
2045 Объявляет — Packet8s res = vld1q_dup_s16(from);
2046 Записывает в res значение vld1q_lane_s16(from + 1*stride, res, 1)
2047 Записывает в res значение vld1q_lane_s16(from + 2*stride, res, 2)
2048 Записывает в res значение vld1q_lane_s16(from + 3*stride, res, 3)
2049 Записывает в res значение vld1q_lane_s16(from + 4*stride, res, 4)
2050 Записывает в res значение vld1q_lane_s16(from + 5*stride, res, 5)
2051 Записывает в res значение vld1q_lane_s16(from + 6*stride, res, 6)
2052 Записывает в res значение vld1q_lane_s16(from + 7*stride, res, 7)
2053 Возвращает res
```

<a id="sym-1794271"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2055 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4us Eigen::internal::pgather(const uint16_t * from,Index stride)
```

Границы Ctags · строки 2055–2062

```
2057 Объявляет — Packet4us res = vld1_dup_u16(from);
2058 Записывает в res значение vld1_lane_u16(from + 1*stride, res, 1)
2059 Записывает в res значение vld1_lane_u16(from + 2*stride, res, 2)
2060 Записывает в res значение vld1_lane_u16(from + 3*stride, res, 3)
2061 Возвращает res
```

<a id="sym-1794272"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2063 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8us Eigen::internal::pgather(const uint16_t * from,Index stride)
```

Границы Ctags · строки 2063–2074

```
2065 Объявляет — Packet8us res = vld1q_dup_u16(from);
2066 Записывает в res значение vld1q_lane_u16(from + 1*stride, res, 1)
2067 Записывает в res значение vld1q_lane_u16(from + 2*stride, res, 2)
2068 Записывает в res значение vld1q_lane_u16(from + 3*stride, res, 3)
2069 Записывает в res значение vld1q_lane_u16(from + 4*stride, res, 4)
2070 Записывает в res значение vld1q_lane_u16(from + 5*stride, res, 5)
2071 Записывает в res значение vld1q_lane_u16(from + 6*stride, res, 6)
2072 Записывает в res значение vld1q_lane_u16(from + 7*stride, res, 7)
2073 Возвращает res
```

<a id="sym-1794273"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2075 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2i Eigen::internal::pgather(const int32_t * from,Index stride)
```

Границы Ctags · строки 2075–2080

```
2077 Объявляет — Packet2i res = vld1_dup_s32(from);
2078 Записывает в res значение vld1_lane_s32(from + 1*stride, res, 1)
2079 Возвращает res
```

<a id="sym-1794274"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2081 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4i Eigen::internal::pgather(const int32_t * from,Index stride)
```

Границы Ctags · строки 2081–2088

```
2083 Объявляет — Packet4i res = vld1q_dup_s32(from);
2084 Записывает в res значение vld1q_lane_s32(from + 1*stride, res, 1)
2085 Записывает в res значение vld1q_lane_s32(from + 2*stride, res, 2)
2086 Записывает в res значение vld1q_lane_s32(from + 3*stride, res, 3)
2087 Возвращает res
```

<a id="sym-1794275"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2089 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pgather(const uint32_t * from,Index stride)
```

Границы Ctags · строки 2089–2094

```
2091 Объявляет — Packet2ui res = vld1_dup_u32(from);
2092 Записывает в res значение vld1_lane_u32(from + 1*stride, res, 1)
2093 Возвращает res
```

<a id="sym-1794276"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2095 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pgather(const uint32_t * from,Index stride)
```

Границы Ctags · строки 2095–2102

```
2097 Объявляет — Packet4ui res = vld1q_dup_u32(from);
2098 Записывает в res значение vld1q_lane_u32(from + 1*stride, res, 1)
2099 Записывает в res значение vld1q_lane_u32(from + 2*stride, res, 2)
2100 Записывает в res значение vld1q_lane_u32(from + 3*stride, res, 3)
2101 Возвращает res
```

<a id="sym-1794277"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2103 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2l Eigen::internal::pgather(const int64_t * from,Index stride)
```

Границы Ctags · строки 2103–2108

```
2105 Объявляет — Packet2l res = vld1q_dup_s64(from);
2106 Записывает в res значение vld1q_lane_s64(from + 1*stride, res, 1)
2107 Возвращает res
```

<a id="sym-1794278"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2109 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pgather(const uint64_t * from,Index stride)
```

Границы Ctags · строки 2109–2114

```
2111 Объявляет — Packet2ul res = vld1q_dup_u64(from);
2112 Записывает в res значение vld1q_lane_u64(from + 1*stride, res, 1)
2113 Возвращает res
```

<a id="sym-1794279"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2116 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(float * to,const Packet2f & from,Index stride)
```

Границы Ctags · строки 2116–2120

```
2118 Вызывает vst1_lane_f32(to + stride*0, from, 0)
2119 Вызывает vst1_lane_f32(to + stride*1, from, 1)
```

<a id="sym-1794280"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2121 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(float * to,const Packet4f & from,Index stride)
```

Границы Ctags · строки 2121–2127

```
2123 Вызывает vst1q_lane_f32(to + stride*0, from, 0)
2124 Вызывает vst1q_lane_f32(to + stride*1, from, 1)
2125 Вызывает vst1q_lane_f32(to + stride*2, from, 2)
2126 Вызывает vst1q_lane_f32(to + stride*3, from, 3)
```

<a id="sym-1794281"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2128 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(int8_t * to,const Packet4c & from,Index stride)
```

Границы Ctags · строки 2128–2132

```
2130 Цикл — for (int i = 0; i != 4; i++)
2131   Записывает в *(to + i * stride) значение reinterpret_cast<const int8_t*>(&from)[i]
```

<a id="sym-1794282"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2133 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(int8_t * to,const Packet8c & from,Index stride)
```

Границы Ctags · строки 2133–2143

```
2135 Вызывает vst1_lane_s8(to + stride*0, from, 0)
2136 Вызывает vst1_lane_s8(to + stride*1, from, 1)
2137 Вызывает vst1_lane_s8(to + stride*2, from, 2)
2138 Вызывает vst1_lane_s8(to + stride*3, from, 3)
2139 Вызывает vst1_lane_s8(to + stride*4, from, 4)
2140 Вызывает vst1_lane_s8(to + stride*5, from, 5)
2141 Вызывает vst1_lane_s8(to + stride*6, from, 6)
2142 Вызывает vst1_lane_s8(to + stride*7, from, 7)
```

<a id="sym-1794283"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2144 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(int8_t * to,const Packet16c & from,Index stride)
```

Границы Ctags · строки 2144–2162

```
2146 Вызывает vst1q_lane_s8(to + stride*0, from, 0)
2147 Вызывает vst1q_lane_s8(to + stride*1, from, 1)
2148 Вызывает vst1q_lane_s8(to + stride*2, from, 2)
2149 Вызывает vst1q_lane_s8(to + stride*3, from, 3)
2150 Вызывает vst1q_lane_s8(to + stride*4, from, 4)
2151 Вызывает vst1q_lane_s8(to + stride*5, from, 5)
2152 Вызывает vst1q_lane_s8(to + stride*6, from, 6)
2153 Вызывает vst1q_lane_s8(to + stride*7, from, 7)
2154 Вызывает vst1q_lane_s8(to + stride*8, from, 8)
2155 Вызывает vst1q_lane_s8(to + stride*9, from, 9)
2156 Вызывает vst1q_lane_s8(to + stride*10, from, 10)
2157 Вызывает vst1q_lane_s8(to + stride*11, from, 11)
2158 Вызывает vst1q_lane_s8(to + stride*12, from, 12)
2159 Вызывает vst1q_lane_s8(to + stride*13, from, 13)
2160 Вызывает vst1q_lane_s8(to + stride*14, from, 14)
2161 Вызывает vst1q_lane_s8(to + stride*15, from, 15)
```

<a id="sym-1794284"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2163 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(uint8_t * to,const Packet4uc & from,Index stride)
```

Границы Ctags · строки 2163–2167

```
2165 Цикл — for (int i = 0; i != 4; i++)
2166   Записывает в *(to + i * stride) значение reinterpret_cast<const uint8_t*>(&from)[i]
```

<a id="sym-1794285"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2168 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(uint8_t * to,const Packet8uc & from,Index stride)
```

Границы Ctags · строки 2168–2178

```
2170 Вызывает vst1_lane_u8(to + stride*0, from, 0)
2171 Вызывает vst1_lane_u8(to + stride*1, from, 1)
2172 Вызывает vst1_lane_u8(to + stride*2, from, 2)
2173 Вызывает vst1_lane_u8(to + stride*3, from, 3)
2174 Вызывает vst1_lane_u8(to + stride*4, from, 4)
2175 Вызывает vst1_lane_u8(to + stride*5, from, 5)
2176 Вызывает vst1_lane_u8(to + stride*6, from, 6)
2177 Вызывает vst1_lane_u8(to + stride*7, from, 7)
```

<a id="sym-1794286"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2179 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(uint8_t * to,const Packet16uc & from,Index stride)
```

Границы Ctags · строки 2179–2197

```
2181 Вызывает vst1q_lane_u8(to + stride*0, from, 0)
2182 Вызывает vst1q_lane_u8(to + stride*1, from, 1)
2183 Вызывает vst1q_lane_u8(to + stride*2, from, 2)
2184 Вызывает vst1q_lane_u8(to + stride*3, from, 3)
2185 Вызывает vst1q_lane_u8(to + stride*4, from, 4)
2186 Вызывает vst1q_lane_u8(to + stride*5, from, 5)
2187 Вызывает vst1q_lane_u8(to + stride*6, from, 6)
2188 Вызывает vst1q_lane_u8(to + stride*7, from, 7)
2189 Вызывает vst1q_lane_u8(to + stride*8, from, 8)
2190 Вызывает vst1q_lane_u8(to + stride*9, from, 9)
2191 Вызывает vst1q_lane_u8(to + stride*10, from, 10)
2192 Вызывает vst1q_lane_u8(to + stride*11, from, 11)
2193 Вызывает vst1q_lane_u8(to + stride*12, from, 12)
2194 Вызывает vst1q_lane_u8(to + stride*13, from, 13)
2195 Вызывает vst1q_lane_u8(to + stride*14, from, 14)
2196 Вызывает vst1q_lane_u8(to + stride*15, from, 15)
```

<a id="sym-1794287"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2198 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(int16_t * to,const Packet4s & from,Index stride)
```

Границы Ctags · строки 2198–2204

```
2200 Вызывает vst1_lane_s16(to + stride*0, from, 0)
2201 Вызывает vst1_lane_s16(to + stride*1, from, 1)
2202 Вызывает vst1_lane_s16(to + stride*2, from, 2)
2203 Вызывает vst1_lane_s16(to + stride*3, from, 3)
```

<a id="sym-1794288"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2205 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(int16_t * to,const Packet8s & from,Index stride)
```

Границы Ctags · строки 2205–2215

```
2207 Вызывает vst1q_lane_s16(to + stride*0, from, 0)
2208 Вызывает vst1q_lane_s16(to + stride*1, from, 1)
2209 Вызывает vst1q_lane_s16(to + stride*2, from, 2)
2210 Вызывает vst1q_lane_s16(to + stride*3, from, 3)
2211 Вызывает vst1q_lane_s16(to + stride*4, from, 4)
2212 Вызывает vst1q_lane_s16(to + stride*5, from, 5)
2213 Вызывает vst1q_lane_s16(to + stride*6, from, 6)
2214 Вызывает vst1q_lane_s16(to + stride*7, from, 7)
```

<a id="sym-1794289"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2216 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(uint16_t * to,const Packet4us & from,Index stride)
```

Границы Ctags · строки 2216–2222

```
2218 Вызывает vst1_lane_u16(to + stride*0, from, 0)
2219 Вызывает vst1_lane_u16(to + stride*1, from, 1)
2220 Вызывает vst1_lane_u16(to + stride*2, from, 2)
2221 Вызывает vst1_lane_u16(to + stride*3, from, 3)
```

<a id="sym-1794290"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2223 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(uint16_t * to,const Packet8us & from,Index stride)
```

Границы Ctags · строки 2223–2233

```
2225 Вызывает vst1q_lane_u16(to + stride*0, from, 0)
2226 Вызывает vst1q_lane_u16(to + stride*1, from, 1)
2227 Вызывает vst1q_lane_u16(to + stride*2, from, 2)
2228 Вызывает vst1q_lane_u16(to + stride*3, from, 3)
2229 Вызывает vst1q_lane_u16(to + stride*4, from, 4)
2230 Вызывает vst1q_lane_u16(to + stride*5, from, 5)
2231 Вызывает vst1q_lane_u16(to + stride*6, from, 6)
2232 Вызывает vst1q_lane_u16(to + stride*7, from, 7)
```

<a id="sym-1794291"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2234 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(int32_t * to,const Packet2i & from,Index stride)
```

Границы Ctags · строки 2234–2238

```
2236 Вызывает vst1_lane_s32(to + stride*0, from, 0)
2237 Вызывает vst1_lane_s32(to + stride*1, from, 1)
```

<a id="sym-1794292"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2239 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(int32_t * to,const Packet4i & from,Index stride)
```

Границы Ctags · строки 2239–2245

```
2241 Вызывает vst1q_lane_s32(to + stride*0, from, 0)
2242 Вызывает vst1q_lane_s32(to + stride*1, from, 1)
2243 Вызывает vst1q_lane_s32(to + stride*2, from, 2)
2244 Вызывает vst1q_lane_s32(to + stride*3, from, 3)
```

<a id="sym-1794293"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2246 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(uint32_t * to,const Packet2ui & from,Index stride)
```

Границы Ctags · строки 2246–2250

```
2248 Вызывает vst1_lane_u32(to + stride*0, from, 0)
2249 Вызывает vst1_lane_u32(to + stride*1, from, 1)
```

<a id="sym-1794294"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2251 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(uint32_t * to,const Packet4ui & from,Index stride)
```

Границы Ctags · строки 2251–2257

```
2253 Вызывает vst1q_lane_u32(to + stride*0, from, 0)
2254 Вызывает vst1q_lane_u32(to + stride*1, from, 1)
2255 Вызывает vst1q_lane_u32(to + stride*2, from, 2)
2256 Вызывает vst1q_lane_u32(to + stride*3, from, 3)
```

<a id="sym-1794295"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2258 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(int64_t * to,const Packet2l & from,Index stride)
```

Границы Ctags · строки 2258–2262

```
2260 Вызывает vst1q_lane_s64(to + stride*0, from, 0)
2261 Вызывает vst1q_lane_s64(to + stride*1, from, 1)
```

<a id="sym-1794296"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2263 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(uint64_t * to,const Packet2ul & from,Index stride)
```

Границы Ctags · строки 2263–2267

```
2265 Вызывает vst1q_lane_u64(to + stride*0, from, 0)
2266 Вызывает vst1q_lane_u64(to + stride*1, from, 1)
```

<a id="sym-1794297"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2269 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const float * addr)
```

Передаёт управление EIGEN_ARM_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 2269–2269

```
2269 Вызывает EIGEN_ARM_PREFETCH(addr)
```

<a id="sym-1794298"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2270 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const int8_t * addr)
```

Передаёт управление EIGEN_ARM_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 2270–2270

```
2270 Вызывает EIGEN_ARM_PREFETCH(addr)
```

<a id="sym-1794299"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2271 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const uint8_t * addr)
```

Передаёт управление EIGEN_ARM_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 2271–2271

```
2271 Вызывает EIGEN_ARM_PREFETCH(addr)
```

<a id="sym-1794300"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2272 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const int16_t * addr)
```

Передаёт управление EIGEN_ARM_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 2272–2272

```
2272 Вызывает EIGEN_ARM_PREFETCH(addr)
```

<a id="sym-1794301"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2273 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const uint16_t * addr)
```

Передаёт управление EIGEN_ARM_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 2273–2273

```
2273 Вызывает EIGEN_ARM_PREFETCH(addr)
```

<a id="sym-1794302"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2274 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const int32_t * addr)
```

Передаёт управление EIGEN_ARM_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 2274–2274

```
2274 Вызывает EIGEN_ARM_PREFETCH(addr)
```

<a id="sym-1794303"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2275 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const uint32_t * addr)
```

Передаёт управление EIGEN_ARM_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 2275–2275

```
2275 Вызывает EIGEN_ARM_PREFETCH(addr)
```

<a id="sym-1794304"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2276 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const int64_t * addr)
```

Передаёт управление EIGEN_ARM_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 2276–2276

```
2276 Вызывает EIGEN_ARM_PREFETCH(addr)
```

<a id="sym-1794305"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2277 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const uint64_t * addr)
```

Передаёт управление EIGEN_ARM_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 2277–2277

```
2277 Вызывает EIGEN_ARM_PREFETCH(addr)
```

<a id="sym-1794306"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2279 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::pfirst(const Packet2f & a)
```

Возвращает результат vget_lane_f32 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2279–2279

```
2279 Возвращает vget_lane_f32(a,0)
```

<a id="sym-1794307"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2280 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::pfirst(const Packet4f & a)
```

Возвращает результат vgetq_lane_f32 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2280–2280

```
2280 Возвращает vgetq_lane_f32(a,0)
```

<a id="sym-1794308"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2281 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::pfirst(const Packet4c & a)
```

AST · строки 2281–2281

```
2281 Возвращает static_cast<int8_t>(a & 0xff)
```

<a id="sym-1794309"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2282 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::pfirst(const Packet8c & a)
```

Возвращает результат vget_lane_s8 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2282–2282

```
2282 Возвращает vget_lane_s8(a,0)
```

<a id="sym-1794310"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2283 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::pfirst(const Packet16c & a)
```

Возвращает результат vgetq_lane_s8 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2283–2283

```
2283 Возвращает vgetq_lane_s8(a,0)
```

<a id="sym-1794311"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2284 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::pfirst(const Packet4uc & a)
```

Границы Ctags · строки 2284–2284

```
2284 Возвращает static_cast<uint8_t>(a & 0xff)
```

<a id="sym-1794312"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2285 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::pfirst(const Packet8uc & a)
```

Возвращает результат vget_lane_u8 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2285–2285

```
2285 Возвращает vget_lane_u8(a,0)
```

<a id="sym-1794313"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2286 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::pfirst(const Packet16uc & a)
```

Возвращает результат vgetq_lane_u8 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2286–2286

```
2286 Возвращает vgetq_lane_u8(a,0)
```

<a id="sym-1794314"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2287 · function

```
EIGEN_STRONG_INLINE int16_t Eigen::internal::pfirst(const Packet4s & a)
```

Возвращает результат vget_lane_s16 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2287–2287

```
2287 Возвращает vget_lane_s16(a,0)
```

<a id="sym-1794315"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2288 · function

```
EIGEN_STRONG_INLINE int16_t Eigen::internal::pfirst(const Packet8s & a)
```

Возвращает результат vgetq_lane_s16 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2288–2288

```
2288 Возвращает vgetq_lane_s16(a,0)
```

<a id="sym-1794316"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2289 · function

```
EIGEN_STRONG_INLINE uint16_t Eigen::internal::pfirst(const Packet4us & a)
```

Возвращает результат vget_lane_u16 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2289–2289

```
2289 Возвращает vget_lane_u16(a,0)
```

<a id="sym-1794317"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2290 · function

```
EIGEN_STRONG_INLINE uint16_t Eigen::internal::pfirst(const Packet8us & a)
```

Возвращает результат vgetq_lane_u16 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2290–2290

```
2290 Возвращает vgetq_lane_u16(a,0)
```

<a id="sym-1794318"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2291 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::pfirst(const Packet2i & a)
```

Возвращает результат vget_lane_s32 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2291–2291

```
2291 Возвращает vget_lane_s32(a,0)
```

<a id="sym-1794319"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2292 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::pfirst(const Packet4i & a)
```

Возвращает результат vgetq_lane_s32 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2292–2292

```
2292 Возвращает vgetq_lane_s32(a,0)
```

<a id="sym-1794320"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2293 · function

```
EIGEN_STRONG_INLINE uint32_t Eigen::internal::pfirst(const Packet2ui & a)
```

Возвращает результат vget_lane_u32 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2293–2293

```
2293 Возвращает vget_lane_u32(a,0)
```

<a id="sym-1794321"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2294 · function

```
EIGEN_STRONG_INLINE uint32_t Eigen::internal::pfirst(const Packet4ui & a)
```

Возвращает результат vgetq_lane_u32 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2294–2294

```
2294 Возвращает vgetq_lane_u32(a,0)
```

<a id="sym-1794322"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2295 · function

```
EIGEN_STRONG_INLINE int64_t Eigen::internal::pfirst(const Packet2l & a)
```

Возвращает результат vgetq_lane_s64 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2295–2295

```
2295 Возвращает vgetq_lane_s64(a,0)
```

<a id="sym-1794323"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2296 · function

```
EIGEN_STRONG_INLINE uint64_t Eigen::internal::pfirst(const Packet2ul & a)
```

Возвращает результат vgetq_lane_u64 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2296–2296

```
2296 Возвращает vgetq_lane_u64(a,0)
```

<a id="sym-1794324"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2298 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::preverse(const Packet2f & a)
```

Возвращает результат vrev64_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2298–2298

```
2298 Возвращает vrev64_f32(a)
```

<a id="sym-1794325"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2299 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::preverse(const Packet4f & a)
```

AST · строки 2299–2303

```
2301 Объявляет — const float32x4_t a_r64 = vrev64q_f32(a);
2302 Возвращает vcombine_f32(vget_high_f32(a_r64), vget_low_f32(a_r64))
```

<a id="sym-1794326"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2304 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::preverse(const Packet4c & a)
```

AST · строки 2304–2305

```
2305 Возвращает vget_lane_s32(vreinterpret_s32_s8(vrev64_s8(vreinterpret_s8_s32(vdup_n_s32(a)))), 0)
```

<a id="sym-1794327"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2306 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::preverse(const Packet8c & a)
```

Возвращает результат vrev64_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2306–2306

```
2306 Возвращает vrev64_s8(a)
```

<a id="sym-1794328"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2307 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::preverse(const Packet16c & a)
```

AST · строки 2307–2311

```
2309 Объявляет — const int8x16_t a_r64 = vrev64q_s8(a);
2310 Возвращает vcombine_s8(vget_high_s8(a_r64), vget_low_s8(a_r64))
```

<a id="sym-1794329"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2312 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::preverse(const Packet4uc & a)
```

AST · строки 2312–2313

```
2313 Возвращает vget_lane_u32(vreinterpret_u32_u8(vrev64_u8(vreinterpret_u8_u32(vdup_n_u32(a)))), 0)
```

<a id="sym-1794330"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2314 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::preverse(const Packet8uc & a)
```

Возвращает результат vrev64_u8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2314–2314

```
2314 Возвращает vrev64_u8(a)
```

<a id="sym-1794331"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2315 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::preverse(const Packet16uc & a)
```

AST · строки 2315–2319

```
2317 Объявляет — const uint8x16_t a_r64 = vrev64q_u8(a);
2318 Возвращает vcombine_u8(vget_high_u8(a_r64), vget_low_u8(a_r64))
```

<a id="sym-1794332"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2320 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::preverse(const Packet4s & a)
```

Возвращает результат vrev64_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2320–2320

```
2320 Возвращает vrev64_s16(a)
```

<a id="sym-1794333"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2321 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::preverse(const Packet8s & a)
```

AST · строки 2321–2325

```
2323 Объявляет — const int16x8_t a_r64 = vrev64q_s16(a);
2324 Возвращает vcombine_s16(vget_high_s16(a_r64), vget_low_s16(a_r64))
```

<a id="sym-1794334"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2326 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::preverse(const Packet4us & a)
```

Возвращает результат vrev64_u16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2326–2326

```
2326 Возвращает vrev64_u16(a)
```

<a id="sym-1794335"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2327 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::preverse(const Packet8us & a)
```

AST · строки 2327–2331

```
2329 Объявляет — const uint16x8_t a_r64 = vrev64q_u16(a);
2330 Возвращает vcombine_u16(vget_high_u16(a_r64), vget_low_u16(a_r64))
```

<a id="sym-1794336"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2332 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::preverse(const Packet2i & a)
```

Возвращает результат vrev64_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2332–2332

```
2332 Возвращает vrev64_s32(a)
```

<a id="sym-1794337"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2333 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::preverse(const Packet4i & a)
```

AST · строки 2333–2337

```
2335 Объявляет — const int32x4_t a_r64 = vrev64q_s32(a);
2336 Возвращает vcombine_s32(vget_high_s32(a_r64), vget_low_s32(a_r64))
```

<a id="sym-1794338"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2338 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::preverse(const Packet2ui & a)
```

Возвращает результат vrev64_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2338–2338

```
2338 Возвращает vrev64_u32(a)
```

<a id="sym-1794339"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2339 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::preverse(const Packet4ui & a)
```

AST · строки 2339–2343

```
2341 Объявляет — const uint32x4_t a_r64 = vrev64q_u32(a);
2342 Возвращает vcombine_u32(vget_high_u32(a_r64), vget_low_u32(a_r64))
```

<a id="sym-1794340"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2344 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::preverse(const Packet2l & a)
```

AST · строки 2344–2345

```
2345 Возвращает vcombine_s64(vget_high_s64(a), vget_low_s64(a))
```

<a id="sym-1794341"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2346 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::preverse(const Packet2ul & a)
```

AST · строки 2346–2347

```
2347 Возвращает vcombine_u64(vget_high_u64(a), vget_low_u64(a))
```

<a id="sym-1794342"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2349 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pabs(const Packet2f & a)
```

Возвращает результат vabs_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2349–2349

```
2349 Возвращает vabs_f32(a)
```

<a id="sym-1794343"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2350 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pabs(const Packet4f & a)
```

Возвращает результат vabsq_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2350–2350

```
2350 Возвращает vabsq_f32(a)
```

<a id="sym-1794344"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2351 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pabs(const Packet4c & a)
```

Границы Ctags · строки 2351–2352

```
2352 Возвращает vget_lane_s32(vreinterpret_s32_s8(vabs_s8(vreinterpret_s8_s32(vdup_n_s32(a)))), 0)
```

<a id="sym-1794345"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2353 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pabs(const Packet8c & a)
```

Возвращает результат vabs_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2353–2353

```
2353 Возвращает vabs_s8(a)
```

<a id="sym-1794346"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2354 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pabs(const Packet16c & a)
```

Возвращает результат vabsq_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2354–2354

```
2354 Возвращает vabsq_s8(a)
```

<a id="sym-1794347"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2355 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pabs(const Packet4uc & a)
```

AST · строки 2355–2355

```
2355 Возвращает a
```

<a id="sym-1794348"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2356 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pabs(const Packet8uc & a)
```

AST · строки 2356–2356

```
2356 Возвращает a
```

<a id="sym-1794349"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2357 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pabs(const Packet16uc & a)
```

AST · строки 2357–2357

```
2357 Возвращает a
```

<a id="sym-1794350"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2358 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pabs(const Packet4s & a)
```

Возвращает результат vabs_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2358–2358

```
2358 Возвращает vabs_s16(a)
```

<a id="sym-1794351"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2359 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pabs(const Packet8s & a)
```

Возвращает результат vabsq_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2359–2359

```
2359 Возвращает vabsq_s16(a)
```

<a id="sym-1794352"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2360 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pabs(const Packet4us & a)
```

AST · строки 2360–2360

```
2360 Возвращает a
```

<a id="sym-1794353"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2361 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pabs(const Packet8us & a)
```

AST · строки 2361–2361

```
2361 Возвращает a
```

<a id="sym-1794354"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2362 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pabs(const Packet2i & a)
```

Возвращает результат vabs_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2362–2362

```
2362 Возвращает vabs_s32(a)
```

<a id="sym-1794355"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2363 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pabs(const Packet4i & a)
```

Возвращает результат vabsq_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2363–2363

```
2363 Возвращает vabsq_s32(a)
```

<a id="sym-1794356"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2364 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pabs(const Packet2ui & a)
```

AST · строки 2364–2364

```
2364 Возвращает a
```

<a id="sym-1794357"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2365 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pabs(const Packet4ui & a)
```

AST · строки 2365–2365

```
2365 Возвращает a
```

<a id="sym-1794358"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2366 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pabs(const Packet2l & a)
```

AST · строки 2366–2374

```
2367 Ветка препроцессора — #if EIGEN_ARCH_ARM64
2368   Возвращает vabsq_s64(a)
2369   Ветка препроцессора — #else
2370     Возвращает vcombine_s64( vdup_n_s64((std::abs)(vgetq_lane_s64(a, 0))), vdup_n_s64((std::abs)(vgetq_lane_s64(a, 1))))
```

<a id="sym-1794359"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2375 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pabs(const Packet2ul & a)
```

AST · строки 2375–2375

```
2375 Возвращает a
```

<a id="sym-1794360"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2377 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pfrexp(const Packet2f & a,Packet2f & exponent)
```

Возвращает результат pfrexp_generic с аргументами a,exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2377–2378

```
2378 Возвращает pfrexp_generic(a,exponent)
```

<a id="sym-1794361"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2379 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pfrexp(const Packet4f & a,Packet4f & exponent)
```

Возвращает результат pfrexp_generic с аргументами a,exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2379–2380

```
2380 Возвращает pfrexp_generic(a,exponent)
```

<a id="sym-1794362"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2382 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pldexp(const Packet2f & a,const Packet2f & exponent)
```

Возвращает результат pldexp_generic с аргументами a,exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2382–2383

```
2383 Возвращает pldexp_generic(a,exponent)
```

<a id="sym-1794363"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2384 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pldexp(const Packet4f & a,const Packet4f & exponent)
```

Возвращает результат pldexp_generic с аргументами a,exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2384–2385

```
2385 Возвращает pldexp_generic(a,exponent)
```

<a id="sym-1794364"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2387 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux(const Packet2f & a)
```

AST · строки 2387–2387

```
2387 Возвращает vget_lane_f32(vpadd_f32(a,a), 0)
```

<a id="sym-1794365"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2388 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux(const Packet4f & a)
```

AST · строки 2388–2392

```
2390 Объявляет — const float32x2_t sum = vadd_f32(vget_low_f32(a), vget_high_f32(a));
2391 Возвращает vget_lane_f32(vpadd_f32(sum, sum), 0)
```

<a id="sym-1794366"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2393 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux(const Packet4c & a)
```

AST · строки 2393–2399

```
2395 Объявляет — const int8x8_t a_dup = vreinterpret_s8_s32(vdup_n_s32(a));
2396 Объявляет — int8x8_t sum = vpadd_s8(a_dup, a_dup);
2397 Записывает в sum значение vpadd_s8(sum, sum)
2398 Возвращает vget_lane_s8(sum, 0)
```

<a id="sym-1794367"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2400 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux(const Packet8c & a)
```

AST · строки 2400–2406

```
2402 Объявляет — int8x8_t sum = vpadd_s8(a,a);
2403 Записывает в sum значение vpadd_s8(sum, sum)
2404 Записывает в sum значение vpadd_s8(sum, sum)
2405 Возвращает vget_lane_s8(sum, 0)
```

<a id="sym-1794368"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2407 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux(const Packet16c & a)
```

AST · строки 2407–2414

```
2409 Объявляет — int8x8_t sum = vadd_s8(vget_low_s8(a), vget_high_s8(a));
2410 Записывает в sum значение vpadd_s8(sum, sum)
2411 Записывает в sum значение vpadd_s8(sum, sum)
2412 Записывает в sum значение vpadd_s8(sum, sum)
2413 Возвращает vget_lane_s8(sum, 0)
```

<a id="sym-1794369"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2415 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux(const Packet4uc & a)
```

Границы Ctags · строки 2415–2421

```
2417 Объявляет — const uint8x8_t a_dup = vreinterpret_u8_u32(vdup_n_u32(a));
2418 Объявляет — uint8x8_t sum = vpadd_u8(a_dup, a_dup);
2419 Записывает в sum значение vpadd_u8(sum, sum)
2420 Возвращает vget_lane_u8(sum, 0)
```

<a id="sym-1794370"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2422 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux(const Packet8uc & a)
```

Границы Ctags · строки 2422–2428

```
2424 Объявляет — uint8x8_t sum = vpadd_u8(a,a);
2425 Записывает в sum значение vpadd_u8(sum, sum)
2426 Записывает в sum значение vpadd_u8(sum, sum)
2427 Возвращает vget_lane_u8(sum, 0)
```

<a id="sym-1794371"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2429 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux(const Packet16uc & a)
```

Границы Ctags · строки 2429–2436

```
2431 Объявляет — uint8x8_t sum = vadd_u8(vget_low_u8(a), vget_high_u8(a));
2432 Записывает в sum значение vpadd_u8(sum, sum)
2433 Записывает в sum значение vpadd_u8(sum, sum)
2434 Записывает в sum значение vpadd_u8(sum, sum)
2435 Возвращает vget_lane_u8(sum, 0)
```

<a id="sym-1794372"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2437 · function

```
EIGEN_STRONG_INLINE int16_t Eigen::internal::predux(const Packet4s & a)
```

Границы Ctags · строки 2437–2441

```
2439 Объявляет — const int16x4_t sum = vpadd_s16(a,a);
2440 Возвращает vget_lane_s16(vpadd_s16(sum, sum), 0)
```

<a id="sym-1794373"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2442 · function

```
EIGEN_STRONG_INLINE int16_t Eigen::internal::predux(const Packet8s & a)
```

Границы Ctags · строки 2442–2448

```
2444 Объявляет — int16x4_t sum = vadd_s16(vget_low_s16(a), vget_high_s16(a));
2445 Записывает в sum значение vpadd_s16(sum, sum)
2446 Записывает в sum значение vpadd_s16(sum, sum)
2447 Возвращает vget_lane_s16(sum, 0)
```

<a id="sym-1794374"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2449 · function

```
EIGEN_STRONG_INLINE uint16_t Eigen::internal::predux(const Packet4us & a)
```

Границы Ctags · строки 2449–2453

```
2451 Объявляет — const uint16x4_t sum = vpadd_u16(a,a);
2452 Возвращает vget_lane_u16(vpadd_u16(sum, sum), 0)
```

<a id="sym-1794375"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2454 · function

```
EIGEN_STRONG_INLINE uint16_t Eigen::internal::predux(const Packet8us & a)
```

Границы Ctags · строки 2454–2460

```
2456 Объявляет — uint16x4_t sum = vadd_u16(vget_low_u16(a), vget_high_u16(a));
2457 Записывает в sum значение vpadd_u16(sum, sum)
2458 Записывает в sum значение vpadd_u16(sum, sum)
2459 Возвращает vget_lane_u16(sum, 0)
```

<a id="sym-1794376"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2461 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux(const Packet2i & a)
```

Границы Ctags · строки 2461–2461

```
2461 Возвращает vget_lane_s32(vpadd_s32(a,a), 0)
```

<a id="sym-1794377"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2462 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux(const Packet4i & a)
```

Границы Ctags · строки 2462–2466

```
2464 Объявляет — const int32x2_t sum = vadd_s32(vget_low_s32(a), vget_high_s32(a));
2465 Возвращает vget_lane_s32(vpadd_s32(sum, sum), 0)
```

<a id="sym-1794378"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2467 · function

```
EIGEN_STRONG_INLINE uint32_t Eigen::internal::predux(const Packet2ui & a)
```

Границы Ctags · строки 2467–2467

```
2467 Возвращает vget_lane_u32(vpadd_u32(a,a), 0)
```

<a id="sym-1794379"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2468 · function

```
EIGEN_STRONG_INLINE uint32_t Eigen::internal::predux(const Packet4ui & a)
```

Границы Ctags · строки 2468–2472

```
2470 Объявляет — const uint32x2_t sum = vadd_u32(vget_low_u32(a), vget_high_u32(a));
2471 Возвращает vget_lane_u32(vpadd_u32(sum, sum), 0)
```

<a id="sym-1794380"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2473 · function

```
EIGEN_STRONG_INLINE int64_t Eigen::internal::predux(const Packet2l & a)
```

Границы Ctags · строки 2473–2474

```
2474 Возвращает vgetq_lane_s64(a, 0) + vgetq_lane_s64(a, 1)
```

<a id="sym-1794381"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2475 · function

```
EIGEN_STRONG_INLINE uint64_t Eigen::internal::predux(const Packet2ul & a)
```

Границы Ctags · строки 2475–2476

```
2476 Возвращает vgetq_lane_u64(a, 0) + vgetq_lane_u64(a, 1)
```

<a id="sym-1794382"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2478 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4c Eigen::internal::predux_half_dowto4(const Packet8c & a)
```

AST · строки 2478–2482

```
2480 Возвращает vget_lane_s32(vreinterpret_s32_s8(vadd_s8(a, vreinterpret_s8_s32(vrev64_s32(vreinterpret_s32_s8(a))))), 0)
```

<a id="sym-1794383"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2483 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8c Eigen::internal::predux_half_dowto4(const Packet16c & a)
```

AST · строки 2483–2484

```
2484 Возвращает vadd_s8(vget_high_s8(a), vget_low_s8(a))
```

<a id="sym-1794384"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2485 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4uc Eigen::internal::predux_half_dowto4(const Packet8uc & a)
```

AST · строки 2485–2489

```
2487 Возвращает vget_lane_u32(vreinterpret_u32_u8(vadd_u8(a, vreinterpret_u8_u32(vrev64_u32(vreinterpret_u32_u8(a))))), 0)
```

<a id="sym-1794385"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2490 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8uc Eigen::internal::predux_half_dowto4(const Packet16uc & a)
```

AST · строки 2490–2491

```
2491 Возвращает vadd_u8(vget_high_u8(a), vget_low_u8(a))
```

<a id="sym-1794386"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2492 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4s Eigen::internal::predux_half_dowto4(const Packet8s & a)
```

AST · строки 2492–2493

```
2493 Возвращает vadd_s16(vget_high_s16(a), vget_low_s16(a))
```

<a id="sym-1794387"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2494 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4us Eigen::internal::predux_half_dowto4(const Packet8us & a)
```

AST · строки 2494–2495

```
2495 Возвращает vadd_u16(vget_high_u16(a), vget_low_u16(a))
```

<a id="sym-1794388"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2499 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_mul(const Packet2f & a)
```

AST · строки 2499–2500

```
2500 Возвращает vget_lane_f32(a, 0) * vget_lane_f32(a, 1)
```

<a id="sym-1794389"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2501 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_mul(const Packet4f & a)
```

AST · строки 2501–2502

```
2502 Возвращает predux_mul(vmul_f32(vget_low_f32(a), vget_high_f32(a)))
```

<a id="sym-1794390"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2503 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux_mul(const Packet4c & a)
```

AST · строки 2503–2508

```
2505 Объявляет — int8x8_t prod = vreinterpret_s8_s32(vdup_n_s32(a));
2506 Записывает в prod значение vmul_s8(prod, vrev16_s8(prod))
2507 Возвращает vget_lane_s8(prod, 0) * vget_lane_s8(prod, 2)
```

<a id="sym-1794391"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2509 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux_mul(const Packet8c & a)
```

AST · строки 2509–2514

```
2511 Объявляет — int8x8_t prod = vmul_s8(a, vrev16_s8(a));
2512 Записывает в prod значение vmul_s8(prod, vrev32_s8(prod))
2513 Возвращает vget_lane_s8(prod, 0) * vget_lane_s8(prod, 4)
```

<a id="sym-1794392"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2515 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux_mul(const Packet16c & a)
```

AST · строки 2515–2516

```
2516 Возвращает predux_mul(vmul_s8(vget_low_s8(a), vget_high_s8(a)))
```

<a id="sym-1794393"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2517 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux_mul(const Packet4uc & a)
```

AST · строки 2517–2522

```
2519 Объявляет — uint8x8_t prod = vreinterpret_u8_u32(vdup_n_u32(a));
2520 Записывает в prod значение vmul_u8(prod, vrev16_u8(prod))
2521 Возвращает vget_lane_u8(prod, 0) * vget_lane_u8(prod, 2)
```

<a id="sym-1794394"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2523 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux_mul(const Packet8uc & a)
```

AST · строки 2523–2528

```
2525 Объявляет — uint8x8_t prod = vmul_u8(a, vrev16_u8(a));
2526 Записывает в prod значение vmul_u8(prod, vrev32_u8(prod))
2527 Возвращает vget_lane_u8(prod, 0) * vget_lane_u8(prod, 4)
```

<a id="sym-1794395"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2529 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux_mul(const Packet16uc & a)
```

AST · строки 2529–2530

```
2530 Возвращает predux_mul(vmul_u8(vget_low_u8(a), vget_high_u8(a)))
```

<a id="sym-1794396"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2531 · function

```
EIGEN_STRONG_INLINE int16_t Eigen::internal::predux_mul(const Packet4s & a)
```

AST · строки 2531–2535

```
2533 Объявляет — const int16x4_t prod = vmul_s16(a, vrev32_s16(a));
2534 Возвращает vget_lane_s16(prod, 0) * vget_lane_s16(prod, 2)
```

<a id="sym-1794397"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2536 · function

```
EIGEN_STRONG_INLINE int16_t Eigen::internal::predux_mul(const Packet8s & a)
```

AST · строки 2536–2546

```
2538 Объявляет — int16x4_t prod;
2541 Записывает в prod значение vmul_s16(vget_low_s16(a), vget_high_s16(a))
2543 Записывает в prod значение vmul_s16(prod, vrev32_s16(prod))
2545 Возвращает vget_lane_s16(prod, 0) * vget_lane_s16(prod, 2)
```

<a id="sym-1794398"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2547 · function

```
EIGEN_STRONG_INLINE uint16_t Eigen::internal::predux_mul(const Packet4us & a)
```

AST · строки 2547–2551

```
2549 Объявляет — const uint16x4_t prod = vmul_u16(a, vrev32_u16(a));
2550 Возвращает vget_lane_u16(prod, 0) * vget_lane_u16(prod, 2)
```

<a id="sym-1794399"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2552 · function

```
EIGEN_STRONG_INLINE uint16_t Eigen::internal::predux_mul(const Packet8us & a)
```

AST · строки 2552–2562

```
2554 Объявляет — uint16x4_t prod;
2557 Записывает в prod значение vmul_u16(vget_low_u16(a), vget_high_u16(a))
2559 Записывает в prod значение vmul_u16(prod, vrev32_u16(prod))
2561 Возвращает vget_lane_u16(prod, 0) * vget_lane_u16(prod, 2)
```

<a id="sym-1794400"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2563 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux_mul(const Packet2i & a)
```

AST · строки 2563–2564

```
2564 Возвращает vget_lane_s32(a, 0) * vget_lane_s32(a, 1)
```

<a id="sym-1794401"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2565 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux_mul(const Packet4i & a)
```

AST · строки 2565–2566

```
2566 Возвращает predux_mul(vmul_s32(vget_low_s32(a), vget_high_s32(a)))
```

<a id="sym-1794402"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2567 · function

```
EIGEN_STRONG_INLINE uint32_t Eigen::internal::predux_mul(const Packet2ui & a)
```

AST · строки 2567–2568

```
2568 Возвращает vget_lane_u32(a, 0) * vget_lane_u32(a, 1)
```

<a id="sym-1794403"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2569 · function

```
EIGEN_STRONG_INLINE uint32_t Eigen::internal::predux_mul(const Packet4ui & a)
```

AST · строки 2569–2570

```
2570 Возвращает predux_mul(vmul_u32(vget_low_u32(a), vget_high_u32(a)))
```

<a id="sym-1794404"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2571 · function

```
EIGEN_STRONG_INLINE int64_t Eigen::internal::predux_mul(const Packet2l & a)
```

AST · строки 2571–2572

```
2572 Возвращает vgetq_lane_s64(a, 0) * vgetq_lane_s64(a, 1)
```

<a id="sym-1794405"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2573 · function

```
EIGEN_STRONG_INLINE uint64_t Eigen::internal::predux_mul(const Packet2ul & a)
```

AST · строки 2573–2574

```
2574 Возвращает vgetq_lane_u64(a, 0) * vgetq_lane_u64(a, 1)
```

<a id="sym-1794406"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2577 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_min(const Packet2f & a)
```

AST · строки 2577–2578

```
2578 Возвращает vget_lane_f32(vpmin_f32(a,a), 0)
```

<a id="sym-1794407"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2579 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_min(const Packet4f & a)
```

AST · строки 2579–2583

```
2581 Объявляет — const float32x2_t min = vmin_f32(vget_low_f32(a), vget_high_f32(a));
2582 Возвращает vget_lane_f32(vpmin_f32(min, min), 0)
```

<a id="sym-1794408"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2584 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux_min(const Packet4c & a)
```

AST · строки 2584–2590

```
2586 Объявляет — const int8x8_t a_dup = vreinterpret_s8_s32(vdup_n_s32(a));
2587 Объявляет — int8x8_t min = vpmin_s8(a_dup, a_dup);
2588 Записывает в min значение vpmin_s8(min, min)
2589 Возвращает vget_lane_s8(min, 0)
```

<a id="sym-1794409"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2591 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux_min(const Packet8c & a)
```

AST · строки 2591–2597

```
2593 Объявляет — int8x8_t min = vpmin_s8(a,a);
2594 Записывает в min значение vpmin_s8(min, min)
2595 Записывает в min значение vpmin_s8(min, min)
2596 Возвращает vget_lane_s8(min, 0)
```

<a id="sym-1794410"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2598 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux_min(const Packet16c & a)
```

AST · строки 2598–2605

```
2600 Объявляет — int8x8_t min = vmin_s8(vget_low_s8(a), vget_high_s8(a));
2601 Записывает в min значение vpmin_s8(min, min)
2602 Записывает в min значение vpmin_s8(min, min)
2603 Записывает в min значение vpmin_s8(min, min)
2604 Возвращает vget_lane_s8(min, 0)
```

<a id="sym-1794411"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2606 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux_min(const Packet4uc & a)
```

AST · строки 2606–2612

```
2608 Объявляет — const uint8x8_t a_dup = vreinterpret_u8_u32(vdup_n_u32(a));
2609 Объявляет — uint8x8_t min = vpmin_u8(a_dup, a_dup);
2610 Записывает в min значение vpmin_u8(min, min)
2611 Возвращает vget_lane_u8(min, 0)
```

<a id="sym-1794412"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2613 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux_min(const Packet8uc & a)
```

AST · строки 2613–2619

```
2615 Объявляет — uint8x8_t min = vpmin_u8(a,a);
2616 Записывает в min значение vpmin_u8(min, min)
2617 Записывает в min значение vpmin_u8(min, min)
2618 Возвращает vget_lane_u8(min, 0)
```

<a id="sym-1794413"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2620 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux_min(const Packet16uc & a)
```

AST · строки 2620–2627

```
2622 Объявляет — uint8x8_t min = vmin_u8(vget_low_u8(a), vget_high_u8(a));
2623 Записывает в min значение vpmin_u8(min, min)
2624 Записывает в min значение vpmin_u8(min, min)
2625 Записывает в min значение vpmin_u8(min, min)
2626 Возвращает vget_lane_u8(min, 0)
```

<a id="sym-1794414"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2628 · function

```
EIGEN_STRONG_INLINE int16_t Eigen::internal::predux_min(const Packet4s & a)
```

AST · строки 2628–2632

```
2630 Объявляет — const int16x4_t min = vpmin_s16(a,a);
2631 Возвращает vget_lane_s16(vpmin_s16(min, min), 0)
```

<a id="sym-1794415"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2633 · function

```
EIGEN_STRONG_INLINE int16_t Eigen::internal::predux_min(const Packet8s & a)
```

AST · строки 2633–2639

```
2635 Объявляет — int16x4_t min = vmin_s16(vget_low_s16(a), vget_high_s16(a));
2636 Записывает в min значение vpmin_s16(min, min)
2637 Записывает в min значение vpmin_s16(min, min)
2638 Возвращает vget_lane_s16(min, 0)
```

<a id="sym-1794416"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2640 · function

```
EIGEN_STRONG_INLINE uint16_t Eigen::internal::predux_min(const Packet4us & a)
```

AST · строки 2640–2644

```
2642 Объявляет — const uint16x4_t min = vpmin_u16(a,a);
2643 Возвращает vget_lane_u16(vpmin_u16(min, min), 0)
```

<a id="sym-1794417"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2645 · function

```
EIGEN_STRONG_INLINE uint16_t Eigen::internal::predux_min(const Packet8us & a)
```

AST · строки 2645–2651

```
2647 Объявляет — uint16x4_t min = vmin_u16(vget_low_u16(a), vget_high_u16(a));
2648 Записывает в min значение vpmin_u16(min, min)
2649 Записывает в min значение vpmin_u16(min, min)
2650 Возвращает vget_lane_u16(min, 0)
```

<a id="sym-1794418"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2652 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux_min(const Packet2i & a)
```

AST · строки 2652–2653

```
2653 Возвращает vget_lane_s32(vpmin_s32(a,a), 0)
```

<a id="sym-1794419"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2654 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux_min(const Packet4i & a)
```

AST · строки 2654–2658

```
2656 Объявляет — const int32x2_t min = vmin_s32(vget_low_s32(a), vget_high_s32(a));
2657 Возвращает vget_lane_s32(vpmin_s32(min, min), 0)
```

<a id="sym-1794420"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2659 · function

```
EIGEN_STRONG_INLINE uint32_t Eigen::internal::predux_min(const Packet2ui & a)
```

AST · строки 2659–2660

```
2660 Возвращает vget_lane_u32(vpmin_u32(a,a), 0)
```

<a id="sym-1794421"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2661 · function

```
EIGEN_STRONG_INLINE uint32_t Eigen::internal::predux_min(const Packet4ui & a)
```

AST · строки 2661–2665

```
2663 Объявляет — const uint32x2_t min = vmin_u32(vget_low_u32(a), vget_high_u32(a));
2664 Возвращает vget_lane_u32(vpmin_u32(min, min), 0)
```

<a id="sym-1794422"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2666 · function

```
EIGEN_STRONG_INLINE int64_t Eigen::internal::predux_min(const Packet2l & a)
```

AST · строки 2666–2667

```
2667 Возвращает (std::min)(vgetq_lane_s64(a, 0), vgetq_lane_s64(a, 1))
```

<a id="sym-1794423"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2668 · function

```
EIGEN_STRONG_INLINE uint64_t Eigen::internal::predux_min(const Packet2ul & a)
```

AST · строки 2668–2669

```
2669 Возвращает (std::min)(vgetq_lane_u64(a, 0), vgetq_lane_u64(a, 1))
```

<a id="sym-1794424"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2672 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_max(const Packet2f & a)
```

AST · строки 2672–2673

```
2673 Возвращает vget_lane_f32(vpmax_f32(a,a), 0)
```

<a id="sym-1794425"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2674 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_max(const Packet4f & a)
```

AST · строки 2674–2678

```
2676 Объявляет — const float32x2_t max = vmax_f32(vget_low_f32(a), vget_high_f32(a));
2677 Возвращает vget_lane_f32(vpmax_f32(max, max), 0)
```

<a id="sym-1794426"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2679 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux_max(const Packet4c & a)
```

AST · строки 2679–2685

```
2681 Объявляет — const int8x8_t a_dup = vreinterpret_s8_s32(vdup_n_s32(a));
2682 Объявляет — int8x8_t max = vpmax_s8(a_dup, a_dup);
2683 Записывает в max значение vpmax_s8(max, max)
2684 Возвращает vget_lane_s8(max, 0)
```

<a id="sym-1794427"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2686 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux_max(const Packet8c & a)
```

AST · строки 2686–2692

```
2688 Объявляет — int8x8_t max = vpmax_s8(a,a);
2689 Записывает в max значение vpmax_s8(max, max)
2690 Записывает в max значение vpmax_s8(max, max)
2691 Возвращает vget_lane_s8(max, 0)
```

<a id="sym-1794428"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2693 · function

```
EIGEN_STRONG_INLINE int8_t Eigen::internal::predux_max(const Packet16c & a)
```

AST · строки 2693–2700

```
2695 Объявляет — int8x8_t max = vmax_s8(vget_low_s8(a), vget_high_s8(a));
2696 Записывает в max значение vpmax_s8(max, max)
2697 Записывает в max значение vpmax_s8(max, max)
2698 Записывает в max значение vpmax_s8(max, max)
2699 Возвращает vget_lane_s8(max, 0)
```

<a id="sym-1794429"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2701 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux_max(const Packet4uc & a)
```

AST · строки 2701–2707

```
2703 Объявляет — const uint8x8_t a_dup = vreinterpret_u8_u32(vdup_n_u32(a));
2704 Объявляет — uint8x8_t max = vpmax_u8(a_dup, a_dup);
2705 Записывает в max значение vpmax_u8(max, max)
2706 Возвращает vget_lane_u8(max, 0)
```

<a id="sym-1794430"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2708 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux_max(const Packet8uc & a)
```

AST · строки 2708–2714

```
2710 Объявляет — uint8x8_t max = vpmax_u8(a,a);
2711 Записывает в max значение vpmax_u8(max, max)
2712 Записывает в max значение vpmax_u8(max, max)
2713 Возвращает vget_lane_u8(max, 0)
```

<a id="sym-1794431"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2715 · function

```
EIGEN_STRONG_INLINE uint8_t Eigen::internal::predux_max(const Packet16uc & a)
```

AST · строки 2715–2722

```
2717 Объявляет — uint8x8_t max = vmax_u8(vget_low_u8(a), vget_high_u8(a));
2718 Записывает в max значение vpmax_u8(max, max)
2719 Записывает в max значение vpmax_u8(max, max)
2720 Записывает в max значение vpmax_u8(max, max)
2721 Возвращает vget_lane_u8(max, 0)
```

<a id="sym-1794432"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2723 · function

```
EIGEN_STRONG_INLINE int16_t Eigen::internal::predux_max(const Packet4s & a)
```

AST · строки 2723–2727

```
2725 Объявляет — const int16x4_t max = vpmax_s16(a,a);
2726 Возвращает vget_lane_s16(vpmax_s16(max, max), 0)
```

<a id="sym-1794433"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2728 · function

```
EIGEN_STRONG_INLINE int16_t Eigen::internal::predux_max(const Packet8s & a)
```

AST · строки 2728–2734

```
2730 Объявляет — int16x4_t max = vmax_s16(vget_low_s16(a), vget_high_s16(a));
2731 Записывает в max значение vpmax_s16(max, max)
2732 Записывает в max значение vpmax_s16(max, max)
2733 Возвращает vget_lane_s16(max, 0)
```

<a id="sym-1794434"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2735 · function

```
EIGEN_STRONG_INLINE uint16_t Eigen::internal::predux_max(const Packet4us & a)
```

AST · строки 2735–2739

```
2737 Объявляет — const uint16x4_t max = vpmax_u16(a,a);
2738 Возвращает vget_lane_u16(vpmax_u16(max, max), 0)
```

<a id="sym-1794435"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2740 · function

```
EIGEN_STRONG_INLINE uint16_t Eigen::internal::predux_max(const Packet8us & a)
```

AST · строки 2740–2746

```
2742 Объявляет — uint16x4_t max = vmax_u16(vget_low_u16(a), vget_high_u16(a));
2743 Записывает в max значение vpmax_u16(max, max)
2744 Записывает в max значение vpmax_u16(max, max)
2745 Возвращает vget_lane_u16(max, 0)
```

<a id="sym-1794436"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2747 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux_max(const Packet2i & a)
```

AST · строки 2747–2748

```
2748 Возвращает vget_lane_s32(vpmax_s32(a,a), 0)
```

<a id="sym-1794437"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2749 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux_max(const Packet4i & a)
```

AST · строки 2749–2753

```
2751 Объявляет — const int32x2_t max = vmax_s32(vget_low_s32(a), vget_high_s32(a));
2752 Возвращает vget_lane_s32(vpmax_s32(max, max), 0)
```

<a id="sym-1794438"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2754 · function

```
EIGEN_STRONG_INLINE uint32_t Eigen::internal::predux_max(const Packet2ui & a)
```

AST · строки 2754–2755

```
2755 Возвращает vget_lane_u32(vpmax_u32(a,a), 0)
```

<a id="sym-1794439"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2756 · function

```
EIGEN_STRONG_INLINE uint32_t Eigen::internal::predux_max(const Packet4ui & a)
```

AST · строки 2756–2760

```
2758 Объявляет — const uint32x2_t max = vmax_u32(vget_low_u32(a), vget_high_u32(a));
2759 Возвращает vget_lane_u32(vpmax_u32(max, max), 0)
```

<a id="sym-1794440"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2761 · function

```
EIGEN_STRONG_INLINE int64_t Eigen::internal::predux_max(const Packet2l & a)
```

AST · строки 2761–2762

```
2762 Возвращает (std::max)(vgetq_lane_s64(a, 0), vgetq_lane_s64(a, 1))
```

<a id="sym-1794441"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2763 · function

```
EIGEN_STRONG_INLINE uint64_t Eigen::internal::predux_max(const Packet2ul & a)
```

AST · строки 2763–2764

```
2764 Возвращает (std::max)(vgetq_lane_u64(a, 0), vgetq_lane_u64(a, 1))
```

<a id="sym-1794442"></a>

## Eigen::internal::predux_any

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2766 · function

```
EIGEN_STRONG_INLINE bool Eigen::internal::predux_any(const Packet4f & x)
```

AST · строки 2766–2771

```
2768 Объявляет — uint32x2_t tmp = vorr_u32(vget_low_u32( vreinterpretq_u32_f32(x)), vget_high_u32(vreinterpretq_u32_f32(x)));
2770 Возвращает vget_lane_u32(vpmax_u32(tmp, tmp), 0)
```

<a id="sym-1794443"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2777 · prototype

```
void Eigen::internal::detail::zip_in_place(Packet & p1,Packet & p2)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2879](symbols-1795.md#sym-1794458) · [строка 2884](symbols-1795.md#sym-1794459) · [строка 2892](symbols-1795.md#sym-1794460) · [строка 2919](symbols-1795.md#sym-1794461)

<a id="sym-1794444"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2780 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet2f & p1,Packet2f & p2)
```

AST · строки 2780–2784

```
2781 Объявляет — const float32x2x2_t tmp = vzip_f32(p1, p2);
2782 Записывает в p1 значение tmp.val[0]
2783 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794445"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2787 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet4f & p1,Packet4f & p2)
```

AST · строки 2787–2791

```
2788 Объявляет — const float32x4x2_t tmp = vzipq_f32(p1, p2);
2789 Записывает в p1 значение tmp.val[0]
2790 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794446"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2794 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet8c & p1,Packet8c & p2)
```

AST · строки 2794–2798

```
2795 Объявляет — const int8x8x2_t tmp = vzip_s8(p1, p2);
2796 Записывает в p1 значение tmp.val[0]
2797 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794447"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2801 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet16c & p1,Packet16c & p2)
```

AST · строки 2801–2805

```
2802 Объявляет — const int8x16x2_t tmp = vzipq_s8(p1, p2);
2803 Записывает в p1 значение tmp.val[0]
2804 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794448"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2808 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet8uc & p1,Packet8uc & p2)
```

AST · строки 2808–2812

```
2809 Объявляет — const uint8x8x2_t tmp = vzip_u8(p1, p2);
2810 Записывает в p1 значение tmp.val[0]
2811 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794449"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2815 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet16uc & p1,Packet16uc & p2)
```

AST · строки 2815–2819

```
2816 Объявляет — const uint8x16x2_t tmp = vzipq_u8(p1, p2);
2817 Записывает в p1 значение tmp.val[0]
2818 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794450"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2822 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet2i & p1,Packet2i & p2)
```

AST · строки 2822–2826

```
2823 Объявляет — const int32x2x2_t tmp = vzip_s32(p1, p2);
2824 Записывает в p1 значение tmp.val[0]
2825 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794451"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2829 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet4i & p1,Packet4i & p2)
```

AST · строки 2829–2833

```
2830 Объявляет — const int32x4x2_t tmp = vzipq_s32(p1, p2);
2831 Записывает в p1 значение tmp.val[0]
2832 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794452"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2836 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet2ui & p1,Packet2ui & p2)
```

AST · строки 2836–2840

```
2837 Объявляет — const uint32x2x2_t tmp = vzip_u32(p1, p2);
2838 Записывает в p1 значение tmp.val[0]
2839 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794453"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2843 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet4ui & p1,Packet4ui & p2)
```

AST · строки 2843–2847

```
2844 Объявляет — const uint32x4x2_t tmp = vzipq_u32(p1, p2);
2845 Записывает в p1 значение tmp.val[0]
2846 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794454"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2850 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet4s & p1,Packet4s & p2)
```

AST · строки 2850–2854

```
2851 Объявляет — const int16x4x2_t tmp = vzip_s16(p1, p2);
2852 Записывает в p1 значение tmp.val[0]
2853 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794455"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2857 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet8s & p1,Packet8s & p2)
```

AST · строки 2857–2861

```
2858 Объявляет — const int16x8x2_t tmp = vzipq_s16(p1, p2);
2859 Записывает в p1 значение tmp.val[0]
2860 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794456"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2864 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet4us & p1,Packet4us & p2)
```

AST · строки 2864–2868

```
2865 Объявляет — const uint16x4x2_t tmp = vzip_u16(p1, p2);
2866 Записывает в p1 значение tmp.val[0]
2867 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794457"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2871 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet8us & p1,Packet8us & p2)
```

AST · строки 2871–2875

```
2872 Объявляет — const uint16x8x2_t tmp = vzipq_u16(p1, p2);
2873 Записывает в p1 значение tmp.val[0]
2874 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794458"></a>

## Eigen::internal::detail::ptranspose_impl

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2878 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::ptranspose_impl(PacketBlock<Packet,2> & kernel)
```

Передаёт управление zip_in_place с аргументами kernel.packet[0], kernel.packet[1]. Сам вызов записан как отдельная инструкция.

AST · строки 2878–2880

```
2879 Вызывает zip_in_place(kernel.packet[0], kernel.packet[1])
```

<a id="sym-1794459"></a>

## Eigen::internal::detail::ptranspose_impl

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2883 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::ptranspose_impl(PacketBlock<Packet,4> & kernel)
```

AST · строки 2883–2888

```
2884 Вызывает zip_in_place(kernel.packet[0], kernel.packet[2])
2885 Вызывает zip_in_place(kernel.packet[1], kernel.packet[3])
2886 Вызывает zip_in_place(kernel.packet[0], kernel.packet[1])
2887 Вызывает zip_in_place(kernel.packet[2], kernel.packet[3])
```

<a id="sym-1794460"></a>

## Eigen::internal::detail::ptranspose_impl

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2891 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::ptranspose_impl(PacketBlock<Packet,8> & kernel)
```

AST · строки 2891–2906

```
2892 Вызывает zip_in_place(kernel.packet[0], kernel.packet[4])
2893 Вызывает zip_in_place(kernel.packet[1], kernel.packet[5])
2894 Вызывает zip_in_place(kernel.packet[2], kernel.packet[6])
2895 Вызывает zip_in_place(kernel.packet[3], kernel.packet[7])
2897 Вызывает zip_in_place(kernel.packet[0], kernel.packet[2])
2898 Вызывает zip_in_place(kernel.packet[1], kernel.packet[3])
2899 Вызывает zip_in_place(kernel.packet[4], kernel.packet[6])
2900 Вызывает zip_in_place(kernel.packet[5], kernel.packet[7])
2902 Вызывает zip_in_place(kernel.packet[0], kernel.packet[1])
2903 Вызывает zip_in_place(kernel.packet[2], kernel.packet[3])
2904 Вызывает zip_in_place(kernel.packet[4], kernel.packet[5])
2905 Вызывает zip_in_place(kernel.packet[6], kernel.packet[7])
```

<a id="sym-1794461"></a>

## Eigen::internal::detail::ptranspose_impl

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2909 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::ptranspose_impl(PacketBlock<Packet,16> & kernel)
```

AST с фрагментами · строки 2909–2923

```
2910 Объявляет — EIGEN_UNROLL_LOOP for (int i=0;
2911 Операция — i<4
2911 Фрагмент с неоднозначным синтаксисом — ++i)
2912 Объявляет — const int m = (1 << i);
2913 Объявляет — EIGEN_UNROLL_LOOP for (int j=0;
2914 Операция — j<m
2914 Фрагмент с неоднозначным синтаксисом — ++j)
2915 Объявляет — const int n = (1 << (3-i));
2916 Объявляет — EIGEN_UNROLL_LOOP for (int k=0;
2917 Операция — k<n
2917 Фрагмент с неоднозначным синтаксисом — ++k)
2918 Объявляет — const int idx = 2*j*n+k;
2919 Вызывает zip_in_place(kernel.packet[idx], kernel.packet[idx + n])
```

<a id="sym-1794462"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2927 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet2f,2> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2927–2929

```
2928 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794463"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2930 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet4f,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2930–2932

```
2931 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794464"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2934 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet4c,4> & kernel)
```

AST · строки 2934–2946

```
2936 Объявляет — const int8x8_t a = vreinterpret_s8_s32(vset_lane_s32(kernel.packet[2], vdup_n_s32(kernel.packet[0]), 1));
2937 Объявляет — const int8x8_t b = vreinterpret_s8_s32(vset_lane_s32(kernel.packet[3], vdup_n_s32(kernel.packet[1]), 1));
2939 Объявляет — const int8x8x2_t zip8 = vzip_s8(a,b);
2940 Объявляет — const int16x4x2_t zip16 = vzip_s16(vreinterpret_s16_s8(zip8.val[0]), vreinterpret_s16_s8(zip8.val[1]));
2942 Записывает в kernel.packet[0] значение vget_lane_s32(vreinterpret_s32_s16(zip16.val[0]), 0)
2943 Записывает в kernel.packet[1] значение vget_lane_s32(vreinterpret_s32_s16(zip16.val[0]), 1)
2944 Записывает в kernel.packet[2] значение vget_lane_s32(vreinterpret_s32_s16(zip16.val[1]), 0)
2945 Записывает в kernel.packet[3] значение vget_lane_s32(vreinterpret_s32_s16(zip16.val[1]), 1)
```

<a id="sym-1794465"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2947 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8c,8> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2947–2949

```
2948 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794466"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2950 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8c,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2950–2952

```
2951 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794467"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2953 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet16c,16> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2953–2955

```
2954 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794468"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2956 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet16c,8> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2956–2958

```
2957 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794469"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2959 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet16c,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2959–2961

```
2960 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794470"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2963 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet4uc,4> & kernel)
```

AST · строки 2963–2975

```
2965 Объявляет — const uint8x8_t a = vreinterpret_u8_u32(vset_lane_u32(kernel.packet[2], vdup_n_u32(kernel.packet[0]), 1));
2966 Объявляет — const uint8x8_t b = vreinterpret_u8_u32(vset_lane_u32(kernel.packet[3], vdup_n_u32(kernel.packet[1]), 1));
2968 Объявляет — const uint8x8x2_t zip8 = vzip_u8(a,b);
2969 Объявляет — const uint16x4x2_t zip16 = vzip_u16(vreinterpret_u16_u8(zip8.val[0]), vreinterpret_u16_u8(zip8.val[1]));
2971 Записывает в kernel.packet[0] значение vget_lane_u32(vreinterpret_u32_u16(zip16.val[0]), 0)
2972 Записывает в kernel.packet[1] значение vget_lane_u32(vreinterpret_u32_u16(zip16.val[0]), 1)
2973 Записывает в kernel.packet[2] значение vget_lane_u32(vreinterpret_u32_u16(zip16.val[1]), 0)
2974 Записывает в kernel.packet[3] значение vget_lane_u32(vreinterpret_u32_u16(zip16.val[1]), 1)
```

<a id="sym-1794471"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2976 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8uc,8> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2976–2978

```
2977 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794472"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2979 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8uc,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2979–2981

```
2980 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794473"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2982 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet16uc,16> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2982–2984

```
2983 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794474"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2985 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet16uc,8> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2985–2987

```
2986 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794475"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2988 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet16uc,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2988–2990

```
2989 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794476"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2992 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet4s,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2992–2994

```
2993 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794477"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2995 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8s,8> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2995–2997

```
2996 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794478"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 2998 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8s,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 2998–3000

```
2999 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794479"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3002 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet4us,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 3002–3004

```
3003 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794480"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3005 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8us,8> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 3005–3007

```
3006 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794481"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3008 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8us,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 3008–3010

```
3009 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794482"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3012 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet2i,2> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 3012–3014

```
3013 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794483"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3015 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet4i,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 3015–3017

```
3016 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794484"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3018 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet2ui,2> & kernel)
```

Передаёт управление detail::zip_in_place с аргументами kernel.packet[0], kernel.packet[1]. Сам вызов записан как отдельная инструкция.

AST · строки 3018–3020

```
3019 Вызывает detail::zip_in_place(kernel.packet[0], kernel.packet[1])
```

<a id="sym-1794485"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3021 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet4ui,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 3021–3023

```
3022 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794486"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3026 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet2l,2> & kernel)
```

AST · строки 3026–3041

```
3028 Ветка препроцессора — #if EIGEN_ARCH_ARM64
3029   Объявляет — const int64x2_t tmp1 = vzip1q_s64(kernel.packet[0], kernel.packet[1]);
3030   Записывает в kernel.packet[1] значение vzip2q_s64(kernel.packet[0], kernel.packet[1])
3031   Записывает в kernel.packet[0] значение tmp1
3032   Ветка препроцессора — #else
3033     Объявляет — const int64x1_t tmp[2][2] = { { vget_low_s64(kernel.packet[0]), vget_high_s64(kernel.packet[0]) }, { vget_low_s64(kernel.packet[1]), vget_high_s64(kernel.packet[1]) } };
3038     Записывает в kernel.packet[0] значение vcombine_s64(tmp[0][0], tmp[1][0])
3039     Записывает в kernel.packet[1] значение vcombine_s64(tmp[0][1], tmp[1][1])
```

<a id="sym-1794487"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3043 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet2ul,2> & kernel)
```

AST · строки 3043–3058

```
3045 Ветка препроцессора — #if EIGEN_ARCH_ARM64
3046   Объявляет — const uint64x2_t tmp1 = vzip1q_u64(kernel.packet[0], kernel.packet[1]);
3047   Записывает в kernel.packet[1] значение vzip2q_u64(kernel.packet[0], kernel.packet[1])
3048   Записывает в kernel.packet[0] значение tmp1
3049   Ветка препроцессора — #else
3050     Объявляет — const uint64x1_t tmp[2][2] = { { vget_low_u64(kernel.packet[0]), vget_high_u64(kernel.packet[0]) }, { vget_low_u64(kernel.packet[1]), vget_high_u64(kernel.packet[1]) } };
3055     Записывает в kernel.packet[0] значение vcombine_u64(tmp[0][0], tmp[1][0])
3056     Записывает в kernel.packet[1] значение vcombine_u64(tmp[0][1], tmp[1][1])
```

<a id="sym-1794488"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3060 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2f Eigen::internal::pselect(const Packet2f & mask,const Packet2f & a,const Packet2f & b)
```

AST · строки 3060–3061

```
3061 Возвращает vbsl_f32(vreinterpret_u32_f32(mask), a, b)
```

<a id="sym-1794489"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3062 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4f Eigen::internal::pselect(const Packet4f & mask,const Packet4f & a,const Packet4f & b)
```

AST · строки 3062–3063

```
3063 Возвращает vbslq_f32(vreinterpretq_u32_f32(mask), a, b)
```

<a id="sym-1794490"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3064 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8c Eigen::internal::pselect(const Packet8c & mask,const Packet8c & a,const Packet8c & b)
```

AST · строки 3064–3065

```
3065 Возвращает vbsl_s8(vreinterpret_u8_s8(mask), a, b)
```

<a id="sym-1794491"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3066 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet16c Eigen::internal::pselect(const Packet16c & mask,const Packet16c & a,const Packet16c & b)
```

AST · строки 3066–3067

```
3067 Возвращает vbslq_s8(vreinterpretq_u8_s8(mask), a, b)
```

<a id="sym-1794492"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3068 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pselect(const Packet8uc & mask,const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vbsl_u8 с аргументами mask, a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3068–3069

```
3069 Возвращает vbsl_u8(mask, a, b)
```

<a id="sym-1794493"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3070 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pselect(const Packet16uc & mask,const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vbslq_u8 с аргументами mask, a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3070–3071

```
3071 Возвращает vbslq_u8(mask, a, b)
```

<a id="sym-1794494"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3072 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4s Eigen::internal::pselect(const Packet4s & mask,const Packet4s & a,const Packet4s & b)
```

AST · строки 3072–3073

```
3073 Возвращает vbsl_s16(vreinterpret_u16_s16(mask), a, b)
```

<a id="sym-1794495"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3074 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8s Eigen::internal::pselect(const Packet8s & mask,const Packet8s & a,const Packet8s & b)
```

AST · строки 3074–3075

```
3075 Возвращает vbslq_s16(vreinterpretq_u16_s16(mask), a, b)
```

<a id="sym-1794496"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3076 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4us Eigen::internal::pselect(const Packet4us & mask,const Packet4us & a,const Packet4us & b)
```

Возвращает результат vbsl_u16 с аргументами mask, a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3076–3077

```
3077 Возвращает vbsl_u16(mask, a, b)
```

<a id="sym-1794497"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3078 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8us Eigen::internal::pselect(const Packet8us & mask,const Packet8us & a,const Packet8us & b)
```

Возвращает результат vbslq_u16 с аргументами mask, a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3078–3079

```
3079 Возвращает vbslq_u16(mask, a, b)
```

<a id="sym-1794498"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3080 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2i Eigen::internal::pselect(const Packet2i & mask,const Packet2i & a,const Packet2i & b)
```

AST · строки 3080–3081

```
3081 Возвращает vbsl_s32(vreinterpret_u32_s32(mask), a, b)
```

<a id="sym-1794499"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3082 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4i Eigen::internal::pselect(const Packet4i & mask,const Packet4i & a,const Packet4i & b)
```

AST · строки 3082–3083

```
3083 Возвращает vbslq_s32(vreinterpretq_u32_s32(mask), a, b)
```

<a id="sym-1794500"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3084 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pselect(const Packet2ui & mask,const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vbsl_u32 с аргументами mask, a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3084–3085

```
3085 Возвращает vbsl_u32(mask, a, b)
```

<a id="sym-1794501"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3086 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pselect(const Packet4ui & mask,const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vbslq_u32 с аргументами mask, a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3086–3087

```
3087 Возвращает vbslq_u32(mask, a, b)
```

<a id="sym-1794502"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3088 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2l Eigen::internal::pselect(const Packet2l & mask,const Packet2l & a,const Packet2l & b)
```

AST · строки 3088–3089

```
3089 Возвращает vbslq_s64(vreinterpretq_u64_s64(mask), a, b)
```

<a id="sym-1794503"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3090 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pselect(const Packet2ul & mask,const Packet2ul & a,const Packet2ul & b)
```

Возвращает результат vbslq_u64 с аргументами mask, a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3090–3091

```
3091 Возвращает vbslq_u64(mask, a, b)
```

<a id="sym-1794504"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3095 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::print(const Packet2f & a)
```

Возвращает результат vrndn_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3095–3096

```
3096 Возвращает vrndn_f32(a)
```

<a id="sym-1794505"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3098 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::print(const Packet4f & a)
```

Возвращает результат vrndnq_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3098–3099

```
3099 Возвращает vrndnq_f32(a)
```

<a id="sym-1794506"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3101 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pfloor(const Packet2f & a)
```

Возвращает результат vrndm_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3101–3102

```
3102 Возвращает vrndm_f32(a)
```

<a id="sym-1794507"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3104 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pfloor(const Packet4f & a)
```

Возвращает результат vrndmq_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3104–3105

```
3105 Возвращает vrndmq_f32(a)
```

<a id="sym-1794508"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3107 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pceil(const Packet2f & a)
```

Возвращает результат vrndp_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3107–3108

```
3108 Возвращает vrndp_f32(a)
```

<a id="sym-1794509"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3110 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pceil(const Packet4f & a)
```

Возвращает результат vrndpq_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3110–3111

```
3111 Возвращает vrndpq_f32(a)
```

<a id="sym-1794510"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3115 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::print(const Packet4f & a)
```

AST · строки 3115–3127

```
3117 Объявляет — const Packet4f limit = pset1<Packet4f>(static_cast<float>(1<<23));
3118 Объявляет — const Packet4f abs_a = pabs(a);
3119 Объявляет — Packet4f r = padd(abs_a, limit);
3121 Вызывает EIGEN_OPTIMIZATION_BARRIER(r)
3122 Записывает в r значение psub(r, limit)
3124 Записывает в r значение pselect(pcmp_lt(abs_a, limit), pselect(pcmp_lt(a, pzero(a)), pnegate(r), r), a)
3126 Возвращает r
```

<a id="sym-1794511"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3129 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::print(const Packet2f & a)
```

AST · строки 3129–3141

```
3131 Объявляет — const Packet2f limit = pset1<Packet2f>(static_cast<float>(1<<23));
3132 Объявляет — const Packet2f abs_a = pabs(a);
3133 Объявляет — Packet2f r = padd(abs_a, limit);
3135 Вызывает EIGEN_OPTIMIZATION_BARRIER(r)
3136 Записывает в r значение psub(r, limit)
3138 Записывает в r значение pselect(pcmp_lt(abs_a, limit), pselect(pcmp_lt(a, pzero(a)), pnegate(r), r), a)
3140 Возвращает r
```

<a id="sym-1794512"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3143 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pfloor(const Packet4f & a)
```

Границы Ctags · строки 3143–3151

```
3145 Объявляет — const Packet4f cst_1 = pset1<Packet4f>(1.0f);
3146 Объявляет — Packet4f tmp = print<Packet4f>(a);
3148 Объявляет — Packet4f mask = pcmp_lt(a, tmp);
3149 Записывает в mask значение pand(mask, cst_1)
3150 Возвращает psub(tmp, mask)
```

<a id="sym-1794513"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3153 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pfloor(const Packet2f & a)
```

Границы Ctags · строки 3153–3161

```
3155 Объявляет — const Packet2f cst_1 = pset1<Packet2f>(1.0f);
3156 Объявляет — Packet2f tmp = print<Packet2f>(a);
3158 Объявляет — Packet2f mask = pcmp_lt(a, tmp);
3159 Записывает в mask значение pand(mask, cst_1)
3160 Возвращает psub(tmp, mask)
```

<a id="sym-1794514"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3163 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pceil(const Packet4f & a)
```

Границы Ctags · строки 3163–3171

```
3165 Объявляет — const Packet4f cst_1 = pset1<Packet4f>(1.0f);
3166 Объявляет — Packet4f tmp = print<Packet4f>(a);
3168 Объявляет — Packet4f mask = pcmp_lt(tmp, a);
3169 Записывает в mask значение pand(mask, cst_1)
3170 Возвращает padd(tmp, mask)
```

<a id="sym-1794515"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3173 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pceil(const Packet2f & a)
```

Границы Ctags · строки 3173–3181

```
3175 Объявляет — const Packet2f cst_1 = pset1<Packet2f>(1.0);
3176 Объявляет — Packet2f tmp = print<Packet2f>(a);
3178 Объявляет — Packet2f mask = pcmp_lt(tmp, a);
3179 Записывает в mask значение pand(mask, cst_1)
3180 Возвращает padd(tmp, mask)
```

<a id="sym-1794516"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3191 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::psqrt(const Packet4uc & a)
```

AST · строки 3191–3202

```
3192 Объявляет — uint8x8_t x = vreinterpret_u8_u32(vdup_n_u32(a));
3193 Объявляет — uint8x8_t res = vdup_n_u8(0);
3194 Объявляет — uint8x8_t add = vdup_n_u8(0x8);
3195 Цикл — for (int i = 0; i < 4; i++)
3197   Объявляет — const uint8x8_t temp = vorr_u8(res, add);
3198   Записывает в res значение vbsl_u8(vcge_u8(x, vmul_u8(temp, temp)), temp, res)
3199   Записывает в add значение vshr_n_u8(add, 1)
3201 Возвращает vget_lane_u32(vreinterpret_u32_u8(res), 0)
```

<a id="sym-1794517"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3204 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::psqrt(const Packet8uc & a)
```

AST · строки 3204–3214

```
3205 Объявляет — uint8x8_t res = vdup_n_u8(0);
3206 Объявляет — uint8x8_t add = vdup_n_u8(0x8);
3207 Цикл — for (int i = 0; i < 4; i++)
3209   Объявляет — const uint8x8_t temp = vorr_u8(res, add);
3210   Записывает в res значение vbsl_u8(vcge_u8(a, vmul_u8(temp, temp)), temp, res)
3211   Записывает в add значение vshr_n_u8(add, 1)
3213 Возвращает res
```

<a id="sym-1794518"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3216 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::psqrt(const Packet16uc & a)
```

AST · строки 3216–3226

```
3217 Объявляет — uint8x16_t res = vdupq_n_u8(0);
3218 Объявляет — uint8x16_t add = vdupq_n_u8(0x8);
3219 Цикл — for (int i = 0; i < 4; i++)
3221   Объявляет — const uint8x16_t temp = vorrq_u8(res, add);
3222   Записывает в res значение vbslq_u8(vcgeq_u8(a, vmulq_u8(temp, temp)), temp, res)
3223   Записывает в add значение vshrq_n_u8(add, 1)
3225 Возвращает res
```

<a id="sym-1794519"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3228 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::psqrt(const Packet4us & a)
```

AST · строки 3228–3238

```
3229 Объявляет — uint16x4_t res = vdup_n_u16(0);
3230 Объявляет — uint16x4_t add = vdup_n_u16(0x80);
3231 Цикл — for (int i = 0; i < 8; i++)
3233   Объявляет — const uint16x4_t temp = vorr_u16(res, add);
3234   Записывает в res значение vbsl_u16(vcge_u16(a, vmul_u16(temp, temp)), temp, res)
3235   Записывает в add значение vshr_n_u16(add, 1)
3237 Возвращает res
```

<a id="sym-1794520"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3240 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::psqrt(const Packet8us & a)
```

AST · строки 3240–3250

```
3241 Объявляет — uint16x8_t res = vdupq_n_u16(0);
3242 Объявляет — uint16x8_t add = vdupq_n_u16(0x80);
3243 Цикл — for (int i = 0; i < 8; i++)
3245   Объявляет — const uint16x8_t temp = vorrq_u16(res, add);
3246   Записывает в res значение vbslq_u16(vcgeq_u16(a, vmulq_u16(temp, temp)), temp, res)
3247   Записывает в add значение vshrq_n_u16(add, 1)
3249 Возвращает res
```

<a id="sym-1794521"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3252 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::psqrt(const Packet2ui & a)
```

AST · строки 3252–3262

```
3253 Объявляет — uint32x2_t res = vdup_n_u32(0);
3254 Объявляет — uint32x2_t add = vdup_n_u32(0x8000);
3255 Цикл — for (int i = 0; i < 16; i++)
3257   Объявляет — const uint32x2_t temp = vorr_u32(res, add);
3258   Записывает в res значение vbsl_u32(vcge_u32(a, vmul_u32(temp, temp)), temp, res)
3259   Записывает в add значение vshr_n_u32(add, 1)
3261 Возвращает res
```

<a id="sym-1794522"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3264 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::psqrt(const Packet4ui & a)
```

AST · строки 3264–3274

```
3265 Объявляет — uint32x4_t res = vdupq_n_u32(0);
3266 Объявляет — uint32x4_t add = vdupq_n_u32(0x8000);
3267 Цикл — for (int i = 0; i < 16; i++)
3269   Объявляет — const uint32x4_t temp = vorrq_u32(res, add);
3270   Записывает в res значение vbslq_u32(vcgeq_u32(a, vmulq_u32(temp, temp)), temp, res)
3271   Записывает в add значение vshrq_n_u32(add, 1)
3273 Возвращает res
```

<a id="sym-1794523"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3276 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::prsqrt(const Packet4f & a)
```

AST · строки 3276–3284

```
3278 Объявляет — Packet4f x = vrsqrteq_f32(a);
3280 Записывает в x значение vmulq_f32(vrsqrtsq_f32(vmulq_f32(a, x), x), x)
3281 Записывает в x значение vmulq_f32(vrsqrtsq_f32(vmulq_f32(a, x), x), x)
3282 Объявляет — const Packet4f infinity = pset1<Packet4f>(NumTraits<float>::infinity());
3283 Возвращает pselect(pcmp_eq(a, pzero(a)), infinity, x)
```

<a id="sym-1794524"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3286 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::prsqrt(const Packet2f & a)
```

AST · строки 3286–3294

```
3288 Объявляет — Packet2f x = vrsqrte_f32(a);
3290 Записывает в x значение vmul_f32(vrsqrts_f32(vmul_f32(a, x), x), x)
3291 Записывает в x значение vmul_f32(vrsqrts_f32(vmul_f32(a, x), x), x)
3292 Объявляет — const Packet2f infinity = pset1<Packet2f>(NumTraits<float>::infinity());
3293 Возвращает pselect(pcmp_eq(a, pzero(a)), infinity, x)
```

<a id="sym-1794525"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3298 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::psqrt(const Packet4f & _x)
```

Возвращает результат vsqrtq_f32 с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3298–3298

```
3298 Возвращает vsqrtq_f32(_x)
```

<a id="sym-1794526"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3299 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::psqrt(const Packet2f & _x)
```

Возвращает результат vsqrt_f32 с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3299–3299

```
3299 Возвращает vsqrt_f32(_x)
```

<a id="sym-1794527"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3301 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::psqrt(const Packet4f & a)
```

AST · строки 3301–3305

```
3302 Объявляет — const Packet4f infinity = pset1<Packet4f>(NumTraits<float>::infinity());
3303 Объявляет — const Packet4f is_zero_or_inf = por(pcmp_eq(a, pzero(a)), pcmp_eq(a, infinity));
3304 Возвращает pselect(is_zero_or_inf, a, pmul(a, prsqrt(a)))
```

<a id="sym-1794528"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3306 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::psqrt(const Packet2f & a)
```

AST · строки 3306–3310

```
3307 Объявляет — const Packet2f infinity = pset1<Packet2f>(NumTraits<float>::infinity());
3308 Объявляет — const Packet2f is_zero_or_inf = por(pcmp_eq(a, pzero(a)), pcmp_eq(a, infinity));
3309 Возвращает pselect(is_zero_or_inf, a, pmul(a, prsqrt(a)))
```

<a id="sym-1794529"></a>

## Eigen::internal::detail::zip_in_place

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3380 · function

```
EIGEN_ALWAYS_INLINE void Eigen::internal::detail::zip_in_place(Packet4bf & p1,Packet4bf & p2)
```

AST · строки 3380–3384

```
3381 Объявляет — const uint16x4x2_t tmp = vzip_u16(p1, p2);
3382 Записывает в p1 значение tmp.val[0]
3383 Записывает в p2 значение tmp.val[1]
```

<a id="sym-1794530"></a>

## Eigen::internal::F32ToBf16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3387 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::F32ToBf16(const Packet4f & p)
```

AST · строки 3387–3412

```
3391 Объявляет — Packet4ui input = reinterpret_cast<Packet4ui>(p);
3394 Объявляет — Packet4ui lsb = vandq_u32(vshrq_n_u32(input, 16), vdupq_n_u32(1));
3397 Объявляет — Packet4ui rounding_bias = vaddq_u32(lsb, vdupq_n_u32(0x7fff));
3400 Записывает в input значение vaddq_u32(input, rounding_bias)
3403 Записывает в input значение vshrq_n_u32(input, 16)
3406 Объявляет — const Packet4ui bf16_nan = vdupq_n_u32(0x7fc0);
3407 Объявляет — const Packet4ui mask = vceqq_f32(p, p);
3408 Записывает в input значение vbslq_u32(mask, input, bf16_nan)
3411 Возвращает vmovn_u32(input)
```

<a id="sym-1794531"></a>

## Eigen::internal::Bf16ToF32

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3414 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::Bf16ToF32(const Packet4bf & p)
```

AST · строки 3414–3417

```
3416 Возвращает reinterpret_cast<Packet4f>(vshlq_n_u32(vmovl_u16(p), 16))
```

<a id="sym-1794532"></a>

## Eigen::internal::F32MaskToBf16Mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3419 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::F32MaskToBf16Mask(const Packet4f & p)
```

AST · строки 3419–3421

```
3420 Возвращает vmovn_u32(vreinterpretq_u32_f32(p))
```

<a id="sym-1794533"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3423 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pset1(const bfloat16 & from)
```

Границы Ctags · строки 3423–3425

```
3424 Возвращает pset1<Packet4us>(from.value)
```

<a id="sym-1794534"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3427 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::pfirst(const Packet4bf & from)
```

Границы Ctags · строки 3427–3429

```
3428 Возвращает bfloat16_impl::raw_uint16_to_bfloat16(static_cast<uint16_t>(pfirst<Packet4us>(from)))
```

<a id="sym-1794535"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3431 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pload(const bfloat16 * from)
```

Границы Ctags · строки 3431–3434

```
3433 Возвращает pload<Packet4us>(reinterpret_cast<const uint16_t*>(from))
```

<a id="sym-1794536"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3436 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::ploadu(const bfloat16 * from)
```

Границы Ctags · строки 3436–3439

```
3438 Возвращает ploadu<Packet4us>(reinterpret_cast<const uint16_t*>(from))
```

<a id="sym-1794537"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3441 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(bfloat16 * to,const Packet4bf & from)
```

AST · строки 3441–3444

```
3443 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1_u16(reinterpret_cast<uint16_t*>(to), from);
```

<a id="sym-1794538"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3446 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(bfloat16 * to,const Packet4bf & from)
```

AST · строки 3446–3449

```
3448 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1_u16(reinterpret_cast<uint16_t*>(to), from);
```

<a id="sym-1794539"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3451 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::ploaddup(const bfloat16 * from)
```

Границы Ctags · строки 3451–3454

```
3453 Возвращает ploaddup<Packet4us>(reinterpret_cast<const uint16_t*>(from))
```

<a id="sym-1794540"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3456 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pabs(const Packet4bf & a)
```

AST · строки 3456–3458

```
3457 Возвращает F32ToBf16(pabs<Packet4f>(Bf16ToF32(a)))
```

<a id="sym-1794541"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3460 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pmin(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3460–3464

```
3463 Возвращает F32ToBf16(pmin<PropagateNumbers, Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794542"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3465 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pmin(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3465–3469

```
3468 Возвращает F32ToBf16(pmin<PropagateNaN, Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794543"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3471 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pmin(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3471–3475

```
3474 Возвращает F32ToBf16(pmin<Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794544"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3477 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pmax(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3477–3481

```
3480 Возвращает F32ToBf16(pmax<PropagateNumbers, Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794545"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3482 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pmax(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3482–3486

```
3485 Возвращает F32ToBf16(pmax<PropagateNaN, Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794546"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3488 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pmax(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3488–3492

```
3491 Возвращает F32ToBf16(pmax<Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794547"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3494 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::plset(const bfloat16 & a)
```

Границы Ctags · строки 3494–3497

```
3496 Возвращает F32ToBf16(plset<Packet4f>(static_cast<float>(a)))
```

<a id="sym-1794548"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3499 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::por(const Packet4bf & a,const Packet4bf & b)
```

AST · строки 3499–3501

```
3500 Возвращает por<Packet4us>(a, b)
```

<a id="sym-1794549"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3503 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pxor(const Packet4bf & a,const Packet4bf & b)
```

AST · строки 3503–3505

```
3504 Возвращает pxor<Packet4us>(a, b)
```

<a id="sym-1794550"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3507 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pand(const Packet4bf & a,const Packet4bf & b)
```

AST · строки 3507–3509

```
3508 Возвращает pand<Packet4us>(a, b)
```

<a id="sym-1794551"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3511 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pandnot(const Packet4bf & a,const Packet4bf & b)
```

AST · строки 3511–3513

```
3512 Возвращает pandnot<Packet4us>(a, b)
```

<a id="sym-1794552"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3515 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pselect(const Packet4bf & mask,const Packet4bf & a,const Packet4bf & b)
```

AST · строки 3515–3519

```
3518 Возвращает pselect<Packet4us>(mask, a, b)
```

<a id="sym-1794553"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3521 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::print(const Packet4bf & a)
```

Границы Ctags · строки 3521–3524

```
3523 Возвращает F32ToBf16(print<Packet4f>(Bf16ToF32(a)))
```

<a id="sym-1794554"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3526 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pfloor(const Packet4bf & a)
```

Границы Ctags · строки 3526–3529

```
3528 Возвращает F32ToBf16(pfloor<Packet4f>(Bf16ToF32(a)))
```

<a id="sym-1794555"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3531 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pceil(const Packet4bf & a)
```

Границы Ctags · строки 3531–3534

```
3533 Возвращает F32ToBf16(pceil<Packet4f>(Bf16ToF32(a)))
```

<a id="sym-1794556"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3536 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pconj(const Packet4bf & a)
```

AST · строки 3536–3536

```
3536 Возвращает a
```

<a id="sym-1794557"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3538 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::padd(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3538–3540

```
3539 Возвращает F32ToBf16(padd<Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794558"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3542 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::psub(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3542–3544

```
3543 Возвращает F32ToBf16(psub<Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794559"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3546 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pmul(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3546–3548

```
3547 Возвращает F32ToBf16(pmul<Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794560"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3550 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pdiv(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3550–3552

```
3551 Возвращает F32ToBf16(pdiv<Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794561"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3555 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pgather(const bfloat16 * from,Index stride)
```

Границы Ctags · строки 3555–3558

```
3557 Возвращает pgather<uint16_t, Packet4us>(reinterpret_cast<const uint16_t*>(from), stride)
```

<a id="sym-1794562"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3561 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pscatter(bfloat16 * to,const Packet4bf & from,Index stride)
```

AST · строки 3561–3564

```
3563 Вызывает pscatter<uint16_t, Packet4us>(reinterpret_cast<uint16_t*>(to), from, stride)
```

<a id="sym-1794563"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3566 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux(const Packet4bf & a)
```

Границы Ctags · строки 3566–3569

```
3568 Возвращает static_cast<bfloat16>(predux<Packet4f>(Bf16ToF32(a)))
```

<a id="sym-1794564"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3571 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_max(const Packet4bf & a)
```

AST · строки 3571–3574

```
3573 Возвращает static_cast<bfloat16>(predux_max<Packet4f>(Bf16ToF32(a)))
```

<a id="sym-1794565"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3576 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_min(const Packet4bf & a)
```

AST · строки 3576–3579

```
3578 Возвращает static_cast<bfloat16>(predux_min<Packet4f>(Bf16ToF32(a)))
```

<a id="sym-1794566"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3581 · function

```
EIGEN_STRONG_INLINE bfloat16 Eigen::internal::predux_mul(const Packet4bf & a)
```

AST · строки 3581–3584

```
3583 Возвращает static_cast<bfloat16>(predux_mul<Packet4f>(Bf16ToF32(a)))
```

<a id="sym-1794567"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3586 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::preverse(const Packet4bf & a)
```

Границы Ctags · строки 3586–3589

```
3588 Возвращает preverse<Packet4us>(a)
```

<a id="sym-1794568"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3591 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet4bf,4> & kernel)
```

Передаёт управление detail::ptranspose_impl с аргументами kernel. Сам вызов записан как отдельная инструкция.

AST · строки 3591–3594

```
3593 Вызывает detail::ptranspose_impl(kernel)
```

<a id="sym-1794569"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3596 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pabsdiff(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3596–3599

```
3598 Возвращает F32ToBf16(pabsdiff<Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794570"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3601 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pcmp_eq(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3601–3604

```
3603 Возвращает F32MaskToBf16Mask(pcmp_eq<Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794571"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3606 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pcmp_lt(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3606–3609

```
3608 Возвращает F32MaskToBf16Mask(pcmp_lt<Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794572"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3611 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pcmp_lt_or_nan(const Packet4bf & a,const Packet4bf & b)
```

AST · строки 3611–3614

```
3613 Возвращает F32MaskToBf16Mask(pcmp_lt_or_nan<Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794573"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3616 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pcmp_le(const Packet4bf & a,const Packet4bf & b)
```

Границы Ctags · строки 3616–3619

```
3618 Возвращает F32MaskToBf16Mask(pcmp_le<Packet4f>(Bf16ToF32(a), Bf16ToF32(b)))
```

<a id="sym-1794574"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3621 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pnegate(const Packet4bf & a)
```

Границы Ctags · строки 3621–3624

```
3623 Возвращает pxor<Packet4us>(a, pset1<Packet4us>(static_cast<uint16_t>(0x8000)))
```

<a id="sym-1794575"></a>

## Eigen::internal::vreinterpretq_u64_f64

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3645 · function

```
uint64x2_t Eigen::internal::vreinterpretq_u64_f64(T a)
```

AST · строки 3645–3645

```
3645 Возвращает (uint64x2_t) a
```

<a id="sym-1794576"></a>

## Eigen::internal::vreinterpretq_f64_u64

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3647 · function

```
float64x2_t Eigen::internal::vreinterpretq_f64_u64(T a)
```

AST · строки 3647–3647

```
3647 Возвращает (float64x2_t) a
```

<a id="sym-1794577"></a>

## Eigen::internal::shuffle

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3655 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::shuffle(const Packet2d & m,const Packet2d & n,int mask)
```

AST · строки 3655–3661

```
3657 Объявляет — const double* a = reinterpret_cast<const double*>(&m);
3658 Объявляет — const double* b = reinterpret_cast<const double*>(&n);
3659 Объявляет — Packet2d res = {*(a + (mask & 1)), *(b + ((mask >> 1) & 1))};
3660 Возвращает res
```

<a id="sym-1794578"></a>

## Eigen::internal::vec2d_swizzle2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3663 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::vec2d_swizzle2(const Packet2d & a,const Packet2d & b,int mask)
```

Возвращает результат shuffle с аргументами a, b, mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3663–3666

```
3665 Возвращает shuffle(a, b, mask)
```

<a id="sym-1794579"></a>

## Eigen::internal::vec2d_unpacklo

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3667 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::vec2d_unpacklo(const Packet2d & a,const Packet2d & b)
```

Возвращает результат shuffle с аргументами a, b, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3667–3670

```
3669 Возвращает shuffle(a, b, 0)
```

<a id="sym-1794580"></a>

## Eigen::internal::vec2d_unpackhi

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3671 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::vec2d_unpackhi(const Packet2d & a,const Packet2d & b)
```

Возвращает результат shuffle с аргументами a, b, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3671–3674

```
3673 Возвращает shuffle(a, b, 3)
```

<a id="sym-1794581"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3736 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pset1(const double & from)
```

Возвращает результат vdupq_n_f64 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3736–3736

```
3736 Возвращает vdupq_n_f64(from)
```

<a id="sym-1794582"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3738 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::plset(const double & a)
```

Границы Ctags · строки 3738–3742

```
3740 Объявляет — const double c[] = {0.0,1.0};
3741 Возвращает vaddq_f64(pset1<Packet2d>(a), vld1q_f64(c))
```

<a id="sym-1794583"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3744 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::padd(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vaddq_f64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3744–3744

```
3744 Возвращает vaddq_f64(a,b)
```

<a id="sym-1794584"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3746 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::psub(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vsubq_f64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3746–3746

```
3746 Возвращает vsubq_f64(a,b)
```

<a id="sym-1794585"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3748 · prototype

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pxor(const Packet2d &,const Packet2d &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792885) · [вариант 2](symbols-1794.md#sym-1793593) · [вариант 3](symbols-1795.md#sym-1794601) · [вариант 4](symbols-1796.md#sym-1795056)

Употребления имени в той же области · [строка 741](symbols-1794.md#sym-1793047)

<a id="sym-1794586"></a>

## Eigen::internal::paddsub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3749 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::paddsub(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 3749–3752

```
3750 Объявляет — const Packet2d mask = {numext::bit_cast<double>(0x8000000000000000ull),0.0};
3751 Возвращает padd(a, pxor(mask, b))
```

<a id="sym-1794587"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3754 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pnegate(const Packet2d & a)
```

Возвращает результат vnegq_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3754–3754

```
3754 Возвращает vnegq_f64(a)
```

<a id="sym-1794588"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3756 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pconj(const Packet2d & a)
```

AST · строки 3756–3756

```
3756 Возвращает a
```

<a id="sym-1794589"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3758 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmul(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vmulq_f64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3758–3758

```
3758 Возвращает vmulq_f64(a,b)
```

<a id="sym-1794590"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3760 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pdiv(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vdivq_f64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3760–3760

```
3760 Возвращает vdivq_f64(a,b)
```

<a id="sym-1794591"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3764 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmadd(const Packet2d & a,const Packet2d & b,const Packet2d & c)
```

Возвращает результат vfmaq_f64 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3764–3765

```
3765 Возвращает vfmaq_f64(c,a,b)
```

<a id="sym-1794592"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3767 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmadd(const Packet2d & a,const Packet2d & b,const Packet2d & c)
```

Возвращает результат vmlaq_f64 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3767–3768

```
3768 Возвращает vmlaq_f64(c,a,b)
```

<a id="sym-1794593"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3771 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmin(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vminq_f64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3771–3771

```
3771 Возвращает vminq_f64(a,b)
```

<a id="sym-1794594"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3775 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmin(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vminnmq_f64 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3775–3775

```
3775 Возвращает vminnmq_f64(a, b)
```

<a id="sym-1794595"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3776 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmax(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vmaxnmq_f64 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3776–3776

```
3776 Возвращает vmaxnmq_f64(a, b)
```

<a id="sym-1794596"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3780 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmin(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 3780–3780

```
3780 Возвращает pmin<Packet2d>(a, b)
```

<a id="sym-1794597"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3782 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmax(const Packet2d & a,const Packet2d & b)
```

Возвращает результат vmaxq_f64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3782–3782

```
3782 Возвращает vmaxq_f64(a,b)
```

<a id="sym-1794598"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3785 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmax(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 3785–3785

```
3785 Возвращает pmax<Packet2d>(a, b)
```

<a id="sym-1794599"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3788 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pand(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 3788–3789

```
3789 Возвращает vreinterpretq_f64_u64(vandq_u64(vreinterpretq_u64_f64(a),vreinterpretq_u64_f64(b)))
```

<a id="sym-1794600"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3791 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::por(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 3791–3792

```
3792 Возвращает vreinterpretq_f64_u64(vorrq_u64(vreinterpretq_u64_f64(a),vreinterpretq_u64_f64(b)))
```

<a id="sym-1794601"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3794 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pxor(const Packet2d & a,const Packet2d & b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_PACKET_MATH_NEON_H
#if EIGEN_ARCH_ARM64 && !EIGEN_APPLE_DOUBLE_NEON_BUG
```

Границы Ctags · строки 3794–3795

```
3795 Возвращает vreinterpretq_f64_u64(veorq_u64(vreinterpretq_u64_f64(a),vreinterpretq_u64_f64(b)))
```

<a id="sym-1794602"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3797 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pandnot(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 3797–3798

```
3798 Возвращает vreinterpretq_f64_u64(vbicq_u64(vreinterpretq_u64_f64(a),vreinterpretq_u64_f64(b)))
```

<a id="sym-1794603"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3800 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_le(const Packet2d & a,const Packet2d & b)
```

AST · строки 3800–3801

```
3801 Возвращает vreinterpretq_f64_u64(vcleq_f64(a,b))
```

<a id="sym-1794604"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3803 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_lt(const Packet2d & a,const Packet2d & b)
```

AST · строки 3803–3804

```
3804 Возвращает vreinterpretq_f64_u64(vcltq_f64(a,b))
```

<a id="sym-1794605"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3806 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_lt_or_nan(const Packet2d & a,const Packet2d & b)
```

AST · строки 3806–3807

```
3807 Возвращает vreinterpretq_f64_u32(vmvnq_u32(vreinterpretq_u32_u64(vcgeq_f64(a,b))))
```

<a id="sym-1794606"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3809 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcmp_eq(const Packet2d & a,const Packet2d & b)
```

AST · строки 3809–3810

```
3810 Возвращает vreinterpretq_f64_u64(vceqq_f64(a,b))
```

<a id="sym-1794607"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3812 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pload(const double * from)
```

Границы Ctags с фрагментами · строки 3812–3813

```
3813 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1q_f64(from);
```

<a id="sym-1794608"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3815 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::ploadu(const double * from)
```

Границы Ctags с фрагментами · строки 3815–3816

```
3816 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1q_f64(from);
```

<a id="sym-1794609"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3818 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::ploaddup(const double * from)
```

Возвращает результат vld1q_dup_f64 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3818–3818

```
3818 Возвращает vld1q_dup_f64(from)
```

<a id="sym-1794610"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3819 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(double * to,const Packet2d & from)
```

AST · строки 3819–3820

```
3820 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1q_f64(to,from);
```

<a id="sym-1794611"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3822 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(double * to,const Packet2d & from)
```

AST · строки 3822–3823

```
3823 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1q_f64(to,from);
```

<a id="sym-1794612"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3825 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2d Eigen::internal::pgather(const double * from,Index stride)
```

Границы Ctags · строки 3825–3831

```
3827 Объявляет — Packet2d res = pset1<Packet2d>(0.0);
3828 Записывает в res значение vld1q_lane_f64(from + 0*stride, res, 0)
3829 Записывает в res значение vld1q_lane_f64(from + 1*stride, res, 1)
3830 Возвращает res
```

<a id="sym-1794613"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3833 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(double * to,const Packet2d & from,Index stride)
```

Границы Ctags · строки 3833–3837

```
3835 Вызывает vst1q_lane_f64(to + stride*0, from, 0)
3836 Вызывает vst1q_lane_f64(to + stride*1, from, 1)
```

<a id="sym-1794614"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3839 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const double * addr)
```

Передаёт управление EIGEN_ARM_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 3839–3839

```
3839 Вызывает EIGEN_ARM_PREFETCH(addr)
```

<a id="sym-1794615"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3842 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::pfirst(const Packet2d & a)
```

Возвращает результат vgetq_lane_f64 с аргументами a,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3842–3842

```
3842 Возвращает vgetq_lane_f64(a,0)
```

<a id="sym-1794616"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3844 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::preverse(const Packet2d & a)
```

AST · строки 3844–3845

```
3845 Возвращает vcombine_f64(vget_high_f64(a), vget_low_f64(a))
```

<a id="sym-1794617"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3847 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pabs(const Packet2d & a)
```

Возвращает результат vabsq_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3847–3847

```
3847 Возвращает vabsq_f64(a)
```

<a id="sym-1794618"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3851 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux(const Packet2d & a)
```

AST · строки 3851–3852

```
3852 Возвращает (vget_low_f64(a) + vget_high_f64(a))[0]
```

<a id="sym-1794619"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3854 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux(const Packet2d & a)
```

AST · строки 3854–3855

```
3855 Возвращает vget_lane_f64(vget_low_f64(a) + vget_high_f64(a), 0)
```

<a id="sym-1794620"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3861 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_mul(const Packet2d & a)
```

AST · строки 3861–3862

```
3862 Возвращает (vget_low_f64(a) * vget_high_f64(a))[0]
```

<a id="sym-1794621"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3864 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_mul(const Packet2d & a)
```

AST · строки 3864–3865

```
3865 Возвращает vget_lane_f64(vget_low_f64(a) * vget_high_f64(a), 0)
```

<a id="sym-1794622"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3869 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_min(const Packet2d & a)
```

AST · строки 3869–3870

```
3870 Возвращает vgetq_lane_f64(vpminq_f64(a,a), 0)
```

<a id="sym-1794623"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3873 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_max(const Packet2d & a)
```

AST · строки 3873–3874

```
3874 Возвращает vgetq_lane_f64(vpmaxq_f64(a,a), 0)
```

<a id="sym-1794624"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3878 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet2d,2> & kernel)
```

AST · строки 3878–3885

```
3880 Объявляет — const float64x2_t tmp1 = vzip1q_f64(kernel.packet[0], kernel.packet[1]);
3881 Объявляет — const float64x2_t tmp2 = vzip2q_f64(kernel.packet[0], kernel.packet[1]);
3883 Записывает в kernel.packet[0] значение tmp1
3884 Записывает в kernel.packet[1] значение tmp2
```

<a id="sym-1794625"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3887 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet2d Eigen::internal::pselect(const Packet2d & mask,const Packet2d & a,const Packet2d & b)
```

AST · строки 3887–3888

```
3888 Возвращает vbslq_f64(vreinterpretq_u64_f64(mask), a, b)
```

<a id="sym-1794626"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3890 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::print(const Packet2d & a)
```

Возвращает результат vrndnq_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3890–3891

```
3891 Возвращает vrndnq_f64(a)
```

<a id="sym-1794627"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3893 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pfloor(const Packet2d & a)
```

Возвращает результат vrndmq_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3893–3894

```
3894 Возвращает vrndmq_f64(a)
```

<a id="sym-1794628"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3896 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pceil(const Packet2d & a)
```

Возвращает результат vrndpq_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3896–3897

```
3897 Возвращает vrndpq_f64(a)
```

<a id="sym-1794629"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3899 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pldexp(const Packet2d & a,const Packet2d & exponent)
```

Возвращает результат pldexp_generic с аргументами a, exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3899–3900

```
3900 Возвращает pldexp_generic(a, exponent)
```

<a id="sym-1794630"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3902 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pfrexp(const Packet2d & a,Packet2d & exponent)
```

Возвращает результат pfrexp_generic с аргументами a,exponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3902–3903

```
3903 Возвращает pfrexp_generic(a,exponent)
```

<a id="sym-1794631"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3905 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pset1frombits(uint64_t from)
```

AST · строки 3905–3906

```
3906 Возвращает vreinterpretq_f64_u64(vdupq_n_u64(from))
```

<a id="sym-1794632"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3908 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::prsqrt(const Packet2d & a)
```

AST · строки 3908–3917

```
3910 Объявляет — Packet2d x = vrsqrteq_f64(a);
3912 Записывает в x значение vmulq_f64(vrsqrtsq_f64(vmulq_f64(a, x), x), x)
3913 Записывает в x значение vmulq_f64(vrsqrtsq_f64(vmulq_f64(a, x), x), x)
3914 Записывает в x значение vmulq_f64(vrsqrtsq_f64(vmulq_f64(a, x), x), x)
3915 Объявляет — const Packet2d infinity = pset1<Packet2d>(NumTraits<double>::infinity());
3916 Возвращает pselect(pcmp_eq(a, pzero(a)), infinity, x)
```

<a id="sym-1794633"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3919 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::psqrt(const Packet2d & _x)
```

Возвращает результат vsqrtq_f64 с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3919–3919

```
3919 Возвращает vsqrtq_f64(_x)
```

<a id="sym-1794634"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 3999 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4hf Eigen::internal::predux_half_dowto4(const Packet8hf & a)
```

Границы Ctags · строки 3999–4001

```
4000 Возвращает vadd_f16(vget_low_f16(a), vget_high_f16(a))
```

<a id="sym-1794635"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4004 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pset1(const Eigen::half & from)
```

Возвращает результат vdupq_n_f16 с аргументами from.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4004–4006

```
4005 Возвращает vdupq_n_f16(from.x)
```

<a id="sym-1794636"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4009 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pset1(const Eigen::half & from)
```

Возвращает результат vdup_n_f16 с аргументами from.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4009–4011

```
4010 Возвращает vdup_n_f16(from.x)
```

<a id="sym-1794637"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4014 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::plset(const Eigen::half & a)
```

Границы Ctags · строки 4014–4018

```
4015 Объявляет — const float16_t f[] = {0, 1, 2, 3, 4, 5, 6, 7};
4016 Объявляет — Packet8hf countdown = vld1q_f16(f);
4017 Возвращает vaddq_f16(pset1<Packet8hf>(a), countdown)
```

<a id="sym-1794638"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4021 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::plset(const Eigen::half & a)
```

Границы Ctags · строки 4021–4025

```
4022 Объявляет — const float16_t f[] = {0, 1, 2, 3};
4023 Объявляет — Packet4hf countdown = vld1_f16(f);
4024 Возвращает vadd_f16(pset1<Packet4hf>(a), countdown)
```

<a id="sym-1794639"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4028 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::padd(const Packet8hf & a,const Packet8hf & b)
```

Возвращает результат vaddq_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4028–4030

```
4029 Возвращает vaddq_f16(a, b)
```

<a id="sym-1794640"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4033 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::padd(const Packet4hf & a,const Packet4hf & b)
```

Возвращает результат vadd_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4033–4035

```
4034 Возвращает vadd_f16(a, b)
```

<a id="sym-1794641"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4038 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::psub(const Packet8hf & a,const Packet8hf & b)
```

Возвращает результат vsubq_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4038–4040

```
4039 Возвращает vsubq_f16(a, b)
```

<a id="sym-1794642"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4043 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::psub(const Packet4hf & a,const Packet4hf & b)
```

Возвращает результат vsub_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4043–4045

```
4044 Возвращает vsub_f16(a, b)
```

<a id="sym-1794643"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4048 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pnegate(const Packet8hf & a)
```

Возвращает результат vnegq_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4048–4050

```
4049 Возвращает vnegq_f16(a)
```

<a id="sym-1794644"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4053 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pnegate(const Packet4hf & a)
```

Возвращает результат vneg_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4053–4055

```
4054 Возвращает vneg_f16(a)
```

<a id="sym-1794645"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4058 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pconj(const Packet8hf & a)
```

AST · строки 4058–4060

```
4059 Возвращает a
```

<a id="sym-1794646"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4063 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pconj(const Packet4hf & a)
```

AST · строки 4063–4065

```
4064 Возвращает a
```

<a id="sym-1794647"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4068 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pmul(const Packet8hf & a,const Packet8hf & b)
```

Возвращает результат vmulq_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4068–4070

```
4069 Возвращает vmulq_f16(a, b)
```

<a id="sym-1794648"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4073 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pmul(const Packet4hf & a,const Packet4hf & b)
```

Возвращает результат vmul_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4073–4075

```
4074 Возвращает vmul_f16(a, b)
```

<a id="sym-1794649"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4078 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pdiv(const Packet8hf & a,const Packet8hf & b)
```

Возвращает результат vdivq_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4078–4080

```
4079 Возвращает vdivq_f16(a, b)
```

<a id="sym-1794650"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4083 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pdiv(const Packet4hf & a,const Packet4hf & b)
```

Возвращает результат vdiv_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4083–4085

```
4084 Возвращает vdiv_f16(a, b)
```

<a id="sym-1794651"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4088 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pmadd(const Packet8hf & a,const Packet8hf & b,const Packet8hf & c)
```

Возвращает результат vfmaq_f16 с аргументами c, a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4088–4090

```
4089 Возвращает vfmaq_f16(c, a, b)
```

<a id="sym-1794652"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4093 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pmadd(const Packet4hf & a,const Packet4hf & b,const Packet4hf & c)
```

Возвращает результат vfma_f16 с аргументами c, a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4093–4095

```
4094 Возвращает vfma_f16(c, a, b)
```

<a id="sym-1794653"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4098 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pmin(const Packet8hf & a,const Packet8hf & b)
```

Возвращает результат vminq_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4098–4100

```
4099 Возвращает vminq_f16(a, b)
```

<a id="sym-1794654"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4103 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pmin(const Packet4hf & a,const Packet4hf & b)
```

Возвращает результат vmin_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4103–4105

```
4104 Возвращает vmin_f16(a, b)
```

<a id="sym-1794655"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4109 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pmin(const Packet4hf & a,const Packet4hf & b)
```

Возвращает результат vminnm_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4109–4109

```
4109 Возвращает vminnm_f16(a, b)
```

<a id="sym-1794656"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4110 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pmin(const Packet8hf & a,const Packet8hf & b)
```

Возвращает результат vminnmq_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4110–4110

```
4110 Возвращает vminnmq_f16(a, b)
```

<a id="sym-1794657"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4113 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pmin(const Packet4hf & a,const Packet4hf & b)
```

Границы Ctags · строки 4113–4113

```
4113 Возвращает pmin<Packet4hf>(a, b)
```

<a id="sym-1794658"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4115 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pmin(const Packet8hf & a,const Packet8hf & b)
```

Границы Ctags · строки 4115–4115

```
4115 Возвращает pmin<Packet8hf>(a, b)
```

<a id="sym-1794659"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4118 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pmax(const Packet8hf & a,const Packet8hf & b)
```

Возвращает результат vmaxq_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4118–4120

```
4119 Возвращает vmaxq_f16(a, b)
```

<a id="sym-1794660"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4123 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pmax(const Packet4hf & a,const Packet4hf & b)
```

Возвращает результат vmax_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4123–4125

```
4124 Возвращает vmax_f16(a, b)
```

<a id="sym-1794661"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4129 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pmax(const Packet4hf & a,const Packet4hf & b)
```

Возвращает результат vmaxnm_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4129–4129

```
4129 Возвращает vmaxnm_f16(a, b)
```

<a id="sym-1794662"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4130 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pmax(const Packet8hf & a,const Packet8hf & b)
```

Возвращает результат vmaxnmq_f16 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4130–4130

```
4130 Возвращает vmaxnmq_f16(a, b)
```

<a id="sym-1794663"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4133 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pmax(const Packet4hf & a,const Packet4hf & b)
```

Границы Ctags · строки 4133–4133

```
4133 Возвращает pmax<Packet4hf>(a, b)
```

<a id="sym-1794664"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4135 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pmax(const Packet8hf & a,const Packet8hf & b)
```

Границы Ctags · строки 4135–4135

```
4135 Возвращает pmax<Packet8hf>(a, b)
```

<a id="sym-1794665"></a>

## Eigen::internal::EIGEN_MAKE_ARM_FP16_CMP_8

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4150 · function

```
eq Eigen::internal::EIGEN_MAKE_ARM_FP16_CMP_8(lt)
```

Границы Ctags · строки 4150–4163

```
4162 Возвращает vreinterpretq_f16_u16(vmvnq_u16(vcgeq_f16(a, b)))
```

<a id="sym-1794666"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4166 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pcmp_lt_or_nan(const Packet4hf & a,const Packet4hf & b)
```

AST · строки 4166–4168

```
4167 Возвращает vreinterpret_f16_u16(vmvn_u16(vcge_f16(a, b)))
```

<a id="sym-1794667"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4171 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::print(const Packet8hf & a)
```

Возвращает результат vrndnq_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4171–4172

```
4172 Возвращает vrndnq_f16(a)
```

<a id="sym-1794668"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4175 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::print(const Packet4hf & a)
```

Возвращает результат vrndn_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4175–4176

```
4176 Возвращает vrndn_f16(a)
```

<a id="sym-1794669"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4179 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pfloor(const Packet8hf & a)
```

Возвращает результат vrndmq_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4179–4180

```
4180 Возвращает vrndmq_f16(a)
```

<a id="sym-1794670"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4183 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pfloor(const Packet4hf & a)
```

Возвращает результат vrndm_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4183–4184

```
4184 Возвращает vrndm_f16(a)
```

<a id="sym-1794671"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4187 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pceil(const Packet8hf & a)
```

Возвращает результат vrndpq_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4187–4188

```
4188 Возвращает vrndpq_f16(a)
```

<a id="sym-1794672"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4191 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pceil(const Packet4hf & a)
```

Возвращает результат vrndp_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4191–4192

```
4192 Возвращает vrndp_f16(a)
```

<a id="sym-1794673"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4195 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::psqrt(const Packet8hf & a)
```

Возвращает результат vsqrtq_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4195–4197

```
4196 Возвращает vsqrtq_f16(a)
```

<a id="sym-1794674"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4200 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::psqrt(const Packet4hf & a)
```

Возвращает результат vsqrt_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4200–4202

```
4201 Возвращает vsqrt_f16(a)
```

<a id="sym-1794675"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4205 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pand(const Packet8hf & a,const Packet8hf & b)
```

Границы Ctags · строки 4205–4207

```
4206 Возвращает vreinterpretq_f16_u16(vandq_u16(vreinterpretq_u16_f16(a), vreinterpretq_u16_f16(b)))
```

<a id="sym-1794676"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4210 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pand(const Packet4hf & a,const Packet4hf & b)
```

Границы Ctags · строки 4210–4212

```
4211 Возвращает vreinterpret_f16_u16(vand_u16(vreinterpret_u16_f16(a), vreinterpret_u16_f16(b)))
```

<a id="sym-1794677"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4215 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::por(const Packet8hf & a,const Packet8hf & b)
```

Границы Ctags · строки 4215–4217

```
4216 Возвращает vreinterpretq_f16_u16(vorrq_u16(vreinterpretq_u16_f16(a), vreinterpretq_u16_f16(b)))
```

<a id="sym-1794678"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4220 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::por(const Packet4hf & a,const Packet4hf & b)
```

Границы Ctags · строки 4220–4222

```
4221 Возвращает vreinterpret_f16_u16(vorr_u16(vreinterpret_u16_f16(a), vreinterpret_u16_f16(b)))
```

<a id="sym-1794679"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4225 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pxor(const Packet8hf & a,const Packet8hf & b)
```

Границы Ctags · строки 4225–4227

```
4226 Возвращает vreinterpretq_f16_u16(veorq_u16(vreinterpretq_u16_f16(a), vreinterpretq_u16_f16(b)))
```

<a id="sym-1794680"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4230 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pxor(const Packet4hf & a,const Packet4hf & b)
```

Границы Ctags · строки 4230–4232

```
4231 Возвращает vreinterpret_f16_u16(veor_u16(vreinterpret_u16_f16(a), vreinterpret_u16_f16(b)))
```

<a id="sym-1794681"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4235 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pandnot(const Packet8hf & a,const Packet8hf & b)
```

Границы Ctags · строки 4235–4237

```
4236 Возвращает vreinterpretq_f16_u16(vbicq_u16(vreinterpretq_u16_f16(a), vreinterpretq_u16_f16(b)))
```

<a id="sym-1794682"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4240 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pandnot(const Packet4hf & a,const Packet4hf & b)
```

Границы Ctags · строки 4240–4242

```
4241 Возвращает vreinterpret_f16_u16(vbic_u16(vreinterpret_u16_f16(a), vreinterpret_u16_f16(b)))
```

<a id="sym-1794683"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4245 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pload(const Eigen::half * from)
```

Границы Ctags с фрагментами · строки 4245–4247

```
4246 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1q_f16(reinterpret_cast<const float16_t*>(from));
```

<a id="sym-1794684"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4250 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pload(const Eigen::half * from)
```

Границы Ctags с фрагментами · строки 4250–4252

```
4251 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return vld1_f16(reinterpret_cast<const float16_t*>(from));
```

<a id="sym-1794685"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4255 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::ploadu(const Eigen::half * from)
```

Границы Ctags с фрагментами · строки 4255–4257

```
4256 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1q_f16(reinterpret_cast<const float16_t*>(from));
```

<a id="sym-1794686"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4260 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::ploadu(const Eigen::half * from)
```

Границы Ctags с фрагментами · строки 4260–4262

```
4261 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return vld1_f16(reinterpret_cast<const float16_t*>(from));
```

<a id="sym-1794687"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4265 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::ploaddup(const Eigen::half * from)
```

Границы Ctags · строки 4265–4276

```
4266 Объявляет — Packet8hf packet;
4267 Записывает в packet[0] значение from[0].x
4268 Записывает в packet[1] значение from[0].x
4269 Записывает в packet[2] значение from[1].x
4270 Записывает в packet[3] значение from[1].x
4271 Записывает в packet[4] значение from[2].x
4272 Записывает в packet[5] значение from[2].x
4273 Записывает в packet[6] значение from[3].x
4274 Записывает в packet[7] значение from[3].x
4275 Возвращает packet
```

<a id="sym-1794688"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4279 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::ploaddup(const Eigen::half * from)
```

Границы Ctags · строки 4279–4288

```
4280 Объявляет — float16x4_t packet;
4281 Объявляет — float16_t* tmp;
4282 Записывает в tmp значение (float16_t*)&packet
4283 Записывает в tmp[0] значение from[0].x
4284 Записывает в tmp[1] значение from[0].x
4285 Записывает в tmp[2] значение from[1].x
4286 Записывает в tmp[3] значение from[1].x
4287 Возвращает packet
```

<a id="sym-1794689"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4291 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::ploadquad(const Eigen::half * from)
```

AST · строки 4291–4296

```
4292 Объявляет — Packet4hf lo, hi;
4293 Записывает в lo значение vld1_dup_f16(reinterpret_cast<const float16_t*>(from))
4294 Записывает в hi значение vld1_dup_f16(reinterpret_cast<const float16_t*>(from+1))
4295 Возвращает vcombine_f16(lo, hi)
```

<a id="sym-1794690"></a>

## Eigen::internal::pinsertfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4298 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pinsertfirst(const Packet8hf & a,Eigen::half b)
```

Возвращает результат vsetq_lane_f16 с аргументами b.x, a, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4298–4298

```
4298 Возвращает vsetq_lane_f16(b.x, a, 0)
```

<a id="sym-1794691"></a>

## Eigen::internal::pinsertfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4300 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pinsertfirst(const Packet4hf & a,Eigen::half b)
```

Возвращает результат vset_lane_f16 с аргументами b.x, a, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4300–4300

```
4300 Возвращает vset_lane_f16(b.x, a, 0)
```

<a id="sym-1794692"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4303 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pselect(const Packet8hf & mask,const Packet8hf & a,const Packet8hf & b)
```

AST · строки 4303–4305

```
4304 Возвращает vbslq_f16(vreinterpretq_u16_f16(mask), a, b)
```

<a id="sym-1794693"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4308 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pselect(const Packet4hf & mask,const Packet4hf & a,const Packet4hf & b)
```

AST · строки 4308–4310

```
4309 Возвращает vbsl_f16(vreinterpret_u16_f16(mask), a, b)
```

<a id="sym-1794694"></a>

## Eigen::internal::pinsertlast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4312 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pinsertlast(const Packet8hf & a,Eigen::half b)
```

Возвращает результат vsetq_lane_f16 с аргументами b.x, a, 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4312–4312

```
4312 Возвращает vsetq_lane_f16(b.x, a, 7)
```

<a id="sym-1794695"></a>

## Eigen::internal::pinsertlast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4314 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pinsertlast(const Packet4hf & a,Eigen::half b)
```

Возвращает результат vset_lane_f16 с аргументами b.x, a, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4314–4314

```
4314 Возвращает vset_lane_f16(b.x, a, 3)
```

<a id="sym-1794696"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4317 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(Eigen::half * to,const Packet8hf & from)
```

AST · строки 4317–4319

```
4318 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1q_f16(reinterpret_cast<float16_t*>(to), from);
```

<a id="sym-1794697"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4322 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(Eigen::half * to,const Packet4hf & from)
```

AST · строки 4322–4324

```
4323 Объявляет — EIGEN_DEBUG_ALIGNED_STORE vst1_f16(reinterpret_cast<float16_t*>(to), from);
```

<a id="sym-1794698"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4327 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(Eigen::half * to,const Packet8hf & from)
```

AST · строки 4327–4329

```
4328 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1q_f16(reinterpret_cast<float16_t*>(to), from);
```

<a id="sym-1794699"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4332 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(Eigen::half * to,const Packet4hf & from)
```

AST · строки 4332–4334

```
4333 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE vst1_f16(reinterpret_cast<float16_t*>(to), from);
```

<a id="sym-1794700"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4337 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pgather(const Eigen::half * from,Index stride)
```

Границы Ctags · строки 4337–4348

```
4338 Объявляет — Packet8hf res = pset1<Packet8hf>(Eigen::half(0.f));
4339 Записывает в res значение vsetq_lane_f16(from[0 * stride].x, res, 0)
4340 Записывает в res значение vsetq_lane_f16(from[1 * stride].x, res, 1)
4341 Записывает в res значение vsetq_lane_f16(from[2 * stride].x, res, 2)
4342 Записывает в res значение vsetq_lane_f16(from[3 * stride].x, res, 3)
4343 Записывает в res значение vsetq_lane_f16(from[4 * stride].x, res, 4)
4344 Записывает в res значение vsetq_lane_f16(from[5 * stride].x, res, 5)
4345 Записывает в res значение vsetq_lane_f16(from[6 * stride].x, res, 6)
4346 Записывает в res значение vsetq_lane_f16(from[7 * stride].x, res, 7)
4347 Возвращает res
```

<a id="sym-1794701"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4351 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pgather(const Eigen::half * from,Index stride)
```

Границы Ctags · строки 4351–4358

```
4352 Объявляет — Packet4hf res = pset1<Packet4hf>(Eigen::half(0.f));
4353 Записывает в res значение vset_lane_f16(from[0 * stride].x, res, 0)
4354 Записывает в res значение vset_lane_f16(from[1 * stride].x, res, 1)
4355 Записывает в res значение vset_lane_f16(from[2 * stride].x, res, 2)
4356 Записывает в res значение vset_lane_f16(from[3 * stride].x, res, 3)
4357 Возвращает res
```

<a id="sym-1794702"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4361 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(Eigen::half * to,const Packet8hf & from,Index stride)
```

Границы Ctags · строки 4361–4370

```
4362 Записывает в to[stride * 0].x значение vgetq_lane_f16(from, 0)
4363 Записывает в to[stride * 1].x значение vgetq_lane_f16(from, 1)
4364 Записывает в to[stride * 2].x значение vgetq_lane_f16(from, 2)
4365 Записывает в to[stride * 3].x значение vgetq_lane_f16(from, 3)
4366 Записывает в to[stride * 4].x значение vgetq_lane_f16(from, 4)
4367 Записывает в to[stride * 5].x значение vgetq_lane_f16(from, 5)
4368 Записывает в to[stride * 6].x значение vgetq_lane_f16(from, 6)
4369 Записывает в to[stride * 7].x значение vgetq_lane_f16(from, 7)
```

<a id="sym-1794703"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4373 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(Eigen::half * to,const Packet4hf & from,Index stride)
```

Границы Ctags · строки 4373–4378

```
4374 Записывает в to[stride * 0].x значение vget_lane_f16(from, 0)
4375 Записывает в to[stride * 1].x значение vget_lane_f16(from, 1)
4376 Записывает в to[stride * 2].x значение vget_lane_f16(from, 2)
4377 Записывает в to[stride * 3].x значение vget_lane_f16(from, 3)
```

<a id="sym-1794704"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4381 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const Eigen::half * addr)
```

Передаёт управление EIGEN_ARM_PREFETCH с аргументами addr. Сам вызов записан как отдельная инструкция.

AST · строки 4381–4383

```
4382 Вызывает EIGEN_ARM_PREFETCH(addr)
```

<a id="sym-1794705"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4386 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::pfirst(const Packet8hf & a)
```

Границы Ctags · строки 4386–4392

```
4387 Объявляет — float16_t x[8];
4388 Вызывает vst1q_f16(x, a)
4389 Объявляет — Eigen::half h;
4390 Записывает в h.x значение x[0]
4391 Возвращает h
```

<a id="sym-1794706"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4395 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::pfirst(const Packet4hf & a)
```

Границы Ctags · строки 4395–4401

```
4396 Объявляет — float16_t x[4];
4397 Вызывает vst1_f16(x, a)
4398 Объявляет — Eigen::half h;
4399 Записывает в h.x значение x[0]
4400 Возвращает h
```

<a id="sym-1794707"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4403 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::preverse(const Packet8hf & a)
```

AST · строки 4403–4411

```
4404 Объявляет — float16x4_t a_lo, a_hi;
4405 Объявляет — Packet8hf a_r64;
4407 Записывает в a_r64 значение vrev64q_f16(a)
4408 Записывает в a_lo значение vget_low_f16(a_r64)
4409 Записывает в a_hi значение vget_high_f16(a_r64)
4410 Возвращает vcombine_f16(a_hi, a_lo)
```

<a id="sym-1794708"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4414 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::preverse(const Packet4hf & a)
```

Возвращает результат vrev64_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4414–4416

```
4415 Возвращает vrev64_f16(a)
```

<a id="sym-1794709"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4419 · function

```
EIGEN_STRONG_INLINE Packet8hf Eigen::internal::pabs(const Packet8hf & a)
```

Возвращает результат vabsq_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4419–4421

```
4420 Возвращает vabsq_f16(a)
```

<a id="sym-1794710"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4424 · function

```
EIGEN_STRONG_INLINE Packet4hf Eigen::internal::pabs(const Packet4hf & a)
```

Возвращает результат vabs_f16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4424–4426

```
4425 Возвращает vabs_f16(a)
```

<a id="sym-1794711"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4429 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux(const Packet8hf & a)
```

Границы Ctags · строки 4429–4441

```
4430 Объявляет — float16x4_t a_lo, a_hi, sum;
4432 Записывает в a_lo значение vget_low_f16(a)
4433 Записывает в a_hi значение vget_high_f16(a)
4434 Записывает в sum значение vpadd_f16(a_lo, a_hi)
4435 Записывает в sum значение vpadd_f16(sum, sum)
4436 Записывает в sum значение vpadd_f16(sum, sum)
4438 Объявляет — Eigen::half h;
4439 Записывает в h.x значение vget_lane_f16(sum, 0)
4440 Возвращает h
```

<a id="sym-1794712"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4444 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux(const Packet4hf & a)
```

Границы Ctags · строки 4444–4452

```
4445 Объявляет — float16x4_t sum;
4447 Записывает в sum значение vpadd_f16(a, a)
4448 Записывает в sum значение vpadd_f16(sum, sum)
4449 Объявляет — Eigen::half h;
4450 Записывает в h.x значение vget_lane_f16(sum, 0)
4451 Возвращает h
```

<a id="sym-1794713"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4455 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_mul(const Packet8hf & a)
```

Границы Ctags · строки 4455–4466

```
4456 Объявляет — float16x4_t a_lo, a_hi, prod;
4458 Записывает в a_lo значение vget_low_f16(a)
4459 Записывает в a_hi значение vget_high_f16(a)
4460 Записывает в prod значение vmul_f16(a_lo, a_hi)
4461 Записывает в prod значение vmul_f16(prod, vrev64_f16(prod))
4463 Объявляет — Eigen::half h;
4464 Записывает в h.x значение vmulh_f16(vget_lane_f16(prod, 0), vget_lane_f16(prod, 1))
4465 Возвращает h
```

<a id="sym-1794714"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4469 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_mul(const Packet4hf & a)
```

Границы Ctags · строки 4469–4475

```
4470 Объявляет — float16x4_t prod;
4471 Записывает в prod значение vmul_f16(a, vrev64_f16(a))
4472 Объявляет — Eigen::half h;
4473 Записывает в h.x значение vmulh_f16(vget_lane_f16(prod, 0), vget_lane_f16(prod, 1))
4474 Возвращает h
```

<a id="sym-1794715"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4478 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_min(const Packet8hf & a)
```

Границы Ctags · строки 4478–4490

```
4479 Объявляет — float16x4_t a_lo, a_hi, min;
4481 Записывает в a_lo значение vget_low_f16(a)
4482 Записывает в a_hi значение vget_high_f16(a)
4483 Записывает в min значение vpmin_f16(a_lo, a_hi)
4484 Записывает в min значение vpmin_f16(min, min)
4485 Записывает в min значение vpmin_f16(min, min)
4487 Объявляет — Eigen::half h;
4488 Записывает в h.x значение vget_lane_f16(min, 0)
4489 Возвращает h
```

<a id="sym-1794716"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4493 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_min(const Packet4hf & a)
```

Границы Ctags · строки 4493–4500

```
4494 Объявляет — Packet4hf tmp;
4495 Записывает в tmp значение vpmin_f16(a, a)
4496 Записывает в tmp значение vpmin_f16(tmp, tmp)
4497 Объявляет — Eigen::half h;
4498 Записывает в h.x значение vget_lane_f16(tmp, 0)
4499 Возвращает h
```

<a id="sym-1794717"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4503 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_max(const Packet8hf & a)
```

Границы Ctags · строки 4503–4515

```
4504 Объявляет — float16x4_t a_lo, a_hi, max;
4506 Записывает в a_lo значение vget_low_f16(a)
4507 Записывает в a_hi значение vget_high_f16(a)
4508 Записывает в max значение vpmax_f16(a_lo, a_hi)
4509 Записывает в max значение vpmax_f16(max, max)
4510 Записывает в max значение vpmax_f16(max, max)
4512 Объявляет — Eigen::half h;
4513 Записывает в h.x значение vget_lane_f16(max, 0)
4514 Возвращает h
```

<a id="sym-1794718"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4518 · function

```
EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_max(const Packet4hf & a)
```

Границы Ctags · строки 4518–4525

```
4519 Объявляет — Packet4hf tmp;
4520 Записывает в tmp значение vpmax_f16(a, a)
4521 Записывает в tmp значение vpmax_f16(tmp, tmp)
4522 Объявляет — Eigen::half h;
4523 Записывает в h.x значение vget_lane_f16(tmp, 0)
4524 Возвращает h
```

<a id="sym-1794719"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4527 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8hf,4> & kernel)
```

AST · строки 4527–4539

```
4529 Объявляет — const float16x8x2_t zip16_1 = vzipq_f16(kernel.packet[0], kernel.packet[1]);
4530 Объявляет — const float16x8x2_t zip16_2 = vzipq_f16(kernel.packet[2], kernel.packet[3]);
4532 Объявляет — const float32x4x2_t zip32_1 = vzipq_f32(vreinterpretq_f32_f16(zip16_1.val[0]), vreinterpretq_f32_f16(zip16_2.val[0]));
4533 Объявляет — const float32x4x2_t zip32_2 = vzipq_f32(vreinterpretq_f32_f16(zip16_1.val[1]), vreinterpretq_f32_f16(zip16_2.val[1]));
4535 Записывает в kernel.packet[0] значение vreinterpretq_f16_f32(zip32_1.val[0])
4536 Записывает в kernel.packet[1] значение vreinterpretq_f16_f32(zip32_1.val[1])
4537 Записывает в kernel.packet[2] значение vreinterpretq_f16_f32(zip32_2.val[0])
4538 Записывает в kernel.packet[3] значение vreinterpretq_f16_f32(zip32_2.val[1])
```

<a id="sym-1794720"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4541 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet4hf,4> & kernel)
```

AST с фрагментами · строки 4541–4550

```
4542 Объявляет — EIGEN_ALIGN16 float16x4x4_t tmp_x4;
4543 Объявляет — float16_t* tmp = (float16_t*)&kernel;
4544 Записывает в tmp_x4 значение vld4_f16(tmp)
4546 Записывает в kernel.packet[0] значение tmp_x4.val[0]
4547 Записывает в kernel.packet[1] значение tmp_x4.val[1]
4548 Записывает в kernel.packet[2] значение tmp_x4.val[2]
4549 Записывает в kernel.packet[3] значение tmp_x4.val[3]
```

<a id="sym-1794721"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 4552 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet8hf,8> & kernel)
```

AST · строки 4552–4580

```
4553 Объявляет — float16x8x2_t T_1[4];
4555 Записывает в T_1[0] значение vuzpq_f16(kernel.packet[0], kernel.packet[1])
4556 Записывает в T_1[1] значение vuzpq_f16(kernel.packet[2], kernel.packet[3])
4557 Записывает в T_1[2] значение vuzpq_f16(kernel.packet[4], kernel.packet[5])
4558 Записывает в T_1[3] значение vuzpq_f16(kernel.packet[6], kernel.packet[7])
4560 Объявляет — float16x8x2_t T_2[4];
4561 Записывает в T_2[0] значение vuzpq_f16(T_1[0].val[0], T_1[1].val[0])
4562 Записывает в T_2[1] значение vuzpq_f16(T_1[0].val[1], T_1[1].val[1])
4563 Записывает в T_2[2] значение vuzpq_f16(T_1[2].val[0], T_1[3].val[0])
4564 Записывает в T_2[3] значение vuzpq_f16(T_1[2].val[1], T_1[3].val[1])
4566 Объявляет — float16x8x2_t T_3[4];
4567 Записывает в T_3[0] значение vuzpq_f16(T_2[0].val[0], T_2[2].val[0])
4568 Записывает в T_3[1] значение vuzpq_f16(T_2[0].val[1], T_2[2].val[1])
4569 Записывает в T_3[2] значение vuzpq_f16(T_2[1].val[0], T_2[3].val[0])
4570 Записывает в T_3[3] значение vuzpq_f16(T_2[1].val[1], T_2[3].val[1])
4572 Записывает в kernel.packet[0] значение T_3[0].val[0]
4573 Записывает в kernel.packet[1] значение T_3[2].val[0]
4574 Записывает в kernel.packet[2] значение T_3[1].val[0]
4575 Записывает в kernel.packet[3] значение T_3[3].val[0]
4576 Записывает в kernel.packet[4] значение T_3[0].val[1]
4577 Записывает в kernel.packet[5] значение T_3[2].val[1]
4578 Записывает в kernel.packet[6] значение T_3[1].val[1]
4579 Записывает в kernel.packet[7] значение T_3[3].val[1]
```

<a id="sym-1794722"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 26 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet4f & a)
```

Границы Ctags · строки 26–28

```
27 Возвращает a
```

<a id="sym-1794723"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 30 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pcast(const Packet2f & a)
```

Границы Ctags · строки 30–32

```
31 Возвращает a
```

<a id="sym-1794724"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 45 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcast(const Packet4f & a)
```

Границы Ctags · строки 45–48

```
47 Возвращает vcvtq_s64_f64(vcvt_f64_f32(vget_low_f32(a)))
```

<a id="sym-1794725"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 50 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcast(const Packet4f & a)
```

Границы Ctags · строки 50–53

```
52 Возвращает vcvtq_u64_f64(vcvt_f64_f32(vget_low_f32(a)))
```

<a id="sym-1794726"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 56 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcast(const Packet4f & a)
```

Границы Ctags · строки 56–59

```
58 Возвращает vmovl_s32(vget_low_s32(vcvtq_s32_f32(a)))
```

<a id="sym-1794727"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 61 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcast(const Packet4f & a)
```

Границы Ctags · строки 61–64

```
63 Возвращает vmovl_u32(vget_low_u32(vcvtq_u32_f32(a)))
```

<a id="sym-1794728"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 72 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet4f & a)
```

Возвращает результат vcvtq_s32_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–74

```
73 Возвращает vcvtq_s32_f32(a)
```

<a id="sym-1794729"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 76 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pcast(const Packet2f & a)
```

Возвращает результат vcvt_s32_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 76–78

```
77 Возвращает vcvt_s32_f32(a)
```

<a id="sym-1794730"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 85 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcast(const Packet4f & a)
```

Возвращает результат vcvtq_u32_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–87

```
86 Возвращает vcvtq_u32_f32(a)
```

<a id="sym-1794731"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 89 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pcast(const Packet2f & a)
```

Возвращает результат vcvt_u32_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89–91

```
90 Возвращает vcvt_u32_f32(a)
```

<a id="sym-1794732"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 98 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcast(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 98–100

```
99 Возвращает vcombine_s16(vmovn_s32(vcvtq_s32_f32(a)), vmovn_s32(vcvtq_s32_f32(b)))
```

<a id="sym-1794733"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 102 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pcast(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 102–104

```
103 Возвращает vmovn_s32(vcombine_s32(vcvt_s32_f32(a), vcvt_s32_f32(b)))
```

<a id="sym-1794734"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 111 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcast(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 111–113

```
112 Возвращает vcombine_u16(vmovn_u32(vcvtq_u32_f32(a)), vmovn_u32(vcvtq_u32_f32(b)))
```

<a id="sym-1794735"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 115 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pcast(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 115–117

```
116 Возвращает vmovn_u32(vcombine_u32(vcvt_u32_f32(a), vcvt_u32_f32(b)))
```

<a id="sym-1794736"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 124 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcast(const Packet4f & a,const Packet4f & b,const Packet4f & c,const Packet4f & d)
```

Границы Ctags · строки 124–129

```
126 Объявляет — const int16x8_t ab_s16 = pcast<Packet4f, Packet8s>(a, b);
127 Объявляет — const int16x8_t cd_s16 = pcast<Packet4f, Packet8s>(c, d);
128 Возвращает vcombine_s8(vmovn_s16(ab_s16), vmovn_s16(cd_s16))
```

<a id="sym-1794737"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 131 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pcast(const Packet2f & a,const Packet2f & b,const Packet2f & c,const Packet2f & d)
```

Границы Ctags · строки 131–136

```
133 Объявляет — const int16x4_t ab_s16 = pcast<Packet2f, Packet4s>(a, b);
134 Объявляет — const int16x4_t cd_s16 = pcast<Packet2f, Packet4s>(c, d);
135 Возвращает vmovn_s16(vcombine_s16(ab_s16, cd_s16))
```

<a id="sym-1794738"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 143 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcast(const Packet4f & a,const Packet4f & b,const Packet4f & c,const Packet4f & d)
```

Границы Ctags · строки 143–148

```
145 Объявляет — const uint16x8_t ab_u16 = pcast<Packet4f, Packet8us>(a, b);
146 Объявляет — const uint16x8_t cd_u16 = pcast<Packet4f, Packet8us>(c, d);
147 Возвращает vcombine_u8(vmovn_u16(ab_u16), vmovn_u16(cd_u16))
```

<a id="sym-1794739"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 150 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pcast(const Packet2f & a,const Packet2f & b,const Packet2f & c,const Packet2f & d)
```

Границы Ctags · строки 150–155

```
152 Объявляет — const uint16x4_t ab_u16 = pcast<Packet2f, Packet4us>(a, b);
153 Объявляет — const uint16x4_t cd_u16 = pcast<Packet2f, Packet4us>(c, d);
154 Возвращает vmovn_u16(vcombine_u16(ab_u16, cd_u16))
```

<a id="sym-1794740"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 165 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet16c & a)
```

Границы Ctags · строки 165–168

```
167 Возвращает vcvtq_f32_s32(vmovl_s16(vget_low_s16(vmovl_s8(vget_low_s8(a)))))
```

<a id="sym-1794741"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 170 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pcast(const Packet8c & a)
```

Границы Ctags · строки 170–173

```
172 Возвращает vcvt_f32_s32(vget_low_s32(vmovl_s16(vget_low_s16(vmovl_s8(a)))))
```

<a id="sym-1794742"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 180 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcast(const Packet16c & a)
```

Границы Ctags · строки 180–183

```
182 Возвращает vmovl_s32(vget_low_s32(vmovl_s16(vget_low_s16(vmovl_s8(vget_low_s8(a))))))
```

<a id="sym-1794743"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 190 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcast(const Packet16c & a)
```

Границы Ctags · строки 190–192

```
191 Возвращает vreinterpretq_u64_s64(pcast<Packet16c, Packet2l>(a))
```

<a id="sym-1794744"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 199 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet16c & a)
```

Границы Ctags · строки 199–202

```
201 Возвращает vmovl_s16(vget_low_s16(vmovl_s8(vget_low_s8(a))))
```

<a id="sym-1794745"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 204 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pcast(const Packet8c & a)
```

Границы Ctags · строки 204–207

```
206 Возвращает vget_low_s32(vmovl_s16(vget_low_s16(vmovl_s8(a))))
```

<a id="sym-1794746"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 214 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcast(const Packet16c & a)
```

Границы Ctags · строки 214–216

```
215 Возвращает vreinterpretq_u32_s32(pcast<Packet16c, Packet4i>(a))
```

<a id="sym-1794747"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 218 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pcast(const Packet8c & a)
```

Границы Ctags · строки 218–220

```
219 Возвращает vreinterpret_u32_s32(pcast<Packet8c, Packet2i>(a))
```

<a id="sym-1794748"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 227 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcast(const Packet16c & a)
```

Границы Ctags · строки 227–230

```
229 Возвращает vmovl_s8(vget_low_s8(a))
```

<a id="sym-1794749"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 232 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pcast(const Packet8c & a)
```

Границы Ctags · строки 232–235

```
234 Возвращает vget_low_s16(vmovl_s8(a))
```

<a id="sym-1794750"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 242 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcast(const Packet16c & a)
```

Границы Ctags · строки 242–244

```
243 Возвращает vreinterpretq_u16_s16(pcast<Packet16c, Packet8s>(a))
```

<a id="sym-1794751"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 246 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pcast(const Packet8c & a)
```

Границы Ctags · строки 246–248

```
247 Возвращает vreinterpret_u16_s16(pcast<Packet8c, Packet4s>(a))
```

<a id="sym-1794752"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 255 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcast(const Packet16c & a)
```

Границы Ctags · строки 255–257

```
256 Возвращает a
```

<a id="sym-1794753"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 259 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pcast(const Packet8c & a)
```

Границы Ctags · строки 259–261

```
260 Возвращает a
```

<a id="sym-1794754"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 263 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pcast(const Packet4c & a)
```

Границы Ctags · строки 263–265

```
264 Возвращает a
```

<a id="sym-1794755"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 272 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcast(const Packet16c & a)
```

Возвращает результат vreinterpretq_u8_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 272–274

```
273 Возвращает vreinterpretq_u8_s8(a)
```

<a id="sym-1794756"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 276 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pcast(const Packet8c & a)
```

Возвращает результат vreinterpret_u8_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 276–278

```
277 Возвращает vreinterpret_u8_s8(a)
```

<a id="sym-1794757"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 280 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pcast(const Packet4c & a)
```

Границы Ctags · строки 280–282

```
281 Возвращает static_cast<Packet4uc>(a)
```

<a id="sym-1794758"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 292 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet16uc & a)
```

Границы Ctags · строки 292–295

```
294 Возвращает vcvtq_f32_u32(vmovl_u16(vget_low_u16(vmovl_u8(vget_low_u8(a)))))
```

<a id="sym-1794759"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 297 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pcast(const Packet8uc & a)
```

Границы Ctags · строки 297–300

```
299 Возвращает vcvt_f32_u32(vget_low_u32(vmovl_u16(vget_low_u16(vmovl_u8(a)))))
```

<a id="sym-1794760"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 307 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcast(const Packet16uc & a)
```

Границы Ctags · строки 307–310

```
309 Возвращает vmovl_u32(vget_low_u32(vmovl_u16(vget_low_u16(vmovl_u8(vget_low_u8(a))))))
```

<a id="sym-1794761"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 317 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcast(const Packet16uc & a)
```

Границы Ctags · строки 317–319

```
318 Возвращает vreinterpretq_s64_u64(pcast<Packet16uc, Packet2ul>(a))
```

<a id="sym-1794762"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 326 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcast(const Packet16uc & a)
```

Границы Ctags · строки 326–329

```
328 Возвращает vmovl_u16(vget_low_u16(vmovl_u8(vget_low_u8(a))))
```

<a id="sym-1794763"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 331 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pcast(const Packet8uc & a)
```

Границы Ctags · строки 331–334

```
333 Возвращает vget_low_u32(vmovl_u16(vget_low_u16(vmovl_u8(a))))
```

<a id="sym-1794764"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 341 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet16uc & a)
```

Границы Ctags · строки 341–343

```
342 Возвращает vreinterpretq_s32_u32(pcast<Packet16uc, Packet4ui>(a))
```

<a id="sym-1794765"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 345 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pcast(const Packet8uc & a)
```

Границы Ctags · строки 345–347

```
346 Возвращает vreinterpret_s32_u32(pcast<Packet8uc, Packet2ui>(a))
```

<a id="sym-1794766"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 354 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcast(const Packet16uc & a)
```

Границы Ctags · строки 354–357

```
356 Возвращает vmovl_u8(vget_low_u8(a))
```

<a id="sym-1794767"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 359 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pcast(const Packet8uc & a)
```

Границы Ctags · строки 359–362

```
361 Возвращает vget_low_u16(vmovl_u8(a))
```

<a id="sym-1794768"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 369 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcast(const Packet16uc & a)
```

Границы Ctags · строки 369–371

```
370 Возвращает vreinterpretq_s16_u16(pcast<Packet16uc, Packet8us>(a))
```

<a id="sym-1794769"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 373 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pcast(const Packet8uc & a)
```

Границы Ctags · строки 373–375

```
374 Возвращает vreinterpret_s16_u16(pcast<Packet8uc, Packet4us>(a))
```

<a id="sym-1794770"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 382 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcast(const Packet16uc & a)
```

Границы Ctags · строки 382–384

```
383 Возвращает a
```

<a id="sym-1794771"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 386 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pcast(const Packet8uc & a)
```

Границы Ctags · строки 386–388

```
387 Возвращает a
```

<a id="sym-1794772"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 390 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pcast(const Packet4uc & a)
```

Границы Ctags · строки 390–392

```
391 Возвращает a
```

<a id="sym-1794773"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 399 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcast(const Packet16uc & a)
```

Возвращает результат vreinterpretq_s8_u8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 399–401

```
400 Возвращает vreinterpretq_s8_u8(a)
```

<a id="sym-1794774"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 403 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pcast(const Packet8uc & a)
```

Возвращает результат vreinterpret_s8_u8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 403–405

```
404 Возвращает vreinterpret_s8_u8(a)
```

<a id="sym-1794775"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 407 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pcast(const Packet4uc & a)
```

Границы Ctags · строки 407–409

```
408 Возвращает static_cast<Packet4c>(a)
```

<a id="sym-1794776"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 419 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet8s & a)
```

Границы Ctags · строки 419–422

```
421 Возвращает vcvtq_f32_s32(vmovl_s16(vget_low_s16(a)))
```

<a id="sym-1794777"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 424 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pcast(const Packet4s & a)
```

Границы Ctags · строки 424–427

```
426 Возвращает vcvt_f32_s32(vget_low_s32(vmovl_s16(a)))
```

<a id="sym-1794778"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 434 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcast(const Packet8s & a)
```

Границы Ctags · строки 434–437

```
436 Возвращает vmovl_s32(vget_low_s32(vmovl_s16(vget_low_s16(a))))
```

<a id="sym-1794779"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 444 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcast(const Packet8s & a)
```

Границы Ctags · строки 444–446

```
445 Возвращает vreinterpretq_u64_s64(pcast<Packet8s, Packet2l>(a))
```

<a id="sym-1794780"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 453 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet8s & a)
```

Границы Ctags · строки 453–456

```
455 Возвращает vmovl_s16(vget_low_s16(a))
```

<a id="sym-1794781"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 458 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pcast(const Packet4s & a)
```

Границы Ctags · строки 458–461

```
460 Возвращает vget_low_s32(vmovl_s16(a))
```

<a id="sym-1794782"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 468 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcast(const Packet8s & a)
```

Границы Ctags · строки 468–470

```
469 Возвращает vreinterpretq_u32_s32(pcast<Packet8s, Packet4i>(a))
```

<a id="sym-1794783"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 472 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pcast(const Packet4s & a)
```

Границы Ctags · строки 472–474

```
473 Возвращает vreinterpret_u32_s32(pcast<Packet4s, Packet2i>(a))
```

<a id="sym-1794784"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 481 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcast(const Packet8s & a)
```

Границы Ctags · строки 481–483

```
482 Возвращает a
```

<a id="sym-1794785"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 485 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pcast(const Packet4s & a)
```

Границы Ctags · строки 485–487

```
486 Возвращает a
```

<a id="sym-1794786"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 494 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcast(const Packet8s & a)
```

Возвращает результат vreinterpretq_u16_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 494–496

```
495 Возвращает vreinterpretq_u16_s16(a)
```

<a id="sym-1794787"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 498 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pcast(const Packet4s & a)
```

Возвращает результат vreinterpret_u16_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 498–500

```
499 Возвращает vreinterpret_u16_s16(a)
```

<a id="sym-1794788"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 507 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcast(const Packet8s & a,const Packet8s & b)
```

Границы Ctags · строки 507–509

```
508 Возвращает vcombine_s8(vmovn_s16(a), vmovn_s16(b))
```

<a id="sym-1794789"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 511 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pcast(const Packet4s & a,const Packet4s & b)
```

Границы Ctags · строки 511–513

```
512 Возвращает vmovn_s16(vcombine_s16(a, b))
```

<a id="sym-1794790"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 520 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcast(const Packet8s & a,const Packet8s & b)
```

Границы Ctags · строки 520–522

```
521 Возвращает vcombine_u8(vmovn_u16(vreinterpretq_u16_s16(a)), vmovn_u16(vreinterpretq_u16_s16(b)))
```

<a id="sym-1794791"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 524 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pcast(const Packet4s & a,const Packet4s & b)
```

Границы Ctags · строки 524–526

```
525 Возвращает vmovn_u16(vcombine_u16(vreinterpret_u16_s16(a), vreinterpret_u16_s16(b)))
```

<a id="sym-1794792"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 536 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet8us & a)
```

Границы Ctags · строки 536–539

```
538 Возвращает vcvtq_f32_u32(vmovl_u16(vget_low_u16(a)))
```

<a id="sym-1794793"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 541 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pcast(const Packet4us & a)
```

Границы Ctags · строки 541–544

```
543 Возвращает vcvt_f32_u32(vget_low_u32(vmovl_u16(a)))
```

<a id="sym-1794794"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 551 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcast(const Packet8us & a)
```

Границы Ctags · строки 551–554

```
553 Возвращает vmovl_u32(vget_low_u32(vmovl_u16(vget_low_u16(a))))
```

<a id="sym-1794795"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 561 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcast(const Packet8us & a)
```

Границы Ctags · строки 561–563

```
562 Возвращает vreinterpretq_s64_u64(pcast<Packet8us, Packet2ul>(a))
```

<a id="sym-1794796"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 570 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcast(const Packet8us & a)
```

Границы Ctags · строки 570–573

```
572 Возвращает vmovl_u16(vget_low_u16(a))
```

<a id="sym-1794797"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 575 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pcast(const Packet4us & a)
```

Границы Ctags · строки 575–578

```
577 Возвращает vget_low_u32(vmovl_u16(a))
```

<a id="sym-1794798"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 585 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet8us & a)
```

Границы Ctags · строки 585–587

```
586 Возвращает vreinterpretq_s32_u32(pcast<Packet8us, Packet4ui>(a))
```

<a id="sym-1794799"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 589 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pcast(const Packet4us & a)
```

Границы Ctags · строки 589–591

```
590 Возвращает vreinterpret_s32_u32(pcast<Packet4us, Packet2ui>(a))
```

<a id="sym-1794800"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 598 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcast(const Packet8us & a)
```

Границы Ctags · строки 598–600

```
599 Возвращает a
```

<a id="sym-1794801"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 602 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pcast(const Packet4us & a)
```

Границы Ctags · строки 602–604

```
603 Возвращает a
```

<a id="sym-1794802"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 611 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcast(const Packet8us & a)
```

Возвращает результат vreinterpretq_s16_u16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 611–613

```
612 Возвращает vreinterpretq_s16_u16(a)
```

<a id="sym-1794803"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 615 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pcast(const Packet4us & a)
```

Возвращает результат vreinterpret_s16_u16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 615–617

```
616 Возвращает vreinterpret_s16_u16(a)
```

<a id="sym-1794804"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 624 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcast(const Packet8us & a,const Packet8us & b)
```

Границы Ctags · строки 624–626

```
625 Возвращает vcombine_u8(vmovn_u16(a), vmovn_u16(b))
```

<a id="sym-1794805"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 628 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pcast(const Packet4us & a,const Packet4us & b)
```

Границы Ctags · строки 628–630

```
629 Возвращает vmovn_u16(vcombine_u16(a, b))
```

<a id="sym-1794806"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 637 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcast(const Packet8us & a,const Packet8us & b)
```

Границы Ctags · строки 637–639

```
638 Возвращает vreinterpretq_s8_u8(pcast<Packet8us, Packet16uc>(a, b))
```

<a id="sym-1794807"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 641 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pcast(const Packet4us & a,const Packet4us & b)
```

Границы Ctags · строки 641–643

```
642 Возвращает vreinterpret_s8_u8(pcast<Packet4us, Packet8uc>(a, b))
```

<a id="sym-1794808"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 653 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet4i & a)
```

Возвращает результат vcvtq_f32_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 653–655

```
654 Возвращает vcvtq_f32_s32(a)
```

<a id="sym-1794809"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 657 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pcast(const Packet2i & a)
```

Возвращает результат vcvt_f32_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 657–659

```
658 Возвращает vcvt_f32_s32(a)
```

<a id="sym-1794810"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 666 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcast(const Packet4i & a)
```

Границы Ctags · строки 666–669

```
668 Возвращает vmovl_s32(vget_low_s32(a))
```

<a id="sym-1794811"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 676 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcast(const Packet4i & a)
```

Границы Ctags · строки 676–678

```
677 Возвращает vreinterpretq_u64_s64(pcast<Packet4i, Packet2l>(a))
```

<a id="sym-1794812"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 685 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet4i & a)
```

Границы Ctags · строки 685–687

```
686 Возвращает a
```

<a id="sym-1794813"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 689 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pcast(const Packet2i & a)
```

Границы Ctags · строки 689–691

```
690 Возвращает a
```

<a id="sym-1794814"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 698 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcast(const Packet4i & a)
```

Возвращает результат vreinterpretq_u32_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 698–700

```
699 Возвращает vreinterpretq_u32_s32(a)
```

<a id="sym-1794815"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 702 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pcast(const Packet2i & a)
```

Возвращает результат vreinterpret_u32_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 702–704

```
703 Возвращает vreinterpret_u32_s32(a)
```

<a id="sym-1794816"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 711 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcast(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 711–713

```
712 Возвращает vcombine_s16(vmovn_s32(a), vmovn_s32(b))
```

<a id="sym-1794817"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 715 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pcast(const Packet2i & a,const Packet2i & b)
```

Границы Ctags · строки 715–717

```
716 Возвращает vmovn_s32(vcombine_s32(a, b))
```

<a id="sym-1794818"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 724 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcast(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 724–726

```
725 Возвращает vcombine_u16(vmovn_u32(vreinterpretq_u32_s32(a)), vmovn_u32(vreinterpretq_u32_s32(b)))
```

<a id="sym-1794819"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 728 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pcast(const Packet2i & a,const Packet2i & b)
```

Границы Ctags · строки 728–730

```
729 Возвращает vmovn_u32(vreinterpretq_u32_s32(vcombine_s32(a, b)))
```

<a id="sym-1794820"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 737 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcast(const Packet4i & a,const Packet4i & b,const Packet4i & c,const Packet4i & d)
```

Границы Ctags · строки 737–742

```
739 Объявляет — const int16x8_t ab_s16 = pcast<Packet4i, Packet8s>(a, b);
740 Объявляет — const int16x8_t cd_s16 = pcast<Packet4i, Packet8s>(c, d);
741 Возвращает vcombine_s8(vmovn_s16(ab_s16), vmovn_s16(cd_s16))
```

<a id="sym-1794821"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 744 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pcast(const Packet2i & a,const Packet2i & b,const Packet2i & c,const Packet2i & d)
```

Границы Ctags · строки 744–749

```
746 Объявляет — const int16x4_t ab_s16 = vmovn_s32(vcombine_s32(a, b));
747 Объявляет — const int16x4_t cd_s16 = vmovn_s32(vcombine_s32(c, d));
748 Возвращает vmovn_s16(vcombine_s16(ab_s16, cd_s16))
```

<a id="sym-1794822"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 756 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcast(const Packet4i & a,const Packet4i & b,const Packet4i & c,const Packet4i & d)
```

Границы Ctags · строки 756–761

```
758 Объявляет — const uint16x8_t ab_u16 = pcast<Packet4i, Packet8us>(a, b);
759 Объявляет — const uint16x8_t cd_u16 = pcast<Packet4i, Packet8us>(c, d);
760 Возвращает vcombine_u8(vmovn_u16(ab_u16), vmovn_u16(cd_u16))
```

<a id="sym-1794823"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 763 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pcast(const Packet2i & a,const Packet2i & b,const Packet2i & c,const Packet2i & d)
```

Границы Ctags · строки 763–768

```
765 Объявляет — const uint16x4_t ab_u16 = pcast<Packet2i, Packet4us>(a, b);
766 Объявляет — const uint16x4_t cd_u16 = pcast<Packet2i, Packet4us>(c, d);
767 Возвращает vmovn_u16(vcombine_u16(ab_u16, cd_u16))
```

<a id="sym-1794824"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 778 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet4ui & a)
```

Возвращает результат vcvtq_f32_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 778–780

```
779 Возвращает vcvtq_f32_u32(a)
```

<a id="sym-1794825"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 782 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pcast(const Packet2ui & a)
```

Возвращает результат vcvt_f32_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 782–784

```
783 Возвращает vcvt_f32_u32(a)
```

<a id="sym-1794826"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 791 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcast(const Packet4ui & a)
```

Границы Ctags · строки 791–794

```
793 Возвращает vmovl_u32(vget_low_u32(a))
```

<a id="sym-1794827"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 801 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcast(const Packet4ui & a)
```

Границы Ctags · строки 801–803

```
802 Возвращает vreinterpretq_s64_u64(pcast<Packet4ui, Packet2ul>(a))
```

<a id="sym-1794828"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 810 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcast(const Packet4ui & a)
```

Границы Ctags · строки 810–812

```
811 Возвращает a
```

<a id="sym-1794829"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 814 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pcast(const Packet2ui & a)
```

Границы Ctags · строки 814–816

```
815 Возвращает a
```

<a id="sym-1794830"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 823 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet4ui & a)
```

Возвращает результат vreinterpretq_s32_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 823–825

```
824 Возвращает vreinterpretq_s32_u32(a)
```

<a id="sym-1794831"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 827 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pcast(const Packet2ui & a)
```

Возвращает результат vreinterpret_s32_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 827–829

```
828 Возвращает vreinterpret_s32_u32(a)
```

<a id="sym-1794832"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 836 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcast(const Packet4ui & a,const Packet4ui & b)
```

Границы Ctags · строки 836–838

```
837 Возвращает vcombine_u16(vmovn_u32(a), vmovn_u32(b))
```

<a id="sym-1794833"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 840 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pcast(const Packet2ui & a,const Packet2ui & b)
```

Границы Ctags · строки 840–842

```
841 Возвращает vmovn_u32(vcombine_u32(a, b))
```

<a id="sym-1794834"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 849 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcast(const Packet4ui & a,const Packet4ui & b)
```

Границы Ctags · строки 849–851

```
850 Возвращает vreinterpretq_s16_u16(pcast<Packet4ui, Packet8us>(a, b))
```

<a id="sym-1794835"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 853 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pcast(const Packet2ui & a,const Packet2ui & b)
```

Границы Ctags · строки 853–855

```
854 Возвращает vreinterpret_s16_u16(pcast<Packet2ui, Packet4us>(a, b))
```

<a id="sym-1794836"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 862 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcast(const Packet4ui & a,const Packet4ui & b,const Packet4ui & c,const Packet4ui & d)
```

Границы Ctags · строки 862–867

```
864 Объявляет — const uint16x8_t ab_u16 = vcombine_u16(vmovn_u32(a), vmovn_u32(b));
865 Объявляет — const uint16x8_t cd_u16 = vcombine_u16(vmovn_u32(c), vmovn_u32(d));
866 Возвращает vcombine_u8(vmovn_u16(ab_u16), vmovn_u16(cd_u16))
```

<a id="sym-1794837"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 869 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pcast(const Packet2ui & a,const Packet2ui & b,const Packet2ui & c,const Packet2ui & d)
```

Границы Ctags · строки 869–874

```
871 Объявляет — const uint16x4_t ab_u16 = vmovn_u32(vcombine_u32(a, b));
872 Объявляет — const uint16x4_t cd_u16 = vmovn_u32(vcombine_u32(c, d));
873 Возвращает vmovn_u16(vcombine_u16(ab_u16, cd_u16))
```

<a id="sym-1794838"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 881 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcast(const Packet4ui & a,const Packet4ui & b,const Packet4ui & c,const Packet4ui & d)
```

Границы Ctags · строки 881–884

```
883 Возвращает vreinterpretq_s8_u8(pcast<Packet4ui, Packet16uc>(a, b, c, d))
```

<a id="sym-1794839"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 886 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pcast(const Packet2ui & a,const Packet2ui & b,const Packet2ui & c,const Packet2ui & d)
```

Границы Ctags · строки 886–889

```
888 Возвращает vreinterpret_s8_u8(pcast<Packet2ui, Packet8uc>(a, b, c, d))
```

<a id="sym-1794840"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 899 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet2l & a,const Packet2l & b)
```

Границы Ctags · строки 899–901

```
900 Возвращает vcvtq_f32_s32(vcombine_s32(vmovn_s64(a), vmovn_s64(b)))
```

<a id="sym-1794841"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 908 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcast(const Packet2l & a)
```

Границы Ctags · строки 908–910

```
909 Возвращает a
```

<a id="sym-1794842"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 917 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcast(const Packet2l & a)
```

Возвращает результат vreinterpretq_u64_s64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 917–919

```
918 Возвращает vreinterpretq_u64_s64(a)
```

<a id="sym-1794843"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 926 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet2l & a,const Packet2l & b)
```

Границы Ctags · строки 926–928

```
927 Возвращает vcombine_s32(vmovn_s64(a), vmovn_s64(b))
```

<a id="sym-1794844"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 935 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcast(const Packet2l & a,const Packet2l & b)
```

Границы Ctags · строки 935–937

```
936 Возвращает vcombine_u32(vmovn_u64(vreinterpretq_u64_s64(a)), vmovn_u64(vreinterpretq_u64_s64(b)))
```

<a id="sym-1794845"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 944 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcast(const Packet2l & a,const Packet2l & b,const Packet2l & c,const Packet2l & d)
```

Границы Ctags · строки 944–949

```
946 Объявляет — const int32x4_t ab_s32 = pcast<Packet2l, Packet4i>(a, b);
947 Объявляет — const int32x4_t cd_s32 = pcast<Packet2l, Packet4i>(c, d);
948 Возвращает vcombine_s16(vmovn_s32(ab_s32), vmovn_s32(cd_s32))
```

<a id="sym-1794846"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 956 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcast(const Packet2l & a,const Packet2l & b,const Packet2l & c,const Packet2l & d)
```

Границы Ctags · строки 956–961

```
958 Объявляет — const uint32x4_t ab_u32 = pcast<Packet2l, Packet4ui>(a, b);
959 Объявляет — const uint32x4_t cd_u32 = pcast<Packet2l, Packet4ui>(c, d);
960 Возвращает vcombine_u16(vmovn_u32(ab_u32), vmovn_u32(cd_u32))
```

<a id="sym-1794847"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 968 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcast(const Packet2l & a,const Packet2l & b,const Packet2l & c,const Packet2l & d,const Packet2l & e,const Packet2l & f,const Packet2l & g,const Packet2l & h)
```

Границы Ctags · строки 968–974

```
971 Объявляет — const int16x8_t abcd_s16 = pcast<Packet2l, Packet8s>(a, b, c, d);
972 Объявляет — const int16x8_t efgh_s16 = pcast<Packet2l, Packet8s>(e, f, g, h);
973 Возвращает vcombine_s8(vmovn_s16(abcd_s16), vmovn_s16(efgh_s16))
```

<a id="sym-1794848"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 981 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcast(const Packet2l & a,const Packet2l & b,const Packet2l & c,const Packet2l & d,const Packet2l & e,const Packet2l & f,const Packet2l & g,const Packet2l & h)
```

Границы Ctags · строки 981–987

```
984 Объявляет — const uint16x8_t abcd_u16 = pcast<Packet2l, Packet8us>(a, b, c, d);
985 Объявляет — const uint16x8_t efgh_u16 = pcast<Packet2l, Packet8us>(e, f, g, h);
986 Возвращает vcombine_u8(vmovn_u16(abcd_u16), vmovn_u16(efgh_u16))
```

<a id="sym-1794849"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 997 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet2ul & a,const Packet2ul & b)
```

Границы Ctags · строки 997–999

```
998 Возвращает vcvtq_f32_u32(vcombine_u32(vmovn_u64(a), vmovn_u64(b)))
```

<a id="sym-1794850"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1006 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcast(const Packet2ul & a)
```

Границы Ctags · строки 1006–1008

```
1007 Возвращает a
```

<a id="sym-1794851"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1015 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcast(const Packet2ul & a)
```

Возвращает результат vreinterpretq_s64_u64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1015–1017

```
1016 Возвращает vreinterpretq_s64_u64(a)
```

<a id="sym-1794852"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1024 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcast(const Packet2ul & a,const Packet2ul & b)
```

Границы Ctags · строки 1024–1026

```
1025 Возвращает vcombine_u32(vmovn_u64(a), vmovn_u64(b))
```

<a id="sym-1794853"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1033 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet2ul & a,const Packet2ul & b)
```

Границы Ctags · строки 1033–1035

```
1034 Возвращает vreinterpretq_s32_u32(pcast<Packet2ul, Packet4ui>(a, b))
```

<a id="sym-1794854"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1042 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcast(const Packet2ul & a,const Packet2ul & b,const Packet2ul & c,const Packet2ul & d)
```

Границы Ctags · строки 1042–1047

```
1044 Объявляет — const uint16x4_t ab_u16 = vmovn_u32(vcombine_u32(vmovn_u64(a), vmovn_u64(b)));
1045 Объявляет — const uint16x4_t cd_u16 = vmovn_u32(vcombine_u32(vmovn_u64(c), vmovn_u64(d)));
1046 Возвращает vcombine_u16(ab_u16, cd_u16)
```

<a id="sym-1794855"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1054 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcast(const Packet2ul & a,const Packet2ul & b,const Packet2ul & c,const Packet2ul & d)
```

Границы Ctags · строки 1054–1057

```
1056 Возвращает vreinterpretq_s16_u16(pcast<Packet2ul, Packet8us>(a, b, c, d))
```

<a id="sym-1794856"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1064 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcast(const Packet2ul & a,const Packet2ul & b,const Packet2ul & c,const Packet2ul & d,const Packet2ul & e,const Packet2ul & f,const Packet2ul & g,const Packet2ul & h)
```

Границы Ctags · строки 1064–1070

```
1067 Объявляет — const uint16x8_t abcd_u16 = pcast<Packet2ul, Packet8us>(a, b, c, d);
1068 Объявляет — const uint16x8_t efgh_u16 = pcast<Packet2ul, Packet8us>(e, f, g, h);
1069 Возвращает vcombine_u8(vmovn_u16(abcd_u16), vmovn_u16(efgh_u16))
```

<a id="sym-1794857"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1077 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcast(const Packet2ul & a,const Packet2ul & b,const Packet2ul & c,const Packet2ul & d,const Packet2ul & e,const Packet2ul & f,const Packet2ul & g,const Packet2ul & h)
```

Границы Ctags · строки 1077–1081

```
1080 Возвращает vreinterpretq_s8_u8(pcast<Packet2ul, Packet16uc>(a, b, c, d, e, f, g, h))
```

<a id="sym-1794858"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1087 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::preinterpret(const Packet2i & a)
```

Возвращает результат vreinterpret_f32_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1089

```
1088 Возвращает vreinterpret_f32_s32(a)
```

<a id="sym-1794859"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1091 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::preinterpret(const Packet2ui & a)
```

Возвращает результат vreinterpret_f32_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1091–1093

```
1092 Возвращает vreinterpret_f32_u32(a)
```

<a id="sym-1794860"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1095 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::preinterpret(const Packet4i & a)
```

Возвращает результат vreinterpretq_f32_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1095–1097

```
1096 Возвращает vreinterpretq_f32_s32(a)
```

<a id="sym-1794861"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1099 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::preinterpret(const Packet4ui & a)
```

Возвращает результат vreinterpretq_f32_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1101

```
1100 Возвращает vreinterpretq_f32_u32(a)
```

<a id="sym-1794862"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1104 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::preinterpret(const Packet4uc & a)
```

AST · строки 1104–1106

```
1105 Возвращает static_cast<Packet4c>(a)
```

<a id="sym-1794863"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1108 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::preinterpret(const Packet8uc & a)
```

Возвращает результат vreinterpret_s8_u8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1108–1110

```
1109 Возвращает vreinterpret_s8_u8(a)
```

<a id="sym-1794864"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1112 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::preinterpret(const Packet16uc & a)
```

Возвращает результат vreinterpretq_s8_u8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1112–1114

```
1113 Возвращает vreinterpretq_s8_u8(a)
```

<a id="sym-1794865"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1117 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::preinterpret(const Packet4c & a)
```

AST · строки 1117–1119

```
1118 Возвращает static_cast<Packet4uc>(a)
```

<a id="sym-1794866"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1121 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::preinterpret(const Packet8c & a)
```

Возвращает результат vreinterpret_u8_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1121–1123

```
1122 Возвращает vreinterpret_u8_s8(a)
```

<a id="sym-1794867"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1125 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::preinterpret(const Packet16c & a)
```

Возвращает результат vreinterpretq_u8_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1125–1127

```
1126 Возвращает vreinterpretq_u8_s8(a)
```

<a id="sym-1794868"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1130 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::preinterpret(const Packet4us & a)
```

Возвращает результат vreinterpret_s16_u16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1130–1132

```
1131 Возвращает vreinterpret_s16_u16(a)
```

<a id="sym-1794869"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1134 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::preinterpret(const Packet8us & a)
```

Возвращает результат vreinterpretq_s16_u16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1134–1136

```
1135 Возвращает vreinterpretq_s16_u16(a)
```

<a id="sym-1794870"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1139 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::preinterpret(const Packet4s & a)
```

Возвращает результат vreinterpret_u16_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1139–1141

```
1140 Возвращает vreinterpret_u16_s16(a)
```

<a id="sym-1794871"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1143 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::preinterpret(const Packet8s & a)
```

Возвращает результат vreinterpretq_u16_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1143–1145

```
1144 Возвращает vreinterpretq_u16_s16(a)
```

<a id="sym-1794872"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1148 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::preinterpret(const Packet2f & a)
```

Возвращает результат vreinterpret_s32_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1148–1150

```
1149 Возвращает vreinterpret_s32_f32(a)
```

<a id="sym-1794873"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1152 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::preinterpret(const Packet2ui & a)
```

Возвращает результат vreinterpret_s32_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1152–1154

```
1153 Возвращает vreinterpret_s32_u32(a)
```

<a id="sym-1794874"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1156 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::preinterpret(const Packet4f & a)
```

Возвращает результат vreinterpretq_s32_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1156–1158

```
1157 Возвращает vreinterpretq_s32_f32(a)
```

<a id="sym-1794875"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1160 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::preinterpret(const Packet4ui & a)
```

Возвращает результат vreinterpretq_s32_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1160–1162

```
1161 Возвращает vreinterpretq_s32_u32(a)
```

<a id="sym-1794876"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1165 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::preinterpret(const Packet2f & a)
```

Возвращает результат vreinterpret_u32_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1165–1167

```
1166 Возвращает vreinterpret_u32_f32(a)
```

<a id="sym-1794877"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1169 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::preinterpret(const Packet2i & a)
```

Возвращает результат vreinterpret_u32_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1169–1171

```
1170 Возвращает vreinterpret_u32_s32(a)
```

<a id="sym-1794878"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1173 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::preinterpret(const Packet4f & a)
```

Возвращает результат vreinterpretq_u32_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1173–1175

```
1174 Возвращает vreinterpretq_u32_f32(a)
```

<a id="sym-1794879"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1177 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::preinterpret(const Packet4i & a)
```

Возвращает результат vreinterpretq_u32_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1177–1179

```
1178 Возвращает vreinterpretq_u32_s32(a)
```

<a id="sym-1794880"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1182 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::preinterpret(const Packet2ul & a)
```

Возвращает результат vreinterpretq_s64_u64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1182–1184

```
1183 Возвращает vreinterpretq_s64_u64(a)
```

<a id="sym-1794881"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1186 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::preinterpret(const Packet2l & a)
```

Возвращает результат vreinterpretq_u64_s64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1186–1188

```
1187 Возвращает vreinterpretq_u64_s64(a)
```

<a id="sym-1794882"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1201 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcast(const Packet2d & a)
```

Границы Ctags · строки 1201–1203

```
1202 Возвращает a
```

<a id="sym-1794883"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1210 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcast(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 1210–1212

```
1211 Возвращает vcombine_f32(vcvt_f32_f64(a), vcvt_f32_f64(b))
```

<a id="sym-1794884"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1219 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcast(const Packet2d & a)
```

Возвращает результат vcvtq_s64_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1219–1221

```
1220 Возвращает vcvtq_s64_f64(a)
```

<a id="sym-1794885"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1228 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pcast(const Packet2d & a)
```

Возвращает результат vcvtq_u64_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1228–1230

```
1229 Возвращает vcvtq_u64_f64(a)
```

<a id="sym-1794886"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1237 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcast(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 1237–1239

```
1238 Возвращает vcombine_s32(vmovn_s64(vcvtq_s64_f64(a)), vmovn_s64(vcvtq_s64_f64(b)))
```

<a id="sym-1794887"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1246 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcast(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 1246–1248

```
1247 Возвращает vcombine_u32(vmovn_u64(vcvtq_u64_f64(a)), vmovn_u64(vcvtq_u64_f64(b)))
```

<a id="sym-1794888"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1255 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcast(const Packet2d & a,const Packet2d & b,const Packet2d & c,const Packet2d & d)
```

Границы Ctags · строки 1255–1260

```
1257 Объявляет — const int32x4_t ab_s32 = pcast<Packet2d, Packet4i>(a, b);
1258 Объявляет — const int32x4_t cd_s32 = pcast<Packet2d, Packet4i>(c, d);
1259 Возвращает vcombine_s16(vmovn_s32(ab_s32), vmovn_s32(cd_s32))
```

<a id="sym-1794889"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1267 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcast(const Packet2d & a,const Packet2d & b,const Packet2d & c,const Packet2d & d)
```

Границы Ctags · строки 1267–1272

```
1269 Объявляет — const uint32x4_t ab_u32 = pcast<Packet2d, Packet4ui>(a, b);
1270 Объявляет — const uint32x4_t cd_u32 = pcast<Packet2d, Packet4ui>(c, d);
1271 Возвращает vcombine_u16(vmovn_u32(ab_u32), vmovn_u32(cd_u32))
```

<a id="sym-1794890"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1279 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcast(const Packet2d & a,const Packet2d & b,const Packet2d & c,const Packet2d & d,const Packet2d & e,const Packet2d & f,const Packet2d & g,const Packet2d & h)
```

Границы Ctags · строки 1279–1285

```
1282 Объявляет — const int16x8_t abcd_s16 = pcast<Packet2d, Packet8s>(a, b, c, d);
1283 Объявляет — const int16x8_t efgh_s16 = pcast<Packet2d, Packet8s>(e, f, g, h);
1284 Возвращает vcombine_s8(vmovn_s16(abcd_s16), vmovn_s16(efgh_s16))
```

<a id="sym-1794891"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1292 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcast(const Packet2d & a,const Packet2d & b,const Packet2d & c,const Packet2d & d,const Packet2d & e,const Packet2d & f,const Packet2d & g,const Packet2d & h)
```

Границы Ctags · строки 1292–1298

```
1295 Объявляет — const uint16x8_t abcd_u16 = pcast<Packet2d, Packet8us>(a, b, c, d);
1296 Объявляет — const uint16x8_t efgh_u16 = pcast<Packet2d, Packet8us>(e, f, g, h);
1297 Возвращает vcombine_u8(vmovn_u16(abcd_u16), vmovn_u16(efgh_u16))
```

<a id="sym-1794892"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1305 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcast(const Packet4f & a)
```

Границы Ctags · строки 1305–1308

```
1307 Возвращает vcvt_f64_f32(vget_low_f32(a))
```

<a id="sym-1794893"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1315 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcast(const Packet16c & a)
```

Границы Ctags · строки 1315–1318

```
1317 Возвращает vcvt_f64_f32(pcast<Packet8c, Packet2f>(vget_low_s8(a)))
```

<a id="sym-1794894"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1325 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcast(const Packet16uc & a)
```

Границы Ctags · строки 1325–1328

```
1327 Возвращает vcvt_f64_f32(pcast<Packet8uc, Packet2f>(vget_low_u8(a)))
```

<a id="sym-1794895"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1335 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcast(const Packet8s & a)
```

Границы Ctags · строки 1335–1338

```
1337 Возвращает vcvt_f64_f32(pcast<Packet4s, Packet2f>(vget_low_s16(a)))
```

<a id="sym-1794896"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1345 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcast(const Packet8us & a)
```

Границы Ctags · строки 1345–1348

```
1347 Возвращает vcvt_f64_f32(pcast<Packet4us, Packet2f>(vget_low_u16(a)))
```

<a id="sym-1794897"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1355 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcast(const Packet4i & a)
```

Границы Ctags · строки 1355–1358

```
1357 Возвращает vcvtq_f64_s64(vmovl_s32(vget_low_s32(a)))
```

<a id="sym-1794898"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1365 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcast(const Packet4ui & a)
```

Границы Ctags · строки 1365–1368

```
1367 Возвращает vcvtq_f64_u64(vmovl_u32(vget_low_u32(a)))
```

<a id="sym-1794899"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1375 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcast(const Packet2l & a)
```

Возвращает результат vcvtq_f64_s64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1375–1377

```
1376 Возвращает vcvtq_f64_s64(a)
```

<a id="sym-1794900"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1384 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pcast(const Packet2ul & a)
```

Возвращает результат vcvtq_f64_u64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1384–1386

```
1385 Возвращает vcvtq_f64_u64(a)
```

<a id="sym-1794901"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1389 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::preinterpret(const Packet2l & a)
```

Возвращает результат vreinterpretq_f64_s64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1389–1391

```
1390 Возвращает vreinterpretq_f64_s64(a)
```

<a id="sym-1794902"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1393 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::preinterpret(const Packet2ul & a)
```

Возвращает результат vreinterpretq_f64_u64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1393–1395

```
1394 Возвращает vreinterpretq_f64_u64(a)
```

<a id="sym-1794903"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1397 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::preinterpret(const Packet2d & a)
```

Возвращает результат vreinterpretq_s64_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1397–1399

```
1398 Возвращает vreinterpretq_s64_f64(a)
```

<a id="sym-1794904"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1401 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::preinterpret(const Packet2d & a)
```

Возвращает результат vreinterpretq_u64_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1401–1403

```
1402 Возвращает vreinterpretq_u64_f64(a)
```

<a id="sym-1794905"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1405 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::preinterpret(const Packet4i & a)
```

Возвращает результат vreinterpretq_f64_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1405–1407

```
1406 Возвращает vreinterpretq_f64_s32(a)
```

<a id="sym-1794906"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/TypeCasting.h, строка 1409 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::preinterpret(const Packet2d & a)
```

Возвращает результат vreinterpretq_s32_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1409–1411

```
1410 Возвращает vreinterpretq_s32_f64(a)
```

<a id="sym-1794907"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 20 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1794908"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 21 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf(const __m128 & a)
```

Границы Ctags · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1794909"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 67 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::padd(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 67–67

```
67 Возвращает Packet2cf(_mm_add_ps(a.v,b.v))
```

<a id="sym-1794910"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 68 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::psub(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 68–68

```
68 Возвращает Packet2cf(_mm_sub_ps(a.v,b.v))
```

<a id="sym-1794911"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 70 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pnegate(const Packet2cf & a)
```

AST · строки 70–74

```
72 Объявляет — const __m128 mask = _mm_castsi128_ps(_mm_setr_epi32(0x80000000,0x80000000,0x80000000,0x80000000));
73 Возвращает Packet2cf(_mm_xor_ps(a.v,mask))
```

<a id="sym-1794912"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 75 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pconj(const Packet2cf & a)
```

AST · строки 75–79

```
77 Объявляет — const __m128 mask = _mm_castsi128_ps(_mm_setr_epi32(0x00000000,0x80000000,0x00000000,0x80000000));
78 Возвращает Packet2cf(_mm_xor_ps(a.v,mask))
```

<a id="sym-1794913"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 81 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pmul(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 81–96

```
83 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE3
84   Возвращает Packet2cf(_mm_addsub_ps(_mm_mul_ps(_mm_moveldup_ps(a.v), b.v), _mm_mul_ps(_mm_movehdup_ps(a.v), vec4f_swizzle1(b.v, 1, 0, 3, 2))))
90   Ветка препроцессора — #else
91     Объявляет — const __m128 mask = _mm_castsi128_ps(_mm_setr_epi32(0x80000000,0x00000000,0x80000000,0x00000000));
92     Возвращает Packet2cf(_mm_add_ps(_mm_mul_ps(vec4f_swizzle1(a.v, 0, 0, 2, 2), b.v), _mm_xor_ps(_mm_mul_ps(vec4f_swizzle1(a.v, 1, 1, 3, 3), vec4f_swizzle1(b.v, 1, 0, 3, 2)), mask)))
```

<a id="sym-1794914"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 98 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::ptrue(const Packet2cf & a)
```

Границы Ctags · строки 98–98

```
98 Возвращает Packet2cf(ptrue(Packet4f(a.v)))
```

<a id="sym-1794915"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 99 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pand(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 99–99

```
99 Возвращает Packet2cf(_mm_and_ps(a.v,b.v))
```

<a id="sym-1794916"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 100 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::por(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 100–100

```
100 Возвращает Packet2cf(_mm_or_ps(a.v,b.v))
```

<a id="sym-1794917"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 101 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pxor(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 101–101

```
101 Возвращает Packet2cf(_mm_xor_ps(a.v,b.v))
```

<a id="sym-1794918"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 102 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pandnot(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 102–102

```
102 Возвращает Packet2cf(_mm_andnot_ps(b.v,a.v))
```

<a id="sym-1794919"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 104 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pload(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 104–104

```
104 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet2cf(pload<Packet4f>(&numext::real_ref(*from)));
```

<a id="sym-1794920"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 105 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::ploadu(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 105–105

```
105 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet2cf(ploadu<Packet4f>(&numext::real_ref(*from)));
```

<a id="sym-1794921"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 107 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pset1(const std::complex<float> & from)
```

Границы Ctags · строки 107–117

```
109 Объявляет — Packet2cf res;
110 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE3
111   Записывает в res.v значение _mm_castpd_ps(_mm_loaddup_pd(reinterpret_cast<double const*>(&from)))
112   Ветка препроцессора — #else
113     Записывает в res.v значение _mm_castpd_ps(_mm_load_sd(reinterpret_cast<double const*>(&from)))
114     Записывает в res.v значение _mm_movelh_ps(res.v, res.v)
116 Возвращает res
```

<a id="sym-1794922"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 119 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::ploaddup(const std::complex<float> * from)
```

Границы Ctags · строки 119–119

```
119 Возвращает pset1<Packet2cf>(*from)
```

<a id="sym-1794923"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 121 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<float> * to,const Packet2cf & from)
```

AST · строки 121–121

```
121 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore(&numext::real_ref(*to), Packet4f(from.v));
```

<a id="sym-1794924"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 122 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<float> * to,const Packet2cf & from)
```

AST · строки 122–122

```
122 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu(&numext::real_ref(*to), Packet4f(from.v));
```

<a id="sym-1794925"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 125 · function

```
EIGEN_DEVICE_FUNC Packet2cf Eigen::internal::pgather(const std::complex<float> * from,Index stride)
```

Границы Ctags · строки 125–129

```
127 Возвращает Packet2cf(_mm_set_ps(std::imag(from[1*stride]), std::real(from[1*stride]), std::imag(from[0*stride]), std::real(from[0*stride])))
```

<a id="sym-1794926"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 131 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<float> * to,const Packet2cf & from,Index stride)
```

AST · строки 131–137

```
133 Записывает в to[stride*0] значение std::complex<float>(_mm_cvtss_f32(_mm_shuffle_ps(from.v, from.v, 0)), _mm_cvtss_f32(_mm_shuffle_ps(from.v, from.v, 1)))
135 Записывает в to[stride*1] значение std::complex<float>(_mm_cvtss_f32(_mm_shuffle_ps(from.v, from.v, 2)), _mm_cvtss_f32(_mm_shuffle_ps(from.v, from.v, 3)))
```

<a id="sym-1794927"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 139 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const std::complex<float> * addr)
```

AST · строки 139–139

```
139 Вызывает _mm_prefetch((SsePrefetchPtrType)(addr), _MM_HINT_T0)
```

<a id="sym-1794928"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 141 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::pfirst(const Packet2cf & a)
```

Границы Ctags с фрагментами · строки 141–154

```
143 Ветка препроцессора — #if EIGEN_GNUC_AT_MOST(4,3)
146   Объявляет — EIGEN_ALIGN16 std::complex<float> res[2];
147   Вызывает _mm_store_ps((float*)res, a.v)
148   Возвращает res[0]
149   Ветка препроцессора — #else
150     Объявляет — std::complex<float> res;
151     Вызывает _mm_storel_pi((__m64*)&res, a.v)
152     Возвращает res
```

<a id="sym-1794929"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 156 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::preverse(const Packet2cf & a)
```

AST · строки 156–156

```
156 Возвращает Packet2cf(_mm_castpd_ps(preverse(Packet2d(_mm_castps_pd(a.v)))))
```

<a id="sym-1794930"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 158 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux(const Packet2cf & a)
```

Границы Ctags · строки 158–161

```
160 Возвращает pfirst(Packet2cf(_mm_add_ps(a.v, _mm_movehl_ps(a.v,a.v))))
```

<a id="sym-1794931"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 163 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux_mul(const Packet2cf & a)
```

Границы Ctags · строки 163–166

```
165 Возвращает pfirst(pmul(a, Packet2cf(_mm_movehl_ps(a.v,a.v))))
```

<a id="sym-1794932"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 168 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcplxflip(const Packet2cf & x)
```

AST · строки 168–171

```
170 Возвращает Packet2cf(vec4f_swizzle1(x.v, 1, 0, 3, 2))
```

<a id="sym-1794933"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 173 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet2cf,Packet4f)
```

Границы Ctags · строки 173–181

```
178 Объявляет — Packet2cf res = pmul(a, pconj(b));
179 Объявляет — __m128 s = _mm_mul_ps(b.v,b.v);
180 Возвращает Packet2cf(_mm_div_ps(res.v,_mm_add_ps(s,vec4f_swizzle1(s, 1, 0, 3, 2))))
```

<a id="sym-1794934"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 188 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd()
```

AST · строки 188–188

```
188 Пустое тело функции.
```

<a id="sym-1794935"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 189 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd(const __m128d & a)
```

Границы Ctags · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-1794936"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 234 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::padd(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 234–234

```
234 Возвращает Packet1cd(_mm_add_pd(a.v,b.v))
```

<a id="sym-1794937"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 235 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::psub(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 235–235

```
235 Возвращает Packet1cd(_mm_sub_pd(a.v,b.v))
```

<a id="sym-1794938"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 236 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pnegate(const Packet1cd & a)
```

AST · строки 236–236

```
236 Возвращает Packet1cd(pnegate(Packet2d(a.v)))
```

<a id="sym-1794939"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 237 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pconj(const Packet1cd & a)
```

AST · строки 237–241

```
239 Объявляет — const __m128d mask = _mm_castsi128_pd(_mm_set_epi32(0x80000000,0x0,0x0,0x0));
240 Возвращает Packet1cd(_mm_xor_pd(a.v,mask))
```

<a id="sym-1794940"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 243 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pmul(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 243–255

```
245 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_SSE3
246   Возвращает Packet1cd(_mm_addsub_pd(_mm_mul_pd(_mm_movedup_pd(a.v), b.v), _mm_mul_pd(vec2d_swizzle1(a.v, 1, 1), vec2d_swizzle1(b.v, 1, 0))))
249   Ветка препроцессора — #else
250     Объявляет — const __m128d mask = _mm_castsi128_pd(_mm_set_epi32(0x0,0x0,0x80000000,0x0));
251     Возвращает Packet1cd(_mm_add_pd(_mm_mul_pd(vec2d_swizzle1(a.v, 0, 0), b.v), _mm_xor_pd(_mm_mul_pd(vec2d_swizzle1(a.v, 1, 1), vec2d_swizzle1(b.v, 1, 0)), mask)))
```

<a id="sym-1794941"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 257 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::ptrue(const Packet1cd & a)
```

Границы Ctags · строки 257–257

```
257 Возвращает Packet1cd(ptrue(Packet2d(a.v)))
```

<a id="sym-1794942"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 258 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pand(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 258–258

```
258 Возвращает Packet1cd(_mm_and_pd(a.v,b.v))
```

<a id="sym-1794943"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 259 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::por(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 259–259

```
259 Возвращает Packet1cd(_mm_or_pd(a.v,b.v))
```

<a id="sym-1794944"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 260 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pxor(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 260–260

```
260 Возвращает Packet1cd(_mm_xor_pd(a.v,b.v))
```

<a id="sym-1794945"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 261 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pandnot(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 261–261

```
261 Возвращает Packet1cd(_mm_andnot_pd(b.v,a.v))
```

<a id="sym-1794946"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 264 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pload(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 264–265

```
265 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet1cd(pload<Packet2d>((const double*)from));
```

<a id="sym-1794947"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 266 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::ploadu(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 266–267

```
267 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet1cd(ploadu<Packet2d>((const double*)from));
```

<a id="sym-1794948"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 268 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pset1(const std::complex<double> & from)
```

Границы Ctags · строки 268–269

```
269 Возвращает ploadu<Packet1cd>(&from)
```

<a id="sym-1794949"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 271 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::ploaddup(const std::complex<double> * from)
```

Границы Ctags · строки 271–271

```
271 Возвращает pset1<Packet1cd>(*from)
```

<a id="sym-1794950"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 274 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<double> * to,const Packet1cd & from)
```

AST · строки 274–274

```
274 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore((double*)to, Packet2d(from.v));
```

<a id="sym-1794951"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 275 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<double> * to,const Packet1cd & from)
```

AST · строки 275–275

```
275 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu((double*)to, Packet2d(from.v));
```

<a id="sym-1794952"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 277 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const std::complex<double> * addr)
```

AST · строки 277–277

```
277 Вызывает _mm_prefetch((SsePrefetchPtrType)(addr), _MM_HINT_T0)
```

<a id="sym-1794953"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 279 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::pfirst(const Packet1cd & a)
```

Границы Ctags с фрагментами · строки 279–284

```
281 Объявляет — EIGEN_ALIGN16 double res[2];
282 Вызывает _mm_store_pd(res, a.v)
283 Возвращает std::complex<double>(res[0],res[1])
```

<a id="sym-1794954"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 286 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::preverse(const Packet1cd & a)
```

AST · строки 286–286

```
286 Возвращает a
```

<a id="sym-1794955"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 288 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux(const Packet1cd & a)
```

Возвращает результат pfirst с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 288–291

```
290 Возвращает pfirst(a)
```

<a id="sym-1794956"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 293 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux_mul(const Packet1cd & a)
```

Возвращает результат pfirst с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 293–296

```
295 Возвращает pfirst(a)
```

<a id="sym-1794957"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 298 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet1cd,Packet2d)
```

Границы Ctags · строки 298–306

```
303 Объявляет — Packet1cd res = pmul(a,pconj(b));
304 Объявляет — __m128d s = _mm_mul_pd(b.v,b.v);
305 Возвращает Packet1cd(_mm_div_pd(res.v, _mm_add_pd(s,_mm_shuffle_pd(s, s, 0x1))))
```

<a id="sym-1794958"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 308 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pcplxflip(const Packet1cd & x)
```

AST · строки 308–311

```
310 Возвращает Packet1cd(preverse(Packet2d(x.v)))
```

<a id="sym-1794959"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 314 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet2cf,2> & kernel)
```

AST · строки 314–321

```
315 Объявляет — __m128d w1 = _mm_castps_pd(kernel.packet[0].v);
316 Объявляет — __m128d w2 = _mm_castps_pd(kernel.packet[1].v);
318 Объявляет — __m128 tmp = _mm_castpd_ps(_mm_unpackhi_pd(w1, w2));
319 Записывает в kernel.packet[0].v значение _mm_castpd_ps(_mm_unpacklo_pd(w1, w2))
320 Записывает в kernel.packet[1].v значение tmp
```

<a id="sym-1794960"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 323 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcmp_eq(const Packet2cf & a,const Packet2cf & b)
```

AST · строки 323–327

```
325 Объявляет — __m128 eq = _mm_cmpeq_ps(a.v, b.v);
326 Возвращает Packet2cf(pand<Packet4f>(eq, vec4f_swizzle1(eq, 1, 0, 3, 2)))
```

<a id="sym-1794961"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 329 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pcmp_eq(const Packet1cd & a,const Packet1cd & b)
```

AST · строки 329–333

```
331 Объявляет — __m128d eq = _mm_cmpeq_pd(a.v, b.v);
332 Возвращает Packet1cd(pand<Packet2d>(eq, vec2d_swizzle1(eq, 1, 0)))
```

<a id="sym-1794962"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 335 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pblend(const Selector<2> & ifPacket,const Packet2cf & thenPacket,const Packet2cf & elsePacket)
```

AST · строки 335–338

```
336 Объявляет — __m128d result = pblend<Packet2d>(ifPacket, _mm_castps_pd(thenPacket.v), _mm_castps_pd(elsePacket.v));
337 Возвращает Packet2cf(_mm_castpd_ps(result))
```

<a id="sym-1794963"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 340 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::psqrt(const Packet1cd & a)
```

Границы Ctags · строки 340–342

```
341 Возвращает psqrt_complex<Packet1cd>(a)
```

<a id="sym-1794964"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/Complex.h, строка 344 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::psqrt(const Packet2cf & a)
```

Границы Ctags · строки 344–346

```
345 Возвращает psqrt_complex<Packet2cf>(a)
```

<a id="sym-1794965"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 23 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::plog(const Packet4f & _x)
```

Возвращает результат plog_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–25

```
24 Возвращает plog_float(_x)
```

<a id="sym-1794966"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 28 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::plog(const Packet2d & _x)
```

Возвращает результат plog_double с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–30

```
29 Возвращает plog_double(_x)
```

<a id="sym-1794967"></a>

## Eigen::internal::plog2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 33 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::plog2(const Packet4f & _x)
```

Возвращает результат plog2_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает plog2_float(_x)
```

<a id="sym-1794968"></a>

## Eigen::internal::plog2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 38 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::plog2(const Packet2d & _x)
```

Возвращает результат plog2_double с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–40

```
39 Возвращает plog2_double(_x)
```

<a id="sym-1794969"></a>

## Eigen::internal::plog1p

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 43 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::plog1p(const Packet4f & _x)
```

Возвращает результат generic_plog1p с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–45

```
44 Возвращает generic_plog1p(_x)
```

<a id="sym-1794970"></a>

## Eigen::internal::pexpm1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 48 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::pexpm1(const Packet4f & _x)
```

Возвращает результат generic_expm1 с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает generic_expm1(_x)
```

<a id="sym-1794971"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 53 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::pexp(const Packet4f & _x)
```

Возвращает результат pexp_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает pexp_float(_x)
```

<a id="sym-1794972"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 59 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::pexp(const Packet2d & x)
```

Возвращает результат pexp_double с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает pexp_double(x)
```

<a id="sym-1794973"></a>

## Eigen::internal::psin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 65 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::psin(const Packet4f & _x)
```

Возвращает результат psin_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает psin_float(_x)
```

<a id="sym-1794974"></a>

## Eigen::internal::pcos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 71 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::pcos(const Packet4f & _x)
```

Возвращает результат pcos_float с аргументами _x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает pcos_float(_x)
```

<a id="sym-1794975"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 87 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::psqrt(const Packet4f & _x)
```

AST · строки 87–100

```
89 Объявляет — Packet4f minus_half_x = pmul(_x, pset1<Packet4f>(-0.5f));
90 Объявляет — Packet4f denormal_mask = pandnot( pcmp_lt(_x, pset1<Packet4f>((std::numeric_limits<float>::min)())), pcmp_lt(_x, pzero(_x)));
95 Объявляет — Packet4f x = _mm_rsqrt_ps(_x);
97 Записывает в x значение pmul(x, pmadd(minus_half_x, pmul(x,x), pset1<Packet4f>(1.5f)))
99 Возвращает pandnot(pmul(_x,x), denormal_mask)
```

<a id="sym-1794976"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 105 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::psqrt(const Packet4f & x)
```

Возвращает результат _mm_sqrt_ps с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает _mm_sqrt_ps(x)
```

<a id="sym-1794977"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 110 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::psqrt(const Packet2d & x)
```

Возвращает результат _mm_sqrt_pd с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает _mm_sqrt_pd(x)
```

<a id="sym-1794978"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 113 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet16b Eigen::internal::psqrt(const Packet16b & x)
```

AST · строки 113–113

```
113 Возвращает x
```

<a id="sym-1794979"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 118 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::prsqrt(const Packet4f & _x)
```

AST · строки 118–147

```
119 Вызывает _EIGEN_DECLARE_CONST_Packet4f(one_point_five, 1.5f)
120 Вызывает _EIGEN_DECLARE_CONST_Packet4f(minus_half, -0.5f)
121 Вызывает _EIGEN_DECLARE_CONST_Packet4f_FROM_INT(inf, 0x7f800000u)
122 Вызывает _EIGEN_DECLARE_CONST_Packet4f_FROM_INT(flt_min, 0x00800000u)
124 Объявляет — Packet4f neg_half = pmul(_x, p4f_minus_half);
127 Объявляет — Packet4f lt_min_mask = _mm_cmplt_ps(_x, p4f_flt_min);
128 Объявляет — Packet4f inf_mask = _mm_cmpeq_ps(_x, p4f_inf);
129 Объявляет — Packet4f not_normal_finite_mask = _mm_or_ps(lt_min_mask, inf_mask);
132 Объявляет — Packet4f y_approx = _mm_rsqrt_ps(_x);
138 Объявляет — Packet4f y_newton = pmul( y_approx, pmadd(y_approx, pmul(neg_half, y_approx), p4f_one_point_five));
146 Возвращает pselect<Packet4f>(not_normal_finite_mask, y_approx, y_newton)
```

<a id="sym-1794980"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 152 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::prsqrt(const Packet4f & x)
```

AST · строки 152–155

```
154 Возвращает _mm_div_ps(pset1<Packet4f>(1.0f), _mm_sqrt_ps(x))
```

<a id="sym-1794981"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 160 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::prsqrt(const Packet2d & x)
```

AST · строки 160–162

```
161 Возвращает _mm_div_pd(pset1<Packet2d>(1.0), _mm_sqrt_pd(x))
```

<a id="sym-1794982"></a>

## Eigen::internal::ptanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 167 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::ptanh(const Packet4f & x)
```

Возвращает результат internal::generic_fast_tanh_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–169

```
168 Возвращает internal::generic_fast_tanh_float(x)
```

<a id="sym-1794983"></a>

## Eigen::numext::sqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 177 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE float Eigen::numext::sqrt(const float & x)
```

AST · строки 177–180

```
179 Возвращает internal::pfirst(internal::Packet4f(_mm_sqrt_ss(_mm_set_ss(x))))
```

<a id="sym-1794984"></a>

## Eigen::numext::sqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/MathFunctions.h, строка 184 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::sqrt(const double & x)
```

AST · строки 184–193

```
186 Ветка препроцессора — #if EIGEN_COMP_GNUC_STRICT
189   Возвращает internal::pfirst(internal::Packet2d(__builtin_ia32_sqrtsd(_mm_set_sd(x))))
190   Ветка препроцессора — #else
191     Возвращает internal::pfirst(internal::Packet2d(_mm_sqrt_pd(_mm_set_sd(x))))
```

<a id="sym-1794985"></a>

## Eigen::internal::vec4f_movelh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 76 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::vec4f_movelh(const Packet4f & a,const Packet4f & b)
```

AST · строки 76–79

```
78 Возвращает Packet4f(_mm_movelh_ps(a,b))
```

<a id="sym-1794986"></a>

## Eigen::internal::vec4f_movehl

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 80 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::vec4f_movehl(const Packet4f & a,const Packet4f & b)
```

AST · строки 80–83

```
82 Возвращает Packet4f(_mm_movehl_ps(a,b))
```

<a id="sym-1794987"></a>

## Eigen::internal::vec4f_unpacklo

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 84 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::vec4f_unpacklo(const Packet4f & a,const Packet4f & b)
```

AST · строки 84–87

```
86 Возвращает Packet4f(_mm_unpacklo_ps(a,b))
```

<a id="sym-1794988"></a>

## Eigen::internal::vec4f_unpackhi

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 88 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::vec4f_unpackhi(const Packet4f & a,const Packet4f & b)
```

AST · строки 88–91

```
90 Возвращает Packet4f(_mm_unpackhi_ps(a,b))
```

<a id="sym-1794989"></a>

## Eigen::internal::vec2d_unpacklo

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 98 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::vec2d_unpacklo(const Packet2d & a,const Packet2d & b)
```

AST · строки 98–101

```
100 Возвращает Packet2d(_mm_unpacklo_pd(a,b))
```

<a id="sym-1794990"></a>

## Eigen::internal::vec2d_unpackhi

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 102 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::vec2d_unpackhi(const Packet2d & a,const Packet2d & b)
```

AST · строки 102–105

```
104 Возвращает Packet2d(_mm_unpackhi_pd(a,b))
```

<a id="sym-1794991"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 253 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pset1(const float & from)
```

Возвращает результат _mm_set_ps с аргументами from,from,from,from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 253–253

```
253 Возвращает _mm_set_ps(from,from,from,from)
```

<a id="sym-1794992"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 254 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pset1(const double & from)
```

Возвращает результат _mm_set_pd с аргументами from,from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 254–254

```
254 Возвращает _mm_set_pd(from,from)
```

<a id="sym-1794993"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 255 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pset1(const int & from)
```

Возвращает результат _mm_set_epi32 с аргументами from,from,from,from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–255

```
255 Возвращает _mm_set_epi32(from,from,from,from)
```

<a id="sym-1794994"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 257 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pset1(const float & from)
```

Возвращает результат _mm_set_ps1 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 257–257

```
257 Возвращает _mm_set_ps1(from)
```

<a id="sym-1794995"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 258 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pset1(const double & from)
```

Возвращает результат _mm_set1_pd с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 258–258

```
258 Возвращает _mm_set1_pd(from)
```

<a id="sym-1794996"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 259 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pset1(const int & from)
```

Возвращает результат _mm_set1_epi32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 259–259

```
259 Возвращает _mm_set1_epi32(from)
```

<a id="sym-1794997"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 261 · function

```
EIGEN_STRONG_INLINE Packet16b Eigen::internal::pset1(const bool & from)
```

Границы Ctags · строки 261–261

```
261 Возвращает _mm_set1_epi8(static_cast<char>(from))
```

<a id="sym-1794998"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 263 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pset1frombits(unsigned int from)
```

AST · строки 263–263

```
263 Возвращает _mm_castsi128_ps(pset1<Packet4i>(from))
```

<a id="sym-1794999"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 264 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pset1frombits(uint64_t from)
```

AST · строки 264–264

```
264 Возвращает _mm_castsi128_pd(_mm_set1_epi64x(from))
```

<a id="sym-1795000"></a>

## Eigen::internal::peven_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/SSE/PacketMath.h, строка 266 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::peven_mask(const Packet4f &)
```

AST · строки 266–266

```
266 Возвращает _mm_castsi128_ps(_mm_set_epi32(0, -1, 0, -1))
```

