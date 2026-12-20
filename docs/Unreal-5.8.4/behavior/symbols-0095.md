# Записи 94001–95000

[По модулям](README.md) · [Предыдущий том](symbols-0094.md) · [Следующий том](symbols-0096.md)

<a id="sym-94001"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 305 · function

```
TEST(VecTestOperators,TestCompoundAssignmentSubtractVec)
```

AST · строки 305–310

```
306 Объявляет — tdm::vec4<long int> v1{5, 8, 11, 14};
307 Объявляет — tdm::vec4<int> v2{1, 2, 3, 4};
308 Обновляет v1 операцией -= с v2
309 Вызывает ASSERT_EQ(v1, tdm::vec4<long int>(4, 6, 8, 10))
```

<a id="sym-94002"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 312 · function

```
TEST(VecTestOperators,TestCompoundAssignmentMultiplyScalar)
```

AST · строки 312–316

```
313 Объявляет — tdm::vec4<long int> v{1, 2, 3, 4};
314 Обновляет v операцией *= с 2
315 Вызывает ASSERT_EQ(v, tdm::vec4<long int>(2, 4, 6, 8))
```

<a id="sym-94003"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 318 · function

```
TEST(VecTestOperators,TestCompoundAssignmentMultiplyInitializer)
```

AST · строки 318–322

```
319 Объявляет — tdm::vec4<long int> v{1, 2, 3, 4};
320 Обновляет v операцией *= с {1, 2, 3, 4}
321 Вызывает ASSERT_EQ(v, tdm::vec4<long int>(1, 4, 9, 16))
```

<a id="sym-94004"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 324 · function

```
TEST(VecTestOperators,TestCompoundAssignmentMultiplyVec)
```

AST · строки 324–329

```
325 Объявляет — tdm::vec4<long int> v1{1, 2, 3, 4};
326 Объявляет — tdm::vec4<int> v2{4, 3, 2, 1};
327 Обновляет v1 операцией *= с v2
328 Вызывает ASSERT_EQ(v1, tdm::vec4<long int>(4, 6, 6, 4))
```

<a id="sym-94005"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 331 · function

```
TEST(VecTestOperators,TestCompoundAssignmentDivideScalar)
```

AST · строки 331–335

```
332 Объявляет — tdm::vec4<long int> v{8, 24, 36, 32};
333 Обновляет v операцией /= с 2
334 Вызывает ASSERT_EQ(v, tdm::vec4<long int>(4, 12, 18, 16))
```

<a id="sym-94006"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 337 · function

```
TEST(VecTestOperators,TestCompoundAssignmentDivideInitializer)
```

AST · строки 337–341

```
338 Объявляет — tdm::vec4<long int> v{8, 24, 36, 32};
339 Обновляет v операцией /= с {1, 2, 3, 4}
340 Вызывает ASSERT_EQ(v, tdm::vec4<long int>(8, 12, 12, 8))
```

<a id="sym-94007"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 343 · function

```
TEST(VecTestOperators,TestCompoundAssignmentDivideVec)
```

AST · строки 343–348

```
344 Объявляет — tdm::vec4<long int> v1{8, 24, 36, 32};
345 Объявляет — tdm::vec4<int> v2{4, 3, 2, 1};
346 Обновляет v1 операцией /= с v2
347 Вызывает ASSERT_EQ(v1, tdm::vec4<long int>(2, 8, 18, 32))
```

<a id="sym-94008"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 350 · function

```
TEST(VecTestOperators,TestAddVecVec)
```

AST · строки 350–355

```
351 Объявляет — tdm::vec4<int> v1{1, 2, 3, 4};
352 Объявляет — tdm::vec4<int> v2{5, 6, 7, 8};
353 Объявляет — auto res = v1 + v2;
354 Вызывает ASSERT_EQ(res, tdm::vec4<int>(6, 8, 10, 12))
```

<a id="sym-94009"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 357 · function

```
TEST(VecTestOperators,TestAddScalarVec)
```

AST · строки 357–361

```
358 Объявляет — tdm::vec4<int> v{1, 2, 3, 4};
359 Объявляет — auto res = 4 + v;
360 Вызывает ASSERT_EQ(res, tdm::vec4<int>(5, 6, 7, 8))
```

<a id="sym-94010"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 363 · function

```
TEST(VecTestOperators,TestAddVecScalar)
```

AST · строки 363–367

```
364 Объявляет — tdm::vec4<int> v{1, 2, 3, 4};
365 Объявляет — auto res = v + 7;
366 Вызывает ASSERT_EQ(res, tdm::vec4<int>(8, 9, 10, 11))
```

<a id="sym-94011"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 369 · function

```
TEST(VecTestOperators,TestSubtractVecVec)
```

AST · строки 369–374

```
370 Объявляет — tdm::vec4<int> v1{1, 2, 3, 4};
371 Объявляет — tdm::vec4<int> v2{8, 7, 6, 5};
372 Объявляет — auto res = v1 - v2;
373 Вызывает ASSERT_EQ(res, tdm::vec4<int>(-7, -5, -3, -1))
```

<a id="sym-94012"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 376 · function

```
TEST(VecTestOperators,TestSubtractScalarVec)
```

AST · строки 376–380

```
377 Объявляет — tdm::vec4<int> v{1, 2, 3, 4};
378 Объявляет — auto res = 4 - v;
379 Вызывает ASSERT_EQ(res, tdm::vec4<int>(3, 2, 1, 0))
```

<a id="sym-94013"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 382 · function

```
TEST(VecTestOperators,TestSubtractVecScalar)
```

AST · строки 382–386

```
383 Объявляет — tdm::vec4<int> v{1, 2, 3, 4};
384 Объявляет — auto res = v - 7;
385 Вызывает ASSERT_EQ(res, tdm::vec4<int>(-6, -5, -4, -3))
```

<a id="sym-94014"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 388 · function

```
TEST(VecTestOperators,TestMultiplyVecVec)
```

AST · строки 388–393

```
389 Объявляет — tdm::vec4<int> v1{1, 2, 3, 4};
390 Объявляет — tdm::vec4<int> v2{5, 6, 7, 8};
391 Объявляет — auto res = v1 * v2;
392 Вызывает ASSERT_EQ(res, tdm::vec4<int>(5, 12, 21, 32))
```

<a id="sym-94015"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 395 · function

```
TEST(VecTestOperators,TestMultiplyScalarVec)
```

AST · строки 395–399

```
396 Объявляет — tdm::vec4<int> v{1, 2, 3, 4};
397 Объявляет — auto res = 4 * v;
398 Вызывает ASSERT_EQ(res, tdm::vec4<int>(4, 8, 12, 16))
```

<a id="sym-94016"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 401 · function

```
TEST(VecTestOperators,TestMultiplyVecScalar)
```

AST · строки 401–405

```
402 Объявляет — tdm::vec4<int> v{1, 2, 3, 4};
403 Объявляет — auto res = v * -2;
404 Вызывает ASSERT_EQ(res, tdm::vec4<int>(-2, -4, -6, -8))
```

<a id="sym-94017"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 407 · function

```
TEST(VecTestOperators,TestDivideVecVec)
```

AST · строки 407–412

```
408 Объявляет — tdm::vec4<int> v1{1, 2, 3, 4};
409 Объявляет — tdm::vec4<int> v2{5, 6, 7, 8};
410 Объявляет — auto res = v2 / v1;
411 Вызывает ASSERT_EQ(res, tdm::vec4<int>(5, 3, 2, 2))
```

<a id="sym-94018"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 414 · function

```
TEST(VecTestOperators,TestDivideScalarVec)
```

AST · строки 414–418

```
415 Объявляет — tdm::vec4<int> v{1, 2, 3, 4};
416 Объявляет — auto res = 10 / v;
417 Вызывает ASSERT_EQ(res, tdm::vec4<int>(10, 5, 3, 2))
```

<a id="sym-94019"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 420 · function

```
TEST(VecTestOperators,TestDivideVecScalar)
```

AST · строки 420–424

```
421 Объявляет — tdm::vec4<int> v{1, 2, 3, 4};
422 Объявляет — auto res = v / 2;
423 Вызывает ASSERT_EQ(res, tdm::vec4<int>(0, 1, 1, 2))
```

<a id="sym-94020"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 426 · function

```
TEST(VecTestOperators,TestUnaryPlus)
```

AST · строки 426–430

```
427 Объявляет — tdm::vec4<int> v1{-4, -3, 5, 6};
428 Объявляет — tdm::vec4<int> v2 = +v1;
429 Вызывает ASSERT_EQ(v1, v2)
```

<a id="sym-94021"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 432 · function

```
TEST(VecTestOperators,TestUnaryMinus)
```

AST · строки 432–436

```
433 Объявляет — tdm::vec4<int> v1{-4, -3, 5, 6};
434 Объявляет — tdm::vec4<int> v2 = -v1;
435 Вызывает ASSERT_EQ(v2, tdm::vec4<int>(4, 3, -5, -6))
```

<a id="sym-94022"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 438 · function

```
TEST(VecTestOperators,TestEquality)
```

AST · строки 438–444

```
439 Объявляет — tdm::vec4<int> v1{4, 3, 5, 6};
440 Объявляет — tdm::vec4<int> v2{4, 3, 5, 6};
441 Объявляет — tdm::vec4<int> v3;
442 Вызывает ASSERT_TRUE(v1 == v2)
443 Вызывает ASSERT_FALSE(v1 == v3)
```

<a id="sym-94023"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 446 · function

```
TEST(VecTestOperators,TestNonEquality)
```

AST · строки 446–452

```
447 Объявляет — tdm::vec4<int> v1{4, 3, 5, 6};
448 Объявляет — tdm::vec4<int> v2{4, 3, 5, 6};
449 Объявляет — tdm::vec4<int> v3;
450 Вызывает ASSERT_FALSE(v1 != v2)
451 Вызывает ASSERT_TRUE(v1 != v3)
```

<a id="sym-94024"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 454 · function

```
TEST(VecTestMembers,TestApplyVec1)
```

AST · строки 454–462

```
455 Объявляет — tdm::vec<1, int> v{1};
456 Объявляет — int count{};
457 Вызывает v.apply([&count](int& val, tdm::dim_t /*unused*/) { ASSERT_EQ(val, count + 1); ++count; })
461 Вызывает ASSERT_EQ(count, 1)
```

<a id="sym-94025"></a>

## TEST::__anonaaed2cba0102

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 457 · function

```
TEST::__anonaaed2cba0102(int& val, tdm::dim_t )
```

Лямбда AST · строки 457–460

```
457 Захват лямбды — [&count]
458 Вызывает ASSERT_EQ(val, count + 1)
459 Операция — ++count
```

<a id="sym-94026"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 464 · function

```
TEST(VecTestMembers,TestApplyVec2)
```

AST · строки 464–472

```
465 Объявляет — tdm::vec2<int> v{1, 2};
466 Объявляет — int count{};
467 Вызывает v.apply([&count](int& val, tdm::dim_t /*unused*/) { ASSERT_EQ(val, count + 1); ++count; })
471 Вызывает ASSERT_EQ(count, 2)
```

<a id="sym-94027"></a>

## TEST::__anonaaed2cba0202

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 467 · function

```
TEST::__anonaaed2cba0202(int& val, tdm::dim_t )
```

Лямбда AST · строки 467–470

```
467 Захват лямбды — [&count]
468 Вызывает ASSERT_EQ(val, count + 1)
469 Операция — ++count
```

<a id="sym-94028"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 474 · function

```
TEST(VecTestMembers,TestApplyVec3)
```

AST · строки 474–482

```
475 Объявляет — tdm::vec3<int> v{1, 2, 3};
476 Объявляет — int count{};
477 Вызывает v.apply([&count](int& val, tdm::dim_t /*unused*/) { ASSERT_EQ(val, count + 1); ++count; })
481 Вызывает ASSERT_EQ(count, 3)
```

<a id="sym-94029"></a>

## TEST::__anonaaed2cba0302

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 477 · function

```
TEST::__anonaaed2cba0302(int& val, tdm::dim_t )
```

Лямбда AST · строки 477–480

```
477 Захват лямбды — [&count]
478 Вызывает ASSERT_EQ(val, count + 1)
479 Операция — ++count
```

<a id="sym-94030"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 484 · function

```
TEST(VecTestMembers,TestApplyVec4)
```

AST · строки 484–492

```
485 Объявляет — tdm::vec4<int> v{1, 2, 3, 4};
486 Объявляет — int count{};
487 Вызывает v.apply([&count](int& val, tdm::dim_t /*unused*/) { ASSERT_EQ(val, count + 1); ++count; })
491 Вызывает ASSERT_EQ(count, 4)
```

<a id="sym-94031"></a>

## TEST::__anonaaed2cba0402

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 487 · function

```
TEST::__anonaaed2cba0402(int& val, tdm::dim_t )
```

Лямбда AST · строки 487–490

```
487 Захват лямбды — [&count]
488 Вызывает ASSERT_EQ(val, count + 1)
489 Операция — ++count
```

<a id="sym-94032"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 494 · function

```
TEST(VecTestMembers,TestApplyVecArbirtary)
```

AST · строки 494–502

```
495 Объявляет — tdm::vec<5, int> v{1, 2, 3, 4, 5};
496 Объявляет — int count{};
497 Вызывает v.apply([&count](int& val, tdm::dim_t /*unused*/) { ASSERT_EQ(val, count + 1); ++count; })
501 Вызывает ASSERT_EQ(count, 5)
```

<a id="sym-94033"></a>

## TEST::__anonaaed2cba0502

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 497 · function

```
TEST::__anonaaed2cba0502(int& val, tdm::dim_t )
```

Лямбда AST · строки 497–500

```
497 Захват лямбды — [&count]
498 Вызывает ASSERT_EQ(val, count + 1)
499 Операция — ++count
```

<a id="sym-94034"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 504 · function

```
TEST(VecTestMembers,TestNegate)
```

AST · строки 504–508

```
505 Объявляет — tdm::vec4<int> v1{-4, -3, 5, 6};
506 Вызывает v1.negate()
507 Вызывает ASSERT_EQ(v1, tdm::vec4<int>(4, 3, -5, -6))
```

<a id="sym-94035"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 510 · function

```
TEST(VecTestMembers,TestLength)
```

AST · строки 510–519

```
511 Объявляет — tdm::vec4<float> v1{0.5f, -0.5f, -0.2f, 1.0f};
512 Вызывает ASSERT_NEAR(v1.length(), 1.2409, 0.0001)
514 Объявляет — tdm::vec4<double> v2{9.0, 24.0, 37.0, 32.0};
515 Вызывает ASSERT_NEAR(v2.length(), 55.2268, 0.0001)
517 Записывает в v2 значение {0.0, 0.0, 0.0, 0.0}
518 Вызывает ASSERT_NEAR(v2.length(), 0.0, 0.0001)
```

<a id="sym-94036"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 521 · function

```
TEST(VecTestMembers,TestNormalize)
```

AST · строки 521–533

```
522 Объявляет — tdm::vec4<float> v1{0.5f, -0.5f, -0.2f, 1.0f};
523 Вызывает v1.normalize()
524 Вызывает ASSERT_VEC_NEAR(v1, tdm::vec4<float>(0.4029f, -0.4029f, -0.1611f, 0.8058f), 0.0001f)
526 Объявляет — tdm::vec4<double> v2{9.0, 24.0, 37.0, 32.0};
527 Вызывает v2.normalize()
528 Вызывает ASSERT_VEC_NEAR(v2, tdm::vec4<double>(0.1629, 0.4345, 0.6699, 0.5794), 0.0001)
530 Записывает в v2 значение {1.0, 0.0, 0.0, 0.0}
531 Вызывает v2.normalize()
532 Вызывает ASSERT_VEC_NEAR(v2, tdm::vec4<double>(1.0, 0.0, 0.0, 0.0), 0.0001)
```

<a id="sym-94037"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tdmtests/TestVec.cpp, строка 535 · function

```
TEST(VecTestMembers,TestSum)
```

AST · строки 535–538

```
536 Объявляет — tdm::vec4<int> v{1, 2, 3, 4};
537 Вызывает ASSERT_EQ(v.sum(), 10)
```

<a id="sym-94038"></a>

## tersetests::FakeStream::FakeStream

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/FakeStream.h, строка 23 · function

```
tersetests::FakeStream::FakeStream()
```

AST · строки 23–25

```
23 Инициализирует — : position{}
24 Пустое тело функции.
```

<a id="sym-94039"></a>

## tersetests::FakeStream::open

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/FakeStream.h, строка 27 · function

```
void tersetests::FakeStream::open()
```

Выполняет присваивание position из 0ul. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–29

```
28 Записывает в position значение 0ul
```

<a id="sym-94040"></a>

## tersetests::FakeStream::close

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/FakeStream.h, строка 31 · function

```
void tersetests::FakeStream::close()
```

Выполняет присваивание position из 0ul. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–33

```
32 Записывает в position значение 0ul
```

<a id="sym-94041"></a>

## tersetests::FakeStream::tell

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/FakeStream.h, строка 35 · function

```
std::uint64_t tersetests::FakeStream::tell()
```

AST · строки 35–37

```
36 Возвращает position
```

<a id="sym-94042"></a>

## tersetests::FakeStream::seek

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/FakeStream.h, строка 39 · function

```
void tersetests::FakeStream::seek(std::uint64_t position_)
```

AST · строки 39–48

```
40 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
41   Операция — #pragma GCC diagnostic push
42   Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
44 Записывает в position значение static_cast<std::size_t>(position_)
45 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
46   Операция — #pragma GCC diagnostic pop
```

<a id="sym-94043"></a>

## tersetests::FakeStream::read

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/FakeStream.h, строка 50 · function

```
std::size_t tersetests::FakeStream::read(char * buffer,std::size_t size)
```

AST · строки 50–59

```
51 Объявляет — const std::size_t bytesAvailable = data.size() - position;
52 Объявляет — const std::size_t bytesToRead = std::min(bytesAvailable, size);
53 Если (bytesToRead == 0ul)
54   Возвращает 0ul
56 Вызывает std::memcpy(buffer, &data[position], bytesToRead)
57 Обновляет position операцией += с bytesToRead
58 Возвращает bytesToRead
```

<a id="sym-94044"></a>

## tersetests::FakeStream::write

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/FakeStream.h, строка 61 · function

```
std::size_t tersetests::FakeStream::write(const char * buffer,std::size_t size)
```

AST · строки 61–69

```
62 Объявляет — std::size_t available = data.size() - position;
63 Если (available < size)
64   Вызывает data.resize(data.size() + (size - available))
66 Вызывает std::memcpy(&data[position], buffer, size)
67 Обновляет position операцией += с size
68 Возвращает size
```

<a id="sym-94045"></a>

## tersetests::FakeStream::size

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/FakeStream.h, строка 71 · function

```
std::uint64_t tersetests::FakeStream::size()
```

Возвращает результат data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–73

```
72 Возвращает data.size()
```

<a id="sym-94046"></a>

## ComplexType::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 29 · function

```
void ComplexType::serialize(Archive & archive)
```

Передаёт управление archive с аргументами a, b, c, d, e, f. Сам вызов записан как отдельная инструкция.

AST · строки 29–31

```
30 Вызывает archive(a, b, c, d, e, f)
```

<a id="sym-94047"></a>

## Child::Child

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 38 · function

```
Child::Child(pma::MemoryResource * memRes)
```

AST · строки 38–41

```
38 Инициализирует — : integers{memRes}, floats{memRes}
40 Пустое тело функции.
```

<a id="sym-94048"></a>

## Child::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 44 · function

```
void Child::serialize(Archive & archive)
```

Передаёт управление archive с аргументами integers, floats. Сам вызов записан как отдельная инструкция.

AST · строки 44–46

```
45 Вызывает archive(integers, floats)
```

<a id="sym-94049"></a>

## Root::Root

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 53 · function

```
Root::Root(pma::MemoryResource * memRes)
```

AST · строки 53–55

```
53 Инициализирует — : children{memRes}
54 Пустое тело функции.
```

<a id="sym-94050"></a>

## Root::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 58 · function

```
void Root::serialize(Archive & archive)
```

Передаёт управление archive с аргументами name, children. Сам вызов записан как отдельная инструкция.

AST · строки 58–60

```
59 Вызывает archive(name, children)
```

<a id="sym-94051"></a>

## OffsetUtilizer::OffsetUtilizer

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 78 · function

```
OffsetUtilizer::OffsetUtilizer()
```

AST · строки 78–82

```
78 Инициализирует — : layerMarker{layerStart}, firstMarker{first}, secondMarker{second}
81 Пустое тело функции.
```

<a id="sym-94052"></a>

## OffsetUtilizer::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 85 · function

```
void OffsetUtilizer::serialize(Archive & archive)
```

Передаёт управление archive с аргументами layerStart, first, second, a, b, c, layerMarker, firstMarker, firstInt, secondMarker, secondInt. Сам вызов записан как отдельная инструкция.

AST · строки 85–87

```
86 Вызывает archive(layerStart, first, second, a, b, c, layerMarker, firstMarker, firstInt, secondMarker, secondInt)
```

<a id="sym-94053"></a>

## serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 96 · function

```
void serialize(TArchive & archive,SerializableByFreeSerialize & target)
```

Передаёт управление archive с аргументами target.a, target.b. Сам вызов записан как отдельная инструкция.

AST · строки 96–98

```
97 Вызывает archive(target.a, target.b)
```

<a id="sym-94054"></a>

## load

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 106 · function

```
void load(TArchive & archive,SerializableByFreeLoadSave & dest)
```

Передаёт управление archive с аргументами dest.a, dest.b. Сам вызов записан как отдельная инструкция.

AST · строки 106–108

```
107 Вызывает archive(dest.a, dest.b)
```

<a id="sym-94055"></a>

## save

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 111 · function

```
void save(TArchive & archive,const SerializableByFreeLoadSave & source)
```

Передаёт управление archive с аргументами source.a, source.b. Сам вызов записан как отдельная инструкция.

AST · строки 111–113

```
112 Вызывает archive(source.a, source.b)
```

<a id="sym-94056"></a>

## UpgradedSerializableType::load

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 120 · function

```
void UpgradedSerializableType::load(Archive & archive,terse::Version<1>)
```

Передаёт управление archive с аргументами a. Сам вызов записан как отдельная инструкция.

AST · строки 120–122

```
121 Вызывает archive(a)
```

<a id="sym-94057"></a>

## UpgradedSerializableType::load

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 125 · function

```
void UpgradedSerializableType::load(Archive & archive,terse::Version<2>)
```

Передаёт управление archive с аргументами a, b. Сам вызов записан как отдельная инструкция.

AST · строки 125–127

```
126 Вызывает archive(a, b)
```

<a id="sym-94058"></a>

## UpgradedSerializableType::save

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 130 · function

```
void UpgradedSerializableType::save(Archive & archive,terse::Version<1>)
```

Передаёт управление archive с аргументами a. Сам вызов записан как отдельная инструкция.

AST · строки 130–132

```
131 Вызывает archive(a)
```

<a id="sym-94059"></a>

## UpgradedSerializableType::save

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/Common.h, строка 135 · function

```
void UpgradedSerializableType::save(Archive & archive,terse::Version<2>)
```

Передаёт управление archive с аргументами a, b. Сам вызов записан как отдельная инструкция.

AST · строки 135–137

```
136 Вызывает archive(a, b)
```

<a id="sym-94060"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 29 · function

```
TEST(BinaryInputArchiveTest,StreamExtractionOperator)
```

AST · строки 29–42

```
30 Объявляет — tersetests::FakeStream stream;
31 Объявляет — unsigned char bytes[2ul * sizeof(char)] = {0x01, 0x02};
32 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
33 Вызывает stream.seek(0ul)
35 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
36 Объявляет — char first = {};
37 Объявляет — char second = {};
38 Операция — archive >> first >> second
40 Вызывает ASSERT_EQ(first, 0x01)
41 Вызывает ASSERT_EQ(second, 0x02)
```

<a id="sym-94061"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 44 · function

```
TEST(BinaryInputArchiveTest,ArchiveOffset)
```

AST · строки 44–73

```
45 Объявляет — tersetests::FakeStream stream;
46 Объявляет — unsigned char bytes[33ul] = { 0x00, 0x00, 0x00, 0x19, // layerStart offset 0x00, 0x00, 0x00, 0x19, // first offset 0x00, 0x00, 0x00, 0x1d, // second offset 0x00, 0x00, 0x04, 0xd2, // a = 1234 0x78, // b = 'x' 0x00, 0x00, 0x00, 0x04, // c size = 4 0x61, 0x62, 0x63, 0x64, // c = 'abcd' 0x00, 0x00, 0x01, 0x00, // firstInt = 256 0x00, 0x00, 0x04, 0x00 // secondInt = 1024 };
58 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
59 Вызывает stream.seek(0ul)
61 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
62 Объявляет — OffsetUtilizer dest;
63 Операция — archive >> dest
65 Вызывает ASSERT_EQ(dest.layerStart.proxy, &dest.layerMarker)
66 Вызывает ASSERT_EQ(dest.layerStart.value, 25ul)
68 Вызывает ASSERT_EQ(dest.first.proxy, &dest.firstMarker)
69 Вызывает ASSERT_EQ(dest.first.value, 25ul)
71 Вызывает ASSERT_EQ(dest.second.proxy, &dest.secondMarker)
72 Вызывает ASSERT_EQ(dest.second.value, 29ul)
```

<a id="sym-94062"></a>

## IgnoredSection::IgnoredSection

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 80 · function

```
IgnoredSection::IgnoredSection()
```

AST · строки 80–84

```
80 Инициализирует — : a{}, b{}, c{}
83 Пустое тело функции.
```

<a id="sym-94063"></a>

## IgnoredSection::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 87 · function

```
void IgnoredSection::serialize(Archive &)
```

AST · строки 87–91

```
87 Пустое тело функции.
```

<a id="sym-94064"></a>

## SectionSkipper::SectionSkipper

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 100 · function

```
SectionSkipper::SectionSkipper()
```

AST · строки 100–105

```
100 Инициализирует — : afterValueOffset{}, ignored{}, afterValueMarker{afterValueOffset}, afterValue{}
104 Пустое тело функции.
```

<a id="sym-94065"></a>

## SectionSkipper::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 108 · function

```
void SectionSkipper::serialize(Archive & archive)
```

Передаёт управление archive с аргументами afterValueOffset, ignored, afterValueMarker, afterValue. Сам вызов записан как отдельная инструкция.

AST · строки 108–110

```
109 Вызывает archive(afterValueOffset, ignored, afterValueMarker, afterValue)
```

<a id="sym-94066"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 113 · function

```
TEST(BinaryInputArchiveTest,ArchiveOffsetRepositionsStream)
```

AST · строки 113–141

```
114 Объявляет — tersetests::FakeStream stream;
115 Объявляет — unsigned char bytes[22ul] = { 0x00, 0x00, 0x00, 0x12, // afterValue offset 0x00, 0x00, 0x04, 0xd2, // a = 1234 0x00, 0x00, 0x00, 0x04, // b size = 4 0x61, 0x62, 0x63, 0x64, // b = 'abcd' 0x01, 0x00, // c = 256 0x00, 0x00, 0x04, 0x00 // afterValue = 1024 };
124 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
125 Вызывает stream.seek(0ul)
127 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
128 Объявляет — SectionSkipper dest;
129 Операция — archive >> dest
136 Вызывает ASSERT_EQ(dest.afterValue, 1024u)
138 Вызывает ASSERT_EQ(dest.ignored.a, 0u)
139 Вызывает ASSERT_EQ(dest.ignored.b, "")
140 Вызывает ASSERT_EQ(dest.ignored.c, 0u)
```

<a id="sym-94067"></a>

## Wrapped::Wrapped

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 151 · function

```
Wrapped::Wrapped()
```

AST · строки 151–158

```
151 Инициализирует — : someValue{}, size{}, size2{}, base{}, ignored{}, sizeMarker{size, base}
157 Пустое тело функции.
```

<a id="sym-94068"></a>

## Wrapped::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 161 · function

```
void Wrapped::serialize(Archive & archive)
```

AST · строки 161–163

```
162 Вызывает archive(someValue, size, size2, base, ignored, sizeMarker, terse::proxy(size2, base))
```

<a id="sym-94069"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 166 · function

```
TEST(BinaryInputArchiveTest,ArchiveSizeIsRelativeToOffset)
```

AST · строки 166–190

```
167 Объявляет — tersetests::FakeStream stream;
168 Объявляет — unsigned char bytes[26ul] = { 0x00, 0x00, 0x00, 0x11, // someValue 0x00, 0x00, 0x00, 0x0e, // size 0x00, 0x00, 0x00, 0x0e, // size2 0x00, 0x00, 0x04, 0xd2, // a = 1234 0x00, 0x00, 0x00, 0x04, // b size = 4 0x61, 0x62, 0x63, 0x64, // b = 'abcd' 0x01, 0x00 // c = 256 };
177 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
178 Вызывает stream.seek(0ul)
180 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
181 Объявляет — Wrapped dest;
182 Операция — archive >> dest
185 Вызывает ASSERT_EQ(dest.ignored.a, 0u)
186 Вызывает ASSERT_EQ(dest.ignored.b, "")
187 Вызывает ASSERT_EQ(dest.ignored.c, 0u)
189 Вызывает ASSERT_EQ(stream.tell(), sizeof(bytes))
```

<a id="sym-94070"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 192 · function

```
TEST(BinaryInputArchiveTest,LittleEndianDataDeserialization)
```

AST · строки 192–203

```
193 Объявляет — tersetests::FakeStream stream;
194 Объявляет — unsigned char bytes[sizeof(std::int32_t)] = {0xd2, 0x04, 0x00, 0x00};
195 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
196 Вызывает stream.seek(0ul)
198 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream, std::uint32_t, std::uint32_t, terse::Endianness::Little> archive(&stream);
199 Объявляет — std::int32_t dest;
200 Вызывает archive(dest)
202 Вызывает ASSERT_EQ(dest, 1234)
```

<a id="sym-94071"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 205 · function

```
TEST(BinaryInputArchiveTest,PrimitiveTypeDeserialization)
```

AST · строки 205–216

```
206 Объявляет — tersetests::FakeStream stream;
207 Объявляет — unsigned char bytes[sizeof(std::int32_t)] = {0x00, 0x00, 0x04, 0xd2};
208 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
209 Вызывает stream.seek(0ul)
211 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
212 Объявляет — std::int32_t dest;
213 Вызывает archive(dest)
215 Вызывает ASSERT_EQ(dest, 1234)
```

<a id="sym-94072"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 218 · function

```
TEST(BinaryInputArchiveTest,ComplexTypeDeserialization)
```

AST · строки 218–249

```
219 Объявляет — tersetests::FakeStream stream;
220 Объявляет — unsigned char bytes[14ul] = { 0x7f, // 127 0xff, // 255 0x7f, 0xff, // 32767 0xff, 0xff, // 65535 0x7f, 0xff, 0xff, 0xff, // 2147483647 0xff, 0xff, 0xff, 0xff // 4294967295 };
236 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
237 Вызывает stream.seek(0ul)
239 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
240 Объявляет — ComplexType dest;
241 Вызывает archive(dest)
243 Вызывает ASSERT_EQ(dest.a, 127)
244 Вызывает ASSERT_EQ(dest.b, 255u)
245 Вызывает ASSERT_EQ(dest.c, 32767)
246 Вызывает ASSERT_EQ(dest.d, 65535u)
247 Вызывает ASSERT_EQ(dest.e, 2147483647)
248 Вызывает ASSERT_EQ(dest.f, 4294967295u)
```

<a id="sym-94073"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 251 · function

```
TEST(BinaryInputArchiveTest,FreeSerialize)
```

AST · строки 251–270

```
252 Объявляет — tersetests::FakeStream stream;
253 Объявляет — unsigned char bytes[6ul] = { 0xff, 0xff, 0xff, 0xff, // 4294967295 0xff, 0xff // 65535 };
261 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
262 Вызывает stream.seek(0ul)
264 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
265 Объявляет — SerializableByFreeSerialize dest;
266 Вызывает archive(dest)
268 Вызывает ASSERT_EQ(dest.a, 4294967295u)
269 Вызывает ASSERT_EQ(dest.b, 65535u)
```

<a id="sym-94074"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 272 · function

```
TEST(BinaryInputArchiveTest,FreeLoad)
```

AST · строки 272–291

```
273 Объявляет — tersetests::FakeStream stream;
274 Объявляет — unsigned char bytes[6ul] = { 0xff, 0xff, 0xff, 0xff, // 4294967295 0xff, 0xff // 65535 };
282 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
283 Вызывает stream.seek(0ul)
285 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
286 Объявляет — SerializableByFreeLoadSave dest;
287 Вызывает archive(dest)
289 Вызывает ASSERT_EQ(dest.a, 4294967295u)
290 Вызывает ASSERT_EQ(dest.b, 65535u)
```

<a id="sym-94075"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 293 · function

```
TEST(BinaryInputArchiveTest,StringDeserialization)
```

AST · строки 293–315

```
294 Объявляет — tersetests::FakeStream stream;
295 Объявляет — unsigned char size[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x08};
296 Объявляет — unsigned char bytes[8ul] = { 0x61, // 'a' 0x62, // 'b' 0x63, // 'c' 0x64, // 'd' 0x65, // 'e' 0x66, // 'f' 0x67, // 'g' 0x68 // 'h' };
306 Вызывает stream.write(reinterpret_cast<char*>(size), sizeof(size))
307 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
308 Вызывает stream.seek(0ul)
310 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
311 Объявляет — std::string dest;
312 Вызывает archive(dest)
314 Вызывает ASSERT_EQ(dest, "abcdefgh")
```

<a id="sym-94076"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 317 · function

```
TEST(BinaryInputArchiveTest,BlobDeserialization)
```

AST · строки 317–340

```
318 Объявляет — tersetests::FakeStream stream;
319 Объявляет — unsigned char bytes[8ul] = { 0x61, // 'a' 0x62, // 'b' 0x63, // 'c' 0x64, // 'd' 0x65, // 'e' 0x66, // 'f' 0x67, // 'g' 0x68 // 'h' };
329 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
330 Вызывает stream.seek(0ul)
332 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
333 Объявляет — terse::Blob<char, pma::PolyAllocator<char>> dest;
334 Вызывает dest.setSize(4ul)
335 Вызывает archive(dest)
337 Вызывает ASSERT_EQ(dest.size(), 4ul)
338 Вызывает ASSERT_EQ(stream.tell(), 4ul)
339 Вызывает ASSERT_ELEMENTS_EQ(dest.data(), bytes, dest.size())
```

<a id="sym-94077"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 342 · function

```
TEST(BinaryInputArchiveTest,VectorOfInt8TypeDeserialization)
```

AST · строки 342–362

```
343 Объявляет — tersetests::FakeStream stream;
344 Объявляет — unsigned char size[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x05};
345 Объявляет — unsigned char bytes[5ul] = { 0x80, // -128 0x9c, // -100 0xff, // -1 0x0f, // 15 0x7f // 127 };
352 Вызывает stream.write(reinterpret_cast<char*>(size), sizeof(size))
353 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
354 Вызывает stream.seek(0ul)
356 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
357 Объявляет — std::vector<std::int8_t> dest;
358 Вызывает archive(dest)
360 Объявляет — std::vector<std::int8_t> expected{-128, -100, -1, 15, 127};
361 Вызывает ASSERT_EQ(dest, expected)
```

<a id="sym-94078"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 364 · function

```
TEST(BinaryInputArchiveTest,VectorOfInt16TypeDeserialization)
```

AST · строки 364–393

```
365 Объявляет — tersetests::FakeStream stream;
366 Объявляет — unsigned char size[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x05};
367 Объявляет — unsigned char bytes[5ul * sizeof(std::uint16_t)] = { 0x80, 0x00, // -32768 0xff, 0xf9, // -7 0x00, 0x0f, // 15 0x00, 0xff, // 255 0x7f, 0xff // 32767 };
379 Вызывает stream.write(reinterpret_cast<char*>(size), sizeof(size))
380 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
381 Вызывает stream.seek(0ul)
383 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
384 Объявляет — std::vector<std::int16_t> dest;
385 Вызывает archive(dest)
387 Объявляет — std::vector<std::int16_t> expected{std::numeric_limits<std::int16_t>::min(), -7, 15, 255, std::numeric_limits<std::int16_t>::max()};
392 Вызывает ASSERT_EQ(dest, expected)
```

<a id="sym-94079"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 395 · function

```
TEST(BinaryInputArchiveTest,VectorOfInt32TypeDeserialization)
```

AST · строки 395–425

```
396 Объявляет — tersetests::FakeStream stream;
397 Объявляет — unsigned char size[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x08};
398 Объявляет — unsigned char bytes[8ul * sizeof(std::int32_t)] = { 0x80, 0x00, 0x00, 0x00, // -2147483648 0xff, 0xff, 0xff, 0xf0, // -16 0x00, 0x00, 0x00, 0x80, // 128 0x00, 0x00, 0x01, 0x00, // 256 0x00, 0x00, 0x10, 0x00, // 4096 0x00, 0x01, 0x00, 0x00, // 65536 0x00, 0x02, 0x00, 0x00, // 131072 0x7f, 0xff, 0xff, 0xff // 2147483647 };
408 Вызывает stream.write(reinterpret_cast<char*>(size), sizeof(size))
409 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
410 Вызывает stream.seek(0ul)
412 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
413 Объявляет — std::vector<std::int32_t> dest;
414 Вызывает archive(dest)
416 Объявляет — std::vector<std::int32_t> expected{std::numeric_limits<std::int32_t>::min(), -16, 128, 256, 4096, 65536, 131072, std::numeric_limits<std::int32_t>::max()};
424 Вызывает ASSERT_EQ(dest, expected)
```

<a id="sym-94080"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 427 · function

```
TEST(BinaryInputArchiveTest,VectorOfInt64TypeDeserialization)
```

AST · строки 427–451

```
428 Объявляет — tersetests::FakeStream stream;
429 Объявляет — unsigned char size[sizeof(std::int32_t)] = {0x00, 0x00, 0x00, 0x05};
430 Объявляет — unsigned char bytes[5ul * sizeof(std::int64_t)] = { 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // -9223372036854775808 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00, // -256 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, // -1 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, // 255 0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff // 9223372036854775807 };
437 Вызывает stream.write(reinterpret_cast<char*>(size), sizeof(size))
438 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
439 Вызывает stream.seek(0ul)
441 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
442 Объявляет — std::vector<std::int64_t> dest;
443 Вызывает archive(dest)
445 Объявляет — std::vector<std::int64_t> expected{std::numeric_limits<std::int64_t>::min(), -256, -1, 255, std::numeric_limits<std::int64_t>::max()};
450 Вызывает ASSERT_EQ(dest, expected)
```

<a id="sym-94081"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 453 · function

```
TEST(BinaryInputArchiveTest,VectorOfFloatTypeDeserialization)
```

AST · строки 453–473

```
454 Объявляет — tersetests::FakeStream stream;
455 Объявляет — unsigned char size[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x05};
456 Объявляет — unsigned char bytes[5ul * sizeof(float)] = { 0x3f, 0x99, 0x99, 0x9a, // 1.2f 0x40, 0x48, 0xf5, 0xc3, // 3.14f 0x3d, 0x4c, 0xcc, 0xcd, // 0.05f 0x3f, 0x3d, 0x70, 0xa4, // 0.74f 0x43, 0x2, 0xe6, 0x66, // 130.9f };
463 Вызывает stream.write(reinterpret_cast<char*>(size), sizeof(size))
464 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
465 Вызывает stream.seek(0ul)
467 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
468 Объявляет — std::vector<float> dest;
469 Вызывает archive(dest)
471 Объявляет — std::vector<float> expected{1.2f, 3.14f, 0.05f, 0.74f, 130.9f};
472 Вызывает ASSERT_ELEMENTS_NEAR(dest, expected, expected.size(), 0.001f)
```

<a id="sym-94082"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 475 · function

```
TEST(BinaryInputArchiveTest,VectorOfDoubleTypeDeserialization)
```

AST · строки 475–491

```
476 Объявляет — tersetests::FakeStream stream;
477 Объявляет — unsigned char size[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x05};
478 Объявляет — unsigned char bytes[5ul * sizeof(double)] = { 0xc0, 0x24, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x09, 0x1e, 0xb8, 0x51, 0xeb, 0x85, 0x1f, 0x3f, 0xa9, 0x99, 0x99, 0x99, 0x99, 0x99, 0x9a, 0x3f, 0xe7, 0xae, 0x14, 0x7a, 0xe1, 0x47, 0xae, 0x40, 0x60, 0x5c, 0xcc, 0xcc, 0xcc, 0xcc, 0xcd};
481 Вызывает stream.write(reinterpret_cast<char*>(size), sizeof(size))
482 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
483 Вызывает stream.seek(0ul)
485 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
486 Объявляет — std::vector<double> dest;
487 Вызывает archive(dest)
489 Объявляет — std::vector<double> expected{-10.0, 3.14, 0.05, 0.74, 130.9};
490 Вызывает ASSERT_ELEMENTS_NEAR(dest, expected, expected.size(), 0.001)
```

<a id="sym-94083"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 493 · function

```
TEST(BinaryInputArchiveTest,VectorOfComplexTypeDeserialization)
```

AST · строки 493–527

```
494 Объявляет — tersetests::FakeStream stream;
495 Объявляет — unsigned char size[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x02};
496 Объявляет — unsigned char bytes[28ul] = { 0x7f, // 127 0xff, // 255 0x7f, 0xff, // 32767 0xff, 0xff, // 65535 0x7f, 0xff, 0xff, 0xff, // 2147483647 0xff, 0xff, 0xff, 0xff, // 4294967295 0x7f, // 127 0xff, // 255 0x7f, 0xff, // 32767 0xff, 0xff, // 65535 0x7f, 0xff, 0xff, 0xff, // 2147483647 0xff, 0xff, 0xff, 0xff // 4294967295 };
510 Вызывает stream.write(reinterpret_cast<char*>(size), sizeof(size))
511 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
512 Вызывает stream.seek(0ul)
514 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
515 Объявляет — std::vector<ComplexType> dest;
516 Вызывает archive(dest)
518 Вызывает ASSERT_EQ(dest.size(), 2ul)
519 Перебор — for (const auto& ct : dest)
520   Вызывает ASSERT_EQ(ct.a, 127)
521   Вызывает ASSERT_EQ(ct.b, 255u)
522   Вызывает ASSERT_EQ(ct.c, 32767)
523   Вызывает ASSERT_EQ(ct.d, 65535u)
524   Вызывает ASSERT_EQ(ct.e, 2147483647)
525   Вызывает ASSERT_EQ(ct.f, 4294967295u)
```

<a id="sym-94084"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 529 · function

```
TEST(BinaryInputArchiveTest,DynArrayOfPrimitiveStructsDeserialization)
```

AST · строки 529–563

```
530 Объявляет — tersetests::FakeStream stream;
531 Объявляет — unsigned char size[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x02};
532 Объявляет — unsigned char bytes[28ul] = { 0x7f, // 127 0xff, // 255 0x7f, 0xff, // 32767 0xff, 0xff, // 65535 0x7f, 0xff, 0xff, 0xff, // 2147483647 0xff, 0xff, 0xff, 0xff, // 4294967295 0x7f, // 127 0xff, // 255 0x7f, 0xff, // 32767 0xff, 0xff, // 65535 0x7f, 0xff, 0xff, 0xff, // 2147483647 0xff, 0xff, 0xff, 0xff // 4294967295 };
546 Вызывает stream.write(reinterpret_cast<char*>(size), sizeof(size))
547 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
548 Вызывает stream.seek(0ul)
550 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
551 Объявляет — terse::DynArray<ComplexType, pma::PolyAllocator<ComplexType>> dest;
552 Вызывает archive(dest)
554 Вызывает ASSERT_EQ(dest.size(), 2ul)
555 Перебор — for (const auto& ct : dest)
556   Вызывает ASSERT_EQ(ct.a, 127)
557   Вызывает ASSERT_EQ(ct.b, 255u)
558   Вызывает ASSERT_EQ(ct.c, 32767)
559   Вызывает ASSERT_EQ(ct.d, 65535u)
560   Вызывает ASSERT_EQ(ct.e, 2147483647)
561   Вызывает ASSERT_EQ(ct.f, 4294967295u)
```

<a id="sym-94085"></a>

## INeedAMemoryResource::INeedAMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 566 · function

```
INeedAMemoryResource::INeedAMemoryResource(pma::MemoryResource * memRes)
```

AST · строки 566–569

```
566 Инициализирует — : pMemRes{memRes}, number{}
568 Пустое тело функции.
```

<a id="sym-94086"></a>

## INeedAMemoryResource::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 572 · function

```
void INeedAMemoryResource::serialize(Archive & archive)
```

Передаёт управление archive с аргументами number. Сам вызов записан как отдельная инструкция.

AST · строки 572–574

```
573 Вызывает archive(number)
```

<a id="sym-94087"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 581 · function

```
TEST(BinaryInputArchiveTest,VectorOfTypeConstructibleFromMemoryResourceDeserialization)
```

AST · строки 581–600

```
582 Объявляет — tersetests::FakeStream stream;
583 Объявляет — unsigned char size[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x01};
584 Объявляет — unsigned char bytes[sizeof(std::int32_t)] = {0x00, 0x00, 0x04, 0xd2};
585 Вызывает stream.write(reinterpret_cast<char*>(size), sizeof(size))
586 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
587 Вызывает stream.seek(0ul)
589 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
590 Объявляет — pma::AlignedMemoryResource memRes;
591 Объявляет — std::vector<INeedAMemoryResource, pma::PolyAllocator<INeedAMemoryResource>> dest{ pma::PolyAllocator<INeedAMemoryResource>{&memRes}};
593 Вызывает archive(dest)
595 Вызывает ASSERT_EQ(dest.size(), 1ul)
596 Перебор — for (const auto& inamr : dest)
597   Вызывает ASSERT_EQ(inamr.number, 1234)
598   Вызывает ASSERT_EQ(inamr.pMemRes, &memRes)
```

<a id="sym-94088"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 602 · function

```
TEST(BinaryInputArchiveTest,VectorOfStringDeserialization)
```

AST · строки 602–634

```
603 Объявляет — tersetests::FakeStream stream;
604 Объявляет — unsigned char vectorSize[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x02};
605 Объявляет — unsigned char stringSize[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x08};
606 Объявляет — unsigned char stringBytes[8ul] = { 0x61, // 'a' 0x62, // 'b' 0x63, // 'c' 0x64, // 'd' 0x65, // 'e' 0x66, // 'f' 0x67, // 'g' 0x68 // 'h' };
616 Вызывает stream.write(reinterpret_cast<char*>(vectorSize), sizeof(vectorSize))
618 Вызывает stream.write(reinterpret_cast<char*>(stringSize), sizeof(stringSize))
619 Вызывает stream.write(reinterpret_cast<char*>(stringBytes), sizeof(stringBytes))
621 Вызывает stream.write(reinterpret_cast<char*>(stringSize), sizeof(stringSize))
622 Вызывает stream.write(reinterpret_cast<char*>(stringBytes), sizeof(stringBytes))
624 Вызывает stream.seek(0ul)
626 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
627 Объявляет — std::vector<std::string> dest;
628 Вызывает archive(dest)
630 Вызывает ASSERT_EQ(dest.size(), 2ul)
631 Перебор — for (const auto& s : dest)
632   Вызывает ASSERT_EQ(s, "abcdefgh")
```

<a id="sym-94089"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 636 · function

```
TEST(BinaryInputArchiveTest,VectorOfPairOfStringsDeserialization)
```

AST · строки 636–667

```
637 Объявляет — tersetests::FakeStream stream;
638 Объявляет — unsigned char vectorSize[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x02};
639 Объявляет — unsigned char stringSize[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x04};
640 Объявляет — unsigned char keyBytes[4ul] = {0x61, 0x62, 0x63, 0x64};
641 Объявляет — unsigned char valueBytes[4ul] = {0x65, 0x66, 0x67, 0x68};
642 Вызывает stream.write(reinterpret_cast<char*>(vectorSize), sizeof(vectorSize))
644 Вызывает stream.write(reinterpret_cast<char*>(stringSize), sizeof(stringSize))
645 Вызывает stream.write(reinterpret_cast<char*>(keyBytes), sizeof(keyBytes))
647 Вызывает stream.write(reinterpret_cast<char*>(stringSize), sizeof(stringSize))
648 Вызывает stream.write(reinterpret_cast<char*>(valueBytes), sizeof(valueBytes))
650 Вызывает stream.write(reinterpret_cast<char*>(stringSize), sizeof(stringSize))
651 Вызывает stream.write(reinterpret_cast<char*>(keyBytes), sizeof(keyBytes))
653 Вызывает stream.write(reinterpret_cast<char*>(stringSize), sizeof(stringSize))
654 Вызывает stream.write(reinterpret_cast<char*>(valueBytes), sizeof(valueBytes))
656 Вызывает stream.seek(0ul)
658 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
659 Объявляет — std::vector<std::pair<std::string, std::string>> dest;
660 Вызывает archive(dest)
662 Вызывает ASSERT_EQ(dest.size(), 2ul)
663 Перебор — for (const auto& s : dest)
664   Вызывает ASSERT_EQ(s.first, "abcd")
665   Вызывает ASSERT_EQ(s.second, "efgh")
```

<a id="sym-94090"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 669 · function

```
TEST(BinaryInputArchiveTest,VectorOfVectorOfPrimitiveTypeDeserialization)
```

AST · строки 669–712

```
670 Объявляет — tersetests::FakeStream stream;
671 Объявляет — unsigned char outerVectorSize[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x02};
672 Объявляет — unsigned char innerVectorSize[sizeof(std::uint32_t)] = {0x00, 0x00, 0x00, 0x04};
673 Объявляет — unsigned char innerVectorBytes[4ul * sizeof(std::uint16_t)] = { 0x00, 0x04, // 4 0x00, 0x10, // 16 0x01, 0x00, // 256 0x10, 0x00 // 4096 };
683 Вызывает stream.write(reinterpret_cast<char*>(outerVectorSize), sizeof(outerVectorSize))
685 Вызывает stream.write(reinterpret_cast<char*>(innerVectorSize), sizeof(innerVectorSize))
686 Вызывает stream.write(reinterpret_cast<char*>(innerVectorBytes), sizeof(innerVectorBytes))
688 Вызывает stream.write(reinterpret_cast<char*>(innerVectorSize), sizeof(innerVectorSize))
689 Вызывает stream.write(reinterpret_cast<char*>(innerVectorBytes), sizeof(innerVectorBytes))
690 Вызывает stream.seek(0ul)
692 Объявляет — pma::AlignedMemoryResource memRes;
693 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
694 Объявляет — pma::Vector<pma::Vector<std::uint16_t>> outer{&memRes};
695 Вызывает archive(outer)
698 Вызывает ASSERT_EQ(outer.size(), 2ul)
699 Перебор — for (const auto& inner : outer)
700   Вызывает ASSERT_EQ(inner.size(), 4ul)
701   Вызывает ASSERT_EQ(inner[0], 4)
702   Вызывает ASSERT_EQ(inner[1], 16)
703   Вызывает ASSERT_EQ(inner[2], 256)
704   Вызывает ASSERT_EQ(inner[3], 4096)
708 Вызывает ASSERT_EQ(&memRes, outer.get_allocator().getMemoryResource())
709 Перебор — for (const auto& inner : outer)
710   Вызывает ASSERT_EQ(&memRes, inner.get_allocator().getMemoryResource())
```

<a id="sym-94091"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 714 · function

```
TEST(BinaryInputArchiveTest,MixedNestedTypes)
```

AST · строки 714–757

```
715 Объявляет — tersetests::FakeStream stream;
716 Объявляет — unsigned char bytes[68ul] = { 0x00, 0x00, 0x00, 0x01, // 1 0x00, 0x00, 0x00, 0x04, // 4 0x72, 0x6f, 0x6f, 0x74, // "root" 0x00, 0x00, 0x00, 0x02, // 2 0x00, 0x00, 0x00, 0x03, // 3 0x00, 0x01, 0x00, 0x02, 0x00, 0x03, // 1, 2, 3 0x00, 0x00, 0x00, 0x03, // 3 0x3c, 0x23, 0xd7, 0x0a, 0x3f, 0x7d, 0x70, 0xa4, 0x40, 0x48, 0xf5, 0xc3, // 0.01f, 0.99f, 3.14f 0x00, 0x00, 0x00, 0x03, // 3 0x00, 0x01, 0x00, 0x02, 0x00, 0x03, // 1, 2, 3 0x00, 0x00, 0x00, 0x03, // 3 0x3c, 0x23, 0xd7, 0x0a, 0x3f, 0x7d, 0x70, 0xa4, 0x40, 0x48, 0xf5, 0xc3 // 0.01f, 0.99f, 3.14f };
730 Вызывает stream.write(reinterpret_cast<char*>(bytes), sizeof(bytes))
731 Вызывает stream.seek(0ul)
733 Объявляет — pma::AlignedMemoryResource memRes;
734 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
735 Объявляет — pma::Vector<Root> dest{&memRes};
737 Вызывает archive(dest)
739 Вызывает ASSERT_EQ(dest.size(), 1ul)
740 Перебор — for (const auto& root : dest)
741   Вызывает ASSERT_EQ(root.name, "root")
742   Вызывает ASSERT_EQ(root.children.size(), 2ul)
743   Вызывает ASSERT_EQ(root.children.get_allocator().getMemoryResource(), &memRes)
744   Перебор — for (const auto& child : root.children)
745     Вызывает ASSERT_EQ(child.integers.size(), 3ul)
746     Вызывает ASSERT_EQ(child.integers.get_allocator().getMemoryResource(), &memRes)
747     Вызывает ASSERT_EQ(child.integers[0], 1)
748     Вызывает ASSERT_EQ(child.integers[1], 2)
749     Вызывает ASSERT_EQ(child.integers[2], 3)
750     Вызывает ASSERT_EQ(child.floats.size(), 3ul)
751     Вызывает ASSERT_EQ(child.floats.get_allocator().getMemoryResource(), &memRes)
752     Вызывает ASSERT_EQ(child.floats[0], 0.01f)
753     Вызывает ASSERT_EQ(child.floats[1], 0.99f)
754     Вызывает ASSERT_EQ(child.floats[2], 3.14f)
```

<a id="sym-94092"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 759 · function

```
TEST(BinaryInputArchiveTest,AttachUserData)
```

AST · строки 759–766

```
760 Объявляет — int userData = {};
761 Объявляет — tersetests::FakeStream stream;
762 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
763 Вызывает ASSERT_EQ(archive.getUserData(), nullptr)
764 Вызывает archive.setUserData(&userData)
765 Вызывает ASSERT_EQ(archive.getUserData(), &userData)
```

<a id="sym-94093"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryInputArchive.cpp, строка 768 · function

```
TEST(BinaryInputArchiveTest,LoadVersionedType)
```

AST · строки 768–787

```
769 Объявляет — unsigned char bytesv1[] = {0x00, 0x00, 0x04, 0xd2};
770 Объявляет — unsigned char bytesv2[] = {0x00, 0x00, 0x04, 0xd2, 0x00, 0xff};
772 Объявляет — tersetests::FakeStream stream;
773 Вызывает stream.write(reinterpret_cast<char*>(bytesv1), sizeof(bytesv1))
774 Вызывает stream.write(reinterpret_cast<char*>(bytesv2), sizeof(bytesv2))
775 Вызывает stream.seek(0ul)
776 Объявляет — terse::BinaryInputArchive<tersetests::FakeStream> archive(&stream);
778 Объявляет — UpgradedSerializableType destv1{};
779 Вызывает archive(terse::versioned(destv1, terse::Version<1>{}))
780 Вызывает ASSERT_EQ(destv1.a, 1234u)
781 Вызывает ASSERT_EQ(destv1.b, 0u)
783 Объявляет — UpgradedSerializableType destv2{};
784 Вызывает archive(terse::versioned(destv2, terse::Version<2>{}))
785 Вызывает ASSERT_EQ(destv2.a, 1234u)
786 Вызывает ASSERT_EQ(destv2.b, 255u)
```

<a id="sym-94094"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 28 · function

```
TEST(BinaryOutputArchiveTest,StreamInsertionOperator)
```

AST · строки 28–51

```
29 Объявляет — std::int32_t source1 = 1234;
30 Объявляет — std::int32_t source2 = 5678;
32 Объявляет — tersetests::FakeStream stream;
33 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
34 Операция — archive << source1 << source2
36 Объявляет — unsigned char expected[sizeof(std::int32_t) * 2ul] = { 0x00, 0x00, 0x04, 0xd2, // 1234 0x00, 0x00, 0x16, 0x2e // 5678 };
46 Объявляет — unsigned char bytes[sizeof(expected)];
47 Вызывает stream.seek(0ul)
48 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
50 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94095"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 53 · function

```
TEST(BinaryOutputArchiveTest,ArchiveOffset)
```

AST · строки 53–81

```
54 Объявляет — OffsetUtilizer source{};
55 Записывает в source.a значение 1234
56 Записывает в source.b значение 'x'
57 Записывает в source.c значение "abcd"
58 Записывает в source.firstInt значение 256
59 Записывает в source.secondInt значение 1024
61 Объявляет — tersetests::FakeStream stream;
62 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
63 Операция — archive << source
65 Объявляет — unsigned char expected[33ul] = { 0x00, 0x00, 0x00, 0x19, // layerStart offset 0x00, 0x00, 0x00, 0x19, // first offset 0x00, 0x00, 0x00, 0x1d, // second offset 0x00, 0x00, 0x04, 0xd2, // a = 1234 0x78, // b = 'x' 0x00, 0x00, 0x00, 0x04, // c size = 4 0x61, 0x62, 0x63, 0x64, // c = 'abcd' 0x00, 0x00, 0x01, 0x00, // firstInt = 256 0x00, 0x00, 0x04, 0x00 // secondInt = 1024 };
77 Объявляет — unsigned char bytes[sizeof(expected)];
78 Вызывает stream.seek(0ul)
79 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
80 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94096"></a>

## OffsetSizeTest::OffsetSizeTest

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 95 · function

```
OffsetSizeTest::OffsetSizeTest()
```

AST · строки 95–104

```
95 Инициализирует — : somePadding{}, size{}, size2{}, base{}, a{}, b{}, c{}, sizeMarker{size, base}
103 Пустое тело функции.
```

<a id="sym-94097"></a>

## OffsetSizeTest::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 107 · function

```
void OffsetSizeTest::serialize(Archive & archive)
```

AST · строки 107–109

```
108 Вызывает archive(somePadding, size, size2, base, a, b, c, sizeMarker, terse::proxy(size2, base))
```

<a id="sym-94098"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 112 · function

```
TEST(BinaryOutputArchiveTest,ArchiveSizeIsRelativeToOffset)
```

AST · строки 112–140

```
113 Объявляет — OffsetSizeTest source{};
114 Записывает в source.somePadding значение 4u
115 Записывает в source.a значение 1234
116 Записывает в source.b значение 'x'
117 Записывает в source.c значение "abcd"
119 Объявляет — tersetests::FakeStream stream;
120 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
121 Операция — archive << source
123 Объявляет — unsigned char expected[25ul] = { 0x00, 0x00, 0x00, 0x04, // somePadding 0x00, 0x00, 0x00, 0x0d, // size 0x00, 0x00, 0x00, 0x0d, // size2 0x00, 0x00, 0x04, 0xd2, // a = 1234 0x78, // b = 'x' 0x00, 0x00, 0x00, 0x04, // c size = 4 0x61, 0x62, 0x63, 0x64 // c = 'abcd' };
133 Вызывает ASSERT_EQ(stream.size(), sizeof(expected))
134 Объявляет — unsigned char bytes[sizeof(expected)];
135 Вызывает stream.seek(0ul)
136 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
137 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
138 Вызывает ASSERT_EQ(source.size.value, 13ul)
139 Вызывает ASSERT_EQ(source.size2.value, 13ul)
```

<a id="sym-94099"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 142 · function

```
TEST(BinaryOutputArchiveTest,LittleEndianDataSerialization)
```

AST · строки 142–155

```
143 Объявляет — std::int32_t source = 1234;
145 Объявляет — tersetests::FakeStream stream;
146 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream, std::uint32_t, std::uint32_t, terse::Endianness::Little> archive(&stream);
147 Вызывает archive(source)
149 Объявляет — unsigned char expected[sizeof(std::int32_t)] = {0xd2, 0x04, 0x00, 0x00};
150 Объявляет — unsigned char bytes[sizeof(expected)];
151 Вызывает stream.seek(0ul)
152 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
154 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94100"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 157 · function

```
TEST(BinaryOutputArchiveTest,PrimitiveTypeSerialization)
```

AST · строки 157–170

```
158 Объявляет — std::int32_t source = 1234;
160 Объявляет — tersetests::FakeStream stream;
161 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
162 Вызывает archive(source)
164 Объявляет — unsigned char expected[sizeof(std::int32_t)] = {0x00, 0x00, 0x04, 0xd2};
165 Объявляет — unsigned char bytes[sizeof(expected)];
166 Вызывает stream.seek(0ul)
167 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
169 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94101"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 172 · function

```
TEST(BinaryOutputArchiveTest,ComplexTypeSerialization)
```

AST · строки 172–200

```
173 Объявляет — ComplexType source{127, 255, 32767, 65535, 2147483647, 4294967295};
175 Объявляет — tersetests::FakeStream stream;
176 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
177 Вызывает archive(source)
179 Объявляет — unsigned char expected[14ul] = { 0x7f, // 127 0xff, // 255 0x7f, 0xff, // 32767 0xff, 0xff, // 65535 0x7f, 0xff, 0xff, 0xff, // 2147483647 0xff, 0xff, 0xff, 0xff, // 4294967295 };
195 Объявляет — unsigned char bytes[sizeof(expected)];
196 Вызывает stream.seek(0ul)
197 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
199 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94102"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 202 · function

```
TEST(BinaryOutputArchiveTest,FreeSerialize)
```

AST · строки 202–222

```
203 Объявляет — SerializableByFreeSerialize source{4294967295u, 65535u};
205 Объявляет — tersetests::FakeStream stream;
206 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
207 Вызывает archive(source)
209 Объявляет — unsigned char expected[6ul] = { 0xff, 0xff, 0xff, 0xff, // 4294967295 0xff, 0xff // 65535 };
217 Объявляет — unsigned char bytes[sizeof(expected)];
218 Вызывает stream.seek(0ul)
219 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
221 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94103"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 224 · function

```
TEST(BinaryOutputArchiveTest,FreeSave)
```

AST · строки 224–244

```
225 Объявляет — SerializableByFreeLoadSave source{4294967295u, 65535u};
227 Объявляет — tersetests::FakeStream stream;
228 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
229 Вызывает archive(source)
231 Объявляет — unsigned char expected[6ul] = { 0xff, 0xff, 0xff, 0xff, // 4294967295 0xff, 0xff // 65535 };
239 Объявляет — unsigned char bytes[sizeof(expected)];
240 Вызывает stream.seek(0ul)
241 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
243 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94104"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 246 · function

```
TEST(BinaryOutputArchiveTest,StringSerialization)
```

AST · строки 246–272

```
247 Объявляет — std::string source{"abcdefgh"};
249 Объявляет — tersetests::FakeStream stream;
250 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
251 Вызывает archive(source)
253 Объявляет — unsigned char expected[12ul] = { 0x00, 0x00, 0x00, 0x08, // 8 0x61, // 'a' 0x62, // 'b' 0x63, // 'c' 0x64, // 'd' 0x65, // 'e' 0x66, // 'f' 0x67, // 'g' 0x68 // 'h' };
267 Объявляет — unsigned char bytes[sizeof(expected)];
268 Вызывает stream.seek(0ul)
269 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
271 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94105"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 274 · function

```
TEST(BinaryOutputArchiveTest,BlobSerialization)
```

AST · строки 274–294

```
275 Объявляет — terse::Blob<char, pma::PolyAllocator<char>> dest;
276 Вызывает dest.setSize(4ul)
277 Вызывает std::memcpy(dest.data(), "abcd", dest.size())
279 Объявляет — tersetests::FakeStream stream;
280 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
281 Вызывает archive(dest)
283 Объявляет — unsigned char expected[4ul] = { 0x61, // 'a' 0x62, // 'b' 0x63, // 'c' 0x64 // 'd' };
289 Объявляет — unsigned char bytes[sizeof(expected)];
290 Вызывает stream.seek(0ul)
291 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
293 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94106"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 296 · function

```
TEST(BinaryOutputArchiveTest,VectorOfIntegerTypeSerialization)
```

AST · строки 296–315

```
297 Объявляет — std::vector<std::int32_t> source{16, 256, 4096, 65536};
299 Объявляет — tersetests::FakeStream stream;
300 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
301 Вызывает archive(source)
303 Объявляет — unsigned char expected[5ul * sizeof(std::int32_t)] = { 0x00, 0x00, 0x00, 0x04, // 4 0x00, 0x00, 0x00, 0x10, // 16 0x00, 0x00, 0x01, 0x00, // 256 0x00, 0x00, 0x10, 0x00, // 4096 0x00, 0x01, 0x00, 0x00 // 65536 };
310 Объявляет — unsigned char bytes[sizeof(expected)];
311 Вызывает stream.seek(0ul)
312 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
314 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94107"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 317 · function

```
TEST(BinaryOutputArchiveTest,VectorOfFloatTypeSerialization)
```

AST · строки 317–336

```
318 Объявляет — std::vector<float> source{1.2f, 3.14f, 0.05f, 0.74f};
320 Объявляет — tersetests::FakeStream stream;
321 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
322 Вызывает archive(source)
324 Объявляет — unsigned char expected[5ul * sizeof(float)] = { 0x00, 0x00, 0x00, 0x04, // 4 0x3f, 0x99, 0x99, 0x9a, // 1.2f 0x40, 0x48, 0xf5, 0xc3, // 3.14f 0x3d, 0x4c, 0xcc, 0xcd, // 0.05f 0x3f, 0x3d, 0x70, 0xa4 // 0.74f };
331 Объявляет — unsigned char bytes[sizeof(expected)];
332 Вызывает stream.seek(0ul)
333 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
335 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94108"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 338 · function

```
TEST(BinaryOutputArchiveTest,VectorOfComplexTypeSerialization)
```

AST · строки 338–367

```
339 Объявляет — std::vector<ComplexType> source;
340 Вызывает source.push_back({127, 255, 32767, 65535, 2147483647, 4294967295})
341 Вызывает source.push_back({127, 255, 32767, 65535, 2147483647, 4294967295})
343 Объявляет — tersetests::FakeStream stream;
344 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
345 Вызывает archive(source)
347 Объявляет — unsigned char expected[32ul] = { 0x00, 0x00, 0x00, 0x02, // 2 0x7f, // 127 0xff, // 255 0x7f, 0xff, // 32767 0xff, 0xff, // 65535 0x7f, 0xff, 0xff, 0xff, // 2147483647 0xff, 0xff, 0xff, 0xff, // 4294967295 0x7f, // 127 0xff, // 255 0x7f, 0xff, // 32767 0xff, 0xff, // 65535 0x7f, 0xff, 0xff, 0xff, // 2147483647 0xff, 0xff, 0xff, 0xff // 4294967295 };
362 Объявляет — unsigned char bytes[sizeof(expected)];
363 Вызывает stream.seek(0ul)
364 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
366 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94109"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 369 · function

```
TEST(BinaryOutputArchiveTest,DynArrayOfPrimitiveStructSerialization)
```

AST · строки 369–399

```
370 Объявляет — terse::DynArray<ComplexType, pma::PolyAllocator<ComplexType>> source;
371 Вызывает source.resize_uninitialized(2ul)
372 Записывает в source[0] значение {127, 255, 32767, 65535, 2147483647, 4294967295}
373 Записывает в source[1] значение {127, 255, 32767, 65535, 2147483647, 4294967295}
375 Объявляет — tersetests::FakeStream stream;
376 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
377 Вызывает archive(source)
379 Объявляет — unsigned char expected[32ul] = { 0x00, 0x00, 0x00, 0x02, // 2 0x7f, // 127 0xff, // 255 0x7f, 0xff, // 32767 0xff, 0xff, // 65535 0x7f, 0xff, 0xff, 0xff, // 2147483647 0xff, 0xff, 0xff, 0xff, // 4294967295 0x7f, // 127 0xff, // 255 0x7f, 0xff, // 32767 0xff, 0xff, // 65535 0x7f, 0xff, 0xff, 0xff, // 2147483647 0xff, 0xff, 0xff, 0xff // 4294967295 };
394 Объявляет — unsigned char bytes[sizeof(expected)];
395 Вызывает stream.seek(0ul)
396 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
398 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94110"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 401 · function

```
TEST(BinaryOutputArchiveTest,VectorOfStringSerialization)
```

AST · строки 401–420

```
402 Объявляет — std::vector<std::string> source{"abcdefgh", "abcdefgh"};
404 Объявляет — tersetests::FakeStream stream;
405 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
406 Вызывает archive(source)
408 Объявляет — unsigned char expected[28ul] = { 0x00, 0x00, 0x00, 0x02, // 2 0x00, 0x00, 0x00, 0x08, // 8 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, // "abcdefgh" 0x00, 0x00, 0x00, 0x08, // 8 0x61, 0x62, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68 // "abcdefgh" };
415 Объявляет — unsigned char bytes[sizeof(expected)];
416 Вызывает stream.seek(0ul)
417 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
419 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94111"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 422 · function

```
TEST(BinaryOutputArchiveTest,VectorOfPairOfStringsSerialization)
```

AST · строки 422–446

```
423 Операция — using KeyValue = std::pair<std::string, std::string>;
424 Объявляет — std::vector<KeyValue> source{{"abcd", "efgh"}, {"abcd", "efgh"}};
426 Объявляет — tersetests::FakeStream stream;
427 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
428 Вызывает archive(source)
430 Объявляет — unsigned char expected[36ul] = { 0x00, 0x00, 0x00, 0x02, // 2 0x00, 0x00, 0x00, 0x04, // 4 0x61, 0x62, 0x63, 0x64, // "abcd" 0x00, 0x00, 0x00, 0x04, // 4 0x65, 0x66, 0x67, 0x68, // "efgh" 0x00, 0x00, 0x00, 0x04, // 4 0x61, 0x62, 0x63, 0x64, // "abcd" 0x00, 0x00, 0x00, 0x04, // 4 0x65, 0x66, 0x67, 0x68, // "efgh" };
441 Объявляет — unsigned char bytes[sizeof(expected)];
442 Вызывает stream.seek(0ul)
443 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
445 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94112"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 448 · function

```
TEST(BinaryOutputArchiveTest,VectorOfVectorOfPrimitiveTypeSerialization)
```

AST · строки 448–468

```
449 Объявляет — pma::Vector<std::uint16_t> values{4, 16, 256, 4096};
450 Объявляет — std::vector<pma::Vector<std::uint16_t>> source{values, values};
452 Объявляет — tersetests::FakeStream stream;
453 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
454 Вызывает archive(source)
456 Объявляет — unsigned char expected[28ul] = { 0x00, 0x00, 0x00, 0x02, // 2 0x00, 0x00, 0x00, 0x04, // 4 0x00, 0x04, 0x00, 0x10, 0x01, 0x00, 0x10, 0x00, // 4, 16, 256, 4096 0x00, 0x00, 0x00, 0x04, // 4 0x00, 0x04, 0x00, 0x10, 0x01, 0x00, 0x10, 0x00 // 4, 16, 256, 4096 };
463 Объявляет — unsigned char bytes[sizeof(expected)];
464 Вызывает stream.seek(0ul)
465 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
467 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94113"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 470 · function

```
TEST(BinaryOutputArchiveTest,MixedNestedTypes)
```

AST · строки 470–520

```
471 Объявляет — pma::AlignedMemoryResource memRes;
473 Объявляет — Root root{&memRes};
474 Записывает в root.name значение "root"
476 Объявляет — Child child1{&memRes};
477 Вызывает child1.integers.push_back(1)
478 Вызывает child1.integers.push_back(2)
479 Вызывает child1.integers.push_back(3)
480 Вызывает child1.floats.push_back(0.01f)
481 Вызывает child1.floats.push_back(0.99f)
482 Вызывает child1.floats.push_back(3.14f)
483 Объявляет — Child child2{&memRes};
484 Вызывает child2.integers.push_back(1)
485 Вызывает child2.integers.push_back(2)
486 Вызывает child2.integers.push_back(3)
487 Вызывает child2.floats.push_back(0.01f)
488 Вызывает child2.floats.push_back(0.99f)
489 Вызывает child2.floats.push_back(3.14f)
491 Вызывает root.children.push_back(std::move(child1))
492 Вызывает root.children.push_back(std::move(child2))
494 Объявляет — pma::Vector<Root> source{&memRes};
495 Вызывает source.push_back(std::move(root))
497 Объявляет — tersetests::FakeStream stream;
498 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
499 Вызывает archive(source)
501 Объявляет — unsigned char expected[68ul] = { 0x00, 0x00, 0x00, 0x01, // 1 0x00, 0x00, 0x00, 0x04, // 4 0x72, 0x6f, 0x6f, 0x74, // "root" 0x00, 0x00, 0x00, 0x02, // 2 0x00, 0x00, 0x00, 0x03, // 3 0x00, 0x01, 0x00, 0x02, 0x00, 0x03, // 1, 2, 3 0x00, 0x00, 0x00, 0x03, // 3 0x3c, 0x23, 0xd7, 0x0a, 0x3f, 0x7d, 0x70, 0xa4, 0x40, 0x48, 0xf5, 0xc3, // 0.01f, 0.99f, 3.14f 0x00, 0x00, 0x00, 0x03, // 3 0x00, 0x01, 0x00, 0x02, 0x00, 0x03, // 1, 2, 3 0x00, 0x00, 0x00, 0x03, // 3 0x3c, 0x23, 0xd7, 0x0a, 0x3f, 0x7d, 0x70, 0xa4, 0x40, 0x48, 0xf5, 0xc3 // 0.01f, 0.99f, 3.14f };
515 Объявляет — unsigned char bytes[sizeof(expected)];
516 Вызывает stream.seek(0ul)
517 Вызывает stream.read(reinterpret_cast<char*>(bytes), sizeof(expected))
519 Вызывает ASSERT_ELEMENTS_EQ(bytes, expected, sizeof(expected))
```

<a id="sym-94114"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 522 · function

```
TEST(BinaryOutputArchiveTest,AttachUserData)
```

AST · строки 522–529

```
523 Объявляет — int userData = {};
524 Объявляет — tersetests::FakeStream stream;
525 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
526 Вызывает ASSERT_EQ(archive.getUserData(), nullptr)
527 Вызывает archive.setUserData(&userData)
528 Вызывает ASSERT_EQ(archive.getUserData(), &userData)
```

<a id="sym-94115"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/binary/TestBinaryOutputArchive.cpp, строка 531 · function

```
TEST(BinaryOutputArchiveTest,SaveVersionedType)
```

AST · строки 531–550

```
532 Объявляет — UpgradedSerializableType source{1234u, 255u};
534 Объявляет — tersetests::FakeStream stream;
535 Объявляет — terse::BinaryOutputArchive<tersetests::FakeStream> archive(&stream);
536 Вызывает archive(terse::versioned(source, terse::Version<1>{}))
537 Вызывает archive(terse::versioned(source, terse::Version<2>{}))
539 Объявляет — unsigned char expectedv1[] = {0x00, 0x00, 0x04, 0xd2};
540 Объявляет — unsigned char expectedv2[] = {0x00, 0x00, 0x04, 0xd2, 0x00, 0xff};
542 Объявляет — unsigned char bytesv1[sizeof(expectedv1)];
543 Объявляет — unsigned char bytesv2[sizeof(expectedv2)];
544 Вызывает stream.seek(0ul)
545 Вызывает stream.read(reinterpret_cast<char*>(bytesv1), sizeof(bytesv1))
546 Вызывает stream.read(reinterpret_cast<char*>(bytesv2), sizeof(bytesv2))
548 Вызывает ASSERT_ELEMENTS_EQ(bytesv1, expectedv1, sizeof(expectedv1))
549 Вызывает ASSERT_ELEMENTS_EQ(bytesv2, expectedv2, sizeof(expectedv2))
```

<a id="sym-94116"></a>

## JSONStruct::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/Common.h, строка 27 · function

```
void JSONStruct::serialize(Archive & archive)
```

AST · строки 27–40

```
28 Вызывает archive.label("a")
29 Вызывает archive(a)
30 Вызывает archive.label("b")
31 Вызывает archive(b)
32 Вызывает archive.label("c")
33 Вызывает archive(c)
34 Вызывает archive.label("d")
35 Вызывает archive(d)
36 Вызывает archive.label("e")
37 Вызывает archive(e)
38 Вызывает archive.label("f")
39 Вызывает archive(f)
```

<a id="sym-94117"></a>

## operator ==

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/Common.h, строка 43 · function

```
bool operator ==(const JSONStruct & lhs,const JSONStruct & rhs)
```

AST · строки 43–45

```
44 Возвращает (lhs.a == rhs.a) && (lhs.b == rhs.b) && (lhs.c == rhs.c) && (lhs.d == rhs.d) && (lhs.e == rhs.e) && (lhs.f == rhs.f)
```

<a id="sym-94118"></a>

## NestedJSONStruct::NestedVector::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/Common.h, строка 56 · function

```
void NestedJSONStruct::NestedVector::serialize(Archive & archive)
```

AST · строки 56–59

```
57 Вызывает archive.label("nested array in struct")
58 Вызывает archive(cc)
```

<a id="sym-94119"></a>

## NestedJSONStruct::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/Common.h, строка 65 · function

```
void NestedJSONStruct::serialize(Archive & archive)
```

AST · строки 65–74

```
66 Вызывает archive.label("first")
67 Вызывает archive(a)
68 Вызывает archive.label("another")
69 Вызывает archive(b)
70 Вызывает archive.label("array")
71 Вызывает archive(c)
72 Вызывает archive.label("array_in_struct")
73 Вызывает archive(d)
```

<a id="sym-94120"></a>

## operator ==

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/Common.h, строка 77 · function

```
bool operator ==(const NestedJSONStruct::NestedVector & lhs,const NestedJSONStruct::NestedVector & rhs)
```

AST · строки 77–79

```
78 Возвращает (lhs.cc == rhs.cc)
```

<a id="sym-94121"></a>

## operator ==

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/Common.h, строка 81 · function

```
bool operator ==(const NestedJSONStruct & lhs,const NestedJSONStruct & rhs)
```

AST · строки 81–83

```
82 Возвращает (lhs.a == rhs.a) && (lhs.b == rhs.b) && (lhs.c == rhs.c) && (lhs.d == rhs.d)
```

<a id="sym-94122"></a>

## InnerOpaque::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/Common.h, строка 90 · function

```
void InnerOpaque::serialize(Archive & archive)
```

AST · строки 90–95

```
91 Вызывает archive.label("a")
92 Вызывает archive(a)
93 Вызывает archive.label("b")
94 Вызывает archive(b)
```

<a id="sym-94123"></a>

## OuterTransparent::serialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/Common.h, строка 102 · function

```
void OuterTransparent::serialize(Archive & archive)
```

AST · строки 102–104

```
103 Вызывает archive(terse::transparent(inner))
```

<a id="sym-94124"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONInputArchive.cpp, строка 22 · function

```
TEST(JSONInputArchiveTest,InputPrimitiveStruct)
```

AST · строки 22–43

```
23 Объявляет — const char data[] = "{\n" "    \"a\": 127,\n" "    \"b\": 255,\n" "    \"c\": 32767,\n" "    \"d\": 65535,\n" "    \"e\": 2147483647,\n" "    \"f\": 4294967295\n" "}";
31 Объявляет — JSONStruct expected = {127, 255, 32767, 65535, 2147483647, 4294967295};
33 Объявляет — tersetests::FakeStream stream;
34 Вызывает stream.write(reinterpret_cast<const char*>(&data), sizeof(data))
35 Вызывает stream.seek(0ul)
37 Объявляет — terse::JSONInputArchive<tersetests::FakeStream> archive{&stream};
38 Объявляет — JSONStruct result;
39 Операция — archive >> result
41 Вызывает ASSERT_EQ(result, expected)
42 Вызывает ASSERT_TRUE(archive.isOk())
```

<a id="sym-94125"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONInputArchive.cpp, строка 45 · function

```
TEST(JSONInputArchiveTest,InputEmptyVector)
```

AST · строки 45–59

```
46 Объявляет — const char data[] = "[]";
47 Объявляет — std::vector<int> expected;
49 Объявляет — tersetests::FakeStream stream;
50 Вызывает stream.write(reinterpret_cast<const char*>(&data), sizeof(data))
51 Вызывает stream.seek(0ul)
53 Объявляет — terse::JSONInputArchive<tersetests::FakeStream> archive{&stream};
54 Объявляет — std::vector<int> result;
55 Операция — archive >> result
57 Вызывает ASSERT_EQ(result, expected)
58 Вызывает ASSERT_TRUE(archive.isOk())
```

<a id="sym-94126"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONInputArchive.cpp, строка 61 · function

```
TEST(JSONInputArchiveTest,InputVectorOfPrimitives)
```

AST · строки 61–75

```
62 Объявляет — const char data[] = "[-10, 0, 1, 10, 10000]";
63 Объявляет — std::vector<int> expected{-10, 0, 1, 10, 10000};
65 Объявляет — tersetests::FakeStream stream;
66 Вызывает stream.write(reinterpret_cast<const char*>(&data), sizeof(data))
67 Вызывает stream.seek(0ul)
69 Объявляет — terse::JSONInputArchive<tersetests::FakeStream> archive{&stream};
70 Объявляет — std::vector<int> result;
71 Операция — archive >> result
73 Вызывает ASSERT_EQ(result, expected)
74 Вызывает ASSERT_TRUE(archive.isOk())
```

<a id="sym-94127"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONInputArchive.cpp, строка 77 · function

```
TEST(JSONInputArchiveTest,InputBlob)
```

AST · строки 77–94

```
78 Объявляет — const char data[] = "\"AQIDBP8=\"";
79 Объявляет — const char expected[] = "\x1\x2\x3\x4\xFF";
81 Объявляет — tersetests::FakeStream stream;
82 Вызывает stream.write(reinterpret_cast<const char*>(&data), sizeof(data))
83 Вызывает stream.seek(0ul)
85 Объявляет — terse::JSONInputArchive<tersetests::FakeStream> archive{&stream};
86 Объявляет — terse::Blob<char, pma::PolyAllocator<char>> dest;
87 Вызывает dest.setSize(5ul)
89 Операция — archive >> dest
91 Вызывает ASSERT_EQ(dest.size(), sizeof(expected) - 1)
92 Вызывает ASSERT_ELEMENTS_EQ(dest.data(), expected, sizeof(expected) - 1)
93 Вызывает ASSERT_TRUE(archive.isOk())
```

<a id="sym-94128"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONInputArchive.cpp, строка 96 · function

```
TEST(JSONInputArchiveTest,InputCharArray)
```

AST · строки 96–110

```
97 Объявляет — const char data[] = "[\"A\", \"B\", \"C\"]";
98 Объявляет — std::array<char, 3> expected{'A', 'B', 'C'};
100 Объявляет — tersetests::FakeStream stream;
101 Вызывает stream.write(reinterpret_cast<const char*>(&data), sizeof(data))
102 Вызывает stream.seek(0ul)
104 Объявляет — terse::JSONInputArchive<tersetests::FakeStream> archive{&stream};
105 Объявляет — std::array<char, 3> result;
106 Операция — archive >> result
108 Вызывает ASSERT_EQ(result, expected)
109 Вызывает ASSERT_TRUE(archive.isOk())
```

<a id="sym-94129"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONInputArchive.cpp, строка 112 · function

```
TEST(JSONInputArchiveTest,InputVectorOfStructs)
```

AST · строки 112–150

```
113 Объявляет — const char data[] = "[" "{\n" "    \"a\": 127,\n" "    \"b\": 255,\n" "    \"c\": 32767,\n" "    \"d\": 65535,\n" "    \"e\": 2147483647,\n" "    \"f\": 4294967295\n" "}, {\n" "    \"a\": 127,\n" "    \"b\": 255,\n" "    \"c\": 32767,\n" "    \"d\": 65535,\n" "    \"e\": 2147483647,\n" "    \"f\": 4294967295\n" "}, {\n" "    \"a\": 127,\n" "    \"b\": 255,\n" "    \"c\": 32767,\n" "    \"d\": 65535,\n" "    \"e\": 2147483647,\n" "    \"f\": 4294967295\n" "}" "]";
137 Объявляет — JSONStruct strukt = {127, 255, 32767, 65535, 2147483647, 4294967295};
138 Объявляет — std::vector<JSONStruct> expected{strukt, strukt, strukt};
140 Объявляет — tersetests::FakeStream stream;
141 Вызывает stream.write(reinterpret_cast<const char*>(&data), sizeof(data))
142 Вызывает stream.seek(0ul)
144 Объявляет — terse::JSONInputArchive<tersetests::FakeStream> archive{&stream};
145 Объявляет — std::vector<JSONStruct> result;
146 Операция — archive >> result
148 Вызывает ASSERT_EQ(result, expected)
149 Вызывает ASSERT_TRUE(archive.isOk())
```

<a id="sym-94130"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONInputArchive.cpp, строка 152 · function

```
TEST(JSONInputArchiveTest,InputNestedStructs)
```

AST · строки 152–188

```
153 Объявляет — const char data[] = "{\n" "    \"first\": {\n" "        \"a\": 127,\n" "        \"b\": 255,\n" "        \"c\": 32767,\n" "        \"d\": 65535,\n" "        \"e\": 2147483647,\n" "        \"f\": 4294967295\n" "    },\n" "    \"another\": {\n" "        \"a\": 127,\n" "        \"b\": 255,\n" "        \"c\": 32767,\n" "        \"d\": 65535,\n" "        \"e\": 2147483647,\n" "        \"f\": 4294967295\n" "    },\n" "    \"array\": [10, 20, 30],\n" "    \"array_in_struct\": {\n" "        \"nested array in struct\": [-20, -1, 0, 1, 20]\n" "    }\n" "}";
175 Объявляет — JSONStruct strukt = {127, 255, 32767, 65535, 2147483647, 4294967295};
176 Объявляет — NestedJSONStruct expected{strukt, strukt, {10, 20, 30}, {{-20, -1, 0, 1, 20}}};
178 Объявляет — tersetests::FakeStream stream;
179 Вызывает stream.write(reinterpret_cast<const char*>(&data), sizeof(data))
180 Вызывает stream.seek(0ul)
182 Объявляет — terse::JSONInputArchive<tersetests::FakeStream> archive{&stream};
183 Объявляет — NestedJSONStruct result;
184 Операция — archive >> result
186 Вызывает ASSERT_EQ(result, expected)
187 Вызывает ASSERT_TRUE(archive.isOk())
```

<a id="sym-94131"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONInputArchive.cpp, строка 190 · function

```
TEST(JSONInputArchiveTest,TransparentStruct)
```

AST · строки 190–207

```
191 Объявляет — const char data[] = "{\n" "    \"a\": 10,\n" "    \"b\": 20\n" "}";
196 Объявляет — tersetests::FakeStream stream;
197 Вызывает stream.write(reinterpret_cast<const char*>(&data), sizeof(data))
198 Вызывает stream.seek(0ul)
200 Объявляет — terse::JSONInputArchive<tersetests::FakeStream> archive{&stream};
201 Объявляет — OuterTransparent result;
202 Операция — archive >> result
204 Вызывает ASSERT_EQ(result.inner.a, 10u)
205 Вызывает ASSERT_EQ(result.inner.b, 20u)
206 Вызывает ASSERT_TRUE(archive.isOk())
```

<a id="sym-94132"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONOutputArchive.cpp, строка 22 · function

```
TEST(JSONOutputArchiveTest,OutputPrimitiveStruct)
```

AST · строки 22–42

```
23 Объявляет — JSONStruct source = {127, 255, 32767, 65535, 2147483647, 4294967295};
25 Объявляет — tersetests::FakeStream stream;
26 Объявляет — terse::JSONOutputArchive<tersetests::FakeStream> archive{&stream, 4u};
27 Операция — archive << source
28 Вызывает archive.sync()
30 Объявляет — const char* expected = "{\n" "    \"a\": 127,\n" "    \"b\": 255,\n" "    \"c\": 32767,\n" "    \"d\": 65535,\n" "    \"e\": 2147483647,\n" "    \"f\": 4294967295\n" "}";
38 Объявляет — const std::size_t expectedSize = std::strlen(expected);
40 Вызывает ASSERT_EQ(stream.size(), expectedSize)
41 Вызывает ASSERT_ELEMENTS_EQ(stream.data.data(), expected, expectedSize)
```

<a id="sym-94133"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONOutputArchive.cpp, строка 44 · function

```
TEST(JSONOutputArchiveTest,OutputVectorOfPrimitives)
```

AST · строки 44–57

```
45 Объявляет — std::vector<int> source{-10, 0, 1, 10, 10000};
47 Объявляет — tersetests::FakeStream stream;
48 Объявляет — terse::JSONOutputArchive<tersetests::FakeStream> archive{&stream, 4u};
49 Операция — archive << source
50 Вызывает archive.sync()
52 Объявляет — const char* expected = "[-10, 0, 1, 10, 10000]";
53 Объявляет — const std::size_t expectedSize = std::strlen(expected);
55 Вызывает ASSERT_EQ(stream.size(), expectedSize)
56 Вызывает ASSERT_ELEMENTS_EQ(stream.data.data(), expected, expectedSize)
```

<a id="sym-94134"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONOutputArchive.cpp, строка 59 · function

```
TEST(JSONOutputArchiveTest,OutputBlob)
```

AST · строки 59–74

```
60 Объявляет — terse::Blob<char, pma::PolyAllocator<char>> source;
61 Вызывает source.setSize(5ul)
62 Вызывает std::memcpy(source.data(), "\x1\x2\x3\x4\xFF", source.size())
64 Объявляет — tersetests::FakeStream stream;
65 Объявляет — terse::JSONOutputArchive<tersetests::FakeStream> archive{&stream, 4u};
66 Операция — archive << source
67 Вызывает archive.sync()
69 Объявляет — const char expected[] = "\"AQIDBP8=\"";
70 Объявляет — const std::size_t expectedSize = std::strlen(expected);
72 Вызывает ASSERT_EQ(stream.size(), expectedSize)
73 Вызывает ASSERT_ELEMENTS_EQ(stream.data.data(), expected, expectedSize)
```

<a id="sym-94135"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONOutputArchive.cpp, строка 76 · function

```
TEST(JSONOutputArchiveTest,OutputCharArray)
```

AST · строки 76–89

```
77 Объявляет — std::array<char, 3> source{'A', 'B', 'C'};
79 Объявляет — tersetests::FakeStream stream;
80 Объявляет — terse::JSONOutputArchive<tersetests::FakeStream> archive{&stream, 4u};
81 Операция — archive << source
82 Вызывает archive.sync()
84 Объявляет — const char expected[] = "[\"A\", \"B\", \"C\"]";
85 Объявляет — const std::size_t expectedSize = std::strlen(expected);
87 Вызывает ASSERT_EQ(stream.size(), expectedSize)
88 Вызывает ASSERT_ELEMENTS_EQ(stream.data.data(), expected, expectedSize)
```

<a id="sym-94136"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONOutputArchive.cpp, строка 91 · function

```
TEST(JSONOutputArchiveTest,OutputVectorOfStructs)
```

AST · строки 91–128

```
92 Объявляет — JSONStruct strukt = {127, 255, 32767, 65535, 2147483647, 4294967295};
93 Объявляет — std::vector<JSONStruct> source{strukt, strukt, strukt};
95 Объявляет — tersetests::FakeStream stream;
96 Объявляет — terse::JSONOutputArchive<tersetests::FakeStream> archive{&stream, 4u};
97 Операция — archive << source
98 Вызывает archive.sync()
100 Объявляет — const char* expected = "[" "{\n" "    \"a\": 127,\n" "    \"b\": 255,\n" "    \"c\": 32767,\n" "    \"d\": 65535,\n" "    \"e\": 2147483647,\n" "    \"f\": 4294967295\n" "}, {\n" "    \"a\": 127,\n" "    \"b\": 255,\n" "    \"c\": 32767,\n" "    \"d\": 65535,\n" "    \"e\": 2147483647,\n" "    \"f\": 4294967295\n" "}, {\n" "    \"a\": 127,\n" "    \"b\": 255,\n" "    \"c\": 32767,\n" "    \"d\": 65535,\n" "    \"e\": 2147483647,\n" "    \"f\": 4294967295\n" "}" "]";
124 Объявляет — const std::size_t expectedSize = std::strlen(expected);
126 Вызывает ASSERT_EQ(stream.size(), expectedSize)
127 Вызывает ASSERT_ELEMENTS_EQ(stream.data.data(), expected, expectedSize)
```

<a id="sym-94137"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONOutputArchive.cpp, строка 130 · function

```
TEST(JSONOutputArchiveTest,OutputNestedStructs)
```

AST · строки 130–165

```
131 Объявляет — JSONStruct strukt = {127, 255, 32767, 65535, 2147483647, 4294967295};
132 Объявляет — NestedJSONStruct source{strukt, strukt, {10, 20, 30}, {{-20, -1, 0, 1, 20}}};
134 Объявляет — tersetests::FakeStream stream;
135 Объявляет — terse::JSONOutputArchive<tersetests::FakeStream> archive{&stream, 4u};
136 Операция — archive << source
137 Вызывает archive.sync()
139 Объявляет — const char* expected = "{\n" "    \"first\": {\n" "        \"a\": 127,\n" "        \"b\": 255,\n" "        \"c\": 32767,\n" "        \"d\": 65535,\n" "        \"e\": 2147483647,\n" "        \"f\": 4294967295\n" "    },\n" "    \"another\": {\n" "        \"a\": 127,\n" "        \"b\": 255,\n" "        \"c\": 32767,\n" "        \"d\": 65535,\n" "        \"e\": 2147483647,\n" "        \"f\": 4294967295\n" "    },\n" "    \"array\": [10, 20, 30],\n" "    \"array_in_struct\": {\n" "        \"nested array in struct\": [-20, -1, 0, 1, 20]\n" "    }\n" "}";
162 Объявляет — const std::size_t expectedSize = std::strlen(expected);
163 Вызывает ASSERT_EQ(stream.size(), expectedSize)
164 Вызывает ASSERT_ELEMENTS_EQ(stream.data.data(), expected, expectedSize)
```

<a id="sym-94138"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONOutputArchive.cpp, строка 167 · function

```
TEST(JSONOutputArchiveTest,OutputEmptyVector)
```

AST · строки 167–180

```
168 Объявляет — std::vector<int> source;
170 Объявляет — tersetests::FakeStream stream;
171 Объявляет — terse::JSONOutputArchive<tersetests::FakeStream> archive{&stream, 4u};
172 Операция — archive << source
173 Вызывает archive.sync()
175 Объявляет — const char* expected = "[]";
176 Объявляет — const std::size_t expectedSize = std::strlen(expected);
178 Вызывает ASSERT_EQ(stream.size(), expectedSize)
179 Вызывает ASSERT_ELEMENTS_EQ(stream.data.data(), expected, expectedSize)
```

<a id="sym-94139"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/archives/json/TestJSONOutputArchive.cpp, строка 182 · function

```
TEST(JSONOutputArchiveTest,TransparentStruct)
```

AST · строки 182–198

```
183 Объявляет — OuterTransparent source{{10u, 20u}};
185 Объявляет — tersetests::FakeStream stream;
186 Объявляет — terse::JSONOutputArchive<tersetests::FakeStream> archive{&stream, 4u};
187 Операция — archive << source
188 Вызывает archive.sync()
190 Объявляет — const char* expected = "{\n" "    \"a\": 10,\n" "    \"b\": 20\n" "}";
194 Объявляет — const std::size_t expectedSize = std::strlen(expected);
196 Вызывает ASSERT_EQ(stream.size(), expectedSize)
197 Вызывает ASSERT_ELEMENTS_EQ(stream.data.data(), expected, expectedSize)
```

<a id="sym-94140"></a>

## ArchiveOffsetMoveTest::ArchiveOffsetMoveTest

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveOffset.cpp, строка 13 · function

```
ArchiveOffsetMoveTest::ArchiveOffsetMoveTest()
```

AST · строки 13–17

```
13 Инициализирует — : offset1{}, offset2{}, proxy1{offset1}
16 Пустое тело функции.
```

<a id="sym-94141"></a>

## ArchiveOffsetMoveTest::~ArchiveOffsetMoveTest

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveOffset.cpp, строка 19 · prototype

```
ArchiveOffsetMoveTest::~ArchiveOffsetMoveTest()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-94142"></a>

## ArchiveOffsetMoveTest::ArchiveOffsetMoveTest

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveOffset.cpp, строка 21 · prototype

```
ArchiveOffsetMoveTest::ArchiveOffsetMoveTest(const ArchiveOffsetMoveTest &)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-94143"></a>

## ArchiveOffsetMoveTest::operator =

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveOffset.cpp, строка 22 · prototype

```
ArchiveOffsetMoveTest & ArchiveOffsetMoveTest::operator =(const ArchiveOffsetMoveTest &)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-94144"></a>

## ArchiveOffsetMoveTest::ArchiveOffsetMoveTest

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveOffset.cpp, строка 24 · function

```
ArchiveOffsetMoveTest::ArchiveOffsetMoveTest(ArchiveOffsetMoveTest && rhs)
```

AST · строки 24–31

```
24 Инициализирует — : offset1{}, offset2{}, proxy1{offset1}
28 Вызывает std::swap(offset1, rhs.offset1)
29 Вызывает std::swap(offset2, rhs.offset2)
30 Вызывает std::swap(proxy1, rhs.proxy1)
```

<a id="sym-94145"></a>

## ArchiveOffsetMoveTest::operator =

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveOffset.cpp, строка 33 · function

```
ArchiveOffsetMoveTest & ArchiveOffsetMoveTest::operator =(ArchiveOffsetMoveTest && rhs)
```

Границы Ctags · строки 33–38

```
34 Вызывает std::swap(offset1, rhs.offset1)
35 Вызывает std::swap(offset2, rhs.offset2)
36 Вызывает std::swap(proxy1, rhs.proxy1)
37 Возвращает *this
```

<a id="sym-94146"></a>

## ArchiveOffsetMoveTest::fakeSerialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveOffset.cpp, строка 40 · function

```
void ArchiveOffsetMoveTest::fakeSerialize()
```

Передаёт управление terse::proxy с аргументами offset2. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает terse::proxy(offset2)
```

<a id="sym-94147"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveOffset.cpp, строка 46 · function

```
TEST(ArchiveOffsetTest,SwapInstances)
```

AST · строки 46–59

```
47 Объявляет — ArchiveOffsetMoveTest instance1{};
48 Объявляет — ArchiveOffsetMoveTest instance2{};
50 Вызывает std::swap(instance1, instance2)
52 Вызывает ASSERT_EQ(instance1.offset1.proxy, &instance1.proxy1)
53 Вызывает ASSERT_EQ(instance1.offset2.proxy, nullptr)
54 Вызывает ASSERT_EQ(instance1.proxy1.target, &instance1.offset1)
56 Вызывает ASSERT_EQ(instance2.offset1.proxy, &instance2.proxy1)
57 Вызывает ASSERT_EQ(instance2.offset2.proxy, nullptr)
58 Вызывает ASSERT_EQ(instance2.proxy1.target, &instance2.offset1)
```

<a id="sym-94148"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveOffset.cpp, строка 61 · function

```
TEST(ArchiveOffsetTest,MoveInstances)
```

AST · строки 61–77

```
62 Объявляет — std::vector<ArchiveOffsetMoveTest> instances(2ul);
64 Вызывает instances.push_back({})
65 Вызывает instances.push_back({})
66 Вызывает instances.push_back({})
67 Вызывает instances.push_back({})
68 Вызывает instances.push_back({})
70 Вызывает ASSERT_EQ(instances[1].offset1.proxy, &instances[1].proxy1)
71 Вызывает ASSERT_EQ(instances[1].offset2.proxy, nullptr)
72 Вызывает ASSERT_EQ(instances[1].proxy1.target, &instances[1].offset1)
74 Вызывает ASSERT_EQ(instances[2].offset1.proxy, &instances[2].proxy1)
75 Вызывает ASSERT_EQ(instances[2].offset2.proxy, nullptr)
76 Вызывает ASSERT_EQ(instances[2].proxy1.target, &instances[2].offset1)
```

<a id="sym-94149"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveOffset.cpp, строка 79 · function

```
TEST(ArchiveOffsetTest,MoveAfterTemporaryProxy)
```

AST · строки 79–85

```
80 Объявляет — ArchiveOffsetMoveTest instance1{};
82 Вызывает instance1.fakeSerialize()
84 Объявляет — ArchiveOffsetMoveTest instance2 = std::move(instance1);
```

<a id="sym-94150"></a>

## ArchiveSizeMoveTest::ArchiveSizeMoveTest

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveSize.cpp, строка 14 · function

```
ArchiveSizeMoveTest::ArchiveSizeMoveTest()
```

AST · строки 14–18

```
14 Инициализирует — : size1{}, size2{}, proxy1{size1, anchor1}
17 Пустое тело функции.
```

<a id="sym-94151"></a>

## ArchiveSizeMoveTest::~ArchiveSizeMoveTest

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveSize.cpp, строка 20 · prototype

```
ArchiveSizeMoveTest::~ArchiveSizeMoveTest()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-94152"></a>

## ArchiveSizeMoveTest::ArchiveSizeMoveTest

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveSize.cpp, строка 22 · prototype

```
ArchiveSizeMoveTest::ArchiveSizeMoveTest(const ArchiveSizeMoveTest &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-94153"></a>

## ArchiveSizeMoveTest::operator =

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveSize.cpp, строка 23 · prototype

```
ArchiveSizeMoveTest & ArchiveSizeMoveTest::operator =(const ArchiveSizeMoveTest &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-94154"></a>

## ArchiveSizeMoveTest::ArchiveSizeMoveTest

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveSize.cpp, строка 25 · function

```
ArchiveSizeMoveTest::ArchiveSizeMoveTest(ArchiveSizeMoveTest && rhs)
```

AST · строки 25–33

```
25 Инициализирует — : size1{}, size2{}, proxy1{size1, anchor1}
29 Вызывает std::swap(size1, rhs.size1)
30 Вызывает std::swap(size2, rhs.size2)
31 Вызывает std::swap(anchor1, rhs.anchor1)
32 Вызывает std::swap(proxy1, rhs.proxy1)
```

<a id="sym-94155"></a>

## ArchiveSizeMoveTest::operator =

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveSize.cpp, строка 35 · function

```
ArchiveSizeMoveTest & ArchiveSizeMoveTest::operator =(ArchiveSizeMoveTest && rhs)
```

Границы Ctags · строки 35–41

```
36 Вызывает std::swap(size1, rhs.size1)
37 Вызывает std::swap(size2, rhs.size2)
38 Вызывает std::swap(anchor1, rhs.anchor1)
39 Вызывает std::swap(proxy1, rhs.proxy1)
40 Возвращает *this
```

<a id="sym-94156"></a>

## ArchiveSizeMoveTest::fakeSerialize

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveSize.cpp, строка 43 · function

```
void ArchiveSizeMoveTest::fakeSerialize()
```

AST · строки 43–47

```
45 Объявляет — terse::Anchor<std::uint32_t> anchor2{};
46 Вызывает terse::proxy(size2, anchor2)
```

<a id="sym-94157"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveSize.cpp, строка 50 · function

```
TEST(ArchiveSizeTest,SwapInstances)
```

AST · строки 50–65

```
51 Объявляет — ArchiveSizeMoveTest instance1{};
52 Объявляет — ArchiveSizeMoveTest instance2{};
54 Вызывает std::swap(instance1, instance2)
56 Вызывает ASSERT_EQ(instance1.size1.proxy, &instance1.proxy1)
57 Вызывает ASSERT_EQ(instance1.size2.proxy, nullptr)
58 Вызывает ASSERT_EQ(instance1.proxy1.target, &instance1.size1)
59 Вызывает ASSERT_EQ(instance1.proxy1.base, &instance1.anchor1)
61 Вызывает ASSERT_EQ(instance2.size1.proxy, &instance2.proxy1)
62 Вызывает ASSERT_EQ(instance2.size2.proxy, nullptr)
63 Вызывает ASSERT_EQ(instance2.proxy1.target, &instance2.size1)
64 Вызывает ASSERT_EQ(instance2.proxy1.base, &instance2.anchor1)
```

<a id="sym-94158"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveSize.cpp, строка 67 · function

```
TEST(ArchiveSizeTest,MoveInstances)
```

AST · строки 67–85

```
68 Объявляет — std::vector<ArchiveSizeMoveTest> instances(2ul);
70 Вызывает instances.push_back({})
71 Вызывает instances.push_back({})
72 Вызывает instances.push_back({})
73 Вызывает instances.push_back({})
74 Вызывает instances.push_back({})
76 Вызывает ASSERT_EQ(instances[1].size1.proxy, &instances[1].proxy1)
77 Вызывает ASSERT_EQ(instances[1].size2.proxy, nullptr)
78 Вызывает ASSERT_EQ(instances[1].proxy1.target, &instances[1].size1)
79 Вызывает ASSERT_EQ(instances[1].proxy1.base, &instances[1].anchor1)
81 Вызывает ASSERT_EQ(instances[2].size1.proxy, &instances[2].proxy1)
82 Вызывает ASSERT_EQ(instances[2].size2.proxy, nullptr)
83 Вызывает ASSERT_EQ(instances[2].proxy1.target, &instances[2].size1)
84 Вызывает ASSERT_EQ(instances[2].proxy1.base, &instances[2].anchor1)
```

<a id="sym-94159"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestArchiveSize.cpp, строка 87 · function

```
TEST(ArchiveSizeTest,MoveAfterTemporaryProxy)
```

AST · строки 87–93

```
88 Объявляет — ArchiveSizeMoveTest instance1{};
90 Вызывает instance1.fakeSerialize()
92 Объявляет — ArchiveSizeMoveTest instance2 = std::move(instance1);
```

<a id="sym-94160"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestCharInputStreamBuf.cpp, строка 20 · function

```
TEST(CharInputStreamBufTest,InputString)
```

AST · строки 20–44

```
21 Объявляет — tersetests::FakeStream stream;
22 Объявляет — const char data[] = "a space delimited\n string";
23 Вызывает stream.write(reinterpret_cast<const char*>(&data), std::strlen(data))
24 Вызывает stream.seek(0ul)
26 Объявляет — terse::CharInputStreamBuf<tersetests::FakeStream> streamBuf{&stream};
27 Объявляет — std::istream inStream{&streamBuf};
31 Объявляет — std::string result;
33 Операция — inStream >> result
34 Вызывает ASSERT_EQ(result, "a")
36 Операция — inStream >> result
37 Вызывает ASSERT_EQ(result, "space")
39 Операция — inStream >> result
40 Вызывает ASSERT_EQ(result, "delimited")
42 Операция — inStream >> result
43 Вызывает ASSERT_EQ(result, "string")
```

<a id="sym-94161"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestCharInputStreamBuf.cpp, строка 46 · function

```
TEST(CharInputStreamBufTest,InputMixedDataTypes)
```

AST · строки 46–70

```
47 Объявляет — tersetests::FakeStream stream;
48 Объявляет — const char data[] = "42 word 3.14 \n last.";
49 Вызывает stream.write(reinterpret_cast<const char*>(&data), std::strlen(data))
50 Вызывает stream.seek(0ul)
52 Объявляет — terse::CharInputStreamBuf<tersetests::FakeStream> streamBuf{&stream};
53 Объявляет — std::istream inStream{&streamBuf};
55 Объявляет — std::string strResult;
56 Объявляет — int intResult = {};
57 Объявляет — float floatResult = {};
59 Операция — inStream >> intResult
60 Вызывает ASSERT_EQ(intResult, 42)
62 Операция — inStream >> strResult
63 Вызывает ASSERT_EQ(strResult, "word")
65 Операция — inStream >> floatResult
66 Вызывает ASSERT_EQ(floatResult, 3.14f)
68 Операция — inStream >> strResult
69 Вызывает ASSERT_EQ(strResult, "last.")
```

<a id="sym-94162"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestCharOutputStreamBuf.cpp, строка 20 · function

```
TEST(CharOutputStreamBufTest,OutputSingleString)
```

AST · строки 20–32

```
21 Объявляет — tersetests::FakeStream stream;
22 Объявляет — terse::CharOutputStreamBuf<tersetests::FakeStream> streamBuf{&stream};
23 Объявляет — std::ostream outStream{&streamBuf};
25 Объявляет — const char* expected = "a single string";
26 Объявляет — const std::size_t expectedSize = std::strlen(expected);
27 Операция — outStream << expected
28 Операция — outStream << std::flush
30 Вызывает ASSERT_EQ(stream.size(), expectedSize)
31 Вызывает ASSERT_ELEMENTS_EQ(stream.data.data(), expected, expectedSize)
```

<a id="sym-94163"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestCharOutputStreamBuf.cpp, строка 34 · function

```
TEST(CharOutputStreamBufTest,OutputMultipleStrings)
```

AST · строки 34–46

```
35 Объявляет — tersetests::FakeStream stream;
36 Объявляет — terse::CharOutputStreamBuf<tersetests::FakeStream> streamBuf{&stream};
37 Объявляет — std::ostream outStream{&streamBuf};
39 Объявляет — const char* expected = "a single string";
40 Объявляет — const std::size_t expectedSize = std::strlen(expected);
41 Операция — outStream << "a" << " " << "single" << " string"
42 Операция — outStream << std::flush
44 Вызывает ASSERT_EQ(stream.size(), expectedSize)
45 Вызывает ASSERT_ELEMENTS_EQ(stream.data.data(), expected, expectedSize)
```

<a id="sym-94164"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestCharOutputStreamBuf.cpp, строка 48 · function

```
TEST(CharOutputStreamBufTest,OutputMixedDataTypes)
```

AST · строки 48–62

```
49 Объявляет — tersetests::FakeStream stream;
50 Объявляет — terse::CharOutputStreamBuf<tersetests::FakeStream> streamBuf{&stream};
52 Объявляет — std::ostream outStream{&streamBuf};
54 Объявляет — const char* expected = "42 is less than 100 \n but greater than life. 3.14";
55 Объявляет — const std::size_t expectedSize = std::strlen(expected);
56 Операция — outStream << 42 << " " << "is" << " " << "less" << " " << "than" << " " << 100U << " \n" << " but " << "greater" << " than life. " << 3.14f
58 Операция — outStream << std::flush
60 Вызывает ASSERT_EQ(stream.size(), expectedSize)
61 Вызывает ASSERT_ELEMENTS_EQ(stream.data.data(), expected, expectedSize)
```

<a id="sym-94165"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 11 · function

```
TEST(DynArrayTest,CreateEmpty)
```

AST · строки 11–16

```
12 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr;
13 Вызывает ASSERT_TRUE(arr.empty())
14 Вызывает ASSERT_EQ(arr.size(), 0ul)
15 Вызывает ASSERT_EQ(arr.data(), nullptr)
```

<a id="sym-94166"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 18 · function

```
TEST(DynArrayTest,CreateUninitialized)
```

AST · строки 18–23

```
19 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{10ul};
20 Вызывает ASSERT_FALSE(arr.empty())
21 Вызывает ASSERT_EQ(arr.size(), 10ul)
22 Вызывает ASSERT_NE(arr.data(), nullptr)
```

<a id="sym-94167"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 25 · function

```
TEST(DynArrayTest,CreateInitialized)
```

AST · строки 25–34

```
26 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{10ul, 2};
27 Вызывает ASSERT_FALSE(arr.empty())
28 Вызывает ASSERT_EQ(arr.size(), 10ul)
29 Вызывает ASSERT_NE(arr.data(), nullptr)
31 Цикл — for (std::size_t i{}; i < arr.size(); ++i)
32   Вызывает ASSERT_EQ(arr[i], 2)
```

<a id="sym-94168"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 36 · function

```
TEST(DynArrayTest,CreateFromRange)
```

AST · строки 36–47

```
37 Объявляет — int values[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
38 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values, values + 10ul};
39 Вызывает ASSERT_FALSE(arr.empty())
40 Вызывает ASSERT_EQ(arr.size(), 10ul)
41 Вызывает ASSERT_NE(arr.data(), nullptr)
42 Вызывает ASSERT_NE(arr.data(), values)
44 Цикл — for (std::size_t i{}; i < arr.size(); ++i)
45   Вызывает ASSERT_EQ(arr[i], values[i])
```

<a id="sym-94169"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 49 · function

```
TEST(DynArrayTest,CreateFromEmptyRange)
```

AST · строки 49–53

```
50 Объявляет — pma::Vector<int> values;
51 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values.begin(), values.end()};
52 Вызывает ASSERT_TRUE(arr.empty())
```

<a id="sym-94170"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 55 · function

```
TEST(DynArrayTest,CreateFromPointerSize)
```

AST · строки 55–66

```
56 Объявляет — int values[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
57 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values, 10ul};
58 Вызывает ASSERT_FALSE(arr.empty())
59 Вызывает ASSERT_EQ(arr.size(), 10ul)
60 Вызывает ASSERT_NE(arr.data(), nullptr)
61 Вызывает ASSERT_NE(arr.data(), values)
63 Цикл — for (std::size_t i{}; i < arr.size(); ++i)
64   Вызывает ASSERT_EQ(arr[i], values[i])
```

<a id="sym-94171"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 68 · function

```
TEST(DynArrayTest,CopyConstruct)
```

AST · строки 68–81

```
69 Объявляет — int values[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
70 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values, 10ul};
71 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arrCopy = arr;
73 Вызывает ASSERT_EQ(arr.size(), 10ul)
74 Вызывает ASSERT_EQ(arr.size(), arrCopy.size())
75 Цикл — for (std::size_t i{}; i < arr.size(); ++i)
76   Вызывает ASSERT_EQ(arr[i], values[i])
77   Вызывает ASSERT_EQ(arr[i], arrCopy[i])
80 Вызывает ASSERT_NE(arr.data(), arrCopy.data())
```

<a id="sym-94172"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 83 · function

```
TEST(DynArrayTest,CopyAssign)
```

AST · строки 83–97

```
84 Объявляет — int values[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
85 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values, 10ul};
86 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arrCopy;
87 Записывает в arrCopy значение arr
89 Вызывает ASSERT_EQ(arr.size(), 10ul)
90 Вызывает ASSERT_EQ(arr.size(), arrCopy.size())
91 Цикл — for (std::size_t i{}; i < arr.size(); ++i)
92   Вызывает ASSERT_EQ(arr[i], values[i])
93   Вызывает ASSERT_EQ(arr[i], arrCopy[i])
96 Вызывает ASSERT_NE(arr.data(), arrCopy.data())
```

<a id="sym-94173"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 99 · function

```
TEST(DynArrayTest,MoveConstruct)
```

AST · строки 99–119

```
100 Объявляет — int values[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
101 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values, 10ul};
102 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arrCopy = std::move(arr);
107 Ветка препроцессора — #ifndef __clang_analyzer__
108   Вызывает ASSERT_TRUE(arr.empty())
109   Вызывает ASSERT_EQ(arr.size(), 0ul)
110   Вызывает ASSERT_EQ(arr.data(), nullptr)
113 Вызывает ASSERT_EQ(arrCopy.size(), 10ul)
114 Цикл — for (std::size_t i{}; i < arrCopy.size(); ++i)
115   Вызывает ASSERT_EQ(arrCopy[i], values[i])
118 Вызывает ASSERT_NE(arrCopy.data(), values)
```

<a id="sym-94174"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 121 · function

```
TEST(DynArrayTest,MoveAssign)
```

AST · строки 121–142

```
122 Объявляет — int values[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
123 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values, 10ul};
124 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arrCopy;
125 Записывает в arrCopy значение std::move(arr)
130 Ветка препроцессора — #ifndef __clang_analyzer__
131   Вызывает ASSERT_TRUE(arr.empty())
132   Вызывает ASSERT_EQ(arr.size(), 0ul)
133   Вызывает ASSERT_EQ(arr.data(), nullptr)
136 Вызывает ASSERT_EQ(arrCopy.size(), 10ul)
137 Цикл — for (std::size_t i{}; i < arrCopy.size(); ++i)
138   Вызывает ASSERT_EQ(arrCopy[i], values[i])
141 Вызывает ASSERT_NE(arrCopy.data(), values)
```

<a id="sym-94175"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 144 · function

```
TEST(DynArrayTest,SubscriptOperator)
```

AST · строки 144–152

```
145 Объявляет — int values[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
146 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values, 10ul};
148 Объявляет — auto raw = arr.data();
149 Цикл — for (std::size_t i{}; i < 10ul; ++i)
150   Вызывает ASSERT_EQ(arr[i], raw[i])
```

<a id="sym-94176"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 154 · function

```
TEST(DynArrayTest,ResizeToSmaller)
```

AST · строки 154–169

```
155 Объявляет — int values[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
156 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values, 10ul};
158 Вызывает ASSERT_EQ(arr.size(), 10ul)
160 Объявляет — auto preResize = arr.data();
161 Вызывает arr.resize(5ul)
163 Вызывает ASSERT_EQ(preResize, arr.data())
164 Вызывает ASSERT_EQ(arr.size(), 5ul)
166 Цикл — for (std::size_t i{}; i < 5ul; ++i)
167   Вызывает ASSERT_EQ(arr[i], values[i])
```

<a id="sym-94177"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 171 · function

```
TEST(DynArrayTest,ResizeToLarger)
```

AST · строки 171–190

```
172 Объявляет — int values[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
173 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values, 10ul};
175 Вызывает ASSERT_EQ(arr.size(), 10ul)
177 Объявляет — auto preResize = arr.data();
178 Вызывает arr.resize(15ul, 42)
180 Вызывает ASSERT_NE(preResize, arr.data())
181 Вызывает ASSERT_EQ(arr.size(), 15ul)
183 Цикл — for (std::size_t i{}; i < 10ul; ++i)
184   Вызывает ASSERT_EQ(arr[i], values[i])
187 Цикл — for (std::size_t i = 10ul; i < 15ul; ++i)
188   Вызывает ASSERT_EQ(arr[i], 42)
```

<a id="sym-94178"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 192 · function

```
TEST(DynArrayTest,ResizeUninitializedToSmaller)
```

AST · строки 192–207

```
193 Объявляет — int values[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
194 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values, 10ul};
196 Вызывает ASSERT_EQ(arr.size(), 10ul)
198 Объявляет — auto preResize = arr.data();
199 Вызывает arr.resize_uninitialized(5ul)
201 Вызывает ASSERT_EQ(preResize, arr.data())
202 Вызывает ASSERT_EQ(arr.size(), 5ul)
204 Цикл — for (std::size_t i{}; i < 5ul; ++i)
205   Вызывает ASSERT_EQ(arr[i], values[i])
```

<a id="sym-94179"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/types/TestDynArray.cpp, строка 209 · function

```
TEST(DynArrayTest,ResizeUninitializedToLarger)
```

AST · строки 209–225

```
210 Объявляет — int values[10] = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10};
211 Объявляет — terse::DynArray<int, pma::PolyAllocator<int>> arr{values, 10ul};
213 Вызывает ASSERT_EQ(arr.size(), 10ul)
215 Объявляет — auto preResize = arr.data();
216 Вызывает arr.resize_uninitialized(15ul)
218 Вызывает ASSERT_NE(preResize, arr.data())
219 Вызывает ASSERT_EQ(arr.size(), 15ul)
221 Цикл — for (std::size_t i{}; i < 10ul; ++i)
222   Вызывает ASSERT_EQ(arr[i], values[i])
```

<a id="sym-94180"></a>

## TEST_P

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/utils/TestBase64.cpp, строка 13 · function

```
TEST_P(Base64Test,EncodeDecodeSize)
```

AST · строки 13–32

```
14 Объявляет — auto roundUp = [](std::size_t number, std::size_t multiple) { return ((number + multiple - 1) / multiple) * multiple; };
16 Объявляет — const auto dataSize = GetParam();
18 Объявляет — const auto encodedSize = terse::base64encode(dataSize);
30 Объявляет — const auto decodedSize = terse::base64decode(encodedSize);
31 Вызывает ASSERT_EQ(roundUp(dataSize, 3ul), decodedSize)
```

<a id="sym-94181"></a>

## TEST_P::__anon5eeeeaff0202

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/tersetests/utils/TestBase64.cpp, строка 14 · function

```
TEST_P::__anon5eeeeaff0202(std::size_t number, std::size_t multiple)
```

Лямбда AST · строки 14–14

```
14 Захват лямбды — []
14 Возвращает ((number + multiple - 1) / multiple) * multiple
```

<a id="sym-94182"></a>

## near

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/Defs.h, строка 77 · function

```
bool near(const TVec & lhs,const TVec & rhs,float threshold)
```

AST · строки 77–88

```
78 Объявляет — float ls[TVec::size()];
79 Объявляет — float rs[TVec::size()];
80 Вызывает lhs.unalignedStore(ls)
81 Вызывает rhs.unalignedStore(rs)
82 Цикл — for (std::size_t i = {}; i < lhs.size(); ++i)
83   Если (std::abs(ls[i] - rs[i]) > threshold)
84     Возвращает false
87 Возвращает true
```

<a id="sym-94183"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestPlatform.cpp, строка 7 · function

```
TEST(CPUFeatureDetection,Platform)
```

AST · строки 7–24

```
8 Объявляет — trimd::CPUFeatures features = trimd::getCPUFeatures();
9 Если (features.NEON)
11   Вызывает ASSERT_FALSE(features.SSE)
12   Вызывает ASSERT_FALSE(features.SSE2)
13   Вызывает ASSERT_FALSE(features.SSE3)
14   Вызывает ASSERT_FALSE(features.SSSE3)
15   Вызывает ASSERT_FALSE(features.SSE41)
16   Вызывает ASSERT_FALSE(features.SSE42)
17   Вызывает ASSERT_FALSE(features.AVX)
18   Вызывает ASSERT_FALSE(features.F16C)
19 Иначе
22   Вызывает ASSERT_FALSE(features.FP16)
```

<a id="sym-94184"></a>

## equal

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 19 · function

```
bool equal(const trimd::sse::F128 & lhs,const trimd::sse::F128 & rhs)
```

AST · строки 19–21

```
20 Возвращает (std::memcmp(&lhs.data, &rhs.data, sizeof(lhs.data)) == 0)
```

<a id="sym-94185"></a>

## equal

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 26 · function

```
bool equal(const trimd::neon::F128 & lhs,const trimd::neon::F128 & rhs)
```

AST · строки 26–28

```
27 Возвращает (std::memcmp(&lhs.data, &rhs.data, sizeof(lhs.data)) == 0)
```

<a id="sym-94186"></a>

## frombits

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 33 · function

```
TF128 frombits(uint32_t bits0,uint32_t bits1,uint32_t bits2,uint32_t bits3)
```

AST · строки 33–38

```
34 Возвращает TF128{trimd::bitcast<float>(bits0), trimd::bitcast<float>(bits1), trimd::bitcast<float>(bits2), trimd::bitcast<float>(bits3)}
```

<a id="sym-94187"></a>

## equal

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 40 · function

```
bool equal(const trimd::scalar::F128 & lhs,const trimd::scalar::F128 & rhs)
```

AST · строки 40–42

```
41 Возвращает (std::memcmp(lhs.data.data(), rhs.data.data(), sizeof(float) * trimd::scalar::F128::size()) == 0)
```

<a id="sym-94188"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 52 · function

```
TYPED_TEST(T128Test,CheckSize)
```

AST · строки 52–54

```
53 Вызывает ASSERT_EQ(TestFixture::T128::size(), 4ul)
```

<a id="sym-94189"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 56 · function

```
TYPED_TEST(T128Test,Equality)
```

AST · строки 56–76

```
57 Операция — using F128 = typename TestFixture::T128;
58 Объявляет — F128 v1{1.0f, 2.0f, 3.0f, 4.0f};
59 Объявляет — F128 v2{1.0f, 2.0f, 3.0f, 4.0f};
60 Объявляет — F128 v3{1.5f, 2.0f, 3.0f, 4.0f};
61 Объявляет — F128 v4{1.0f, 2.5f, 3.0f, 4.0f};
62 Объявляет — F128 v5{1.0f, 2.0f, 3.5f, 4.0f};
63 Объявляет — F128 v6{1.0f, 2.0f, 3.0f, 4.5f};
65 Объявляет — F128 m12 = frombits<F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
66 Объявляет — F128 m13 = frombits<F128>(0x00000000u, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
67 Объявляет — F128 m14 = frombits<F128>(0xFFFFFFFFu, 0x00000000u, 0xFFFFFFFFu, 0xFFFFFFFFu);
68 Объявляет — F128 m15 = frombits<F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0x00000000u, 0xFFFFFFFFu);
69 Объявляет — F128 m16 = frombits<F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0x00000000u);
71 Вызывает ASSERT_TRUE(equal(v1 == v2, m12))
72 Вызывает ASSERT_TRUE(equal(v1 == v3, m13))
73 Вызывает ASSERT_TRUE(equal(v1 == v4, m14))
74 Вызывает ASSERT_TRUE(equal(v1 == v5, m15))
75 Вызывает ASSERT_TRUE(equal(v1 == v6, m16))
```

<a id="sym-94190"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 78 · function

```
TYPED_TEST(T128Test,Inequality)
```

AST · строки 78–98

```
79 Операция — using F128 = typename TestFixture::T128;
80 Объявляет — F128 v1{1.0f, 2.0f, 3.0f, 4.0f};
81 Объявляет — F128 v2{1.0f, 2.0f, 3.0f, 4.0f};
82 Объявляет — F128 v3{1.5f, 2.0f, 3.0f, 4.0f};
83 Объявляет — F128 v4{1.0f, 2.5f, 3.0f, 4.0f};
84 Объявляет — F128 v5{1.0f, 2.0f, 3.5f, 4.0f};
85 Объявляет — F128 v6{1.0f, 2.0f, 3.0f, 4.5f};
87 Объявляет — F128 m12 = frombits<F128>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
88 Объявляет — F128 m13 = frombits<F128>(0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u);
89 Объявляет — F128 m14 = frombits<F128>(0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u);
90 Объявляет — F128 m15 = frombits<F128>(0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u);
91 Объявляет — F128 m16 = frombits<F128>(0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu);
93 Вызывает ASSERT_TRUE(equal(v1 != v2, m12))
94 Вызывает ASSERT_TRUE(equal(v1 != v3, m13))
95 Вызывает ASSERT_TRUE(equal(v1 != v4, m14))
96 Вызывает ASSERT_TRUE(equal(v1 != v5, m15))
97 Вызывает ASSERT_TRUE(equal(v1 != v6, m16))
```

<a id="sym-94191"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 100 · function

```
TYPED_TEST(T128Test,LessThan)
```

AST · строки 100–114

```
101 Операция — using F128 = typename TestFixture::T128;
102 Объявляет — F128 v1{1.0f, 2.0f, 3.0f, 4.0f};
103 Объявляет — F128 v2{1.0f, 2.0f, 3.0f, 4.0f};
104 Объявляет — F128 v3{2.0f, 3.0f, 4.0f, 5.0f};
105 Объявляет — F128 v4{0.5f, 1.5f, 2.5f, 3.5f};
107 Объявляет — F128 m12 = frombits<F128>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
108 Объявляет — F128 m13 = frombits<F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
109 Объявляет — F128 m14 = frombits<F128>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
111 Вызывает ASSERT_TRUE(equal(v1 < v2, m12))
112 Вызывает ASSERT_TRUE(equal(v1 < v3, m13))
113 Вызывает ASSERT_TRUE(equal(v1 < v4, m14))
```

<a id="sym-94192"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 116 · function

```
TYPED_TEST(T128Test,LessThanOrEqual)
```

AST · строки 116–130

```
117 Операция — using F128 = typename TestFixture::T128;
118 Объявляет — F128 v1{1.0f, 2.0f, 3.0f, 4.0f};
119 Объявляет — F128 v2{1.0f, 2.0f, 3.0f, 4.0f};
120 Объявляет — F128 v3{2.0f, 3.0f, 4.0f, 5.0f};
121 Объявляет — F128 v4{0.5f, 1.5f, 2.5f, 3.5f};
123 Объявляет — F128 m12 = frombits<F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
124 Объявляет — F128 m13 = frombits<F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
125 Объявляет — F128 m14 = frombits<F128>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
127 Вызывает ASSERT_TRUE(equal(v1 <= v2, m12))
128 Вызывает ASSERT_TRUE(equal(v1 <= v3, m13))
129 Вызывает ASSERT_TRUE(equal(v1 <= v4, m14))
```

<a id="sym-94193"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 132 · function

```
TYPED_TEST(T128Test,GreaterThan)
```

AST · строки 132–146

```
133 Операция — using F128 = typename TestFixture::T128;
134 Объявляет — F128 v1{1.0f, 2.0f, 3.0f, 4.0f};
135 Объявляет — F128 v2{1.0f, 2.0f, 3.0f, 4.0f};
136 Объявляет — F128 v3{2.0f, 3.0f, 4.0f, 5.0f};
137 Объявляет — F128 v4{0.5f, 1.5f, 2.5f, 3.5f};
139 Объявляет — F128 m12 = frombits<F128>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
140 Объявляет — F128 m13 = frombits<F128>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
141 Объявляет — F128 m14 = frombits<F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
143 Вызывает ASSERT_TRUE(equal(v1 > v2, m12))
144 Вызывает ASSERT_TRUE(equal(v1 > v3, m13))
145 Вызывает ASSERT_TRUE(equal(v1 > v4, m14))
```

<a id="sym-94194"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 148 · function

```
TYPED_TEST(T128Test,GreaterThanOrEqual)
```

AST · строки 148–162

```
149 Операция — using F128 = typename TestFixture::T128;
150 Объявляет — F128 v1{1.0f, 2.0f, 3.0f, 4.0f};
151 Объявляет — F128 v2{1.0f, 2.0f, 3.0f, 4.0f};
152 Объявляет — F128 v3{2.0f, 3.0f, 4.0f, 5.0f};
153 Объявляет — F128 v4{0.5f, 1.5f, 2.5f, 3.5f};
155 Объявляет — F128 m12 = frombits<F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
156 Объявляет — F128 m13 = frombits<F128>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
157 Объявляет — F128 m14 = frombits<F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
159 Вызывает ASSERT_TRUE(equal(v1 >= v2, m12))
160 Вызывает ASSERT_TRUE(equal(v1 >= v3, m13))
161 Вызывает ASSERT_TRUE(equal(v1 >= v4, m14))
```

<a id="sym-94195"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 164 · function

```
TYPED_TEST(T128Test,BitwiseAND)
```

AST · строки 164–182

```
165 Операция — using F128 = typename TestFixture::T128;
166 Объявляет — F128 v{1.0f, 2.0f, 3.0f, 4.0f};
168 Объявляет — F128 m1 = frombits<F128>(0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u);
169 Объявляет — F128 m2 = frombits<F128>(0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u);
170 Объявляет — F128 m3 = frombits<F128>(0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u);
171 Объявляет — F128 m4 = frombits<F128>(0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu);
173 Объявляет — F128 vm1{1.0f, 0.0f, 0.0f, 0.0f};
174 Объявляет — F128 vm2{0.0f, 2.0f, 0.0f, 0.0f};
175 Объявляет — F128 vm3{0.0f, 0.0f, 3.0f, 0.0f};
176 Объявляет — F128 vm4{0.0f, 0.0f, 0.0f, 4.0f};
178 Вызывает ASSERT_TRUE(equal(v & m1, vm1))
179 Вызывает ASSERT_TRUE(equal(v & m2, vm2))
180 Вызывает ASSERT_TRUE(equal(v & m3, vm3))
181 Вызывает ASSERT_TRUE(equal(v & m4, vm4))
```

<a id="sym-94196"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 184 · function

```
TYPED_TEST(T128Test,BitwiseOR)
```

AST · строки 184–192

```
185 Операция — using F128 = typename TestFixture::T128;
186 Объявляет — F128 v1{0.0f, 2.0f, 0.0f, 4.0f};
187 Объявляет — F128 v2{1.0f, 0.0f, 3.0f, 0.0f};
189 Объявляет — F128 v12{1.0f, 2.0f, 3.0f, 4.0f};
191 Вызывает ASSERT_TRUE(equal(v1 | v2, v12))
```

<a id="sym-94197"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 194 · function

```
TYPED_TEST(T128Test,BitwiseXOR)
```

AST · строки 194–202

```
195 Операция — using F128 = typename TestFixture::T128;
196 Объявляет — F128 v1{0.0f, 2.0f, 0.0f, 4.0f};
197 Объявляет — F128 v2{0.0f, 0.0f, 3.0f, 4.0f};
199 Объявляет — F128 v12{0.0f, 2.0f, 3.0f, 0.0f};
201 Вызывает ASSERT_TRUE(equal(v1 ^ v2, v12))
```

<a id="sym-94198"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 204 · function

```
TYPED_TEST(T128Test,BitwiseNOT)
```

AST · строки 204–211

```
205 Операция — using F128 = typename TestFixture::T128;
206 Объявляет — F128 v1 = frombits<F128>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
207 Объявляет — F128 v2 = frombits<F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
209 Вызывает ASSERT_TRUE(equal(~v1, v2))
210 Вызывает ASSERT_TRUE(equal(~v2, v1))
```

<a id="sym-94199"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 213 · function

```
TYPED_TEST(T128Test,ConstructFromArgs)
```

AST · строки 213–217

```
214 Объявляет — typename TestFixture::T128 v{1.0f, 2.0f, 3.0f, 4.0f};
215 Объявляет — typename TestFixture::T128 expected{1.0f, 2.0f, 3.0f, 4.0f};
216 Вызывает ASSERT_TRUE(equal(v, expected))
```

<a id="sym-94200"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 219 · function

```
TYPED_TEST(T128Test,ConstructFromSingleValue)
```

AST · строки 219–223

```
220 Объявляет — typename TestFixture::T128 v{42.0f};
221 Объявляет — typename TestFixture::T128 expected{42.0f, 42.0f, 42.0f, 42.0f};
222 Вызывает ASSERT_TRUE(equal(v, expected))
```

<a id="sym-94201"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 225 · function

```
TYPED_TEST(T128Test,FromAlignedSource)
```

AST · строки 225–233

```
226 Объявляет — alignas(TestFixture::T128::alignment()) const float expected[] = {1.0f, 2.0f, 3.0f, 4.0f};
227 Объявляет — auto v = TestFixture::T128::fromAlignedSource(expected);
229 Объявляет — alignas(TestFixture::T128::alignment()) float result[TestFixture::T128::size()];
230 Вызывает v.alignedStore(result)
232 Вызывает ASSERT_ELEMENTS_EQ(result, expected, TestFixture::T128::size())
```

<a id="sym-94202"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 235 · function

```
TYPED_TEST(T128Test,AlignedLoadStore)
```

AST · строки 235–244

```
236 Объявляет — alignas(TestFixture::T128::alignment()) const float expected[] = {1.0f, 2.0f, 3.0f, 4.0f};
237 Объявляет — typename TestFixture::T128 v;
238 Вызывает v.alignedLoad(expected)
240 Объявляет — alignas(TestFixture::T128::alignment()) float result[TestFixture::T128::size()];
241 Вызывает v.alignedStore(result)
243 Вызывает ASSERT_ELEMENTS_EQ(result, expected, TestFixture::T128::size())
```

<a id="sym-94203"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 246 · function

```
TYPED_TEST(T128Test,FromUnalignedSource)
```

AST · строки 246–254

```
247 Объявляет — const float expected[] = {1.0f, 2.0f, 3.0f, 4.0f};
248 Объявляет — auto v = TestFixture::T128::fromUnalignedSource(expected);
250 Объявляет — float result[TestFixture::T128::size()];
251 Вызывает v.unalignedStore(result)
253 Вызывает ASSERT_ELEMENTS_EQ(result, expected, TestFixture::T128::size())
```

<a id="sym-94204"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 256 · function

```
TYPED_TEST(T128Test,UnalignedLoadStore)
```

AST · строки 256–265

```
257 Объявляет — const float expected[] = {1.0f, 2.0f, 3.0f, 4.0f};
258 Объявляет — typename TestFixture::T128 v;
259 Вызывает v.unalignedLoad(expected)
261 Объявляет — float result[TestFixture::T128::size()];
262 Вызывает v.unalignedStore(result)
264 Вызывает ASSERT_ELEMENTS_EQ(result, expected, TestFixture::T128::size())
```

<a id="sym-94205"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 267 · function

```
TYPED_TEST(T128Test,LoadSingleValue)
```

AST · строки 267–272

```
268 Объявляет — const float source[] = {42.0f, 43.0f, 44.0f, 45.0f};
269 Объявляет — auto v = TestFixture::T128::loadSingleValue(source);
270 Объявляет — typename TestFixture::T128 expected{42.0f, 0.0f, 0.0f, 0.0f};
271 Вызывает ASSERT_TRUE(equal(v, expected))
```

<a id="sym-94206"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 274 · function

```
TYPED_TEST(T128Test,Sum)
```

AST · строки 274–277

```
275 Объявляет — typename TestFixture::T128 v{1.0f, 2.0f, 3.0f, 4.0f};
276 Вызывает ASSERT_EQ(v.sum(), 10.0f)
```

<a id="sym-94207"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 279 · function

```
TYPED_TEST(T128Test,CompoundAssignmentAdd)
```

AST · строки 279–285

```
280 Объявляет — typename TestFixture::T128 v1{1.0f, 2.0f, 3.0f, 4.0f};
281 Объявляет — typename TestFixture::T128 v2{3.0f, 4.0f, 5.0f, 6.0f};
282 Объявляет — typename TestFixture::T128 expected{4.0f, 6.0f, 8.0f, 10.0f};
283 Обновляет v1 операцией += с v2
284 Вызывает ASSERT_TRUE(equal(v1, expected))
```

<a id="sym-94208"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 287 · function

```
TYPED_TEST(T128Test,CompoundAssignmentSub)
```

AST · строки 287–293

```
288 Объявляет — typename TestFixture::T128 v1{1.0f, 2.0f, 3.0f, 4.0f};
289 Объявляет — typename TestFixture::T128 v2{3.0f, 4.0f, 5.0f, 6.0f};
290 Объявляет — typename TestFixture::T128 expected{-2.0f, -2.0f, -2.0f, -2.0f};
291 Обновляет v1 операцией -= с v2
292 Вызывает ASSERT_TRUE(equal(v1, expected))
```

<a id="sym-94209"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 295 · function

```
TYPED_TEST(T128Test,CompoundAssignmentMul)
```

AST · строки 295–301

```
296 Объявляет — typename TestFixture::T128 v1{1.0f, 2.0f, 3.0f, 4.0f};
297 Объявляет — typename TestFixture::T128 v2{3.0f, 4.0f, 5.0f, 6.0f};
298 Объявляет — typename TestFixture::T128 expected{3.0f, 8.0f, 15.0f, 24.0f};
299 Обновляет v1 операцией *= с v2
300 Вызывает ASSERT_TRUE(equal(v1, expected))
```

<a id="sym-94210"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 303 · function

```
TYPED_TEST(T128Test,CompoundAssignmentDiv)
```

AST · строки 303–313

```
304 Объявляет — typename TestFixture::T128 v1{4.0f, 3.0f, 9.0f, 12.0f};
305 Объявляет — typename TestFixture::T128 v2{1.0f, 2.0f, 3.0f, 3.0f};
306 Объявляет — float expected[TestFixture::T128::size()] = {4.0f, 1.5f, 3.0f, 4.0f};
307 Обновляет v1 операцией /= с v2
309 Объявляет — float result[TestFixture::T128::size()];
310 Вызывает v1.unalignedStore(result)
312 Вызывает ASSERT_ELEMENTS_NEAR(result, expected, TestFixture::T128::size(), 0.0001f)
```

<a id="sym-94211"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 315 · function

```
TYPED_TEST(T128Test,OperatorAdd)
```

AST · строки 315–321

```
316 Объявляет — typename TestFixture::T128 v1{1.0f, 2.0f, 3.0f, 4.0f};
317 Объявляет — typename TestFixture::T128 v2{3.0f, 4.0f, 5.0f, 6.0f};
318 Объявляет — typename TestFixture::T128 expected{4.0f, 6.0f, 8.0f, 10.0f};
319 Объявляет — auto v3 = v1 + v2;
320 Вызывает ASSERT_TRUE(equal(v3, expected))
```

<a id="sym-94212"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 323 · function

```
TYPED_TEST(T128Test,OperatorSub)
```

AST · строки 323–329

```
324 Объявляет — typename TestFixture::T128 v1{1.0f, 2.0f, 3.0f, 4.0f};
325 Объявляет — typename TestFixture::T128 v2{3.0f, 4.0f, 5.0f, 6.0f};
326 Объявляет — typename TestFixture::T128 expected{-2.0f, -2.0f, -2.0f, -2.0f};
327 Объявляет — auto v3 = v1 - v2;
328 Вызывает ASSERT_TRUE(equal(v3, expected))
```

<a id="sym-94213"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 331 · function

```
TYPED_TEST(T128Test,OperatorMul)
```

AST · строки 331–337

```
332 Объявляет — typename TestFixture::T128 v1{1.0f, 2.0f, 3.0f, 4.0f};
333 Объявляет — typename TestFixture::T128 v2{3.0f, 4.0f, 5.0f, 6.0f};
334 Объявляет — typename TestFixture::T128 expected{3.0f, 8.0f, 15.0f, 24.0f};
335 Объявляет — auto v3 = v1 * v2;
336 Вызывает ASSERT_TRUE(equal(v3, expected))
```

<a id="sym-94214"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 339 · function

```
TYPED_TEST(T128Test,OperatorDiv)
```

AST · строки 339–349

```
340 Объявляет — typename TestFixture::T128 v1{4.0f, 3.0f, 9.0f, 12.0f};
341 Объявляет — typename TestFixture::T128 v2{1.0f, 2.0f, 3.0f, 3.0f};
342 Объявляет — float expected[TestFixture::T128::size()] = {4.0f, 1.5f, 3.0f, 4.0f};
343 Объявляет — auto v3 = v1 / v2;
345 Объявляет — float result[TestFixture::T128::size()];
346 Вызывает v3.unalignedStore(result)
348 Вызывает ASSERT_ELEMENTS_NEAR(result, expected, TestFixture::T128::size(), 0.0001f)
```

<a id="sym-94215"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 351 · function

```
TEST(T128Test,TransposeSquareScalar)
```

AST · строки 351–368

```
352 Объявляет — trimd::scalar::F128 v1{1.0f, 2.0f, 3.0f, 4.0f};
353 Объявляет — trimd::scalar::F128 v2{1.0f, 2.0f, 3.0f, 4.0f};
354 Объявляет — trimd::scalar::F128 v3{1.0f, 2.0f, 3.0f, 4.0f};
355 Объявляет — trimd::scalar::F128 v4{1.0f, 2.0f, 3.0f, 4.0f};
357 Вызывает trimd::scalar::transpose(v1, v2, v3, v4)
359 Объявляет — trimd::scalar::F128 e1{1.0f, 1.0f, 1.0f, 1.0f};
360 Объявляет — trimd::scalar::F128 e2{2.0f, 2.0f, 2.0f, 2.0f};
361 Объявляет — trimd::scalar::F128 e3{3.0f, 3.0f, 3.0f, 3.0f};
362 Объявляет — trimd::scalar::F128 e4{4.0f, 4.0f, 4.0f, 4.0f};
364 Вызывает ASSERT_TRUE(equal(v1, e1))
365 Вызывает ASSERT_TRUE(equal(v2, e2))
366 Вызывает ASSERT_TRUE(equal(v3, e3))
367 Вызывает ASSERT_TRUE(equal(v4, e4))
```

<a id="sym-94216"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 370 · function

```
TEST(T128Test,AbsScalar)
```

AST · строки 370–375

```
371 Объявляет — trimd::scalar::F128 v{-1.0f, 2.0f, -3.0f, 0.0f};
372 Записывает в v значение trimd::scalar::abs(v)
373 Объявляет — trimd::scalar::F128 e{1.0f, 2.0f, 3.0f, 0.0f};
374 Вызывает ASSERT_TRUE(equal(v, e))
```

<a id="sym-94217"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 377 · function

```
TEST(T128Test,AndNotScalar)
```

AST · строки 377–387

```
378 Объявляет — trimd::scalar::F128 v{1.0f, 2.0f, 3.0f, 4.0f};
379 Объявляет — trimd::scalar::F128 mask1 = frombits<trimd::scalar::F128>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
380 Объявляет — trimd::scalar::F128 mask2 = frombits<trimd::scalar::F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
381 Объявляет — trimd::scalar::F128 result1 = trimd::scalar::andnot(mask1, v);
382 Объявляет — trimd::scalar::F128 result2 = trimd::scalar::andnot(mask2, v);
383 Объявляет — trimd::scalar::F128 e1{1.0f, 2.0f, 3.0f, 4.0f};
384 Объявляет — trimd::scalar::F128 e2{0.0f, 0.0f, 0.0f, 0.0f};
385 Вызывает ASSERT_TRUE(equal(result1, e1))
386 Вызывает ASSERT_TRUE(equal(result2, e2))
```

<a id="sym-94218"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 389 · function

```
TEST(T128Test,RsqrtScalar)
```

AST · строки 389–399

```
390 Объявляет — trimd::scalar::F128 v{1.0f, 2.0f, 3.0f, 9.0f};
391 Записывает в v значение trimd::scalar::rsqrt(v)
392 Объявляет — trimd::scalar::F128 e{1.0f, 0.70710678f, 0.57735026f, 0.33333333f};
393 Ветка препроцессора — #ifdef TRIMD_ENABLE_FAST_INVERSE_SQRT
394   Объявляет — static constexpr float threshold = 0.0004f;
395   Ветка препроцессора — #else
396     Объявляет — static constexpr float threshold = 0.0002f;
398 Вызывает ASSERT_TRUE(near(v, e, threshold))
```

<a id="sym-94219"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 402 · function

```
TEST(T128Test,TransposeSquareSSE)
```

AST · строки 402–419

```
403 Объявляет — trimd::sse::F128 v1{1.0f, 2.0f, 3.0f, 4.0f};
404 Объявляет — trimd::sse::F128 v2{1.0f, 2.0f, 3.0f, 4.0f};
405 Объявляет — trimd::sse::F128 v3{1.0f, 2.0f, 3.0f, 4.0f};
406 Объявляет — trimd::sse::F128 v4{1.0f, 2.0f, 3.0f, 4.0f};
408 Вызывает trimd::sse::transpose(v1, v2, v3, v4)
410 Объявляет — trimd::sse::F128 e1{1.0f, 1.0f, 1.0f, 1.0f};
411 Объявляет — trimd::sse::F128 e2{2.0f, 2.0f, 2.0f, 2.0f};
412 Объявляет — trimd::sse::F128 e3{3.0f, 3.0f, 3.0f, 3.0f};
413 Объявляет — trimd::sse::F128 e4{4.0f, 4.0f, 4.0f, 4.0f};
415 Вызывает ASSERT_TRUE(equal(v1, e1))
416 Вызывает ASSERT_TRUE(equal(v2, e2))
417 Вызывает ASSERT_TRUE(equal(v3, e3))
418 Вызывает ASSERT_TRUE(equal(v4, e4))
```

<a id="sym-94220"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 421 · function

```
TEST(T128Test,AbsSSE)
```

AST · строки 421–426

```
422 Объявляет — trimd::sse::F128 v{-1.0f, 2.0f, -3.0f, 0.0f};
423 Записывает в v значение trimd::sse::abs(v)
424 Объявляет — trimd::sse::F128 e{1.0f, 2.0f, 3.0f, 0.0f};
425 Вызывает ASSERT_TRUE(equal(v, e))
```

<a id="sym-94221"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 428 · function

```
TEST(T128Test,AndNotSSE)
```

AST · строки 428–438

```
429 Объявляет — trimd::sse::F128 v{1.0f, 2.0f, 3.0f, 4.0f};
430 Объявляет — trimd::sse::F128 mask1 = frombits<trimd::sse::F128>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
431 Объявляет — trimd::sse::F128 mask2 = frombits<trimd::sse::F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
432 Объявляет — trimd::sse::F128 result1 = trimd::sse::andnot(mask1, v);
433 Объявляет — trimd::sse::F128 result2 = trimd::sse::andnot(mask2, v);
434 Объявляет — trimd::sse::F128 e1{1.0f, 2.0f, 3.0f, 4.0f};
435 Объявляет — trimd::sse::F128 e2{0.0f, 0.0f, 0.0f, 0.0f};
436 Вызывает ASSERT_TRUE(equal(result1, e1))
437 Вызывает ASSERT_TRUE(equal(result2, e2))
```

<a id="sym-94222"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 440 · function

```
TEST(T128Test,RsqrtSSE)
```

AST · строки 440–450

```
441 Объявляет — trimd::sse::F128 v{1.0f, 2.0f, 3.0f, 9.0f};
442 Записывает в v значение trimd::sse::rsqrt(v)
443 Объявляет — trimd::sse::F128 e{1.0f, 0.70710678f, 0.57735026f, 0.33333333f};
444 Ветка препроцессора — #ifdef TRIMD_ENABLE_FAST_INVERSE_SQRT
445   Объявляет — static constexpr float threshold = 0.0004f;
446   Ветка препроцессора — #else
447     Объявляет — static constexpr float threshold = 0.0003f;
449 Вызывает ASSERT_TRUE(near(v, e, threshold))
```

<a id="sym-94223"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 453 · function

```
TEST(T128Test,LoadAlignedHalfFloatsSSE)
```

AST · строки 453–463

```
454 Объявляет — alignas(trimd::sse::F128::alignment()) const std::uint16_t halfFloats[] = {15360, 16384, 16896, 17408};
455 Объявляет — trimd::sse::F128 expected{1.0f, 2.0f, 3.0f, 4.0f};
457 Объявляет — auto v = trimd::sse::F128::fromAlignedSource(halfFloats);
458 Вызывает ASSERT_TRUE(equal(v, expected))
460 Объявляет — trimd::sse::F128 v2;
461 Вызывает v2.alignedLoad(halfFloats)
462 Вызывает ASSERT_TRUE(equal(v2, expected))
```

<a id="sym-94224"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 465 · function

```
TEST(T128Test,LoadUnalignedHalfFloatsSSE)
```

AST · строки 465–475

```
466 Объявляет — const std::uint16_t halfFloats[] = {15360, 16384, 16896, 17408};
467 Объявляет — trimd::sse::F128 expected{1.0f, 2.0f, 3.0f, 4.0f};
469 Объявляет — auto v = trimd::sse::F128::fromUnalignedSource(halfFloats);
470 Вызывает ASSERT_TRUE(equal(v, expected))
472 Объявляет — trimd::sse::F128 v2;
473 Вызывает v2.unalignedLoad(halfFloats)
474 Вызывает ASSERT_TRUE(equal(v2, expected))
```

<a id="sym-94225"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 477 · function

```
TEST(T128Test,StoreAlignedHalfFloatsSSE)
```

AST · строки 477–485

```
478 Объявляет — const std::uint16_t expected[] = {15360, 16384, 16896, 17408};
480 Объявляет — alignas(trimd::sse::F128::alignment()) std::uint16_t halfFloats[4ul] = {};
481 Объявляет — const trimd::sse::F128 v{1.0f, 2.0f, 3.0f, 4.0f};
482 Вызывает v.alignedStore(halfFloats)
484 Вызывает ASSERT_ELEMENTS_EQ(halfFloats, expected, 4ul)
```

<a id="sym-94226"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 487 · function

```
TEST(T128Test,StoreUnalignedHalfFloatsSSE)
```

AST · строки 487–495

```
488 Объявляет — const std::uint16_t expected[] = {15360, 16384, 16896, 17408};
490 Объявляет — std::uint16_t halfFloats[4ul] = {};
491 Объявляет — const trimd::sse::F128 v{1.0f, 2.0f, 3.0f, 4.0f};
492 Вызывает v.unalignedStore(halfFloats)
494 Вызывает ASSERT_ELEMENTS_EQ(halfFloats, expected, 4ul)
```

<a id="sym-94227"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 500 · function

```
TEST(T128Test,TransposeSquareNEON)
```

AST · строки 500–517

```
501 Объявляет — trimd::neon::F128 v1{1.0f, 2.0f, 3.0f, 4.0f};
502 Объявляет — trimd::neon::F128 v2{1.0f, 2.0f, 3.0f, 4.0f};
503 Объявляет — trimd::neon::F128 v3{1.0f, 2.0f, 3.0f, 4.0f};
504 Объявляет — trimd::neon::F128 v4{1.0f, 2.0f, 3.0f, 4.0f};
506 Вызывает trimd::neon::transpose(v1, v2, v3, v4)
508 Объявляет — trimd::neon::F128 e1{1.0f, 1.0f, 1.0f, 1.0f};
509 Объявляет — trimd::neon::F128 e2{2.0f, 2.0f, 2.0f, 2.0f};
510 Объявляет — trimd::neon::F128 e3{3.0f, 3.0f, 3.0f, 3.0f};
511 Объявляет — trimd::neon::F128 e4{4.0f, 4.0f, 4.0f, 4.0f};
513 Вызывает ASSERT_TRUE(equal(v1, e1))
514 Вызывает ASSERT_TRUE(equal(v2, e2))
515 Вызывает ASSERT_TRUE(equal(v3, e3))
516 Вызывает ASSERT_TRUE(equal(v4, e4))
```

<a id="sym-94228"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 519 · function

```
TEST(T128Test,AbsNEON)
```

AST · строки 519–524

```
520 Объявляет — trimd::neon::F128 v{-1.0f, 2.0f, -3.0f, 0.0f};
521 Записывает в v значение trimd::neon::abs(v)
522 Объявляет — trimd::neon::F128 e{1.0f, 2.0f, 3.0f, 0.0f};
523 Вызывает ASSERT_TRUE(equal(v, e))
```

<a id="sym-94229"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 526 · function

```
TEST(T128Test,AndNotNEON)
```

AST · строки 526–536

```
527 Объявляет — trimd::neon::F128 v{1.0f, 2.0f, 3.0f, 4.0f};
528 Объявляет — trimd::neon::F128 mask1 = frombits<trimd::neon::F128>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
529 Объявляет — trimd::neon::F128 mask2 = frombits<trimd::neon::F128>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
530 Объявляет — trimd::neon::F128 result1 = trimd::neon::andnot(mask1, v);
531 Объявляет — trimd::neon::F128 result2 = trimd::neon::andnot(mask2, v);
532 Объявляет — trimd::neon::F128 e1{1.0f, 2.0f, 3.0f, 4.0f};
533 Объявляет — trimd::neon::F128 e2{0.0f, 0.0f, 0.0f, 0.0f};
534 Вызывает ASSERT_TRUE(equal(result1, e1))
535 Вызывает ASSERT_TRUE(equal(result2, e2))
```

<a id="sym-94230"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 538 · function

```
TEST(T128Test,RsqrtNEON)
```

AST · строки 538–548

```
539 Объявляет — trimd::neon::F128 v{1.0f, 2.0f, 3.0f, 9.0f};
540 Записывает в v значение trimd::neon::rsqrt(v)
541 Объявляет — trimd::neon::F128 e{1.0f, 0.70710678f, 0.57735026f, 0.33333333f};
542 Ветка препроцессора — #ifdef TRIMD_ENABLE_FAST_INVERSE_SQRT
543   Объявляет — static constexpr float threshold = 0.0004f;
544   Ветка препроцессора — #else
545     Объявляет — static constexpr float threshold = 0.0002f;
547 Вызывает ASSERT_TRUE(near(v, e, threshold))
```

<a id="sym-94231"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 551 · function

```
TEST(T128Test,LoadAlignedHalfFloatsNEON)
```

AST · строки 551–561

```
552 Объявляет — alignas(trimd::neon::F128::alignment()) const std::uint16_t halfFloats[] = {15360, 16384, 16896, 17408};
553 Объявляет — trimd::neon::F128 expected{1.0f, 2.0f, 3.0f, 4.0f};
555 Объявляет — auto v = trimd::neon::F128::fromAlignedSource(halfFloats);
556 Вызывает ASSERT_TRUE(equal(v, expected))
558 Объявляет — trimd::neon::F128 v2;
559 Вызывает v2.alignedLoad(halfFloats)
560 Вызывает ASSERT_TRUE(equal(v2, expected))
```

<a id="sym-94232"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 563 · function

```
TEST(T128Test,LoadUnalignedHalfFloatsNEON)
```

AST · строки 563–573

```
564 Объявляет — const std::uint16_t halfFloats[] = {15360, 16384, 16896, 17408};
565 Объявляет — trimd::neon::F128 expected{1.0f, 2.0f, 3.0f, 4.0f};
567 Объявляет — auto v = trimd::neon::F128::fromUnalignedSource(halfFloats);
568 Вызывает ASSERT_TRUE(equal(v, expected))
570 Объявляет — trimd::neon::F128 v2;
571 Вызывает v2.unalignedLoad(halfFloats)
572 Вызывает ASSERT_TRUE(equal(v2, expected))
```

<a id="sym-94233"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 575 · function

```
TEST(T128Test,StoreAlignedHalfFloatsNEON)
```

AST · строки 575–583

```
576 Объявляет — const std::uint16_t expected[] = {15360, 16384, 16896, 17408};
578 Объявляет — alignas(trimd::neon::F128::alignment()) std::uint16_t halfFloats[4ul] = {};
579 Объявляет — const trimd::neon::F128 v{1.0f, 2.0f, 3.0f, 4.0f};
580 Вызывает v.alignedStore(halfFloats)
582 Вызывает ASSERT_ELEMENTS_EQ(halfFloats, expected, 4ul)
```

<a id="sym-94234"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT128.cpp, строка 585 · function

```
TEST(T128Test,StoreUnalignedHalfFloatsNEON)
```

AST · строки 585–593

```
586 Объявляет — const std::uint16_t expected[] = {15360, 16384, 16896, 17408};
588 Объявляет — std::uint16_t halfFloats[4ul] = {};
589 Объявляет — const trimd::neon::F128 v{1.0f, 2.0f, 3.0f, 4.0f};
590 Вызывает v.unalignedStore(halfFloats)
592 Вызывает ASSERT_ELEMENTS_EQ(halfFloats, expected, 4ul)
```

<a id="sym-94235"></a>

## frombits

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 21 · function

```
TF256 frombits(uint32_t bits0,uint32_t bits1,uint32_t bits2,uint32_t bits3,uint32_t bits4,uint32_t bits5,uint32_t bits6,uint32_t bits7)
```

AST · строки 21–39

```
29 Возвращает TF256{ trimd::bitcast<float>(bits0), trimd::bitcast<float>(bits1), trimd::bitcast<float>(bits2), trimd::bitcast<float>(bits3), trimd::bitcast<float>(bits4), trimd::bitcast<float>(bits5), trimd::bitcast<float>(bits6), trimd::bitcast<float>(bits7), }
```

<a id="sym-94236"></a>

## equal

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 42 · function

```
bool equal(const trimd::avx::F256 & lhs,const trimd::avx::F256 & rhs)
```

AST · строки 42–44

```
43 Возвращает (std::memcmp(&lhs.data, &rhs.data, sizeof(lhs.data)) == 0)
```

<a id="sym-94237"></a>

## equal

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 49 · function

```
bool equal(const trimd::fallback::T256<trimd::sse::F128> & lhs,const trimd::fallback::T256<trimd::sse::F128> & rhs)
```

AST · строки 49–53

```
50 Объявляет — const bool data1eq = (std::memcmp(&lhs.data1.data, &rhs.data1.data, sizeof(float) * decltype(lhs.data1)::size()) == 0);
51 Объявляет — const bool data2eq = (std::memcmp(&lhs.data2.data, &rhs.data2.data, sizeof(float) * decltype(lhs.data2)::size()) == 0);
52 Возвращает data1eq && data2eq
```

<a id="sym-94238"></a>

## equal

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 57 · function

```
bool equal(const trimd::fallback::T256<trimd::scalar::F128> & lhs,const trimd::fallback::T256<trimd::scalar::F128> & rhs)
```

AST · строки 57–63

```
58 Объявляет — const bool data1eq = (std::memcmp(lhs.data1.data.data(), rhs.data1.data.data(), sizeof(float) * decltype(lhs.data1)::size()) == 0);
60 Объявляет — const bool data2eq = (std::memcmp(lhs.data2.data.data(), rhs.data2.data.data(), sizeof(float) * decltype(lhs.data2)::size()) == 0);
62 Возвращает data1eq && data2eq
```

<a id="sym-94239"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 73 · function

```
TYPED_TEST(T256Test,CheckSize)
```

AST · строки 73–75

```
74 Вызывает ASSERT_EQ(TestFixture::T256::size(), 8ul)
```

<a id="sym-94240"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 77 · function

```
TYPED_TEST(T256Test,Equality)
```

AST · строки 77–119

```
78 Операция — using F256 = typename TestFixture::T256;
80 Объявляет — F256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
81 Объявляет — F256 v2{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
82 Объявляет — F256 v3{1.5f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
83 Объявляет — F256 v4{1.0f, 2.5f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
84 Объявляет — F256 v5{1.0f, 2.0f, 3.5f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
85 Объявляет — F256 v6{1.0f, 2.0f, 3.0f, 4.5f, 5.0f, 6.0f, 7.0f, 8.0f};
86 Объявляет — F256 v7{1.0f, 2.0f, 3.0f, 4.0f, 5.5f, 6.0f, 7.0f, 8.0f};
87 Объявляет — F256 v8{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.5f, 7.0f, 8.0f};
88 Объявляет — F256 v9{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.5f, 8.0f};
89 Объявляет — F256 v10{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.5f};
91 Объявляет — F256 m12 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
93 Объявляет — F256 m13 = frombits<F256>(0x00000000u, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
95 Объявляет — F256 m14 = frombits<F256>(0xFFFFFFFFu, 0x00000000u, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
97 Объявляет — F256 m15 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0x00000000u, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
99 Объявляет — F256 m16 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0x00000000u, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
101 Объявляет — F256 m17 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0x00000000u, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
103 Объявляет — F256 m18 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0x00000000u, 0xFFFFFFFFu, 0xFFFFFFFFu);
105 Объявляет — F256 m19 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0x00000000u, 0xFFFFFFFFu);
107 Объявляет — F256 m110 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0x00000000u);
110 Вызывает ASSERT_TRUE(equal(v1 == v2, m12))
111 Вызывает ASSERT_TRUE(equal(v1 == v3, m13))
112 Вызывает ASSERT_TRUE(equal(v1 == v4, m14))
113 Вызывает ASSERT_TRUE(equal(v1 == v5, m15))
114 Вызывает ASSERT_TRUE(equal(v1 == v6, m16))
115 Вызывает ASSERT_TRUE(equal(v1 == v7, m17))
116 Вызывает ASSERT_TRUE(equal(v1 == v8, m18))
117 Вызывает ASSERT_TRUE(equal(v1 == v9, m19))
118 Вызывает ASSERT_TRUE(equal(v1 == v10, m110))
```

<a id="sym-94241"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 121 · function

```
TYPED_TEST(T256Test,Inequality)
```

AST · строки 121–163

```
122 Операция — using F256 = typename TestFixture::T256;
124 Объявляет — F256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
125 Объявляет — F256 v2{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
126 Объявляет — F256 v3{1.5f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
127 Объявляет — F256 v4{1.0f, 2.5f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
128 Объявляет — F256 v5{1.0f, 2.0f, 3.5f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
129 Объявляет — F256 v6{1.0f, 2.0f, 3.0f, 4.5f, 5.0f, 6.0f, 7.0f, 8.0f};
130 Объявляет — F256 v7{1.0f, 2.0f, 3.0f, 4.0f, 5.5f, 6.0f, 7.0f, 8.0f};
131 Объявляет — F256 v8{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.5f, 7.0f, 8.0f};
132 Объявляет — F256 v9{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.5f, 8.0f};
133 Объявляет — F256 v10{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.5f};
135 Объявляет — F256 m12 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
137 Объявляет — F256 m13 = frombits<F256>(0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
139 Объявляет — F256 m14 = frombits<F256>(0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
141 Объявляет — F256 m15 = frombits<F256>(0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
143 Объявляет — F256 m16 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
145 Объявляет — F256 m17 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u);
147 Объявляет — F256 m18 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u);
149 Объявляет — F256 m19 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u);
151 Объявляет — F256 m110 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu);
154 Вызывает ASSERT_TRUE(equal(v1 != v2, m12))
155 Вызывает ASSERT_TRUE(equal(v1 != v3, m13))
156 Вызывает ASSERT_TRUE(equal(v1 != v4, m14))
157 Вызывает ASSERT_TRUE(equal(v1 != v5, m15))
158 Вызывает ASSERT_TRUE(equal(v1 != v6, m16))
159 Вызывает ASSERT_TRUE(equal(v1 != v7, m17))
160 Вызывает ASSERT_TRUE(equal(v1 != v8, m18))
161 Вызывает ASSERT_TRUE(equal(v1 != v9, m19))
162 Вызывает ASSERT_TRUE(equal(v1 != v10, m110))
```

<a id="sym-94242"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 165 · function

```
TYPED_TEST(T256Test,LessThan)
```

AST · строки 165–183

```
166 Операция — using F256 = typename TestFixture::T256;
168 Объявляет — F256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
169 Объявляет — F256 v2{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
170 Объявляет — F256 v3{2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f};
171 Объявляет — F256 v4{0.5f, 1.5f, 2.5f, 3.5f, 4.5f, 5.5f, 6.5f, 7.5f};
173 Объявляет — F256 m12 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
175 Объявляет — F256 m13 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
177 Объявляет — F256 m14 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
180 Вызывает ASSERT_TRUE(equal(v1 < v2, m12))
181 Вызывает ASSERT_TRUE(equal(v1 < v3, m13))
182 Вызывает ASSERT_TRUE(equal(v1 < v4, m14))
```

<a id="sym-94243"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 185 · function

```
TYPED_TEST(T256Test,LessThanOrEqual)
```

AST · строки 185–203

```
186 Операция — using F256 = typename TestFixture::T256;
188 Объявляет — F256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
189 Объявляет — F256 v2{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
190 Объявляет — F256 v3{2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f};
191 Объявляет — F256 v4{0.5f, 1.5f, 2.5f, 3.5f, 4.5f, 5.5f, 6.5f, 7.5f};
193 Объявляет — F256 m12 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
195 Объявляет — F256 m13 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
197 Объявляет — F256 m14 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
200 Вызывает ASSERT_TRUE(equal(v1 <= v2, m12))
201 Вызывает ASSERT_TRUE(equal(v1 <= v3, m13))
202 Вызывает ASSERT_TRUE(equal(v1 <= v4, m14))
```

<a id="sym-94244"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 205 · function

```
TYPED_TEST(T256Test,GreaterThan)
```

AST · строки 205–223

```
206 Операция — using F256 = typename TestFixture::T256;
208 Объявляет — F256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
209 Объявляет — F256 v2{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
210 Объявляет — F256 v3{2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f};
211 Объявляет — F256 v4{0.5f, 1.5f, 2.5f, 3.5f, 4.5f, 5.5f, 6.5f, 7.5f};
213 Объявляет — F256 m12 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
215 Объявляет — F256 m13 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
217 Объявляет — F256 m14 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
220 Вызывает ASSERT_TRUE(equal(v1 > v2, m12))
221 Вызывает ASSERT_TRUE(equal(v1 > v3, m13))
222 Вызывает ASSERT_TRUE(equal(v1 > v4, m14))
```

<a id="sym-94245"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 225 · function

```
TYPED_TEST(T256Test,GreaterThanOrEqual)
```

AST · строки 225–243

```
226 Операция — using F256 = typename TestFixture::T256;
228 Объявляет — F256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
229 Объявляет — F256 v2{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
230 Объявляет — F256 v3{2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f};
231 Объявляет — F256 v4{0.5f, 1.5f, 2.5f, 3.5f, 4.5f, 5.5f, 6.5f, 7.5f};
233 Объявляет — F256 m12 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
235 Объявляет — F256 m13 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
237 Объявляет — F256 m14 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
240 Вызывает ASSERT_TRUE(equal(v1 >= v2, m12))
241 Вызывает ASSERT_TRUE(equal(v1 >= v3, m13))
242 Вызывает ASSERT_TRUE(equal(v1 >= v4, m14))
```

<a id="sym-94246"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 245 · function

```
TYPED_TEST(T256Test,BitwiseAND)
```

AST · строки 245–287

```
246 Операция — using F256 = typename TestFixture::T256;
247 Объявляет — F256 v{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
249 Объявляет — F256 m1 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
251 Объявляет — F256 m2 = frombits<F256>(0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
253 Объявляет — F256 m3 = frombits<F256>(0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
255 Объявляет — F256 m4 = frombits<F256>(0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
257 Объявляет — F256 m5 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
259 Объявляет — F256 m6 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u, 0x00000000u);
261 Объявляет — F256 m7 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u, 0x00000000u);
263 Объявляет — F256 m8 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu, 0x00000000u);
265 Объявляет — F256 m9 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0xFFFFFFFFu);
268 Объявляет — F256 vm1{0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
269 Объявляет — F256 vm2{1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
270 Объявляет — F256 vm3{0.0f, 2.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
271 Объявляет — F256 vm4{0.0f, 0.0f, 3.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
272 Объявляет — F256 vm5{0.0f, 0.0f, 0.0f, 4.0f, 0.0f, 0.0f, 0.0f, 0.0f};
273 Объявляет — F256 vm6{0.0f, 0.0f, 0.0f, 0.0f, 5.0f, 0.0f, 0.0f, 0.0f};
274 Объявляет — F256 vm7{0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 6.0f, 0.0f, 0.0f};
275 Объявляет — F256 vm8{0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 7.0f, 0.0f};
276 Объявляет — F256 vm9{0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 8.0f};
278 Вызывает ASSERT_TRUE(equal(v & m1, vm1))
279 Вызывает ASSERT_TRUE(equal(v & m2, vm2))
280 Вызывает ASSERT_TRUE(equal(v & m3, vm3))
281 Вызывает ASSERT_TRUE(equal(v & m4, vm4))
282 Вызывает ASSERT_TRUE(equal(v & m5, vm5))
283 Вызывает ASSERT_TRUE(equal(v & m6, vm6))
284 Вызывает ASSERT_TRUE(equal(v & m7, vm7))
285 Вызывает ASSERT_TRUE(equal(v & m8, vm8))
286 Вызывает ASSERT_TRUE(equal(v & m9, vm9))
```

<a id="sym-94247"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 289 · function

```
TYPED_TEST(T256Test,BitwiseOR)
```

AST · строки 289–297

```
290 Операция — using F256 = typename TestFixture::T256;
291 Объявляет — F256 v1{0.0f, 2.0f, 0.0f, 4.0f, 0.0f, 6.0f, 0.0f, 8.0f};
292 Объявляет — F256 v2{1.0f, 0.0f, 3.0f, 0.0f, 5.0f, 0.0f, 7.0f, 0.0f};
294 Объявляет — F256 v12{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
296 Вызывает ASSERT_TRUE(equal(v1 | v2, v12))
```

<a id="sym-94248"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 299 · function

```
TYPED_TEST(T256Test,BitwiseXOR)
```

AST · строки 299–307

```
300 Операция — using F256 = typename TestFixture::T256;
301 Объявляет — F256 v1{0.0f, 2.0f, 0.0f, 4.0f, 0.0f, 6.0f, 0.0f, 8.0f};
302 Объявляет — F256 v2{0.0f, 0.0f, 3.0f, 0.0f, 5.0f, 0.0f, 7.0f, 8.0f};
304 Объявляет — F256 v12{0.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 0.0f};
306 Вызывает ASSERT_TRUE(equal(v1 ^ v2, v12))
```

<a id="sym-94249"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 309 · function

```
TYPED_TEST(T256Test,BitwiseNOT)
```

AST · строки 309–318

```
310 Операция — using F256 = typename TestFixture::T256;
311 Объявляет — F256 v1 = frombits<F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
313 Объявляет — F256 v2 = frombits<F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
316 Вызывает ASSERT_TRUE(equal(~v1, v2))
317 Вызывает ASSERT_TRUE(equal(~v2, v1))
```

<a id="sym-94250"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 320 · function

```
TYPED_TEST(T256Test,ConstructFromArgs)
```

AST · строки 320–324

```
321 Объявляет — typename TestFixture::T256 v{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
322 Объявляет — typename TestFixture::T256 expected{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
323 Вызывает ASSERT_TRUE(equal(v, expected))
```

<a id="sym-94251"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 326 · function

```
TYPED_TEST(T256Test,ConstructFromSingleValue)
```

AST · строки 326–330

```
327 Объявляет — typename TestFixture::T256 v{42.0f};
328 Объявляет — typename TestFixture::T256 expected{42.0f, 42.0f, 42.0f, 42.0f, 42.0f, 42.0f, 42.0f, 42.0f};
329 Вызывает ASSERT_TRUE(equal(v, expected))
```

<a id="sym-94252"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 332 · function

```
TYPED_TEST(T256Test,FromAlignedSource)
```

AST · строки 332–340

```
333 Объявляет — alignas(TestFixture::T256::alignment()) const float expected[] = {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
334 Объявляет — auto v = TestFixture::T256::fromAlignedSource(expected);
336 Объявляет — alignas(TestFixture::T256::alignment()) float result[TestFixture::T256::size()];
337 Вызывает v.alignedStore(result)
339 Вызывает ASSERT_ELEMENTS_EQ(result, expected, TestFixture::T256::size())
```

<a id="sym-94253"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 342 · function

```
TYPED_TEST(T256Test,AlignedLoadStore)
```

AST · строки 342–351

```
343 Объявляет — alignas(TestFixture::T256::alignment()) const float expected[] = {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
344 Объявляет — typename TestFixture::T256 v;
345 Вызывает v.alignedLoad(expected)
347 Объявляет — alignas(TestFixture::T256::alignment()) float result[TestFixture::T256::size()];
348 Вызывает v.alignedStore(result)
350 Вызывает ASSERT_ELEMENTS_EQ(result, expected, TestFixture::T256::size())
```

<a id="sym-94254"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 353 · function

```
TYPED_TEST(T256Test,FromUnalignedSource)
```

AST · строки 353–361

```
354 Объявляет — const float expected[] = {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
355 Объявляет — auto v = TestFixture::T256::fromUnalignedSource(expected);
357 Объявляет — float result[TestFixture::T256::size()];
358 Вызывает v.unalignedStore(result)
360 Вызывает ASSERT_ELEMENTS_EQ(result, expected, TestFixture::T256::size())
```

<a id="sym-94255"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 363 · function

```
TYPED_TEST(T256Test,UnalignedLoadStore)
```

AST · строки 363–372

```
364 Объявляет — const float expected[] = {1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
365 Объявляет — typename TestFixture::T256 v;
366 Вызывает v.unalignedLoad(expected)
368 Объявляет — float result[TestFixture::T256::size()];
369 Вызывает v.unalignedStore(result)
371 Вызывает ASSERT_ELEMENTS_EQ(result, expected, TestFixture::T256::size())
```

<a id="sym-94256"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 374 · function

```
TYPED_TEST(T256Test,LoadSingleValue)
```

AST · строки 374–379

```
375 Объявляет — const float source[] = {42.0f, 43.0f, 44.0f, 45.0f, 46.0f, 47.0f, 48.0f, 49.0f};
376 Объявляет — auto v = TestFixture::T256::loadSingleValue(source);
377 Объявляет — typename TestFixture::T256 expected{42.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
378 Вызывает ASSERT_TRUE(equal(v, expected))
```

<a id="sym-94257"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 381 · function

```
TYPED_TEST(T256Test,Sum)
```

AST · строки 381–384

```
382 Объявляет — typename TestFixture::T256 v{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
383 Вызывает ASSERT_EQ(v.sum(), 36.0f)
```

<a id="sym-94258"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 386 · function

```
TYPED_TEST(T256Test,CompoundAssignmentAdd)
```

AST · строки 386–392

```
387 Объявляет — typename TestFixture::T256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
388 Объявляет — typename TestFixture::T256 v2{3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f, 10.0f};
389 Объявляет — typename TestFixture::T256 expected{4.0f, 6.0f, 8.0f, 10.0f, 12.0f, 14.0f, 16.0f, 18.0f};
390 Обновляет v1 операцией += с v2
391 Вызывает ASSERT_TRUE(equal(v1, expected))
```

<a id="sym-94259"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 394 · function

```
TYPED_TEST(T256Test,CompoundAssignmentSub)
```

AST · строки 394–400

```
395 Объявляет — typename TestFixture::T256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
396 Объявляет — typename TestFixture::T256 v2{3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f, 10.0f};
397 Объявляет — typename TestFixture::T256 expected{-2.0f, -2.0f, -2.0f, -2.0f, -2.0f, -2.0f, -2.0f, -2.0f};
398 Обновляет v1 операцией -= с v2
399 Вызывает ASSERT_TRUE(equal(v1, expected))
```

<a id="sym-94260"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 402 · function

```
TYPED_TEST(T256Test,CompoundAssignmentMul)
```

AST · строки 402–408

```
403 Объявляет — typename TestFixture::T256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
404 Объявляет — typename TestFixture::T256 v2{3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f, 10.0f};
405 Объявляет — typename TestFixture::T256 expected{3.0f, 8.0f, 15.0f, 24.0f, 35.0f, 48.0f, 63.0f, 80.0f};
406 Обновляет v1 операцией *= с v2
407 Вызывает ASSERT_TRUE(equal(v1, expected))
```

<a id="sym-94261"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 410 · function

```
TYPED_TEST(T256Test,CompoundAssignmentDiv)
```

AST · строки 410–420

```
411 Объявляет — typename TestFixture::T256 v1{4.0f, 3.0f, 9.0f, 12.0f, 4.0f, 3.0f, 9.0f, 12.0f};
412 Объявляет — typename TestFixture::T256 v2{1.0f, 2.0f, 3.0f, 3.0f, 1.0f, 2.0f, 3.0f, 3.0f};
413 Объявляет — float expected[TestFixture::T256::size()] = {4.0f, 1.5f, 3.0f, 4.0f, 4.0f, 1.5f, 3.0f, 4.0f};
414 Обновляет v1 операцией /= с v2
416 Объявляет — float result[TestFixture::T256::size()];
417 Вызывает v1.unalignedStore(result)
419 Вызывает ASSERT_ELEMENTS_NEAR(result, expected, TestFixture::T256::size(), 0.0001f)
```

<a id="sym-94262"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 422 · function

```
TYPED_TEST(T256Test,OperatorAdd)
```

AST · строки 422–428

```
423 Объявляет — typename TestFixture::T256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
424 Объявляет — typename TestFixture::T256 v2{3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f, 10.0f};
425 Объявляет — typename TestFixture::T256 expected{4.0f, 6.0f, 8.0f, 10.0f, 12.0f, 14.0f, 16.0f, 18.0f};
426 Объявляет — auto v3 = v1 + v2;
427 Вызывает ASSERT_TRUE(equal(v3, expected))
```

<a id="sym-94263"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 430 · function

```
TYPED_TEST(T256Test,OperatorSub)
```

AST · строки 430–436

```
431 Объявляет — typename TestFixture::T256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
432 Объявляет — typename TestFixture::T256 v2{3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f, 10.0f};
433 Объявляет — typename TestFixture::T256 expected{-2.0f, -2.0f, -2.0f, -2.0f, -2.0f, -2.0f, -2.0f, -2.0f};
434 Объявляет — auto v3 = v1 - v2;
435 Вызывает ASSERT_TRUE(equal(v3, expected))
```

<a id="sym-94264"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 438 · function

```
TYPED_TEST(T256Test,OperatorMul)
```

AST · строки 438–444

```
439 Объявляет — typename TestFixture::T256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
440 Объявляет — typename TestFixture::T256 v2{3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f, 9.0f, 10.0f};
441 Объявляет — typename TestFixture::T256 expected{3.0f, 8.0f, 15.0f, 24.0f, 35.0f, 48.0f, 63.0f, 80.0f};
442 Объявляет — auto v3 = v1 * v2;
443 Вызывает ASSERT_TRUE(equal(v3, expected))
```

<a id="sym-94265"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 446 · function

```
TYPED_TEST(T256Test,OperatorDiv)
```

AST · строки 446–456

```
447 Объявляет — typename TestFixture::T256 v1{4.0f, 3.0f, 9.0f, 12.0f, 4.0f, 3.0f, 9.0f, 12.0f};
448 Объявляет — typename TestFixture::T256 v2{1.0f, 2.0f, 3.0f, 3.0f, 1.0f, 2.0f, 3.0f, 3.0f};
449 Объявляет — float expected[TestFixture::T256::size()] = {4.0f, 1.5f, 3.0f, 4.0f, 4.0f, 1.5f, 3.0f, 4.0f};
450 Объявляет — auto v3 = v1 / v2;
452 Объявляет — float result[TestFixture::T256::size()];
453 Вызывает v3.unalignedStore(result)
455 Вызывает ASSERT_ELEMENTS_NEAR(result, expected, TestFixture::T256::size(), 0.0001f)
```

<a id="sym-94266"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 458 · function

```
TEST(T256Test,TransposeSquareScalar)
```

AST · строки 458–487

```
459 Объявляет — trimd::scalar::F256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
460 Объявляет — trimd::scalar::F256 v2{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
461 Объявляет — trimd::scalar::F256 v3{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
462 Объявляет — trimd::scalar::F256 v4{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
463 Объявляет — trimd::scalar::F256 v5{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
464 Объявляет — trimd::scalar::F256 v6{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
465 Объявляет — trimd::scalar::F256 v7{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
466 Объявляет — trimd::scalar::F256 v8{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
468 Вызывает trimd::scalar::transpose(v1, v2, v3, v4, v5, v6, v7, v8)
470 Объявляет — trimd::scalar::F256 e1{1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f};
471 Объявляет — trimd::scalar::F256 e2{2.0f, 2.0f, 2.0f, 2.0f, 2.0f, 2.0f, 2.0f, 2.0f};
472 Объявляет — trimd::scalar::F256 e3{3.0f, 3.0f, 3.0f, 3.0f, 3.0f, 3.0f, 3.0f, 3.0f};
473 Объявляет — trimd::scalar::F256 e4{4.0f, 4.0f, 4.0f, 4.0f, 4.0f, 4.0f, 4.0f, 4.0f};
474 Объявляет — trimd::scalar::F256 e5{5.0f, 5.0f, 5.0f, 5.0f, 5.0f, 5.0f, 5.0f, 5.0f};
475 Объявляет — trimd::scalar::F256 e6{6.0f, 6.0f, 6.0f, 6.0f, 6.0f, 6.0f, 6.0f, 6.0f};
476 Объявляет — trimd::scalar::F256 e7{7.0f, 7.0f, 7.0f, 7.0f, 7.0f, 7.0f, 7.0f, 7.0f};
477 Объявляет — trimd::scalar::F256 e8{8.0f, 8.0f, 8.0f, 8.0f, 8.0f, 8.0f, 8.0f, 8.0f};
479 Вызывает ASSERT_TRUE(equal(v1, e1))
480 Вызывает ASSERT_TRUE(equal(v2, e2))
481 Вызывает ASSERT_TRUE(equal(v3, e3))
482 Вызывает ASSERT_TRUE(equal(v4, e4))
483 Вызывает ASSERT_TRUE(equal(v5, e5))
484 Вызывает ASSERT_TRUE(equal(v6, e6))
485 Вызывает ASSERT_TRUE(equal(v7, e7))
486 Вызывает ASSERT_TRUE(equal(v8, e8))
```

<a id="sym-94267"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 489 · function

```
TEST(T256Test,AbsScalar)
```

AST · строки 489–494

```
490 Объявляет — trimd::scalar::F256 v{-1.0f, 2.0f, -3.0f, 0.0f, -1.0f, 2.0f, -3.0f, 0.0f};
491 Записывает в v значение trimd::scalar::abs(v)
492 Объявляет — trimd::scalar::F256 e{1.0f, 2.0f, 3.0f, 0.0f, 1.0f, 2.0f, 3.0f, 0.0f};
493 Вызывает ASSERT_TRUE(equal(v, e))
```

<a id="sym-94268"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 496 · function

```
TEST(T256Test,AndNotScalar)
```

AST · строки 496–520

```
497 Объявляет — trimd::scalar::F256 v{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
498 Объявляет — trimd::scalar::F256 mask1 = frombits<trimd::scalar::F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
506 Объявляет — trimd::scalar::F256 mask2 = frombits<trimd::scalar::F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
514 Объявляет — trimd::scalar::F256 result1 = trimd::scalar::andnot(mask1, v);
515 Объявляет — trimd::scalar::F256 result2 = trimd::scalar::andnot(mask2, v);
516 Объявляет — trimd::scalar::F256 e1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
517 Объявляет — trimd::scalar::F256 e2{0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
518 Вызывает ASSERT_TRUE(equal(result1, e1))
519 Вызывает ASSERT_TRUE(equal(result2, e2))
```

<a id="sym-94269"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 522 · function

```
TEST(T256Test,RsqrtScalar)
```

AST · строки 522–532

```
523 Объявляет — trimd::scalar::F256 v{1.0f, 2.0f, 3.0f, 9.0f, 9.0f, 3.0f, 2.0f, 1.0};
524 Записывает в v значение trimd::scalar::rsqrt(v)
525 Объявляет — trimd::scalar::F256 e{1.0f, 0.70710678f, 0.57735026f, 0.33333333f, 0.33333333f, 0.57735026f, 0.70710678f, 1.0f};
526 Ветка препроцессора — #ifdef TRIMD_ENABLE_FAST_INVERSE_SQRT
527   Объявляет — static constexpr float threshold = 0.0004f;
528   Ветка препроцессора — #else
529     Объявляет — static constexpr float threshold = 0.0002f;
531 Вызывает ASSERT_TRUE(near(v, e, threshold))
```

<a id="sym-94270"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 535 · function

```
TEST(T256Test,TransposeSquareAVX)
```

AST · строки 535–564

```
536 Объявляет — trimd::avx::F256 v1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
537 Объявляет — trimd::avx::F256 v2{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
538 Объявляет — trimd::avx::F256 v3{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
539 Объявляет — trimd::avx::F256 v4{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
540 Объявляет — trimd::avx::F256 v5{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
541 Объявляет — trimd::avx::F256 v6{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
542 Объявляет — trimd::avx::F256 v7{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
543 Объявляет — trimd::avx::F256 v8{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
545 Вызывает trimd::avx::transpose(v1, v2, v3, v4, v5, v6, v7, v8)
547 Объявляет — trimd::avx::F256 e1{1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f};
548 Объявляет — trimd::avx::F256 e2{2.0f, 2.0f, 2.0f, 2.0f, 2.0f, 2.0f, 2.0f, 2.0f};
549 Объявляет — trimd::avx::F256 e3{3.0f, 3.0f, 3.0f, 3.0f, 3.0f, 3.0f, 3.0f, 3.0f};
550 Объявляет — trimd::avx::F256 e4{4.0f, 4.0f, 4.0f, 4.0f, 4.0f, 4.0f, 4.0f, 4.0f};
551 Объявляет — trimd::avx::F256 e5{5.0f, 5.0f, 5.0f, 5.0f, 5.0f, 5.0f, 5.0f, 5.0f};
552 Объявляет — trimd::avx::F256 e6{6.0f, 6.0f, 6.0f, 6.0f, 6.0f, 6.0f, 6.0f, 6.0f};
553 Объявляет — trimd::avx::F256 e7{7.0f, 7.0f, 7.0f, 7.0f, 7.0f, 7.0f, 7.0f, 7.0f};
554 Объявляет — trimd::avx::F256 e8{8.0f, 8.0f, 8.0f, 8.0f, 8.0f, 8.0f, 8.0f, 8.0f};
556 Вызывает ASSERT_TRUE(equal(v1, e1))
557 Вызывает ASSERT_TRUE(equal(v2, e2))
558 Вызывает ASSERT_TRUE(equal(v3, e3))
559 Вызывает ASSERT_TRUE(equal(v4, e4))
560 Вызывает ASSERT_TRUE(equal(v5, e5))
561 Вызывает ASSERT_TRUE(equal(v6, e6))
562 Вызывает ASSERT_TRUE(equal(v7, e7))
563 Вызывает ASSERT_TRUE(equal(v8, e8))
```

<a id="sym-94271"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 566 · function

```
TEST(T256Test,AbsAVX)
```

AST · строки 566–571

```
567 Объявляет — trimd::avx::F256 v{-1.0f, 2.0f, -3.0f, 0.0f, -1.0f, 2.0f, -3.0f, 0.0f};
568 Записывает в v значение trimd::avx::abs(v)
569 Объявляет — trimd::avx::F256 e{1.0f, 2.0f, 3.0f, 0.0f, 1.0f, 2.0f, 3.0f, 0.0f};
570 Вызывает ASSERT_TRUE(equal(v, e))
```

<a id="sym-94272"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 573 · function

```
TEST(T256Test,AndNotAVX)
```

AST · строки 573–597

```
574 Объявляет — trimd::avx::F256 v{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
575 Объявляет — trimd::avx::F256 mask1 = frombits<trimd::avx::F256>(0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u, 0x00000000u);
583 Объявляет — trimd::avx::F256 mask2 = frombits<trimd::avx::F256>(0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu, 0xFFFFFFFFu);
591 Объявляет — trimd::avx::F256 result1 = trimd::avx::andnot(mask1, v);
592 Объявляет — trimd::avx::F256 result2 = trimd::avx::andnot(mask2, v);
593 Объявляет — trimd::avx::F256 e1{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
594 Объявляет — trimd::avx::F256 e2{0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f};
595 Вызывает ASSERT_TRUE(equal(result1, e1))
596 Вызывает ASSERT_TRUE(equal(result2, e2))
```

<a id="sym-94273"></a>

## TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 599 · function

```
TEST(T256Test,RsqrtAVX)
```

AST · строки 599–609

```
600 Объявляет — trimd::avx::F256 v{1.0f, 2.0f, 3.0f, 9.0f, 9.0f, 3.0f, 2.0f, 1.0};
601 Записывает в v значение trimd::avx::rsqrt(v)
602 Объявляет — trimd::avx::F256 e{1.0f, 0.70710678f, 0.57735026f, 0.33333333f, 0.33333333f, 0.57735026f, 0.70710678f, 1.0f};
603 Ветка препроцессора — #ifdef TRIMD_ENABLE_FAST_INVERSE_SQRT
604   Объявляет — static constexpr float threshold = 0.0004f;
605   Ветка препроцессора — #else
606     Объявляет — static constexpr float threshold = 0.0003f;
608 Вызывает ASSERT_TRUE(near(v, e, threshold))
```

<a id="sym-94274"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 635 · function

```
TYPED_TEST(T256HFTest,LoadAlignedHalfFloats)
```

AST · строки 635–646

```
636 Операция — using F256 = typename TestFixture::T256;
637 Объявляет — alignas(F256::alignment()) const std::uint16_t halfFloats[] = {15360, 16384, 16896, 17408, 17664, 17920, 18176, 18432};
638 Объявляет — F256 expected{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
640 Объявляет — auto v = F256::fromAlignedSource(halfFloats);
641 Вызывает ASSERT_TRUE(equal(v, expected))
643 Объявляет — F256 v2;
644 Вызывает v2.alignedLoad(halfFloats)
645 Вызывает ASSERT_TRUE(equal(v2, expected))
```

<a id="sym-94275"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 648 · function

```
TYPED_TEST(T256HFTest,LoadUnalignedHalfFloats)
```

AST · строки 648–659

```
649 Операция — using F256 = typename TestFixture::T256;
650 Объявляет — const std::uint16_t halfFloats[] = {15360, 16384, 16896, 17408, 17664, 17920, 18176, 18432};
651 Объявляет — F256 expected{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
653 Объявляет — auto v = F256::fromUnalignedSource(halfFloats);
654 Вызывает ASSERT_TRUE(equal(v, expected))
656 Объявляет — F256 v2;
657 Вызывает v2.unalignedLoad(halfFloats)
658 Вызывает ASSERT_TRUE(equal(v2, expected))
```

<a id="sym-94276"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 661 · function

```
TYPED_TEST(T256HFTest,StoreAlignedHalfFloats)
```

AST · строки 661–670

```
662 Операция — using F256 = typename TestFixture::T256;
663 Объявляет — const std::uint16_t expected[] = {15360, 16384, 16896, 17408, 17664, 17920, 18176, 18432};
665 Объявляет — alignas(F256::alignment()) std::uint16_t halfFloats[8ul] = {};
666 Объявляет — const F256 v{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
667 Вызывает v.alignedStore(halfFloats)
669 Вызывает ASSERT_ELEMENTS_EQ(halfFloats, expected, 8ul)
```

<a id="sym-94277"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/trimdtests/TestT256.cpp, строка 672 · function

```
TYPED_TEST(T256HFTest,StoreUnalignedHalfFloats)
```

AST · строки 672–681

```
673 Операция — using F256 = typename TestFixture::T256;
674 Объявляет — const std::uint16_t expected[] = {15360, 16384, 16896, 17408, 17664, 17920, 18176, 18432};
676 Объявляет — std::uint16_t halfFloats[8ul] = {};
677 Объявляет — const F256 v{1.0f, 2.0f, 3.0f, 4.0f, 5.0f, 6.0f, 7.0f, 8.0f};
678 Вызывает v.unalignedStore(halfFloats)
680 Вызывает ASSERT_ELEMENTS_EQ(halfFloats, expected, 8ul)
```

<a id="sym-94278"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 5 · function

```
TYPED_TEST(StreamTest,OpenExistingFileForRead)
```

AST · строки 5–13

```
6 Вызывает TestFixture::CreateTestFile("test", 4u)
8 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
9 Вызывает ASSERT_STATUS_OK()
11 Вызывает stream->open()
12 Вызывает ASSERT_STATUS_OK()
```

<a id="sym-94279"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 15 · function

```
TYPED_TEST(StreamTest,OpenExistingFileForWrite)
```

AST · строки 15–23

```
16 Вызывает TestFixture::CreateTestFile("test", 4u)
18 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Write);
19 Вызывает ASSERT_STATUS_OK()
21 Вызывает stream->open()
22 Вызывает ASSERT_STATUS_OK()
```

<a id="sym-94280"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 25 · function

```
TYPED_TEST(StreamTest,OpenExistingFileForReadWrite)
```

AST · строки 25–34

```
26 Вызывает TestFixture::CreateTestFile("test", 4u)
28 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::ReadWrite);
30 Вызывает ASSERT_STATUS_OK()
32 Вызывает stream->open()
33 Вызывает ASSERT_STATUS_OK()
```

<a id="sym-94281"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 36 · function

```
TYPED_TEST(StreamTest,OpenNonExistingFileForRead)
```

AST · строки 36–42

```
37 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
38 Вызывает ASSERT_STATUS_OK()
40 Вызывает stream->open()
41 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::OpenError)
```

<a id="sym-94282"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 44 · function

```
TYPED_TEST(StreamTest,OpenNonExistingFileForWrite)
```

AST · строки 44–50

```
45 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Write);
46 Вызывает ASSERT_STATUS_OK()
48 Вызывает stream->open()
49 Вызывает ASSERT_STATUS_OK()
```

<a id="sym-94283"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 52 · function

```
TYPED_TEST(StreamTest,OpenNonExistingFileForReadWrite)
```

AST · строки 52–59

```
53 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::ReadWrite);
55 Вызывает ASSERT_STATUS_OK()
57 Вызывает stream->open()
58 Вызывает ASSERT_STATUS_OK()
```

<a id="sym-94284"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 61 · function

```
TYPED_TEST(StreamTest,OpenEmptyFile)
```

AST · строки 61–69

```
62 Вызывает TestFixture::CreateTestFile()
64 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
65 Вызывает ASSERT_STATUS_OK()
67 Вызывает stream->open()
68 Вызывает ASSERT_STATUS_OK()
```

<a id="sym-94285"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 71 · function

```
TYPED_TEST(StreamTest,OpenAlreadyOpenFile)
```

AST · строки 71–82

```
72 Вызывает TestFixture::CreateTestFile("test", 4u)
74 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
75 Вызывает ASSERT_STATUS_OK()
77 Вызывает stream->open()
78 Вызывает ASSERT_STATUS_OK()
80 Вызывает stream->open()
81 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::AlreadyOpenError)
```

<a id="sym-94286"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 84 · function

```
TYPED_TEST(StreamTest,ReadSuccess)
```

AST · строки 84–103

```
85 Объявляет — static const char fixture[4ul] = {'t', 'e', 's', 't'};
86 Вызывает TestFixture::CreateTestFile(fixture, 4u)
88 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
89 Вызывает ASSERT_STATUS_OK()
91 Вызывает stream->open()
92 Вызывает ASSERT_STATUS_OK()
95 Объявляет — char buffer[8ul] = {};
96 Вызывает ASSERT_EQ(stream->read(buffer, 4ul), 4ul)
97 Вызывает ASSERT_STATUS_OK()
98 Вызывает ASSERT_ELEMENTS_EQ(buffer, fixture, 4ul)
101 Вызывает ASSERT_EQ(stream->read(buffer, 1ul), 0ul)
102 Вызывает ASSERT_STATUS_OK()
```

<a id="sym-94287"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 105 · function

```
TYPED_TEST(StreamTest,ReadMoreThanBytesAvailable)
```

AST · строки 105–120

```
106 Объявляет — static const char fixture[4ul] = {'t', 'e', 's', 't'};
107 Вызывает TestFixture::CreateTestFile(fixture, 4u)
109 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
110 Вызывает ASSERT_STATUS_OK()
112 Вызывает stream->open()
113 Вызывает ASSERT_STATUS_OK()
116 Объявляет — char buffer[8ul] = {};
117 Вызывает ASSERT_EQ(stream->read(buffer, 8ul), 4ul)
118 Вызывает ASSERT_STATUS_OK()
119 Вызывает ASSERT_ELEMENTS_EQ(buffer, fixture, 4ul)
```

<a id="sym-94288"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 122 · function

```
TYPED_TEST(StreamTest,ReadFromEmptyFile)
```

AST · строки 122–134

```
123 Вызывает TestFixture::CreateTestFile()
125 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
126 Вызывает ASSERT_STATUS_OK()
128 Вызывает stream->open()
129 Вызывает ASSERT_STATUS_OK()
131 Объявляет — char buffer[2ul] = {};
132 Вызывает ASSERT_EQ(stream->read(buffer, 1ul), 0ul)
133 Вызывает ASSERT_STATUS_OK()
```

<a id="sym-94289"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 136 · function

```
TYPED_TEST(StreamTest,ReadFromUnopenedStream)
```

AST · строки 136–143

```
137 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
138 Вызывает ASSERT_STATUS_OK()
140 Объявляет — char buffer[2ul] = {};
141 Вызывает ASSERT_EQ(stream->read(buffer, 1ul), 0ul)
142 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::ReadError)
```

<a id="sym-94290"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 145 · function

```
TYPED_TEST(StreamTest,ReadFromWriteOnlyStream)
```

AST · строки 145–155

```
146 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Write);
147 Вызывает ASSERT_STATUS_OK()
149 Вызывает stream->open()
150 Вызывает ASSERT_STATUS_OK()
152 Объявляет — char buffer[2ul] = {};
153 Вызывает ASSERT_EQ(stream->read(buffer, 1ul), 0ul)
154 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::ReadError)
```

<a id="sym-94291"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 157 · function

```
TYPED_TEST(StreamTest,ReadIntoNullBuffer)
```

AST · строки 157–166

```
158 Вызывает TestFixture::CreateTestFile()
160 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
161 Вызывает ASSERT_STATUS_OK()
163 Объявляет — char* destination = nullptr;
164 Вызывает ASSERT_EQ(stream->read(destination, 1ul), 0ul)
165 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::ReadError)
```

<a id="sym-94292"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 168 · function

```
TYPED_TEST(StreamTest,ReadIntoNullWritable)
```

AST · строки 168–177

```
169 Вызывает TestFixture::CreateTestFile()
171 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
172 Вызывает ASSERT_STATUS_OK()
174 Объявляет — trio::Writable* destination = nullptr;
175 Вызывает ASSERT_EQ(stream->read(destination, 1ul), 0ul)
176 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::ReadError)
```

<a id="sym-94293"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 179 · function

```
TYPED_TEST(StreamTest,SeekSuccess)
```

AST · строки 179–199

```
180 Вызывает TestFixture::CreateTestFile("test", 4u)
182 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
183 Вызывает ASSERT_STATUS_OK()
185 Вызывает stream->open()
186 Вызывает ASSERT_STATUS_OK()
187 Вызывает ASSERT_EQ(stream->tell(), 0ul)
189 Вызывает stream->seek(2ul)
190 Вызывает ASSERT_STATUS_OK()
191 Вызывает ASSERT_EQ(stream->tell(), 2ul)
193 Объявляет — char buffer[2ul] = {};
194 Вызывает ASSERT_EQ(stream->read(buffer, 2ul), 2ul)
195 Вызывает ASSERT_EQ(stream->tell(), 4ul)
197 Объявляет — const char expected[] = {'s', 't'};
198 Вызывает ASSERT_ELEMENTS_EQ(buffer, expected, 2ul)
```

<a id="sym-94294"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 201 · function

```
TYPED_TEST(StreamTest,SeekToEOF)
```

AST · строки 201–214

```
202 Вызывает TestFixture::CreateTestFile("test", 4u)
204 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
205 Вызывает ASSERT_STATUS_OK()
207 Вызывает stream->open()
208 Вызывает ASSERT_STATUS_OK()
209 Вызывает ASSERT_EQ(stream->tell(), 0ul)
211 Вызывает stream->seek(4ul)
212 Вызывает ASSERT_STATUS_OK()
213 Вызывает ASSERT_EQ(stream->tell(), 4ul)
```

<a id="sym-94295"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 216 · function

```
TYPED_TEST(StreamTest,SeekOutOfBounds)
```

AST · строки 216–229

```
217 Вызывает TestFixture::CreateTestFile("test", 4u)
219 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
220 Вызывает ASSERT_STATUS_OK()
222 Вызывает stream->open()
223 Вызывает ASSERT_STATUS_OK()
224 Вызывает ASSERT_EQ(stream->tell(), 0ul)
226 Вызывает stream->seek(5ul)
227 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::SeekError)
228 Вызывает ASSERT_EQ(stream->tell(), 0ul)
```

<a id="sym-94296"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 231 · function

```
TYPED_TEST(StreamTest,SeekUnopenedStream)
```

AST · строки 231–237

```
232 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
233 Вызывает ASSERT_STATUS_OK()
235 Вызывает stream->seek(1ul)
236 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::SeekError)
```

<a id="sym-94297"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 239 · function

```
TYPED_TEST(StreamTest,WriteSuccess)
```

AST · строки 239–260

```
240 Объявляет — static const char fixture[] = {'t', 'e', 's', 't'};
241 Объявляет — static const char expected[] = {'h', 'e', 'l', 'l', 'o'};
242 Вызывает TestFixture::CreateTestFile(fixture, 4u)
244 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Write);
245 Вызывает ASSERT_STATUS_OK()
247 Вызывает stream->open()
248 Вызывает ASSERT_STATUS_OK()
251 Вызывает ASSERT_EQ(stream->write(expected, 5ul), 5ul)
252 Вызывает ASSERT_STATUS_OK()
253 Вызывает ASSERT_EQ(stream->size(), 5ul)
254 Вызывает ASSERT_EQ(stream->tell(), 5ul)
255 Вызывает stream->close()
256 Вызывает ASSERT_STATUS_OK()
259 Вызывает TestFixture::CompareTestFile(expected, 5u)
```

<a id="sym-94298"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 262 · function

```
TYPED_TEST(StreamTest,WriteIntoEmptyFile)
```

AST · строки 262–280

```
263 Объявляет — static const char fixture[] = {'t', 'e', 's', 't'};
264 Вызывает TestFixture::CreateTestFile()
266 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Write);
267 Вызывает ASSERT_STATUS_OK()
269 Вызывает stream->open()
270 Вызывает ASSERT_STATUS_OK()
272 Вызывает ASSERT_EQ(stream->write(fixture, 4ul), 4ul)
273 Вызывает ASSERT_STATUS_OK()
275 Вызывает stream->close()
276 Вызывает ASSERT_STATUS_OK()
279 Вызывает TestFixture::CompareTestFile(fixture, 4u)
```

<a id="sym-94299"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 282 · function

```
TYPED_TEST(StreamTest,WriteIntoUnopenedStream)
```

AST · строки 282–288

```
283 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Write);
284 Вызывает ASSERT_STATUS_OK()
286 Вызывает ASSERT_EQ(stream->write("test", 4ul), 0ul)
287 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::WriteError)
```

<a id="sym-94300"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 290 · function

```
TYPED_TEST(StreamTest,WriteIntoReadOnlyStream)
```

AST · строки 290–301

```
291 Вызывает TestFixture::CreateTestFile("test", 4ul)
293 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
294 Вызывает ASSERT_STATUS_OK()
296 Вызывает stream->open()
297 Вызывает ASSERT_STATUS_OK()
299 Вызывает ASSERT_EQ(stream->write("hello", 5ul), 0ul)
300 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::WriteError)
```

<a id="sym-94301"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 303 · function

```
TYPED_TEST(StreamTest,WriteFromNullBuffer)
```

AST · строки 303–310

```
304 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Write);
305 Вызывает ASSERT_STATUS_OK()
307 Объявляет — const char* source = nullptr;
308 Вызывает ASSERT_EQ(stream->write(source, 1ul), 0ul)
309 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::WriteError)
```

<a id="sym-94302"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 312 · function

```
TYPED_TEST(StreamTest,WriteFromNullReadable)
```

AST · строки 312–319

```
313 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Write);
314 Вызывает ASSERT_STATUS_OK()
316 Объявляет — trio::Readable* source = nullptr;
317 Вызывает ASSERT_EQ(stream->write(source, 1ul), 0ul)
318 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::WriteError)
```

<a id="sym-94303"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 321 · function

```
TYPED_TEST(StreamTest,ReadAfterClose)
```

AST · строки 321–336

```
322 Вызывает TestFixture::CreateTestFile("test", 4ul)
324 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
325 Вызывает ASSERT_STATUS_OK()
327 Вызывает stream->open()
328 Вызывает ASSERT_STATUS_OK()
330 Вызывает stream->close()
331 Вызывает ASSERT_STATUS_OK()
333 Объявляет — char buffer[2ul] = {};
334 Вызывает ASSERT_EQ(stream->read(buffer, 1ul), 0ul)
335 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::ReadError)
```

<a id="sym-94304"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 338 · function

```
TYPED_TEST(StreamTest,WriteAfterClose)
```

AST · строки 338–352

```
339 Вызывает TestFixture::CreateTestFile("test", 4ul)
341 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Write);
342 Вызывает ASSERT_STATUS_OK()
344 Вызывает stream->open()
345 Вызывает ASSERT_STATUS_OK()
347 Вызывает stream->close()
348 Вызывает ASSERT_STATUS_OK()
350 Вызывает ASSERT_EQ(stream->write("hello", 5ul), 0ul)
351 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::WriteError)
```

<a id="sym-94305"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.cpp, строка 354 · function

```
TYPED_TEST(StreamTest,SeekAfterClose)
```

AST · строки 354–368

```
355 Вызывает TestFixture::CreateTestFile("test", 4ul)
357 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
358 Вызывает ASSERT_STATUS_OK()
360 Вызывает stream->open()
361 Вызывает ASSERT_STATUS_OK()
363 Вызывает stream->close()
364 Вызывает ASSERT_STATUS_OK()
366 Вызывает stream->seek(2ul)
367 Вызывает ASSERT_STATUS_IS(TestFixture::TStream::SeekError)
```

<a id="sym-94306"></a>

## StreamFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.h, строка 35 · function

```
PointerType StreamFactory::create(const char * path,trio::AccessMode accessMode)
```

AST · строки 35–37

```
36 Возвращает pma::makeScoped<trio::FileStream>(path, accessMode, trio::OpenMode::Binary)
```

<a id="sym-94307"></a>

## StreamFactory::create

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.h, строка 44 · function

```
PointerType StreamFactory::create(const char * path,trio::AccessMode accessMode)
```

AST · строки 44–46

```
45 Возвращает pma::makeScoped<trio::MemoryMappedFileStream>(path, accessMode)
```

<a id="sym-94308"></a>

## StreamTest::GetTestFileName

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.h, строка 55 · function

```
const char * StreamTest::GetTestFileName()
```

AST · строки 55–57

```
56 Возвращает "TRiO_Test_FileName.3l"
```

<a id="sym-94309"></a>

## StreamTest::CreateTestFile

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.h, строка 59 · function

```
void StreamTest::CreateTestFile(const char * data=nullptr,std::streamsize size=0u)
```

AST · строки 59–64

```
60 Объявляет — std::ofstream file{GetTestFileName()};
61 Если ((data != nullptr) && (size > 0u))
62   Вызывает file.write(data, size)
```

<a id="sym-94310"></a>

## StreamTest::CompareTestFile

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.h, строка 66 · function

```
void StreamTest::CompareTestFile(const char * expected,std::streamsize size)
```

AST · строки 66–72

```
67 Объявляет — std::ifstream file{GetTestFileName()};
68 Объявляет — std::vector<char> buffer(static_cast<std::size_t>(size));
69 Вызывает file.read(buffer.data(), size)
70 Вызывает ASSERT_EQ(file.gcount(), size)
71 Вызывает ASSERT_ELEMENTS_EQ(buffer, expected, static_cast<std::size_t>(size))
```

<a id="sym-94311"></a>

## StreamTest::SetUp

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.h, строка 74 · function

```
void StreamTest::SetUp()
```

AST · строки 74–79

```
76 Вызывает std::remove(GetTestFileName())
78 Вызывает sc::StatusProvider::reset()
```

<a id="sym-94312"></a>

## StreamTest::TearDown

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreams.h, строка 81 · function

```
void StreamTest::TearDown()
```

AST · строки 81–86

```
83 Вызывает std::remove(GetTestFileName())
85 Вызывает sc::StatusProvider::reset()
```

<a id="sym-94313"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 7 · function

```
TYPED_TEST(StreamTest,PersistenceIntegrationTest)
```

AST · строки 7–53

```
8 Объявляет — static const char data[] = {0x00, 0x01};
9 Объявляет — static constexpr std::size_t dataSize = 2ul;
11 Объявляет — auto outStream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Write);
13 Вызывает ASSERT_STATUS_OK()
14 Вызывает outStream->open()
15 Вызывает ASSERT_STATUS_OK()
16 Вызывает ASSERT_EQ(outStream->write(data, dataSize), dataSize)
17 Вызывает ASSERT_STATUS_OK()
18 Вызывает outStream->close()
19 Вызывает ASSERT_STATUS_OK()
22 Объявляет — char buffer1[dataSize] = {};
23 Объявляет — auto inOutStream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::ReadWrite);
25 Вызывает ASSERT_STATUS_OK()
26 Вызывает ASSERT_EQ(inOutStream->size(), dataSize)
27 Вызывает inOutStream->open()
28 Вызывает ASSERT_STATUS_OK()
29 Вызывает ASSERT_EQ(inOutStream->read(buffer1, dataSize), dataSize)
30 Вызывает ASSERT_STATUS_OK()
31 Вызывает ASSERT_ELEMENTS_EQ(buffer1, data, dataSize)
32 Вызывает ASSERT_EQ(inOutStream->tell(), 2ul)
35 Вызывает ASSERT_EQ(inOutStream->write(data, dataSize), dataSize)
36 Вызывает ASSERT_STATUS_OK()
37 Вызывает ASSERT_EQ(inOutStream->size(), dataSize * 2ul)
38 Вызывает ASSERT_STATUS_OK()
39 Вызывает inOutStream->close()
40 Вызывает ASSERT_STATUS_OK()
43 Объявляет — char buffer2[dataSize * 2ul] = {};
44 Объявляет — const char expected[dataSize * 2ul] = {0x00, 0x01, 0x00, 0x01};
45 Объявляет — auto inStream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::Read);
46 Вызывает ASSERT_STATUS_OK()
47 Вызывает ASSERT_EQ(inStream->size(), dataSize * 2ul)
48 Вызывает inStream->open()
49 Вызывает ASSERT_STATUS_OK()
50 Вызывает ASSERT_EQ(inStream->read(buffer2, dataSize * 2ul), dataSize * 2ul)
51 Вызывает ASSERT_STATUS_OK()
52 Вызывает ASSERT_ELEMENTS_EQ(buffer2, expected, dataSize * 2ul)
```

<a id="sym-94314"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 55 · function

```
TYPED_TEST(StreamTest,ReopenStreamContinueWork)
```

AST · строки 55–83

```
56 Вызывает TestFixture::CreateTestFile("test", 4ul)
58 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::ReadWrite);
60 Вызывает ASSERT_STATUS_OK()
62 Вызывает stream->open()
63 Вызывает ASSERT_STATUS_OK()
65 Вызывает stream->seek(2ul)
66 Вызывает ASSERT_STATUS_OK()
67 Вызывает ASSERT_EQ(stream->tell(), 2ul)
69 Вызывает ASSERT_EQ(stream->write("hello", 5ul), 5ul)
70 Вызывает ASSERT_STATUS_OK()
72 Вызывает stream->close()
73 Вызывает ASSERT_STATUS_OK()
75 Вызывает stream->open()
76 Вызывает ASSERT_STATUS_OK()
78 Объявляет — char buffer[7ul] = {};
79 Объявляет — const char expected[] = {'t', 'e', 'h', 'e', 'l', 'l', 'o'};
80 Вызывает ASSERT_EQ(stream->read(buffer, 7ul), 7ul)
81 Вызывает ASSERT_STATUS_OK()
82 Вызывает ASSERT_ELEMENTS_EQ(buffer, expected, 7ul)
```

<a id="sym-94315"></a>

## TYPED_TEST

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 87 · function

```
TYPED_TEST(StreamTest,LFSIntegrationTest)
```

AST · строки 87–228

```
88 Объявляет — pma::Vector<char> smallBuffer(711ul, 'x');
89 Объявляет — pma::Vector<char> largeBuffer((1ul * 1024ul * 1024ul * 1024ul) + 12ul, 'y');
91 Объявляет — auto stream = StreamFactory<typename TestFixture::TStream>::create(TestFixture::GetTestFileName(), trio::AccessMode::ReadWrite);
93 Вызывает ASSERT_STATUS_OK()
94 Вызывает stream->open()
95 Вызывает ASSERT_STATUS_OK()
97 Объявляет — std::uint64_t expectedPosition = 0ul;
100 Вызывает ASSERT_EQ(stream->write(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
101 Вызывает ASSERT_STATUS_OK()
102 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
104 Вызывает ASSERT_EQ(stream->write(largeBuffer.data(), largeBuffer.size()), largeBuffer.size())
105 Вызывает ASSERT_STATUS_OK()
106 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += largeBuffer.size()))
108 Вызывает ASSERT_EQ(stream->write(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
109 Вызывает ASSERT_STATUS_OK()
110 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
112 Вызывает ASSERT_EQ(stream->write(largeBuffer.data(), largeBuffer.size()), largeBuffer.size())
113 Вызывает ASSERT_STATUS_OK()
114 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += largeBuffer.size()))
116 Вызывает ASSERT_EQ(stream->write(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
117 Вызывает ASSERT_STATUS_OK()
118 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
120 Вызывает ASSERT_EQ(stream->write(largeBuffer.data(), largeBuffer.size()), largeBuffer.size())
121 Вызывает ASSERT_STATUS_OK()
122 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += largeBuffer.size()))
124 Вызывает ASSERT_EQ(stream->write(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
125 Вызывает ASSERT_STATUS_OK()
126 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
128 Вызывает ASSERT_EQ(stream->write(largeBuffer.data(), largeBuffer.size()), largeBuffer.size())
129 Вызывает ASSERT_STATUS_OK()
130 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += largeBuffer.size()))
132 Вызывает ASSERT_EQ(stream->write(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
133 Вызывает ASSERT_STATUS_OK()
134 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
136 Вызывает ASSERT_EQ(stream->write(largeBuffer.data(), largeBuffer.size()), largeBuffer.size())
137 Вызывает ASSERT_STATUS_OK()
138 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += largeBuffer.size()))
140 Вызывает ASSERT_EQ(stream->write(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
141 Вызывает ASSERT_STATUS_OK()
142 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
144 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
145   Операция — #pragma GCC diagnostic push
146   Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
148 Объявляет — const std::uint64_t expectedSize = (5ull * static_cast<std::uint64_t>(largeBuffer.size())) + (6ull * static_cast<std::uint64_t>(smallBuffer.size()));
150 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
151   Операция — #pragma GCC diagnostic pop
153 Вызывает ASSERT_EQ(stream->size(), expectedSize)
156 Записывает в expectedPosition значение 0ul
157 Вызывает stream->seek(0ul)
158 Вызывает ASSERT_STATUS_OK()
160 Вызывает std::fill(smallBuffer.begin(), smallBuffer.end(), char{0})
161 Вызывает ASSERT_EQ(stream->read(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
162 Вызывает ASSERT_STATUS_OK()
163 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
164 Вызывает ASSERT_TRUE(std::all_of(smallBuffer.cbegin(), smallBuffer.cend(), [](char c) { return c == 'x'; }))
166 Вызывает std::fill(largeBuffer.begin(), largeBuffer.end(), char{0})
167 Вызывает ASSERT_EQ(stream->read(largeBuffer.data(), largeBuffer.size()), largeBuffer.size())
168 Вызывает ASSERT_STATUS_OK()
169 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += largeBuffer.size()))
170 Вызывает ASSERT_TRUE(std::all_of(largeBuffer.cbegin(), largeBuffer.cend(), [](char c) { return c == 'y'; }))
172 Вызывает std::fill(smallBuffer.begin(), smallBuffer.end(), char{0})
173 Вызывает ASSERT_EQ(stream->read(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
174 Вызывает ASSERT_STATUS_OK()
175 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
176 Вызывает ASSERT_TRUE(std::all_of(smallBuffer.cbegin(), smallBuffer.cend(), [](char c) { return c == 'x'; }))
178 Вызывает std::fill(largeBuffer.begin(), largeBuffer.end(), char{0})
179 Вызывает ASSERT_EQ(stream->read(largeBuffer.data(), largeBuffer.size()), largeBuffer.size())
180 Вызывает ASSERT_STATUS_OK()
181 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += largeBuffer.size()))
182 Вызывает ASSERT_TRUE(std::all_of(largeBuffer.cbegin(), largeBuffer.cend(), [](char c) { return c == 'y'; }))
184 Вызывает std::fill(smallBuffer.begin(), smallBuffer.end(), char{0})
185 Вызывает ASSERT_EQ(stream->read(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
186 Вызывает ASSERT_STATUS_OK()
187 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
188 Вызывает ASSERT_TRUE(std::all_of(smallBuffer.cbegin(), smallBuffer.cend(), [](char c) { return c == 'x'; }))
190 Вызывает std::fill(largeBuffer.begin(), largeBuffer.end(), char{0})
191 Вызывает ASSERT_EQ(stream->read(largeBuffer.data(), largeBuffer.size()), largeBuffer.size())
192 Вызывает ASSERT_STATUS_OK()
193 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += largeBuffer.size()))
194 Вызывает ASSERT_TRUE(std::all_of(largeBuffer.cbegin(), largeBuffer.cend(), [](char c) { return c == 'y'; }))
196 Вызывает std::fill(smallBuffer.begin(), smallBuffer.end(), char{0})
197 Вызывает ASSERT_EQ(stream->read(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
198 Вызывает ASSERT_STATUS_OK()
199 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
200 Вызывает ASSERT_TRUE(std::all_of(smallBuffer.cbegin(), smallBuffer.cend(), [](char c) { return c == 'x'; }))
202 Вызывает std::fill(largeBuffer.begin(), largeBuffer.end(), char{0})
203 Вызывает ASSERT_EQ(stream->read(largeBuffer.data(), largeBuffer.size()), largeBuffer.size())
204 Вызывает ASSERT_STATUS_OK()
205 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += largeBuffer.size()))
206 Вызывает ASSERT_TRUE(std::all_of(largeBuffer.cbegin(), largeBuffer.cend(), [](char c) { return c == 'y'; }))
208 Вызывает std::fill(smallBuffer.begin(), smallBuffer.end(), char{0})
209 Вызывает ASSERT_EQ(stream->read(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
210 Вызывает ASSERT_STATUS_OK()
211 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
212 Вызывает ASSERT_TRUE(std::all_of(smallBuffer.cbegin(), smallBuffer.cend(), [](char c) { return c == 'x'; }))
214 Вызывает std::fill(largeBuffer.begin(), largeBuffer.end(), char{0})
215 Вызывает ASSERT_EQ(stream->read(largeBuffer.data(), largeBuffer.size()), largeBuffer.size())
216 Вызывает ASSERT_STATUS_OK()
217 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += largeBuffer.size()))
218 Вызывает ASSERT_TRUE(std::all_of(largeBuffer.cbegin(), largeBuffer.cend(), [](char c) { return c == 'y'; }))
220 Вызывает std::fill(smallBuffer.begin(), smallBuffer.end(), char{0})
221 Вызывает ASSERT_EQ(stream->read(smallBuffer.data(), smallBuffer.size()), smallBuffer.size())
222 Вызывает ASSERT_STATUS_OK()
223 Вызывает ASSERT_EQ(stream->tell(), (expectedPosition += smallBuffer.size()))
224 Вызывает ASSERT_TRUE(std::all_of(smallBuffer.cbegin(), smallBuffer.cend(), [](char c) { return c == 'x'; }))
226 Вызывает stream->close()
227 Вызывает ASSERT_STATUS_OK()
```

<a id="sym-94316"></a>

## TYPED_TEST::__anon7fab6eb80102

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 164 · function

```
TYPED_TEST::__anon7fab6eb80102(char c)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — []
164 Возвращает c == 'x'
```

<a id="sym-94317"></a>

## TYPED_TEST::__anon7fab6eb80202

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 170 · function

```
TYPED_TEST::__anon7fab6eb80202(char c)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — []
170 Возвращает c == 'y'
```

<a id="sym-94318"></a>

## TYPED_TEST::__anon7fab6eb80302

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 176 · function

```
TYPED_TEST::__anon7fab6eb80302(char c)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — []
176 Возвращает c == 'x'
```

<a id="sym-94319"></a>

## TYPED_TEST::__anon7fab6eb80402

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 182 · function

```
TYPED_TEST::__anon7fab6eb80402(char c)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — []
182 Возвращает c == 'y'
```

<a id="sym-94320"></a>

## TYPED_TEST::__anon7fab6eb80502

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 188 · function

```
TYPED_TEST::__anon7fab6eb80502(char c)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — []
188 Возвращает c == 'x'
```

<a id="sym-94321"></a>

## TYPED_TEST::__anon7fab6eb80602

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 194 · function

```
TYPED_TEST::__anon7fab6eb80602(char c)
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — []
194 Возвращает c == 'y'
```

<a id="sym-94322"></a>

## TYPED_TEST::__anon7fab6eb80702

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 200 · function

```
TYPED_TEST::__anon7fab6eb80702(char c)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — []
200 Возвращает c == 'x'
```

<a id="sym-94323"></a>

## TYPED_TEST::__anon7fab6eb80802

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 206 · function

```
TYPED_TEST::__anon7fab6eb80802(char c)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — []
206 Возвращает c == 'y'
```

<a id="sym-94324"></a>

## TYPED_TEST::__anon7fab6eb80902

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 212 · function

```
TYPED_TEST::__anon7fab6eb80902(char c)
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — []
212 Возвращает c == 'x'
```

<a id="sym-94325"></a>

## TYPED_TEST::__anon7fab6eb80a02

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 218 · function

```
TYPED_TEST::__anon7fab6eb80a02(char c)
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — []
218 Возвращает c == 'y'
```

<a id="sym-94326"></a>

## TYPED_TEST::__anon7fab6eb80b02

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Private/triotests/TestStreamsIntegration.cpp, строка 224 · function

```
TYPED_TEST::__anon7fab6eb80b02(char c)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — []
224 Возвращает c == 'x'
```

<a id="sym-94327"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicLibTest/Public/RigLogicLibTest.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigLogicLibTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-94328"></a>

## LLM_DEFINE_TAG

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 23 · prototype

```
LLM_DEFINE_TAG(Animation_RigLogic)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-94329"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogRigLogicAnimNode)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-94330"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 28 · prototype

```
DEFINE_STAT(STAT_RigLogic_VertexCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94331"></a>

## FAnimNode_RigLogic::FAnimNode_RigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 34 · function

```
FAnimNode_RigLogic::FAnimNode_RigLogic()
```

AST · строки 34–36

```
34 Инициализирует — : RigInstance(nullptr)
35 Пустое тело функции.
```

<a id="sym-94332"></a>

## FAnimNode_RigLogic::~FAnimNode_RigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 38 · function

```
FAnimNode_RigLogic::~FAnimNode_RigLogic()
```

AST · строки 38–45

```
40 Если (RigInstance != nullptr)
42   Операция — delete RigInstance
43   Записывает в RigInstance значение nullptr
```

<a id="sym-94333"></a>

## FAnimNode_RigLogic::Initialize_AnyThread

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 47 · function

```
void FAnimNode_RigLogic::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 47–59

```
49 Ветка препроцессора — #if STATS
50   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
51   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_Initialize_AnyThread)
53 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
54   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::Initialize_AnyThread")
56 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
58 Вызывает AnimSequence.Initialize(Context)
```

<a id="sym-94334"></a>

## FAnimNode_RigLogic::CacheVariableJointAttributes

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 61 · function

```
void FAnimNode_RigLogic::CacheVariableJointAttributes(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 61–91

```
63 Ветка препроцессора — #if STATS
64   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
65   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_CacheVariableJointAttributes)
67 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
68   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::CacheVariableJointAttributes")
70 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
73 Объявляет — const uint16 CurrentLOD = RigInstance->GetLOD();
74 Объявляет — TArrayView<const uint16> VariableJointIndices = LocalRigRuntimeContext->VariableJointIndicesPerLOD[CurrentLOD].Values;
75 Объявляет — FCachedJointMapping& CurrentLODJointMapping = LocalJointMappingsPerLOD[CurrentLOD];
76 Объявляет — auto& JointsMapDNAIndicesToCompactPoseBoneIndices = CurrentLODJointMapping.JointsMapDNAIndicesToCompactPoseBoneIndices;
77 Вызывает JointsMapDNAIndicesToCompactPoseBoneIndices.Empty()
78 Вызывает JointsMapDNAIndicesToCompactPoseBoneIndices.Reserve(VariableJointIndices.Num())
79 Перебор — for (const uint16 JointIndex : VariableJointIndices)
81   Если (JointIndex < LocalDNAIndexMapping->JointsMapDNAIndicesToMeshPoseBoneIndices.Num())
83     Объявляет — const FMeshPoseBoneIndex MeshPoseBoneIndex = LocalDNAIndexMapping->JointsMapDNAIndicesToMeshPoseBoneIndices[JointIndex];
84     Объявляет — const FCompactPoseBoneIndex CompactPoseBoneIndex = RequiredBones.MakeCompactPoseIndex(MeshPoseBoneIndex);
85     Если (CompactPoseBoneIndex != INDEX_NONE)
87       Вызывает JointsMapDNAIndicesToCompactPoseBoneIndices.Add({ JointIndex, CompactPoseBoneIndex })
```

<a id="sym-94335"></a>

## FAnimNode_RigLogic::CacheDriverJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 93 · function

```
void FAnimNode_RigLogic::CacheDriverJoints(const FBoneContainer & RequiredBones)
```

AST с фрагментами · строки 93–141

```
95 Ветка препроцессора — #if STATS
96   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
97   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_CacheDriverJoints)
99 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
100   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::CacheDriverJoints")
102 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
104 Объявляет — const uint16 CurrentLOD = RigInstance->GetLOD();
105 Объявляет — FCachedJointMapping& CurrentLODJointMapping = LocalJointMappingsPerLOD[CurrentLOD];
106 Объявляет — auto& SparseDriverJointsToControlAttributesMap = CurrentLODJointMapping.SparseDriverJointsToControlAttributesMap;
107 Объявляет — auto& DenseDriverJointsToControlAttributesMap = CurrentLODJointMapping.DenseDriverJointsToControlAttributesMap;
109 Вызывает SparseDriverJointsToControlAttributesMap.Empty()
110 Вызывает DenseDriverJointsToControlAttributesMap.Empty()
112 Если (LocalRigRuntimeContext->InverseNeutralJointRotations.IsEmpty())
114   Завершает вызов без значения
117 Вызывает DenseDriverJointsToControlAttributesMap.Reserve(LocalDNAIndexMapping->DriverJointsToControlAttributesMap.Num())
119 Перебор — for (const auto& Mapping : LocalDNAIndexMapping->DriverJointsToControlAttributesMap)
121   Объявляет — const FCompactPoseBoneIndex CompactPoseBoneIndex = RequiredBones.MakeCompactPoseIndex(Mapping.MeshPoseBoneIndex);
122   Если (CompactPoseBoneIndex == INDEX_NONE)
124     Переходит к следующей итерации — continue;
127   Если (!LocalRigRuntimeContext->InverseNeutralJointRotations.IsValidIndex(Mapping.DNAJointIndex))
129     Переходит к следующей итерации — continue;
132   Если ((Mapping.RotationX != INDEX_NONE) && (Mapping.RotationY != INDEX_NONE) && (Mapping.RotationZ != INDEX_NONE) && (Mapping.RotationW != INDEX_NONE))
134     Вызывает DenseDriverJointsToControlAttributesMap.Add({ CompactPoseBoneIndex, Mapping.DNAJointIndex, Mapping.RotationX, Mapping.RotationY, Mapping.RotationZ, Mapping.RotationW })
136   Иначе
138     Вызывает SparseDriverJointsToControlAttributesMap.Add({ CompactPoseBoneIndex, Mapping.DNAJointIndex, Mapping.RotationX, Mapping.RotationY, Mapping.RotationZ, Mapping.RotationW })
```

<a id="sym-94336"></a>

## FAnimNode_RigLogic::CachePoseCurvesToRigLogicControlsMap

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 143 · function

```
void FAnimNode_RigLogic::CachePoseCurvesToRigLogicControlsMap(const FPoseContext & InputContext,const FCachedIndexedCurve & IndexedCurves,TArray<int32> & Indices)
```

AST с фрагментами · строки 143–171

```
145 Ветка препроцессора — #if STATS
146   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
147   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_CachePoseCurvesToRigLogicControlsMap)
149 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
150   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::CachePoseCurvesToRigLogicControlsMap")
152 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
154 Вызывает Indices.Init(INDEX_NONE, InputContext.Curve.Num())
159 Объявляет — int32 CurveIndex = 0;
160 Вызывает InputContext.Curve.ForEachElement([&](const UE::Anim::FCurveElement& InCurveElement) { IndexedCurves.ForEachElement([&](const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement) { if (InCurveElement.Name == InControlAttributeCurveElement.Name) { Indices[CurveIndex] = InControlAttributeCurveElement.Index; } }); ++CurveIndex; })
```

<a id="sym-94337"></a>

## FAnimNode_RigLogic::CachePoseCurvesToRigLogicControlsMap::__anon369761fe0102

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 161 · function

```
FAnimNode_RigLogic::CachePoseCurvesToRigLogicControlsMap::__anon369761fe0102(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 161–170

```
160 Захват лямбды — [&]
162 Вызывает IndexedCurves.ForEachElement([&](const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement) { if (InCurveElement.Name == InControlAttributeCurveElement.Name) { Indices[CurveIndex] = InControlAttributeCurveElement.Index; } })
169 Операция — ++CurveIndex
```

<a id="sym-94338"></a>

## FAnimNode_RigLogic::CachePoseCurvesToRigLogicControlsMap::__anon369761fe0102::__anon369761fe0202

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 163 · function

```
FAnimNode_RigLogic::CachePoseCurvesToRigLogicControlsMap::__anon369761fe0102::__anon369761fe0202(const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement)
```

Лямбда AST · строки 163–168

```
162 Захват лямбды — [&]
164 Если (InCurveElement.Name == InControlAttributeCurveElement.Name)
166   Записывает в Indices[CurveIndex] значение InControlAttributeCurveElement.Index
```

<a id="sym-94339"></a>

## FAnimNode_RigLogic::CacheBones_AnyThread

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 173 · function

```
void FAnimNode_RigLogic::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 173–288

```
175 Ветка препроцессора — #if STATS
176   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
177   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_CacheBones_AnyThread)
179 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
180   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::CacheBones_AnyThread")
182 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
184 Вызывает AnimSequence.CacheBones(Context)
186 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Context.AnimInstanceProxy->GetSkelMeshComponent();
187 Если (SkeletalMeshComponent == nullptr)
189   Завершает вызов без значения
192 Объявляет — USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
193 Если (SkeletalMesh == nullptr)
195   Завершает вызов без значения
198 Объявляет — USkeleton* Skeleton = Context.AnimInstanceProxy->GetSkeleton();
199 Если (Skeleton == nullptr)
201   Завершает вызов без значения
204 Объявляет — TSharedPtr<FSharedRigRuntimeContext> SharedRigRuntimeContext;
205 Объявляет — TSharedPtr<FDNAIndexMapping> SharedDNAIndexMapping;
208 Если (UDNAAssetUserData* DNAAssetUserData = SkeletalMesh->GetAssetUserData<UDNAAssetUserData>())
210   Если (UDNA* DNA = DNAAssetUserData->DNAAsset)
212     Записывает в SharedRigRuntimeContext значение DNA->GetRigRuntimeContext()
213     Записывает в SharedDNAIndexMapping значение DNA->GetDNAIndexMapping(Skeleton, SkeletalMesh)
216 Иначе
218   Если (UDNAAsset* DNAAsset = SkeletalMesh->GetAssetUserData<UDNAAsset>())
220     Записывает в SharedRigRuntimeContext значение DNAAsset->GetRigRuntimeContext()
221     Записывает в SharedDNAIndexMapping значение DNAAsset->GetDNAIndexMapping(Skeleton, SkeletalMesh)
231 Если (!SharedRigRuntimeContext.IsValid() || !SharedDNAIndexMapping.IsValid())
233   Завершает вызов без значения
236 Объявляет — bool bResetCaches = false;
238 Если (LocalRigRuntimeContext != SharedRigRuntimeContext)
240   Записывает в LocalRigRuntimeContext значение SharedRigRuntimeContext
241   Если (RigInstance != nullptr)
243     Операция — delete RigInstance
245   Записывает в RigInstance значение new FRigInstance(LocalRigRuntimeContext->RigLogic.Get())
246   Записывает в bResetCaches значение true
249 Вызывает RigInstance->SetLOD(Context.AnimInstanceProxy->GetLODLevel())
251 Если (LocalDNAIndexMapping != SharedDNAIndexMapping)
253   Записывает в LocalDNAIndexMapping значение SharedDNAIndexMapping
254   Записывает в bResetCaches значение true
257 Объявляет — const uint16 LODCount = LocalRigRuntimeContext->RigLogic->GetLODCount();
258 Если (bResetCaches)
260   Вызывает LocalJointMappingsPerLOD.Empty()
261   Вызывает LocalJointMappingsPerLOD.SetNum(LODCount)
262   Вызывает PoseCurvesToRigLogicControlsMap.Reset(LODCount)
263   Вызывает PoseCurvesToRigLogicControlsMap.AddDefaulted(LODCount)
267 Объявляет — const FBoneContainer& RequiredBones = Context.AnimInstanceProxy->GetRequiredBones();
268 Если (RequiredBones.IsValid() && (LODCount > 0))
270   Объявляет — const uint16 CurrentLOD = RigInstance->GetLOD();
271   Объявляет — FCachedJointMapping& CurrentLODJointMapping = LocalJointMappingsPerLOD[CurrentLOD];
273   Объявляет — const int32 BoneCountForLOD = RequiredBones.GetCompactPoseNumBones();
274   Если (CurrentLODJointMapping.BoneCount != BoneCountForLOD)
276     Объявляет — const FRigLogicConfiguration& RigLogicConfig = LocalRigRuntimeContext->RigLogic->GetConfiguration();
277     Если (RigLogicConfig.LoadJoints)
279       Вызывает CacheVariableJointAttributes(RequiredBones)
281     Если (RigLogicConfig.LoadTwistSwingBehavior || RigLogicConfig.LoadRBFBehavior)
283       Вызывает CacheDriverJoints(RequiredBones)
285     Записывает в CurrentLODJointMapping.BoneCount значение BoneCountForLOD
```

<a id="sym-94340"></a>

## FAnimNode_RigLogic::Update_AnyThread

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 290 · function

```
void FAnimNode_RigLogic::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 290–302

```
292 Ветка препроцессора — #if STATS
293   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
294   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_Update_AnyThread)
296 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
297   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::Update_AnyThread")
300 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
301 Вызывает AnimSequence.Update(Context)
```

<a id="sym-94341"></a>

## FAnimNode_RigLogic::Evaluate_AnyThread

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 304 · function

```
void FAnimNode_RigLogic::Evaluate_AnyThread(FPoseContext & OutputContext)
```

AST с фрагментами · строки 304–363

```
306 Ветка препроцессора — #if STATS
307   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
308   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_Evaluate_AnyThread)
310 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
311   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::Evaluate_AnyThread")
314 Вызывает AnimSequence.Evaluate(OutputContext)
316 Если (!LocalRigRuntimeContext.IsValid() || !LocalDNAIndexMapping.IsValid())
318   Завершает вызов без значения
321 Если (!IsLODEnabled(OutputContext.AnimInstanceProxy))
323   Завершает вызов без значения
326 Объявляет — const FRigLogic* RigLogic = LocalRigRuntimeContext->RigLogic.Get();
327 Если (RigLogic->GetLODCount() == 0)
329   Завершает вызов без значения
332 Объявляет — const FRigLogicConfiguration& RigLogicConfig = RigLogic->GetConfiguration();
334 Вызывает UpdateControlCurves(OutputContext)
335 Вызывает CalculateRigLogic()
337 Если (RigLogicConfig.LoadJoints)
339   Вызывает UpdateJoints(OutputContext)
341 Если (RigLogicConfig.LoadBlendShapes)
343   Вызывает UpdateBlendShapeCurves(OutputContext)
345 Если (RigLogicConfig.LoadAnimatedMaps)
347   Вызывает UpdateAnimMapCurves(OutputContext)
350 Ветка препроцессора — #if STATS
351   Вызывает RigLogic->CollectCalculationStats(RigInstance)
352   Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = OutputContext.AnimInstanceProxy->GetSkelMeshComponent();
353   Объявляет — const int32 LODIndex = SkeletalMeshComponent->GetPredictedLODLevel();
354   Если (const FSkeletalMeshRenderData* SkeletalMeshRenderData = SkeletalMeshComponent->GetSkeletalMeshRenderData())
356     Если (SkeletalMeshRenderData->LODRenderData.IsValidIndex(LODIndex))
358       Объявляет — const FSkeletalMeshLODRenderData& LODData = SkeletalMeshRenderData->LODRenderData[LODIndex];
359       Вызывает SET_DWORD_STAT(STAT_RigLogic_VertexCount, LODData.GetNumVertices())
```

<a id="sym-94342"></a>

## FAnimNode_RigLogic::GatherDebugData

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 365 · function

```
void FAnimNode_RigLogic::GatherDebugData(FNodeDebugData & DebugData)
```

Передаёт управление AnimSequence.GatherDebugData с аргументами DebugData. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает AnimSequence.GatherDebugData(DebugData)
```

<a id="sym-94343"></a>

## FAnimNode_RigLogic::UpdateRawControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 370 · function

```
void FAnimNode_RigLogic::UpdateRawControls(const FPoseContext & InputContext)
```

AST с фрагментами · строки 370–391

```
372 Ветка препроцессора — #if STATS
373   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
374   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_UpdateRawControls)
376 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
377   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::UpdateRawControls")
382 Объявляет — TArrayView<float> RawControlBuffer = RigInstance->GetRawControlValues();
383 Вызывает UE::Anim::FNamedValueArrayUtils::Union(InputContext.Curve, LocalDNAIndexMapping->ControlAttributeCurves, [this, RawControlBuffer](const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement, UE::Anim::ENamedValueUnionFlags InFlags) { if (InControlAttributeCurveElement.Index != INDEX_NONE) { RawControlBuffer[InControlAttributeCurveElement.Index] = FMath::Clamp(InCurveElement.Value, 0.0, 1.0); } })
```

<a id="sym-94344"></a>

## FAnimNode_RigLogic::UpdateRawControls::__anon369761fe0302

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 385 · function

```
FAnimNode_RigLogic::UpdateRawControls::__anon369761fe0302(const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 385–390

```
384 Захват лямбды — [this, RawControlBuffer]
386 Если (InControlAttributeCurveElement.Index != INDEX_NONE)
388   Записывает в RawControlBuffer[InControlAttributeCurveElement.Index] значение FMath::Clamp(InCurveElement.Value, 0.0, 1.0)
```

<a id="sym-94345"></a>

## FAnimNode_RigLogic::UpdateRawControlsCached

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 393 · function

```
void FAnimNode_RigLogic::UpdateRawControlsCached(const FPoseContext & InputContext)
```

AST с фрагментами · строки 393–421

```
395 Ветка препроцессора — #if STATS
396   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
397   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_UpdateRawControlsCached)
399 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
400   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::UpdateRawControlsCached")
403 Объявляет — const uint16 CurrentLOD = RigInstance->GetLOD();
404 Объявляет — auto& RawControlIndices = PoseCurvesToRigLogicControlsMap[CurrentLOD].RawControlIndices;
405 Если (RawControlIndices.Num() != InputContext.Curve.Num())
407   Вызывает CachePoseCurvesToRigLogicControlsMap(InputContext, LocalDNAIndexMapping->ControlAttributeCurves, RawControlIndices)
410 Объявляет — int32 CurveIndex = 0;
411 Объявляет — TArrayView<float> RawControlBuffer = RigInstance->GetRawControlValues();
412 Вызывает InputContext.Curve.ForEachElement([&](const UE::Anim::FCurveElement& InCurveElement) { const int32 ControlIndex = RawControlIndices[CurveIndex]; if (ControlIndex != INDEX_NONE) { RawControlBuffer[ControlIndex] = FMath::Clamp(InCurveElement.Value, 0.0, 1.0); } ++CurveIndex; })
```

<a id="sym-94346"></a>

## FAnimNode_RigLogic::UpdateRawControlsCached::__anon369761fe0402

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 413 · function

```
FAnimNode_RigLogic::UpdateRawControlsCached::__anon369761fe0402(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 413–420

```
412 Захват лямбды — [&]
414 Объявляет — const int32 ControlIndex = RawControlIndices[CurveIndex];
415 Если (ControlIndex != INDEX_NONE)
417   Записывает в RawControlBuffer[ControlIndex] значение FMath::Clamp(InCurveElement.Value, 0.0, 1.0)
419 Операция — ++CurveIndex
```

<a id="sym-94347"></a>

## FAnimNode_RigLogic::UpdateSparseDriverJointDrivenControlCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 423 · function

```
void FAnimNode_RigLogic::UpdateSparseDriverJointDrivenControlCurves(const FPoseContext & InputContext)
```

AST с фрагментами · строки 423–465

```
425 Ветка препроцессора — #if STATS
426   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
427   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_UpdateSparseDriverJointDrivenControlCurves)
429 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
430   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::UpdateSparseDriverJointDrivenControlCurves")
433 Объявляет — const uint16 CurrentLOD = RigInstance->GetLOD();
434 Объявляет — const auto& SparseDriverJointsToControlAttributesMap = LocalJointMappingsPerLOD[CurrentLOD].SparseDriverJointsToControlAttributesMap;
435 Объявляет — TArrayView<const FQuat> InverseNeutralJointRotations = LocalRigRuntimeContext->InverseNeutralJointRotations;
436 Объявляет — TArrayView<float> RawControlBuffer = RigInstance->GetRawControlValues();
438 Цикл — for (int32 MappingIndex = 0; MappingIndex < SparseDriverJointsToControlAttributesMap.Num(); ++MappingIndex)
440   Объявляет — const FCompactPoseBoneControlAttributeMapping& Mapping = SparseDriverJointsToControlAttributesMap[MappingIndex];
441   Объявляет — const FTransform& CompactPose = InputContext.Pose[Mapping.CompactPoseBoneIndex];
444   Объявляет — const FQuat AbsPoseRotation = CompactPose.GetRotation();
445   Объявляет — const FQuat InvNeutralRotation = InverseNeutralJointRotations[Mapping.DNAJointIndex];
446   Объявляет — const FQuat DeltaPoseRotation = InvNeutralRotation * AbsPoseRotation;
448   Если (Mapping.RotationX != INDEX_NONE)
450     Записывает в RawControlBuffer[Mapping.RotationX] значение DeltaPoseRotation.X
452   Если (Mapping.RotationY != INDEX_NONE)
454     Записывает в RawControlBuffer[Mapping.RotationY] значение DeltaPoseRotation.Y
456   Если (Mapping.RotationZ != INDEX_NONE)
458     Записывает в RawControlBuffer[Mapping.RotationZ] значение DeltaPoseRotation.Z
460   Если (Mapping.RotationW != INDEX_NONE)
462     Записывает в RawControlBuffer[Mapping.RotationW] значение DeltaPoseRotation.W
```

<a id="sym-94348"></a>

## FAnimNode_RigLogic::UpdateDenseDriverJointDrivenControlCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 467 · function

```
void FAnimNode_RigLogic::UpdateDenseDriverJointDrivenControlCurves(const FPoseContext & InputContext)
```

AST с фрагментами · строки 467–496

```
469 Ветка препроцессора — #if STATS
470   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
471   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_UpdateDenseDriverJointDrivenControlCurves)
473 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
474   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::UpdateDenseDriverJointDrivenControlCurves")
477 Объявляет — const uint16 CurrentLOD = RigInstance->GetLOD();
478 Объявляет — const auto& DenseDriverJointsToControlAttributesMap = LocalJointMappingsPerLOD[CurrentLOD].DenseDriverJointsToControlAttributesMap;
479 Объявляет — TArrayView<const FQuat> InverseNeutralJointRotations = LocalRigRuntimeContext->InverseNeutralJointRotations;
480 Объявляет — TArrayView<float> RawControlBuffer = RigInstance->GetRawControlValues();
482 Цикл — for (int32 MappingIndex = 0; MappingIndex < DenseDriverJointsToControlAttributesMap.Num(); ++MappingIndex)
484   Объявляет — const FCompactPoseBoneControlAttributeMapping& Mapping = DenseDriverJointsToControlAttributesMap[MappingIndex];
485   Объявляет — const FTransform& CompactPose = InputContext.Pose[Mapping.CompactPoseBoneIndex];
488   Объявляет — const FQuat AbsPoseRotation = CompactPose.GetRotation();
489   Объявляет — const FQuat InvNeutralRotation = InverseNeutralJointRotations[Mapping.DNAJointIndex];
490   Объявляет — const FQuat DeltaPoseRotation = InvNeutralRotation * AbsPoseRotation;
491   Записывает в RawControlBuffer[Mapping.RotationX] значение DeltaPoseRotation.X
492   Записывает в RawControlBuffer[Mapping.RotationY] значение DeltaPoseRotation.Y
493   Записывает в RawControlBuffer[Mapping.RotationZ] значение DeltaPoseRotation.Z
494   Записывает в RawControlBuffer[Mapping.RotationW] значение DeltaPoseRotation.W
```

<a id="sym-94349"></a>

## FAnimNode_RigLogic::UpdateMLMaskCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 498 · function

```
void FAnimNode_RigLogic::UpdateMLMaskCurves(const FPoseContext & InputContext)
```

AST с фрагментами · строки 498–520

```
500 Ветка препроцессора — #if STATS
501   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
502   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_UpdateMLMaskCurves)
504 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
505   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::UpdateMLMaskCurves")
508 Объявляет — TArrayView<float> MaskBuffer = RigInstance->GetMLMaskValues();
509 Если ((LocalDNAIndexMapping->MLMaskCurves.Num() != 0) && (LocalDNAIndexMapping->MLMaskCurves.Num() == MaskBuffer.Num()))
511   Вызывает UE::Anim::FNamedValueArrayUtils::Union(InputContext.Curve, LocalDNAIndexMapping->MLMaskCurves, [this, MaskBuffer](const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement, UE::Anim::ENamedValueUnionFlags InFlags) { if (InControlAttributeCurveElement.Index != INDEX_NONE) { MaskBuffer[InControlAttributeCurveElement.Index] = InCurveElement.Value; } })
```

<a id="sym-94350"></a>

## FAnimNode_RigLogic::UpdateMLMaskCurves::__anon369761fe0502

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 513 · function

```
FAnimNode_RigLogic::UpdateMLMaskCurves::__anon369761fe0502(const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementIndexed& InControlAttributeCurveElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 513–518

```
512 Захват лямбды — [this, MaskBuffer]
514 Если (InControlAttributeCurveElement.Index != INDEX_NONE)
516   Записывает в MaskBuffer[InControlAttributeCurveElement.Index] значение InCurveElement.Value
```

<a id="sym-94351"></a>

## FAnimNode_RigLogic::UpdateMLMaskCurvesCached

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 522 · function

```
void FAnimNode_RigLogic::UpdateMLMaskCurvesCached(const FPoseContext & InputContext)
```

AST с фрагментами · строки 522–554

```
524 Ветка препроцессора — #if STATS
525   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
526   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_UpdateMLMaskCurvesCached)
528 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
529   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::UpdateMLMaskCurvesCached")
532 Объявляет — const uint16 CurrentLOD = RigInstance->GetLOD();
533 Объявляет — const auto& MLMaskCurves = LocalDNAIndexMapping->MLMaskCurves;
534 Объявляет — TArrayView<float> MaskBuffer = RigInstance->GetMLMaskValues();
535 Объявляет — auto& MLMaskCurveIndices = PoseCurvesToRigLogicControlsMap[CurrentLOD].MLMaskCurveIndices;
536 Если ((MLMaskCurves.Num() != 0) && (MLMaskCurves.Num() == MaskBuffer.Num()) && (MLMaskCurveIndices.Num() != InputContext.Curve.Num()))
538   Вызывает CachePoseCurvesToRigLogicControlsMap(InputContext, MLMaskCurves, MLMaskCurveIndices)
541 Если (MLMaskCurveIndices.Num() != 0)
543   Объявляет — int32 CurveIndex = 0;
544   Вызывает InputContext.Curve.ForEachElement([&](const UE::Anim::FCurveElement& InCurveElement) { const int32 MaskIndex = MLMaskCurveIndices[CurveIndex]; if (MaskIndex != INDEX_NONE) { MaskBuffer[MaskIndex] = InCurveElement.Value; } ++CurveIndex; })
```

<a id="sym-94352"></a>

## FAnimNode_RigLogic::UpdateMLMaskCurvesCached::__anon369761fe0602

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 545 · function

```
FAnimNode_RigLogic::UpdateMLMaskCurvesCached::__anon369761fe0602(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 545–552

```
544 Захват лямбды — [&]
546 Объявляет — const int32 MaskIndex = MLMaskCurveIndices[CurveIndex];
547 Если (MaskIndex != INDEX_NONE)
549   Записывает в MaskBuffer[MaskIndex] значение InCurveElement.Value
551 Операция — ++CurveIndex
```

<a id="sym-94353"></a>

## FAnimNode_RigLogic::UpdateControlCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 556 · function

```
void FAnimNode_RigLogic::UpdateControlCurves(const FPoseContext & InputContext)
```

AST с фрагментами · строки 556–590

```
558 Ветка препроцессора — #if STATS
559   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
560   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_UpdateControlCurves)
562 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
563   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::UpdateControlCurves")
566 Объявляет — const FRigLogicConfiguration& RigLogicConfig = LocalRigRuntimeContext->RigLogic->GetConfiguration();
568 Если (CacheAnimCurveNames)
570   Вызывает UpdateRawControlsCached(InputContext)
571   Если (RigLogicConfig.LoadMachineLearnedBehavior)
573     Вызывает UpdateMLMaskCurvesCached(InputContext)
576 Иначе
578   Вызывает UpdateRawControls(InputContext)
579   Если (RigLogicConfig.LoadMachineLearnedBehavior)
581     Вызывает UpdateMLMaskCurves(InputContext)
585 Если (RigLogicConfig.LoadRBFBehavior || RigLogicConfig.LoadTwistSwingBehavior)
587   Вызывает UpdateSparseDriverJointDrivenControlCurves(InputContext)
588   Вызывает UpdateDenseDriverJointDrivenControlCurves(InputContext)
```

<a id="sym-94354"></a>

## FAnimNode_RigLogic::CalculateRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 592 · function

```
void FAnimNode_RigLogic::CalculateRigLogic()
```

AST с фрагментами · строки 592–611

```
594 Ветка препроцессора — #if STATS
595   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
596   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_CalculateRigLogic)
598 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
599   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::CalculateRigLogic")
602 Объявляет — FRigLogic* RigLogic = LocalRigRuntimeContext->RigLogic.Get();
605 Вызывает RigLogic->CalculateMLControls(RigInstance)
606 Вызывает RigLogic->CalculateRBFControls(RigInstance)
607 Вызывает RigLogic->CalculatePSDControls(RigInstance)
608 Вызывает RigLogic->CalculateJoints(RigInstance)
609 Вызывает RigLogic->CalculateBlendShapes(RigInstance)
610 Вызывает RigLogic->CalculateAnimatedMaps(RigInstance)
```

<a id="sym-94355"></a>

## FAnimNode_RigLogic::UpdateJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 613 · function

```
void FAnimNode_RigLogic::UpdateJoints(FPoseContext & OutputContext)
```

AST с фрагментами · строки 613–637

```
615 Ветка препроцессора — #if STATS
616   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
617   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_UpdateJoints)
619 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
620   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::UpdateJoints")
623 Объявляет — const uint16 LOD = RigInstance->GetLOD();
624 Объявляет — TArrayView<const float> DeltaJointValues = RigInstance->GetJointOutputs();
625 Объявляет — TArrayView<const float> NeutralJointValues = LocalRigRuntimeContext->RigLogic->GetNeutralJointValues();
626 Объявляет — const float* N = NeutralJointValues.GetData();
627 Объявляет — const float* D = DeltaJointValues.GetData();
628 Объявляет — const auto& JointsMapDNAIndicesToCompactPoseBoneIndices = LocalJointMappingsPerLOD[LOD].JointsMapDNAIndicesToCompactPoseBoneIndices;
629 Перебор — for (const FJointCompactPoseBoneMapping& Mapping : JointsMapDNAIndicesToCompactPoseBoneIndices)
631   Объявляет — const uint16 AttrIndex = Mapping.JointIndex * ATTR_COUNT_PER_JOINT;
632   Объявляет — FTransform& CompactPose = OutputContext.Pose[Mapping.CompactPoseBoneIndex];
633   Вызывает CompactPose.SetTranslation(FVector((N[AttrIndex + 0] + D[AttrIndex + 0]), (N[AttrIndex + 1] + D[AttrIndex + 1]), (N[AttrIndex + 2] + D[AttrIndex + 2])))
634   Вызывает CompactPose.SetRotation(FQuat(N[AttrIndex + 3], N[AttrIndex + 4], N[AttrIndex + 5], N[AttrIndex + 6]) * FQuat(D[AttrIndex + 3], D[AttrIndex + 4], D[AttrIndex + 5], D[AttrIndex + 6]))
635   Вызывает CompactPose.SetScale3D(FVector((N[AttrIndex + 7] + D[AttrIndex + 7]), (N[AttrIndex + 8] + D[AttrIndex + 8]), (N[AttrIndex + 9] + D[AttrIndex + 9])))
```

<a id="sym-94356"></a>

## FAnimNode_RigLogic::UpdateBlendShapeCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 639 · function

```
void FAnimNode_RigLogic::UpdateBlendShapeCurves(FPoseContext & OutputContext)
```

AST с фрагментами · строки 639–660

```
641 Ветка препроцессора — #if STATS
642   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
643   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_UpdateBlendShapeCurves)
645 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
646   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::UpdateBlendShapeCurves")
649 Объявляет — const uint16 LOD = RigInstance->GetLOD();
650 Объявляет — TArrayView<const float> BlendShapeValues = RigInstance->GetBlendShapeOutputs();
651 Объявляет — const FDNAIndexMapping::FCachedIndexedCurve& MorphTargetCurve = LocalDNAIndexMapping->MorphTargetCurvesPerLOD[LOD];
652 Вызывает UE::Anim::FNamedValueArrayUtils::Union(OutputContext.Curve, MorphTargetCurve, [&BlendShapeValues](UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElementIndexed& InSource, UE::Anim::ENamedValueUnionFlags InFlags) { if (BlendShapeValues.IsValidIndex(InSource.Index)) { InOutResult.Value = BlendShapeValues[InSource.Index]; InOutResult.Flags |= UE::Anim::ECurveElementFlags::MorphTarget; } })
```

<a id="sym-94357"></a>

## FAnimNode_RigLogic::UpdateBlendShapeCurves::__anon369761fe0702

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 653 · function

```
FAnimNode_RigLogic::UpdateBlendShapeCurves::__anon369761fe0702(UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElementIndexed& InSource, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 653–659

```
652 Захват лямбды — [&BlendShapeValues]
654 Если (BlendShapeValues.IsValidIndex(InSource.Index))
656   Записывает в InOutResult.Value значение BlendShapeValues[InSource.Index]
657   Обновляет InOutResult.Flags операцией |= с UE::Anim::ECurveElementFlags::MorphTarget
```

<a id="sym-94358"></a>

## FAnimNode_RigLogic::UpdateAnimMapCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 662 · function

```
void FAnimNode_RigLogic::UpdateAnimMapCurves(FPoseContext & OutputContext)
```

AST с фрагментами · строки 662–683

```
664 Ветка препроцессора — #if STATS
665   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
666   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AnimNode_RigLogic_UpdateAnimMapCurves)
668 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
669   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FAnimNode_RigLogic::UpdateAnimMapCurves")
672 Объявляет — const uint16 LOD = RigInstance->GetLOD();
673 Объявляет — TArrayView<const float> AnimMapOutputs = RigInstance->GetAnimatedMapOutputs();
674 Объявляет — const FDNAIndexMapping::FCachedIndexedCurve& MaskMultiplierCurve = LocalDNAIndexMapping->MaskMultiplierCurvesPerLOD[LOD];
675 Вызывает UE::Anim::FNamedValueArrayUtils::Union(OutputContext.Curve, MaskMultiplierCurve, [&AnimMapOutputs](UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElementIndexed& InSource, UE::Anim::ENamedValueUnionFlags InFlags) { if (AnimMapOutputs.IsValidIndex(InSource.Index)) { InOutResult.Value = AnimMapOutputs[InSource.Index]; InOutResult.Flags |= UE::Anim::ECurveElementFlags::Material; } })
```

<a id="sym-94359"></a>

## FAnimNode_RigLogic::UpdateAnimMapCurves::__anon369761fe0802

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/AnimNode_RigLogic.cpp, строка 676 · function

```
FAnimNode_RigLogic::UpdateAnimMapCurves::__anon369761fe0802(UE::Anim::FCurveElement& InOutResult, const UE::Anim::FCurveElementIndexed& InSource, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 676–682

```
675 Захват лямбды — [&AnimMapOutputs]
677 Если (AnimMapOutputs.IsValidIndex(InSource.Index))
679   Записывает в InOutResult.Value значение AnimMapOutputs[InSource.Index]
680   Обновляет InOutResult.Flags операцией |= с UE::Anim::ECurveElementFlags::Material
```

<a id="sym-94360"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY(LogDNA)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-94361"></a>

## DNA_Helpers::CopyDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 43 · function

```
TSharedPtr<IDNAReader> DNA_Helpers::CopyDNA(const IDNAReader * Source)
```

AST · строки 43–50

```
45 Объявляет — TArray<uint8> MemoryBuffer;
46 Объявляет — FRigLogicMemoryStream MemoryStream(&MemoryBuffer);
47 Вызывает SaveDNAToStream(Source, EDNADataLayer::All, &MemoryStream)
48 Вызывает MemoryStream.seek(0ul)
49 Возвращает LoadDNAFromBuffer(&MemoryBuffer)
```

<a id="sym-94362"></a>

## DNA_Helpers::WriteMinimumRuntimeDNAToStream

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 55 · function

```
void DNA_Helpers::WriteMinimumRuntimeDNAToStream(const IDNAReader * Source,dna::BoundedIOStream * OutStream)
```

AST · строки 55–73

```
57 Объявляет — auto DNAReader = Source->Unwrap();
58 Объявляет — auto DNAWriter = rl4::makeScoped<dna::BinaryStreamWriter>(OutStream, FMemoryResource::Instance());
60 Вызывает DNAWriter->setFrom(DNAReader, dna::DataLayer::Definition)
62 Цикл — for (uint16 MI = DNAReader->getMeshCount(); MI > 0u; --MI)
64   Объявляет — const auto MeshIndex = static_cast<uint16>(MI - 1u);
65   Цикл — for (uint16 RI = DNAReader->getMeshRegionCount(MeshIndex); RI > 0u; --RI)
67     Объявляет — const auto RegionIndex = static_cast<uint16>(RI - 1u);
68     Вызывает DNAWriter->setMeshRegionName(MeshIndex, RegionIndex, DNAReader->getMeshRegionName(MeshIndex, RegionIndex))
72 Вызывает DNAWriter->write()
```

<a id="sym-94363"></a>

## DNA_Helpers::ReloadDNAReaderAs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 75 · function

```
TSharedPtr<IDNAReader> DNA_Helpers::ReloadDNAReaderAs(TSharedPtr<IDNAReader> InDNAReader,const FDNAConfig & DNAConfig)
```

AST · строки 75–84

```
77 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
78 Объявляет — pma::ScopedPtr<dna::MemoryStream> MemoryStream = pma::makeScoped<dna::MemoryStream>();
79 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> DNAWriter = pma::makeScoped<dna::BinaryStreamWriter>(MemoryStream.get());
80 Вызывает DNAWriter->setFrom(InDNAReader->Unwrap())
81 Вызывает DNAWriter->write()
82 Вызывает MemoryStream->seek(0)
83 Возвращает ReadDNAFromStream(MemoryStream.get(), DNAConfig)
```

<a id="sym-94364"></a>

## DNA_Helpers::AutoSelectImplicitlyLoadedLayers

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 86 · function

```
int32 DNA_Helpers::AutoSelectImplicitlyLoadedLayers(int32 Layers)
```

AST · строки 86–114

```
89 Объявляет — constexpr int32 GeometryBit = 1 << static_cast<uint8>(EDNADataLayerUIProxy::Geometry);
90 Объявляет — constexpr int32 GeometryNoBSBit = 1 << static_cast<uint8>(EDNADataLayerUIProxy::GeometryNoBlendShapes);
91 Если (Layers & GeometryNoBSBit)
93   Обновляет Layers операцией &= с ~GeometryBit
96 Объявляет — static constexpr EDNADataLayer Mapping[] = { EDNADataLayer::Descriptor, // UIProxy::Descriptor = 0 EDNADataLayer::Definition, // UIProxy::Definition = 1 EDNADataLayer::Behavior, // UIProxy::Behavior = 2 EDNADataLayer::Geometry, // UIProxy::Geometry = 3 EDNADataLayer::GeometryWithoutBlendShapes, // UIProxy::GeometryNoBlendShapes = 4 EDNADataLayer::MachineLearnedBehavior, // UIProxy::MLBehavior = 5 EDNADataLayer::RBFBehavior, // UIProxy::RBFBehavior = 6 };
105 Объявляет — int32 Result = 0;
106 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(Mapping); ++i)
108   Если (Layers & (1 << i))
110     Обновляет Result операцией |= с static_cast<int32>(Mapping[i])
113 Возвращает Result
```

<a id="sym-94365"></a>

## ResolveFloatingPointTypeForPlatform

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 118 · function

```
ERigLogicFloatingPointType ResolveFloatingPointTypeForPlatform(ERigLogicFloatingPointType InType,const ITargetPlatform * TargetPlatform)
```

AST · строки 118–132

```
120 Если (InType != ERigLogicFloatingPointType::Auto)
122   Возвращает InType
126 Объявляет — const FString PlatformGroup = TargetPlatform->GetPlatformInfo().PlatformGroupName.ToString();
127 Если (PlatformGroup == TEXT("Desktop"))
129   Возвращает ERigLogicFloatingPointType::Float
131 Возвращает ERigLogicFloatingPointType::HalfFloat
```

<a id="sym-94366"></a>

## UDNA::UDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 135 · function

```
UDNA::UDNA()
```

AST · строки 135–137

```
135 Инициализирует — : MemoryResource(FMemoryResource::SharedInstance()), RigRuntimeContext(nullptr)
136 Пустое тело функции.
```

<a id="sym-94367"></a>

## UDNA::~UDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 139 · prototype

```
UDNA::~UDNA()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-94368"></a>

## UDNA::GetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 141 · function

```
TSharedPtr<IDNAReader> UDNA::GetDNAReader()
```

AST · строки 141–145

```
143 Объявляет — UE::TReadScopeLock DNAScopeLock(DNAUpdateLock);
144 Возвращает DNAReader
```

<a id="sym-94369"></a>

## UDNA::SetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 147 · function

```
void UDNA::SetDNAReader(TSharedPtr<IDNAReader> SourceDNAReader,EDNACopyPolicy CopyPolicy,ERigLogicInitPolicy InitPolicy)
```

AST · строки 147–178

```
151 Объявляет — UE::TWriteScopeLock DNAScopeLock(DNAUpdateLock);
153 Записывает в DNAConfig.CoordinateSystem значение SourceDNAReader->GetCoordinateSystem()
154 Записывает в DNAConfig.RotationSequence значение SourceDNAReader->GetRotationSequence()
155 Записывает в DNAConfig.RotationSign значение SourceDNAReader->GetRotationSign()
156 Записывает в DNAConfig.FaceWindingOrder значение SourceDNAReader->GetFaceWindingOrder()
157 Записывает в DNAConfig.CoordinateSystemTransformPolicy значение ECoordinateSystemTransformPolicy::Transform
159 Если (CopyPolicy == EDNACopyPolicy::Copy)
161   Записывает в DNAReader значение DNA_Helpers::CopyDNA(SourceDNAReader.Get())
163 Иначе
165   Записывает в DNAReader значение SourceDNAReader
173 Если (InitPolicy == ERigLogicInitPolicy::Initialize)
175   Вызывает InvalidateRigRuntimeContext()
176   Вызывает InitializeRigRuntimeContext(DNAReader)
```

<a id="sym-94370"></a>

## UDNA::InitializeForRuntimeFrom

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 180 · function

```
void UDNA::InitializeForRuntimeFrom(UDNA * Other)
```

AST · строки 180–217

```
182 Объявляет — UE::TWriteScopeLock DNAScopeLock(DNAUpdateLock);
183 Объявляет — UE::TWriteScopeLock ContextScopeLock(RigRuntimeContextUpdateLock);
184 Объявляет — UE::TWriteScopeLock MappingScopeLock(DNAIndexMappingUpdateLock);
191 Записывает в RigRuntimeContext значение Other->GetRigRuntimeContext()
193 Записывает в DNAConfig значение Other->DNAConfig
202 Записывает в DNAReader значение RigRuntimeContext->DNAReader
206 Записывает в bKeepDNAAfterInitialization значение Other->bKeepDNAAfterInitialization
208 Записывает в bUseOptimizedCooking значение Other->bUseOptimizedCooking
211 Вызывает DNAIndexMappingContainer.Empty(1)
214 Ветка препроцессора — #if WITH_EDITORONLY_DATA
215   Записывает в AssetImportData значение nullptr
```

<a id="sym-94371"></a>

## UDNA::InvalidateRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 220 · function

```
void UDNA::InvalidateRigRuntimeContext()
```

AST · строки 220–226

```
222 Объявляет — UE::TWriteScopeLock ContextScopeLock(RigRuntimeContextUpdateLock);
223 Объявляет — UE::TWriteScopeLock MappingScopeLock(DNAIndexMappingUpdateLock);
224 Записывает в RigRuntimeContext значение nullptr
225 Вызывает DNAIndexMappingContainer.Empty(1)
```

<a id="sym-94372"></a>

## UDNA::InitializeRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 228 · function

```
void UDNA::InitializeRigRuntimeContext(TSharedPtr<IDNAReader> ReaderForRigLogic)
```

AST · строки 228–252

```
230 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
232 Если (ReaderForRigLogic.IsValid())
234   Объявляет — TSharedPtr<FRigLogic> RigLogic = MakeShared<FRigLogic>(ReaderForRigLogic.Get(), RigLogicConfiguration);
235   Объявляет — TSharedPtr<FSharedRigRuntimeContext> NewContext = MakeShared<FSharedRigRuntimeContext>(ReaderForRigLogic, RigLogic);
237   Объявляет — UE::TWriteScopeLock ContextScopeLock(RigRuntimeContextUpdateLock);
238   Записывает в RigRuntimeContext значение NewContext
240   Ветка препроцессора — #if !WITH_EDITOR
243     Если (!bKeepDNAAfterInitialization)
245       Вызывает ReaderForRigLogic->Unload(EDNADataLayer::Behavior)
246       Вызывает ReaderForRigLogic->Unload(EDNADataLayer::Geometry)
247       Вызывает ReaderForRigLogic->Unload(EDNADataLayer::MachineLearnedBehavior)
248       Вызывает ReaderForRigLogic->Unload(EDNADataLayer::RBFBehavior)
```

<a id="sym-94373"></a>

## UDNA::GetRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 254 · function

```
TSharedPtr<FSharedRigRuntimeContext> UDNA::GetRigRuntimeContext()
```

AST · строки 254–260

```
256 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
258 Объявляет — UE::TReadScopeLock ContextScopeLock(RigRuntimeContextUpdateLock);
259 Возвращает RigRuntimeContext
```

<a id="sym-94374"></a>

## UDNA::GetDNAIndexMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 262 · function

```
TSharedPtr<FDNAIndexMapping> UDNA::GetDNAIndexMapping(const USkeleton * Skeleton,const USkeletalMesh * SkeletalMesh)
```

AST · строки 262–320

```
264 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
266 Объявляет — UE::TReadScopeLock DNAScopeLock(DNAUpdateLock);
271 Объявляет — TSharedPtr<IDNAReader> RuntimeReaderSnapshot;
273 Объявляет — UE::TReadScopeLock ContextScopeLock(RigRuntimeContextUpdateLock);
274 Если (RigRuntimeContext.IsValid())
276   Записывает в RuntimeReaderSnapshot значение RigRuntimeContext->DNAReader
280 Объявляет — UE::TWriteScopeLock MappingScopeLock(DNAIndexMappingUpdateLock);
283 Объявляет — TSharedPtr<FDNAIndexMapping> DNAIndexMapping;
284 Цикл — for (auto Iterator = DNAIndexMappingContainer.CreateIterator(); Iterator; ++Iterator)
286   Если ((Iterator->Key.SkeletalMesh.IsValid()) && (Iterator->Key.Skeleton.IsValid()))
288     Если ((Iterator->Key.SkeletalMesh == SkeletalMesh) && (Iterator->Key.Skeleton == Skeleton))
290       Записывает в DNAIndexMapping значение Iterator->Value
293   Иначе
295     Вызывает Iterator.RemoveCurrent()
300 Объявляет — const FGuid SkeletonGuid = Skeleton->GetGuid();
301 Если (!DNAIndexMapping.IsValid() || (SkeletonGuid != DNAIndexMapping->SkeletonGuid))
308   Объявляет — const IDNAReader* ReaderForMapping = RuntimeReaderSnapshot.IsValid() ? RuntimeReaderSnapshot.Get() : DNAReader.Get();
309   Если (ReaderForMapping == nullptr)
311     Возвращает nullptr
314   Записывает в DNAIndexMapping значение MakeShared<FDNAIndexMapping>()
315   Вызывает DNAIndexMapping->Init(ReaderForMapping, Skeleton, SkeletalMesh)
316   Вызывает DNAIndexMappingContainer.Add({ SkeletalMesh, Skeleton }, DNAIndexMapping)
319 Возвращает DNAIndexMapping
```

<a id="sym-94375"></a>

## UDNA::RestoreLegacyUEMHCCompatibility

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 322 · function

```
void UDNA::RestoreLegacyUEMHCCompatibility()
```

AST · строки 322–443

```
324 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
328 Объявляет — UE::TWriteScopeLock DNAScopeLock(DNAUpdateLock);
340 Объявляет — const FDNAConfig SourceDNAConfig = FDNAConfig::Source(ECoordinateSystemTransformPolicy::Transform);
341 Объявляет — const FDNAConfig LegacyDNAConfig = FDNAConfig::Legacy(ECoordinateSystemTransformPolicy::Transform);
346 Объявляет — const FDNAConfig LegacyDNAConfigForRigLogic = [&] { FDNAConfig Cfg = LegacyDNAConfig; Cfg.Layers = static_cast<int32>(EDNADataLayer::RBFBehavior | EDNADataLayer::MachineLearnedBehavior); return Cfg; }();
353 Объявляет — const FCoordinateSystem CurrentCoordinateSystem = DNAReader->GetCoordinateSystem();
354 Объявляет — const ERotationSequence CurrentRotationSequence = DNAReader->GetRotationSequence();
355 Объявляет — const FRotationSign CurrentRotationSign = DNAReader->GetRotationSign();
356 Объявляет — const EFaceWindingOrder CurrentFaceWindingOrder = DNAReader->GetFaceWindingOrder();
360 Объявляет — const bool bAlreadyLegacy = (CurrentCoordinateSystem == LegacyDNAConfig.CoordinateSystem && CurrentRotationSequence == LegacyDNAConfig.RotationSequence && CurrentRotationSign == LegacyDNAConfig.RotationSign);
365 Объявляет — const bool bAlreadySource = DNAReader->IsLegacyWrapped() && (CurrentCoordinateSystem == SourceDNAConfig.CoordinateSystem && CurrentRotationSequence == SourceDNAConfig.RotationSequence && CurrentRotationSign == SourceDNAConfig.RotationSign && CurrentFaceWindingOrder == SourceDNAConfig.FaceWindingOrder);
376 Объявляет — EDNADataLayer RequiredLayers = static_cast<EDNADataLayer>(0);
377 Если (!bAlreadyLegacy)
379   Обновляет RequiredLayers операцией |= с EDNADataLayer::RBFBehavior | EDNADataLayer::MachineLearnedBehavior
381 Если (!bAlreadySource)
383   Обновляет RequiredLayers операцией |= с EDNADataLayer::All
387 Объявляет — pma::ScopedPtr<dna::MemoryStream> MemoryStream;
388 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> DNAWriter;
389 Объявляет — auto EnsureSerialized = [&] { if (!MemoryStream) { MemoryStream = pma::makeScoped<dna::MemoryStream>(); DNAWriter = pma::makeScoped<dna::BinaryStreamWriter>(MemoryStream.get()); DNAWriter->setFrom(DNAReader->Unwrap(), CalculateDNADataLayerBitmask(RequiredLayers)); DNAWriter->write(); } MemoryStream->seek(0); };
404 Объявляет — TSharedPtr<IDNAReader> LegacyReader;
405 Если (bAlreadyLegacy)
407   Записывает в LegacyReader значение DNAReader
409 Иначе
411   Вызывает EnsureSerialized()
412   Записывает в LegacyReader значение ReadDNAFromStream(MemoryStream.get(), LegacyDNAConfigForRigLogic)
418 Объявляет — TSharedPtr<IDNAReader> SourceReader;
419 Если (bAlreadySource)
421   Записывает в SourceReader значение DNAReader
423 Иначе
425   Вызывает EnsureSerialized()
426   Записывает в SourceReader значение ReadDNAFromStream(MemoryStream.get(), SourceDNAConfig)
429 Вызывает InvalidateRigRuntimeContext()
430 Вызывает InitializeRigRuntimeContext(LegacyReader)
436 Записывает в DNAConfig.CoordinateSystemTransformPolicy значение LegacyDNAConfig.CoordinateSystemTransformPolicy
437 Записывает в DNAConfig.CoordinateSystem значение LegacyDNAConfig.CoordinateSystem
438 Записывает в DNAConfig.RotationSign значение LegacyDNAConfig.RotationSign
439 Записывает в DNAConfig.RotationSequence значение LegacyDNAConfig.RotationSequence
440 Записывает в DNAConfig.FaceWindingOrder значение LegacyDNAConfig.FaceWindingOrder
442 Записывает в DNAReader значение SourceReader
```

<a id="sym-94376"></a>

## UDNA::RestoreLegacyUEMHCCompatibility::__anon52b6f8970102

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 347 · function

```
UDNA::RestoreLegacyUEMHCCompatibility::__anon52b6f8970102
```

Лямбда AST · строки 347–351

```
346 Захват лямбды — [&]
348 Объявляет — FDNAConfig Cfg = LegacyDNAConfig;
349 Записывает в Cfg.Layers значение static_cast<int32>(EDNADataLayer::RBFBehavior | EDNADataLayer::MachineLearnedBehavior)
350 Возвращает Cfg
```

<a id="sym-94377"></a>

## UDNA::RestoreLegacyUEMHCCompatibility::__anon52b6f8970202

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 390 · function

```
UDNA::RestoreLegacyUEMHCCompatibility::__anon52b6f8970202
```

Лямбда AST · строки 390–399

```
389 Захват лямбды — [&]
391 Если (!MemoryStream)
393   Записывает в MemoryStream значение pma::makeScoped<dna::MemoryStream>()
394   Записывает в DNAWriter значение pma::makeScoped<dna::BinaryStreamWriter>(MemoryStream.get())
395   Вызывает DNAWriter->setFrom(DNAReader->Unwrap(), CalculateDNADataLayerBitmask(RequiredLayers))
396   Вызывает DNAWriter->write()
398 Вызывает MemoryStream->seek(0)
```

<a id="sym-94378"></a>

## UDNA::Init

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 445 · function

```
bool UDNA::Init(const FString & DNAFilename)
```

Возвращает результат Init с аргументами DNAFilename, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает Init(DNAFilename, {})
```

<a id="sym-94379"></a>

## UDNA::Init

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 450 · function

```
bool UDNA::Init(const FString & DNAFilename,const FDNAConfig & InDNAConfig)
```

AST · строки 450–493

```
452 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
454 Если (!rl4::Status::isOk())
456   Вызывает UE_LOGF(LogDNA, Warning, "%ls", ANSI_TO_TCHAR(rl4::Status::get().message))
459 Ветка препроцессора — #if WITH_EDITORONLY_DATA
460   Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
461   Объявляет — TArray<FAssetImportInfo::FSourceFile> SourceFiles = { FAssetImportInfo::FSourceFile(DNAFilename) };
462   Вызывает AssetImportData->SetSourceFiles(MoveTemp(SourceFiles))
465 Если (!FPaths::FileExists(DNAFilename))
467   Вызывает UE_LOGF(LogDNA, Error, "DNA file %ls doesn't exist!", *DNAFilename)
468   Возвращает false
472 Объявляет — TArray<uint8> TempFileBuffer;
474 Если (!FFileHelper::LoadFileToArray(TempFileBuffer, *DNAFilename))
476   Вызывает UE_LOGF(LogDNA, Error, "Couldn't read DNA file %ls!", *DNAFilename)
477   Возвращает false
480 Объявляет — UE::TWriteScopeLock DNAScopeLock(DNAUpdateLock);
482 Записывает в DNAConfig значение InDNAConfig
483 Записывает в DNAReader значение LoadDNAFromBuffer(&TempFileBuffer, DNAConfig)
484 Если (!DNAReader.IsValid())
486   Возвращает false
489 Вызывает InvalidateRigRuntimeContext()
490 Вызывает InitializeRigRuntimeContext(DNAReader)
492 Возвращает true
```

<a id="sym-94380"></a>

## UDNA::Serialize

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 495 · function

```
void UDNA::Serialize(FArchive & Ar)
```

AST · строки 495–705

```
497 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
499 Вызывает Super::Serialize(Ar)
501 Вызывает Ar.UsingCustomVersion(FDNAAssetCustomVersion::GUID)
504 Если (HasAnyFlags(RF_ClassDefaultObject))
506   Завершает вызов без значения
509 Объявляет — UE::TWriteScopeLock DNAScopeLock(DNAUpdateLock);
511 Если (Ar.CustomVer(FDNAAssetCustomVersion::GUID) >= FDNAAssetCustomVersion::BeforeCustomVersionWasAdded)
513   Если (Ar.IsLoading())
515     Если (Ar.CustomVer(FDNAAssetCustomVersion::GUID) == FDNAAssetCustomVersion::BeforeCustomVersionWasAdded)
518       Объявляет — FArchiveMemoryStream BehaviorStream(&Ar);
519       Объявляет — const EDNADataLayer BehaviorLayers = ( EDNADataLayer::Behavior | EDNADataLayer::MachineLearnedBehavior | EDNADataLayer::RBFBehavior );
524       Записывает в DNAConfig значение FDNAConfig::Legacy()
525       Записывает в DNAConfig.Layers значение static_cast<int32>(BehaviorLayers)
526       Объявляет — TSharedPtr<IDNAReader> BehaviorReader = LoadDNAFromStream(&BehaviorStream, DNAConfig);
529       Объявляет — FArchiveMemoryStream GeometryStream(&Ar);
530       Записывает в DNAConfig.Layers значение static_cast<int32>(EDNADataLayer::Geometry)
531       Объявляет — TSharedPtr<IDNAReader> GeometryReader = LoadDNAFromStream(&GeometryStream, DNAConfig);
533       Объявляет — pma::ScopedPtr<dna::MemoryStream> MemoryStream = pma::makeScoped<dna::MemoryStream>();
534       Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> DnaWriter = pma::makeScoped<dna::BinaryStreamWriter>(MemoryStream.get());
535       Ветка препроцессора — #if WITH_EDITORONLY_DATA
536         Вызывает DnaWriter->setFrom(GeometryReader->Unwrap(), dna::DataLayer::Geometry)
538       Вызывает DnaWriter->setFrom(BehaviorReader->Unwrap(), CalculateDNADataLayerBitmask(BehaviorLayers))
539       Вызывает DnaWriter->write()
540       Вызывает MemoryStream->seek(0)
542       Записывает в DNAConfig.CoordinateSystemTransformPolicy значение ECoordinateSystemTransformPolicy::Transform
543       Записывает в DNAConfig.Layers значение static_cast<int32>(EDNADataLayer::All)
544       Записывает в DNAReader значение LoadDNAFromStream(MemoryStream.get(), DNAConfig)
545       Вызывает InvalidateRigRuntimeContext()
546       Вызывает InitializeRigRuntimeContext(DNAReader)
548     Иначе
548       Если (bUseOptimizedCooking && Ar.IsLoadingFromCookedPackage() && (Ar.CustomVer(FDNAAssetCustomVersion::GUID) >= FDNAAssetCustomVersion::IntroduceOptimizedSerializationDuringCooking))
551         Объявляет — bool IsValid = false;
552         Операция — Ar << IsValid
553         Если (IsValid)
555           Объявляет — FArchiveMemoryStream DNAStream(&Ar);
566           Объявляет — const FDNAConfig PassThroughConfig;
567           Записывает в DNAReader значение LoadDNAFromStream(&DNAStream, PassThroughConfig)
568           Объявляет — TSharedPtr<FRigLogic> RigLogic = MakeShared<FRigLogic>(&Ar, RigLogicConfiguration);
569           Объявляет — TSharedPtr<FSharedRigRuntimeContext> NewContext = MakeShared<FSharedRigRuntimeContext>(DNAReader, RigLogic);
571           Объявляет — UE::TWriteScopeLock ContextScopeLock(RigRuntimeContextUpdateLock);
572           Записывает в RigRuntimeContext значение NewContext
576       Иначе
576         Если (Ar.CustomVer(FDNAAssetCustomVersion::GUID) <= FDNAAssetCustomVersion::GeneralizedCoordinateSystemConversion)
578           Объявляет — FArchiveMemoryStream DNAStream(&Ar);
579           Объявляет — EDNADataLayer DNALayers = ( EDNADataLayer::Behavior | EDNADataLayer::MachineLearnedBehavior | EDNADataLayer::RBFBehavior );
585           Если (!Ar.IsCooking())
587             Обновляет DNALayers операцией |= с EDNADataLayer::Geometry
590           Если (Ar.CustomVer(FDNAAssetCustomVersion::GUID) < FDNAAssetCustomVersion::GeneralizedCoordinateSystemConversion)
592             Записывает в DNAConfig значение FDNAConfig::Legacy(ECoordinateSystemTransformPolicy::Transform)
594           Записывает в DNAConfig.Layers значение static_cast<int32>(DNALayers)
595           Записывает в DNAReader значение LoadDNAFromStream(&DNAStream, DNAConfig)
597           Записывает в DNAConfig.CoordinateSystemTransformPolicy значение ECoordinateSystemTransformPolicy::Transform
600           Объявляет — const bool IsSameCoordinateSystem = (DNAReader->GetCoordinateSystem() == DNAConfig.CoordinateSystem && DNAReader->GetRotationSequence() == DNAConfig.RotationSequence && DNAReader->GetRotationSign() == DNAConfig.RotationSign && DNAReader->GetFaceWindingOrder() == DNAConfig.FaceWindingOrder);
604           Если ((Ar.CustomVer(FDNAAssetCustomVersion::GUID) >= FDNAAssetCustomVersion::GeneralizedCoordinateSystemConversion) && !IsSameCoordinateSystem)
606             Если (DNAReader->GetCoordinateSystem() == DNAConfig.CoordinateSystem)
610               Записывает в DNAConfig.CoordinateSystemTransformPolicy значение ECoordinateSystemTransformPolicy::Transform
611               Записывает в DNAReader значение DNA_Helpers::ReloadDNAReaderAs(DNAReader, DNAConfig)
613             Иначе
616               Записывает в DNAConfig значение FDNAConfig::Legacy(ECoordinateSystemTransformPolicy::Transform)
617               Записывает в DNAConfig.Layers значение static_cast<int32>(DNALayers)
618               Записывает в DNAReader значение DNA_Helpers::ReloadDNAReaderAs(DNAReader, DNAConfig)
622           Вызывает InvalidateRigRuntimeContext()
623           Вызывает InitializeRigRuntimeContext(DNAReader)
625         Иначе
627           Объявляет — FArchiveMemoryStream DNAStream(&Ar);
628           Записывает в DNAReader значение LoadDNAFromStream(&DNAStream, DNAConfig)
629           Вызывает InvalidateRigRuntimeContext()
630           Вызывает InitializeRigRuntimeContext(DNAReader)
633   Иначе
633     Если (Ar.IsSaving())
635       Если (bUseOptimizedCooking && Ar.IsCooking() && (Ar.CustomVer(FDNAAssetCustomVersion::GUID) >= FDNAAssetCustomVersion::IntroduceOptimizedSerializationDuringCooking))
638         Объявляет — bool IsValid = DNAReader.IsValid() && RigRuntimeContext->RigLogic.IsValid();
639         Операция — Ar << IsValid
640         Если (IsValid)
648           Объявляет — IDNAReader* SourceReader = DNAReader.Get();
649           Объявляет — TSharedPtr<FRigLogic> RigLogic = RigRuntimeContext->RigLogic;
650           Объявляет — TSharedPtr<IDNAReader> CookedDNA;
652           Ветка препроцессора — #if WITH_EDITOR
656             Объявляет — const int32 CookMaxLOD = DNAConfig.MaxLODPerPlatform.GetDefault();
657             Объявляет — const int32 CookMinLOD = DNAConfig.MinLODPerPlatform.GetDefault();
658             Объявляет — const ERigLogicCalculationType CookCalcType = static_cast<ERigLogicCalculationType>(RigLogicConfiguration.CalculationTypePerPlatform.GetDefault());
659             Объявляет — const ERigLogicFloatingPointType CookFPType = static_cast<ERigLogicFloatingPointType>(RigLogicConfiguration.FloatingPointTypePerPlatform.GetDefault());
667             Объявляет — const FDNAConfig& HostDNAConfig = DNAReader->GetConfig();
668             Объявляет — const FRigLogicConfiguration& HostRigLogicConfig = RigLogic->GetConfiguration();
670             Объявляет — const bool bNeedsRebuild = CookMaxLOD != HostDNAConfig.MaxLODPerPlatform.GetDefault() || CookMinLOD != HostDNAConfig.MinLODPerPlatform.GetDefault() || CookCalcType != static_cast<ERigLogicCalculationType>(HostRigLogicConfig.CalculationTypePerPlatform.GetDefault()) || CookFPType != static_cast<ERigLogicFloatingPointType>(HostRigLogicConfig.FloatingPointTypePerPlatform.GetDefault());
676             Если (bNeedsRebuild)
678               Объявляет — FDNAConfig CookTargetDNAConfig = DNAConfig;
679               Записывает в CookTargetDNAConfig.MaxLODPerPlatform значение FPerPlatformInt(CookMaxLOD)
680               Записывает в CookTargetDNAConfig.MinLODPerPlatform значение FPerPlatformInt(CookMinLOD)
682               Объявляет — FRigLogicConfiguration CookTargetRigLogicConfig = RigLogicConfiguration;
683               Записывает в CookTargetRigLogicConfig.CalculationTypePerPlatform значение FPerPlatformERigLogicCalculationType(CookCalcType)
684               Записывает в CookTargetRigLogicConfig.FloatingPointTypePerPlatform значение FPerPlatformERigLogicFloatingPointType(CookFPType)
686               Записывает в CookedDNA значение DNA_Helpers::ReloadDNAReaderAs(DNAReader, CookTargetDNAConfig)
687               Записывает в SourceReader значение CookedDNA.Get()
688               Записывает в RigLogic значение MakeShared<FRigLogic>(SourceReader, CookTargetRigLogicConfig)
692           Объявляет — FArchiveMemoryStream DNAStream(&Ar);
693           Вызывает DNA_Helpers::WriteMinimumRuntimeDNAToStream(SourceReader, &DNAStream)
694           Вызывает RigLogic->Dump(&Ar)
697       Иначе
699         Объявляет — const IDNAReader* ReaderPtr = DNAReader.IsValid() ? DNAReader.Get() : nullptr;
700         Объявляет — FArchiveMemoryStream DNAStream(&Ar);
701         Вызывает SaveDNAToStream(ReaderPtr, static_cast<EDNADataLayer>(DNAConfig.Layers), &DNAStream)
```

<a id="sym-94381"></a>

## UDNA::PreSave

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 707 · function

```
void UDNA::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 707–734

```
709 Вызывает Super::PreSave(SaveContext)
711 Ветка препроцессора — #if WITH_EDITOR
712   Если (SaveContext.IsCooking())
714     Объявляет — const ITargetPlatform* Platform = SaveContext.GetTargetPlatform();
715     Если (Platform)
717       Объявляет — const FName PlatformName = *Platform->IniPlatformName();
724       Записывает в DNAConfig.MaxLODPerPlatform.Default значение DNAConfig.MaxLODPerPlatform.GetValueForPlatform(PlatformName)
725       Записывает в DNAConfig.MinLODPerPlatform.Default значение DNAConfig.MinLODPerPlatform.GetValueForPlatform(PlatformName)
728       Записывает в RigLogicConfiguration.CalculationTypePerPlatform.Default значение RigLogicConfiguration.CalculationTypePerPlatform.GetValueForPlatform(PlatformName)
729       Записывает в RigLogicConfiguration.FloatingPointTypePerPlatform.Default значение static_cast<int32>(ResolveFloatingPointTypeForPlatform(RigLogicConfiguration.FloatingPointTypePerPlatform.GetEnumValueForPlatform(PlatformName), Platform))
730       Записывает в RigLogicConfiguration.EnableMultiThreadMLComputePerPlatform.Default значение RigLogicConfiguration.EnableMultiThreadMLComputePerPlatform.GetValueForPlatform(PlatformName)
```

<a id="sym-94382"></a>

## UDNA::PostLoad

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 736 · function

```
void UDNA::PostLoad()
```

AST · строки 736–755

```
738 Вызывает Super::PostLoad()
740 Ветка препроцессора — #if WITH_EDITOR
741   Если (!DNAReader.IsValid())
743     Завершает вызов без значения
746   Объявляет — const FDNAConfig LegacyConfig = FDNAConfig::Legacy();
747   Если (DNAConfig.CoordinateSystem == LegacyConfig.CoordinateSystem && DNAConfig.RotationSign == LegacyConfig.RotationSign && DNAConfig.RotationSequence == LegacyConfig.RotationSequence && DNAConfig.FaceWindingOrder == LegacyConfig.FaceWindingOrder)
752     Вызывает RestoreLegacyUEMHCCompatibility()
```

<a id="sym-94383"></a>

## UDNA::PostEditChangeProperty

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNA.cpp, строка 758 · function

```
void UDNA::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 758–872

```
760 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
762 Если (PropertyChangedEvent.MemberProperty == nullptr)
764   Завершает вызов без значения
767 Объявляет — const FName& MemberPropertyName = PropertyChangedEvent.MemberProperty->GetFName();
768 Объявляет — const bool bRigLogicConfigChanged = (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UDNA, RigLogicConfiguration));
769 Объявляет — const bool bDNAConfigChanged = (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UDNA, DNAConfig));
771 Если (!bRigLogicConfigChanged && !bDNAConfigChanged)
773   Завершает вызов без значения
784 Объявляет — TSet<TWeakObjectPtr<USkeletalMesh>> MeshesToRefresh;
786 Объявляет — UE::TWriteScopeLock MappingScopeLock(DNAIndexMappingUpdateLock);
787 Вызывает MeshesToRefresh.Reserve(DNAIndexMappingContainer.Num())
788 Перебор — for (const auto& KV : DNAIndexMappingContainer)
790   Если (KV.Key.SkeletalMesh.IsValid())
792     Вызывает MeshesToRefresh.Add(const_cast<USkeletalMesh*>(KV.Key.SkeletalMesh.Get()))
797 Если (bRigLogicConfigChanged)
799   Объявляет — UE::TWriteScopeLock DNAScopeLock(DNAUpdateLock);
800   Вызывает InvalidateRigRuntimeContext()
801   Вызывает InitializeRigRuntimeContext(DNAReader)
803 Иначе
803   Если (bDNAConfigChanged)
805     Записывает в DNAConfig.Layers значение DNA_Helpers::AutoSelectImplicitlyLoadedLayers(DNAConfig.Layers)
807     Объявляет — const FDNAConfig LegacyConfig = FDNAConfig::Legacy();
808     Если (DNAConfig.CoordinateSystem == LegacyConfig.CoordinateSystem && DNAConfig.RotationSign == LegacyConfig.RotationSign && DNAConfig.RotationSequence == LegacyConfig.RotationSequence && DNAConfig.FaceWindingOrder == LegacyConfig.FaceWindingOrder)
813       Вызывает RestoreLegacyUEMHCCompatibility()
815     Иначе
817       Объявляет — UE::TWriteScopeLock DNAScopeLock(DNAUpdateLock);
818       Объявляет — pma::ScopedPtr<dna::MemoryStream> MemoryStream = pma::makeScoped<dna::MemoryStream>();
819       Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> DNAWriter = pma::makeScoped<dna::BinaryStreamWriter>(MemoryStream.get());
820       Вызывает DNAWriter->setFrom(DNAReader->Unwrap())
821       Вызывает DNAWriter->write()
822       Вызывает MemoryStream->seek(0)
823       Записывает в DNAReader значение LoadDNAFromStream(MemoryStream.get(), DNAConfig)
824       Вызывает InvalidateRigRuntimeContext()
825       Вызывает InitializeRigRuntimeContext(DNAReader)
835     Объявляет — UE::TWriteScopeLock MappingScopeLock(DNAIndexMappingUpdateLock);
836     Вызывает DNAIndexMappingContainer.Empty()
846 Если (MeshesToRefresh.Num() == 0)
848   Завершает вызов без значения
851 Объявляет — FObjectCacheContextScope ObjectCacheScope;
852 Объявляет — FObjectCacheContext& ObjectCache = ObjectCacheScope.GetContext();
854 Перебор — for (const TWeakObjectPtr<USkeletalMesh>& WeakMesh : MeshesToRefresh)
856   Объявляет — USkeletalMesh* Mesh = WeakMesh.Get();
857   Если (Mesh == nullptr)
859     Переходит к следующей итерации — continue;
862   Перебор — for (ISkinnedMeshComponent* SkinnedComp : ObjectCache.GetSkinnedMeshComponents(Mesh))
864     Объявляет — IPrimitiveComponent* PrimComp = SkinnedComp != nullptr ? SkinnedComp->GetPrimitiveComponentInterface() : nullptr;
865     Объявляет — USkeletalMeshComponent* SMC = PrimComp != nullptr ? PrimComp->GetUObject<USkeletalMeshComponent>() : nullptr;
866     Если (SMC != nullptr && !SMC->IsTemplate())
868       Вызывает SMC->InitAnim(/*bForceReinit=*/true)
```

<a id="sym-94384"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY(LogDNAAsset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-94385"></a>

## DNAAsset_Helpers::CopyDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 38 · function

```
TSharedPtr<IDNAReader> DNAAsset_Helpers::CopyDNA(const IDNAReader * Source)
```

AST · строки 38–45

```
40 Объявляет — TArray<uint8> MemoryBuffer;
41 Объявляет — FRigLogicMemoryStream MemoryStream(&MemoryBuffer);
42 Вызывает SaveDNAToStream(Source, EDNADataLayer::All, &MemoryStream)
43 Вызывает MemoryStream.seek(0ul)
44 Возвращает LoadDNAFromBuffer(&MemoryBuffer)
```

<a id="sym-94386"></a>

## UDNAAsset::UDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 49 · function

```
UDNAAsset::UDNAAsset()
```

AST · строки 49–51

```
49 Инициализирует — : RigRuntimeContext{nullptr}
50 Пустое тело функции.
```

<a id="sym-94387"></a>

## UDNAAsset::~UDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 53 · prototype

```
UDNAAsset::~UDNAAsset()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-94388"></a>

## UDNAAsset::GetDnaReaderFromAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 55 · function

```
const TSharedRef<IDNAReader> UDNAAsset::GetDnaReaderFromAsset()
```

Возвращает результат DNAReader.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает DNAReader.ToSharedRef()
```

<a id="sym-94389"></a>

## UDNAAsset::GetBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 60 · function

```
TSharedPtr<IDNAReader> UDNAAsset::GetBehaviorReader()
```

AST · строки 60–64

```
62 Объявляет — UE::TReadScopeLock DNAScopeLock{DNAUpdateLock};
63 Возвращает DNAReader
```

<a id="sym-94390"></a>

## UDNAAsset::GetGeometryReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 67 · function

```
TSharedPtr<IDNAReader> UDNAAsset::GetGeometryReader()
```

AST · строки 67–71

```
69 Объявляет — UE::TReadScopeLock DNAScopeLock{DNAUpdateLock};
70 Возвращает DNAReader
```

<a id="sym-94391"></a>

## UDNAAsset::GetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 74 · function

```
TSharedPtr<IDNAReader> UDNAAsset::GetDNAReader()
```

AST · строки 74–78

```
76 Объявляет — UE::TReadScopeLock DNAScopeLock{ DNAUpdateLock };
77 Возвращает DNAReader
```

<a id="sym-94392"></a>

## UDNAAsset::SetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 80 · function

```
void UDNAAsset::SetDNAReader(TSharedPtr<IDNAReader> SourceDNAReader,EDNACopyPolicy CopyPolicy,ERigLogicInitPolicy InitPolicy)
```

AST · строки 80–103

```
82 Объявляет — UE::TWriteScopeLock DNAScopeLock{DNAUpdateLock};
84 Если (CopyPolicy == EDNACopyPolicy::Copy)
86   Записывает в DNAReader значение DNAAsset_Helpers::CopyDNA(SourceDNAReader.Get())
88 Иначе
90   Записывает в DNAReader значение SourceDNAReader
98 Если (InitPolicy == ERigLogicInitPolicy::Initialize)
100   Вызывает InvalidateRigRuntimeContext()
101   Вызывает InitializeRigRuntimeContext(DNAReader)
```

<a id="sym-94393"></a>

## UDNAAsset::SetBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 105 · function

```
void UDNAAsset::SetBehaviorReader(TSharedPtr<IDNAReader> SourceDNAReader)
```

Передаёт управление SetDNAReader с аргументами SourceDNAReader. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает SetDNAReader(SourceDNAReader)
```

<a id="sym-94394"></a>

## UDNAAsset::SetGeometryReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 110 · function

```
void UDNAAsset::SetGeometryReader(TSharedPtr<IDNAReader> SourceDNAReader)
```

Передаёт управление SetDNAReader с аргументами SourceDNAReader. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает SetDNAReader(SourceDNAReader)
```

<a id="sym-94395"></a>

## UDNAAsset::InitializeForRuntimeFrom

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 115 · function

```
void UDNAAsset::InitializeForRuntimeFrom(UDNAAsset * Other)
```

AST · строки 115–148

```
117 Объявляет — UE::TWriteScopeLock DNAScopeLock{DNAUpdateLock};
118 Объявляет — UE::TWriteScopeLock ContextScopeLock{RigRuntimeContextUpdateLock};
119 Объявляет — UE::TWriteScopeLock MappingScopeLock{DNAIndexMappingUpdateLock};
126 Записывает в RigRuntimeContext значение Other->GetRigRuntimeContext()
135 Записывает в DNAReader значение RigRuntimeContext->DNAReader
139 Записывает в bKeepDNAAfterInitialization значение Other->bKeepDNAAfterInitialization
142 Вызывает DNAIndexMappingContainer.Empty(1)
145 Ветка препроцессора — #if WITH_EDITORONLY_DATA
146   Записывает в AssetImportData значение nullptr
```

<a id="sym-94396"></a>

## UDNAAsset::InvalidateRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 150 · function

```
void UDNAAsset::InvalidateRigRuntimeContext()
```

AST · строки 150–156

```
152 Объявляет — UE::TWriteScopeLock ContextScopeLock{RigRuntimeContextUpdateLock};
153 Объявляет — UE::TWriteScopeLock MappingScopeLock(DNAIndexMappingUpdateLock);
154 Записывает в RigRuntimeContext значение nullptr
155 Вызывает DNAIndexMappingContainer.Empty(1)
```

<a id="sym-94397"></a>

## UDNAAsset::InitializeRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 158 · function

```
void UDNAAsset::InitializeRigRuntimeContext(TSharedPtr<IDNAReader> ReaderForRigLogic)
```

AST · строки 158–180

```
160 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
162 Если (ReaderForRigLogic.IsValid() && (ReaderForRigLogic->GetJointCount() != 0))
164   Объявляет — TSharedPtr<FRigLogic> RigLogic = MakeShared<FRigLogic>(ReaderForRigLogic.Get(), RigLogicConfiguration);
165   Объявляет — TSharedPtr<FSharedRigRuntimeContext> NewContext = MakeShared<FSharedRigRuntimeContext>(ReaderForRigLogic, RigLogic);
167   Объявляет — UE::TWriteScopeLock ContextScopeLock{RigRuntimeContextUpdateLock};
168   Записывает в RigRuntimeContext значение NewContext
170   Ветка препроцессора — #if !WITH_EDITOR
171     Если (!bKeepDNAAfterInitialization)
173       Вызывает ReaderForRigLogic->Unload(EDNADataLayer::Behavior)
174       Вызывает ReaderForRigLogic->Unload(EDNADataLayer::Geometry)
175       Вызывает ReaderForRigLogic->Unload(EDNADataLayer::MachineLearnedBehavior)
176       Вызывает ReaderForRigLogic->Unload(EDNADataLayer::RBFBehavior)
```

<a id="sym-94398"></a>

## UDNAAsset::GetRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 182 · function

```
TSharedPtr<FSharedRigRuntimeContext> UDNAAsset::GetRigRuntimeContext()
```

AST · строки 182–188

```
184 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
186 Объявляет — UE::TReadScopeLock ContextScopeLock{RigRuntimeContextUpdateLock};
187 Возвращает RigRuntimeContext
```

<a id="sym-94399"></a>

## UDNAAsset::GetDNAIndexMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 190 · function

```
TSharedPtr<FDNAIndexMapping> UDNAAsset::GetDNAIndexMapping(const USkeleton * Skeleton,const USkeletalMesh * SkeletalMesh)
```

AST · строки 190–248

```
192 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
194 Объявляет — UE::TReadScopeLock DNAScopeLock{DNAUpdateLock};
199 Объявляет — TSharedPtr<IDNAReader> RuntimeReaderSnapshot;
201 Объявляет — UE::TReadScopeLock ContextScopeLock(RigRuntimeContextUpdateLock);
202 Если (RigRuntimeContext.IsValid())
204   Записывает в RuntimeReaderSnapshot значение RigRuntimeContext->DNAReader
208 Объявляет — UE::TWriteScopeLock MappingScopeLock(DNAIndexMappingUpdateLock);
211 Объявляет — TSharedPtr<FDNAIndexMapping> DNAIndexMapping;
212 Цикл — for (auto Iterator = DNAIndexMappingContainer.CreateIterator(); Iterator; ++Iterator)
214   Если ((Iterator->Key.SkeletalMesh.IsValid()) && (Iterator->Key.Skeleton.IsValid()))
216     Если ((Iterator->Key.SkeletalMesh == SkeletalMesh) && (Iterator->Key.Skeleton == Skeleton))
218       Записывает в DNAIndexMapping значение Iterator->Value
221   Иначе
223     Вызывает Iterator.RemoveCurrent()
228 Объявляет — const FGuid SkeletonGuid = Skeleton->GetGuid();
229 Если (!DNAIndexMapping.IsValid() || (SkeletonGuid != DNAIndexMapping->SkeletonGuid))
236   Объявляет — const IDNAReader* ReaderForMapping = RuntimeReaderSnapshot.IsValid() ? RuntimeReaderSnapshot.Get() : DNAReader.Get();
237   Если (ReaderForMapping == nullptr)
239     Возвращает nullptr
242   Записывает в DNAIndexMapping значение MakeShared<FDNAIndexMapping>()
243   Вызывает DNAIndexMapping->Init(ReaderForMapping, Skeleton, SkeletalMesh)
244   Вызывает DNAIndexMappingContainer.Add({SkeletalMesh, Skeleton}, DNAIndexMapping)
247 Возвращает DNAIndexMapping
```

<a id="sym-94400"></a>

## UDNAAsset::RestoreLegacyUEMHCCompatibility

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 250 · function

```
void UDNAAsset::RestoreLegacyUEMHCCompatibility()
```

AST · строки 250–361

```
252 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
256 Объявляет — UE::TWriteScopeLock DNAScopeLock{DNAUpdateLock};
268 Объявляет — const FDNAConfig SourceDNAConfig = FDNAConfig::Source(ECoordinateSystemTransformPolicy::Transform);
269 Объявляет — const FDNAConfig LegacyDNAConfig = FDNAConfig::Legacy(ECoordinateSystemTransformPolicy::Transform);
274 Объявляет — const FDNAConfig LegacyDNAConfigForRigLogic = [&] { FDNAConfig Cfg = LegacyDNAConfig; Cfg.Layers = static_cast<int32>(EDNADataLayer::RBFBehavior | EDNADataLayer::MachineLearnedBehavior); return Cfg; }();
281 Объявляет — const FCoordinateSystem CurrentCoordinateSystem = DNAReader->GetCoordinateSystem();
282 Объявляет — const ERotationSequence CurrentRotationSequence = DNAReader->GetRotationSequence();
283 Объявляет — const FRotationSign CurrentRotationSign = DNAReader->GetRotationSign();
284 Объявляет — const EFaceWindingOrder CurrentFaceWindingOrder = DNAReader->GetFaceWindingOrder();
288 Объявляет — const bool bAlreadyLegacy = (CurrentCoordinateSystem == LegacyDNAConfig.CoordinateSystem && CurrentRotationSequence == LegacyDNAConfig.RotationSequence && CurrentRotationSign == LegacyDNAConfig.RotationSign);
293 Объявляет — const bool bAlreadySource = DNAReader->IsLegacyWrapped() && (CurrentCoordinateSystem == SourceDNAConfig.CoordinateSystem && CurrentRotationSequence == SourceDNAConfig.RotationSequence && CurrentRotationSign == SourceDNAConfig.RotationSign && CurrentFaceWindingOrder == SourceDNAConfig.FaceWindingOrder);
304 Объявляет — EDNADataLayer RequiredLayers = static_cast<EDNADataLayer>(0);
305 Если (!bAlreadyLegacy)
307   Обновляет RequiredLayers операцией |= с EDNADataLayer::RBFBehavior | EDNADataLayer::MachineLearnedBehavior
309 Если (!bAlreadySource)
311   Обновляет RequiredLayers операцией |= с EDNADataLayer::All
315 Объявляет — pma::ScopedPtr<dna::MemoryStream> MemoryStream;
316 Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> DNAWriter;
317 Объявляет — auto EnsureSerialized = [&] { if (!MemoryStream) { MemoryStream = pma::makeScoped<dna::MemoryStream>(); DNAWriter = pma::makeScoped<dna::BinaryStreamWriter>(MemoryStream.get()); DNAWriter->setFrom(DNAReader->Unwrap(), CalculateDNADataLayerBitmask(RequiredLayers)); DNAWriter->write(); } MemoryStream->seek(0); };
332 Объявляет — TSharedPtr<IDNAReader> LegacyReader;
333 Если (bAlreadyLegacy)
335   Записывает в LegacyReader значение DNAReader
337 Иначе
339   Вызывает EnsureSerialized()
340   Записывает в LegacyReader значение ReadDNAFromStream(MemoryStream.get(), LegacyDNAConfigForRigLogic)
346 Объявляет — TSharedPtr<IDNAReader> SourceReader;
347 Если (bAlreadySource)
349   Записывает в SourceReader значение DNAReader
351 Иначе
353   Вызывает EnsureSerialized()
354   Записывает в SourceReader значение ReadDNAFromStream(MemoryStream.get(), SourceDNAConfig)
357 Вызывает InvalidateRigRuntimeContext()
358 Вызывает InitializeRigRuntimeContext(LegacyReader)
360 Записывает в DNAReader значение SourceReader
```

<a id="sym-94401"></a>

## UDNAAsset::RestoreLegacyUEMHCCompatibility::__anon92fa9f570102

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 275 · function

```
UDNAAsset::RestoreLegacyUEMHCCompatibility::__anon92fa9f570102
```

Лямбда AST · строки 275–279

```
274 Захват лямбды — [&]
276 Объявляет — FDNAConfig Cfg = LegacyDNAConfig;
277 Записывает в Cfg.Layers значение static_cast<int32>(EDNADataLayer::RBFBehavior | EDNADataLayer::MachineLearnedBehavior)
278 Возвращает Cfg
```

<a id="sym-94402"></a>

## UDNAAsset::RestoreLegacyUEMHCCompatibility::__anon92fa9f570202

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 318 · function

```
UDNAAsset::RestoreLegacyUEMHCCompatibility::__anon92fa9f570202
```

Лямбда AST · строки 318–327

```
317 Захват лямбды — [&]
319 Если (!MemoryStream)
321   Записывает в MemoryStream значение pma::makeScoped<dna::MemoryStream>()
322   Записывает в DNAWriter значение pma::makeScoped<dna::BinaryStreamWriter>(MemoryStream.get())
323   Вызывает DNAWriter->setFrom(DNAReader->Unwrap(), CalculateDNADataLayerBitmask(RequiredLayers))
324   Вызывает DNAWriter->write()
326 Вызывает MemoryStream->seek(0)
```

<a id="sym-94403"></a>

## UDNAAsset::Init

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 363 · function

```
bool UDNAAsset::Init(const FString & DNAFilename)
```

AST · строки 363–405

```
365 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
367 Если (!rl4::Status::isOk())
369   Вызывает UE_LOGF(LogDNAAsset, Warning, "%ls", ANSI_TO_TCHAR(rl4::Status::get().message))
372 Ветка препроцессора — #if WITH_EDITORONLY_DATA
373   Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
374   Объявляет — TArray<FAssetImportInfo::FSourceFile> SourceFiles = { FAssetImportInfo::FSourceFile(DNAFilename) };
375   Вызывает AssetImportData->SetSourceFiles(MoveTemp(SourceFiles))
378 Если (!FPaths::FileExists(DNAFilename))
380   Вызывает UE_LOGF(LogDNAAsset, Error, "DNA file %ls doesn't exist!", *DNAFilename)
381   Возвращает false
385 Объявляет — TArray<uint8> TempFileBuffer;
387 Если (!FFileHelper::LoadFileToArray(TempFileBuffer, *DNAFilename))
389   Вызывает UE_LOGF(LogDNAAsset, Error, "Couldn't read DNA file %ls!", *DNAFilename)
390   Возвращает false
393 Объявляет — UE::TWriteScopeLock DNAScopeLock{DNAUpdateLock};
395 Записывает в DNAReader значение LoadDNAFromBuffer(&TempFileBuffer)
396 Если (!DNAReader.IsValid())
398   Возвращает false
401 Вызывает InvalidateRigRuntimeContext()
402 Вызывает InitializeRigRuntimeContext(DNAReader)
404 Возвращает true
```

<a id="sym-94404"></a>

## UDNAAsset::Serialize

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 407 · function

```
void UDNAAsset::Serialize(FArchive & Ar)
```

AST · строки 407–490

```
409 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
411 Вызывает Super::Serialize(Ar)
413 Вызывает Ar.UsingCustomVersion(FDNAAssetCustomVersion::GUID)
415 Объявляет — UE::TWriteScopeLock DNAScopeLock{DNAUpdateLock};
417 Если (Ar.CustomVer(FDNAAssetCustomVersion::GUID) >= FDNAAssetCustomVersion::BeforeCustomVersionWasAdded)
419   Если (Ar.IsLoading())
421     Если (Ar.CustomVer(FDNAAssetCustomVersion::GUID) == FDNAAssetCustomVersion::BeforeCustomVersionWasAdded)
424       Объявляет — FArchiveMemoryStream BehaviorStream{&Ar};
425       Объявляет — const EDNADataLayer BehaviorLayers = ( EDNADataLayer::Behavior | EDNADataLayer::MachineLearnedBehavior | EDNADataLayer::RBFBehavior );
430       Объявляет — FDNAConfig DNAConfig = FDNAConfig::Legacy();
431       Записывает в DNAConfig.Layers значение static_cast<int32>(BehaviorLayers)
432       Объявляет — TSharedPtr<IDNAReader> BehaviorReader = LoadDNAFromStream(&BehaviorStream, DNAConfig);
435       Объявляет — FArchiveMemoryStream GeometryStream{&Ar};
436       Записывает в DNAConfig.Layers значение static_cast<int32>(EDNADataLayer::Geometry)
437       Объявляет — TSharedPtr<IDNAReader> GeometryReader = LoadDNAFromStream(&GeometryStream, DNAConfig);
439       Объявляет — pma::ScopedPtr<dna::MemoryStream> MemoryStream = pma::makeScoped<dna::MemoryStream>();
440       Объявляет — pma::ScopedPtr<dna::BinaryStreamWriter> DnaWriter = pma::makeScoped<dna::BinaryStreamWriter>(MemoryStream.get());
441       Ветка препроцессора — #if WITH_EDITORONLY_DATA
442         Вызывает DnaWriter->setFrom(GeometryReader->Unwrap(), dna::DataLayer::Geometry)
444       Вызывает DnaWriter->setFrom(BehaviorReader->Unwrap(), CalculateDNADataLayerBitmask(BehaviorLayers))
445       Вызывает DnaWriter->write()
446       Вызывает MemoryStream->seek(0)
448       Записывает в DNAConfig.Layers значение static_cast<int32>(EDNADataLayer::All)
449       Записывает в DNAConfig.CoordinateSystemTransformPolicy значение ECoordinateSystemTransformPolicy::Transform
451       Записывает в DNAReader значение LoadDNAFromStream(MemoryStream.get(), DNAConfig)
453     Иначе
455       Объявляет — FArchiveMemoryStream DNAStream{&Ar};
456       Объявляет — EDNADataLayer DNALayers = ( EDNADataLayer::Behavior | EDNADataLayer::MachineLearnedBehavior | EDNADataLayer::RBFBehavior );
462       Если (!Ar.IsCooking())
464         Обновляет DNALayers операцией |= с EDNADataLayer::Geometry
467       Объявляет — FDNAConfig DNAConfig = FDNAConfig::Legacy(ECoordinateSystemTransformPolicy::Transform);
468       Записывает в DNAConfig.Layers значение static_cast<int32>(DNALayers)
469       Записывает в DNAReader значение LoadDNAFromStream(&DNAStream, DNAConfig)
471     Вызывает InvalidateRigRuntimeContext()
472     Вызывает InitializeRigRuntimeContext(DNAReader)
474   Иначе
474     Если (Ar.IsSaving())
476       Объявляет — IDNAReader* ReaderPtr = (DNAReader.IsValid() ? static_cast<IDNAReader*>(DNAReader.Get()) : nullptr);
477       Объявляет — FArchiveMemoryStream DNAStream{&Ar};
478       Объявляет — EDNADataLayer DNALayers = ( EDNADataLayer::Behavior | EDNADataLayer::MachineLearnedBehavior | EDNADataLayer::RBFBehavior );
483       Ветка препроцессора — #if WITH_EDITORONLY_DATA
485         Обновляет DNALayers операцией |= с EDNADataLayer::Geometry
487       Вызывает SaveDNAToStream(ReaderPtr, DNALayers, &DNAStream)
```

<a id="sym-94405"></a>

## UDNAAsset::PostEditChangeProperty

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAsset.cpp, строка 493 · function

```
void UDNAAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 493–509

```
495 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
497 Если (PropertyChangedEvent.MemberProperty == nullptr)
499   Завершает вызов без значения
502 Объявляет — const FName& MemberPropertyName = PropertyChangedEvent.MemberProperty->GetFName();
503 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UDNAAsset, RigLogicConfiguration))
505   Объявляет — UE::TWriteScopeLock DNAScopeLock{DNAUpdateLock};
506   Вызывает InvalidateRigRuntimeContext()
507   Вызывает InitializeRigRuntimeContext(DNAReader)
```

<a id="sym-94406"></a>

## FDNAAssetCustomVersion::FDNAAssetCustomVersion

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAAssetCustomVersion.h, строка 28 · function

```
FDNAAssetCustomVersion::FDNAAssetCustomVersion()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-94407"></a>

## CreateCurveName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 15 · function

```
FString CreateCurveName(const FString & NameToSplit,const FString & FormatString)
```

AST с фрагментами · строки 15–36

```
23 Объявляет — FString ObjectName, AttributeName;
24 Если (!NameToSplit.Split(".", &ObjectName, &AttributeName))
26   Вызывает UE_LOG(LogDNA, Warning, TEXT("CreateCurveName: DNA name '%s' is not in '<obj>.<attr>' form; control will be skipped. ") TEXT("This typically indicates a malformed raw-control or animated-map name in the DNA."), *NameToSplit)
30   Возвращает TEXT("")
32 Объявляет — FString CurveName = FormatString;
33 Записывает в CurveName значение CurveName.Replace(TEXT("<obj>"), *ObjectName)
34 Записывает в CurveName значение CurveName.Replace(TEXT("<attr>"), *AttributeName)
35 Возвращает CurveName
```

<a id="sym-94408"></a>

## __anon9861311b0111::ClassifyDriverJointAttribute

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 61 · function

```
FDriverJointAttributeMatch __anon9861311b0111::ClassifyDriverJointAttribute(const FString & RawControlName,const FReferenceSkeleton & RefSkeleton)
```

AST · строки 61–100

```
63 Объявляет — FDriverJointAttributeMatch Result;
65 Если (RawControlName.EndsWith(TEXT(".x")) || RawControlName.EndsWith(TEXT(".qx")))
67   Записывает в Result.Attr значение EDriverJointAttribute::RotationX
69 Иначе
69   Если (RawControlName.EndsWith(TEXT(".y")) || RawControlName.EndsWith(TEXT(".qy")))
71     Записывает в Result.Attr значение EDriverJointAttribute::RotationY
73   Иначе
73     Если (RawControlName.EndsWith(TEXT(".z")) || RawControlName.EndsWith(TEXT(".qz")))
75       Записывает в Result.Attr значение EDriverJointAttribute::RotationZ
77     Иначе
77       Если (RawControlName.EndsWith(TEXT(".w")) || RawControlName.EndsWith(TEXT(".qw")))
79         Записывает в Result.Attr значение EDriverJointAttribute::RotationW
81       Иначе
83         Возвращает Result
86 Объявляет — int32 IndexOfLastDot = INDEX_NONE;
87 Вызывает RawControlName.FindLastChar('.', IndexOfLastDot)
88 Если (IndexOfLastDot == INDEX_NONE)
90   Записывает в Result.Attr значение EDriverJointAttribute::None
91   Возвращает Result
93 Объявляет — const FString PrefixName = RawControlName.Mid(0, IndexOfLastDot);
94 Записывает в Result.BoneIndex значение RefSkeleton.FindBoneIndex(FName(*PrefixName))
95 Если (Result.BoneIndex == INDEX_NONE)
97   Записывает в Result.Attr значение EDriverJointAttribute::None
99 Возвращает Result
```

<a id="sym-94409"></a>

## FDNAIndexMapping::MapControlCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 103 · function

```
void FDNAIndexMapping::MapControlCurves(const IDNAReader * DNAReader,const USkeleton * Skeleton)
```

AST · строки 103–144

```
105 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
107 Объявляет — const uint32 ControlCount = DNAReader->GetRawControlCount();
108 Объявляет — const FReferenceSkeleton& RefSkeleton = Skeleton->GetReferenceSkeleton();
110 Вызывает ControlAttributeCurves.Empty()
111 Вызывает ControlAttributeCurves.Reserve(ControlCount)
113 Цикл — for (uint32_t ControlIndex = 0; ControlIndex < ControlCount; ++ControlIndex)
115   Объявляет — const FString DNAControlName = DNAReader->GetRawControlName(ControlIndex);
124   Если (ClassifyDriverJointAttribute(DNAControlName, RefSkeleton).Attr != EDriverJointAttribute::None)
126     Переходит к следующей итерации — continue;
129   Объявляет — const FString AnimatedControlName = CreateCurveName(DNAControlName, TEXT("<obj>_<attr>"));
130   Если (AnimatedControlName == TEXT(""))
136     Переходит к следующей итерации — continue;
138   Вызывает ControlAttributeCurves.Add(*AnimatedControlName, ControlIndex)
143 Вызывает UE::Anim::FNamedValueArrayUtils::RemoveByPredicate(ControlAttributeCurves, FCachedIndexedCurve{}, [](const UE::Anim::FCurveElementIndexed&, const UE::Anim::FCurveElementIndexed&) { return true; })
```

<a id="sym-94410"></a>

## FDNAIndexMapping::MapControlCurves::__anon9861311b0202

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 143 · function

```
FDNAIndexMapping::MapControlCurves::__anon9861311b0202(const UE::Anim::FCurveElementIndexed&, const UE::Anim::FCurveElementIndexed&)
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — []
143 Возвращает true
```

<a id="sym-94411"></a>

## FDNAIndexMapping::MapMLMaskCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 146 · function

```
void FDNAIndexMapping::MapMLMaskCurves(const IDNAReader * DNAReader,const USkeleton * Skeleton)
```

AST · строки 146–178

```
148 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
150 Объявляет — const uint16 MeshCount = DNAReader->GetMeshCount();
151 Объявляет — const uint16 MappingCount = [MeshCount, DNAReader]() { uint32 Count = 0; for (uint16 MeshIndex = 0; MeshIndex < MeshCount; ++MeshIndex) { Count += DNAReader->GetMeshRegionCount(MeshIndex); } return static_cast<uint16>(Count); }();
160 Вызывает MLMaskCurves.Empty()
161 Вызывает MLMaskCurves.Reserve(MappingCount)
163 Объявляет — uint32 MLMaskIndex = 0;
164 Цикл — for (uint16 MeshIndex = 0; MeshIndex < MeshCount; ++MeshIndex)
166   Объявляет — const uint16 MeshRegionCount = DNAReader->GetMeshRegionCount(MeshIndex);
167   Цикл — for (uint16 RegionIndex = 0; RegionIndex < MeshRegionCount; ++RegionIndex, ++MLMaskIndex)
169     Объявляет — const FString& MeshRegionName = DNAReader->GetMeshRegionName(MeshIndex, RegionIndex);
170     Объявляет — const FString MaskCurveName = TEXT("CTRL_ML_") + MeshRegionName;
171     Вызывает MLMaskCurves.Add(*MaskCurveName, MLMaskIndex)
177 Вызывает UE::Anim::FNamedValueArrayUtils::RemoveByPredicate(MLMaskCurves, FCachedIndexedCurve{}, [](const UE::Anim::FCurveElementIndexed&, const UE::Anim::FCurveElementIndexed&) { return true; })
```

<a id="sym-94412"></a>

## FDNAIndexMapping::MapMLMaskCurves::__anon9861311b0302

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 152 · function

```
FDNAIndexMapping::MapMLMaskCurves::__anon9861311b0302()
```

Лямбда AST · строки 152–159

```
151 Захват лямбды — [MeshCount, DNAReader]
153 Объявляет — uint32 Count = 0;
154 Цикл — for (uint16 MeshIndex = 0; MeshIndex < MeshCount; ++MeshIndex)
156   Обновляет Count операцией += с DNAReader->GetMeshRegionCount(MeshIndex)
158 Возвращает static_cast<uint16>(Count)
```

<a id="sym-94413"></a>

## FDNAIndexMapping::MapMLMaskCurves::__anon9861311b0402

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 177 · function

```
FDNAIndexMapping::MapMLMaskCurves::__anon9861311b0402(const UE::Anim::FCurveElementIndexed&, const UE::Anim::FCurveElementIndexed&)
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — []
177 Возвращает true
```

<a id="sym-94414"></a>

## FDNAIndexMapping::MapDriverJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 180 · function

```
void FDNAIndexMapping::MapDriverJoints(const IDNAReader * DNAReader,const USkeletalMesh * SkeletalMesh)
```

AST · строки 180–233

```
182 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
184 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
185 Объявляет — const uint32 ControlCount = DNAReader->GetRawControlCount();
187 Вызывает DriverJointsToControlAttributesMap.Empty()
190 Вызывает DriverJointsToControlAttributesMap.Reserve(ControlCount / 4)
192 Цикл — for (uint32_t ControlIndex = 0; ControlIndex < ControlCount; ++ControlIndex)
194   Объявляет — const FString DriverJointAttrName = DNAReader->GetRawControlName(ControlIndex);
195   Объявляет — const FDriverJointAttributeMatch Match = ClassifyDriverJointAttribute(DriverJointAttrName, RefSkeleton);
196   Если (Match.Attr == EDriverJointAttribute::None)
201     Переходит к следующей итерации — continue;
204   Объявляет — const int32 BoneIndex = Match.BoneIndex;
205   Объявляет — int32 MappingIndex = DriverJointsToControlAttributesMap.FindLastByPredicate([BoneIndex](const FMeshPoseBoneControlAttributeMapping& Element) { return Element.MeshPoseBoneIndex.GetInt() == BoneIndex; });
209   Если (MappingIndex == INDEX_NONE)
211     Объявляет — FMeshPoseBoneControlAttributeMapping NewMapping{FMeshPoseBoneIndex{BoneIndex}, INDEX_NONE, INDEX_NONE , INDEX_NONE , INDEX_NONE, INDEX_NONE};
212     Записывает в MappingIndex значение DriverJointsToControlAttributesMap.Add(NewMapping)
215   Объявляет — FMeshPoseBoneControlAttributeMapping& Mapping = DriverJointsToControlAttributesMap[MappingIndex];
216   Записывает в Mapping.DNAJointIndex значение JointsMapDNAIndicesToMeshPoseBoneIndices.Find(Mapping.MeshPoseBoneIndex)
218   Выбор ветви — switch (Match.Attr)
220     Ветка EDriverJointAttribute::RotationX
220       Записывает в Mapping.RotationX значение ControlIndex
220       Выходит из ближайшего цикла или switch — break;
221     Ветка EDriverJointAttribute::RotationY
221       Записывает в Mapping.RotationY значение ControlIndex
221       Выходит из ближайшего цикла или switch — break;
222     Ветка EDriverJointAttribute::RotationZ
222       Записывает в Mapping.RotationZ значение ControlIndex
222       Выходит из ближайшего цикла или switch — break;
223     Ветка EDriverJointAttribute::RotationW
223       Записывает в Mapping.RotationW значение ControlIndex
223       Выходит из ближайшего цикла или switch — break;
224     Ветка default
224       Выходит из ближайшего цикла или switch — break;
229 Если (DriverJointsToControlAttributesMap.Num() == 0)
231   Вызывает DriverJointsToControlAttributesMap.Empty()
```

<a id="sym-94415"></a>

## FDNAIndexMapping::MapDriverJoints::__anon9861311b0502

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 206 · function

```
FDNAIndexMapping::MapDriverJoints::__anon9861311b0502(const FMeshPoseBoneControlAttributeMapping& Element)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [BoneIndex]
207 Возвращает Element.MeshPoseBoneIndex.GetInt() == BoneIndex
```

<a id="sym-94416"></a>

## FDNAIndexMapping::MapJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 235 · function

```
void FDNAIndexMapping::MapJoints(const IDNAReader * DNAReader,const USkeletalMesh * SkeletalMesh)
```

AST · строки 235–252

```
237 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
239 Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
240 Объявляет — const uint16 JointCount = DNAReader->GetJointCount();
241 Вызывает JointsMapDNAIndicesToMeshPoseBoneIndices.Reset(JointCount)
243 Цикл — for (uint16 JointIndex = 0; JointIndex < JointCount; ++JointIndex)
245   Объявляет — const FString JointName = DNAReader->GetJointName(JointIndex);
246   Объявляет — const FName BoneName = FName(*JointName);
247   Объявляет — const int32 BoneIndex = RefSkeleton.FindBoneIndex(BoneName);
250   Вызывает JointsMapDNAIndicesToMeshPoseBoneIndices.Add(FMeshPoseBoneIndex{ BoneIndex })
```

<a id="sym-94417"></a>

## FDNAIndexMapping::MapMorphTargets

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 254 · function

```
void FDNAIndexMapping::MapMorphTargets(const IDNAReader * DNAReader,const USkeleton * Skeleton,const USkeletalMesh * SkeletalMesh)
```

AST · строки 254–290

```
256 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
258 Объявляет — const uint16 LODCount = DNAReader->GetLODCount();
259 Объявляет — const TMap<FName, int32>& MorphTargetIndexMap = SkeletalMesh->GetMorphTargetIndexMap();
260 Объявляет — const TArray<UMorphTarget*>& MorphTargets = SkeletalMesh->GetMorphTargets();
262 Вызывает MorphTargetCurvesPerLOD.Reset(LODCount)
263 Вызывает MorphTargetCurvesPerLOD.AddDefaulted(LODCount)
265 Цикл — for (uint16 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
267   Объявляет — TArrayView<const uint16> MappingIndicesForLOD = DNAReader->GetMeshBlendShapeChannelMappingIndicesForLOD(LODIndex);
269   Вызывает MorphTargetCurvesPerLOD[LODIndex].Reserve(MappingIndicesForLOD.Num())
271   Перебор — for (uint16 MappingIndex : MappingIndicesForLOD)
273     Объявляет — const FMeshBlendShapeChannelMapping Mapping = DNAReader->GetMeshBlendShapeChannelMapping(MappingIndex);
274     Объявляет — const FString MeshName = DNAReader->GetMeshName(Mapping.MeshIndex);
275     Объявляет — const FString BlendShapeName = DNAReader->GetBlendShapeChannelName(Mapping.BlendShapeChannelIndex);
276     Объявляет — const FString MorphTargetStr = MeshName + TEXT("__") + BlendShapeName;
277     Объявляет — const FName MorphTargetName(*MorphTargetStr);
278     Объявляет — const int32* MorphTargetIndex = MorphTargetIndexMap.Find(MorphTargetName);
279     Если ((MorphTargetIndex != nullptr) && (*MorphTargetIndex != INDEX_NONE))
281       Объявляет — const UMorphTarget* MorphTarget = MorphTargets[*MorphTargetIndex];
282       Вызывает MorphTargetCurvesPerLOD[LODIndex].Add(MorphTarget->GetFName(), Mapping.BlendShapeChannelIndex)
288   Вызывает UE::Anim::FNamedValueArrayUtils::RemoveByPredicate(MorphTargetCurvesPerLOD[LODIndex], FCachedIndexedCurve{}, [](const UE::Anim::FCurveElementIndexed&, const UE::Anim::FCurveElementIndexed&) { return true; })
```

<a id="sym-94418"></a>

## FDNAIndexMapping::MapMorphTargets::__anon9861311b0602

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 288 · function

```
FDNAIndexMapping::MapMorphTargets::__anon9861311b0602(const UE::Anim::FCurveElementIndexed&, const UE::Anim::FCurveElementIndexed&)
```

Лямбда AST · строки 288–288

```
288 Захват лямбды — []
288 Возвращает true
```

<a id="sym-94419"></a>

## FDNAIndexMapping::MapMaskMultipliers

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 292 · function

```
void FDNAIndexMapping::MapMaskMultipliers(const IDNAReader * DNAReader,const USkeleton * Skeleton)
```

AST · строки 292–327

```
294 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
296 Объявляет — const uint16 LODCount = DNAReader->GetLODCount();
298 Вызывает MaskMultiplierCurvesPerLOD.Reset()
299 Вызывает MaskMultiplierCurvesPerLOD.AddDefaulted(LODCount)
301 Цикл — for (uint16 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
303   Объявляет — TArrayView<const uint16> IndicesPerLOD = DNAReader->GetAnimatedMapIndicesForLOD(LODIndex);
305   Вызывает MaskMultiplierCurvesPerLOD[LODIndex].Reserve(IndicesPerLOD.Num())
307   Перебор — for (uint16 AnimMapIndex : IndicesPerLOD)
309     Объявляет — const FString AnimatedMapName = DNAReader->GetAnimatedMapName(AnimMapIndex);
310     Объявляет — const FString MaskMultiplierNameStr = CreateCurveName(AnimatedMapName, TEXT("<obj>_<attr>"));
311     Если (MaskMultiplierNameStr == "")
317       Переходит к следующей итерации — continue;
320     Вызывает MaskMultiplierCurvesPerLOD[LODIndex].Add(*MaskMultiplierNameStr, AnimMapIndex)
325   Вызывает UE::Anim::FNamedValueArrayUtils::RemoveByPredicate(MaskMultiplierCurvesPerLOD[LODIndex], FCachedIndexedCurve{}, [](const UE::Anim::FCurveElementIndexed&, const UE::Anim::FCurveElementIndexed&) { return true; })
```

<a id="sym-94420"></a>

## FDNAIndexMapping::MapMaskMultipliers::__anon9861311b0702

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 325 · function

```
FDNAIndexMapping::MapMaskMultipliers::__anon9861311b0702(const UE::Anim::FCurveElementIndexed&, const UE::Anim::FCurveElementIndexed&)
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — []
325 Возвращает true
```

<a id="sym-94421"></a>

## FDNAIndexMapping::Init

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAIndexMapping.cpp, строка 329 · function

```
void FDNAIndexMapping::Init(const IDNAReader * DNAReader,const USkeleton * Skeleton,const USkeletalMesh * SkeletalMesh)
```

AST · строки 329–338

```
331 Записывает в SkeletonGuid значение Skeleton->GetGuid()
332 Вызывает MapControlCurves(DNAReader, Skeleton)
333 Вызывает MapMLMaskCurves(DNAReader, Skeleton)
334 Вызывает MapJoints(DNAReader, SkeletalMesh)
335 Вызывает MapDriverJoints(DNAReader, SkeletalMesh)
336 Вызывает MapMorphTargets(DNAReader, Skeleton, SkeletalMesh)
337 Вызывает MapMaskMultipliers(DNAReader, Skeleton)
```

<a id="sym-94422"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAReader.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogDNAReader)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-94423"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAToSkelMeshMap.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogDNAToSkelMeshMap)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-94424"></a>

## FDNAToSkelMeshMap::InitBaseMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAToSkelMeshMap.cpp, строка 24 · function

```
void FDNAToSkelMeshMap::InitBaseMesh(IDNAReader * InSourceDNAReader,USkeletalMesh * InTargetSkeletalMesh)
```

AST · строки 24–32

```
26 Записывает в TargetSkelMesh значение InTargetSkeletalMesh
28 Вызывает InitVertexMap(InSourceDNAReader)
```

<a id="sym-94425"></a>

## FDNAToSkelMeshMap::InitFromDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAToSkelMeshMap.cpp, строка 37 · function

```
bool FDNAToSkelMeshMap::InitFromDNAAsset(USkeletalMesh * InSkelMesh)
```

AST · строки 37–74

```
39 Ветка препроцессора — #if WITH_EDITORONLY_DATA
42   Если (UDNAAssetUserData* DNAAssetUserData = InSkelMesh->GetAssetUserData<UDNAAssetUserData>())
44     Если (UDNA* DNA = DNAAssetUserData->DNAAsset)
46       Вызывает InitBaseMesh(DNA->GetDNAReader().Get(), InSkelMesh)
47       Возвращает true
49     Иначе
51       Объявляет — FString PathName = GetPathNameSafe(InSkelMesh);
52       Вызывает UE_LOGF(LogDNAToSkelMeshMap, Warning, "No DNA asset is referenced on DNAAssetUserData for %ls", *PathName)
53       Возвращает false
56   Иначе
58     Если (UDNAAsset* DNAAsset = InSkelMesh->GetAssetUserData<UDNAAsset>())
60       Вызывает InitBaseMesh(DNAAsset->GetDNAReader().Get(), InSkelMesh)
61       Возвращает true
63     Иначе
65       Объявляет — FString PathName = GetPathNameSafe(InSkelMesh);
66       Вызывает UE_LOGF(LogDNAToSkelMeshMap, Warning, "Could not find DNAAsset user data for %ls", *PathName)
67       Возвращает false
71   Ветка препроцессора — #else
72     Возвращает false
```

<a id="sym-94426"></a>

## FDNAToSkelMeshMap::InitVertexMap

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAToSkelMeshMap.cpp, строка 78 · function

```
void FDNAToSkelMeshMap::InitVertexMap(IDNAReader * InDNAReader)
```

AST · строки 78–212

```
80 Объявляет — double StartTime = FPlatformTime::Seconds();
82 Вызывает ImportVtxToDNAMeshIndex.Empty()
83 Вызывает ImportVtxToDNAVtxIndex.Empty()
85 Объявляет — FSkeletalMeshModel* ImportedModel = TargetSkelMesh->GetImportedModel();
86 Объявляет — int32 NumEngineLods = ImportedModel->LODModels.Num();
87 Вызывает ImportVtxToDNAMeshIndex.AddZeroed(NumEngineLods)
88 Вызывает ImportVtxToDNAVtxIndex.AddZeroed(NumEngineLods)
89 Цикл — for (int32 i = 0; i < NumEngineLods; i++)
91   Объявляет — FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[i];
92   Вызывает ImportVtxToDNAMeshIndex[i].AddZeroed(LODModel.MeshToImportVertexMap.Num())
93   Вызывает ImportVtxToDNAVtxIndex[i].AddZeroed(LODModel.MeshToImportVertexMap.Num())
96 Объявляет — TArray<TArray<int32>> MeshStartIndices;
97 Объявляет — TArray<int32> TotalVertices;
98 Объявляет — uint16 NumLODs = InDNAReader->GetLODCount();
99 Вызывает MeshStartIndices.AddZeroed(NumLODs)
100 Вызывает TotalVertices.AddZeroed(NumLODs)
101 Вызывает ImportDNAVtxToUEVtxIndex.AddZeroed(NumLODs)
103 Объявляет — uint16 TotalMeshCount = InDNAReader->GetMeshCount();
104 Цикл — for (uint16 LODIndex = 0; LODIndex < NumLODs; LODIndex++)
106   Объявляет — const TArrayView<const uint16> LODMeshIndices = InDNAReader->GetMeshIndicesForLOD(LODIndex);
108   Вызывает ImportDNAVtxToUEVtxIndex[LODIndex].AddZeroed(TotalMeshCount)
110   Цикл — for (size_t MeshIndex = 0; MeshIndex < LODMeshIndices.Num(); MeshIndex++)
112     Вызывает MeshStartIndices[LODIndex].Add(TotalVertices[LODIndex])
114     Объявляет — const int32 VertexCount = InDNAReader->GetVertexPositionCount(LODMeshIndices[MeshIndex]);
115     Обновляет TotalVertices[LODIndex] операцией += с VertexCount
116     Вызывает ImportDNAVtxToUEVtxIndex[LODIndex][LODMeshIndices[MeshIndex]].Init(INDEX_NONE, VertexCount)
118   Вызывает MeshStartIndices[LODIndex].Add(TotalVertices[LODIndex])
121 Объявляет — int32 ImportedVertexCount = 0;
122 Цикл — for (int32 LODIndex = 0; LODIndex < NumEngineLods && LODIndex < NumLODs; LODIndex++)
124   Объявляет — const FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[LODIndex];
125   Объявляет — const TArrayView<const uint16> LODMeshIndices = InDNAReader->GetMeshIndicesForLOD(LODIndex);
126   Объявляет — const int32 StartIndicesCount = MeshStartIndices[LODIndex].Num();
128   Объявляет — int32 LODMeshVtxCount = LODModel.MeshToImportVertexMap.Num();
129   Цикл — for (int32 LODMeshVtxIndex = 0; LODMeshVtxIndex < LODMeshVtxCount; LODMeshVtxIndex++)
131     Объявляет — int32 FbxVertexIndex = LODModel.MeshToImportVertexMap[LODMeshVtxIndex];
132     Объявляет — bool bFound = false;
134     Цикл — for (int k = 1; k < StartIndicesCount; k++)
136       Если (FbxVertexIndex < MeshStartIndices[LODIndex][k])
138         Записывает в bFound значение true
139         Объявляет — int32 MeshIndex = LODMeshIndices[k - 1];
140         Записывает в ImportVtxToDNAMeshIndex[LODIndex][LODMeshVtxIndex] значение MeshIndex
141         Объявляет — const int32 DNAVertexIndex = FbxVertexIndex - MeshStartIndices[LODIndex][k - 1];
142         Записывает в ImportVtxToDNAVtxIndex[LODIndex][LODMeshVtxIndex] значение DNAVertexIndex
143         Записывает в ImportDNAVtxToUEVtxIndex[LODIndex][MeshIndex][DNAVertexIndex] значение LODMeshVtxIndex
144         Выходит из ближайшего цикла или switch — break;
148     Если (!bFound)
150       Ветка препроцессора — #ifdef DEBUG
151         Вызывает UE_LOGF(LogDNAToSkelMeshMap, Warning, "Not sorted fbx vertex found %d", FbxVertexIndex)
153       Записывает в ImportVtxToDNAMeshIndex[LODIndex][LODMeshVtxIndex] значение INDEX_NONE
154       Записывает в ImportVtxToDNAVtxIndex[LODIndex][LODMeshVtxIndex] значение INDEX_NONE
160 Вызывает OverlappingVertices.Empty(NumEngineLods)
161 Вызывает OverlappingVertices.AddZeroed(NumEngineLods)
162 Вызывает UEVertexToSectionIndices.Empty(NumEngineLods)
163 Вызывает UEVertexToSectionIndices.AddZeroed(NumEngineLods)
164 Цикл — for (int32 i = 0; i < NumEngineLods; i++)
166   Объявляет — FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[i];
168   Вызывает UEVertexToSectionIndices[i].Init(INDEX_NONE, LODModel.NumVertices)
170   Объявляет — const int32 NumSections = LODModel.Sections.Num();
171   Вызывает OverlappingVertices[i].AddZeroed(NumSections)
172   Цикл — for (int32 SectionIdx = 0; SectionIdx < NumSections; SectionIdx++)
174     Объявляет — const FSkelMeshSection& Section = LODModel.Sections[SectionIdx];
175     Объявляет — const int32 NumVertices = Section.GetNumVertices();
177     Объявляет — TArray<bool> VerticesCovered;
178     Вызывает VerticesCovered.AddZeroed(NumVertices)
180     Вызывает OverlappingVertices[i][SectionIdx].AddZeroed(NumVertices)
181     Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; VertexIndex++)
183       Объявляет — const int32 VertexBufferIndex = Section.GetVertexBufferIndex() + VertexIndex;
184       Записывает в UEVertexToSectionIndices[i][VertexBufferIndex] значение SectionIdx
186       Объявляет — const int32 DNAVertexIndex = ImportVtxToDNAVtxIndex[i][VertexBufferIndex];
187       Если (DNAVertexIndex >= 0)
189         Записывает в VerticesCovered[VertexIndex] значение true
191         Если (Section.OverlappingVertices.Contains(VertexIndex))
193           Объявляет — const int32 OverlappingCount = Section.OverlappingVertices[VertexIndex].Num();
194           Цикл — for (int32 OverlappingIndex = 0; OverlappingIndex < OverlappingCount; ++OverlappingIndex)
196             Объявляет — const int32 OverlappingVertexIndex = Section.OverlappingVertices[VertexIndex][OverlappingIndex];
197             Если (!VerticesCovered[OverlappingVertexIndex])
199               Вызывает OverlappingVertices[i][SectionIdx][VertexIndex].Add(OverlappingVertexIndex)
208 Объявляет — double TimeToMap = FPlatformTime::Seconds();
209 Обновляет TimeToMap операцией -= с StartTime
211 Вызывает UE_LOGF(LogDNAToSkelMeshMap, Log, "	InitVertexMap:	%.6f", TimeToMap * 1000.0f)
```

<a id="sym-94427"></a>

## FDNAToSkelMeshMap::MapJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAToSkelMeshMap.cpp, строка 216 · function

```
void FDNAToSkelMeshMap::MapJoints(IDNAReader * InDNAReader)
```

AST · строки 216–243

```
219 Объявляет — double StartTime = FPlatformTime::Seconds();
221 Объявляет — FReferenceSkeleton* RefSkeleton = &TargetSkelMesh->GetRefSkeleton();
222 Объявляет — uint32 JointCount = InDNAReader->GetJointCount();
225 Вызывает RLJointToUEBoneIndices.Empty()
226 Вызывает RLJointToUEBoneIndices.Reserve(JointCount)
227 Цикл — for (uint32 JntIndex = 0; JntIndex < JointCount; ++JntIndex)
229   Объявляет — const FString boneNameFStr = InDNAReader->GetJointName(JntIndex);
230   Объявляет — const FName BoneName = FName{ *boneNameFStr };
231   Объявляет — const int32 BoneIndex = RefSkeleton->FindBoneIndex(BoneName);
235   Вызывает RLJointToUEBoneIndices.Add(BoneIndex)
239 Объявляет — double TimeToMap = FPlatformTime::Seconds();
240 Обновляет TimeToMap операцией -= с StartTime
242 Вызывает UE_LOGF(LogDNAToSkelMeshMap, Log, "	Map joints:	%.6f", TimeToMap * 1000.0f)
```

<a id="sym-94428"></a>

## FDNAToSkelMeshMap::MapMorphTargets

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAToSkelMeshMap.cpp, строка 245 · function

```
void FDNAToSkelMeshMap::MapMorphTargets(IDNAReader * InDNAReader)
```

AST · строки 245–289

```
247 Объявляет — double StartTime = FPlatformTime::Seconds();
249 Объявляет — uint16 MeshCount = InDNAReader->GetMeshCount();
252 Вызывает MeshBlendShapeTargets.Empty()
253 Вызывает MeshBlendShapeTargets.Init(FDNABlendShapeTarget(), TargetSkelMesh->GetMorphTargets().Num())
255 Цикл — for (int16 MeshIndex = 0; MeshIndex < MeshCount; MeshIndex++)
257   Объявляет — uint16 TargetCount = InDNAReader->GetBlendShapeTargetCount(MeshIndex);
258   Цикл — for (int16 TargetIndex = 0; TargetIndex < TargetCount; TargetIndex++)
261     Объявляет — const uint16 ChannelIndex = InDNAReader->GetBlendShapeChannelIndex(MeshIndex, TargetIndex);
262     Объявляет — const FString BlendShapeStr = InDNAReader->GetBlendShapeChannelName(ChannelIndex);
263     Объявляет — const FString MeshStr = InDNAReader->GetMeshName(MeshIndex);
264     Объявляет — const FString MorphTargetStr = MeshStr + TEXT("__") + BlendShapeStr;
265     Объявляет — const FName MorphTargetName = FName{ *MorphTargetStr };
268     Объявляет — int32 MorphTargetIndex;
269     Объявляет — UMorphTarget* MorphTarget = TargetSkelMesh->FindMorphTargetAndIndex(MorphTargetName, MorphTargetIndex);
270     Если (MorphTarget != nullptr)
273       Записывает в MeshBlendShapeTargets[MorphTargetIndex].MeshIndex значение MeshIndex
274       Записывает в MeshBlendShapeTargets[MorphTargetIndex].TargetIndex значение TargetIndex
276     Иначе
278       Ветка препроцессора — #ifdef DEBUG
279         Вызывает UE_LOGF(LogDNAToSkelMeshMap, Error, "Could not find morph target %ls (probably below threshold) Channel %d, Target %d", *MorphTargetStr, ChannelIndex, TargetIndex)
285 Объявляет — double TimeToMap = FPlatformTime::Seconds();
286 Обновляет TimeToMap операцией -= с StartTime
```

<a id="sym-94429"></a>

## CalculateDNADataLayerBitmask

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 20 · function

```
dna::DataLayer CalculateDNADataLayerBitmask(EDNADataLayer Layer)
```

AST · строки 20–28

```
22 Объявляет — dna::DataLayer mask = static_cast<dna::DataLayer>(Layer);
23 Если ((Layer & EDNADataLayer::RBFBehavior) == EDNADataLayer::RBFBehavior)
24   Записывает в mask значение mask | dna::DataLayer::JointBehaviorMetadata
25   Записывает в mask значение mask | dna::DataLayer::TwistSwingBehavior
27 Возвращает mask
```

<a id="sym-94430"></a>

## ResolveDNAConfigForHost

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 37 · function

```
FDNAConfig ResolveDNAConfigForHost(const FDNAConfig & InConfig)
```

AST · строки 37–50

```
39 Объявляет — FDNAConfig Out = InConfig;
40 Ветка препроцессора — #if WITH_EDITOR
41   Объявляет — const FName HostPlatform(FPlatformProperties::IniPlatformName());
42   Записывает в Out.MaxLODPerPlatform значение FPerPlatformInt(InConfig.MaxLODPerPlatform.GetValueForPlatform(HostPlatform))
43   Записывает в Out.MinLODPerPlatform значение FPerPlatformInt(InConfig.MinLODPerPlatform.GetValueForPlatform(HostPlatform))
44   Ветка препроцессора — #else
46     Записывает в Out.MaxLODPerPlatform значение FPerPlatformInt(InConfig.MaxLODPerPlatform.GetDefault())
47     Записывает в Out.MinLODPerPlatform значение FPerPlatformInt(InConfig.MinLODPerPlatform.GetDefault())
49 Возвращает Out
```

<a id="sym-94431"></a>

## GetDNAConfiguration

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 55 · function

```
dna::Configuration GetDNAConfiguration(const FDNAConfig & DNAConfig)
```

AST · строки 55–84

```
57 Объявляет — dna::Configuration OutConfig;
58 Записывает в OutConfig.coordinateSystemTransformPolicy значение static_cast<dna::CoordinateSystemTransformPolicy>(DNAConfig.CoordinateSystemTransformPolicy)
59 Записывает в OutConfig.coordinateSystem.x значение static_cast<dna::Direction>(DNAConfig.CoordinateSystem.XAxis)
60 Записывает в OutConfig.coordinateSystem.y значение static_cast<dna::Direction>(DNAConfig.CoordinateSystem.YAxis)
61 Записывает в OutConfig.coordinateSystem.z значение static_cast<dna::Direction>(DNAConfig.CoordinateSystem.ZAxis)
62 Записывает в OutConfig.layer значение CalculateDNADataLayerBitmask(static_cast<EDNADataLayer>(DNAConfig.Layers))
63 Если (!DNAConfig.ExactLODs.IsEmpty())
65   Вызывает DNAConfig.InternalExactLODs.Empty()
66   Вызывает DNAConfig.InternalExactLODs.Reserve(DNAConfig.ExactLODs.Num())
67   Вызывает Algo::Transform(DNAConfig.ExactLODs, DNAConfig.InternalExactLODs, [](uint8 V) { return uint16(V); })
68   Записывает в OutConfig.lods значение dna::ConstArrayView<uint16>(DNAConfig.InternalExactLODs.GetData(), DNAConfig.InternalExactLODs.Num())
70 Иначе
72   Записывает в OutConfig.maxLOD значение static_cast<std::uint16_t>(DNAConfig.MaxLODPerPlatform.GetDefault())
73   Записывает в OutConfig.minLOD значение static_cast<std::uint16_t>(DNAConfig.MinLODPerPlatform.GetDefault())
75 Объявляет — const auto ConvertRotationDir = [](ERotationDirection RotationDir) { assert(RotationDir != ERotationDirection::None); return RotationDir == ERotationDirection::Negative ? dna::RotationDirection::negative : dna::RotationDirection::positive; };
80 Записывает в OutConfig.rotationSequence значение static_cast<dna::RotationSequence>(DNAConfig.RotationSequence)
81 Записывает в OutConfig.rotationSign значение {ConvertRotationDir(DNAConfig.RotationSign.XAxis), ConvertRotationDir(DNAConfig.RotationSign.YAxis), ConvertRotationDir(DNAConfig.RotationSign.ZAxis)}
82 Записывает в OutConfig.faceWindingOrder значение static_cast<dna::FaceWindingOrder>(DNAConfig.FaceWindingOrder)
83 Возвращает OutConfig
```

<a id="sym-94432"></a>

## GetDNAConfiguration::__anona770eca80102

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 67 · function

```
GetDNAConfiguration::__anona770eca80102(uint8 V)
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает uint16(V)
```

<a id="sym-94433"></a>

## GetDNAConfiguration::__anona770eca80202

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 76 · function

```
GetDNAConfiguration::__anona770eca80202(ERotationDirection RotationDir)
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — []
77 Вызывает assert(RotationDir != ERotationDirection::None)
78 Возвращает RotationDir == ERotationDirection::Negative ? dna::RotationDirection::negative : dna::RotationDirection::positive
```

<a id="sym-94434"></a>

## LoadDNAFromStreamImpl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 87 · function

```
TSharedPtr<IDNAReader> LoadDNAFromStreamImpl(dna::BoundedIOStream * Stream,const FDNAConfig & DNAConfig)
```

AST · строки 87–114

```
93 Объявляет — const FDNAConfig ResolvedConfig = ResolveDNAConfigForHost(DNAConfig);
95 Объявляет — auto DNAStreamReader = dna::makeScoped<dna::BinaryStreamReader>(Stream, GetDNAConfiguration(ResolvedConfig), FMemoryResource::Instance());
96 Вызывает DNAStreamReader->read()
97 Если (!dna::Status::isOk())
99   Вызывает UE_LOGF(LogDNAReader, Error, "%ls", ANSI_TO_TCHAR(dna::Status::get().message))
100   Возвращает nullptr
104 Если (IsLegacyDNAAsset(DNAStreamReader.get()))
106   Объявляет — auto MigratedDNAReader = MigrateLegacyDNAAsset(Stream, GetDNAConfiguration(ResolvedConfig));
107   Если (MigratedDNAReader)
109     Записывает в DNAStreamReader значение MoveTemp(MigratedDNAReader)
113 Возвращает MakeShared<ReaderWrapper>(DNAStreamReader.release(), ResolvedConfig)
```

<a id="sym-94435"></a>

## LoadDNAFromStream

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 116 · function

```
TSharedPtr<IDNAReader> LoadDNAFromStream(dna::BoundedIOStream * Stream,const FDNAConfig & DNAConfig)
```

AST · строки 116–119

```
118 Возвращает LoadDNAFromStreamImpl<FDNAReader<dna::BinaryStreamReader>>(Stream, DNAConfig)
```

<a id="sym-94436"></a>

## ReadDNAFromStream

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 121 · function

```
TSharedPtr<IDNAReader> ReadDNAFromStream(dna::BoundedIOStream * Stream,const FDNAConfig & DNAConfig)
```

AST · строки 121–124

```
123 Возвращает LoadDNAFromStreamImpl<FLegacyDNAReader<dna::BinaryStreamReader>>(Stream, DNAConfig)
```

<a id="sym-94437"></a>

## LoadDNAFromFileImpl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 127 · function

```
TSharedPtr<IDNAReader> LoadDNAFromFileImpl(const FString & Path,const FDNAConfig & DNAConfig)
```

AST · строки 127–132

```
129 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
130 Объявляет — auto DNAFileStream = dna::makeScoped<dna::MemoryMappedFileStream>(TCHAR_TO_UTF8(*Path), dna::MemoryMappedFileStream::AccessMode::Read, FMemoryResource::Instance());
131 Возвращает LoadDNAFromStreamImpl<ReaderWrapper>(DNAFileStream.get(), DNAConfig)
```

<a id="sym-94438"></a>

## LoadDNAFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 134 · function

```
TSharedPtr<IDNAReader> LoadDNAFromFile(const FString & Path,const FDNAConfig & DNAConfig)
```

AST · строки 134–137

```
136 Возвращает LoadDNAFromFileImpl<FDNAReader<dna::BinaryStreamReader>>(Path, DNAConfig)
```

<a id="sym-94439"></a>

## LoadDNAFromBufferImpl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 140 · function

```
TSharedPtr<IDNAReader> LoadDNAFromBufferImpl(TArray<uint8> * DNABuffer,const FDNAConfig & DNAConfig)
```

AST · строки 140–145

```
142 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
143 Объявляет — FRigLogicMemoryStream DNAMemoryStream(DNABuffer);
144 Возвращает LoadDNAFromStreamImpl<ReaderWrapper>(&DNAMemoryStream, DNAConfig)
```

<a id="sym-94440"></a>

## LoadDNAFromBuffer

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 147 · function

```
TSharedPtr<IDNAReader> LoadDNAFromBuffer(TArray<uint8> * DNABuffer,const FDNAConfig & DNAConfig)
```

AST · строки 147–150

```
149 Возвращает LoadDNAFromBufferImpl<FDNAReader<dna::BinaryStreamReader>>(DNABuffer, DNAConfig)
```

<a id="sym-94441"></a>

## ReadDNAFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 152 · function

```
TSharedPtr<IDNAReader> ReadDNAFromFile(const FString & Path,const FDNAConfig & DNAConfig)
```

AST · строки 152–155

```
154 Возвращает LoadDNAFromFileImpl<FLegacyDNAReader<dna::BinaryStreamReader>>(Path, DNAConfig)
```

<a id="sym-94442"></a>

## ReadDNAFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 158 · function

```
TSharedPtr<IDNAReader> ReadDNAFromFile(const FString & Path,EDNADataLayer Layer,uint16_t MaxLOD)
```

AST · строки 158–165

```
160 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
161 Объявляет — FDNAConfig DNAConfig = FDNAConfig::Source();
162 Записывает в DNAConfig.Layers значение static_cast<int32>(Layer)
163 Записывает в DNAConfig.MaxLODPerPlatform значение FPerPlatformInt(static_cast<int32>(MaxLOD))
164 Возвращает LoadDNAFromFileImpl<FLegacyDNAReader<dna::BinaryStreamReader>>(Path, DNAConfig)
```

<a id="sym-94443"></a>

## ReadDNAFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 168 · function

```
TSharedPtr<IDNAReader> ReadDNAFromFile(const FString & Path,EDNADataLayer Layer,TArrayView<uint16_t> LODs)
```

AST · строки 168–175

```
170 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
171 Объявляет — FDNAConfig DNAConfig = FDNAConfig::Source();
172 Записывает в DNAConfig.Layers значение static_cast<int32>(Layer)
173 Записывает в DNAConfig.ExactLODs значение LODs
174 Возвращает LoadDNAFromFileImpl<FLegacyDNAReader<dna::BinaryStreamReader>>(Path, DNAConfig)
```

<a id="sym-94444"></a>

## ReadDNAFromBuffer

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 178 · function

```
TSharedPtr<IDNAReader> ReadDNAFromBuffer(TArray<uint8> * DNABuffer,EDNADataLayer Layer,uint16_t MaxLOD)
```

AST · строки 178–185

```
180 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
181 Объявляет — FDNAConfig DNAConfig = FDNAConfig::Source();
182 Записывает в DNAConfig.Layers значение static_cast<int32>(Layer)
183 Записывает в DNAConfig.MaxLODPerPlatform значение FPerPlatformInt(static_cast<int32>(MaxLOD))
184 Возвращает LoadDNAFromBufferImpl<FLegacyDNAReader<dna::BinaryStreamReader>>(DNABuffer, DNAConfig)
```

<a id="sym-94445"></a>

## ReadDNAFromBuffer

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 188 · function

```
TSharedPtr<IDNAReader> ReadDNAFromBuffer(TArray<uint8> * DNABuffer,EDNADataLayer Layer,TArrayView<uint16_t> LODs)
```

AST · строки 188–195

```
190 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
191 Объявляет — FDNAConfig DNAConfig = FDNAConfig::Source();
192 Записывает в DNAConfig.Layers значение static_cast<int32>(Layer)
193 Записывает в DNAConfig.ExactLODs значение LODs
194 Возвращает LoadDNAFromBufferImpl<FLegacyDNAReader<dna::BinaryStreamReader>>(DNABuffer, DNAConfig)
```

<a id="sym-94446"></a>

## ReadStreamFromDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 198 · function

```
TArray<uint8> ReadStreamFromDNA(const IDNAReader * Reader,EDNADataLayer Layer)
```

AST · строки 198–204

```
200 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
201 Объявляет — TArray<uint8> DNABuffer;
202 Вызывает SaveDNAToBuffer(Reader, Layer, DNABuffer)
203 Возвращает DNABuffer
```

<a id="sym-94447"></a>

## SaveDNAToStream

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 206 · function

```
void SaveDNAToStream(const IDNAReader * Reader,EDNADataLayer Layer,TNotNull<dna::BoundedIOStream * > Stream)
```

AST · строки 206–214

```
208 Объявляет — auto DNAStreamWriter = dna::makeScoped<dna::BinaryStreamWriter>(Stream, FMemoryResource::Instance());
209 Если (Reader != nullptr)
211   Вызывает DNAStreamWriter->setFrom(Reader->Unwrap(), CalculateDNADataLayerBitmask(Layer), dna::UnknownLayerPolicy::Preserve, FMemoryResource::Instance())
213 Вызывает DNAStreamWriter->write()
```

<a id="sym-94448"></a>

## SaveDNAToBuffer

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 216 · function

```
void SaveDNAToBuffer(const IDNAReader * Reader,EDNADataLayer Layer,TArray<uint8> & DNABuffer)
```

AST · строки 216–221

```
218 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
219 Объявляет — FRigLogicMemoryStream DNAMemoryStream(&DNABuffer);
220 Вызывает SaveDNAToStream(Reader, Layer, &DNAMemoryStream)
```

<a id="sym-94449"></a>

## SaveDNAToFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 223 · function

```
void SaveDNAToFile(const IDNAReader * Reader,EDNADataLayer Layer,const FString & Path)
```

AST · строки 223–228

```
225 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
226 Объявляет — auto DNAFileStream = dna::makeScoped<dna::FileStream>(TCHAR_TO_UTF8(*Path), dna::FileStream::AccessMode::Write, dna::FileStream::OpenMode::Binary, FMemoryResource::Instance());
227 Вызывает SaveDNAToStream(Reader, Layer, DNAFileStream.get())
```

<a id="sym-94450"></a>

## WriteDNAToFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 230 · function

```
void WriteDNAToFile(const IDNAReader * Reader,EDNADataLayer Layer,const FString & Path)
```

AST · строки 230–234

```
232 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
233 Вызывает SaveDNAToFile(Reader, Layer, Path)
```

<a id="sym-94451"></a>

## LoadDNAAssetFromFileImpl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 237 · function

```
TObjectPtr<class UDNAAsset> LoadDNAAssetFromFileImpl(const FString & InFilePath,UObject * InOuter,EDNADataLayer InLayer,EDNACopyPolicy CopyPolicy,ERigLogicInitPolicy InitPolicy)
```

AST · строки 237–253

```
239 Объявляет — UDNAAsset* DNAAsset = nullptr;
240 Объявляет — TArray<uint8> DNADataAsBuffer;
241 Если (FFileHelper::LoadFileToArray(DNADataAsBuffer, *InFilePath))
243   Объявляет — FDNAConfig DNAConfig;
244   Записывает в DNAConfig.Layers значение static_cast<int32>(InLayer)
245   Если (TSharedPtr<IDNAReader> DNAReader = LoadDNAFromBufferImpl<ReaderWrapper>(&DNADataAsBuffer, DNAConfig))
247     Записывает в DNAAsset значение NewObject<UDNAAsset>(InOuter)
248     Вызывает DNAAsset->SetDNAReader(DNAReader, CopyPolicy, InitPolicy)
252 Возвращает DNAAsset
```

<a id="sym-94452"></a>

## ReadDNAAssetFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 255 · function

```
TObjectPtr<class UDNA> ReadDNAAssetFromFile(const FString & InFilePath,UObject * InOuter,EDNADataLayer InLayer)
```

AST · строки 255–275

```
257 Объявляет — UDNA* DNAAsset = nullptr;
258 Если (InOuter == nullptr)
260   Записывает в InOuter значение GetTransientPackage()
263 Объявляет — TArray<uint8> DNADataAsBuffer;
264 Если (FFileHelper::LoadFileToArray(DNADataAsBuffer, *InFilePath))
266   Если (TSharedPtr<IDNAReader> DNAReader = ReadDNAFromBuffer(&DNADataAsBuffer, InLayer))
268     Записывает в DNAAsset значение NewObject<UDNA>(InOuter)
269     Вызывает DNAAsset->SetDNAReader(DNAReader, EDNACopyPolicy::Alias, ERigLogicInitPolicy::Defer)
270     Вызывает DNAAsset->RestoreLegacyUEMHCCompatibility()
274 Возвращает DNAAsset
```

<a id="sym-94453"></a>

## LoadDNAAssetFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 277 · function

```
TObjectPtr<class UDNAAsset> LoadDNAAssetFromFile(const FString & InFilePath,UObject * InOuter,EDNADataLayer InLayer)
```

AST · строки 277–280

```
279 Возвращает LoadDNAAssetFromFileImpl<FDNAReader<dna::BinaryStreamReader>>(InFilePath, InOuter, InLayer, EDNACopyPolicy::Alias, ERigLogicInitPolicy::Initialize)
```

<a id="sym-94454"></a>

## GetDNAAssetFromFile

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/DNAUtils.cpp, строка 282 · function

```
TObjectPtr<class UDNAAsset> GetDNAAssetFromFile(const FString & InFilePath,UObject * InOuter,EDNADataLayer InLayer)
```

AST · строки 282–287

```
284 Объявляет — TObjectPtr<class UDNAAsset> OutAsset = LoadDNAAssetFromFileImpl<FLegacyDNAReader<dna::BinaryStreamReader>>(InFilePath, InOuter, InLayer, EDNACopyPolicy::Alias, ERigLogicInitPolicy::Defer);
285 Вызывает OutAsset->RestoreLegacyUEMHCCompatibility()
286 Возвращает OutAsset
```

<a id="sym-94455"></a>

## Hasher::Hasher

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Hasher.h, строка 7 · function

```
Hasher::Hasher(uint32 InitialValue=0ul)
```

AST · строки 7–9

```
7 Инициализирует — : HashedValue{InitialValue}
8 Пустое тело функции.
```

<a id="sym-94456"></a>

## Hasher::GetHash

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Hasher.h, строка 10 · function

```
uint32 Hasher::GetHash() const
```

AST · строки 10–13

```
12 Возвращает HashedValue
```

<a id="sym-94457"></a>

## Hasher::Update

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Hasher.h, строка 14 · function

```
void Hasher::Update(const FString & Value)
```

AST · строки 14–18

```
16 Объявляет — const auto& Data = Value.GetCharArray();
17 Вызывает Update(reinterpret_cast<const char*>(Data.GetData()), Data.Num() * Data.GetTypeSize())
```

<a id="sym-94458"></a>

## Hasher::Update

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Hasher.h, строка 20 · function

```
void Hasher::Update(T Value)
```

AST · строки 20–23

```
22 Вызывает Update(reinterpret_cast<const char*>(&Value), sizeof(T))
```

<a id="sym-94459"></a>

## Hasher::Update

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Hasher.h, строка 25 · function

```
void Hasher::Update(TArrayView<T> Values)
```

AST · строки 25–28

```
27 Вызывает Update(reinterpret_cast<const char*>(Values.Data()), Values.Num() * Values.GetTypeSize())
```

<a id="sym-94460"></a>

## Hasher::Update

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Hasher.h, строка 30 · function

```
void Hasher::Update(const char * Bytes,size_t Length)
```

AST · строки 30–38

```
32 Объявляет — uint32 NewHash = HashedValue;
33 Цикл — for (size_t i = 0ul; i < Length; ++i)
35   Записывает в NewHash значение Bytes[i] + (NewHash << 6) + (NewHash << 16) - NewHash
37 Записывает в HashedValue значение NewHash
```

<a id="sym-94461"></a>

## ApplyRotationTransform::ExtractScaleVector

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.cpp, строка 12 · function

```
tdm::fvec3 ApplyRotationTransform::ExtractScaleVector(const tdm::fmat4 & TransformationMatrix)
```

AST · строки 12–19

```
14 Объявляет — const tdm::fmat4& M = TransformationMatrix;
15 Объявляет — const float SX = tdm::fvec3(M(0, 0), M(0, 1), M(0, 2)).length();
16 Объявляет — const float SY = tdm::fvec3(M(1, 0), M(1, 1), M(1, 2)).length();
17 Объявляет — const float SZ = tdm::fvec3(M(2, 0), M(2, 1), M(2, 2)).length();
18 Возвращает { SX, SY, SZ }
```

<a id="sym-94462"></a>

## ApplyRotationTransform::ExtractRotationMatrix

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.cpp, строка 21 · function

```
tdm::fmat3 ApplyRotationTransform::ExtractRotationMatrix(const tdm::fmat4 & TransformationMatrix)
```

AST · строки 21–27

```
23 Объявляет — const tdm::fmat4 Scale = tdm::scale(ExtractScaleVector(TransformationMatrix));
24 Объявляет — const tdm::fmat4 InverseScale = tdm::inverse(Scale);
25 Объявляет — const tdm::fmat3 R = (InverseScale * TransformationMatrix).submat<3, 3>(0, 0);
26 Возвращает R
```

<a id="sym-94463"></a>

## ApplyRotationTransform::ExtractTranslationVector

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.cpp, строка 29 · function

```
tdm::fvec3 ApplyRotationTransform::ExtractTranslationVector(const tdm::fmat4 & TransformationMatrix)
```

AST · строки 29–32

```
31 Возвращает { TransformationMatrix(3, 0), TransformationMatrix(3, 1), TransformationMatrix(3, 2) }
```

<a id="sym-94464"></a>

## ApplyRotationTransform::ExtractRotationVector

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.cpp, строка 34 · function

```
tdm::frad3 ApplyRotationTransform::ExtractRotationVector(const tdm::fmat4 & TransformationMatrix)
```

AST · строки 34–39

```
36 Объявляет — const tdm::fmat3 R = ExtractRotationMatrix(TransformationMatrix);
37 Объявляет — tdm::rot_sign Positive{ tdm::rot_dir::positive, tdm::rot_dir::positive, tdm::rot_dir::positive };
38 Возвращает tdm::impl::mat2euler<float>(R, tdm::rot_seq::xyz, Positive)
```

<a id="sym-94465"></a>

## ApplyRotationTransform::operator ()

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.cpp, строка 41 · function

```
void ApplyRotationTransform::operator ()(const dna::Reader * DNAReader,dna::Writer * DNAWriter,const tdm::fmat4 & InverseRotation)
```

AST · строки 41–121

```
45 Объявляет — const dna::RotationUnit RotationUnit = DNAReader->getRotationUnit();
46 Объявляет — const dna::RotationSequence RotationSequence = DNAReader->getRotationSequence();
47 Объявляет — const dna::RotationSign RotationSigns = DNAReader->getRotationSign();
48 Объявляет — const uint16 JointCount = DNAReader->getJointCount();
49 Объявляет — TArray<dna::Vector3> JointTranslations;
50 Объявляет — TArray<dna::Vector3> JointRotations;
51 Вызывает JointTranslations.Reserve(JointCount)
52 Вызывает JointRotations.Reserve(JointCount)
53 Цикл — for (uint16 JointIndex = 0; JointIndex < JointCount; ++JointIndex)
55   Объявляет — const uint16 ParentIndex = DNAReader->getJointParentIndex(JointIndex);
57   Если (JointIndex == ParentIndex)
59     Объявляет — const dna::Vector3 NeutralRotation = DNAReader->getNeutralJointRotation(JointIndex);
60     Объявляет — const dna::Vector3 NeutralTranslation = DNAReader->getNeutralJointTranslation(JointIndex);
61     Объявляет — const auto Angle2Rad = [RotationUnit](float A) { return (RotationUnit == dna::RotationUnit::degrees) ? tdm::frad(tdm::fdeg(A)) : tdm::frad(A); };
62     Объявляет — const auto Rad2Angle = [RotationUnit](tdm::frad R) { return (RotationUnit == dna::RotationUnit::degrees) ? tdm::fdeg(R).value : R.value; };
63     Объявляет — const auto RotationMatrix = tdm::rotate(Angle2Rad(NeutralRotation.x), Angle2Rad(NeutralRotation.y), Angle2Rad(NeutralRotation.z), RotationSequence, RotationSigns);
64     Объявляет — const tdm::fmat4 TranslationMatrix = tdm::translate(tdm::fvec3(NeutralTranslation.x, NeutralTranslation.y, NeutralTranslation.z));
65     Объявляет — const tdm::fmat4 TransformMatrix = RotationMatrix * TranslationMatrix * InverseRotation;
66     Объявляет — const tdm::fvec3 Translation = ExtractTranslationVector(TransformMatrix);
67     Объявляет — const tdm::frad3 Rotation = ExtractRotationVector(TransformMatrix);
68     Вызывает JointTranslations.Add(dna::Vector3(Translation[0], Translation[1], Translation[2]))
69     Вызывает JointRotations.Add(dna::Vector3(Rad2Angle(Rotation[0]), Rad2Angle(Rotation[1]), Rad2Angle(Rotation[2])))
71   Иначе
73     Вызывает JointTranslations.Add(DNAReader->getNeutralJointTranslation(JointIndex))
74     Вызывает JointRotations.Add(DNAReader->getNeutralJointRotation(JointIndex))
77 Вызывает DNAWriter->setNeutralJointTranslations(JointTranslations.GetData(), static_cast<uint16>(JointTranslations.Num()))
78 Вызывает DNAWriter->setNeutralJointRotations(JointRotations.GetData(), static_cast<uint16>(JointRotations.Num()))
82 Цикл — for (uint16 MeshIndex = 0; MeshIndex < DNAReader->getMeshCount(); ++MeshIndex)
84   Объявляет — const uint32 VertexCount = DNAReader->getVertexPositionCount(MeshIndex);
85   Объявляет — dna::ConstArrayView<float> XS = DNAReader->getVertexPositionXs(MeshIndex);
86   Объявляет — dna::ConstArrayView<float> YS = DNAReader->getVertexPositionYs(MeshIndex);
87   Объявляет — dna::ConstArrayView<float> ZS = DNAReader->getVertexPositionZs(MeshIndex);
88   Вызывает assert((XS.size() == YS.size()) && (YS.size() == ZS.size()))
89   Объявляет — TArray<dna::Vector3> Vertices;
90   Вызывает Vertices.Reserve(VertexCount)
91   Цикл — for (uint32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
93     Объявляет — const tdm::fvec4 Vertex{ XS[VertexIndex], YS[VertexIndex], ZS[VertexIndex], 1.0f };
94     Объявляет — const tdm::fvec4 RotatedVertex = Vertex * InverseRotation;
95     Вызывает Vertices.Add(dna::Vector3(RotatedVertex[0], RotatedVertex[1], RotatedVertex[2]))
97   Вызывает DNAWriter->setVertexPositions(MeshIndex, Vertices.GetData(), static_cast<uint32>(Vertices.Num()))
101 Цикл — for (uint16 MeshIndex = 0; MeshIndex < DNAReader->getMeshCount(); ++MeshIndex)
103   Цикл — for (uint16 BlendShapeTargetIndex = 0; BlendShapeTargetIndex < DNAReader->getBlendShapeTargetCount(MeshIndex); ++BlendShapeTargetIndex)
105     Объявляет — const uint32 DeltaCount = DNAReader->getBlendShapeTargetDeltaCount(MeshIndex, BlendShapeTargetIndex);
106     Объявляет — dna::ConstArrayView<float> XS = DNAReader->getBlendShapeTargetDeltaXs(MeshIndex, BlendShapeTargetIndex);
107     Объявляет — dna::ConstArrayView<float> YS = DNAReader->getBlendShapeTargetDeltaYs(MeshIndex, BlendShapeTargetIndex);
108     Объявляет — dna::ConstArrayView<float> ZS = DNAReader->getBlendShapeTargetDeltaZs(MeshIndex, BlendShapeTargetIndex);
109     Вызывает assert((XS.size() == YS.size()) && (YS.size() == ZS.size()))
110     Объявляет — TArray<dna::Vector3> Deltas;
111     Вызывает Deltas.Reserve(DeltaCount)
112     Цикл — for (uint32 DeltaIndex = 0; DeltaIndex < DeltaCount; ++DeltaIndex)
114       Объявляет — const tdm::fvec4 Delta{ XS[DeltaIndex], YS[DeltaIndex], ZS[DeltaIndex], 1.0f };
115       Объявляет — const tdm::fvec4 RotatedDelta = Delta * InverseRotation;
116       Вызывает Deltas.Add(dna::Vector3(RotatedDelta[0], RotatedDelta[1], RotatedDelta[2]))
118     Вызывает DNAWriter->setBlendShapeTargetDeltas(MeshIndex, BlendShapeTargetIndex, Deltas.GetData(), static_cast<uint32>(Deltas.Num()))
```

<a id="sym-94466"></a>

## ApplyRotationTransform::operator ()::__anonb65939dd0102

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.cpp, строка 61 · function

```
ApplyRotationTransform::operator ()::__anonb65939dd0102(float A)
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [RotationUnit]
61 Возвращает (RotationUnit == dna::RotationUnit::degrees) ? tdm::frad(tdm::fdeg(A)) : tdm::frad(A)
```

<a id="sym-94467"></a>

## ApplyRotationTransform::operator ()::__anonb65939dd0202

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.cpp, строка 62 · function

```
ApplyRotationTransform::operator ()::__anonb65939dd0202(tdm::frad R)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [RotationUnit]
62 Возвращает (RotationUnit == dna::RotationUnit::degrees) ? tdm::fdeg(R).value : R.value
```

<a id="sym-94468"></a>

## IsLegacyDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.cpp, строка 124 · function

```
bool IsLegacyDNAAsset(const dna::Reader * DNAReader)
```

AST · строки 124–130

```
126 Объявляет — const FString FNDB("FN");
127 Объявляет — const FString FNDB_V2("FN_MH_v2");
128 Объявляет — const FString DBName(ANSI_TO_TCHAR(DNAReader->getDBName().data()));
129 Возвращает (DBName == FNDB || DBName == FNDB_V2)
```

<a id="sym-94469"></a>

## IsLegacyDNAAssetMigratable

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.cpp, строка 132 · function

```
bool IsLegacyDNAAssetMigratable(const dna::Reader * DNAReader)
```

AST · строки 132–139

```
134 Объявляет — const dna::CoordinateSystem FNCSv1(dna::Direction::right, dna::Direction::back, dna::Direction::up);
135 Объявляет — const dna::CoordinateSystem FNCSv2(dna::Direction::left, dna::Direction::back, dna::Direction::up);
136 Объявляет — const dna::CoordinateSystem FNCSv3(dna::Direction::right, dna::Direction::up, dna::Direction::front);
137 Объявляет — const dna::CoordinateSystem CS = DNAReader->getCoordinateSystem();
138 Возвращает (CS == FNCSv1 || CS == FNCSv2 || CS == FNCSv3)
```

<a id="sym-94470"></a>

## MigrateLegacyDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.cpp, строка 143 · function

```
dna::ScopedPtr<dna::BinaryStreamReader> MigrateLegacyDNAAsset(dna::BoundedIOStream * Stream,const dna::Configuration & DNAConfig)
```

AST · строки 143–171

```
146 Вызывает Stream->seek(0)
147 Объявляет — auto OriginalDNA = dna::makeScoped<dna::BinaryStreamReader>(Stream, dna::Configuration{}, FMemoryResource::Instance());
148 Вызывает OriginalDNA->read()
150 Если (!IsLegacyDNAAssetMigratable(OriginalDNA.get()))
152   Возвращает nullptr
156 Объявляет — auto MemoryStream = dna::makeScoped<dna::MemoryStream>();
157 Объявляет — auto DNAStreamWriter = dna::makeScoped<dna::BinaryStreamWriter>(MemoryStream.get(), FMemoryResource::Instance());
158 Вызывает DNAStreamWriter->setFrom(OriginalDNA.get(), dna::DataLayer::All, dna::UnknownLayerPolicy::Preserve, FMemoryResource::Instance())
159 Объявляет — const tdm::rot_seq RotationSequence = OriginalDNA->getRotationSequence();
160 Объявляет — const tdm::rot_sign RotationSigns = OriginalDNA->getRotationSign();
161 Объявляет — const tdm::fmat4 InverseRotation = tdm::rotate(tdm::frad(tdm::fdeg(-90.0f)), tdm::frad(tdm::fdeg(0.0f)), tdm::frad(tdm::fdeg(0.0f)), RotationSequence, RotationSigns);
162 Вызывает ApplyRotationTransform()(OriginalDNA.get(), DNAStreamWriter.get(), InverseRotation)
163 Объявляет — dna::CoordinateSystem OriginalCS(dna::Direction::left, dna::Direction::up, dna::Direction::front);
164 Вызывает DNAStreamWriter->setCoordinateSystem(OriginalCS)
165 Вызывает DNAStreamWriter->write()
166 Вызывает MemoryStream->seek(0)
168 Объявляет — auto DNAReader = dna::makeScoped<dna::BinaryStreamReader>(MemoryStream.get(), DNAConfig, FMemoryResource::Instance());
169 Вызывает DNAReader->read()
170 Возвращает DNAReader
```

<a id="sym-94471"></a>

## IsLegacyDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.h, строка 6 · prototype

```
bool IsLegacyDNAAsset(const dna::Reader * DNAReader)
```

[Разбор связанной реализации](symbols-0095.md#sym-94468)

<a id="sym-94472"></a>

## MigrateLegacyDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/LegacyDNAAssetUtils.h, строка 7 · prototype

```
dna::ScopedPtr<dna::BinaryStreamReader> MigrateLegacyDNAAsset(dna::BoundedIOStream * Stream,const dna::Configuration & DNAConfig)
```

[Разбор связанной реализации](symbols-0095.md#sym-94470)

<a id="sym-94473"></a>

## FRigInstance::FRigInstanceDeleter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 10 · function

```
void FRigInstance::FRigInstanceDeleter::operator ()(rl4::RigInstance * Pointer)
```

Передаёт управление rl4::RigInstance::destroy с аргументами Pointer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 10–13

```
12 Вызывает rl4::RigInstance::destroy(Pointer)
```

<a id="sym-94474"></a>

## FRigInstance::FRigInstance

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 15 · function

```
FRigInstance::FRigInstance(FRigLogic * RigLogic)
```

AST · строки 15–19

```
15 Инициализирует — : MemoryResource{FMemoryResource::SharedInstance()}, RigInstance{rl4::RigInstance::create(RigLogic->Unwrap(), MemoryResource.Get())}
18 Пустое тело функции.
```

<a id="sym-94475"></a>

## FRigInstance::~FRigInstance

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 21 · prototype

```
FRigInstance::~FRigInstance()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-94476"></a>

## FRigInstance::GetGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 23 · function

```
uint16 FRigInstance::GetGUIControlCount() const
```

Возвращает результат RigInstance->getGUIControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает RigInstance->getGUIControlCount()
```

<a id="sym-94477"></a>

## FRigInstance::GetGUIControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 28 · function

```
float FRigInstance::GetGUIControl(uint16 Index) const
```

Возвращает результат RigInstance->getGUIControl с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает RigInstance->getGUIControl(Index)
```

<a id="sym-94478"></a>

## FRigInstance::SetGUIControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 33 · function

```
void FRigInstance::SetGUIControl(uint16 Index,float Value)
```

Передаёт управление RigInstance->setGUIControl с аргументами Index, Value. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает RigInstance->setGUIControl(Index, Value)
```

<a id="sym-94479"></a>

## FRigInstance::GetGUIControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 38 · function

```
TArrayView<float> FRigInstance::GetGUIControlValues()
```

AST · строки 38–42

```
40 Объявляет — rl4::ArrayView<float> Values = RigInstance->getGUIControlValues();
41 Возвращает TArrayView<float>{Values.data(), static_cast<int32>(Values.size())}
```

<a id="sym-94480"></a>

## FRigInstance::GetGUIControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 44 · function

```
TArrayView<const float> FRigInstance::GetGUIControlValues() const
```

AST · строки 44–48

```
46 Объявляет — rl4::ConstArrayView<float> Values = RigInstance->getGUIControlValues();
47 Возвращает TArrayView<const float>{Values.data(), static_cast<int32>(Values.size())}
```

<a id="sym-94481"></a>

## FRigInstance::GetRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 50 · function

```
uint16 FRigInstance::GetRawControlCount() const
```

Возвращает результат RigInstance->getRawControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает RigInstance->getRawControlCount()
```

<a id="sym-94482"></a>

## FRigInstance::GetRawControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 55 · function

```
float FRigInstance::GetRawControl(uint16 Index) const
```

Возвращает результат RigInstance->getRawControl с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает RigInstance->getRawControl(Index)
```

<a id="sym-94483"></a>

## FRigInstance::SetRawControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 60 · function

```
void FRigInstance::SetRawControl(uint16 Index,float Value)
```

Передаёт управление RigInstance->setRawControl с аргументами Index, Value. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает RigInstance->setRawControl(Index, Value)
```

<a id="sym-94484"></a>

## FRigInstance::GetRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 65 · function

```
TArrayView<float> FRigInstance::GetRawControlValues()
```

AST · строки 65–69

```
67 Объявляет — rl4::ArrayView<float> Values = RigInstance->getRawControlValues();
68 Возвращает TArrayView<float>{Values.data(), static_cast<int32>(Values.size())}
```

<a id="sym-94485"></a>

## FRigInstance::GetRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 71 · function

```
TArrayView<const float> FRigInstance::GetRawControlValues() const
```

AST · строки 71–75

```
73 Объявляет — rl4::ConstArrayView<float> Values = RigInstance->getRawControlValues();
74 Возвращает TArrayView<const float>{Values.data(), static_cast<int32>(Values.size())}
```

<a id="sym-94486"></a>

## FRigInstance::GetPSDControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 77 · function

```
uint16 FRigInstance::GetPSDControlCount() const
```

Возвращает результат RigInstance->getPSDControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает RigInstance->getPSDControlCount()
```

<a id="sym-94487"></a>

## FRigInstance::GetPSDControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 82 · function

```
float FRigInstance::GetPSDControl(uint16 Index) const
```

Возвращает результат RigInstance->getPSDControl с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает RigInstance->getPSDControl(Index)
```

<a id="sym-94488"></a>

## FRigInstance::GetPSDControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 87 · function

```
TArrayView<const float> FRigInstance::GetPSDControlValues() const
```

AST · строки 87–91

```
89 Объявляет — rl4::ConstArrayView<float> Values = RigInstance->getPSDControlValues();
90 Возвращает TArrayView<const float>{Values.data(), static_cast<int32>(Values.size())}
```

<a id="sym-94489"></a>

## FRigInstance::GetMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 93 · function

```
uint16 FRigInstance::GetMLControlCount() const
```

Возвращает результат RigInstance->getMLControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает RigInstance->getMLControlCount()
```

<a id="sym-94490"></a>

## FRigInstance::GetMLControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 98 · function

```
float FRigInstance::GetMLControl(uint16 Index) const
```

Возвращает результат RigInstance->getMLControl с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает RigInstance->getMLControl(Index)
```

<a id="sym-94491"></a>

## FRigInstance::GetMLControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 103 · function

```
TArrayView<const float> FRigInstance::GetMLControlValues() const
```

AST · строки 103–107

```
105 Объявляет — rl4::ConstArrayView<float> Values = RigInstance->getMLControlValues();
106 Возвращает TArrayView<const float>{Values.data(), static_cast<int32>(Values.size())}
```

<a id="sym-94492"></a>

## FRigInstance::GetMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 109 · function

```
uint16 FRigInstance::GetMLTypeCount() const
```

Возвращает результат RigInstance->getMLTypeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает RigInstance->getMLTypeCount()
```

<a id="sym-94493"></a>

## FRigInstance::GetMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 114 · function

```
uint16 FRigInstance::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

Возвращает результат RigInstance->getMLOperationSetCount с аргументами MLTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает RigInstance->getMLOperationSetCount(MLTypeIndex)
```

<a id="sym-94494"></a>

## FRigInstance::GetMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 119 · function

```
uint16 FRigInstance::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Возвращает результат RigInstance->getMLOperationCount с аргументами MLTypeIndex, MLOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает RigInstance->getMLOperationCount(MLTypeIndex, MLOperationSetIndex)
```

<a id="sym-94495"></a>

## FRigInstance::GetMLMaskValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 124 · function

```
TArrayView<float> FRigInstance::GetMLMaskValues()
```

AST · строки 124–128

```
126 Объявляет — rl4::ArrayView<float> Values = RigInstance->getMLMaskValues();
127 Возвращает TArrayView<float>{Values.data(), static_cast<int32>(Values.size())}
```

<a id="sym-94496"></a>

## FRigInstance::GetMLMaskValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 130 · function

```
TArrayView<const float> FRigInstance::GetMLMaskValues() const
```

AST · строки 130–134

```
132 Объявляет — rl4::ConstArrayView<float> Values = RigInstance->getMLMaskValues();
133 Возвращает TArrayView<const float>{Values.data(), static_cast<int32>(Values.size())}
```

<a id="sym-94497"></a>

## FRigInstance::GetRBFControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 136 · function

```
uint16 FRigInstance::GetRBFControlCount() const
```

Возвращает результат RigInstance->getRBFControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает RigInstance->getRBFControlCount()
```

<a id="sym-94498"></a>

## FRigInstance::GetRBFControl

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 141 · function

```
float FRigInstance::GetRBFControl(uint16 Index) const
```

Возвращает результат RigInstance->getRBFControl с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает RigInstance->getRBFControl(Index)
```

<a id="sym-94499"></a>

## FRigInstance::GetRBFControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 146 · function

```
TArrayView<const float> FRigInstance::GetRBFControlValues() const
```

AST · строки 146–150

```
148 Объявляет — rl4::ConstArrayView<float> Values = RigInstance->getRBFControlValues();
149 Возвращает TArrayView<const float>{Values.data(), static_cast<int32>(Values.size())}
```

<a id="sym-94500"></a>

## FRigInstance::GetJointOutputs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 152 · function

```
TArrayView<const float> FRigInstance::GetJointOutputs() const
```

AST · строки 152–156

```
154 Объявляет — rl4::ConstArrayView<float> Outputs = RigInstance->getJointOutputs();
155 Возвращает TArrayView<const float>{Outputs.data(), static_cast<int32>(Outputs.size())}
```

<a id="sym-94501"></a>

## FRigInstance::GetBlendShapeOutputs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 158 · function

```
TArrayView<const float> FRigInstance::GetBlendShapeOutputs() const
```

AST · строки 158–162

```
160 Объявляет — rl4::ConstArrayView<float> Outputs = RigInstance->getBlendShapeOutputs();
161 Возвращает TArrayView<const float>{Outputs.data(), static_cast<int32>(Outputs.size())}
```

<a id="sym-94502"></a>

## FRigInstance::GetAnimatedMapOutputs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 164 · function

```
TArrayView<const float> FRigInstance::GetAnimatedMapOutputs() const
```

AST · строки 164–168

```
166 Объявляет — rl4::ConstArrayView<float> Outputs = RigInstance->getAnimatedMapOutputs();
167 Возвращает TArrayView<const float>{Outputs.data(), static_cast<int32>(Outputs.size())}
```

<a id="sym-94503"></a>

## FRigInstance::GetLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 170 · function

```
uint16 FRigInstance::GetLOD() const
```

Возвращает результат RigInstance->getLOD без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает RigInstance->getLOD()
```

<a id="sym-94504"></a>

## FRigInstance::SetLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 175 · function

```
void FRigInstance::SetLOD(uint16 LOD)
```

Передаёт управление RigInstance->setLOD с аргументами LOD. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает RigInstance->setLOD(LOD)
```

<a id="sym-94505"></a>

## FRigInstance::Unwrap

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigInstance.cpp, строка 180 · function

```
rl4::RigInstance * FRigInstance::Unwrap() const
```

Возвращает результат RigInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает RigInstance.Get()
```

<a id="sym-94506"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 21 · prototype

```
DEFINE_STAT(STAT_RigLogic_CalculationType)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94507"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 22 · prototype

```
DEFINE_STAT(STAT_RigLogic_FloatingPointType)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94508"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 23 · prototype

```
DEFINE_STAT(STAT_RigLogic_MultiThreadMLCompute)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94509"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 24 · prototype

```
DEFINE_STAT(STAT_RigLogic_LOD)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94510"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 25 · prototype

```
DEFINE_STAT(STAT_RigLogic_RBFSolverCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94511"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 26 · prototype

```
DEFINE_STAT(STAT_RigLogic_MLOperationCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94512"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 27 · prototype

```
DEFINE_STAT(STAT_RigLogic_PSDCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94513"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 28 · prototype

```
DEFINE_STAT(STAT_RigLogic_JointCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94514"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 29 · prototype

```
DEFINE_STAT(STAT_RigLogic_JointDeltaValueCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94515"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 30 · prototype

```
DEFINE_STAT(STAT_RigLogic_BlendShapeChannelCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94516"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 31 · prototype

```
DEFINE_STAT(STAT_RigLogic_AnimatedMapCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94517"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 32 · prototype

```
DEFINE_STAT(STAT_RigLogic_MapGUIToRawControlsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94518"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 33 · prototype

```
DEFINE_STAT(STAT_RigLogic_MapRawToGUIControlsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94519"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 34 · prototype

```
DEFINE_STAT(STAT_RigLogic_CalculateRBFControlsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94520"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 35 · prototype

```
DEFINE_STAT(STAT_RigLogic_CalculateMLControlsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94521"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 36 · prototype

```
DEFINE_STAT(STAT_RigLogic_CalculatePSDControlsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94522"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 37 · prototype

```
DEFINE_STAT(STAT_RigLogic_CalculateJointsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94523"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 38 · prototype

```
DEFINE_STAT(STAT_RigLogic_CalculateBlendShapesTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94524"></a>

## DEFINE_STAT

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 39 · prototype

```
DEFINE_STAT(STAT_RigLogic_CalculateAnimatedMapsTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-94525"></a>

## IsRotationSequenceCompiledIn

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 43 · function

```
bool IsRotationSequenceCompiledIn(ERotationSequence RotationSequence)
```

AST · строки 43–67

```
45 Выбор ветви — switch (RotationSequence)
47   Ветка препроцессора — #if defined(RL_BUILD_WITH_XYZ_ROTATION_ORDER)
48     Ветка ERotationSequence::XYZ
48       Возвращает true
50   Ветка препроцессора — #if defined(RL_BUILD_WITH_XZY_ROTATION_ORDER)
51     Ветка ERotationSequence::XZY
51       Возвращает true
53   Ветка препроцессора — #if defined(RL_BUILD_WITH_YXZ_ROTATION_ORDER)
54     Ветка ERotationSequence::YXZ
54       Возвращает true
56   Ветка препроцессора — #if defined(RL_BUILD_WITH_YZX_ROTATION_ORDER)
57     Ветка ERotationSequence::YZX
57       Возвращает true
59   Ветка препроцессора — #if defined(RL_BUILD_WITH_ZXY_ROTATION_ORDER)
60     Ветка ERotationSequence::ZXY
60       Возвращает true
62   Ветка препроцессора — #if defined(RL_BUILD_WITH_ZYX_ROTATION_ORDER)
63     Ветка ERotationSequence::ZYX
63       Возвращает true
66 Возвращает false
```

<a id="sym-94526"></a>

## LexToString

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 69 · function

```
const TCHAR * LexToString(ERotationSequence RotationSequence)
```

AST · строки 69–81

```
71 Выбор ветви — switch (RotationSequence)
73   Ветка ERotationSequence::XYZ
73     Возвращает TEXT("XYZ")
74   Ветка ERotationSequence::XZY
74     Возвращает TEXT("XZY")
75   Ветка ERotationSequence::YXZ
75     Возвращает TEXT("YXZ")
76   Ветка ERotationSequence::YZX
76     Возвращает TEXT("YZX")
77   Ветка ERotationSequence::ZXY
77     Возвращает TEXT("ZXY")
78   Ветка ERotationSequence::ZYX
78     Возвращает TEXT("ZYX")
80 Возвращает TEXT("<unknown>")
```

<a id="sym-94527"></a>

## GetCompiledInRotationSequencesString

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 83 · function

```
FString GetCompiledInRotationSequencesString()
```

AST · строки 83–105

```
85 Объявляет — TArray<const TCHAR*, TInlineAllocator<6>> Compiled;
86 Ветка препроцессора — #if defined(RL_BUILD_WITH_XYZ_ROTATION_ORDER)
87   Вызывает Compiled.Add(TEXT("XYZ"))
89 Ветка препроцессора — #if defined(RL_BUILD_WITH_XZY_ROTATION_ORDER)
90   Вызывает Compiled.Add(TEXT("XZY"))
92 Ветка препроцессора — #if defined(RL_BUILD_WITH_YXZ_ROTATION_ORDER)
93   Вызывает Compiled.Add(TEXT("YXZ"))
95 Ветка препроцессора — #if defined(RL_BUILD_WITH_YZX_ROTATION_ORDER)
96   Вызывает Compiled.Add(TEXT("YZX"))
98 Ветка препроцессора — #if defined(RL_BUILD_WITH_ZXY_ROTATION_ORDER)
99   Вызывает Compiled.Add(TEXT("ZXY"))
101 Ветка препроцессора — #if defined(RL_BUILD_WITH_ZYX_ROTATION_ORDER)
102   Вызывает Compiled.Add(TEXT("ZYX"))
104 Возвращает Compiled.Num() > 0 ? FString::Join(Compiled, TEXT(", ")) : FString(TEXT("<none>"))
```

<a id="sym-94528"></a>

## FRigLogicConfiguration::PostSerialize

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 107 · function

```
void FRigLogicConfiguration::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 107–120

```
109 Если (Ar.IsLoading())
111   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Migrate old plain enum to per-platform if the new field is still at default // and the old field has a non-default value if (CalculationTypePerPlatform.GetDefault() == static_cast<int32>(ERigLogicCalculationType::AnyVector) && CalculationType_DEPRECATED != ERigLogicCalculationType::AnyVector)
116   Записывает в CalculationTypePerPlatform значение FPerPlatformERigLogicCalculationType(CalculationType_DEPRECATED)
118   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-94529"></a>

## FRigLogic::FRigLogicDeleter::operator ()

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 122 · function

```
void FRigLogic::FRigLogicDeleter::operator ()(rl4::RigLogic * Pointer)
```

Границы Ctags · строки 122–128

```
124 Если (Pointer != nullptr)
126   Вызывает rl4::RigLogic::destroy(Pointer)
```

<a id="sym-94530"></a>

## ResolveFloatingPointType

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 130 · function

```
ERigLogicFloatingPointType ResolveFloatingPointType(ERigLogicFloatingPointType InType)
```

AST · строки 130–142

```
132 Если (InType != ERigLogicFloatingPointType::Auto)
134   Возвращает InType
137 Ветка препроцессора — #ifdef RIGLOGIC_DEFAULT_HALF_FLOATS
138   Возвращает ERigLogicFloatingPointType::HalfFloat
139   Ветка препроцессора — #else
140     Возвращает ERigLogicFloatingPointType::Float
```

<a id="sym-94531"></a>

## ConvertToRigLogicConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 144 · function

```
rl4::Configuration ConvertToRigLogicConfig(const FRigLogicConfiguration & Config)
```

AST · строки 144–162

```
146 Объявляет — rl4::Configuration Copy = {};
147 Записывает в Copy.calculationType значение static_cast<rl4::CalculationType>(Config.CalculationTypePerPlatform.GetEnumValue())
148 Записывает в Copy.floatingPointType значение static_cast<rl4::FloatingPointType>(ResolveFloatingPointType(Config.FloatingPointTypePerPlatform.GetEnumValue()))
149 Записывает в Copy.loadJoints значение Config.LoadJoints
150 Записывает в Copy.loadBlendShapes значение Config.LoadBlendShapes
151 Записывает в Copy.loadAnimatedMaps значение Config.LoadAnimatedMaps
152 Записывает в Copy.loadMachineLearnedBehavior значение Config.LoadMachineLearnedBehavior
153 Записывает в Copy.loadRBFBehavior значение Config.LoadRBFBehavior
154 Записывает в Copy.loadTwistSwingBehavior значение Config.LoadTwistSwingBehavior
155 Записывает в Copy.translationType значение static_cast<rl4::TranslationType>(Config.TranslationType)
156 Записывает в Copy.rotationType значение static_cast<rl4::RotationType>(Config.RotationType)
157 Записывает в Copy.scaleType значение static_cast<rl4::ScaleType>(Config.ScaleType)
158 Записывает в Copy.translationPruningThreshold значение Config.TranslationPruningThreshold
159 Записывает в Copy.rotationPruningThreshold значение Config.RotationPruningThreshold
160 Записывает в Copy.scalePruningThreshold значение Config.ScalePruningThreshold
161 Возвращает Copy
```

<a id="sym-94532"></a>

## UpdateAppliedRigLogicConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 164 · function

```
void UpdateAppliedRigLogicConfig(FRigLogicConfiguration & Config,const rl4::RigLogic * RigLogic)
```

AST · строки 164–181

```
166 Объявляет — const rl4::Configuration& AppliedConfig = RigLogic->getConfiguration();
167 Записывает в Config.CalculationTypePerPlatform значение FPerPlatformERigLogicCalculationType(static_cast<ERigLogicCalculationType>(AppliedConfig.calculationType))
168 Записывает в Config.FloatingPointTypePerPlatform значение FPerPlatformERigLogicFloatingPointType(static_cast<ERigLogicFloatingPointType>(AppliedConfig.floatingPointType))
169 Записывает в Config.LoadJoints значение AppliedConfig.loadJoints
170 Записывает в Config.LoadBlendShapes значение AppliedConfig.loadBlendShapes
171 Записывает в Config.LoadAnimatedMaps значение AppliedConfig.loadAnimatedMaps
172 Записывает в Config.LoadMachineLearnedBehavior значение AppliedConfig.loadMachineLearnedBehavior
173 Записывает в Config.LoadRBFBehavior значение AppliedConfig.loadRBFBehavior
174 Записывает в Config.LoadTwistSwingBehavior значение AppliedConfig.loadTwistSwingBehavior
175 Записывает в Config.TranslationType значение static_cast<ERigLogicTranslationType>(AppliedConfig.translationType)
176 Записывает в Config.RotationType значение static_cast<ERigLogicRotationType>(AppliedConfig.rotationType)
177 Записывает в Config.ScaleType значение static_cast<ERigLogicScaleType>(AppliedConfig.scaleType)
178 Записывает в Config.TranslationPruningThreshold значение AppliedConfig.translationPruningThreshold
179 Записывает в Config.RotationPruningThreshold значение AppliedConfig.rotationPruningThreshold
180 Записывает в Config.ScalePruningThreshold значение AppliedConfig.scalePruningThreshold
```

<a id="sym-94533"></a>

## FRigLogic::FRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 183 · function

```
FRigLogic::FRigLogic(const IDNAReader * Reader,const FRigLogicConfiguration & Config)
```

AST · строки 183–203

```
183 Инициализирует — : MemoryResource{FMemoryResource::SharedInstance()}, RigLogic{rl4::RigLogic::create(Reader->Unwrap(), ConvertToRigLogicConfig(Config), MemoryResource.Get())}, Configuration{Config}, CachedEnableMultiThreadMLCompute{Configuration.EnableMultiThreadMLComputePerPlatform.GetValue()}
189 Вызывает UpdateAppliedRigLogicConfig(Configuration, RigLogic.Get())
194 Объявляет — const ERotationSequence RotationSequence = Reader->GetRotationSequence();
195 Если (!IsRotationSequenceCompiledIn(RotationSequence))
197   Вызывает UE_LOGF(LogRigLogic, Warning, "DNA rotation sequence '%ls' is not compiled into this RigLogicLib build. " "Compiled-in rotation sequences: [%ls]. No joint deltas will be output by RigLogic.", LexToString(RotationSequence), *GetCompiledInRotationSequencesString())
```

<a id="sym-94534"></a>

## FRigLogic::FRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 205 · function

```
FRigLogic::FRigLogic(FArchive * Archive,const FRigLogicConfiguration & Config)
```

AST · строки 205–214

```
205 Инициализирует — : MemoryResource{FMemoryResource::SharedInstance()}, RigLogic{nullptr}, Configuration{Config}, CachedEnableMultiThreadMLCompute{Configuration.EnableMultiThreadMLComputePerPlatform.GetValue()}
211 Объявляет — FArchiveMemoryStream Stream(Archive);
212 Вызывает RigLogic.Reset(rl4::RigLogic::restore(&Stream, FMemoryResource::Instance()))
213 Вызывает UpdateAppliedRigLogicConfig(Configuration, RigLogic.Get())
```

<a id="sym-94535"></a>

## FRigLogic::~FRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 216 · prototype

```
FRigLogic::~FRigLogic()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-94536"></a>

## FRigLogic::Dump

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 218 · function

```
void FRigLogic::Dump(FArchive * Archive) const
```

AST · строки 218–222

```
220 Объявляет — FArchiveMemoryStream Stream(Archive);
221 Вызывает RigLogic->dump(&Stream)
```

<a id="sym-94537"></a>

## FRigLogic::GetConfiguration

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 224 · function

```
const FRigLogicConfiguration & FRigLogic::GetConfiguration() const
```

Границы Ctags · строки 224–227

```
226 Возвращает Configuration
```

<a id="sym-94538"></a>

## FRigLogic::GetLODCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 229 · function

```
uint16 FRigLogic::GetLODCount() const
```

Возвращает результат RigLogic->getLODCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает RigLogic->getLODCount()
```

<a id="sym-94539"></a>

## FRigLogic::GetRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 234 · function

```
TArrayView<const uint16> FRigLogic::GetRBFSolverIndicesForLOD(uint16 LOD) const
```

AST · строки 234–238

```
236 Объявляет — rl4::ConstArrayView<uint16> Indices = RigLogic->getRBFSolverIndicesForLOD(LOD);
237 Возвращает TArrayView<const uint16>{Indices.data(), static_cast<int32>(Indices.size())}
```

<a id="sym-94540"></a>

## FRigLogic::GetMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 240 · function

```
TArrayView<const uint16> FRigLogic::GetMLOperationIndicesForLOD(uint16 LOD,uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

AST · строки 240–244

```
242 Объявляет — rl4::ConstArrayView<uint16> Indices = RigLogic->getMLOperationIndicesForLOD(LOD, MLTypeIndex, MLOperationSetIndex);
243 Возвращает TArrayView<const uint16>{Indices.data(), static_cast<int32>(Indices.size())}
```

<a id="sym-94541"></a>

## FRigLogic::GetBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 246 · function

```
TArrayView<const uint16> FRigLogic::GetBlendShapeChannelIndicesForLOD(uint16 LOD) const
```

AST · строки 246–250

```
248 Объявляет — rl4::ConstArrayView<uint16> Indices = RigLogic->getBlendShapeChannelIndicesForLOD(LOD);
249 Возвращает TArrayView<const uint16>{Indices.data(), static_cast<int32>(Indices.size())}
```

<a id="sym-94542"></a>

## FRigLogic::GetAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 252 · function

```
TArrayView<const uint16> FRigLogic::GetAnimatedMapIndicesForLOD(uint16 LOD) const
```

AST · строки 252–256

```
254 Объявляет — rl4::ConstArrayView<uint16> Indices = RigLogic->getAnimatedMapIndicesForLOD(LOD);
255 Возвращает TArrayView<const uint16>{Indices.data(), static_cast<int32>(Indices.size())}
```

<a id="sym-94543"></a>

## FRigLogic::GetJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 258 · function

```
TArrayView<const uint16> FRigLogic::GetJointIndicesForLOD(uint16 LOD) const
```

AST · строки 258–262

```
260 Объявляет — rl4::ConstArrayView<uint16> Indices = RigLogic->getJointIndicesForLOD(LOD);
261 Возвращает TArrayView<const uint16>{Indices.data(), static_cast<int32>(Indices.size())}
```

<a id="sym-94544"></a>

## FRigLogic::GetNeutralJointValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 264 · function

```
TArrayView<const float> FRigLogic::GetNeutralJointValues() const
```

AST · строки 264–268

```
266 Объявляет — rl4::ConstArrayView<float> Values = RigLogic->getNeutralJointValues();
267 Возвращает TArrayView<const float>{Values.data(), static_cast<int32>(Values.size())}
```

<a id="sym-94545"></a>

## FRigLogic::GetJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 270 · function

```
TArrayView<const uint16> FRigLogic::GetJointVariableAttributeIndices(uint16 LOD) const
```

AST · строки 270–274

```
272 Объявляет — rl4::ConstArrayView<uint16> Indices = RigLogic->getJointVariableAttributeIndices(LOD);
273 Возвращает TArrayView<const uint16>{Indices.data(), static_cast<int32>(Indices.size())}
```

<a id="sym-94546"></a>

## FRigLogic::GetJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 276 · function

```
uint16 FRigLogic::GetJointGroupCount() const
```

Возвращает результат RigLogic->getJointGroupCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает RigLogic->getJointGroupCount()
```

<a id="sym-94547"></a>

## FRigLogic::GetRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 281 · function

```
uint16 FRigLogic::GetRBFSolverCount() const
```

Возвращает результат RigLogic->getRBFSolverCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает RigLogic->getRBFSolverCount()
```

<a id="sym-94548"></a>

## FRigLogic::GetTwistCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 286 · function

```
uint16 FRigLogic::GetTwistCount() const
```

Возвращает результат RigLogic->getTwistCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает RigLogic->getTwistCount()
```

<a id="sym-94549"></a>

## FRigLogic::GetSwingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 291 · function

```
uint16 FRigLogic::GetSwingCount() const
```

Возвращает результат RigLogic->getSwingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает RigLogic->getSwingCount()
```

<a id="sym-94550"></a>

## FRigLogic::GetMeshCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 296 · function

```
uint16 FRigLogic::GetMeshCount() const
```

Возвращает результат RigLogic->getMeshCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает RigLogic->getMeshCount()
```

<a id="sym-94551"></a>

## FRigLogic::GetMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 301 · function

```
uint16 FRigLogic::GetMeshRegionCount(uint16 MeshIndex) const
```

Возвращает результат RigLogic->getMeshRegionCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает RigLogic->getMeshRegionCount(MeshIndex)
```

<a id="sym-94552"></a>

## FRigLogic::GetMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 306 · function

```
uint16 FRigLogic::GetMLTypeCount() const
```

Возвращает результат RigLogic->getMLTypeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает RigLogic->getMLTypeCount()
```

<a id="sym-94553"></a>

## FRigLogic::GetMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 311 · function

```
uint16 FRigLogic::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

Возвращает результат RigLogic->getMLOperationSetCount с аргументами MLTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает RigLogic->getMLOperationSetCount(MLTypeIndex)
```

<a id="sym-94554"></a>

## FRigLogic::GetMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 316 · function

```
uint16 FRigLogic::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Возвращает результат RigLogic->getMLOperationCount с аргументами MLTypeIndex, MLOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает RigLogic->getMLOperationCount(MLTypeIndex, MLOperationSetIndex)
```

<a id="sym-94555"></a>

## FRigLogic::MapGUIToRawControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 321 · function

```
void FRigLogic::MapGUIToRawControls(FRigInstance * Instance) const
```

AST с фрагментами · строки 321–331

```
323 Ветка препроцессора — #if STATS
324   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
325   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigLogic_MapGUIToRawControlsTime)
327 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
328   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::MapGUIToRawControls")
330 Вызывает RigLogic->mapGUIToRawControls(Instance->Unwrap())
```

<a id="sym-94556"></a>

## FRigLogic::MapRawToGUIControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 333 · function

```
void FRigLogic::MapRawToGUIControls(FRigInstance * Instance) const
```

AST с фрагментами · строки 333–344

```
335 Ветка препроцессора — #if STATS
336   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
337   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigLogic_MapRawToGUIControlsTime)
339 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
340   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::MapRawToGUIControls")
343 Вызывает RigLogic->mapRawToGUIControls(Instance->Unwrap())
```

<a id="sym-94557"></a>

## FRigLogic::CalculateMLControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 346 · function

```
void FRigLogic::CalculateMLControls(FRigInstance * Instance) const
```

AST с фрагментами · строки 346–377

```
348 Ветка препроцессора — #if STATS
349   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
350   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigLogic_CalculateMLControlsTime)
352 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
353   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::CalculateMLControls")
356 Если (CachedEnableMultiThreadMLCompute)
358   Объявляет — const uint16 MLTypeCount = RigLogic->getMLTypeCount();
359   Объявляет — const uint16 LOD = Instance->GetLOD();
360   Цикл — for (uint16 MLTypeIndex = {}; MLTypeIndex < MLTypeCount; ++MLTypeIndex)
362     Объявляет — const uint16 MLOperationSetCount = RigLogic->getMLOperationSetCount(MLTypeIndex);
363     Цикл — for (uint16 MLOperationSetIndex = {}; MLOperationSetIndex < MLOperationSetCount; ++MLOperationSetIndex)
365       Объявляет — rl4::ConstArrayView<uint16> MLOperationIndices = RigLogic->getMLOperationIndicesForLOD(LOD, MLTypeIndex, MLOperationSetIndex);
366       Вызывает ParallelFor(MLOperationIndices.size(), [this, Instance, MLTypeIndex, MLOperationSetIndex, MLOperationIndices](int32 i) { RigLogic->calculateMLControls(Instance->Unwrap(), MLTypeIndex, MLOperationSetIndex, MLOperationIndices[i]); })
373 Иначе
375   Вызывает RigLogic->calculateMLControls(Instance->Unwrap())
```

<a id="sym-94558"></a>

## FRigLogic::CalculateMLControls::__anona75a13d40102

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 367 · function

```
FRigLogic::CalculateMLControls::__anona75a13d40102(int32 i)
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — [this, Instance, MLTypeIndex, MLOperationSetIndex, MLOperationIndices]
368 Вызывает RigLogic->calculateMLControls(Instance->Unwrap(), MLTypeIndex, MLOperationSetIndex, MLOperationIndices[i])
```

<a id="sym-94559"></a>

## FRigLogic::CalculateMLControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 379 · function

```
void FRigLogic::CalculateMLControls(FRigInstance * Instance,uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

AST с фрагментами · строки 379–390

```
381 Ветка препроцессора — #if STATS
382   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
383   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigLogic_CalculateMLControlsTime)
385 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
386   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::CalculateMLControls")
389 Вызывает RigLogic->calculateMLControls(Instance->Unwrap(), MLTypeIndex, MLOperationSetIndex, MLOperationIndex)
```

<a id="sym-94560"></a>

## FRigLogic::CalculateRBFControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 392 · function

```
void FRigLogic::CalculateRBFControls(FRigInstance * Instance) const
```

AST с фрагментами · строки 392–403

```
394 Ветка препроцессора — #if STATS
395   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
396   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigLogic_CalculateRBFControlsTime)
398 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
399   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::CalculateRBFControls")
402 Вызывает RigLogic->calculateRBFControls(Instance->Unwrap())
```

<a id="sym-94561"></a>

## FRigLogic::CalculateRBFControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 405 · function

```
void FRigLogic::CalculateRBFControls(FRigInstance * Instance,uint16 SolverIndex) const
```

AST с фрагментами · строки 405–416

```
407 Ветка препроцессора — #if STATS
408   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
409   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigLogic_CalculateRBFControlsTime)
411 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
412   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::CalculateRBFControls")
415 Вызывает RigLogic->calculateRBFControls(Instance->Unwrap(), SolverIndex)
```

<a id="sym-94562"></a>

## FRigLogic::CalculatePSDControls

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 418 · function

```
void FRigLogic::CalculatePSDControls(FRigInstance * Instance) const
```

AST с фрагментами · строки 418–429

```
420 Ветка препроцессора — #if STATS
421   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
422   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigLogic_CalculatePSDControlsTime)
424 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
425   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::CalculatePSDControls")
428 Вызывает RigLogic->calculatePSDControls(Instance->Unwrap())
```

<a id="sym-94563"></a>

## FRigLogic::CalculateJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 431 · function

```
void FRigLogic::CalculateJoints(FRigInstance * Instance) const
```

AST с фрагментами · строки 431–442

```
433 Ветка препроцессора — #if STATS
434   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
435   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigLogic_CalculateJointsTime)
437 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
438   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::CalculateJoints")
441 Вызывает RigLogic->calculateJoints(Instance->Unwrap())
```

<a id="sym-94564"></a>

## FRigLogic::CalculateJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 444 · function

```
void FRigLogic::CalculateJoints(FRigInstance * Instance,uint16 JointGroupIndex) const
```

AST с фрагментами · строки 444–455

```
446 Ветка препроцессора — #if STATS
447   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
448   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigLogic_CalculateJointsTime)
450 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
451   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::CalculateJoints")
454 Вызывает RigLogic->calculateJoints(Instance->Unwrap(), JointGroupIndex)
```

<a id="sym-94565"></a>

## FRigLogic::CalculateBlendShapes

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 457 · function

```
void FRigLogic::CalculateBlendShapes(FRigInstance * Instance) const
```

AST с фрагментами · строки 457–468

```
459 Ветка препроцессора — #if STATS
460   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
461   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigLogic_CalculateBlendShapesTime)
463 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
464   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::CalculateBlendShapes")
467 Вызывает RigLogic->calculateBlendShapes(Instance->Unwrap())
```

<a id="sym-94566"></a>

## FRigLogic::CalculateAnimatedMaps

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 470 · function

```
void FRigLogic::CalculateAnimatedMaps(FRigInstance * Instance) const
```

AST с фрагментами · строки 470–481

```
472 Ветка препроцессора — #if STATS
473   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
474   Вызывает SCOPE_CYCLE_COUNTER(STAT_RigLogic_CalculateAnimatedMapsTime)
476 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
477   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::CalculateAnimatedMaps")
480 Вызывает RigLogic->calculateAnimatedMaps(Instance->Unwrap())
```

<a id="sym-94567"></a>

## FRigLogic::Calculate

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 483 · function

```
void FRigLogic::Calculate(FRigInstance * Instance) const
```

AST с фрагментами · строки 483–494

```
485 Ветка препроцессора — #if STATS
486   Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
487   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigLogic_Calculate)
489 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
490   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigLogic::Calculate")
493 Вызывает RigLogic->calculate(Instance->Unwrap())
```

<a id="sym-94568"></a>

## FRigLogic::CollectCalculationStats

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 496 · function

```
void FRigLogic::CollectCalculationStats(FRigInstance * Instance) const
```

AST · строки 496–513

```
498 Ветка препроцессора — #if STATS
499   Объявляет — rl4::Stats Stats = {};
500   Вызывает RigLogic->collectCalculationStats(Instance->Unwrap(), &Stats)
501   Вызывает SET_DWORD_STAT(STAT_RigLogic_CalculationType, Stats.calculationType)
502   Вызывает SET_DWORD_STAT(STAT_RigLogic_FloatingPointType, Stats.floatingPointType)
503   Вызывает SET_DWORD_STAT(STAT_RigLogic_MultiThreadMLCompute, CachedEnableMultiThreadMLCompute)
504   Вызывает SET_DWORD_STAT(STAT_RigLogic_LOD, Instance->GetLOD())
505   Вызывает SET_DWORD_STAT(STAT_RigLogic_RBFSolverCount, Stats.rbfSolverCount)
506   Вызывает SET_DWORD_STAT(STAT_RigLogic_MLOperationCount, Stats.mlOperationCount)
507   Вызывает SET_DWORD_STAT(STAT_RigLogic_PSDCount, Stats.psdCount)
508   Вызывает SET_DWORD_STAT(STAT_RigLogic_JointCount, Stats.jointCount)
509   Вызывает SET_DWORD_STAT(STAT_RigLogic_JointDeltaValueCount, Stats.jointDeltaValueCount)
510   Вызывает SET_DWORD_STAT(STAT_RigLogic_BlendShapeChannelCount, Stats.blendShapeChannelCount)
511   Вызывает SET_DWORD_STAT(STAT_RigLogic_AnimatedMapCount, Stats.animatedMapCount)
```

<a id="sym-94569"></a>

## FRigLogic::Unwrap

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogic.cpp, строка 515 · function

```
rl4::RigLogic * FRigLogic::Unwrap() const
```

Возвращает результат RigLogic.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает RigLogic.Get()
```

<a id="sym-94570"></a>

## RigLogicDNAReader::RigLogicDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 5 · function

```
RigLogicDNAReader::RigLogicDNAReader(const dna::Reader * DNAReader)
```

AST · строки 5–7

```
5 Инициализирует — : Reader{DNAReader}
6 Пустое тело функции.
```

<a id="sym-94571"></a>

## RigLogicDNAReader::getFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 10 · function

```
std::uint16_t RigLogicDNAReader::getFileFormatGeneration() const
```

Возвращает результат Reader->getFileFormatGeneration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает Reader->getFileFormatGeneration()
```

<a id="sym-94572"></a>

## RigLogicDNAReader::getFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 14 · function

```
std::uint16_t RigLogicDNAReader::getFileFormatVersion() const
```

Возвращает результат Reader->getFileFormatVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Reader->getFileFormatVersion()
```

<a id="sym-94573"></a>

## RigLogicDNAReader::getName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 20 · function

```
dna::StringView RigLogicDNAReader::getName() const
```

Возвращает результат Reader->getName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает Reader->getName()
```

<a id="sym-94574"></a>

## RigLogicDNAReader::getArchetype

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 24 · function

```
dna::Archetype RigLogicDNAReader::getArchetype() const
```

Возвращает результат Reader->getArchetype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает Reader->getArchetype()
```

<a id="sym-94575"></a>

## RigLogicDNAReader::getGender

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 28 · function

```
dna::Gender RigLogicDNAReader::getGender() const
```

Возвращает результат Reader->getGender без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Reader->getGender()
```

<a id="sym-94576"></a>

## RigLogicDNAReader::getAge

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 32 · function

```
std::uint16_t RigLogicDNAReader::getAge() const
```

Возвращает результат Reader->getAge без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Reader->getAge()
```

<a id="sym-94577"></a>

## RigLogicDNAReader::getMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 36 · function

```
std::uint32_t RigLogicDNAReader::getMetaDataCount() const
```

Возвращает результат Reader->getMetaDataCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает Reader->getMetaDataCount()
```

<a id="sym-94578"></a>

## RigLogicDNAReader::getMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 40 · function

```
dna::StringView RigLogicDNAReader::getMetaDataKey(std::uint32_t index) const
```

Возвращает результат Reader->getMetaDataKey с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Reader->getMetaDataKey(index)
```

<a id="sym-94579"></a>

## RigLogicDNAReader::getMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 44 · function

```
dna::StringView RigLogicDNAReader::getMetaDataValue(const char * key) const
```

Возвращает результат Reader->getMetaDataValue с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Reader->getMetaDataValue(key)
```

<a id="sym-94580"></a>

## RigLogicDNAReader::getTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 48 · function

```
dna::TranslationUnit RigLogicDNAReader::getTranslationUnit() const
```

Возвращает результат Reader->getTranslationUnit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает Reader->getTranslationUnit()
```

<a id="sym-94581"></a>

## RigLogicDNAReader::getRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 52 · function

```
dna::RotationUnit RigLogicDNAReader::getRotationUnit() const
```

Возвращает результат Reader->getRotationUnit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Reader->getRotationUnit()
```

<a id="sym-94582"></a>

## RigLogicDNAReader::getCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 56 · function

```
dna::CoordinateSystem RigLogicDNAReader::getCoordinateSystem() const
```

Возвращает результат Reader->getCoordinateSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает Reader->getCoordinateSystem()
```

<a id="sym-94583"></a>

## RigLogicDNAReader::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 60 · function

```
std::uint16_t RigLogicDNAReader::getLODCount() const
```

Возвращает результат Reader->getLODCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает Reader->getLODCount()
```

<a id="sym-94584"></a>

## RigLogicDNAReader::getDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 64 · function

```
std::uint16_t RigLogicDNAReader::getDBMaxLOD() const
```

Возвращает результат Reader->getDBMaxLOD без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Reader->getDBMaxLOD()
```

<a id="sym-94585"></a>

## RigLogicDNAReader::getDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 68 · function

```
dna::StringView RigLogicDNAReader::getDBComplexity() const
```

Возвращает результат Reader->getDBComplexity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Reader->getDBComplexity()
```

<a id="sym-94586"></a>

## RigLogicDNAReader::getDBName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 72 · function

```
dna::StringView RigLogicDNAReader::getDBName() const
```

Возвращает результат Reader->getDBName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Reader->getDBName()
```

<a id="sym-94587"></a>

## RigLogicDNAReader::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 78 · function

```
std::uint16_t RigLogicDNAReader::getGUIControlCount() const
```

Возвращает результат Reader->getGUIControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Reader->getGUIControlCount()
```

<a id="sym-94588"></a>

## RigLogicDNAReader::getGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 82 · function

```
dna::StringView RigLogicDNAReader::getGUIControlName(std::uint16_t index) const
```

Возвращает результат Reader->getGUIControlName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Reader->getGUIControlName(index)
```

<a id="sym-94589"></a>

## RigLogicDNAReader::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 86 · function

```
std::uint16_t RigLogicDNAReader::getRawControlCount() const
```

Возвращает результат Reader->getRawControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Reader->getRawControlCount()
```

<a id="sym-94590"></a>

## RigLogicDNAReader::getRawControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 90 · function

```
dna::StringView RigLogicDNAReader::getRawControlName(std::uint16_t index) const
```

Возвращает результат Reader->getRawControlName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает Reader->getRawControlName(index)
```

<a id="sym-94591"></a>

## RigLogicDNAReader::getJointCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 94 · function

```
std::uint16_t RigLogicDNAReader::getJointCount() const
```

Возвращает результат Reader->getJointCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает Reader->getJointCount()
```

<a id="sym-94592"></a>

## RigLogicDNAReader::getJointName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 98 · function

```
dna::StringView RigLogicDNAReader::getJointName(std::uint16_t index) const
```

Возвращает результат Reader->getJointName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает Reader->getJointName(index)
```

<a id="sym-94593"></a>

## RigLogicDNAReader::getJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 102 · function

```
std::uint16_t RigLogicDNAReader::getJointIndexListCount() const
```

Возвращает результат Reader->getJointIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает Reader->getJointIndexListCount()
```

<a id="sym-94594"></a>

## RigLogicDNAReader::getJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 106 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getJointIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат Reader->getJointIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает Reader->getJointIndicesForLOD(lod)
```

<a id="sym-94595"></a>

## RigLogicDNAReader::getJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 110 · function

```
std::uint16_t RigLogicDNAReader::getJointParentIndex(std::uint16_t index) const
```

Возвращает результат Reader->getJointParentIndex с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Reader->getJointParentIndex(index)
```

<a id="sym-94596"></a>

## RigLogicDNAReader::getBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 114 · function

```
std::uint16_t RigLogicDNAReader::getBlendShapeChannelCount() const
```

Возвращает результат Reader->getBlendShapeChannelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает Reader->getBlendShapeChannelCount()
```

<a id="sym-94597"></a>

## RigLogicDNAReader::getBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 118 · function

```
dna::StringView RigLogicDNAReader::getBlendShapeChannelName(std::uint16_t index) const
```

Возвращает результат Reader->getBlendShapeChannelName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает Reader->getBlendShapeChannelName(index)
```

<a id="sym-94598"></a>

## RigLogicDNAReader::getBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 122 · function

```
std::uint16_t RigLogicDNAReader::getBlendShapeChannelIndexListCount() const
```

Возвращает результат Reader->getBlendShapeChannelIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Reader->getBlendShapeChannelIndexListCount()
```

<a id="sym-94599"></a>

## RigLogicDNAReader::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 126 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат Reader->getBlendShapeChannelIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает Reader->getBlendShapeChannelIndicesForLOD(lod)
```

<a id="sym-94600"></a>

## RigLogicDNAReader::getAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 130 · function

```
std::uint16_t RigLogicDNAReader::getAnimatedMapCount() const
```

Возвращает результат Reader->getAnimatedMapCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает Reader->getAnimatedMapCount()
```

<a id="sym-94601"></a>

## RigLogicDNAReader::getAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 134 · function

```
dna::StringView RigLogicDNAReader::getAnimatedMapName(std::uint16_t index) const
```

Возвращает результат Reader->getAnimatedMapName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает Reader->getAnimatedMapName(index)
```

<a id="sym-94602"></a>

## RigLogicDNAReader::getAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 138 · function

```
std::uint16_t RigLogicDNAReader::getAnimatedMapIndexListCount() const
```

Возвращает результат Reader->getAnimatedMapIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает Reader->getAnimatedMapIndexListCount()
```

<a id="sym-94603"></a>

## RigLogicDNAReader::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 142 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат Reader->getAnimatedMapIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Reader->getAnimatedMapIndicesForLOD(lod)
```

<a id="sym-94604"></a>

## RigLogicDNAReader::getMeshCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 146 · function

```
std::uint16_t RigLogicDNAReader::getMeshCount() const
```

Возвращает результат Reader->getMeshCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает Reader->getMeshCount()
```

<a id="sym-94605"></a>

## RigLogicDNAReader::getMeshName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 150 · function

```
dna::StringView RigLogicDNAReader::getMeshName(std::uint16_t index) const
```

Возвращает результат Reader->getMeshName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает Reader->getMeshName(index)
```

<a id="sym-94606"></a>

## RigLogicDNAReader::getMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 154 · function

```
std::uint16_t RigLogicDNAReader::getMeshIndexListCount() const
```

Возвращает результат Reader->getMeshIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает Reader->getMeshIndexListCount()
```

<a id="sym-94607"></a>

## RigLogicDNAReader::getMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 158 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getMeshIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат Reader->getMeshIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает Reader->getMeshIndicesForLOD(lod)
```

<a id="sym-94608"></a>

## RigLogicDNAReader::getMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 162 · function

```
std::uint16_t RigLogicDNAReader::getMeshBlendShapeChannelMappingCount() const
```

Возвращает результат Reader->getMeshBlendShapeChannelMappingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает Reader->getMeshBlendShapeChannelMappingCount()
```

<a id="sym-94609"></a>

## RigLogicDNAReader::getMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 166 · function

```
dna::MeshBlendShapeChannelMapping RigLogicDNAReader::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

Возвращает результат Reader->getMeshBlendShapeChannelMapping с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает Reader->getMeshBlendShapeChannelMapping(index)
```

<a id="sym-94610"></a>

## RigLogicDNAReader::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 170 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат Reader->getMeshBlendShapeChannelMappingIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает Reader->getMeshBlendShapeChannelMappingIndicesForLOD(lod)
```

<a id="sym-94611"></a>

## RigLogicDNAReader::getNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 174 · function

```
dna::Vector3 RigLogicDNAReader::getNeutralJointTranslation(std::uint16_t index) const
```

Возвращает результат Reader->getNeutralJointTranslation с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает Reader->getNeutralJointTranslation(index)
```

<a id="sym-94612"></a>

## RigLogicDNAReader::getNeutralJointTranslationXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 178 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointTranslationXs() const
```

Возвращает результат Reader->getNeutralJointTranslationXs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает Reader->getNeutralJointTranslationXs()
```

<a id="sym-94613"></a>

## RigLogicDNAReader::getNeutralJointTranslationYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 182 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointTranslationYs() const
```

Возвращает результат Reader->getNeutralJointTranslationYs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает Reader->getNeutralJointTranslationYs()
```

<a id="sym-94614"></a>

## RigLogicDNAReader::getNeutralJointTranslationZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 186 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointTranslationZs() const
```

Возвращает результат Reader->getNeutralJointTranslationZs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает Reader->getNeutralJointTranslationZs()
```

<a id="sym-94615"></a>

## RigLogicDNAReader::getNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 190 · function

```
dna::Vector3 RigLogicDNAReader::getNeutralJointRotation(std::uint16_t index) const
```

Возвращает результат Reader->getNeutralJointRotation с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает Reader->getNeutralJointRotation(index)
```

<a id="sym-94616"></a>

## RigLogicDNAReader::getNeutralJointRotationXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 194 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointRotationXs() const
```

Возвращает результат Reader->getNeutralJointRotationXs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает Reader->getNeutralJointRotationXs()
```

<a id="sym-94617"></a>

## RigLogicDNAReader::getNeutralJointRotationYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 198 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointRotationYs() const
```

Возвращает результат Reader->getNeutralJointRotationYs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает Reader->getNeutralJointRotationYs()
```

<a id="sym-94618"></a>

## RigLogicDNAReader::getNeutralJointRotationZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 202 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getNeutralJointRotationZs() const
```

Возвращает результат Reader->getNeutralJointRotationZs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает Reader->getNeutralJointRotationZs()
```

<a id="sym-94619"></a>

## RigLogicDNAReader::getGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 208 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getGUIToRawInputIndices() const
```

Возвращает результат Reader->getGUIToRawInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает Reader->getGUIToRawInputIndices()
```

<a id="sym-94620"></a>

## RigLogicDNAReader::getGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 212 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getGUIToRawOutputIndices() const
```

Возвращает результат Reader->getGUIToRawOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает Reader->getGUIToRawOutputIndices()
```

<a id="sym-94621"></a>

## RigLogicDNAReader::getGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 216 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getGUIToRawFromValues() const
```

Возвращает результат Reader->getGUIToRawFromValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает Reader->getGUIToRawFromValues()
```

<a id="sym-94622"></a>

## RigLogicDNAReader::getGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 220 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getGUIToRawToValues() const
```

Возвращает результат Reader->getGUIToRawToValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает Reader->getGUIToRawToValues()
```

<a id="sym-94623"></a>

## RigLogicDNAReader::getGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 224 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getGUIToRawSlopeValues() const
```

Возвращает результат Reader->getGUIToRawSlopeValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает Reader->getGUIToRawSlopeValues()
```

<a id="sym-94624"></a>

## RigLogicDNAReader::getGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 228 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getGUIToRawCutValues() const
```

Возвращает результат Reader->getGUIToRawCutValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает Reader->getGUIToRawCutValues()
```

<a id="sym-94625"></a>

## RigLogicDNAReader::getPSDCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 232 · function

```
std::uint16_t RigLogicDNAReader::getPSDCount() const
```

Возвращает результат Reader->getPSDCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает Reader->getPSDCount()
```

<a id="sym-94626"></a>

## RigLogicDNAReader::getPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 236 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getPSDRowIndices() const
```

Возвращает результат Reader->getPSDRowIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает Reader->getPSDRowIndices()
```

<a id="sym-94627"></a>

## RigLogicDNAReader::getPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 240 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getPSDColumnIndices() const
```

Возвращает результат Reader->getPSDColumnIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает Reader->getPSDColumnIndices()
```

<a id="sym-94628"></a>

## RigLogicDNAReader::getPSDValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 244 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getPSDValues() const
```

Возвращает результат Reader->getPSDValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает Reader->getPSDValues()
```

<a id="sym-94629"></a>

## RigLogicDNAReader::getJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 248 · function

```
std::uint16_t RigLogicDNAReader::getJointRowCount() const
```

Возвращает результат Reader->getJointRowCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает Reader->getJointRowCount()
```

<a id="sym-94630"></a>

## RigLogicDNAReader::getJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 252 · function

```
std::uint16_t RigLogicDNAReader::getJointColumnCount() const
```

Возвращает результат Reader->getJointColumnCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает Reader->getJointColumnCount()
```

<a id="sym-94631"></a>

## RigLogicDNAReader::getJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 256 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getJointVariableAttributeIndices(std::uint16_t lod) const
```

Возвращает результат Reader->getJointVariableAttributeIndices с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает Reader->getJointVariableAttributeIndices(lod)
```

<a id="sym-94632"></a>

## RigLogicDNAReader::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 260 · function

```
std::uint16_t RigLogicDNAReader::getJointGroupCount() const
```

Возвращает результат Reader->getJointGroupCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает Reader->getJointGroupCount()
```

<a id="sym-94633"></a>

## RigLogicDNAReader::getJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 264 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

Возвращает результат Reader->getJointGroupLODs с аргументами jointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает Reader->getJointGroupLODs(jointGroupIndex)
```

<a id="sym-94634"></a>

## RigLogicDNAReader::getJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 268 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

Возвращает результат Reader->getJointGroupInputIndices с аргументами jointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает Reader->getJointGroupInputIndices(jointGroupIndex)
```

<a id="sym-94635"></a>

## RigLogicDNAReader::getJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 272 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

Возвращает результат Reader->getJointGroupOutputIndices с аргументами jointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает Reader->getJointGroupOutputIndices(jointGroupIndex)
```

<a id="sym-94636"></a>

## RigLogicDNAReader::getJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 276 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

Возвращает результат Reader->getJointGroupValues с аргументами jointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает Reader->getJointGroupValues(jointGroupIndex)
```

<a id="sym-94637"></a>

## RigLogicDNAReader::getJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 280 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

Возвращает результат Reader->getJointGroupJointIndices с аргументами jointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает Reader->getJointGroupJointIndices(jointGroupIndex)
```

<a id="sym-94638"></a>

## RigLogicDNAReader::getBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 284 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getBlendShapeChannelLODs() const
```

Возвращает результат Reader->getBlendShapeChannelLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает Reader->getBlendShapeChannelLODs()
```

<a id="sym-94639"></a>

## RigLogicDNAReader::getBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 288 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getBlendShapeChannelInputIndices() const
```

Возвращает результат Reader->getBlendShapeChannelInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает Reader->getBlendShapeChannelInputIndices()
```

<a id="sym-94640"></a>

## RigLogicDNAReader::getBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 292 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getBlendShapeChannelOutputIndices() const
```

Возвращает результат Reader->getBlendShapeChannelOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает Reader->getBlendShapeChannelOutputIndices()
```

<a id="sym-94641"></a>

## RigLogicDNAReader::getAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 296 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getAnimatedMapLODs() const
```

Возвращает результат Reader->getAnimatedMapLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает Reader->getAnimatedMapLODs()
```

<a id="sym-94642"></a>

## RigLogicDNAReader::getAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 300 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getAnimatedMapInputIndices() const
```

Возвращает результат Reader->getAnimatedMapInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает Reader->getAnimatedMapInputIndices()
```

<a id="sym-94643"></a>

## RigLogicDNAReader::getAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 304 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getAnimatedMapOutputIndices() const
```

Возвращает результат Reader->getAnimatedMapOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает Reader->getAnimatedMapOutputIndices()
```

<a id="sym-94644"></a>

## RigLogicDNAReader::getAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 308 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getAnimatedMapFromValues() const
```

Возвращает результат Reader->getAnimatedMapFromValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает Reader->getAnimatedMapFromValues()
```

<a id="sym-94645"></a>

## RigLogicDNAReader::getAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 312 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getAnimatedMapToValues() const
```

Возвращает результат Reader->getAnimatedMapToValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает Reader->getAnimatedMapToValues()
```

<a id="sym-94646"></a>

## RigLogicDNAReader::getAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 316 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getAnimatedMapSlopeValues() const
```

Возвращает результат Reader->getAnimatedMapSlopeValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает Reader->getAnimatedMapSlopeValues()
```

<a id="sym-94647"></a>

## RigLogicDNAReader::getAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 320 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getAnimatedMapCutValues() const
```

Возвращает результат Reader->getAnimatedMapCutValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает Reader->getAnimatedMapCutValues()
```

<a id="sym-94648"></a>

## RigLogicDNAReader::getVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 326 · function

```
std::uint32_t RigLogicDNAReader::getVertexPositionCount(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexPositionCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает Reader->getVertexPositionCount(meshIndex)
```

<a id="sym-94649"></a>

## RigLogicDNAReader::getVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 330 · function

```
dna::Position RigLogicDNAReader::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Возвращает результат Reader->getVertexPosition с аргументами meshIndex, vertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает Reader->getVertexPosition(meshIndex, vertexIndex)
```

<a id="sym-94650"></a>

## RigLogicDNAReader::getVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 334 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getVertexPositionXs(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexPositionXs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает Reader->getVertexPositionXs(meshIndex)
```

<a id="sym-94651"></a>

## RigLogicDNAReader::getVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 338 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getVertexPositionYs(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexPositionYs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает Reader->getVertexPositionYs(meshIndex)
```

<a id="sym-94652"></a>

## RigLogicDNAReader::getVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 342 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getVertexPositionZs(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexPositionZs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает Reader->getVertexPositionZs(meshIndex)
```

<a id="sym-94653"></a>

## RigLogicDNAReader::getVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 346 · function

```
std::uint32_t RigLogicDNAReader::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexTextureCoordinateCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает Reader->getVertexTextureCoordinateCount(meshIndex)
```

<a id="sym-94654"></a>

## RigLogicDNAReader::getVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 350 · function

```
dna::TextureCoordinate RigLogicDNAReader::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

Возвращает результат Reader->getVertexTextureCoordinate с аргументами meshIndex, textureCoordinateIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает Reader->getVertexTextureCoordinate(meshIndex, textureCoordinateIndex)
```

<a id="sym-94655"></a>

## RigLogicDNAReader::getVertexTextureCoordinateUs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 354 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexTextureCoordinateUs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает Reader->getVertexTextureCoordinateUs(meshIndex)
```

<a id="sym-94656"></a>

## RigLogicDNAReader::getVertexTextureCoordinateVs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 358 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexTextureCoordinateVs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает Reader->getVertexTextureCoordinateVs(meshIndex)
```

<a id="sym-94657"></a>

## RigLogicDNAReader::getVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 362 · function

```
std::uint32_t RigLogicDNAReader::getVertexNormalCount(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexNormalCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает Reader->getVertexNormalCount(meshIndex)
```

<a id="sym-94658"></a>

## RigLogicDNAReader::getVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 366 · function

```
dna::Normal RigLogicDNAReader::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

Возвращает результат Reader->getVertexNormal с аргументами meshIndex, normalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает Reader->getVertexNormal(meshIndex, normalIndex)
```

<a id="sym-94659"></a>

## RigLogicDNAReader::getVertexNormalXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 370 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getVertexNormalXs(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexNormalXs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает Reader->getVertexNormalXs(meshIndex)
```

<a id="sym-94660"></a>

## RigLogicDNAReader::getVertexNormalYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 374 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getVertexNormalYs(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexNormalYs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает Reader->getVertexNormalYs(meshIndex)
```

<a id="sym-94661"></a>

## RigLogicDNAReader::getVertexNormalZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 378 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getVertexNormalZs(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexNormalZs с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает Reader->getVertexNormalZs(meshIndex)
```

<a id="sym-94662"></a>

## RigLogicDNAReader::getVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 382 · function

```
std::uint32_t RigLogicDNAReader::getVertexLayoutCount(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexLayoutCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает Reader->getVertexLayoutCount(meshIndex)
```

<a id="sym-94663"></a>

## RigLogicDNAReader::getVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 386 · function

```
dna::VertexLayout RigLogicDNAReader::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

Возвращает результат Reader->getVertexLayout с аргументами meshIndex, layoutIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает Reader->getVertexLayout(meshIndex, layoutIndex)
```

<a id="sym-94664"></a>

## RigLogicDNAReader::getVertexLayoutPositionIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 390 · function

```
dna::ConstArrayView<std::uint32_t> RigLogicDNAReader::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexLayoutPositionIndices с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает Reader->getVertexLayoutPositionIndices(meshIndex)
```

<a id="sym-94665"></a>

## RigLogicDNAReader::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 394 · function

```
dna::ConstArrayView<std::uint32_t> RigLogicDNAReader::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexLayoutTextureCoordinateIndices с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает Reader->getVertexLayoutTextureCoordinateIndices(meshIndex)
```

<a id="sym-94666"></a>

## RigLogicDNAReader::getVertexLayoutNormalIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 398 · function

```
dna::ConstArrayView<std::uint32_t> RigLogicDNAReader::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getVertexLayoutNormalIndices с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает Reader->getVertexLayoutNormalIndices(meshIndex)
```

<a id="sym-94667"></a>

## RigLogicDNAReader::getFaceCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 402 · function

```
std::uint32_t RigLogicDNAReader::getFaceCount(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getFaceCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает Reader->getFaceCount(meshIndex)
```

<a id="sym-94668"></a>

## RigLogicDNAReader::getFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 406 · function

```
dna::ConstArrayView<std::uint32_t> RigLogicDNAReader::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

Возвращает результат Reader->getFaceVertexLayoutIndices с аргументами meshIndex, faceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает Reader->getFaceVertexLayoutIndices(meshIndex, faceIndex)
```

<a id="sym-94669"></a>

## RigLogicDNAReader::getMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 410 · function

```
std::uint16_t RigLogicDNAReader::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getMaximumInfluencePerVertex с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает Reader->getMaximumInfluencePerVertex(meshIndex)
```

<a id="sym-94670"></a>

## RigLogicDNAReader::getSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 414 · function

```
std::uint32_t RigLogicDNAReader::getSkinWeightsCount(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getSkinWeightsCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает Reader->getSkinWeightsCount(meshIndex)
```

<a id="sym-94671"></a>

## RigLogicDNAReader::getSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 418 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Возвращает результат Reader->getSkinWeightsValues с аргументами meshIndex, vertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает Reader->getSkinWeightsValues(meshIndex, vertexIndex)
```

<a id="sym-94672"></a>

## RigLogicDNAReader::getSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 422 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Возвращает результат Reader->getSkinWeightsJointIndices с аргументами meshIndex, vertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает Reader->getSkinWeightsJointIndices(meshIndex, vertexIndex)
```

<a id="sym-94673"></a>

## RigLogicDNAReader::getBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 426 · function

```
std::uint16_t RigLogicDNAReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getBlendShapeTargetCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает Reader->getBlendShapeTargetCount(meshIndex)
```

<a id="sym-94674"></a>

## RigLogicDNAReader::getBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 430 · function

```
std::uint16_t RigLogicDNAReader::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат Reader->getBlendShapeChannelIndex с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает Reader->getBlendShapeChannelIndex(meshIndex, blendShapeTargetIndex)
```

<a id="sym-94675"></a>

## RigLogicDNAReader::getBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 434 · function

```
std::uint32_t RigLogicDNAReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат Reader->getBlendShapeTargetDeltaCount с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает Reader->getBlendShapeTargetDeltaCount(meshIndex, blendShapeTargetIndex)
```

<a id="sym-94676"></a>

## RigLogicDNAReader::getBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 438 · function

```
dna::Delta RigLogicDNAReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

Возвращает результат Reader->getBlendShapeTargetDelta с аргументами meshIndex, blendShapeTargetIndex, deltaIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает Reader->getBlendShapeTargetDelta(meshIndex, blendShapeTargetIndex, deltaIndex)
```

<a id="sym-94677"></a>

## RigLogicDNAReader::getBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 442 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат Reader->getBlendShapeTargetDeltaXs с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает Reader->getBlendShapeTargetDeltaXs(meshIndex, blendShapeTargetIndex)
```

<a id="sym-94678"></a>

## RigLogicDNAReader::getBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 446 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат Reader->getBlendShapeTargetDeltaYs с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает Reader->getBlendShapeTargetDeltaYs(meshIndex, blendShapeTargetIndex)
```

<a id="sym-94679"></a>

## RigLogicDNAReader::getBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 450 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат Reader->getBlendShapeTargetDeltaZs с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает Reader->getBlendShapeTargetDeltaZs(meshIndex, blendShapeTargetIndex)
```

<a id="sym-94680"></a>

## RigLogicDNAReader::getBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 454 · function

```
dna::ConstArrayView<std::uint32_t> RigLogicDNAReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Возвращает результат Reader->getBlendShapeTargetVertexIndices с аргументами meshIndex, blendShapeTargetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает Reader->getBlendShapeTargetVertexIndices(meshIndex, blendShapeTargetIndex)
```

<a id="sym-94681"></a>

## RigLogicDNAReader::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 460 · function

```
std::uint16_t RigLogicDNAReader::getMLControlCount() const
```

Возвращает результат Reader->getMLControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает Reader->getMLControlCount()
```

<a id="sym-94682"></a>

## RigLogicDNAReader::getMLControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 464 · function

```
dna::StringView RigLogicDNAReader::getMLControlName(std::uint16_t index) const
```

Возвращает результат Reader->getMLControlName с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает Reader->getMLControlName(index)
```

<a id="sym-94683"></a>

## RigLogicDNAReader::getNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 468 · function

```
std::uint16_t RigLogicDNAReader::getNeuralNetworkCount() const
```

Возвращает результат Reader->getNeuralNetworkCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–471

```
470 Возвращает Reader->getNeuralNetworkCount()
```

<a id="sym-94684"></a>

## RigLogicDNAReader::getNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 472 · function

```
std::uint16_t RigLogicDNAReader::getNeuralNetworkIndexListCount() const
```

Возвращает результат Reader->getNeuralNetworkIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает Reader->getNeuralNetworkIndexListCount()
```

<a id="sym-94685"></a>

## RigLogicDNAReader::getNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 476 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getNeuralNetworkIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат Reader->getNeuralNetworkIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает Reader->getNeuralNetworkIndicesForLOD(lod)
```

<a id="sym-94686"></a>

## RigLogicDNAReader::getMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 480 · function

```
std::uint16_t RigLogicDNAReader::getMeshRegionCount(std::uint16_t meshIndex) const
```

Возвращает результат Reader->getMeshRegionCount с аргументами meshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает Reader->getMeshRegionCount(meshIndex)
```

<a id="sym-94687"></a>

## RigLogicDNAReader::getMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 484 · function

```
dna::StringView RigLogicDNAReader::getMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

Возвращает результат Reader->getMeshRegionName с аргументами meshIndex, regionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает Reader->getMeshRegionName(meshIndex, regionIndex)
```

<a id="sym-94688"></a>

## RigLogicDNAReader::getNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 488 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

Возвращает результат Reader->getNeuralNetworkIndicesForMeshRegion с аргументами meshIndex, regionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–491

```
490 Возвращает Reader->getNeuralNetworkIndicesForMeshRegion(meshIndex, regionIndex)
```

<a id="sym-94689"></a>

## RigLogicDNAReader::getNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 492 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getNeuralNetworkInputIndices(std::uint16_t netIndex) const
```

Возвращает результат Reader->getNeuralNetworkInputIndices с аргументами netIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает Reader->getNeuralNetworkInputIndices(netIndex)
```

<a id="sym-94690"></a>

## RigLogicDNAReader::getNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 496 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getNeuralNetworkOutputIndices(std::uint16_t netIndex) const
```

Возвращает результат Reader->getNeuralNetworkOutputIndices с аргументами netIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает Reader->getNeuralNetworkOutputIndices(netIndex)
```

<a id="sym-94691"></a>

## RigLogicDNAReader::getNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 500 · function

```
std::uint16_t RigLogicDNAReader::getNeuralNetworkLayerCount(std::uint16_t netIndex) const
```

Возвращает результат Reader->getNeuralNetworkLayerCount с аргументами netIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает Reader->getNeuralNetworkLayerCount(netIndex)
```

<a id="sym-94692"></a>

## RigLogicDNAReader::getNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 504 · function

```
dna::ActivationFunction RigLogicDNAReader::getNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Возвращает результат Reader->getNeuralNetworkLayerActivationFunction с аргументами netIndex, layerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает Reader->getNeuralNetworkLayerActivationFunction(netIndex, layerIndex)
```

<a id="sym-94693"></a>

## RigLogicDNAReader::getNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 508 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Возвращает результат Reader->getNeuralNetworkLayerActivationFunctionParameters с аргументами netIndex, layerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает Reader->getNeuralNetworkLayerActivationFunctionParameters(netIndex, layerIndex)
```

<a id="sym-94694"></a>

## RigLogicDNAReader::getNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 512 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Возвращает результат Reader->getNeuralNetworkLayerBiases с аргументами netIndex, layerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает Reader->getNeuralNetworkLayerBiases(netIndex, layerIndex)
```

<a id="sym-94695"></a>

## RigLogicDNAReader::getNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 516 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Возвращает результат Reader->getNeuralNetworkLayerWeights с аргументами netIndex, layerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает Reader->getNeuralNetworkLayerWeights(netIndex, layerIndex)
```

<a id="sym-94696"></a>

## RigLogicDNAReader::getRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 522 · function

```
std::uint16_t RigLogicDNAReader::getRBFPoseCount() const
```

Возвращает результат Reader->getRBFPoseCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает Reader->getRBFPoseCount()
```

<a id="sym-94697"></a>

## RigLogicDNAReader::getRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 526 · function

```
dna::StringView RigLogicDNAReader::getRBFPoseName(std::uint16_t poseIndex) const
```

Возвращает результат Reader->getRBFPoseName с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает Reader->getRBFPoseName(poseIndex)
```

<a id="sym-94698"></a>

## RigLogicDNAReader::getRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 530 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getRBFPoseJointOutputIndices(std::uint16_t poseIndex) const
```

Возвращает результат Reader->getRBFPoseJointOutputIndices с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–533

```
532 Возвращает Reader->getRBFPoseJointOutputIndices(poseIndex)
```

<a id="sym-94699"></a>

## RigLogicDNAReader::getRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 534 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getRBFPoseBlendShapeChannelOutputIndices(std::uint16_t poseIndex) const
```

Возвращает результат Reader->getRBFPoseBlendShapeChannelOutputIndices с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает Reader->getRBFPoseBlendShapeChannelOutputIndices(poseIndex)
```

<a id="sym-94700"></a>

## RigLogicDNAReader::getRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 538 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getRBFPoseAnimatedMapOutputIndices(std::uint16_t poseIndex) const
```

Возвращает результат Reader->getRBFPoseAnimatedMapOutputIndices с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает Reader->getRBFPoseAnimatedMapOutputIndices(poseIndex)
```

<a id="sym-94701"></a>

## RigLogicDNAReader::getRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 542 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getRBFPoseJointOutputValues(std::uint16_t poseIndex) const
```

Возвращает результат Reader->getRBFPoseJointOutputValues с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает Reader->getRBFPoseJointOutputValues(poseIndex)
```

<a id="sym-94702"></a>

## RigLogicDNAReader::getRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 546 · function

```
float RigLogicDNAReader::getRBFPoseScale(std::uint16_t poseIndex) const
```

Возвращает результат Reader->getRBFPoseScale с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–549

```
548 Возвращает Reader->getRBFPoseScale(poseIndex)
```

<a id="sym-94703"></a>

## RigLogicDNAReader::getRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 550 · function

```
std::uint16_t RigLogicDNAReader::getRBFPoseControlCount() const
```

Возвращает результат Reader->getRBFPoseControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает Reader->getRBFPoseControlCount()
```

<a id="sym-94704"></a>

## RigLogicDNAReader::getRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 554 · function

```
dna::StringView RigLogicDNAReader::getRBFPoseControlName(std::uint16_t poseControlIndex) const
```

Возвращает результат Reader->getRBFPoseControlName с аргументами poseControlIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает Reader->getRBFPoseControlName(poseControlIndex)
```

<a id="sym-94705"></a>

## RigLogicDNAReader::getRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 558 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getRBFPoseInputControlIndices(std::uint16_t poseIndex) const
```

Возвращает результат Reader->getRBFPoseInputControlIndices с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает Reader->getRBFPoseInputControlIndices(poseIndex)
```

<a id="sym-94706"></a>

## RigLogicDNAReader::getRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 562 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getRBFPoseOutputControlIndices(std::uint16_t poseIndex) const
```

Возвращает результат Reader->getRBFPoseOutputControlIndices с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает Reader->getRBFPoseOutputControlIndices(poseIndex)
```

<a id="sym-94707"></a>

## RigLogicDNAReader::getRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 566 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getRBFPoseOutputControlWeights(std::uint16_t poseIndex) const
```

Возвращает результат Reader->getRBFPoseOutputControlWeights с аргументами poseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–569

```
568 Возвращает Reader->getRBFPoseOutputControlWeights(poseIndex)
```

<a id="sym-94708"></a>

## RigLogicDNAReader::getRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 570 · function

```
std::uint16_t RigLogicDNAReader::getRBFSolverCount() const
```

Возвращает результат Reader->getRBFSolverCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает Reader->getRBFSolverCount()
```

<a id="sym-94709"></a>

## RigLogicDNAReader::getRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 574 · function

```
std::uint16_t RigLogicDNAReader::getRBFSolverIndexListCount() const
```

Возвращает результат Reader->getRBFSolverIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает Reader->getRBFSolverIndexListCount()
```

<a id="sym-94710"></a>

## RigLogicDNAReader::getRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 578 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

Возвращает результат Reader->getRBFSolverIndicesForLOD с аргументами lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает Reader->getRBFSolverIndicesForLOD(lod)
```

<a id="sym-94711"></a>

## RigLogicDNAReader::getRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 582 · function

```
dna::StringView RigLogicDNAReader::getRBFSolverName(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverName с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает Reader->getRBFSolverName(solverIndex)
```

<a id="sym-94712"></a>

## RigLogicDNAReader::getRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 586 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getRBFSolverRawControlIndices(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverRawControlIndices с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает Reader->getRBFSolverRawControlIndices(solverIndex)
```

<a id="sym-94713"></a>

## RigLogicDNAReader::getRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 590 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getRBFSolverPoseIndices(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverPoseIndices с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает Reader->getRBFSolverPoseIndices(solverIndex)
```

<a id="sym-94714"></a>

## RigLogicDNAReader::getRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 594 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getRBFSolverRawControlValues(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverRawControlValues с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–597

```
596 Возвращает Reader->getRBFSolverRawControlValues(solverIndex)
```

<a id="sym-94715"></a>

## RigLogicDNAReader::getRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 598 · function

```
dna::RBFSolverType RigLogicDNAReader::getRBFSolverType(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverType с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает Reader->getRBFSolverType(solverIndex)
```

<a id="sym-94716"></a>

## RigLogicDNAReader::getRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 602 · function

```
float RigLogicDNAReader::getRBFSolverRadius(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverRadius с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–605

```
604 Возвращает Reader->getRBFSolverRadius(solverIndex)
```

<a id="sym-94717"></a>

## RigLogicDNAReader::getRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 606 · function

```
dna::AutomaticRadius RigLogicDNAReader::getRBFSolverAutomaticRadius(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverAutomaticRadius с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 606–609

```
608 Возвращает Reader->getRBFSolverAutomaticRadius(solverIndex)
```

<a id="sym-94718"></a>

## RigLogicDNAReader::getRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 610 · function

```
float RigLogicDNAReader::getRBFSolverWeightThreshold(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverWeightThreshold с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает Reader->getRBFSolverWeightThreshold(solverIndex)
```

<a id="sym-94719"></a>

## RigLogicDNAReader::getRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 614 · function

```
dna::RBFDistanceMethod RigLogicDNAReader::getRBFSolverDistanceMethod(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverDistanceMethod с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает Reader->getRBFSolverDistanceMethod(solverIndex)
```

<a id="sym-94720"></a>

## RigLogicDNAReader::getRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 618 · function

```
dna::RBFNormalizeMethod RigLogicDNAReader::getRBFSolverNormalizeMethod(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverNormalizeMethod с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает Reader->getRBFSolverNormalizeMethod(solverIndex)
```

<a id="sym-94721"></a>

## RigLogicDNAReader::getRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 622 · function

```
dna::RBFFunctionType RigLogicDNAReader::getRBFSolverFunctionType(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverFunctionType с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает Reader->getRBFSolverFunctionType(solverIndex)
```

<a id="sym-94722"></a>

## RigLogicDNAReader::getRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 626 · function

```
dna::TwistAxis RigLogicDNAReader::getRBFSolverTwistAxis(std::uint16_t solverIndex) const
```

Возвращает результат Reader->getRBFSolverTwistAxis с аргументами solverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–629

```
628 Возвращает Reader->getRBFSolverTwistAxis(solverIndex)
```

<a id="sym-94723"></a>

## RigLogicDNAReader::getJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 632 · function

```
dna::TranslationRepresentation RigLogicDNAReader::getJointTranslationRepresentation(std::uint16_t jointIndex) const
```

Возвращает результат Reader->getJointTranslationRepresentation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–635

```
634 Возвращает Reader->getJointTranslationRepresentation(jointIndex)
```

<a id="sym-94724"></a>

## RigLogicDNAReader::getJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 636 · function

```
dna::RotationRepresentation RigLogicDNAReader::getJointRotationRepresentation(std::uint16_t jointIndex) const
```

Возвращает результат Reader->getJointRotationRepresentation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–639

```
638 Возвращает Reader->getJointRotationRepresentation(jointIndex)
```

<a id="sym-94725"></a>

## RigLogicDNAReader::getJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 640 · function

```
dna::ScaleRepresentation RigLogicDNAReader::getJointScaleRepresentation(std::uint16_t jointIndex) const
```

Возвращает результат Reader->getJointScaleRepresentation с аргументами jointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–643

```
642 Возвращает Reader->getJointScaleRepresentation(jointIndex)
```

<a id="sym-94726"></a>

## RigLogicDNAReader::getTwistCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 646 · function

```
std::uint16_t RigLogicDNAReader::getTwistCount() const
```

Возвращает результат Reader->getTwistCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–649

```
648 Возвращает Reader->getTwistCount()
```

<a id="sym-94727"></a>

## RigLogicDNAReader::getTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 650 · function

```
dna::TwistAxis RigLogicDNAReader::getTwistSetupTwistAxis(std::uint16_t twistIndex) const
```

Возвращает результат Reader->getTwistSetupTwistAxis с аргументами twistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–653

```
652 Возвращает Reader->getTwistSetupTwistAxis(twistIndex)
```

<a id="sym-94728"></a>

## RigLogicDNAReader::getTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 654 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getTwistInputControlIndices(std::uint16_t twistIndex) const
```

Возвращает результат Reader->getTwistInputControlIndices с аргументами twistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–657

```
656 Возвращает Reader->getTwistInputControlIndices(twistIndex)
```

<a id="sym-94729"></a>

## RigLogicDNAReader::getTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 658 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getTwistOutputJointIndices(std::uint16_t twistIndex) const
```

Возвращает результат Reader->getTwistOutputJointIndices с аргументами twistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–661

```
660 Возвращает Reader->getTwistOutputJointIndices(twistIndex)
```

<a id="sym-94730"></a>

## RigLogicDNAReader::getTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 662 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getTwistBlendWeights(std::uint16_t twistIndex) const
```

Возвращает результат Reader->getTwistBlendWeights с аргументами twistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает Reader->getTwistBlendWeights(twistIndex)
```

<a id="sym-94731"></a>

## RigLogicDNAReader::getSwingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 666 · function

```
std::uint16_t RigLogicDNAReader::getSwingCount() const
```

Возвращает результат Reader->getSwingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает Reader->getSwingCount()
```

<a id="sym-94732"></a>

## RigLogicDNAReader::getSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 670 · function

```
dna::TwistAxis RigLogicDNAReader::getSwingSetupTwistAxis(std::uint16_t swingIndex) const
```

Возвращает результат Reader->getSwingSetupTwistAxis с аргументами swingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–673

```
672 Возвращает Reader->getSwingSetupTwistAxis(swingIndex)
```

<a id="sym-94733"></a>

## RigLogicDNAReader::getSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 674 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getSwingInputControlIndices(std::uint16_t swingIndex) const
```

Возвращает результат Reader->getSwingInputControlIndices с аргументами swingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает Reader->getSwingInputControlIndices(swingIndex)
```

<a id="sym-94734"></a>

## RigLogicDNAReader::getSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 678 · function

```
dna::ConstArrayView<std::uint16_t> RigLogicDNAReader::getSwingOutputJointIndices(std::uint16_t swingIndex) const
```

Возвращает результат Reader->getSwingOutputJointIndices с аргументами swingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–681

```
680 Возвращает Reader->getSwingOutputJointIndices(swingIndex)
```

<a id="sym-94735"></a>

## RigLogicDNAReader::getSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 682 · function

```
dna::ConstArrayView<float> RigLogicDNAReader::getSwingBlendWeights(std::uint16_t swingIndex) const
```

Возвращает результат Reader->getSwingBlendWeights с аргументами swingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–685

```
684 Возвращает Reader->getSwingBlendWeights(swingIndex)
```

<a id="sym-94736"></a>

## RigLogicDNAReader::getMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 688 · function

```
uint16 RigLogicDNAReader::getMLTypeCount() const
```

Возвращает результат Reader->getMLTypeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает Reader->getMLTypeCount()
```

<a id="sym-94737"></a>

## RigLogicDNAReader::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 693 · function

```
uint16 RigLogicDNAReader::getMLOperationSetCount(uint16 mlTypeIndex) const
```

Возвращает результат Reader->getMLOperationSetCount с аргументами mlTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–696

```
695 Возвращает Reader->getMLOperationSetCount(mlTypeIndex)
```

<a id="sym-94738"></a>

## RigLogicDNAReader::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 698 · function

```
uint16 RigLogicDNAReader::getMLOperationCount(uint16 mlTypeIndex,uint16 mlOperationSetIndex) const
```

Возвращает результат Reader->getMLOperationCount с аргументами mlTypeIndex, mlOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает Reader->getMLOperationCount(mlTypeIndex, mlOperationSetIndex)
```

<a id="sym-94739"></a>

## RigLogicDNAReader::getMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 703 · function

```
dna::MachineLearnedBehaviorOperationType RigLogicDNAReader::getMLOperationType(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

Возвращает результат Reader->getMLOperationType с аргументами mlTypeIndex, mlOperationSetIndex, mlOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–706

```
705 Возвращает Reader->getMLOperationType(mlTypeIndex, mlOperationSetIndex, mlOperationIndex)
```

<a id="sym-94740"></a>

## RigLogicDNAReader::getMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 708 · function

```
dna::ConstArrayView<uint32> RigLogicDNAReader::getMLOperationParameters(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

Возвращает результат Reader->getMLOperationParameters с аргументами mlTypeIndex, mlOperationSetIndex, mlOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–711

```
710 Возвращает Reader->getMLOperationParameters(mlTypeIndex, mlOperationSetIndex, mlOperationIndex)
```

<a id="sym-94741"></a>

## RigLogicDNAReader::getMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 713 · function

```
dna::ConstArrayView<uint16> RigLogicDNAReader::getMLOperationDependencyOperationSetIndices(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

Возвращает результат Reader->getMLOperationDependencyOperationSetIndices с аргументами mlTypeIndex, mlOperationSetIndex, mlOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 713–716

```
715 Возвращает Reader->getMLOperationDependencyOperationSetIndices(mlTypeIndex, mlOperationSetIndex, mlOperationIndex)
```

<a id="sym-94742"></a>

## RigLogicDNAReader::getMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 718 · function

```
dna::ConstArrayView<uint16> RigLogicDNAReader::getMLOperationDependencyOperationIndices(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 mlOperationIndex) const
```

Возвращает результат Reader->getMLOperationDependencyOperationIndices с аргументами mlTypeIndex, mlOperationSetIndex, mlOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–721

```
720 Возвращает Reader->getMLOperationDependencyOperationIndices(mlTypeIndex, mlOperationSetIndex, mlOperationIndex)
```

<a id="sym-94743"></a>

## RigLogicDNAReader::getMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 723 · function

```
uint16 RigLogicDNAReader::getMLOperationIndexListCount(uint16 mlTypeIndex,uint16 mlOperationSetIndex) const
```

Возвращает результат Reader->getMLOperationIndexListCount с аргументами mlTypeIndex, mlOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 723–726

```
725 Возвращает Reader->getMLOperationIndexListCount(mlTypeIndex, mlOperationSetIndex)
```

<a id="sym-94744"></a>

## RigLogicDNAReader::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 728 · function

```
dna::ConstArrayView<uint16> RigLogicDNAReader::getMLOperationIndicesForLOD(uint16 mlTypeIndex,uint16 mlOperationSetIndex,uint16 lod) const
```

Возвращает результат Reader->getMLOperationIndicesForLOD с аргументами mlTypeIndex, mlOperationSetIndex, lod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает Reader->getMLOperationIndicesForLOD(mlTypeIndex, mlOperationSetIndex, lod)
```

<a id="sym-94745"></a>

## RigLogicDNAReader::getMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 733 · function

```
dna::ConstArrayView<uint16> RigLogicDNAReader::getMLJointsInputIndices() const
```

Возвращает результат Reader->getMLJointsInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–736

```
735 Возвращает Reader->getMLJointsInputIndices()
```

<a id="sym-94746"></a>

## RigLogicDNAReader::getMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 738 · function

```
dna::ConstArrayView<uint16> RigLogicDNAReader::getMLJointsOutputIndices() const
```

Возвращает результат Reader->getMLJointsOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–741

```
740 Возвращает Reader->getMLJointsOutputIndices()
```

<a id="sym-94747"></a>

## RigLogicDNAReader::getMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 743 · function

```
dna::ConstArrayView<uint16> RigLogicDNAReader::getMLJointsParameterKeys() const
```

Возвращает результат Reader->getMLJointsParameterKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–746

```
745 Возвращает Reader->getMLJointsParameterKeys()
```

<a id="sym-94748"></a>

## RigLogicDNAReader::getMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 748 · function

```
dna::ConstArrayView<uint16> RigLogicDNAReader::getMLJointsParameterValues() const
```

Возвращает результат Reader->getMLJointsParameterValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–751

```
750 Возвращает Reader->getMLJointsParameterValues()
```

<a id="sym-94749"></a>

## RigLogicDNAReader::unload

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 754 · function

```
void RigLogicDNAReader::unload(dna::DataLayer Layer)
```

AST · строки 754–757

```
756 Вызывает ensureMsgf(false, TEXT("Assets are not unloadable"))
```

<a id="sym-94750"></a>

## RigLogicDNAReader::destroy

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicDNAReader.cpp, строка 759 · function

```
void RigLogicDNAReader::destroy(dna::Reader * Pointer)
```

AST · строки 759–761

```
760 Пустое тело функции.
```

<a id="sym-94751"></a>

## FRigLogicMemoryStream::FRigLogicMemoryStream

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.cpp, строка 7 · function

```
FRigLogicMemoryStream::FRigLogicMemoryStream(TArray<uint8> * Buffer)
```

Выполняет присваивание BitStreamBuffer из Buffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в BitStreamBuffer значение Buffer
```

<a id="sym-94752"></a>

## FRigLogicMemoryStream::seek

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.cpp, строка 12 · function

```
void FRigLogicMemoryStream::seek(std::uint64_t Position)
```

AST · строки 12–16

```
14 Вызывает ensure(Position <= static_cast<std::uint64_t>(static_cast<size_t>(-1)))
15 Записывает в PositionInBuffer значение static_cast<size_t>(Position)
```

<a id="sym-94753"></a>

## FRigLogicMemoryStream::tell

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.cpp, строка 18 · function

```
std::uint64_t FRigLogicMemoryStream::tell()
```

AST · строки 18–21

```
20 Возвращает PositionInBuffer
```

<a id="sym-94754"></a>

## FRigLogicMemoryStream::open

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.cpp, строка 23 · function

```
void FRigLogicMemoryStream::open()
```

Выполняет присваивание PositionInBuffer из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в PositionInBuffer значение 0
```

<a id="sym-94755"></a>

## FRigLogicMemoryStream::read

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.cpp, строка 28 · function

```
size_t FRigLogicMemoryStream::read(char * ReadToBuffer,size_t Size)
```

AST · строки 28–33

```
30 Вызывает FMemory::Memcpy(ReadToBuffer, BitStreamBuffer->GetData() + PositionInBuffer, Size)
31 Записывает в PositionInBuffer значение PositionInBuffer + Size
32 Возвращает Size
```

<a id="sym-94756"></a>

## FRigLogicMemoryStream::read

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.cpp, строка 35 · function

```
size_t FRigLogicMemoryStream::read(Writable * Destination,size_t Size)
```

AST · строки 35–40

```
37 Вызывает Destination->write(reinterpret_cast<char*>(BitStreamBuffer->GetData() + PositionInBuffer), Size)
38 Записывает в PositionInBuffer значение PositionInBuffer + Size
39 Возвращает Size
```

<a id="sym-94757"></a>

## FRigLogicMemoryStream::write

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.cpp, строка 42 · function

```
size_t FRigLogicMemoryStream::write(const char * WriteFromBuffer,size_t Size)
```

AST · строки 42–48

```
44 Вызывает Grow(PositionInBuffer + Size)
45 Вызывает FMemory::Memcpy(BitStreamBuffer->GetData() + PositionInBuffer, WriteFromBuffer, Size)
46 Записывает в PositionInBuffer значение PositionInBuffer + Size
47 Возвращает Size
```

<a id="sym-94758"></a>

## FRigLogicMemoryStream::write

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.cpp, строка 50 · function

```
size_t FRigLogicMemoryStream::write(Readable * Source,size_t Size)
```

AST · строки 50–56

```
52 Вызывает Grow(PositionInBuffer + Size)
53 Вызывает Source->read(reinterpret_cast<char*>(BitStreamBuffer->GetData() + PositionInBuffer), Size)
54 Записывает в PositionInBuffer значение PositionInBuffer + Size
55 Возвращает Size
```

<a id="sym-94759"></a>

## FRigLogicMemoryStream::size

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.cpp, строка 58 · function

```
std::uint64_t FRigLogicMemoryStream::size()
```

AST · строки 58–63

```
60 Объявляет — const int32 Count = BitStreamBuffer->Num();
61 Вызывает ensure(Count >= 0)
62 Возвращает static_cast<std::uint64_t>(Count)
```

<a id="sym-94760"></a>

## FRigLogicMemoryStream::Grow

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.cpp, строка 65 · function

```
void FRigLogicMemoryStream::Grow(size_t NewSize)
```

AST · строки 65–74

```
67 Объявляет — const int32 BufferSize = BitStreamBuffer->Num();
68 Вызывает ensure(BufferSize >= 0)
69 Если (NewSize > static_cast<size_t>(BufferSize))
71   Объявляет — const int32 Difference = NewSize - BufferSize;
72   Вызывает BitStreamBuffer->AddUninitialized(Difference)
```

<a id="sym-94761"></a>

## FRigLogicMemoryStream::FRigLogicMemoryStream

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.h, строка 16 · prototype

```
FRigLogicMemoryStream::FRigLogicMemoryStream(TArray<uint8> * Buffer)
```

[Разбор связанной реализации](symbols-0095.md#sym-94751)

Комментарий исходника

```
The buffer is not copied, the pointer to it is stored inside this object*
```

<a id="sym-94762"></a>

## FRigLogicMemoryStream::seek

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.h, строка 18 · prototype

```
void FRigLogicMemoryStream::seek(std::uint64_t Position)
```

[Разбор связанной реализации](symbols-0095.md#sym-94752)

<a id="sym-94763"></a>

## FRigLogicMemoryStream::tell

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.h, строка 19 · prototype

```
std::uint64_t FRigLogicMemoryStream::tell()
```

[Разбор связанной реализации](symbols-0095.md#sym-94753)

<a id="sym-94764"></a>

## FRigLogicMemoryStream::open

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.h, строка 20 · prototype

```
void FRigLogicMemoryStream::open()
```

[Разбор связанной реализации](symbols-0095.md#sym-94754)

<a id="sym-94765"></a>

## FRigLogicMemoryStream::close

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.h, строка 21 · function

```
void FRigLogicMemoryStream::close()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-94766"></a>

## FRigLogicMemoryStream::read

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.h, строка 22 · prototype

```
size_t FRigLogicMemoryStream::read(char * ReadToBuffer,size_t Size)
```

[Разбор связанной реализации](symbols-0095.md#sym-94755)

<a id="sym-94767"></a>

## FRigLogicMemoryStream::read

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.h, строка 23 · prototype

```
size_t FRigLogicMemoryStream::read(Writable * Destination,size_t Size)
```

[Разбор связанной реализации](symbols-0095.md#sym-94756)

<a id="sym-94768"></a>

## FRigLogicMemoryStream::write

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.h, строка 24 · prototype

```
size_t FRigLogicMemoryStream::write(const char * WriteFromBuffer,size_t Size)
```

[Разбор связанной реализации](symbols-0095.md#sym-94757)

<a id="sym-94769"></a>

## FRigLogicMemoryStream::write

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.h, строка 25 · prototype

```
size_t FRigLogicMemoryStream::write(Readable * Source,size_t Size)
```

[Разбор связанной реализации](symbols-0095.md#sym-94758)

<a id="sym-94770"></a>

## FRigLogicMemoryStream::size

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.h, строка 26 · prototype

```
std::uint64_t FRigLogicMemoryStream::size()
```

[Разбор связанной реализации](symbols-0095.md#sym-94759)

<a id="sym-94771"></a>

## FRigLogicMemoryStream::Grow

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicMemoryStream.h, строка 29 · prototype

```
void FRigLogicMemoryStream::Grow(size_t NewSize)
```

[Разбор связанной реализации](symbols-0095.md#sym-94760)

<a id="sym-94772"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicModule.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogRigLogic)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-94773"></a>

## FRigLogicModule::StartupModule

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicModule.cpp, строка 19 · function

```
void FRigLogicModule::StartupModule()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-94774"></a>

## FRigLogicModule::ShutdownModule

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigLogicModule.cpp, строка 24 · function

```
void FRigLogicModule::ShutdownModule()
```

AST · строки 24–27

```
25 Пустое тело функции.
```

<a id="sym-94775"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogRigLogicUnit)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-94776"></a>

## ConstructCurveName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 27 · function

```
FString ConstructCurveName(const FString & NameToSplit,const FString & FormatString)
```

AST · строки 27–49

```
36 Объявляет — FString ObjectName, AttributeName;
37 Если (!NameToSplit.Split(".", &ObjectName, &AttributeName))
40   Вызывает UE_LOGF(LogRigLogicUnit, Error, "RigUnit_R: Missing '.' in '%ls'", *NameToSplit)
42   Возвращает TEXT("")
45 Объявляет — FString CurveName = FormatString;
46 Записывает в CurveName значение CurveName.Replace(TEXT("<obj>"), *ObjectName)
47 Записывает в CurveName значение CurveName.Replace(TEXT("<attr>"), *AttributeName)
48 Возвращает CurveName
```

<a id="sym-94777"></a>

## FRigUnit_RigLogic_Data::FRigUnit_RigLogic_Data

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 51 · function

```
FRigUnit_RigLogic_Data::FRigUnit_RigLogic_Data()
```

AST · строки 51–57

```
52 Инициализирует — : SkelMeshComponent(nullptr) , LocalRigRuntimeContext(nullptr) , RigInstance(nullptr) , CurrentLOD(0)
56 Пустое тело функции.
```

<a id="sym-94778"></a>

## FRigUnit_RigLogic_Data::~FRigUnit_RigLogic_Data

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 59 · function

```
FRigUnit_RigLogic_Data::~FRigUnit_RigLogic_Data()
```

Выполняет присваивание LocalRigRuntimeContext из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в LocalRigRuntimeContext значение nullptr
```

<a id="sym-94779"></a>

## FRigUnit_RigLogic_Data::FRigUnit_RigLogic_Data

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 64 · function

```
FRigUnit_RigLogic_Data::FRigUnit_RigLogic_Data(const FRigUnit_RigLogic_Data & Other)
```

AST · строки 64–67

```
66 Записывает в *this значение Other
```

<a id="sym-94780"></a>

## FRigUnit_RigLogic_Data::operator =

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 69 · function

```
FRigUnit_RigLogic_Data & FRigUnit_RigLogic_Data::operator =(const FRigUnit_RigLogic_Data & Other)
```

Границы Ctags · строки 69–83

```
71 Записывает в SkelMeshComponent значение Other.SkelMeshComponent
72 Записывает в LocalRigRuntimeContext значение nullptr
73 Записывает в RigInstance значение nullptr
74 Записывает в InputCurveIndices значение Other.InputCurveIndices
75 Записывает в MLMaskCurveIndices значение Other.MLMaskCurveIndices
76 Записывает в HierarchyBoneIndices значение Other.HierarchyBoneIndices
77 Записывает в MorphTargetCurveIndices значение Other.MorphTargetCurveIndices
78 Записывает в BlendShapeIndices значение Other.BlendShapeIndices
79 Записывает в CurveElementIndicesForAnimMaps значение Other.CurveElementIndicesForAnimMaps
80 Записывает в RigLogicIndicesForAnimMaps значение Other.RigLogicIndicesForAnimMaps
81 Записывает в CurrentLOD значение Other.CurrentLOD
82 Возвращает *this
```

<a id="sym-94781"></a>

## FRigUnit_RigLogic_Data::IsRigLogicInitialized

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 85 · function

```
bool FRigUnit_RigLogic_Data::IsRigLogicInitialized()
```

AST · строки 85–88

```
87 Возвращает (LocalRigRuntimeContext != nullptr) && LocalRigRuntimeContext->RigLogic.IsValid() && RigInstance.IsValid()
```

<a id="sym-94782"></a>

## FRigUnit_RigLogic_Data::InitializeRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 90 · function

```
void FRigUnit_RigLogic_Data::InitializeRigLogic(const URigHierarchy * InHierarchy,TSharedPtr<FSharedRigRuntimeContext> NewContext)
```

AST с фрагментами · строки 90–139

```
92 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
93 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_InitializeRigLogic)
95 Если (!NewContext.IsValid())
97   Вызывает UE_LOGF(LogRigLogicUnit, Warning, "No valid DNA file found, abort initialization.")
98   Завершает вызов без значения
101 Если (LocalRigRuntimeContext != NewContext)
103   Записывает в LocalRigRuntimeContext значение NewContext
104   Записывает в RigInstance значение nullptr
107 Если (!RigInstance.IsValid())
109   Записывает в RigInstance значение MakeUnique<FRigInstance>(LocalRigRuntimeContext->RigLogic.Get())
110   Вызывает RigInstance->SetLOD(CurrentLOD)
111   Записывает в CurrentLOD значение RigInstance->GetLOD()
113   Объявляет — const FRigLogicConfiguration& RigLogicConfig = LocalRigRuntimeContext->RigLogic->GetConfiguration();
115   Если (RigLogicConfig.LoadJoints)
117     Вызывает MapJoints(InHierarchy)
119   Если (RigLogicConfig.LoadTwistSwingBehavior || RigLogicConfig.LoadRBFBehavior)
121     Вызывает MapDriverJoints(InHierarchy)
124   Вызывает MapInputCurveIndices(InHierarchy)
126   Если (RigLogicConfig.LoadMachineLearnedBehavior)
128     Вызывает MapMLMaskCurveIndices(InHierarchy)
130   Если (RigLogicConfig.LoadBlendShapes)
132     Вызывает MapMorphTargets(InHierarchy)
134   Если (RigLogicConfig.LoadAnimatedMaps)
136     Вызывает MapMaskMultipliers(InHierarchy)
```

<a id="sym-94783"></a>

## FRigUnit_RigLogic_Data::MapInputCurveIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 142 · function

```
void FRigUnit_RigLogic_Data::MapInputCurveIndices(const URigHierarchy * InHierarchy)
```

AST с фрагментами · строки 142–162

```
144 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
145 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_MapInputCurveIndices)
147 Объявляет — const IDNAReader* DNABehavior = LocalRigRuntimeContext->DNAReader.Get();
148 Объявляет — const uint32 ControlCount = DNABehavior->GetRawControlCount();
149 Вызывает InputCurveIndices.Reset(ControlCount)
150 Цикл — for (uint32_t ControlIndex = 0; ControlIndex < ControlCount; ++ControlIndex)
152   Объявляет — const FString DNAControlName = DNABehavior->GetRawControlName(ControlIndex);
153   Объявляет — const FString AnimatedControlName = ConstructCurveName(DNAControlName, TEXT("<obj>_<attr>"));
154   Если (AnimatedControlName == TEXT(""))
156     Завершает вызов без значения
158   Объявляет — const FName ControlFName(*AnimatedControlName);
159   Объявляет — const int32 CurveIndex = InHierarchy ? InHierarchy->GetIndex(FRigElementKey(ControlFName, ERigElementType::Curve)) : INDEX_NONE;
160   Вызывает InputCurveIndices.Add(CurveIndex)
```

<a id="sym-94784"></a>

## FRigUnit_RigLogic_Data::MapMLMaskCurveIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 164 · function

```
void FRigUnit_RigLogic_Data::MapMLMaskCurveIndices(const URigHierarchy * InHierarchy)
```

AST с фрагментами · строки 164–187

```
166 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
167 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_MapMLMaskCurveIndices)
169 Объявляет — const IDNAReader* DNABehavior = LocalRigRuntimeContext->DNAReader.Get();
171 Вызывает MLMaskCurveIndices.Empty()
173 Объявляет — const uint16 MeshCount = DNABehavior->GetMeshCount();
174 Цикл — for (uint16 MeshIndex = 0; MeshIndex < MeshCount; ++MeshIndex)
176   Объявляет — const uint16 MeshRegionCount = DNABehavior->GetMeshRegionCount(MeshIndex);
177   Вызывает MLMaskCurveIndices.Reserve(MLMaskCurveIndices.Num() + MeshRegionCount)
178   Цикл — for (uint16 RegionIndex = 0; RegionIndex < MeshRegionCount; ++RegionIndex)
180     Объявляет — const FString& MeshRegionName = DNABehavior->GetMeshRegionName(MeshIndex, RegionIndex);
181     Объявляет — const FString MaskCurveName = TEXT("CTRL_ML_") + MeshRegionName;
182     Объявляет — const FName CurveFName(*MaskCurveName);
183     Объявляет — const int32 CurveIndex = InHierarchy ? InHierarchy->GetIndex(FRigElementKey(CurveFName, ERigElementType::Curve)) : INDEX_NONE;
184     Вызывает MLMaskCurveIndices.Add(CurveIndex)
```

<a id="sym-94785"></a>

## FRigUnit_RigLogic_Data::MapJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 189 · function

```
void FRigUnit_RigLogic_Data::MapJoints(const URigHierarchy * Hierarchy)
```

AST с фрагментами · строки 189–204

```
191 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
192 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_MapJoints)
194 Объявляет — const IDNAReader* DNABehavior = LocalRigRuntimeContext->DNAReader.Get();
195 Объявляет — const uint16 JointCount = DNABehavior->GetJointCount();
196 Вызывает HierarchyBoneIndices.Reset(JointCount)
197 Цикл — for (uint16 JointIndex = 0; JointIndex < JointCount ; ++JointIndex)
199   Объявляет — const FString RLJointName = DNABehavior->GetJointName(JointIndex);
200   Объявляет — const FName JointFName = FName(*RLJointName);
201   Объявляет — const int32 BoneIndex = Hierarchy->GetIndex(FRigElementKey(JointFName, ERigElementType::Bone));
202   Вызывает HierarchyBoneIndices.Add(BoneIndex)
```

<a id="sym-94786"></a>

## FRigUnit_RigLogic_Data::MapDriverJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 206 · function

```
void FRigUnit_RigLogic_Data::MapDriverJoints(const URigHierarchy * Hierarchy)
```

AST с фрагментами · строки 206–281

```
208 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
209 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_MapDriverJoints)
211 Объявляет — const IDNAReader* DNABehavior = LocalRigRuntimeContext->DNAReader.Get();
213 Объявляет — auto FindJointIndex = [DNABehavior](const FString& JointName) { const uint16 JointCount = DNABehavior->GetJointCount(); for (uint16 JointIndex = 0; JointIndex < JointCount; ++JointIndex) { const FString& RLJointName = DNABehavior->GetJointName(JointIndex); if (RLJointName == JointName) { return JointIndex; } } return static_cast<uint16>(-1); };
227 Объявляет — const uint32 ControlCount = DNABehavior->GetRawControlCount();
228 Вызывает DriverJointsToControlAttributesMap.Empty()
231 Вызывает DriverJointsToControlAttributesMap.Reserve(ControlCount / 4)
232 Цикл — for (uint32_t ControlIndex = 0; ControlIndex < ControlCount; ++ControlIndex)
234   Объявляет — const FString DriverJointAttrName = DNABehavior->GetRawControlName(ControlIndex);
235   Если (DriverJointAttrName.Len() < 2)
237     Переходит к следующей итерации — continue;
240   Объявляет — const FString DriverJointName = DriverJointAttrName.Mid(0, DriverJointAttrName.Len() - 2);
241   Объявляет — const FName BoneName = FName(*DriverJointName);
242   Объявляет — const int32 BoneIndex = Hierarchy->GetIndex(FRigElementKey(BoneName, ERigElementType::Bone));
243   Если (BoneIndex == INDEX_NONE)
247     Переходит к следующей итерации — continue;
250   Объявляет — int32 MappingIndex = DriverJointsToControlAttributesMap.FindLastByPredicate([BoneIndex](const FBoneIndexControlAttributeMapping& Element) { return Element.BoneIndex == BoneIndex; });
254   Если (MappingIndex == INDEX_NONE)
256     Объявляет — FBoneIndexControlAttributeMapping NewMapping{BoneIndex, INDEX_NONE, INDEX_NONE , INDEX_NONE , INDEX_NONE, INDEX_NONE};
258     Записывает в MappingIndex значение DriverJointsToControlAttributesMap.Add(NewMapping)
261   Объявляет — FBoneIndexControlAttributeMapping& Mapping = DriverJointsToControlAttributesMap[MappingIndex];
262   Записывает в Mapping.DNAJointIndex значение FindJointIndex(DriverJointName)
264   Если (DriverJointAttrName.EndsWith(TEXT(".x")))
266     Записывает в Mapping.RotationX значение ControlIndex
268   Иначе
268     Если (DriverJointAttrName.EndsWith(TEXT(".y")))
270       Записывает в Mapping.RotationY значение ControlIndex
272     Иначе
272       Если (DriverJointAttrName.EndsWith(TEXT(".z")))
274         Записывает в Mapping.RotationZ значение ControlIndex
276       Иначе
276         Если (DriverJointAttrName.EndsWith(TEXT(".w")))
278           Записывает в Mapping.RotationW значение ControlIndex
```

<a id="sym-94787"></a>

## FRigUnit_RigLogic_Data::MapDriverJoints::__anona8dbd6d50102

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 214 · function

```
FRigUnit_RigLogic_Data::MapDriverJoints::__anona8dbd6d50102(const FString& JointName)
```

Лямбда AST · строки 214–225

```
213 Захват лямбды — [DNABehavior]
215 Объявляет — const uint16 JointCount = DNABehavior->GetJointCount();
216 Цикл — for (uint16 JointIndex = 0; JointIndex < JointCount; ++JointIndex)
218   Объявляет — const FString& RLJointName = DNABehavior->GetJointName(JointIndex);
219   Если (RLJointName == JointName)
221     Возвращает JointIndex
224 Возвращает static_cast<uint16>(-1)
```

<a id="sym-94788"></a>

## FRigUnit_RigLogic_Data::MapDriverJoints::__anona8dbd6d50202

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 251 · function

```
FRigUnit_RigLogic_Data::MapDriverJoints::__anona8dbd6d50202(const FBoneIndexControlAttributeMapping& Element)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [BoneIndex]
252 Возвращает Element.BoneIndex == BoneIndex
```

<a id="sym-94789"></a>

## FRigUnit_RigLogic_Data::MapMorphTargets

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 283 · function

```
void FRigUnit_RigLogic_Data::MapMorphTargets(const URigHierarchy * InHierarchy)
```

AST с фрагментами · строки 283–316

```
285 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
286 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_MapMorphTargets)
288 Объявляет — const IDNAReader* DNABehavior = LocalRigRuntimeContext->DNAReader.Get();
289 Объявляет — const uint16 LODCount = DNABehavior->GetLODCount();
291 Вызывает MorphTargetCurveIndices.Reset()
292 Вызывает MorphTargetCurveIndices.AddDefaulted(LODCount)
293 Вызывает BlendShapeIndices.Reset()
294 Вызывает BlendShapeIndices.AddDefaulted(LODCount)
296 Цикл — for (uint16 LodIndex = 0; LodIndex < LODCount; ++LodIndex)
298   Объявляет — TArrayView<const uint16> BlendShapeChannelIndicesForLOD = DNABehavior->GetMeshBlendShapeChannelMappingIndicesForLOD(LodIndex);
300   Вызывает MorphTargetCurveIndices[LodIndex].Values.Reserve(BlendShapeChannelIndicesForLOD.Num())
301   Вызывает BlendShapeIndices[LodIndex].Values.Reserve(BlendShapeChannelIndicesForLOD.Num())
302   Перебор — for (uint16 MappingIndex: BlendShapeChannelIndicesForLOD)
304     Объявляет — const FMeshBlendShapeChannelMapping Mapping = DNABehavior->GetMeshBlendShapeChannelMapping(MappingIndex);
305     Объявляет — const uint16 BlendShapeIndex = Mapping.BlendShapeChannelIndex;
306     Объявляет — const uint16 MeshIndex = Mapping.MeshIndex;
307     Объявляет — const FString BlendShapeStr = DNABehavior->GetBlendShapeChannelName(BlendShapeIndex);
308     Объявляет — const FString MeshStr = DNABehavior->GetMeshName(MeshIndex);
309     Объявляет — const FString MorphTargetStr = MeshStr + TEXT("__") + BlendShapeStr;
310     Объявляет — const FName MorphTargetName(*MorphTargetStr);
311     Объявляет — const int32 MorphTargetIndex = InHierarchy->GetIndex(FRigElementKey(MorphTargetName, ERigElementType::Curve));
312     Вызывает MorphTargetCurveIndices[LodIndex].Values.Add(MorphTargetIndex)
313     Вызывает BlendShapeIndices[LodIndex].Values.Add(Mapping.BlendShapeChannelIndex)
```

<a id="sym-94790"></a>

## FRigUnit_RigLogic_Data::MapMaskMultipliers

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 318 · function

```
void FRigUnit_RigLogic_Data::MapMaskMultipliers(const URigHierarchy * InHierarchy)
```

AST с фрагментами · строки 318–349

```
320 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
321 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_MapMaskMultipliers)
323 Объявляет — const IDNAReader* DNABehavior = LocalRigRuntimeContext->DNAReader.Get();
324 Объявляет — const uint16 LODCount = DNABehavior->GetLODCount();
325 Вызывает CurveElementIndicesForAnimMaps.Reset()
326 Вызывает CurveElementIndicesForAnimMaps.AddDefaulted(LODCount)
328 Вызывает RigLogicIndicesForAnimMaps.Reset()
329 Вызывает RigLogicIndicesForAnimMaps.AddDefaulted(LODCount)
331 Цикл — for (uint16 LodIndex = 0; LodIndex < LODCount; ++LodIndex)
333   Объявляет — TArrayView<const uint16> AnimMapIndicesPerLOD = DNABehavior->GetAnimatedMapIndicesForLOD(LodIndex);
334   Вызывает CurveElementIndicesForAnimMaps[LodIndex].Values.Reserve(AnimMapIndicesPerLOD.Num())
335   Вызывает RigLogicIndicesForAnimMaps[LodIndex].Values.Reserve(AnimMapIndicesPerLOD.Num())
336   Перебор — for (uint16 AnimMapIndexPerLOD: AnimMapIndicesPerLOD)
338     Объявляет — const FString AnimMapNameFStr = DNABehavior->GetAnimatedMapName(AnimMapIndexPerLOD);
339     Объявляет — const FString MaskMultiplierNameStr = ConstructCurveName(AnimMapNameFStr, TEXT("<obj>_<attr>"));
340     Если (MaskMultiplierNameStr == "")
341       Завершает вызов без значения
343     Объявляет — const FName MaskMultiplierFName(*MaskMultiplierNameStr);
344     Объявляет — const int32 CurveIndex = InHierarchy->GetIndex(FRigElementKey(MaskMultiplierFName, ERigElementType::Curve));
345     Вызывает CurveElementIndicesForAnimMaps[LodIndex].Values.Add(CurveIndex)
346     Вызывает RigLogicIndicesForAnimMaps[LodIndex].Values.Add(AnimMapIndexPerLOD)
```

<a id="sym-94791"></a>

## FRigUnit_RigLogic_Data::CalculateRigLogic

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 351 · function

```
void FRigUnit_RigLogic_Data::CalculateRigLogic(const URigHierarchy * InHierarchy,TArrayView<const float> NeutralJointValues)
```

AST с фрагментами · строки 351–416

```
353 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
354 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_Calculate)
357 Вызывает RigInstance->SetLOD(CurrentLOD)
358 Записывает в CurrentLOD значение RigInstance->GetLOD()
360 Объявляет — const int32 RawControlCount = RigInstance->GetRawControlCount();
361 Цикл — for (int32 ControlIndex = 0; ControlIndex < RawControlCount; ++ControlIndex)
363   Объявляет — const uint32 CurveIndex = InputCurveIndices[ControlIndex];
364   Объявляет — const float Value = InHierarchy->GetCurveValue(CurveIndex);
365   Вызывает RigInstance->SetRawControl(ControlIndex, FMath::Clamp(Value, 0.0, 1.0))
368 Объявляет — const FRigLogicConfiguration& RigLogicConfig = LocalRigRuntimeContext->RigLogic->GetConfiguration();
369 Если (RigLogicConfig.LoadRBFBehavior || RigLogicConfig.LoadTwistSwingBehavior)
371   Цикл — for (int32 MappingIndex = 0; MappingIndex < DriverJointsToControlAttributesMap.Num(); ++MappingIndex)
373     Объявляет — const FBoneIndexControlAttributeMapping& Mapping = DriverJointsToControlAttributesMap[MappingIndex];
374     Объявляет — const FTransform& PoseTransform = InHierarchy->GetLocalTransform(Mapping.BoneIndex);
377     Объявляет — const FQuat Rotation = PoseTransform.GetRotation();
378     Объявляет — const int32 AttrIndex = Mapping.DNAJointIndex * MAX_ATTRS_PER_JOINT;
379     Объявляет — const tdm::fquat NeutralRotation{ NeutralJointValues[AttrIndex + 3], NeutralJointValues[AttrIndex + 4], NeutralJointValues[AttrIndex + 5], NeutralJointValues[AttrIndex + 6] };
380     Объявляет — const tdm::fquat AbsPoseRotation{ static_cast<float>(Rotation.X), static_cast<float>(Rotation.Y), static_cast<float>(Rotation.Z), static_cast<float>(Rotation.W) };
381     Объявляет — const tdm::fquat DeltaPoseRotation = tdm::inverse(NeutralRotation) * AbsPoseRotation;
383     Если (Mapping.RotationX != INDEX_NONE)
385       Вызывает RigInstance->SetRawControl(Mapping.RotationX, DeltaPoseRotation.x)
387     Если (Mapping.RotationY != INDEX_NONE)
389       Вызывает RigInstance->SetRawControl(Mapping.RotationY, DeltaPoseRotation.y)
391     Если (Mapping.RotationZ != INDEX_NONE)
393       Вызывает RigInstance->SetRawControl(Mapping.RotationZ, DeltaPoseRotation.z)
395     Если (Mapping.RotationW != INDEX_NONE)
397       Вызывает RigInstance->SetRawControl(Mapping.RotationW, DeltaPoseRotation.w)
402 Если (RigLogicConfig.LoadMachineLearnedBehavior)
404   Объявляет — TArrayView<float> MaskBuffer = RigInstance->GetMLMaskValues();
405   Цикл — for (int32 MaskIndex = 0; MaskIndex < MLMaskCurveIndices.Num(); ++MaskIndex)
407     Объявляет — const int32 CurveIndex = MLMaskCurveIndices[MaskIndex];
408     Если (InHierarchy->IsCurveValueSetByIndex(CurveIndex))
410       Записывает в MaskBuffer[MaskIndex] значение InHierarchy->GetCurveValue(CurveIndex)
415 Вызывает LocalRigRuntimeContext->RigLogic->Calculate(RigInstance.Get())
```

<a id="sym-94792"></a>

## FRigUnit_RigLogic_Data::UpdateJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 418 · function

```
void FRigUnit_RigLogic_Data::UpdateJoints(URigHierarchy * Hierarchy,TArrayView<const float> NeutralJointValues,TArrayView<const float> DeltaJointValues)
```

AST с фрагментами · строки 418–441

```
420 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
421 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_UpdateJoints)
423 Объявляет — const float* N = NeutralJointValues.GetData();
424 Объявляет — const float* D = DeltaJointValues.GetData();
426 Перебор — for (const uint16 JointIndex : LocalRigRuntimeContext->VariableJointIndicesPerLOD[CurrentLOD].Values)
428   Объявляет — const int32 BoneIndex = HierarchyBoneIndices[JointIndex];
429   Если (BoneIndex != INDEX_NONE)
431     Объявляет — const uint16 AttrIndex = JointIndex * MAX_ATTRS_PER_JOINT;
432     Объявляет — const FTransform Transform { FQuat(N[AttrIndex + 3], N[AttrIndex + 4], N[AttrIndex + 5], N[AttrIndex + 6]) * FQuat(D[AttrIndex + 3], D[AttrIndex + 4], D[AttrIndex + 5], D[AttrIndex + 6]), FVector((N[AttrIndex + 0] + D[AttrIndex + 0]), (N[AttrIndex + 1] + D[AttrIndex + 1]), (N[AttrIndex + 2] + D[AttrIndex + 2])), FVector((N[AttrIndex + 7] + D[AttrIndex + 7]), (N[AttrIndex + 8] + D[AttrIndex + 8]), (N[AttrIndex + 9] + D[AttrIndex + 9])) };
438     Вызывает Hierarchy->SetLocalTransform(BoneIndex, Transform)
```

<a id="sym-94793"></a>

## FRigUnit_RigLogic_Data::UpdateBlendShapeCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 443 · function

```
void FRigUnit_RigLogic_Data::UpdateBlendShapeCurves(URigHierarchy * InHierarchy,TArrayView<const float> BlendShapeValues)
```

AST с фрагментами · строки 443–471

```
445 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
446 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_UpdateBlendShapeCurves)
449 Если (BlendShapeIndices.IsValidIndex(CurrentLOD) && MorphTargetCurveIndices.IsValidIndex(CurrentLOD))
451   Объявляет — const uint32 BlendShapePerLODCount = static_cast<uint32>(BlendShapeIndices[CurrentLOD].Values.Num());
453   Если (ensure(BlendShapePerLODCount == MorphTargetCurveIndices[CurrentLOD].Values.Num()))
455     Цикл — for (uint32 MeshBlendIndex = 0; MeshBlendIndex < BlendShapePerLODCount; MeshBlendIndex++)
457       Объявляет — const int32 BlendShapeIndex = BlendShapeIndices[CurrentLOD].Values[MeshBlendIndex];
458       Объявляет — const int32 MorphTargetCurveIndex = MorphTargetCurveIndices[CurrentLOD].Values[MeshBlendIndex];
459       Если (MorphTargetCurveIndex != INDEX_NONE)
461         Объявляет — const float Value = BlendShapeValues[BlendShapeIndex];
462         Вызывает InHierarchy->SetCurveValue(MorphTargetCurveIndex, Value)
467 Иначе
469   Вызывает UE_LOGF(LogRigLogicUnit, Warning, "Invalid LOD Index for the BlendShapes. Ensure your curve is set up correctly!")
```

<a id="sym-94794"></a>

## FRigUnit_RigLogic_Data::UpdateAnimMapCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 473 · function

```
void FRigUnit_RigLogic_Data::UpdateAnimMapCurves(URigHierarchy * InHierarchy,TArrayView<const float> AnimMapOutputs)
```

AST с фрагментами · строки 473–499

```
475 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
476 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_UpdateAnimMapCurves)
481 Если (RigLogicIndicesForAnimMaps.IsValidIndex(CurrentLOD) && CurveElementIndicesForAnimMaps.IsValidIndex(CurrentLOD))
483   Объявляет — const uint32 AnimMapPerLODCount = RigLogicIndicesForAnimMaps[CurrentLOD].Values.Num();
484   Цикл — for (uint32 AnimMapIndexForLOD = 0; AnimMapIndexForLOD < AnimMapPerLODCount; ++AnimMapIndexForLOD)
486     Объявляет — const int32 RigLogicAnimMapIndex = RigLogicIndicesForAnimMaps[CurrentLOD].Values[AnimMapIndexForLOD];
487     Объявляет — const int32 InHierarchyAnimMapIndex = CurveElementIndicesForAnimMaps[CurrentLOD].Values[AnimMapIndexForLOD];
488     Если (InHierarchyAnimMapIndex != INDEX_NONE)
490       Объявляет — const float Value = AnimMapOutputs[RigLogicAnimMapIndex];
491       Вызывает InHierarchy->SetCurveValue(InHierarchyAnimMapIndex, Value)
495 Иначе
497   Вызывает UE_LOGF(LogRigLogicUnit, Warning, "Invalid LOD Index for the AnimationMaps. Ensure your curve is set up correctly!")
```

<a id="sym-94795"></a>

## FRigUnit_RigLogic::GetSharedRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 501 · function

```
TSharedPtr<FSharedRigRuntimeContext> FRigUnit_RigLogic::GetSharedRigRuntimeContext(USkeletalMesh * SkelMesh)
```

AST · строки 501–522

```
503 Объявляет — TSharedPtr<FSharedRigRuntimeContext> SharedRigRuntimeContext = nullptr;
506 Если (UDNAAssetUserData* DNAAssetUserData = SkelMesh->GetAssetUserData<UDNAAssetUserData>())
508   Если (UDNA* DNA = DNAAssetUserData->DNAAsset)
510     Записывает в SharedRigRuntimeContext значение DNA->GetRigRuntimeContext()
513 Иначе
515   Если (UDNAAsset* DNAAsset = SkelMesh->GetAssetUserData<UDNAAsset>())
517     Записывает в SharedRigRuntimeContext значение DNAAsset->GetRigRuntimeContext()
521 Возвращает SharedRigRuntimeContext
```

<a id="sym-94796"></a>

## FRigUnit_RigLogic_Execute

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/RigUnit_RigLogic.cpp, строка 524 · function

```
FRigUnit_RigLogic_Execute()
```

AST с фрагментами · строки 524–594

```
526 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
527 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigUnit_RigLogic_Execute)
529 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
530 Если (Hierarchy)
532   Если (!bIsInitialized)
535     Если (!Data.SkelMeshComponent.IsValid())
537       Записывает в Data.SkelMeshComponent значение ExecuteContext.UnitContext.DataSourceRegistry->RequestSource<USkeletalMeshComponent>(UControlRig::OwnerComponent)
542     Если (!Data.SkelMeshComponent.IsValid() || Data.SkelMeshComponent->GetSkeletalMeshAsset() == nullptr)
544       Завершает вызов без значения
546     Записывает в Data.CurrentLOD значение Data.SkelMeshComponent->GetPredictedLODLevel()
549     Объявляет — TSharedPtr<FSharedRigRuntimeContext> RigRuntimeContext = GetSharedRigRuntimeContext(Data.SkelMeshComponent->GetSkeletalMeshAsset());
552     Вызывает Data.InitializeRigLogic(Hierarchy, RigRuntimeContext)
553     Записывает в bIsInitialized значение true
561   Если (!Data.SkelMeshComponent.IsValid() || !Data.IsRigLogicInitialized() || Hierarchy == nullptr)
563     Завершает вызов без значения
565   Записывает в Data.CurrentLOD значение Data.SkelMeshComponent->GetPredictedLODLevel()
567   Объявляет — const FRigLogicConfiguration& RigLogicConfig = Data.LocalRigRuntimeContext->RigLogic->GetConfiguration();
569   Объявляет — TArrayView<const float> NeutralJointValues = Data.LocalRigRuntimeContext->RigLogic->GetNeutralJointValues();
570   Объявляет — TArrayView<const float> DeltaJointValues = Data.RigInstance->GetJointOutputs();
572   Вызывает Data.CalculateRigLogic(Hierarchy, NeutralJointValues)
574   Если (RigLogicConfig.LoadJoints)
576     Вызывает Data.UpdateJoints(Hierarchy, NeutralJointValues, DeltaJointValues)
579   Если (RigLogicConfig.LoadBlendShapes)
581     Объявляет — TArrayView<const float> BlendShapeValues = Data.RigInstance->GetBlendShapeOutputs();
582     Вызывает Data.UpdateBlendShapeCurves(Hierarchy, BlendShapeValues)
585   Если (RigLogicConfig.LoadAnimatedMaps)
587     Объявляет — TArrayView<const float> AnimMapOutputs = Data.RigInstance->GetAnimatedMapOutputs();
588     Вызывает Data.UpdateAnimMapCurves(Hierarchy, AnimMapOutputs)
```

<a id="sym-94797"></a>

## FSharedRigRuntimeContext::FSharedRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SharedRigRuntimeContext.cpp, строка 10 · prototype

```
FSharedRigRuntimeContext::FSharedRigRuntimeContext()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-94798"></a>

## FSharedRigRuntimeContext::FSharedRigRuntimeContext

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SharedRigRuntimeContext.cpp, строка 12 · function

```
FSharedRigRuntimeContext::FSharedRigRuntimeContext(TSharedPtr<IDNAReader> InDNAReader,TSharedPtr<FRigLogic> InRigLogic)
```

AST · строки 12–21

```
12 Инициализирует — : DNAReader{InDNAReader}, RigLogic{InRigLogic}
16 Вызывает CacheVariableJointIndices()
17 Если ((RigLogic->GetRBFSolverCount() != 0) || (RigLogic->GetSwingCount() != 0) || (RigLogic->GetTwistCount() != 0))
19   Вызывает CacheInverseNeutralJointRotations()
```

<a id="sym-94799"></a>

## FSharedRigRuntimeContext::CacheVariableJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SharedRigRuntimeContext.cpp, строка 23 · function

```
void FSharedRigRuntimeContext::CacheVariableJointIndices()
```

AST · строки 23–45

```
25 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
27 Объявляет — const FRigLogicConfiguration& Config = RigLogic->GetConfiguration();
28 Объявляет — const uint32 AttrCount = static_cast<uint8>(Config.TranslationType) + static_cast<uint8>(Config.RotationType) + static_cast<uint8>(Config.ScaleType);
29 Объявляет — const uint16 LODCount = RigLogic->GetLODCount();
30 Вызывает VariableJointIndicesPerLOD.Reset()
31 Вызывает VariableJointIndicesPerLOD.AddDefaulted(LODCount)
32 Объявляет — TSet<uint16> DistinctVariableJointIndices;
33 Цикл — for (uint16 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
35   Объявляет — TArrayView<const uint16> VariableAttributeIndices = RigLogic->GetJointVariableAttributeIndices(LODIndex);
36   Вызывает DistinctVariableJointIndices.Reset()
37   Вызывает DistinctVariableJointIndices.Reserve(VariableAttributeIndices.Num())
38   Перебор — for (const uint16 AttrIndex : VariableAttributeIndices)
40     Объявляет — const uint16 JointIndex = AttrIndex / AttrCount;
41     Вызывает DistinctVariableJointIndices.Add(JointIndex)
43   Записывает в VariableJointIndicesPerLOD[LODIndex].Values значение DistinctVariableJointIndices.Array()
```

<a id="sym-94800"></a>

## FSharedRigRuntimeContext::CacheInverseNeutralJointRotations

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SharedRigRuntimeContext.cpp, строка 47 · function

```
void FSharedRigRuntimeContext::CacheInverseNeutralJointRotations()
```

AST · строки 47–64

```
49 Вызывает LLM_SCOPE_BYNAME(TEXT("Animation/RigLogic"))
51 Объявляет — static constexpr uint32 JointAttributeCount = 10;
52 Объявляет — TArrayView<const float> NeutralJointValues = RigLogic->GetNeutralJointValues();
53 Вызывает ensure(NeutralJointValues.Num() % JointAttributeCount == 0)
55 Объявляет — const int32 JointCount = NeutralJointValues.Num() / JointAttributeCount;
56 Вызывает InverseNeutralJointRotations.Reset(JointCount)
57 Цикл — for (int32 JointIndex = 0; JointIndex < JointCount; ++JointIndex)
59   Объявляет — const int32 AttrIndex = JointIndex * JointAttributeCount;
60   Объявляет — const tdm::fquat NeutralRotation{NeutralJointValues[AttrIndex + 3], NeutralJointValues[AttrIndex + 4], NeutralJointValues[AttrIndex + 5], NeutralJointValues[AttrIndex + 6]};
61   Объявляет — const tdm::fquat InverseNeutralRotation = tdm::inverse(NeutralRotation);
62   Вызывает InverseNeutralJointRotations.Add(FQuat(InverseNeutralRotation.x, InverseNeutralRotation.y, InverseNeutralRotation.z, InverseNeutralRotation.w))
```

<a id="sym-94801"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogSkelMeshDNAReader)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-94802"></a>

## FSkelMeshDNAReader::FSkelMeshDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 20 · function

```
FSkelMeshDNAReader::FSkelMeshDNAReader(UDNAAsset * DNAAsset)
```

AST · строки 20–23

```
20 Инициализирует — : DNAReader{nullptr}
22 Записывает в DNAReader значение DNAAsset->GetDNAReader()
```

<a id="sym-94803"></a>

## FSkelMeshDNAReader::GetFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 26 · function

```
uint16 FSkelMeshDNAReader::GetFileFormatGeneration() const
```

Возвращает результат DNAReader->GetFileFormatGeneration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает DNAReader->GetFileFormatGeneration()
```

<a id="sym-94804"></a>

## FSkelMeshDNAReader::GetFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 31 · function

```
uint16 FSkelMeshDNAReader::GetFileFormatVersion() const
```

Возвращает результат DNAReader->GetFileFormatVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает DNAReader->GetFileFormatVersion()
```

<a id="sym-94805"></a>

## FSkelMeshDNAReader::GetName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 38 · function

```
FString FSkelMeshDNAReader::GetName() const
```

Возвращает результат DNAReader->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает DNAReader->GetName()
```

<a id="sym-94806"></a>

## FSkelMeshDNAReader::GetArchetype

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 43 · function

```
EArchetype FSkelMeshDNAReader::GetArchetype() const
```

Возвращает результат DNAReader->GetArchetype без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает DNAReader->GetArchetype()
```

<a id="sym-94807"></a>

## FSkelMeshDNAReader::GetGender

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 48 · function

```
EGender FSkelMeshDNAReader::GetGender() const
```

Возвращает результат DNAReader->GetGender без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает DNAReader->GetGender()
```

<a id="sym-94808"></a>

## FSkelMeshDNAReader::GetAge

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 53 · function

```
uint16 FSkelMeshDNAReader::GetAge() const
```

Возвращает результат DNAReader->GetAge без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает DNAReader->GetAge()
```

<a id="sym-94809"></a>

## FSkelMeshDNAReader::GetMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 58 · function

```
uint32 FSkelMeshDNAReader::GetMetaDataCount() const
```

Возвращает результат DNAReader->GetMetaDataCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает DNAReader->GetMetaDataCount()
```

<a id="sym-94810"></a>

## FSkelMeshDNAReader::GetMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 63 · function

```
FString FSkelMeshDNAReader::GetMetaDataKey(uint32 Index) const
```

Возвращает результат DNAReader->GetMetaDataKey с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает DNAReader->GetMetaDataKey(Index)
```

<a id="sym-94811"></a>

## FSkelMeshDNAReader::GetMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 68 · function

```
FString FSkelMeshDNAReader::GetMetaDataValue(const FString & Key) const
```

Возвращает результат DNAReader->GetMetaDataValue с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает DNAReader->GetMetaDataValue(Key)
```

<a id="sym-94812"></a>

## FSkelMeshDNAReader::GetTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 73 · function

```
ETranslationUnit FSkelMeshDNAReader::GetTranslationUnit() const
```

Возвращает результат DNAReader->GetTranslationUnit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает DNAReader->GetTranslationUnit()
```

<a id="sym-94813"></a>

## FSkelMeshDNAReader::GetRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 78 · function

```
ERotationUnit FSkelMeshDNAReader::GetRotationUnit() const
```

Возвращает результат DNAReader->GetRotationUnit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает DNAReader->GetRotationUnit()
```

<a id="sym-94814"></a>

## FSkelMeshDNAReader::GetCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 83 · function

```
FCoordinateSystem FSkelMeshDNAReader::GetCoordinateSystem() const
```

Возвращает результат DNAReader->GetCoordinateSystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает DNAReader->GetCoordinateSystem()
```

<a id="sym-94815"></a>

## FSkelMeshDNAReader::GetRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 88 · function

```
ERotationSequence FSkelMeshDNAReader::GetRotationSequence() const
```

Возвращает результат DNAReader->GetRotationSequence без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает DNAReader->GetRotationSequence()
```

<a id="sym-94816"></a>

## FSkelMeshDNAReader::GetRotationSign

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 92 · function

```
FRotationSign FSkelMeshDNAReader::GetRotationSign() const
```

Возвращает результат DNAReader->GetRotationSign без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает DNAReader->GetRotationSign()
```

<a id="sym-94817"></a>

## FSkelMeshDNAReader::GetFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 97 · function

```
EFaceWindingOrder FSkelMeshDNAReader::GetFaceWindingOrder() const
```

Возвращает результат DNAReader->GetFaceWindingOrder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает DNAReader->GetFaceWindingOrder()
```

<a id="sym-94818"></a>

## FSkelMeshDNAReader::GetLODCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 102 · function

```
uint16 FSkelMeshDNAReader::GetLODCount() const
```

Возвращает результат DNAReader->GetLODCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает DNAReader->GetLODCount()
```

<a id="sym-94819"></a>

## FSkelMeshDNAReader::GetDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 107 · function

```
uint16 FSkelMeshDNAReader::GetDBMaxLOD() const
```

Возвращает результат DNAReader->GetDBMaxLOD без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает DNAReader->GetDBMaxLOD()
```

<a id="sym-94820"></a>

## FSkelMeshDNAReader::GetDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 112 · function

```
FString FSkelMeshDNAReader::GetDBComplexity() const
```

Возвращает результат DNAReader->GetDBComplexity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает DNAReader->GetDBComplexity()
```

<a id="sym-94821"></a>

## FSkelMeshDNAReader::GetDBName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 117 · function

```
FString FSkelMeshDNAReader::GetDBName() const
```

Возвращает результат DNAReader->GetDBName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает DNAReader->GetDBName()
```

<a id="sym-94822"></a>

## FSkelMeshDNAReader::GetGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 124 · function

```
uint16 FSkelMeshDNAReader::GetGUIControlCount() const
```

Возвращает результат DNAReader->GetGUIControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает DNAReader->GetGUIControlCount()
```

<a id="sym-94823"></a>

## FSkelMeshDNAReader::GetGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 129 · function

```
FString FSkelMeshDNAReader::GetGUIControlName(uint16 Index) const
```

Возвращает результат DNAReader->GetGUIControlName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает DNAReader->GetGUIControlName(Index)
```

<a id="sym-94824"></a>

## FSkelMeshDNAReader::GetRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 134 · function

```
uint16 FSkelMeshDNAReader::GetRawControlCount() const
```

Возвращает результат DNAReader->GetRawControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает DNAReader->GetRawControlCount()
```

<a id="sym-94825"></a>

## FSkelMeshDNAReader::GetRawControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 139 · function

```
FString FSkelMeshDNAReader::GetRawControlName(uint16 Index) const
```

Возвращает результат DNAReader->GetRawControlName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает DNAReader->GetRawControlName(Index)
```

<a id="sym-94826"></a>

## FSkelMeshDNAReader::GetJointCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 144 · function

```
uint16 FSkelMeshDNAReader::GetJointCount() const
```

Возвращает результат DNAReader->GetJointCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает DNAReader->GetJointCount()
```

<a id="sym-94827"></a>

## FSkelMeshDNAReader::GetJointName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 149 · function

```
FString FSkelMeshDNAReader::GetJointName(uint16 Index) const
```

Возвращает результат DNAReader->GetJointName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает DNAReader->GetJointName(Index)
```

<a id="sym-94828"></a>

## FSkelMeshDNAReader::GetJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 154 · function

```
uint16 FSkelMeshDNAReader::GetJointIndexListCount() const
```

Возвращает результат DNAReader->GetJointIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает DNAReader->GetJointIndexListCount()
```

<a id="sym-94829"></a>

## FSkelMeshDNAReader::GetJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 159 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetJointIndicesForLOD(uint16 LOD) const
```

Возвращает результат DNAReader->GetJointIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает DNAReader->GetJointIndicesForLOD(LOD)
```

<a id="sym-94830"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 164 · function

```
uint16 FSkelMeshDNAReader::GetBlendShapeChannelCount() const
```

Возвращает результат DNAReader->GetBlendShapeChannelCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает DNAReader->GetBlendShapeChannelCount()
```

<a id="sym-94831"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 169 · function

```
FString FSkelMeshDNAReader::GetBlendShapeChannelName(uint16 Index) const
```

Возвращает результат DNAReader->GetBlendShapeChannelName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает DNAReader->GetBlendShapeChannelName(Index)
```

<a id="sym-94832"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 174 · function

```
uint16 FSkelMeshDNAReader::GetBlendShapeChannelIndexListCount() const
```

Возвращает результат DNAReader->GetBlendShapeChannelIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает DNAReader->GetBlendShapeChannelIndexListCount()
```

<a id="sym-94833"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 179 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetBlendShapeChannelIndicesForLOD(uint16 LOD) const
```

Возвращает результат DNAReader->GetBlendShapeChannelIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает DNAReader->GetBlendShapeChannelIndicesForLOD(LOD)
```

<a id="sym-94834"></a>

## FSkelMeshDNAReader::GetAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 184 · function

```
uint16 FSkelMeshDNAReader::GetAnimatedMapCount() const
```

Возвращает результат DNAReader->GetAnimatedMapCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает DNAReader->GetAnimatedMapCount()
```

<a id="sym-94835"></a>

## FSkelMeshDNAReader::GetAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 189 · function

```
FString FSkelMeshDNAReader::GetAnimatedMapName(uint16 Index) const
```

Возвращает результат DNAReader->GetAnimatedMapName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает DNAReader->GetAnimatedMapName(Index)
```

<a id="sym-94836"></a>

## FSkelMeshDNAReader::GetAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 194 · function

```
uint16 FSkelMeshDNAReader::GetAnimatedMapIndexListCount() const
```

Возвращает результат DNAReader->GetAnimatedMapIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает DNAReader->GetAnimatedMapIndexListCount()
```

<a id="sym-94837"></a>

## FSkelMeshDNAReader::GetAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 199 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetAnimatedMapIndicesForLOD(uint16 LOD) const
```

Возвращает результат DNAReader->GetAnimatedMapIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает DNAReader->GetAnimatedMapIndicesForLOD(LOD)
```

<a id="sym-94838"></a>

## FSkelMeshDNAReader::GetMeshCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 204 · function

```
uint16 FSkelMeshDNAReader::GetMeshCount() const
```

Возвращает результат DNAReader->GetMeshCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает DNAReader->GetMeshCount()
```

<a id="sym-94839"></a>

## FSkelMeshDNAReader::GetMeshName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 209 · function

```
FString FSkelMeshDNAReader::GetMeshName(uint16 Index) const
```

Возвращает результат DNAReader->GetMeshName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает DNAReader->GetMeshName(Index)
```

<a id="sym-94840"></a>

## FSkelMeshDNAReader::GetMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 214 · function

```
uint16 FSkelMeshDNAReader::GetMeshIndexListCount() const
```

Возвращает результат DNAReader->GetMeshIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает DNAReader->GetMeshIndexListCount()
```

<a id="sym-94841"></a>

## FSkelMeshDNAReader::GetMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 219 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetMeshIndicesForLOD(uint16 LOD) const
```

Возвращает результат DNAReader->GetMeshIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает DNAReader->GetMeshIndicesForLOD(LOD)
```

<a id="sym-94842"></a>

## FSkelMeshDNAReader::GetMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 224 · function

```
uint16 FSkelMeshDNAReader::GetMeshBlendShapeChannelMappingCount() const
```

Возвращает результат DNAReader->GetMeshBlendShapeChannelMappingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает DNAReader->GetMeshBlendShapeChannelMappingCount()
```

<a id="sym-94843"></a>

## FSkelMeshDNAReader::GetMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 229 · function

```
FMeshBlendShapeChannelMapping FSkelMeshDNAReader::GetMeshBlendShapeChannelMapping(uint16 Index) const
```

Возвращает результат DNAReader->GetMeshBlendShapeChannelMapping с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает DNAReader->GetMeshBlendShapeChannelMapping(Index)
```

<a id="sym-94844"></a>

## FSkelMeshDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 234 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetMeshBlendShapeChannelMappingIndicesForLOD(uint16 LOD) const
```

Возвращает результат DNAReader->GetMeshBlendShapeChannelMappingIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает DNAReader->GetMeshBlendShapeChannelMappingIndicesForLOD(LOD)
```

<a id="sym-94845"></a>

## FSkelMeshDNAReader::GetNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 239 · function

```
FVector FSkelMeshDNAReader::GetNeutralJointTranslation(uint16 Index) const
```

Возвращает результат DNAReader->GetNeutralJointTranslation с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает DNAReader->GetNeutralJointTranslation(Index)
```

<a id="sym-94846"></a>

## FSkelMeshDNAReader::GetNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 244 · function

```
FVector FSkelMeshDNAReader::GetNeutralJointRotation(uint16 Index) const
```

Возвращает результат DNAReader->GetNeutralJointRotation с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает DNAReader->GetNeutralJointRotation(Index)
```

<a id="sym-94847"></a>

## FSkelMeshDNAReader::GetJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 249 · function

```
uint16 FSkelMeshDNAReader::GetJointParentIndex(uint16 Index) const
```

Возвращает результат DNAReader->GetJointParentIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает DNAReader->GetJointParentIndex(Index)
```

<a id="sym-94848"></a>

## FSkelMeshDNAReader::GetGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 256 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetGUIToRawInputIndices() const
```

Возвращает результат DNAReader->GetGUIToRawInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает DNAReader->GetGUIToRawInputIndices()
```

<a id="sym-94849"></a>

## FSkelMeshDNAReader::GetGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 261 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetGUIToRawOutputIndices() const
```

Возвращает результат DNAReader->GetGUIToRawOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает DNAReader->GetGUIToRawOutputIndices()
```

<a id="sym-94850"></a>

## FSkelMeshDNAReader::GetGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 266 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetGUIToRawFromValues() const
```

Возвращает результат DNAReader->GetGUIToRawFromValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает DNAReader->GetGUIToRawFromValues()
```

<a id="sym-94851"></a>

## FSkelMeshDNAReader::GetGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 271 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetGUIToRawToValues() const
```

Возвращает результат DNAReader->GetGUIToRawToValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает DNAReader->GetGUIToRawToValues()
```

<a id="sym-94852"></a>

## FSkelMeshDNAReader::GetGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 276 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetGUIToRawSlopeValues() const
```

Возвращает результат DNAReader->GetGUIToRawSlopeValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает DNAReader->GetGUIToRawSlopeValues()
```

<a id="sym-94853"></a>

## FSkelMeshDNAReader::GetGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 281 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetGUIToRawCutValues() const
```

Возвращает результат DNAReader->GetGUIToRawCutValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает DNAReader->GetGUIToRawCutValues()
```

<a id="sym-94854"></a>

## FSkelMeshDNAReader::GetPSDCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 286 · function

```
uint16 FSkelMeshDNAReader::GetPSDCount() const
```

Возвращает результат DNAReader->GetPSDCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает DNAReader->GetPSDCount()
```

<a id="sym-94855"></a>

## FSkelMeshDNAReader::GetPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 291 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetPSDRowIndices() const
```

Возвращает результат DNAReader->GetPSDRowIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает DNAReader->GetPSDRowIndices()
```

<a id="sym-94856"></a>

## FSkelMeshDNAReader::GetPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 296 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetPSDColumnIndices() const
```

Возвращает результат DNAReader->GetPSDColumnIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает DNAReader->GetPSDColumnIndices()
```

<a id="sym-94857"></a>

## FSkelMeshDNAReader::GetPSDValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 301 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetPSDValues() const
```

Возвращает результат DNAReader->GetPSDValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает DNAReader->GetPSDValues()
```

<a id="sym-94858"></a>

## FSkelMeshDNAReader::GetJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 306 · function

```
uint16 FSkelMeshDNAReader::GetJointRowCount() const
```

Возвращает результат DNAReader->GetJointRowCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает DNAReader->GetJointRowCount()
```

<a id="sym-94859"></a>

## FSkelMeshDNAReader::GetJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 311 · function

```
uint16 FSkelMeshDNAReader::GetJointColumnCount() const
```

Возвращает результат DNAReader->GetJointColumnCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает DNAReader->GetJointColumnCount()
```

<a id="sym-94860"></a>

## FSkelMeshDNAReader::GetJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 316 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetJointGroupJointIndices(uint16 JointGroupIndex) const
```

Возвращает результат DNAReader->GetJointGroupJointIndices с аргументами JointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает DNAReader->GetJointGroupJointIndices(JointGroupIndex)
```

<a id="sym-94861"></a>

## FSkelMeshDNAReader::GetJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 321 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetJointVariableAttributeIndices(uint16 LOD) const
```

Возвращает результат DNAReader->GetJointVariableAttributeIndices с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает DNAReader->GetJointVariableAttributeIndices(LOD)
```

<a id="sym-94862"></a>

## FSkelMeshDNAReader::GetJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 326 · function

```
uint16 FSkelMeshDNAReader::GetJointGroupCount() const
```

Возвращает результат DNAReader->GetJointGroupCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает DNAReader->GetJointGroupCount()
```

<a id="sym-94863"></a>

## FSkelMeshDNAReader::GetJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 331 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetJointGroupLODs(uint16 JointGroupIndex) const
```

Возвращает результат DNAReader->GetJointGroupLODs с аргументами JointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает DNAReader->GetJointGroupLODs(JointGroupIndex)
```

<a id="sym-94864"></a>

## FSkelMeshDNAReader::GetJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 336 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetJointGroupInputIndices(uint16 JointGroupIndex) const
```

Возвращает результат DNAReader->GetJointGroupInputIndices с аргументами JointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает DNAReader->GetJointGroupInputIndices(JointGroupIndex)
```

<a id="sym-94865"></a>

## FSkelMeshDNAReader::GetJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 341 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetJointGroupOutputIndices(uint16 JointGroupIndex) const
```

Возвращает результат DNAReader->GetJointGroupOutputIndices с аргументами JointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает DNAReader->GetJointGroupOutputIndices(JointGroupIndex)
```

<a id="sym-94866"></a>

## FSkelMeshDNAReader::GetJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 346 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetJointGroupValues(uint16 JointGroupIndex) const
```

Возвращает результат DNAReader->GetJointGroupValues с аргументами JointGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает DNAReader->GetJointGroupValues(JointGroupIndex)
```

<a id="sym-94867"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 351 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetBlendShapeChannelLODs() const
```

Возвращает результат DNAReader->GetBlendShapeChannelLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает DNAReader->GetBlendShapeChannelLODs()
```

<a id="sym-94868"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 356 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetBlendShapeChannelInputIndices() const
```

Возвращает результат DNAReader->GetBlendShapeChannelInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает DNAReader->GetBlendShapeChannelInputIndices()
```

<a id="sym-94869"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 361 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetBlendShapeChannelOutputIndices() const
```

Возвращает результат DNAReader->GetBlendShapeChannelOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает DNAReader->GetBlendShapeChannelOutputIndices()
```

<a id="sym-94870"></a>

## FSkelMeshDNAReader::GetAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 366 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetAnimatedMapLODs() const
```

Возвращает результат DNAReader->GetAnimatedMapLODs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает DNAReader->GetAnimatedMapLODs()
```

<a id="sym-94871"></a>

## FSkelMeshDNAReader::GetAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 371 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetAnimatedMapInputIndices() const
```

Возвращает результат DNAReader->GetAnimatedMapInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает DNAReader->GetAnimatedMapInputIndices()
```

<a id="sym-94872"></a>

## FSkelMeshDNAReader::GetAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 376 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetAnimatedMapOutputIndices() const
```

Возвращает результат DNAReader->GetAnimatedMapOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает DNAReader->GetAnimatedMapOutputIndices()
```

<a id="sym-94873"></a>

## FSkelMeshDNAReader::GetAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 381 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetAnimatedMapFromValues() const
```

Возвращает результат DNAReader->GetAnimatedMapFromValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает DNAReader->GetAnimatedMapFromValues()
```

<a id="sym-94874"></a>

## FSkelMeshDNAReader::GetAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 386 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetAnimatedMapToValues() const
```

Возвращает результат DNAReader->GetAnimatedMapToValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает DNAReader->GetAnimatedMapToValues()
```

<a id="sym-94875"></a>

## FSkelMeshDNAReader::GetAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 391 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetAnimatedMapSlopeValues() const
```

Возвращает результат DNAReader->GetAnimatedMapSlopeValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает DNAReader->GetAnimatedMapSlopeValues()
```

<a id="sym-94876"></a>

## FSkelMeshDNAReader::GetAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 396 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetAnimatedMapCutValues() const
```

Возвращает результат DNAReader->GetAnimatedMapCutValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает DNAReader->GetAnimatedMapCutValues()
```

<a id="sym-94877"></a>

## FSkelMeshDNAReader::GetVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 402 · function

```
uint32 FSkelMeshDNAReader::GetVertexPositionCount(uint16 MeshIndex) const
```

AST · строки 402–409

```
404 Если (DNAReader)
406   Возвращает DNAReader->GetVertexPositionCount(MeshIndex)
408 Возвращает {}
```

<a id="sym-94878"></a>

## FSkelMeshDNAReader::GetVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 411 · function

```
FVector FSkelMeshDNAReader::GetVertexPosition(uint16 MeshIndex,uint32 PositionIndex) const
```

AST · строки 411–418

```
413 Если (DNAReader)
415   Возвращает DNAReader->GetVertexPosition(MeshIndex, PositionIndex)
417 Возвращает {}
```

<a id="sym-94879"></a>

## FSkelMeshDNAReader::GetVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 420 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetVertexPositionXs(uint16 MeshIndex) const
```

AST · строки 420–427

```
422 Если (DNAReader)
424   Возвращает DNAReader->GetVertexPositionXs(MeshIndex)
426 Возвращает {}
```

<a id="sym-94880"></a>

## FSkelMeshDNAReader::GetVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 429 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetVertexPositionYs(uint16 MeshIndex) const
```

AST · строки 429–436

```
431 Если (DNAReader)
433   Возвращает DNAReader->GetVertexPositionYs(MeshIndex)
435 Возвращает {}
```

<a id="sym-94881"></a>

## FSkelMeshDNAReader::GetVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 438 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetVertexPositionZs(uint16 MeshIndex) const
```

AST · строки 438–445

```
440 Если (DNAReader)
442   Возвращает DNAReader->GetVertexPositionZs(MeshIndex)
444 Возвращает {}
```

<a id="sym-94882"></a>

## FSkelMeshDNAReader::GetVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 447 · function

```
uint32 FSkelMeshDNAReader::GetVertexTextureCoordinateCount(uint16 MeshIndex) const
```

AST · строки 447–454

```
449 Если (DNAReader)
451   Возвращает DNAReader->GetVertexTextureCoordinateCount(MeshIndex)
453 Возвращает {}
```

<a id="sym-94883"></a>

## FSkelMeshDNAReader::GetVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 456 · function

```
FTextureCoordinate FSkelMeshDNAReader::GetVertexTextureCoordinate(uint16 MeshIndex,uint32 TextureCoordinateIndex) const
```

AST · строки 456–463

```
458 Если (DNAReader)
460   Возвращает DNAReader->GetVertexTextureCoordinate(MeshIndex, TextureCoordinateIndex)
462 Возвращает {}
```

<a id="sym-94884"></a>

## FSkelMeshDNAReader::GetVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 465 · function

```
uint32 FSkelMeshDNAReader::GetVertexNormalCount(uint16 MeshIndex) const
```

AST · строки 465–472

```
467 Если (DNAReader)
469   Возвращает DNAReader->GetVertexNormalCount(MeshIndex)
471 Возвращает {}
```

<a id="sym-94885"></a>

## FSkelMeshDNAReader::GetVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 474 · function

```
FVector FSkelMeshDNAReader::GetVertexNormal(uint16 MeshIndex,uint32 NormalIndex) const
```

AST · строки 474–481

```
476 Если (DNAReader)
478   Возвращает DNAReader->GetVertexNormal(MeshIndex, NormalIndex)
480 Возвращает {}
```

<a id="sym-94886"></a>

## FSkelMeshDNAReader::GetVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 484 · function

```
uint32 FSkelMeshDNAReader::GetVertexLayoutCount(uint16 MeshIndex) const
```

AST · строки 484–491

```
486 Если (DNAReader)
488   Возвращает DNAReader->GetVertexLayoutCount(MeshIndex)
490 Возвращает {}
```

<a id="sym-94887"></a>

## FSkelMeshDNAReader::GetVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 494 · function

```
FVertexLayout FSkelMeshDNAReader::GetVertexLayout(uint16 MeshIndex,uint32 VertexIndex) const
```

AST · строки 494–501

```
496 Если (DNAReader)
498   Возвращает DNAReader->GetVertexLayout(MeshIndex, VertexIndex)
500 Возвращает {}
```

<a id="sym-94888"></a>

## FSkelMeshDNAReader::GetFaceCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 504 · function

```
uint32 FSkelMeshDNAReader::GetFaceCount(uint16 MeshIndex) const
```

AST · строки 504–511

```
506 Если (DNAReader)
508   Возвращает DNAReader->GetFaceCount(MeshIndex)
510 Возвращает {}
```

<a id="sym-94889"></a>

## FSkelMeshDNAReader::GetFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 514 · function

```
TArrayView<const uint32> FSkelMeshDNAReader::GetFaceVertexLayoutIndices(uint16 MeshIndex,uint32 FaceIndex) const
```

AST · строки 514–521

```
516 Если (DNAReader)
518   Возвращает DNAReader->GetFaceVertexLayoutIndices(MeshIndex, FaceIndex)
520 Возвращает {}
```

<a id="sym-94890"></a>

## FSkelMeshDNAReader::GetMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 523 · function

```
uint16 FSkelMeshDNAReader::GetMaximumInfluencePerVertex(uint16 MeshIndex) const
```

AST · строки 523–530

```
525 Если (DNAReader)
527   Возвращает DNAReader->GetMaximumInfluencePerVertex(MeshIndex)
529 Возвращает {}
```

<a id="sym-94891"></a>

## FSkelMeshDNAReader::GetSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 532 · function

```
uint32 FSkelMeshDNAReader::GetSkinWeightsCount(uint16 MeshIndex) const
```

AST · строки 532–539

```
534 Если (DNAReader)
536   Возвращает DNAReader->GetSkinWeightsCount(MeshIndex)
538 Возвращает {}
```

<a id="sym-94892"></a>

## FSkelMeshDNAReader::GetSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 541 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetSkinWeightsValues(uint16 MeshIndex,uint32 VertexIndex) const
```

AST · строки 541–548

```
543 Если (DNAReader)
545   Возвращает DNAReader->GetSkinWeightsValues(MeshIndex, VertexIndex)
547 Возвращает {}
```

<a id="sym-94893"></a>

## FSkelMeshDNAReader::GetSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 550 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetSkinWeightsJointIndices(uint16 MeshIndex,uint32 VertexIndex) const
```

AST · строки 550–557

```
552 Если (DNAReader)
554   Возвращает DNAReader->GetSkinWeightsJointIndices(MeshIndex, VertexIndex)
556 Возвращает {}
```

<a id="sym-94894"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 559 · function

```
uint16 FSkelMeshDNAReader::GetBlendShapeTargetCount(uint16 MeshIndex) const
```

AST · строки 559–566

```
561 Если (DNAReader)
563   Возвращает DNAReader->GetBlendShapeTargetCount(MeshIndex)
565 Возвращает {}
```

<a id="sym-94895"></a>

## FSkelMeshDNAReader::GetBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 568 · function

```
uint16 FSkelMeshDNAReader::GetBlendShapeChannelIndex(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 568–575

```
570 Если (DNAReader)
572   Возвращает DNAReader->GetBlendShapeChannelIndex(MeshIndex, BlendShapeTargetIndex)
574 Возвращает {}
```

<a id="sym-94896"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 577 · function

```
uint32 FSkelMeshDNAReader::GetBlendShapeTargetDeltaCount(uint16 MeshIndex,uint16 BlendShapeIndex) const
```

AST · строки 577–584

```
579 Если (DNAReader)
581   Возвращает DNAReader->GetBlendShapeTargetDeltaCount(MeshIndex, BlendShapeIndex)
583 Возвращает {}
```

<a id="sym-94897"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 586 · function

```
FVector FSkelMeshDNAReader::GetBlendShapeTargetDelta(uint16 MeshIndex,uint16 BlendShapeIndex,uint32 DeltaIndex) const
```

AST · строки 586–593

```
588 Если (DNAReader)
590   Возвращает DNAReader->GetBlendShapeTargetDelta(MeshIndex, BlendShapeIndex, DeltaIndex)
592 Возвращает {}
```

<a id="sym-94898"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 595 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetBlendShapeTargetDeltaXs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 595–602

```
597 Если (DNAReader)
599   Возвращает DNAReader->GetBlendShapeTargetDeltaXs(MeshIndex, BlendShapeTargetIndex)
601 Возвращает {}
```

<a id="sym-94899"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 604 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetBlendShapeTargetDeltaYs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 604–611

```
606 Если (DNAReader)
608   Возвращает DNAReader->GetBlendShapeTargetDeltaYs(MeshIndex, BlendShapeTargetIndex)
610 Возвращает {}
```

<a id="sym-94900"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 613 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetBlendShapeTargetDeltaZs(uint16 MeshIndex,uint16 BlendShapeTargetIndex) const
```

AST · строки 613–620

```
615 Если (DNAReader)
617   Возвращает DNAReader->GetBlendShapeTargetDeltaZs(MeshIndex, BlendShapeTargetIndex)
619 Возвращает {}
```

<a id="sym-94901"></a>

## FSkelMeshDNAReader::GetBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 622 · function

```
TArrayView<const uint32> FSkelMeshDNAReader::GetBlendShapeTargetVertexIndices(uint16 MeshIndex,uint16 BlendShapeIndex) const
```

AST · строки 622–629

```
624 Если (DNAReader)
626   Возвращает DNAReader->GetBlendShapeTargetVertexIndices(MeshIndex, BlendShapeIndex)
628 Возвращает {}
```

<a id="sym-94902"></a>

## FSkelMeshDNAReader::GetMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 632 · function

```
uint16 FSkelMeshDNAReader::GetMLControlCount() const
```

Возвращает результат DNAReader->GetMLControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–635

```
634 Возвращает DNAReader->GetMLControlCount()
```

<a id="sym-94903"></a>

## FSkelMeshDNAReader::GetMLControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 637 · function

```
FString FSkelMeshDNAReader::GetMLControlName(uint16 Index) const
```

Возвращает результат DNAReader->GetMLControlName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–640

```
639 Возвращает DNAReader->GetMLControlName(Index)
```

<a id="sym-94904"></a>

## FSkelMeshDNAReader::GetNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 642 · function

```
uint16 FSkelMeshDNAReader::GetNeuralNetworkCount() const
```

Возвращает результат DNAReader->GetNeuralNetworkCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–645

```
644 Возвращает DNAReader->GetNeuralNetworkCount()
```

<a id="sym-94905"></a>

## FSkelMeshDNAReader::GetNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 647 · function

```
uint16 FSkelMeshDNAReader::GetNeuralNetworkIndexListCount() const
```

Возвращает результат DNAReader->GetNeuralNetworkIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–650

```
649 Возвращает DNAReader->GetNeuralNetworkIndexListCount()
```

<a id="sym-94906"></a>

## FSkelMeshDNAReader::GetNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 652 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetNeuralNetworkIndicesForLOD(uint16 LOD) const
```

Возвращает результат DNAReader->GetNeuralNetworkIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–655

```
654 Возвращает DNAReader->GetNeuralNetworkIndicesForLOD(LOD)
```

<a id="sym-94907"></a>

## FSkelMeshDNAReader::GetMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 657 · function

```
uint16 FSkelMeshDNAReader::GetMeshRegionCount(uint16 MeshIndex) const
```

Возвращает результат DNAReader->GetMeshRegionCount с аргументами MeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–660

```
659 Возвращает DNAReader->GetMeshRegionCount(MeshIndex)
```

<a id="sym-94908"></a>

## FSkelMeshDNAReader::GetMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 662 · function

```
FString FSkelMeshDNAReader::GetMeshRegionName(uint16 MeshIndex,uint16 RegionIndex) const
```

Возвращает результат DNAReader->GetMeshRegionName с аргументами MeshIndex, RegionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает DNAReader->GetMeshRegionName(MeshIndex, RegionIndex)
```

<a id="sym-94909"></a>

## FSkelMeshDNAReader::GetNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 667 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetNeuralNetworkIndicesForMeshRegion(uint16 MeshIndex,uint16 RegionIndex) const
```

Возвращает результат DNAReader->GetNeuralNetworkIndicesForMeshRegion с аргументами MeshIndex, RegionIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает DNAReader->GetNeuralNetworkIndicesForMeshRegion(MeshIndex, RegionIndex)
```

<a id="sym-94910"></a>

## FSkelMeshDNAReader::GetNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 672 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetNeuralNetworkInputIndices(uint16 NetIndex) const
```

Возвращает результат DNAReader->GetNeuralNetworkInputIndices с аргументами NetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–675

```
674 Возвращает DNAReader->GetNeuralNetworkInputIndices(NetIndex)
```

<a id="sym-94911"></a>

## FSkelMeshDNAReader::GetNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 677 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetNeuralNetworkOutputIndices(uint16 NetIndex) const
```

Возвращает результат DNAReader->GetNeuralNetworkOutputIndices с аргументами NetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–680

```
679 Возвращает DNAReader->GetNeuralNetworkOutputIndices(NetIndex)
```

<a id="sym-94912"></a>

## FSkelMeshDNAReader::GetNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 682 · function

```
uint16 FSkelMeshDNAReader::GetNeuralNetworkLayerCount(uint16 NetIndex) const
```

Возвращает результат DNAReader->GetNeuralNetworkLayerCount с аргументами NetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–685

```
684 Возвращает DNAReader->GetNeuralNetworkLayerCount(NetIndex)
```

<a id="sym-94913"></a>

## FSkelMeshDNAReader::GetNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 687 · function

```
EActivationFunction FSkelMeshDNAReader::GetNeuralNetworkLayerActivationFunction(uint16 NetIndex,uint16 LayerIndex) const
```

Возвращает результат DNAReader->GetNeuralNetworkLayerActivationFunction с аргументами NetIndex, LayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает DNAReader->GetNeuralNetworkLayerActivationFunction(NetIndex, LayerIndex)
```

<a id="sym-94914"></a>

## FSkelMeshDNAReader::GetNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 692 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetNeuralNetworkLayerActivationFunctionParameters(uint16 NetIndex,uint16 LayerIndex) const
```

Возвращает результат DNAReader->GetNeuralNetworkLayerActivationFunctionParameters с аргументами NetIndex, LayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает DNAReader->GetNeuralNetworkLayerActivationFunctionParameters(NetIndex, LayerIndex)
```

<a id="sym-94915"></a>

## FSkelMeshDNAReader::GetNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 697 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetNeuralNetworkLayerBiases(uint16 NetIndex,uint16 LayerIndex) const
```

Возвращает результат DNAReader->GetNeuralNetworkLayerBiases с аргументами NetIndex, LayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–700

```
699 Возвращает DNAReader->GetNeuralNetworkLayerBiases(NetIndex, LayerIndex)
```

<a id="sym-94916"></a>

## FSkelMeshDNAReader::GetNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 702 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetNeuralNetworkLayerWeights(uint16 NetIndex,uint16 LayerIndex) const
```

Возвращает результат DNAReader->GetNeuralNetworkLayerWeights с аргументами NetIndex, LayerIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает DNAReader->GetNeuralNetworkLayerWeights(NetIndex, LayerIndex)
```

<a id="sym-94917"></a>

## FSkelMeshDNAReader::GetJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 707 · function

```
ETranslationRepresentation FSkelMeshDNAReader::GetJointTranslationRepresentation(uint16 JointIndex) const
```

Возвращает результат DNAReader->GetJointTranslationRepresentation с аргументами JointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–710

```
709 Возвращает DNAReader->GetJointTranslationRepresentation(JointIndex)
```

<a id="sym-94918"></a>

## FSkelMeshDNAReader::GetJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 712 · function

```
ERotationRepresentation FSkelMeshDNAReader::GetJointRotationRepresentation(uint16 JointIndex) const
```

Возвращает результат DNAReader->GetJointRotationRepresentation с аргументами JointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает DNAReader->GetJointRotationRepresentation(JointIndex)
```

<a id="sym-94919"></a>

## FSkelMeshDNAReader::GetJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 717 · function

```
EScaleRepresentation FSkelMeshDNAReader::GetJointScaleRepresentation(uint16 JointIndex) const
```

Возвращает результат DNAReader->GetJointScaleRepresentation с аргументами JointIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает DNAReader->GetJointScaleRepresentation(JointIndex)
```

<a id="sym-94920"></a>

## FSkelMeshDNAReader::GetRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 722 · function

```
uint16 FSkelMeshDNAReader::GetRBFPoseCount() const
```

Возвращает результат DNAReader->GetRBFPoseCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–725

```
724 Возвращает DNAReader->GetRBFPoseCount()
```

<a id="sym-94921"></a>

## FSkelMeshDNAReader::GetRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 727 · function

```
FString FSkelMeshDNAReader::GetRBFPoseName(uint16 PoseIndex) const
```

Возвращает результат DNAReader->GetRBFPoseName с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 727–730

```
729 Возвращает DNAReader->GetRBFPoseName(PoseIndex)
```

<a id="sym-94922"></a>

## FSkelMeshDNAReader::GetRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 732 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetRBFPoseJointOutputIndices(uint16 PoseIndex) const
```

Возвращает результат DNAReader->GetRBFPoseJointOutputIndices с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 732–735

```
734 Возвращает DNAReader->GetRBFPoseJointOutputIndices(PoseIndex)
```

<a id="sym-94923"></a>

## FSkelMeshDNAReader::GetRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 737 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetRBFPoseBlendShapeChannelOutputIndices(uint16 PoseIndex) const
```

Возвращает результат DNAReader->GetRBFPoseBlendShapeChannelOutputIndices с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–740

```
739 Возвращает DNAReader->GetRBFPoseBlendShapeChannelOutputIndices(PoseIndex)
```

<a id="sym-94924"></a>

## FSkelMeshDNAReader::GetRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 742 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetRBFPoseAnimatedMapOutputIndices(uint16 PoseIndex) const
```

Возвращает результат DNAReader->GetRBFPoseAnimatedMapOutputIndices с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–745

```
744 Возвращает DNAReader->GetRBFPoseAnimatedMapOutputIndices(PoseIndex)
```

<a id="sym-94925"></a>

## FSkelMeshDNAReader::GetRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 747 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetRBFPoseJointOutputValues(uint16 PoseIndex) const
```

Возвращает результат DNAReader->GetRBFPoseJointOutputValues с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает DNAReader->GetRBFPoseJointOutputValues(PoseIndex)
```

<a id="sym-94926"></a>

## FSkelMeshDNAReader::GetRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 752 · function

```
float FSkelMeshDNAReader::GetRBFPoseScale(uint16 PoseIndex) const
```

Возвращает результат DNAReader->GetRBFPoseScale с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает DNAReader->GetRBFPoseScale(PoseIndex)
```

<a id="sym-94927"></a>

## FSkelMeshDNAReader::GetRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 757 · function

```
uint16 FSkelMeshDNAReader::GetRBFPoseControlCount() const
```

Возвращает результат DNAReader->GetRBFPoseControlCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–760

```
759 Возвращает DNAReader->GetRBFPoseControlCount()
```

<a id="sym-94928"></a>

## FSkelMeshDNAReader::GetRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 762 · function

```
FString FSkelMeshDNAReader::GetRBFPoseControlName(uint16 PoseControlIndex) const
```

Возвращает результат DNAReader->GetRBFPoseControlName с аргументами PoseControlIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 762–765

```
764 Возвращает DNAReader->GetRBFPoseControlName(PoseControlIndex)
```

<a id="sym-94929"></a>

## FSkelMeshDNAReader::GetRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 767 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetRBFPoseInputControlIndices(uint16 PoseIndex) const
```

Возвращает результат DNAReader->GetRBFPoseInputControlIndices с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает DNAReader->GetRBFPoseInputControlIndices(PoseIndex)
```

<a id="sym-94930"></a>

## FSkelMeshDNAReader::GetRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 772 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetRBFPoseOutputControlIndices(uint16 PoseIndex) const
```

Возвращает результат DNAReader->GetRBFPoseOutputControlIndices с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–775

```
774 Возвращает DNAReader->GetRBFPoseOutputControlIndices(PoseIndex)
```

<a id="sym-94931"></a>

## FSkelMeshDNAReader::GetRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 777 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetRBFPoseOutputControlWeights(uint16 PoseIndex) const
```

Возвращает результат DNAReader->GetRBFPoseOutputControlWeights с аргументами PoseIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–780

```
779 Возвращает DNAReader->GetRBFPoseOutputControlWeights(PoseIndex)
```

<a id="sym-94932"></a>

## FSkelMeshDNAReader::GetRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 782 · function

```
uint16 FSkelMeshDNAReader::GetRBFSolverCount() const
```

Возвращает результат DNAReader->GetRBFSolverCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–785

```
784 Возвращает DNAReader->GetRBFSolverCount()
```

<a id="sym-94933"></a>

## FSkelMeshDNAReader::GetRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 787 · function

```
uint16 FSkelMeshDNAReader::GetRBFSolverIndexListCount() const
```

Возвращает результат DNAReader->GetRBFSolverIndexListCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–790

```
789 Возвращает DNAReader->GetRBFSolverIndexListCount()
```

<a id="sym-94934"></a>

## FSkelMeshDNAReader::GetRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 792 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetRBFSolverIndicesForLOD(uint16 LOD) const
```

Возвращает результат DNAReader->GetRBFSolverIndicesForLOD с аргументами LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–795

```
794 Возвращает DNAReader->GetRBFSolverIndicesForLOD(LOD)
```

<a id="sym-94935"></a>

## FSkelMeshDNAReader::GetRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 797 · function

```
FString FSkelMeshDNAReader::GetRBFSolverName(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverName с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–800

```
799 Возвращает DNAReader->GetRBFSolverName(SolverIndex)
```

<a id="sym-94936"></a>

## FSkelMeshDNAReader::GetRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 802 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetRBFSolverRawControlIndices(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverRawControlIndices с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–805

```
804 Возвращает DNAReader->GetRBFSolverRawControlIndices(SolverIndex)
```

<a id="sym-94937"></a>

## FSkelMeshDNAReader::GetRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 807 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetRBFSolverPoseIndices(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverPoseIndices с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–810

```
809 Возвращает DNAReader->GetRBFSolverPoseIndices(SolverIndex)
```

<a id="sym-94938"></a>

## FSkelMeshDNAReader::GetRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 812 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetRBFSolverRawControlValues(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverRawControlValues с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–815

```
814 Возвращает DNAReader->GetRBFSolverRawControlValues(SolverIndex)
```

<a id="sym-94939"></a>

## FSkelMeshDNAReader::GetRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 817 · function

```
ERBFSolverType FSkelMeshDNAReader::GetRBFSolverType(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverType с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–820

```
819 Возвращает DNAReader->GetRBFSolverType(SolverIndex)
```

<a id="sym-94940"></a>

## FSkelMeshDNAReader::GetRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 822 · function

```
float FSkelMeshDNAReader::GetRBFSolverRadius(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverRadius с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–825

```
824 Возвращает DNAReader->GetRBFSolverRadius(SolverIndex)
```

<a id="sym-94941"></a>

## FSkelMeshDNAReader::GetRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 827 · function

```
EAutomaticRadius FSkelMeshDNAReader::GetRBFSolverAutomaticRadius(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverAutomaticRadius с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–830

```
829 Возвращает DNAReader->GetRBFSolverAutomaticRadius(SolverIndex)
```

<a id="sym-94942"></a>

## FSkelMeshDNAReader::GetRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 832 · function

```
float FSkelMeshDNAReader::GetRBFSolverWeightThreshold(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverWeightThreshold с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–835

```
834 Возвращает DNAReader->GetRBFSolverWeightThreshold(SolverIndex)
```

<a id="sym-94943"></a>

## FSkelMeshDNAReader::GetRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 837 · function

```
ERBFDistanceMethod FSkelMeshDNAReader::GetRBFSolverDistanceMethod(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverDistanceMethod с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–840

```
839 Возвращает DNAReader->GetRBFSolverDistanceMethod(SolverIndex)
```

<a id="sym-94944"></a>

## FSkelMeshDNAReader::GetRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 842 · function

```
ERBFNormalizeMethod FSkelMeshDNAReader::GetRBFSolverNormalizeMethod(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverNormalizeMethod с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–845

```
844 Возвращает DNAReader->GetRBFSolverNormalizeMethod(SolverIndex)
```

<a id="sym-94945"></a>

## FSkelMeshDNAReader::GetRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 847 · function

```
ERBFFunctionType FSkelMeshDNAReader::GetRBFSolverFunctionType(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverFunctionType с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–850

```
849 Возвращает DNAReader->GetRBFSolverFunctionType(SolverIndex)
```

<a id="sym-94946"></a>

## FSkelMeshDNAReader::GetRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 852 · function

```
ETwistAxis FSkelMeshDNAReader::GetRBFSolverTwistAxis(uint16 SolverIndex) const
```

Возвращает результат DNAReader->GetRBFSolverTwistAxis с аргументами SolverIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–855

```
854 Возвращает DNAReader->GetRBFSolverTwistAxis(SolverIndex)
```

<a id="sym-94947"></a>

## FSkelMeshDNAReader::GetTwistCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 857 · function

```
uint16 FSkelMeshDNAReader::GetTwistCount() const
```

Возвращает результат DNAReader->GetTwistCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–860

```
859 Возвращает DNAReader->GetTwistCount()
```

<a id="sym-94948"></a>

## FSkelMeshDNAReader::GetTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 862 · function

```
ETwistAxis FSkelMeshDNAReader::GetTwistSetupTwistAxis(uint16 TwistIndex) const
```

Возвращает результат DNAReader->GetTwistSetupTwistAxis с аргументами TwistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–865

```
864 Возвращает DNAReader->GetTwistSetupTwistAxis(TwistIndex)
```

<a id="sym-94949"></a>

## FSkelMeshDNAReader::GetTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 867 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetTwistInputControlIndices(uint16 TwistIndex) const
```

Возвращает результат DNAReader->GetTwistInputControlIndices с аргументами TwistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 867–870

```
869 Возвращает DNAReader->GetTwistInputControlIndices(TwistIndex)
```

<a id="sym-94950"></a>

## FSkelMeshDNAReader::GetTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 872 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetTwistOutputJointIndices(uint16 TwistIndex) const
```

Возвращает результат DNAReader->GetTwistOutputJointIndices с аргументами TwistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 872–875

```
874 Возвращает DNAReader->GetTwistOutputJointIndices(TwistIndex)
```

<a id="sym-94951"></a>

## FSkelMeshDNAReader::GetTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 877 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetTwistBlendWeights(uint16 TwistIndex) const
```

Возвращает результат DNAReader->GetTwistBlendWeights с аргументами TwistIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 877–880

```
879 Возвращает DNAReader->GetTwistBlendWeights(TwistIndex)
```

<a id="sym-94952"></a>

## FSkelMeshDNAReader::GetSwingCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 882 · function

```
uint16 FSkelMeshDNAReader::GetSwingCount() const
```

Возвращает результат DNAReader->GetSwingCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–885

```
884 Возвращает DNAReader->GetSwingCount()
```

<a id="sym-94953"></a>

## FSkelMeshDNAReader::GetSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 887 · function

```
ETwistAxis FSkelMeshDNAReader::GetSwingSetupTwistAxis(uint16 SwingIndex) const
```

Возвращает результат DNAReader->GetSwingSetupTwistAxis с аргументами SwingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 887–890

```
889 Возвращает DNAReader->GetSwingSetupTwistAxis(SwingIndex)
```

<a id="sym-94954"></a>

## FSkelMeshDNAReader::GetSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 892 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetSwingInputControlIndices(uint16 SwingIndex) const
```

Возвращает результат DNAReader->GetSwingInputControlIndices с аргументами SwingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–895

```
894 Возвращает DNAReader->GetSwingInputControlIndices(SwingIndex)
```

<a id="sym-94955"></a>

## FSkelMeshDNAReader::GetSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 897 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetSwingOutputJointIndices(uint16 SwingIndex) const
```

Возвращает результат DNAReader->GetSwingOutputJointIndices с аргументами SwingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 897–900

```
899 Возвращает DNAReader->GetSwingOutputJointIndices(SwingIndex)
```

<a id="sym-94956"></a>

## FSkelMeshDNAReader::GetSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 902 · function

```
TArrayView<const float> FSkelMeshDNAReader::GetSwingBlendWeights(uint16 SwingIndex) const
```

Возвращает результат DNAReader->GetSwingBlendWeights с аргументами SwingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–905

```
904 Возвращает DNAReader->GetSwingBlendWeights(SwingIndex)
```

<a id="sym-94957"></a>

## FSkelMeshDNAReader::GetMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 907 · function

```
uint16 FSkelMeshDNAReader::GetMLTypeCount() const
```

Возвращает результат DNAReader->GetMLTypeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 907–910

```
909 Возвращает DNAReader->GetMLTypeCount()
```

<a id="sym-94958"></a>

## FSkelMeshDNAReader::GetMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 912 · function

```
uint16 FSkelMeshDNAReader::GetMLOperationSetCount(uint16 MLTypeIndex) const
```

Возвращает результат DNAReader->GetMLOperationSetCount с аргументами MLTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–915

```
914 Возвращает DNAReader->GetMLOperationSetCount(MLTypeIndex)
```

<a id="sym-94959"></a>

## FSkelMeshDNAReader::GetMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 917 · function

```
uint16 FSkelMeshDNAReader::GetMLOperationCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Возвращает результат DNAReader->GetMLOperationCount с аргументами MLTypeIndex, MLOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 917–920

```
919 Возвращает DNAReader->GetMLOperationCount(MLTypeIndex, MLOperationSetIndex)
```

<a id="sym-94960"></a>

## FSkelMeshDNAReader::GetMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 922 · function

```
EMachineLearnedBehaviorOperationType FSkelMeshDNAReader::GetMLOperationType(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

AST · строки 922–925

```
924 Возвращает static_cast<EMachineLearnedBehaviorOperationType>(DNAReader->GetMLOperationType(MLTypeIndex, MLOperationSetIndex, MLOperationIndex))
```

<a id="sym-94961"></a>

## FSkelMeshDNAReader::GetMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 927 · function

```
TArrayView<const uint32> FSkelMeshDNAReader::GetMLOperationParameters(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

Возвращает результат DNAReader->GetMLOperationParameters с аргументами MLTypeIndex, MLOperationSetIndex, MLOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–930

```
929 Возвращает DNAReader->GetMLOperationParameters(MLTypeIndex, MLOperationSetIndex, MLOperationIndex)
```

<a id="sym-94962"></a>

## FSkelMeshDNAReader::GetMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 932 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetMLOperationDependencyOperationSetIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

Возвращает результат DNAReader->GetMLOperationDependencyOperationSetIndices с аргументами MLTypeIndex, MLOperationSetIndex, MLOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–935

```
934 Возвращает DNAReader->GetMLOperationDependencyOperationSetIndices(MLTypeIndex, MLOperationSetIndex, MLOperationIndex)
```

<a id="sym-94963"></a>

## FSkelMeshDNAReader::GetMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 937 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetMLOperationDependencyOperationIndices(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 MLOperationIndex) const
```

Возвращает результат DNAReader->GetMLOperationDependencyOperationIndices с аргументами MLTypeIndex, MLOperationSetIndex, MLOperationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–940

```
939 Возвращает DNAReader->GetMLOperationDependencyOperationIndices(MLTypeIndex, MLOperationSetIndex, MLOperationIndex)
```

<a id="sym-94964"></a>

## FSkelMeshDNAReader::GetMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 942 · function

```
uint16 FSkelMeshDNAReader::GetMLOperationIndexListCount(uint16 MLTypeIndex,uint16 MLOperationSetIndex) const
```

Возвращает результат DNAReader->GetMLOperationIndexListCount с аргументами MLTypeIndex, MLOperationSetIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–945

```
944 Возвращает DNAReader->GetMLOperationIndexListCount(MLTypeIndex, MLOperationSetIndex)
```

<a id="sym-94965"></a>

## FSkelMeshDNAReader::GetMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 947 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetMLOperationIndicesForLOD(uint16 MLTypeIndex,uint16 MLOperationSetIndex,uint16 LOD) const
```

Возвращает результат DNAReader->GetMLOperationIndicesForLOD с аргументами MLTypeIndex, MLOperationSetIndex, LOD. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–950

```
949 Возвращает DNAReader->GetMLOperationIndicesForLOD(MLTypeIndex, MLOperationSetIndex, LOD)
```

<a id="sym-94966"></a>

## FSkelMeshDNAReader::GetMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 952 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetMLJointsInputIndices() const
```

Возвращает результат DNAReader->GetMLJointsInputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 952–955

```
954 Возвращает DNAReader->GetMLJointsInputIndices()
```

<a id="sym-94967"></a>

## FSkelMeshDNAReader::GetMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 957 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetMLJointsOutputIndices() const
```

Возвращает результат DNAReader->GetMLJointsOutputIndices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 957–960

```
959 Возвращает DNAReader->GetMLJointsOutputIndices()
```

<a id="sym-94968"></a>

## FSkelMeshDNAReader::GetMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 962 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetMLJointsParameterKeys() const
```

Возвращает результат DNAReader->GetMLJointsParameterKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 962–965

```
964 Возвращает DNAReader->GetMLJointsParameterKeys()
```

<a id="sym-94969"></a>

## FSkelMeshDNAReader::GetMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 967 · function

```
TArrayView<const uint16> FSkelMeshDNAReader::GetMLJointsParameterValues() const
```

Возвращает результат DNAReader->GetMLJointsParameterValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 967–970

```
969 Возвращает DNAReader->GetMLJointsParameterValues()
```

<a id="sym-94970"></a>

## FSkelMeshDNAReader::Unload

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 972 · function

```
void FSkelMeshDNAReader::Unload(EDNADataLayer Layer)
```

AST · строки 972–975

```
974 Вызывает ensureMsgf(false, TEXT("Assest are not unloadable"))
```

<a id="sym-94971"></a>

## FSkelMeshDNAReader::GetConfig

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAReader.cpp, строка 978 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FDNAConfig & FSkelMeshDNAReader::GetConfig() const
```

Возвращает результат DNAReader->GetConfig без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 978–981

```
980 Возвращает DNAReader->GetConfig()
```

<a id="sym-94972"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY(LogDNAUtils)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-94973"></a>

## FCompareMorphTargetDeltas::operator ()

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 40 · function

```
bool FCompareMorphTargetDeltas::operator ()(const FMorphTargetDelta & A,const FMorphTargetDelta & B) const
```

AST · строки 40–43

```
42 Возвращает ((int32)A.SourceIdx - (int32)B.SourceIdx) < 0
```

<a id="sym-94974"></a>

## USkelMeshDNAUtils::USkelMeshDNAUtils

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 46 · function

```
USkelMeshDNAUtils::USkelMeshDNAUtils(const FObjectInitializer & ObjectInitializer)
```

AST · строки 46–49

```
47 Инициализирует — : Super(ObjectInitializer)
48 Пустое тело функции.
```

<a id="sym-94975"></a>

## USkelMeshDNAUtils::CreateMapForUpdatingNeutralMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 51 · function

```
FDNAToSkelMeshMap * USkelMeshDNAUtils::CreateMapForUpdatingNeutralMesh(IDNAReader * InDNAReader,USkeletalMesh * InSkelMesh)
```

AST · строки 51–64

```
53 Ветка препроцессора — #if WITH_EDITORONLY_DATA
54   Объявляет — FDNAToSkelMeshMap* DNAToSkelMeshMap = new FDNAToSkelMeshMap();
59   Вызывает DNAToSkelMeshMap->InitBaseMesh(InDNAReader, InSkelMesh)
60   Возвращает DNAToSkelMeshMap
61   Ветка препроцессора — #else
62     Возвращает nullptr
```

<a id="sym-94976"></a>

## USkelMeshDNAUtils::CreateMapForUpdatingNeutralMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 66 · function

```
FDNAToSkelMeshMap * USkelMeshDNAUtils::CreateMapForUpdatingNeutralMesh(USkeletalMesh * InSkelMesh)
```

AST · строки 66–76

```
68 Ветка препроцессора — #if WITH_EDITORONLY_DATA
69   Объявляет — FDNAToSkelMeshMap* DNAToSkelMeshMap = new FDNAToSkelMeshMap();
71   Вызывает DNAToSkelMeshMap->InitFromDNAAsset(InSkelMesh)
72   Возвращает DNAToSkelMeshMap
73   Ветка препроцессора — #else
74     Возвращает nullptr
```

<a id="sym-94977"></a>

## USkelMeshDNAUtils::UpdateJoints

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 80 · function

```
void USkelMeshDNAUtils::UpdateJoints(USkeletalMesh * InSkelMesh,IDNAReader * InDNAReader,FDNAToSkelMeshMap * InDNAToSkelMeshMap)
```

AST · строки 80–153

```
83 Объявляет — FReferenceSkeletonModifier RefSkelModifier(InSkelMesh->GetRefSkeleton(), InSkelMesh->GetSkeleton());
86 Объявляет — TArray<FTransform> RawBonePose = InSkelMesh->GetRefSkeleton().GetRawRefBonePose();
93 Объявляет — TArray<FTransform> ComponentTransforms;
94 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(InSkelMesh->GetRefSkeleton(), RawBonePose, ComponentTransforms)
96 Объявляет — const TArray<FMeshBoneInfo>& RawBoneInfo = InSkelMesh->GetRefSkeleton().GetRawRefBoneInfo();
99 Цикл — for (uint16 JointIndex = 0; JointIndex < InDNAReader->GetJointCount(); JointIndex++)
101   Объявляет — int32 BoneIndex = InDNAToSkelMeshMap->GetUEBoneIndex(JointIndex);
103   Объявляет — FTransform DNATransform = FTransform::Identity;
106   Объявляет — const FVector JointTranslation = InDNAReader->GetNeutralJointTranslation(JointIndex);
107   Объявляет — const FVector JointRotation = InDNAReader->GetNeutralJointRotation(JointIndex);
108   Объявляет — const ERotationUnit RotationUnit = InDNAReader->GetRotationUnit();
109   Объявляет — const auto Angle2Deg = [RotationUnit](float Value) { return (RotationUnit == ERotationUnit::Degrees) ? tdm::fdeg(Value).value : tdm::fdeg(tdm::frad(Value)).value; };
110   Объявляет — const FQuat Rotation = FQuat::MakeFromEuler({Angle2Deg(JointRotation.X), Angle2Deg(JointRotation.Y), Angle2Deg(JointRotation.Z)});
111   Вызывает DNATransform.SetTranslation(JointTranslation)
112   Вызывает DNATransform.SetRotation(Rotation)
117   Если (InDNAReader->GetJointParentIndex(JointIndex) == JointIndex)
119     Записывает в ComponentTransforms[BoneIndex] значение DNATransform
121   Иначе
123     Если (ensure(RawBoneInfo[BoneIndex].ParentIndex != INDEX_NONE))
125       Записывает в ComponentTransforms[BoneIndex] значение DNATransform * ComponentTransforms[RawBoneInfo[BoneIndex].ParentIndex]
129   Вызывает ComponentTransforms[BoneIndex].NormalizeRotation()
132 Цикл — for (uint16 BoneIndex = 0; BoneIndex < RawBoneInfo.Num(); BoneIndex++)
134   Объявляет — FTransform LocalTransform;
136   Если (BoneIndex == 0)
138     Записывает в LocalTransform значение ComponentTransforms[BoneIndex]
140   Иначе
142     Записывает в LocalTransform значение ComponentTransforms[BoneIndex].GetRelativeTransform(ComponentTransforms[RawBoneInfo[BoneIndex].ParentIndex])
145   Вызывает LocalTransform.NormalizeRotation()
147   Вызывает RefSkelModifier.UpdateRefPoseTransform(BoneIndex, LocalTransform)
151 Вызывает InSkelMesh->GetRefBasesInvMatrix().Reset()
152 Вызывает InSkelMesh->CalculateInvRefMatrices()
```

<a id="sym-94978"></a>

## USkelMeshDNAUtils::UpdateJoints::__anon9b5537440102

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 109 · function

```
USkelMeshDNAUtils::UpdateJoints::__anon9b5537440102(float Value)
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — [RotationUnit]
109 Возвращает (RotationUnit == ERotationUnit::Degrees) ? tdm::fdeg(Value).value : tdm::fdeg(tdm::frad(Value)).value
```

<a id="sym-94979"></a>

## USkelMeshDNAUtils::UpdateBaseMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 156 · function

```
void USkelMeshDNAUtils::UpdateBaseMesh(USkeletalMesh * InSkelMesh,IDNAReader * InDNAReader,FDNAToSkelMeshMap * InDNAToSkelMeshMap,ELodUpdateOption InUpdateOption)
```

AST · строки 156–200

```
159 Объявляет — FSkeletalMeshModel* ImportedModel = InSkelMesh->GetImportedModel();
161 Объявляет — int32 LODStart;
162 Объявляет — int32 LODRangeSize;
163 Вызывает GetLODRange(InUpdateOption, ImportedModel->LODModels.Num(), LODStart, LODRangeSize)
164 Цикл — for (int32 LODIndex = LODStart; LODIndex < LODRangeSize; LODIndex++)
166   Объявляет — FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[LODIndex];
167   Объявляет — int32 SectionIndex = 0;
168   Перебор — for (FSkelMeshSection& Section : LODModel.Sections)
170     Объявляет — int32& DNAMeshIndex = InDNAToSkelMeshMap->ImportVtxToDNAMeshIndex[LODIndex][Section.GetVertexBufferIndex()];
172     Объявляет — const int32 NumSoftVertices = Section.GetNumVertices();
173     Объявляет — auto& OverlappingMap = InDNAToSkelMeshMap->OverlappingVertices[LODIndex][SectionIndex];
174     Объявляет — int32 VertexBufferIndex = Section.GetVertexBufferIndex();
175     Цикл — for (int32 VertexIndex = 0; VertexIndex < NumSoftVertices; VertexIndex++)
177       Объявляет — int32& DNAVertexIndex = InDNAToSkelMeshMap->ImportVtxToDNAVtxIndex[LODIndex][VertexBufferIndex];
179       Если (DNAVertexIndex >= 0)
181         Объявляет — const FVector Position = InDNAReader->GetVertexPosition(DNAMeshIndex, DNAVertexIndex);
182         Объявляет — FSoftSkinVertex& Vertex = Section.SoftVertices[VertexIndex];
183         Записывает в Vertex.Position значение FVector3f{ Position }
186         Объявляет — TArray<int32>& OverlappedIndices = OverlappingMap[VertexIndex];
187         Объявляет — int32 OverlappingCount = OverlappedIndices.Num();
188         Цикл — for (int32 OverlappingIndex = 0; OverlappingIndex < OverlappingCount; ++OverlappingIndex)
190           Объявляет — int32 OverlappingVertexIndex = OverlappedIndices[OverlappingIndex];
191           Объявляет — FSoftSkinVertex& OverlappingVertex = Section.SoftVertices[OverlappingVertexIndex];
192           Записывает в OverlappingVertex.Position значение FVector3f{ Position }
195       Операция — VertexBufferIndex++
197     Операция — SectionIndex++
```

<a id="sym-94980"></a>

## USkelMeshDNAUtils::UpdateMorphTargets

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 203 · function

```
void USkelMeshDNAUtils::UpdateMorphTargets(USkeletalMesh * InSkelMesh,IDNAReader * InDNAReader,FDNAToSkelMeshMap * InDNAToSkelMeshMap,ELodUpdateOption InUpdateOption)
```

AST · строки 203–276

```
205 Объявляет — TArray<FDNABlendShapeTarget>& MeshBlendShapeTargets = InDNAToSkelMeshMap->GetMeshBlendShapeTargets();
206 Если (MeshBlendShapeTargets.Num() == 0)
208   Вызывает UE_LOGF(LogDNAUtils, Warning, "No morph targets updated!")
209   Завершает вызов без значения
211 Объявляет — FSkeletalMeshModel* ImportedModel = InSkelMesh->GetImportedModel();
213 Объявляет — uint16 ChannelCount = InDNAReader->GetBlendShapeChannelCount();
214 Вызывает ParallelFor(InSkelMesh->GetMorphTargets().Num(), [&](int32 MorphIndex) { UMorphTarget* MorphTarget = InSkelMesh->GetMorphTargets()[MorphIndex]; const FDNABlendShapeTarget& MeshTarget = MeshBlendShapeTargets[MorphIndex]; // First get all DNA deltas for current Morph Target. TArrayView<const uint32> BlendShapeVertexIndices = InDNAReader->GetBlendShapeTargetVertexIndices(MeshTarget.MeshIndex, MeshTarget.TargetIndex); const int32 NumOfDeltas = BlendShapeVertexIndices.Num(); if (NumOfDeltas > 0) { int32 LODStart; int32 LODRangeSize; GetLODRange(InUpdateOption, MorphTarget->GetMorphLODModels().Num(), LODStart, LODRangeSize); for (int32 LODIndex = LODStart; LODIndex < LODRangeSize; LODIndex++) { // MorphTarget vertex indices refer to full vertex index buffer of imported mesh. FMorphTargetLODModel& MorphLODModel = MorphTarget->GetMorphLODModels()[LODIndex]; MorphLODModel.NumBaseMeshVerts = NumOfDeltas; MorphLODModel.bGeneratedByEngine = false; MorphLODModel.SectionIndices.Empty(); MorphLODModel.Vertices.Reset(NumOfDeltas); TArrayView<const float> DeltaXs = InDNAReader->GetBlendShapeTargetDeltaXs(MeshTarget.MeshIndex, MeshTarget.TargetIndex); TArrayView<const float> DeltaYs = InDNAReader->GetBlendShapeTargetDeltaYs(MeshTarget.MeshIndex, MeshTarget.TargetIndex); TArrayView<const float> DeltaZs = InDNAReader->GetBlendShapeTargetDeltaZs(MeshTarget.MeshIndex, MeshTarget.TargetIndex); for (int32 DeltaIndex = 0; DeltaIndex < NumOfDeltas; DeltaIndex++) { FVector PositionDelta = FVector(DeltaXs[DeltaIndex], DeltaYs[DeltaIndex], DeltaZs[DeltaIndex]); FMorphTargetDelta MorphDelta; int32 DNAVertexIndex = BlendShapeVertexIndices[DeltaIndex]; int32 UEVertexIndex = InDNAToSkelMeshMap->ImportDNAVtxToUEVtxIndex[LODIndex][MeshTarget.MeshIndex][DNAVertexIndex]; if (UEVertexIndex > INDEX_NONE) { MorphDelta.SourceIdx = (uint32)UEVertexIndex; MorphDelta.PositionDelta = FVector3f{ PositionDelta }; MorphDelta.TangentZDelta = FVector3f::ZeroVector; MorphLODModel.Vertices.Add(MorphDelta); // Find section indices that are involved in these morph deltas. int32 SectionIdx = InDNAToSkelMeshMap->UEVertexToSectionIndices[LODIndex][UEVertexIndex]; if (!MorphLODModel.SectionIndices.Contains(SectionIdx) && SectionIdx > INDEX_NONE) { MorphLODModel.SectionIndices.Add(SectionIdx); } } } MorphLODModel.Vertices.Sort(FCompareMorphTargetDeltas()); } } else { int32 LODStart; int32 LODRangeSize; GetLODRange(InUpdateOption, MorphTarget->GetMorphLODModels().Num(), LODStart, LODRangeSize); for (int32 LODIndex = LODStart; LODIndex < LODRangeSize; LODIndex++) { FMorphTargetLODModel& MorphLODModel = MorphTarget->GetMorphLODModels()[LODIndex]; MorphLODModel.Reset(); } #ifdef DEBUG UE_LOGF(LogDNAUtils, Warning, " 0 deltas found for mesh %d and blend shape target %d", MeshTarget.MeshIndex, MeshTarget.TargetIndex); #endif } })
```

<a id="sym-94981"></a>

## USkelMeshDNAUtils::UpdateMorphTargets::__anon9b5537440202

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 215 · function

```
USkelMeshDNAUtils::UpdateMorphTargets::__anon9b5537440202(int32 MorphIndex)
```

Лямбда AST · строки 215–275

```
214 Захват лямбды — [&]
216 Объявляет — UMorphTarget* MorphTarget = InSkelMesh->GetMorphTargets()[MorphIndex];
217 Объявляет — const FDNABlendShapeTarget& MeshTarget = MeshBlendShapeTargets[MorphIndex];
219 Объявляет — TArrayView<const uint32> BlendShapeVertexIndices = InDNAReader->GetBlendShapeTargetVertexIndices(MeshTarget.MeshIndex, MeshTarget.TargetIndex);
220 Объявляет — const int32 NumOfDeltas = BlendShapeVertexIndices.Num();
221 Если (NumOfDeltas > 0)
223   Объявляет — int32 LODStart;
224   Объявляет — int32 LODRangeSize;
225   Вызывает GetLODRange(InUpdateOption, MorphTarget->GetMorphLODModels().Num(), LODStart, LODRangeSize)
226   Цикл — for (int32 LODIndex = LODStart; LODIndex < LODRangeSize; LODIndex++)
229     Объявляет — FMorphTargetLODModel& MorphLODModel = MorphTarget->GetMorphLODModels()[LODIndex];
230     Записывает в MorphLODModel.NumBaseMeshVerts значение NumOfDeltas
231     Записывает в MorphLODModel.bGeneratedByEngine значение false
232     Вызывает MorphLODModel.SectionIndices.Empty()
233     Вызывает MorphLODModel.Vertices.Reset(NumOfDeltas)
234     Объявляет — TArrayView<const float> DeltaXs = InDNAReader->GetBlendShapeTargetDeltaXs(MeshTarget.MeshIndex, MeshTarget.TargetIndex);
235     Объявляет — TArrayView<const float> DeltaYs = InDNAReader->GetBlendShapeTargetDeltaYs(MeshTarget.MeshIndex, MeshTarget.TargetIndex);
236     Объявляет — TArrayView<const float> DeltaZs = InDNAReader->GetBlendShapeTargetDeltaZs(MeshTarget.MeshIndex, MeshTarget.TargetIndex);
238     Цикл — for (int32 DeltaIndex = 0; DeltaIndex < NumOfDeltas; DeltaIndex++)
240       Объявляет — FVector PositionDelta = FVector(DeltaXs[DeltaIndex], DeltaYs[DeltaIndex], DeltaZs[DeltaIndex]);
241       Объявляет — FMorphTargetDelta MorphDelta;
242       Объявляет — int32 DNAVertexIndex = BlendShapeVertexIndices[DeltaIndex];
243       Объявляет — int32 UEVertexIndex = InDNAToSkelMeshMap->ImportDNAVtxToUEVtxIndex[LODIndex][MeshTarget.MeshIndex][DNAVertexIndex];
244       Если (UEVertexIndex > INDEX_NONE)
246         Записывает в MorphDelta.SourceIdx значение (uint32)UEVertexIndex
247         Записывает в MorphDelta.PositionDelta значение FVector3f{ PositionDelta }
248         Записывает в MorphDelta.TangentZDelta значение FVector3f::ZeroVector
249         Вызывает MorphLODModel.Vertices.Add(MorphDelta)
251         Объявляет — int32 SectionIdx = InDNAToSkelMeshMap->UEVertexToSectionIndices[LODIndex][UEVertexIndex];
252         Если (!MorphLODModel.SectionIndices.Contains(SectionIdx) && SectionIdx > INDEX_NONE)
254           Вызывает MorphLODModel.SectionIndices.Add(SectionIdx)
258     Вызывает MorphLODModel.Vertices.Sort(FCompareMorphTargetDeltas())
261 Иначе
263   Объявляет — int32 LODStart;
264   Объявляет — int32 LODRangeSize;
265   Вызывает GetLODRange(InUpdateOption, MorphTarget->GetMorphLODModels().Num(), LODStart, LODRangeSize)
266   Цикл — for (int32 LODIndex = LODStart; LODIndex < LODRangeSize; LODIndex++)
268     Объявляет — FMorphTargetLODModel& MorphLODModel = MorphTarget->GetMorphLODModels()[LODIndex];
269     Вызывает MorphLODModel.Reset()
271   Ветка препроцессора — #ifdef DEBUG
272     Вызывает UE_LOGF(LogDNAUtils, Warning, " 0 deltas found for mesh %d and blend shape target %d", MeshTarget.MeshIndex, MeshTarget.TargetIndex)
```

<a id="sym-94982"></a>

## USkelMeshDNAUtils::UpdateSkinWeights

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 279 · function

```
void USkelMeshDNAUtils::UpdateSkinWeights(USkeletalMesh * InSkelMesh,IDNAReader * InDNAReader,FDNAToSkelMeshMap * InDNAToSkelMeshMap,ELodUpdateOption InUpdateOption)
```

AST · строки 279–351

```
281 Объявляет — FSkeletalMeshModel* ImportedModel = InSkelMesh->GetImportedModel();
283 Объявляет — bool InfluenceMismatch = false;
285 Объявляет — int32 LODStart;
286 Объявляет — int32 LODRangeSize;
287 Вызывает GetLODRange(InUpdateOption, ImportedModel->LODModels.Num(), LODStart, LODRangeSize)
288 Цикл — for (int32 LODIndex = LODStart; LODIndex < LODRangeSize; ++LODIndex)
290   Объявляет — FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[LODIndex];
291   Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); SectionIndex++)
293     Объявляет — FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
294     Объявляет — const int32 DNAMeshIndex = InDNAToSkelMeshMap->ImportVtxToDNAMeshIndex[LODIndex][Section.GetVertexBufferIndex()];
296     Объявляет — const int32 NumEngineVertices = Section.GetNumVertices();
297     Цикл — for (int32 VertexIndex = 0; VertexIndex < NumEngineVertices; VertexIndex++)
299       Объявляет — const int32 VertexBufferIndex = VertexIndex + Section.GetVertexBufferIndex();
300       Объявляет — const int32 DNAVertexIndex = InDNAToSkelMeshMap->ImportVtxToDNAVtxIndex[LODIndex][VertexBufferIndex];
302       Если (DNAVertexIndex < 0)
302         Переходит к следующей итерации — continue;
304       Объявляет — TArrayView<const float> DNASkinWeights = InDNAReader->GetSkinWeightsValues(DNAMeshIndex, DNAVertexIndex);
305       Объявляет — TArrayView<const uint16> DNASkinJoints = InDNAReader->GetSkinWeightsJointIndices(DNAMeshIndex, DNAVertexIndex);
306       Объявляет — int32 SkinJointNum = DNASkinJoints.Num();
308       Объявляет — FSoftSkinVertex& Vertex = Section.SoftVertices[VertexIndex];
311       Если (Vertex.Color.B == 0)
313         Переходит к следующей итерации — continue;
316       Объявляет — FBoneIndexType InfluenceBones[MAX_TOTAL_INFLUENCES];
317       Объявляет — float InfluenceWeights[MAX_TOTAL_INFLUENCES];
319       Объявляет — int32 InfluenceIndex = 0;
320       Цикл — for (int32 Index = 0; Index < FMath::Min(SkinJointNum, MAX_TOTAL_INFLUENCES); ++Index)
323         Объявляет — const int32 UpdatedBoneId = InDNAToSkelMeshMap->GetUEBoneIndex(DNASkinJoints[InfluenceIndex]);
325         Объявляет — const int32 BoneMapIndex = Section.BoneMap.Find(UpdatedBoneId);
328         Если (BoneMapIndex != INDEX_NONE)
330           Записывает в InfluenceBones[InfluenceIndex] значение BoneMapIndex
331           Записывает в InfluenceWeights[InfluenceIndex] значение DNASkinWeights[Index]
332           Операция — InfluenceIndex++
336       Объявляет — using namespace UE::AnimationCore;
337       Вызывает FMemory::Memzero(Vertex.InfluenceBones)
338       Вызывает FMemory::Memzero(Vertex.InfluenceWeights)
340       Объявляет — FBoneWeights BoneWeights = FBoneWeights::Create(InfluenceBones, InfluenceWeights, InfluenceIndex);
341       Записывает в InfluenceIndex значение 0
342       Перебор — for (FBoneWeight BoneWeight: BoneWeights)
344         Записывает в Vertex.InfluenceBones[InfluenceIndex] значение BoneWeight.GetBoneIndex()
345         Записывает в Vertex.InfluenceWeights[InfluenceIndex] значение BoneWeight.GetRawWeight()
346         Операция — InfluenceIndex++
```

<a id="sym-94983"></a>

## USkelMeshDNAUtils::RebuildRenderData

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 354 · function

```
void USkelMeshDNAUtils::RebuildRenderData(USkeletalMesh * InSkelMesh)
```

AST · строки 354–398

```
356 Вызывает FPlatformTime::InitTiming()
359 Вызывает FAssetCompilingManager::Get().FinishCompilationForObjects({ InSkelMesh })
361 Объявляет — double StartTime = FPlatformTime::Seconds();
363 Вызывает InSkelMesh->FlushRenderState()
365 Объявляет — double TimeToFlush = FPlatformTime::Seconds();
367 Объявляет — FSkeletalMeshRenderData* RenderData = InSkelMesh->GetResourceForRendering();
368 Объявляет — int32 LODIndex = 0;
370 Перебор — for (FSkeletalMeshLODRenderData& LODRenderData : RenderData->LODRenderData)
372   Объявляет — FSkeletalMeshLODModel& LODModelRef = InSkelMesh->GetImportedModel()->LODModels[LODIndex];
373   Цикл — for (int32 i = 0; i < LODModelRef.Sections.Num(); i++)
375     Объявляет — FSkelMeshSection& ModelSection = LODModelRef.Sections[i];
376     Вызывает ModelSection.CalcMaxBoneInfluences()
377     Вызывает ModelSection.CalcUse16BitBoneIndex()
380   Объявляет — const FSkeletalMeshLODModel* LODModelPtr = &LODModelRef;
381   Вызывает LODRenderData.BuildFromLODModel(LODModelPtr)
382   Операция — LODIndex++
385 Объявляет — double TimeToRebuildModel = FPlatformTime::Seconds();
387 Если (FApp::CanEverRender())
390   Вызывает InSkelMesh->InitResources()
393 Объявляет — double TimeToInitResources = FPlatformTime::Seconds();
396 Объявляет — FScopedSkeletalMeshReregisterContexts ReregisterContext(InSkelMesh);
```

<a id="sym-94984"></a>

## USkelMeshDNAUtils::RebuildRenderData_VertexPosition

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 400 · function

```
void USkelMeshDNAUtils::RebuildRenderData_VertexPosition(USkeletalMesh * InSkelMesh,bool InRebuildTangents)
```

AST · строки 400–452

```
402 Если (!FApp::CanEverRender())
404   Завершает вызов без значения
409 Вызывает FAssetCompilingManager::Get().FinishCompilationForObjects({ InSkelMesh })
411 Объявляет — FSkeletalMeshModel* MeshModel = InSkelMesh->GetImportedModel();
412 Объявляет — FSkeletalMeshRenderData* RenderData = InSkelMesh->GetResourceForRendering();
414 Цикл — for (int32 LODIdx = 0; LODIdx < RenderData->LODRenderData.Num(); ++LODIdx)
416   Объявляет — FSkeletalMeshLODModel& LODModel = MeshModel->LODModels[LODIdx];
417   Объявляет — FSkeletalMeshLODRenderData& LODRenderData = RenderData->LODRenderData[LODIdx];
419   Вызывает ENQUEUE_RENDER_COMMAND(FSkelMeshDNAUpdatePositions) ([&LODModel, &LODRenderData, InRebuildTangents](FRHICommandListImmediate& RHICmdList) { LLM_SCOPE(ELLMTag::SkeletalMesh); TArray<FSoftSkinVertex> Vertices; LODModel.GetVertices(Vertices); check(Vertices.Num() == LODRenderData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices()); LODRenderData.StaticVertexBuffers.PositionVertexBuffer.Init(Vertices.Num()); for (int32 i = 0; i < Vertices.Num(); i++) { LODRenderData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(i) = Vertices[i].Position; if (InRebuildTangents) { LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(i, Vertices[i].TangentX, Vertices[i].TangentY, Vertices[i].TangentZ); } } FPositionVertexBuffer& VertexBuffer = LODRenderData.StaticVertexBuffers.PositionVertexBuffer; void* VertexBufferData = RHICmdList.LockBuffer(VertexBuffer.VertexBufferRHI, 0, VertexBuffer.GetNumVertices() * VertexBuffer.GetStride(), RLM_WriteOnly); FMemory::Memcpy(VertexBufferData, VertexBuffer.GetVertexData(), VertexBuffer.GetNumVertices() * VertexBuffer.GetStride()); RHICmdList.UnlockBuffer(VertexBuffer.VertexBufferRHI); if (InRebuildTangents) { FStaticMeshVertexBuffer& TangentsVertexBuffer = LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer; void* TangentsBufferData = RHICmdList.LockBuffer(TangentsVertexBuffer.TangentsVertexBuffer.VertexBufferRHI, 0, TangentsVertexBuffer.GetTangentSize(), RLM_WriteOnly); FMemory::Memcpy(TangentsBufferData, TangentsVertexBuffer.GetTangentData(), TangentsVertexBuffer.GetTangentSize()); RHICmdList.UnlockBuffer(TangentsVertexBuffer.TangentsVertexBuffer.VertexBufferRHI); } })
```

<a id="sym-94985"></a>

## USkelMeshDNAUtils::RebuildRenderData_VertexPosition::__anon9b5537440302

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 421 · function

```
USkelMeshDNAUtils::RebuildRenderData_VertexPosition::__anon9b5537440302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 421–449

```
420 Захват лямбды — [&LODModel, &LODRenderData, InRebuildTangents]
422 Вызывает LLM_SCOPE(ELLMTag::SkeletalMesh)
424 Объявляет — TArray<FSoftSkinVertex> Vertices;
425 Вызывает LODModel.GetVertices(Vertices)
426 Вызывает check(Vertices.Num() == LODRenderData.StaticVertexBuffers.PositionVertexBuffer.GetNumVertices())
427 Вызывает LODRenderData.StaticVertexBuffers.PositionVertexBuffer.Init(Vertices.Num())
428 Цикл — for (int32 i = 0; i < Vertices.Num(); i++)
430   Записывает в LODRenderData.StaticVertexBuffers.PositionVertexBuffer.VertexPosition(i) значение Vertices[i].Position
431   Если (InRebuildTangents)
433     Вызывает LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer.SetVertexTangents(i, Vertices[i].TangentX, Vertices[i].TangentY, Vertices[i].TangentZ)
437 Объявляет — FPositionVertexBuffer& VertexBuffer = LODRenderData.StaticVertexBuffers.PositionVertexBuffer;
438 Объявляет — void* VertexBufferData = RHICmdList.LockBuffer(VertexBuffer.VertexBufferRHI, 0, VertexBuffer.GetNumVertices() * VertexBuffer.GetStride(), RLM_WriteOnly);
439 Вызывает FMemory::Memcpy(VertexBufferData, VertexBuffer.GetVertexData(), VertexBuffer.GetNumVertices() * VertexBuffer.GetStride())
440 Вызывает RHICmdList.UnlockBuffer(VertexBuffer.VertexBufferRHI)
442 Если (InRebuildTangents)
444   Объявляет — FStaticMeshVertexBuffer& TangentsVertexBuffer = LODRenderData.StaticVertexBuffers.StaticMeshVertexBuffer;
445   Объявляет — void* TangentsBufferData = RHICmdList.LockBuffer(TangentsVertexBuffer.TangentsVertexBuffer.VertexBufferRHI, 0, TangentsVertexBuffer.GetTangentSize(), RLM_WriteOnly);
446   Вызывает FMemory::Memcpy(TangentsBufferData, TangentsVertexBuffer.GetTangentData(), TangentsVertexBuffer.GetTangentSize())
447   Вызывает RHICmdList.UnlockBuffer(TangentsVertexBuffer.TangentsVertexBuffer.VertexBufferRHI)
```

<a id="sym-94986"></a>

## USkelMeshDNAUtils::UpdateJointBehavior

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 454 · function

```
void USkelMeshDNAUtils::UpdateJointBehavior(USkeletalMeshComponent * InSkelMeshComponent)
```

Передаёт управление InSkelMeshComponent->InitAnim с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 454–463

```
462 Вызывает InSkelMeshComponent->InitAnim(true)
```

<a id="sym-94987"></a>

## USkelMeshDNAUtils::GetMeshDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 465 · function

```
UDNAAsset * USkelMeshDNAUtils::GetMeshDNA(USkeletalMesh * InSkelMesh)
```

AST · строки 465–473

```
467 Если (InSkelMesh)
469   Возвращает InSkelMesh->GetAssetUserData<UDNAAsset>()
472 Возвращает nullptr
```

<a id="sym-94988"></a>

## USkelMeshDNAUtils::GetMeshDNAAsset

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 475 · function

```
UDNA * USkelMeshDNAUtils::GetMeshDNAAsset(USkeletalMesh * InSkelMesh)
```

AST · строки 475–485

```
477 Если (InSkelMesh)
479   Если (UDNAAssetUserData* DNAUserData = InSkelMesh->GetAssetUserData<UDNAAssetUserData>())
481     Возвращает DNAUserData->DNAAsset
484 Возвращает nullptr
```

<a id="sym-94989"></a>

## USkelMeshDNAUtils::GetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 487 · function

```
TSharedPtr<IDNAReader> USkelMeshDNAUtils::GetDNAReader(USkeletalMesh * InSkelMesh)
```

AST · строки 487–503

```
489 Если (InSkelMesh)
491   Если (UDNA* DNAAsset = GetMeshDNAAsset(InSkelMesh))
493     Возвращает DNAAsset->GetDNAReader()
497   Если (UDNAAsset* OldDNAAsset = GetMeshDNA(InSkelMesh))
499     Возвращает OldDNAAsset->GetDNAReader()
502 Возвращает nullptr
```

<a id="sym-94990"></a>

## USkelMeshDNAUtils::SetDNAReader

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/SkelMeshDNAUtils.cpp, строка 505 · function

```
void USkelMeshDNAUtils::SetDNAReader(USkeletalMesh * InSkelMesh,TSharedPtr<IDNAReader> InDNAReader,EDNACopyPolicy CopyPolicy,ERigLogicInitPolicy InitPolicy)
```

AST с фрагментами · строки 505–533

```
507 Если (InSkelMesh)
509   Объявляет — UDNA* DNAAsset = GetMeshDNAAsset(InSkelMesh);
511   Объявляет — UDNAAsset* OldDNAAsset = GetMeshDNA(InSkelMesh);
518   Вызывает ensureMsgf(!(DNAAsset && OldDNAAsset), TEXT("USkelMeshDNAUtils::SetDNAReader: skeletal mesh '%s' has both UDNA and UDNAAsset attached. ") TEXT("This is not expected -- callers using ERigLogicInitPolicy::Defer assume only one is present."), *InSkelMesh->GetName())
523   Если (DNAAsset)
525     Вызывает DNAAsset->SetDNAReader(InDNAReader, CopyPolicy, InitPolicy)
528   Если (OldDNAAsset)
530     Вызывает OldDNAAsset->SetDNAReader(InDNAReader, CopyPolicy, InitPolicy)
```

<a id="sym-94991"></a>

## UE::RigLogic::Tests::GetTestDNAFilePath

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 48 · function

```
FString UE::RigLogic::Tests::GetTestDNAFilePath()
```

AST · строки 48–52

```
50 Объявляет — const FString PluginDir = FPaths::Combine(FPaths::EnginePluginsDir(), TEXT("Animation"), TEXT("RigLogic"));
51 Возвращает FPaths::Combine(PluginDir, TEXT("Content"), TEXT("Test"), TEXT("DNA"), TEXT("rl_unit_behavior_test.dna"))
```

<a id="sym-94992"></a>

## UE::RigLogic::Tests::BuildSkeletonForDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 58 · function

```
USkeleton * UE::RigLogic::Tests::BuildSkeletonForDNA(const IDNAReader & DNAReader)
```

AST · строки 58–80

```
60 Объявляет — USkeleton* Skeleton = NewObject<USkeleton>(GetTransientPackage(), NAME_None, RF_Transient);
61 Вызывает check(Skeleton != nullptr)
62 Объявляет — FReferenceSkeletonModifier Modifier(Skeleton);
64 Объявляет — const uint16 JointCount = DNAReader.GetJointCount();
65 Цикл — for (uint16 JointIndex = 0; JointIndex < JointCount; ++JointIndex)
67   Объявляет — const FString JointName = DNAReader.GetJointName(JointIndex);
68   Объявляет — const uint16 ParentIndex = DNAReader.GetJointParentIndex(JointIndex);
70   Объявляет — int32 ParentBoneIndex = INDEX_NONE;
71   Если (ParentIndex != JointIndex)
73     Объявляет — const FString ParentName = DNAReader.GetJointName(ParentIndex);
74     Записывает в ParentBoneIndex значение Modifier.FindBoneIndex(FName(*ParentName))
76   Объявляет — const FMeshBoneInfo Info(FName(*JointName), JointName, ParentBoneIndex);
77   Вызывает Modifier.Add(Info, FTransform::Identity)
79 Возвращает Skeleton
```

<a id="sym-94993"></a>

## UE::RigLogic::Tests::BuildSkeletalMeshForDNA

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 87 · function

```
USkeletalMesh * UE::RigLogic::Tests::BuildSkeletalMeshForDNA(USkeleton * Skeleton,const IDNAReader & DNAReader)
```

AST · строки 87–118

```
89 Объявляет — USkeletalMesh* Mesh = NewObject<USkeletalMesh>(GetTransientPackage(), NAME_None, RF_Transient);
90 Вызывает check(Mesh != nullptr)
91 Вызывает Mesh->SetSkeleton(Skeleton)
92 Вызывает Mesh->SetRefSkeleton(Skeleton->GetReferenceSkeleton())
94 Объявляет — const uint16 LODCount = DNAReader.GetLODCount();
95 Объявляет — TSet<FName> RegisteredNames;
96 Объявляет — TArray<UMorphTarget*> MorphTargetList = Mesh->GetMorphTargets();
97 Цикл — for (uint16 LODIndex = 0; LODIndex < LODCount; ++LODIndex)
99   Объявляет — TArrayView<const uint16> Mappings = DNAReader.GetMeshBlendShapeChannelMappingIndicesForLOD(LODIndex);
100   Перебор — for (const uint16 MappingIndex : Mappings)
102     Объявляет — const FMeshBlendShapeChannelMapping Mapping = DNAReader.GetMeshBlendShapeChannelMapping(MappingIndex);
103     Объявляет — const FString MeshName = DNAReader.GetMeshName(Mapping.MeshIndex);
104     Объявляет — const FString BlendShapeName = DNAReader.GetBlendShapeChannelName(Mapping.BlendShapeChannelIndex);
105     Объявляет — const FName MorphTargetName(*(MeshName + TEXT("__") + BlendShapeName));
107     Если (!RegisteredNames.Contains(MorphTargetName))
109       Объявляет — UMorphTarget* MorphTarget = NewObject<UMorphTarget>(Mesh, MorphTargetName, RF_Transient);
110       Вызывает MorphTargetList.Add(MorphTarget)
111       Вызывает RegisteredNames.Add(MorphTargetName)
115 Вызывает Mesh->SetMorphTargets(MorphTargetList)
116 Вызывает Mesh->InitMorphTargets(/*bInKeepEmptyMorphTargets=*/true)
117 Возвращает Mesh
```

<a id="sym-94994"></a>

## UE::RigLogic::Tests::AttachDNAToMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 120 · function

```
UDNA * UE::RigLogic::Tests::AttachDNAToMesh(USkeletalMesh * Mesh,const FString & DNAFilePath)
```

AST · строки 120–132

```
124 Объявляет — UDNA* DNA = ReadDNAAssetFromFile(DNAFilePath, Mesh);
125 Если (DNA)
127   Объявляет — UDNAAssetUserData* UserData = NewObject<UDNAAssetUserData>(Mesh, NAME_None, RF_Transient);
128   Записывает в UserData->DNAAsset значение DNA
129   Вызывает Mesh->AddAssetUserData(UserData)
131 Возвращает DNA
```

<a id="sym-94995"></a>

## UE::RigLogic::Tests::AttachLegacyDNAToMesh

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 134 · function

```
UDNAAsset * UE::RigLogic::Tests::AttachLegacyDNAToMesh(USkeletalMesh * Mesh,const FString & DNAFilePath)
```

AST · строки 134–142

```
136 Объявляет — UDNAAsset* DNAAsset = NewObject<UDNAAsset>(Mesh, NAME_None, RF_Transient);
137 Если (DNAAsset && DNAAsset->Init(DNAFilePath))
139   Вызывает Mesh->AddAssetUserData(Cast<UAssetUserData>(DNAAsset))
141 Возвращает DNAAsset
```

<a id="sym-94996"></a>

## UE::RigLogic::Tests::BuildSkeletalMeshComponent

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 144 · function

```
USkeletalMeshComponent * UE::RigLogic::Tests::BuildSkeletalMeshComponent(USkeletalMesh * Mesh)
```

AST · строки 144–165

```
146 Объявляет — USkeletalMeshComponent* Component = NewObject<USkeletalMeshComponent>(GetTransientPackage(), NAME_None, RF_Transient);
147 Вызывает check(Component != nullptr)
155 Вызывает Component->SetSkinnedAssetAndUpdate(Mesh, /*bReinitPose=*/true)
157 Объявляет — const int32 NumBones = Mesh->GetRefSkeleton().GetNum();
158 Вызывает Component->RequiredBones.Reset(NumBones)
159 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
161   Вызывает Component->RequiredBones.Add(static_cast<FBoneIndexType>(BoneIndex))
163 Вызывает Component->RequiredBones.Sort()
164 Возвращает Component
```

<a id="sym-94997"></a>

## UE::RigLogic::Tests::BuildAnimInstance

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 167 · function

```
UAnimInstance * UE::RigLogic::Tests::BuildAnimInstance(USkeletalMeshComponent * Component)
```

AST · строки 167–174

```
171 Объявляет — UAnimInstance* AnimInstance = NewObject<UAnimInstance>(Component, UAnimInstance::StaticClass(), NAME_None, RF_Transient);
172 Вызывает check(AnimInstance != nullptr)
173 Возвращает AnimInstance
```

<a id="sym-94998"></a>

## UE::RigLogic::Tests::GetSentinelTransform

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 181 · function

```
FTransform UE::RigLogic::Tests::GetSentinelTransform()
```

AST · строки 181–187

```
183 Возвращает FTransform( FQuat(0.4f, 0.3f, 0.2f, 0.1f).GetNormalized(), FVector(1234.5f, -987.65f, 4242.0f), FVector(2.5f, 3.5f, 4.5f))
```

<a id="sym-94999"></a>

## UE::RigLogic::Tests::SeedSentinelPose

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 192 · function

```
void UE::RigLogic::Tests::SeedSentinelPose(FPoseContext & OutputContext)
```

AST · строки 192–200

```
194 Вызывает OutputContext.ResetToRefPose()
195 Объявляет — const FTransform Sentinel = GetSentinelTransform();
196 Перебор — for (FCompactPoseBoneIndex CompactIndex : OutputContext.Pose.ForEachBoneIndex())
198   Записывает в OutputContext.Pose[CompactIndex] значение Sentinel
```

<a id="sym-95000"></a>

## UE::RigLogic::Tests::SnapshotCurves

Plugins/Animation/RigLogic/Source/RigLogicModule/Private/Tests/AnimNode_RigLogic_Test.cpp, строка 202 · function

```
TMap<FName,float> UE::RigLogic::Tests::SnapshotCurves(const FPoseContext & OutputContext)
```

AST · строки 202–210

```
204 Объявляет — TMap<FName, float> Result;
205 Вызывает OutputContext.Curve.ForEachElement([&Result](const UE::Anim::FCurveElement& InElement) { Result.Add(InElement.Name, InElement.Value); })
209 Возвращает Result
```

