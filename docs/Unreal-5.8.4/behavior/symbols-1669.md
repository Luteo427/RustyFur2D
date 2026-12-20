# Записи 1668001–1669000

[По модулям](README.md) · [Предыдущий том](symbols-1668.md) · [Следующий том](symbols-1670.md)

<a id="sym-1668001"></a>

## boost::histogram::unlimited_storage::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 553 · function

```
void boost::histogram::unlimited_storage::adder::operator ()(T * tp,buffer_type & b,std::size_t i,const U & x)
```

Передаёт управление is_x_integral с аргументами std::is_integral<U>{}, tp, b, i, x. Сам вызов записан как отдельная инструкция.

AST · строки 553–555

```
554 Вызывает is_x_integral(std::is_integral<U>{}, tp, b, i, x)
```

<a id="sym-1668002"></a>

## boost::histogram::unlimited_storage::adder::is_x_integral

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 558 · function

```
void boost::histogram::unlimited_storage::adder::is_x_integral(std::false_type,T * tp,buffer_type & b,std::size_t i,const U & x)
```

AST с фрагментами · строки 558–564

```
561 Объявляет — const auto v = static_cast<double>(x);
562 Вызывает b.template make<double>(b.size, tp)
563 Фрагмент с неоднозначным синтаксисом — operator()(static_cast<double*>(b.ptr), b, i, v)
563 Операция — ;
```

<a id="sym-1668003"></a>

## boost::histogram::unlimited_storage::adder::is_x_integral

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 567 · function

```
void boost::histogram::unlimited_storage::adder::is_x_integral(std::false_type,T * tp,buffer_type & b,std::size_t i,const large_int & x)
```

AST с фрагментами · строки 567–573

```
570 Объявляет — const auto v = static_cast<large_int>(x);
571 Вызывает b.template make<large_int>(b.size, tp)
572 Фрагмент с неоднозначным синтаксисом — operator()(static_cast<large_int*>(b.ptr), b, i, v)
572 Операция — ;
```

<a id="sym-1668004"></a>

## boost::histogram::unlimited_storage::adder::is_x_integral

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 576 · function

```
void boost::histogram::unlimited_storage::adder::is_x_integral(std::true_type,T * tp,buffer_type & b,std::size_t i,const U & x)
```

Передаёт управление is_x_unsigned с аргументами std::is_unsigned<U>{}, tp, b, i, x. Сам вызов записан как отдельная инструкция.

AST · строки 576–578

```
577 Вызывает is_x_unsigned(std::is_unsigned<U>{}, tp, b, i, x)
```

<a id="sym-1668005"></a>

## boost::histogram::unlimited_storage::adder::is_x_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 581 · function

```
void boost::histogram::unlimited_storage::adder::is_x_unsigned(std::false_type,T * tp,buffer_type & b,std::size_t i,const U & x)
```

AST · строки 581–587

```
583 Если (x >= 0)
584   Вызывает is_x_unsigned(std::true_type{}, tp, b, i, detail::make_unsigned(x))
585 Иначе
586   Вызывает is_x_integral(std::false_type{}, tp, b, i, static_cast<double>(x))
```

<a id="sym-1668006"></a>

## boost::histogram::unlimited_storage::adder::is_x_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 590 · function

```
void boost::histogram::unlimited_storage::adder::is_x_unsigned(std::true_type,T * tp,buffer_type & b,std::size_t i,const U & x)
```

AST · строки 590–597

```
591 Если (detail::safe_radd(tp[i], x))
591   Завершает вызов без значения
593 Объявляет — const auto y = x;
594 Операция — using TN = detail::next_type<typename buffer_type::types, T>;
595 Вызывает b.template make<TN>(b.size, tp)
596 Вызывает is_x_unsigned(std::true_type{}, static_cast<TN*>(b.ptr), b, i, y)
```

<a id="sym-1668007"></a>

## boost::histogram::unlimited_storage::adder::is_x_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 600 · function

```
void boost::histogram::unlimited_storage::adder::is_x_unsigned(std::true_type,large_int * tp,buffer_type &,std::size_t i,const U & x)
```

AST · строки 600–603

```
602 Обновляет tp[i] операцией += с x
```

<a id="sym-1668008"></a>

## boost::histogram::unlimited_storage::multiplier::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 608 · function

```
void boost::histogram::unlimited_storage::multiplier::operator ()(T * tp,buffer_type & b,const double x)
```

AST с фрагментами · строки 608–612

```
610 Вызывает b.template make<double>(b.size, tp)
611 Фрагмент с неоднозначным синтаксисом — operator()(static_cast<double*>(b.ptr), b, x)
611 Операция — ;
```

<a id="sym-1668009"></a>

## boost::histogram::unlimited_storage::multiplier::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 614 · function

```
void boost::histogram::unlimited_storage::multiplier::operator ()(double * tp,buffer_type & b,const double x)
```

AST · строки 614–616

```
615 Цикл — for (auto end = tp + b.size; tp != end; ++tp)
615   Обновляет *tp операцией *= с x
```

<a id="sym-1668010"></a>

## boost::histogram::unlimited_storage::multiplier::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 619 · function

```
void boost::histogram::unlimited_storage::multiplier::operator ()(T * tp,buffer_type & b,std::size_t i,const double x)
```

AST с фрагментами · строки 619–622

```
620 Вызывает b.template make<double>(b.size, tp)
621 Фрагмент с неоднозначным синтаксисом — operator()(static_cast<double*>(b.ptr), b, i, x)
621 Операция — ;
```

<a id="sym-1668011"></a>

## boost::histogram::unlimited_storage::multiplier::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unlimited_storage.hpp, строка 624 · function

```
void boost::histogram::unlimited_storage::multiplier::operator ()(double * tp,buffer_type &,std::size_t i,const double x)
```

AST · строки 624–626

```
625 Обновляет tp[i] операцией *= с static_cast<double>(x)
```

<a id="sym-1668012"></a>

## boost::histogram::unsafe_access::axes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unsafe_access.hpp, строка 34 · function

```
auto & boost::histogram::unsafe_access::axes(Histogram & hist)
```

Границы Ctags · строки 34–36

```
35 Возвращает hist.axes_
```

<a id="sym-1668013"></a>

## boost::histogram::unsafe_access::axes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unsafe_access.hpp, строка 40 · function

```
const auto & boost::histogram::unsafe_access::axes(const Histogram & hist)
```

Границы Ctags · строки 40–42

```
41 Возвращает hist.axes_
```

<a id="sym-1668014"></a>

## boost::histogram::unsafe_access::axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unsafe_access.hpp, строка 50 · function

```
decltype(auto) boost::histogram::unsafe_access::axis(Histogram & hist,std::integral_constant<unsigned,I>={})
```

Границы Ctags · строки 50–53

```
51 Вызывает assert(I < hist.rank())
52 Возвращает detail::axis_get<I>(hist.axes_)
```

<a id="sym-1668015"></a>

## boost::histogram::unsafe_access::axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unsafe_access.hpp, строка 61 · function

```
decltype(auto) boost::histogram::unsafe_access::axis(Histogram & hist,unsigned i)
```

AST · строки 61–64

```
62 Вызывает assert(i < hist.rank())
63 Возвращает detail::axis_get(hist.axes_, i)
```

<a id="sym-1668016"></a>

## boost::histogram::unsafe_access::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unsafe_access.hpp, строка 71 · function

```
auto & boost::histogram::unsafe_access::storage(Histogram & hist)
```

Границы Ctags · строки 71–73

```
72 Возвращает hist.storage_
```

<a id="sym-1668017"></a>

## boost::histogram::unsafe_access::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unsafe_access.hpp, строка 77 · function

```
const auto & boost::histogram::unsafe_access::storage(const Histogram & hist)
```

Границы Ctags · строки 77–79

```
78 Возвращает hist.storage_
```

<a id="sym-1668018"></a>

## boost::histogram::unsafe_access::offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unsafe_access.hpp, строка 86 · function

```
auto & boost::histogram::unsafe_access::offset(Histogram & hist)
```

Границы Ctags · строки 86–88

```
87 Возвращает hist.offset_
```

<a id="sym-1668019"></a>

## boost::histogram::unsafe_access::offset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unsafe_access.hpp, строка 92 · function

```
const auto & boost::histogram::unsafe_access::offset(const Histogram & hist)
```

Границы Ctags · строки 92–94

```
93 Возвращает hist.offset_
```

<a id="sym-1668020"></a>

## boost::histogram::unsafe_access::unlimited_storage_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unsafe_access.hpp, строка 101 · function

```
auto & boost::histogram::unsafe_access::unlimited_storage_buffer(unlimited_storage<Allocator> & storage)
```

Границы Ctags · строки 101–103

```
102 Возвращает storage.buffer_
```

<a id="sym-1668021"></a>

## boost::histogram::unsafe_access::storage_adaptor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/unsafe_access.hpp, строка 110 · function

```
auto & boost::histogram::unsafe_access::storage_adaptor_impl(storage_adaptor<T> & storage)
```

Границы Ctags · строки 110–112

```
111 Возвращает static_cast<typename storage_adaptor<T>::impl_type&>(storage)
```

<a id="sym-1668022"></a>

## boost::histogram::utility::binomial_proportion_interval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 38 · prototype

```
interval_type boost::histogram::utility::binomial_proportion_interval::operator ()(value_type successes,value_type failures) const
```

Явное объявление · строки 38–38

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1668023"></a>

## boost::histogram::utility::binomial_proportion_interval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 46 · function

```
interval_type boost::histogram::utility::binomial_proportion_interval::operator ()(const accumulators::fraction<T> & fraction) const
```

AST · строки 46–48

```
47 Возвращает operator()(fraction.successes(), fraction.failures())
```

<a id="sym-1668024"></a>

## boost::histogram::utility::deviation::deviation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 64 · function

```
boost::histogram::utility::deviation::deviation(double d)
```

AST · строки 64–67

```
64 Инициализирует — : d_{d}
65 Если (d <= 0)
66   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("scaling factor must be positive"))
```

<a id="sym-1668025"></a>

## boost::histogram::utility::deviation::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 71 · function

```
boost::histogram::utility::deviation::operator T() const
```

Границы Ctags · строки 71–73

```
72 Возвращает static_cast<T>(d_)
```

<a id="sym-1668026"></a>

## boost::histogram::utility::deviation::operator confidence_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 76 · prototype

```
boost::histogram::utility::deviation::operator confidence_level() const
```

