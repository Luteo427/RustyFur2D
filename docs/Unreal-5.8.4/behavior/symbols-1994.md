# Записи 1993001–1994000

[По модулям](README.md) · [Предыдущий том](symbols-1993.md) · [Следующий том](symbols-1995.md)

<a id="sym-1993001"></a>

## base::internal::DstRangeRelationToSrcRangeImpl::Check

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 369 · function

```
RangeCheck base::internal::DstRangeRelationToSrcRangeImpl::Check(Src value)
```

AST · строки 369–388

```
370 Операция — using SrcLimits = std::numeric_limits<Src>;
371 Операция — using DstLimits = NarrowingRange<Dst, Src, Bounds>;
372 Операция — using Promotion = decltype(Src() + Dst());
373 Объявляет — bool ge_zero = false;
376 Если (std::is_floating_point<Src>::value)
377   Записывает в ge_zero значение value > Src(-1)
378 Иначе
379   Записывает в ge_zero значение value >= Src(0)
381 Возвращает RangeCheck( ge_zero && (DstLimits::lowest() == 0 || static_cast<Dst>(value) >= DstLimits::lowest()), static_cast<Promotion>(SrcLimits::max()) <= static_cast<Promotion>(DstLimits::max()) || static_cast<Promotion>(value) <= static_cast<Promotion>(DstLimits::max()))
```

<a id="sym-1993002"></a>

## base::internal::DstRangeRelationToSrcRange

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 401 · function

```
RangeCheck base::internal::DstRangeRelationToSrcRange(Src value)
```

AST · строки 401–406

```
402 Операция — static_assert(std::is_arithmetic<Src>::value, "Argument must be numeric.");
403 Операция — static_assert(std::is_arithmetic<Dst>::value, "Result must be numeric.");
404 Операция — static_assert(Bounds<Dst>::lowest() < Bounds<Dst>::max(), "");
405 Возвращает DstRangeRelationToSrcRangeImpl<Dst, Src, Bounds>::Check(value)
```

<a id="sym-1993003"></a>

## base::internal::INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 419 · prototype

```
base::internal::INTEGER_FOR_DIGITS_AND_SIGN(int8_t)
```

