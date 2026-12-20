# Записи 1793001–1794000

[По модулям](README.md) · [Предыдущий том](symbols-1793.md) · [Следующий том](symbols-1795.md)

<a id="sym-1793001"></a>

## Eigen::bfloat16_impl::rint

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 561 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::rint(const bfloat16 & a)
```

AST · строки 561–563

```
562 Возвращает bfloat16(::rintf(float(a)))
```

<a id="sym-1793002"></a>

## Eigen::bfloat16_impl::round

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 564 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::round(const bfloat16 & a)
```

AST · строки 564–566

```
565 Возвращает bfloat16(::roundf(float(a)))
```

<a id="sym-1793003"></a>

## Eigen::bfloat16_impl::fmod

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 567 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::fmod(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 567–569

```
568 Возвращает bfloat16(::fmodf(float(a), float(b)))
```

<a id="sym-1793004"></a>

## Eigen::bfloat16_impl::bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 571 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16_impl::bfloat16(min)
```

Границы Ctags · строки 571–575

```
572 Объявляет — const float f1 = static_cast<float>(a);
573 Объявляет — const float f2 = static_cast<float>(b);
574 Возвращает f2 < f1 ? b : a
```

<a id="sym-1793005"></a>

## Eigen::bfloat16_impl::bfloat16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 576 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16_impl::bfloat16(max)
```

Границы Ctags · строки 576–580

```
577 Объявляет — const float f1 = static_cast<float>(a);
578 Объявляет — const float f2 = static_cast<float>(b);
579 Возвращает f1 < f2 ? b : a
```

<a id="sym-1793006"></a>

## Eigen::bfloat16_impl::fmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 582 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::fmin(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 582–586

```
583 Объявляет — const float f1 = static_cast<float>(a);
584 Объявляет — const float f2 = static_cast<float>(b);
585 Возвращает bfloat16(::fminf(f1, f2))
```

<a id="sym-1793007"></a>

## Eigen::bfloat16_impl::fmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 587 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bfloat16 Eigen::bfloat16_impl::fmax(const bfloat16 & a,const bfloat16 & b)
```

AST · строки 587–591

```
588 Объявляет — const float f1 = static_cast<float>(a);
589 Объявляет — const float f2 = static_cast<float>(b);
590 Возвращает bfloat16(::fmaxf(f1, f2))
```

<a id="sym-1793008"></a>

## Eigen::bfloat16_impl::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 594 · function

```
EIGEN_ALWAYS_INLINE std::ostream & Eigen::bfloat16_impl::operator <<(std::ostream & os,const bfloat16 & v)
```

Границы Ctags · строки 594–597

```
595 Операция — os << static_cast<float>(v)
596 Возвращает os
```

<a id="sym-1793009"></a>

## Eigen::internal::random_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 607 · function

```
bfloat16 Eigen::internal::random_default_impl::run(const bfloat16 & x,const bfloat16 & y)
```

AST · строки 607–610

```
609 Возвращает x + (y-x) * bfloat16(float(std::rand()) / float(RAND_MAX))
```

<a id="sym-1793010"></a>

## Eigen::internal::random_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 611 · function

```
bfloat16 Eigen::internal::random_default_impl::run()
```

AST · строки 611–614

```
613 Возвращает run(bfloat16(-1.f), bfloat16(1.f))
```

<a id="sym-1793011"></a>

## Eigen::NumTraits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 631 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::bfloat16 Eigen::NumTraits::epsilon()
```

Возвращает результат bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x3c00. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–633

```
632 Возвращает bfloat16_impl::raw_uint16_to_bfloat16(0x3c00)
```

<a id="sym-1793012"></a>

## Eigen::NumTraits::dummy_precision

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 634 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::bfloat16 Eigen::NumTraits::dummy_precision()
```

Возвращает результат bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x3D4D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
635 Возвращает bfloat16_impl::raw_uint16_to_bfloat16(0x3D4D)
```

<a id="sym-1793013"></a>

## Eigen::NumTraits::highest

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 638 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::bfloat16 Eigen::NumTraits::highest()
```

Возвращает результат bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x7F7F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–640

```
639 Возвращает bfloat16_impl::raw_uint16_to_bfloat16(0x7F7F)
```

<a id="sym-1793014"></a>

## Eigen::NumTraits::lowest

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 641 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::bfloat16 Eigen::NumTraits::lowest()
```

Возвращает результат bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0xFF7F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–643

```
642 Возвращает bfloat16_impl::raw_uint16_to_bfloat16(0xFF7F)
```

<a id="sym-1793015"></a>

## Eigen::NumTraits::infinity

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 644 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::bfloat16 Eigen::NumTraits::infinity()
```

Возвращает результат bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x7f80. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–646

```
645 Возвращает bfloat16_impl::raw_uint16_to_bfloat16(0x7f80)
```

<a id="sym-1793016"></a>

## Eigen::NumTraits::quiet_NaN

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 647 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::bfloat16 Eigen::NumTraits::quiet_NaN()
```

Возвращает результат bfloat16_impl::raw_uint16_to_bfloat16 с аргументами 0x7fc0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–649

```
648 Возвращает bfloat16_impl::raw_uint16_to_bfloat16(0x7fc0)
```

<a id="sym-1793017"></a>

## Eigen::numext::bit_cast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 676 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::bfloat16 Eigen::numext::bit_cast(const uint16_t & src)
```

Границы Ctags · строки 676–678

```
677 Возвращает Eigen::bfloat16(Eigen::bfloat16_impl::raw_uint16_to_bfloat16(src))
```

<a id="sym-1793018"></a>

## Eigen::numext::bit_cast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 681 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC uint16_t Eigen::numext::bit_cast(const Eigen::bfloat16 & src)
```

Возвращает результат Eigen::bfloat16_impl::raw_bfloat16_as_uint16 с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 681–683

```
682 Возвращает Eigen::bfloat16_impl::raw_bfloat16_as_uint16(src)
```

<a id="sym-1793019"></a>

## std::hash::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/BFloat16.h, строка 692 · function

```
EIGEN_STRONG_INLINE std::size_t std::hash::operator ()(const Eigen::bfloat16 & a) const
```

Границы Ctags · строки 692–694

```
693 Возвращает static_cast<std::size_t>(Eigen::numext::bit_cast<Eigen::numext::uint16_t>(a))
```

<a id="sym-1793020"></a>

## Eigen::internal::conj_if::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 48 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::conj_if::operator ()(const T & x) const
```

Возвращает результат numext::conj с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает numext::conj(x)
```

<a id="sym-1793021"></a>

## Eigen::internal::conj_if::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 50 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::conj_if::pconj(const T & x) const
```

Возвращает результат internal::pconj с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает internal::pconj(x)
```

<a id="sym-1793022"></a>

## Eigen::internal::conj_if::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 55 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::internal::conj_if::operator ()(const T & x) const
```

Границы Ctags · строки 55–55

```
55 Возвращает x
```

<a id="sym-1793023"></a>

## Eigen::internal::conj_if::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 57 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const T & Eigen::internal::conj_if::pconj(const T & x) const
```

Границы Ctags · строки 57–57

```
57 Возвращает x
```

<a id="sym-1793024"></a>

## Eigen::internal::conj_helper::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 67 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ResultType Eigen::internal::conj_helper::pmadd(const LhsType & x,const RhsType & y,const ResultType & c) const
```

AST · строки 67–68

```
68 Возвращает this->pmul(x, y) + c
```

<a id="sym-1793025"></a>

## Eigen::internal::conj_helper::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 71 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ResultType Eigen::internal::conj_helper::pmul(const LhsType & x,const RhsType & y) const
```

AST · строки 71–72

```
72 Возвращает conj_if<ConjLhs>()(x) * conj_if<ConjRhs>()(y)
```

<a id="sym-1793026"></a>

## Eigen::internal::conj_helper::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 80 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ResultType Eigen::internal::conj_helper::pmadd(const LhsScalar & x,const RhsScalar & y,const ResultType & c) const
```

AST · строки 80–81

```
81 Возвращает this->pmul(x, y) + c
```

<a id="sym-1793027"></a>

## Eigen::internal::conj_helper::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 85 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ResultType Eigen::internal::conj_helper::pmul(const LhsScalar & x,const RhsScalar & y) const
```

Возвращает результат numext::conj с аргументами x * y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–86

```
86 Возвращает numext::conj(x * y)
```

<a id="sym-1793028"></a>

## Eigen::internal::conj_helper::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 94 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::conj_helper::pmadd(const Packet & x,const Packet & y,const Packet & c) const
```

AST · строки 94–95

```
95 Возвращает Eigen::internal::pmadd(conj_if<ConjLhs>().pconj(x), conj_if<ConjRhs>().pconj(y), c)
```

<a id="sym-1793029"></a>

## Eigen::internal::conj_helper::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 98 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::conj_helper::pmul(const Packet & x,const Packet & y) const
```

AST · строки 98–99

```
99 Возвращает Eigen::internal::pmul(conj_if<ConjLhs>().pconj(x), conj_if<ConjRhs>().pconj(y))
```

<a id="sym-1793030"></a>

## Eigen::internal::conj_helper::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 107 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::conj_helper::pmadd(const Packet & x,const Packet & y,const Packet & c) const
```

AST · строки 107–108

```
108 Возвращает Eigen::internal::pmadd(pconj(x), pconj(y), c)
```

<a id="sym-1793031"></a>

## Eigen::internal::conj_helper::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/ConjHelper.h, строка 110 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::conj_helper::pmul(const Packet & x,const Packet & y) const
```

AST · строки 110–111

```
111 Возвращает pconj(Eigen::internal::pmul(x, y))
```

<a id="sym-1793032"></a>

## Eigen::internal::pfrexp_generic_get_biased_exponent

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 30 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Packet Eigen::internal::pfrexp_generic_get_biased_exponent(const Packet & a)
```

AST · строки 30–35

```
31 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
32 Операция — typedef typename unpacket_traits<Packet>::integer_packet PacketI;
33 Операция — enum { mantissa_bits = numext::numeric_limits<Scalar>::digits - 1}
34 Возвращает pcast<PacketI, Packet>(plogical_shift_right<mantissa_bits>(preinterpret<PacketI>(pabs(a))))
```

<a id="sym-1793033"></a>

## Eigen::internal::pfrexp_generic

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 40 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Packet Eigen::internal::pfrexp_generic(const Packet & a,Packet & exponent)
```

AST с фрагментами · строки 40–80

```
41 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
42 Операция — typedef typename make_unsigned<typename make_integer<Scalar>::type>::type ScalarUI;
43 Операция — enum { TotalBits = sizeof(Scalar) * CHAR_BIT, MantissaBits = numext::numeric_limits<Scalar>::digits - 1, ExponentBits = int(TotalBits) - int(MantissaBits) - 1 }
49 Объявляет — EIGEN_CONSTEXPR ScalarUI scalar_sign_mantissa_mask = ~(((ScalarUI(1) << int(ExponentBits)) - ScalarUI(1)) << int(MantissaBits));
51 Объявляет — const Packet sign_mantissa_mask = pset1frombits<Packet>(static_cast<ScalarUI>(scalar_sign_mantissa_mask));
52 Объявляет — const Packet half = pset1<Packet>(Scalar(0.5));
53 Объявляет — const Packet zero = pzero(a);
54 Объявляет — const Packet normal_min = pset1<Packet>((numext::numeric_limits<Scalar>::min)());
57 Объявляет — const Packet is_denormal = pcmp_lt(pabs(a), normal_min);
58 Объявляет — EIGEN_CONSTEXPR ScalarUI scalar_normalization_offset = ScalarUI(int(MantissaBits) + 1);
60 Объявляет — const Scalar scalar_normalization_factor = Scalar(ScalarUI(1) << int(scalar_normalization_offset));
61 Объявляет — const Packet normalization_factor = pset1<Packet>(scalar_normalization_factor);
62 Объявляет — const Packet normalized_a = pselect(is_denormal, pmul(a, normalization_factor), a);
65 Объявляет — const Scalar scalar_exponent_offset = -Scalar((ScalarUI(1)<<(int(ExponentBits)-1)) - ScalarUI(2));
66 Объявляет — Packet exponent_offset = pset1<Packet>(scalar_exponent_offset);
67 Объявляет — const Packet normalization_offset = pset1<Packet>(-Scalar(scalar_normalization_offset));
68 Записывает в exponent_offset значение pselect(is_denormal, padd(exponent_offset, normalization_offset), exponent_offset)
71 Записывает в exponent значение pfrexp_generic_get_biased_exponent(normalized_a)
74 Объявляет — const Scalar scalar_non_finite_exponent = Scalar((ScalarUI(1) << int(ExponentBits)) - ScalarUI(1));
75 Объявляет — const Packet non_finite_exponent = pset1<Packet>(scalar_non_finite_exponent);
76 Объявляет — const Packet is_zero_or_not_finite = por(pcmp_eq(a, zero), pcmp_eq(exponent, non_finite_exponent));
77 Объявляет — const Packet m = pselect(is_zero_or_not_finite, a, por(pand(normalized_a, sign_mantissa_mask), half));
78 Записывает в exponent значение pselect(is_zero_or_not_finite, zero, padd(exponent, exponent_offset))
79 Возвращает m
```

<a id="sym-1793034"></a>

## Eigen::internal::pldexp_generic

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 85 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Packet Eigen::internal::pldexp_generic(const Packet & a,const Packet & exponent)
```

AST · строки 85–127

```
108 Операция — typedef typename unpacket_traits<Packet>::integer_packet PacketI;
109 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
110 Операция — typedef typename unpacket_traits<PacketI>::type ScalarI;
111 Операция — enum { TotalBits = sizeof(Scalar) * CHAR_BIT, MantissaBits = numext::numeric_limits<Scalar>::digits - 1, ExponentBits = int(TotalBits) - int(MantissaBits) - 1 }
117 Объявляет — const Packet max_exponent = pset1<Packet>(Scalar((ScalarI(1)<<int(ExponentBits)) + ScalarI(int(MantissaBits) - 1)));
118 Объявляет — const PacketI bias = pset1<PacketI>((ScalarI(1)<<(int(ExponentBits)-1)) - ScalarI(1));
119 Объявляет — const PacketI e = pcast<Packet, PacketI>(pmin(pmax(exponent, pnegate(max_exponent)), max_exponent));
120 Объявляет — PacketI b = parithmetic_shift_right<2>(e);
121 Объявляет — Packet c = preinterpret<Packet>(plogical_shift_left<int(MantissaBits)>(padd(b, bias)));
122 Объявляет — Packet out = pmul(pmul(pmul(a, c), c), c);
123 Записывает в b значение psub(psub(psub(e, b), b), b)
124 Записывает в c значение preinterpret<Packet>(plogical_shift_left<int(MantissaBits)>(padd(b, bias)))
125 Записывает в out значение pmul(out, c)
126 Возвращает out
```

<a id="sym-1793035"></a>

## Eigen::internal::pldexp_fast_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 150 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Packet Eigen::internal::pldexp_fast_impl::run(const Packet & a,const Packet & exponent)
```

AST · строки 150–157

```
151 Объявляет — const Packet bias = pset1<Packet>(Scalar((ScalarI(1)<<(int(ExponentBits)-1)) - ScalarI(1)));
152 Объявляет — const Packet limit = pset1<Packet>(Scalar((ScalarI(1)<<int(ExponentBits)) - ScalarI(1)));
154 Объявляет — const PacketI e = pcast<Packet, PacketI>(pmin(pmax(padd(exponent, bias), pzero(limit)), limit));
156 Возвращает pmul(a, preinterpret<Packet>(plogical_shift_left<int(MantissaBits)>(e)))
```

<a id="sym-1793036"></a>

## Eigen::internal::plog_impl_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 169 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::plog_impl_float(const Packet _x)
```

AST · строки 169–249

```
171 Объявляет — Packet x = _x;
173 Объявляет — const Packet cst_1 = pset1<Packet>(1.0f);
174 Объявляет — const Packet cst_neg_half = pset1<Packet>(-0.5f);
176 Объявляет — const Packet cst_min_norm_pos = pset1frombits<Packet>( 0x00800000u);
177 Объявляет — const Packet cst_minus_inf = pset1frombits<Packet>( 0xff800000u);
178 Объявляет — const Packet cst_pos_inf = pset1frombits<Packet>( 0x7f800000u);
181 Объявляет — const Packet cst_cephes_SQRTHF = pset1<Packet>(0.707106781186547524f);
182 Объявляет — const Packet cst_cephes_log_p0 = pset1<Packet>(7.0376836292E-2f);
183 Объявляет — const Packet cst_cephes_log_p1 = pset1<Packet>(-1.1514610310E-1f);
184 Объявляет — const Packet cst_cephes_log_p2 = pset1<Packet>(1.1676998740E-1f);
185 Объявляет — const Packet cst_cephes_log_p3 = pset1<Packet>(-1.2420140846E-1f);
186 Объявляет — const Packet cst_cephes_log_p4 = pset1<Packet>(+1.4249322787E-1f);
187 Объявляет — const Packet cst_cephes_log_p5 = pset1<Packet>(-1.6668057665E-1f);
188 Объявляет — const Packet cst_cephes_log_p6 = pset1<Packet>(+2.0000714765E-1f);
189 Объявляет — const Packet cst_cephes_log_p7 = pset1<Packet>(-2.4999993993E-1f);
190 Объявляет — const Packet cst_cephes_log_p8 = pset1<Packet>(+3.3333331174E-1f);
193 Записывает в x значение pmax(x, cst_min_norm_pos)
195 Объявляет — Packet e;
197 Записывает в x значение pfrexp(x,e)
206 Объявляет — Packet mask = pcmp_lt(x, cst_cephes_SQRTHF);
207 Объявляет — Packet tmp = pand(x, mask);
208 Записывает в x значение psub(x, cst_1)
209 Записывает в e значение psub(e, pand(cst_1, mask))
210 Записывает в x значение padd(x, tmp)
212 Объявляет — Packet x2 = pmul(x, x);
213 Объявляет — Packet x3 = pmul(x2, x);
217 Объявляет — Packet y, y1, y2;
218 Записывает в y значение pmadd(cst_cephes_log_p0, x, cst_cephes_log_p1)
219 Записывает в y1 значение pmadd(cst_cephes_log_p3, x, cst_cephes_log_p4)
220 Записывает в y2 значение pmadd(cst_cephes_log_p6, x, cst_cephes_log_p7)
221 Записывает в y значение pmadd(y, x, cst_cephes_log_p2)
222 Записывает в y1 значение pmadd(y1, x, cst_cephes_log_p5)
223 Записывает в y2 значение pmadd(y2, x, cst_cephes_log_p8)
224 Записывает в y значение pmadd(y, x3, y1)
225 Записывает в y значение pmadd(y, x3, y2)
226 Записывает в y значение pmul(y, x3)
228 Записывает в y значение pmadd(cst_neg_half, x2, y)
229 Записывает в x значение padd(x, y)
232 Если (base2)
233   Объявляет — const Packet cst_log2e = pset1<Packet>(static_cast<float>(EIGEN_LOG2E));
234   Записывает в x значение pmadd(x, cst_log2e, e)
235 Иначе
236   Объявляет — const Packet cst_ln2 = pset1<Packet>(static_cast<float>(EIGEN_LN2));
237   Записывает в x значение pmadd(e, cst_ln2, x)
240 Объявляет — Packet invalid_mask = pcmp_lt_or_nan(_x, pzero(_x));
241 Объявляет — Packet iszero_mask = pcmp_eq(_x,pzero(_x));
242 Объявляет — Packet pos_inf_mask = pcmp_eq(_x,cst_pos_inf);
247 Возвращает pselect(iszero_mask, cst_minus_inf, por(pselect(pos_inf_mask,cst_pos_inf,x), invalid_mask))
```

<a id="sym-1793037"></a>

## Eigen::internal::plog_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 254 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::plog_float(const Packet _x)
```

AST · строки 254–257

```
256 Возвращает plog_impl_float<Packet, /* base2 */ false>(_x)
```

<a id="sym-1793038"></a>

## Eigen::internal::plog2_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 262 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::plog2_float(const Packet _x)
```

AST · строки 262–265

```
264 Возвращает plog_impl_float<Packet, /* base2 */ true>(_x)
```

<a id="sym-1793039"></a>

## Eigen::internal::plog_impl_double

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 279 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::plog_impl_double(const Packet _x)
```

AST · строки 279–370

```
281 Объявляет — Packet x = _x;
283 Объявляет — const Packet cst_1 = pset1<Packet>(1.0);
284 Объявляет — const Packet cst_neg_half = pset1<Packet>(-0.5);
286 Объявляет — const Packet cst_min_norm_pos = pset1frombits<Packet>( static_cast<uint64_t>(0x0010000000000000ull));
287 Объявляет — const Packet cst_minus_inf = pset1frombits<Packet>( static_cast<uint64_t>(0xfff0000000000000ull));
288 Объявляет — const Packet cst_pos_inf = pset1frombits<Packet>( static_cast<uint64_t>(0x7ff0000000000000ull));
293 Объявляет — const Packet cst_cephes_SQRTHF = pset1<Packet>(0.70710678118654752440E0);
294 Объявляет — const Packet cst_cephes_log_p0 = pset1<Packet>(1.01875663804580931796E-4);
295 Объявляет — const Packet cst_cephes_log_p1 = pset1<Packet>(4.97494994976747001425E-1);
296 Объявляет — const Packet cst_cephes_log_p2 = pset1<Packet>(4.70579119878881725854E0);
297 Объявляет — const Packet cst_cephes_log_p3 = pset1<Packet>(1.44989225341610930846E1);
298 Объявляет — const Packet cst_cephes_log_p4 = pset1<Packet>(1.79368678507819816313E1);
299 Объявляет — const Packet cst_cephes_log_p5 = pset1<Packet>(7.70838733755885391666E0);
301 Объявляет — const Packet cst_cephes_log_q0 = pset1<Packet>(1.0);
302 Объявляет — const Packet cst_cephes_log_q1 = pset1<Packet>(1.12873587189167450590E1);
303 Объявляет — const Packet cst_cephes_log_q2 = pset1<Packet>(4.52279145837532221105E1);
304 Объявляет — const Packet cst_cephes_log_q3 = pset1<Packet>(8.29875266912776603211E1);
305 Объявляет — const Packet cst_cephes_log_q4 = pset1<Packet>(7.11544750618563894466E1);
306 Объявляет — const Packet cst_cephes_log_q5 = pset1<Packet>(2.31251620126765340583E1);
309 Записывает в x значение pmax(x, cst_min_norm_pos)
311 Объявляет — Packet e;
313 Записывает в x значение pfrexp(x,e)
322 Объявляет — Packet mask = pcmp_lt(x, cst_cephes_SQRTHF);
323 Объявляет — Packet tmp = pand(x, mask);
324 Записывает в x значение psub(x, cst_1)
325 Записывает в e значение psub(e, pand(cst_1, mask))
326 Записывает в x значение padd(x, tmp)
328 Объявляет — Packet x2 = pmul(x, x);
329 Объявляет — Packet x3 = pmul(x2, x);
333 Объявляет — Packet y, y1, y_;
334 Записывает в y значение pmadd(cst_cephes_log_p0, x, cst_cephes_log_p1)
335 Записывает в y1 значение pmadd(cst_cephes_log_p3, x, cst_cephes_log_p4)
336 Записывает в y значение pmadd(y, x, cst_cephes_log_p2)
337 Записывает в y1 значение pmadd(y1, x, cst_cephes_log_p5)
338 Записывает в y_ значение pmadd(y, x3, y1)
340 Записывает в y значение pmadd(cst_cephes_log_q0, x, cst_cephes_log_q1)
341 Записывает в y1 значение pmadd(cst_cephes_log_q3, x, cst_cephes_log_q4)
342 Записывает в y значение pmadd(y, x, cst_cephes_log_q2)
343 Записывает в y1 значение pmadd(y1, x, cst_cephes_log_q5)
344 Записывает в y значение pmadd(y, x3, y1)
346 Записывает в y_ значение pmul(y_, x3)
347 Записывает в y значение pdiv(y_, y)
349 Записывает в y значение pmadd(cst_neg_half, x2, y)
350 Записывает в x значение padd(x, y)
353 Если (base2)
354   Объявляет — const Packet cst_log2e = pset1<Packet>(static_cast<double>(EIGEN_LOG2E));
355   Записывает в x значение pmadd(x, cst_log2e, e)
356 Иначе
357   Объявляет — const Packet cst_ln2 = pset1<Packet>(static_cast<double>(EIGEN_LN2));
358   Записывает в x значение pmadd(e, cst_ln2, x)
361 Объявляет — Packet invalid_mask = pcmp_lt_or_nan(_x, pzero(_x));
362 Объявляет — Packet iszero_mask = pcmp_eq(_x,pzero(_x));
363 Объявляет — Packet pos_inf_mask = pcmp_eq(_x,cst_pos_inf);
368 Возвращает pselect(iszero_mask, cst_minus_inf, por(pselect(pos_inf_mask,cst_pos_inf,x), invalid_mask))
```

<a id="sym-1793040"></a>

## Eigen::internal::plog_double

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 375 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::plog_double(const Packet _x)
```

AST · строки 375–378

```
377 Возвращает plog_impl_double<Packet, /* base2 */ false>(_x)
```

<a id="sym-1793041"></a>

## Eigen::internal::plog2_double

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 383 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::plog2_double(const Packet _x)
```

AST · строки 383–386

```
385 Возвращает plog_impl_double<Packet, /* base2 */ true>(_x)
```

<a id="sym-1793042"></a>

## Eigen::internal::generic_plog1p

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 392 · function

```
Packet Eigen::internal::generic_plog1p(const Packet & x)
```

AST · строки 392–402

```
394 Операция — typedef typename unpacket_traits<Packet>::type ScalarType;
395 Объявляет — const Packet one = pset1<Packet>(ScalarType(1));
396 Объявляет — Packet xp1 = padd(x, one);
397 Объявляет — Packet small_mask = pcmp_eq(xp1, one);
398 Объявляет — Packet log1 = plog(xp1);
399 Объявляет — Packet inf_mask = pcmp_eq(xp1, log1);
400 Объявляет — Packet log_large = pmul(x, pdiv(log1, psub(xp1, one)));
401 Возвращает pselect(por(small_mask, inf_mask), x, log_large)
```

<a id="sym-1793043"></a>

## Eigen::internal::generic_expm1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 408 · function

```
Packet Eigen::internal::generic_expm1(const Packet & x)
```

AST · строки 408–430

```
410 Операция — typedef typename unpacket_traits<Packet>::type ScalarType;
411 Объявляет — const Packet one = pset1<Packet>(ScalarType(1));
412 Объявляет — const Packet neg_one = pset1<Packet>(ScalarType(-1));
413 Объявляет — Packet u = pexp(x);
414 Объявляет — Packet one_mask = pcmp_eq(u, one);
415 Объявляет — Packet u_minus_one = psub(u, one);
416 Объявляет — Packet neg_one_mask = pcmp_eq(u_minus_one, neg_one);
417 Объявляет — Packet logu = plog(u);
422 Объявляет — Packet pos_inf_mask = pcmp_eq(logu, u);
423 Объявляет — Packet expm1 = pmul(u_minus_one, pdiv(x, logu));
424 Записывает в expm1 значение pselect(pos_inf_mask, u, expm1)
425 Возвращает pselect(one_mask, x, pselect(neg_one_mask, neg_one, expm1))
```

<a id="sym-1793044"></a>

## Eigen::internal::pexp_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 439 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::pexp_float(const Packet _x)
```

AST · строки 439–485

```
441 Объявляет — const Packet cst_1 = pset1<Packet>(1.0f);
442 Объявляет — const Packet cst_half = pset1<Packet>(0.5f);
443 Объявляет — const Packet cst_exp_hi = pset1<Packet>( 88.723f);
444 Объявляет — const Packet cst_exp_lo = pset1<Packet>(-88.723f);
446 Объявляет — const Packet cst_cephes_LOG2EF = pset1<Packet>(1.44269504088896341f);
447 Объявляет — const Packet cst_cephes_exp_p0 = pset1<Packet>(1.9875691500E-4f);
448 Объявляет — const Packet cst_cephes_exp_p1 = pset1<Packet>(1.3981999507E-3f);
449 Объявляет — const Packet cst_cephes_exp_p2 = pset1<Packet>(8.3334519073E-3f);
450 Объявляет — const Packet cst_cephes_exp_p3 = pset1<Packet>(4.1665795894E-2f);
451 Объявляет — const Packet cst_cephes_exp_p4 = pset1<Packet>(1.6666665459E-1f);
452 Объявляет — const Packet cst_cephes_exp_p5 = pset1<Packet>(5.0000001201E-1f);
455 Объявляет — Packet x = pmax(pmin(_x, cst_exp_hi), cst_exp_lo);
459 Объявляет — Packet m = pfloor(pmadd(x, cst_cephes_LOG2EF, cst_half));
464 Объявляет — const Packet cst_cephes_exp_C1 = pset1<Packet>(-0.693359375f);
465 Объявляет — const Packet cst_cephes_exp_C2 = pset1<Packet>(2.12194440e-4f);
466 Объявляет — Packet r = pmadd(m, cst_cephes_exp_C1, x);
467 Записывает в r значение pmadd(m, cst_cephes_exp_C2, r)
469 Объявляет — Packet r2 = pmul(r, r);
470 Объявляет — Packet r3 = pmul(r2, r);
473 Объявляет — Packet y, y1, y2;
474 Записывает в y значение pmadd(cst_cephes_exp_p0, r, cst_cephes_exp_p1)
475 Записывает в y1 значение pmadd(cst_cephes_exp_p3, r, cst_cephes_exp_p4)
476 Записывает в y2 значение padd(r, cst_1)
477 Записывает в y значение pmadd(y, r, cst_cephes_exp_p2)
478 Записывает в y1 значение pmadd(y1, r, cst_cephes_exp_p5)
479 Записывает в y значение pmadd(y, r3, y1)
480 Записывает в y значение pmadd(y, r2, y2)
484 Возвращает pmax(pldexp(y,m), _x)
```

<a id="sym-1793045"></a>

## Eigen::internal::pexp_double

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 490 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::pexp_double(const Packet _x)
```

AST · строки 490–554

```
492 Объявляет — Packet x = _x;
494 Объявляет — const Packet cst_1 = pset1<Packet>(1.0);
495 Объявляет — const Packet cst_2 = pset1<Packet>(2.0);
496 Объявляет — const Packet cst_half = pset1<Packet>(0.5);
498 Объявляет — const Packet cst_exp_hi = pset1<Packet>(709.784);
499 Объявляет — const Packet cst_exp_lo = pset1<Packet>(-709.784);
501 Объявляет — const Packet cst_cephes_LOG2EF = pset1<Packet>(1.4426950408889634073599);
502 Объявляет — const Packet cst_cephes_exp_p0 = pset1<Packet>(1.26177193074810590878e-4);
503 Объявляет — const Packet cst_cephes_exp_p1 = pset1<Packet>(3.02994407707441961300e-2);
504 Объявляет — const Packet cst_cephes_exp_p2 = pset1<Packet>(9.99999999999999999910e-1);
505 Объявляет — const Packet cst_cephes_exp_q0 = pset1<Packet>(3.00198505138664455042e-6);
506 Объявляет — const Packet cst_cephes_exp_q1 = pset1<Packet>(2.52448340349684104192e-3);
507 Объявляет — const Packet cst_cephes_exp_q2 = pset1<Packet>(2.27265548208155028766e-1);
508 Объявляет — const Packet cst_cephes_exp_q3 = pset1<Packet>(2.00000000000000000009e0);
509 Объявляет — const Packet cst_cephes_exp_C1 = pset1<Packet>(0.693145751953125);
510 Объявляет — const Packet cst_cephes_exp_C2 = pset1<Packet>(1.42860682030941723212e-6);
512 Объявляет — Packet tmp, fx;
515 Записывает в x значение pmax(pmin(x, cst_exp_hi), cst_exp_lo)
517 Записывает в fx значение pmadd(cst_cephes_LOG2EF, x, cst_half)
520 Записывает в fx значение pfloor(fx)
525 Записывает в tmp значение pmul(fx, cst_cephes_exp_C1)
526 Объявляет — Packet z = pmul(fx, cst_cephes_exp_C2);
527 Записывает в x значение psub(x, tmp)
528 Записывает в x значение psub(x, z)
530 Объявляет — Packet x2 = pmul(x, x);
533 Объявляет — Packet px = cst_cephes_exp_p0;
534 Записывает в px значение pmadd(px, x2, cst_cephes_exp_p1)
535 Записывает в px значение pmadd(px, x2, cst_cephes_exp_p2)
536 Записывает в px значение pmul(px, x)
539 Объявляет — Packet qx = cst_cephes_exp_q0;
540 Записывает в qx значение pmadd(qx, x2, cst_cephes_exp_q1)
541 Записывает в qx значение pmadd(qx, x2, cst_cephes_exp_q2)
542 Записывает в qx значение pmadd(qx, x2, cst_cephes_exp_q3)
547 Записывает в x значение pdiv(px, psub(qx, px))
548 Записывает в x значение pmadd(cst_2, x, cst_1)
553 Возвращает pmax(pldexp(x,fx), _x)
```

<a id="sym-1793046"></a>

## Eigen::internal::trig_reduce_huge

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 565 · function

```
float Eigen::internal::trig_reduce_huge(float xf,int * quadrant)
```

AST · строки 565–617

```
567 Объявляет — using Eigen::numext::int32_t;
568 Объявляет — using Eigen::numext::uint32_t;
569 Объявляет — using Eigen::numext::int64_t;
570 Объявляет — using Eigen::numext::uint64_t;
572 Объявляет — const double pio2_62 = 3.4061215800865545e-19;
573 Объявляет — const uint64_t zero_dot_five = uint64_t(1) << 61;
577 Объявляет — static const uint32_t two_over_pi [] = { 0x00000028, 0x000028be, 0x0028be60, 0x28be60db, 0xbe60db93, 0x60db9391, 0xdb939105, 0x9391054a, 0x91054a7f, 0x054a7f09, 0x4a7f09d5, 0x7f09d5f4, 0x09d5f47d, 0xd5f47d4d, 0xf47d4d37, 0x7d4d3770, 0x4d377036, 0x377036d8, 0x7036d8a5, 0x36d8a566, 0xd8a5664f, 0xa5664f10, 0x664f10e4, 0x4f10e410, 0x10e41000, 0xe4100000 };
588 Объявляет — uint32_t xi = numext::bit_cast<uint32_t>(xf);
593 Объявляет — uint32_t e = (xi >> 23) - 118;
595 Записывает в xi значение ((xi & 0x007fffffu)| 0x00800000u) << (e & 0x7)
597 Объявляет — uint32_t i = e >> 3;
598 Объявляет — uint32_t twoopi_1 = two_over_pi[i-1];
599 Объявляет — uint32_t twoopi_2 = two_over_pi[i+3];
600 Объявляет — uint32_t twoopi_3 = two_over_pi[i+7];
603 Объявляет — uint64_t p;
604 Записывает в p значение uint64_t(xi) * twoopi_3
605 Записывает в p значение uint64_t(xi) * twoopi_2 + (p >> 32)
606 Записывает в p значение (uint64_t(xi * twoopi_1) << 32) + p
609 Объявляет — uint64_t q = (p + zero_dot_five) >> 62;
610 Записывает в *quadrant значение int(q)
615 Обновляет p операцией -= с q<<62
616 Возвращает float(double(int64_t(p)) * pio2_62)
```

<a id="sym-1793047"></a>

## Eigen::internal::psincos_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 625 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::psincos_float(const Packet & _x)
```

AST с фрагментами · строки 625–742

```
627 Операция — typedef typename unpacket_traits<Packet>::integer_packet PacketI;
629 Объявляет — const Packet cst_2oPI = pset1<Packet>(0.636619746685028076171875f);
630 Объявляет — const Packet cst_rounding_magic = pset1<Packet>(12582912);
631 Объявляет — const PacketI csti_1 = pset1<PacketI>(1);
632 Объявляет — const Packet cst_sign_mask = pset1frombits<Packet>(0x80000000u);
634 Объявляет — Packet x = pabs(_x);
637 Объявляет — Packet y = pmul(x, cst_2oPI);
640 Объявляет — Packet y_round = padd(y, cst_rounding_magic);
641 Вызывает EIGEN_OPTIMIZATION_BARRIER(y_round)
642 Объявляет — PacketI y_int = preinterpret<PacketI>(y_round);
643 Записывает в y значение psub(y_round, cst_rounding_magic)
647 Ветка препроцессора — #if defined(EIGEN_HAS_SINGLE_INSTRUCTION_MADD)
650   Объявляет — const float huge_th = ComputeSine ? 117435.992f : 71476.0625f;
651   Записывает в x значение pmadd(y, pset1<Packet>(-1.57079601287841796875f), x)
652   Записывает в x значение pmadd(y, pset1<Packet>(-3.1391647326017846353352069854736328125e-07f), x)
653   Записывает в x значение pmadd(y, pset1<Packet>(-5.390302529957764765544681040410068817436695098876953125e-15f), x)
654   Ветка препроцессора — #else
661     Объявляет — const float huge_th = ComputeSine ? 25966.f : 18838.f;
662     Записывает в x значение pmadd(y, pset1<Packet>(-1.5703125), x)
663     Обновляет EIGEN_OPTIMIZATION_BARRIER(x) операцией x = с pmadd(y, pset1<Packet>(-0.000483989715576171875), x)
665     Обновляет EIGEN_OPTIMIZATION_BARRIER(x) операцией x = с pmadd(y, pset1<Packet>(1.62865035235881805419921875e-07), x)
667     Записывает в x значение pmadd(y, pset1<Packet>(5.5644315544167710640977020375430583953857421875e-11), x)
683 Если (predux_any(pcmp_le(pset1<Packet>(huge_th),pabs(_x))))
685   Объявляет — const int PacketSize = unpacket_traits<Packet>::size;
686   Объявляет — EIGEN_ALIGN_TO_BOUNDARY(sizeof(Packet))
686   Объявляет — float vals[PacketSize];
687   Объявляет — EIGEN_ALIGN_TO_BOUNDARY(sizeof(Packet))
687   Объявляет — float x_cpy[PacketSize];
688   Объявляет — EIGEN_ALIGN_TO_BOUNDARY(sizeof(Packet))
688   Объявляет — int y_int2[PacketSize];
689   Вызывает pstoreu(vals, pabs(_x))
690   Вызывает pstoreu(x_cpy, x)
691   Вызывает pstoreu(y_int2, y_int)
692   Цикл — for(int k=0; k<PacketSize;++k)
694     Объявляет — float val = vals[k];
695     Если (val>=huge_th && (numext::isfinite)(val))
696       Записывает в x_cpy[k] значение trig_reduce_huge(val,&y_int2[k])
698   Записывает в x значение ploadu<Packet>(x_cpy)
699   Записывает в y_int значение ploadu<PacketI>(y_int2)
705 Объявляет — Packet sign_bit = ComputeSine ? pxor(_x, preinterpret<Packet>(plogical_shift_left<30>(y_int))) : preinterpret<Packet>(plogical_shift_left<30>(padd(y_int,csti_1)));
707 Записывает в sign_bit значение pand(sign_bit, cst_sign_mask)
711 Объявляет — Packet poly_mask = preinterpret<Packet>(pcmp_eq(pand(y_int, csti_1), pzero(y_int)));
713 Объявляет — Packet x2 = pmul(x,x);
716 Объявляет — Packet y1 = pset1<Packet>(2.4372266125283204019069671630859375e-05f);
717 Записывает в y1 значение pmadd(y1, x2, pset1<Packet>(-0.00138865201734006404876708984375f ))
718 Записывает в y1 значение pmadd(y1, x2, pset1<Packet>(0.041666619479656219482421875f ))
719 Записывает в y1 значение pmadd(y1, x2, pset1<Packet>(-0.5f))
720 Записывает в y1 значение pmadd(y1, x2, pset1<Packet>(1.f))
730 Объявляет — Packet y2 = pset1<Packet>(-0.0001959234114083702898469196984621021329076029360294342041015625f);
731 Записывает в y2 значение pmadd(y2, x2, pset1<Packet>( 0.0083326873655616851693794799871284340042620897293090820312500000f))
732 Записывает в y2 значение pmadd(y2, x2, pset1<Packet>(-0.1666666203982298255503735617821803316473960876464843750000000000f))
733 Записывает в y2 значение pmul(y2, x2)
734 Записывает в y2 значение pmadd(y2, x, x)
737 Записывает в y значение ComputeSine ? pselect(poly_mask,y2,y1) : pselect(poly_mask,y1,y2)
741 Возвращает pxor(y, sign_bit)
```

<a id="sym-1793048"></a>

## Eigen::internal::psin_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 747 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::psin_float(const Packet & x)
```

AST · строки 747–750

```
749 Возвращает psincos_float<true>(x)
```

<a id="sym-1793049"></a>

## Eigen::internal::pcos_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 755 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::pcos_float(const Packet & x)
```

AST · строки 755–758

```
757 Возвращает psincos_float<false>(x)
```

<a id="sym-1793050"></a>

## Eigen::internal::psqrt_complex

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 764 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::psqrt_complex(const Packet & a)
```

AST · строки 764–872

```
765 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
766 Операция — typedef typename Scalar::value_type RealScalar;
767 Операция — typedef typename unpacket_traits<Packet>::as_real RealPacket;
805 Объявляет — RealPacket a_abs = pabs(a.v);
806 Объявляет — RealPacket a_abs_flip = pcplxflip(Packet(a_abs)).v;
807 Объявляет — RealPacket a_max = pmax(a_abs, a_abs_flip);
808 Объявляет — RealPacket a_min = pmin(a_abs, a_abs_flip);
809 Объявляет — RealPacket a_min_zero_mask = pcmp_eq(a_min, pzero(a_min));
810 Объявляет — RealPacket a_max_zero_mask = pcmp_eq(a_max, pzero(a_max));
811 Объявляет — RealPacket r = pdiv(a_min, a_max);
812 Объявляет — const RealPacket cst_one = pset1<RealPacket>(RealScalar(1));
813 Объявляет — RealPacket l = pmul(a_max, psqrt(padd(cst_one, pmul(r, r))));
815 Записывает в l значение pselect(a_min_zero_mask, a_max, l)
820 Объявляет — const RealPacket cst_half = pset1<RealPacket>(RealScalar(0.5));
821 Объявляет — Packet rho;
822 Записывает в rho.v значение psqrt(pmul(cst_half, padd(a_abs, l)))
827 Объявляет — RealPacket eta = pandnot(pmul(cst_half, pdiv(a.v, pcplxflip(rho).v)), a_max_zero_mask);
828 Объявляет — RealPacket real_mask = peven_mask(a.v);
829 Объявляет — Packet positive_real_result;
831 Записывает в positive_real_result.v значение pselect(real_mask, rho.v, eta)
835 Объявляет — const RealScalar neg_zero = RealScalar(numext::bit_cast<float>(0x80000000u));
836 Объявляет — const RealPacket cst_imag_sign_mask = pset1<Packet>(Scalar(RealScalar(0.0), neg_zero)).v;
837 Объявляет — RealPacket imag_signs = pand(a.v, cst_imag_sign_mask);
838 Объявляет — Packet negative_real_result;
840 Записывает в negative_real_result.v значение por(pabs(pcplxflip(positive_real_result).v), imag_signs)
843 Объявляет — Packet negative_real_mask;
844 Записывает в negative_real_mask.v значение pcmp_lt(pand(real_mask, a.v), pzero(a.v))
845 Записывает в negative_real_mask.v значение por(negative_real_mask.v, pcplxflip(negative_real_mask).v)
846 Объявляет — Packet result = pselect(negative_real_mask, negative_real_result, positive_real_result);
853 Объявляет — const RealPacket cst_pos_inf = pset1<RealPacket>(NumTraits<RealScalar>::infinity());
854 Объявляет — Packet is_inf;
855 Записывает в is_inf.v значение pcmp_eq(a_abs, cst_pos_inf)
856 Объявляет — Packet is_real_inf;
857 Записывает в is_real_inf.v значение pand(is_inf.v, real_mask)
858 Записывает в is_real_inf значение por(is_real_inf, pcplxflip(is_real_inf))
860 Объявляет — Packet real_inf_result;
861 Записывает в real_inf_result.v значение pmul(a_abs, pset1<Packet>(Scalar(RealScalar(1.0), RealScalar(0.0))).v)
862 Записывает в real_inf_result.v значение pselect(negative_real_mask.v, pcplxflip(real_inf_result).v, real_inf_result.v)
864 Объявляет — Packet is_imag_inf;
865 Записывает в is_imag_inf.v значение pandnot(is_inf.v, real_mask)
866 Записывает в is_imag_inf значение por(is_imag_inf, pcplxflip(is_imag_inf))
867 Объявляет — Packet imag_inf_result;
868 Записывает в imag_inf_result.v значение por(pand(cst_pos_inf, real_mask), pandnot(a.v, real_mask))
870 Возвращает pselect(is_imag_inf, imag_inf_result, pselect(is_real_inf, real_inf_result,result))
```

<a id="sym-1793051"></a>

## Eigen::internal::absolute_split

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 883 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::absolute_split(const Packet & x,Packet & n,Packet & r)
```

AST · строки 883–886

```
884 Записывает в n значение pround(x)
885 Записывает в r значение psub(x, n)
```

<a id="sym-1793052"></a>

## Eigen::internal::fast_twosum

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 892 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::fast_twosum(const Packet & x,const Packet & y,Packet & s_hi,Packet & s_lo)
```

AST · строки 892–896

```
893 Записывает в s_hi значение padd(x, y)
894 Объявляет — const Packet t = psub(s_hi, x);
895 Записывает в s_lo значение psub(y, t)
```

<a id="sym-1793053"></a>

## Eigen::internal::twoprod

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 905 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::twoprod(const Packet & x,const Packet & y,Packet & p_hi,Packet & p_lo)
```

AST · строки 905–909

```
907 Записывает в p_hi значение pmul(x, y)
908 Записывает в p_lo значение pmadd(x, y, pnegate(p_hi))
```

<a id="sym-1793054"></a>

## Eigen::internal::veltkamp_splitting

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 920 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::veltkamp_splitting(const Packet & x,Packet & x_hi,Packet & x_lo)
```

AST с фрагментами · строки 920–928

```
921 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
922 Объявляет — EIGEN_CONSTEXPR int shift = (NumTraits<Scalar>::digits() + 1) / 2;
923 Объявляет — const Scalar shift_scale = Scalar(uint64_t(1) << shift);
924 Объявляет — const Packet gamma = pmul(pset1<Packet>(shift_scale + Scalar(1)), x);
925 Объявляет — Packet rho = psub(x, gamma);
926 Записывает в x_hi значение padd(rho, gamma)
927 Записывает в x_lo значение psub(x, x_hi)
```

<a id="sym-1793055"></a>

## Eigen::internal::twoprod

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 936 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::twoprod(const Packet & x,const Packet & y,Packet & p_hi,Packet & p_lo)
```

AST · строки 936–947

```
938 Объявляет — Packet x_hi, x_lo, y_hi, y_lo;
939 Вызывает veltkamp_splitting(x, x_hi, x_lo)
940 Вызывает veltkamp_splitting(y, y_hi, y_lo)
942 Записывает в p_hi значение pmul(x, y)
943 Записывает в p_lo значение pmadd(x_hi, y_hi, pnegate(p_hi))
944 Записывает в p_lo значение pmadd(x_hi, y_lo, p_lo)
945 Записывает в p_lo значение pmadd(x_lo, y_hi, p_lo)
946 Записывает в p_lo значение pmadd(x_lo, y_lo, p_lo)
```

<a id="sym-1793056"></a>

## Eigen::internal::twosum

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 960 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::twosum(const Packet & x_hi,const Packet & x_lo,const Packet & y_hi,const Packet & y_lo,Packet & s_hi,Packet & s_lo)
```

AST · строки 960–975

```
963 Объявляет — const Packet x_greater_mask = pcmp_lt(pabs(y_hi), pabs(x_hi));
964 Объявляет — Packet r_hi_1, r_lo_1;
965 Вызывает fast_twosum(x_hi, y_hi,r_hi_1, r_lo_1)
966 Объявляет — Packet r_hi_2, r_lo_2;
967 Вызывает fast_twosum(y_hi, x_hi,r_hi_2, r_lo_2)
968 Объявляет — const Packet r_hi = pselect(x_greater_mask, r_hi_1, r_hi_2);
970 Объявляет — const Packet s1 = padd(padd(y_lo, r_lo_1), x_lo);
971 Объявляет — const Packet s2 = padd(padd(x_lo, r_lo_2), y_lo);
972 Объявляет — const Packet s = pselect(x_greater_mask, s1, s2);
974 Вызывает fast_twosum(r_hi, s, s_hi, s_lo)
```

<a id="sym-1793057"></a>

## Eigen::internal::fast_twosum

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 981 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::fast_twosum(const Packet & x_hi,const Packet & x_lo,const Packet & y_hi,const Packet & y_lo,Packet & s_hi,Packet & s_lo)
```

AST · строки 981–988

```
984 Объявляет — Packet r_hi, r_lo;
985 Вызывает fast_twosum(x_hi, y_hi, r_hi, r_lo)
986 Объявляет — const Packet s = padd(padd(y_lo, r_lo), x_lo);
987 Вызывает fast_twosum(r_hi, s, s_hi, s_lo)
```

<a id="sym-1793058"></a>

## Eigen::internal::fast_twosum

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 995 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::fast_twosum(const Packet & x,const Packet & y_hi,const Packet & y_lo,Packet & s_hi,Packet & s_lo)
```

AST · строки 995–1002

```
998 Объявляет — Packet r_hi, r_lo;
999 Вызывает fast_twosum(x, y_hi, r_hi, r_lo)
1000 Объявляет — const Packet s = padd(y_lo, r_lo);
1001 Вызывает fast_twosum(r_hi, s, s_hi, s_lo)
```

<a id="sym-1793059"></a>

## Eigen::internal::twoprod

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1014 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::twoprod(const Packet & x_hi,const Packet & x_lo,const Packet & y,Packet & p_hi,Packet & p_lo)
```

AST · строки 1014–1023

```
1016 Объявляет — Packet c_hi, c_lo1;
1017 Вызывает twoprod(x_hi, y, c_hi, c_lo1)
1018 Объявляет — const Packet c_lo2 = pmul(x_lo, y);
1019 Объявляет — Packet t_hi, t_lo1;
1020 Вызывает fast_twosum(c_hi, c_lo2, t_hi, t_lo1)
1021 Объявляет — const Packet t_lo2 = padd(t_lo1, c_lo1);
1022 Вызывает fast_twosum(t_hi, t_lo2, p_hi, p_lo)
```

<a id="sym-1793060"></a>

## Eigen::internal::twoprod

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1033 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::twoprod(const Packet & x_hi,const Packet & x_lo,const Packet & y_hi,const Packet & y_lo,Packet & p_hi,Packet & p_lo)
```

AST · строки 1033–1041

```
1036 Объявляет — Packet p_hi_hi, p_hi_lo;
1037 Вызывает twoprod(x_hi, x_lo, y_hi, p_hi_hi, p_hi_lo)
1038 Объявляет — Packet p_lo_hi, p_lo_lo;
1039 Вызывает twoprod(x_hi, x_lo, y_lo, p_lo_hi, p_lo_lo)
1040 Вызывает fast_twosum(p_hi_hi, p_hi_lo, p_lo_hi, p_lo_lo, p_hi, p_lo)
```

<a id="sym-1793061"></a>

## Eigen::internal::doubleword_reciprocal

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1046 · function

```
void Eigen::internal::doubleword_reciprocal(const Packet & x,Packet & recip_hi,Packet & recip_lo)
```

AST · строки 1046–1066

```
1047 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
1049 Объявляет — Packet approx_recip = prsqrt(x);
1050 Записывает в approx_recip значение pmul(approx_recip, approx_recip)
1057 Объявляет — Packet t1_hi, t1_lo;
1058 Вызывает twoprod(pnegate(x), approx_recip, t1_hi, t1_lo)
1060 Объявляет — Packet t2_hi, t2_lo;
1061 Вызывает fast_twosum(pset1<Packet>(Scalar(2)), t1_hi, t2_hi, t2_lo)
1062 Объявляет — Packet t3_hi, t3_lo;
1063 Вызывает fast_twosum(t2_hi, padd(t2_lo, t1_lo), t3_hi, t3_lo)
1065 Вызывает twoprod(t3_hi, t3_lo, approx_recip, recip_hi, recip_lo)
```

<a id="sym-1793062"></a>

## Eigen::internal::accurate_log2::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1074 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::accurate_log2::operator ()(const Packet & x,Packet & log2_x_hi,Packet & log2_x_lo)
```

AST · строки 1074–1077

```
1075 Записывает в log2_x_hi значение plog2(x)
1076 Записывает в log2_x_lo значение pzero(x)
```

<a id="sym-1793063"></a>

## Eigen::internal::accurate_log2::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1090 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::accurate_log2::operator ()(const Packet & z,Packet & log2_x_hi,Packet & log2_x_lo)
```

AST · строки 1090–1157

```
1106 Объявляет — const Packet p6 = pset1<Packet>( 9.703654795885e-2f);
1107 Объявляет — const Packet p5 = pset1<Packet>(-0.1690667718648f);
1108 Объявляет — const Packet p4 = pset1<Packet>( 0.1720575392246f);
1109 Объявляет — const Packet p3 = pset1<Packet>(-0.1789081543684f);
1110 Объявляет — const Packet p2 = pset1<Packet>( 0.2050433009862f);
1111 Объявляет — const Packet p1 = pset1<Packet>(-0.2404672354459f);
1112 Объявляет — const Packet p0 = pset1<Packet>( 0.2885761857032f);
1114 Объявляет — const Packet C3_hi = pset1<Packet>(-0.360674142838f);
1115 Объявляет — const Packet C3_lo = pset1<Packet>(-6.13283912543e-09f);
1116 Объявляет — const Packet C2_hi = pset1<Packet>(0.480897903442f);
1117 Объявляет — const Packet C2_lo = pset1<Packet>(-1.44861207474e-08f);
1118 Объявляет — const Packet C1_hi = pset1<Packet>(-0.721347510815f);
1119 Объявляет — const Packet C1_lo = pset1<Packet>(-4.84483164698e-09f);
1120 Объявляет — const Packet C0_hi = pset1<Packet>(1.44269502163f);
1121 Объявляет — const Packet C0_lo = pset1<Packet>(2.01711713999e-08f);
1122 Объявляет — const Packet one = pset1<Packet>(1.0f);
1124 Объявляет — const Packet x = psub(z, one);
1128 Объявляет — Packet x2 = pmul(x,x);
1129 Объявляет — Packet p_even = pmadd(p6, x2, p4);
1130 Записывает в p_even значение pmadd(p_even, x2, p2)
1131 Записывает в p_even значение pmadd(p_even, x2, p0)
1132 Объявляет — Packet p_odd = pmadd(p5, x2, p3);
1133 Записывает в p_odd значение pmadd(p_odd, x2, p1)
1134 Объявляет — Packet p = pmadd(p_odd, x, p_even);
1140 Объявляет — Packet q_hi, q_lo;
1141 Объявляет — Packet t_hi, t_lo;
1143 Вызывает twoprod(p, x, t_hi, t_lo)
1144 Вызывает fast_twosum(C3_hi, C3_lo, t_hi, t_lo, q_hi, q_lo)
1146 Вызывает twoprod(q_hi, q_lo, x, t_hi, t_lo)
1147 Вызывает fast_twosum(C2_hi, C2_lo, t_hi, t_lo, q_hi, q_lo)
1149 Вызывает twoprod(q_hi, q_lo, x, t_hi, t_lo)
1150 Вызывает fast_twosum(C1_hi, C1_lo, t_hi, t_lo, q_hi, q_lo)
1152 Вызывает twoprod(q_hi, q_lo, x, t_hi, t_lo)
1153 Вызывает fast_twosum(C0_hi, C0_lo, t_hi, t_lo, q_hi, q_lo)
1156 Вызывает twoprod(q_hi, q_lo, x, log2_x_hi, log2_x_lo)
```

<a id="sym-1793064"></a>

## Eigen::internal::accurate_log2::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1171 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::accurate_log2::operator ()(const Packet & x,Packet & log2_x_hi,Packet & log2_x_lo)
```

AST · строки 1171–1252

```
1193 Объявляет — const Packet q12 = pset1<Packet>(2.87074255468000586e-9);
1194 Объявляет — const Packet q10 = pset1<Packet>(2.38957980901884082e-8);
1195 Объявляет — const Packet q8 = pset1<Packet>(2.31032094540014656e-7);
1196 Объявляет — const Packet q6 = pset1<Packet>(2.27279857398537278e-6);
1197 Объявляет — const Packet q4 = pset1<Packet>(2.31271023278625638e-5);
1198 Объявляет — const Packet q2 = pset1<Packet>(2.47556738444535513e-4);
1199 Объявляет — const Packet q0 = pset1<Packet>(2.88543873228900172e-3);
1200 Объявляет — const Packet C_hi = pset1<Packet>(0.0400377511598501157);
1201 Объявляет — const Packet C_lo = pset1<Packet>(-4.77726582251425391e-19);
1202 Объявляет — const Packet one = pset1<Packet>(1.0);
1204 Объявляет — const Packet cst_2_log2e_hi = pset1<Packet>(2.88539008177792677);
1205 Объявляет — const Packet cst_2_log2e_lo = pset1<Packet>(4.07660016854549667e-17);
1207 Объявляет — Packet num_hi, num_lo;
1208 Вызывает twoprod(cst_2_log2e_hi, cst_2_log2e_lo, psub(x, one), num_hi, num_lo)
1212 Объявляет — Packet denom_hi, denom_lo;
1213 Вызывает doubleword_reciprocal(padd(x, one), denom_hi, denom_lo)
1215 Объявляет — Packet r_hi, r_lo;
1216 Вызывает twoprod(num_hi, num_lo, denom_hi, denom_lo, r_hi, r_lo)
1218 Объявляет — Packet r2_hi, r2_lo;
1219 Вызывает twoprod(r_hi, r_lo, r_hi, r_lo, r2_hi, r2_lo)
1221 Объявляет — Packet r4_hi, r4_lo;
1222 Вызывает twoprod(r2_hi, r2_lo, r2_hi, r2_lo, r4_hi, r4_lo)
1226 Объявляет — Packet q_even = pmadd(q12, r4_hi, q8);
1227 Объявляет — Packet q_odd = pmadd(q10, r4_hi, q6);
1228 Записывает в q_even значение pmadd(q_even, r4_hi, q4)
1229 Записывает в q_odd значение pmadd(q_odd, r4_hi, q2)
1230 Записывает в q_even значение pmadd(q_even, r4_hi, q0)
1231 Объявляет — Packet q = pmadd(q_odd, r2_hi, q_even);
1238 Объявляет — Packet p_hi, p_lo;
1239 Вызывает twoprod(r2_hi, r2_lo, q, p_hi, p_lo)
1241 Объявляет — Packet p1_hi, p1_lo;
1242 Вызывает fast_twosum(C_hi, C_lo, p_hi, p_lo, p1_hi, p1_lo)
1244 Объявляет — Packet p2_hi, p2_lo;
1245 Вызывает twoprod(r2_hi, r2_lo, p1_hi, p1_lo, p2_hi, p2_lo)
1247 Объявляет — Packet p3_hi, p3_lo;
1248 Вызывает fast_twosum(one, p2_hi, p2_lo, p3_hi, p3_lo)
1251 Вызывает twoprod(p3_hi, p3_lo, r_hi, r_lo, log2_x_hi, log2_x_lo)
```

<a id="sym-1793065"></a>

## Eigen::internal::fast_accurate_exp2::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1260 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::fast_accurate_exp2::operator ()(const Packet & x)
```

AST · строки 1260–1263

```
1262 Возвращает pexp(pmul(pset1<Packet>(Scalar(EIGEN_LN2)), x))
```

<a id="sym-1793066"></a>

## Eigen::internal::fast_accurate_exp2::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1274 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::fast_accurate_exp2::operator ()(const Packet & x)
```

AST · строки 1274–1322

```
1286 Объявляет — const Packet p4 = pset1<Packet>(1.539513905e-4f);
1287 Объявляет — const Packet p3 = pset1<Packet>(1.340007293e-3f);
1288 Объявляет — const Packet p2 = pset1<Packet>(9.618283249e-3f);
1289 Объявляет — const Packet p1 = pset1<Packet>(5.550328270e-2f);
1290 Объявляет — const Packet p0 = pset1<Packet>(0.2402264923f);
1292 Объявляет — const Packet C_hi = pset1<Packet>(0.6931471825f);
1293 Объявляет — const Packet C_lo = pset1<Packet>(2.36836577e-08f);
1294 Объявляет — const Packet one = pset1<Packet>(1.0f);
1299 Объявляет — Packet x2 = pmul(x,x);
1300 Объявляет — Packet p_even = pmadd(p4, x2, p2);
1301 Объявляет — Packet p_odd = pmadd(p3, x2, p1);
1302 Записывает в p_even значение pmadd(p_even, x2, p0)
1303 Объявляет — Packet p = pmadd(p_odd, x, p_even);
1307 Объявляет — Packet p_hi, p_lo;
1309 Вызывает twoprod(p, x, p_hi, p_lo)
1311 Объявляет — Packet q1_hi, q1_lo;
1312 Вызывает twosum(p_hi, p_lo, C_hi, C_lo, q1_hi, q1_lo)
1314 Объявляет — Packet q2_hi, q2_lo;
1315 Вызывает twoprod(q1_hi, q1_lo, x, q2_hi, q2_lo)
1317 Объявляет — Packet q3_hi, q3_lo;
1320 Вызывает fast_twosum(one, q2_hi, q3_hi, q3_lo)
1321 Возвращает padd(q3_hi, padd(q2_lo, q3_lo))
```

<a id="sym-1793067"></a>

## Eigen::internal::fast_accurate_exp2::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1332 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::fast_accurate_exp2::operator ()(const Packet & x)
```

AST · строки 1332–1389

```
1344 Объявляет — const Packet p9 = pset1<Packet>(4.431642109085495276e-10);
1345 Объявляет — const Packet p8 = pset1<Packet>(7.073829923303358410e-9);
1346 Объявляет — const Packet p7 = pset1<Packet>(1.017822306737031311e-7);
1347 Объявляет — const Packet p6 = pset1<Packet>(1.321543498017646657e-6);
1348 Объявляет — const Packet p5 = pset1<Packet>(1.525273342728892877e-5);
1349 Объявляет — const Packet p4 = pset1<Packet>(1.540353045780084423e-4);
1350 Объявляет — const Packet p3 = pset1<Packet>(1.333355814685869807e-3);
1351 Объявляет — const Packet p2 = pset1<Packet>(9.618129107593478832e-3);
1352 Объявляет — const Packet p1 = pset1<Packet>(5.550410866481961247e-2);
1353 Объявляет — const Packet p0 = pset1<Packet>(0.240226506959101332);
1354 Объявляет — const Packet C_hi = pset1<Packet>(0.693147180559945286);
1355 Объявляет — const Packet C_lo = pset1<Packet>(4.81927865669806721e-17);
1356 Объявляет — const Packet one = pset1<Packet>(1.0);
1361 Объявляет — Packet x2 = pmul(x,x);
1362 Объявляет — Packet p_even = pmadd(p8, x2, p6);
1363 Объявляет — Packet p_odd = pmadd(p9, x2, p7);
1364 Записывает в p_even значение pmadd(p_even, x2, p4)
1365 Записывает в p_odd значение pmadd(p_odd, x2, p5)
1366 Записывает в p_even значение pmadd(p_even, x2, p2)
1367 Записывает в p_odd значение pmadd(p_odd, x2, p3)
1368 Записывает в p_even значение pmadd(p_even, x2, p0)
1369 Записывает в p_odd значение pmadd(p_odd, x2, p1)
1370 Объявляет — Packet p = pmadd(p_odd, x, p_even);
1374 Объявляет — Packet p_hi, p_lo;
1376 Вызывает twoprod(p, x, p_hi, p_lo)
1378 Объявляет — Packet q1_hi, q1_lo;
1379 Вызывает twosum(p_hi, p_lo, C_hi, C_lo, q1_hi, q1_lo)
1381 Объявляет — Packet q2_hi, q2_lo;
1382 Вызывает twoprod(q1_hi, q1_lo, x, q2_hi, q2_lo)
1384 Объявляет — Packet q3_hi, q3_lo;
1387 Вызывает fast_twosum(one, q2_hi, q3_hi, q3_lo)
1388 Возвращает padd(q3_hi, padd(q2_lo, q3_lo))
```

<a id="sym-1793068"></a>

## Eigen::internal::generic_pow_impl

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1398 · function

```
EIGEN_STRONG_INLINE Packet Eigen::internal::generic_pow_impl(const Packet & x,const Packet & y)
```

AST с фрагментами · строки 1398–1443

```
1399 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
1401 Объявляет — Packet e_x;
1402 Объявляет — Packet m_x = pfrexp(x, e_x);
1405 Объявляет — EIGEN_CONSTEXPR Scalar sqrt_half = Scalar(0.70710678118654752440);
1406 Объявляет — const Packet m_x_scale_mask = pcmp_lt(m_x, pset1<Packet>(sqrt_half));
1407 Записывает в m_x значение pselect(m_x_scale_mask, pmul(pset1<Packet>(Scalar(2)), m_x), m_x)
1408 Записывает в e_x значение pselect(m_x_scale_mask, psub(e_x, pset1<Packet>(Scalar(1))), e_x)
1411 Объявляет — Packet rx_hi, rx_lo;
1412 Вызывает accurate_log2<Scalar>()(m_x, rx_hi, rx_lo)
1416 Объявляет — Packet f1_hi, f1_lo, f2_hi, f2_lo;
1417 Вызывает twoprod(e_x, y, f1_hi, f1_lo)
1418 Вызывает twoprod(rx_hi, rx_lo, y, f2_hi, f2_lo)
1425 Объявляет — Packet f_hi, f_lo;
1426 Вызывает fast_twosum(f1_hi, f1_lo, f2_hi, f2_lo, f_hi, f_lo)
1429 Объявляет — Packet n_z, r_z;
1430 Вызывает absolute_split(f_hi, n_z, r_z)
1431 Записывает в r_z значение padd(r_z, f_lo)
1432 Объявляет — Packet n_r;
1433 Вызывает absolute_split(r_z, n_r, r_z)
1434 Записывает в n_z значение padd(n_z, n_r)
1441 Объявляет — const Packet e_r = fast_accurate_exp2<Scalar>()(r_z);
1442 Возвращает pldexp(e_r, n_z)
```

<a id="sym-1793069"></a>

## Eigen::internal::generic_pow

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1449 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::generic_pow(const Packet & x,const Packet & y)
```

AST с фрагментами · строки 1449–1516

```
1450 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
1452 Объявляет — const Packet cst_pos_inf = pset1<Packet>(NumTraits<Scalar>::infinity());
1453 Объявляет — const Packet cst_zero = pset1<Packet>(Scalar(0));
1454 Объявляет — const Packet cst_one = pset1<Packet>(Scalar(1));
1455 Объявляет — const Packet cst_nan = pset1<Packet>(NumTraits<Scalar>::quiet_NaN());
1457 Объявляет — const Packet abs_x = pabs(x);
1459 Объявляет — const Packet x_is_zero = pcmp_eq(x, cst_zero);
1460 Объявляет — const Packet x_is_neg = pcmp_lt(x, cst_zero);
1461 Объявляет — const Packet abs_x_is_inf = pcmp_eq(abs_x, cst_pos_inf);
1462 Объявляет — const Packet abs_x_is_one = pcmp_eq(abs_x, cst_one);
1463 Объявляет — const Packet abs_x_is_gt_one = pcmp_lt(cst_one, abs_x);
1464 Объявляет — const Packet abs_x_is_lt_one = pcmp_lt(abs_x, cst_one);
1465 Объявляет — const Packet x_is_one = pandnot(abs_x_is_one, x_is_neg);
1466 Объявляет — const Packet x_is_neg_one = pand(abs_x_is_one, x_is_neg);
1467 Объявляет — const Packet x_is_nan = pandnot(ptrue(x), pcmp_eq(x, x));
1470 Объявляет — const Packet y_is_one = pcmp_eq(y, cst_one);
1471 Объявляет — const Packet y_is_zero = pcmp_eq(y, cst_zero);
1472 Объявляет — const Packet y_is_neg = pcmp_lt(y, cst_zero);
1473 Объявляет — const Packet y_is_pos = pandnot(ptrue(y), por(y_is_zero, y_is_neg));
1474 Объявляет — const Packet y_is_nan = pandnot(ptrue(y), pcmp_eq(y, y));
1475 Объявляет — const Packet abs_y_is_inf = pcmp_eq(pabs(y), cst_pos_inf);
1476 Объявляет — EIGEN_CONSTEXPR Scalar huge_exponent = (NumTraits<Scalar>::max_exponent() * Scalar(EIGEN_LN2)) / NumTraits<Scalar>::epsilon();
1479 Объявляет — const Packet abs_y_is_huge = pcmp_le(pset1<Packet>(huge_exponent), pabs(y));
1482 Объявляет — const Packet y_is_int = pcmp_eq(pfloor(y), y);
1483 Объявляет — const Packet y_div_2 = pmul(y, pset1<Packet>(Scalar(0.5)));
1484 Объявляет — const Packet y_is_even = pcmp_eq(pround(y_div_2), y_div_2);
1487 Объявляет — const Packet invalid_negative_x = pandnot(pandnot(pandnot(x_is_neg, abs_x_is_inf), y_is_int), abs_y_is_inf);
1490 Объявляет — const Packet pow_is_one = por(por(x_is_one, y_is_zero), pand(x_is_neg_one, por(abs_y_is_inf, pandnot(y_is_even, invalid_negative_x))));
1493 Объявляет — const Packet pow_is_nan = por(invalid_negative_x, por(x_is_nan, y_is_nan));
1494 Объявляет — const Packet pow_is_zero = por(por(por(pand(x_is_zero, y_is_pos), pand(abs_x_is_inf, y_is_neg)), pand(pand(abs_x_is_lt_one, abs_y_is_huge), y_is_pos)), pand(pand(abs_x_is_gt_one, abs_y_is_huge), y_is_neg));
1500 Объявляет — const Packet pow_is_inf = por(por(por(pand(x_is_zero, y_is_neg), pand(abs_x_is_inf, y_is_pos)), pand(pand(abs_x_is_lt_one, abs_y_is_huge), y_is_neg)), pand(pand(abs_x_is_gt_one, abs_y_is_huge), y_is_pos));
1508 Объявляет — const Packet negate_pow_abs = pandnot(x_is_neg, y_is_even);
1509 Объявляет — const Packet pow_abs = generic_pow_impl(abs_x, y);
1510 Возвращает pselect(y_is_one, x, pselect(pow_is_one, cst_one, pselect(pow_is_nan, cst_nan, pselect(pow_is_inf, cst_pos_inf, pselect(pow_is_zero, cst_zero, pselect(negate_pow_abs, pnegate(pow_abs), pow_abs))))))
```

<a id="sym-1793070"></a>

## Eigen::internal::ppolevl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1561 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::ppolevl::run(const Packet & x,const typename unpacket_traits<Packet>::type coeff[])
```

AST · строки 1561–1564

```
1562 Вызывает EIGEN_STATIC_ASSERT((N > 0), YOU_MADE_A_PROGRAMMING_MISTAKE)
1563 Возвращает pmadd(ppolevl<Packet, N-1>::run(x, coeff), x, pset1<Packet>(coeff[N]))
```

<a id="sym-1793071"></a>

## Eigen::internal::ppolevl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1569 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::ppolevl::run(const Packet & x,const typename unpacket_traits<Packet>::type coeff[])
```

AST · строки 1569–1572

```
1570 Вызывает EIGEN_UNUSED_VARIABLE(x)
1571 Возвращает pset1<Packet>(coeff[0])
```

<a id="sym-1793072"></a>

## Eigen::internal::pchebevl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctions.h, строка 1630 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::pchebevl::run(Packet x,const typename unpacket_traits<Packet>::type coef[])
```

AST · строки 1630–1643

```
1631 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
1632 Объявляет — Packet b0 = pset1<Packet>(coef[0]);
1633 Объявляет — Packet b1 = pset1<Packet>(static_cast<Scalar>(0.f));
1634 Объявляет — Packet b2;
1636 Цикл — for (int i = 1; i < N; i++)
1637   Записывает в b2 значение b1
1638   Записывает в b1 значение b0
1639   Записывает в b0 значение psub(pmadd(x, b1, pset1<Packet>(coef[i])), b2)
1642 Возвращает pmul(pset1<Packet>(static_cast<Scalar>(0.5f)), psub(b0, b2))
```

<a id="sym-1793073"></a>

## Eigen::internal::pfrexp_generic

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 28 · prototype

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Packet Eigen::internal::pfrexp_generic(const Packet & a,Packet & exponent)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793033)

Комментарий исходника

```
Default implementation of pfrexp.
It is expected to be called by implementers of template<> pfrexp.
```

<a id="sym-1793074"></a>

## Eigen::internal::pfrexp_generic_get_biased_exponent

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 34 · prototype

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Packet Eigen::internal::pfrexp_generic_get_biased_exponent(const Packet & p)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793032)

Комментарий исходника

```
Extracts the biased exponent value from Packet p, and casts the results to
a floating-point Packet type. Used by pfrexp_generic. Override this if
there is no unpacket_traits<Packet>::integer_packet.
```

<a id="sym-1793075"></a>

## Eigen::internal::pldexp_generic

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 40 · prototype

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Packet Eigen::internal::pldexp_generic(const Packet & a,const Packet & exponent)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793034)

Комментарий исходника

```
Default implementation of pldexp.
It is expected to be called by implementers of template<> pldexp.
```

<a id="sym-1793076"></a>

## Eigen::internal::plog_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 46 · prototype

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::plog_float(const Packet _x)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793037)

<a id="sym-1793077"></a>

## Eigen::internal::plog2_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 52 · prototype

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::plog2_float(const Packet _x)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793038)

<a id="sym-1793078"></a>

## Eigen::internal::plog_double

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 58 · prototype

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::plog_double(const Packet _x)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793040)

<a id="sym-1793079"></a>

## Eigen::internal::plog2_double

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 64 · prototype

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::plog2_double(const Packet _x)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793041)

<a id="sym-1793080"></a>

## Eigen::internal::generic_plog1p

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 68 · prototype

```
Packet Eigen::internal::generic_plog1p(const Packet & x)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793042)

Комментарий исходника

```
\internal \returns log(1 + x)
```

<a id="sym-1793081"></a>

## Eigen::internal::generic_expm1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 72 · prototype

```
Packet Eigen::internal::generic_expm1(const Packet & x)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793043)

Комментарий исходника

```
\internal \returns exp(x)-1
```

<a id="sym-1793082"></a>

## Eigen::internal::pexp_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 78 · prototype

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::pexp_float(const Packet _x)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793044)

<a id="sym-1793083"></a>

## Eigen::internal::pexp_double

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 84 · prototype

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::pexp_double(const Packet _x)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793045)

<a id="sym-1793084"></a>

## Eigen::internal::psin_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 90 · prototype

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::psin_float(const Packet & x)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793048)

<a id="sym-1793085"></a>

## Eigen::internal::pcos_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 96 · prototype

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::pcos_float(const Packet & x)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793049)

<a id="sym-1793086"></a>

## Eigen::internal::psqrt_complex

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/GenericPacketMathFunctionsFwd.h, строка 102 · prototype

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet Eigen::internal::psqrt_complex(const Packet & a)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793050)

<a id="sym-1793087"></a>

## Eigen::half_impl::__half_raw::__half_raw

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 94 · function

```
EIGEN_DEVICE_FUNC Eigen::half_impl::__half_raw::__half_raw()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1793088"></a>

## Eigen::half_impl::__half_raw::__half_raw

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 99 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::half_impl::__half_raw::__half_raw(numext::uint16_t raw)
```

AST · строки 99–100

```
99 Инициализирует — : x(numext::bit_cast<__fp16>(raw))
99 Пустое тело функции.
```

<a id="sym-1793089"></a>

## Eigen::half_impl::__half_raw::__half_raw

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 103 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::half_impl::__half_raw::__half_raw(numext::uint16_t raw)
```

AST · строки 103–103

```
103 Инициализирует — : x(raw)
103 Пустое тело функции.
```

<a id="sym-1793090"></a>

## Eigen::half_impl::raw_uint16_to_half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 120 · prototype

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR __half_raw Eigen::half_impl::raw_uint16_to_half(numext::uint16_t x)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793166)

<a id="sym-1793091"></a>

## Eigen::half_impl::float_to_half_rtne

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 121 · prototype

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC __half_raw Eigen::half_impl::float_to_half_rtne(float ff)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793168)

<a id="sym-1793092"></a>

## Eigen::half_impl::half_to_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 122 · prototype

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC float Eigen::half_impl::half_to_float(__half_raw h)
```

[Разбор связанной реализации](symbols-1794.md#sym-1793169)

<a id="sym-1793093"></a>

## Eigen::half_impl::half_base::half_base

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 125 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::half_impl::half_base::half_base()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1793094"></a>

## Eigen::half_impl::half_base::half_base

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 126 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::half_impl::half_base::half_base(const __half_raw & h)
```

Границы Ctags · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1793095"></a>

## Eigen::half_impl::half_base::half_base

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 130 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::half_impl::half_base::half_base(const __half & h)
```

AST · строки 130–130

```
130 Записывает в x значение __half_as_ushort(h)
```

<a id="sym-1793096"></a>

## Eigen::half_impl::half_base::half_base

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 133 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::half_impl::half_base::half_base(const __half & h)
```

Границы Ctags · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1793097"></a>

## Eigen::half::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 163 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::half::half()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1793098"></a>

## Eigen::half::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 165 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::half::half(const __half_raw & h)
```

Границы Ctags · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-1793099"></a>

## Eigen::half::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 169 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::half::half(const __half & h)
```

Границы Ctags · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-1793100"></a>

## Eigen::half::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 172 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::half::half(const __half & h)
```

Границы Ctags · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1793101"></a>

## Eigen::half::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 178 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Eigen::half::half(bool b)
```

AST · строки 178–179

```
179 Инициализирует — : half_impl::half_base(half_impl::raw_uint16_to_half(b ? 0x3c00 : 0))
179 Пустое тело функции.
```

<a id="sym-1793102"></a>

## Eigen::half::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 181 · function

```
EIGEN_DEVICE_FUNC Eigen::half::half(T val)
```

AST · строки 181–182

```
182 Инициализирует — : half_impl::half_base(half_impl::float_to_half_rtne(static_cast<float>(val)))
182 Пустое тело функции.
```

<a id="sym-1793103"></a>

## Eigen::half::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 183 · function

```
EIGEN_DEVICE_FUNC Eigen::half::half(float f)
```

AST · строки 183–184

```
184 Инициализирует — : half_impl::half_base(half_impl::float_to_half_rtne(f))
184 Пустое тело функции.
```

<a id="sym-1793104"></a>

## Eigen::half::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 189 · function

```
EIGEN_DEVICE_FUNC Eigen::half::half(std::complex<RealScalar> c)
```

AST · строки 189–190

```
190 Инициализирует — : half_impl::half_base(half_impl::float_to_half_rtne(static_cast<float>(c.real())))
190 Пустое тело функции.
```

<a id="sym-1793105"></a>

## Eigen::half::operator float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 192 · function

```
EIGEN_DEVICE_FUNC Eigen::half::operator float() const
```

Возвращает результат half_impl::half_to_float с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 192–194

```
193 Возвращает half_impl::half_to_float(*this)
```

<a id="sym-1793106"></a>

## Eigen::half::operator __half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 197 · function

```
EIGEN_DEVICE_FUNC Eigen::half::operator __half() const
```

Границы Ctags · строки 197–201

```
198 Объявляет — ::__half_raw hr;
199 Записывает в hr.x значение x
200 Возвращает __half(hr)
```

<a id="sym-1793107"></a>

## std::numeric_limits::Eigen::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 234 · function

```
std::numeric_limits::Eigen::half(min)
```

Возвращает результат Eigen::half_impl::raw_uint16_to_half с аргументами 0x400. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает Eigen::half_impl::raw_uint16_to_half(0x400)
```

<a id="sym-1793108"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 235 · function

```
Eigen::half std::numeric_limits::lowest()
```

Возвращает результат Eigen::half_impl::raw_uint16_to_half с аргументами 0xfbff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает Eigen::half_impl::raw_uint16_to_half(0xfbff)
```

<a id="sym-1793109"></a>

## std::numeric_limits::Eigen::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 236 · function

```
std::numeric_limits::Eigen::half(max)
```

Возвращает результат Eigen::half_impl::raw_uint16_to_half с аргументами 0x7bff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает Eigen::half_impl::raw_uint16_to_half(0x7bff)
```

<a id="sym-1793110"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 237 · function

```
Eigen::half std::numeric_limits::epsilon()
```

Возвращает результат Eigen::half_impl::raw_uint16_to_half с аргументами 0x0800. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает Eigen::half_impl::raw_uint16_to_half(0x0800)
```

<a id="sym-1793111"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 238 · function

```
Eigen::half std::numeric_limits::round_error()
```

Возвращает результат Eigen::half с аргументами 0.5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает Eigen::half(0.5)
```

<a id="sym-1793112"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 239 · function

```
Eigen::half std::numeric_limits::infinity()
```

Возвращает результат Eigen::half_impl::raw_uint16_to_half с аргументами 0x7c00. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает Eigen::half_impl::raw_uint16_to_half(0x7c00)
```

<a id="sym-1793113"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 240 · function

```
Eigen::half std::numeric_limits::quiet_NaN()
```

Возвращает результат Eigen::half_impl::raw_uint16_to_half с аргументами 0x7e00. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает Eigen::half_impl::raw_uint16_to_half(0x7e00)
```

<a id="sym-1793114"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 241 · function

```
Eigen::half std::numeric_limits::signaling_NaN()
```

Возвращает результат Eigen::half_impl::raw_uint16_to_half с аргументами 0x7d00. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает Eigen::half_impl::raw_uint16_to_half(0x7d00)
```

<a id="sym-1793115"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 242 · function

```
Eigen::half std::numeric_limits::denorm_min()
```

Возвращает результат Eigen::half_impl::raw_uint16_to_half с аргументами 0x1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает Eigen::half_impl::raw_uint16_to_half(0x1)
```

<a id="sym-1793116"></a>

## Eigen::half_impl::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 276 · function

```
EIGEN_STRONG_INLINE __device__ half Eigen::half_impl::operator +(const half & a,const half & b)
```

AST · строки 276–282

```
277 Ветка препроцессора — #if defined(EIGEN_CUDA_SDK_VER) && EIGEN_CUDA_SDK_VER >= 90000
278   Возвращает __hadd(::__half(a), ::__half(b))
279   Ветка препроцессора — #else
280     Возвращает __hadd(a, b)
```

<a id="sym-1793117"></a>

## Eigen::half_impl::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 283 · function

```
EIGEN_STRONG_INLINE __device__ half Eigen::half_impl::operator *(const half & a,const half & b)
```

Возвращает результат __hmul с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–285

```
284 Возвращает __hmul(a, b)
```

<a id="sym-1793118"></a>

## Eigen::half_impl::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 286 · function

```
EIGEN_STRONG_INLINE __device__ half Eigen::half_impl::operator -(const half & a,const half & b)
```

Возвращает результат __hsub с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–288

```
287 Возвращает __hsub(a, b)
```

<a id="sym-1793119"></a>

## Eigen::half_impl::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 289 · function

```
EIGEN_STRONG_INLINE __device__ half Eigen::half_impl::operator /(const half & a,const half & b)
```

AST · строки 289–297

```
290 Ветка препроцессора — #if defined(EIGEN_CUDA_SDK_VER) && EIGEN_CUDA_SDK_VER >= 90000
291   Возвращает __hdiv(a, b)
292   Ветка препроцессора — #else
293     Объявляет — float num = __half2float(a);
294     Объявляет — float denom = __half2float(b);
295     Возвращает __float2half(num / denom)
```

<a id="sym-1793120"></a>

## Eigen::half_impl::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 298 · function

```
EIGEN_STRONG_INLINE __device__ half Eigen::half_impl::operator -(const half & a)
```

Возвращает результат __hneg с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–300

```
299 Возвращает __hneg(a)
```

<a id="sym-1793121"></a>

## Eigen::half_impl::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 301 · function

```
EIGEN_STRONG_INLINE __device__ half & Eigen::half_impl::operator +=(half & a,const half & b)
```

Границы Ctags · строки 301–304

```
302 Записывает в a значение a + b
303 Возвращает a
```

<a id="sym-1793122"></a>

## Eigen::half_impl::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 305 · function

```
EIGEN_STRONG_INLINE __device__ half & Eigen::half_impl::operator *=(half & a,const half & b)
```

Границы Ctags · строки 305–308

```
306 Записывает в a значение a * b
307 Возвращает a
```

<a id="sym-1793123"></a>

## Eigen::half_impl::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 309 · function

```
EIGEN_STRONG_INLINE __device__ half & Eigen::half_impl::operator -=(half & a,const half & b)
```

Границы Ctags · строки 309–312

```
310 Записывает в a значение a - b
311 Возвращает a
```

<a id="sym-1793124"></a>

## Eigen::half_impl::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 313 · function

```
EIGEN_STRONG_INLINE __device__ half & Eigen::half_impl::operator /=(half & a,const half & b)
```

Границы Ctags · строки 313–316

```
314 Записывает в a значение a / b
315 Возвращает a
```

<a id="sym-1793125"></a>

## Eigen::half_impl::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 317 · function

```
EIGEN_STRONG_INLINE __device__ bool Eigen::half_impl::operator ==(const half & a,const half & b)
```

Возвращает результат __heq с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–319

```
318 Возвращает __heq(a, b)
```

<a id="sym-1793126"></a>

## Eigen::half_impl::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 320 · function

```
EIGEN_STRONG_INLINE __device__ bool Eigen::half_impl::operator !=(const half & a,const half & b)
```

Возвращает результат __hne с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–322

```
321 Возвращает __hne(a, b)
```

<a id="sym-1793127"></a>

## Eigen::half_impl::operator <

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 323 · function

```
EIGEN_STRONG_INLINE __device__ bool Eigen::half_impl::operator <(const half & a,const half & b)
```

Возвращает результат __hlt с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–325

```
324 Возвращает __hlt(a, b)
```

<a id="sym-1793128"></a>

## Eigen::half_impl::operator <=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 326 · function

```
EIGEN_STRONG_INLINE __device__ bool Eigen::half_impl::operator <=(const half & a,const half & b)
```

Возвращает результат __hle с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–328

```
327 Возвращает __hle(a, b)
```

<a id="sym-1793129"></a>

## Eigen::half_impl::operator >

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 329 · function

```
EIGEN_STRONG_INLINE __device__ bool Eigen::half_impl::operator >(const half & a,const half & b)
```

Возвращает результат __hgt с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–331

```
330 Возвращает __hgt(a, b)
```

<a id="sym-1793130"></a>

## Eigen::half_impl::operator >=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 332 · function

```
EIGEN_STRONG_INLINE __device__ bool Eigen::half_impl::operator >=(const half & a,const half & b)
```

Возвращает результат __hge с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–334

```
333 Возвращает __hge(a, b)
```

<a id="sym-1793131"></a>

## Eigen::half_impl::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 338 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator +(const half & a,const half & b)
```

AST · строки 338–340

```
339 Возвращает half(vaddh_f16(a.x, b.x))
```

<a id="sym-1793132"></a>

## Eigen::half_impl::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 341 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator *(const half & a,const half & b)
```

AST · строки 341–343

```
342 Возвращает half(vmulh_f16(a.x, b.x))
```

<a id="sym-1793133"></a>

## Eigen::half_impl::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 344 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator -(const half & a,const half & b)
```

AST · строки 344–346

```
345 Возвращает half(vsubh_f16(a.x, b.x))
```

<a id="sym-1793134"></a>

## Eigen::half_impl::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 347 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator /(const half & a,const half & b)
```

AST · строки 347–349

```
348 Возвращает half(vdivh_f16(a.x, b.x))
```

<a id="sym-1793135"></a>

## Eigen::half_impl::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 350 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator -(const half & a)
```

AST · строки 350–352

```
351 Возвращает half(vnegh_f16(a.x))
```

<a id="sym-1793136"></a>

## Eigen::half_impl::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 353 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half & Eigen::half_impl::operator +=(half & a,const half & b)
```

Границы Ctags · строки 353–356

```
354 Записывает в a значение half(vaddh_f16(a.x, b.x))
355 Возвращает a
```

<a id="sym-1793137"></a>

## Eigen::half_impl::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 357 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half & Eigen::half_impl::operator *=(half & a,const half & b)
```

Границы Ctags · строки 357–360

```
358 Записывает в a значение half(vmulh_f16(a.x, b.x))
359 Возвращает a
```

<a id="sym-1793138"></a>

## Eigen::half_impl::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 361 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half & Eigen::half_impl::operator -=(half & a,const half & b)
```

Границы Ctags · строки 361–364

```
362 Записывает в a значение half(vsubh_f16(a.x, b.x))
363 Возвращает a
```

<a id="sym-1793139"></a>

## Eigen::half_impl::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 365 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half & Eigen::half_impl::operator /=(half & a,const half & b)
```

Границы Ctags · строки 365–368

```
366 Записывает в a значение half(vdivh_f16(a.x, b.x))
367 Возвращает a
```

<a id="sym-1793140"></a>

## Eigen::half_impl::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 369 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator ==(const half & a,const half & b)
```

Возвращает результат vceqh_f16 с аргументами a.x, b.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–371

```
370 Возвращает vceqh_f16(a.x, b.x)
```

<a id="sym-1793141"></a>

## Eigen::half_impl::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 372 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator !=(const half & a,const half & b)
```

AST · строки 372–374

```
373 Возвращает !vceqh_f16(a.x, b.x)
```

<a id="sym-1793142"></a>

## Eigen::half_impl::operator <

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 375 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator <(const half & a,const half & b)
```

Возвращает результат vclth_f16 с аргументами a.x, b.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–377

```
376 Возвращает vclth_f16(a.x, b.x)
```

<a id="sym-1793143"></a>

## Eigen::half_impl::operator <=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 378 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator <=(const half & a,const half & b)
```

Возвращает результат vcleh_f16 с аргументами a.x, b.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–380

```
379 Возвращает vcleh_f16(a.x, b.x)
```

<a id="sym-1793144"></a>

## Eigen::half_impl::operator >

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 381 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator >(const half & a,const half & b)
```

Возвращает результат vcgth_f16 с аргументами a.x, b.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–383

```
382 Возвращает vcgth_f16(a.x, b.x)
```

<a id="sym-1793145"></a>

## Eigen::half_impl::operator >=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 384 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator >=(const half & a,const half & b)
```

Возвращает результат vcgeh_f16 с аргументами a.x, b.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–386

```
385 Возвращает vcgeh_f16(a.x, b.x)
```

<a id="sym-1793146"></a>

## Eigen::half_impl::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 405 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator +(const half & a,const half & b)
```

AST · строки 405–407

```
406 Возвращает half(float(a) + float(b))
```

<a id="sym-1793147"></a>

## Eigen::half_impl::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 408 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator *(const half & a,const half & b)
```

AST · строки 408–410

```
409 Возвращает half(float(a) * float(b))
```

<a id="sym-1793148"></a>

## Eigen::half_impl::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 411 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator -(const half & a,const half & b)
```

AST · строки 411–413

```
412 Возвращает half(float(a) - float(b))
```

<a id="sym-1793149"></a>

## Eigen::half_impl::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 414 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator /(const half & a,const half & b)
```

AST · строки 414–416

```
415 Возвращает half(float(a) / float(b))
```

<a id="sym-1793150"></a>

## Eigen::half_impl::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 417 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator -(const half & a)
```

AST · строки 417–421

```
418 Объявляет — half result;
419 Записывает в result.x значение a.x ^ 0x8000
420 Возвращает result
```

<a id="sym-1793151"></a>

## Eigen::half_impl::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 422 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half & Eigen::half_impl::operator +=(half & a,const half & b)
```

Границы Ctags · строки 422–425

```
423 Записывает в a значение half(float(a) + float(b))
424 Возвращает a
```

<a id="sym-1793152"></a>

## Eigen::half_impl::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 426 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half & Eigen::half_impl::operator *=(half & a,const half & b)
```

Границы Ctags · строки 426–429

```
427 Записывает в a значение half(float(a) * float(b))
428 Возвращает a
```

<a id="sym-1793153"></a>

## Eigen::half_impl::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 430 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half & Eigen::half_impl::operator -=(half & a,const half & b)
```

Границы Ctags · строки 430–433

```
431 Записывает в a значение half(float(a) - float(b))
432 Возвращает a
```

<a id="sym-1793154"></a>

## Eigen::half_impl::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 434 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half & Eigen::half_impl::operator /=(half & a,const half & b)
```

Границы Ctags · строки 434–437

```
435 Записывает в a значение half(float(a) / float(b))
436 Возвращает a
```

<a id="sym-1793155"></a>

## Eigen::half_impl::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 438 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator ==(const half & a,const half & b)
```

AST · строки 438–440

```
439 Возвращает numext::equal_strict(float(a),float(b))
```

<a id="sym-1793156"></a>

## Eigen::half_impl::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 441 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator !=(const half & a,const half & b)
```

AST · строки 441–443

```
442 Возвращает numext::not_equal_strict(float(a), float(b))
```

<a id="sym-1793157"></a>

## Eigen::half_impl::operator <

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 444 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator <(const half & a,const half & b)
```

AST · строки 444–446

```
445 Возвращает float(a) < float(b)
```

<a id="sym-1793158"></a>

## Eigen::half_impl::operator <=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 447 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator <=(const half & a,const half & b)
```

AST · строки 447–449

```
448 Возвращает float(a) <= float(b)
```

<a id="sym-1793159"></a>

## Eigen::half_impl::operator >

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 450 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator >(const half & a,const half & b)
```

AST · строки 450–452

```
451 Возвращает float(a) > float(b)
```

<a id="sym-1793160"></a>

## Eigen::half_impl::operator >=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 453 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::half_impl::operator >=(const half & a,const half & b)
```

AST · строки 453–455

```
454 Возвращает float(a) >= float(b)
```

<a id="sym-1793161"></a>

## Eigen::half_impl::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 464 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator /(const half & a,Index b)
```

AST · строки 464–466

```
465 Возвращает half(static_cast<float>(a) / static_cast<float>(b))
```

<a id="sym-1793162"></a>

## Eigen::half_impl::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 468 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator ++(half & a)
```

AST · строки 468–471

```
469 Обновляет a операцией += с half(1)
470 Возвращает a
```

<a id="sym-1793163"></a>

## Eigen::half_impl::operator --

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 473 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator --(half & a)
```

AST · строки 473–476

```
474 Обновляет a операцией -= с half(1)
475 Возвращает a
```

<a id="sym-1793164"></a>

## Eigen::half_impl::operator ++

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 478 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator ++(half & a,int)
```

AST · строки 478–482

```
479 Объявляет — half original_value = a;
480 Операция — ++a
481 Возвращает original_value
```

<a id="sym-1793165"></a>

## Eigen::half_impl::operator --

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 484 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::operator --(half & a,int)
```

AST · строки 484–488

```
485 Объявляет — half original_value = a;
486 Операция — --a
487 Возвращает original_value
```

<a id="sym-1793166"></a>

## Eigen::half_impl::raw_uint16_to_half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 495 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR __half_raw Eigen::half_impl::raw_uint16_to_half(numext::uint16_t x)
```

AST · строки 495–509

```
502 Ветка препроцессора — #if defined(EIGEN_HAS_GPU_FP16)
503   Объявляет — __half_raw h;
504   Записывает в h.x значение x
505   Возвращает h
506   Ветка препроцессора — #else
507     Возвращает __half_raw(x)
```

<a id="sym-1793167"></a>

## Eigen::half_impl::raw_half_as_uint16

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 511 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC numext::uint16_t Eigen::half_impl::raw_half_as_uint16(const __half_raw & h)
```

Границы Ctags · строки 511–522

```
515 Ветка препроцессора — #if defined(EIGEN_HAS_ARM64_FP16_SCALAR_ARITHMETIC)
516   Возвращает numext::bit_cast<numext::uint16_t>(h.x)
517   Ветка препроцессора — #elif defined(SYCL_DEVICE_ONLY)
518     Возвращает numext::bit_cast<numext::uint16_t>(h)
519     Ветка препроцессора — #else
520       Возвращает h.x
```

<a id="sym-1793168"></a>

## Eigen::half_impl::float_to_half_rtne

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 529 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC __half_raw Eigen::half_impl::float_to_half_rtne(float ff)
```

AST · строки 529–591

```
530 Ветка препроцессора — #if (defined(EIGEN_HAS_CUDA_FP16) && defined(EIGEN_CUDA_ARCH) && EIGEN_CUDA_ARCH >= 300) || \
532   Объявляет — __half tmp_ff = __float2half(ff);
533   Возвращает *(__half_raw*)&tmp_ff
535   Ветка препроцессора — #elif defined(EIGEN_HAS_FP16_C)
536     Объявляет — __half_raw h;
537     Записывает в h.x значение _cvtss_sh(ff, 0)
538     Возвращает h
540     Ветка препроцессора — #elif defined(EIGEN_HAS_ARM64_FP16_SCALAR_ARITHMETIC)
541       Объявляет — __half_raw h;
542       Записывает в h.x значение static_cast<__fp16>(ff)
543       Возвращает h
545       Ветка препроцессора — #else
546         Объявляет — float32_bits f;
546         Записывает в f.f значение ff
548         Объявляет — const float32_bits f32infty = { 255 << 23 };
549         Объявляет — const float32_bits f16max = { (127 + 16) << 23 };
550         Объявляет — const float32_bits denorm_magic = { ((127 - 15) + (23 - 10) + 1) << 23 };
551         Объявляет — unsigned int sign_mask = 0x80000000u;
552         Объявляет — __half_raw o;
553         Записывает в o.x значение static_cast<numext::uint16_t>(0x0u)
555         Объявляет — unsigned int sign = f.u & sign_mask;
556         Обновляет f.u операцией ^= с sign
563         Если (f.u >= f16max.u)
564           Записывает в o.x значение (f.u > f32infty.u) ? 0x7e00 : 0x7c00
565         Иначе
566           Если (f.u < (113 << 23))
570             Обновляет f.f операцией += с denorm_magic.f
573             Записывает в o.x значение static_cast<numext::uint16_t>(f.u - denorm_magic.u)
574           Иначе
575             Объявляет — unsigned int mant_odd = (f.u >> 13) & 1;
580             Обновляет f.u операцией += с 0xc8000fffU
582             Обновляет f.u операцией += с mant_odd
584             Записывает в o.x значение static_cast<numext::uint16_t>(f.u >> 13)
588         Обновляет o.x операцией |= с static_cast<numext::uint16_t>(sign >> 16)
589         Возвращает o
```

<a id="sym-1793169"></a>

## Eigen::half_impl::half_to_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 593 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC float Eigen::half_impl::half_to_float(__half_raw h)
```

AST · строки 593–621

```
594 Ветка препроцессора — #if (defined(EIGEN_HAS_CUDA_FP16) && defined(EIGEN_CUDA_ARCH) && EIGEN_CUDA_ARCH >= 300) || \
596   Возвращает __half2float(h)
597   Ветка препроцессора — #elif defined(EIGEN_HAS_FP16_C)
598     Возвращает _cvtsh_ss(h.x)
599     Ветка препроцессора — #elif defined(EIGEN_HAS_ARM64_FP16_SCALAR_ARITHMETIC)
600       Возвращает static_cast<float>(h.x)
601       Ветка препроцессора — #else
602         Объявляет — const float32_bits magic = { 113 << 23 };
603         Объявляет — const unsigned int shifted_exp = 0x7c00 << 13;
604         Объявляет — float32_bits o;
606         Записывает в o.u значение (h.x & 0x7fff) << 13
607         Объявляет — unsigned int exp = shifted_exp & o.u;
608         Обновляет o.u операцией += с (127 - 15) << 23
611         Если (exp == shifted_exp)
612           Обновляет o.u операцией += с (128 - 16) << 23
613         Иначе
613           Если (exp == 0)
614             Обновляет o.u операцией += с 1 << 23
615             Обновляет o.f операцией -= с magic.f
618         Обновляет o.u операцией |= с (h.x & 0x8000) << 16
619         Возвращает o.f
```

<a id="sym-1793170"></a>

## Eigen::half_impl::abs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 646 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::abs(const half & a)
```

AST · строки 646–654

```
647 Ветка препроцессора — #if defined(EIGEN_HAS_ARM64_FP16_SCALAR_ARITHMETIC)
648   Возвращает half(vabsh_f16(a.x))
649   Ветка препроцессора — #else
650     Объявляет — half result;
651     Записывает в result.x значение a.x & 0x7FFF
652     Возвращает result
```

<a id="sym-1793171"></a>

## Eigen::half_impl::exp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 655 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::exp(const half & a)
```

AST · строки 655–662

```
656 Ветка препроцессора — #if (EIGEN_CUDA_SDK_VER >= 80000 && defined EIGEN_CUDA_ARCH && EIGEN_CUDA_ARCH >= 530) || \
658   Возвращает half(hexp(a))
659   Ветка препроцессора — #else
660     Возвращает half(::expf(float(a)))
```

<a id="sym-1793172"></a>

## Eigen::half_impl::expm1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 663 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::expm1(const half & a)
```

AST · строки 663–665

```
664 Возвращает half(numext::expm1(float(a)))
```

<a id="sym-1793173"></a>

## Eigen::half_impl::log

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 666 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::log(const half & a)
```

AST · строки 666–673

```
667 Ветка препроцессора — #if (defined(EIGEN_HAS_CUDA_FP16) && EIGEN_CUDA_SDK_VER >= 80000 && defined(EIGEN_CUDA_ARCH) && EIGEN_CUDA_ARCH >= 530) || \
669   Возвращает half(::hlog(a))
670   Ветка препроцессора — #else
671     Возвращает half(::logf(float(a)))
```

<a id="sym-1793174"></a>

## Eigen::half_impl::log1p

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 674 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::log1p(const half & a)
```

AST · строки 674–676

```
675 Возвращает half(numext::log1p(float(a)))
```

<a id="sym-1793175"></a>

## Eigen::half_impl::log10

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 677 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::log10(const half & a)
```

AST · строки 677–679

```
678 Возвращает half(::log10f(float(a)))
```

<a id="sym-1793176"></a>

## Eigen::half_impl::log2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 680 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::log2(const half & a)
```

AST · строки 680–682

```
681 Возвращает half(static_cast<float>(EIGEN_LOG2E) * ::logf(float(a)))
```

<a id="sym-1793177"></a>

## Eigen::half_impl::sqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 684 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::sqrt(const half & a)
```

AST · строки 684–691

```
685 Ветка препроцессора — #if (EIGEN_CUDA_SDK_VER >= 80000 && defined EIGEN_CUDA_ARCH && EIGEN_CUDA_ARCH >= 530) || \
687   Возвращает half(hsqrt(a))
688   Ветка препроцессора — #else
689     Возвращает half(::sqrtf(float(a)))
```

<a id="sym-1793178"></a>

## Eigen::half_impl::pow

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 692 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::pow(const half & a,const half & b)
```

AST · строки 692–694

```
693 Возвращает half(::powf(float(a), float(b)))
```

<a id="sym-1793179"></a>

## Eigen::half_impl::sin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 695 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::sin(const half & a)
```

AST · строки 695–697

```
696 Возвращает half(::sinf(float(a)))
```

<a id="sym-1793180"></a>

## Eigen::half_impl::cos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 698 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::cos(const half & a)
```

AST · строки 698–700

```
699 Возвращает half(::cosf(float(a)))
```

<a id="sym-1793181"></a>

## Eigen::half_impl::tan

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 701 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::tan(const half & a)
```

AST · строки 701–703

```
702 Возвращает half(::tanf(float(a)))
```

<a id="sym-1793182"></a>

## Eigen::half_impl::tanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 704 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::tanh(const half & a)
```

AST · строки 704–706

```
705 Возвращает half(::tanhf(float(a)))
```

<a id="sym-1793183"></a>

## Eigen::half_impl::asin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 707 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::asin(const half & a)
```

AST · строки 707–709

```
708 Возвращает half(::asinf(float(a)))
```

<a id="sym-1793184"></a>

## Eigen::half_impl::acos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 710 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::acos(const half & a)
```

AST · строки 710–712

```
711 Возвращает half(::acosf(float(a)))
```

<a id="sym-1793185"></a>

## Eigen::half_impl::floor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 713 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::floor(const half & a)
```

AST · строки 713–720

```
714 Ветка препроцессора — #if (EIGEN_CUDA_SDK_VER >= 80000 && defined EIGEN_CUDA_ARCH && EIGEN_CUDA_ARCH >= 300) || \
716   Возвращает half(hfloor(a))
717   Ветка препроцессора — #else
718     Возвращает half(::floorf(float(a)))
```

<a id="sym-1793186"></a>

## Eigen::half_impl::ceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 721 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::ceil(const half & a)
```

AST · строки 721–728

```
722 Ветка препроцессора — #if (EIGEN_CUDA_SDK_VER >= 80000 && defined EIGEN_CUDA_ARCH && EIGEN_CUDA_ARCH >= 300) || \
724   Возвращает half(hceil(a))
725   Ветка препроцессора — #else
726     Возвращает half(::ceilf(float(a)))
```

<a id="sym-1793187"></a>

## Eigen::half_impl::rint

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 729 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::rint(const half & a)
```

AST · строки 729–731

```
730 Возвращает half(::rintf(float(a)))
```

<a id="sym-1793188"></a>

## Eigen::half_impl::round

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 732 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::round(const half & a)
```

AST · строки 732–734

```
733 Возвращает half(::roundf(float(a)))
```

<a id="sym-1793189"></a>

## Eigen::half_impl::fmod

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 735 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC half Eigen::half_impl::fmod(const half & a,const half & b)
```

AST · строки 735–737

```
736 Возвращает half(::fmodf(float(a), float(b)))
```

<a id="sym-1793190"></a>

## Eigen::half_impl::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 739 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half_impl::half(min)
```

Границы Ctags · строки 739–748

```
740 Ветка препроцессора — #if (defined(EIGEN_HAS_CUDA_FP16) && defined(EIGEN_CUDA_ARCH) && EIGEN_CUDA_ARCH >= 530) || \
742   Возвращает __hlt(b, a) ? b : a
743   Ветка препроцессора — #else
744     Объявляет — const float f1 = static_cast<float>(a);
745     Объявляет — const float f2 = static_cast<float>(b);
746     Возвращает f2 < f1 ? b : a
```

<a id="sym-1793191"></a>

## Eigen::half_impl::half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 749 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half_impl::half(max)
```

Границы Ctags · строки 749–758

```
750 Ветка препроцессора — #if (defined(EIGEN_HAS_CUDA_FP16) && defined(EIGEN_CUDA_ARCH) && EIGEN_CUDA_ARCH >= 530) || \
752   Возвращает __hlt(a, b) ? b : a
753   Ветка препроцессора — #else
754     Объявляет — const float f1 = static_cast<float>(a);
755     Объявляет — const float f2 = static_cast<float>(b);
756     Возвращает f1 < f2 ? b : a
```

<a id="sym-1793192"></a>

## Eigen::half_impl::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 761 · function

```
EIGEN_ALWAYS_INLINE std::ostream & Eigen::half_impl::operator <<(std::ostream & os,const half & v)
```

Границы Ctags · строки 761–764

```
762 Операция — os << static_cast<float>(v)
763 Возвращает os
```

<a id="sym-1793193"></a>

## Eigen::internal::random_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 777 · function

```
half Eigen::internal::random_default_impl::run(const half & x,const half & y)
```

AST · строки 777–780

```
779 Возвращает x + (y-x) * half(float(std::rand()) / float(RAND_MAX))
```

<a id="sym-1793194"></a>

## Eigen::internal::random_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 781 · function

```
half Eigen::internal::random_default_impl::run()
```

AST · строки 781–784

```
783 Возвращает run(half(-1.f), half(1.f))
```

<a id="sym-1793195"></a>

## Eigen::NumTraits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 801 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::half Eigen::NumTraits::epsilon()
```

Возвращает результат half_impl::raw_uint16_to_half с аргументами 0x0800. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 801–803

```
802 Возвращает half_impl::raw_uint16_to_half(0x0800)
```

<a id="sym-1793196"></a>

## Eigen::NumTraits::dummy_precision

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 804 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::half Eigen::NumTraits::dummy_precision()
```

Возвращает результат half_impl::raw_uint16_to_half с аргументами 0x211f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–806

```
805 Возвращает half_impl::raw_uint16_to_half(0x211f)
```

<a id="sym-1793197"></a>

## Eigen::NumTraits::highest

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 807 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::half Eigen::NumTraits::highest()
```

Возвращает результат half_impl::raw_uint16_to_half с аргументами 0x7bff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–809

```
808 Возвращает half_impl::raw_uint16_to_half(0x7bff)
```

<a id="sym-1793198"></a>

## Eigen::NumTraits::lowest

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 810 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::half Eigen::NumTraits::lowest()
```

Возвращает результат half_impl::raw_uint16_to_half с аргументами 0xfbff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–812

```
811 Возвращает half_impl::raw_uint16_to_half(0xfbff)
```

<a id="sym-1793199"></a>

## Eigen::NumTraits::infinity

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 813 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::half Eigen::NumTraits::infinity()
```

Возвращает результат half_impl::raw_uint16_to_half с аргументами 0x7c00. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–815

```
814 Возвращает half_impl::raw_uint16_to_half(0x7c00)
```

<a id="sym-1793200"></a>

## Eigen::NumTraits::quiet_NaN

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 816 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_STRONG_INLINE Eigen::half Eigen::NumTraits::quiet_NaN()
```

Возвращает результат half_impl::raw_uint16_to_half с аргументами 0x7e00. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–818

```
817 Возвращает half_impl::raw_uint16_to_half(0x7e00)
```

<a id="sym-1793201"></a>

## Eigen::numext::bit_cast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 850 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Eigen::half Eigen::numext::bit_cast(const uint16_t & src)
```

Границы Ctags · строки 850–852

```
851 Возвращает Eigen::half(Eigen::half_impl::raw_uint16_to_half(src))
```

<a id="sym-1793202"></a>

## Eigen::numext::bit_cast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 855 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC uint16_t Eigen::numext::bit_cast(const Eigen::half & src)
```

Возвращает результат Eigen::half_impl::raw_half_as_uint16 с аргументами src. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 855–857

```
856 Возвращает Eigen::half_impl::raw_half_as_uint16(src)
```

<a id="sym-1793203"></a>

## __shfl_sync

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 878 · function

```
__device__ EIGEN_STRONG_INLINE Eigen::half __shfl_sync(unsigned mask,Eigen::half var,int srcLane,int width=warpSize)
```

Границы Ctags · строки 878–881

```
879 Объявляет — const __half h = var;
880 Возвращает static_cast<Eigen::half>(__shfl_sync(mask, h, srcLane, width))
```

<a id="sym-1793204"></a>

## __shfl_up_sync

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 883 · function

```
__device__ EIGEN_STRONG_INLINE Eigen::half __shfl_up_sync(unsigned mask,Eigen::half var,unsigned int delta,int width=warpSize)
```

Границы Ctags · строки 883–886

```
884 Объявляет — const __half h = var;
885 Возвращает static_cast<Eigen::half>(__shfl_up_sync(mask, h, delta, width))
```

<a id="sym-1793205"></a>

## __shfl_down_sync

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 888 · function

```
__device__ EIGEN_STRONG_INLINE Eigen::half __shfl_down_sync(unsigned mask,Eigen::half var,unsigned int delta,int width=warpSize)
```

Границы Ctags · строки 888–891

```
889 Объявляет — const __half h = var;
890 Возвращает static_cast<Eigen::half>(__shfl_down_sync(mask, h, delta, width))
```

<a id="sym-1793206"></a>

## __shfl_xor_sync

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 893 · function

```
__device__ EIGEN_STRONG_INLINE Eigen::half __shfl_xor_sync(unsigned mask,Eigen::half var,int laneMask,int width=warpSize)
```

Границы Ctags · строки 893–896

```
894 Объявляет — const __half h = var;
895 Возвращает static_cast<Eigen::half>(__shfl_xor_sync(mask, h, laneMask, width))
```

<a id="sym-1793207"></a>

## __shfl

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 900 · function

```
__device__ EIGEN_STRONG_INLINE Eigen::half __shfl(Eigen::half var,int srcLane,int width=warpSize)
```

Границы Ctags · строки 900–903

```
901 Объявляет — const int ivar = static_cast<int>(Eigen::numext::bit_cast<Eigen::numext::uint16_t>(var));
902 Возвращает Eigen::numext::bit_cast<Eigen::half>(static_cast<Eigen::numext::uint16_t>(__shfl(ivar, srcLane, width)))
```

<a id="sym-1793208"></a>

## __shfl_up

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 905 · function

```
__device__ EIGEN_STRONG_INLINE Eigen::half __shfl_up(Eigen::half var,unsigned int delta,int width=warpSize)
```

Границы Ctags · строки 905–908

```
906 Объявляет — const int ivar = static_cast<int>(Eigen::numext::bit_cast<Eigen::numext::uint16_t>(var));
907 Возвращает Eigen::numext::bit_cast<Eigen::half>(static_cast<Eigen::numext::uint16_t>(__shfl_up(ivar, delta, width)))
```

<a id="sym-1793209"></a>

## __shfl_down

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 910 · function

```
__device__ EIGEN_STRONG_INLINE Eigen::half __shfl_down(Eigen::half var,unsigned int delta,int width=warpSize)
```

Границы Ctags · строки 910–913

```
911 Объявляет — const int ivar = static_cast<int>(Eigen::numext::bit_cast<Eigen::numext::uint16_t>(var));
912 Возвращает Eigen::numext::bit_cast<Eigen::half>(static_cast<Eigen::numext::uint16_t>(__shfl_down(ivar, delta, width)))
```

<a id="sym-1793210"></a>

## __shfl_xor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 915 · function

```
__device__ EIGEN_STRONG_INLINE Eigen::half __shfl_xor(Eigen::half var,int laneMask,int width=warpSize)
```

Границы Ctags · строки 915–918

```
916 Объявляет — const int ivar = static_cast<int>(Eigen::numext::bit_cast<Eigen::numext::uint16_t>(var));
917 Возвращает Eigen::numext::bit_cast<Eigen::half>(static_cast<Eigen::numext::uint16_t>(__shfl_xor(ivar, laneMask, width)))
```

<a id="sym-1793211"></a>

## __ldg

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 926 · function

```
EIGEN_STRONG_INLINE __device__ Eigen::half __ldg(const Eigen::half * ptr)
```

Границы Ctags · строки 926–928

```
927 Возвращает Eigen::half_impl::raw_uint16_to_half(__ldg(reinterpret_cast<const Eigen::numext::uint16_t*>(ptr)))
```

<a id="sym-1793212"></a>

## std::hash::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/Half.h, строка 935 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE std::size_t std::hash::operator ()(const Eigen::half & a) const
```

Границы Ctags · строки 935–937

```
936 Возвращает static_cast<std::size_t>(Eigen::numext::bit_cast<Eigen::numext::uint16_t>(a))
```

<a id="sym-1793213"></a>

## Eigen::internal::scalar_cast_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/TypeCasting.h, строка 22 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::scalar_cast_op::operator () (const float & a) const
```

Границы Ctags · строки 22–29

```
23 Ветка препроцессора — #if (defined(EIGEN_HAS_CUDA_FP16) && defined(EIGEN_CUDA_ARCH) && EIGEN_CUDA_ARCH >= 300) || \
25   Возвращает __float2half(a)
26   Ветка препроцессора — #else
27     Возвращает Eigen::half(a)
```

<a id="sym-1793214"></a>

## Eigen::internal::scalar_cast_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/TypeCasting.h, строка 41 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::scalar_cast_op::operator () (const int & a) const
```

Границы Ctags · строки 41–48

```
42 Ветка препроцессора — #if (defined(EIGEN_HAS_CUDA_FP16) && defined(EIGEN_CUDA_ARCH) && EIGEN_CUDA_ARCH >= 300) || \
44   Возвращает __float2half(static_cast<float>(a))
45   Ветка препроцессора — #else
46     Возвращает Eigen::half(static_cast<float>(a))
```

<a id="sym-1793215"></a>

## Eigen::internal::scalar_cast_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/TypeCasting.h, строка 60 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::scalar_cast_op::operator () (const Eigen::half & a) const
```

AST · строки 60–67

```
61 Ветка препроцессора — #if (defined(EIGEN_HAS_CUDA_FP16) && defined(EIGEN_CUDA_ARCH) && EIGEN_CUDA_ARCH >= 300) || \
63   Возвращает __half2float(a)
64   Ветка препроцессора — #else
65     Возвращает static_cast<float>(a)
```

<a id="sym-1793216"></a>

## Eigen::internal::scalar_cast_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/TypeCasting.h, строка 79 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::bfloat16 Eigen::internal::scalar_cast_op::operator () (const float & a) const
```

Возвращает результат Eigen::bfloat16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79–81

```
80 Возвращает Eigen::bfloat16(a)
```

<a id="sym-1793217"></a>

## Eigen::internal::scalar_cast_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/TypeCasting.h, строка 93 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::bfloat16 Eigen::internal::scalar_cast_op::operator () (const int & a) const
```

Границы Ctags · строки 93–95

```
94 Возвращает Eigen::bfloat16(static_cast<float>(a))
```

<a id="sym-1793218"></a>

## Eigen::internal::scalar_cast_op::operator () 

Source/ThirdParty/Eigen/Eigen/src/Core/arch/Default/TypeCasting.h, строка 107 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::scalar_cast_op::operator () (const Eigen::bfloat16 & a) const
```

AST · строки 107–109

```
108 Возвращает static_cast<float>(a)
```

<a id="sym-1793219"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 22 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::plog(const float4 & a)
```

AST · строки 22–25

```
24 Возвращает make_float4(logf(a.x), logf(a.y), logf(a.z), logf(a.w))
```

<a id="sym-1793220"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 28 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::plog(const double2 & a)
```

AST · строки 28–32

```
30 Объявляет — using ::log;
31 Возвращает make_double2(log(a.x), log(a.y))
```

<a id="sym-1793221"></a>

## Eigen::internal::plog1p

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 35 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::plog1p(const float4 & a)
```

AST · строки 35–38

```
37 Возвращает make_float4(log1pf(a.x), log1pf(a.y), log1pf(a.z), log1pf(a.w))
```

<a id="sym-1793222"></a>

## Eigen::internal::plog1p

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 41 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::plog1p(const double2 & a)
```

AST · строки 41–44

```
43 Возвращает make_double2(log1p(a.x), log1p(a.y))
```

<a id="sym-1793223"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 47 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pexp(const float4 & a)
```

AST · строки 47–50

```
49 Возвращает make_float4(expf(a.x), expf(a.y), expf(a.z), expf(a.w))
```

<a id="sym-1793224"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 53 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pexp(const double2 & a)
```

AST · строки 53–57

```
55 Объявляет — using ::exp;
56 Возвращает make_double2(exp(a.x), exp(a.y))
```

<a id="sym-1793225"></a>

## Eigen::internal::pexpm1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 60 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pexpm1(const float4 & a)
```

AST · строки 60–63

```
62 Возвращает make_float4(expm1f(a.x), expm1f(a.y), expm1f(a.z), expm1f(a.w))
```

<a id="sym-1793226"></a>

## Eigen::internal::pexpm1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 66 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pexpm1(const double2 & a)
```

AST · строки 66–69

```
68 Возвращает make_double2(expm1(a.x), expm1(a.y))
```

<a id="sym-1793227"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 72 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::psqrt(const float4 & a)
```

AST · строки 72–75

```
74 Возвращает make_float4(sqrtf(a.x), sqrtf(a.y), sqrtf(a.z), sqrtf(a.w))
```

<a id="sym-1793228"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 78 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::psqrt(const double2 & a)
```

AST · строки 78–82

```
80 Объявляет — using ::sqrt;
81 Возвращает make_double2(sqrt(a.x), sqrt(a.y))
```

<a id="sym-1793229"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 85 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::prsqrt(const float4 & a)
```

AST · строки 85–88

```
87 Возвращает make_float4(rsqrtf(a.x), rsqrtf(a.y), rsqrtf(a.z), rsqrtf(a.w))
```

<a id="sym-1793230"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/MathFunctions.h, строка 91 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::prsqrt(const double2 & a)
```

AST · строки 91–94

```
93 Возвращает make_double2(rsqrt(a.x), rsqrt(a.y))
```

<a id="sym-1793231"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 113 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pset1(const float & from)
```

Возвращает результат make_float4 с аргументами from, from, from, from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 113–115

```
114 Возвращает make_float4(from, from, from, from)
```

<a id="sym-1793232"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 116 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pset1(const double & from)
```

Возвращает результат make_double2 с аргументами from, from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 116–118

```
117 Возвращает make_double2(from, from)
```

<a id="sym-1793233"></a>

## Eigen::internal::__anon5b0e61dc0711::bitwise_and

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 126 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::__anon5b0e61dc0711::bitwise_and(const float & a,const float & b)
```

AST · строки 126–129

```
128 Возвращает __int_as_float(__float_as_int(a) & __float_as_int(b))
```

<a id="sym-1793234"></a>

## Eigen::internal::__anon5b0e61dc0711::bitwise_and

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 130 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::__anon5b0e61dc0711::bitwise_and(const double & a,const double & b)
```

AST · строки 130–134

```
132 Возвращает __longlong_as_double(__double_as_longlong(a) & __double_as_longlong(b))
```

<a id="sym-1793235"></a>

## Eigen::internal::__anon5b0e61dc0711::bitwise_or

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 136 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::__anon5b0e61dc0711::bitwise_or(const float & a,const float & b)
```

AST · строки 136–139

```
138 Возвращает __int_as_float(__float_as_int(a) | __float_as_int(b))
```

<a id="sym-1793236"></a>

## Eigen::internal::__anon5b0e61dc0711::bitwise_or

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 140 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::__anon5b0e61dc0711::bitwise_or(const double & a,const double & b)
```

AST · строки 140–144

```
142 Возвращает __longlong_as_double(__double_as_longlong(a) | __double_as_longlong(b))
```

<a id="sym-1793237"></a>

## Eigen::internal::__anon5b0e61dc0711::bitwise_xor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 146 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::__anon5b0e61dc0711::bitwise_xor(const float & a,const float & b)
```

AST · строки 146–149

```
148 Возвращает __int_as_float(__float_as_int(a) ^ __float_as_int(b))
```

<a id="sym-1793238"></a>

## Eigen::internal::__anon5b0e61dc0711::bitwise_xor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 150 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::__anon5b0e61dc0711::bitwise_xor(const double & a,const double & b)
```

AST · строки 150–154

```
152 Возвращает __longlong_as_double(__double_as_longlong(a) ^ __double_as_longlong(b))
```

<a id="sym-1793239"></a>

## Eigen::internal::__anon5b0e61dc0711::bitwise_andnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 156 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::__anon5b0e61dc0711::bitwise_andnot(const float & a,const float & b)
```

AST · строки 156–159

```
158 Возвращает __int_as_float(__float_as_int(a) & ~__float_as_int(b))
```

<a id="sym-1793240"></a>

## Eigen::internal::__anon5b0e61dc0711::bitwise_andnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 160 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::__anon5b0e61dc0711::bitwise_andnot(const double & a,const double & b)
```

AST · строки 160–164

```
162 Возвращает __longlong_as_double(__double_as_longlong(a) & ~__double_as_longlong(b))
```

<a id="sym-1793241"></a>

## Eigen::internal::__anon5b0e61dc0711::eq_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 165 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::__anon5b0e61dc0711::eq_mask(const float & a,const float & b)
```

Возвращает результат __int_as_float с аргументами a == b ? 0xffffffffu : 0u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает __int_as_float(a == b ? 0xffffffffu : 0u)
```

<a id="sym-1793242"></a>

## Eigen::internal::__anon5b0e61dc0711::eq_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 169 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::__anon5b0e61dc0711::eq_mask(const double & a,const double & b)
```

Возвращает результат __longlong_as_double с аргументами a == b ? 0xffffffffffffffffull : 0ull. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает __longlong_as_double(a == b ? 0xffffffffffffffffull : 0ull)
```

<a id="sym-1793243"></a>

## Eigen::internal::__anon5b0e61dc0711::lt_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 174 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float Eigen::internal::__anon5b0e61dc0711::lt_mask(const float & a,const float & b)
```

Возвращает результат __int_as_float с аргументами a < b ? 0xffffffffu : 0u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает __int_as_float(a < b ? 0xffffffffu : 0u)
```

<a id="sym-1793244"></a>

## Eigen::internal::__anon5b0e61dc0711::lt_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 178 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double Eigen::internal::__anon5b0e61dc0711::lt_mask(const double & a,const double & b)
```

Возвращает результат __longlong_as_double с аргументами a < b ? 0xffffffffffffffffull : 0ull. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает __longlong_as_double(a < b ? 0xffffffffffffffffull : 0ull)
```

<a id="sym-1793245"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 186 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pand(const float4 & a,const float4 & b)
```

Границы Ctags · строки 186–190

```
188 Возвращает make_float4(bitwise_and(a.x, b.x), bitwise_and(a.y, b.y), bitwise_and(a.z, b.z), bitwise_and(a.w, b.w))
```

<a id="sym-1793246"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 192 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pand(const double2 & a,const double2 & b)
```

Границы Ctags · строки 192–195

```
194 Возвращает make_double2(bitwise_and(a.x, b.x), bitwise_and(a.y, b.y))
```

<a id="sym-1793247"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 198 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::por(const float4 & a,const float4 & b)
```

Границы Ctags · строки 198–202

```
200 Возвращает make_float4(bitwise_or(a.x, b.x), bitwise_or(a.y, b.y), bitwise_or(a.z, b.z), bitwise_or(a.w, b.w))
```

<a id="sym-1793248"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 204 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::por(const double2 & a,const double2 & b)
```

Границы Ctags · строки 204–207

```
206 Возвращает make_double2(bitwise_or(a.x, b.x), bitwise_or(a.y, b.y))
```

<a id="sym-1793249"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 210 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pxor(const float4 & a,const float4 & b)
```

Границы Ctags · строки 210–214

```
212 Возвращает make_float4(bitwise_xor(a.x, b.x), bitwise_xor(a.y, b.y), bitwise_xor(a.z, b.z), bitwise_xor(a.w, b.w))
```

<a id="sym-1793250"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 216 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pxor(const double2 & a,const double2 & b)
```

Границы Ctags · строки 216–219

```
218 Возвращает make_double2(bitwise_xor(a.x, b.x), bitwise_xor(a.y, b.y))
```

<a id="sym-1793251"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 222 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pandnot(const float4 & a,const float4 & b)
```

Границы Ctags · строки 222–226

```
224 Возвращает make_float4(bitwise_andnot(a.x, b.x), bitwise_andnot(a.y, b.y), bitwise_andnot(a.z, b.z), bitwise_andnot(a.w, b.w))
```

<a id="sym-1793252"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 229 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pandnot(const double2 & a,const double2 & b)
```

AST · строки 229–231

```
230 Возвращает make_double2(bitwise_andnot(a.x, b.x), bitwise_andnot(a.y, b.y))
```

<a id="sym-1793253"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 234 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pcmp_eq(const float4 & a,const float4 & b)
```

Границы Ctags · строки 234–238

```
236 Возвращает make_float4(eq_mask(a.x, b.x), eq_mask(a.y, b.y), eq_mask(a.z, b.z), eq_mask(a.w, b.w))
```

<a id="sym-1793254"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 240 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pcmp_lt(const float4 & a,const float4 & b)
```

Границы Ctags · строки 240–244

```
242 Возвращает make_float4(lt_mask(a.x, b.x), lt_mask(a.y, b.y), lt_mask(a.z, b.z), lt_mask(a.w, b.w))
```

<a id="sym-1793255"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 247 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pcmp_eq(const double2 & a,const double2 & b)
```

AST · строки 247–249

```
248 Возвращает make_double2(eq_mask(a.x, b.x), eq_mask(a.y, b.y))
```

<a id="sym-1793256"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 252 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pcmp_lt(const double2 & a,const double2 & b)
```

AST · строки 252–254

```
253 Возвращает make_double2(lt_mask(a.x, b.x), lt_mask(a.y, b.y))
```

<a id="sym-1793257"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 257 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::plset(const float & a)
```

Возвращает результат make_float4 с аргументами a, a+1, a+2, a+3. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 257–259

```
258 Возвращает make_float4(a, a+1, a+2, a+3)
```

<a id="sym-1793258"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 260 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::plset(const double & a)
```

Возвращает результат make_double2 с аргументами a, a+1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 260–262

```
261 Возвращает make_double2(a, a+1)
```

<a id="sym-1793259"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 264 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::padd(const float4 & a,const float4 & b)
```

Возвращает результат make_float4 с аргументами a.x+b.x, a.y+b.y, a.z+b.z, a.w+b.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–266

```
265 Возвращает make_float4(a.x+b.x, a.y+b.y, a.z+b.z, a.w+b.w)
```

<a id="sym-1793260"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 267 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::padd(const double2 & a,const double2 & b)
```

Возвращает результат make_double2 с аргументами a.x+b.x, a.y+b.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 267–269

```
268 Возвращает make_double2(a.x+b.x, a.y+b.y)
```

<a id="sym-1793261"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 271 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::psub(const float4 & a,const float4 & b)
```

Возвращает результат make_float4 с аргументами a.x-b.x, a.y-b.y, a.z-b.z, a.w-b.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 271–273

```
272 Возвращает make_float4(a.x-b.x, a.y-b.y, a.z-b.z, a.w-b.w)
```

<a id="sym-1793262"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 274 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::psub(const double2 & a,const double2 & b)
```

Возвращает результат make_double2 с аргументами a.x-b.x, a.y-b.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 274–276

```
275 Возвращает make_double2(a.x-b.x, a.y-b.y)
```

<a id="sym-1793263"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 278 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pnegate(const float4 & a)
```

Возвращает результат make_float4 с аргументами -a.x, -a.y, -a.z, -a.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–280

```
279 Возвращает make_float4(-a.x, -a.y, -a.z, -a.w)
```

<a id="sym-1793264"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 281 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pnegate(const double2 & a)
```

Возвращает результат make_double2 с аргументами -a.x, -a.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–283

```
282 Возвращает make_double2(-a.x, -a.y)
```

<a id="sym-1793265"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 285 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pconj(const float4 & a)
```

AST · строки 285–285

```
285 Возвращает a
```

<a id="sym-1793266"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 286 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pconj(const double2 & a)
```

AST · строки 286–286

```
286 Возвращает a
```

<a id="sym-1793267"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 288 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pmul(const float4 & a,const float4 & b)
```

Возвращает результат make_float4 с аргументами a.x*b.x, a.y*b.y, a.z*b.z, a.w*b.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 288–290

```
289 Возвращает make_float4(a.x*b.x, a.y*b.y, a.z*b.z, a.w*b.w)
```

<a id="sym-1793268"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 291 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pmul(const double2 & a,const double2 & b)
```

Возвращает результат make_double2 с аргументами a.x*b.x, a.y*b.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 291–293

```
292 Возвращает make_double2(a.x*b.x, a.y*b.y)
```

<a id="sym-1793269"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 295 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pdiv(const float4 & a,const float4 & b)
```

Возвращает результат make_float4 с аргументами a.x/b.x, a.y/b.y, a.z/b.z, a.w/b.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 295–297

```
296 Возвращает make_float4(a.x/b.x, a.y/b.y, a.z/b.z, a.w/b.w)
```

<a id="sym-1793270"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 298 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pdiv(const double2 & a,const double2 & b)
```

Возвращает результат make_double2 с аргументами a.x/b.x, a.y/b.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 298–300

```
299 Возвращает make_double2(a.x/b.x, a.y/b.y)
```

<a id="sym-1793271"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 302 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pmin(const float4 & a,const float4 & b)
```

Границы Ctags · строки 302–304

```
303 Возвращает make_float4(fminf(a.x, b.x), fminf(a.y, b.y), fminf(a.z, b.z), fminf(a.w, b.w))
```

<a id="sym-1793272"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 305 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pmin(const double2 & a,const double2 & b)
```

Границы Ctags · строки 305–307

```
306 Возвращает make_double2(fmin(a.x, b.x), fmin(a.y, b.y))
```

<a id="sym-1793273"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 309 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pmax(const float4 & a,const float4 & b)
```

Границы Ctags · строки 309–311

```
310 Возвращает make_float4(fmaxf(a.x, b.x), fmaxf(a.y, b.y), fmaxf(a.z, b.z), fmaxf(a.w, b.w))
```

<a id="sym-1793274"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 312 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pmax(const double2 & a,const double2 & b)
```

Границы Ctags · строки 312–314

```
313 Возвращает make_double2(fmax(a.x, b.x), fmax(a.y, b.y))
```

<a id="sym-1793275"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 316 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pload(const float * from)
```

Границы Ctags · строки 316–318

```
317 Возвращает *reinterpret_cast<const float4*>(from)
```

<a id="sym-1793276"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 320 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::pload(const double * from)
```

Границы Ctags · строки 320–322

```
321 Возвращает *reinterpret_cast<const double2*>(from)
```

<a id="sym-1793277"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 324 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::ploadu(const float * from)
```

Возвращает результат make_float4 с аргументами from[0], from[1], from[2], from[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 324–326

```
325 Возвращает make_float4(from[0], from[1], from[2], from[3])
```

<a id="sym-1793278"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 327 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::ploadu(const double * from)
```

Возвращает результат make_double2 с аргументами from[0], from[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 327–329

```
328 Возвращает make_double2(from[0], from[1])
```

<a id="sym-1793279"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 331 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::ploaddup(const float * from)
```

Возвращает результат make_float4 с аргументами from[0], from[0], from[1], from[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 331–333

```
332 Возвращает make_float4(from[0], from[0], from[1], from[1])
```

<a id="sym-1793280"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 334 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE double2 Eigen::internal::ploaddup(const double * from)
```

Возвращает результат make_double2 с аргументами from[0], from[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 334–336

```
335 Возвращает make_double2(from[0], from[0])
```

<a id="sym-1793281"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 338 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pstore(float * to,const float4 & from)
```

Границы Ctags · строки 338–340

```
339 Записывает в *reinterpret_cast<float4*>(to) значение from
```

<a id="sym-1793282"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 342 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pstore(double * to,const double2 & from)
```

Границы Ctags · строки 342–344

```
343 Записывает в *reinterpret_cast<double2*>(to) значение from
```

<a id="sym-1793283"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 346 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(float * to,const float4 & from)
```

Границы Ctags · строки 346–351

```
347 Записывает в to[0] значение from.x
348 Записывает в to[1] значение from.y
349 Записывает в to[2] значение from.z
350 Записывает в to[3] значение from.w
```

<a id="sym-1793284"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 353 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(double * to,const double2 & from)
```

Границы Ctags · строки 353–356

```
354 Записывает в to[0] значение from.x
355 Записывает в to[1] значение from.y
```

<a id="sym-1793285"></a>

## Eigen::internal::ploadt_ro

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 359 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE float4 Eigen::internal::ploadt_ro(const float * from)
```

Границы Ctags · строки 359–365

```
360 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_LDG)
361   Возвращает __ldg((const float4*)from)
362   Ветка препроцессора — #else
363     Возвращает make_float4(from[0], from[1], from[2], from[3])
```

<a id="sym-1793286"></a>

## Eigen::internal::ploadt_ro

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 367 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double2 Eigen::internal::ploadt_ro(const double * from)
```

Границы Ctags · строки 367–373

```
368 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_LDG)
369   Возвращает __ldg((const double2*)from)
370   Ветка препроцессора — #else
371     Возвращает make_double2(from[0], from[1])
```

<a id="sym-1793287"></a>

## Eigen::internal::ploadt_ro

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 376 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE float4 Eigen::internal::ploadt_ro(const float * from)
```

Границы Ctags · строки 376–382

```
377 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_LDG)
378   Возвращает make_float4(__ldg(from+0), __ldg(from+1), __ldg(from+2), __ldg(from+3))
379   Ветка препроцессора — #else
380     Возвращает make_float4(from[0], from[1], from[2], from[3])
```

<a id="sym-1793288"></a>

## Eigen::internal::ploadt_ro

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 384 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double2 Eigen::internal::ploadt_ro(const double * from)
```

Границы Ctags · строки 384–390

```
385 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_LDG)
386   Возвращает make_double2(__ldg(from+0), __ldg(from+1))
387   Ветка препроцессора — #else
388     Возвращает make_double2(from[0], from[1])
```

<a id="sym-1793289"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 392 · function

```
EIGEN_DEVICE_FUNC float4 Eigen::internal::pgather(const float * from,Index stride)
```

Возвращает результат make_float4 с аргументами from[0*stride], from[1*stride], from[2*stride], from[3*stride]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–394

```
393 Возвращает make_float4(from[0*stride], from[1*stride], from[2*stride], from[3*stride])
```

<a id="sym-1793290"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 396 · function

```
EIGEN_DEVICE_FUNC double2 Eigen::internal::pgather(const double * from,Index stride)
```

Возвращает результат make_double2 с аргументами from[0*stride], from[1*stride]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–398

```
397 Возвращает make_double2(from[0*stride], from[1*stride])
```

<a id="sym-1793291"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 400 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(float * to,const float4 & from,Index stride)
```

AST · строки 400–405

```
401 Записывает в to[stride*0] значение from.x
402 Записывает в to[stride*1] значение from.y
403 Записывает в to[stride*2] значение from.z
404 Записывает в to[stride*3] значение from.w
```

<a id="sym-1793292"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 406 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(double * to,const double2 & from,Index stride)
```

AST · строки 406–409

```
407 Записывает в to[stride*0] значение from.x
408 Записывает в to[stride*1] значение from.y
```

<a id="sym-1793293"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 411 · function

```
EIGEN_DEVICE_FUNC float Eigen::internal::pfirst(const float4 & a)
```

AST · строки 411–413

```
412 Возвращает a.x
```

<a id="sym-1793294"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 414 · function

```
EIGEN_DEVICE_FUNC double Eigen::internal::pfirst(const double2 & a)
```

AST · строки 414–416

```
415 Возвращает a.x
```

<a id="sym-1793295"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 418 · function

```
EIGEN_DEVICE_FUNC float Eigen::internal::predux(const float4 & a)
```

AST · строки 418–420

```
419 Возвращает a.x + a.y + a.z + a.w
```

<a id="sym-1793296"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 421 · function

```
EIGEN_DEVICE_FUNC double Eigen::internal::predux(const double2 & a)
```

AST · строки 421–423

```
422 Возвращает a.x + a.y
```

<a id="sym-1793297"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 425 · function

```
EIGEN_DEVICE_FUNC float Eigen::internal::predux_max(const float4 & a)
```

AST · строки 425–427

```
426 Возвращает fmaxf(fmaxf(a.x, a.y), fmaxf(a.z, a.w))
```

<a id="sym-1793298"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 428 · function

```
EIGEN_DEVICE_FUNC double Eigen::internal::predux_max(const double2 & a)
```

Возвращает результат fmax с аргументами a.x, a.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–430

```
429 Возвращает fmax(a.x, a.y)
```

<a id="sym-1793299"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 432 · function

```
EIGEN_DEVICE_FUNC float Eigen::internal::predux_min(const float4 & a)
```

AST · строки 432–434

```
433 Возвращает fminf(fminf(a.x, a.y), fminf(a.z, a.w))
```

<a id="sym-1793300"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 435 · function

```
EIGEN_DEVICE_FUNC double Eigen::internal::predux_min(const double2 & a)
```

Возвращает результат fmin с аргументами a.x, a.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–437

```
436 Возвращает fmin(a.x, a.y)
```

<a id="sym-1793301"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 439 · function

```
EIGEN_DEVICE_FUNC float Eigen::internal::predux_mul(const float4 & a)
```

AST · строки 439–441

```
440 Возвращает a.x * a.y * a.z * a.w
```

<a id="sym-1793302"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 442 · function

```
EIGEN_DEVICE_FUNC double Eigen::internal::predux_mul(const double2 & a)
```

AST · строки 442–444

```
443 Возвращает a.x * a.y
```

<a id="sym-1793303"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 446 · function

```
EIGEN_DEVICE_FUNC float4 Eigen::internal::pabs(const float4 & a)
```

Границы Ctags · строки 446–448

```
447 Возвращает make_float4(fabsf(a.x), fabsf(a.y), fabsf(a.z), fabsf(a.w))
```

<a id="sym-1793304"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 449 · function

```
EIGEN_DEVICE_FUNC double2 Eigen::internal::pabs(const double2 & a)
```

Границы Ctags · строки 449–451

```
450 Возвращает make_double2(fabs(a.x), fabs(a.y))
```

<a id="sym-1793305"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 453 · function

```
EIGEN_DEVICE_FUNC float4 Eigen::internal::pfloor(const float4 & a)
```

AST · строки 453–455

```
454 Возвращает make_float4(floorf(a.x), floorf(a.y), floorf(a.z), floorf(a.w))
```

<a id="sym-1793306"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 456 · function

```
EIGEN_DEVICE_FUNC double2 Eigen::internal::pfloor(const double2 & a)
```

Границы Ctags · строки 456–458

```
457 Возвращает make_double2(floor(a.x), floor(a.y))
```

<a id="sym-1793307"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 461 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<float4,4> & kernel)
```

AST · строки 461–485

```
462 Объявляет — float tmp = kernel.packet[0].y;
463 Записывает в kernel.packet[0].y значение kernel.packet[1].x
464 Записывает в kernel.packet[1].x значение tmp
466 Записывает в tmp значение kernel.packet[0].z
467 Записывает в kernel.packet[0].z значение kernel.packet[2].x
468 Записывает в kernel.packet[2].x значение tmp
470 Записывает в tmp значение kernel.packet[0].w
471 Записывает в kernel.packet[0].w значение kernel.packet[3].x
472 Записывает в kernel.packet[3].x значение tmp
474 Записывает в tmp значение kernel.packet[1].z
475 Записывает в kernel.packet[1].z значение kernel.packet[2].y
476 Записывает в kernel.packet[2].y значение tmp
478 Записывает в tmp значение kernel.packet[1].w
479 Записывает в kernel.packet[1].w значение kernel.packet[3].y
480 Записывает в kernel.packet[3].y значение tmp
482 Записывает в tmp значение kernel.packet[2].w
483 Записывает в kernel.packet[2].w значение kernel.packet[3].z
484 Записывает в kernel.packet[3].z значение tmp
```

<a id="sym-1793308"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 488 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<double2,2> & kernel)
```

AST · строки 488–492

```
489 Объявляет — double tmp = kernel.packet[0].y;
490 Записывает в kernel.packet[0].y значение kernel.packet[1].x
491 Записывает в kernel.packet[1].x значение tmp
```

<a id="sym-1793309"></a>

## Eigen::internal::__anon5b0e61dc0d11::combine_half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 531 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0d11::combine_half(const __half & a,const __half & b)
```

AST · строки 531–538

```
532 Ветка препроцессора — #if defined(EIGEN_GPU_COMPILE_PHASE)
533   Возвращает __halves2half2(a, b)
534   Ветка препроцессора — #else
536     Возвращает __floats2half2_rn(__half2float(a), __half2float(b))
```

<a id="sym-1793310"></a>

## Eigen::internal::__anon5b0e61dc0d11::get_half2_low

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 540 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE __half Eigen::internal::__anon5b0e61dc0d11::get_half2_low(const half2 & a)
```

AST · строки 540–546

```
541 Ветка препроцессора — #if defined(EIGEN_GPU_COMPILE_PHASE)
542   Возвращает __low2half(a)
543   Ветка препроцессора — #else
544     Возвращает __float2half(__low2float(a))
```

<a id="sym-1793311"></a>

## Eigen::internal::__anon5b0e61dc0d11::get_half2_high

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 548 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE __half Eigen::internal::__anon5b0e61dc0d11::get_half2_high(const half2 & a)
```

AST · строки 548–554

```
549 Ветка препроцессора — #if defined(EIGEN_GPU_COMPILE_PHASE)
550   Возвращает __high2half(a)
551   Ветка препроцессора — #else
552     Возвращает __float2half(__high2float(a))
```

<a id="sym-1793312"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 558 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::pset1(const Eigen::half & from)
```

Границы Ctags · строки 558–565

```
559 Ветка препроцессора — #if defined(EIGEN_GPU_COMPILE_PHASE)
560   Возвращает __half2half2(from)
561   Ветка препроцессора — #else
562     Объявляет — const float f = __half2float(from);
563     Возвращает __floats2half2_rn(f, f)
```

<a id="sym-1793313"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 569 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pset1(const Eigen::half & from)
```

AST · строки 569–577

```
570 Объявляет — Packet4h2 r;
571 Объявляет — half2* p_alias = reinterpret_cast<half2*>(&r);
572 Записывает в p_alias[0] значение pset1<half2>(from)
573 Записывает в p_alias[1] значение pset1<half2>(from)
574 Записывает в p_alias[2] значение pset1<half2>(from)
575 Записывает в p_alias[3] значение pset1<half2>(from)
576 Возвращает r
```

<a id="sym-1793314"></a>

## Eigen::internal::__anon5b0e61dc0e11::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 583 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pload(const Eigen::half * from)
```

AST · строки 583–585

```
584 Возвращает *reinterpret_cast<const half2*>(from)
```

<a id="sym-1793315"></a>

## Eigen::internal::__anon5b0e61dc0e11::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 587 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::ploadu(const Eigen::half * from)
```

Возвращает результат combine_half с аргументами from[0], from[1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–589

```
588 Возвращает combine_half(from[0], from[1])
```

<a id="sym-1793316"></a>

## Eigen::internal::__anon5b0e61dc0e11::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 591 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::ploaddup(const Eigen::half * from)
```

Возвращает результат combine_half с аргументами from[0], from[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–593

```
592 Возвращает combine_half(from[0], from[0])
```

<a id="sym-1793317"></a>

## Eigen::internal::__anon5b0e61dc0e11::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 595 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::__anon5b0e61dc0e11::pstore(Eigen::half * to,const half2 & from)
```

AST · строки 595–598

```
597 Записывает в *reinterpret_cast<half2*>(to) значение from
```

<a id="sym-1793318"></a>

## Eigen::internal::__anon5b0e61dc0e11::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 600 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::__anon5b0e61dc0e11::pstoreu(Eigen::half * to,const half2 & from)
```

AST · строки 600–604

```
602 Записывает в to[0] значение get_half2_low(from)
603 Записывает в to[1] значение get_half2_high(from)
```

<a id="sym-1793319"></a>

## Eigen::internal::__anon5b0e61dc0e11::ploadt_ro_aligned

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 607 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::ploadt_ro_aligned(const Eigen::half * from)
```

AST · строки 607–615

```
609 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_LDG)
611   Возвращает __ldg(reinterpret_cast<const half2*>(from))
612   Ветка препроцессора — #else
613     Возвращает combine_half(*(from+0), *(from+1))
```

<a id="sym-1793320"></a>

## Eigen::internal::__anon5b0e61dc0e11::ploadt_ro_unaligned

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 617 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::ploadt_ro_unaligned(const Eigen::half * from)
```

AST · строки 617–624

```
619 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_LDG)
620   Возвращает __halves2half2(__ldg(from+0), __ldg(from+1))
621   Ветка препроцессора — #else
622     Возвращает combine_half(*(from+0), *(from+1))
```

<a id="sym-1793321"></a>

## Eigen::internal::__anon5b0e61dc0e11::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 626 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pgather(const Eigen::half * from,Index stride)
```

Возвращает результат combine_half с аргументами from[0*stride], from[1*stride]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–629

```
628 Возвращает combine_half(from[0*stride], from[1*stride])
```

<a id="sym-1793322"></a>

## Eigen::internal::__anon5b0e61dc0e11::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 631 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::__anon5b0e61dc0e11::pscatter(Eigen::half * to,const half2 & from,Index stride)
```

AST · строки 631–635

```
633 Записывает в to[stride*0] значение get_half2_low(from)
634 Записывает в to[stride*1] значение get_half2_high(from)
```

<a id="sym-1793323"></a>

## Eigen::internal::__anon5b0e61dc0e11::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 637 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::__anon5b0e61dc0e11::pfirst(const half2 & a)
```

Возвращает результат get_half2_low с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 637–639

```
638 Возвращает get_half2_low(a)
```

<a id="sym-1793324"></a>

## Eigen::internal::__anon5b0e61dc0e11::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 641 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pabs(const half2 & a)
```

AST · строки 641–647

```
642 Объявляет — half a1 = get_half2_low(a);
643 Объявляет — half a2 = get_half2_high(a);
644 Объявляет — half result1 = half_impl::raw_uint16_to_half(a1.x & 0x7FFF);
645 Объявляет — half result2 = half_impl::raw_uint16_to_half(a2.x & 0x7FFF);
646 Возвращает combine_half(result1, result2)
```

<a id="sym-1793325"></a>

## Eigen::internal::__anon5b0e61dc0e11::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 649 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::ptrue(const half2 &)
```

AST · строки 649–652

```
650 Объявляет — half true_half = half_impl::raw_uint16_to_half(0xffffu);
651 Возвращает pset1<half2>(true_half)
```

<a id="sym-1793326"></a>

## Eigen::internal::__anon5b0e61dc0e11::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 654 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pzero(const half2 &)
```

AST · строки 654–657

```
655 Объявляет — half false_half = half_impl::raw_uint16_to_half(0x0000u);
656 Возвращает pset1<half2>(false_half)
```

<a id="sym-1793327"></a>

## Eigen::internal::__anon5b0e61dc0e11::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 660 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::__anon5b0e61dc0e11::ptranspose(PacketBlock<half2,2> & kernel)
```

AST · строки 660–667

```
661 Объявляет — __half a1 = get_half2_low(kernel.packet[0]);
662 Объявляет — __half a2 = get_half2_high(kernel.packet[0]);
663 Объявляет — __half b1 = get_half2_low(kernel.packet[1]);
664 Объявляет — __half b2 = get_half2_high(kernel.packet[1]);
665 Записывает в kernel.packet[0] значение combine_half(a1, b1)
666 Записывает в kernel.packet[1] значение combine_half(a2, b2)
```

<a id="sym-1793328"></a>

## Eigen::internal::__anon5b0e61dc0e11::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 669 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::plset(const Eigen::half & a)
```

AST · строки 669–676

```
670 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
671   Возвращает __halves2half2(a, __hadd(a, __float2half(1.0f)))
672   Ветка препроцессора — #else
673     Объявляет — float f = __half2float(a) + 1.0f;
674     Возвращает combine_half(a, __float2half(f))
```

<a id="sym-1793329"></a>

## Eigen::internal::__anon5b0e61dc0e11::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 678 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pselect(const half2 & mask,const half2 & a,const half2 & b)
```

AST · строки 678–686

```
681 Объявляет — half mask_low = get_half2_low(mask);
682 Объявляет — half mask_high = get_half2_high(mask);
683 Объявляет — half result_low = mask_low == half(0) ? get_half2_low(b) : get_half2_low(a);
684 Объявляет — half result_high = mask_high == half(0) ? get_half2_high(b) : get_half2_high(a);
685 Возвращает combine_half(result_low, result_high)
```

<a id="sym-1793330"></a>

## Eigen::internal::__anon5b0e61dc0e11::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 688 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pcmp_eq(const half2 & a,const half2 & b)
```

AST · строки 688–699

```
690 Объявляет — half true_half = half_impl::raw_uint16_to_half(0xffffu);
691 Объявляет — half false_half = half_impl::raw_uint16_to_half(0x0000u);
692 Объявляет — half a1 = get_half2_low(a);
693 Объявляет — half a2 = get_half2_high(a);
694 Объявляет — half b1 = get_half2_low(b);
695 Объявляет — half b2 = get_half2_high(b);
696 Объявляет — half eq1 = __half2float(a1) == __half2float(b1) ? true_half : false_half;
697 Объявляет — half eq2 = __half2float(a2) == __half2float(b2) ? true_half : false_half;
698 Возвращает combine_half(eq1, eq2)
```

<a id="sym-1793331"></a>

## Eigen::internal::__anon5b0e61dc0e11::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 701 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pcmp_lt(const half2 & a,const half2 & b)
```

AST · строки 701–712

```
703 Объявляет — half true_half = half_impl::raw_uint16_to_half(0xffffu);
704 Объявляет — half false_half = half_impl::raw_uint16_to_half(0x0000u);
705 Объявляет — half a1 = get_half2_low(a);
706 Объявляет — half a2 = get_half2_high(a);
707 Объявляет — half b1 = get_half2_low(b);
708 Объявляет — half b2 = get_half2_high(b);
709 Объявляет — half eq1 = __half2float(a1) < __half2float(b1) ? true_half : false_half;
710 Объявляет — half eq2 = __half2float(a2) < __half2float(b2) ? true_half : false_half;
711 Возвращает combine_half(eq1, eq2)
```

<a id="sym-1793332"></a>

## Eigen::internal::__anon5b0e61dc0e11::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 714 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pand(const half2 & a,const half2 & b)
```

AST · строки 714–723

```
716 Объявляет — half a1 = get_half2_low(a);
717 Объявляет — half a2 = get_half2_high(a);
718 Объявляет — half b1 = get_half2_low(b);
719 Объявляет — half b2 = get_half2_high(b);
720 Объявляет — half result1 = half_impl::raw_uint16_to_half(a1.x & b1.x);
721 Объявляет — half result2 = half_impl::raw_uint16_to_half(a2.x & b2.x);
722 Возвращает combine_half(result1, result2)
```

<a id="sym-1793333"></a>

## Eigen::internal::__anon5b0e61dc0e11::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 725 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::por(const half2 & a,const half2 & b)
```

AST · строки 725–734

```
727 Объявляет — half a1 = get_half2_low(a);
728 Объявляет — half a2 = get_half2_high(a);
729 Объявляет — half b1 = get_half2_low(b);
730 Объявляет — half b2 = get_half2_high(b);
731 Объявляет — half result1 = half_impl::raw_uint16_to_half(a1.x | b1.x);
732 Объявляет — half result2 = half_impl::raw_uint16_to_half(a2.x | b2.x);
733 Возвращает combine_half(result1, result2)
```

<a id="sym-1793334"></a>

## Eigen::internal::__anon5b0e61dc0e11::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 736 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pxor(const half2 & a,const half2 & b)
```

AST · строки 736–745

```
738 Объявляет — half a1 = get_half2_low(a);
739 Объявляет — half a2 = get_half2_high(a);
740 Объявляет — half b1 = get_half2_low(b);
741 Объявляет — half b2 = get_half2_high(b);
742 Объявляет — half result1 = half_impl::raw_uint16_to_half(a1.x ^ b1.x);
743 Объявляет — half result2 = half_impl::raw_uint16_to_half(a2.x ^ b2.x);
744 Возвращает combine_half(result1, result2)
```

<a id="sym-1793335"></a>

## Eigen::internal::__anon5b0e61dc0e11::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 747 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pandnot(const half2 & a,const half2 & b)
```

AST · строки 747–756

```
749 Объявляет — half a1 = get_half2_low(a);
750 Объявляет — half a2 = get_half2_high(a);
751 Объявляет — half b1 = get_half2_low(b);
752 Объявляет — half b2 = get_half2_high(b);
753 Объявляет — half result1 = half_impl::raw_uint16_to_half(a1.x & ~b1.x);
754 Объявляет — half result2 = half_impl::raw_uint16_to_half(a2.x & ~b2.x);
755 Возвращает combine_half(result1, result2)
```

<a id="sym-1793336"></a>

## Eigen::internal::__anon5b0e61dc0e11::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 758 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::padd(const half2 & a,const half2 & b)
```

AST · строки 758–771

```
760 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
761   Возвращает __hadd2(a, b)
762   Ветка препроцессора — #else
763     Объявляет — float a1 = __low2float(a);
764     Объявляет — float a2 = __high2float(a);
765     Объявляет — float b1 = __low2float(b);
766     Объявляет — float b2 = __high2float(b);
767     Объявляет — float r1 = a1 + b1;
768     Объявляет — float r2 = a2 + b2;
769     Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793337"></a>

## Eigen::internal::__anon5b0e61dc0e11::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 773 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::psub(const half2 & a,const half2 & b)
```

AST · строки 773–786

```
775 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
776   Возвращает __hsub2(a, b)
777   Ветка препроцессора — #else
778     Объявляет — float a1 = __low2float(a);
779     Объявляет — float a2 = __high2float(a);
780     Объявляет — float b1 = __low2float(b);
781     Объявляет — float b2 = __high2float(b);
782     Объявляет — float r1 = a1 - b1;
783     Объявляет — float r2 = a2 - b2;
784     Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793338"></a>

## Eigen::internal::__anon5b0e61dc0e11::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 788 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pnegate(const half2 & a)
```

AST · строки 788–796

```
789 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
790   Возвращает __hneg2(a)
791   Ветка препроцессора — #else
792     Объявляет — float a1 = __low2float(a);
793     Объявляет — float a2 = __high2float(a);
794     Возвращает __floats2half2_rn(-a1, -a2)
```

<a id="sym-1793339"></a>

## Eigen::internal::__anon5b0e61dc0e11::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 798 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pconj(const half2 & a)
```

AST · строки 798–798

```
798 Возвращает a
```

<a id="sym-1793340"></a>

## Eigen::internal::__anon5b0e61dc0e11::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 800 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pmul(const half2 & a,const half2 & b)
```

AST · строки 800–813

```
802 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
803   Возвращает __hmul2(a, b)
804   Ветка препроцессора — #else
805     Объявляет — float a1 = __low2float(a);
806     Объявляет — float a2 = __high2float(a);
807     Объявляет — float b1 = __low2float(b);
808     Объявляет — float b2 = __high2float(b);
809     Объявляет — float r1 = a1 * b1;
810     Объявляет — float r2 = a2 * b2;
811     Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793341"></a>

## Eigen::internal::__anon5b0e61dc0e11::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 815 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pmadd(const half2 & a,const half2 & b,const half2 & c)
```

AST · строки 815–831

```
818 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
819   Возвращает __hfma2(a, b, c)
820   Ветка препроцессора — #else
821     Объявляет — float a1 = __low2float(a);
822     Объявляет — float a2 = __high2float(a);
823     Объявляет — float b1 = __low2float(b);
824     Объявляет — float b2 = __high2float(b);
825     Объявляет — float c1 = __low2float(c);
826     Объявляет — float c2 = __high2float(c);
827     Объявляет — float r1 = a1 * b1 + c1;
828     Объявляет — float r2 = a2 * b2 + c2;
829     Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793342"></a>

## Eigen::internal::__anon5b0e61dc0e11::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 833 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pdiv(const half2 & a,const half2 & b)
```

AST · строки 833–846

```
835 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
836   Возвращает __h2div(a, b)
837   Ветка препроцессора — #else
838     Объявляет — float a1 = __low2float(a);
839     Объявляет — float a2 = __high2float(a);
840     Объявляет — float b1 = __low2float(b);
841     Объявляет — float b2 = __high2float(b);
842     Объявляет — float r1 = a1 / b1;
843     Объявляет — float r2 = a2 / b2;
844     Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793343"></a>

## Eigen::internal::__anon5b0e61dc0e11::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 848 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pmin(const half2 & a,const half2 & b)
```

AST · строки 848–857

```
850 Объявляет — float a1 = __low2float(a);
851 Объявляет — float a2 = __high2float(a);
852 Объявляет — float b1 = __low2float(b);
853 Объявляет — float b2 = __high2float(b);
854 Объявляет — __half r1 = a1 < b1 ? get_half2_low(a) : get_half2_low(b);
855 Объявляет — __half r2 = a2 < b2 ? get_half2_high(a) : get_half2_high(b);
856 Возвращает combine_half(r1, r2)
```

<a id="sym-1793344"></a>

## Eigen::internal::__anon5b0e61dc0e11::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 859 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pmax(const half2 & a,const half2 & b)
```

AST · строки 859–868

```
861 Объявляет — float a1 = __low2float(a);
862 Объявляет — float a2 = __high2float(a);
863 Объявляет — float b1 = __low2float(b);
864 Объявляет — float b2 = __high2float(b);
865 Объявляет — __half r1 = a1 > b1 ? get_half2_low(a) : get_half2_low(b);
866 Объявляет — __half r2 = a2 > b2 ? get_half2_high(a) : get_half2_high(b);
867 Возвращает combine_half(r1, r2)
```

<a id="sym-1793345"></a>

## Eigen::internal::__anon5b0e61dc0e11::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 870 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::__anon5b0e61dc0e11::predux(const half2 & a)
```

Границы Ctags · строки 870–878

```
871 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
872   Возвращает __hadd(__low2half(a), __high2half(a))
873   Ветка препроцессора — #else
874     Объявляет — float a1 = __low2float(a);
875     Объявляет — float a2 = __high2float(a);
876     Возвращает Eigen::half(__float2half(a1 + a2))
```

<a id="sym-1793346"></a>

## Eigen::internal::__anon5b0e61dc0e11::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 880 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::__anon5b0e61dc0e11::predux_max(const half2 & a)
```

Границы Ctags · строки 880–890

```
881 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
882   Объявляет — __half first = __low2half(a);
883   Объявляет — __half second = __high2half(a);
884   Возвращает __hgt(first, second) ? first : second
885   Ветка препроцессора — #else
886     Объявляет — float a1 = __low2float(a);
887     Объявляет — float a2 = __high2float(a);
888     Возвращает a1 > a2 ? get_half2_low(a) : get_half2_high(a)
```

<a id="sym-1793347"></a>

## Eigen::internal::__anon5b0e61dc0e11::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 892 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::__anon5b0e61dc0e11::predux_min(const half2 & a)
```

Границы Ctags · строки 892–902

```
893 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
894   Объявляет — __half first = __low2half(a);
895   Объявляет — __half second = __high2half(a);
896   Возвращает __hlt(first, second) ? first : second
897   Ветка препроцессора — #else
898     Объявляет — float a1 = __low2float(a);
899     Объявляет — float a2 = __high2float(a);
900     Возвращает a1 < a2 ? get_half2_low(a) : get_half2_high(a)
```

<a id="sym-1793348"></a>

## Eigen::internal::__anon5b0e61dc0e11::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 904 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::__anon5b0e61dc0e11::predux_mul(const half2 & a)
```

Границы Ctags · строки 904–912

```
905 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
906   Возвращает __hmul(__low2half(a), __high2half(a))
907   Ветка препроцессора — #else
908     Объявляет — float a1 = __low2float(a);
909     Объявляет — float a2 = __high2float(a);
910     Возвращает Eigen::half(__float2half(a1 * a2))
```

<a id="sym-1793349"></a>

## Eigen::internal::__anon5b0e61dc0e11::plog1p

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 914 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::plog1p(const half2 & a)
```

AST · строки 914–920

```
915 Объявляет — float a1 = __low2float(a);
916 Объявляет — float a2 = __high2float(a);
917 Объявляет — float r1 = log1pf(a1);
918 Объявляет — float r2 = log1pf(a2);
919 Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793350"></a>

## Eigen::internal::__anon5b0e61dc0e11::pexpm1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 922 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pexpm1(const half2 & a)
```

AST · строки 922–928

```
923 Объявляет — float a1 = __low2float(a);
924 Объявляет — float a2 = __high2float(a);
925 Объявляет — float r1 = expm1f(a1);
926 Объявляет — float r2 = expm1f(a2);
927 Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793351"></a>

## Eigen::internal::__anon5b0e61dc0e11::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 934 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::plog(const half2 & a)
```

Возвращает результат h2log с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–936

```
935 Возвращает h2log(a)
```

<a id="sym-1793352"></a>

## Eigen::internal::__anon5b0e61dc0e11::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 939 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pexp(const half2 & a)
```

Возвращает результат h2exp с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 939–941

```
940 Возвращает h2exp(a)
```

<a id="sym-1793353"></a>

## Eigen::internal::__anon5b0e61dc0e11::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 944 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::psqrt(const half2 & a)
```

Возвращает результат h2sqrt с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 944–946

```
945 Возвращает h2sqrt(a)
```

<a id="sym-1793354"></a>

## Eigen::internal::__anon5b0e61dc0e11::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 949 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::prsqrt(const half2 & a)
```

Возвращает результат h2rsqrt с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–951

```
950 Возвращает h2rsqrt(a)
```

<a id="sym-1793355"></a>

## Eigen::internal::__anon5b0e61dc0e11::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 955 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::plog(const half2 & a)
```

AST · строки 955–961

```
956 Объявляет — float a1 = __low2float(a);
957 Объявляет — float a2 = __high2float(a);
958 Объявляет — float r1 = logf(a1);
959 Объявляет — float r2 = logf(a2);
960 Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793356"></a>

## Eigen::internal::__anon5b0e61dc0e11::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 963 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::pexp(const half2 & a)
```

AST · строки 963–969

```
964 Объявляет — float a1 = __low2float(a);
965 Объявляет — float a2 = __high2float(a);
966 Объявляет — float r1 = expf(a1);
967 Объявляет — float r2 = expf(a2);
968 Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793357"></a>

## Eigen::internal::__anon5b0e61dc0e11::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 971 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::psqrt(const half2 & a)
```

AST · строки 971–977

```
972 Объявляет — float a1 = __low2float(a);
973 Объявляет — float a2 = __high2float(a);
974 Объявляет — float r1 = sqrtf(a1);
975 Объявляет — float r2 = sqrtf(a2);
976 Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793358"></a>

## Eigen::internal::__anon5b0e61dc0e11::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 979 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::__anon5b0e61dc0e11::prsqrt(const half2 & a)
```

AST · строки 979–985

```
980 Объявляет — float a1 = __low2float(a);
981 Объявляет — float a2 = __high2float(a);
982 Объявляет — float r1 = rsqrtf(a1);
983 Объявляет — float r2 = rsqrtf(a2);
984 Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793359"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 991 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pload(const Eigen::half * from)
```

AST · строки 991–993

```
992 Возвращает *reinterpret_cast<const Packet4h2*>(from)
```

<a id="sym-1793360"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 998 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::ploadu(const Eigen::half * from)
```

AST · строки 998–1006

```
999 Объявляет — Packet4h2 r;
1000 Объявляет — half2* p_alias = reinterpret_cast<half2*>(&r);
1001 Записывает в p_alias[0] значение ploadu(from + 0)
1002 Записывает в p_alias[1] значение ploadu(from + 2)
1003 Записывает в p_alias[2] значение ploadu(from + 4)
1004 Записывает в p_alias[3] значение ploadu(from + 6)
1005 Возвращает r
```

<a id="sym-1793361"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1010 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::ploaddup(const Eigen::half * from)
```

AST · строки 1010–1018

```
1011 Объявляет — Packet4h2 r;
1012 Объявляет — half2* p_alias = reinterpret_cast<half2*>(&r);
1013 Записывает в p_alias[0] значение ploaddup(from + 0)
1014 Записывает в p_alias[1] значение ploaddup(from + 1)
1015 Записывает в p_alias[2] значение ploaddup(from + 2)
1016 Записывает в p_alias[3] значение ploaddup(from + 3)
1017 Возвращает r
```

<a id="sym-1793362"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1021 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pstore(Eigen::half * to,const Packet4h2 & from)
```

Границы Ctags · строки 1021–1024

```
1023 Записывает в *reinterpret_cast<Packet4h2*>(to) значение from
```

<a id="sym-1793363"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1027 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(Eigen::half * to,const Packet4h2 & from)
```

Границы Ctags · строки 1027–1034

```
1029 Объявляет — const half2* from_alias = reinterpret_cast<const half2*>(&from);
1030 Вызывает pstoreu(to + 0,from_alias[0])
1031 Вызывает pstoreu(to + 2,from_alias[1])
1032 Вызывает pstoreu(to + 4,from_alias[2])
1033 Вызывает pstoreu(to + 6,from_alias[3])
```

<a id="sym-1793364"></a>

## Eigen::internal::ploadt_ro

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1038 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Packet4h2 Eigen::internal::ploadt_ro(const Eigen::half * from)
```

AST · строки 1038–1052

```
1039 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_LDG)
1040   Объявляет — Packet4h2 r;
1041   Записывает в r значение __ldg(reinterpret_cast<const Packet4h2*>(from))
1042   Возвращает r
1043   Ветка препроцессора — #else
1044     Объявляет — Packet4h2 r;
1045     Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1046     Записывает в r_alias[0] значение ploadt_ro_aligned(from + 0)
1047     Записывает в r_alias[1] значение ploadt_ro_aligned(from + 2)
1048     Записывает в r_alias[2] значение ploadt_ro_aligned(from + 4)
1049     Записывает в r_alias[3] значение ploadt_ro_aligned(from + 6)
1050     Возвращает r
```

<a id="sym-1793365"></a>

## Eigen::internal::ploadt_ro

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1056 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Packet4h2 Eigen::internal::ploadt_ro(const Eigen::half * from)
```

AST · строки 1056–1064

```
1057 Объявляет — Packet4h2 r;
1058 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1059 Записывает в r_alias[0] значение ploadt_ro_unaligned(from + 0)
1060 Записывает в r_alias[1] значение ploadt_ro_unaligned(from + 2)
1061 Записывает в r_alias[2] значение ploadt_ro_unaligned(from + 4)
1062 Записывает в r_alias[3] значение ploadt_ro_unaligned(from + 6)
1063 Возвращает r
```

<a id="sym-1793366"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1068 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pgather(const Eigen::half * from,Index stride)
```

AST · строки 1068–1076

```
1069 Объявляет — Packet4h2 r;
1070 Объявляет — half2* p_alias = reinterpret_cast<half2*>(&r);
1071 Записывает в p_alias[0] значение combine_half(from[0 * stride], from[1 * stride])
1072 Записывает в p_alias[1] значение combine_half(from[2 * stride], from[3 * stride])
1073 Записывает в p_alias[2] значение combine_half(from[4 * stride], from[5 * stride])
1074 Записывает в p_alias[3] значение combine_half(from[6 * stride], from[7 * stride])
1075 Возвращает r
```

<a id="sym-1793367"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1079 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::pscatter(Eigen::half * to,const Packet4h2 & from,Index stride)
```

Границы Ctags · строки 1079–1086

```
1081 Объявляет — const half2* from_alias = reinterpret_cast<const half2*>(&from);
1082 Вызывает pscatter(to + stride * 0, from_alias[0], stride)
1083 Вызывает pscatter(to + stride * 2, from_alias[1], stride)
1084 Вызывает pscatter(to + stride * 4, from_alias[2], stride)
1085 Вызывает pscatter(to + stride * 6, from_alias[3], stride)
```

<a id="sym-1793368"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1089 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::pfirst(const Packet4h2 & a)
```

Границы Ctags · строки 1089–1092

```
1091 Возвращает pfirst(*(reinterpret_cast<const half2*>(&a)))
```

<a id="sym-1793369"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1095 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pabs(const Packet4h2 & a)
```

Границы Ctags · строки 1095–1105

```
1097 Объявляет — Packet4h2 r;
1098 Объявляет — half2* p_alias = reinterpret_cast<half2*>(&r);
1099 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1100 Записывает в p_alias[0] значение pabs(a_alias[0])
1101 Записывает в p_alias[1] значение pabs(a_alias[1])
1102 Записывает в p_alias[2] значение pabs(a_alias[2])
1103 Записывает в p_alias[3] значение pabs(a_alias[3])
1104 Возвращает r
```

<a id="sym-1793370"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1108 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::ptrue(const Packet4h2 &)
```

Границы Ctags · строки 1108–1112

```
1110 Объявляет — half true_half = half_impl::raw_uint16_to_half(0xffffu);
1111 Возвращает pset1<Packet4h2>(true_half)
```

<a id="sym-1793371"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1115 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pzero(const Packet4h2 &)
```

Границы Ctags · строки 1115–1118

```
1116 Объявляет — half false_half = half_impl::raw_uint16_to_half(0x0000u);
1117 Возвращает pset1<Packet4h2>(false_half)
```

<a id="sym-1793372"></a>

## Eigen::internal::ptranspose_double

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1120 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose_double(double * d_row0,double * d_row1,double * d_row2,double * d_row3,double * d_row4,double * d_row5,double * d_row6,double * d_row7)
```

AST · строки 1120–1139

```
1123 Объявляет — double d_tmp;
1124 Записывает в d_tmp значение d_row0[1]
1125 Записывает в d_row0[1] значение d_row4[0]
1126 Записывает в d_row4[0] значение d_tmp
1128 Записывает в d_tmp значение d_row1[1]
1129 Записывает в d_row1[1] значение d_row5[0]
1130 Записывает в d_row5[0] значение d_tmp
1132 Записывает в d_tmp значение d_row2[1]
1133 Записывает в d_row2[1] значение d_row6[0]
1134 Записывает в d_row6[0] значение d_tmp
1136 Записывает в d_tmp значение d_row3[1]
1137 Записывает в d_row3[1] значение d_row7[0]
1138 Записывает в d_row7[0] значение d_tmp
```

<a id="sym-1793373"></a>

## Eigen::internal::ptranspose_half2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1141 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose_half2(half2 * f_row0,half2 * f_row1,half2 * f_row2,half2 * f_row3)
```

AST · строки 1141–1151

```
1143 Объявляет — half2 f_tmp;
1144 Записывает в f_tmp значение f_row0[1]
1145 Записывает в f_row0[1] значение f_row2[0]
1146 Записывает в f_row2[0] значение f_tmp
1148 Записывает в f_tmp значение f_row1[1]
1149 Записывает в f_row1[1] значение f_row3[0]
1150 Записывает в f_row3[0] значение f_tmp
```

<a id="sym-1793374"></a>

## Eigen::internal::ptranspose_half

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1154 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose_half(half2 & f0,half2 & f1)
```

AST · строки 1154–1161

```
1155 Объявляет — __half a1 = get_half2_low(f0);
1156 Объявляет — __half a2 = get_half2_high(f0);
1157 Объявляет — __half b1 = get_half2_low(f1);
1158 Объявляет — __half b2 = get_half2_high(f1);
1159 Записывает в f0 значение combine_half(a1, b1)
1160 Записывает в f1 значение combine_half(a2, b2)
```

<a id="sym-1793375"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1164 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet4h2,8> & kernel)
```

AST · строки 1164–1217

```
1165 Объявляет — double* d_row0 = reinterpret_cast<double*>(&kernel.packet[0]);
1166 Объявляет — double* d_row1 = reinterpret_cast<double*>(&kernel.packet[1]);
1167 Объявляет — double* d_row2 = reinterpret_cast<double*>(&kernel.packet[2]);
1168 Объявляет — double* d_row3 = reinterpret_cast<double*>(&kernel.packet[3]);
1169 Объявляет — double* d_row4 = reinterpret_cast<double*>(&kernel.packet[4]);
1170 Объявляет — double* d_row5 = reinterpret_cast<double*>(&kernel.packet[5]);
1171 Объявляет — double* d_row6 = reinterpret_cast<double*>(&kernel.packet[6]);
1172 Объявляет — double* d_row7 = reinterpret_cast<double*>(&kernel.packet[7]);
1173 Вызывает ptranspose_double(d_row0, d_row1, d_row2, d_row3, d_row4, d_row5, d_row6, d_row7)
1177 Объявляет — half2* f_row0 = reinterpret_cast<half2*>(d_row0);
1178 Объявляет — half2* f_row1 = reinterpret_cast<half2*>(d_row1);
1179 Объявляет — half2* f_row2 = reinterpret_cast<half2*>(d_row2);
1180 Объявляет — half2* f_row3 = reinterpret_cast<half2*>(d_row3);
1181 Вызывает ptranspose_half2(f_row0, f_row1, f_row2, f_row3)
1182 Вызывает ptranspose_half(f_row0[0], f_row1[0])
1183 Вызывает ptranspose_half(f_row0[1], f_row1[1])
1184 Вызывает ptranspose_half(f_row2[0], f_row3[0])
1185 Вызывает ptranspose_half(f_row2[1], f_row3[1])
1187 Записывает в f_row0 значение reinterpret_cast<half2*>(d_row0 + 1)
1188 Записывает в f_row1 значение reinterpret_cast<half2*>(d_row1 + 1)
1189 Записывает в f_row2 значение reinterpret_cast<half2*>(d_row2 + 1)
1190 Записывает в f_row3 значение reinterpret_cast<half2*>(d_row3 + 1)
1191 Вызывает ptranspose_half2(f_row0, f_row1, f_row2, f_row3)
1192 Вызывает ptranspose_half(f_row0[0], f_row1[0])
1193 Вызывает ptranspose_half(f_row0[1], f_row1[1])
1194 Вызывает ptranspose_half(f_row2[0], f_row3[0])
1195 Вызывает ptranspose_half(f_row2[1], f_row3[1])
1197 Записывает в f_row0 значение reinterpret_cast<half2*>(d_row4)
1198 Записывает в f_row1 значение reinterpret_cast<half2*>(d_row5)
1199 Записывает в f_row2 значение reinterpret_cast<half2*>(d_row6)
1200 Записывает в f_row3 значение reinterpret_cast<half2*>(d_row7)
1201 Вызывает ptranspose_half2(f_row0, f_row1, f_row2, f_row3)
1202 Вызывает ptranspose_half(f_row0[0], f_row1[0])
1203 Вызывает ptranspose_half(f_row0[1], f_row1[1])
1204 Вызывает ptranspose_half(f_row2[0], f_row3[0])
1205 Вызывает ptranspose_half(f_row2[1], f_row3[1])
1207 Записывает в f_row0 значение reinterpret_cast<half2*>(d_row4 + 1)
1208 Записывает в f_row1 значение reinterpret_cast<half2*>(d_row5 + 1)
1209 Записывает в f_row2 значение reinterpret_cast<half2*>(d_row6 + 1)
1210 Записывает в f_row3 значение reinterpret_cast<half2*>(d_row7 + 1)
1211 Вызывает ptranspose_half2(f_row0, f_row1, f_row2, f_row3)
1212 Вызывает ptranspose_half(f_row0[0], f_row1[0])
1213 Вызывает ptranspose_half(f_row0[1], f_row1[1])
1214 Вызывает ptranspose_half(f_row2[0], f_row3[0])
1215 Вызывает ptranspose_half(f_row2[1], f_row3[1])
```

<a id="sym-1793376"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1221 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::plset(const Eigen::half & a)
```

AST · строки 1221–1263

```
1222 Ветка препроцессора — #if defined(EIGEN_HIP_DEVICE_COMPILE)
1224   Объявляет — Packet4h2 r;
1225   Объявляет — half2* p_alias = reinterpret_cast<half2*>(&r);
1226   Записывает в p_alias[0] значение __halves2half2(a, __hadd(a, __float2half(1.0f)))
1227   Записывает в p_alias[1] значение __halves2half2(__hadd(a, __float2half(2.0f)), __hadd(a, __float2half(3.0f)))
1229   Записывает в p_alias[2] значение __halves2half2(__hadd(a, __float2half(4.0f)), __hadd(a, __float2half(5.0f)))
1231   Записывает в p_alias[3] значение __halves2half2(__hadd(a, __float2half(6.0f)), __hadd(a, __float2half(7.0f)))
1233   Возвращает r
1234   Ветка препроцессора — #elif defined(EIGEN_CUDA_HAS_FP16_ARITHMETIC)
1235     Объявляет — Packet4h2 r;
1236     Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1238     Объявляет — half2 b = pset1<half2>(a);
1239     Объявляет — half2 c;
1240     Объявляет — half2 half_offset0 = __halves2half2(__float2half(0.0f),__float2half(2.0f));
1241     Объявляет — half2 half_offset1 = __halves2half2(__float2half(4.0f),__float2half(6.0f));
1243     Записывает в c значение __hadd2(b, half_offset0)
1244     Записывает в r_alias[0] значение plset(__low2half(c))
1245     Записывает в r_alias[1] значение plset(__high2half(c))
1247     Записывает в c значение __hadd2(b, half_offset1)
1248     Записывает в r_alias[2] значение plset(__low2half(c))
1249     Записывает в r_alias[3] значение plset(__high2half(c))
1251     Возвращает r
1253     Ветка препроцессора — #else
1254       Объявляет — float f = __half2float(a);
1255       Объявляет — Packet4h2 r;
1256       Объявляет — half2* p_alias = reinterpret_cast<half2*>(&r);
1257       Записывает в p_alias[0] значение combine_half(a, __float2half(f + 1.0f))
1258       Записывает в p_alias[1] значение combine_half(__float2half(f + 2.0f), __float2half(f + 3.0f))
1259       Записывает в p_alias[2] значение combine_half(__float2half(f + 4.0f), __float2half(f + 5.0f))
1260       Записывает в p_alias[3] значение combine_half(__float2half(f + 6.0f), __float2half(f + 7.0f))
1261       Возвращает r
```

<a id="sym-1793377"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1267 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pselect(const Packet4h2 & mask,const Packet4h2 & a,const Packet4h2 & b)
```

AST · строки 1267–1279

```
1269 Объявляет — Packet4h2 r;
1270 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1271 Объявляет — const half2* mask_alias = reinterpret_cast<const half2*>(&mask);
1272 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1273 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1274 Записывает в r_alias[0] значение pselect(mask_alias[0], a_alias[0], b_alias[0])
1275 Записывает в r_alias[1] значение pselect(mask_alias[1], a_alias[1], b_alias[1])
1276 Записывает в r_alias[2] значение pselect(mask_alias[2], a_alias[2], b_alias[2])
1277 Записывает в r_alias[3] значение pselect(mask_alias[3], a_alias[3], b_alias[3])
1278 Возвращает r
```

<a id="sym-1793378"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1283 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pcmp_eq(const Packet4h2 & a,const Packet4h2 & b)
```

AST · строки 1283–1293

```
1284 Объявляет — Packet4h2 r;
1285 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1286 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1287 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1288 Записывает в r_alias[0] значение pcmp_eq(a_alias[0], b_alias[0])
1289 Записывает в r_alias[1] значение pcmp_eq(a_alias[1], b_alias[1])
1290 Записывает в r_alias[2] значение pcmp_eq(a_alias[2], b_alias[2])
1291 Записывает в r_alias[3] значение pcmp_eq(a_alias[3], b_alias[3])
1292 Возвращает r
```

<a id="sym-1793379"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1296 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pand(const Packet4h2 & a,const Packet4h2 & b)
```

Границы Ctags · строки 1296–1307

```
1298 Объявляет — Packet4h2 r;
1299 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1300 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1301 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1302 Записывает в r_alias[0] значение pand(a_alias[0], b_alias[0])
1303 Записывает в r_alias[1] значение pand(a_alias[1], b_alias[1])
1304 Записывает в r_alias[2] значение pand(a_alias[2], b_alias[2])
1305 Записывает в r_alias[3] значение pand(a_alias[3], b_alias[3])
1306 Возвращает r
```

<a id="sym-1793380"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1310 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::por(const Packet4h2 & a,const Packet4h2 & b)
```

Границы Ctags · строки 1310–1321

```
1312 Объявляет — Packet4h2 r;
1313 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1314 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1315 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1316 Записывает в r_alias[0] значение por(a_alias[0], b_alias[0])
1317 Записывает в r_alias[1] значение por(a_alias[1], b_alias[1])
1318 Записывает в r_alias[2] значение por(a_alias[2], b_alias[2])
1319 Записывает в r_alias[3] значение por(a_alias[3], b_alias[3])
1320 Возвращает r
```

<a id="sym-1793381"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1324 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pxor(const Packet4h2 & a,const Packet4h2 & b)
```

Границы Ctags · строки 1324–1335

```
1326 Объявляет — Packet4h2 r;
1327 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1328 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1329 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1330 Записывает в r_alias[0] значение pxor(a_alias[0], b_alias[0])
1331 Записывает в r_alias[1] значение pxor(a_alias[1], b_alias[1])
1332 Записывает в r_alias[2] значение pxor(a_alias[2], b_alias[2])
1333 Записывает в r_alias[3] значение pxor(a_alias[3], b_alias[3])
1334 Возвращает r
```

<a id="sym-1793382"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1339 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pandnot(const Packet4h2 & a,const Packet4h2 & b)
```

AST · строки 1339–1349

```
1340 Объявляет — Packet4h2 r;
1341 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1342 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1343 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1344 Записывает в r_alias[0] значение pandnot(a_alias[0], b_alias[0])
1345 Записывает в r_alias[1] значение pandnot(a_alias[1], b_alias[1])
1346 Записывает в r_alias[2] значение pandnot(a_alias[2], b_alias[2])
1347 Записывает в r_alias[3] значение pandnot(a_alias[3], b_alias[3])
1348 Возвращает r
```

<a id="sym-1793383"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1352 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::padd(const Packet4h2 & a,const Packet4h2 & b)
```

Границы Ctags · строки 1352–1363

```
1354 Объявляет — Packet4h2 r;
1355 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1356 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1357 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1358 Записывает в r_alias[0] значение padd(a_alias[0], b_alias[0])
1359 Записывает в r_alias[1] значение padd(a_alias[1], b_alias[1])
1360 Записывает в r_alias[2] значение padd(a_alias[2], b_alias[2])
1361 Записывает в r_alias[3] значение padd(a_alias[3], b_alias[3])
1362 Возвращает r
```

<a id="sym-1793384"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1366 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::psub(const Packet4h2 & a,const Packet4h2 & b)
```

Границы Ctags · строки 1366–1377

```
1368 Объявляет — Packet4h2 r;
1369 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1370 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1371 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1372 Записывает в r_alias[0] значение psub(a_alias[0], b_alias[0])
1373 Записывает в r_alias[1] значение psub(a_alias[1], b_alias[1])
1374 Записывает в r_alias[2] значение psub(a_alias[2], b_alias[2])
1375 Записывает в r_alias[3] значение psub(a_alias[3], b_alias[3])
1376 Возвращает r
```

<a id="sym-1793385"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1380 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pnegate(const Packet4h2 & a)
```

AST · строки 1380–1389

```
1381 Объявляет — Packet4h2 r;
1382 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1383 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1384 Записывает в r_alias[0] значение pnegate(a_alias[0])
1385 Записывает в r_alias[1] значение pnegate(a_alias[1])
1386 Записывает в r_alias[2] значение pnegate(a_alias[2])
1387 Записывает в r_alias[3] значение pnegate(a_alias[3])
1388 Возвращает r
```

<a id="sym-1793386"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1392 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pconj(const Packet4h2 & a)
```

AST · строки 1392–1394

```
1393 Возвращает a
```

<a id="sym-1793387"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1397 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pmul(const Packet4h2 & a,const Packet4h2 & b)
```

Границы Ctags · строки 1397–1408

```
1399 Объявляет — Packet4h2 r;
1400 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1401 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1402 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1403 Записывает в r_alias[0] значение pmul(a_alias[0], b_alias[0])
1404 Записывает в r_alias[1] значение pmul(a_alias[1], b_alias[1])
1405 Записывает в r_alias[2] значение pmul(a_alias[2], b_alias[2])
1406 Записывает в r_alias[3] значение pmul(a_alias[3], b_alias[3])
1407 Возвращает r
```

<a id="sym-1793388"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1411 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pmadd(const Packet4h2 & a,const Packet4h2 & b,const Packet4h2 & c)
```

Границы Ctags · строки 1411–1423

```
1413 Объявляет — Packet4h2 r;
1414 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1415 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1416 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1417 Объявляет — const half2* c_alias = reinterpret_cast<const half2*>(&c);
1418 Записывает в r_alias[0] значение pmadd(a_alias[0], b_alias[0], c_alias[0])
1419 Записывает в r_alias[1] значение pmadd(a_alias[1], b_alias[1], c_alias[1])
1420 Записывает в r_alias[2] значение pmadd(a_alias[2], b_alias[2], c_alias[2])
1421 Записывает в r_alias[3] значение pmadd(a_alias[3], b_alias[3], c_alias[3])
1422 Возвращает r
```

<a id="sym-1793389"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1426 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pdiv(const Packet4h2 & a,const Packet4h2 & b)
```

Границы Ctags · строки 1426–1437

```
1428 Объявляет — Packet4h2 r;
1429 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1430 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1431 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1432 Записывает в r_alias[0] значение pdiv(a_alias[0], b_alias[0])
1433 Записывает в r_alias[1] значение pdiv(a_alias[1], b_alias[1])
1434 Записывает в r_alias[2] значение pdiv(a_alias[2], b_alias[2])
1435 Записывает в r_alias[3] значение pdiv(a_alias[3], b_alias[3])
1436 Возвращает r
```

<a id="sym-1793390"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1440 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pmin(const Packet4h2 & a,const Packet4h2 & b)
```

Границы Ctags · строки 1440–1451

```
1442 Объявляет — Packet4h2 r;
1443 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1444 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1445 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1446 Записывает в r_alias[0] значение pmin(a_alias[0], b_alias[0])
1447 Записывает в r_alias[1] значение pmin(a_alias[1], b_alias[1])
1448 Записывает в r_alias[2] значение pmin(a_alias[2], b_alias[2])
1449 Записывает в r_alias[3] значение pmin(a_alias[3], b_alias[3])
1450 Возвращает r
```

<a id="sym-1793391"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1454 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pmax(const Packet4h2 & a,const Packet4h2 & b)
```

Границы Ctags · строки 1454–1465

```
1456 Объявляет — Packet4h2 r;
1457 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1458 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1459 Объявляет — const half2* b_alias = reinterpret_cast<const half2*>(&b);
1460 Записывает в r_alias[0] значение pmax(a_alias[0], b_alias[0])
1461 Записывает в r_alias[1] значение pmax(a_alias[1], b_alias[1])
1462 Записывает в r_alias[2] значение pmax(a_alias[2], b_alias[2])
1463 Записывает в r_alias[3] значение pmax(a_alias[3], b_alias[3])
1464 Возвращает r
```

<a id="sym-1793392"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1468 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux(const Packet4h2 & a)
```

Границы Ctags · строки 1468–1474

```
1470 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1472 Возвращает predux(a_alias[0]) + predux(a_alias[1]) + predux(a_alias[2]) + predux(a_alias[3])
```

<a id="sym-1793393"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1477 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_max(const Packet4h2 & a)
```

Границы Ctags · строки 1477–1493

```
1479 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1480 Объявляет — half2 m0 = combine_half(predux_max(a_alias[0]), predux_max(a_alias[1]));
1482 Объявляет — half2 m1 = combine_half(predux_max(a_alias[2]), predux_max(a_alias[3]));
1484 Объявляет — __half first = predux_max(m0);
1485 Объявляет — __half second = predux_max(m1);
1486 Ветка препроцессора — #if defined(EIGEN_CUDA_HAS_FP16_ARITHMETIC)
1487   Возвращает (__hgt(first, second) ? first : second)
1488   Ветка препроцессора — #else
1489     Объявляет — float ffirst = __half2float(first);
1490     Объявляет — float fsecond = __half2float(second);
1491     Возвращает (ffirst > fsecond)? first: second
```

<a id="sym-1793394"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1496 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_min(const Packet4h2 & a)
```

Границы Ctags · строки 1496–1512

```
1498 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1499 Объявляет — half2 m0 = combine_half(predux_min(a_alias[0]), predux_min(a_alias[1]));
1501 Объявляет — half2 m1 = combine_half(predux_min(a_alias[2]), predux_min(a_alias[3]));
1503 Объявляет — __half first = predux_min(m0);
1504 Объявляет — __half second = predux_min(m1);
1505 Ветка препроцессора — #if defined(EIGEN_CUDA_HAS_FP16_ARITHMETIC)
1506   Возвращает (__hlt(first, second) ? first : second)
1507   Ветка препроцессора — #else
1508     Объявляет — float ffirst = __half2float(first);
1509     Объявляет — float fsecond = __half2float(second);
1510     Возвращает (ffirst < fsecond)? first: second
```

<a id="sym-1793395"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1516 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::half Eigen::internal::predux_mul(const Packet4h2 & a)
```

Границы Ctags · строки 1516–1521

```
1518 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1519 Возвращает predux_mul(pmul(pmul(a_alias[0], a_alias[1]), pmul(a_alias[2], a_alias[3])))
```

<a id="sym-1793396"></a>

## Eigen::internal::plog1p

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1525 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::plog1p(const Packet4h2 & a)
```

AST · строки 1525–1534

```
1526 Объявляет — Packet4h2 r;
1527 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1528 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1529 Записывает в r_alias[0] значение plog1p(a_alias[0])
1530 Записывает в r_alias[1] значение plog1p(a_alias[1])
1531 Записывает в r_alias[2] значение plog1p(a_alias[2])
1532 Записывает в r_alias[3] значение plog1p(a_alias[3])
1533 Возвращает r
```

<a id="sym-1793397"></a>

## Eigen::internal::pexpm1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1538 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pexpm1(const Packet4h2 & a)
```

AST · строки 1538–1547

```
1539 Объявляет — Packet4h2 r;
1540 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1541 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1542 Записывает в r_alias[0] значение pexpm1(a_alias[0])
1543 Записывает в r_alias[1] значение pexpm1(a_alias[1])
1544 Записывает в r_alias[2] значение pexpm1(a_alias[2])
1545 Записывает в r_alias[3] значение pexpm1(a_alias[3])
1546 Возвращает r
```

<a id="sym-1793398"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1550 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::plog(const Packet4h2 & a)
```

Границы Ctags · строки 1550–1559

```
1551 Объявляет — Packet4h2 r;
1552 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1553 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1554 Записывает в r_alias[0] значение plog(a_alias[0])
1555 Записывает в r_alias[1] значение plog(a_alias[1])
1556 Записывает в r_alias[2] значение plog(a_alias[2])
1557 Записывает в r_alias[3] значение plog(a_alias[3])
1558 Возвращает r
```

<a id="sym-1793399"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1562 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pexp(const Packet4h2 & a)
```

Границы Ctags · строки 1562–1571

```
1563 Объявляет — Packet4h2 r;
1564 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1565 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1566 Записывает в r_alias[0] значение pexp(a_alias[0])
1567 Записывает в r_alias[1] значение pexp(a_alias[1])
1568 Записывает в r_alias[2] значение pexp(a_alias[2])
1569 Записывает в r_alias[3] значение pexp(a_alias[3])
1570 Возвращает r
```

<a id="sym-1793400"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1574 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::psqrt(const Packet4h2 & a)
```

Границы Ctags · строки 1574–1583

```
1575 Объявляет — Packet4h2 r;
1576 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1577 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1578 Записывает в r_alias[0] значение psqrt(a_alias[0])
1579 Записывает в r_alias[1] значение psqrt(a_alias[1])
1580 Записывает в r_alias[2] значение psqrt(a_alias[2])
1581 Записывает в r_alias[3] значение psqrt(a_alias[3])
1582 Возвращает r
```

<a id="sym-1793401"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1587 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::prsqrt(const Packet4h2 & a)
```

AST · строки 1587–1596

```
1588 Объявляет — Packet4h2 r;
1589 Объявляет — half2* r_alias = reinterpret_cast<half2*>(&r);
1590 Объявляет — const half2* a_alias = reinterpret_cast<const half2*>(&a);
1591 Записывает в r_alias[0] значение prsqrt(a_alias[0])
1592 Записывает в r_alias[1] значение prsqrt(a_alias[1])
1593 Записывает в r_alias[2] значение prsqrt(a_alias[2])
1594 Записывает в r_alias[3] значение prsqrt(a_alias[3])
1595 Возвращает r
```

<a id="sym-1793402"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1601 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::padd(const half2 & a,const half2 & b)
```

Границы Ctags · строки 1601–1614

```
1603 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
1604   Возвращает __hadd2(a, b)
1605   Ветка препроцессора — #else
1606     Объявляет — float a1 = __low2float(a);
1607     Объявляет — float a2 = __high2float(a);
1608     Объявляет — float b1 = __low2float(b);
1609     Объявляет — float b2 = __high2float(b);
1610     Объявляет — float r1 = a1 + b1;
1611     Объявляет — float r2 = a2 + b2;
1612     Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793403"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1617 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::pmul(const half2 & a,const half2 & b)
```

Границы Ctags · строки 1617–1630

```
1619 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
1620   Возвращает __hmul2(a, b)
1621   Ветка препроцессора — #else
1622     Объявляет — float a1 = __low2float(a);
1623     Объявляет — float a2 = __high2float(a);
1624     Объявляет — float b1 = __low2float(b);
1625     Объявляет — float b2 = __high2float(b);
1626     Объявляет — float r1 = a1 * b1;
1627     Объявляет — float r2 = a2 * b2;
1628     Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793404"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1633 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::pdiv(const half2 & a,const half2 & b)
```

Границы Ctags · строки 1633–1646

```
1635 Ветка препроцессора — #if defined(EIGEN_GPU_HAS_FP16_ARITHMETIC)
1636   Возвращает __h2div(a, b)
1637   Ветка препроцессора — #else
1638     Объявляет — float a1 = __low2float(a);
1639     Объявляет — float a2 = __high2float(a);
1640     Объявляет — float b1 = __low2float(b);
1641     Объявляет — float b2 = __high2float(b);
1642     Объявляет — float r1 = a1 / b1;
1643     Объявляет — float r2 = a2 / b2;
1644     Возвращает __floats2half2_rn(r1, r2)
```

<a id="sym-1793405"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1649 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::pmin(const half2 & a,const half2 & b)
```

Границы Ctags · строки 1649–1658

```
1651 Объявляет — float a1 = __low2float(a);
1652 Объявляет — float a2 = __high2float(a);
1653 Объявляет — float b1 = __low2float(b);
1654 Объявляет — float b2 = __high2float(b);
1655 Объявляет — __half r1 = a1 < b1 ? get_half2_low(a) : get_half2_low(b);
1656 Объявляет — __half r2 = a2 < b2 ? get_half2_high(a) : get_half2_high(b);
1657 Возвращает combine_half(r1, r2)
```

<a id="sym-1793406"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/PacketMath.h, строка 1661 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::pmax(const half2 & a,const half2 & b)
```

Границы Ctags · строки 1661–1670

```
1663 Объявляет — float a1 = __low2float(a);
1664 Объявляет — float a2 = __high2float(a);
1665 Объявляет — float b1 = __low2float(b);
1666 Объявляет — float b2 = __high2float(b);
1667 Объявляет — __half r1 = a1 > b1 ? get_half2_low(a) : get_half2_low(b);
1668 Объявляет — __half r2 = a2 > b2 ? get_half2_high(a) : get_half2_high(b);
1669 Возвращает combine_half(r1, r2)
```

<a id="sym-1793407"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/TypeCasting.h, строка 30 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pcast(const half2 & a,const half2 & b)
```

Границы Ctags · строки 30–34

```
31 Объявляет — float2 r1 = __half22float2(a);
32 Объявляет — float2 r2 = __half22float2(b);
33 Возвращает make_float4(r1.x, r1.y, r2.x, r2.y)
```

<a id="sym-1793408"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/TypeCasting.h, строка 37 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet4h2 Eigen::internal::pcast(const float4 & a,const float4 & b)
```

Границы Ctags · строки 37–45

```
38 Объявляет — Packet4h2 r;
39 Объявляет — half2* r_alias=reinterpret_cast<half2*>(&r);
40 Записывает в r_alias[0] значение __floats2half2_rn(a.x,a.y)
41 Записывает в r_alias[1] значение __floats2half2_rn(a.z,a.w)
42 Записывает в r_alias[2] значение __floats2half2_rn(b.x,b.y)
43 Записывает в r_alias[3] значение __floats2half2_rn(b.z,b.w)
44 Возвращает r
```

<a id="sym-1793409"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/TypeCasting.h, строка 56 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE float4 Eigen::internal::pcast(const Packet4h2 & a)
```

Границы Ctags · строки 56–67

```
58 Объявляет — float4 r;
59 Объявляет — const half2* a_alias=reinterpret_cast<const half2*>(&a);
60 Объявляет — float2 r1 = __half22float2(a_alias[0]);
61 Объявляет — float2 r2 = __half22float2(a_alias[1]);
62 Записывает в r.x значение static_cast<float>(r1.x)
63 Записывает в r.y значение static_cast<float>(r1.y)
64 Записывает в r.z значение static_cast<float>(r2.x)
65 Записывает в r.w значение static_cast<float>(r2.y)
66 Возвращает r
```

<a id="sym-1793410"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/GPU/TypeCasting.h, строка 69 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE half2 Eigen::internal::pcast(const float4 & a)
```

Возвращает результат __floats2half2_rn с аргументами a.x, a.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–72

```
71 Возвращает __floats2half2_rn(a.x, a.y)
```

<a id="sym-1793411"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 24 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf()
```

AST · строки 24–25

```
24 Пустое тело функции.
```

<a id="sym-1793412"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 26 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf(const std::complex<float> & a,const std::complex<float> & b)
```

AST · строки 26–30

```
28 Объявляет — Packet4f t = { std::real(a), std::imag(a), std::real(b), std::imag(b) };
29 Записывает в v значение t
```

<a id="sym-1793413"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 31 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf(const Packet4f & a)
```

Границы Ctags · строки 31–32

```
31 Пустое тело функции.
```

<a id="sym-1793414"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 33 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf(const Packet2cf & a)
```

Границы Ctags · строки 33–34

```
33 Пустое тело функции.
```

<a id="sym-1793415"></a>

## Eigen::internal::Packet2cf::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 35 · function

```
EIGEN_STRONG_INLINE Packet2cf & Eigen::internal::Packet2cf::operator =(const Packet2cf & b)
```

Границы Ctags · строки 35–38

```
36 Записывает в v значение b.v
37 Возвращает *this
```

<a id="sym-1793416"></a>

## Eigen::internal::Packet2cf::conjugate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 39 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::Packet2cf::conjugate(void) const
```

AST · строки 39–41

```
40 Возвращает Packet2cf((Packet4f)__builtin_msa_bnegi_d((v2u64)v, 63))
```

<a id="sym-1793417"></a>

## Eigen::internal::Packet2cf::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 42 · function

```
EIGEN_STRONG_INLINE Packet2cf & Eigen::internal::Packet2cf::operator *=(const Packet2cf & b)
```

Границы Ctags · строки 42–60

```
43 Объявляет — Packet4f v1, v2;
46 Записывает в v1 значение (Packet4f)__builtin_msa_ilvev_w((v4i32)v, (v4i32)v)
48 Записывает в v2 значение (Packet4f)__builtin_msa_ilvod_w((v4i32)v, (v4i32)v)
50 Записывает в v1 значение pmul(v1, b.v)
52 Записывает в v2 значение pmul(v2, b.v)
54 Записывает в v2 значение Packet2cf(v2).conjugate().v
56 Записывает в v2 значение (Packet4f)__builtin_msa_shf_w((v4i32)v2, EIGEN_MSA_SHF_I8(1, 0, 3, 2))
58 Записывает в v значение padd(v1, v2)
59 Возвращает *this
```

<a id="sym-1793418"></a>

## Eigen::internal::Packet2cf::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 61 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::Packet2cf::operator *(const Packet2cf & b) const
```

AST · строки 61–63

```
62 Возвращает Packet2cf(*this) *= b
```

<a id="sym-1793419"></a>

## Eigen::internal::Packet2cf::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 64 · function

```
EIGEN_STRONG_INLINE Packet2cf & Eigen::internal::Packet2cf::operator +=(const Packet2cf & b)
```

Границы Ctags · строки 64–67

```
65 Записывает в v значение padd(v, b.v)
66 Возвращает *this
```

<a id="sym-1793420"></a>

## Eigen::internal::Packet2cf::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 68 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::Packet2cf::operator +(const Packet2cf & b) const
```

AST · строки 68–70

```
69 Возвращает Packet2cf(*this) += b
```

<a id="sym-1793421"></a>

## Eigen::internal::Packet2cf::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 71 · function

```
EIGEN_STRONG_INLINE Packet2cf & Eigen::internal::Packet2cf::operator -=(const Packet2cf & b)
```

Границы Ctags · строки 71–74

```
72 Записывает в v значение psub(v, b.v)
73 Возвращает *this
```

<a id="sym-1793422"></a>

## Eigen::internal::Packet2cf::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 75 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::Packet2cf::operator -(const Packet2cf & b) const
```

AST · строки 75–77

```
76 Возвращает Packet2cf(*this) -= b
```

<a id="sym-1793423"></a>

## Eigen::internal::Packet2cf::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 78 · function

```
EIGEN_STRONG_INLINE Packet2cf & Eigen::internal::Packet2cf::operator /=(const Packet2cf & b)
```

Границы Ctags · строки 78–84

```
79 Обновляет *this операцией *= с b.conjugate()
80 Объявляет — Packet4f s = pmul<Packet4f>(b.v, b.v);
81 Записывает в s значение padd(s, (Packet4f)__builtin_msa_shf_w((v4i32)s, EIGEN_MSA_SHF_I8(1, 0, 3, 2)))
82 Записывает в v значение pdiv(v, s)
83 Возвращает *this
```

<a id="sym-1793424"></a>

## Eigen::internal::Packet2cf::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 85 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::Packet2cf::operator /(const Packet2cf & b) const
```

AST · строки 85–87

```
86 Возвращает Packet2cf(*this) /= b
```

<a id="sym-1793425"></a>

## Eigen::internal::Packet2cf::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 88 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::Packet2cf::operator -(void) const
```

AST · строки 88–90

```
89 Возвращает Packet2cf(pnegate(v))
```

<a id="sym-1793426"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 95 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const Packet2cf & value)
```

Границы Ctags · строки 95–101

```
96 Операция — os << "[ (" << value.v[0] << ", " << value.v[1] << "i)," "  (" << value.v[2] << ", " << value.v[3] << "i) ]"
100 Возвращает os
```

<a id="sym-1793427"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 135 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pset1(const std::complex<float> & from)
```

Границы Ctags · строки 135–142

```
136 Операция — EIGEN_MSA_DEBUG
138 Объявляет — float f0 = from.real(), f1 = from.imag();
139 Объявляет — Packet4f v0 = { f0, f0, f0, f0 };
140 Объявляет — Packet4f v1 = { f1, f1, f1, f1 };
141 Возвращает Packet2cf((Packet4f)__builtin_msa_ilvr_w((Packet4i)v1, (Packet4i)v0))
```

<a id="sym-1793428"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 145 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::padd(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 145–149

```
146 Операция — EIGEN_MSA_DEBUG
148 Возвращает a + b
```

<a id="sym-1793429"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 152 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::psub(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 152–156

```
153 Операция — EIGEN_MSA_DEBUG
155 Возвращает a - b
```

<a id="sym-1793430"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 159 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pnegate(const Packet2cf & a)
```

AST · строки 159–163

```
160 Операция — EIGEN_MSA_DEBUG
162 Возвращает -a
```

<a id="sym-1793431"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 166 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pconj(const Packet2cf & a)
```

AST · строки 166–170

```
167 Операция — EIGEN_MSA_DEBUG
169 Возвращает a.conjugate()
```

<a id="sym-1793432"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 173 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pmul(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 173–177

```
174 Операция — EIGEN_MSA_DEBUG
176 Возвращает a * b
```

<a id="sym-1793433"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 180 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pand(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 180–184

```
181 Операция — EIGEN_MSA_DEBUG
183 Возвращает Packet2cf(pand(a.v, b.v))
```

<a id="sym-1793434"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 187 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::por(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 187–191

```
188 Операция — EIGEN_MSA_DEBUG
190 Возвращает Packet2cf(por(a.v, b.v))
```

<a id="sym-1793435"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 194 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pxor(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 194–198

```
195 Операция — EIGEN_MSA_DEBUG
197 Возвращает Packet2cf(pxor(a.v, b.v))
```

<a id="sym-1793436"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 201 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pandnot(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 201–205

```
202 Операция — EIGEN_MSA_DEBUG
204 Возвращает Packet2cf(pandnot(a.v, b.v))
```

<a id="sym-1793437"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 208 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pload(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 208–212

```
209 Операция — EIGEN_MSA_DEBUG
211 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet2cf(pload<Packet4f>((const float*)from));
```

<a id="sym-1793438"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 215 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::ploadu(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 215–219

```
216 Операция — EIGEN_MSA_DEBUG
218 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet2cf(ploadu<Packet4f>((const float*)from));
```

<a id="sym-1793439"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 222 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::ploaddup(const std::complex<float> * from)
```

Границы Ctags · строки 222–226

```
223 Операция — EIGEN_MSA_DEBUG
225 Возвращает pset1<Packet2cf>(*from)
```

<a id="sym-1793440"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 229 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<float> * to,const Packet2cf & from)
```

AST · строки 229–234

```
231 Операция — EIGEN_MSA_DEBUG
233 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore<float>((float*)to, from.v);
```

<a id="sym-1793441"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 237 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<float> * to,const Packet2cf & from)
```

AST · строки 237–242

```
239 Операция — EIGEN_MSA_DEBUG
241 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu<float>((float*)to, from.v);
```

<a id="sym-1793442"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 245 · function

```
EIGEN_DEVICE_FUNC Packet2cf Eigen::internal::pgather(const std::complex<float> * from,Index stride)
```

Границы Ctags · строки 245–250

```
247 Операция — EIGEN_MSA_DEBUG
249 Возвращает Packet2cf(from[0 * stride], from[1 * stride])
```

<a id="sym-1793443"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 253 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<float> * to,const Packet2cf & from,Index stride)
```

AST · строки 253–261

```
256 Операция — EIGEN_MSA_DEBUG
258 Записывает в *to значение std::complex<float>(from.v[0], from.v[1])
259 Обновляет to операцией += с stride
260 Записывает в *to значение std::complex<float>(from.v[2], from.v[3])
```

<a id="sym-1793444"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 264 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const std::complex<float> * addr)
```

AST · строки 264–268

```
265 Операция — EIGEN_MSA_DEBUG
267 Вызывает prefetch(reinterpret_cast<const float*>(addr))
```

<a id="sym-1793445"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 271 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::pfirst(const Packet2cf & a)
```

Границы Ctags · строки 271–275

```
272 Операция — EIGEN_MSA_DEBUG
274 Возвращает std::complex<float>(a.v[0], a.v[1])
```

<a id="sym-1793446"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 278 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::preverse(const Packet2cf & a)
```

AST · строки 278–282

```
279 Операция — EIGEN_MSA_DEBUG
281 Возвращает Packet2cf((Packet4f)__builtin_msa_shf_w((v4i32)a.v, EIGEN_MSA_SHF_I8(2, 3, 0, 1)))
```

<a id="sym-1793447"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 285 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcplxflip(const Packet2cf & a)
```

AST · строки 285–289

```
286 Операция — EIGEN_MSA_DEBUG
288 Возвращает Packet2cf((Packet4f)__builtin_msa_shf_w((v4i32)a.v, EIGEN_MSA_SHF_I8(1, 0, 3, 2)))
```

<a id="sym-1793448"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 292 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux(const Packet2cf & a)
```

Границы Ctags · строки 292–298

```
293 Операция — EIGEN_MSA_DEBUG
295 Объявляет — Packet4f value = (Packet4f)preverse((Packet2d)a.v);
296 Обновляет value операцией += с a.v
297 Возвращает std::complex<float>(value[0], value[1])
```

<a id="sym-1793449"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 301 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux_mul(const Packet2cf & a)
```

Границы Ctags · строки 301–306

```
302 Операция — EIGEN_MSA_DEBUG
304 Возвращает std::complex<float>((a.v[0] * a.v[2]) - (a.v[1] * a.v[3]), (a.v[0] * a.v[3]) + (a.v[1] * a.v[2]))
```

<a id="sym-1793450"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 308 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet2cf,Packet4f)
```

Границы Ctags · строки 308–315

```
312 Операция — EIGEN_MSA_DEBUG
314 Возвращает a / b
```

<a id="sym-1793451"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 317 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const PacketBlock<Packet2cf,2> & value)
```

Границы Ctags · строки 317–320

```
318 Операция — os << "[ " << value.packet[0] << ", " << std::endl << "  " << value.packet[1] << " ]"
319 Возвращает os
```

<a id="sym-1793452"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 322 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet2cf,2> & kernel)
```

AST · строки 322–330

```
323 Операция — EIGEN_MSA_DEBUG
325 Объявляет — Packet4f tmp = (Packet4f)__builtin_msa_ilvl_d((v2i64)kernel.packet[1].v, (v2i64)kernel.packet[0].v);
327 Записывает в kernel.packet[0].v значение (Packet4f)__builtin_msa_ilvr_d((v2i64)kernel.packet[1].v, (v2i64)kernel.packet[0].v)
329 Записывает в kernel.packet[1].v значение tmp
```

<a id="sym-1793453"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 333 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pblend(const Selector<2> & ifPacket,const Packet2cf & thenPacket,const Packet2cf & elsePacket)
```

AST · строки 333–337

```
335 Возвращает (Packet2cf)(Packet4f)pblend<Packet2d>(ifPacket, (Packet2d)thenPacket.v, (Packet2d)elsePacket.v)
```

<a id="sym-1793454"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 342 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd()
```

AST · строки 342–343

```
342 Пустое тело функции.
```

<a id="sym-1793455"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 344 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd(const std::complex<double> & a)
```

AST · строки 344–347

```
345 Записывает в v[0] значение std::real(a)
346 Записывает в v[1] значение std::imag(a)
```

<a id="sym-1793456"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 348 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd(const Packet2d & a)
```

Границы Ctags · строки 348–349

```
348 Пустое тело функции.
```

<a id="sym-1793457"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 350 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd(const Packet1cd & a)
```

Границы Ctags · строки 350–351

```
350 Пустое тело функции.
```

<a id="sym-1793458"></a>

## Eigen::internal::Packet1cd::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 352 · function

```
EIGEN_STRONG_INLINE Packet1cd & Eigen::internal::Packet1cd::operator =(const Packet1cd & b)
```

Границы Ctags · строки 352–355

```
353 Записывает в v значение b.v
354 Возвращает *this
```

<a id="sym-1793459"></a>

## Eigen::internal::Packet1cd::conjugate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 356 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::Packet1cd::conjugate(void) const
```

AST · строки 356–359

```
357 Объявляет — static const v2u64 p2ul_CONJ_XOR = { 0x0, 0x8000000000000000 };
358 Возвращает (Packet1cd)pxor(v, (Packet2d)p2ul_CONJ_XOR)
```

<a id="sym-1793460"></a>

## Eigen::internal::Packet1cd::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 360 · function

```
EIGEN_STRONG_INLINE Packet1cd & Eigen::internal::Packet1cd::operator *=(const Packet1cd & b)
```

Границы Ctags · строки 360–378

```
361 Объявляет — Packet2d v1, v2;
364 Записывает в v1 значение (Packet2d)__builtin_msa_ilvev_d((v2i64)v, (v2i64)v)
366 Записывает в v2 значение (Packet2d)__builtin_msa_ilvod_d((v2i64)v, (v2i64)v)
368 Записывает в v1 значение pmul(v1, b.v)
370 Записывает в v2 значение pmul(v2, b.v)
372 Записывает в v2 значение Packet1cd(v2).conjugate().v
374 Записывает в v2 значение (Packet2d)__builtin_msa_shf_w((v4i32)v2, EIGEN_MSA_SHF_I8(2, 3, 0, 1))
376 Записывает в v значение padd(v1, v2)
377 Возвращает *this
```

<a id="sym-1793461"></a>

## Eigen::internal::Packet1cd::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 379 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::Packet1cd::operator *(const Packet1cd & b) const
```

AST · строки 379–381

```
380 Возвращает Packet1cd(*this) *= b
```

<a id="sym-1793462"></a>

## Eigen::internal::Packet1cd::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 382 · function

```
EIGEN_STRONG_INLINE Packet1cd & Eigen::internal::Packet1cd::operator +=(const Packet1cd & b)
```

Границы Ctags · строки 382–385

```
383 Записывает в v значение padd(v, b.v)
384 Возвращает *this
```

<a id="sym-1793463"></a>

## Eigen::internal::Packet1cd::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 386 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::Packet1cd::operator +(const Packet1cd & b) const
```

AST · строки 386–388

```
387 Возвращает Packet1cd(*this) += b
```

<a id="sym-1793464"></a>

## Eigen::internal::Packet1cd::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 389 · function

```
EIGEN_STRONG_INLINE Packet1cd & Eigen::internal::Packet1cd::operator -=(const Packet1cd & b)
```

Границы Ctags · строки 389–392

```
390 Записывает в v значение psub(v, b.v)
391 Возвращает *this
```

<a id="sym-1793465"></a>

## Eigen::internal::Packet1cd::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 393 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::Packet1cd::operator -(const Packet1cd & b) const
```

AST · строки 393–395

```
394 Возвращает Packet1cd(*this) -= b
```

<a id="sym-1793466"></a>

## Eigen::internal::Packet1cd::operator /=

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 396 · function

```
EIGEN_STRONG_INLINE Packet1cd & Eigen::internal::Packet1cd::operator /=(const Packet1cd & b)
```

Границы Ctags · строки 396–402

```
397 Обновляет *this операцией *= с b.conjugate()
398 Объявляет — Packet2d s = pmul<Packet2d>(b.v, b.v);
399 Записывает в s значение padd(s, preverse<Packet2d>(s))
400 Записывает в v значение pdiv(v, s)
401 Возвращает *this
```

<a id="sym-1793467"></a>

## Eigen::internal::Packet1cd::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 403 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::Packet1cd::operator /(const Packet1cd & b) const
```

AST · строки 403–405

```
404 Возвращает Packet1cd(*this) /= b
```

<a id="sym-1793468"></a>

## Eigen::internal::Packet1cd::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 406 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::Packet1cd::operator -(void) const
```

AST · строки 406–408

```
407 Возвращает Packet1cd(pnegate(v))
```

<a id="sym-1793469"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 413 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const Packet1cd & value)
```

Границы Ctags · строки 413–416

```
414 Операция — os << "[ (" << value.v[0] << ", " << value.v[1] << "i) ]"
415 Возвращает os
```

<a id="sym-1793470"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 449 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pload(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 449–453

```
450 Операция — EIGEN_MSA_DEBUG
452 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet1cd(pload<Packet2d>((const double*)from));
```

<a id="sym-1793471"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 456 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::ploadu(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 456–460

```
457 Операция — EIGEN_MSA_DEBUG
459 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet1cd(ploadu<Packet2d>((const double*)from));
```

<a id="sym-1793472"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 463 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pset1(const std::complex<double> & from)
```

Границы Ctags · строки 463–467

```
464 Операция — EIGEN_MSA_DEBUG
466 Возвращает Packet1cd(from)
```

<a id="sym-1793473"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 470 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::padd(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 470–474

```
471 Операция — EIGEN_MSA_DEBUG
473 Возвращает a + b
```

<a id="sym-1793474"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 477 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::psub(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 477–481

```
478 Операция — EIGEN_MSA_DEBUG
480 Возвращает a - b
```

<a id="sym-1793475"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 484 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pnegate(const Packet1cd & a)
```

AST · строки 484–488

```
485 Операция — EIGEN_MSA_DEBUG
487 Возвращает -a
```

<a id="sym-1793476"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 491 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pconj(const Packet1cd & a)
```

AST · строки 491–495

```
492 Операция — EIGEN_MSA_DEBUG
494 Возвращает a.conjugate()
```

<a id="sym-1793477"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 498 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pmul(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 498–502

```
499 Операция — EIGEN_MSA_DEBUG
501 Возвращает a * b
```

<a id="sym-1793478"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 505 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pand(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 505–509

```
506 Операция — EIGEN_MSA_DEBUG
508 Возвращает Packet1cd(pand(a.v, b.v))
```

<a id="sym-1793479"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 512 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::por(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 512–516

```
513 Операция — EIGEN_MSA_DEBUG
515 Возвращает Packet1cd(por(a.v, b.v))
```

<a id="sym-1793480"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 519 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pxor(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 519–523

```
520 Операция — EIGEN_MSA_DEBUG
522 Возвращает Packet1cd(pxor(a.v, b.v))
```

<a id="sym-1793481"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 526 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pandnot(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 526–530

```
527 Операция — EIGEN_MSA_DEBUG
529 Возвращает Packet1cd(pandnot(a.v, b.v))
```

<a id="sym-1793482"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 533 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::ploaddup(const std::complex<double> * from)
```

Границы Ctags · строки 533–537

```
534 Операция — EIGEN_MSA_DEBUG
536 Возвращает pset1<Packet1cd>(*from)
```

<a id="sym-1793483"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 540 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<double> * to,const Packet1cd & from)
```

AST · строки 540–545

```
542 Операция — EIGEN_MSA_DEBUG
544 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore<double>((double*)to, from.v);
```

<a id="sym-1793484"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 548 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<double> * to,const Packet1cd & from)
```

AST · строки 548–553

```
550 Операция — EIGEN_MSA_DEBUG
552 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu<double>((double*)to, from.v);
```

<a id="sym-1793485"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 556 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const std::complex<double> * addr)
```

AST · строки 556–560

```
557 Операция — EIGEN_MSA_DEBUG
559 Вызывает prefetch(reinterpret_cast<const double*>(addr))
```

<a id="sym-1793486"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 563 · function

```
EIGEN_DEVICE_FUNC Packet1cd Eigen::internal::pgather(const std::complex<double> * from,Index stride)
```

Границы Ctags · строки 563–571

```
565 Операция — EIGEN_MSA_DEBUG
567 Объявляет — Packet1cd res;
568 Записывает в res.v[0] значение std::real(from[0])
569 Записывает в res.v[1] значение std::imag(from[0])
570 Возвращает res
```

<a id="sym-1793487"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 574 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<double> * to,const Packet1cd & from,Index stride)
```

AST · строки 574–581

```
578 Операция — EIGEN_MSA_DEBUG
580 Вызывает pstore(to, from)
```

<a id="sym-1793488"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 584 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::pfirst(const Packet1cd & a)
```

Границы Ctags · строки 584–588

```
585 Операция — EIGEN_MSA_DEBUG
587 Возвращает std::complex<double>(a.v[0], a.v[1])
```

<a id="sym-1793489"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 591 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::preverse(const Packet1cd & a)
```

AST · строки 591–595

```
592 Операция — EIGEN_MSA_DEBUG
594 Возвращает a
```

<a id="sym-1793490"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 598 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux(const Packet1cd & a)
```

Границы Ctags · строки 598–602

```
599 Операция — EIGEN_MSA_DEBUG
601 Возвращает pfirst(a)
```

<a id="sym-1793491"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 605 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux_mul(const Packet1cd & a)
```

Границы Ctags · строки 605–609

```
606 Операция — EIGEN_MSA_DEBUG
608 Возвращает pfirst(a)
```

<a id="sym-1793492"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 611 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet1cd,Packet2d)
```

Границы Ctags · строки 611–618

```
615 Операция — EIGEN_MSA_DEBUG
617 Возвращает a / b
```

<a id="sym-1793493"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 620 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pcplxflip(const Packet1cd & x)
```

AST · строки 620–624

```
621 Операция — EIGEN_MSA_DEBUG
623 Возвращает Packet1cd(preverse(Packet2d(x.v)))
```

<a id="sym-1793494"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 626 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const PacketBlock<Packet1cd,2> & value)
```

Границы Ctags · строки 626–629

```
627 Операция — os << "[ " << value.packet[0] << ", " << std::endl << "  " << value.packet[1] << " ]"
628 Возвращает os
```

<a id="sym-1793495"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/Complex.h, строка 631 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet1cd,2> & kernel)
```

AST · строки 631–642

```
632 Операция — EIGEN_MSA_DEBUG
634 Объявляет — Packet2d v1, v2;
636 Записывает в v1 значение (Packet2d)__builtin_msa_ilvev_d((v2i64)kernel.packet[0].v, (v2i64)kernel.packet[1].v)
638 Записывает в v2 значение (Packet2d)__builtin_msa_ilvod_d((v2i64)kernel.packet[0].v, (v2i64)kernel.packet[1].v)
640 Записывает в kernel.packet[0].v значение v1
641 Записывает в kernel.packet[1].v значение v2
```

<a id="sym-1793496"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/MathFunctions.h, строка 35 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::plog(const Packet4f & _x)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1793496)

<a id="sym-1793497"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/MathFunctions.h, строка 123 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::pexp(const Packet4f & _x)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1793497)

<a id="sym-1793498"></a>

## Eigen::internal::ptanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/MathFunctions.h, строка 176 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::ptanh(const Packet4f & _x)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1793498)

<a id="sym-1793499"></a>

## Eigen::internal::psincos_inner_msa_float

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/MathFunctions.h, строка 231 · function

```
Packet4f Eigen::internal::psincos_inner_msa_float(const Packet4f & _x)
```

Текст тела в диапазоне Ctags · строки 231–310

```
232 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(sincos_max_arg, 13176795.0f);  // Approx. (2**24) / (4/Pi).
233 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(minus_cephes_DP1, -0.78515625f);
234 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(minus_cephes_DP2, -2.4187564849853515625e-4f);
235 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(minus_cephes_DP3, -3.77489497744594108e-8f);
236 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(sincof_p0, -1.9515295891e-4f);
237 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(sincof_p1, 8.3321608736e-3f);
238 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(sincof_p2, -1.6666654611e-1f);
239 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(coscof_p0, 2.443315711809948e-5f);
240 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(coscof_p1, -1.388731625493765e-3f);
241 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(coscof_p2, 4.166664568298827e-2f);
242 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(cephes_FOPI, 1.27323954473516f);  // 4/Pi.
243 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(half, 0.5f);
244 Строка реализации — static _EIGEN_DECLARE_CONST_Packet4f(1, 1.0f);
246 Строка реализации — Packet4f x = pabs(_x);
249 Строка реализации — Packet4f zero_or_nan_if_inf = psub(_x, _x);
250 Строка реализации — x = padd(x, zero_or_nan_if_inf);
253 Строка реализации — Packet4i small_or_nan_mask = __builtin_msa_fcult_w(x, p4f_sincos_max_arg);
254 Строка реализации — x = pand(x, (Packet4f)small_or_nan_mask);
257 Строка реализации — Packet4f y = pmul(x, p4f_cephes_FOPI);
259 Строка реализации — Packet4i y_int = __builtin_msa_ftrunc_s_w(y);
263 Строка реализации — Packet4i y_int1 = __builtin_msa_addvi_w(y_int, 1);
264 Строка реализации — Packet4i y_int2 = (Packet4i)__builtin_msa_bclri_w((Packet4ui)y_int1, 0); // bclri = bit-clear
265 Строка реализации — y = __builtin_msa_ffint_s_w(y_int2);
268 Строка реализации — Packet4i sign_mask = sine ? pxor(__builtin_msa_slli_w(y_int1, 29), (Packet4i)_x)
269 Строка реализации — : __builtin_msa_slli_w(__builtin_msa_addvi_w(y_int, 3), 29);
273 Строка реализации — Packet4i poly_mask = __builtin_msa_ceqi_w(__builtin_msa_slli_w(y_int2, 30), 0);
278 Строка реализации — Packet4f tmp1 = pmul(y, p4f_minus_cephes_DP1);
279 Строка реализации — Packet4f tmp2 = pmul(y, p4f_minus_cephes_DP2);
280 Строка реализации — Packet4f tmp3 = pmul(y, p4f_minus_cephes_DP3);
281 Строка реализации — x = padd(x, tmp1);
282 Строка реализации — x = padd(x, tmp2);
283 Строка реализации — x = padd(x, tmp3);
286 Строка реализации — y = p4f_coscof_p0;
287 Строка реализации — Packet4f z = pmul(x, x);
288 Строка реализации — y = pmadd(y, z, p4f_coscof_p1);
289 Строка реализации — y = pmadd(y, z, p4f_coscof_p2);
290 Строка реализации — y = pmul(y, z);
291 Строка реализации — y = pmul(y, z);
292 Строка реализации — y = __builtin_msa_fmsub_w(y, z, p4f_half);
293 Строка реализации — y = padd(y, p4f_1);
296 Строка реализации — Packet4f y2 = p4f_sincof_p0;
297 Строка реализации — y2 = pmadd(y2, z, p4f_sincof_p1);
298 Строка реализации — y2 = pmadd(y2, z, p4f_sincof_p2);
299 Строка реализации — y2 = pmul(y2, z);
300 Строка реализации — y2 = pmadd(y2, x, x);
303 Строка реализации — y = sine ? (Packet4f)__builtin_msa_bsel_v((v16u8)poly_mask, (v16u8)y, (v16u8)y2)
304 Строка реализации — : (Packet4f)__builtin_msa_bsel_v((v16u8)poly_mask, (v16u8)y2, (v16u8)y);
307 Строка реализации — sign_mask = pxor(sign_mask, (Packet4i)y);
308 Строка реализации — y = (Packet4f)__builtin_msa_binsli_w((v4u32)y, (v4u32)sign_mask, 0); // binsli = bit-insert-left
309 Возвращает — return y;
```

<a id="sym-1793500"></a>

## Eigen::internal::psin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/MathFunctions.h, строка 314 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::psin(const Packet4f & x)
```

AST · строки 314–316

```
315 Возвращает psincos_inner_msa_float</* sine */ true>(x)
```

<a id="sym-1793501"></a>

## Eigen::internal::pcos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/MathFunctions.h, строка 320 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::pcos(const Packet4f & x)
```

AST · строки 320–322

```
321 Возвращает psincos_inner_msa_float</* sine */ false>(x)
```

<a id="sym-1793502"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/MathFunctions.h, строка 326 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::pexp(const Packet2d & _x)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1793502)

<a id="sym-1793503"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 58 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const Packet4f & value)
```

Границы Ctags · строки 58–61

```
59 Операция — os << "[ " << value[0] << ", " << value[1] << ", " << value[2] << ", " << value[3] << " ]"
60 Возвращает os
```

<a id="sym-1793504"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 63 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const Packet4i & value)
```

Границы Ctags · строки 63–66

```
64 Операция — os << "[ " << value[0] << ", " << value[1] << ", " << value[2] << ", " << value[3] << " ]"
65 Возвращает os
```

<a id="sym-1793505"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 68 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const Packet4ui & value)
```

Границы Ctags · строки 68–71

```
69 Операция — os << "[ " << value[0] << ", " << value[1] << ", " << value[2] << ", " << value[3] << " ]"
70 Возвращает os
```

<a id="sym-1793506"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 129 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pset1(const float & from)
```

Границы Ctags · строки 129–134

```
130 Операция — EIGEN_MSA_DEBUG
132 Объявляет — Packet4f v = { from, from, from, from };
133 Возвращает v
```

<a id="sym-1793507"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 137 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pset1(const int32_t & from)
```

Границы Ctags · строки 137–141

```
138 Операция — EIGEN_MSA_DEBUG
140 Возвращает __builtin_msa_fill_w(from)
```

<a id="sym-1793508"></a>

## Eigen::internal::pload1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 144 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pload1(const float * from)
```

Границы Ctags · строки 144–150

```
145 Операция — EIGEN_MSA_DEBUG
147 Объявляет — float f = *from;
148 Объявляет — Packet4f v = { f, f, f, f };
149 Возвращает v
```

<a id="sym-1793509"></a>

## Eigen::internal::pload1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 153 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pload1(const int32_t * from)
```

Границы Ctags · строки 153–157

```
154 Операция — EIGEN_MSA_DEBUG
156 Возвращает __builtin_msa_fill_w(*from)
```

<a id="sym-1793510"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 160 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::padd(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 160–164

```
161 Операция — EIGEN_MSA_DEBUG
163 Возвращает __builtin_msa_fadd_w(a, b)
```

<a id="sym-1793511"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 167 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::padd(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 167–171

```
168 Операция — EIGEN_MSA_DEBUG
170 Возвращает __builtin_msa_addv_w(a, b)
```

<a id="sym-1793512"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 174 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::plset(const float & a)
```

Границы Ctags · строки 174–179

```
175 Операция — EIGEN_MSA_DEBUG
177 Объявляет — static const Packet4f countdown = { 0.0f, 1.0f, 2.0f, 3.0f };
178 Возвращает padd(pset1<Packet4f>(a), countdown)
```

<a id="sym-1793513"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 182 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::plset(const int32_t & a)
```

Границы Ctags · строки 182–187

```
183 Операция — EIGEN_MSA_DEBUG
185 Объявляет — static const Packet4i countdown = { 0, 1, 2, 3 };
186 Возвращает padd(pset1<Packet4i>(a), countdown)
```

<a id="sym-1793514"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 190 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::psub(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 190–194

```
191 Операция — EIGEN_MSA_DEBUG
193 Возвращает __builtin_msa_fsub_w(a, b)
```

<a id="sym-1793515"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 197 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::psub(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 197–201

```
198 Операция — EIGEN_MSA_DEBUG
200 Возвращает __builtin_msa_subv_w(a, b)
```

<a id="sym-1793516"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 204 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pnegate(const Packet4f & a)
```

AST · строки 204–208

```
205 Операция — EIGEN_MSA_DEBUG
207 Возвращает (Packet4f)__builtin_msa_bnegi_w((v4u32)a, 31)
```

<a id="sym-1793517"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 211 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pnegate(const Packet4i & a)
```

AST · строки 211–215

```
212 Операция — EIGEN_MSA_DEBUG
214 Возвращает __builtin_msa_addvi_w((v4i32)__builtin_msa_nori_b((v16u8)a, 0), 1)
```

<a id="sym-1793518"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 218 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pconj(const Packet4f & a)
```

AST · строки 218–222

```
219 Операция — EIGEN_MSA_DEBUG
221 Возвращает a
```

<a id="sym-1793519"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 225 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pconj(const Packet4i & a)
```

AST · строки 225–229

```
226 Операция — EIGEN_MSA_DEBUG
228 Возвращает a
```

<a id="sym-1793520"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 232 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmul(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 232–236

```
233 Операция — EIGEN_MSA_DEBUG
235 Возвращает __builtin_msa_fmul_w(a, b)
```

<a id="sym-1793521"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 239 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmul(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 239–243

```
240 Операция — EIGEN_MSA_DEBUG
242 Возвращает __builtin_msa_mulv_w(a, b)
```

<a id="sym-1793522"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 246 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pdiv(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 246–250

```
247 Операция — EIGEN_MSA_DEBUG
249 Возвращает __builtin_msa_fdiv_w(a, b)
```

<a id="sym-1793523"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 253 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pdiv(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 253–257

```
254 Операция — EIGEN_MSA_DEBUG
256 Возвращает __builtin_msa_div_s_w(a, b)
```

<a id="sym-1793524"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 260 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmadd(const Packet4f & a,const Packet4f & b,const Packet4f & c)
```

AST · строки 260–264

```
261 Операция — EIGEN_MSA_DEBUG
263 Возвращает __builtin_msa_fmadd_w(c, a, b)
```

<a id="sym-1793525"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 267 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmadd(const Packet4i & a,const Packet4i & b,const Packet4i & c)
```

AST · строки 267–278

```
268 Операция — EIGEN_MSA_DEBUG
271 Объявляет — Packet4i value = c;
272 Операция — __asm__("maddv.w %w[value], %w[a], %w[b]\n" // Outputs : [value] "+f"(value) // Inputs : [a] "f"(a), [b] "f"(b))
277 Возвращает value
```

<a id="sym-1793526"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 281 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pand(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 281–285

```
282 Операция — EIGEN_MSA_DEBUG
284 Возвращает (Packet4f)__builtin_msa_and_v((v16u8)a, (v16u8)b)
```

<a id="sym-1793527"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 288 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pand(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 288–292

```
289 Операция — EIGEN_MSA_DEBUG
291 Возвращает (Packet4i)__builtin_msa_and_v((v16u8)a, (v16u8)b)
```

<a id="sym-1793528"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 295 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::por(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 295–299

```
296 Операция — EIGEN_MSA_DEBUG
298 Возвращает (Packet4f)__builtin_msa_or_v((v16u8)a, (v16u8)b)
```

<a id="sym-1793529"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 302 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::por(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 302–306

```
303 Операция — EIGEN_MSA_DEBUG
305 Возвращает (Packet4i)__builtin_msa_or_v((v16u8)a, (v16u8)b)
```

<a id="sym-1793530"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 309 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pxor(const Packet4f & a,const Packet4f & b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_PACKET_MATH_MSA_H
```

Границы Ctags · строки 309–313

```
310 Операция — EIGEN_MSA_DEBUG
312 Возвращает (Packet4f)__builtin_msa_xor_v((v16u8)a, (v16u8)b)
```

<a id="sym-1793531"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 316 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pxor(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 316–320

```
317 Операция — EIGEN_MSA_DEBUG
319 Возвращает (Packet4i)__builtin_msa_xor_v((v16u8)a, (v16u8)b)
```

<a id="sym-1793532"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 323 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pandnot(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 323–327

```
324 Операция — EIGEN_MSA_DEBUG
326 Возвращает pand(a, (Packet4f)__builtin_msa_xori_b((v16u8)b, 255))
```

<a id="sym-1793533"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 330 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pandnot(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 330–334

```
331 Операция — EIGEN_MSA_DEBUG
333 Возвращает pand(a, (Packet4i)__builtin_msa_xori_b((v16u8)b, 255))
```

<a id="sym-1793534"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 337 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmin(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 337–349

```
338 Операция — EIGEN_MSA_DEBUG
340 Ветка препроцессора — #if EIGEN_FAST_MATH
342   Возвращает __builtin_msa_fmin_w(a, b)
343   Ветка препроцессора — #else
345     Объявляет — Packet4i aNaN = __builtin_msa_fcun_w(a, a);
346     Объявляет — Packet4i aMinOrNaN = por(__builtin_msa_fclt_w(a, b), aNaN);
347     Возвращает (Packet4f)__builtin_msa_bsel_v((v16u8)aMinOrNaN, (v16u8)b, (v16u8)a)
```

<a id="sym-1793535"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 352 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmin(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 352–356

```
353 Операция — EIGEN_MSA_DEBUG
355 Возвращает __builtin_msa_min_s_w(a, b)
```

<a id="sym-1793536"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 359 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmax(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 359–371

```
360 Операция — EIGEN_MSA_DEBUG
362 Ветка препроцессора — #if EIGEN_FAST_MATH
364   Возвращает __builtin_msa_fmax_w(a, b)
365   Ветка препроцессора — #else
367     Объявляет — Packet4i aNaN = __builtin_msa_fcun_w(a, a);
368     Объявляет — Packet4i aMaxOrNaN = por(__builtin_msa_fclt_w(b, a), aNaN);
369     Возвращает (Packet4f)__builtin_msa_bsel_v((v16u8)aMaxOrNaN, (v16u8)b, (v16u8)a)
```

<a id="sym-1793537"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 374 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmax(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 374–378

```
375 Операция — EIGEN_MSA_DEBUG
377 Возвращает __builtin_msa_max_s_w(a, b)
```

<a id="sym-1793538"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 381 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pload(const float * from)
```

Границы Ctags с фрагментами · строки 381–385

```
382 Операция — EIGEN_MSA_DEBUG
384 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return (Packet4f)
384 Вызывает __builtin_msa_ld_w(const_cast<float*>(from), 0)
```

<a id="sym-1793539"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 388 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pload(const int32_t * from)
```

Границы Ctags с фрагментами · строки 388–392

```
389 Операция — EIGEN_MSA_DEBUG
391 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return __builtin_msa_ld_w(const_cast<int32_t*>(from), 0);
```

<a id="sym-1793540"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 395 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::ploadu(const float * from)
```

Границы Ctags с фрагментами · строки 395–399

```
396 Операция — EIGEN_MSA_DEBUG
398 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return (Packet4f)
398 Вызывает __builtin_msa_ld_w(const_cast<float*>(from), 0)
```

<a id="sym-1793541"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 402 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::ploadu(const int32_t * from)
```

Границы Ctags с фрагментами · строки 402–406

```
403 Операция — EIGEN_MSA_DEBUG
405 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return (Packet4i)
405 Вызывает __builtin_msa_ld_w(const_cast<int32_t*>(from), 0)
```

<a id="sym-1793542"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 409 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::ploaddup(const float * from)
```

AST · строки 409–416

```
410 Операция — EIGEN_MSA_DEBUG
412 Объявляет — float f0 = from[0], f1 = from[1];
413 Объявляет — Packet4f v0 = { f0, f0, f0, f0 };
414 Объявляет — Packet4f v1 = { f1, f1, f1, f1 };
415 Возвращает (Packet4f)__builtin_msa_ilvr_d((v2i64)v1, (v2i64)v0)
```

<a id="sym-1793543"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 419 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::ploaddup(const int32_t * from)
```

AST · строки 419–426

```
420 Операция — EIGEN_MSA_DEBUG
422 Объявляет — int32_t i0 = from[0], i1 = from[1];
423 Объявляет — Packet4i v0 = { i0, i0, i0, i0 };
424 Объявляет — Packet4i v1 = { i1, i1, i1, i1 };
425 Возвращает (Packet4i)__builtin_msa_ilvr_d((v2i64)v1, (v2i64)v0)
```

<a id="sym-1793544"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 429 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(float * to,const Packet4f & from)
```

AST · строки 429–433

```
430 Операция — EIGEN_MSA_DEBUG
432 Объявляет — EIGEN_DEBUG_ALIGNED_STORE __builtin_msa_st_w((Packet4i)from, to, 0);
```

<a id="sym-1793545"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 436 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(int32_t * to,const Packet4i & from)
```

AST · строки 436–440

```
437 Операция — EIGEN_MSA_DEBUG
439 Объявляет — EIGEN_DEBUG_ALIGNED_STORE __builtin_msa_st_w(from, to, 0);
```

<a id="sym-1793546"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 443 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(float * to,const Packet4f & from)
```

AST · строки 443–447

```
444 Операция — EIGEN_MSA_DEBUG
446 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE __builtin_msa_st_w((Packet4i)from, to, 0);
```

<a id="sym-1793547"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 450 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(int32_t * to,const Packet4i & from)
```

AST · строки 450–454

```
451 Операция — EIGEN_MSA_DEBUG
453 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE __builtin_msa_st_w(from, to, 0);
```

<a id="sym-1793548"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 457 · function

```
EIGEN_DEVICE_FUNC Packet4f Eigen::internal::pgather(const float * from,Index stride)
```

Границы Ctags · строки 457–466

```
458 Операция — EIGEN_MSA_DEBUG
460 Объявляет — float f = *from;
461 Объявляет — Packet4f v = { f, f, f, f };
462 Записывает в v[1] значение from[stride]
463 Записывает в v[2] значение from[2 * stride]
464 Записывает в v[3] значение from[3 * stride]
465 Возвращает v
```

<a id="sym-1793549"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 469 · function

```
EIGEN_DEVICE_FUNC Packet4i Eigen::internal::pgather(const int32_t * from,Index stride)
```

Границы Ctags · строки 469–478

```
470 Операция — EIGEN_MSA_DEBUG
472 Объявляет — int32_t i = *from;
473 Объявляет — Packet4i v = { i, i, i, i };
474 Записывает в v[1] значение from[stride]
475 Записывает в v[2] значение from[2 * stride]
476 Записывает в v[3] значение from[3 * stride]
477 Возвращает v
```

<a id="sym-1793550"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 481 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(float * to,const Packet4f & from,Index stride)
```

AST · строки 481–492

```
483 Операция — EIGEN_MSA_DEBUG
485 Записывает в *to значение from[0]
486 Обновляет to операцией += с stride
487 Записывает в *to значение from[1]
488 Обновляет to операцией += с stride
489 Записывает в *to значение from[2]
490 Обновляет to операцией += с stride
491 Записывает в *to значение from[3]
```

<a id="sym-1793551"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 495 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(int32_t * to,const Packet4i & from,Index stride)
```

AST · строки 495–506

```
497 Операция — EIGEN_MSA_DEBUG
499 Записывает в *to значение from[0]
500 Обновляет to операцией += с stride
501 Записывает в *to значение from[1]
502 Обновляет to операцией += с stride
503 Записывает в *to значение from[2]
504 Обновляет to операцией += с stride
505 Записывает в *to значение from[3]
```

<a id="sym-1793552"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 509 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const float * addr)
```

AST · строки 509–513

```
510 Операция — EIGEN_MSA_DEBUG
512 Вызывает __builtin_prefetch(addr)
```

<a id="sym-1793553"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 516 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const int32_t * addr)
```

AST · строки 516–520

```
517 Операция — EIGEN_MSA_DEBUG
519 Вызывает __builtin_prefetch(addr)
```

<a id="sym-1793554"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 523 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::pfirst(const Packet4f & a)
```

AST · строки 523–527

```
524 Операция — EIGEN_MSA_DEBUG
526 Возвращает a[0]
```

<a id="sym-1793555"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 530 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::pfirst(const Packet4i & a)
```

Границы Ctags · строки 530–534

```
531 Операция — EIGEN_MSA_DEBUG
533 Возвращает a[0]
```

<a id="sym-1793556"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 537 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::preverse(const Packet4f & a)
```

AST · строки 537–541

```
538 Операция — EIGEN_MSA_DEBUG
540 Возвращает (Packet4f)__builtin_msa_shf_w((v4i32)a, EIGEN_MSA_SHF_I8(3, 2, 1, 0))
```

<a id="sym-1793557"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 544 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::preverse(const Packet4i & a)
```

AST · строки 544–548

```
545 Операция — EIGEN_MSA_DEBUG
547 Возвращает __builtin_msa_shf_w(a, EIGEN_MSA_SHF_I8(3, 2, 1, 0))
```

<a id="sym-1793558"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 551 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pabs(const Packet4f & a)
```

AST · строки 551–555

```
552 Операция — EIGEN_MSA_DEBUG
554 Возвращает (Packet4f)__builtin_msa_bclri_w((v4u32)a, 31)
```

<a id="sym-1793559"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 558 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pabs(const Packet4i & a)
```

AST · строки 558–563

```
559 Операция — EIGEN_MSA_DEBUG
561 Объявляет — Packet4i zero = __builtin_msa_ldi_w(0);
562 Возвращает __builtin_msa_add_a_w(zero, a)
```

<a id="sym-1793560"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 566 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux(const Packet4f & a)
```

AST · строки 566–572

```
567 Операция — EIGEN_MSA_DEBUG
569 Объявляет — Packet4f s = padd(a, (Packet4f)__builtin_msa_shf_w((v4i32)a, EIGEN_MSA_SHF_I8(2, 3, 0, 1)));
570 Записывает в s значение padd(s, (Packet4f)__builtin_msa_shf_w((v4i32)s, EIGEN_MSA_SHF_I8(1, 0, 3, 2)))
571 Возвращает s[0]
```

<a id="sym-1793561"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 576 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux(const Packet4i & a)
```

Границы Ctags · строки 576–582

```
577 Операция — EIGEN_MSA_DEBUG
579 Объявляет — Packet4i s = padd(a, __builtin_msa_shf_w(a, EIGEN_MSA_SHF_I8(2, 3, 0, 1)));
580 Записывает в s значение padd(s, __builtin_msa_shf_w(s, EIGEN_MSA_SHF_I8(1, 0, 3, 2)))
581 Возвращает s[0]
```

<a id="sym-1793562"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 587 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_mul(const Packet4f & a)
```

AST · строки 587–593

```
588 Операция — EIGEN_MSA_DEBUG
590 Объявляет — Packet4f p = pmul(a, (Packet4f)__builtin_msa_shf_w((v4i32)a, EIGEN_MSA_SHF_I8(2, 3, 0, 1)));
591 Записывает в p значение pmul(p, (Packet4f)__builtin_msa_shf_w((v4i32)p, EIGEN_MSA_SHF_I8(1, 0, 3, 2)))
592 Возвращает p[0]
```

<a id="sym-1793563"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 596 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux_mul(const Packet4i & a)
```

AST · строки 596–602

```
597 Операция — EIGEN_MSA_DEBUG
599 Объявляет — Packet4i p = pmul(a, __builtin_msa_shf_w(a, EIGEN_MSA_SHF_I8(2, 3, 0, 1)));
600 Записывает в p значение pmul(p, __builtin_msa_shf_w(p, EIGEN_MSA_SHF_I8(1, 0, 3, 2)))
601 Возвращает p[0]
```

<a id="sym-1793564"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 606 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_min(const Packet4f & a)
```

AST · строки 606–628

```
607 Операция — EIGEN_MSA_DEBUG
610 Объявляет — Packet4f swapped = (Packet4f)__builtin_msa_shf_w((Packet4i)a, EIGEN_MSA_SHF_I8(2, 3, 0, 1));
611 Ветка препроцессора — #if !EIGEN_FAST_MATH
614   Объявляет — v16u8 unord = (v16u8)__builtin_msa_fcun_w(a, swapped);
616   Записывает в unord значение (v16u8)__builtin_msa_ceqi_d((v2i64)unord, 0)
619 Объявляет — Packet4f v = __builtin_msa_fmin_w(a, swapped);
620 Записывает в v значение __builtin_msa_fmin_w( v, (Packet4f)__builtin_msa_shf_w((Packet4i)v, EIGEN_MSA_SHF_I8(1, 0, 3, 2)))
622 Ветка препроцессора — #if !EIGEN_FAST_MATH
624   Объявляет — v16u8 qnans = (v16u8)__builtin_msa_fill_w(0x7FC00000);
625   Записывает в v значение (Packet4f)__builtin_msa_bsel_v(unord, qnans, (v16u8)v)
627 Возвращает v[0]
```

<a id="sym-1793565"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 631 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux_min(const Packet4i & a)
```

AST · строки 631–637

```
632 Операция — EIGEN_MSA_DEBUG
634 Объявляет — Packet4i m = pmin(a, __builtin_msa_shf_w(a, EIGEN_MSA_SHF_I8(2, 3, 0, 1)));
635 Записывает в m значение pmin(m, __builtin_msa_shf_w(m, EIGEN_MSA_SHF_I8(1, 0, 3, 2)))
636 Возвращает m[0]
```

<a id="sym-1793566"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 641 · function

```
EIGEN_STRONG_INLINE float Eigen::internal::predux_max(const Packet4f & a)
```

AST · строки 641–663

```
642 Операция — EIGEN_MSA_DEBUG
645 Объявляет — Packet4f swapped = (Packet4f)__builtin_msa_shf_w((Packet4i)a, EIGEN_MSA_SHF_I8(2, 3, 0, 1));
646 Ветка препроцессора — #if !EIGEN_FAST_MATH
649   Объявляет — v16u8 unord = (v16u8)__builtin_msa_fcun_w(a, swapped);
651   Записывает в unord значение (v16u8)__builtin_msa_ceqi_d((v2i64)unord, 0)
654 Объявляет — Packet4f v = __builtin_msa_fmax_w(a, swapped);
655 Записывает в v значение __builtin_msa_fmax_w( v, (Packet4f)__builtin_msa_shf_w((Packet4i)v, EIGEN_MSA_SHF_I8(1, 0, 3, 2)))
657 Ветка препроцессора — #if !EIGEN_FAST_MATH
659   Объявляет — v16u8 qnans = (v16u8)__builtin_msa_fill_w(0x7FC00000);
660   Записывает в v значение (Packet4f)__builtin_msa_bsel_v(unord, qnans, (v16u8)v)
662 Возвращает v[0]
```

<a id="sym-1793567"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 666 · function

```
EIGEN_STRONG_INLINE int32_t Eigen::internal::predux_max(const Packet4i & a)
```

AST · строки 666–672

```
667 Операция — EIGEN_MSA_DEBUG
669 Объявляет — Packet4i m = pmax(a, __builtin_msa_shf_w(a, EIGEN_MSA_SHF_I8(2, 3, 0, 1)));
670 Записывает в m значение pmax(m, __builtin_msa_shf_w(m, EIGEN_MSA_SHF_I8(1, 0, 3, 2)))
671 Возвращает m[0]
```

<a id="sym-1793568"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 674 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const PacketBlock<Packet4f,4> & value)
```

Границы Ctags · строки 674–680

```
675 Операция — os << "[ " << value.packet[0] << "," << std::endl << "  " << value.packet[1] << "," << std::endl << "  " << value.packet[2] << "," << std::endl << "  " << value.packet[3] << " ]"
679 Возвращает os
```

<a id="sym-1793569"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 682 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet4f,4> & kernel)
```

AST · строки 682–696

```
683 Операция — EIGEN_MSA_DEBUG
685 Объявляет — v4i32 tmp1, tmp2, tmp3, tmp4;
687 Записывает в tmp1 значение __builtin_msa_ilvr_w((v4i32)kernel.packet[1], (v4i32)kernel.packet[0])
688 Записывает в tmp2 значение __builtin_msa_ilvr_w((v4i32)kernel.packet[3], (v4i32)kernel.packet[2])
689 Записывает в tmp3 значение __builtin_msa_ilvl_w((v4i32)kernel.packet[1], (v4i32)kernel.packet[0])
690 Записывает в tmp4 значение __builtin_msa_ilvl_w((v4i32)kernel.packet[3], (v4i32)kernel.packet[2])
692 Записывает в kernel.packet[0] значение (Packet4f)__builtin_msa_ilvr_d((v2i64)tmp2, (v2i64)tmp1)
693 Записывает в kernel.packet[1] значение (Packet4f)__builtin_msa_ilvod_d((v2i64)tmp2, (v2i64)tmp1)
694 Записывает в kernel.packet[2] значение (Packet4f)__builtin_msa_ilvr_d((v2i64)tmp4, (v2i64)tmp3)
695 Записывает в kernel.packet[3] значение (Packet4f)__builtin_msa_ilvod_d((v2i64)tmp4, (v2i64)tmp3)
```

<a id="sym-1793570"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 698 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const PacketBlock<Packet4i,4> & value)
```

Границы Ctags · строки 698–704

```
699 Операция — os << "[ " << value.packet[0] << "," << std::endl << "  " << value.packet[1] << "," << std::endl << "  " << value.packet[2] << "," << std::endl << "  " << value.packet[3] << " ]"
703 Возвращает os
```

<a id="sym-1793571"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 706 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet4i,4> & kernel)
```

AST · строки 706–720

```
707 Операция — EIGEN_MSA_DEBUG
709 Объявляет — v4i32 tmp1, tmp2, tmp3, tmp4;
711 Записывает в tmp1 значение __builtin_msa_ilvr_w(kernel.packet[1], kernel.packet[0])
712 Записывает в tmp2 значение __builtin_msa_ilvr_w(kernel.packet[3], kernel.packet[2])
713 Записывает в tmp3 значение __builtin_msa_ilvl_w(kernel.packet[1], kernel.packet[0])
714 Записывает в tmp4 значение __builtin_msa_ilvl_w(kernel.packet[3], kernel.packet[2])
716 Записывает в kernel.packet[0] значение (Packet4i)__builtin_msa_ilvr_d((v2i64)tmp2, (v2i64)tmp1)
717 Записывает в kernel.packet[1] значение (Packet4i)__builtin_msa_ilvod_d((v2i64)tmp2, (v2i64)tmp1)
718 Записывает в kernel.packet[2] значение (Packet4i)__builtin_msa_ilvr_d((v2i64)tmp4, (v2i64)tmp3)
719 Записывает в kernel.packet[3] значение (Packet4i)__builtin_msa_ilvod_d((v2i64)tmp4, (v2i64)tmp3)
```

<a id="sym-1793572"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 723 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::psqrt(const Packet4f & a)
```

AST · строки 723–727

```
724 Операция — EIGEN_MSA_DEBUG
726 Возвращает __builtin_msa_fsqrt_w(a)
```

<a id="sym-1793573"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 730 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::prsqrt(const Packet4f & a)
```

AST · строки 730–739

```
731 Операция — EIGEN_MSA_DEBUG
733 Ветка препроцессора — #if EIGEN_FAST_MATH
734   Возвращает __builtin_msa_frsqrt_w(a)
735   Ветка препроцессора — #else
736     Объявляет — Packet4f ones = __builtin_msa_ffint_s_w(__builtin_msa_ldi_w(1));
737     Возвращает pdiv(ones, psqrt(a))
```

<a id="sym-1793574"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 742 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pfloor(const Packet4f & a)
```

Границы Ctags · строки 742–758

```
743 Объявляет — Packet4f v = a;
744 Объявляет — int32_t old_mode, new_mode;
745 Операция — asm volatile( "cfcmsa  %[old_mode], $1\n" "ori     %[new_mode], %[old_mode], 3\n" // 3 = round towards -INFINITY. "ctcmsa  $1, %[new_mode]\n" "frint.w %w[v], %w[v]\n" "ctcmsa  $1, %[old_mode]\n" : // outputs [old_mode] "=r"(old_mode), [new_mode] "=r"(new_mode), [v] "+f"(v) : // inputs : // clobbers )
757 Возвращает v
```

<a id="sym-1793575"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 761 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pceil(const Packet4f & a)
```

Границы Ctags · строки 761–778

```
762 Объявляет — Packet4f v = a;
763 Объявляет — int32_t old_mode, new_mode;
764 Операция — asm volatile( "cfcmsa  %[old_mode], $1\n" "ori     %[new_mode], %[old_mode], 3\n" "xori    %[new_mode], %[new_mode], 1\n" // 2 = round towards +INFINITY. "ctcmsa  $1, %[new_mode]\n" "frint.w %w[v], %w[v]\n" "ctcmsa  $1, %[old_mode]\n" : // outputs [old_mode] "=r"(old_mode), [new_mode] "=r"(new_mode), [v] "+f"(v) : // inputs : // clobbers )
777 Возвращает v
```

<a id="sym-1793576"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 781 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pround(const Packet4f & a)
```

Границы Ctags · строки 781–798

```
782 Объявляет — Packet4f v = a;
783 Объявляет — int32_t old_mode, new_mode;
784 Операция — asm volatile( "cfcmsa  %[old_mode], $1\n" "ori     %[new_mode], %[old_mode], 3\n" "xori    %[new_mode], %[new_mode], 3\n" // 0 = round to nearest, ties to even. "ctcmsa  $1, %[new_mode]\n" "frint.w %w[v], %w[v]\n" "ctcmsa  $1, %[old_mode]\n" : // outputs [old_mode] "=r"(old_mode), [new_mode] "=r"(new_mode), [v] "+f"(v) : // inputs : // clobbers )
797 Возвращает v
```

<a id="sym-1793577"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 801 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pblend(const Selector<4> & ifPacket,const Packet4f & thenPacket,const Packet4f & elsePacket)
```

AST · строки 801–807

```
803 Объявляет — Packet4ui select = { ifPacket.select[0], ifPacket.select[1], ifPacket.select[2], ifPacket.select[3] };
805 Объявляет — Packet4i mask = __builtin_msa_ceqi_w((Packet4i)select, 0);
806 Возвращает (Packet4f)__builtin_msa_bsel_v((v16u8)mask, (v16u8)thenPacket, (v16u8)elsePacket)
```

<a id="sym-1793578"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 810 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pblend(const Selector<4> & ifPacket,const Packet4i & thenPacket,const Packet4i & elsePacket)
```

AST · строки 810–816

```
812 Объявляет — Packet4ui select = { ifPacket.select[0], ifPacket.select[1], ifPacket.select[2], ifPacket.select[3] };
814 Объявляет — Packet4i mask = __builtin_msa_ceqi_w((Packet4i)select, 0);
815 Возвращает (Packet4i)__builtin_msa_bsel_v((v16u8)mask, (v16u8)thenPacket, (v16u8)elsePacket)
```

<a id="sym-1793579"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 828 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const Packet2d & value)
```

Границы Ctags · строки 828–831

```
829 Операция — os << "[ " << value[0] << ", " << value[1] << " ]"
830 Возвращает os
```

<a id="sym-1793580"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 833 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const Packet2l & value)
```

Границы Ctags · строки 833–836

```
834 Операция — os << "[ " << value[0] << ", " << value[1] << " ]"
835 Возвращает os
```

<a id="sym-1793581"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 838 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const Packet2ul & value)
```

Границы Ctags · строки 838–841

```
839 Операция — os << "[ " << value[0] << ", " << value[1] << " ]"
840 Возвращает os
```

<a id="sym-1793582"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 872 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pset1(const double & from)
```

Границы Ctags · строки 872–877

```
873 Операция — EIGEN_MSA_DEBUG
875 Объявляет — Packet2d value = { from, from };
876 Возвращает value
```

<a id="sym-1793583"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 880 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::padd(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 880–884

```
881 Операция — EIGEN_MSA_DEBUG
883 Возвращает __builtin_msa_fadd_d(a, b)
```

<a id="sym-1793584"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 887 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::plset(const double & a)
```

Границы Ctags · строки 887–892

```
888 Операция — EIGEN_MSA_DEBUG
890 Объявляет — static const Packet2d countdown = { 0.0, 1.0 };
891 Возвращает padd(pset1<Packet2d>(a), countdown)
```

<a id="sym-1793585"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 895 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::psub(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 895–899

```
896 Операция — EIGEN_MSA_DEBUG
898 Возвращает __builtin_msa_fsub_d(a, b)
```

<a id="sym-1793586"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 902 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pnegate(const Packet2d & a)
```

AST · строки 902–906

```
903 Операция — EIGEN_MSA_DEBUG
905 Возвращает (Packet2d)__builtin_msa_bnegi_d((v2u64)a, 63)
```

<a id="sym-1793587"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 909 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pconj(const Packet2d & a)
```

AST · строки 909–913

```
910 Операция — EIGEN_MSA_DEBUG
912 Возвращает a
```

<a id="sym-1793588"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 916 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmul(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 916–920

```
917 Операция — EIGEN_MSA_DEBUG
919 Возвращает __builtin_msa_fmul_d(a, b)
```

<a id="sym-1793589"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 923 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pdiv(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 923–927

```
924 Операция — EIGEN_MSA_DEBUG
926 Возвращает __builtin_msa_fdiv_d(a, b)
```

<a id="sym-1793590"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 930 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmadd(const Packet2d & a,const Packet2d & b,const Packet2d & c)
```

AST · строки 930–934

```
931 Операция — EIGEN_MSA_DEBUG
933 Возвращает __builtin_msa_fmadd_d(c, a, b)
```

<a id="sym-1793591"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 939 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pand(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 939–943

```
940 Операция — EIGEN_MSA_DEBUG
942 Возвращает (Packet2d)__builtin_msa_and_v((v16u8)a, (v16u8)b)
```

<a id="sym-1793592"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 946 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::por(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 946–950

```
947 Операция — EIGEN_MSA_DEBUG
949 Возвращает (Packet2d)__builtin_msa_or_v((v16u8)a, (v16u8)b)
```

<a id="sym-1793593"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 953 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pxor(const Packet2d & a,const Packet2d & b)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_PACKET_MATH_MSA_H
```

Границы Ctags · строки 953–957

```
954 Операция — EIGEN_MSA_DEBUG
956 Возвращает (Packet2d)__builtin_msa_xor_v((v16u8)a, (v16u8)b)
```

<a id="sym-1793594"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 960 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pandnot(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 960–964

```
961 Операция — EIGEN_MSA_DEBUG
963 Возвращает pand(a, (Packet2d)__builtin_msa_xori_b((v16u8)b, 255))
```

<a id="sym-1793595"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 967 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pload(const double * from)
```

Границы Ctags с фрагментами · строки 967–971

```
968 Операция — EIGEN_MSA_DEBUG
970 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return (Packet2d)
970 Вызывает __builtin_msa_ld_d(const_cast<double*>(from), 0)
```

<a id="sym-1793596"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 974 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmin(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 974–986

```
975 Операция — EIGEN_MSA_DEBUG
977 Ветка препроцессора — #if EIGEN_FAST_MATH
979   Возвращает __builtin_msa_fmin_d(a, b)
980   Ветка препроцессора — #else
982     Объявляет — v2i64 aNaN = __builtin_msa_fcun_d(a, a);
983     Объявляет — v2i64 aMinOrNaN = por(__builtin_msa_fclt_d(a, b), aNaN);
984     Возвращает (Packet2d)__builtin_msa_bsel_v((v16u8)aMinOrNaN, (v16u8)b, (v16u8)a)
```

<a id="sym-1793597"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 989 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pmax(const Packet2d & a,const Packet2d & b)
```

Границы Ctags · строки 989–1001

```
990 Операция — EIGEN_MSA_DEBUG
992 Ветка препроцессора — #if EIGEN_FAST_MATH
994   Возвращает __builtin_msa_fmax_d(a, b)
995   Ветка препроцессора — #else
997     Объявляет — v2i64 aNaN = __builtin_msa_fcun_d(a, a);
998     Объявляет — v2i64 aMaxOrNaN = por(__builtin_msa_fclt_d(b, a), aNaN);
999     Возвращает (Packet2d)__builtin_msa_bsel_v((v16u8)aMaxOrNaN, (v16u8)b, (v16u8)a)
```

<a id="sym-1793598"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1004 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::ploadu(const double * from)
```

Границы Ctags с фрагментами · строки 1004–1008

```
1005 Операция — EIGEN_MSA_DEBUG
1007 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return (Packet2d)
1007 Вызывает __builtin_msa_ld_d(const_cast<double*>(from), 0)
```

<a id="sym-1793599"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1011 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::ploaddup(const double * from)
```

AST · строки 1011–1016

```
1012 Операция — EIGEN_MSA_DEBUG
1014 Объявляет — Packet2d value = { *from, *from };
1015 Возвращает value
```

<a id="sym-1793600"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1019 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(double * to,const Packet2d & from)
```

AST · строки 1019–1023

```
1020 Операция — EIGEN_MSA_DEBUG
1022 Объявляет — EIGEN_DEBUG_ALIGNED_STORE __builtin_msa_st_d((v2i64)from, to, 0);
```

<a id="sym-1793601"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1026 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(double * to,const Packet2d & from)
```

AST · строки 1026–1030

```
1027 Операция — EIGEN_MSA_DEBUG
1029 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE __builtin_msa_st_d((v2i64)from, to, 0);
```

<a id="sym-1793602"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1033 · function

```
EIGEN_DEVICE_FUNC Packet2d Eigen::internal::pgather(const double * from,Index stride)
```

Границы Ctags · строки 1033–1041

```
1034 Операция — EIGEN_MSA_DEBUG
1036 Объявляет — Packet2d value;
1037 Записывает в value[0] значение *from
1038 Обновляет from операцией += с stride
1039 Записывает в value[1] значение *from
1040 Возвращает value
```

<a id="sym-1793603"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1044 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(double * to,const Packet2d & from,Index stride)
```

AST · строки 1044–1051

```
1046 Операция — EIGEN_MSA_DEBUG
1048 Записывает в *to значение from[0]
1049 Обновляет to операцией += с stride
1050 Записывает в *to значение from[1]
```

<a id="sym-1793604"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1054 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const double * addr)
```

AST · строки 1054–1058

```
1055 Операция — EIGEN_MSA_DEBUG
1057 Вызывает __builtin_prefetch(addr)
```

<a id="sym-1793605"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1061 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::pfirst(const Packet2d & a)
```

AST · строки 1061–1065

```
1062 Операция — EIGEN_MSA_DEBUG
1064 Возвращает a[0]
```

<a id="sym-1793606"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1068 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::preverse(const Packet2d & a)
```

AST · строки 1068–1072

```
1069 Операция — EIGEN_MSA_DEBUG
1071 Возвращает (Packet2d)__builtin_msa_shf_w((v4i32)a, EIGEN_MSA_SHF_I8(2, 3, 0, 1))
```

<a id="sym-1793607"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1075 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pabs(const Packet2d & a)
```

AST · строки 1075–1079

```
1076 Операция — EIGEN_MSA_DEBUG
1078 Возвращает (Packet2d)__builtin_msa_bclri_d((v2u64)a, 63)
```

<a id="sym-1793608"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1082 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux(const Packet2d & a)
```

AST · строки 1082–1087

```
1083 Операция — EIGEN_MSA_DEBUG
1085 Объявляет — Packet2d s = padd(a, preverse(a));
1086 Возвращает s[0]
```

<a id="sym-1793609"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1092 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_mul(const Packet2d & a)
```

AST · строки 1092–1097

```
1093 Операция — EIGEN_MSA_DEBUG
1095 Объявляет — Packet2d p = pmul(a, preverse(a));
1096 Возвращает p[0]
```

<a id="sym-1793610"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1101 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_min(const Packet2d & a)
```

AST · строки 1101–1112

```
1102 Операция — EIGEN_MSA_DEBUG
1104 Ветка препроцессора — #if EIGEN_FAST_MATH
1105   Объявляет — Packet2d swapped = (Packet2d)__builtin_msa_shf_w((Packet4i)a, EIGEN_MSA_SHF_I8(2, 3, 0, 1));
1106   Объявляет — Packet2d v = __builtin_msa_fmin_d(a, swapped);
1107   Возвращает v[0]
1108   Ветка препроцессора — #else
1109     Объявляет — double a0 = a[0], a1 = a[1];
1110     Возвращает ((numext::isnan)(a0) || a0 < a1) ? a0 : a1
```

<a id="sym-1793611"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1116 · function

```
EIGEN_STRONG_INLINE double Eigen::internal::predux_max(const Packet2d & a)
```

AST · строки 1116–1127

```
1117 Операция — EIGEN_MSA_DEBUG
1119 Ветка препроцессора — #if EIGEN_FAST_MATH
1120   Объявляет — Packet2d swapped = (Packet2d)__builtin_msa_shf_w((Packet4i)a, EIGEN_MSA_SHF_I8(2, 3, 0, 1));
1121   Объявляет — Packet2d v = __builtin_msa_fmax_d(a, swapped);
1122   Возвращает v[0]
1123   Ветка препроцессора — #else
1124     Объявляет — double a0 = a[0], a1 = a[1];
1125     Возвращает ((numext::isnan)(a0) || a0 > a1) ? a0 : a1
```

<a id="sym-1793612"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1130 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::psqrt(const Packet2d & a)
```

AST · строки 1130–1134

```
1131 Операция — EIGEN_MSA_DEBUG
1133 Возвращает __builtin_msa_fsqrt_d(a)
```

<a id="sym-1793613"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1137 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::prsqrt(const Packet2d & a)
```

AST · строки 1137–1146

```
1138 Операция — EIGEN_MSA_DEBUG
1140 Ветка препроцессора — #if EIGEN_FAST_MATH
1141   Возвращает __builtin_msa_frsqrt_d(a)
1142   Ветка препроцессора — #else
1143     Объявляет — Packet2d ones = __builtin_msa_ffint_s_d(__builtin_msa_ldi_d(1));
1144     Возвращает pdiv(ones, psqrt(a))
```

<a id="sym-1793614"></a>

## Eigen::internal::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1148 · function

```
std::ostream & Eigen::internal::operator <<(std::ostream & os,const PacketBlock<Packet2d,2> & value)
```

Границы Ctags · строки 1148–1151

```
1149 Операция — os << "[ " << value.packet[0] << "," << std::endl << "  " << value.packet[1] << " ]"
1150 Возвращает os
```

<a id="sym-1793615"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1153 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet2d,2> & kernel)
```

AST · строки 1153–1160

```
1154 Операция — EIGEN_MSA_DEBUG
1156 Объявляет — Packet2d trn1 = (Packet2d)__builtin_msa_ilvev_d((v2i64)kernel.packet[1], (v2i64)kernel.packet[0]);
1157 Объявляет — Packet2d trn2 = (Packet2d)__builtin_msa_ilvod_d((v2i64)kernel.packet[1], (v2i64)kernel.packet[0]);
1158 Записывает в kernel.packet[0] значение trn1
1159 Записывает в kernel.packet[1] значение trn2
```

<a id="sym-1793616"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1163 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pfloor(const Packet2d & a)
```

Границы Ctags · строки 1163–1179

```
1164 Объявляет — Packet2d v = a;
1165 Объявляет — int32_t old_mode, new_mode;
1166 Операция — asm volatile( "cfcmsa  %[old_mode], $1\n" "ori     %[new_mode], %[old_mode], 3\n" // 3 = round towards -INFINITY. "ctcmsa  $1, %[new_mode]\n" "frint.d %w[v], %w[v]\n" "ctcmsa  $1, %[old_mode]\n" : // outputs [old_mode] "=r"(old_mode), [new_mode] "=r"(new_mode), [v] "+f"(v) : // inputs : // clobbers )
1178 Возвращает v
```

<a id="sym-1793617"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1182 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pceil(const Packet2d & a)
```

Границы Ctags · строки 1182–1199

```
1183 Объявляет — Packet2d v = a;
1184 Объявляет — int32_t old_mode, new_mode;
1185 Операция — asm volatile( "cfcmsa  %[old_mode], $1\n" "ori     %[new_mode], %[old_mode], 3\n" "xori    %[new_mode], %[new_mode], 1\n" // 2 = round towards +INFINITY. "ctcmsa  $1, %[new_mode]\n" "frint.d %w[v], %w[v]\n" "ctcmsa  $1, %[old_mode]\n" : // outputs [old_mode] "=r"(old_mode), [new_mode] "=r"(new_mode), [v] "+f"(v) : // inputs : // clobbers )
1198 Возвращает v
```

<a id="sym-1793618"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1202 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pround(const Packet2d & a)
```

Границы Ctags · строки 1202–1219

```
1203 Объявляет — Packet2d v = a;
1204 Объявляет — int32_t old_mode, new_mode;
1205 Операция — asm volatile( "cfcmsa  %[old_mode], $1\n" "ori     %[new_mode], %[old_mode], 3\n" "xori    %[new_mode], %[new_mode], 3\n" // 0 = round to nearest, ties to even. "ctcmsa  $1, %[new_mode]\n" "frint.d %w[v], %w[v]\n" "ctcmsa  $1, %[old_mode]\n" : // outputs [old_mode] "=r"(old_mode), [new_mode] "=r"(new_mode), [v] "+f"(v) : // inputs : // clobbers )
1218 Возвращает v
```

<a id="sym-1793619"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/arch/MSA/PacketMath.h, строка 1222 · function

```
EIGEN_STRONG_INLINE Packet2d Eigen::internal::pblend(const Selector<2> & ifPacket,const Packet2d & thenPacket,const Packet2d & elsePacket)
```

AST · строки 1222–1227

```
1224 Объявляет — Packet2ul select = { ifPacket.select[0], ifPacket.select[1] };
1225 Объявляет — Packet2l mask = __builtin_msa_ceqi_d((Packet2l)select, 0);
1226 Возвращает (Packet2d)__builtin_msa_bsel_v((v16u8)mask, (v16u8)thenPacket, (v16u8)elsePacket)
```

<a id="sym-1793620"></a>

## Eigen::internal::p4ui_CONJ_XOR

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 18 · function

```
uint32x4_t Eigen::internal::p4ui_CONJ_XOR()
```

AST · строки 18–28

```
21 Ветка препроцессора — #if EIGEN_COMP_CLANG || EIGEN_COMP_CASTXML
22   Объявляет — uint32x4_t ret = { 0x00000000, 0x80000000, 0x00000000, 0x80000000 };
23   Возвращает ret
24   Ветка препроцессора — #else
25     Объявляет — static const uint32_t conj_XOR_DATA[] = { 0x00000000, 0x80000000, 0x00000000, 0x80000000 };
26     Возвращает vld1q_u32( conj_XOR_DATA )
```

<a id="sym-1793621"></a>

## Eigen::internal::p2ui_CONJ_XOR

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 30 · function

```
uint32x2_t Eigen::internal::p2ui_CONJ_XOR()
```

AST · строки 30–34

```
32 Объявляет — static const uint32_t conj_XOR_DATA[] = { 0x00000000, 0x80000000 };
33 Возвращает vld1_u32( conj_XOR_DATA )
```

<a id="sym-1793622"></a>

## Eigen::internal::Packet1cf::Packet1cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 40 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cf::Packet1cf()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1793623"></a>

## Eigen::internal::Packet1cf::Packet1cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 41 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cf::Packet1cf(const Packet2f & a)
```

Границы Ctags · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1793624"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 46 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1793625"></a>

## Eigen::internal::Packet2cf::Packet2cf

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 47 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet2cf::Packet2cf(const Packet4f & a)
```

Границы Ctags · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1793626"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 104 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::pcast(const float & a)
```

Границы Ctags · строки 104–105

```
105 Возвращает Packet1cf(vset_lane_f32(a, vdup_n_f32(0.f), 0))
```

<a id="sym-1793627"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 106 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcast(const Packet2f & a)
```

Границы Ctags · строки 106–107

```
107 Возвращает Packet2cf(vreinterpretq_f32_u64(vmovl_u32(vreinterpret_u32_f32(a))))
```

<a id="sym-1793628"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 109 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::pset1(const std::complex<float> & from)
```

Границы Ctags · строки 109–110

```
110 Возвращает Packet1cf(vld1_f32(reinterpret_cast<const float*>(&from)))
```

<a id="sym-1793629"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 111 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pset1(const std::complex<float> & from)
```

Границы Ctags · строки 111–115

```
113 Объявляет — const float32x2_t r64 = vld1_f32(reinterpret_cast<const float*>(&from));
114 Возвращает Packet2cf(vcombine_f32(r64, r64))
```

<a id="sym-1793630"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 117 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::padd(const Packet1cf & a,const Packet1cf & b)
```

Границы Ctags · строки 117–118

```
118 Возвращает Packet1cf(padd<Packet2f>(a.v, b.v))
```

<a id="sym-1793631"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 119 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::padd(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 119–120

```
120 Возвращает Packet2cf(padd<Packet4f>(a.v, b.v))
```

<a id="sym-1793632"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 122 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::psub(const Packet1cf & a,const Packet1cf & b)
```

Границы Ctags · строки 122–123

```
123 Возвращает Packet1cf(psub<Packet2f>(a.v, b.v))
```

<a id="sym-1793633"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 124 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::psub(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 124–125

```
125 Возвращает Packet2cf(psub<Packet4f>(a.v, b.v))
```

<a id="sym-1793634"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 127 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::pnegate(const Packet1cf & a)
```

AST · строки 127–127

```
127 Возвращает Packet1cf(pnegate<Packet2f>(a.v))
```

<a id="sym-1793635"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 128 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pnegate(const Packet2cf & a)
```

AST · строки 128–128

```
128 Возвращает Packet2cf(pnegate<Packet4f>(a.v))
```

<a id="sym-1793636"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 130 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::pconj(const Packet1cf & a)
```

AST · строки 130–134

```
132 Объявляет — const Packet2ui b = vreinterpret_u32_f32(a.v);
133 Возвращает Packet1cf(vreinterpret_f32_u32(veor_u32(b, p2ui_CONJ_XOR())))
```

<a id="sym-1793637"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 135 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pconj(const Packet2cf & a)
```

AST · строки 135–139

```
137 Объявляет — const Packet4ui b = vreinterpretq_u32_f32(a.v);
138 Возвращает Packet2cf(vreinterpretq_f32_u32(veorq_u32(b, p4ui_CONJ_XOR())))
```

<a id="sym-1793638"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 141 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::pmul(const Packet1cf & a,const Packet1cf & b)
```

Границы Ctags · строки 141–159

```
143 Объявляет — Packet2f v1, v2;
146 Записывает в v1 значение vdup_lane_f32(a.v, 0)
148 Записывает в v2 значение vdup_lane_f32(a.v, 1)
150 Записывает в v1 значение vmul_f32(v1, b.v)
152 Записывает в v2 значение vmul_f32(v2, b.v)
154 Записывает в v2 значение vreinterpret_f32_u32(veor_u32(vreinterpret_u32_f32(v2), p2ui_CONJ_XOR()))
156 Записывает в v2 значение vrev64_f32(v2)
158 Возвращает Packet1cf(vadd_f32(v1, v2))
```

<a id="sym-1793639"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 160 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pmul(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 160–178

```
162 Объявляет — Packet4f v1, v2;
165 Записывает в v1 значение vcombine_f32(vdup_lane_f32(vget_low_f32(a.v), 0), vdup_lane_f32(vget_high_f32(a.v), 0))
167 Записывает в v2 значение vcombine_f32(vdup_lane_f32(vget_low_f32(a.v), 1), vdup_lane_f32(vget_high_f32(a.v), 1))
169 Записывает в v1 значение vmulq_f32(v1, b.v)
171 Записывает в v2 значение vmulq_f32(v2, b.v)
173 Записывает в v2 значение vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(v2), p4ui_CONJ_XOR()))
175 Записывает в v2 значение vrev64q_f32(v2)
177 Возвращает Packet2cf(vaddq_f32(v1, v2))
```

<a id="sym-1793640"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 180 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::pcmp_eq(const Packet1cf & a,const Packet1cf & b)
```

AST · строки 180–190

```
184 Объявляет — Packet2f eq = pcmp_eq<Packet2f>(a.v, b.v);
187 Объявляет — Packet2f eq_swapped = vrev64_f32(eq);
189 Возвращает Packet1cf(pand<Packet2f>(eq, eq_swapped))
```

<a id="sym-1793641"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 191 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcmp_eq(const Packet2cf & a,const Packet2cf & b)
```

AST · строки 191–201

```
195 Объявляет — Packet4f eq = pcmp_eq<Packet4f>(a.v, b.v);
198 Объявляет — Packet4f eq_swapped = vrev64q_f32(eq);
200 Возвращает Packet2cf(pand<Packet4f>(eq, eq_swapped))
```

<a id="sym-1793642"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 203 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::pand(const Packet1cf & a,const Packet1cf & b)
```

Границы Ctags · строки 203–204

```
204 Возвращает Packet1cf(vreinterpret_f32_u32(vand_u32(vreinterpret_u32_f32(a.v), vreinterpret_u32_f32(b.v))))
```

<a id="sym-1793643"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 205 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pand(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 205–206

```
206 Возвращает Packet2cf(vreinterpretq_f32_u32(vandq_u32(vreinterpretq_u32_f32(a.v), vreinterpretq_u32_f32(b.v))))
```

<a id="sym-1793644"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 208 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::por(const Packet1cf & a,const Packet1cf & b)
```

Границы Ctags · строки 208–209

```
209 Возвращает Packet1cf(vreinterpret_f32_u32(vorr_u32(vreinterpret_u32_f32(a.v), vreinterpret_u32_f32(b.v))))
```

<a id="sym-1793645"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 210 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::por(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 210–211

```
211 Возвращает Packet2cf(vreinterpretq_f32_u32(vorrq_u32(vreinterpretq_u32_f32(a.v), vreinterpretq_u32_f32(b.v))))
```

<a id="sym-1793646"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 213 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::pxor(const Packet1cf & a,const Packet1cf & b)
```

Границы Ctags · строки 213–214

```
214 Возвращает Packet1cf(vreinterpret_f32_u32(veor_u32(vreinterpret_u32_f32(a.v), vreinterpret_u32_f32(b.v))))
```

<a id="sym-1793647"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 215 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pxor(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 215–216

```
216 Возвращает Packet2cf(vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(a.v), vreinterpretq_u32_f32(b.v))))
```

<a id="sym-1793648"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 218 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::pandnot(const Packet1cf & a,const Packet1cf & b)
```

Границы Ctags · строки 218–219

```
219 Возвращает Packet1cf(vreinterpret_f32_u32(vbic_u32(vreinterpret_u32_f32(a.v), vreinterpret_u32_f32(b.v))))
```

<a id="sym-1793649"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 220 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pandnot(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 220–221

```
221 Возвращает Packet2cf(vreinterpretq_f32_u32(vbicq_u32(vreinterpretq_u32_f32(a.v), vreinterpretq_u32_f32(b.v))))
```

<a id="sym-1793650"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 223 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::pload(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 223–224

```
224 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet1cf(pload<Packet2f>((const float*)from));
```

<a id="sym-1793651"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 225 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pload(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 225–226

```
226 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet2cf(pload<Packet4f>(reinterpret_cast<const float*>(from)));
```

<a id="sym-1793652"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 228 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::ploadu(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 228–229

```
229 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet1cf(ploadu<Packet2f>((const float*)from));
```

<a id="sym-1793653"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 230 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::ploadu(const std::complex<float> * from)
```

Границы Ctags с фрагментами · строки 230–231

```
231 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet2cf(ploadu<Packet4f>(reinterpret_cast<const float*>(from)));
```

<a id="sym-1793654"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 233 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::ploaddup(const std::complex<float> * from)
```

Границы Ctags · строки 233–234

```
234 Возвращает pset1<Packet1cf>(*from)
```

<a id="sym-1793655"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 235 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::ploaddup(const std::complex<float> * from)
```

Границы Ctags · строки 235–236

```
236 Возвращает pset1<Packet2cf>(*from)
```

<a id="sym-1793656"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 238 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<float> * to,const Packet1cf & from)
```

AST · строки 238–239

```
239 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore((float*)to, from.v);
```

<a id="sym-1793657"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 240 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<float> * to,const Packet2cf & from)
```

AST · строки 240–241

```
241 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore(reinterpret_cast<float*>(to), from.v);
```

<a id="sym-1793658"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 243 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<float> * to,const Packet1cf & from)
```

AST · строки 243–244

```
244 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu((float*)to, from.v);
```

<a id="sym-1793659"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 245 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<float> * to,const Packet2cf & from)
```

AST · строки 245–246

```
246 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu(reinterpret_cast<float*>(to), from.v);
```

<a id="sym-1793660"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 248 · function

```
EIGEN_DEVICE_FUNC Packet1cf Eigen::internal::pgather(const std::complex<float> * from,Index stride)
```

Границы Ctags · строки 248–253

```
251 Объявляет — const Packet2f tmp = vdup_n_f32(std::real(from[0*stride]));
252 Возвращает Packet1cf(vset_lane_f32(std::imag(from[0*stride]), tmp, 1))
```

<a id="sym-1793661"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 254 · function

```
EIGEN_DEVICE_FUNC Packet2cf Eigen::internal::pgather(const std::complex<float> * from,Index stride)
```

Границы Ctags · строки 254–262

```
257 Объявляет — Packet4f res = vdupq_n_f32(std::real(from[0*stride]));
258 Записывает в res значение vsetq_lane_f32(std::imag(from[0*stride]), res, 1)
259 Записывает в res значение vsetq_lane_f32(std::real(from[1*stride]), res, 2)
260 Записывает в res значение vsetq_lane_f32(std::imag(from[1*stride]), res, 3)
261 Возвращает Packet2cf(res)
```

<a id="sym-1793662"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 264 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<float> * to,const Packet1cf & from,Index stride)
```

AST · строки 264–266

```
266 Записывает в to[stride*0] значение std::complex<float>(vget_lane_f32(from.v, 0), vget_lane_f32(from.v, 1))
```

<a id="sym-1793663"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 267 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<float> * to,const Packet2cf & from,Index stride)
```

AST · строки 267–272

```
270 Записывает в to[stride*0] значение std::complex<float>(vgetq_lane_f32(from.v, 0), vgetq_lane_f32(from.v, 1))
271 Записывает в to[stride*1] значение std::complex<float>(vgetq_lane_f32(from.v, 2), vgetq_lane_f32(from.v, 3))
```

<a id="sym-1793664"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 274 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const std::complex<float> * addr)
```

AST · строки 274–275

```
275 Вызывает EIGEN_ARM_PREFETCH(reinterpret_cast<const float*>(addr))
```

<a id="sym-1793665"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 277 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::pfirst(const Packet1cf & a)
```

Границы Ctags с фрагментами · строки 277–282

```
279 Объявляет — EIGEN_ALIGN16 std::complex<float> x;
280 Вызывает vst1_f32(reinterpret_cast<float*>(&x), a.v)
281 Возвращает x
```

<a id="sym-1793666"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 283 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::pfirst(const Packet2cf & a)
```

Границы Ctags с фрагментами · строки 283–288

```
285 Объявляет — EIGEN_ALIGN16 std::complex<float> x[2];
286 Вызывает vst1q_f32(reinterpret_cast<float*>(x), a.v)
287 Возвращает x[0]
```

<a id="sym-1793667"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 290 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::preverse(const Packet1cf & a)
```

AST · строки 290–290

```
290 Возвращает a
```

<a id="sym-1793668"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 291 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::preverse(const Packet2cf & a)
```

AST · строки 291–292

```
292 Возвращает Packet2cf(vcombine_f32(vget_high_f32(a.v), vget_low_f32(a.v)))
```

<a id="sym-1793669"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 294 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::pcplxflip(const Packet1cf & a)
```

AST · строки 294–295

```
295 Возвращает Packet1cf(vrev64_f32(a.v))
```

<a id="sym-1793670"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 296 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pcplxflip(const Packet2cf & a)
```

AST · строки 296–297

```
297 Возвращает Packet2cf(vrev64q_f32(a.v))
```

<a id="sym-1793671"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 299 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux(const Packet1cf & a)
```

Границы Ctags · строки 299–304

```
301 Объявляет — std::complex<float> s;
302 Вызывает vst1_f32((float *)&s, a.v)
303 Возвращает s
```

<a id="sym-1793672"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 305 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux(const Packet2cf & a)
```

Границы Ctags · строки 305–310

```
307 Объявляет — std::complex<float> s;
308 Вызывает vst1_f32(reinterpret_cast<float*>(&s), vadd_f32(vget_low_f32(a.v), vget_high_f32(a.v)))
309 Возвращает s
```

<a id="sym-1793673"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 312 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux_mul(const Packet1cf & a)
```

Границы Ctags · строки 312–317

```
314 Объявляет — std::complex<float> s;
315 Вызывает vst1_f32((float *)&s, a.v)
316 Возвращает s
```

<a id="sym-1793674"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 318 · function

```
EIGEN_STRONG_INLINE std::complex<float> Eigen::internal::predux_mul(const Packet2cf & a)
```

Границы Ctags · строки 318–343

```
320 Объявляет — float32x2_t a1, a2, v1, v2, prod;
321 Объявляет — std::complex<float> s;
323 Записывает в a1 значение vget_low_f32(a.v)
324 Записывает в a2 значение vget_high_f32(a.v)
326 Записывает в v1 значение vdup_lane_f32(a1, 0)
328 Записывает в v2 значение vdup_lane_f32(a1, 1)
330 Записывает в v1 значение vmul_f32(v1, a2)
332 Записывает в v2 значение vmul_f32(v2, a2)
334 Записывает в v2 значение vreinterpret_f32_u32(veor_u32(vreinterpret_u32_f32(v2), p2ui_CONJ_XOR()))
336 Записывает в v2 значение vrev64_f32(v2)
338 Записывает в prod значение vadd_f32(v1, v2)
340 Вызывает vst1_f32(reinterpret_cast<float*>(&s), prod)
342 Возвращает s
```

<a id="sym-1793675"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 345 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet1cf,Packet2f)
```

Границы Ctags · строки 345–359

```
351 Объявляет — Packet1cf res = pmul(a, pconj(b));
352 Объявляет — Packet2f s, rev_s;
355 Записывает в s значение vmul_f32(b.v, b.v)
356 Записывает в rev_s значение vrev64_f32(s)
358 Возвращает Packet1cf(pdiv<Packet2f>(res.v, vadd_f32(s, rev_s)))
```

<a id="sym-1793676"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 360 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::pdiv(const Packet2cf & a,const Packet2cf & b)
```

Границы Ctags · строки 360–371

```
363 Объявляет — Packet2cf res = pmul(a,pconj(b));
364 Объявляет — Packet4f s, rev_s;
367 Записывает в s значение vmulq_f32(b.v, b.v)
368 Записывает в rev_s значение vrev64q_f32(s)
370 Возвращает Packet2cf(pdiv<Packet4f>(res.v, vaddq_f32(s, rev_s)))
```

<a id="sym-1793677"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 373 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet1cf,1> &)
```

AST · строки 373–373

```
373 Пустое тело функции.
```

<a id="sym-1793678"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 374 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet2cf,2> & kernel)
```

AST · строки 374–379

```
376 Объявляет — Packet4f tmp = vcombine_f32(vget_high_f32(kernel.packet[0].v), vget_high_f32(kernel.packet[1].v));
377 Записывает в kernel.packet[0].v значение vcombine_f32(vget_low_f32(kernel.packet[0].v), vget_low_f32(kernel.packet[1].v))
378 Записывает в kernel.packet[1].v значение tmp
```

<a id="sym-1793679"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 381 · function

```
EIGEN_STRONG_INLINE Packet1cf Eigen::internal::psqrt(const Packet1cf & a)
```

Границы Ctags · строки 381–383

```
382 Возвращает psqrt_complex<Packet1cf>(a)
```

<a id="sym-1793680"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 385 · function

```
EIGEN_STRONG_INLINE Packet2cf Eigen::internal::psqrt(const Packet2cf & a)
```

Границы Ctags · строки 385–387

```
386 Возвращает psqrt_complex<Packet2cf>(a)
```

<a id="sym-1793681"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 402 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd()
```

AST · строки 402–402

```
402 Пустое тело функции.
```

<a id="sym-1793682"></a>

## Eigen::internal::Packet1cd::Packet1cd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 403 · function

```
EIGEN_STRONG_INLINE Eigen::internal::Packet1cd::Packet1cd(const Packet2d & a)
```

Границы Ctags · строки 403–403

```
403 Пустое тело функции.
```

<a id="sym-1793683"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 446 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pload(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 446–447

```
447 Объявляет — EIGEN_DEBUG_ALIGNED_LOAD return Packet1cd(pload<Packet2d>(reinterpret_cast<const double*>(from)));
```

<a id="sym-1793684"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 449 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::ploadu(const std::complex<double> * from)
```

Границы Ctags с фрагментами · строки 449–450

```
450 Объявляет — EIGEN_DEBUG_UNALIGNED_LOAD return Packet1cd(ploadu<Packet2d>(reinterpret_cast<const double*>(from)));
```

<a id="sym-1793685"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 452 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pset1(const std::complex<double> & from)
```

Границы Ctags · строки 452–456

```
455 Возвращает ploadu<Packet1cd>(&from)
```

<a id="sym-1793686"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 458 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::padd(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 458–459

```
459 Возвращает Packet1cd(padd<Packet2d>(a.v, b.v))
```

<a id="sym-1793687"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 461 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::psub(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 461–462

```
462 Возвращает Packet1cd(psub<Packet2d>(a.v, b.v))
```

<a id="sym-1793688"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 464 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pnegate(const Packet1cd & a)
```

AST · строки 464–465

```
465 Возвращает Packet1cd(pnegate<Packet2d>(a.v))
```

<a id="sym-1793689"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 467 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pconj(const Packet1cd & a)
```

AST · строки 467–468

```
468 Возвращает Packet1cd(vreinterpretq_f64_u64(veorq_u64(vreinterpretq_u64_f64(a.v), p2ul_CONJ_XOR)))
```

<a id="sym-1793690"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 470 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pmul(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 470–488

```
472 Объявляет — Packet2d v1, v2;
475 Записывает в v1 значение vdupq_lane_f64(vget_low_f64(a.v), 0)
477 Записывает в v2 значение vdupq_lane_f64(vget_high_f64(a.v), 0)
479 Записывает в v1 значение vmulq_f64(v1, b.v)
481 Записывает в v2 значение vmulq_f64(v2, b.v)
483 Записывает в v2 значение vreinterpretq_f64_u64(veorq_u64(vreinterpretq_u64_f64(v2), p2ul_CONJ_XOR))
485 Записывает в v2 значение preverse<Packet2d>(v2)
487 Возвращает Packet1cd(vaddq_f64(v1, v2))
```

<a id="sym-1793691"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 490 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pcmp_eq(const Packet1cd & a,const Packet1cd & b)
```

AST · строки 490–500

```
494 Объявляет — Packet2d eq = pcmp_eq<Packet2d>(a.v, b.v);
497 Объявляет — Packet2d eq_swapped = vreinterpretq_f64_u32(vrev64q_u32(vreinterpretq_u32_f64(eq)));
499 Возвращает Packet1cd(pand<Packet2d>(eq, eq_swapped))
```

<a id="sym-1793692"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 502 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pand(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 502–503

```
503 Возвращает Packet1cd(vreinterpretq_f64_u64(vandq_u64(vreinterpretq_u64_f64(a.v),vreinterpretq_u64_f64(b.v))))
```

<a id="sym-1793693"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 505 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::por(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 505–506

```
506 Возвращает Packet1cd(vreinterpretq_f64_u64(vorrq_u64(vreinterpretq_u64_f64(a.v),vreinterpretq_u64_f64(b.v))))
```

<a id="sym-1793694"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 508 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pxor(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 508–509

```
509 Возвращает Packet1cd(vreinterpretq_f64_u64(veorq_u64(vreinterpretq_u64_f64(a.v),vreinterpretq_u64_f64(b.v))))
```

<a id="sym-1793695"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 511 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pandnot(const Packet1cd & a,const Packet1cd & b)
```

Границы Ctags · строки 511–512

```
512 Возвращает Packet1cd(vreinterpretq_f64_u64(vbicq_u64(vreinterpretq_u64_f64(a.v),vreinterpretq_u64_f64(b.v))))
```

<a id="sym-1793696"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 514 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::ploaddup(const std::complex<double> * from)
```

Границы Ctags · строки 514–515

```
515 Возвращает pset1<Packet1cd>(*from)
```

<a id="sym-1793697"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 517 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstore(std::complex<double> * to,const Packet1cd & from)
```

AST · строки 517–518

```
518 Объявляет — EIGEN_DEBUG_ALIGNED_STORE pstore(reinterpret_cast<double*>(to), from.v);
```

<a id="sym-1793698"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 520 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::pstoreu(std::complex<double> * to,const Packet1cd & from)
```

AST · строки 520–521

```
521 Объявляет — EIGEN_DEBUG_UNALIGNED_STORE pstoreu(reinterpret_cast<double*>(to), from.v);
```

<a id="sym-1793699"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 523 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::prefetch(const std::complex<double> * addr)
```

AST · строки 523–524

```
524 Вызывает EIGEN_ARM_PREFETCH(reinterpret_cast<const double*>(addr))
```

<a id="sym-1793700"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 526 · function

```
EIGEN_DEVICE_FUNC Packet1cd Eigen::internal::pgather(const std::complex<double> * from,Index stride)
```

Границы Ctags · строки 526–533

```
529 Объявляет — Packet2d res = pset1<Packet2d>(0.0);
530 Записывает в res значение vsetq_lane_f64(std::real(from[0*stride]), res, 0)
531 Записывает в res значение vsetq_lane_f64(std::imag(from[0*stride]), res, 1)
532 Возвращает Packet1cd(res)
```

<a id="sym-1793701"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 535 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(std::complex<double> * to,const Packet1cd & from,Index stride)
```

AST · строки 535–537

```
537 Записывает в to[stride*0] значение std::complex<double>(vgetq_lane_f64(from.v, 0), vgetq_lane_f64(from.v, 1))
```

<a id="sym-1793702"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 539 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::pfirst(const Packet1cd & a)
```

Границы Ctags с фрагментами · строки 539–544

```
541 Объявляет — EIGEN_ALIGN16 std::complex<double> res;
542 Вызывает pstore<std::complex<double> >(&res, a)
543 Возвращает res
```

<a id="sym-1793703"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 546 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::preverse(const Packet1cd & a)
```

AST · строки 546–546

```
546 Возвращает a
```

<a id="sym-1793704"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 548 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux(const Packet1cd & a)
```

Возвращает результат pfirst с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 548–548

```
548 Возвращает pfirst(a)
```

<a id="sym-1793705"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 550 · function

```
EIGEN_STRONG_INLINE std::complex<double> Eigen::internal::predux_mul(const Packet1cd & a)
```

Возвращает результат pfirst с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 550–550

```
550 Возвращает pfirst(a)
```

<a id="sym-1793706"></a>

## Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 552 · function

```
Eigen::internal::EIGEN_MAKE_CONJ_HELPER_CPLX_REAL(Packet1cd,Packet2d)
```

Границы Ctags · строки 552–562

```
557 Объявляет — Packet1cd res = pmul(a,pconj(b));
558 Объявляет — Packet2d s = pmul<Packet2d>(b.v, b.v);
559 Объявляет — Packet2d rev_s = preverse<Packet2d>(s);
561 Возвращает Packet1cd(pdiv(res.v, padd<Packet2d>(s,rev_s)))
```

<a id="sym-1793707"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 564 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::pcplxflip(const Packet1cd & x)
```

AST · строки 564–565

```
565 Возвращает Packet1cd(preverse(Packet2d(x.v)))
```

<a id="sym-1793708"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 567 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::ptranspose(PacketBlock<Packet1cd,2> & kernel)
```

AST · строки 567–572

```
569 Объявляет — Packet2d tmp = vcombine_f64(vget_high_f64(kernel.packet[0].v), vget_high_f64(kernel.packet[1].v));
570 Записывает в kernel.packet[0].v значение vcombine_f64(vget_low_f64(kernel.packet[0].v), vget_low_f64(kernel.packet[1].v))
571 Записывает в kernel.packet[1].v значение tmp
```

<a id="sym-1793709"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/Complex.h, строка 574 · function

```
EIGEN_STRONG_INLINE Packet1cd Eigen::internal::psqrt(const Packet1cd & a)
```

Границы Ctags · строки 574–576

```
575 Возвращает psqrt_complex<Packet1cd>(a)
```

<a id="sym-1793710"></a>

## Eigen::internal::gebp_traits::acc

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 13 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::acc(const AccPacket & c,const ResPacket & alpha,ResPacket & r) const
```

AST · строки 13–23

```
17 Операция — asm volatile( "vmla.f32 %q[r], %q[c], %q[alpha]" : [r] "+w" (r) : [c] "w" (c), [alpha] "w" (alpha) : )
```

<a id="sym-1793711"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 26 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const Packet4f & a,const Packet4f & b,Packet4f & c,Packet4f & tmp,const LaneIdType &) const
```

Передаёт управление acc с аргументами a, b, c. Сам вызов записан как отдельная инструкция.

AST · строки 26–30

```
29 Вызывает acc(a, b, c)
```

<a id="sym-1793712"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 33 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const Packet4f & a,const QuadPacket<Packet4f> & b,Packet4f & c,Packet4f & tmp,const LaneIdType & lane) const
```

AST · строки 33–37

```
36 Вызывает madd(a, b.get(lane), c, tmp, lane)
```

<a id="sym-1793713"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 51 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,RhsPacket & dest) const
```

AST · строки 51–54

```
53 Записывает в dest значение *b
```

<a id="sym-1793714"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 56 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,RhsPacketx4 & dest) const
```

AST · строки 56–59

```
58 Записывает в dest значение vld1q_f32(b)
```

<a id="sym-1793715"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 61 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar * b,RhsPacket & dest) const
```

AST · строки 61–64

```
63 Записывает в dest значение *b
```

<a id="sym-1793716"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 66 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar *,RhsPacketx4 &) const
```

AST · строки 66–67

```
67 Пустое тело функции.
```

<a id="sym-1793717"></a>

## Eigen::internal::gebp_traits::loadRhsQuad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 69 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhsQuad(const RhsScalar * b,RhsPacket & dest) const
```

Передаёт управление loadRhs с аргументами b,dest. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает loadRhs(b,dest)
```

<a id="sym-1793718"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 74 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacket & a,const RhsPacket & b,AccPacket & c,RhsPacket &,const FixedInt<0> &) const
```

AST · строки 74–77

```
76 Записывает в c значение vfmaq_n_f32(c, a, b)
```

<a id="sym-1793719"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 82 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacket & a,const RhsPacketx4 & b,AccPacket & c,RhsPacket &,const FixedInt<0> &) const
```

AST · строки 82–83

```
83 Вызывает madd_helper<0>(a, b, c)
```

<a id="sym-1793720"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 84 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacket & a,const RhsPacketx4 & b,AccPacket & c,RhsPacket &,const FixedInt<1> &) const
```

AST · строки 84–85

```
85 Вызывает madd_helper<1>(a, b, c)
```

<a id="sym-1793721"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 86 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacket & a,const RhsPacketx4 & b,AccPacket & c,RhsPacket &,const FixedInt<2> &) const
```

AST · строки 86–87

```
87 Вызывает madd_helper<2>(a, b, c)
```

<a id="sym-1793722"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 88 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacket & a,const RhsPacketx4 & b,AccPacket & c,RhsPacket &,const FixedInt<3> &) const
```

AST · строки 88–89

```
89 Вызывает madd_helper<3>(a, b, c)
```

<a id="sym-1793723"></a>

## Eigen::internal::gebp_traits::madd_helper

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 93 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd_helper(const LhsPacket & a,const RhsPacketx4 & b,AccPacket & c) const
```

AST · строки 93–105

```
95 Ветка препроцессора — #if EIGEN_COMP_GNUC_STRICT && !(EIGEN_GNUC_AT_LEAST(9,0))
98   Если (LaneID==0)
98     Операция — asm("fmla %0.4s, %1.4s, %2.s[0]\n" : "+w" (c) : "w" (a), "w" (b) : )
99   Иначе
99     Если (LaneID==1)
99       Операция — asm("fmla %0.4s, %1.4s, %2.s[1]\n" : "+w" (c) : "w" (a), "w" (b) : )
100     Иначе
100       Если (LaneID==2)
100         Операция — asm("fmla %0.4s, %1.4s, %2.s[2]\n" : "+w" (c) : "w" (a), "w" (b) : )
101       Иначе
101         Если (LaneID==3)
101           Операция — asm("fmla %0.4s, %1.4s, %2.s[3]\n" : "+w" (c) : "w" (a), "w" (b) : )
102   Ветка препроцессора — #else
103     Записывает в c значение vfmaq_laneq_f32(c, a, b, LaneID)
```

<a id="sym-1793724"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 119 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,RhsPacket & dest) const
```

AST · строки 119–122

```
121 Записывает в dest значение *b
```

<a id="sym-1793725"></a>

## Eigen::internal::gebp_traits::loadRhs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 124 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhs(const RhsScalar * b,RhsPacketx4 & dest) const
```

AST · строки 124–128

```
126 Записывает в dest.B_0 значение vld1q_f64(b)
127 Записывает в dest.B_1 значение vld1q_f64(b+2)
```

<a id="sym-1793726"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 130 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar * b,RhsPacket & dest) const
```

Передаёт управление loadRhs с аргументами b,dest. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает loadRhs(b,dest)
```

<a id="sym-1793727"></a>

## Eigen::internal::gebp_traits::updateRhs

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 135 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::updateRhs(const RhsScalar *,RhsPacketx4 &) const
```

AST · строки 135–136

```
136 Пустое тело функции.
```

<a id="sym-1793728"></a>

## Eigen::internal::gebp_traits::loadRhsQuad

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 138 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::loadRhsQuad(const RhsScalar * b,RhsPacket & dest) const
```

Передаёт управление loadRhs с аргументами b,dest. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает loadRhs(b,dest)
```

<a id="sym-1793729"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 143 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacket & a,const RhsPacket & b,AccPacket & c,RhsPacket &,const FixedInt<0> &) const
```

AST · строки 143–146

```
145 Записывает в c значение vfmaq_n_f64(c, a, b)
```

<a id="sym-1793730"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 151 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacket & a,const RhsPacketx4 & b,AccPacket & c,RhsPacket &,const FixedInt<0> &) const
```

AST · строки 151–152

```
152 Вызывает madd_helper<0>(a, b, c)
```

<a id="sym-1793731"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 153 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacket & a,const RhsPacketx4 & b,AccPacket & c,RhsPacket &,const FixedInt<1> &) const
```

AST · строки 153–154

```
154 Вызывает madd_helper<1>(a, b, c)
```

<a id="sym-1793732"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 155 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacket & a,const RhsPacketx4 & b,AccPacket & c,RhsPacket &,const FixedInt<2> &) const
```

AST · строки 155–156

```
156 Вызывает madd_helper<2>(a, b, c)
```

<a id="sym-1793733"></a>

## Eigen::internal::gebp_traits::madd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 157 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd(const LhsPacket & a,const RhsPacketx4 & b,AccPacket & c,RhsPacket &,const FixedInt<3> &) const
```

AST · строки 157–158

```
158 Вызывает madd_helper<3>(a, b, c)
```

<a id="sym-1793734"></a>

## Eigen::internal::gebp_traits::madd_helper

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/GeneralBlockPanelKernel.h, строка 162 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::gebp_traits::madd_helper(const LhsPacket & a,const RhsPacketx4 & b,AccPacket & c) const
```

AST · строки 162–177

```
164 Ветка препроцессора — #if EIGEN_COMP_GNUC_STRICT && !(EIGEN_GNUC_AT_LEAST(9,0))
167   Если (LaneID==0)
167     Операция — asm("fmla %0.2d, %1.2d, %2.d[0]\n" : "+w" (c) : "w" (a), "w" (b.B_0) : )
168   Иначе
168     Если (LaneID==1)
168       Операция — asm("fmla %0.2d, %1.2d, %2.d[1]\n" : "+w" (c) : "w" (a), "w" (b.B_0) : )
169     Иначе
169       Если (LaneID==2)
169         Операция — asm("fmla %0.2d, %1.2d, %2.d[0]\n" : "+w" (c) : "w" (a), "w" (b.B_1) : )
170       Иначе
170         Если (LaneID==3)
170           Операция — asm("fmla %0.2d, %1.2d, %2.d[1]\n" : "+w" (c) : "w" (a), "w" (b.B_1) : )
171   Ветка препроцессора — #else
172     Если (LaneID==0)
172       Записывает в c значение vfmaq_laneq_f64(c, a, b.B_0, 0)
173     Иначе
173       Если (LaneID==1)
173         Записывает в c значение vfmaq_laneq_f64(c, a, b.B_0, 1)
174       Иначе
174         Если (LaneID==2)
174           Записывает в c значение vfmaq_laneq_f64(c, a, b.B_1, 0)
175         Иначе
175           Если (LaneID==3)
175             Записывает в c значение vfmaq_laneq_f64(c, a, b.B_1, 1)
```

<a id="sym-1793735"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 15 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2f Eigen::internal::pexp(const Packet2f & x)
```

Возвращает результат pexp_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 15–16

```
16 Возвращает pexp_float(x)
```

<a id="sym-1793736"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 17 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::pexp(const Packet4f & x)
```

Возвращает результат pexp_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 17–18

```
18 Возвращает pexp_float(x)
```

<a id="sym-1793737"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 20 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2f Eigen::internal::plog(const Packet2f & x)
```

Возвращает результат plog_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–21

```
21 Возвращает plog_float(x)
```

<a id="sym-1793738"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 22 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::plog(const Packet4f & x)
```

Возвращает результат plog_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 22–23

```
23 Возвращает plog_float(x)
```

<a id="sym-1793739"></a>

## Eigen::internal::psin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 25 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2f Eigen::internal::psin(const Packet2f & x)
```

Возвращает результат psin_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–26

```
26 Возвращает psin_float(x)
```

<a id="sym-1793740"></a>

## Eigen::internal::psin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 27 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::psin(const Packet4f & x)
```

Возвращает результат psin_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 27–28

```
28 Возвращает psin_float(x)
```

<a id="sym-1793741"></a>

## Eigen::internal::pcos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 30 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2f Eigen::internal::pcos(const Packet2f & x)
```

Возвращает результат pcos_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–31

```
31 Возвращает pcos_float(x)
```

<a id="sym-1793742"></a>

## Eigen::internal::pcos

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 32 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::pcos(const Packet4f & x)
```

Возвращает результат pcos_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–33

```
33 Возвращает pcos_float(x)
```

<a id="sym-1793743"></a>

## Eigen::internal::ptanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 36 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2f Eigen::internal::ptanh(const Packet2f & x)
```

Возвращает результат internal::generic_fast_tanh_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 36–37

```
37 Возвращает internal::generic_fast_tanh_float(x)
```

<a id="sym-1793744"></a>

## Eigen::internal::ptanh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 38 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet4f Eigen::internal::ptanh(const Packet4f & x)
```

Возвращает результат internal::generic_fast_tanh_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–39

```
39 Возвращает internal::generic_fast_tanh_float(x)
```

<a id="sym-1793745"></a>

## Eigen::internal::BF16_PACKET_FUNCTION

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 41 · function

```
Eigen::internal::BF16_PACKET_FUNCTION(Packet4f,Packet4bf,psin)
```

Границы Ctags · строки 41–53

```
49 Объявляет — Packet4f fexponent;
50 Объявляет — const Packet4bf out = F32ToBf16(pfrexp<Packet4f>(Bf16ToF32(a), fexponent));
51 Записывает в exponent значение F32ToBf16(fexponent)
52 Возвращает out
```

<a id="sym-1793746"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 56 · function

```
EIGEN_STRONG_INLINE Packet4bf Eigen::internal::pldexp(const Packet4bf & a,const Packet4bf & exponent)
```

AST · строки 56–58

```
57 Возвращает F32ToBf16(pldexp<Packet4f>(Bf16ToF32(a), Bf16ToF32(exponent)))
```

<a id="sym-1793747"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 63 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::pexp(const Packet2d & x)
```

Возвращает результат pexp_double с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 63–64

```
64 Возвращает pexp_double(x)
```

<a id="sym-1793748"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/MathFunctions.h, строка 66 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_UNUSED Packet2d Eigen::internal::plog(const Packet2d & x)
```

Возвращает результат plog_double с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–67

```
67 Возвращает plog_double(x)
```

<a id="sym-1793749"></a>

## Eigen::internal::shuffle1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 83 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::shuffle1(const Packet4f & m,int mask)
```

AST · строки 83–87

```
84 Объявляет — const float* a = reinterpret_cast<const float*>(&m);
85 Объявляет — Packet4f res = {*(a + (mask & 3)), *(a + ((mask >> 2) & 3)), *(a + ((mask >> 4) & 3 )), *(a + ((mask >> 6) & 3))};
86 Возвращает res
```

<a id="sym-1793750"></a>

## Eigen::internal::shuffle2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 94 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::shuffle2(const Packet4f & m,const Packet4f & n,int mask)
```

AST · строки 94–100

```
96 Объявляет — const float* a = reinterpret_cast<const float*>(&m);
97 Объявляет — const float* b = reinterpret_cast<const float*>(&n);
98 Объявляет — Packet4f res = {*(a + (mask & 3)), *(a + ((mask >> 2) & 3)), *(b + ((mask >> 4) & 3)), *(b + ((mask >> 6) & 3))};
99 Возвращает res
```

<a id="sym-1793751"></a>

## Eigen::internal::shuffle2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 103 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::shuffle2(const Packet4f & m,const Packet4f & n,int mask)
```

AST · строки 103–109

```
105 Объявляет — const float* a = reinterpret_cast<const float*>(&m);
106 Объявляет — const float* b = reinterpret_cast<const float*>(&n);
107 Объявляет — Packet4f res = {*(a + (mask & 3)), *(b + ((mask >> 2) & 3)), *(a + ((mask >> 4) & 3)), *(b + ((mask >> 6) & 3))};
108 Возвращает res
```

<a id="sym-1793752"></a>

## Eigen::internal::eigen_neon_shuffle_mask

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 111 · function

```
EIGEN_STRONG_INLINE int Eigen::internal::eigen_neon_shuffle_mask(int p,int q,int r,int s)
```

AST · строки 111–111

```
111 Возвращает ((s)<<6|(r)<<4|(q)<<2|(p))
```

<a id="sym-1793753"></a>

## Eigen::internal::vec4f_swizzle1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 113 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::vec4f_swizzle1(const Packet4f & a,int p,int q,int r,int s)
```

AST · строки 113–116

```
115 Возвращает shuffle1(a, eigen_neon_shuffle_mask(p, q, r, s))
```

<a id="sym-1793754"></a>

## Eigen::internal::vec4f_swizzle2

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 117 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::vec4f_swizzle2(const Packet4f & a,const Packet4f & b,int p,int q,int r,int s)
```

AST · строки 117–120

```
119 Возвращает shuffle2<false>(a,b,eigen_neon_shuffle_mask(p, q, r, s))
```

<a id="sym-1793755"></a>

## Eigen::internal::vec4f_movelh

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 121 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::vec4f_movelh(const Packet4f & a,const Packet4f & b)
```

AST · строки 121–124

```
123 Возвращает shuffle2<false>(a,b,eigen_neon_shuffle_mask(0, 1, 0, 1))
```

<a id="sym-1793756"></a>

## Eigen::internal::vec4f_movehl

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 125 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::vec4f_movehl(const Packet4f & a,const Packet4f & b)
```

AST · строки 125–128

```
127 Возвращает shuffle2<false>(b,a,eigen_neon_shuffle_mask(2, 3, 2, 3))
```

<a id="sym-1793757"></a>

## Eigen::internal::vec4f_unpacklo

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 129 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::vec4f_unpacklo(const Packet4f & a,const Packet4f & b)
```

AST · строки 129–132

```
131 Возвращает shuffle2<true>(a,b,eigen_neon_shuffle_mask(0, 0, 1, 1))
```

<a id="sym-1793758"></a>

## Eigen::internal::vec4f_unpackhi

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 133 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::vec4f_unpackhi(const Packet4f & a,const Packet4f & b)
```

AST · строки 133–136

```
135 Возвращает shuffle2<true>(a,b,eigen_neon_shuffle_mask(2, 2, 3, 3))
```

<a id="sym-1793759"></a>

## Eigen::internal::vld1q_f32

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 451 · function

```
EIGEN_STRONG_INLINE float32x4_t Eigen::internal::vld1q_f32(const float * x)
```

AST · строки 451–451

```
451 Возвращает ::vld1q_f32((const float32_t*)x)
```

<a id="sym-1793760"></a>

## Eigen::internal::vld1_f32

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 452 · function

```
EIGEN_STRONG_INLINE float32x2_t Eigen::internal::vld1_f32(const float * x)
```

AST · строки 452–452

```
452 Возвращает ::vld1_f32 ((const float32_t*)x)
```

<a id="sym-1793761"></a>

## Eigen::internal::vld1_dup_f32

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 453 · function

```
EIGEN_STRONG_INLINE float32x2_t Eigen::internal::vld1_dup_f32(const float * x)
```

AST · строки 453–453

```
453 Возвращает ::vld1_dup_f32 ((const float32_t*)x)
```

<a id="sym-1793762"></a>

## Eigen::internal::vst1q_f32

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 454 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::vst1q_f32(float * to,float32x4_t from)
```

AST · строки 454–454

```
454 Вызывает ::vst1q_f32((float32_t*)to,from)
```

<a id="sym-1793763"></a>

## Eigen::internal::vst1_f32

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 455 · function

```
EIGEN_STRONG_INLINE void Eigen::internal::vst1_f32(float * to,float32x2_t from)
```

AST · строки 455–455

```
455 Вызывает ::vst1_f32 ((float32_t*)to,from)
```

<a id="sym-1793764"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 694 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pset1(const float & from)
```

Возвращает результат vdup_n_f32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 694–694

```
694 Возвращает vdup_n_f32(from)
```

<a id="sym-1793765"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 695 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pset1(const float & from)
```

Возвращает результат vdupq_n_f32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 695–695

```
695 Возвращает vdupq_n_f32(from)
```

<a id="sym-1793766"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 696 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pset1(const int8_t & from)
```

Границы Ctags · строки 696–697

```
697 Возвращает vget_lane_s32(vreinterpret_s32_s8(vdup_n_s8(from)), 0)
```

<a id="sym-1793767"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 698 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pset1(const int8_t & from)
```

Возвращает результат vdup_n_s8 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 698–698

```
698 Возвращает vdup_n_s8(from)
```

<a id="sym-1793768"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 699 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pset1(const int8_t & from)
```

Возвращает результат vdupq_n_s8 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 699–699

```
699 Возвращает vdupq_n_s8(from)
```

<a id="sym-1793769"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 700 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pset1(const uint8_t & from)
```

Границы Ctags · строки 700–701

```
701 Возвращает vget_lane_u32(vreinterpret_u32_u8(vdup_n_u8(from)), 0)
```

<a id="sym-1793770"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 702 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pset1(const uint8_t & from)
```

Возвращает результат vdup_n_u8 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 702–702

```
702 Возвращает vdup_n_u8(from)
```

<a id="sym-1793771"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 703 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pset1(const uint8_t & from)
```

Возвращает результат vdupq_n_u8 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 703–703

```
703 Возвращает vdupq_n_u8(from)
```

<a id="sym-1793772"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 704 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pset1(const int16_t & from)
```

Возвращает результат vdup_n_s16 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 704–704

```
704 Возвращает vdup_n_s16(from)
```

<a id="sym-1793773"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 705 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pset1(const int16_t & from)
```

Возвращает результат vdupq_n_s16 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 705–705

```
705 Возвращает vdupq_n_s16(from)
```

<a id="sym-1793774"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 706 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pset1(const uint16_t & from)
```

Возвращает результат vdup_n_u16 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 706–706

```
706 Возвращает vdup_n_u16(from)
```

<a id="sym-1793775"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 707 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pset1(const uint16_t & from)
```

Возвращает результат vdupq_n_u16 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 707–707

```
707 Возвращает vdupq_n_u16(from)
```

<a id="sym-1793776"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 708 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pset1(const int32_t & from)
```

Возвращает результат vdup_n_s32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 708–708

```
708 Возвращает vdup_n_s32(from)
```

<a id="sym-1793777"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 709 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pset1(const int32_t & from)
```

Возвращает результат vdupq_n_s32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 709–709

```
709 Возвращает vdupq_n_s32(from)
```

<a id="sym-1793778"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 710 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pset1(const uint32_t & from)
```

Возвращает результат vdup_n_u32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 710–710

```
710 Возвращает vdup_n_u32(from)
```

<a id="sym-1793779"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 711 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pset1(const uint32_t & from)
```

Возвращает результат vdupq_n_u32 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 711–711

```
711 Возвращает vdupq_n_u32(from)
```

<a id="sym-1793780"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 712 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pset1(const int64_t & from)
```

Возвращает результат vdupq_n_s64 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 712–712

```
712 Возвращает vdupq_n_s64(from)
```

<a id="sym-1793781"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 713 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pset1(const uint64_t & from)
```

Возвращает результат vdupq_n_u64 с аргументами from. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 713–713

```
713 Возвращает vdupq_n_u64(from)
```

<a id="sym-1793782"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 715 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pset1frombits(unsigned int from)
```

AST · строки 715–716

```
716 Возвращает vreinterpret_f32_u32(vdup_n_u32(from))
```

<a id="sym-1793783"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 717 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pset1frombits(unsigned int from)
```

AST · строки 717–718

```
718 Возвращает vreinterpretq_f32_u32(vdupq_n_u32(from))
```

<a id="sym-1793784"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 720 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::plset(const float & a)
```

Границы Ctags · строки 720–724

```
722 Объявляет — const float c[] = {0.0f,1.0f};
723 Возвращает vadd_f32(pset1<Packet2f>(a), vld1_f32(c))
```

<a id="sym-1793785"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 725 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::plset(const float & a)
```

Границы Ctags · строки 725–729

```
727 Объявляет — const float c[] = {0.0f,1.0f,2.0f,3.0f};
728 Возвращает vaddq_f32(pset1<Packet4f>(a), vld1q_f32(c))
```

<a id="sym-1793786"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 730 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::plset(const int8_t & a)
```

Границы Ctags · строки 730–731

```
731 Возвращает vget_lane_s32(vreinterpret_s32_s8(vadd_s8(vreinterpret_s8_u32(vdup_n_u32(0x03020100)), vdup_n_s8(a))), 0)
```

<a id="sym-1793787"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 732 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::plset(const int8_t & a)
```

Границы Ctags · строки 732–736

```
734 Объявляет — const int8_t c[] = {0,1,2,3,4,5,6,7};
735 Возвращает vadd_s8(pset1<Packet8c>(a), vld1_s8(c))
```

<a id="sym-1793788"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 737 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::plset(const int8_t & a)
```

Границы Ctags · строки 737–741

```
739 Объявляет — const int8_t c[] = {0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15};
740 Возвращает vaddq_s8(pset1<Packet16c>(a), vld1q_s8(c))
```

<a id="sym-1793789"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 742 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::plset(const uint8_t & a)
```

Границы Ctags · строки 742–743

```
743 Возвращает vget_lane_u32(vreinterpret_u32_u8(vadd_u8(vreinterpret_u8_u32(vdup_n_u32(0x03020100)), vdup_n_u8(a))), 0)
```

<a id="sym-1793790"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 744 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::plset(const uint8_t & a)
```

Границы Ctags · строки 744–748

```
746 Объявляет — const uint8_t c[] = {0,1,2,3,4,5,6,7};
747 Возвращает vadd_u8(pset1<Packet8uc>(a), vld1_u8(c))
```

<a id="sym-1793791"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 749 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::plset(const uint8_t & a)
```

Границы Ctags · строки 749–753

```
751 Объявляет — const uint8_t c[] = {0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15};
752 Возвращает vaddq_u8(pset1<Packet16uc>(a), vld1q_u8(c))
```

<a id="sym-1793792"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 754 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::plset(const int16_t & a)
```

Границы Ctags · строки 754–758

```
756 Объявляет — const int16_t c[] = {0,1,2,3};
757 Возвращает vadd_s16(pset1<Packet4s>(a), vld1_s16(c))
```

<a id="sym-1793793"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 759 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::plset(const uint16_t & a)
```

Границы Ctags · строки 759–763

```
761 Объявляет — const uint16_t c[] = {0,1,2,3};
762 Возвращает vadd_u16(pset1<Packet4us>(a), vld1_u16(c))
```

<a id="sym-1793794"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 764 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::plset(const int16_t & a)
```

Границы Ctags · строки 764–768

```
766 Объявляет — const int16_t c[] = {0,1,2,3,4,5,6,7};
767 Возвращает vaddq_s16(pset1<Packet8s>(a), vld1q_s16(c))
```

<a id="sym-1793795"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 769 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::plset(const uint16_t & a)
```

Границы Ctags · строки 769–773

```
771 Объявляет — const uint16_t c[] = {0,1,2,3,4,5,6,7};
772 Возвращает vaddq_u16(pset1<Packet8us>(a), vld1q_u16(c))
```

<a id="sym-1793796"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 774 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::plset(const int32_t & a)
```

Границы Ctags · строки 774–778

```
776 Объявляет — const int32_t c[] = {0,1};
777 Возвращает vadd_s32(pset1<Packet2i>(a), vld1_s32(c))
```

<a id="sym-1793797"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 779 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::plset(const int32_t & a)
```

Границы Ctags · строки 779–783

```
781 Объявляет — const int32_t c[] = {0,1,2,3};
782 Возвращает vaddq_s32(pset1<Packet4i>(a), vld1q_s32(c))
```

<a id="sym-1793798"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 784 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::plset(const uint32_t & a)
```

Границы Ctags · строки 784–788

```
786 Объявляет — const uint32_t c[] = {0,1};
787 Возвращает vadd_u32(pset1<Packet2ui>(a), vld1_u32(c))
```

<a id="sym-1793799"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 789 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::plset(const uint32_t & a)
```

Границы Ctags · строки 789–793

```
791 Объявляет — const uint32_t c[] = {0,1,2,3};
792 Возвращает vaddq_u32(pset1<Packet4ui>(a), vld1q_u32(c))
```

<a id="sym-1793800"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 794 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::plset(const int64_t & a)
```

Границы Ctags · строки 794–798

```
796 Объявляет — const int64_t c[] = {0,1};
797 Возвращает vaddq_s64(pset1<Packet2l>(a), vld1q_s64(c))
```

<a id="sym-1793801"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 799 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::plset(const uint64_t & a)
```

Границы Ctags · строки 799–803

```
801 Объявляет — const uint64_t c[] = {0,1};
802 Возвращает vaddq_u64(pset1<Packet2ul>(a), vld1q_u64(c))
```

<a id="sym-1793802"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 805 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::padd(const Packet2f & a,const Packet2f & b)
```

Возвращает результат vadd_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 805–805

```
805 Возвращает vadd_f32(a,b)
```

<a id="sym-1793803"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 806 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::padd(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vaddq_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 806–806

```
806 Возвращает vaddq_f32(a,b)
```

<a id="sym-1793804"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 807 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::padd(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 807–812

```
809 Возвращает vget_lane_s32(vreinterpret_s32_s8(vadd_s8( vreinterpret_s8_s32(vdup_n_s32(a)), vreinterpret_s8_s32(vdup_n_s32(b)))), 0)
```

<a id="sym-1793805"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 813 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::padd(const Packet8c & a,const Packet8c & b)
```

Возвращает результат vadd_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 813–813

```
813 Возвращает vadd_s8(a,b)
```

<a id="sym-1793806"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 814 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::padd(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vaddq_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 814–814

```
814 Возвращает vaddq_s8(a,b)
```

<a id="sym-1793807"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 815 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::padd(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 815–820

```
817 Возвращает vget_lane_u32(vreinterpret_u32_u8(vadd_u8( vreinterpret_u8_u32(vdup_n_u32(a)), vreinterpret_u8_u32(vdup_n_u32(b)))), 0)
```

<a id="sym-1793808"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 821 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::padd(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vadd_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 821–821

```
821 Возвращает vadd_u8(a,b)
```

<a id="sym-1793809"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 822 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::padd(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vaddq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 822–822

```
822 Возвращает vaddq_u8(a,b)
```

<a id="sym-1793810"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 823 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::padd(const Packet4s & a,const Packet4s & b)
```

Возвращает результат vadd_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 823–823

```
823 Возвращает vadd_s16(a,b)
```

<a id="sym-1793811"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 824 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::padd(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vaddq_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 824–824

```
824 Возвращает vaddq_s16(a,b)
```

<a id="sym-1793812"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 825 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::padd(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vadd_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 825–825

```
825 Возвращает vadd_u16(a,b)
```

<a id="sym-1793813"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 826 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::padd(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vaddq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 826–826

```
826 Возвращает vaddq_u16(a,b)
```

<a id="sym-1793814"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 827 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::padd(const Packet2i & a,const Packet2i & b)
```

Возвращает результат vadd_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 827–827

```
827 Возвращает vadd_s32(a,b)
```

<a id="sym-1793815"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 828 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::padd(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vaddq_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 828–828

```
828 Возвращает vaddq_s32(a,b)
```

<a id="sym-1793816"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 829 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::padd(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vadd_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 829–829

```
829 Возвращает vadd_u32(a,b)
```

<a id="sym-1793817"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 830 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::padd(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vaddq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 830–830

```
830 Возвращает vaddq_u32(a,b)
```

<a id="sym-1793818"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 831 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::padd(const Packet2l & a,const Packet2l & b)
```

Возвращает результат vaddq_s64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 831–831

```
831 Возвращает vaddq_s64(a,b)
```

<a id="sym-1793819"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 832 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::padd(const Packet2ul & a,const Packet2ul & b)
```

Возвращает результат vaddq_u64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 832–832

```
832 Возвращает vaddq_u64(a,b)
```

<a id="sym-1793820"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 834 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::psub(const Packet2f & a,const Packet2f & b)
```

Возвращает результат vsub_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 834–834

```
834 Возвращает vsub_f32(a,b)
```

<a id="sym-1793821"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 835 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::psub(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vsubq_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 835–835

```
835 Возвращает vsubq_f32(a,b)
```

<a id="sym-1793822"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 836 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::psub(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 836–841

```
838 Возвращает vget_lane_s32(vreinterpret_s32_s8(vsub_s8( vreinterpret_s8_s32(vdup_n_s32(a)), vreinterpret_s8_s32(vdup_n_s32(b)))), 0)
```

<a id="sym-1793823"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 842 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::psub(const Packet8c & a,const Packet8c & b)
```

Возвращает результат vsub_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 842–842

```
842 Возвращает vsub_s8(a,b)
```

<a id="sym-1793824"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 843 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::psub(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vsubq_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 843–843

```
843 Возвращает vsubq_s8(a,b)
```

<a id="sym-1793825"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 844 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::psub(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 844–849

```
846 Возвращает vget_lane_u32(vreinterpret_u32_u8(vsub_u8( vreinterpret_u8_u32(vdup_n_u32(a)), vreinterpret_u8_u32(vdup_n_u32(b)))), 0)
```

<a id="sym-1793826"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 850 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::psub(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vsub_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 850–850

```
850 Возвращает vsub_u8(a,b)
```

<a id="sym-1793827"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 851 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::psub(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vsubq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 851–851

```
851 Возвращает vsubq_u8(a,b)
```

<a id="sym-1793828"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 852 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::psub(const Packet4s & a,const Packet4s & b)
```

Возвращает результат vsub_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 852–852

```
852 Возвращает vsub_s16(a,b)
```

<a id="sym-1793829"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 853 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::psub(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vsubq_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 853–853

```
853 Возвращает vsubq_s16(a,b)
```

<a id="sym-1793830"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 854 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::psub(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vsub_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 854–854

```
854 Возвращает vsub_u16(a,b)
```

<a id="sym-1793831"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 855 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::psub(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vsubq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 855–855

```
855 Возвращает vsubq_u16(a,b)
```

<a id="sym-1793832"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 856 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::psub(const Packet2i & a,const Packet2i & b)
```

Возвращает результат vsub_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 856–856

```
856 Возвращает vsub_s32(a,b)
```

<a id="sym-1793833"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 857 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::psub(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vsubq_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 857–857

```
857 Возвращает vsubq_s32(a,b)
```

<a id="sym-1793834"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 858 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::psub(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vsub_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 858–858

```
858 Возвращает vsub_u32(a,b)
```

<a id="sym-1793835"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 859 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::psub(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vsubq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 859–859

```
859 Возвращает vsubq_u32(a,b)
```

<a id="sym-1793836"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 860 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::psub(const Packet2l & a,const Packet2l & b)
```

Возвращает результат vsubq_s64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 860–860

```
860 Возвращает vsubq_s64(a,b)
```

<a id="sym-1793837"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 861 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::psub(const Packet2ul & a,const Packet2ul & b)
```

Возвращает результат vsubq_u64 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 861–861

```
861 Возвращает vsubq_u64(a,b)
```

<a id="sym-1793838"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 863 · prototype

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pxor(const Packet2f & a,const Packet2f & b)
```

[Разбор связанной реализации](symbols-1795.md#sym-1794076)

<a id="sym-1793839"></a>

## Eigen::internal::paddsub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 864 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::paddsub(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 864–867

```
865 Объявляет — Packet2f mask = {numext::bit_cast<float>(0x80000000u), 0.0f};
866 Возвращает padd(a, pxor(mask, b))
```

<a id="sym-1793840"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 868 · prototype

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pxor(const Packet4f & a,const Packet4f & b)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1793.md#sym-1792693) · [вариант 2](symbols-1794.md#sym-1793530) · [вариант 3](symbols-1795.md#sym-1794077) · [вариант 4](symbols-1796.md#sym-1795055)

Употребления имени в той же области · [строка 741](symbols-1794.md#sym-1793047)

<a id="sym-1793841"></a>

## Eigen::internal::paddsub

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 869 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::paddsub(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 869–872

```
870 Объявляет — Packet4f mask = {numext::bit_cast<float>(0x80000000u), 0.0f, numext::bit_cast<float>(0x80000000u), 0.0f};
871 Возвращает padd(a, pxor(mask, b))
```

<a id="sym-1793842"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 874 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pnegate(const Packet2f & a)
```

Возвращает результат vneg_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–874

```
874 Возвращает vneg_f32(a)
```

<a id="sym-1793843"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 875 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pnegate(const Packet4f & a)
```

Возвращает результат vnegq_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 875–875

```
875 Возвращает vnegq_f32(a)
```

<a id="sym-1793844"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 876 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pnegate(const Packet4c & a)
```

AST · строки 876–877

```
877 Возвращает vget_lane_s32(vreinterpret_s32_s8(vneg_s8(vreinterpret_s8_s32(vdup_n_s32(a)))), 0)
```

<a id="sym-1793845"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 878 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pnegate(const Packet8c & a)
```

Возвращает результат vneg_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 878–878

```
878 Возвращает vneg_s8(a)
```

<a id="sym-1793846"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 879 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pnegate(const Packet16c & a)
```

Возвращает результат vnegq_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–879

```
879 Возвращает vnegq_s8(a)
```

<a id="sym-1793847"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 880 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pnegate(const Packet4s & a)
```

Возвращает результат vneg_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–880

```
880 Возвращает vneg_s16(a)
```

<a id="sym-1793848"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 881 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pnegate(const Packet8s & a)
```

Возвращает результат vnegq_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–881

```
881 Возвращает vnegq_s16(a)
```

<a id="sym-1793849"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 882 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pnegate(const Packet2i & a)
```

Возвращает результат vneg_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–882

```
882 Возвращает vneg_s32(a)
```

<a id="sym-1793850"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 883 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pnegate(const Packet4i & a)
```

Возвращает результат vnegq_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 883–883

```
883 Возвращает vnegq_s32(a)
```

<a id="sym-1793851"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 884 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pnegate(const Packet2l & a)
```

AST · строки 884–892

```
885 Ветка препроцессора — #if EIGEN_ARCH_ARM64
886   Возвращает vnegq_s64(a)
887   Ветка препроцессора — #else
888     Возвращает vcombine_s64( vdup_n_s64(-vgetq_lane_s64(a, 0)), vdup_n_s64(-vgetq_lane_s64(a, 1)))
```

<a id="sym-1793852"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 894 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pconj(const Packet2f & a)
```

AST · строки 894–894

```
894 Возвращает a
```

<a id="sym-1793853"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 895 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pconj(const Packet4f & a)
```

AST · строки 895–895

```
895 Возвращает a
```

<a id="sym-1793854"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 896 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pconj(const Packet4c & a)
```

AST · строки 896–896

```
896 Возвращает a
```

<a id="sym-1793855"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 897 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pconj(const Packet8c & a)
```

AST · строки 897–897

```
897 Возвращает a
```

<a id="sym-1793856"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 898 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pconj(const Packet16c & a)
```

AST · строки 898–898

```
898 Возвращает a
```

<a id="sym-1793857"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 899 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pconj(const Packet4uc & a)
```

AST · строки 899–899

```
899 Возвращает a
```

<a id="sym-1793858"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 900 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pconj(const Packet8uc & a)
```

AST · строки 900–900

```
900 Возвращает a
```

<a id="sym-1793859"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 901 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pconj(const Packet16uc & a)
```

AST · строки 901–901

```
901 Возвращает a
```

<a id="sym-1793860"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 902 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pconj(const Packet4s & a)
```

AST · строки 902–902

```
902 Возвращает a
```

<a id="sym-1793861"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 903 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pconj(const Packet8s & a)
```

AST · строки 903–903

```
903 Возвращает a
```

<a id="sym-1793862"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 904 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pconj(const Packet4us & a)
```

AST · строки 904–904

```
904 Возвращает a
```

<a id="sym-1793863"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 905 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pconj(const Packet8us & a)
```

AST · строки 905–905

```
905 Возвращает a
```

<a id="sym-1793864"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 906 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pconj(const Packet2i & a)
```

AST · строки 906–906

```
906 Возвращает a
```

<a id="sym-1793865"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 907 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pconj(const Packet4i & a)
```

AST · строки 907–907

```
907 Возвращает a
```

<a id="sym-1793866"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 908 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pconj(const Packet2ui & a)
```

AST · строки 908–908

```
908 Возвращает a
```

<a id="sym-1793867"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 909 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pconj(const Packet4ui & a)
```

AST · строки 909–909

```
909 Возвращает a
```

<a id="sym-1793868"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 910 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pconj(const Packet2l & a)
```

AST · строки 910–910

```
910 Возвращает a
```

<a id="sym-1793869"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 911 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pconj(const Packet2ul & a)
```

AST · строки 911–911

```
911 Возвращает a
```

<a id="sym-1793870"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 913 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pmul(const Packet2f & a,const Packet2f & b)
```

Возвращает результат vmul_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 913–913

```
913 Возвращает vmul_f32(a,b)
```

<a id="sym-1793871"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 914 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmul(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vmulq_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 914–914

```
914 Возвращает vmulq_f32(a,b)
```

<a id="sym-1793872"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 915 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pmul(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 915–920

```
917 Возвращает vget_lane_s32(vreinterpret_s32_s8(vmul_s8( vreinterpret_s8_s32(vdup_n_s32(a)), vreinterpret_s8_s32(vdup_n_s32(b)))), 0)
```

<a id="sym-1793873"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 921 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pmul(const Packet8c & a,const Packet8c & b)
```

Возвращает результат vmul_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 921–921

```
921 Возвращает vmul_s8(a,b)
```

<a id="sym-1793874"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 922 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pmul(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vmulq_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 922–922

```
922 Возвращает vmulq_s8(a,b)
```

<a id="sym-1793875"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 923 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pmul(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 923–928

```
925 Возвращает vget_lane_u32(vreinterpret_u32_u8(vmul_u8( vreinterpret_u8_u32(vdup_n_u32(a)), vreinterpret_u8_u32(vdup_n_u32(b)))), 0)
```

<a id="sym-1793876"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 929 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pmul(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vmul_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 929–929

```
929 Возвращает vmul_u8(a,b)
```

<a id="sym-1793877"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 930 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pmul(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vmulq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 930–930

```
930 Возвращает vmulq_u8(a,b)
```

<a id="sym-1793878"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 931 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pmul(const Packet4s & a,const Packet4s & b)
```

Возвращает результат vmul_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 931–931

```
931 Возвращает vmul_s16(a,b)
```

<a id="sym-1793879"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 932 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pmul(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vmulq_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 932–932

```
932 Возвращает vmulq_s16(a,b)
```

<a id="sym-1793880"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 933 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pmul(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vmul_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 933–933

```
933 Возвращает vmul_u16(a,b)
```

<a id="sym-1793881"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 934 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pmul(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vmulq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 934–934

```
934 Возвращает vmulq_u16(a,b)
```

<a id="sym-1793882"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 935 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pmul(const Packet2i & a,const Packet2i & b)
```

Возвращает результат vmul_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 935–935

```
935 Возвращает vmul_s32(a,b)
```

<a id="sym-1793883"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 936 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmul(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vmulq_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 936–936

```
936 Возвращает vmulq_s32(a,b)
```

<a id="sym-1793884"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 937 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pmul(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vmul_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 937–937

```
937 Возвращает vmul_u32(a,b)
```

<a id="sym-1793885"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 938 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pmul(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vmulq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 938–938

```
938 Возвращает vmulq_u32(a,b)
```

<a id="sym-1793886"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 939 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pmul(const Packet2l & a,const Packet2l & b)
```

Границы Ctags · строки 939–943

```
940 Возвращает vcombine_s64( vdup_n_s64(vgetq_lane_s64(a, 0)*vgetq_lane_s64(b, 0)), vdup_n_s64(vgetq_lane_s64(a, 1)*vgetq_lane_s64(b, 1)))
```

<a id="sym-1793887"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 944 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pmul(const Packet2ul & a,const Packet2ul & b)
```

Границы Ctags · строки 944–948

```
945 Возвращает vcombine_u64( vdup_n_u64(vgetq_lane_u64(a, 0)*vgetq_lane_u64(b, 0)), vdup_n_u64(vgetq_lane_u64(a, 1)*vgetq_lane_u64(b, 1)))
```

<a id="sym-1793888"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 950 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pdiv(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 950–974

```
952 Ветка препроцессора — #if EIGEN_ARCH_ARM64
953   Возвращает vdiv_f32(a,b)
954   Ветка препроцессора — #else
955     Объявляет — Packet2f inv, restep, div;
962     Записывает в inv значение vrecpe_f32(b)
966     Записывает в restep значение vrecps_f32(b, inv)
967     Записывает в inv значение vmul_f32(restep, inv)
970     Записывает в div значение vmul_f32(a, inv)
972     Возвращает div
```

<a id="sym-1793889"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 975 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pdiv(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 975–999

```
977 Ветка препроцессора — #if EIGEN_ARCH_ARM64
978   Возвращает vdivq_f32(a,b)
979   Ветка препроцессора — #else
980     Объявляет — Packet4f inv, restep, div;
987     Записывает в inv значение vrecpeq_f32(b)
991     Записывает в restep значение vrecpsq_f32(b, inv)
992     Записывает в inv значение vmulq_f32(restep, inv)
995     Записывает в div значение vmulq_f32(a, inv)
997     Возвращает div
```

<a id="sym-1793890"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1001 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pdiv(const Packet4c &,const Packet4c &)
```

Границы Ctags · строки 1001–1005

```
1003 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1004 Возвращает pset1<Packet4c>(0)
```

<a id="sym-1793891"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1006 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pdiv(const Packet8c &,const Packet8c &)
```

Границы Ctags · строки 1006–1010

```
1008 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1009 Возвращает pset1<Packet8c>(0)
```

<a id="sym-1793892"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1011 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pdiv(const Packet16c &,const Packet16c &)
```

Границы Ctags · строки 1011–1015

```
1013 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1014 Возвращает pset1<Packet16c>(0)
```

<a id="sym-1793893"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1016 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pdiv(const Packet4uc &,const Packet4uc &)
```

Границы Ctags · строки 1016–1020

```
1018 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1019 Возвращает pset1<Packet4uc>(0)
```

<a id="sym-1793894"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1021 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pdiv(const Packet8uc &,const Packet8uc &)
```

Границы Ctags · строки 1021–1025

```
1023 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1024 Возвращает pset1<Packet8uc>(0)
```

<a id="sym-1793895"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1026 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pdiv(const Packet16uc &,const Packet16uc &)
```

Границы Ctags · строки 1026–1030

```
1028 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1029 Возвращает pset1<Packet16uc>(0)
```

<a id="sym-1793896"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1031 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pdiv(const Packet4s &,const Packet4s &)
```

Границы Ctags · строки 1031–1035

```
1033 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1034 Возвращает pset1<Packet4s>(0)
```

<a id="sym-1793897"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1036 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pdiv(const Packet8s &,const Packet8s &)
```

Границы Ctags · строки 1036–1040

```
1038 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1039 Возвращает pset1<Packet8s>(0)
```

<a id="sym-1793898"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1041 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pdiv(const Packet4us &,const Packet4us &)
```

Границы Ctags · строки 1041–1045

```
1043 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1044 Возвращает pset1<Packet4us>(0)
```

<a id="sym-1793899"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1046 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pdiv(const Packet8us &,const Packet8us &)
```

Границы Ctags · строки 1046–1050

```
1048 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1049 Возвращает pset1<Packet8us>(0)
```

<a id="sym-1793900"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1051 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pdiv(const Packet2i &,const Packet2i &)
```

Границы Ctags · строки 1051–1055

```
1053 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1054 Возвращает pset1<Packet2i>(0)
```

<a id="sym-1793901"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1056 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pdiv(const Packet4i &,const Packet4i &)
```

Границы Ctags · строки 1056–1060

```
1058 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1059 Возвращает pset1<Packet4i>(0)
```

<a id="sym-1793902"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1061 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pdiv(const Packet2ui &,const Packet2ui &)
```

Границы Ctags · строки 1061–1065

```
1063 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1064 Возвращает pset1<Packet2ui>(0)
```

<a id="sym-1793903"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1066 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pdiv(const Packet4ui &,const Packet4ui &)
```

Границы Ctags · строки 1066–1070

```
1068 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1069 Возвращает pset1<Packet4ui>(0)
```

<a id="sym-1793904"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1071 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pdiv(const Packet2l &,const Packet2l &)
```

Границы Ctags · строки 1071–1075

```
1073 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1074 Возвращает pset1<Packet2l>(0LL)
```

<a id="sym-1793905"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1076 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pdiv(const Packet2ul &,const Packet2ul &)
```

Границы Ctags · строки 1076–1080

```
1078 Вызывает eigen_assert(false && "packet integer division are not supported by NEON")
1079 Возвращает pset1<Packet2ul>(0ULL)
```

<a id="sym-1793906"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1084 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmadd(const Packet4f & a,const Packet4f & b,const Packet4f & c)
```

Возвращает результат vfmaq_f32 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1085

```
1085 Возвращает vfmaq_f32(c,a,b)
```

<a id="sym-1793907"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1086 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pmadd(const Packet2f & a,const Packet2f & b,const Packet2f & c)
```

Возвращает результат vfma_f32 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1086–1087

```
1087 Возвращает vfma_f32(c,a,b)
```

<a id="sym-1793908"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1089 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmadd(const Packet4f & a,const Packet4f & b,const Packet4f & c)
```

Возвращает результат vmlaq_f32 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1089–1092

```
1091 Возвращает vmlaq_f32(c,a,b)
```

<a id="sym-1793909"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1093 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pmadd(const Packet2f & a,const Packet2f & b,const Packet2f & c)
```

Возвращает результат vmla_f32 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1096

```
1095 Возвращает vmla_f32(c,a,b)
```

<a id="sym-1793910"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1100 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pmadd(const Packet4c & a,const Packet4c & b,const Packet4c & c)
```

AST · строки 1100–1106

```
1102 Возвращает vget_lane_s32(vreinterpret_s32_s8(vmla_s8( vreinterpret_s8_s32(vdup_n_s32(c)), vreinterpret_s8_s32(vdup_n_s32(a)), vreinterpret_s8_s32(vdup_n_s32(b)))), 0)
```

<a id="sym-1793911"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1107 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pmadd(const Packet8c & a,const Packet8c & b,const Packet8c & c)
```

Возвращает результат vmla_s8 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1107–1108

```
1108 Возвращает vmla_s8(c,a,b)
```

<a id="sym-1793912"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1109 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pmadd(const Packet16c & a,const Packet16c & b,const Packet16c & c)
```

Возвращает результат vmlaq_s8 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1109–1110

```
1110 Возвращает vmlaq_s8(c,a,b)
```

<a id="sym-1793913"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1111 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pmadd(const Packet4uc & a,const Packet4uc & b,const Packet4uc & c)
```

AST · строки 1111–1117

```
1113 Возвращает vget_lane_u32(vreinterpret_u32_u8(vmla_u8( vreinterpret_u8_u32(vdup_n_u32(c)), vreinterpret_u8_u32(vdup_n_u32(a)), vreinterpret_u8_u32(vdup_n_u32(b)))), 0)
```

<a id="sym-1793914"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1118 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pmadd(const Packet8uc & a,const Packet8uc & b,const Packet8uc & c)
```

Возвращает результат vmla_u8 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1118–1119

```
1119 Возвращает vmla_u8(c,a,b)
```

<a id="sym-1793915"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1120 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pmadd(const Packet16uc & a,const Packet16uc & b,const Packet16uc & c)
```

Возвращает результат vmlaq_u8 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1120–1121

```
1121 Возвращает vmlaq_u8(c,a,b)
```

<a id="sym-1793916"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1122 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pmadd(const Packet4s & a,const Packet4s & b,const Packet4s & c)
```

Возвращает результат vmla_s16 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1122–1123

```
1123 Возвращает vmla_s16(c,a,b)
```

<a id="sym-1793917"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1124 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pmadd(const Packet8s & a,const Packet8s & b,const Packet8s & c)
```

Возвращает результат vmlaq_s16 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1124–1125

```
1125 Возвращает vmlaq_s16(c,a,b)
```

<a id="sym-1793918"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1126 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pmadd(const Packet4us & a,const Packet4us & b,const Packet4us & c)
```

Возвращает результат vmla_u16 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1126–1127

```
1127 Возвращает vmla_u16(c,a,b)
```

<a id="sym-1793919"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1128 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pmadd(const Packet8us & a,const Packet8us & b,const Packet8us & c)
```

Возвращает результат vmlaq_u16 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1128–1129

```
1129 Возвращает vmlaq_u16(c,a,b)
```

<a id="sym-1793920"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1130 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pmadd(const Packet2i & a,const Packet2i & b,const Packet2i & c)
```

Возвращает результат vmla_s32 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1130–1131

```
1131 Возвращает vmla_s32(c,a,b)
```

<a id="sym-1793921"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1132 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmadd(const Packet4i & a,const Packet4i & b,const Packet4i & c)
```

Возвращает результат vmlaq_s32 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1133

```
1133 Возвращает vmlaq_s32(c,a,b)
```

<a id="sym-1793922"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1134 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pmadd(const Packet2ui & a,const Packet2ui & b,const Packet2ui & c)
```

Возвращает результат vmla_u32 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1134–1135

```
1135 Возвращает vmla_u32(c,a,b)
```

<a id="sym-1793923"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1136 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pmadd(const Packet4ui & a,const Packet4ui & b,const Packet4ui & c)
```

Возвращает результат vmlaq_u32 с аргументами c,a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1136–1137

```
1137 Возвращает vmlaq_u32(c,a,b)
```

<a id="sym-1793924"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1139 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pabsdiff(const Packet2f & a,const Packet2f & b)
```

Возвращает результат vabd_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1139–1140

```
1140 Возвращает vabd_f32(a,b)
```

<a id="sym-1793925"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1141 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pabsdiff(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vabdq_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1141–1142

```
1142 Возвращает vabdq_f32(a,b)
```

<a id="sym-1793926"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1143 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pabsdiff(const Packet4c & a,const Packet4c & b)
```

AST · строки 1143–1148

```
1145 Возвращает vget_lane_s32(vreinterpret_s32_s8(vabd_s8( vreinterpret_s8_s32(vdup_n_s32(a)), vreinterpret_s8_s32(vdup_n_s32(b)))), 0)
```

<a id="sym-1793927"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1149 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pabsdiff(const Packet8c & a,const Packet8c & b)
```

Возвращает результат vabd_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1149–1150

```
1150 Возвращает vabd_s8(a,b)
```

<a id="sym-1793928"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1151 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pabsdiff(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vabdq_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1151–1152

```
1152 Возвращает vabdq_s8(a,b)
```

<a id="sym-1793929"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1153 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pabsdiff(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 1153–1158

```
1155 Возвращает vget_lane_u32(vreinterpret_u32_u8(vabd_u8( vreinterpret_u8_u32(vdup_n_u32(a)), vreinterpret_u8_u32(vdup_n_u32(b)))), 0)
```

<a id="sym-1793930"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1159 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pabsdiff(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vabd_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1159–1160

```
1160 Возвращает vabd_u8(a,b)
```

<a id="sym-1793931"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1161 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pabsdiff(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vabdq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1161–1162

```
1162 Возвращает vabdq_u8(a,b)
```

<a id="sym-1793932"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1163 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pabsdiff(const Packet4s & a,const Packet4s & b)
```

Возвращает результат vabd_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1164

```
1164 Возвращает vabd_s16(a,b)
```

<a id="sym-1793933"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1165 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pabsdiff(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vabdq_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1165–1166

```
1166 Возвращает vabdq_s16(a,b)
```

<a id="sym-1793934"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1167 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pabsdiff(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vabd_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1167–1168

```
1168 Возвращает vabd_u16(a,b)
```

<a id="sym-1793935"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1169 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pabsdiff(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vabdq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1169–1170

```
1170 Возвращает vabdq_u16(a,b)
```

<a id="sym-1793936"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1171 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pabsdiff(const Packet2i & a,const Packet2i & b)
```

Возвращает результат vabd_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1171–1172

```
1172 Возвращает vabd_s32(a,b)
```

<a id="sym-1793937"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1173 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pabsdiff(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vabdq_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1173–1174

```
1174 Возвращает vabdq_s32(a,b)
```

<a id="sym-1793938"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1175 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pabsdiff(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vabd_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1175–1176

```
1176 Возвращает vabd_u32(a,b)
```

<a id="sym-1793939"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1177 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pabsdiff(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vabdq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1177–1178

```
1178 Возвращает vabdq_u32(a,b)
```

<a id="sym-1793940"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1180 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pmin(const Packet2f & a,const Packet2f & b)
```

Возвращает результат vmin_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1180–1180

```
1180 Возвращает vmin_f32(a,b)
```

<a id="sym-1793941"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1181 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmin(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vminq_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1181–1181

```
1181 Возвращает vminq_f32(a,b)
```

<a id="sym-1793942"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1185 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmin(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vminnmq_f32 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1185–1185

```
1185 Возвращает vminnmq_f32(a, b)
```

<a id="sym-1793943"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1186 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pmin(const Packet2f & a,const Packet2f & b)
```

Возвращает результат vminnm_f32 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1186–1186

```
1186 Возвращает vminnm_f32(a, b)
```

<a id="sym-1793944"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1189 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmin(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 1189–1189

```
1189 Возвращает pmin<Packet4f>(a, b)
```

<a id="sym-1793945"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1191 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pmin(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 1191–1191

```
1191 Возвращает pmin<Packet2f>(a, b)
```

<a id="sym-1793946"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1193 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pmin(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 1193–1198

```
1195 Возвращает vget_lane_s32(vreinterpret_s32_s8(vmin_s8( vreinterpret_s8_s32(vdup_n_s32(a)), vreinterpret_s8_s32(vdup_n_s32(b)))), 0)
```

<a id="sym-1793947"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1199 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pmin(const Packet8c & a,const Packet8c & b)
```

Возвращает результат vmin_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1199–1199

```
1199 Возвращает vmin_s8(a,b)
```

<a id="sym-1793948"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1200 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pmin(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vminq_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1200–1200

```
1200 Возвращает vminq_s8(a,b)
```

<a id="sym-1793949"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1201 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pmin(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 1201–1206

```
1203 Возвращает vget_lane_u32(vreinterpret_u32_u8(vmin_u8( vreinterpret_u8_u32(vdup_n_u32(a)), vreinterpret_u8_u32(vdup_n_u32(b)))), 0)
```

<a id="sym-1793950"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1207 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pmin(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vmin_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1207–1207

```
1207 Возвращает vmin_u8(a,b)
```

<a id="sym-1793951"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1208 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pmin(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vminq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1208–1208

```
1208 Возвращает vminq_u8(a,b)
```

<a id="sym-1793952"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1209 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pmin(const Packet4s & a,const Packet4s & b)
```

Возвращает результат vmin_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1209–1209

```
1209 Возвращает vmin_s16(a,b)
```

<a id="sym-1793953"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1210 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pmin(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vminq_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1210–1210

```
1210 Возвращает vminq_s16(a,b)
```

<a id="sym-1793954"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1211 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pmin(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vmin_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1211–1211

```
1211 Возвращает vmin_u16(a,b)
```

<a id="sym-1793955"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1212 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pmin(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vminq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1212–1212

```
1212 Возвращает vminq_u16(a,b)
```

<a id="sym-1793956"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1213 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pmin(const Packet2i & a,const Packet2i & b)
```

Возвращает результат vmin_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1213–1213

```
1213 Возвращает vmin_s32(a,b)
```

<a id="sym-1793957"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1214 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmin(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vminq_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1214–1214

```
1214 Возвращает vminq_s32(a,b)
```

<a id="sym-1793958"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1215 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pmin(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vmin_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1215–1215

```
1215 Возвращает vmin_u32(a,b)
```

<a id="sym-1793959"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1216 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pmin(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vminq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1216–1216

```
1216 Возвращает vminq_u32(a,b)
```

<a id="sym-1793960"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1217 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pmin(const Packet2l & a,const Packet2l & b)
```

Границы Ctags · строки 1217–1221

```
1218 Возвращает vcombine_s64( vdup_n_s64((std::min)(vgetq_lane_s64(a, 0), vgetq_lane_s64(b, 0))), vdup_n_s64((std::min)(vgetq_lane_s64(a, 1), vgetq_lane_s64(b, 1))))
```

<a id="sym-1793961"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1222 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pmin(const Packet2ul & a,const Packet2ul & b)
```

Границы Ctags · строки 1222–1226

```
1223 Возвращает vcombine_u64( vdup_n_u64((std::min)(vgetq_lane_u64(a, 0), vgetq_lane_u64(b, 0))), vdup_n_u64((std::min)(vgetq_lane_u64(a, 1), vgetq_lane_u64(b, 1))))
```

<a id="sym-1793962"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1228 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pmax(const Packet2f & a,const Packet2f & b)
```

Возвращает результат vmax_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1228–1228

```
1228 Возвращает vmax_f32(a,b)
```

<a id="sym-1793963"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1229 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmax(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vmaxq_f32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1229–1229

```
1229 Возвращает vmaxq_f32(a,b)
```

<a id="sym-1793964"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1233 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmax(const Packet4f & a,const Packet4f & b)
```

Возвращает результат vmaxnmq_f32 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1233–1233

```
1233 Возвращает vmaxnmq_f32(a, b)
```

<a id="sym-1793965"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1234 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pmax(const Packet2f & a,const Packet2f & b)
```

Возвращает результат vmaxnm_f32 с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1234–1234

```
1234 Возвращает vmaxnm_f32(a, b)
```

<a id="sym-1793966"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1237 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pmax(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 1237–1237

```
1237 Возвращает pmax<Packet4f>(a, b)
```

<a id="sym-1793967"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1239 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pmax(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 1239–1239

```
1239 Возвращает pmax<Packet2f>(a, b)
```

<a id="sym-1793968"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1241 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pmax(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 1241–1246

```
1243 Возвращает vget_lane_s32(vreinterpret_s32_s8(vmax_s8( vreinterpret_s8_s32(vdup_n_s32(a)), vreinterpret_s8_s32(vdup_n_s32(b)))), 0)
```

<a id="sym-1793969"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1247 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pmax(const Packet8c & a,const Packet8c & b)
```

Возвращает результат vmax_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1247–1247

```
1247 Возвращает vmax_s8(a,b)
```

<a id="sym-1793970"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1248 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pmax(const Packet16c & a,const Packet16c & b)
```

Возвращает результат vmaxq_s8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1248–1248

```
1248 Возвращает vmaxq_s8(a,b)
```

<a id="sym-1793971"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1249 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pmax(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 1249–1254

```
1251 Возвращает vget_lane_u32(vreinterpret_u32_u8(vmax_u8( vreinterpret_u8_u32(vdup_n_u32(a)), vreinterpret_u8_u32(vdup_n_u32(b)))), 0)
```

<a id="sym-1793972"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1255 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pmax(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vmax_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1255–1255

```
1255 Возвращает vmax_u8(a,b)
```

<a id="sym-1793973"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1256 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pmax(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vmaxq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1256–1256

```
1256 Возвращает vmaxq_u8(a,b)
```

<a id="sym-1793974"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1257 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pmax(const Packet4s & a,const Packet4s & b)
```

Возвращает результат vmax_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1257–1257

```
1257 Возвращает vmax_s16(a,b)
```

<a id="sym-1793975"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1258 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pmax(const Packet8s & a,const Packet8s & b)
```

Возвращает результат vmaxq_s16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1258–1258

```
1258 Возвращает vmaxq_s16(a,b)
```

<a id="sym-1793976"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1259 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pmax(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vmax_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1259–1259

```
1259 Возвращает vmax_u16(a,b)
```

<a id="sym-1793977"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1260 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pmax(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vmaxq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1260–1260

```
1260 Возвращает vmaxq_u16(a,b)
```

<a id="sym-1793978"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1261 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pmax(const Packet2i & a,const Packet2i & b)
```

Возвращает результат vmax_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1261–1261

```
1261 Возвращает vmax_s32(a,b)
```

<a id="sym-1793979"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1262 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pmax(const Packet4i & a,const Packet4i & b)
```

Возвращает результат vmaxq_s32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1262–1262

```
1262 Возвращает vmaxq_s32(a,b)
```

<a id="sym-1793980"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1263 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pmax(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vmax_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1263–1263

```
1263 Возвращает vmax_u32(a,b)
```

<a id="sym-1793981"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1264 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pmax(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vmaxq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1264–1264

```
1264 Возвращает vmaxq_u32(a,b)
```

<a id="sym-1793982"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1265 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pmax(const Packet2l & a,const Packet2l & b)
```

Границы Ctags · строки 1265–1269

```
1266 Возвращает vcombine_s64( vdup_n_s64((std::max)(vgetq_lane_s64(a, 0), vgetq_lane_s64(b, 0))), vdup_n_s64((std::max)(vgetq_lane_s64(a, 1), vgetq_lane_s64(b, 1))))
```

<a id="sym-1793983"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1270 · function

```
EIGEN_STRONG_INLINE Packet2ul Eigen::internal::pmax(const Packet2ul & a,const Packet2ul & b)
```

Границы Ctags · строки 1270–1274

```
1271 Возвращает vcombine_u64( vdup_n_u64((std::max)(vgetq_lane_u64(a, 0), vgetq_lane_u64(b, 0))), vdup_n_u64((std::max)(vgetq_lane_u64(a, 1), vgetq_lane_u64(b, 1))))
```

<a id="sym-1793984"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1276 · function

```
EIGEN_STRONG_INLINE Packet2f Eigen::internal::pcmp_le(const Packet2f & a,const Packet2f & b)
```

Границы Ctags · строки 1276–1277

```
1277 Возвращает vreinterpret_f32_u32(vcle_f32(a,b))
```

<a id="sym-1793985"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1278 · function

```
EIGEN_STRONG_INLINE Packet4f Eigen::internal::pcmp_le(const Packet4f & a,const Packet4f & b)
```

Границы Ctags · строки 1278–1279

```
1279 Возвращает vreinterpretq_f32_u32(vcleq_f32(a,b))
```

<a id="sym-1793986"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1280 · function

```
EIGEN_STRONG_INLINE Packet4c Eigen::internal::pcmp_le(const Packet4c & a,const Packet4c & b)
```

Границы Ctags · строки 1280–1285

```
1282 Возвращает vget_lane_s32(vreinterpret_s32_u8(vcle_s8( vreinterpret_s8_s32(vdup_n_s32(a)), vreinterpret_s8_s32(vdup_n_s32(b)))), 0)
```

<a id="sym-1793987"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1286 · function

```
EIGEN_STRONG_INLINE Packet8c Eigen::internal::pcmp_le(const Packet8c & a,const Packet8c & b)
```

Границы Ctags · строки 1286–1287

```
1287 Возвращает vreinterpret_s8_u8(vcle_s8(a,b))
```

<a id="sym-1793988"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1288 · function

```
EIGEN_STRONG_INLINE Packet16c Eigen::internal::pcmp_le(const Packet16c & a,const Packet16c & b)
```

Границы Ctags · строки 1288–1289

```
1289 Возвращает vreinterpretq_s8_u8(vcleq_s8(a,b))
```

<a id="sym-1793989"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1290 · function

```
EIGEN_STRONG_INLINE Packet4uc Eigen::internal::pcmp_le(const Packet4uc & a,const Packet4uc & b)
```

Границы Ctags · строки 1290–1295

```
1292 Возвращает vget_lane_u32(vreinterpret_u32_u8(vcle_u8( vreinterpret_u8_u32(vdup_n_u32(a)), vreinterpret_u8_u32(vdup_n_u32(b)))), 0)
```

<a id="sym-1793990"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1296 · function

```
EIGEN_STRONG_INLINE Packet8uc Eigen::internal::pcmp_le(const Packet8uc & a,const Packet8uc & b)
```

Возвращает результат vcle_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1296–1297

```
1297 Возвращает vcle_u8(a,b)
```

<a id="sym-1793991"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1298 · function

```
EIGEN_STRONG_INLINE Packet16uc Eigen::internal::pcmp_le(const Packet16uc & a,const Packet16uc & b)
```

Возвращает результат vcleq_u8 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1298–1299

```
1299 Возвращает vcleq_u8(a,b)
```

<a id="sym-1793992"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1300 · function

```
EIGEN_STRONG_INLINE Packet4s Eigen::internal::pcmp_le(const Packet4s & a,const Packet4s & b)
```

Границы Ctags · строки 1300–1301

```
1301 Возвращает vreinterpret_s16_u16(vcle_s16(a,b))
```

<a id="sym-1793993"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1302 · function

```
EIGEN_STRONG_INLINE Packet8s Eigen::internal::pcmp_le(const Packet8s & a,const Packet8s & b)
```

Границы Ctags · строки 1302–1303

```
1303 Возвращает vreinterpretq_s16_u16(vcleq_s16(a,b))
```

<a id="sym-1793994"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1304 · function

```
EIGEN_STRONG_INLINE Packet4us Eigen::internal::pcmp_le(const Packet4us & a,const Packet4us & b)
```

Возвращает результат vcle_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1304–1305

```
1305 Возвращает vcle_u16(a,b)
```

<a id="sym-1793995"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1306 · function

```
EIGEN_STRONG_INLINE Packet8us Eigen::internal::pcmp_le(const Packet8us & a,const Packet8us & b)
```

Возвращает результат vcleq_u16 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1306–1307

```
1307 Возвращает vcleq_u16(a,b)
```

<a id="sym-1793996"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1308 · function

```
EIGEN_STRONG_INLINE Packet2i Eigen::internal::pcmp_le(const Packet2i & a,const Packet2i & b)
```

Границы Ctags · строки 1308–1309

```
1309 Возвращает vreinterpret_s32_u32(vcle_s32(a,b))
```

<a id="sym-1793997"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1310 · function

```
EIGEN_STRONG_INLINE Packet4i Eigen::internal::pcmp_le(const Packet4i & a,const Packet4i & b)
```

Границы Ctags · строки 1310–1311

```
1311 Возвращает vreinterpretq_s32_u32(vcleq_s32(a,b))
```

<a id="sym-1793998"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1312 · function

```
EIGEN_STRONG_INLINE Packet2ui Eigen::internal::pcmp_le(const Packet2ui & a,const Packet2ui & b)
```

Возвращает результат vcle_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1312–1313

```
1313 Возвращает vcle_u32(a,b)
```

<a id="sym-1793999"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1314 · function

```
EIGEN_STRONG_INLINE Packet4ui Eigen::internal::pcmp_le(const Packet4ui & a,const Packet4ui & b)
```

Возвращает результат vcleq_u32 с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1314–1315

```
1315 Возвращает vcleq_u32(a,b)
```

<a id="sym-1794000"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/arch/NEON/PacketMath.h, строка 1316 · function

```
EIGEN_STRONG_INLINE Packet2l Eigen::internal::pcmp_le(const Packet2l & a,const Packet2l & b)
```

Границы Ctags · строки 1316–1325

```
1318 Ветка препроцессора — #if EIGEN_ARCH_ARM64
1319   Возвращает vreinterpretq_s64_u64(vcleq_s64(a,b))
1320   Ветка препроцессора — #else
1321     Возвращает vcombine_s64( vdup_n_s64(vgetq_lane_s64(a, 0) <= vgetq_lane_s64(b, 0) ? numext::int64_t(-1) : 0), vdup_n_s64(vgetq_lane_s64(a, 1) <= vgetq_lane_s64(b, 1) ? numext::int64_t(-1) : 0))
```

