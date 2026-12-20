# Записи 1686001–1687000

[По модулям](README.md) · [Предыдущий том](symbols-1686.md) · [Следующий том](symbols-1688.md)

<a id="sym-1686001"></a>

## boost::math::ccmath::ilogbf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ilogb.hpp, строка 46 · function

```
int boost::math::ccmath::ilogbf(float arg)
```

Возвращает результат boost::math::ccmath::ilogb с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает boost::math::ccmath::ilogb(arg)
```

<a id="sym-1686002"></a>

## boost::math::ccmath::ilogbl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ilogb.hpp, строка 52 · function

```
int boost::math::ccmath::ilogbl(long double arg)
```

Возвращает результат boost::math::ccmath::ilogb с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает boost::math::ccmath::ilogb(arg)
```

<a id="sym-1686003"></a>

## boost::math::ccmath::isfinite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/isfinite.hpp, строка 21 · function

```
bool boost::math::ccmath::isfinite(T x)
```

AST · строки 21–49

```
23 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
27   Если (std::is_integral_v<T>)
29     Возвращает !boost::math::ccmath::isinf(static_cast<double>(x)) && !boost::math::ccmath::isnan(static_cast<double>(x))
31   Иначе
33     Возвращает !boost::math::ccmath::isinf(x) && !boost::math::ccmath::isnan(x)
36 Иначе
38   Объявляет — using std::isfinite;
40   Если (!std::is_integral_v<T>)
42     Возвращает isfinite(x)
44   Иначе
46     Возвращает isfinite(static_cast<double>(x))
```

<a id="sym-1686004"></a>

## boost::math::ccmath::isgreater

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/isgreater.hpp, строка 20 · function

```
bool boost::math::ccmath::isgreater(T1 x,T2 y)
```

AST · строки 20–38

```
22 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
24   Если (boost::math::ccmath::isnan(x) || boost::math::ccmath::isnan(y))
26     Возвращает false
28   Иначе
30     Возвращает x > y
33 Иначе
35   Объявляет — using std::isgreater;
36   Возвращает isgreater(x, y)
```

<a id="sym-1686005"></a>

## boost::math::ccmath::isgreaterequal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/isgreaterequal.hpp, строка 20 · function

```
bool boost::math::ccmath::isgreaterequal(T1 x,T2 y)
```

AST · строки 20–38

```
22 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
24   Если (boost::math::ccmath::isnan(x) || boost::math::ccmath::isnan(y))
26     Возвращает false
28   Иначе
30     Возвращает x >= y
33 Иначе
35   Объявляет — using std::isgreaterequal;
36   Возвращает isgreaterequal(x, y)
```

<a id="sym-1686006"></a>

## boost::math::ccmath::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/isinf.hpp, строка 19 · function

```
bool isinf boost::math::ccmath::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(T x)
```

AST с фрагментами · строки 19–57

```
21 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
23   Если (std::numeric_limits<T>::is_signed)
25     Ветка препроцессора — #if defined(__clang_major__) && __clang_major__ >= 6
26       Операция — # pragma clang diagnostic push
27       Операция — # pragma clang diagnostic ignored "-Wtautological-constant-compare"
28       Ветка препроцессора — # if defined(__has_warning)
29         Ветка препроцессора — # if __has_warning("-Wnan-infinity-disabled")
30           Операция — # pragma clang diagnostic ignored "-Wnan-infinity-disabled"
34     Возвращает x == std::numeric_limits<T>::infinity() || -x == std::numeric_limits<T>::infinity()
35     Ветка препроцессора — #if defined(__clang_major__) && __clang_major__ >= 6
36       Операция — #pragma clang diagnostic pop
39   Иначе
41     Возвращает x == std::numeric_limits<T>::infinity()
44 Иначе
46   Объявляет — using boost::math::isinf;
48   Если (!std::is_integral_v<T>)
50     Возвращает (isinf)(x)
52   Иначе
54     Возвращает (isinf)(static_cast<double>(x))
```

<a id="sym-1686007"></a>

## boost::math::ccmath::isless

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/isless.hpp, строка 20 · function

```
bool boost::math::ccmath::isless(T1 x,T2 y)
```

AST · строки 20–38

```
22 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
24   Если (boost::math::ccmath::isnan(x) || boost::math::ccmath::isnan(y))
26     Возвращает false
28   Иначе
30     Возвращает x < y
33 Иначе
35   Объявляет — using std::isless;
36   Возвращает isless(x, y)
```

<a id="sym-1686008"></a>

## boost::math::ccmath::islessequal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/islessequal.hpp, строка 20 · function

```
bool boost::math::ccmath::islessequal(T1 x,T2 y)
```

AST · строки 20–38

```
22 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
24   Если (boost::math::ccmath::isnan(x) || boost::math::ccmath::isnan(y))
26     Возвращает false
28   Иначе
30     Возвращает x <= y
33 Иначе
35   Объявляет — using std::islessequal;
36   Возвращает islessequal(x, y)
```

<a id="sym-1686009"></a>

## boost::math::ccmath::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/isnan.hpp, строка 19 · function

```
bool isnan boost::math::ccmath::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(T x)
```

AST · строки 19–38

```
21 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
23   Возвращает x != x
25 Иначе
27   Объявляет — using boost::math::isnan;
29   Если (!std::is_integral_v<T>)
31     Возвращает (isnan)(x)
33   Иначе
35     Возвращает (isnan)(static_cast<double>(x))
```

<a id="sym-1686010"></a>

## boost::math::ccmath::isnormal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/isnormal.hpp, строка 22 · function

```
bool boost::math::ccmath::isnormal(T x)
```

AST · строки 22–44

```
24 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
26   Возвращает x == T(0) ? false : boost::math::ccmath::isinf(x) ? false : boost::math::ccmath::isnan(x) ? false : boost::math::ccmath::abs(x) < (std::numeric_limits<T>::min)() ? false : true
31 Иначе
33   Объявляет — using std::isnormal;
35   Если (!std::is_integral_v<T>)
37     Возвращает isnormal(x)
39   Иначе
41     Возвращает isnormal(static_cast<double>(x))
```

<a id="sym-1686011"></a>

## boost::math::ccmath::isunordered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/isunordered.hpp, строка 20 · function

```
bool boost::math::ccmath::isunordered(const T x,const T y)
```

AST · строки 20–31

```
22 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
24   Возвращает boost::math::ccmath::isnan(x) || boost::math::ccmath::isnan(y)
26 Иначе
28   Объявляет — using std::isunordered;
29   Возвращает isunordered(x, y)
```

<a id="sym-1686012"></a>

## boost::math::ccmath::detail::ldexp_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ldexp.hpp, строка 26 · function

```
Real boost::math::ccmath::detail::ldexp_impl(Real arg,int exp)
```

AST · строки 26–40

```
28 Цикл с условием — while(exp > 0)
30   Обновляет arg операцией *= с 2
31   Операция — --exp
33 Цикл с условием — while(exp < 0)
35   Обновляет arg операцией /= с 2
36   Операция — ++exp
39 Возвращает arg
```

<a id="sym-1686013"></a>

## boost::math::ccmath::ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ldexp.hpp, строка 45 · function

```
Real boost::math::ccmath::ldexp(Real arg,int exp)
```

AST · строки 45–59

```
47 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
49   Возвращает boost::math::ccmath::abs(arg) == Real(0) ? arg : (boost::math::ccmath::isinf)(arg) ? arg : (boost::math::ccmath::isnan)(arg) ? arg : boost::math::ccmath::detail::ldexp_impl(arg, exp)
54 Иначе
56   Объявляет — using std::ldexp;
57   Возвращает ldexp(arg, exp)
```

<a id="sym-1686014"></a>

## boost::math::ccmath::ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ldexp.hpp, строка 62 · function

```
double boost::math::ccmath::ldexp(Z arg,int exp)
```

AST · строки 62–65

```
64 Возвращает boost::math::ccmath::ldexp(static_cast<double>(arg), exp)
```

<a id="sym-1686015"></a>

## boost::math::ccmath::ldexpf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ldexp.hpp, строка 67 · function

```
float boost::math::ccmath::ldexpf(float arg,int exp)
```

Возвращает результат boost::math::ccmath::ldexp с аргументами arg, exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает boost::math::ccmath::ldexp(arg, exp)
```

<a id="sym-1686016"></a>

## boost::math::ccmath::ldexpl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/ldexp.hpp, строка 73 · function

```
long double boost::math::ccmath::ldexpl(long double arg,int exp)
```

Возвращает результат boost::math::ccmath::ldexp с аргументами arg, exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает boost::math::ccmath::ldexp(arg, exp)
```

<a id="sym-1686017"></a>

## boost::math::ccmath::detail::logb_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/logb.hpp, строка 29 · function

```
T boost::math::ccmath::detail::logb_impl(T arg)
```

AST · строки 29–35

```
31 Объявляет — int exp = 0;
32 Вызывает boost::math::ccmath::frexp(arg, &exp)
34 Возвращает static_cast<T>(exp - 1)
```

<a id="sym-1686018"></a>

## boost::math::ccmath::logb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/logb.hpp, строка 40 · function

```
Real boost::math::ccmath::logb(Real arg)
```

AST · строки 40–64

```
42 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
44   Если (boost::math::ccmath::abs(arg) == Real(0))
46     Возвращает -std::numeric_limits<Real>::infinity()
48   Иначе
48     Если (boost::math::ccmath::isinf(arg))
50       Возвращает std::numeric_limits<Real>::infinity()
52     Иначе
52       Если (boost::math::ccmath::isnan(arg))
54         Возвращает arg
57   Возвращает boost::math::ccmath::detail::logb_impl(arg)
59 Иначе
61   Объявляет — using std::logb;
62   Возвращает logb(arg)
```

<a id="sym-1686019"></a>

## boost::math::ccmath::logb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/logb.hpp, строка 67 · function

```
double boost::math::ccmath::logb(Z arg)
```

AST · строки 67–70

```
69 Возвращает boost::math::ccmath::logb(static_cast<double>(arg))
```

<a id="sym-1686020"></a>

## boost::math::ccmath::logbf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/logb.hpp, строка 72 · function

```
float boost::math::ccmath::logbf(float arg)
```

Возвращает результат boost::math::ccmath::logb с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает boost::math::ccmath::logb(arg)
```

<a id="sym-1686021"></a>

## boost::math::ccmath::logbl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/logb.hpp, строка 78 · function

```
long double boost::math::ccmath::logbl(long double arg)
```

Возвращает результат boost::math::ccmath::logb с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает boost::math::ccmath::logb(arg)
```

<a id="sym-1686022"></a>

## boost::math::ccmath::detail::modf_error_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/modf.hpp, строка 25 · function

```
Real boost::math::ccmath::detail::modf_error_impl(Real x,Real * iptr)
```

AST · строки 25–30

```
27 Записывает в *iptr значение x
28 Возвращает boost::math::ccmath::abs(x) == Real(0) ? x : x > Real(0) ? Real(0) : -Real(0)
```

<a id="sym-1686023"></a>

## boost::math::ccmath::detail::modf_nan_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/modf.hpp, строка 33 · function

```
Real boost::math::ccmath::detail::modf_nan_impl(Real x,Real * iptr)
```

AST · строки 33–37

```
35 Записывает в *iptr значение x
36 Возвращает x
```

<a id="sym-1686024"></a>

## boost::math::ccmath::detail::modf_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/modf.hpp, строка 40 · function

```
Real boost::math::ccmath::detail::modf_impl(Real x,Real * iptr)
```

AST · строки 40–44

```
42 Записывает в *iptr значение boost::math::ccmath::trunc(x)
43 Возвращает (x - *iptr)
```

<a id="sym-1686025"></a>

## boost::math::ccmath::modf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/modf.hpp, строка 49 · function

```
Real boost::math::ccmath::modf(Real x,Real * iptr)
```

AST · строки 49–63

```
51 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
53   Возвращает boost::math::ccmath::abs(x) == Real(0) ? detail::modf_error_impl(x, iptr) : boost::math::ccmath::isinf(x) ? detail::modf_error_impl(x, iptr) : boost::math::ccmath::isnan(x) ? detail::modf_nan_impl(x, iptr) : boost::math::ccmath::detail::modf_impl(x, iptr)
58 Иначе
60   Объявляет — using std::modf;
61   Возвращает modf(x, iptr)
```

<a id="sym-1686026"></a>

## boost::math::ccmath::modff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/modf.hpp, строка 65 · function

```
float boost::math::ccmath::modff(float x,float * iptr)
```

Возвращает результат boost::math::ccmath::modf с аргументами x, iptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает boost::math::ccmath::modf(x, iptr)
```

<a id="sym-1686027"></a>

## boost::math::ccmath::modfl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/modf.hpp, строка 71 · function

```
long double boost::math::ccmath::modfl(long double x,long double * iptr)
```

Возвращает результат boost::math::ccmath::modf с аргументами x, iptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает boost::math::ccmath::modf(x, iptr)
```

<a id="sym-1686028"></a>

## boost::math::ccmath::detail::float_prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 41 · prototype

```
result_type boost::math::ccmath::detail::float_prior(const T & val)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686043)

Комментарий исходника

```
Forward Declarations
```

<a id="sym-1686029"></a>

## boost::math::ccmath::detail::float_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 44 · prototype

```
result_type boost::math::ccmath::detail::float_next(const T & val)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686040)

<a id="sym-1686030"></a>

## boost::math::ccmath::detail::normalize_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 72 · function

```
T boost::math::ccmath::detail::normalize_value(const T & val,const std::false_type &)
```

AST · строки 72–72

```
72 Возвращает val
```

<a id="sym-1686031"></a>

## boost::math::ccmath::detail::normalize_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 74 · function

```
T boost::math::ccmath::detail::normalize_value(const T & val,const std::true_type &)
```

AST · строки 74–83

```
76 Операция — static_assert(std::numeric_limits<T>::is_specialized, "Type T must be specialized.");
77 Операция — static_assert(std::numeric_limits<T>::radix != 2, "Type T must be specialized.");
79 Объявляет — std::intmax_t shift = static_cast<std::intmax_t>(std::numeric_limits<T>::digits) - static_cast<std::intmax_t>(boost::math::ccmath::ilogb(val)) - 1;
80 Объявляет — T result = boost::math::ccmath::scalbn(val, shift);
81 Записывает в result значение boost::math::ccmath::round(result)
82 Возвращает boost::math::ccmath::scalbn(result, -shift)
```

<a id="sym-1686032"></a>

## boost::math::ccmath::detail::get_smallest_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 86 · function

```
T boost::math::ccmath::detail::get_smallest_value(const std::true_type &)
```

AST · строки 86–95

```
93 Объявляет — constexpr T m = std::numeric_limits<T>::denorm_min();
94 Возвращает ((tools::min_value<T>() / 2) == 0) ? tools::min_value<T>() : m
```

<a id="sym-1686033"></a>

## boost::math::ccmath::detail::get_smallest_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 98 · function

```
T boost::math::ccmath::detail::get_smallest_value(const std::false_type &)
```

AST · строки 98–101

```
100 Возвращает tools::min_value<T>()
```

<a id="sym-1686034"></a>

## boost::math::ccmath::detail::get_smallest_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 104 · function

```
T boost::math::ccmath::detail::get_smallest_value()
```

AST · строки 104–107

```
106 Возвращает get_smallest_value<T>(std::integral_constant<bool, std::numeric_limits<T>::is_specialized>())
```

<a id="sym-1686035"></a>

## boost::math::ccmath::detail::calc_min_shifted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 110 · function

```
T boost::math::ccmath::detail::calc_min_shifted(const std::true_type &)
```

AST · строки 110–113

```
112 Возвращает boost::math::ccmath::ldexp(tools::min_value<T>(), tools::digits<T>() + 1)
```

<a id="sym-1686036"></a>

## boost::math::ccmath::detail::calc_min_shifted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 116 · function

```
T boost::math::ccmath::detail::calc_min_shifted(const std::false_type &)
```

AST · строки 116–122

```
118 Операция — static_assert(std::numeric_limits<T>::is_specialized, "Type T must be specialized.");
119 Операция — static_assert(std::numeric_limits<T>::radix != 2, "Type T must be specialized.");
121 Возвращает boost::math::ccmath::scalbn(tools::min_value<T>(), std::numeric_limits<T>::digits + 1)
```

<a id="sym-1686037"></a>

## boost::math::ccmath::detail::get_min_shift_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 125 · function

```
T boost::math::ccmath::detail::get_min_shift_value()
```

AST · строки 125–129

```
127 Объявляет — const T val = calc_min_shifted<T>(std::integral_constant<bool, !std::numeric_limits<T>::is_specialized || std::numeric_limits<T>::radix == 2>());
128 Возвращает val
```

<a id="sym-1686038"></a>

## boost::math::ccmath::detail::float_next_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 147 · function

```
T boost::math::ccmath::detail::float_next_imp(const T & val,const std::true_type &)
```

AST · строки 147–195

```
149 Операция — using exponent_type = exponent_type_t<T>;
151 Объявляет — exponent_type expon {};
153 Объявляет — int fpclass = boost::math::ccmath::fpclassify(val);
155 Если (fpclass == FP_NAN)
157   Возвращает val
159 Иначе
159   Если (fpclass == FP_INFINITE)
161     Возвращает val
163   Иначе
163     Если (val <= -tools::max_value<T>())
165       Возвращает val
168 Если (val == 0)
170   Возвращает detail::get_smallest_value<T>()
173 Если ((fpclass != FP_SUBNORMAL) && (fpclass != FP_ZERO) && (boost::math::ccmath::fabs(val) < detail::get_min_shift_value<T>()) && (val != -tools::min_value<T>()))
182   Возвращает boost::math::ccmath::ldexp(boost::math::ccmath::detail::float_next(static_cast<T>(boost::math::ccmath::ldexp(val, 2 * tools::digits<T>()))), -2 * tools::digits<T>())
185 Если (-0.5f == boost::math::ccmath::frexp(val, &expon))
187   Операция — --expon
189 Объявляет — T diff = boost::math::ccmath::ldexp(static_cast<T>(1), expon - tools::digits<T>());
190 Если (diff == 0)
192   Записывает в diff значение detail::get_smallest_value<T>()
194 Возвращает val + diff
```

<a id="sym-1686039"></a>

## boost::math::ccmath::detail::float_next_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 201 · function

```
T boost::math::ccmath::detail::float_next_imp(const T & val,const std::false_type &)
```

AST · строки 201–255

```
203 Операция — using exponent_type = exponent_type_t<T>;
205 Операция — static_assert(std::numeric_limits<T>::is_specialized, "Type T must be specialized.");
206 Операция — static_assert(std::numeric_limits<T>::radix != 2, "Type T must be specialized.");
208 Объявляет — exponent_type expon {};
210 Объявляет — int fpclass = boost::math::ccmath::fpclassify(val);
212 Если (fpclass == FP_NAN)
214   Возвращает val
216 Иначе
216   Если (fpclass == FP_INFINITE)
218     Возвращает val
220   Иначе
220     Если (val <= -tools::max_value<T>())
222       Возвращает val
225 Если (val == 0)
227   Возвращает detail::get_smallest_value<T>()
230 Если ((fpclass != FP_SUBNORMAL) && (fpclass != FP_ZERO) && (boost::math::ccmath::fabs(val) < detail::get_min_shift_value<T>()) && (val != -tools::min_value<T>()))
239   Возвращает boost::math::ccmath::scalbn(boost::math::ccmath::detail::float_next(static_cast<T>(boost::math::ccmath::scalbn(val, 2 * std::numeric_limits<T>::digits))), -2 * std::numeric_limits<T>::digits)
242 Записывает в expon значение 1 + boost::math::ccmath::ilogb(val)
243 Если (-1 == boost::math::ccmath::scalbn(val, -expon) * std::numeric_limits<T>::radix)
245   Операция — --expon
248 Объявляет — T diff = boost::math::ccmath::scalbn(static_cast<T>(1), expon - std::numeric_limits<T>::digits);
249 Если (diff == 0)
251   Записывает в diff значение detail::get_smallest_value<T>()
254 Возвращает val + diff
```

<a id="sym-1686040"></a>

## boost::math::ccmath::detail::float_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 258 · function

```
result_type boost::math::ccmath::detail::float_next(const T & val)
```

AST с фрагментами · строки 258–261

```
260 Возвращает detail::float_next_imp(detail::normalize_value(static_cast<result_type>(val), typename detail::has_hidden_guard_digits<result_type>::type()), std::integral_constant<bool, !std::numeric_limits<result_type>::is_specialized || (std::numeric_limits<result_type>::radix == 2)>())
```

<a id="sym-1686041"></a>

## boost::math::ccmath::detail::float_prior_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 264 · function

```
T boost::math::ccmath::detail::float_prior_imp(const T & val,const std::true_type &)
```

AST · строки 264–314

```
266 Операция — using exponent_type = exponent_type_t<T>;
268 Объявляет — exponent_type expon {};
270 Объявляет — int fpclass = boost::math::ccmath::fpclassify(val);
272 Если (fpclass == FP_NAN)
274   Возвращает val
276 Иначе
276   Если (fpclass == FP_INFINITE)
278     Возвращает val
280   Иначе
280     Если (val <= -tools::max_value<T>())
282       Возвращает val
285 Если (val == 0)
287   Возвращает -detail::get_smallest_value<T>()
290 Если ((fpclass != FP_SUBNORMAL) && (fpclass != FP_ZERO) && (boost::math::ccmath::fabs(val) < detail::get_min_shift_value<T>()) && (val != tools::min_value<T>()))
299   Возвращает boost::math::ccmath::ldexp(boost::math::ccmath::detail::float_prior(static_cast<T>(boost::math::ccmath::ldexp(val, 2 * tools::digits<T>()))), -2 * tools::digits<T>())
302 Если (T remain = boost::math::ccmath::frexp(val, &expon); remain == 0.5f)
304   Операция — --expon
307 Объявляет — T diff = boost::math::ccmath::ldexp(static_cast<T>(1), expon - tools::digits<T>());
308 Если (diff == 0)
310   Записывает в diff значение detail::get_smallest_value<T>()
313 Возвращает val - diff
```

<a id="sym-1686042"></a>

## boost::math::ccmath::detail::float_prior_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 320 · function

```
T boost::math::ccmath::detail::float_prior_imp(const T & val,const std::false_type &)
```

AST · строки 320–374

```
322 Операция — using exponent_type = exponent_type_t<T>;
324 Операция — static_assert(std::numeric_limits<T>::is_specialized, "Type T must be specialized.");
325 Операция — static_assert(std::numeric_limits<T>::radix != 2, "Type T must be specialized.");
327 Объявляет — exponent_type expon {};
329 Объявляет — int fpclass = boost::math::ccmath::fpclassify(val);
331 Если (fpclass == FP_NAN)
333   Возвращает val
335 Иначе
335   Если (fpclass == FP_INFINITE)
337     Возвращает val
339   Иначе
339     Если (val <= -tools::max_value<T>())
341       Возвращает val
344 Если (val == 0)
346   Возвращает -detail::get_smallest_value<T>()
349 Если ((fpclass != FP_SUBNORMAL) && (fpclass != FP_ZERO) && (boost::math::ccmath::fabs(val) < detail::get_min_shift_value<T>()) && (val != tools::min_value<T>()))
358   Возвращает boost::math::ccmath::scalbn(boost::math::ccmath::detail::float_prior(static_cast<T>(boost::math::ccmath::scalbn(val, 2 * std::numeric_limits<T>::digits))), -2 * std::numeric_limits<T>::digits)
361 Записывает в expon значение 1 + boost::math::ccmath::ilogb(val)
363 Если (T remain = boost::math::ccmath::scalbn(val, -expon); remain * std::numeric_limits<T>::radix == 1)
365   Операция — --expon
368 Объявляет — T diff = boost::math::ccmath::scalbn(static_cast<T>(1), expon - std::numeric_limits<T>::digits);
369 Если (diff == 0)
371   Записывает в diff значение detail::get_smallest_value<T>()
373 Возвращает val - diff
```

<a id="sym-1686043"></a>

## boost::math::ccmath::detail::float_prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 377 · function

```
result_type boost::math::ccmath::detail::float_prior(const T & val)
```

AST с фрагментами · строки 377–380

```
379 Возвращает detail::float_prior_imp(detail::normalize_value(static_cast<result_type>(val), typename detail::has_hidden_guard_digits<result_type>::type()), std::integral_constant<bool, !std::numeric_limits<result_type>::is_specialized || (std::numeric_limits<result_type>::radix == 2)>())
```

<a id="sym-1686044"></a>

## boost::math::ccmath::nextafter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 385 · function

```
result_type boost::math::ccmath::nextafter(const T & val,const U & direction)
```

AST · строки 385–416

```
387 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(val))
389   Если (boost::math::ccmath::isnan(val))
391     Возвращает val
393   Иначе
393     Если (boost::math::ccmath::isnan(direction))
395       Возвращает direction
397     Иначе
397       Если (val < direction)
399         Возвращает boost::math::ccmath::detail::float_next(val)
401       Иначе
401         Если (val == direction)
406           Возвращает direction
409   Возвращает boost::math::ccmath::detail::float_prior(val)
411 Иначе
413   Объявляет — using std::nextafter;
414   Возвращает nextafter(static_cast<result_type>(val), static_cast<result_type>(direction))
```

<a id="sym-1686045"></a>

## boost::math::ccmath::nextafterf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 418 · function

```
float boost::math::ccmath::nextafterf(float val,float direction)
```

Возвращает результат boost::math::ccmath::nextafter с аргументами val, direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает boost::math::ccmath::nextafter(val, direction)
```

<a id="sym-1686046"></a>

## boost::math::ccmath::nextafterl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 425 · function

```
long double boost::math::ccmath::nextafterl(long double val,long double direction)
```

Возвращает результат boost::math::ccmath::nextafter с аргументами val, direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает boost::math::ccmath::nextafter(val, direction)
```

<a id="sym-1686047"></a>

## boost::math::ccmath::nexttoward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 431 · function

```
return_type boost::math::ccmath::nexttoward(T val,long double direction)
```

AST · строки 431–442

```
433 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(val))
435   Возвращает static_cast<return_type>(boost::math::ccmath::nextafter(static_cast<result_type>(val), direction))
437 Иначе
439   Объявляет — using std::nexttoward;
440   Возвращает nexttoward(val, direction)
```

<a id="sym-1686048"></a>

## boost::math::ccmath::nexttowardf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 444 · function

```
float boost::math::ccmath::nexttowardf(float val,long double direction)
```

Возвращает результат boost::math::ccmath::nexttoward с аргументами val, direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает boost::math::ccmath::nexttoward(val, direction)
```

<a id="sym-1686049"></a>

## boost::math::ccmath::nexttowardl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/next.hpp, строка 449 · function

```
long double boost::math::ccmath::nexttowardl(long double val,long double direction)
```

Возвращает результат boost::math::ccmath::nexttoward с аргументами val, direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает boost::math::ccmath::nexttoward(val, direction)
```

<a id="sym-1686050"></a>

## boost::math::ccmath::detail::remainder_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/remainder.hpp, строка 28 · function

```
T boost::math::ccmath::detail::remainder_impl(const T x,const T y)
```

AST · строки 28–42

```
30 Объявляет — T n = 0;
32 Если (T fractional_part = boost::math::ccmath::modf((x / y), &n); fractional_part > static_cast<T>(1.0/2))
34   Операция — ++n
36 Иначе
36   Если (fractional_part < static_cast<T>(-1.0/2))
38     Операция — --n
41 Возвращает x - n*y
```

<a id="sym-1686051"></a>

## boost::math::ccmath::remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/remainder.hpp, строка 47 · function

```
Real boost::math::ccmath::remainder(Real x,Real y)
```

AST · строки 47–75

```
49 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
51   Если (boost::math::ccmath::isinf(x) && !boost::math::ccmath::isnan(y))
53     Возвращает std::numeric_limits<Real>::quiet_NaN()
55   Иначе
55     Если (boost::math::ccmath::abs(y) == static_cast<Real>(0) && !boost::math::ccmath::isnan(x))
57       Возвращает std::numeric_limits<Real>::quiet_NaN()
59     Иначе
59       Если (boost::math::ccmath::isnan(x))
61         Возвращает x
63       Иначе
63         Если (boost::math::ccmath::isnan(y))
65           Возвращает y
68   Возвращает boost::math::ccmath::detail::remainder_impl(x, y)
70 Иначе
72   Объявляет — using std::remainder;
73   Возвращает remainder(x, y)
```

<a id="sym-1686052"></a>

## boost::math::ccmath::remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/remainder.hpp, строка 78 · function

```
auto boost::math::ccmath::remainder(T1 x,T2 y)
```

AST · строки 78–90

```
80 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
82   Операция — using promoted_type = boost::math::tools::promote_args_t<T1, T2>;
83   Возвращает boost::math::ccmath::remainder(promoted_type(x), promoted_type(y))
85 Иначе
87   Объявляет — using std::remainder;
88   Возвращает remainder(x, y)
```

<a id="sym-1686053"></a>

## boost::math::ccmath::remainderf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/remainder.hpp, строка 92 · function

```
float boost::math::ccmath::remainderf(float x,float y)
```

Возвращает результат boost::math::ccmath::remainder с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает boost::math::ccmath::remainder(x, y)
```

<a id="sym-1686054"></a>

## boost::math::ccmath::remainderl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/remainder.hpp, строка 98 · function

```
long double boost::math::ccmath::remainderl(long double x,long double y)
```

Возвращает результат boost::math::ccmath::remainder с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает boost::math::ccmath::remainder(x, y)
```

<a id="sym-1686055"></a>

## boost::math::ccmath::detail::round_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 28 · function

```
T boost::math::ccmath::detail::round_impl(T arg)
```

AST · строки 28–46

```
30 Объявляет — T iptr = 0;
31 Объявляет — const T x = boost::math::ccmath::modf(arg, &iptr);
32 Объявляет — constexpr T half = T(1)/2;
34 Если (x >= half && iptr > 0)
36   Возвращает iptr + 1
38 Иначе
38   Если (boost::math::ccmath::abs(x) >= half && iptr < 0)
40     Возвращает iptr - 1
42   Иначе
44     Возвращает iptr
```

<a id="sym-1686056"></a>

## boost::math::ccmath::detail::int_round_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 49 · function

```
ReturnType boost::math::ccmath::detail::int_round_impl(T arg)
```

AST · строки 49–68

```
51 Объявляет — const T rounded_arg = round_impl(arg);
53 Если (rounded_arg > static_cast<T>((std::numeric_limits<ReturnType>::max)()))
55   Если (std::is_same_v<ReturnType, long long>)
57     Выбрасывает исключение — throw std::domain_error("Rounded value cannot be represented by a long long type without overflow");
59   Иначе
61     Выбрасывает исключение — throw std::domain_error("Rounded value cannot be represented by a long type without overflow");
64 Иначе
66   Возвращает static_cast<ReturnType>(rounded_arg)
```

<a id="sym-1686057"></a>

## boost::math::ccmath::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 73 · function

```
Real boost::math::ccmath::round(Real arg)
```

AST · строки 73–87

```
75 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
77   Возвращает boost::math::ccmath::abs(arg) == Real(0) ? arg : boost::math::ccmath::isinf(arg) ? arg : boost::math::ccmath::isnan(arg) ? arg : boost::math::ccmath::detail::round_impl(arg)
82 Иначе
84   Объявляет — using std::round;
85   Возвращает round(arg)
```

<a id="sym-1686058"></a>

## boost::math::ccmath::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 90 · function

```
double boost::math::ccmath::round(Z arg)
```

AST · строки 90–93

```
92 Возвращает boost::math::ccmath::round(static_cast<double>(arg))
```

<a id="sym-1686059"></a>

## boost::math::ccmath::roundf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 95 · function

```
float boost::math::ccmath::roundf(float arg)
```

Возвращает результат boost::math::ccmath::round с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает boost::math::ccmath::round(arg)
```

<a id="sym-1686060"></a>

## boost::math::ccmath::roundl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 101 · function

```
long double boost::math::ccmath::roundl(long double arg)
```

Возвращает результат boost::math::ccmath::round с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает boost::math::ccmath::round(arg)
```

<a id="sym-1686061"></a>

## boost::math::ccmath::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 108 · function

```
long boost::math::ccmath::lround(Real arg)
```

AST · строки 108–122

```
110 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
112   Возвращает boost::math::ccmath::abs(arg) == Real(0) ? 0l : boost::math::ccmath::isinf(arg) ? 0l : boost::math::ccmath::isnan(arg) ? 0l : boost::math::ccmath::detail::int_round_impl<long>(arg)
117 Иначе
119   Объявляет — using std::lround;
120   Возвращает lround(arg)
```

<a id="sym-1686062"></a>

## boost::math::ccmath::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 125 · function

```
long boost::math::ccmath::lround(Z arg)
```

AST · строки 125–128

```
127 Возвращает boost::math::ccmath::lround(static_cast<double>(arg))
```

<a id="sym-1686063"></a>

## boost::math::ccmath::lroundf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 130 · function

```
long boost::math::ccmath::lroundf(float arg)
```

Возвращает результат boost::math::ccmath::lround с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает boost::math::ccmath::lround(arg)
```

<a id="sym-1686064"></a>

## boost::math::ccmath::lroundl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 136 · function

```
long boost::math::ccmath::lroundl(long double arg)
```

Возвращает результат boost::math::ccmath::lround с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает boost::math::ccmath::lround(arg)
```

<a id="sym-1686065"></a>

## boost::math::ccmath::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 143 · function

```
long long boost::math::ccmath::llround(Real arg)
```

AST · строки 143–157

```
145 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
147   Возвращает boost::math::ccmath::abs(arg) == Real(0) ? 0ll : boost::math::ccmath::isinf(arg) ? 0ll : boost::math::ccmath::isnan(arg) ? 0ll : boost::math::ccmath::detail::int_round_impl<long long>(arg)
152 Иначе
154   Объявляет — using std::llround;
155   Возвращает llround(arg)
```

<a id="sym-1686066"></a>

## boost::math::ccmath::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 160 · function

```
long boost::math::ccmath::llround(Z arg)
```

AST · строки 160–163

```
162 Возвращает boost::math::ccmath::llround(static_cast<double>(arg))
```

<a id="sym-1686067"></a>

## boost::math::ccmath::llroundf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 165 · function

```
long long boost::math::ccmath::llroundf(float arg)
```

Возвращает результат boost::math::ccmath::llround с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает boost::math::ccmath::llround(arg)
```

<a id="sym-1686068"></a>

## boost::math::ccmath::llroundl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/round.hpp, строка 171 · function

```
long long boost::math::ccmath::llroundl(long double arg)
```

Возвращает результат boost::math::ccmath::llround с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает boost::math::ccmath::llround(arg)
```

<a id="sym-1686069"></a>

## boost::math::ccmath::scalbln

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/scalbln.hpp, строка 24 · function

```
Real boost::math::ccmath::scalbln(Real arg,long exp)
```

AST · строки 24–38

```
26 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
28   Возвращает boost::math::ccmath::abs(arg) == Real(0) ? arg : boost::math::ccmath::isinf(arg) ? arg : boost::math::ccmath::isnan(arg) ? arg : boost::math::ccmath::detail::scalbn_impl(arg, exp)
33 Иначе
35   Объявляет — using std::scalbln;
36   Возвращает scalbln(arg, exp)
```

<a id="sym-1686070"></a>

## boost::math::ccmath::scalbln

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/scalbln.hpp, строка 41 · function

```
double boost::math::ccmath::scalbln(Z arg,long exp)
```

AST · строки 41–44

```
43 Возвращает boost::math::ccmath::scalbln(static_cast<double>(arg), exp)
```

<a id="sym-1686071"></a>

## boost::math::ccmath::scalblnf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/scalbln.hpp, строка 46 · function

```
float boost::math::ccmath::scalblnf(float arg,long exp)
```

Возвращает результат boost::math::ccmath::scalbln с аргументами arg, exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает boost::math::ccmath::scalbln(arg, exp)
```

<a id="sym-1686072"></a>

## boost::math::ccmath::scalblnl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/scalbln.hpp, строка 52 · function

```
long double boost::math::ccmath::scalblnl(long double arg,long exp)
```

Возвращает результат boost::math::ccmath::scalbln с аргументами arg, exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает boost::math::ccmath::scalbln(arg, exp)
```

<a id="sym-1686073"></a>

## boost::math::ccmath::detail::scalbn_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/scalbn.hpp, строка 26 · function

```
Real boost::math::ccmath::detail::scalbn_impl(Real arg,Z exp)
```

AST · строки 26–40

```
28 Цикл с условием — while(exp > 0)
30   Обновляет arg операцией *= с FLT_RADIX
31   Операция — --exp
33 Цикл с условием — while(exp < 0)
35   Обновляет arg операцией /= с FLT_RADIX
36   Операция — ++exp
39 Возвращает arg
```

<a id="sym-1686074"></a>

## boost::math::ccmath::scalbn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/scalbn.hpp, строка 45 · function

```
Real boost::math::ccmath::scalbn(Real arg,int exp)
```

AST · строки 45–59

```
47 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
49   Возвращает boost::math::ccmath::abs(arg) == Real(0) ? arg : boost::math::ccmath::isinf(arg) ? arg : boost::math::ccmath::isnan(arg) ? arg : boost::math::ccmath::detail::scalbn_impl(arg, exp)
54 Иначе
56   Объявляет — using std::scalbn;
57   Возвращает scalbn(arg, exp)
```

<a id="sym-1686075"></a>

## boost::math::ccmath::scalbn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/scalbn.hpp, строка 62 · function

```
double boost::math::ccmath::scalbn(Z arg,int exp)
```

AST · строки 62–65

```
64 Возвращает boost::math::ccmath::scalbn(static_cast<double>(arg), exp)
```

<a id="sym-1686076"></a>

## boost::math::ccmath::scalbnf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/scalbn.hpp, строка 67 · function

```
float boost::math::ccmath::scalbnf(float arg,int exp)
```

Возвращает результат boost::math::ccmath::scalbn с аргументами arg, exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает boost::math::ccmath::scalbn(arg, exp)
```

<a id="sym-1686077"></a>

## boost::math::ccmath::scalbnl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/scalbn.hpp, строка 73 · function

```
long double boost::math::ccmath::scalbnl(long double arg,int exp)
```

Возвращает результат boost::math::ccmath::scalbn с аргументами arg, exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает boost::math::ccmath::scalbn(arg, exp)
```

<a id="sym-1686078"></a>

## boost::math::ccmath::detail::signbit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/signbit.hpp, строка 148 · function

```
bool boost::math::ccmath::detail::signbit_impl(T arg)
```

AST с фрагментами · строки 148–174

```
150 Если (std::is_same_v<T, float>)
152   Объявляет — const auto u = BOOST_MATH_BIT_CAST(IEEEf2bits, arg);
153   Возвращает u.sign
155 Иначе
155   Если (std::is_same_v<T, double>)
157     Объявляет — const auto u = BOOST_MATH_BIT_CAST(IEEEd2bits, arg);
158     Возвращает u.sign
160 Ветка препроцессора — #ifndef BOOST_MATH_UNSUPPORTED_LONG_DOUBLE
161   Вложенное определение — else if constexpr (std::is_same_v<T, long double>)
167 Операция — else { BOOST_MATH_ASSERT_MSG(!boost::math::ccmath::isnan(arg), "NAN is not supported with this type or platform")
170 Вызывает BOOST_MATH_ASSERT_MSG(boost::math::ccmath::abs(arg) != 0, "Signed 0 is not support with this type or platform")
172 Возвращает arg < static_cast<T>(0)
```

<a id="sym-1686079"></a>

## boost::math::ccmath::signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/signbit.hpp, строка 198 · function

```
bool boost::math::ccmath::signbit(Real arg)
```

AST · строки 198–209

```
200 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
202   Возвращает boost::math::ccmath::detail::signbit_impl(arg)
204 Иначе
206   Объявляет — using std::signbit;
207   Возвращает signbit(arg)
```

<a id="sym-1686080"></a>

## boost::math::ccmath::signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/signbit.hpp, строка 212 · function

```
bool boost::math::ccmath::signbit(Z arg)
```

AST · строки 212–215

```
214 Возвращает boost::math::ccmath::signbit(static_cast<double>(arg))
```

<a id="sym-1686081"></a>

## boost::math::ccmath::detail::sqrt_impl_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/sqrt.hpp, строка 27 · function

```
Real boost::math::ccmath::detail::sqrt_impl_2(Real x,Real s,Real s2)
```

AST · строки 27–30

```
29 Возвращает !(s < s2) ? s2 : sqrt_impl_2(x, (x / s + s) / 2, s)
```

<a id="sym-1686082"></a>

## boost::math::ccmath::detail::sqrt_impl_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/sqrt.hpp, строка 33 · function

```
Real boost::math::ccmath::detail::sqrt_impl_1(Real x,Real s)
```

AST · строки 33–36

```
35 Возвращает sqrt_impl_2(x, (x / s + s) / 2, s)
```

<a id="sym-1686083"></a>

## boost::math::ccmath::detail::sqrt_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/sqrt.hpp, строка 39 · function

```
Real boost::math::ccmath::detail::sqrt_impl(Real x)
```

AST · строки 39–42

```
41 Возвращает sqrt_impl_1(x, x > 1 ? x : Real(1))
```

<a id="sym-1686084"></a>

## boost::math::ccmath::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/sqrt.hpp, строка 47 · function

```
Real boost::math::ccmath::sqrt(Real x)
```

AST · строки 47–70

```
49 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(x))
51   Если (boost::math::ccmath::isnan(x) || (boost::math::ccmath::isinf(x) && x > 0) || boost::math::ccmath::abs(x) == Real(0))
55     Возвращает x
58   Иначе
58     Если (boost::math::ccmath::isinf(x) && x < 0)
60       Возвращает std::numeric_limits<Real>::quiet_NaN()
63   Возвращает detail::sqrt_impl<Real>(x)
65 Иначе
67   Объявляет — using std::sqrt;
68   Возвращает sqrt(x)
```

<a id="sym-1686085"></a>

## boost::math::ccmath::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/sqrt.hpp, строка 73 · function

```
double boost::math::ccmath::sqrt(Z x)
```

AST · строки 73–76

```
75 Возвращает detail::sqrt_impl<double>(static_cast<double>(x))
```

<a id="sym-1686086"></a>

## boost::math::ccmath::detail::trunc_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/trunc.hpp, строка 26 · function

```
T boost::math::ccmath::detail::trunc_impl(T arg)
```

AST · строки 26–29

```
28 Возвращает (arg > 0) ? boost::math::ccmath::floor(arg) : boost::math::ccmath::ceil(arg)
```

<a id="sym-1686087"></a>

## boost::math::ccmath::trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/trunc.hpp, строка 34 · function

```
Real boost::math::ccmath::trunc(Real arg)
```

AST · строки 34–48

```
36 Если (BOOST_MATH_IS_CONSTANT_EVALUATED(arg))
38   Возвращает boost::math::ccmath::abs(arg) == Real(0) ? arg : boost::math::ccmath::isinf(arg) ? arg : boost::math::ccmath::isnan(arg) ? arg : boost::math::ccmath::detail::trunc_impl(arg)
43 Иначе
45   Объявляет — using std::trunc;
46   Возвращает trunc(arg)
```

<a id="sym-1686088"></a>

## boost::math::ccmath::trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/trunc.hpp, строка 51 · function

```
double boost::math::ccmath::trunc(Z arg)
```

AST · строки 51–54

```
53 Возвращает boost::math::ccmath::trunc(static_cast<double>(arg))
```

<a id="sym-1686089"></a>

## boost::math::ccmath::truncf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/trunc.hpp, строка 56 · function

```
float boost::math::ccmath::truncf(float arg)
```

Возвращает результат boost::math::ccmath::trunc с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает boost::math::ccmath::trunc(arg)
```

<a id="sym-1686090"></a>

## boost::math::ccmath::truncl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/ccmath/trunc.hpp, строка 62 · function

```
long double boost::math::ccmath::truncl(long double arg)
```

Возвращает результат boost::math::ccmath::trunc с аргументами arg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает boost::math::ccmath::trunc(arg)
```

<a id="sym-1686091"></a>

## boost::math::acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/acos.hpp, строка 23 · function

```
std::complex<T> boost::math::acos(const std::complex<T> & z)
```

AST · строки 23–241

```
37 Объявляет — static const T one = static_cast<T>(1);
39 Объявляет — static const T half = static_cast<T>(0.5L);
40 Объявляет — static const T a_crossover = static_cast<T>(10);
41 Объявляет — static const T b_crossover = static_cast<T>(0.6417L);
42 Объявляет — static const T s_pi = boost::math::constants::pi<T>();
43 Объявляет — static const T half_pi = s_pi / 2;
44 Объявляет — static const T log_two = boost::math::constants::ln_two<T>();
45 Объявляет — static const T quarter_pi = s_pi / 4;
47 Ветка препроцессора — #ifdef _MSC_VER
48   Операция — #pragma warning(push)
49   Операция — #pragma warning(disable:4127)
55 Объявляет — T x = std::fabs(z.real());
56 Объявляет — T y = std::fabs(z.imag());
58 Объявляет — T real, imag;
66 Если ((boost::math::isinf)(x))
68   Если ((boost::math::isinf)(y))
70     Записывает в real значение quarter_pi
71     Записывает в imag значение std::numeric_limits<T>::infinity()
73   Иначе
73     Если ((boost::math::isnan)(y))
75       Возвращает std::complex<T>(y, -std::numeric_limits<T>::infinity())
77     Иначе
80       Записывает в real значение 0
81       Записывает в imag значение std::numeric_limits<T>::infinity()
84 Иначе
84   Если ((boost::math::isnan)(x))
86     Если ((boost::math::isinf)(y))
87       Возвращает std::complex<T>(x, ((boost::math::signbit)(z.imag())) ? std::numeric_limits<T>::infinity() : -std::numeric_limits<T>::infinity())
88     Возвращает std::complex<T>(x, x)
90   Иначе
90     Если ((boost::math::isinf)(y))
92       Записывает в real значение half_pi
93       Записывает в imag значение std::numeric_limits<T>::infinity()
95     Иначе
95       Если ((boost::math::isnan)(y))
97         Возвращает std::complex<T>((x == 0) ? half_pi : y, y)
99       Иначе
105         Если ((y == 0) && (x <= one))
106           Возвращает std::complex<T>((x == 0) ? half_pi : std::acos(z.real()), (boost::math::changesign)(z.imag()))
113         Объявляет — T safe_max = detail::safe_max(static_cast<T>(8));
114         Объявляет — T safe_min = detail::safe_min(static_cast<T>(4));
116         Объявляет — T xp1 = one + x;
117         Объявляет — T xm1 = x - one;
119         Если ((x < safe_max) && (x > safe_min) && (y < safe_max) && (y > safe_min))
121           Объявляет — T yy = y * y;
122           Объявляет — T r = std::sqrt(xp1*xp1 + yy);
123           Объявляет — T s = std::sqrt(xm1*xm1 + yy);
124           Объявляет — T a = half * (r + s);
125           Объявляет — T b = x / a;
127           Если (b <= b_crossover)
129             Записывает в real значение std::acos(b)
131           Иначе
133             Объявляет — T apx = a + x;
134             Если (x <= one)
136               Записывает в real значение std::atan(std::sqrt(half * apx * (yy /(r + xp1) + (s-xm1)))/x)
138             Иначе
140               Записывает в real значение std::atan((y * std::sqrt(half * (apx/(r + xp1) + apx/(s+xm1))))/x)
144           Если (a <= a_crossover)
146             Объявляет — T am1;
147             Если (x < one)
149               Записывает в am1 значение half * (yy/(r + xp1) + yy/(s - xm1))
151             Иначе
153               Записывает в am1 значение half * (yy/(r + xp1) + (s + xm1))
155             Записывает в imag значение boost::math::log1p(am1 + std::sqrt(am1 * (a + one)))
157           Иначе
159             Записывает в imag значение std::log(a + std::sqrt(a*a - one))
162         Иначе
167           Если (y <= (std::numeric_limits<T>::epsilon() * std::fabs(xm1)))
169             Если (x < one)
171               Записывает в real значение std::acos(x)
172               Записывает в imag значение y / std::sqrt(xp1*(one-x))
174             Иначе
177               Если (((std::numeric_limits<T>::max)() / xp1) > xm1)
180                 Записывает в real значение y / std::sqrt(xm1*xp1)
181                 Записывает в imag значение boost::math::log1p(xm1 + std::sqrt(xp1*xm1))
183               Иначе
185                 Записывает в real значение y / x
186                 Записывает в imag значение log_two + std::log(x)
190           Иначе
190             Если (y <= safe_min)
205               Вызывает BOOST_MATH_ASSERT(x == 1)
206               Записывает в real значение std::sqrt(y)
207               Записывает в imag значение std::sqrt(y)
209             Иначе
209               Если (std::numeric_limits<T>::epsilon() * y - one >= x)
211                 Записывает в real значение half_pi
212                 Записывает в imag значение log_two + std::log(y)
214               Иначе
214                 Если (x > one)
216                   Записывает в real значение std::atan(y/x)
217                   Объявляет — T xoy = x/y;
218                   Записывает в imag значение log_two + std::log(y) + half * boost::math::log1p(xoy*xoy)
220                 Иначе
222                   Записывает в real значение half_pi
223                   Объявляет — T a = std::sqrt(one + y*y);
224                   Записывает в imag значение half * boost::math::log1p(static_cast<T>(2)*y*(y+a))
232 Если ((boost::math::signbit)(z.real()))
233   Записывает в real значение s_pi - real
234 Если (!(boost::math::signbit)(z.imag()))
235   Записывает в imag значение (boost::math::changesign)(imag)
237 Возвращает std::complex<T>(real, imag)
238 Ветка препроцессора — #ifdef _MSC_VER
239   Операция — #pragma warning(pop)
```

<a id="sym-1686092"></a>

## boost::math::acosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/acosh.hpp, строка 19 · function

```
std::complex<T> boost::math::acosh(const std::complex<T> & z)
```

AST · строки 19–30

```
26 Объявляет — std::complex<T> result = boost::math::acos(z);
27 Если (!(boost::math::isnan)(result.imag()) && signbit(result.imag()))
28   Возвращает detail::mult_i(result)
29 Возвращает detail::mult_minus_i(result)
```

<a id="sym-1686093"></a>

## boost::math::asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/asin.hpp, строка 23 · function

```
std::complex<T> boost::math::asin(const std::complex<T> & z)
```

AST · строки 23–248

```
37 Объявляет — static const T one = static_cast<T>(1);
39 Объявляет — static const T half = static_cast<T>(0.5L);
40 Объявляет — static const T a_crossover = static_cast<T>(10);
41 Объявляет — static const T b_crossover = static_cast<T>(0.6417L);
42 Объявляет — static const T s_pi = boost::math::constants::pi<T>();
43 Объявляет — static const T half_pi = s_pi / 2;
44 Объявляет — static const T log_two = boost::math::constants::ln_two<T>();
45 Объявляет — static const T quarter_pi = s_pi / 4;
46 Ветка препроцессора — #ifdef _MSC_VER
47   Операция — #pragma warning(push)
48   Операция — #pragma warning(disable:4127)
54 Объявляет — T x = std::fabs(z.real());
55 Объявляет — T y = std::fabs(z.imag());
56 Объявляет — T real, imag;
64 Если ((boost::math::isnan)(x))
66   Если ((boost::math::isnan)(y))
67     Возвращает std::complex<T>(x, x)
68   Если ((boost::math::isinf)(y))
70     Записывает в real значение x
71     Записывает в imag значение std::numeric_limits<T>::infinity()
73   Иначе
74     Возвращает std::complex<T>(x, x)
76 Иначе
76   Если ((boost::math::isnan)(y))
78     Если (x == 0)
80       Записывает в real значение 0
81       Записывает в imag значение y
83     Иначе
83       Если ((boost::math::isinf)(x))
85         Записывает в real значение y
86         Записывает в imag значение std::numeric_limits<T>::infinity()
88       Иначе
89         Возвращает std::complex<T>(y, y)
91   Иначе
91     Если ((boost::math::isinf)(x))
93       Если ((boost::math::isinf)(y))
95         Записывает в real значение quarter_pi
96         Записывает в imag значение std::numeric_limits<T>::infinity()
98       Иначе
100         Записывает в real значение half_pi
101         Записывает в imag значение std::numeric_limits<T>::infinity()
104     Иначе
104       Если ((boost::math::isinf)(y))
106         Записывает в real значение 0
107         Записывает в imag значение std::numeric_limits<T>::infinity()
109       Иначе
114         Если ((y == 0) && (x <= one))
115           Возвращает std::complex<T>(std::asin(z.real()), z.imag())
122         Объявляет — T safe_max = detail::safe_max(static_cast<T>(8));
123         Объявляет — T safe_min = detail::safe_min(static_cast<T>(4));
125         Объявляет — T xp1 = one + x;
126         Объявляет — T xm1 = x - one;
128         Если ((x < safe_max) && (x > safe_min) && (y < safe_max) && (y > safe_min))
130           Объявляет — T yy = y * y;
131           Объявляет — T r = std::sqrt(xp1*xp1 + yy);
132           Объявляет — T s = std::sqrt(xm1*xm1 + yy);
133           Объявляет — T a = half * (r + s);
134           Объявляет — T b = x / a;
136           Если (b <= b_crossover)
138             Записывает в real значение std::asin(b)
140           Иначе
142             Объявляет — T apx = a + x;
143             Если (x <= one)
145               Записывает в real значение std::atan(x/std::sqrt(half * apx * (yy /(r + xp1) + (s-xm1))))
147             Иначе
149               Записывает в real значение std::atan(x/(y * std::sqrt(half * (apx/(r + xp1) + apx/(s+xm1)))))
153           Если (a <= a_crossover)
155             Объявляет — T am1;
156             Если (x < one)
158               Записывает в am1 значение half * (yy/(r + xp1) + yy/(s - xm1))
160             Иначе
162               Записывает в am1 значение half * (yy/(r + xp1) + (s + xm1))
164             Записывает в imag значение boost::math::log1p(am1 + std::sqrt(am1 * (a + one)))
166           Иначе
168             Записывает в imag значение std::log(a + std::sqrt(a*a - one))
171         Иначе
176           Если (y <= (std::numeric_limits<T>::epsilon() * std::fabs(xm1)))
178             Если (x < one)
180               Записывает в real значение std::asin(x)
181               Записывает в imag значение y / std::sqrt(-xp1*xm1)
183             Иначе
185               Записывает в real значение half_pi
186               Если (((std::numeric_limits<T>::max)() / xp1) > xm1)
189                 Записывает в imag значение boost::math::log1p(xm1 + std::sqrt(xp1*xm1))
191               Иначе
193                 Записывает в imag значение log_two + std::log(x)
197           Иначе
197             Если (y <= safe_min)
212               Вызывает BOOST_MATH_ASSERT(x == 1)
213               Записывает в real значение half_pi - std::sqrt(y)
214               Записывает в imag значение std::sqrt(y)
216             Иначе
216               Если (std::numeric_limits<T>::epsilon() * y - one >= x)
218                 Записывает в real значение x/y
219                 Записывает в imag значение log_two + std::log(y)
221               Иначе
221                 Если (x > one)
223                   Записывает в real значение std::atan(x/y)
224                   Объявляет — T xoy = x/y;
225                   Записывает в imag значение log_two + std::log(y) + half * boost::math::log1p(xoy*xoy)
227                 Иначе
229                   Объявляет — T a = std::sqrt(one + y*y);
230                   Записывает в real значение x/a
231                   Записывает в imag значение half * boost::math::log1p(static_cast<T>(2)*y*(y+a))
239 Если ((boost::math::signbit)(z.real()))
240   Записывает в real значение (boost::math::changesign)(real)
241 Если ((boost::math::signbit)(z.imag()))
242   Записывает в imag значение (boost::math::changesign)(imag)
244 Возвращает std::complex<T>(real, imag)
245 Ветка препроцессора — #ifdef _MSC_VER
246   Операция — #pragma warning(pop)
```

<a id="sym-1686094"></a>

## boost::math::asinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/asinh.hpp, строка 19 · function

```
std::complex<T> boost::math::asinh(const std::complex<T> & x)
```

AST · строки 19–28

```
27 Возвращает ::boost::math::detail::mult_i(::boost::math::asin(::boost::math::detail::mult_minus_i(x)))
```

<a id="sym-1686095"></a>

## boost::math::atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/atan.hpp, строка 19 · function

```
std::complex<T> boost::math::atan(const std::complex<T> & x)
```

AST · строки 19–32

```
24 Если (x.real() == 0)
26   Если (x.imag() == 1)
27     Возвращает std::complex<T>(0, std::numeric_limits<T>::has_infinity ? std::numeric_limits<T>::infinity() : static_cast<T>(HUGE_VAL))
28   Если (x.imag() == -1)
29     Возвращает std::complex<T>(0, std::numeric_limits<T>::has_infinity ? -std::numeric_limits<T>::infinity() : -static_cast<T>(HUGE_VAL))
31 Возвращает ::boost::math::detail::mult_minus_i(::boost::math::atanh(::boost::math::detail::mult_i(x)))
```

<a id="sym-1686096"></a>

## boost::math::atanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/atanh.hpp, строка 24 · function

```
std::complex<T> boost::math::atanh(const std::complex<T> & z)
```

AST · строки 24–210

```
42 Объявляет — static const T pi = boost::math::constants::pi<T>();
43 Объявляет — static const T half_pi = pi / 2;
44 Объявляет — static const T one = static_cast<T>(1.0L);
45 Объявляет — static const T two = static_cast<T>(2.0L);
46 Объявляет — static const T four = static_cast<T>(4.0L);
47 Объявляет — static const T zero = static_cast<T>(0);
48 Объявляет — static const T log_two = boost::math::constants::ln_two<T>();
50 Ветка препроцессора — #ifdef _MSC_VER
51   Операция — #pragma warning(push)
52   Операция — #pragma warning(disable:4127)
55 Объявляет — T x = std::fabs(z.real());
56 Объявляет — T y = std::fabs(z.imag());
58 Объявляет — T real, imag;
60 Объявляет — T safe_upper = detail::safe_max(two);
61 Объявляет — T safe_lower = detail::safe_min(static_cast<T>(2));
66 Если ((boost::math::isnan)(x))
68   Если ((boost::math::isnan)(y))
69     Возвращает std::complex<T>(x, x)
70   Иначе
70     Если ((boost::math::isinf)(y))
71       Возвращает std::complex<T>(0, ((boost::math::signbit)(z.imag()) ? -half_pi : half_pi))
72     Иначе
73       Возвращает std::complex<T>(x, x)
75 Иначе
75   Если ((boost::math::isnan)(y))
77     Если (x == 0)
78       Возвращает std::complex<T>(x, y)
79     Если ((boost::math::isinf)(x))
80       Возвращает std::complex<T>(0, y)
81     Иначе
82       Возвращает std::complex<T>(y, y)
84   Иначе
84     Если ((x > safe_lower) && (x < safe_upper) && (y > safe_lower) && (y < safe_upper))
87       Объявляет — T yy = y*y;
88       Объявляет — T mxm1 = one - x;
94       Записывает в real значение boost::math::log1p(four * x / (mxm1*mxm1 + yy))
95       Обновляет real операцией /= с four
96       Если ((boost::math::signbit)(z.real()))
97         Записывает в real значение (boost::math::changesign)(real)
99       Записывает в imag значение std::atan2((y * two), (mxm1*(one+x) - yy))
100       Обновляет imag операцией /= с two
101       Если (z.imag() < 0)
102         Записывает в imag значение (boost::math::changesign)(imag)
104     Иначе
114       Объявляет — T mxm1 = one - x;
115       Если (x >= safe_upper)
118         Если ((boost::math::isinf)(x) || (boost::math::isinf)(y))
120           Записывает в real значение 0
122         Иначе
122           Если (y >= safe_upper)
125             Записывает в real значение boost::math::log1p((four/y) / (x/y + y/x))
127           Иначе
127             Если (y > one)
130               Записывает в real значение boost::math::log1p(four / (x + y*y/x))
132             Иначе
135               Записывает в real значение boost::math::log1p(four/x)
138       Иначе
138         Если (y >= safe_upper)
140           Если (x > one)
143             Записывает в real значение boost::math::log1p((four*x/y) / (y + mxm1*mxm1/y))
145           Иначе
148             Записывает в real значение four*x/y/y
151         Иначе
151           Если (x != one)
154             Объявляет — T div = mxm1*mxm1;
155             Если (y > safe_lower)
156               Обновляет div операцией += с y*y
157             Записывает в real значение boost::math::log1p(four*x/div)
159           Иначе
160             Записывает в real значение boost::math::changesign(two * (std::log(y) - log_two))
162       Обновляет real операцией /= с four
163       Если ((boost::math::signbit)(z.real()))
164         Записывает в real значение (boost::math::changesign)(real)
172       Если ((x >= safe_upper) || (y >= safe_upper))
174         Записывает в imag значение pi
176       Иначе
176         Если (x <= safe_lower)
182           Если (y <= safe_lower)
183             Записывает в imag значение std::atan2(two*y, one)
184           Иначе
186             Если ((y == zero) && (x == zero))
187               Записывает в imag значение 0
188             Иначе
189               Записывает в imag значение std::atan2(two*y, one - y*y)
192         Иначе
197           Если ((y == zero) && (x == one))
198             Записывает в imag значение 0
199           Иначе
200             Записывает в imag значение std::atan2(two*y, mxm1*(one+x))
202       Обновляет imag операцией /= с two
203       Если ((boost::math::signbit)(z.imag()))
204         Записывает в imag значение (boost::math::changesign)(imag)
206 Возвращает std::complex<T>(real, imag)
207 Ветка препроцессора — #ifdef _MSC_VER
208   Операция — #pragma warning(pop)
```

<a id="sym-1686097"></a>

## boost::math::detail::mult_minus_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/details.hpp, строка 24 · function

```
T boost::math::detail::mult_minus_one(const T & t)
```

AST · строки 24–27

```
26 Возвращает (boost::math::isnan)(t) ? t : (boost::math::changesign)(t)
```

<a id="sym-1686098"></a>

## boost::math::detail::mult_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/details.hpp, строка 30 · function

```
std::complex<T> boost::math::detail::mult_i(const std::complex<T> & t)
```

AST · строки 30–33

```
32 Возвращает std::complex<T>(mult_minus_one(t.imag()), t.real())
```

<a id="sym-1686099"></a>

## boost::math::detail::mult_minus_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/details.hpp, строка 36 · function

```
std::complex<T> boost::math::detail::mult_minus_i(const std::complex<T> & t)
```

AST · строки 36–39

```
38 Возвращает std::complex<T>(t.imag(), mult_minus_one(t.real()))
```

<a id="sym-1686100"></a>

## boost::math::detail::safe_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/details.hpp, строка 42 · function

```
T boost::math::detail::safe_max(T t)
```

AST · строки 42–45

```
44 Возвращает std::sqrt((std::numeric_limits<T>::max)()) / t
```

<a id="sym-1686101"></a>

## boost::math::detail::safe_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/details.hpp, строка 46 · function

```
long double boost::math::detail::safe_max(long double t)
```

AST · строки 46–51

```
50 Возвращает std::sqrt((std::numeric_limits<double>::max)()) / t
```

<a id="sym-1686102"></a>

## boost::math::detail::safe_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/details.hpp, строка 54 · function

```
T boost::math::detail::safe_min(T t)
```

AST · строки 54–57

```
56 Возвращает std::sqrt((std::numeric_limits<T>::min)()) * t
```

<a id="sym-1686103"></a>

## boost::math::detail::safe_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/details.hpp, строка 58 · function

```
long double boost::math::detail::safe_min(long double t)
```

AST · строки 58–63

```
62 Возвращает std::sqrt((std::numeric_limits<double>::min)()) * t
```

<a id="sym-1686104"></a>

## boost::math::fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/complex/fabs.hpp, строка 16 · function

```
T boost::math::fabs(const std::complex<T> & z)
```

AST · строки 16–19

```
18 Возвращает ::boost::math::hypot(z.real(), z.imag())
```

<a id="sym-1686105"></a>

## boost::math::concepts::distribution_archetype::distribution_archetype

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 45 · prototype

```
boost::math::concepts::distribution_archetype::distribution_archetype(const distribution_archetype &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686106"></a>

## boost::math::concepts::distribution_archetype::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 46 · prototype

```
distribution_archetype & boost::math::concepts::distribution_archetype::operator =(const distribution_archetype &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686107"></a>

## boost::math::concepts::distribution_archetype::get_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 50 · function

```
distribution_archetype & boost::math::concepts::distribution_archetype::get_object()
```

Границы Ctags · строки 50–54

```
53 Возвращает *reinterpret_cast<distribution_archetype*>(nullptr)
```

<a id="sym-1686108"></a>

## boost::math::concepts::pdf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 61 · prototype

```
RealType boost::math::concepts::pdf(const distribution_archetype<RealType> & dist,const RealType & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686109"></a>

## boost::math::concepts::cdf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 64 · prototype

```
RealType boost::math::concepts::cdf(const distribution_archetype<RealType> & dist,const RealType & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686110"></a>

## boost::math::concepts::quantile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 67 · prototype

```
RealType boost::math::concepts::quantile(const distribution_archetype<RealType> & dist,const RealType & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686111"></a>

## boost::math::concepts::cdf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 70 · prototype

```
RealType boost::math::concepts::cdf(const complemented2_type<distribution_archetype<RealType>,RealType> & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686112"></a>

## boost::math::concepts::quantile

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 73 · prototype

```
RealType boost::math::concepts::quantile(const complemented2_type<distribution_archetype<RealType>,RealType> & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686113"></a>

## boost::math::concepts::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 76 · prototype

```
RealType boost::math::concepts::mean(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686114"></a>

## boost::math::concepts::standard_deviation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 79 · prototype

```
RealType boost::math::concepts::standard_deviation(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686115"></a>

## boost::math::concepts::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 82 · prototype

```
RealType boost::math::concepts::variance(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686116"></a>

## boost::math::concepts::hazard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 85 · prototype

```
RealType boost::math::concepts::hazard(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686117"></a>

## boost::math::concepts::chf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 88 · prototype

```
RealType boost::math::concepts::chf(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686118"></a>

## boost::math::concepts::coefficient_of_variation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 92 · prototype

```
RealType boost::math::concepts::coefficient_of_variation(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686119"></a>

## boost::math::concepts::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 95 · prototype

```
RealType boost::math::concepts::mode(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686120"></a>

## boost::math::concepts::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 98 · prototype

```
RealType boost::math::concepts::skewness(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686121"></a>

## boost::math::concepts::kurtosis_excess

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 101 · prototype

```
RealType boost::math::concepts::kurtosis_excess(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686122"></a>

## boost::math::concepts::kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 104 · prototype

```
RealType boost::math::concepts::kurtosis(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686123"></a>

## boost::math::concepts::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 107 · prototype

```
RealType boost::math::concepts::median(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686124"></a>

## boost::math::concepts::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 110 · prototype

```
std::pair<RealType,RealType> boost::math::concepts::range(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686125"></a>

## boost::math::concepts::support

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 113 · prototype

```
std::pair<RealType,RealType> boost::math::concepts::support(const distribution_archetype<RealType> & dist)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686126"></a>

## boost::math::concepts::DistributionConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 124 · function

```
void boost::math::concepts::DistributionConcept::constraints()
```

AST · строки 124–248

```
126 Вызывает function_requires<CopyConstructibleConcept<Distribution> >()
127 Вызывает function_requires<AssignableConcept<Distribution> >()
129 Объявляет — const Distribution& dist = DistributionConcept<Distribution>::get_object();
131 Объявляет — value_type x = 0;
133 Объявляет — value_type v = cdf(dist, x);
134 Записывает в v значение cdf(complement(dist, x))
135 Вызывает suppress_unused_variable_warning(v)
136 Записывает в v значение pdf(dist, x)
137 Вызывает suppress_unused_variable_warning(v)
138 Записывает в v значение quantile(dist, x)
139 Вызывает suppress_unused_variable_warning(v)
140 Записывает в v значение quantile(complement(dist, x))
141 Вызывает suppress_unused_variable_warning(v)
142 Записывает в v значение mean(dist)
143 Вызывает suppress_unused_variable_warning(v)
144 Записывает в v значение mode(dist)
145 Вызывает suppress_unused_variable_warning(v)
146 Записывает в v значение standard_deviation(dist)
147 Вызывает suppress_unused_variable_warning(v)
148 Записывает в v значение variance(dist)
149 Вызывает suppress_unused_variable_warning(v)
150 Записывает в v значение hazard(dist, x)
151 Вызывает suppress_unused_variable_warning(v)
152 Записывает в v значение chf(dist, x)
153 Вызывает suppress_unused_variable_warning(v)
154 Записывает в v значение coefficient_of_variation(dist)
155 Вызывает suppress_unused_variable_warning(v)
156 Записывает в v значение skewness(dist)
157 Вызывает suppress_unused_variable_warning(v)
158 Записывает в v значение kurtosis(dist)
159 Вызывает suppress_unused_variable_warning(v)
160 Записывает в v значение kurtosis_excess(dist)
161 Вызывает suppress_unused_variable_warning(v)
162 Записывает в v значение median(dist)
163 Вызывает suppress_unused_variable_warning(v)
164 Объявляет — std::pair<value_type, value_type> pv;
165 Записывает в pv значение range(dist)
166 Вызывает suppress_unused_variable_warning(pv)
167 Записывает в pv значение support(dist)
168 Вызывает suppress_unused_variable_warning(pv)
170 Объявляет — float f = 1;
171 Записывает в v значение cdf(dist, f)
172 Вызывает suppress_unused_variable_warning(v)
173 Записывает в v значение cdf(complement(dist, f))
174 Вызывает suppress_unused_variable_warning(v)
175 Записывает в v значение pdf(dist, f)
176 Вызывает suppress_unused_variable_warning(v)
177 Записывает в v значение quantile(dist, f)
178 Вызывает suppress_unused_variable_warning(v)
179 Записывает в v значение quantile(complement(dist, f))
180 Вызывает suppress_unused_variable_warning(v)
181 Записывает в v значение hazard(dist, f)
182 Вызывает suppress_unused_variable_warning(v)
183 Записывает в v значение chf(dist, f)
184 Вызывает suppress_unused_variable_warning(v)
185 Объявляет — double d = 1;
186 Записывает в v значение cdf(dist, d)
187 Вызывает suppress_unused_variable_warning(v)
188 Записывает в v значение cdf(complement(dist, d))
189 Вызывает suppress_unused_variable_warning(v)
190 Записывает в v значение pdf(dist, d)
191 Вызывает suppress_unused_variable_warning(v)
192 Записывает в v значение quantile(dist, d)
193 Вызывает suppress_unused_variable_warning(v)
194 Записывает в v значение quantile(complement(dist, d))
195 Вызывает suppress_unused_variable_warning(v)
196 Записывает в v значение hazard(dist, d)
197 Вызывает suppress_unused_variable_warning(v)
198 Записывает в v значение chf(dist, d)
199 Вызывает suppress_unused_variable_warning(v)
200 Ветка препроцессора — #ifndef TEST_MPFR
201   Объявляет — long double ld = 1;
202   Записывает в v значение cdf(dist, ld)
203   Вызывает suppress_unused_variable_warning(v)
204   Записывает в v значение cdf(complement(dist, ld))
205   Вызывает suppress_unused_variable_warning(v)
206   Записывает в v значение pdf(dist, ld)
207   Вызывает suppress_unused_variable_warning(v)
208   Записывает в v значение quantile(dist, ld)
209   Вызывает suppress_unused_variable_warning(v)
210   Записывает в v значение quantile(complement(dist, ld))
211   Вызывает suppress_unused_variable_warning(v)
212   Записывает в v значение hazard(dist, ld)
213   Вызывает suppress_unused_variable_warning(v)
214   Записывает в v значение chf(dist, ld)
215   Вызывает suppress_unused_variable_warning(v)
217 Объявляет — int i = 1;
218 Записывает в v значение cdf(dist, i)
219 Вызывает suppress_unused_variable_warning(v)
220 Записывает в v значение cdf(complement(dist, i))
221 Вызывает suppress_unused_variable_warning(v)
222 Записывает в v значение pdf(dist, i)
223 Вызывает suppress_unused_variable_warning(v)
224 Записывает в v значение quantile(dist, i)
225 Вызывает suppress_unused_variable_warning(v)
226 Записывает в v значение quantile(complement(dist, i))
227 Вызывает suppress_unused_variable_warning(v)
228 Записывает в v значение hazard(dist, i)
229 Вызывает suppress_unused_variable_warning(v)
230 Записывает в v значение chf(dist, i)
231 Вызывает suppress_unused_variable_warning(v)
232 Объявляет — unsigned long li = 1;
233 Записывает в v значение cdf(dist, li)
234 Вызывает suppress_unused_variable_warning(v)
235 Записывает в v значение cdf(complement(dist, li))
236 Вызывает suppress_unused_variable_warning(v)
237 Записывает в v значение pdf(dist, li)
238 Вызывает suppress_unused_variable_warning(v)
239 Записывает в v значение quantile(dist, li)
240 Вызывает suppress_unused_variable_warning(v)
241 Записывает в v значение quantile(complement(dist, li))
242 Вызывает suppress_unused_variable_warning(v)
243 Записывает в v значение hazard(dist, li)
244 Вызывает suppress_unused_variable_warning(v)
245 Записывает в v значение chf(dist, li)
246 Вызывает suppress_unused_variable_warning(v)
247 Вызывает test_extra_members(dist)
```

<a id="sym-1686127"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 250 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const D &)
```

AST · строки 250–251

```
251 Пустое тело функции.
```

<a id="sym-1686128"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 253 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::bernoulli_distribution<R,P> & d)
```

AST · строки 253–257

```
255 Объявляет — value_type r = d.success_fraction();
256 Операция — (void)r
```

<a id="sym-1686129"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 259 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::beta_distribution<R,P> & d)
```

AST · строки 259–271

```
261 Объявляет — value_type r1 = d.alpha();
262 Объявляет — value_type r2 = d.beta();
263 Записывает в r1 значение boost::math::beta_distribution<R, P>::find_alpha(r1, r2)
264 Вызывает suppress_unused_variable_warning(r1)
265 Записывает в r1 значение boost::math::beta_distribution<R, P>::find_beta(r1, r2)
266 Вызывает suppress_unused_variable_warning(r1)
267 Записывает в r1 значение boost::math::beta_distribution<R, P>::find_alpha(r1, r2, r1)
268 Вызывает suppress_unused_variable_warning(r1)
269 Записывает в r1 значение boost::math::beta_distribution<R, P>::find_beta(r1, r2, r1)
270 Вызывает suppress_unused_variable_warning(r1)
```

<a id="sym-1686130"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 273 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::binomial_distribution<R,P> & d)
```

AST · строки 273–286

```
275 Объявляет — value_type r = d.success_fraction();
276 Записывает в r значение d.trials()
277 Записывает в r значение Distribution::find_lower_bound_on_p(r, r, r)
278 Записывает в r значение Distribution::find_lower_bound_on_p(r, r, r, Distribution::clopper_pearson_exact_interval)
279 Записывает в r значение Distribution::find_lower_bound_on_p(r, r, r, Distribution::jeffreys_prior_interval)
280 Записывает в r значение Distribution::find_upper_bound_on_p(r, r, r)
281 Записывает в r значение Distribution::find_upper_bound_on_p(r, r, r, Distribution::clopper_pearson_exact_interval)
282 Записывает в r значение Distribution::find_upper_bound_on_p(r, r, r, Distribution::jeffreys_prior_interval)
283 Записывает в r значение Distribution::find_minimum_number_of_trials(r, r, r)
284 Записывает в r значение Distribution::find_maximum_number_of_trials(r, r, r)
285 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686131"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 288 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::cauchy_distribution<R,P> & d)
```

AST · строки 288–293

```
290 Объявляет — value_type r = d.location();
291 Записывает в r значение d.scale()
292 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686132"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 295 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::chi_squared_distribution<R,P> & d)
```

AST · строки 295–301

```
297 Объявляет — value_type r = d.degrees_of_freedom();
298 Записывает в r значение Distribution::find_degrees_of_freedom(r, r, r, r)
299 Записывает в r значение Distribution::find_degrees_of_freedom(r, r, r, r, r)
300 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686133"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 303 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::exponential_distribution<R,P> & d)
```

AST · строки 303–307

```
305 Объявляет — value_type r = d.lambda();
306 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686134"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 309 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::extreme_value_distribution<R,P> & d)
```

AST · строки 309–314

```
311 Объявляет — value_type r = d.scale();
312 Записывает в r значение d.location()
313 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686135"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 316 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::fisher_f_distribution<R,P> & d)
```

AST · строки 316–321

```
318 Объявляет — value_type r = d.degrees_of_freedom1();
319 Записывает в r значение d.degrees_of_freedom2()
320 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686136"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 323 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::gamma_distribution<R,P> & d)
```

AST · строки 323–328

```
325 Объявляет — value_type r = d.scale();
326 Записывает в r значение d.shape()
327 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686137"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 330 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::inverse_chi_squared_distribution<R,P> & d)
```

AST · строки 330–335

```
332 Объявляет — value_type r = d.scale();
333 Записывает в r значение d.degrees_of_freedom()
334 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686138"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 337 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::inverse_gamma_distribution<R,P> & d)
```

AST · строки 337–342

```
339 Объявляет — value_type r = d.scale();
340 Записывает в r значение d.shape()
341 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686139"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 344 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::hypergeometric_distribution<R,P> & d)
```

AST · строки 344–350

```
346 Объявляет — std::uint64_t u = d.defective();
347 Записывает в u значение d.sample_count()
348 Записывает в u значение d.total()
349 Вызывает suppress_unused_variable_warning(u)
```

<a id="sym-1686140"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 352 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::laplace_distribution<R,P> & d)
```

AST · строки 352–357

```
354 Объявляет — value_type r = d.scale();
355 Записывает в r значение d.location()
356 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686141"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 359 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::logistic_distribution<R,P> & d)
```

AST · строки 359–364

```
361 Объявляет — value_type r = d.scale();
362 Записывает в r значение d.location()
363 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686142"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 366 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::lognormal_distribution<R,P> & d)
```

AST · строки 366–371

```
368 Объявляет — value_type r = d.scale();
369 Записывает в r значение d.location()
370 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686143"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 373 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::negative_binomial_distribution<R,P> & d)
```

AST · строки 373–382

```
375 Объявляет — value_type r = d.success_fraction();
376 Записывает в r значение d.successes()
377 Записывает в r значение Distribution::find_lower_bound_on_p(r, r, r)
378 Записывает в r значение Distribution::find_upper_bound_on_p(r, r, r)
379 Записывает в r значение Distribution::find_minimum_number_of_trials(r, r, r)
380 Записывает в r значение Distribution::find_maximum_number_of_trials(r, r, r)
381 Вызывает suppress_unused_variable_warning(r)
```

<a id="sym-1686144"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 384 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::non_central_beta_distribution<R,P> & d)
```

AST · строки 384–391

```
386 Объявляет — value_type r1 = d.alpha();
387 Объявляет — value_type r2 = d.beta();
388 Записывает в r1 значение d.non_centrality()
389 Операция — (void)r1
390 Операция — (void)r2
```

<a id="sym-1686145"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 393 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::non_central_chi_squared_distribution<R,P> & d)
```

AST · строки 393–402

```
395 Объявляет — value_type r = d.degrees_of_freedom();
396 Записывает в r значение d.non_centrality()
397 Записывает в r значение Distribution::find_degrees_of_freedom(r, r, r)
398 Записывает в r значение Distribution::find_degrees_of_freedom(boost::math::complement(r, r, r))
399 Записывает в r значение Distribution::find_non_centrality(r, r, r)
400 Записывает в r значение Distribution::find_non_centrality(boost::math::complement(r, r, r))
401 Операция — (void)r
```

<a id="sym-1686146"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 404 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::non_central_f_distribution<R,P> & d)
```

AST · строки 404–410

```
406 Объявляет — value_type r = d.degrees_of_freedom1();
407 Записывает в r значение d.degrees_of_freedom2()
408 Записывает в r значение d.non_centrality()
409 Операция — (void)r
```

<a id="sym-1686147"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 412 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::non_central_t_distribution<R,P> & d)
```

AST · строки 412–417

```
414 Объявляет — value_type r = d.degrees_of_freedom();
415 Записывает в r значение d.non_centrality()
416 Операция — (void)r
```

<a id="sym-1686148"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 419 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::normal_distribution<R,P> & d)
```

AST · строки 419–426

```
421 Объявляет — value_type r = d.scale();
422 Записывает в r значение d.location()
423 Записывает в r значение d.mean()
424 Записывает в r значение d.standard_deviation()
425 Операция — (void)r
```

<a id="sym-1686149"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 428 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::pareto_distribution<R,P> & d)
```

AST · строки 428–433

```
430 Объявляет — value_type r = d.scale();
431 Записывает в r значение d.shape()
432 Операция — (void)r
```

<a id="sym-1686150"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 435 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::poisson_distribution<R,P> & d)
```

AST · строки 435–439

```
437 Объявляет — value_type r = d.mean();
438 Операция — (void)r
```

<a id="sym-1686151"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 441 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::rayleigh_distribution<R,P> & d)
```

AST · строки 441–445

```
443 Объявляет — value_type r = d.sigma();
444 Операция — (void)r
```

<a id="sym-1686152"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 447 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::students_t_distribution<R,P> & d)
```

AST · строки 447–453

```
449 Объявляет — value_type r = d.degrees_of_freedom();
450 Записывает в r значение d.find_degrees_of_freedom(r, r, r, r)
451 Записывает в r значение d.find_degrees_of_freedom(r, r, r, r, r)
452 Операция — (void)r
```

<a id="sym-1686153"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 455 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::triangular_distribution<R,P> & d)
```

AST · строки 455–461

```
457 Объявляет — value_type r = d.lower();
458 Записывает в r значение d.mode()
459 Записывает в r значение d.upper()
460 Операция — (void)r
```

<a id="sym-1686154"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 463 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::weibull_distribution<R,P> & d)
```

AST · строки 463–468

```
465 Объявляет — value_type r = d.scale();
466 Записывает в r значение d.shape()
467 Операция — (void)r
```

<a id="sym-1686155"></a>

## boost::math::concepts::DistributionConcept::test_extra_members

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 470 · function

```
void boost::math::concepts::DistributionConcept::test_extra_members(const boost::math::uniform_distribution<R,P> & d)
```

AST · строки 470–475

```
472 Объявляет — value_type r = d.lower();
473 Записывает в r значение d.upper()
474 Операция — (void)r
```

<a id="sym-1686156"></a>

## boost::math::concepts::DistributionConcept::get_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/distributions.hpp, строка 478 · function

```
Distribution & boost::math::concepts::DistributionConcept::get_object()
```

Границы Ctags · строки 478–482

```
481 Возвращает *pd
```

<a id="sym-1686157"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 71 · function

```
boost::math::concepts::real_concept::real_concept()
```

AST · строки 71–71

```
71 Инициализирует — : m_value(0)
71 Пустое тело функции.
```

<a id="sym-1686158"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 72 · function

```
boost::math::concepts::real_concept::real_concept(char c)
```

AST · строки 72–72

```
72 Инициализирует — : m_value(c)
72 Пустое тело функции.
```

<a id="sym-1686159"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 73 · function

```
boost::math::concepts::real_concept::real_concept(wchar_t c)
```

AST · строки 73–73

```
73 Инициализирует — : m_value(c)
73 Пустое тело функции.
```

<a id="sym-1686160"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 74 · function

```
boost::math::concepts::real_concept::real_concept(unsigned char c)
```

AST · строки 74–74

```
74 Инициализирует — : m_value(c)
74 Пустое тело функции.
```

<a id="sym-1686161"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 75 · function

```
boost::math::concepts::real_concept::real_concept(signed char c)
```

AST · строки 75–75

```
75 Инициализирует — : m_value(c)
75 Пустое тело функции.
```

<a id="sym-1686162"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 76 · function

```
boost::math::concepts::real_concept::real_concept(unsigned short c)
```

AST · строки 76–76

```
76 Инициализирует — : m_value(c)
76 Пустое тело функции.
```

<a id="sym-1686163"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 77 · function

```
boost::math::concepts::real_concept::real_concept(short c)
```

AST · строки 77–77

```
77 Инициализирует — : m_value(c)
77 Пустое тело функции.
```

<a id="sym-1686164"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 78 · function

```
boost::math::concepts::real_concept::real_concept(unsigned int c)
```

AST · строки 78–78

```
78 Инициализирует — : m_value(c)
78 Пустое тело функции.
```

<a id="sym-1686165"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 79 · function

```
boost::math::concepts::real_concept::real_concept(int c)
```

AST · строки 79–79

```
79 Инициализирует — : m_value(c)
79 Пустое тело функции.
```

<a id="sym-1686166"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 80 · function

```
boost::math::concepts::real_concept::real_concept(unsigned long c)
```

AST · строки 80–80

```
80 Инициализирует — : m_value(c)
80 Пустое тело функции.
```

<a id="sym-1686167"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 81 · function

```
boost::math::concepts::real_concept::real_concept(long c)
```

AST · строки 81–81

```
81 Инициализирует — : m_value(c)
81 Пустое тело функции.
```

<a id="sym-1686168"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 82 · function

```
boost::math::concepts::real_concept::real_concept(unsigned long long c)
```

AST · строки 82–82

```
82 Инициализирует — : m_value(static_cast<real_concept_base_type>(c))
82 Пустое тело функции.
```

<a id="sym-1686169"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 83 · function

```
boost::math::concepts::real_concept::real_concept(long long c)
```

AST · строки 83–83

```
83 Инициализирует — : m_value(static_cast<real_concept_base_type>(c))
83 Пустое тело функции.
```

<a id="sym-1686170"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 84 · function

```
boost::math::concepts::real_concept::real_concept(float c)
```

AST · строки 84–84

```
84 Инициализирует — : m_value(c)
84 Пустое тело функции.
```

<a id="sym-1686171"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 85 · function

```
boost::math::concepts::real_concept::real_concept(double c)
```

AST · строки 85–85

```
85 Инициализирует — : m_value(c)
85 Пустое тело функции.
```

<a id="sym-1686172"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 86 · function

```
boost::math::concepts::real_concept::real_concept(long double c)
```

AST · строки 86–86

```
86 Инициализирует — : m_value(c)
86 Пустое тело функции.
```

<a id="sym-1686173"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 88 · function

```
boost::math::concepts::real_concept::real_concept(BOOST_MATH_FLOAT128_TYPE c)
```

AST · строки 88–88

```
88 Инициализирует — : m_value(c)
88 Пустое тело функции.
```

<a id="sym-1686174"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 91 · function

```
boost::math::concepts::real_concept::real_concept(std::float32_t c)
```

AST · строки 91–91

```
91 Инициализирует — : m_value(static_cast<real_concept_base_type>(c))
91 Пустое тело функции.
```

<a id="sym-1686175"></a>

## boost::math::concepts::real_concept::real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 94 · function

```
boost::math::concepts::real_concept::real_concept(std::float64_t c)
```

AST · строки 94–94

```
94 Инициализирует — : m_value(static_cast<real_concept_base_type>(c))
94 Пустое тело функции.
```

<a id="sym-1686176"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 98 · function

```
real_concept & boost::math::concepts::real_concept::operator =(char c)
```

Границы Ctags · строки 98–98

```
98 Записывает в m_value значение c
98 Возвращает *this
```

<a id="sym-1686177"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 99 · function

```
real_concept & boost::math::concepts::real_concept::operator =(unsigned char c)
```

Границы Ctags · строки 99–99

```
99 Записывает в m_value значение c
99 Возвращает *this
```

<a id="sym-1686178"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 100 · function

```
real_concept & boost::math::concepts::real_concept::operator =(signed char c)
```

Границы Ctags · строки 100–100

```
100 Записывает в m_value значение c
100 Возвращает *this
```

<a id="sym-1686179"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 101 · function

```
real_concept & boost::math::concepts::real_concept::operator =(wchar_t c)
```

Границы Ctags · строки 101–101

```
101 Записывает в m_value значение c
101 Возвращает *this
```

<a id="sym-1686180"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 102 · function

```
real_concept & boost::math::concepts::real_concept::operator =(short c)
```

Границы Ctags · строки 102–102

```
102 Записывает в m_value значение c
102 Возвращает *this
```

<a id="sym-1686181"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 103 · function

```
real_concept & boost::math::concepts::real_concept::operator =(unsigned short c)
```

Границы Ctags · строки 103–103

```
103 Записывает в m_value значение c
103 Возвращает *this
```

<a id="sym-1686182"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 104 · function

```
real_concept & boost::math::concepts::real_concept::operator =(int c)
```

Границы Ctags · строки 104–104

```
104 Записывает в m_value значение c
104 Возвращает *this
```

<a id="sym-1686183"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 105 · function

```
real_concept & boost::math::concepts::real_concept::operator =(unsigned int c)
```

Границы Ctags · строки 105–105

```
105 Записывает в m_value значение c
105 Возвращает *this
```

<a id="sym-1686184"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 106 · function

```
real_concept & boost::math::concepts::real_concept::operator =(long c)
```

Границы Ctags · строки 106–106

```
106 Записывает в m_value значение c
106 Возвращает *this
```

<a id="sym-1686185"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 107 · function

```
real_concept & boost::math::concepts::real_concept::operator =(unsigned long c)
```

Границы Ctags · строки 107–107

```
107 Записывает в m_value значение c
107 Возвращает *this
```

<a id="sym-1686186"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 108 · function

```
real_concept & boost::math::concepts::real_concept::operator =(long long c)
```

Границы Ctags · строки 108–108

```
108 Записывает в m_value значение static_cast<real_concept_base_type>(c)
108 Возвращает *this
```

<a id="sym-1686187"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 109 · function

```
real_concept & boost::math::concepts::real_concept::operator =(unsigned long long c)
```

Границы Ctags · строки 109–109

```
109 Записывает в m_value значение static_cast<real_concept_base_type>(c)
109 Возвращает *this
```

<a id="sym-1686188"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 110 · function

```
real_concept & boost::math::concepts::real_concept::operator =(float c)
```

Границы Ctags · строки 110–110

```
110 Записывает в m_value значение c
110 Возвращает *this
```

<a id="sym-1686189"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 111 · function

```
real_concept & boost::math::concepts::real_concept::operator =(double c)
```

Границы Ctags · строки 111–111

```
111 Записывает в m_value значение c
111 Возвращает *this
```

<a id="sym-1686190"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 112 · function

```
real_concept & boost::math::concepts::real_concept::operator =(long double c)
```

Границы Ctags · строки 112–112

```
112 Записывает в m_value значение c
112 Возвращает *this
```

<a id="sym-1686191"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 114 · function

```
real_concept & boost::math::concepts::real_concept::operator =(std::float32_t c)
```

Границы Ctags · строки 114–114

```
114 Записывает в m_value значение c
114 Возвращает *this
```

<a id="sym-1686192"></a>

## boost::math::concepts::real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 117 · function

```
real_concept & boost::math::concepts::real_concept::operator =(std::float64_t c)
```

Границы Ctags · строки 117–117

```
117 Записывает в m_value значение c
117 Возвращает *this
```

<a id="sym-1686193"></a>

## boost::math::concepts::real_concept::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 121 · function

```
real_concept_base_type boost::math::concepts::real_concept::value() const
```

AST · строки 121–121

```
121 Возвращает m_value
```

<a id="sym-1686194"></a>

## boost::math::concepts::real_concept::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 124 · function

```
real_concept & boost::math::concepts::real_concept::operator +=(const real_concept & other)
```

Границы Ctags · строки 124–125

```
125 Обновляет m_value операцией += с other.value()
125 Возвращает *this
```

<a id="sym-1686195"></a>

## boost::math::concepts::real_concept::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 126 · function

```
real_concept & boost::math::concepts::real_concept::operator -=(const real_concept & other)
```

Границы Ctags · строки 126–127

```
127 Обновляет m_value операцией -= с other.value()
127 Возвращает *this
```

<a id="sym-1686196"></a>

## boost::math::concepts::real_concept::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 128 · function

```
real_concept & boost::math::concepts::real_concept::operator *=(const real_concept & other)
```

Границы Ctags · строки 128–129

```
129 Обновляет m_value операцией *= с other.value()
129 Возвращает *this
```

<a id="sym-1686197"></a>

## boost::math::concepts::real_concept::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 130 · function

```
real_concept & boost::math::concepts::real_concept::operator /=(const real_concept & other)
```

Границы Ctags · строки 130–131

```
131 Обновляет m_value операцией /= с other.value()
131 Возвращает *this
```

<a id="sym-1686198"></a>

## boost::math::concepts::real_concept::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 132 · function

```
real_concept boost::math::concepts::real_concept::operator -() const
```

AST · строки 132–133

```
133 Возвращает -m_value
```

<a id="sym-1686199"></a>

## boost::math::concepts::real_concept::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 134 · function

```
real_concept const & boost::math::concepts::real_concept::operator +() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 134–135

```
135 Возвращает *this
```

<a id="sym-1686200"></a>

## boost::math::concepts::real_concept::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 136 · function

```
real_concept & boost::math::concepts::real_concept::operator ++()
```

Границы Ctags · строки 136–137

```
137 Операция — ++m_value
137 Возвращает *this
```

<a id="sym-1686201"></a>

## boost::math::concepts::real_concept::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 138 · function

```
real_concept & boost::math::concepts::real_concept::operator --()
```

Границы Ctags · строки 138–139

```
139 Операция — --m_value
139 Возвращает *this
```

<a id="sym-1686202"></a>

## boost::math::concepts::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 146 · function

```
real_concept boost::math::concepts::operator +(const real_concept & a,const real_concept & b)
```

AST · строки 146–151

```
148 Объявляет — real_concept result(a);
149 Обновляет result операцией += с b
150 Возвращает result
```

<a id="sym-1686203"></a>

## boost::math::concepts::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 152 · function

```
real_concept boost::math::concepts::operator -(const real_concept & a,const real_concept & b)
```

AST · строки 152–157

```
154 Объявляет — real_concept result(a);
155 Обновляет result операцией -= с b
156 Возвращает result
```

<a id="sym-1686204"></a>

## boost::math::concepts::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 158 · function

```
real_concept boost::math::concepts::operator *(const real_concept & a,const real_concept & b)
```

AST · строки 158–163

```
160 Объявляет — real_concept result(a);
161 Обновляет result операцией *= с b
162 Возвращает result
```

<a id="sym-1686205"></a>

## boost::math::concepts::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 164 · function

```
real_concept boost::math::concepts::operator /(const real_concept & a,const real_concept & b)
```

AST · строки 164–169

```
166 Объявляет — real_concept result(a);
167 Обновляет result операцией /= с b
168 Возвращает result
```

<a id="sym-1686206"></a>

## boost::math::concepts::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 172 · function

```
bool boost::math::concepts::operator ==(const real_concept & a,const real_concept & b)
```

AST · строки 172–173

```
173 Возвращает a.value() == b.value()
```

<a id="sym-1686207"></a>

## boost::math::concepts::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 174 · function

```
bool boost::math::concepts::operator !=(const real_concept & a,const real_concept & b)
```

AST · строки 174–175

```
175 Возвращает a.value() != b.value()
```

<a id="sym-1686208"></a>

## boost::math::concepts::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 176 · function

```
bool boost::math::concepts::operator <(const real_concept & a,const real_concept & b)
```

AST · строки 176–177

```
177 Возвращает a.value() < b.value()
```

<a id="sym-1686209"></a>

## boost::math::concepts::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 178 · function

```
bool boost::math::concepts::operator <=(const real_concept & a,const real_concept & b)
```

AST · строки 178–179

```
179 Возвращает a.value() <= b.value()
```

<a id="sym-1686210"></a>

## boost::math::concepts::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 180 · function

```
bool boost::math::concepts::operator >(const real_concept & a,const real_concept & b)
```

AST · строки 180–181

```
181 Возвращает a.value() > b.value()
```

<a id="sym-1686211"></a>

## boost::math::concepts::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 182 · function

```
bool boost::math::concepts::operator >=(const real_concept & a,const real_concept & b)
```

AST · строки 182–183

```
183 Возвращает a.value() >= b.value()
```

<a id="sym-1686212"></a>

## boost::math::concepts::acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 186 · function

```
real_concept boost::math::concepts::acos(real_concept a)
```

AST · строки 186–187

```
187 Возвращает std::acos(a.value())
```

<a id="sym-1686213"></a>

## boost::math::concepts::cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 188 · function

```
real_concept boost::math::concepts::cos(real_concept a)
```

AST · строки 188–189

```
189 Возвращает std::cos(a.value())
```

<a id="sym-1686214"></a>

## boost::math::concepts::asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 190 · function

```
real_concept boost::math::concepts::asin(real_concept a)
```

AST · строки 190–191

```
191 Возвращает std::asin(a.value())
```

<a id="sym-1686215"></a>

## boost::math::concepts::atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 192 · function

```
real_concept boost::math::concepts::atan(real_concept a)
```

AST · строки 192–193

```
193 Возвращает std::atan(a.value())
```

<a id="sym-1686216"></a>

## boost::math::concepts::atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 194 · function

```
real_concept boost::math::concepts::atan2(real_concept a,real_concept b)
```

AST · строки 194–195

```
195 Возвращает std::atan2(a.value(), b.value())
```

<a id="sym-1686217"></a>

## boost::math::concepts::ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 196 · function

```
real_concept boost::math::concepts::ceil(real_concept a)
```

AST · строки 196–197

```
197 Возвращает std::ceil(a.value())
```

<a id="sym-1686218"></a>

## boost::math::concepts::call_fmodl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 205 · function

```
long double boost::math::concepts::call_fmodl(long double a,long double b)
```

Возвращает результат fmodl с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–206

```
206 Возвращает fmodl(a, b)
```

<a id="sym-1686219"></a>

## boost::math::concepts::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 207 · function

```
real_concept boost::math::concepts::fmod(real_concept a,real_concept b)
```

AST · строки 207–208

```
208 Возвращает call_fmodl(a.value(), b.value())
```

<a id="sym-1686220"></a>

## boost::math::concepts::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 210 · function

```
real_concept boost::math::concepts::fmod(real_concept a,real_concept b)
```

AST · строки 210–211

```
211 Возвращает fmodl(a.value(), b.value())
```

<a id="sym-1686221"></a>

## boost::math::concepts::cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 214 · function

```
real_concept boost::math::concepts::cosh(real_concept a)
```

AST · строки 214–215

```
215 Возвращает std::cosh(a.value())
```

<a id="sym-1686222"></a>

## boost::math::concepts::exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 216 · function

```
real_concept boost::math::concepts::exp(real_concept a)
```

AST · строки 216–217

```
217 Возвращает std::exp(a.value())
```

<a id="sym-1686223"></a>

## boost::math::concepts::fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 218 · function

```
real_concept boost::math::concepts::fabs(real_concept a)
```

AST · строки 218–219

```
219 Возвращает std::fabs(a.value())
```

<a id="sym-1686224"></a>

## boost::math::concepts::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 220 · function

```
real_concept boost::math::concepts::abs(real_concept a)
```

AST · строки 220–221

```
221 Возвращает std::abs(a.value())
```

<a id="sym-1686225"></a>

## boost::math::concepts::floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 222 · function

```
real_concept boost::math::concepts::floor(real_concept a)
```

AST · строки 222–223

```
223 Возвращает std::floor(a.value())
```

<a id="sym-1686226"></a>

## boost::math::concepts::modf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 224 · function

```
real_concept boost::math::concepts::modf(real_concept a,real_concept * ipart)
```

AST · строки 224–237

```
226 Ветка препроцессора — #ifdef __MINGW32__
227   Объявляет — real_concept_base_type ip;
228   Объявляет — real_concept_base_type result = boost::math::modf(a.value(), &ip);
229   Записывает в *ipart значение ip
230   Возвращает result
231   Ветка препроцессора — #else
232     Объявляет — real_concept_base_type ip;
233     Объявляет — real_concept_base_type result = std::modf(a.value(), &ip);
234     Записывает в *ipart значение ip
235     Возвращает result
```

<a id="sym-1686227"></a>

## boost::math::concepts::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 238 · function

```
real_concept boost::math::concepts::frexp(real_concept a,int * expon)
```

AST · строки 238–239

```
239 Возвращает std::frexp(a.value(), expon)
```

<a id="sym-1686228"></a>

## boost::math::concepts::ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 240 · function

```
real_concept boost::math::concepts::ldexp(real_concept a,int expon)
```

AST · строки 240–241

```
241 Возвращает std::ldexp(a.value(), expon)
```

<a id="sym-1686229"></a>

## boost::math::concepts::log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 242 · function

```
real_concept boost::math::concepts::log(real_concept a)
```

AST · строки 242–243

```
243 Возвращает std::log(a.value())
```

<a id="sym-1686230"></a>

## boost::math::concepts::log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 244 · function

```
real_concept boost::math::concepts::log10(real_concept a)
```

AST · строки 244–245

```
245 Возвращает std::log10(a.value())
```

<a id="sym-1686231"></a>

## boost::math::concepts::tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 246 · function

```
real_concept boost::math::concepts::tan(real_concept a)
```

AST · строки 246–247

```
247 Возвращает std::tan(a.value())
```

<a id="sym-1686232"></a>

## boost::math::concepts::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 248 · function

```
real_concept boost::math::concepts::pow(real_concept a,real_concept b)
```

AST · строки 248–249

```
249 Возвращает std::pow(a.value(), b.value())
```

<a id="sym-1686233"></a>

## boost::math::concepts::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 251 · function

```
real_concept boost::math::concepts::pow(real_concept a,int b)
```

AST · строки 251–252

```
252 Возвращает std::pow(a.value(), b)
```

<a id="sym-1686234"></a>

## boost::math::concepts::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 254 · function

```
real_concept boost::math::concepts::pow(real_concept a,int b)
```

AST · строки 254–255

```
255 Возвращает std::pow(a.value(), static_cast<real_concept_base_type>(b))
```

<a id="sym-1686235"></a>

## boost::math::concepts::sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 257 · function

```
real_concept boost::math::concepts::sin(real_concept a)
```

AST · строки 257–258

```
258 Возвращает std::sin(a.value())
```

<a id="sym-1686236"></a>

## boost::math::concepts::sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 259 · function

```
real_concept boost::math::concepts::sinh(real_concept a)
```

AST · строки 259–260

```
260 Возвращает std::sinh(a.value())
```

<a id="sym-1686237"></a>

## boost::math::concepts::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 261 · function

```
real_concept boost::math::concepts::sqrt(real_concept a)
```

AST · строки 261–262

```
262 Возвращает std::sqrt(a.value())
```

<a id="sym-1686238"></a>

## boost::math::concepts::tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 263 · function

```
real_concept boost::math::concepts::tanh(real_concept a)
```

AST · строки 263–264

```
264 Возвращает std::tanh(a.value())
```

<a id="sym-1686239"></a>

## boost::math::concepts::asinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 271 · function

```
boost::math::concepts::real_concept boost::math::concepts::asinh(boost::math::concepts::real_concept a)
```

AST · строки 271–274

```
273 Возвращает boost::math::asinh(a.value(), boost::math::policies::make_policy(boost::math::policies::overflow_error<boost::math::policies::ignore_error>()))
```

<a id="sym-1686240"></a>

## boost::math::concepts::acosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 275 · function

```
boost::math::concepts::real_concept boost::math::concepts::acosh(boost::math::concepts::real_concept a)
```

AST · строки 275–278

```
277 Возвращает boost::math::acosh(a.value(), boost::math::policies::make_policy(boost::math::policies::overflow_error<boost::math::policies::ignore_error>()))
```

<a id="sym-1686241"></a>

## boost::math::concepts::atanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 279 · function

```
boost::math::concepts::real_concept boost::math::concepts::atanh(boost::math::concepts::real_concept a)
```

AST · строки 279–282

```
281 Возвращает boost::math::atanh(a.value(), boost::math::policies::make_policy(boost::math::policies::overflow_error<boost::math::policies::ignore_error>()))
```

<a id="sym-1686242"></a>

## boost::math::concepts::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 288 · function

```
int boost::math::concepts::iround(const concepts::real_concept & v,const Policy & pol)
```

AST · строки 288–289

```
289 Возвращает boost::math::iround(v.value(), pol)
```

<a id="sym-1686243"></a>

## boost::math::concepts::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 290 · function

```
int boost::math::concepts::iround(const concepts::real_concept & v)
```

AST · строки 290–291

```
291 Возвращает boost::math::iround(v.value(), policies::policy<>())
```

<a id="sym-1686244"></a>

## boost::math::concepts::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 293 · function

```
long boost::math::concepts::lround(const concepts::real_concept & v,const Policy & pol)
```

AST · строки 293–294

```
294 Возвращает boost::math::lround(v.value(), pol)
```

<a id="sym-1686245"></a>

## boost::math::concepts::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 295 · function

```
long boost::math::concepts::lround(const concepts::real_concept & v)
```

AST · строки 295–296

```
296 Возвращает boost::math::lround(v.value(), policies::policy<>())
```

<a id="sym-1686246"></a>

## boost::math::concepts::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 299 · function

```
long long boost::math::concepts::llround(const concepts::real_concept & v,const Policy & pol)
```

AST · строки 299–300

```
300 Возвращает boost::math::llround(v.value(), pol)
```

<a id="sym-1686247"></a>

## boost::math::concepts::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 301 · function

```
long long boost::math::concepts::llround(const concepts::real_concept & v)
```

AST · строки 301–302

```
302 Возвращает boost::math::llround(v.value(), policies::policy<>())
```

<a id="sym-1686248"></a>

## boost::math::concepts::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 305 · function

```
int boost::math::concepts::itrunc(const concepts::real_concept & v,const Policy & pol)
```

AST · строки 305–306

```
306 Возвращает boost::math::itrunc(v.value(), pol)
```

<a id="sym-1686249"></a>

## boost::math::concepts::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 307 · function

```
int boost::math::concepts::itrunc(const concepts::real_concept & v)
```

AST · строки 307–308

```
308 Возвращает boost::math::itrunc(v.value(), policies::policy<>())
```

<a id="sym-1686250"></a>

## boost::math::concepts::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 310 · function

```
long boost::math::concepts::ltrunc(const concepts::real_concept & v,const Policy & pol)
```

AST · строки 310–311

```
311 Возвращает boost::math::ltrunc(v.value(), pol)
```

<a id="sym-1686251"></a>

## boost::math::concepts::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 312 · function

```
long boost::math::concepts::ltrunc(const concepts::real_concept & v)
```

AST · строки 312–313

```
313 Возвращает boost::math::ltrunc(v.value(), policies::policy<>())
```

<a id="sym-1686252"></a>

## boost::math::concepts::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 316 · function

```
long long boost::math::concepts::lltrunc(const concepts::real_concept & v,const Policy & pol)
```

AST · строки 316–317

```
317 Возвращает boost::math::lltrunc(v.value(), pol)
```

<a id="sym-1686253"></a>

## boost::math::concepts::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 318 · function

```
long long boost::math::concepts::lltrunc(const concepts::real_concept & v)
```

AST · строки 318–319

```
319 Возвращает boost::math::lltrunc(v.value(), policies::policy<>())
```

<a id="sym-1686254"></a>

## boost::math::concepts::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 323 · function

```
std::basic_ostream<charT,traits> & boost::math::concepts::operator <<(std::basic_ostream<charT,traits> & os,const real_concept & a)
```

Границы Ctags · строки 323–326

```
325 Возвращает os << a.value()
```

<a id="sym-1686255"></a>

## boost::math::concepts::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 328 · function

```
std::basic_istream<charT,traits> & boost::math::concepts::operator >>(std::basic_istream<charT,traits> & is,real_concept & a)
```

Границы Ctags · строки 328–334

```
330 Объявляет — real_concept_base_type v;
331 Операция — is >> v
332 Записывает в a значение v
333 Возвращает is
```

<a id="sym-1686256"></a>

## boost::math::tools::make_big_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 342 · function

```
concepts::real_concept boost::math::tools::make_big_value(boost::math::tools::largest_float val,const char *,std::false_type const &,std::false_type const &)
```

AST · строки 342–345

```
344 Возвращает val
```

<a id="sym-1686257"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 348 · function

```
concepts::real_concept boost::math::tools::max_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::real_concept))
```

AST · строки 348–351

```
350 Возвращает max_value<concepts::real_concept_base_type>()
```

<a id="sym-1686258"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 354 · function

```
concepts::real_concept boost::math::tools::min_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::real_concept))
```

AST · строки 354–357

```
356 Возвращает min_value<concepts::real_concept_base_type>()
```

<a id="sym-1686259"></a>

## boost::math::tools::log_max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 360 · function

```
concepts::real_concept boost::math::tools::log_max_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::real_concept))
```

AST · строки 360–363

```
362 Возвращает log_max_value<concepts::real_concept_base_type>()
```

<a id="sym-1686260"></a>

## boost::math::tools::log_min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 366 · function

```
concepts::real_concept boost::math::tools::log_min_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::real_concept))
```

AST · строки 366–369

```
368 Возвращает log_min_value<concepts::real_concept_base_type>()
```

<a id="sym-1686261"></a>

## boost::math::tools::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 372 · function

```
concepts::real_concept boost::math::tools::epsilon(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::real_concept))
```

AST · строки 372–379

```
374 Ветка препроцессора — #ifdef __SUNPRO_CC
375   Возвращает std::numeric_limits<concepts::real_concept_base_type>::epsilon()
376   Ветка препроцессора — #else
377     Возвращает tools::epsilon<concepts::real_concept_base_type>()
```

<a id="sym-1686262"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_concept.hpp, строка 382 · function

```
int boost::math::tools::digits(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::real_concept))
```

AST · строки 382–392

```
386 Возвращает tools::digits<concepts::real_concept_base_type>()
```

<a id="sym-1686263"></a>

## boost::math::concepts::RealTypeConcept::check_binary_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_type_concept.hpp, строка 29 · function

```
void boost::math::concepts::RealTypeConcept::check_binary_ops(Other o) const
```

AST · строки 29–70

```
31 Объявляет — RealType r(o);
32 Записывает в r значение o
33 Обновляет r операцией -= с o
34 Обновляет r операцией += с o
35 Обновляет r операцией *= с o
36 Обновляет r операцией /= с o
37 Записывает в r значение r - o
38 Записывает в r значение o - r
39 Записывает в r значение r + o
40 Записывает в r значение o + r
41 Записывает в r значение o * r
42 Записывает в r значение r * o
43 Записывает в r значение r / o
44 Записывает в r значение o / r
45 Объявляет — bool b;
46 Записывает в b значение r == o
47 Вызывает suppress_unused_variable_warning(b)
48 Записывает в b значение o == r
49 Вызывает suppress_unused_variable_warning(b)
50 Записывает в b значение r != o
51 Вызывает suppress_unused_variable_warning(b)
52 Записывает в b значение o != r
53 Вызывает suppress_unused_variable_warning(b)
54 Записывает в b значение r <= o
55 Вызывает suppress_unused_variable_warning(b)
56 Записывает в b значение o <= r
57 Вызывает suppress_unused_variable_warning(b)
58 Записывает в b значение r >= o
59 Вызывает suppress_unused_variable_warning(b)
60 Записывает в b значение o >= r
61 Вызывает suppress_unused_variable_warning(b)
62 Записывает в b значение r < o
63 Вызывает suppress_unused_variable_warning(b)
64 Записывает в b значение o < r
65 Вызывает suppress_unused_variable_warning(b)
66 Записывает в b значение r > o
67 Вызывает suppress_unused_variable_warning(b)
68 Записывает в b значение o > r
69 Вызывает suppress_unused_variable_warning(b)
```

<a id="sym-1686264"></a>

## boost::math::concepts::RealTypeConcept::constraints

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/real_type_concept.hpp, строка 72 · function

```
void boost::math::concepts::RealTypeConcept::constraints()
```

AST с фрагментами · строки 72–112

```
74 Объявляет — BOOST_MATH_STD_USING RealType r;
77 Вызывает check_binary_ops(r)
78 Вызывает check_binary_ops(0.5f)
79 Вызывает check_binary_ops(0.5)
81 Вызывает check_binary_ops(1)
83 Вызывает check_binary_ops(1L)
85 Вызывает check_binary_ops(1LL)
86 Объявляет — RealType r2 = +r;
87 Записывает в r2 значение -r
89 Записывает в r2 значение fabs(r)
90 Записывает в r2 значение abs(r)
91 Записывает в r2 значение ceil(r)
92 Записывает в r2 значение floor(r)
93 Записывает в r2 значение exp(r)
94 Записывает в r2 значение pow(r, r2)
95 Записывает в r2 значение sqrt(r)
96 Записывает в r2 значение log(r)
97 Записывает в r2 значение cos(r)
98 Записывает в r2 значение sin(r)
99 Записывает в r2 значение tan(r)
100 Записывает в r2 значение asin(r)
101 Записывает в r2 значение acos(r)
102 Записывает в r2 значение atan(r)
103 Объявляет — int i {};
104 Записывает в r2 значение ldexp(r, i)
105 Записывает в r2 значение frexp(r, &i)
106 Записывает в i значение boost::math::tools::digits<RealType>()
107 Записывает в r2 значение boost::math::tools::max_value<RealType>()
108 Записывает в r2 значение boost::math::tools::min_value<RealType>()
109 Записывает в r2 значение boost::math::tools::log_max_value<RealType>()
110 Записывает в r2 значение boost::math::tools::log_min_value<RealType>()
111 Записывает в r2 значение boost::math::tools::epsilon<RealType>()
```

<a id="sym-1686265"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 44 · function

```
boost::math::concepts::std_real_concept::std_real_concept()
```

AST · строки 44–44

```
44 Инициализирует — : m_value(0)
44 Пустое тело функции.
```

<a id="sym-1686266"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 45 · function

```
boost::math::concepts::std_real_concept::std_real_concept(char c)
```

AST · строки 45–45

```
45 Инициализирует — : m_value(c)
45 Пустое тело функции.
```

<a id="sym-1686267"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 47 · function

```
boost::math::concepts::std_real_concept::std_real_concept(wchar_t c)
```

AST · строки 47–47

```
47 Инициализирует — : m_value(c)
47 Пустое тело функции.
```

<a id="sym-1686268"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 49 · function

```
boost::math::concepts::std_real_concept::std_real_concept(unsigned char c)
```

AST · строки 49–49

```
49 Инициализирует — : m_value(c)
49 Пустое тело функции.
```

<a id="sym-1686269"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 50 · function

```
boost::math::concepts::std_real_concept::std_real_concept(signed char c)
```

AST · строки 50–50

```
50 Инициализирует — : m_value(c)
50 Пустое тело функции.
```

<a id="sym-1686270"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 51 · function

```
boost::math::concepts::std_real_concept::std_real_concept(unsigned short c)
```

AST · строки 51–51

```
51 Инициализирует — : m_value(c)
51 Пустое тело функции.
```

<a id="sym-1686271"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 52 · function

```
boost::math::concepts::std_real_concept::std_real_concept(short c)
```

AST · строки 52–52

```
52 Инициализирует — : m_value(c)
52 Пустое тело функции.
```

<a id="sym-1686272"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 53 · function

```
boost::math::concepts::std_real_concept::std_real_concept(unsigned int c)
```

AST · строки 53–53

```
53 Инициализирует — : m_value(c)
53 Пустое тело функции.
```

<a id="sym-1686273"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 54 · function

```
boost::math::concepts::std_real_concept::std_real_concept(int c)
```

AST · строки 54–54

```
54 Инициализирует — : m_value(c)
54 Пустое тело функции.
```

<a id="sym-1686274"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 55 · function

```
boost::math::concepts::std_real_concept::std_real_concept(unsigned long c)
```

AST · строки 55–55

```
55 Инициализирует — : m_value(c)
55 Пустое тело функции.
```

<a id="sym-1686275"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 56 · function

```
boost::math::concepts::std_real_concept::std_real_concept(long c)
```

AST · строки 56–56

```
56 Инициализирует — : m_value(c)
56 Пустое тело функции.
```

<a id="sym-1686276"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 58 · function

```
boost::math::concepts::std_real_concept::std_real_concept(unsigned long long c)
```

AST · строки 58–58

```
58 Инициализирует — : m_value(static_cast<std_real_concept_base_type>(c))
58 Пустое тело функции.
```

<a id="sym-1686277"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 59 · function

```
boost::math::concepts::std_real_concept::std_real_concept(long long c)
```

AST · строки 59–59

```
59 Инициализирует — : m_value(static_cast<std_real_concept_base_type>(c))
59 Пустое тело функции.
```

<a id="sym-1686278"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 61 · function

```
boost::math::concepts::std_real_concept::std_real_concept(unsigned long long c)
```

AST · строки 61–61

```
61 Инициализирует — : m_value(static_cast<std_real_concept_base_type>(c))
61 Пустое тело функции.
```

<a id="sym-1686279"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 62 · function

```
boost::math::concepts::std_real_concept::std_real_concept(long long c)
```

AST · строки 62–62

```
62 Инициализирует — : m_value(static_cast<std_real_concept_base_type>(c))
62 Пустое тело функции.
```

<a id="sym-1686280"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 63 · function

```
boost::math::concepts::std_real_concept::std_real_concept(float c)
```

AST · строки 63–63

```
63 Инициализирует — : m_value(c)
63 Пустое тело функции.
```

<a id="sym-1686281"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 64 · function

```
boost::math::concepts::std_real_concept::std_real_concept(double c)
```

AST · строки 64–64

```
64 Инициализирует — : m_value(c)
64 Пустое тело функции.
```

<a id="sym-1686282"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 65 · function

```
boost::math::concepts::std_real_concept::std_real_concept(long double c)
```

AST · строки 65–65

```
65 Инициализирует — : m_value(c)
65 Пустое тело функции.
```

<a id="sym-1686283"></a>

## boost::math::concepts::std_real_concept::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 67 · function

```
boost::math::concepts::std_real_concept::std_real_concept(BOOST_MATH_FLOAT128_TYPE c)
```

AST · строки 67–67

```
67 Инициализирует — : m_value(c)
67 Пустое тело функции.
```

<a id="sym-1686284"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 71 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(char c)
```

Границы Ctags · строки 71–71

```
71 Записывает в m_value значение c
71 Возвращает *this
```

<a id="sym-1686285"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 72 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(unsigned char c)
```

Границы Ctags · строки 72–72

```
72 Записывает в m_value значение c
72 Возвращает *this
```

<a id="sym-1686286"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 73 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(signed char c)
```

Границы Ctags · строки 73–73

```
73 Записывает в m_value значение c
73 Возвращает *this
```

<a id="sym-1686287"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 75 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(wchar_t c)
```

Границы Ctags · строки 75–75

```
75 Записывает в m_value значение c
75 Возвращает *this
```

<a id="sym-1686288"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 77 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(short c)
```

Границы Ctags · строки 77–77

```
77 Записывает в m_value значение c
77 Возвращает *this
```

<a id="sym-1686289"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 78 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(unsigned short c)
```

Границы Ctags · строки 78–78

```
78 Записывает в m_value значение c
78 Возвращает *this
```

<a id="sym-1686290"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 79 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(int c)
```

Границы Ctags · строки 79–79

```
79 Записывает в m_value значение c
79 Возвращает *this
```

<a id="sym-1686291"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 80 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(unsigned int c)
```

Границы Ctags · строки 80–80

```
80 Записывает в m_value значение c
80 Возвращает *this
```

<a id="sym-1686292"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 81 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(long c)
```

Границы Ctags · строки 81–81

```
81 Записывает в m_value значение c
81 Возвращает *this
```

<a id="sym-1686293"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 82 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(unsigned long c)
```

Границы Ctags · строки 82–82

```
82 Записывает в m_value значение c
82 Возвращает *this
```

<a id="sym-1686294"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 84 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(unsigned long long c)
```

Границы Ctags · строки 84–84

```
84 Записывает в m_value значение static_cast<std_real_concept_base_type>(c)
84 Возвращает *this
```

<a id="sym-1686295"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 85 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(long long c)
```

Границы Ctags · строки 85–85

```
85 Записывает в m_value значение static_cast<std_real_concept_base_type>(c)
85 Возвращает *this
```

<a id="sym-1686296"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 87 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(long long c)
```

Границы Ctags · строки 87–87

```
87 Записывает в m_value значение static_cast<std_real_concept_base_type>(c)
87 Возвращает *this
```

<a id="sym-1686297"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 88 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(unsigned long long c)
```

Границы Ctags · строки 88–88

```
88 Записывает в m_value значение static_cast<std_real_concept_base_type>(c)
88 Возвращает *this
```

<a id="sym-1686298"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 90 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(float c)
```

Границы Ctags · строки 90–90

```
90 Записывает в m_value значение c
90 Возвращает *this
```

<a id="sym-1686299"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 91 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(double c)
```

Границы Ctags · строки 91–91

```
91 Записывает в m_value значение c
91 Возвращает *this
```

<a id="sym-1686300"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 92 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(long double c)
```

Границы Ctags · строки 92–92

```
92 Записывает в m_value значение c
92 Возвращает *this
```

<a id="sym-1686301"></a>

## boost::math::concepts::std_real_concept::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 94 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator =(BOOST_MATH_FLOAT128_TYPE c)
```

Границы Ctags · строки 94–94

```
94 Записывает в m_value значение c
94 Возвращает *this
```

<a id="sym-1686302"></a>

## boost::math::concepts::std_real_concept::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 98 · function

```
std_real_concept_base_type boost::math::concepts::std_real_concept::value() const
```

AST · строки 98–98

```
98 Возвращает m_value
```

<a id="sym-1686303"></a>

## boost::math::concepts::std_real_concept::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 101 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator +=(const std_real_concept & other)
```

Границы Ctags · строки 101–102

```
102 Обновляет m_value операцией += с other.value()
102 Возвращает *this
```

<a id="sym-1686304"></a>

## boost::math::concepts::std_real_concept::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 103 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator -=(const std_real_concept & other)
```

Границы Ctags · строки 103–104

```
104 Обновляет m_value операцией -= с other.value()
104 Возвращает *this
```

<a id="sym-1686305"></a>

## boost::math::concepts::std_real_concept::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 105 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator *=(const std_real_concept & other)
```

Границы Ctags · строки 105–106

```
106 Обновляет m_value операцией *= с other.value()
106 Возвращает *this
```

<a id="sym-1686306"></a>

## boost::math::concepts::std_real_concept::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 107 · function

```
std_real_concept & boost::math::concepts::std_real_concept::operator /=(const std_real_concept & other)
```

Границы Ctags · строки 107–108

```
108 Обновляет m_value операцией /= с other.value()
108 Возвращает *this
```

<a id="sym-1686307"></a>

## boost::math::concepts::std_real_concept::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 109 · function

```
std_real_concept boost::math::concepts::std_real_concept::operator -() const
```

AST · строки 109–110

```
110 Возвращает -m_value
```

<a id="sym-1686308"></a>

## boost::math::concepts::std_real_concept::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 111 · function

```
std_real_concept const & boost::math::concepts::std_real_concept::operator +() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 111–112

```
112 Возвращает *this
```

<a id="sym-1686309"></a>

## boost::math::concepts::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 119 · function

```
std_real_concept boost::math::concepts::operator +(const std_real_concept & a,const std_real_concept & b)
```

AST · строки 119–124

```
121 Объявляет — std_real_concept result(a);
122 Обновляет result операцией += с b
123 Возвращает result
```

<a id="sym-1686310"></a>

## boost::math::concepts::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 125 · function

```
std_real_concept boost::math::concepts::operator -(const std_real_concept & a,const std_real_concept & b)
```

AST · строки 125–130

```
127 Объявляет — std_real_concept result(a);
128 Обновляет result операцией -= с b
129 Возвращает result
```

<a id="sym-1686311"></a>

## boost::math::concepts::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 131 · function

```
std_real_concept boost::math::concepts::operator *(const std_real_concept & a,const std_real_concept & b)
```

AST · строки 131–136

```
133 Объявляет — std_real_concept result(a);
134 Обновляет result операцией *= с b
135 Возвращает result
```

<a id="sym-1686312"></a>

## boost::math::concepts::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 137 · function

```
std_real_concept boost::math::concepts::operator /(const std_real_concept & a,const std_real_concept & b)
```

AST · строки 137–142

```
139 Объявляет — std_real_concept result(a);
140 Обновляет result операцией /= с b
141 Возвращает result
```

<a id="sym-1686313"></a>

## boost::math::concepts::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 145 · function

```
bool boost::math::concepts::operator ==(const std_real_concept & a,const std_real_concept & b)
```

AST · строки 145–146

```
146 Возвращает a.value() == b.value()
```

<a id="sym-1686314"></a>

## boost::math::concepts::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 147 · function

```
bool boost::math::concepts::operator !=(const std_real_concept & a,const std_real_concept & b)
```

AST · строки 147–148

```
148 Возвращает a.value() != b.value()
```

<a id="sym-1686315"></a>

## boost::math::concepts::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 149 · function

```
bool boost::math::concepts::operator <(const std_real_concept & a,const std_real_concept & b)
```

AST · строки 149–150

```
150 Возвращает a.value() < b.value()
```

<a id="sym-1686316"></a>

## boost::math::concepts::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 151 · function

```
bool boost::math::concepts::operator <=(const std_real_concept & a,const std_real_concept & b)
```

AST · строки 151–152

```
152 Возвращает a.value() <= b.value()
```

<a id="sym-1686317"></a>

## boost::math::concepts::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 153 · function

```
bool boost::math::concepts::operator >(const std_real_concept & a,const std_real_concept & b)
```

AST · строки 153–154

```
154 Возвращает a.value() > b.value()
```

<a id="sym-1686318"></a>

## boost::math::concepts::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 155 · function

```
bool boost::math::concepts::operator >=(const std_real_concept & a,const std_real_concept & b)
```

AST · строки 155–156

```
156 Возвращает a.value() >= b.value()
```

<a id="sym-1686319"></a>

## std::acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 165 · function

```
boost::math::concepts::std_real_concept std::acos(boost::math::concepts::std_real_concept a)
```

AST · строки 165–166

```
166 Возвращает std::acos(a.value())
```

<a id="sym-1686320"></a>

## std::cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 167 · function

```
boost::math::concepts::std_real_concept std::cos(boost::math::concepts::std_real_concept a)
```

AST · строки 167–168

```
168 Возвращает std::cos(a.value())
```

<a id="sym-1686321"></a>

## std::asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 169 · function

```
boost::math::concepts::std_real_concept std::asin(boost::math::concepts::std_real_concept a)
```

AST · строки 169–170

```
170 Возвращает std::asin(a.value())
```

<a id="sym-1686322"></a>

## std::atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 171 · function

```
boost::math::concepts::std_real_concept std::atan(boost::math::concepts::std_real_concept a)
```

AST · строки 171–172

```
172 Возвращает std::atan(a.value())
```

<a id="sym-1686323"></a>

## std::atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 173 · function

```
boost::math::concepts::std_real_concept std::atan2(boost::math::concepts::std_real_concept a,boost::math::concepts::std_real_concept b)
```

AST · строки 173–174

```
174 Возвращает std::atan2(a.value(), b.value())
```

<a id="sym-1686324"></a>

## std::ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 175 · function

```
boost::math::concepts::std_real_concept std::ceil(boost::math::concepts::std_real_concept a)
```

AST · строки 175–176

```
176 Возвращает std::ceil(a.value())
```

<a id="sym-1686325"></a>

## std::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 178 · function

```
boost::math::concepts::std_real_concept std::fmod(boost::math::concepts::std_real_concept a,boost::math::concepts::std_real_concept b)
```

AST · строки 178–179

```
179 Возвращает fmodl(a.value(), b.value())
```

<a id="sym-1686326"></a>

## std::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 181 · function

```
boost::math::concepts::std_real_concept std::fmod(boost::math::concepts::std_real_concept a,boost::math::concepts::std_real_concept b)
```

AST · строки 181–182

```
182 Возвращает std::fmod(a.value(), b.value())
```

<a id="sym-1686327"></a>

## std::cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 184 · function

```
boost::math::concepts::std_real_concept std::cosh(boost::math::concepts::std_real_concept a)
```

AST · строки 184–185

```
185 Возвращает std::cosh(a.value())
```

<a id="sym-1686328"></a>

## std::exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 186 · function

```
boost::math::concepts::std_real_concept std::exp(boost::math::concepts::std_real_concept a)
```

AST · строки 186–187

```
187 Возвращает std::exp(a.value())
```

<a id="sym-1686329"></a>

## std::fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 188 · function

```
boost::math::concepts::std_real_concept std::fabs(boost::math::concepts::std_real_concept a)
```

AST · строки 188–189

```
189 Возвращает std::fabs(a.value())
```

<a id="sym-1686330"></a>

## std::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 190 · function

```
boost::math::concepts::std_real_concept std::abs(boost::math::concepts::std_real_concept a)
```

AST · строки 190–191

```
191 Возвращает std::abs(a.value())
```

<a id="sym-1686331"></a>

## std::floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 192 · function

```
boost::math::concepts::std_real_concept std::floor(boost::math::concepts::std_real_concept a)
```

AST · строки 192–193

```
193 Возвращает std::floor(a.value())
```

<a id="sym-1686332"></a>

## std::modf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 194 · function

```
boost::math::concepts::std_real_concept std::modf(boost::math::concepts::std_real_concept a,boost::math::concepts::std_real_concept * ipart)
```

AST · строки 194–200

```
196 Объявляет — boost::math::concepts::std_real_concept_base_type ip;
197 Объявляет — boost::math::concepts::std_real_concept_base_type result = std::modf(a.value(), &ip);
198 Записывает в *ipart значение ip
199 Возвращает result
```

<a id="sym-1686333"></a>

## std::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 201 · function

```
boost::math::concepts::std_real_concept std::frexp(boost::math::concepts::std_real_concept a,int * expon)
```

AST · строки 201–202

```
202 Возвращает std::frexp(a.value(), expon)
```

<a id="sym-1686334"></a>

## std::ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 203 · function

```
boost::math::concepts::std_real_concept std::ldexp(boost::math::concepts::std_real_concept a,int expon)
```

AST · строки 203–204

```
204 Возвращает std::ldexp(a.value(), expon)
```

<a id="sym-1686335"></a>

## std::log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 205 · function

```
boost::math::concepts::std_real_concept std::log(boost::math::concepts::std_real_concept a)
```

AST · строки 205–206

```
206 Возвращает std::log(a.value())
```

<a id="sym-1686336"></a>

## std::log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 207 · function

```
boost::math::concepts::std_real_concept std::log10(boost::math::concepts::std_real_concept a)
```

AST · строки 207–208

```
208 Возвращает std::log10(a.value())
```

<a id="sym-1686337"></a>

## std::tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 209 · function

```
boost::math::concepts::std_real_concept std::tan(boost::math::concepts::std_real_concept a)
```

AST · строки 209–210

```
210 Возвращает std::tan(a.value())
```

<a id="sym-1686338"></a>

## std::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 211 · function

```
boost::math::concepts::std_real_concept std::pow(boost::math::concepts::std_real_concept a,boost::math::concepts::std_real_concept b)
```

AST · строки 211–212

```
212 Возвращает std::pow(a.value(), b.value())
```

<a id="sym-1686339"></a>

## std::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 214 · function

```
boost::math::concepts::std_real_concept std::pow(boost::math::concepts::std_real_concept a,int b)
```

AST · строки 214–215

```
215 Возвращает std::pow(a.value(), b)
```

<a id="sym-1686340"></a>

## std::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 217 · function

```
boost::math::concepts::std_real_concept std::pow(boost::math::concepts::std_real_concept a,int b)
```

AST · строки 217–218

```
218 Возвращает std::pow(a.value(), static_cast<long double>(b))
```

<a id="sym-1686341"></a>

## std::sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 220 · function

```
boost::math::concepts::std_real_concept std::sin(boost::math::concepts::std_real_concept a)
```

AST · строки 220–221

```
221 Возвращает std::sin(a.value())
```

<a id="sym-1686342"></a>

## std::sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 222 · function

```
boost::math::concepts::std_real_concept std::sinh(boost::math::concepts::std_real_concept a)
```

AST · строки 222–223

```
223 Возвращает std::sinh(a.value())
```

<a id="sym-1686343"></a>

## std::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 224 · function

```
boost::math::concepts::std_real_concept std::sqrt(boost::math::concepts::std_real_concept a)
```

AST · строки 224–225

```
225 Возвращает std::sqrt(a.value())
```

<a id="sym-1686344"></a>

## std::tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 226 · function

```
boost::math::concepts::std_real_concept std::tanh(boost::math::concepts::std_real_concept a)
```

AST · строки 226–227

```
227 Возвращает std::tanh(a.value())
```

<a id="sym-1686345"></a>

## std::boost::math::concepts::std_real_concept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 228 · function

```
std::boost::math::concepts::std_real_concept(nextafter)
```

Границы Ctags · строки 228–229

```
229 Возвращает (boost::math::nextafter)(a, b)
```

<a id="sym-1686346"></a>

## std::asinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 234 · function

```
boost::math::concepts::std_real_concept std::asinh(boost::math::concepts::std_real_concept a)
```

AST · строки 234–235

```
235 Возвращает std::asinh(a.value())
```

<a id="sym-1686347"></a>

## std::acosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 236 · function

```
boost::math::concepts::std_real_concept std::acosh(boost::math::concepts::std_real_concept a)
```

AST · строки 236–237

```
237 Возвращает std::acosh(a.value())
```

<a id="sym-1686348"></a>

## std::atanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 238 · function

```
boost::math::concepts::std_real_concept std::atanh(boost::math::concepts::std_real_concept a)
```

AST · строки 238–239

```
239 Возвращает std::atanh(a.value())
```

<a id="sym-1686349"></a>

## std::log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 244 · function

```
boost::math::concepts::std_real_concept std::log2(boost::math::concepts::std_real_concept a)
```

AST · строки 244–245

```
245 Возвращает std::log2(a.value())
```

<a id="sym-1686350"></a>

## std::ilogb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 246 · function

```
int std::ilogb(boost::math::concepts::std_real_concept a)
```

AST · строки 246–247

```
247 Возвращает std::ilogb(a.value())
```

<a id="sym-1686351"></a>

## boost::math::concepts::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 263 · function

```
int boost::math::concepts::iround(const concepts::std_real_concept & v,const Policy & pol)
```

AST · строки 263–266

```
265 Возвращает boost::math::iround(v.value(), pol)
```

<a id="sym-1686352"></a>

## boost::math::concepts::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 267 · function

```
int boost::math::concepts::iround(const concepts::std_real_concept & v)
```

AST · строки 267–270

```
269 Возвращает boost::math::iround(v.value(), policies::policy<>())
```

<a id="sym-1686353"></a>

## boost::math::concepts::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 273 · function

```
long boost::math::concepts::lround(const concepts::std_real_concept & v,const Policy & pol)
```

AST · строки 273–276

```
275 Возвращает boost::math::lround(v.value(), pol)
```

<a id="sym-1686354"></a>

## boost::math::concepts::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 277 · function

```
long boost::math::concepts::lround(const concepts::std_real_concept & v)
```

AST · строки 277–280

```
279 Возвращает boost::math::lround(v.value(), policies::policy<>())
```

<a id="sym-1686355"></a>

## boost::math::concepts::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 283 · function

```
long long boost::math::concepts::llround(const concepts::std_real_concept & v,const Policy & pol)
```

AST · строки 283–286

```
285 Возвращает boost::math::llround(v.value(), pol)
```

<a id="sym-1686356"></a>

## boost::math::concepts::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 287 · function

```
long long boost::math::concepts::llround(const concepts::std_real_concept & v)
```

AST · строки 287–290

```
289 Возвращает boost::math::llround(v.value(), policies::policy<>())
```

<a id="sym-1686357"></a>

## boost::math::concepts::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 293 · function

```
int boost::math::concepts::itrunc(const concepts::std_real_concept & v,const Policy & pol)
```

AST · строки 293–296

```
295 Возвращает boost::math::itrunc(v.value(), pol)
```

<a id="sym-1686358"></a>

## boost::math::concepts::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 297 · function

```
int boost::math::concepts::itrunc(const concepts::std_real_concept & v)
```

AST · строки 297–300

```
299 Возвращает boost::math::itrunc(v.value(), policies::policy<>())
```

<a id="sym-1686359"></a>

## boost::math::concepts::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 303 · function

```
long boost::math::concepts::ltrunc(const concepts::std_real_concept & v,const Policy & pol)
```

AST · строки 303–306

```
305 Возвращает boost::math::ltrunc(v.value(), pol)
```

<a id="sym-1686360"></a>

## boost::math::concepts::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 307 · function

```
long boost::math::concepts::ltrunc(const concepts::std_real_concept & v)
```

AST · строки 307–310

```
309 Возвращает boost::math::ltrunc(v.value(), policies::policy<>())
```

<a id="sym-1686361"></a>

## boost::math::concepts::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 313 · function

```
long long boost::math::concepts::lltrunc(const concepts::std_real_concept & v,const Policy & pol)
```

AST · строки 313–316

```
315 Возвращает boost::math::lltrunc(v.value(), pol)
```

<a id="sym-1686362"></a>

## boost::math::concepts::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 317 · function

```
long long boost::math::concepts::lltrunc(const concepts::std_real_concept & v)
```

AST · строки 317–320

```
319 Возвращает boost::math::lltrunc(v.value(), policies::policy<>())
```

<a id="sym-1686363"></a>

## boost::math::concepts::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 324 · function

```
std::basic_ostream<charT,traits> & boost::math::concepts::operator <<(std::basic_ostream<charT,traits> & os,const std_real_concept & a)
```

Границы Ctags · строки 324–327

```
326 Возвращает os << a.value()
```

<a id="sym-1686364"></a>

## boost::math::concepts::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 329 · function

```
std::basic_istream<charT,traits> & boost::math::concepts::operator >>(std::basic_istream<charT,traits> & is,std_real_concept & a)
```

Границы Ctags · строки 329–344

```
331 Ветка препроцессора — #if defined(__SGI_STL_PORT) || defined(_RWSTD_VER) || defined(__LIBCOMO__) || defined(_LIBCPP_VERSION)
332   Объявляет — std::string s;
333   Объявляет — std_real_concept_base_type d;
334   Операция — is >> s
335   Вызывает std::sscanf(s.c_str(), "%Lf", &d)
336   Записывает в a значение d
337   Возвращает is
338   Ветка препроцессора — #else
339     Объявляет — std_real_concept_base_type v;
340     Операция — is >> v
341     Записывает в a значение v
342     Возвращает is
```

<a id="sym-1686365"></a>

## boost::math::tools::make_big_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 356 · function

```
concepts::std_real_concept boost::math::tools::make_big_value(boost::math::tools::largest_float val,const char *,std::false_type const &,std::false_type const &)
```

AST · строки 356–359

```
358 Возвращает val
```

<a id="sym-1686366"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 362 · function

```
concepts::std_real_concept boost::math::tools::max_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::std_real_concept))
```

AST · строки 362–365

```
364 Возвращает max_value<concepts::std_real_concept_base_type>()
```

<a id="sym-1686367"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 368 · function

```
concepts::std_real_concept boost::math::tools::min_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::std_real_concept))
```

AST · строки 368–371

```
370 Возвращает min_value<concepts::std_real_concept_base_type>()
```

<a id="sym-1686368"></a>

## boost::math::tools::log_max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 374 · function

```
concepts::std_real_concept boost::math::tools::log_max_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::std_real_concept))
```

AST · строки 374–377

```
376 Возвращает log_max_value<concepts::std_real_concept_base_type>()
```

<a id="sym-1686369"></a>

## boost::math::tools::log_min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 380 · function

```
concepts::std_real_concept boost::math::tools::log_min_value(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::std_real_concept))
```

AST · строки 380–383

```
382 Возвращает log_min_value<concepts::std_real_concept_base_type>()
```

<a id="sym-1686370"></a>

## boost::math::tools::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 386 · function

```
concepts::std_real_concept boost::math::tools::epsilon(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::std_real_concept))
```

AST · строки 386–389

```
388 Возвращает tools::epsilon<concepts::std_real_concept_base_type>()
```

<a id="sym-1686371"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 392 · function

```
int boost::math::tools::digits(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (concepts::std_real_concept))
```

AST · строки 392–396

```
395 Возвращает digits<concepts::std_real_concept_base_type>()
```

<a id="sym-1686372"></a>

## boost::math::tools::real_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/concepts/std_real_concept.hpp, строка 399 · function

```
double boost::math::tools::real_cast(concepts::std_real_concept r)
```

AST · строки 399–402

```
401 Возвращает static_cast<double>(r.value())
```

<a id="sym-1686373"></a>

## boost::math::constants::detail::constant_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 16 · function

```
T boost::math::constants::detail::constant_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 16–67

```
18 Объявляет — BOOST_MATH_STD_USING return ldexp(acos(T(0)), 1);
```

<a id="sym-1686374"></a>

## boost::math::constants::detail::constant_two_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 71 · function

```
T boost::math::constants::detail::constant_two_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 71–74

```
73 Возвращает 2 * pi<T, policies::policy<policies::digits2<N> > >()
```

<a id="sym-1686375"></a>

## boost::math::constants::detail::constant_two_div_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 78 · function

```
T boost::math::constants::detail::constant_two_div_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 78–81

```
80 Возвращает 2 / pi<T, policies::policy<policies::digits2<N> > >()
```

<a id="sym-1686376"></a>

## boost::math::constants::detail::constant_root_two_div_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 85 · function

```
T boost::math::constants::detail::constant_root_two_div_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 85–89

```
87 Объявляет — BOOST_MATH_STD_USING return sqrt((2 / pi<T, policies::policy<policies::digits2<N> > >()));
```

<a id="sym-1686377"></a>

## boost::math::constants::detail::constant_one_div_two_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 93 · function

```
T boost::math::constants::detail::constant_one_div_two_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 93–96

```
95 Возвращает 1 / two_pi<T, policies::policy<policies::digits2<N> > >()
```

<a id="sym-1686378"></a>

## boost::math::constants::detail::constant_root_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 100 · function

```
T boost::math::constants::detail::constant_root_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 100–104

```
102 Объявляет — BOOST_MATH_STD_USING return sqrt(pi<T, policies::policy<policies::digits2<N> > >());
```

<a id="sym-1686379"></a>

## boost::math::constants::detail::constant_root_half_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 108 · function

```
T boost::math::constants::detail::constant_root_half_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 108–112

```
110 Объявляет — BOOST_MATH_STD_USING return sqrt(pi<T, policies::policy<policies::digits2<N> > >() / 2);
```

<a id="sym-1686380"></a>

## boost::math::constants::detail::constant_root_two_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 116 · function

```
T boost::math::constants::detail::constant_root_two_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 116–120

```
118 Объявляет — BOOST_MATH_STD_USING return sqrt(two_pi<T, policies::policy<policies::digits2<N> > >());
```

<a id="sym-1686381"></a>

## boost::math::constants::detail::constant_log_root_two_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 124 · function

```
T boost::math::constants::detail::constant_log_root_two_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 124–128

```
126 Объявляет — BOOST_MATH_STD_USING return log(root_two_pi<T, policies::policy<policies::digits2<N> > >());
```

<a id="sym-1686382"></a>

## boost::math::constants::detail::constant_root_ln_four::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 132 · function

```
T boost::math::constants::detail::constant_root_ln_four::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 132–136

```
134 Объявляет — BOOST_MATH_STD_USING return sqrt(log(static_cast<T>(4)));
```

<a id="sym-1686383"></a>

## boost::math::constants::detail::constant_e::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 140 · function

```
T boost::math::constants::detail::constant_e::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 140–149

```
147 Объявляет — BOOST_MATH_STD_USING return exp(static_cast<T>(1));
```

<a id="sym-1686384"></a>

## boost::math::constants::detail::constant_half::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 153 · function

```
T boost::math::constants::detail::constant_half::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 153–156

```
155 Возвращает static_cast<T>(1) / static_cast<T>(2)
```

<a id="sym-1686385"></a>

## boost::math::constants::detail::constant_euler::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 160 · function

```
T boost::math::constants::detail::constant_euler::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,M>)))
```

AST с фрагментами · строки 160–191

```
162 Объявляет — BOOST_MATH_STD_USING // // This is the method described in: // "Some New Algorithms for High-Precision Computation of Euler's Constant" // Richard P Brent and Edwin M McMillan. // Mathematics of Computation, Volume 34, Number 149, Jan 1980, pages 305-312. // See equation 17 with p = 2. // T n = 3 + (M ? (std::min)(M, tools::digits<T>()) : tools::digits<T>()) / 4;
171 Объявляет — T lim = M ? ldexp(T(1), 1 - (std::min)(M, tools::digits<T>())) : tools::epsilon<T>();
172 Объявляет — T lnn = log(n);
173 Объявляет — T term = 1;
174 Объявляет — T N = -lnn;
175 Объявляет — T D = 1;
176 Объявляет — T Hk = 0;
177 Объявляет — T one = 1;
179 Цикл — for(unsigned k = 1;; ++k)
181   Обновляет term операцией *= с n * n
182   Обновляет term операцией /= с k * k
183   Обновляет Hk операцией += с one / k
184   Обновляет N операцией += с term * (Hk - lnn)
185   Обновляет D операцией += с term
187   Если (term < D * lim)
188     Выходит из ближайшего цикла или switch — break;
190 Возвращает N / D
```

<a id="sym-1686386"></a>

## boost::math::constants::detail::constant_euler_sqr::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 195 · function

```
T boost::math::constants::detail::constant_euler_sqr::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 195–200

```
197 Объявляет — BOOST_MATH_STD_USING return euler<T, policies::policy<policies::digits2<N> > >()
199 Операция — * euler<T, policies::policy<policies::digits2<N> > >()
```

<a id="sym-1686387"></a>

## boost::math::constants::detail::constant_one_div_euler::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 204 · function

```
T boost::math::constants::detail::constant_one_div_euler::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 204–209

```
206 Объявляет — BOOST_MATH_STD_USING return static_cast<T>(1) / euler<T, policies::policy<policies::digits2<N> > >();
```

<a id="sym-1686388"></a>

## boost::math::constants::detail::constant_root_two::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 214 · function

```
T boost::math::constants::detail::constant_root_two::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 214–218

```
216 Объявляет — BOOST_MATH_STD_USING return sqrt(static_cast<T>(2));
```

<a id="sym-1686389"></a>

## boost::math::constants::detail::constant_root_three::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 223 · function

```
T boost::math::constants::detail::constant_root_three::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 223–227

```
225 Объявляет — BOOST_MATH_STD_USING return sqrt(static_cast<T>(3));
```

<a id="sym-1686390"></a>

## boost::math::constants::detail::constant_half_root_two::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 231 · function

```
T boost::math::constants::detail::constant_half_root_two::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 231–235

```
233 Объявляет — BOOST_MATH_STD_USING return sqrt(static_cast<T>(2)) / 2;
```

<a id="sym-1686391"></a>

## boost::math::constants::detail::constant_ln_two::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 239 · function

```
T boost::math::constants::detail::constant_ln_two::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 239–248

```
246 Объявляет — BOOST_MATH_STD_USING return log(static_cast<T>(2));
```

<a id="sym-1686392"></a>

## boost::math::constants::detail::constant_ln_ten::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 252 · function

```
T boost::math::constants::detail::constant_ln_ten::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 252–256

```
254 Объявляет — BOOST_MATH_STD_USING return log(static_cast<T>(10));
```

<a id="sym-1686393"></a>

## boost::math::constants::detail::constant_ln_ln_two::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 260 · function

```
T boost::math::constants::detail::constant_ln_ln_two::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 260–264

```
262 Объявляет — BOOST_MATH_STD_USING return log(log(static_cast<T>(2)));
```

<a id="sym-1686394"></a>

## boost::math::constants::detail::constant_third::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 268 · function

```
T boost::math::constants::detail::constant_third::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 268–272

```
270 Объявляет — BOOST_MATH_STD_USING return static_cast<T>(1) / static_cast<T>(3);
```

<a id="sym-1686395"></a>

## boost::math::constants::detail::constant_twothirds::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 276 · function

```
T boost::math::constants::detail::constant_twothirds::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 276–280

```
278 Объявляет — BOOST_MATH_STD_USING return static_cast<T>(2) / static_cast<T>(3);
```

<a id="sym-1686396"></a>

## boost::math::constants::detail::constant_two_thirds::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 284 · function

```
T boost::math::constants::detail::constant_two_thirds::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 284–288

```
286 Объявляет — BOOST_MATH_STD_USING return static_cast<T>(2) / static_cast<T>(3);
```

<a id="sym-1686397"></a>

## boost::math::constants::detail::constant_three_quarters::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 292 · function

```
T boost::math::constants::detail::constant_three_quarters::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 292–296

```
294 Объявляет — BOOST_MATH_STD_USING return static_cast<T>(3) / static_cast<T>(4);
```

<a id="sym-1686398"></a>

## boost::math::constants::detail::constant_sixth::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 300 · function

```
T boost::math::constants::detail::constant_sixth::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 300–304

```
302 Объявляет — BOOST_MATH_STD_USING return static_cast<T>(1) / static_cast<T>(6);
```

<a id="sym-1686399"></a>

## boost::math::constants::detail::constant_pi_minus_three::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 309 · function

```
T boost::math::constants::detail::constant_pi_minus_three::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 309–312

```
311 Возвращает pi<T, policies::policy<policies::digits2<N> > >() - static_cast<T>(3)
```

<a id="sym-1686400"></a>

## boost::math::constants::detail::constant_four_minus_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 316 · function

```
T boost::math::constants::detail::constant_four_minus_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 316–319

```
318 Возвращает static_cast<T>(4) - pi<T, policies::policy<policies::digits2<N> > >()
```

<a id="sym-1686401"></a>

## boost::math::constants::detail::constant_exp_minus_half::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 323 · function

```
T boost::math::constants::detail::constant_exp_minus_half::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 323–327

```
325 Объявляет — BOOST_MATH_STD_USING return exp(static_cast<T>(-0.5));
```

<a id="sym-1686402"></a>

## boost::math::constants::detail::constant_exp_minus_one::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 331 · function

```
T boost::math::constants::detail::constant_exp_minus_one::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 331–335

```
333 Объявляет — BOOST_MATH_STD_USING return exp(static_cast<T>(-1.));
```

<a id="sym-1686403"></a>

## boost::math::constants::detail::constant_one_div_root_two::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 339 · function

```
T boost::math::constants::detail::constant_one_div_root_two::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 339–342

```
341 Возвращает static_cast<T>(1) / root_two<T, policies::policy<policies::digits2<N> > >()
```

<a id="sym-1686404"></a>

## boost::math::constants::detail::constant_one_div_root_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 346 · function

```
T boost::math::constants::detail::constant_one_div_root_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 346–349

```
348 Возвращает static_cast<T>(1) / root_pi<T, policies::policy<policies::digits2<N> > >()
```

<a id="sym-1686405"></a>

## boost::math::constants::detail::constant_one_div_root_two_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 353 · function

```
T boost::math::constants::detail::constant_one_div_root_two_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 353–356

```
355 Возвращает static_cast<T>(1) / root_two_pi<T, policies::policy<policies::digits2<N> > >()
```

<a id="sym-1686406"></a>

## boost::math::constants::detail::constant_root_one_div_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 360 · function

```
T boost::math::constants::detail::constant_root_one_div_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 360–364

```
362 Объявляет — BOOST_MATH_STD_USING return sqrt(static_cast<T>(1) / pi<T, policies::policy<policies::digits2<N> > >());
```

<a id="sym-1686407"></a>

## boost::math::constants::detail::constant_four_thirds_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 368 · function

```
T boost::math::constants::detail::constant_four_thirds_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 368–372

```
370 Объявляет — BOOST_MATH_STD_USING return pi<T, policies::policy<policies::digits2<N> > >()
371 Операция — * static_cast<T>(4) / static_cast<T>(3)
```

<a id="sym-1686408"></a>

## boost::math::constants::detail::constant_half_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 376 · function

```
T boost::math::constants::detail::constant_half_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 376–380

```
378 Объявляет — BOOST_MATH_STD_USING return pi<T, policies::policy<policies::digits2<N> > >() / static_cast<T>(2);
```

<a id="sym-1686409"></a>

## boost::math::constants::detail::constant_third_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 384 · function

```
T boost::math::constants::detail::constant_third_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 384–388

```
386 Объявляет — BOOST_MATH_STD_USING return pi<T, policies::policy<policies::digits2<N> > >() / static_cast<T>(3);
```

<a id="sym-1686410"></a>

## boost::math::constants::detail::constant_sixth_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 392 · function

```
T boost::math::constants::detail::constant_sixth_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 392–396

```
394 Объявляет — BOOST_MATH_STD_USING return pi<T, policies::policy<policies::digits2<N> > >() / static_cast<T>(6);
```

<a id="sym-1686411"></a>

## boost::math::constants::detail::constant_two_thirds_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 400 · function

```
T boost::math::constants::detail::constant_two_thirds_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 400–404

```
402 Объявляет — BOOST_MATH_STD_USING return pi<T, policies::policy<policies::digits2<N> > >()
403 Операция — * static_cast<T>(2) / static_cast<T>(3)
```

<a id="sym-1686412"></a>

## boost::math::constants::detail::constant_three_quarters_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 408 · function

```
T boost::math::constants::detail::constant_three_quarters_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 408–412

```
410 Объявляет — BOOST_MATH_STD_USING return pi<T, policies::policy<policies::digits2<N> > >()
411 Операция — * static_cast<T>(3) / static_cast<T>(4)
```

<a id="sym-1686413"></a>

## boost::math::constants::detail::constant_pi_pow_e::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 416 · function

```
T boost::math::constants::detail::constant_pi_pow_e::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 416–420

```
418 Объявляет — BOOST_MATH_STD_USING return pow(pi<T, policies::policy<policies::digits2<N> > >(), e<T, policies::policy<policies::digits2<N> > >());
```

<a id="sym-1686414"></a>

## boost::math::constants::detail::constant_pi_sqr::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 424 · function

```
T boost::math::constants::detail::constant_pi_sqr::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 424–429

```
426 Объявляет — BOOST_MATH_STD_USING return pi<T, policies::policy<policies::digits2<N> > >()
428 Операция — * pi<T, policies::policy<policies::digits2<N> > >()
```

<a id="sym-1686415"></a>

## boost::math::constants::detail::constant_pi_sqr_div_six::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 433 · function

```
T boost::math::constants::detail::constant_pi_sqr_div_six::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 433–439

```
435 Объявляет — BOOST_MATH_STD_USING return pi<T, policies::policy<policies::digits2<N> > >()
437 Операция — * pi<T, policies::policy<policies::digits2<N> > >() / static_cast<T>(6)
```

<a id="sym-1686416"></a>

## boost::math::constants::detail::constant_pi_cubed::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 443 · function

```
T boost::math::constants::detail::constant_pi_cubed::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 443–450

```
445 Объявляет — BOOST_MATH_STD_USING return pi<T, policies::policy<policies::digits2<N> > >()
447 Операция — * pi<T, policies::policy<policies::digits2<N> > >() * pi<T, policies::policy<policies::digits2<N> > >()
```

<a id="sym-1686417"></a>

## boost::math::constants::detail::constant_cbrt_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 454 · function

```
T boost::math::constants::detail::constant_cbrt_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 454–458

```
456 Объявляет — BOOST_MATH_STD_USING return pow(pi<T, policies::policy<policies::digits2<N> > >(), static_cast<T>(1)/ static_cast<T>(3));
```

<a id="sym-1686418"></a>

## boost::math::constants::detail::constant_one_div_cbrt_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 462 · function

```
T boost::math::constants::detail::constant_one_div_cbrt_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 462–467

```
464 Объявляет — BOOST_MATH_STD_USING return static_cast<T>(1) / pow(pi<T, policies::policy<policies::digits2<N> > >(), static_cast<T>(1)/ static_cast<T>(3));
```

<a id="sym-1686419"></a>

## boost::math::constants::detail::constant_e_pow_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 473 · function

```
T boost::math::constants::detail::constant_e_pow_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 473–477

```
475 Объявляет — BOOST_MATH_STD_USING return pow(e<T, policies::policy<policies::digits2<N> > >(), pi<T, policies::policy<policies::digits2<N> > >());
```

<a id="sym-1686420"></a>

## boost::math::constants::detail::constant_root_e::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 481 · function

```
T boost::math::constants::detail::constant_root_e::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 481–485

```
483 Объявляет — BOOST_MATH_STD_USING return sqrt(e<T, policies::policy<policies::digits2<N> > >());
```

<a id="sym-1686421"></a>

## boost::math::constants::detail::constant_log10_e::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 489 · function

```
T boost::math::constants::detail::constant_log10_e::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 489–493

```
491 Объявляет — BOOST_MATH_STD_USING return log10(e<T, policies::policy<policies::digits2<N> > >());
```

<a id="sym-1686422"></a>

## boost::math::constants::detail::constant_one_div_log10_e::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 497 · function

```
T boost::math::constants::detail::constant_one_div_log10_e::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 497–502

```
499 Объявляет — BOOST_MATH_STD_USING return static_cast<T>(1) / log10(e<T, policies::policy<policies::digits2<N> > >());
```

<a id="sym-1686423"></a>

## boost::math::constants::detail::constant_degree::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 508 · function

```
T boost::math::constants::detail::constant_degree::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 508–514

```
510 Объявляет — BOOST_MATH_STD_USING return pi<T, policies::policy<policies::digits2<N> > >() / static_cast<T>(180) ;
```

<a id="sym-1686424"></a>

## boost::math::constants::detail::constant_radian::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 518 · function

```
T boost::math::constants::detail::constant_radian::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 518–524

```
520 Объявляет — BOOST_MATH_STD_USING return static_cast<T>(180) / pi<T, policies::policy<policies::digits2<N> > >() ;
```

<a id="sym-1686425"></a>

## boost::math::constants::detail::constant_sin_one::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 528 · function

```
T boost::math::constants::detail::constant_sin_one::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 528–532

```
530 Объявляет — BOOST_MATH_STD_USING return sin(static_cast<T>(1)) ;
```

<a id="sym-1686426"></a>

## boost::math::constants::detail::constant_cos_one::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 536 · function

```
T boost::math::constants::detail::constant_cos_one::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 536–540

```
538 Объявляет — BOOST_MATH_STD_USING return cos(static_cast<T>(1)) ;
```

<a id="sym-1686427"></a>

## boost::math::constants::detail::constant_sinh_one::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 544 · function

```
T boost::math::constants::detail::constant_sinh_one::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 544–548

```
546 Объявляет — BOOST_MATH_STD_USING return sinh(static_cast<T>(1)) ;
```

<a id="sym-1686428"></a>

## boost::math::constants::detail::constant_cosh_one::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 552 · function

```
T boost::math::constants::detail::constant_cosh_one::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 552–556

```
554 Объявляет — BOOST_MATH_STD_USING return cosh(static_cast<T>(1)) ;
```

<a id="sym-1686429"></a>

## boost::math::constants::detail::constant_phi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 560 · function

```
T boost::math::constants::detail::constant_phi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 560–564

```
562 Объявляет — BOOST_MATH_STD_USING return (static_cast<T>(1) + sqrt(static_cast<T>(5)) )/static_cast<T>(2) ;
```

<a id="sym-1686430"></a>

## boost::math::constants::detail::constant_ln_phi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 568 · function

```
T boost::math::constants::detail::constant_ln_phi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 568–572

```
570 Объявляет — BOOST_MATH_STD_USING return log((static_cast<T>(1) + sqrt(static_cast<T>(5)) )/static_cast<T>(2) );
```

<a id="sym-1686431"></a>

## boost::math::constants::detail::constant_one_div_ln_phi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 576 · function

```
T boost::math::constants::detail::constant_one_div_ln_phi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 576–581

```
578 Объявляет — BOOST_MATH_STD_USING return static_cast<T>(1) / log((static_cast<T>(1) + sqrt(static_cast<T>(5)) )/static_cast<T>(2) );
```

<a id="sym-1686432"></a>

## boost::math::constants::detail::constant_zeta_two::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 587 · function

```
T boost::math::constants::detail::constant_zeta_two::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 587–594

```
589 Объявляет — BOOST_MATH_STD_USING return pi<T, policies::policy<policies::digits2<N> > >()
592 Операция — * pi<T, policies::policy<policies::digits2<N> > >() /static_cast<T>(6)
```

<a id="sym-1686433"></a>

## boost::math::constants::detail::constant_zeta_three::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 598 · function

```
T boost::math::constants::detail::constant_zeta_three::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 598–654

```
616 Объявляет — BOOST_MATH_STD_USING T n_fact=static_cast<T>(1);
618 Объявляет — T sum = static_cast<double>(77);
621 Объявляет — T lim = N ? ldexp(T(1), 1 - (std::min)(N, tools::digits<T>())) : tools::epsilon<T>();
622 Цикл — for(unsigned int n = 1; n < 40; ++n)
625   Обновляет n_fact операцией *= с n
626   Объявляет — T n_fact_p10 = n_fact * n_fact * n_fact * n_fact * n_fact * n_fact * n_fact * n_fact * n_fact * n_fact;
627   Объявляет — T num = ((205 * n * n) + (250 * n) + 77) * n_fact_p10;
630   Объявляет — T d = 1;
631   Цикл — for(unsigned int i = 1; i <= (n+n + 1); ++i) // (2n + 1)
633     Обновляет d операцией *= с i
635   Объявляет — T den = d * d * d * d * d;
637   Объявляет — T term = num/den;
638   Если (n % 2 != 0)
640     Обновляет sum операцией -= с term
642   Иначе
644     Обновляет sum операцией += с term
648   Если (abs(term) < lim)
650     Выходит из ближайшего цикла или switch — break;
653 Возвращает sum / 64
```

<a id="sym-1686434"></a>

## boost::math::constants::detail::constant_catalan::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 658 · function

```
T boost::math::constants::detail::constant_catalan::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 658–690

```
668 Объявляет — BOOST_MATH_STD_USING T k_fact = 1;
670 Объявляет — T tk_fact = 1;
671 Объявляет — T sum = 1;
672 Объявляет — T term;
673 Объявляет — T lim = N ? ldexp(T(1), 1 - (std::min)(N, tools::digits<T>())) : tools::epsilon<T>();
675 Цикл — for(unsigned k = 1;; ++k)
677   Обновляет k_fact операцией *= с k
678   Обновляет tk_fact операцией *= с (2 * k) * (2 * k - 1)
679   Записывает в term значение k_fact * k_fact / (tk_fact * (2 * k + 1) * (2 * k + 1))
680   Обновляет sum операцией += с term
681   Если (term < lim)
683     Выходит из ближайшего цикла или switch — break;
686 Возвращает boost::math::constants::pi<T, boost::math::policies::policy<> >() * log(2 + boost::math::constants::root_three<T, boost::math::policies::policy<> >()) / 8 + 3 * sum / 8
```

<a id="sym-1686435"></a>

## boost::math::constants::detail::khinchin_detail::zeta_polynomial_series

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 695 · function

```
T boost::math::constants::detail::khinchin_detail::zeta_polynomial_series(T s,T sc,int digits)
```

AST с фрагментами · строки 695–726

```
697 Объявляет — BOOST_MATH_STD_USING // // This is algorithm 3 from: // // "An Efficient Algorithm for the Riemann Zeta Function", P. Borwein, // Canadian Mathematical Society, Conference Proceedings, 2000. // See: http://www.cecm.sfu.ca/personal/pborwein/PAPERS/P155.pdf // BOOST_MATH_STD_USING int n = (digits * 19) / 53;
707 Объявляет — T sum = 0;
708 Объявляет — T two_n = ldexp(T(1), n);
709 Объявляет — int ej_sign = 1;
710 Цикл — for(int j = 0; j < n; ++j)
712   Обновляет sum операцией += с ej_sign * -two_n / pow(T(j + 1), s)
713   Записывает в ej_sign значение -ej_sign
715 Объявляет — T ej_sum = 1;
716 Объявляет — T ej_term = 1;
717 Цикл — for(int j = n; j <= 2 * n - 1; ++j)
719   Обновляет sum операцией += с ej_sign * (ej_sum - two_n) / pow(T(j + 1), s)
720   Записывает в ej_sign значение -ej_sign
721   Обновляет ej_term операцией *= с 2 * n - j
722   Обновляет ej_term операцией /= с j - n + 1
723   Обновляет ej_sum операцией += с ej_term
725 Возвращает -sum / (two_n * (1 - pow(T(2), sc)))
```

<a id="sym-1686436"></a>

## boost::math::constants::detail::khinchin_detail::khinchin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 729 · function

```
T boost::math::constants::detail::khinchin_detail::khinchin(int digits)
```

AST с фрагментами · строки 729–752

```
731 Объявляет — BOOST_MATH_STD_USING T sum = 0;
733 Объявляет — T term;
734 Объявляет — T lim = ldexp(T(1), 1-digits);
735 Объявляет — T factor = 0;
736 Объявляет — unsigned last_k = 1;
737 Объявляет — T num = 1;
738 Цикл — for(unsigned n = 1;; ++n)
740   Цикл — for(unsigned k = last_k; k <= 2 * n - 1; ++k)
742     Обновляет factor операцией += с num / k
743     Записывает в num значение -num
745   Записывает в last_k значение 2 * n
746   Записывает в term значение (zeta_polynomial_series(T(2 * n), T(1 - T(2 * n)), digits) - 1) * factor / n
747   Обновляет sum операцией += с term
748   Если (term < lim)
749     Выходит из ближайшего цикла или switch — break;
751 Возвращает exp(sum / boost::math::constants::ln_two<T, boost::math::policies::policy<> >())
```

<a id="sym-1686437"></a>

## boost::math::constants::detail::constant_khinchin::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 758 · function

```
T boost::math::constants::detail::constant_khinchin::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 758–762

```
760 Объявляет — int n = N ? (std::min)(N, tools::digits<T>()) : tools::digits<T>();
761 Возвращает khinchin_detail::khinchin<T>(n)
```

<a id="sym-1686438"></a>

## boost::math::constants::detail::constant_extreme_value_skewness::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 766 · function

```
T boost::math::constants::detail::constant_extreme_value_skewness::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 766–786

```
768 Объявляет — BOOST_MATH_STD_USING T ev(12 * sqrt(static_cast<T>(6)) * zeta_three<T, policies::policy<policies::digits2<N> > >() / pi_cubed<T, policies::policy<policies::digits2<N> > >() );
785 Возвращает ev
```

<a id="sym-1686439"></a>

## boost::math::constants::detail::detail::zeta_series_derivative_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 805 · function

```
T boost::math::constants::detail::detail::zeta_series_derivative_2(unsigned digits)
```

AST с фрагментами · строки 805–823

```
808 Объявляет — BOOST_MATH_STD_USING int n = digits * 301 * 13 / 10000;
810 Объявляет — T d = pow(3 + sqrt(T(8)), n);
811 Записывает в d значение (d + 1 / d) / 2
812 Объявляет — T b = -1;
813 Объявляет — T c = -d;
814 Объявляет — T s = 0;
815 Цикл — for(int k = 0; k < n; ++k)
817   Объявляет — T a = -log(T(k+1)) / ((k+1) * (k+1));
818   Записывает в c значение b - c
819   Записывает в s значение s + c * a
820   Записывает в b значение (k + n) * (k - n) * b / ((k + T(0.5f)) * (k + 1))
822 Возвращает s / d
```

<a id="sym-1686440"></a>

## boost::math::constants::detail::detail::zeta_series_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 826 · function

```
T boost::math::constants::detail::detail::zeta_series_2(unsigned digits)
```

AST с фрагментами · строки 826–844

```
829 Объявляет — BOOST_MATH_STD_USING int n = digits * 301 * 13 / 10000;
831 Объявляет — T d = pow(3 + sqrt(T(8)), n);
832 Записывает в d значение (d + 1 / d) / 2
833 Объявляет — T b = -1;
834 Объявляет — T c = -d;
835 Объявляет — T s = 0;
836 Цикл — for(int k = 0; k < n; ++k)
838   Объявляет — T a = T(1) / ((k + 1) * (k + 1));
839   Записывает в c значение b - c
840   Записывает в s значение s + c * a
841   Записывает в b значение (k + n) * (k - n) * b / ((k + T(0.5f)) * (k + 1))
843 Возвращает s / d
```

<a id="sym-1686441"></a>

## boost::math::constants::detail::detail::zeta_series_lead_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 847 · function

```
T boost::math::constants::detail::detail::zeta_series_lead_2()
```

AST · строки 847–851

```
850 Возвращает 2
```

<a id="sym-1686442"></a>

## boost::math::constants::detail::detail::zeta_series_derivative_lead_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 854 · function

```
T boost::math::constants::detail::detail::zeta_series_derivative_lead_2()
```

AST · строки 854–858

```
857 Возвращает -2 * boost::math::constants::ln_two<T>()
```

<a id="sym-1686443"></a>

## boost::math::constants::detail::detail::zeta_derivative_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 861 · function

```
T boost::math::constants::detail::detail::zeta_derivative_2(unsigned n)
```

AST · строки 861–866

```
864 Возвращает zeta_series_derivative_2<T>(n) * zeta_series_lead_2<T>() + zeta_series_derivative_lead_2<T>() * zeta_series_2<T>(n)
```

<a id="sym-1686444"></a>

## boost::math::constants::detail::constant_glaisher::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 872 · function

```
T boost::math::constants::detail::constant_glaisher::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 872–908

```
875 Объявляет — BOOST_MATH_STD_USING typedef policies::policy<policies::digits2<N> > forwarding_policy;
877 Объявляет — int n = N ? (std::min)(N, tools::digits<T>()) : tools::digits<T>();
878 Объявляет — T v = detail::zeta_derivative_2<T>(n);
879 Обновляет v операцией *= с 6
880 Обновляет v операцией /= с boost::math::constants::pi<T, forwarding_policy>() * boost::math::constants::pi<T, forwarding_policy>()
881 Обновляет v операцией -= с boost::math::constants::euler<T, forwarding_policy>()
882 Обновляет v операцией -= с log(2 * boost::math::constants::pi<T, forwarding_policy>())
883 Обновляет v операцией /= с -12
884 Возвращает exp(v)
```

<a id="sym-1686445"></a>

## boost::math::constants::detail::constant_rayleigh_skewness::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 912 · function

```
T boost::math::constants::detail::constant_rayleigh_skewness::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 912–935

```
916 Объявляет — BOOST_MATH_STD_USING T rs(2 * root_pi<T, policies::policy<policies::digits2<N> > >() * pi_minus_three<T, policies::policy<policies::digits2<N> > >() / pow(four_minus_pi<T, policies::policy<policies::digits2<N> > >(), static_cast<T>(3./2)) );
934 Возвращает rs
```

<a id="sym-1686446"></a>

## boost::math::constants::detail::constant_rayleigh_kurtosis_excess::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 939 · function

```
T boost::math::constants::detail::constant_rayleigh_kurtosis_excess::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 939–950

```
942 Объявляет — BOOST_MATH_STD_USING return - (((static_cast<T>(6) * pi<T, policies::policy<policies::digits2<N> > >() * pi<T, policies::policy<policies::digits2<N> > >()) - (static_cast<T>(24) * pi<T, policies::policy<policies::digits2<N> > >()) + static_cast<T>(16) ) / ((pi<T, policies::policy<policies::digits2<N> > >() - static_cast<T>(4)) * (pi<T, policies::policy<policies::digits2<N> > >() - static_cast<T>(4))) );
```

<a id="sym-1686447"></a>

## boost::math::constants::detail::constant_rayleigh_kurtosis::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 954 · function

```
T boost::math::constants::detail::constant_rayleigh_kurtosis::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST с фрагментами · строки 954–965

```
957 Объявляет — BOOST_MATH_STD_USING return static_cast<T>(3) - (((static_cast<T>(6) * pi<T, policies::policy<policies::digits2<N> > >() * pi<T, policies::policy<policies::digits2<N> > >()) - (static_cast<T>(24) * pi<T, policies::policy<policies::digits2<N> > >()) + static_cast<T>(16) ) / ((pi<T, policies::policy<policies::digits2<N> > >() - static_cast<T>(4)) * (pi<T, policies::policy<policies::digits2<N> > >() - static_cast<T>(4))) );
```

<a id="sym-1686448"></a>

## boost::math::constants::detail::constant_log2_e::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 969 · function

```
T boost::math::constants::detail::constant_log2_e::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 969–972

```
971 Возвращает 1 / boost::math::constants::ln_two<T>()
```

<a id="sym-1686449"></a>

## boost::math::constants::detail::constant_quarter_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 976 · function

```
T boost::math::constants::detail::constant_quarter_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 976–979

```
978 Возвращает boost::math::constants::pi<T>() / 4
```

<a id="sym-1686450"></a>

## boost::math::constants::detail::constant_one_div_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 983 · function

```
T boost::math::constants::detail::constant_one_div_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 983–986

```
985 Возвращает 1 / boost::math::constants::pi<T>()
```

<a id="sym-1686451"></a>

## boost::math::constants::detail::constant_two_div_root_pi::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 990 · function

```
T boost::math::constants::detail::constant_two_div_root_pi::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 990–993

```
992 Возвращает 2 * boost::math::constants::one_div_root_pi<T>()
```

<a id="sym-1686452"></a>

## boost::math::constants::detail::constant_first_feigenbaum::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 998 · function

```
T boost::math::constants::detail::constant_first_feigenbaum::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 998–1008

```
1005 Операция — static_assert(N < 3.321*1018, "\nThe first Feigenbaum constant cannot be computed at runtime; it is too expensive. It is known to 1018 decimal digits; you must request less than that.");
1006 Объявляет — T alpha{"4.6692016091029906718532038204662016172581855774757686327456513430041343302113147371386897440239480138171659848551898151344086271420279325223124429888908908599449354632367134115324817142199474556443658237932020095610583305754586176522220703854106467494942849814533917262005687556659523398756038256372256480040951071283890611844702775854285419801113440175002428585382498335715522052236087250291678860362674527213399057131606875345083433934446103706309452019115876972432273589838903794946257251289097948986768334611626889116563123474460575179539122045562472807095202198199094558581946136877445617396074115614074243754435499204869180982648652368438702799649017397793425134723808737136211601860128186102056381818354097598477964173900328936171432159878240789776614391395764037760537119096932066998361984288981837003229412030210655743295550388845849737034727532121925706958414074661841981961006129640161487712944415901405467941800198133253378592493365883070459999938375411726563553016862529032210862320550634510679399023341675"};
1007 Возвращает alpha
```

<a id="sym-1686453"></a>

## boost::math::constants::detail::constant_plastic::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 1012 · function

```
T boost::math::constants::detail::constant_plastic::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 1012–1016

```
1014 Объявляет — using std::sqrt;
1015 Возвращает (cbrt(9-sqrt(T(69))) + cbrt(9+sqrt(T(69))))/cbrt(T(18))
```

<a id="sym-1686454"></a>

## boost::math::constants::detail::constant_gauss::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 1021 · function

```
T boost::math::constants::detail::constant_gauss::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 1021–1035

```
1023 Объявляет — using std::sqrt;
1024 Объявляет — T a = sqrt(T(2));
1025 Объявляет — T g = 1;
1026 Объявляет — const T scale = sqrt(std::numeric_limits<T>::epsilon())/512;
1027 Цикл с условием — while (a-g > scale*g)
1029   Объявляет — T anp1 = (a + g)/2;
1030   Записывает в g значение sqrt(a*g)
1031   Записывает в a значение anp1
1034 Возвращает 2/(a + g)
```

<a id="sym-1686455"></a>

## boost::math::constants::detail::constant_dottie::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 1039 · function

```
T boost::math::constants::detail::constant_dottie::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 1039–1052

```
1042 Объявляет — using std::cos;
1043 Объявляет — using std::abs;
1044 Объявляет — using std::sin;
1045 Объявляет — T x{".739085133215160641655312087673873404013411758900757464965680635773284654883547594599376106931766531849801246"};
1046 Объявляет — T residual = cos(x) - x;
1047 Тело цикла — do
1048   Обновляет x операцией += с residual/(sin(x)+1)
1049   Записывает в residual значение cos(x) - x
1047 Условие продолжения — (abs(residual) > std::numeric_limits<T>::epsilon())
1051 Возвращает x
```

<a id="sym-1686456"></a>

## boost::math::constants::detail::constant_reciprocal_fibonacci::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 1057 · function

```
T boost::math::constants::detail::constant_reciprocal_fibonacci::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 1057–1074

```
1062 Объявляет — T x0 = 1;
1063 Объявляет — T x1 = 1;
1064 Объявляет — T sum = 2;
1065 Объявляет — T diff = 1;
1066 Цикл с условием — while (diff > std::numeric_limits<T>::epsilon())
1067   Объявляет — T tmp = x1 + x0;
1068   Записывает в diff значение 1/tmp
1069   Обновляет sum операцией += с diff
1070   Записывает в x0 значение x1
1071   Записывает в x1 значение tmp
1073 Возвращает sum
```

<a id="sym-1686457"></a>

## boost::math::constants::detail::constant_laplace_limit::compute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/calculate_constants.hpp, строка 1078 · function

```
T boost::math::constants::detail::constant_laplace_limit::compute(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC ((std::integral_constant<int,N>)))
```

AST · строки 1078–1100

```
1084 Объявляет — using std::abs;
1085 Объявляет — using std::exp;
1086 Объявляет — using std::sqrt;
1087 Объявляет — T x{"0.66274341934918158097474209710925290705623354911502241752039253499097185308651127724965480259895818168"};
1088 Объявляет — T tmp = sqrt(1+x*x);
1089 Объявляет — T etmp = exp(tmp);
1090 Объявляет — T residual = x*exp(tmp) - 1 - tmp;
1091 Объявляет — T df = etmp -x/tmp + etmp*x*x/tmp;
1092 Тело цикла — do
1093   Обновляет x операцией -= с residual/df
1094   Записывает в tmp значение sqrt(1+x*x)
1095   Записывает в etmp значение exp(tmp)
1096   Записывает в residual значение x*exp(tmp) - 1 - tmp
1097   Записывает в df значение etmp -x/tmp + etmp*x*x/tmp
1092 Условие продолжения — (abs(residual) > 2*std::numeric_limits<T>::epsilon())
1099 Возвращает x
```

<a id="sym-1686458"></a>

## boost::math::constants::detail::constant_initializer::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/constants.hpp, строка 123 · function

```
void boost::math::constants::detail::constant_initializer::force_instantiate()
```

Передаёт управление init.force_instantiate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает init.force_instantiate()
```

<a id="sym-1686459"></a>

## boost::math::constants::detail::constant_initializer::initializer::initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/constants.hpp, строка 130 · function

```
boost::math::constants::detail::constant_initializer::initializer::initializer()
```

Передаёт управление F без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает F()
```

<a id="sym-1686460"></a>

## boost::math::constants::detail::constant_initializer::initializer::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/constants.hpp, строка 134 · function

```
void boost::math::constants::detail::constant_initializer::initializer::force_instantiate() const
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1686461"></a>

## boost::math::constants::detail::constant_initializer2::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/constants.hpp, строка 145 · function

```
void boost::math::constants::detail::constant_initializer2::force_instantiate()
```

Передаёт управление init.force_instantiate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает init.force_instantiate()
```

<a id="sym-1686462"></a>

## boost::math::constants::detail::constant_initializer2::initializer::initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/constants.hpp, строка 152 · function

```
boost::math::constants::detail::constant_initializer2::initializer::initializer()
```

Передаёт управление F без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает F()
```

<a id="sym-1686463"></a>

## boost::math::constants::detail::constant_initializer2::initializer::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/constants.hpp, строка 156 · function

```
void boost::math::constants::detail::constant_initializer2::initializer::force_instantiate() const
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-1686464"></a>

## boost::math::constants::tau

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/constants.hpp, строка 343 · function

```
boost::math::constants::tau()
```

AST · строки 343–343

```
343 Возвращает two_pi<T>()
```

<a id="sym-1686465"></a>

## boost::math::constants::detail::nameof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/info.hpp, строка 23 · function

```
const char * boost::math::constants::detail::nameof(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (T))
```

AST · строки 23–26

```
25 Возвращает typeid(T).name()
```

<a id="sym-1686466"></a>

## boost::math::constants::detail::nameof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/info.hpp, строка 28 · function

```
const char * boost::math::constants::detail::nameof(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (float))
```

AST · строки 28–31

```
30 Возвращает "float"
```

<a id="sym-1686467"></a>

## boost::math::constants::detail::nameof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/info.hpp, строка 33 · function

```
const char * boost::math::constants::detail::nameof(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (double))
```

AST · строки 33–36

```
35 Возвращает "double"
```

<a id="sym-1686468"></a>

## boost::math::constants::detail::nameof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/info.hpp, строка 38 · function

```
const char * boost::math::constants::detail::nameof(BOOST_MATH_EXPLICIT_TEMPLATE_TYPE_SPEC (long double))
```

AST · строки 38–41

```
40 Возвращает "long double"
```

<a id="sym-1686469"></a>

## boost::math::constants::print_info_on_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/info.hpp, строка 46 · function

```
void boost::math::constants::print_info_on_type(std::ostream & os=std::cout BOOST_MATH_APPEND_EXPLICIT_TEMPLATE_TYPE_SPEC (T)BOOST_MATH_APPEND_EXPLICIT_TEMPLATE_TYPE_SPEC (Policy))
```

AST · строки 46–153

```
48 Объявляет — using detail::nameof;
49 Ветка препроцессора — #ifdef _MSC_VER
50   Операция — #pragma warning(push)
51   Операция — #pragma warning(disable:4127)
53 Операция — os << "Information on the Implementation and Handling of \n" "Mathematical Constants for Type " << nameof<T>() << "\n\n" "Checking for std::numeric_limits<" << nameof<T>() << "> specialisation: " << (std::numeric_limits<T>::is_specialized ? "yes" : "no") << std::endl
59 Если (std::numeric_limits<T>::is_specialized)
61   Операция — os << "std::numeric_limits<" << nameof<T>() << ">::digits reports that the radix is " << std::numeric_limits<T>::radix << ".\n"
63   Если (std::numeric_limits<T>::radix == 2)
65     Операция — os << "std::numeric_limits<" << nameof<T>() << ">::digits reports that the precision is \n" << std::numeric_limits<T>::digits << " binary digits.\n"
68   Иначе
68     Если (std::numeric_limits<T>::radix == 10)
70       Операция — os << "std::numeric_limits<" << nameof<T>() << ">::digits reports that the precision is \n" << std::numeric_limits<T>::digits10 << " decimal digits.\n"
72       Операция — os << "std::numeric_limits<" << nameof<T>() << ">::digits reports that the precision is \n" << std::numeric_limits<T>::digits * 1000L /301L << " binary digits.\n"
76     Иначе
78       Операция — os << "Unknown radix = " << std::numeric_limits<T>::radix << "\n"
81 Операция — typedef typename boost::math::policies::precision<T, Policy>::type precision_type;
82 Если (precision_type::value)
84   Если (std::numeric_limits<T>::radix == 2)
86     Операция — os << "boost::math::policies::precision<" << nameof<T>() << ", " << nameof<Policy>() << " reports that the compile time precision is \n" << precision_type::value << " binary digits.\n"
89   Иначе
89     Если (std::numeric_limits<T>::radix == 10)
91       Операция — os << "boost::math::policies::precision<" << nameof<T>() << ", " << nameof<Policy>() << " reports that the compile time precision is \n" << precision_type::value << " binary digits.\n"
94     Иначе
96       Операция — os << "Unknown radix = " << std::numeric_limits<T>::radix << "\n"
99 Иначе
101   Операция — os << "boost::math::policies::precision<" << nameof<T>() << ", Policy> \n" "reports that there is no compile type precision available.\n" "boost::math::tools::digits<" << nameof<T>() << ">() \n" "reports that the current runtime precision is \n" << boost::math::tools::digits<T>() << " binary digits.\n"
109 Операция — typedef typename construction_traits<T, Policy>::type construction_type;
111 Выбор ветви — switch(construction_type::value)
113   Ветка 0
114     Операция — os << "No compile time precision is available, the construction method \n" "will be decided at runtime and results will not be cached \n" "- this may lead to poor runtime performance.\n" "Current runtime precision indicates that\n"
119     Если (boost::math::tools::digits<T>() > max_string_digits)
121       Операция — os << "the constant will be recalculated on each call.\n"
123     Иначе
125       Операция — os << "the constant will be constructed from a string on each call.\n"
127     Выходит из ближайшего цикла или switch — break;
128   Ветка 1
129     Операция — os << "The constant will be constructed from a float.\n"
131     Выходит из ближайшего цикла или switch — break;
132   Ветка 2
133     Операция — os << "The constant will be constructed from a double.\n"
135     Выходит из ближайшего цикла или switch — break;
136   Ветка 3
137     Операция — os << "The constant will be constructed from a long double.\n"
139     Выходит из ближайшего цикла или switch — break;
140   Ветка 4
141     Операция — os << "The constant will be constructed from a string (and the result cached).\n"
143     Выходит из ближайшего цикла или switch — break;
144   Ветка default
145     Операция — os << "The constant will be calculated (and the result cached).\n"
147     Выходит из ближайшего цикла или switch — break;
149 Операция — os << std::endl
150 Ветка препроцессора — #ifdef _MSC_VER
151   Операция — #pragma warning(pop)
```

<a id="sym-1686470"></a>

## boost::math::constants::print_info_on_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/constants/info.hpp, строка 156 · function

```
void boost::math::constants::print_info_on_type(std::ostream & os=std::cout BOOST_MATH_APPEND_EXPLICIT_TEMPLATE_TYPE_SPEC (T))
```

AST · строки 156–159

```
158 Вызывает print_info_on_type<T, boost::math::policies::policy<> >(os)
```

<a id="sym-1686471"></a>

## boost::math::cstdfloat::detail::pown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 45 · function

```
float_type boost::math::cstdfloat::detail::pown(const float_type & x,const integer_type p)
```

AST · строки 45–114

```
47 Объявляет — const bool isneg = (x < 0);
48 Объявляет — const bool isnan = (x != x);
49 Объявляет — const bool isinf = ((!isneg) ? bool(+x > (std::numeric_limits<float_type>::max)()) : bool(-x > (std::numeric_limits<float_type>::max)()));
52 Если (isnan)
52   Возвращает x
54 Если (isinf)
54   Возвращает std::numeric_limits<float_type>::quiet_NaN()
56 Объявляет — const bool x_is_neg = (x < 0);
57 Объявляет — const float_type abs_x = (x_is_neg ? -x : x);
59 Если (p < static_cast<integer_type>(0))
61   Если (abs_x < (std::numeric_limits<float_type>::min)())
63     Возвращает (x_is_neg ? -std::numeric_limits<float_type>::infinity() : +std::numeric_limits<float_type>::infinity())
66   Иначе
68     Возвращает float_type(1) / pown(x, static_cast<integer_type>(-p))
72 Если (p == static_cast<integer_type>(0))
74   Возвращает float_type(1)
76 Иначе
78   Если (p == static_cast<integer_type>(1))
78     Возвращает x
80   Если (abs_x > (std::numeric_limits<float_type>::max)())
82     Возвращает (x_is_neg ? -std::numeric_limits<float_type>::infinity() : +std::numeric_limits<float_type>::infinity())
86   Если (p == static_cast<integer_type>(2))
86     Возвращает (x * x)
87   Иначе
87     Если (p == static_cast<integer_type>(3))
87       Возвращает ((x * x) * x)
88     Иначе
88       Если (p == static_cast<integer_type>(4))
88         Объявляет — const float_type x2 = (x * x);
88         Возвращает (x2 * x2)
89       Иначе
92         Объявляет — float_type result(((p % integer_type(2)) != integer_type(0)) ? x : float_type(1));
93         Объявляет — float_type xn(x);
95         Объявляет — integer_type p2 = p;
97         Цикл с условием — while (integer_type(p2 /= 2) != integer_type(0))
100           Обновляет xn операцией *= с xn
102           Объявляет — const bool has_binary_power = (integer_type(p2 % integer_type(2)) != integer_type(0));
104           Если (has_binary_power)
107             Обновляет result операцией *= с xn
111         Возвращает result
```

<a id="sym-1686472"></a>

## quadmath_snprintf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 290 · prototype

```
int quadmath_snprintf(char *,std::size_t,const char *,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686473"></a>

## BOOST_CSTDFLOAT_FLOAT128_LDEXP

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 292 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_LDEXP(boost::math::cstdfloat::detail::float_internal128_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686474"></a>

## BOOST_CSTDFLOAT_FLOAT128_FREXP

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 293 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_FREXP(boost::math::cstdfloat::detail::float_internal128_t,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686475"></a>

## BOOST_CSTDFLOAT_FLOAT128_FABS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 294 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_FABS(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686476"></a>

## BOOST_CSTDFLOAT_FLOAT128_FLOOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 295 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_FLOOR(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686477"></a>

## BOOST_CSTDFLOAT_FLOAT128_CEIL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 296 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_CEIL(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686478"></a>

## BOOST_CSTDFLOAT_FLOAT128_SQRT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 297 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_SQRT(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686479"></a>

## BOOST_CSTDFLOAT_FLOAT128_TRUNC

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 298 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_TRUNC(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686480"></a>

## BOOST_CSTDFLOAT_FLOAT128_POW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 299 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_POW(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686481"></a>

## BOOST_CSTDFLOAT_FLOAT128_LOG

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 300 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_LOG(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686482"></a>

## BOOST_CSTDFLOAT_FLOAT128_LOG10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 301 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_LOG10(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686483"></a>

## BOOST_CSTDFLOAT_FLOAT128_SIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 302 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_SIN(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686484"></a>

## BOOST_CSTDFLOAT_FLOAT128_COS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 303 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_COS(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686485"></a>

## BOOST_CSTDFLOAT_FLOAT128_TAN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 304 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_TAN(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686486"></a>

## BOOST_CSTDFLOAT_FLOAT128_ASIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 305 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ASIN(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686487"></a>

## BOOST_CSTDFLOAT_FLOAT128_ACOS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 306 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ACOS(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686488"></a>

## BOOST_CSTDFLOAT_FLOAT128_ATAN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 307 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ATAN(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686489"></a>

## BOOST_CSTDFLOAT_FLOAT128_FMOD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 308 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_FMOD(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686490"></a>

## BOOST_CSTDFLOAT_FLOAT128_ATAN2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 309 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ATAN2(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686491"></a>

## BOOST_CSTDFLOAT_FLOAT128_LGAMMA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 310 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_LGAMMA(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686492"></a>

## BOOST_CSTDFLOAT_FLOAT128_REMAINDER

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 313 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_REMAINDER(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t)
```

Комментарий исходника

```
begin more functions
```

<a id="sym-1686493"></a>

## BOOST_CSTDFLOAT_FLOAT128_REMQUO

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 314 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_REMQUO(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686494"></a>

## BOOST_CSTDFLOAT_FLOAT128_FMA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 315 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_FMA(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686495"></a>

## BOOST_CSTDFLOAT_FLOAT128_FMAX

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 316 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_FMAX(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686496"></a>

## BOOST_CSTDFLOAT_FLOAT128_FMIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 317 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_FMIN(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686497"></a>

## BOOST_CSTDFLOAT_FLOAT128_FDIM

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 318 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_FDIM(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686498"></a>

## BOOST_CSTDFLOAT_FLOAT128_NAN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 319 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_NAN(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686499"></a>

## BOOST_CSTDFLOAT_FLOAT128_LOG2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 321 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_LOG2(boost::math::cstdfloat::detail::float_internal128_t)
```

Комментарий исходника

```
extern "C" boost::math::cstdfloat::detail::float_internal128_t  BOOST_CSTDFLOAT_FLOAT128_EXP2         (boost::math::cstdfloat::detail::float_internal128_t) BOOST_MATH_NOTHROW;
```

<a id="sym-1686500"></a>

## BOOST_CSTDFLOAT_FLOAT128_LOG1P

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 322 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_LOG1P(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686501"></a>

## BOOST_CSTDFLOAT_FLOAT128_CBRT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 323 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_CBRT(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686502"></a>

## BOOST_CSTDFLOAT_FLOAT128_HYPOT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 324 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_HYPOT(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686503"></a>

## BOOST_CSTDFLOAT_FLOAT128_ERF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 325 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ERF(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686504"></a>

## BOOST_CSTDFLOAT_FLOAT128_ERFC

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 326 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ERFC(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686505"></a>

## BOOST_CSTDFLOAT_FLOAT128_LLROUND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 327 · prototype

```
long long int BOOST_CSTDFLOAT_FLOAT128_LLROUND(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686506"></a>

## BOOST_CSTDFLOAT_FLOAT128_LROUND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 328 · prototype

```
long int BOOST_CSTDFLOAT_FLOAT128_LROUND(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686507"></a>

## BOOST_CSTDFLOAT_FLOAT128_ROUND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 329 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ROUND(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686508"></a>

## BOOST_CSTDFLOAT_FLOAT128_NEARBYINT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 330 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_NEARBYINT(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686509"></a>

## BOOST_CSTDFLOAT_FLOAT128_LLRINT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 331 · prototype

```
long long int BOOST_CSTDFLOAT_FLOAT128_LLRINT(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686510"></a>

## BOOST_CSTDFLOAT_FLOAT128_LRINT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 332 · prototype

```
long int BOOST_CSTDFLOAT_FLOAT128_LRINT(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686511"></a>

## BOOST_CSTDFLOAT_FLOAT128_RINT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 333 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_RINT(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686512"></a>

## BOOST_CSTDFLOAT_FLOAT128_MODF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 334 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_MODF(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686513"></a>

## BOOST_CSTDFLOAT_FLOAT128_SCALBLN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 335 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_SCALBLN(boost::math::cstdfloat::detail::float_internal128_t,long int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686514"></a>

## BOOST_CSTDFLOAT_FLOAT128_SCALBN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 336 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_SCALBN(boost::math::cstdfloat::detail::float_internal128_t,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686515"></a>

## BOOST_CSTDFLOAT_FLOAT128_ILOGB

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 337 · prototype

```
int BOOST_CSTDFLOAT_FLOAT128_ILOGB(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686516"></a>

## BOOST_CSTDFLOAT_FLOAT128_LOGB

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 338 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_LOGB(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686517"></a>

## BOOST_CSTDFLOAT_FLOAT128_NEXTAFTER

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 339 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_NEXTAFTER(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686518"></a>

## BOOST_CSTDFLOAT_FLOAT128_COPYSIGN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 341 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_COPYSIGN(boost::math::cstdfloat::detail::float_internal128_t,boost::math::cstdfloat::detail::float_internal128_t)
```

Комментарий исходника

```
extern "C" boost::math::cstdfloat::detail::float_internal128_t  BOOST_CSTDFLOAT_FLOAT128_NEXTTOWARD   (boost::math::cstdfloat::detail::float_internal128_t, boost::math::cstdfloat::detail::float_internal128_t) BOOST_MATH_NOTHROW;
```

<a id="sym-1686519"></a>

## BOOST_CSTDFLOAT_FLOAT128_SIGNBIT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 342 · prototype

```
int BOOST_CSTDFLOAT_FLOAT128_SIGNBIT(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686520"></a>

## BOOST_CSTDFLOAT_FLOAT128_ISINF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 345 · prototype

```
int BOOST_CSTDFLOAT_FLOAT128_ISINF(boost::math::cstdfloat::detail::float_internal128_t)
```

Комментарий исходника

```
extern "C" int                                                BOOST_CSTDFLOAT_FLOAT128_FPCLASSIFY   (boost::math::cstdfloat::detail::float_internal128_t) BOOST_MATH_NOTHROW;
extern "C" int                                                BOOST_CSTDFLOAT_FLOAT128_ISFINITE      (boost::math::cstdfloat::detail::float_internal128_t) BOOST_MATH_NOTHROW;
```

<a id="sym-1686521"></a>

## BOOST_CSTDFLOAT_FLOAT128_ISNAN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 346 · prototype

```
int BOOST_CSTDFLOAT_FLOAT128_ISNAN(boost::math::cstdfloat::detail::float_internal128_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686522"></a>

## BOOST_CSTDFLOAT_FLOAT128_EXP

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 358 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_EXP(boost::math::cstdfloat::detail::float_internal128_t x)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686533)

<a id="sym-1686523"></a>

## BOOST_CSTDFLOAT_FLOAT128_EXPM1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 359 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_EXPM1(boost::math::cstdfloat::detail::float_internal128_t x)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686532)

<a id="sym-1686524"></a>

## BOOST_CSTDFLOAT_FLOAT128_SINH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 360 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_SINH(boost::math::cstdfloat::detail::float_internal128_t x)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686534)

<a id="sym-1686525"></a>

## BOOST_CSTDFLOAT_FLOAT128_COSH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 361 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_COSH(boost::math::cstdfloat::detail::float_internal128_t x)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686535)

<a id="sym-1686526"></a>

## BOOST_CSTDFLOAT_FLOAT128_TANH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 362 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_TANH(boost::math::cstdfloat::detail::float_internal128_t x)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686536)

<a id="sym-1686527"></a>

## BOOST_CSTDFLOAT_FLOAT128_ASINH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 363 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ASINH(boost::math::cstdfloat::detail::float_internal128_t x)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686537)

<a id="sym-1686528"></a>

## BOOST_CSTDFLOAT_FLOAT128_ACOSH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 364 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ACOSH(boost::math::cstdfloat::detail::float_internal128_t x)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686538)

<a id="sym-1686529"></a>

## BOOST_CSTDFLOAT_FLOAT128_ATANH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 365 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ATANH(boost::math::cstdfloat::detail::float_internal128_t x)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686539)

<a id="sym-1686530"></a>

## BOOST_CSTDFLOAT_FLOAT128_TGAMMA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 366 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_TGAMMA(boost::math::cstdfloat::detail::float_internal128_t x)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686540)

<a id="sym-1686531"></a>

## BOOST_CSTDFLOAT_FLOAT128_EXP

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 371 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_EXP(boost::math::cstdfloat::detail::float_internal128_t x)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686533)

Комментарий исходника

```
Forward declaration of the patched exponent function, exp(x).
```

<a id="sym-1686532"></a>

## BOOST_CSTDFLOAT_FLOAT128_EXPM1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 373 · function

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_EXPM1(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 373–419

```
380 Операция — typedef boost::math::cstdfloat::detail::float_internal128_t float_type;
382 Объявляет — float_type sum;
384 Если (x > BOOST_FLOAT128_C(0.693147180559945309417232121458176568075500134360255))
386   Записывает в sum значение ::BOOST_CSTDFLOAT_FLOAT128_EXP(x) - float_type(1)
388 Иначе
390   Объявляет — const float_type x2 = (x * x);
392   Объявляет — const float_type top = ((((( float_type(BOOST_FLOAT128_C(2.4087176110456818621091195109360728010934088788572E-13)) * x2 + float_type(BOOST_FLOAT128_C(9.2735628025258751691201101171038802842096241836000E-10))) * x2 + float_type(BOOST_FLOAT128_C(9.0806726962333369656024118266681195742980640005812E-07))) * x2 + float_type(BOOST_FLOAT128_C(3.1055900621118012422360248447204968944099378881988E-04))) * x2 + float_type(BOOST_FLOAT128_C(3.6231884057971014492753623188405797101449275362319E-02))) * x2 + float_type(BOOST_FLOAT128_C(1.00000000000000000000000000000000000000000000000000000))) ;
400   Объявляет — const float_type bot = (((((((((((( float_type(BOOST_FLOAT128_C(+7.7202487533515444298369215094104897470942592271063E-16)) * x + float_type(BOOST_FLOAT128_C(-1.2043588055228409310545597554680364005467044394286E-13))) * x + float_type(BOOST_FLOAT128_C(+9.2735628025258751691201101171038802842096241836000E-12))) * x + float_type(BOOST_FLOAT128_C(-4.6367814012629375845600550585519401421048120918000E-10))) * x + float_type(BOOST_FLOAT128_C(+1.6692413044546575304416198210786984511577323530480E-08))) * x + float_type(BOOST_FLOAT128_C(-4.5403363481166684828012059133340597871490320002906E-07))) * x + float_type(BOOST_FLOAT128_C(+9.5347063310450038138825324180015255530129672006102E-06))) * x + float_type(BOOST_FLOAT128_C(-1.5527950310559006211180124223602484472049689440994E-04))) * x + float_type(BOOST_FLOAT128_C(+1.9409937888198757763975155279503105590062111801242E-03))) * x + float_type(BOOST_FLOAT128_C(-1.8115942028985507246376811594202898550724637681159E-02))) * x + float_type(BOOST_FLOAT128_C(+1.1956521739130434782608695652173913043478260869565E-01))) * x + float_type(BOOST_FLOAT128_C(-0.50000000000000000000000000000000000000000000000000000))) * x + float_type(BOOST_FLOAT128_C(+1.00000000000000000000000000000000000000000000000000000))) ;
415   Записывает в sum значение (x * top) / bot
418 Возвращает sum
```

<a id="sym-1686533"></a>

## BOOST_CSTDFLOAT_FLOAT128_EXP

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 420 · function

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_EXP(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 420–472

```
425 Операция — typedef boost::math::cstdfloat::detail::float_internal128_t float_type;
428 Объявляет — constexpr float_type one_over_ln2 = float_type(BOOST_FLOAT128_C(1.44269504088896340735992468100189213742664595415299));
429 Объявляет — const float_type x_over_ln2 = x * one_over_ln2;
431 Объявляет — int n;
433 Если (x != x)
436   Возвращает std::numeric_limits<float_type>::quiet_NaN()
438 Иначе
438   Если (::BOOST_CSTDFLOAT_FLOAT128_FABS(x) > BOOST_FLOAT128_C(+0.693147180559945309417232121458176568075500134360255))
441     Записывает в n значение static_cast<int>(::BOOST_CSTDFLOAT_FLOAT128_FLOOR(x_over_ln2))
443   Иначе
443     Если (::BOOST_CSTDFLOAT_FLOAT128_FABS(x) < BOOST_FLOAT128_C(+0.693147180559945309417232121458176568075500134360255))
446       Записывает в n значение 0
448     Иначе
451       Возвращает float_type(2)
455 Объявляет — const float_type floor_of_x = ::BOOST_CSTDFLOAT_FLOAT128_FLOOR(x);
457 Если (::BOOST_CSTDFLOAT_FLOAT128_FABS(x - floor_of_x) < float_type(BOOST_CSTDFLOAT_FLOAT128_EPS))
460   Возвращает boost::math::cstdfloat::detail::pown(BOOST_FLOAT128_C(2.71828182845904523536028747135266249775724709369996), static_cast<std::int_fast32_t>(floor_of_x))
464 Объявляет — const float_type alpha = x - (n * BOOST_FLOAT128_C(0.693147180559945309417232121458176568075500134360255));
468 Объявляет — const float_type scaled_result = ::BOOST_CSTDFLOAT_FLOAT128_EXPM1(alpha) + float_type(1);
471 Возвращает scaled_result * boost::math::cstdfloat::detail::pown(float_type(2), n)
```

<a id="sym-1686534"></a>

## BOOST_CSTDFLOAT_FLOAT128_SINH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 473 · function

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_SINH(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 473–498

```
477 Операция — typedef boost::math::cstdfloat::detail::float_internal128_t float_type;
486 Объявляет — const float_type ex = ::BOOST_CSTDFLOAT_FLOAT128_EXP(x);
488 Если (::BOOST_CSTDFLOAT_FLOAT128_FABS(x) < float_type(+1))
490   Объявляет — const float_type em1 = ::BOOST_CSTDFLOAT_FLOAT128_EXPM1(x);
492   Возвращает ((em1 * 2) + (em1 * em1)) / (ex * 2)
494 Иначе
496   Возвращает (ex - (float_type(1) / ex)) / 2
```

<a id="sym-1686535"></a>

## BOOST_CSTDFLOAT_FLOAT128_COSH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 499 · function

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_COSH(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 499–506

```
503 Операция — typedef boost::math::cstdfloat::detail::float_internal128_t float_type;
504 Объявляет — const float_type ex = ::BOOST_CSTDFLOAT_FLOAT128_EXP(x);
505 Возвращает (ex + (float_type(1) / ex)) / 2
```

<a id="sym-1686536"></a>

## BOOST_CSTDFLOAT_FLOAT128_TANH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 507 · function

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_TANH(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 507–515

```
511 Операция — typedef boost::math::cstdfloat::detail::float_internal128_t float_type;
512 Объявляет — const float_type ex_plus = ::BOOST_CSTDFLOAT_FLOAT128_EXP(x);
513 Объявляет — const float_type ex_minus = (float_type(1) / ex_plus);
514 Возвращает (ex_plus - ex_minus) / (ex_plus + ex_minus)
```

<a id="sym-1686537"></a>

## BOOST_CSTDFLOAT_FLOAT128_ASINH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 516 · function

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ASINH(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 516–521

```
519 Операция — typedef boost::math::cstdfloat::detail::float_internal128_t float_type;
520 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LOG(x + ::BOOST_CSTDFLOAT_FLOAT128_SQRT((x * x) + float_type(1)))
```

<a id="sym-1686538"></a>

## BOOST_CSTDFLOAT_FLOAT128_ACOSH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 522 · function

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ACOSH(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 522–530

```
525 Операция — typedef boost::math::cstdfloat::detail::float_internal128_t float_type;
526 Объявляет — const float_type zp(x + float_type(1));
527 Объявляет — const float_type zm(x - float_type(1));
529 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LOG(x + (zp * ::BOOST_CSTDFLOAT_FLOAT128_SQRT(zm / zp)))
```

<a id="sym-1686539"></a>

## BOOST_CSTDFLOAT_FLOAT128_ATANH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 531 · function

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_ATANH(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 531–537

```
534 Операция — typedef boost::math::cstdfloat::detail::float_internal128_t float_type;
535 Возвращает (::BOOST_CSTDFLOAT_FLOAT128_LOG(float_type(1) + x) - ::BOOST_CSTDFLOAT_FLOAT128_LOG(float_type(1) - x)) / 2
```

<a id="sym-1686540"></a>

## BOOST_CSTDFLOAT_FLOAT128_TGAMMA

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 538 · function

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_TGAMMA(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 538–600

```
542 Операция — typedef boost::math::cstdfloat::detail::float_internal128_t float_type;
544 Если (x > float_type(0))
546   Возвращает ::BOOST_CSTDFLOAT_FLOAT128_EXP(::BOOST_CSTDFLOAT_FLOAT128_LGAMMA(x))
548 Иначе
548   Если (x < float_type(0))
551     Объявляет — const float_type positive_x = -x;
552     Объявляет — float_type gamma_value = ::BOOST_CSTDFLOAT_FLOAT128_TGAMMA(positive_x);
553     Объявляет — const float_type floor_of_positive_x = ::BOOST_CSTDFLOAT_FLOAT128_FLOOR(positive_x);
556     Объявляет — const bool floor_of_z_is_equal_to_z = (positive_x == ::BOOST_CSTDFLOAT_FLOAT128_FLOOR(positive_x));
558     Объявляет — constexpr float_type my_pi = BOOST_FLOAT128_C(3.14159265358979323846264338327950288419716939937511);
560     Если (floor_of_z_is_equal_to_z)
562       Объявляет — const bool is_odd = ((std::int32_t(floor_of_positive_x) % std::int32_t(2)) != std::int32_t(0));
564       Возвращает (is_odd ? -std::numeric_limits<float_type>::infinity() : +std::numeric_limits<float_type>::infinity())
568     Объявляет — const float_type sinpx_value = x * ::BOOST_CSTDFLOAT_FLOAT128_SIN(my_pi * x);
570     Обновляет gamma_value операцией *= с sinpx_value
572     Объявляет — const bool result_is_too_large_to_represent = ((::BOOST_CSTDFLOAT_FLOAT128_FABS(gamma_value) < float_type(1)) && (((std::numeric_limits<float_type>::max)() * ::BOOST_CSTDFLOAT_FLOAT128_FABS(gamma_value)) < my_pi));
575     Если (result_is_too_large_to_represent)
577       Объявляет — const bool is_odd = ((std::int32_t(floor_of_positive_x) % std::int32_t(2)) != std::int32_t(0));
579       Возвращает (is_odd ? -std::numeric_limits<float_type>::infinity() : +std::numeric_limits<float_type>::infinity())
583     Записывает в gamma_value значение -my_pi / gamma_value
585     Если ((gamma_value > float_type(0)) || (gamma_value < float_type(0)))
587       Возвращает gamma_value
589     Иначе
592       Возвращает float_type(0)
595   Иначе
598     Возвращает std::numeric_limits<float_type>::quiet_NaN()
```

<a id="sym-1686541"></a>

## boost::math::cstdfloat::detail::ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 609 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::ldexp(boost::math::cstdfloat::detail::float_internal128_t x,int n)
```

AST · строки 609–609

```
609 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LDEXP(x, n)
```

<a id="sym-1686542"></a>

## boost::math::cstdfloat::detail::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 610 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::frexp(boost::math::cstdfloat::detail::float_internal128_t x,int * pn)
```

AST · строки 610–610

```
610 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FREXP(x, pn)
```

<a id="sym-1686543"></a>

## boost::math::cstdfloat::detail::fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 611 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::fabs(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 611–611

```
611 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FABS(x)
```

<a id="sym-1686544"></a>

## boost::math::cstdfloat::detail::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 612 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::abs(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 612–612

```
612 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FABS(x)
```

<a id="sym-1686545"></a>

## boost::math::cstdfloat::detail::floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 613 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::floor(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 613–613

```
613 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FLOOR(x)
```

<a id="sym-1686546"></a>

## boost::math::cstdfloat::detail::ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 614 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::ceil(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 614–614

```
614 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_CEIL(x)
```

<a id="sym-1686547"></a>

## boost::math::cstdfloat::detail::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 615 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::sqrt(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 615–615

```
615 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_SQRT(x)
```

<a id="sym-1686548"></a>

## boost::math::cstdfloat::detail::trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 616 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::trunc(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 616–616

```
616 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_TRUNC(x)
```

<a id="sym-1686549"></a>

## boost::math::cstdfloat::detail::exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 617 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::exp(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 617–617

```
617 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_EXP(x)
```

<a id="sym-1686550"></a>

## boost::math::cstdfloat::detail::expm1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 618 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::expm1(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 618–618

```
618 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_EXPM1(x)
```

<a id="sym-1686551"></a>

## boost::math::cstdfloat::detail::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 619 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::pow(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t a)
```

AST · строки 619–619

```
619 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_POW(x, a)
```

<a id="sym-1686552"></a>

## boost::math::cstdfloat::detail::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 620 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::pow(boost::math::cstdfloat::detail::float_internal128_t x,int a)
```

AST · строки 620–620

```
620 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_POW(x, boost::math::cstdfloat::detail::float_internal128_t(a))
```

<a id="sym-1686553"></a>

## boost::math::cstdfloat::detail::log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 621 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::log(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 621–621

```
621 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LOG(x)
```

<a id="sym-1686554"></a>

## boost::math::cstdfloat::detail::log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 622 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::log10(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 622–622

```
622 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LOG10(x)
```

<a id="sym-1686555"></a>

## boost::math::cstdfloat::detail::sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 623 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::sin(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 623–623

```
623 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_SIN(x)
```

<a id="sym-1686556"></a>

## boost::math::cstdfloat::detail::cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 624 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::cos(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 624–624

```
624 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_COS(x)
```

<a id="sym-1686557"></a>

## boost::math::cstdfloat::detail::tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 625 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::tan(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 625–625

```
625 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_TAN(x)
```

<a id="sym-1686558"></a>

## boost::math::cstdfloat::detail::asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 626 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::asin(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 626–626

```
626 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ASIN(x)
```

<a id="sym-1686559"></a>

## boost::math::cstdfloat::detail::acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 627 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::acos(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 627–627

```
627 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ACOS(x)
```

<a id="sym-1686560"></a>

## boost::math::cstdfloat::detail::atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 628 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::atan(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 628–628

```
628 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ATAN(x)
```

<a id="sym-1686561"></a>

## boost::math::cstdfloat::detail::sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 629 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::sinh(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 629–629

```
629 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_SINH(x)
```

<a id="sym-1686562"></a>

## boost::math::cstdfloat::detail::cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 630 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::cosh(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 630–630

```
630 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_COSH(x)
```

<a id="sym-1686563"></a>

## boost::math::cstdfloat::detail::tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 631 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::tanh(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 631–631

```
631 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_TANH(x)
```

<a id="sym-1686564"></a>

## boost::math::cstdfloat::detail::asinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 632 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::asinh(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 632–632

```
632 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ASINH(x)
```

<a id="sym-1686565"></a>

## boost::math::cstdfloat::detail::acosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 633 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::acosh(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 633–633

```
633 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ACOSH(x)
```

<a id="sym-1686566"></a>

## boost::math::cstdfloat::detail::atanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 634 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::atanh(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 634–634

```
634 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ATANH(x)
```

<a id="sym-1686567"></a>

## boost::math::cstdfloat::detail::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 635 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::fmod(boost::math::cstdfloat::detail::float_internal128_t a,boost::math::cstdfloat::detail::float_internal128_t b)
```

AST · строки 635–635

```
635 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FMOD(a, b)
```

<a id="sym-1686568"></a>

## boost::math::cstdfloat::detail::atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 636 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::atan2(boost::math::cstdfloat::detail::float_internal128_t y,boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 636–636

```
636 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ATAN2(y, x)
```

<a id="sym-1686569"></a>

## boost::math::cstdfloat::detail::lgamma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 637 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::lgamma(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 637–637

```
637 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LGAMMA(x)
```

<a id="sym-1686570"></a>

## boost::math::cstdfloat::detail::tgamma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 638 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::tgamma(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 638–638

```
638 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_TGAMMA(x)
```

<a id="sym-1686571"></a>

## boost::math::cstdfloat::detail::remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 640 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::remainder(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 640–640

```
640 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_REMAINDER(x, y)
```

<a id="sym-1686572"></a>

## boost::math::cstdfloat::detail::remquo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 641 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::remquo(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y,int * z)
```

AST · строки 641–641

```
641 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_REMQUO(x, y, z)
```

<a id="sym-1686573"></a>

## boost::math::cstdfloat::detail::fma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 642 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::fma(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y,boost::math::cstdfloat::detail::float_internal128_t z)
```

Возвращает результат BOOST_CSTDFLOAT_FLOAT128_FMA с аргументами x, y, z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–642

```
642 Возвращает BOOST_CSTDFLOAT_FLOAT128_FMA(x, y, z)
```

<a id="sym-1686574"></a>

## boost::math::cstdfloat::detail::fmax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 644 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::fmax(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 644–644

```
644 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FMAX(x, y)
```

<a id="sym-1686575"></a>

## boost::math::cstdfloat::detail::fmax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 649 · function

```
boost::math::cstdfloat::detail::fmax(boost::math::cstdfloat::detail::float_internal128_t x,T y)
```

AST · строки 649–649

```
649 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FMAX(x, y)
```

<a id="sym-1686576"></a>

## boost::math::cstdfloat::detail::fmax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 654 · function

```
boost::math::cstdfloat::detail::fmax(T x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 654–654

```
654 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FMAX(x, y)
```

<a id="sym-1686577"></a>

## boost::math::cstdfloat::detail::fmin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 655 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::fmin(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 655–655

```
655 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FMIN(x, y)
```

<a id="sym-1686578"></a>

## boost::math::cstdfloat::detail::fmin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 660 · function

```
boost::math::cstdfloat::detail::fmin(boost::math::cstdfloat::detail::float_internal128_t x,T y)
```

AST · строки 660–660

```
660 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FMIN(x, y)
```

<a id="sym-1686579"></a>

## boost::math::cstdfloat::detail::fmin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 665 · function

```
boost::math::cstdfloat::detail::fmin(T x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 665–665

```
665 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FMIN(x, y)
```

<a id="sym-1686580"></a>

## boost::math::cstdfloat::detail::fdim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 667 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::fdim(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 667–667

```
667 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_FDIM(x, y)
```

<a id="sym-1686581"></a>

## boost::math::cstdfloat::detail::nanq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 668 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::nanq(const char * x)
```

AST · строки 668–668

```
668 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_NAN(x)
```

<a id="sym-1686582"></a>

## boost::math::cstdfloat::detail::exp2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 669 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::exp2(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 669–672

```
671 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_POW(boost::math::cstdfloat::detail::float_internal128_t(2), x)
```

<a id="sym-1686583"></a>

## boost::math::cstdfloat::detail::log2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 673 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::log2(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 673–673

```
673 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LOG2(x)
```

<a id="sym-1686584"></a>

## boost::math::cstdfloat::detail::log1p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 674 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::log1p(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 674–674

```
674 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LOG1P(x)
```

<a id="sym-1686585"></a>

## boost::math::cstdfloat::detail::cbrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 675 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::cbrt(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 675–675

```
675 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_CBRT(x)
```

<a id="sym-1686586"></a>

## boost::math::cstdfloat::detail::hypot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 676 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::hypot(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y,boost::math::cstdfloat::detail::float_internal128_t z)
```

AST · строки 676–676

```
676 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_SQRT(x*x + y * y + z * z)
```

<a id="sym-1686587"></a>

## boost::math::cstdfloat::detail::hypot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 677 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::hypot(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 677–677

```
677 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_HYPOT(x, y)
```

<a id="sym-1686588"></a>

## boost::math::cstdfloat::detail::hypot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 682 · function

```
boost::math::cstdfloat::detail::hypot(boost::math::cstdfloat::detail::float_internal128_t x,T y)
```

AST · строки 682–682

```
682 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_HYPOT(x, y)
```

<a id="sym-1686589"></a>

## boost::math::cstdfloat::detail::hypot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 687 · function

```
boost::math::cstdfloat::detail::hypot(T x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 687–687

```
687 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_HYPOT(x, y)
```

<a id="sym-1686590"></a>

## boost::math::cstdfloat::detail::erf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 690 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::erf(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 690–690

```
690 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ERF(x)
```

<a id="sym-1686591"></a>

## boost::math::cstdfloat::detail::erfc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 691 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::erfc(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 691–691

```
691 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ERFC(x)
```

<a id="sym-1686592"></a>

## boost::math::cstdfloat::detail::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 692 · function

```
long long int boost::math::cstdfloat::detail::llround(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 692–692

```
692 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LLROUND(x)
```

<a id="sym-1686593"></a>

## boost::math::cstdfloat::detail::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 693 · function

```
long int boost::math::cstdfloat::detail::lround(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 693–693

```
693 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LROUND(x)
```

<a id="sym-1686594"></a>

## boost::math::cstdfloat::detail::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 694 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::round(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 694–694

```
694 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ROUND(x)
```

<a id="sym-1686595"></a>

## boost::math::cstdfloat::detail::nearbyint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 695 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::nearbyint(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 695–695

```
695 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_NEARBYINT(x)
```

<a id="sym-1686596"></a>

## boost::math::cstdfloat::detail::llrint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 696 · function

```
long long int boost::math::cstdfloat::detail::llrint(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 696–696

```
696 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LLRINT(x)
```

<a id="sym-1686597"></a>

## boost::math::cstdfloat::detail::lrint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 697 · function

```
long int boost::math::cstdfloat::detail::lrint(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 697–697

```
697 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LRINT(x)
```

<a id="sym-1686598"></a>

## boost::math::cstdfloat::detail::rint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 698 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::rint(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 698–698

```
698 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_RINT(x)
```

<a id="sym-1686599"></a>

## boost::math::cstdfloat::detail::modf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 699 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::modf(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t * y)
```

AST · строки 699–699

```
699 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_MODF(x, y)
```

<a id="sym-1686600"></a>

## boost::math::cstdfloat::detail::scalbln

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 700 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::scalbln(boost::math::cstdfloat::detail::float_internal128_t x,long int y)
```

AST · строки 700–700

```
700 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_SCALBLN(x, y)
```

<a id="sym-1686601"></a>

## boost::math::cstdfloat::detail::scalbn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 701 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::scalbn(boost::math::cstdfloat::detail::float_internal128_t x,int y)
```

AST · строки 701–701

```
701 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_SCALBN(x, y)
```

<a id="sym-1686602"></a>

## boost::math::cstdfloat::detail::ilogb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 702 · function

```
int boost::math::cstdfloat::detail::ilogb(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 702–702

```
702 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ILOGB(x)
```

<a id="sym-1686603"></a>

## boost::math::cstdfloat::detail::logb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 703 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::logb(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 703–703

```
703 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_LOGB(x)
```

<a id="sym-1686604"></a>

## boost::math::cstdfloat::detail::nextafter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 704 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::nextafter(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 704–704

```
704 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_NEXTAFTER(x, y)
```

<a id="sym-1686605"></a>

## boost::math::cstdfloat::detail::nexttoward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 705 · function

```
boost::math::cstdfloat::detail::float_internal128_t boost::math::cstdfloat::detail::nexttoward(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 705–705

```
705 Возвращает -(::BOOST_CSTDFLOAT_FLOAT128_NEXTAFTER(-x, -y))
```

<a id="sym-1686606"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 706 · function

```
boost::math::cstdfloat::detail::float_internal128_t copysign boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 706–706

```
706 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_COPYSIGN(x, y)
```

<a id="sym-1686607"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 707 · function

```
bool signbit boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 707–707

```
707 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_SIGNBIT(x)
```

<a id="sym-1686608"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 708 · function

```
int fpclassify boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 708–721

```
710 Если (::BOOST_CSTDFLOAT_FLOAT128_ISNAN(x))
711   Возвращает FP_NAN
712 Иначе
712   Если (::BOOST_CSTDFLOAT_FLOAT128_ISINF(x))
713     Возвращает FP_INFINITE
714   Иначе
714     Если (x == BOOST_FLOAT128_C(0.0))
715       Возвращает FP_ZERO
717 Если (::BOOST_CSTDFLOAT_FLOAT128_FABS(x) < BOOST_CSTDFLOAT_FLOAT128_MIN)
718   Возвращает FP_SUBNORMAL
719 Иначе
720   Возвращает FP_NORMAL
```

<a id="sym-1686609"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 722 · function

```
bool isfinite boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 722–725

```
724 Возвращает !::BOOST_CSTDFLOAT_FLOAT128_ISNAN(x) && !::BOOST_CSTDFLOAT_FLOAT128_ISINF(x)
```

<a id="sym-1686610"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 726 · function

```
bool isinf boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 726–726

```
726 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ISINF(x)
```

<a id="sym-1686611"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 727 · function

```
bool isnan boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST · строки 727–727

```
727 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ISNAN(x)
```

<a id="sym-1686612"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 728 · function

```
bool isnormal boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x)
```

AST с фрагментами · строки 728–728

```
728 Возвращает boost::math::cstdfloat::detail::fpclassify
728 Операция — BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x) == FP_NORMAL
```

<a id="sym-1686613"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 729 · function

```
bool isgreater boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST с фрагментами · строки 729–734

```
731 Фрагмент с неоднозначным синтаксисом — if (isnan BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x) || isnan BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(y)) return false; return x > y;
```

<a id="sym-1686614"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 739 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,T y)
```

AST с фрагментами · строки 739–739

```
739 Возвращает isgreater BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x, (boost::math::cstdfloat::detail::float_internal128_t)y)
```

<a id="sym-1686615"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 744 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(T x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST с фрагментами · строки 744–744

```
744 Возвращает isgreater BOOST_MATH_PREVENT_MACRO_SUBSTITUTION((boost::math::cstdfloat::detail::float_internal128_t)x, y)
```

<a id="sym-1686616"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 746 · function

```
bool isgreaterequal boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST с фрагментами · строки 746–751

```
748 Если (isnan BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x) || isnan BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(y)) return false; return x >= y
750   Операция — ;
```

<a id="sym-1686617"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 756 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,T y)
```

AST с фрагментами · строки 756–756

```
756 Возвращает isgreaterequal BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x, (boost::math::cstdfloat::detail::float_internal128_t)y)
```

<a id="sym-1686618"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 761 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(T x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST с фрагментами · строки 761–761

```
761 Возвращает isgreaterequal BOOST_MATH_PREVENT_MACRO_SUBSTITUTION((boost::math::cstdfloat::detail::float_internal128_t)x, y)
```

<a id="sym-1686619"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 763 · function

```
bool isless boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST с фрагментами · строки 763–768

```
765 Фрагмент с неоднозначным синтаксисом — if (isnan BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x) || isnan BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(y)) return false; return x < y;
```

<a id="sym-1686620"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 773 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,T y)
```

AST с фрагментами · строки 773–773

```
773 Возвращает isless BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x, (boost::math::cstdfloat::detail::float_internal128_t)y)
```

<a id="sym-1686621"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 778 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(T x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST с фрагментами · строки 778–778

```
778 Возвращает isless BOOST_MATH_PREVENT_MACRO_SUBSTITUTION((boost::math::cstdfloat::detail::float_internal128_t)x, y)
```

<a id="sym-1686622"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 781 · function

```
bool islessequal boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST с фрагментами · строки 781–786

```
783 Если (isnan BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x) || isnan BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(y)) return false; return x <= y
785   Операция — ;
```

<a id="sym-1686623"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 791 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,T y)
```

AST с фрагментами · строки 791–791

```
791 Возвращает islessequal BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x, (boost::math::cstdfloat::detail::float_internal128_t)y)
```

<a id="sym-1686624"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 796 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(T x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST с фрагментами · строки 796–796

```
796 Возвращает islessequal BOOST_MATH_PREVENT_MACRO_SUBSTITUTION((boost::math::cstdfloat::detail::float_internal128_t)x, y)
```

<a id="sym-1686625"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 799 · function

```
bool islessgreater boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST с фрагментами · строки 799–804

```
801 Если (isnan BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x) || isnan BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(y)) return false; return (x < y) || (x > y)
803   Операция — ;
```

<a id="sym-1686626"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 809 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,T y)
```

AST с фрагментами · строки 809–809

```
809 Возвращает islessgreater BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x, (boost::math::cstdfloat::detail::float_internal128_t)y)
```

<a id="sym-1686627"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 814 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(T x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST с фрагментами · строки 814–814

```
814 Возвращает islessgreater BOOST_MATH_PREVENT_MACRO_SUBSTITUTION((boost::math::cstdfloat::detail::float_internal128_t)x, y)
```

<a id="sym-1686628"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 817 · function

```
bool isunordered boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST · строки 817–817

```
817 Возвращает ::BOOST_CSTDFLOAT_FLOAT128_ISNAN(x) || ::BOOST_CSTDFLOAT_FLOAT128_ISNAN(y)
```

<a id="sym-1686629"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 822 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(boost::math::cstdfloat::detail::float_internal128_t x,T y)
```

AST с фрагментами · строки 822–822

```
822 Возвращает isunordered BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(x, (boost::math::cstdfloat::detail::float_internal128_t)y)
```

<a id="sym-1686630"></a>

## boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_cmath.hpp, строка 827 · function

```
boost::math::cstdfloat::detail::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(T x,boost::math::cstdfloat::detail::float_internal128_t y)
```

AST с фрагментами · строки 827–827

```
827 Возвращает isunordered BOOST_MATH_PREVENT_MACRO_SUBSTITUTION((boost::math::cstdfloat::detail::float_internal128_t)x, y)
```

<a id="sym-1686631"></a>

## std::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 33 · prototype

```
BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE std::real(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686690)

<a id="sym-1686632"></a>

## std::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 34 · prototype

```
BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE std::imag(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686691)

<a id="sym-1686633"></a>

## std::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 36 · prototype

```
BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE std::abs(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686692)

<a id="sym-1686634"></a>

## std::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 37 · prototype

```
BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE std::arg(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686693)

<a id="sym-1686635"></a>

## std::norm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 38 · prototype

```
BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE std::norm(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686694)

<a id="sym-1686636"></a>

## std::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 40 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::conj(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686695)

<a id="sym-1686637"></a>

## std::proj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 41 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::proj(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686696)

<a id="sym-1686638"></a>

## std::polar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 43 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::polar(const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE &,const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE &=0)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686697)

<a id="sym-1686639"></a>

## std::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 46 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::sqrt(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686718)

<a id="sym-1686640"></a>

## std::sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 48 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::sin(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686719)

<a id="sym-1686641"></a>

## std::cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 49 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::cos(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686720)

<a id="sym-1686642"></a>

## std::tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 50 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::tan(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686721)

<a id="sym-1686643"></a>

## std::asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 51 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::asin(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686722)

<a id="sym-1686644"></a>

## std::acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 52 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::acos(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686723)

<a id="sym-1686645"></a>

## std::atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 53 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::atan(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686724)

<a id="sym-1686646"></a>

## std::exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 55 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::exp(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686725)

<a id="sym-1686647"></a>

## std::log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 56 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::log(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686726)

<a id="sym-1686648"></a>

## std::log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 57 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::log10(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686727)

<a id="sym-1686649"></a>

## std::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 59 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::pow(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &,int)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686728)

<a id="sym-1686650"></a>

## std::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 61 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::pow(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &,const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686729)

<a id="sym-1686651"></a>

## std::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 63 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::pow(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686730)

<a id="sym-1686652"></a>

## std::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 65 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::pow(const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE &,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686731)

<a id="sym-1686653"></a>

## std::sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 68 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::sinh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686732)

<a id="sym-1686654"></a>

## std::cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 69 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::cosh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686733)

<a id="sym-1686655"></a>

## std::tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 70 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::tanh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686734)

<a id="sym-1686656"></a>

## std::asinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 72 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::asinh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686735)

<a id="sym-1686657"></a>

## std::acosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 73 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::acosh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686736)

<a id="sym-1686658"></a>

## std::atanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 74 · prototype

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::atanh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686737)

<a id="sym-1686659"></a>

## std::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 77 · prototype

```
std::basic_ostream<char_type,traits_type> & std::operator <<(std::basic_ostream<char_type,traits_type> &,const std::complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686738)

<a id="sym-1686660"></a>

## std::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 80 · prototype

```
std::basic_istream<char_type,traits_type> & std::operator >>(std::basic_istream<char_type,traits_type> &,std::complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686739)

<a id="sym-1686661"></a>

## std::complex::complex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 89 · prototype

```
std::complex::complex(const complex<float> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686686)

<a id="sym-1686662"></a>

## std::complex::complex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 90 · prototype

```
std::complex::complex(const complex<double> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686687)

<a id="sym-1686663"></a>

## std::complex::complex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 91 · prototype

```
std::complex::complex(const complex<long double> &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686688)

<a id="sym-1686664"></a>

## std::complex::complex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 94 · function

```
std::complex::complex(const value_type & r=value_type (),const value_type & i=value_type ())
```

AST · строки 94–96

```
95 Инициализирует — : re(r), im(i)
96 Пустое тело функции.
```

<a id="sym-1686665"></a>

## std::complex::complex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 99 · function

```
std::complex::complex(const complex<X> & x)
```

AST · строки 99–100

```
99 Инициализирует — : re(x.real()), im(x.imag())
100 Пустое тело функции.
```

<a id="sym-1686666"></a>

## std::complex::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 102 · function

```
const value_type & std::complex::real() const
```

Границы Ctags · строки 102–102

```
102 Возвращает re
```

<a id="sym-1686667"></a>

## std::complex::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 103 · function

```
const value_type & std::complex::imag() const
```

Границы Ctags · строки 103–103

```
103 Возвращает im
```

<a id="sym-1686668"></a>

## std::complex::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 105 · function

```
value_type & std::complex::real()
```

Границы Ctags · строки 105–105

```
105 Возвращает re
```

<a id="sym-1686669"></a>

## std::complex::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 106 · function

```
value_type & std::complex::imag()
```

Границы Ctags · строки 106–106

```
106 Возвращает im
```

<a id="sym-1686670"></a>

## std::complex::complex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 108 · function

```
std::complex::complex(const value_type & r=value_type (),const value_type & i=value_type ())
```

AST · строки 108–110

```
109 Инициализирует — : re(r), im(i)
110 Пустое тело функции.
```

<a id="sym-1686671"></a>

## std::complex::complex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 113 · function

```
std::complex::complex(const complex<X> & x)
```

AST · строки 113–114

```
113 Инициализирует — : re(x.real()), im(x.imag())
114 Пустое тело функции.
```

<a id="sym-1686672"></a>

## std::complex::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 116 · function

```
value_type std::complex::real() const
```

AST · строки 116–116

```
116 Возвращает re
```

<a id="sym-1686673"></a>

## std::complex::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 117 · function

```
value_type std::complex::imag() const
```

AST · строки 117–117

```
117 Возвращает im
```

<a id="sym-1686674"></a>

## std::complex::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 120 · function

```
void std::complex::real(value_type r)
```

Выполняет присваивание re из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в re значение r
```

<a id="sym-1686675"></a>

## std::complex::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 121 · function

```
void std::complex::imag(value_type i)
```

Выполняет присваивание im из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в im значение i
```

<a id="sym-1686676"></a>

## std::complex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 123 · function

```
complex<value_type> & std::complex::operator =(const value_type & v)
```

Границы Ctags · строки 123–128

```
125 Записывает в re значение v
126 Записывает в im значение value_type(0)
127 Возвращает *this
```

<a id="sym-1686677"></a>

## std::complex::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 130 · function

```
complex<value_type> & std::complex::operator +=(const value_type & v)
```

Границы Ctags · строки 130–134

```
132 Обновляет re операцией += с v
133 Возвращает *this
```

<a id="sym-1686678"></a>

## std::complex::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 136 · function

```
complex<value_type> & std::complex::operator -=(const value_type & v)
```

Границы Ctags · строки 136–140

```
138 Обновляет re операцией -= с v
139 Возвращает *this
```

<a id="sym-1686679"></a>

## std::complex::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 142 · function

```
complex<value_type> & std::complex::operator *=(const value_type & v)
```

Границы Ctags · строки 142–147

```
144 Обновляет re операцией *= с v
145 Обновляет im операцией *= с v
146 Возвращает *this
```

<a id="sym-1686680"></a>

## std::complex::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 149 · function

```
complex<value_type> & std::complex::operator /=(const value_type & v)
```

Границы Ctags · строки 149–154

```
151 Обновляет re операцией /= с v
152 Обновляет im операцией /= с v
153 Возвращает *this
```

<a id="sym-1686681"></a>

## std::complex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 157 · function

```
complex<value_type> & std::complex::operator =(const complex<X> & x)
```

Границы Ctags · строки 157–162

```
159 Записывает в re значение x.real()
160 Записывает в im значение x.imag()
161 Возвращает *this
```

<a id="sym-1686682"></a>

## std::complex::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 165 · function

```
complex<value_type> & std::complex::operator +=(const complex<X> & x)
```

Границы Ctags · строки 165–170

```
167 Обновляет re операцией += с x.real()
168 Обновляет im операцией += с x.imag()
169 Возвращает *this
```

<a id="sym-1686683"></a>

## std::complex::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 173 · function

```
complex<value_type> & std::complex::operator -=(const complex<X> & x)
```

Границы Ctags · строки 173–178

```
175 Обновляет re операцией -= с x.real()
176 Обновляет im операцией -= с x.imag()
177 Возвращает *this
```

<a id="sym-1686684"></a>

## std::complex::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 181 · function

```
complex<value_type> & std::complex::operator *=(const complex<X> & x)
```

Границы Ctags · строки 181–187

```
183 Объявляет — const value_type tmp_real = (re * x.real()) - (im * x.imag());
184 Записывает в im значение (re * x.imag()) + (im * x.real())
185 Записывает в re значение tmp_real
186 Возвращает *this
```

<a id="sym-1686685"></a>

## std::complex::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 190 · function

```
complex<value_type> & std::complex::operator /=(const complex<X> & x)
```

Границы Ctags · строки 190–197

```
192 Объявляет — const value_type tmp_real = (re * x.real()) + (im * x.imag());
193 Объявляет — const value_type the_norm = std::norm(x);
194 Записывает в im значение ((im * x.real()) - (re * x.imag())) / the_norm
195 Записывает в re значение tmp_real / the_norm
196 Возвращает *this
```

<a id="sym-1686686"></a>

## std::complex::complex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 205 · function

```
std::complex::complex(const complex<float> & f)
```

AST · строки 205–205

```
205 Инициализирует — : re(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE( f.real())), im(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE( f.imag()))
205 Пустое тело функции.
```

<a id="sym-1686687"></a>

## std::complex::complex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 206 · function

```
std::complex::complex(const complex<double> & d)
```

AST · строки 206–206

```
206 Инициализирует — : re(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE( d.real())), im(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE( d.imag()))
206 Пустое тело функции.
```

<a id="sym-1686688"></a>

## std::complex::complex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 207 · function

```
std::complex::complex(const complex<long double> & ld)
```

AST · строки 207–207

```
207 Инициализирует — : re(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(ld.real())), im(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(ld.imag()))
207 Пустое тело функции.
```

<a id="sym-1686689"></a>

## boost::math::cstdfloat::detail::multiply_by_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 211 · function

```
std::complex<float_type> boost::math::cstdfloat::detail::multiply_by_i(const std::complex<float_type> & x)
```

AST · строки 211–215

```
214 Возвращает std::complex<float_type>(-x.imag(), x.real())
```

<a id="sym-1686690"></a>

## std::real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 221 · function

```
BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE std::real(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

Возвращает результат x.real без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает x.real()
```

<a id="sym-1686691"></a>

## std::imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 222 · function

```
BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE std::imag(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

Возвращает результат x.imag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает x.imag()
```

<a id="sym-1686692"></a>

## std::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 224 · function

```
BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE std::abs(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 224–224

```
224 Объявляет — using std::sqrt;
224 Возвращает sqrt ((real(x) * real(x)) + (imag(x) * imag(x)))
```

<a id="sym-1686693"></a>

## std::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 225 · function

```
BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE std::arg(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 225–225

```
225 Объявляет — using std::atan2;
225 Возвращает atan2(x.imag(), x.real())
```

<a id="sym-1686694"></a>

## std::norm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 226 · function

```
BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE std::norm(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 226–226

```
226 Возвращает (real(x) * real(x)) + (imag(x) * imag(x))
```

<a id="sym-1686695"></a>

## std::conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 228 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::conj(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 228–228

```
228 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(x.real(), -x.imag())
```

<a id="sym-1686696"></a>

## std::proj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 230 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::proj(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 230–242

```
232 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE m = (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)();
233 Если ( (x.real() > m) || (x.real() < -m) || (x.imag() > m) || (x.imag() < -m))
239   Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::infinity(), x.imag() < 0 ? -0 : 0)
241 Возвращает x
```

<a id="sym-1686697"></a>

## std::polar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 244 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::polar(const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & rho,const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & theta)
```

AST · строки 244–251

```
247 Объявляет — using std::sin;
248 Объявляет — using std::cos;
250 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(rho * cos(theta), rho * sin(theta))
```

<a id="sym-1686698"></a>

## std::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 254 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator +(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & u,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & v)
```

AST · строки 254–254

```
254 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(u.real() + v.real(), u.imag() + v.imag())
```

<a id="sym-1686699"></a>

## std::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 255 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator -(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & u,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & v)
```

AST · строки 255–255

```
255 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(u.real() - v.real(), u.imag() - v.imag())
```

<a id="sym-1686700"></a>

## std::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 257 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator *(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & u,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & v)
```

AST · строки 257–261

```
259 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>((u.real() * v.real()) - (u.imag() * v.imag()), (u.real() * v.imag()) + (u.imag() * v.real()))
```

<a id="sym-1686701"></a>

## std::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 263 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator /(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & u,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & v)
```

AST · строки 263–269

```
265 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE the_norm = std::norm(v);
267 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(((u.real() * v.real()) + (u.imag() * v.imag())) / the_norm, ((u.imag() * v.real()) - (u.real() * v.imag())) / the_norm)
```

<a id="sym-1686702"></a>

## std::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 271 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator +(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & u,const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & v)
```

AST · строки 271–271

```
271 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(u.real() + v, u.imag())
```

<a id="sym-1686703"></a>

## std::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 272 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator -(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & u,const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & v)
```

AST · строки 272–272

```
272 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(u.real() - v, u.imag())
```

<a id="sym-1686704"></a>

## std::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 273 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator *(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & u,const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & v)
```

AST · строки 273–273

```
273 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(u.real() * v, u.imag() * v)
```

<a id="sym-1686705"></a>

## std::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 274 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator /(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & u,const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & v)
```

AST · строки 274–274

```
274 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(u.real() / v, u.imag() / v)
```

<a id="sym-1686706"></a>

## std::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 276 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator +(const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & u,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & v)
```

AST · строки 276–276

```
276 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(u + v.real(), v.imag())
```

<a id="sym-1686707"></a>

## std::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 277 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator -(const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & u,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & v)
```

AST · строки 277–277

```
277 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(u - v.real(), -v.imag())
```

<a id="sym-1686708"></a>

## std::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 278 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator *(const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & u,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & v)
```

AST · строки 278–278

```
278 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(u * v.real(), u * v.imag())
```

<a id="sym-1686709"></a>

## std::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 279 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator /(const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & u,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & v)
```

AST · строки 279–279

```
279 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE v_norm = norm(v);
279 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>((u * v.real()) / v_norm, (-u * v.imag()) / v_norm)
```

<a id="sym-1686710"></a>

## std::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 282 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator +(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & u)
```

AST · строки 282–282

```
282 Возвращает u
```

<a id="sym-1686711"></a>

## std::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 283 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::operator -(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & u)
```

AST · строки 283–283

```
283 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(-u.real(), -u.imag())
```

<a id="sym-1686712"></a>

## std::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 286 · function

```
bool std::operator ==(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & y)
```

AST · строки 286–286

```
286 Возвращает ((x.real() == y.real()) && (x.imag() == y.imag()))
```

<a id="sym-1686713"></a>

## std::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 287 · function

```
bool std::operator ==(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x,const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & y)
```

AST · строки 287–287

```
287 Возвращает ((x.real() == y) && (x.imag() == BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(0)))
```

<a id="sym-1686714"></a>

## std::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 288 · function

```
bool std::operator ==(const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & x,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & y)
```

AST · строки 288–288

```
288 Возвращает ((x == y.real()) && (y.imag() == BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(0)))
```

<a id="sym-1686715"></a>

## std::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 289 · function

```
bool std::operator !=(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & y)
```

AST · строки 289–289

```
289 Возвращает ((x.real() != y.real()) || (x.imag() != y.imag()))
```

<a id="sym-1686716"></a>

## std::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 290 · function

```
bool std::operator !=(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x,const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & y)
```

AST · строки 290–290

```
290 Возвращает ((x.real() != y) || (x.imag() != BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(0)))
```

<a id="sym-1686717"></a>

## std::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 291 · function

```
bool std::operator !=(const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & x,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & y)
```

AST · строки 291–291

```
291 Возвращает ((x != y.real()) || (y.imag() != BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(0)))
```

<a id="sym-1686718"></a>

## std::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 294 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::sqrt(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 294–326

```
296 Объявляет — using std::fabs;
297 Объявляет — using std::sqrt;
306 Если (x.real() > 0)
308   Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE s = sqrt((fabs(x.real()) + std::abs(x)) / 2);
310   Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(s, x.imag() / (s * 2))
312 Иначе
312   Если (x.real() < 0)
314     Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE s = sqrt((fabs(x.real()) + std::abs(x)) / 2);
316     Объявляет — const bool imag_is_neg = (x.imag() < 0);
318     Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(fabs(x.imag()) / (s * 2), (imag_is_neg ? -s : s))
320   Иначе
322     Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE sqrt_xi_half = sqrt(x.imag() / 2);
324     Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(sqrt_xi_half, sqrt_xi_half)
```

<a id="sym-1686719"></a>

## std::sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 328 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::sin(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 328–342

```
330 Объявляет — using std::sin;
331 Объявляет — using std::cos;
332 Объявляет — using std::exp;
334 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE sin_x = sin (x.real());
335 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE cos_x = cos (x.real());
336 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE exp_yp = exp (x.imag());
337 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE exp_ym = BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) / exp_yp;
338 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE sinh_y = (exp_yp - exp_ym) / 2;
339 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE cosh_y = (exp_yp + exp_ym) / 2;
341 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(sin_x * cosh_y, cos_x * sinh_y)
```

<a id="sym-1686720"></a>

## std::cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 344 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::cos(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 344–358

```
346 Объявляет — using std::sin;
347 Объявляет — using std::cos;
348 Объявляет — using std::exp;
350 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE sin_x = sin (x.real());
351 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE cos_x = cos (x.real());
352 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE exp_yp = exp (x.imag());
353 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE exp_ym = BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) / exp_yp;
354 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE sinh_y = (exp_yp - exp_ym) / 2;
355 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE cosh_y = (exp_yp + exp_ym) / 2;
357 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(cos_x * cosh_y, -(sin_x * sinh_y))
```

<a id="sym-1686721"></a>

## std::tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 360 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::tan(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 360–375

```
362 Объявляет — using std::sin;
363 Объявляет — using std::cos;
364 Объявляет — using std::exp;
366 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE sin_x = sin (x.real());
367 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE cos_x = cos (x.real());
368 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE exp_yp = exp (x.imag());
369 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE exp_ym = BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) / exp_yp;
370 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE sinh_y = (exp_yp - exp_ym) / 2;
371 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE cosh_y = (exp_yp + exp_ym) / 2;
373 Возвращает ( complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(sin_x * cosh_y, cos_x * sinh_y) / complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(cos_x * cosh_y, -sin_x * sinh_y))
```

<a id="sym-1686722"></a>

## std::asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 377 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::asin(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 377–380

```
379 Возвращает -boost::math::cstdfloat::detail::multiply_by_i(std::log(boost::math::cstdfloat::detail::multiply_by_i(x) + std::sqrt(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) - (x * x))))
```

<a id="sym-1686723"></a>

## std::acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 382 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::acos(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 382–385

```
384 Возвращает boost::math::constants::half_pi<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>() - std::asin(x)
```

<a id="sym-1686724"></a>

## std::atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 387 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::atan(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 387–392

```
389 Объявляет — const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> izz = boost::math::cstdfloat::detail::multiply_by_i(x);
391 Возвращает boost::math::cstdfloat::detail::multiply_by_i(std::log(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) - izz) - std::log(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) + izz)) / 2
```

<a id="sym-1686725"></a>

## std::exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 394 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::exp(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 394–399

```
396 Объявляет — using std::exp;
398 Возвращает std::polar(exp(x.real()), x.imag())
```

<a id="sym-1686726"></a>

## std::log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 401 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::log(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 401–462

```
403 Объявляет — using std::atan2;
404 Объявляет — using std::log;
406 Объявляет — const bool re_isneg = (x.real() < 0);
407 Объявляет — const bool re_isnan = (x.real() != x.real());
408 Объявляет — const bool re_isinf = ((!re_isneg) ? bool(+x.real() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()) : bool(-x.real() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()));
411 Объявляет — const bool im_isneg = (x.imag() < 0);
412 Объявляет — const bool im_isnan = (x.imag() != x.imag());
413 Объявляет — const bool im_isinf = ((!im_isneg) ? bool(+x.imag() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()) : bool(-x.imag() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()));
416 Если (re_isnan || im_isnan)
416   Возвращает x
418 Если (re_isinf || im_isinf)
420   Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::infinity(), BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(0.0))
424 Объявляет — const bool re_iszero = ((re_isneg || (x.real() > 0)) == false);
426 Если (re_iszero)
428   Объявляет — const bool im_iszero = ((im_isneg || (x.imag() > 0)) == false);
430   Если (im_iszero)
432     Возвращает std::complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> ( -std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::infinity(), BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(0.0) )
438   Иначе
440     Если (im_isneg == false)
442       Возвращает std::complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> ( log(x.imag()), boost::math::constants::half_pi<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>() )
448     Иначе
450       Возвращает std::complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> ( log(-x.imag()), -boost::math::constants::half_pi<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>() )
458 Иначе
460   Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(log(std::norm(x)) / 2, atan2(x.imag(), x.real()))
```

<a id="sym-1686727"></a>

## std::log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 464 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::log10(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 464–467

```
466 Возвращает std::log(x) / boost::math::constants::ln_ten<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>()
```

<a id="sym-1686728"></a>

## std::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 469 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::pow(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x,int p)
```

AST · строки 469–550

```
472 Объявляет — const bool re_isneg = (x.real() < 0);
473 Объявляет — const bool re_isnan = (x.real() != x.real());
474 Объявляет — const bool re_isinf = ((!re_isneg) ? bool(+x.real() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()) : bool(-x.real() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()));
477 Объявляет — const bool im_isneg = (x.imag() < 0);
478 Объявляет — const bool im_isnan = (x.imag() != x.imag());
479 Объявляет — const bool im_isinf = ((!im_isneg) ? bool(+x.imag() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()) : bool(-x.imag() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()));
482 Если (re_isnan || im_isnan)
482   Возвращает x
484 Если (re_isinf || im_isinf)
486   Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::quiet_NaN(), std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::quiet_NaN())
490 Если (p < 0)
492   Если (std::abs(x) < (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::min)())
494     Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::infinity(), std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::infinity())
497   Иначе
499     Возвращает BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) / std::pow(x, -p)
503 Если (p == 0)
505   Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1))
507 Иначе
509   Если (p == 1)
509     Возвращает x
511   Если (std::abs(x) > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)())
513     Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE re = (re_isneg ? -std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::infinity() : +std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::infinity());
516     Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE im = (im_isneg ? -std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::infinity() : +std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::infinity());
519     Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(re, im)
522   Если (p == 2)
522     Возвращает (x * x)
523   Иначе
523     Если (p == 3)
523       Возвращает ((x * x) * x)
524     Иначе
524       Если (p == 4)
524         Объявляет — const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> x2 = (x * x);
524         Возвращает (x2 * x2)
525       Иначе
528         Объявляет — complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> result(((p % 2) != 0) ? x : complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1)));
529         Объявляет — complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> xn (x);
531         Объявляет — int p2 = p;
533         Цикл с условием — while((p2 /= 2) != 0)
536           Обновляет xn операцией *= с xn
538           Объявляет — const bool has_binary_power = ((p2 % 2) != 0);
540           Если (has_binary_power)
543             Обновляет result операцией *= с xn
547         Возвращает result
```

<a id="sym-1686729"></a>

## std::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 552 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::pow(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x,const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & a)
```

AST · строки 552–570

```
555 Объявляет — const bool x_im_isneg = (x.imag() < 0);
556 Объявляет — const bool x_im_iszero = ((x_im_isneg || (x.imag() > 0)) == false);
558 Если (x_im_iszero)
560   Объявляет — using std::pow;
562   Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE pxa = pow(x.real(), a);
564   Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(pxa, BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(0))
566 Иначе
568   Возвращает std::exp(a * std::log(x))
```

<a id="sym-1686730"></a>

## std::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 572 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::pow(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & a)
```

AST · строки 572–588

```
575 Объявляет — const bool x_im_isneg = (x.imag() < 0);
576 Объявляет — const bool x_im_iszero = ((x_im_isneg || (x.imag() > 0)) == false);
578 Если (x_im_iszero)
580   Объявляет — using std::pow;
582   Возвращает pow(x.real(), a)
584 Иначе
586   Возвращает std::exp(a * std::log(x))
```

<a id="sym-1686731"></a>

## std::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 590 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::pow(const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE & x,const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & a)
```

AST · строки 590–684

```
593 Объявляет — const bool x_isneg = (x < 0);
594 Объявляет — const bool x_isnan = (x != x);
595 Объявляет — const bool x_isinf = ((!x_isneg) ? bool(+x > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()) : bool(-x > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()));
598 Объявляет — const bool a_re_isneg = (a.real() < 0);
599 Объявляет — const bool a_re_isnan = (a.real() != a.real());
600 Объявляет — const bool a_re_isinf = ((!a_re_isneg) ? bool(+a.real() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()) : bool(-a.real() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()));
603 Объявляет — const bool a_im_isneg = (a.imag() < 0);
604 Объявляет — const bool a_im_isnan = (a.imag() != a.imag());
605 Объявляет — const bool a_im_isinf = ((!a_im_isneg) ? bool(+a.imag() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()) : bool(-a.imag() > (std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::max)()));
608 Объявляет — const bool args_is_nan = (x_isnan || a_re_isnan || a_im_isnan);
609 Объявляет — const bool a_is_finite = (!(a_re_isnan || a_re_isinf || a_im_isnan || a_im_isinf));
611 Объявляет — complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> result;
613 Если (args_is_nan)
615   Записывает в result значение complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> ( std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::quiet_NaN(), std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::quiet_NaN() )
622 Иначе
622   Если (x_isinf)
624     Если (a_is_finite)
626       Записывает в result значение complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> ( std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::infinity(), std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::infinity() )
633     Иначе
635       Записывает в result значение complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> ( std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::quiet_NaN(), std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::quiet_NaN() )
643   Иначе
643     Если (x > 0)
645       Записывает в result значение std::exp(a * std::log(x))
647     Иначе
647       Если (x < 0)
649         Объявляет — using std::acos;
650         Объявляет — using std::log;
652         Объявляет — const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> cpx_lg_x ( log(-x), acos(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(-1)) );
659         Записывает в result значение std::exp(a * cpx_lg_x)
661       Иначе
663         Если (a_is_finite)
665           Записывает в result значение complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> ( BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(0), BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(0) )
672         Иначе
674           Записывает в result значение complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> ( std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::quiet_NaN(), std::numeric_limits<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>::quiet_NaN() )
683 Возвращает result
```

<a id="sym-1686732"></a>

## std::sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 686 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::sinh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 686–700

```
688 Объявляет — using std::sin;
689 Объявляет — using std::cos;
690 Объявляет — using std::exp;
692 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE sin_y = sin (x.imag());
693 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE cos_y = cos (x.imag());
694 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE exp_xp = exp (x.real());
695 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE exp_xm = BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) / exp_xp;
696 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE sinh_x = (exp_xp - exp_xm) / 2;
697 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE cosh_x = (exp_xp + exp_xm) / 2;
699 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(cos_y * sinh_x, cosh_x * sin_y)
```

<a id="sym-1686733"></a>

## std::cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 702 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::cosh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 702–716

```
704 Объявляет — using std::sin;
705 Объявляет — using std::cos;
706 Объявляет — using std::exp;
708 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE sin_y = sin (x.imag());
709 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE cos_y = cos (x.imag());
710 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE exp_xp = exp (x.real());
711 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE exp_xm = BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) / exp_xp;
712 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE sinh_x = (exp_xp - exp_xm) / 2;
713 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE cosh_x = (exp_xp + exp_xm) / 2;
715 Возвращает complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(cos_y * cosh_x, sin_y * sinh_x)
```

<a id="sym-1686734"></a>

## std::tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 718 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::tanh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 718–724

```
720 Объявляет — const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> ex_plus = std::exp(x);
721 Объявляет — const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> ex_minus = BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) / ex_plus;
723 Возвращает (ex_plus - ex_minus) / (ex_plus + ex_minus)
```

<a id="sym-1686735"></a>

## std::asinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 726 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::asinh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 726–729

```
728 Возвращает std::log(x + std::sqrt((x * x) + BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1)))
```

<a id="sym-1686736"></a>

## std::acosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 731 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::acosh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 731–739

```
733 Объявляет — const BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE my_one(1);
735 Объявляет — const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> zp(x.real() + my_one, x.imag());
736 Объявляет — const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> zm(x.real() - my_one, x.imag());
738 Возвращает std::log(x + (zp * std::sqrt(zm / zp)))
```

<a id="sym-1686737"></a>

## std::atanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 741 · function

```
complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> std::atanh(const complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

AST · строки 741–744

```
743 Возвращает (std::log(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) + x) - std::log(BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE(1) - x)) / 2.0
```

<a id="sym-1686738"></a>

## std::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 747 · function

```
std::basic_ostream<char_type,traits_type> & std::operator <<(std::basic_ostream<char_type,traits_type> & os,const std::complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

Границы Ctags · строки 747–762

```
749 Объявляет — std::basic_ostringstream<char_type, traits_type> ostr;
751 Вызывает ostr.flags(os.flags())
752 Вызывает ostr.imbue(os.getloc())
753 Вызывает ostr.precision(os.precision())
755 Операция — ostr << char_type('(') << x.real() << char_type(',') << x.imag() << char_type(')')
761 Возвращает (os << ostr.str())
```

<a id="sym-1686739"></a>

## std::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_complex_std.hpp, строка 765 · function

```
std::basic_istream<char_type,traits_type> & std::operator >>(std::basic_istream<char_type,traits_type> & is,std::complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE> & x)
```

Границы Ctags · строки 765–810

```
767 Объявляет — BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE rx;
768 Объявляет — BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE ix;
770 Объявляет — char_type the_char;
772 Вызывает static_cast<void>(is >> the_char)
774 Если (the_char == static_cast<char_type>('('))
776   Вызывает static_cast<void>(is >> rx >> the_char)
778   Если (the_char == static_cast<char_type>(','))
780     Вызывает static_cast<void>(is >> ix >> the_char)
782     Если (the_char == static_cast<char_type>(')'))
784       Записывает в x значение complex<BOOST_CSTDFLOAT_EXTENDED_COMPLEX_FLOAT_TYPE>(rx, ix)
786     Иначе
788       Вызывает is.setstate(ios_base::failbit)
791   Иначе
791     Если (the_char == static_cast<char_type>(')'))
793       Записывает в x значение rx
795     Иначе
797       Вызывает is.setstate(ios_base::failbit)
800 Иначе
802   Вызывает static_cast<void>(is.putback(the_char))
804   Вызывает static_cast<void>(is >> rx)
806   Записывает в x значение rx
809 Возвращает is
```

<a id="sym-1686740"></a>

## boost::math::detail::read_string_while

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 45 · function

```
std::string boost::math::detail::read_string_while(std::istream & is,std::string const & permitted_chars)
```

AST · строки 45–77

```
47 Объявляет — std::ios_base::iostate state = std::ios_base::goodbit;
48 Объявляет — const std::istream::sentry sentry_check(is);
49 Объявляет — std::string result;
51 Если (sentry_check)
53   Объявляет — int c = is.rdbuf()->sgetc();
55   Цикл — for (;; c = is.rdbuf()->snextc())
56     Если (std::istream::traits_type::eq_int_type(std::istream::traits_type::eof(), c))
58       Обновляет state операцией |= с std::ios_base::eofbit
59       Выходит из ближайшего цикла или switch — break;
61     Иначе
61       Если (permitted_chars.find_first_of(std::istream::traits_type::to_char_type(c)) == std::string::npos)
65         Выходит из ближайшего цикла или switch — break;
67       Иначе
69         Вызывает result.append(1, std::istream::traits_type::to_char_type(c))
73 Если (!result.size())
74   Обновляет state операцией |= с std::ios_base::failbit
75 Вызывает is.setstate(state)
76 Возвращает result
```

<a id="sym-1686741"></a>

## quadmath_snprintf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 86 · prototype

```
int quadmath_snprintf(char * str,size_t size,const char * format,...)
```

Комментарий исходника

```
Forward declarations of quadruple-precision string functions.
```

<a id="sym-1686742"></a>

## strtoflt128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 87 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t strtoflt128(const char *,char **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686743"></a>

## std::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 92 · function

```
std::basic_ostream<char_type,traits_type> & std::operator <<(std::basic_ostream<char_type,traits_type> & os,const boost::math::cstdfloat::detail::float_internal128_t & x)
```

Границы Ctags с фрагментами · строки 92–181

```
94 Объявляет — std::basic_ostringstream<char_type, traits_type> ostr;
95 Вызывает ostr.flags(os.flags())
96 Вызывает ostr.imbue(os.getloc())
97 Вызывает ostr.precision(os.precision())
99 Объявляет — char my_buffer[64U];
101 Объявляет — const int my_prec = static_cast<int>(os.precision());
102 Объявляет — const int my_digits = ((my_prec == 0) ? 36 : my_prec);
104 Объявляет — const std::ios_base::fmtflags my_flags = os.flags();
106 Объявляет — char my_format_string[8U];
108 Объявляет — std::size_t my_format_string_index = 0U;
110 Записывает в my_format_string[my_format_string_index] значение '%'
111 Операция — ++my_format_string_index
113 Если (my_flags & std::ios_base::showpos)
113   Записывает в my_format_string[my_format_string_index] значение '+'
113   Операция — ++my_format_string_index
114 Если (my_flags & std::ios_base::showpoint)
114   Записывает в my_format_string[my_format_string_index] значение '#'
114   Операция — ++my_format_string_index
116 Записывает в my_format_string[my_format_string_index + 0U] значение '.'
117 Записывает в my_format_string[my_format_string_index + 1U] значение '*'
118 Записывает в my_format_string[my_format_string_index + 2U] значение 'Q'
120 Обновляет my_format_string_index операцией += с 3U
122 Объявляет — char the_notation_char;
124 Если (my_flags & std::ios_base::scientific)
124   Записывает в the_notation_char значение 'e'
125 Иначе
125   Если (my_flags & std::ios_base::fixed)
125     Записывает в the_notation_char значение 'f'
126   Иначе
126     Записывает в the_notation_char значение 'g'
128 Записывает в my_format_string[my_format_string_index + 0U] значение the_notation_char
129 Записывает в my_format_string[my_format_string_index + 1U] значение 0
131 Объявляет — const int v = ::quadmath_snprintf(my_buffer, static_cast<int>(sizeof(my_buffer)), my_format_string, my_digits, x);
137 Если (v < 0)
137   Вызывает BOOST_MATH_THROW_EXCEPTION(std::runtime_error("Formatting of boost::float128_t failed internally in quadmath_snprintf()."))
139 Если (v >= static_cast<int>(sizeof(my_buffer) - 1U))
146   Объявляет — char* my_buffer2 = nullptr;
148   Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
149     Защищённый блок — try
151       Операция — #endif
152       Записывает в my_buffer2 значение new char[v + 3]
153       Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
155       Обработчик исключения — catch(const std::bad_alloc&)
157         Вызывает BOOST_MATH_THROW_EXCEPTION(std::runtime_error("Formatting of boost::float128_t failed while allocating memory."))
160   Объявляет — const int v2 = ::quadmath_snprintf(my_buffer2, v + 3, my_format_string, my_digits, x);
166   Если (v2 >= v + 3)
168     Вызывает BOOST_MATH_THROW_EXCEPTION(std::runtime_error("Formatting of boost::float128_t failed."))
171   Вызывает static_cast<void>(ostr << my_buffer2)
173   Операция — delete [] my_buffer2
175 Иначе
177   Вызывает static_cast<void>(ostr << my_buffer)
180 Возвращает (os << ostr.str())
```

<a id="sym-1686744"></a>

## std::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 184 · function

```
std::basic_istream<char_type,traits_type> & std::operator >>(std::basic_istream<char_type,traits_type> & is,boost::math::cstdfloat::detail::float_internal128_t & x)
```

Границы Ctags · строки 184–205

```
186 Объявляет — std::string str = boost::math::detail::read_string_while(is, "+-eE.0123456789infINFnanNANinfinityINFINITY");
188 Объявляет — char* p_end;
190 Записывает в x значение strtoflt128(str.c_str(), &p_end)
192 Если (static_cast<std::ptrdiff_t>(p_end - str.c_str()) != static_cast<std::ptrdiff_t>(str.length()))
194   Цикл — for(std::string::const_reverse_iterator it = str.rbegin(); it != str.rend(); ++it)
196     Вызывает static_cast<void>(is.putback(*it))
199   Вызывает is.setstate(ios_base::failbit)
201   Вызывает BOOST_MATH_THROW_EXCEPTION(std::runtime_error("Unable to interpret input string as a boost::float128_t"))
204 Возвращает is
```

<a id="sym-1686745"></a>

## boost::math::cstdfloat::detail::format_float_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 226 · function

```
void boost::math::cstdfloat::detail::format_float_string(string_type & str,int my_exp,int digits,const std::ios_base::fmtflags f,const bool iszero)
```

AST · строки 226–407

```
232 Операция — typedef typename string_type::size_type size_type;
234 Объявляет — const bool scientific = ((f & std::ios_base::scientific) == std::ios_base::scientific);
235 Объявляет — const bool fixed = ((f & std::ios_base::fixed) == std::ios_base::fixed);
236 Объявляет — const bool showpoint = ((f & std::ios_base::showpoint) == std::ios_base::showpoint);
237 Объявляет — const bool showpos = ((f & std::ios_base::showpos) == std::ios_base::showpos);
239 Объявляет — const bool b_neg = ((str.size() != 0U) && (str[0] == '-'));
241 Если (b_neg)
243   Вызывает str.erase(0, 1)
246 Если (digits == 0)
248   Записывает в digits значение static_cast<int>((std::max)(str.size(), size_type(16)))
251 Если (iszero || str.empty() || (str.find_first_not_of('0') == string_type::npos))
255   Записывает в str значение "0"
257   Если (scientific || fixed)
259     Вызывает str.append(1, '.')
260     Вызывает str.append(size_type(digits), '0')
262     Если (scientific)
264       Вызывает str.append("e+00")
267   Иначе
269     Если (showpoint)
271       Вызывает str.append(1, '.')
272       Если (digits > 1)
274         Вызывает str.append(size_type(digits - 1), '0')
279   Если (b_neg)
281     Вызывает str.insert(0U, 1U, '-')
283   Иначе
283     Если (showpos)
285       Вызывает str.insert(0U, 1U, '+')
288   Завершает вызов без значения
291 Если (!fixed && !scientific && !showpoint)
294   Объявляет — typename string_type::iterator pos = str.end();
296   Цикл с условием — while(pos != str.begin() && *--pos == '0')
296     Операция — ;
298   Если (pos != str.end())
300     Операция — ++pos
303   Вызывает str.erase(pos, str.end())
305   Если (str.empty())
307     Записывает в str значение '0'
310 Иначе
310   Если (!fixed || (my_exp >= 0))
314     Объявляет — std::ptrdiff_t chars = static_cast<std::ptrdiff_t>(str.size());
315     Записывает в chars значение digits - chars
317     Если (scientific)
319       Операция — ++chars
322     Если (chars > 0)
324       Вызывает str.append(static_cast<size_type>(chars), '0')
328 Если (fixed || (!scientific && (my_exp >= -4) && (my_exp < digits)))
330   Если ((1 + my_exp) > static_cast<int>(str.size()))
333     Вызывает str.append(static_cast<size_type>((1 + my_exp) - static_cast<int>(str.size())), '0')
335     Если (showpoint || fixed)
337       Вызывает str.append(".")
340   Иначе
340     Если (my_exp + 1 < static_cast<int>(str.size()))
342       Если (my_exp < 0)
344         Вызывает str.insert(0U, static_cast<size_type>(-1 - my_exp), '0')
345         Вызывает str.insert(0U, "0.")
347       Иначе
350         Вызывает str.insert(static_cast<size_type>(my_exp + 1), 1, '.')
353     Иначе
353       Если (showpoint || fixed)
355         Обновляет str операцией += с "."
358   Если (fixed)
361     Объявляет — int l = static_cast<int>(str.find('.') + 1U);
362     Записывает в l значение digits - (static_cast<int>(str.size()) - l)
364     Если (l > 0)
366       Вызывает str.append(size_type(l), '0')
370 Иначе
373   Если (showpoint || (str.size() > 1))
375     Вызывает str.insert(1U, 1U, '.')
378   Вызывает str.append(1U, 'e')
380   Объявляет — string_type e = std::to_string(std::abs(my_exp));
382   Если (e.size() < 2U)
384     Вызывает e.insert(0U, 2U - e.size(), '0')
387   Если (my_exp < 0)
389     Вызывает e.insert(0U, 1U, '-')
391   Иначе
393     Вызывает e.insert(0U, 1U, '+')
396   Вызывает str.append(e)
399 Если (b_neg)
401   Вызывает str.insert(0U, 1U, '-')
403 Иначе
403   Если (showpos)
405     Вызывает str.insert(0U, 1U, '+')
```

<a id="sym-1686746"></a>

## boost::math::cstdfloat::detail::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 409 · function

```
void boost::math::cstdfloat::detail::eval_convert_to(type_a * pa,const float_type & cb)
```

AST · строки 409–409

```
409 Записывает в *pa значение static_cast<type_a>(cb)
```

<a id="sym-1686747"></a>

## boost::math::cstdfloat::detail::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 410 · function

```
void boost::math::cstdfloat::detail::eval_add(float_type & b,const type_a & a)
```

AST · строки 410–410

```
410 Обновляет b операцией += с a
```

<a id="sym-1686748"></a>

## boost::math::cstdfloat::detail::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 411 · function

```
void boost::math::cstdfloat::detail::eval_subtract(float_type & b,const type_a & a)
```

AST · строки 411–411

```
411 Обновляет b операцией -= с a
```

<a id="sym-1686749"></a>

## boost::math::cstdfloat::detail::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 412 · function

```
void boost::math::cstdfloat::detail::eval_multiply(float_type & b,const type_a & a)
```

AST · строки 412–412

```
412 Обновляет b операцией *= с a
```

<a id="sym-1686750"></a>

## boost::math::cstdfloat::detail::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 413 · function

```
void boost::math::cstdfloat::detail::eval_multiply(float_type & b,const float_type & cb,const float_type & cb2)
```

AST · строки 413–413

```
413 Записывает в b значение (cb * cb2)
```

<a id="sym-1686751"></a>

## boost::math::cstdfloat::detail::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 414 · function

```
void boost::math::cstdfloat::detail::eval_divide(float_type & b,const type_a & a)
```

AST · строки 414–414

```
414 Обновляет b операцией /= с a
```

<a id="sym-1686752"></a>

## boost::math::cstdfloat::detail::eval_log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 415 · function

```
void boost::math::cstdfloat::detail::eval_log10(float_type & b,const float_type & cb)
```

AST · строки 415–415

```
415 Записывает в b значение std::log10(cb)
```

<a id="sym-1686753"></a>

## boost::math::cstdfloat::detail::eval_floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 416 · function

```
void boost::math::cstdfloat::detail::eval_floor(float_type & b,const float_type & cb)
```

AST · строки 416–416

```
416 Записывает в b значение std::floor(cb)
```

<a id="sym-1686754"></a>

## boost::math::cstdfloat::detail::round_string_up_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 418 · function

```
void boost::math::cstdfloat::detail::round_string_up_at(std::string & s,int pos,int & expon)
```

AST · строки 418–443

```
423 Если (pos < 0)
425   Вызывает s.insert(0U, 1U, '1')
426   Вызывает s.erase(s.size() - 1U)
427   Операция — ++expon
429 Иначе
429   Если (s[pos] == '9')
431     Записывает в s[pos] значение '0'
432     Вызывает round_string_up_at(s, pos - 1, expon)
434   Иначе
436     Если ((pos == 0) && (s[pos] == '0') && (s.size() == 1))
438       Операция — ++expon
441     Операция — ++s[pos]
```

<a id="sym-1686755"></a>

## boost::math::cstdfloat::detail::convert_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 446 · function

```
std::string boost::math::cstdfloat::detail::convert_to_string(float_type & x,std::streamsize digits,const std::ios_base::fmtflags f)
```

AST · строки 446–614

```
450 Объявляет — const bool isneg = (x < 0);
451 Объявляет — const bool iszero = ((!isneg) ? bool(+x < (std::numeric_limits<float_type>::min)()) : bool(-x < (std::numeric_limits<float_type>::min)()));
453 Объявляет — const bool isnan = (x != x);
454 Объявляет — const bool isinf = ((!isneg) ? bool(+x > (std::numeric_limits<float_type>::max)()) : bool(-x > (std::numeric_limits<float_type>::max)()));
457 Объявляет — int expon = 0;
459 Если (digits <= 0)
459   Записывает в digits значение std::numeric_limits<float_type>::max_digits10
461 Объявляет — const int org_digits = static_cast<int>(digits);
463 Объявляет — std::string result;
465 Если (iszero)
467   Записывает в result значение "0"
469 Иначе
469   Если (isinf)
471     Если (x < 0)
473       Возвращает "-inf"
475     Иначе
477       Возвращает ((f & std::ios_base::showpos) == std::ios_base::showpos) ? "+inf" : "inf"
480   Иначе
480     Если (isnan)
482       Возвращает "nan"
484     Иначе
487       Если (isneg)
487         Записывает в x значение -x
489       Объявляет — float_type t;
490       Объявляет — constexpr float_type ten = 10;
492       Вызывает eval_log10(t, x)
493       Вызывает eval_floor(t, t)
494       Вызывает eval_convert_to(&expon, t)
496       Если (-expon > std::numeric_limits<float_type>::max_exponent10 - 3)
498         Объявляет — int e = -expon / 2;
500         Объявляет — const float_type t2 = boost::math::cstdfloat::detail::pown(ten, e);
502         Вызывает eval_multiply(t, t2, x)
503         Вызывает eval_multiply(t, t2)
505         Если ((expon & 1) != 0)
507           Вызывает eval_multiply(t, ten)
510       Иначе
512         Записывает в t значение boost::math::cstdfloat::detail::pown(ten, -expon)
513         Вызывает eval_multiply(t, x)
517       Если (t < 1)
519         Вызывает eval_multiply(t, 10)
521         Операция — --expon
523       Иначе
523         Если (t >= 10)
525           Вызывает eval_divide(t, 10)
527           Операция — ++expon
530       Объявляет — float_type digit;
531       Объявляет — int cdigit;
534       Если (((f & std::ios_base::fixed) == std::ios_base::fixed) && (expon != -1))
536         Обновляет digits операцией += с (expon + 1)
539       Если ((f & std::ios_base::scientific) == std::ios_base::scientific)
541         Операция — ++digits
545       Цикл — for(int i = 0; i < digits; ++i)
547         Вызывает eval_floor(digit, t)
548         Вызывает eval_convert_to(&cdigit, digit)
550         Обновляет result операцией += с static_cast<char>('0' + cdigit)
552         Вызывает eval_subtract(t, digit)
553         Вызывает eval_multiply(t, ten)
555       Если (result.size() == 0)
556         Записывает в result значение "0"
559       Если (digits >= 0)
561         Вызывает eval_floor(digit, t)
562         Вызывает eval_convert_to(&cdigit, digit)
563         Вызывает eval_subtract(t, digit)
565         Если ((cdigit == 5) && (t == 0))
569           Если ((static_cast<int>(*result.rbegin() - '0') & 1) != 0)
571             Вызывает round_string_up_at(result, static_cast<int>(result.size() - 1U), expon)
572             Если (digits == 0)
572               Записывает в digits значение 1
575         Иначе
575           Если (cdigit >= 5)
577             Вызывает round_string_up_at(result, static_cast<int>(result.size() - 1u), expon)
578             Если (digits == 0)
578               Записывает в digits значение 1
583 Цикл с условием — while((result.size() > static_cast<std::string::size_type>(digits)) && result.size())
587   Если (result.size() > 1U)
589     Вызывает result.erase(result.size() - 1U)
591   Иначе
593     Если (expon > 0)
595       Операция — --expon
597     Иначе
599       Операция — ++expon
602     Операция — ++digits
606 Если (isneg)
608   Вызывает result.insert(0U, 1U, '-')
611 Вызывает format_float_string(result, expon, org_digits, f, iszero)
613 Возвращает result
```

<a id="sym-1686756"></a>

## boost::math::cstdfloat::detail::convert_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 617 · function

```
bool boost::math::cstdfloat::detail::convert_from_string(float_type & value,const char * p)
```

AST · строки 617–771

```
619 Записывает в value значение 0
621 Если ((p == nullptr) || (*p == '\0'))
623   Возвращает false
626 Объявляет — bool is_neg = false;
627 Объявляет — bool is_neg_expon = false;
629 Объявляет — constexpr int ten = 10;
631 Объявляет — int expon = 0;
632 Объявляет — int digits_seen = 0;
634 Объявляет — constexpr int max_digits = std::numeric_limits<float_type>::max_digits10 + 1;
636 Если (*p == '+')
638   Операция — ++p
640 Иначе
640   Если (*p == '-')
642     Записывает в is_neg значение true
643     Операция — ++p
646 Объявляет — const bool isnan = ((std::strcmp(p, "nan") == 0) || (std::strcmp(p, "NaN") == 0) || (std::strcmp(p, "NAN") == 0));
648 Если (isnan)
650   Вызывает eval_divide(value, 0)
652   Если (is_neg)
654     Записывает в value значение -value
657   Возвращает true
660 Объявляет — const bool isinf = ((std::strcmp(p, "inf") == 0) || (std::strcmp(p, "Inf") == 0) || (std::strcmp(p, "INF") == 0));
662 Если (isinf)
664   Записывает в value значение 1
665   Вызывает eval_divide(value, 0)
667   Если (is_neg)
669     Записывает в value значение -value
672   Возвращает true
676 Цикл с условием — while(std::isdigit(*p))
678   Вызывает eval_multiply(value, ten)
679   Вызывает eval_add(value, static_cast<int>(*p - '0'))
680   Операция — ++p
681   Операция — ++digits_seen
684 Если (*p == '.')
689   Операция — ++p
691   Цикл с условием — while(std::isdigit(*p))
693     Вызывает eval_multiply(value, ten)
694     Вызывает eval_add(value, static_cast<int>(*p - '0'))
695     Операция — ++p
696     Операция — --expon
698     Если (++digits_seen > max_digits)
700       Выходит из ближайшего цикла или switch — break;
704   Цикл с условием — while(std::isdigit(*p))
706     Операция — ++p
711 Если ((*p == 'e') || (*p == 'E'))
713   Операция — ++p
715   Если (*p == '+')
717     Операция — ++p
719   Иначе
719     Если (*p == '-')
721       Записывает в is_neg_expon значение true
722       Операция — ++p
725   Объявляет — int e2 = 0;
727   Цикл с условием — while(std::isdigit(*p))
729     Обновляет e2 операцией *= с 10
730     Обновляет e2 операцией += с (*p - '0')
731     Операция — ++p
734   Если (is_neg_expon)
736     Записывает в e2 значение -e2
739   Обновляет expon операцией += с e2
742 Если (expon)
747   Объявляет — float_type t;
748   Записывает в t значение ten
750   Если (expon > (std::numeric_limits<float_type>::min_exponent10 + 2))
752     Записывает в t значение boost::math::cstdfloat::detail::pown(t, expon)
753     Вызывает eval_multiply(value, t)
755   Иначе
757     Записывает в t значение boost::math::cstdfloat::detail::pown(t, (expon + digits_seen + 1))
758     Вызывает eval_multiply(value, t)
759     Записывает в t значение ten
760     Записывает в t значение boost::math::cstdfloat::detail::pown(t, (-digits_seen - 1))
761     Вызывает eval_multiply(value, t)
765 Если (is_neg)
767   Записывает в value значение -value
770 Возвращает (*p == '\0')
```

<a id="sym-1686757"></a>

## std::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 777 · function

```
std::basic_ostream<char_type,traits_type> & std::operator <<(std::basic_ostream<char_type,traits_type> & os,const boost::math::cstdfloat::detail::float_internal128_t & x)
```

Границы Ctags · строки 777–793

```
779 Объявляет — boost::math::cstdfloat::detail::float_internal128_t non_const_x = x;
781 Объявляет — const std::string str = boost::math::cstdfloat::detail::convert_to_string(non_const_x, os.precision(), os.flags());
785 Объявляет — std::basic_ostringstream<char_type, traits_type> ostr;
786 Вызывает ostr.flags(os.flags())
787 Вызывает ostr.imbue(os.getloc())
788 Вызывает ostr.precision(os.precision())
790 Вызывает static_cast<void>(ostr << str)
792 Возвращает (os << ostr.str())
```

<a id="sym-1686758"></a>

## std::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_iostream.hpp, строка 796 · function

```
std::basic_istream<char_type,traits_type> & std::operator >>(std::basic_istream<char_type,traits_type> & is,boost::math::cstdfloat::detail::float_internal128_t & x)
```

Границы Ctags · строки 796–815

```
798 Объявляет — std::string str = boost::math::detail::read_string_while(is, "+-eE.0123456789infINFnanNANinfinityINFINITY");
800 Объявляет — const bool conversion_is_ok = boost::math::cstdfloat::detail::convert_from_string(x, str.c_str());
802 Если (false == conversion_is_ok)
804   Цикл — for(std::string::const_reverse_iterator it = str.rbegin(); it != str.rend(); ++it)
806     Вызывает static_cast<void>(is.putback(*it))
809   Вызывает is.setstate(ios_base::failbit)
811   Вызывает BOOST_MATH_THROW_EXCEPTION(std::runtime_error("Unable to interpret input string as a boost::float128_t"))
814 Возвращает is
```

<a id="sym-1686759"></a>

## BOOST_CSTDFLOAT_FLOAT128_SQRT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_limits.hpp, строка 41 · prototype

```
boost::math::cstdfloat::detail::float_internal128_t BOOST_CSTDFLOAT_FLOAT128_SQRT(boost::math::cstdfloat::detail::float_internal128_t)
```

Комментарий исходника

```
Forward declaration of the quadruple-precision square root function.
```

<a id="sym-1686760"></a>

## std::numeric_limits::boost::math::cstdfloat::detail::float_internal128_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_limits.hpp, строка 50 · function

```
std::numeric_limits::boost::math::cstdfloat::detail::float_internal128_t(min)
```

Границы Ctags · строки 50–50

```
50 Возвращает BOOST_CSTDFLOAT_FLOAT128_MIN
```

<a id="sym-1686761"></a>

## std::numeric_limits::boost::math::cstdfloat::detail::float_internal128_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_limits.hpp, строка 51 · function

```
std::numeric_limits::boost::math::cstdfloat::detail::float_internal128_t(max)
```

Границы Ctags · строки 51–51

```
51 Возвращает BOOST_CSTDFLOAT_FLOAT128_MAX
```

<a id="sym-1686762"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_limits.hpp, строка 52 · function

```
boost::math::cstdfloat::detail::float_internal128_t std::numeric_limits::lowest()
```

AST · строки 52–52

```
52 Возвращает -(max)()
```

<a id="sym-1686763"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_limits.hpp, строка 60 · function

```
boost::math::cstdfloat::detail::float_internal128_t std::numeric_limits::epsilon()
```

AST · строки 60–60

```
60 Возвращает BOOST_CSTDFLOAT_FLOAT128_EPS
```

<a id="sym-1686764"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_limits.hpp, строка 61 · function

```
boost::math::cstdfloat::detail::float_internal128_t std::numeric_limits::round_error()
```

Возвращает результат BOOST_FLOAT128_C с аргументами 0.5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает BOOST_FLOAT128_C(0.5)
```

<a id="sym-1686765"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_limits.hpp, строка 71 · function

```
boost::math::cstdfloat::detail::float_internal128_t std::numeric_limits::infinity()
```

AST · строки 71–71

```
71 Возвращает BOOST_FLOAT128_C(1.0) / BOOST_FLOAT128_C(0.0)
```

<a id="sym-1686766"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_limits.hpp, строка 72 · function

```
boost::math::cstdfloat::detail::float_internal128_t std::numeric_limits::quiet_NaN()
```

AST · строки 72–72

```
72 Возвращает -(::BOOST_CSTDFLOAT_FLOAT128_SQRT(BOOST_FLOAT128_C(-1.0)))
```

<a id="sym-1686767"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_limits.hpp, строка 73 · function

```
boost::math::cstdfloat::detail::float_internal128_t std::numeric_limits::signaling_NaN()
```

Возвращает результат BOOST_FLOAT128_C с аргументами 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает BOOST_FLOAT128_C(0.0)
```

<a id="sym-1686768"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/cstdfloat/cstdfloat_limits.hpp, строка 74 · function

```
boost::math::cstdfloat::detail::float_internal128_t std::numeric_limits::denorm_min()
```

AST · строки 74–74

```
74 Возвращает BOOST_CSTDFLOAT_FLOAT128_DENORM_MIN
```

<a id="sym-1686769"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 134 · prototype

```
boost::math::differentiation::autodiff_v1::detail::fvar::fvar()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1686770"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 137 · prototype

```
boost::math::differentiation::autodiff_v1::detail::fvar::fvar(root_type const &,bool const is_variable)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1687.md#sym-1686888) · [вариант 2](symbols-1688.md#sym-1687039)

Комментарий исходника

```
Initialize a variable or constant.
```

<a id="sym-1686771"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 140 · prototype

```
boost::math::differentiation::autodiff_v1::detail::fvar::fvar(fvar const &)
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1686772"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 144 · prototype

```
boost::math::differentiation::autodiff_v1::detail::fvar::fvar(fvar<RealType2,Order2> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686889)

Комментарий исходника

```
Be aware of implicit casting from one fvar<> type to another by this copy constructor.
```

<a id="sym-1686773"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 147 · prototype

```
boost::math::differentiation::autodiff_v1::detail::fvar::fvar(root_type const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686890)

Комментарий исходника

```
RealType(ca) | RealType | RealType is copy constructible from the arithmetic types.
```

<a id="sym-1686774"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 150 · prototype

```
boost::math::differentiation::autodiff_v1::detail::fvar::fvar(RealType2 const & ca)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686891)

<a id="sym-1686775"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 153 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::operator =(fvar const &)
```

Явное объявление · строки 153–153

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1686776"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 161 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::operator +=(fvar<RealType2,Order2> const &)
```

Комментарий исходника

```
r += cr | RealType& | Adds cr to r.
```

<a id="sym-1686777"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 164 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::operator +=(root_type const &)
```

Комментарий исходника

```
r += ca | RealType& | Adds ar to r.
```

<a id="sym-1686778"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 168 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::operator -=(fvar<RealType2,Order2> const &)
```

Комментарий исходника

```
r -= cr | RealType& | Subtracts cr from r.
```

<a id="sym-1686779"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 171 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::operator -=(root_type const &)
```

Комментарий исходника

```
r -= ca | RealType& | Subtracts ca from r.
```

<a id="sym-1686780"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 175 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::operator *=(fvar<RealType2,Order2> const &)
```

Комментарий исходника

```
r *= cr | RealType& | Multiplies r by cr.
```

<a id="sym-1686781"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 178 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::operator *=(root_type const &)
```

Комментарий исходника

```
r *= ca | RealType& | Multiplies r by ca.
```

<a id="sym-1686782"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 182 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::operator /=(fvar<RealType2,Order2> const &)
```

Комментарий исходника

```
r /= cr | RealType& | Divides r by cr.
```

<a id="sym-1686783"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 185 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::operator /=(root_type const &)
```

Комментарий исходника

```
r /= ca | RealType& | Divides r by ca.
```

<a id="sym-1686784"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 188 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::operator -() const
```

Комментарий исходника

```
-r | RealType | Unary Negation.
```

<a id="sym-1686785"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 191 · prototype

```
fvar const & boost::math::differentiation::autodiff_v1::detail::fvar::operator +() const
```

Комментарий исходника

```
+r | RealType& | Identity Operation.
```

<a id="sym-1686786"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 195 · prototype

```
promote<fvar,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::fvar::operator +(fvar<RealType2,Order2> const &) const
```

Комментарий исходника

```
cr + cr2 | RealType | Binary Addition
```

<a id="sym-1686787"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 198 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::operator +(root_type const &) const
```

Комментарий исходника

```
cr + ca | RealType | Binary Addition
```

<a id="sym-1686788"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 207 · prototype

```
promote<fvar,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::fvar::operator -(fvar<RealType2,Order2> const &) const
```

Комментарий исходника

```
cr - cr2 | RealType | Binary Subtraction
```

<a id="sym-1686789"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 210 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::operator -(root_type const &) const
```

Комментарий исходника

```
cr - ca | RealType | Binary Subtraction
```

<a id="sym-1686790"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 219 · prototype

```
promote<fvar,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::fvar::operator *(fvar<RealType2,Order2> const &) const
```

Комментарий исходника

```
cr * cr2 | RealType | Binary Multiplication
```

<a id="sym-1686791"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 222 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::operator *(root_type const &) const
```

Комментарий исходника

```
cr * ca | RealType | Binary Multiplication
```

<a id="sym-1686792"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 231 · prototype

```
promote<fvar,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::fvar::operator /(fvar<RealType2,Order2> const &) const
```

Комментарий исходника

```
cr / cr2 | RealType | Binary Subtraction
```

<a id="sym-1686793"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 234 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::operator /(root_type const &) const
```

Комментарий исходника

```
cr / ca | RealType | Binary Subtraction
```

<a id="sym-1686794"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 245 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator ==(fvar<RealType2,Order2> const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686915)

Комментарий исходника

```
cr == cr2 | bool | Equality Comparison
```

<a id="sym-1686795"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 248 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator ==(root_type const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686916)

Комментарий исходника

```
cr == ca | bool | Equality Comparison
```

<a id="sym-1686796"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 256 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator !=(fvar<RealType2,Order2> const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686918)

Комментарий исходника

```
cr != cr2 | bool | Inequality Comparison
```

<a id="sym-1686797"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 259 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator !=(root_type const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686919)

Комментарий исходника

```
cr != ca | bool | Inequality Comparison
```

<a id="sym-1686798"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 267 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator <=(fvar<RealType2,Order2> const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686921)

Комментарий исходника

```
cr <= cr2 | bool | Less than equal to.
```

<a id="sym-1686799"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 270 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator <=(root_type const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686922)

Комментарий исходника

```
cr <= ca | bool | Less than equal to.
```

<a id="sym-1686800"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 278 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator >=(fvar<RealType2,Order2> const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686924)

Комментарий исходника

```
cr >= cr2 | bool | Greater than equal to.
```

<a id="sym-1686801"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 281 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator >=(root_type const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686925)

Комментарий исходника

```
cr >= ca | bool | Greater than equal to.
```

<a id="sym-1686802"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 289 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator <(fvar<RealType2,Order2> const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686927)

Комментарий исходника

```
cr < cr2 | bool | Less than comparison.
```

<a id="sym-1686803"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 292 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator <(root_type const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686928)

Комментарий исходника

```
cr < ca | bool | Less than comparison.
```

<a id="sym-1686804"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 300 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator >(fvar<RealType2,Order2> const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686930)

Комментарий исходника

```
cr > cr2 | bool | Greater than comparison.
```

<a id="sym-1686805"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 303 · prototype

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator >(root_type const &) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686931)

Комментарий исходника

```
cr > ca | bool | Greater than comparison.
```

<a id="sym-1686806"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 311 · prototype

```
get_type_at<RealType,sizeof...(Orders)> boost::math::differentiation::autodiff_v1::detail::fvar::at(size_t order,Orders...orders) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1687.md#sym-1686949) · [вариант 2](symbols-1688.md#sym-1687044)

Комментарий исходника

```
Will throw std::out_of_range if Order < order.
```

<a id="sym-1686807"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::derivative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 314 · prototype

```
get_type_at<fvar,sizeof...(Orders)> boost::math::differentiation::autodiff_v1::detail::fvar::derivative(Orders...orders) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1686808"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 316 · prototype

```
const RealType & boost::math::differentiation::autodiff_v1::detail::fvar::operator [](size_t) const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686951)

<a id="sym-1686809"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 318 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::inverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1686810"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 320 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::negate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1686811"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator root_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 326 · prototype

```
boost::math::differentiation::autodiff_v1::detail::fvar::operator root_type() const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686962)

<a id="sym-1686812"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 329 · prototype

```
boost::math::differentiation::autodiff_v1::detail::fvar::operator T() const
```

[Разбор связанной реализации](symbols-1687.md#sym-1686963)

<a id="sym-1686813"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::set_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 331 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::set_root(root_type const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1686814"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 335 · prototype

```
promote<fvar<RealType,Order>,Fvar,Fvars...> boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients(size_t const order,Func const & f,Fvar const & cr,Fvars &&...fvars) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1687.md#sym-1686933) · [вариант 2](symbols-1688.md#sym-1687050)

Комментарий исходника

```
Apply coefficients using horner method.
```

<a id="sym-1686815"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 341 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients(size_t const order,Func const & f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1686816"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 345 · prototype

```
promote<fvar<RealType,Order>,Fvar,Fvars...> boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner(size_t const order,Func const & f,Fvar const & cr,Fvars &&...fvars) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1687.md#sym-1686937) · [вариант 2](symbols-1688.md#sym-1687051)

Комментарий исходника

```
Use when function returns derivative(i)/factorial(i) and may have some infinite derivatives.
```

<a id="sym-1686817"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 351 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner(size_t const order,Func const & f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1686818"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 355 · prototype

```
promote<fvar<RealType,Order>,Fvar,Fvars...> boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives(size_t const order,Func const & f,Fvar const & cr,Fvars &&...fvars) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1687.md#sym-1686941) · [вариант 2](symbols-1688.md#sym-1687052)

Комментарий исходника

```
Apply derivatives using horner method.
```

<a id="sym-1686819"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 361 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives(size_t const order,Func const & f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1686820"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 365 · prototype

```
promote<fvar<RealType,Order>,Fvar,Fvars...> boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner(size_t const order,Func const & f,Fvar const & cr,Fvars &&...fvars) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1687.md#sym-1686945) · [вариант 2](symbols-1688.md#sym-1687053)

Употребления имени в той же области · [строка 1326](symbols-1687.md#sym-1686959)

Комментарий исходника

```
Use when function returns derivative(i) and may have some infinite derivatives.
```

<a id="sym-1686821"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 371 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner(size_t const order,Func const & f) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1326](symbols-1687.md#sym-1686959)

<a id="sym-1686822"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_inner_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 374 · prototype

```
RealType boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_inner_product(size_t z0,size_t isum0,size_t m0,fvar const & cr,size_t z1,size_t isum1,size_t m1,size_t j) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1686823"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 383 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply(size_t z0,size_t isum0,fvar const & cr,size_t z1,size_t isum1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1686824"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 385 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply(size_t z0,size_t isum0,root_type const & ca) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1686825"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::inverse_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 387 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::inverse_apply() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1686826"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::multiply_assign_by_root_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 389 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::multiply_assign_by_root_type(bool is_root,root_type const &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 743](symbols-1687.md#sym-1686897)

<a id="sym-1686827"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 400 · prototype

```
void boost::math::differentiation::autodiff_v1::detail::fvar::fvar_cpp11(std::true_type,RootType const & ca,bool const is_variable)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687040)

<a id="sym-1686828"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 403 · prototype

```
void boost::math::differentiation::autodiff_v1::detail::fvar::fvar_cpp11(std::false_type,RootType const & ca,bool const is_variable)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687041)

<a id="sym-1686829"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::at_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 406 · prototype

```
get_type_at<RealType,sizeof...(Orders)> boost::math::differentiation::autodiff_v1::detail::fvar::at_cpp11(std::true_type,size_t order,Orders...orders) const
```

[Разбор связанной реализации](symbols-1688.md#sym-1687042)

<a id="sym-1686830"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::at_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 409 · prototype

```
get_type_at<RealType,sizeof...(Orders)> boost::math::differentiation::autodiff_v1::detail::fvar::at_cpp11(std::false_type,size_t order,Orders...orders) const
```

[Разбор связанной реализации](symbols-1688.md#sym-1687043)

<a id="sym-1686831"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 412 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply_cpp11(std::true_type,SizeType z0,size_t isum0,fvar const & cr,size_t z1,size_t isum1) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 253](symbols-1688.md#sym-1687056) · [строка 287](symbols-1688.md#sym-1687059)

<a id="sym-1686832"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 420 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply_cpp11(std::false_type,SizeType z0,size_t isum0,fvar const & cr,size_t z1,size_t isum1) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 253](symbols-1688.md#sym-1687056) · [строка 287](symbols-1688.md#sym-1687059)

<a id="sym-1686833"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 428 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply_cpp11(std::true_type,SizeType z0,size_t isum0,root_type const & ca) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 253](symbols-1688.md#sym-1687056) · [строка 287](symbols-1688.md#sym-1687059)

<a id="sym-1686834"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 431 · prototype

```
fvar boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply_cpp11(std::false_type,SizeType z0,size_t isum0,root_type const & ca) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 253](symbols-1688.md#sym-1687056) · [строка 287](symbols-1688.md#sym-1687059)

<a id="sym-1686835"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::multiply_assign_by_root_type_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 434 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::multiply_assign_by_root_type_cpp11(std::true_type,bool is_root,RootType const & ca)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 319](symbols-1688.md#sym-1687062)

<a id="sym-1686836"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::multiply_assign_by_root_type_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 437 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::multiply_assign_by_root_type_cpp11(std::false_type,bool is_root,RootType const & ca)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 319](symbols-1688.md#sym-1687062)

<a id="sym-1686837"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::negate_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 440 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::negate_cpp11(std::true_type,RootType const &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 338](symbols-1688.md#sym-1687067)

<a id="sym-1686838"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::negate_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 443 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::negate_cpp11(std::false_type,RootType const &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 338](symbols-1688.md#sym-1687067)

<a id="sym-1686839"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::set_root_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 446 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::set_root_cpp11(std::true_type,RootType const & root)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 357](symbols-1688.md#sym-1687070)

<a id="sym-1686840"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::set_root_cpp11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 449 · prototype

```
fvar & boost::math::differentiation::autodiff_v1::detail::fvar::set_root_cpp11(std::false_type,RootType const & root)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 357](symbols-1688.md#sym-1687070)

<a id="sym-1686841"></a>

## boost::math::differentiation::autodiff_v1::detail::fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 457 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fabs(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686965)

Комментарий исходника

```
fabs(cr1) | RealType
```

<a id="sym-1686842"></a>

## boost::math::differentiation::autodiff_v1::detail::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 461 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::abs(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686966)

Комментарий исходника

```
abs(cr1) | RealType
```

<a id="sym-1686843"></a>

## boost::math::differentiation::autodiff_v1::detail::ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 465 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::ceil(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686967)

Комментарий исходника

```
ceil(cr1) | RealType
```

<a id="sym-1686844"></a>

## boost::math::differentiation::autodiff_v1::detail::floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 469 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::floor(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686968)

Комментарий исходника

```
floor(cr1) | RealType
```

<a id="sym-1686845"></a>

## boost::math::differentiation::autodiff_v1::detail::exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 473 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::exp(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686969)

Комментарий исходника

```
exp(cr1) | RealType
```

<a id="sym-1686846"></a>

## boost::math::differentiation::autodiff_v1::detail::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 477 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::pow(fvar<RealType,Order> const &,typename fvar<RealType,Order>::root_type const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686971)

Комментарий исходника

```
pow(cr, ca) | RealType
```

<a id="sym-1686847"></a>

## boost::math::differentiation::autodiff_v1::detail::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 481 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::pow(typename fvar<RealType,Order>::root_type const &,fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686974)

Комментарий исходника

```
pow(ca, cr) | RealType
```

<a id="sym-1686848"></a>

## boost::math::differentiation::autodiff_v1::detail::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 485 · prototype

```
promote<fvar<RealType1,Order1>,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::pow(fvar<RealType1,Order1> const &,fvar<RealType2,Order2> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686976)

Комментарий исходника

```
pow(cr1, cr2) | RealType
```

<a id="sym-1686849"></a>

## boost::math::differentiation::autodiff_v1::detail::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 490 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::sqrt(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686978)

Комментарий исходника

```
sqrt(cr1) | RealType
```

<a id="sym-1686850"></a>

## boost::math::differentiation::autodiff_v1::detail::log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 494 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::log(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686980)

Комментарий исходника

```
log(cr1) | RealType
```

<a id="sym-1686851"></a>

## boost::math::differentiation::autodiff_v1::detail::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 498 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::frexp(fvar<RealType,Order> const &,int *)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686982)

Комментарий исходника

```
frexp(cr1, &i) | RealType
```

<a id="sym-1686852"></a>

## boost::math::differentiation::autodiff_v1::detail::ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 502 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::ldexp(fvar<RealType,Order> const &,int)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686983)

Комментарий исходника

```
ldexp(cr1, i) | RealType
```

<a id="sym-1686853"></a>

## boost::math::differentiation::autodiff_v1::detail::cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 506 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::cos(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686984)

Комментарий исходника

```
cos(cr1) | RealType
```

<a id="sym-1686854"></a>

## boost::math::differentiation::autodiff_v1::detail::sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 510 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::sin(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686986)

Комментарий исходника

```
sin(cr1) | RealType
```

<a id="sym-1686855"></a>

## boost::math::differentiation::autodiff_v1::detail::asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 514 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::asin(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686988)

Комментарий исходника

```
asin(cr1) | RealType
```

<a id="sym-1686856"></a>

## boost::math::differentiation::autodiff_v1::detail::tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 518 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::tan(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686990)

Комментарий исходника

```
tan(cr1) | RealType
```

<a id="sym-1686857"></a>

## boost::math::differentiation::autodiff_v1::detail::atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 522 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::atan(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686992)

Комментарий исходника

```
atan(cr1) | RealType
```

<a id="sym-1686858"></a>

## boost::math::differentiation::autodiff_v1::detail::atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 526 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::atan2(fvar<RealType,Order> const &,typename fvar<RealType,Order>::root_type const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686994)

Комментарий исходника

```
atan2(cr, ca) | RealType
```

<a id="sym-1686859"></a>

## boost::math::differentiation::autodiff_v1::detail::atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 530 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::atan2(typename fvar<RealType,Order>::root_type const &,fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686996)

Комментарий исходника

```
atan2(ca, cr) | RealType
```

<a id="sym-1686860"></a>

## boost::math::differentiation::autodiff_v1::detail::atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 534 · prototype

```
promote<fvar<RealType1,Order1>,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::atan2(fvar<RealType1,Order1> const &,fvar<RealType2,Order2> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1686998)

Комментарий исходника

```
atan2(cr1, cr2) | RealType
```

<a id="sym-1686861"></a>

## boost::math::differentiation::autodiff_v1::detail::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 539 · prototype

```
promote<fvar<RealType1,Order1>,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::fmod(fvar<RealType1,Order1> const &,fvar<RealType2,Order2> const &)
```

[Разбор связанной реализации](symbols-1687.md#sym-1687000)

Комментарий исходника

```
fmod(cr1,cr2) | RealType
```

<a id="sym-1686862"></a>

## boost::math::differentiation::autodiff_v1::detail::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 544 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::round(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687001)

Комментарий исходника

```
round(cr1) | RealType
```

<a id="sym-1686863"></a>

## boost::math::differentiation::autodiff_v1::detail::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 548 · prototype

```
int boost::math::differentiation::autodiff_v1::detail::iround(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687002)

Комментарий исходника

```
iround(cr1) | int
```

<a id="sym-1686864"></a>

## boost::math::differentiation::autodiff_v1::detail::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 551 · prototype

```
long boost::math::differentiation::autodiff_v1::detail::lround(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687003)

<a id="sym-1686865"></a>

## boost::math::differentiation::autodiff_v1::detail::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 554 · prototype

```
long long boost::math::differentiation::autodiff_v1::detail::llround(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687004)

<a id="sym-1686866"></a>

## boost::math::differentiation::autodiff_v1::detail::trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 558 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::trunc(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687005)

Комментарий исходника

```
trunc(cr1) | RealType
```

<a id="sym-1686867"></a>

## boost::math::differentiation::autodiff_v1::detail::truncl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 561 · prototype

```
long double boost::math::differentiation::autodiff_v1::detail::truncl(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687006)

<a id="sym-1686868"></a>

## boost::math::differentiation::autodiff_v1::detail::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 565 · prototype

```
int boost::math::differentiation::autodiff_v1::detail::itrunc(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687007)

Комментарий исходника

```
itrunc(cr1) | int
```

<a id="sym-1686869"></a>

## boost::math::differentiation::autodiff_v1::detail::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 568 · prototype

```
long long boost::math::differentiation::autodiff_v1::detail::lltrunc(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687008)

<a id="sym-1686870"></a>

## boost::math::differentiation::autodiff_v1::detail::acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 572 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::acos(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687010)

Комментарий исходника

```
Additional functions
```

<a id="sym-1686871"></a>

## boost::math::differentiation::autodiff_v1::detail::acosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 575 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::acosh(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687012)

<a id="sym-1686872"></a>

## boost::math::differentiation::autodiff_v1::detail::asinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 578 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::asinh(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687014)

<a id="sym-1686873"></a>

## boost::math::differentiation::autodiff_v1::detail::atanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 581 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::atanh(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687016)

<a id="sym-1686874"></a>

## boost::math::differentiation::autodiff_v1::detail::cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 584 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::cosh(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687018)

<a id="sym-1686875"></a>

## boost::math::differentiation::autodiff_v1::detail::digamma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 587 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::digamma(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687020)

<a id="sym-1686876"></a>

## boost::math::differentiation::autodiff_v1::detail::erf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 590 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::erf(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687022)

<a id="sym-1686877"></a>

## boost::math::differentiation::autodiff_v1::detail::erfc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 593 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::erfc(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687024)

<a id="sym-1686878"></a>

## boost::math::differentiation::autodiff_v1::detail::lambert_w0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 596 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::lambert_w0(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687026)

<a id="sym-1686879"></a>

## boost::math::differentiation::autodiff_v1::detail::lgamma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 599 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::lgamma(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687030)

<a id="sym-1686880"></a>

## boost::math::differentiation::autodiff_v1::detail::sinc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 602 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::sinc(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687032)

<a id="sym-1686881"></a>

## boost::math::differentiation::autodiff_v1::detail::sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 605 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::sinh(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687034)

<a id="sym-1686882"></a>

## boost::math::differentiation::autodiff_v1::detail::tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 608 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::tanh(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687036)

<a id="sym-1686883"></a>

## boost::math::differentiation::autodiff_v1::detail::tgamma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 611 · prototype

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::tgamma(fvar<RealType,Order> const &)
```

[Разбор связанной реализации](symbols-1688.md#sym-1687037)

<a id="sym-1686884"></a>

## boost::math::differentiation::autodiff_v1::make_fvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 622 · function

```
autodiff_fvar<RealType,Order,Orders...> boost::math::differentiation::autodiff_v1::make_fvar(RealType const & ca)
```

AST · строки 622–624

```
623 Возвращает autodiff_fvar<RealType, Order, Orders...>(ca, true)
```

<a id="sym-1686885"></a>

## boost::math::differentiation::autodiff_v1::detail::make_fvar_for_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 630 · function

```
auto boost::math::differentiation::autodiff_v1::detail::make_fvar_for_tuple(std::index_sequence<Is...>,RealType const & ca)
```

AST · строки 630–632

```
631 Возвращает make_fvar<RealType, zero<Is>::value..., Order>(ca)
```

<a id="sym-1686886"></a>

## boost::math::differentiation::autodiff_v1::detail::make_ftuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 635 · function

```
auto boost::math::differentiation::autodiff_v1::detail::make_ftuple_impl(std::index_sequence<Is...>,RealTypes const &...ca)
```

AST · строки 635–637

```
636 Возвращает std::make_tuple(make_fvar_for_tuple<RealType, Orders>(std::make_index_sequence<Is>{}, ca)...)
```

<a id="sym-1686887"></a>

## boost::math::differentiation::autodiff_v1::make_ftuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 642 · function

```
auto boost::math::differentiation::autodiff_v1::make_ftuple(RealTypes const &...ca)
```

AST · строки 642–646

```
643 Операция — static_assert(sizeof...(Orders) == sizeof...(RealTypes), "Number of Orders must match number of function parameters.");
645 Возвращает detail::make_ftuple_impl<RealType, Orders...>(std::index_sequence_for<RealTypes...>{}, ca...)
```

<a id="sym-1686888"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 653 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::fvar(root_type const & ca,bool const is_variable)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MATH_DIFFERENTIATION_AUTODIFF_HPP
#ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
```

AST · строки 653–665

```
654 Если (is_fvar<RealType>::value)
655   Записывает в v.front() значение RealType(ca, is_variable)
656   Если (0 < Order)
657     Вызывает std::fill(v.begin() + 1, v.end(), static_cast<RealType>(0))
658 Иначе
659   Записывает в v.front() значение ca
660   Если (0 < Order)
661     Записывает в v[1] значение static_cast<root_type>(static_cast<int>(is_variable))
662   Если (1 < Order)
663     Вызывает std::fill(v.begin() + 2, v.end(), static_cast<RealType>(0))
```

<a id="sym-1686889"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 670 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::fvar(fvar<RealType2,Order2> const & cr)
```

AST с фрагментами · строки 670–675

```
671 Цикл — for (size_t i = 0; i <= (std::min)(Order, Order2); ++i)
672   Записывает в v[i] значение static_cast<RealType>(cr.v[i])
673 Вызывает BOOST_MATH_IF_CONSTEXPR (Order2 < Order)
674 Вызывает std::fill(v.begin() + (Order2 + 1), v.end(), static_cast<RealType>(0))
```

<a id="sym-1686890"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 678 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::fvar(root_type const & ca)
```

AST · строки 678–678

```
678 Инициализирует — : v{{static_cast<RealType>(ca)}}
678 Пустое тело функции.
```

<a id="sym-1686891"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::fvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 683 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::fvar(RealType2 const & ca)
```

AST · строки 683–683

```
683 Инициализирует — : v{{static_cast<RealType>(ca)}}
683 Пустое тело функции.
```

<a id="sym-1686892"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 698 · function

```
fvar<RealType,Order> & boost::math::differentiation::autodiff_v1::detail::fvar::operator +=(fvar<RealType2,Order2> const & cr)
```

Границы Ctags · строки 698–702

```
699 Цикл — for (size_t i = 0; i <= (std::min)(Order, Order2); ++i)
700   Обновляет v[i] операцией += с cr.v[i]
701 Возвращает *this
```

<a id="sym-1686893"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 705 · function

```
fvar<RealType,Order> & boost::math::differentiation::autodiff_v1::detail::fvar::operator +=(root_type const & ca)
```

Границы Ctags · строки 705–708

```
706 Обновляет v.front() операцией += с ca
707 Возвращает *this
```

<a id="sym-1686894"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 712 · function

```
fvar<RealType,Order> & boost::math::differentiation::autodiff_v1::detail::fvar::operator -=(fvar<RealType2,Order2> const & cr)
```

Границы Ctags · строки 712–716

```
713 Цикл — for (size_t i = 0; i <= Order; ++i)
714   Обновляет v[i] операцией -= с cr.v[i]
715 Возвращает *this
```

<a id="sym-1686895"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 719 · function

```
fvar<RealType,Order> & boost::math::differentiation::autodiff_v1::detail::fvar::operator -=(root_type const & ca)
```

Границы Ctags · строки 719–722

```
720 Обновляет v.front() операцией -= с ca
721 Возвращает *this
```

<a id="sym-1686896"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 726 · function

```
fvar<RealType,Order> & boost::math::differentiation::autodiff_v1::detail::fvar::operator *=(fvar<RealType2,Order2> const & cr)
```

Границы Ctags с фрагментами · строки 726–739

```
727 Операция — using diff_t = typename std::array<RealType, Order + 1>::difference_type;
728 Объявляет — promote<RealType, RealType2> const zero(0);
729 Вызывает BOOST_MATH_IF_CONSTEXPR (Order <= Order2)
730 Цикл — for (size_t i = 0, j = Order; i <= Order; ++i, --j)
731   Записывает в v[j] значение std::inner_product(v.cbegin(), v.cend() - diff_t(i), cr.v.crbegin() + diff_t(i), zero)
732 Операция — else { for (size_t i = 0, j = Order; i <= Order - Order2; ++i, --j) v[j] = std::inner_product(cr.v.cbegin(), cr.v.cend(), v.crbegin() + diff_t(i), zero)
735 Цикл — for (size_t i = Order - Order2 + 1, j = Order2 - 1; i <= Order; ++i, --j)
736   Записывает в v[j] значение std::inner_product(cr.v.cbegin(), cr.v.cbegin() + diff_t(j + 1), v.crbegin() + diff_t(i), zero)
```

<a id="sym-1686897"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 742 · function

```
fvar<RealType,Order> & boost::math::differentiation::autodiff_v1::detail::fvar::operator *=(root_type const & ca)
```

Возвращает результат multiply_assign_by_root_type с аргументами true, ca. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 742–744

```
743 Возвращает multiply_assign_by_root_type(true, ca)
```

<a id="sym-1686898"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 748 · function

```
fvar<RealType,Order> & boost::math::differentiation::autodiff_v1::detail::fvar::operator /=(fvar<RealType2,Order2> const & cr)
```

Границы Ctags с фрагментами · строки 748–764

```
749 Операция — using diff_t = typename std::array<RealType, Order + 1>::difference_type;
750 Объявляет — RealType const zero(0);
751 Обновляет v.front() операцией /= с cr.v.front()
752 Вызывает BOOST_MATH_IF_CONSTEXPR (Order < Order2)
753 Цикл — for (size_t i = 1, j = Order2 - 1, k = Order; i <= Order; ++i, --j, --k)
754   Обновляет (v[i] -= std::inner_product( cr.v.cbegin() + 1, cr.v.cend() - diff_t(j), v.crbegin() + diff_t(k), zero)) операцией /= с cr.v.front()
756 Объявляет — else BOOST_MATH_IF_CONSTEXPR (0 < Order2)
757 Цикл — for (size_t i = 1, j = Order2 - 1, k = Order; i <= Order; ++i, j && --j, --k)
758   Обновляет (v[i] -= std::inner_product( cr.v.cbegin() + 1, cr.v.cend() - diff_t(j), v.crbegin() + diff_t(k), zero)) операцией /= с cr.v.front()
760 Объявляет — else for (size_t i = 1;
761 Операция — i <= Order
761 Фрагмент с неоднозначным синтаксисом — ++i)
762 Обновляет v[i] операцией /= с cr.v.front()
763 Возвращает *this
```

<a id="sym-1686899"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 767 · function

```
fvar<RealType,Order> & boost::math::differentiation::autodiff_v1::detail::fvar::operator /=(root_type const & ca)
```

Границы Ctags · строки 767–770

```
768 Вызывает std::for_each(v.begin(), v.end(), [&ca](RealType& x) { x /= ca; })
769 Возвращает *this
```

<a id="sym-1686900"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator /=::__anon340e83150102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 768 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::operator /=::__anon340e83150102(RealType& x)
```

Лямбда AST · строки 768–768

```
768 Захват лямбды — [&ca]
768 Обновляет x операцией /= с ca
```

<a id="sym-1686901"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 773 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::operator -() const
```

AST · строки 773–777

```
774 Объявляет — fvar<RealType, Order> retval(*this);
775 Вызывает retval.negate()
776 Возвращает retval
```

<a id="sym-1686902"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 780 · function

```
fvar<RealType,Order> const & boost::math::differentiation::autodiff_v1::detail::fvar::operator +() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 780–782

```
781 Возвращает *this
```

<a id="sym-1686903"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 786 · function

```
promote<fvar<RealType,Order>,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::fvar::operator +(fvar<RealType2,Order2> const & cr) const
```

AST с фрагментами · строки 786–798

```
788 Объявляет — promote<fvar<RealType, Order>, fvar<RealType2, Order2>> retval;
789 Цикл — for (size_t i = 0; i <= (std::min)(Order, Order2); ++i)
790   Записывает в retval.v[i] значение v[i] + cr.v[i]
791 Вызывает BOOST_MATH_IF_CONSTEXPR (Order < Order2)
792 Цикл — for (size_t i = Order + 1; i <= Order2; ++i)
793   Записывает в retval.v[i] значение cr.v[i]
794 Объявляет — else BOOST_MATH_IF_CONSTEXPR (Order2 < Order)
795 Цикл — for (size_t i = Order2 + 1; i <= Order; ++i)
796   Записывает в retval.v[i] значение v[i]
797 Возвращает retval
```

<a id="sym-1686904"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 801 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::operator +(root_type const & ca) const
```

AST · строки 801–805

```
802 Объявляет — fvar<RealType, Order> retval(*this);
803 Обновляет retval.v.front() операцией += с ca
804 Возвращает retval
```

<a id="sym-1686905"></a>

## boost::math::differentiation::autodiff_v1::detail::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 808 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::operator +(typename fvar<RealType,Order>::root_type const & ca,fvar<RealType,Order> const & cr)
```

AST · строки 808–811

```
810 Возвращает cr + ca
```

<a id="sym-1686906"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 815 · function

```
promote<fvar<RealType,Order>,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::fvar::operator -(fvar<RealType2,Order2> const & cr) const
```

AST с фрагментами · строки 815–827

```
817 Объявляет — promote<fvar<RealType, Order>, fvar<RealType2, Order2>> retval;
818 Цикл — for (size_t i = 0; i <= (std::min)(Order, Order2); ++i)
819   Записывает в retval.v[i] значение v[i] - cr.v[i]
820 Вызывает BOOST_MATH_IF_CONSTEXPR (Order < Order2)
821 Цикл — for (auto i = Order + 1; i <= Order2; ++i)
822   Записывает в retval.v[i] значение -cr.v[i]
823 Объявляет — else BOOST_MATH_IF_CONSTEXPR (Order2 < Order)
824 Цикл — for (auto i = Order2 + 1; i <= Order; ++i)
825   Записывает в retval.v[i] значение v[i]
826 Возвращает retval
```

<a id="sym-1686907"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 830 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::operator -(root_type const & ca) const
```

AST · строки 830–834

```
831 Объявляет — fvar<RealType, Order> retval(*this);
832 Обновляет retval.v.front() операцией -= с ca
833 Возвращает retval
```

<a id="sym-1686908"></a>

## boost::math::differentiation::autodiff_v1::detail::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 837 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::operator -(typename fvar<RealType,Order>::root_type const & ca,fvar<RealType,Order> const & cr)
```

AST · строки 837–842

```
839 Объявляет — fvar<RealType, Order> mcr = -cr;
840 Обновляет mcr операцией += с ca
841 Возвращает mcr
```

<a id="sym-1686909"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 846 · function

```
promote<fvar<RealType,Order>,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::fvar::operator *(fvar<RealType2,Order2> const & cr) const
```

AST с фрагментами · строки 846–858

```
848 Операция — using diff_t = typename std::array<RealType, Order + 1>::difference_type;
849 Объявляет — promote<RealType, RealType2> const zero(0);
850 Объявляет — promote<fvar<RealType, Order>, fvar<RealType2, Order2>> retval;
851 Вызывает BOOST_MATH_IF_CONSTEXPR (Order < Order2)
852 Цикл — for (size_t i = 0, j = Order, k = Order2; i <= Order2; ++i, j && --j, --k)
853   Записывает в retval.v[i] значение std::inner_product(v.cbegin(), v.cend() - diff_t(j), cr.v.crbegin() + diff_t(k), zero)
854 Объявляет — else for (size_t i = 0, j = Order2, k = Order;
855 Операция — i <= Order
855 Фрагмент с неоднозначным синтаксисом — ++i, j && --j, --k)
856 Записывает в retval.v[i] значение std::inner_product(cr.v.cbegin(), cr.v.cend() - diff_t(j), v.crbegin() + diff_t(k), zero)
857 Возвращает retval
```

<a id="sym-1686910"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 861 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::operator *(root_type const & ca) const
```

AST · строки 861–865

```
862 Объявляет — fvar<RealType, Order> retval(*this);
863 Обновляет retval операцией *= с ca
864 Возвращает retval
```

<a id="sym-1686911"></a>

## boost::math::differentiation::autodiff_v1::detail::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 868 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::operator *(typename fvar<RealType,Order>::root_type const & ca,fvar<RealType,Order> const & cr)
```

AST · строки 868–871

```
870 Возвращает cr * ca
```

<a id="sym-1686912"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 875 · function

```
promote<fvar<RealType,Order>,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::fvar::operator /(fvar<RealType2,Order2> const & cr) const
```

AST с фрагментами · строки 875–902

```
877 Операция — using diff_t = typename std::array<RealType, Order + 1>::difference_type;
878 Объявляет — promote<RealType, RealType2> const zero(0);
879 Объявляет — promote<fvar<RealType, Order>, fvar<RealType2, Order2>> retval;
880 Записывает в retval.v.front() значение v.front() / cr.v.front()
881 Вызывает BOOST_MATH_IF_CONSTEXPR (Order < Order2)
882 Цикл — for (size_t i = 1, j = Order2 - 1; i <= Order; ++i, --j)
883   Записывает в retval.v[i] значение (v[i] - std::inner_product( cr.v.cbegin() + 1, cr.v.cend() - diff_t(j), retval.v.crbegin() + diff_t(j + 1), zero)) / cr.v.front()
887 Цикл — for (size_t i = Order + 1, j = Order2 - Order - 1; i <= Order2; ++i, --j)
888   Записывает в retval.v[i] значение -std::inner_product( cr.v.cbegin() + 1, cr.v.cend() - diff_t(j), retval.v.crbegin() + diff_t(j + 1), zero) / cr.v.front()
892 Объявляет — else BOOST_MATH_IF_CONSTEXPR (0 < Order2)
893 Цикл — for (size_t i = 1, j = Order2 - 1, k = Order; i <= Order; ++i, j && --j, --k)
894   Записывает в retval.v[i] значение (v[i] - std::inner_product( cr.v.cbegin() + 1, cr.v.cend() - diff_t(j), retval.v.crbegin() + diff_t(k), zero)) / cr.v.front()
898 Объявляет — else for (size_t i = 1;
899 Операция — i <= Order
899 Фрагмент с неоднозначным синтаксисом — ++i)
900 Записывает в retval.v[i] значение v[i] / cr.v.front()
901 Возвращает retval
```

<a id="sym-1686913"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 905 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::operator /(root_type const & ca) const
```

AST · строки 905–909

```
906 Объявляет — fvar<RealType, Order> retval(*this);
907 Обновляет retval операцией /= с ca
908 Возвращает retval
```

<a id="sym-1686914"></a>

## boost::math::differentiation::autodiff_v1::detail::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 912 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::operator /(typename fvar<RealType,Order>::root_type const & ca,fvar<RealType,Order> const & cr)
```

AST с фрагментами · строки 912–926

```
914 Операция — using diff_t = typename std::array<RealType, Order + 1>::difference_type;
915 Объявляет — fvar<RealType, Order> retval;
916 Записывает в retval.v.front() значение ca / cr.v.front()
917 Вызывает BOOST_MATH_IF_CONSTEXPR (0 < Order)
918 Объявляет — RealType const zero(0);
919 Цикл — for (size_t i = 1, j = Order - 1; i <= Order; ++i, --j)
920   Записывает в retval.v[i] значение -std::inner_product( cr.v.cbegin() + 1, cr.v.cend() - diff_t(j), retval.v.crbegin() + diff_t(j + 1), zero) / cr.v.front()
925 Возвращает retval
```

<a id="sym-1686915"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 930 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator ==(fvar<RealType2,Order2> const & cr) const
```

AST · строки 930–932

```
931 Возвращает v.front() == cr.v.front()
```

<a id="sym-1686916"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 935 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator ==(root_type const & ca) const
```

AST · строки 935–937

```
936 Возвращает v.front() == ca
```

<a id="sym-1686917"></a>

## boost::math::differentiation::autodiff_v1::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 940 · function

```
bool boost::math::differentiation::autodiff_v1::detail::operator ==(typename fvar<RealType,Order>::root_type const & ca,fvar<RealType,Order> const & cr)
```

AST · строки 940–942

```
941 Возвращает ca == cr.v.front()
```

<a id="sym-1686918"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 946 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator !=(fvar<RealType2,Order2> const & cr) const
```

AST · строки 946–948

```
947 Возвращает v.front() != cr.v.front()
```

<a id="sym-1686919"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 951 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator !=(root_type const & ca) const
```

AST · строки 951–953

```
952 Возвращает v.front() != ca
```

<a id="sym-1686920"></a>

## boost::math::differentiation::autodiff_v1::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 956 · function

```
bool boost::math::differentiation::autodiff_v1::detail::operator !=(typename fvar<RealType,Order>::root_type const & ca,fvar<RealType,Order> const & cr)
```

AST · строки 956–958

```
957 Возвращает ca != cr.v.front()
```

<a id="sym-1686921"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 962 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator <=(fvar<RealType2,Order2> const & cr) const
```

AST · строки 962–964

```
963 Возвращает v.front() <= cr.v.front()
```

<a id="sym-1686922"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 967 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator <=(root_type const & ca) const
```

AST · строки 967–969

```
968 Возвращает v.front() <= ca
```

<a id="sym-1686923"></a>

## boost::math::differentiation::autodiff_v1::detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 972 · function

```
bool boost::math::differentiation::autodiff_v1::detail::operator <=(typename fvar<RealType,Order>::root_type const & ca,fvar<RealType,Order> const & cr)
```

AST · строки 972–974

```
973 Возвращает ca <= cr.v.front()
```

<a id="sym-1686924"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 978 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator >=(fvar<RealType2,Order2> const & cr) const
```

AST · строки 978–980

```
979 Возвращает v.front() >= cr.v.front()
```

<a id="sym-1686925"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 983 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator >=(root_type const & ca) const
```

AST · строки 983–985

```
984 Возвращает v.front() >= ca
```

<a id="sym-1686926"></a>

## boost::math::differentiation::autodiff_v1::detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 988 · function

```
bool boost::math::differentiation::autodiff_v1::detail::operator >=(typename fvar<RealType,Order>::root_type const & ca,fvar<RealType,Order> const & cr)
```

AST · строки 988–990

```
989 Возвращает ca >= cr.v.front()
```

<a id="sym-1686927"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 994 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator <(fvar<RealType2,Order2> const & cr) const
```

AST · строки 994–996

```
995 Возвращает v.front() < cr.v.front()
```

<a id="sym-1686928"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 999 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator <(root_type const & ca) const
```

AST · строки 999–1001

```
1000 Возвращает v.front() < ca
```

<a id="sym-1686929"></a>

## boost::math::differentiation::autodiff_v1::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1004 · function

```
bool boost::math::differentiation::autodiff_v1::detail::operator <(typename fvar<RealType,Order>::root_type const & ca,fvar<RealType,Order> const & cr)
```

AST · строки 1004–1006

```
1005 Возвращает ca < cr.v.front()
```

<a id="sym-1686930"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1010 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator >(fvar<RealType2,Order2> const & cr) const
```

AST · строки 1010–1012

```
1011 Возвращает v.front() > cr.v.front()
```

<a id="sym-1686931"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1015 · function

```
bool boost::math::differentiation::autodiff_v1::detail::fvar::operator >(root_type const & ca) const
```

AST · строки 1015–1017

```
1016 Возвращает v.front() > ca
```

<a id="sym-1686932"></a>

## boost::math::differentiation::autodiff_v1::detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1020 · function

```
bool boost::math::differentiation::autodiff_v1::detail::operator >(typename fvar<RealType,Order>::root_type const & ca,fvar<RealType,Order> const & cr)
```

AST · строки 1020–1022

```
1021 Возвращает ca > cr.v.front()
```

<a id="sym-1686933"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1031 · function

```
promote<fvar<RealType,Order>,Fvar,Fvars...> boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients(size_t const order,Func const & f,Fvar const & cr,Fvars &&...fvars) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MATH_DIFFERENTIATION_AUTODIFF_HPP
#ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
```

AST · строки 1031–1044

```
1036 Объявляет — fvar<RealType, Order> const epsilon = fvar<RealType, Order>(*this).set_root(0);
1037 Объявляет — size_t i = (std::min)(order, order_sum);
1038 Объявляет — promote<fvar<RealType, Order>, Fvar, Fvars...> accumulator = cr.apply_coefficients( order - i, [&f, i](auto... indices) { return f(i, indices...); }, std::forward<Fvars>(fvars)...);
1040 Цикл с условием — while (i--)
1041   Обновляет (accumulator *= epsilon) операцией += с cr.apply_coefficients( order - i, [&f, i](auto... indices) { return f(i, indices...); }, std::forward<Fvars>(fvars)...)
1043 Возвращает accumulator
```

<a id="sym-1686934"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients::__anon340e83150202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1039 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients::__anon340e83150202(auto... indices)
```

Лямбда AST · строки 1039–1039

```
1039 Захват лямбды — [&f, i]
1039 Возвращает f(i, indices...)
```

<a id="sym-1686935"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients::__anon340e83150302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1042 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients::__anon340e83150302(auto... indices)
```

Лямбда AST · строки 1042–1042

```
1042 Захват лямбды — [&f, i]
1042 Возвращает f(i, indices...)
```

<a id="sym-1686936"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1051 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients(size_t const order,Func const & f) const
```

AST · строки 1051–1062

```
1052 Объявляет — fvar<RealType, Order> const epsilon = fvar<RealType, Order>(*this).set_root(0);
1053 Ветка препроцессора — #ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
1054   Объявляет — size_t i = (std::min)(order, order_sum);
1055   Ветка препроцессора — #else // ODR-use of static constexpr
1056     Объявляет — size_t i = order < order_sum ? order : order_sum;
1058 Объявляет — fvar<RealType, Order> accumulator = f(i);
1059 Цикл с условием — while (i--)
1060   Обновляет (accumulator *= epsilon) операцией += с f(i)
1061 Возвращает accumulator
```

<a id="sym-1686937"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1068 · function

```
promote<fvar<RealType,Order>,Fvar,Fvars...> boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner(size_t const order,Func const & f,Fvar const & cr,Fvars &&...fvars) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MATH_DIFFERENTIATION_AUTODIFF_HPP
#ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
```

AST · строки 1068–1093

```
1073 Объявляет — fvar<RealType, Order> const epsilon = fvar<RealType, Order>(*this).set_root(0);
1074 Объявляет — fvar<RealType, Order> epsilon_i = fvar<RealType, Order>(1);
1075 Объявляет — promote<fvar<RealType, Order>, Fvar, Fvars...> accumulator = cr.apply_coefficients_nonhorner( order, [&f](auto... indices) { return f(0, static_cast<std::size_t>(indices)...); }, std::forward<Fvars>(fvars)...);
1079 Объявляет — size_t const i_max = (std::min)(order, order_sum);
1080 Цикл — for (size_t i = 1; i <= i_max; ++i)
1081   Записывает в epsilon_i значение epsilon_i.epsilon_multiply(i - 1, 0, epsilon, 1, 0)
1082   Обновляет accumulator операцией += с epsilon_i.epsilon_multiply( i, 0, cr.apply_coefficients_nonhorner( order - i, [&f, i](auto... indices) { return f(i, static_cast<std::size_t>(indices)...); }, std::forward<Fvars>(fvars)...), 0, 0)
1092 Возвращает accumulator
```

<a id="sym-1686938"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner::__anon340e83150402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1077 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner::__anon340e83150402(auto... indices)
```

Лямбда AST · строки 1077–1077

```
1077 Захват лямбды — [&f]
1077 Возвращает f(0, static_cast<std::size_t>(indices)...)
```

<a id="sym-1686939"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner::__anon340e83150502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1087 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner::__anon340e83150502(auto... indices)
```

Лямбда AST · строки 1087–1087

```
1087 Захват лямбды — [&f, i]
1087 Возвращает f(i, static_cast<std::size_t>(indices)...)
```

<a id="sym-1686940"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1099 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::apply_coefficients_nonhorner(size_t const order,Func const & f) const
```

AST · строки 1099–1114

```
1101 Объявляет — fvar<RealType, Order> const epsilon = fvar<RealType, Order>(*this).set_root(0);
1102 Объявляет — fvar<RealType, Order> epsilon_i = fvar<RealType, Order>(1);
1103 Объявляет — fvar<RealType, Order> accumulator = fvar<RealType, Order>(f(0u));
1104 Ветка препроцессора — #ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
1105   Объявляет — size_t const i_max = (std::min)(order, order_sum);
1106   Ветка препроцессора — #else // ODR-use of static constexpr
1107     Объявляет — size_t const i_max = order < order_sum ? order : order_sum;
1109 Цикл — for (size_t i = 1; i <= i_max; ++i)
1110   Записывает в epsilon_i значение epsilon_i.epsilon_multiply(i - 1, 0, epsilon, 1, 0)
1111   Обновляет accumulator операцией += с epsilon_i.epsilon_multiply(i, 0, f(i))
1113 Возвращает accumulator
```

<a id="sym-1686941"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1120 · function

```
promote<fvar<RealType,Order>,Fvar,Fvars...> boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives(size_t const order,Func const & f,Fvar const & cr,Fvars &&...fvars) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MATH_DIFFERENTIATION_AUTODIFF_HPP
#ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
```

AST · строки 1120–1137

```
1125 Объявляет — fvar<RealType, Order> const epsilon = fvar<RealType, Order>(*this).set_root(0);
1126 Объявляет — size_t i = (std::min)(order, order_sum);
1127 Объявляет — promote<fvar<RealType, Order>, Fvar, Fvars...> accumulator = cr.apply_derivatives( order - i, [&f, i](auto... indices) { return f(i, indices...); }, std::forward<Fvars>(fvars)...) / factorial<root_type>(static_cast<unsigned>(i));
1131 Цикл с условием — while (i--)
1132   Обновляет (accumulator *= epsilon) операцией += с cr.apply_derivatives( order - i, [&f, i](auto... indices) { return f(i, indices...); }, std::forward<Fvars>(fvars)...) / factorial<root_type>(static_cast<unsigned>(i))
1136 Возвращает accumulator
```

<a id="sym-1686942"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives::__anon340e83150602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1129 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives::__anon340e83150602(auto... indices)
```

Лямбда AST · строки 1129–1129

```
1129 Захват лямбды — [&f, i]
1129 Возвращает f(i, indices...)
```

<a id="sym-1686943"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives::__anon340e83150702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1134 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives::__anon340e83150702(auto... indices)
```

Лямбда AST · строки 1134–1134

```
1134 Захват лямбды — [&f, i]
1134 Возвращает f(i, indices...)
```

<a id="sym-1686944"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1143 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives(size_t const order,Func const & f) const
```

AST · строки 1143–1154

```
1144 Объявляет — fvar<RealType, Order> const epsilon = fvar<RealType, Order>(*this).set_root(0);
1145 Ветка препроцессора — #ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
1146   Объявляет — size_t i = (std::min)(order, order_sum);
1147   Ветка препроцессора — #else // ODR-use of static constexpr
1148     Объявляет — size_t i = order < order_sum ? order : order_sum;
1150 Объявляет — fvar<RealType, Order> accumulator = f(i) / factorial<root_type>(static_cast<unsigned>(i));
1151 Цикл с условием — while (i--)
1152   Обновляет (accumulator *= epsilon) операцией += с f(i) / factorial<root_type>(static_cast<unsigned>(i))
1153 Возвращает accumulator
```

<a id="sym-1686945"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1160 · function

```
promote<fvar<RealType,Order>,Fvar,Fvars...> boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner(size_t const order,Func const & f,Fvar const & cr,Fvars &&...fvars) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MATH_DIFFERENTIATION_AUTODIFF_HPP
#ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
```

AST · строки 1160–1186

```
1165 Объявляет — fvar<RealType, Order> const epsilon = fvar<RealType, Order>(*this).set_root(0);
1166 Объявляет — fvar<RealType, Order> epsilon_i = fvar<RealType, Order>(1);
1167 Объявляет — promote<fvar<RealType, Order>, Fvar, Fvars...> accumulator = cr.apply_derivatives_nonhorner( order, [&f](auto... indices) { return f(0, static_cast<std::size_t>(indices)...); }, std::forward<Fvars>(fvars)...);
1171 Объявляет — size_t const i_max = (std::min)(order, order_sum);
1172 Цикл — for (size_t i = 1; i <= i_max; ++i)
1173   Записывает в epsilon_i значение epsilon_i.epsilon_multiply(i - 1, 0, epsilon, 1, 0)
1174   Обновляет accumulator операцией += с epsilon_i.epsilon_multiply( i, 0, cr.apply_derivatives_nonhorner( order - i, [&f, i](auto... indices) { return f(i, static_cast<std::size_t>(indices)...); }, std::forward<Fvars>(fvars)...) / factorial<root_type>(static_cast<unsigned>(i)), 0, 0)
1185 Возвращает accumulator
```

<a id="sym-1686946"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner::__anon340e83150802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1169 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner::__anon340e83150802(auto... indices)
```

Лямбда AST · строки 1169–1169

```
1169 Захват лямбды — [&f]
1169 Возвращает f(0, static_cast<std::size_t>(indices)...)
```

<a id="sym-1686947"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner::__anon340e83150902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1179 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner::__anon340e83150902(auto... indices)
```

Лямбда AST · строки 1179–1179

```
1179 Захват лямбды — [&f, i]
1179 Возвращает f(i, static_cast<std::size_t>(indices)...)
```

<a id="sym-1686948"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1192 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::apply_derivatives_nonhorner(size_t const order,Func const & f) const
```

AST · строки 1192–1207

```
1194 Объявляет — fvar<RealType, Order> const epsilon = fvar<RealType, Order>(*this).set_root(0);
1195 Объявляет — fvar<RealType, Order> epsilon_i = fvar<RealType, Order>(1);
1196 Объявляет — fvar<RealType, Order> accumulator = fvar<RealType, Order>(f(0u));
1197 Ветка препроцессора — #ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
1198   Объявляет — size_t const i_max = (std::min)(order, order_sum);
1199   Ветка препроцессора — #else // ODR-use of static constexpr
1200     Объявляет — size_t const i_max = order < order_sum ? order : order_sum;
1202 Цикл — for (size_t i = 1; i <= i_max; ++i)
1203   Записывает в epsilon_i значение epsilon_i.epsilon_multiply(i - 1, 0, epsilon, 1, 0)
1204   Обновляет accumulator операцией += с epsilon_i.epsilon_multiply(i, 0, f(i) / factorial<root_type>(static_cast<unsigned>(i)))
1206 Возвращает accumulator
```

<a id="sym-1686949"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1213 · function

```
get_type_at<RealType,sizeof...(Orders)> boost::math::differentiation::autodiff_v1::detail::fvar::at(size_t order,Orders...orders) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MATH_DIFFERENTIATION_AUTODIFF_HPP
#ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
```

AST · строки 1213–1218

```
1214 Если (0 < sizeof...(Orders))
1215   Возвращает v.at(order).at(static_cast<std::size_t>(orders)...)
1216 Иначе
1217   Возвращает v.at(order)
```

<a id="sym-1686950"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::derivative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1225 · function

```
get_type_at<fvar<RealType,Order>,sizeof...(Orders)> boost::math::differentiation::autodiff_v1::detail::fvar::derivative(Orders...orders) const
```

AST · строки 1225–1231

```
1227 Операция — static_assert(sizeof...(Orders) <= depth, "Number of parameters to derivative(...) cannot exceed fvar::depth.");
1229 Возвращает at(static_cast<std::size_t>(orders)...) * (... * factorial<root_type>(static_cast<unsigned>(orders)))
```

<a id="sym-1686951"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1235 · function

```
const RealType & boost::math::differentiation::autodiff_v1::detail::fvar::operator [](size_t i) const
```

Возвращает результат индексирования v значением i. Проверка допустимости индекса внутри оператора [] зависит от типа v.

Границы Ctags · строки 1235–1237

```
1236 Возвращает v[i]
```

<a id="sym-1686952"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_inner_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1240 · function

```
RealType boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_inner_product(size_t z0,size_t const isum0,size_t const m0,fvar<RealType,Order> const & cr,size_t z1,size_t const isum1,size_t const m1,size_t const j) const
```

AST · строки 1240–1254

```
1248 Операция — static_assert(is_fvar<RealType>::value, "epsilon_inner_product() must have 1 < depth.");
1249 Объявляет — RealType accumulator = RealType();
1250 Объявляет — auto const i0_max = m1 < j ? j - m1 : 0;
1251 Цикл — for (auto i0 = m0, i1 = j - m0; i0 <= i0_max; ++i0, --i1)
1252   Обновляет accumulator операцией += с v[i0].epsilon_multiply(z0, isum0 + i0, cr.v[i1], z1, isum1 + i1)
1253 Возвращает accumulator
```

<a id="sym-1686953"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1258 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply(size_t z0,size_t isum0,fvar<RealType,Order> const & cr,size_t z1,size_t isum1) const
```

AST · строки 1258–1277

```
1263 Операция — using diff_t = typename std::array<RealType, Order + 1>::difference_type;
1264 Объявляет — RealType const zero(0);
1265 Объявляет — size_t const m0 = order_sum + isum0 < Order + z0 ? Order + z0 - (order_sum + isum0) : 0;
1266 Объявляет — size_t const m1 = order_sum + isum1 < Order + z1 ? Order + z1 - (order_sum + isum1) : 0;
1267 Объявляет — size_t const i_max = m0 + m1 < Order ? Order - (m0 + m1) : 0;
1268 Объявляет — fvar<RealType, Order> retval = fvar<RealType, Order>();
1269 Если (is_fvar<RealType>::value)
1270   Цикл — for (size_t i = 0, j = Order; i <= i_max; ++i, --j)
1271     Записывает в retval.v[j] значение epsilon_inner_product(z0, isum0, m0, cr, z1, isum1, m1, j)
1272 Иначе
1273   Цикл — for (size_t i = 0, j = Order; i <= i_max; ++i, --j)
1274     Записывает в retval.v[j] значение std::inner_product( v.cbegin() + diff_t(m0), v.cend() - diff_t(i + m1), cr.v.crbegin() + diff_t(i + m0), zero)
1276 Возвращает retval
```

<a id="sym-1686954"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1285 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::epsilon_multiply(size_t z0,size_t isum0,root_type const & ca) const
```

AST · строки 1285–1298

```
1288 Объявляет — fvar<RealType, Order> retval(*this);
1289 Объявляет — size_t const m0 = order_sum + isum0 < Order + z0 ? Order + z0 - (order_sum + isum0) : 0;
1290 Если (is_fvar<RealType>::value)
1291   Цикл — for (size_t i = m0; i <= Order; ++i)
1292     Записывает в retval.v[i] значение retval.v[i].epsilon_multiply(z0, isum0 + i, ca)
1293 Иначе
1294   Цикл — for (size_t i = m0; i <= Order; ++i)
1295     Если (retval.v[i] != static_cast<RealType>(0))
1296       Обновляет retval.v[i] операцией *= с ca
1297 Возвращает retval
```

<a id="sym-1686955"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1302 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::inverse() const
```

AST · строки 1302–1304

```
1303 Возвращает static_cast<root_type>(*this) == 0 ? inverse_apply() : 1 / *this
```

<a id="sym-1686956"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1308 · function

```
fvar<RealType,Order> & boost::math::differentiation::autodiff_v1::detail::fvar::negate()
```

Границы Ctags · строки 1308–1314

```
1309 Если (is_fvar<RealType>::value)
1310   Вызывает std::for_each(v.begin(), v.end(), [](RealType& r) { r.negate(); })
1311 Иначе
1312   Вызывает std::for_each(v.begin(), v.end(), [](RealType& a) { a = -a; })
1313 Возвращает *this
```

<a id="sym-1686957"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::negate::__anon340e83150a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1310 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::negate::__anon340e83150a02(RealType& r)
```

Лямбда AST · строки 1310–1310

```
1310 Захват лямбды — []
1310 Вызывает r.negate()
```

<a id="sym-1686958"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::negate::__anon340e83150b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1312 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::negate::__anon340e83150b02(RealType& a)
```

Лямбда AST · строки 1312–1312

```
1312 Захват лямбды — []
1312 Записывает в a значение -a
```

<a id="sym-1686959"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::inverse_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1320 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fvar::inverse_apply() const
```

AST · строки 1320–1327

```
1321 Объявляет — root_type derivatives[order_sum + 1];
1322 Объявляет — root_type const x0 = static_cast<root_type>(*this);
1323 Записывает в *derivatives значение 1 / x0
1324 Цикл — for (size_t i = 1; i <= order_sum; ++i)
1325   Записывает в derivatives[i] значение -derivatives[i - 1] * i / x0
1326 Возвращает apply_derivatives_nonhorner(order_sum, [&derivatives](size_t j) { return derivatives[j]; })
```

<a id="sym-1686960"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::inverse_apply::__anon340e83150c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1326 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::inverse_apply::__anon340e83150c02(size_t j)
```

Лямбда AST · строки 1326–1326

```
1326 Захват лямбды — [&derivatives]
1326 Возвращает derivatives[j]
```

<a id="sym-1686961"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::multiply_assign_by_root_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1331 · function

```
fvar<RealType,Order> & boost::math::differentiation::autodiff_v1::detail::fvar::multiply_assign_by_root_type(bool is_root,root_type const & ca)
```

Границы Ctags · строки 1331–1346

```
1333 Объявляет — auto itr = v.begin();
1334 Если (is_fvar<RealType>::value)
1335   Вызывает itr->multiply_assign_by_root_type(is_root, ca)
1336   Цикл — for (++itr; itr != v.end(); ++itr)
1337     Вызывает itr->multiply_assign_by_root_type(false, ca)
1338 Иначе
1339   Если (is_root || *itr != 0)
1340     Обновляет *itr операцией *= с ca
1341   Цикл — for (++itr; itr != v.end(); ++itr)
1342     Если (*itr != 0)
1343       Обновляет *itr операцией *= с ca
1345 Возвращает *this
```

<a id="sym-1686962"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator root_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1350 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::operator root_type() const
```

Границы Ctags · строки 1350–1352

```
1351 Возвращает static_cast<root_type>(v.front())
```

<a id="sym-1686963"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1356 · function

```
boost::math::differentiation::autodiff_v1::detail::fvar::operator T() const
```

Границы Ctags · строки 1356–1358

```
1357 Возвращает static_cast<T>(static_cast<root_type>(v.front()))
```

<a id="sym-1686964"></a>

## boost::math::differentiation::autodiff_v1::detail::fvar::set_root

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1362 · function

```
fvar<RealType,Order> & boost::math::differentiation::autodiff_v1::detail::fvar::set_root(root_type const & root)
```

Границы Ctags · строки 1362–1368

```
1363 Если (is_fvar<RealType>::value)
1364   Вызывает v.front().set_root(root)
1365 Иначе
1366   Записывает в v.front() значение root
1367 Возвращает *this
```

<a id="sym-1686965"></a>

## boost::math::differentiation::autodiff_v1::detail::fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1374 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::fabs(fvar<RealType,Order> const & cr)
```

AST · строки 1374–1379

```
1375 Объявляет — typename fvar<RealType, Order>::root_type const zero(0);
1376 Возвращает cr < zero ? -cr : cr == zero ? fvar<RealType, Order>() // Canonical fabs'(0) = 0. : cr
```

<a id="sym-1686966"></a>

## boost::math::differentiation::autodiff_v1::detail::abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1382 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::abs(fvar<RealType,Order> const & cr)
```

Возвращает результат fabs с аргументами cr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1382–1384

```
1383 Возвращает fabs(cr)
```

<a id="sym-1686967"></a>

## boost::math::differentiation::autodiff_v1::detail::ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1387 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::ceil(fvar<RealType,Order> const & cr)
```

AST · строки 1387–1390

```
1388 Объявляет — using std::ceil;
1389 Возвращает fvar<RealType, Order>(ceil(static_cast<typename fvar<RealType, Order>::root_type>(cr)))
```

<a id="sym-1686968"></a>

## boost::math::differentiation::autodiff_v1::detail::floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1393 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::floor(fvar<RealType,Order> const & cr)
```

AST · строки 1393–1396

```
1394 Объявляет — using std::floor;
1395 Возвращает fvar<RealType, Order>(floor(static_cast<typename fvar<RealType, Order>::root_type>(cr)))
```

<a id="sym-1686969"></a>

## boost::math::differentiation::autodiff_v1::detail::exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1399 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::exp(fvar<RealType,Order> const & cr)
```

AST · строки 1399–1405

```
1400 Объявляет — using std::exp;
1401 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1402 Операция — using root_type = typename fvar<RealType, Order>::root_type;
1403 Объявляет — root_type const d0 = exp(static_cast<root_type>(cr));
1404 Возвращает cr.apply_derivatives(order, [&d0](size_t) { return d0; })
```

<a id="sym-1686970"></a>

## boost::math::differentiation::autodiff_v1::detail::exp::__anon340e83150d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1404 · function

```
boost::math::differentiation::autodiff_v1::detail::exp::__anon340e83150d02(size_t)
```

Лямбда AST · строки 1404–1404

```
1404 Захват лямбды — [&d0]
1404 Возвращает d0
```

<a id="sym-1686971"></a>

## boost::math::differentiation::autodiff_v1::detail::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1408 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::pow(fvar<RealType,Order> const & x,typename fvar<RealType,Order>::root_type const & y)
```

AST с фрагментами · строки 1408–1427

```
1410 Объявляет — BOOST_MATH_STD_USING using root_type = typename fvar<RealType, Order>::root_type;
1412 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1413 Объявляет — root_type const x0 = static_cast<root_type>(x);
1414 Объявляет — root_type derivatives[order + 1]{pow(x0, y)};
1415 Если (fabs(x0) < std::numeric_limits<root_type>::epsilon())
1416   Объявляет — root_type coef = 1;
1417   Цикл — for (size_t i = 0; i < order && y - i != 0; ++i)
1418     Обновляет coef операцией *= с y - i
1419     Записывает в derivatives[i + 1] значение coef * pow(x0, y - (i + 1))
1421   Возвращает x.apply_derivatives_nonhorner(order, [&derivatives](size_t i) { return derivatives[i]; })
1422 Иначе
1423   Цикл — for (size_t i = 0; i < order && y - i != 0; ++i)
1424     Записывает в derivatives[i + 1] значение (y - i) * derivatives[i] / x0
1425   Возвращает x.apply_derivatives(order, [&derivatives](size_t i) { return derivatives[i]; })
```

<a id="sym-1686972"></a>

## boost::math::differentiation::autodiff_v1::detail::pow::__anon340e83150e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1421 · function

```
boost::math::differentiation::autodiff_v1::detail::pow::__anon340e83150e02(size_t i)
```

Лямбда AST · строки 1421–1421

```
1421 Захват лямбды — [&derivatives]
1421 Возвращает derivatives[i]
```

<a id="sym-1686973"></a>

## boost::math::differentiation::autodiff_v1::detail::pow::__anon340e83150f02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1425 · function

```
boost::math::differentiation::autodiff_v1::detail::pow::__anon340e83150f02(size_t i)
```

Лямбда AST · строки 1425–1425

```
1425 Захват лямбды — [&derivatives]
1425 Возвращает derivatives[i]
```

<a id="sym-1686974"></a>

## boost::math::differentiation::autodiff_v1::detail::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1430 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::pow(typename fvar<RealType,Order>::root_type const & x,fvar<RealType,Order> const & y)
```

AST с фрагментами · строки 1430–1442

```
1432 Объявляет — BOOST_MATH_STD_USING using root_type = typename fvar<RealType, Order>::root_type;
1434 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1435 Объявляет — root_type const y0 = static_cast<root_type>(y);
1436 Объявляет — root_type derivatives[order + 1];
1437 Записывает в *derivatives значение pow(x, y0)
1438 Объявляет — root_type const logx = log(x);
1439 Цикл — for (size_t i = 0; i < order; ++i)
1440   Записывает в derivatives[i + 1] значение derivatives[i] * logx
1441 Возвращает y.apply_derivatives(order, [&derivatives](size_t i) { return derivatives[i]; })
```

<a id="sym-1686975"></a>

## boost::math::differentiation::autodiff_v1::detail::pow::__anon340e83151002

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1441 · function

```
boost::math::differentiation::autodiff_v1::detail::pow::__anon340e83151002(size_t i)
```

Лямбда AST · строки 1441–1441

```
1441 Захват лямбды — [&derivatives]
1441 Возвращает derivatives[i]
```

<a id="sym-1686976"></a>

## boost::math::differentiation::autodiff_v1::detail::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1445 · function

```
promote<fvar<RealType1,Order1>,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::pow(fvar<RealType1,Order1> const & x,fvar<RealType2,Order2> const & y)
```

Текст тела в диапазоне Ctags · строки 1445–1481

```
1447 Строка реализации — BOOST_MATH_STD_USING
1448 Строка реализации — using return_type = promote<fvar<RealType1, Order1>, fvar<RealType2, Order2>>;
1449 Строка реализации — using root_type = typename return_type::root_type;
1450 Строка реализации — constexpr size_t order = return_type::order_sum;
1451 Строка реализации — root_type const x0 = static_cast<root_type>(x);
1452 Строка реализации — root_type const y0 = static_cast<root_type>(y);
1453 Строка реализации — root_type dxydx[order + 1]{pow(x0, y0)};
1454 Строка реализации — BOOST_MATH_IF_CONSTEXPR (order == 0)
1455 Возвращает — return return_type(*dxydx);
1456 Альтернативная ветвь — else {
1457 Цикл — for (size_t i = 0; i < order && y0 - i != 0; ++i)
1458 Строка реализации — dxydx[i + 1] = (y0 - i) * dxydx[i] / x0;
1459 Строка реализации — std::array<fvar<root_type, order>, order + 1> lognx;
1460 Строка реализации — lognx.front() = fvar<root_type, order>(1);
1461 Директива препроцессора — #ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
1462 Строка реализации — lognx[1] = log(make_fvar<root_type, order>(x0));
1463 Директива препроцессора — #else  // for compilers that compile this branch when order == 0.
1464 Строка реализации — lognx[(std::min)(size_t(1), order)] = log(make_fvar<root_type, order>(x0));
1465 Директива препроцессора — #endif
1466 Цикл — for (size_t i = 1; i < order; ++i)
1467 Строка реализации — lognx[i + 1] = lognx[i] * lognx[1];
1468 Строка реализации — auto const f = [&dxydx, &lognx](size_t i, size_t j) {
1469 Строка реализации — size_t binomial = 1;
1470 Строка реализации — root_type sum = dxydx[i] * static_cast<root_type>(lognx[j]);
1471 Цикл — for (size_t k = 1; k <= i; ++k) {
1472 Строка реализации — (binomial *= (i - k + 1)) /= k;  // binomial_coefficient(i,k)
1473 Строка реализации — sum += binomial * dxydx[i - k] * lognx[j].derivative(k);
1475 Возвращает — return sum;
1477 Условие в исходнике — if (fabs(x0) < std::numeric_limits<root_type>::epsilon())
1478 Возвращает — return x.apply_derivatives_nonhorner(order, f, y);
1479 Возвращает — return x.apply_derivatives(order, f, y);
```

<a id="sym-1686977"></a>

## boost::math::differentiation::autodiff_v1::detail::pow::__anon340e83151102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1468 · function

```
boost::math::differentiation::autodiff_v1::detail::pow::__anon340e83151102(size_t i, size_t j)
```

Лямбда AST · строки 1468–1476

```
1468 Захват лямбды — [&dxydx, &lognx]
1469 Объявляет — size_t binomial = 1;
1470 Объявляет — root_type sum = dxydx[i] * static_cast<root_type>(lognx[j]);
1471 Цикл — for (size_t k = 1; k <= i; ++k)
1472   Обновляет (binomial *= (i - k + 1)) операцией /= с k
1473   Обновляет sum операцией += с binomial * dxydx[i - k] * lognx[j].derivative(k)
1475 Возвращает sum
```

<a id="sym-1686978"></a>

## boost::math::differentiation::autodiff_v1::detail::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1484 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::sqrt(fvar<RealType,Order> const & cr)
```

AST с фрагментами · строки 1484–1512

```
1485 Объявляет — using std::sqrt;
1486 Операция — using root_type = typename fvar<RealType, Order>::root_type;
1487 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1488 Объявляет — root_type derivatives[order + 1];
1489 Объявляет — root_type const x = static_cast<root_type>(cr);
1490 Записывает в *derivatives значение sqrt(x)
1491 Вызывает BOOST_MATH_IF_CONSTEXPR (order == 0)
1492 Возвращает fvar<RealType, Order>(*derivatives)
1493 Операция — else { root_type numerator = root_type(0.5)
1495 Объявляет — root_type powers = 1;
1496 Ветка препроцессора — #ifndef BOOST_MATH_NO_CXX17_IF_CONSTEXPR
1497   Записывает в derivatives[1] значение numerator / *derivatives
1498   Ветка препроцессора — #else // for compilers that compile this branch when order == 0.
1499     Записывает в derivatives[(std::min)(size_t(1), order)] значение numerator / *derivatives
1501 Операция — using diff_t = typename std::array<RealType, Order + 1>::difference_type;
1502 Цикл — for (size_t i = 2; i <= order; ++i)
1503   Обновляет numerator операцией *= с static_cast<root_type>(-0.5) * ((static_cast<diff_t>(i) << 1) - 3)
1504   Обновляет powers операцией *= с x
1505   Записывает в derivatives[i] значение numerator / (powers * *derivatives)
1507 Объявляет — auto const f = [&derivatives](size_t i) { return derivatives[i]; };
1508 Если (cr < std::numeric_limits<root_type>::epsilon())
1509   Возвращает cr.apply_derivatives_nonhorner(order, f)
1510 Возвращает cr.apply_derivatives(order, f)
```

<a id="sym-1686979"></a>

## boost::math::differentiation::autodiff_v1::detail::sqrt::__anon340e83151202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1507 · function

```
boost::math::differentiation::autodiff_v1::detail::sqrt::__anon340e83151202(size_t i)
```

Лямбда AST · строки 1507–1507

```
1507 Захват лямбды — [&derivatives]
1507 Возвращает derivatives[i]
```

<a id="sym-1686980"></a>

## boost::math::differentiation::autodiff_v1::detail::log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1516 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::log(fvar<RealType,Order> const & cr)
```

AST с фрагментами · строки 1516–1527

```
1517 Объявляет — using std::log;
1518 Операция — using root_type = typename fvar<RealType, Order>::root_type;
1519 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1520 Объявляет — root_type const d0 = log(static_cast<root_type>(cr));
1521 Вызывает BOOST_MATH_IF_CONSTEXPR (order == 0)
1522 Возвращает fvar<RealType, Order>(d0)
1523 Операция — else { auto const d1 = make_fvar<root_type, bool(order) ? order - 1 : 0>(static_cast<root_type>(cr)).inverse()
1525 Возвращает cr.apply_coefficients_nonhorner(order, [&d0, &d1](size_t i) { return i ? d1[i - 1] / i : d0; })
```

<a id="sym-1686981"></a>

## boost::math::differentiation::autodiff_v1::detail::log::__anon340e83151302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1525 · function

```
boost::math::differentiation::autodiff_v1::detail::log::__anon340e83151302(size_t i)
```

Лямбда AST · строки 1525–1525

```
1525 Захват лямбды — [&d0, &d1]
1525 Возвращает i ? d1[i - 1] / i : d0
```

<a id="sym-1686982"></a>

## boost::math::differentiation::autodiff_v1::detail::frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1530 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::frexp(fvar<RealType,Order> const & cr,int * exp)
```

AST · строки 1530–1536

```
1531 Объявляет — using std::exp2;
1532 Объявляет — using std::frexp;
1533 Операция — using root_type = typename fvar<RealType, Order>::root_type;
1534 Вызывает frexp(static_cast<root_type>(cr), exp)
1535 Возвращает cr * static_cast<root_type>(exp2(-*exp))
```

<a id="sym-1686983"></a>

## boost::math::differentiation::autodiff_v1::detail::ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1539 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::ldexp(fvar<RealType,Order> const & cr,int exp)
```

AST · строки 1539–1543

```
1541 Объявляет — using std::exp2;
1542 Возвращает cr * exp2(static_cast<typename fvar<RealType, Order>::root_type>(exp))
```

<a id="sym-1686984"></a>

## boost::math::differentiation::autodiff_v1::detail::cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1546 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::cos(fvar<RealType,Order> const & cr)
```

AST с фрагментами · строки 1546–1558

```
1547 Объявляет — BOOST_MATH_STD_USING using root_type = typename fvar<RealType, Order>::root_type;
1549 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1550 Объявляет — root_type const d0 = cos(static_cast<root_type>(cr));
1551 Вызывает BOOST_MATH_IF_CONSTEXPR (order == 0)
1552 Возвращает fvar<RealType, Order>(d0)
1553 Операция — else { root_type const d1 = -sin(static_cast<root_type>(cr))
1555 Объявляет — root_type const derivatives[4]{d0, d1, -d0, -d1};
1556 Возвращает cr.apply_derivatives(order, [&derivatives](size_t i) { return derivatives[i & 3]; })
```

<a id="sym-1686985"></a>

## boost::math::differentiation::autodiff_v1::detail::cos::__anon340e83151402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1556 · function

```
boost::math::differentiation::autodiff_v1::detail::cos::__anon340e83151402(size_t i)
```

Лямбда AST · строки 1556–1556

```
1556 Захват лямбды — [&derivatives]
1556 Возвращает derivatives[i & 3]
```

<a id="sym-1686986"></a>

## boost::math::differentiation::autodiff_v1::detail::sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1561 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::sin(fvar<RealType,Order> const & cr)
```

AST с фрагментами · строки 1561–1573

```
1562 Объявляет — BOOST_MATH_STD_USING using root_type = typename fvar<RealType, Order>::root_type;
1564 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1565 Объявляет — root_type const d0 = sin(static_cast<root_type>(cr));
1566 Вызывает BOOST_MATH_IF_CONSTEXPR (order == 0)
1567 Возвращает fvar<RealType, Order>(d0)
1568 Операция — else { root_type const d1 = cos(static_cast<root_type>(cr))
1570 Объявляет — root_type const derivatives[4]{d0, d1, -d0, -d1};
1571 Возвращает cr.apply_derivatives(order, [&derivatives](size_t i) { return derivatives[i & 3]; })
```

<a id="sym-1686987"></a>

## boost::math::differentiation::autodiff_v1::detail::sin::__anon340e83151502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1571 · function

```
boost::math::differentiation::autodiff_v1::detail::sin::__anon340e83151502(size_t i)
```

Лямбда AST · строки 1571–1571

```
1571 Захват лямбды — [&derivatives]
1571 Возвращает derivatives[i & 3]
```

<a id="sym-1686988"></a>

## boost::math::differentiation::autodiff_v1::detail::asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1576 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::asin(fvar<RealType,Order> const & cr)
```

AST с фрагментами · строки 1576–1588

```
1577 Объявляет — using std::asin;
1578 Операция — using root_type = typename fvar<RealType, Order>::root_type;
1579 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1580 Объявляет — root_type const d0 = asin(static_cast<root_type>(cr));
1581 Вызывает BOOST_MATH_IF_CONSTEXPR (order == 0)
1582 Возвращает fvar<RealType, Order>(d0)
1583 Операция — else { auto x = make_fvar<root_type, bool(order) ? order - 1 : 0>(static_cast<root_type>(cr))
1585 Объявляет — auto const d1 = sqrt((x *= x).negate() += 1).inverse();
1586 Возвращает cr.apply_coefficients_nonhorner(order, [&d0, &d1](size_t i) { return i ? d1[i - 1] / i : d0; })
```

<a id="sym-1686989"></a>

## boost::math::differentiation::autodiff_v1::detail::asin::__anon340e83151602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1586 · function

```
boost::math::differentiation::autodiff_v1::detail::asin::__anon340e83151602(size_t i)
```

Лямбда AST · строки 1586–1586

```
1586 Захват лямбды — [&d0, &d1]
1586 Возвращает i ? d1[i - 1] / i : d0
```

<a id="sym-1686990"></a>

## boost::math::differentiation::autodiff_v1::detail::tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1591 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::tan(fvar<RealType,Order> const & cr)
```

AST с фрагментами · строки 1591–1603

```
1592 Объявляет — using std::tan;
1593 Операция — using root_type = typename fvar<RealType, Order>::root_type;
1594 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1595 Объявляет — root_type const d0 = tan(static_cast<root_type>(cr));
1596 Вызывает BOOST_MATH_IF_CONSTEXPR (order == 0)
1597 Возвращает fvar<RealType, Order>(d0)
1598 Операция — else { auto c = cos(make_fvar<root_type, bool(order) ? order - 1 : 0>(static_cast<root_type>(cr)))
1600 Объявляет — auto const d1 = (c *= c).inverse();
1601 Возвращает cr.apply_coefficients_nonhorner(order, [&d0, &d1](size_t i) { return i ? d1[i - 1] / i : d0; })
```

<a id="sym-1686991"></a>

## boost::math::differentiation::autodiff_v1::detail::tan::__anon340e83151702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1601 · function

```
boost::math::differentiation::autodiff_v1::detail::tan::__anon340e83151702(size_t i)
```

Лямбда AST · строки 1601–1601

```
1601 Захват лямбды — [&d0, &d1]
1601 Возвращает i ? d1[i - 1] / i : d0
```

<a id="sym-1686992"></a>

## boost::math::differentiation::autodiff_v1::detail::atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1606 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::atan(fvar<RealType,Order> const & cr)
```

AST с фрагментами · строки 1606–1618

```
1607 Объявляет — using std::atan;
1608 Операция — using root_type = typename fvar<RealType, Order>::root_type;
1609 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1610 Объявляет — root_type const d0 = atan(static_cast<root_type>(cr));
1611 Вызывает BOOST_MATH_IF_CONSTEXPR (order == 0)
1612 Возвращает fvar<RealType, Order>(d0)
1613 Операция — else { auto x = make_fvar<root_type, bool(order) ? order - 1 : 0>(static_cast<root_type>(cr))
1615 Объявляет — auto const d1 = ((x *= x) += 1).inverse();
1616 Возвращает cr.apply_coefficients(order, [&d0, &d1](size_t i) { return i ? d1[i - 1] / i : d0; })
```

<a id="sym-1686993"></a>

## boost::math::differentiation::autodiff_v1::detail::atan::__anon340e83151802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1616 · function

```
boost::math::differentiation::autodiff_v1::detail::atan::__anon340e83151802(size_t i)
```

Лямбда AST · строки 1616–1616

```
1616 Захват лямбды — [&d0, &d1]
1616 Возвращает i ? d1[i - 1] / i : d0
```

<a id="sym-1686994"></a>

## boost::math::differentiation::autodiff_v1::detail::atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1621 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::atan2(fvar<RealType,Order> const & cr,typename fvar<RealType,Order>::root_type const & ca)
```

AST с фрагментами · строки 1621–1634

```
1623 Объявляет — using std::atan2;
1624 Операция — using root_type = typename fvar<RealType, Order>::root_type;
1625 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1626 Объявляет — root_type const d0 = atan2(static_cast<root_type>(cr), ca);
1627 Вызывает BOOST_MATH_IF_CONSTEXPR (order == 0)
1628 Возвращает fvar<RealType, Order>(d0)
1629 Операция — else { auto y = make_fvar<root_type, bool(order) ? order - 1 : 0>(static_cast<root_type>(cr))
1631 Объявляет — auto const d1 = ca / ((y *= y) += (ca * ca));
1632 Возвращает cr.apply_coefficients(order, [&d0, &d1](size_t i) { return i ? d1[i - 1] / i : d0; })
```

<a id="sym-1686995"></a>

## boost::math::differentiation::autodiff_v1::detail::atan2::__anon340e83151902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1632 · function

```
boost::math::differentiation::autodiff_v1::detail::atan2::__anon340e83151902(size_t i)
```

Лямбда AST · строки 1632–1632

```
1632 Захват лямбды — [&d0, &d1]
1632 Возвращает i ? d1[i - 1] / i : d0
```

<a id="sym-1686996"></a>

## boost::math::differentiation::autodiff_v1::detail::atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1637 · function

```
fvar<RealType,Order> boost::math::differentiation::autodiff_v1::detail::atan2(typename fvar<RealType,Order>::root_type const & ca,fvar<RealType,Order> const & cr)
```

AST с фрагментами · строки 1637–1650

```
1639 Объявляет — using std::atan2;
1640 Операция — using root_type = typename fvar<RealType, Order>::root_type;
1641 Объявляет — constexpr size_t order = fvar<RealType, Order>::order_sum;
1642 Объявляет — root_type const d0 = atan2(ca, static_cast<root_type>(cr));
1643 Вызывает BOOST_MATH_IF_CONSTEXPR (order == 0)
1644 Возвращает fvar<RealType, Order>(d0)
1645 Операция — else { auto x = make_fvar<root_type, bool(order) ? order - 1 : 0>(static_cast<root_type>(cr))
1647 Объявляет — auto const d1 = -ca / ((x *= x) += (ca * ca));
1648 Возвращает cr.apply_coefficients(order, [&d0, &d1](size_t i) { return i ? d1[i - 1] / i : d0; })
```

<a id="sym-1686997"></a>

## boost::math::differentiation::autodiff_v1::detail::atan2::__anon340e83151a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1648 · function

```
boost::math::differentiation::autodiff_v1::detail::atan2::__anon340e83151a02(size_t i)
```

Лямбда AST · строки 1648–1648

```
1648 Захват лямбды — [&d0, &d1]
1648 Возвращает i ? d1[i - 1] / i : d0
```

<a id="sym-1686998"></a>

## boost::math::differentiation::autodiff_v1::detail::atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1653 · function

```
promote<fvar<RealType1,Order1>,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::atan2(fvar<RealType1,Order1> const & cr1,fvar<RealType2,Order2> const & cr2)
```

AST с фрагментами · строки 1653–1677

```
1655 Объявляет — using std::atan2;
1656 Операция — using return_type = promote<fvar<RealType1, Order1>, fvar<RealType2, Order2>>;
1657 Операция — using root_type = typename return_type::root_type;
1658 Объявляет — constexpr size_t order = return_type::order_sum;
1659 Объявляет — root_type const y = static_cast<root_type>(cr1);
1660 Объявляет — root_type const x = static_cast<root_type>(cr2);
1661 Объявляет — root_type const d00 = atan2(y, x);
1662 Вызывает BOOST_MATH_IF_CONSTEXPR (order == 0)
1663 Возвращает return_type(d00)
1664 Операция — else { constexpr size_t order1 = fvar<RealType1, Order1>::order_sum
1666 Объявляет — constexpr size_t order2 = fvar<RealType2, Order2>::order_sum;
1667 Объявляет — auto x01 = make_fvar<typename fvar<RealType2, Order2>::root_type, order2 - 1>(x);
1668 Объявляет — auto const d01 = -y / ((x01 *= x01) += (y * y));
1669 Объявляет — auto y10 = make_fvar<typename fvar<RealType1, Order1>::root_type, order1 - 1>(y);
1670 Объявляет — auto x10 = make_fvar<typename fvar<RealType2, Order2>::root_type, 0, order2>(x);
1671 Объявляет — auto const d10 = x10 / ((x10 * x10) + (y10 *= y10));
1672 Объявляет — auto const f = [&d00, &d01, &d10](size_t i, size_t j) { return i ? d10[i - 1][j] / i : j ? d01[j - 1] / j : d00; };
1675 Возвращает cr1.apply_coefficients(order, f, cr2)
```

<a id="sym-1686999"></a>

## boost::math::differentiation::autodiff_v1::detail::atan2::__anon340e83151b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1672 · function

```
boost::math::differentiation::autodiff_v1::detail::atan2::__anon340e83151b02(size_t i, size_t j)
```

Лямбда AST · строки 1672–1674

```
1672 Захват лямбды — [&d00, &d01, &d10]
1673 Возвращает i ? d10[i - 1][j] / i : j ? d01[j - 1] / j : d00
```

<a id="sym-1687000"></a>

## boost::math::differentiation::autodiff_v1::detail::fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/differentiation/autodiff.hpp, строка 1680 · function

```
promote<fvar<RealType1,Order1>,fvar<RealType2,Order2>> boost::math::differentiation::autodiff_v1::detail::fmod(fvar<RealType1,Order1> const & cr1,fvar<RealType2,Order2> const & cr2)
```

AST · строки 1680–1686

```
1682 Объявляет — using boost::math::trunc;
1683 Объявляет — auto const numer = static_cast<typename fvar<RealType1, Order1>::root_type>(cr1);
1684 Объявляет — auto const denom = static_cast<typename fvar<RealType2, Order2>::root_type>(cr2);
1685 Возвращает cr1 - cr2 * trunc(numer / denom)
```