[Разбор связанной реализации](symbols-1669.md#sym-1668036)

Комментарий исходника

```
implicit conversion to confidence level
```

<a id="sym-1668027"></a>

## boost::histogram::utility::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 78 · function

```
deviation boost::histogram::utility::operator *(deviation d,double z)
```

Возвращает результат deviation с аргументами d.d_ * z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–80

```
79 Возвращает deviation(d.d_ * z)
```

<a id="sym-1668028"></a>

## boost::histogram::utility::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 81 · function

```
deviation boost::histogram::utility::operator *(double z,deviation d)
```

AST · строки 81–81

```
81 Возвращает d * z
```

<a id="sym-1668029"></a>

## boost::histogram::utility::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 82 · function

```
bool boost::histogram::utility::operator ==(deviation a,deviation b)
```

Результат определяет оператор == для левого операнда a.d_ и правого операнда b.d_.

AST · строки 82–82

```
82 Возвращает a.d_ == b.d_
```

<a id="sym-1668030"></a>

## boost::histogram::utility::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 83 · function

```
bool boost::histogram::utility::operator !=(deviation a,deviation b)
```

AST · строки 83–83

```
83 Возвращает !(a == b)
```

<a id="sym-1668031"></a>

## boost::histogram::utility::confidence_level::confidence_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 96 · function

```
boost::histogram::utility::confidence_level::confidence_level(double cl)
```

AST · строки 96–99

```
96 Инициализирует — : cl_{cl}
97 Если (cl <= 0 || cl >= 1)
98   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument("0 < cl < 1 is required"))
```

<a id="sym-1668032"></a>

## boost::histogram::utility::confidence_level::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 103 · function

```
boost::histogram::utility::confidence_level::operator T() const
```

Границы Ctags · строки 103–105

```
104 Возвращает static_cast<T>(cl_)
```

<a id="sym-1668033"></a>

## boost::histogram::utility::confidence_level::operator deviation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 108 · function

```
boost::histogram::utility::confidence_level::operator deviation() const
```

Границы Ctags · строки 108–110

```
109 Возвращает deviation{detail::normal_ppf(std::fma(0.5, cl_, 0.5))}
```

<a id="sym-1668034"></a>

## boost::histogram::utility::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 112 · function

```
bool boost::histogram::utility::operator ==(confidence_level a,confidence_level b)
```

Результат определяет оператор == для левого операнда a.cl_ и правого операнда b.cl_.

AST · строки 112–114

```
113 Возвращает a.cl_ == b.cl_
```

<a id="sym-1668035"></a>

## boost::histogram::utility::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 115 · function

```
bool boost::histogram::utility::operator !=(confidence_level a,confidence_level b)
```

AST · строки 115–117

```
116 Возвращает !(a == b)
```

<a id="sym-1668036"></a>

## boost::histogram::utility::deviation::operator confidence_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/binomial_proportion_interval.hpp, строка 123 · function

```
boost::histogram::utility::deviation::operator confidence_level() const
```

Границы Ctags · строки 123–126

```
125 Возвращает confidence_level{std::fma(2.0, detail::normal_cdf(d_), -1.0)}
```

<a id="sym-1668037"></a>

## boost::histogram::utility::clopper_pearson_interval::clopper_pearson_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/clopper_pearson_interval.hpp, строка 47 · function

```
boost::histogram::utility::clopper_pearson_interval::clopper_pearson_interval(confidence_level cl=deviation{1})
```

AST · строки 47–48

```
48 Инициализирует — : alpha_half_{static_cast<value_type>(0.5 - 0.5 * static_cast<double>(cl))}
48 Пустое тело функции.
```

<a id="sym-1668038"></a>

## boost::histogram::utility::clopper_pearson_interval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/clopper_pearson_interval.hpp, строка 57 · function

```
interval_type boost::histogram::utility::clopper_pearson_interval::operator ()(value_type successes,value_type failures) const
```

AST · строки 57–73

```
61 Объявляет — const value_type total = successes + failures;
62 Если (successes == 0)
62   Возвращает {0, 1 - std::pow(alpha_half_, 1 / total)}
63 Если (failures == 0)
63   Возвращает {std::pow(alpha_half_, 1 / total), 1}
68 Объявляет — math::beta_distribution<value_type> beta_a(successes, failures + 1);
69 Объявляет — const value_type a = math::quantile(beta_a, alpha_half_);
70 Объявляет — math::beta_distribution<value_type> beta_b(successes + 1, failures);
71 Объявляет — const value_type b = math::quantile(beta_b, 1 - alpha_half_);
72 Возвращает {a, b}
```

<a id="sym-1668039"></a>

## boost::histogram::utility::jeffreys_interval::jeffreys_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/jeffreys_interval.hpp, строка 44 · function

```
boost::histogram::utility::jeffreys_interval::jeffreys_interval(confidence_level cl=deviation{1})
```

AST · строки 44–45

```
45 Инициализирует — : alpha_half_{static_cast<value_type>(0.5 - 0.5 * static_cast<double>(cl))}
45 Пустое тело функции.
```

<a id="sym-1668040"></a>

## boost::histogram::utility::jeffreys_interval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/jeffreys_interval.hpp, строка 54 · function

```
interval_type boost::histogram::utility::jeffreys_interval::operator ()(value_type successes,value_type failures) const
```

AST · строки 54–68

```
57 Объявляет — const value_type half{0.5};
58 Объявляет — const value_type total = successes + failures;
61 Если (successes == 0)
61   Возвращает {0, 1 - std::pow(alpha_half_, 1 / total)}
62 Если (failures == 0)
62   Возвращает {std::pow(alpha_half_, 1 / total), 1}
64 Объявляет — math::beta_distribution<value_type> beta(successes + half, failures + half);
65 Объявляет — const value_type a = successes == 1 ? 0 : math::quantile(beta, alpha_half_);
66 Объявляет — const value_type b = failures == 1 ? 1 : math::quantile(beta, 1 - alpha_half_);
67 Возвращает {a, b}
```

<a id="sym-1668041"></a>

## boost::histogram::utility::wald_interval::wald_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/wald_interval.hpp, строка 52 · function

```
boost::histogram::utility::wald_interval::wald_interval(deviation d=deviation{1.0})
```

AST · строки 52–53

```
53 Инициализирует — : z_{static_cast<value_type>(d)}
53 Пустое тело функции.
```

<a id="sym-1668042"></a>

## boost::histogram::utility::wald_interval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/wald_interval.hpp, строка 62 · function

```
interval_type boost::histogram::utility::wald_interval::operator ()(value_type successes,value_type failures) const
```

AST · строки 62–70

```
66 Объявляет — const value_type total_inv = 1 / (successes + failures);
67 Объявляет — const value_type a = successes * total_inv;
68 Объявляет — const value_type b = (z_ * total_inv) * std::sqrt(successes * failures * total_inv);
69 Возвращает {a - b, a + b}
```

<a id="sym-1668043"></a>

## boost::histogram::utility::wilson_interval::wilson_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/wilson_interval.hpp, строка 51 · function

```
boost::histogram::utility::wilson_interval::wilson_interval(deviation d=deviation{1.0})
```

AST · строки 51–52

```
52 Инициализирует — : z_{static_cast<value_type>(d)}
52 Пустое тело функции.
```

<a id="sym-1668044"></a>

## boost::histogram::utility::wilson_interval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/utility/wilson_interval.hpp, строка 61 · function

```
interval_type boost::histogram::utility::wilson_interval::operator ()(value_type successes,value_type failures) const
```

AST · строки 61–76

```
69 Объявляет — const value_type half{0.5}, quarter{0.25}, zsq{z_ * z_};
70 Объявляет — const value_type total = successes + failures;
71 Объявляет — const value_type minv = 1 / (total + zsq);
72 Объявляет — const value_type t1 = (successes + half * zsq) * minv;
73 Объявляет — const value_type t2 = z_ * minv * std::sqrt(successes * failures / total + quarter * zsq);
75 Возвращает {t1 - t2, t1 + t2}
```

<a id="sym-1668045"></a>

## boost::histogram::weight_type::operator weight_type<U>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/weight.hpp, строка 28 · function

```
boost::histogram::weight_type::operator weight_type<U>() const
```

Границы Ctags · строки 28–30

```
29 Возвращает weight_type<U>{static_cast<U>(value)}
```

<a id="sym-1668046"></a>

## boost::histogram::weight

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/histogram/weight.hpp, строка 38 · function

```
auto boost::histogram::weight(T && t)
```

AST · строки 38–40

```
39 Возвращает weight_type<T>{std::forward<T>(t)}
```

<a id="sym-1668047"></a>

## boost::hof::detail::lvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/alias.hpp, строка 82 · function

```
T & boost::hof::detail::lvalue(T & x)
```

Границы Ctags · строки 82–85

```
84 Возвращает x
```

<a id="sym-1668048"></a>

## boost::hof::detail::lvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/alias.hpp, строка 88 · function

```
const T & boost::hof::detail::lvalue(const T & x)
```

Границы Ctags · строки 88–91

```
90 Возвращает x
```

<a id="sym-1668049"></a>

## boost::hof::detail::alias_static_storage::BOOST_HOF_IS_EMPTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/alias.hpp, строка 150 · prototype

```
static_assert (&& BOOST_HOF_IS_LITERAL (T)&& BOOST_HOF_IS_DEFAULT_CONSTRUCTIBLE (T),"In-class initialization is not yet implemented on MSVC") boost::hof::detail::alias_static_storage::BOOST_HOF_IS_EMPTY(T)
```

[Одноимённые определения макроса](macros.md#macro-89)

Комментарий исходника

```
Since we disable the error for 4579 on MSVC, which leaves the static
member unitialized at runtime, it is, therefore, only safe to use this
class on types that are empty with constructors that have no possible
side effects.
```

<a id="sym-1668050"></a>

## boost::hof::alias_static::alias_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/alias.hpp, строка 166 · function

```
boost::hof::alias_static::alias_static(Ts &&...)
```

AST · строки 166–167

```
167 Пустое тело функции.
```

<a id="sym-1668051"></a>

## boost::hof::alias_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/alias.hpp, строка 171 · function

```
const T & boost::hof::alias_value(const alias_static<T,Tag> &,Ts &&...)
```

Границы Ctags · строки 171–174

```
173 Возвращает detail::alias_static_storage<T, Tag>::value
```

<a id="sym-1668052"></a>

## boost::hof::always_detail::always_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/always.hpp, строка 93 · function

```
result_type boost::hof::always_detail::always_base::operator ()(As &&...) const
```

AST · строки 93–97

```
96 Возвращает this->x
```

<a id="sym-1668053"></a>

## boost::hof::always_detail::always_base::always_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/always.hpp, строка 105 · function

```
boost::hof::always_detail::always_base::always_base(T xp)
```

AST · строки 105–107

```
106 Инициализирует — : x(xp)
107 Пустое тело функции.
```

<a id="sym-1668054"></a>

## boost::hof::always_detail::always_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/always.hpp, строка 113 · function

```
result_type boost::hof::always_detail::always_base::operator ()(As &&...) const
```

AST · строки 113–117

```
116 Возвращает this->x
```

<a id="sym-1668055"></a>

## boost::hof::always_detail::always_base::always_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/always.hpp, строка 130 · function

```
boost::hof::always_detail::always_base::always_base()
```

AST · строки 130–131

```
131 Пустое тело функции.
```

<a id="sym-1668056"></a>

## boost::hof::always_detail::always_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/always.hpp, строка 137 · function

```
BOOST_HOF_ALWAYS_VOID_RETURN boost::hof::always_detail::always_base::operator ()(As &&...) const
```

AST · строки 137–142

```
139 Ветка препроцессора — #if BOOST_HOF_NO_CONSTEXPR_VOID
140   Возвращает void_()
```

<a id="sym-1668057"></a>

## boost::hof::always_detail::always_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/always.hpp, строка 148 · function

```
always_detail::always_base<T> boost::hof::always_detail::always_f::operator ()(T x) const
```

AST · строки 148–151

```
150 Возвращает always_detail::always_base<T>(x)
```

<a id="sym-1668058"></a>

## boost::hof::always_detail::always_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/always.hpp, строка 153 · function

```
always_detail::always_base<void> boost::hof::always_detail::always_f::operator ()() const
```

AST · строки 153–156

```
155 Возвращает always_detail::always_base<void>()
```

<a id="sym-1668059"></a>

## boost::hof::always_detail::always_ref_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/always.hpp, строка 162 · function

```
always_detail::always_base<T &> boost::hof::always_detail::always_ref_f::operator ()(T & x) const
```

AST · строки 162–165

```
164 Возвращает always_detail::always_base<T&>(x)
```

<a id="sym-1668060"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/always.hpp, строка 169 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(always,always_detail::always_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668061"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/always.hpp, строка 170 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(always_ref,always_detail::always_ref_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668062"></a>

## boost::hof::detail::apply_mem_data::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply.hpp, строка 138 · function

```
boost::hof::detail::apply_mem_data::operator ()(R Base::* pmd,Derived && ref) const
```

AST · строки 138–141

```
140 Возвращает BOOST_HOF_FORWARD(Derived)(ref).*pmd
```

<a id="sym-1668063"></a>

## boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply.hpp, строка 156 · prototype

```
boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT(apply_mem_fn,id_<F>,id_<T>,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-91)

<a id="sym-1668064"></a>

## boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply.hpp, строка 165 · prototype

```
boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT(apply_mem_fn,id_<F>,id_<U>,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-91)

<a id="sym-1668065"></a>

## boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply.hpp, строка 174 · prototype

```
boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT(apply_mem_fn,id_<F>,id_<T &>,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-91)

<a id="sym-1668066"></a>

## boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply.hpp, строка 183 · prototype

```
boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT(apply_mem_data,id_<F>,id_<T>)
```

[Одноимённые определения макроса](macros.md#macro-91)

<a id="sym-1668067"></a>

## boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply.hpp, строка 192 · prototype

```
boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT(apply_mem_data,id_<F>,id_<U>)
```

[Одноимённые определения макроса](macros.md#macro-91)

<a id="sym-1668068"></a>

## boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply.hpp, строка 201 · prototype

```
boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT(apply_mem_data,id_<F>,id_<T &>)
```

[Одноимённые определения макроса](macros.md#macro-91)

<a id="sym-1668069"></a>

## boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply.hpp, строка 235 · prototype

```
boost::hof::detail::apply_f::BOOST_HOF_SFINAE_MANUAL_RESULT(F,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-91)

<a id="sym-1668070"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply.hpp, строка 244 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(apply,detail::apply_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668071"></a>

## boost::hof::detail::eval_ordered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply_eval.hpp, строка 81 · function

```
R boost::hof::detail::eval_ordered(const F & f,Pack && p)
```

Возвращает результат p с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает p(f)
```

<a id="sym-1668072"></a>

## boost::hof::detail::eval_ordered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply_eval.hpp, строка 87 · function

```
R boost::hof::detail::eval_ordered(const F & f,Pack && p,T && x,Ts &&...xs)
```

AST · строки 87–90

```
89 Возвращает boost::hof::detail::eval_ordered<R>(f, boost::hof::pack_join(BOOST_HOF_FORWARD(Pack)(p), boost::hof::pack_forward(boost::hof::eval(x))), BOOST_HOF_FORWARD(Ts)(xs)...)
```

<a id="sym-1668073"></a>

## boost::hof::detail::apply_eval_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply_eval.hpp, строка 119 · function

```
R boost::hof::detail::apply_eval_f::operator ()(const F & f,Ts &&...xs) const
```

Границы Ctags с фрагментами · строки 119–129

```
121 Фрагмент с неоднозначным синтаксисом — return
122 Ветка препроцессора — #if BOOST_HOF_NO_ORDERED_BRACE_INIT
123   Вызывает boost::hof::detail::eval_ordered<R> (f, boost::hof::pack(), BOOST_HOF_FORWARD(Ts)(xs)...)
125   Ветка препроцессора — #else
126     Операция — boost::hof::detail::eval_helper<R> {f, boost::hof::eval(BOOST_HOF_FORWARD(Ts)(xs))...}.result
```

<a id="sym-1668074"></a>

## boost::hof::detail::apply_eval_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply_eval.hpp, строка 137 · function

```
detail::holder<Ts...>::type boost::hof::detail::apply_eval_f::operator ()(const F & f,Ts &&...xs) const
```

Границы Ctags с фрагментами · строки 137–147

```
139 Фрагмент с неоднозначным синтаксисом — return (typename detail::holder<Ts...>::type)
140 Ветка препроцессора — #if BOOST_HOF_NO_ORDERED_BRACE_INIT
141   Вызывает boost::hof::detail::eval_ordered<R> (f, boost::hof::pack(), BOOST_HOF_FORWARD(Ts)(xs)...)
143   Ветка препроцессора — #else
144     Операция — boost::hof::detail::eval_helper<R> {f, boost::hof::eval(BOOST_HOF_FORWARD(Ts)(xs))...}
```

<a id="sym-1668075"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/apply_eval.hpp, строка 152 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(apply_eval,detail::apply_eval_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668076"></a>

## boost::hof::detail::perfect_ref::perfect_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/arg.hpp, строка 58 · function

```
boost::hof::detail::perfect_ref::perfect_ref(value_type & x)
```

AST · строки 58–60

```
59 Инициализирует — : value(BOOST_HOF_FORWARD(T)(x))
60 Пустое тело функции.
```

<a id="sym-1668077"></a>

## boost::hof::detail::ignore::ignore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/arg.hpp, строка 67 · function

```
boost::hof::detail::ignore::ignore(T &&...)
```

AST · строки 67–68

```
68 Пустое тело функции.
```

<a id="sym-1668078"></a>

## boost::hof::detail::args_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/arg.hpp, строка 75 · prototype

```
auto boost::hof::detail::args_at::operator ()(ignore<N>...,T x,Ts...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668079"></a>

## boost::hof::detail::make_args_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/arg.hpp, строка 80 · function

```
args_at<N...> boost::hof::detail::make_args_at(seq<N...>)
```

AST · строки 80–83

```
82 Возвращает {}
```

<a id="sym-1668080"></a>

## boost::hof::detail::get_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/arg.hpp, строка 86 · prototype

```
auto boost::hof::detail::get_args(Ts &&...xs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668081"></a>

## boost::hof::detail::make_args_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/arg.hpp, строка 95 · prototype

```
auto boost::hof::detail::make_args_f::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668082"></a>

## boost::hof::detail::arg_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/arg.hpp, строка 104 · function

```
make_args_f<std::size_t,IntegralConstant::value> boost::hof::detail::arg_f::operator ()(IntegralConstant) const
```

AST · строки 104–107

```
106 Возвращает make_args_f<std::size_t, IntegralConstant::value>()
```

<a id="sym-1668083"></a>

## boost::hof::arg_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/arg.hpp, строка 116 · prototype

```
auto boost::hof::arg_c(Ts &&...xs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668084"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/arg.hpp, строка 122 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(arg,detail::arg_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668085"></a>

## boost::hof::detail::capture_invoke::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 82 · function

```
boost::hof::detail::capture_invoke::BOOST_HOF_INHERIT_CONSTRUCTOR(capture_invoke,base)
```

Возвращает результат this->first с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–87

```
86 Возвращает this->first(xs...)
```

<a id="sym-1668086"></a>

## boost::hof::detail::capture_invoke::get_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 90 · function

```
const Pack & boost::hof::detail::capture_invoke::get_pack(Ts &&...xs) const
```

Возвращает результат this->second с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90–93

```
92 Возвращает this->second(xs...)
```

<a id="sym-1668087"></a>

## boost::hof::detail::capture_invoke::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 121 · prototype

```
boost::hof::detail::capture_invoke::BOOST_HOF_RETURNS_CLASS(capture_invoke)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668088"></a>

## boost::hof::detail::capture_invoke::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 124 · prototype

```
boost::hof::detail::capture_invoke::BOOST_HOF_SFINAE_RESULT(typename result_of<decltype(boost::hof::pack_join) ,id_<const Pack &>,result_of<decltype(boost::hof::pack_forward) ,id_<Ts>...>>::type,id_<detail::callable_base<F> &&>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668089"></a>

## boost::hof::detail::capture_pack::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 146 · prototype

```
boost::hof::detail::capture_pack::BOOST_HOF_INHERIT_CONSTRUCTOR(capture_pack,Pack)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668090"></a>

## boost::hof::detail::capture_pack::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 148 · prototype

```
boost::hof::detail::capture_pack::BOOST_HOF_RETURNS_CLASS(capture_pack)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668091"></a>

## boost::hof::detail::capture_pack::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 152 · prototype

```
auto boost::hof::detail::capture_pack::operator ()(F f) const
```

Комментарий исходника

```
TODO: Should use rvalue ref qualifier
```

<a id="sym-1668092"></a>

## boost::hof::detail::make_capture_pack_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 165 · function

```
capture_pack<Pack> boost::hof::detail::make_capture_pack_f::operator ()(Pack p) const
```

Границы Ctags · строки 165–169

```
168 Возвращает capture_pack<Pack>(static_cast<Pack&&>(p))
```

<a id="sym-1668093"></a>

## boost::hof::detail::capture_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 176 · prototype

```
auto boost::hof::detail::capture_f::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668094"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 183 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(capture_basic,detail::capture_f<detail::pack_basic_f>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668095"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 184 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(capture_forward,detail::capture_f<detail::pack_forward_f>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668096"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/capture.hpp, строка 185 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(capture,detail::capture_f<detail::pack_f>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668097"></a>

## boost::hof::detail::combine_adaptor_base::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/combine.hpp, строка 73 · function

```
boost::hof::detail::combine_adaptor_base::BOOST_HOF_INHERIT_DEFAULT(combine_adaptor_base,base_type,F)
```

Границы Ctags · строки 73–80

```
80 Пустое тело функции.
```

<a id="sym-1668098"></a>

## boost::hof::detail::combine_adaptor_base::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/combine.hpp, строка 83 · function

```
const F & boost::hof::detail::combine_adaptor_base::base_function(Ts &&...xs) const
```

Границы Ctags · строки 83–86

```
85 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668099"></a>

## boost::hof::detail::combine_adaptor_base::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/combine.hpp, строка 88 · prototype

```
boost::hof::detail::combine_adaptor_base::BOOST_HOF_RETURNS_CLASS(combine_adaptor_base)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668100"></a>

## boost::hof::detail::combine_adaptor_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/combine.hpp, строка 105 · prototype

```
combine_result<Ts...>::type boost::hof::detail::combine_adaptor_base::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668101"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/combine.hpp, строка 122 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(combine,detail::make<combine_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668102"></a>

## boost::hof::detail::compose_kernel::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/compose.hpp, строка 97 · prototype

```
boost::hof::detail::compose_kernel::BOOST_HOF_INHERIT_CONSTRUCTOR(compose_kernel,base_type)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668103"></a>

## boost::hof::detail::compose_kernel::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/compose.hpp, строка 102 · prototype

```
boost::hof::detail::compose_kernel::BOOST_HOF_SFINAE_RESULT(const F1 &,result_of<const F2 &,id_<Ts>...>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668104"></a>

## boost::hof::compose_adaptor::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/compose.hpp, строка 120 · function

```
boost::hof::compose_adaptor::BOOST_HOF_INHERIT_DEFAULT(compose_adaptor,base_type)
```

Границы Ctags · строки 120–129

```
129 Пустое тело функции.
```

<a id="sym-1668105"></a>

## boost::hof::compose_adaptor::compose_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/compose.hpp, строка 134 · function

```
boost::hof::compose_adaptor::compose_adaptor(X && f1)
```

Границы Ctags · строки 134–137

```
137 Пустое тело функции.
```

<a id="sym-1668106"></a>

## boost::hof::compose_adaptor::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/compose.hpp, строка 145 · function

```
boost::hof::compose_adaptor::BOOST_HOF_INHERIT_DEFAULT(compose_adaptor,detail::callable_base<F>)
```

Границы Ctags · строки 145–151

```
151 Пустое тело функции.
```

<a id="sym-1668107"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/compose.hpp, строка 165 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(compose,detail::make<compose_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668108"></a>

## boost::hof::detail::construct_f::storage_holder::storage_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 111 · function

```
boost::hof::detail::construct_f::storage_holder::storage_holder(storage * x)
```

AST · строки 111–112

```
111 Инициализирует — : s(x)
112 Пустое тело функции.
```

<a id="sym-1668109"></a>

## boost::hof::detail::construct_f::storage_holder::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 114 · function

```
T & boost::hof::detail::construct_f::storage_holder::data()
```

Границы Ctags · строки 114–117

```
116 Возвращает *reinterpret_cast<T*>(s)
```

<a id="sym-1668110"></a>

## boost::hof::detail::construct_f::storage_holder::~storage_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 119 · function

```
boost::hof::detail::construct_f::storage_holder::~storage_holder()
```

AST · строки 119–122

```
121 Вызывает this->data().~T()
```

<a id="sym-1668111"></a>

## boost::hof::detail::construct_f::construct_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 125 · function

```
boost::hof::detail::construct_f::construct_f()
```

AST · строки 125–126

```
126 Пустое тело функции.
```

<a id="sym-1668112"></a>

## boost::hof::detail::construct_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 128 · function

```
T boost::hof::detail::construct_f::operator ()(Ts &&...xs) const
```

Границы Ctags · строки 128–134

```
130 Объявляет — storage buffer{};
131 Операция — new(&buffer) T(BOOST_HOF_FORWARD(Ts)(xs)...)
132 Объявляет — storage_holder h(&buffer);
133 Возвращает boost::hof::move(h.data())
```

<a id="sym-1668113"></a>

## boost::hof::detail::construct_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 137 · function

```
T boost::hof::detail::construct_f::operator ()(std::initializer_list<X> && x) const
```

Границы Ctags · строки 137–143

```
139 Объявляет — storage buffer{};
140 Операция — new(&buffer) T(static_cast<std::initializer_list<X>&&>(x))
141 Объявляет — storage_holder h(&buffer);
142 Возвращает h.data()
```

<a id="sym-1668114"></a>

## boost::hof::detail::construct_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 146 · function

```
T boost::hof::detail::construct_f::operator ()(std::initializer_list<X> & x) const
```

Границы Ctags · строки 146–152

```
148 Объявляет — storage buffer{};
149 Операция — new(&buffer) T(x)
150 Объявляет — storage_holder h(&buffer);
151 Возвращает h.data()
```

<a id="sym-1668115"></a>

## boost::hof::detail::construct_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 155 · function

```
T boost::hof::detail::construct_f::operator ()(const std::initializer_list<X> & x) const
```

Границы Ctags · строки 155–161

```
157 Объявляет — storage buffer{};
158 Операция — new(&buffer) T(x)
159 Объявляет — storage_holder h(&buffer);
160 Возвращает h.data()
```

<a id="sym-1668116"></a>

## boost::hof::detail::construct_f::construct_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 167 · function

```
boost::hof::detail::construct_f::construct_f()
```

AST · строки 167–168

```
168 Пустое тело функции.
```

<a id="sym-1668117"></a>

## boost::hof::detail::construct_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 170 · function

```
T boost::hof::detail::construct_f::operator ()(Ts &&...xs) const
```

AST · строки 170–173

```
172 Возвращает T(BOOST_HOF_FORWARD(Ts)(xs)...)
```

<a id="sym-1668118"></a>

## boost::hof::detail::construct_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 176 · function

```
T boost::hof::detail::construct_f::operator ()(std::initializer_list<X> && x) const
```

AST · строки 176–179

```
178 Возвращает T(static_cast<std::initializer_list<X>&&>(x))
```

<a id="sym-1668119"></a>

## boost::hof::detail::construct_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 182 · function

```
T boost::hof::detail::construct_f::operator ()(std::initializer_list<X> & x) const
```

Возвращает результат T с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает T(x)
```

<a id="sym-1668120"></a>

## boost::hof::detail::construct_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 188 · function

```
T boost::hof::detail::construct_f::operator ()(const std::initializer_list<X> & x) const
```

Возвращает результат T с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает T(x)
```

<a id="sym-1668121"></a>

## boost::hof::detail::construct_template_f::construct_template_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 197 · function

```
boost::hof::detail::construct_template_f::construct_template_f()
```

AST · строки 197–198

```
198 Пустое тело функции.
```

<a id="sym-1668122"></a>

## boost::hof::detail::construct_template_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 201 · function

```
Result boost::hof::detail::construct_template_f::operator ()(Ts &&...xs) const
```

Границы Ctags · строки 201–204

```
203 Возвращает construct_f<Result>()(BOOST_HOF_FORWARD(Ts)(xs)...)
```

<a id="sym-1668123"></a>

## boost::hof::detail::construct_meta_f::construct_meta_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 210 · function

```
boost::hof::detail::construct_meta_f::construct_meta_f()
```

AST · строки 210–211

```
211 Пустое тело функции.
```

<a id="sym-1668124"></a>

## boost::hof::detail::construct_meta_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 222 · function

```
Result boost::hof::detail::construct_meta_f::operator ()(Ts &&...xs) const
```

Границы Ctags · строки 222–225

```
224 Возвращает construct_f<Result>()(BOOST_HOF_FORWARD(Ts)(xs)...)
```

<a id="sym-1668125"></a>

## boost::hof::detail::construct_meta_template_f::construct_meta_template_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 231 · function

```
boost::hof::detail::construct_meta_template_f::construct_meta_template_f()
```

AST · строки 231–232

```
232 Пустое тело функции.
```

<a id="sym-1668126"></a>

## boost::hof::detail::construct_meta_template_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 237 · function

```
Result boost::hof::detail::construct_meta_template_f::operator ()(Ts &&...xs) const
```

Границы Ctags · строки 237–240

```
239 Возвращает construct_f<Result>()(BOOST_HOF_FORWARD(Ts)(xs)...)
```

<a id="sym-1668127"></a>

## boost::hof::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 253 · function

```
detail::construct_f<T> boost::hof::construct()
```

AST · строки 253–256

```
255 Возвращает {}
```

<a id="sym-1668128"></a>

## boost::hof::construct_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 259 · function

```
detail::construct_f<T> boost::hof::construct_forward()
```

AST · строки 259–262

```
261 Возвращает {}
```

<a id="sym-1668129"></a>

## boost::hof::construct_basic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 265 · function

```
detail::construct_f<T> boost::hof::construct_basic()
```

AST · строки 265–268

```
267 Возвращает {}
```

<a id="sym-1668130"></a>

## boost::hof::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 271 · function

```
detail::construct_template_f<Template,detail::decay_mf> boost::hof::construct()
```

AST · строки 271–274

```
273 Возвращает {}
```

<a id="sym-1668131"></a>

## boost::hof::construct_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 277 · function

```
detail::construct_template_f<Template,detail::construct_id> boost::hof::construct_forward()
```

AST · строки 277–280

```
279 Возвращает {}
```

<a id="sym-1668132"></a>

## boost::hof::construct_basic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 283 · function

```
detail::construct_template_f<Template,detail::remove_rvalue_reference> boost::hof::construct_basic()
```

AST · строки 283–286

```
285 Возвращает {}
```

<a id="sym-1668133"></a>

## boost::hof::construct_meta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 289 · function

```
detail::construct_meta_f<T> boost::hof::construct_meta()
```

AST · строки 289–292

```
291 Возвращает {}
```

<a id="sym-1668134"></a>

## boost::hof::construct_meta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/construct.hpp, строка 295 · function

```
detail::construct_meta_template_f<Template> boost::hof::construct_meta()
```

AST · строки 295–298

```
297 Возвращает {}
```

<a id="sym-1668135"></a>

## boost::hof::detail::decay_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decay.hpp, строка 56 · function

```
Result boost::hof::detail::decay_f::operator ()(T && x) const
```

Границы Ctags · строки 56–59

```
58 Возвращает BOOST_HOF_FORWARD(T)(x)
```

<a id="sym-1668136"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decay.hpp, строка 64 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(decay,detail::decay_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668137"></a>

## boost::hof::detail::decorator_invoke::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 102 · function

```
boost::hof::detail::decorator_invoke::BOOST_HOF_INHERIT_CONSTRUCTOR(decorator_invoke,base)
```

Возвращает результат this->first с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 102–108

```
107 Возвращает this->first(xs...)
```

<a id="sym-1668138"></a>

## boost::hof::detail::decorator_invoke::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 111 · function

```
const F & boost::hof::detail::decorator_invoke::base_function(Ts &&...xs) const
```

Возвращает результат this->second с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–114

```
113 Возвращает this->second(xs...)
```

<a id="sym-1668139"></a>

## boost::hof::detail::decorator_invoke::get_decorator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 117 · function

```
const D & boost::hof::detail::decorator_invoke::get_decorator(Ts &&...xs) const
```

Границы Ctags · строки 117–120

```
119 Возвращает this->get_pair(xs...).first(xs...)
```

<a id="sym-1668140"></a>

## boost::hof::detail::decorator_invoke::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 123 · function

```
const T & boost::hof::detail::decorator_invoke::get_data(Ts &&...xs) const
```

Границы Ctags · строки 123–126

```
125 Возвращает this->get_pair(xs...).second(xs...)
```

<a id="sym-1668141"></a>

## boost::hof::detail::decorator_invoke::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 128 · prototype

```
boost::hof::detail::decorator_invoke::BOOST_HOF_RETURNS_CLASS(decorator_invoke)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668142"></a>

## boost::hof::detail::decorator_invoke::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 147 · prototype

```
boost::hof::detail::decorator_invoke::BOOST_HOF_SFINAE_RESULT(const D &,id_<const T &>,id_<const F &>,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668143"></a>

## boost::hof::detail::decoration::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 163 · function

```
boost::hof::detail::decoration::BOOST_HOF_INHERIT_CONSTRUCTOR(decoration,base)
```

Возвращает результат this->first с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163–169

```
168 Возвращает this->first(xs...)
```

<a id="sym-1668144"></a>

## boost::hof::detail::decoration::get_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 172 · function

```
const T & boost::hof::detail::decoration::get_data(Ts &&...xs) const
```

Возвращает результат this->second с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 172–175

```
174 Возвращает this->second(xs...)
```

<a id="sym-1668145"></a>

## boost::hof::detail::decoration::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 178 · function

```
decorator_invoke<D,T,detail::callable_base<F>> boost::hof::detail::decoration::operator ()(F f) const
```

Границы Ctags · строки 178–184

```
181 Возвращает decorator_invoke<D, T, detail::callable_base<F>>( *this, static_cast<detail::callable_base<F>&&>(f) )
```

<a id="sym-1668146"></a>

## boost::hof::decorate_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 194 · function

```
boost::hof::decorate_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(decorate_adaptor,detail::callable_base<F>)
```

Границы Ctags · строки 194–200

```
199 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668147"></a>

## boost::hof::decorate_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 205 · function

```
detail::decoration<base,T> boost::hof::decorate_adaptor::operator ()(T x) const
```

Границы Ctags · строки 205–209

```
208 Возвращает detail::decoration<base, T>(this->base_function(x), static_cast<T&&>(x))
```

<a id="sym-1668148"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/decorate.hpp, строка 213 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(decorate,detail::make<decorate_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668149"></a>

## boost::hof::detail::and_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/and.hpp, строка 17 · function

```
bool boost::hof::detail::and_c()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–20

```
19 Возвращает true
```

<a id="sym-1668150"></a>

## boost::hof::detail::and_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/and.hpp, строка 23 · function

```
bool boost::hof::detail::and_c(bool b,Ts...bs)
```

AST · строки 23–26

```
25 Возвращает b && and_c(bs...)
```

<a id="sym-1668151"></a>

## boost::hof::detail::BOOST_HOF_USING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/and.hpp, строка 47 · prototype

```
boost::hof::detail::BOOST_HOF_USING(and_,std::is_same<bool_seq<Ts::value...>,bool_seq<(Ts::value,true)...>>)
```

[Одноимённые определения макроса](macros.md#macro-93)

<a id="sym-1668152"></a>

## boost::hof::detail::non_class_function::BOOST_HOF_DELEGATE_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/callable_base.hpp, строка 29 · prototype

```
boost::hof::detail::non_class_function::BOOST_HOF_DELEGATE_CONSTRUCTOR(non_class_function,F,f)
```

[Одноимённые определения макроса](macros.md#macro-86)

<a id="sym-1668153"></a>

## boost::hof::detail::dont_care::dont_care

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/can_be_called.hpp, строка 21 · prototype

```
boost::hof::detail::dont_care::dont_care(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668154"></a>

## boost::hof::detail::is_callable_wrapper_fallback::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/can_be_called.hpp, строка 40 · prototype

```
decltype(std::declval<F> ()(std::declval<Ts> ()...)) boost::hof::detail::is_callable_wrapper_fallback::operator ()(Ts &&...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668155"></a>

## boost::hof::detail::is_callable_wrapper::is_callable_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/can_be_called.hpp, строка 52 · prototype

```
boost::hof::detail::is_callable_wrapper::is_callable_wrapper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1668156"></a>

## boost::hof::detail::is_callable_wrapper::operator pointer_to_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/can_be_called.hpp, строка 54 · prototype

```
boost::hof::detail::is_callable_wrapper::operator pointer_to_function() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668157"></a>

## boost::hof::detail::compressed_pair::compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/compressed_pair.hpp, строка 93 · function

```
boost::hof::detail::compressed_pair::compressed_pair(X && x,Y && y)
```

AST · строки 93–96

```
95 Инициализирует — : first_base(BOOST_HOF_FORWARD(X)(x)), second_base(BOOST_HOF_FORWARD(Y)(y))
96 Пустое тело функции.
```

<a id="sym-1668158"></a>

## boost::hof::detail::compressed_pair::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/compressed_pair.hpp, строка 98 · function

```
boost::hof::detail::compressed_pair::BOOST_HOF_INHERIT_DEFAULT(compressed_pair,first_base,second_base)
```

Границы Ctags · строки 98–104

```
103 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668159"></a>

## boost::hof::detail::compressed_pair::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/compressed_pair.hpp, строка 107 · function

```
const First & boost::hof::detail::compressed_pair::first(Xs &&...xs) const
```

Границы Ctags · строки 107–110

```
109 Возвращает boost::hof::alias_value(this->get_alias_base<first_base>(xs...), xs...)
```

<a id="sym-1668160"></a>

## boost::hof::detail::compressed_pair::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/compressed_pair.hpp, строка 113 · function

```
const Second & boost::hof::detail::compressed_pair::second(Xs &&...xs) const
```

Границы Ctags · строки 113–116

```
115 Возвращает boost::hof::alias_value(this->get_alias_base<second_base>(xs...), xs...)
```

<a id="sym-1668161"></a>

## boost::hof::detail::make_compressed_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/compressed_pair.hpp, строка 121 · function

```
compressed_pair<T,U> boost::hof::detail::make_compressed_pair(T x,U y)
```

AST · строки 121–125

```
124 Возвращает {static_cast<T&&>(x), static_cast<U&&>(y)}
```

<a id="sym-1668162"></a>

## boost::hof::detail::constexpr_deduce::constexpr_deduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/constexpr_deduce.hpp, строка 32 · function

```
boost::hof::detail::constexpr_deduce::constexpr_deduce()
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-1668163"></a>

## boost::hof::detail::constexpr_deduce::operator F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/constexpr_deduce.hpp, строка 35 · function

```
boost::hof::detail::constexpr_deduce::operator F() const
```

Возвращает результат F без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35–38

```
37 Возвращает F()
```

<a id="sym-1668164"></a>

## boost::hof::detail::constexpr_deduce_unique::constexpr_deduce_unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/constexpr_deduce.hpp, строка 44 · function

```
boost::hof::detail::constexpr_deduce_unique::constexpr_deduce_unique()
```

AST · строки 44–45

```
45 Пустое тело функции.
```

<a id="sym-1668165"></a>

## boost::hof::detail::constexpr_deduce_unique::operator const F&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/constexpr_deduce.hpp, строка 48 · function

```
boost::hof::detail::constexpr_deduce_unique::operator const F&() const
```

Границы Ctags · строки 48–52

```
50 Операция — static_assert(BOOST_HOF_IS_EMPTY(F), "Function or lambda expression must be empty");
51 Возвращает BOOST_HOF_CONST_FOLD(reinterpret_cast<const F&>(static_const_var<T>()))
```

<a id="sym-1668166"></a>

## boost::hof::detail::constexpr_deduce_unique::operator F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/constexpr_deduce.hpp, строка 55 · function

```
boost::hof::detail::constexpr_deduce_unique::operator F() const
```

Возвращает результат F без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–59

```
58 Возвращает F()
```

<a id="sym-1668167"></a>

## boost::hof::detail::is_nothrow_default_constructible_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/delegate.hpp, строка 85 · function

```
bool boost::hof::detail::is_nothrow_default_constructible_c()
```

AST · строки 85–88

```
87 Возвращает BOOST_HOF_AND_UNPACK(BOOST_HOF_IS_NOTHROW_CONSTRUCTIBLE(Xs))
```

<a id="sym-1668168"></a>

## boost::hof::detail::is_default_constructible_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/delegate.hpp, строка 91 · function

```
bool boost::hof::detail::is_default_constructible_c()
```

AST · строки 91–94

```
93 Возвращает BOOST_HOF_AND_UNPACK(BOOST_HOF_IS_DEFAULT_CONSTRUCTIBLE(Xs))
```

<a id="sym-1668169"></a>

## boost::hof::detail::BOOST_HOF_USING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/delegate.hpp, строка 97 · prototype

```
boost::hof::detail::BOOST_HOF_USING(is_default_constructible,std::integral_constant<bool,is_default_constructible_c<Xs...> ()>)
```

[Одноимённые определения макроса](macros.md#macro-93)

<a id="sym-1668170"></a>

## boost::hof::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/forward.hpp, строка 18 · function

```
T && boost::hof::forward(typename std::remove_reference<T>::type & t)
```

Границы Ctags · строки 18–19

```
19 Возвращает static_cast<T&&>(t)
```

<a id="sym-1668171"></a>

## boost::hof::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/forward.hpp, строка 23 · function

```
T && boost::hof::forward(typename std::remove_reference<T>::type && t)
```

Границы Ctags · строки 23–27

```
25 Операция — static_assert(!std::is_lvalue_reference<T>::value, "T must not be an lvalue reference type");
26 Возвращает static_cast<T&&>(t)
```

<a id="sym-1668172"></a>

## boost::hof::detail::make::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/make.hpp, строка 20 · function

```
boost::hof::detail::make::make()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-1668173"></a>

## boost::hof::detail::make::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/make.hpp, строка 23 · function

```
Result boost::hof::detail::make::operator ()(Fs...fs) const
```

Границы Ctags · строки 23–26

```
25 Возвращает Result(static_cast<Fs&&>(fs)...)
```

<a id="sym-1668174"></a>

## boost::hof::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/move.hpp, строка 17 · function

```
std::remove_reference<T>::type && boost::hof::move(T && x)
```

AST · строки 17–20

```
19 Возвращает static_cast<typename std::remove_reference<T>::type&&>(x)
```

<a id="sym-1668175"></a>

## boost::hof::detail::static_const_var_factory::static_const_var_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/static_const_var.hpp, строка 26 · function

```
boost::hof::detail::static_const_var_factory::static_const_var_factory()
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-1668176"></a>

## boost::hof::detail::static_const_var_factory::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/static_const_var.hpp, строка 30 · function

```
const T & boost::hof::detail::static_const_var_factory::operator =(const T &) const
```

Границы Ctags · строки 30–34

```
32 Операция — static_assert(BOOST_HOF_IS_DEFAULT_CONSTRUCTIBLE(T), "Static const variable must be default constructible");
33 Возвращает static_const_storage<T>::value
```

<a id="sym-1668177"></a>

## boost::hof::static_const_var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/static_const_var.hpp, строка 39 · function

```
const T & boost::hof::static_const_var()
```

Границы Ctags · строки 39–42

```
41 Возвращает detail::static_const_storage<T>::value
```

<a id="sym-1668178"></a>

## boost::hof::detail::make_tuple_gens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/unpack_tuple.hpp, строка 24 · function

```
gens<std::tuple_size<Sequence>::value>::type boost::hof::detail::make_tuple_gens(const Sequence &)
```

AST · строки 24–27

```
26 Возвращает {}
```

<a id="sym-1668179"></a>

## boost::hof::detail::tuple_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/unpack_tuple.hpp, строка 52 · function

```
R boost::hof::detail::tuple_get(Tuple && t)
```

AST · строки 52–55

```
54 Возвращает (R&&)(std::get<I>(boost::hof::forward<Tuple>(t)))
```

<a id="sym-1668180"></a>

## boost::hof::detail::unpack_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/unpack_tuple.hpp, строка 63 · prototype

```
auto boost::hof::detail::unpack_tuple(F && f,T && t,seq<N...>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668181"></a>

## boost::hof::detail::unpack_tuple_apply::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/detail/unpack_tuple.hpp, строка 73 · prototype

```
auto boost::hof::detail::unpack_tuple_apply::apply(F && f,S && t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668182"></a>

## boost::hof::detail::simple_eval::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/eval.hpp, строка 67 · prototype

```
boost::hof::detail::simple_eval::BOOST_HOF_SFINAE_RESULT(F)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668183"></a>

## boost::hof::detail::id_eval::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/eval.hpp, строка 75 · prototype

```
boost::hof::detail::id_eval::BOOST_HOF_SFINAE_RESULT(F,id_<decltype(boost::hof::identity) >)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668184"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/eval.hpp, строка 82 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(eval,boost::hof::first_of_adaptor<detail::simple_eval,detail::id_eval>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668185"></a>

## boost::hof::detail::basic_first_of_adaptor::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 100 · function

```
boost::hof::detail::basic_first_of_adaptor::BOOST_HOF_INHERIT_DEFAULT(basic_first_of_adaptor,F1,F2)
```

Границы Ctags · строки 100–108

```
108 Пустое тело функции.
```

<a id="sym-1668186"></a>

## boost::hof::detail::basic_first_of_adaptor::basic_first_of_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 115 · function

```
boost::hof::detail::basic_first_of_adaptor::basic_first_of_adaptor(X && x)
```

Границы Ctags · строки 115–118

```
118 Пустое тело функции.
```

<a id="sym-1668187"></a>

## boost::hof::detail::basic_first_of_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 130 · prototype

```
boost::hof::detail::basic_first_of_adaptor::BOOST_HOF_RETURNS_CLASS(basic_first_of_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668188"></a>

## boost::hof::detail::basic_first_of_adaptor::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 133 · prototype

```
boost::hof::detail::basic_first_of_adaptor::BOOST_HOF_SFINAE_RESULT(typename select<Ts...>::type,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668189"></a>

## boost::hof::detail::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 142 · function

```
const F1 & boost::hof::detail::which(std::true_type,const F1 & f1,const F2 &)
```

Границы Ctags · строки 142–145

```
144 Возвращает f1
```

<a id="sym-1668190"></a>

## boost::hof::detail::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 148 · function

```
const F2 & boost::hof::detail::which(std::false_type,const F1 &,const F2 & f2)
```

Границы Ctags · строки 148–151

```
150 Возвращает f2
```

<a id="sym-1668191"></a>

## boost::hof::detail::conditional_kernel::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 169 · prototype

```
boost::hof::detail::conditional_kernel::BOOST_HOF_RETURNS_CLASS(conditional_kernel)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668192"></a>

## boost::hof::detail::conditional_kernel::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 172 · prototype

```
boost::hof::detail::conditional_kernel::BOOST_HOF_SFINAE_RESULT(typename select<Ts...>::type,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668193"></a>

## boost::hof::first_of_adaptor::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 194 · function

```
boost::hof::first_of_adaptor::BOOST_HOF_INHERIT_DEFAULT(first_of_adaptor,base)
```

Границы Ctags · строки 194–202

```
202 Пустое тело функции.
```

<a id="sym-1668194"></a>

## boost::hof::first_of_adaptor::first_of_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 206 · function

```
boost::hof::first_of_adaptor::first_of_adaptor(X && f1)
```

Границы Ctags · строки 206–209

```
209 Пустое тело функции.
```

<a id="sym-1668195"></a>

## boost::hof::first_of_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 220 · prototype

```
boost::hof::first_of_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(first_of_adaptor,F)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668196"></a>

## boost::hof::first_of_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 233 · prototype

```
boost::hof::first_of_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(first_of_adaptor,base)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668197"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/first_of.hpp, строка 240 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(first_of,detail::make<first_of_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668198"></a>

## boost::hof::detail::make_indirect_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 97 · function

```
indirect_adaptor<const F * > boost::hof::detail::make_indirect_ref(const F & f)
```

AST · строки 97–100

```
99 Возвращает indirect_adaptor<const F*>(&f)
```

<a id="sym-1668199"></a>

## boost::hof::detail::make_indirect_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 103 · function

```
indirect_adaptor<const F * > boost::hof::detail::make_indirect_ref(const indirect_adaptor<F * > & f)
```

AST · строки 103–106

```
105 Возвращает f
```

<a id="sym-1668200"></a>

## boost::hof::detail::fix_adaptor_base::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 134 · prototype

```
boost::hof::detail::fix_adaptor_base::BOOST_HOF_INHERIT_CONSTRUCTOR(fix_adaptor_base,F)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668201"></a>

## boost::hof::detail::fix_adaptor_base::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 141 · function

```
const F & boost::hof::detail::fix_adaptor_base::base_function(Ts &&...xs) const
```

Границы Ctags · строки 141–144

```
143 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668202"></a>

## boost::hof::detail::fix_adaptor_base::derived_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 147 · function

```
derived boost::hof::detail::fix_adaptor_base::derived_function(Ts &&...xs) const
```

AST · строки 147–150

```
149 Возвращает derived(boost::hof::detail::make_indirect_ref(this->base_function(xs...)))
```

<a id="sym-1668203"></a>

## boost::hof::detail::fix_adaptor_base::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 169 · prototype

```
boost::hof::detail::fix_adaptor_base::BOOST_HOF_RETURNS_CLASS(fix_adaptor_base)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668204"></a>

## boost::hof::detail::fix_adaptor_base::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 172 · prototype

```
boost::hof::detail::fix_adaptor_base::BOOST_HOF_SFINAE_RESULT(const F &,id_<derived>,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668205"></a>

## boost::hof::detail::fix_adaptor_base::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 186 · prototype

```
boost::hof::detail::fix_adaptor_base::BOOST_HOF_INHERIT_CONSTRUCTOR(fix_adaptor_base,F)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668206"></a>

## boost::hof::detail::fix_adaptor_base::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 189 · function

```
const F & boost::hof::detail::fix_adaptor_base::base_function(Ts &&...) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 189–192

```
191 Возвращает *this
```

<a id="sym-1668207"></a>

## boost::hof::detail::fix_adaptor_base::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 211 · prototype

```
boost::hof::detail::fix_adaptor_base::BOOST_HOF_RETURNS_CLASS(fix_adaptor_base)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668208"></a>

## boost::hof::detail::fix_adaptor_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 215 · function

```
Result::apply::type boost::hof::detail::fix_adaptor_base::operator ()(Ts &&...xs) const
```

AST · строки 215–218

```
217 Возвращает this->base_function(xs...)(*this, BOOST_HOF_FORWARD(Ts)(xs)...)
```

<a id="sym-1668209"></a>

## boost::hof::fix_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 227 · prototype

```
boost::hof::fix_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(fix_adaptor,base)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668210"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fix.hpp, строка 238 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(fix,detail::make<fix_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668211"></a>

## boost::hof::flip_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/flip.hpp, строка 68 · prototype

```
boost::hof::flip_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(flip_adaptor,detail::callable_base<F>)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668212"></a>

## boost::hof::flip_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/flip.hpp, строка 71 · function

```
const detail::callable_base<F> & boost::hof::flip_adaptor::base_function(Ts &&...xs) const
```

Границы Ctags · строки 71–74

```
73 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668213"></a>

## boost::hof::flip_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/flip.hpp, строка 92 · prototype

```
boost::hof::flip_adaptor::BOOST_HOF_RETURNS_CLASS(flip_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668214"></a>

## boost::hof::flip_adaptor::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/flip.hpp, строка 95 · prototype

```
boost::hof::flip_adaptor::BOOST_HOF_SFINAE_RESULT(const detail::callable_base<F> &,id_<U>,id_<T>,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668215"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/flip.hpp, строка 103 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(flip,detail::make<flip_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668216"></a>

## boost::hof::detail::flow_kernel::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/flow.hpp, строка 96 · prototype

```
boost::hof::detail::flow_kernel::BOOST_HOF_INHERIT_CONSTRUCTOR(flow_kernel,base_type)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668217"></a>

## boost::hof::detail::flow_kernel::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/flow.hpp, строка 101 · prototype

```
boost::hof::detail::flow_kernel::BOOST_HOF_SFINAE_RESULT(const detail::callable_base<F2> &,result_of<const detail::callable_base<F1> &,id_<Ts>...>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668218"></a>

## boost::hof::flow_adaptor::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/flow.hpp, строка 118 · function

```
boost::hof::flow_adaptor::BOOST_HOF_INHERIT_DEFAULT(flow_adaptor,base_type)
```

Границы Ctags · строки 118–127

```
127 Пустое тело функции.
```

<a id="sym-1668219"></a>

## boost::hof::flow_adaptor::flow_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/flow.hpp, строка 132 · function

```
boost::hof::flow_adaptor::flow_adaptor(X && f1)
```

Границы Ctags · строки 132–135

```
135 Пустое тело функции.
```

<a id="sym-1668220"></a>

## boost::hof::flow_adaptor::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/flow.hpp, строка 142 · function

```
boost::hof::flow_adaptor::BOOST_HOF_INHERIT_DEFAULT(flow_adaptor,detail::callable_base<F>)
```

Границы Ctags · строки 142–148

```
148 Пустое тело функции.
```

<a id="sym-1668221"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/flow.hpp, строка 162 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(flow,detail::make<flow_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668222"></a>

## boost::hof::detail::v_fold::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fold.hpp, строка 91 · prototype

```
boost::hof::detail::v_fold::BOOST_HOF_RETURNS_CLASS(v_fold)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668223"></a>

## boost::hof::detail::v_fold::BOOST_HOF_SFINAE_MANUAL_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fold.hpp, строка 93 · prototype

```
boost::hof::detail::v_fold::BOOST_HOF_SFINAE_MANUAL_RESULT(const v_fold &,id_<const F &>,result_of<const F &,id_<State>,id_<T>>,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-91)

<a id="sym-1668224"></a>

## boost::hof::detail::v_fold::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fold.hpp, строка 100 · function

```
State boost::hof::detail::v_fold::operator ()(const F &,State && state) const
```

AST · строки 100–103

```
102 Возвращает BOOST_HOF_FORWARD(State)(state)
```

<a id="sym-1668225"></a>

## boost::hof::fold_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fold.hpp, строка 113 · function

```
boost::hof::fold_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(fold_adaptor,base_type)
```

Возвращает результат this->first с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 113–119

```
118 Возвращает this->first(xs...)
```

<a id="sym-1668226"></a>

## boost::hof::fold_adaptor::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fold.hpp, строка 122 · function

```
State boost::hof::fold_adaptor::get_state(Ts &&...xs) const
```

Возвращает результат this->second с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает this->second(xs...)
```

<a id="sym-1668227"></a>

## boost::hof::fold_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fold.hpp, строка 127 · prototype

```
boost::hof::fold_adaptor::BOOST_HOF_RETURNS_CLASS(fold_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668228"></a>

## boost::hof::fold_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fold.hpp, строка 146 · function

```
boost::hof::fold_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(fold_adaptor,detail::callable_base<F>)
```

Границы Ctags · строки 146–152

```
151 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668229"></a>

## boost::hof::fold_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fold.hpp, строка 154 · prototype

```
boost::hof::fold_adaptor::BOOST_HOF_RETURNS_CLASS(fold_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668230"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/fold.hpp, строка 167 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(fold,detail::make<fold_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668231"></a>

## boost::hof::detail::reveal_static_const_factory::reveal_static_const_factory

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/function.hpp, строка 70 · function

```
boost::hof::detail::reveal_static_const_factory::reveal_static_const_factory()
```

AST · строки 70–71

```
71 Пустое тело функции.
```

<a id="sym-1668232"></a>

## boost::hof::detail::reveal_static_const_factory::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/function.hpp, строка 73 · function

```
reveal_adaptor<F> boost::hof::detail::reveal_static_const_factory::operator =(const F & f) const
```

AST · строки 73–80

```
75 Ветка препроцессора — #if BOOST_HOF_HAS_INLINE_VARIABLES
76   Ветка препроцессора — #else
77     Операция — static_assert(BOOST_HOF_IS_DEFAULT_CONSTRUCTIBLE(F), "Static functions must be default constructible");
79 Возвращает reveal_adaptor<F>(f)
```

<a id="sym-1668233"></a>

## boost::hof::identity_detail::identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/identity.hpp, строка 41 · function

```
T boost::hof::identity_detail::identity_base::operator ()(T && x) const
```

AST · строки 41–45

```
44 Возвращает BOOST_HOF_FORWARD(T)(x)
```

<a id="sym-1668234"></a>

## boost::hof::identity_detail::identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/identity.hpp, строка 48 · function

```
std::initializer_list<T> & boost::hof::identity_detail::identity_base::operator ()(std::initializer_list<T> & x) const
```

Границы Ctags · строки 48–51

```
50 Возвращает x
```

<a id="sym-1668235"></a>

## boost::hof::identity_detail::identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/identity.hpp, строка 54 · function

```
const std::initializer_list<T> & boost::hof::identity_detail::identity_base::operator ()(const std::initializer_list<T> & x) const
```

Границы Ctags · строки 54–57

```
56 Возвращает x
```

<a id="sym-1668236"></a>

## boost::hof::identity_detail::identity_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/identity.hpp, строка 60 · function

```
std::initializer_list<T> boost::hof::identity_detail::identity_base::operator ()(std::initializer_list<T> && x) const
```

AST · строки 60–63

```
62 Возвращает BOOST_HOF_FORWARD(std::initializer_list<T>)(x)
```

<a id="sym-1668237"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/identity.hpp, строка 68 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(identity,identity_detail::identity_base)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668238"></a>

## boost::hof::detail::if_adaptor::if_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/if.hpp, строка 100 · function

```
boost::hof::detail::if_adaptor::if_adaptor(Ts &&...)
```

AST · строки 100–101

```
101 Пустое тело функции.
```

<a id="sym-1668239"></a>

## boost::hof::detail::make_if_f::make_if_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/if.hpp, строка 107 · function

```
boost::hof::detail::make_if_f::make_if_f()
```

AST · строки 107–108

```
108 Пустое тело функции.
```

<a id="sym-1668240"></a>

## boost::hof::detail::make_if_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/if.hpp, строка 110 · function

```
if_adaptor<Cond,F> boost::hof::detail::make_if_f::operator ()(F f) const
```

Границы Ctags · строки 110–113

```
112 Возвращает if_adaptor<Cond, F>(static_cast<F&&>(f))
```

<a id="sym-1668241"></a>

## boost::hof::detail::if_f::if_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/if.hpp, строка 118 · function

```
boost::hof::detail::if_f::if_f()
```

AST · строки 118–119

```
119 Пустое тело функции.
```

<a id="sym-1668242"></a>

## boost::hof::detail::if_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/if.hpp, строка 121 · function

```
make_if_f<B> boost::hof::detail::if_f::operator ()(Cond) const
```

AST · строки 121–124

```
123 Возвращает {}
```

<a id="sym-1668243"></a>

## boost::hof::if_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/if.hpp, строка 133 · function

```
detail::if_adaptor<B,F> boost::hof::if_c(F f)
```

Границы Ctags · строки 133–136

```
135 Возвращает detail::if_adaptor<B, F>(static_cast<F&&>(f))
```

<a id="sym-1668244"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/if.hpp, строка 139 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(if_,detail::if_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668245"></a>

## boost::hof::implicit::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/implicit.hpp, строка 115 · function

```
boost::hof::implicit::invoker::invoker(Pack pp)
```

Границы Ctags · строки 115–117

```
117 Пустое тело функции.
```

<a id="sym-1668246"></a>

## boost::hof::implicit::invoker::operator X

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/implicit.hpp, строка 120 · function

```
boost::hof::implicit::invoker::operator X() const
```

Границы Ctags · строки 120–123

```
122 Возвращает p(F<X>())
```

<a id="sym-1668247"></a>

## boost::hof::implicit::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/implicit.hpp, строка 126 · prototype

```
boost::hof::implicit::invoker::invoker(const invoker &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1668248"></a>

## boost::hof::implicit::invoker::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/implicit.hpp, строка 127 · prototype

```
invoker & boost::hof::implicit::invoker::operator =(const invoker &)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1668249"></a>

## boost::hof::implicit::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/implicit.hpp, строка 131 · prototype

```
boost::hof::implicit::invoker::invoker(invoker &&)
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1668250"></a>

## boost::hof::implicit::make_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/implicit.hpp, строка 138 · function

```
invoker<Pack> boost::hof::implicit::make_invoker::operator ()(Pack p) const
```

Границы Ctags · строки 138–141

```
140 Возвращает invoker<Pack>(boost::hof::move(p))
```

<a id="sym-1668251"></a>

## boost::hof::implicit::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/implicit.hpp, строка 146 · prototype

```
auto boost::hof::implicit::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668252"></a>

## boost::hof::indirect_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/indirect.hpp, строка 75 · prototype

```
boost::hof::indirect_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(indirect_adaptor,F)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668253"></a>

## boost::hof::indirect_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/indirect.hpp, строка 78 · function

```
const F & boost::hof::indirect_adaptor::base_function(Ts &&...xs) const
```

Границы Ctags · строки 78–81

```
80 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668254"></a>

## boost::hof::indirect_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/indirect.hpp, строка 87 · prototype

```
boost::hof::indirect_adaptor::BOOST_HOF_RETURNS_CLASS(indirect_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668255"></a>

## boost::hof::indirect_adaptor::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/indirect.hpp, строка 90 · prototype

```
boost::hof::indirect_adaptor::BOOST_HOF_SFINAE_RESULT(decltype(* std::declval<F> ()) ,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668256"></a>

## boost::hof::indirect_adaptor::indirect_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/indirect.hpp, строка 102 · function

```
boost::hof::indirect_adaptor::indirect_adaptor()
```

AST · строки 102–103

```
103 Пустое тело функции.
```

<a id="sym-1668257"></a>

## boost::hof::indirect_adaptor::indirect_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/indirect.hpp, строка 105 · function

```
boost::hof::indirect_adaptor::indirect_adaptor(F * x)
```

AST · строки 105–107

```
106 Инициализирует — : f(x)
107 Пустое тело функции.
```

<a id="sym-1668258"></a>

## boost::hof::indirect_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/indirect.hpp, строка 110 · function

```
F & boost::hof::indirect_adaptor::base_function(Ts &&...) const
```

Границы Ctags · строки 110–113

```
112 Возвращает *f
```

<a id="sym-1668259"></a>

## boost::hof::indirect_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/indirect.hpp, строка 119 · prototype

```
boost::hof::indirect_adaptor::BOOST_HOF_RETURNS_CLASS(indirect_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668260"></a>

## boost::hof::indirect_adaptor::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/indirect.hpp, строка 122 · prototype

```
boost::hof::indirect_adaptor::BOOST_HOF_SFINAE_RESULT(F,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668261"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/indirect.hpp, строка 129 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(indirect,detail::make<indirect_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668262"></a>

## boost::hof::detail::postfix_adaptor::postfix_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 98 · function

```
boost::hof::detail::postfix_adaptor::postfix_adaptor(X && xp,XF && fp)
```

Границы Ctags · строки 98–101

```
101 Пустое тело функции.
```

<a id="sym-1668263"></a>

## boost::hof::detail::postfix_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 104 · function

```
const F & boost::hof::detail::postfix_adaptor::base_function(Ts &&...xs) const
```

Границы Ctags · строки 104–107

```
106 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668264"></a>

## boost::hof::detail::postfix_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 109 · prototype

```
boost::hof::detail::postfix_adaptor::BOOST_HOF_RETURNS_CLASS(postfix_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668265"></a>

## boost::hof::detail::postfix_adaptor::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 112 · prototype

```
boost::hof::detail::postfix_adaptor::BOOST_HOF_SFINAE_RESULT(const F &,id_<T &&>,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668266"></a>

## boost::hof::detail::postfix_adaptor::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 119 · prototype

```
boost::hof::detail::postfix_adaptor::BOOST_HOF_SFINAE_RESULT(const F &,id_<T &&>,id_<A>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668267"></a>

## boost::hof::detail::make_postfix_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 127 · function

```
postfix_adaptor<T,F> boost::hof::detail::make_postfix_adaptor(T && x,F f)
```

Границы Ctags · строки 127–131

```
130 Возвращает postfix_adaptor<T, F>(BOOST_HOF_FORWARD(T)(x), static_cast<F&&>(f))
```

<a id="sym-1668268"></a>

## boost::hof::infix_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 138 · prototype

```
boost::hof::infix_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(infix_adaptor,detail::callable_base<F>)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668269"></a>

## boost::hof::infix_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 141 · function

```
const detail::callable_base<F> & boost::hof::infix_adaptor::base_function(Ts &&...xs) const
```

Границы Ctags · строки 141–144

```
143 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668270"></a>

## boost::hof::infix_adaptor::infix_base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 147 · function

```
const detail::callable_base<F> & boost::hof::infix_adaptor::infix_base_function(Ts &&...xs) const
```

Границы Ctags · строки 147–150

```
149 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668271"></a>

## boost::hof::infix_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 152 · prototype

```
boost::hof::infix_adaptor::BOOST_HOF_RETURNS_CLASS(infix_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668272"></a>

## boost::hof::infix_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 155 · prototype

```
auto boost::hof::infix_adaptor::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668273"></a>

## boost::hof::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 162 · prototype

```
auto boost::hof::operator <(T && x,const infix_adaptor<F> & i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668274"></a>

## boost::hof::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 174 · prototype

```
auto boost::hof::detail::operator <(T && x,const boost::hof::detail::static_function_wrapper<F> & f)
```

Комментарий исходника

```
Operators for static_function_wrapper adaptor
```

<a id="sym-1668275"></a>

## boost::hof::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 184 · prototype

```
auto boost::hof::detail::operator <(T && x,const boost::hof::detail::static_default_function<F> &)
```

Комментарий исходника

```
Operators for static_default_function adaptor
```

<a id="sym-1668276"></a>

## boost::hof::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 191 · prototype

```
auto boost::hof::operator <(T && x,const boost::hof::reveal_adaptor<F> & f)
```

Комментарий исходника

```
This overload is needed for gcc
```

<a id="sym-1668277"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/infix.hpp, строка 196 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(infix,detail::make<infix_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668278"></a>

## boost::hof::detail::unpack_impl_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/is_unpackable.hpp, строка 47 · prototype

```
auto boost::hof::detail::unpack_impl_f::operator ()(F && f,Sequence && s) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668279"></a>

## boost::hof::detail::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/is_unpackable.hpp, строка 54 · prototype

```
boost::hof::detail::BOOST_HOF_DECLARE_STATIC_VAR(unpack_impl,unpack_impl_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668280"></a>

## boost::hof::detail::static_function_wrapper::static_function_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lambda.hpp, строка 97 · function

```
boost::hof::detail::static_function_wrapper::static_function_wrapper()
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-1668281"></a>

## boost::hof::detail::static_function_wrapper::BOOST_HOF_IS_EMPTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lambda.hpp, строка 100 · prototype

```
static_assert (,"Function or lambda expression must be empty") boost::hof::detail::static_function_wrapper::BOOST_HOF_IS_EMPTY(F)
```

[Одноимённые определения макроса](macros.md#macro-89)

<a id="sym-1668282"></a>

## boost::hof::detail::static_function_wrapper::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lambda.hpp, строка 107 · function

```
const F & boost::hof::detail::static_function_wrapper::base_function(Ts &&...) const
```

Границы Ctags · строки 107–110

```
109 Возвращает reinterpret_cast<const F&>(*this)
```

<a id="sym-1668283"></a>

## boost::hof::detail::static_function_wrapper::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lambda.hpp, строка 112 · prototype

```
boost::hof::detail::static_function_wrapper::BOOST_HOF_RETURNS_CLASS(static_function_wrapper)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668284"></a>

## boost::hof::detail::static_function_wrapper::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lambda.hpp, строка 115 · prototype

```
boost::hof::detail::static_function_wrapper::BOOST_HOF_SFINAE_RESULT(const F &,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668285"></a>

## boost::hof::detail::static_function_wrapper_factor::static_function_wrapper_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lambda.hpp, строка 124 · function

```
boost::hof::detail::static_function_wrapper_factor::static_function_wrapper_factor()
```

AST · строки 124–125

```
125 Пустое тело функции.
```

<a id="sym-1668286"></a>

## boost::hof::detail::static_function_wrapper_factor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lambda.hpp, строка 127 · function

```
static_function_wrapper<F> boost::hof::detail::static_function_wrapper_factor::operator =(const F &) const
```

AST · строки 127–131

```
130 Возвращает {}
```

<a id="sym-1668287"></a>

## boost::hof::detail::reveal_static_lambda_function_wrapper_factor::reveal_static_lambda_function_wrapper_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lambda.hpp, строка 204 · function

```
boost::hof::detail::reveal_static_lambda_function_wrapper_factor::reveal_static_lambda_function_wrapper_factor()
```

AST · строки 204–205

```
205 Пустое тело функции.
```

<a id="sym-1668288"></a>

## boost::hof::detail::reveal_static_lambda_function_wrapper_factor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lambda.hpp, строка 209 · function

```
reveal_adaptor<typename rewrite_lambda<F>::type> boost::hof::detail::reveal_static_lambda_function_wrapper_factor::operator =(const F &) const
```

AST · строки 209–212

```
211 Возвращает reveal_adaptor<typename rewrite_lambda<F>::type>()
```

<a id="sym-1668289"></a>

## boost::hof::detail::reveal_static_lambda_function_wrapper_factor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lambda.hpp, строка 215 · function

```
const reveal_adaptor<F> & boost::hof::detail::reveal_static_lambda_function_wrapper_factor::operator =(const F &) const
```

Границы Ctags · строки 215–218

```
217 Возвращает reinterpret_cast<const reveal_adaptor<F>&>(static_const_var<T>())
```

<a id="sym-1668290"></a>

## boost::hof::detail::reveal_static_lambda_function_wrapper_factor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lambda.hpp, строка 221 · function

```
reveal_adaptor<static_function_wrapper<F>> boost::hof::detail::reveal_static_lambda_function_wrapper_factor::operator =(const F &) const
```

AST · строки 221–224

```
223 Возвращает {}
```

<a id="sym-1668291"></a>

## boost::hof::detail::placeholder_transformer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 88 · function

```
detail::make_args_f<std::size_t,std::is_placeholder<T>::value> boost::hof::detail::placeholder_transformer::operator ()(const T &) const
```

AST · строки 88–91

```
90 Возвращает {}
```

<a id="sym-1668292"></a>

## boost::hof::detail::bind_transformer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 97 · function

```
const T & boost::hof::detail::bind_transformer::operator ()(const T & x) const
```

Границы Ctags · строки 97–100

```
99 Возвращает x
```

<a id="sym-1668293"></a>

## boost::hof::detail::ref_transformer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 106 · prototype

```
auto boost::hof::detail::ref_transformer::operator ()(std::reference_wrapper<T> x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668294"></a>

## boost::hof::detail::id_transformer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 113 · prototype

```
auto boost::hof::detail::id_transformer::operator ()(T && x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668295"></a>

## boost::hof::detail::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 117 · prototype

```
boost::hof::detail::BOOST_HOF_DECLARE_STATIC_VAR(pick_transformer,first_of_adaptor<placeholder_transformer,bind_transformer,ref_transformer,id_transformer>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668296"></a>

## boost::hof::detail::lazy_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 120 · prototype

```
auto boost::hof::detail::lazy_transform(T && x,const Pack & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668297"></a>

## boost::hof::detail::lazy_unpack::lazy_unpack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 131 · function

```
boost::hof::detail::lazy_unpack::lazy_unpack(const F & fp,const Pack & pp)
```

AST · строки 131–133

```
132 Инициализирует — : f(fp), p(pp)
133 Пустое тело функции.
```

<a id="sym-1668298"></a>

## boost::hof::detail::lazy_unpack::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 136 · prototype

```
auto boost::hof::detail::lazy_unpack::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668299"></a>

## boost::hof::detail::make_lazy_unpack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 143 · function

```
lazy_unpack<F,Pack> boost::hof::detail::make_lazy_unpack(const F & f,const Pack & p)
```

AST · строки 143–146

```
145 Возвращает lazy_unpack<F, Pack>(f, p)
```

<a id="sym-1668300"></a>

## boost::hof::detail::lazy_invoker::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 156 · function

```
boost::hof::detail::lazy_invoker::BOOST_HOF_INHERIT_CONSTRUCTOR(lazy_invoker,base_type)
```

Возвращает результат this->first с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 156–173

```
172 Возвращает this->first(xs...)
```

<a id="sym-1668301"></a>

## boost::hof::detail::lazy_invoker::get_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 176 · function

```
const Pack & boost::hof::detail::lazy_invoker::get_pack(Ts &&...xs) const
```

Возвращает результат this->second с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176–179

```
178 Возвращает this->second(xs...)
```

<a id="sym-1668302"></a>

## boost::hof::detail::lazy_invoker::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 181 · prototype

```
boost::hof::detail::lazy_invoker::BOOST_HOF_RETURNS_CLASS(lazy_invoker)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668303"></a>

## boost::hof::detail::lazy_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 184 · prototype

```
auto boost::hof::detail::lazy_invoker::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668304"></a>

## boost::hof::detail::make_lazy_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 196 · function

```
lazy_invoker<F,Pack> boost::hof::detail::make_lazy_invoker(F f,Pack pack)
```

Границы Ctags · строки 196–200

```
199 Возвращает lazy_invoker<F, Pack>(static_cast<F&&>(f), static_cast<Pack&&>(pack))
```

<a id="sym-1668305"></a>

## boost::hof::detail::lazy_nullary_invoker::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 205 · prototype

```
boost::hof::detail::lazy_nullary_invoker::BOOST_HOF_INHERIT_CONSTRUCTOR(lazy_nullary_invoker,F)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668306"></a>

## boost::hof::detail::lazy_nullary_invoker::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 208 · function

```
const F & boost::hof::detail::lazy_nullary_invoker::base_function(Ts &&...xs) const
```

Границы Ctags · строки 208–211

```
210 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668307"></a>

## boost::hof::detail::lazy_nullary_invoker::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 213 · prototype

```
boost::hof::detail::lazy_nullary_invoker::BOOST_HOF_RETURNS_CLASS(lazy_nullary_invoker)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668308"></a>

## boost::hof::detail::lazy_nullary_invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 216 · prototype

```
auto boost::hof::detail::lazy_nullary_invoker::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668309"></a>

## boost::hof::detail::make_lazy_nullary_invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 223 · function

```
lazy_nullary_invoker<F> boost::hof::detail::make_lazy_nullary_invoker(F f)
```

Границы Ctags · строки 223–227

```
226 Возвращает lazy_nullary_invoker<F>(static_cast<F&&>(f))
```

<a id="sym-1668310"></a>

## boost::hof::lazy_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 234 · prototype

```
boost::hof::lazy_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(lazy_adaptor,detail::callable_base<F>)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668311"></a>

## boost::hof::lazy_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 237 · function

```
const detail::callable_base<F> & boost::hof::lazy_adaptor::base_function(Ts &&...xs) const
```

Границы Ctags · строки 237–240

```
239 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668312"></a>

## boost::hof::lazy_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 242 · prototype

```
boost::hof::lazy_adaptor::BOOST_HOF_RETURNS_CLASS(lazy_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668313"></a>

## boost::hof::lazy_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 245 · prototype

```
auto boost::hof::lazy_adaptor::operator ()(T x,Ts...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668314"></a>

## boost::hof::lazy_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 253 · function

```
detail::lazy_nullary_invoker<F> boost::hof::lazy_adaptor::operator ()() const
```

Границы Ctags · строки 253–263

```
260 Возвращает boost::hof::detail::make_lazy_nullary_invoker((detail::callable_base<F>&&)( this->base_function(Unused()) ))
```

<a id="sym-1668315"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lazy.hpp, строка 283 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(lazy,detail::make<lazy_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668316"></a>

## boost::hof::detail::lift_noexcept::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lift.hpp, строка 68 · prototype

```
boost::hof::detail::lift_noexcept::BOOST_HOF_INHERIT_CONSTRUCTOR(lift_noexcept,F)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668317"></a>

## boost::hof::detail::lift_noexcept::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lift.hpp, строка 71 · function

```
auto boost::hof::detail::lift_noexcept::operator ()(Ts &&...xs) const
```

AST · строки 71–74

```
74 Возвращает F(*this)(BOOST_HOF_FORWARD(Ts)(xs)...)
```

<a id="sym-1668318"></a>

## boost::hof::detail::make_lift_noexcept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/lift.hpp, строка 78 · function

```
lift_noexcept<F,NoExcept> boost::hof::detail::make_lift_noexcept(F f,NoExcept)
```

AST · строки 78–81

```
80 Возвращает {f}
```

<a id="sym-1668319"></a>

## boost::hof::detail::limit_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/limit.hpp, строка 89 · function

```
boost::hof::detail::limit_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(limit_adaptor,detail::callable_base<F>)
```

Границы Ctags · строки 89–95

```
94 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668320"></a>

## boost::hof::detail::limit_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/limit.hpp, строка 97 · prototype

```
boost::hof::detail::limit_adaptor::BOOST_HOF_RETURNS_CLASS(limit_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668321"></a>

## boost::hof::detail::limit_adaptor::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/limit.hpp, строка 100 · prototype

```
boost::hof::detail::limit_adaptor::BOOST_HOF_SFINAE_RESULT(const detail::callable_base<F> &,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668322"></a>

## boost::hof::detail::make_limit_f::make_limit_f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/limit.hpp, строка 112 · function

```
boost::hof::detail::make_limit_f::make_limit_f()
```

AST · строки 112–113

```
113 Пустое тело функции.
```

<a id="sym-1668323"></a>

## boost::hof::detail::make_limit_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/limit.hpp, строка 115 · function

```
limit_adaptor<N,F> boost::hof::detail::make_limit_f::operator ()(F f) const
```

AST · строки 115–118

```
117 Возвращает limit_adaptor<N, F>(static_cast<F&&>(f))
```

<a id="sym-1668324"></a>

## boost::hof::detail::limit_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/limit.hpp, строка 124 · function

```
make_limit_f<N> boost::hof::detail::limit_f::operator ()(IntegralConstant) const
```

AST · строки 124–127

```
126 Возвращает {}
```

<a id="sym-1668325"></a>

## boost::hof::limit_c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/limit.hpp, строка 133 · function

```
detail::limit_adaptor<N,F> boost::hof::limit_c(F f)
```

AST · строки 133–136

```
135 Возвращает detail::limit_adaptor<N, F>(static_cast<F&&>(f))
```

<a id="sym-1668326"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/limit.hpp, строка 138 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(limit,detail::limit_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668327"></a>

## boost::hof::match_adaptor::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/match.hpp, строка 96 · prototype

```
boost::hof::match_adaptor::BOOST_HOF_INHERIT_DEFAULT(match_adaptor,detail::callable_base<F>,base)
```

[Одноимённые определения макроса](macros.md#macro-88)

<a id="sym-1668328"></a>

## boost::hof::match_adaptor::match_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/match.hpp, строка 99 · function

```
boost::hof::match_adaptor::match_adaptor(X && f1,Xs &&...fs)
```

AST · строки 99–101

```
100 Инициализирует — : detail::callable_base<F>(BOOST_HOF_FORWARD(X)(f1)), base(BOOST_HOF_FORWARD(Xs)(fs)...)
101 Пустое тело функции.
```

<a id="sym-1668329"></a>

## boost::hof::match_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/match.hpp, строка 114 · prototype

```
boost::hof::match_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(match_adaptor,detail::callable_base<F>)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668330"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/match.hpp, строка 117 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(match,detail::make<match_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668331"></a>

## boost::hof::mutable_adaptor::BOOST_HOF_DELEGATE_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/mutable.hpp, строка 54 · prototype

```
boost::hof::mutable_adaptor::BOOST_HOF_DELEGATE_CONSTRUCTOR(mutable_adaptor,F,f)
```

[Одноимённые определения макроса](macros.md#macro-86)

<a id="sym-1668332"></a>

## boost::hof::mutable_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/mutable.hpp, строка 56 · prototype

```
boost::hof::mutable_adaptor::BOOST_HOF_RETURNS_CLASS(mutable_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668333"></a>

## boost::hof::mutable_adaptor::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/mutable.hpp, строка 59 · prototype

```
boost::hof::mutable_adaptor::BOOST_HOF_SFINAE_RESULT(F,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668334"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/mutable.hpp, строка 63 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(mutable_,detail::make<mutable_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668335"></a>

## boost::hof::detail::pack_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 121 · function

```
T boost::hof::detail::pack_get(X && x,Ts &&...xs)
```

AST · строки 121–124

```
123 Возвращает static_cast<T>(boost::hof::alias_value<Tag, T>(BOOST_HOF_FORWARD(X)(x), xs...))
```

<a id="sym-1668336"></a>

## boost::hof::detail::pack_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 129 · function

```
T boost::hof::detail::pack_get(X && x,Ts &&...xs)
```

AST · строки 129–132

```
131 Возвращает boost::hof::alias_value<Tag, T>(x, xs...)
```

<a id="sym-1668337"></a>

## boost::hof::detail::pack_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 137 · prototype

```
auto boost::hof::detail::pack_get(X && x,Ts &&...xs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668338"></a>

## boost::hof::detail::pack_holder_base::pack_holder_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 148 · function

```
boost::hof::detail::pack_holder_base::pack_holder_base(Xs &&...xs)
```

Границы Ctags · строки 148–151

```
151 Пустое тело функции.
```

<a id="sym-1668339"></a>

## boost::hof::detail::pack_holder_base::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 163 · prototype

```
boost::hof::detail::pack_holder_base::BOOST_HOF_INHERIT_CONSTRUCTOR(pack_holder_base,base)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668340"></a>

## boost::hof::detail::pack_base::pack_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 181 · function

```
boost::hof::detail::pack_base::pack_base(X1 && x1,X2 && x2,Xs &&...xs)
```

Границы Ctags · строки 181–184

```
184 Пустое тело функции.
```

<a id="sym-1668341"></a>

## boost::hof::detail::pack_base::pack_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 187 · function

```
boost::hof::detail::pack_base::pack_base(X1 && x1)
```

Границы Ctags · строки 187–190

```
190 Пустое тело функции.
```

<a id="sym-1668342"></a>

## boost::hof::detail::pack_base::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 193 · prototype

```
boost::hof::detail::pack_base::BOOST_HOF_INHERIT_DEFAULT(pack_base,Ts...)
```

[Одноимённые определения макроса](macros.md#macro-88)

Комментарий исходника

```
BOOST_HOF_INHERIT_DEFAULT(pack_base, typename std::remove_cv<typename std::remove_reference<Ts>::type>::type...);
```

<a id="sym-1668343"></a>

## boost::hof::detail::pack_base::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 195 · prototype

```
boost::hof::detail::pack_base::BOOST_HOF_RETURNS_CLASS(pack_base)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668344"></a>

## boost::hof::detail::pack_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 198 · prototype

```
auto boost::hof::detail::pack_base::operator ()(F && f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668345"></a>

## boost::hof::detail::pack_base::pack_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 218 · function

```
boost::hof::detail::pack_base::pack_base(X1 && x1)
```

Границы Ctags · строки 218–221

```
221 Пустое тело функции.
```

<a id="sym-1668346"></a>

## boost::hof::detail::pack_base::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 223 · prototype

```
boost::hof::detail::pack_base::BOOST_HOF_INHERIT_DEFAULT(pack_base,T)
```

[Одноимённые определения макроса](macros.md#macro-88)

<a id="sym-1668347"></a>

## boost::hof::detail::pack_base::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 225 · prototype

```
boost::hof::detail::pack_base::BOOST_HOF_RETURNS_CLASS(pack_base)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668348"></a>

## boost::hof::detail::pack_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 228 · prototype

```
auto boost::hof::detail::pack_base::operator ()(F && f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668349"></a>

## boost::hof::detail::pack_base::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 248 · prototype

```
boost::hof::detail::pack_base::BOOST_HOF_INHERIT_DEFAULT(pack_base,Ts...)
```

[Одноимённые определения макроса](macros.md#macro-88)

Комментарий исходника

```
BOOST_HOF_INHERIT_DEFAULT(pack_base, typename std::remove_cv<typename std::remove_reference<Ts>::type>::type...);
```

<a id="sym-1668350"></a>

## boost::hof::detail::pack_base::pack_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 251 · function

```
boost::hof::detail::pack_base::pack_base(Xs &&...xs)
```

Границы Ctags · строки 251–254

```
254 Пустое тело функции.
```

<a id="sym-1668351"></a>

## boost::hof::detail::pack_base::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 258 · prototype

```
boost::hof::detail::pack_base::BOOST_HOF_RETURNS_CLASS(pack_base)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668352"></a>

## boost::hof::detail::pack_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 261 · prototype

```
auto boost::hof::detail::pack_base::operator ()(F && f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668353"></a>

## boost::hof::detail::pack_join_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 308 · function

```
result_type boost::hof::detail::pack_join_base::call(P1 && p1,P2 && p2)
```

Границы Ctags · строки 308–318

```
315 Возвращает result_type( boost::hof::detail::pack_get<Ts1, pack_tag<seq<Ns1>, Ts1...>>(BOOST_HOF_FORWARD(P1)(p1))..., boost::hof::detail::pack_get<Ts2, pack_tag<seq<Ns2>, Ts2...>>(BOOST_HOF_FORWARD(P2)(p2))...)
```

<a id="sym-1668354"></a>

## boost::hof::detail::pack_basic_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 333 · prototype

```
auto boost::hof::detail::pack_basic_f::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668355"></a>

## boost::hof::detail::pack_forward_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 342 · prototype

```
auto boost::hof::detail::pack_forward_f::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668356"></a>

## boost::hof::detail::pack_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 351 · prototype

```
auto boost::hof::detail::pack_f::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668357"></a>

## boost::hof::detail::make_pack_join_dual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 358 · function

```
pack_join_result<P1,P2>::result_type boost::hof::detail::make_pack_join_dual(P1 && p1,P2 && p2)
```

Границы Ctags · строки 358–362

```
361 Возвращает pack_join_result<P1, P2>::call(BOOST_HOF_FORWARD(P1)(p1), BOOST_HOF_FORWARD(P2)(p2))
```

<a id="sym-1668358"></a>

## boost::hof::detail::make_pack_join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 381 · function

```
P1 boost::hof::detail::make_pack_join(P1 && p1)
```

Границы Ctags · строки 381–384

```
383 Возвращает BOOST_HOF_FORWARD(P1)(p1)
```

<a id="sym-1668359"></a>

## boost::hof::detail::make_pack_join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 387 · function

```
join_type<P1,Ps...>::type boost::hof::detail::make_pack_join(P1 && p1,Ps &&...ps)
```

Границы Ctags · строки 387–391

```
390 Возвращает make_pack_join_dual(BOOST_HOF_FORWARD(P1)(p1), make_pack_join(BOOST_HOF_FORWARD(Ps)(ps)...))
```

<a id="sym-1668360"></a>

## boost::hof::detail::pack_join_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 397 · prototype

```
auto boost::hof::detail::pack_join_f::operator ()(Ps &&...ps) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668361"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 405 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(pack_basic,detail::pack_basic_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668362"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 406 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(pack_forward,detail::pack_forward_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668363"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 407 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(pack,detail::pack_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668364"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 409 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(pack_join,detail::pack_join_f)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668365"></a>

## boost::hof::unpack_sequence::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pack.hpp, строка 415 · prototype

```
auto boost::hof::unpack_sequence::apply(F && f,P && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668366"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 85 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(partial,detail::make<partial_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668367"></a>

## boost::hof::detail::partial_adaptor_invoke::get_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 93 · function

```
const F & boost::hof::detail::partial_adaptor_invoke::get_function(Ts &&...) const
```

Границы Ctags · строки 93–96

```
95 Возвращает static_cast<const F&>(static_cast<const Derived&>(*this))
```

<a id="sym-1668368"></a>

## boost::hof::detail::partial_adaptor_invoke::get_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 99 · function

```
const Pack & boost::hof::detail::partial_adaptor_invoke::get_pack(Ts &&...) const
```

Границы Ctags · строки 99–102

```
101 Возвращает static_cast<const Pack&>(static_cast<const Derived&>(*this))
```

<a id="sym-1668369"></a>

## boost::hof::detail::partial_adaptor_invoke::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 104 · prototype

```
boost::hof::detail::partial_adaptor_invoke::BOOST_HOF_RETURNS_CLASS(partial_adaptor_invoke)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668370"></a>

## boost::hof::detail::partial_adaptor_invoke::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 107 · prototype

```
boost::hof::detail::partial_adaptor_invoke::BOOST_HOF_SFINAE_RESULT(typename result_of<decltype(boost::hof::pack_join) ,id_<const Pack &>,result_of<decltype(boost::hof::pack_forward) ,id_<Ts>...>>::type,id_<F &&>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668371"></a>

## boost::hof::detail::partial_adaptor_join::get_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 136 · function

```
const F & boost::hof::detail::partial_adaptor_join::get_function(Ts &&...) const
```

Границы Ctags · строки 136–139

```
138 Возвращает static_cast<const F&>(static_cast<const Derived&>(*this))
```

<a id="sym-1668372"></a>

## boost::hof::detail::partial_adaptor_join::get_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 142 · function

```
const Pack & boost::hof::detail::partial_adaptor_join::get_pack(Ts &&...) const
```

Границы Ctags · строки 142–145

```
144 Возвращает static_cast<const Pack&>(static_cast<const Derived&>(*this))
```

<a id="sym-1668373"></a>

## boost::hof::detail::partial_adaptor_join::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 147 · prototype

```
boost::hof::detail::partial_adaptor_join::BOOST_HOF_RETURNS_CLASS(partial_adaptor_join)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668374"></a>

## boost::hof::detail::partial_adaptor_join::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 152 · prototype

```
auto boost::hof::detail::partial_adaptor_join::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668375"></a>

## boost::hof::detail::partial_adaptor_pack::partial_adaptor_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 171 · function

```
boost::hof::detail::partial_adaptor_pack::partial_adaptor_pack()
```

AST · строки 171–172

```
172 Пустое тело функции.
```

<a id="sym-1668376"></a>

## boost::hof::detail::partial_adaptor_pack::get_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 175 · function

```
const F & boost::hof::detail::partial_adaptor_pack::get_function(Ts &&...) const
```

Границы Ctags · строки 175–178

```
177 Возвращает static_cast<const F&>(static_cast<const Derived&>(*this))
```

<a id="sym-1668377"></a>

## boost::hof::detail::partial_adaptor_pack::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 180 · prototype

```
boost::hof::detail::partial_adaptor_pack::BOOST_HOF_RETURNS_CLASS(partial_adaptor_pack)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668378"></a>

## boost::hof::detail::partial_adaptor_pack::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 185 · prototype

```
auto boost::hof::detail::partial_adaptor_pack::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668379"></a>

## boost::hof::partial_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 229 · function

```
const F & boost::hof::partial_adaptor::base_function(Ts &&...) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 229–232

```
231 Возвращает *this
```

<a id="sym-1668380"></a>

## boost::hof::partial_adaptor::get_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 234 · function

```
const Pack & boost::hof::partial_adaptor::get_pack() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 234–237

```
236 Возвращает *this
```

<a id="sym-1668381"></a>

## boost::hof::partial_adaptor::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 241 · prototype

```
boost::hof::partial_adaptor::BOOST_HOF_INHERIT_DEFAULT(partial_adaptor,base,F,Pack)
```

[Одноимённые определения макроса](macros.md#macro-88)

<a id="sym-1668382"></a>

## boost::hof::partial_adaptor::partial_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 244 · function

```
boost::hof::partial_adaptor::partial_adaptor(X && x,S && seq)
```

Границы Ctags · строки 244–247

```
247 Пустое тело функции.
```

<a id="sym-1668383"></a>

## boost::hof::partial_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 258 · function

```
const detail::callable_base<F> & boost::hof::partial_adaptor::base_function(Ts &&...) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 258–261

```
260 Возвращает *this
```

<a id="sym-1668384"></a>

## boost::hof::partial_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 265 · prototype

```
boost::hof::partial_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(partial_adaptor,base)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668385"></a>

## boost::hof::partial_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 277 · prototype

```
boost::hof::partial_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(partial_adaptor,base)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668386"></a>

## boost::hof::partial_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/partial.hpp, строка 288 · prototype

```
boost::hof::partial_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(partial_adaptor,base)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668387"></a>

## boost::hof::detail::pipe_closure::pipe_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 89 · function

```
boost::hof::detail::pipe_closure::pipe_closure(X && fp,P && packp)
```

Границы Ctags · строки 89–92

```
92 Пустое тело функции.
```

<a id="sym-1668388"></a>

## boost::hof::detail::pipe_closure::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 95 · function

```
const F & boost::hof::detail::pipe_closure::base_function(Ts &&...) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 95–98

```
97 Возвращает *this
```

<a id="sym-1668389"></a>

## boost::hof::detail::pipe_closure::get_pack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 101 · function

```
const Pack & boost::hof::detail::pipe_closure::get_pack(Ts &&...) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 101–104

```
103 Возвращает *this
```

<a id="sym-1668390"></a>

## boost::hof::detail::pipe_closure::invoke::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 112 · function

```
boost::hof::detail::pipe_closure::invoke::invoke(X && xp,const pipe_closure * selfp)
```

Границы Ctags · строки 112–115

```
115 Пустое тело функции.
```

<a id="sym-1668391"></a>

## boost::hof::detail::pipe_closure::invoke::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 117 · prototype

```
boost::hof::detail::pipe_closure::invoke::BOOST_HOF_RETURNS_CLASS(invoke)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668392"></a>

## boost::hof::detail::pipe_closure::invoke::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 120 · prototype

```
boost::hof::detail::pipe_closure::invoke::BOOST_HOF_SFINAE_RESULT(const F &,id_<A>,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668393"></a>

## boost::hof::detail::pipe_closure::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 125 · prototype

```
boost::hof::detail::pipe_closure::BOOST_HOF_RETURNS_CLASS(pipe_closure)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668394"></a>

## boost::hof::detail::pipe_closure::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 128 · prototype

```
boost::hof::detail::pipe_closure::BOOST_HOF_SFINAE_RESULT(const Pack &,id_<invoke<A &&>>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668395"></a>

## boost::hof::detail::make_pipe_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 134 · prototype

```
auto boost::hof::detail::make_pipe_closure(F f,Pack && p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668396"></a>

## boost::hof::detail::pipe_pack::get_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 144 · function

```
const F & boost::hof::detail::pipe_pack::get_function(Ts &&...) const
```

Границы Ctags · строки 144–147

```
146 Возвращает static_cast<const F&>(static_cast<const Derived&>(*this))
```

<a id="sym-1668397"></a>

## boost::hof::detail::pipe_pack::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 149 · prototype

```
boost::hof::detail::pipe_pack::BOOST_HOF_RETURNS_CLASS(pipe_pack)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668398"></a>

## boost::hof::detail::pipe_pack::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 154 · prototype

```
auto boost::hof::detail::pipe_pack::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668399"></a>

## boost::hof::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 159 · prototype

```
auto boost::hof::detail::operator |(A && a,const pipe_closure<F,Pack> & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668400"></a>

## boost::hof::pipable_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 171 · prototype

```
boost::hof::pipable_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(pipable_adaptor,base)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668401"></a>

## boost::hof::pipable_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 173 · function

```
const detail::callable_base<F> & boost::hof::pipable_adaptor::base_function() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 173–176

```
175 Возвращает *this
```

<a id="sym-1668402"></a>

## boost::hof::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 180 · prototype

```
auto boost::hof::operator |(A && a,const pipable_adaptor<F> & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668403"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 183 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(pipable,detail::make<pipable_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668404"></a>

## boost::hof::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 192 · prototype

```
auto boost::hof::detail::operator |(A && a,const boost::hof::detail::static_function_wrapper<F> & f)
```

Комментарий исходника

```
Operators for static_function_wrapper adaptor
```

<a id="sym-1668405"></a>

## boost::hof::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 200 · prototype

```
auto boost::hof::detail::operator |(A && a,const boost::hof::detail::static_default_function<F> & f)
```

Комментарий исходника

```
Operators for static_default_function adaptor
```

<a id="sym-1668406"></a>

## boost::hof::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/pipable.hpp, строка 210 · prototype

```
auto boost::hof::operator |(A && a,static_<F> f)
```

Комментарий исходника

```
Operators for static_ adaptor
```

<a id="sym-1668407"></a>

## boost::hof::operators::call::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 167 · prototype

```
auto boost::hof::operators::call::operator ()(F && f,Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668408"></a>

## boost::hof::operators::and_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 179 · function

```
auto boost::hof::operators::and_::operator ()(T && x,U && y) const
```

AST · строки 179–182

```
182 Возвращает BOOST_HOF_FORWARD(T)(x) & BOOST_HOF_FORWARD(U)(y)
```

<a id="sym-1668409"></a>

## boost::hof::operators::or_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 188 · function

```
auto boost::hof::operators::or_::operator ()(T && x,U && y) const
```

AST · строки 188–191

```
191 Возвращает BOOST_HOF_FORWARD(T)(x) | BOOST_HOF_FORWARD(U)(y)
```

<a id="sym-1668410"></a>

## boost::hof::placeholder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 243 · prototype

```
auto boost::hof::placeholder::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668411"></a>

## boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 304 · prototype

```
boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR(_1,placeholder<1>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668412"></a>

## boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 305 · prototype

```
boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR(_2,placeholder<2>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668413"></a>

## boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 306 · prototype

```
boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR(_3,placeholder<3>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668414"></a>

## boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 307 · prototype

```
boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR(_4,placeholder<4>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668415"></a>

## boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 308 · prototype

```
boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR(_5,placeholder<5>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668416"></a>

## boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 309 · prototype

```
boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR(_6,placeholder<6>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668417"></a>

## boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 310 · prototype

```
boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR(_7,placeholder<7>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668418"></a>

## boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 311 · prototype

```
boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR(_8,placeholder<8>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668419"></a>

## boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 312 · prototype

```
boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR(_9,placeholder<9>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668420"></a>

## boost::hof::detail::unamed_placeholder::partial_ap::BOOST_HOF_INHERIT_DEFAULT_EMPTY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 336 · function

```
boost::hof::detail::unamed_placeholder::partial_ap::BOOST_HOF_INHERIT_DEFAULT_EMPTY(partial_ap,T)
```

Границы Ctags · строки 336–340

```
340 Пустое тело функции.
```

<a id="sym-1668421"></a>

## boost::hof::detail::unamed_placeholder::partial_ap::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 342 · prototype

```
boost::hof::detail::unamed_placeholder::partial_ap::BOOST_HOF_RETURNS_CLASS(partial_ap)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668422"></a>

## boost::hof::detail::unamed_placeholder::partial_ap::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 364 · prototype

```
boost::hof::detail::unamed_placeholder::partial_ap::BOOST_HOF_SFINAE_RESULT(const Invoker &,id_<T>,id_<X>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668423"></a>

## boost::hof::detail::unamed_placeholder::make_partial_ap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 372 · function

```
partial_ap<T,Invoker> boost::hof::detail::unamed_placeholder::make_partial_ap(T && x)
```

AST · строки 372–375

```
374 Возвращает {BOOST_HOF_FORWARD(T)(x)}
```

<a id="sym-1668424"></a>

## boost::hof::detail::unamed_placeholder::left::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 384 · prototype

```
boost::hof::detail::unamed_placeholder::left::BOOST_HOF_SFINAE_RESULT(const Op &,id_<T>,id_<X>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668425"></a>

## boost::hof::detail::unamed_placeholder::right::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 409 · prototype

```
boost::hof::detail::unamed_placeholder::right::BOOST_HOF_SFINAE_RESULT(const Op &,id_<X>,id_<T>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668426"></a>

## boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/placeholders.hpp, строка 441 · prototype

```
boost::hof::placeholders::BOOST_HOF_DECLARE_STATIC_VAR(_,detail::unamed_placeholder)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668427"></a>

## boost::hof::detail::project_eval::project_eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 104 · function

```
boost::hof::detail::project_eval::project_eval(X && xp,const P & pp)
```

AST · строки 104–105

```
104 Инициализирует — : x(BOOST_HOF_FORWARD(X)(xp)), p(pp)
105 Пустое тело функции.
```

<a id="sym-1668428"></a>

## boost::hof::detail::project_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 107 · prototype

```
auto boost::hof::detail::project_eval::operator ()() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668429"></a>

## boost::hof::detail::make_project_eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 112 · function

```
project_eval<T,Projection> boost::hof::detail::make_project_eval(T && x,const Projection & p)
```

AST · строки 112–115

```
114 Возвращает project_eval<T, Projection>(BOOST_HOF_FORWARD(T)(x), p)
```

<a id="sym-1668430"></a>

## boost::hof::detail::project_void_eval::project_void_eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 124 · function

```
boost::hof::detail::project_void_eval::project_void_eval(X && xp,const P & pp)
```

AST · строки 124–125

```
124 Инициализирует — : x(BOOST_HOF_FORWARD(X)(xp)), p(pp)
125 Пустое тело функции.
```

<a id="sym-1668431"></a>

## boost::hof::detail::project_void_eval::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 129 · function

```
void_ boost::hof::detail::project_void_eval::operator ()() const
```

AST · строки 129–132

```
131 Возвращает p(BOOST_HOF_FORWARD(T)(x)), void_()
```

<a id="sym-1668432"></a>

## boost::hof::detail::make_project_void_eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 136 · function

```
project_void_eval<T,Projection> boost::hof::detail::make_project_void_eval(T && x,const Projection & p)
```

AST · строки 136–139

```
138 Возвращает project_void_eval<T, Projection>(BOOST_HOF_FORWARD(T)(x), p)
```

<a id="sym-1668433"></a>

## boost::hof::detail::by_eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 145 · function

```
R boost::hof::detail::by_eval(const Projection & p,const F & f,Ts &&...xs)
```

AST · строки 145–148

```
147 Возвращает boost::hof::apply_eval(f, make_project_eval(BOOST_HOF_FORWARD(Ts)(xs), p)...)
```

<a id="sym-1668434"></a>

## boost::hof::detail::by_void_eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 161 · function

```
BOOST_HOF_ALWAYS_VOID_RETURN boost::hof::detail::by_void_eval(const Projection & p,Ts &&...xs)
```

AST · строки 161–164

```
163 Возвращает boost::hof::apply_eval(boost::hof::always(), boost::hof::detail::make_project_void_eval(BOOST_HOF_FORWARD(Ts)(xs), p)...)
```

<a id="sym-1668435"></a>

## boost::hof::detail::swallow::swallow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 169 · function

```
boost::hof::detail::swallow::swallow(Ts &&...)
```

AST · строки 169–170

```
170 Пустое тело функции.
```

<a id="sym-1668436"></a>

## boost::hof::proj_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 184 · function

```
const detail::callable_base<F> & boost::hof::proj_adaptor::base_function(Ts &&...xs) const
```

Границы Ctags · строки 184–187

```
186 Возвращает this->second(xs...)
186 Операция — ;
```

<a id="sym-1668437"></a>

## boost::hof::proj_adaptor::base_projection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 190 · function

```
const detail::callable_base<Projection> & boost::hof::proj_adaptor::base_projection(Ts &&...xs) const
```

Возвращает результат this->first с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–193

```
192 Возвращает this->first(xs...)
```

<a id="sym-1668438"></a>

## boost::hof::proj_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 211 · prototype

```
boost::hof::proj_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(proj_adaptor,base)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668439"></a>

## boost::hof::proj_adaptor::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 216 · prototype

```
boost::hof::proj_adaptor::BOOST_HOF_SFINAE_RESULT(const detail::callable_base<F> &,result_of<const detail::callable_base<Projection> &,id_<Ts>>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668440"></a>

## boost::hof::proj_adaptor::base_projection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 232 · function

```
const detail::callable_base<Projection> & boost::hof::proj_adaptor::base_projection(Ts &&...xs) const
```

Границы Ctags · строки 232–235

```
234 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668441"></a>

## boost::hof::proj_adaptor::BOOST_HOF_INHERIT_DEFAULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 237 · function

```
boost::hof::proj_adaptor::BOOST_HOF_INHERIT_DEFAULT(proj_adaptor,detail::callable_base<Projection>)
```

Границы Ctags · строки 237–242

```
242 Пустое тело функции.
```

<a id="sym-1668442"></a>

## boost::hof::proj_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 244 · prototype

```
boost::hof::proj_adaptor::BOOST_HOF_RETURNS_CLASS(proj_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668443"></a>

## boost::hof::proj_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 247 · function

```
BOOST_HOF_BY_VOID_RETURN boost::hof::proj_adaptor::operator ()(Ts &&...xs) const
```

AST с фрагментами · строки 247–259

```
249 Ветка препроцессора — #if BOOST_HOF_NO_ORDERED_BRACE_INIT
250   Возвращает boost::hof::detail::by_void_eval(this->base_projection(xs...), BOOST_HOF_FORWARD(Ts)(xs)...)
251   Ветка препроцессора — #else
252     Ветка препроцессора — #if BOOST_HOF_NO_CONSTEXPR_VOID
253       Фрагмент с неоднозначным синтаксисом — return
255     Операция — boost::hof::detail::swallow{ (this->base_projection(xs...)(BOOST_HOF_FORWARD(Ts)(xs)), 0)... }
```

<a id="sym-1668444"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/proj.hpp, строка 262 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(proj,detail::make<proj_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668445"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/protect.hpp, строка 77 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(protect,detail::make<protect_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668446"></a>

## boost::hof::detail::repeater::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat.hpp, строка 82 · prototype

```
boost::hof::detail::repeater::BOOST_HOF_SFINAE_RESULT(repeater<N-1>,id_<const F &>,result_of<const F &,id_<Ts>...>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668447"></a>

## boost::hof::detail::repeater::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat.hpp, строка 93 · function

```
T boost::hof::detail::repeater::operator ()(const F &,T && x) const
```

Границы Ctags · строки 93–97

```
96 Возвращает x
```

<a id="sym-1668448"></a>

## boost::hof::detail::repeat_constant_decorator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat.hpp, строка 103 · prototype

```
auto boost::hof::detail::repeat_constant_decorator::operator ()(Integral,const F & f,Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668449"></a>

## boost::hof::detail::repeat_integral_decorator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat.hpp, строка 117 · prototype

```
auto boost::hof::detail::repeat_integral_decorator::operator ()(Integral n,const F & f,T && x,Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668450"></a>

## boost::hof::detail::repeat_integral_decorator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat.hpp, строка 132 · function

```
auto boost::hof::detail::repeat_integral_decorator::operator ()(Integral n,const F & f,T x) const
```

Границы Ctags · строки 132–142

```
136 Цикл с условием — while(n > 0)
138   Операция — n--
139   Записывает в x значение f(BOOST_HOF_FORWARD(T)(x))
141 Возвращает x
```

<a id="sym-1668451"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat.hpp, строка 154 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(repeat,decorate_adaptor<boost::hof::first_of_adaptor<detail::repeat_constant_decorator,detail::repeat_integral_decorator<BOOST_HOF_REPEAT_CONSTEXPR_DEPTH>>>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668452"></a>

## boost::hof::detail::while_repeater::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat_while.hpp, строка 91 · prototype

```
boost::hof::detail::while_repeater::BOOST_HOF_SFINAE_RESULT(while_repeater<compute_predicate<P,typename result_of<const F &,id_<Ts>...>::type>::type::value>,id_<const F &>,id_<const P &>,result_of<const F &,id_<Ts>...>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668453"></a>

## boost::hof::detail::while_repeater::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat_while.hpp, строка 106 · function

```
T boost::hof::detail::while_repeater::operator ()(const F &,const P &,T && x) const
```

Границы Ctags · строки 106–110

```
109 Возвращает x
```

<a id="sym-1668454"></a>

## boost::hof::detail::repeat_while_constant_decorator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat_while.hpp, строка 116 · prototype

```
auto boost::hof::detail::repeat_while_constant_decorator::operator ()(const P & p,const F & f,Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668455"></a>

## boost::hof::detail::repeat_while_integral_decorator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat_while.hpp, строка 133 · prototype

```
auto boost::hof::detail::repeat_while_integral_decorator::operator ()(const P & p,const F & f,T && x,Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668456"></a>

## boost::hof::detail::repeat_while_integral_decorator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat_while.hpp, строка 152 · function

```
auto boost::hof::detail::repeat_while_integral_decorator::operator ()(const P & p,const F & f,T x) const
```

Границы Ctags · строки 152–162

```
156 Цикл с условием — while(p(x))
159   Записывает в x значение f(x)
161 Возвращает x
```

<a id="sym-1668457"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/repeat_while.hpp, строка 172 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(repeat_while,decorate_adaptor<boost::hof::first_of_adaptor<detail::repeat_while_constant_decorator,detail::repeat_while_integral_decorator<BOOST_HOF_REPEAT_WHILE_CONSTEXPR_DEPTH>>>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668458"></a>

## boost::hof::result_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/result.hpp, строка 77 · function

```
const detail::callable_base<F> & boost::hof::result_adaptor::base_function(Ts &&...xs) const
```

Границы Ctags · строки 77–80

```
79 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668459"></a>

## boost::hof::result_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/result.hpp, строка 83 · function

```
result_type boost::hof::result_adaptor::operator ()(Ts &&...xs) const
```

AST · строки 83–86

```
85 Возвращает this->base_function(xs...)(BOOST_HOF_FORWARD(Ts)(xs)...)
```

<a id="sym-1668460"></a>

## boost::hof::result_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/result.hpp, строка 97 · function

```
const detail::callable_base<F> & boost::hof::result_adaptor::base_function(Ts &&...xs) const
```

Границы Ctags · строки 97–100

```
99 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668461"></a>

## boost::hof::result_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/result.hpp, строка 103 · function

```
detail::holder<Ts...>::type boost::hof::result_adaptor::operator ()(Ts &&...xs) const
```

AST · строки 103–106

```
105 Возвращает (typename detail::holder<Ts...>::type)this->base_function(xs...)(BOOST_HOF_FORWARD(Ts)(xs)...)
```

<a id="sym-1668462"></a>

## boost::hof::result_detail::result_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/result.hpp, строка 115 · function

```
result_adaptor<Result,F> boost::hof::result_detail::result_f::operator ()(F f) const
```

AST · строки 115–118

```
117 Возвращает result_adaptor<Result, F>(boost::hof::move(f))
```

<a id="sym-1668463"></a>

## boost::hof::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/result.hpp, строка 127 · function

```
result_adaptor<Result,F> boost::hof::result(F f)
```

AST · строки 127–130

```
129 Возвращает result_adaptor<Result, F>(boost::hof::move(f))
```

<a id="sym-1668464"></a>

## boost::hof::detail::identity_failure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 207 · prototype

```
T boost::hof::detail::identity_failure::operator ()(T && x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668465"></a>

## boost::hof::detail::identity_failure::val

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 210 · prototype

```
T && boost::hof::detail::identity_failure::val()
```

Реализация для этой записи пока не установлена.

<a id="sym-1668466"></a>

## boost::hof::detail::identity_failure::BOOST_HOF_USING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 213 · prototype

```
boost::hof::detail::identity_failure::BOOST_HOF_USING(defer,Template<Ts...>)
```

[Одноимённые определения макроса](macros.md#macro-93)

<a id="sym-1668467"></a>

## boost::hof::detail::identity_failure::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 216 · prototype

```
Template<Ts...> boost::hof::detail::identity_failure::defer(Ts &&...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668468"></a>

## boost::hof::detail::BOOST_HOF_USING_TYPENAME

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 262 · prototype

```
boost::hof::detail::BOOST_HOF_USING_TYPENAME(apply_failure,Failure::template of<Ts...>)
```

[Одноимённые определения макроса](macros.md#macro-94)

<a id="sym-1668469"></a>

## boost::hof::detail::reveal_failure::reveal_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 268 · function

```
boost::hof::detail::reveal_failure::reveal_failure()
```

AST · строки 268–269

```
269 Пустое тело функции.
```

<a id="sym-1668470"></a>

## boost::hof::detail::reveal_failure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 276 · prototype

```
apply_failure<Failure,Ts...>::apply boost::hof::detail::reveal_failure::operator ()(Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668471"></a>

## boost::hof::detail::traverse_failure::traverse_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 288 · function

```
boost::hof::detail::traverse_failure::traverse_failure()
```

AST · строки 288–289

```
289 Пустое тело функции.
```

<a id="sym-1668472"></a>

## boost::hof::detail::traverse_failure::traverse_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 298 · function

```
boost::hof::detail::traverse_failure::traverse_failure()
```

AST · строки 298–299

```
299 Пустое тело функции.
```

<a id="sym-1668473"></a>

## boost::hof::failures::BOOST_HOF_USING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 329 · prototype

```
boost::hof::failures::BOOST_HOF_USING(transform,with_failures<detail::transform_failures<Failure,Transform>,detail::transform_failures<Failures,Transform>...>)
```

[Одноимённые определения макроса](macros.md#macro-93)

<a id="sym-1668474"></a>

## boost::hof::failures::overloads::overloads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 335 · function

```
boost::hof::failures::overloads::overloads()
```

AST · строки 335–336

```
336 Пустое тело функции.
```

<a id="sym-1668475"></a>

## boost::hof::failures::BOOST_HOF_USING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 346 · prototype

```
boost::hof::failures::BOOST_HOF_USING(transform,with_failures<detail::transform_failures<Failure,Transform>>)
```

[Одноимённые определения макроса](macros.md#macro-93)

<a id="sym-1668476"></a>

## boost::hof::failures::BOOST_HOF_USING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 349 · prototype

```
boost::hof::failures::BOOST_HOF_USING(overloads,detail::traverse_failure<F,Failure>)
```

[Одноимённые определения макроса](macros.md#macro-93)

<a id="sym-1668477"></a>

## boost::hof::reveal_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 370 · prototype

```
boost::hof::reveal_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(reveal_adaptor,Base)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668478"></a>

## boost::hof::reveal_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 378 · prototype

```
boost::hof::reveal_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(reveal_adaptor,reveal_adaptor<F>)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668479"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reveal.hpp, строка 381 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(reveal,detail::make<reveal_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668480"></a>

## boost::hof::detail::v_reverse_fold::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reverse_fold.hpp, строка 93 · prototype

```
boost::hof::detail::v_reverse_fold::BOOST_HOF_RETURNS_CLASS(v_reverse_fold)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668481"></a>

## boost::hof::detail::v_reverse_fold::BOOST_HOF_SFINAE_MANUAL_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reverse_fold.hpp, строка 95 · prototype

```
boost::hof::detail::v_reverse_fold::BOOST_HOF_SFINAE_MANUAL_RESULT(const F &,result_of<const v_reverse_fold &,id_<const F &>,id_<State>,id_<Ts>...>,id_<T>)
```

[Одноимённые определения макроса](macros.md#macro-91)

<a id="sym-1668482"></a>

## boost::hof::detail::v_reverse_fold::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reverse_fold.hpp, строка 102 · function

```
State boost::hof::detail::v_reverse_fold::operator ()(const F &,State && state) const
```

AST · строки 102–105

```
104 Возвращает BOOST_HOF_FORWARD(State)(state)
```

<a id="sym-1668483"></a>

## boost::hof::reverse_fold_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reverse_fold.hpp, строка 115 · function

```
boost::hof::reverse_fold_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(reverse_fold_adaptor,base_type)
```

Возвращает результат this->first с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 115–121

```
120 Возвращает this->first(xs...)
```

<a id="sym-1668484"></a>

## boost::hof::reverse_fold_adaptor::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reverse_fold.hpp, строка 124 · function

```
State boost::hof::reverse_fold_adaptor::get_state(Ts &&...xs) const
```

Возвращает результат this->second с аргументами xs.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает this->second(xs...)
```

<a id="sym-1668485"></a>

## boost::hof::reverse_fold_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reverse_fold.hpp, строка 129 · prototype

```
boost::hof::reverse_fold_adaptor::BOOST_HOF_RETURNS_CLASS(reverse_fold_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668486"></a>

## boost::hof::reverse_fold_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reverse_fold.hpp, строка 148 · function

```
boost::hof::reverse_fold_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(reverse_fold_adaptor,detail::callable_base<F>)
```

Границы Ctags · строки 148–154

```
153 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668487"></a>

## boost::hof::reverse_fold_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reverse_fold.hpp, строка 156 · prototype

```
boost::hof::reverse_fold_adaptor::BOOST_HOF_RETURNS_CLASS(reverse_fold_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668488"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/reverse_fold.hpp, строка 169 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(reverse_fold,detail::make<reverse_fold_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668489"></a>

## boost::hof::rotate_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/rotate.hpp, строка 62 · prototype

```
boost::hof::rotate_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(rotate_adaptor,detail::callable_base<F>)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668490"></a>

## boost::hof::rotate_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/rotate.hpp, строка 65 · function

```
const detail::callable_base<F> & boost::hof::rotate_adaptor::base_function(Ts &&...xs) const
```

Границы Ctags · строки 65–68

```
67 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668491"></a>

## boost::hof::rotate_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/rotate.hpp, строка 86 · prototype

```
boost::hof::rotate_adaptor::BOOST_HOF_RETURNS_CLASS(rotate_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668492"></a>

## boost::hof::rotate_adaptor::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/rotate.hpp, строка 89 · prototype

```
boost::hof::rotate_adaptor::BOOST_HOF_SFINAE_RESULT(const detail::callable_base<F> &,id_<Ts>...,id_<T>)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668493"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/rotate.hpp, строка 97 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(rotate,detail::make<rotate_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668494"></a>

## boost::hof::static_::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/static.hpp, строка 79 · function

```
const F & boost::hof::static_::base_function() const
```

Границы Ctags · строки 79–84

```
82 Объявляет — static F f;
83 Возвращает f
```

<a id="sym-1668495"></a>

## boost::hof::static_::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/static.hpp, строка 86 · prototype

```
boost::hof::static_::BOOST_HOF_RETURNS_CLASS(static_)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668496"></a>

## boost::hof::static_::BOOST_HOF_SFINAE_RESULT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/static.hpp, строка 89 · prototype

```
boost::hof::static_::BOOST_HOF_SFINAE_RESULT(F,id_<Ts>...)
```

[Одноимённые определения макроса](macros.md#macro-92)

<a id="sym-1668497"></a>

## boost::hof::detail::tap_f::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/tap.hpp, строка 69 · function

```
T boost::hof::detail::tap_f::operator ()(T && x,const F & f) const
```

Границы Ctags · строки 69–73

```
72 Возвращает boost::hof::apply(f, x), BOOST_HOF_FORWARD(T)(x)
```

<a id="sym-1668498"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/tap.hpp, строка 78 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(tap,pipable_adaptor<detail::tap_f>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668499"></a>

## boost::hof::detail::unpack_simple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/unpack.hpp, строка 83 · prototype

```
auto boost::hof::detail::unpack_simple(F && f,Sequence && s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668500"></a>

## boost::hof::unpack_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/unpack.hpp, строка 100 · prototype

```
boost::hof::unpack_adaptor::BOOST_HOF_INHERIT_CONSTRUCTOR(unpack_adaptor,detail::callable_base<F>)
```

[Одноимённые определения макроса](macros.md#macro-87)

<a id="sym-1668501"></a>

## boost::hof::unpack_adaptor::base_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/unpack.hpp, строка 103 · function

```
const detail::callable_base<F> & boost::hof::unpack_adaptor::base_function(Ts &&...xs) const
```

Границы Ctags · строки 103–106

```
105 Возвращает boost::hof::always_ref(*this)(xs...)
```

<a id="sym-1668502"></a>

## boost::hof::unpack_adaptor::unpack_failure::apply::deducer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/unpack.hpp, строка 116 · prototype

```
Failure::of boost::hof::unpack_adaptor::unpack_failure::apply::deducer::operator ()(Ts &&...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668503"></a>

## boost::hof::unpack_adaptor::unpack_failure::apply::deduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/unpack.hpp, строка 122 · prototype

```
auto boost::hof::unpack_adaptor::unpack_failure::apply::deduce(T && x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668504"></a>

## boost::hof::unpack_adaptor::unpack_failure::apply::deduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/unpack.hpp, строка 131 · prototype

```
auto boost::hof::unpack_adaptor::unpack_failure::apply::deduce(T && x,Ts &&...xs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668505"></a>

## boost::hof::unpack_adaptor::unpack_failure::apply::deduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/unpack.hpp, строка 141 · prototype

```
as_failure<nop_failure> boost::hof::unpack_adaptor::unpack_failure::apply::deduce(Ts &&...xs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1668506"></a>

## boost::hof::unpack_adaptor::BOOST_HOF_RETURNS_CLASS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/unpack.hpp, строка 158 · prototype

```
boost::hof::unpack_adaptor::BOOST_HOF_RETURNS_CLASS(unpack_adaptor)
```

[Одноимённые определения макроса](macros.md#macro-90)

<a id="sym-1668507"></a>

## boost::hof::unpack_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/unpack.hpp, строка 162 · prototype

```
auto boost::hof::unpack_adaptor::operator ()(T && x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668508"></a>

## boost::hof::unpack_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/unpack.hpp, строка 171 · prototype

```
auto boost::hof::unpack_adaptor::operator ()(T && x,Ts &&...xs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1668509"></a>

## boost::hof::BOOST_HOF_DECLARE_STATIC_VAR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/hof/unpack.hpp, строка 177 · prototype

```
boost::hof::BOOST_HOF_DECLARE_STATIC_VAR(unpack,detail::make<unpack_adaptor>)
```

[Одноимённые определения макроса](macros.md#macro-85)

<a id="sym-1668510"></a>

## boost::icl::closed_interval::closed_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 37 · function

```
boost::icl::closed_interval::closed_interval()
```

AST · строки 37–43

```
38 Инициализирует — : _lwb(unit_element<DomainT>::value()), _upb(identity_element<DomainT>::value())
40 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
41 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
42 Вызывает BOOST_STATIC_ASSERT((icl::is_discrete<DomainT>::value))
```

<a id="sym-1668511"></a>

## boost::icl::closed_interval::closed_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 48 · function

```
boost::icl::closed_interval::closed_interval(const DomainT & val)
```

AST · строки 48–54

```
49 Инициализирует — : _lwb(val), _upb(val)
51 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
52 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
53 Вызывает BOOST_STATIC_ASSERT((!icl::is_continuous<DomainT>::value))
```

<a id="sym-1668512"></a>

## boost::icl::closed_interval::closed_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 57 · function

```
boost::icl::closed_interval::closed_interval(const DomainT & low,const DomainT & up)
```

AST · строки 57–62

```
57 Инициализирует — : _lwb(low), _upb(up)
60 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
61 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
```

<a id="sym-1668513"></a>

## boost::icl::closed_interval::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 64 · function

```
DomainT boost::icl::closed_interval::lower() const
```

AST · строки 64–64

```
64 Возвращает _lwb
```

<a id="sym-1668514"></a>

## boost::icl::closed_interval::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 65 · function

```
DomainT boost::icl::closed_interval::upper() const
```

AST · строки 65–65

```
65 Возвращает _upb
```

<a id="sym-1668515"></a>

## boost::icl::closed_interval::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 67 · function

```
DomainT boost::icl::closed_interval::first() const
```

AST · строки 67–67

```
67 Возвращает _lwb
```

<a id="sym-1668516"></a>

## boost::icl::closed_interval::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 68 · function

```
DomainT boost::icl::closed_interval::last() const
```

AST · строки 68–68

```
68 Возвращает _upb
```

<a id="sym-1668517"></a>

## boost::icl::interval_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 86 · function

```
interval_type boost::icl::interval_traits::construct(const domain_type & lo,const domain_type & up)
```

Возвращает результат interval_type с аргументами lo, up. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает interval_type(lo, up)
```

<a id="sym-1668518"></a>

## boost::icl::interval_traits::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 91 · function

```
domain_type boost::icl::interval_traits::lower(const interval_type & inter_val)
```

Возвращает результат inter_val.lower без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает inter_val.lower()
```

<a id="sym-1668519"></a>

## boost::icl::interval_traits::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 92 · function

```
domain_type boost::icl::interval_traits::upper(const interval_type & inter_val)
```

Возвращает результат inter_val.upper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает inter_val.upper()
```

<a id="sym-1668520"></a>

## boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 102 · prototype

```
boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT(bound_type,value=interval_bounds::static_closed)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1668521"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 108 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_CLOSED_INTERVAL_HPP_JOFA_100324
```

AST · строки 108–109

```
109 Возвращает "[I]<"+ type_to_string<DomainT>::apply() +">"
```

<a id="sym-1668522"></a>

## boost::icl::value_size::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/closed_interval.hpp, строка 115 · function

```
std::size_t boost::icl::value_size::apply(const icl::closed_interval<DomainT> &)
```

AST · строки 115–116

```
116 Возвращает 2
```

<a id="sym-1668523"></a>

## boost::icl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/comparable.hpp, строка 22 · function

```
enable_if<is_icl_container<Type>,bool>::type boost::icl::operator !=(const Type & left,const Type & right)
```

AST · строки 22–23

```
23 Возвращает !(left == right)
```

<a id="sym-1668524"></a>

## boost::icl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/comparable.hpp, строка 27 · function

```
enable_if<is_icl_container<Type>,bool>::type boost::icl::operator >(const Type & left,const Type & right)
```

Результат определяет оператор < для левого операнда right и правого операнда left.

AST · строки 27–28

```
28 Возвращает right < left
```

<a id="sym-1668525"></a>

## boost::icl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/comparable.hpp, строка 33 · function

```
enable_if<is_icl_container<Type>,bool>::type boost::icl::operator <=(const Type & left,const Type & right)
```

AST · строки 33–34

```
34 Возвращает !(left > right)
```

<a id="sym-1668526"></a>

## boost::icl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/comparable.hpp, строка 38 · function

```
enable_if<is_icl_container<Type>,bool>::type boost::icl::operator >=(const Type & left,const Type & right)
```

AST · строки 38–39

```
39 Возвращает !(left < right)
```

<a id="sym-1668527"></a>

## boost::icl::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/container.hpp, строка 28 · function

```
enable_if<is_container<Type>,bool>::type boost::icl::is_empty(const Type & object)
```

AST · строки 28–31

```
30 Возвращает object.begin()==object.end()
```

<a id="sym-1668528"></a>

## boost::icl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/container.hpp, строка 38 · function

```
enable_if<is_container<Type>,void>::type boost::icl::clear(Type & object)
```

AST · строки 38–41

```
40 Вызывает object.erase(object.begin(), object.end())
```

<a id="sym-1668529"></a>

## boost::icl::iterative_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/container.hpp, строка 51 · function

```
enable_if<mpl::and_<is_container<Type>,mpl::not_<is_icl_container<Type>>>,std::size_t>::type boost::icl::iterative_size(const Type & object)
```

Возвращает результат object.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает object.size()
```

<a id="sym-1668530"></a>

## boost::icl::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/container.hpp, строка 62 · function

```
enable_if<is_container<Type>,void>::type boost::icl::swap(Type & left,Type & right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает left.swap(right)
```

<a id="sym-1668531"></a>

## boost::icl::cyclic_prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/container.hpp, строка 73 · function

```
enable_if<is_container<Type>,typename Type::iterator>::type boost::icl::cyclic_prior(Type & object,typename Type::iterator it_)
```

AST · строки 73–74

```
74 Возвращает it_ == object.begin() ? object.end() : --it_
```

<a id="sym-1668532"></a>

## boost::icl::cyclic_prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/container.hpp, строка 78 · function

```
enable_if<is_container<Type>,typename Type::const_iterator>::type boost::icl::cyclic_prior(const Type & object,typename Type::const_iterator it_)
```

AST · строки 78–79

```
79 Возвращает it_ == object.begin() ? object.end() : --it_
```

<a id="sym-1668533"></a>

## boost::icl::iterative_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 27 · function

```
enable_if<is_element_container<Type>,std::size_t>::type boost::icl::iterative_size(const Type & object)
```

Возвращает результат object.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает object.size()
```

<a id="sym-1668534"></a>

## boost::icl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 34 · function

```
enable_if<is_associative_element_container<Type>,typename Type::size_type>::type boost::icl::size(const Type & object)
```

Возвращает результат icl::iterative_size с аргументами object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает icl::iterative_size(object)
```

<a id="sym-1668535"></a>

## boost::icl::cardinality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 41 · function

```
enable_if<is_associative_element_container<Type>,typename Type::size_type>::type boost::icl::cardinality(const Type & object)
```

Возвращает результат icl::iterative_size с аргументами object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает icl::iterative_size(object)
```

<a id="sym-1668536"></a>

## boost::icl::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 56 · function

```
enable_if<is_associative_element_container<Type>,bool>::type boost::icl::within(const typename Type::key_type & key,const Type & super)
```

AST · строки 56–59

```
58 Возвращает !(super.find(key) == super.end())
```

<a id="sym-1668537"></a>

## boost::icl::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 68 · function

```
enable_if<mpl::and_<is_associative_element_container<SuperT>,is_key_container_of<SubT,SuperT>>,bool>::type boost::icl::within(const SubT & sub,const SuperT & super)
```

AST · строки 68–92

```
70 Если (icl::is_empty(sub))
70   Возвращает true
71 Если (icl::is_empty(super))
71   Возвращает false
72 Если (icl::size(super) < icl::size(sub))
72   Возвращает false
74 Объявляет — typename SubT::const_iterator common_lwb_;
75 Объявляет — typename SubT::const_iterator common_upb_;
76 Если (!Set::common_range(common_lwb_, common_upb_, sub, super))
77   Возвращает false
79 Объявляет — typename SubT::const_iterator sub_ = sub.begin();
80 Объявляет — typename SuperT::const_iterator super_;
81 Цикл с условием — while(sub_ != sub.end())
83   Записывает в super_ значение super.find(key_value<SubT>(sub_))
84   Если (super_ == super.end())
85     Возвращает false
86   Иначе
86     Если (!co_equal(sub_, super_, &sub, &super))
87       Возвращает false
89   Операция — ++sub_
91 Возвращает true
```

<a id="sym-1668538"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 99 · function

```
enable_if<is_associative_element_container<Type>,bool>::type boost::icl::contains(const Type & super,const typename Type::key_type & key)
```

Возвращает результат icl::within с аргументами key, super. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает icl::within(key, super)
```

<a id="sym-1668539"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 111 · function

```
enable_if<mpl::and_<is_associative_element_container<SuperT>,is_key_container_of<SubT,SuperT>>,bool>::type boost::icl::contains(const SuperT & super,const SubT & sub)
```

Возвращает результат icl::within с аргументами sub, super. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает icl::within(sub, super)
```

<a id="sym-1668540"></a>

## boost::icl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 129 · function

```
enable_if<is_associative_element_container<Type>,bool>::type boost::icl::operator ==(const Type & left,const Type & right)
```

AST · строки 129–133

```
131 Возвращает left.size() == right.size() && std::equal(left.begin(), left.end(), right.begin())
```

<a id="sym-1668541"></a>

## boost::icl::is_element_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 141 · function

```
enable_if<is_associative_element_container<Type>,bool>::type boost::icl::is_element_equal(const Type & left,const Type & right)
```

Результат определяет оператор == для левого операнда left и правого операнда right.

AST · строки 141–142

```
142 Возвращает left == right
```

<a id="sym-1668542"></a>

## boost::icl::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 148 · function

```
enable_if<is_associative_element_container<Type>,bool>::type boost::icl::operator <(const Type & left,const Type & right)
```

AST с фрагментами · строки 148–154

```
150 Возвращает std::lexicographical_compare( left.begin(), left.end(), right.begin(), right.end(), typename Type::element_compare() )
```

<a id="sym-1668543"></a>

## boost::icl::inclusion_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 159 · function

```
enable_if<is_concept_equivalent<is_element_container,LeftT,RightT>,int>::type boost::icl::inclusion_compare(const LeftT & left,const RightT & right)
```

AST · строки 159–164

```
161 Возвращает Set::subset_compare(left, right, left.begin(), left.end(), right.begin(), right.end())
```

<a id="sym-1668544"></a>

## boost::icl::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 171 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::operator +=(Type & object,const typename Type::value_type & operand)
```

Возвращает результат icl::add с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает icl::add(object, operand)
```

<a id="sym-1668545"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 178 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator +(Type object,const typename Type::value_type & operand)
```

AST · строки 178–181

```
180 Возвращает object += operand
```

<a id="sym-1668546"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 185 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator +(const typename Type::value_type & operand,Type object)
```

AST · строки 185–188

```
187 Возвращает object += operand
```

<a id="sym-1668547"></a>

## boost::icl::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 192 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::operator +=(Type & object,const Type & operand)
```

AST с фрагментами · строки 192–202

```
194 Если (&object == &operand)
195   Возвращает object
197 Объявляет — typename Type::iterator prior_ = object.end();
198 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, it_, operand)
199 Записывает в prior_ значение icl::add(object, prior_, *it_)
201 Возвращает object
```

<a id="sym-1668548"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 206 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator +(Type object,const Type & operand)
```

AST · строки 206–209

```
208 Возвращает object += operand
```

<a id="sym-1668549"></a>

## boost::icl::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 214 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::operator |=(Type & object,const typename Type::value_type & operand)
```

Возвращает результат icl::add с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает icl::add(object, operand)
```

<a id="sym-1668550"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 221 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator |(Type object,const typename Type::value_type & operand)
```

AST · строки 221–224

```
223 Возвращает object += operand
```

<a id="sym-1668551"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 228 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator |(const typename Type::value_type & operand,Type object)
```

AST · строки 228–231

```
230 Возвращает object += operand
```

<a id="sym-1668552"></a>

## boost::icl::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 235 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::operator |=(Type & object,const Type & operand)
```

AST · строки 235–238

```
237 Возвращает object += operand
```

<a id="sym-1668553"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 242 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator |(Type object,const Type & operand)
```

AST · строки 242–245

```
244 Возвращает object += operand
```

<a id="sym-1668554"></a>

## boost::icl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 257 · function

```
enable_if<is_associative_element_container<Type>,std::pair<typename Type::iterator,bool>>::type boost::icl::insert(Type & object,const typename Type::value_type & operand)
```

Возвращает результат object.insert с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает object.insert(operand)
```

<a id="sym-1668555"></a>

## boost::icl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 265 · function

```
enable_if<is_associative_element_container<Type>,typename Type::iterator>::type boost::icl::insert(Type & object,typename Type::iterator prior,const typename Type::value_type & operand)
```

Возвращает результат object.insert с аргументами prior, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–269

```
268 Возвращает object.insert(prior, operand)
```

<a id="sym-1668556"></a>

## boost::icl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 276 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::insert(Type & object,const Type & addend)
```

AST с фрагментами · строки 276–285

```
278 Операция — typedef typename Type::iterator iterator;
280 Объявляет — iterator prior_ = object.end();
281 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, elem_, addend)
282 Вызывает icl::insert(object, prior_, *elem_)
284 Возвращает object
```

<a id="sym-1668557"></a>

## boost::icl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 293 · function

```
enable_if<is_associative_element_container<Type>,typename Type::size_type>::type boost::icl::erase(Type & object,const typename Type::key_type & key_value)
```

AST · строки 293–303

```
295 Операция — typedef typename Type::size_type size_type;
296 Объявляет — typename Type::iterator it_ = object.find(key_value);
297 Если (it_ != object.end())
299   Вызывает object.erase(it_)
300   Возвращает unit_element<size_type>::value()
302 Возвращает identity_element<size_type>::value()
```

<a id="sym-1668558"></a>

## boost::icl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 307 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::erase(Type & object,const Type & erasure)
```

AST с фрагментами · строки 307–313

```
309 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, elem_, erasure)
310 Вызывает icl::erase(object, *elem_)
312 Возвращает object
```

<a id="sym-1668559"></a>

## boost::icl::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 322 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::operator -=(Type & object,const typename Type::value_type & operand)
```

Возвращает результат icl::subtract с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает icl::subtract(object, operand)
```

<a id="sym-1668560"></a>

## boost::icl::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 329 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator -(Type object,const typename Type::value_type & operand)
```

AST · строки 329–332

```
331 Возвращает object -= operand
```

<a id="sym-1668561"></a>

## boost::icl::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 336 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::operator -=(Type & object,const Type & subtrahend)
```

AST с фрагментами · строки 336–342

```
338 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, it_, subtrahend)
339 Вызывает icl::subtract(object, *it_)
341 Возвращает object
```

<a id="sym-1668562"></a>

## boost::icl::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 346 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator -(Type object,const Type & subtrahend)
```

AST · строки 346–349

```
348 Возвращает object -= subtrahend
```

<a id="sym-1668563"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 360 · function

```
enable_if<is_associative_element_container<Type>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const typename Type::key_type & operand)
```

AST · строки 360–367

```
363 Операция — typedef typename Type::const_iterator const_iterator;
364 Объявляет — const_iterator it_ = object.find(operand);
365 Если (it_ != object.end())
366   Вызывает icl::add(section, *it_)
```

<a id="sym-1668564"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 374 · function

```
enable_if<is_associative_element_container<Type>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const typename key_container_type_of<Type>::type & operand)
```

AST · строки 374–386

```
377 Операция — typedef typename key_container_type_of<Type>::type key_container_type;
378 Операция — typedef typename key_container_type::const_iterator const_iterator;
379 Объявляет — const_iterator common_lwb_, common_upb_;
380 Если (!Set::common_range(common_lwb_, common_upb_, operand, object))
381   Завершает вызов без значения
383 Объявляет — const_iterator sec_ = common_lwb_;
384 Цикл с условием — while(sec_ != common_upb_)
385   Вызывает add_intersection(section, object, *sec_++)
```

<a id="sym-1668565"></a>

## boost::icl::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 393 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::operator &=(Type & object,const typename Type::key_type & operand)
```

AST · строки 393–399

```
395 Объявляет — Type section;
396 Вызывает add_intersection(section, object, operand)
397 Вызывает object.swap(section)
398 Возвращает object
```

<a id="sym-1668566"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 403 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator &(Type object,const typename Type::key_type & operand)
```

AST · строки 403–406

```
405 Возвращает object &= operand
```

<a id="sym-1668567"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 410 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator &(const typename Type::key_type & operand,Type object)
```

AST · строки 410–413

```
412 Возвращает object &= operand
```

<a id="sym-1668568"></a>

## boost::icl::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 417 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::operator &=(Type & object,const typename key_container_type_of<Type>::type & operand)
```

AST · строки 417–423

```
419 Объявляет — Type section;
420 Вызывает add_intersection(section, object, operand)
421 Вызывает object.swap(section)
422 Возвращает object
```

<a id="sym-1668569"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 427 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator &(Type object,const Type & operand)
```

AST · строки 427–430

```
429 Возвращает object &= operand
```

<a id="sym-1668570"></a>

## boost::icl::disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 435 · function

```
enable_if<is_associative_element_container<Type>,bool>::type boost::icl::disjoint(const Type & left,const Type & right)
```

AST · строки 435–438

```
437 Возвращает !intersects(left, right)
```

<a id="sym-1668571"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 445 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator ^(Type object,const typename Type::value_type & operand)
```

Возвращает результат icl::flip с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает icl::flip(object, operand)
```

<a id="sym-1668572"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 452 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator ^(const typename Type::value_type & operand,Type object)
```

Возвращает результат icl::flip с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает icl::flip(object, operand)
```

<a id="sym-1668573"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 459 · function

```
enable_if<is_associative_element_container<Type>,Type>::type boost::icl::operator ^(Type object,const Type & operand)
```

AST · строки 459–462

```
461 Возвращает object ^= operand
```

<a id="sym-1668574"></a>

## boost::icl::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 470 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::erase_if(const Predicate & pred,Type & object)
```

AST · строки 470–478

```
472 Объявляет — typename Type::iterator it_ = object.begin();
473 Цикл с условием — while(it_ != object.end())
474   Если (pred(*it_))
475     Вызывает icl::erase(object, it_++)
476   Иначе
476     Операция — ++it_
477 Возвращает object
```

<a id="sym-1668575"></a>

## boost::icl::add_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 482 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::add_if(const Predicate & pred,Type & object,const Type & src)
```

AST · строки 482–490

```
484 Объявляет — typename Type::const_iterator it_ = src.begin();
485 Цикл с условием — while(it_ != src.end())
486   Если (pred(*it_))
487     Вызывает icl::add(object, *it_++)
489 Возвращает object
```

<a id="sym-1668576"></a>

## boost::icl::assign_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_associator.hpp, строка 494 · function

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::assign_if(const Predicate & pred,Type & object,const Type & src)
```

AST · строки 494–498

```
496 Вызывает icl::clear(object)
497 Возвращает add_if(object, src, pred)
```

<a id="sym-1668577"></a>

## boost::icl::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 30 · prototype

```
enable_if<is_associative_element_container<Type>,Type>::type & boost::icl::erase_if(const Predicate & pred,Type & object)
```

[Разбор связанной реализации](symbols-1669.md#sym-1668574)

<a id="sym-1668578"></a>

## boost::icl::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 42 · function

```
enable_if<is_element_map<Type>,bool>::type boost::icl::within(const typename Type::element_type & value_pair,const Type & super)
```

AST · строки 42–47

```
44 Операция — typedef typename Type::const_iterator const_iterator;
45 Объявляет — const_iterator found_ = super.find(value_pair.first);
46 Возвращает found_ != super.end() && (*found_).second == value_pair.second
```

<a id="sym-1668579"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 54 · function

```
enable_if<is_element_map<Type>,bool>::type boost::icl::contains(const Type & super,const typename Type::element_type & value_pair)
```

Возвращает результат icl::within с аргументами value_pair, super. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает icl::within(value_pair, super)
```

<a id="sym-1668580"></a>

## boost::icl::is_distinct_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 66 · function

```
enable_if<is_element_map<Type>,bool>::type boost::icl::is_distinct_equal(const Type & lhs,const Type & rhs)
```

Возвращает результат Map::lexicographical_distinct_equal с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает Map::lexicographical_distinct_equal(lhs, rhs)
```

<a id="sym-1668581"></a>

## boost::icl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 80 · function

```
enable_if<is_element_map<Type>,Type>::type & boost::icl::add(Type & object,const typename Type::value_type & value_pair)
```

Возвращает результат object.add с аргументами value_pair. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает object.add(value_pair)
```

<a id="sym-1668582"></a>

## boost::icl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 89 · function

```
enable_if<is_element_map<Type>,typename Type::iterator>::type boost::icl::add(Type & object,typename Type::iterator prior,const typename Type::value_type & value_pair)
```

Возвращает результат object.add с аргументами prior, value_pair. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–93

```
92 Возвращает object.add(prior, value_pair)
```

<a id="sym-1668583"></a>

## boost::icl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 103 · function

```
enable_if<is_element_map<Type>,typename Type::size_type>::type boost::icl::erase(Type & object,const typename Type::element_type & value_pair)
```

AST · строки 103–120

```
105 Операция — typedef typename Type::size_type size_type;
106 Операция — typedef typename Type::iterator iterator;
107 Операция — typedef typename Type::on_identity_absorbtion on_identity_absorbtion;
109 Если (on_identity_absorbtion::is_absorbable(value_pair.second))
110   Возвращает identity_element<size_type>::value()
112 Объявляет — iterator it_ = object.find(value_pair.first);
113 Если (it_ != object.end() && value_pair.second == (*it_).second)
115   Вызывает object.erase(it_)
116   Возвращает unit_element<size_type>::value()
119 Возвращает identity_element<size_type>::value()
```

<a id="sym-1668584"></a>

## boost::icl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 124 · function

```
enable_if<is_element_map<Type>,Type>::type & boost::icl::erase(Type & object,const typename Type::set_type & erasure)
```

AST с фрагментами · строки 124–131

```
126 Операция — typedef typename Type::set_type set_type;
127 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename set_type, elem_, erasure)
128 Вызывает icl::erase(object, *elem_)
130 Возвращает object
```

<a id="sym-1668585"></a>

## boost::icl::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 141 · function

```
enable_if<is_element_map<Type>,Type>::type & boost::icl::subtract(Type & object,const typename Type::element_type & operand)
```

Возвращает результат object.subtract с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает object.subtract(operand)
```

<a id="sym-1668586"></a>

## boost::icl::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 151 · function

```
enable_if<is_element_map<Type>,Type>::type & boost::icl::subtract(Type & object,const typename Type::domain_type & key_value)
```

Возвращает результат icl::erase с аргументами object, key_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает icl::erase(object, key_value)
```

<a id="sym-1668587"></a>

## boost::icl::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 161 · function

```
enable_if<is_element_map<Type>,Type>::type & boost::icl::operator -=(Type & object,const typename Type::set_type & operand)
```

AST · строки 161–178

```
163 Операция — typedef typename Type::set_type set_type;
164 Операция — typedef typename set_type::const_iterator co_iterator;
165 Операция — typedef typename Type::iterator iterator;
167 Объявляет — co_iterator common_lwb_, common_upb_;
168 Если (!Set::common_range(common_lwb_, common_upb_, operand, object))
169   Возвращает object
171 Объявляет — co_iterator it_ = common_lwb_;
172 Объявляет — iterator common_;
174 Цикл с условием — while(it_ != common_upb_)
175   Вызывает object.erase(*it_++)
177 Возвращает object
```

<a id="sym-1668588"></a>

## boost::icl::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 182 · function

```
enable_if<is_element_map<Type>,Type>::type boost::icl::operator -(Type object,const typename Type::set_type & subtrahend)
```

AST · строки 182–185

```
184 Возвращает object -= subtrahend
```

<a id="sym-1668589"></a>

## boost::icl::set_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 195 · function

```
enable_if<is_element_map<Type>,Type>::type & boost::icl::set_at(Type & object,const typename Type::element_type & operand)
```

AST · строки 195–209

```
197 Операция — typedef typename Type::iterator iterator;
198 Операция — typedef typename Type::codomain_combine codomain_combine;
199 Операция — typedef on_absorbtion<Type,codomain_combine,absorbs_identities<Type>::value> on_identity_absorbtion;
202 Если (!on_identity_absorbtion::is_absorbable(operand.second))
204   Объявляет — std::pair<iterator,bool> insertion = object.insert(operand);
205   Если (!insertion.second)
206     Записывает в insertion->second значение operand.second
208 Возвращает object
```

<a id="sym-1668590"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 217 · function

```
enable_if<is_element_map<Type>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const typename Type::element_type & operand)
```

Передаёт управление object.add_intersection с аргументами section, operand. Сам вызов записан как отдельная инструкция.

AST · строки 217–221

```
220 Вызывает object.add_intersection(section, operand)
```

<a id="sym-1668591"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 225 · function

```
enable_if<is_element_map<Type>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const Type & operand)
```

AST с фрагментами · строки 225–229

```
227 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, it_, operand)
228 Вызывает icl::add_intersection(section, object, *it_)
```

<a id="sym-1668592"></a>

## boost::icl::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 237 · function

```
enable_if<mpl::and_<is_element_map<Type>,is_total<Type>>,Type>::type & boost::icl::operator &=(Type & object,const typename Type::element_type & operand)
```

AST · строки 237–241

```
239 Вызывает object.add(operand)
240 Возвращает object
```

<a id="sym-1668593"></a>

## boost::icl::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 245 · function

```
enable_if<mpl::and_<is_element_map<Type>,mpl::not_<is_total<Type>>>,Type>::type & boost::icl::operator &=(Type & object,const typename Type::element_type & operand)
```

AST · строки 245–251

```
247 Объявляет — Type section;
248 Вызывает icl::add_intersection(section, object, operand)
249 Вызывает object.swap(section)
250 Возвращает object
```

<a id="sym-1668594"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 255 · function

```
enable_if<is_element_map<Type>,Type>::type boost::icl::operator &(Type object,const typename Type::element_type & operand)
```

AST · строки 255–258

```
257 Возвращает object &= operand
```

<a id="sym-1668595"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 262 · function

```
enable_if<is_element_map<Type>,Type>::type boost::icl::operator &(const typename Type::element_type & operand,Type object)
```

AST · строки 262–265

```
264 Возвращает object &= operand
```

<a id="sym-1668596"></a>

## boost::icl::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 270 · function

```
enable_if<mpl::and_<is_element_map<Type>,is_total<Type>>,Type>::type & boost::icl::operator &=(Type & object,const Type & operand)
```

AST · строки 270–274

```
272 Обновляет object операцией += с operand
273 Возвращает object
```

<a id="sym-1668597"></a>

## boost::icl::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 278 · function

```
enable_if<mpl::and_<is_element_map<Type>,mpl::not_<is_total<Type>>>,Type>::type & boost::icl::operator &=(Type & object,const Type & operand)
```

AST · строки 278–284

```
280 Объявляет — Type section;
281 Вызывает icl::add_intersection(section, object, operand)
282 Вызывает object.swap(section)
283 Возвращает object
```

<a id="sym-1668598"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 288 · function

```
enable_if<is_element_map<Type>,Type>::type boost::icl::operator &(Type object,const typename Type::key_object_type & operand)
```

AST · строки 288–291

```
290 Возвращает object &= operand
```

<a id="sym-1668599"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 295 · function

```
enable_if<is_element_map<Type>,Type>::type boost::icl::operator &(const typename Type::key_object_type & operand,Type object)
```

AST · строки 295–298

```
297 Возвращает object &= operand
```

<a id="sym-1668600"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 307 · function

```
enable_if<mpl::and_<is_element_map<Type>,is_total<Type>>,bool>::type boost::icl::intersects(const Type &,const CoType &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 307–310

```
309 Возвращает true
```

<a id="sym-1668601"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 316 · function

```
enable_if<mpl::and_<is_element_map<Type>,mpl::not_<is_total<Type>>>,bool>::type boost::icl::intersects(const Type & object,const typename Type::domain_type & operand)
```

Возвращает результат icl::contains с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает icl::contains(object, operand)
```

<a id="sym-1668602"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 325 · function

```
enable_if<mpl::and_<is_element_map<Type>,mpl::not_<is_total<Type>>>,bool>::type boost::icl::intersects(const Type & object,const typename Type::set_type & operand)
```

AST · строки 325–331

```
327 Если (object.iterative_size() < operand.iterative_size())
328   Возвращает Map::intersects(object, operand)
329 Иначе
330   Возвращает Map::intersects(operand, object)
```

<a id="sym-1668603"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 337 · function

```
enable_if<mpl::and_<is_element_map<Type>,mpl::not_<is_total<Type>>>,bool>::type boost::icl::intersects(const Type & object,const typename Type::element_type & operand)
```

AST · строки 337–342

```
339 Объявляет — Type intersection;
340 Вызывает icl::add_intersection(intersection, object, operand)
341 Возвращает !intersection.empty()
```

<a id="sym-1668604"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 348 · function

```
enable_if<mpl::and_<is_element_map<Type>,mpl::not_<is_total<Type>>>,bool>::type boost::icl::intersects(const Type & object,const Type & operand)
```

AST · строки 348–354

```
350 Если (object.iterative_size() < operand.iterative_size())
351   Возвращает Map::intersects(object, operand)
352 Иначе
353   Возвращает Map::intersects(operand, object)
```

<a id="sym-1668605"></a>

## boost::icl::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 361 · function

```
enable_if<is_element_map<Type>,Type>::type & boost::icl::flip(Type & object,const typename Type::element_type & operand)
```

Возвращает результат object.flip с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает object.flip(operand)
```

<a id="sym-1668606"></a>

## boost::icl::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 371 · function

```
enable_if<mpl::and_<is_element_map<Type>,is_total<Type>,absorbs_identities<Type>>,Type>::type & boost::icl::operator ^=(Type & object,const CoType &)
```

AST · строки 371–375

```
373 Вызывает icl::clear(object)
374 Возвращает object
```

<a id="sym-1668607"></a>

## boost::icl::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 382 · function

```
boost::icl::operator ^=(Type & object,const typename Type::element_type & operand)
```

Возвращает результат object.flip с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает object.flip(operand)
```

<a id="sym-1668608"></a>

## boost::icl::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 392 · function

```
boost::icl::operator ^=(Type & object,const Type & operand)
```

AST с фрагментами · строки 392–401

```
394 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, it_, operand)
395 Вызывает icl::flip(object, *it_)
397 Фрагмент с неоднозначным синтаксисом — ICL_FORALL(typename Type, it2_, object) (*it2_).
398 Записывает в second значение identity_element<typename Type::codomain_type>::value()
400 Возвращает object
```

<a id="sym-1668609"></a>

## boost::icl::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 408 · function

```
enable_if<mpl::and_<is_element_map<Type>,mpl::not_<is_total<Type>>>,Type>::type & boost::icl::operator ^=(Type & object,const typename Type::element_type & operand)
```

Возвращает результат icl::flip с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает icl::flip(object, operand)
```

<a id="sym-1668610"></a>

## boost::icl::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 417 · function

```
enable_if<mpl::and_<is_element_map<Type>,mpl::not_<is_total<Type>>>,Type>::type & boost::icl::operator ^=(Type & object,const Type & operand)
```

AST · строки 417–425

```
419 Операция — typedef typename Type::const_iterator const_iterator;
420 Объявляет — const_iterator it_ = operand.begin();
421 Цикл с условием — while(it_ != operand.end())
422   Вызывает icl::flip(object, *it_++)
424 Возвращает object
```

<a id="sym-1668611"></a>

## boost::icl::domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 434 · function

```
enable_if<is_element_map<Type>,typename Type::set_type>::type & boost::icl::domain(typename Type::set_type & domain_set,const Type & object)
```

AST · строки 434–442

```
436 Объявляет — typename Type::set_type::iterator prior_ = domain_set.end();
437 Объявляет — typename Type::const_iterator it_ = object.begin();
438 Цикл с условием — while(it_ != object.end())
439   Записывает в prior_ значение domain_set.insert(prior_, (*it_++).first)
441 Возвращает domain_set
```

<a id="sym-1668612"></a>

## boost::icl::absorb_identities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 450 · function

```
enable_if<mpl::and_<is_element_map<Type>,absorbs_identities<Type>>,Type>::type & boost::icl::absorb_identities(Type & object)
```

AST · строки 450–454

```
452 Операция — typedef typename Type::element_type element_type;
453 Возвращает icl::erase_if(content_is_identity_element<element_type>(), object)
```

<a id="sym-1668613"></a>

## boost::icl::absorb_identities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 460 · function

```
enable_if<mpl::and_<is_element_map<Type>,mpl::not_<absorbs_identities<Type>>>,Type>::type & boost::icl::absorb_identities(Type &)
```

AST · строки 460–460

```
460 Пустое тело функции.
```

<a id="sym-1668614"></a>

## boost::icl::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_map.hpp, строка 467 · function

```
enable_if<is_element_map<Type>,std::basic_ostream<CharType,CharTraits>>::type & boost::icl::operator <<(std::basic_ostream<CharType,CharTraits> & stream,const Type & object)
```

AST с фрагментами · строки 467–474

```
469 Операция — stream << "{"
470 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, it, object)
471 Операция — stream << "(" << it->first << "->" << it->second << ")"
473 Возвращает stream << "}"
```

<a id="sym-1668615"></a>

## boost::icl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_set.hpp, строка 29 · function

```
enable_if<is_element_set<Type>,Type>::type & boost::icl::add(Type & object,const typename Type::value_type & operand)
```

AST · строки 29–33

```
31 Вызывает object.insert(operand)
32 Возвращает object
```

<a id="sym-1668616"></a>

## boost::icl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_set.hpp, строка 39 · function

```
enable_if<is_element_set<Type>,typename Type::iterator>::type boost::icl::add(Type & object,typename Type::iterator prior,const typename Type::value_type & operand)
```

Возвращает результат object.insert с аргументами prior, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–43

```
42 Возвращает object.insert(prior, operand)
```

<a id="sym-1668617"></a>

## boost::icl::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_set.hpp, строка 52 · function

```
enable_if<is_element_set<Type>,Type>::type & boost::icl::subtract(Type & object,const typename Type::value_type & operand)
```

AST · строки 52–56

```
54 Вызывает object.erase(operand)
55 Возвращает object
```

<a id="sym-1668618"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_set.hpp, строка 64 · function

```
enable_if<is_element_set<Type>,bool>::type boost::icl::intersects(const Type & object,const typename Type::key_type & operand)
```

AST · строки 64–67

```
66 Возвращает !(object.find(operand) == object.end())
```

<a id="sym-1668619"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_set.hpp, строка 71 · function

```
enable_if<is_element_set<Type>,bool>::type boost::icl::intersects(const Type & object,const Type & operand)
```

AST · строки 71–77

```
73 Если (iterative_size(object) < iterative_size(operand))
74   Возвращает Set::intersects(object, operand)
75 Иначе
76   Возвращает Set::intersects(operand, object)
```

<a id="sym-1668620"></a>

## boost::icl::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_set.hpp, строка 84 · function

```
enable_if<is_element_set<Type>,Type>::type & boost::icl::flip(Type & object,const typename Type::value_type & operand)
```

AST · строки 84–92

```
86 Операция — typedef typename Type::iterator iterator;
87 Объявляет — std::pair<iterator,bool> insertion = object.insert(operand);
88 Если (!insertion.second)
89   Вызывает object.erase(insertion.first)
91 Возвращает object
```

<a id="sym-1668621"></a>

## boost::icl::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_set.hpp, строка 96 · function

```
enable_if<is_element_set<Type>,Type>::type & boost::icl::operator ^=(Type & object,const typename Type::element_type & operand)
```

Возвращает результат icl::flip с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает icl::flip(object, operand)
```

<a id="sym-1668622"></a>

## boost::icl::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_set.hpp, строка 105 · function

```
enable_if<is_element_set<Type>,Type>::type & boost::icl::operator ^=(Type & object,const Type & operand)
```

AST · строки 105–113

```
107 Операция — typedef typename Type::const_iterator const_iterator;
108 Объявляет — const_iterator it_ = operand.begin();
109 Цикл с условием — while(it_ != operand.end())
110   Вызывает icl::flip(object, *it_++)
112 Возвращает object
```

<a id="sym-1668623"></a>

## boost::icl::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_set.hpp, строка 120 · function

```
enable_if<is_element_set<Type>,std::basic_ostream<CharType,CharTraits>>::type & boost::icl::operator <<(std::basic_ostream<CharType,CharTraits> & stream,const Type & object)
```

AST с фрагментами · строки 120–127

```
122 Операция — stream << "{"
123 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, it, object)
124 Операция — stream << (*it) << " "
126 Возвращает stream << "}"
```

<a id="sym-1668624"></a>

## boost::icl::co_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/element_set_value.hpp, строка 21 · function

```
enable_if<is_element_set<Type>,const typename Type::key_type>::type & boost::icl::co_value(Iterator it_)
```

AST · строки 21–24

```
23 Возвращает *it_
```

<a id="sym-1668625"></a>

## boost::icl::domain_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 43 · function

```
enable_if<is_interval<Type>,bool>::type boost::icl::domain_less(const typename interval_traits<Type>::domain_type & left,const typename interval_traits<Type>::domain_type & right)
```

AST с фрагментами · строки 43–47

```
46 Возвращает typename interval_traits<Type>::domain_compare()(left, right)
```

<a id="sym-1668626"></a>

## boost::icl::domain_less_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 51 · function

```
enable_if<is_interval<Type>,bool>::type boost::icl::domain_less_equal(const typename interval_traits<Type>::domain_type & left,const typename interval_traits<Type>::domain_type & right)
```

AST с фрагментами · строки 51–55

```
54 Возвращает !(typename interval_traits<Type>::domain_compare()(right, left))
```

<a id="sym-1668627"></a>

## boost::icl::domain_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 59 · function

```
enable_if<is_interval<Type>,bool>::type boost::icl::domain_equal(const typename interval_traits<Type>::domain_type & left,const typename interval_traits<Type>::domain_type & right)
```

AST · строки 59–64

```
62 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
63 Возвращает !(domain_compare()(left, right)) && !(domain_compare()(right, left))
```

<a id="sym-1668628"></a>

## boost::icl::domain_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 69 · function

```
enable_if<is_interval<Type>,typename interval_traits<Type>::domain_type>::type boost::icl::domain_next(const typename interval_traits<Type>::domain_type value)
```

AST · строки 69–74

```
71 Операция — typedef typename interval_traits<Type>::domain_type domain_type;
72 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
73 Возвращает icl::successor<domain_type,domain_compare>::apply(value)
```

<a id="sym-1668629"></a>

## boost::icl::domain_prior

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 79 · function

```
enable_if<is_interval<Type>,typename interval_traits<Type>::domain_type>::type boost::icl::domain_prior(const typename interval_traits<Type>::domain_type value)
```

AST · строки 79–84

```
81 Операция — typedef typename interval_traits<Type>::domain_type domain_type;
82 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
83 Возвращает icl::predecessor<domain_type,domain_compare>::apply(value)
```

<a id="sym-1668630"></a>

## boost::icl::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 96 · function

```
enable_if<mpl::and_<is_static_right_open<Type>,is_discrete<typename interval_traits<Type>::domain_type>>,Type>::type boost::icl::singleton(const typename interval_traits<Type>::domain_type & value)
```

AST · строки 96–100

```
99 Возвращает interval_traits<Type>::construct(value, domain_next<Type>(value))
```

<a id="sym-1668631"></a>

## boost::icl::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 109 · function

```
enable_if<mpl::and_<is_static_left_open<Type>,is_discrete<typename interval_traits<Type>::domain_type>>,Type>::type boost::icl::singleton(const typename interval_traits<Type>::domain_type & value)
```

AST · строки 109–119

```
112 Операция — typedef typename interval_traits<Type>::domain_type domain_type;
113 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
114 Вызывает BOOST_ASSERT((numeric_minimum<domain_type, domain_compare, is_numeric<domain_type>::value> ::is_less_than(value) ))
116 Вызывает boost::ignore_unused<domain_type, domain_compare>()
118 Возвращает interval_traits<Type>::construct(domain_prior<Type>(value), value)
```

<a id="sym-1668632"></a>

## boost::icl::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 123 · function

```
enable_if<is_discrete_static_open<Type>,Type>::type boost::icl::singleton(const typename interval_traits<Type>::domain_type & value)
```

AST · строки 123–134

```
126 Операция — typedef typename interval_traits<Type>::domain_type domain_type;
127 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
128 Вызывает BOOST_ASSERT((numeric_minimum<domain_type, domain_compare, is_numeric<domain_type>::value> ::is_less_than(value)))
130 Вызывает boost::ignore_unused<domain_type, domain_compare>()
132 Возвращает interval_traits<Type>::construct( domain_prior<Type>(value) , domain_next<Type>(value))
```

<a id="sym-1668633"></a>

## boost::icl::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 138 · function

```
enable_if<is_discrete_static_closed<Type>,Type>::type boost::icl::singleton(const typename interval_traits<Type>::domain_type & value)
```

AST · строки 138–142

```
141 Возвращает interval_traits<Type>::construct(value, value)
```

<a id="sym-1668634"></a>

## boost::icl::singleton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 146 · function

```
enable_if<has_dynamic_bounds<Type>,Type>::type boost::icl::singleton(const typename interval_traits<Type>::domain_type & value)
```

AST · строки 146–149

```
148 Возвращает dynamic_interval_traits<Type>::construct(value, value, interval_bounds::closed())
```

<a id="sym-1668635"></a>

## boost::icl::detail::unit_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 169 · function

```
boost::icl::detail::unit_trail(const typename interval_traits<Type>::domain_type & value)
```

AST · строки 169–172

```
171 Возвращает interval_traits<Type>::construct(value, domain_next<Type>(value))
```

<a id="sym-1668636"></a>

## boost::icl::detail::unit_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 181 · function

```
boost::icl::detail::unit_trail(const typename interval_traits<Type>::domain_type & value)
```

AST · строки 181–190

```
183 Операция — typedef typename interval_traits<Type>::domain_type domain_type;
184 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
185 Вызывает BOOST_ASSERT((numeric_minimum<domain_type, domain_compare, is_numeric<domain_type>::value> ::is_less_than(value) ))
187 Вызывает boost::ignore_unused<domain_type, domain_compare>()
189 Возвращает interval_traits<Type>::construct(domain_prior<Type>(value), value)
```

<a id="sym-1668637"></a>

## boost::icl::detail::unit_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 199 · function

```
enable_if<mpl::and_<is_static_open<Type>,is_discrete<typename interval_traits<Type>::domain_type>>,Type>::type boost::icl::detail::unit_trail(const typename interval_traits<Type>::domain_type & value)
```

AST · строки 199–209

```
201 Операция — typedef typename interval_traits<Type>::domain_type domain_type;
202 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
203 Вызывает BOOST_ASSERT((numeric_minimum<domain_type, domain_compare, is_numeric<domain_type>::value> ::is_less_than(value)))
205 Вызывает boost::ignore_unused<domain_type, domain_compare>()
207 Возвращает interval_traits<Type>::construct( domain_prior<Type>(value) , domain_next<Type>(value))
```

<a id="sym-1668638"></a>

## boost::icl::detail::unit_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 218 · function

```
enable_if<mpl::and_<is_static_closed<Type>,is_discrete<typename interval_traits<Type>::domain_type>>,Type>::type boost::icl::detail::unit_trail(const typename interval_traits<Type>::domain_type & value)
```

AST · строки 218–221

```
220 Возвращает interval_traits<Type>::construct(value, value)
```

<a id="sym-1668639"></a>

## boost::icl::detail::unit_trail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 230 · function

```
enable_if<has_dynamic_bounds<Type>,Type>::type boost::icl::detail::unit_trail(const typename interval_traits<Type>::domain_type & value)
```

AST · строки 230–233

```
232 Возвращает dynamic_interval_traits<Type>::construct(value, value, interval_bounds::closed())
```

<a id="sym-1668640"></a>

## boost::icl::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 242 · function

```
enable_if<has_static_bounds<Type>,Type>::type boost::icl::construct(const typename interval_traits<Type>::domain_type & low,const typename interval_traits<Type>::domain_type & up)
```

AST · строки 242–246

```
245 Возвращает interval_traits<Type>::construct(low, up)
```

<a id="sym-1668641"></a>

## boost::icl::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 250 · function

```
enable_if<has_dynamic_bounds<Type>,Type>::type boost::icl::construct(const typename interval_traits<Type>::domain_type & low,const typename interval_traits<Type>::domain_type & up,interval_bounds bounds=interval_bounds::right_open ())
```

AST · строки 250–255

```
254 Возвращает dynamic_interval_traits<Type>::construct(low, up, bounds)
```

<a id="sym-1668642"></a>

## boost::icl::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 261 · function

```
enable_if<has_dynamic_bounds<Type>,Type>::type boost::icl::construct(const typename Type::bounded_domain_type & low,const typename Type::bounded_domain_type & up)
```

AST · строки 261–265

```
264 Возвращает dynamic_interval_traits<Type>::construct_bounded(low, up)
```

<a id="sym-1668643"></a>

## boost::icl::span

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 269 · function

```
enable_if<is_interval<Type>,Type>::type boost::icl::span(const typename interval_traits<Type>::domain_type & left,const typename interval_traits<Type>::domain_type & right)
```

AST · строки 269–277

```
272 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
273 Если (domain_compare()(left,right))
274   Возвращает construct<Type>(left, right)
275 Иначе
276   Возвращает construct<Type>(right, left)
```

<a id="sym-1668644"></a>

## boost::icl::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 283 · function

```
enable_if<is_static_right_open<Type>,Type>::type boost::icl::hull(const typename interval_traits<Type>::domain_type & left,const typename interval_traits<Type>::domain_type & right)
```

AST · строки 283–291

```
286 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
287 Если (domain_compare()(left,right))
288   Возвращает construct<Type>(left, domain_next<Type>(right))
289 Иначе
290   Возвращает construct<Type>(right, domain_next<Type>(left))
```

<a id="sym-1668645"></a>

## boost::icl::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 295 · function

```
enable_if<is_static_left_open<Type>,Type>::type boost::icl::hull(const typename interval_traits<Type>::domain_type & left,const typename interval_traits<Type>::domain_type & right)
```

AST · строки 295–314

```
298 Операция — typedef typename interval_traits<Type>::domain_type domain_type;
299 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
300 Вызывает boost::ignore_unused<domain_type>()
302 Если (domain_compare()(left,right))
304   Вызывает BOOST_ASSERT((numeric_minimum<domain_type, domain_compare, is_numeric<domain_type>::value> ::is_less_than(left) ))
306   Возвращает construct<Type>(domain_prior<Type>(left), right)
308 Иначе
310   Вызывает BOOST_ASSERT((numeric_minimum<domain_type, domain_compare, is_numeric<domain_type>::value> ::is_less_than(right) ))
312   Возвращает construct<Type>(domain_prior<Type>(right), left)
```

<a id="sym-1668646"></a>

## boost::icl::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 318 · function

```
enable_if<is_static_closed<Type>,Type>::type boost::icl::hull(const typename interval_traits<Type>::domain_type & left,const typename interval_traits<Type>::domain_type & right)
```

AST · строки 318–326

```
321 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
322 Если (domain_compare()(left,right))
323   Возвращает construct<Type>(left, right)
324 Иначе
325   Возвращает construct<Type>(right, left)
```

<a id="sym-1668647"></a>

## boost::icl::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 330 · function

```
enable_if<is_static_open<Type>,Type>::type boost::icl::hull(const typename interval_traits<Type>::domain_type & left,const typename interval_traits<Type>::domain_type & right)
```

AST · строки 330–351

```
333 Операция — typedef typename interval_traits<Type>::domain_type domain_type;
334 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
335 Вызывает boost::ignore_unused<domain_type>()
337 Если (domain_compare()(left,right))
339   Вызывает BOOST_ASSERT((numeric_minimum<domain_type, domain_compare, is_numeric<domain_type>::value> ::is_less_than(left) ))
341   Возвращает construct<Type>( domain_prior<Type>(left) , domain_next<Type>(right))
344 Иначе
346   Вызывает BOOST_ASSERT((numeric_minimum<domain_type, domain_compare, is_numeric<domain_type>::value> ::is_less_than(right) ))
348   Возвращает construct<Type>( domain_prior<Type>(right) , domain_next<Type>(left))
```

<a id="sym-1668648"></a>

## boost::icl::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 355 · function

```
enable_if<has_dynamic_bounds<Type>,Type>::type boost::icl::hull(const typename interval_traits<Type>::domain_type & left,const typename interval_traits<Type>::domain_type & right)
```

AST · строки 355–363

```
358 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
359 Если (domain_compare()(left,right))
360   Возвращает construct<Type>(left, right, interval_bounds::closed())
361 Иначе
362   Возвращает construct<Type>(right, left, interval_bounds::closed())
```

<a id="sym-1668649"></a>

## boost::icl::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 372 · function

```
enable_if<is_interval<Type>,typename interval_traits<Type>::domain_type>::type boost::icl::lower(const Type & object)
```

AST · строки 372–375

```
374 Возвращает interval_traits<Type>::lower(object)
```

<a id="sym-1668650"></a>

## boost::icl::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 380 · function

```
enable_if<is_interval<Type>,typename interval_traits<Type>::domain_type>::type boost::icl::upper(const Type & object)
```

AST · строки 380–383

```
382 Возвращает interval_traits<Type>::upper(object)
```

<a id="sym-1668651"></a>

## boost::icl::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 391 · function

```
enable_if<mpl::or_<is_static_right_open<Type>,is_static_closed<Type>>,typename interval_traits<Type>::domain_type>::type boost::icl::first(const Type & object)
```

Возвращает результат lower с аргументами object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает lower(object)
```

<a id="sym-1668652"></a>

## boost::icl::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 401 · function

```
boost::icl::first(const Type & object)
```

AST · строки 401–404

```
403 Возвращает domain_next<Type>(lower(object))
```

<a id="sym-1668653"></a>

## boost::icl::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 409 · function

```
enable_if<is_discrete_interval<Type>,typename interval_traits<Type>::domain_type>::type boost::icl::first(const Type & object)
```

AST · строки 409–414

```
411 Возвращает is_left_closed(object.bounds()) ? lower(object) : domain_next<Type>(lower(object))
```

<a id="sym-1668654"></a>

## boost::icl::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 421 · function

```
enable_if<mpl::or_<is_static_left_open<Type>,is_static_closed<Type>>,typename interval_traits<Type>::domain_type>::type boost::icl::last(const Type & object)
```

Возвращает результат upper с аргументами object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает upper(object)
```

<a id="sym-1668655"></a>

## boost::icl::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 431 · function

```
boost::icl::last(const Type & object)
```

AST · строки 431–440

```
433 Операция — typedef typename interval_traits<Type>::domain_type domain_type;
434 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
435 Вызывает BOOST_ASSERT((numeric_minimum<domain_type, domain_compare, is_numeric<domain_type>::value> ::is_less_than(upper(object)) ))
437 Вызывает boost::ignore_unused<domain_type, domain_compare>()
439 Возвращает domain_prior<Type>(upper(object))
```

<a id="sym-1668656"></a>

## boost::icl::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 445 · function

```
enable_if<is_discrete_interval<Type>,typename interval_traits<Type>::domain_type>::type boost::icl::last(const Type & object)
```

AST · строки 445–456

```
447 Операция — typedef typename interval_traits<Type>::domain_type domain_type;
448 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
449 Вызывает BOOST_ASSERT((numeric_minimum<domain_type, domain_compare, is_numeric<domain_type>::value> ::is_less_than_or(upper(object), is_right_closed(object.bounds())) ))
451 Вызывает boost::ignore_unused<domain_type, domain_compare>()
453 Возвращает is_right_closed(object.bounds()) ? upper(object) : domain_prior<Type>(upper(object))
```

<a id="sym-1668657"></a>

## boost::icl::last_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 464 · function

```
boost::icl::last_next(const Type & object)
```

AST · строки 464–467

```
466 Возвращает domain_next<Type>(upper(object))
```

<a id="sym-1668658"></a>

## boost::icl::last_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 474 · function

```
boost::icl::last_next(const Type & object)
```

Возвращает результат upper с аргументами object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–478

```
477 Возвращает upper(object)
```

<a id="sym-1668659"></a>

## boost::icl::last_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 483 · function

```
enable_if<is_discrete_interval<Type>,typename interval_traits<Type>::domain_type>::type boost::icl::last_next(const Type & object)
```

AST · строки 483–488

```
485 Возвращает is_right_closed(object.bounds()) ? domain_next<Type>(upper(object)): upper(object)
```

<a id="sym-1668660"></a>

## boost::icl::bounded_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 494 · function

```
enable_if<has_dynamic_bounds<Type>,typename Type::bounded_domain_type>::type boost::icl::bounded_lower(const Type & object)
```

AST с фрагментами · строки 494–498

```
496 Возвращает typename Type::bounded_domain_type(lower(object), object.bounds().left())
```

<a id="sym-1668661"></a>

## boost::icl::reverse_bounded_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 503 · function

```
enable_if<has_dynamic_bounds<Type>,typename Type::bounded_domain_type>::type boost::icl::reverse_bounded_lower(const Type & object)
```

AST с фрагментами · строки 503–508

```
505 Возвращает typename Type::bounded_domain_type(lower(object), object.bounds().reverse_left())
```

<a id="sym-1668662"></a>

## boost::icl::bounded_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 513 · function

```
enable_if<has_dynamic_bounds<Type>,typename Type::bounded_domain_type>::type boost::icl::bounded_upper(const Type & object)
```

AST с фрагментами · строки 513–518

```
515 Возвращает typename Type::bounded_domain_type(upper(object), object.bounds().right())
```

<a id="sym-1668663"></a>

## boost::icl::reverse_bounded_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 523 · function

```
enable_if<has_dynamic_bounds<Type>,typename Type::bounded_domain_type>::type boost::icl::reverse_bounded_upper(const Type & object)
```

AST с фрагментами · строки 523–528

```
525 Возвращает typename Type::bounded_domain_type(upper(object), object.bounds().reverse_right())
```

<a id="sym-1668664"></a>

## boost::icl::bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 533 · function

```
enable_if<has_dynamic_bounds<Type>,interval_bounds>::type boost::icl::bounds(const Type & object)
```

Возвращает результат object.bounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–536

```
535 Возвращает object.bounds()
```

<a id="sym-1668665"></a>

## boost::icl::bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 540 · function

```
enable_if<has_static_bounds<Type>,interval_bounds>::type boost::icl::bounds(const Type &)
```

Возвращает результат interval_bounds с аргументами interval_bound_type<Type>::value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает interval_bounds(interval_bound_type<Type>::value)
```

<a id="sym-1668666"></a>

## boost::icl::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 552 · function

```
boost::enable_if<is_asymmetric_interval<Type>,bool>::type boost::icl::is_empty(const Type & object)
```

AST · строки 552–555

```
554 Возвращает domain_less_equal<Type>(upper(object), lower(object))
```

<a id="sym-1668667"></a>

## boost::icl::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 559 · function

```
boost::enable_if<is_static_closed<Type>,bool>::type boost::icl::is_empty(const Type & object)
```

AST · строки 559–562

```
561 Возвращает domain_less<Type>(upper(object), lower(object))
```

<a id="sym-1668668"></a>

## boost::icl::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 566 · function

```
boost::enable_if<is_static_open<Type>,bool>::type boost::icl::is_empty(const Type & object)
```

AST · строки 566–570

```
568 Возвращает domain_less_equal<Type>(upper(object), lower(object) ) || domain_less_equal<Type>(upper(object), domain_next<Type>(lower(object)))
```

<a id="sym-1668669"></a>

## boost::icl::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 574 · function

```
boost::enable_if<is_discrete_interval<Type>,bool>::type boost::icl::is_empty(const Type & object)
```

AST · строки 574–583

```
576 Если (object.bounds() == interval_bounds::closed())
577   Возвращает domain_less<Type>(upper(object), lower(object))
578 Иначе
578   Если (object.bounds() == interval_bounds::open())
579     Возвращает domain_less_equal<Type>(upper(object), lower(object) ) || domain_less_equal<Type>(upper(object), domain_next<Type>(lower(object)))
581   Иначе
582     Возвращает domain_less_equal<Type>(upper(object), lower(object))
```

<a id="sym-1668670"></a>

## boost::icl::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 587 · function

```
boost::enable_if<is_continuous_interval<Type>,bool>::type boost::icl::is_empty(const Type & object)
```

AST · строки 587–592

```
589 Возвращает domain_less<Type>(upper(object), lower(object)) || ( domain_equal<Type>(upper(object), lower(object)) && object.bounds() != interval_bounds::closed() )
```

<a id="sym-1668671"></a>

## boost::icl::exclusive_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 602 · function

```
boost::enable_if<is_asymmetric_interval<Type>,bool>::type boost::icl::exclusive_less(const Type & left,const Type & right)
```

AST · строки 602–606

```
604 Возвращает icl::is_empty(left) || icl::is_empty(right) || domain_less_equal<Type>(upper(left), lower(right))
```

<a id="sym-1668672"></a>

## boost::icl::exclusive_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 610 · function

```
boost::enable_if<is_discrete_interval<Type>,bool>::type boost::icl::exclusive_less(const Type & left,const Type & right)
```

AST · строки 610–614

```
612 Возвращает icl::is_empty(left) || icl::is_empty(right) || domain_less<Type>(last(left), first(right))
```

<a id="sym-1668673"></a>

## boost::icl::exclusive_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 619 · function

```
boost::enable_if<has_symmetric_bounds<Type>,bool>::type boost::icl::exclusive_less(const Type & left,const Type & right)
```

AST · строки 619–623

```
621 Возвращает icl::is_empty(left) || icl::is_empty(right) || domain_less<Type>(last(left), first(right))
```

<a id="sym-1668674"></a>

## boost::icl::exclusive_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 627 · function

```
boost::enable_if<is_continuous_interval<Type>,bool>::type boost::icl::exclusive_less(const Type & left,const Type & right)
```

AST · строки 627–633

```
629 Возвращает icl::is_empty(left) || icl::is_empty(right) || domain_less<Type>(upper(left), lower(right)) || ( domain_equal<Type>(upper(left), lower(right)) && inner_bounds(left,right) != interval_bounds::open() )
```

<a id="sym-1668675"></a>

## boost::icl::lower_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 639 · function

```
boost::enable_if<has_static_bounds<Type>,bool>::type boost::icl::lower_less(const Type & left,const Type & right)
```

AST · строки 639–642

```
641 Возвращает domain_less<Type>(lower(left), lower(right))
```

<a id="sym-1668676"></a>

## boost::icl::lower_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 646 · function

```
boost::enable_if<is_discrete_interval<Type>,bool>::type boost::icl::lower_less(const Type & left,const Type & right)
```

AST · строки 646–649

```
648 Возвращает domain_less<Type>(first(left), first(right))
```

<a id="sym-1668677"></a>

## boost::icl::lower_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 653 · function

```
boost::enable_if<is_continuous_interval<Type>,bool>::type boost::icl::lower_less(const Type & left,const Type & right)
```

AST · строки 653–659

```
655 Если (left_bounds(left,right) == interval_bounds::right_open())
656   Возвращает domain_less_equal<Type>(lower(left), lower(right))
657 Иначе
658   Возвращает domain_less<Type>(lower(left), lower(right))
```

<a id="sym-1668678"></a>

## boost::icl::upper_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 665 · function

```
boost::enable_if<has_static_bounds<Type>,bool>::type boost::icl::upper_less(const Type & left,const Type & right)
```

AST · строки 665–668

```
667 Возвращает domain_less<Type>(upper(left), upper(right))
```

<a id="sym-1668679"></a>

## boost::icl::upper_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 672 · function

```
boost::enable_if<is_discrete_interval<Type>,bool>::type boost::icl::upper_less(const Type & left,const Type & right)
```

AST · строки 672–675

```
674 Возвращает domain_less<Type>(last(left), last(right))
```

<a id="sym-1668680"></a>

## boost::icl::upper_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 679 · function

```
boost::enable_if<is_continuous_interval<Type>,bool>::type boost::icl::upper_less(const Type & left,const Type & right)
```

AST · строки 679–685

```
681 Если (right_bounds(left,right) == interval_bounds::left_open())
682   Возвращает domain_less_equal<Type>(upper(left), upper(right))
683 Иначе
684   Возвращает domain_less<Type>(upper(left), upper(right))
```

<a id="sym-1668681"></a>

## boost::icl::lower_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 691 · function

```
boost::enable_if<has_dynamic_bounds<Type>,typename Type::bounded_domain_type>::type boost::icl::lower_min(const Type & left,const Type & right)
```

AST · строки 691–694

```
693 Возвращает lower_less(left, right) ? bounded_lower(left) : bounded_lower(right)
```

<a id="sym-1668682"></a>

## boost::icl::lower_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 700 · function

```
boost::enable_if<has_dynamic_bounds<Type>,typename Type::bounded_domain_type>::type boost::icl::lower_max(const Type & left,const Type & right)
```

AST · строки 700–703

```
702 Возвращает lower_less(left, right) ? bounded_lower(right) : bounded_lower(left)
```

<a id="sym-1668683"></a>

## boost::icl::upper_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 709 · function

```
boost::enable_if<has_dynamic_bounds<Type>,typename Type::bounded_domain_type>::type boost::icl::upper_max(const Type & left,const Type & right)
```

AST · строки 709–712

```
711 Возвращает upper_less(left, right) ? bounded_upper(right) : bounded_upper(left)
```

<a id="sym-1668684"></a>

## boost::icl::upper_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 718 · function

```
boost::enable_if<has_dynamic_bounds<Type>,typename Type::bounded_domain_type>::type boost::icl::upper_min(const Type & left,const Type & right)
```

AST · строки 718–721

```
720 Возвращает upper_less(left, right) ? bounded_upper(left) : bounded_upper(right)
```

<a id="sym-1668685"></a>

## boost::icl::lower_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 727 · function

```
boost::enable_if<is_asymmetric_interval<Type>,bool>::type boost::icl::lower_equal(const Type & left,const Type & right)
```

AST · строки 727–730

```
729 Возвращает domain_equal<Type>(lower(left), lower(right))
```

<a id="sym-1668686"></a>

## boost::icl::lower_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 734 · function

```
boost::enable_if<has_symmetric_bounds<Type>,bool>::type boost::icl::lower_equal(const Type & left,const Type & right)
```

AST · строки 734–737

```
736 Возвращает domain_equal<Type>(first(left), first(right))
```

<a id="sym-1668687"></a>

## boost::icl::lower_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 741 · function

```
boost::enable_if<is_discrete_interval<Type>,bool>::type boost::icl::lower_equal(const Type & left,const Type & right)
```

AST · строки 741–744

```
743 Возвращает domain_equal<Type>(first(left), first(right))
```

<a id="sym-1668688"></a>

## boost::icl::lower_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 748 · function

```
boost::enable_if<is_continuous_interval<Type>,bool>::type boost::icl::lower_equal(const Type & left,const Type & right)
```

AST · строки 748–752

```
750 Возвращает (left.bounds().left()==right.bounds().left()) && domain_equal<Type>(lower(left), lower(right))
```

<a id="sym-1668689"></a>

## boost::icl::upper_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 758 · function

```
boost::enable_if<is_asymmetric_interval<Type>,bool>::type boost::icl::upper_equal(const Type & left,const Type & right)
```

AST · строки 758–761

```
760 Возвращает domain_equal<Type>(upper(left), upper(right))
```

<a id="sym-1668690"></a>

## boost::icl::upper_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 765 · function

```
boost::enable_if<has_symmetric_bounds<Type>,bool>::type boost::icl::upper_equal(const Type & left,const Type & right)
```

AST · строки 765–768

```
767 Возвращает domain_equal<Type>(last(left), last(right))
```

<a id="sym-1668691"></a>

## boost::icl::upper_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 772 · function

```
boost::enable_if<is_discrete_interval<Type>,bool>::type boost::icl::upper_equal(const Type & left,const Type & right)
```

AST · строки 772–775

```
774 Возвращает domain_equal<Type>(last(left), last(right))
```

<a id="sym-1668692"></a>

## boost::icl::upper_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 779 · function

```
boost::enable_if<is_continuous_interval<Type>,bool>::type boost::icl::upper_equal(const Type & left,const Type & right)
```

AST · строки 779–783

```
781 Возвращает (left.bounds().right()==right.bounds().right()) && domain_equal<Type>(upper(left), upper(right))
```

<a id="sym-1668693"></a>

## boost::icl::lower_less_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 788 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::lower_less_equal(const Type & left,const Type & right)
```

AST · строки 788–791

```
790 Возвращает lower_less(left,right) || lower_equal(left,right)
```

<a id="sym-1668694"></a>

## boost::icl::upper_less_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 795 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::upper_less_equal(const Type & left,const Type & right)
```

AST · строки 795–798

```
797 Возвращает upper_less(left,right) || upper_equal(left,right)
```

<a id="sym-1668695"></a>

## boost::icl::non_empty::exclusive_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 808 · function

```
boost::enable_if<is_asymmetric_interval<Type>,bool>::type boost::icl::non_empty::exclusive_less(const Type & left,const Type & right)
```

AST · строки 808–812

```
810 Вызывает BOOST_ASSERT(!(icl::is_empty(left) || icl::is_empty(right)))
811 Возвращает domain_less_equal<Type>(upper(left), lower(right))
```

<a id="sym-1668696"></a>

## boost::icl::non_empty::exclusive_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 816 · function

```
boost::enable_if<is_discrete_interval<Type>,bool>::type boost::icl::non_empty::exclusive_less(const Type & left,const Type & right)
```

AST · строки 816–820

```
818 Вызывает BOOST_ASSERT(!(icl::is_empty(left) || icl::is_empty(right)))
819 Возвращает domain_less<Type>(last(left), first(right))
```

<a id="sym-1668697"></a>

## boost::icl::non_empty::exclusive_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 825 · function

```
boost::enable_if<has_symmetric_bounds<Type>,bool>::type boost::icl::non_empty::exclusive_less(const Type & left,const Type & right)
```

AST · строки 825–829

```
827 Вызывает BOOST_ASSERT(!(icl::is_empty(left) || icl::is_empty(right)))
828 Возвращает domain_less<Type>(last(left), first(right))
```

<a id="sym-1668698"></a>

## boost::icl::non_empty::exclusive_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 833 · function

```
boost::enable_if<is_continuous_interval<Type>,bool>::type boost::icl::non_empty::exclusive_less(const Type & left,const Type & right)
```

AST · строки 833–839

```
835 Вызывает BOOST_ASSERT(!(icl::is_empty(left) || icl::is_empty(right)))
836 Возвращает domain_less <Type>(upper(left), lower(right)) || ( domain_equal<Type>(upper(left), lower(right)) && inner_bounds(left,right) != interval_bounds::open() )
```

<a id="sym-1668699"></a>

## boost::icl::non_empty::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 843 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::non_empty::contains(const Type & super,const Type & sub)
```

AST · строки 843–846

```
845 Возвращает lower_less_equal(super,sub) && upper_less_equal(sub,super)
```

<a id="sym-1668700"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 853 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::contains(const Type & super,const Type & sub)
```

AST · строки 853–856

```
855 Возвращает icl::is_empty(sub) || non_empty::contains(super, sub)
```

<a id="sym-1668701"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 860 · function

```
boost::enable_if<is_discrete_static<Type>,bool>::type boost::icl::contains(const Type & super,const typename interval_traits<Type>::domain_type & element)
```

AST · строки 860–864

```
862 Возвращает domain_less_equal<Type>(icl::first(super), element ) && domain_less_equal<Type>( element, icl::last(super))
```

<a id="sym-1668702"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 868 · function

```
boost::enable_if<is_continuous_left_open<Type>,bool>::type boost::icl::contains(const Type & super,const typename interval_traits<Type>::domain_type & element)
```

AST · строки 868–872

```
870 Возвращает domain_less <Type>(icl::lower(super), element ) && domain_less_equal<Type>( element, icl::upper(super))
```

<a id="sym-1668703"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 876 · function

```
boost::enable_if<is_continuous_right_open<Type>,bool>::type boost::icl::contains(const Type & super,const typename interval_traits<Type>::domain_type & element)
```

AST · строки 876–880

```
878 Возвращает domain_less_equal<Type>(icl::lower(super), element ) && domain_less <Type>( element, icl::upper(super))
```

<a id="sym-1668704"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 884 · function

```
boost::enable_if<has_dynamic_bounds<Type>,bool>::type boost::icl::contains(const Type & super,const typename interval_traits<Type>::domain_type & element)
```

AST · строки 884–894

```
886 Возвращает (is_left_closed(super.bounds()) ? domain_less_equal<Type>(lower(super), element) : domain_less<Type>(lower(super), element)) && (is_right_closed(super.bounds()) ? domain_less_equal<Type>(element, upper(super)) : domain_less<Type>(element, upper(super)))
```

<a id="sym-1668705"></a>

## boost::icl::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 899 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::within(const Type & sub,const Type & super)
```

Возвращает результат contains с аргументами super,sub. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 899–902

```
901 Возвращает contains(super,sub)
```

<a id="sym-1668706"></a>

## boost::icl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 907 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::operator ==(const Type & left,const Type & right)
```

AST · строки 907–911

```
909 Возвращает (icl::is_empty(left) && icl::is_empty(right)) || (lower_equal(left,right) && upper_equal(left,right))
```

<a id="sym-1668707"></a>

## boost::icl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 915 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::operator !=(const Type & left,const Type & right)
```

AST · строки 915–918

```
917 Возвращает !(left == right)
```

<a id="sym-1668708"></a>

## boost::icl::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 923 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::operator <(const Type & left,const Type & right)
```

AST · строки 923–928

```
925 Возвращает (!icl::is_empty(left) && !icl::is_empty(right)) && ( lower_less(left,right) || (lower_equal(left,right) && upper_less(left,right)) )
```

<a id="sym-1668709"></a>

## boost::icl::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 932 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::operator >(const Type & left,const Type & right)
```

Результат определяет оператор < для левого операнда right и правого операнда left.

AST · строки 932–935

```
934 Возвращает right < left
```

<a id="sym-1668710"></a>

## boost::icl::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 940 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::operator <=(const Type & left,const Type & right)
```

AST · строки 940–946

```
942 Если (icl::is_empty(left) || icl::is_empty(right))
943   Возвращает false
945 Возвращает !(left > right)
```

<a id="sym-1668711"></a>

## boost::icl::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 950 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::operator >=(const Type & left,const Type & right)
```

AST · строки 950–956

```
952 Если (icl::is_empty(left) || icl::is_empty(right))
953   Возвращает false
955 Возвращает !(left < right)
```

<a id="sym-1668712"></a>

## boost::icl::touches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 963 · function

```
boost::enable_if<is_asymmetric_interval<Type>,bool>::type boost::icl::touches(const Type & left,const Type & right)
```

AST · строки 963–966

```
965 Возвращает domain_equal<Type>(upper(left), lower(right))
```

<a id="sym-1668713"></a>

## boost::icl::touches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 970 · function

```
boost::enable_if<has_symmetric_bounds<Type>,bool>::type boost::icl::touches(const Type & left,const Type & right)
```

AST · строки 970–973

```
972 Возвращает domain_equal<Type>(last_next(left), first(right))
```

<a id="sym-1668714"></a>

## boost::icl::touches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 977 · function

```
boost::enable_if<is_discrete_interval<Type>,bool>::type boost::icl::touches(const Type & left,const Type & right)
```

AST · строки 977–980

```
979 Возвращает domain_equal<Type>(domain_next<Type>(last(left)), first(right))
```

<a id="sym-1668715"></a>

## boost::icl::touches

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 984 · function

```
boost::enable_if<is_continuous_interval<Type>,bool>::type boost::icl::touches(const Type & left,const Type & right)
```

AST · строки 984–988

```
986 Возвращает is_complementary(inner_bounds(left,right)) && domain_equal<Type>(upper(left), lower(right))
```

<a id="sym-1668716"></a>

## boost::icl::cardinality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 999 · function

```
boost::enable_if<is_continuous_interval<Type>,typename size_type_of<interval_traits<Type>>::type>::type boost::icl::cardinality(const Type & object)
```

AST · строки 999–1009

```
1001 Операция — typedef typename size_type_of<interval_traits<Type> >::type SizeT;
1002 Если (icl::is_empty(object))
1003   Возвращает icl::identity_element<SizeT>::value()
1004 Иначе
1004   Если ( object.bounds() == interval_bounds::closed() && domain_equal<Type>(lower(object), upper(object)))
1006     Возвращает icl::unit_element<SizeT>::value()
1007   Иначе
1008     Возвращает icl::infinity<SizeT>::value()
```

<a id="sym-1668717"></a>

## boost::icl::cardinality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1014 · function

```
boost::enable_if<is_discrete_interval<Type>,typename size_type_of<interval_traits<Type>>::type>::type boost::icl::cardinality(const Type & object)
```

AST · строки 1014–1019

```
1016 Операция — typedef typename size_type_of<interval_traits<Type> >::type SizeT;
1017 Возвращает icl::is_empty(object) ? identity_element<SizeT>::value() : static_cast<SizeT>(last_next(object) - first(object))
```

<a id="sym-1668718"></a>

## boost::icl::cardinality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1024 · function

```
boost::enable_if<is_continuous_asymmetric<Type>,typename size_type_of<interval_traits<Type>>::type>::type boost::icl::cardinality(const Type & object)
```

AST · строки 1024–1031

```
1026 Операция — typedef typename size_type_of<interval_traits<Type> >::type SizeT;
1027 Если (icl::is_empty(object))
1028   Возвращает icl::identity_element<SizeT>::value()
1029 Иначе
1030   Возвращает icl::infinity<SizeT>::value()
```

<a id="sym-1668719"></a>

## boost::icl::cardinality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1036 · function

```
boost::enable_if<is_discrete_asymmetric<Type>,typename size_type_of<interval_traits<Type>>::type>::type boost::icl::cardinality(const Type & object)
```

AST · строки 1036–1041

```
1038 Операция — typedef typename size_type_of<interval_traits<Type> >::type SizeT;
1039 Возвращает icl::is_empty(object) ? identity_element<SizeT>::value() : static_cast<SizeT>(last_next(object) - first(object))
```

<a id="sym-1668720"></a>

## boost::icl::cardinality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1046 · function

```
boost::enable_if<has_symmetric_bounds<Type>,typename size_type_of<interval_traits<Type>>::type>::type boost::icl::cardinality(const Type & object)
```

AST · строки 1046–1051

```
1048 Операция — typedef typename size_type_of<interval_traits<Type> >::type SizeT;
1049 Возвращает icl::is_empty(object) ? identity_element<SizeT>::value() : static_cast<SizeT>(last_next(object) - first(object))
```

<a id="sym-1668721"></a>

## boost::icl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1059 · function

```
enable_if<is_interval<Type>,typename size_type_of<interval_traits<Type>>::type>::type boost::icl::size(const Type & object)
```

Возвращает результат cardinality с аргументами object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1059–1062

```
1061 Возвращает cardinality(object)
```

<a id="sym-1668722"></a>

## boost::icl::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1068 · function

```
boost::enable_if<is_continuous_interval<Type>,typename difference_type_of<interval_traits<Type>>::type>::type boost::icl::length(const Type & object)
```

AST · строки 1068–1073

```
1070 Операция — typedef typename difference_type_of<interval_traits<Type> >::type DiffT;
1071 Возвращает icl::is_empty(object) ? identity_element<DiffT>::value() : upper(object) - lower(object)
```

<a id="sym-1668723"></a>

## boost::icl::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1078 · function

```
boost::enable_if<is_discrete_interval<Type>,typename difference_type_of<interval_traits<Type>>::type>::type boost::icl::length(const Type & object)
```

AST · строки 1078–1083

```
1080 Операция — typedef typename difference_type_of<interval_traits<Type> >::type DiffT;
1081 Возвращает icl::is_empty(object) ? identity_element<DiffT>::value() : last_next(object) - first(object)
```

<a id="sym-1668724"></a>

## boost::icl::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1088 · function

```
boost::enable_if<is_continuous_asymmetric<Type>,typename difference_type_of<interval_traits<Type>>::type>::type boost::icl::length(const Type & object)
```

AST · строки 1088–1093

```
1090 Операция — typedef typename difference_type_of<interval_traits<Type> >::type DiffT;
1091 Возвращает icl::is_empty(object) ? identity_element<DiffT>::value() : upper(object) - lower(object)
```

<a id="sym-1668725"></a>

## boost::icl::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1098 · function

```
boost::enable_if<is_discrete_static<Type>,typename difference_type_of<interval_traits<Type>>::type>::type boost::icl::length(const Type & object)
```

AST · строки 1098–1103

```
1100 Операция — typedef typename difference_type_of<interval_traits<Type> >::type DiffT;
1101 Возвращает icl::is_empty(object) ? identity_element<DiffT>::value() : last_next(object) - first(object)
```

<a id="sym-1668726"></a>

## boost::icl::iterative_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1109 · function

```
enable_if<is_interval<Type>,typename size_type_of<interval_traits<Type>>::type>::type boost::icl::iterative_size(const Type &)
```

AST · строки 1109–1112

```
1111 Возвращает 2
```

<a id="sym-1668727"></a>

## boost::icl::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1122 · function

```
boost::enable_if<has_static_bounds<Type>,Type>::type boost::icl::hull(Type left,const Type & right)
```

AST · строки 1122–1137

```
1124 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
1126 Если (icl::is_empty(right))
1127   Возвращает left
1128 Иначе
1128   Если (icl::is_empty(left))
1129     Возвращает right
1131 Возвращает construct<Type> ( (std::min)(lower(left), lower(right), domain_compare()), (std::max)(upper(left), upper(right), domain_compare()) )
```

<a id="sym-1668728"></a>

## boost::icl::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1141 · function

```
boost::enable_if<has_dynamic_bounds<Type>,Type>::type boost::icl::hull(Type left,const Type & right)
```

AST · строки 1141–1153

```
1143 Если (icl::is_empty(right))
1144   Возвращает left
1145 Иначе
1145   Если (icl::is_empty(left))
1146     Возвращает right
1148 Возвращает dynamic_interval_traits<Type>::construct_bounded ( lower_min(left, right), upper_max(left, right) )
```

<a id="sym-1668729"></a>

## boost::icl::left_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1170 · function

```
boost::enable_if<is_asymmetric_interval<Type>,Type>::type boost::icl::left_subtract(Type right,const Type & left_minuend)
```

AST · строки 1170–1176

```
1172 Если (exclusive_less(left_minuend, right))
1173   Возвращает right
1175 Возвращает construct<Type>(upper(left_minuend), upper(right))
```

<a id="sym-1668730"></a>

## boost::icl::left_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1180 · function

```
boost::enable_if<is_static_closed<Type>,Type>::type boost::icl::left_subtract(Type right,const Type & left_minuend)
```

AST · строки 1180–1188

```
1182 Если (exclusive_less(left_minuend, right))
1183   Возвращает right
1184 Иначе
1184   Если (upper_less_equal(right, left_minuend))
1185     Возвращает identity_element<Type>::value()
1187 Возвращает construct<Type>(domain_next<Type>(upper(left_minuend)), upper(right))
```

<a id="sym-1668731"></a>

## boost::icl::left_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1192 · function

```
boost::enable_if<is_static_open<Type>,Type>::type boost::icl::left_subtract(Type right,const Type & left_minuend)
```

AST · строки 1192–1198

```
1194 Если (exclusive_less(left_minuend, right))
1195   Возвращает right
1197 Возвращает construct<Type>(domain_prior<Type>(upper(left_minuend)), upper(right))
```

<a id="sym-1668732"></a>

## boost::icl::left_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1202 · function

```
boost::enable_if<has_dynamic_bounds<Type>,Type>::type boost::icl::left_subtract(Type right,const Type & left_minuend)
```

AST · строки 1202–1208

```
1204 Если (exclusive_less(left_minuend, right))
1205   Возвращает right
1206 Возвращает dynamic_interval_traits<Type>::construct_bounded ( reverse_bounded_upper(left_minuend), bounded_upper(right) )
```

<a id="sym-1668733"></a>

## boost::icl::right_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1223 · function

```
boost::enable_if<is_asymmetric_interval<Type>,Type>::type boost::icl::right_subtract(Type left,const Type & right_minuend)
```

AST · строки 1223–1228

```
1225 Если (exclusive_less(left, right_minuend))
1226   Возвращает left
1227 Возвращает construct<Type>(lower(left), lower(right_minuend))
```

<a id="sym-1668734"></a>

## boost::icl::right_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1232 · function

```
boost::enable_if<is_static_closed<Type>,Type>::type boost::icl::right_subtract(Type left,const Type & right_minuend)
```

AST · строки 1232–1240

```
1234 Если (exclusive_less(left, right_minuend))
1235   Возвращает left
1236 Иначе
1236   Если (lower_less_equal(right_minuend, left))
1237     Возвращает identity_element<Type>::value()
1239 Возвращает construct<Type>(lower(left), domain_prior<Type>(lower(right_minuend)))
```

<a id="sym-1668735"></a>

## boost::icl::right_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1244 · function

```
boost::enable_if<is_static_open<Type>,Type>::type boost::icl::right_subtract(Type left,const Type & right_minuend)
```

AST · строки 1244–1250

```
1246 Если (exclusive_less(left, right_minuend))
1247   Возвращает left
1249 Возвращает construct<Type>(lower(left), domain_next<Type>(lower(right_minuend)))
```

<a id="sym-1668736"></a>

## boost::icl::right_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1254 · function

```
boost::enable_if<has_dynamic_bounds<Type>,Type>::type boost::icl::right_subtract(Type left,const Type & right_minuend)
```

AST · строки 1254–1261

```
1256 Если (exclusive_less(left, right_minuend))
1257   Возвращает left
1259 Возвращает dynamic_interval_traits<Type>::construct_bounded ( bounded_lower(left), reverse_bounded_lower(right_minuend) )
```

<a id="sym-1668737"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1270 · function

```
boost::enable_if<is_asymmetric_interval<Type>,Type>::type boost::icl::operator &(Type left,const Type & right)
```

AST · строки 1270–1283

```
1272 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
1274 Если (icl::is_empty(left) || icl::is_empty(right))
1275   Возвращает identity_element<Type>::value()
1276 Иначе
1277   Возвращает construct<Type> ( (std::max)(icl::lower(left), icl::lower(right), domain_compare()), (std::min)(icl::upper(left), icl::upper(right), domain_compare()) )
```

<a id="sym-1668738"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1287 · function

```
boost::enable_if<has_symmetric_bounds<Type>,Type>::type boost::icl::operator &(Type left,const Type & right)
```

AST · строки 1287–1300

```
1289 Операция — typedef typename interval_traits<Type>::domain_compare domain_compare;
1291 Если (icl::is_empty(left) || icl::is_empty(right))
1292   Возвращает identity_element<Type>::value()
1293 Иначе
1294   Возвращает construct<Type> ( (std::max)(icl::lower(left), icl::lower(right), domain_compare()), (std::min)(icl::upper(left), icl::upper(right), domain_compare()) )
```

<a id="sym-1668739"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1304 · function

```
boost::enable_if<has_dynamic_bounds<Type>,Type>::type boost::icl::operator &(Type left,const Type & right)
```

AST · строки 1304–1314

```
1306 Если (icl::is_empty(left) || icl::is_empty(right))
1307   Возвращает identity_element<Type>::value()
1308 Иначе
1309   Возвращает dynamic_interval_traits<Type>::construct_bounded ( lower_max(left, right), upper_min(left, right) )
```

<a id="sym-1668740"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1320 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::intersects(const Type & left,const Type & right)
```

AST · строки 1320–1324

```
1322 Возвращает !( icl::is_empty(left) || icl::is_empty(right) || exclusive_less(left,right) || exclusive_less(right,left))
```

<a id="sym-1668741"></a>

## boost::icl::disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1329 · function

```
boost::enable_if<is_interval<Type>,bool>::type boost::icl::disjoint(const Type & left,const Type & right)
```

AST · строки 1329–1333

```
1331 Возвращает icl::is_empty(left) || icl::is_empty(right) || exclusive_less(left,right) || exclusive_less(right,left)
```

<a id="sym-1668742"></a>

## boost::icl::inner_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1341 · function

```
boost::enable_if<is_asymmetric_interval<Type>,Type>::type boost::icl::inner_complement(const Type & left,const Type & right)
```

AST · строки 1341–1351

```
1343 Если (icl::is_empty(left) || icl::is_empty(right))
1344   Возвращает identity_element<Type>::value()
1345 Иначе
1345   Если (exclusive_less(left, right))
1346     Возвращает construct<Type>(upper(left), lower(right))
1347   Иначе
1347     Если (exclusive_less(right, left))
1348       Возвращает construct<Type>(upper(right), lower(left))
1349     Иначе
1350       Возвращает identity_element<Type>::value()
```

<a id="sym-1668743"></a>

## boost::icl::inner_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1355 · function

```
boost::enable_if<is_discrete_static_closed<Type>,Type>::type boost::icl::inner_complement(const Type & left,const Type & right)
```

AST · строки 1355–1365

```
1357 Если (icl::is_empty(left) || icl::is_empty(right))
1358   Возвращает identity_element<Type>::value()
1359 Иначе
1359   Если (exclusive_less(left, right))
1360     Возвращает construct<Type>(domain_next<Type>(upper(left)), domain_prior<Type>(lower(right)))
1361   Иначе
1361     Если (exclusive_less(right, left))
1362       Возвращает construct<Type>(domain_next<Type>(upper(right)), domain_prior<Type>(lower(left)))
1363     Иначе
1364       Возвращает identity_element<Type>::value()
```

<a id="sym-1668744"></a>

## boost::icl::inner_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1369 · function

```
boost::enable_if<is_discrete_static_open<Type>,Type>::type boost::icl::inner_complement(const Type & left,const Type & right)
```

AST · строки 1369–1379

```
1371 Если (icl::is_empty(left) || icl::is_empty(right))
1372   Возвращает identity_element<Type>::value()
1373 Иначе
1373   Если (exclusive_less(left, right))
1374     Возвращает construct<Type>(last(left), first(right))
1375   Иначе
1375     Если (exclusive_less(right, left))
1376       Возвращает construct<Type>(last(right), first(left))
1377     Иначе
1378       Возвращает identity_element<Type>::value()
```

<a id="sym-1668745"></a>

## boost::icl::inner_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1383 · function

```
boost::enable_if<has_dynamic_bounds<Type>,Type>::type boost::icl::inner_complement(const Type & left,const Type & right)
```

AST · строки 1383–1393

```
1385 Если (icl::is_empty(left) || icl::is_empty(right))
1386   Возвращает identity_element<Type>::value()
1387 Иначе
1387   Если (exclusive_less(left, right))
1388     Возвращает right_subtract(left_subtract(hull(left, right), left), right)
1389   Иначе
1389     Если (exclusive_less(right, left))
1390       Возвращает right_subtract(left_subtract(hull(right, left), right), left)
1391     Иначе
1392       Возвращает identity_element<Type>::value()
```

<a id="sym-1668746"></a>

## boost::icl::between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1397 · function

```
boost::enable_if<is_interval<Type>,Type>::type boost::icl::between(const Type & left,const Type & right)
```

Возвращает результат inner_complement с аргументами left, right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1397–1400

```
1399 Возвращает inner_complement(left, right)
```

<a id="sym-1668747"></a>

## boost::icl::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1414 · function

```
boost::icl::distance(const Type & x1,const Type & x2)
```

AST · строки 1414–1426

```
1416 Операция — typedef typename difference_type_of<interval_traits<Type> >::type difference_type;
1418 Если (icl::is_empty(x1) || icl::is_empty(x2))
1419   Возвращает icl::identity_element<difference_type>::value()
1420 Иначе
1420   Если (domain_less<Type>(last(x1), first(x2)))
1421     Возвращает static_cast<difference_type>(icl::pred(first(x2) - last(x1)))
1422   Иначе
1422     Если (domain_less<Type>(last(x2), first(x1)))
1423       Возвращает static_cast<difference_type>(icl::pred(first(x1) - last(x2)))
1424     Иначе
1425       Возвращает icl::identity_element<difference_type>::value()
```

<a id="sym-1668748"></a>

## boost::icl::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1435 · function

```
boost::icl::distance(const Type & x1,const Type & x2)
```

AST · строки 1435–1447

```
1437 Операция — typedef typename difference_type_of<interval_traits<Type> >::type DiffT;
1439 Если (icl::is_empty(x1) || icl::is_empty(x2))
1440   Возвращает icl::identity_element<DiffT>::value()
1441 Иначе
1441   Если (domain_less<Type>(upper(x1), lower(x2)))
1442     Возвращает lower(x2) - upper(x1)
1443   Иначе
1443     Если (domain_less<Type>(upper(x2), lower(x1)))
1444       Возвращает lower(x1) - upper(x2)
1445     Иначе
1446       Возвращает icl::identity_element<DiffT>::value()
```

<a id="sym-1668749"></a>

## boost::icl::left_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1456 · function

```
boost::enable_if<mpl::or_<is_static_left_open<Type>,is_static_open<Type>>,std::string>::type boost::icl::left_bracket(const Type &)
```

AST · строки 1456–1456

```
1456 Возвращает "("
```

<a id="sym-1668750"></a>

## boost::icl::left_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1462 · function

```
boost::enable_if<mpl::or_<is_static_right_open<Type>,is_static_closed<Type>>,std::string>::type boost::icl::left_bracket(const Type &)
```

AST · строки 1462–1462

```
1462 Возвращает "["
```

<a id="sym-1668751"></a>

## boost::icl::left_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1466 · function

```
boost::enable_if<has_dynamic_bounds<Type>,std::string>::type boost::icl::left_bracket(const Type & object)
```

AST · строки 1466–1469

```
1468 Возвращает left_bracket(object.bounds())
```

<a id="sym-1668752"></a>

## boost::icl::right_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1476 · function

```
boost::enable_if<mpl::or_<is_static_right_open<Type>,is_static_open<Type>>,std::string>::type boost::icl::right_bracket(const Type &)
```

AST · строки 1476–1476

```
1476 Возвращает ")"
```

<a id="sym-1668753"></a>

## boost::icl::right_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1482 · function

```
boost::enable_if<mpl::or_<is_static_left_open<Type>,is_static_closed<Type>>,std::string>::type boost::icl::right_bracket(const Type &)
```

AST · строки 1482–1482

```
1482 Возвращает "]"
```

<a id="sym-1668754"></a>

## boost::icl::right_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1486 · function

```
boost::enable_if<has_dynamic_bounds<Type>,std::string>::type boost::icl::right_bracket(const Type & object)
```

AST · строки 1486–1489

```
1488 Возвращает right_bracket(object.bounds())
```

<a id="sym-1668755"></a>

## boost::icl::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval.hpp, строка 1495 · function

```
boost::enable_if<is_interval<Type>,std::basic_ostream<CharType,CharTraits>>::type & boost::icl::operator <<(std::basic_ostream<CharType,CharTraits> & stream,Type const & object)
```

AST · строки 1495–1505

```
1497 Если (boost::icl::is_empty(object))
1498   Возвращает stream << left_bracket<Type>(object) << right_bracket<Type>(object)
1499 Иначе
1500   Возвращает stream << left_bracket<Type>(object) << interval_traits<Type>::lower(object) << "," << interval_traits<Type>::upper(object) << right_bracket<Type>(object)
```

<a id="sym-1668756"></a>

## boost::icl::within

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 32 · function

```
enable_if<is_interval_container<SuperT>,bool>::type boost::icl::within(const SubT & sub,const SuperT & super)
```

Возвращает результат icl::contains с аргументами super, sub. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает icl::contains(super, sub)
```

<a id="sym-1668757"></a>

## boost::icl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 42 · function

```
enable_if<is_interval_container<Type>,bool>::type boost::icl::operator ==(const Type & left,const Type & right)
```

Возвращает результат Set::lexicographical_equal с аргументами left, right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Set::lexicographical_equal(left, right)
```

<a id="sym-1668758"></a>

## boost::icl::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 49 · function

```
enable_if<is_interval_container<Type>,bool>::type boost::icl::operator <(const Type & left,const Type & right)
```

AST · строки 49–56

```
51 Операция — typedef typename Type::segment_compare segment_compare;
52 Возвращает std::lexicographical_compare( left.begin(), left.end(), right.begin(), right.end(), segment_compare() )
```

<a id="sym-1668759"></a>

## boost::icl::is_element_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 62 · function

```
enable_if<is_intra_combinable<LeftT,RightT>,bool>::type boost::icl::is_element_equal(const LeftT & left,const RightT & right)
```

Возвращает результат Interval_Set::is_element_equal с аргументами left, right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает Interval_Set::is_element_equal(left, right)
```

<a id="sym-1668760"></a>

## boost::icl::is_element_less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 72 · function

```
enable_if<is_intra_combinable<LeftT,RightT>,bool>::type boost::icl::is_element_less(const LeftT & left,const RightT & right)
```

Возвращает результат Interval_Set::is_element_less с аргументами left, right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Interval_Set::is_element_less(left, right)
```

<a id="sym-1668761"></a>

## boost::icl::is_element_greater

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 82 · function

```
enable_if<is_intra_combinable<LeftT,RightT>,bool>::type boost::icl::is_element_greater(const LeftT & left,const RightT & right)
```

Возвращает результат Interval_Set::is_element_greater с аргументами left, right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Interval_Set::is_element_greater(left, right)
```

<a id="sym-1668762"></a>

## boost::icl::inclusion_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 90 · function

```
enable_if<is_inter_combinable<LeftT,RightT>,int>::type boost::icl::inclusion_compare(const LeftT & left,const RightT & right)
```

AST · строки 90–95

```
92 Возвращает Interval_Set::subset_compare(left, right, left.begin(), left.end(), right.begin(), right.end())
```

<a id="sym-1668763"></a>

## boost::icl::is_distinct_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 101 · function

```
enable_if<is_concept_compatible<is_interval_map,LeftT,RightT>,bool>::type boost::icl::is_distinct_equal(const LeftT & left,const RightT & right)
```

Возвращает результат Map::lexicographical_distinct_equal с аргументами left, right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает Map::lexicographical_distinct_equal(left, right)
```

<a id="sym-1668764"></a>

## boost::icl::iterative_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 111 · function

```
enable_if<is_interval_container<Type>,std::size_t>::type boost::icl::iterative_size(const Type & object)
```

Возвращает результат object.iterative_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает object.iterative_size()
```

<a id="sym-1668765"></a>

## boost::icl::cardinality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 122 · function

```
enable_if<mpl::and_<is_interval_container<Type>,is_discrete<typename Type::domain_type>>,typename Type::size_type>::type boost::icl::cardinality(const Type & object)
```

AST с фрагментами · строки 122–132

```
124 Операция — typedef typename Type::size_type size_type;
127 Объявляет — size_type size = identity_element<size_type>::value();
128 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, it, object)
129 Обновляет size операцией += с icl::cardinality(key_value<Type>(it))
130 Возвращает size
```

<a id="sym-1668766"></a>

## boost::icl::cardinality

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 140 · function

```
boost::icl::cardinality(const Type & object)
```

AST · строки 140–156

```
142 Операция — typedef typename Type::size_type size_type;
145 Объявляет — size_type size = identity_element<size_type>::value();
146 Объявляет — size_type interval_size;
147 Вложенное определение — ICL_const_FORALL(typename Type, it, object)
155 Возвращает size
```

<a id="sym-1668767"></a>

## boost::icl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 160 · function

```
enable_if<is_interval_container<Type>,typename Type::size_type>::type boost::icl::size(const Type & object)
```

Возвращает результат icl::cardinality с аргументами object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает icl::cardinality(object)
```

<a id="sym-1668768"></a>

## boost::icl::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 167 · function

```
enable_if<is_interval_container<Type>,typename Type::difference_type>::type boost::icl::length(const Type & object)
```

AST · строки 167–177

```
169 Операция — typedef typename Type::difference_type difference_type;
170 Операция — typedef typename Type::const_iterator const_iterator;
171 Объявляет — difference_type length = identity_element<difference_type>::value();
172 Объявляет — const_iterator it_ = object.begin();
174 Цикл с условием — while(it_ != object.end())
175   Обновляет length операцией += с icl::length(key_value<Type>(it_++))
176 Возвращает length
```

<a id="sym-1668769"></a>

## boost::icl::interval_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 181 · function

```
enable_if<is_interval_container<Type>,std::size_t>::type boost::icl::interval_count(const Type & object)
```

Возвращает результат icl::iterative_size с аргументами object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает icl::iterative_size(object)
```

<a id="sym-1668770"></a>

## boost::icl::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 190 · function

```
enable_if<is_interval_container<Type>,typename Type::difference_type>::type boost::icl::distance(const Type & object)
```

AST · строки 190–204

```
192 Операция — typedef typename Type::difference_type DiffT;
193 Операция — typedef typename Type::const_iterator const_iterator;
194 Объявляет — const_iterator it_ = object.begin(), pred_;
195 Объявляет — DiffT dist = identity_element<DiffT>::value();
197 Если (it_ != object.end())
198   Записывает в pred_ значение it_++
200 Цикл с условием — while(it_ != object.end())
201   Обновляет dist операцией += с icl::distance(key_value<Type>(pred_++), key_value<Type>(it_++))
203 Возвращает dist
```

<a id="sym-1668771"></a>

## boost::icl::hull

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 212 · function

```
enable_if<is_interval_container<Type>,typename Type::interval_type>::type boost::icl::hull(const Type & object)
```

AST · строки 212–219

```
214 Возвращает icl::is_empty(object) ? identity_element<typename Type::interval_type>::value() : icl::hull( key_value<Type>(object.begin()), key_value<Type>(object.rbegin()) )
```

<a id="sym-1668772"></a>

## boost::icl::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 224 · function

```
enable_if<is_interval_container<Type>,typename domain_type_of<Type>::type>::type boost::icl::lower(const Type & object)
```

AST · строки 224–231

```
226 Операция — typedef typename domain_type_of<Type>::type DomainT;
227 Возвращает icl::is_empty(object) ? unit_element<DomainT>::value() : icl::lower( key_value<Type>(object.begin()) )
```

<a id="sym-1668773"></a>

## boost::icl::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 236 · function

```
enable_if<is_interval_container<Type>,typename domain_type_of<Type>::type>::type boost::icl::upper(const Type & object)
```

AST · строки 236–243

```
238 Операция — typedef typename domain_type_of<Type>::type DomainT;
239 Возвращает icl::is_empty(object) ? identity_element<DomainT>::value() : icl::upper( key_value<Type>(object.rbegin()) )
```

<a id="sym-1668774"></a>

## boost::icl::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 251 · function

```
boost::icl::first(const Type & object)
```

AST · строки 251–258

```
253 Операция — typedef typename domain_type_of<Type>::type DomainT;
254 Возвращает icl::is_empty(object) ? unit_element<DomainT>::value() : icl::first( key_value<Type>(object.begin()) )
```

<a id="sym-1668775"></a>

## boost::icl::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 265 · function

```
boost::icl::last(const Type & object)
```

AST · строки 265–272

```
267 Операция — typedef typename domain_type_of<Type>::type DomainT;
268 Возвращает icl::is_empty(object) ? identity_element<DomainT>::value() : icl::last( key_value<Type>(object.rbegin()) )
```

<a id="sym-1668776"></a>

## boost::icl::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 304 · function

```
enable_if<is_intra_derivative<Type,OperandT>,Type>::type & boost::icl::operator +=(Type & object,const OperandT & operand)
```

Возвращает результат icl::add с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает icl::add(object, operand)
```

<a id="sym-1668777"></a>

## boost::icl::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 319 · function

```
enable_if<is_intra_combinable<Type,OperandT>,Type>::type & boost::icl::operator +=(Type & object,const OperandT & operand)
```

AST с фрагментами · строки 319–326

```
321 Объявляет — typename Type::iterator prior_ = object.end();
322 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename OperandT, elem_, operand)
323 Записывает в prior_ значение icl::add(object, prior_, *elem_)
325 Возвращает object
```

<a id="sym-1668778"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 339 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator +(Type object,const OperandT & operand)
```

AST · строки 339–342

```
341 Возвращает object += operand
```

<a id="sym-1668779"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 348 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator +(const Type & object,const OperandT & operand)
```

AST · строки 348–352

```
350 Объявляет — Type temp = object;
351 Возвращает boost::move(temp += operand)
```

<a id="sym-1668780"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 356 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator +(Type && object,const OperandT & operand)
```

Возвращает результат boost::move с аргументами object += operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает boost::move(object += operand)
```

<a id="sym-1668781"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 373 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator +(const OperandT & operand,Type object)
```

AST · строки 373–376

```
375 Возвращает object += operand
```

<a id="sym-1668782"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 382 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator +(const OperandT & operand,const Type & object)
```

AST · строки 382–386

```
384 Объявляет — Type temp = object;
385 Возвращает boost::move(temp += operand)
```

<a id="sym-1668783"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 390 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator +(const OperandT & operand,Type && object)
```

Возвращает результат boost::move с аргументами object += operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает boost::move(object += operand)
```

<a id="sym-1668784"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 407 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator +(Type object,const Type & operand)
```

AST · строки 407–410

```
409 Возвращает object += operand
```

<a id="sym-1668785"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 416 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator +(const Type & object,const Type & operand)
```

AST · строки 416–420

```
418 Объявляет — Type temp = object;
419 Возвращает boost::move(temp += operand)
```

<a id="sym-1668786"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 424 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator +(Type && object,const Type & operand)
```

Возвращает результат boost::move с аргументами object += operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает boost::move(object += operand)
```

<a id="sym-1668787"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 431 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator +(const Type & operand,Type && object)
```

Возвращает результат boost::move с аргументами object += operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает boost::move(object += operand)
```

<a id="sym-1668788"></a>

## boost::icl::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 438 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator +(Type && object,Type && operand)
```

Возвращает результат boost::move с аргументами object += operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает boost::move(object += operand)
```

<a id="sym-1668789"></a>

## boost::icl::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 476 · function

```
enable_if<is_right_intra_combinable<Type,OperandT>,Type>::type & boost::icl::operator |=(Type & object,const OperandT & operand)
```

AST · строки 476–479

```
478 Возвращает object += operand
```

<a id="sym-1668790"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 491 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator |(Type object,const OperandT & operand)
```

AST · строки 491–494

```
493 Возвращает object += operand
```

<a id="sym-1668791"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 500 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator |(const Type & object,const OperandT & operand)
```

AST · строки 500–504

```
502 Объявляет — Type temp = object;
503 Возвращает boost::move(temp += operand)
```

<a id="sym-1668792"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 508 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator |(Type && object,const OperandT & operand)
```

Возвращает результат boost::move с аргументами object += operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает boost::move(object += operand)
```

<a id="sym-1668793"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 525 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator |(const OperandT & operand,Type object)
```

AST · строки 525–528

```
527 Возвращает object += operand
```

<a id="sym-1668794"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 534 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator |(const OperandT & operand,const Type & object)
```

AST · строки 534–538

```
536 Объявляет — Type temp = object;
537 Возвращает boost::move(temp += operand)
```

<a id="sym-1668795"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 542 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator |(const OperandT & operand,Type && object)
```

Возвращает результат boost::move с аргументами object += operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–545

```
544 Возвращает boost::move(object += operand)
```

<a id="sym-1668796"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 559 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator |(Type object,const Type & operand)
```

AST · строки 559–562

```
561 Возвращает object += operand
```

<a id="sym-1668797"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 567 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator |(const Type & object,const Type & operand)
```

AST · строки 567–571

```
569 Объявляет — Type temp = object;
570 Возвращает boost::move(temp += operand)
```

<a id="sym-1668798"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 575 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator |(Type && object,const Type & operand)
```

Возвращает результат boost::move с аргументами object += operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает boost::move(object += operand)
```

<a id="sym-1668799"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 582 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator |(const Type & operand,Type && object)
```

Возвращает результат boost::move с аргументами object += operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает boost::move(object += operand)
```

<a id="sym-1668800"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 589 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator |(Type && object,Type && operand)
```

Возвращает результат boost::move с аргументами object += operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–592

```
591 Возвращает boost::move(object += operand)
```

<a id="sym-1668801"></a>

## boost::icl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 605 · function

```
enable_if<is_intra_combinable<Type,OperandT>,Type>::type & boost::icl::insert(Type & object,const OperandT & operand)
```

AST с фрагментами · строки 605–612

```
607 Объявляет — typename Type::iterator prior_ = object.end();
608 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename OperandT, elem_, operand)
609 Вызывает insert(object, prior_, *elem_)
611 Возвращает object
```

<a id="sym-1668802"></a>

## boost::icl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 623 · function

```
enable_if<combines_right_to_interval_container<Type,OperandT>,Type>::type & boost::icl::erase(Type & object,const OperandT & operand)
```

AST · строки 623–639

```
625 Операция — typedef typename OperandT::const_iterator const_iterator;
627 Если (icl::is_empty(operand))
628   Возвращает object
630 Объявляет — const_iterator common_lwb, common_upb;
631 Если (!Set::common_range(common_lwb, common_upb, operand, object))
632   Возвращает object
634 Объявляет — const_iterator it_ = common_lwb;
635 Цикл с условием — while(it_ != common_upb)
636   Вызывает icl::erase(object, *it_++)
638 Возвращает object
```

<a id="sym-1668803"></a>

## boost::icl::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 672 · function

```
enable_if<is_concept_compatible<is_interval_map,Type,OperandT>,Type>::type & boost::icl::operator -=(Type & object,const OperandT & operand)
```

AST с фрагментами · строки 672–678

```
674 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename OperandT, elem_, operand)
675 Вызывает icl::subtract(object, *elem_)
677 Возвращает object
```

<a id="sym-1668804"></a>

## boost::icl::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 685 · function

```
enable_if<is_intra_derivative<Type,OperandT>,Type>::type & boost::icl::operator -=(Type & object,const OperandT & operand)
```

Возвращает результат icl::subtract с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–688

```
687 Возвращает icl::subtract(object, operand)
```

<a id="sym-1668805"></a>

## boost::icl::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 695 · function

```
enable_if<is_cross_derivative<Type,OperandT>,Type>::type & boost::icl::operator -=(Type & object,const OperandT & operand)
```

Возвращает результат icl::erase с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–698

```
697 Возвращает icl::erase(object, operand)
```

<a id="sym-1668806"></a>

## boost::icl::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 706 · function

```
enable_if<combines_right_to_interval_set<Type,IntervalSetT>,Type>::type & boost::icl::operator -=(Type & object,const IntervalSetT & operand)
```

Возвращает результат erase с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–709

```
708 Возвращает erase(object, operand)
```

<a id="sym-1668807"></a>

## boost::icl::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 717 · function

```
enable_if<is_right_inter_combinable<Type,OperandT>,Type>::type boost::icl::operator -(Type object,const OperandT & operand)
```

AST · строки 717–720

```
719 Возвращает object -= operand
```

<a id="sym-1668808"></a>

## boost::icl::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 726 · function

```
enable_if<is_right_inter_combinable<Type,OperandT>,Type>::type boost::icl::operator -(const Type & object,const OperandT & operand)
```

AST · строки 726–730

```
728 Объявляет — Type temp = object;
729 Возвращает boost::move(temp -= operand)
```

<a id="sym-1668809"></a>

## boost::icl::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 734 · function

```
enable_if<is_right_inter_combinable<Type,OperandT>,Type>::type boost::icl::operator -(Type && object,const OperandT & operand)
```

Возвращает результат boost::move с аргументами object -= operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает boost::move(object -= operand)
```

<a id="sym-1668810"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 751 · function

```
enable_if<mpl::and_<is_interval_set<Type>,combines_right_to_interval_set<Type,OperandT>>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const OperandT & operand)
```

AST · строки 751–765

```
753 Операция — typedef typename OperandT::const_iterator const_iterator;
755 Если (operand.empty())
756   Завершает вызов без значения
758 Объявляет — const_iterator common_lwb, common_upb;
759 Если (!Set::common_range(common_lwb, common_upb, operand, object))
760   Завершает вызов без значения
762 Объявляет — const_iterator it_ = common_lwb;
763 Цикл с условием — while(it_ != common_upb)
764   Вызывает icl::add_intersection(section, object, key_value<OperandT>(it_++))
```

<a id="sym-1668811"></a>

## boost::icl::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 772 · function

```
enable_if<is_right_inter_combinable<Type,OperandT>,Type>::type & boost::icl::operator &=(Type & object,const OperandT & operand)
```

AST · строки 772–778

```
774 Объявляет — Type intersection;
775 Вызывает add_intersection(intersection, object, operand)
776 Вызывает object.swap(intersection)
777 Возвращает object
```

<a id="sym-1668812"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 786 · function

```
enable_if<is_binary_inter_combinable<Type,OperandT>,Type>::type boost::icl::operator &(Type object,const OperandT & operand)
```

AST · строки 786–789

```
788 Возвращает object &= operand
```

<a id="sym-1668813"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 795 · function

```
enable_if<is_binary_inter_combinable<Type,OperandT>,Type>::type boost::icl::operator &(const Type & object,const OperandT & operand)
```

AST · строки 795–799

```
797 Объявляет — Type temp = object;
798 Возвращает boost::move(temp &= operand)
```

<a id="sym-1668814"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 803 · function

```
enable_if<is_binary_inter_combinable<Type,OperandT>,Type>::type boost::icl::operator &(Type && object,const OperandT & operand)
```

Возвращает результат boost::move с аргументами object &= operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–806

```
805 Возвращает boost::move(object &= operand)
```

<a id="sym-1668815"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 816 · function

```
enable_if<is_binary_inter_combinable<Type,OperandT>,Type>::type boost::icl::operator &(const OperandT & operand,Type object)
```

AST · строки 816–819

```
818 Возвращает object &= operand
```

<a id="sym-1668816"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 825 · function

```
enable_if<is_binary_inter_combinable<Type,OperandT>,Type>::type boost::icl::operator &(const OperandT & operand,const Type & object)
```

AST · строки 825–829

```
827 Объявляет — Type temp = object;
828 Возвращает boost::move(temp &= operand)
```

<a id="sym-1668817"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 833 · function

```
enable_if<is_binary_inter_combinable<Type,OperandT>,Type>::type boost::icl::operator &(const OperandT & operand,Type && object)
```

Возвращает результат boost::move с аргументами object &= operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 833–836

```
835 Возвращает boost::move(object &= operand)
```

<a id="sym-1668818"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 846 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator &(Type object,const Type & operand)
```

AST · строки 846–849

```
848 Возвращает object &= operand
```

<a id="sym-1668819"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 855 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator &(const Type & object,const Type & operand)
```

AST · строки 855–859

```
857 Объявляет — Type temp = object;
858 Возвращает boost::move(temp &= operand)
```

<a id="sym-1668820"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 863 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator &(Type && object,const Type & operand)
```

Возвращает результат boost::move с аргументами object &= operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает boost::move(object &= operand)
```

<a id="sym-1668821"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 870 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator &(const Type & operand,Type && object)
```

Возвращает результат boost::move с аргументами object &= operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–873

```
872 Возвращает boost::move(object &= operand)
```

<a id="sym-1668822"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 877 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator &(Type && object,Type && operand)
```

Возвращает результат boost::move с аргументами object &= operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 877–880

```
879 Возвращает boost::move(object &= operand)
```

<a id="sym-1668823"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 894 · function

```
boost::icl::intersects(const Type & left,const CoType & right)
```

Возвращает результат icl::contains с аргументами left, right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 894–897

```
896 Возвращает icl::contains(left, right)
```

<a id="sym-1668824"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 903 · function

```
boost::icl::intersects(const Type & left,const CoType & right)
```

AST · строки 903–906

```
905 Возвращает !is_empty(right) && icl::find(left, right) != left.end()
```

<a id="sym-1668825"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 913 · function

```
boost::icl::intersects(const LeftT &,const RightT &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 913–916

```
915 Возвращает true
```

<a id="sym-1668826"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 923 · function

```
boost::icl::intersects(const LeftT & left,const RightT & right)
```

AST · строки 923–940

```
925 Операция — typedef typename RightT::const_iterator const_iterator;
926 Объявляет — LeftT intersection;
928 Объявляет — const_iterator right_common_lower_, right_common_upper_;
929 Если (!Set::common_range(right_common_lower_, right_common_upper_, right, left))
930   Возвращает false
932 Объявляет — const_iterator it_ = right_common_lower_;
933 Цикл с условием — while(it_ != right_common_upper_)
935   Вызывает icl::add_intersection(intersection, left, *it_++)
936   Если (!icl::is_empty(intersection))
937     Возвращает true
939 Возвращает false
```

<a id="sym-1668827"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 944 · function

```
enable_if<is_cross_combinable<LeftT,RightT>,bool>::type boost::icl::intersects(const LeftT & left,const RightT & right)
```

AST · строки 944–965

```
946 Операция — typedef typename RightT::const_iterator const_iterator;
947 Объявляет — LeftT intersection;
949 Если (icl::is_empty(left) || icl::is_empty(right))
950   Возвращает false
952 Объявляет — const_iterator right_common_lower_, right_common_upper_;
953 Если (!Set::common_range(right_common_lower_, right_common_upper_, right, left))
954   Возвращает false
956 Объявляет — typename RightT::const_iterator it_ = right_common_lower_;
957 Цикл с условием — while(it_ != right_common_upper_)
959   Вызывает icl::add_intersection(intersection, left, key_value<RightT>(it_++))
960   Если (!icl::is_empty(intersection))
961     Возвращает true
964 Возвращает false
```

<a id="sym-1668828"></a>

## boost::icl::disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 972 · function

```
enable_if<is_inter_combinable<LeftT,RightT>,bool>::type boost::icl::disjoint(const LeftT & left,const RightT & right)
```

AST · строки 972–975

```
974 Возвращает !intersects(left, right)
```

<a id="sym-1668829"></a>

## boost::icl::disjoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 983 · function

```
enable_if<is_inter_derivative<Type,AssociateT>,bool>::type boost::icl::disjoint(const Type & left,const AssociateT & right)
```

AST · строки 983–986

```
985 Возвращает !intersects(left,right)
```

<a id="sym-1668830"></a>

## boost::icl::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1000 · function

```
enable_if<is_intra_combinable<Type,OperandT>,Type>::type & boost::icl::operator ^=(Type & object,const OperandT & operand)
```

Возвращает результат icl::flip с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1003

```
1002 Возвращает icl::flip(object, operand)
```

<a id="sym-1668831"></a>

## boost::icl::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1010 · function

```
enable_if<is_intra_derivative<Type,OperandT>,Type>::type & boost::icl::operator ^=(Type & object,const OperandT & operand)
```

Возвращает результат icl::flip с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1010–1013

```
1012 Возвращает icl::flip(object, operand)
```

<a id="sym-1668832"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1021 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator ^(Type object,const OperandT & operand)
```

AST · строки 1021–1024

```
1023 Возвращает object ^= operand
```

<a id="sym-1668833"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1030 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator ^(const Type & object,const OperandT & operand)
```

AST · строки 1030–1034

```
1032 Объявляет — Type temp = object;
1033 Возвращает boost::move(temp ^= operand)
```

<a id="sym-1668834"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1038 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator ^(Type && object,const OperandT & operand)
```

Возвращает результат boost::move с аргументами object ^= operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1038–1041

```
1040 Возвращает boost::move(object ^= operand)
```

<a id="sym-1668835"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1051 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator ^(const OperandT & operand,Type object)
```

AST · строки 1051–1054

```
1053 Возвращает object ^= operand
```

<a id="sym-1668836"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1060 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator ^(const OperandT & operand,const Type & object)
```

AST · строки 1060–1064

```
1062 Объявляет — Type temp = object;
1063 Возвращает boost::move(temp ^= operand)
```

<a id="sym-1668837"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1068 · function

```
enable_if<is_binary_intra_combinable<Type,OperandT>,Type>::type boost::icl::operator ^(const OperandT & operand,Type && object)
```

Возвращает результат boost::move с аргументами object ^= operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1068–1071

```
1070 Возвращает boost::move(object ^= operand)
```

<a id="sym-1668838"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1081 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator ^(typename Type::overloadable_type object,const Type & operand)
```

AST · строки 1081–1084

```
1083 Возвращает object ^= operand
```

<a id="sym-1668839"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1090 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator ^(const Type & object,const Type & operand)
```

AST · строки 1090–1094

```
1092 Объявляет — Type temp = object;
1093 Возвращает boost::move(temp ^= operand)
```

<a id="sym-1668840"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1098 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator ^(Type && object,const Type & operand)
```

Возвращает результат boost::move с аргументами object ^= operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1101

```
1100 Возвращает boost::move(object ^= operand)
```

<a id="sym-1668841"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1105 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator ^(const Type & operand,Type && object)
```

Возвращает результат boost::move с аргументами object ^= operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1105–1108

```
1107 Возвращает boost::move(object ^= operand)
```

<a id="sym-1668842"></a>

## boost::icl::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1112 · function

```
enable_if<is_interval_container<Type>,Type>::type boost::icl::operator ^(Type && object,Type && operand)
```

Возвращает результат boost::move с аргументами object ^= operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1112–1115

```
1114 Возвращает boost::move(object ^= operand)
```

<a id="sym-1668843"></a>

## boost::icl::elements_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1130 · function

```
boost::icl::elements_begin(Type & object)
```

AST с фрагментами · строки 1130–1133

```
1132 Возвращает typename Type::element_iterator(object.begin())
```

<a id="sym-1668844"></a>

## boost::icl::elements_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1140 · function

```
boost::icl::elements_end(Type & object)
```

AST с фрагментами · строки 1140–1143

```
1142 Возвращает typename Type::element_iterator(object.end())
```

<a id="sym-1668845"></a>

## boost::icl::elements_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1150 · function

```
boost::icl::elements_begin(const Type & object)
```

AST с фрагментами · строки 1150–1153

```
1152 Возвращает typename Type::element_const_iterator(object.begin())
```

<a id="sym-1668846"></a>

## boost::icl::elements_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1160 · function

```
boost::icl::elements_end(const Type & object)
```

AST с фрагментами · строки 1160–1163

```
1162 Возвращает typename Type::element_const_iterator(object.end())
```

<a id="sym-1668847"></a>

## boost::icl::elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1170 · function

```
boost::icl::elements(Type & object)
```

AST с фрагментами · строки 1170–1175

```
1172 Возвращает make_iterator_range( typename Type::element_iterator(object.begin()) , typename Type::element_iterator(object.end()) )
```

<a id="sym-1668848"></a>

## boost::icl::elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1182 · function

```
boost::icl::elements(Type const & object)
```

AST с фрагментами · строки 1182–1187

```
1184 Возвращает make_iterator_range( typename Type::element_const_iterator(object.begin()) , typename Type::element_const_iterator(object.end()) )
```

<a id="sym-1668849"></a>

## boost::icl::elements_rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1197 · function

```
boost::icl::elements_rbegin(Type & object)
```

AST с фрагментами · строки 1197–1200

```
1199 Возвращает typename Type::element_reverse_iterator(object.rbegin())
```

<a id="sym-1668850"></a>

## boost::icl::elements_rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1207 · function

```
boost::icl::elements_rend(Type & object)
```

AST с фрагментами · строки 1207–1210

```
1209 Возвращает typename Type::element_reverse_iterator(object.rend())
```

<a id="sym-1668851"></a>

## boost::icl::elements_rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1217 · function

```
boost::icl::elements_rbegin(const Type & object)
```

AST с фрагментами · строки 1217–1220

```
1219 Возвращает typename Type::element_const_reverse_iterator(object.rbegin())
```

<a id="sym-1668852"></a>

## boost::icl::elements_rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator.hpp, строка 1227 · function

```
boost::icl::elements_rend(const Type & object)
```

AST с фрагментами · строки 1227–1230

```
1229 Возвращает typename Type::element_const_reverse_iterator(object.rend())
```

<a id="sym-1668853"></a>

## boost::icl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator_base.hpp, строка 29 · function

```
enable_if<mpl::and_<is_interval_container<Type>,is_discrete<typename domain_type_of<Type>::type>>,typename Type::const_iterator>::type boost::icl::find(const Type & object,const typename domain_type_of<Type>::type & key_val)
```

AST · строки 29–34

```
32 Операция — typedef typename Type::interval_type interval_type;
33 Возвращает object.find(icl::detail::unit_trail<interval_type>(key_val))
```

<a id="sym-1668854"></a>

## boost::icl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator_base.hpp, строка 42 · function

```
boost::icl::find(const Type & object,const typename domain_type_of<Type>::type & key_val)
```

AST · строки 42–47

```
45 Операция — typedef typename Type::interval_type interval_type;
46 Возвращает object.find(icl::singleton<interval_type>(key_val))
```

<a id="sym-1668855"></a>

## boost::icl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator_base.hpp, строка 56 · function

```
boost::icl::find(const Type & object,const typename domain_type_of<Type>::type & key_val)
```

AST · строки 56–67

```
58 Операция — typedef typename Type::const_iterator const_iterator;
59 Операция — typedef typename Type::interval_type interval_type;
60 Объявляет — const_iterator first_collision = object.lower_bound(icl::detail::unit_trail<interval_type>(key_val));
63 Возвращает ( first_collision == object.end() || icl::contains(key_value<Type>(first_collision), key_val) ) ? first_collision : object.end()
```

<a id="sym-1668856"></a>

## boost::icl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator_base.hpp, строка 76 · function

```
boost::icl::find(const Type & object,const typename domain_type_of<Type>::type & key_val)
```

AST · строки 76–89

```
78 Операция — typedef typename Type::const_iterator const_iterator;
79 Операция — typedef typename Type::interval_type interval_type;
80 Объявляет — const_iterator last_collision = object.upper_bound(icl::detail::unit_trail<interval_type>(key_val));
81 Если (last_collision != object.begin())
82   Операция — --last_collision
85 Возвращает ( last_collision == object.end() || icl::contains(key_value<Type>(last_collision), key_val) ) ? last_collision : object.end()
```

<a id="sym-1668857"></a>

## boost::icl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator_base.hpp, строка 97 · function

```
enable_if<is_interval_container<Type>,typename Type::const_iterator>::type boost::icl::find(const Type & object,const typename interval_type_of<Type>::type & inter_val)
```

Возвращает результат object.find с аргументами inter_val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает object.find(inter_val)
```

<a id="sym-1668858"></a>

## boost::icl::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_associator_base.hpp, строка 107 · function

```
enable_if<is_interval_container<Type>,Type>::type & boost::icl::join(Type & object)
```

AST · строки 107–143

```
109 Операция — typedef typename Type::interval_type interval_type;
110 Операция — typedef typename Type::iterator iterator;
112 Объявляет — iterator it_ = object.begin();
113 Если (it_ == object.end())
114   Возвращает object
116 Объявляет — iterator next_ = it_;
116 Операция — next_++
118 Цикл с условием — while(next_ != object.end())
120   Если ( segmental::is_joinable<Type>(it_, next_) )
122     Объявляет — iterator fst_mem = it_;
125     Операция — it_++
125     Операция — next_++
126     Цикл с условием — while( next_ != object.end() && segmental::is_joinable<Type>(it_, next_) )
128       Операция — it_++
128       Операция — next_++
132     Записывает в const_cast<interval_type&>(key_value<Type>(it_)) значение hull(key_value<Type>(it_), key_value<Type>(fst_mem))
134     Вызывает object.erase(fst_mem, it_)
136     Операция — it_++
136     Записывает в next_ значение it_
137     Если (next_!=object.end())
138       Операция — next_++
140   Иначе
140     Операция — it_++
140     Операция — next_++
142 Возвращает object
```

<a id="sym-1668859"></a>

## boost::icl::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 18 · function

```
interval_bounds boost::icl::left(interval_bounds x1)
```

Возвращает результат interval_bounds с аргументами x1._bits & interval_bounds::_left. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–19

```
19 Возвращает interval_bounds(x1._bits & interval_bounds::_left)
```

<a id="sym-1668860"></a>

## boost::icl::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 21 · function

```
interval_bounds boost::icl::right(interval_bounds x1)
```

Возвращает результат interval_bounds с аргументами x1._bits & interval_bounds::_right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–22

```
22 Возвращает interval_bounds(x1._bits & interval_bounds::_right)
```

<a id="sym-1668861"></a>

## boost::icl::all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 24 · function

```
interval_bounds boost::icl::all(interval_bounds x1)
```

Возвращает результат interval_bounds с аргументами x1._bits & interval_bounds::_all. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–25

```
25 Возвращает interval_bounds(x1._bits & interval_bounds::_all)
```

<a id="sym-1668862"></a>

## boost::icl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 27 · function

```
bool boost::icl::operator ==(const interval_bounds x1,const interval_bounds x2)
```

Результат определяет оператор == для левого операнда x1._bits и правого операнда x2._bits.

AST · строки 27–28

```
28 Возвращает x1._bits == x2._bits
```

<a id="sym-1668863"></a>

## boost::icl::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 30 · function

```
bool boost::icl::operator !=(const interval_bounds x1,const interval_bounds x2)
```

Результат определяет оператор != для левого операнда x1._bits и правого операнда x2._bits.

AST · строки 30–31

```
31 Возвращает x1._bits != x2._bits
```

<a id="sym-1668864"></a>

## boost::icl::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 33 · function

```
interval_bounds boost::icl::operator &(interval_bounds x1,interval_bounds x2)
```

Возвращает результат interval_bounds с аргументами x1._bits & x2._bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–34

```
34 Возвращает interval_bounds(x1._bits & x2._bits)
```

<a id="sym-1668865"></a>

## boost::icl::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 36 · function

```
interval_bounds boost::icl::operator |(interval_bounds x1,interval_bounds x2)
```

Возвращает результат interval_bounds с аргументами x1._bits | x2._bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–37

```
37 Возвращает interval_bounds(x1._bits | x2._bits)
```

<a id="sym-1668866"></a>

## boost::icl::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 40 · function

```
interval_bounds boost::icl::operator <<(interval_bounds bounds,unsigned int shift)
```

Возвращает результат interval_bounds с аргументами bounds._bits << shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–41

```
41 Возвращает interval_bounds(bounds._bits << shift)
```

<a id="sym-1668867"></a>

## boost::icl::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 44 · function

```
interval_bounds boost::icl::operator >>(interval_bounds bounds,unsigned int shift)
```

Возвращает результат interval_bounds с аргументами bounds._bits >> shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–45

```
45 Возвращает interval_bounds(bounds._bits >> shift)
```

<a id="sym-1668868"></a>

## boost::icl::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 47 · function

```
interval_bounds boost::icl::operator ~(interval_bounds x1)
```

AST · строки 47–48

```
48 Возвращает all(interval_bounds(~(x1._bits)))
```

<a id="sym-1668869"></a>

## boost::icl::outer_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 50 · function

```
interval_bounds boost::icl::outer_bounds(interval_bounds x1,interval_bounds x2)
```

AST · строки 50–51

```
51 Возвращает left(x1) | right(x2)
```

<a id="sym-1668870"></a>

## boost::icl::inner_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 53 · function

```
interval_bounds boost::icl::inner_bounds(interval_bounds x1,interval_bounds x2)
```

AST · строки 53–54

```
54 Возвращает interval_bounds(x1.reverse_right() | x2.reverse_left())
```

<a id="sym-1668871"></a>

## boost::icl::left_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 56 · function

```
interval_bounds boost::icl::left_bounds(interval_bounds x1,interval_bounds x2)
```

AST · строки 56–57

```
57 Возвращает left(x1) | (left(x2) >> 1)
```

<a id="sym-1668872"></a>

## boost::icl::right_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 59 · function

```
interval_bounds boost::icl::right_bounds(interval_bounds x1,interval_bounds x2)
```

AST · строки 59–60

```
60 Возвращает (right(x1) <<1 ) | right(x2)
```

<a id="sym-1668873"></a>

## boost::icl::left_subtract_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 62 · function

```
interval_bounds boost::icl::left_subtract_bounds(interval_bounds x1,interval_bounds x2)
```

AST · строки 62–63

```
63 Возвращает right(x1) | ~(right(x2) << 1)
```

<a id="sym-1668874"></a>

## boost::icl::right_subtract_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 65 · function

```
interval_bounds boost::icl::right_subtract_bounds(interval_bounds x1,interval_bounds x2)
```

AST · строки 65–66

```
66 Возвращает left(x1) | ~(left(x2) >> 1)
```

<a id="sym-1668875"></a>

## boost::icl::is_complementary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 68 · function

```
bool boost::icl::is_complementary(interval_bounds x1)
```

AST · строки 68–69

```
69 Возвращает x1 == interval_bounds::right_open() || x1 == interval_bounds::left_open()
```

<a id="sym-1668876"></a>

## boost::icl::is_left_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 71 · function

```
bool boost::icl::is_left_closed(interval_bounds bounds)
```

AST · строки 71–72

```
72 Возвращает bounds.left().bits()==2
```

<a id="sym-1668877"></a>

## boost::icl::is_right_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 74 · function

```
bool boost::icl::is_right_closed(interval_bounds bounds)
```

AST · строки 74–75

```
75 Возвращает bounds.right().bits()==1
```

<a id="sym-1668878"></a>

## boost::icl::left_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 77 · function

```
std::string boost::icl::left_bracket(interval_bounds bounds)
```

AST · строки 77–78

```
78 Возвращает is_left_closed(bounds) ? "[" : "("
```

<a id="sym-1668879"></a>

## boost::icl::right_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 80 · function

```
std::string boost::icl::right_bracket(interval_bounds bounds)
```

AST · строки 80–81

```
81 Возвращает is_right_closed(bounds) ? "]" : ")"
```

<a id="sym-1668880"></a>

## boost::icl::shift_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 85 · function

```
enable_if<is_discrete<Type>,Type>::type boost::icl::shift_lower(interval_bounds decl,interval_bounds repr,const Type & low)
```

AST · строки 85–93

```
87 Если (is_left_closed(decl) && !is_left_closed(repr))
88   Возвращает icl::pred(low)
89 Иначе
89   Если (!is_left_closed(decl) && is_left_closed(repr))
90     Возвращает icl::succ(low)
91   Иначе
92     Возвращает low
```

<a id="sym-1668881"></a>

## boost::icl::shift_upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 97 · function

```
enable_if<is_discrete<Type>,Type>::type boost::icl::shift_upper(interval_bounds decl,interval_bounds repr,const Type & up)
```

AST · строки 97–105

```
99 Если (!is_right_closed(decl) && is_right_closed(repr))
100   Возвращает icl::pred(up)
101 Иначе
101   Если (is_right_closed(decl) && !is_right_closed(repr))
102     Возвращает icl::succ(up)
103   Иначе
104     Возвращает up
```

<a id="sym-1668882"></a>

## boost::icl::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 108 · function

```
std::basic_ostream<CharType,CharTraits> & boost::icl::operator <<(std::basic_ostream<CharType,CharTraits> & stream,interval_bounds const & object)
```

Границы Ctags · строки 108–113

```
112 Возвращает stream << left_bracket(object) << right_bracket(object)
```

<a id="sym-1668883"></a>

## boost::icl::outer_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 120 · function

```
boost::enable_if<has_dynamic_bounds<IntervalT>,interval_bounds>::type boost::icl::outer_bounds(const IntervalT & x1,const IntervalT & x2)
```

AST · строки 120–121

```
121 Возвращает outer_bounds(x1.bounds(), x2.bounds())
```

<a id="sym-1668884"></a>

## boost::icl::inner_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 126 · function

```
boost::enable_if<has_dynamic_bounds<IntervalT>,interval_bounds>::type boost::icl::inner_bounds(const IntervalT & x1,const IntervalT & x2)
```

AST · строки 126–127

```
127 Возвращает inner_bounds(x1.bounds(), x2.bounds())
```

<a id="sym-1668885"></a>

## boost::icl::left_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 132 · function

```
boost::enable_if<has_dynamic_bounds<IntervalT>,interval_bounds>::type boost::icl::left_bounds(const IntervalT & x1,const IntervalT & x2)
```

AST · строки 132–133

```
133 Возвращает left_bounds(x1.bounds(), x2.bounds())
```

<a id="sym-1668886"></a>

## boost::icl::right_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 138 · function

```
boost::enable_if<has_dynamic_bounds<IntervalT>,interval_bounds>::type boost::icl::right_bounds(const IntervalT & x1,const IntervalT & x2)
```

AST · строки 138–139

```
139 Возвращает right_bounds(x1.bounds(), x2.bounds())
```

<a id="sym-1668887"></a>

## boost::icl::left_subtract_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 144 · function

```
boost::enable_if<has_dynamic_bounds<IntervalT>,interval_bounds>::type boost::icl::left_subtract_bounds(const IntervalT & x1,const IntervalT & x2)
```

AST · строки 144–145

```
145 Возвращает left_subtract_bounds(x1.bounds(), x2.bounds())
```

<a id="sym-1668888"></a>

## boost::icl::right_subtract_bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_bounds.hpp, строка 150 · function

```
boost::enable_if<has_dynamic_bounds<IntervalT>,interval_bounds>::type boost::icl::right_subtract_bounds(const IntervalT & x1,const IntervalT & x2)
```

AST · строки 150–151

```
151 Возвращает right_subtract_bounds(x1.bounds(), x2.bounds())
```

<a id="sym-1668889"></a>

## boost::icl::make_segment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 27 · function

```
enable_if<is_interval_map<Type>,typename Type::segment_type>::type boost::icl::make_segment(const typename Type::element_type & element)
```

AST · строки 27–32

```
29 Операция — typedef typename Type::interval_type interval_type;
30 Операция — typedef typename Type::segment_type segment_type;
31 Возвращает segment_type(icl::singleton<interval_type>(element.key), element.data)
```

<a id="sym-1668890"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 43 · function

```
enable_if<is_interval_map<Type>,bool>::type boost::icl::contains(const Type & super,const typename Type::element_type & key_value_pair)
```

AST · строки 43–48

```
45 Операция — typedef typename Type::const_iterator const_iterator;
46 Объявляет — const_iterator it_ = icl::find(super, key_value_pair.key);
47 Возвращает it_ != super.end() && (*it_).second == key_value_pair.data
```

<a id="sym-1668891"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 52 · function

```
enable_if<is_interval_map<Type>,bool>::type boost::icl::contains(const Type & super,const typename Type::segment_type & sub_segment)
```

AST · строки 52–73

```
54 Операция — typedef typename Type::interval_type interval_type;
55 Операция — typedef typename Type::const_iterator const_iterator;
57 Объявляет — interval_type sub_interval = sub_segment.first;
58 Если (icl::is_empty(sub_interval))
59   Возвращает true
61 Объявляет — std::pair<const_iterator, const_iterator> exterior = super.equal_range(sub_interval);
62 Если (exterior.first == exterior.second)
63   Возвращает false
65 Объявляет — const_iterator last_overlap = prior(exterior.second);
67 Если (!(sub_segment.second == exterior.first->second) )
68   Возвращает false
70 Возвращает icl::contains(hull(exterior.first->first, last_overlap->first), sub_interval) && Interval_Map::is_joinable(super, exterior.first, last_overlap)
```

<a id="sym-1668892"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 77 · function

```
enable_if<is_concept_compatible<is_interval_map,Type,CoType>,bool>::type boost::icl::contains(const Type & super,const CoType & sub)
```

Возвращает результат Interval_Set::within с аргументами sub, super. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Interval_Set::within(sub, super)
```

<a id="sym-1668893"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 91 · function

```
enable_if<mpl::and_<is_interval_map<Type>,is_total<Type>,is_cross_derivative<Type,CoType>>,bool>::type boost::icl::contains(const Type &,const CoType &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-1668894"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 103 · function

```
enable_if<mpl::and_<is_interval_map<Type>,mpl::not_<is_total<Type>>>,bool>::type boost::icl::contains(const Type & super,const typename Type::domain_type & key)
```

AST · строки 103–106

```
105 Возвращает icl::find(super, key) != super.end()
```

<a id="sym-1668895"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 112 · function

```
enable_if<mpl::and_<is_interval_map<Type>,mpl::not_<is_total<Type>>>,bool>::type boost::icl::contains(const Type & super,const typename Type::interval_type & sub_interval)
```

AST · строки 112–128

```
114 Операция — typedef typename Type::const_iterator const_iterator;
116 Если (icl::is_empty(sub_interval))
117   Возвращает true
119 Объявляет — std::pair<const_iterator, const_iterator> exterior = super.equal_range(sub_interval);
120 Если (exterior.first == exterior.second)
121   Возвращает false
123 Объявляет — const_iterator last_overlap = prior(exterior.second);
125 Возвращает icl::contains(hull(exterior.first->first, last_overlap->first), sub_interval) && Interval_Set::is_joinable(super, exterior.first, last_overlap)
```

<a id="sym-1668896"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 134 · function

```
boost::icl::contains(const Type & super,const KeyT & sub)
```

Возвращает результат Interval_Set::within с аргументами sub, super. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает Interval_Set::within(sub, super)
```

<a id="sym-1668897"></a>

## boost::icl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 147 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::add(Type & object,const typename Type::segment_type & operand)
```

Возвращает результат object.add с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает object.add(operand)
```

<a id="sym-1668898"></a>

## boost::icl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 154 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::add(Type & object,const typename Type::element_type & operand)
```

AST · строки 154–157

```
156 Возвращает icl::add(object, make_segment<Type>(operand))
```

<a id="sym-1668899"></a>

## boost::icl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 164 · function

```
enable_if<is_interval_map<Type>,typename Type::iterator>::type boost::icl::add(Type & object,typename Type::iterator prior_,const typename Type::segment_type & operand)
```

Возвращает результат object.add с аргументами prior_, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–168

```
167 Возвращает object.add(prior_, operand)
```

<a id="sym-1668900"></a>

## boost::icl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 178 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::insert(Type & object,const typename Type::segment_type & operand)
```

Возвращает результат object.insert с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает object.insert(operand)
```

<a id="sym-1668901"></a>

## boost::icl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 185 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::insert(Type & object,const typename Type::element_type & operand)
```

AST · строки 185–188

```
187 Возвращает icl::insert(object, make_segment<Type>(operand))
```

<a id="sym-1668902"></a>

## boost::icl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 195 · function

```
enable_if<is_interval_map<Type>,typename Type::iterator>::type boost::icl::insert(Type & object,typename Type::iterator prior,const typename Type::segment_type & operand)
```

Возвращает результат object.insert с аргументами prior, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–199

```
198 Возвращает object.insert(prior, operand)
```

<a id="sym-1668903"></a>

## boost::icl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 210 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::erase(Type & object,const typename Type::interval_type & operand)
```

Возвращает результат object.erase с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает object.erase(operand)
```

<a id="sym-1668904"></a>

## boost::icl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 217 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::erase(Type & object,const typename Type::domain_type & operand)
```

AST · строки 217–221

```
219 Операция — typedef typename Type::interval_type interval_type;
220 Возвращает icl::erase(object, icl::singleton<interval_type>(operand))
```

<a id="sym-1668905"></a>

## boost::icl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 228 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::erase(Type & object,const typename Type::segment_type & operand)
```

Возвращает результат object.erase с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает object.erase(operand)
```

<a id="sym-1668906"></a>

## boost::icl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 235 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::erase(Type & object,const typename Type::element_type & operand)
```

AST · строки 235–238

```
237 Возвращает icl::erase(object, make_segment<Type>(operand))
```

<a id="sym-1668907"></a>

## boost::icl::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 248 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::subtract(Type & object,const typename Type::segment_type & operand)
```

Возвращает результат object.subtract с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает object.subtract(operand)
```

<a id="sym-1668908"></a>

## boost::icl::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 255 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::subtract(Type & object,const typename Type::element_type & operand)
```

AST · строки 255–258

```
257 Возвращает icl::subtract(object, make_segment<Type>(operand))
```

<a id="sym-1668909"></a>

## boost::icl::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 265 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::subtract(Type & object,const typename Type::domain_type & operand)
```

Возвращает результат object.erase с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает object.erase(operand)
```

<a id="sym-1668910"></a>

## boost::icl::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 272 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::subtract(Type & object,const typename Type::interval_type & operand)
```

Возвращает результат object.erase с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает object.erase(operand)
```

<a id="sym-1668911"></a>

## boost::icl::set_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 285 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::set_at(Type & object,const typename Type::segment_type & operand)
```

AST · строки 285–289

```
287 Вызывает icl::erase(object, operand.first)
288 Возвращает icl::insert(object, operand)
```

<a id="sym-1668912"></a>

## boost::icl::set_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 293 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::set_at(Type & object,const typename Type::element_type & operand)
```

AST · строки 293–296

```
295 Возвращает icl::set_at(object, make_segment<Type>(operand))
```

<a id="sym-1668913"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 306 · function

```
enable_if<is_interval_map<Type>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const typename Type::element_type & operand)
```

AST · строки 306–311

```
310 Вызывает object.add_intersection(section, make_segment<Type>(operand))
```

<a id="sym-1668914"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 315 · function

```
enable_if<is_interval_map<Type>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const typename Type::segment_type & operand)
```

Передаёт управление object.add_intersection с аргументами section, operand. Сам вызов записан как отдельная инструкция.

AST · строки 315–319

```
318 Вызывает object.add_intersection(section, operand)
```

<a id="sym-1668915"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 331 · function

```
enable_if<mpl::and_<is_total<Type>,is_concept_compatible<is_interval_map,Type,MapT>>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const MapT & operand)
```

AST · строки 331–335

```
333 Обновляет section операцией += с object
334 Обновляет section операцией += с operand
```

<a id="sym-1668916"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 347 · function

```
enable_if<mpl::and_<mpl::not_<is_total<Type>>,is_concept_compatible<is_interval_map,Type,MapT>>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const MapT & operand)
```

AST · строки 347–361

```
351 Операция — typedef typename MapT::const_iterator const_iterator;
353 Если (operand.empty())
354   Завершает вызов без значения
355 Объявляет — const_iterator common_lwb, common_upb;
356 Если (!Set::common_range(common_lwb, common_upb, operand, object))
357   Завершает вызов без значения
358 Объявляет — const_iterator it_ = common_lwb;
359 Цикл с условием — while(it_ != common_upb)
360   Вызывает add_intersection(section, object, *it_++)
```

<a id="sym-1668917"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 368 · function

```
enable_if<is_interval_map<Type>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const typename Type::domain_type & key_value)
```

AST · строки 368–378

```
371 Операция — typedef typename Type::interval_type interval_type;
372 Операция — typedef typename Type::segment_type segment_type;
373 Операция — typedef typename Type::const_iterator const_iterator;
375 Объявляет — const_iterator it_ = icl::find(object, key_value);
376 Если (it_ != object.end())
377   Вызывает add(section, segment_type(interval_type(key_value),(*it_).second))
```

<a id="sym-1668918"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 382 · function

```
enable_if<is_interval_map<Type>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const typename Type::interval_type & inter_val)
```

AST · строки 382–406

```
385 Операция — typedef typename Type::interval_type interval_type;
386 Операция — typedef typename Type::value_type value_type;
387 Операция — typedef typename Type::const_iterator const_iterator;
388 Операция — typedef typename Type::iterator iterator;
390 Если (icl::is_empty(inter_val))
391   Завершает вызов без значения
393 Объявляет — std::pair<const_iterator, const_iterator> exterior = object.equal_range(inter_val);
395 Если (exterior.first == exterior.second)
396   Завершает вызов без значения
398 Объявляет — iterator prior_ = section.end();
399 Цикл — for(const_iterator it_=exterior.first; it_ != exterior.second; it_++)
401   Объявляет — interval_type common_interval = (*it_).first & inter_val;
402   Если (!icl::is_empty(common_interval))
403     Записывает в prior_ значение add(section, prior_, value_type(common_interval, (*it_).second) )
```

<a id="sym-1668919"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 410 · function

```
enable_if<is_concept_combinable<is_interval_map,is_interval_set,Type,KeySetT>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const KeySetT & key_set)
```

AST · строки 410–424

```
412 Операция — typedef typename KeySetT::const_iterator const_iterator;
414 Если (icl::is_empty(key_set))
415   Завершает вызов без значения
417 Объявляет — const_iterator common_lwb, common_upb;
418 Если (!Set::common_range(common_lwb, common_upb, key_set, object))
419   Завершает вызов без значения
421 Объявляет — const_iterator it_ = common_lwb;
422 Цикл с условием — while(it_ != common_upb)
423   Вызывает add_intersection(section, object, *it_++)
```

<a id="sym-1668920"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 435 · function

```
boost::icl::intersects(const Type &,const OperandT &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 435–438

```
437 Возвращает true
```

<a id="sym-1668921"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 445 · function

```
boost::icl::intersects(const Type & object,const OperandT & operand)
```

AST · строки 445–450

```
447 Объявляет — Type intersection;
448 Вызывает icl::add_intersection(intersection, object, operand)
449 Возвращает !icl::is_empty(intersection)
```

<a id="sym-1668922"></a>

## boost::icl::intersects

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 456 · function

```
boost::icl::intersects(const Type & object,const OperandT & operand)
```

AST · строки 456–459

```
458 Возвращает icl::intersects(object, make_segment<Type>(operand))
```

<a id="sym-1668923"></a>

## boost::icl::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 469 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::flip(Type & object,const typename Type::segment_type & operand)
```

Возвращает результат object.flip с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает object.flip(operand)
```

<a id="sym-1668924"></a>

## boost::icl::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 476 · function

```
enable_if<is_interval_map<Type>,Type>::type & boost::icl::flip(Type & object,const typename Type::element_type & operand)
```

AST · строки 476–479

```
478 Возвращает icl::flip(object, make_segment<Type>(operand))
```

<a id="sym-1668925"></a>

## boost::icl::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 491 · function

```
boost::icl::flip(Type & object,const OperandT &)
```

AST · строки 491–495

```
493 Вызывает object.clear()
494 Возвращает object
```

<a id="sym-1668926"></a>

## boost::icl::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 511 · function

```
boost::icl::flip(Type & object,const OperandT & operand)
```

AST с фрагментами · строки 511–523

```
513 Операция — typedef typename Type::codomain_type codomain_type;
515 Обновляет object операцией += с operand
516 Фрагмент с неоднозначным синтаксисом — ICL_FORALL(typename Type, it_, object) (*it_).
517 Записывает в second значение identity_element<codomain_type>::value()
519 Если (mpl::not_<is_interval_splitter<Type> >::value)
520   Вызывает icl::join(object)
522 Возвращает object
```

<a id="sym-1668927"></a>

## boost::icl::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 538 · function

```
boost::icl::flip(Type & object,const OperandT & operand)
```

AST · строки 538–561

```
540 Операция — typedef typename OperandT::const_iterator const_iterator;
543 Объявляет — const_iterator common_lwb, common_upb;
545 Если (!Set::common_range(common_lwb, common_upb, operand, object))
546   Возвращает object += operand
548 Объявляет — const_iterator it_ = operand.begin();
551 Цикл с условием — while(it_ != common_lwb)
552   Вызывает icl::add(object, *it_++)
554 Цикл с условием — while(it_ != common_upb)
555   Вызывает icl::flip(object, *it_++)
557 Цикл с условием — while(it_ != operand.end())
558   Вызывает icl::add(object, *it_++)
560 Возвращает object
```

<a id="sym-1668928"></a>

## boost::icl::domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 569 · function

```
enable_if<is_concept_combinable<is_interval_set,is_interval_map,SetT,Type>,SetT>::type & boost::icl::domain(SetT & result,const Type & object)
```

AST с фрагментами · строки 569–578

```
571 Операция — typedef typename SetT::iterator set_iterator;
572 Вызывает result.clear()
573 Объявляет — set_iterator prior_ = result.end();
574 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, it_, object)
575 Записывает в prior_ значение icl::insert(result, prior_, (*it_).first)
577 Возвращает result
```

<a id="sym-1668929"></a>

## boost::icl::between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 583 · function

```
enable_if<is_concept_combinable<is_interval_set,is_interval_map,SetT,Type>,SetT>::type & boost::icl::between(SetT & in_between,const Type & object)
```

AST · строки 583–599

```
585 Операция — typedef typename Type::const_iterator const_iterator;
586 Операция — typedef typename SetT::iterator set_iterator;
587 Вызывает in_between.clear()
588 Объявляет — const_iterator it_ = object.begin(), pred_;
589 Объявляет — set_iterator prior_ = in_between.end();
591 Если (it_ != object.end())
592   Записывает в pred_ значение it_++
594 Цикл с условием — while(it_ != object.end())
595   Записывает в prior_ значение icl::insert(in_between, prior_, between((*pred_++).first, (*it_++).first))
598 Возвращает in_between
```

<a id="sym-1668930"></a>

## boost::icl::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 606 · function

```
enable_if<is_interval_map<MapT>,MapT>::type & boost::icl::erase_if(const Predicate & pred,MapT & object)
```

AST · строки 606–614

```
608 Объявляет — typename MapT::iterator it_ = object.begin();
609 Цикл с условием — while(it_ != object.end())
610   Если (pred(*it_))
611     Вызывает object.erase(it_++)
612   Иначе
612     Операция — ++it_
613 Возвращает object
```

<a id="sym-1668931"></a>

## boost::icl::add_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 618 · function

```
enable_if<is_interval_map<MapT>,MapT>::type & boost::icl::add_if(const Predicate & pred,MapT & object,const MapT & src)
```

AST · строки 618–626

```
620 Объявляет — typename MapT::const_iterator it_ = src.begin();
621 Цикл с условием — while(it_ != src.end())
622   Если (pred(*it_))
623     Вызывает icl::add(object, *it_++)
625 Возвращает object
```

<a id="sym-1668932"></a>

## boost::icl::assign_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 630 · function

```
enable_if<is_interval_map<MapT>,MapT>::type & boost::icl::assign_if(const Predicate & pred,MapT & object,const MapT & src)
```

AST · строки 630–634

```
632 Вызывает icl::clear(object)
633 Возвращает add_if(object, src, pred)
```

<a id="sym-1668933"></a>

## boost::icl::absorb_identities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 643 · function

```
enable_if<mpl::and_<is_interval_map<Type>,absorbs_identities<Type>>,Type>::type & boost::icl::absorb_identities(Type & object)
```

AST · строки 643–646

```
645 Возвращает object
```

<a id="sym-1668934"></a>

## boost::icl::absorb_identities

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 651 · function

```
enable_if<mpl::and_<is_interval_map<Type>,mpl::not_<absorbs_identities<Type>>>,Type>::type & boost::icl::absorb_identities(Type & object)
```

AST · строки 651–655

```
653 Операция — typedef typename Type::segment_type segment_type;
654 Возвращает icl::erase_if(content_is_identity_element<segment_type>(), object)
```

<a id="sym-1668935"></a>

## boost::icl::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_map.hpp, строка 663 · function

```
enable_if<is_interval_map<Type>,std::basic_ostream<CharType,CharTraits>>::type & boost::icl::operator <<(std::basic_ostream<CharType,CharTraits> & stream,const Type & object)
```

AST с фрагментами · строки 663–670

```
665 Операция — stream << "{"
666 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, it_, object)
667 Операция — stream << "(" << (*it_).first << "->" << (*it_).second << ")"
669 Возвращает stream << "}"
```

<a id="sym-1668936"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 28 · function

```
enable_if<is_interval_set<Type>,bool>::type boost::icl::contains(const Type & super,const typename Type::element_type & element)
```

AST · строки 28–31

```
30 Возвращает !(icl::find(super, element) == super.end())
```

<a id="sym-1668937"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 35 · function

```
enable_if<is_interval_set<Type>,bool>::type boost::icl::contains(const Type & super,const typename Type::segment_type & inter_val)
```

AST · строки 35–51

```
37 Операция — typedef typename Type::const_iterator const_iterator;
38 Если (icl::is_empty(inter_val))
39   Возвращает true
41 Объявляет — std::pair<const_iterator, const_iterator> exterior = super.equal_range(inter_val);
43 Если (exterior.first == exterior.second)
44   Возвращает false
46 Объявляет — const_iterator last_overlap = cyclic_prior(super, exterior.second);
48 Возвращает icl::contains(hull(*(exterior.first), *last_overlap), inter_val) && Interval_Set::is_joinable(super, exterior.first, last_overlap)
```

<a id="sym-1668938"></a>

## boost::icl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 56 · function

```
enable_if<has_same_concept<is_interval_set,Type,OperandT>,bool>::type boost::icl::contains(const Type & super,const OperandT & sub)
```

Возвращает результат Interval_Set::contains с аргументами super, sub. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает Interval_Set::contains(super, sub)
```

<a id="sym-1668939"></a>

## boost::icl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 69 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::add(Type & object,const typename Type::segment_type & operand)
```

Возвращает результат object.add с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает object.add(operand)
```

<a id="sym-1668940"></a>

## boost::icl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 76 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::add(Type & object,const typename Type::element_type & operand)
```

AST · строки 76–80

```
78 Операция — typedef typename Type::segment_type segment_type;
79 Возвращает icl::add(object, icl::singleton<segment_type>(operand))
```

<a id="sym-1668941"></a>

## boost::icl::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 87 · function

```
enable_if<is_interval_set<Type>,typename Type::iterator>::type boost::icl::add(Type & object,typename Type::iterator prior,const typename Type::segment_type & operand)
```

Возвращает результат object.add с аргументами prior, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–91

```
90 Возвращает object.add(prior, operand)
```

<a id="sym-1668942"></a>

## boost::icl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 101 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::insert(Type & object,const typename Type::segment_type & operand)
```

Возвращает результат icl::add с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает icl::add(object, operand)
```

<a id="sym-1668943"></a>

## boost::icl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 108 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::insert(Type & object,const typename Type::element_type & operand)
```

Возвращает результат icl::add с аргументами object, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает icl::add(object, operand)
```

<a id="sym-1668944"></a>

## boost::icl::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 118 · function

```
enable_if<is_interval_set<Type>,typename Type::iterator>::type boost::icl::insert(Type & object,typename Type::iterator prior,const typename Type::segment_type & operand)
```

Возвращает результат icl::add с аргументами object, prior, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–122

```
121 Возвращает icl::add(object, prior, operand)
```

<a id="sym-1668945"></a>

## boost::icl::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 132 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::subtract(Type & object,const typename Type::segment_type & operand)
```

Возвращает результат object.subtract с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает object.subtract(operand)
```

<a id="sym-1668946"></a>

## boost::icl::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 139 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::subtract(Type & object,const typename Type::element_type & operand)
```

AST · строки 139–143

```
141 Операция — typedef typename Type::segment_type segment_type;
142 Возвращает icl::subtract(object, icl::singleton<segment_type>(operand))
```

<a id="sym-1668947"></a>

## boost::icl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 153 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::erase(Type & object,const typename Type::segment_type & minuend)
```

Возвращает результат icl::subtract с аргументами object, minuend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает icl::subtract(object, minuend)
```

<a id="sym-1668948"></a>

## boost::icl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 160 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::erase(Type & object,const typename Type::element_type & minuend)
```

Возвращает результат icl::subtract с аргументами object, minuend. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает icl::subtract(object, minuend)
```

<a id="sym-1668949"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 173 · function

```
enable_if<is_interval_set<Type>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const typename Type::element_type & operand)
```

AST · строки 173–180

```
176 Операция — typedef typename Type::const_iterator const_iterator;
177 Объявляет — const_iterator found = icl::find(object, operand);
178 Если (found != object.end())
179   Вызывает icl::add(section, operand)
```

<a id="sym-1668950"></a>

## boost::icl::add_intersection

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 185 · function

```
enable_if<is_interval_set<Type>,void>::type boost::icl::add_intersection(Type & section,const Type & object,const typename Type::segment_type & segment)
```

AST · строки 185–207

```
188 Операция — typedef typename Type::const_iterator const_iterator;
189 Операция — typedef typename Type::iterator iterator;
190 Операция — typedef typename Type::interval_type interval_type;
192 Если (icl::is_empty(segment))
193   Завершает вызов без значения
195 Объявляет — std::pair<const_iterator, const_iterator> exterior = object.equal_range(segment);
197 Если (exterior.first == exterior.second)
198   Завершает вызов без значения
200 Объявляет — iterator prior_ = section.end();
201 Цикл — for(const_iterator it_=exterior.first; it_ != exterior.second; it_++)
203   Объявляет — interval_type common_interval = key_value<Type>(it_) & segment;
204   Если (!icl::is_empty(common_interval))
205     Записывает в prior_ значение section.insert(prior_, common_interval)
```

<a id="sym-1668951"></a>

## boost::icl::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 217 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::flip(Type & object,const typename Type::element_type & operand)
```

AST · строки 217–223

```
219 Если (icl::contains(object, operand))
220   Возвращает object -= operand
221 Иначе
222   Возвращает object += operand
```

<a id="sym-1668952"></a>

## boost::icl::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 227 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::flip(Type & object,const typename Type::segment_type & segment)
```

AST · строки 227–262

```
229 Операция — typedef typename Type::const_iterator const_iterator;
230 Операция — typedef typename Type::interval_type interval_type;
234 Объявляет — interval_type span = segment;
235 Объявляет — std::pair<const_iterator, const_iterator> exterior = object.equal_range(span);
238 Объявляет — const_iterator fst_ = exterior.first;
239 Объявляет — const_iterator end_ = exterior.second;
241 Объявляет — interval_type covered, left_over;
242 Объявляет — const_iterator it_ = fst_;
243 Цикл с условием — while(it_ != end_)
245   Записывает в covered значение *it_++
249   Записывает в left_over значение right_subtract(span, covered)
250   Вызывает icl::subtract(object, span & covered)
251   Вызывает icl::add(object, left_over)
256   Записывает в span значение left_subtract(span, covered)
260 Вызывает icl::add(object, span)
261 Возвращает object
```

<a id="sym-1668953"></a>

## boost::icl::flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 267 · function

```
enable_if<is_concept_compatible<is_interval_set,Type,OperandT>,Type>::type & boost::icl::flip(Type & object,const OperandT & operand)
```

AST · строки 267–292

```
269 Операция — typedef typename OperandT::const_iterator const_iterator;
271 Если (operand.empty())
272   Возвращает object
274 Объявляет — const_iterator common_lwb, common_upb;
276 Если (!Set::common_range(common_lwb, common_upb, operand, object))
277   Возвращает object += operand
279 Объявляет — const_iterator it_ = operand.begin();
282 Цикл с условием — while(it_ != common_lwb)
283   Вызывает icl::add(object, *it_++)
285 Цикл с условием — while(it_ != common_upb)
286   Вызывает icl::flip(object, *it_++)
288 Цикл с условием — while(it_ != operand.end())
289   Вызывает icl::add(object, *it_++)
291 Возвращает object
```

<a id="sym-1668954"></a>

## boost::icl::domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 299 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::domain(Type & dom,const Type & object)
```

AST · строки 299–311

```
301 Операция — typedef typename Type::const_iterator const_iterator;
302 Операция — typedef typename Type::iterator iterator;
303 Вызывает dom.clear()
304 Объявляет — const_iterator it_ = object.begin();
305 Объявляет — iterator prior_ = dom.end();
307 Цикл с условием — while(it_ != object.end())
308   Записывает в prior_ значение icl::insert(dom, prior_, *it_++)
310 Возвращает dom
```

<a id="sym-1668955"></a>

## boost::icl::between

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 315 · function

```
enable_if<is_interval_set<Type>,Type>::type & boost::icl::between(Type & in_between,const Type & object)
```

AST · строки 315–331

```
317 Операция — typedef typename Type::const_iterator const_iterator;
318 Операция — typedef typename Type::iterator iterator;
319 Вызывает in_between.clear()
320 Объявляет — const_iterator it_ = object.begin(), pred_;
321 Объявляет — iterator prior_ = in_between.end();
323 Если (it_ != object.end())
324   Записывает в pred_ значение it_++
326 Цикл с условием — while(it_ != object.end())
327   Записывает в prior_ значение icl::insert(in_between, prior_, icl::between(*pred_++, *it_++))
330 Возвращает in_between
```

<a id="sym-1668956"></a>

## boost::icl::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set.hpp, строка 340 · function

```
enable_if<is_interval_set<Type>,std::basic_ostream<CharType,CharTraits>>::type & boost::icl::operator <<(std::basic_ostream<CharType,CharTraits> & stream,const Type & object)
```

AST с фрагментами · строки 340–347

```
342 Операция — stream << "{"
343 Фрагмент с неоднозначным синтаксисом — ICL_const_FORALL(typename Type, it_, object)
344 Операция — stream << (*it_)
346 Возвращает stream << "}"
```

<a id="sym-1668957"></a>

## boost::icl::co_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/interval_set_value.hpp, строка 23 · function

```
enable_if<is_interval_set<Type>,typename Type::codomain_type>::type boost::icl::co_value(Iterator value_)
```

AST · строки 23–27

```
25 Операция — typedef typename Type::codomain_type codomain_type;
26 Возвращает icl::is_empty(*value_)? codomain_type() : (*value_).lower()
```

<a id="sym-1668958"></a>

## boost::icl::segmental::is_joinable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/joinable.hpp, строка 21 · function

```
enable_if<is_interval_set<Type>,bool>::type boost::icl::segmental::is_joinable(typename Type::iterator it_,typename Type::iterator next_,Type * =0)
```

Возвращает результат touches с аргументами *it_, *next_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает touches(*it_, *next_)
```

<a id="sym-1668959"></a>

## boost::icl::segmental::is_joinable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/joinable.hpp, строка 28 · function

```
enable_if<is_interval_map<Type>,bool>::type boost::icl::segmental::is_joinable(typename Type::iterator it_,typename Type::iterator next_,Type * =0)
```

AST · строки 28–32

```
30 Возвращает touches((*it_).first, (*next_).first) && (*it_).second == (*next_).second
```

<a id="sym-1668960"></a>

## boost::icl::key_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/map_value.hpp, строка 23 · function

```
enable_if<is_map<Type>,const typename Type::key_type>::type & boost::icl::key_value(Iterator it_)
```

AST · строки 23–26

```
25 Возвращает (*it_).first
```

<a id="sym-1668961"></a>

## boost::icl::co_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/map_value.hpp, строка 30 · function

```
enable_if<is_map<Type>,const typename Type::codomain_type>::type & boost::icl::co_value(Iterator it_)
```

AST · строки 30–33

```
32 Возвращает (*it_).second
```

<a id="sym-1668962"></a>

## boost::icl::make_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/map_value.hpp, строка 37 · function

```
enable_if<is_map<Type>,typename Type::value_type>::type boost::icl::make_value(const typename Type::key_type & key_val,const typename Type::codomain_type & co_val)
```

AST с фрагментами · строки 37–41

```
40 Возвращает typename Type::value_type(key_val, co_val)
```

<a id="sym-1668963"></a>

## boost::icl::content_is_identity_element::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/map_value.hpp, строка 48 · function

```
bool boost::icl::content_is_identity_element::operator () (const Type & value_pair) const
```

AST · строки 48–52

```
50 Возвращает value_pair.second == identity_element<typename Type::second_type>::value()
```

<a id="sym-1668964"></a>

## boost::icl::key_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/set_value.hpp, строка 22 · function

```
enable_if<is_set<Type>,const typename Type::key_type>::type & boost::icl::key_value(Iterator it_)
```

AST · строки 22–25

```
24 Возвращает *it_
```

<a id="sym-1668965"></a>

## boost::icl::make_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/concept/set_value.hpp, строка 29 · function

```
enable_if<is_set<Type>,typename Type::value_type>::type boost::icl::make_value(const typename Type::key_type & key_val,const typename codomain_type_of<Type>::type &)
```

AST с фрагментами · строки 29–33

```
32 Возвращает typename Type::value_type(key_val)
```

<a id="sym-1668966"></a>

## boost::icl::continuous_interval::continuous_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 41 · function

```
boost::icl::continuous_interval::continuous_interval()
```

AST · строки 41–48

```
42 Инициализирует — : _lwb(identity_element<DomainT>::value()), _upb(identity_element<DomainT>::value()) , _bounds(interval_bounds::right_open())
45 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
46 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
47 Вызывает BOOST_STATIC_ASSERT((icl::is_continuous<DomainT>::value))
```

<a id="sym-1668967"></a>

## boost::icl::continuous_interval::continuous_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 53 · function

```
boost::icl::continuous_interval::continuous_interval(const DomainT & val)
```

AST · строки 53–59

```
54 Инициализирует — : _lwb(val), _upb(val), _bounds(interval_bounds::closed())
56 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
57 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
58 Вызывает BOOST_STATIC_ASSERT((icl::is_continuous<DomainT>::value))
```

<a id="sym-1668968"></a>

## boost::icl::continuous_interval::continuous_interval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 62 · function

```
boost::icl::continuous_interval::continuous_interval(const DomainT & low,const DomainT & up,interval_bounds bounds=interval_bounds::right_open (),continuous_interval * =0)
```

AST · строки 62–70

```
65 Инициализирует — : _lwb(low), _upb(up), _bounds(bounds)
67 Вызывает BOOST_CONCEPT_ASSERT((DefaultConstructibleConcept<DomainT>))
68 Вызывает BOOST_CONCEPT_ASSERT((LessThanComparableConcept<DomainT>))
69 Вызывает BOOST_STATIC_ASSERT((icl::is_continuous<DomainT>::value))
```

<a id="sym-1668969"></a>

## boost::icl::continuous_interval::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 72 · function

```
domain_type boost::icl::continuous_interval::lower() const
```

AST · строки 72–72

```
72 Возвращает _lwb
```

<a id="sym-1668970"></a>

## boost::icl::continuous_interval::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 73 · function

```
domain_type boost::icl::continuous_interval::upper() const
```

AST · строки 73–73

```
73 Возвращает _upb
```

<a id="sym-1668971"></a>

## boost::icl::continuous_interval::bounds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 74 · function

```
interval_bounds boost::icl::continuous_interval::bounds() const
```

AST · строки 74–74

```
74 Возвращает _bounds
```

<a id="sym-1668972"></a>

## boost::icl::continuous_interval::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 76 · function

```
continuous_interval boost::icl::continuous_interval::open(const DomainT & lo,const DomainT & up)
```

AST · строки 76–76

```
76 Возвращает continuous_interval(lo, up, interval_bounds::open())
```

<a id="sym-1668973"></a>

## boost::icl::continuous_interval::right_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 77 · function

```
continuous_interval boost::icl::continuous_interval::right_open(const DomainT & lo,const DomainT & up)
```

AST · строки 77–77

```
77 Возвращает continuous_interval(lo, up, interval_bounds::right_open())
```

<a id="sym-1668974"></a>

## boost::icl::continuous_interval::left_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 78 · function

```
continuous_interval boost::icl::continuous_interval::left_open(const DomainT & lo,const DomainT & up)
```

AST · строки 78–78

```
78 Возвращает continuous_interval(lo, up, interval_bounds::left_open())
```

<a id="sym-1668975"></a>

## boost::icl::continuous_interval::closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 79 · function

```
continuous_interval boost::icl::continuous_interval::closed(const DomainT & lo,const DomainT & up)
```

AST · строки 79–79

```
79 Возвращает continuous_interval(lo, up, interval_bounds::closed())
```

<a id="sym-1668976"></a>

## boost::icl::interval_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 99 · function

```
interval_type boost::icl::interval_traits::construct(const domain_type & lo,const domain_type & up)
```

Возвращает результат interval_type с аргументами lo, up. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает interval_type(lo, up)
```

<a id="sym-1668977"></a>

## boost::icl::interval_traits::lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 104 · function

```
domain_type boost::icl::interval_traits::lower(const interval_type & inter_val)
```

Возвращает результат inter_val.lower без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает inter_val.lower()
```

<a id="sym-1668978"></a>

## boost::icl::interval_traits::upper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 105 · function

```
domain_type boost::icl::interval_traits::upper(const interval_type & inter_val)
```

Возвращает результат inter_val.upper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает inter_val.upper()
```

<a id="sym-1668979"></a>

## boost::icl::dynamic_interval_traits::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 120 · function

```
interval_type boost::icl::dynamic_interval_traits::construct(const domain_type lo,const domain_type up,interval_bounds bounds)
```

AST · строки 120–124

```
122 Возвращает icl::continuous_interval<DomainT,Compare>(lo, up, bounds, static_cast<icl::continuous_interval<DomainT,Compare>* >(0) )
```

<a id="sym-1668980"></a>

## boost::icl::dynamic_interval_traits::construct_bounded

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 126 · function

```
interval_type boost::icl::dynamic_interval_traits::construct_bounded(const bounded_value<DomainT> & lo,const bounded_value<DomainT> & up)
```

AST · строки 126–135

```
129 Возвращает icl::continuous_interval<DomainT,Compare> ( lo.value(), up.value(), lo.bound().left() | up.bound().right(), static_cast<icl::continuous_interval<DomainT,Compare>* >(0) )
```

<a id="sym-1668981"></a>

## boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 145 · prototype

```
boost::icl::interval_bound_type::BOOST_STATIC_CONSTANT(bound_type,value=interval_bounds::dynamic)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1668982"></a>

## boost::icl::is_continuous_interval::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 152 · prototype

```
boost::icl::is_continuous_interval::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1668983"></a>

## boost::icl::type_to_string::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 158 · function

```
std::string boost::icl::type_to_string::apply()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ICL_CONTINUOUS_INTERVAL_HPP_JOFA_100327
```

AST · строки 158–159

```
159 Возвращает "cI<"+ type_to_string<DomainT>::apply() +">"
```

<a id="sym-1668984"></a>

## boost::icl::value_size::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/continuous_interval.hpp, строка 165 · function

```
std::size_t boost::icl::value_size::apply(const icl::continuous_interval<DomainT> &)
```

AST · строки 165–166

```
166 Возвращает 2
```

<a id="sym-1668985"></a>

## boost::icl::co_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/associated_value.hpp, строка 23 · function

```
boost::icl::co_equal(typename Type::const_iterator left_,typename CoType::const_iterator right_,const Type * =0,const CoType * =0)
```

AST · строки 23–27

```
26 Возвращает co_value<Type>(left_) == co_value<CoType>(right_)
```

<a id="sym-1668986"></a>

## boost::icl::co_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/associated_value.hpp, строка 33 · function

```
boost::icl::co_equal(typename Type::const_iterator,typename CoType::const_iterator,const Type * =0,const CoType * =0)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–37

```
36 Возвращает true
```

<a id="sym-1668987"></a>

## boost::icl::BOOST_CONCEPT_USAGE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/concept_check.hpp, строка 19 · function

```
boost::icl::BOOST_CONCEPT_USAGE(EqualComparable)
```

Передаёт управление require_boolean_expr с аргументами _left == _right. Сам вызов записан как отдельная инструкция.

AST · строки 19–21

```
20 Вызывает require_boolean_expr(_left == _right)
```

<a id="sym-1668988"></a>

## boost::icl::Interval_Set::element_comparer::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_comparer.hpp, строка 29 · prototype

```
boost::icl::Interval_Set::element_comparer::BOOST_STATIC_CONSTANT(bool,_compare_codomain=(mpl::and_<is_map<LeftT>,is_map<RightT>>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1668989"></a>

## boost::icl::Interval_Set::element_comparer::element_comparer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_comparer.hpp, строка 32 · function

```
boost::icl::Interval_Set::element_comparer::element_comparer(const LeftT & left,const RightT & right,const LeftIterT & left_end,const RightIterT & right_end)
```

AST · строки 32–38

```
36 Инициализирует — : _left(left), _right(right), _left_end(left_end), _right_end(right_end), _result(equal)
38 Пустое тело функции.
```

<a id="sym-1668990"></a>

## boost::icl::Interval_Set::element_comparer::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_comparer.hpp, строка 49 · function

```
int boost::icl::Interval_Set::element_comparer::result() const
```

AST · строки 49–49

```
49 Возвращает _result
```

<a id="sym-1668991"></a>

## boost::icl::Interval_Set::element_comparer::covalues_are_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_comparer.hpp, строка 51 · function

```
bool boost::icl::Interval_Set::element_comparer::covalues_are_equal(LeftIterT & left,RightIterT & right)
```

AST · строки 51–58

```
53 Если (co_value<LeftT>(left) < co_value<RightT>(right))
54   Записывает в _result значение less
55 Если (co_value<RightT>(right) < co_value<LeftT>(left))
56   Записывает в _result значение greater
57 Возвращает _result == equal
```

<a id="sym-1668992"></a>

## boost::icl::Interval_Set::element_comparer::proceed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_comparer.hpp, строка 60 · function

```
int boost::icl::Interval_Set::element_comparer::proceed(LeftIterT & left,RightIterT & right)
```

AST · строки 60–80

```
62 Если (upper_less(key_value<LeftT>(left), key_value<RightT>(right)))
64   Записывает в _prior_left значение left
65   Операция — ++left
66   Возвращает nextleft
68 Иначе
68   Если (upper_less(key_value<RightT>(right), key_value<LeftT>(left)))
70     Записывает в _prior_right значение right
71     Операция — ++right
72     Возвращает nextright
74   Иначе
76     Операция — ++left
77     Операция — ++right
78     Возвращает nextboth
```

<a id="sym-1668993"></a>

## boost::icl::Interval_Set::element_comparer::next_both

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_comparer.hpp, строка 82 · function

```
int boost::icl::Interval_Set::element_comparer::next_both(LeftIterT & left,RightIterT & right)
```

AST · строки 82–116

```
84 Если (left == _left_end)
86   Записывает в _result значение (right == _right_end) ? equal : less
87   Возвращает stop
91 Если (right == _right_end)
93   Записывает в _result значение greater
94   Возвращает stop
98 Если (lower_less(key_value<LeftT>(left), key_value<RightT>(right)))
101   Записывает в _result значение less
102   Возвращает stop
105 Если (lower_less(key_value<LeftT>(right), key_value<RightT>(left)))
108   Записывает в _result значение greater
109   Возвращает stop
112 Если (_compare_codomain && !covalues_are_equal(left, right))
113   Возвращает stop
115 Возвращает proceed(left, right)
```

<a id="sym-1668994"></a>

## boost::icl::Interval_Set::element_comparer::next_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_comparer.hpp, строка 118 · function

```
int boost::icl::Interval_Set::element_comparer::next_left(LeftIterT & left,RightIterT & right)
```

AST · строки 118–138

```
120 Если (left == _left_end)
123   Записывает в _result значение less
124   Возвращает stop
127 Если (!key_value<LeftT>(_prior_left).touches(key_value<LeftT>(left)))
130   Записывает в _result значение greater
131   Возвращает stop
134 Если (_compare_codomain && !covalues_are_equal(left, right))
135   Возвращает stop
137 Возвращает proceed(left, right)
```

<a id="sym-1668995"></a>

## boost::icl::Interval_Set::element_comparer::next_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_comparer.hpp, строка 140 · function

```
int boost::icl::Interval_Set::element_comparer::next_right(LeftIterT & left,RightIterT & right)
```

AST · строки 140–161

```
142 Если (right == _right_end)
145   Записывает в _result значение greater
146   Возвращает stop
149 Если (!key_value<RightT>(_prior_right).touches(key_value<RightT>(right)))
153   Записывает в _result значение less
154   Возвращает stop
157 Если (_compare_codomain && !covalues_are_equal(left, right))
158   Возвращает stop
160 Возвращает proceed(left, right)
```

<a id="sym-1668996"></a>

## boost::icl::Interval_Set::element_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_comparer.hpp, строка 176 · function

```
int boost::icl::Interval_Set::element_compare(const LeftT & left,const RightT & right,typename LeftT::const_iterator left_begin,typename LeftT::const_iterator left_end,typename RightT::const_iterator right_begin,typename RightT::const_iterator right_end)
```

AST · строки 176–202

```
186 Операция — typedef element_comparer<LeftT,RightT> Step;
187 Объявляет — Step step(left, right, left_end, right_end);
189 Объявляет — typename LeftT::const_iterator left_ = left_begin;
190 Объявляет — typename RightT::const_iterator right_ = right_begin;
192 Объявляет — int state = Step::nextboth;
193 Цикл с условием — while(state != Step::stop)
195   Выбор ветви — switch(state)
196     Ветка Step::nextboth
196       Записывает в state значение step.next_both (left_, right_)
196       Выходит из ближайшего цикла или switch — break;
197     Ветка Step::nextleft
197       Записывает в state значение step.next_left (left_, right_)
197       Выходит из ближайшего цикла или switch — break;
198     Ветка Step::nextright
198       Записывает в state значение step.next_right(left_, right_)
198       Выходит из ближайшего цикла или switch — break;
201 Возвращает step.result()
```

<a id="sym-1668997"></a>

## boost::icl::is_std_pair::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 24 · prototype

```
boost::icl::is_std_pair::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1668998"></a>

## boost::icl::is_std_pair::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 31 · prototype

```
boost::icl::is_std_pair::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1668999"></a>

## boost::icl::is_reverse::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 55 · prototype

```
boost::icl::is_reverse::BOOST_STATIC_CONSTANT(bool,value=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1669000"></a>

## boost::icl::is_reverse::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/icl/detail/element_iterator.hpp, строка 62 · prototype

```
boost::icl::is_reverse::BOOST_STATIC_CONSTANT(bool,value=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