[Одноимённые определения макроса](macros.md#macro-694)

<a id="sym-1993004"></a>

## base::internal::INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 420 · prototype

```
base::internal::INTEGER_FOR_DIGITS_AND_SIGN(uint8_t)
```

[Одноимённые определения макроса](macros.md#macro-694)

<a id="sym-1993005"></a>

## base::internal::INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 421 · prototype

```
base::internal::INTEGER_FOR_DIGITS_AND_SIGN(int16_t)
```

[Одноимённые определения макроса](macros.md#macro-694)

<a id="sym-1993006"></a>

## base::internal::INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 422 · prototype

```
base::internal::INTEGER_FOR_DIGITS_AND_SIGN(uint16_t)
```

[Одноимённые определения макроса](macros.md#macro-694)

<a id="sym-1993007"></a>

## base::internal::INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 423 · prototype

```
base::internal::INTEGER_FOR_DIGITS_AND_SIGN(int32_t)
```

[Одноимённые определения макроса](macros.md#macro-694)

<a id="sym-1993008"></a>

## base::internal::INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 424 · prototype

```
base::internal::INTEGER_FOR_DIGITS_AND_SIGN(uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-694)

<a id="sym-1993009"></a>

## base::internal::INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 425 · prototype

```
base::internal::INTEGER_FOR_DIGITS_AND_SIGN(int64_t)
```

[Одноимённые определения макроса](macros.md#macro-694)

<a id="sym-1993010"></a>

## base::internal::INTEGER_FOR_DIGITS_AND_SIGN

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 426 · prototype

```
base::internal::INTEGER_FOR_DIGITS_AND_SIGN(uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-694)

<a id="sym-1993011"></a>

## base::internal::as_signed

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 671 · function

```
std::make_signed<typename base::internal::UnderlyingType<Src>::type>::type base::internal::as_signed(const Src value)
```

AST · строки 671–675

```
672 Операция — static_assert(std::is_integral<decltype(as_signed(value))>::value, "Argument must be a signed or unsigned integer type.");
674 Возвращает static_cast<decltype(as_signed(value))>(value)
```

<a id="sym-1993012"></a>

## base::internal::as_unsigned

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 683 · function

```
std::make_unsigned<typename base::internal::UnderlyingType<Src>::type>::type base::internal::as_unsigned(const Src value)
```

AST · строки 683–687

```
684 Операция — static_assert(std::is_integral<decltype(as_unsigned(value))>::value, "Argument must be a signed or unsigned integer type.");
686 Возвращает static_cast<decltype(as_unsigned(value))>(value)
```

<a id="sym-1993013"></a>

## base::internal::IsLessImpl

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 690 · function

```
bool base::internal::IsLessImpl(const L lhs,const R rhs,const RangeCheck l_range,const RangeCheck r_range)
```

AST · строки 690–697

```
694 Возвращает l_range.IsUnderflow() || r_range.IsOverflow() || (l_range == r_range && static_cast<decltype(lhs + rhs)>(lhs) < static_cast<decltype(lhs + rhs)>(rhs))
```

<a id="sym-1993014"></a>

## base::internal::IsLess::Test

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 703 · function

```
bool base::internal::IsLess::Test(const L lhs,const R rhs)
```

AST · строки 703–706

```
704 Возвращает IsLessImpl(lhs, rhs, DstRangeRelationToSrcRange<R>(lhs), DstRangeRelationToSrcRange<L>(rhs))
```

<a id="sym-1993015"></a>

## base::internal::IsLessOrEqualImpl

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 710 · function

```
bool base::internal::IsLessOrEqualImpl(const L lhs,const R rhs,const RangeCheck l_range,const RangeCheck r_range)
```

AST · строки 710–717

```
714 Возвращает l_range.IsUnderflow() || r_range.IsOverflow() || (l_range == r_range && static_cast<decltype(lhs + rhs)>(lhs) <= static_cast<decltype(lhs + rhs)>(rhs))
```

<a id="sym-1993016"></a>

## base::internal::IsLessOrEqual::Test

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 723 · function

```
bool base::internal::IsLessOrEqual::Test(const L lhs,const R rhs)
```

AST · строки 723–726

```
724 Возвращает IsLessOrEqualImpl(lhs, rhs, DstRangeRelationToSrcRange<R>(lhs), DstRangeRelationToSrcRange<L>(rhs))
```

<a id="sym-1993017"></a>

## base::internal::IsGreaterImpl

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 730 · function

```
bool base::internal::IsGreaterImpl(const L lhs,const R rhs,const RangeCheck l_range,const RangeCheck r_range)
```

AST · строки 730–737

```
734 Возвращает l_range.IsOverflow() || r_range.IsUnderflow() || (l_range == r_range && static_cast<decltype(lhs + rhs)>(lhs) > static_cast<decltype(lhs + rhs)>(rhs))
```

<a id="sym-1993018"></a>

## base::internal::IsGreater::Test

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 743 · function

```
bool base::internal::IsGreater::Test(const L lhs,const R rhs)
```

AST · строки 743–746

```
744 Возвращает IsGreaterImpl(lhs, rhs, DstRangeRelationToSrcRange<R>(lhs), DstRangeRelationToSrcRange<L>(rhs))
```

<a id="sym-1993019"></a>

## base::internal::IsGreaterOrEqualImpl

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 750 · function

```
bool base::internal::IsGreaterOrEqualImpl(const L lhs,const R rhs,const RangeCheck l_range,const RangeCheck r_range)
```

AST · строки 750–757

```
754 Возвращает l_range.IsOverflow() || r_range.IsUnderflow() || (l_range == r_range && static_cast<decltype(lhs + rhs)>(lhs) >= static_cast<decltype(lhs + rhs)>(rhs))
```

<a id="sym-1993020"></a>

## base::internal::IsGreaterOrEqual::Test

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 763 · function

```
bool base::internal::IsGreaterOrEqual::Test(const L lhs,const R rhs)
```

AST · строки 763–766

```
764 Возвращает IsGreaterOrEqualImpl(lhs, rhs, DstRangeRelationToSrcRange<R>(lhs), DstRangeRelationToSrcRange<L>(rhs))
```

<a id="sym-1993021"></a>

## base::internal::IsEqual::Test

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 773 · function

```
bool base::internal::IsEqual::Test(const L lhs,const R rhs)
```

AST · строки 773–778

```
774 Возвращает DstRangeRelationToSrcRange<R>(lhs) == DstRangeRelationToSrcRange<L>(rhs) && static_cast<decltype(lhs + rhs)>(lhs) == static_cast<decltype(lhs + rhs)>(rhs)
```

<a id="sym-1993022"></a>

## base::internal::IsNotEqual::Test

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 785 · function

```
bool base::internal::IsNotEqual::Test(const L lhs,const R rhs)
```

AST · строки 785–790

```
786 Возвращает DstRangeRelationToSrcRange<R>(lhs) != DstRangeRelationToSrcRange<L>(rhs) || static_cast<decltype(lhs + rhs)>(lhs) != static_cast<decltype(lhs + rhs)>(rhs)
```

<a id="sym-1993023"></a>

## base::internal::SafeCompare

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 796 · function

```
bool base::internal::SafeCompare(const L lhs,const R rhs)
```

AST · строки 796–808

```
797 Операция — static_assert(std::is_arithmetic<L>::value && std::is_arithmetic<R>::value, "Types must be numeric.");
799 Операция — using Promotion = BigEnoughPromotion<L, R>;
800 Операция — using BigType = typename Promotion::type;
801 Возвращает Promotion::is_contained // Force to a larger type for speed if both are contained. ? C<BigType, BigType>::Test( static_cast<BigType>(static_cast<L>(lhs)), static_cast<BigType>(static_cast<R>(rhs))) // Let the template functions figure it out for mixed types. : C<L, R>::Test(lhs, rhs)
```

<a id="sym-1993024"></a>

## base::internal::IsMaxInRangeForNumericType

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 811 · function

```
bool base::internal::IsMaxInRangeForNumericType()
```

AST · строки 811–814

```
812 Возвращает IsGreaterOrEqual<Dst, Src>::Test(std::numeric_limits<Dst>::max(), std::numeric_limits<Src>::max())
```

<a id="sym-1993025"></a>

## base::internal::IsMinInRangeForNumericType

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 817 · function

```
bool base::internal::IsMinInRangeForNumericType()
```

AST · строки 817–820

```
818 Возвращает IsLessOrEqual<Dst, Src>::Test(std::numeric_limits<Dst>::lowest(), std::numeric_limits<Src>::lowest())
```

<a id="sym-1993026"></a>

## base::internal::CommonMax

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 823 · function

```
Dst base::internal::CommonMax()
```

AST · строки 823–827

```
824 Возвращает !IsMaxInRangeForNumericType<Dst, Src>() ? Dst(std::numeric_limits<Dst>::max()) : Dst(std::numeric_limits<Src>::max())
```

<a id="sym-1993027"></a>

## base::internal::CommonMin

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 830 · function

```
Dst base::internal::CommonMin()
```

AST · строки 830–834

```
831 Возвращает !IsMinInRangeForNumericType<Dst, Src>() ? Dst(std::numeric_limits<Dst>::lowest()) : Dst(std::numeric_limits<Src>::lowest())
```

<a id="sym-1993028"></a>

## base::internal::CommonMaxOrMin

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_conversions_impl.h, строка 840 · function

```
Dst base::internal::CommonMaxOrMin(bool is_min)
```

AST · строки 840–842

```
841 Возвращает is_min ? CommonMin<Dst, Src>() : CommonMax<Dst, Src>()
```

<a id="sym-1993029"></a>

## base::internal::CheckedMulFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_arm_impl.h, строка 34 · function

```
bool base::internal::CheckedMulFastAsmOp::Do(T x,U y,V * result)
```

AST · строки 34–43

```
35 Операция — using Promotion = typename FastIntegerArithmeticPromotion<T, U>::type;
36 Объявляет — Promotion presult;
38 Записывает в presult значение static_cast<Promotion>(x) * static_cast<Promotion>(y)
39 Если (!IsValueInRangeForNumericType<V>(presult))
40   Возвращает false
41 Записывает в *result значение static_cast<V>(presult)
42 Возвращает true
```

<a id="sym-1993030"></a>

## base::internal::ClampedAddFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_arm_impl.h, строка 55 · function

```
V base::internal::ClampedAddFastAsmOp::Do(T x,U y)
```

AST · строки 55–69

```
58 Если (IsIntegerArithmeticSafe<int, T, U>::value)
59   Возвращает saturated_cast<V>(static_cast<int>(x) + static_cast<int>(y))
61 Объявляет — int32_t result;
62 Объявляет — int32_t x_i32 = checked_cast<int32_t>(x);
63 Объявляет — int32_t y_i32 = checked_cast<int32_t>(y);
65 Операция — asm("qadd %[result], %[first], %[second]" : [result] "=r"(result) : [first] "r"(x_i32), [second] "r"(y_i32))
68 Возвращает saturated_cast<V>(result)
```

<a id="sym-1993031"></a>

## base::internal::ClampedSubFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_arm_impl.h, строка 81 · function

```
V base::internal::ClampedSubFastAsmOp::Do(T x,U y)
```

AST · строки 81–95

```
84 Если (IsIntegerArithmeticSafe<int, T, U>::value)
85   Возвращает saturated_cast<V>(static_cast<int>(x) - static_cast<int>(y))
87 Объявляет — int32_t result;
88 Объявляет — int32_t x_i32 = checked_cast<int32_t>(x);
89 Объявляет — int32_t y_i32 = checked_cast<int32_t>(y);
91 Операция — asm("qsub %[result], %[first], %[second]" : [result] "=r"(result) : [first] "r"(x_i32), [second] "r"(y_i32))
94 Возвращает saturated_cast<V>(result)
```

<a id="sym-1993032"></a>

## base::internal::ClampedMulFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_arm_impl.h, строка 104 · function

```
V base::internal::ClampedMulFastAsmOp::Do(T x,U y)
```

AST · строки 104–119

```
107 Если (!IsIntegerArithmeticSafe<int32_t, T, U>::value && !IsIntegerArithmeticSafe<uint32_t, T, U>::value)
109   Объявляет — V result;
110   Возвращает CheckedMulFastAsmOp<T, U>::Do(x, y, &result) ? result : CommonMaxOrMin<V>(IsValueNegative(x) ^ IsValueNegative(y))
115 Вызывает assert((FastIntegerArithmeticPromotion<T, U>::is_contained))
116 Операция — using Promotion = typename FastIntegerArithmeticPromotion<T, U>::type;
117 Возвращает saturated_cast<V>(static_cast<Promotion>(x) * static_cast<Promotion>(y))
```

<a id="sym-1993033"></a>

## base::internal::CheckedMulFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_clang_gcc_impl.h, строка 31 · function

```
bool base::internal::CheckedMulFastAsmOp::Do(T,U,V *)
```

AST · строки 31–34

```
33 Возвращает CheckOnFailure::template HandleFailure<bool>()
```

<a id="sym-1993034"></a>

## base::internal::ClampedAddFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_clang_gcc_impl.h, строка 41 · function

```
V base::internal::ClampedAddFastAsmOp::Do(T,U)
```

AST · строки 41–44

```
43 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1993035"></a>

## base::internal::ClampedSubFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_clang_gcc_impl.h, строка 51 · function

```
V base::internal::ClampedSubFastAsmOp::Do(T,U)
```

AST · строки 51–54

```
53 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1993036"></a>

## base::internal::ClampedMulFastAsmOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_clang_gcc_impl.h, строка 61 · function

```
V base::internal::ClampedMulFastAsmOp::Do(T,U)
```

AST · строки 61–64

```
63 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1993037"></a>

## base::internal::CheckedAddFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_clang_gcc_impl.h, строка 73 · function

```
bool base::internal::CheckedAddFastOp::Do(T x,U y,V * result)
```

AST · строки 73–75

```
74 Возвращает !__builtin_add_overflow(x, y, result)
```

<a id="sym-1993038"></a>

## base::internal::CheckedSubFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_clang_gcc_impl.h, строка 82 · function

```
bool base::internal::CheckedSubFastOp::Do(T x,U y,V * result)
```

AST · строки 82–84

```
83 Возвращает !__builtin_sub_overflow(x, y, result)
```

<a id="sym-1993039"></a>

## base::internal::CheckedMulFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_clang_gcc_impl.h, строка 103 · function

```
bool base::internal::CheckedMulFastOp::Do(T x,U y,V * result)
```

AST · строки 103–107

```
104 Возвращает CheckedMulFastAsmOp<T, U>::is_supported ? CheckedMulFastAsmOp<T, U>::Do(x, y, result) : !__builtin_mul_overflow(x, y, result)
```

<a id="sym-1993040"></a>

## base::internal::ClampedAddFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_clang_gcc_impl.h, строка 114 · function

```
V base::internal::ClampedAddFastOp::Do(T x,U y)
```

AST · строки 114–116

```
115 Возвращает ClampedAddFastAsmOp<T, U>::template Do<V>(x, y)
```

<a id="sym-1993041"></a>

## base::internal::ClampedSubFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_clang_gcc_impl.h, строка 123 · function

```
V base::internal::ClampedSubFastOp::Do(T x,U y)
```

AST · строки 123–125

```
124 Возвращает ClampedSubFastAsmOp<T, U>::template Do<V>(x, y)
```

<a id="sym-1993042"></a>

## base::internal::ClampedMulFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_clang_gcc_impl.h, строка 132 · function

```
V base::internal::ClampedMulFastOp::Do(T x,U y)
```

AST · строки 132–134

```
133 Возвращает ClampedMulFastAsmOp<T, U>::template Do<V>(x, y)
```

<a id="sym-1993043"></a>

## base::internal::ClampedNegFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_clang_gcc_impl.h, строка 140 · function

```
T base::internal::ClampedNegFastOp::Do(T value)
```

AST · строки 140–151

```
142 Если (!ClampedSubFastAsmOp<T, T>::is_supported)
143   Объявляет — T result;
144   Возвращает !__builtin_sub_overflow(T(0), value, &result) ? result : std::numeric_limits<T>::max()
150 Возвращает ClampedSubFastOp<T, T>::template Do<T>(T(0), value)
```

<a id="sym-1993044"></a>

## base::internal::CheckedAddFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 46 · function

```
bool base::internal::CheckedAddFastOp::Do(T,U,V *)
```

AST · строки 46–49

```
48 Возвращает CheckOnFailure::template HandleFailure<bool>()
```

<a id="sym-1993045"></a>

## base::internal::CheckedSubFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 56 · function

```
bool base::internal::CheckedSubFastOp::Do(T,U,V *)
```

AST · строки 56–59

```
58 Возвращает CheckOnFailure::template HandleFailure<bool>()
```

<a id="sym-1993046"></a>

## base::internal::CheckedMulFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 66 · function

```
bool base::internal::CheckedMulFastOp::Do(T,U,V *)
```

AST · строки 66–69

```
68 Возвращает CheckOnFailure::template HandleFailure<bool>()
```

<a id="sym-1993047"></a>

## base::internal::ClampedAddFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 76 · function

```
V base::internal::ClampedAddFastOp::Do(T,U)
```

AST · строки 76–79

```
78 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1993048"></a>

## base::internal::ClampedSubFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 86 · function

```
V base::internal::ClampedSubFastOp::Do(T,U)
```

AST · строки 86–89

```
88 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1993049"></a>

## base::internal::ClampedMulFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 96 · function

```
V base::internal::ClampedMulFastOp::Do(T,U)
```

AST · строки 96–99

```
98 Возвращает CheckOnFailure::template HandleFailure<V>()
```

<a id="sym-1993050"></a>

## base::internal::ClampedNegFastOp::Do

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 105 · function

```
T base::internal::ClampedNegFastOp::Do(T)
```

AST · строки 105–108

```
107 Возвращает CheckOnFailure::template HandleFailure<T>()
```

<a id="sym-1993051"></a>

## base::internal::NegateWrapper

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 139 · function

```
T base::internal::NegateWrapper(T value)
```

AST · строки 139–143

```
140 Операция — using UnsignedT = typename std::make_unsigned<T>::type;
142 Возвращает static_cast<T>(UnsignedT(0) - static_cast<UnsignedT>(value))
```

<a id="sym-1993052"></a>

## base::internal::NegateWrapper

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 148 · function

```
T base::internal::NegateWrapper(T value)
```

AST · строки 148–150

```
149 Возвращает -value
```

<a id="sym-1993053"></a>

## base::internal::InvertWrapper

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 154 · function

```
std::make_unsigned<T>::type base::internal::InvertWrapper(T value)
```

AST · строки 154–156

```
155 Возвращает ~value
```

<a id="sym-1993054"></a>

## base::internal::AbsWrapper

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 160 · function

```
T base::internal::AbsWrapper(T value)
```

AST · строки 160–162

```
161 Возвращает static_cast<T>(SafeUnsignedAbs(value))
```

<a id="sym-1993055"></a>

## base::internal::AbsWrapper

Source/ThirdParty/WebRTC/5414/Include/base/numerics/safe_math_shared_impl.h, строка 167 · function

```
T base::internal::AbsWrapper(T value)
```

AST · строки 167–169

```
168 Возвращает value < 0 ? -value : value
```

<a id="sym-1993056"></a>

## base::ObserverList::Iter::Iter

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 126 · function

```
base::ObserverList::Iter::Iter()
```

AST · строки 126–126

```
126 Инициализирует — : index_(0), max_index_(0)
126 Пустое тело функции.
```

<a id="sym-1993057"></a>

## base::ObserverList::Iter::Iter

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 128 · function

```
base::ObserverList::Iter::Iter(const ObserverList * list)
```

AST · строки 128–139

```
129 Инициализирует — : list_(const_cast<ObserverList*>(list)), index_(0), max_index_(list->policy_ == ObserverListPolicy::ALL ? std::numeric_limits<size_t>::max() : list->observers_.size())
134 Вызывает DCHECK(list)
135 Вызывает DCHECK(allow_reentrancy || list_.IsOnlyRemainingNode())
137 Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(list_->iteration_sequence_checker_)
138 Вызывает EnsureValidIndex()
```

<a id="sym-1993058"></a>

## base::ObserverList::Iter::~Iter

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 141 · function

```
base::ObserverList::Iter::~Iter()
```

AST · строки 141–144

```
142 Если (list_.IsOnlyRemainingNode())
143   Вызывает list_->Compact()
```

<a id="sym-1993059"></a>

## base::ObserverList::Iter::Iter

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 146 · function

```
base::ObserverList::Iter::Iter(const Iter & other)
```

AST · строки 146–150

```
147 Инициализирует — : index_(other.index_), max_index_(other.max_index_)
148 Если (other.list_)
149   Вызывает list_.SetList(other.list_.get())
```

<a id="sym-1993060"></a>

## base::ObserverList::Iter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 152 · function

```
Iter & base::ObserverList::Iter::operator =(const Iter & other)
```

Границы Ctags · строки 152–166

```
153 Если (&other == this)
154   Возвращает *this
156 Если (list_.IsOnlyRemainingNode())
157   Вызывает list_->Compact()
159 Вызывает list_.Invalidate()
160 Если (other.list_)
161   Вызывает list_.SetList(other.list_.get())
163 Записывает в index_ значение other.index_
164 Записывает в max_index_ значение other.max_index_
165 Возвращает *this
```

<a id="sym-1993061"></a>

## base::ObserverList::Iter::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 168 · function

```
bool base::ObserverList::Iter::operator ==(const Iter & other) const
```

AST · строки 168–171

```
169 Возвращает (is_end() && other.is_end()) || (list_.get() == other.list_.get() && index_ == other.index_)
```

<a id="sym-1993062"></a>

## base::ObserverList::Iter::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 173 · function

```
bool base::ObserverList::Iter::operator !=(const Iter & other) const
```

AST · строки 173–173

```
173 Возвращает !(*this == other)
```

<a id="sym-1993063"></a>

## base::ObserverList::Iter::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 175 · function

```
Iter & base::ObserverList::Iter::operator ++()
```

Границы Ctags · строки 175–181

```
176 Если (list_)
177   Операция — ++index_
178   Вызывает EnsureValidIndex()
180 Возвращает *this
```

<a id="sym-1993064"></a>

## base::ObserverList::Iter::operator ++

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 183 · function

```
Iter base::ObserverList::Iter::operator ++(int)
```

AST · строки 183–187

```
184 Объявляет — Iter it(*this);
185 Операция — ++(*this)
186 Возвращает it
```

<a id="sym-1993065"></a>

## base::ObserverList::Iter::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 189 · function

```
ObserverType * base::ObserverList::Iter::operator ->() const
```

AST · строки 189–193

```
190 Объявляет — ObserverType* const current = GetCurrent();
191 Вызывает DCHECK(current)
192 Возвращает current
```

<a id="sym-1993066"></a>

## base::ObserverList::Iter::operator *

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 195 · function

```
ObserverType & base::ObserverList::Iter::operator *() const
```

Границы Ctags · строки 195–199

```
196 Объявляет — ObserverType* const current = GetCurrent();
197 Вызывает DCHECK(current)
198 Возвращает *current
```

<a id="sym-1993067"></a>

## base::ObserverList::Iter::GetCurrent

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 204 · function

```
ObserverType * base::ObserverList::Iter::GetCurrent() const
```

AST · строки 204–209

```
205 Вызывает DCHECK(list_)
206 Вызывает DCHECK_LT(index_, clamped_max_index())
207 Возвращает ObserverStorageType::template Get<ObserverType>( list_->observers_[index_])
```

<a id="sym-1993068"></a>

## base::ObserverList::Iter::EnsureValidIndex

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 211 · function

```
void base::ObserverList::Iter::EnsureValidIndex()
```

AST · строки 211–218

```
212 Вызывает DCHECK(list_)
213 Объявляет — const size_t max_index = clamped_max_index();
214 Цикл с условием — while (index_ < max_index && list_->observers_[index_].IsMarkedForRemoval())
216   Операция — ++index_
```

<a id="sym-1993069"></a>

## base::ObserverList::Iter::clamped_max_index

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 220 · function

```
size_t base::ObserverList::Iter::clamped_max_index() const
```

AST · строки 220–222

```
221 Возвращает std::min(max_index_, list_->observers_.size())
```

<a id="sym-1993070"></a>

## base::ObserverList::Iter::is_end

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 224 · function

```
bool base::ObserverList::Iter::is_end() const
```

AST · строки 224–224

```
224 Возвращает !list_ || index_ == clamped_max_index()
```

<a id="sym-1993071"></a>

## base::ObserverList::begin

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 240 · function

```
const_iterator base::ObserverList::begin() const
```

AST · строки 240–243

```
242 Возвращает observers_.empty() ? const_iterator() : const_iterator(this)
```

<a id="sym-1993072"></a>

## base::ObserverList::end

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 245 · function

```
const_iterator base::ObserverList::end() const
```

Возвращает результат const_iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает const_iterator()
```

<a id="sym-1993073"></a>

## base::ObserverList::ObserverList

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 247 · function

```
base::ObserverList::ObserverList(ObserverListPolicy policy=ObserverListPolicy::ALL)
```

AST · строки 247–251

```
248 Инициализирует — : policy_(policy)
250 Вызывает DETACH_FROM_SEQUENCE(iteration_sequence_checker_)
```

<a id="sym-1993074"></a>

## base::ObserverList::ObserverList

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 252 · prototype

```
base::ObserverList::ObserverList(const ObserverList &)
```

Явное объявление · строки 252–252

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993075"></a>

## base::ObserverList::operator =

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 253 · prototype

```
ObserverList & base::ObserverList::operator =(const ObserverList &)
```

Явное объявление · строки 253–253

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993076"></a>

## base::ObserverList::~ObserverList

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 254 · function

```
base::ObserverList::~ObserverList()
```

AST · строки 254–265

```
256 Если (!live_iterators_.empty())
257   Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(iteration_sequence_checker_)
259 Цикл с условием — while (!live_iterators_.empty())
260   Вызывает live_iterators_.head()->value()->Invalidate()
261 Если (check_empty)
262   Вызывает Compact()
263   Операция — DCHECK(observers_.empty()) << "\n" << GetObserversCreationStackString()
```

<a id="sym-1993077"></a>

## base::ObserverList::AddObserver

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 272 · function

```
void base::ObserverList::AddObserver(ObserverType * obs)
```

AST · строки 272–280

```
273 Вызывает DCHECK(obs)
274 Если (HasObserver(obs))
275   Операция — NOTREACHED() << "Observers can only be added once!"
276   Завершает вызов без значения
278 Операция — observers_count_++
279 Вызывает observers_.emplace_back(ObserverStorageType(obs))
```

<a id="sym-1993078"></a>

## base::ObserverList::RemoveObserver

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 284 · function

```
void base::ObserverList::RemoveObserver(const ObserverType * obs)
```

AST · строки 284–298

```
285 Вызывает DCHECK(obs)
286 Объявляет — const auto it = ranges::find_if( observers_, [obs](const auto& o) { return o.IsEqual(obs); });
288 Если (it == observers_.end())
289   Завершает вызов без значения
290 Если (!it->IsMarkedForRemoval())
291   Операция — observers_count_--
292 Если (live_iterators_.empty())
293   Вызывает observers_.erase(it)
294 Иначе
295   Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(iteration_sequence_checker_)
296   Вызывает it->MarkForRemoval()
```

<a id="sym-1993079"></a>

## base::ObserverList::RemoveObserver::__anon68033ac80102

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 287 · function

```
base::ObserverList::RemoveObserver::__anon68033ac80102(const auto& o)
```

Лямбда AST · строки 287–287

```
287 Захват лямбды — [obs]
287 Возвращает o.IsEqual(obs)
```

<a id="sym-1993080"></a>

## base::ObserverList::HasObserver

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 301 · function

```
bool base::ObserverList::HasObserver(const ObserverType * obs) const
```

AST · строки 301–310

```
305 Если (obs == nullptr)
306   Возвращает false
307 Возвращает ranges::find_if(observers_, [obs](const auto& o) { return o.IsEqual(obs); }) != observers_.end()
```

<a id="sym-1993081"></a>

## base::ObserverList::HasObserver::__anon68033ac80202

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 307 · function

```
base::ObserverList::HasObserver::__anon68033ac80202(const auto& o)
```

Лямбда AST · строки 307–309

```
307 Захват лямбды — [obs]
308 Возвращает o.IsEqual(obs)
```

<a id="sym-1993082"></a>

## base::ObserverList::Clear

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 313 · function

```
void base::ObserverList::Clear()
```

AST · строки 313–322

```
314 Если (live_iterators_.empty())
315   Вызывает observers_.clear()
316 Иначе
317   Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(iteration_sequence_checker_)
318   Перебор — for (auto& observer : observers_)
319     Вызывает observer.MarkForRemoval()
321 Записывает в observers_count_ значение 0
```

<a id="sym-1993083"></a>

## base::ObserverList::empty

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 324 · function

```
bool base::ObserverList::empty() const
```

Возвращает результат применения оператора ! к observers_count_.

AST · строки 324–324

```
324 Возвращает !observers_count_
```

<a id="sym-1993084"></a>

## base::ObserverList::Compact

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 330 · function

```
void base::ObserverList::Compact()
```

AST · строки 330–339

```
333 Вызывает DETACH_FROM_SEQUENCE(iteration_sequence_checker_)
335 Вызывает observers_.erase( std::remove_if(observers_.begin(), observers_.end(), [](const auto& o) { return o.IsMarkedForRemoval(); }), observers_.end())
```

<a id="sym-1993085"></a>

## base::ObserverList::Compact::__anon68033ac80302

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 337 · function

```
base::ObserverList::Compact::__anon68033ac80302(const auto& o)
```

Лямбда AST · строки 337–337

```
337 Захват лямбды — []
337 Возвращает o.IsMarkedForRemoval()
```

<a id="sym-1993086"></a>

## base::ObserverList::GetObserversCreationStackString

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 341 · function

```
std::string base::ObserverList::GetObserversCreationStackString() const
```

AST · строки 341–353

```
342 Ветка препроцессора — #if EXPENSIVE_DCHECKS_ARE_ON()
343   Объявляет — std::string result;
344   Перебор — for (const auto& observer : observers_)
345     Обновляет result операцией += с observer.GetCreationStackString()
346     Обновляет result операцией += с "\n"
348   Возвращает result
349   Ветка препроцессора — #else
350     Возвращает "For observer stack traces, build with " "`enable_expensive_dchecks=true`."
```

<a id="sym-1993087"></a>

## base::ObserverList::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/observer_list.h, строка 363 · prototype

```
base::ObserverList::SEQUENCE_CHECKER(iteration_sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1993088"></a>

## base::internal::UncheckedObserverAdapter::UncheckedObserverAdapter

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 29 · function

```
base::internal::UncheckedObserverAdapter::UncheckedObserverAdapter(const void * observer)
```

AST · строки 29–30

```
30 Инициализирует — : ptr_(const_cast<void*>(observer))
30 Пустое тело функции.
```

<a id="sym-1993089"></a>

## base::internal::UncheckedObserverAdapter::UncheckedObserverAdapter

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 31 · prototype

```
base::internal::UncheckedObserverAdapter::UncheckedObserverAdapter(const UncheckedObserverAdapter &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993090"></a>

## base::internal::UncheckedObserverAdapter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 32 · prototype

```
UncheckedObserverAdapter & base::internal::UncheckedObserverAdapter::operator =(const UncheckedObserverAdapter &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993091"></a>

## base::internal::UncheckedObserverAdapter::UncheckedObserverAdapter

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 33 · prototype

```
base::internal::UncheckedObserverAdapter::UncheckedObserverAdapter(UncheckedObserverAdapter && other)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993092"></a>

## base::internal::UncheckedObserverAdapter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 34 · prototype

```
UncheckedObserverAdapter & base::internal::UncheckedObserverAdapter::operator =(UncheckedObserverAdapter && other)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1993093"></a>

## base::internal::UncheckedObserverAdapter::MarkForRemoval

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 37 · function

```
void base::internal::UncheckedObserverAdapter::MarkForRemoval()
```

Выполняет присваивание ptr_ из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в ptr_ значение nullptr
```

<a id="sym-1993094"></a>

## base::internal::UncheckedObserverAdapter::IsMarkedForRemoval

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 39 · function

```
bool base::internal::UncheckedObserverAdapter::IsMarkedForRemoval() const
```

Возвращает результат применения оператора ! к ptr_.

AST · строки 39–39

```
39 Возвращает !ptr_
```

<a id="sym-1993095"></a>

## base::internal::UncheckedObserverAdapter::IsEqual

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 40 · function

```
bool base::internal::UncheckedObserverAdapter::IsEqual(const void * rhs) const
```

Результат определяет оператор == для левого операнда ptr_ и правого операнда rhs.

AST · строки 40–40

```
40 Возвращает ptr_ == rhs
```

<a id="sym-1993096"></a>

## base::internal::UncheckedObserverAdapter::Get

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 43 · function

```
ObserverType * base::internal::UncheckedObserverAdapter::Get(const UncheckedObserverAdapter & adapter)
```

AST · строки 43–48

```
44 Операция — static_assert( !std::is_base_of<CheckedObserver, ObserverType>::value, "CheckedObserver classes must not use ObserverList<T>::Unchecked.");
47 Возвращает static_cast<ObserverType*>(adapter.ptr_)
```

<a id="sym-1993097"></a>

## base::internal::UncheckedObserverAdapter::GetCreationStackString

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 51 · function

```
std::string base::internal::UncheckedObserverAdapter::GetCreationStackString() const
```

Возвращает результат stack_.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает stack_.ToString()
```

<a id="sym-1993098"></a>

## base::internal::CheckedObserverAdapter::CheckedObserverAdapter

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 68 · prototype

```
base::internal::CheckedObserverAdapter::CheckedObserverAdapter(const CheckedObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993099"></a>

## base::internal::CheckedObserverAdapter::CheckedObserverAdapter

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 72 · prototype

```
base::internal::CheckedObserverAdapter::CheckedObserverAdapter(CheckedObserverAdapter && other)
```

Комментарий исходника

```
Move-only construction and assignment is required to store this in STL
types.
```

<a id="sym-1993100"></a>

## base::internal::CheckedObserverAdapter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 73 · prototype

```
CheckedObserverAdapter & base::internal::CheckedObserverAdapter::operator =(CheckedObserverAdapter && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993101"></a>

## base::internal::CheckedObserverAdapter::CheckedObserverAdapter

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 74 · prototype

```
base::internal::CheckedObserverAdapter::CheckedObserverAdapter(const CheckedObserverAdapter &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993102"></a>

## base::internal::CheckedObserverAdapter::operator =

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 75 · prototype

```
CheckedObserverAdapter & base::internal::CheckedObserverAdapter::operator =(const CheckedObserverAdapter &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993103"></a>

## base::internal::CheckedObserverAdapter::~CheckedObserverAdapter

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 76 · prototype

```
base::internal::CheckedObserverAdapter::~CheckedObserverAdapter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993104"></a>

## base::internal::CheckedObserverAdapter::MarkForRemoval

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 78 · function

```
void base::internal::CheckedObserverAdapter::MarkForRemoval()
```

AST · строки 78–81

```
79 Вызывает DCHECK(weak_ptr_)
80 Записывает в weak_ptr_ значение nullptr
```

<a id="sym-1993105"></a>

## base::internal::CheckedObserverAdapter::IsMarkedForRemoval

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 83 · function

```
bool base::internal::CheckedObserverAdapter::IsMarkedForRemoval() const
```

AST · строки 83–92

```
90 Вызывает CHECK(!weak_ptr_.WasInvalidated())
91 Возвращает weak_ptr_ == nullptr
```

<a id="sym-1993106"></a>

## base::internal::CheckedObserverAdapter::IsEqual

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 94 · function

```
bool base::internal::CheckedObserverAdapter::IsEqual(const CheckedObserver * rhs) const
```

AST · строки 94–98

```
97 Возвращает weak_ptr_.get() == rhs
```

<a id="sym-1993107"></a>

## base::internal::CheckedObserverAdapter::Get

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 101 · function

```
ObserverType * base::internal::CheckedObserverAdapter::Get(const CheckedObserverAdapter & adapter)
```

AST · строки 101–108

```
102 Операция — static_assert( std::is_base_of<CheckedObserver, ObserverType>::value, "Observers should inherit from base::CheckedObserver. " "Use ObserverList<T>::Unchecked to observe with raw pointers.");
106 Вызывает DCHECK(adapter.weak_ptr_)
107 Возвращает static_cast<ObserverType*>(adapter.weak_ptr_.get())
```

<a id="sym-1993108"></a>

## base::internal::CheckedObserverAdapter::GetCreationStackString

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 111 · function

```
std::string base::internal::CheckedObserverAdapter::GetCreationStackString() const
```

Возвращает результат stack_.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает stack_.ToString()
```

<a id="sym-1993109"></a>

## base::internal::WeakLinkNode::WeakLinkNode

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 129 · prototype

```
base::internal::WeakLinkNode::WeakLinkNode()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993110"></a>

## base::internal::WeakLinkNode::WeakLinkNode

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 130 · function

```
base::internal::WeakLinkNode::WeakLinkNode(ObserverList * list)
```

Передаёт управление SetList с аргументами list. Сам вызов записан как отдельная инструкция.

AST · строки 130–130

```
130 Вызывает SetList(list)
```

<a id="sym-1993111"></a>

## base::internal::WeakLinkNode::WeakLinkNode

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 131 · prototype

```
base::internal::WeakLinkNode::WeakLinkNode(const WeakLinkNode &)
```

Явное объявление · строки 131–131

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993112"></a>

## base::internal::WeakLinkNode::operator =

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 132 · prototype

```
WeakLinkNode & base::internal::WeakLinkNode::operator =(const WeakLinkNode &)
```

Явное объявление · строки 132–132

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993113"></a>

## base::internal::WeakLinkNode::~WeakLinkNode

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 134 · function

```
base::internal::WeakLinkNode::~WeakLinkNode()
```

Передаёт управление Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–134

```
134 Вызывает Invalidate()
```

<a id="sym-1993114"></a>

## base::internal::WeakLinkNode::IsOnlyRemainingNode

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 136 · function

```
bool base::internal::WeakLinkNode::IsOnlyRemainingNode() const
```

AST · строки 136–139

```
137 Возвращает list_ && list_->live_iterators_.head() == list_->live_iterators_.tail()
```

<a id="sym-1993115"></a>

## base::internal::WeakLinkNode::SetList

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 141 · function

```
void base::internal::WeakLinkNode::SetList(ObserverList * list)
```

AST · строки 141–146

```
142 Вызывает DCHECK(!list_)
143 Вызывает DCHECK(list)
144 Записывает в list_ значение list
145 Вызывает list_->live_iterators_.Append(this)
```

<a id="sym-1993116"></a>

## base::internal::WeakLinkNode::Invalidate

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 148 · function

```
void base::internal::WeakLinkNode::Invalidate()
```

AST · строки 148–153

```
149 Если (list_)
150   Записывает в list_ значение nullptr
151   Вызывает this->RemoveFromList()
```

<a id="sym-1993117"></a>

## base::internal::WeakLinkNode::get

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 155 · function

```
ObserverList * base::internal::WeakLinkNode::get() const
```

AST · строки 155–159

```
156 Если (list_)
157   Вызывает DCHECK_CALLED_ON_VALID_SEQUENCE(list_->iteration_sequence_checker_)
158 Возвращает list_
```

<a id="sym-1993118"></a>

## base::internal::WeakLinkNode::operator ->

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 160 · function

```
ObserverList * base::internal::WeakLinkNode::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает get()
```

<a id="sym-1993119"></a>

## base::internal::WeakLinkNode::operator bool

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_internal.h, строка 161 · function

```
base::internal::WeakLinkNode::operator bool() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161–161

```
161 Возвращает get()
```

<a id="sym-1993120"></a>

## base::internal::ObserverListThreadSafeBase::ObserverListThreadSafeBase

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 63 · prototype

```
base::internal::ObserverListThreadSafeBase::ObserverListThreadSafeBase()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993121"></a>

## base::internal::ObserverListThreadSafeBase::ObserverListThreadSafeBase

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 64 · prototype

```
base::internal::ObserverListThreadSafeBase::ObserverListThreadSafeBase(const ObserverListThreadSafeBase &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993122"></a>

## base::internal::ObserverListThreadSafeBase::operator =

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 65 · prototype

```
ObserverListThreadSafeBase & base::internal::ObserverListThreadSafeBase::operator =(const ObserverListThreadSafeBase &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993123"></a>

## base::internal::ObserverListThreadSafeBase::Dispatcher::Run

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 74 · function

```
void base::internal::ObserverListThreadSafeBase::Dispatcher::Run(void (ReceiverType::* m)(Params...),Params...params,ObserverType * obj)
```

AST с фрагментами · строки 74–78

```
77 Вызывает (obj->*m)(std::forward<Params>(params)...)
```

<a id="sym-1993124"></a>

## base::internal::ObserverListThreadSafeBase::NotificationDataBase::NotificationDataBase

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 82 · function

```
base::internal::ObserverListThreadSafeBase::NotificationDataBase::NotificationDataBase(void * observer_list_in,const Location & from_here_in)
```

AST · строки 82–83

```
83 Инициализирует — : observer_list(observer_list_in), from_here(from_here_in)
83 Пустое тело функции.
```

<a id="sym-1993125"></a>

## base::internal::ObserverListThreadSafeBase::~ObserverListThreadSafeBase

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 89 · prototype

```
base::internal::ObserverListThreadSafeBase::~ObserverListThreadSafeBase()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993126"></a>

## base::ObserverListThreadSafe::ObserverListThreadSafe

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 112 · prototype

```
base::ObserverListThreadSafe::ObserverListThreadSafe()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993127"></a>

## base::ObserverListThreadSafe::ObserverListThreadSafe

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 113 · function

```
base::ObserverListThreadSafe::ObserverListThreadSafe(ObserverListPolicy policy)
```

AST · строки 113–114

```
114 Инициализирует — : policy_(policy)
114 Пустое тело функции.
```

<a id="sym-1993128"></a>

## base::ObserverListThreadSafe::ObserverListThreadSafe

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 115 · prototype

```
base::ObserverListThreadSafe::ObserverListThreadSafe(const ObserverListThreadSafe &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993129"></a>

## base::ObserverListThreadSafe::operator =

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 116 · prototype

```
ObserverListThreadSafe & base::ObserverListThreadSafe::operator =(const ObserverListThreadSafe &)
```

Явное объявление · строки 116–116

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993130"></a>

## base::ObserverListThreadSafe::AddObserver

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 119 · function

```
AddObserverResult base::ObserverListThreadSafe::AddObserver(ObserverType * observer)
```

AST · строки 119–166

```
120 Операция — DCHECK(SequencedTaskRunnerHandle::IsSet()) << "An observer can only be registered when SequencedTaskRunnerHandle " "is set. If this is in a unit test, you're likely merely missing a " "base::test::(SingleThread)TaskEnvironment in your fixture. " "Otherwise, try running this code on a named thread (main/UI/IO) or " "from a task posted to a base::SequencedTaskRunner or " "base::SingleThreadTaskRunner."
128 Объявляет — AutoLock auto_lock(lock_);
130 Объявляет — bool was_empty = observers_.empty();
133 Вызывает DCHECK(!Contains(observers_, observer))
134 Объявляет — const scoped_refptr<SequencedTaskRunner> task_runner = SequencedTaskRunnerHandle::Get();
139 Объявляет — const size_t observer_id = ++observer_id_counter_;
140 Объявляет — ObserverTaskRunnerInfo task_info = {task_runner, observer_id};
141 Записывает в observers_[observer] значение std::move(task_info)
148 Если (policy_ == ObserverListPolicy::ALL)
149   Объявляет — const NotificationDataBase* current_notification = tls_current_notification_.Get().Get();
151   Если (current_notification && current_notification->observer_list == this)
152     Объявляет — const NotificationData* notification_data = static_cast<const NotificationData*>(current_notification);
154     Вызывает task_runner->PostTask( current_notification->from_here, BindOnce(&ObserverListThreadSafe<ObserverType>::NotifyWrapper, this, UnsafeDanglingUntriaged(observer), NotificationData(this, observer_id, current_notification->from_here, notification_data->method)))
164 Возвращает was_empty ? AddObserverResult::kBecameNonEmpty : AddObserverResult::kWasAlreadyNonEmpty
```

<a id="sym-1993131"></a>

## base::ObserverListThreadSafe::RemoveObserver

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 173 · function

```
RemoveObserverResult base::ObserverListThreadSafe::RemoveObserver(ObserverType * observer)
```

AST · строки 173–178

```
174 Объявляет — AutoLock auto_lock(lock_);
175 Вызывает observers_.erase(observer)
176 Возвращает observers_.empty() ? RemoveObserverResult::kWasOrBecameEmpty : RemoveObserverResult::kRemainsNonEmpty
```

<a id="sym-1993132"></a>

## base::ObserverListThreadSafe::AssertEmpty

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 181 · function

```
void base::ObserverListThreadSafe::AssertEmpty() const
```

AST · строки 181–186

```
182 Ветка препроцессора — #if DCHECK_IS_ON()
183   Объявляет — AutoLock auto_lock(lock_);
184   Вызывает DCHECK(observers_.empty())
```

<a id="sym-1993133"></a>

## base::ObserverListThreadSafe::Notify

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 193 · function

```
void base::ObserverListThreadSafe::Notify(const Location & from_here,Method m,Params &&...params)
```

AST · строки 193–207

```
194 Объявляет — RepeatingCallback<void(ObserverType*)> method = BindRepeating(&Dispatcher<ObserverType, Method>::Run, m, std::forward<Params>(params)...);
198 Объявляет — AutoLock lock(lock_);
199 Перебор — for (const auto& observer : observers_)
200   Вызывает observer.second.task_runner->PostTask( from_here, BindOnce(&ObserverListThreadSafe<ObserverType>::NotifyWrapper, this, base::UnsafeDanglingUntriaged(observer.first), NotificationData(this, observer.second.observer_id, from_here, method)))
```

<a id="sym-1993134"></a>

## base::ObserverListThreadSafe::NotificationData::NotificationData

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 213 · function

```
base::ObserverListThreadSafe::NotificationData::NotificationData(ObserverListThreadSafe * observer_list_in,size_t observer_id_in,const Location & from_here_in,const RepeatingCallback<void (ObserverType *)> & method_in)
```

AST · строки 213–219

```
217 Инициализирует — : NotificationDataBase(observer_list_in, from_here_in), method(method_in), observer_id(observer_id_in)
219 Пустое тело функции.
```

<a id="sym-1993135"></a>

## base::ObserverListThreadSafe::~ObserverListThreadSafe

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 225 · prototype

```
base::ObserverListThreadSafe::~ObserverListThreadSafe()
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993136"></a>

## base::ObserverListThreadSafe::NotifyWrapper

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 227 · function

```
void base::ObserverListThreadSafe::NotifyWrapper(ObserverType * observer,const NotificationData & notification)
```

AST · строки 227–259

```
230 Объявляет — AutoLock auto_lock(lock_);
233 Вызывает DCHECK_EQ(notification.observer_list, this)
234 Объявляет — auto it = observers_.find(observer);
235 Если (it == observers_.end() || it->second.observer_id != notification.observer_id)
237   Завершает вызов без значения
239 Вызывает DCHECK(it->second.task_runner->RunsTasksInCurrentSequence())
248 Объявляет — auto& tls_current_notification = tls_current_notification_.Get();
249 Объявляет — const NotificationDataBase* const previous_notification = tls_current_notification.Get();
251 Вызывает tls_current_notification.Set(&notification)
254 Вызывает notification.method.Run(observer)
258 Вызывает tls_current_notification.Set(previous_notification)
```

<a id="sym-1993137"></a>

## base::ObserverListThreadSafe::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 265 · prototype

```
size_t observer_id_counter_ base::ObserverListThreadSafe::GUARDED_BY(lock_)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993138"></a>

## base::ObserverListThreadSafe::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_threadsafe.h, строка 275 · prototype

```
std::unordered_map<ObserverType *,ObserverTaskRunnerInfo> observers_ base::ObserverListThreadSafe::GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1993139"></a>

## base::CheckedObserver::CheckedObserver

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_types.h, строка 28 · prototype

```
base::CheckedObserver::CheckedObserver()
```

Вхождение вызова · строки 28–28

```
28 В теле другой функции вызывается CheckedObserver(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993140"></a>

## base::CheckedObserver::CheckedObserver

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_types.h, строка 29 · prototype

```
base::CheckedObserver::CheckedObserver(const CheckedObserver &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993141"></a>

## base::CheckedObserver::operator =

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_types.h, строка 30 · prototype

```
CheckedObserver & base::CheckedObserver::operator =(const CheckedObserver &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993142"></a>

## base::CheckedObserver::~CheckedObserver

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_types.h, строка 32 · prototype

```
base::CheckedObserver::~CheckedObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993143"></a>

## base::CheckedObserver::IsInObserverList

Source/ThirdParty/WebRTC/5414/Include/base/observer_list_types.h, строка 36 · prototype

```
bool base::CheckedObserver::IsInObserverList() const
```

Комментарий исходника

```
Returns whether |this| is in any ObserverList. Subclasses can CHECK() this
in their destructor to obtain a nicer stacktrace.
```

<a id="sym-1993144"></a>

## base::OneShotEvent::OneShotEvent

Source/ThirdParty/WebRTC/5414/Include/base/one_shot_event.h, строка 34 · prototype

```
base::OneShotEvent::OneShotEvent()
```

Вхождение вызова · строки 34–34

```
34 В теле другой функции вызывается OneShotEvent(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993145"></a>

## base::OneShotEvent::OneShotEvent

Source/ThirdParty/WebRTC/5414/Include/base/one_shot_event.h, строка 39 · prototype

```
base::OneShotEvent::OneShotEvent(bool signaled)
```

Комментарий исходника

```
Use the following constructor to create an already signaled event. This is
useful if you construct the event on a different thread from where it is
used, in which case it is not possible to call Signal() just after
construction.
```

<a id="sym-1993146"></a>

## base::OneShotEvent::~OneShotEvent

Source/ThirdParty/WebRTC/5414/Include/base/one_shot_event.h, строка 40 · prototype

```
base::OneShotEvent::~OneShotEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993147"></a>

## base::OneShotEvent::is_signaled

Source/ThirdParty/WebRTC/5414/Include/base/one_shot_event.h, строка 45 · function

```
bool base::OneShotEvent::is_signaled() const
```

AST · строки 45–48

```
46 Вызывает DCHECK(thread_checker_.CalledOnValidThread())
47 Возвращает signaled_
```

<a id="sym-1993148"></a>

## base::OneShotEvent::Signal

Source/ThirdParty/WebRTC/5414/Include/base/one_shot_event.h, строка 54 · prototype

```
void base::OneShotEvent::Signal()
```

Комментарий исходника

```
Causes is_signaled() to return true and all tasks to be posted to their
corresponding task runners in the FIFO order. Note that tasks posted to
different SingleThreadTaskRunners may still execute in arbitrary order.
This method must only be called once.
```

<a id="sym-1993149"></a>

## base::OneShotEvent::Post

Source/ThirdParty/WebRTC/5414/Include/base/one_shot_event.h, строка 72 · prototype

```
void base::OneShotEvent::Post(const Location & from_here,OnceClosure task,scoped_refptr<SingleThreadTaskRunner> runner=ThreadTaskRunnerHandle::Get ()) const
```

Комментарий исходника

```
Scheduled |task| to be called on |runner| after is_signaled()
becomes true. If called with |delay|, then the task will happen
(roughly) |delay| after is_signaled(), *not* |delay| after the
post. Inside |task|, if this OneShotEvent is still alive,
CHECK(is_signaled()) will never fail (which implies that
OneShotEvent::Reset() doesn't exist).

If |*this| is destroyed before being released, none of these
tasks will be executed.

Tasks are posted in FIFO order, however, tasks posted to different
SingleThreadTaskRunners may still execute in an arbitrary order. Tasks will
never be called on the current thread before this function returns.  Beware
that there's no simple way to wait for all tasks on a OneShotEvent to
complete, so it's almost never safe to use base::Unretained() when creating
one.
```

<a id="sym-1993150"></a>

## base::OneShotEvent::PostDelayed

Source/ThirdParty/WebRTC/5414/Include/base/one_shot_event.h, строка 76 · prototype

```
void base::OneShotEvent::PostDelayed(const Location & from_here,OnceClosure task,const TimeDelta & delay) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993151"></a>

## base::OneShotEvent::PostImpl

Source/ThirdParty/WebRTC/5414/Include/base/one_shot_event.h, строка 83 · prototype

```
void base::OneShotEvent::PostImpl(const Location & from_here,OnceClosure task,scoped_refptr<SingleThreadTaskRunner> runner,const TimeDelta & delay) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993152"></a>

## futimes

Source/ThirdParty/WebRTC/5414/Include/base/os_compat_android.h, строка 13 · prototype

```
int futimes(int fd,const struct timeval tv[2])
```

Комментарий исходника

```
Not implemented in Bionic.
```

<a id="sym-1993153"></a>

## mkdtemp

Source/ThirdParty/WebRTC/5414/Include/base/os_compat_android.h, строка 16 · prototype

```
char * mkdtemp(char * path)
```

Комментарий исходника

```
Not exposed or implemented in Bionic.
```

<a id="sym-1993154"></a>

## timegm

Source/ThirdParty/WebRTC/5414/Include/base/os_compat_android.h, строка 19 · prototype

```
time_t timegm(struct tm * const t)
```

Комментарий исходника

```
Android has no timegm().
```

<a id="sym-1993155"></a>

## timegm

Source/ThirdParty/WebRTC/5414/Include/base/os_compat_nacl.h, строка 12 · prototype

```
time_t timegm(struct tm * const t)
```

Комментарий исходника

```
NaCl has no timegm().
```

<a id="sym-1993156"></a>

## base::any_of

Source/ThirdParty/WebRTC/5414/Include/base/parameter_pack.h, строка 19 · function

```
bool base::any_of(std::initializer_list<bool> ilist)
```

Возвращает результат base::Contains с аргументами ilist, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–21

```
20 Возвращает base::Contains(ilist, true)
```

<a id="sym-1993157"></a>

## base::all_of

Source/ThirdParty/WebRTC/5414/Include/base/parameter_pack.h, строка 24 · function

```
bool base::all_of(std::initializer_list<bool> ilist)
```

AST · строки 24–26

```
25 Возвращает !base::Contains(ilist, false)
```

<a id="sym-1993158"></a>

## base::count

Source/ThirdParty/WebRTC/5414/Include/base/parameter_pack.h, строка 31 · function

```
size_t base::count(std::initializer_list<T> ilist,T value)
```

AST · строки 31–37

```
32 Объявляет — size_t c = 0;
33 Перебор — for (const auto& v : ilist)
34   Обновляет c операцией += с (v == value)
36 Возвращает c
```

<a id="sym-1993159"></a>

## base::ParameterPack::IndexInPack

Source/ThirdParty/WebRTC/5414/Include/base/parameter_pack.h, строка 61 · function

```
size_t base::ParameterPack::IndexInPack()
```

AST · строки 61–69

```
62 Объявляет — size_t index = 0;
63 Перебор — for (bool value : {std::is_same<Type, Ts>::value...})
64   Если (value)
65     Возвращает index
66   Операция — index++
68 Возвращает pack_npos
```

<a id="sym-1993160"></a>

## base::PathService::Get

Source/ThirdParty/WebRTC/5414/Include/base/path_service.h, строка 26 · prototype

```
bool base::PathService::Get(int key,FilePath * path)
```

Комментарий исходника

```
Populates |path| with a special directory or file. Returns true on success,
in which case |path| is guaranteed to have a non-empty value. On failure,
|path| will not be changed.
```

<a id="sym-1993161"></a>

## base::PathService::CheckedGet

Source/ThirdParty/WebRTC/5414/Include/base/path_service.h, строка 29 · prototype

```
FilePath base::PathService::CheckedGet(int key)
```

Комментарий исходника

```
Returns the corresponding path; CHECKs that the operation succeeds.
```

<a id="sym-1993162"></a>

## base::PathService::Override

Source/ThirdParty/WebRTC/5414/Include/base/path_service.h, строка 44 · prototype

```
bool base::PathService::Override(int key,const FilePath & path)
```

Комментарий исходника

```
Overrides the path to a special directory or file.  This cannot be used to
change the value of DIR_CURRENT, but that should be obvious.  Also, if the
path specifies a directory that does not exist, the directory will be
created by this method.  This method returns true if successful.

If the given path is relative, then it will be resolved against
DIR_CURRENT.

WARNING: Consumers of PathService::Get may expect paths to be constant
over the lifetime of the app, so this method should be used with caution.

Unit tests generally should use ScopedPathOverride instead. Overrides from
one test should not carry over to another.
```

<a id="sym-1993163"></a>

## base::PathService::OverrideAndCreateIfNeeded

Source/ThirdParty/WebRTC/5414/Include/base/path_service.h, строка 55 · prototype

```
bool base::PathService::OverrideAndCreateIfNeeded(int key,const FilePath & path,bool is_absolute,bool create)
```

Комментарий исходника

```
This function does the same as PathService::Override but it takes extra
parameters:
- |is_absolute| indicates that |path| has already been expanded into an
absolute path, otherwise MakeAbsoluteFilePath() will be used. This is
useful to override paths that may not exist yet, since MakeAbsoluteFilePath
fails for those. Note that MakeAbsoluteFilePath also expands symbolic
links, even if path.IsAbsolute() is already true.
- |create| guides whether the directory to be overriden must
be created in case it doesn't exist already.
```

<a id="sym-1993164"></a>

## base::PathService::RegisterProvider

Source/ThirdParty/WebRTC/5414/Include/base/path_service.h, строка 72 · prototype

```
void base::PathService::RegisterProvider(ProviderFunc provider,int key_start,int key_end)
```

Комментарий исходника

```
Call to register a path provider.  You must specify the range "[key_start,
key_end)" of supported path keys.
```

<a id="sym-1993165"></a>

## base::PathService::DisableCache

Source/ThirdParty/WebRTC/5414/Include/base/path_service.h, строка 77 · prototype

```
void base::PathService::DisableCache()
```

Комментарий исходника

```
Disable internal cache.
```

<a id="sym-1993166"></a>

## base::PathService::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/path_service.h, строка 81 · prototype

```
base::PathService::FRIEND_TEST_ALL_PREFIXES(PathServiceTest,RemoveOverride)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1993167"></a>

## base::PathService::RemoveOverrideForTests

Source/ThirdParty/WebRTC/5414/Include/base/path_service.h, строка 85 · prototype

```
bool base::PathService::RemoveOverrideForTests(int key)
```

Комментарий исходника

```
Removes an override for a special directory or file. Returns true if there
was an override to remove or false if none was present.
```

<a id="sym-1993168"></a>

## base::PathService::IsOverriddenForTests

Source/ThirdParty/WebRTC/5414/Include/base/path_service.h, строка 88 · prototype

```
bool base::PathService::IsOverriddenForTests(int key)
```

Комментарий исходника

```
Returns whether an override is present for a special directory or file.
```

<a id="sym-1993169"></a>

## base::PendingTask::PendingTask

Source/ThirdParty/WebRTC/5414/Include/base/pending_task.h, строка 26 · prototype

```
base::PendingTask::PendingTask()
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается PendingTask(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993170"></a>

## base::PendingTask::PendingTask

Source/ThirdParty/WebRTC/5414/Include/base/pending_task.h, строка 27 · prototype

```
base::PendingTask::PendingTask(const Location & posted_from,OnceClosure task,TimeTicks queue_time=TimeTicks (),TimeTicks delayed_run_time=TimeTicks (),TimeDelta leeway=TimeDelta (),subtle::DelayPolicy delay_policy=subtle::DelayPolicy::kFlexibleNoSooner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993171"></a>

## base::PendingTask::PendingTask

Source/ThirdParty/WebRTC/5414/Include/base/pending_task.h, строка 34 · prototype

```
base::PendingTask::PendingTask(PendingTask && other)
```

Вхождение вызова · строки 34–34

```
34 В теле другой функции вызывается PendingTask(PendingTask&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993172"></a>

## base::PendingTask::~PendingTask

Source/ThirdParty/WebRTC/5414/Include/base/pending_task.h, строка 35 · prototype

```
base::PendingTask::~PendingTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993173"></a>

## base::PendingTask::operator =

Source/ThirdParty/WebRTC/5414/Include/base/pending_task.h, строка 37 · prototype

```
PendingTask & base::PendingTask::operator =(PendingTask && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993174"></a>

## base::PendingTask::GetDesiredExecutionTime

Source/ThirdParty/WebRTC/5414/Include/base/pending_task.h, строка 41 · prototype

```
base::TimeTicks base::PendingTask::GetDesiredExecutionTime() const
```

Комментарий исходника

```
Returns the time at which this task should run. This is |delayed_run_time|
for a delayed task, |queue_time| otherwise.
```

<a id="sym-1993175"></a>

## base::PendingTask::earliest_delayed_run_time

Source/ThirdParty/WebRTC/5414/Include/base/pending_task.h, строка 43 · prototype

```
TimeTicks base::PendingTask::earliest_delayed_run_time() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993176"></a>

## base::PendingTask::latest_delayed_run_time

Source/ThirdParty/WebRTC/5414/Include/base/pending_task.h, строка 44 · prototype

```
TimeTicks base::PendingTask::latest_delayed_run_time() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993177"></a>

## base::PickleIterator::PickleIterator

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 29 · function

```
base::PickleIterator::PickleIterator()
```

AST · строки 29–29

```
29 Инициализирует — : payload_(nullptr), read_index_(0), end_index_(0)
29 Пустое тело функции.
```

<a id="sym-1993178"></a>

## base::PickleIterator::PickleIterator

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 30 · prototype

```
base::PickleIterator::PickleIterator(const Pickle & pickle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993179"></a>

## base::PickleIterator::ReadBool

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 37 · prototype

```
bool base::PickleIterator::ReadBool(bool * result)
```

Комментарий исходника

```
Methods for reading the payload of the Pickle. To read from the start of
the Pickle, create a PickleIterator from a Pickle. If successful, these
methods return true. Otherwise, false is returned to indicate that the
result could not be extracted. It is not possible to read from the iterator
after that.
```

<a id="sym-1993180"></a>

## base::PickleIterator::ReadInt

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 38 · prototype

```
bool base::PickleIterator::ReadInt(int * result)
```

Комментарий исходника

```
Methods for reading the payload of the Pickle. To read from the start of
the Pickle, create a PickleIterator from a Pickle. If successful, these
methods return true. Otherwise, false is returned to indicate that the
result could not be extracted. It is not possible to read from the iterator
after that.
```

<a id="sym-1993181"></a>

## base::PickleIterator::ReadLong

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 39 · prototype

```
bool base::PickleIterator::ReadLong(long * result)
```

Комментарий исходника

```
Methods for reading the payload of the Pickle. To read from the start of
the Pickle, create a PickleIterator from a Pickle. If successful, these
methods return true. Otherwise, false is returned to indicate that the
result could not be extracted. It is not possible to read from the iterator
after that.
```

<a id="sym-1993182"></a>

## base::PickleIterator::ReadUInt16

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 40 · prototype

```
bool base::PickleIterator::ReadUInt16(uint16_t * result)
```

Комментарий исходника

```
Methods for reading the payload of the Pickle. To read from the start of
the Pickle, create a PickleIterator from a Pickle. If successful, these
methods return true. Otherwise, false is returned to indicate that the
result could not be extracted. It is not possible to read from the iterator
after that.
```

<a id="sym-1993183"></a>

## base::PickleIterator::ReadUInt32

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 41 · prototype

```
bool base::PickleIterator::ReadUInt32(uint32_t * result)
```

Комментарий исходника

```
Methods for reading the payload of the Pickle. To read from the start of
the Pickle, create a PickleIterator from a Pickle. If successful, these
methods return true. Otherwise, false is returned to indicate that the
result could not be extracted. It is not possible to read from the iterator
after that.
```

<a id="sym-1993184"></a>

## base::PickleIterator::ReadInt64

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 42 · prototype

```
bool base::PickleIterator::ReadInt64(int64_t * result)
```

Комментарий исходника

```
Methods for reading the payload of the Pickle. To read from the start of
the Pickle, create a PickleIterator from a Pickle. If successful, these
methods return true. Otherwise, false is returned to indicate that the
result could not be extracted. It is not possible to read from the iterator
after that.
```

<a id="sym-1993185"></a>

## base::PickleIterator::ReadUInt64

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 43 · prototype

```
bool base::PickleIterator::ReadUInt64(uint64_t * result)
```

Комментарий исходника

```
Methods for reading the payload of the Pickle. To read from the start of
the Pickle, create a PickleIterator from a Pickle. If successful, these
methods return true. Otherwise, false is returned to indicate that the
result could not be extracted. It is not possible to read from the iterator
after that.
```

<a id="sym-1993186"></a>

## base::PickleIterator::ReadFloat

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 44 · prototype

```
bool base::PickleIterator::ReadFloat(float * result)
```

Комментарий исходника

```
Methods for reading the payload of the Pickle. To read from the start of
the Pickle, create a PickleIterator from a Pickle. If successful, these
methods return true. Otherwise, false is returned to indicate that the
result could not be extracted. It is not possible to read from the iterator
after that.
```

<a id="sym-1993187"></a>

## base::PickleIterator::ReadDouble

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 45 · prototype

```
bool base::PickleIterator::ReadDouble(double * result)
```

Комментарий исходника

```
Methods for reading the payload of the Pickle. To read from the start of
the Pickle, create a PickleIterator from a Pickle. If successful, these
methods return true. Otherwise, false is returned to indicate that the
result could not be extracted. It is not possible to read from the iterator
after that.
```

<a id="sym-1993188"></a>

## base::PickleIterator::ReadString

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 46 · prototype

```
bool base::PickleIterator::ReadString(std::string * result)
```

Комментарий исходника

```
Methods for reading the payload of the Pickle. To read from the start of
the Pickle, create a PickleIterator from a Pickle. If successful, these
methods return true. Otherwise, false is returned to indicate that the
result could not be extracted. It is not possible to read from the iterator
after that.
```

<a id="sym-1993189"></a>

## base::PickleIterator::ReadStringPiece

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 48 · prototype

```
bool base::PickleIterator::ReadStringPiece(StringPiece * result)
```

Комментарий исходника

```
The StringPiece data will only be valid for the lifetime of the message.
```

<a id="sym-1993190"></a>

## base::PickleIterator::ReadString16

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 49 · prototype

```
bool base::PickleIterator::ReadString16(std::u16string * result)
```

Комментарий исходника

```
The StringPiece data will only be valid for the lifetime of the message.
```

<a id="sym-1993191"></a>

## base::PickleIterator::ReadStringPiece16

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 51 · prototype

```
bool base::PickleIterator::ReadStringPiece16(StringPiece16 * result)
```

Комментарий исходника

```
The StringPiece16 data will only be valid for the lifetime of the message.
```

<a id="sym-1993192"></a>

## base::PickleIterator::ReadData

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 57 · prototype

```
bool base::PickleIterator::ReadData(const char ** data,size_t * length)
```

Комментарий исходника

```
A pointer to the data will be placed in |*data|, and the length will be
placed in |*length|. The pointer placed into |*data| points into the
message's buffer so it will be scoped to the lifetime of the message (or
until the message data is mutated). Do not keep the pointer around!
```

<a id="sym-1993193"></a>

## base::PickleIterator::ReadData

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 60 · prototype

```
bool base::PickleIterator::ReadData(base::span<const uint8_t> * data)
```

Комментарий исходника

```
Similar, but using base::span for convenience.
```

<a id="sym-1993194"></a>

## base::PickleIterator::ReadBytes

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 67 · prototype

```
bool base::PickleIterator::ReadBytes(const char ** data,size_t length)
```

Комментарий исходника

```
A pointer to the data will be placed in |*data|. The caller specifies the
number of bytes to read, and ReadBytes will validate this length. The
pointer placed into |*data| points into the message's buffer so it will be
scoped to the lifetime of the message (or until the message data is
mutated). Do not keep the pointer around!
```

<a id="sym-1993195"></a>

## base::PickleIterator::ReadLength

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 71 · function

```
bool base::PickleIterator::ReadLength(size_t * result)
```

AST · строки 71–77

```
72 Объявляет — int result_int;
73 Если (!ReadInt(&result_int) || result_int < 0)
74   Возвращает false
75 Записывает в *result значение static_cast<size_t>(result_int)
76 Возвращает true
```

<a id="sym-1993196"></a>

## base::PickleIterator::SkipBytes

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 81 · function

```
bool base::PickleIterator::SkipBytes(size_t num_bytes)
```

AST · строки 81–83

```
82 Возвращает !!GetReadPointerAndAdvance(num_bytes)
```

<a id="sym-1993197"></a>

## base::PickleIterator::ReachedEnd

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 85 · function

```
bool base::PickleIterator::ReachedEnd() const
```

Результат определяет оператор == для левого операнда read_index_ и правого операнда end_index_.

AST · строки 85–85

```
85 Возвращает read_index_ == end_index_
```

<a id="sym-1993198"></a>

## base::PickleIterator::ReadBuiltinType

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 90 · prototype

```
bool base::PickleIterator::ReadBuiltinType(Type * result)
```

Комментарий исходника

```
Read Type from Pickle.
```

<a id="sym-1993199"></a>

## base::PickleIterator::Advance

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 94 · prototype

```
void base::PickleIterator::Advance(size_t size)
```

Комментарий исходника

```
Advance read_index_ but do not allow it to exceed end_index_.
Keeps read_index_ aligned.
```

<a id="sym-1993200"></a>

## base::PickleIterator::GetReadPointerAndAdvance

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 98 · prototype

```
const char * base::PickleIterator::GetReadPointerAndAdvance()
```

Комментарий исходника

```
Get read pointer for Type and advance read pointer.
```

<a id="sym-1993201"></a>

## base::PickleIterator::GetReadPointerAndAdvance

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 102 · prototype

```
const char * base::PickleIterator::GetReadPointerAndAdvance(size_t num_bytes)
```

Комментарий исходника

```
Get read pointer for |num_bytes| and advance read pointer. This method
checks num_bytes for wrapping.
```

<a id="sym-1993202"></a>

## base::PickleIterator::GetReadPointerAndAdvance

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 106 · prototype

```
const char * base::PickleIterator::GetReadPointerAndAdvance(size_t num_elements,size_t size_element)
```

Комментарий исходника

```
Get read pointer for (num_elements * size_element) bytes and advance read
pointer. This method checks for overflow and wrapping.
```

<a id="sym-1993203"></a>

## base::PickleIterator::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 113 · prototype

```
base::PickleIterator::FRIEND_TEST_ALL_PREFIXES(PickleTest,GetReadPointerAndAdvance)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1993204"></a>

## base::Pickle::Attachment::Attachment

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 141 · prototype

```
base::Pickle::Attachment::Attachment()
```

Вхождение вызова · строки 141–141

```
141 В теле другой функции вызывается Attachment(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993205"></a>

## base::Pickle::Attachment::Attachment

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 142 · prototype

```
base::Pickle::Attachment::Attachment(const Attachment &)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993206"></a>

## base::Pickle::Attachment::operator =

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 143 · prototype

```
Attachment & base::Pickle::Attachment::operator =(const Attachment &)
```

Явное объявление · строки 143–143

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993207"></a>

## base::Pickle::Attachment::~Attachment

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 147 · prototype

```
base::Pickle::Attachment::~Attachment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993208"></a>

## base::Pickle::Pickle

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 151 · prototype

```
base::Pickle::Pickle()
```

Комментарий исходника

```
Initialize a Pickle object using the default header size.
```

<a id="sym-1993209"></a>

## base::Pickle::Pickle

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 156 · prototype

```
base::Pickle::Pickle(size_t header_size)
```

Комментарий исходника

```
Initialize a Pickle object with the specified header size in bytes, which
must be greater-than-or-equal-to sizeof(Pickle::Header).  The header size
will be rounded up to ensure that the header size is 32bit-aligned.
```

<a id="sym-1993210"></a>

## base::Pickle::Pickle

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 162 · prototype

```
base::Pickle::Pickle(const char * data,size_t data_len)
```

Комментарий исходника

```
Initializes a Pickle from a const block of data.  The data is not copied;
instead the data is merely referenced by this Pickle.  Only const methods
should be used on the Pickle when initialized this way.  The header
padding size is deduced from the data length.
```

<a id="sym-1993211"></a>

## base::Pickle::Pickle

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 165 · prototype

```
base::Pickle::Pickle(const Pickle & other)
```

Комментарий исходника

```
Initializes a Pickle as a deep copy of another Pickle.
```

<a id="sym-1993212"></a>

## base::Pickle::~Pickle

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 172 · prototype

```
base::Pickle::~Pickle()
```

Комментарий исходника

```
Note: There are no virtual methods in this class.  This destructor is
virtual as an element of defensive coding.  Other classes have derived from
this class, and there is a *chance* that they will cast into this base
class before destruction.  At least one such class does have a virtual
destructor, suggesting at least some need to call more derived destructors.
```

<a id="sym-1993213"></a>

## base::Pickle::operator =

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 175 · prototype

```
Pickle & base::Pickle::operator =(const Pickle & other)
```

Комментарий исходника

```
Performs a deep copy.
```

<a id="sym-1993214"></a>

## base::Pickle::size

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 178 · function

```
size_t base::Pickle::size() const
```

AST · строки 178–180

```
179 Возвращает header_ ? header_size_ + header_->payload_size : 0
```

<a id="sym-1993215"></a>

## base::Pickle::data

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 183 · function

```
const void * base::Pickle::data() const
```

AST · строки 183–183

```
183 Возвращает header_
```

<a id="sym-1993216"></a>

## base::Pickle::GetTotalAllocatedSize

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 189 · prototype

```
size_t base::Pickle::GetTotalAllocatedSize() const
```

Комментарий исходника

```
Returns the effective memory capacity of this Pickle, that is, the total
number of bytes currently dynamically allocated or 0 in the case of a
read-only Pickle. This should be used only for diagnostic / profiling
purposes.
```

<a id="sym-1993217"></a>

## base::Pickle::WriteBool

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 196 · function

```
void base::Pickle::WriteBool(bool value)
```

Передаёт управление WriteInt с аргументами value ? 1 : 0. Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает WriteInt(value ? 1 : 0)
```

<a id="sym-1993218"></a>

## base::Pickle::WriteInt

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 197 · function

```
void base::Pickle::WriteInt(int value)
```

Передаёт управление WritePOD с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 197–197

```
197 Вызывает WritePOD(value)
```

<a id="sym-1993219"></a>

## base::Pickle::WriteLong

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 198 · function

```
void base::Pickle::WriteLong(long value)
```

AST · строки 198–202

```
201 Вызывает WritePOD(static_cast<int64_t>(value))
```

<a id="sym-1993220"></a>

## base::Pickle::WriteUInt16

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 203 · function

```
void base::Pickle::WriteUInt16(uint16_t value)
```

Передаёт управление WritePOD с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает WritePOD(value)
```

<a id="sym-1993221"></a>

## base::Pickle::WriteUInt32

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 204 · function

```
void base::Pickle::WriteUInt32(uint32_t value)
```

Передаёт управление WritePOD с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 204–204

```
204 Вызывает WritePOD(value)
```

<a id="sym-1993222"></a>

## base::Pickle::WriteInt64

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 205 · function

```
void base::Pickle::WriteInt64(int64_t value)
```

Передаёт управление WritePOD с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 205–205

```
205 Вызывает WritePOD(value)
```

<a id="sym-1993223"></a>

## base::Pickle::WriteUInt64

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 206 · function

```
void base::Pickle::WriteUInt64(uint64_t value)
```

Передаёт управление WritePOD с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 206–206

```
206 Вызывает WritePOD(value)
```

<a id="sym-1993224"></a>

## base::Pickle::WriteFloat

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 207 · function

```
void base::Pickle::WriteFloat(float value)
```

Передаёт управление WritePOD с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 207–207

```
207 Вызывает WritePOD(value)
```

<a id="sym-1993225"></a>

## base::Pickle::WriteDouble

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 208 · function

```
void base::Pickle::WriteDouble(double value)
```

Передаёт управление WritePOD с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 208–208

```
208 Вызывает WritePOD(value)
```

<a id="sym-1993226"></a>

## base::Pickle::WriteString

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 209 · prototype

```
void base::Pickle::WriteString(const StringPiece & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993227"></a>

## base::Pickle::WriteString16

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 210 · prototype

```
void base::Pickle::WriteString16(const StringPiece16 & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993228"></a>

## base::Pickle::WriteData

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 213 · prototype

```
void base::Pickle::WriteData(const char * data,size_t length)
```

Комментарий исходника

```
"Data" is a blob with a length. When you read it out you will be given the
length. See also WriteBytes.
```

<a id="sym-1993229"></a>

## base::Pickle::WriteBytes

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 217 · prototype

```
void base::Pickle::WriteBytes(const void * data,size_t length)
```

Комментарий исходника

```
"Bytes" is a blob with no length. The caller must specify the length both
when reading and writing. It is normally used to serialize PoD types of a
known size. See also WriteData.
```

<a id="sym-1993230"></a>

## base::Pickle::WriteAttachment

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 222 · prototype

```
bool base::Pickle::WriteAttachment(scoped_refptr<Attachment> attachment)
```

Комментарий исходника

```
WriteAttachment appends |attachment| to the pickle. It returns
false iff the set is full or if the Pickle implementation does not support
attachments.
```

<a id="sym-1993231"></a>

## base::Pickle::ReadAttachment

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 226 · prototype

```
bool base::Pickle::ReadAttachment(base::PickleIterator * iter,scoped_refptr<Attachment> * attachment) const
```

Комментарий исходника

```
ReadAttachment parses an attachment given the parsing state |iter| and
writes it to |*attachment|. It returns true on success.
```

<a id="sym-1993232"></a>

## base::Pickle::HasAttachments

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 230 · prototype

```
bool base::Pickle::HasAttachments() const
```

Комментарий исходника

```
Indicates whether the pickle has any attachments.
```

<a id="sym-1993233"></a>

## base::Pickle::Reserve

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 235 · prototype

```
void base::Pickle::Reserve(size_t additional_capacity)
```

Комментарий исходника

```
Reserves space for upcoming writes when multiple writes will be made and
their sizes are computed in advance. It can be significantly faster to call
Reserve() before calling WriteFoo() multiple times.
```

<a id="sym-1993234"></a>

## base::Pickle::headerT

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 246 · function

```
T * base::Pickle::headerT()
```

AST · строки 246–249

```
247 Вызывает DCHECK_EQ(header_size_, sizeof(T))
248 Возвращает static_cast<T*>(header_)
```

<a id="sym-1993235"></a>

## base::Pickle::headerT

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 251 · function

```
const T * base::Pickle::headerT() const
```

AST · строки 251–254

```
252 Вызывает DCHECK_EQ(header_size_, sizeof(T))
253 Возвращает static_cast<const T*>(header_)
```

<a id="sym-1993236"></a>

## base::Pickle::payload_size

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 257 · function

```
size_t base::Pickle::payload_size() const
```

Выбирает возвращаемое выражение по условию header_. При истинном условии вычисляется header_->payload_size, при ложном — 0.

AST · строки 257–259

```
258 Возвращает header_ ? header_->payload_size : 0
```

<a id="sym-1993237"></a>

## base::Pickle::payload

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 261 · function

```
const char * base::Pickle::payload() const
```

AST · строки 261–263

```
262 Возвращает reinterpret_cast<const char*>(header_) + header_size_
```

<a id="sym-1993238"></a>

## base::Pickle::end_of_payload

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 267 · function

```
const char * base::Pickle::end_of_payload() const
```

AST · строки 267–270

```
269 Возвращает header_ ? payload() + payload_size() : NULL
```

<a id="sym-1993239"></a>

## base::Pickle::header_size

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 275 · function

```
size_t base::Pickle::header_size() const
```

AST · строки 275–275

```
275 Возвращает header_size_
```

<a id="sym-1993240"></a>

## base::Pickle::mutable_payload

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 277 · function

```
char * base::Pickle::mutable_payload()
```

AST · строки 277–279

```
278 Возвращает reinterpret_cast<char*>(header_) + header_size_
```

<a id="sym-1993241"></a>

## base::Pickle::capacity_after_header

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 281 · function

```
size_t base::Pickle::capacity_after_header() const
```

AST · строки 281–283

```
282 Возвращает capacity_after_header_
```

<a id="sym-1993242"></a>

## base::Pickle::Resize

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 287 · prototype

```
void base::Pickle::Resize(size_t new_capacity)
```

Комментарий исходника

```
Resize the capacity, note that the input value should not include the size
of the header.
```

<a id="sym-1993243"></a>

## base::Pickle::ClaimBytes

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 294 · prototype

```
void * base::Pickle::ClaimBytes(size_t num_bytes)
```

Комментарий исходника

```
Claims |num_bytes| bytes of payload. This is similar to Reserve() in that
it may grow the capacity, but it also advances the write offset of the
pickle by |num_bytes|. Claimed memory, including padding, is zeroed.

Returns the address of the first byte claimed.
```

<a id="sym-1993244"></a>

## base::Pickle::FindNext

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 298 · prototype

```
const char * base::Pickle::FindNext(size_t header_size,const char * range_start,const char * range_end)
```

Комментарий исходника

```
Find the end of the pickled data that starts at range_start.  Returns NULL
if the entire Pickle is not found in the given data range.
```

<a id="sym-1993245"></a>

## base::Pickle::PeekNext

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 309 · prototype

```
bool base::Pickle::PeekNext(size_t header_size,const char * range_start,const char * range_end,size_t * pickle_size)
```

Комментарий исходника

```
Parse pickle header and return total size of the pickle. Data range
doesn't need to contain entire pickle.
Returns true if pickle header was found and parsed. Callers must check
returned |pickle_size| for sanity (against maximum message size, etc).
NOTE: when function successfully parses a header, but encounters an
overflow during pickle size calculation, it sets |pickle_size| to the
maximum size_t value and returns true.
```

<a id="sym-1993246"></a>

## base::Pickle::WriteBytesStatic

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 332 · prototype

```
void BASE_EXPORT base::Pickle::WriteBytesStatic(const void * data)
```

Комментарий исходника

```
Just like WriteBytes, but with a compile-time size, for performance.
```

<a id="sym-1993247"></a>

## base::Pickle::WritePOD

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 335 · function

```
bool base::Pickle::WritePOD(const T & data)
```

AST · строки 335–338

```
336 Вызывает WriteBytesStatic<sizeof(data)>(&data)
337 Возвращает true
```

<a id="sym-1993248"></a>

## base::Pickle::ClaimUninitializedBytesInternal

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 340 · prototype

```
void * base::Pickle::ClaimUninitializedBytesInternal(size_t num_bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993249"></a>

## base::Pickle::WriteBytesCommon

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 341 · prototype

```
void base::Pickle::WriteBytesCommon(const void * data,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993250"></a>

## base::Pickle::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 343 · prototype

```
base::Pickle::FRIEND_TEST_ALL_PREFIXES(PickleTest,DeepCopyResize)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1993251"></a>

## base::Pickle::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 344 · prototype

```
base::Pickle::FRIEND_TEST_ALL_PREFIXES(PickleTest,Resize)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1993252"></a>

## base::Pickle::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 345 · prototype

```
base::Pickle::FRIEND_TEST_ALL_PREFIXES(PickleTest,PeekNext)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1993253"></a>

## base::Pickle::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 346 · prototype

```
base::Pickle::FRIEND_TEST_ALL_PREFIXES(PickleTest,PeekNextOverflow)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1993254"></a>

## base::Pickle::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 347 · prototype

```
base::Pickle::FRIEND_TEST_ALL_PREFIXES(PickleTest,FindNext)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1993255"></a>

## base::Pickle::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 348 · prototype

```
base::Pickle::FRIEND_TEST_ALL_PREFIXES(PickleTest,FindNextWithIncompleteHeader)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1993256"></a>

## base::Pickle::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/pickle.h, строка 349 · prototype

```
base::Pickle::FRIEND_TEST_ALL_PREFIXES(PickleTest,FindNextOverflow)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1993257"></a>

## base::internal::CanLowerNiceTo

Source/ThirdParty/WebRTC/5414/Include/base/posix/can_lower_nice_to.h, строка 14 · prototype

```
bool base::internal::CanLowerNiceTo(int nice_value)
```

Комментарий исходника

```
Returns true if lowering the nice value of a process or thread to
|nice_value| using setpriority() or nice() should succeed. Note: A lower nice
value means a higher priority.
```

<a id="sym-1993258"></a>

## base::InjectionDelegate::Duplicate

Source/ThirdParty/WebRTC/5414/Include/base/posix/file_descriptor_shuffle.h, строка 37 · prototype

```
bool base::InjectionDelegate::Duplicate(int * result,int fd)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993259"></a>

## base::InjectionDelegate::Move

Source/ThirdParty/WebRTC/5414/Include/base/posix/file_descriptor_shuffle.h, строка 40 · prototype

```
bool base::InjectionDelegate::Move(int src,int dest)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993260"></a>

## base::InjectionDelegate::Close

Source/ThirdParty/WebRTC/5414/Include/base/posix/file_descriptor_shuffle.h, строка 42 · prototype

```
void base::InjectionDelegate::Close(int fd)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993261"></a>

## base::InjectionDelegate::~InjectionDelegate

Source/ThirdParty/WebRTC/5414/Include/base/posix/file_descriptor_shuffle.h, строка 45 · prototype

```
base::InjectionDelegate::~InjectionDelegate()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993262"></a>

## base::FileDescriptorTableInjection::Duplicate

Source/ThirdParty/WebRTC/5414/Include/base/posix/file_descriptor_shuffle.h, строка 51 · prototype

```
bool base::FileDescriptorTableInjection::Duplicate(int * result,int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993263"></a>

## base::FileDescriptorTableInjection::Move

Source/ThirdParty/WebRTC/5414/Include/base/posix/file_descriptor_shuffle.h, строка 52 · prototype

```
bool base::FileDescriptorTableInjection::Move(int src,int dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993264"></a>

## base::FileDescriptorTableInjection::Close

Source/ThirdParty/WebRTC/5414/Include/base/posix/file_descriptor_shuffle.h, строка 53 · prototype

```
void base::FileDescriptorTableInjection::Close(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993265"></a>

## base::InjectionArc::InjectionArc

Source/ThirdParty/WebRTC/5414/Include/base/posix/file_descriptor_shuffle.h, строка 58 · function

```
base::InjectionArc::InjectionArc(int in_source,int in_dest,bool in_close)
```

AST · строки 58–62

```
59 Инициализирует — : source(in_source), dest(in_dest), close(in_close)
61 Пустое тело функции.
```

<a id="sym-1993266"></a>

## base::PerformInjectiveMultimap

Source/ThirdParty/WebRTC/5414/Include/base/posix/file_descriptor_shuffle.h, строка 72 · prototype

```
BASE_EXPORT bool base::PerformInjectiveMultimap(const InjectiveMultimap & map,InjectionDelegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993267"></a>

## base::PerformInjectiveMultimapDestructive

Source/ThirdParty/WebRTC/5414/Include/base/posix/file_descriptor_shuffle.h, строка 75 · prototype

```
BASE_EXPORT bool base::PerformInjectiveMultimapDestructive(InjectiveMultimap * map,InjectionDelegate * delegate)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 82](symbols-1994.md#sym-1993268)

<a id="sym-1993268"></a>

## base::ShuffleFileDescriptors

Source/ThirdParty/WebRTC/5414/Include/base/posix/file_descriptor_shuffle.h, строка 80 · function

```
bool base::ShuffleFileDescriptors(InjectiveMultimap * map)
```

AST · строки 80–83

```
81 Объявляет — FileDescriptorTableInjection delegate;
82 Возвращает PerformInjectiveMultimapDestructive(map, &delegate)
```

<a id="sym-1993269"></a>

## base::GlobalDescriptors::Descriptor::Descriptor

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 45 · prototype

```
base::GlobalDescriptors::Descriptor::Descriptor(Key key,int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993270"></a>

## base::GlobalDescriptors::Descriptor::Descriptor

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 46 · prototype

```
base::GlobalDescriptors::Descriptor::Descriptor(Key key,int fd,base::MemoryMappedFile::Region region)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993271"></a>

## base::GlobalDescriptors::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 62 · prototype

```
GlobalDescriptors * base::GlobalDescriptors::GetInstance()
```

Комментарий исходника

```
Return the singleton instance of GlobalDescriptors.
```

<a id="sym-1993272"></a>

## base::GlobalDescriptors::Get

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 65 · prototype

```
int base::GlobalDescriptors::Get(Key key) const
```

Комментарий исходника

```
Get a descriptor given a key. It is a fatal error if the key is not known.
```

<a id="sym-1993273"></a>

## base::GlobalDescriptors::MaybeGet

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 68 · prototype

```
int base::GlobalDescriptors::MaybeGet(Key key) const
```

Комментарий исходника

```
Get a descriptor given a key. Returns -1 on error.
```

<a id="sym-1993274"></a>

## base::GlobalDescriptors::TakeFD

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 73 · prototype

```
base::ScopedFD base::GlobalDescriptors::TakeFD(Key key,base::MemoryMappedFile::Region * region)
```

Комментарий исходника

```
Returns a descriptor given a key and removes it from this class mappings.
Also populates |region|.
It is a fatal error if the key is not known.
```

<a id="sym-1993275"></a>

## base::GlobalDescriptors::GetRegion

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 76 · prototype

```
base::MemoryMappedFile::Region base::GlobalDescriptors::GetRegion(Key key) const
```

Комментарий исходника

```
Get a region given a key. It is a fatal error if the key is not known.
```

<a id="sym-1993276"></a>

## base::GlobalDescriptors::Set

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 80 · prototype

```
void base::GlobalDescriptors::Set(Key key,int fd)
```

Комментарий исходника

```
Set the descriptor for the given |key|. This sets the region associated
with |key| to kWholeFile.
```

<a id="sym-1993277"></a>

## base::GlobalDescriptors::Set

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 83 · prototype

```
void base::GlobalDescriptors::Set(Key key,int fd,base::MemoryMappedFile::Region region)
```

Комментарий исходника

```
Set the descriptor and |region| for the given |key|.
```

<a id="sym-1993278"></a>

## base::GlobalDescriptors::Reset

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 85 · prototype

```
void base::GlobalDescriptors::Reset(const Mapping & mapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993279"></a>

## base::GlobalDescriptors::GlobalDescriptors

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 89 · prototype

```
base::GlobalDescriptors::GlobalDescriptors()
```

Вхождение вызова · строки 89–89

```
89 В теле другой функции вызывается GlobalDescriptors(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993280"></a>

## base::GlobalDescriptors::~GlobalDescriptors

Source/ThirdParty/WebRTC/5414/Include/base/posix/global_descriptors.h, строка 90 · prototype

```
base::GlobalDescriptors::~GlobalDescriptors()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993281"></a>

## base::safe_strerror_r

Source/ThirdParty/WebRTC/5414/Include/base/posix/safe_strerror.h, строка 32 · prototype

```
BASE_EXPORT void base::safe_strerror_r(int err,char * buf,size_t len)
```

Комментарий исходника

```
Thread-safe strerror function with dependable semantics that never fails.
It will write the string form of error "err" to buffer buf of length len.
If there is an error calling the OS's strerror_r() function then a message to
that effect will be printed into buf, truncating if necessary. The final
result is always null-terminated. The value of errno is never changed.

Use this instead of strerror_r().
```

<a id="sym-1993282"></a>

## base::safe_strerror

Source/ThirdParty/WebRTC/5414/Include/base/posix/safe_strerror.h, строка 40 · prototype

```
BASE_EXPORT std::string base::safe_strerror(int err)
```

Комментарий исходника

```
Calls safe_strerror_r with a buffer of suitable size and returns the result
in a C++ string.

Use this instead of strerror(). Note though that safe_strerror_r will be
more robust in the case of heap corruption errors, since it doesn't need to
allocate a string.
```

<a id="sym-1993283"></a>

## base::CreateSocketPair

Source/ThirdParty/WebRTC/5414/Include/base/posix/unix_domain_socket.h, строка 25 · prototype

```
bool BASE_EXPORT base::CreateSocketPair(ScopedFD * one,ScopedFD * two)
```

Комментарий исходника

```
Creates a connected pair of UNIX-domain SOCK_SEQPACKET sockets, and passes
ownership of the newly allocated file descriptors to |one| and |two|.
Returns true on success.
```

<a id="sym-1993284"></a>

## base::UnixDomainSocket::EnableReceiveProcessId

Source/ThirdParty/WebRTC/5414/Include/base/posix/unix_domain_socket.h, строка 35 · prototype

```
bool base::UnixDomainSocket::EnableReceiveProcessId(int fd)
```

Комментарий исходника

```
Use to enable receiving process IDs in RecvMsgWithPid.  Should be called on
the receiving socket (i.e., the socket passed to RecvMsgWithPid). Returns
true if successful.
```

<a id="sym-1993285"></a>

## base::UnixDomainSocket::SendMsg

Source/ThirdParty/WebRTC/5414/Include/base/posix/unix_domain_socket.h, строка 39 · prototype

```
bool base::UnixDomainSocket::SendMsg(int fd,const void * msg,size_t length,const std::vector<int> & fds)
```

Комментарий исходника

```
Use sendmsg to write the given msg and include a vector of file
descriptors. Returns true if successful.
```

<a id="sym-1993286"></a>

## base::UnixDomainSocket::RecvMsg

Source/ThirdParty/WebRTC/5414/Include/base/posix/unix_domain_socket.h, строка 46 · prototype

```
ssize_t base::UnixDomainSocket::RecvMsg(int fd,void * msg,size_t length,std::vector<ScopedFD> * fds)
```

Комментарий исходника

```
Use recvmsg to read a message and an array of file descriptors. Returns
-1 on failure. Note: will read, at most, |kMaxFileDescriptors| descriptors.
```

<a id="sym-1993287"></a>

## base::UnixDomainSocket::RecvMsgWithPid

Source/ThirdParty/WebRTC/5414/Include/base/posix/unix_domain_socket.h, строка 55 · prototype

```
ssize_t base::UnixDomainSocket::RecvMsgWithPid(int fd,void * msg,size_t length,std::vector<ScopedFD> * fds,ProcessId * pid)
```

Комментарий исходника

```
Same as RecvMsg above, but also returns the sender's process ID (as seen
from the caller's namespace).  However, before using this function to
receive process IDs, EnableReceiveProcessId() should be called on the
receiving socket.
```

<a id="sym-1993288"></a>

## base::UnixDomainSocket::SendRecvMsg

Source/ThirdParty/WebRTC/5414/Include/base/posix/unix_domain_socket.h, строка 79 · prototype

```
ssize_t base::UnixDomainSocket::SendRecvMsg(int fd,uint8_t * reply,unsigned reply_len,int * result_fd,const Pickle & request)
```

Комментарий исходника

```
Perform a sendmsg/recvmsg pair.
1. This process creates a UNIX SEQPACKET socketpair. Using
connection-oriented sockets (SEQPACKET or STREAM) is critical here,
because if one of the ends closes the other one must be notified.
2. This process writes a request to |fd| with an SCM_RIGHTS control
message containing on end of the fresh socket pair.
3. This process blocks reading from the other end of the fresh
socketpair.
4. The target process receives the request, processes it and writes the
reply to the end of the socketpair contained in the request.
5. This process wakes up and continues.

fd: descriptor to send the request on
reply: buffer for the reply
reply_len: size of |reply|
result_fd: (may be NULL) the file descriptor returned in the reply
(if any)
request: the bytes to send in the request
```

<a id="sym-1993289"></a>

## base::UnixDomainSocket::SendRecvMsgWithFlags

Source/ThirdParty/WebRTC/5414/Include/base/posix/unix_domain_socket.h, строка 87 · prototype

```
ssize_t base::UnixDomainSocket::SendRecvMsgWithFlags(int fd,uint8_t * reply,unsigned reply_len,int recvmsg_flags,int * result_fd,const Pickle & request)
```

Комментарий исходника

```
Similar to SendRecvMsg(), but |recvmsg_flags| allows to control the flags
of the recvmsg(2) call.
```

<a id="sym-1993290"></a>

## base::UnixDomainSocket::RecvMsgWithFlags

Source/ThirdParty/WebRTC/5414/Include/base/posix/unix_domain_socket.h, строка 96 · prototype

```
ssize_t base::UnixDomainSocket::RecvMsgWithFlags(int fd,void * msg,size_t length,int flags,std::vector<ScopedFD> * fds,ProcessId * pid)
```

Комментарий исходника

```
Similar to RecvMsg, but allows to specify |flags| for recvmsg(2).
```

<a id="sym-1993291"></a>

## base::BatteryLevelProvider::Create

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_level_provider.h, строка 61 · prototype

```
std::unique_ptr<BatteryLevelProvider> base::BatteryLevelProvider::Create()
```

Комментарий исходника

```
Creates a platform specific BatteryLevelProvider able to retrieve battery
state.
```

<a id="sym-1993292"></a>

## base::BatteryLevelProvider::~BatteryLevelProvider

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_level_provider.h, строка 63 · prototype

```
base::BatteryLevelProvider::~BatteryLevelProvider()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993293"></a>

## base::BatteryLevelProvider::BatteryLevelProvider

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_level_provider.h, строка 65 · prototype

```
base::BatteryLevelProvider::BatteryLevelProvider(const BatteryLevelProvider & other)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993294"></a>

## base::BatteryLevelProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_level_provider.h, строка 66 · prototype

```
BatteryLevelProvider & base::BatteryLevelProvider::operator =(const BatteryLevelProvider & other)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993295"></a>

## base::BatteryLevelProvider::GetBatteryState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_level_provider.h, строка 71 · prototype

```
void base::BatteryLevelProvider::GetBatteryState(base::OnceCallback<void (const absl::optional<BatteryState> &)> callback)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993296"></a>

## base::BatteryLevelProvider::BatteryLevelProvider

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_level_provider.h, строка 76 · prototype

```
base::BatteryLevelProvider::BatteryLevelProvider()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993297"></a>

## base::BatteryLevelProvider::MakeBatteryState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_level_provider.h, строка 94 · prototype

```
BatteryState base::BatteryLevelProvider::MakeBatteryState(const std::vector<BatteryDetails> & battery_details)
```

Комментарий исходника

```
Constructs a `BatteryState` from a list of `BatteryDetails`. The list can
be empty if there are no batteries on the system.
```

<a id="sym-1993298"></a>

## base::BatteryStateSampler::Observer::OnBatteryStateSampled

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 31 · prototype

```
void base::BatteryStateSampler::Observer::OnBatteryStateSampled(const absl::optional<BatteryLevelProvider::BatteryState> & battery_state)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993299"></a>

## base::BatteryStateSampler::BatteryStateSampler

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 38 · prototype

```
base::BatteryStateSampler::BatteryStateSampler(std::unique_ptr<SamplingEventSource> sampling_event_source=CreateSamplingEventSource (),std::unique_ptr<BatteryLevelProvider> battery_level_provider=BatteryLevelProvider::Create ())
```

Комментарий исходника

```
Creates a BatteryStateSampler and initializes the global instance. Will
DCHECK if an instance already exists.
```

<a id="sym-1993300"></a>

## base::BatteryStateSampler::~BatteryStateSampler

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 43 · prototype

```
base::BatteryStateSampler::~BatteryStateSampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993301"></a>

## base::BatteryStateSampler::Get

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 47 · prototype

```
BatteryStateSampler * base::BatteryStateSampler::Get()
```

Комментарий исходника

```
Returns the unique instance, or nullptr on platforms without a
`BatteryLevelProvider` implementation.
```

<a id="sym-1993302"></a>

## base::BatteryStateSampler::AddObserver

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 51 · prototype

```
void base::BatteryStateSampler::AddObserver(Observer * observer)
```

Комментарий исходника

```
Adds/removes an observer. `OnBatteryStateSampled` will be immediately
invoked upon adding an observer if an existing sample exists already.
```

<a id="sym-1993303"></a>

## base::BatteryStateSampler::RemoveObserver

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 52 · prototype

```
void base::BatteryStateSampler::RemoveObserver(Observer * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993304"></a>

## base::BatteryStateSampler::Shutdown

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 58 · prototype

```
void base::BatteryStateSampler::Shutdown()
```

Комментарий исходника

```
Shuts down this instance but doesn't destroy it. This allows it to remain
alive for its observers to deregister as they are destroyed without causing
use-after-frees, but it won't serve any samples after this is called.
Invoked in `PostMainMessageLoopRun`.
```

<a id="sym-1993305"></a>

## base::BatteryStateSampler::CreateInstanceForTesting

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 63 · prototype

```
std::unique_ptr<base::BatteryStateSampler> base::BatteryStateSampler::CreateInstanceForTesting(std::unique_ptr<SamplingEventSource> sampling_event_source,std::unique_ptr<BatteryLevelProvider> battery_level_provider)
```

Комментарий исходника

```
Creates, installs, and returns an instance of the sampler for testing.
This is meant to be used in browser tests before browser init to control
the sampler's behavior in the tests.
```

<a id="sym-1993306"></a>

## base::BatteryStateSampler::HasTestingInstance

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 68 · prototype

```
bool base::BatteryStateSampler::HasTestingInstance()
```

Комментарий исходника

```
Returns true if a sampler has been created using `CreateInstanceForTesting`
```

<a id="sym-1993307"></a>

## base::BatteryStateSampler::CreateSamplingEventSource

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 72 · prototype

```
std::unique_ptr<SamplingEventSource> base::BatteryStateSampler::CreateSamplingEventSource()
```

Комментарий исходника

```
Returns a platform specific SamplingEventSource.
```

<a id="sym-1993308"></a>

## base::BatteryStateSampler::OnInitialBatteryStateSampled

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 76 · prototype

```
void base::BatteryStateSampler::OnInitialBatteryStateSampled(const absl::optional<BatteryLevelProvider::BatteryState> & battery_state)
```

Комментарий исходника

```
Called when the first battery sampled is obtained. Notifies current
observers as they are waiting on the cached battery state.
```

<a id="sym-1993309"></a>

## base::BatteryStateSampler::OnSamplingEvent

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 80 · prototype

```
void base::BatteryStateSampler::OnSamplingEvent()
```

Комментарий исходника

```
Triggers the sampling of the battery state.
```

<a id="sym-1993310"></a>

## base::BatteryStateSampler::OnBatteryStateSampled

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 83 · prototype

```
void base::BatteryStateSampler::OnBatteryStateSampled(const absl::optional<BatteryLevelProvider::BatteryState> & battery_state)
```

Комментарий исходника

```
Notifies observers of the sampled battery state.
```

<a id="sym-1993311"></a>

## base::BatteryStateSampler::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 87 · prototype

```
std::unique_ptr<SamplingEventSource> sampling_event_source_ base::BatteryStateSampler::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1993312"></a>

## base::BatteryStateSampler::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 90 · prototype

```
std::unique_ptr<BatteryLevelProvider> battery_level_provider_ base::BatteryStateSampler::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1993313"></a>

## base::BatteryStateSampler::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 93 · prototype

```
base::ObserverList<Observer> observer_list_ base::BatteryStateSampler::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1993314"></a>

## base::BatteryStateSampler::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 97 · prototype

```
bool has_last_battery_state_ base::BatteryStateSampler::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

Комментарий исходника

```
Indicates if |last_battery_state_| contains an actual sample. Note: a
separate bool is used to avoid nested optionals.
```

<a id="sym-1993315"></a>

## base::BatteryStateSampler::GUARDED_BY_CONTEXT

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 101 · prototype

```
absl::optional<BatteryLevelProvider::BatteryState> last_battery_state_ base::BatteryStateSampler::GUARDED_BY_CONTEXT(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-610)

<a id="sym-1993316"></a>

## base::BatteryStateSampler::SEQUENCE_CHECKER

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/battery_state_sampler.h, строка 103 · prototype

```
base::BatteryStateSampler::SEQUENCE_CHECKER(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1776)

<a id="sym-1993317"></a>

## base::IOPMPowerSourceSamplingEventSource::IOPMPowerSourceSamplingEventSource

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/iopm_power_source_sampling_event_source.h, строка 21 · prototype

```
base::IOPMPowerSourceSamplingEventSource::IOPMPowerSourceSamplingEventSource()
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается IOPMPowerSourceSamplingEventSource(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993318"></a>

## base::IOPMPowerSourceSamplingEventSource::Start

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/iopm_power_source_sampling_event_source.h, строка 26 · prototype

```
bool base::IOPMPowerSourceSamplingEventSource::Start(SamplingEventCallback callback)
```

Комментарий исходника

```
SamplingEventSource:
```

<a id="sym-1993319"></a>

## base::IOPMPowerSourceSamplingEventSource::OnNotification

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/iopm_power_source_sampling_event_source.h, строка 29 · prototype

```
void base::IOPMPowerSourceSamplingEventSource::OnNotification(void * context,io_service_t service,natural_t message_type,void * message_argument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993320"></a>

## base::MovingAverage::MovingAverage

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/moving_average.h, строка 24 · prototype

```
base::MovingAverage::MovingAverage(uint8_t window_size)
```

Комментарий исходника

```
Maximum supported window size is 2^8 - 1 = 255.
```

<a id="sym-1993321"></a>

## base::MovingAverage::~MovingAverage

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/moving_average.h, строка 25 · prototype

```
base::MovingAverage::~MovingAverage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993322"></a>

## base::MovingAverage::MovingAverage

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/moving_average.h, строка 27 · prototype

```
base::MovingAverage::MovingAverage(const MovingAverage &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993323"></a>

## base::MovingAverage::operator =

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/moving_average.h, строка 28 · prototype

```
MovingAverage & base::MovingAverage::operator =(const MovingAverage &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993324"></a>

## base::MovingAverage::AddSample

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/moving_average.h, строка 31 · prototype

```
void base::MovingAverage::AddSample(int sample)
```

Комментарий исходника

```
Adds new sample. If the window is full, the oldest element is pushed out.
```

<a id="sym-1993325"></a>

## base::MovingAverage::GetAverageRoundedDown

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/moving_average.h, строка 35 · prototype

```
int base::MovingAverage::GetAverageRoundedDown() const
```

Комментарий исходника

```
Returns rounded down average of last `window_size` elements or all
elements if there are not enough of them.
```

<a id="sym-1993326"></a>

## base::MovingAverage::GetAverageRoundedToClosest

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/moving_average.h, строка 38 · prototype

```
int base::MovingAverage::GetAverageRoundedToClosest() const
```

Комментарий исходника

```
Same as above but rounded to the closest integer.
```

<a id="sym-1993327"></a>

## base::MovingAverage::GetUnroundedAverage

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/moving_average.h, строка 41 · prototype

```
double base::MovingAverage::GetUnroundedAverage() const
```

Комментарий исходника

```
Returns unrounded average over the window.
```

<a id="sym-1993328"></a>

## base::MovingAverage::Reset

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/moving_average.h, строка 44 · prototype

```
void base::MovingAverage::Reset()
```

Комментарий исходника

```
Resets to the initial state before any elements were added.
```

<a id="sym-1993329"></a>

## base::MovingAverage::Size

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/moving_average.h, строка 47 · prototype

```
size_t base::MovingAverage::Size() const
```

Комментарий исходника

```
Returns number of elements in the window.
```

<a id="sym-1993330"></a>

## base::PowerMonitor::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 33 · prototype

```
void base::PowerMonitor::Initialize(std::unique_ptr<PowerMonitorSource> source)
```

Комментарий исходника

```
Initializes global PowerMonitor state. Takes ownership of |source|, which
will be leaked on process teardown. May only be called once. Not threadsafe
- no other PowerMonitor methods may be called on any thread while calling
Initialize(). |source| must not be nullptr.
```

<a id="sym-1993331"></a>

## base::PowerMonitor::PowerMonitor

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 35 · prototype

```
base::PowerMonitor::PowerMonitor(const PowerMonitor &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993332"></a>

## base::PowerMonitor::operator =

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 36 · prototype

```
PowerMonitor & base::PowerMonitor::operator =(const PowerMonitor &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993333"></a>

## base::PowerMonitor::IsInitialized

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 41 · prototype

```
bool base::PowerMonitor::IsInitialized()
```

Комментарий исходника

```
Returns true if Initialize() has been called. Safe to call on any thread,
but must not be called while Initialize() or ShutdownForTesting() is being
invoked.
```

<a id="sym-1993334"></a>

## base::PowerMonitor::AddPowerSuspendObserver

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 50 · prototype

```
void base::PowerMonitor::AddPowerSuspendObserver(PowerSuspendObserver * observer)
```

Комментарий исходника

```
Add and remove an observer.
Can be called from any thread. |observer| is notified on the sequence
from which it was registered.
Must not be called from within a notification callback.

It is safe to add observers before the PowerMonitor is initialized. It is
safe to remove an observer even if it was not added as an observer.
```

<a id="sym-1993335"></a>

## base::PowerMonitor::RemovePowerSuspendObserver

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 51 · prototype

```
void base::PowerMonitor::RemovePowerSuspendObserver(PowerSuspendObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993336"></a>

## base::PowerMonitor::AddPowerStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 52 · prototype

```
void base::PowerMonitor::AddPowerStateObserver(PowerStateObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993337"></a>

## base::PowerMonitor::RemovePowerStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 53 · prototype

```
void base::PowerMonitor::RemovePowerStateObserver(PowerStateObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993338"></a>

## base::PowerMonitor::AddPowerThermalObserver

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 54 · prototype

```
void base::PowerMonitor::AddPowerThermalObserver(PowerThermalObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993339"></a>

## base::PowerMonitor::RemovePowerThermalObserver

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 55 · prototype

```
void base::PowerMonitor::RemovePowerThermalObserver(PowerThermalObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993340"></a>

## base::PowerMonitor::AddPowerSuspendObserverAndReturnSuspendedState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 64 · prototype

```
bool base::PowerMonitor::AddPowerSuspendObserverAndReturnSuspendedState(PowerSuspendObserver * observer)
```

Комментарий исходника

```
Atomically add a PowerSuspendObserver and read the current power suspended
state. This variant must be used to avoid race between adding an observer
and reading the power state. The following code would be racy:
AddOPowerSuspendbserver(...);
if (PowerMonitor::IsSystemSuspended()) { ... }

Returns true if the system is currently suspended.
```

<a id="sym-1993341"></a>

## base::PowerMonitor::AddPowerStateObserverAndReturnOnBatteryState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 67 · prototype

```
bool base::PowerMonitor::AddPowerStateObserverAndReturnOnBatteryState(PowerStateObserver * observer)
```

Комментарий исходника

```
Returns true if the system is on-battery.
```

<a id="sym-1993342"></a>

## base::PowerMonitor::AddPowerStateObserverAndReturnPowerThermalState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 71 · prototype

```
PowerThermalObserver::DeviceThermalState base::PowerMonitor::AddPowerStateObserverAndReturnPowerThermalState(PowerThermalObserver * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993343"></a>

## base::PowerMonitor::IsOnBatteryPower

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 76 · prototype

```
bool base::PowerMonitor::IsOnBatteryPower()
```

Комментарий исходника

```
Is the computer currently on battery power. May only be called if the
PowerMonitor has been initialized.
```

<a id="sym-1993344"></a>

## base::PowerMonitor::GetLastSystemResumeTime

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 81 · prototype

```
TimeTicks base::PowerMonitor::GetLastSystemResumeTime()
```

Комментарий исходника

```
Returns the time of the last system resume. If no system suspend/resume was
observed, returns an empty time. If the system is currently suspended,
returns TimeTicks::Max().
```

<a id="sym-1993345"></a>

## base::PowerMonitor::GetCurrentThermalState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 85 · prototype

```
PowerThermalObserver::DeviceThermalState base::PowerMonitor::GetCurrentThermalState()
```

Комментарий исходника

```
Read the current DeviceThermalState if known. Can be called on any thread.
May only be called if the PowerMonitor has been initialized.
```

<a id="sym-1993346"></a>

## base::PowerMonitor::SetCurrentThermalState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 88 · prototype

```
void base::PowerMonitor::SetCurrentThermalState(PowerThermalObserver::DeviceThermalState state)
```

Комментарий исходника

```
Update the result of thermal state.
```

<a id="sym-1993347"></a>

## base::PowerMonitor::GetRemainingBatteryCapacity

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 96 · prototype

```
int base::PowerMonitor::GetRemainingBatteryCapacity()
```

Комментарий исходника

```
Read and return the current remaining battery capacity (microampere-hours).
Only supported with a device power source (i.e. not in child processes in
Chrome) and on devices with Android >= Lollipop as well as a power supply
that supports this counter. Returns 0 if unsupported.
```

<a id="sym-1993348"></a>

## base::PowerMonitor::ShutdownForTesting

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 103 · prototype

```
void base::PowerMonitor::ShutdownForTesting()
```

Комментарий исходника

```
Uninitializes the PowerMonitor. Should be called at the end of any unit
test that mocks out the PowerMonitor, to avoid affecting subsequent tests.
There must be no live observers when invoked. Safe to call even if the
PowerMonitor hasn't been initialized.
```

<a id="sym-1993349"></a>

## base::PowerMonitor::PowerMonitor

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 109 · prototype

```
base::PowerMonitor::PowerMonitor()
```

Вхождение вызова · строки 109–109

```
109 В теле другой функции вызывается PowerMonitor(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993350"></a>

## base::PowerMonitor::~PowerMonitor

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 110 · prototype

```
base::PowerMonitor::~PowerMonitor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993351"></a>

## base::PowerMonitor::Source

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 112 · prototype

```
PowerMonitorSource * base::PowerMonitor::Source()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993352"></a>

## base::PowerMonitor::NotifyPowerStateChange

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 114 · prototype

```
void base::PowerMonitor::NotifyPowerStateChange(bool on_battery_power)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993353"></a>

## base::PowerMonitor::NotifySuspend

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 115 · prototype

```
void base::PowerMonitor::NotifySuspend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993354"></a>

## base::PowerMonitor::NotifyResume

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 116 · prototype

```
void base::PowerMonitor::NotifyResume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993355"></a>

## base::PowerMonitor::NotifyThermalStateChange

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 117 · prototype

```
void base::PowerMonitor::NotifyThermalStateChange(PowerThermalObserver::DeviceThermalState new_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993356"></a>

## base::PowerMonitor::NotifySpeedLimitChange

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 119 · prototype

```
void base::PowerMonitor::NotifySpeedLimitChange(int speed_limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993357"></a>

## base::PowerMonitor::GetInstance

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 121 · prototype

```
PowerMonitor * base::PowerMonitor::GetInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993358"></a>

## base::PowerMonitor::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 123 · prototype

```
bool is_system_suspended_ base::PowerMonitor::GUARDED_BY(is_system_suspended_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1993359"></a>

## base::PowerMonitor::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 125 · prototype

```
TimeTicks last_system_resume_time_ base::PowerMonitor::GUARDED_BY(is_system_suspended_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1993360"></a>

## base::PowerMonitor::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 127 · prototype

```
bool on_battery_power_ base::PowerMonitor::GUARDED_BY(on_battery_power_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1993361"></a>

## base::PowerMonitor::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 131 · prototype

```
PowerThermalObserver::DeviceThermalState power_thermal_state_ base::PowerMonitor::GUARDED_BY(power_thermal_state_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1993362"></a>

## base::PowerMonitor::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor.h, строка 133 · prototype

```
int speed_limit_ base::PowerMonitor::GUARDED_BY(power_thermal_state_lock_)
```

[Одноимённые определения макроса](macros.md#macro-609)

<a id="sym-1993363"></a>

## base::PowerMonitorDeviceSource::PowerMonitorDeviceSource

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 44 · prototype

```
base::PowerMonitorDeviceSource::PowerMonitorDeviceSource()
```

Вхождение вызова · строки 44–44

```
44 В теле другой функции вызывается PowerMonitorDeviceSource(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993364"></a>

## base::PowerMonitorDeviceSource::PowerMonitorDeviceSource

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 46 · prototype

```
base::PowerMonitorDeviceSource::PowerMonitorDeviceSource(const PowerMonitorDeviceSource &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993365"></a>

## base::PowerMonitorDeviceSource::operator =

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 47 · prototype

```
PowerMonitorDeviceSource & base::PowerMonitorDeviceSource::operator =(const PowerMonitorDeviceSource &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993366"></a>

## base::PowerMonitorDeviceSource::SetPowerSource

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 56 · prototype

```
void base::PowerMonitorDeviceSource::SetPowerSource(bool on_battery)
```

Комментарий исходника

```
On Chrome OS, Chrome receives power-related events from powerd, the system
power daemon, via D-Bus signals received on the UI thread. base can't
directly depend on that code, so this class instead exposes static methods
so that events can be passed in.
```

<a id="sym-1993367"></a>

## base::PowerMonitorDeviceSource::HandleSystemSuspending

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 57 · prototype

```
void base::PowerMonitorDeviceSource::HandleSystemSuspending()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993368"></a>

## base::PowerMonitorDeviceSource::HandleSystemResumed

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 58 · prototype

```
void base::PowerMonitorDeviceSource::HandleSystemResumed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993369"></a>

## base::PowerMonitorDeviceSource::ThermalEventReceived

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 59 · prototype

```
void base::PowerMonitorDeviceSource::ThermalEventReceived(PowerThermalObserver::DeviceThermalState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993370"></a>

## base::PowerMonitorDeviceSource::GetCurrentThermalState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 64 · prototype

```
PowerThermalObserver::DeviceThermalState base::PowerMonitorDeviceSource::GetCurrentThermalState()
```

Комментарий исходника

```
These two methods is used for handling thermal state update requests, such
as asking for initial state when starting lisitening to thermal change.
```

<a id="sym-1993371"></a>

## base::PowerMonitorDeviceSource::SetCurrentThermalState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 65 · prototype

```
void base::PowerMonitorDeviceSource::SetCurrentThermalState(PowerThermalObserver::DeviceThermalState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993372"></a>

## base::PowerMonitorDeviceSource::PowerMessageWindow::PowerMessageWindow

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 77 · prototype

```
base::PowerMonitorDeviceSource::PowerMessageWindow::PowerMessageWindow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993373"></a>

## base::PowerMonitorDeviceSource::PowerMessageWindow::~PowerMessageWindow

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 78 · prototype

```
base::PowerMonitorDeviceSource::PowerMessageWindow::~PowerMessageWindow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993374"></a>

## base::PowerMonitorDeviceSource::PowerMessageWindow::WndProcThunk

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 81 · prototype

```
LRESULT CALLBACK base::PowerMonitorDeviceSource::PowerMessageWindow::WndProcThunk(HWND hwnd,UINT message,WPARAM wparam,LPARAM lparam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993375"></a>

## base::PowerMonitorDeviceSource::PlatformInit

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 96 · prototype

```
void base::PowerMonitorDeviceSource::PlatformInit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993376"></a>

## base::PowerMonitorDeviceSource::PlatformDestroy

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 97 · prototype

```
void base::PowerMonitorDeviceSource::PlatformDestroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993377"></a>

## base::PowerMonitorDeviceSource::SystemPowerEventCallback

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 102 · prototype

```
void base::PowerMonitorDeviceSource::SystemPowerEventCallback(void * refcon,io_service_t service,natural_t message_type,void * message_argument)
```

Комментарий исходника

```
Callback from IORegisterForSystemPower(). |refcon| is the |this| pointer.
```

<a id="sym-1993378"></a>

## base::PowerMonitorDeviceSource::IsOnBatteryPower

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 111 · prototype

```
bool base::PowerMonitorDeviceSource::IsOnBatteryPower()
```

Комментарий исходника

```
Platform-specific method to check whether the system is currently
running on battery power.  Returns true if running on batteries,
false otherwise.
```

<a id="sym-1993379"></a>

## base::PowerMonitorDeviceSource::GetCurrentThermalState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 114 · prototype

```
PowerThermalObserver::DeviceThermalState base::PowerMonitorDeviceSource::GetCurrentThermalState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993380"></a>

## base::PowerMonitorDeviceSource::GetRemainingBatteryCapacity

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 115 · prototype

```
int base::PowerMonitorDeviceSource::GetRemainingBatteryCapacity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993381"></a>

## base::PowerMonitorDeviceSource::GetInitialSpeedLimit

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 120 · prototype

```
int base::PowerMonitorDeviceSource::GetInitialSpeedLimit()
```

Комментарий исходника

```
PowerMonitorSource:
```

<a id="sym-1993382"></a>

## base::PowerMonitorDeviceSource::GetCurrentThermalState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 125 · prototype

```
PowerThermalObserver::DeviceThermalState base::PowerMonitorDeviceSource::GetCurrentThermalState()
```

Комментарий исходника

```
PowerMonitorSource:
```

<a id="sym-1993383"></a>

## base::PowerMonitorDeviceSource::GetInitialSpeedLimit

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_device_source.h, строка 126 · prototype

```
int base::PowerMonitorDeviceSource::GetInitialSpeedLimit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993384"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_features.h, строка 18 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kRemoveIOSPowerEventNotifications)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
Under this feature, iOS power monitor will not post power suspend/resume
event notifications on application entering background/foreground. This
feature can keep tcp socket connection always alive on iOS.
```

<a id="sym-1993385"></a>

## base::PowerMonitorSource::PowerMonitorSource

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 18 · prototype

```
base::PowerMonitorSource::PowerMonitorSource()
```

Вхождение вызова · строки 18–18

```
18 В теле другой функции вызывается PowerMonitorSource(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993386"></a>

## base::PowerMonitorSource::PowerMonitorSource

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 20 · prototype

```
base::PowerMonitorSource::PowerMonitorSource(const PowerMonitorSource &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993387"></a>

## base::PowerMonitorSource::operator =

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 21 · prototype

```
PowerMonitorSource & base::PowerMonitorSource::operator =(const PowerMonitorSource &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993388"></a>

## base::PowerMonitorSource::~PowerMonitorSource

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 23 · prototype

```
base::PowerMonitorSource::~PowerMonitorSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993389"></a>

## base::PowerMonitorSource::GetCurrentThermalState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 34 · prototype

```
PowerThermalObserver::DeviceThermalState base::PowerMonitorSource::GetCurrentThermalState()
```

Комментарий исходника

```
Reads the current DeviceThermalState, if available on the platform.
Otherwise, returns kUnknown.
```

<a id="sym-1993390"></a>

## base::PowerMonitorSource::GetInitialSpeedLimit

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 41 · prototype

```
int base::PowerMonitorSource::GetInitialSpeedLimit()
```

Комментарий исходника

```
Reads the initial operating system CPU speed limit, if available on the
platform. Otherwise returns PowerThermalObserver::kSpeedLimitMax.
Only called on the main thread in PowerMonitor::Initialize().
The actual speed limit value will be updated asynchronously via the
ProcessSpeedLimitEvent() if/when the value changes.
```

<a id="sym-1993391"></a>

## base::PowerMonitorSource::SetCurrentThermalState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 44 · prototype

```
void base::PowerMonitorSource::SetCurrentThermalState(PowerThermalObserver::DeviceThermalState state)
```

Комментарий исходника

```
Update the result of thermal state.
```

<a id="sym-1993392"></a>

## base::PowerMonitorSource::IsOnBatteryPower

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 49 · prototype

```
bool base::PowerMonitorSource::IsOnBatteryPower()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993393"></a>

## base::PowerMonitorSource::GetRemainingBatteryCapacity

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 53 · prototype

```
int base::PowerMonitorSource::GetRemainingBatteryCapacity()
```

Комментарий исходника

```
Read and return the current remaining battery capacity (microampere-hours).
```

<a id="sym-1993394"></a>

## base::PowerMonitorSource::DeviceThermalStateToString

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 56 · prototype

```
const char * base::PowerMonitorSource::DeviceThermalStateToString(PowerThermalObserver::DeviceThermalState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993395"></a>

## base::PowerMonitorSource::ProcessPowerEvent

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 69 · prototype

```
void base::PowerMonitorSource::ProcessPowerEvent(PowerEvent event_id)
```

Комментарий исходника

```
Process*Event should only be called from a single thread, most likely
the UI thread or, in child processes, the IO thread.
```

<a id="sym-1993396"></a>

## base::PowerMonitorSource::ProcessThermalEvent

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 70 · prototype

```
void base::PowerMonitorSource::ProcessThermalEvent(PowerThermalObserver::DeviceThermalState new_thermal_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993397"></a>

## base::PowerMonitorSource::ProcessSpeedLimitEvent

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_monitor_source.h, строка 72 · prototype

```
void base::PowerMonitorSource::ProcessSpeedLimitEvent(int speed_limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993398"></a>

## base::PowerSuspendObserver::OnSuspend

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_observer.h, строка 16 · function

```
void base::PowerSuspendObserver::OnSuspend()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1993399"></a>

## base::PowerSuspendObserver::OnResume

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_observer.h, строка 19 · function

```
void base::PowerSuspendObserver::OnResume()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1993400"></a>

## base::PowerSuspendObserver::~PowerSuspendObserver

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_observer.h, строка 22 · prototype

```
base::PowerSuspendObserver::~PowerSuspendObserver()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993401"></a>

## base::PowerStateObserver::OnPowerStateChange

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_observer.h, строка 29 · prototype

```
void base::PowerStateObserver::OnPowerStateChange(bool on_battery_power)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993402"></a>

## base::PowerStateObserver::~PowerStateObserver

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_observer.h, строка 32 · prototype

```
base::PowerStateObserver::~PowerStateObserver()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993403"></a>

## base::PowerThermalObserver::OnThermalStateChange

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_observer.h, строка 67 · prototype

```
void base::PowerThermalObserver::OnThermalStateChange(DeviceThermalState new_state)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993404"></a>

## base::PowerThermalObserver::OnSpeedLimitChange

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_observer.h, строка 72 · prototype

```
void base::PowerThermalObserver::OnSpeedLimitChange(int speed_limit)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993405"></a>

## base::PowerThermalObserver::~PowerThermalObserver

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/power_observer.h, строка 75 · prototype

```
base::PowerThermalObserver::~PowerThermalObserver()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993406"></a>

## base::SamplingEventSource::~SamplingEventSource

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/sampling_event_source.h, строка 18 · prototype

```
base::SamplingEventSource::~SamplingEventSource()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993407"></a>

## base::SamplingEventSource::Start

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/sampling_event_source.h, строка 22 · prototype

```
bool base::SamplingEventSource::Start(SamplingEventCallback callback)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993408"></a>

## base::SpeedLimitObserverWin::SpeedLimitObserverWin

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/speed_limit_observer_win.h, строка 32 · prototype

```
base::SpeedLimitObserverWin::SpeedLimitObserverWin(SpeedLimitUpdateCallback speed_limit_update_callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993409"></a>

## base::SpeedLimitObserverWin::~SpeedLimitObserverWin

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/speed_limit_observer_win.h, строка 34 · prototype

```
base::SpeedLimitObserverWin::~SpeedLimitObserverWin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993410"></a>

## base::SpeedLimitObserverWin::GetCurrentSpeedLimit

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/speed_limit_observer_win.h, строка 37 · prototype

```
int base::SpeedLimitObserverWin::GetCurrentSpeedLimit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993411"></a>

## base::SpeedLimitObserverWin::OnTimerTick

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/speed_limit_observer_win.h, строка 38 · prototype

```
void base::SpeedLimitObserverWin::OnTimerTick()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993412"></a>

## base::SpeedLimitObserverWin::EstimateThrottlingLevel

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/speed_limit_observer_win.h, строка 39 · prototype

```
float base::SpeedLimitObserverWin::EstimateThrottlingLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993413"></a>

## base::SpeedLimitObserverWin::num_cpus

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/speed_limit_observer_win.h, строка 41 · function

```
size_t base::SpeedLimitObserverWin::num_cpus() const
```

AST · строки 41–41

```
41 Возвращает num_cpus_
```

<a id="sym-1993414"></a>

## base::ThermalStateObserverMac::ThermalStateObserverMac

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/thermal_state_observer_mac.h, строка 28 · prototype

```
base::ThermalStateObserverMac::ThermalStateObserverMac(StateUpdateCallback state_update_callback,SpeedLimitUpdateCallback speed_limit_update_callback,const char * power_notification_key=kIOPMCPUPowerNotificationKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993415"></a>

## base::ThermalStateObserverMac::~ThermalStateObserverMac

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/thermal_state_observer_mac.h, строка 36 · prototype

```
base::ThermalStateObserverMac::~ThermalStateObserverMac()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993416"></a>

## base::ThermalStateObserverMac::GetCurrentThermalState

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/thermal_state_observer_mac.h, строка 38 · prototype

```
PowerThermalObserver::DeviceThermalState base::ThermalStateObserverMac::GetCurrentThermalState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993417"></a>

## base::ThermalStateObserverMac::GetCurrentSpeedLimit

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/thermal_state_observer_mac.h, строка 39 · prototype

```
int base::ThermalStateObserverMac::GetCurrentSpeedLimit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993418"></a>

## base::ThermalStateObserverMac::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/thermal_state_observer_mac.h, строка 42 · prototype

```
base::ThermalStateObserverMac::FRIEND_TEST_ALL_PREFIXES(ThermalStateObserverMacTest,StateChange)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1993419"></a>

## base::TimerSamplingEventSource::TimerSamplingEventSource

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/timer_sampling_event_source.h, строка 19 · prototype

```
base::TimerSamplingEventSource::TimerSamplingEventSource(TimeDelta interval)
```

Комментарий исходника

```
|interval| is the time interval between sampling events.
```

<a id="sym-1993420"></a>

## base::TimerSamplingEventSource::Start

Source/ThirdParty/WebRTC/5414/Include/base/power_monitor/timer_sampling_event_source.h, строка 24 · prototype

```
bool base::TimerSamplingEventSource::Start(SamplingEventCallback callback)
```

Комментарий исходника

```
SamplingEventSource:
```

<a id="sym-1993421"></a>

## base::internal::AlterEnvironment

Source/ThirdParty/WebRTC/5414/Include/base/process/environment_internal.h, строка 32 · prototype

```
BASE_EXPORT std::unique_ptr<char * []> base::internal::AlterEnvironment(const char * const * env,const EnvironmentMap & changes)
```

Комментарий исходника

```
Returns a modified environment vector constructed from the given environment
and the list of changes given in |changes|. Each key in the environment is
matched against the first element of the pairs. In the event of a match, the
value is replaced by the second of the pair, unless the second is empty, in
which case the key-value is removed.

This POSIX version takes and returns a POSIX-style environment block, which
is a null-terminated list of pointers to null-terminated strings. The
returned array will have appended to it the storage for the array itself so
there is only one pointer to manage, but this means that you can't copy the
array without keeping the original around.
```

<a id="sym-1993422"></a>

## base::internalAIX::GetProcPidDir

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_aix.h, строка 30 · prototype

```
base::FilePath base::internalAIX::GetProcPidDir(pid_t pid)
```

Комментарий исходника

```
Returns a FilePath to "/proc/pid".
```

<a id="sym-1993423"></a>

## base::internalAIX::ProcDirSlotToPid

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_aix.h, строка 36 · prototype

```
pid_t base::internalAIX::ProcDirSlotToPid(const char * d_name)
```

Комментарий исходника

```
Take a /proc directory entry named |d_name|, and if it is the directory for
a process, convert it to a pid_t.
Returns 0 on failure.
e.g. /proc/self/ will return 0, whereas /proc/1234 will return 1234.
```

<a id="sym-1993424"></a>

## base::internalAIX::ReadProcStats

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_aix.h, строка 40 · prototype

```
bool base::internalAIX::ReadProcStats(pid_t pid,std::string * buffer)
```

Комментарий исходника

```
Reads /proc/<pid>/stat into |buffer|. Returns true if the file can be read
and is non-empty.
```

<a id="sym-1993425"></a>

## base::internalAIX::ParseProcStats

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_aix.h, строка 45 · prototype

```
bool base::internalAIX::ParseProcStats(const std::string & stats_data,std::vector<std::string> * proc_stats)
```

Комментарий исходника

```
Takes |stats_data| and populates |proc_stats| with the values split by
spaces. Taking into account the 2nd field may, in itself, contain spaces.
Returns true if successful.
```

<a id="sym-1993426"></a>

## base::internalAIX::GetProcStatsFieldAsInt64

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_aix.h, строка 69 · prototype

```
int64_t base::internalAIX::GetProcStatsFieldAsInt64(const std::vector<std::string> & proc_stats,ProcStatsFields field_num)
```

Комментарий исходника

```
Reads the |field_num|th field from |proc_stats|. Returns 0 on failure.
This version does not handle the first 3 values, since the first value is
simply |pid|, and the next two values are strings.
```

<a id="sym-1993427"></a>

## base::internalAIX::GetProcStatsFieldAsSizeT

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_aix.h, строка 73 · prototype

```
size_t base::internalAIX::GetProcStatsFieldAsSizeT(const std::vector<std::string> & proc_stats,ProcStatsFields field_num)
```

Комментарий исходника

```
Same as GetProcStatsFieldAsInt64(), but for size_t values.
```

<a id="sym-1993428"></a>

## base::internalAIX::ReadProcStatsAndGetFieldAsInt64

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_aix.h, строка 78 · prototype

```
int64_t base::internalAIX::ReadProcStatsAndGetFieldAsInt64(pid_t pid,ProcStatsFields field_num)
```

Комментарий исходника

```
Convenience wrapper around GetProcStatsFieldAsInt64(), ParseProcStats() and
ReadProcStats(). See GetProcStatsFieldAsInt64() for details.
```

<a id="sym-1993429"></a>

## base::internalAIX::ReadProcStatsAndGetFieldAsSizeT

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_aix.h, строка 81 · prototype

```
size_t base::internalAIX::ReadProcStatsAndGetFieldAsSizeT(pid_t pid,ProcStatsFields field_num)
```

Комментарий исходника

```
Same as ReadProcStatsAndGetFieldAsInt64() but for size_t values.
```

<a id="sym-1993430"></a>

## base::internal::GetProcPidDir

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 37 · prototype

```
base::FilePath base::internal::GetProcPidDir(pid_t pid)
```

Комментарий исходника

```
Returns a FilePath to "/proc/pid".
```

<a id="sym-1993431"></a>

## base::internal::ReadProcFile

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 42 · prototype

```
bool base::internal::ReadProcFile(const FilePath & file,std::string * buffer)
```

Комментарий исходника

```
Reads a file from /proc into a string. This is allowed on any thread as
reading from /proc does not hit the disk. Returns true if the file can be
read and is non-empty.
```

<a id="sym-1993432"></a>

## base::internal::ProcDirSlotToPid

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 48 · prototype

```
pid_t base::internal::ProcDirSlotToPid(const char * d_name)
```

Комментарий исходника

```
Take a /proc directory entry named |d_name|, and if it is the directory for
a process, convert it to a pid_t.
Returns 0 on failure.
e.g. /proc/self/ will return 0, whereas /proc/1234 will return 1234.
```

<a id="sym-1993433"></a>

## base::internal::ReadProcStats

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 52 · prototype

```
bool base::internal::ReadProcStats(pid_t pid,std::string * buffer)
```

Комментарий исходника

```
Reads /proc/<pid>/stat into |buffer|. Returns true if the file can be read
and is non-empty.
```

<a id="sym-1993434"></a>

## base::internal::ParseProcStats

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 57 · prototype

```
bool base::internal::ParseProcStats(const std::string & stats_data,std::vector<std::string> * proc_stats)
```

Комментарий исходника

```
Takes |stats_data| and populates |proc_stats| with the values split by
spaces. Taking into account the 2nd field may, in itself, contain spaces.
Returns true if successful.
```

<a id="sym-1993435"></a>

## base::internal::GetProcStatsFieldAsInt64

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 81 · prototype

```
int64_t base::internal::GetProcStatsFieldAsInt64(const std::vector<std::string> & proc_stats,ProcStatsFields field_num)
```

Комментарий исходника

```
Reads the |field_num|th field from |proc_stats|. Returns 0 on failure.
This version does not handle the first 3 values, since the first value is
simply |pid|, and the next two values are strings.
```

<a id="sym-1993436"></a>

## base::internal::GetProcStatsFieldAsSizeT

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 85 · prototype

```
size_t base::internal::GetProcStatsFieldAsSizeT(const std::vector<std::string> & proc_stats,ProcStatsFields field_num)
```

Комментарий исходника

```
Same as GetProcStatsFieldAsInt64(), but for size_t values.
```

<a id="sym-1993437"></a>

## base::internal::ReadStatsFilendGetFieldAsInt64

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 90 · prototype

```
int64_t base::internal::ReadStatsFilendGetFieldAsInt64(const FilePath & stat_file,ProcStatsFields field_num)
```

Комментарий исходника

```
Convenience wrappers around GetProcStatsFieldAsInt64(), ParseProcStats() and
ReadProcStats(). See GetProcStatsFieldAsInt64() for details.
```

<a id="sym-1993438"></a>

## base::internal::ReadProcStatsAndGetFieldAsInt64

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 92 · prototype

```
int64_t base::internal::ReadProcStatsAndGetFieldAsInt64(pid_t pid,ProcStatsFields field_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993439"></a>

## base::internal::ReadProcSelfStatsAndGetFieldAsInt64

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 93 · prototype

```
int64_t base::internal::ReadProcSelfStatsAndGetFieldAsInt64(ProcStatsFields field_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993440"></a>

## base::internal::ReadProcStatsAndGetFieldAsSizeT

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 96 · prototype

```
size_t base::internal::ReadProcStatsAndGetFieldAsSizeT(pid_t pid,ProcStatsFields field_num)
```

Комментарий исходника

```
Same as ReadProcStatsAndGetFieldAsInt64() but for size_t values.
```

<a id="sym-1993441"></a>

## base::internal::GetBootTime

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 100 · prototype

```
Time base::internal::GetBootTime()
```

Комментарий исходника

```
Returns the time that the OS started. Clock ticks are relative to this.
```

<a id="sym-1993442"></a>

## base::internal::GetUserCpuTimeSinceBoot

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 103 · prototype

```
TimeDelta base::internal::GetUserCpuTimeSinceBoot()
```

Комментарий исходника

```
Returns the amount of time spent in user space since boot across all CPUs.
```

<a id="sym-1993443"></a>

## base::internal::ClockTicksToTimeDelta

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 106 · prototype

```
TimeDelta base::internal::ClockTicksToTimeDelta(int64_t clock_ticks)
```

Комментарий исходника

```
Converts Linux clock ticks to a wall time delta.
```

<a id="sym-1993444"></a>

## base::internal::ForEachProcessTask

Source/ThirdParty/WebRTC/5414/Include/base/process/internal_linux.h, строка 112 · function

```
void base::internal::ForEachProcessTask(base::ProcessHandle process,Lambda && lambda)
```

AST · строки 112–132

```
114 Объявляет — FilePath fd_path = GetProcPidDir(process).Append("task");
116 Объявляет — DirReaderPosix dir_reader(fd_path.value().c_str());
117 Если (!dir_reader.IsValid())
118   Завершает вызов без значения
120 Цикл — for (; dir_reader.Next();)
121   Объявляет — const char* tid_str = dir_reader.name();
122   Если (strcmp(tid_str, ".") == 0 || strcmp(tid_str, "..") == 0)
123     Переходит к следующей итерации — continue;
125   Объявляет — PlatformThreadId tid;
126   Если (!StringToInt(tid_str, &tid))
127     Переходит к следующей итерации — continue;
129   Объявляет — FilePath task_path = fd_path.Append(tid_str);
130   Вызывает lambda(tid, task_path)
```

<a id="sym-1993445"></a>

## base::KillProcesses

Source/ThirdParty/WebRTC/5414/Include/base/process/kill.h, строка 83 · prototype

```
BASE_EXPORT bool base::KillProcesses(const FilePath::StringType & executable_name,int exit_code,const ProcessFilter * filter)
```

Комментарий исходника

```
Attempts to kill all the processes on the current machine that were launched
from the given executable name, ending them with the given exit code.  If
filter is non-null, then only processes selected by the filter are killed.
Returns true if all processes were able to be killed off, false if at least
one couldn't be killed.
```

<a id="sym-1993446"></a>

## base::GetTerminationStatus

Source/ThirdParty/WebRTC/5414/Include/base/process/kill.h, строка 94 · prototype

```
BASE_EXPORT TerminationStatus base::GetTerminationStatus(ProcessHandle handle,int * exit_code)
```

Комментарий исходника

```
Get the termination status of the process by interpreting the
circumstances of the child process' death. |exit_code| is set to
the status returned by waitpid() on POSIX, and from GetExitCodeProcess() on
Windows, and may not be null.  Note that on Linux, this function
will only return a useful result the first time it is called after
the child exits (because it will reap the child and the information
will no longer be available).
```

<a id="sym-1993447"></a>

## base::GetKnownDeadTerminationStatus

Source/ThirdParty/WebRTC/5414/Include/base/process/kill.h, строка 113 · prototype

```
BASE_EXPORT TerminationStatus base::GetKnownDeadTerminationStatus(ProcessHandle handle,int * exit_code)
```

Комментарий исходника

```
Send a kill signal to the process and then wait for the process to exit
and get the termination status.

This is used in situations where it is believed that the process is dead
or dying (because communication with the child process has been cut).
In order to avoid erroneously returning that the process is still running
because the kernel is still cleaning it up, this will wait for the process
to terminate. In order to avoid the risk of hanging while waiting for the
process to terminate, send a SIGKILL to the process before waiting for the
termination status.

Note that it is not an option to call WaitForExitCode and then
GetTerminationStatus as the child will be reaped when WaitForExitCode
returns, and this information will be lost.
```

<a id="sym-1993448"></a>

## base::EnsureProcessGetsReaped

Source/ThirdParty/WebRTC/5414/Include/base/process/kill.h, строка 119 · prototype

```
BASE_EXPORT void base::EnsureProcessGetsReaped(Process process)
```

Комментарий исходника

```
Spawns a thread to wait asynchronously for the child |process| to exit
and then reaps it.
```

<a id="sym-1993449"></a>

## base::EnsureProcessTerminated

Source/ThirdParty/WebRTC/5414/Include/base/process/kill.h, строка 129 · prototype

```
BASE_EXPORT void base::EnsureProcessTerminated(Process process)
```

Комментарий исходника

```
Registers |process| to be asynchronously monitored for termination, forcibly
terminated if necessary, and reaped on exit. The caller should have signalled
|process| to exit before calling this API. The API will allow a couple of
seconds grace period before forcibly terminating |process|.
TODO(https://crbug.com/806451): The Mac implementation currently blocks the
calling thread for up to two seconds.
```

<a id="sym-1993450"></a>

## base::WaitForProcessesToExit

Source/ThirdParty/WebRTC/5414/Include/base/process/kill.h, строка 138 · prototype

```
BASE_EXPORT bool base::WaitForProcessesToExit(const FilePath::StringType & executable_name,base::TimeDelta wait,const ProcessFilter * filter)
```

Комментарий исходника

```
Wait for all the processes based on the named executable to exit.  If filter
is non-null, then only processes selected by the filter are waited on.
Returns after all processes have exited or wait_milliseconds have expired.
Returns true if all the processes exited, false otherwise.
```

<a id="sym-1993451"></a>

## base::CleanupProcesses

Source/ThirdParty/WebRTC/5414/Include/base/process/kill.h, строка 149 · prototype

```
BASE_EXPORT bool base::CleanupProcesses(const FilePath::StringType & executable_name,base::TimeDelta wait,int exit_code,const ProcessFilter * filter)
```

Комментарий исходника

```
Waits a certain amount of time (can be 0) for all the processes with a given
executable name to exit, then kills off any of them that are still around.
If filter is non-null, then only processes selected by the filter are waited
on.  Killed processes are ended with the given exit code.  Returns false if
any processes needed to be killed, true if they all exited cleanly within
the wait_milliseconds delay.
```

<a id="sym-1993452"></a>

## base::LaunchOptions::PreExecDelegate::PreExecDelegate

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 69 · prototype

```
base::LaunchOptions::PreExecDelegate::PreExecDelegate()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993453"></a>

## base::LaunchOptions::PreExecDelegate::PreExecDelegate

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 71 · prototype

```
base::LaunchOptions::PreExecDelegate::PreExecDelegate(const PreExecDelegate &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993454"></a>

## base::LaunchOptions::PreExecDelegate::operator =

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 72 · prototype

```
PreExecDelegate & base::LaunchOptions::PreExecDelegate::operator =(const PreExecDelegate &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993455"></a>

## base::LaunchOptions::PreExecDelegate::~PreExecDelegate

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 74 · prototype

```
base::LaunchOptions::PreExecDelegate::~PreExecDelegate()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993456"></a>

## base::LaunchOptions::PreExecDelegate::RunAsyncSafe

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 79 · prototype

```
void base::LaunchOptions::PreExecDelegate::RunAsyncSafe()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993457"></a>

## base::LaunchOptions::LaunchOptions

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 83 · prototype

```
base::LaunchOptions::LaunchOptions()
```

Вхождение вызова · строки 83–83

```
83 В теле другой функции вызывается LaunchOptions(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993458"></a>

## base::LaunchOptions::LaunchOptions

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 84 · prototype

```
base::LaunchOptions::LaunchOptions(const LaunchOptions &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993459"></a>

## base::LaunchOptions::~LaunchOptions

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 85 · prototype

```
base::LaunchOptions::~LaunchOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993460"></a>

## base::LaunchOptions::AddHandleToTransfer

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 256 · prototype

```
uint32_t base::LaunchOptions::AddHandleToTransfer(HandlesToTransferVector * handles_to_transfer,zx_handle_t handle)
```

Комментарий исходника

```
Allocates a unique id for |handle| in |handles_to_transfer|, inserts it,
and returns the generated id.
```

<a id="sym-1993461"></a>

## base::LaunchProcess

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 331 · prototype

```
BASE_EXPORT Process base::LaunchProcess(const CommandLine & cmdline,const LaunchOptions & options)
```

Комментарий исходника

```
Launch a process via the command line |cmdline|.
See the documentation of LaunchOptions for details on |options|.

Returns a valid Process upon success.

Unix-specific notes:
- All file descriptors open in the parent process will be closed in the
child process except for any preserved by options::fds_to_remap, and
stdin, stdout, and stderr. If not remapped by options::fds_to_remap,
stdin is reopened as /dev/null, and the child is allowed to inherit its
parent's stdout and stderr.
- If the first argument on the command line does not contain a slash,
PATH will be searched.  (See man execvp.)
```

<a id="sym-1993462"></a>

## base::LaunchProcess

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 347 · prototype

```
BASE_EXPORT Process base::LaunchProcess(const CommandLine::StringType & cmdline,const LaunchOptions & options)
```

Комментарий исходника

```
Windows-specific LaunchProcess that takes the command line as a
string.  Useful for situations where you need to control the
command line arguments directly, but prefer the CommandLine version
if launching Chrome itself. Also prefer the CommandLine version if
`options.elevated` is set because `cmdline` needs to be parsed for
ShellExecuteEx.

The first command line argument should be the path to the process,
and don't forget to quote it.

Example (including literal quotes)
cmdline = "c:\windows\explorer.exe" -foo "c:\bar\"
```

<a id="sym-1993463"></a>

## base::LaunchProcess

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 355 · prototype

```
BASE_EXPORT Process base::LaunchProcess(const std::vector<std::string> & argv,const LaunchOptions & options)
```

Комментарий исходника

```
A POSIX-specific version of LaunchProcess that takes an argv array
instead of a CommandLine.  Useful for situations where you need to
control the command line arguments directly, but prefer the
CommandLine version if launching Chrome itself.
```

<a id="sym-1993464"></a>

## base::CloseSuperfluousFds

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 362 · prototype

```
BASE_EXPORT void base::CloseSuperfluousFds(const InjectiveMultimap & saved_map)
```

Комментарий исходника

```
Close all file descriptors, except those which are a destination in the
given multimap. Only call this function in a child process where you know
that there aren't any other threads.
```

<a id="sym-1993465"></a>

## base::SetJobObjectLimitFlags

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 369 · prototype

```
BASE_EXPORT bool base::SetJobObjectLimitFlags(HANDLE job_object,DWORD limit_flags)
```

Комментарий исходника

```
Set |job_object|'s JOBOBJECT_EXTENDED_LIMIT_INFORMATION
BasicLimitInformation.LimitFlags to |limit_flags|.
```

<a id="sym-1993466"></a>

## base::RouteStdioToConsole

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 373 · prototype

```
BASE_EXPORT void base::RouteStdioToConsole(bool create_console_if_not_found)
```

Комментарий исходника

```
Output multi-process printf, cout, cerr, etc to the cmd.exe console that ran
chrome. This is not thread-safe: only call from main thread.
```

<a id="sym-1993467"></a>

## base::GetAppOutput

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 380 · prototype

```
BASE_EXPORT bool base::GetAppOutput(const CommandLine & cl,std::string * output)
```

Комментарий исходника

```
Executes the application specified by |cl| and wait for it to exit. Stores
the output (stdout) in |output|. Redirects stderr to /dev/null. Returns true
on success (application launched and exited cleanly, with exit code
indicating success).
```

<a id="sym-1993468"></a>

## base::GetAppOutputAndError

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 383 · prototype

```
BASE_EXPORT bool base::GetAppOutputAndError(const CommandLine & cl,std::string * output)
```

Комментарий исходника

```
Like GetAppOutput, but also includes stderr.
```

<a id="sym-1993469"></a>

## base::GetAppOutputWithExitCode

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 390 · prototype

```
BASE_EXPORT bool base::GetAppOutputWithExitCode(const CommandLine & cl,std::string * output,int * exit_code)
```

Комментарий исходника

```
A version of |GetAppOutput()| which also returns the exit code of the
executed command. Returns true if the application runs and exits cleanly. If
this is the case the exit code of the application is available in
|*exit_code|.
```

<a id="sym-1993470"></a>

## base::GetAppOutput

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 397 · prototype

```
BASE_EXPORT bool base::GetAppOutput(CommandLine::StringPieceType cl,std::string * output)
```

Комментарий исходника

```
A Windows-specific version of GetAppOutput that takes a command line string
instead of a CommandLine object. Useful for situations where you need to
control the command line arguments directly.
```

<a id="sym-1993471"></a>

## base::GetAppOutput

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 403 · prototype

```
BASE_EXPORT bool base::GetAppOutput(const std::vector<std::string> & argv,std::string * output)
```

Комментарий исходника

```
A POSIX-specific version of GetAppOutput that takes an argv array
instead of a CommandLine.  Useful for situations where you need to
control the command line arguments directly.
```

<a id="sym-1993472"></a>

## base::GetAppOutputAndError

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 408 · prototype

```
BASE_EXPORT bool base::GetAppOutputAndError(const std::vector<std::string> & argv,std::string * output)
```

Комментарий исходника

```
Like the above POSIX-specific version of GetAppOutput, but also includes
stderr.
```

<a id="sym-1993473"></a>

## base::RaiseProcessToHighPriority

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 414 · prototype

```
BASE_EXPORT void base::RaiseProcessToHighPriority()
```

Комментарий исходника

```
If supported on the platform, and the user has sufficent rights, increase
the current process's scheduling priority to a high priority.
```

<a id="sym-1993474"></a>

## base::LaunchOptionsForTest

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 418 · prototype

```
BASE_EXPORT LaunchOptions base::LaunchOptionsForTest()
```

Комментарий исходника

```
Creates a LaunchOptions object suitable for launching processes in a test
binary. This should not be called in production/released code.
```

<a id="sym-1993475"></a>

## base::ForkWithFlags

Source/ThirdParty/WebRTC/5414/Include/base/process/launch.h, строка 437 · prototype

```
BASE_EXPORT pid_t base::ForkWithFlags(int flags,pid_t * ptid,pid_t * ctid)
```

Комментарий исходника

```
A wrapper for clone with fork-like behavior, meaning that it returns the
child's pid in the parent and 0 in the child. |flags|, |ptid|, and |ctid| are
as in the clone system call (the CLONE_VM flag is not supported).

This function uses the libc clone wrapper (which updates libc's pid cache)
internally, so callers may expect things like getpid() to work correctly
after in both the child and parent.

As with fork(), callers should be extremely careful when calling this while
multiple threads are running, since at the time the fork happened, the
threads could have been in any state (potentially holding locks, etc.).
Callers should most likely call execve() in the child soon after calling
this.

It is unsafe to use any pthread APIs after ForkWithFlags().
However, performing an exec() will lift this restriction.
```

<a id="sym-1993476"></a>

## base::EnableTerminationOnHeapCorruption

Source/ThirdParty/WebRTC/5414/Include/base/process/memory.h, строка 19 · prototype

```
BASE_EXPORT void base::EnableTerminationOnHeapCorruption()
```

Комментарий исходника

```
Enables 'terminate on heap corruption' flag. Helps protect against heap
overflow. Has no effect if the OS doesn't provide the necessary facility.
```

<a id="sym-1993477"></a>

## base::EnableTerminationOnOutOfMemory

Source/ThirdParty/WebRTC/5414/Include/base/process/memory.h, строка 22 · prototype

```
BASE_EXPORT void base::EnableTerminationOnOutOfMemory()
```

Комментарий исходника

```
Turns on process termination if memory runs out.
```

<a id="sym-1993478"></a>

## base::AdjustOOMScore

Source/ThirdParty/WebRTC/5414/Include/base/process/memory.h, строка 40 · prototype

```
BASE_EXPORT bool base::AdjustOOMScore(ProcessId process,int score)
```

Комментарий исходника

```
This adjusts /proc/<pid>/oom_score_adj so the Linux OOM killer will
prefer to kill certain process types over others. The range for the
adjustment is [-1000, 1000], with [0, 1000] being user accessible.
If the Linux system doesn't support the newer oom_score_adj range
of [0, 1000], then we revert to using the older oom_adj, and
translate the given value into [0, 15].  Some aliasing of values
may occur in that case, of course.
```

<a id="sym-1993479"></a>

## base::internal::ReleaseAddressSpaceReservation

Source/ThirdParty/WebRTC/5414/Include/base/process/memory.h, строка 46 · prototype

```
bool base::internal::ReleaseAddressSpaceReservation()
```

Комментарий исходника

```
Returns true if address-space was released. Some configurations reserve part
of the process address-space for special allocations (e.g. WASM).
```

<a id="sym-1993480"></a>

## base::UncheckedMalloc

Source/ThirdParty/WebRTC/5414/Include/base/process/memory.h, строка 71 · prototype

```
BASE_EXPORT bool base::UncheckedMalloc(size_t size,void ** result)
```

Комментарий исходника

```
Special allocator functions for callers that want to check for OOM.
These will not abort if the allocation fails even if
EnableTerminationOnOutOfMemory has been called.
This can be useful for huge and/or unpredictable size memory allocations.
Please only use this if you really handle the case when the allocation
fails. Doing otherwise would risk security.
These functions may still crash on OOM when running under memory tools,
specifically ASan and other sanitizers.
Return value tells whether the allocation succeeded. If it fails |result| is
set to NULL, otherwise it holds the memory address.

Note: You *must* use UncheckedFree() to free() the memory allocated, not
regular free(). This also means that this a pointer allocated below cannot be
passed to realloc().
```

<a id="sym-1993481"></a>

## base::UncheckedCalloc

Source/ThirdParty/WebRTC/5414/Include/base/process/memory.h, строка 72 · prototype

```
BASE_EXPORT bool base::UncheckedCalloc(size_t num_items,size_t size,void ** result)
```

Комментарий исходника

```
Special allocator functions for callers that want to check for OOM.
These will not abort if the allocation fails even if
EnableTerminationOnOutOfMemory has been called.
This can be useful for huge and/or unpredictable size memory allocations.
Please only use this if you really handle the case when the allocation
fails. Doing otherwise would risk security.
These functions may still crash on OOM when running under memory tools,
specifically ASan and other sanitizers.
Return value tells whether the allocation succeeded. If it fails |result| is
set to NULL, otherwise it holds the memory address.

Note: You *must* use UncheckedFree() to free() the memory allocated, not
regular free(). This also means that this a pointer allocated below cannot be
passed to realloc().
```

<a id="sym-1993482"></a>

## base::UncheckedFree

Source/ThirdParty/WebRTC/5414/Include/base/process/memory.h, строка 79 · prototype

```
BASE_EXPORT void base::UncheckedFree(void * ptr)
```

Комментарий исходника

```
*Must* be used to free memory allocated with base::UncheckedMalloc() and
base::UncheckedCalloc().
TODO(crbug.com/1279371): Enforce it, when all callers are converted.
```

<a id="sym-1993483"></a>

## base::AllocateViaCFAllocatorSystemDefault

Source/ThirdParty/WebRTC/5414/Include/base/process/memory_unittest_mac.h, строка 20 · prototype

```
void * base::AllocateViaCFAllocatorSystemDefault(ssize_t size)
```

Комментарий исходника

```
Allocates memory via system allocators. Alas, they take a _signed_ size for
allocation.
```

<a id="sym-1993484"></a>

## base::AllocateViaCFAllocatorMalloc

Source/ThirdParty/WebRTC/5414/Include/base/process/memory_unittest_mac.h, строка 21 · prototype

```
void * base::AllocateViaCFAllocatorMalloc(ssize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993485"></a>

## base::AllocateViaCFAllocatorMallocZone

Source/ThirdParty/WebRTC/5414/Include/base/process/memory_unittest_mac.h, строка 22 · prototype

```
void * base::AllocateViaCFAllocatorMallocZone(ssize_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993486"></a>

## base::PortProvider::PortProvider

Source/ThirdParty/WebRTC/5414/Include/base/process/port_provider_mac.h, строка 22 · prototype

```
base::PortProvider::PortProvider()
```

Вхождение вызова · строки 22–22

```
22 В теле другой функции вызывается PortProvider(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993487"></a>

## base::PortProvider::PortProvider

Source/ThirdParty/WebRTC/5414/Include/base/process/port_provider_mac.h, строка 24 · prototype

```
base::PortProvider::PortProvider(const PortProvider &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993488"></a>

## base::PortProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/process/port_provider_mac.h, строка 25 · prototype

```
PortProvider & base::PortProvider::operator =(const PortProvider &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993489"></a>

## base::PortProvider::~PortProvider

Source/ThirdParty/WebRTC/5414/Include/base/process/port_provider_mac.h, строка 27 · prototype

```
base::PortProvider::~PortProvider()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993490"></a>

## base::PortProvider::Observer::~Observer

Source/ThirdParty/WebRTC/5414/Include/base/process/port_provider_mac.h, строка 31 · function

```
base::PortProvider::Observer::~Observer()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1993491"></a>

## base::PortProvider::Observer::OnReceivedTaskPort

Source/ThirdParty/WebRTC/5414/Include/base/process/port_provider_mac.h, строка 38 · prototype

```
void base::PortProvider::Observer::OnReceivedTaskPort(ProcessHandle process)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993492"></a>

## base::PortProvider::TaskForPid

Source/ThirdParty/WebRTC/5414/Include/base/process/port_provider_mac.h, строка 43 · prototype

```
mach_port_t base::PortProvider::TaskForPid(ProcessHandle process) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993493"></a>

## base::PortProvider::AddObserver

Source/ThirdParty/WebRTC/5414/Include/base/process/port_provider_mac.h, строка 46 · prototype

```
void base::PortProvider::AddObserver(Observer * observer)
```

Комментарий исходника

```
Observer interface.
```

<a id="sym-1993494"></a>

## base::PortProvider::RemoveObserver

Source/ThirdParty/WebRTC/5414/Include/base/process/port_provider_mac.h, строка 47 · prototype

```
void base::PortProvider::RemoveObserver(Observer * observer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993495"></a>

## base::PortProvider::NotifyObservers

Source/ThirdParty/WebRTC/5414/Include/base/process/port_provider_mac.h, строка 51 · prototype

```
void base::PortProvider::NotifyObservers(ProcessHandle process)
```

Комментарий исходника

```
Called by subclasses to send a notification to observers.
```

<a id="sym-1993496"></a>

## base::SelfPortProvider::TaskForPid

Source/ThirdParty/WebRTC/5414/Include/base/process/port_provider_mac.h, строка 63 · prototype

```
mach_port_t base::SelfPortProvider::TaskForPid(base::ProcessHandle process) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993497"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 34 · prototype

```
base::BASE_DECLARE_FEATURE(kMacAllowBackgroundingProcesses)
```

[Одноимённые определения макроса](macros.md#macro-42)

<a id="sym-1993498"></a>

## base::BASE_DECLARE_FEATURE

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 42 · prototype

```
BASE_EXPORT base::BASE_DECLARE_FEATURE(kOneGroupPerRenderer)
```

[Одноимённые определения макроса](macros.md#macro-42)

Комментарий исходника

```
OneGroupPerRenderer feature places each foreground renderer process into
its own cgroup. This will cause the scheduler to use the aggregate runtime
of all threads in the process when deciding on the next thread to schedule.
It will help guarantee fairness between renderers.
```

<a id="sym-1993499"></a>

## base::Process::Process

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 62 · prototype

```
base::Process::Process(ProcessHandle handle=kNullProcessHandle)
```

Комментарий исходника

```
On Windows, this takes ownership of |handle|. On POSIX, this does not take
ownership of |handle|.
```

<a id="sym-1993500"></a>

## base::Process::Process

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 64 · prototype

```
base::Process::Process(Process && other)
```

Вхождение вызова · строки 64–64

```
64 В теле другой функции вызывается Process(Process&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993501"></a>

## base::Process::Process

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 66 · prototype

```
base::Process::Process(const Process &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993502"></a>

## base::Process::operator =

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 67 · prototype

```
Process & base::Process::operator =(const Process &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993503"></a>

## base::Process::~Process

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 70 · prototype

```
base::Process::~Process()
```

Комментарий исходника

```
The destructor does not terminate the process.
```

<a id="sym-1993504"></a>

## base::Process::operator =

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 72 · prototype

```
Process & base::Process::operator =(Process && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993505"></a>

## base::Process::Current

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 75 · prototype

```
Process base::Process::Current()
```

Комментарий исходника

```
Returns an object for the current process.
```

<a id="sym-1993506"></a>

## base::Process::Open

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 78 · prototype

```
Process base::Process::Open(ProcessId pid)
```

Комментарий исходника

```
Returns a Process for the given |pid|.
```

<a id="sym-1993507"></a>

## base::Process::OpenWithExtraPrivileges

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 83 · prototype

```
Process base::Process::OpenWithExtraPrivileges(ProcessId pid)
```

Комментарий исходника

```
Returns a Process for the given |pid|. On Windows the handle is opened
with more access rights and must only be used by trusted code (can read the
address space and duplicate handles).
```

<a id="sym-1993508"></a>

## base::Process::OpenWithAccess

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 88 · prototype

```
Process base::Process::OpenWithAccess(ProcessId pid,DWORD desired_access)
```

Комментарий исходника

```
Returns a Process for the given |pid|, using some |desired_access|.
See ::OpenProcess documentation for valid |desired_access|.
```

<a id="sym-1993509"></a>

## base::Process::CanBackgroundProcesses

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 92 · prototype

```
bool base::Process::CanBackgroundProcesses()
```

Комментарий исходника

```
Returns true if processes can be backgrounded.
```

<a id="sym-1993510"></a>

## base::Process::TerminateCurrentProcessImmediately

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 95 · prototype

```
void base::Process::TerminateCurrentProcessImmediately(int exit_code)
```

Комментарий исходника

```
Terminates the current process immediately with |exit_code|.
```

<a id="sym-1993511"></a>

## base::Process::IsValid

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 98 · prototype

```
bool base::Process::IsValid() const
```

Комментарий исходника

```
Returns true if this objects represents a valid process.
```

<a id="sym-1993512"></a>

## base::Process::Handle

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 102 · prototype

```
ProcessHandle base::Process::Handle() const
```

Комментарий исходника

```
Returns a handle for this process. There is no guarantee about when that
handle becomes invalid because this object retains ownership.
```

<a id="sym-1993513"></a>

## base::Process::Duplicate

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 105 · prototype

```
Process base::Process::Duplicate() const
```

Комментарий исходника

```
Returns a second object that represents this process.
```

<a id="sym-1993514"></a>

## base::Process::Release

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 110 · prototype

```
ProcessHandle base::Process::Release()
```

Комментарий исходника

```
Relinquishes ownership of the handle and sets this to kNullProcessHandle.
The result may be a pseudo-handle, depending on the OS and value stored in
this.
```

<a id="sym-1993515"></a>

## base::Process::Pid

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 113 · prototype

```
ProcessId base::Process::Pid() const
```

Комментарий исходника

```
Get the PID for this process.
```

<a id="sym-1993516"></a>

## base::Process::CreationTime

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 122 · prototype

```
Time base::Process::CreationTime() const
```

Комментарий исходника

```
Get the creation time for this process. Since the Pid can be reused after a
process dies, it is useful to use both the Pid and the creation time to
uniquely identify a process.

On Android, works only if |this| is the current process, as security
features prevent an application from getting data about other processes,
even if they belong to us. Otherwise, returns Time().
```

<a id="sym-1993517"></a>

## base::Process::is_current

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 125 · prototype

```
bool base::Process::is_current() const
```

Комментарий исходника

```
Returns true if this process is the current process.
```

<a id="sym-1993518"></a>

## base::Process::unique_token

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 130 · function

```
const std::string & base::Process::unique_token() const
```

Границы Ctags · строки 130–130

```
130 Возвращает unique_token_
```

<a id="sym-1993519"></a>

## base::Process::Close

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 134 · prototype

```
void base::Process::Close()
```

Комментарий исходника

```
Close the process handle. This will not terminate the process.
```

<a id="sym-1993520"></a>

## base::Process::IsRunning

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 141 · function

```
bool base::Process::IsRunning() const
```

AST · строки 141–143

```
142 Возвращает !WaitForExitWithTimeout(base::TimeDelta(), nullptr)
```

<a id="sym-1993521"></a>

## base::Process::Terminate

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 151 · prototype

```
bool base::Process::Terminate(int exit_code,bool wait) const
```

Комментарий исходника

```
Terminates the process with extreme prejudice. The given |exit_code| will
be the exit code of the process. If |wait| is true, this method will wait
for up to one minute for the process to actually terminate.
Returns true if the process terminates within the allowed time.
NOTE: |exit_code| is only used on OS_WIN.
```

<a id="sym-1993522"></a>

## base::Process::WaitForExitOrEvent

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 163 · prototype

```
WaitExitStatus base::Process::WaitForExitOrEvent(const base::win::ScopedHandle & stop_event_handle,int * exit_code) const
```

Комментарий исходника

```
Waits for the process to exit, or the specified |stop_event_handle| to be
set. Returns value indicating which event was set. The given |exit_code|
will be the exit code of the process.
```

<a id="sym-1993523"></a>

## base::Process::WaitForExit

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 174 · prototype

```
bool base::Process::WaitForExit(int * exit_code) const
```

Комментарий исходника

```
Waits for the process to exit. Returns true on success.
On POSIX, if the process has been signaled then |exit_code| is set to -1.
On Linux this must be a child process, however on Mac and Windows it can be
any process.
NOTE: |exit_code| is optional, nullptr can be passed if the exit code is
not required.
```

<a id="sym-1993524"></a>

## base::Process::WaitForExitWithTimeout

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 179 · prototype

```
bool base::Process::WaitForExitWithTimeout(TimeDelta timeout,int * exit_code) const
```

Комментарий исходника

```
Same as WaitForExit() but only waits for up to |timeout|.
NOTE: |exit_code| is optional, nullptr can be passed if the exit code
is not required.
```

<a id="sym-1993525"></a>

## base::Process::Exited

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 186 · prototype

```
void base::Process::Exited(int exit_code) const
```

Комментарий исходника

```
Indicates that the process has exited with the specified |exit_code|.
This should be called if process exit is observed outside of this class.
(i.e. Not because Terminate or WaitForExit, above, was called.)
Note that nothing prevents this being called multiple times for a dead
process though that should be avoided.
```

<a id="sym-1993526"></a>

## base::Process::IsProcessBackgrounded

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 199 · prototype

```
bool base::Process::IsProcessBackgrounded(PortProvider * port_provider) const
```

Комментарий исходника

```
The Mac needs a Mach port in order to manipulate a process's priority,
and there's no good way to get that from base given the pid. These Mac
variants of the IsProcessBackgrounded() and SetProcessBackgrounded() API
take a port provider for this reason. See crbug.com/460102

A process is backgrounded when its task priority is
|TASK_BACKGROUND_APPLICATION|.

Returns true if the port_provider can locate a task port for the process
and it is backgrounded. If port_provider is null, returns false.
```

<a id="sym-1993527"></a>

## base::Process::SetProcessBackgrounded

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 208 · prototype

```
bool base::Process::SetProcessBackgrounded(PortProvider * port_provider,bool value)
```

Комментарий исходника

```
Set the process as backgrounded. If value is
true, the priority of the associated task will be set to
TASK_BACKGROUND_APPLICATION. If value is false, the
priority of the process will be set to TASK_FOREGROUND_APPLICATION.

Returns true if the priority was changed, false otherwise. If
|port_provider| is null, this is a no-op and it returns false.
```

<a id="sym-1993528"></a>

## base::Process::IsProcessBackgrounded

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 212 · prototype

```
bool base::Process::IsProcessBackgrounded() const
```

Комментарий исходника

```
A process is backgrounded when it's priority is lower than normal.
Return true if this process is backgrounded, false otherwise.
```

<a id="sym-1993529"></a>

## base::Process::SetProcessBackgrounded

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 218 · prototype

```
bool base::Process::SetProcessBackgrounded(bool value)
```

Комментарий исходника

```
Set a process as backgrounded. If value is true, the priority of the
process will be lowered. If value is false, the priority of the process
will be made "normal" - equivalent to default process priority.
Returns true if the priority was changed, false otherwise.
```

<a id="sym-1993530"></a>

## base::Process::GetPriority

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 222 · prototype

```
int base::Process::GetPriority() const
```

Комментарий исходника

```
Returns an integer representing the priority of a process. The meaning
of this value is OS dependent.
```

<a id="sym-1993531"></a>

## base::Process::GetPidInNamespace

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 228 · prototype

```
ProcessId base::Process::GetPidInNamespace() const
```

Комментарий исходника

```
Get the PID in its PID namespace.
If the process is not in a PID namespace or /proc/<pid>/status does not
report NSpid, kNullProcessId is returned.
```

<a id="sym-1993532"></a>

## base::Process::OneGroupPerRendererEnabledForTesting

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 233 · prototype

```
bool base::Process::OneGroupPerRendererEnabledForTesting()
```

Комментарий исходника

```
Exposes OneGroupPerRendererEnabled() to unit tests.
```

<a id="sym-1993533"></a>

## base::Process::CleanUpStaleProcessStates

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 238 · prototype

```
void base::Process::CleanUpStaleProcessStates()
```

Комментарий исходника

```
If OneGroupPerRenderer is enabled, runs at process startup to clean up
any stale cgroups that were left behind from any unclean exits of the
browser process.
```

<a id="sym-1993534"></a>

## base::Process::InitializePriority

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 244 · prototype

```
void base::Process::InitializePriority()
```

Комментарий исходника

```
Initializes the process's priority. If OneGroupPerRenderer is enabled, it
creates a unique cgroup for the process. This should be called before
SetProcessBackgrounded(). This is a no-op if the Process is not valid
or if it has already been called.
```

<a id="sym-1993535"></a>

## base::Process::CleanUpProcess

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 252 · prototype

```
void base::Process::CleanUpProcess(int remaining_retries) const
```

Комментарий исходника

```
Cleans up process state. If OneGroupPerRenderer is enabled, it cleans up
the cgroup created by InitializePriority(). If the process has not
fully terminated yet, it will post a background task to try again.
```

<a id="sym-1993536"></a>

## base::Process::CleanUpProcessAsync

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 255 · prototype

```
void base::Process::CleanUpProcessAsync() const
```

Комментарий исходника

```
Calls CleanUpProcess() on a background thread.
```

<a id="sym-1993537"></a>

## base::Process::CleanUpProcessScheduled

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 259 · prototype

```
void base::Process::CleanUpProcessScheduled(Process process,int remaining_retries)
```

Комментарий исходника

```
Used to call CleanUpProcess() on a background thread because Process is not
refcounted.
```

<a id="sym-1993538"></a>

## base::IsProcessBackgroundedCGroup

Source/ThirdParty/WebRTC/5414/Include/base/process/process.h, строка 287 · prototype

```
BASE_EXPORT bool base::IsProcessBackgroundedCGroup(const StringPiece & cgroup_contents)
```

Комментарий исходника

```
Exposed for testing.
Given the contents of the /proc/<pid>/cgroup file, determine whether the
process is backgrounded or not.
```

<a id="sym-1993539"></a>

## base::UniqueProcId::UniqueProcId

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 61 · function

```
base::UniqueProcId::UniqueProcId(ProcessId value)
```

AST · строки 61–61

```
61 Инициализирует — : value_(value)
61 Пустое тело функции.
```

<a id="sym-1993540"></a>

## base::UniqueProcId::UniqueProcId

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 62 · prototype

```
base::UniqueProcId::UniqueProcId(const UniqueProcId & other)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993541"></a>

## base::UniqueProcId::operator =

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 63 · prototype

```
UniqueProcId & base::UniqueProcId::operator =(const UniqueProcId & other)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1993542"></a>

## base::UniqueProcId::GetUnsafeValue

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 67 · function

```
ProcessId base::UniqueProcId::GetUnsafeValue() const
```

AST · строки 67–67

```
67 Возвращает value_
```

<a id="sym-1993543"></a>

## base::UniqueProcId::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 69 · function

```
bool base::UniqueProcId::operator ==(const UniqueProcId & other) const
```

Результат определяет оператор == для левого операнда value_ и правого операнда other.value_.

AST · строки 69–71

```
70 Возвращает value_ == other.value_
```

<a id="sym-1993544"></a>

## base::UniqueProcId::operator !=

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 73 · function

```
bool base::UniqueProcId::operator !=(const UniqueProcId & other) const
```

Результат определяет оператор != для левого операнда value_ и правого операнда other.value_.

AST · строки 73–75

```
74 Возвращает value_ != other.value_
```

<a id="sym-1993545"></a>

## base::UniqueProcId::operator <

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 77 · function

```
bool base::UniqueProcId::operator <(const UniqueProcId & other) const
```

Результат определяет оператор < для левого операнда value_ и правого операнда other.value_.

AST · строки 77–79

```
78 Возвращает value_ < other.value_
```

<a id="sym-1993546"></a>

## base::UniqueProcId::operator <=

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 81 · function

```
bool base::UniqueProcId::operator <=(const UniqueProcId & other) const
```

Результат определяет оператор <= для левого операнда value_ и правого операнда other.value_.

AST · строки 81–83

```
82 Возвращает value_ <= other.value_
```

<a id="sym-1993547"></a>

## base::UniqueProcId::operator >

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 85 · function

```
bool base::UniqueProcId::operator >(const UniqueProcId & other) const
```

Результат определяет оператор > для левого операнда value_ и правого операнда other.value_.

AST · строки 85–87

```
86 Возвращает value_ > other.value_
```

<a id="sym-1993548"></a>

## base::UniqueProcId::operator >=

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 89 · function

```
bool base::UniqueProcId::operator >=(const UniqueProcId & other) const
```

Результат определяет оператор >= для левого операнда value_ и правого операнда other.value_.

AST · строки 89–91

```
90 Возвращает value_ >= other.value_
```

<a id="sym-1993549"></a>

## base::operator <<

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 97 · prototype

```
std::ostream & base::operator <<(std::ostream & os,const UniqueProcId & obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993550"></a>

## base::GetCurrentProcId

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 102 · prototype

```
BASE_EXPORT ProcessId base::GetCurrentProcId()
```

Комментарий исходника

```
Returns the id of the current process.
Note that on some platforms, this is not guaranteed to be unique across
processes (use GetUniqueIdForProcess if uniqueness is required).
```

<a id="sym-1993551"></a>

## base::GetUniqueIdForProcess

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 107 · prototype

```
BASE_EXPORT UniqueProcId base::GetUniqueIdForProcess()
```

Комментарий исходника

```
Returns a unique ID for the current process. The ID will be unique across all
currently running processes within the chrome session, but IDs of terminated
processes may be reused.
```

<a id="sym-1993552"></a>

## base::InitUniqueIdForProcessInPidNamespace

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 116 · prototype

```
BASE_EXPORT void base::InitUniqueIdForProcessInPidNamespace(ProcessId pid_outside_of_namespace)
```

Комментарий исходника

```
When a process is started in a different PID namespace from the browser
process, this function must be called with the process's PID in the browser's
PID namespace in order to initialize its unique ID. Not thread safe.
WARNING: To avoid inconsistent results from GetUniqueIdForProcess, this
should only be called very early after process startup - ideally as soon
after process creation as possible.
```

<a id="sym-1993553"></a>

## base::GetCurrentProcessHandle

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 121 · prototype

```
BASE_EXPORT ProcessHandle base::GetCurrentProcessHandle()
```

Комментарий исходника

```
Returns the ProcessHandle of the current process.
```

<a id="sym-1993554"></a>

## base::GetProcId

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 129 · prototype

```
BASE_EXPORT ProcessId base::GetProcId(ProcessHandle process)
```

Комментарий исходника

```
Returns the process ID for the specified process. This is functionally the
same as Windows' GetProcessId(), but works on versions of Windows before Win
XP SP1 as well.
DEPRECATED. New code should be using Process::Pid() instead.
Note that on some platforms, this is not guaranteed to be unique across
processes.
```

<a id="sym-1993555"></a>

## base::GetParentProcessId

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 135 · prototype

```
BASE_EXPORT ProcessId base::GetParentProcessId(ProcessHandle process)
```

Комментарий исходника

```
Returns the ID for the parent of the given process. Not available on Fuchsia.
Returning a negative value indicates an error, such as if the |process| does
not exist. Returns 0 when |process| has no parent process.
```

<a id="sym-1993556"></a>

## base::GetProcessExecutablePath

Source/ThirdParty/WebRTC/5414/Include/base/process/process_handle.h, строка 140 · prototype

```
BASE_EXPORT FilePath base::GetProcessExecutablePath(ProcessHandle process)
```

Комментарий исходника

```
Returns the path to the executable of the given process.
```

<a id="sym-1993557"></a>

## base::GetCurrentProcessIntegrityLevel

Source/ThirdParty/WebRTC/5414/Include/base/process/process_info.h, строка 24 · prototype

```
BASE_EXPORT IntegrityLevel base::GetCurrentProcessIntegrityLevel()
```

Комментарий исходника

```
Returns the integrity level of the process. Returns INTEGRITY_UNKNOWN in the
case of an underlying system failure.
```

<a id="sym-1993558"></a>

## base::IsCurrentProcessElevated

Source/ThirdParty/WebRTC/5414/Include/base/process/process_info.h, строка 29 · prototype

```
BASE_EXPORT bool base::IsCurrentProcessElevated()
```

Комментарий исходника

```
Determines whether the current process is elevated. Note: in some
configurations this may be true for processes launched without using
LaunchOptions::elevated.
```

<a id="sym-1993559"></a>

## base::IsCurrentProcessInAppContainer

Source/ThirdParty/WebRTC/5414/Include/base/process/process_info.h, строка 32 · prototype

```
BASE_EXPORT bool base::IsCurrentProcessInAppContainer()
```

Комментарий исходника

```
Determines whether the current process is running within an App Container.
```

<a id="sym-1993560"></a>

## base::IsProcessSelfResponsible

Source/ThirdParty/WebRTC/5414/Include/base/process/process_info.h, строка 43 · prototype

```
BASE_EXPORT bool base::IsProcessSelfResponsible()
```

Комментарий исходника

```
Returns whether the current process is responsible for itself. See
https://bugs.chromium.org/p/chromium/issues/detail?id=945969 and
https://bugs.chromium.org/p/chromium/issues/detail?id=996993.

On versions of macOS that do not have the concept, this will always return
true.
```

<a id="sym-1993561"></a>

## base::ProcessEntry::pid

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 38 · function

```
ProcessId base::ProcessEntry::pid() const
```

AST · строки 38–38

```
38 Возвращает th32ProcessID
```

<a id="sym-1993562"></a>

## base::ProcessEntry::parent_pid

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 39 · function

```
ProcessId base::ProcessEntry::parent_pid() const
```

AST · строки 39–39

```
39 Возвращает th32ParentProcessID
```

<a id="sym-1993563"></a>

## base::ProcessEntry::exe_file

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 40 · function

```
const wchar_t * base::ProcessEntry::exe_file() const
```

AST · строки 40–40

```
40 Возвращает szExeFile
```

<a id="sym-1993564"></a>

## base::ProcessFilter::Includes

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 69 · prototype

```
bool base::ProcessFilter::Includes(const ProcessEntry & entry) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993565"></a>

## base::ProcessFilter::~ProcessFilter

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 72 · prototype

```
base::ProcessFilter::~ProcessFilter()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993566"></a>

## base::ProcessIterator::ProcessIterator

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 83 · prototype

```
base::ProcessIterator::ProcessIterator(const ProcessFilter * filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993567"></a>

## base::ProcessIterator::ProcessIterator

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 85 · prototype

```
base::ProcessIterator::ProcessIterator(const ProcessIterator &)
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993568"></a>

## base::ProcessIterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 86 · prototype

```
ProcessIterator & base::ProcessIterator::operator =(const ProcessIterator &)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993569"></a>

## base::ProcessIterator::~ProcessIterator

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 88 · prototype

```
base::ProcessIterator::~ProcessIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993570"></a>

## base::ProcessIterator::NextProcessEntry

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 95 · prototype

```
const ProcessEntry * base::ProcessIterator::NextProcessEntry()
```

Комментарий исходника

```
If there's another process that matches the given executable name,
returns a const pointer to the corresponding PROCESSENTRY32.
If there are no more matching processes, returns NULL.
The returned pointer will remain valid until NextProcessEntry()
is called again or this NamedProcessIterator goes out of scope.
```

<a id="sym-1993571"></a>

## base::ProcessIterator::Snapshot

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 98 · prototype

```
ProcessEntries base::ProcessIterator::Snapshot()
```

Комментарий исходника

```
Takes a snapshot of all the ProcessEntry found.
```

<a id="sym-1993572"></a>

## base::ProcessIterator::IncludeEntry

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 101 · prototype

```
bool base::ProcessIterator::IncludeEntry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993573"></a>

## base::ProcessIterator::entry

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 102 · function

```
const ProcessEntry & base::ProcessIterator::entry()
```

Границы Ctags · строки 102–102

```
102 Возвращает entry_
```

<a id="sym-1993574"></a>

## base::ProcessIterator::CheckForNextProcess

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 108 · prototype

```
bool base::ProcessIterator::CheckForNextProcess()
```

Комментарий исходника

```
Determines whether there's another process (regardless of executable)
left in the list of all processes.  Returns true and sets entry_ to
that process's info if there is one, false otherwise.
```

<a id="sym-1993575"></a>

## base::ProcessIterator::InitProcessEntry

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 112 · prototype

```
void base::ProcessIterator::InitProcessEntry(ProcessEntry * entry)
```

Комментарий исходника

```
Initializes a PROCESSENTRY32 data structure so that it's ready for
use with Process32First/Process32Next.
```

<a id="sym-1993576"></a>

## base::ProcessIterator::DIRClose::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 122 · function

```
void base::ProcessIterator::DIRClose::operator ()(DIR * x) const
```

AST · строки 122–125

```
123 Если (x)
124   Вызывает closedir(x)
```

<a id="sym-1993577"></a>

## base::NamedProcessIterator::NamedProcessIterator

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 144 · prototype

```
base::NamedProcessIterator::NamedProcessIterator(const FilePath::StringType & executable_name,const ProcessFilter * filter,bool use_prefix_match=false)
```

Вхождение вызова · строки 144–146

```
144 В теле другой функции вызывается NamedProcessIterator(const FilePath::StringType& executable_name, const ProcessFilter* filter, bool use_prefix_match = false). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993578"></a>

## base::NamedProcessIterator::NamedProcessIterator

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 148 · prototype

```
base::NamedProcessIterator::NamedProcessIterator(const NamedProcessIterator &)
```

Явное объявление · строки 148–148

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993579"></a>

## base::NamedProcessIterator::operator =

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 149 · prototype

```
NamedProcessIterator & base::NamedProcessIterator::operator =(const NamedProcessIterator &)
```

Явное объявление · строки 149–149

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993580"></a>

## base::NamedProcessIterator::IncludeEntry

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 154 · prototype

```
bool base::NamedProcessIterator::IncludeEntry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993581"></a>

## base::GetProcessCount

Source/ThirdParty/WebRTC/5414/Include/base/process/process_iterator.h, строка 164 · prototype

```
BASE_EXPORT int base::GetProcessCount(const FilePath::StringType & executable_name,const ProcessFilter * filter)
```

Комментарий исходника

```
Returns the number of processes on the machine that are running from the
given executable name.  If filter is non-null, then only processes selected
by the filter will be counted.
```

<a id="sym-1993582"></a>

## base::TimeValToMicroseconds

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 69 · prototype

```
BASE_EXPORT int64_t base::TimeValToMicroseconds(const struct timeval & tv)
```

Комментарий исходника

```
Convert a POSIX timeval to microseconds.
```

<a id="sym-1993583"></a>

## base::ProcessMetrics::ProcessMetrics

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 87 · prototype

```
base::ProcessMetrics::ProcessMetrics(const ProcessMetrics &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993584"></a>

## base::ProcessMetrics::operator =

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 88 · prototype

```
ProcessMetrics & base::ProcessMetrics::operator =(const ProcessMetrics &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993585"></a>

## base::ProcessMetrics::~ProcessMetrics

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 90 · prototype

```
base::ProcessMetrics::~ProcessMetrics()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993586"></a>

## base::ProcessMetrics::CreateProcessMetrics

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 94 · prototype

```
std::unique_ptr<ProcessMetrics> base::ProcessMetrics::CreateProcessMetrics(ProcessHandle process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993587"></a>

## base::ProcessMetrics::CreateProcessMetrics

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 101 · prototype

```
std::unique_ptr<ProcessMetrics> base::ProcessMetrics::CreateProcessMetrics(ProcessHandle process,PortProvider * port_provider)
```

Комментарий исходника

```
The port provider needs to outlive the ProcessMetrics object returned by
this function. If NULL is passed as provider, the returned object
only returns valid metrics if |process| is the current process.
```

<a id="sym-1993588"></a>

## base::ProcessMetrics::CreateCurrentProcessMetrics

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 108 · prototype

```
std::unique_ptr<ProcessMetrics> base::ProcessMetrics::CreateCurrentProcessMetrics()
```

Комментарий исходника

```
Creates a ProcessMetrics for the current process. This a cross-platform
convenience wrapper for CreateProcessMetrics().
```

<a id="sym-1993589"></a>

## base::ProcessMetrics::GetResidentSetSize

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 113 · prototype

```
BASE_EXPORT size_t base::ProcessMetrics::GetResidentSetSize() const
```

Комментарий исходника

```
Resident Set Size is a Linux/Android specific memory concept. Do not
attempt to extend this to other platforms.
```

<a id="sym-1993590"></a>

## base::ProcessMetrics::GetPlatformIndependentCPUUsage

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 129 · prototype

```
double base::ProcessMetrics::GetPlatformIndependentCPUUsage(TimeDelta cumulative_cpu)
```

Комментарий исходника

```
Returns the percentage of time spent executing, across all threads of the
process, in the interval since the last time the method was called, using
the current |cumulative_cpu|. Since this considers the total execution time
across all threads in a process, the result can easily exceed 100% in
multi-thread processes running on multi-core systems. In general the result
is therefore a value in the range 0% to
SysInfo::NumberOfProcessors() * 100%.

To obtain the percentage of total available CPU resources consumed by this
process over the interval, the caller must divide by NumberOfProcessors().

Since this API measures usage over an interval, it will return zero on the
first call, and an actual value only on the second and subsequent calls.
```

<a id="sym-1993591"></a>

## base::ProcessMetrics::GetPlatformIndependentCPUUsage

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 133 · prototype

```
double base::ProcessMetrics::GetPlatformIndependentCPUUsage()
```

Комментарий исходника

```
Same as the above, but automatically calls GetCumulativeCPUUsage() to
determine the current cumulative CPU.
```

<a id="sym-1993592"></a>

## base::ProcessMetrics::GetCumulativeCPUUsage

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 139 · prototype

```
TimeDelta base::ProcessMetrics::GetCumulativeCPUUsage()
```

Комментарий исходника

```
Returns the cumulative CPU usage across all threads of the process since
process start. In case of multi-core processors, a process can consume CPU
at a rate higher than wall-clock time, e.g. two cores at full utilization
will result in a time delta of 2 seconds/per 1 wall-clock second.
```

<a id="sym-1993593"></a>

## base::ProcessMetrics::GetPreciseCPUUsage

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 152 · prototype

```
double base::ProcessMetrics::GetPreciseCPUUsage(TimeDelta cumulative_cpu)
```

Комментарий исходника

```
Returns the percentage of time spent executing, across all threads of the
process, in the interval since the last time the method was called, using
the current |cumulative_cpu|.

Same as GetPlatformIndependentCPUUSage() but implemented using
`QueryProcessCycleTime` for higher precision.
```

<a id="sym-1993594"></a>

## base::ProcessMetrics::GetPreciseCPUUsage

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 156 · prototype

```
double base::ProcessMetrics::GetPreciseCPUUsage()
```

Комментарий исходника

```
Same as the above, but automatically calls GetPreciseCumulativeCPUUsage()
to determine the current cumulative CPU.
```

<a id="sym-1993595"></a>

## base::ProcessMetrics::GetPreciseCumulativeCPUUsage

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 164 · prototype

```
TimeDelta base::ProcessMetrics::GetPreciseCumulativeCPUUsage()
```

Комментарий исходника

```
Returns the cumulative CPU usage across all threads of the process since
process start. In case of multi-core processors, a process can consume CPU
at a rate higher than wall-clock time, e.g. two cores at full utilization
will result in a time delta of 2 seconds/per 1 wall-clock second.

This is implemented using `QueryProcessCycleTime` for higher precision.
```

<a id="sym-1993596"></a>

## base::ProcessMetrics::GetCumulativeCPUUsagePerThread

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 178 · prototype

```
bool base::ProcessMetrics::GetCumulativeCPUUsagePerThread(CPUUsagePerThread &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993597"></a>

## base::ProcessMetrics::GetPerThreadCumulativeCPUTimeInState

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 194 · prototype

```
bool base::ProcessMetrics::GetPerThreadCumulativeCPUTimeInState(TimeInStatePerThread &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993598"></a>

## base::ProcessMetrics::ParseProcTimeInState

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 199 · prototype

```
bool base::ProcessMetrics::ParseProcTimeInState(const std::string & content,PlatformThreadId tid,TimeInStatePerThread & time_in_state_per_thread)
```

Комментарий исходника

```
Parse the data found in /proc/<pid>/task/<tid>/time_in_state into
TimeInStatePerThread (adding to existing entries). Returns false on error.
Exposed for testing.
```

<a id="sym-1993599"></a>

## base::ProcessMetrics::GetIdleWakeupsPerSecond

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 207 · prototype

```
int base::ProcessMetrics::GetIdleWakeupsPerSecond()
```

Комментарий исходника

```
Returns the number of average idle cpu wakeups per second since the last
call.
```

<a id="sym-1993600"></a>

## base::ProcessMetrics::GetPackageIdleWakeupsPerSecond

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 223 · prototype

```
int base::ProcessMetrics::GetPackageIdleWakeupsPerSecond()
```

Комментарий исходника

```
Returns the number of average "package idle exits" per second, which have
a higher energy impact than a regular wakeup, since the last call.

From the powermetrics man page:
"With the exception of some Mac Pro systems, Mac and
iOS systems are typically single package systems, wherein all CPUs are
part of a single processor complex (typically a single IC die) with shared
logic that can include (depending on system specifics) shared last level
caches, an integrated memory controller etc. When all CPUs in the package
are idle, the hardware can power-gate significant portions of the shared
logic in addition to each individual processor's logic, as well as take
measures such as placing DRAM in to self-refresh (also referred to as
auto-refresh), place interconnects into lower-power states etc"
```

<a id="sym-1993601"></a>

## base::ProcessMetrics::GetEnergyImpact

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 227 · prototype

```
int base::ProcessMetrics::GetEnergyImpact()
```

Комментарий исходника

```
Returns "Energy Impact", a synthetic power estimation metric displayed by
macOS in Activity Monitor and the battery menu.
```

<a id="sym-1993602"></a>

## base::ProcessMetrics::GetIOCounters

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 235 · prototype

```
bool base::ProcessMetrics::GetIOCounters(IoCounters * io_counters) const
```

Комментарий исходника

```
Retrieves accounting information for all I/O operations performed by the
process.
If IO information is retrieved successfully, the function returns true
and fills in the IO_COUNTERS passed in. The function returns false
otherwise.
```

<a id="sym-1993603"></a>

## base::ProcessMetrics::GetCumulativeDiskUsageInBytes

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 239 · prototype

```
uint64_t base::ProcessMetrics::GetCumulativeDiskUsageInBytes()
```

Комментарий исходника

```
Returns the cumulative disk usage in bytes across all threads of the
process since process start.
```

<a id="sym-1993604"></a>

## base::ProcessMetrics::GetOpenFdCount

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 244 · prototype

```
int base::ProcessMetrics::GetOpenFdCount() const
```

Комментарий исходника

```
Returns the number of file descriptors currently open by the process, or
-1 on error.
```

<a id="sym-1993605"></a>

## base::ProcessMetrics::GetOpenFdSoftLimit

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 248 · prototype

```
int base::ProcessMetrics::GetOpenFdSoftLimit() const
```

Комментарий исходника

```
Returns the soft limit of file descriptors that can be opened by the
process, or -1 on error.
```

<a id="sym-1993606"></a>

## base::ProcessMetrics::GetVmSwapBytes

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 253 · prototype

```
uint64_t base::ProcessMetrics::GetVmSwapBytes() const
```

Комментарий исходника

```
Bytes of swap as reported by /proc/[pid]/status.
```

<a id="sym-1993607"></a>

## base::ProcessMetrics::GetPageFaultCounts

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 257 · prototype

```
bool base::ProcessMetrics::GetPageFaultCounts(PageFaultCounts * counts) const
```

Комментарий исходника

```
Minor and major page fault count as reported by /proc/[pid]/stat.
Returns true for success.
```

<a id="sym-1993608"></a>

## base::ProcessMetrics::GetMallocUsage

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 262 · prototype

```
size_t base::ProcessMetrics::GetMallocUsage()
```

Комментарий исходника

```
Returns total memory usage of malloc.
```

<a id="sym-1993609"></a>

## base::ProcessMetrics::ProcessMetrics

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 266 · prototype

```
base::ProcessMetrics::ProcessMetrics(ProcessHandle process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993610"></a>

## base::ProcessMetrics::CalculateIdleWakeupsPerSecond

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 273 · prototype

```
int base::ProcessMetrics::CalculateIdleWakeupsPerSecond(uint64_t absolute_idle_wakeups)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993611"></a>

## base::ProcessMetrics::CalculatePackageIdleWakeupsPerSecond

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 278 · prototype

```
int base::ProcessMetrics::CalculatePackageIdleWakeupsPerSecond(uint64_t absolute_package_idle_wakeups)
```

Комментарий исходника

```
The subset of wakeups that cause a "package exit" can be tracked on macOS.
See |GetPackageIdleWakeupsForSecond| comment for more info.
```

<a id="sym-1993612"></a>

## base::ProcessMetrics::GetCoreType

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 284 · prototype

```
CPU::CoreType base::ProcessMetrics::GetCoreType(uint32_t core_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993613"></a>

## base::ProcessMetrics::TaskForPid

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 324 · prototype

```
mach_port_t base::ProcessMetrics::TaskForPid(ProcessHandle process) const
```

Комментарий исходника

```
Queries the port provider if it's set.
```

<a id="sym-1993614"></a>

## base::GetSystemCommitCharge

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 332 · prototype

```
BASE_EXPORT size_t base::GetSystemCommitCharge()
```

Комментарий исходника

```
Returns the memory committed by the system in KBytes.
Returns 0 if it can't compute the commit charge.
```

<a id="sym-1993615"></a>

## base::GetMaxFds

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 336 · prototype

```
BASE_EXPORT size_t base::GetMaxFds()
```

Комментарий исходника

```
Returns the maximum number of file descriptors that can be open by a process
at once. If the number is unavailable, a conservative best guess is returned.
```

<a id="sym-1993616"></a>

## base::GetHandleLimit

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 339 · prototype

```
BASE_EXPORT size_t base::GetHandleLimit()
```

Комментарий исходника

```
Returns the maximum number of handles that can be open at once per process.
```

<a id="sym-1993617"></a>

## base::IncreaseFdLimitTo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 345 · prototype

```
BASE_EXPORT void base::IncreaseFdLimitTo(unsigned int max_descriptors)
```

Комментарий исходника

```
Increases the file descriptor soft limit to |max_descriptors| or the OS hard
limit, whichever is lower. If the limit is already higher than
|max_descriptors|, then nothing happens.
```

<a id="sym-1993618"></a>

## base::SystemMemoryInfoKB::SystemMemoryInfoKB

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 362 · prototype

```
base::SystemMemoryInfoKB::SystemMemoryInfoKB()
```

Вхождение вызова · строки 362–362

```
362 В теле другой функции вызывается SystemMemoryInfoKB(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993619"></a>

## base::SystemMemoryInfoKB::SystemMemoryInfoKB

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 363 · prototype

```
base::SystemMemoryInfoKB::SystemMemoryInfoKB(const SystemMemoryInfoKB & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993620"></a>

## base::SystemMemoryInfoKB::operator =

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 364 · prototype

```
SystemMemoryInfoKB & base::SystemMemoryInfoKB::operator =(const SystemMemoryInfoKB & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993621"></a>

## base::SystemMemoryInfoKB::ToValue

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 367 · prototype

```
Value base::SystemMemoryInfoKB::ToValue() const
```

Комментарий исходника

```
Serializes the platform specific fields to value.
```

<a id="sym-1993622"></a>

## base::GetSystemMemoryInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 430 · prototype

```
BASE_EXPORT bool base::GetSystemMemoryInfo(SystemMemoryInfoKB * meminfo)
```

Комментарий исходника

```
On Linux/Android/Chrome OS, system-wide memory consumption data is parsed
from /proc/meminfo and /proc/vmstat. On Windows/Mac, it is obtained using
system API calls.

Fills in the provided |meminfo| structure. Returns true on success.
Exposed for memory debugging widget.
```

<a id="sym-1993623"></a>

## base::ParseProcStatCPU

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 441 · prototype

```
BASE_EXPORT int base::ParseProcStatCPU(StringPiece input)
```

Комментарий исходника

```
Parse the data found in /proc/<pid>/stat and return the sum of the
CPU-related ticks.  Returns -1 on parse error.
Exposed for testing.
```

<a id="sym-1993624"></a>

## base::GetNumberOfThreads

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 447 · prototype

```
BASE_EXPORT int64_t base::GetNumberOfThreads(ProcessHandle process)
```

Комментарий исходника

```
Get the number of threads of |process| as available in /proc/<pid>/stat.
This should be used with care as no synchronization with running threads is
done. This is mostly useful to guarantee being single-threaded.
Returns 0 on failure.
```

<a id="sym-1993625"></a>

## base::ParseProcMeminfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 455 · prototype

```
BASE_EXPORT bool base::ParseProcMeminfo(StringPiece input,SystemMemoryInfoKB * meminfo)
```

Комментарий исходника

```
Parses a string containing the contents of /proc/meminfo
returns true on success or false for a parsing error
Exposed for testing.
```

<a id="sym-1993626"></a>

## base::VmStatInfo::ToValue

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 461 · prototype

```
Value base::VmStatInfo::ToValue() const
```

Комментарий исходника

```
Serializes the platform specific fields to value.
```

<a id="sym-1993627"></a>

## base::GetVmStatInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 471 · prototype

```
BASE_EXPORT bool base::GetVmStatInfo(VmStatInfo * vmstat)
```

Комментарий исходника

```
Retrieves data from /proc/vmstat about system-wide vm operations.
Fills in the provided |vmstat| structure. Returns true on success.
```

<a id="sym-1993628"></a>

## base::ParseProcVmstat

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 476 · prototype

```
BASE_EXPORT bool base::ParseProcVmstat(StringPiece input,VmStatInfo * vmstat)
```

Комментарий исходника

```
Parses a string containing the contents of /proc/vmstat
returns true on success or false for a parsing error
Exposed for testing.
```

<a id="sym-1993629"></a>

## base::SystemDiskInfo::SystemDiskInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 480 · prototype

```
base::SystemDiskInfo::SystemDiskInfo()
```

Вхождение вызова · строки 480–480

```
480 В теле другой функции вызывается SystemDiskInfo(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993630"></a>

## base::SystemDiskInfo::SystemDiskInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 481 · prototype

```
base::SystemDiskInfo::SystemDiskInfo(const SystemDiskInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993631"></a>

## base::SystemDiskInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 482 · prototype

```
SystemDiskInfo & base::SystemDiskInfo::operator =(const SystemDiskInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993632"></a>

## base::SystemDiskInfo::ToValue

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 485 · prototype

```
Value base::SystemDiskInfo::ToValue() const
```

Комментарий исходника

```
Serializes the platform specific fields to value.
```

<a id="sym-1993633"></a>

## base::IsValidDiskName

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 503 · prototype

```
BASE_EXPORT bool base::IsValidDiskName(StringPiece candidate)
```

Комментарий исходника

```
Checks whether the candidate string is a valid disk name, [hsv]d[a-z]+
for a generic disk or mmcblk[0-9]+ for the MMC case.
Names of disk partitions (e.g. sda1) are not valid.
```

<a id="sym-1993634"></a>

## base::GetSystemDiskInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 507 · prototype

```
BASE_EXPORT bool base::GetSystemDiskInfo(SystemDiskInfo * diskinfo)
```

Комментарий исходника

```
Retrieves data from /proc/diskstats about system-wide disk I/O.
Fills in the provided |diskinfo| structure. Returns true on success.
```

<a id="sym-1993635"></a>

## base::GetUserCpuTimeSinceBoot

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 510 · prototype

```
BASE_EXPORT TimeDelta base::GetUserCpuTimeSinceBoot()
```

Комментарий исходника

```
Returns the amount of time spent in user space since boot across all CPUs.
```

<a id="sym-1993636"></a>

## base::SwapInfo::SwapInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 518 · function

```
base::SwapInfo::SwapInfo()
```

AST · строки 518–524

```
519 Инициализирует — : num_reads(0), num_writes(0), compr_data_size(0), orig_data_size(0), mem_used_total(0)
523 Пустое тело функции.
```

<a id="sym-1993637"></a>

## base::SwapInfo::ToValue

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 527 · prototype

```
Value base::SwapInfo::ToValue() const
```

Комментарий исходника

```
Serializes the platform specific fields to value.
```

<a id="sym-1993638"></a>

## base::ParseZramMmStat

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 540 · prototype

```
BASE_EXPORT bool base::ParseZramMmStat(StringPiece mm_stat_data,SwapInfo * swap_info)
```

Комментарий исходника

```
Parses a string containing the contents of /sys/block/zram0/mm_stat.
This should be used for the new ZRAM sysfs interfaces.
Returns true on success or false for a parsing error.
Exposed for testing.
```

<a id="sym-1993639"></a>

## base::ParseZramStat

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 546 · prototype

```
BASE_EXPORT bool base::ParseZramStat(StringPiece stat_data,SwapInfo * swap_info)
```

Комментарий исходника

```
Parses a string containing the contents of /sys/block/zram0/stat
This should be used for the new ZRAM sysfs interfaces.
Returns true on success or false for a parsing error.
Exposed for testing.
```

<a id="sym-1993640"></a>

## base::GetSwapInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 551 · prototype

```
BASE_EXPORT bool base::GetSwapInfo(SwapInfo * swap_info)
```

Комментарий исходника

```
In ChromeOS, reads files from /sys/block/zram0 that contain ZRAM usage data.
Fills in the provided |swap_data| structure.
Returns true on success or false for a parsing error.
```

<a id="sym-1993641"></a>

## base::GraphicsMemoryInfoKB::ToValue

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 556 · prototype

```
Value base::GraphicsMemoryInfoKB::ToValue() const
```

Комментарий исходника

```
Serializes the platform specific fields to value.
```

<a id="sym-1993642"></a>

## base::GetGraphicsMemoryInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 566 · prototype

```
BASE_EXPORT bool base::GetGraphicsMemoryInfo(GraphicsMemoryInfoKB * gpu_meminfo)
```

Комментарий исходника

```
Report on Chrome OS graphics memory. Returns true on success.
/run/debugfs_gpu is a bind mount into /sys/kernel/debug and synchronously
reading the in-memory files in /sys is fast in most cases. On platform that
reading the graphics memory info is slow, this function returns false.
```

<a id="sym-1993643"></a>

## base::SystemPerformanceInfo::SystemPerformanceInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 571 · prototype

```
base::SystemPerformanceInfo::SystemPerformanceInfo()
```

Вхождение вызова · строки 571–571

```
571 В теле другой функции вызывается SystemPerformanceInfo(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993644"></a>

## base::SystemPerformanceInfo::SystemPerformanceInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 572 · prototype

```
base::SystemPerformanceInfo::SystemPerformanceInfo(const SystemPerformanceInfo & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993645"></a>

## base::SystemPerformanceInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 573 · prototype

```
SystemPerformanceInfo & base::SystemPerformanceInfo::operator =(const SystemPerformanceInfo & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993646"></a>

## base::SystemPerformanceInfo::ToValue

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 576 · prototype

```
Value base::SystemPerformanceInfo::ToValue() const
```

Комментарий исходника

```
Serializes the platform specific fields to value.
```

<a id="sym-1993647"></a>

## base::GetSystemPerformanceInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 607 · prototype

```
BASE_EXPORT bool base::GetSystemPerformanceInfo(SystemPerformanceInfo * info)
```

Комментарий исходника

```
Retrieves performance counters from the operating system.
Fills in the provided |info| structure. Returns true on success.
```

<a id="sym-1993648"></a>

## base::SystemMetrics::SystemMetrics

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 614 · prototype

```
base::SystemMetrics::SystemMetrics()
```

Вхождение вызова · строки 614–614

```
614 В теле другой функции вызывается SystemMetrics(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993649"></a>

## base::SystemMetrics::Sample

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 616 · prototype

```
SystemMetrics base::SystemMetrics::Sample()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993650"></a>

## base::SystemMetrics::ToValue

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 619 · prototype

```
Value base::SystemMetrics::ToValue() const
```

Комментарий исходника

```
Serializes the system metrics to value.
```

<a id="sym-1993651"></a>

## base::SystemMetrics::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 622 · prototype

```
base::SystemMetrics::FRIEND_TEST_ALL_PREFIXES(SystemMetricsTest,SystemMetrics)
```

[Одноимённые определения макроса](macros.md#macro-561)

<a id="sym-1993652"></a>

## base::GetTopInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 658 · prototype

```
BASE_EXPORT MachVMRegionResult base::GetTopInfo(mach_port_t task,mach_vm_size_t * size,mach_vm_address_t * address,vm_region_top_info_data_t * info)
```

Комментарий исходника

```
Returns info on the first memory region at or after |address|, including
resident memory and share mode. On Success, |size| reflects the size of the
memory region.
|size| and |info| are output parameters, only valid on Success.
|address| is an in-out parameter, than represents both the address to start
looking, and the start address of the memory region.
```

<a id="sym-1993653"></a>

## base::GetBasicInfo

Source/ThirdParty/WebRTC/5414/Include/base/process/process_metrics.h, строка 669 · prototype

```
BASE_EXPORT MachVMRegionResult base::GetBasicInfo(mach_port_t task,mach_vm_size_t * size,mach_vm_address_t * address,vm_region_basic_info_64 * info)
```

Комментарий исходника

```
Returns info on the first memory region at or after |address|, including
protection values. On Success, |size| reflects the size of the
memory region.
Returns info on the first memory region at or after |address|, including
resident memory and share mode.
|size| and |info| are output parameters, only valid on Success.
```

<a id="sym-1993654"></a>

## base::ArmCFITable::Parse

Source/ThirdParty/WebRTC/5414/Include/base/profiler/arm_cfi_table.h, строка 39 · prototype

```
std::unique_ptr<ArmCFITable> base::ArmCFITable::Parse(span<const uint8_t> cfi_data)
```

Комментарий исходника

```
Parses |cfi_data| and creates a ArmCFITable that reads from it.
|cfi_data| is required to remain valid for the lifetime of the object.
```

<a id="sym-1993655"></a>

## base::ArmCFITable::ArmCFITable

Source/ThirdParty/WebRTC/5414/Include/base/profiler/arm_cfi_table.h, строка 41 · prototype

```
base::ArmCFITable::ArmCFITable(span<const uint32_t> function_addresses,span<const uint16_t> entry_data_indices,span<const uint8_t> entry_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993656"></a>

## base::ArmCFITable::ArmCFITable

Source/ThirdParty/WebRTC/5414/Include/base/profiler/arm_cfi_table.h, строка 45 · prototype

```
base::ArmCFITable::ArmCFITable(const ArmCFITable &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993657"></a>

## base::ArmCFITable::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/arm_cfi_table.h, строка 46 · prototype

```
ArmCFITable & base::ArmCFITable::operator =(const ArmCFITable &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993658"></a>

## base::ArmCFITable::~ArmCFITable

Source/ThirdParty/WebRTC/5414/Include/base/profiler/arm_cfi_table.h, строка 48 · prototype

```
base::ArmCFITable::~ArmCFITable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993659"></a>

## base::ArmCFITable::FindEntryForAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/arm_cfi_table.h, строка 52 · prototype

```
absl::optional<FrameEntry> base::ArmCFITable::FindEntryForAddress(uintptr_t address) const
```

Комментарий исходника

```
Finds the CFI row for the given |address| in terms of offset from the
start of the current binary. Concurrent calls are thread safe.
```

<a id="sym-1993660"></a>

## base::ArmCFITable::GetTableSizeForTesting

Source/ThirdParty/WebRTC/5414/Include/base/profiler/arm_cfi_table.h, строка 54 · function

```
size_t base::ArmCFITable::GetTableSizeForTesting() const
```

Возвращает результат function_addresses_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает function_addresses_.size()
```

<a id="sym-1993661"></a>

## base::ChromeUnwindInfoAndroid::ChromeUnwindInfoAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwind_info_android.h, строка 86 · prototype

```
base::ChromeUnwindInfoAndroid::ChromeUnwindInfoAndroid(span<const uint8_t> unwind_instruction_table,span<const uint8_t> function_offset_table,span<const FunctionTableEntry> function_table,span<const uint32_t> page_table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993662"></a>

## base::ChromeUnwindInfoAndroid::~ChromeUnwindInfoAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwind_info_android.h, строка 90 · prototype

```
base::ChromeUnwindInfoAndroid::~ChromeUnwindInfoAndroid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993663"></a>

## base::ChromeUnwindInfoAndroid::ChromeUnwindInfoAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwind_info_android.h, строка 91 · prototype

```
base::ChromeUnwindInfoAndroid::ChromeUnwindInfoAndroid(const ChromeUnwindInfoAndroid & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993664"></a>

## base::ChromeUnwindInfoAndroid::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwind_info_android.h, строка 92 · prototype

```
ChromeUnwindInfoAndroid & base::ChromeUnwindInfoAndroid::operator =(const ChromeUnwindInfoAndroid & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993665"></a>

## base::ChromeUnwindInfoAndroid::ChromeUnwindInfoAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwind_info_android.h, строка 94 · prototype

```
base::ChromeUnwindInfoAndroid::ChromeUnwindInfoAndroid(ChromeUnwindInfoAndroid && other)
```

Вхождение вызова · строки 94–94

```
94 В теле другой функции вызывается ChromeUnwindInfoAndroid(ChromeUnwindInfoAndroid&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993666"></a>

## base::ChromeUnwindInfoAndroid::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwind_info_android.h, строка 95 · prototype

```
ChromeUnwindInfoAndroid & base::ChromeUnwindInfoAndroid::operator =(ChromeUnwindInfoAndroid && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993667"></a>

## base::CreateChromeUnwindInfoAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwind_info_android.h, строка 221 · prototype

```
BASE_EXPORT ChromeUnwindInfoAndroid base::CreateChromeUnwindInfoAndroid(span<const uint8_t> data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993668"></a>

## base::ChromeUnwinderAndroid::ChromeUnwinderAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android.h, строка 23 · prototype

```
base::ChromeUnwinderAndroid::ChromeUnwinderAndroid(const ArmCFITable * cfi_table,uintptr_t chrome_module_base_address)
```

Вхождение вызова · строки 23–24

```
23 В теле другой функции вызывается ChromeUnwinderAndroid(const ArmCFITable* cfi_table, uintptr_t chrome_module_base_address). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993669"></a>

## base::ChromeUnwinderAndroid::ChromeUnwinderAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android.h, строка 26 · prototype

```
base::ChromeUnwinderAndroid::ChromeUnwinderAndroid(const ChromeUnwinderAndroid &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993670"></a>

## base::ChromeUnwinderAndroid::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android.h, строка 27 · prototype

```
ChromeUnwinderAndroid & base::ChromeUnwinderAndroid::operator =(const ChromeUnwinderAndroid &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993671"></a>

## base::ChromeUnwinderAndroid::CanUnwindFrom

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android.h, строка 30 · prototype

```
bool base::ChromeUnwinderAndroid::CanUnwindFrom(const Frame & current_frame) const
```

Комментарий исходника

```
Unwinder:
```

<a id="sym-1993672"></a>

## base::ChromeUnwinderAndroid::TryUnwind

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android.h, строка 31 · prototype

```
UnwindResult base::ChromeUnwinderAndroid::TryUnwind(RegisterContext * thread_context,uintptr_t stack_top,std::vector<Frame> * stack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993673"></a>

## base::ChromeUnwinderAndroid::StepForTesting

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android.h, строка 35 · function

```
bool base::ChromeUnwinderAndroid::StepForTesting(RegisterContext * thread_context,uintptr_t stack_top,const ArmCFITable::FrameEntry & entry)
```

Возвращает результат Step с аргументами thread_context, stack_top, entry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–39

```
38 Возвращает Step(thread_context, stack_top, entry)
```

<a id="sym-1993674"></a>

## base::ChromeUnwinderAndroid::Step

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android.h, строка 42 · prototype

```
bool base::ChromeUnwinderAndroid::Step(RegisterContext * thread_context,uintptr_t stack_top,const ArmCFITable::FrameEntry & entry)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 38](symbols-1994.md#sym-1993673)

<a id="sym-1993675"></a>

## base::ChromeUnwinderAndroid::StepUsingLrRegister

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android.h, строка 46 · prototype

```
bool base::ChromeUnwinderAndroid::StepUsingLrRegister(RegisterContext * thread_context,uintptr_t stack_top)
```

Комментарий исходника

```
Fallback setp that attempts to use lr as return address.
```

<a id="sym-1993676"></a>

## base::ChromeUnwinderAndroidV2::ChromeUnwinderAndroidV2

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android_v2.h, строка 25 · prototype

```
base::ChromeUnwinderAndroidV2::ChromeUnwinderAndroidV2(const ChromeUnwindInfoAndroid & unwind_info,uintptr_t chrome_module_base_address,uintptr_t text_section_start_address)
```

Вхождение вызова · строки 25–27

```
25 В теле другой функции вызывается ChromeUnwinderAndroidV2(const ChromeUnwindInfoAndroid& unwind_info, uintptr_t chrome_module_base_address, uintptr_t text_section_start_address). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993677"></a>

## base::ChromeUnwinderAndroidV2::ChromeUnwinderAndroidV2

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android_v2.h, строка 28 · prototype

```
base::ChromeUnwinderAndroidV2::ChromeUnwinderAndroidV2(const ChromeUnwinderAndroidV2 &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993678"></a>

## base::ChromeUnwinderAndroidV2::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android_v2.h, строка 29 · prototype

```
ChromeUnwinderAndroidV2 & base::ChromeUnwinderAndroidV2::operator =(const ChromeUnwinderAndroidV2 &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993679"></a>

## base::ChromeUnwinderAndroidV2::CanUnwindFrom

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android_v2.h, строка 32 · prototype

```
bool base::ChromeUnwinderAndroidV2::CanUnwindFrom(const Frame & current_frame) const
```

Комментарий исходника

```
Unwinder:
```

<a id="sym-1993680"></a>

## base::ChromeUnwinderAndroidV2::TryUnwind

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android_v2.h, строка 33 · prototype

```
UnwindResult base::ChromeUnwinderAndroidV2::TryUnwind(RegisterContext * thread_context,uintptr_t stack_top,std::vector<Frame> * stack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993681"></a>

## base::ExecuteUnwindInstruction

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android_v2.h, строка 65 · prototype

```
BASE_EXPORT UnwindInstructionResult base::ExecuteUnwindInstruction(const uint8_t * & instruction,bool & pc_was_updated,RegisterContext * thread_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993682"></a>

## base::GetFirstUnwindInstructionIndexFromFunctionOffsetTableEntry

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android_v2.h, строка 93 · prototype

```
BASE_EXPORT uintptr_t base::GetFirstUnwindInstructionIndexFromFunctionOffsetTableEntry(const uint8_t * function_offset_table_entry,int instruction_offset_from_function_start)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993683"></a>

## base::GetFunctionTableIndexFromInstructionOffset

Source/ThirdParty/WebRTC/5414/Include/base/profiler/chrome_unwinder_android_v2.h, строка 108 · prototype

```
BASE_EXPORT const absl::optional<FunctionOffsetTableIndex> base::GetFunctionTableIndexFromInstructionOffset(span<const uint32_t> page_start_instructions,span<const FunctionTableEntry> function_offset_table_indices,uint32_t instruction_byte_offset_from_text_section_start)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993684"></a>

## base::Frame::Frame

Source/ThirdParty/WebRTC/5414/Include/base/profiler/frame.h, строка 16 · prototype

```
base::Frame::Frame(uintptr_t instruction_pointer,const ModuleCache::Module * module)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993685"></a>

## base::Frame::Frame

Source/ThirdParty/WebRTC/5414/Include/base/profiler/frame.h, строка 21 · prototype

```
base::Frame::Frame(uintptr_t instruction_pointer,const ModuleCache::Module * module,std::string function_name)
```

Комментарий исходника

```
TODO(crbug.com/1371105): For prototype use by Android arm browser main
thread profiling for tracing only. Update once we have a full design
for function name upload.
```

<a id="sym-1993686"></a>

## base::Frame::~Frame

Source/ThirdParty/WebRTC/5414/Include/base/profiler/frame.h, строка 24 · prototype

```
base::Frame::~Frame()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993687"></a>

## base::FramePointerUnwinder::FramePointerUnwinder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/frame_pointer_unwinder.h, строка 30 · prototype

```
base::FramePointerUnwinder::FramePointerUnwinder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993688"></a>

## base::FramePointerUnwinder::FramePointerUnwinder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/frame_pointer_unwinder.h, строка 32 · prototype

```
base::FramePointerUnwinder::FramePointerUnwinder(const FramePointerUnwinder &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993689"></a>

## base::FramePointerUnwinder::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/frame_pointer_unwinder.h, строка 33 · prototype

```
FramePointerUnwinder & base::FramePointerUnwinder::operator =(const FramePointerUnwinder &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993690"></a>

## base::FramePointerUnwinder::CanUnwindFrom

Source/ThirdParty/WebRTC/5414/Include/base/profiler/frame_pointer_unwinder.h, строка 36 · prototype

```
bool base::FramePointerUnwinder::CanUnwindFrom(const Frame & current_frame) const
```

Комментарий исходника

```
Unwinder:
```

<a id="sym-1993691"></a>

## base::FramePointerUnwinder::TryUnwind

Source/ThirdParty/WebRTC/5414/Include/base/profiler/frame_pointer_unwinder.h, строка 37 · prototype

```
UnwindResult base::FramePointerUnwinder::TryUnwind(RegisterContext * thread_context,uintptr_t stack_top,std::vector<Frame> * stack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993692"></a>

## base::LibunwindstackUnwinderAndroid::LibunwindstackUnwinderAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/libunwindstack_unwinder_android.h, строка 27 · prototype

```
base::LibunwindstackUnwinderAndroid::LibunwindstackUnwinderAndroid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993693"></a>

## base::LibunwindstackUnwinderAndroid::LibunwindstackUnwinderAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/libunwindstack_unwinder_android.h, строка 30 · prototype

```
base::LibunwindstackUnwinderAndroid::LibunwindstackUnwinderAndroid(const LibunwindstackUnwinderAndroid &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993694"></a>

## base::LibunwindstackUnwinderAndroid::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/libunwindstack_unwinder_android.h, строка 31 · prototype

```
LibunwindstackUnwinderAndroid & base::LibunwindstackUnwinderAndroid::operator =(const LibunwindstackUnwinderAndroid &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993695"></a>

## base::LibunwindstackUnwinderAndroid::InitializeModules

Source/ThirdParty/WebRTC/5414/Include/base/profiler/libunwindstack_unwinder_android.h, строка 35 · prototype

```
void base::LibunwindstackUnwinderAndroid::InitializeModules()
```

Комментарий исходника

```
Unwinder
```

<a id="sym-1993696"></a>

## base::LibunwindstackUnwinderAndroid::CanUnwindFrom

Source/ThirdParty/WebRTC/5414/Include/base/profiler/libunwindstack_unwinder_android.h, строка 36 · prototype

```
bool base::LibunwindstackUnwinderAndroid::CanUnwindFrom(const Frame & current_frame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993697"></a>

## base::LibunwindstackUnwinderAndroid::TryUnwind

Source/ThirdParty/WebRTC/5414/Include/base/profiler/libunwindstack_unwinder_android.h, строка 37 · prototype

```
UnwindResult base::LibunwindstackUnwinderAndroid::TryUnwind(RegisterContext * thread_context,uintptr_t stack_top,std::vector<Frame> * stack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993698"></a>

## base::LibunwindstackUnwinderAndroid::GetOrCreateJitDebug

Source/ThirdParty/WebRTC/5414/Include/base/profiler/libunwindstack_unwinder_android.h, строка 42 · prototype

```
unwindstack::JitDebug * base::LibunwindstackUnwinderAndroid::GetOrCreateJitDebug(unwindstack::ArchEnum arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993699"></a>

## base::LibunwindstackUnwinderAndroid::GetOrCreateDexFiles

Source/ThirdParty/WebRTC/5414/Include/base/profiler/libunwindstack_unwinder_android.h, строка 43 · prototype

```
unwindstack::DexFiles * base::LibunwindstackUnwinderAndroid::GetOrCreateDexFiles(unwindstack::ArchEnum arch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993700"></a>

## base::MetadataRecorder::MetadataRecorder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 128 · prototype

```
base::MetadataRecorder::MetadataRecorder()
```

Вхождение вызова · строки 128–128

```
128 В теле другой функции вызывается MetadataRecorder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993701"></a>

## base::MetadataRecorder::~MetadataRecorder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 129 · prototype

```
base::MetadataRecorder::~MetadataRecorder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993702"></a>

## base::MetadataRecorder::MetadataRecorder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 130 · prototype

```
base::MetadataRecorder::MetadataRecorder(const MetadataRecorder &)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993703"></a>

## base::MetadataRecorder::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 131 · prototype

```
MetadataRecorder & base::MetadataRecorder::operator =(const MetadataRecorder &)
```

Явное объявление · строки 131–131

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993704"></a>

## base::MetadataRecorder::Item::Item

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 134 · prototype

```
base::MetadataRecorder::Item::Item(uint64_t name_hash,absl::optional<int64_t> key,absl::optional<PlatformThreadId> thread_id,int64_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993705"></a>

## base::MetadataRecorder::Item::Item

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 138 · prototype

```
base::MetadataRecorder::Item::Item()
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается Item(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993706"></a>

## base::MetadataRecorder::Item::Item

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 140 · prototype

```
base::MetadataRecorder::Item::Item(const Item & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993707"></a>

## base::MetadataRecorder::Item::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 141 · prototype

```
Item & base::MetadataRecorder::Item::operator =(const Item & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993708"></a>

## base::MetadataRecorder::Set

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 159 · prototype

```
void base::MetadataRecorder::Set(uint64_t name_hash,absl::optional<int64_t> key,absl::optional<PlatformThreadId> thread_id,int64_t value)
```

Комментарий исходника

```
Sets a value for a (|name_hash|, |key|, |thread_id|) tuple, overwriting any
value previously set for the tuple. Nullopt keys are treated as just
another key state for the purpose of associating values.
```

<a id="sym-1993709"></a>

## base::MetadataRecorder::Remove

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 166 · prototype

```
void base::MetadataRecorder::Remove(uint64_t name_hash,absl::optional<int64_t> key,absl::optional<PlatformThreadId> thread_id)
```

Комментарий исходника

```
Removes the item with the specified name hash and optional key. Has no
effect if such an item does not exist.
```

<a id="sym-1993710"></a>

## base::MetadataRecorder::MetadataProvider::MetadataProvider

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 195 · prototype

```
base::MetadataRecorder::MetadataProvider::MetadataProvider(MetadataRecorder * metadata_recorder,PlatformThreadId thread_id)
```

Комментарий исходника

```
Acquires an exclusive read lock on the metadata recorder which is held
until the object is destroyed.
```

<a id="sym-1993711"></a>

## base::MetadataRecorder::MetadataProvider::UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 198 · prototype

```
~MetadataProvider () base::MetadataRecorder::MetadataProvider::UNLOCK_FUNCTION()
```

[Одноимённые определения макроса](macros.md#macro-2003)

<a id="sym-1993712"></a>

## base::MetadataRecorder::MetadataProvider::MetadataProvider

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 199 · prototype

```
base::MetadataRecorder::MetadataProvider::MetadataProvider(const MetadataProvider &)
```

Явное объявление · строки 199–199

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993713"></a>

## base::MetadataRecorder::MetadataProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 200 · prototype

```
MetadataProvider & base::MetadataRecorder::MetadataProvider::operator =(const MetadataProvider &)
```

Явное объявление · строки 200–200

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993714"></a>

## base::MetadataRecorder::MetadataProvider::GetItems

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 209 · prototype

```
size_t base::MetadataRecorder::MetadataProvider::GetItems(ItemArray * const items) const
```

Комментарий исходника

```
Retrieves the first |available_slots| items in the metadata recorder for
|thread_id| and copies them into |items|, returning the number of
metadata items that were copied. To ensure that all items can be copied,
|available slots| should be greater than or equal to
|MAX_METADATA_COUNT|. Requires NO_THREAD_SAFETY_ANALYSIS because clang's
analyzer doesn't understand the cross-class locking used in this class'
implementation.
```

<a id="sym-1993715"></a>

## base::MetadataRecorder::ItemInternal::ItemInternal

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 220 · prototype

```
base::MetadataRecorder::ItemInternal::ItemInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993716"></a>

## base::MetadataRecorder::ItemInternal::~ItemInternal

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 221 · prototype

```
base::MetadataRecorder::ItemInternal::~ItemInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993717"></a>

## base::MetadataRecorder::TryReclaimInactiveSlots

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 252 · prototype

```
size_t base::MetadataRecorder::TryReclaimInactiveSlots(size_t item_slots_used)
```

Комментарий исходника

```
Attempts to free slots in the metadata map that are currently allocated to
inactive items. May fail silently if the read lock is already held, in
which case no slots will be freed. Returns the number of item slots used
after the reclamation.
```

<a id="sym-1993718"></a>

## base::MetadataRecorder::ReclaimInactiveSlots

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 256 · prototype

```
size_t base::MetadataRecorder::ReclaimInactiveSlots(size_t item_slots_used)
```

Комментарий исходника

```
Updates item_slots_used_ to reflect the new item count and returns the
number of item slots used after the reclamation.
```

<a id="sym-1993719"></a>

## base::MetadataRecorder::GetItems

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 263 · prototype

```
size_t base::MetadataRecorder::GetItems(ItemArray * const items,PlatformThreadId thread_id) const
```

Комментарий исходника

```
Retrieves items in the metadata recorder that are active for |thread_id|
and copies them into |items|, returning the number of metadata items that
were copied.
```

<a id="sym-1993720"></a>

## base::MetadataRecorder::GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/base/profiler/metadata_recorder.h, строка 285 · prototype

```
size_t inactive_item_count_ base::MetadataRecorder::GUARDED_BY(write_lock_)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993721"></a>

## base::TransformModuleIDToBreakpadFormat

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 27 · prototype

```
BASE_EXPORT std::string base::TransformModuleIDToBreakpadFormat(StringPiece module_id)
```

Комментарий исходника

```
Converts module id to match the id that Breakpad outputs.
```

<a id="sym-1993722"></a>

## base::ModuleCache::Module::Module

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 46 · prototype

```
base::ModuleCache::Module::Module()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993723"></a>

## base::ModuleCache::Module::~Module

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 47 · prototype

```
base::ModuleCache::Module::~Module()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993724"></a>

## base::ModuleCache::Module::Module

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 49 · prototype

```
base::ModuleCache::Module::Module(const Module &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993725"></a>

## base::ModuleCache::Module::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 50 · prototype

```
Module & base::ModuleCache::Module::operator =(const Module &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993726"></a>

## base::ModuleCache::Module::GetBaseAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 53 · prototype

```
uintptr_t base::ModuleCache::Module::GetBaseAddress() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993727"></a>

## base::ModuleCache::Module::GetId

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 62 · prototype

```
std::string base::ModuleCache::Module::GetId() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993728"></a>

## base::ModuleCache::Module::GetDebugBasename

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 66 · prototype

```
FilePath base::ModuleCache::Module::GetDebugBasename() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993729"></a>

## base::ModuleCache::Module::GetSize

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 69 · prototype

```
size_t base::ModuleCache::Module::GetSize() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993730"></a>

## base::ModuleCache::Module::IsNative

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 72 · prototype

```
bool base::ModuleCache::Module::IsNative() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993731"></a>

## base::ModuleCache::AuxiliaryModuleProvider::AuxiliaryModuleProvider

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 79 · prototype

```
base::ModuleCache::AuxiliaryModuleProvider::AuxiliaryModuleProvider()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993732"></a>

## base::ModuleCache::AuxiliaryModuleProvider::AuxiliaryModuleProvider

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 80 · prototype

```
base::ModuleCache::AuxiliaryModuleProvider::AuxiliaryModuleProvider(const AuxiliaryModuleProvider &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993733"></a>

## base::ModuleCache::AuxiliaryModuleProvider::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 81 · prototype

```
AuxiliaryModuleProvider & base::ModuleCache::AuxiliaryModuleProvider::operator =(const AuxiliaryModuleProvider &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993734"></a>

## base::ModuleCache::AuxiliaryModuleProvider::TryCreateModuleForAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 83 · prototype

```
std::unique_ptr<const Module> base::ModuleCache::AuxiliaryModuleProvider::TryCreateModuleForAddress(uintptr_t address)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993735"></a>

## base::ModuleCache::AuxiliaryModuleProvider::~AuxiliaryModuleProvider

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 87 · prototype

```
base::ModuleCache::AuxiliaryModuleProvider::~AuxiliaryModuleProvider()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993736"></a>

## base::ModuleCache::ModuleCache

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 90 · prototype

```
base::ModuleCache::ModuleCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993737"></a>

## base::ModuleCache::~ModuleCache

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 91 · prototype

```
base::ModuleCache::~ModuleCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993738"></a>

## base::ModuleCache::GetModuleForAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 96 · prototype

```
const Module * base::ModuleCache::GetModuleForAddress(uintptr_t address)
```

Комментарий исходника

```
Gets the module containing |address| or nullptr if |address| is not within
a module. The returned module remains owned by and has the same lifetime as
the ModuleCache object.
```

<a id="sym-1993739"></a>

## base::ModuleCache::GetModules

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 97 · prototype

```
std::vector<const Module * > base::ModuleCache::GetModules() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993740"></a>

## base::ModuleCache::UpdateNonNativeModules

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 116 · prototype

```
void base::ModuleCache::UpdateNonNativeModules(const std::vector<const Module * > & defunct_modules,std::vector<std::unique_ptr<const Module>> new_modules)
```

Комментарий исходника

```
Updates the set of non-native modules maintained by the
ModuleCache. Non-native modules represent regions of non-native executable
code such as V8 generated code.

Note that non-native modules may be embedded within native modules, as in
the case of V8 builtin code compiled within Chrome. In that case
GetModuleForAddress() will return the non-native module rather than the
native module for the memory region it occupies.

Modules in |defunct_modules| are removed from the set of active modules;
specifically they no longer participate in the GetModuleForAddress()
lookup. They continue to exist for the lifetime of the ModuleCache,
however, so that existing references to them remain valid. Modules in
|new_modules| are added to the set of active non-native modules. Modules in
|new_modules| may not overlap with any non-native Modules already present
in ModuleCache, unless those modules are provided in |defunct_modules| in
the same call.
```

<a id="sym-1993741"></a>

## base::ModuleCache::AddCustomNativeModule

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 125 · prototype

```
void base::ModuleCache::AddCustomNativeModule(std::unique_ptr<const Module> module)
```

Комментарий исходника

```
Adds a custom native module to the cache. This is intended to support
native modules that require custom handling. In general, native modules
will be found and added automatically when invoking GetModuleForAddress().
|module| may not overlap with any native Modules already present in
ModuleCache.
```

<a id="sym-1993742"></a>

## base::ModuleCache::RegisterAuxiliaryModuleProvider

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 133 · prototype

```
void base::ModuleCache::RegisterAuxiliaryModuleProvider(AuxiliaryModuleProvider * auxiliary_module_provider)
```

Комментарий исходника

```
Registers a custom module provider for lazily creating native modules. At
most one provider can be registered at any time, and the provider must be
unregistered before being destroyed. This is intended to support native
modules that require custom handling. In general, native modules will be
found and added automatically when invoking GetModuleForAddress(). If no
module is found, this provider will be used as fallback.
```

<a id="sym-1993743"></a>

## base::ModuleCache::UnregisterAuxiliaryModuleProvider

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 137 · prototype

```
void base::ModuleCache::UnregisterAuxiliaryModuleProvider(AuxiliaryModuleProvider * auxiliary_module_provider)
```

Комментарий исходника

```
Unregisters the custom module provider.
```

<a id="sym-1993744"></a>

## base::ModuleCache::GetExistingModuleForAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 146 · prototype

```
const Module * base::ModuleCache::GetExistingModuleForAddress(uintptr_t address) const
```

Комментарий исходника

```
Gets the module containing |address| if one already exists, or nullptr
otherwise. The returned module remains owned by and has the same lifetime
as the ModuleCache object.
NOTE: Only users that create their own modules and need control over native
module creation should use this function. Everyone else should use
GetModuleForAddress().
```

<a id="sym-1993745"></a>

## base::ModuleCache::ModuleAndAddressCompare::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 156 · prototype

```
bool base::ModuleCache::ModuleAndAddressCompare::operator ()(const std::unique_ptr<const Module> & m1,const std::unique_ptr<const Module> & m2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993746"></a>

## base::ModuleCache::ModuleAndAddressCompare::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 158 · prototype

```
bool base::ModuleCache::ModuleAndAddressCompare::operator ()(const std::unique_ptr<const Module> & m1,uintptr_t address) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993747"></a>

## base::ModuleCache::ModuleAndAddressCompare::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 160 · prototype

```
bool base::ModuleCache::ModuleAndAddressCompare::operator ()(uintptr_t address,const std::unique_ptr<const Module> & m2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993748"></a>

## base::ModuleCache::CreateModuleForAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/module_cache.h, строка 166 · prototype

```
std::unique_ptr<const Module> base::ModuleCache::CreateModuleForAddress(uintptr_t address)
```

Комментарий исходника

```
Creates a Module object for the specified memory address. Returns null if
the address does not belong to a module.
```

<a id="sym-1993749"></a>

## base::UnwindStackMemoryAndroid::UnwindStackMemoryAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 23 · prototype

```
base::UnwindStackMemoryAndroid::UnwindStackMemoryAndroid(uintptr_t stack_ptr,uintptr_t stack_top)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993750"></a>

## base::UnwindStackMemoryAndroid::Read

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 26 · prototype

```
size_t base::UnwindStackMemoryAndroid::Read(uint64_t addr,void * dst,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993751"></a>

## base::NativeUnwinderAndroid::CreateMaps

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 40 · prototype

```
std::unique_ptr<unwindstack::Maps> base::NativeUnwinderAndroid::CreateMaps()
```

Комментарий исходника

```
Creates maps object from /proc/self/maps for use by NativeUnwinderAndroid.
Since this is an expensive call, the maps object should be re-used across
all profiles in a process.
```

<a id="sym-1993752"></a>

## base::NativeUnwinderAndroid::CreateProcessMemory

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 41 · prototype

```
std::unique_ptr<unwindstack::Memory> base::NativeUnwinderAndroid::CreateProcessMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993753"></a>

## base::NativeUnwinderAndroid::NativeUnwinderAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 48 · prototype

```
base::NativeUnwinderAndroid::NativeUnwinderAndroid(unwindstack::Maps * memory_regions_map,unwindstack::Memory * process_memory,uintptr_t exclude_module_with_base_address)
```

Комментарий исходника

```
|memory_regions_map| and |process_memory| must outlive this unwinder.
|exclude_module_with_base_address| is used to exclude a specific module and
let another unwinder take control. TryUnwind() will exit with
UNRECOGNIZED_FRAME and CanUnwindFrom() will return false when a frame is
encountered in that module.
```

<a id="sym-1993754"></a>

## base::NativeUnwinderAndroid::NativeUnwinderAndroid

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 53 · prototype

```
base::NativeUnwinderAndroid::NativeUnwinderAndroid(const NativeUnwinderAndroid &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993755"></a>

## base::NativeUnwinderAndroid::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 54 · prototype

```
NativeUnwinderAndroid & base::NativeUnwinderAndroid::operator =(const NativeUnwinderAndroid &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993756"></a>

## base::NativeUnwinderAndroid::InitializeModules

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 57 · prototype

```
void base::NativeUnwinderAndroid::InitializeModules()
```

Комментарий исходника

```
Unwinder
```

<a id="sym-1993757"></a>

## base::NativeUnwinderAndroid::CanUnwindFrom

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 58 · prototype

```
bool base::NativeUnwinderAndroid::CanUnwindFrom(const Frame & current_frame) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993758"></a>

## base::NativeUnwinderAndroid::TryUnwind

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 59 · prototype

```
UnwindResult base::NativeUnwinderAndroid::TryUnwind(RegisterContext * thread_context,uintptr_t stack_top,std::vector<Frame> * stack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993759"></a>

## base::NativeUnwinderAndroid::TryCreateModuleForAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 64 · prototype

```
std::unique_ptr<const ModuleCache::Module> base::NativeUnwinderAndroid::TryCreateModuleForAddress(uintptr_t address)
```

Комментарий исходника

```
ModuleCache::AuxiliaryModuleProvider
```

<a id="sym-1993760"></a>

## base::NativeUnwinderAndroid::EmitDexFrame

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_android.h, строка 68 · prototype

```
void base::NativeUnwinderAndroid::EmitDexFrame(uintptr_t dex_pc,std::vector<Frame> * stack) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993761"></a>

## base::NativeUnwinderWin::NativeUnwinderWin

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_win.h, строка 17 · prototype

```
base::NativeUnwinderWin::NativeUnwinderWin()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993762"></a>

## base::NativeUnwinderWin::NativeUnwinderWin

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_win.h, строка 19 · prototype

```
base::NativeUnwinderWin::NativeUnwinderWin(const NativeUnwinderWin &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993763"></a>

## base::NativeUnwinderWin::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_win.h, строка 20 · prototype

```
NativeUnwinderWin & base::NativeUnwinderWin::operator =(const NativeUnwinderWin &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993764"></a>

## base::NativeUnwinderWin::CanUnwindFrom

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_win.h, строка 23 · prototype

```
bool base::NativeUnwinderWin::CanUnwindFrom(const Frame & current_frame) const
```

Комментарий исходника

```
Unwinder:
```

<a id="sym-1993765"></a>

## base::NativeUnwinderWin::TryUnwind

Source/ThirdParty/WebRTC/5414/Include/base/profiler/native_unwinder_win.h, строка 24 · prototype

```
UnwindResult base::NativeUnwinderWin::TryUnwind(RegisterContext * thread_context,uintptr_t stack_top,std::vector<Frame> * stack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993766"></a>

## base::ProfileBuilder::ProfileBuilder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/profile_builder.h, строка 24 · prototype

```
base::ProfileBuilder::ProfileBuilder()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993767"></a>

## base::ProfileBuilder::ProfileBuilder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/profile_builder.h, строка 26 · prototype

```
base::ProfileBuilder::ProfileBuilder(const ProfileBuilder &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993768"></a>

## base::ProfileBuilder::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/profile_builder.h, строка 27 · prototype

```
ProfileBuilder & base::ProfileBuilder::operator =(const ProfileBuilder &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993769"></a>

## base::ProfileBuilder::~ProfileBuilder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/profile_builder.h, строка 29 · prototype

```
base::ProfileBuilder::~ProfileBuilder()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993770"></a>

## base::ProfileBuilder::GetModuleCache

Source/ThirdParty/WebRTC/5414/Include/base/profiler/profile_builder.h, строка 33 · prototype

```
ModuleCache * base::ProfileBuilder::GetModuleCache()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993771"></a>

## base::ProfileBuilder::RecordMetadata

Source/ThirdParty/WebRTC/5414/Include/base/profiler/profile_builder.h, строка 41 · function

```
void base::ProfileBuilder::RecordMetadata(const MetadataRecorder::MetadataProvider & metadata_provider)
```

AST · строки 41–42

```
42 Пустое тело функции.
```

<a id="sym-1993772"></a>

## base::ProfileBuilder::ApplyMetadataRetrospectively

Source/ThirdParty/WebRTC/5414/Include/base/profiler/profile_builder.h, строка 50 · function

```
void base::ProfileBuilder::ApplyMetadataRetrospectively(TimeTicks period_start,TimeTicks period_end,const MetadataRecorder::Item & item)
```

AST · строки 50–53

```
53 Пустое тело функции.
```

<a id="sym-1993773"></a>

## base::ProfileBuilder::OnSampleCompleted

Source/ThirdParty/WebRTC/5414/Include/base/profiler/profile_builder.h, строка 56 · prototype

```
void base::ProfileBuilder::OnSampleCompleted(std::vector<Frame> frames,TimeTicks sample_timestamp)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993774"></a>

## base::ProfileBuilder::OnProfileCompleted

Source/ThirdParty/WebRTC/5414/Include/base/profiler/profile_builder.h, строка 61 · prototype

```
void base::ProfileBuilder::OnProfileCompleted(TimeDelta profile_duration,TimeDelta sampling_period)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993775"></a>

## base::AsUintPtr

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 32 · function

```
uintptr_t & base::AsUintPtr(T * value)
```

Границы Ctags · строки 32–36

```
33 Операция — static_assert(sizeof(T) == sizeof(uintptr_t), "register state type must be of equivalent size to uintptr_t");
35 Возвращает *reinterpret_cast<uintptr_t*>(value)
```

<a id="sym-1993776"></a>

## base::RegisterContextStackPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 42 · function

```
uintptr_t & base::RegisterContextStackPointer(::CONTEXT * context)
```

Границы Ctags · строки 42–50

```
43 Ветка препроцессора — #if defined(ARCH_CPU_X86_64)
44   Возвращает context->Rsp
45   Ветка препроцессора — #elif defined(ARCH_CPU_ARM64)
46     Возвращает context->Sp
47     Ветка препроцессора — #else
48       Возвращает AsUintPtr(&context->Esp)
```

<a id="sym-1993777"></a>

## base::RegisterContextFramePointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 52 · function

```
uintptr_t & base::RegisterContextFramePointer(::CONTEXT * context)
```

Границы Ctags · строки 52–60

```
53 Ветка препроцессора — #if defined(ARCH_CPU_X86_64)
54   Возвращает context->Rbp
55   Ветка препроцессора — #elif defined(ARCH_CPU_ARM64)
56     Возвращает context->Fp
57     Ветка препроцессора — #else
58       Возвращает AsUintPtr(&context->Ebp)
```

<a id="sym-1993778"></a>

## base::RegisterContextInstructionPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 62 · function

```
uintptr_t & base::RegisterContextInstructionPointer(::CONTEXT * context)
```

Границы Ctags · строки 62–70

```
63 Ветка препроцессора — #if defined(ARCH_CPU_X86_64)
64   Возвращает context->Rip
65   Ветка препроцессора — #elif defined(ARCH_CPU_ARM64)
66     Возвращает context->Pc
67     Ветка препроцессора — #else
68       Возвращает AsUintPtr(&context->Eip)
```

<a id="sym-1993779"></a>

## base::RegisterContextStackPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 77 · function

```
uintptr_t & base::RegisterContextStackPointer(x86_thread_state64_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->__rsp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–79

```
78 Возвращает AsUintPtr(&context->__rsp)
```

<a id="sym-1993780"></a>

## base::RegisterContextFramePointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 81 · function

```
uintptr_t & base::RegisterContextFramePointer(x86_thread_state64_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->__rbp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–83

```
82 Возвращает AsUintPtr(&context->__rbp)
```

<a id="sym-1993781"></a>

## base::RegisterContextInstructionPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 85 · function

```
uintptr_t & base::RegisterContextInstructionPointer(x86_thread_state64_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->__rip. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–88

```
87 Возвращает AsUintPtr(&context->__rip)
```

<a id="sym-1993782"></a>

## base::RegisterContextStackPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 96 · function

```
uintptr_t & base::RegisterContextStackPointer(arm_thread_state64_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->__sp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–98

```
97 Возвращает AsUintPtr(&context->__sp)
```

<a id="sym-1993783"></a>

## base::RegisterContextFramePointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 100 · function

```
uintptr_t & base::RegisterContextFramePointer(arm_thread_state64_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->__fp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100–102

```
101 Возвращает AsUintPtr(&context->__fp)
```

<a id="sym-1993784"></a>

## base::RegisterContextInstructionPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 104 · function

```
uintptr_t & base::RegisterContextInstructionPointer(arm_thread_state64_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->__pc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 104–107

```
106 Возвращает AsUintPtr(&context->__pc)
```

<a id="sym-1993785"></a>

## base::RegisterContextStackPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 118 · function

```
uintptr_t & base::RegisterContextStackPointer(RegisterContext * context)
```

Границы Ctags · строки 118–120

```
119 Возвращает context->stack_pointer
```

<a id="sym-1993786"></a>

## base::RegisterContextFramePointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 122 · function

```
uintptr_t & base::RegisterContextFramePointer(RegisterContext * context)
```

Границы Ctags · строки 122–124

```
123 Возвращает context->frame_pointer
```

<a id="sym-1993787"></a>

## base::RegisterContextInstructionPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 126 · function

```
uintptr_t & base::RegisterContextInstructionPointer(RegisterContext * context)
```

Границы Ctags · строки 126–128

```
127 Возвращает context->instruction_pointer
```

<a id="sym-1993788"></a>

## base::RegisterContextStackPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 138 · function

```
uintptr_t & base::RegisterContextStackPointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->arm_sp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–140

```
139 Возвращает AsUintPtr(&context->arm_sp)
```

<a id="sym-1993789"></a>

## base::RegisterContextFramePointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 142 · function

```
uintptr_t & base::RegisterContextFramePointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->arm_fp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 142–144

```
143 Возвращает AsUintPtr(&context->arm_fp)
```

<a id="sym-1993790"></a>

## base::RegisterContextInstructionPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 146 · function

```
uintptr_t & base::RegisterContextInstructionPointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->arm_pc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 146–148

```
147 Возвращает AsUintPtr(&context->arm_pc)
```

<a id="sym-1993791"></a>

## base::RegisterContextStackPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 152 · function

```
uintptr_t & base::RegisterContextStackPointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->sp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–154

```
153 Возвращает AsUintPtr(&context->sp)
```

<a id="sym-1993792"></a>

## base::RegisterContextFramePointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 156 · function

```
uintptr_t & base::RegisterContextFramePointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->regs[29]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 156–160

```
159 Возвращает AsUintPtr(&context->regs[29])
```

<a id="sym-1993793"></a>

## base::RegisterContextInstructionPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 162 · function

```
uintptr_t & base::RegisterContextInstructionPointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->pc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 162–164

```
163 Возвращает AsUintPtr(&context->pc)
```

<a id="sym-1993794"></a>

## base::RegisterContextStackPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 168 · function

```
uintptr_t & base::RegisterContextStackPointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->gregs[REG_ESP]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 168–170

```
169 Возвращает AsUintPtr(&context->gregs[REG_ESP])
```

<a id="sym-1993795"></a>

## base::RegisterContextFramePointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 172 · function

```
uintptr_t & base::RegisterContextFramePointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->gregs[REG_EBP]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 172–174

```
173 Возвращает AsUintPtr(&context->gregs[REG_EBP])
```

<a id="sym-1993796"></a>

## base::RegisterContextInstructionPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 176 · function

```
uintptr_t & base::RegisterContextInstructionPointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->gregs[REG_EIP]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176–178

```
177 Возвращает AsUintPtr(&context->gregs[REG_EIP])
```

<a id="sym-1993797"></a>

## base::RegisterContextStackPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 182 · function

```
uintptr_t & base::RegisterContextStackPointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->gregs[REG_RSP]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182–184

```
183 Возвращает AsUintPtr(&context->gregs[REG_RSP])
```

<a id="sym-1993798"></a>

## base::RegisterContextFramePointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 186 · function

```
uintptr_t & base::RegisterContextFramePointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->gregs[REG_RBP]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–188

```
187 Возвращает AsUintPtr(&context->gregs[REG_RBP])
```

<a id="sym-1993799"></a>

## base::RegisterContextInstructionPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 190 · function

```
uintptr_t & base::RegisterContextInstructionPointer(mcontext_t * context)
```

Возвращает результат AsUintPtr с аргументами &context->gregs[REG_RIP]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–192

```
191 Возвращает AsUintPtr(&context->gregs[REG_RIP])
```

<a id="sym-1993800"></a>

## base::RegisterContextStackPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 198 · function

```
uintptr_t & base::RegisterContextStackPointer(mcontext_t * context)
```

Границы Ctags · строки 198–200

```
199 Возвращает *reinterpret_cast<uintptr_t*>(context)
```

<a id="sym-1993801"></a>

## base::RegisterContextFramePointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 202 · function

```
uintptr_t & base::RegisterContextFramePointer(mcontext_t * context)
```

Границы Ctags · строки 202–204

```
203 Возвращает *(reinterpret_cast<uintptr_t*>(context) + 1)
```

<a id="sym-1993802"></a>

## base::RegisterContextInstructionPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 206 · function

```
uintptr_t & base::RegisterContextInstructionPointer(mcontext_t * context)
```

Границы Ctags · строки 206–208

```
207 Возвращает *(reinterpret_cast<uintptr_t*>(context) + 2)
```

<a id="sym-1993803"></a>

## base::RegisterContextStackPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 221 · function

```
uintptr_t & base::RegisterContextStackPointer(RegisterContext * context)
```

Границы Ctags · строки 221–223

```
222 Возвращает context->stack_pointer
```

<a id="sym-1993804"></a>

## base::RegisterContextFramePointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 225 · function

```
uintptr_t & base::RegisterContextFramePointer(RegisterContext * context)
```

Границы Ctags · строки 225–227

```
226 Возвращает context->frame_pointer
```

<a id="sym-1993805"></a>

## base::RegisterContextInstructionPointer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/register_context.h, строка 229 · function

```
uintptr_t & base::RegisterContextInstructionPointer(RegisterContext * context)
```

Границы Ctags · строки 229–231

```
230 Возвращает context->instruction_pointer
```

<a id="sym-1993806"></a>

## base::SampleMetadata::SampleMetadata

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 71 · prototype

```
base::SampleMetadata::SampleMetadata(StringPiece name,SampleMetadataScope scope)
```

Комментарий исходника

```
Set the metadata value associated with |name| to be recorded for |scope|.
```

<a id="sym-1993807"></a>

## base::SampleMetadata::SampleMetadata

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 73 · prototype

```
base::SampleMetadata::SampleMetadata(const SampleMetadata &)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993808"></a>

## base::SampleMetadata::~SampleMetadata

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 74 · prototype

```
base::SampleMetadata::~SampleMetadata()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993809"></a>

## base::SampleMetadata::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 76 · prototype

```
SampleMetadata & base::SampleMetadata::operator =(const SampleMetadata &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993810"></a>

## base::SampleMetadata::Set

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 81 · prototype

```
void base::SampleMetadata::Set(int64_t value)
```

Комментарий исходника

```
Set the metadata value associated with |name| in the process-global stack
sampling profiler metadata, overwriting any previous value set for that
|name|.
```

<a id="sym-1993811"></a>

## base::SampleMetadata::Set

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 92 · prototype

```
void base::SampleMetadata::Set(int64_t key,int64_t value)
```

Комментарий исходника

```
Set the metadata value associated with the pair (|name|, |key|) in the
process-global stack sampling profiler metadata, overwriting any previous
value set for that (|name|, |key|) pair. This constructor allows the
metadata to be associated with an additional user-defined key. One might
supply a key based on the frame id, for example, to distinguish execution
in service of scrolling between different frames. Prefer the previous
function if no user-defined metadata is required. Note: values specified
for a name and key are stored separately from values specified with only a
name.
```

<a id="sym-1993812"></a>

## base::SampleMetadata::Remove

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 98 · prototype

```
void base::SampleMetadata::Remove()
```

Комментарий исходника

```
Removes the metadata item with the specified name from the process-global
stack sampling profiler metadata.

If such an item doesn't exist, this has no effect.
```

<a id="sym-1993813"></a>

## base::SampleMetadata::Remove

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 105 · prototype

```
void base::SampleMetadata::Remove(int64_t key)
```

Комментарий исходника

```
Removes the metadata item with the specified (|name|, |key|) pair from the
process-global stack sampling profiler metadata. This function does not
alter values set with the name |name| but no key.

If such an item doesn't exist, this has no effect.
```

<a id="sym-1993814"></a>

## base::ScopedSampleMetadata::ScopedSampleMetadata

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 118 · prototype

```
base::ScopedSampleMetadata::ScopedSampleMetadata(StringPiece name,int64_t value,SampleMetadataScope scope)
```

Комментарий исходника

```
Set the metadata value associated with |name| for |scope|.
```

<a id="sym-1993815"></a>

## base::ScopedSampleMetadata::ScopedSampleMetadata

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 129 · prototype

```
base::ScopedSampleMetadata::ScopedSampleMetadata(StringPiece name,int64_t key,int64_t value,SampleMetadataScope scope)
```

Комментарий исходника

```
Set the metadata value associated with the pair (|name|, |key|) for
|scope|. This constructor allows the metadata to be associated with an
additional user-defined key. One might supply a key based on the frame id,
for example, to distinguish execution in service of scrolling between
different frames. Prefer the previous constructor if no user-defined
metadata is required. Note: values specified for a name and key are stored
separately from values specified with only a name.
```

<a id="sym-1993816"></a>

## base::ScopedSampleMetadata::ScopedSampleMetadata

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 134 · prototype

```
base::ScopedSampleMetadata::ScopedSampleMetadata(const ScopedSampleMetadata &)
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993817"></a>

## base::ScopedSampleMetadata::~ScopedSampleMetadata

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 135 · prototype

```
base::ScopedSampleMetadata::~ScopedSampleMetadata()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993818"></a>

## base::ScopedSampleMetadata::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 137 · prototype

```
ScopedSampleMetadata & base::ScopedSampleMetadata::operator =(const ScopedSampleMetadata &)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993819"></a>

## base::ApplyMetadataToPastSamples

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 154 · prototype

```
BASE_EXPORT void base::ApplyMetadataToPastSamples(TimeTicks period_start,TimeTicks period_end,StringPiece name,int64_t value,SampleMetadataScope scope)
```

Комментарий исходника

```
Applies the specified metadata to samples already recorded between
|period_start| and |period_end| in all thread's active profiles, subject to
the condition that the profile fully encompasses the period and the profile
has not already completed. The condition ensures that the metadata is applied
only if all execution during its scope was seen in the profile. This avoids
biasng the samples towards the 'middle' of the execution seen during the
metadata scope (i.e. because the start or end of execution was missed), at
the cost of missing execution that are longer than the profiling period, or
extend before or after it. |period_end| must be <= TimeTicks::Now().
```

<a id="sym-1993820"></a>

## base::ApplyMetadataToPastSamples

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 159 · prototype

```
BASE_EXPORT void base::ApplyMetadataToPastSamples(TimeTicks period_start,TimeTicks period_end,StringPiece name,int64_t key,int64_t value,SampleMetadataScope scope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993821"></a>

## base::GetSampleMetadataRecorder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sample_metadata.h, строка 170 · prototype

```
BASE_EXPORT MetadataRecorder * base::GetSampleMetadataRecorder()
```

Комментарий исходника

```
Returns the process-global metadata recorder instance used for tracking
sampling profiler metadata.

This function should not be called by non-profiler related code.
```

<a id="sym-1993822"></a>

## base::GetSamplingProfilerCurrentThreadToken

Source/ThirdParty/WebRTC/5414/Include/base/profiler/sampling_profiler_thread_token.h, строка 36 · prototype

```
BASE_EXPORT SamplingProfilerThreadToken base::GetSamplingProfilerCurrentThreadToken()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993823"></a>

## base::GetThreadStackBaseAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_base_address_posix.h, строка 28 · prototype

```
BASE_EXPORT absl::optional<uintptr_t> base::GetThreadStackBaseAddress(PlatformThreadId id,pthread_t pthread_id)
```

Комментарий исходника

```
Returns the base address of the stack for the given thread. (The address of
the start of the stack, the highest addressable byte, where the frame of the
first function on the thread is.)

|id| and |pthread_id| must refer to the same thread.

On Linux & ChromeOS, if the sandbox has been engaged, this may crash if
|id| and |pthread_id| refer to any thread except the current one.

May return nullopt on Android if the thread's memory range is not found in
/proc/self/maps.
```

<a id="sym-1993824"></a>

## base::StackBuffer::StackBuffer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_buffer.h, строка 30 · prototype

```
base::StackBuffer::StackBuffer(size_t buffer_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993825"></a>

## base::StackBuffer::StackBuffer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_buffer.h, строка 32 · prototype

```
base::StackBuffer::StackBuffer(const StackBuffer &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993826"></a>

## base::StackBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_buffer.h, строка 33 · prototype

```
StackBuffer & base::StackBuffer::operator =(const StackBuffer &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993827"></a>

## base::StackBuffer::~StackBuffer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_buffer.h, строка 35 · prototype

```
base::StackBuffer::~StackBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993828"></a>

## base::StackBuffer::buffer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_buffer.h, строка 38 · function

```
uintptr_t * base::StackBuffer::buffer() const
```

Возвращает результат buffer_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает buffer_.get()
```

<a id="sym-1993829"></a>

## base::StackBuffer::size

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_buffer.h, строка 44 · function

```
size_t base::StackBuffer::size() const
```

AST · строки 44–44

```
44 Возвращает size_
```

<a id="sym-1993830"></a>

## base::StackBuffer::MarkUpperBufferContentsAsUnneeded

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_buffer.h, строка 58 · prototype

```
void base::StackBuffer::MarkUpperBufferContentsAsUnneeded(size_t retained_bytes)
```

Комментарий исходника

```
Tell the kernel that we no longer need the data currently in the upper
parts of the buffer and that the kernel may discard it to free up space.
Specifically, the bytes from |(uint8_t*)buffer + retained_bytes| to the
end of the buffer may be discarded, while the bytes from |buffer| to
|(uint8_t*)buffer + retained_bytes - 1| will not be affected.
The program can still write to that part of the buffer, but should not read
from that part of buffer until after the next write. (The contents of that
part of the buffer are undefined.)
After calling this function, there may be a page fault on the next write to
that area, so it should only be called when parts of the buffer were
written to and will probably not be written to again soon.
```

<a id="sym-1993831"></a>

## base::StackCopier::Delegate::~Delegate

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_copier.h, строка 29 · function

```
base::StackCopier::Delegate::~Delegate()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1993832"></a>

## base::StackCopier::Delegate::OnStackCopy

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_copier.h, строка 37 · prototype

```
void base::StackCopier::Delegate::OnStackCopy()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993833"></a>

## base::StackCopier::~StackCopier

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_copier.h, строка 40 · prototype

```
base::StackCopier::~StackCopier()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993834"></a>

## base::StackCopier::CopyStack

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_copier.h, строка 46 · prototype

```
bool base::StackCopier::CopyStack(StackBuffer * stack_buffer,uintptr_t * stack_top,TimeTicks * timestamp,RegisterContext * thread_context,Delegate * delegate)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993835"></a>

## base::StackCopier::RewritePointerIfInOriginalStack

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_copier.h, строка 57 · prototype

```
uintptr_t base::StackCopier::RewritePointerIfInOriginalStack(const uint8_t * original_stack_bottom,const uintptr_t * original_stack_top,const uint8_t * stack_copy_bottom,uintptr_t pointer)
```

Комментарий исходника

```
If the value at |pointer| points to the original stack, rewrite it to point
to the corresponding location in the copied stack.

NO HEAP ALLOCATIONS.
```

<a id="sym-1993836"></a>

## base::StackCopier::CopyStackContentsAndRewritePointers

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_copier.h, строка 87 · prototype

```
const uint8_t * base::StackCopier::CopyStackContentsAndRewritePointers(const uint8_t * original_stack_bottom,const uintptr_t * original_stack_top,size_t platform_stack_alignment,uintptr_t * stack_buffer_bottom)
```

Комментарий исходника

```
Copies the stack to a buffer while rewriting possible pointers to locations
within the stack to point to the corresponding locations in the copy. This
is necessary to handle stack frames with dynamic stack allocation, where a
pointer to the beginning of the dynamic allocation area is stored on the
stack and/or in a non-volatile register.

Eager rewriting of anything that looks like a pointer to the stack, as done
in this function, does not adversely affect the stack unwinding. The only
other values on the stack the unwinding depends on are return addresses,
which should not point within the stack memory. The rewriting is guaranteed
to catch all pointers because the stacks are guaranteed by the ABI to be
sizeof(uintptr_t*) aligned.

|original_stack_bottom| and |original_stack_top| are different pointer
types due on their differing guaranteed alignments -- the bottom may only
be 1-byte aligned while the top is aligned to double the pointer width.

Returns a pointer to the bottom address in the copied stack. This value
matches the alignment of |original_stack_bottom| to ensure that the stack
contents have the same alignment as in the original stack. As a result the
value will be different than |stack_buffer_bottom| if
|original_stack_bottom| is not aligned to double the pointer width.

NO HEAP ALLOCATIONS.
```

<a id="sym-1993837"></a>

## base::StackCopierSignal::StackCopierSignal

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_copier_signal.h, строка 21 · prototype

```
base::StackCopierSignal::StackCopierSignal(std::unique_ptr<ThreadDelegate> thread_delegate)
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается StackCopierSignal(std::unique_ptr<ThreadDelegate> thread_delegate). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993838"></a>

## base::StackCopierSignal::CopyStack

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_copier_signal.h, строка 25 · prototype

```
bool base::StackCopierSignal::CopyStack(StackBuffer * stack_buffer,uintptr_t * stack_top,TimeTicks * timestamp,RegisterContext * thread_context,Delegate * delegate)
```

Комментарий исходника

```
StackCopier:
```

<a id="sym-1993839"></a>

## base::StackCopierSuspend::StackCopierSuspend

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_copier_suspend.h, строка 22 · prototype

```
base::StackCopierSuspend::StackCopierSuspend(std::unique_ptr<SuspendableThreadDelegate> thread_delegate)
```

Вхождение вызова · строки 22–23

```
22 В теле другой функции вызывается StackCopierSuspend( std::unique_ptr<SuspendableThreadDelegate> thread_delegate). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993840"></a>

## base::StackCopierSuspend::CopyStack

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_copier_suspend.h, строка 27 · prototype

```
bool base::StackCopierSuspend::CopyStack(StackBuffer * stack_buffer,uintptr_t * stack_top,TimeTicks * timestamp,RegisterContext * thread_context,Delegate * delegate)
```

Комментарий исходника

```
StackCopier:
```

<a id="sym-1993841"></a>

## base::StackSampler::Create

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 46 · prototype

```
std::unique_ptr<StackSampler> base::StackSampler::Create(SamplingProfilerThreadToken thread_token,ModuleCache * module_cache,UnwindersFactory core_unwinders_factory,RepeatingClosure record_sample_callback,StackSamplerTestDelegate * test_delegate)
```

Комментарий исходника

```
Creates a stack sampler that records samples for thread with
|thread_token|. Unwinders in |unwinders| must be stored in increasing
priority to guide unwind attempts. Only the unwinder with the lowest
priority is allowed to return with UnwindResult::kCompleted. Returns null
if this platform does not support stack sampling.
```

<a id="sym-1993842"></a>

## base::StackSampler::~StackSampler

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 53 · prototype

```
base::StackSampler::~StackSampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993843"></a>

## base::StackSampler::StackSampler

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 55 · prototype

```
base::StackSampler::StackSampler(const StackSampler &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993844"></a>

## base::StackSampler::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 56 · prototype

```
StackSampler & base::StackSampler::operator =(const StackSampler &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993845"></a>

## base::StackSampler::GetStackBufferSize

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 59 · prototype

```
size_t base::StackSampler::GetStackBufferSize()
```

Комментарий исходника

```
Gets the required size of the stack buffer.
```

<a id="sym-1993846"></a>

## base::StackSampler::CreateStackBuffer

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 63 · prototype

```
std::unique_ptr<StackBuffer> base::StackSampler::CreateStackBuffer()
```

Комментарий исходника

```
Creates an instance of the a stack buffer that can be used for calls to
any StackSampler object.
```

<a id="sym-1993847"></a>

## base::StackSampler::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 69 · prototype

```
void base::StackSampler::Initialize()
```

Комментарий исходника

```
Performs post-construction initialization on the SamplingThread.
```

<a id="sym-1993848"></a>

## base::StackSampler::AddAuxUnwinder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 74 · prototype

```
void base::StackSampler::AddAuxUnwinder(std::unique_ptr<Unwinder> unwinder)
```

Комментарий исходника

```
Adds an auxiliary unwinder to handle additional, non-native-code unwind
scenarios. Unwinders must be inserted in increasing priority, following
|unwinders| provided in Create(), to guide unwind attempts.
```

<a id="sym-1993849"></a>

## base::StackSampler::RecordStackFrames

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 77 · prototype

```
void base::StackSampler::RecordStackFrames(StackBuffer * stack_buffer,ProfileBuilder * profile_builder,PlatformThreadId thread_id)
```

Комментарий исходника

```
Records a set of frames and returns them.
```

<a id="sym-1993850"></a>

## base::StackSampler::WalkStackForTesting

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 82 · prototype

```
std::vector<Frame> base::StackSampler::WalkStackForTesting(ModuleCache * module_cache,RegisterContext * thread_context,uintptr_t stack_top,const base::circular_deque<std::unique_ptr<Unwinder>> & unwinders)
```

Комментарий исходника

```
Exposes the internal function for unit testing.
```

<a id="sym-1993851"></a>

## base::StackSampler::CreateForTesting

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 89 · prototype

```
std::unique_ptr<StackSampler> base::StackSampler::CreateForTesting(std::unique_ptr<StackCopier> stack_copier,UnwindersFactory core_unwinders_factory,ModuleCache * module_cache,RepeatingClosure record_sample_callback=RepeatingClosure (),StackSamplerTestDelegate * test_delegate=nullptr)
```

Комментарий исходника

```
Create a StackSampler, overriding the platform-specific components.
```

<a id="sym-1993852"></a>

## base::StackSampler::StackSampler

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 110 · prototype

```
base::StackSampler::StackSampler(std::unique_ptr<StackCopier> stack_copier,UnwindersFactory core_unwinders_factory,ModuleCache * module_cache,RepeatingClosure record_sample_callback,StackSamplerTestDelegate * test_delegate)
```

Вхождение вызова · строки 110–114

```
110 В теле другой функции вызывается StackSampler(std::unique_ptr<StackCopier> stack_copier, UnwindersFactory core_unwinders_factory, ModuleCache* module_cache, RepeatingClosure record_sample_callback, StackSamplerTestDelegate* test_delegate). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993853"></a>

## base::StackSampler::WalkStack

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 116 · prototype

```
std::vector<Frame> base::StackSampler::WalkStack(ModuleCache * module_cache,RegisterContext * thread_context,uintptr_t stack_top,const base::circular_deque<std::unique_ptr<Unwinder>> & unwinders)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993854"></a>

## base::StackSamplerTestDelegate::StackSamplerTestDelegate

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 149 · prototype

```
base::StackSamplerTestDelegate::StackSamplerTestDelegate(const StackSamplerTestDelegate &)
```

Явное объявление · строки 149–149

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993855"></a>

## base::StackSamplerTestDelegate::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 150 · prototype

```
StackSamplerTestDelegate & base::StackSamplerTestDelegate::operator =(const StackSamplerTestDelegate &)
```

Явное объявление · строки 150–150

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993856"></a>

## base::StackSamplerTestDelegate::~StackSamplerTestDelegate

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 152 · prototype

```
base::StackSamplerTestDelegate::~StackSamplerTestDelegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993857"></a>

## base::StackSamplerTestDelegate::OnPreStackWalk

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 156 · prototype

```
void base::StackSamplerTestDelegate::OnPreStackWalk()
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993858"></a>

## base::StackSamplerTestDelegate::StackSamplerTestDelegate

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampler.h, строка 159 · prototype

```
base::StackSamplerTestDelegate::StackSamplerTestDelegate()
```

Вхождение вызова · строки 159–159

```
159 В теле другой функции вызывается StackSamplerTestDelegate(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993859"></a>

## base::StackSamplingProfiler::IsSupportedForCurrentPlatform

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 93 · prototype

```
bool base::StackSamplingProfiler::IsSupportedForCurrentPlatform()
```

Комментарий исходника

```
Returns true if the profiler is supported on the current platform
configuration.
```

<a id="sym-1993860"></a>

## base::StackSamplingProfiler::StackSamplingProfiler

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 104 · prototype

```
base::StackSamplingProfiler::StackSamplingProfiler(SamplingProfilerThreadToken thread_token,const SamplingParams & params,std::unique_ptr<ProfileBuilder> profile_builder,UnwindersFactory core_unwinders_factory=UnwindersFactory (),RepeatingClosure record_sample_callback=RepeatingClosure (),StackSamplerTestDelegate * test_delegate=nullptr)
```

Комментарий исходника

```
Creates a profiler for the the thread associated with |thread_token|,
generated by GetSamplingProfilerCurrentThreadToken().
|core_unwinders_factory| is required on Android since the unwinders are
provided outside StackSamplingProfiler, but must be null other platforms.
|record_sample_callback| is called for each sample right before recording
the stack sample. An optional |test_delegate| can be supplied by tests.

The caller must ensure that this object gets destroyed before the thread
exits.
```

<a id="sym-1993861"></a>

## base::StackSamplingProfiler::StackSamplingProfiler

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 112 · prototype

```
base::StackSamplingProfiler::StackSamplingProfiler(const StackSamplingProfiler &)
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993862"></a>

## base::StackSamplingProfiler::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 113 · prototype

```
StackSamplingProfiler & base::StackSamplingProfiler::operator =(const StackSamplingProfiler &)
```

Явное объявление · строки 113–113

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993863"></a>

## base::StackSamplingProfiler::~StackSamplingProfiler

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 118 · prototype

```
base::StackSamplingProfiler::~StackSamplingProfiler()
```

Комментарий исходника

```
Stops any profiling currently taking place before destroying the profiler.
This will block until profile_builder_'s OnProfileCompleted function has
executed if profiling has started but not already finished.
```

<a id="sym-1993864"></a>

## base::StackSamplingProfiler::Start

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 123 · prototype

```
void base::StackSamplingProfiler::Start()
```

Комментарий исходника

```
Initializes the profiler and starts sampling. Might block on a
WaitableEvent if this StackSamplingProfiler was previously started and
recently stopped, while the previous profiling phase winds down.
```

<a id="sym-1993865"></a>

## base::StackSamplingProfiler::Stop

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 131 · prototype

```
void base::StackSamplingProfiler::Stop()
```

Комментарий исходника

```
Stops the profiler and any ongoing sampling. This method will return
immediately with the profile_builder_'s OnProfileCompleted function being
run asynchronously. At most one more stack sample will be taken after this
method returns. Calling this function is optional; if not invoked profiling
terminates when all the profiling samples specified in the SamplingParams
are completed or the profiler object is destroyed, whichever occurs first.
```

<a id="sym-1993866"></a>

## base::StackSamplingProfiler::AddAuxUnwinder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 135 · prototype

```
void base::StackSamplingProfiler::AddAuxUnwinder(std::unique_ptr<Unwinder> unwinder)
```

Комментарий исходника

```
Adds an auxiliary unwinder to handle additional, non-native-code unwind
scenarios.
```

<a id="sym-1993867"></a>

## base::StackSamplingProfiler::TestPeer::Reset

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 146 · prototype

```
void base::StackSamplingProfiler::TestPeer::Reset()
```

Комментарий исходника

```
Resets the internal state to that of a fresh start. This is necessary
so that tests don't inherit state from previous tests.
```

<a id="sym-1993868"></a>

## base::StackSamplingProfiler::TestPeer::IsSamplingThreadRunning

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 149 · prototype

```
bool base::StackSamplingProfiler::TestPeer::IsSamplingThreadRunning()
```

Комментарий исходника

```
Returns whether the sampling thread is currently running or not.
```

<a id="sym-1993869"></a>

## base::StackSamplingProfiler::TestPeer::DisableIdleShutdown

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 152 · prototype

```
void base::StackSamplingProfiler::TestPeer::DisableIdleShutdown()
```

Комментарий исходника

```
Disables inherent idle-shutdown behavior.
```

<a id="sym-1993870"></a>

## base::StackSamplingProfiler::TestPeer::PerformSamplingThreadIdleShutdown

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 163 · prototype

```
void base::StackSamplingProfiler::TestPeer::PerformSamplingThreadIdleShutdown(bool simulate_intervening_start)
```

Комментарий исходника

```
Initiates an idle shutdown task, as though the idle timer had expired,
causing the thread to exit. There is no "idle" check so this must be
called only when all sampling tasks have completed. This blocks until
the task has been executed, though the actual stopping of the thread
still happens asynchronously. Watch IsSamplingThreadRunning() to know
when the thread has exited. If |simulate_intervening_start| is true then
this method will make it appear to the shutdown task that a new profiler
was started between when the idle-shutdown was initiated and when it
runs.
```

<a id="sym-1993871"></a>

## base::StackSamplingProfiler::TestPeer::GetNextSampleTime

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 167 · prototype

```
TimeTicks base::StackSamplingProfiler::TestPeer::GetNextSampleTime(TimeTicks scheduled_current_sample_time,TimeDelta sampling_interval,TimeTicks now)
```

Комментарий исходника

```
Provides access to the method computing the next sample time.
```

<a id="sym-1993872"></a>

## base::StackSamplingProfiler::ApplyMetadataToPastSamples

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler.h, строка 189 · prototype

```
void base::StackSamplingProfiler::ApplyMetadataToPastSamples(TimeTicks period_start,TimeTicks period_end,uint64_t name_hash,absl::optional<int64_t> key,int64_t value,absl::optional<PlatformThreadId> thread_id)
```

Комментарий исходника

```
Apply metadata to already recorded samples. See the
ApplyMetadataToPastSamples() docs in sample_metadata.h.
```

<a id="sym-1993873"></a>

## base::callWithJavaFunction

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_java_test_util.h, строка 15 · prototype

```
FunctionAddressRange base::callWithJavaFunction(OnceClosure closure)
```

Комментарий исходника

```
Wrapper to call |TestSupport.callWithJavaFunction| java function from native.
Returns address range of InvokeCallbackFunction defined by Native.
```

<a id="sym-1993874"></a>

## base::TargetThread::TargetThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 29 · prototype

```
base::TargetThread::TargetThread(OnceClosure to_run)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993875"></a>

## base::TargetThread::TargetThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 31 · prototype

```
base::TargetThread::TargetThread(const TargetThread &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993876"></a>

## base::TargetThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 32 · prototype

```
TargetThread & base::TargetThread::operator =(const TargetThread &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993877"></a>

## base::TargetThread::Start

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 36 · prototype

```
void base::TargetThread::Start()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993878"></a>

## base::TargetThread::Join

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 37 · prototype

```
void base::TargetThread::Join()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993879"></a>

## base::TargetThread::ThreadMain

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 40 · prototype

```
void base::TargetThread::ThreadMain()
```

Комментарий исходника

```
PlatformThread::Delegate:
```

<a id="sym-1993880"></a>

## base::TargetThread::thread_token

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 42 · function

```
SamplingProfilerThreadToken base::TargetThread::thread_token() const
```

AST · строки 42–42

```
42 Возвращает thread_token_
```

<a id="sym-1993881"></a>

## base::UnwindScenario::UnwindScenario

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 72 · prototype

```
base::UnwindScenario::UnwindScenario(const SetupFunction & setup_function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993882"></a>

## base::UnwindScenario::~UnwindScenario

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 73 · prototype

```
base::UnwindScenario::~UnwindScenario()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993883"></a>

## base::UnwindScenario::UnwindScenario

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 75 · prototype

```
base::UnwindScenario::UnwindScenario(const UnwindScenario &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993884"></a>

## base::UnwindScenario::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 76 · prototype

```
UnwindScenario & base::UnwindScenario::operator =(const UnwindScenario &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993885"></a>

## base::UnwindScenario::GetWaitForSampleAddressRange

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 79 · prototype

```
FunctionAddressRange base::UnwindScenario::GetWaitForSampleAddressRange() const
```

Комментарий исходника

```
The address range of the innermost function that waits for the sample.
```

<a id="sym-1993886"></a>

## base::UnwindScenario::GetSetupFunctionAddressRange

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 82 · prototype

```
FunctionAddressRange base::UnwindScenario::GetSetupFunctionAddressRange() const
```

Комментарий исходника

```
The address range of the provided setup function.
```

<a id="sym-1993887"></a>

## base::UnwindScenario::GetOuterFunctionAddressRange

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 86 · prototype

```
FunctionAddressRange base::UnwindScenario::GetOuterFunctionAddressRange() const
```

Комментарий исходника

```
The address range of the outer function that indirectly invokes the setup
function.
```

<a id="sym-1993888"></a>

## base::UnwindScenario::Execute

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 89 · prototype

```
void base::UnwindScenario::Execute(SampleEvents * events)
```

Комментарий исходника

```
Executes the scenario.
```

<a id="sym-1993889"></a>

## base::UnwindScenario::InvokeSetupFunction

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 92 · prototype

```
FunctionAddressRange base::UnwindScenario::InvokeSetupFunction(const SetupFunction & setup_function,SampleEvents * events)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993890"></a>

## base::UnwindScenario::WaitForSample

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 96 · prototype

```
FunctionAddressRange base::UnwindScenario::WaitForSample(SampleEvents * events)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993891"></a>

## base::TestModule::TestModule

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 103 · function

```
base::TestModule::TestModule(uintptr_t base_address=0,size_t size=0,bool is_native=true)
```

AST · строки 103–106

```
106 Инициализирует — : base_address_(base_address), size_(size), is_native_(is_native)
106 Пустое тело функции.
```

<a id="sym-1993892"></a>

## base::TestModule::GetBaseAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 108 · prototype

```
uintptr_t base::TestModule::GetBaseAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993893"></a>

## base::TestModule::GetId

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 109 · prototype

```
std::string base::TestModule::GetId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993894"></a>

## base::TestModule::GetDebugBasename

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 110 · prototype

```
FilePath base::TestModule::GetDebugBasename() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993895"></a>

## base::TestModule::GetSize

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 111 · prototype

```
size_t base::TestModule::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993896"></a>

## base::TestModule::IsNative

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 112 · prototype

```
bool base::TestModule::IsNative() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993897"></a>

## base::TestModule::set_id

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 114 · function

```
void base::TestModule::set_id(const std::string & id)
```

Выполняет присваивание id_ из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в id_ значение id
```

<a id="sym-1993898"></a>

## base::TestModule::set_debug_basename

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 115 · function

```
void base::TestModule::set_debug_basename(const FilePath & basename)
```

Выполняет присваивание debug_basename_ из basename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–117

```
116 Записывает в debug_basename_ значение basename
```

<a id="sym-1993899"></a>

## base::operator ==

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 127 · prototype

```
bool base::operator ==(const Frame & a,const Frame & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993900"></a>

## base::CallWithPlainFunction

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 131 · prototype

```
FunctionAddressRange base::CallWithPlainFunction(OnceClosure wait_for_sample)
```

Комментарий исходника

```
UnwindScenario setup function that calls into |wait_for_sample| without doing
any special unwinding setup, to exercise the "normal" unwind scenario.
```

<a id="sym-1993901"></a>

## base::CallWithAlloca

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 135 · prototype

```
FunctionAddressRange base::CallWithAlloca(OnceClosure wait_for_sample)
```

Комментарий исходника

```
Calls into |wait_for_sample| after using alloca(), to test unwinding with a
frame pointer.
```

<a id="sym-1993902"></a>

## base::CallThroughOtherLibrary

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 140 · prototype

```
FunctionAddressRange base::CallThroughOtherLibrary(NativeLibrary library,OnceClosure wait_for_sample)
```

Комментарий исходника

```
Calls into |wait_for_sample| through a function within another library, to
test unwinding through multiple modules and scenarios involving unloaded
modules.
```

<a id="sym-1993903"></a>

## base::WithTargetThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 149 · prototype

```
void base::WithTargetThread(UnwindScenario * scenario,ProfileCallback profile_callback)
```

Комментарий исходника

```
Executes |profile_callback| while running |scenario| on the target
thread. Performs all necessary target thread startup and shutdown work before
and afterward.
```

<a id="sym-1993904"></a>

## base::SampleScenario

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 155 · prototype

```
std::vector<Frame> base::SampleScenario(UnwindScenario * scenario,ModuleCache * module_cache,UnwinderFactory aux_unwinder_factory=UnwinderFactory ())
```

Комментарий исходника

```
Returns the sample seen when taking one sample of |scenario|.
```

<a id="sym-1993905"></a>

## base::FormatSampleForDiagnosticOutput

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 161 · prototype

```
std::string base::FormatSampleForDiagnosticOutput(const std::vector<Frame> & sample)
```

Комментарий исходника

```
Formats a sample into a string that can be output for test diagnostics.
```

<a id="sym-1993906"></a>

## base::ExpectStackContains

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 165 · prototype

```
void base::ExpectStackContains(const std::vector<Frame> & stack,const std::vector<FunctionAddressRange> & functions)
```

Комментарий исходника

```
Expects that the stack contains the functions with the specified address
ranges, in the specified order.
```

<a id="sym-1993907"></a>

## base::ExpectStackContainsNames

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 169 · prototype

```
void base::ExpectStackContainsNames(const std::vector<Frame> & stack,const std::vector<std::string> & function_names)
```

Комментарий исходника

```
Expects that the stack contains the function names in the specified order.
```

<a id="sym-1993908"></a>

## base::ExpectStackDoesNotContain

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 174 · prototype

```
void base::ExpectStackDoesNotContain(const std::vector<Frame> & stack,const std::vector<FunctionAddressRange> & functions)
```

Комментарий исходника

```
Expects that the stack does not contain the functions with the specified
address ranges.
```

<a id="sym-1993909"></a>

## base::LoadOtherLibrary

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 180 · prototype

```
NativeLibrary base::LoadOtherLibrary()
```

Комментарий исходника

```
Loads the other library, which defines a function to be called in the
WITH_OTHER_LIBRARY configuration.
```

<a id="sym-1993910"></a>

## base::GetAddressInOtherLibrary

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 182 · prototype

```
uintptr_t base::GetAddressInOtherLibrary(NativeLibrary library)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993911"></a>

## base::CreateCoreUnwindersFactoryForTesting

Source/ThirdParty/WebRTC/5414/Include/base/profiler/stack_sampling_profiler_test_util.h, строка 187 · prototype

```
StackSamplingProfiler::UnwindersFactory base::CreateCoreUnwindersFactoryForTesting(ModuleCache * module_cache)
```

Комментарий исходника

```
Creates a list of core unwinders required for StackSamplingProfilerTest.
This is useful notably on Android, which requires ChromeUnwinderAndroid in
addition to the native one.
```

<a id="sym-1993912"></a>

## base::SuspendableThreadDelegate::ScopedSuspendThread::ScopedSuspendThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate.h, строка 33 · prototype

```
base::SuspendableThreadDelegate::ScopedSuspendThread::ScopedSuspendThread()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993913"></a>

## base::SuspendableThreadDelegate::ScopedSuspendThread::~ScopedSuspendThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate.h, строка 34 · prototype

```
base::SuspendableThreadDelegate::ScopedSuspendThread::~ScopedSuspendThread()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993914"></a>

## base::SuspendableThreadDelegate::ScopedSuspendThread::ScopedSuspendThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate.h, строка 36 · prototype

```
base::SuspendableThreadDelegate::ScopedSuspendThread::ScopedSuspendThread(const ScopedSuspendThread &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993915"></a>

## base::SuspendableThreadDelegate::ScopedSuspendThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate.h, строка 37 · prototype

```
ScopedSuspendThread & base::SuspendableThreadDelegate::ScopedSuspendThread::operator =(const ScopedSuspendThread &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993916"></a>

## base::SuspendableThreadDelegate::ScopedSuspendThread::WasSuccessful

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate.h, строка 39 · prototype

```
bool base::SuspendableThreadDelegate::ScopedSuspendThread::WasSuccessful() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993917"></a>

## base::SuspendableThreadDelegate::SuspendableThreadDelegate

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate.h, строка 42 · prototype

```
base::SuspendableThreadDelegate::SuspendableThreadDelegate()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993918"></a>

## base::SuspendableThreadDelegate::CreateScopedSuspendThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate.h, строка 45 · prototype

```
std::unique_ptr<ScopedSuspendThread> base::SuspendableThreadDelegate::CreateScopedSuspendThread()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993919"></a>

## base::SuspendableThreadDelegate::GetThreadContext

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate.h, строка 49 · prototype

```
bool base::SuspendableThreadDelegate::GetThreadContext(RegisterContext * thread_context)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993920"></a>

## base::SuspendableThreadDelegate::CanCopyStack

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate.h, строка 54 · prototype

```
bool base::SuspendableThreadDelegate::CanCopyStack(uintptr_t stack_pointer)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993921"></a>

## base::SuspendableThreadDelegateMac::ScopedSuspendThread::ScopedSuspendThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 28 · prototype

```
base::SuspendableThreadDelegateMac::ScopedSuspendThread::ScopedSuspendThread(mach_port_t thread_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993922"></a>

## base::SuspendableThreadDelegateMac::ScopedSuspendThread::ScopedSuspendThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 31 · prototype

```
base::SuspendableThreadDelegateMac::ScopedSuspendThread::ScopedSuspendThread(const ScopedSuspendThread &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993923"></a>

## base::SuspendableThreadDelegateMac::ScopedSuspendThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 32 · prototype

```
ScopedSuspendThread & base::SuspendableThreadDelegateMac::ScopedSuspendThread::operator =(const ScopedSuspendThread &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993924"></a>

## base::SuspendableThreadDelegateMac::ScopedSuspendThread::WasSuccessful

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 34 · prototype

```
bool base::SuspendableThreadDelegateMac::ScopedSuspendThread::WasSuccessful() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993925"></a>

## base::SuspendableThreadDelegateMac::SuspendableThreadDelegateMac

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 40 · prototype

```
base::SuspendableThreadDelegateMac::SuspendableThreadDelegateMac(SamplingProfilerThreadToken thread_token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993926"></a>

## base::SuspendableThreadDelegateMac::SuspendableThreadDelegateMac

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 43 · prototype

```
base::SuspendableThreadDelegateMac::SuspendableThreadDelegateMac(const SuspendableThreadDelegateMac &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993927"></a>

## base::SuspendableThreadDelegateMac::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 44 · prototype

```
SuspendableThreadDelegateMac & base::SuspendableThreadDelegateMac::operator =(const SuspendableThreadDelegateMac &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993928"></a>

## base::SuspendableThreadDelegateMac::CreateScopedSuspendThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 49 · prototype

```
std::unique_ptr<SuspendableThreadDelegate::ScopedSuspendThread> base::SuspendableThreadDelegateMac::CreateScopedSuspendThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993929"></a>

## base::SuspendableThreadDelegateMac::GetThreadContext

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 50 · prototype

```
bool base::SuspendableThreadDelegateMac::GetThreadContext(RegisterContext * thread_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993930"></a>

## base::SuspendableThreadDelegateMac::GetThreadId

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 51 · prototype

```
PlatformThreadId base::SuspendableThreadDelegateMac::GetThreadId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993931"></a>

## base::SuspendableThreadDelegateMac::GetStackBaseAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 52 · prototype

```
uintptr_t base::SuspendableThreadDelegateMac::GetStackBaseAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993932"></a>

## base::SuspendableThreadDelegateMac::CanCopyStack

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 53 · prototype

```
bool base::SuspendableThreadDelegateMac::CanCopyStack(uintptr_t stack_pointer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993933"></a>

## base::SuspendableThreadDelegateMac::GetRegistersToRewrite

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_mac.h, строка 54 · prototype

```
std::vector<uintptr_t * > base::SuspendableThreadDelegateMac::GetRegistersToRewrite(RegisterContext * thread_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993934"></a>

## base::SuspendableThreadDelegateWin::ScopedSuspendThread::ScopedSuspendThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 28 · prototype

```
base::SuspendableThreadDelegateWin::ScopedSuspendThread::ScopedSuspendThread(HANDLE thread_handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993935"></a>

## base::SuspendableThreadDelegateWin::ScopedSuspendThread::ScopedSuspendThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 30 · prototype

```
base::SuspendableThreadDelegateWin::ScopedSuspendThread::ScopedSuspendThread(const ScopedSuspendThread &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993936"></a>

## base::SuspendableThreadDelegateWin::ScopedSuspendThread::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 31 · prototype

```
ScopedSuspendThread & base::SuspendableThreadDelegateWin::ScopedSuspendThread::operator =(const ScopedSuspendThread &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993937"></a>

## base::SuspendableThreadDelegateWin::ScopedSuspendThread::WasSuccessful

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 35 · prototype

```
bool base::SuspendableThreadDelegateWin::ScopedSuspendThread::WasSuccessful() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993938"></a>

## base::SuspendableThreadDelegateWin::SuspendableThreadDelegateWin

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 42 · prototype

```
base::SuspendableThreadDelegateWin::SuspendableThreadDelegateWin(SamplingProfilerThreadToken thread_token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993939"></a>

## base::SuspendableThreadDelegateWin::SuspendableThreadDelegateWin

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 46 · prototype

```
base::SuspendableThreadDelegateWin::SuspendableThreadDelegateWin(const SuspendableThreadDelegateWin &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993940"></a>

## base::SuspendableThreadDelegateWin::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 47 · prototype

```
SuspendableThreadDelegateWin & base::SuspendableThreadDelegateWin::operator =(const SuspendableThreadDelegateWin &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993941"></a>

## base::SuspendableThreadDelegateWin::CreateScopedSuspendThread

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 52 · prototype

```
std::unique_ptr<SuspendableThreadDelegate::ScopedSuspendThread> base::SuspendableThreadDelegateWin::CreateScopedSuspendThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993942"></a>

## base::SuspendableThreadDelegateWin::GetThreadContext

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 53 · prototype

```
bool base::SuspendableThreadDelegateWin::GetThreadContext(CONTEXT * thread_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993943"></a>

## base::SuspendableThreadDelegateWin::GetThreadId

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 54 · prototype

```
PlatformThreadId base::SuspendableThreadDelegateWin::GetThreadId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993944"></a>

## base::SuspendableThreadDelegateWin::GetStackBaseAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 55 · prototype

```
uintptr_t base::SuspendableThreadDelegateWin::GetStackBaseAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993945"></a>

## base::SuspendableThreadDelegateWin::CanCopyStack

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 56 · prototype

```
bool base::SuspendableThreadDelegateWin::CanCopyStack(uintptr_t stack_pointer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993946"></a>

## base::SuspendableThreadDelegateWin::GetRegistersToRewrite

Source/ThirdParty/WebRTC/5414/Include/base/profiler/suspendable_thread_delegate_win.h, строка 57 · prototype

```
std::vector<uintptr_t * > base::SuspendableThreadDelegateWin::GetRegistersToRewrite(CONTEXT * thread_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993947"></a>

## base::ThreadDelegate::ThreadDelegate

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate.h, строка 22 · prototype

```
base::ThreadDelegate::ThreadDelegate()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993948"></a>

## base::ThreadDelegate::~ThreadDelegate

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate.h, строка 23 · prototype

```
base::ThreadDelegate::~ThreadDelegate()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993949"></a>

## base::ThreadDelegate::ThreadDelegate

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate.h, строка 25 · prototype

```
base::ThreadDelegate::ThreadDelegate(const ThreadDelegate &)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993950"></a>

## base::ThreadDelegate::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate.h, строка 26 · prototype

```
ThreadDelegate & base::ThreadDelegate::operator =(const ThreadDelegate &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993951"></a>

## base::ThreadDelegate::GetThreadId

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate.h, строка 29 · prototype

```
PlatformThreadId base::ThreadDelegate::GetThreadId() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993952"></a>

## base::ThreadDelegate::GetStackBaseAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate.h, строка 32 · prototype

```
uintptr_t base::ThreadDelegate::GetStackBaseAddress() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993953"></a>

## base::ThreadDelegate::GetRegistersToRewrite

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate.h, строка 37 · prototype

```
std::vector<uintptr_t * > base::ThreadDelegate::GetRegistersToRewrite(RegisterContext * thread_context)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993954"></a>

## base::ThreadDelegatePosix::Create

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate_posix.h, строка 22 · prototype

```
std::unique_ptr<ThreadDelegatePosix> base::ThreadDelegatePosix::Create(SamplingProfilerThreadToken thread_token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993955"></a>

## base::ThreadDelegatePosix::ThreadDelegatePosix

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate_posix.h, строка 27 · prototype

```
base::ThreadDelegatePosix::ThreadDelegatePosix(const ThreadDelegatePosix &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993956"></a>

## base::ThreadDelegatePosix::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate_posix.h, строка 28 · prototype

```
ThreadDelegatePosix & base::ThreadDelegatePosix::operator =(const ThreadDelegatePosix &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993957"></a>

## base::ThreadDelegatePosix::GetThreadId

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate_posix.h, строка 31 · prototype

```
PlatformThreadId base::ThreadDelegatePosix::GetThreadId() const
```

Комментарий исходника

```
ThreadDelegate
```

<a id="sym-1993958"></a>

## base::ThreadDelegatePosix::GetStackBaseAddress

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate_posix.h, строка 32 · prototype

```
uintptr_t base::ThreadDelegatePosix::GetStackBaseAddress() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1993959"></a>

## base::ThreadDelegatePosix::GetRegistersToRewrite

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate_posix.h, строка 33 · prototype

```
std::vector<uintptr_t * > base::ThreadDelegatePosix::GetRegistersToRewrite(RegisterContext * thread_context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1993960"></a>

## base::ThreadDelegatePosix::ThreadDelegatePosix

Source/ThirdParty/WebRTC/5414/Include/base/profiler/thread_delegate_posix.h, строка 37 · prototype

```
base::ThreadDelegatePosix::ThreadDelegatePosix(PlatformThreadId id,uintptr_t base_address)
```

Вхождение вызова · строки 37–37

```
37 В теле другой функции вызывается ThreadDelegatePosix(PlatformThreadId id, uintptr_t base_address). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993961"></a>

## base::Unwinder::~Unwinder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/unwinder.h, строка 38 · prototype

```
base::Unwinder::~Unwinder()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993962"></a>

## base::Unwinder::Initialize

Source/ThirdParty/WebRTC/5414/Include/base/profiler/unwinder.h, строка 44 · prototype

```
void base::Unwinder::Initialize(ModuleCache * module_cache)
```

Комментарий исходника

```
Initializes this unwinder to use |module_cache| in subsequent methods
UpdateModules() and TryUnwinder(). This unwinder may add any modules it
recognizes or register a module factory to the ModuleCache. |module_cache|
must outlive this Unwinder.
```

<a id="sym-1993963"></a>

## base::Unwinder::OnStackCapture

Source/ThirdParty/WebRTC/5414/Include/base/profiler/unwinder.h, строка 51 · function

```
void base::Unwinder::OnStackCapture()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1993964"></a>

## base::Unwinder::UpdateModules

Source/ThirdParty/WebRTC/5414/Include/base/profiler/unwinder.h, строка 56 · function

```
void base::Unwinder::UpdateModules()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1993965"></a>

## base::Unwinder::CanUnwindFrom

Source/ThirdParty/WebRTC/5414/Include/base/profiler/unwinder.h, строка 64 · prototype

```
bool base::Unwinder::CanUnwindFrom(const Frame & current_frame) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993966"></a>

## base::Unwinder::TryUnwind

Source/ThirdParty/WebRTC/5414/Include/base/profiler/unwinder.h, строка 76 · prototype

```
UnwindResult base::Unwinder::TryUnwind(RegisterContext * thread_context,uintptr_t stack_top,std::vector<Frame> * stack)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993967"></a>

## base::Unwinder::Unwinder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/unwinder.h, строка 80 · prototype

```
base::Unwinder::Unwinder(const Unwinder &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993968"></a>

## base::Unwinder::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/unwinder.h, строка 81 · prototype

```
Unwinder & base::Unwinder::operator =(const Unwinder &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993969"></a>

## base::Unwinder::Unwinder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/unwinder.h, строка 84 · prototype

```
base::Unwinder::Unwinder()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1993970"></a>

## base::Unwinder::InitializeModules

Source/ThirdParty/WebRTC/5414/Include/base/profiler/unwinder.h, строка 88 · function

```
void base::Unwinder::InitializeModules()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1993971"></a>

## base::Unwinder::module_cache

Source/ThirdParty/WebRTC/5414/Include/base/profiler/unwinder.h, строка 90 · function

```
ModuleCache * base::Unwinder::module_cache() const
```

AST · строки 90–90

```
90 Возвращает module_cache_
```

<a id="sym-1993972"></a>

## base::ContextPC

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 28 · function

```
ULONG64 base::ContextPC(CONTEXT * context)
```

AST · строки 28–38

```
29 Ветка препроцессора — #if defined(ARCH_CPU_X86_64)
30   Возвращает context->Rip
31   Ветка препроцессора — #elif defined(ARCH_CPU_X86)
32     Возвращает context->Eip
33     Ветка препроцессора — #elif defined(ARCH_CPU_ARM64)
34       Возвращает context->Pc
35       Ветка препроцессора — #else
36         Операция — #error Unsupported Windows Arch
```

<a id="sym-1993973"></a>

## base::Win32StackFrameUnwinder::UnwindFunctions::UnwindFunctions

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 48 · prototype

```
base::Win32StackFrameUnwinder::UnwindFunctions::UnwindFunctions(const UnwindFunctions &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993974"></a>

## base::Win32StackFrameUnwinder::UnwindFunctions::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 49 · prototype

```
UnwindFunctions & base::Win32StackFrameUnwinder::UnwindFunctions::operator =(const UnwindFunctions &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993975"></a>

## base::Win32StackFrameUnwinder::UnwindFunctions::~UnwindFunctions

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 51 · prototype

```
base::Win32StackFrameUnwinder::UnwindFunctions::~UnwindFunctions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993976"></a>

## base::Win32StackFrameUnwinder::UnwindFunctions::LookupFunctionEntry

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 53 · prototype

```
PRUNTIME_FUNCTION base::Win32StackFrameUnwinder::UnwindFunctions::LookupFunctionEntry(DWORD64 program_counter,PDWORD64 image_base)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993977"></a>

## base::Win32StackFrameUnwinder::UnwindFunctions::VirtualUnwind

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 55 · prototype

```
void base::Win32StackFrameUnwinder::UnwindFunctions::VirtualUnwind(DWORD64 image_base,DWORD64 program_counter,PRUNTIME_FUNCTION runtime_function,CONTEXT * context)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1993978"></a>

## base::Win32StackFrameUnwinder::UnwindFunctions::UnwindFunctions

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 61 · prototype

```
base::Win32StackFrameUnwinder::UnwindFunctions::UnwindFunctions()
```

Вхождение вызова · строки 61–61

```
61 В теле другой функции вызывается UnwindFunctions(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1993979"></a>

## base::Win32StackFrameUnwinder::Win32StackFrameUnwinder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 64 · prototype

```
base::Win32StackFrameUnwinder::Win32StackFrameUnwinder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993980"></a>

## base::Win32StackFrameUnwinder::Win32StackFrameUnwinder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 66 · prototype

```
base::Win32StackFrameUnwinder::Win32StackFrameUnwinder(const Win32StackFrameUnwinder &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1993981"></a>

## base::Win32StackFrameUnwinder::operator =

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 67 · prototype

```
Win32StackFrameUnwinder & base::Win32StackFrameUnwinder::operator =(const Win32StackFrameUnwinder &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1993982"></a>

## base::Win32StackFrameUnwinder::~Win32StackFrameUnwinder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 69 · prototype

```
base::Win32StackFrameUnwinder::~Win32StackFrameUnwinder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993983"></a>

## base::Win32StackFrameUnwinder::TryUnwind

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 74 · prototype

```
bool base::Win32StackFrameUnwinder::TryUnwind(bool at_top_frame,CONTEXT * context,const ModuleCache::Module * module)
```

Комментарий исходника

```
Attempts to unwind the frame represented by |context|, where the
instruction pointer is known to be in |module|. Updates |context| if
successful.
```

<a id="sym-1993984"></a>

## base::Win32StackFrameUnwinder::Win32StackFrameUnwinder

Source/ThirdParty/WebRTC/5414/Include/base/profiler/win32_stack_frame_unwinder.h, строка 80 · prototype

```
base::Win32StackFrameUnwinder::Win32StackFrameUnwinder(std::unique_ptr<UnwindFunctions> unwind_functions)
```

Комментарий исходника

```
This function is for internal and test purposes only.
```

<a id="sym-1993985"></a>

## base::internal::ConfigureRandBytesFieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 30 · prototype

```
void base::internal::ConfigureRandBytesFieldTrial()
```

Комментарий исходника

```
Sets the implementation of RandBytes according to the corresponding
base::Feature. Thread safe: allows to switch while RandBytes() is in use.
```

<a id="sym-1993986"></a>

## base::internal::ConfigureBoringSSLBackedRandBytesFieldTrial

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 34 · prototype

```
void base::internal::ConfigureBoringSSLBackedRandBytesFieldTrial()
```

Реализация для этой записи пока не установлена.

<a id="sym-1993987"></a>

## base::internal::RandDoubleAvoidAllocation

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 39 · prototype

```
BASE_EXPORT double base::internal::RandDoubleAvoidAllocation()
```

Комментарий исходника

```
Returns a random double in range [0, 1). For use in allocator shim to avoid
infinite recursion. Thread-safe.
```

<a id="sym-1993988"></a>

## base::RandUint64

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 44 · prototype

```
BASE_EXPORT uint64_t base::RandUint64()
```

Комментарий исходника

```
Returns a random number in range [0, UINT64_MAX]. Thread-safe.
```

<a id="sym-1993989"></a>

## base::RandInt

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 47 · prototype

```
BASE_EXPORT int base::RandInt(int min,int max)
```

Комментарий исходника

```
Returns a random number between min and max (inclusive). Thread-safe.
```

<a id="sym-1993990"></a>

## base::RandGenerator

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 50 · prototype

```
BASE_EXPORT uint64_t base::RandGenerator(uint64_t range)
```

Комментарий исходника

```
Returns a random number in range [0, range).  Thread-safe.
```

<a id="sym-1993991"></a>

## base::RandDouble

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 53 · prototype

```
BASE_EXPORT double base::RandDouble()
```

Комментарий исходника

```
Returns a random double in range [0, 1). Thread-safe.
```

<a id="sym-1993992"></a>

## base::RandFloat

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 56 · prototype

```
BASE_EXPORT float base::RandFloat()
```

Комментарий исходника

```
Returns a random float in range [0, 1). Thread-safe.
```

<a id="sym-1993993"></a>

## base::BitsToOpenEndedUnitInterval

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 60 · prototype

```
BASE_EXPORT double base::BitsToOpenEndedUnitInterval(uint64_t bits)
```

Комментарий исходника

```
Given input |bits|, convert with maximum precision to a double in
the range [0, 1). Thread-safe.
```

<a id="sym-1993994"></a>

## base::BitsToOpenEndedUnitIntervalF

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 64 · prototype

```
BASE_EXPORT float base::BitsToOpenEndedUnitIntervalF(uint64_t bits)
```

Комментарий исходника

```
Given input `bits`, convert with maximum precision to a float in the range
[0, 1). Thread-safe.
```

<a id="sym-1993995"></a>

## base::RandBytes

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 71 · prototype

```
BASE_EXPORT void base::RandBytes(void * output,size_t output_length)
```

Комментарий исходника

```
Fills |output_length| bytes of |output| with random data. Thread-safe.

Although implementations are required to use a cryptographically secure
random number source, code outside of base/ that relies on this should use
crypto::RandBytes instead to ensure the requirement is easily discoverable.
```

<a id="sym-1993996"></a>

## base::RandBytesAsString

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 82 · prototype

```
BASE_EXPORT std::string base::RandBytesAsString(size_t length)
```

Комментарий исходника

```
Fills a string of length |length| with random data and returns it.
|length| should be nonzero. Thread-safe.

Note that this is a variation of |RandBytes| with a different return type.
The returned string is likely not ASCII/UTF-8. Use with care.

Although implementations are required to use a cryptographically secure
random number source, code outside of base/ that relies on this should use
crypto::RandBytes instead to ensure the requirement is easily discoverable.
```

<a id="sym-1993997"></a>

## base::RandomBitGenerator::min

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 88 · function

```
result_type base::RandomBitGenerator::min()
```

AST · строки 88–88

```
88 Возвращает 0
```

<a id="sym-1993998"></a>

## base::RandomBitGenerator::max

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 89 · function

```
result_type base::RandomBitGenerator::max()
```

AST · строки 89–89

```
89 Возвращает UINT64_MAX
```

<a id="sym-1993999"></a>

## base::RandomBitGenerator::operator ()

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 90 · function

```
result_type base::RandomBitGenerator::operator ()() const
```

Возвращает результат RandUint64 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает RandUint64()
```

<a id="sym-1994000"></a>

## base::RandomBitGenerator::RandomBitGenerator

Source/ThirdParty/WebRTC/5414/Include/base/rand_util.h, строка 92 · prototype

```
base::RandomBitGenerator::RandomBitGenerator()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

