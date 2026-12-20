# Записи 1236001–1237000

[По модулям](README.md) · [Предыдущий том](symbols-1236.md) · [Следующий том](symbols-1238.md)

<a id="sym-1236001"></a>

## VectorRoundToIntHalfToEvenTest

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4094 · function

```
VectorRegister4Int VectorRoundToIntHalfToEvenTest(const VectorRegister4Float & Vec)
```

Возвращает результат VectorRoundToIntHalfToEven с аргументами Vec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4094–4097

```
4096 Возвращает VectorRoundToIntHalfToEven(Vec)
```

<a id="sym-1236002"></a>

## FMathVectorRoundToIntHalfToEvenTestsClass::MathVectorRoundToIntHalfToEvenTest

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4101 · function

```
bool FMathVectorRoundToIntHalfToEvenTestsClass::MathVectorRoundToIntHalfToEvenTest()
```

AST · строки 4101–4170

```
4103 Объявляет — const bool bSkipScalar = false;
4105 Операция — struct FMathVectorRoundToIntHalfToEvenTestsRoundToInt { static int RoundToInt(float F) { return int(FMath::RoundHalfToEven(F)); } }
4112 Объявляет — TTestEqualAfterVectorRounding<FMathVectorRoundToIntHalfToEvenTestsClass, &VectorRoundToIntHalfToEvenTest, &FMathVectorRoundToIntHalfToEvenTestsRoundToInt::RoundToInt> TestEqualAfterVectorRounding(*this);
4114 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-Zero"), 0.0f, 0)
4115 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-One"), 1.0f, 1)
4116 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-LessHalf"), 1.4f, 1)
4117 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegGreaterHalf"), -1.4f, -1)
4118 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-LessNearHalf"), 1.4999999f, 1)
4119 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegGreaterNearHalf"), -1.4999999f, -1)
4120 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-Half"), 1.5f, 2)
4121 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegHalf"), -1.5f, -2)
4122 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-GreaterNearHalf"), 1.5000001f, 2)
4123 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegLesserNearHalf"), -1.5000001f, -2)
4124 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-GreaterThanHalf"), 1.6f, 2)
4125 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegLesserThanHalf"), -1.6f, -2)
4127 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-TwoToOneBitPrecision"), 4194303.25f, 4194303)
4128 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-TwoToOneBitPrecision"), 4194303.5f, 4194304)
4129 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-TwoToOneBitPrecision"), 4194303.75f, 4194304)
4130 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-TwoToOneBitPrecision"), 4194304.0f, 4194304)
4131 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-TwoToOneBitPrecision"), 4194304.5f, 4194304)
4132 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegTwoToOneBitPrecision"), -4194303.25f, -4194303)
4133 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegTwoToOneBitPrecision"), -4194303.5f, -4194304)
4134 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegTwoToOneBitPrecision"), -4194303.75f, -4194304)
4135 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegTwoToOneBitPrecision"), -4194304.0f, -4194304)
4136 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegTwoToOneBitPrecision"), -4194304.5f, -4194304)
4138 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-OneToZeroBitPrecision"), 8388607.0f, 8388607)
4139 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-OneToZeroBitPrecision"), 8388607.5f, 8388608)
4140 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-OneToZeroBitPrecision"), 8388608.0f, 8388608)
4141 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-OneToZeroBitPrecision"), 8388608.5f, 8388608)
4143 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-OneToZeroBitPrecision"), 8388609.5f, 8388610)
4145 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegOneToZeroBitPrecision"), -8388607.0f, -8388607)
4146 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegOneToZeroBitPrecision"), -8388607.5f, -8388608)
4147 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegOneToZeroBitPrecision"), -8388608.0f, -8388608)
4148 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegOneToZeroBitPrecision"), -8388608.5f, -8388608)
4150 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegOneToZeroBitPrecision"), -8388609.5f, -8388610)
4153 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-ZeroBitPrecision"), 16777215.5f, 16777216)
4154 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-ZeroBitPrecision"), 16777216.0f, 16777216)
4155 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-ZeroBitPrecision"), 16777216.5f, 16777216)
4156 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-ZeroBitPrecision"), 16777217.0f, 16777216)
4157 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-ZeroBitPrecision"), 16777217.5f, 16777218)
4159 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegZeroBitPrecision"), -16777215.5f, -16777216)
4160 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegZeroBitPrecision"), -16777216.0f, -16777216)
4161 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegZeroBitPrecision"), -16777216.5f, -16777216)
4162 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegZeroBitPrecision"), -16777217.0f, -16777216)
4163 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-NegZeroBitPrecision"), -16777217.5f, -16777218)
4165 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-FloatMax"), -FLT_MAX, INT32_MIN)
4167 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-FloatMin"), FLT_MIN, 0)
4168 Вызывает TestEqualAfterVectorRounding(TEXT("VectorRound32-FloatMin"), -FLT_MIN, 0)
4169 Возвращает true
```

<a id="sym-1236003"></a>

## FMathVectorRoundToIntHalfToEvenTestsClass::MathVectorRoundToIntHalfToEvenTest::FMathVectorRoundToIntHalfToEvenTestsRoundToInt::RoundToInt

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4107 · function

```
int FMathVectorRoundToIntHalfToEvenTestsClass::MathVectorRoundToIntHalfToEvenTest::FMathVectorRoundToIntHalfToEvenTestsRoundToInt::RoundToInt(float F)
```

AST · строки 4107–4110

```
4109 Возвращает int(FMath::RoundHalfToEven(F))
```

<a id="sym-1236004"></a>

## MathVectorRoundToIntHalfToEvenTest

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4176 · prototype

```
Instance. MathVectorRoundToIntHalfToEvenTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236005"></a>

## FIsNearlyEqualByULPTestClass::CheckMessage

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4323 · function

```
void FIsNearlyEqualByULPTestClass::CheckMessage(const FString & What,bool Value)
```

Передаёт управление CHECK_MESSAGE с аргументами *What, Value. Сам вызов записан как отдельная инструкция.

AST · строки 4323–4326

```
4325 Вызывает CHECK_MESSAGE(*What, Value)
```

<a id="sym-1236006"></a>

## FIsNearlyEqualByULPTestClass::CheckFalseMessage

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4328 · function

```
void FIsNearlyEqualByULPTestClass::CheckFalseMessage(const FString & What,bool Value)
```

Передаёт управление CHECK_FALSE_MESSAGE с аргументами *What, Value. Сам вызов записан как отдельная инструкция.

AST · строки 4328–4331

```
4330 Вызывает CHECK_FALSE_MESSAGE(*What, Value)
```

<a id="sym-1236007"></a>

## FIsNearlyEqualByULPTestClass::IsNearlyEqualByULPTest

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4333 · function

```
bool FIsNearlyEqualByULPTestClass::IsNearlyEqualByULPTest()
```

AST с фрагментами · строки 4333–4422

```
4334 Объявляет — static const float FloatNan = std::numeric_limits<float>::quiet_NaN();
4335 Объявляет — static const double DoubleNan = std::numeric_limits<double>::quiet_NaN();
4337 Объявляет — static const float FloatInf = std::numeric_limits<float>::infinity();
4338 Объявляет — static const double DoubleInf = std::numeric_limits<double>::infinity();
4340 Объявляет — float FloatTrueMin;
4341 Объявляет — double DoubleTrueMin;
4347 Объявляет — uint32 FloatTrueMinInt = 0x00000001U;
4348 Объявляет — uint64 DoubleTrueMinInt = 0x0000000000000001ULL;
4350 Вызывает ::memcpy(&FloatTrueMin, &FloatTrueMinInt, sizeof(FloatTrueMinInt))
4351 Вызывает ::memcpy(&DoubleTrueMin, &DoubleTrueMinInt, sizeof(DoubleTrueMinInt))
4355 Объявляет — static struct TestItem { const FString& Name; bool Predicate; struct { float A; float B; } F; struct { double A; double B; } D; int ULP = 4; } TestItems[] = { {"ZeroEqual", true, {0.0f, 0.0f}, {0.0, 0.0}}, {"OneEqual", true, {1.0f, 1.0f}, {1.0, 1.0}}, {"MinusOneEqual", true, {-1.0f, -1.0f}, {-1.0, -1.0}}, {"PlusMinusOneNotEqual", false, {-1.0f, 1.0f}, {-1.0, 1.0}}, {"NanEqualFail", false, {FloatNan, FloatNan}, {DoubleNan, DoubleNan}}, // FLT_EPSILON is the smallest quantity that can be added to 1.0 and still be considered a distinct number {"OneULPDistUp", true, {1.0f, 1.0f + FLT_EPSILON}, {1.0, 1.0 + DBL_EPSILON}, 1}, // Going below one, we need to halve the epsilon, since the exponent has been lowered by one and hence the // numerical density doubles between 0.5 and 1.0. {"OneULPDistDown", true, {1.0f, 1.0f - (FLT_EPSILON / 2.0f)}, {1.0, 1.0 - (DBL_EPSILON / 2.0)}, 1}, // Make sure the ULP distance is computed correctly for double epsilon. {"TwoULPDist", true, {1.0f, 1.0f + 2 * FLT_EPSILON}, {1.0, 1.0 + 2 * DBL_EPSILON}, 2}, {"TwoULPDistFail", false, {1.0f, 1.0f + 2 * FLT_EPSILON}, {1.0, 1.0 + 2 * DBL_EPSILON}, 1}, // Check if the same test works for higher exponents on both sides. {"ONeULPDistEight", true, {8.0f, 8.0f + 8.0f * FLT_EPSILON}, {8.0, 8.0 + 8.0 * DBL_EPSILON}, 1}, {"ONeULPDistFailEight", false, {8.0f, 8.0f + 16.0f * FLT_EPSILON}, {8.0, 8.0 + 16.0 * DBL_EPSILON}, 1}, // Test for values around the zero point. {"AroundZero", true, {-FloatTrueMin, FloatTrueMin}, {-DoubleTrueMin, DoubleTrueMin}, 2}, {"AroundZeroFail", false, {-FloatTrueMin, FloatTrueMin}, {-DoubleTrueMin, DoubleTrueMin}, 1}, // Test for values close to zero and zero. {"PosNextToZero", true, {0, FloatTrueMin}, {0, DoubleTrueMin}, 1}, {"NegNextToZero", true, {-FloatTrueMin, 0}, {-DoubleTrueMin, 0}, 1}, // Should fail, even for maximum ULP distance. {"InfAndMaxFail", false, {FLT_MAX, FloatInf}, {DBL_MAX, DoubleInf}, INT32_MAX}, {"InfAndNegInfFail", false, {-FloatInf, FloatInf}, {-DoubleInf, DoubleInf}, INT32_MAX}, // Two infinities of the same sign should compare the same, regardless of ULP. {"InfAndInf", true, {FloatInf, FloatInf}, {DoubleInf, DoubleInf}, 0}, };
4411 Объявляет — void(FIsNearlyEqualByULPTestClass::*FuncTrue)(const FString&, bool) = &FIsNearlyEqualByULPTestClass::CheckMessage;
4412 Объявляет — void(FIsNearlyEqualByULPTestClass::*FuncFalse)(const FString&, bool) = &FIsNearlyEqualByULPTestClass::CheckFalseMessage;
4414 Перебор — for (const TestItem& Item : TestItems)
4416   Объявляет — auto Func = Item.Predicate ? FuncTrue : FuncFalse;
4418   Операция — (this->*Func)(Item.Name + "-Float", FMath::IsNearlyEqualByULP(Item.F.A, Item.F.B, Item.ULP))
4419   Операция — (this->*Func)(Item.Name + "-Double", FMath::IsNearlyEqualByULP(Item.D.A, Item.D.B, Item.ULP))
4421 Возвращает true
```

<a id="sym-1236008"></a>

## IsNearlyEqualByULPTest

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4452 · prototype

```
Instance. IsNearlyEqualByULPTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236009"></a>

## UE_ARRAY_COUNT

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4494 · prototype

```
static_assert (==UE_ARRAY_COUNT (IntTestCases),"IntTestCases use the value from FloatTestCases and must be the same length") UE_ARRAY_COUNT(FloatTestCases)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-1236010"></a>

## __anon346af9ad0602

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4497 · function

```
__anon346af9ad0602(const TCHAR* FunctionName, double Input)
```

Лямбда AST · строки 4497–4500

```
4497 Захват лямбды — [&TestNameBuffer]
4498 Вызывает FCString::Snprintf(TestNameBuffer, UE_ARRAY_COUNT(TestNameBuffer), TEXT("%s(%lf)"), FunctionName, Input)
4499 Возвращает TestNameBuffer
```

<a id="sym-1236011"></a>

## __anon346af9ad0702

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4563 · function

```
__anon346af9ad0702(const TCHAR* SubFunctionName, float(*ComputeMath)(float Input), float(*ComputeGeneric)(float Input))
```

Лямбда AST · строки 4563–4583

```
4562 Захват лямбды — []
4564 Объявляет — double StartTime = FPlatformTime::Seconds();
4565 Объявляет — const float StartInput = 0.6f;
4566 Объявляет — const float NumTrials = 10.f * 1000.f * 1000.f;
4567 Объявляет — const float MicroSecondsPerSecond = 1000 * 1000.f;
4568 Цикл — for (float Input = StartInput; Input < NumTrials; Input += 1.0f)
4570   Обновляет ForceCompileFloat операцией += с ComputeMath(Input)
4572 Объявляет — double EndTime = FPlatformTime::Seconds();
4573 Объявляет — double FMathDuration = EndTime - StartTime;
4574 Записывает в StartTime значение FPlatformTime::Seconds()
4575 Цикл — for (float Input = 0.6f; Input < 10 * 1000 * 1000; Input += 1.0f)
4577   Обновляет ForceCompileFloat операцией += с ComputeGeneric(Input)
4579 Записывает в EndTime значение FPlatformTime::Seconds()
4580 Объявляет — double GenericDuration = EndTime - StartTime;
4582 Вызывает UE_LOGF(LogInit, Log, "%ls: FMath time: %lfus, Generic: %lfus", SubFunctionName, FMathDuration * MicroSecondsPerSecond / NumTrials, GenericDuration * MicroSecondsPerSecond / NumTrials)
```

<a id="sym-1236012"></a>

## __anon346af9ad0802

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4585 · function

```
__anon346af9ad0802(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236012)

<a id="sym-1236013"></a>

## __anon346af9ad0902

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4585 · function

```
__anon346af9ad0902(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236013)

<a id="sym-1236014"></a>

## __anon346af9ad0a02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4586 · function

```
__anon346af9ad0a02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236014)

<a id="sym-1236015"></a>

## __anon346af9ad0b02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4586 · function

```
__anon346af9ad0b02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236015)

<a id="sym-1236016"></a>

## __anon346af9ad0c02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4587 · function

```
__anon346af9ad0c02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236016)

<a id="sym-1236017"></a>

## __anon346af9ad0d02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4587 · function

```
__anon346af9ad0d02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236017)

<a id="sym-1236018"></a>

## __anon346af9ad0e02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4588 · function

```
__anon346af9ad0e02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236018)

<a id="sym-1236019"></a>

## __anon346af9ad0f02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4588 · function

```
__anon346af9ad0f02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236019)

<a id="sym-1236020"></a>

## __anon346af9ad1002

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4590 · function

```
__anon346af9ad1002(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236020)

<a id="sym-1236021"></a>

## __anon346af9ad1102

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4590 · function

```
__anon346af9ad1102(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236021)

<a id="sym-1236022"></a>

## __anon346af9ad1202

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4591 · function

```
__anon346af9ad1202(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236022)

<a id="sym-1236023"></a>

## __anon346af9ad1302

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4591 · function

```
__anon346af9ad1302(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236023)

<a id="sym-1236024"></a>

## __anon346af9ad1402

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4592 · function

```
__anon346af9ad1402(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236024)

<a id="sym-1236025"></a>

## __anon346af9ad1502

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4592 · function

```
__anon346af9ad1502(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236025)

<a id="sym-1236026"></a>

## __anon346af9ad1602

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4593 · function

```
__anon346af9ad1602(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236026)

<a id="sym-1236027"></a>

## __anon346af9ad1702

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4593 · function

```
__anon346af9ad1702(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236027)

<a id="sym-1236028"></a>

## __anon346af9ad1802

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4595 · function

```
__anon346af9ad1802(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236028)

<a id="sym-1236029"></a>

## __anon346af9ad1902

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4595 · function

```
__anon346af9ad1902(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236029)

<a id="sym-1236030"></a>

## __anon346af9ad1a02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4596 · function

```
__anon346af9ad1a02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236030)

<a id="sym-1236031"></a>

## __anon346af9ad1b02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4596 · function

```
__anon346af9ad1b02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236031)

<a id="sym-1236032"></a>

## __anon346af9ad1c02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4597 · function

```
__anon346af9ad1c02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236032)

<a id="sym-1236033"></a>

## __anon346af9ad1d02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4597 · function

```
__anon346af9ad1d02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236033)

<a id="sym-1236034"></a>

## __anon346af9ad1e02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4598 · function

```
__anon346af9ad1e02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236034)

<a id="sym-1236035"></a>

## __anon346af9ad1f02

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4598 · function

```
__anon346af9ad1f02(float Input)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1236035)

<a id="sym-1236036"></a>

## FInitVectorTestClass::InitVectorTest

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4838 · function

```
bool FInitVectorTestClass::InitVectorTest()
```

AST · строки 4838–4867

```
4839 Объявляет — auto TestInitFromCompactString = [this](const FString& InTestName, const FVector& InExpected) { FVector Actual(13.37f, 13.37f, 13.37f); const bool bIsInitialized = Actual.InitFromCompactString(InExpected.ToCompactString()); CHECK_MESSAGE(*(InTestName + " return value"), bIsInitialized); CHECK_MESSAGE(*InTestName, InExpected.Equals(Actual, UE_KINDA_SMALL_NUMBER)); // };
4848 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString Simple"), FVector(1.2f, 2.3f, 3.4f))
4849 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString Zero"), FVector(0, 0, 0))
4850 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString Int"), FVector(1, 2, 3))
4852 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString X == 0"), FVector(0, 2, 3))
4853 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString Y == 0"), FVector(1.3f, 0, 3.7f))
4854 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString Z == 0"), FVector(1.2f, 2.5f, 0))
4856 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString X < 0"), FVector(-433.2f, 6.5f, 0))
4857 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString Y < 0"), FVector(43.2f, -6.5f, 98))
4858 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString Z < 0"), FVector(33.8f, 0, -76))
4860 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString X == 0 && Y == 0"), FVector(0, 0, 32.8f))
4861 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString X == 0 && Z == 0"), FVector(0, 61.3f, 0))
4862 Вызывает TestInitFromCompactString(TEXT("InitFromCompactString Y == 0 && Z == 0"), FVector(65.3f, 0, 0))
4864 Вызывает CHECK_FALSE_MESSAGE(TEXT("InitFromCompactString BadString1"), FVector().InitFromCompactString(TEXT("W(0)")))
4865 Вызывает CHECK_FALSE_MESSAGE(TEXT("InitFromCompactString BadString2"), FVector().InitFromCompactString(TEXT("V(XYZ)")))
4866 Возвращает true
```

<a id="sym-1236037"></a>

## FInitVectorTestClass::InitVectorTest::__anon346af9ad2002

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4840 · function

```
FInitVectorTestClass::InitVectorTest::__anon346af9ad2002(const FString& InTestName, const FVector& InExpected)
```

Лямбда AST · строки 4840–4846

```
4839 Захват лямбды — [this]
4841 Объявляет — FVector Actual(13.37f, 13.37f, 13.37f);
4842 Объявляет — const bool bIsInitialized = Actual.InitFromCompactString(InExpected.ToCompactString());
4844 Вызывает CHECK_MESSAGE(*(InTestName + " return value"), bIsInitialized)
4845 Вызывает CHECK_MESSAGE(*InTestName, InExpected.Equals(Actual, UE_KINDA_SMALL_NUMBER))
```

<a id="sym-1236038"></a>

## InitVectorTest

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4873 · prototype

```
Instance. InitVectorTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236039"></a>

## FColorConversionTestClass::ColorConversionTest

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4895 · function

```
bool FColorConversionTestClass::ColorConversionTest()
```

AST · строки 4895–4988

```
4901 Цикл — for (int Index = 0; Index < 256; ++Index)
4905   Объявляет — FColor OriginalColor((uint8)Index, (uint8)(Index ^ 1), (uint8)(Index ^ 123), (uint8)Index);
4907   Объявляет — FLinearColor SRGBToLinear = FLinearColor::FromSRGBColor(OriginalColor);
4908   Объявляет — FColor SRGBConvertedBack = SRGBToLinear.ToFColorSRGB();
4909   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("sRGB to linear to sRGB round-trip: %d"), Index), OriginalColor == SRGBConvertedBack)
4911   Объявляет — FLinearColor UNORMToLinear = OriginalColor.ReinterpretAsLinear();
4912   Объявляет — FColor UNORMConvertedBack = UNORMToLinear.QuantizeRound();
4913   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("UNORM to linear to UNORM round-trip: %d"), Index), OriginalColor == UNORMConvertedBack)
4919 Объявляет — auto ReferenceSRGBToLinear = [](float InValue) -> float { if (InValue < 0.04045f) { return InValue / 12.92f; } else { return (float)FMath::Pow((InValue + 0.055) / 1.055, 2.4); // Compute in doubles } };
4931 Цикл — for (int Index = 0; Index < 255; ++Index)
4933   Объявляет — float BucketMidpoint = float(Index) + 0.5f;
4939   Объявляет — const float DistanceToMidpoint = 0.045f;
4941   Объявляет — float BelowBoundaryUNORM = (BucketMidpoint - DistanceToMidpoint) / 255.f;
4942   Объявляет — float BelowBoundarySRGB = ReferenceSRGBToLinear(BelowBoundaryUNORM);
4943   Объявляет — uint8 IndexU8 = (uint8)Index;
4944   Объявляет — FColor BelowExpected(IndexU8, IndexU8, IndexU8, IndexU8);
4945   Объявляет — FColor BelowConverted = FLinearColor(BelowBoundarySRGB, BelowBoundarySRGB, BelowBoundarySRGB, BelowBoundaryUNORM).ToFColorSRGB();
4946   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("sRGB Boundary below: %d"), Index), BelowConverted == BelowExpected)
4948   Объявляет — float AboveBoundaryUNORM = (BucketMidpoint + DistanceToMidpoint) / 255.f;
4949   Объявляет — float AboveBoundarySRGB = ReferenceSRGBToLinear(AboveBoundaryUNORM);
4950   Объявляет — uint8 IndexPlus1U8 = (uint8)(Index + 1);
4951   Объявляет — FColor AboveExpected(IndexPlus1U8, IndexPlus1U8, IndexPlus1U8, IndexPlus1U8);
4952   Объявляет — FColor AboveConverted = FLinearColor(AboveBoundarySRGB, AboveBoundarySRGB, AboveBoundarySRGB, AboveBoundaryUNORM).ToFColorSRGB();
4953   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("sRGB Boundary above: %d"), Index), AboveConverted == AboveExpected)
4959 Объявляет — const float NaN = FPlatformMath::AsFloat((uint32)0x7fc00000u);
4960 Объявляет — const float PosInf = FPlatformMath::AsFloat((uint32)0x7f800000u);
4961 Объявляет — const float PosSubnormal = FPlatformMath::AsFloat((uint32)0x20000u);
4962 Объявляет — const float MediumLarge = 10.f;
4963 Объявляет — const float VeryLarge = 1e+7f;
4965 Объявляет — auto TestExtremalValue = [this](const TCHAR* InTestName, const float InValue, uint8 InExpected) { FLinearColor LinColor(InValue, InValue, InValue, InValue); FColor ConvertedColor = LinColor.ToFColorSRGB(); FColor ExpectedColor(InExpected, InExpected, InExpected, InExpected); CHECK_MESSAGE(InTestName, ConvertedColor == ExpectedColor); };
4974 Если (GColorConversionsTestInfNaNs)
4976   Вызывает TestExtremalValue(TEXT("Extremal NaN"), NaN, 0)
4977   Вызывает TestExtremalValue(TEXT("Extremal -Inf"), -PosInf, 0)
4978   Вызывает TestExtremalValue(TEXT("Extremal +Inf"), PosInf, 255)
4981 Вызывает TestExtremalValue(TEXT("Extremal -MediumLarge"), -MediumLarge, 0)
4982 Вызывает TestExtremalValue(TEXT("Extremal 0"), 0.0f, 0)
4983 Вызывает TestExtremalValue(TEXT("Extremal +subnorm"), PosSubnormal, 0)
4984 Вызывает TestExtremalValue(TEXT("Extremal 1"), 1.0f, 255)
4985 Вызывает TestExtremalValue(TEXT("Extremal Mediumlarge"), MediumLarge, 255)
4986 Вызывает TestExtremalValue(TEXT("Extremal VeryLarge"), VeryLarge, 255)
4987 Возвращает true
```

<a id="sym-1236040"></a>

## FColorConversionTestClass::ColorConversionTest::__anon346af9ad2102

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4920 · function

```
float FColorConversionTestClass::ColorConversionTest::__anon346af9ad2102(float InValue)
```

Лямбда AST · строки 4920–4929

```
4919 Захват лямбды — []
4921 Если (InValue < 0.04045f)
4923   Возвращает InValue / 12.92f
4925 Иначе
4927   Возвращает (float)FMath::Pow((InValue + 0.055) / 1.055, 2.4)
```

<a id="sym-1236041"></a>

## FColorConversionTestClass::ColorConversionTest::__anon346af9ad2202

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4966 · function

```
FColorConversionTestClass::ColorConversionTest::__anon346af9ad2202(const TCHAR* InTestName, const float InValue, uint8 InExpected)
```

Лямбда AST · строки 4966–4972

```
4965 Захват лямбды — [this]
4967 Объявляет — FLinearColor LinColor(InValue, InValue, InValue, InValue);
4968 Объявляет — FColor ConvertedColor = LinColor.ToFColorSRGB();
4969 Объявляет — FColor ExpectedColor(InExpected, InExpected, InExpected, InExpected);
4971 Вызывает CHECK_MESSAGE(InTestName, ConvertedColor == ExpectedColor)
```

<a id="sym-1236042"></a>

## ColorConversionTest

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 4994 · prototype

```
Instance. ColorConversionTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236043"></a>

## UnrealMathTestInternal::stbir__linear_to_srgb_uchar_fast

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 5028 · function

```
uint8 UnrealMathTestInternal::stbir__linear_to_srgb_uchar_fast(float in)
```

AST · строки 5028–5053

```
5030 Объявляет — static const stbir__FP32 almostone = { 0x3f7fffff };
5031 Объявляет — static const stbir__FP32 minval = { (127 - 13) << 23 };
5032 Объявляет — uint32 tab, bias, scale, t;
5033 Объявляет — stbir__FP32 f;
5038 Если (!(in > minval.f))
5039   Записывает в in значение minval.f
5040 Если (in > almostone.f)
5041   Записывает в in значение almostone.f
5044 Записывает в f.f значение in
5046 Записывает в tab значение stb_fp32_to_srgb8_tab4[(f.u - minval.u) >> 20]
5047 Записывает в bias значение (tab >> 16) << 9
5048 Записывает в scale значение tab & 0xffff
5051 Записывает в t значение (f.u >> 12) & 0xff
5052 Возвращает (uint8)((bias + scale * t) >> 16)
```

<a id="sym-1236044"></a>

## __anon346af9ad2402

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 5087 · function

```
__anon346af9ad2402(int32 BucketIndex)
```

Лямбда AST · строки 5087–5158

```
5086 Захват лямбды — [BucketCount, ItemsInBucket, &Shared]
5088 Цикл — for (uint32 WithinBucketIndex = 0; WithinBucketIndex < ItemsInBucket; ++WithinBucketIndex)
5090   Объявляет — uint32 CurrentBits = BucketIndex * ItemsInBucket + WithinBucketIndex;
5093   Если (!GColorConversionsTestInfNaNs && (CurrentBits & 0x7f800000u) == 0x7f800000u)
5095     Переходит к следующей итерации — continue;
5102   Объявляет — float R = FPlatformMath::AsFloat(CurrentBits);
5103   Объявляет — float G = FPlatformMath::AsFloat(CurrentBits ^ 1234567u);
5104   Объявляет — float B = FPlatformMath::AsFloat(CurrentBits ^ 5490682u);
5105   Объявляет — FLinearColor LinearInput(R, G, B, R);
5106   Объявляет — FColor Converted = LinearInput.ToFColorSRGB();
5109   Объявляет — uint8 RgbResult[3];
5110   Цикл — for (int Channel = 0; Channel < 3; ++Channel)
5112     Объявляет — float Value = LinearInput.Component(Channel);
5113     Записывает в RgbResult[Channel] значение UnrealMathTestInternal::stbir__linear_to_srgb_uchar_fast(Value)
5117   Объявляет — float ClampedALo = (LinearInput.A > 0.0f) ? LinearInput.A : 0.0f;
5118   Объявляет — float ClampedA = (ClampedALo < 1.0f) ? ClampedALo : 1.0f;
5119   Объявляет — uint8 FinalA = (uint8)(ClampedA * 255.f + 0.5f);
5121   Объявляет — FColor Expected{ RgbResult[0], RgbResult[1], RgbResult[2], FinalA };
5124   Если (Converted != Expected)
5126     Объявляет — FScopeLock LockHolder(&Shared.Lock);
5129     Если (!Shared.Failed)
5131       Записывает в Shared.Failed значение true
5132       Записывает в Shared.FailedValue значение CurrentBits
5133       Записывает в Shared.FailedConverted значение Converted
5134       Записывает в Shared.FailedExpected значение Expected
5138     Выходит из ближайшего цикла или switch — break;
5143 Объявляет — bool Failed = false;
5144 Объявляет — int32 Completed = 0;
5148 Объявляет — FScopeLock LockHolder(&Shared.Lock);
5149 Записывает в Failed значение Shared.Failed
5150 Записывает в Completed значение ++Shared.CompletionCounter
5154 Если (Failed)
5155   Завершает вызов без значения
5157 Вызывает UE_LOGF(LogUnrealMathTest, Log, "Conversion heavy sRGB %d/%d buckets completed (%.2f%%)", Completed, BucketCount, double(Completed) * 100.0 / double(BucketCount))
```

<a id="sym-1236045"></a>

## REQUIRE

Source/Runtime/Core/Tests/Math/UnrealMathTest.cpp, строка 5164 · prototype

```
REQUIRE(false)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 92](symbols-1236.md#sym-1235428) · [строка 353](symbols-1237.md#sym-1236106) · [строка 47](symbols-1237.md#sym-1236319) · [строка 518](symbols-1237.md#sym-1236498)

<a id="sym-1236046"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 15 · prototype

```
STATIC_REQUIRE(std::is_constructible_v<FCompositeBuffer>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236047"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 16 · prototype

```
STATIC_REQUIRE(std::is_constructible_v<FCompositeBuffer,FSharedBuffer &&>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236048"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 17 · prototype

```
STATIC_REQUIRE(std::is_constructible_v<FCompositeBuffer,FCompositeBuffer &&>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236049"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 18 · prototype

```
STATIC_REQUIRE(std::is_constructible_v<FCompositeBuffer,TArray<FSharedBuffer> &&>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236050"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 19 · prototype

```
STATIC_REQUIRE(std::is_constructible_v<FCompositeBuffer,TArray<const FSharedBuffer> &&>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236051"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 20 · prototype

```
STATIC_REQUIRE(std::is_constructible_v<FCompositeBuffer,const FSharedBuffer &>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236052"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 21 · prototype

```
STATIC_REQUIRE(std::is_constructible_v<FCompositeBuffer,const FCompositeBuffer &>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236053"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 22 · prototype

```
STATIC_REQUIRE(std::is_constructible_v<FCompositeBuffer,const TArray<FSharedBuffer> &>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236054"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 23 · prototype

```
STATIC_REQUIRE(std::is_constructible_v<FCompositeBuffer,const TArray<const FSharedBuffer> &>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236055"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 24 · prototype

```
STATIC_REQUIRE(std::is_constructible_v<FCompositeBuffer,const FSharedBuffer &,const FCompositeBuffer &,const TArray<FSharedBuffer> &,const TArray<const FSharedBuffer> &>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236056"></a>

## CopyTo

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 46 · prototype

```
Buffer. CopyTo(CopyView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236057"></a>

## __anon12daa1380102

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 49 · function

```
__anon12daa1380102(FMemoryView)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — [&VisitCount]
49 Операция — ++VisitCount
```

<a id="sym-1236058"></a>

## Buffer

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 55 · prototype

```
FCompositeBuffer Buffer(FSharedBuffer (),FCompositeBuffer (),TArray<FSharedBuffer>{FSharedBuffer()})
```

Реализация для этой записи пока не установлена.

<a id="sym-1236059"></a>

## Buffer

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 64 · prototype

```
FCompositeBuffer Buffer(EmptyView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236060"></a>

## CopyTo

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 80 · prototype

```
Buffer. CopyTo(CopyView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236061"></a>

## __anon12daa1380202

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 83 · function

```
__anon12daa1380202(FMemoryView)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — [&VisitCount]
83 Операция — ++VisitCount
```

<a id="sym-1236062"></a>

## Buffer

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 92 · prototype

```
FCompositeBuffer Buffer(TArray<FSharedBuffer>{EmptyView1},FCompositeBuffer (EmptyView2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236063"></a>

## CopyTo

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 104 · prototype

```
Buffer. CopyTo(CopyView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236064"></a>

## __anon12daa1380302

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 107 · function

```
__anon12daa1380302(FMemoryView)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [&VisitCount]
107 Операция — ++VisitCount
```

<a id="sym-1236065"></a>

## Buffer

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 115 · prototype

```
FCompositeBuffer Buffer(FlatView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236066"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 136 · prototype

```
Buffer.CopyTo (,3) MakeMemoryView(CopyArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236067"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 137 · prototype

```
CHECK (.EqualBytes (MakeMemoryView (FlatArray)+3)) MakeMemoryView(CopyArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236068"></a>

## __anon12daa1380402

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 140 · function

```
__anon12daa1380402(FMemoryView)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [&VisitCount]
140 Операция — ++VisitCount
```

<a id="sym-1236069"></a>

## Buffer

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 149 · prototype

```
FCompositeBuffer Buffer(FlatView1,FlatView2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236070"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 176 · prototype

```
Buffer.CopyTo (,2) MakeMemoryView(CopyArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236071"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 177 · prototype

```
CHECK (.EqualBytes (MakeMemoryView (FlatArray).Mid (2,4))) MakeMemoryView(CopyArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236072"></a>

## __anon12daa1380502

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 180 · function

```
__anon12daa1380502(FMemoryView)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [&VisitCount]
180 Операция — ++VisitCount
```

<a id="sym-1236073"></a>

## __anon12daa1380602

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 184 · function

```
__anon12daa1380602(uint64 Offset, uint64 Size, FMemoryView ExpectedView, const FSharedBuffer& ExpectedViewOuter)
```

Лямбда AST · строки 184–198

```
183 Захват лямбды — [&Buffer]
185 Объявляет — uint32 VisitCount = 0;
186 Объявляет — FMemoryView ActualView;
187 Объявляет — FSharedBuffer ActualViewOuter;
188 Вызывает Buffer.IterateRange(Offset, Size, [&VisitCount, &ActualView, &ActualViewOuter](FMemoryView View, const FSharedBuffer& ViewOuter) { ++VisitCount; ActualView = View; ActualViewOuter = ViewOuter; })
194 Вызывает CAPTURE(Offset, Size)
195 Вызывает CHECK(VisitCount == 1)
196 Вызывает CHECK(ActualView == ExpectedView)
197 Вызывает CHECK(ActualViewOuter == ExpectedViewOuter)
```

<a id="sym-1236074"></a>

## __anon12daa1380602::__anon12daa1380702

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 189 · function

```
__anon12daa1380602::__anon12daa1380702(FMemoryView View, const FSharedBuffer& ViewOuter)
```

Лямбда AST · строки 189–193

```
188 Захват лямбды — [&VisitCount, &ActualView, &ActualViewOuter]
190 Операция — ++VisitCount
191 Записывает в ActualView значение View
192 Записывает в ActualViewOuter значение ViewOuter
```

<a id="sym-1236075"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 199 · prototype

```
TestIterateRange (0,4,.Mid (0,4),FlatView1) MakeMemoryView(FlatArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236076"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 200 · prototype

```
TestIterateRange (4,0,.Mid (4,0),FlatView1) MakeMemoryView(FlatArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236077"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 201 · prototype

```
TestIterateRange (4,4,.Mid (4,4),FlatView2) MakeMemoryView(FlatArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236078"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/CompositeBufferTest.cpp, строка 202 · prototype

```
TestIterateRange (8,0,.Mid (8,0),FlatView2) MakeMemoryView(FlatArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236079"></a>

## FInnerMallocForLinearAllocatorTest::Malloc

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 16 · function

```
void * FInnerMallocForLinearAllocatorTest::Malloc(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

AST · строки 16–21

```
18 Объявляет — void* Ptr = FMemory::Malloc(Count, Alignment);
19 Вызывает Ptrs.Add(Ptr)
20 Возвращает Ptr
```

<a id="sym-1236080"></a>

## FInnerMallocForLinearAllocatorTest::Realloc

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 23 · function

```
void * FInnerMallocForLinearAllocatorTest::Realloc(void * Original,SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

AST · строки 23–28

```
26 Вызывает check(false)
27 Возвращает nullptr
```

<a id="sym-1236081"></a>

## FInnerMallocForLinearAllocatorTest::Free

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 30 · function

```
void FInnerMallocForLinearAllocatorTest::Free(void * Original)
```

AST · строки 30–38

```
32 Если (Original)
34   Объявляет — int32 RemoveCount = Ptrs.Remove(Original);
35   Вызывает check(RemoveCount == 1)
37 Вызывает FMemory::Free(Original)
```

<a id="sym-1236082"></a>

## DoPointersOverlap

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 42 · function

```
bool DoPointersOverlap(void * A,SIZE_T ASize,void * B,SIZE_T BSize)
```

AST · строки 42–48

```
45 Объявляет — const UPTRINT PA = reinterpret_cast<UPTRINT>(A);
46 Объявляет — const UPTRINT PB = reinterpret_cast<UPTRINT>(B);
47 Возвращает (PB < PA + ASize) && (PA < PB + BSize)
```

<a id="sym-1236083"></a>

## DoPointersOverlap

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 68 · prototype

```
CHECK (!) DoPointersOverlap(A,AllocSize,B,AllocSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236084"></a>

## CHECK

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 91 · prototype

```
CHECK(bAllCorrect)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236085"></a>

## CHECK

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 101 · prototype

```
CHECK(IsAligned (Ptr,Alignment))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236086"></a>

## Reserve

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 120 · prototype

```
Ptrs. Reserve(Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236087"></a>

## Add

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 126 · prototype

```
Ptrs. Add(Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236088"></a>

## DoPointersOverlap

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 134 · prototype

```
CHECK (!) DoPointersOverlap(Ptrs[i],AllocSize,Ptrs[j],AllocSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236089"></a>

## SmallBlockAllocator

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 158 · prototype

```
UE::FLinearBlockAllocator SmallBlockAllocator(nullptr,SmallBlockSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236090"></a>

## Malloc

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 162 · prototype

```
SmallBlockAllocator. Malloc(SmallBlockSize)
```

Комментарий исходника

```
Allocate enough to force a second block.
```

<a id="sym-1236091"></a>

## Malloc

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 163 · prototype

```
SmallBlockAllocator. Malloc(SmallBlockSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236092"></a>

## Malloc

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 221 · prototype

```
Allocator. Malloc(AllocationSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236093"></a>

## Malloc

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 239 · prototype

```
Allocator. Malloc(AllocationSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236094"></a>

## Malloc

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 257 · prototype

```
Allocator. Malloc(SmallAllocationSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236095"></a>

## Malloc

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 258 · prototype

```
Allocator. Malloc(LargeAllocationSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236096"></a>

## Malloc

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 276 · prototype

```
Allocator. Malloc(LargeAllocationSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236097"></a>

## Malloc

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 277 · prototype

```
Allocator. Malloc(SmallAllocationSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236098"></a>

## Accessor

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 290 · prototype

```
UE::FLinearBlockAllocatorThreadAccessor Accessor(Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236099"></a>

## AccessorA

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 299 · prototype

```
UE::FLinearBlockAllocatorThreadAccessor AccessorA(Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236100"></a>

## AccessorB

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 300 · prototype

```
UE::FLinearBlockAllocatorThreadAccessor AccessorB(Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236101"></a>

## CHECK

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 317 · prototype

```
CHECK(bACorrect)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236102"></a>

## CHECK

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 318 · prototype

```
CHECK(bBCorrect)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236103"></a>

## Original

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 324 · prototype

```
UE::FLinearBlockAllocatorThreadAccessor Original(Allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236104"></a>

## Moved

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 329 · prototype

```
UE::FLinearBlockAllocatorThreadAccessor Moved(MoveTemp (Original))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236105"></a>

## SetNum

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 344 · prototype

```
AllPtrs. SetNum(NumThreads)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236106"></a>

## __anond59f72270102

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 347 · function

```
__anond59f72270102(int32 ThreadIdx)
```

Лямбда AST · строки 347–356

```
346 Захват лямбды — [&]
348 Объявляет — UE::FLinearBlockAllocatorThreadAccessor Accessor(Allocator);
349 Вызывает AllPtrs[ThreadIdx].Reserve(AllocsPerThread)
350 Цикл — for (int32 i = 0; i < AllocsPerThread; ++i)
352   Объявляет — void* Ptr = Accessor.Malloc(AllocSize);
353   Вызывает REQUIRE(Ptr != nullptr)
354   Вызывает AllPtrs[ThreadIdx].Add(Ptr)
```

<a id="sym-1236107"></a>

## CHECK_FALSE

Source/Runtime/Core/Tests/Memory/LinearAllocatorTest.cpp, строка 366 · prototype

```
CHECK_FALSE(bAlreadyInSet)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1236108"></a>

## __anon1c1c297f0102

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 18 · function

```
__anon1c1c297f0102(const FMemoryView& View, const void* Data, uint64 Size)
```

Лямбда AST · строки 18–23

```
17 Захват лямбды — []
19 Вызывает CHECK(View.GetData() == Data)
20 Вызывает CHECK(View.GetDataEnd() == static_cast<const uint8*>(Data) + Size)
21 Вызывает CHECK(View.GetSize() == Size)
22 Вызывает CHECK(View.IsEmpty() == (Size == 0))
```

<a id="sym-1236109"></a>

## __anon1c1c297f0202

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 26 · function

```
__anon1c1c297f0202(const FMutableMemoryView& View, void* Data, uint64 Size)
```

Лямбда AST · строки 26–31

```
25 Захват лямбды — []
27 Вызывает CHECK(View.GetData() == Data)
28 Вызывает CHECK(View.GetDataEnd() == static_cast<uint8*>(Data) + Size)
29 Вызывает CHECK(View.GetSize() == Size)
30 Вызывает CHECK(View.IsEmpty() == (Size == 0))
```

<a id="sym-1236110"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 45 · prototype

```
STATIC_CHECK(std::is_trivially_copyable<FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236111"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 46 · prototype

```
STATIC_CHECK(std::is_trivially_copy_constructible<FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236112"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 47 · prototype

```
STATIC_CHECK(std::is_trivially_move_constructible<FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236113"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 48 · prototype

```
STATIC_CHECK(std::is_trivially_copy_assignable<FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236114"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 49 · prototype

```
STATIC_CHECK(std::is_trivially_move_assignable<FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236115"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 50 · prototype

```
STATIC_CHECK(std::is_trivially_destructible<FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236116"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 52 · prototype

```
STATIC_CHECK(std::is_trivially_copyable<FMutableMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236117"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 53 · prototype

```
STATIC_CHECK(std::is_trivially_copy_constructible<FMutableMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236118"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 54 · prototype

```
STATIC_CHECK(std::is_trivially_move_constructible<FMutableMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236119"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 55 · prototype

```
STATIC_CHECK(std::is_trivially_copy_assignable<FMutableMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236120"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 56 · prototype

```
STATIC_CHECK(std::is_trivially_move_assignable<FMutableMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236121"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 57 · prototype

```
STATIC_CHECK(std::is_trivially_destructible<FMutableMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236122"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 59 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,const FMutableMemoryView &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236123"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 63 · prototype

```
STATIC_CHECK(std::is_assignable<FMemoryView,const FMutableMemoryView &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236124"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 67 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,TArray<uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
FMemoryView is constructible from TArray
```

<a id="sym-1236125"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 68 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,TArray<const uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236126"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 69 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,const TArray<uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236127"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 70 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,const TArray<const uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236128"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 77 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,TArrayView<uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
FMemoryView is constructible from TArrayView
```

<a id="sym-1236129"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 78 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,TArrayView<const uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236130"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 79 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,const TArrayView<uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236131"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 80 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,const TArrayView<const uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236132"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 87 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,uint8 (&)[256]>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
FMemoryView is constructible from a raw array
```

<a id="sym-1236133"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 88 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,const uint8 (&)[256]>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236134"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 94 · prototype

```
STATIC_CHECK(std::is_constructible<FMutableMemoryView,TArray<uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
FMutableMemoryView is constructible from TArray when appropriate. Respects constness.
```

<a id="sym-1236135"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 103 · prototype

```
STATIC_CHECK(std::is_constructible<FMutableMemoryView,TArrayView<uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
FMutableMemoryView is constructible from TArrayView when appropriate. Respects constness.
```

<a id="sym-1236136"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 105 · prototype

```
STATIC_CHECK(std::is_constructible<FMutableMemoryView,const TArrayView<uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236137"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 112 · prototype

```
STATIC_CHECK(std::is_constructible<FMutableMemoryView,uint8 (&)[256]>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
FMutableMemoryView is constructible from a raw array when appropriate. Respects constness.
```

<a id="sym-1236138"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 119 · prototype

```
STATIC_CHECK(std::is_convertible<TArray<uint8> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
Implicitly converts TArray to a memory view when appropriate. FMutableMemoryView respects constness.
```

<a id="sym-1236139"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 120 · prototype

```
STATIC_CHECK(std::is_convertible<TArray<uint8> &,FMutableMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236140"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 121 · prototype

```
STATIC_CHECK(std::is_convertible<TArray<const uint8> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236141"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 123 · prototype

```
STATIC_CHECK(std::is_convertible<const TArray<uint8> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236142"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 125 · prototype

```
STATIC_CHECK(std::is_convertible<const TArray<const uint8> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236143"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 134 · prototype

```
STATIC_CHECK(std::is_convertible<TStaticArray<uint8,32> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
Implicitly converts TStaticArray to a memory view when appropriate. FMutableMemoryView respects constness.
```

<a id="sym-1236144"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 135 · prototype

```
STATIC_CHECK(std::is_convertible<TStaticArray<uint8,32> &,FMutableMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236145"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 136 · prototype

```
STATIC_CHECK(std::is_convertible<TStaticArray<const uint8,32> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236146"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 138 · prototype

```
STATIC_CHECK(std::is_convertible<const TStaticArray<uint8,32> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236147"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 140 · prototype

```
STATIC_CHECK(std::is_convertible<const TStaticArray<const uint8,32> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236148"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 149 · prototype

```
STATIC_CHECK(std::is_convertible<TArrayView<uint8> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
Implicitly converts TArrayView to a memory view when appropriate. FMutableMemoryView respects constness.
```

<a id="sym-1236149"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 150 · prototype

```
STATIC_CHECK(std::is_convertible<TArrayView<uint8> &,FMutableMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236150"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 151 · prototype

```
STATIC_CHECK(std::is_convertible<TArrayView<const uint8> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236151"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 153 · prototype

```
STATIC_CHECK(std::is_convertible<const TArrayView<uint8> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236152"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 154 · prototype

```
STATIC_CHECK(std::is_convertible<const TArrayView<uint8> &,FMutableMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236153"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 155 · prototype

```
STATIC_CHECK(std::is_convertible<const TArrayView<const uint8> &,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236154"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 167 · prototype

```
STATIC_CHECK(std::is_convertible<uint8 (&)[256],FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
Implicitly converts raw arrays to a memory view when appropriate. FMutableMemoryView respects constness.
```

<a id="sym-1236155"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 168 · prototype

```
STATIC_CHECK(std::is_convertible<uint8 (&)[256],FMutableMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236156"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 169 · prototype

```
STATIC_CHECK(std::is_convertible<const uint8 (&)[256],FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236157"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 171 · prototype

```
STATIC_CHECK(std::is_convertible<const uint8 (&)[0],FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236158"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 179 · prototype

```
STATIC_CHECK(std::is_convertible<decltype(TEXT ("HELLO")) ,FMemoryView>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
Implicitly converts TEXT() when appropriate
```

<a id="sym-1236159"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 183 · prototype

```
STATIC_CHECK(std::is_assignable<FMemoryView,TArrayView<uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
Allows assignment of an ArrayView to a MemoryView when appropriate. FMutableMemoryView respects constness.
```

<a id="sym-1236160"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 184 · prototype

```
STATIC_CHECK(std::is_assignable<FMutableMemoryView,TArrayView<uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236161"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 185 · prototype

```
STATIC_CHECK(std::is_assignable<FMemoryView,TArrayView<const uint8> &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1236162"></a>

## STATIC_CHECK

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 228 · prototype

```
STATIC_CHECK(std::is_constructible<FMemoryView,FString &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

Комментарий исходника

```
Doesn't allows FMutableMemoryView construction from FString
```

<a id="sym-1236163"></a>

## FMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 243 · prototype

```
TestMemoryView (,nullptr,0) FMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236164"></a>

## FMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 244 · prototype

```
TestMemoryView (,nullptr,0) FMutableMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236165"></a>

## FMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 245 · prototype

```
TestMutableMemoryView (,nullptr,0) FMutableMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236166"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 250 · prototype

```
TestMemoryView(MakeMemoryView (AsConst (IntArray)),IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236167"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 251 · prototype

```
TestMemoryView(MakeMemoryView (MakeArrayView (AsConst (IntArray))),IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236168"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 252 · prototype

```
TestMemoryView(MakeMemoryView (AsConst (IntArray),sizeof (IntArray)),IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236169"></a>

## TestMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 254 · prototype

```
TestMutableMemoryView(MakeMemoryView (IntArray),IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236170"></a>

## TestMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 255 · prototype

```
TestMutableMemoryView(MakeMemoryView (MakeArrayView (IntArray)),IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236171"></a>

## TestMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 256 · prototype

```
TestMutableMemoryView(MakeMemoryView (IntArray,sizeof (IntArray)),IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236172"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 264 · prototype

```
TestMemoryView(MakeMemoryView (InitializerList),GetData (InitializerList),GetNum (InitializerList)* sizeof (uint8))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236173"></a>

## Array

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 269 · prototype

```
TArray64<uint32> Array(GetData (IntArray),GetNum (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236174"></a>

## ConstArray

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 270 · prototype

```
const TArray64<uint32> ConstArray(GetData (IntArray),GetNum (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236175"></a>

## MemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 272 · prototype

```
FMemoryView MemoryView(Array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236176"></a>

## FMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 273 · prototype

```
TestMemoryView (,Array.GetData (),Array.NumBytes ()) FMemoryView(MemoryView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236177"></a>

## MemoryViewOfConst

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 275 · prototype

```
FMemoryView MemoryViewOfConst(ConstArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236178"></a>

## FMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 276 · prototype

```
TestMemoryView (,ConstArray.GetData (),ConstArray.NumBytes ()) FMemoryView(MemoryViewOfConst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236179"></a>

## MutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 278 · prototype

```
FMutableMemoryView MutableMemoryView(Array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236180"></a>

## MemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 287 · prototype

```
FMemoryView MemoryView(ArrayView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236181"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 288 · prototype

```
TestMemoryView(FMemoryView (MemoryView),IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236182"></a>

## MemoryViewOfConst

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 290 · prototype

```
FMemoryView MemoryViewOfConst(ConstArrayView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236183"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 291 · prototype

```
TestMemoryView(FMemoryView (MemoryViewOfConst),GetData (IntArray),sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236184"></a>

## MutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 293 · prototype

```
FMutableMemoryView MutableMemoryView(ArrayView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236185"></a>

## TestMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 294 · prototype

```
TestMutableMemoryView(MutableMemoryView,GetData (IntArray),sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236186"></a>

## MemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 305 · prototype

```
FMemoryView MemoryView(StaticArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236187"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 306 · prototype

```
TestMemoryView(FMemoryView (MemoryView),GetData (StaticArray),StaticArrayBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236188"></a>

## MemoryViewOfConst

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 308 · prototype

```
FMemoryView MemoryViewOfConst(ConstStaticArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236189"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 309 · prototype

```
TestMemoryView(FMemoryView (MemoryViewOfConst),GetData (ConstStaticArray),ConstStaticArrayBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236190"></a>

## MutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 311 · prototype

```
FMutableMemoryView MutableMemoryView(StaticArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236191"></a>

## TestMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 312 · prototype

```
TestMutableMemoryView(MutableMemoryView,GetData (StaticArray),StaticArrayBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236192"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 317 · prototype

```
TestMemoryView(FMemoryView (IntArray),IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236193"></a>

## TestMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 318 · prototype

```
TestMutableMemoryView(FMutableMemoryView (IntArray),IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236194"></a>

## Reset

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 324 · prototype

```
View. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236195"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 330 · prototype

```
STATIC_CHECK (.Left (0).IsEmpty ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236196"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 331 · prototype

```
STATIC_CHECK (.Left (1)==MakeMemoryView (IntArray,1)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236197"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 332 · prototype

```
STATIC_CHECK (.Left (sizeof (IntArray))==MakeMemoryView (IntArray)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236198"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 333 · prototype

```
STATIC_CHECK (.Left (sizeof (IntArray)+1)==MakeMemoryView (IntArray)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236199"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 334 · prototype

```
STATIC_CHECK (.Left (MAX_uint64)==MakeMemoryView (IntArray)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236200"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 339 · prototype

```
STATIC_CHECK (.LeftChop (0)==MakeMemoryView (IntArray)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236201"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 340 · prototype

```
STATIC_CHECK (.LeftChop (1)==MakeMemoryView (IntArray,sizeof (IntArray)-1)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236202"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 341 · prototype

```
STATIC_CHECK (.LeftChop (sizeof (IntArray)).IsEmpty ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236203"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 342 · prototype

```
STATIC_CHECK (.LeftChop (sizeof (IntArray)+1).IsEmpty ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236204"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 343 · prototype

```
STATIC_CHECK (.LeftChop (MAX_uint64).IsEmpty ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236205"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 348 · prototype

```
CHECK (.Right (0)==FMutableMemoryView ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236206"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 349 · prototype

```
CHECK (.Right (1)==MakeMemoryView (reinterpret_cast<uint8 * > (IntArray)+sizeof (IntArray)-1,1)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236207"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 350 · prototype

```
CHECK (.Right (sizeof (IntArray))==MakeMemoryView (IntArray)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236208"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 351 · prototype

```
CHECK (.Right (sizeof (IntArray)+1)==MakeMemoryView (IntArray)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236209"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 352 · prototype

```
CHECK (.Right (MAX_uint64)==MakeMemoryView (IntArray)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236210"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 357 · prototype

```
CHECK (.RightChop (0)==MakeMemoryView (IntArray)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236211"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 358 · prototype

```
CHECK (.RightChop (1)==MakeMemoryView (reinterpret_cast<uint8 * > (IntArray)+1,sizeof (IntArray)-1)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236212"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 359 · prototype

```
CHECK (.RightChop (sizeof (IntArray))==FMutableMemoryView ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236213"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 360 · prototype

```
CHECK (.RightChop (sizeof (IntArray)+1)==FMutableMemoryView ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236214"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 361 · prototype

```
CHECK (.RightChop (MAX_uint64)==FMutableMemoryView ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236215"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 366 · prototype

```
CHECK (.Mid (0)==MakeMemoryView (IntArray)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236216"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 367 · prototype

```
CHECK (.Mid (1)==MakeMemoryView (reinterpret_cast<uint8 * > (IntArray)+1,sizeof (IntArray)-1)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236217"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 368 · prototype

```
CHECK (.Mid (sizeof (IntArray))==FMutableMemoryView ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236218"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 369 · prototype

```
CHECK (.Mid (sizeof (IntArray)+1)==FMutableMemoryView ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236219"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 370 · prototype

```
CHECK (.Mid (MAX_uint64)==FMutableMemoryView ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236220"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 371 · prototype

```
CHECK (.Mid (0,0)==FMutableMemoryView ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236221"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 372 · prototype

```
CHECK (.Mid (0,1)==MakeMemoryView (IntArray,1)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236222"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 373 · prototype

```
CHECK (.Mid (1,sizeof (IntArray)-2)==MakeMemoryView (reinterpret_cast<uint8 * > (IntArray)+1,sizeof (IntArray)-2)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236223"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 374 · prototype

```
CHECK (.Mid (1,sizeof (IntArray)-1)==MakeMemoryView (reinterpret_cast<uint8 * > (IntArray)+1,sizeof (IntArray)-1)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236224"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 375 · prototype

```
CHECK (.Mid (1,sizeof (IntArray))==MakeMemoryView (reinterpret_cast<uint8 * > (IntArray)+1,sizeof (IntArray)-1)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236225"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 376 · prototype

```
CHECK (.Mid (0,MAX_uint64)==MakeMemoryView (IntArray)) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236226"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 377 · prototype

```
CHECK (.Mid (MAX_uint64,MAX_uint64)==FMutableMemoryView ()) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236227"></a>

## FMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 382 · prototype

```
CHECK (.Contains (FMutableMemoryView ())) FMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236228"></a>

## FMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 383 · prototype

```
CHECK (.Contains (FMemoryView ())) FMutableMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236229"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 384 · prototype

```
CHECK (.Contains (MakeMemoryView (ByteArray))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236230"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 385 · prototype

```
CHECK (.Contains (MakeMemoryView (ByteArray+1,15))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236231"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 386 · prototype

```
CHECK (.Contains (MakeMemoryView (ByteArray,15))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236232"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 387 · prototype

```
CHECK (.Contains (MakeMemoryView (ByteArray+1,14))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236233"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 388 · prototype

```
CHECK (.Contains (MakeMemoryView (ByteArray,0))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236234"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 389 · prototype

```
CHECK (.Contains (MakeMemoryView (ByteArray+8,0))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236235"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 390 · prototype

```
CHECK (.Contains (MakeMemoryView (ByteArray+16,0))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236236"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 391 · prototype

```
CHECK (!.Contains (MakeMemoryView (ByteArrayContainer.BeforeByteArray+3,0))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236237"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 392 · prototype

```
CHECK (!.Contains (MakeMemoryView (ByteArrayContainer.AfterByteArray+1,0))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236238"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 393 · prototype

```
CHECK (!.Contains (MakeMemoryView (ByteArrayContainer.BeforeByteArray+3,1))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236239"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 394 · prototype

```
CHECK (!.Contains (MakeMemoryView (ByteArray+16,1))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236240"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 395 · prototype

```
CHECK (!.Contains (MakeMemoryView (ByteArrayContainer.BeforeByteArray+3,17))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236241"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 396 · prototype

```
CHECK (!.Contains (MakeMemoryView (ByteArray,17))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236242"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 397 · prototype

```
CHECK (!.Contains (MakeMemoryView (ByteArrayContainer.BeforeByteArray+3,18))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236243"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 398 · prototype

```
CHECK (!.Contains (MakeMemoryView (ByteArrayContainer.BeforeByteArray+3,8))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236244"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 399 · prototype

```
CHECK (!.Contains (MakeMemoryView (ByteArray+9,8))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236245"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 404 · prototype

```
CHECK (.Intersects (MakeMemoryView (ByteArray))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236246"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 405 · prototype

```
CHECK (.Intersects (MakeMemoryView (ByteArray+1,15))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236247"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 406 · prototype

```
CHECK (.Intersects (MakeMemoryView (ByteArray,15))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236248"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 407 · prototype

```
CHECK (.Intersects (MakeMemoryView (ByteArray+1,14))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236249"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 408 · prototype

```
CHECK (.Intersects (MakeMemoryView (ByteArrayContainer.BeforeByteArray+3,8))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236250"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 409 · prototype

```
CHECK (.Intersects (MakeMemoryView (ByteArray+9,8))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236251"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 410 · prototype

```
CHECK (.Intersects (MakeMemoryView (ByteArrayContainer.BeforeByteArray+3,17))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236252"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 411 · prototype

```
CHECK (.Intersects (MakeMemoryView (ByteArray,17))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236253"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 412 · prototype

```
CHECK (.Intersects (MakeMemoryView (ByteArrayContainer.BeforeByteArray+3,18))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236254"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 413 · prototype

```
CHECK (.Intersects (MakeMemoryView (ByteArray+8,0))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236255"></a>

## FMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 414 · prototype

```
CHECK (!.Intersects (FMutableMemoryView ())) FMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236256"></a>

## FMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 415 · prototype

```
CHECK (!.Intersects (FMemoryView ())) FMutableMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236257"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 416 · prototype

```
CHECK (!.Intersects (MakeMemoryView (ByteArray,0))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236258"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 417 · prototype

```
CHECK (!.Intersects (MakeMemoryView (ByteArray+16,0))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236259"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 418 · prototype

```
CHECK (!.Intersects (MakeMemoryView (ByteArrayContainer.BeforeByteArray+3,0))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236260"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 419 · prototype

```
CHECK (!.Intersects (MakeMemoryView (ByteArrayContainer.AfterByteArray+1,0))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236261"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 420 · prototype

```
CHECK (!.Intersects (MakeMemoryView (ByteArrayContainer.BeforeByteArray+3,1))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236262"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 421 · prototype

```
CHECK (!.Intersects (MakeMemoryView (ByteArray+16,1))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236263"></a>

## FMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 427 · prototype

```
CHECK (.CompareBytes (FMutableMemoryView ())==0) FMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236264"></a>

## FMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 428 · prototype

```
CHECK (.CompareBytes (FMemoryView ())==0) FMutableMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236265"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 429 · prototype

```
CHECK (.CompareBytes (MakeMemoryView (ByteArray))==0) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236266"></a>

## FMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 431 · prototype

```
CHECK (.CompareBytes (MakeMemoryView (ByteArray))<0) FMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236267"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 432 · prototype

```
CHECK (.CompareBytes (FMemoryView ())>0) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236268"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 434 · prototype

```
CHECK (.CompareBytes (MakeMemoryView (ByteArray,8))>0) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236269"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 436 · prototype

```
CHECK (.CompareBytes (MakeMemoryView (IntArray,8))>0) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236270"></a>

## FMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 446 · prototype

```
CHECK (.EqualBytes (FMutableMemoryView ())) FMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236271"></a>

## FMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 447 · prototype

```
CHECK (.EqualBytes (FMemoryView ())) FMutableMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236272"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 448 · prototype

```
CHECK (.EqualBytes (MakeMemoryView (ByteArray))) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236273"></a>

## FMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 457 · prototype

```
CHECK (.Equals (FMemoryView ())) FMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236274"></a>

## FMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 458 · prototype

```
CHECK (.Equals (FMutableMemoryView ())) FMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236275"></a>

## FMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 459 · prototype

```
CHECK (.Equals (FMemoryView ())) FMutableMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236276"></a>

## FMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 460 · prototype

```
CHECK (.Equals (FMutableMemoryView ())) FMutableMemoryView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236277"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 461 · prototype

```
CHECK (.Equals (MakeMemoryView (AsConst (IntArray)))) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236278"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 462 · prototype

```
CHECK (!.Equals (MakeMemoryView (IntArray+1,sizeof (IntArray)-sizeof (* IntArray)))) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236279"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 463 · prototype

```
CHECK (!.Equals (MakeMemoryView (IntArray,sizeof (* IntArray)))) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236280"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 464 · prototype

```
CHECK (!.Equals (FMutableMemoryView ())) MakeMemoryView(IntArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236281"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 485 · prototype

```
CHECK ((+=0)==MakeMemoryView (ByteArray)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236282"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 486 · prototype

```
CHECK ((+=8)==MakeMemoryView (ByteArray+8,8)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236283"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 487 · prototype

```
CHECK ((+=16)==MakeMemoryView (ByteArray+16,0)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236284"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 488 · prototype

```
CHECK ((+=32)==MakeMemoryView (ByteArray+16,0)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236285"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 493 · prototype

```
CHECK ((+0)==MakeMemoryView (ByteArray)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236286"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 494 · prototype

```
CHECK ((0+)==MakeMemoryView (ByteArray)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236287"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 495 · prototype

```
CHECK ((+8)==MakeMemoryView (ByteArray+8,8)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236288"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 496 · prototype

```
CHECK ((8+)==MakeMemoryView (ByteArray+8,8)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236289"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 497 · prototype

```
CHECK ((+16)==MakeMemoryView (ByteArray+16,0)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236290"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 498 · prototype

```
CHECK ((16+)==MakeMemoryView (ByteArray+16,0)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236291"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 499 · prototype

```
CHECK ((+32)==MakeMemoryView (ByteArray+16,0)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236292"></a>

## MakeMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 500 · prototype

```
CHECK ((32+)==MakeMemoryView (ByteArray+16,0)) MakeMemoryView(ByteArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1203.md#sym-1202658)

<a id="sym-1236293"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 509 · prototype

```
TestMemoryView(MemoryView,IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236294"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 512 · prototype

```
TestMemoryView(MemoryViewOfConst,IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236295"></a>

## TestMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 515 · prototype

```
TestMutableMemoryView(MutableMemoryView,IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236296"></a>

## Array

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 520 · prototype

```
TArray64<uint32> Array(GetData (IntArray),GetNum (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236297"></a>

## ConstArray

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 521 · prototype

```
const TArray64<uint32> ConstArray(GetData (IntArray),GetNum (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236298"></a>

## TestMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 551 · prototype

```
TestMemoryView(MemoryView,IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236299"></a>

## TestMutableMemoryView

Source/Runtime/Core/Tests/Memory/MemoryViewTest.cpp, строка 554 · prototype

```
TestMutableMemoryView(MutableMemoryView,IntArray,sizeof (IntArray))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236300"></a>

## __anon1add773c0102

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 173 · function

```
__anon1add773c0102(void*, uint64)
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [&bDeleted]
173 Записывает в bDeleted значение true
```

<a id="sym-1236301"></a>

## Reset

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 177 · prototype

```
Buffer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236302"></a>

## __anon1add773c0202

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 274 · function

```
__anon1add773c0202(void*, uint64)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [&bDeleted]
274 Записывает в bDeleted значение true
```

<a id="sym-1236303"></a>

## Reset

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 278 · prototype

```
Buffer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236304"></a>

## __anon1add773c0302

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 314 · function

```
__anon1add773c0302(void*)
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [&bDeleted]
314 Записывает в bDeleted значение true
```

<a id="sym-1236305"></a>

## Reset

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 320 · prototype

```
Buffer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236306"></a>

## __anon1add773c0402

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 326 · function

```
__anon1add773c0402(void*)
```

Лямбда AST · строки 326–326

```
326 Захват лямбды — []
326 Пустое тело функции.
```

<a id="sym-1236307"></a>

## __anon1add773c0502

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 356 · function

```
__anon1add773c0502(void*)
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — []
356 Пустое тело функции.
```

<a id="sym-1236308"></a>

## FTestBufferOwner::FTestBufferOwner

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 371 · function

```
FTestBufferOwner::FTestBufferOwner(bool & bInMaterializedRef,bool & bInFreedRef,bool & bInDeletedRef)
```

AST · строки 371–377

```
372 Инициализирует — : bMaterializedRef(bInMaterializedRef) , bFreedRef(bInFreedRef) , bDeletedRef(bInDeletedRef)
376 Вызывает SetIsOwned()
```

<a id="sym-1236309"></a>

## FTestBufferOwner::MaterializeBuffer

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 380 · function

```
void FTestBufferOwner::MaterializeBuffer()
```

AST · строки 380–384

```
382 Вызывает SetIsMaterialized()
383 Записывает в bMaterializedRef значение true
```

<a id="sym-1236310"></a>

## FTestBufferOwner::FreeBuffer

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 386 · function

```
void FTestBufferOwner::FreeBuffer()
```

Выполняет присваивание bFreedRef из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 386–389

```
388 Записывает в bFreedRef значение true
```

<a id="sym-1236311"></a>

## FTestBufferOwner::~FTestBufferOwner

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 391 · function

```
FTestBufferOwner::~FTestBufferOwner()
```

Выполняет присваивание bDeletedRef из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 391–394

```
393 Записывает в bDeletedRef значение true
```

<a id="sym-1236312"></a>

## Buffer

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 405 · prototype

```
FSharedBuffer Buffer(new FTestBufferOwner (bMaterialized,bFreed,bDeleted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236313"></a>

## Reset

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 432 · prototype

```
Buffer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236314"></a>

## Reset

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 435 · prototype

```
WeakBuffer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236315"></a>

## Materialize

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 444 · prototype

```
Buffer. Materialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236316"></a>

## Materialize

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 448 · prototype

```
Buffer. Materialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236317"></a>

## Reset

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 451 · prototype

```
Buffer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236318"></a>

## Reset

Source/Runtime/Core/Tests/Memory/SharedBufferTest.cpp, строка 456 · prototype

```
Buffer. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236319"></a>

## __anon5434eb570102

Source/Runtime/Core/Tests/Misc/AESTest.cpp, строка 19 · function

```
__anon5434eb570102(FAnsiStringView Key, FAnsiStringView PlainText, FAnsiStringView CipherText, int IterCount = 1)
```

Лямбда AST · строки 19–63

```
18 Захват лямбды — []
20 Вызывает checkf((Key.Len()/2) == FAES::FAESKey::KeySize, TEXT("key size must be 32 bytes = 256 bits"))
21 Вызывает checkf((PlainText.Len()/2) % FAES::AESBlockSize == 0, TEXT("plain-text must be multiple of block size"))
22 Вызывает checkf(CipherText.Len() == PlainText.Len(), TEXT("expected cipher-text should be same length as plain-text"))
24 Объявляет — TArray<uint8> KeyBytes;
25 Вызывает KeyBytes.AddUninitialized(FAES::FAESKey::KeySize)
26 Вызывает UE::String::HexToBytes(Key, KeyBytes.GetData())
28 Объявляет — TArray<uint8> PlainTextBytes;
29 Вызывает PlainTextBytes.AddUninitialized(PlainText.Len() / 2)
30 Вызывает UE::String::HexToBytes(PlainText, PlainTextBytes.GetData())
32 Объявляет — TArray<uint8> CipherTextBytes;
33 Вызывает CipherTextBytes.AddUninitialized(CipherText.Len() / 2)
34 Вызывает UE::String::HexToBytes(CipherText, CipherTextBytes.GetData())
38 Объявляет — TArray<uint8> Encrypted = PlainTextBytes;
39 Цикл — for (int Iter = 0; Iter < IterCount; Iter++)
41   Вызывает FAES::EncryptData(Encrypted.GetData(), Encrypted.Num(), KeyBytes.GetData(), KeyBytes.Num())
44 Объявляет — TAnsiStringBuilder<32> EncryptedHex;
45 Вызывает UE::String::BytesToHex(Encrypted, EncryptedHex)
47 Вызывает REQUIRE(EncryptedHex.ToView() == CipherText)
52 Объявляет — TArray<uint8> Decrypted = CipherTextBytes;
53 Цикл — for (int Iter = 0; Iter < IterCount; Iter++)
55   Вызывает FAES::DecryptData(Decrypted.GetData(), Decrypted.Num(), KeyBytes.GetData(), KeyBytes.Num())
58 Объявляет — TAnsiStringBuilder<32> DecryptedHex;
59 Вызывает UE::String::BytesToHex(Decrypted, DecryptedHex)
61 Вызывает REQUIRE(DecryptedHex.ToView() == PlainText)
```

<a id="sym-1236320"></a>

## __anon37e653130102

Source/Runtime/Core/Tests/Misc/AsciiSetTest.cpp, строка 64 · function

```
__anon37e653130102(auto MakeString)
```

Лямбда AST · строки 64–81

```
63 Захват лямбды — []
65 Объявляет — FAsciiSet XmlEscapeChars("&<>\"'");
66 Вызывает CHECK_MESSAGE(TEXT("None"), FAsciiSet::HasNone(MakeString("No escape chars"), XmlEscapeChars))
67 Вызывает CHECK_FALSE_MESSAGE(TEXT("Any"), FAsciiSet::HasAny(MakeString("No escape chars"), XmlEscapeChars))
68 Вызывает CHECK_FALSE_MESSAGE(TEXT("Only"), FAsciiSet::HasOnly(MakeString("No escape chars"), XmlEscapeChars))
70 Вызывает CHECK_MESSAGE(TEXT("None"), FAsciiSet::HasNone(MakeString(""), XmlEscapeChars))
71 Вызывает CHECK_FALSE_MESSAGE(TEXT("Any"), FAsciiSet::HasAny(MakeString(""), XmlEscapeChars))
72 Вызывает CHECK_MESSAGE(TEXT("Only"), FAsciiSet::HasOnly(MakeString(""), XmlEscapeChars))
74 Вызывает CHECK_FALSE_MESSAGE(TEXT("None"), FAsciiSet::HasNone(MakeString("&<>\"'"), XmlEscapeChars))
75 Вызывает CHECK_MESSAGE(TEXT("Any"), FAsciiSet::HasAny(MakeString("&<>\"'"), XmlEscapeChars))
76 Вызывает CHECK_MESSAGE(TEXT("Only"), FAsciiSet::HasOnly(MakeString("&<>\"'"), XmlEscapeChars))
78 Вызывает CHECK_FALSE_MESSAGE(TEXT("None"), FAsciiSet::HasNone(MakeString("&<>\"' and more"), XmlEscapeChars))
79 Вызывает CHECK_MESSAGE(TEXT("Any"), FAsciiSet::HasAny(MakeString("&<>\"' and more"), XmlEscapeChars))
80 Вызывает CHECK_FALSE_MESSAGE(TEXT("Only"), FAsciiSet::HasOnly(MakeString("&<>\"' and more"), XmlEscapeChars))
```

<a id="sym-1236321"></a>

## __anon37e653130202

Source/Runtime/Core/Tests/Misc/AsciiSetTest.cpp, строка 82 · function

```
__anon37e653130202(const char* Str)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — []
82 Возвращает Str
```

<a id="sym-1236322"></a>

## __anon37e653130302

Source/Runtime/Core/Tests/Misc/AsciiSetTest.cpp, строка 83 · function

```
__anon37e653130302(const char* Str)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает FAnsiStringView(Str)
```

<a id="sym-1236323"></a>

## __anon37e653130402

Source/Runtime/Core/Tests/Misc/AsciiSetTest.cpp, строка 84 · function

```
__anon37e653130402(const char* Str)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Возвращает FString(Str)
```

<a id="sym-1236324"></a>

## EnsureFailed

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 15 · function

```
void EnsureFailed()
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает ensure(false)
```

<a id="sym-1236325"></a>

## EnsureFailAlways

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 20 · function

```
void EnsureFailAlways()
```

Передаёт управление ensureAlways с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает ensureAlways(false)
```

<a id="sym-1236326"></a>

## EnsureContinues

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 25 · function

```
int EnsureContinues(int Value)
```

AST · строки 25–32

```
27 Если (ensure(Value == 1))
29   Возвращает Value + 1
31 Возвращает Value + 2
```

<a id="sym-1236327"></a>

## EnsureMultipleFailures

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 34 · function

```
int EnsureMultipleFailures(int Value)
```

AST · строки 34–40

```
36 Вызывает ensure(Value == 1)
37 Вызывает ensure(Value == 5)
38 Вызывает ensure(Value == 2)
39 Возвращает Value + 1
```

<a id="sym-1236328"></a>

## EnsureForCheck

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 42 · function

```
int EnsureForCheck(int Value)
```

AST · строки 42–49

```
44 Если (ensure(Value == 1))
46   Возвращает Value + 1
48 Возвращает Value + 2
```

<a id="sym-1236329"></a>

## EnsureAlwaysMsg

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 51 · function

```
int EnsureAlwaysMsg(int Value)
```

AST · строки 51–58

```
53 Если (ensureAlwaysMsgf(Value == 1, TEXT("expected value of 1")))
55   Возвращает Value + 1
57 Возвращает Value + 2
```

<a id="sym-1236330"></a>

## IgnoreDebugger

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 68 · prototype

```
TGuardValue<bool> IgnoreDebugger(GIgnoreDebugger,true)
```

Комментарий исходника

```
ignore the debugger as all the breaks make for annoying debugging experience
```

<a id="sym-1236331"></a>

## REQUIRE_ENSURE

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 71 · prototype

```
REQUIRE_ENSURE(EnsureFailed ())
```

[Одноимённые определения макроса](macros.md#macro-1731)

<a id="sym-1236332"></a>

## EnsureFailed

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 72 · prototype

```
EnsureFailed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236333"></a>

## REQUIRE_ENSURE

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 82 · prototype

```
REQUIRE_ENSURE(result=EnsureContinues (0))
```

[Одноимённые определения макроса](macros.md#macro-1731)

<a id="sym-1236334"></a>

## REQUIRE_ENSURE

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 92 · prototype

```
REQUIRE_ENSURE(EnsureFailAlways ())
```

[Одноимённые определения макроса](macros.md#macro-1731)

Комментарий исходника

```
validate that ensureAlways raises errors
```

<a id="sym-1236335"></a>

## REQUIRE_ENSURE

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 93 · prototype

```
REQUIRE_ENSURE(EnsureFailAlways ())
```

[Одноимённые определения макроса](macros.md#macro-1731)

<a id="sym-1236336"></a>

## CHECK_ENSURE

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 99 · prototype

```
CHECK_ENSURE(result=EnsureForCheck (0))
```

[Одноимённые определения макроса](macros.md#macro-175)

<a id="sym-1236337"></a>

## REQUIRE_ENSURE

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 106 · prototype

```
REQUIRE_ENSURE(result=EnsureMultipleFailures (7))
```

[Одноимённые определения макроса](macros.md#macro-1731)

<a id="sym-1236338"></a>

## __anon1a3494fb0102

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 121 · function

```
__anon1a3494fb0102
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — []
121 Вызывает check(1 == 2)
```

<a id="sym-1236339"></a>

## __anon1a3494fb0202

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 122 · function

```
__anon1a3494fb0202
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — []
122 Вызывает checkf(1 == 2, TEXT("Error Message"))
```

<a id="sym-1236340"></a>

## __anon1a3494fb0302

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 123 · function

```
__anon1a3494fb0302
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — []
123 Вызывает checkf(1 == 2, TEXT("Error Message"))
```

<a id="sym-1236341"></a>

## __anon1a3494fb0402

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 128 · function

```
__anon1a3494fb0402
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — []
128 Вызывает checkSlow(1 == 2)
```

<a id="sym-1236342"></a>

## __anon1a3494fb0502

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 129 · function

```
__anon1a3494fb0502
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — []
129 Вызывает checkfSlow(1 == 2, TEXT("Error Message"))
```

<a id="sym-1236343"></a>

## __anon1a3494fb0602

Source/Runtime/Core/Tests/Misc/AssertionMacrosTest.cpp, строка 130 · function

```
__anon1a3494fb0602
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — []
130 Вызывает checkfSlow(1 == 2, TEXT("Error Message"))
```

<a id="sym-1236344"></a>

## __anonbb437d7b0111::GetByteFilledElement

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 20 · function

```
TEnableIf<sizeof (ElementType)!=1,ElementType>::Type __anonbb437d7b0111::GetByteFilledElement(uint8 Byte)
```

AST · строки 20–31

```
22 Объявляет — TUnsignedIntType_T<sizeof(ElementType)> Result = 0;
24 Цикл — for (int32 i = 0; i != sizeof(ElementType); ++i)
26   Обновляет Result операцией <<= с 8
27   Обновляет Result операцией |= с (TUnsignedIntType_T<sizeof(ElementType)>)Byte
30 Возвращает (const ElementType&)Result
```

<a id="sym-1236345"></a>

## __anonbb437d7b0111::GetByteFilledElement

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 34 · function

```
TEnableIf<sizeof (ElementType)==1,ElementType>::Type __anonbb437d7b0111::GetByteFilledElement(uint8 Byte)
```

AST · строки 34–37

```
36 Возвращает (const ElementType&)Byte
```

<a id="sym-1236346"></a>

## __anonbb437d7b0111::GetRandomFilledElement

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 41 · function

```
TEnableIf<sizeof (ElementType)!=1,ElementType>::Type __anonbb437d7b0111::GetRandomFilledElement()
```

AST · строки 41–52

```
43 Объявляет — TUnsignedIntType_T<sizeof(ElementType)> Result = 0;
45 Цикл — for (int32 i = 0; i != sizeof(ElementType); ++i)
47   Обновляет Result операцией <<= с 8
48   Обновляет Result операцией |= с (TUnsignedIntType_T<sizeof(ElementType)>)(uint8)FMath::Rand()
51 Возвращает (const ElementType&)Result
```

<a id="sym-1236347"></a>

## __anonbb437d7b0111::GetRandomFilledElement

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 55 · function

```
TEnableIf<sizeof (ElementType)==1,ElementType>::Type __anonbb437d7b0111::GetRandomFilledElement()
```

AST · строки 55–58

```
57 Возвращает (const ElementType&)(uint8)FMath::Rand()
```

<a id="sym-1236348"></a>

## __anonbb437d7b0111::TAtomicTestWrapper::TAtomicTestWrapper

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 65 · function

```
__anonbb437d7b0111::TAtomicTestWrapper::TAtomicTestWrapper(ElementType Init)
```

AST · строки 65–76

```
67 Объявляет — ElementType DebugCode = GetByteFilledElement<ElementType>(0xCD);
69 Записывает в NativeArray[0] значение DebugCode
70 Записывает в NativeArray[1] значение Init
71 Записывает в NativeArray[2] значение DebugCode
73 Записывает в AtomicArray[0] значение DebugCode
74 Записывает в AtomicArray[1] значение Init
75 Записывает в AtomicArray[2] значение DebugCode
```

<a id="sym-1236349"></a>

## __anonbb437d7b0111::TAtomicTestWrapper::Check

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 78 · function

```
void __anonbb437d7b0111::TAtomicTestWrapper::Check() const
```

AST · строки 78–88

```
80 Объявляет — ElementType DebugCode = GetByteFilledElement<ElementType>(0xCD);
82 Вызывает check(NativeArray[0] == DebugCode)
83 Вызывает check(NativeArray[2] == DebugCode)
84 Вызывает check(AtomicArray[0].Load() == DebugCode)
85 Вызывает check(AtomicArray[2].Load() == DebugCode)
87 Вызывает check(NativeArray[1] == AtomicArray[1].Load())
```

<a id="sym-1236350"></a>

## __anonbb437d7b0111::TAtomicTestWrapper::GetNative

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 90 · function

```
ElementType & __anonbb437d7b0111::TAtomicTestWrapper::GetNative()
```

Возвращает результат индексирования NativeArray значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа NativeArray.

Границы Ctags · строки 90–93

```
92 Возвращает NativeArray[1]
```

<a id="sym-1236351"></a>

## __anonbb437d7b0111::TAtomicTestWrapper::GetAtomic

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 95 · function

```
TAtomic<ElementType> & __anonbb437d7b0111::TAtomicTestWrapper::GetAtomic()
```

Возвращает результат индексирования AtomicArray значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа AtomicArray.

Границы Ctags · строки 95–98

```
97 Возвращает AtomicArray[1]
```

<a id="sym-1236352"></a>

## __anonbb437d7b0111::RunBasicAtomicTests

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 108 · function

```
void __anonbb437d7b0111::RunBasicAtomicTests()
```

AST · строки 108–130

```
110 Объявляет — ElementType Val = GetRandomFilledElement<ElementType>();
112 Объявляет — TAtomicTestWrapper<ElementType> Data(Val);
113 Вызывает Data.Check()
115 Записывает в Val значение GetRandomFilledElement<ElementType>()
116 Записывает в Data.GetNative() значение Val
117 Вызывает Data.GetAtomic().Store(Val, EMemoryOrder::SequentiallyConsistent)
118 Вызывает Data.Check()
120 Записывает в Val значение GetRandomFilledElement<ElementType>()
121 Записывает в Data.GetNative() значение Val
122 Вызывает Data.GetAtomic().Store(Val, EMemoryOrder::Relaxed)
123 Вызывает Data.Check()
125 Записывает в Val значение GetRandomFilledElement<ElementType>()
126 Объявляет — ElementType Old = Data.GetAtomic().Exchange(Val);
127 Вызывает check(Data.GetNative() == Old)
128 Записывает в Data.GetNative() значение Val
129 Вызывает Data.Check()
```

<a id="sym-1236353"></a>

## __anonbb437d7b0111::RunArithmeticAtomicTests

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 133 · function

```
void __anonbb437d7b0111::RunArithmeticAtomicTests(ElementType Init)
```

AST · строки 133–232

```
135 Объявляет — typename TRemovePointer<ElementType>::Type Array[100] = {};
136 Объявляет — TAtomicTestWrapper<ElementType> Data(Init);
137 Вызывает Data.Check()
139 Объявляет — ElementType NativeVal = Data.GetNative() += 4;
140 Объявляет — ElementType AtomicVal = Data.GetAtomic() += 4;
141 Вызывает check(NativeVal == AtomicVal)
142 Вызывает Data.Check()
144 Записывает в NativeVal значение Data.GetNative() += -7
145 Записывает в AtomicVal значение Data.GetAtomic() += -7
146 Вызывает check(NativeVal == AtomicVal)
147 Вызывает Data.Check()
149 Записывает в NativeVal значение Data.GetNative() -= 3
150 Записывает в AtomicVal значение Data.GetAtomic() -= 3
151 Вызывает check(NativeVal == AtomicVal)
152 Вызывает Data.Check()
154 Записывает в NativeVal значение Data.GetNative() -= -8
155 Записывает в AtomicVal значение Data.GetAtomic() -= -8
156 Вызывает check(NativeVal == AtomicVal)
157 Вызывает Data.Check()
159 Записывает в NativeVal значение --Data.GetNative()
160 Записывает в AtomicVal значение --Data.GetAtomic()
161 Вызывает check(NativeVal == AtomicVal)
162 Вызывает Data.Check()
164 Записывает в NativeVal значение ++Data.GetNative()
165 Записывает в AtomicVal значение ++Data.GetAtomic()
166 Вызывает check(NativeVal == AtomicVal)
167 Вызывает Data.Check()
169 Записывает в NativeVal значение Data.GetNative()--
170 Записывает в AtomicVal значение Data.GetAtomic()--
171 Вызывает check(NativeVal == AtomicVal)
172 Записывает в NativeVal значение Data.GetNative()
173 Записывает в AtomicVal значение Data.GetAtomic()
174 Вызывает check(NativeVal == AtomicVal)
175 Вызывает Data.Check()
177 Записывает в NativeVal значение Data.GetNative()++
178 Записывает в AtomicVal значение Data.GetAtomic()++
179 Вызывает check(NativeVal == AtomicVal)
180 Записывает в NativeVal значение Data.GetNative()
181 Записывает в AtomicVal значение Data.GetAtomic()
182 Вызывает check(NativeVal == AtomicVal)
183 Вызывает Data.Check()
185 Записывает в NativeVal значение Data.GetNative()--
186 Записывает в AtomicVal значение Data.GetAtomic().DecrementExchange()
187 Вызывает check(NativeVal == AtomicVal)
188 Записывает в NativeVal значение Data.GetNative()
189 Записывает в AtomicVal значение Data.GetAtomic()
190 Вызывает check(NativeVal == AtomicVal)
191 Вызывает Data.Check()
193 Записывает в NativeVal значение Data.GetNative()++
194 Записывает в AtomicVal значение Data.GetAtomic().IncrementExchange()
195 Вызывает check(NativeVal == AtomicVal)
196 Записывает в NativeVal значение Data.GetNative()
197 Записывает в AtomicVal значение Data.GetAtomic()
198 Вызывает check(NativeVal == AtomicVal)
199 Вызывает Data.Check()
201 Записывает в NativeVal значение Data.GetNative()
202 Записывает в AtomicVal значение Data.GetAtomic().AddExchange(47)
203 Вызывает check(NativeVal == AtomicVal)
204 Записывает в NativeVal значение Data.GetNative() += 47
205 Записывает в AtomicVal значение Data.GetAtomic()
206 Вызывает check(NativeVal == AtomicVal)
207 Вызывает Data.Check()
209 Записывает в NativeVal значение Data.GetNative()
210 Записывает в AtomicVal значение Data.GetAtomic().AddExchange(-11)
211 Вызывает check(NativeVal == AtomicVal)
212 Записывает в NativeVal значение Data.GetNative() += -11
213 Записывает в AtomicVal значение Data.GetAtomic()
214 Вызывает check(NativeVal == AtomicVal)
215 Вызывает Data.Check()
217 Записывает в NativeVal значение Data.GetNative()
218 Записывает в AtomicVal значение Data.GetAtomic().SubExchange(2)
219 Вызывает check(NativeVal == AtomicVal)
220 Записывает в NativeVal значение Data.GetNative() -= 2
221 Записывает в AtomicVal значение Data.GetAtomic()
222 Вызывает check(NativeVal == AtomicVal)
223 Вызывает Data.Check()
225 Записывает в NativeVal значение Data.GetNative()
226 Записывает в AtomicVal значение Data.GetAtomic().SubExchange(-9)
227 Вызывает check(NativeVal == AtomicVal)
228 Записывает в NativeVal значение Data.GetNative() -= -9
229 Записывает в AtomicVal значение Data.GetAtomic()
230 Вызывает check(NativeVal == AtomicVal)
231 Вызывает Data.Check()
```

<a id="sym-1236354"></a>

## __anonbb437d7b0111::RunBitwiseOperationsAtomicTests

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 235 · function

```
void __anonbb437d7b0111::RunBitwiseOperationsAtomicTests()
```

AST · строки 235–347

```
237 Объявляет — ElementType NativeVal;
238 Объявляет — ElementType AtomicVal;
242 Объявляет — constexpr ElementType Init = GetByteFilledElement<ElementType>(0x30);
243 Объявляет — constexpr ElementType AndValues[] = {GetByteFilledElement<ElementType>(0x66), GetByteFilledElement<ElementType>(0xFF), ElementType(0), };
244 Объявляет — constexpr ElementType ExpectedValues[] = {GetByteFilledElement<ElementType>(0x20), Init, ElementType(0), };
247 Цикл — for (SIZE_T TestIt = 0; TestIt < UE_ARRAY_COUNT(AndValues); ++TestIt)
249   Объявляет — TAtomicTestWrapper<ElementType> Data(Init);
251   Записывает в AtomicVal значение Data.GetAtomic() &= AndValues[TestIt]
252   Записывает в NativeVal значение Data.GetNative() &= AndValues[TestIt]
253   Вызывает check(NativeVal == AtomicVal)
255   Вызывает check(AtomicVal == ExpectedValues[TestIt])
256   Вызывает Data.Check()
260 Цикл — for (SIZE_T TestIt = 0; TestIt < UE_ARRAY_COUNT(AndValues); ++TestIt)
262   Объявляет — TAtomicTestWrapper<ElementType> Data(Init);
264   Записывает в AtomicVal значение Data.GetAtomic().AndExchange(AndValues[TestIt])
265   Записывает в NativeVal значение Data.GetNative()
266   Вызывает check(NativeVal == AtomicVal)
267   Записывает в NativeVal значение Data.GetNative() &= AndValues[TestIt]
268   Записывает в AtomicVal значение Data.GetAtomic().Load()
269   Вызывает check(NativeVal == AtomicVal)
271   Вызывает check(AtomicVal == ExpectedValues[TestIt])
272   Вызывает Data.Check()
278 Объявляет — constexpr ElementType Init = GetByteFilledElement<ElementType>(0x30);
279 Объявляет — constexpr ElementType OrValues[] = {GetByteFilledElement<ElementType>(0x66), GetByteFilledElement<ElementType>(0xFF), ElementType(0), };
280 Объявляет — constexpr ElementType ExpectedValues[] = {GetByteFilledElement<ElementType>(0x76), GetByteFilledElement<ElementType>(0xFF), Init, };
283 Цикл — for (SIZE_T TestIt = 0; TestIt < UE_ARRAY_COUNT(OrValues); ++TestIt)
285   Объявляет — TAtomicTestWrapper<ElementType> Data(Init);
287   Записывает в AtomicVal значение Data.GetAtomic() |= OrValues[TestIt]
288   Записывает в NativeVal значение Data.GetNative() |= OrValues[TestIt]
289   Вызывает check(NativeVal == AtomicVal)
291   Вызывает check(AtomicVal == ExpectedValues[TestIt])
292   Вызывает Data.Check()
296 Цикл — for (SIZE_T TestIt = 0; TestIt < UE_ARRAY_COUNT(OrValues); ++TestIt)
298   Объявляет — TAtomicTestWrapper<ElementType> Data(Init);
300   Записывает в AtomicVal значение Data.GetAtomic().OrExchange(OrValues[TestIt])
301   Записывает в NativeVal значение Data.GetNative()
302   Вызывает check(NativeVal == AtomicVal)
303   Записывает в NativeVal значение Data.GetNative() |= OrValues[TestIt]
304   Записывает в AtomicVal значение Data.GetAtomic().Load()
305   Вызывает check(NativeVal == AtomicVal)
307   Вызывает check(AtomicVal == ExpectedValues[TestIt])
308   Вызывает Data.Check()
314 Объявляет — constexpr ElementType Init = GetByteFilledElement<ElementType>(0x30);
315 Объявляет — constexpr ElementType XorValues[] = {GetByteFilledElement<ElementType>(0x66), GetByteFilledElement<ElementType>(0xFF), ElementType(0), };
316 Объявляет — constexpr ElementType ExpectedValues[] = {GetByteFilledElement<ElementType>(0x56), GetByteFilledElement<ElementType>(~0x30), Init, };
319 Цикл — for (SIZE_T TestIt = 0; TestIt < UE_ARRAY_COUNT(XorValues); ++TestIt)
321   Объявляет — TAtomicTestWrapper<ElementType> Data(Init);
323   Записывает в AtomicVal значение Data.GetAtomic() ^= XorValues[TestIt]
324   Записывает в NativeVal значение Data.GetNative() ^= XorValues[TestIt]
325   Вызывает check(NativeVal == AtomicVal)
327   Вызывает check(AtomicVal == ExpectedValues[TestIt])
328   Вызывает Data.Check()
332 Цикл — for (SIZE_T TestIt = 0; TestIt < UE_ARRAY_COUNT(XorValues); ++TestIt)
334   Объявляет — TAtomicTestWrapper<ElementType> Data(Init);
336   Записывает в AtomicVal значение Data.GetAtomic().XorExchange(XorValues[TestIt])
337   Записывает в NativeVal значение Data.GetNative()
338   Вызывает check(NativeVal == AtomicVal)
339   Записывает в NativeVal значение Data.GetNative() ^= XorValues[TestIt]
340   Записывает в AtomicVal значение Data.GetAtomic().Load()
341   Вызывает check(NativeVal == AtomicVal)
343   Вызывает check(AtomicVal == ExpectedValues[TestIt])
344   Вызывает Data.Check()
```

<a id="sym-1236355"></a>

## __anonbb437d7b0111::RunNumericAtomicTests

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 350 · function

```
void __anonbb437d7b0111::RunNumericAtomicTests()
```

AST · строки 350–357

```
352 Вызывает RunBasicAtomicTests<ElementType>()
354 Вызывает RunArithmeticAtomicTests<ElementType>(50)
356 Вызывает RunBitwiseOperationsAtomicTests<ElementType>()
```

<a id="sym-1236356"></a>

## __anonbb437d7b0111::RunPointerAtomicTests

Source/Runtime/Core/Tests/Misc/AtomicTest.cpp, строка 360 · function

```
void __anonbb437d7b0111::RunPointerAtomicTests()
```

AST · строки 360–366

```
362 Вызывает RunBasicAtomicTests<ElementType>()
364 Объявляет — typename TRemovePointer<ElementType>::Type Array[100] = {};
365 Вызывает RunArithmeticAtomicTests<ElementType>(&Array[50])
```

<a id="sym-1236357"></a>

## ByteSwap

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 27 · prototype

```
CHECK_MESSAGE ("Swapping singned int16 value",==0x2211) ByteSwap(ValS16)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1237.md#sym-1236367) · [строка 83](symbols-1237.md#sym-1236369) · [строка 94](symbols-1237.md#sym-1236371)

<a id="sym-1236358"></a>

## ByteSwap

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 28 · prototype

```
CHECK_MESSAGE ("Swapping unsigned int16 value",==0x2211) ByteSwap(ValU16)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1237.md#sym-1236367) · [строка 83](symbols-1237.md#sym-1236369) · [строка 94](symbols-1237.md#sym-1236371)

<a id="sym-1236359"></a>

## ByteSwap

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 29 · prototype

```
CHECK_MESSAGE ("Swapping singned int32 value",==0x2211EEFF) ByteSwap(ValS32)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1237.md#sym-1236367) · [строка 83](symbols-1237.md#sym-1236369) · [строка 94](symbols-1237.md#sym-1236371)

<a id="sym-1236360"></a>

## ByteSwap

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 30 · prototype

```
CHECK_MESSAGE ("Swapping unsigned int32 value",==0x2211EEFF) ByteSwap(ValU32)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1237.md#sym-1236367) · [строка 83](symbols-1237.md#sym-1236369) · [строка 94](symbols-1237.md#sym-1236371)

<a id="sym-1236361"></a>

## ByteSwap

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 31 · prototype

```
CHECK_MESSAGE ("Swapping singned int64 value",==0x44332211CCDDEEFFll) ByteSwap(ValS64)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1237.md#sym-1236367) · [строка 83](symbols-1237.md#sym-1236369) · [строка 94](symbols-1237.md#sym-1236371)

<a id="sym-1236362"></a>

## ByteSwap

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 32 · prototype

```
CHECK_MESSAGE ("Swapping unsigned int64 value",==0x44332211CCDDEEFFull) ByteSwap(ValU64)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1237.md#sym-1236367) · [строка 83](symbols-1237.md#sym-1236369) · [строка 94](symbols-1237.md#sym-1236371)

<a id="sym-1236363"></a>

## ByteSwap

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 33 · prototype

```
CHECK_MESSAGE ("Swapping float value",==* reinterpret_cast<const float * > (& ExpectedF)) ByteSwap(ValF)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1237.md#sym-1236367) · [строка 83](symbols-1237.md#sym-1236369) · [строка 94](symbols-1237.md#sym-1236371)

<a id="sym-1236364"></a>

## ByteSwap

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 34 · prototype

```
CHECK_MESSAGE ("Swapping double value",==* reinterpret_cast<const double * > (& ExpectedD)) ByteSwap(ValD)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1237.md#sym-1236367) · [строка 83](symbols-1237.md#sym-1236369) · [строка 94](symbols-1237.md#sym-1236371)

<a id="sym-1236365"></a>

## ByteSwap

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 35 · prototype

```
CHECK_MESSAGE ("Swapping char16_t value",==0x3322) ByteSwap(ValCh16)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-1237.md#sym-1236367) · [строка 83](symbols-1237.md#sym-1236369) · [строка 94](symbols-1237.md#sym-1236371)

<a id="sym-1236366"></a>

## BenchmarkByteswapping

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 52 · function

```
TPair<FTimespan,T> BenchmarkByteswapping(T InitialValue,uint64 LoopCount,ByteSwapFn InByteSwapFn)
```

AST · строки 52–65

```
54 Операция — static_assert(TIsIntegral<T>::Value, "The test only works with integers");
55 Операция — static_assert(!TIsSigned<T>::Value, "The test must support overflowing T when making the sum, value cannot be signed.");
57 Объявляет — T Sum = 0;
58 Объявляет — FDateTime StartTime = FDateTime::UtcNow();
59 Цикл — for (uint64 I = 0; I < LoopCount; ++I)
61   Обновляет Sum операцией += с InByteSwapFn(InitialValue + static_cast<T>(I))
63 Объявляет — FTimespan Duration = FDateTime::UtcNow() - StartTime;
64 Возвращает MakeTuple(Duration, Sum)
```

<a id="sym-1236367"></a>

## __anon7393276d0102

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 72 · function

```
__anon7393276d0102(uint16 Val)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — []
72 Возвращает ByteSwap(Val)
```

<a id="sym-1236368"></a>

## __anon7393276d0202

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 73 · function

```
__anon7393276d0202(uint16 Val)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — []
73 Возвращает Internal::ByteSwapGeneric16(Val)
```

<a id="sym-1236369"></a>

## __anon7393276d0302

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 83 · function

```
__anon7393276d0302(uint32 Val)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает ByteSwap(Val)
```

<a id="sym-1236370"></a>

## __anon7393276d0402

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 84 · function

```
__anon7393276d0402(uint32 Val)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — []
84 Возвращает Internal::ByteSwapGeneric32(Val)
```

<a id="sym-1236371"></a>

## __anon7393276d0502

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 94 · function

```
__anon7393276d0502(uint64 Val)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает ByteSwap(Val)
```

<a id="sym-1236372"></a>

## __anon7393276d0602

Source/Runtime/Core/Tests/Misc/ByteSwapTest.cpp, строка 95 · function

```
__anon7393276d0602(uint64 Val)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — []
95 Возвращает Internal::ByteSwapGeneric64(Val)
```

<a id="sym-1236373"></a>

## crt::tolower

Source/Runtime/Core/Tests/Misc/CharTest.cpp, строка 16 · function

```
int crt::tolower(ANSICHAR c)
```

AST · строки 16–16

```
16 Возвращает ::tolower(c)
```

<a id="sym-1236374"></a>

## crt::toupper

Source/Runtime/Core/Tests/Misc/CharTest.cpp, строка 17 · function

```
int crt::toupper(ANSICHAR c)
```

AST · строки 17–17

```
17 Возвращает ::toupper(c)
```

<a id="sym-1236375"></a>

## crt::tolower

Source/Runtime/Core/Tests/Misc/CharTest.cpp, строка 19 · function

```
int crt::tolower(WIDECHAR c)
```

AST · строки 19–19

```
19 Возвращает ::towlower(c)
```

<a id="sym-1236376"></a>

## crt::toupper

Source/Runtime/Core/Tests/Misc/CharTest.cpp, строка 20 · function

```
int crt::toupper(WIDECHAR c)
```

AST · строки 20–20

```
20 Возвращает ::towupper(c)
```

<a id="sym-1236377"></a>

## RunCharTests

Source/Runtime/Core/Tests/Misc/CharTest.cpp, строка 24 · function

```
void RunCharTests(uint32 MaxChar)
```

AST · строки 24–32

```
26 Цикл — for (uint32 I = 0; I < MaxChar; ++I)
28   Объявляет — CharType C = (CharType)I;
29   Вызывает CHECK_EQUALS(TEXT("TChar::ToLower()"), TChar<CharType>::ToLower(C), crt::tolower(C))
30   Вызывает CHECK_EQUALS(TEXT("TChar::ToUpper()"), TChar<CharType>::ToUpper(C), crt::toupper(C))
```

<a id="sym-1236378"></a>

## Queue

Source/Runtime/Core/Tests/Misc/CircularQueueTest.cpp, строка 20 · prototype

```
TCircularQueue<int32> Queue(QueueSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236379"></a>

## Queue

Source/Runtime/Core/Tests/Misc/CircularQueueTest.cpp, строка 33 · prototype

```
TCircularQueue<int32> Queue(QueueSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236380"></a>

## Queue

Source/Runtime/Core/Tests/Misc/CircularQueueTest.cpp, строка 51 · prototype

```
TCircularQueue<int32> Queue(QueueSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236381"></a>

## Queue

Source/Runtime/Core/Tests/Misc/CircularQueueTest.cpp, строка 90 · prototype

```
TCircularQueue<int32> Queue(QueueSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236382"></a>

## FNonPOD::FNonPOD

Source/Runtime/Core/Tests/Misc/CircularQueueTest.cpp, строка 115 · function

```
FNonPOD::FNonPOD()
```

AST · строки 115–115

```
115 Операция — Const++
```

<a id="sym-1236383"></a>

## FNonPOD::~FNonPOD

Source/Runtime/Core/Tests/Misc/CircularQueueTest.cpp, строка 116 · function

```
FNonPOD::~FNonPOD()
```

AST · строки 116–116

```
116 Операция — Dest++
```

<a id="sym-1236384"></a>

## FNonPOD::FNonPOD

Source/Runtime/Core/Tests/Misc/CircularQueueTest.cpp, строка 117 · function

```
FNonPOD::FNonPOD(const FNonPOD &)
```

AST · строки 117–117

```
117 Операция — CopyConst++
```

<a id="sym-1236385"></a>

## Queue

Source/Runtime/Core/Tests/Misc/CircularQueueTest.cpp, строка 126 · prototype

```
TCircularQueue<FNonPOD> Queue(QueueSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236386"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 34 · prototype

```
CHECK(FCommandLine::FilterCLIUsingGrammarBasedParser (Result,UE_ARRAY_COUNT (Result),Input,AllowedList))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236387"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 48 · prototype

```
CHECK(FCommandLine::FilterCLIUsingGrammarBasedParser (Result,UE_ARRAY_COUNT (Result),Input,AllowedList))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236388"></a>

## FCString::Strcpy

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 73 · prototype

```
FCString::Strcpy(SourceAndResult,Input)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 319](symbols-1189.md#sym-1188264) · [строка 1790](symbols-1192.md#sym-1191300) · [строка 1816](symbols-1192.md#sym-1191302) · [строка 38](symbols-1195.md#sym-1194657)

<a id="sym-1236389"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 74 · prototype

```
CHECK(FCommandLine::FilterCLIUsingGrammarBasedParser (SourceAndResult,UE_ARRAY_COUNT (SourceAndResult),SourceAndResult,AllowedList))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236390"></a>

## FCommandLine::FilterCLIUsingGrammarBasedParser

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 92 · prototype

```
CHECK (false==) FCommandLine::FilterCLIUsingGrammarBasedParser(Result,UE_ARRAY_COUNT (Result),Input,AllowedList)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 272](symbols-1199.md#sym-1198603)

<a id="sym-1236391"></a>

## FCString::Strcpy

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 128 · prototype

```
FCString::Strcpy(SourceAndResult,Input)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 319](symbols-1189.md#sym-1188264) · [строка 1790](symbols-1192.md#sym-1191300) · [строка 1816](symbols-1192.md#sym-1191302) · [строка 38](symbols-1195.md#sym-1194657)

<a id="sym-1236392"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 129 · prototype

```
CHECK(FCommandLine::FilterCLIUsingGrammarBasedParser (SourceAndResult,UE_ARRAY_COUNT (SourceAndResult),SourceAndResult,ApprovedArgs))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236393"></a>

## OldFilterMethod::FilterCommandLine

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 142 · function

```
TArray<FString> OldFilterMethod::FilterCommandLine(const TCHAR * CommandLine)
```

AST · строки 142–167

```
144 Объявляет — TArray<FString> Ignored;
145 Объявляет — TArray<FString> ParsedList;
147 Вызывает FCommandLine::Parse(CommandLine, ParsedList, Ignored)
149 Цикл — for (int32 Index = 0; Index < ParsedList.Num(); Index++)
151   Объявляет — bool bFound = false;
152   Перебор — for (auto ApprovedArg : ApprovedArgs)
154     Если (ParsedList[Index].StartsWith(ApprovedArg))
156       Записывает в bFound значение true
157       Выходит из ближайшего цикла или switch — break;
160   Если (!bFound)
162     Вызывает ParsedList.RemoveAt(Index)
163     Операция — Index--
166 Возвращает ParsedList
```

<a id="sym-1236394"></a>

## OldFilterMethod::BuildCommandLineAllowList

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 169 · function

```
void OldFilterMethod::BuildCommandLineAllowList(TCHAR * CommandLine,uint32 ArrayCount,const TArray<FString> & FilteredArgs)
```

AST · строки 169–189

```
171 Вызывает check(ArrayCount > 0)
173 Вызывает FMemory::Memzero(CommandLine, sizeof(TCHAR) * ArrayCount)
175 Объявляет — uint32 StartIndex = 0;
176 Перебор — for (auto Arg : FilteredArgs)
178   Если ((StartIndex + Arg.Len() + 2) < ArrayCount)
180     Если (StartIndex != 0)
182       Записывает в CommandLine[StartIndex++] значение TEXT(' ')
184     Записывает в CommandLine[StartIndex++] значение TEXT('-')
185     Вызывает FCString::Strncpy(&CommandLine[StartIndex], *Arg, ArrayCount - StartIndex)
186     Обновляет StartIndex операцией += с Arg.Len()
```

<a id="sym-1236395"></a>

## OldFilterMethod::FilterCLI

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 191 · function

```
void OldFilterMethod::FilterCLI(TCHAR * OutLine,int32 MaxLen,const TCHAR * InLine,const TArrayView<FString> & AllowedList)
```

AST · строки 191–196

```
193 Записывает в ApprovedArgs значение AllowedList
194 Объявляет — TArray<FString> OriginalList = FilterCommandLine(InLine);
195 Вызывает BuildCommandLineAllowList(OutLine, MaxLen, OriginalList)
```

<a id="sym-1236396"></a>

## FCommandLine::Parse

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 210 · prototype

```
FCommandLine::Parse(OverrideList,ApprovedArgs,Ignored)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 264](symbols-1199.md#sym-1198603) · [строка 286](symbols-1199.md#sym-1198604) · [строка 313](symbols-1199.md#sym-1198605) · [строка 260](symbols-1200.md#sym-1199273)

<a id="sym-1236397"></a>

## FCString::Strncpy

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 218 · prototype

```
FCString::Strncpy(NewMethod,Original,UE_ARRAY_COUNT (NewMethod))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 27](symbols-1188.md#sym-1187345) · [строка 706](symbols-1188.md#sym-1187702) · [строка 105](symbols-1189.md#sym-1188090) · [строка 120](symbols-1189.md#sym-1188091)

<a id="sym-1236398"></a>

## FCString::Strncpy

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 219 · prototype

```
FCString::Strncpy(OldMethod,Original,UE_ARRAY_COUNT (OldMethod))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 27](symbols-1188.md#sym-1187345) · [строка 706](symbols-1188.md#sym-1187702) · [строка 105](symbols-1189.md#sym-1188090) · [строка 120](symbols-1189.md#sym-1188091)

<a id="sym-1236399"></a>

## FCommandLine::FilterCLIUsingGrammarBasedParser

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 221 · prototype

```
FCommandLine::FilterCLIUsingGrammarBasedParser(NewMethod,UE_ARRAY_COUNT (NewMethod),NewMethod,ApprovedArgs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 272](symbols-1199.md#sym-1198603)

<a id="sym-1236400"></a>

## OldFilterMethod::FilterCLI

Source/Runtime/Core/Tests/Misc/CommandLineTests.cpp, строка 222 · prototype

```
OldFilterMethod::FilterCLI(OldMethod,UE_ARRAY_COUNT (OldMethod),OldMethod,ApprovedArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236401"></a>

## GetDate

Source/Runtime/Core/Tests/Misc/DateTimeTest.cpp, строка 125 · prototype

```
DateMidnight. GetDate(Year,Month,Day)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236402"></a>

## GetDate

Source/Runtime/Core/Tests/Misc/DateTimeTest.cpp, строка 128 · prototype

```
PreviousDay. GetDate(YearPrev,MonthPrev,DayPrev)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236403"></a>

## REQUIRE_MESSAGE

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 80 · prototype

```
REQUIRE_MESSAGE(FString::Printf (TEXT ("File failed to open: %s"),* TempFilename),false)
```

[Одноимённые определения макроса](macros.md#macro-1734)

Употребления имени в той же области · [строка 3985](symbols-1236.md#sym-1235989)

<a id="sym-1236404"></a>

## REQUIRE_MESSAGE

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 107 · prototype

```
REQUIRE_MESSAGE(FString::Printf (TEXT ("File failed to open when new: %s"),* TempFilename),false)
```

[Одноимённые определения макроса](macros.md#macro-1734)

Употребления имени в той же области · [строка 3985](symbols-1236.md#sym-1235989)

<a id="sym-1236405"></a>

## REQUIRE_MESSAGE

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 113 · prototype

```
REQUIRE_MESSAGE(FString::Printf (TEXT ("File failed to load after writing: %s"),* TempFilename),FFileHelper::LoadFileToArray (ReadData,* TempFilename))
```

[Одноимённые определения макроса](macros.md#macro-1734)

Употребления имени в той же области · [строка 3985](symbols-1236.md#sym-1235989)

<a id="sym-1236406"></a>

## Add

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 128 · prototype

```
TestData. Add(One)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236407"></a>

## REQUIRE_MESSAGE

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 137 · prototype

```
REQUIRE_MESSAGE(FString::Printf (TEXT ("File failed to open when appending: %s"),* TempFilename),false)
```

[Одноимённые определения макроса](macros.md#macro-1734)

Употребления имени в той же области · [строка 3985](symbols-1236.md#sym-1235989)

<a id="sym-1236408"></a>

## REQUIRE_MESSAGE

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 143 · prototype

```
REQUIRE_MESSAGE(FString::Printf (TEXT ("File failed to load after appending: %s"),* TempFilename),FFileHelper::LoadFileToArray (ReadData,* TempFilename))
```

[Одноимённые определения макроса](macros.md#macro-1734)

Употребления имени в той же области · [строка 3985](symbols-1236.md#sym-1235989)

<a id="sym-1236409"></a>

## Reset

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 150 · prototype

```
TestData. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236410"></a>

## Add

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 151 · prototype

```
TestData. Add(One)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236411"></a>

## REQUIRE_MESSAGE

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 157 · prototype

```
REQUIRE_MESSAGE(FString::Printf (TEXT ("File failed to open when clobbering: %s"),* TempFilename),false)
```

[Одноимённые определения макроса](macros.md#macro-1734)

Употребления имени в той же области · [строка 3985](symbols-1236.md#sym-1235989)

<a id="sym-1236412"></a>

## REQUIRE_MESSAGE

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 163 · prototype

```
REQUIRE_MESSAGE(FString::Printf (TEXT ("File failed to load after clobbering: %s"),* TempFilename),FFileHelper::LoadFileToArray (ReadData,* TempFilename))
```

[Одноимённые определения макроса](macros.md#macro-1734)

Употребления имени в той же области · [строка 3985](symbols-1236.md#sym-1235989)

<a id="sym-1236413"></a>

## Add

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 187 · prototype

```
TestData. Add(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236414"></a>

## REQUIRE_MESSAGE

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 194 · prototype

```
REQUIRE_MESSAGE(FString::Printf (TEXT ("File failed to open when new: %s"),* TempFilename),false)
```

[Одноимённые определения макроса](macros.md#macro-1734)

Употребления имени в той же области · [строка 3985](symbols-1236.md#sym-1235989)

<a id="sym-1236415"></a>

## REQUIRE_MESSAGE

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 200 · prototype

```
REQUIRE_MESSAGE(FString::Printf (TEXT ("File failed to load after writing: %s"),* TempFilename),FFileHelper::LoadFileToArray (ReadData,* TempFilename))
```

[Одноимённые определения макроса](macros.md#macro-1734)

Употребления имени в той же области · [строка 3985](symbols-1236.md#sym-1235989)

<a id="sym-1236416"></a>

## AddUninitialized

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 214 · prototype

```
FirstHalfReadData. AddUninitialized(FirstHalfSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236417"></a>

## AddUninitialized

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 225 · prototype

```
SecondHalfReadData. AddUninitialized(SecondHalfSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236418"></a>

## REQUIRE_MESSAGE

Source/Runtime/Core/Tests/Misc/FileTest.cpp, строка 235 · prototype

```
REQUIRE_MESSAGE(FString::Printf (TEXT ("File failed to open file for reading: %s"),* TempFilename),false)
```

[Одноимённые определения макроса](macros.md#macro-1734)

Употребления имени в той же области · [строка 3985](symbols-1236.md#sym-1235989)

<a id="sym-1236419"></a>

## Invalidate

Source/Runtime/Core/Tests/Misc/GuidTest.cpp, строка 96 · prototype

```
g4_1. Invalidate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236420"></a>

## Set

Source/Runtime/Core/Tests/Misc/GuidTest.cpp, строка 105 · prototype

```
Hash. Set(MD5)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236421"></a>

## g5_1

Source/Runtime/Core/Tests/Misc/GuidTest.cpp, строка 108 · prototype

```
FGuid g5_1(MD5HashToGuid (Hash))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236422"></a>

## UE::FMonotonicTimeSpan

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 18 · prototype

```
STATIC_CHECK (.ToSeconds ()==0.0) UE::FMonotonicTimeSpan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236423"></a>

## UE::FMonotonicTimeSpan::Zero

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 21 · prototype

```
STATIC_CHECK (.ToSeconds ()==0.0) UE::FMonotonicTimeSpan::Zero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236424"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 36 · prototype

```
STATIC_CHECK (.IsInfinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236425"></a>

## UE::FMonotonicTimeSpan

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 37 · prototype

```
STATIC_CHECK_FALSE (.IsInfinity ()) UE::FMonotonicTimeSpan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236426"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 40 · prototype

```
STATIC_CHECK (==FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236427"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 41 · prototype

```
STATIC_CHECK (<=FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236428"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 42 · prototype

```
STATIC_CHECK (>=FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236429"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 44 · prototype

```
STATIC_CHECK (>=FMonotonicTimeSpan ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236430"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 45 · prototype

```
STATIC_CHECK (> FMonotonicTimeSpan ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236431"></a>

## UE::FMonotonicTimeSpan

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 47 · prototype

```
STATIC_CHECK (!=FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236432"></a>

## UE::FMonotonicTimeSpan

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 48 · prototype

```
STATIC_CHECK (<=FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236433"></a>

## UE::FMonotonicTimeSpan

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 49 · prototype

```
STATIC_CHECK (<FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236434"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 57 · prototype

```
STATIC_CHECK (+FMonotonicTimeSpan::FromSeconds (1.0)==FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236435"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 58 · prototype

```
STATIC_CHECK (+FMonotonicTimeSpan::Infinity ()==FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236436"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 59 · prototype

```
STATIC_CHECK ((-)+FMonotonicTimeSpan::FromSeconds (1.0)==-FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236437"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 60 · prototype

```
STATIC_CHECK ((-)+(-FMonotonicTimeSpan::Infinity ())==-FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236438"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 61 · prototype

```
CHECK ((+(-FMonotonicTimeSpan::Infinity ())).IsNaN ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236439"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 62 · prototype

```
CHECK (((-)+FMonotonicTimeSpan::Infinity ()).IsNaN ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236440"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 70 · prototype

```
STATIC_CHECK (-FMonotonicTimeSpan::FromSeconds (1.0)==FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236441"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 71 · prototype

```
STATIC_CHECK (-(-FMonotonicTimeSpan::Infinity ())==FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236442"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 72 · prototype

```
STATIC_CHECK ((-)-FMonotonicTimeSpan::FromSeconds (1.0)==-FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236443"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 73 · prototype

```
STATIC_CHECK ((-)-FMonotonicTimeSpan::Infinity ()==-FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236444"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 74 · prototype

```
CHECK ((-FMonotonicTimeSpan::Infinity ()).IsNaN ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236445"></a>

## UE::FMonotonicTimeSpan::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 75 · prototype

```
CHECK (((-)-(-FMonotonicTimeSpan::Infinity ())).IsNaN ()) UE::FMonotonicTimeSpan::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236446"></a>

## UE::FMonotonicTimePoint

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 83 · prototype

```
STATIC_CHECK (.ToSeconds ()==0.0) UE::FMonotonicTimePoint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236447"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 100 · prototype

```
STATIC_CHECK (.IsInfinity ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236448"></a>

## UE::FMonotonicTimePoint

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 101 · prototype

```
STATIC_CHECK_FALSE (.IsInfinity ()) UE::FMonotonicTimePoint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236449"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 104 · prototype

```
STATIC_CHECK (==FMonotonicTimePoint::Infinity ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236450"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 105 · prototype

```
STATIC_CHECK (<=FMonotonicTimePoint::Infinity ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236451"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 106 · prototype

```
STATIC_CHECK (>=FMonotonicTimePoint::Infinity ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236452"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 108 · prototype

```
STATIC_CHECK (>=FMonotonicTimePoint ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236453"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 109 · prototype

```
STATIC_CHECK (> FMonotonicTimePoint ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236454"></a>

## UE::FMonotonicTimePoint

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 111 · prototype

```
STATIC_CHECK (!=FMonotonicTimePoint::Infinity ()) UE::FMonotonicTimePoint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236455"></a>

## UE::FMonotonicTimePoint

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 112 · prototype

```
STATIC_CHECK (<=FMonotonicTimePoint::Infinity ()) UE::FMonotonicTimePoint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236456"></a>

## UE::FMonotonicTimePoint

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 113 · prototype

```
STATIC_CHECK (<FMonotonicTimePoint::Infinity ()) UE::FMonotonicTimePoint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236457"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 119 · prototype

```
STATIC_CHECK (+FMonotonicTimeSpan::FromSeconds (1.0)==FMonotonicTimePoint::Infinity ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236458"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 120 · prototype

```
STATIC_CHECK (+FMonotonicTimeSpan::Infinity ()==FMonotonicTimePoint::Infinity ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236459"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 121 · prototype

```
CHECK ((+(-FMonotonicTimeSpan::Infinity ())).IsNaN ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236460"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 127 · prototype

```
STATIC_CHECK (-FMonotonicTimeSpan::FromSeconds (1.0)==FMonotonicTimePoint::Infinity ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236461"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 128 · prototype

```
STATIC_CHECK (-(-FMonotonicTimeSpan::Infinity ())==FMonotonicTimePoint::Infinity ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236462"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 129 · prototype

```
CHECK ((-FMonotonicTimeSpan::Infinity ()).IsNaN ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236463"></a>

## UE::FMonotonicTimePoint::Infinity

Source/Runtime/Core/Tests/Misc/MonotonicTimeTest.cpp, строка 137 · prototype

```
STATIC_CHECK (-FMonotonicTimePoint::FromSeconds (123.0)==FMonotonicTimeSpan::Infinity ()) UE::FMonotonicTimePoint::Infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236464"></a>

## UE::Core::Private::TTestValue::TTestValue

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 45 · function

```
UE::Core::Private::TTestValue::TTestValue(FIntrusiveUnsetOptionalState)
```

AST · строки 45–48

```
46 Инициализирует — : Value(0)
47 Пустое тело функции.
```

<a id="sym-1236465"></a>

## UE::Core::Private::TTestValue::TTestValue

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 49 · function

```
UE::Core::Private::TTestValue::TTestValue(int32 InValue)
```

AST · строки 49–56

```
50 Инициализирует — : Value(InValue)
52 Операция — static_assert(!bIntrusive || sizeof(TOptional<TTestValue>) == sizeof(TTestValue), "Expected intrusive optional to be the same size as the inner type");
53 Операция — static_assert(bIntrusive || sizeof(TOptional<TTestValue>) > sizeof(TTestValue), "Expected non-intrusive optional to be larger than the inner type");
54 Операция — static_assert(bIntrusive || sizeof(TOptional<TTestValue>) <= Align(sizeof(TTestValue) + 1, alignof(TTestValue)), "Expected non-intrusive optional to be larger than the inner type by at most the alignment of the inner type");
```

<a id="sym-1236466"></a>

## UE::Core::Private::TTestValue::TTestValue

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 57 · prototype

```
UE::Core::Private::TTestValue::TTestValue(const TTestValue &)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1236467"></a>

## UE::Core::Private::TTestValue::operator =

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 58 · prototype

```
TTestValue & UE::Core::Private::TTestValue::operator =(const TTestValue &)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1236468"></a>

## UE::Core::Private::TTestValue::TTestValue

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 59 · prototype

```
UE::Core::Private::TTestValue::TTestValue(TTestValue &&)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1236469"></a>

## UE::Core::Private::TTestValue::operator =

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 60 · prototype

```
TTestValue & UE::Core::Private::TTestValue::operator =(TTestValue &&)
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1236470"></a>

## UE::Core::Private::TTestValue::~TTestValue

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 63 · function

```
UE::Core::Private::TTestValue::~TTestValue()
```

AST · строки 63–69

```
65 Если (bTrackDestruction)
67   Операция — ++DestructorCount
```

<a id="sym-1236471"></a>

## UE::Core::Private::TTestValue::operator ==

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 71 · function

```
bool UE::Core::Private::TTestValue::operator ==(FIntrusiveUnsetOptionalState) const
```

Результат определяет оператор == для левого операнда Value и правого операнда 0.

AST · строки 71–74

```
73 Возвращает Value == 0
```

<a id="sym-1236472"></a>

## UE::Core::Private::TTestValue::operator ==

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 76 · prototype

```
bool UE::Core::Private::TTestValue::operator ==(const TTestValue &) const
```

Явное объявление · строки 76–76

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1236473"></a>

## UE::Core::Private::TestConstexprOptionalUse

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 98 · function

```
bool UE::Core::Private::TestConstexprOptionalUse()
```

AST · строки 98–122

```
100 Объявляет — InnerType Value{32};
101 Объявляет — TOptional<InnerType> O1;
102 Объявляет — TOptional<InnerType> O2{NullOpt};
103 Объявляет — TOptional<InnerType> O3(Value);
104 Объявляет — TOptional<InnerType> O4(Forward<InnerType>(InnerType(30)));
105 Объявляет — TOptional<InnerType> O5(InPlace, 29);
106 Если (false)
108   Объявляет — TOptional<InnerType> O6(O3);
109   Объявляет — TOptional<InnerType> O7(MoveTemp(O4));
111 Объявляет — bool bTestResult = (O1 == O2) && (O4 != O5);
112 Записывает в bTestResult значение !O1.IsSet() && O3.IsSet() && bTestResult
113 Объявляет — const TOptional<InnerType> C1(InPlace, 33);
114 Объявляет — const InnerType& I1 = C1.GetValue();
115 Операция — O5.GetValue().Value++
116 Записывает в O5->Value значение C1->Value
117 Записывает в bTestResult значение ((*O5) == (*C1)) && bTestResult
118 Объявляет — const InnerType& I2 = O1.Get(Value);
119 Записывает в *O4.GetPtrOrNull() значение *C1.GetPtrOrNull()
121 Возвращает bTestResult
```

<a id="sym-1236474"></a>

## TestNonMovableTriviallyDestructibleType::OptionalType::OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 213 · prototype

```
TestNonMovableTriviallyDestructibleType::OptionalType::OptionalType(OptionalType &&)
```

Явное объявление · строки 213–213

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1236475"></a>

## TestNonMovableTriviallyDestructibleType::OptionalType::OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 214 · prototype

```
TestNonMovableTriviallyDestructibleType::OptionalType::OptionalType(const OptionalType &)
```

Явное объявление · строки 214–214

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1236476"></a>

## TestNonMovableTriviallyDestructibleType::OptionalType::operator =

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 215 · prototype

```
OptionalType & TestNonMovableTriviallyDestructibleType::OptionalType::operator =(OptionalType &&)
```

Явное объявление · строки 215–215

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236477"></a>

## TestNonMovableTriviallyDestructibleType::OptionalType::operator =

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 216 · prototype

```
OptionalType & TestNonMovableTriviallyDestructibleType::OptionalType::operator =(const OptionalType &)
```

Явное объявление · строки 216–216

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236478"></a>

## TestNonMovableTriviallyDestructibleType::OptionalType::~OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 217 · prototype

```
TestNonMovableTriviallyDestructibleType::OptionalType::~OptionalType()
```

Явное объявление · строки 217–217

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1236479"></a>

## TestNonMovableNonTriviallyDestructibleType::OptionalType::OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 233 · prototype

```
TestNonMovableNonTriviallyDestructibleType::OptionalType::OptionalType(OptionalType &&)
```

Явное объявление · строки 233–233

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1236480"></a>

## TestNonMovableNonTriviallyDestructibleType::OptionalType::OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 234 · prototype

```
TestNonMovableNonTriviallyDestructibleType::OptionalType::OptionalType(const OptionalType &)
```

Явное объявление · строки 234–234

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1236481"></a>

## TestNonMovableNonTriviallyDestructibleType::OptionalType::operator =

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 235 · prototype

```
OptionalType & TestNonMovableNonTriviallyDestructibleType::OptionalType::operator =(OptionalType &&)
```

Явное объявление · строки 235–235

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236482"></a>

## TestNonMovableNonTriviallyDestructibleType::OptionalType::operator =

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 236 · prototype

```
OptionalType & TestNonMovableNonTriviallyDestructibleType::OptionalType::operator =(const OptionalType &)
```

Явное объявление · строки 236–236

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236483"></a>

## TestNonMovableNonTriviallyDestructibleType::OptionalType::~OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 237 · prototype

```
TestNonMovableNonTriviallyDestructibleType::OptionalType::~OptionalType()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236484"></a>

## TestTriviallyCopyConstructibleOnlyOptionalType::OptionalType::OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 258 · prototype

```
TestTriviallyCopyConstructibleOnlyOptionalType::OptionalType::OptionalType(OptionalType &&)
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1236485"></a>

## TestTriviallyCopyConstructibleOnlyOptionalType::OptionalType::OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 259 · prototype

```
TestTriviallyCopyConstructibleOnlyOptionalType::OptionalType::OptionalType(const OptionalType &)
```

Явное объявление · строки 259–259

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1236486"></a>

## TestTriviallyCopyConstructibleOnlyOptionalType::OptionalType::operator =

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 260 · prototype

```
OptionalType & TestTriviallyCopyConstructibleOnlyOptionalType::OptionalType::operator =(OptionalType &&)
```

Явное объявление · строки 260–260

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236487"></a>

## TestTriviallyCopyConstructibleOnlyOptionalType::OptionalType::operator =

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 261 · prototype

```
OptionalType & TestTriviallyCopyConstructibleOnlyOptionalType::OptionalType::operator =(const OptionalType &)
```

Явное объявление · строки 261–261

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236488"></a>

## TestTriviallyCopyConstructibleOnlyOptionalType::OptionalType::~OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 262 · prototype

```
TestTriviallyCopyConstructibleOnlyOptionalType::OptionalType::~OptionalType()
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1236489"></a>

## TestTriviallyMoveConstructibleOnlyAndDestructibleOptionalType::OptionalType::OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 282 · prototype

```
TestTriviallyMoveConstructibleOnlyAndDestructibleOptionalType::OptionalType::OptionalType(OptionalType &&)
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1236490"></a>

## TestTriviallyMoveConstructibleOnlyAndDestructibleOptionalType::OptionalType::OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 283 · prototype

```
TestTriviallyMoveConstructibleOnlyAndDestructibleOptionalType::OptionalType::OptionalType(const OptionalType &)
```

Явное объявление · строки 283–283

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1236491"></a>

## TestTriviallyMoveConstructibleOnlyAndDestructibleOptionalType::OptionalType::operator =

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 284 · prototype

```
OptionalType & TestTriviallyMoveConstructibleOnlyAndDestructibleOptionalType::OptionalType::operator =(OptionalType &&)
```

Явное объявление · строки 284–284

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236492"></a>

## TestTriviallyMoveConstructibleOnlyAndDestructibleOptionalType::OptionalType::operator =

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 285 · prototype

```
OptionalType & TestTriviallyMoveConstructibleOnlyAndDestructibleOptionalType::OptionalType::operator =(const OptionalType &)
```

Явное объявление · строки 285–285

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236493"></a>

## TestTriviallyMoveConstructibleOnlyAndDestructibleOptionalType::OptionalType::~OptionalType

Source/Runtime/Core/Tests/Misc/OptionalTest.cpp, строка 286 · prototype

```
TestTriviallyMoveConstructibleOnlyAndDestructibleOptionalType::OptionalType::~OptionalType()
```

Явное объявление · строки 286–286

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1236494"></a>

## Wait

Source/Runtime/Core/Tests/Misc/OutputDeviceRedirectorTest.cpp, строка 17 · prototype

```
Fence. Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 594](symbols-1200.md#sym-1199798)

<a id="sym-1236495"></a>

## Wait

Source/Runtime/Core/Tests/Misc/OutputDeviceRedirectorTest.cpp, строка 28 · prototype

```
Fence. Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 594](symbols-1200.md#sym-1199798)

<a id="sym-1236496"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 83 · prototype

```
CHECK(bFound)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236497"></a>

## FCString::Strcmp

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 84 · prototype

```
CHECK (==0) FCString::Strcmp(Buffer,ExpectedResults[Loop])
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 789](symbols-1197.md#sym-1196546) · [строка 1911](symbols-1201.md#sym-1200395) · [строка 120](symbols-1218.md#sym-1217156) · [строка 31](symbols-1237.md#sym-1236566)

<a id="sym-1236498"></a>

## __anon07dc230c0102

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 517 · function

```
__anon07dc230c0102(FStringView Key, FStringView Value)
```

Лямбда AST · строки 517–522

```
516 Захват лямбды — [&CallbackCalledCount, &ExpectedResultsRef]
518 Вызывает REQUIRE(CallbackCalledCount < ExpectedResultsRef.size())
519 Вызывает CHECK(Key == FStringView{ ExpectedResultsRef[CallbackCalledCount].Key })
520 Вызывает CHECK(Value == FStringView{ ExpectedResultsRef[CallbackCalledCount].Value })
521 Операция — ++CallbackCalledCount
```

<a id="sym-1236499"></a>

## __anon07dc230c0202

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 540 · function

```
__anon07dc230c0202(FStringView Key, FStringView Value)
```

Лямбда AST · строки 540–545

```
539 Захват лямбды — [&CallbackCalledCount, &ExpectedResultsRef]
541 Вызывает REQUIRE(CallbackCalledCount < ExpectedResultsRef.size())
542 Вызывает CHECK(Key == FStringView{ ExpectedResultsRef[CallbackCalledCount].Key })
543 Вызывает CHECK(Value == FStringView{ ExpectedResultsRef[CallbackCalledCount].Value })
544 Операция — ++CallbackCalledCount
```

<a id="sym-1236500"></a>

## __anon07dc230c0302

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 565 · function

```
__anon07dc230c0302(FStringView Key, FStringView Value)
```

Лямбда AST · строки 565–570

```
564 Захват лямбды — [&CallbackCalledCount, &ExpectedResultsRef]
566 Вызывает REQUIRE(CallbackCalledCount < ExpectedResultsRef.size())
567 Вызывает CHECK(Key == FStringView{ ExpectedResultsRef[CallbackCalledCount].Key })
568 Вызывает CHECK(Value == FStringView{ ExpectedResultsRef[CallbackCalledCount].Value })
569 Операция — ++CallbackCalledCount
```

<a id="sym-1236501"></a>

## FParse::Token

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 588 · prototype

```
FParse::Token(Line,Buffer,BufferLen,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1410](symbols-1201.md#sym-1200155) · [строка 1942](symbols-1204.md#sym-1203060) · [строка 589](symbols-1204.md#sym-1203255)

<a id="sym-1236502"></a>

## FParse::Token

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 591 · prototype

```
FParse::Token(Line,Buffer,BufferLen,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1410](symbols-1201.md#sym-1200155) · [строка 1942](symbols-1204.md#sym-1203060) · [строка 589](symbols-1204.md#sym-1203255)

<a id="sym-1236503"></a>

## FParse::Token

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 621 · prototype

```
FParse::Token(Line,Buffer,BufferLen,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1410](symbols-1201.md#sym-1200155) · [строка 1942](symbols-1204.md#sym-1203060) · [строка 589](symbols-1204.md#sym-1203255)

<a id="sym-1236504"></a>

## FParse::Token

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 623 · prototype

```
FParse::Token(Line,Buffer,BufferLen,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1410](symbols-1201.md#sym-1200155) · [строка 1942](symbols-1204.md#sym-1203060) · [строка 589](symbols-1204.md#sym-1203255)

<a id="sym-1236505"></a>

## FParse::Token

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 625 · prototype

```
CHECK (==false) FParse::Token(Line,Buffer,BufferLen,false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1410](symbols-1201.md#sym-1200155) · [строка 1942](symbols-1204.md#sym-1203060) · [строка 589](symbols-1204.md#sym-1203255)

<a id="sym-1236506"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 927 · prototype

```
CHECK(FParse::Line (Input,Result,true))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line\n
```

<a id="sym-1236507"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 929 · prototype

```
CHECK(FParse::Line (Input,Result,true))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line\r\n
```

<a id="sym-1236508"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 931 · prototype

```
CHECK(FParse::Line (Input,Result,true))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line\n\n\n
```

<a id="sym-1236509"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 932 · prototype

```
CHECK(FParse::Line (Input,Result,true))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236510"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 933 · prototype

```
CHECK(FParse::Line (Input,Result,true))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236511"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 935 · prototype

```
CHECK(FParse::Line (Input,Result,true))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line//Comment\n
```

<a id="sym-1236512"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 937 · prototype

```
CHECK(FParse::Line (Input,Result,true))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
//Comment\n
```

<a id="sym-1236513"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 939 · prototype

```
CHECK(FParse::Line (Input,Result,true))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"//Comment\"\n
```

<a id="sym-1236514"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 941 · prototype

```
CHECK(FParse::Line (Input,Result,true))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line1|Line2\n
```

<a id="sym-1236515"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 943 · prototype

```
CHECK(FParse::Line (Input,Result,true))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"Line1|Line2\"\n
```

<a id="sym-1236516"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 950 · prototype

```
CHECK(FParse::Line (Input,Result,false))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line\n
```

<a id="sym-1236517"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 952 · prototype

```
CHECK(FParse::Line (Input,Result,false))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line\r\n
```

<a id="sym-1236518"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 954 · prototype

```
CHECK(FParse::Line (Input,Result,false))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line\n\n\n
```

<a id="sym-1236519"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 956 · prototype

```
CHECK(FParse::Line (Input,Result,false))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line//Comment\n
```

<a id="sym-1236520"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 958 · prototype

```
CHECK(FParse::Line (Input,Result,false))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
//Comment\n
```

<a id="sym-1236521"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 960 · prototype

```
CHECK(FParse::Line (Input,Result,false))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"//Comment\"\n
```

<a id="sym-1236522"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 962 · prototype

```
CHECK(FParse::Line (Input,Result,false))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line1|Line2\n
```

<a id="sym-1236523"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 963 · prototype

```
CHECK(FParse::Line (Input,Result,false))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236524"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 965 · prototype

```
CHECK(FParse::Line (Input,Result,false))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"Line1|Line2\"\n
```

<a id="sym-1236525"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 990 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line\r\n\r\n\n
```

<a id="sym-1236526"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 992 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line//Comment\n
```

<a id="sym-1236527"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 994 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line;Comment\n
```

<a id="sym-1236528"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 996 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line1\\\nLine2\n
```

<a id="sym-1236529"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 998 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"Line1\\\nLine2\"\n
```

<a id="sym-1236530"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1000 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line1|Line2\n
```

<a id="sym-1236531"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1001 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236532"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1003 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"Line1|Line2\"\n
```

<a id="sym-1236533"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1005 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
{Line1\nLine2}\n
```

<a id="sym-1236534"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1007 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"{Line1\nLine2}\"\n
```

<a id="sym-1236535"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1008 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236536"></a>

## FParse::LineExtended

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1010 · prototype

```
CHECK (==false) FParse::LineExtended(Input,Result,LinesConsumed,Flags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1950](symbols-1199.md#sym-1198766)

<a id="sym-1236537"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1017 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line\r\n\r\n\n
```

<a id="sym-1236538"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1018 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236539"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1019 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236540"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1021 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line//Comment\n
```

<a id="sym-1236541"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1023 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line;Comment\n
```

<a id="sym-1236542"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1025 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line1\\\nLine2\n
```

<a id="sym-1236543"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1026 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236544"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1028 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"Line1\\\nLine2\"\n
```

<a id="sym-1236545"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1029 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236546"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1031 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line1|Line2\n
```

<a id="sym-1236547"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1033 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"Line1|Line2\"\n
```

<a id="sym-1236548"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1035 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
{Line1\nLine2}\n
```

<a id="sym-1236549"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1036 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236550"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1038 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"{Line1\nLine2}\"\n
```

<a id="sym-1236551"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1039 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236552"></a>

## FParse::LineExtended

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1041 · prototype

```
CHECK (==false) FParse::LineExtended(Input,Result,LinesConsumed,Flags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1950](symbols-1199.md#sym-1198766)

<a id="sym-1236553"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1050 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line\r\n\r\n\n
```

<a id="sym-1236554"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1052 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line//Comment\n
```

<a id="sym-1236555"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1054 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line;Comment\n
```

<a id="sym-1236556"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1056 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line1\\\nLine2\n
```

<a id="sym-1236557"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1058 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"Line1\\\nLine2\"\n
```

<a id="sym-1236558"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1060 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
Line1|Line2\n
```

<a id="sym-1236559"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1062 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"Line1|Line2\"\n
```

<a id="sym-1236560"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1064 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
{Line1\nLine2}\n
```

<a id="sym-1236561"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1066 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

Комментарий исходника

```
\"{Line1\nLine2}\"\n
```

<a id="sym-1236562"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1067 · prototype

```
CHECK(FParse::LineExtended (Input,Result,LinesConsumed,Flags))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236563"></a>

## FParse::LineExtended

Source/Runtime/Core/Tests/Misc/ParseTests.cpp, строка 1069 · prototype

```
CHECK (==false) FParse::LineExtended(Input,Result,LinesConsumed,Flags)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1950](symbols-1199.md#sym-1198766)

<a id="sym-1236564"></a>

## TestCollapseRelativeDirectories

Source/Runtime/Core/Tests/Misc/PathTests.h, строка 15 · function

```
void TestCollapseRelativeDirectories()
```

AST · строки 15–134

```
17 Объявляет — auto Run = [](const TCHAR* Path, bool bExpectedAllCollapsed, const TCHAR* Expected) { // Run test StringType Actual; StringType IfPossibleActual; Actual += Path; IfPossibleActual += Path; const bool bAllCollapsed = PathType::CollapseRelativeDirectories( Actual, false /* bCollapseAllPossible */); const bool bIfPossibleAllCollapsed = PathType::CollapseRelativeDirectories( IfPossibleActual, true /* bCollapseAllPossible */); auto IsExpectedText = [Expected](const TCHAR* Actual) { return FCString::Strcmp(Actual, Expected) == 0; }; if (bExpectedAllCollapsed) { // If we're looking for a result, make sure it was returned correctly
			if (!bAllCollapsed || !IsExpectedText(*Actual))
			{
				FAIL_CHECK(FString::Printf(TEXT("CollapseRelativeDirectories('%s', false) failed (got (%s, '%s'), expected (%s, '%s'))."),
					Path, *LexToString(bAllCollapsed), *Actual, *LexToString(bExpectedAllCollapsed), Expected));
			}
			if (!bIfPossibleAllCollapsed || !IsExpectedText(*IfPossibleActual))
			{
				FAIL_CHECK(FString::Printf(TEXT("CollapseRelativeDirectories('%s', true) failed (got (%s, '%s'), expected (%s, '%s'))."),
					Path, *LexToString(bIfPossibleAllCollapsed), *IfPossibleActual, *LexToString(bExpectedAllCollapsed), Expected));
			}
		}
		else
		{
			// Otherwise, make sure it failed
			if (bAllCollapsed)
			{
				// Some of the string might have been collapsed before finding out in has an incollapsible piece
				// The only well-defined option for those cases is to leave the original string unaltered, but
				// enforcing that contract is too expensive, so we don't provide that contract and instead we // only guarantee that the modified path is equivalent, perhaps with some .. and . collapsed. // We don't currently validate that equivalency on our test cases, because it is difficult to calculate.
				FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed CollapseRelativeDirectories (got (%s, '%s'), expected (%s, '<anyvalue>'))."),
					Path, *LexToString(bAllCollapsed), *Actual, *LexToString(bExpectedAllCollapsed)));
			}
			if (bIfPossibleAllCollapsed || !IsExpectedText(*IfPossibleActual))
			{
				FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed CollapseRelativeDirectoriesIfPossible (got (%s, '%s'), expected (%s, '%s'))."), Path, *LexToString(bIfPossibleAllCollapsed), *IfPossibleActual, *LexToString(bExpectedAllCollapsed), Expected)); } } };
68 Вызывает Run(TEXT(".."), false, TEXT(".."))
69 Вызывает Run(TEXT("/.."), false, TEXT("/.."))
70 Вызывает Run(TEXT("./"), true, TEXT(""))
71 Вызывает Run(TEXT("./file.txt"), true, TEXT("file.txt"))
72 Вызывает Run(TEXT("/."), true, TEXT("/."))
73 Вызывает Run(TEXT("Folder"), true, TEXT("Folder"))
74 Вызывает Run(TEXT("/Folder"), true, TEXT("/Folder"))
75 Вызывает Run(TEXT("C:/Folder"), true, TEXT("C:/Folder"))
76 Вызывает Run(TEXT("C:/Folder/.."), true, TEXT("C:"))
77 Вызывает Run(TEXT("C:/Folder/../"), true, TEXT("C:/"))
78 Вызывает Run(TEXT("C:/Folder/../file.txt"), true, TEXT("C:/file.txt"))
79 Вызывает Run(TEXT("Folder/.."), true, TEXT(""))
80 Вызывает Run(TEXT("Folder/../"), true, TEXT(""))
81 Вызывает Run(TEXT("Folder/../file.txt"), true, TEXT("file.txt"))
82 Вызывает Run(TEXT("/Folder/.."), true, TEXT(""))
83 Вызывает Run(TEXT("/Folder/../"), true, TEXT("/"))
84 Вызывает Run(TEXT("/Folder/../file.txt"), true, TEXT("/file.txt"))
85 Вызывает Run(TEXT("Folder/../.."), false, TEXT(".."))
86 Вызывает Run(TEXT("Folder/../../"), false, TEXT("../"))
87 Вызывает Run(TEXT("Folder/../../file.txt"), false, TEXT("../file.txt"))
88 Вызывает Run(TEXT("C:/.."), false, TEXT("C:/.."))
89 Вызывает Run(TEXT("C:/."), true, TEXT("C:/."))
90 Вызывает Run(TEXT("C:/./"), true, TEXT("C:/"))
91 Вызывает Run(TEXT("C:/./file.txt"), true, TEXT("C:/file.txt"))
92 Вызывает Run(TEXT("C:/Folder1/../Folder2"), true, TEXT("C:/Folder2"))
93 Вызывает Run(TEXT("C:/Folder1/../Folder2/"), true, TEXT("C:/Folder2/"))
94 Вызывает Run(TEXT("C:/Folder1/../Folder2/file.txt"), true, TEXT("C:/Folder2/file.txt"))
95 Вызывает Run(TEXT("C:/Folder1/../Folder2/../.."), false, TEXT("C:/.."))
96 Вызывает Run(TEXT("C:/Folder1/../Folder2/../Folder3"), true, TEXT("C:/Folder3"))
97 Вызывает Run(TEXT("C:/Folder1/../Folder2/../Folder3/"), true, TEXT("C:/Folder3/"))
98 Вызывает Run(TEXT("C:/Folder1/../Folder2/../Folder3/file.txt"), true, TEXT("C:/Folder3/file.txt"))
99 Вызывает Run(TEXT("C:/Folder1/Folder2/../../Folder3"), true, TEXT("C:/Folder3"))
100 Вызывает Run(TEXT("C:/Folder1/Folder2/../../Folder3/"), true, TEXT("C:/Folder3/"))
101 Вызывает Run(TEXT("C:/Folder1/Folder2/../../Folder3/file.txt"), true, TEXT("C:/Folder3/file.txt"))
102 Вызывает Run(TEXT("C:/Folder1/Folder2/../../Folder3/../Folder4"), true, TEXT("C:/Folder4"))
103 Вызывает Run(TEXT("C:/Folder1/Folder2/../../Folder3/../Folder4/"), true, TEXT("C:/Folder4/"))
104 Вызывает Run(TEXT("C:/Folder1/Folder2/../../Folder3/../Folder4/file.txt"), true, TEXT("C:/Folder4/file.txt"))
105 Вызывает Run(TEXT("C:/Folder1/Folder2/../Folder3/../../Folder4"), true, TEXT("C:/Folder4"))
106 Вызывает Run(TEXT("C:/Folder1/Folder2/../Folder3/../../Folder4/"), true, TEXT("C:/Folder4/"))
107 Вызывает Run(TEXT("C:/Folder1/Folder2/../Folder3/../../Folder4/file.txt"), true, TEXT("C:/Folder4/file.txt"))
108 Вызывает Run(TEXT("C:/Folder1/Folder2/.././../Folder4"), true, TEXT("C:/Folder4"))
109 Вызывает Run(TEXT("C:/Folder1/Folder2/.././../Folder4/"), true, TEXT("C:/Folder4/"))
110 Вызывает Run(TEXT("C:/Folder1/Folder2/.././../Folder4/file.txt"), true, TEXT("C:/Folder4/file.txt"))
111 Вызывает Run(TEXT("C:/A/B/.././../C"), true, TEXT("C:/C"))
112 Вызывает Run(TEXT("C:/A/B/.././../C/"), true, TEXT("C:/C/"))
113 Вызывает Run(TEXT("C:/A/B/.././../C/file.txt"), true, TEXT("C:/C/file.txt"))
114 Вызывает Run(TEXT(".svn"), true, TEXT(".svn"))
115 Вызывает Run(TEXT("/.svn"), true, TEXT("/.svn"))
116 Вызывает Run(TEXT("./Folder/.svn"), true, TEXT("Folder/.svn"))
117 Вызывает Run(TEXT("./.svn/../.svn"), true, TEXT(".svn"))
118 Вызывает Run(TEXT(".svn/./.svn/.././../.svn"), true, TEXT(".svn"))
119 Вызывает Run(TEXT("C:/Folder1/./Folder2/..Folder3"), true, TEXT("C:/Folder1/Folder2/..Folder3"))
120 Вызывает Run(TEXT("C:/Folder1/./Folder2/..Folder3/Folder4"), true, TEXT("C:/Folder1/Folder2/..Folder3/Folder4"))
121 Вызывает Run(TEXT("C:/Folder1/./Folder2/..Folder3/..Folder4"), true, TEXT("C:/Folder1/Folder2/..Folder3/..Folder4"))
122 Вызывает Run(TEXT("C:/Folder1/./Folder2/..Folder3/Folder4/../Folder5"), true, TEXT("C:/Folder1/Folder2/..Folder3/Folder5"))
123 Вызывает Run(TEXT("C:/Folder1/..Folder2/Folder3/..Folder4/../Folder5"), true, TEXT("C:/Folder1/..Folder2/Folder3/Folder5"))
125 Вызывает Run(TEXT("D:/Root/Engine//../.."), true, TEXT("D:"))
126 Вызывает Run(TEXT("D:/Root/Engine////////../.."), true, TEXT("D:"))
127 Вызывает Run(TEXT("D:/Root/Engine//../../"), true, TEXT("D:/"))
128 Вызывает Run(TEXT("D:/Root/Engine////////../../"), true, TEXT("D:/"))
129 Вызывает Run(TEXT("D:/Root//../.."), false, TEXT("D:/.."))
130 Вызывает Run(TEXT("D:/Root////////../.."), false, TEXT("D:/.."))
132 Вызывает Run(TEXT("//.."), true, TEXT(""))
133 Вызывает Run(TEXT("//Root/../.."), true, TEXT(""))
```

<a id="sym-1236565"></a>

## TestCollapseRelativeDirectories::__anond1c8e0630102

Source/Runtime/Core/Tests/Misc/PathTests.h, строка 18 · function

```
TestCollapseRelativeDirectories::__anond1c8e0630102(const TCHAR* Path, bool bExpectedAllCollapsed, const TCHAR* Expected)
```

Лямбда AST · строки 18–66

```
17 Захват лямбды — []
20 Объявляет — StringType Actual;
21 Объявляет — StringType IfPossibleActual;
22 Обновляет Actual операцией += с Path
23 Обновляет IfPossibleActual операцией += с Path
24 Объявляет — const bool bAllCollapsed = PathType::CollapseRelativeDirectories( Actual, false /* bCollapseAllPossible */);
26 Объявляет — const bool bIfPossibleAllCollapsed = PathType::CollapseRelativeDirectories( IfPossibleActual, true /* bCollapseAllPossible */);
29 Объявляет — auto IsExpectedText = [Expected](const TCHAR* Actual) { return FCString::Strcmp(Actual, Expected) == 0; };
33 Если (bExpectedAllCollapsed)
36   Если (!bAllCollapsed || !IsExpectedText(*Actual))
38     Вызывает FAIL_CHECK(FString::Printf(TEXT("CollapseRelativeDirectories('%s', false) failed (got (%s, '%s'), expected (%s, '%s'))."), Path, *LexToString(bAllCollapsed), *Actual, *LexToString(bExpectedAllCollapsed), Expected))
41   Если (!bIfPossibleAllCollapsed || !IsExpectedText(*IfPossibleActual))
43     Вызывает FAIL_CHECK(FString::Printf(TEXT("CollapseRelativeDirectories('%s', true) failed (got (%s, '%s'), expected (%s, '%s'))."), Path, *LexToString(bIfPossibleAllCollapsed), *IfPossibleActual, *LexToString(bExpectedAllCollapsed), Expected))
47 Иначе
50   Если (bAllCollapsed)
57     Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed CollapseRelativeDirectories (got (%s, '%s'), expected (%s, '<anyvalue>'))."), Path, *LexToString(bAllCollapsed), *Actual, *LexToString(bExpectedAllCollapsed)))
60   Если (bIfPossibleAllCollapsed || !IsExpectedText(*IfPossibleActual))
62     Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed CollapseRelativeDirectoriesIfPossible (got (%s, '%s'), expected (%s, '%s'))."), Path, *LexToString(bIfPossibleAllCollapsed), *IfPossibleActual, *LexToString(bExpectedAllCollapsed), Expected))
```

<a id="sym-1236566"></a>

## TestCollapseRelativeDirectories::__anond1c8e0630102::__anond1c8e0630202

Source/Runtime/Core/Tests/Misc/PathTests.h, строка 30 · function

```
TestCollapseRelativeDirectories::__anond1c8e0630102::__anond1c8e0630202(const TCHAR* Actual)
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — [Expected]
31 Возвращает FCString::Strcmp(Actual, Expected) == 0
```

<a id="sym-1236567"></a>

## TestRemoveDuplicateSlashes

Source/Runtime/Core/Tests/Misc/PathTests.h, строка 137 · function

```
void TestRemoveDuplicateSlashes()
```

AST · строки 137–158

```
139 Объявляет — auto Run = [&](const TCHAR* Path, const TCHAR* Expected) { StringType Actual; Actual += Path; PathType::RemoveDuplicateSlashes(Actual); CHECK_EQUALS(TEXT("RemoveDuplicateSlashes"), *Actual, Expected); };
147 Вызывает Run(TEXT(""), TEXT(""))
148 Вызывает Run(TEXT("C:/Folder/File.txt"), TEXT("C:/Folder/File.txt"))
149 Вызывает Run(TEXT("C:/Folder/File/"), TEXT("C:/Folder/File/"))
150 Вызывает Run(TEXT("/"), TEXT("/"))
151 Вызывает Run(TEXT("//"), TEXT("/"))
152 Вызывает Run(TEXT("////"), TEXT("/"))
153 Вызывает Run(TEXT("/Folder/File"), TEXT("/Folder/File"))
154 Вызывает Run(TEXT("//Folder/File"), TEXT("/Folder/File"))
155 Вызывает Run(TEXT("/////Folder//////File/////"), TEXT("/Folder/File/"))
156 Вызывает Run(TEXT("\\\\Folder\\\\File\\\\"), TEXT("\\\\Folder\\\\File\\\\"))
157 Вызывает Run(TEXT("//\\\\//Folder//\\\\//File//\\\\//"), TEXT("/\\\\/Folder/\\\\/File/\\\\/"))
```

<a id="sym-1236568"></a>

## TestRemoveDuplicateSlashes::__anond1c8e0630302

Source/Runtime/Core/Tests/Misc/PathTests.h, строка 140 · function

```
TestRemoveDuplicateSlashes::__anond1c8e0630302(const TCHAR* Path, const TCHAR* Expected)
```

Лямбда AST · строки 140–145

```
139 Захват лямбды — [&]
141 Объявляет — StringType Actual;
142 Обновляет Actual операцией += с Path
143 Вызывает PathType::RemoveDuplicateSlashes(Actual)
144 Вызывает CHECK_EQUALS(TEXT("RemoveDuplicateSlashes"), *Actual, Expected)
```

<a id="sym-1236569"></a>

## FPathViewsTest::TestViewTransform

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 20 · function

```
void FPathViewsTest::TestViewTransform(FStringView (* InFunction)(const FStringView & InPath),const FStringView & InPath,const TCHAR * InExpected)
```

AST · строки 20–28

```
22 Объявляет — const FStringView Actual = InFunction(InPath);
23 Если (Actual != InExpected)
25   Вызывает FAIL_CHECK(FString::Printf(TEXT("Failed on path '%.*s' (got '%.*s', expected '%s')."), InPath.Len(), InPath.GetData(), Actual.Len(), Actual.GetData(), InExpected))
```

<a id="sym-1236570"></a>

## FPathViewsTest::BoolToString

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 30 · function

```
const TCHAR * FPathViewsTest::BoolToString(bool bValue)
```

AST · строки 30–33

```
32 Возвращает bValue ? TEXT("true") : TEXT("false")
```

<a id="sym-1236571"></a>

## FPathViewsTest::GetCleanFilenameTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 35 · function

```
bool FPathViewsTest::GetCleanFilenameTest()
```

AST · строки 35–62

```
37 Объявляет — auto RunGetCleanFilenameTest = [this](const TCHAR* InPath, const TCHAR* InExpected) { TestViewTransform(FPathViews::GetCleanFilename, InPath, InExpected); };
42 Вызывает RunGetCleanFilenameTest(TEXT(""), TEXT(""))
43 Вызывает RunGetCleanFilenameTest(TEXT(".txt"), TEXT(".txt"))
44 Вызывает RunGetCleanFilenameTest(TEXT(".tar.gz"), TEXT(".tar.gz"))
45 Вызывает RunGetCleanFilenameTest(TEXT(".tar.gz/"), TEXT(""))
46 Вызывает RunGetCleanFilenameTest(TEXT(".tar.gz\\"), TEXT(""))
47 Вызывает RunGetCleanFilenameTest(TEXT("File"), TEXT("File"))
48 Вызывает RunGetCleanFilenameTest(TEXT("File.tar.gz"), TEXT("File.tar.gz"))
49 Вызывает RunGetCleanFilenameTest(TEXT("File.tar.gz/"), TEXT(""))
50 Вызывает RunGetCleanFilenameTest(TEXT("File.tar.gz\\"), TEXT(""))
51 Вызывает RunGetCleanFilenameTest(TEXT("C:/Folder/"), TEXT(""))
52 Вызывает RunGetCleanFilenameTest(TEXT("C:/Folder/File"), TEXT("File"))
53 Вызывает RunGetCleanFilenameTest(TEXT("C:/Folder/File.tar.gz"), TEXT("File.tar.gz"))
54 Вызывает RunGetCleanFilenameTest(TEXT("C:/Folder/First.Last/File"), TEXT("File"))
55 Вызывает RunGetCleanFilenameTest(TEXT("C:/Folder/First.Last/File.tar.gz"), TEXT("File.tar.gz"))
56 Вызывает RunGetCleanFilenameTest(TEXT("C:\\Folder\\"), TEXT(""))
57 Вызывает RunGetCleanFilenameTest(TEXT("C:\\Folder\\File"), TEXT("File"))
58 Вызывает RunGetCleanFilenameTest(TEXT("C:\\Folder\\First.Last\\"), TEXT(""))
59 Вызывает RunGetCleanFilenameTest(TEXT("C:\\Folder\\First.Last\\File"), TEXT("File"))
60 Вызывает RunGetCleanFilenameTest(TEXT("C:\\Folder\\First.Last\\File.tar.gz"), TEXT("File.tar.gz"))
61 Возвращает true
```

<a id="sym-1236572"></a>

## FPathViewsTest::GetCleanFilenameTest::__anon24b5dc590102

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 38 · function

```
FPathViewsTest::GetCleanFilenameTest::__anon24b5dc590102(const TCHAR* InPath, const TCHAR* InExpected)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [this]
39 Вызывает TestViewTransform(FPathViews::GetCleanFilename, InPath, InExpected)
```

<a id="sym-1236573"></a>

## FPathViewsTest::GetBaseFilenameTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 64 · function

```
bool FPathViewsTest::GetBaseFilenameTest()
```

AST · строки 64–97

```
66 Объявляет — auto RunGetBaseFilenameTest = [this](const TCHAR* InPath, const TCHAR* InExpected, const TCHAR* InExpectedWithPath) { const FStringView Path = InPath; TestViewTransform(FPathViews::GetBaseFilename, Path, InExpected); TestViewTransform(FPathViews::GetBaseFilenameWithPath, Path, InExpectedWithPath); };
73 Вызывает RunGetBaseFilenameTest(TEXT(""), TEXT(""), TEXT(""))
74 Вызывает RunGetBaseFilenameTest(TEXT(".txt"), TEXT(""), TEXT(""))
75 Вызывает RunGetBaseFilenameTest(TEXT(".tar.gz"), TEXT(".tar"), TEXT(".tar"))
76 Вызывает RunGetBaseFilenameTest(TEXT(".tar.gz/"), TEXT(""), TEXT(".tar.gz/"))
77 Вызывает RunGetBaseFilenameTest(TEXT(".tar.gz\\"), TEXT(""), TEXT(".tar.gz\\"))
78 Вызывает RunGetBaseFilenameTest(TEXT("File"), TEXT("File"), TEXT("File"))
79 Вызывает RunGetBaseFilenameTest(TEXT("File.txt"), TEXT("File"), TEXT("File"))
80 Вызывает RunGetBaseFilenameTest(TEXT("File.tar.gz"), TEXT("File.tar"), TEXT("File.tar"))
81 Вызывает RunGetBaseFilenameTest(TEXT("File.tar.gz/"), TEXT(""), TEXT("File.tar.gz/"))
82 Вызывает RunGetBaseFilenameTest(TEXT("File.tar.gz\\"), TEXT(""), TEXT("File.tar.gz\\"))
83 Вызывает RunGetBaseFilenameTest(TEXT("C:/Folder/"), TEXT(""), TEXT("C:/Folder/"))
84 Вызывает RunGetBaseFilenameTest(TEXT("C:/Folder/File"), TEXT("File"), TEXT("C:/Folder/File"))
85 Вызывает RunGetBaseFilenameTest(TEXT("C:/Folder/File.tar.gz"), TEXT("File.tar"), TEXT("C:/Folder/File.tar"))
86 Вызывает RunGetBaseFilenameTest(TEXT("C:/Folder/First.Last/File"), TEXT("File"), TEXT("C:/Folder/First.Last/File"))
87 Вызывает RunGetBaseFilenameTest(TEXT("C:/Folder/First.Last/File.txt"), TEXT("File"), TEXT("C:/Folder/First.Last/File"))
88 Вызывает RunGetBaseFilenameTest(TEXT("C:/Folder/First.Last/File.tar.gz"), TEXT("File.tar"), TEXT("C:/Folder/First.Last/File.tar"))
89 Вызывает RunGetBaseFilenameTest(TEXT("C:\\Folder\\"), TEXT(""), TEXT("C:\\Folder\\"))
90 Вызывает RunGetBaseFilenameTest(TEXT("C:\\Folder\\File"), TEXT("File"), TEXT("C:\\Folder\\File"))
91 Вызывает RunGetBaseFilenameTest(TEXT("C:\\Folder\\First.Last\\"), TEXT(""), TEXT("C:\\Folder\\First.Last\\"))
92 Вызывает RunGetBaseFilenameTest(TEXT("C:\\Folder\\First.Last\\File"), TEXT("File"), TEXT("C:\\Folder\\First.Last\\File"))
93 Вызывает RunGetBaseFilenameTest(TEXT("C:\\Folder\\First.Last\\File.txt"), TEXT("File"), TEXT("C:\\Folder\\First.Last\\File"))
94 Вызывает RunGetBaseFilenameTest(TEXT("C:\\Folder\\First.Last\\File.tar.gz"), TEXT("File.tar"), TEXT("C:\\Folder\\First.Last\\File.tar"))
96 Возвращает true
```

<a id="sym-1236574"></a>

## FPathViewsTest::GetBaseFilenameTest::__anon24b5dc590202

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 67 · function

```
FPathViewsTest::GetBaseFilenameTest::__anon24b5dc590202(const TCHAR* InPath, const TCHAR* InExpected, const TCHAR* InExpectedWithPath)
```

Лямбда AST · строки 67–71

```
66 Захват лямбды — [this]
68 Объявляет — const FStringView Path = InPath;
69 Вызывает TestViewTransform(FPathViews::GetBaseFilename, Path, InExpected)
70 Вызывает TestViewTransform(FPathViews::GetBaseFilenameWithPath, Path, InExpectedWithPath)
```

<a id="sym-1236575"></a>

## FPathViewsTest::GetPathTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 99 · function

```
bool FPathViewsTest::GetPathTest()
```

AST · строки 99–128

```
101 Объявляет — auto RunGetPathTest = [this](const TCHAR* InPath, const TCHAR* InExpected) { TestViewTransform(FPathViews::GetPath, InPath, InExpected); };
106 Вызывает RunGetPathTest(TEXT(""), TEXT(""))
107 Вызывает RunGetPathTest(TEXT(".txt"), TEXT(""))
108 Вызывает RunGetPathTest(TEXT(".tar.gz"), TEXT(""))
109 Вызывает RunGetPathTest(TEXT(".tar.gz/"), TEXT(".tar.gz"))
110 Вызывает RunGetPathTest(TEXT(".tar.gz\\"), TEXT(".tar.gz"))
111 Вызывает RunGetPathTest(TEXT("File"), TEXT(""))
112 Вызывает RunGetPathTest(TEXT("File.txt"), TEXT(""))
113 Вызывает RunGetPathTest(TEXT("File.tar.gz"), TEXT(""))
114 Вызывает RunGetPathTest(TEXT("File.tar.gz/"), TEXT("File.tar.gz"))
115 Вызывает RunGetPathTest(TEXT("File.tar.gz\\"), TEXT("File.tar.gz"))
116 Вызывает RunGetPathTest(TEXT("C:/Folder/"), TEXT("C:/Folder"))
117 Вызывает RunGetPathTest(TEXT("C:/Folder/File"), TEXT("C:/Folder"))
118 Вызывает RunGetPathTest(TEXT("C:/Folder/File.tar.gz"), TEXT("C:/Folder"))
119 Вызывает RunGetPathTest(TEXT("C:/Folder/First.Last/File"), TEXT("C:/Folder/First.Last"))
120 Вызывает RunGetPathTest(TEXT("C:/Folder/First.Last/File.tar.gz"), TEXT("C:/Folder/First.Last"))
121 Вызывает RunGetPathTest(TEXT("C:\\Folder\\"), TEXT("C:\\Folder"))
122 Вызывает RunGetPathTest(TEXT("C:\\Folder\\File"), TEXT("C:\\Folder"))
123 Вызывает RunGetPathTest(TEXT("C:\\Folder\\First.Last\\"), TEXT("C:\\Folder\\First.Last"))
124 Вызывает RunGetPathTest(TEXT("C:\\Folder\\First.Last\\File"), TEXT("C:\\Folder\\First.Last"))
125 Вызывает RunGetPathTest(TEXT("C:\\Folder\\First.Last\\File.tar.gz"), TEXT("C:\\Folder\\First.Last"))
127 Возвращает true
```

<a id="sym-1236576"></a>

## FPathViewsTest::GetPathTest::__anon24b5dc590302

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 102 · function

```
FPathViewsTest::GetPathTest::__anon24b5dc590302(const TCHAR* InPath, const TCHAR* InExpected)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this]
103 Вызывает TestViewTransform(FPathViews::GetPath, InPath, InExpected)
```

<a id="sym-1236577"></a>

## FPathViewsTest::GetExtensionTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 130 · function

```
bool FPathViewsTest::GetExtensionTest()
```

AST · строки 130–188

```
132 Объявляет — using namespace UE::Paths;
134 Объявляет — auto RunGetExtTest = [this](const TCHAR* InPath, const TCHAR* InExpectedExt, const TCHAR* InExpectedExtDot) { const FStringView Path = InPath; TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, /*bIncludeDot*/ false); }, Path, InExpectedExt); TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2); }, Path, InExpectedExt); TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, /*bIncludeDot*/ true); }, Path, InExpectedExtDot); TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, EFlags::IncludeDot); }, Path, InExpectedExtDot); };
143 Объявляет — auto RunGetExtTestFull = [this](const TCHAR* InPath, const TCHAR* InExpectedExt, const TCHAR* InExpectedExtDot, const TCHAR* InExpectedExtCompound, const TCHAR* InExpectedExtDotCompound) { const FStringView Path = InPath; TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2); }, Path, InExpectedExt); TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, EFlags::None); }, Path, InExpectedExt); TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, EFlags::IncludeDot); }, Path, InExpectedExtDot); TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, EFlags::AllowCompoundExtension); }, Path, InExpectedExtCompound); TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, EFlags::IncludeDot | EFlags::AllowCompoundExtension); }, Path, InExpectedExtDotCompound); };
164 Вызывает RunGetExtTest(TEXT(""), TEXT(""), TEXT(""))
165 Вызывает RunGetExtTest(TEXT(".txt"), TEXT("txt"),TEXT(".txt"))
166 Вызывает RunGetExtTest(TEXT(".tar.gz"), TEXT("gz"), TEXT(".gz"))
167 Вызывает RunGetExtTest(TEXT(".tar.gz/"), TEXT(""), TEXT(""))
168 Вызывает RunGetExtTest(TEXT(".tar.gz\\"), TEXT(""), TEXT(""))
169 Вызывает RunGetExtTest(TEXT("File"), TEXT(""), TEXT(""))
170 Вызывает RunGetExtTest(TEXT("File.txt"), TEXT("txt"),TEXT(".txt"))
171 Вызывает RunGetExtTestFull(TEXT("File.tar.gz"), TEXT("gz"), TEXT(".gz"), TEXT("tar.gz"), TEXT(".tar.gz"))
172 Вызывает RunGetExtTestFull(TEXT("File.tar.gz/"), TEXT(""), TEXT(""), TEXT(""), TEXT(""))
173 Вызывает RunGetExtTestFull(TEXT("File.tar.gz\\"), TEXT(""), TEXT(""), TEXT(""), TEXT(""))
174 Вызывает RunGetExtTest(TEXT("C:/Folder/File"), TEXT(""), TEXT(""))
175 Вызывает RunGetExtTest(TEXT("C:\\Folder\\File"), TEXT(""), TEXT(""))
176 Вызывает RunGetExtTest(TEXT("C:/Folder/File.txt"), TEXT("txt"),TEXT(".txt"))
177 Вызывает RunGetExtTest(TEXT("C:\\Folder\\File.txt"), TEXT("txt"),TEXT(".txt"))
178 Вызывает RunGetExtTestFull(TEXT("C:/Folder/File.tar.gz"), TEXT("gz"), TEXT(".gz"), TEXT("tar.gz"), TEXT(".tar.gz"))
179 Вызывает RunGetExtTestFull(TEXT("C:\\Folder\\File.tar.gz"), TEXT("gz"), TEXT(".gz"), TEXT("tar.gz"), TEXT(".tar.gz"))
180 Вызывает RunGetExtTestFull(TEXT("C:/Folder/First.Last/File"), TEXT(""), TEXT(""), TEXT(""), TEXT(""))
181 Вызывает RunGetExtTestFull(TEXT("C:\\Folder\\First.Last\\File"), TEXT(""), TEXT(""), TEXT(""), TEXT(""))
182 Вызывает RunGetExtTestFull(TEXT("C:/Folder/First.Last/File.txt"), TEXT("txt"),TEXT(".txt"), TEXT("txt"), TEXT(".txt"))
183 Вызывает RunGetExtTestFull(TEXT("C:\\Folder\\First.Last\\File.txt"), TEXT("txt"),TEXT(".txt"), TEXT("txt"), TEXT(".txt"))
184 Вызывает RunGetExtTestFull(TEXT("C:/Folder/First.Last/File.tar.gz"), TEXT("gz"), TEXT(".gz"), TEXT("tar.gz"), TEXT(".tar.gz"))
185 Вызывает RunGetExtTestFull(TEXT("C:\\Folder\\First.Last\\File.tar.gz"), TEXT("gz"), TEXT(".gz"), TEXT("tar.gz"), TEXT(".tar.gz"))
187 Возвращает true
```

<a id="sym-1236578"></a>

## FPathViewsTest::GetExtensionTest::__anon24b5dc590402

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 135 · function

```
FPathViewsTest::GetExtensionTest::__anon24b5dc590402(const TCHAR* InPath, const TCHAR* InExpectedExt, const TCHAR* InExpectedExtDot)
```

Лямбда AST · строки 135–141

```
134 Захват лямбды — [this]
136 Объявляет — const FStringView Path = InPath;
137 Вызывает TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, /*bIncludeDot*/ false); }, Path, InExpectedExt)
138 Вызывает TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2); }, Path, InExpectedExt)
139 Вызывает TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, /*bIncludeDot*/ true); }, Path, InExpectedExtDot)
140 Вызывает TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, EFlags::IncludeDot); }, Path, InExpectedExtDot)
```

<a id="sym-1236579"></a>

## FPathViewsTest::GetExtensionTest::__anon24b5dc590402::__anon24b5dc590502

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 137 · function

```
FPathViewsTest::GetExtensionTest::__anon24b5dc590402::__anon24b5dc590502(const FStringView& InPath2)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — []
137 Возвращает FPathViews::GetExtension(InPath2, /*bIncludeDot*/ false)
```

<a id="sym-1236580"></a>

## FPathViewsTest::GetExtensionTest::__anon24b5dc590402::__anon24b5dc590602

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 138 · function

```
FPathViewsTest::GetExtensionTest::__anon24b5dc590402::__anon24b5dc590602(const FStringView& InPath2)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — []
138 Возвращает FPathViews::GetExtension(InPath2)
```

<a id="sym-1236581"></a>

## FPathViewsTest::GetExtensionTest::__anon24b5dc590402::__anon24b5dc590702

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 139 · function

```
FPathViewsTest::GetExtensionTest::__anon24b5dc590402::__anon24b5dc590702(const FStringView& InPath2)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — []
139 Возвращает FPathViews::GetExtension(InPath2, /*bIncludeDot*/ true)
```

<a id="sym-1236582"></a>

## FPathViewsTest::GetExtensionTest::__anon24b5dc590402::__anon24b5dc590802

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 140 · function

```
FPathViewsTest::GetExtensionTest::__anon24b5dc590402::__anon24b5dc590802(const FStringView& InPath2)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — []
140 Возвращает FPathViews::GetExtension(InPath2, EFlags::IncludeDot)
```

<a id="sym-1236583"></a>

## FPathViewsTest::GetExtensionTest::__anon24b5dc590902

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 145 · function

```
FPathViewsTest::GetExtensionTest::__anon24b5dc590902(const TCHAR* InPath, const TCHAR* InExpectedExt, const TCHAR* InExpectedExtDot, const TCHAR* InExpectedExtCompound, const TCHAR* InExpectedExtDotCompound)
```

Лямбда AST · строки 145–162

```
143 Захват лямбды — [this]
146 Объявляет — const FStringView Path = InPath;
147 Вызывает TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2); }, Path, InExpectedExt)
150 Вызывает TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, EFlags::None); }, Path, InExpectedExt)
153 Вызывает TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, EFlags::IncludeDot); }, Path, InExpectedExtDot)
156 Вызывает TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, EFlags::AllowCompoundExtension); }, Path, InExpectedExtCompound)
159 Вызывает TestViewTransform([](const FStringView& InPath2) { return FPathViews::GetExtension(InPath2, EFlags::IncludeDot | EFlags::AllowCompoundExtension); }, Path, InExpectedExtDotCompound)
```

<a id="sym-1236584"></a>

## FPathViewsTest::GetExtensionTest::__anon24b5dc590902::__anon24b5dc590a02

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 148 · function

```
FPathViewsTest::GetExtensionTest::__anon24b5dc590902::__anon24b5dc590a02(const FStringView& InPath2)
```

Лямбда AST · строки 148–148

```
147 Захват лямбды — []
148 Возвращает FPathViews::GetExtension(InPath2)
```

<a id="sym-1236585"></a>

## FPathViewsTest::GetExtensionTest::__anon24b5dc590902::__anon24b5dc590b02

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 151 · function

```
FPathViewsTest::GetExtensionTest::__anon24b5dc590902::__anon24b5dc590b02(const FStringView& InPath2)
```

Лямбда AST · строки 151–151

```
150 Захват лямбды — []
151 Возвращает FPathViews::GetExtension(InPath2, EFlags::None)
```

<a id="sym-1236586"></a>

## FPathViewsTest::GetExtensionTest::__anon24b5dc590902::__anon24b5dc590c02

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 154 · function

```
FPathViewsTest::GetExtensionTest::__anon24b5dc590902::__anon24b5dc590c02(const FStringView& InPath2)
```

Лямбда AST · строки 154–154

```
153 Захват лямбды — []
154 Возвращает FPathViews::GetExtension(InPath2, EFlags::IncludeDot)
```

<a id="sym-1236587"></a>

## FPathViewsTest::GetExtensionTest::__anon24b5dc590902::__anon24b5dc590d02

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 157 · function

```
FPathViewsTest::GetExtensionTest::__anon24b5dc590902::__anon24b5dc590d02(const FStringView& InPath2)
```

Лямбда AST · строки 157–157

```
156 Захват лямбды — []
157 Возвращает FPathViews::GetExtension(InPath2, EFlags::AllowCompoundExtension)
```

<a id="sym-1236588"></a>

## FPathViewsTest::GetExtensionTest::__anon24b5dc590902::__anon24b5dc590e02

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 160 · function

```
FPathViewsTest::GetExtensionTest::__anon24b5dc590902::__anon24b5dc590e02(const FStringView& InPath2)
```

Лямбда AST · строки 160–160

```
159 Захват лямбды — []
160 Возвращает FPathViews::GetExtension(InPath2, EFlags::IncludeDot | EFlags::AllowCompoundExtension)
```

<a id="sym-1236589"></a>

## FPathViewsTest::GetPathLeafTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 190 · function

```
bool FPathViewsTest::GetPathLeafTest()
```

AST · строки 190–219

```
192 Объявляет — auto RunGetPathLeafTest = [this](const TCHAR* InPath, const TCHAR* InExpected) { TestViewTransform(FPathViews::GetPathLeaf, InPath, InExpected); };
197 Вызывает RunGetPathLeafTest(TEXT(""), TEXT(""))
198 Вызывает RunGetPathLeafTest(TEXT(".txt"), TEXT(".txt"))
199 Вызывает RunGetPathLeafTest(TEXT(".tar.gz"), TEXT(".tar.gz"))
200 Вызывает RunGetPathLeafTest(TEXT(".tar.gz/"), TEXT(".tar.gz"))
201 Вызывает RunGetPathLeafTest(TEXT(".tar.gz\\"), TEXT(".tar.gz"))
202 Вызывает RunGetPathLeafTest(TEXT("File"), TEXT("File"))
203 Вызывает RunGetPathLeafTest(TEXT("File.txt"), TEXT("File.txt"))
204 Вызывает RunGetPathLeafTest(TEXT("File.tar.gz"), TEXT("File.tar.gz"))
205 Вызывает RunGetPathLeafTest(TEXT("File.tar.gz/"), TEXT("File.tar.gz"))
206 Вызывает RunGetPathLeafTest(TEXT("File.tar.gz\\"), TEXT("File.tar.gz"))
207 Вызывает RunGetPathLeafTest(TEXT("C:/Folder/"), TEXT("Folder"))
208 Вызывает RunGetPathLeafTest(TEXT("C:/Folder/File"), TEXT("File"))
209 Вызывает RunGetPathLeafTest(TEXT("C:/Folder/File.tar.gz"), TEXT("File.tar.gz"))
210 Вызывает RunGetPathLeafTest(TEXT("C:/Folder/First.Last/File"), TEXT("File"))
211 Вызывает RunGetPathLeafTest(TEXT("C:/Folder/First.Last/File.tar.gz"), TEXT("File.tar.gz"))
212 Вызывает RunGetPathLeafTest(TEXT("C:\\Folder\\"), TEXT("Folder"))
213 Вызывает RunGetPathLeafTest(TEXT("C:\\Folder\\File"), TEXT("File"))
214 Вызывает RunGetPathLeafTest(TEXT("C:\\Folder\\First.Last\\"), TEXT("First.Last"))
215 Вызывает RunGetPathLeafTest(TEXT("C:\\Folder\\First.Last\\File"), TEXT("File"))
216 Вызывает RunGetPathLeafTest(TEXT("C:\\Folder\\First.Last\\File.tar.gz"), TEXT("File.tar.gz"))
218 Возвращает true
```

<a id="sym-1236590"></a>

## FPathViewsTest::GetPathLeafTest::__anon24b5dc590f02

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 193 · function

```
FPathViewsTest::GetPathLeafTest::__anon24b5dc590f02(const TCHAR* InPath, const TCHAR* InExpected)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [this]
194 Вызывает TestViewTransform(FPathViews::GetPathLeaf, InPath, InExpected)
```

<a id="sym-1236591"></a>

## FPathViewsTest::IsPathLeafTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 221 · function

```
bool FPathViewsTest::IsPathLeafTest()
```

AST · строки 221–258

```
223 Объявляет — auto RunIsPathLeafTest = [this](const TCHAR* InPath, bool bExpected) { bool bResult = FPathViews::IsPathLeaf(InPath); if (bResult != bExpected) { FAIL_CHECK(FString::Printf(TEXT("GetPathLeaf(\"%s\") == %s, expected %s."), InPath, BoolToString(bResult), BoolToString(bExpected))); } };
232 Вызывает RunIsPathLeafTest(TEXT(""), true)
233 Вызывает RunIsPathLeafTest(TEXT(".txt"), true)
234 Вызывает RunIsPathLeafTest(TEXT(".tar.gz"), true)
235 Вызывает RunIsPathLeafTest(TEXT(".tar.gz/"), true)
236 Вызывает RunIsPathLeafTest(TEXT(".tar.gz\\"), true)
237 Вызывает RunIsPathLeafTest(TEXT("File"), true)
238 Вызывает RunIsPathLeafTest(TEXT("File.txt"), true)
239 Вызывает RunIsPathLeafTest(TEXT("File.tar.gz"), true)
240 Вызывает RunIsPathLeafTest(TEXT("File.tar.gz/"), true)
241 Вызывает RunIsPathLeafTest(TEXT("File.tar.gz\\"), true)
242 Вызывает RunIsPathLeafTest(TEXT("//"), true)
243 Вызывает RunIsPathLeafTest(TEXT("\\\\"), true)
244 Вызывает RunIsPathLeafTest(TEXT("/"), true)
245 Вызывает RunIsPathLeafTest(TEXT("\\"), true)
246 Вызывает RunIsPathLeafTest(TEXT("C:/"), true)
247 Вызывает RunIsPathLeafTest(TEXT("C:\\"), true)
248 Вызывает RunIsPathLeafTest(TEXT("//Folder"), false)
249 Вызывает RunIsPathLeafTest(TEXT("\\\\Folder"), false)
250 Вызывает RunIsPathLeafTest(TEXT("/Folder"), false)
251 Вызывает RunIsPathLeafTest(TEXT("\\Folder"), false)
252 Вызывает RunIsPathLeafTest(TEXT("C:/Folder"), false)
253 Вызывает RunIsPathLeafTest(TEXT("C:\\Folder"), false)
254 Вызывает RunIsPathLeafTest(TEXT("C:/Folder"), false)
255 Вызывает RunIsPathLeafTest(TEXT("C:\\Folder"), false)
257 Возвращает true
```

<a id="sym-1236592"></a>

## FPathViewsTest::IsPathLeafTest::__anon24b5dc591002

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 224 · function

```
FPathViewsTest::IsPathLeafTest::__anon24b5dc591002(const TCHAR* InPath, bool bExpected)
```

Лямбда AST · строки 224–230

```
223 Захват лямбды — [this]
225 Объявляет — bool bResult = FPathViews::IsPathLeaf(InPath);
226 Если (bResult != bExpected)
228   Вызывает FAIL_CHECK(FString::Printf(TEXT("GetPathLeaf(\"%s\") == %s, expected %s."), InPath, BoolToString(bResult), BoolToString(bExpected)))
```

<a id="sym-1236593"></a>

## FPathViewsTest::EqualsAndLessTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 260 · function

```
bool FPathViewsTest::EqualsAndLessTest()
```

AST · строки 260–334

```
262 Объявляет — auto RunEqualsLessTest = [this](const TCHAR* A, const TCHAR* B, int Expected) { bool bEqual = FPathViews::Equals(A, B); bool bALessThanB = FPathViews::Less(A, B); bool bBLessThanA = FPathViews::Less(B, A); if (bEqual != (Expected == 0)) { FAIL_CHECK(FString::Printf(TEXT("Equals(%s,%s) == %s, expected %s"), A, B, BoolToString(bEqual), BoolToString(Expected == 0))); } if (bALessThanB != Expected < 0) { FAIL_CHECK(FString::Printf(TEXT("Less(%s,%s) == %s, expected %s"), A, B, BoolToString(bALessThanB), BoolToString(Expected < 0))); } if (bBLessThanA != Expected > 0) { FAIL_CHECK(FString::Printf(TEXT("Less(%s,%s) == %s, expected %s"), B, A, BoolToString(bBLessThanA), BoolToString(Expected > 0))); } };
281 Вызывает RunEqualsLessTest(TEXT("A"), TEXT("B"), -1)
282 Вызывает RunEqualsLessTest(TEXT("A"), TEXT("b"), -1)
283 Вызывает RunEqualsLessTest(TEXT("a"), TEXT("B"), -1)
284 Вызывает RunEqualsLessTest(TEXT("A"), TEXT("A"), 0)
285 Вызывает RunEqualsLessTest(TEXT("A"), TEXT("a/"), 0)
286 Вызывает RunEqualsLessTest(TEXT("A"), TEXT("a\\"), 0)
287 Вызывает RunEqualsLessTest(TEXT("A"), TEXT("abby"), -1)
288 Вызывает RunEqualsLessTest(TEXT("a"), TEXT("Abby"), -1)
289 Вызывает RunEqualsLessTest(TEXT("\\A/B"), TEXT("/A\\B/"), 0)
292 Вызывает RunEqualsLessTest(TEXT("/"), TEXT("/"), 0)
293 Вызывает RunEqualsLessTest(TEXT("/"), TEXT("//"), -1)
294 Вызывает RunEqualsLessTest(TEXT("/"), TEXT("C:/"), -1)
295 Вызывает RunEqualsLessTest(TEXT("/"), TEXT("C:\\"), -1)
296 Вызывает RunEqualsLessTest(TEXT("/"), TEXT("c:/"), -1)
297 Вызывает RunEqualsLessTest(TEXT("/"), TEXT("c:\\"), -1)
298 Вызывает RunEqualsLessTest(TEXT("/"), TEXT("A"), -1)
299 Вызывает RunEqualsLessTest(TEXT("//"), TEXT("//"), 0)
300 Вызывает RunEqualsLessTest(TEXT("//"), TEXT("C:/"), -1)
301 Вызывает RunEqualsLessTest(TEXT("//"), TEXT("A"), -1)
302 Вызывает RunEqualsLessTest(TEXT("C:/"), TEXT("C:/"), 0)
303 Вызывает RunEqualsLessTest(TEXT("C:/"), TEXT("C"), 1)
306 Объявляет — const TCHAR* ForwardSlashTestString = TEXT("0/1");
307 Объявляет — const TCHAR* BackSlashTestString = TEXT("0\\1");
308 Объявляет — TCHAR CharTestString[] = TEXT("0_1");
309 Цикл — for (int IntC = 1; IntC < 128; IntC++)
311   Объявляет — char c = (char)IntC;
312   Если (c == '/' || c == '\\')
314     Переходит к следующей итерации — continue;
316   Записывает в CharTestString[1] значение c
317   Вызывает RunEqualsLessTest(ForwardSlashTestString, CharTestString, -1)
318   Вызывает RunEqualsLessTest(CharTestString, ForwardSlashTestString, 1)
319   Вызывает RunEqualsLessTest(BackSlashTestString, CharTestString, -1)
320   Вызывает RunEqualsLessTest(CharTestString, BackSlashTestString, 1)
324 Вызывает RunEqualsLessTest(TEXT("Foo/Leaf"), TEXT("Foo-Bar/Leaf"), -1)
325 Вызывает RunEqualsLessTest(TEXT("Foo\\Leaf"), TEXT("Foo-Bar\\Leaf"), -1)
327 Вызывает RunEqualsLessTest(TEXT("Foo/"), TEXT("Foo-Bar/"), -1)
329 Вызывает RunEqualsLessTest(TEXT("Foo"), TEXT("Foo-Bar"), -1)
330 Вызывает RunEqualsLessTest(TEXT("Foo"), TEXT("Foo-Bar/"), -1)
331 Вызывает RunEqualsLessTest(TEXT("Foo/"), TEXT("Foo-Bar/"), -1)
333 Возвращает true
```

<a id="sym-1236594"></a>

## FPathViewsTest::EqualsAndLessTest::__anon24b5dc591102

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 263 · function

```
FPathViewsTest::EqualsAndLessTest::__anon24b5dc591102(const TCHAR* A, const TCHAR* B, int Expected)
```

Лямбда AST · строки 263–279

```
262 Захват лямбды — [this]
264 Объявляет — bool bEqual = FPathViews::Equals(A, B);
265 Объявляет — bool bALessThanB = FPathViews::Less(A, B);
266 Объявляет — bool bBLessThanA = FPathViews::Less(B, A);
267 Если (bEqual != (Expected == 0))
269   Вызывает FAIL_CHECK(FString::Printf(TEXT("Equals(%s,%s) == %s, expected %s"), A, B, BoolToString(bEqual), BoolToString(Expected == 0)))
271 Если (bALessThanB != Expected < 0)
273   Вызывает FAIL_CHECK(FString::Printf(TEXT("Less(%s,%s) == %s, expected %s"), A, B, BoolToString(bALessThanB), BoolToString(Expected < 0)))
275 Если (bBLessThanA != Expected > 0)
277   Вызывает FAIL_CHECK(FString::Printf(TEXT("Less(%s,%s) == %s, expected %s"), B, A, BoolToString(bBLessThanA), BoolToString(Expected > 0)))
```

<a id="sym-1236595"></a>

## FPathViewsTest::TryMakeChildPathRelativeToTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 336 · function

```
bool FPathViewsTest::TryMakeChildPathRelativeToTest()
```

AST · строки 336–431

```
338 Объявляет — auto RunRelChildTest = [this](const TCHAR* Child, const TCHAR* Parent, bool bExpectedIsChild, const TCHAR* ExpectedRelPath) { FStringView ActualRelPath; bool bActualIsChild = FPathViews::TryMakeChildPathRelativeTo(Child, Parent, ActualRelPath); bool bActualIsParent = FPathViews::IsParentPathOf(Parent, Child); if (bExpectedIsChild != bActualIsChild || !ActualRelPath.Equals(ExpectedRelPath, ESearchCase::IgnoreCase)) { FAIL_CHECK(FString::Printf(TEXT("TryMakeChildPathRelativeTo(\"%s\", \"%s\") returned (%s, \"%.*s\"), expected (%s, \"%s\")."), Child, Parent, BoolToString(bActualIsChild), ActualRelPath.Len(), ActualRelPath.GetData(), BoolToString(bExpectedIsChild), ExpectedRelPath)); } if (bActualIsParent != bExpectedIsChild) { FAIL_CHECK(FString::Printf(TEXT("IsParentPathOf(\"%s\", \"%s\") returned %s, expected %s."), Child, Parent, BoolToString(bActualIsParent), BoolToString(bExpectedIsChild))); } };
355 Вызывает RunRelChildTest(TEXT("A/B"), TEXT("A"), true, TEXT("B"))
356 Вызывает RunRelChildTest(TEXT("A\\B"), TEXT("A"), true, TEXT("B"))
357 Вызывает RunRelChildTest(TEXT("A/B"), TEXT("A/"), true, TEXT("B"))
358 Вызывает RunRelChildTest(TEXT("A\\B"), TEXT("A/"), true, TEXT("B"))
359 Вызывает RunRelChildTest(TEXT("A/B"), TEXT("A\\"), true, TEXT("B"))
360 Вызывает RunRelChildTest(TEXT("A\\B"), TEXT("A\\"), true, TEXT("B"))
361 Вызывает RunRelChildTest(TEXT("A"), TEXT("A"), true, TEXT(""))
362 Вызывает RunRelChildTest(TEXT("A/"), TEXT("A"), true, TEXT(""))
363 Вызывает RunRelChildTest(TEXT("A\\"), TEXT("A"), true, TEXT(""))
364 Вызывает RunRelChildTest(TEXT("A"), TEXT("A/"), true, TEXT(""))
365 Вызывает RunRelChildTest(TEXT("A"), TEXT("A\\"), true, TEXT(""))
366 Вызывает RunRelChildTest(TEXT("../A"), TEXT(".."), true, TEXT("A"))
367 Вызывает RunRelChildTest(TEXT("/A/B"), TEXT("/A"), true, TEXT("B"))
368 Вызывает RunRelChildTest(TEXT("../A/B"), TEXT("../A"), true, TEXT("B"))
369 Вызывает RunRelChildTest(TEXT("../"), TEXT(".."), true, TEXT(""))
370 Вызывает RunRelChildTest(TEXT("C:/"), TEXT("C:/"), true, TEXT(""))
371 Вызывает RunRelChildTest(TEXT("C:/A"), TEXT("C:/"), true, TEXT("A"))
372 Вызывает RunRelChildTest(TEXT("//A"), TEXT("//A"), true, TEXT(""))
373 Вызывает RunRelChildTest(TEXT("//A/"), TEXT("//A"), true, TEXT(""))
374 Вызывает RunRelChildTest(TEXT("//A"), TEXT("//A/"), true, TEXT(""))
375 Вызывает RunRelChildTest(TEXT("//A/"), TEXT("//A/"), true, TEXT(""))
376 Вызывает RunRelChildTest(TEXT("//A/B"), TEXT("//A"), true, TEXT("B"))
377 Вызывает RunRelChildTest(TEXT("//A/B/"), TEXT("//A"), true, TEXT("B/"))
378 Вызывает RunRelChildTest(TEXT("//A/B"), TEXT("//A/"), true, TEXT("B"))
379 Вызывает RunRelChildTest(TEXT("//A/B/"), TEXT("//A/"), true, TEXT("B/"))
381 Вызывает RunRelChildTest(TEXT("//A/BFoo"), TEXT("//A/B"), false, TEXT(""))
382 Вызывает RunRelChildTest(TEXT("//A/C"), TEXT("//A/B"), false, TEXT(""))
383 Вызывает RunRelChildTest(TEXT("//A/C"), TEXT("C:/A"), false, TEXT(""))
384 Вызывает RunRelChildTest(TEXT("//A/C"), TEXT("/A"), false, TEXT(""))
385 Вызывает RunRelChildTest(TEXT("C:/A/BFoo"), TEXT("C:/A/B"), false, TEXT(""))
386 Вызывает RunRelChildTest(TEXT("C:/A/C"), TEXT("C:/A/B"), false, TEXT(""))
387 Вызывает RunRelChildTest(TEXT("C:/A/C"), TEXT("//A"), false, TEXT(""))
388 Вызывает RunRelChildTest(TEXT("C:/A/C"), TEXT("/A"), false, TEXT(""))
389 Вызывает RunRelChildTest(TEXT("/A/BFoo"), TEXT("/A/B"), false, TEXT(""))
390 Вызывает RunRelChildTest(TEXT("/A/C"), TEXT("/A/B"), false, TEXT(""))
391 Вызывает RunRelChildTest(TEXT("/A/C"), TEXT("C:/A"), false, TEXT(""))
392 Вызывает RunRelChildTest(TEXT("/A/C"), TEXT("//A"), false, TEXT(""))
394 Вызывает RunRelChildTest(TEXT("/"), TEXT("/"), true, TEXT(""))
395 Вызывает RunRelChildTest(TEXT("/"), TEXT("//"), false, TEXT(""))
396 Вызывает RunRelChildTest(TEXT("/"), TEXT("C"), false, TEXT(""))
397 Вызывает RunRelChildTest(TEXT("/"), TEXT("C:/"), false, TEXT(""))
398 Вызывает RunRelChildTest(TEXT("//"), TEXT("/"), false, TEXT(""))
399 Вызывает RunRelChildTest(TEXT("//"), TEXT("//"), true, TEXT(""))
400 Вызывает RunRelChildTest(TEXT("//"), TEXT("C"), false, TEXT(""))
401 Вызывает RunRelChildTest(TEXT("//"), TEXT("C:/"), false, TEXT(""))
402 Вызывает RunRelChildTest(TEXT("C"), TEXT("/"), false, TEXT(""))
403 Вызывает RunRelChildTest(TEXT("C"), TEXT("//"), false, TEXT(""))
404 Вызывает RunRelChildTest(TEXT("C"), TEXT("C"), true, TEXT(""))
405 Вызывает RunRelChildTest(TEXT("C"), TEXT("C:/"), false, TEXT(""))
406 Вызывает RunRelChildTest(TEXT("C:/"), TEXT("/"), false, TEXT(""))
407 Вызывает RunRelChildTest(TEXT("C:/"), TEXT("//"), false, TEXT(""))
408 Вызывает RunRelChildTest(TEXT("C:/"), TEXT("C"), false, TEXT(""))
409 Вызывает RunRelChildTest(TEXT("C:/"), TEXT("C:/"), true, TEXT(""))
411 Вызывает RunRelChildTest(TEXT("C:/A/B/C"), TEXT("C:/A"), true, TEXT("B/C"))
412 Вызывает RunRelChildTest(TEXT("C:/A"), TEXT("C:/A/B/C"), false, TEXT(""))
415 Вызывает RunRelChildTest(TEXT("///A"), TEXT("///"), true, TEXT("A"))
416 Вызывает RunRelChildTest(TEXT("////////////A"), TEXT("///"), true, TEXT("A"))
417 Вызывает RunRelChildTest(TEXT("///A"), TEXT("//"), true, TEXT("A"))
418 Вызывает RunRelChildTest(TEXT("////////////A"), TEXT("/"), false, TEXT(""))
419 Вызывает RunRelChildTest(TEXT("C://A"), TEXT("C://"), true, TEXT("A"))
420 Вызывает RunRelChildTest(TEXT("C://////////A"), TEXT("C://"), true, TEXT("A"))
421 Вызывает RunRelChildTest(TEXT("C://A"), TEXT("C:/"), true, TEXT("A"))
422 Вызывает RunRelChildTest(TEXT("C://////////A"), TEXT("C:/"), true, TEXT("A"))
423 Вызывает RunRelChildTest(TEXT("A//B"), TEXT("A//"), true, TEXT("B"))
424 Вызывает RunRelChildTest(TEXT("A///////////B"), TEXT("A//"), true, TEXT("B"))
425 Вызывает RunRelChildTest(TEXT("A//B"), TEXT("A/"), true, TEXT("B"))
426 Вызывает RunRelChildTest(TEXT("A///////////B"), TEXT("A/"), true, TEXT("B"))
427 Вызывает RunRelChildTest(TEXT("A//B"), TEXT("A"), true, TEXT("B"))
428 Вызывает RunRelChildTest(TEXT("A///////////B"), TEXT("A"), true, TEXT("B"))
430 Возвращает true
```

<a id="sym-1236596"></a>

## FPathViewsTest::TryMakeChildPathRelativeToTest::__anon24b5dc591202

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 339 · function

```
FPathViewsTest::TryMakeChildPathRelativeToTest::__anon24b5dc591202(const TCHAR* Child, const TCHAR* Parent, bool bExpectedIsChild, const TCHAR* ExpectedRelPath)
```

Лямбда AST · строки 339–353

```
338 Захват лямбды — [this]
340 Объявляет — FStringView ActualRelPath;
341 Объявляет — bool bActualIsChild = FPathViews::TryMakeChildPathRelativeTo(Child, Parent, ActualRelPath);
342 Объявляет — bool bActualIsParent = FPathViews::IsParentPathOf(Parent, Child);
343 Если (bExpectedIsChild != bActualIsChild || !ActualRelPath.Equals(ExpectedRelPath, ESearchCase::IgnoreCase))
345   Вызывает FAIL_CHECK(FString::Printf(TEXT("TryMakeChildPathRelativeTo(\"%s\", \"%s\") returned (%s, \"%.*s\"), expected (%s, \"%s\")."), Child, Parent, BoolToString(bActualIsChild), ActualRelPath.Len(), ActualRelPath.GetData(), BoolToString(bExpectedIsChild), ExpectedRelPath))
348 Если (bActualIsParent != bExpectedIsChild)
350   Вызывает FAIL_CHECK(FString::Printf(TEXT("IsParentPathOf(\"%s\", \"%s\") returned %s, expected %s."), Child, Parent, BoolToString(bActualIsParent), BoolToString(bExpectedIsChild)))
```

<a id="sym-1236597"></a>

## FPathViewsTest::IsRelativePathTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 433 · function

```
bool FPathViewsTest::IsRelativePathTest()
```

AST · строки 433–459

```
435 Объявляет — auto RunRelTest = [this](const TCHAR* A, bool bExpected) { bool bActual = FPathViews::IsRelativePath(A); if (bActual != bExpected) { FAIL_CHECK(FString::Printf(TEXT("IsRelativePath(\"%s\") == %s, expected %s."), A, BoolToString(bActual), BoolToString(bExpected))); } };
444 Вызывает RunRelTest(TEXT("A"), true)
445 Вызывает RunRelTest(TEXT("A/"), true)
446 Вызывает RunRelTest(TEXT("A/B"), true)
447 Вызывает RunRelTest(TEXT("A\\B"), true)
448 Вызывает RunRelTest(TEXT("/A"), false)
449 Вызывает RunRelTest(TEXT("\\A"), false)
450 Вызывает RunRelTest(TEXT("/A/B"), false)
451 Вызывает RunRelTest(TEXT("//A"), false)
452 Вызывает RunRelTest(TEXT("\\\\A"), false)
453 Вызывает RunRelTest(TEXT("//A/B"), false)
454 Вызывает RunRelTest(TEXT("C:/A"), false)
455 Вызывает RunRelTest(TEXT("C:\\A"), false)
456 Вызывает RunRelTest(TEXT("C:/A/B"), false)
458 Возвращает true
```

<a id="sym-1236598"></a>

## FPathViewsTest::IsRelativePathTest::__anon24b5dc591302

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 436 · function

```
FPathViewsTest::IsRelativePathTest::__anon24b5dc591302(const TCHAR* A, bool bExpected)
```

Лямбда AST · строки 436–442

```
435 Захват лямбды — [this]
437 Объявляет — bool bActual = FPathViews::IsRelativePath(A);
438 Если (bActual != bExpected)
440   Вызывает FAIL_CHECK(FString::Printf(TEXT("IsRelativePath(\"%s\") == %s, expected %s."), A, BoolToString(bActual), BoolToString(bExpected)))
```

<a id="sym-1236599"></a>

## GetCleanFilenameTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 475 · prototype

```
Instance. GetCleanFilenameTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236600"></a>

## GetBaseFilenameTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 481 · prototype

```
Instance. GetBaseFilenameTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236601"></a>

## GetPathTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 487 · prototype

```
Instance. GetPathTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236602"></a>

## GetExtensionTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 493 · prototype

```
Instance. GetExtensionTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236603"></a>

## GetPathLeafTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 499 · prototype

```
Instance. GetPathLeafTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236604"></a>

## IsPathLeafTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 505 · prototype

```
Instance. IsPathLeafTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236605"></a>

## __anon24b5dc591402

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 511 · function

```
__anon24b5dc591402(const TCHAR* InPath, const TCHAR* InExpectedPath, const TCHAR* InExpectedName, const TCHAR* InExpectedExt)
```

Лямбда AST · строки 511–520

```
510 Захват лямбды — []
512 Объявляет — FStringView SplitPath, SplitName, SplitExt;
513 Вызывает FPathViews::Split(InPath, SplitPath, SplitName, SplitExt)
514 Если (SplitPath != InExpectedPath || SplitName != InExpectedName || SplitExt != InExpectedExt)
516   Вызывает FAIL_CHECK(FString::Printf(TEXT("Failed to split path '%s' (got ('%.*s', '%.*s', '%.*s'), expected ('%s', '%s', '%s'))."), InPath, SplitPath.Len(), SplitPath.GetData(), SplitName.Len(), SplitName.GetData(), SplitExt.Len(), SplitExt.GetData(), InExpectedPath, InExpectedName, InExpectedExt))
```

<a id="sym-1236606"></a>

## __anon24b5dc591502

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 552 · function

```
__anon24b5dc591502(const TCHAR* InPath, auto&&... InExpectedComponents)
```

Лямбда AST · строки 552–565

```
552 Захват лямбды — []
553 Объявляет — TArray<FStringView> Components;
554 Объявляет — TArray<FStringView> ExpectedComponents({ Forward<decltype(InExpectedComponents)>(InExpectedComponents)... });
555 Вызывает FPathViews::IterateComponents(InPath, [&Components](FStringView Comp) { Components.Add(Comp); })
556 Если (!Algo::Compare(Components, ExpectedComponents))
558   Вызывает FAIL_CHECK(FString::Printf(TEXT("Incorrect components splitting %s - got %d, expected %d. Got components (%s), expected components (%s)"), InPath, Components.Num(), ExpectedComponents.Num(), *FString::Join(Components, TEXT(",")), *FString::Join(ExpectedComponents, TEXT(","))))
```

<a id="sym-1236607"></a>

## __anon24b5dc591502::__anon24b5dc591602

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 555 · function

```
__anon24b5dc591502::__anon24b5dc591602(FStringView Comp)
```

Лямбда AST · строки 555–555

```
555 Захват лямбды — [&Components]
555 Вызывает Components.Add(Comp)
```

<a id="sym-1236608"></a>

## __anon24b5dc591702

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 614 · function

```
__anon24b5dc591702(FStringView InPath, auto&&... Args)
```

Лямбда AST с фрагментами · строки 614–628

```
614 Захват лямбды — []
615 Объявляет — TArray<FStringView> Ancestors;
616 Объявляет — TArray<FStringView> ExpectedAncestors{ Args... };
617 Вызывает FPathViews::IterateAncestors(InPath, [&Ancestors](FStringView Comp) { Ancestors.Add(Comp); return true; })
618 Если (!Algo::Compare(Ancestors, ExpectedAncestors))
620   Объявляет — TStringBuilder<256> Builder;
621   Операция — Builder << TEXT("Incorrect ancestors splitting ") << InPath << TEXT("- got ") << Ancestors.Num() << TEXT(", expected ") << ExpectedAncestors.Num()
622   Операция — Builder << LINE_TERMINATOR TEXT("Got ancestors      (")
623   Вызывает Builder.Join(Ancestors, TEXT(","))
624   Операция — Builder << LINE_TERMINATOR TEXT("Expected ancestors (")
625   Операция — Builder.Join(ExpectedAncestors, TEXT(", ")) << TEXT(")")
626   Вызывает FAIL_CHECK(Builder.ToString())
```

<a id="sym-1236609"></a>

## __anon24b5dc591702::__anon24b5dc591802

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 617 · function

```
__anon24b5dc591702::__anon24b5dc591802(FStringView Comp)
```

Лямбда AST · строки 617–617

```
617 Захват лямбды — [&Ancestors]
617 Вызывает Ancestors.Add(Comp)
617 Возвращает true
```

<a id="sym-1236610"></a>

## Reset

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 708 · prototype

```
Path. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236611"></a>

## Reset

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 712 · prototype

```
Path. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236612"></a>

## Reset

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 716 · prototype

```
Path. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236613"></a>

## Reset

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 720 · prototype

```
Path. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236614"></a>

## Reset

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 724 · prototype

```
Path. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236615"></a>

## Reset

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 728 · prototype

```
Path. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236616"></a>

## Reset

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 732 · prototype

```
Path. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236617"></a>

## Reset

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 736 · prototype

```
Path. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236618"></a>

## Reset

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 740 · prototype

```
Path. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236619"></a>

## __anon24b5dc591902

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 746 · function

```
__anon24b5dc591902(const TCHAR* InPath, const TCHAR* InNewExt, const TCHAR* InExpectedPath)
```

Лямбда AST · строки 746–753

```
745 Захват лямбды — []
748 Объявляет — const FString NewPath = FPathViews::ChangeExtension(InPath, InNewExt);
749 Если (NewPath != InExpectedPath)
751   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to change the extension (got '%s', expected '%s')."), InPath, *NewPath, InExpectedPath))
```

<a id="sym-1236620"></a>

## __anon24b5dc591a02

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 773 · function

```
__anon24b5dc591a02(const TCHAR* InPath, const TCHAR* InNewExt, const TCHAR* InExpectedPath)
```

Лямбда AST · строки 773–780

```
772 Захват лямбды — []
775 Объявляет — const FString NewPath = FPathViews::SetExtension(InPath, InNewExt);
776 Если (NewPath != InExpectedPath)
778   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to set the extension (got '%s', expected '%s')."), InPath, *NewPath, InExpectedPath))
```

<a id="sym-1236621"></a>

## EqualsAndLessTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 801 · prototype

```
Instance. EqualsAndLessTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236622"></a>

## TryMakeChildPathRelativeToTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 807 · prototype

```
Instance. TryMakeChildPathRelativeToTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236623"></a>

## IsRelativePathTest

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 813 · prototype

```
Instance. IsRelativePathTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236624"></a>

## __anon24b5dc591b02

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 841 · function

```
__anon24b5dc591b02(const TCHAR* FullPath, const TCHAR* ExpectedFirst, const TCHAR* ExpectedRemaining)
```

Лямбда AST · строки 841–851

```
840 Захват лямбды — []
842 Объявляет — FStringView ActualFirst;
843 Объявляет — FStringView ActualRemaining;
844 Вызывает FPathViews::SplitFirstComponent(FullPath, ActualFirst, ActualRemaining)
845 Если (!ActualFirst.Equals(ExpectedFirst, ESearchCase::IgnoreCase) || !ActualRemaining.Equals(ExpectedRemaining, ESearchCase::IgnoreCase))
847   Вызывает FAIL_CHECK(FString::Printf(TEXT("SplitFirstComponent(\"%s\") == (\"%.*s\", \"%.*s\"), expected (\"%s\", \"%s\")."), FullPath, ActualFirst.Len(), ActualFirst.GetData(), ActualRemaining.Len(), ActualRemaining.GetData(), ExpectedFirst, ExpectedRemaining))
```

<a id="sym-1236625"></a>

## __anon24b5dc591c02

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 900 · function

```
__anon24b5dc591c02(const TCHAR* Base, const TCHAR* Append, const TCHAR* ExpectedNewBase)
```

Лямбда AST · строки 900–909

```
899 Захват лямбды — []
901 Объявляет — TStringBuilder<128> BaseBuilder;
902 Операция — BaseBuilder << Base
903 Вызывает FPathViews::AppendPath(BaseBuilder, Append)
904 Если (!FStringView(BaseBuilder).Equals(ExpectedNewBase, ESearchCase::IgnoreCase))
906   Вызывает FAIL_CHECK(FString::Printf(TEXT("AppendPath(\"%s\", \"%s\") == \"%.*s\", expected \"%s\"."), Base, Append, BaseBuilder.Len(), BaseBuilder.GetData(), ExpectedNewBase))
```

<a id="sym-1236626"></a>

## __anon24b5dc591d02

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 1007 · function

```
__anon24b5dc591d02(const TCHAR* Base, const TCHAR* ExpectedWithoutSlash, const TCHAR* ExpectedWithSlash)
```

Лямбда AST · строки 1007–1023

```
1006 Захват лямбды — []
1008 Объявляет — TStringBuilder<128> BaseBuilder;
1009 Операция — BaseBuilder << Base
1010 Объявляет — bool bHadClassPrefix = false;
1011 Объявляет — FStringView Result = FPathViews::GetMountPointNameFromPath(Base, &bHadClassPrefix, true);
1012 Если (Result != FStringView(ExpectedWithoutSlash))
1014   Вызывает FAIL_CHECK(FString::Printf(TEXT("GetMountPointNameFromPath(\"%s\", &bHadClassPrefix, true) == \"%.*s\", expected \"%s\"."), Base, Result.Len(), Result.GetData(), ExpectedWithoutSlash))
1017 Записывает в Result значение FPathViews::GetMountPointNameFromPath(Base, &bHadClassPrefix, false)
1018 Если (Result != FStringView(ExpectedWithSlash))
1020   Вызывает FAIL_CHECK(FString::Printf(TEXT("GetMountPointNameFromPath(\"%s\", &bHadClassPrefix, false) == \"%.*s\", expected \"%s\"."), Base, Result.Len(), Result.GetData(), ExpectedWithSlash))
```

<a id="sym-1236627"></a>

## FPathViews::ToAbsolutePathInline

Source/Runtime/Core/Tests/Misc/PathViewsTest.cpp, строка 1050 · prototype

```
FPathViews::ToAbsolutePathInline(BaseDir,ActualInline)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1107](symbols-1205.md#sym-1204870)

<a id="sym-1236628"></a>

## TestCreateStandardFilename

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 18 · prototype

```
void TestCreateStandardFilename()
```

[Разбор связанной реализации](symbols-1237.md#sym-1236637)

<a id="sym-1236629"></a>

## TestCreateStandardFilename

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 44 · prototype

```
TestCreateStandardFilename()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236630"></a>

## __anon9a42a83e0102

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 49 · function

```
__anon9a42a83e0102(const TCHAR* InPath, const TCHAR* InExpectedExt, const TCHAR* InExpectedExtDot)
```

Лямбда AST · строки 49–74

```
48 Захват лямбды — []
50 Объявляет — FString Ext = FPaths::GetExtension(FString(InPath));
51 Если (Ext != InExpectedExt)
53   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to get the extension (got '%s', expected '%s')."), InPath, *Ext, InExpectedExt))
56 Записывает в Ext значение FPaths::GetExtension(FString(InPath), false /* bIncludeDot */)
57 Если (Ext != InExpectedExt)
59   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to get the extension (got '%s', expected '%s')."), InPath, *Ext, InExpectedExt))
62 Записывает в Ext значение FPaths::GetExtension(FString(InPath), true/* bIncludeDot */)
63 Если (Ext != InExpectedExtDot)
65   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to get the extension (got '%s', expected '%s')."), InPath, *Ext, InExpectedExtDot))
68 Записывает в Ext значение FPaths::GetExtension(FString(InPath), EFlags::IncludeDot)
69 Если (Ext != InExpectedExtDot)
71   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to get the extension (got '%s', expected '%s')."), InPath, *Ext, InExpectedExtDot))
```

<a id="sym-1236631"></a>

## __anon9a42a83e0202

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 78 · function

```
__anon9a42a83e0202(const TCHAR* InPath, const TCHAR* InExpectedExt, const TCHAR* InExpectedExtDot, const TCHAR* InExpectedExtCompound, const TCHAR* InExpectedExtDotCompound)
```

Лямбда AST · строки 78–109

```
76 Захват лямбды — []
79 Объявляет — FString Ext = FPaths::GetExtension(FString(InPath));
80 Если (Ext != InExpectedExt)
82   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to get the extension (got '%s', expected '%s')."), InPath, *Ext, InExpectedExt))
85 Записывает в Ext значение FPaths::GetExtension(FString(InPath), EFlags::None)
86 Если (Ext != InExpectedExt)
88   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to get the extension (got '%s', expected '%s')."), InPath, *Ext, InExpectedExt))
91 Записывает в Ext значение FPaths::GetExtension(FString(InPath), EFlags::IncludeDot)
92 Если (Ext != InExpectedExtDot)
94   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to get the extension (got '%s', expected '%s')."), InPath, *Ext, InExpectedExtDot))
97 Записывает в Ext значение FPaths::GetExtension(FString(InPath), EFlags::AllowCompoundExtension)
98 Если (Ext != InExpectedExtCompound)
100   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to get the extension (got '%s', expected '%s')."), InPath, *Ext, InExpectedExtCompound))
103 Записывает в Ext значение FPaths::GetExtension(FString(InPath), EFlags::IncludeDot | EFlags::AllowCompoundExtension)
104 Если (Ext != InExpectedExtDotCompound)
106   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to get the extension (got '%s', expected '%s')."), InPath, *Ext, InExpectedExtDotCompound))
```

<a id="sym-1236632"></a>

## __anon9a42a83e0302

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 124 · function

```
__anon9a42a83e0302(const TCHAR* InPath, const TCHAR* InNewExt, const FString& InExpectedPath)
```

Лямбда AST · строки 124–131

```
123 Захват лямбды — []
126 Объявляет — const FString NewPath = FPaths::SetExtension(FString(InPath), FString(InNewExt));
127 Если (NewPath != InExpectedPath)
129   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to set the extension (got '%s', expected '%s')."), InPath, *NewPath, *InExpectedPath))
```

<a id="sym-1236633"></a>

## __anon9a42a83e0402

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 144 · function

```
__anon9a42a83e0402(const TCHAR* InPath, const TCHAR* InNewExt, const FString& InExpectedPath)
```

Лямбда AST · строки 144–151

```
143 Захват лямбды — []
146 Объявляет — const FString NewPath = FPaths::ChangeExtension(FString(InPath), FString(InNewExt));
147 Если (NewPath != InExpectedPath)
149   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed to change the extension (got '%s', expected '%s')."), InPath, *NewPath, *InExpectedPath))
```

<a id="sym-1236634"></a>

## __anon9a42a83e0502

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 167 · function

```
__anon9a42a83e0502(const TCHAR* InPath1, const TCHAR* InPath2, bool ExpectedResult)
```

Лямбда AST · строки 167–174

```
166 Захват лямбды — []
169 Объявляет — bool Result = FPaths::IsUnderDirectory(FString(InPath1), FString(InPath2));
170 Если (Result != ExpectedResult)
172   Вызывает FAIL_CHECK(FString::Printf(TEXT("FPaths::IsUnderDirectory('%s', '%s') != %s."), InPath1, InPath2, ExpectedResult ? TEXT("true") : TEXT("false")))
```

<a id="sym-1236635"></a>

## __anon9a42a83e0602

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 204 · function

```
__anon9a42a83e0602(const TCHAR* InPath, const TCHAR* InExpectedPath, const TCHAR* InExpectedName, const TCHAR* InExpectedExt)
```

Лямбда AST · строки 204–212

```
203 Захват лямбды — []
205 Объявляет — FString SplitPath, SplitName, SplitExt;
206 Вызывает FPaths::Split(InPath, SplitPath, SplitName, SplitExt)
207 Если (SplitPath != InExpectedPath || SplitName != InExpectedName || SplitExt != InExpectedExt)
209   Вызывает FAIL_CHECK(FString::Printf(TEXT("Failed to split path '%s' (got ('%s', '%s', '%s'), expected ('%s', '%s', '%s'))."), InPath, *SplitPath, *SplitName, *SplitExt, InExpectedPath, InExpectedName, InExpectedExt))
```

<a id="sym-1236636"></a>

## __anon9a42a83e0702

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 243 · function

```
__anon9a42a83e0702(const TCHAR* Path, bool bExpectedValue)
```

Лямбда AST · строки 243–250

```
242 Захват лямбды — []
244 Объявляет — bool bValue = FPaths::ValidatePath(FString(Path));
245 Если (bValue != bExpectedValue)
247   Вызывает FAIL_CHECK(FString::Printf(TEXT("ValidatePath(\"%s\") == %s, expected %s."), Path, *LexToString(bValue), *LexToString(bExpectedValue)))
```

<a id="sym-1236637"></a>

## TestCreateStandardFilename

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 273 · function

```
void TestCreateStandardFilename()
```

AST · строки 273–423

```
275 Объявляет — auto NormalizeDirForTest = [](FString& Dir) { while (!Dir.IsEmpty() && FPathViews::IsSeparator(Dir[Dir.Len() - 1])) { Dir.LeftChopInline(1); } };
282 Объявляет — FString RootDirectory = FPaths::ConvertRelativePathToFull(FPaths::RootDir());
283 Объявляет — FString BaseDirectory = FPaths::ConvertRelativePathToFull(FPlatformProcess::BaseDir());
284 Объявляет — FString RootRelative = FPaths::GetRelativePathToRoot();
285 Вызывает NormalizeDirForTest(RootDirectory)
286 Вызывает NormalizeDirForTest(BaseDirectory)
287 Вызывает NormalizeDirForTest(RootRelative)
289 Объявляет — FStringView RelPathToBase;
290 Если (RootDirectory.IsEmpty() || !FPathViews::TryMakeChildPathRelativeTo(BaseDirectory, RootDirectory, RelPathToBase))
295   Завершает вызов без значения
297 Объявляет — FString RootDirectoryWithSlash = RootDirectory + TEXT("/");
298 Объявляет — FString StandardPathOfBase = FPaths::Combine(RootRelative, RelPathToBase);
299 Объявляет — FStringView StandardPathOfBaseParent = FPathViews::GetPath(StandardPathOfBase);
300 Объявляет — FStringView StandardPathOfBaseParent2 = FPathViews::GetPath(StandardPathOfBaseParent);
301 Объявляет — FStringView StandardPathOfBaseParent3 = FPathViews::GetPath(StandardPathOfBaseParent2);
302 Если (StandardPathOfBaseParent.EndsWith(TEXT("..")) || StandardPathOfBaseParent.IsEmpty() || StandardPathOfBaseParent2.EndsWith(TEXT("..")) || StandardPathOfBaseParent2.IsEmpty() || StandardPathOfBaseParent3.EndsWith(TEXT("..")) || StandardPathOfBaseParent3.IsEmpty())
312   Завершает вызов без значения
314 Если (RootDirectory.StartsWith(TEXT("X:")))
319   Завершает вызов без значения
321 Объявляет — FString RootDirectoryParent = FPaths::GetPath(RootDirectory);
322 Объявляет — bool bAllowEscapeRootDirectoryTests = !RootDirectoryParent.IsEmpty() && RootDirectory == FPaths::Combine(RootDirectoryParent, FPaths::GetBaseFilename(RootDirectory));
324 Объявляет — FString RelativePathToRootDirectoryParent;
325 Если (bAllowEscapeRootDirectoryTests)
327   Записывает в RelativePathToRootDirectoryParent значение FPaths::Combine(RootRelative, TEXT(".."))
330 Объявляет — auto Run = [&RootRelative](const TCHAR* Path, FStringView Expected) { // Run test FString Actual = FPaths::CreateStandardFilename(Path); if (!Expected.Equals(Actual, ESearchCase::CaseSensitive)) { FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed CreateStandardFilename (got '%s', expected '%s')."), Path, *Actual, *FString(Expected))); } };
341 Вызывает Run(TEXT(".."), StandardPathOfBaseParent)
342 Вызывает Run(TEXT("/.."), TEXT("/.."))
343 Вызывает Run(TEXT("./"), StandardPathOfBase + TEXT("/"))
344 Вызывает Run(TEXT("./file.txt"), FPaths::Combine(StandardPathOfBase, TEXT("file.txt")))
345 Вызывает Run(TEXT("/."), TEXT("/."))
346 Вызывает Run(TEXT("Folder"), FPaths::Combine(StandardPathOfBase, TEXT("Folder")))
347 Вызывает Run(TEXT("/Folder"), TEXT("/Folder"))
348 Вызывает Run(TEXT("X:/Folder"), TEXT("X:/Folder"))
350 Вызывает Run(TEXT("X:/Folder/.."), TEXT("X:"))
351 Вызывает Run(TEXT("X:/Folder/../"), TEXT("X:/"))
352 Вызывает Run(TEXT("X:/Folder/../file.txt"), TEXT("X:/file.txt"))
353 Вызывает Run(TEXT("Folder/.."), StandardPathOfBase)
354 Вызывает Run(TEXT("Folder/../"), StandardPathOfBase + TEXT("/"))
355 Вызывает Run(TEXT("Folder/../file.txt"), FPaths::Combine(StandardPathOfBase, TEXT("file.txt")))
356 Вызывает Run(TEXT("/Folder/.."), TEXT(""))
357 Вызывает Run(TEXT("/Folder/../"), TEXT("/"))
358 Вызывает Run(TEXT("/Folder/../file.txt"), TEXT("/file.txt"))
359 Вызывает Run(TEXT("Folder/../.."), StandardPathOfBaseParent)
360 Вызывает Run(TEXT("Folder/../../"), FString(StandardPathOfBaseParent) + TEXT("/"))
361 Вызывает Run(TEXT("Folder/../../file.txt"), FPaths::Combine(StandardPathOfBaseParent, TEXT("file.txt")))
362 Вызывает Run(TEXT("X:/.."), TEXT("X:/.."))
363 Вызывает Run(TEXT("X:/."), TEXT("X:/."))
364 Вызывает Run(TEXT("X:/./"), TEXT("X:/"))
365 Вызывает Run(TEXT("X:/./file.txt"), TEXT("X:/file.txt"))
366 Вызывает Run(TEXT("X:/Folder1/../Folder2"), TEXT("X:/Folder2"))
367 Вызывает Run(TEXT("Folder1/../Folder2"), FPaths::Combine(StandardPathOfBase, TEXT("Folder2")))
368 Вызывает Run(TEXT("Folder1/../Folder2/"), FPaths::Combine(StandardPathOfBase, TEXT("Folder2/")))
369 Вызывает Run(TEXT("Folder1/../Folder2/file.txt"), FPaths::Combine(StandardPathOfBase, TEXT("Folder2/file.txt")))
370 Вызывает Run(TEXT("Folder1/../Folder2/../.."), StandardPathOfBaseParent)
371 Вызывает Run(TEXT("Folder1/../Folder2/../Folder3"), FPaths::Combine(StandardPathOfBase, TEXT("Folder3")))
372 Вызывает Run(TEXT("Folder1/../Folder2/../Folder3/"), FPaths::Combine(StandardPathOfBase, TEXT("Folder3/")))
373 Вызывает Run(TEXT("Folder1/../Folder2/../Folder3/file.txt"), FPaths::Combine(StandardPathOfBase, TEXT("Folder3/file.txt")))
374 Вызывает Run(TEXT("Folder1/Folder2/../../Folder3"), FPaths::Combine(StandardPathOfBase, TEXT("Folder3")))
375 Вызывает Run(TEXT("Folder1/Folder2/../../Folder3/"), FPaths::Combine(StandardPathOfBase, TEXT("Folder3/")))
376 Вызывает Run(TEXT("Folder1/Folder2/../../Folder3/file.txt"), FPaths::Combine(StandardPathOfBase, TEXT("Folder3/file.txt")))
377 Вызывает Run(TEXT("Folder1/Folder2/../../Folder3/../Folder4"), FPaths::Combine(StandardPathOfBase, TEXT("Folder4")))
378 Вызывает Run(TEXT("Folder1/Folder2/../../Folder3/../Folder4/"), FPaths::Combine(StandardPathOfBase, TEXT("Folder4/")))
379 Вызывает Run(TEXT("Folder1/Folder2/../../Folder3/../Folder4/file.txt"), FPaths::Combine(StandardPathOfBase, TEXT("Folder4/file.txt")))
380 Вызывает Run(TEXT("Folder1/Folder2/../Folder3/../../Folder4"), FPaths::Combine(StandardPathOfBase, TEXT("Folder4")))
381 Вызывает Run(TEXT("Folder1/Folder2/../Folder3/../../Folder4/"), FPaths::Combine(StandardPathOfBase, TEXT("Folder4/")))
382 Вызывает Run(TEXT("Folder1/Folder2/../Folder3/../../Folder4/file.txt"), FPaths::Combine(StandardPathOfBase, TEXT("Folder4/file.txt")))
383 Вызывает Run(TEXT("Folder1/Folder2/.././../Folder4"), FPaths::Combine(StandardPathOfBase, TEXT("Folder4")))
384 Вызывает Run(TEXT("Folder1/Folder2/.././../Folder4/"), FPaths::Combine(StandardPathOfBase, TEXT("Folder4/")))
385 Вызывает Run(TEXT("Folder1/Folder2/.././../Folder4/file.txt"), FPaths::Combine(StandardPathOfBase, TEXT("Folder4/file.txt")))
386 Вызывает Run(TEXT("A/B/.././../C"), FPaths::Combine(StandardPathOfBase, TEXT("C")))
387 Вызывает Run(TEXT("A/B/.././../C/"), FPaths::Combine(StandardPathOfBase, TEXT("C/")))
388 Вызывает Run(TEXT("A/B/.././../C/file.txt"), FPaths::Combine(StandardPathOfBase, TEXT("C/file.txt")))
389 Вызывает Run(TEXT(".svn"), FPaths::Combine(StandardPathOfBase, TEXT(".svn")))
390 Вызывает Run(TEXT("/.svn"), TEXT("/.svn"))
391 Вызывает Run(TEXT("./Folder/.svn"), FPaths::Combine(StandardPathOfBase, TEXT("Folder/.svn")))
392 Вызывает Run(TEXT("./.svn/../.svn"), FPaths::Combine(StandardPathOfBase, TEXT(".svn")))
393 Вызывает Run(TEXT(".svn/./.svn/.././../.svn"), FPaths::Combine(StandardPathOfBase, TEXT(".svn")))
394 Вызывает Run(TEXT("Folder1/./Folder2/..Folder3"), FPaths::Combine(StandardPathOfBase, TEXT("Folder1/Folder2/..Folder3")))
395 Вызывает Run(TEXT("Folder1/./Folder2/..Folder3/Folder4"), FPaths::Combine(StandardPathOfBase, TEXT("Folder1/Folder2/..Folder3/Folder4")))
396 Вызывает Run(TEXT("Folder1/./Folder2/..Folder3/..Folder4"), FPaths::Combine(StandardPathOfBase, TEXT("Folder1/Folder2/..Folder3/..Folder4")))
397 Вызывает Run(TEXT("Folder1/./Folder2/..Folder3/Folder4/../Folder5"), FPaths::Combine(StandardPathOfBase, TEXT("Folder1/Folder2/..Folder3/Folder5")))
398 Вызывает Run(TEXT("Folder1/..Folder2/Folder3/..Folder4/../Folder5"), FPaths::Combine(StandardPathOfBase, TEXT("Folder1/..Folder2/Folder3/Folder5")))
399 Вызывает Run(TEXT("../../../Dir/Dir"), FPaths::Combine(StandardPathOfBaseParent3, TEXT("Dir/Dir")))
400 Вызывает Run(TEXT("../../../Dir/Dir/"), FPaths::Combine(StandardPathOfBaseParent3, TEXT("Dir/Dir/")))
401 Вызывает Run(TEXT("../../../Dir/Dir/../../Dir/Dir/../../Dir/Dir/File"), FPaths::Combine(StandardPathOfBaseParent3, TEXT("Dir/Dir/File")))
402 Вызывает Run(TEXT("../../../Dir/Dir/File.ext"), FPaths::Combine(StandardPathOfBaseParent3, TEXT("Dir/Dir/File.ext")))
403 Вызывает Run(TEXT("../../../Dir/Dir/File"), FPaths::Combine(StandardPathOfBaseParent3, TEXT("Dir/Dir/File")))
404 Вызывает Run(TEXT("../../../Dir/"), FPaths::Combine(StandardPathOfBaseParent3, TEXT("Dir/")))
405 Вызывает Run(TEXT("../../../Dir/Binaries/Win64/File.Ext"), FPaths::Combine(StandardPathOfBaseParent3, TEXT("Dir/Binaries/Win64/File.Ext")))
406 Вызывает Run(TEXT("../../../Dir/Binaries/Win64/../../File.Ext"), FPaths::Combine(StandardPathOfBaseParent3, TEXT("Dir/File.Ext")))
407 Вызывает Run(TEXT("../../Dir/Dir/File"), FPaths::Combine(StandardPathOfBaseParent2, TEXT("Dir/Dir/File")))
409 Вызывает Run(*RootDirectoryWithSlash, RootRelative + TEXT("/"))
410 Вызывает Run(*FPaths::Combine(RootDirectory, TEXT("Dir/Dir/File.ext")), FPaths::Combine(RootRelative, TEXT("Dir/Dir/File.ext")))
411 Вызывает Run(*FPaths::Combine(RootDirectory, TEXT("Engine/Dir/File.ext")), FPaths::Combine(RootRelative, TEXT("Engine/Dir/File.ext")))
412 Вызывает Run(*(RootDirectory + TEXT("\\Dir\\File")), FPaths::Combine(RootRelative, TEXT("/Dir/File")))
413 Если (bAllowEscapeRootDirectoryTests)
420   Вызывает Run(*RelativePathToRootDirectoryParent, RootDirectoryParent)
421   Вызывает Run(*FPaths::Combine(RelativePathToRootDirectoryParent, TEXT("Peer")), FPaths::Combine(RootDirectoryParent, TEXT("Peer")))
```

<a id="sym-1236638"></a>

## TestCreateStandardFilename::__anon9a42a83e0802

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 276 · function

```
TestCreateStandardFilename::__anon9a42a83e0802(FString& Dir)
```

Лямбда AST · строки 276–281

```
275 Захват лямбды — []
277 Цикл с условием — while (!Dir.IsEmpty() && FPathViews::IsSeparator(Dir[Dir.Len() - 1]))
279   Вызывает Dir.LeftChopInline(1)
```

<a id="sym-1236639"></a>

## TestCreateStandardFilename::__anon9a42a83e0902

Source/Runtime/Core/Tests/Misc/PathsTest.cpp, строка 331 · function

```
TestCreateStandardFilename::__anon9a42a83e0902(const TCHAR* Path, FStringView Expected)
```

Лямбда AST · строки 331–339

```
330 Захват лямбды — [&RootRelative]
333 Объявляет — FString Actual = FPaths::CreateStandardFilename(Path);
334 Если (!Expected.Equals(Actual, ESearchCase::CaseSensitive))
336   Вызывает FAIL_CHECK(FString::Printf(TEXT("Path '%s' failed CreateStandardFilename (got '%s', expected '%s')."), Path, *Actual, *FString(Expected)))
```

<a id="sym-1236640"></a>

## __anon3a8747ce0102

Source/Runtime/Core/Tests/Misc/PlatformStringConvertTests.cpp, строка 15 · function

```
__anon3a8747ce0102(const TCHAR* TestName, const auto* From, const auto* To)
```

Лямбда AST · строки 15–61

```
14 Захват лямбды — []
16 Операция — using ToType = std::decay_t<decltype(*To)>;
19 Объявляет — auto Strcmp = [](const auto* Lhs, const auto* Rhs) { for (;;) { if (!*Lhs) { return *Rhs ? -1 : 0; } if (!*Rhs) { return 1; } if (*Lhs != *Rhs) { return *Lhs < *Rhs ? -1 : 1; } ++Lhs; ++Rhs; } };
43 Объявляет — int32 ConvertedLength = FPlatformString::ConvertedLength<ToType>(From);
46 Объявляет — TUniquePtr<ToType[]> UniquePtr = MakeUniqueForOverwrite<ToType[]>(ConvertedLength + 8);
47 Объявляет — ToType* Ptr = UniquePtr.Get();
48 Вызывает FMemory::Memset(Ptr, 0xCD, (ConvertedLength + 8) * sizeof(ToType))
50 Объявляет — ToType* End = FPlatformString::Convert(Ptr + 4, ConvertedLength, From);
52 Вызывает CHECK_MESSAGE(FString::Printf(TEXT("%s converted length matches"), TestName), End == Ptr + 4 + ConvertedLength)
55 Цикл — for (int i = 0; i < 4 * sizeof(ToType); ++i)
57   Вызывает CHECK_MESSAGE(FString::Printf(TEXT("%s guard block is preserved"), TestName), ((unsigned char*)Ptr)[i] == 0xCD && ((unsigned char*)End)[i] == 0xCD)
60 Вызывает CHECK_MESSAGE(FString::Printf(TEXT("%s converted string matches"), TestName), Strcmp(To, Ptr + 4) == 0)
```

<a id="sym-1236641"></a>

## __anon3a8747ce0102::__anon3a8747ce0202

Source/Runtime/Core/Tests/Misc/PlatformStringConvertTests.cpp, строка 20 · function

```
__anon3a8747ce0102::__anon3a8747ce0202(const auto* Lhs, const auto* Rhs)
```

Лямбда AST · строки 20–41

```
19 Захват лямбды — []
21 Цикл — for (;;)
23   Если (!*Lhs)
25     Возвращает *Rhs ? -1 : 0
28   Если (!*Rhs)
30     Возвращает 1
33   Если (*Lhs != *Rhs)
35     Возвращает *Lhs < *Rhs ? -1 : 1
38   Операция — ++Lhs
39   Операция — ++Rhs
```

<a id="sym-1236642"></a>

## Enqueue

Source/Runtime/Core/Tests/Misc/QueueTest.cpp, строка 41 · prototype

```
Queue. Enqueue(Item3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236643"></a>

## Empty

Source/Runtime/Core/Tests/Misc/QueueTest.cpp, строка 60 · prototype

```
Queue. Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236644"></a>

## UE::SourceLocation::Private::GetTestSourceLocation

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 15 · function

```
UE::FSourceLocation UE::SourceLocation::Private::GetTestSourceLocation()
```

Возвращает результат UE::FSourceLocation::Current без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UE::FSourceLocation::Current()
```

<a id="sym-1236645"></a>

## UE::SourceLocation::Private::RemoveSingle

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 26 · function

```
bool UE::SourceLocation::Private::RemoveSingle(TStringBuilderBase<CharType> & Builder,TStringView<CharType> SearchText)
```

AST · строки 26–39

```
28 Если (SearchText.IsEmpty())
30   Возвращает false
32 Объявляет — const int32 FindPos = Builder.ToView().Find(SearchText);
33 Если (FindPos != INDEX_NONE)
35   Вызывает Builder.RemoveAt(FindPos, SearchText.Len())
36   Возвращает true
38 Возвращает false
```

<a id="sym-1236646"></a>

## UE::SourceLocation::Private::CheckFullFormatting

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 49 · function

```
bool UE::SourceLocation::Private::CheckFullFormatting(TStringView<CharType> Text,UE::FSourceLocation Location)
```

AST · строки 49–72

```
51 Объявляет — TStringBuilderWithBuffer<CharType, 512> Builder;
52 Операция — Builder << Text
55 Если (!RemoveSingle<CharType>(Builder, StringCast<CharType>(Location.GetFileName())))
57   Возвращает false
59 Если (!RemoveSingle<CharType>(Builder, TStringBuilderWithBuffer<CharType, 16>(InPlace, Location.GetLine())))
61   Возвращает false
63 Если (!RemoveSingle<CharType>(Builder, TStringBuilderWithBuffer<CharType, 16>(InPlace, Location.GetColumn())))
65   Возвращает false
67 Если (!RemoveSingle<CharType>(Builder, StringCast<CharType>(Location.GetFunctionName())))
69   Возвращает false
71 Возвращает true
```

<a id="sym-1236647"></a>

## UE::SourceLocation::Private::CheckFileAndLineFormatting

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 81 · function

```
bool UE::SourceLocation::Private::CheckFileAndLineFormatting(TStringView<CharType> Text,UE::FSourceLocation Location)
```

AST · строки 81–104

```
83 Объявляет — TStringBuilderWithBuffer<CharType, 512> Builder;
84 Операция — Builder << Text
87 Если (!RemoveSingle<CharType>(Builder, StringCast<CharType>(Location.GetFileName())))
89   Возвращает false
91 Если (!RemoveSingle<CharType>(Builder, TStringBuilderWithBuffer<CharType, 16>(InPlace, Location.GetLine())))
93   Возвращает false
95 Если (RemoveSingle<CharType>(Builder, TStringBuilderWithBuffer<CharType, 16>(InPlace, Location.GetColumn())))
97   Возвращает false
99 Если (RemoveSingle<CharType>(Builder, StringCast<CharType>(Location.GetFunctionName())))
101   Возвращает false
103 Возвращает true
```

<a id="sym-1236648"></a>

## UE::SourceLocation::Private::ValidateBinaryForFull

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 106 · function

```
bool UE::SourceLocation::Private::ValidateBinaryForFull(FCbField Field,UE::FSourceLocation Location)
```

AST · строки 106–144

```
109 Если (!Field.HasValue())
111   Возвращает false
114 Объявляет — FCbObject Object = Field.AsObject();
116 Если (!Object.Find("$type").HasValue())
118   Возвращает false
120 Если (!Object.Find("File").HasValue())
122   Возвращает false
124 Если (!Object.Find("Line").HasValue())
126   Возвращает false
128 Если (!Object.Find("Column").HasValue())
130   Возвращает false
132 Если (!Object.Find("Function").HasValue())
134   Возвращает false
138 Объявляет — FCbFieldView TextField = Object.Find("$text");
139 Если (!TextField.HasValue() || !TextField.IsString())
141   Возвращает false
143 Возвращает CheckFullFormatting(TextField.AsString(), Location)
```

<a id="sym-1236649"></a>

## UE::SourceLocation::Private::ValidateBinaryForFileAndLine

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 146 · function

```
bool UE::SourceLocation::Private::ValidateBinaryForFileAndLine(FCbField Field,UE::FSourceLocation Location)
```

AST · строки 146–185

```
149 Если (!Field.HasValue())
151   Возвращает false
154 Объявляет — FCbObject Object = Field.AsObject();
156 Если (!Object.Find("$type").HasValue())
158   Возвращает false
160 Если (!Object.Find("File").HasValue())
162   Возвращает false
164 Если (!Object.Find("Line").HasValue())
166   Возвращает false
169 Если (Object.Find("Column").HasValue())
171   Возвращает false
173 Если (Object.Find("Function").HasValue())
175   Возвращает false
179 Объявляет — FCbFieldView TextField = Object.Find("$text");
180 Если (!TextField.HasValue() || !TextField.IsString())
182   Возвращает false
184 Возвращает CheckFileAndLineFormatting(TextField.AsString(), Location)
```

<a id="sym-1236650"></a>

## UE::SourceLocation::CHECK

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 203 · prototype

```
UE::SourceLocation::CHECK(Private::CheckFullFormatting (MakeStringView (String),TestLocation))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1236651"></a>

## UE::SourceLocation::CHECK

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 214 · prototype

```
UE::SourceLocation::CHECK(Private::CheckFullFormatting (MakeStringView (String),TestLocation))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1236652"></a>

## UE::SourceLocation::SerializeForLog

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 247 · prototype

```
UE::SourceLocation::SerializeForLog(Writer,UE::SourceLocation::Full (TestLocation))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236653"></a>

## UE::SourceLocation::CHECK

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 251 · prototype

```
UE::SourceLocation::CHECK(Private::ValidateBinaryForFull (Field,TestLocation))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1236654"></a>

## UE::SourceLocation::CHECK

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 264 · prototype

```
UE::SourceLocation::CHECK(Private::CheckFileAndLineFormatting (MakeStringView (String),TestLocation))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1236655"></a>

## UE::SourceLocation::CHECK

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 275 · prototype

```
UE::SourceLocation::CHECK(Private::CheckFileAndLineFormatting (MakeStringView (String),TestLocation))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1236656"></a>

## UE::SourceLocation::SerializeForLog

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 308 · prototype

```
UE::SourceLocation::SerializeForLog(Writer,UE::SourceLocation::FileAndLine (TestLocation))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236657"></a>

## UE::SourceLocation::CHECK

Source/Runtime/Core/Tests/Misc/SourceLocationTest.cpp, строка 312 · prototype

```
UE::SourceLocation::CHECK(Private::ValidateBinaryForFileAndLine (Field,TestLocation))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1236658"></a>

## UE::Core::Private::TAppendable::operator ==

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 24 · function

```
bool UE::Core::Private::TAppendable::operator ==(const TAppendable & Other) const
```

Границы Ctags · строки 24–25

```
25 Операция — V == V
```

<a id="sym-1236659"></a>

## UE::Core::Private::GetTypeHash

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 30 · function

```
uint32 UE::Core::Private::GetTypeHash(const TAppendable & Appendable)
```

Передаёт управление GetTypeHash с аргументами V. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 30–31

```
31 Вызывает GetTypeHash(V)
```

<a id="sym-1236660"></a>

## UE::Core::Private::operator <<

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 36 · function

```
FStringBuilderBase & UE::Core::Private::operator <<(FStringBuilderBase & Builder,const TAppendable & Appendable)
```

Границы Ctags · строки 36–39

```
38 Возвращает Builder << Appendable.Value
```

<a id="sym-1236661"></a>

## UE::Core::Private::TAppendable

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 42 · prototype

```
UE::Core::Private::TAppendable(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236662"></a>

## UE::Core::Private::TAppendable

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 43 · prototype

```
UE::Core::Private::TAppendable(T &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236663"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 51 · prototype

```
STATIC_REQUIRE(std::is_same_v<typename FStringBuilderBase::ElementType,TCHAR>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236664"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 52 · prototype

```
STATIC_REQUIRE(std::is_same_v<typename FAnsiStringBuilderBase::ElementType,ANSICHAR>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236665"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 53 · prototype

```
STATIC_REQUIRE(std::is_same_v<typename FWideStringBuilderBase::ElementType,WIDECHAR>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236666"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 55 · prototype

```
STATIC_REQUIRE(std::is_same_v<FStringBuilderBase,TStringBuilderBase<TCHAR>>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236667"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 56 · prototype

```
STATIC_REQUIRE(std::is_same_v<FAnsiStringBuilderBase,TStringBuilderBase<ANSICHAR>>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236668"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 57 · prototype

```
STATIC_REQUIRE(std::is_same_v<FWideStringBuilderBase,TStringBuilderBase<WIDECHAR>>)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236669"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 59 · prototype

```
STATIC_REQUIRE(TIsContiguousContainer<FStringBuilderBase>::Value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236670"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 60 · prototype

```
STATIC_REQUIRE(TIsContiguousContainer<FAnsiStringBuilderBase>::Value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236671"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 61 · prototype

```
STATIC_REQUIRE(TIsContiguousContainer<FWideStringBuilderBase>::Value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236672"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 63 · prototype

```
STATIC_REQUIRE(TIsContiguousContainer<TStringBuilder<128>>::Value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236673"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 64 · prototype

```
STATIC_REQUIRE(TIsContiguousContainer<TAnsiStringBuilder<128>>::Value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236674"></a>

## STATIC_REQUIRE

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 65 · prototype

```
STATIC_REQUIRE(TIsContiguousContainer<TWideStringBuilder<128>>::Value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1236675"></a>

## Join

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 310 · prototype

```
Builder. Join(TArray<TAppendable<int32>>{{1}, {2}, {3}},TAppendable{", "})
```

Реализация для этой записи пока не установлена.

<a id="sym-1236676"></a>

## Reset

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 313 · prototype

```
Builder. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236677"></a>

## Join

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 314 · prototype

```
Builder. Join(TSet<TAppendable<int32>>{{1}, {2}, {3}},TAppendable{", "})
```

Реализация для этой записи пока не установлена.

<a id="sym-1236678"></a>

## JoinQuoted

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 323 · prototype

```
Builder. JoinQuoted(TArray<TAppendable<int32>>{{1}, {2}, {3}},TAppendable{", "},TAppendable{'"'})
```

Реализация для этой записи пока не установлена.

<a id="sym-1236679"></a>

## Reset

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 326 · prototype

```
Builder. Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236680"></a>

## JoinQuoted

Source/Runtime/Core/Tests/Misc/StringBuilderTest.cpp, строка 327 · prototype

```
Builder. JoinQuoted(TSet<TAppendable<int32>>{{1}, {2}, {3}},TAppendable{", "},TAppendable{'"'})
```

Реализация для этой записи пока не установлена.

<a id="sym-1236681"></a>

## ConvertedValue

Source/Runtime/Core/Tests/Misc/TCharToUTF8.cpp, строка 25 · prototype

```
const FUTF8ToTCHAR ConvertedValue(ExpectedResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236682"></a>

## ConvertedValue

Source/Runtime/Core/Tests/Misc/TCharToUTF8.cpp, строка 44 · prototype

```
const FUTF8ToTCHAR ConvertedValue(ExpectedResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236683"></a>

## ConvertedValue

Source/Runtime/Core/Tests/Misc/TCharToUTF8.cpp, строка 63 · prototype

```
const FUTF8ToTCHAR ConvertedValue(ExpectedResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236684"></a>

## ConvertedValue

Source/Runtime/Core/Tests/Misc/TCharToUTF8.cpp, строка 82 · prototype

```
const FUTF8ToTCHAR ConvertedValue(ExpectedResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236685"></a>

## TCHAR_TO_UTF8

Source/Runtime/Core/Tests/Misc/TCharToUTF8.cpp, строка 187 · prototype

```
CHECK_EQUALS ("IllegalSurrogatePair",,"ab?") TCHAR_TO_UTF8(EndWithIllegalSurrogatePair)
```

[Одноимённые определения макроса](macros.md#macro-1856)

<a id="sym-1236686"></a>

## FNonDefaultConstructible::FNonDefaultConstructible

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 49 · function

```
FNonDefaultConstructible::FNonDefaultConstructible(int A,float B)
```

AST · строки 49–49

```
49 Инициализирует — : _A(A), _B(B)
49 Пустое тело функции.
```

<a id="sym-1236687"></a>

## FNonDefaultConstructible::operator ==

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 51 · function

```
bool FNonDefaultConstructible::operator ==(const FNonDefaultConstructible & Other) const
```

AST · строки 51–54

```
53 Возвращает _A == Other._A && _B == Other._B
```

<a id="sym-1236688"></a>

## FNoCopy::FNoCopy

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 281 · prototype

```
FNoCopy::FNoCopy()
```

Явное объявление · строки 281–281

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1236689"></a>

## FNoCopy::FNoCopy

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 282 · function

```
FNoCopy::FNoCopy(int _Data)
```

AST · строки 282–282

```
282 Инициализирует — : Data(_Data)
282 Пустое тело функции.
```

<a id="sym-1236690"></a>

## FNoCopy::FNoCopy

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 283 · prototype

```
FNoCopy::FNoCopy(const FNoCopy &)
```

Явное объявление · строки 283–283

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1236691"></a>

## FNoCopy::FNoCopy

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 284 · prototype

```
FNoCopy::FNoCopy(FNoCopy && Other)
```

Явное объявление · строки 284–284

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1236692"></a>

## FNoCopy::operator =

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 285 · prototype

```
FNoCopy & FNoCopy::operator =(const FNoCopy &)
```

Явное объявление · строки 285–285

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236693"></a>

## FNoCopy::operator =

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 286 · prototype

```
FNoCopy & FNoCopy::operator =(FNoCopy && Other)
```

Явное объявление · строки 286–286

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1236694"></a>

## FNonMoveNonCopy::FNonMoveNonCopy

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 322 · function

```
FNonMoveNonCopy::FNonMoveNonCopy(int _Data)
```

AST · строки 322–322

```
322 Инициализирует — : Data(_Data)
322 Пустое тело функции.
```

<a id="sym-1236695"></a>

## FNonMoveNonCopy::~FNonMoveNonCopy

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 323 · prototype

```
FNonMoveNonCopy::~FNonMoveNonCopy()
```

Явное объявление · строки 323–323

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1236696"></a>

## FNonMoveNonCopy::FNonMoveNonCopy

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 324 · prototype

```
FNonMoveNonCopy::FNonMoveNonCopy(FNonMoveNonCopy &&)
```

Явное объявление · строки 324–324

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1236697"></a>

## FNonMoveNonCopy::FNonMoveNonCopy

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 325 · prototype

```
FNonMoveNonCopy::FNonMoveNonCopy(const FNonMoveNonCopy &)
```

Явное объявление · строки 325–325

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1236698"></a>

## FNonMoveNonCopy::operator =

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 326 · prototype

```
FNonMoveNonCopy & FNonMoveNonCopy::operator =(FNonMoveNonCopy &&)
```

Явное объявление · строки 326–326

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236699"></a>

## FNonMoveNonCopy::operator =

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 327 · prototype

```
FNonMoveNonCopy & FNonMoveNonCopy::operator =(const FNonMoveNonCopy &)
```

Явное объявление · строки 327–327

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236700"></a>

## __anon640899e70102

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 361 · function

```
__anon640899e70102(const FVariant& Var)
```

Лямбда AST · строки 361–389

```
360 Захват лямбды — [&IndexTaken]
362 Выбор ветви — switch (IndexTaken = Var.GetIndex())
364   Ветка FVariant::IndexOfType<int>()
366     Объявляет — int Value = Var.Get<int>();
367     Вызывает check(Value == 20)
368     Выходит из ближайшего цикла или switch — break;
371   Ветка FVariant::IndexOfType<float>()
373     Объявляет — float Value = Var.Get<float>();
374     Вызывает check(Value == 30.0f)
375     Выходит из ближайшего цикла или switch — break;
378   Ветка FVariant::IndexOfType<double>()
380     Объявляет — double Value = Var.Get<double>();
381     Вызывает check(Value == 10.0)
382     Выходит из ближайшего цикла или switch — break;
385   Ветка default
386     Вызывает check(!"Should not get here")
387     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1236701"></a>

## Tester

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 394 · prototype

```
Tester(Var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236702"></a>

## Tester

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 398 · prototype

```
Tester(Var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236703"></a>

## Tester

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 402 · prototype

```
Tester(Var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236704"></a>

## FTestItem::FTestItem

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 414 · function

```
FTestItem::FTestItem(int * _DestructorCallCount)
```

AST · строки 414–414

```
414 Инициализирует — : DestructorCallCount(_DestructorCallCount)
414 Пустое тело функции.
```

<a id="sym-1236705"></a>

## FTestItem::~FTestItem

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 415 · function

```
FTestItem::~FTestItem()
```

AST · строки 415–418

```
417 Операция — (*DestructorCallCount)++
```

<a id="sym-1236706"></a>

## FCallable::operator ()

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 454 · function

```
EVisitType FCallable::operator ()(int,float)
```

AST · строки 454–454

```
454 Возвращает EVisitType::IntFloat
```

<a id="sym-1236707"></a>

## FCallable::operator ()

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 455 · function

```
EVisitType FCallable::operator ()(int,int)
```

AST · строки 455–455

```
455 Возвращает EVisitType::IntInt
```

<a id="sym-1236708"></a>

## FCallable::operator ()

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 456 · function

```
EVisitType FCallable::operator ()(int,const FString &)
```

AST · строки 456–456

```
456 Возвращает EVisitType::IntStr
```

<a id="sym-1236709"></a>

## FCallable::operator ()

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 457 · function

```
EVisitType FCallable::operator ()(float,int)
```

AST · строки 457–457

```
457 Возвращает EVisitType::FloatInt
```

<a id="sym-1236710"></a>

## FCallable::operator ()

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 458 · function

```
EVisitType FCallable::operator ()(float,float)
```

AST · строки 458–458

```
458 Возвращает EVisitType::FloatFloat
```

<a id="sym-1236711"></a>

## FCallable::operator ()

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 459 · function

```
EVisitType FCallable::operator ()(float,const FString &)
```

AST · строки 459–459

```
459 Возвращает EVisitType::FloatStr
```

<a id="sym-1236712"></a>

## FCallable::operator ()

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 460 · function

```
EVisitType FCallable::operator ()(const FString &,int)
```

AST · строки 460–460

```
460 Возвращает EVisitType::StrInt
```

<a id="sym-1236713"></a>

## FCallable::operator ()

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 461 · function

```
EVisitType FCallable::operator ()(const FString &,float)
```

AST · строки 461–461

```
461 Возвращает EVisitType::StrFloat
```

<a id="sym-1236714"></a>

## FCallable::operator ()

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 462 · function

```
EVisitType FCallable::operator ()(const FString &,const FString &)
```

AST · строки 462–462

```
462 Возвращает EVisitType::StrStr
```

<a id="sym-1236715"></a>

## CHECK_VISIT

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 470 · prototype

```
CHECK_VISIT(Int,Int)
```

[Одноимённые определения макроса](macros.md#macro-183)

<a id="sym-1236716"></a>

## CHECK_VISIT

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 471 · prototype

```
CHECK_VISIT(Int,Float)
```

[Одноимённые определения макроса](macros.md#macro-183)

<a id="sym-1236717"></a>

## CHECK_VISIT

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 472 · prototype

```
CHECK_VISIT(Int,Str)
```

[Одноимённые определения макроса](macros.md#macro-183)

<a id="sym-1236718"></a>

## CHECK_VISIT

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 473 · prototype

```
CHECK_VISIT(Float,Int)
```

[Одноимённые определения макроса](macros.md#macro-183)

<a id="sym-1236719"></a>

## CHECK_VISIT

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 474 · prototype

```
CHECK_VISIT(Float,Float)
```

[Одноимённые определения макроса](macros.md#macro-183)

<a id="sym-1236720"></a>

## CHECK_VISIT

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 475 · prototype

```
CHECK_VISIT(Float,Str)
```

[Одноимённые определения макроса](macros.md#macro-183)

<a id="sym-1236721"></a>

## CHECK_VISIT

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 476 · prototype

```
CHECK_VISIT(Str,Int)
```

[Одноимённые определения макроса](macros.md#macro-183)

<a id="sym-1236722"></a>

## CHECK_VISIT

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 477 · prototype

```
CHECK_VISIT(Str,Float)
```

[Одноимённые определения макроса](macros.md#macro-183)

<a id="sym-1236723"></a>

## CHECK_VISIT

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 478 · prototype

```
CHECK_VISIT(Str,Str)
```

[Одноимённые определения макроса](macros.md#macro-183)

<a id="sym-1236724"></a>

## FAnonVisitor::operator ()

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 493 · function

```
void FAnonVisitor::operator ()(FAnonOne &&)
```

AST · строки 493–495

```
494 Пустое тело функции.
```

<a id="sym-1236725"></a>

## FAnonVisitor::operator ()

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 497 · function

```
void FAnonVisitor::operator ()(FAnonTwo &&)
```

AST · строки 497–499

```
498 Пустое тело функции.
```

<a id="sym-1236726"></a>

## Visit

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 503 · prototype

```
Visit(FAnonVisitor{},MoveTemp (MoveThisVariant))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 288](symbols-1228.md#sym-1227403)

<a id="sym-1236727"></a>

## Writer

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 512 · prototype

```
FMemoryWriter Writer(Data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236728"></a>

## Reader

Source/Runtime/Core/Tests/Misc/TVariantTest.cpp, строка 523 · prototype

```
FMemoryReader Reader(Data)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 592](symbols-1200.md#sym-1199798)

<a id="sym-1236729"></a>

## __anon6b2e66280102

Source/Runtime/Core/Tests/Misc/TimecodeTest.cpp, строка 48 · function

```
__anon6b2e66280102(const FFrameRate FrameRate)
```

Лямбда AST · строки 48–229

```
47 Захват лямбды — []
49 Объявляет — const bool bIsDropFrame = FTimecode::IsDropFormatTimecodeSupported(FrameRate);
50 Объявляет — int32 NumberOfErrors = 0;
51 Объявляет — FTimecode PreviousTimecodeValue;
53 Объявляет — const int64 StartIndex = 0;
54 Цикл — for (int64 FrameIndex = StartIndex; FrameIndex <= MAX_int32; ++FrameIndex)
56   Объявляет — const FFrameNumber FrameNumber = static_cast<int32>(FrameIndex);
57   Объявляет — const FTimecode TimecodeValue = FTimecode::FromFrameNumber(FrameNumber, FrameRate, bIsDropFrame);
58   Объявляет — bool bDoTest = true;
61   Если (bDoTest)
63     Объявляет — const FFrameNumber ExpectedFrameNumber = TimecodeValue.ToFrameNumber(FrameRate);
64     Если (FrameNumber != ExpectedFrameNumber)
66       Вызывает FAIL_CHECK(FString::Printf(TEXT("Timecode '%s' didn't convert properly from FrameNumber '%d' for FrameRate '%s'.") , *TimecodeValue.ToString() , FrameNumber.Value , *FrameRate.ToPrettyText().ToString() ))
71       Записывает в bDoTest значение false
72       Операция — ++NumberOfErrors
77   Если (bDoTest)
79     Объявляет — const FTimespan TimespanFromTimecode = TimecodeValue.ToTimespan(FrameRate);
80     Объявляет — const FTimecode TimecodeFromTimespanWithRollover = FTimecode::FromTimespan(TimespanFromTimecode, FrameRate, bIsDropFrame, true);
81     Объявляет — const FTimecode TimecodeFromTimespanWithoutRollover = FTimecode::FromTimespan(TimespanFromTimecode, FrameRate, bIsDropFrame, false);
83     Если (TimecodeFromTimespanWithoutRollover != TimecodeValue)
85       Вызывает FAIL_CHECK(FString::Printf(TEXT("Timecode '%s' didn't convert properly from Timespan '%f' with rollover for frame rate '%s'.") , *TimecodeValue.ToString() , TimespanFromTimecode.GetTotalSeconds() , *FrameRate.ToPrettyText().ToString() ))
90       Записывает в bDoTest значение false
91       Операция — ++NumberOfErrors
93     Иначе
93       Если (TimecodeFromTimespanWithoutRollover.Minutes != TimecodeValue.Minutes || TimecodeFromTimespanWithoutRollover.Seconds != TimecodeValue.Seconds || TimecodeFromTimespanWithoutRollover.Frames != TimecodeValue.Frames)
95         Вызывает FAIL_CHECK(FString::Printf(TEXT("Timecode '%s' didn't convert properly from Timespan '%f' without rollover for frame rate '%s'.") , *TimecodeValue.ToString() , TimespanFromTimecode.GetTotalSeconds() , *FrameRate.ToPrettyText().ToString() ))
100         Записывает в bDoTest значение false
101         Операция — ++NumberOfErrors
103       Иначе
103         Если (!bIsDropFrame)
108           Объявляет — const int32 TotalSeconds = FMath::FloorToInt32((double)FrameIndex * FrameRate.AsInterval());
109           Объявляет — const int32 FrameHours = (TotalSeconds / (60 * 60));
110           Объявляет — const int32 FrameMinutes = ((TotalSeconds % (60 * 60)) / 60);
111           Объявляет — const int32 FrameSeconds = ((TotalSeconds % (60 * 60)) % 60);
112           Объявляет — const bool bHoursAreValid = (FrameHours % 24) == TimespanFromTimecode.GetHours() && (FrameHours / 24) == TimespanFromTimecode.GetDays();
113           Объявляет — const bool bMinutesAreValid = FrameMinutes == TimespanFromTimecode.GetMinutes();
114           Объявляет — const bool bSecondsAreValid = FrameSeconds == TimespanFromTimecode.GetSeconds();
115           Если (!bHoursAreValid || !bMinutesAreValid || !bSecondsAreValid)
117             Вызывает FAIL_CHECK(FString::Printf(TEXT("Timecode hours/minutes/seconds doesn't matches with Timespan '%s' from frame rate '%s'.") , *TimespanFromTimecode.ToString() , *FrameRate.ToPrettyText().ToString() ))
121             Записывает в bDoTest значение false
122             Операция — ++NumberOfErrors
128   Объявляет — bool bIsPreviousTimecodeValid = FrameIndex != StartIndex;
129   Если (bDoTest && bIsPreviousTimecodeValid)
131     Объявляет — bool bWrongFrame = PreviousTimecodeValue.Frames + 1 != TimecodeValue.Frames && TimecodeValue.Frames != 0;
133     Объявляет — const bool bWrongSeconds = PreviousTimecodeValue.Seconds != TimecodeValue.Seconds && PreviousTimecodeValue.Seconds + 1 != TimecodeValue.Seconds && TimecodeValue.Seconds != 0;
136     Объявляет — const bool bWrongMinutes = PreviousTimecodeValue.Minutes != TimecodeValue.Minutes && PreviousTimecodeValue.Minutes + 1 != TimecodeValue.Minutes && TimecodeValue.Minutes != 0;
140     Если (bWrongFrame && bIsDropFrame)
143       Объявляет — const int32 NumberOfFramesInSecond = FMath::CeilToInt((float)FrameRate.AsDecimal());
144       Объявляет — const int32 NumberOfTimecodesToDrop = NumberOfFramesInSecond <= 30 ? 2 : 4;
145       Записывает в bWrongFrame значение !(TimecodeValue.Frames == NumberOfTimecodesToDrop && PreviousTimecodeValue.Minutes + 1 == TimecodeValue.Minutes && TimecodeValue.Minutes % 10 != 0)
148     Если (bWrongFrame || bWrongSeconds || bWrongMinutes)
150       Вызывает FAIL_CHECK(FString::Printf(TEXT("Timecode '%s' is not a continuity of the previous timecode '%s' from frame rate '%s'.") , *TimecodeValue.ToString() , *PreviousTimecodeValue.ToString() , *FrameRate.ToPrettyText().ToString() ))
155       Записывает в bDoTest значение false
156       Операция — ++NumberOfErrors
161   Если (bDoTest)
163     Объявляет — const FFrameRate EquivalentFrameRate = FFrameRate(FrameRate.Numerator * 3, FrameRate.Denominator * 3);
164     Объявляет — const FTimecode EquivalentTimecodeValue = FTimecode::FromFrameNumber(FrameNumber, EquivalentFrameRate, bIsDropFrame);
165     Если (TimecodeValue != EquivalentTimecodeValue)
167       Вызывает FAIL_CHECK(FString::Printf(TEXT("Timecode '%s' didn't convert properly from FrameNumber '%d' when the frame rate is tripled.") , *TimecodeValue.ToString() , FrameNumber.Value ))
171       Записывает в bDoTest значение false
172       Операция — ++NumberOfErrors
177   Если (NumberOfErrors > 10)
179     Вызывает WARN(FString::Printf(TEXT("Skip test for frame rate '%s'. Other errors may exists.") , *FrameRate.ToPrettyText().ToString() ))
182     Выходит из ближайшего цикла или switch — break;
185   Записывает в PreviousTimecodeValue значение TimecodeValue
188   Если (TimecodeValue.Hours >= 40)
190     Выходит из ближайшего цикла или switch — break;
195 Если (NumberOfErrors == 0)
197   Объявляет — const FTimespan CurrentTimespan = FTimespan(11694029893428);
198   Объявляет — const double CurrentSeconds = 1169402.9893428;
200   Объявляет — const FTimecode FromTimespanTimecodeValueWithRollover = FTimecode::FromTimespan(CurrentTimespan, FrameRate, bIsDropFrame, true);
201   Объявляет — const FTimecode FromTimespanTimecodeValueWithoutRollover = FTimecode::FromTimespan(CurrentTimespan, FrameRate, bIsDropFrame, false);
202   Объявляет — const FTimecode FromSecondsTimecodeValueWithRollover = FTimecode(CurrentSeconds, FrameRate, bIsDropFrame, true);
203   Объявляет — const FTimecode FromSecondsTimecodeValueWithoutRollover = FTimecode(CurrentSeconds, FrameRate, bIsDropFrame, false);
205   Если (FromTimespanTimecodeValueWithRollover != FromSecondsTimecodeValueWithRollover)
207     Вызывает FAIL_CHECK(FString::Printf(TEXT("The timecode '%s' do not match timecode '%s' when converted from the computer clock's time and the frame rate is '%s'") , *FromTimespanTimecodeValueWithRollover.ToString() , *FromSecondsTimecodeValueWithRollover.ToString() , *FrameRate.ToPrettyText().ToString() ))
212     Операция — ++NumberOfErrors
214   Иначе
214     Если (FromTimespanTimecodeValueWithoutRollover != FromSecondsTimecodeValueWithoutRollover)
216       Вызывает FAIL_CHECK(FString::Printf(TEXT("The timecode '%s' do not match timecode '%s' when converted from the computer clock's time and the frame rate is '%s'") , *FromTimespanTimecodeValueWithoutRollover.ToString() , *FromSecondsTimecodeValueWithoutRollover.ToString() , *FrameRate.ToPrettyText().ToString() ))
221       Операция — ++NumberOfErrors
226 Вызывает INFO(FString::Printf(TEXT("Timecode test was completed with frame rate '%s'"), *FrameRate.ToPrettyText().ToString()))
228 Возвращает NumberOfErrors == 0
```

<a id="sym-1236730"></a>

## __anon6b2e66280202

Source/Runtime/Core/Tests/Misc/TimecodeTest.cpp, строка 235 · function

```
__anon6b2e66280202()
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [FrameRate, &ConversionWithFrameRateTest]
235 Возвращает ConversionWithFrameRateTest(FrameRate)
```

<a id="sym-1236731"></a>

## Wait

Source/Runtime/Core/Tests/Misc/TimecodeTest.cpp, строка 241 · prototype

```
Future. Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 594](symbols-1200.md#sym-1199798)

<a id="sym-1236732"></a>

## REQUIRE

Source/Runtime/Core/Tests/Misc/TimecodeTest.cpp, строка 245 · prototype

```
REQUIRE(bSuccessfully)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 92](symbols-1236.md#sym-1235428) · [строка 353](symbols-1237.md#sym-1236106) · [строка 47](symbols-1237.md#sym-1236319) · [строка 518](symbols-1237.md#sym-1236498)

<a id="sym-1236733"></a>

## UE::TimecodeParserTest::Private::MakeTimecodeNoCheck

Source/Runtime/Core/Tests/Misc/TimecodeTest.cpp, строка 254 · function

```
FTimecode UE::TimecodeParserTest::Private::MakeTimecodeNoCheck(int32 InHours,int32 InMinutes,int32 InSeconds,int32 InFrames,float InSubframe,bool bInDropFrame)
```

AST · строки 254–264

```
256 Объявляет — FTimecode Timecode;
257 Записывает в Timecode.Hours значение InHours
258 Записывает в Timecode.Minutes значение InMinutes
259 Записывает в Timecode.Seconds значение InSeconds
260 Записывает в Timecode.Frames значение InFrames
261 Записывает в Timecode.Subframe значение InSubframe
262 Записывает в Timecode.bDropFrameFormat значение bInDropFrame
263 Возвращает Timecode
```

<a id="sym-1236734"></a>

## UE::TimecodeParserTest::Private::TimecodeToString

Source/Runtime/Core/Tests/Misc/TimecodeTest.cpp, строка 270 · function

```
FString UE::TimecodeParserTest::Private::TimecodeToString(const FTimecode & InTimecode)
```

AST · строки 270–295

```
272 Объявляет — const bool bHasNegativeComponent = InTimecode.Hours < 0 || InTimecode.Minutes < 0 || InTimecode.Seconds < 0 || InTimecode.Frames < 0 || InTimecode.Subframe < 0.0;
273 Объявляет — const TCHAR* SignText = bHasNegativeComponent ? TEXT("- ") : TEXT("");
275 Объявляет — TStringBuilder<64> Builder;
276 Вызывает Builder.Appendf(TEXT("%s%02d:%02d:%02d%c%02d"), SignText, FMath::Abs(InTimecode.Hours), FMath::Abs(InTimecode.Minutes), FMath::Abs(InTimecode.Seconds), InTimecode.bDropFrameFormat ? TEXT(';') : TEXT(':'), FMath::Abs(InTimecode.Frames))
279 Если (InTimecode.Subframe != 0.0f)
282   Объявляет — TStringBuilder<32> SubFrameBuilder;
283   Вызывает SubFrameBuilder.Appendf(TEXT("%02d"), FMath::Clamp(static_cast<int32>(1000000 * FMath::Abs(InTimecode.Subframe)),0,999999))
286   Объявляет — const FStringView SubFrameValue = SubFrameBuilder.ToView();
287   Объявляет — int NumDigits = SubFrameValue.Len();
288   Цикл с условием — while (NumDigits > 2 && SubFrameValue[NumDigits - 1] == TEXT('0'))
290     Операция — NumDigits--
292   Вызывает Builder.Appendf(TEXT(".%.*s"), NumDigits, SubFrameValue.GetData())
294 Возвращает FString(Builder)
```

<a id="sym-1236735"></a>

## UE::TimecodeParserTest::Private::IsSame

Source/Runtime/Core/Tests/Misc/TimecodeTest.cpp, строка 297 · function

```
bool UE::TimecodeParserTest::Private::IsSame(const FTimecode & InTimecode,const FTimecode & InOtherTimecode)
```

AST · строки 297–301

```
300 Возвращает InTimecode == InOtherTimecode && InTimecode.bDropFrameFormat == InOtherTimecode.bDropFrameFormat
```

<a id="sym-1236736"></a>

## __anon6b2e66280302

Source/Runtime/Core/Tests/Misc/TimecodeTest.cpp, строка 377 · function

```
__anon6b2e66280302(const TArray<FTimecodeParserTestEntry>& InTests, bool bInExpectedSuccess)
```

Лямбда AST · строки 377–413

```
376 Захват лямбды — []
378 Перебор — for (const FTimecodeParserTestEntry& Test : InTests)
380   Объявляет — TOptional<FTimecode> TimecodeOptional = FTimecode::ParseTimecode(*Test.TimecodeString);
381   Если (TimecodeOptional.IsSet())
383     Объявляет — const FTimecode& Timecode = TimecodeOptional.GetValue();
384     Если (bInExpectedSuccess)
386       Если (IsSame(Timecode, Test.ExpectedTimecode))
388         Вызывает INFO(FString::Printf(TEXT("Parsing '%s' to parsed timecode '%s' -> OK"), *Test.TimecodeString, *TimecodeToString(Timecode)))
390       Иначе
392         Вызывает FAIL_CHECK(FString::Printf(TEXT("Parsing '%s' (parsed timecode '%s') was different than expected: '%s'"), *Test.TimecodeString, *TimecodeToString(Timecode), *TimecodeToString(Test.ExpectedTimecode)))
396     Иначе
398       Вызывает FAIL_CHECK(FString::Printf(TEXT("Parsing '%s' was expected to failed, but it succeeded (parsed timecode '%s')"), *Test.TimecodeString, *TimecodeToString(Timecode)))
401   Иначе
403     Если (bInExpectedSuccess)
405       Вызывает FAIL_CHECK(FString::Printf(TEXT("Parsing '%s' failed, but was expected to succeed (Expected: '%s'."), *Test.TimecodeString, *TimecodeToString(Test.ExpectedTimecode)))
407     Иначе
409       Вызывает INFO(FString::Printf(TEXT("Parsing '%s' failed as expected."), *Test.TimecodeString))
```

<a id="sym-1236737"></a>

## ExecuteTimecodeTests

Source/Runtime/Core/Tests/Misc/TimecodeTest.cpp, строка 415 · prototype

```
ExecuteTimecodeTests(TimecodeParseSuccessTests,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236738"></a>

## ExecuteTimecodeTests

Source/Runtime/Core/Tests/Misc/TimecodeTest.cpp, строка 416 · prototype

```
ExecuteTimecodeTests(TimecodeParseFailureTests,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236739"></a>

## Buffer

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 18 · prototype

```
TTripleBuffer<int32> Buffer(NoInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236740"></a>

## SwapReadBuffers

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 30 · prototype

```
Buffer. SwapReadBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236741"></a>

## SwapWriteBuffers

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 34 · prototype

```
Buffer. SwapWriteBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236742"></a>

## SwapReadBuffers

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 38 · prototype

```
Buffer. SwapReadBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236743"></a>

## Buffer

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 47 · prototype

```
TTripleBuffer<int32> Buffer(Array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236744"></a>

## SwapReadBuffers

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 52 · prototype

```
Buffer. SwapReadBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236745"></a>

## SwapWriteBuffers

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 57 · prototype

```
Buffer. SwapWriteBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236746"></a>

## SwapReadBuffers

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 58 · prototype

```
Buffer. SwapReadBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236747"></a>

## SwapWriteBuffers

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 70 · prototype

```
Buffer. SwapWriteBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236748"></a>

## SwapReadBuffers

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 71 · prototype

```
Buffer. SwapReadBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236749"></a>

## SwapWriteBuffers

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 84 · prototype

```
Buffer. SwapWriteBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236750"></a>

## SwapReadBuffers

Source/Runtime/Core/Tests/Misc/TripleBufferTest.cpp, строка 97 · prototype

```
Buffer. SwapReadBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236751"></a>

## IFruit::~IFruit

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 23 · function

```
IFruit::~IFruit()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1236752"></a>

## IFruit::Name

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 24 · prototype

```
FString IFruit::Name()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1236753"></a>

## IBerry::~IBerry

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 29 · function

```
IBerry::~IBerry()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1236754"></a>

## FBanana::~FBanana

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 34 · function

```
FBanana::~FBanana()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1236755"></a>

## FBanana::Name

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 35 · function

```
FString FBanana::Name()
```

Возвращает результат TEXT с аргументами "Banana". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает TEXT("Banana")
```

<a id="sym-1236756"></a>

## FStrawberry::~FStrawberry

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 40 · function

```
FStrawberry::~FStrawberry()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1236757"></a>

## FStrawberry::Name

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 41 · function

```
FString FStrawberry::Name()
```

Возвращает результат TEXT с аргументами "Strawberry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TEXT("Strawberry")
```

<a id="sym-1236758"></a>

## ISmoothie::~ISmoothie

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 47 · function

```
ISmoothie::~ISmoothie()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1236759"></a>

## ISmoothie::GetBerry

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 48 · prototype

```
TSharedRef<IBerry,Mode> ISmoothie::GetBerry()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1236760"></a>

## ISmoothie::GetFruit

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 49 · prototype

```
TSharedRef<IFruit,Mode> ISmoothie::GetFruit()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1236761"></a>

## TSmoothie::TSmoothie

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 55 · function

```
TSmoothie::TSmoothie(TSharedRef<IFruit,Mode> InFruit,TSharedRef<IBerry,Mode> InBerry)
```

AST · строки 55–55

```
55 Инициализирует — : Berry(InBerry), Fruit(InFruit)
55 Пустое тело функции.
```

<a id="sym-1236762"></a>

## TSmoothie::~TSmoothie

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 56 · function

```
TSmoothie::~TSmoothie()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1236763"></a>

## TSmoothie::GetBerry

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 57 · function

```
TSharedRef<IBerry,Mode> TSmoothie::GetBerry()
```

AST · строки 57–57

```
57 Возвращает Berry
```

<a id="sym-1236764"></a>

## TSmoothie::GetFruit

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 58 · function

```
TSharedRef<IFruit,Mode> TSmoothie::GetFruit()
```

AST · строки 58–58

```
58 Возвращает Fruit
```

<a id="sym-1236765"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 71 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<IBerry>,FBerryFactoryDelegate)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IBerry>,FBerryFactoryDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1236766"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 72 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedRef<IFruit>,FFruitFactoryDelegate)
```

Явное объявление · строки 72–72

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<IFruit>,FFruitFactoryDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1236767"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 73 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<ISmoothie<>>,FSmoothieFactoryDelegate,TSharedRef<IFruit>,TSharedRef<IBerry>)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<ISmoothie<>>,FSmoothieFactoryDelegate,TSharedRef<IFruit>,TSharedRef<IBerry>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1236768"></a>

## Expose_TNameOf

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 76 · function

```
IBerry Expose_TNameOf(IFruit)
```

Границы Ctags · строки 76–248

```
87 Объявляет — TSharedRef<IFruit> Fruit = MakeShareable(new FBanana());
88 Объявляет — TSharedRef<IBerry> Berry = MakeShareable(new FStrawberry());
90 Объявляет — TTypeContainer<> Container;
92 Вызывает Container.RegisterInstance<IFruit>(Fruit)
93 Вызывает Container.RegisterInstance<IBerry>(Berry)
96 Объявляет — auto Instance = Container.GetInstance<IFruit>();
98 Вызывает CHECK_EQUALS(TEXT("Correct instance must be returned"), Instance, Fruit)
99 Вызывает CHECK_NOT_EQUALS(TEXT("Incorrect instance must not be returned"), Instance, StaticCastSharedRef<IFruit>(Berry))
104 Объявляет — TTypeContainer<> Container;
106 Вызывает Container.RegisterClass<IFruit, FBanana>(ETypeContainerScope::Instance)
107 Вызывает Container.RegisterClass<IBerry, FStrawberry>(ETypeContainerScope::Instance)
108 Вызывает Container.RegisterClass<ISmoothie<>, TSmoothie<>, IFruit, IBerry>(ETypeContainerScope::Instance)
111 Объявляет — auto Smoothie1 = Container.GetInstance<ISmoothie<>>();
112 Объявляет — auto Smoothie2 = Container.GetInstance<ISmoothie<>>();
114 Вызывает CHECK_NOT_EQUALS(TEXT("For per-instances classes, a unique instance must be returned each time"), Smoothie1, Smoothie2)
115 Вызывает CHECK_NOT_EQUALS(TEXT("For per-instances dependencies, a unique instance must be returned each time [1]"), Smoothie1->GetBerry(), Smoothie2->GetBerry())
116 Вызывает CHECK_NOT_EQUALS(TEXT("For per-instances dependencies, a unique instance must be returned each time [2]"), Smoothie1->GetFruit(), Smoothie2->GetFruit())
121 Объявляет — TTypeContainer<ESPMode::ThreadSafe> Container;
123 Вызывает Container.RegisterClass<IFruit, FBanana>(ETypeContainerScope::Thread)
124 Вызывает Container.RegisterClass<IBerry, FStrawberry>(ETypeContainerScope::Instance)
125 Вызывает Container.RegisterClass<ISmoothie<ESPMode::ThreadSafe>, TSmoothie<ESPMode::ThreadSafe>, IFruit, IBerry>(ETypeContainerScope::Thread)
128 Объявляет — TFunction<TTwoSmoothies<ESPMode::ThreadSafe>()> MakeSmoothies = [&]() { TTwoSmoothies<ESPMode::ThreadSafe> Smoothies; Smoothies.One = Container.GetInstance<ISmoothie<ESPMode::ThreadSafe>>(); Smoothies.Two = Container.GetInstance<ISmoothie<ESPMode::ThreadSafe>>(); return Smoothies; };
136 Объявляет — auto Smoothies1 = Async(EAsyncExecution::Thread, MakeSmoothies);
137 Объявляет — auto Smoothies2 = Async(EAsyncExecution::Thread, MakeSmoothies);
139 Объявляет — auto One1 = Smoothies1.Get().One;
140 Объявляет — auto Two1 = Smoothies1.Get().Two;
141 Объявляет — auto One2 = Smoothies2.Get().One;
142 Объявляет — auto Two2 = Smoothies2.Get().Two;
144 Вызывает CHECK_EQUALS(TEXT("For per-thread classes, the same instance must be returned from the same thread [1]"), One1, Two1)
145 Вызывает CHECK_EQUALS(TEXT("For per-thread classes, the same instance must be returned from the same thread [2]"), One2, Two2)
146 Вызывает CHECK_NOT_EQUALS(TEXT("For per-thread classes, different instances must be returned from different threads [1]"), One1, One2)
147 Вызывает CHECK_NOT_EQUALS(TEXT("For per-thread classes, different instances must be returned from different threads [2]"), Two1, Two2)
152 Объявляет — TTypeContainer<ESPMode::ThreadSafe> Container;
154 Вызывает Container.RegisterClass<IFruit, FBanana>(ETypeContainerScope::Thread)
155 Вызывает Container.RegisterClass<IBerry, FStrawberry>(ETypeContainerScope::Instance)
156 Вызывает Container.RegisterClass<ISmoothie<ESPMode::ThreadSafe>, TSmoothie<ESPMode::ThreadSafe>, IFruit, IBerry>(ETypeContainerScope::Process)
159 Объявляет — TFunction<TTwoSmoothies<ESPMode::ThreadSafe>()> MakeSmoothies = [&]() { TTwoSmoothies<ESPMode::ThreadSafe> Smoothies; Smoothies.One = Container.GetInstance<ISmoothie<ESPMode::ThreadSafe>>(); Smoothies.Two = Container.GetInstance<ISmoothie<ESPMode::ThreadSafe>>(); return Smoothies; };
167 Объявляет — auto Smoothies1 = Async(EAsyncExecution::Thread, MakeSmoothies);
168 Объявляет — auto Smoothies2 = Async(EAsyncExecution::Thread, MakeSmoothies);
170 Объявляет — auto One1 = Smoothies1.Get().One;
171 Объявляет — auto Two1 = Smoothies1.Get().Two;
172 Объявляет — auto One2 = Smoothies2.Get().One;
173 Объявляет — auto Two2 = Smoothies2.Get().Two;
175 Вызывает CHECK_EQUALS(TEXT("For per-process classes, the same instance must be returned from the same thread [1]"), One1, Two1)
176 Вызывает CHECK_EQUALS(TEXT("For per-process classes, the same instance must be returned from the same thread [2]"), One2, Two2)
177 Вызывает CHECK_EQUALS(TEXT("For per-process classes, the same instance must be returned from different threads [1]"), One1, One2)
178 Вызывает CHECK_EQUALS(TEXT("For per-process classes, the same instance must be returned from different threads [1]"), Two1, Two2)
183 Операция — struct FLocal { static TSharedRef<IBerry> MakeStrawberry() { return MakeShareable(new FStrawberry()); } static TSharedRef<ISmoothie<>> MakeSmoothie(TSharedRef<IFruit> Fruit, TSharedRef<IBerry> Berry) { return MakeShareable(new TSmoothie<>(Fruit, Berry)); } }
196 Объявляет — TTypeContainer<> Container;
198 Вызывает Container.RegisterFactory<IBerry>(&FLocal::MakeStrawberry)
199 Вызывает Container.RegisterFactory<IFruit>( []() -> TSharedRef<IFruit> { return MakeShareable(new FBanana()); } )
204 Вызывает Container.RegisterFactory<ISmoothie<>, IFruit, IBerry>(&FLocal::MakeSmoothie)
207 Объявляет — auto Berry = Container.GetInstance<IBerry>();
208 Объявляет — auto Fruit = Container.GetInstance<IFruit>();
209 Объявляет — auto Smoothie = Container.GetInstance<ISmoothie<>>();
214 Операция — struct FLocal { static TSharedRef<IBerry> MakeBerry() { return MakeShareable(new FStrawberry()); } static TSharedRef<IFruit> MakeFruit(bool Banana) { if (Banana) { return MakeShareable(new FBanana()); } return MakeShareable(new FStrawberry()); } static TSharedRef<ISmoothie<>> MakeSmoothie(TSharedRef<IFruit> Fruit, TSharedRef<IBerry> Berry) { return MakeShareable(new TSmoothie<>(Fruit, Berry)); } }
237 Объявляет — TTypeContainer<> Container;
239 Вызывает Container.RegisterDelegate<IBerry>(FBerryFactoryDelegate::CreateStatic(&FLocal::MakeBerry))
240 Вызывает Container.RegisterDelegate<IFruit>(FFruitFactoryDelegate::CreateStatic(&FLocal::MakeFruit, true))
241 Вызывает Container.RegisterDelegate<ISmoothie<>, FSmoothieFactoryDelegate, IFruit, IBerry>(FSmoothieFactoryDelegate::CreateStatic(&FLocal::MakeSmoothie))
244 Объявляет — auto Fruit = Container.GetInstance<IFruit>();
245 Объявляет — auto Smoothie = Container.GetInstance<ISmoothie<>>();
```

<a id="sym-1236769"></a>

## Expose_TNameOf::__anon04b258430102

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 129 · function

```
Expose_TNameOf::__anon04b258430102()
```

Лямбда AST · строки 129–134

```
128 Захват лямбды — [&]
130 Объявляет — TTwoSmoothies<ESPMode::ThreadSafe> Smoothies;
131 Записывает в Smoothies.One значение Container.GetInstance<ISmoothie<ESPMode::ThreadSafe>>()
132 Записывает в Smoothies.Two значение Container.GetInstance<ISmoothie<ESPMode::ThreadSafe>>()
133 Возвращает Smoothies
```

<a id="sym-1236770"></a>

## Expose_TNameOf::__anon04b258430202

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 160 · function

```
Expose_TNameOf::__anon04b258430202()
```

Лямбда AST · строки 160–165

```
159 Захват лямбды — [&]
161 Объявляет — TTwoSmoothies<ESPMode::ThreadSafe> Smoothies;
162 Записывает в Smoothies.One значение Container.GetInstance<ISmoothie<ESPMode::ThreadSafe>>()
163 Записывает в Smoothies.Two значение Container.GetInstance<ISmoothie<ESPMode::ThreadSafe>>()
164 Возвращает Smoothies
```

<a id="sym-1236771"></a>

## Expose_TNameOf::FLocal::MakeStrawberry

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 185 · function

```
TSharedRef<IBerry> Expose_TNameOf::FLocal::MakeStrawberry()
```

AST · строки 185–188

```
187 Возвращает MakeShareable(new FStrawberry())
```

<a id="sym-1236772"></a>

## Expose_TNameOf::FLocal::MakeSmoothie

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 190 · function

```
TSharedRef<ISmoothie<>> Expose_TNameOf::FLocal::MakeSmoothie(TSharedRef<IFruit> Fruit,TSharedRef<IBerry> Berry)
```

AST · строки 190–193

```
192 Возвращает MakeShareable(new TSmoothie<>(Fruit, Berry))
```

<a id="sym-1236773"></a>

## Expose_TNameOf::__anon04b258430302

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 200 · function

```
TSharedRef<IFruit> Expose_TNameOf::__anon04b258430302()
```

Лямбда AST · строки 200–202

```
200 Захват лямбды — []
201 Возвращает MakeShareable(new FBanana())
```

<a id="sym-1236774"></a>

## Expose_TNameOf::FLocal::MakeBerry

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 216 · function

```
TSharedRef<IBerry> Expose_TNameOf::FLocal::MakeBerry()
```

AST · строки 216–219

```
218 Возвращает MakeShareable(new FStrawberry())
```

<a id="sym-1236775"></a>

## Expose_TNameOf::FLocal::MakeFruit

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 221 · function

```
TSharedRef<IFruit> Expose_TNameOf::FLocal::MakeFruit(bool Banana)
```

AST · строки 221–229

```
223 Если (Banana)
225   Возвращает MakeShareable(new FBanana())
228 Возвращает MakeShareable(new FStrawberry())
```

<a id="sym-1236776"></a>

## Expose_TNameOf::FLocal::MakeSmoothie

Source/Runtime/Core/Tests/Misc/TypeContainerTest.cpp, строка 231 · function

```
TSharedRef<ISmoothie<>> Expose_TNameOf::FLocal::MakeSmoothie(TSharedRef<IFruit> Fruit,TSharedRef<IBerry> Berry)
```

AST · строки 231–234

```
233 Возвращает MakeShareable(new TSmoothie<>(Fruit, Berry))
```

<a id="sym-1236777"></a>

## UE::Core::Private::FScopedConfigFile::FScopedConfigFile

Source/Runtime/Core/Tests/Misc/URLRequestFilterTest.cpp, строка 23 · function

```
UE::Core::Private::FScopedConfigFile::FScopedConfigFile(const TCHAR * BaseName,const FString & Contents)
```

AST · строки 23–40

```
25 Записывает в Filename значение GConfig->GetConfigFilename(BaseName)
26 Объявляет — FConfigFile* Existingfile = GConfig->FindConfigFile(Filename);
29 Если (Existingfile != nullptr)
31   Записывает в bWasAdded значение false
33 Иначе
35   Объявляет — FConfigFile TestConfigFile;
36   Вызывает TestConfigFile.CombineFromBuffer(Contents, Filename)
37   Вызывает GConfig->Add(Filename, TestConfigFile)
38   Записывает в bWasAdded значение true
```

<a id="sym-1236778"></a>

## UE::Core::Private::FScopedConfigFile::~FScopedConfigFile

Source/Runtime/Core/Tests/Misc/URLRequestFilterTest.cpp, строка 42 · function

```
UE::Core::Private::FScopedConfigFile::~FScopedConfigFile()
```

AST · строки 42–48

```
44 Если (bWasAdded)
46   Вызывает GConfig->Remove(Filename)
```

<a id="sym-1236779"></a>

## UE::Core::Private::FScopedConfigFile::FScopedConfigFile

Source/Runtime/Core/Tests/Misc/URLRequestFilterTest.cpp, строка 51 · prototype

```
UE::Core::Private::FScopedConfigFile::FScopedConfigFile(const FScopedConfigFile &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1236780"></a>

## UE::Core::Private::FScopedConfigFile::FScopedConfigFile

Source/Runtime/Core/Tests/Misc/URLRequestFilterTest.cpp, строка 52 · prototype

```
UE::Core::Private::FScopedConfigFile::FScopedConfigFile(FScopedConfigFile &&)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1236781"></a>

## UE::Core::Private::FScopedConfigFile::operator ==

Source/Runtime/Core/Tests/Misc/URLRequestFilterTest.cpp, строка 54 · prototype

```
FScopedConfigFile & UE::Core::Private::FScopedConfigFile::operator ==(const FScopedConfigFile &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236782"></a>

## UE::Core::Private::FScopedConfigFile::operator ==

Source/Runtime/Core/Tests/Misc/URLRequestFilterTest.cpp, строка 55 · prototype

```
FScopedConfigFile & UE::Core::Private::FScopedConfigFile::operator ==(FScopedConfigFile &&)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1236783"></a>

## UE::Core::Private::FScopedConfigFile::GetFilename

Source/Runtime/Core/Tests/Misc/URLRequestFilterTest.cpp, строка 57 · function

```
FString UE::Core::Private::FScopedConfigFile::GetFilename() const
```

AST · строки 57–57

```
57 Возвращает Filename
```

<a id="sym-1236784"></a>

## UE::Core::Private::FScopedConfigFile::WasAdded

Source/Runtime/Core/Tests/Misc/URLRequestFilterTest.cpp, строка 58 · function

```
bool UE::Core::Private::FScopedConfigFile::WasAdded() const
```

AST · строки 58–58

```
58 Возвращает bWasAdded
```

<a id="sym-1236785"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Tests/Misc/WarnFilterScopeTest.cpp, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTesting,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1236786"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Tests/Misc/WarnFilterScopeTest.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogTesting)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1236787"></a>

## __anon00da30b60102

Source/Runtime/Core/Tests/Misc/WarnFilterScopeTest.cpp, строка 16 · function

```
__anon00da30b60102(const TCHAR* Message, ELogVerbosity::Type Verbosity, const FName& Category)
```

Лямбда AST · строки 16–19

```
15 Захват лямбды — [&bFiltered]
17 Записывает в bFiltered значение FCString::Strcmp(Message, TEXT("Test Message")) == 0 && Verbosity == ELogVerbosity::Type::Warning && Category == TEXT("LogTesting")
18 Возвращает bFiltered
```

<a id="sym-1236788"></a>

## CHECK

Source/Runtime/Core/Tests/Misc/WarnFilterScopeTest.cpp, строка 21 · prototype

```
CHECK(bFiltered)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236789"></a>

## UE::TasksTests::TestWait

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 36 · function

```
void UE::TasksTests::TestWait(FTask & Task)
```

AST · строки 36–42

```
38 Цикл с условием — while (!Task.IsCompleted())
40   Вызывает FPlatformProcess::Yield()
```

<a id="sym-1236790"></a>

## UE::TasksTests::TestWait

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 44 · function

```
void UE::TasksTests::TestWait(FGraphEventRef & GraphEvent)
```

AST · строки 44–50

```
46 Цикл с условием — while (!GraphEvent->IsComplete())
48   Вызывает FPlatformProcess::Yield()
```

<a id="sym-1236791"></a>

## UE::TasksTests::FDataRace::operator ==

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 59 · function

```
bool UE::TasksTests::FDataRace::operator ==(const FDataRace & Other) const
```

AST · строки 59–64

```
61 Возвращает Address == Other.Address && ((FirstThreadName == Other.FirstThreadName && SecondThreadName == Other.SecondThreadName) || (SecondThreadName == Other.FirstThreadName && FirstThreadName == Other.SecondThreadName))
```

<a id="sym-1236792"></a>

## UE::TasksTests::FRaceCollectorBase::IsEmpty

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 70 · function

```
bool UE::TasksTests::FRaceCollectorBase::IsEmpty()
```

Возвращает результат Races.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Races.IsEmpty()
```

<a id="sym-1236793"></a>

## UE::TasksTests::FRaceCollectorBase::Reset

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 75 · function

```
void UE::TasksTests::FRaceCollectorBase::Reset()
```

Передаёт управление Races.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает Races.Reset()
```

<a id="sym-1236794"></a>

## UE::TasksTests::FRaceCollectorBase::Contains

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 80 · function

```
bool UE::TasksTests::FRaceCollectorBase::Contains(void * RaceAddress)
```

AST · строки 80–90

```
82 Перебор — for (auto& Race : Races)
84   Если (Race.Address == RaceAddress)
86     Возвращает true
89 Возвращает false
```

<a id="sym-1236795"></a>

## UE::TasksTests::FRaceCollectorBase::Contains

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 92 · function

```
bool UE::TasksTests::FRaceCollectorBase::Contains(void * RaceAddress,const FString & FirstTaskName,const FString & SecondTaskName)
```

AST · строки 92–101

```
94 Объявляет — FDataRace Check{ RaceAddress, FirstTaskName, SecondTaskName };
95 Перебор — for (auto& Race : Races)
97   Если (Race == Check)
98     Возвращает true
100 Возвращает false
```

<a id="sym-1236796"></a>

## UE::TasksTests::FRaceCollectorBase::NumRacesForAddress

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 103 · function

```
uint32 UE::TasksTests::FRaceCollectorBase::NumRacesForAddress(void * RaceAddress)
```

AST · строки 103–114

```
105 Объявляет — uint32 Num = 0;
106 Перебор — for (auto& Race : Races)
108   Если (Race.Address == RaceAddress)
110     Операция — Num++
113 Возвращает Num
```

<a id="sym-1236797"></a>

## UE::TasksTests::FThreadRaceCollector::FThreadRaceCollector

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 123 · function

```
UE::TasksTests::FThreadRaceCollector::FThreadRaceCollector()
```

Передаёт управление SetRaceCallbackFn с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает SetRaceCallbackFn(*this)
```

<a id="sym-1236798"></a>

## UE::TasksTests::FThreadRaceCollector::~FThreadRaceCollector

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 128 · function

```
UE::TasksTests::FThreadRaceCollector::~FThreadRaceCollector()
```

Передаёт управление ResetRaceCallbackFn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает ResetRaceCallbackFn()
```

<a id="sym-1236799"></a>

## UE::TasksTests::FThreadRaceCollector::operator ()

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 133 · function

```
void UE::TasksTests::FThreadRaceCollector::operator ()(uint64 RaceAddress,uint32 FirstThreadId,uint32 SecondThreadId,const FFullLocation & FirstLocation,const FFullLocation & SecondLocation)
```

AST · строки 133–137

```
135 Объявляет — UE::TUniqueLock Lock(RaceLock);
136 Вызывает Races.Add(FDataRace{ (void*)RaceAddress, FString::Printf(TEXT("%d"), FirstThreadId), FString::Printf(TEXT("%d"), SecondThreadId), FirstLocation, SecondLocation })
```

<a id="sym-1236800"></a>

## UE::TasksTests::Test

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 140 · prototype

```
void UE::TasksTests::Test()
```

[Разбор связанной реализации](symbols-1237.md#sym-1236942)

<a id="sym-1236801"></a>

## UE::TasksTests::TestLockFree

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 141 · prototype

```
void UE::TasksTests::TestLockFree(int32 OuterIters=3)
```

[Разбор связанной реализации](symbols-1237.md#sym-1236943)

<a id="sym-1236802"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 145 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236803"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 147 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236804"></a>

## UE::TasksTests::Reset

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 152 · prototype

```
Collector. UE::TasksTests::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236805"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 153 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236806"></a>

## UE::TasksTests::__anon79ab13f30102

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 158 · function

```
UE::TasksTests::__anon79ab13f30102
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — [&]
159 Записывает в x значение 1
160 Записывает в y значение 1
```

<a id="sym-1236807"></a>

## UE::TasksTests::Add

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 165 · prototype

```
Prereqs. UE::TasksTests::Add(LegacyTask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236808"></a>

## UE::TasksTests::__anon79ab13f30202

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 167 · function

```
UE::TasksTests::__anon79ab13f30202
```

Лямбда AST · строки 167–170

```
166 Захват лямбды — [&]
168 Записывает в x значение 2
169 Записывает в y значение 2
```

<a id="sym-1236809"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 175 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236810"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 184 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236811"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 186 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236812"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 190 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236813"></a>

## UE::TasksTests::__anon79ab13f30302

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 194 · function

```
UE::TasksTests::__anon79ab13f30302()
```

Лямбда AST · строки 194–198

```
194 Захват лямбды — [&]
195 Записывает в x значение 1
196 Записывает в y значение 1
197 Записывает в z значение 1
```

<a id="sym-1236814"></a>

## UE::TasksTests::__anon79ab13f30402

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 202 · function

```
UE::TasksTests::__anon79ab13f30402()
```

Лямбда AST · строки 202–205

```
202 Захват лямбды — [&]
203 Записывает в w значение 3
204 Записывает в z значение 3
```

<a id="sym-1236815"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 209 · prototype

```
t1. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236816"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 210 · prototype

```
t2. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236817"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 214 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236818"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 224 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236819"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 226 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236820"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 229 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236821"></a>

## UE::TasksTests::__anon79ab13f30502

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 233 · function

```
UE::TasksTests::__anon79ab13f30502()
```

Лямбда AST · строки 233–241

```
233 Захват лямбды — [&]
234 Записывает в x значение 10
236 Объявляет — int expected = 0;
237 Если (!sync.compare_exchange_strong(expected, 1))
239   Записывает в result значение y
```

<a id="sym-1236822"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 251 · prototype

```
t1. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236823"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 253 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236824"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 262 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236825"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 264 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236826"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 268 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236827"></a>

## UE::TasksTests::ToggleGlobalDetailedLog

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 276 · prototype

```
UE::TasksTests::ToggleGlobalDetailedLog(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236828"></a>

## UE::TasksTests::__anon79ab13f30602

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 278 · function

```
UE::TasksTests::__anon79ab13f30602()
```

Лямбда AST · строки 278–282

```
278 Захват лямбды — [&]
279 Записывает в x значение 10
280 Вызывает Event->Trigger()
281 Записывает в y значение 20
```

<a id="sym-1236829"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 288 · prototype

```
t1. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236830"></a>

## UE::TasksTests::ToggleFilterDetailedLogOnAddress

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 290 · prototype

```
UE::TasksTests::ToggleFilterDetailedLogOnAddress(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236831"></a>

## UE::TasksTests::ToggleGlobalDetailedLog

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 291 · prototype

```
UE::TasksTests::ToggleGlobalDetailedLog(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236832"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 293 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236833"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 297 · prototype

```
UE::TasksTests::CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236834"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 302 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236835"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 304 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236836"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 307 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236837"></a>

## UE::TasksTests::Reset

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 310 · prototype

```
Event. UE::TasksTests::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236838"></a>

## UE::TasksTests::__anon79ab13f30702

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 313 · function

```
UE::TasksTests::__anon79ab13f30702()
```

Лямбда AST · строки 313–317

```
313 Захват лямбды — [&]
314 Записывает в x значение 10
315 Вызывает Event.Notify()
316 Записывает в y значение 20
```

<a id="sym-1236839"></a>

## UE::TasksTests::Wait

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 319 · prototype

```
Event. UE::TasksTests::Wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 463](symbols-1238.md#sym-1237486) · [строка 670](symbols-1238.md#sym-1237530) · [строка 831](symbols-1238.md#sym-1237547) · [строка 1200](symbols-1238.md#sym-1237635)

<a id="sym-1236840"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 323 · prototype

```
t1. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236841"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 325 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236842"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 329 · prototype

```
UE::TasksTests::CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236843"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 334 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236844"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 336 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236845"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 340 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236846"></a>

## UE::TasksTests::__anon79ab13f30802

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 343 · function

```
UE::TasksTests::__anon79ab13f30802()
```

Лямбда AST · строки 343–346

```
343 Захват лямбды — [&]
344 Записывает в x значение 3
345 Записывает в y значение 3
```

<a id="sym-1236847"></a>

## UE::TasksTests::TestWait

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 348 · prototype

```
UE::TasksTests::TestWait(TaskA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236848"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 352 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236849"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 359 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236850"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 361 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236851"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 365 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236852"></a>

## UE::TasksTests::__anon79ab13f30902

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 369 · function

```
UE::TasksTests::__anon79ab13f30902
```

Лямбда AST · строки 369–372

```
368 Захват лямбды — [&]
370 Записывает в x значение 3
371 Записывает в y значение 3
```

<a id="sym-1236853"></a>

## UE::TasksTests::TestWait

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 376 · prototype

```
UE::TasksTests::TestWait(LegacyTask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236854"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 380 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236855"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 388 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236856"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 390 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236857"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 394 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236858"></a>

## UE::TasksTests::__anon79ab13f30a02

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 397 · function

```
UE::TasksTests::__anon79ab13f30a02()
```

Лямбда AST · строки 397–399

```
397 Захват лямбды — [&x]
398 Записывает в x значение 1
```

<a id="sym-1236859"></a>

## UE::TasksTests::Get

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 403 · prototype

```
FutureA. UE::TasksTests::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236860"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 405 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236861"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 412 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236862"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 414 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236863"></a>

## UE::TasksTests::__anon79ab13f30b02

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 420 · function

```
UE::TasksTests::__anon79ab13f30b02()
```

Лямбда AST · строки 420–425

```
420 Захват лямбды — [&x, &sync]
421 Вызывает ToggleRaceDetection(true)
422 Записывает в x значение 1
423 Вызывает sync.store(true)
424 Вызывает ToggleRaceDetection(false)
```

<a id="sym-1236864"></a>

## UE::TasksTests::Get

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 427 · prototype

```
FutureA. UE::TasksTests::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236865"></a>

## UE::TasksTests::__anon79ab13f30c02

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 429 · function

```
UE::TasksTests::__anon79ab13f30c02()
```

Лямбда AST · строки 429–436

```
429 Захват лямбды — [&x, &sync]
430 Вызывает ToggleRaceDetection(true)
431 Если (sync.load())
433   Записывает в x значение 2
435 Вызывает ToggleRaceDetection(false)
```

<a id="sym-1236866"></a>

## UE::TasksTests::Get

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 439 · prototype

```
FutureB. UE::TasksTests::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236867"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 446 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236868"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 448 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236869"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 452 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236870"></a>

## UE::TasksTests::__anon79ab13f30d02

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 455 · function

```
UE::TasksTests::__anon79ab13f30d02()
```

Лямбда AST · строки 455–457

```
455 Захват лямбды — [&x]
456 Записывает в x значение 1
```

<a id="sym-1236871"></a>

## UE::TasksTests::__anon79ab13f30e02

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 459 · function

```
UE::TasksTests::__anon79ab13f30e02()
```

Лямбда AST · строки 459–461

```
459 Захват лямбды — [&x]
460 Записывает в x значение 2
```

<a id="sym-1236872"></a>

## UE::TasksTests::Get

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 463 · prototype

```
FutureA. UE::TasksTests::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236873"></a>

## UE::TasksTests::Get

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 464 · prototype

```
FutureB. UE::TasksTests::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236874"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 466 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236875"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 473 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236876"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 475 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236877"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 477 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236878"></a>

## UE::TasksTests::__anon79ab13f30f02

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 484 · function

```
UE::TasksTests::__anon79ab13f30f02()
```

Лямбда AST · строки 484–486

```
484 Захват лямбды — [&Data]
485 Записывает в Data значение 0xAA
```

<a id="sym-1236879"></a>

## UE::TasksTests::__anon79ab13f31002

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 488 · function

```
UE::TasksTests::__anon79ab13f31002()
```

Лямбда AST · строки 488–490

```
488 Захват лямбды — [&Data]
489 Вызывает std::atomic_ref<uint32>(Data).store(0xBB, std::memory_order_relaxed)
```

<a id="sym-1236880"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 492 · prototype

```
WriterA. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236881"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 493 · prototype

```
WriterB. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236882"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 495 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236883"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 503 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236884"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 505 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236885"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 507 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236886"></a>

## UE::TasksTests::__anon79ab13f31102

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 518 · function

```
UE::TasksTests::__anon79ab13f31102()
```

Лямбда AST · строки 518–521

```
518 Захват лямбды — [&Data, &Flag]
519 Записывает в Data значение 42
520 Вызывает std::atomic_ref<bool>(Flag).store(true, std::memory_order_release)
```

<a id="sym-1236887"></a>

## UE::TasksTests::FPlatformProcess::Yield

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 525 · prototype

```
UE::TasksTests::FPlatformProcess::Yield()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236888"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 530 · prototype

```
Producer. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236889"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 532 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236890"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 540 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236891"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 542 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236892"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 544 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236893"></a>

## UE::TasksTests::__anon79ab13f31202

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 550 · function

```
UE::TasksTests::__anon79ab13f31202()
```

Лямбда AST · строки 550–552

```
550 Захват лямбды — [&Counter]
551 Записывает в Counter значение Counter + 1
```

<a id="sym-1236894"></a>

## UE::TasksTests::__anon79ab13f31302

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 554 · function

```
UE::TasksTests::__anon79ab13f31302()
```

Лямбда AST · строки 554–556

```
554 Захват лямбды — [&Counter]
555 Вызывает std::atomic_ref<int32>(Counter).fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1236895"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 558 · prototype

```
WriterA. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236896"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 559 · prototype

```
WriterB. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236897"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 561 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236898"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 569 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236899"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 571 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236900"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 573 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236901"></a>

## UE::TasksTests::__anon79ab13f31402

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 581 · function

```
UE::TasksTests::__anon79ab13f31402()
```

Лямбда AST · строки 581–583

```
581 Захват лямбды — [&x]
582 Вызывает std::atomic_ref<uint32>(x).store(1, std::memory_order_relaxed)
```

<a id="sym-1236902"></a>

## UE::TasksTests::__anon79ab13f31502

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 585 · function

```
UE::TasksTests::__anon79ab13f31502()
```

Лямбда AST · строки 585–587

```
585 Захват лямбды — [&x]
586 Вызывает std::atomic_ref<uint32>(x).store(2, std::memory_order_relaxed)
```

<a id="sym-1236903"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 589 · prototype

```
WriterA. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236904"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 590 · prototype

```
WriterB. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236905"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 592 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236906"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 600 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236907"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 602 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236908"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 606 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236909"></a>

## UE::TasksTests::FBase::Function

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 611 · function

```
void UE::TasksTests::FBase::Function()
```

AST · строки 611–611

```
611 Пустое тело функции.
```

<a id="sym-1236910"></a>

## UE::TasksTests::FBase::Done

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 612 · function

```
void UE::TasksTests::FBase::Done()
```

Передаёт управление Event.Notify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 612–612

```
612 Вызывает Event.Notify()
```

<a id="sym-1236911"></a>

## UE::TasksTests::FBase::~FBase

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 613 · function

```
UE::TasksTests::FBase::~FBase()
```

Передаёт управление Event.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 613–613

```
613 Вызывает Event.Wait()
```

<a id="sym-1236912"></a>

## UE::TasksTests::FDerived::Function

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 621 · function

```
void UE::TasksTests::FDerived::Function()
```

AST · строки 621–621

```
621 Пустое тело функции.
```

<a id="sym-1236913"></a>

## UE::TasksTests::FDerived::~FDerived

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 622 · function

```
UE::TasksTests::FDerived::~FDerived()
```

AST · строки 622–622

```
622 Пустое тело функции.
```

<a id="sym-1236914"></a>

## UE::TasksTests::__anon79ab13f31602

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 626 · function

```
UE::TasksTests::__anon79ab13f31602
```

Лямбда AST · строки 626–629

```
626 Захват лямбды — [Base]
627 Вызывает Base->Function()
628 Вызывает Base->Done()
```

<a id="sym-1236915"></a>

## UE::TasksTests::Get

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 635 · prototype

```
FutureA. UE::TasksTests::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236916"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 637 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236917"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 645 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236918"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 647 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236919"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 651 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236920"></a>

## UE::TasksTests::FBase::Function

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 656 · function

```
void UE::TasksTests::FBase::Function()
```

AST · строки 656–656

```
656 Пустое тело функции.
```

<a id="sym-1236921"></a>

## UE::TasksTests::FBase::Done

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 657 · function

```
void UE::TasksTests::FBase::Done()
```

Передаёт управление Event.Notify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 657–657

```
657 Вызывает Event.Notify()
```

<a id="sym-1236922"></a>

## UE::TasksTests::FBase::~FBase

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 658 · function

```
UE::TasksTests::FBase::~FBase()
```

Передаёт управление Event.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 658–658

```
658 Вызывает Event.Wait()
```

<a id="sym-1236923"></a>

## UE::TasksTests::__anon79ab13f31702

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 664 · function

```
UE::TasksTests::__anon79ab13f31702
```

Лямбда AST · строки 664–667

```
664 Захват лямбды — [Base]
665 Вызывает Base->Function()
666 Вызывает Base->Done()
```

<a id="sym-1236924"></a>

## UE::TasksTests::Get

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 672 · prototype

```
FutureA. UE::TasksTests::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236925"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 674 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236926"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 686 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236927"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 688 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236928"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 692 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236929"></a>

## UE::TasksTests::FSuspendTestRunnable::FSuspendTestRunnable

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 707 · function

```
UE::TasksTests::FSuspendTestRunnable::FSuspendTestRunnable(int & InX,int & InY,std::atomic<bool> & InReady,std::atomic<bool> & InCanExit)
```

AST · строки 707–708

```
708 Инициализирует — : X(InX), Y(InY), bReady(InReady), bCanExit(InCanExit)
708 Пустое тело функции.
```

<a id="sym-1236930"></a>

## UE::TasksTests::FSuspendTestRunnable::Run

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 710 · function

```
uint32 UE::TasksTests::FSuspendTestRunnable::Run()
```

AST · строки 710–728

```
713 Записывает в X значение 42
714 Вызывает bReady.store(true, std::memory_order_relaxed)
717 Цикл с условием — while (!bCanExit.load(std::memory_order_relaxed))
719   Вызывает FPlatformProcess::Yield()
724 Объявляет — volatile int32 Sink = Y;
725 Операция — (void)Sink
727 Возвращает 0
```

<a id="sym-1236931"></a>

## UE::TasksTests::Runnable

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 731 · prototype

```
FSuspendTestRunnable UE::TasksTests::Runnable(X,Y,WorkerReady,WorkerCanExit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236932"></a>

## UE::TasksTests::FPlatformProcess::Yield

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 737 · prototype

```
UE::TasksTests::FPlatformProcess::Yield()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236933"></a>

## UE::TasksTests::store

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 755 · prototype

```
WorkerCanExit. UE::TasksTests::store(true,std::memory_order_relaxed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236934"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 760 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236935"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 776 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236936"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 778 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236937"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 782 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236938"></a>

## UE::TasksTests::store

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 789 · prototype

```
bDone. UE::TasksTests::store(false,std::memory_order_relaxed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236939"></a>

## UE::TasksTests::__anon79ab13f31802

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 792 · function

```
UE::TasksTests::__anon79ab13f31802()
```

Лямбда AST · строки 792–796

```
791 Захват лямбды — [&bDone]
793 Операция — TLSReuseBetweenThreads.Value++
795 Вызывает bDone.store(true, std::memory_order_relaxed)
```

<a id="sym-1236940"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 806 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236941"></a>

## UE::TasksTests::FTestStruct::FTestStruct

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 817 · function

```
UE::TasksTests::FTestStruct::FTestStruct(int32 InIndex)
```

AST · строки 817–821

```
818 Инициализирует — : Index(InIndex) , Constant(0xfe05abcd)
820 Пустое тело функции.
```

<a id="sym-1236942"></a>

## UE::TasksTests::Test

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 839 · function

```
void UE::TasksTests::Test()
```

AST · строки 839–849

```
841 Вызывает ToggleRaceDetection(false)
842 Объявляет — FThreadRaceCollector Collector;
843 Вызывает ToggleRaceDetection(true)
845 Вызывает TestLockFree()
847 Вызывает ToggleRaceDetection(false)
848 Вызывает Collector.Contains(nullptr)
```

<a id="sym-1236943"></a>

## UE::TasksTests::TestLockFree

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 851 · function

```
void UE::TasksTests::TestLockFree(int32 OuterIters)
```

AST · строки 851–1117

```
853 Если (!FTaskGraphInterface::IsMultithread())
855   Вызывает UE_LOGF(LogConsoleResponse, Display, "WARNING: TestLockFree disabled for non multi-threading platforms")
856   Завершает вызов без значения
859 Объявляет — const int32 NumWorkers = FTaskGraphInterface::Get().GetNumWorkerThreads();
861 Объявляет — const int32 MaxWorkersForTest = 5;
862 Объявляет — const int32 MinWorkersForTest = 2;
863 Если (NumWorkers < MinWorkersForTest)
865   Вызывает UE_LOGF(LogConsoleResponse, Display, "WARNING: TestLockFree disabled for current machine because of not enough worker threads.  Need %d, have %d.", MinWorkersForTest, NumWorkers)
866   Завершает вызов без значения
869 Объявляет — const uint32 NumWorkersForTest = static_cast<uint32>(FMath::Clamp(NumWorkers, MinWorkersForTest, MaxWorkersForTest));
870 Объявляет — auto RunWorkersSynchronous = [NumWorkersForTest](const TFunction<void(uint32)>& WorkerTask) { FGraphEventArray Tasks; for (uint32 Index = 0; Index < NumWorkersForTest; Index++) { TUniqueFunction<void()> WorkerTaskWithIndex{ [Index, &WorkerTask] { WorkerTask(Index); } }; Tasks.Add(FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(WorkerTaskWithIndex), TStatId{}, nullptr, ENamedThreads::AnyNormalThreadHiPriTask)); } FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(Tasks)); };
881 Цикл — for (int32 Iter = 0; Iter < OuterIters; Iter++)
884   Вызывает UE_LOGF(LogTemp, Display, "******************************* Iter FIFO %d", Iter)
885   Объявляет — FTestRigFIFO Rig;
886   Цикл — for (int32 Index = 0; Index < 1000; Index++)
888     Вызывает Rig.Test1.Push(new FTestStruct(Index))
890   Объявляет — TFunction<void(uint32)> Broadcast = [&Rig](uint32 WorkerIndex) { FRandomStream Stream(((int32)WorkerIndex) * 7 + 13); for (int32 Index = 0; Index < 100000; Index++) { if (Stream.FRand() < .03f) { TArray<FTestStruct*> Items; { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.PopAll(Items); } else if (r < .66f) { Rig.Test2.PopAll(Items); } else { Rig.Test3.PopAll(Items); } } for (FTestStruct* Item : Items) { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.Push(Item); } else if (r < .66f) { Rig.Test2.Push(Item); } else { Rig.Test3.Push(Item); } } } else { FTestStruct* Item; { float r = Stream.FRand(); if (r < .33f) { Item = Rig.Test1.Pop(); } else if (r < .66f) { Item = Rig.Test2.Pop(); } else { Item = Rig.Test3.Pop(); } } if (Item) { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.Push(Item); } else if (r < .66f) { Rig.Test2.Push(Item); } else { Rig.Test3.Push(Item); } } } } };
968   Вызывает RunWorkersSynchronous(Broadcast)
970   Объявляет — TArray<FTestStruct*> Items;
971   Вызывает Rig.Test1.PopAll(Items)
972   Вызывает Rig.Test2.PopAll(Items)
973   Вызывает Rig.Test3.PopAll(Items)
975   Вызывает checkf(Items.Num() == 1000, TEXT("Items %d"), Items.Num())
977   Цикл — for (int32 LookFor = 0; LookFor < 1000; LookFor++)
979     Объявляет — bool bFound = false;
980     Цикл — for (int32 Index = 0; Index < 1000; Index++)
982       Если (Items[Index]->Index == LookFor && Items[Index]->Constant == 0xfe05abcd)
984         Вызывает check(!bFound)
985         Записывает в bFound значение true
988     Вызывает check(bFound)
990   Перебор — for (FTestStruct* Item : Items)
992     Операция — delete Item
995   Вызывает UE_LOGF(LogTemp, Display, "******************************* Pass FTestRigFIFO")
999   Вызывает UE_LOGF(LogTemp, Display, "******************************* Iter LIFO %d", Iter)
1000   Объявляет — FTestRigLIFO Rig;
1001   Цикл — for (int32 Index = 0; Index < 1000; Index++)
1003     Вызывает Rig.Test1.Push(new FTestStruct(Index))
1005   Объявляет — TFunction<void(uint32)> Broadcast = [&Rig](uint32 WorkerIndex) { FRandomStream Stream(((int32)WorkerIndex) * 7 + 13); for (int32 Index = 0; Index < 100000; Index++) { if (Index % 200000 == 1) { //UE_LOGF(LogTemp, Log, "%8d iters thread=%d", Index, int32(WorkerIndex)); } if (Stream.FRand() < .03f) { TArray<FTestStruct*> Items; { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.PopAll(Items); } else if (r < .66f) { Rig.Test2.PopAll(Items); } else { Rig.Test3.PopAll(Items); } } for (FTestStruct* Item : Items) { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.Push(Item); } else if (r < .66f) { Rig.Test2.Push(Item); } else { Rig.Test3.Push(Item); } } } else { FTestStruct* Item; { float r = Stream.FRand(); if (r < .33f) { Item = Rig.Test1.Pop(); } else if (r < .66f) { Item = Rig.Test2.Pop(); } else { Item = Rig.Test3.Pop(); } } if (Item) { float r = Stream.FRand(); if (r < .33f) { Rig.Test1.Push(Item); } else if (r < .66f) { Rig.Test2.Push(Item); } else { Rig.Test3.Push(Item); } } } } };
1087   Вызывает RunWorkersSynchronous(Broadcast)
1089   Объявляет — TArray<FTestStruct*> Items;
1090   Вызывает Rig.Test1.PopAll(Items)
1091   Вызывает Rig.Test2.PopAll(Items)
1092   Вызывает Rig.Test3.PopAll(Items)
1094   Вызывает checkf(Items.Num() == 1000, TEXT("Items %d"), Items.Num())
1096   Цикл — for (int32 LookFor = 0; LookFor < 1000; LookFor++)
1098     Объявляет — bool bFound = false;
1099     Цикл — for (int32 Index = 0; Index < 1000; Index++)
1101       Если (Items[Index]->Index == LookFor && Items[Index]->Constant == 0xfe05abcd)
1103         Вызывает check(!bFound)
1104         Записывает в bFound значение true
1107     Вызывает check(bFound)
1109   Перебор — for (FTestStruct* Item : Items)
1111     Операция — delete Item
1114   Вызывает UE_LOGF(LogTemp, Display, "******************************* Pass FTestRigLIFO")
```

<a id="sym-1236944"></a>

## UE::TasksTests::TestLockFree::__anon79ab13f31902

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 871 · function

```
UE::TasksTests::TestLockFree::__anon79ab13f31902(const TFunction<void(uint32)>& WorkerTask)
```

Лямбда AST · строки 871–879

```
870 Захват лямбды — [NumWorkersForTest]
872 Объявляет — FGraphEventArray Tasks;
873 Цикл — for (uint32 Index = 0; Index < NumWorkersForTest; Index++)
875   Объявляет — TUniqueFunction<void()> WorkerTaskWithIndex{ [Index, &WorkerTask] { WorkerTask(Index); } };
876   Вызывает Tasks.Add(FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(WorkerTaskWithIndex), TStatId{}, nullptr, ENamedThreads::AnyNormalThreadHiPriTask))
878 Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(MoveTemp(Tasks))
```

<a id="sym-1236945"></a>

## UE::TasksTests::TestLockFree::__anon79ab13f31902::__anon79ab13f31a02

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 875 · function

```
UE::TasksTests::TestLockFree::__anon79ab13f31902::__anon79ab13f31a02
```

Лямбда AST · строки 875–875

```
875 Захват лямбды — [Index, &WorkerTask]
875 Вызывает WorkerTask(Index)
```

<a id="sym-1236946"></a>

## UE::TasksTests::TestLockFree::__anon79ab13f31b02

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 892 · function

```
UE::TasksTests::TestLockFree::__anon79ab13f31b02(uint32 WorkerIndex)
```

Лямбда AST · строки 892–967

```
891 Захват лямбды — [&Rig]
893 Объявляет — FRandomStream Stream(((int32)WorkerIndex) * 7 + 13);
894 Цикл — for (int32 Index = 0; Index < 100000; Index++)
896   Если (Stream.FRand() < .03f)
898     Объявляет — TArray<FTestStruct*> Items;
900     Объявляет — float r = Stream.FRand();
901     Если (r < .33f)
903       Вызывает Rig.Test1.PopAll(Items)
905     Иначе
905       Если (r < .66f)
907         Вызывает Rig.Test2.PopAll(Items)
909       Иначе
911         Вызывает Rig.Test3.PopAll(Items)
914     Перебор — for (FTestStruct* Item : Items)
916       Объявляет — float r = Stream.FRand();
917       Если (r < .33f)
919         Вызывает Rig.Test1.Push(Item)
921       Иначе
921         Если (r < .66f)
923           Вызывает Rig.Test2.Push(Item)
925         Иначе
927           Вызывает Rig.Test3.Push(Item)
931   Иначе
933     Объявляет — FTestStruct* Item;
935     Объявляет — float r = Stream.FRand();
936     Если (r < .33f)
938       Записывает в Item значение Rig.Test1.Pop()
940     Иначе
940       Если (r < .66f)
942         Записывает в Item значение Rig.Test2.Pop()
944       Иначе
946         Записывает в Item значение Rig.Test3.Pop()
949     Если (Item)
951       Объявляет — float r = Stream.FRand();
952       Если (r < .33f)
954         Вызывает Rig.Test1.Push(Item)
956       Иначе
956         Если (r < .66f)
958           Вызывает Rig.Test2.Push(Item)
960         Иначе
962           Вызывает Rig.Test3.Push(Item)
```

<a id="sym-1236947"></a>

## UE::TasksTests::TestLockFree::__anon79ab13f31c02

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 1007 · function

```
UE::TasksTests::TestLockFree::__anon79ab13f31c02(uint32 WorkerIndex)
```

Лямбда AST · строки 1007–1086

```
1006 Захват лямбды — [&Rig]
1008 Объявляет — FRandomStream Stream(((int32)WorkerIndex) * 7 + 13);
1009 Цикл — for (int32 Index = 0; Index < 100000; Index++)
1011   Если (Index % 200000 == 1)
1015   Если (Stream.FRand() < .03f)
1017     Объявляет — TArray<FTestStruct*> Items;
1019     Объявляет — float r = Stream.FRand();
1020     Если (r < .33f)
1022       Вызывает Rig.Test1.PopAll(Items)
1024     Иначе
1024       Если (r < .66f)
1026         Вызывает Rig.Test2.PopAll(Items)
1028       Иначе
1030         Вызывает Rig.Test3.PopAll(Items)
1033     Перебор — for (FTestStruct* Item : Items)
1035       Объявляет — float r = Stream.FRand();
1036       Если (r < .33f)
1038         Вызывает Rig.Test1.Push(Item)
1040       Иначе
1040         Если (r < .66f)
1042           Вызывает Rig.Test2.Push(Item)
1044         Иначе
1046           Вызывает Rig.Test3.Push(Item)
1050   Иначе
1052     Объявляет — FTestStruct* Item;
1054     Объявляет — float r = Stream.FRand();
1055     Если (r < .33f)
1057       Записывает в Item значение Rig.Test1.Pop()
1059     Иначе
1059       Если (r < .66f)
1061         Записывает в Item значение Rig.Test2.Pop()
1063       Иначе
1065         Записывает в Item значение Rig.Test3.Pop()
1068     Если (Item)
1070       Объявляет — float r = Stream.FRand();
1071       Если (r < .33f)
1073         Вызывает Rig.Test1.Push(Item)
1075       Иначе
1075         Если (r < .66f)
1077           Вызывает Rig.Test2.Push(Item)
1079         Иначе
1081           Вызывает Rig.Test3.Push(Item)
```

<a id="sym-1236948"></a>

## UE::TasksTests::CHECK

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 1137 · prototype

```
UE::TasksTests::CHECK(UE::Sanitizer::RaceDetector::Initialize ())
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 1993](symbols-1238.md#sym-1237729)

<a id="sym-1236949"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 1139 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236950"></a>

## UE::TasksTests::Reset

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 1148 · prototype

```
Collector. UE::TasksTests::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236951"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 1160 · prototype

```
UE::TasksTests::ToggleRaceDetection(true)
```

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

Комментарий исходника

```
Write from a background thread with detection ON to create shadow entries.
```

<a id="sym-1236952"></a>

## UE::TasksTests::__anon79ab13f31d02

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 1163 · function

```
UE::TasksTests::__anon79ab13f31d02()
```

Лямбда AST · строки 1163–1167

```
1163 Захват лямбды — [MappedPtr, &Ready]
1164 Записывает в *MappedPtr значение 42
1166 Вызывает Ready.store(true, std::memory_order_relaxed)
```

<a id="sym-1236953"></a>

## UE::TasksTests::UnmapViewOfFile

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 1179 · prototype

```
UE::TasksTests::UnmapViewOfFile(MappedView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236954"></a>

## UE::TasksTests::CloseHandle

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 1180 · prototype

```
UE::TasksTests::CloseHandle(FileMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236955"></a>

## UE::TasksTests::__anon79ab13f31e02

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 1196 · function

```
UE::TasksTests::__anon79ab13f31e02()
```

Лямбда AST · строки 1196–1198

```
1196 Захват лямбды — [NewPtr]
1197 Записывает в *NewPtr значение 99
```

<a id="sym-1236956"></a>

## UE::TasksTests::join

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 1199 · prototype

```
WriterB. UE::TasksTests::join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236957"></a>

## UE::TasksTests::ToggleRaceDetection

Source/Runtime/Core/Tests/Sanitizer/RaceDetectorTests.cpp, строка 1201 · prototype

```
UE::TasksTests::ToggleRaceDetection(false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1237.md#sym-1236863) · [строка 430](symbols-1237.md#sym-1236865) · [строка 841](symbols-1237.md#sym-1236942)

<a id="sym-1236958"></a>

## TBase64Test::GetInputArray

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 15 · function

```
TArray<uint8> TBase64Test::GetInputArray() const
```

AST · строки 15–18

```
17 Возвращает TArray<uint8>(EncodeInput, InputSize)
```

<a id="sym-1236959"></a>

## FBase64StringTest::GetInputArray

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 26 · function

```
TArray<uint8> FBase64StringTest::GetInputArray() const
```

AST · строки 26–37

```
28 Объявляет — TArray<uint8> Out;
29 Вызывает Out.AddUninitialized(EncodeInput.Len())
31 Цикл — for (int Ix = 0; Ix < EncodeInput.Len(); ++Ix)
33   Вызывает CHECK((EncodeInput[Ix] & 0xff) == EncodeInput[Ix])
34   Записывает в Out[Ix] значение (uint8)EncodeInput[Ix]
36 Возвращает Out
```

<a id="sym-1236960"></a>

## RunRoundTripSuccessfulBase64Tests

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 41 · function

```
void RunRoundTripSuccessfulBase64Tests(const TestType (& TestVectors)[NumVectors],EBase64Mode Mode)
```

AST · строки 41–55

```
43 Цикл — for (size_t Ix = 0; Ix < NumVectors; ++Ix)
45   Объявляет — const auto& Test = TestVectors[Ix];
46   Объявляет — const TArray<uint8> InputArray = Test.GetInputArray();
48   Объявляет — const FString Encoded = FBase64::Encode(InputArray, Mode);
49   Вызывает CHECK(Encoded == Test.EncodeOutput)
51   Объявляет — TArray<uint8> DecodeOut;
52   Вызывает CHECK(FBase64::Decode(Test.EncodeOutput, DecodeOut, Mode))
53   Вызывает CHECK(DecodeOut == InputArray)
```

<a id="sym-1236961"></a>

## RunRoundTripSuccessfulBase64Tests

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 71 · prototype

```
RunRoundTripSuccessfulBase64Tests(TestVectors,EBase64Mode::Standard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236962"></a>

## RunRoundTripSuccessfulBase64Tests

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 74 · prototype

```
RunRoundTripSuccessfulBase64Tests(TestVectors,EBase64Mode::UrlSafe)
```

Комментарий исходника

```
The results are the same for URL safe as these vectors never produce 0x1f or 0x3f
```

<a id="sym-1236963"></a>

## RunRoundTripSuccessfulBase64Tests

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 85 · prototype

```
RunRoundTripSuccessfulBase64Tests(TestVectors,EBase64Mode::Standard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236964"></a>

## RunRoundTripSuccessfulBase64Tests

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 96 · prototype

```
RunRoundTripSuccessfulBase64Tests(TestVectors,EBase64Mode::UrlSafe)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236965"></a>

## RunNegativeDecodeBase64Test

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 99 · function

```
void RunNegativeDecodeBase64Test(EBase64Mode Mode,TFunction<bool (int)> && IsInDecodeAlphabet)
```

AST · строки 99–136

```
101 Объявляет — TCHAR BadDecodeBuffer[] { TEXT('A'), TEXT('B'), TEXT('C'), TEXT('D'), TEXT('E'), TEXT('F'), TEXT('G'), TEXT('H'), TEXT('I'), TEXT('J'), TEXT('K'), TEXT('L'), TEXT('M'), TEXT('N'), TEXT('O'), TEXT('P'), TEXT('Q'), TEXT('R'), TEXT('S'), TEXT('T'), TEXT('U'), TEXT('V'), TEXT('W'), TEXT('X'), TEXT('Y'), TEXT('Z'), TEXT('a'), TEXT('b'), TEXT('c'), TEXT('d'), TEXT('e'), TEXT('f'), TEXT('g'), TEXT('h'), TEXT('i'), TEXT('j'), TEXT('k'), TEXT('l'), TEXT('m'), TEXT('n'), TEXT('o'), TEXT('p'), TEXT('q'), TEXT('r'), TEXT('s'), TEXT('t'), TEXT('u'), TEXT('v'), TEXT('w'), TEXT('x'), TEXT('y'), TEXT('z'), TEXT('0'), TEXT('1'), TEXT('2'), TEXT('3'), TEXT('4'), TEXT('5'), TEXT('6'), TEXT('7'), TEXT('8'), TEXT('9'), TEXT('+'), TEXT('/'), TEXT('A'), TEXT('=') /* bad bytes will go here */, TEXT('='), TEXT('=') };
110 Объявляет — const uint32 NumChars = UE_ARRAY_COUNT(BadDecodeBuffer);
111 Объявляет — TArray<uint8> DecodeOut;
112 Вызывает DecodeOut.AddZeroed(FBase64::GetMaxDecodedDataSize(NumChars))
115 Цикл — for (int Ix = 0; Ix <= 256; ++Ix)
117   Если (IsInDecodeAlphabet(Ix))
119     Переходит к следующей итерации — continue;
121   Записывает в BadDecodeBuffer[NumChars - 3] значение TCHAR(Ix)
122   Вызывает CHECK_FALSE(FBase64::Decode(BadDecodeBuffer, NumChars, DecodeOut.GetData(), Mode))
126 Цикл — for (int Ix = 0; Ix <= 256; ++Ix)
128   Если (IsInDecodeAlphabet(Ix))
130     Переходит к следующей итерации — continue;
132   Записывает в BadDecodeBuffer[0] значение TCHAR(Ix)
134   Вызывает CHECK_FALSE(FBase64::Decode(BadDecodeBuffer, NumChars - 4, DecodeOut.GetData(), Mode))
```

<a id="sym-1236966"></a>

## __anond5dd0c350102

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 142 · function

```
__anond5dd0c350102(int Ix)
```

Лямбда AST · строки 142–148

```
141 Захват лямбды — []
143 Возвращает (Ix >= 'A' && Ix <= 'Z') || (Ix >= 'a' && Ix <= 'z') || (Ix >= '0' && Ix <= '9') || Ix == '+' || Ix == '/'
```

<a id="sym-1236967"></a>

## __anond5dd0c350202

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 151 · function

```
__anond5dd0c350202(int Ix)
```

Лямбда AST · строки 151–157

```
150 Захват лямбды — []
152 Возвращает (Ix >= 'A' && Ix <= 'Z') || (Ix >= 'a' && Ix <= 'z') || (Ix >= '0' && Ix <= '9') || Ix == '-' || Ix == '_'
```

<a id="sym-1236968"></a>

## RunNegativeDecodeBase64Test

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 159 · prototype

```
RunNegativeDecodeBase64Test(EBase64Mode::Standard,MoveTemp (IsInStandardAlphabet))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236969"></a>

## RunNegativeDecodeBase64Test

Source/Runtime/Core/Tests/Serialization/Base64Test.cpp, строка 160 · prototype

```
RunNegativeDecodeBase64Test(EBase64Mode::UrlSafe,MoveTemp (IsInUrlSafeAlphabet))
```

Реализация для этой записи пока не установлена.

<a id="sym-1236970"></a>

## __anonbd7757e80102

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 17 · function

```
__anonbd7757e80102(const FCbAttachment& Attachment)
```

Лямбда AST · строки 17–38

```
16 Захват лямбды — []
18 Объявляет — TCbWriter<256> Writer;
19 Объявляет — FBufferArchive WriteAr;
20 Вызывает Attachment.Save(Writer)
21 Вызывает Attachment.Save(WriteAr)
22 Объявляет — FCbFieldIterator Fields = Writer.Save();
24 Вызывает CHECK(MakeMemoryView(WriteAr).EqualBytes(Fields.GetOuterBuffer().GetView()))
25 Вызывает CHECK(ValidateCompactBinaryRange(MakeMemoryView(WriteAr), ECbValidateMode::All) == ECbValidateError::None)
26 Вызывает CHECK(ValidateCompactBinaryAttachment(MakeMemoryView(WriteAr), ECbValidateMode::All) == ECbValidateError::None)
28 Объявляет — FCbAttachment FromFields;
29 Вызывает CHECK(FromFields.TryLoad(Fields))
30 Вызывает CHECK_FALSE(Fields)
31 Вызывает CHECK(FromFields == Attachment)
33 Объявляет — FCbAttachment FromArchive;
34 Объявляет — FMemoryReader ReadAr(WriteAr);
35 Вызывает CHECK(FromArchive.TryLoad(ReadAr))
36 Вызывает CHECK(ReadAr.AtEnd())
37 Вызывает CHECK(FromArchive == Attachment)
```

<a id="sym-1236971"></a>

## CHECK_FALSE

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 44 · prototype

```
CHECK_FALSE(Attachment)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 96](symbols-1190.md#sym-1189541) · [строка 28](symbols-1235.md#sym-1234326) · [строка 122](symbols-1237.md#sym-1236965) · [строка 30](symbols-1237.md#sym-1236970)

<a id="sym-1236972"></a>

## Attachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 56 · prototype

```
FCbAttachment Attachment(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236973"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 58 · prototype

```
CHECK(Attachment)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236974"></a>

## TestSaveLoadValidate

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 65 · prototype

```
TestSaveLoadValidate(Attachment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236975"></a>

## Attachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 71 · prototype

```
FCbAttachment Attachment(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236976"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 73 · prototype

```
CHECK(Attachment)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236977"></a>

## TestSaveLoadValidate

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 80 · prototype

```
TestSaveLoadValidate(Attachment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236978"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 86 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236979"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 88 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236980"></a>

## Attachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 90 · prototype

```
FCbAttachment Attachment(Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236981"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 92 · prototype

```
CHECK(Attachment)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236982"></a>

## TestSaveLoadValidate

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 99 · prototype

```
TestSaveLoadValidate(Attachment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236983"></a>

## Attachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 106 · prototype

```
FCbAttachment Attachment(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236984"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 108 · prototype

```
CHECK(Attachment)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236985"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 121 · prototype

```
Writer. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236986"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 123 · prototype

```
Writer. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236987"></a>

## Attachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 126 · prototype

```
FCbAttachment Attachment(ObjectView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236988"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 128 · prototype

```
CHECK(Attachment)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236989"></a>

## Attachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 140 · prototype

```
FCbAttachment Attachment(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236990"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 143 · prototype

```
Attachment. Save(Writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236991"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 149 · prototype

```
CHECK(Attachment)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236992"></a>

## Attachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 163 · prototype

```
FCbAttachment Attachment(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236993"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 166 · prototype

```
Attachment. Save(Writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236994"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 172 · prototype

```
CHECK(Attachment)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1236995"></a>

## BeginObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 185 · prototype

```
ValueWriter. BeginObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236996"></a>

## EndObject

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 187 · prototype

```
ValueWriter. EndObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1236997"></a>

## Attachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 190 · prototype

```
FCbAttachment Attachment(Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236998"></a>

## Save

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 193 · prototype

```
Attachment. Save(Writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1236999"></a>

## CHECK

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 200 · prototype

```
CHECK(Attachment)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 97](symbols-1190.md#sym-1189541) · [строка 108](symbols-1190.md#sym-1189542) · [строка 1431](symbols-1192.md#sym-1191621) · [строка 154](symbols-1235.md#sym-1234334)

<a id="sym-1237000"></a>

## Attachment

Source/Runtime/Core/Tests/Serialization/CompactBinaryPackageTest.cpp, строка 211 · prototype

```
const FCbAttachment Attachment(FSharedBuffer{})
```

Реализация для этой записи пока не установлена.

