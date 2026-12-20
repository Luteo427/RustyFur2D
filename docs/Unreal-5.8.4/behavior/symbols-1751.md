# Записи 1750001–1751000

[По модулям](README.md) · [Предыдущий том](symbols-1750.md) · [Следующий том](symbols-1752.md)

<a id="sym-1750001"></a>

## boost::spirit::karma::detail::make_real_direct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 353 · function

```
result_type boost::spirit::karma::detail::make_real_direct::operator ()(Terminal const & term,unused_type) const
```

AST · строки 353–359

```
355 Операция — typedef tag::stateful_tag<Policies, tag::double_, T> tag_type;
356 Объявляет — using spirit::detail::get_stateful_data;
357 Возвращает result_type(T(fusion::at_c<0>(term.args)) , get_stateful_data<tag_type>::call(term.term))
```

<a id="sym-1750002"></a>

## boost::spirit::karma::detail::basic_real_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 407 · function

```
result_type boost::spirit::karma::detail::basic_real_literal::operator ()(T_ i,unused_type) const
```

AST · строки 407–410

```
409 Возвращает result_type(T(i))
```

<a id="sym-1750003"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real.hpp, строка 447 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 447–450

```
449 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750004"></a>

## boost::spirit::karma::real_policies::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real_policies.hpp, строка 91 · function

```
bool boost::spirit::karma::real_policies::call(OutputIterator & sink,T n,Policies const & p)
```

Возвращает результат Inserter::call_n с аргументами sink, n, p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает Inserter::call_n(sink, n, p)
```

<a id="sym-1750005"></a>

## boost::spirit::karma::real_policies::force_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real_policies.hpp, строка 105 · function

```
bool boost::spirit::karma::real_policies::force_sign(T)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–108

```
107 Возвращает false
```

<a id="sym-1750006"></a>

## boost::spirit::karma::real_policies::trailing_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real_policies.hpp, строка 120 · function

```
bool boost::spirit::karma::real_policies::trailing_zeros(T)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–124

```
123 Возвращает false
```

<a id="sym-1750007"></a>

## boost::spirit::karma::real_policies::floatfield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real_policies.hpp, строка 142 · function

```
int boost::spirit::karma::real_policies::floatfield(T n)
```

AST · строки 142–150

```
144 Если (traits::test_zero(n))
145   Возвращает fmtflags::fixed
147 Объявляет — T abs_n = traits::get_absolute_value(n);
148 Возвращает (abs_n >= 1e5 || abs_n < 1e-3) ? fmtflags::scientific : fmtflags::fixed
```

<a id="sym-1750008"></a>

## boost::spirit::karma::real_policies::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real_policies.hpp, строка 166 · function

```
unsigned boost::spirit::karma::real_policies::precision(T)
```

AST · строки 166–170

```
169 Возвращает 3
```

<a id="sym-1750009"></a>

## boost::spirit::karma::real_policies::integer_part

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real_policies.hpp, строка 185 · function

```
bool boost::spirit::karma::real_policies::integer_part(OutputIterator & sink,T n,bool sign,bool force_sign)
```

AST · строки 185–191

```
188 Возвращает sign_inserter::call( sink, traits::test_zero(n), sign, force_sign, force_sign) && int_inserter<10>::call(sink, n)
```

<a id="sym-1750010"></a>

## boost::spirit::karma::real_policies::dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real_policies.hpp, строка 214 · function

```
bool boost::spirit::karma::real_policies::dot(OutputIterator & sink,T,unsigned)
```

AST · строки 214–217

```
216 Возвращает char_inserter<>::call(sink, '.')
```

<a id="sym-1750011"></a>

## boost::spirit::karma::real_policies::fraction_part

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real_policies.hpp, строка 250 · function

```
bool boost::spirit::karma::real_policies::fraction_part(OutputIterator & sink,T n,unsigned precision_,unsigned precision)
```

AST · строки 250–268

```
254 Объявляет — using namespace std;
260 Объявляет — typename remove_const<T>::type digits = (traits::test_zero(n) ? 1 : ceil(log10(n + T(1.))));
262 Объявляет — bool r = true;
263 Цикл — for (/**/; r && digits < precision_; digits = digits + 1)
264   Записывает в r значение char_inserter<>::call(sink, '0')
265 Если (precision && r)
266   Записывает в r значение int_inserter<10>::call(sink, n)
267 Возвращает r
```

<a id="sym-1750012"></a>

## boost::spirit::karma::real_policies::exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real_policies.hpp, строка 284 · function

```
bool boost::spirit::karma::real_policies::exponent(OutputIterator & sink,long n)
```

AST · строки 284–295

```
286 Объявляет — long abs_n = traits::get_absolute_value(n);
287 Объявляет — bool r = char_inserter<CharEncoding, Tag>::call(sink, 'e') && sign_inserter::call(sink, traits::test_zero(n) , traits::test_negative(n), false);
292 Если (r && abs_n < 10)
293   Записывает в r значение char_inserter<CharEncoding, Tag>::call(sink, '0')
294 Возвращает r && int_inserter<10>::call(sink, abs_n)
```

<a id="sym-1750013"></a>

## boost::spirit::karma::real_policies::nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real_policies.hpp, строка 315 · function

```
bool boost::spirit::karma::real_policies::nan(OutputIterator & sink,T n,bool force_sign)
```

AST · строки 315–320

```
317 Возвращает sign_inserter::call( sink, false, traits::test_negative(n), force_sign) && string_inserter<CharEncoding, Tag>::call(sink, "nan")
```

<a id="sym-1750014"></a>

## boost::spirit::karma::real_policies::inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/real_policies.hpp, строка 323 · function

```
bool boost::spirit::karma::real_policies::inf(OutputIterator & sink,T n,bool force_sign)
```

AST · строки 323–328

```
325 Возвращает sign_inserter::call( sink, false, traits::test_negative(n), force_sign) && string_inserter<CharEncoding, Tag>::call(sink, "inf")
```

<a id="sym-1750015"></a>

## boost::spirit::karma::any_uint_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/uint.hpp, строка 269 · function

```
bool boost::spirit::karma::any_uint_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr)
```

AST · строки 269–278

```
272 Если (!traits::has_optional_value(attr))
273   Возвращает false
275 Возвращает uint_inserter<Radix, CharEncoding, Tag>:: call(sink, traits::extract_from<T>(attr, context)) && delimit_out(sink, d)
```

<a id="sym-1750016"></a>

## boost::spirit::karma::any_uint_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/uint.hpp, строка 284 · function

```
bool boost::spirit::karma::any_uint_generator::generate(OutputIterator &,Context &,Delimiter const &,unused_type)
```

AST с фрагментами · строки 284–292

```
290 Вызывает BOOST_SPIRIT_ASSERT_FAIL(OutputIterator, uint_not_usable_without_attribute, ())
291 Возвращает false
```

<a id="sym-1750017"></a>

## boost::spirit::karma::any_uint_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/uint.hpp, строка 295 · function

```
info boost::spirit::karma::any_uint_generator::what(Context const &)
```

Возвращает результат info с аргументами "unsigned-integer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает info("unsigned-integer")
```

<a id="sym-1750018"></a>

## boost::spirit::karma::literal_uint_generator::literal_uint_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/uint.hpp, строка 317 · function

```
boost::spirit::karma::literal_uint_generator::literal_uint_generator(typename add_const<T>::type n)
```

AST · строки 317–318

```
318 Инициализирует — : n_(n)
318 Пустое тело функции.
```

<a id="sym-1750019"></a>

## boost::spirit::karma::literal_uint_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/uint.hpp, строка 335 · function

```
bool boost::spirit::karma::literal_uint_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr) const
```

AST · строки 335–346

```
338 Операция — typedef typename attribute<Context>::type attribute_type;
339 Если (!traits::has_optional_value(attr) || n_ != traits::extract_from<attribute_type>(attr, context))
342   Возвращает false
344 Возвращает uint_inserter<Radix, CharEncoding, Tag>::call(sink, n_) && delimit_out(sink, d)
```

<a id="sym-1750020"></a>

## boost::spirit::karma::literal_uint_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/uint.hpp, строка 351 · function

```
bool boost::spirit::karma::literal_uint_generator::generate(OutputIterator & sink,Context &,Delimiter const & d,unused_type) const
```

AST · строки 351–356

```
354 Возвращает uint_inserter<Radix, CharEncoding, Tag>::call(sink, n_) && delimit_out(sink, d)
```

<a id="sym-1750021"></a>

## boost::spirit::karma::literal_uint_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/uint.hpp, строка 359 · function

```
info boost::spirit::karma::literal_uint_generator::what(Context const &)
```

Возвращает результат info с аргументами "unsigned-integer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает info("unsigned-integer")
```

<a id="sym-1750022"></a>

## boost::spirit::karma::detail::make_uint::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/uint.hpp, строка 388 · function

```
result_type boost::spirit::karma::detail::make_uint::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает result_type()
```

<a id="sym-1750023"></a>

## boost::spirit::karma::detail::make_uint_direct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/uint.hpp, строка 450 · function

```
result_type boost::spirit::karma::detail::make_uint_direct::operator ()(Terminal const & term,unused_type) const
```

AST · строки 450–453

```
452 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750024"></a>

## boost::spirit::karma::detail::basic_uint_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/uint.hpp, строка 521 · function

```
result_type boost::spirit::karma::detail::basic_uint_literal::operator ()(T_ i,unused_type) const
```

Возвращает результат result_type с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает result_type(i)
```

<a id="sym-1750025"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/numeric/uint.hpp, строка 569 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 569–572

```
571 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750026"></a>

## boost::spirit::traits::alternative_properties::element_properties::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/alternative.hpp, строка 69 · prototype

```
result<element_properties (Element)>::type boost::spirit::traits::alternative_properties::element_properties::operator ()(Element &&) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1750027"></a>

## boost::spirit::karma::base_alternative::base_alternative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/alternative.hpp, строка 108 · function

```
boost::spirit::karma::base_alternative::base_alternative(Elements const & elements)
```

AST · строки 108–109

```
109 Инициализирует — : elements(elements)
109 Пустое тело функции.
```

<a id="sym-1750028"></a>

## boost::spirit::karma::base_alternative::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/alternative.hpp, строка 114 · function

```
bool boost::spirit::karma::base_alternative::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 114–124

```
117 Операция — typedef detail::alternative_generate_function< OutputIterator, Context, Delimiter, Attribute, Strict > functor;
122 Объявляет — functor f (sink, ctx, d, attr);
123 Возвращает fusion::any(elements, f)
```

<a id="sym-1750029"></a>

## boost::spirit::karma::base_alternative::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/alternative.hpp, строка 127 · function

```
info boost::spirit::karma::base_alternative::what(Context & context) const
```

AST · строки 127–133

```
129 Объявляет — info result("alternative");
130 Вызывает fusion::for_each(elements, spirit::detail::what_function<Context>(result, context))
132 Возвращает result
```

<a id="sym-1750030"></a>

## boost::spirit::karma::alternative::alternative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/alternative.hpp, строка 145 · function

```
boost::spirit::karma::alternative::alternative(Elements const & elements)
```

AST · строки 145–146

```
146 Инициализирует — : base_alternative_(elements)
146 Пустое тело функции.
```

<a id="sym-1750031"></a>

## boost::spirit::karma::strict_alternative::strict_alternative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/alternative.hpp, строка 156 · function

```
boost::spirit::karma::strict_alternative::strict_alternative(Elements const & elements)
```

AST · строки 156–157

```
157 Инициализирует — : base_alternative_(elements)
157 Пустое тело функции.
```

<a id="sym-1750032"></a>

## boost::spirit::karma::and_predicate::and_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/and_predicate.hpp, строка 50 · function

```
boost::spirit::karma::and_predicate::and_predicate(Subject const & subject)
```

AST · строки 50–51

```
51 Инициализирует — : subject(subject)
51 Пустое тело функции.
```

<a id="sym-1750033"></a>

## boost::spirit::karma::and_predicate::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/and_predicate.hpp, строка 56 · function

```
bool boost::spirit::karma::and_predicate::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 56–62

```
60 Объявляет — detail::disable_output<OutputIterator> disable(sink);
61 Возвращает subject.generate(sink, ctx, d, attr)
```

<a id="sym-1750034"></a>

## boost::spirit::karma::and_predicate::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/and_predicate.hpp, строка 65 · function

```
info boost::spirit::karma::and_predicate::what(Context & context) const
```

AST · строки 65–68

```
67 Возвращает info("and-predicate", subject.what(context))
```

<a id="sym-1750035"></a>

## boost::spirit::karma::base_kleene::generate_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/kleene.hpp, строка 52 · function

```
bool boost::spirit::karma::base_kleene::generate_subject(F f,Attribute const &,mpl::false_) const
```

AST · строки 52–58

```
54 Объявляет — bool r = !f(subject);
55 Если (!r && !f.is_at_end())
56   Вызывает f.next()
57 Возвращает true
```

<a id="sym-1750036"></a>

## boost::spirit::karma::base_kleene::generate_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/kleene.hpp, строка 61 · function

```
bool boost::spirit::karma::base_kleene::generate_subject(F f,Attribute const &,mpl::true_) const
```

AST · строки 61–64

```
63 Возвращает !f(subject)
```

<a id="sym-1750037"></a>

## boost::spirit::karma::base_kleene::generate_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/kleene.hpp, строка 70 · function

```
bool boost::spirit::karma::base_kleene::generate_subject(F f,unused_type,mpl::false_) const
```

AST · строки 70–73

```
72 Возвращает !f(subject)
```

<a id="sym-1750038"></a>

## boost::spirit::karma::base_kleene::base_kleene

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/kleene.hpp, строка 95 · function

```
boost::spirit::karma::base_kleene::base_kleene(Subject const & subject)
```

AST · строки 95–96

```
96 Инициализирует — : subject(subject)
96 Пустое тело функции.
```

<a id="sym-1750039"></a>

## boost::spirit::karma::base_kleene::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/kleene.hpp, строка 101 · function

```
bool boost::spirit::karma::base_kleene::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 101–131

```
104 Операция — typedef detail::fail_function< OutputIterator, Context, Delimiter> fail_function;
107 Операция — typedef typename traits::container_iterator< typename add_const<Attribute>::type >::type iterator_type;
111 Операция — typedef typename traits::make_indirect_iterator<iterator_type>::type indirect_iterator_type;
114 Операция — typedef detail::pass_container< fail_function, Attribute, indirect_iterator_type, mpl::false_> pass_container;
118 Объявляет — iterator_type it = traits::begin(attr);
119 Объявляет — iterator_type end = traits::end(attr);
121 Объявляет — pass_container pass(fail_function(sink, ctx, d), indirect_iterator_type(it), indirect_iterator_type(end));
125 Цикл с условием — while (!pass.is_at_end())
127   Если (!generate_subject(pass, attr, Strict()))
128     Выходит из ближайшего цикла или switch — break;
130 Возвращает detail::sink_is_good(sink)
```

<a id="sym-1750040"></a>

## boost::spirit::karma::base_kleene::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/kleene.hpp, строка 134 · function

```
info boost::spirit::karma::base_kleene::what(Context & context) const
```

AST · строки 134–137

```
136 Возвращает info("kleene", subject.what(context))
```

<a id="sym-1750041"></a>

## boost::spirit::karma::kleene::kleene

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/kleene.hpp, строка 148 · function

```
boost::spirit::karma::kleene::kleene(Subject const & subject)
```

AST · строки 148–149

```
149 Инициализирует — : base_kleene_(subject)
149 Пустое тело функции.
```

<a id="sym-1750042"></a>

## boost::spirit::karma::strict_kleene::strict_kleene

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/kleene.hpp, строка 158 · function

```
boost::spirit::karma::strict_kleene::strict_kleene(Subject const & subject)
```

AST · строки 158–159

```
159 Инициализирует — : base_kleene_(subject)
159 Пустое тело функции.
```

<a id="sym-1750043"></a>

## boost::spirit::karma::base_list::generate_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/list.hpp, строка 50 · function

```
bool boost::spirit::karma::base_list::generate_left(F f,Attribute const &,mpl::false_) const
```

AST · строки 50–63

```
54 Цикл с условием — while (!f.is_at_end())
56   Объявляет — bool r = !f(left);
57   Если (r)
58     Возвращает true
59   Если (!f.is_at_end())
60     Вызывает f.next()
62 Возвращает false
```

<a id="sym-1750044"></a>

## boost::spirit::karma::base_list::generate_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/list.hpp, строка 66 · function

```
bool boost::spirit::karma::base_list::generate_left(F f,Attribute const &,mpl::true_) const
```

AST · строки 66–69

```
68 Возвращает !f(left)
```

<a id="sym-1750045"></a>

## boost::spirit::karma::base_list::generate_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/list.hpp, строка 75 · function

```
bool boost::spirit::karma::base_list::generate_left(F f,unused_type,mpl::false_) const
```

AST · строки 75–78

```
77 Возвращает !f(left)
```

<a id="sym-1750046"></a>

## boost::spirit::karma::base_list::base_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/list.hpp, строка 100 · function

```
boost::spirit::karma::base_list::base_list(Left const & left,Right const & right)
```

AST · строки 100–102

```
101 Инициализирует — : left(left), right(right)
102 Пустое тело функции.
```

<a id="sym-1750047"></a>

## boost::spirit::karma::base_list::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/list.hpp, строка 107 · function

```
bool boost::spirit::karma::base_list::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 107–151

```
110 Операция — typedef detail::fail_function< OutputIterator, Context, Delimiter > fail_function;
114 Операция — typedef typename traits::container_iterator< typename add_const<Attribute>::type >::type iterator_type;
118 Операция — typedef typename traits::make_indirect_iterator<iterator_type>::type indirect_iterator_type;
121 Операция — typedef detail::pass_container< fail_function, Attribute, indirect_iterator_type, mpl::false_> pass_container;
125 Объявляет — iterator_type it = traits::begin(attr);
126 Объявляет — iterator_type end = traits::end(attr);
128 Объявляет — pass_container pass(fail_function(sink, ctx, d), indirect_iterator_type(it), indirect_iterator_type(end));
131 Если (generate_left(pass, attr, Strict()))
133   Цикл с условием — while (!pass.is_at_end())
136     Объявляет — detail::enable_buffering<OutputIterator> buffering(sink);
138     Объявляет — detail::disable_counting<OutputIterator> nocounting(sink);
140     Если (!right.generate(sink, ctx, d, unused))
141       Возвращает false
143     Если (!generate_left(pass, attr, Strict()))
144       Выходит из ближайшего цикла или switch — break;
146     Вызывает buffering.buffer_copy()
148   Возвращает detail::sink_is_good(sink)
150 Возвращает false
```

<a id="sym-1750048"></a>

## boost::spirit::karma::base_list::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/list.hpp, строка 154 · function

```
info boost::spirit::karma::base_list::what(Context & context) const
```

AST · строки 154–158

```
156 Возвращает info("list", std::make_pair(left.what(context), right.what(context)))
```

<a id="sym-1750049"></a>

## boost::spirit::karma::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/list.hpp, строка 170 · function

```
boost::spirit::karma::list::list(Left const & left,Right const & right)
```

AST · строки 170–171

```
171 Инициализирует — : base_list_(left, right)
171 Пустое тело функции.
```

<a id="sym-1750050"></a>

## boost::spirit::karma::strict_list::strict_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/list.hpp, строка 180 · function

```
boost::spirit::karma::strict_list::strict_list(Left const & left,Right const & right)
```

AST · строки 180–181

```
181 Инициализирует — : base_list_(left, right)
181 Пустое тело функции.
```

<a id="sym-1750051"></a>

## boost::spirit::karma::not_predicate::not_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/not_predicate.hpp, строка 51 · function

```
boost::spirit::karma::not_predicate::not_predicate(Subject const & subject)
```

AST · строки 51–52

```
52 Инициализирует — : subject(subject)
52 Пустое тело функции.
```

<a id="sym-1750052"></a>

## boost::spirit::karma::not_predicate::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/not_predicate.hpp, строка 57 · function

```
bool boost::spirit::karma::not_predicate::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 57–63

```
61 Объявляет — detail::disable_output<OutputIterator> disable(sink);
62 Возвращает !subject.generate(sink, ctx, d, attr)
```

<a id="sym-1750053"></a>

## boost::spirit::karma::not_predicate::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/not_predicate.hpp, строка 66 · function

```
info boost::spirit::karma::not_predicate::what(Context & context) const
```

AST · строки 66–69

```
68 Возвращает info("not-predicate", subject.what(context))
```

<a id="sym-1750054"></a>

## boost::spirit::karma::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/optional.hpp, строка 60 · function

```
boost::spirit::karma::optional::optional(Subject const & subject)
```

AST · строки 60–61

```
61 Инициализирует — : subject(subject)
61 Пустое тело функции.
```

<a id="sym-1750055"></a>

## boost::spirit::karma::optional::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/optional.hpp, строка 66 · function

```
bool boost::spirit::karma::optional::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 66–72

```
69 Если (traits::has_optional_value(attr))
70   Вызывает subject.generate(sink, ctx, d, traits::optional_value(attr))
71 Возвращает sink_is_good(sink)
```

<a id="sym-1750056"></a>

## boost::spirit::karma::optional::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/optional.hpp, строка 75 · function

```
info boost::spirit::karma::optional::what(Context & context) const
```

AST · строки 75–78

```
77 Возвращает info("optional", subject.what(context))
```

<a id="sym-1750057"></a>

## boost::spirit::karma::base_plus::generate_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/plus.hpp, строка 53 · function

```
bool boost::spirit::karma::base_plus::generate_subject(F f,Attribute const &,bool & result,mpl::false_) const
```

AST · строки 53–61

```
55 Объявляет — bool r = !f(subject);
56 Если (r)
57   Записывает в result значение true
58 Иначе
58   Если (!f.is_at_end())
59     Вызывает f.next()
60 Возвращает true
```

<a id="sym-1750058"></a>

## boost::spirit::karma::base_plus::generate_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/plus.hpp, строка 64 · function

```
bool boost::spirit::karma::base_plus::generate_subject(F f,Attribute const &,bool & result,mpl::true_) const
```

AST · строки 64–70

```
66 Объявляет — bool r = !f(subject);
67 Если (r)
68   Записывает в result значение true
69 Возвращает r
```

<a id="sym-1750059"></a>

## boost::spirit::karma::base_plus::generate_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/plus.hpp, строка 76 · function

```
bool boost::spirit::karma::base_plus::generate_subject(F f,unused_type,bool & result,mpl::false_) const
```

AST · строки 76–82

```
78 Объявляет — bool r = f(subject);
79 Если (!r)
80   Записывает в result значение true
81 Возвращает !r
```

<a id="sym-1750060"></a>

## boost::spirit::karma::base_plus::base_plus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/plus.hpp, строка 107 · function

```
boost::spirit::karma::base_plus::base_plus(Subject const & subject)
```

AST · строки 107–108

```
108 Инициализирует — : subject(subject)
108 Пустое тело функции.
```

<a id="sym-1750061"></a>

## boost::spirit::karma::base_plus::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/plus.hpp, строка 113 · function

```
bool boost::spirit::karma::base_plus::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 113–149

```
116 Операция — typedef detail::fail_function< OutputIterator, Context, Delimiter> fail_function;
119 Операция — typedef typename traits::container_iterator< typename add_const<Attribute>::type >::type iterator_type;
123 Операция — typedef typename traits::make_indirect_iterator<iterator_type>::type indirect_iterator_type;
126 Операция — typedef detail::pass_container< fail_function, Attribute, indirect_iterator_type, mpl::false_> pass_container;
130 Объявляет — iterator_type it = traits::begin(attr);
131 Объявляет — iterator_type end = traits::end(attr);
134 Если (traits::compare(it, end))
135   Возвращает false
137 Объявляет — pass_container pass(fail_function(sink, ctx, d), indirect_iterator_type(it), indirect_iterator_type(end));
142 Объявляет — bool result = false;
143 Цикл с условием — while (!pass.is_at_end())
145   Если (!generate_subject(pass, attr, result, Strict()))
146     Выходит из ближайшего цикла или switch — break;
148 Возвращает result && detail::sink_is_good(sink)
```

<a id="sym-1750062"></a>

## boost::spirit::karma::base_plus::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/plus.hpp, строка 152 · function

```
info boost::spirit::karma::base_plus::what(Context & context) const
```

AST · строки 152–155

```
154 Возвращает info("plus", subject.what(context))
```

<a id="sym-1750063"></a>

## boost::spirit::karma::plus::plus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/plus.hpp, строка 166 · function

```
boost::spirit::karma::plus::plus(Subject const & subject)
```

AST · строки 166–167

```
167 Инициализирует — : base_plus_(subject)
167 Пустое тело функции.
```

<a id="sym-1750064"></a>

## boost::spirit::karma::strict_plus::strict_plus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/plus.hpp, строка 176 · function

```
boost::spirit::karma::strict_plus::strict_plus(Subject const & subject)
```

AST · строки 176–177

```
177 Инициализирует — : base_plus_(subject)
177 Пустое тело функции.
```

<a id="sym-1750065"></a>

## boost::spirit::traits::sequence_properties::element_properties::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/sequence.hpp, строка 81 · prototype

```
result<element_properties (Element)>::type boost::spirit::traits::sequence_properties::element_properties::operator ()(Element &&) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1750066"></a>

## boost::spirit::karma::base_sequence::base_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/sequence.hpp, строка 102 · function

```
boost::spirit::karma::base_sequence::base_sequence(Elements const & elements)
```

AST · строки 102–103

```
103 Инициализирует — : elements(elements)
103 Пустое тело функции.
```

<a id="sym-1750067"></a>

## boost::spirit::karma::base_sequence::generate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/sequence.hpp, строка 136 · function

```
bool boost::spirit::karma::base_sequence::generate_impl(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute & attr_,Pred1,Pred2) const
```

AST · строки 136–170

```
139 Операция — typedef detail::fail_function< OutputIterator, Context, Delimiter> fail_function;
141 Операция — typedef traits::attribute_not_unused<Context> predicate;
145 Операция — typedef typename attribute<Context>::type_ attr_type_;
146 Объявляет — typename traits::wrap_if_not_tuple<Attribute , typename mpl::and_< traits::one_element_sequence<attr_type_> , mpl::not_<traits::one_element_sequence<Attribute> > >::type >::type attr(attr_);
154 Объявляет — bool r = spirit::any_if(elements, attr , fail_function(sink, ctx, d), predicate());
157 Операция — typedef typename traits::attribute_size<Attribute>::type size_type;
160 Возвращает !r && (!Strict::value || // This ignores container element count (which is not good), // but allows valid attributes to succeed. This will lead to // false positives (failing generators, even if they shouldn't) // if the embedded component is restricting the number of // container elements it consumes (i.e. repeat). This solution // is not optimal but much better than letting _all_ repetitive // components fail. Pred1::value || size_type(traits::sequence_size<attr_type_>::value) == traits::size(attr_))
```

<a id="sym-1750068"></a>

## boost::spirit::karma::base_sequence::generate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/sequence.hpp, строка 177 · function

```
bool boost::spirit::karma::base_sequence::generate_impl(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr_,mpl::true_,mpl::false_) const
```

AST · строки 177–205

```
182 Операция — typedef detail::fail_function< OutputIterator, Context, Delimiter> fail_function;
185 Операция — typedef typename traits::container_iterator< typename add_const<Attribute>::type >::type iterator_type;
189 Операция — typedef typename traits::make_indirect_iterator<iterator_type>::type indirect_iterator_type;
192 Операция — typedef detail::pass_container< fail_function, Attribute, indirect_iterator_type, mpl::true_> pass_container;
196 Объявляет — iterator_type begin = traits::begin(attr_);
197 Объявляет — iterator_type end = traits::end(attr_);
199 Объявляет — pass_container pass(fail_function(sink, ctx, d), indirect_iterator_type(begin), indirect_iterator_type(end));
201 Объявляет — bool r = fusion::any(elements, pass);
204 Возвращает !r && (!Strict::value || begin == end)
```

<a id="sym-1750069"></a>

## boost::spirit::karma::base_sequence::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/sequence.hpp, строка 212 · function

```
bool boost::spirit::karma::base_sequence::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 212–224

```
215 Операция — typedef typename traits::is_container<Attribute>::type is_container;
218 Операция — typedef typename attribute<Context>::type_ attr_type_;
219 Операция — typedef typename traits::one_element_sequence<attr_type_>::type is_one_element_sequence;
222 Возвращает generate_impl(sink, ctx, d, attr, is_container() , is_one_element_sequence())
```

<a id="sym-1750070"></a>

## boost::spirit::karma::base_sequence::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/sequence.hpp, строка 227 · function

```
info boost::spirit::karma::base_sequence::what(Context & context) const
```

AST · строки 227–233

```
229 Объявляет — info result("sequence");
230 Вызывает fusion::for_each(elements, spirit::detail::what_function<Context>(result, context))
232 Возвращает result
```

<a id="sym-1750071"></a>

## boost::spirit::karma::sequence::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/sequence.hpp, строка 244 · function

```
boost::spirit::karma::sequence::sequence(Elements const & subject)
```

AST · строки 244–245

```
245 Инициализирует — : base_sequence_(subject)
245 Пустое тело функции.
```

<a id="sym-1750072"></a>

## boost::spirit::karma::strict_sequence::strict_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/operator/sequence.hpp, строка 255 · function

```
boost::spirit::karma::strict_sequence::strict_sequence(Elements const & subject)
```

AST · строки 255–256

```
256 Инициализирует — : base_sequence_(subject)
256 Пустое тело функции.
```

<a id="sym-1750073"></a>

## boost::spirit::traits::begin_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/phoenix_attributes.hpp, строка 49 · function

```
type boost::spirit::traits::begin_container::call(phoenix::actor<Eval> const & f)
```

AST · строки 49–52

```
51 Возвращает f
```

<a id="sym-1750074"></a>

## boost::spirit::traits::end_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/phoenix_attributes.hpp, строка 59 · function

```
type boost::spirit::traits::end_container::call(phoenix::actor<Eval> const & f)
```

AST · строки 59–62

```
61 Возвращает f
```

<a id="sym-1750075"></a>

## boost::spirit::traits::deref_iterator::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/phoenix_attributes.hpp, строка 69 · function

```
type boost::spirit::traits::deref_iterator::call(phoenix::actor<Eval> const & f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает f()
```

<a id="sym-1750076"></a>

## boost::spirit::traits::next_iterator::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/phoenix_attributes.hpp, строка 79 · function

```
type boost::spirit::traits::next_iterator::call(phoenix::actor<Eval> const & f)
```

AST · строки 79–82

```
81 Возвращает f
```

<a id="sym-1750077"></a>

## boost::spirit::traits::compare_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/phoenix_attributes.hpp, строка 89 · function

```
bool boost::spirit::traits::compare_iterators::call(phoenix::actor<Eval> const &,phoenix::actor<Eval> const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–92

```
91 Возвращает false
```

<a id="sym-1750078"></a>

## boost::spirit::traits::extract_from_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/phoenix_attributes.hpp, строка 117 · function

```
type boost::spirit::traits::extract_from_attribute::call(phoenix::actor<Eval> const & f,Context & context)
```

Возвращает результат f с аргументами unused, context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает f(unused, context)
```

<a id="sym-1750079"></a>

## boost::spirit::karma::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/reference.hpp, строка 33 · function

```
boost::spirit::karma::reference::reference(Subject & subject)
```

AST · строки 33–34

```
34 Инициализирует — : ref(subject)
34 Пустое тело функции.
```

<a id="sym-1750080"></a>

## boost::spirit::karma::reference::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/reference.hpp, строка 43 · function

```
bool boost::spirit::karma::reference::generate(OutputIterator & sink,Context & context,Delimiter const & delim,Attribute const & attr) const
```

AST · строки 43–47

```
46 Возвращает ref.get().generate(sink, context, delim, attr)
```

<a id="sym-1750081"></a>

## boost::spirit::karma::reference::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/reference.hpp, строка 53 · function

```
bool boost::spirit::karma::reference::generate(OutputIterator & sink,Context & context,Delimiter const & delim,unused_type) const
```

AST · строки 53–57

```
56 Возвращает ref.get().generate(sink, context, delim, context.attributes)
```

<a id="sym-1750082"></a>

## boost::spirit::karma::reference::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/reference.hpp, строка 62 · function

```
bool boost::spirit::karma::reference::generate(OutputIterator & sink,unused_type,Delimiter const & delim,unused_type) const
```

AST · строки 62–66

```
65 Возвращает ref.get().generate(sink, unused, delim, unused)
```

<a id="sym-1750083"></a>

## boost::spirit::karma::reference::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/reference.hpp, строка 69 · function

```
info boost::spirit::karma::reference::what(Context & context) const
```

AST · строки 69–73

```
72 Возвращает ref.get().what(context)
```

<a id="sym-1750084"></a>

## boost::spirit::karma::detail::format_manip::format_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 40 · function

```
boost::spirit::karma::detail::format_manip::format_manip(Expr const & xpr,Delimiter const & d,Attribute const & a)
```

AST · строки 40–41

```
41 Инициализирует — : expr(xpr), delim(d), pre(delimit_flag::dont_predelimit), attr(a)
41 Пустое тело функции.
```

<a id="sym-1750085"></a>

## boost::spirit::karma::detail::format_manip::format_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 43 · function

```
boost::spirit::karma::detail::format_manip::format_manip(Expr const & xpr,Delimiter const & d,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit,Attribute const & a)
```

AST · строки 43–45

```
45 Инициализирует — : expr(xpr), delim(d), pre(pre_delimit), attr(a)
45 Пустое тело функции.
```

<a id="sym-1750086"></a>

## boost::spirit::karma::detail::format_manip::BOOST_SCOPED_ENUM

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 49 · prototype

```
boost::spirit::karma::detail::format_manip::BOOST_SCOPED_ENUM(delimit_flag) const
```

[Одноимённые определения макроса](macros.md#macro-131)

<a id="sym-1750087"></a>

## boost::spirit::karma::detail::format_manip::format_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 56 · function

```
boost::spirit::karma::detail::format_manip::format_manip(Expr const & xpr,Delimiter const & d,Attribute const & a)
```

AST · строки 56–57

```
57 Инициализирует — : expr(xpr), delim(d), pre(delimit_flag::dont_predelimit), attr(a)
57 Пустое тело функции.
```

<a id="sym-1750088"></a>

## boost::spirit::karma::detail::format_manip::format_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 59 · function

```
boost::spirit::karma::detail::format_manip::format_manip(Expr const & xpr,Delimiter const & d,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit,Attribute const & a)
```

AST · строки 59–61

```
61 Инициализирует — : expr(xpr), delim(d), pre(pre_delimit), attr(a)
61 Пустое тело функции.
```

<a id="sym-1750089"></a>

## boost::spirit::karma::detail::format_manip::BOOST_SCOPED_ENUM

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 65 · prototype

```
boost::spirit::karma::detail::format_manip::BOOST_SCOPED_ENUM(delimit_flag) const
```

[Одноимённые определения макроса](macros.md#macro-131)

<a id="sym-1750090"></a>

## boost::spirit::karma::detail::format_manip::format_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 72 · function

```
boost::spirit::karma::detail::format_manip::format_manip(Expr const & xpr,Delimiter const & d,Attribute const & a)
```

AST · строки 72–73

```
73 Инициализирует — : expr(xpr), delim(d), pre(delimit_flag::dont_predelimit), attr(a)
73 Пустое тело функции.
```

<a id="sym-1750091"></a>

## boost::spirit::karma::detail::format_manip::format_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 75 · function

```
boost::spirit::karma::detail::format_manip::format_manip(Expr const & xpr,Delimiter const & d,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit,Attribute const & a)
```

AST · строки 75–77

```
77 Инициализирует — : expr(xpr), delim(d), pre(pre_delimit), attr(a)
77 Пустое тело функции.
```

<a id="sym-1750092"></a>

## boost::spirit::karma::detail::format_manip::BOOST_SCOPED_ENUM

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 81 · prototype

```
boost::spirit::karma::detail::format_manip::BOOST_SCOPED_ENUM(delimit_flag) const
```

[Одноимённые определения макроса](macros.md#macro-131)

<a id="sym-1750093"></a>

## boost::spirit::karma::detail::format::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 97 · prototype

```
boost::spirit::karma::detail::format::BOOST_SPIRIT_ASSERT_MATCH(karma::domain,Expr)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
Report invalid expression error as early as possible.
If you got an error_invalid_expression error message here,
then the expression (Expr) is not a valid spirit karma expression.
Did you intend to use the auto_ facilities while forgetting to
#include <boost/spirit/include/karma_format_auto.hpp>?
```

<a id="sym-1750094"></a>

## boost::spirit::karma::detail::format::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 106 · function

```
type boost::spirit::karma::detail::format::call(Expr const & expr)
```

Возвращает результат type с аргументами expr, unused, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает type(expr, unused, unused)
```

<a id="sym-1750095"></a>

## boost::spirit::karma::detail::format_delimited::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 121 · prototype

```
boost::spirit::karma::detail::format_delimited::BOOST_SPIRIT_ASSERT_MATCH(karma::domain,Expr)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
Report invalid expression error as early as possible.
If you got an error_invalid_expression error message here,
then the expression (Expr) is not a valid spirit karma expression.
Did you intend to use the auto_ facilities while forgetting to
#include <boost/spirit/include/karma_format_auto.hpp>?
```

<a id="sym-1750096"></a>

## boost::spirit::karma::detail::format_delimited::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 130 · function

```
type boost::spirit::karma::detail::format_delimited::call(Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit)
```

AST · строки 130–140

```
138 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Delimiter)
139 Возвращает type(expr, delimiter, pre_delimit, unused)
```

<a id="sym-1750097"></a>

## boost::spirit::karma::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 147 · function

```
std::basic_ostream<Char,Traits> & boost::spirit::karma::detail::operator <<(std::basic_ostream<Char,Traits> & os,format_manip<Expr,CopyExpr,CopyAttr> const & fm)
```

AST · строки 147–156

```
150 Объявляет — karma::ostream_iterator<Char, Char, Traits> sink(os);
151 Если (!karma::generate (sink, fm.expr))
153   Вызывает os.setstate(std::basic_ostream<Char, Traits>::failbit)
155 Возвращает os
```

<a id="sym-1750098"></a>

## boost::spirit::karma::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 162 · function

```
std::basic_ostream<Char,Traits> & boost::spirit::karma::detail::operator <<(std::basic_ostream<Char,Traits> & os,format_manip<Expr,CopyExpr,CopyAttr,unused_type,Attribute> const & fm)
```

AST · строки 162–171

```
165 Объявляет — karma::ostream_iterator<Char, Char, Traits> sink(os);
166 Если (!karma::generate(sink, fm.expr, fm.attr))
168   Вызывает os.setstate(std::basic_ostream<Char, Traits>::failbit)
170 Возвращает os
```

<a id="sym-1750099"></a>

## boost::spirit::karma::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 176 · function

```
std::basic_ostream<Char,Traits> & boost::spirit::karma::detail::operator <<(std::basic_ostream<Char,Traits> & os,format_manip<Expr,CopyExpr,CopyAttr,Delimiter> const & fm)
```

AST · строки 176–185

```
179 Объявляет — karma::ostream_iterator<Char, Char, Traits> sink(os);
180 Если (!karma::generate_delimited(sink, fm.expr, fm.delim, fm.pre))
182   Вызывает os.setstate(std::basic_ostream<Char, Traits>::failbit)
184 Возвращает os
```

<a id="sym-1750100"></a>

## boost::spirit::karma::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip.hpp, строка 192 · function

```
std::basic_ostream<Char,Traits> & boost::spirit::karma::detail::operator <<(std::basic_ostream<Char,Traits> & os,format_manip<Expr,CopyExpr,CopyAttr,Delimiter,Attribute> const & fm)
```

AST · строки 192–201

```
195 Объявляет — karma::ostream_iterator<Char, Char, Traits> sink(os);
196 Если (!karma::generate_delimited(sink, fm.expr, fm.delim, fm.pre, fm.attr))
198   Вызывает os.setstate(std::basic_ostream<Char, Traits>::failbit)
200 Возвращает os
```

<a id="sym-1750101"></a>

## boost::spirit::karma::detail::format::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip_auto.hpp, строка 31 · function

```
type boost::spirit::karma::detail::format::call(Expr const & expr)
```

AST · строки 31–34

```
33 Возвращает type(create_generator<Expr>(), unused, expr)
```

<a id="sym-1750102"></a>

## boost::spirit::karma::detail::format_delimited::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/detail/format_manip_auto.hpp, строка 47 · function

```
type boost::spirit::karma::detail::format_delimited::call(Expr const & expr,Delimiter const & delimiter,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit)
```

AST · строки 47–52

```
51 Возвращает type(create_generator<Expr>(), delimiter, pre_delimit, expr)
```

<a id="sym-1750103"></a>

## boost::spirit::karma::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/format_manip.hpp, строка 27 · function

```
detail::format<Expr>::type boost::spirit::karma::format(Expr const & expr)
```

AST · строки 27–30

```
29 Возвращает detail::format<Expr>::call(expr)
```

<a id="sym-1750104"></a>

## boost::spirit::karma::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/format_manip.hpp, строка 34 · function

```
detail::format_manip<Expr,mpl::false_,mpl::false_,unused_type,Attribute> boost::spirit::karma::format(Expr const & expr,Attribute const & attr)
```

AST · строки 34–46

```
38 Объявляет — using karma::detail::format_manip;
43 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
44 Возвращает format_manip<Expr, mpl::false_, mpl::false_, unused_type, Attribute>( expr, unused, attr)
```

<a id="sym-1750105"></a>

## boost::spirit::karma::format_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/format_manip.hpp, строка 51 · function

```
detail::format_delimited<Expr,Delimiter>::type boost::spirit::karma::format_delimited(Expr const & expr,Delimiter const & d,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit=delimit_flag::dont_predelimit)
```

AST · строки 51–58

```
57 Возвращает detail::format_delimited<Expr, Delimiter>::call(expr, d, pre_delimit)
```

<a id="sym-1750106"></a>

## boost::spirit::karma::format_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/format_manip.hpp, строка 62 · function

```
detail::format_manip<Expr,mpl::false_,mpl::false_,Delimiter,Attribute> boost::spirit::karma::format_delimited(Expr const & xpr,Delimiter const & d,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit,Attribute const & attr)
```

AST · строки 62–77

```
68 Объявляет — using karma::detail::format_manip;
73 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
74 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Delimiter)
75 Возвращает format_manip<Expr, mpl::false_, mpl::false_, Delimiter, Attribute>( xpr, d, pre_delimit, attr)
```

<a id="sym-1750107"></a>

## boost::spirit::karma::format_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/format_manip.hpp, строка 81 · function

```
detail::format_manip<Expr,mpl::false_,mpl::false_,Delimiter,Attribute> boost::spirit::karma::format_delimited(Expr const & xpr,Delimiter const & d,Attribute const & attr)
```

AST · строки 81–95

```
86 Объявляет — using karma::detail::format_manip;
91 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
92 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Delimiter)
93 Возвращает format_manip<Expr, mpl::false_, mpl::false_, Delimiter, Attribute>( xpr, d, delimit_flag::dont_predelimit, attr)
```

<a id="sym-1750108"></a>

## boost::spirit::karma::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/format_manip.hpp, строка 100 · function

```
std::basic_ostream<Char,Traits> & boost::spirit::karma::operator <<(std::basic_ostream<Char,Traits> & os,generator<Derived> const & g)
```

AST · строки 100–115

```
102 Операция — typedef traits::properties_of< typename result_of::compile<karma::domain, Derived>::type > properties;
105 Операция — typedef karma::ostream_iterator<Char, Char, Traits> outiter_type;
107 Объявляет — outiter_type target_sink(os);
108 Объявляет — karma::detail::output_iterator<outiter_type, properties> sink(target_sink);
110 Если (!g.derived().generate(sink, unused, unused, unused))
112   Вызывает os.setstate(std::basic_ostream<Char, Traits>::failbit)
114 Возвращает os
```

<a id="sym-1750109"></a>

## boost::spirit::karma::format

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/format_manip_attr.hpp, строка 48 · function

```
detail::format_manip<Expr,mpl::false_,mpl::true_,unused_type,fusion::vector<BOOST_PP_ENUM (N,BOOST_SPIRIT_KARMA_ATTRIBUTE_REFERENCE,A)>> boost::spirit::karma::format(Expr const & xpr,BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & attr))
```

AST · строки 48–64

```
50 Объявляет — using karma::detail::format_manip;
55 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
57 Операция — typedef fusion::vector< BOOST_PP_ENUM(N, BOOST_SPIRIT_KARMA_ATTRIBUTE_REFERENCE, A) > vector_type;
61 Объявляет — vector_type attr (BOOST_PP_ENUM_PARAMS(N, attr));
62 Возвращает format_manip<Expr, mpl::false_, mpl::true_, unused_type, vector_type>( xpr, unused, attr)
```

<a id="sym-1750110"></a>

## boost::spirit::karma::format_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/format_manip_attr.hpp, строка 73 · function

```
detail::format_manip<Expr,mpl::false_,mpl::true_,Delimiter,fusion::vector<BOOST_PP_ENUM (N,BOOST_SPIRIT_KARMA_ATTRIBUTE_REFERENCE,A)>> boost::spirit::karma::format_delimited(Expr const & xpr,Delimiter const & d,BOOST_SCOPED_ENUM (delimit_flag)pre_delimit,BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & attr))
```

AST · строки 73–92

```
77 Объявляет — using karma::detail::format_manip;
82 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
83 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Delimiter)
85 Операция — typedef fusion::vector< BOOST_PP_ENUM(N, BOOST_SPIRIT_KARMA_ATTRIBUTE_REFERENCE, A) > vector_type;
89 Объявляет — vector_type attr (BOOST_PP_ENUM_PARAMS(N, attr));
90 Возвращает format_manip<Expr, mpl::false_, mpl::true_, Delimiter, vector_type>( xpr, d, pre_delimit, attr)
```

<a id="sym-1750111"></a>

## boost::spirit::karma::format_delimited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/format_manip_attr.hpp, строка 100 · function

```
detail::format_manip<Expr,mpl::false_,mpl::true_,Delimiter,fusion::vector<BOOST_PP_ENUM (N,BOOST_SPIRIT_KARMA_ATTRIBUTE_REFERENCE,A)>> boost::spirit::karma::format_delimited(Expr const & xpr,Delimiter const & d,BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & attr))
```

AST · строки 100–118

```
103 Объявляет — using karma::detail::format_manip;
108 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
109 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Delimiter)
111 Операция — typedef fusion::vector< BOOST_PP_ENUM(N, BOOST_SPIRIT_KARMA_ATTRIBUTE_REFERENCE, A) > vector_type;
115 Объявляет — vector_type attr (BOOST_PP_ENUM_PARAMS(N, attr));
116 Возвращает format_manip<Expr, mpl::false_, mpl::true_, Delimiter, vector_type>( xpr, d, delimit_flag::dont_predelimit, attr)
```

<a id="sym-1750112"></a>

## boost::spirit::karma::ostream_iterator::ostream_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/ostream_iterator.hpp, строка 41 · function

```
boost::spirit::karma::ostream_iterator::ostream_iterator(ostream_type & os_,Elem const * delim_=0)
```

AST · строки 41–42

```
42 Инициализирует — : os(&os_), delim(delim_)
42 Пустое тело функции.
```

<a id="sym-1750113"></a>

## boost::spirit::karma::ostream_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/ostream_iterator.hpp, строка 44 · function

```
self_type & boost::spirit::karma::ostream_iterator::operator =(T const & val)
```

Границы Ctags · строки 44–50

```
46 Операция — *os << val
47 Если (0 != delim)
48   Операция — *os << delim
49 Возвращает *this
```

<a id="sym-1750114"></a>

## boost::spirit::karma::ostream_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/ostream_iterator.hpp, строка 52 · function

```
self_type & boost::spirit::karma::ostream_iterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 52–52

```
52 Возвращает *this
```

<a id="sym-1750115"></a>

## boost::spirit::karma::ostream_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/ostream_iterator.hpp, строка 53 · function

```
self_type & boost::spirit::karma::ostream_iterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 53–53

```
53 Возвращает *this
```

<a id="sym-1750116"></a>

## boost::spirit::karma::ostream_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/ostream_iterator.hpp, строка 54 · function

```
self_type boost::spirit::karma::ostream_iterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 54–54

```
54 Возвращает *this
```

<a id="sym-1750117"></a>

## boost::spirit::karma::ostream_iterator::get_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/ostream_iterator.hpp, строка 57 · function

```
ostream_type & boost::spirit::karma::ostream_iterator::get_ostream()
```

Границы Ctags · строки 57–57

```
57 Возвращает *os
```

<a id="sym-1750118"></a>

## boost::spirit::karma::ostream_iterator::get_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/ostream_iterator.hpp, строка 58 · function

```
ostream_type const & boost::spirit::karma::ostream_iterator::get_ostream() const
```

Границы Ctags · строки 58–58

```
58 Возвращает *os
```

<a id="sym-1750119"></a>

## boost::spirit::karma::ostream_iterator::good

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/ostream_iterator.hpp, строка 61 · function

```
bool boost::spirit::karma::ostream_iterator::good() const
```

AST · строки 61–61

```
61 Возвращает get_ostream().good()
```

<a id="sym-1750120"></a>

## boost::spirit::karma::detail::psbuf::psbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 126 · function

```
boost::spirit::karma::detail::psbuf::psbuf(OutputIterator & sink)
```

AST · строки 126–126

```
126 Инициализирует — : sink_(sink)
126 Пустое тело функции.
```

<a id="sym-1750121"></a>

## boost::spirit::karma::detail::psbuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 129 · function

```
psbuf::int_type boost::spirit::karma::detail::psbuf::overflow(typename psbuf::int_type ch)
```

AST · строки 129–136

```
131 Если (psbuf::traits_type::eq_int_type(ch, psbuf::traits_type::eof()))
132   Возвращает psbuf::traits_type::not_eof(ch)
134 Возвращает detail::generate_to(sink_, psbuf::traits_type::to_char_type(ch), CharEncoding(), Tag()) ? ch : psbuf::traits_type::eof()
```

<a id="sym-1750122"></a>

## boost::spirit::karma::any_stream_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 162 · function

```
bool boost::spirit::karma::any_stream_generator::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr)
```

AST · строки 162–181

```
165 Если (!traits::has_optional_value(attr))
166   Возвращает false
169 Операция — typedef typename attribute<Context>::type attribute_type;
172 Объявляет — detail::psbuf<OutputIterator, Char, CharEncoding, Tag> pseudobuf(sink);
173 Объявляет — std::basic_ostream<Char> ostr(&pseudobuf);
174 Операция — ostr << traits::extract_from<attribute_type>(attr, context) << std::flush
176 Если (!ostr.good())
177   Возвращает false
180 Возвращает karma::delimit_out(sink, d)
```

<a id="sym-1750123"></a>

## boost::spirit::karma::any_stream_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 189 · function

```
bool boost::spirit::karma::any_stream_generator::generate(karma::detail::output_iterator<karma::ostream_iterator<T,Char,Traits>,Properties> & sink,Context & context,Delimiter const & d,Attribute const & attr)
```

AST · строки 189–216

```
195 Операция — typedef karma::detail::output_iterator< karma::ostream_iterator<T, Char, Traits>, Properties > output_iterator;
199 Если (!traits::has_optional_value(attr))
200   Возвращает false
203 Операция — typedef typename attribute<Context>::type attribute_type;
206 Объявляет — detail::psbuf<output_iterator, Char, CharEncoding, Tag> pseudobuf(sink);
207 Объявляет — std::basic_ostream<Char> ostr(&pseudobuf);
208 Вызывает ostr.imbue(sink.get_ostream().getloc())
209 Операция — ostr << traits::extract_from<attribute_type>(attr, context) << std::flush
211 Если (!ostr.good())
212   Возвращает false
215 Возвращает karma::delimit_out(sink, d)
```

<a id="sym-1750124"></a>

## boost::spirit::karma::any_stream_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 223 · function

```
bool boost::spirit::karma::any_stream_generator::generate(OutputIterator &,Context &,Delimiter const &,unused_type)
```

AST с фрагментами · строки 223–231

```
229 Вызывает BOOST_SPIRIT_ASSERT_FAIL(OutputIterator, stream_not_usable_without_attribute, ())
230 Возвращает false
```

<a id="sym-1750125"></a>

## boost::spirit::karma::any_stream_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 234 · function

```
info boost::spirit::karma::any_stream_generator::what(Context &) const
```

Возвращает результат info с аргументами "stream". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает info("stream")
```

<a id="sym-1750126"></a>

## boost::spirit::karma::lit_stream_generator::lit_stream_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 250 · function

```
boost::spirit::karma::lit_stream_generator::lit_stream_generator(typename add_reference<T>::type t)
```

AST · строки 250–252

```
251 Инициализирует — : t_(t)
252 Пустое тело функции.
```

<a id="sym-1750127"></a>

## boost::spirit::karma::lit_stream_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 261 · function

```
bool boost::spirit::karma::lit_stream_generator::generate(OutputIterator & sink,Context &,Delimiter const & d,Attribute const &) const
```

AST · строки 261–271

```
264 Объявляет — detail::psbuf<OutputIterator, Char, CharEncoding, Tag> pseudobuf(sink);
265 Объявляет — std::basic_ostream<Char> ostr(&pseudobuf);
266 Операция — ostr << t_ << std::flush
268 Если (ostr.good())
269   Возвращает karma::delimit_out(sink, d)
270 Возвращает false
```

<a id="sym-1750128"></a>

## boost::spirit::karma::lit_stream_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 278 · function

```
bool boost::spirit::karma::lit_stream_generator::generate(karma::detail::output_iterator<karma::ostream_iterator<T1,Char,Traits>,Properties> & sink,Context &,Delimiter const & d,Attribute const &) const
```

AST · строки 278–298

```
283 Операция — typedef karma::detail::output_iterator< karma::ostream_iterator<T1, Char, Traits>, Properties > output_iterator;
288 Объявляет — detail::psbuf<output_iterator, Char, CharEncoding, Tag> pseudobuf(sink);
289 Объявляет — std::basic_ostream<Char> ostr(&pseudobuf);
290 Вызывает ostr.imbue(sink.get_ostream().getloc())
291 Операция — ostr << t_ << std::flush
293 Если (!ostr.good())
294   Возвращает false
297 Возвращает karma::delimit_out(sink, d)
```

<a id="sym-1750129"></a>

## boost::spirit::karma::lit_stream_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 301 · function

```
info boost::spirit::karma::lit_stream_generator::what(Context &) const
```

Возвращает результат info с аргументами "any-stream". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает info("any-stream")
```

<a id="sym-1750130"></a>

## boost::spirit::karma::make_stream::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 328 · function

```
result_type boost::spirit::karma::make_stream::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает result_type()
```

<a id="sym-1750131"></a>

## boost::spirit::karma::make_any_stream::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/stream/stream.hpp, строка 368 · function

```
result_type boost::spirit::karma::make_any_stream::operator ()(Terminal const & term,unused_type) const
```

AST · строки 368–371

```
370 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750132"></a>

## boost::spirit::karma::any_string::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/lit.hpp, строка 106 · function

```
bool boost::spirit::karma::any_string::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr)
```

AST · строки 106–118

```
109 Если (!traits::has_optional_value(attr))
110   Возвращает false
112 Операция — typedef typename attribute<Context>::type attribute_type;
113 Возвращает karma::detail::string_generate(sink , traits::extract_from<attribute_type>(attr, context) , char_encoding(), Tag()) && karma::delimit_out(sink, d)
```

<a id="sym-1750133"></a>

## boost::spirit::karma::any_string::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/lit.hpp, строка 123 · function

```
bool boost::spirit::karma::any_string::generate(OutputIterator &,Context &,Delimiter const &,unused_type const &)
```

AST с фрагментами · строки 123–132

```
130 Вызывает BOOST_SPIRIT_ASSERT_FAIL(OutputIterator, string_not_usable_without_attribute, ())
131 Возвращает false
```

<a id="sym-1750134"></a>

## boost::spirit::karma::any_string::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/lit.hpp, строка 135 · function

```
info boost::spirit::karma::any_string::what(Context const &)
```

Возвращает результат info с аргументами "any-string". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает info("any-string")
```

<a id="sym-1750135"></a>

## boost::spirit::karma::literal_string::literal_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/lit.hpp, строка 159 · function

```
boost::spirit::karma::literal_string::literal_string(typename add_reference<String>::type str)
```

AST · строки 159–161

```
160 Инициализирует — : str_(str)
161 Пустое тело функции.
```

<a id="sym-1750136"></a>

## boost::spirit::karma::literal_string::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/lit.hpp, строка 169 · function

```
bool boost::spirit::karma::literal_string::generate(OutputIterator & sink,Context & context,Delimiter const & d,Attribute const & attr) const
```

AST · строки 169–188

```
172 Если (!traits::has_optional_value(attr))
173   Возвращает false
176 Операция — typedef typename attribute<Context>::type attribute_type;
178 Объявляет — using spirit::traits::get_c_string;
179 Если (!detail::string_compare( get_c_string( traits::extract_from<attribute_type>(attr, context)) , get_c_string(str_), char_encoding(), Tag()))
184   Возвращает false
186 Возвращает detail::string_generate(sink, str_, char_encoding(), Tag()) && karma::delimit_out(sink, d)
```

<a id="sym-1750137"></a>

## boost::spirit::karma::literal_string::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/lit.hpp, строка 193 · function

```
bool boost::spirit::karma::literal_string::generate(OutputIterator & sink,Context &,Delimiter const & d,unused_type) const
```

AST · строки 193–198

```
196 Возвращает detail::string_generate(sink, str_, char_encoding(), Tag()) && karma::delimit_out(sink, d)
```

<a id="sym-1750138"></a>

## boost::spirit::karma::literal_string::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/lit.hpp, строка 201 · function

```
info boost::spirit::karma::literal_string::what(Context const &) const
```

Возвращает результат info с аргументами "literal-string", str_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает info("literal-string", str_)
```

<a id="sym-1750139"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/lit.hpp, строка 230 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает result_type()
```

<a id="sym-1750140"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/lit.hpp, строка 256 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(typename add_reference<const_string>::type str,unused_type) const
```

Возвращает результат result_type с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–260

```
259 Возвращает result_type(str)
```

<a id="sym-1750141"></a>

## boost::spirit::karma::detail::make_string_direct::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/lit.hpp, строка 285 · function

```
result_type boost::spirit::karma::detail::make_string_direct::operator ()(Terminal const & term,unused_type) const
```

AST · строки 285–288

```
287 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750142"></a>

## boost::spirit::traits::symbols_lookup::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 53 · function

```
type boost::spirit::traits::symbols_lookup::call(T_ const & t,mpl::false_,mpl::true_)
```

AST · строки 53–56

```
55 Возвращает fusion::at_c<0>(t)
```

<a id="sym-1750143"></a>

## boost::spirit::traits::symbols_lookup::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 60 · function

```
type boost::spirit::traits::symbols_lookup::call(T_ const & t,mpl::true_,IsSequence)
```

Возвращает результат индексирования t значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа t.

AST · строки 60–63

```
62 Возвращает t[0]
```

<a id="sym-1750144"></a>

## boost::spirit::traits::symbols_lookup::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 67 · function

```
type boost::spirit::traits::symbols_lookup::call(T_ const & t,mpl::false_,mpl::false_)
```

AST · строки 67–70

```
69 Возвращает t
```

<a id="sym-1750145"></a>

## boost::spirit::traits::symbols_lookup::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 72 · function

```
type boost::spirit::traits::symbols_lookup::call(T const & t)
```

AST · строки 72–78

```
74 Операция — typedef typename traits::is_container<T>::type is_container;
75 Операция — typedef typename fusion::traits::is_sequence<T>::type is_sequence;
77 Возвращает call(t, is_container(), is_sequence())
```

<a id="sym-1750146"></a>

## boost::spirit::traits::symbols_lookup::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 86 · function

```
type boost::spirit::traits::symbols_lookup::call(Attribute const & t)
```

AST · строки 86–89

```
88 Возвращает t
```

<a id="sym-1750147"></a>

## boost::spirit::traits::symbols_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 106 · function

```
type boost::spirit::traits::symbols_value::call(T_ const & t,mpl::false_,mpl::true_)
```

AST · строки 106–109

```
108 Возвращает fusion::at_c<1>(t)
```

<a id="sym-1750148"></a>

## boost::spirit::traits::symbols_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 113 · function

```
type boost::spirit::traits::symbols_value::call(T_ const & t,mpl::true_,IsSequence)
```

Возвращает результат индексирования t значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа t.

AST · строки 113–116

```
115 Возвращает t[1]
```

<a id="sym-1750149"></a>

## boost::spirit::traits::symbols_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 120 · function

```
type boost::spirit::traits::symbols_value::call(T_ const &,mpl::false_,mpl::false_)
```

AST · строки 120–123

```
122 Возвращает unused
```

<a id="sym-1750150"></a>

## boost::spirit::traits::symbols_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 125 · function

```
type boost::spirit::traits::symbols_value::call(T const & t)
```

AST · строки 125–131

```
127 Операция — typedef typename traits::is_container<T>::type is_container;
128 Операция — typedef typename fusion::traits::is_sequence<T>::type is_sequence;
130 Возвращает call(t, is_container(), is_sequence())
```

<a id="sym-1750151"></a>

## boost::spirit::traits::symbols_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 139 · function

```
type boost::spirit::traits::symbols_value::call(Attribute const &)
```

AST · строки 139–142

```
141 Возвращает unused
```

<a id="sym-1750152"></a>

## boost::spirit::karma::detail::generate_encoded::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 171 · function

```
bool boost::spirit::karma::detail::generate_encoded::call(OutputIterator & sink,Expr const & expr,Attribute const & attr)
```

AST · строки 171–176

```
174 Объявляет — encoding_type const encoding = encoding_type();
175 Возвращает karma::generate(sink, encoding[expr], attr)
```

<a id="sym-1750153"></a>

## boost::spirit::karma::detail::generate_encoded::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 183 · function

```
bool boost::spirit::karma::detail::generate_encoded::call(OutputIterator & sink,Expr const & expr,Attribute const & attr)
```

Возвращает результат karma::generate с аргументами sink, expr, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–187

```
186 Возвращает karma::generate(sink, expr, attr)
```

<a id="sym-1750154"></a>

## boost::spirit::karma::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 216 · function

```
boost::spirit::karma::symbols::symbols(std::string const & name="symbols")
```

AST · строки 216–222

```
217 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(new Lookup()) , name_(name)
222 Пустое тело функции.
```

<a id="sym-1750155"></a>

## boost::spirit::karma::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 224 · function

```
boost::spirit::karma::symbols::symbols(symbols const & syms)
```

AST · строки 224–230

```
225 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(syms.lookup) , name_(syms.name_)
230 Пустое тело функции.
```

<a id="sym-1750156"></a>

## boost::spirit::karma::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 233 · function

```
boost::spirit::karma::symbols::symbols(symbols<Attribute,T,Lookup,CharEncoding_,Tag_> const & syms)
```

AST · строки 233–239

```
234 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(syms.lookup) , name_(syms.name_)
239 Пустое тело функции.
```

<a id="sym-1750157"></a>

## boost::spirit::karma::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 242 · function

```
boost::spirit::karma::symbols::symbols(Symbols const & syms,Data const & data,std::string const & name="symbols")
```

AST · строки 242–254

```
244 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(new Lookup()) , name_(name)
250 Объявляет — typename range_const_iterator<Symbols>::type si = boost::begin(syms);
251 Объявляет — typename range_const_iterator<Data>::type di = boost::begin(data);
252 Цикл с условием — while (si != boost::end(syms))
253   Вызывает add(*si++, *di++)
```

<a id="sym-1750158"></a>

## boost::spirit::karma::symbols::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 257 · function

```
symbols & boost::spirit::karma::symbols::operator =(symbols const & rhs)
```

AST · строки 257–262

```
259 Записывает в *lookup значение *rhs.lookup
260 Записывает в name_ значение rhs.name_
261 Возвращает *this
```

<a id="sym-1750159"></a>

## boost::spirit::karma::symbols::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 266 · function

```
symbols & boost::spirit::karma::symbols::operator =(symbols<Attribute,T,Lookup,CharEncoding_,Tag_> const & rhs)
```

AST · строки 266–271

```
268 Записывает в *lookup значение *rhs.lookup
269 Записывает в name_ значение rhs.name_
270 Возвращает *this
```

<a id="sym-1750160"></a>

## boost::spirit::karma::symbols::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 273 · function

```
void boost::spirit::karma::symbols::clear()
```

Передаёт управление lookup->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает lookup->clear()
```

<a id="sym-1750161"></a>

## boost::spirit::karma::symbols::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 283 · function

```
adder const & boost::spirit::karma::symbols::operator =(std::pair<Attr,T_> const & p)
```

AST · строки 283–287

```
285 Вызывает lookup->clear()
286 Возвращает add(p.first, p.second)
```

<a id="sym-1750162"></a>

## boost::spirit::karma::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 291 · function

```
adder const & boost::spirit::karma::operator +=(symbols & sym,std::pair<Attr,T_> const & p)
```

Возвращает результат sym.add с аргументами p.first, p.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает sym.add(p.first, p.second)
```

<a id="sym-1750163"></a>

## boost::spirit::karma::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 298 · function

```
remover const & boost::spirit::karma::operator -=(symbols & sym,Attr const & attr)
```

Возвращает результат sym.remove с аргументами attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает sym.remove(attr)
```

<a id="sym-1750164"></a>

## boost::spirit::karma::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 307 · function

```
adder const & boost::spirit::karma::operator +=(symbols & sym,std::pair<Attr,T_> & p)
```

Возвращает результат sym.add с аргументами p.first, p.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает sym.add(p.first, p.second)
```

<a id="sym-1750165"></a>

## boost::spirit::karma::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 315 · function

```
remover const & boost::spirit::karma::operator -=(symbols & sym,Attr & attr)
```

Возвращает результат sym.remove с аргументами attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает sym.remove(attr)
```

<a id="sym-1750166"></a>

## boost::spirit::karma::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 323 · function

```
adder const & boost::spirit::karma::operator +=(symbols & sym,std::pair<Attr,T_> && p)
```

Возвращает результат sym.add с аргументами p.first, p.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает sym.add(p.first, p.second)
```

<a id="sym-1750167"></a>

## boost::spirit::karma::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 331 · function

```
remover const & boost::spirit::karma::operator -=(symbols & sym,Attr && attr)
```

Возвращает результат sym.remove с аргументами attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает sym.remove(attr)
```

<a id="sym-1750168"></a>

## boost::spirit::karma::symbols::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 337 · function

```
void boost::spirit::karma::symbols::for_each(F f) const
```

AST · строки 337–340

```
339 Вызывает std::for_each(lookup->begin(), lookup->end(), f)
```

<a id="sym-1750169"></a>

## boost::spirit::karma::symbols::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 343 · function

```
value_type * boost::spirit::karma::symbols::find(Attr const & attr)
```

AST · строки 343–347

```
345 Объявляет — typename Lookup::iterator it = lookup->find(attr);
346 Возвращает (it != lookup->end()) ? &(*it).second : 0
```

<a id="sym-1750170"></a>

## boost::spirit::karma::symbols::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 350 · function

```
value_type & boost::spirit::karma::symbols::at(Attr const & attr)
```

Границы Ctags · строки 350–353

```
352 Возвращает (*lookup)[attr]
```

<a id="sym-1750171"></a>

## boost::spirit::karma::symbols::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 358 · function

```
bool boost::spirit::karma::symbols::generate(OutputIterator & sink,Context &,Delimiter const & d,Attr const & attr) const
```

AST · строки 358–370

```
361 Объявляет — typename Lookup::iterator it = lookup->find( traits::symbols_lookup<Attr, Attribute>::call(attr));
363 Если (it == lookup->end())
364   Возвращает false
366 Возвращает karma::detail::generate_encoded<CharEncoding, Tag>::call( sink, (*it).second , traits::symbols_value<Attribute, Attr>::call(attr)) && karma::delimit_out(sink, d)
```

<a id="sym-1750172"></a>

## boost::spirit::karma::symbols::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 373 · function

```
info boost::spirit::karma::symbols::what(Context &) const
```

Возвращает результат info с аргументами name_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает info(name_)
```

<a id="sym-1750173"></a>

## boost::spirit::karma::symbols::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 378 · function

```
void boost::spirit::karma::symbols::name(std::string const & str)
```

Выполняет присваивание name_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–381

```
380 Записывает в name_ значение str
```

<a id="sym-1750174"></a>

## boost::spirit::karma::symbols::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 382 · function

```
std::string const & boost::spirit::karma::symbols::name() const
```

Границы Ctags · строки 382–385

```
384 Возвращает name_
```

<a id="sym-1750175"></a>

## boost::spirit::karma::symbols::adder::adder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 397 · function

```
boost::spirit::karma::symbols::adder::adder(symbols & sym)
```

AST · строки 397–400

```
398 Инициализирует — : sym(sym)
399 Пустое тело функции.
```

<a id="sym-1750176"></a>

## boost::spirit::karma::symbols::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 404 · function

```
adder const & boost::spirit::karma::symbols::adder::operator ()(Attr const & attr,T const & val=T ()) const
```

AST с фрагментами · строки 404–408

```
406 Вызывает sym.lookup->insert(typename Lookup::value_type(attr, val))
407 Возвращает *this
```

<a id="sym-1750177"></a>

## boost::spirit::karma::symbols::adder::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 412 · function

```
adder const & boost::spirit::karma::symbols::adder::operator ,(Attr const & attr) const
```

AST с фрагментами · строки 412–416

```
414 Вызывает sym.lookup->insert(typename Lookup::value_type(attr, T()))
415 Возвращает *this
```

<a id="sym-1750178"></a>

## boost::spirit::karma::symbols::remover::remover

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 426 · function

```
boost::spirit::karma::symbols::remover::remover(symbols & sym)
```

AST · строки 426–429

```
427 Инициализирует — : sym(sym)
428 Пустое тело функции.
```

<a id="sym-1750179"></a>

## boost::spirit::karma::symbols::remover::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 433 · function

```
remover const & boost::spirit::karma::symbols::remover::operator ()(Attr const & attr) const
```

AST · строки 433–437

```
435 Вызывает sym.lookup->erase(attr)
436 Возвращает *this
```

<a id="sym-1750180"></a>

## boost::spirit::karma::symbols::remover::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 441 · function

```
remover const & boost::spirit::karma::symbols::remover::operator ,(Attr const & attr) const
```

AST · строки 441–445

```
443 Вызывает sym.lookup->erase(attr)
444 Возвращает *this
```

<a id="sym-1750181"></a>

## boost::spirit::karma::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 487 · function

```
boost::spirit::karma::symbols::symbols(std::string const & name="symbols")
```

AST · строки 487–493

```
488 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(new Lookup()) , name_(name)
493 Пустое тело функции.
```

<a id="sym-1750182"></a>

## boost::spirit::karma::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 495 · function

```
boost::spirit::karma::symbols::symbols(symbols const & syms)
```

AST · строки 495–501

```
496 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(syms.lookup) , name_(syms.name_)
501 Пустое тело функции.
```

<a id="sym-1750183"></a>

## boost::spirit::karma::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 504 · function

```
boost::spirit::karma::symbols::symbols(symbols<Attribute,unused_type,Lookup,CharEncoding_,Tag_> const & syms)
```

AST · строки 504–510

```
505 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(syms.lookup) , name_(syms.name_)
510 Пустое тело функции.
```

<a id="sym-1750184"></a>

## boost::spirit::karma::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 513 · function

```
boost::spirit::karma::symbols::symbols(Symbols const & syms,Data const & data,std::string const & name="symbols")
```

AST · строки 513–525

```
515 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(new Lookup()) , name_(name)
521 Объявляет — typename range_const_iterator<Symbols>::type si = boost::begin(syms);
522 Объявляет — typename range_const_iterator<Data>::type di = boost::begin(data);
523 Цикл с условием — while (si != boost::end(syms))
524   Вызывает add(*si++, *di++)
```

<a id="sym-1750185"></a>

## boost::spirit::karma::symbols::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 528 · function

```
symbols & boost::spirit::karma::symbols::operator =(symbols const & rhs)
```

AST · строки 528–533

```
530 Записывает в *lookup значение *rhs.lookup
531 Записывает в name_ значение rhs.name_
532 Возвращает *this
```

<a id="sym-1750186"></a>

## boost::spirit::karma::symbols::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 537 · function

```
symbols & boost::spirit::karma::symbols::operator =(symbols<Attribute,unused_type,Lookup,CharEncoding_,Tag_> const & rhs)
```

AST · строки 537–542

```
539 Записывает в *lookup значение *rhs.lookup
540 Записывает в name_ значение rhs.name_
541 Возвращает *this
```

<a id="sym-1750187"></a>

## boost::spirit::karma::symbols::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 544 · function

```
void boost::spirit::karma::symbols::clear()
```

Передаёт управление lookup->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 544–547

```
546 Вызывает lookup->clear()
```

<a id="sym-1750188"></a>

## boost::spirit::karma::symbols::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 554 · function

```
adder const & boost::spirit::karma::symbols::operator =(Attr const & attr)
```

AST · строки 554–558

```
556 Вызывает lookup->clear()
557 Возвращает add(attr)
```

<a id="sym-1750189"></a>

## boost::spirit::karma::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 562 · function

```
adder const & boost::spirit::karma::operator +=(symbols & sym,Attr const & attr)
```

Возвращает результат sym.add с аргументами attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает sym.add(attr)
```

<a id="sym-1750190"></a>

## boost::spirit::karma::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 569 · function

```
remover const & boost::spirit::karma::operator -=(symbols & sym,Attr const & attr)
```

Возвращает результат sym.remove с аргументами attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает sym.remove(attr)
```

<a id="sym-1750191"></a>

## boost::spirit::karma::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 577 · function

```
adder const & boost::spirit::karma::operator +=(symbols & sym,Attr & attr)
```

Возвращает результат sym.add с аргументами attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает sym.add(attr)
```

<a id="sym-1750192"></a>

## boost::spirit::karma::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 585 · function

```
remover const & boost::spirit::karma::operator -=(symbols & sym,Attr & attr)
```

Возвращает результат sym.remove с аргументами attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 585–588

```
587 Возвращает sym.remove(attr)
```

<a id="sym-1750193"></a>

## boost::spirit::karma::symbols::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 591 · function

```
void boost::spirit::karma::symbols::for_each(F f) const
```

AST · строки 591–594

```
593 Вызывает std::for_each(lookup->begin(), lookup->end(), f)
```

<a id="sym-1750194"></a>

## boost::spirit::karma::symbols::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 597 · function

```
value_type const * boost::spirit::karma::symbols::find(Attr const & attr)
```

AST · строки 597–601

```
599 Объявляет — typename Lookup::iterator it = lookup->find(attr);
600 Возвращает (it != lookup->end()) ? &unused : 0
```

<a id="sym-1750195"></a>

## boost::spirit::karma::symbols::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 604 · function

```
value_type boost::spirit::karma::symbols::at(Attr const & attr)
```

AST · строки 604–610

```
606 Объявляет — typename Lookup::iterator it = lookup->find(attr);
607 Если (it == lookup->end())
608   Вызывает add(attr)
609 Возвращает unused
```

<a id="sym-1750196"></a>

## boost::spirit::karma::symbols::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 615 · function

```
bool boost::spirit::karma::symbols::generate(OutputIterator & sink,Context &,Delimiter const & d,Attr const & attr) const
```

AST · строки 615–628

```
618 Объявляет — typename Lookup::iterator it = lookup->find( traits::symbols_lookup<Attr, Attribute>::call(attr));
620 Если (it == lookup->end())
621   Возвращает false
623 Возвращает karma::detail::generate_encoded<CharEncoding, Tag>:: call(sink , traits::symbols_lookup<Attr, Attribute>::call(attr) , unused) && karma::delimit_out(sink, d)
```

<a id="sym-1750197"></a>

## boost::spirit::karma::symbols::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 631 · function

```
info boost::spirit::karma::symbols::what(Context &) const
```

Возвращает результат info с аргументами name_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает info(name_)
```

<a id="sym-1750198"></a>

## boost::spirit::karma::symbols::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 636 · function

```
void boost::spirit::karma::symbols::name(std::string const & str)
```

Выполняет присваивание name_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 636–639

```
638 Записывает в name_ значение str
```

<a id="sym-1750199"></a>

## boost::spirit::karma::symbols::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 640 · function

```
std::string const & boost::spirit::karma::symbols::name() const
```

Границы Ctags · строки 640–643

```
642 Возвращает name_
```

<a id="sym-1750200"></a>

## boost::spirit::karma::symbols::adder::adder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 655 · function

```
boost::spirit::karma::symbols::adder::adder(symbols & sym)
```

AST · строки 655–658

```
656 Инициализирует — : sym(sym)
657 Пустое тело функции.
```

<a id="sym-1750201"></a>

## boost::spirit::karma::symbols::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 662 · function

```
adder const & boost::spirit::karma::symbols::adder::operator ()(Attr const & attr) const
```

AST · строки 662–666

```
664 Вызывает sym.lookup->insert(attr)
665 Возвращает *this
```

<a id="sym-1750202"></a>

## boost::spirit::karma::symbols::adder::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 670 · function

```
adder const & boost::spirit::karma::symbols::adder::operator ,(Attr const & attr) const
```

AST · строки 670–674

```
672 Вызывает sym.lookup->insert(attr)
673 Возвращает *this
```

<a id="sym-1750203"></a>

## boost::spirit::karma::symbols::remover::remover

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 684 · function

```
boost::spirit::karma::symbols::remover::remover(symbols & sym)
```

AST · строки 684–687

```
685 Инициализирует — : sym(sym)
686 Пустое тело функции.
```

<a id="sym-1750204"></a>

## boost::spirit::karma::symbols::remover::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 691 · function

```
remover const & boost::spirit::karma::symbols::remover::operator ()(Attr const & attr) const
```

AST · строки 691–695

```
693 Вызывает sym.lookup->erase(attr)
694 Возвращает *this
```

<a id="sym-1750205"></a>

## boost::spirit::karma::symbols::remover::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 699 · function

```
remover const & boost::spirit::karma::symbols::remover::operator ,(Attr const & attr) const
```

AST · строки 699–703

```
701 Вызывает sym.lookup->erase(attr)
702 Возвращает *this
```

<a id="sym-1750206"></a>

## boost::spirit::karma::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/string/symbols.hpp, строка 745 · function

```
result_type boost::spirit::karma::make_primitive::operator ()(reference_ ref,unused_type) const
```

AST · строки 745–748

```
747 Возвращает result_type(ref.ref.get())
```

<a id="sym-1750207"></a>

## boost::spirit::karma::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/karma/what.hpp, строка 20 · function

```
info boost::spirit::karma::what(Expr const & xpr)
```

AST · строки 20–28

```
26 Вызывает BOOST_SPIRIT_ASSERT_MATCH(karma::domain, Expr)
27 Возвращает compile<karma::domain>(xpr).what(unused)
```

<a id="sym-1750208"></a>

## boost::spirit::lex::state_getter::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument.hpp, строка 63 · function

```
result<Env>::type boost::spirit::lex::state_getter::eval(Env const & env) const
```

AST · строки 63–66

```
65 Возвращает fusion::at_c<4>(env.args()).get_state_name()
```

<a id="sym-1750209"></a>

## boost::spirit::lex::state_setter::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument.hpp, строка 94 · function

```
void boost::spirit::lex::state_setter::eval(Env const & env) const
```

AST · строки 94–98

```
96 Вызывает fusion::at_c<4>(env.args()).set_state_name( traits::get_c_string(actor_.eval(env)))
```

<a id="sym-1750210"></a>

## boost::spirit::lex::state_setter::state_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument.hpp, строка 100 · function

```
boost::spirit::lex::state_setter::state_setter(Actor const & actor)
```

AST · строки 100–101

```
101 Инициализирует — : actor_(actor)
101 Пустое тело функции.
```

<a id="sym-1750211"></a>

## boost::spirit::lex::value_getter::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument.hpp, строка 138 · function

```
result<Env>::type boost::spirit::lex::value_getter::eval(Env const & env) const
```

AST · строки 138–141

```
140 Возвращает fusion::at_c<4>(env.args()).get_value()
```

<a id="sym-1750212"></a>

## boost::spirit::lex::value_setter::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument.hpp, строка 169 · function

```
void boost::spirit::lex::value_setter::eval(Env const & env) const
```

AST · строки 169–172

```
171 Вызывает fusion::at_c<4>(env.args()).set_value(actor_.eval(env))
```

<a id="sym-1750213"></a>

## boost::spirit::lex::value_setter::value_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument.hpp, строка 174 · function

```
boost::spirit::lex::value_setter::value_setter(Actor const & actor)
```

AST · строки 174–175

```
175 Инициализирует — : actor_(actor)
175 Пустое тело функции.
```

<a id="sym-1750214"></a>

## boost::spirit::lex::eoi_getter::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument.hpp, строка 214 · function

```
result<Env>::type boost::spirit::lex::eoi_getter::eval(Env const & env) const
```

AST · строки 214–217

```
216 Возвращает fusion::at_c<4>(env.args()).get_eoi()
```

<a id="sym-1750215"></a>

## boost::spirit::lex::value_context::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument_phoenix.hpp, строка 46 · function

```
unused_type boost::spirit::lex::value_context::eval(Env const &) const
```

AST · строки 46–49

```
48 Возвращает unused
```

<a id="sym-1750216"></a>

## boost::spirit::lex::state_context::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument_phoenix.hpp, строка 78 · function

```
unused_type boost::spirit::lex::state_context::eval(Env const &) const
```

AST · строки 78–81

```
80 Возвращает unused
```

<a id="sym-1750217"></a>

## boost::phoenix::actor::actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument_phoenix.hpp, строка 152 · function

```
boost::phoenix::actor::actor(base_type const & base=base_type ())
```

AST · строки 152–154

```
153 Инициализирует — : base_type(base)
154 Пустое тело функции.
```

<a id="sym-1750218"></a>

## boost::phoenix::actor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument_phoenix.hpp, строка 159 · function

```
spirit::lex::expression::value_setter<typename phoenix::as_actor<Expr>::type>::type const boost::phoenix::actor::operator =(Expr const & expr) const
```

AST · строки 159–165

```
161 Возвращает spirit::lex::expression::value_setter< typename phoenix::as_actor<Expr>::type >::make(phoenix::as_actor<Expr>::convert(expr))
```

<a id="sym-1750219"></a>

## boost::phoenix::actor::actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument_phoenix.hpp, строка 216 · function

```
boost::phoenix::actor::actor(base_type const & base=base_type ())
```

AST · строки 216–218

```
217 Инициализирует — : base_type(base)
218 Пустое тело функции.
```

<a id="sym-1750220"></a>

## boost::phoenix::actor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/argument_phoenix.hpp, строка 223 · function

```
spirit::lex::expression::state_setter<typename phoenix::as_actor<Expr>::type>::type const boost::phoenix::actor::operator =(Expr const & expr) const
```

AST · строки 223–229

```
225 Возвращает spirit::lex::expression::state_setter< typename phoenix::as_actor<Expr>::type >::make(phoenix::as_actor<Expr>::convert(expr))
```

<a id="sym-1750221"></a>

## boost::spirit::lex::detail::sequence_collect_function::sequence_collect_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/detail/sequence_function.hpp, строка 25 · function

```
boost::spirit::lex::detail::sequence_collect_function::sequence_collect_function(LexerDef & def_,String const & state_,String const & targetstate_)
```

AST · строки 25–27

```
27 Инициализирует — : def(def_), state(state_), targetstate(targetstate_)
27 Пустое тело функции.
```

<a id="sym-1750222"></a>

## boost::spirit::lex::detail::sequence_collect_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/detail/sequence_function.hpp, строка 30 · function

```
bool boost::spirit::lex::detail::sequence_collect_function::operator ()(Component const & component) const
```

AST · строки 30–34

```
32 Вызывает component.collect(def, state, targetstate)
33 Возвращает false
```

<a id="sym-1750223"></a>

## boost::spirit::lex::detail::sequence_add_actions_function::sequence_add_actions_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/detail/sequence_function.hpp, строка 44 · function

```
boost::spirit::lex::detail::sequence_add_actions_function::sequence_add_actions_function(LexerDef & def_)
```

AST · строки 44–45

```
45 Инициализирует — : def(def_)
45 Пустое тело функции.
```

<a id="sym-1750224"></a>

## boost::spirit::lex::detail::sequence_add_actions_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/detail/sequence_function.hpp, строка 48 · function

```
bool boost::spirit::lex::detail::sequence_add_actions_function::operator ()(Component const & component) const
```

AST · строки 48–52

```
50 Вызывает component.add_actions(def)
51 Возвращает false
```

<a id="sym-1750225"></a>

## boost::spirit::lex::action::action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/action.hpp, строка 28 · function

```
boost::spirit::lex::action::action(Subject const & subject,Action f)
```

AST · строки 28–29

```
29 Инициализирует — : subject(subject), f(f)
29 Пустое тело функции.
```

<a id="sym-1750226"></a>

## boost::spirit::lex::action::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/action.hpp, строка 32 · function

```
void boost::spirit::lex::action::collect(LexerDef & lexdef,String const & state,String const & targetstate) const
```

Передаёт управление subject.collect с аргументами lexdef, state, targetstate. Сам вызов записан как отдельная инструкция.

AST · строки 32–38

```
37 Вызывает subject.collect(lexdef, state, targetstate)
```

<a id="sym-1750227"></a>

## boost::spirit::lex::action::add_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/action.hpp, строка 41 · function

```
void boost::spirit::lex::action::add_actions(LexerDef & lexdef) const
```

AST · строки 41–49

```
44 Вызывает subject.add_actions(lexdef)
48 Вызывает lexdef.add_action(subject.unique_id(), subject.state(), f)
```

<a id="sym-1750228"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/action.hpp, строка 84 · function

```
result<make_component (Elements,unused_type)>::type boost::spirit::make_component::operator ()(Elements const & elements,unused_type) const
```

AST · строки 84–89

```
86 Объявляет — typename result<make_component(Elements, unused_type)>::type result(elements.car, elements.cdr.car);
88 Возвращает result
```

<a id="sym-1750229"></a>

## boost::spirit::lex::char_token_def::char_token_def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 83 · function

```
boost::spirit::lex::char_token_def::char_token_def(char_type ch,IdType const & id)
```

AST · строки 83–86

```
84 Инициализирует — : ch(ch), id_(id), unique_id_(std::size_t(~0)) , token_state_(std::size_t(~0))
86 Пустое тело функции.
```

<a id="sym-1750230"></a>

## boost::spirit::lex::char_token_def::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 89 · function

```
void boost::spirit::lex::char_token_def::collect(LexerDef & lexdef,String const & state,String const & targetstate) const
```

AST · строки 89–109

```
92 Объявляет — std::size_t state_id = lexdef.add_state(state.c_str());
99 Вызывает BOOST_ASSERT( (std::size_t(~0) == token_state_ || state_id == token_state_) && "Can't use single char_token_def with more than one lexer state")
103 Объявляет — char_type const* target = targetstate.empty() ? 0 : targetstate.c_str();
104 Если (target)
105   Вызывает lexdef.add_state(target)
107 Записывает в token_state_ значение state_id
108 Записывает в unique_id_ значение lexdef.add_token (state.c_str(), ch, id_, target)
```

<a id="sym-1750231"></a>

## boost::spirit::lex::char_token_def::add_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 112 · function

```
void boost::spirit::lex::char_token_def::add_actions(LexerDef &) const
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-1750232"></a>

## boost::spirit::lex::char_token_def::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 114 · function

```
IdType boost::spirit::lex::char_token_def::id() const
```

AST · строки 114–114

```
114 Возвращает id_
```

<a id="sym-1750233"></a>

## boost::spirit::lex::char_token_def::unique_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 115 · function

```
std::size_t boost::spirit::lex::char_token_def::unique_id() const
```

AST · строки 115–115

```
115 Возвращает unique_id_
```

<a id="sym-1750234"></a>

## boost::spirit::lex::char_token_def::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 116 · function

```
std::size_t boost::spirit::lex::char_token_def::state() const
```

AST · строки 116–116

```
116 Возвращает token_state_
```

<a id="sym-1750235"></a>

## boost::spirit::lex::detail::basic_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 135 · function

```
result_type boost::spirit::lex::detail::basic_literal::operator ()(Char ch,unused_type) const
```

Возвращает результат result_type с аргументами ch, ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает result_type(ch, ch)
```

<a id="sym-1750236"></a>

## boost::spirit::lex::detail::basic_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 141 · function

```
result_type boost::spirit::lex::detail::basic_literal::operator ()(Char const * str,unused_type) const
```

Возвращает результат result_type с аргументами str[0], str[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает result_type(str[0], str[0])
```

<a id="sym-1750237"></a>

## boost::spirit::lex::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 178 · function

```
result_type boost::spirit::lex::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 178–181

```
180 Возвращает result_type(fusion::at_c<0>(term.args), fusion::at_c<0>(term.args))
```

<a id="sym-1750238"></a>

## boost::spirit::lex::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 196 · function

```
result_type boost::spirit::lex::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 196–200

```
198 Объявляет — Char ch = fusion::at_c<0>(term.args)[0];
199 Возвращает result_type(ch, ch)
```

<a id="sym-1750239"></a>

## boost::spirit::lex::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 215 · function

```
result_type boost::spirit::lex::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 215–219

```
217 Возвращает result_type( fusion::at_c<0>(term.args), fusion::at_c<1>(term.args))
```

<a id="sym-1750240"></a>

## boost::spirit::lex::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/char_token_def.hpp, строка 234 · function

```
result_type boost::spirit::lex::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 234–238

```
236 Возвращает result_type( fusion::at_c<0>(term.args)[0], fusion::at_c<1>(term.args))
```

<a id="sym-1750241"></a>

## boost::spirit::lex::detail::lexer_def_::this_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 53 · function

```
lexer_def_ & boost::spirit::lex::detail::lexer_def_::this_()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 53–53

```
53 Возвращает *this
```

<a id="sym-1750242"></a>

## boost::spirit::lex::detail::lexer_def_::alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 63 · function

```
reference_ boost::spirit::lex::detail::lexer_def_::alias() const
```

Возвращает результат reference_ с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает reference_(*this)
```

<a id="sym-1750243"></a>

## boost::spirit::lex::detail::lexer_def_::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 84 · function

```
bool boost::spirit::lex::detail::lexer_def_::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr) const
```

AST · строки 84–104

```
88 Вызывает qi::skip_over(first, last, skipper)
90 Если (first != last)
91   Операция — typedef typename std::iterator_traits<Iterator>::value_type token_type;
95   Объявляет — token_type const& t = *first;
96   Если (token_is_valid(t) && t.state() == first.get_state())
98     Вызывает spirit::traits::assign_to(t, attr)
99     Операция — ++first
100     Возвращает true
103 Возвращает false
```

<a id="sym-1750244"></a>

## boost::spirit::lex::detail::lexer_def_::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 108 · function

```
info boost::spirit::lex::detail::lexer_def_::what(Context &) const
```

Возвращает результат info с аргументами "lexer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает info("lexer")
```

<a id="sym-1750245"></a>

## boost::spirit::lex::detail::lexer_def_::adder::adder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 118 · function

```
boost::spirit::lex::detail::lexer_def_::adder::adder(lexer_def_ & def_)
```

AST · строки 118–119

```
119 Инициализирует — : def(def_)
119 Пустое тело функции.
```

<a id="sym-1750246"></a>

## boost::spirit::lex::detail::lexer_def_::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 125 · function

```
adder const & boost::spirit::lex::detail::lexer_def_::adder::operator ()(char_type c,id_type token_id=id_type ()) const
```

Границы Ctags · строки 125–133

```
128 Если (id_type() == token_id)
129   Записывает в token_id значение static_cast<id_type>(c)
130 Вызывает def.def.add_token (def.state.c_str(), c, token_id , def.targetstate.empty() ? 0 : def.targetstate.c_str())
132 Возвращает *this
```

<a id="sym-1750247"></a>

## boost::spirit::lex::detail::lexer_def_::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 140 · function

```
adder const & boost::spirit::lex::detail::lexer_def_::adder::operator ()(string_type const & s,id_type token_id=id_type ()) const
```

Границы Ctags · строки 140–148

```
143 Если (id_type() == token_id)
144   Записывает в token_id значение def.def.get_next_id()
145 Вызывает def.def.add_token (def.state.c_str(), s, token_id , def.targetstate.empty() ? 0 : def.targetstate.c_str())
147 Возвращает *this
```

<a id="sym-1750248"></a>

## boost::spirit::lex::detail::lexer_def_::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 151 · function

```
adder const & boost::spirit::lex::detail::lexer_def_::adder::operator ()(token_def<Attribute,char_type,id_type> & tokdef,id_type token_id=id_type ()) const
```

Границы Ctags · строки 151–175

```
156 Если (id_type() == token_id)
157   Если (id_type() == tokdef.id())
158     Записывает в token_id значение def.def.get_next_id()
159     Вызывает tokdef.id(token_id)
161   Иначе
162     Записывает в token_id значение tokdef.id()
165 Иначе
168   Вызывает BOOST_ASSERT(id_type() == tokdef.id() || token_id == tokdef.id())
170   Вызывает tokdef.id(token_id)
173 Вызывает def.define(tokdef)
174 Возвращает *this
```

<a id="sym-1750249"></a>

## boost::spirit::lex::detail::lexer_def_::pattern_adder::pattern_adder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 196 · function

```
boost::spirit::lex::detail::lexer_def_::pattern_adder::pattern_adder(lexer_def_ & def_)
```

AST · строки 196–197

```
197 Инициализирует — : def(def_)
197 Пустое тело функции.
```

<a id="sym-1750250"></a>

## boost::spirit::lex::detail::lexer_def_::pattern_adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 199 · function

```
pattern_adder const & boost::spirit::lex::detail::lexer_def_::pattern_adder::operator ()(string_type const & p,string_type const & s) const
```

Границы Ctags · строки 199–204

```
202 Вызывает def.def.add_pattern (def.state.c_str(), p, s)
203 Возвращает *this
```

<a id="sym-1750251"></a>

## boost::spirit::lex::detail::lexer_def_::compile2pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 214 · function

```
void boost::spirit::lex::detail::lexer_def_::compile2pass(TokenExpr const & expr)
```

AST · строки 214–218

```
216 Вызывает expr.collect(def, state, targetstate)
217 Вызывает expr.add_actions(def)
```

<a id="sym-1750252"></a>

## boost::spirit::lex::detail::lexer_def_::define

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 223 · function

```
void boost::spirit::lex::detail::lexer_def_::define(Expr const & expr)
```

AST · строки 223–226

```
225 Вызывает compile2pass(compile<lex::domain>(expr))
```

<a id="sym-1750253"></a>

## boost::spirit::lex::detail::lexer_def_::lexer_def_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 228 · function

```
boost::spirit::lex::detail::lexer_def_::lexer_def_(LexerDef & def_,string_type const & state_,string_type const & targetstate_=string_type ())
```

AST · строки 228–233

```
230 Инициализирует — : proto_base_type(terminal_type::make(alias())) , add(this_()), add_pattern(this_()), def(def_) , state(state_), targetstate(targetstate_)
233 Пустое тело функции.
```

<a id="sym-1750254"></a>

## boost::spirit::lex::detail::lexer_def_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 236 · function

```
lexer_def_ boost::spirit::lex::detail::lexer_def_::operator ()(char_type const * state_) const
```

Возвращает результат lexer_def_ с аргументами def, state_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает lexer_def_(def, state_)
```

<a id="sym-1750255"></a>

## boost::spirit::lex::detail::lexer_def_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 240 · function

```
lexer_def_ boost::spirit::lex::detail::lexer_def_::operator ()(char_type const * state_,char_type const * targetstate_) const
```

Возвращает результат lexer_def_ с аргументами def, state_, targetstate_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–244

```
243 Возвращает lexer_def_(def, state_, targetstate_)
```

<a id="sym-1750256"></a>

## boost::spirit::lex::detail::lexer_def_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 245 · function

```
lexer_def_ boost::spirit::lex::detail::lexer_def_::operator ()(string_type const & state_,string_type const & targetstate_=string_type ()) const
```

Возвращает результат lexer_def_ с аргументами def, state_, targetstate_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–249

```
248 Возвращает lexer_def_(def, state_, targetstate_)
```

<a id="sym-1750257"></a>

## boost::spirit::lex::detail::lexer_def_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 253 · function

```
lexer_def_ & boost::spirit::lex::detail::lexer_def_::operator =(Expr const & xpr)
```

Границы Ctags · строки 253–264

```
259 Вызывает BOOST_SPIRIT_ASSERT_MATCH(lex::domain, Expr)
261 Вызывает def.clear(state.c_str())
262 Вызывает define(xpr)
263 Возвращает *this
```

<a id="sym-1750258"></a>

## boost::spirit::lex::detail::lexer_def_::add_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 268 · function

```
std::size_t boost::spirit::lex::detail::lexer_def_::add_state(char_type const * state_=0)
```

AST · строки 268–271

```
270 Возвращает def.add_state(state_ ? state_ : def.initial_state().c_str())
```

<a id="sym-1750259"></a>

## boost::spirit::lex::detail::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 289 · function

```
lexer_def_<LexerDef> & boost::spirit::lex::detail::operator +=(lexer_def_<LexerDef> & lexdef,Expr & xpr)
```

AST · строки 289–299

```
295 Вызывает BOOST_SPIRIT_ASSERT_MATCH(lex::domain, Expr)
297 Вызывает lexdef.define(xpr)
298 Возвращает lexdef
```

<a id="sym-1750260"></a>

## boost::spirit::lex::detail::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 304 · function

```
lexer_def_<LexerDef> & boost::spirit::lex::detail::operator +=(lexer_def_<LexerDef> & lexdef,Expr && xpr)
```

AST · строки 304–314

```
310 Вызывает BOOST_SPIRIT_ASSERT_MATCH(lex::domain, Expr)
312 Вызывает lexdef.define(xpr)
313 Возвращает lexdef
```

<a id="sym-1750261"></a>

## boost::spirit::lex::detail::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 319 · function

```
lexer_def_<LexerDef> & boost::spirit::lex::detail::operator +=(lexer_def_<LexerDef> & lexdef,Expr const & xpr)
```

AST · строки 319–329

```
325 Вызывает BOOST_SPIRIT_ASSERT_MATCH(lex::domain, Expr)
327 Вызывает lexdef.define(xpr)
328 Возвращает lexdef
```

<a id="sym-1750262"></a>

## boost::spirit::lex::lexer::this_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 362 · function

```
lexer & boost::spirit::lex::lexer::this_()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 362–362

```
362 Возвращает *this
```

<a id="sym-1750263"></a>

## boost::spirit::lex::lexer::lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 379 · function

```
boost::spirit::lex::lexer::lexer(unsigned int flags=match_flags::match_default)
```

AST · строки 379–383

```
380 Инициализирует — : lexer_type(flags) , next_token_id(min_token_id) , self(this_(), lexer_type::initial_state())
383 Пустое тело функции.
```

<a id="sym-1750264"></a>

## boost::spirit::lex::lexer::lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 385 · function

```
boost::spirit::lex::lexer::lexer(unsigned int flags,id_type first_id)
```

AST · строки 385–389

```
386 Инициализирует — : lexer_type(flags) , next_token_id(first_id) , self(this_(), lexer_type::initial_state())
389 Пустое тело функции.
```

<a id="sym-1750265"></a>

## boost::spirit::lex::lexer::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 393 · function

```
iterator_type boost::spirit::lex::lexer::begin(Iterator & first,Iterator const & last,char_type const * initial_state=0) const
```

Возвращает результат this->lexer_type::begin с аргументами first, last, initial_state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–395

```
395 Возвращает this->lexer_type::begin(first, last, initial_state)
```

<a id="sym-1750266"></a>

## boost::spirit::lex::lexer::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 396 · function

```
iterator_type boost::spirit::lex::lexer::end() const
```

Возвращает результат this->lexer_type::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–397

```
397 Возвращает this->lexer_type::end()
```

<a id="sym-1750267"></a>

## boost::spirit::lex::lexer::map_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 399 · function

```
std::size_t boost::spirit::lex::lexer::map_state(char_type const * state)
```

Возвращает результат this->lexer_type::add_state с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–400

```
400 Возвращает this->lexer_type::add_state(state)
```

<a id="sym-1750268"></a>

## boost::spirit::lex::lexer::get_next_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexer.hpp, строка 403 · function

```
id_type boost::spirit::lex::lexer::get_next_id()
```

Возвращает результат id_type с аргументами next_token_id++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–403

```
403 Возвращает id_type(next_token_id++)
```

<a id="sym-1750269"></a>

## boost::spirit::lex::lexertl::functor::assign_on_exit::assign_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor.hpp, строка 88 · function

```
boost::spirit::lex::lexertl::functor::assign_on_exit::assign_on_exit(T & dst,T const & src)
```

AST · строки 88–89

```
89 Инициализирует — : dst_(dst), src_(src)
89 Пустое тело функции.
```

<a id="sym-1750270"></a>

## boost::spirit::lex::lexertl::functor::assign_on_exit::~assign_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor.hpp, строка 91 · function

```
boost::spirit::lex::lexertl::functor::assign_on_exit::~assign_on_exit()
```

Выполняет присваивание dst_ из src_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в dst_ значение src_
```

<a id="sym-1750271"></a>

## boost::spirit::lex::lexertl::functor::functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor.hpp, строка 104 · function

```
boost::spirit::lex::lexertl::functor::functor()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1750272"></a>

## boost::spirit::lex::lexertl::functor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor.hpp, строка 108 · function

```
functor & boost::spirit::lex::lexertl::functor::operator =(functor const & rhs)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 108–111

```
110 Возвращает *this
```

<a id="sym-1750273"></a>

## boost::spirit::lex::lexertl::functor::get_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor.hpp, строка 134 · function

```
result_type & boost::spirit::lex::lexertl::functor::get_next(MultiPass & mp,result_type & result)
```

Границы Ctags с фрагментами · строки 134–244

```
136 Операция — typedef typename result_type::id_type id_type;
138 Объявляет — shared& data = mp.shared()->ftor;
139 Цикл — for(;;)
141   Если (data.get_first() == data.get_last())
141     Операция — 
142   Ветка препроцессора — #if defined(BOOST_SPIRIT_STATIC_EOF)
143     Возвращает result = eof
144     Ветка препроцессора — #else
145       Возвращает result = mp.ftor.eof
148   Вызывает data.reset_value()
149   Объявляет — Iterator end = data.get_first();
150   Объявляет — std::size_t unique_id = boost::lexer::npos;
151   Объявляет — bool prev_bol = false;
154   Объявляет — std::size_t state = data.get_state();
155   Объявляет — std::size_t id = data.next(end, unique_id, prev_bol);
157   Если (boost::lexer::npos == id)
158     Ветка препроцессора — #if defined(BOOST_SPIRIT_LEXERTL_DEBUG)
159       Объявляет — std::string next;
160       Объявляет — Iterator it = data.get_first();
161       Цикл — for (std::size_t i = 0; i < 10 && it != data.get_last(); ++it, ++i)
162         Обновляет next операцией += с *it
164       Операция — std::cerr << "Not matched, in state: " << state << ", lookahead: >" << next << "<" << std::endl
167     Возвращает result = result_type(0)
169   Иначе
169     Если (0 == id)
170       Ветка препроцессора — #if defined(BOOST_SPIRIT_STATIC_EOF)
171         Возвращает result = eof
172         Ветка препроцессора — #else
173           Возвращает result = mp.ftor.eof
177   Ветка препроцессора — #if defined(BOOST_SPIRIT_LEXERTL_DEBUG)
179     Объявляет — std::string next;
180     Объявляет — Iterator it = end;
181     Цикл — for (std::size_t i = 0; i < 10 && it != data.get_last(); ++it, ++i)
182       Обновляет next операцией += с *it
184     Операция — std::cerr << "Matched: " << id << ", in state: " << state << ", string: >" << std::basic_string<char_type>(data.get_first(), end) << "<" << ", lookahead: >" << next << "<" << std::endl
188     Если (data.get_state() != state)
189       Операция — std::cerr << "Switched to state: " << data.get_state() << std::endl
196   Объявляет — bool adjusted = data.adjust_start();
199   Вызывает data.set_end(end)
203   Обновляет BOOST_SCOPED_ENUM(pass_flags) операцией pass = с data.invoke_actions(state, id, unique_id, end)
206   Если (data.has_value())
210     Объявляет — assign_on_exit<Iterator> on_exit(data.get_first(), end);
211     Возвращает result = result_type(id_type(id), state, data.get_value())
213   Иначе
213     Если (pass_flags::pass_normal == pass)
216       Объявляет — assign_on_exit<Iterator> on_exit(data.get_first(), end);
217       Возвращает result = result_type(id_type(id), state, data.get_first(), end)
219     Иначе
219       Если (pass_flags::pass_fail == pass)
220         Ветка препроцессора — #if defined(BOOST_SPIRIT_LEXERTL_DEBUG)
221           Операция — std::cerr << "Matching forced to fail" << std::endl
224         Если (adjusted)
225           Вызывает data.revert_adjust_start()
228         Вызывает data.reset_bol(prev_bol)
229         Если (state != data.get_state())
230           Переходит к следующей итерации — continue;
234         Возвращает result = result_type(0)
237   Ветка препроцессора — #if defined(BOOST_SPIRIT_LEXERTL_DEBUG)
238     Операция — std::cerr << "Token ignored, continuing matching" << std::endl
242   Записывает в data.get_first() значение end
```

<a id="sym-1750274"></a>

## boost::spirit::lex::lexertl::functor::set_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor.hpp, строка 250 · function

```
std::size_t boost::spirit::lex::lexertl::functor::set_state(MultiPass & mp,std::size_t state)
```

AST · строки 250–261

```
252 Объявляет — std::size_t oldstate = mp.shared()->ftor.get_state();
253 Вызывает mp.shared()->ftor.set_state(state)
255 Ветка препроцессора — #if defined(BOOST_SPIRIT_LEXERTL_DEBUG)
256   Операция — std::cerr << "Switching state from: " << oldstate << " to: " << state << std::endl
260 Возвращает oldstate
```

<a id="sym-1750275"></a>

## boost::spirit::lex::lexertl::functor::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor.hpp, строка 264 · function

```
std::size_t boost::spirit::lex::lexertl::functor::get_state(MultiPass & mp)
```

AST · строки 264–267

```
266 Возвращает mp.shared()->ftor.get_state()
```

<a id="sym-1750276"></a>

## boost::spirit::lex::lexertl::functor::map_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor.hpp, строка 271 · function

```
std::size_t boost::spirit::lex::lexertl::functor::map_state(MultiPass const & mp,char_type const * statename)
```

AST · строки 271–274

```
273 Возвращает mp.shared()->ftor.get_state_id(statename)
```

<a id="sym-1750277"></a>

## boost::spirit::lex::lexertl::functor::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor.hpp, строка 278 · function

```
void boost::spirit::lex::lexertl::functor::destroy(MultiPass const &)
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-1750278"></a>

## boost::spirit::lex::lexertl::detail::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 63 · function

```
boost::spirit::lex::lexertl::detail::data::data(IterData const & data_,Iterator & first,Iterator const & last)
```

AST · строки 63–67

```
64 Инициализирует — : first_(first), last_(last) , state_machine_(data_.state_machine_) , rules_(data_.rules_) , bol_(data_.state_machine_.data()._seen_BOL_assertion)
67 Пустое тело функции.
```

<a id="sym-1750279"></a>

## boost::spirit::lex::lexertl::detail::data::set_state_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 72 · function

```
void boost::spirit::lex::lexertl::detail::data::set_state_name(Char const *)
```

AST с фрагментами · строки 72–80

```
78 Вызывает BOOST_SPIRIT_ASSERT_FAIL(Char, tried_to_set_state_of_stateless_token, ())
```

<a id="sym-1750280"></a>

## boost::spirit::lex::lexertl::detail::data::get_state_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 81 · function

```
char_type const * boost::spirit::lex::lexertl::detail::data::get_state_name() const
```

Возвращает результат rules_.initial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает rules_.initial()
```

<a id="sym-1750281"></a>

## boost::spirit::lex::lexertl::detail::data::get_state_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 82 · function

```
std::size_t boost::spirit::lex::lexertl::detail::data::get_state_id(char_type const *) const
```

AST · строки 82–85

```
84 Возвращает 0
```

<a id="sym-1750282"></a>

## boost::spirit::lex::lexertl::detail::data::get_eoi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 89 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::data::get_eoi() const
```

Границы Ctags · строки 89–89

```
89 Возвращает last_
```

<a id="sym-1750283"></a>

## boost::spirit::lex::lexertl::detail::data::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 101 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::data::less(Iterator const & it,int)
```

Границы Ctags · строки 101–110

```
106 Вызывает BOOST_ASSERT(false && "Are you using lexer semantic actions without using the " "actor_lexer base?")
109 Возвращает it
```

<a id="sym-1750284"></a>

## boost::spirit::lex::lexertl::detail::data::more

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 120 · function

```
void boost::spirit::lex::lexertl::detail::data::more()
```

Передаёт управление BOOST_ASSERT с аргументами false && "Are you using lexer semantic actions without using the " "actor_lexer base?". Сам вызов записан как отдельная инструкция.

AST · строки 120–128

```
125 Вызывает BOOST_ASSERT(false && "Are you using lexer semantic actions without using the " "actor_lexer base?")
```

<a id="sym-1750285"></a>

## boost::spirit::lex::lexertl::detail::data::adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 129 · function

```
bool boost::spirit::lex::lexertl::detail::data::adjust_start()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–129

```
129 Возвращает false
```

<a id="sym-1750286"></a>

## boost::spirit::lex::lexertl::detail::data::revert_adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 130 · function

```
void boost::spirit::lex::lexertl::detail::data::revert_adjust_start()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1750287"></a>

## boost::spirit::lex::lexertl::detail::data::lookahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 139 · function

```
bool boost::spirit::lex::lexertl::detail::data::lookahead(std::size_t,std::size_t=std::size_t (~0))
```

AST · строки 139–148

```
144 Вызывает BOOST_ASSERT(false && "Are you using lexer semantic actions without using the " "actor_lexer base?")
147 Возвращает false
```

<a id="sym-1750288"></a>

## boost::spirit::lex::lexertl::detail::data::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 155 · function

```
std::size_t boost::spirit::lex::lexertl::detail::data::next(Iterator & end,std::size_t & unique_id,bool & prev_bol)
```

AST · строки 155–162

```
157 Записывает в prev_bol значение bol_
159 Операция — typedef basic_iterator_tokeniser<Iterator> tokenizer;
160 Возвращает tokenizer::next(state_machine_, bol_, end, last_ , unique_id)
```

<a id="sym-1750289"></a>

## boost::spirit::lex::lexertl::detail::data::invoke_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 165 · function

```
pass_flags boost::spirit::lex::lexertl::detail::data::invoke_actions(std::size_t,std::size_t,std::size_t,Iterator const &)
```

AST · строки 165–169

```
168 Возвращает pass_flags::pass_normal
```

<a id="sym-1750290"></a>

## boost::spirit::lex::lexertl::detail::data::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 171 · function

```
std::size_t boost::spirit::lex::lexertl::detail::data::get_state() const
```

AST · строки 171–171

```
171 Возвращает 0
```

<a id="sym-1750291"></a>

## boost::spirit::lex::lexertl::detail::data::set_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 172 · function

```
void boost::spirit::lex::lexertl::detail::data::set_state(std::size_t)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1750292"></a>

## boost::spirit::lex::lexertl::detail::data::set_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 174 · function

```
void boost::spirit::lex::lexertl::detail::data::set_end(Iterator const &)
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1750293"></a>

## boost::spirit::lex::lexertl::detail::data::get_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 176 · function

```
Iterator & boost::spirit::lex::lexertl::detail::data::get_first()
```

Границы Ctags · строки 176–176

```
176 Возвращает first_
```

<a id="sym-1750294"></a>

## boost::spirit::lex::lexertl::detail::data::get_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 177 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::data::get_first() const
```

Границы Ctags · строки 177–177

```
177 Возвращает first_
```

<a id="sym-1750295"></a>

## boost::spirit::lex::lexertl::detail::data::get_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 178 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::data::get_last() const
```

Границы Ctags · строки 178–178

```
178 Возвращает last_
```

<a id="sym-1750296"></a>

## boost::spirit::lex::lexertl::detail::data::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 180 · function

```
iterator_range<Iterator> boost::spirit::lex::lexertl::detail::data::get_value() const
```

AST · строки 180–183

```
182 Возвращает iterator_range<Iterator>(first_, last_)
```

<a id="sym-1750297"></a>

## boost::spirit::lex::lexertl::detail::data::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 184 · function

```
bool boost::spirit::lex::lexertl::detail::data::has_value() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 184–184

```
184 Возвращает false
```

<a id="sym-1750298"></a>

## boost::spirit::lex::lexertl::detail::data::reset_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 185 · function

```
void boost::spirit::lex::lexertl::detail::data::reset_value()
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-1750299"></a>

## boost::spirit::lex::lexertl::detail::data::reset_bol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 187 · function

```
void boost::spirit::lex::lexertl::detail::data::reset_bol(bool bol)
```

Выполняет присваивание bol_ из bol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 187–187

```
187 Записывает в bol_ значение bol
```

<a id="sym-1750300"></a>

## boost::spirit::lex::lexertl::detail::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 220 · function

```
boost::spirit::lex::lexertl::detail::data::data(IterData const & data_,Iterator & first,Iterator const & last)
```

AST · строки 220–222

```
221 Инициализирует — : base_type(data_, first, last) , state_(0)
222 Пустое тело функции.
```

<a id="sym-1750301"></a>

## boost::spirit::lex::lexertl::detail::data::set_state_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 226 · function

```
void boost::spirit::lex::lexertl::detail::data::set_state_name(char_type const * new_state)
```

AST · строки 226–237

```
228 Объявляет — std::size_t state_id = this->rules_.state(new_state);
233 Вызывает BOOST_ASSERT(state_id != boost::lexer::npos)
235 Если (state_id != boost::lexer::npos)
236   Записывает в state_ значение state_id
```

<a id="sym-1750302"></a>

## boost::spirit::lex::lexertl::detail::data::get_state_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 238 · function

```
char_type const * boost::spirit::lex::lexertl::detail::data::get_state_name() const
```

Возвращает результат this->rules_.state с аргументами state_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает this->rules_.state(state_)
```

<a id="sym-1750303"></a>

## boost::spirit::lex::lexertl::detail::data::get_state_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 242 · function

```
std::size_t boost::spirit::lex::lexertl::detail::data::get_state_id(char_type const * state) const
```

Возвращает результат this->rules_.state с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает this->rules_.state(state)
```

<a id="sym-1750304"></a>

## boost::spirit::lex::lexertl::detail::data::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 252 · function

```
std::size_t boost::spirit::lex::lexertl::detail::data::next(Iterator & end,std::size_t & unique_id,bool & prev_bol)
```

AST · строки 252–259

```
254 Записывает в prev_bol значение this->bol_
256 Операция — typedef basic_iterator_tokeniser<Iterator> tokenizer;
257 Возвращает tokenizer::next(this->state_machine_, state_, this->bol_, end, this->get_eoi(), unique_id)
```

<a id="sym-1750305"></a>

## boost::spirit::lex::lexertl::detail::data::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 261 · function

```
std::size_t & boost::spirit::lex::lexertl::detail::data::get_state()
```

Границы Ctags · строки 261–261

```
261 Возвращает state_
```

<a id="sym-1750306"></a>

## boost::spirit::lex::lexertl::detail::data::set_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 262 · function

```
void boost::spirit::lex::lexertl::detail::data::set_state(std::size_t state)
```

Выполняет присваивание state_ из state. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 262–262

```
262 Записывает в state_ значение state
```

<a id="sym-1750307"></a>

## boost::spirit::lex::lexertl::detail::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 295 · function

```
boost::spirit::lex::lexertl::detail::data::data(IterData const & data_,Iterator & first,Iterator const & last)
```

AST · строки 295–299

```
296 Инициализирует — : base_type(data_, first, last) , actions_(data_.actions_), hold_(), end_() , value_(iterator_range<Iterator>(last, last)) , has_value_(false), has_hold_(false)
299 Пустое тело функции.
```

<a id="sym-1750308"></a>

## boost::spirit::lex::lexertl::detail::data::invoke_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 302 · function

```
pass_flags boost::spirit::lex::lexertl::detail::data::invoke_actions(std::size_t state,std::size_t & id,std::size_t unique_id,Iterator & end)
```

Возвращает результат actions_.invoke_actions с аргументами state, id, unique_id, end, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–306

```
305 Возвращает actions_.invoke_actions(state, id, unique_id, end, *this)
```

<a id="sym-1750309"></a>

## boost::spirit::lex::lexertl::detail::data::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 315 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::data::less(Iterator & it,int n)
```

Границы Ctags · строки 315–320

```
317 Записывает в it значение this->get_first()
318 Вызывает std::advance(it, n)
319 Возвращает it
```

<a id="sym-1750310"></a>

## boost::spirit::lex::lexertl::detail::data::more

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 327 · function

```
void boost::spirit::lex::lexertl::detail::data::more()
```

AST · строки 327–331

```
329 Записывает в hold_ значение this->get_first()
330 Записывает в has_hold_ значение true
```

<a id="sym-1750311"></a>

## boost::spirit::lex::lexertl::detail::data::lookahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 337 · function

```
bool boost::spirit::lex::lexertl::detail::data::lookahead(std::size_t id,std::size_t state=std::size_t (~0))
```

AST · строки 337–349

```
339 Объявляет — Iterator end = end_;
340 Объявляет — std::size_t unique_id = boost::lexer::npos;
341 Объявляет — bool bol = this->bol_;
343 Если (std::size_t(~0) == state)
344   Записывает в state значение this->state_
346 Операция — typedef basic_iterator_tokeniser<Iterator> tokenizer;
347 Возвращает id == tokenizer::next(this->state_machine_, state, bol, end, this->get_eoi(), unique_id)
```

<a id="sym-1750312"></a>

## boost::spirit::lex::lexertl::detail::data::adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 354 · function

```
bool boost::spirit::lex::lexertl::detail::data::adjust_start()
```

AST · строки 354–362

```
356 Если (!has_hold_)
357   Возвращает false
359 Вызывает std::swap(this->get_first(), hold_)
360 Записывает в has_hold_ значение false
361 Возвращает true
```

<a id="sym-1750313"></a>

## boost::spirit::lex::lexertl::detail::data::revert_adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 363 · function

```
void boost::spirit::lex::lexertl::detail::data::revert_adjust_start()
```

AST · строки 363–368

```
366 Вызывает std::swap(this->get_first(), hold_)
367 Записывает в has_hold_ значение true
```

<a id="sym-1750314"></a>

## boost::spirit::lex::lexertl::detail::data::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 370 · function

```
TokenValue const & boost::spirit::lex::lexertl::detail::data::get_value() const
```

Границы Ctags · строки 370–377

```
372 Если (!has_value_)
373   Записывает в value_ значение iterator_range<Iterator>(this->get_first(), end_)
374   Записывает в has_value_ значение true
376 Возвращает value_
```

<a id="sym-1750315"></a>

## boost::spirit::lex::lexertl::detail::data::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 379 · function

```
void boost::spirit::lex::lexertl::detail::data::set_value(Value const & val)
```

AST · строки 379–383

```
381 Записывает в value_ значение val
382 Записывает в has_value_ значение true
```

<a id="sym-1750316"></a>

## boost::spirit::lex::lexertl::detail::data::set_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 384 · function

```
void boost::spirit::lex::lexertl::detail::data::set_end(Iterator const & it)
```

Выполняет присваивание end_ из it. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 384–387

```
386 Записывает в end_ значение it
```

<a id="sym-1750317"></a>

## boost::spirit::lex::lexertl::detail::data::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 388 · function

```
bool boost::spirit::lex::lexertl::detail::data::has_value() const
```

AST · строки 388–388

```
388 Возвращает has_value_
```

<a id="sym-1750318"></a>

## boost::spirit::lex::lexertl::detail::data::reset_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 389 · function

```
void boost::spirit::lex::lexertl::detail::data::reset_value()
```

Выполняет присваивание has_value_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 389–389

```
389 Записывает в has_value_ значение false
```

<a id="sym-1750319"></a>

## boost::spirit::lex::lexertl::detail::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 428 · function

```
boost::spirit::lex::lexertl::detail::data::data(IterData const & data_,Iterator & first,Iterator const & last)
```

AST · строки 428–435

```
429 Инициализирует — : base_type(data_, first, last) , actions_(data_.actions_), hold_() , has_value_(false), has_hold_(false)
433 Вызывает spirit::traits::assign_to(first, last, value_)
434 Записывает в has_value_ значение true
```

<a id="sym-1750320"></a>

## boost::spirit::lex::lexertl::detail::data::invoke_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 438 · function

```
pass_flags boost::spirit::lex::lexertl::detail::data::invoke_actions(std::size_t state,std::size_t & id,std::size_t unique_id,Iterator & end)
```

Возвращает результат actions_.invoke_actions с аргументами state, id, unique_id, end, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–442

```
441 Возвращает actions_.invoke_actions(state, id, unique_id, end, *this)
```

<a id="sym-1750321"></a>

## boost::spirit::lex::lexertl::detail::data::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 451 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::data::less(Iterator & it,int n)
```

Границы Ctags · строки 451–456

```
453 Записывает в it значение this->get_first()
454 Вызывает std::advance(it, n)
455 Возвращает it
```

<a id="sym-1750322"></a>

## boost::spirit::lex::lexertl::detail::data::more

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 463 · function

```
void boost::spirit::lex::lexertl::detail::data::more()
```

AST · строки 463–467

```
465 Записывает в hold_ значение this->get_first()
466 Записывает в has_hold_ значение true
```

<a id="sym-1750323"></a>

## boost::spirit::lex::lexertl::detail::data::lookahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 473 · function

```
bool boost::spirit::lex::lexertl::detail::data::lookahead(std::size_t id,std::size_t state=std::size_t (~0))
```

AST · строки 473–485

```
475 Объявляет — Iterator end = end_;
476 Объявляет — std::size_t unique_id = boost::lexer::npos;
477 Объявляет — bool bol = this->bol_;
479 Если (std::size_t(~0) == state)
480   Записывает в state значение this->state_
482 Операция — typedef basic_iterator_tokeniser<Iterator> tokenizer;
483 Возвращает id == tokenizer::next(this->state_machine_, state, bol, end, this->get_eoi(), unique_id)
```

<a id="sym-1750324"></a>

## boost::spirit::lex::lexertl::detail::data::adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 490 · function

```
bool boost::spirit::lex::lexertl::detail::data::adjust_start()
```

AST · строки 490–498

```
492 Если (!has_hold_)
493   Возвращает false
495 Вызывает std::swap(this->get_first(), hold_)
496 Записывает в has_hold_ значение false
497 Возвращает true
```

<a id="sym-1750325"></a>

## boost::spirit::lex::lexertl::detail::data::revert_adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 499 · function

```
void boost::spirit::lex::lexertl::detail::data::revert_adjust_start()
```

AST · строки 499–504

```
502 Вызывает std::swap(this->get_first(), hold_)
503 Записывает в has_hold_ значение true
```

<a id="sym-1750326"></a>

## boost::spirit::lex::lexertl::detail::data::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 506 · function

```
token_value_type const & boost::spirit::lex::lexertl::detail::data::get_value() const
```

Границы Ctags · строки 506–513

```
508 Если (!has_value_)
509   Вызывает spirit::traits::assign_to(this->get_first(), end_, value_)
510   Записывает в has_value_ значение true
512 Возвращает value_
```

<a id="sym-1750327"></a>

## boost::spirit::lex::lexertl::detail::data::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 515 · function

```
void boost::spirit::lex::lexertl::detail::data::set_value(Value const & val)
```

AST · строки 515–519

```
517 Записывает в value_ значение val
518 Записывает в has_value_ значение true
```

<a id="sym-1750328"></a>

## boost::spirit::lex::lexertl::detail::data::set_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 520 · function

```
void boost::spirit::lex::lexertl::detail::data::set_end(Iterator const & it)
```

Выполняет присваивание end_ из it. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 520–523

```
522 Записывает в end_ значение it
```

<a id="sym-1750329"></a>

## boost::spirit::lex::lexertl::detail::data::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 524 · function

```
bool boost::spirit::lex::lexertl::detail::data::has_value() const
```

AST · строки 524–524

```
524 Возвращает has_value_
```

<a id="sym-1750330"></a>

## boost::spirit::lex::lexertl::detail::data::reset_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/functor_data.hpp, строка 525 · function

```
void boost::spirit::lex::lexertl::detail::data::reset_value()
```

Выполняет присваивание has_value_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 525–525

```
525 Записывает в has_value_ значение false
```

<a id="sym-1750331"></a>

## boost::spirit::lex::lexertl::detail::string_lit::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 38 · function

```
char boost::spirit::lex::lexertl::detail::string_lit::get(char c)
```

AST · строки 38–38

```
38 Возвращает c
```

<a id="sym-1750332"></a>

## boost::spirit::lex::lexertl::detail::string_lit::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 39 · function

```
std::string boost::spirit::lex::lexertl::detail::string_lit::get(char const * str="")
```

AST · строки 39–39

```
39 Возвращает str
```

<a id="sym-1750333"></a>

## boost::spirit::lex::lexertl::detail::string_lit::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 45 · function

```
wchar_t boost::spirit::lex::lexertl::detail::string_lit::get(char c)
```

AST · строки 45–49

```
47 Операция — typedef std::ctype<wchar_t> ctype_t;
48 Возвращает std::use_facet<ctype_t>(std::locale()).widen(c)
```

<a id="sym-1750334"></a>

## boost::spirit::lex::lexertl::detail::string_lit::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 50 · function

```
std::basic_string<wchar_t> boost::spirit::lex::lexertl::detail::string_lit::get(char const * source="")
```

AST · строки 50–64

```
52 Объявляет — using namespace std;
53 Объявляет — size_t len = strlen(source);
54 Объявляет — boost::scoped_array<wchar_t> result (new wchar_t[len+1]);
55 Записывает в result.get()[len] значение '\0'
59 Вызывает BOOST_ASSERT(std::has_facet<std::ctype<wchar_t> >(std::locale()))
61 Вызывает std::use_facet<std::ctype<wchar_t> >(std::locale()) .widen(source, source + len, result.get())
63 Возвращает result.get()
```

<a id="sym-1750335"></a>

## boost::spirit::lex::lexertl::detail::L

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 68 · function

```
Char boost::spirit::lex::lexertl::detail::L(char c)
```

AST · строки 68–71

```
70 Возвращает string_lit<Char>::get(c)
```

<a id="sym-1750336"></a>

## boost::spirit::lex::lexertl::detail::L

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 74 · function

```
std::basic_string<Char> boost::spirit::lex::lexertl::detail::L(char const * c="")
```

AST · строки 74–77

```
76 Возвращает string_lit<Char>::get(c)
```

<a id="sym-1750337"></a>

## boost::spirit::lex::lexertl::detail::generate_delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 82 · function

```
bool boost::spirit::lex::lexertl::detail::generate_delimiter(std::basic_ostream<Char> & os_)
```

AST · строки 82–86

```
84 Операция — os_ << std::basic_string<Char>(80, '/') << "\n"
85 Возвращает os_.good()
```

<a id="sym-1750338"></a>

## boost::spirit::lex::lexertl::detail::generate_cpp_state_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 94 · function

```
bool boost::spirit::lex::lexertl::detail::generate_cpp_state_info(boost::lexer::basic_rules<Char> const & rules_,std::basic_ostream<Char> & os_,Char const * name_suffix)
```

AST · строки 94–144

```
99 Операция — typedef typename boost::lexer::basic_rules<Char>::string_size_t_map::const_iterator state_iterator;
102 Операция — typedef std::map<std::size_t, Char const*> reverse_state_map_type;
104 Объявляет — reverse_state_map_type reverse_state_map;
105 Объявляет — state_iterator send = rules_.statemap().end();
106 Цикл — for (state_iterator sit = rules_.statemap().begin(); sit != send; ++sit)
108   Операция — typedef typename reverse_state_map_type::value_type value_type;
109   Вызывает reverse_state_map.insert(value_type((*sit).second, (*sit).first.c_str()))
112 Вызывает generate_delimiter(os_)
113 Операция — os_ << "// this table defines the names of the lexer states\n"
114 Операция — os_ << boost::lexer::detail::strings<Char>::char_name() << " const* const lexer_state_names" << (name_suffix[0] ? "_" : "") << name_suffix << "[" << rules_.statemap().size() << "] = \n{\n"
119 Операция — typedef typename reverse_state_map_type::iterator iterator;
120 Объявляет — iterator rend = reverse_state_map.end();
121 Объявляет — std::size_t last_id = 0;
122 Цикл — for (iterator rit = reverse_state_map.begin(); rit != rend; ++last_id)
124   Цикл — for (/**/; last_id < (*rit).first; ++last_id)
126     Операция — os_ << "    0,  // \"<undefined state>\"\n"
128   Операция — os_ << "    " << boost::lexer::detail::strings<Char>::char_prefix() << "\"" << (*rit).second << "\""
131   Если (++rit != rend)
132     Операция — os_ << ",\n"
133   Иначе
134     Операция — os_ << "\n"
136 Операция — os_ << "};\n\n"
138 Вызывает generate_delimiter(os_)
139 Операция — os_ << "// this variable defines the number of lexer states\n"
140 Операция — os_ << "std::size_t const lexer_state_count" << (name_suffix[0] ? "_" : "") << name_suffix << " = " << rules_.statemap().size() << ";\n\n"
143 Возвращает os_.good()
```

<a id="sym-1750339"></a>

## boost::spirit::lex::lexertl::detail::generate_cpp_state_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 148 · function

```
bool boost::spirit::lex::lexertl::detail::generate_cpp_state_table(std::basic_ostream<Char> & os_,Char const * name_suffix,bool bol,bool eol)
```

AST · строки 148–178

```
151 Объявляет — std::basic_string<Char> suffix(L<Char>(name_suffix[0] ? "_" : ""));
152 Обновляет suffix операцией += с name_suffix
154 Вызывает generate_delimiter(os_)
155 Операция — os_ << "// this defines a generic accessors for the information above\n"
156 Операция — os_ << "struct lexer" << suffix << "\n{\n"
157 Операция — os_ << "    // version number and feature-set of compatible static lexer engine\n"
158 Операция — os_ << "    enum\n"
159 Операция — os_ << "    {\n        static_version = " << SPIRIT_STATIC_LEXER_VERSION << ",\n"
160 Операция — os_ << "        supports_bol = " << std::boolalpha << bol << ",\n"
161 Операция — os_ << "        supports_eol = " << std::boolalpha << eol << "\n"
162 Операция — os_ << "    };\n\n"
163 Операция — os_ << "    // return the number of lexer states\n"
164 Операция — os_ << "    static std::size_t state_count()\n"
165 Операция — os_ << "    {\n        return lexer_state_count" << suffix << "; \n    }\n\n"
166 Операция — os_ << "    // return the name of the lexer state as given by 'idx'\n"
167 Операция — os_ << "    static " << boost::lexer::detail::strings<Char>::char_name() << " const* state_name(std::size_t idx)\n"
169 Операция — os_ << "    {\n        return lexer_state_names" << suffix << "[idx]; \n    }\n\n"
170 Операция — os_ << "    // return the next matched token\n"
171 Операция — os_ << "    template<typename Iterator>\n"
172 Операция — os_ << "    static std::size_t next(std::size_t &start_state_, bool& bol_\n"
173 Операция — os_ << "      , Iterator &start_token_, Iterator const& end_, std::size_t& unique_id_)\n"
174 Операция — os_ << "    {\n        return next_token" << suffix << "(start_state_, bol_, start_token_, end_, unique_id_);\n    }\n"
176 Операция — os_ << "};\n\n"
177 Возвращает os_.good()
```

<a id="sym-1750340"></a>

## boost::spirit::lex::lexertl::detail::generate_function_body_dfa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 183 · function

```
bool boost::spirit::lex::lexertl::detail::generate_function_body_dfa(std::basic_ostream<Char> & os_,boost::lexer::basic_state_machine<Char> const & sm_)
```

AST · строки 183–588

```
186 Объявляет — std::size_t const dfas_ = sm_.data()._dfa->size();
187 Объявляет — std::size_t const lookups_ = sm_.data()._lookup->front()->size();
189 Операция — os_ << "    enum {end_state_index, id_index, unique_id_index, " "state_index, bol_index,\n"
191 Операция — os_ << "        eol_index, dead_state_index, dfa_offset};\n\n"
192 Операция — os_ << "    static std::size_t const npos = " "static_cast<std::size_t>(~0);\n"
195 Если (dfas_ > 1)
197   Цикл — for (std::size_t state_ = 0; state_ < dfas_; ++state_)
199     Объявляет — std::size_t i_ = 0;
200     Объявляет — std::size_t j_ = 1;
201     Объявляет — std::size_t count_ = lookups_ / 8;
202     Объявляет — std::size_t const* lookup_ = &sm_.data()._lookup[state_]->front();
203     Объявляет — std::size_t const* dfa_ = &sm_.data()._dfa[state_]->front();
205     Операция — os_ << "    static std::size_t const lookup" << state_ << "_[" << lookups_ << "] = {\n        "
207     Цикл — for (/**/; i_ < count_; ++i_)
209       Объявляет — std::size_t const index_ = i_ * 8;
210       Операция — os_ << lookup_[index_]
211       Цикл — for (/**/; j_ < 8; ++j_)
213         Операция — os_ << ", " << lookup_[index_ + j_]
215       Если (i_ < count_ - 1)
217         Операция — os_ << ",\n        "
219       Записывает в j_ значение 1
221     Операция — os_ << " };\n"
223     Записывает в count_ значение sm_.data()._dfa[state_]->size ()
224     Операция — os_ << "    static const std::size_t dfa" << state_ << "_[" << count_ << "] = {\n        "
226     Обновляет count_ операцией /= с 8
227     Цикл — for (i_ = 0; i_ < count_; ++i_)
229       Объявляет — std::size_t const index_ = i_ * 8;
230       Операция — os_ << dfa_[index_]
231       Цикл — for (j_ = 1; j_ < 8; ++j_)
233         Операция — os_ << ", " << dfa_[index_ + j_]
235       Если (i_ < count_ - 1)
237         Операция — os_ << ",\n        "
241     Объявляет — std::size_t const mod_ = sm_.data()._dfa[state_]->size () % 8;
242     Если (mod_)
244       Объявляет — std::size_t const index_ = count_ * 8;
245       Если (count_)
247         Операция — os_ << ",\n        "
249       Операция — os_ << dfa_[index_]
250       Цикл — for (j_ = 1; j_ < mod_; ++j_)
252         Операция — os_ << ", " << dfa_[index_ + j_]
255     Операция — os_ << " };\n"
258   Объявляет — std::size_t count_ = sm_.data()._dfa_alphabet.size();
259   Объявляет — std::size_t i_ = 1;
261   Операция — os_ << "    static std::size_t const* lookup_arr_[" << count_ << "] = { lookup0_"
263   Цикл — for (i_ = 1; i_ < count_; ++i_)
265     Операция — os_ << ", " << "lookup" << i_ << "_"
267   Операция — os_ << " };\n"
269   Операция — os_ << "    static std::size_t const dfa_alphabet_arr_[" << count_ << "] = { "
271   Операция — os_ << sm_.data()._dfa_alphabet.front ()
272   Цикл — for (i_ = 1; i_ < count_; ++i_)
274     Операция — os_ << ", " << sm_.data()._dfa_alphabet[i_]
276   Операция — os_ << " };\n"
278   Операция — os_ << "    static std::size_t const* dfa_arr_[" << count_ << "] = { "
280   Операция — os_ << "dfa0_"
281   Цикл — for (i_ = 1; i_ < count_; ++i_)
283     Операция — os_ << ", " << "dfa" << i_ << "_"
285   Операция — os_ << " };\n"
287 Иначе
289   Объявляет — std::size_t const* lookup_ = &sm_.data()._lookup[0]->front();
290   Объявляет — std::size_t const* dfa_ = &sm_.data()._dfa[0]->front();
291   Объявляет — std::size_t i_ = 0;
292   Объявляет — std::size_t j_ = 1;
293   Объявляет — std::size_t count_ = lookups_ / 8;
295   Операция — os_ << "    static std::size_t const lookup_["
296   Операция — os_ << sm_.data()._lookup[0]->size() << "] = {\n        "
297   Цикл — for (/**/; i_ < count_; ++i_)
299     Объявляет — const std::size_t index_ = i_ * 8;
300     Операция — os_ << lookup_[index_]
301     Цикл — for (/**/; j_ < 8; ++j_)
303       Операция — os_ << ", " << lookup_[index_ + j_]
305     Если (i_ < count_ - 1)
307       Операция — os_ << ",\n        "
309     Записывает в j_ значение 1
311   Операция — os_ << " };\n"
313   Операция — os_ << "    static std::size_t const dfa_alphabet_ = " << sm_.data()._dfa_alphabet.front () << ";\n"
315   Операция — os_ << "    static std::size_t const dfa_[" << sm_.data()._dfa[0]->size () << "] = {\n        "
317   Записывает в count_ значение sm_.data()._dfa[0]->size () / 8
318   Цикл — for (i_ = 0; i_ < count_; ++i_)
320     Объявляет — const std::size_t index_ = i_ * 8;
321     Операция — os_ << dfa_[index_]
322     Цикл — for (j_ = 1; j_ < 8; ++j_)
324       Операция — os_ << ", " << dfa_[index_ + j_]
326     Если (i_ < count_ - 1)
328       Операция — os_ << ",\n        "
332   Объявляет — const std::size_t mod_ = sm_.data()._dfa[0]->size () % 8;
333   Если (mod_)
335     Объявляет — const std::size_t index_ = count_ * 8;
336     Если (count_)
338       Операция — os_ << ",\n        "
340     Операция — os_ << dfa_[index_]
341     Цикл — for (j_ = 1; j_ < mod_; ++j_)
343       Операция — os_ << ", " << dfa_[index_ + j_]
346   Операция — os_ << " };\n"
349 Операция — os_ << "\n    if (start_token_ == end_)\n"
350 Операция — os_ << "    {\n"
351 Операция — os_ << "        unique_id_ = npos;\n"
352 Операция — os_ << "        return 0;\n"
353 Операция — os_ << "    }\n\n"
354 Если (sm_.data()._seen_BOL_assertion)
356   Операция — os_ << "    bool bol = bol_;\n\n"
359 Если (dfas_ > 1)
361   Операция — os_ << "again:\n"
362   Операция — os_ << "    std::size_t const* lookup_ = lookup_arr_[start_state_];\n"
363   Операция — os_ << "    std::size_t dfa_alphabet_ = dfa_alphabet_arr_[start_state_];\n"
364   Операция — os_ << "    std::size_t const*dfa_ = dfa_arr_[start_state_];\n"
367 Операция — os_ << "    std::size_t const* ptr_ = dfa_ + dfa_alphabet_;\n"
368 Операция — os_ << "    Iterator curr_ = start_token_;\n"
369 Операция — os_ << "    bool end_state_ = *ptr_ != 0;\n"
370 Операция — os_ << "    std::size_t id_ = *(ptr_ + id_index);\n"
371 Операция — os_ << "    std::size_t uid_ = *(ptr_ + unique_id_index);\n"
372 Если (dfas_ > 1)
374   Операция — os_ << "    std::size_t end_start_state_ = start_state_;\n"
376 Если (sm_.data()._seen_BOL_assertion)
378   Операция — os_ << "    bool end_bol_ = bol_;\n"
380 Операция — os_ << "    Iterator end_token_ = start_token_;\n\n"
382 Операция — os_ << "    while (curr_ != end_)\n"
383 Операция — os_ << "    {\n"
385 Если (sm_.data()._seen_BOL_assertion)
387   Операция — os_ << "        std::size_t const BOL_state_ = ptr_[bol_index];\n\n"
390 Если (sm_.data()._seen_EOL_assertion)
392   Операция — os_ << "        std::size_t const EOL_state_ = ptr_[eol_index];\n\n"
395 Если (sm_.data()._seen_BOL_assertion && sm_.data()._seen_EOL_assertion)
397   Операция — os_ << "        if (BOL_state_ && bol)\n"
398   Операция — os_ << "        {\n"
399   Операция — os_ << "            ptr_ = &dfa_[BOL_state_ * dfa_alphabet_];\n"
400   Операция — os_ << "        }\n"
401   Операция — os_ << "        else if (EOL_state_ && *curr_ == '\\n')\n"
402   Операция — os_ << "        {\n"
403   Операция — os_ << "            ptr_ = &dfa_[EOL_state_ * dfa_alphabet_];\n"
404   Операция — os_ << "        }\n"
405   Операция — os_ << "        else\n"
406   Операция — os_ << "        {\n"
407   Если (lookups_ == 256)
409     Операция — os_ << "            unsigned char index = \n"
410     Операция — os_ << "                static_cast<unsigned char>(*curr_++);\n"
412   Иначе
414     Операция — os_ << "            std::size_t index = *curr_++\n"
416   Операция — os_ << "            bol = (index == '\\n') ? true : false;\n"
417   Операция — os_ << "            std::size_t const state_ = ptr_[\n"
418   Операция — os_ << "                lookup_[static_cast<std::size_t>(index)]];\n"
420   Операция — os_ << '\n'
421   Операция — os_ << "            if (state_ == 0) break;\n"
422   Операция — os_ << '\n'
423   Операция — os_ << "            ptr_ = &dfa_[state_ * dfa_alphabet_];\n"
424   Операция — os_ << "        }\n\n"
426 Иначе
426   Если (sm_.data()._seen_BOL_assertion)
428     Операция — os_ << "        if (BOL_state_ && bol)\n"
429     Операция — os_ << "        {\n"
430     Операция — os_ << "            ptr_ = &dfa_[BOL_state_ * dfa_alphabet_];\n"
431     Операция — os_ << "        }\n"
432     Операция — os_ << "        else\n"
433     Операция — os_ << "        {\n"
434     Если (lookups_ == 256)
436       Операция — os_ << "            unsigned char index = \n"
437       Операция — os_ << "                static_cast<unsigned char>(*curr_++);\n"
439     Иначе
441       Операция — os_ << "            std::size_t index = *curr_++\n"
443     Операция — os_ << "            bol = (index == '\\n') ? true : false;\n"
444     Операция — os_ << "            std::size_t const state_ = ptr_[\n"
445     Операция — os_ << "                lookup_[static_cast<std::size_t>(index)]];\n"
447     Операция — os_ << '\n'
448     Операция — os_ << "            if (state_ == 0) break;\n"
449     Операция — os_ << '\n'
450     Операция — os_ << "            ptr_ = &dfa_[state_ * dfa_alphabet_];\n"
451     Операция — os_ << "        }\n\n"
453   Иначе
453     Если (sm_.data()._seen_EOL_assertion)
455       Операция — os_ << "        if (EOL_state_ && *curr_ == '\\n')\n"
456       Операция — os_ << "        {\n"
457       Операция — os_ << "            ptr_ = &dfa_[EOL_state_ * dfa_alphabet_];\n"
458       Операция — os_ << "        }\n"
459       Операция — os_ << "        else\n"
460       Операция — os_ << "        {\n"
461       Если (lookups_ == 256)
463         Операция — os_ << "            unsigned char index = \n"
464         Операция — os_ << "                static_cast<unsigned char>(*curr_++);\n"
466       Иначе
468         Операция — os_ << "            std::size_t index = *curr_++\n"
470       Операция — os_ << "            bol = (index == '\\n') ? true : false;\n"
471       Операция — os_ << "            std::size_t const state_ = ptr_[\n"
472       Операция — os_ << "                lookup_[static_cast<std::size_t>(index)]];\n"
474       Операция — os_ << '\n'
475       Операция — os_ << "            if (state_ == 0) break;\n"
476       Операция — os_ << '\n'
477       Операция — os_ << "            ptr_ = &dfa_[state_ * dfa_alphabet_];\n"
478       Операция — os_ << "        }\n\n"
480     Иначе
482       Операция — os_ << "        std::size_t const state_ =\n"
484       Если (lookups_ == 256)
486         Операция — os_ << "            ptr_[lookup_[" "static_cast<unsigned char>(*curr_++)]];\n"
489       Иначе
491         Операция — os_ << "            ptr_[lookup_[*curr_++]];\n"
494       Операция — os_ << '\n'
495       Операция — os_ << "        if (state_ == 0) break;\n"
496       Операция — os_ << '\n'
497       Операция — os_ << "        ptr_ = &dfa_[state_ * dfa_alphabet_];\n\n"
500 Операция — os_ << "        if (*ptr_)\n"
501 Операция — os_ << "        {\n"
502 Операция — os_ << "            end_state_ = true;\n"
503 Операция — os_ << "            id_ = *(ptr_ + id_index);\n"
504 Операция — os_ << "            uid_ = *(ptr_ + unique_id_index);\n"
505 Если (dfas_ > 1)
507   Операция — os_ << "            end_start_state_ = *(ptr_ + state_index);\n"
509 Если (sm_.data()._seen_BOL_assertion)
511   Операция — os_ << "            end_bol_ = bol;\n"
513 Операция — os_ << "            end_token_ = curr_;\n"
514 Операция — os_ << "        }\n"
515 Операция — os_ << "    }\n\n"
517 Если (sm_.data()._seen_EOL_assertion)
519   Операция — os_ << "    std::size_t const EOL_state_ = ptr_[eol_index];\n\n"
521   Операция — os_ << "    if (EOL_state_ && curr_ == end_)\n"
522   Операция — os_ << "    {\n"
523   Операция — os_ << "        ptr_ = &dfa_[EOL_state_ * dfa_alphabet_];\n\n"
525   Операция — os_ << "        if (*ptr_)\n"
526   Операция — os_ << "        {\n"
527   Операция — os_ << "            end_state_ = true;\n"
528   Операция — os_ << "            id_ = *(ptr_ + id_index);\n"
529   Операция — os_ << "            uid_ = *(ptr_ + unique_id_index);\n"
530   Если (dfas_ > 1)
532     Операция — os_ << "            end_start_state_ = *(ptr_ + state_index);\n"
534   Если (sm_.data()._seen_BOL_assertion)
536     Операция — os_ << "            end_bol_ = bol;\n"
538   Операция — os_ << "            end_token_ = curr_;\n"
539   Операция — os_ << "        }\n"
540   Операция — os_ << "    }\n\n"
543 Операция — os_ << "    if (end_state_)\n"
544 Операция — os_ << "    {\n"
545 Операция — os_ << "        // return longest match\n"
546 Операция — os_ << "        start_token_ = end_token_;\n"
548 Если (dfas_ > 1)
550   Операция — os_ << "        start_state_ = end_start_state_;\n"
551   Операция — os_ << "        if (id_ == 0)\n"
552   Операция — os_ << "        {\n"
553   Если (sm_.data()._seen_BOL_assertion)
555     Операция — os_ << "            bol = end_bol_;\n"
557   Операция — os_ << "            goto again;\n"
558   Операция — os_ << "        }\n"
559   Если (sm_.data()._seen_BOL_assertion)
561     Операция — os_ << "        else\n"
562     Операция — os_ << "        {\n"
563     Операция — os_ << "            bol_ = end_bol_;\n"
564     Операция — os_ << "        }\n"
567 Иначе
567   Если (sm_.data()._seen_BOL_assertion)
569     Операция — os_ << "        bol_ = end_bol_;\n"
572 Операция — os_ << "    }\n"
573 Операция — os_ << "    else\n"
574 Операция — os_ << "    {\n"
576 Если (sm_.data()._seen_BOL_assertion)
578   Операция — os_ << "        bol_ = (*start_token_ == '\\n') ? true : false;\n"
581 Операция — os_ << "        id_ = npos;\n"
582 Операция — os_ << "        uid_ = npos;\n"
583 Операция — os_ << "    }\n\n"
585 Операция — os_ << "    unique_id_ = uid_;\n"
586 Операция — os_ << "    return id_;\n"
587 Возвращает os_.good()
```

<a id="sym-1750341"></a>

## boost::spirit::lex::lexertl::detail::get_charlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 592 · function

```
std::basic_string<Char> boost::spirit::lex::lexertl::detail::get_charlit(Char ch)
```

AST · строки 592–597

```
594 Объявляет — std::basic_string<Char> result;
595 Вызывает boost::lexer::basic_string_token<Char>::escape_char(ch, result)
596 Возвращает result
```

<a id="sym-1750342"></a>

## boost::spirit::lex::lexertl::detail::need_label0_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 601 · function

```
bool boost::spirit::lex::lexertl::detail::need_label0_0(boost::lexer::basic_state_machine<Char> const & sm_)
```

AST · строки 601–627

```
603 Операция — typedef typename boost::lexer::basic_state_machine<Char>::iterator iterator_type;
605 Объявляет — iterator_type iter_ = sm_.begin();
606 Объявляет — std::size_t const states_ = iter_->states;
608 Цикл — for (std::size_t state_ = 0; state_ < states_; ++state_)
610   Если (0 == iter_->bol_index || 0 == iter_->eol_index)
612     Возвращает true
615   Объявляет — std::size_t const transitions_ = iter_->transitions;
616   Цикл — for (std::size_t t_ = 0; t_ < transitions_; ++t_)
618     Если (0 == iter_->goto_state)
620       Возвращает true
622     Операция — ++iter_
624   Если (transitions_ == 0)
624     Операция — ++iter_
626 Возвращает false
```

<a id="sym-1750343"></a>

## boost::spirit::lex::lexertl::detail::generate_function_body_switch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 631 · function

```
bool boost::spirit::lex::lexertl::detail::generate_function_body_switch(std::basic_ostream<Char> & os_,boost::lexer::basic_state_machine<Char> const & sm_)
```

AST · строки 631–871

```
634 Операция — typedef typename boost::lexer::basic_state_machine<Char>::iterator iterator_type;
637 Объявляет — std::size_t const lookups_ = sm_.data()._lookup->front ()->size ();
638 Объявляет — iterator_type iter_ = sm_.begin();
639 Объявляет — iterator_type labeliter_ = iter_;
640 Объявляет — iterator_type end_ = sm_.end();
641 Объявляет — std::size_t const dfas_ = sm_.data()._dfa->size ();
643 Операция — os_ << "    static std::size_t const npos = " "static_cast<std::size_t>(~0);\n"
646 Операция — os_ << "\n    if (start_token_ == end_)\n"
647 Операция — os_ << "    {\n"
648 Операция — os_ << "        unique_id_ = npos;\n"
649 Операция — os_ << "        return 0;\n"
650 Операция — os_ << "    }\n\n"
652 Если (sm_.data()._seen_BOL_assertion)
654   Операция — os_ << "    bool bol = bol_;\n"
657 Если (dfas_ > 1)
659   Операция — os_ << "again:\n"
662 Операция — os_ << "    Iterator curr_ = start_token_;\n"
663 Операция — os_ << "    bool end_state_ = false;\n"
664 Операция — os_ << "    std::size_t id_ = npos;\n"
665 Операция — os_ << "    std::size_t uid_ = npos;\n"
667 Если (dfas_ > 1)
669   Операция — os_ << "    std::size_t end_start_state_ = start_state_;\n"
672 Если (sm_.data()._seen_BOL_assertion)
674   Операция — os_ << "    bool end_bol_ = bol_;\n"
677 Операция — os_ << "    Iterator end_token_ = start_token_;\n"
678 Операция — os_ << '\n'
680 Операция — os_ << "    " << ((lookups_ == 256) ? "char" : "wchar_t") << " ch_ = 0;\n\n"
683 Если (dfas_ > 1)
685   Операция — os_ << "    switch (start_state_)\n"
686   Операция — os_ << "    {\n"
688   Цикл — for (std::size_t i_ = 0; i_ < dfas_; ++i_)
690     Операция — os_ << "    case " << i_ << ":\n"
691     Операция — os_ << "        goto state" << i_ << "_0;\n"
692     Операция — os_ << "        break;\n"
695   Операция — os_ << "    default:\n"
696   Операция — os_ << "        goto end;\n"
697   Операция — os_ << "        break;\n"
698   Операция — os_ << "    }\n"
701 Объявляет — bool need_state0_0_label = need_label0_0(sm_);
703 Цикл — for (std::size_t dfa_ = 0; dfa_ < dfas_; ++dfa_)
705   Объявляет — std::size_t const states_ = iter_->states;
706   Цикл — for (std::size_t state_ = 0; state_ < states_; ++state_)
708     Объявляет — std::size_t const transitions_ = iter_->transitions;
709     Объявляет — std::size_t t_ = 0;
711     Если (dfas_ > 1 || dfa_ != 0 || state_ != 0 || need_state0_0_label)
713       Операция — os_ << "\nstate" << dfa_ << '_' << state_ << ":\n"
716     Если (iter_->end_state)
718       Операция — os_ << "    end_state_ = true;\n"
719       Операция — os_ << "    id_ = " << iter_->id << ";\n"
720       Операция — os_ << "    uid_ = " << iter_->unique_id << ";\n"
721       Операция — os_ << "    end_token_ = curr_;\n"
723       Если (dfas_ > 1)
725         Операция — os_ << "    end_start_state_ = " << iter_->goto_dfa << ";\n"
729       Если (sm_.data()._seen_BOL_assertion)
731         Операция — os_ << "    end_bol_ = bol;\n"
734       Если (transitions_)
734         Операция — os_ << '\n'
737     Если (t_ < transitions_ || iter_->bol_index != boost::lexer::npos || iter_->eol_index != boost::lexer::npos)
741       Операция — os_ << "    if (curr_ == end_) goto end;\n"
742       Операция — os_ << "    ch_ = *curr_;\n"
743       Если (iter_->bol_index != boost::lexer::npos)
745         Операция — os_ << "\n    if (bol) goto state" << dfa_ << '_' << iter_->bol_index << ";\n"
748       Если (iter_->eol_index != boost::lexer::npos)
750         Операция — os_ << "\n    if (ch_ == '\\n') goto state" << dfa_ << '_' << iter_->eol_index << ";\n"
753       Операция — os_ << "    ++curr_;\n"
756     Цикл — for (/**/; t_ < transitions_; ++t_)
758       Объявляет — Char const *ptr_ = iter_->token._charset.c_str();
759       Объявляет — Char const *end2_ = ptr_ + iter_->token._charset.size();
760       Объявляет — Char start_char_ = 0;
761       Объявляет — Char curr_char_ = 0;
762       Объявляет — bool range_ = false;
763       Объявляет — bool first_char_ = true;
765       Операция — os_ << "\n    if ("
767       Цикл с условием — while (ptr_ != end2_)
769         Записывает в curr_char_ значение *ptr_++
771         Если (*ptr_ == curr_char_ + 1)
773           Если (!range_)
775             Записывает в start_char_ значение curr_char_
777           Записывает в range_ значение true
779         Иначе
781           Если (!first_char_)
783             Операция — os_ << ((iter_->token._negated) ? " && " : " || ")
785           Иначе
787             Записывает в first_char_ значение false
789           Если (range_)
791             Если (iter_->token._negated)
793               Операция — os_ << "!"
795             Операция — os_ << "(ch_ >= '" << get_charlit(start_char_) << "' && ch_ <= '" << get_charlit(curr_char_) << "')"
798             Записывает в range_ значение false
800           Иначе
802             Операция — os_ << "ch_ " << ((iter_->token._negated) ? "!=" : "==") << " '" << get_charlit(curr_char_) << "'"
809       Операция — os_ << ") goto state" << dfa_ << '_' << iter_->goto_state << ";\n"
811       Операция — ++iter_
814     Если (!(dfa_ == dfas_ - 1 && state_ == states_ - 1))
816       Операция — os_ << "    goto end;\n"
819     Если (transitions_ == 0)
819       Операция — ++iter_
823 Операция — os_ << "\nend:\n"
824 Операция — os_ << "    if (end_state_)\n"
825 Операция — os_ << "    {\n"
826 Операция — os_ << "        // return longest match\n"
827 Операция — os_ << "        start_token_ = end_token_;\n"
829 Если (dfas_ > 1)
831   Операция — os_ << "        start_state_ = end_start_state_;\n"
832   Операция — os_ << "\n        if (id_ == 0)\n"
833   Операция — os_ << "        {\n"
835   Если (sm_.data()._seen_BOL_assertion)
837     Операция — os_ << "            bol = end_bol_;\n"
840   Операция — os_ << "            goto again;\n"
841   Операция — os_ << "        }\n"
843   Если (sm_.data()._seen_BOL_assertion)
845     Операция — os_ << "        else\n"
846     Операция — os_ << "        {\n"
847     Операция — os_ << "            bol_ = end_bol_;\n"
848     Операция — os_ << "        }\n"
851 Иначе
851   Если (sm_.data()._seen_BOL_assertion)
853     Операция — os_ << "        bol_ = end_bol_;\n"
856 Операция — os_ << "    }\n"
857 Операция — os_ << "    else\n"
858 Операция — os_ << "    {\n"
860 Если (sm_.data()._seen_BOL_assertion)
862   Операция — os_ << "        bol_ = (*start_token_ == '\\n') ? true : false;\n"
864 Операция — os_ << "        id_ = npos;\n"
865 Операция — os_ << "        uid_ = npos;\n"
866 Операция — os_ << "    }\n\n"
868 Операция — os_ << "    unique_id_ = uid_;\n"
869 Операция — os_ << "    return id_;\n"
870 Возвращает os_.good()
```

<a id="sym-1750344"></a>

## boost::spirit::lex::lexertl::detail::generate_cpp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 877 · function

```
bool boost::spirit::lex::lexertl::detail::generate_cpp(boost::lexer::basic_state_machine<Char> const & sm_,boost::lexer::basic_rules<Char> const & rules_,std::basic_ostream<Char> & os_,Char const * name_suffix,F generate_function_body)
```

AST · строки 877–973

```
882 Если (sm_.data()._lookup->empty())
883   Возвращает false
885 Объявляет — std::size_t const dfas_ = sm_.data()._dfa->size();
888 Операция — os_ << "// Copyright (c) 2008-2009 Ben Hanson\n"
889 Операция — os_ << "// Copyright (c) 2008-2011 Hartmut Kaiser\n"
890 Операция — os_ << "//\n"
891 Операция — os_ << "// Distributed under the Boost Software License, " "Version 1.0. (See accompanying\n"
893 Операция — os_ << "// file licence_1_0.txt or copy at " "http://www.boost.org/LICENSE_1_0.txt)\n\n"
895 Операция — os_ << "// Auto-generated by boost::lexer, do not edit\n\n"
897 Объявляет — std::basic_string<Char> guard(name_suffix);
898 Обновляет guard операцией += с L<Char>(name_suffix[0] ? "_" : "")
899 Обновляет guard операцией += с L<Char>(__DATE__ "_" __TIME__)
900 Объявляет — typename std::basic_string<Char>::size_type p = guard.find_first_of(L<Char>(": "));
902 Цикл с условием — while (std::string::npos != p)
904   Вызывает guard.replace(p, 1, L<Char>("_"))
905   Записывает в p значение guard.find_first_of(L<Char>(": "), p)
908 Операция — typedef std::ctype<Char> facet_t;
909 Объявляет — facet_t const& facet = std::use_facet<facet_t>(std::locale());
910 Операция — typedef typename std::basic_string<Char>::iterator iter_t;
911 Цикл — for (iter_t iter = guard.begin(), last = guard.end(); iter != last; ++iter)
913   Записывает в *iter значение facet.toupper(*iter)
916 Операция — os_ << "#if !defined(BOOST_SPIRIT_LEXER_NEXT_TOKEN_" << guard << ")\n"
917 Операция — os_ << "#define BOOST_SPIRIT_LEXER_NEXT_TOKEN_" << guard << "\n\n"
919 Операция — os_ << "#include <boost/spirit/home/support/detail/lexer/char_traits.hpp>\n\n"
921 Вызывает generate_delimiter(os_)
922 Операция — os_ << "// the generated table of state names and the tokenizer have to be\n" "// defined in the boost::spirit::lex::lexertl::static_ namespace\n"
924 Операция — os_ << "namespace boost { namespace spirit { namespace lex { " "namespace lexertl { namespace static_ {\n\n"
928 Если (!generate_cpp_state_info(rules_, os_, name_suffix))
929   Возвращает false
931 Вызывает generate_delimiter(os_)
932 Операция — os_ << "// this function returns the next matched token\n"
933 Операция — os_ << "template<typename Iterator>\n"
934 Операция — os_ << "std::size_t next_token" << (name_suffix[0] ? "_" : "") << name_suffix << " ("
937 Если (dfas_ > 1)
939   Операция — os_ << "std::size_t& start_state_, "
941 Иначе
943   Операция — os_ << "std::size_t& /*start_state_*/, "
945 Если (sm_.data()._seen_BOL_assertion)
947   Операция — os_ << "bool& bol_, "
949 Иначе
951   Операция — os_ << "bool& /*bol_*/, "
953 Операция — os_ << "\n    "
955 Операция — os_ << "Iterator &start_token_, Iterator const& end_, "
956 Операция — os_ << "std::size_t& unique_id_)\n"
957 Операция — os_ << "{\n"
958 Если (!generate_function_body(os_, sm_))
959   Возвращает false
960 Операция — os_ << "}\n\n"
962 Если (!generate_cpp_state_table<Char>(os_, name_suffix , sm_.data()._seen_BOL_assertion, sm_.data()._seen_EOL_assertion))
965   Возвращает false
968 Операция — os_ << "}}}}}  // namespace boost::spirit::lex::lexertl::static_\n\n"
970 Операция — os_ << "#endif\n"
972 Возвращает os_.good()
```

<a id="sym-1750345"></a>

## boost::spirit::lex::lexertl::generate_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 980 · function

```
bool boost::spirit::lex::lexertl::generate_static(Lexer const & lexer,std::basic_ostream<typename Lexer::char_type> & os,typename Lexer::char_type const * name_suffix,F f)
```

AST · строки 980–988

```
984 Если (!lexer.init_dfa(true))
985   Возвращает false
986 Возвращает detail::generate_cpp(lexer.state_machine_, lexer.rules_, os , name_suffix, f)
```

<a id="sym-1750346"></a>

## boost::spirit::lex::lexertl::generate_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 995 · function

```
bool boost::spirit::lex::lexertl::generate_static(Lexer const & lexer,std::basic_ostream<typename Lexer::char_type> & os,typename Lexer::char_type const * name_suffix=detail::L<typename Lexer::char_type> ())
```

Возвращает результат generate_static с аргументами lexer, os, name_suffix , &detail::generate_function_body_dfa<typename Lexer::char_type>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 995–1002

```
1000 Возвращает generate_static(lexer, os, name_suffix , &detail::generate_function_body_dfa<typename Lexer::char_type>)
```

<a id="sym-1750347"></a>

## boost::spirit::lex::lexertl::generate_static_dfa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 1007 · function

```
bool boost::spirit::lex::lexertl::generate_static_dfa(Lexer const & lexer,std::basic_ostream<typename Lexer::char_type> & os,typename Lexer::char_type const * name_suffix=detail::L<typename Lexer::char_type> ())
```

Возвращает результат generate_static с аргументами lexer, os, name_suffix , &detail::generate_function_body_dfa<typename Lexer::char_type>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1007–1014

```
1012 Возвращает generate_static(lexer, os, name_suffix , &detail::generate_function_body_dfa<typename Lexer::char_type>)
```

<a id="sym-1750348"></a>

## boost::spirit::lex::lexertl::generate_static_switch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/generate_static.hpp, строка 1019 · function

```
bool boost::spirit::lex::lexertl::generate_static_switch(Lexer const & lexer,std::basic_ostream<typename Lexer::char_type> & os,typename Lexer::char_type const * name_suffix=detail::L<typename Lexer::char_type> ())
```

Возвращает результат generate_static с аргументами lexer, os, name_suffix , &detail::generate_function_body_switch<typename Lexer::char_type>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1019–1026

```
1024 Возвращает generate_static(lexer, os, name_suffix , &detail::generate_function_body_switch<typename Lexer::char_type>)
```

<a id="sym-1750349"></a>

## boost::spirit::lex::lexertl::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/iterator.hpp, строка 82 · function

```
boost::spirit::lex::lexertl::iterator::iterator(IteratorData const & iterdata_,base_iterator_type & first,base_iterator_type const & last,char_type const * state=0)
```

AST · строки 82–88

```
84 Инициализирует — : base_type(functor_type(unique_functor_type() , shared_functor_type(iterdata_, first, last)))
87 Вызывает set_state(map_state(state))
```

<a id="sym-1750350"></a>

## boost::spirit::lex::lexertl::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/iterator.hpp, строка 91 · function

```
boost::spirit::lex::lexertl::iterator::iterator()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1750351"></a>

## boost::spirit::lex::lexertl::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/iterator.hpp, строка 95 · function

```
boost::spirit::lex::lexertl::iterator::iterator(const base_type & base)
```

AST · строки 95–96

```
96 Инициализирует — : base_type(base)
96 Пустое тело функции.
```

<a id="sym-1750352"></a>

## boost::spirit::lex::lexertl::iterator::set_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/iterator.hpp, строка 99 · function

```
std::size_t boost::spirit::lex::lexertl::iterator::set_state(std::size_t state)
```

Возвращает результат unique_functor_type::set_state с аргументами *this, state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает unique_functor_type::set_state(*this, state)
```

<a id="sym-1750353"></a>

## boost::spirit::lex::lexertl::iterator::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/iterator.hpp, строка 105 · function

```
std::size_t boost::spirit::lex::lexertl::iterator::get_state()
```

Возвращает результат unique_functor_type::get_state с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает unique_functor_type::get_state(*this)
```

<a id="sym-1750354"></a>

## boost::spirit::lex::lexertl::iterator::map_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/iterator.hpp, строка 112 · function

```
std::size_t boost::spirit::lex::lexertl::iterator::map_state(char_type const * statename)
```

AST · строки 112–117

```
114 Возвращает (0 != statename) ? unique_functor_type::map_state(*this, statename) : 0
```

<a id="sym-1750355"></a>

## boost::spirit::traits::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/iterator.hpp, строка 128 · function

```
void boost::spirit::traits::clear_queue(spirit::lex::lexertl::iterator<Functor> & mp,BOOST_SCOPED_ENUM (traits::clear_mode)mode)
```

Передаёт управление mp.clear_queue с аргументами mode. Сам вызов записан как отдельная инструкция.

AST · строки 128–132

```
131 Вызывает mp.clear_queue(mode)
```

<a id="sym-1750356"></a>

## boost::spirit::traits::inhibit_clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/iterator.hpp, строка 135 · function

```
void boost::spirit::traits::inhibit_clear_queue(spirit::lex::lexertl::iterator<Functor> & mp,bool flag)
```

Передаёт управление mp.inhibit_clear_queue с аргументами flag. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает mp.inhibit_clear_queue(flag)
```

<a id="sym-1750357"></a>

## boost::spirit::traits::inhibit_clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/iterator.hpp, строка 141 · function

```
bool boost::spirit::traits::inhibit_clear_queue(spirit::lex::lexertl::iterator<Functor> & mp)
```

Возвращает результат mp.inhibit_clear_queue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает mp.inhibit_clear_queue()
```

<a id="sym-1750358"></a>

## boost::spirit::lex::lexertl::basic_iterator_tokeniser::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/iterator_tokenizer.hpp, строка 30 · function

```
std::size_t boost::spirit::lex::lexertl::basic_iterator_tokeniser::next(boost::lexer::basic_state_machine<char_type> const & state_machine_,std::size_t & dfa_state_,bool & bol_,Iterator & start_token_,Iterator const & end_,std::size_t & unique_id_)
```

AST · строки 30–147

```
35 Если (start_token_ == end_)
37   Записывает в unique_id_ значение boost::lexer::npos
38   Возвращает 0
41 Объявляет — bool bol = bol_;
42 Объявляет — boost::lexer::detail::internals const& internals_ = state_machine_.data();
45 Операция — again: std::size_t const* lookup_ = &internals_._lookup[dfa_state_]-> front ();
48 Объявляет — std::size_t dfa_alphabet_ = internals_._dfa_alphabet[dfa_state_];
49 Объявляет — std::size_t const* dfa_ = &internals_._dfa[dfa_state_]->front ();
51 Объявляет — std::size_t const* ptr_ = dfa_ + dfa_alphabet_;
52 Объявляет — Iterator curr_ = start_token_;
53 Объявляет — bool end_state_ = *ptr_ != 0;
54 Объявляет — std::size_t id_ = *(ptr_ + boost::lexer::id_index);
55 Объявляет — std::size_t uid_ = *(ptr_ + boost::lexer::unique_id_index);
56 Объявляет — std::size_t end_start_state_ = dfa_state_;
57 Объявляет — bool end_bol_ = bol_;
58 Объявляет — Iterator end_token_ = start_token_;
60 Цикл с условием — while (curr_ != end_)
62   Объявляет — std::size_t const BOL_state_ = ptr_[boost::lexer::bol_index];
63   Объявляет — std::size_t const EOL_state_ = ptr_[boost::lexer::eol_index];
65   Если (BOL_state_ && bol)
67     Записывает в ptr_ значение &dfa_[BOL_state_ * dfa_alphabet_]
69   Иначе
69     Если (EOL_state_ && *curr_ == '\n')
71       Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
73     Иначе
75       Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
78       Операция — typedef typename boost::lexer::char_traits<value_type>::index_type index_type;
82       Объявляет — index_type index = boost::lexer::char_traits<value_type>::call(*curr_++);
84       Записывает в bol значение (index == '\n') ? true : false
85       Объявляет — std::size_t const state_ = ptr_[ lookup_[static_cast<std::size_t>(index)]];
88       Если (state_ == 0)
90         Выходит из ближайшего цикла или switch — break;
93       Записывает в ptr_ значение &dfa_[state_ * dfa_alphabet_]
96   Если (*ptr_)
98     Записывает в end_state_ значение true
99     Записывает в id_ значение *(ptr_ + boost::lexer::id_index)
100     Записывает в uid_ значение *(ptr_ + boost::lexer::unique_id_index)
101     Записывает в end_start_state_ значение *(ptr_ + boost::lexer::state_index)
102     Записывает в end_bol_ значение bol
103     Записывает в end_token_ значение curr_
107 Объявляет — std::size_t const EOL_state_ = ptr_[boost::lexer::eol_index];
109 Если (EOL_state_ && curr_ == end_)
111   Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
113   Если (*ptr_)
115     Записывает в end_state_ значение true
116     Записывает в id_ значение *(ptr_ + boost::lexer::id_index)
117     Записывает в uid_ значение *(ptr_ + boost::lexer::unique_id_index)
118     Записывает в end_start_state_ значение *(ptr_ + boost::lexer::state_index)
119     Записывает в end_bol_ значение bol
120     Записывает в end_token_ значение curr_
124 Если (end_state_)
126   Записывает в dfa_state_ значение end_start_state_
127   Записывает в start_token_ значение end_token_
129   Если (id_ == 0)
131     Записывает в bol значение end_bol_
132     Переходит к метке — goto again;
134   Иначе
136     Записывает в bol_ значение end_bol_
139 Иначе
140   Записывает в bol_ значение (*start_token_ == '\n') ? true : false
141   Записывает в id_ значение boost::lexer::npos
142   Записывает в uid_ значение boost::lexer::npos
145 Записывает в unique_id_ значение uid_
146 Возвращает id_
```

<a id="sym-1750359"></a>

## boost::spirit::lex::lexertl::basic_iterator_tokeniser::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/iterator_tokenizer.hpp, строка 150 · function

```
std::size_t boost::spirit::lex::lexertl::basic_iterator_tokeniser::next(boost::lexer::basic_state_machine<char_type> const & state_machine_,bool & bol_,Iterator & start_token_,Iterator const & end_,std::size_t & unique_id_)
```

AST · строки 150–249

```
155 Если (start_token_ == end_)
157   Записывает в unique_id_ значение boost::lexer::npos
158   Возвращает 0
161 Объявляет — bool bol = bol_;
162 Объявляет — std::size_t const* lookup_ = &state_machine_.data()._lookup[0]->front();
163 Объявляет — std::size_t dfa_alphabet_ = state_machine_.data()._dfa_alphabet[0];
164 Объявляет — std::size_t const* dfa_ = &state_machine_.data()._dfa[0]->front ();
165 Объявляет — std::size_t const* ptr_ = dfa_ + dfa_alphabet_;
167 Объявляет — Iterator curr_ = start_token_;
168 Объявляет — bool end_state_ = *ptr_ != 0;
169 Объявляет — std::size_t id_ = *(ptr_ + boost::lexer::id_index);
170 Объявляет — std::size_t uid_ = *(ptr_ + boost::lexer::unique_id_index);
171 Объявляет — bool end_bol_ = bol_;
172 Объявляет — Iterator end_token_ = start_token_;
174 Цикл с условием — while (curr_ != end_)
176   Объявляет — std::size_t const BOL_state_ = ptr_[boost::lexer::bol_index];
177   Объявляет — std::size_t const EOL_state_ = ptr_[boost::lexer::eol_index];
179   Если (BOL_state_ && bol)
181     Записывает в ptr_ значение &dfa_[BOL_state_ * dfa_alphabet_]
183   Иначе
183     Если (EOL_state_ && *curr_ == '\n')
185       Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
187     Иначе
189       Операция — typedef typename std::iterator_traits<Iterator>::value_type value_type;
192       Операция — typedef typename boost::lexer::char_traits<value_type>::index_type index_type;
196       Объявляет — index_type index = boost::lexer::char_traits<value_type>::call(*curr_++);
198       Записывает в bol значение (index == '\n') ? true : false
199       Объявляет — std::size_t const state_ = ptr_[ lookup_[static_cast<std::size_t>(index)]];
202       Если (state_ == 0)
204         Выходит из ближайшего цикла или switch — break;
207       Записывает в ptr_ значение &dfa_[state_ * dfa_alphabet_]
210   Если (*ptr_)
212     Записывает в end_state_ значение true
213     Записывает в id_ значение *(ptr_ + boost::lexer::id_index)
214     Записывает в uid_ значение *(ptr_ + boost::lexer::unique_id_index)
215     Записывает в end_bol_ значение bol
216     Записывает в end_token_ значение curr_
220 Объявляет — std::size_t const EOL_state_ = ptr_[boost::lexer::eol_index];
222 Если (EOL_state_ && curr_ == end_)
224   Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
226   Если (*ptr_)
228     Записывает в end_state_ значение true
229     Записывает в id_ значение *(ptr_ + boost::lexer::id_index)
230     Записывает в uid_ значение *(ptr_ + boost::lexer::unique_id_index)
231     Записывает в end_bol_ значение bol
232     Записывает в end_token_ значение curr_
236 Если (end_state_)
238   Записывает в bol_ значение end_bol_
239   Записывает в start_token_ значение end_token_
241 Иначе
242   Записывает в bol_ значение *start_token_ == '\n'
243   Записывает в id_ значение boost::lexer::npos
244   Записывает в uid_ значение boost::lexer::npos
247 Записывает в unique_id_ значение uid_
248 Возвращает id_
```

<a id="sym-1750360"></a>

## boost::spirit::lex::lexertl::detail::must_escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 41 · function

```
bool boost::spirit::lex::lexertl::detail::must_escape(Char c)
```

AST · строки 41–60

```
44 Выбор ветви — switch (c)
45   Ветка '+'
45   Ветка '/'
45   Ветка '*'
45   Ветка '?'
46   Ветка '|'
47   Ветка '('
47   Ветка ')'
48   Ветка '['
48   Ветка ']'
49   Ветка '{'
49   Ветка '}'
50   Ветка '.'
51   Ветка '^'
51   Ветка '$'
52   Ветка '\\'
53   Ветка '"'
54     Возвращает true
56   Ветка default
57     Выходит из ближайшего цикла или switch — break;
59 Возвращает false
```

<a id="sym-1750361"></a>

## boost::spirit::lex::lexertl::detail::escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 68 · function

```
std::basic_string<Char> boost::spirit::lex::lexertl::detail::escape(Char ch)
```

AST · строки 68–77

```
70 Объявляет — std::basic_string<Char> result(1, ch);
71 Если (detail::must_escape(ch))
73   Операция — typedef typename std::basic_string<Char>::size_type size_type;
74   Вызывает result.insert((size_type)0, 1, '\\')
76 Возвращает result
```

<a id="sym-1750362"></a>

## boost::spirit::lex::lexertl::detail::map_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 82 · function

```
boost::lexer::regex_flags boost::spirit::lex::lexertl::detail::map_flags(unsigned int flags)
```

AST · строки 82–91

```
84 Объявляет — unsigned int retval = boost::lexer::none;
85 Если (flags & match_flags::match_not_dot_newline)
86   Обновляет retval операцией |= с boost::lexer::dot_not_newline
87 Если (flags & match_flags::match_icase)
88   Обновляет retval операцией |= с boost::lexer::icase
90 Возвращает boost::lexer::regex_flags(retval)
```

<a id="sym-1750363"></a>

## boost::spirit::lex::lexertl::generate_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 96 · prototype

```
bool boost::spirit::lex::lexertl::generate_static(Lexer const &,std::basic_ostream<typename Lexer::char_type> &,typename Lexer::char_type const *,F)
```

[Разбор связанной реализации](symbols-1751.md#sym-1750345)

<a id="sym-1750364"></a>

## boost::spirit::lex::lexertl::lexer::dummy::true_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 152 · function

```
void boost::spirit::lex::lexertl::lexer::dummy::true_()
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1750365"></a>

## boost::spirit::lex::lexertl::lexer::operator safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 158 · function

```
boost::spirit::lex::lexertl::lexer::operator safe_bool() const
```

Границы Ctags · строки 158–159

```
159 Возвращает initialized_dfa_ ? &dummy::true_ : 0
```

<a id="sym-1750366"></a>

## boost::spirit::lex::lexertl::lexer::iterator_data_type::iterator_data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 182 · function

```
boost::spirit::lex::lexertl::lexer::iterator_data_type::iterator_data_type(boost::lexer::basic_state_machine<char_type> const & sm,boost::lexer::basic_rules<char_type> const & rules,semantic_actions_type const & actions)
```

AST · строки 182–187

```
186 Инициализирует — : state_machine_(sm), rules_(rules), actions_(actions)
187 Пустое тело функции.
```

<a id="sym-1750367"></a>

## boost::spirit::lex::lexertl::lexer::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 200 · function

```
iterator_type boost::spirit::lex::lexertl::lexer::begin(Iterator & first,Iterator const & last,char_type const * initial_state=0) const
```

AST · строки 200–208

```
203 Если (!init_dfa())
204   Возвращает iterator_type()
206 Объявляет — iterator_data_type iterator_data(state_machine_, rules_, actions_);
207 Возвращает iterator_type(iterator_data, first, last, initial_state)
```

<a id="sym-1750368"></a>

## boost::spirit::lex::lexertl::lexer::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 212 · function

```
iterator_type boost::spirit::lex::lexertl::lexer::end() const
```

Возвращает результат iterator_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает iterator_type()
```

<a id="sym-1750369"></a>

## boost::spirit::lex::lexertl::lexer::lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 219 · function

```
boost::spirit::lex::lexertl::lexer::lexer(unsigned int flags)
```

AST · строки 219–223

```
220 Инициализирует — : flags_(detail::map_flags(flags)) , rules_(flags_) , initialized_dfa_(false)
223 Пустое тело функции.
```

<a id="sym-1750370"></a>

## boost::spirit::lex::lexertl::lexer::add_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 227 · function

```
std::size_t boost::spirit::lex::lexertl::lexer::add_token(char_type const * state,char_type tokendef,std::size_t token_id,char_type const * targetstate)
```

AST · строки 227–240

```
230 Вызывает add_state(state)
231 Записывает в initialized_dfa_ значение false
232 Если (state == all_states())
233   Возвращает rules_.add(state, detail::escape(tokendef), token_id, rules_.dot())
235 Если (0 == targetstate)
236   Записывает в targetstate значение state
237 Иначе
238   Вызывает add_state(targetstate)
239 Возвращает rules_.add(state, detail::escape(tokendef), token_id, targetstate)
```

<a id="sym-1750371"></a>

## boost::spirit::lex::lexertl::lexer::add_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 241 · function

```
std::size_t boost::spirit::lex::lexertl::lexer::add_token(char_type const * state,string_type const & tokendef,std::size_t token_id,char_type const * targetstate)
```

AST · строки 241–254

```
244 Вызывает add_state(state)
245 Записывает в initialized_dfa_ значение false
246 Если (state == all_states())
247   Возвращает rules_.add(state, tokendef, token_id, rules_.dot())
249 Если (0 == targetstate)
250   Записывает в targetstate значение state
251 Иначе
252   Вызывает add_state(targetstate)
253 Возвращает rules_.add(state, tokendef, token_id, targetstate)
```

<a id="sym-1750372"></a>

## boost::spirit::lex::lexertl::lexer::add_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 257 · function

```
void boost::spirit::lex::lexertl::lexer::add_pattern(char_type const * state,string_type const & name,string_type const & patterndef)
```

AST · строки 257–263

```
260 Вызывает add_state(state)
261 Вызывает rules_.add_macro(name.c_str(), patterndef)
262 Записывает в initialized_dfa_ значение false
```

<a id="sym-1750373"></a>

## boost::spirit::lex::lexertl::lexer::get_rules

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 265 · function

```
boost::lexer::rules const & boost::spirit::lex::lexertl::lexer::get_rules() const
```

Границы Ctags · строки 265–265

```
265 Возвращает rules_
```

<a id="sym-1750374"></a>

## boost::spirit::lex::lexertl::lexer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 267 · function

```
void boost::spirit::lex::lexertl::lexer::clear(char_type const * state)
```

AST · строки 267–273

```
269 Объявляет — std::size_t s = rules_.state(state);
270 Если (boost::lexer::npos != s)
271   Вызывает rules_.clear(state)
272 Записывает в initialized_dfa_ значение false
```

<a id="sym-1750375"></a>

## boost::spirit::lex::lexertl::lexer::add_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 274 · function

```
std::size_t boost::spirit::lex::lexertl::lexer::add_state(char_type const * state)
```

AST · строки 274–285

```
276 Если (state == all_states())
277   Возвращает all_states_id
279 Объявляет — std::size_t stateid = rules_.state(state);
280 Если (boost::lexer::npos == stateid)
281   Записывает в stateid значение rules_.add_state(state)
282   Записывает в initialized_dfa_ значение false
284 Возвращает stateid
```

<a id="sym-1750376"></a>

## boost::spirit::lex::lexertl::lexer::initial_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 286 · function

```
string_type boost::spirit::lex::lexertl::lexer::initial_state() const
```

AST · строки 286–289

```
288 Возвращает string_type(rules_.initial())
```

<a id="sym-1750377"></a>

## boost::spirit::lex::lexertl::lexer::all_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 290 · function

```
string_type boost::spirit::lex::lexertl::lexer::all_states() const
```

AST · строки 290–293

```
292 Возвращает string_type(rules_.all_states())
```

<a id="sym-1750378"></a>

## boost::spirit::lex::lexertl::lexer::add_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 297 · function

```
void boost::spirit::lex::lexertl::lexer::add_action(std::size_t unique_id,std::size_t state,F act)
```

AST · строки 297–320

```
303 Операция — typedef typename Functor::wrap_action_type wrapper_type;
304 Если (state == all_states_id)
306   Операция — typedef typename basic_rules_type::string_size_t_map::const_iterator state_iterator;
310   Объявляет — std::size_t states = rules_.statemap().size();
311   Цикл — for (state_iterator it = rules_.statemap().begin(), end = rules_.statemap().end(); it != end; ++it)
313     Цикл — for (std::size_t j = 0; j < states; ++j)
314       Вызывает actions_.add_action(unique_id + j, it->second, wrapper_type::call(act))
317 Иначе
318   Вызывает actions_.add_action(unique_id, state, wrapper_type::call(act))
```

<a id="sym-1750379"></a>

## boost::spirit::lex::lexertl::lexer::init_dfa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 332 · function

```
bool boost::spirit::lex::lexertl::lexer::init_dfa(bool minimize=false) const
```

AST · строки 332–352

```
334 Если (!initialized_dfa_)
335   Вызывает state_machine_.clear()
336   Операция — typedef boost::lexer::basic_generator<char_type> generator;
337   Вызывает generator::build (rules_, state_machine_)
338   Если (minimize)
339     Вызывает generator::minimise (state_machine_)
341   Ветка препроцессора — #if defined(BOOST_SPIRIT_LEXERTL_DEBUG)
342     Вызывает boost::lexer::debug::dump(state_machine_, std::cerr)
344   Записывает в initialized_dfa_ значение true
351 Возвращает true
```

<a id="sym-1750380"></a>

## boost::spirit::lex::lexertl::actor_lexer::actor_lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/lexer.hpp, строка 396 · function

```
boost::spirit::lex::lexertl::actor_lexer::actor_lexer(unsigned int flags)
```

AST · строки 396–397

```
397 Инициализирует — : lexer<Token, Iterator, Functor>(flags)
397 Пустое тело функции.
```

<a id="sym-1750381"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 134 · function

```
boost::spirit::lex::lexertl::position_token::position_token()
```

AST · строки 134–135

```
135 Инициализирует — : id_(id_type(boost::lexer::npos))
135 Пустое тело функции.
```

<a id="sym-1750382"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 138 · function

```
boost::spirit::lex::lexertl::position_token::position_token(int)
```

AST · строки 138–139

```
139 Инициализирует — : id_(id_type(0))
139 Пустое тело функции.
```

<a id="sym-1750383"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 141 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t)
```

AST · строки 141–142

```
142 Инициализирует — : id_(id)
142 Пустое тело функции.
```

<a id="sym-1750384"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 144 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t,token_value_type)
```

AST · строки 144–145

```
145 Инициализирует — : id_(id)
145 Пустое тело функции.
```

<a id="sym-1750385"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 147 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t,Iterator const & first,Iterator const & last)
```

AST · строки 147–149

```
149 Инициализирует — : id_(id), matched_(first, last)
149 Пустое тело функции.
```

<a id="sym-1750386"></a>

## boost::spirit::lex::lexertl::position_token::operator id_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 154 · function

```
boost::spirit::lex::lexertl::position_token::operator id_type() const
```

Границы Ctags · строки 154–154

```
154 Возвращает id_
```

<a id="sym-1750387"></a>

## boost::spirit::lex::lexertl::position_token::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 157 · function

```
id_type boost::spirit::lex::lexertl::position_token::id() const
```

AST · строки 157–157

```
157 Возвращает id_
```

<a id="sym-1750388"></a>

## boost::spirit::lex::lexertl::position_token::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 158 · function

```
void boost::spirit::lex::lexertl::position_token::id(id_type newid)
```

Выполняет присваивание id_ из newid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–158

```
158 Записывает в id_ значение newid
```

<a id="sym-1750389"></a>

## boost::spirit::lex::lexertl::position_token::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 160 · function

```
std::size_t boost::spirit::lex::lexertl::position_token::state() const
```

AST · строки 160–160

```
160 Возвращает 0
```

<a id="sym-1750390"></a>

## boost::spirit::lex::lexertl::position_token::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 162 · function

```
bool boost::spirit::lex::lexertl::position_token::is_valid() const
```

AST · строки 162–165

```
164 Возвращает 0 != id_ && id_type(boost::lexer::npos) != id_
```

<a id="sym-1750391"></a>

## boost::spirit::lex::lexertl::position_token::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 168 · function

```
iterator_type boost::spirit::lex::lexertl::position_token::begin() const
```

Возвращает результат matched_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает matched_.begin()
```

<a id="sym-1750392"></a>

## boost::spirit::lex::lexertl::position_token::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 169 · function

```
iterator_type boost::spirit::lex::lexertl::position_token::end() const
```

Возвращает результат matched_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает matched_.end()
```

<a id="sym-1750393"></a>

## boost::spirit::lex::lexertl::position_token::matched

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 171 · function

```
iterpair_type & boost::spirit::lex::lexertl::position_token::matched()
```

Границы Ctags · строки 171–171

```
171 Возвращает matched_
```

<a id="sym-1750394"></a>

## boost::spirit::lex::lexertl::position_token::matched

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 172 · function

```
iterpair_type const & boost::spirit::lex::lexertl::position_token::matched() const
```

Границы Ctags · строки 172–172

```
172 Возвращает matched_
```

<a id="sym-1750395"></a>

## boost::spirit::lex::lexertl::position_token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 174 · function

```
token_value_type & boost::spirit::lex::lexertl::position_token::value()
```

Границы Ctags · строки 174–174

```
174 Объявляет — static token_value_type u;
174 Возвращает u
```

<a id="sym-1750396"></a>

## boost::spirit::lex::lexertl::position_token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 175 · function

```
token_value_type const & boost::spirit::lex::lexertl::position_token::value() const
```

Границы Ctags · строки 175–175

```
175 Возвращает unused
```

<a id="sym-1750397"></a>

## boost::spirit::lex::lexertl::position_token::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 180 · function

```
position_token & boost::spirit::lex::lexertl::position_token::operator =(position_token const & rhs)
```

Границы Ctags · строки 180–189

```
182 Если (this != &rhs)
184   Записывает в id_ значение rhs.id_
185   Если (is_valid())
186     Записывает в matched_ значение rhs.matched_
188 Возвращает *this
```

<a id="sym-1750398"></a>

## boost::spirit::lex::lexertl::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 201 · function

```
std::basic_ostream<Char,Traits> & boost::spirit::lex::lexertl::operator <<(std::basic_ostream<Char,Traits> & os,position_token<Iterator,AttributeTypes,HasState,Idtype> const & t)
```

AST · строки 201–213

```
204 Если (t.is_valid())
205   Объявляет — Iterator end = t.end();
206   Цикл — for (Iterator it = t.begin(); it != end; ++it)
207     Операция — os << *it
209 Иначе
210   Операция — os << "<invalid token>"
212 Возвращает os
```

<a id="sym-1750399"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 235 · function

```
boost::spirit::lex::lexertl::position_token::position_token()
```

AST · строки 235–235

```
235 Инициализирует — : state_(boost::lexer::npos)
235 Пустое тело функции.
```

<a id="sym-1750400"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 238 · function

```
boost::spirit::lex::lexertl::position_token::position_token(int)
```

AST · строки 238–239

```
239 Инициализирует — : base_type(0), state_(boost::lexer::npos)
239 Пустое тело функции.
```

<a id="sym-1750401"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 241 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t state)
```

AST · строки 241–242

```
242 Инициализирует — : base_type(id, boost::lexer::npos), state_(state)
242 Пустое тело функции.
```

<a id="sym-1750402"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 244 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t state,token_value_type)
```

AST · строки 244–246

```
245 Инициализирует — : base_type(id, boost::lexer::npos, unused) , state_(state)
246 Пустое тело функции.
```

<a id="sym-1750403"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 248 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t state,Iterator const & first,Iterator const & last)
```

AST · строки 248–251

```
250 Инициализирует — : base_type(id, boost::lexer::npos, first, last) , state_(state)
251 Пустое тело функции.
```

<a id="sym-1750404"></a>

## boost::spirit::lex::lexertl::position_token::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 253 · function

```
std::size_t boost::spirit::lex::lexertl::position_token::state() const
```

AST · строки 253–253

```
253 Возвращает state_
```

<a id="sym-1750405"></a>

## boost::spirit::lex::lexertl::position_token::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 258 · function

```
position_token & boost::spirit::lex::lexertl::position_token::operator =(position_token const & rhs)
```

Границы Ctags с фрагментами · строки 258–266

```
260 Если (this != &rhs)
262   Вызывает this->base_type::operator=(static_cast<base_type const&>(rhs)
263   Записывает в state_ значение rhs.state_
265 Возвращает *this
```

<a id="sym-1750406"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 368 · function

```
boost::spirit::lex::lexertl::position_token::position_token()
```

AST · строки 368–368

```
368 Пустое тело функции.
```

<a id="sym-1750407"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 371 · function

```
boost::spirit::lex::lexertl::position_token::position_token(int)
```

AST · строки 371–372

```
372 Инициализирует — : base_type(0)
372 Пустое тело функции.
```

<a id="sym-1750408"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 374 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t state)
```

AST · строки 374–375

```
375 Инициализирует — : base_type(id, state)
375 Пустое тело функции.
```

<a id="sym-1750409"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 377 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t state,token_value_type const & v)
```

AST · строки 377–378

```
378 Инициализирует — : base_type(id, state, unused), value_(v)
378 Пустое тело функции.
```

<a id="sym-1750410"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 380 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t state,Iterator const & first,Iterator const & last)
```

AST · строки 380–382

```
382 Инициализирует — : base_type(id, state, first, last)
382 Пустое тело функции.
```

<a id="sym-1750411"></a>

## boost::spirit::lex::lexertl::position_token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 384 · function

```
token_value_type & boost::spirit::lex::lexertl::position_token::value()
```

Границы Ctags · строки 384–384

```
384 Возвращает value_
```

<a id="sym-1750412"></a>

## boost::spirit::lex::lexertl::position_token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 385 · function

```
token_value_type const & boost::spirit::lex::lexertl::position_token::value() const
```

Границы Ctags · строки 385–385

```
385 Возвращает value_
```

<a id="sym-1750413"></a>

## boost::spirit::lex::lexertl::position_token::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 387 · function

```
bool boost::spirit::lex::lexertl::position_token::has_value() const
```

AST · строки 387–387

```
387 Возвращает !!value_
```

<a id="sym-1750414"></a>

## boost::spirit::lex::lexertl::position_token::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 392 · function

```
position_token & boost::spirit::lex::lexertl::position_token::operator =(position_token const & rhs)
```

Границы Ctags с фрагментами · строки 392–401

```
394 Если (this != &rhs)
396   Вызывает this->base_type::operator=(static_cast<base_type const&>(rhs)
397   Если (this->is_valid())
398     Записывает в value_ значение rhs.value_
400 Возвращает *this
```

<a id="sym-1750415"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 424 · function

```
boost::spirit::lex::lexertl::position_token::position_token()
```

AST · строки 424–424

```
424 Пустое тело функции.
```

<a id="sym-1750416"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 427 · function

```
boost::spirit::lex::lexertl::position_token::position_token(int)
```

AST · строки 427–428

```
428 Инициализирует — : base_type(0)
428 Пустое тело функции.
```

<a id="sym-1750417"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 430 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t state)
```

AST · строки 430–431

```
431 Инициализирует — : base_type(id, state)
431 Пустое тело функции.
```

<a id="sym-1750418"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 433 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t state,token_value_type const & v)
```

AST · строки 433–434

```
434 Инициализирует — : base_type(id, state, unused), value_(v)
434 Пустое тело функции.
```

<a id="sym-1750419"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 436 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t state,Iterator const & first,Iterator const & last)
```

AST · строки 436–438

```
438 Инициализирует — : base_type(id, state, first, last)
438 Пустое тело функции.
```

<a id="sym-1750420"></a>

## boost::spirit::lex::lexertl::position_token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 440 · function

```
token_value_type & boost::spirit::lex::lexertl::position_token::value()
```

Границы Ctags · строки 440–440

```
440 Возвращает value_
```

<a id="sym-1750421"></a>

## boost::spirit::lex::lexertl::position_token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 441 · function

```
token_value_type const & boost::spirit::lex::lexertl::position_token::value() const
```

Границы Ctags · строки 441–441

```
441 Возвращает value_
```

<a id="sym-1750422"></a>

## boost::spirit::lex::lexertl::position_token::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 443 · function

```
bool boost::spirit::lex::lexertl::position_token::has_value() const
```

AST · строки 443–443

```
443 Возвращает value_
```

<a id="sym-1750423"></a>

## boost::spirit::lex::lexertl::position_token::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 448 · function

```
position_token & boost::spirit::lex::lexertl::position_token::operator =(position_token const & rhs)
```

Границы Ctags с фрагментами · строки 448–457

```
450 Если (this != &rhs)
452   Вызывает this->base_type::operator=(static_cast<base_type const&>(rhs)
453   Если (this->is_valid())
454     Записывает в value_ значение rhs.value_
456 Возвращает *this
```

<a id="sym-1750424"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 553 · function

```
boost::spirit::lex::lexertl::position_token::position_token()
```

AST · строки 553–553

```
553 Пустое тело функции.
```

<a id="sym-1750425"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 556 · function

```
boost::spirit::lex::lexertl::position_token::position_token(int)
```

AST · строки 556–557

```
557 Инициализирует — : base_type(0)
557 Пустое тело функции.
```

<a id="sym-1750426"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 559 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t state,token_value_type const & value)
```

AST · строки 559–560

```
560 Инициализирует — : base_type(id, state, value), value_(value)
560 Пустое тело функции.
```

<a id="sym-1750427"></a>

## boost::spirit::lex::lexertl::position_token::position_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 562 · function

```
boost::spirit::lex::lexertl::position_token::position_token(id_type id,std::size_t state,Iterator const & first,Iterator const & last)
```

AST · строки 562–566

```
564 Инициализирует — : base_type(id, state, first, last) , value_(iterpair_type(first, last))
566 Пустое тело функции.
```

<a id="sym-1750428"></a>

## boost::spirit::lex::lexertl::position_token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 568 · function

```
token_value_type & boost::spirit::lex::lexertl::position_token::value()
```

Границы Ctags · строки 568–568

```
568 Возвращает value_
```

<a id="sym-1750429"></a>

## boost::spirit::lex::lexertl::position_token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 569 · function

```
token_value_type const & boost::spirit::lex::lexertl::position_token::value() const
```

Границы Ctags · строки 569–569

```
569 Возвращает value_
```

<a id="sym-1750430"></a>

## boost::spirit::lex::lexertl::position_token::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 574 · function

```
position_token & boost::spirit::lex::lexertl::position_token::operator =(position_token const & rhs)
```

Границы Ctags с фрагментами · строки 574–583

```
576 Если (this != &rhs)
578   Вызывает this->base_type::operator=(static_cast<base_type const&>(rhs)
579   Если (this->is_valid())
580     Записывает в value_ значение rhs.value_
582 Возвращает *this
```

<a id="sym-1750431"></a>

## boost::spirit::lex::lexertl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 595 · function

```
bool boost::spirit::lex::lexertl::operator ==(position_token<Iterator,AttributeTypes,HasState,Idtype> const & lhs,position_token<Iterator,AttributeTypes,HasState,Idtype> const & rhs)
```

AST · строки 595–599

```
598 Возвращает lhs.id() == rhs.id()
```

<a id="sym-1750432"></a>

## boost::spirit::lex::lexertl::token_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 609 · function

```
bool boost::spirit::lex::lexertl::token_is_valid(position_token<Iterator,AttributeTypes,HasState,Idtype> const & t)
```

Возвращает результат t.is_valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–612

```
611 Возвращает t.is_valid()
```

<a id="sym-1750433"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 631 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(lex::lexertl::position_token<Iterator,AttributeTypes,HasState,Idtype> const & t,Attribute & attr)
```

AST · строки 631–690

```
642 Если (0 == t.value().which())
644   Операция — typedef iterator_range<Iterator> iterpair_type;
645   Объявляет — iterpair_type const& ip = t.matched();
651   Вызывает spirit::traits::assign_to(ip.begin(), ip.end(), attr)
681   Операция — typedef lex::lexertl::position_token< Iterator, AttributeTypes, HasState, Idtype> token_type;
683   Вызывает spirit::traits::assign_to( attr, const_cast<token_type&>(t).value())
686 Иначе
688   Вызывает spirit::traits::assign_to(get<Attribute>(t.value()), attr)
```

<a id="sym-1750434"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 764 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(lex::lexertl::position_token<Iterator,mpl::vector1<Attr>,HasState,Idtype> const & t,Attribute & attr)
```

Границы Ctags · строки 764–793

```
772 Если (!t.has_value())
774   Операция — typedef iterator_range<Iterator> iterpair_type;
775   Объявляет — iterpair_type const& ip = t.matched();
781   Вызывает spirit::traits::assign_to(ip.begin(), ip.end(), attr)
784   Операция — typedef lex::lexertl::position_token< Iterator, mpl::vector1<Attr>, HasState, Idtype> token_type;
786   Вызывает spirit::traits::assign_to( attr, const_cast<token_type&>(t).value())
789 Иначе
791   Вызывает spirit::traits::assign_to(t.value(), attr)
```

<a id="sym-1750435"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 811 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(lex::lexertl::position_token<Iterator,mpl::vector<Attr>,HasState,Idtype> const & t,Attribute & attr)
```

Границы Ctags · строки 811–840

```
819 Если (!t.has_value())
821   Операция — typedef iterator_range<Iterator> iterpair_type;
822   Объявляет — iterpair_type const& ip = t.matched();
828   Вызывает spirit::traits::assign_to(ip.begin(), ip.end(), attr)
831   Операция — typedef lex::lexertl::position_token< Iterator, mpl::vector<Attr>, HasState, Idtype> token_type;
833   Вызывает spirit::traits::assign_to( attr, const_cast<token_type&>(t).value())
836 Иначе
838   Вызывает spirit::traits::assign_to(t.value(), attr)
```

<a id="sym-1750436"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 861 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(lex::lexertl::position_token<Iterator,lex::omit,HasState,Idtype> const &,Attribute &)
```

AST · строки 861–865

```
863 Пустое тело функции.
```

<a id="sym-1750437"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 884 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(lex::lexertl::position_token<Iterator,AttributeTypes,HasState,Idtype> const & t,fusion::vector2<Idtype_,iterator_range<Iterator>> & attr)
```

AST · строки 884–896

```
890 Операция — typedef iterator_range<Iterator> iterpair_type;
891 Операция — typedef fusion::vector2<Idtype_, iterator_range<Iterator> > attribute_type;
894 Объявляет — iterpair_type const& ip = t.matched();
895 Записывает в attr значение attribute_type(t.id(), ip)
```

<a id="sym-1750438"></a>

## boost::spirit::traits::token_printer_debug::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/position_token.hpp, строка 920 · function

```
void boost::spirit::traits::token_printer_debug::print(Out & out,token_type const & val)
```

AST · строки 920–925

```
922 Операция — out << '['
923 Вызывает spirit::traits::print_token(out, val.value())
924 Операция — out << ']'
```

<a id="sym-1750439"></a>

## boost::spirit::lex::lexertl::detail::semantic_actions::add_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/semantic_action_data.hpp, строка 39 · function

```
void boost::spirit::lex::lexertl::detail::semantic_actions::add_action(std::size_t unique_id,std::size_t,F act)
```

AST · строки 39–45

```
41 Если (actions_.size() <= unique_id)
42   Вызывает actions_.resize(unique_id + 1)
44 Записывает в actions_[unique_id] значение act
```

<a id="sym-1750440"></a>

## boost::spirit::lex::lexertl::detail::semantic_actions::invoke_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/semantic_action_data.hpp, строка 48 · function

```
pass_flags boost::spirit::lex::lexertl::detail::semantic_actions::invoke_actions(std::size_t,std::size_t & id,std::size_t unique_id,Iterator & end,Data & data) const
```

AST с фрагментами · строки 48–61

```
53 Если (unique_id >= actions_.size() || !actions_[unique_id])
54   Возвращает pass_flags::pass_normal
58 Обновляет BOOST_SCOPED_ENUM(pass_flags) операцией match = с pass_flags::pass_normal
59 Вызывает actions_[unique_id](data.get_first(), end, match, id, data)
60 Возвращает match
```

<a id="sym-1750441"></a>

## boost::spirit::lex::lexertl::detail::semantic_actions::add_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/semantic_action_data.hpp, строка 79 · function

```
void boost::spirit::lex::lexertl::detail::semantic_actions::add_action(std::size_t unique_id,std::size_t state,F act)
```

AST · строки 79–89

```
81 Если (actions_.size() <= state)
82   Вызывает actions_.resize(state + 1)
84 Объявляет — std::vector<functor_wrapper_type>& actions (actions_[state]);
85 Если (actions.size() <= unique_id)
86   Вызывает actions.resize(unique_id + 1)
88 Записывает в actions[unique_id] значение act
```

<a id="sym-1750442"></a>

## boost::spirit::lex::lexertl::detail::semantic_actions::invoke_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/semantic_action_data.hpp, строка 92 · function

```
pass_flags boost::spirit::lex::lexertl::detail::semantic_actions::invoke_actions(std::size_t state,std::size_t & id,std::size_t unique_id,Iterator & end,Data & data) const
```

AST с фрагментами · строки 92–113

```
97 Если (state >= actions_.size())
98   Возвращает pass_flags::pass_normal
101 Объявляет — std::vector<functor_wrapper_type> const& actions = actions_[state];
102 Если (unique_id >= actions.size() || !actions[unique_id])
103   Возвращает pass_flags::pass_normal
106 Вызывает data.set_end(end)
110 Обновляет BOOST_SCOPED_ENUM(pass_flags) операцией match = с pass_flags::pass_normal
111 Вызывает actions[unique_id](data.get_first(), end, match, id, data)
112 Возвращает match
```

<a id="sym-1750443"></a>

## boost::spirit::lex::lexertl::detail::zstr_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 33 · function

```
bool boost::spirit::lex::lexertl::detail::zstr_compare(Char const * s1,Char const * s2)
```

AST · строки 33–39

```
35 Цикл — for (; *s1 || *s2; ++s1, ++s2)
36   Если (*s1 != *s2)
37     Возвращает false
38 Возвращает true
```

<a id="sym-1750444"></a>

## boost::spirit::lex::lexertl::detail::get_state_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 42 · function

```
std::size_t boost::spirit::lex::lexertl::detail::get_state_id(Char const * state,F f,std::size_t numstates)
```

AST · строки 42–51

```
45 Цикл — for (std::size_t i = 0; i < numstates; ++i)
47   Если (zstr_compare(f(i), state))
48     Возвращает i
50 Возвращает boost::lexer::npos
```

<a id="sym-1750445"></a>

## boost::spirit::lex::lexertl::detail::static_data::static_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 84 · function

```
boost::spirit::lex::lexertl::detail::static_data::static_data(IterData const & data,Iterator & first,Iterator const & last)
```

AST · строки 84–89

```
86 Инициализирует — : first_(first), last_(last) , next_token_(data.next_) , get_state_name_(data.get_state_name_) , bol_(data.bol_)
89 Пустое тело функции.
```

<a id="sym-1750446"></a>

## boost::spirit::lex::lexertl::detail::static_data::set_state_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 94 · function

```
void boost::spirit::lex::lexertl::detail::static_data::set_state_name(Char const *)
```

AST с фрагментами · строки 94–102

```
100 Вызывает BOOST_SPIRIT_ASSERT_FAIL(Char, tried_to_set_state_of_stateless_token, ())
```

<a id="sym-1750447"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_state_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 103 · function

```
char_type const * boost::spirit::lex::lexertl::detail::static_data::get_state_name() const
```

Возвращает результат get_state_name_ с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает get_state_name_(0)
```

<a id="sym-1750448"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_state_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 107 · function

```
std::size_t boost::spirit::lex::lexertl::detail::static_data::get_state_id(char_type const *) const
```

AST · строки 107–110

```
109 Возвращает 0
```

<a id="sym-1750449"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_eoi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 114 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::static_data::get_eoi() const
```

Границы Ctags · строки 114–114

```
114 Возвращает last_
```

<a id="sym-1750450"></a>

## boost::spirit::lex::lexertl::detail::static_data::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 126 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::static_data::less(Iterator const & it,int)
```

Границы Ctags · строки 126–135

```
131 Вызывает BOOST_ASSERT(false && "Are you using lexer semantic actions without using the " "actor_lexer base?")
134 Возвращает it
```

<a id="sym-1750451"></a>

## boost::spirit::lex::lexertl::detail::static_data::more

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 145 · function

```
void boost::spirit::lex::lexertl::detail::static_data::more()
```

Передаёт управление BOOST_ASSERT с аргументами false && "Are you using lexer semantic actions without using the " "actor_lexer base?". Сам вызов записан как отдельная инструкция.

AST · строки 145–153

```
150 Вызывает BOOST_ASSERT(false && "Are you using lexer semantic actions without using the " "actor_lexer base?")
```

<a id="sym-1750452"></a>

## boost::spirit::lex::lexertl::detail::static_data::adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 154 · function

```
bool boost::spirit::lex::lexertl::detail::static_data::adjust_start()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 154–154

```
154 Возвращает false
```

<a id="sym-1750453"></a>

## boost::spirit::lex::lexertl::detail::static_data::revert_adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 155 · function

```
void boost::spirit::lex::lexertl::detail::static_data::revert_adjust_start()
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1750454"></a>

## boost::spirit::lex::lexertl::detail::static_data::lookahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 164 · function

```
bool boost::spirit::lex::lexertl::detail::static_data::lookahead(std::size_t,std::size_t=std::size_t (~0))
```

AST · строки 164–173

```
169 Вызывает BOOST_ASSERT(false && "Are you using lexer semantic actions without using the " "actor_lexer base?")
172 Возвращает false
```

<a id="sym-1750455"></a>

## boost::spirit::lex::lexertl::detail::static_data::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 180 · function

```
std::size_t boost::spirit::lex::lexertl::detail::static_data::next(Iterator & end,std::size_t & unique_id,bool & prev_bol)
```

AST · строки 180–186

```
182 Записывает в prev_bol значение bol_
184 Объявляет — std::size_t state = 0;
185 Возвращает next_token_(state, bol_, end, last_, unique_id)
```

<a id="sym-1750456"></a>

## boost::spirit::lex::lexertl::detail::static_data::invoke_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 189 · function

```
pass_flags boost::spirit::lex::lexertl::detail::static_data::invoke_actions(std::size_t,std::size_t,std::size_t,Iterator const &)
```

AST · строки 189–193

```
192 Возвращает pass_flags::pass_normal
```

<a id="sym-1750457"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 195 · function

```
std::size_t boost::spirit::lex::lexertl::detail::static_data::get_state() const
```

AST · строки 195–195

```
195 Возвращает 0
```

<a id="sym-1750458"></a>

## boost::spirit::lex::lexertl::detail::static_data::set_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 196 · function

```
void boost::spirit::lex::lexertl::detail::static_data::set_state(std::size_t)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1750459"></a>

## boost::spirit::lex::lexertl::detail::static_data::set_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 198 · function

```
void boost::spirit::lex::lexertl::detail::static_data::set_end(Iterator const &)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-1750460"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 200 · function

```
Iterator & boost::spirit::lex::lexertl::detail::static_data::get_first()
```

Границы Ctags · строки 200–200

```
200 Возвращает first_
```

<a id="sym-1750461"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 201 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::static_data::get_first() const
```

Границы Ctags · строки 201–201

```
201 Возвращает first_
```

<a id="sym-1750462"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 202 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::static_data::get_last() const
```

Границы Ctags · строки 202–202

```
202 Возвращает last_
```

<a id="sym-1750463"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 204 · function

```
iterator_range<Iterator> boost::spirit::lex::lexertl::detail::static_data::get_value() const
```

AST · строки 204–207

```
206 Возвращает iterator_range<Iterator>(first_, last_)
```

<a id="sym-1750464"></a>

## boost::spirit::lex::lexertl::detail::static_data::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 208 · function

```
bool boost::spirit::lex::lexertl::detail::static_data::has_value() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–208

```
208 Возвращает false
```

<a id="sym-1750465"></a>

## boost::spirit::lex::lexertl::detail::static_data::reset_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 209 · function

```
void boost::spirit::lex::lexertl::detail::static_data::reset_value()
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-1750466"></a>

## boost::spirit::lex::lexertl::detail::static_data::reset_bol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 211 · function

```
void boost::spirit::lex::lexertl::detail::static_data::reset_bol(bool bol)
```

Выполняет присваивание bol_ из bol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–211

```
211 Записывает в bol_ значение bol
```

<a id="sym-1750467"></a>

## boost::spirit::lex::lexertl::detail::static_data::static_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 244 · function

```
boost::spirit::lex::lexertl::detail::static_data::static_data(IterData const & data,Iterator & first,Iterator const & last)
```

AST · строки 244–247

```
246 Инициализирует — : base_type(data, first, last), state_(0) , num_states_(data.num_states_)
247 Пустое тело функции.
```

<a id="sym-1750468"></a>

## boost::spirit::lex::lexertl::detail::static_data::set_state_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 251 · function

```
void boost::spirit::lex::lexertl::detail::static_data::set_state_name(char_type const * new_state)
```

AST · строки 251–263

```
253 Объявляет — std::size_t state_id = lexertl::detail::get_state_id(new_state , this->get_state_name_, num_states_);
259 Вызывает BOOST_ASSERT(state_id != boost::lexer::npos)
261 Если (state_id != boost::lexer::npos)
262   Записывает в state_ значение state_id
```

<a id="sym-1750469"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_state_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 264 · function

```
char_type const * boost::spirit::lex::lexertl::detail::static_data::get_state_name() const
```

Возвращает результат this->get_state_name_ с аргументами state_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает this->get_state_name_(state_)
```

<a id="sym-1750470"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_state_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 268 · function

```
std::size_t boost::spirit::lex::lexertl::detail::static_data::get_state_id(char_type const * state) const
```

Возвращает результат lexertl::detail::get_state_id с аргументами state , this->get_state_name_, num_states_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–272

```
270 Возвращает lexertl::detail::get_state_id(state , this->get_state_name_, num_states_)
```

<a id="sym-1750471"></a>

## boost::spirit::lex::lexertl::detail::static_data::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 279 · function

```
std::size_t boost::spirit::lex::lexertl::detail::static_data::next(Iterator & end,std::size_t & unique_id,bool & prev_bol)
```

AST · строки 279–284

```
281 Записывает в prev_bol значение this->bol_
282 Возвращает this->next_token_(state_, this->bol_, end, this->last_ , unique_id)
```

<a id="sym-1750472"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 286 · function

```
std::size_t & boost::spirit::lex::lexertl::detail::static_data::get_state()
```

Границы Ctags · строки 286–286

```
286 Возвращает state_
```

<a id="sym-1750473"></a>

## boost::spirit::lex::lexertl::detail::static_data::set_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 287 · function

```
void boost::spirit::lex::lexertl::detail::static_data::set_state(std::size_t state)
```

Выполняет присваивание state_ из state. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–287

```
287 Записывает в state_ значение state
```

<a id="sym-1750474"></a>

## boost::spirit::lex::lexertl::detail::static_data::static_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 322 · function

```
boost::spirit::lex::lexertl::detail::static_data::static_data(IterData const & data,Iterator & first,Iterator const & last)
```

AST · строки 322–329

```
324 Инициализирует — : base_type(data, first, last) , actions_(data.actions_), hold_() , value_(iterator_range<Iterator>(first, last)) , has_value_(false) , has_hold_(false)
329 Пустое тело функции.
```

<a id="sym-1750475"></a>

## boost::spirit::lex::lexertl::detail::static_data::invoke_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 332 · function

```
pass_flags boost::spirit::lex::lexertl::detail::static_data::invoke_actions(std::size_t state,std::size_t & id,std::size_t unique_id,Iterator & end)
```

Возвращает результат actions_.invoke_actions с аргументами state, id, unique_id, end, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–336

```
335 Возвращает actions_.invoke_actions(state, id, unique_id, end, *this)
```

<a id="sym-1750476"></a>

## boost::spirit::lex::lexertl::detail::static_data::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 345 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::static_data::less(Iterator & it,int n)
```

Границы Ctags · строки 345–350

```
347 Записывает в it значение this->get_first()
348 Вызывает std::advance(it, n)
349 Возвращает it
```

<a id="sym-1750477"></a>

## boost::spirit::lex::lexertl::detail::static_data::more

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 357 · function

```
void boost::spirit::lex::lexertl::detail::static_data::more()
```

AST · строки 357–361

```
359 Записывает в hold_ значение this->get_first()
360 Записывает в has_hold_ значение true
```

<a id="sym-1750478"></a>

## boost::spirit::lex::lexertl::detail::static_data::lookahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 367 · function

```
bool boost::spirit::lex::lexertl::detail::static_data::lookahead(std::size_t id,std::size_t state=std::size_t (~0))
```

AST · строки 367–378

```
369 Объявляет — Iterator end = end_;
370 Объявляет — std::size_t unique_id = boost::lexer::npos;
371 Объявляет — bool bol = this->bol_;
373 Если (std::size_t(~0) == state)
374   Записывает в state значение this->state_
376 Возвращает id == this->next_token_( state, bol, end, this->get_eoi(), unique_id)
```

<a id="sym-1750479"></a>

## boost::spirit::lex::lexertl::detail::static_data::adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 383 · function

```
bool boost::spirit::lex::lexertl::detail::static_data::adjust_start()
```

AST · строки 383–391

```
385 Если (!has_hold_)
386   Возвращает false
388 Вызывает std::swap(this->get_first(), hold_)
389 Записывает в has_hold_ значение false
390 Возвращает true
```

<a id="sym-1750480"></a>

## boost::spirit::lex::lexertl::detail::static_data::revert_adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 392 · function

```
void boost::spirit::lex::lexertl::detail::static_data::revert_adjust_start()
```

AST · строки 392–397

```
395 Вызывает std::swap(this->get_first(), hold_)
396 Записывает в has_hold_ значение true
```

<a id="sym-1750481"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 399 · function

```
TokenValue const & boost::spirit::lex::lexertl::detail::static_data::get_value() const
```

Границы Ctags · строки 399–406

```
401 Если (!has_value_)
402   Записывает в value_ значение iterator_range<Iterator>(this->get_first(), end_)
403   Записывает в has_value_ значение true
405 Возвращает value_
```

<a id="sym-1750482"></a>

## boost::spirit::lex::lexertl::detail::static_data::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 408 · function

```
void boost::spirit::lex::lexertl::detail::static_data::set_value(Value const & val)
```

AST · строки 408–412

```
410 Записывает в value_ значение val
411 Записывает в has_value_ значение true
```

<a id="sym-1750483"></a>

## boost::spirit::lex::lexertl::detail::static_data::set_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 413 · function

```
void boost::spirit::lex::lexertl::detail::static_data::set_end(Iterator const & it)
```

Выполняет присваивание end_ из it. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 413–416

```
415 Записывает в end_ значение it
```

<a id="sym-1750484"></a>

## boost::spirit::lex::lexertl::detail::static_data::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 417 · function

```
bool boost::spirit::lex::lexertl::detail::static_data::has_value() const
```

AST · строки 417–417

```
417 Возвращает has_value_
```

<a id="sym-1750485"></a>

## boost::spirit::lex::lexertl::detail::static_data::reset_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 418 · function

```
void boost::spirit::lex::lexertl::detail::static_data::reset_value()
```

Выполняет присваивание has_value_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 418–418

```
418 Записывает в has_value_ значение false
```

<a id="sym-1750486"></a>

## boost::spirit::lex::lexertl::detail::static_data::static_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 458 · function

```
boost::spirit::lex::lexertl::detail::static_data::static_data(IterData const & data_,Iterator & first,Iterator const & last)
```

AST · строки 458–465

```
459 Инициализирует — : base_type(data_, first, last) , actions_(data_.actions_), hold_() , has_value_(false), has_hold_(false)
463 Вызывает spirit::traits::assign_to(first, last, value_)
464 Записывает в has_value_ значение true
```

<a id="sym-1750487"></a>

## boost::spirit::lex::lexertl::detail::static_data::invoke_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 468 · function

```
pass_flags boost::spirit::lex::lexertl::detail::static_data::invoke_actions(std::size_t state,std::size_t & id,std::size_t unique_id,Iterator & end)
```

Возвращает результат actions_.invoke_actions с аргументами state, id, unique_id, end, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–472

```
471 Возвращает actions_.invoke_actions(state, id, unique_id, end, *this)
```

<a id="sym-1750488"></a>

## boost::spirit::lex::lexertl::detail::static_data::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 481 · function

```
Iterator const & boost::spirit::lex::lexertl::detail::static_data::less(Iterator & it,int n)
```

Границы Ctags · строки 481–486

```
483 Записывает в it значение this->get_first()
484 Вызывает std::advance(it, n)
485 Возвращает it
```

<a id="sym-1750489"></a>

## boost::spirit::lex::lexertl::detail::static_data::more

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 493 · function

```
void boost::spirit::lex::lexertl::detail::static_data::more()
```

AST · строки 493–497

```
495 Записывает в hold_ значение this->get_first()
496 Записывает в has_hold_ значение true
```

<a id="sym-1750490"></a>

## boost::spirit::lex::lexertl::detail::static_data::lookahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 503 · function

```
bool boost::spirit::lex::lexertl::detail::static_data::lookahead(std::size_t id,std::size_t state=std::size_t (~0))
```

AST · строки 503–514

```
505 Объявляет — Iterator end = end_;
506 Объявляет — std::size_t unique_id = boost::lexer::npos;
507 Объявляет — bool bol = this->bol_;
509 Если (std::size_t(~0) == state)
510   Записывает в state значение this->state_
512 Возвращает id == this->next_token_( state, bol, end, this->get_eoi(), unique_id)
```

<a id="sym-1750491"></a>

## boost::spirit::lex::lexertl::detail::static_data::adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 519 · function

```
bool boost::spirit::lex::lexertl::detail::static_data::adjust_start()
```

AST · строки 519–527

```
521 Если (!has_hold_)
522   Возвращает false
524 Вызывает std::swap(this->get_first(), hold_)
525 Записывает в has_hold_ значение false
526 Возвращает true
```

<a id="sym-1750492"></a>

## boost::spirit::lex::lexertl::detail::static_data::revert_adjust_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 528 · function

```
void boost::spirit::lex::lexertl::detail::static_data::revert_adjust_start()
```

AST · строки 528–533

```
531 Вызывает std::swap(this->get_first(), hold_)
532 Записывает в has_hold_ значение true
```

<a id="sym-1750493"></a>

## boost::spirit::lex::lexertl::detail::static_data::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 535 · function

```
TokenValue const & boost::spirit::lex::lexertl::detail::static_data::get_value() const
```

Границы Ctags · строки 535–542

```
537 Если (!has_value_)
538   Вызывает spirit::traits::assign_to(this->get_first(), end_, value_)
539   Записывает в has_value_ значение true
541 Возвращает value_
```

<a id="sym-1750494"></a>

## boost::spirit::lex::lexertl::detail::static_data::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 544 · function

```
void boost::spirit::lex::lexertl::detail::static_data::set_value(Value const & val)
```

AST · строки 544–548

```
546 Записывает в value_ значение val
547 Записывает в has_value_ значение true
```

<a id="sym-1750495"></a>

## boost::spirit::lex::lexertl::detail::static_data::set_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 549 · function

```
void boost::spirit::lex::lexertl::detail::static_data::set_end(Iterator const & it)
```

Выполняет присваивание end_ из it. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 549–552

```
551 Записывает в end_ значение it
```

<a id="sym-1750496"></a>

## boost::spirit::lex::lexertl::detail::static_data::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 553 · function

```
bool boost::spirit::lex::lexertl::detail::static_data::has_value() const
```

AST · строки 553–553

```
553 Возвращает has_value_
```

<a id="sym-1750497"></a>

## boost::spirit::lex::lexertl::detail::static_data::reset_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_functor_data.hpp, строка 554 · function

```
void boost::spirit::lex::lexertl::detail::static_data::reset_value()
```

Выполняет присваивание has_value_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 554–554

```
554 Записывает в has_value_ значение false
```

<a id="sym-1750498"></a>

## boost::spirit::lex::lexertl::static_lexer::dummy::true_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 116 · function

```
void boost::spirit::lex::lexertl::static_lexer::dummy::true_()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1750499"></a>

## boost::spirit::lex::lexertl::static_lexer::operator safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 121 · function

```
boost::spirit::lex::lexertl::static_lexer::operator safe_bool() const
```

Применяет унарный оператор & к dummy::true_ и возвращает результат.

Границы Ctags · строки 121–121

```
121 Возвращает &dummy::true_
```

<a id="sym-1750500"></a>

## boost::spirit::lex::lexertl::static_lexer::iterator_data_type::iterator_data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 144 · function

```
boost::spirit::lex::lexertl::static_lexer::iterator_data_type::iterator_data_type(next_token_functor next,semantic_actions_type const & actions,get_state_name_type get_state_name,std::size_t num_states,bool bol)
```

AST · строки 144–150

```
148 Инициализирует — : next_(next), actions_(actions), get_state_name_(get_state_name) , num_states_(num_states), bol_(bol)
150 Пустое тело функции.
```

<a id="sym-1750501"></a>

## boost::spirit::lex::lexertl::static_lexer::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 177 · function

```
iterator_type boost::spirit::lex::lexertl::static_lexer::begin(Iterator_ & first,Iterator_ const & last,char_type const * initial_state=0) const
```

AST · строки 177–186

```
180 Объявляет — iterator_data_type iterator_data( &tables_type::template next<Iterator_>, actions_ , &tables_type::state_name, tables_type::state_count() , tables_type::supports_bol );
185 Возвращает iterator_type(iterator_data, first, last, initial_state)
```

<a id="sym-1750502"></a>

## boost::spirit::lex::lexertl::static_lexer::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 190 · function

```
iterator_type boost::spirit::lex::lexertl::static_lexer::end() const
```

Возвращает результат iterator_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает iterator_type()
```

<a id="sym-1750503"></a>

## boost::spirit::lex::lexertl::static_lexer::static_lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 197 · function

```
boost::spirit::lex::lexertl::static_lexer::static_lexer(unsigned int)
```

AST · строки 197–197

```
197 Инициализирует — : unique_id_(0)
197 Пустое тело функции.
```

<a id="sym-1750504"></a>

## boost::spirit::lex::lexertl::static_lexer::add_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 201 · function

```
std::size_t boost::spirit::lex::lexertl::static_lexer::add_token(char_type const *,char_type,std::size_t,char_type const *)
```

AST · строки 201–205

```
204 Возвращает unique_id_++
```

<a id="sym-1750505"></a>

## boost::spirit::lex::lexertl::static_lexer::add_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 206 · function

```
std::size_t boost::spirit::lex::lexertl::static_lexer::add_token(char_type const *,string_type const &,std::size_t,char_type const *)
```

AST · строки 206–210

```
209 Возвращает unique_id_++
```

<a id="sym-1750506"></a>

## boost::spirit::lex::lexertl::static_lexer::add_pattern

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 213 · function

```
void boost::spirit::lex::lexertl::static_lexer::add_pattern(char_type const *,string_type const &,string_type const &)
```

AST · строки 213–214

```
214 Пустое тело функции.
```

<a id="sym-1750507"></a>

## boost::spirit::lex::lexertl::static_lexer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 216 · function

```
void boost::spirit::lex::lexertl::static_lexer::clear(char_type const *)
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1750508"></a>

## boost::spirit::lex::lexertl::static_lexer::add_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 218 · function

```
std::size_t boost::spirit::lex::lexertl::static_lexer::add_state(char_type const * state)
```

AST · строки 218–222

```
220 Возвращает detail::get_state_id(state, &tables_type::state_name , tables_type::state_count())
```

<a id="sym-1750509"></a>

## boost::spirit::lex::lexertl::static_lexer::initial_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 223 · function

```
string_type boost::spirit::lex::lexertl::static_lexer::initial_state() const
```

Возвращает результат tables_type::state_name с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает tables_type::state_name(0)
```

<a id="sym-1750510"></a>

## boost::spirit::lex::lexertl::static_lexer::add_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 230 · function

```
void boost::spirit::lex::lexertl::static_lexer::add_action(id_type unique_id,std::size_t state,F act)
```

AST · строки 230–234

```
232 Операция — typedef typename Functor::wrap_action_type wrapper_type;
233 Вызывает actions_.add_action(unique_id, state, wrapper_type::call(act))
```

<a id="sym-1750511"></a>

## boost::spirit::lex::lexertl::static_lexer::init_dfa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 236 · function

```
bool boost::spirit::lex::lexertl::static_lexer::init_dfa(bool=false) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 236–236

```
236 Возвращает true
```

<a id="sym-1750512"></a>

## boost::spirit::lex::lexertl::static_actor_lexer::static_actor_lexer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/static_lexer.hpp, строка 275 · function

```
boost::spirit::lex::lexertl::static_actor_lexer::static_actor_lexer(unsigned int flags)
```

AST · строки 275–277

```
276 Инициализирует — : static_lexer<Token, LexerTables, Iterator, Functor>(flags)
277 Пустое тело функции.
```

<a id="sym-1750513"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 133 · function

```
boost::spirit::lex::lexertl::token::token()
```

AST · строки 133–133

```
133 Инициализирует — : id_(boost::lexer::npos)
133 Пустое тело функции.
```

<a id="sym-1750514"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 136 · function

```
boost::spirit::lex::lexertl::token::token(int)
```

AST · строки 136–136

```
136 Инициализирует — : id_(0)
136 Пустое тело функции.
```

<a id="sym-1750515"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 138 · function

```
boost::spirit::lex::lexertl::token::token(id_type id,std::size_t)
```

AST · строки 138–138

```
138 Инициализирует — : id_(id)
138 Пустое тело функции.
```

<a id="sym-1750516"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 140 · function

```
boost::spirit::lex::lexertl::token::token(id_type id,std::size_t,token_value_type)
```

AST · строки 140–141

```
141 Инициализирует — : id_(id)
141 Пустое тело функции.
```

<a id="sym-1750517"></a>

## boost::spirit::lex::lexertl::token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 143 · function

```
token_value_type & boost::spirit::lex::lexertl::token::value()
```

Границы Ctags · строки 143–143

```
143 Объявляет — static token_value_type u;
143 Возвращает u
```

<a id="sym-1750518"></a>

## boost::spirit::lex::lexertl::token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 144 · function

```
token_value_type const & boost::spirit::lex::lexertl::token::value() const
```

Границы Ctags · строки 144–144

```
144 Возвращает unused
```

<a id="sym-1750519"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 147 · function

```
boost::spirit::lex::lexertl::token::token(id_type id,std::size_t,Iterator const & first,Iterator const & last)
```

AST · строки 147–150

```
149 Инициализирует — : matched_(first, last) , id_(id)
150 Пустое тело функции.
```

<a id="sym-1750520"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 152 · function

```
boost::spirit::lex::lexertl::token::token(id_type id,std::size_t,Iterator const &,Iterator const &)
```

AST · строки 152–153

```
153 Инициализирует — : id_(id)
153 Пустое тело функции.
```

<a id="sym-1750521"></a>

## boost::spirit::lex::lexertl::token::operator id_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 159 · function

```
boost::spirit::lex::lexertl::token::operator id_type() const
```

Границы Ctags · строки 159–159

```
159 Возвращает id_type(uid_type(id_))
```

<a id="sym-1750522"></a>

## boost::spirit::lex::lexertl::token::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 162 · function

```
id_type boost::spirit::lex::lexertl::token::id() const
```

AST · строки 162–162

```
162 Возвращает id_type(uid_type(id_))
```

<a id="sym-1750523"></a>

## boost::spirit::lex::lexertl::token::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 163 · function

```
void boost::spirit::lex::lexertl::token::id(id_type newid)
```

AST · строки 163–163

```
163 Записывает в id_ значение uid_type(newid)
```

<a id="sym-1750524"></a>

## boost::spirit::lex::lexertl::token::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 165 · function

```
std::size_t boost::spirit::lex::lexertl::token::state() const
```

AST · строки 165–165

```
165 Возвращает 0
```

<a id="sym-1750525"></a>

## boost::spirit::lex::lexertl::token::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 167 · function

```
bool boost::spirit::lex::lexertl::token::is_valid() const
```

AST · строки 167–170

```
169 Возвращает 0 != id_ && boost::lexer::npos != id_
```

<a id="sym-1750526"></a>

## boost::spirit::lex::lexertl::token::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 176 · function

```
token & boost::spirit::lex::lexertl::token::operator =(token const & rhs)
```

Границы Ctags · строки 176–185

```
178 Если (this != &rhs)
180   Записывает в id_ значение rhs.id_
181   Если (is_valid())
182     Записывает в matched_ значение rhs.matched_
184 Возвращает *this
```

<a id="sym-1750527"></a>

## boost::spirit::lex::lexertl::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 198 · function

```
std::basic_ostream<Char,Traits> & boost::spirit::lex::lexertl::operator <<(std::basic_ostream<Char,Traits> & os,token<Iterator,AttributeTypes,HasState,Idtype> const & t)
```

AST · строки 198–210

```
201 Если (t.is_valid())
202   Объявляет — Iterator end = t.matched_.second;
203   Цикл — for (Iterator it = t.matched_.first; it != end; ++it)
204     Операция — os << *it
206 Иначе
207   Операция — os << "<invalid token>"
209 Возвращает os
```

<a id="sym-1750528"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 231 · function

```
boost::spirit::lex::lexertl::token::token()
```

AST · строки 231–231

```
231 Инициализирует — : state_(boost::lexer::npos)
231 Пустое тело функции.
```

<a id="sym-1750529"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 234 · function

```
boost::spirit::lex::lexertl::token::token(int)
```

AST · строки 234–234

```
234 Инициализирует — : base_type(0), state_(boost::lexer::npos)
234 Пустое тело функции.
```

<a id="sym-1750530"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 236 · function

```
boost::spirit::lex::lexertl::token::token(id_type id,std::size_t state)
```

AST · строки 236–237

```
237 Инициализирует — : base_type(id, boost::lexer::npos), state_(state)
237 Пустое тело функции.
```

<a id="sym-1750531"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 239 · function

```
boost::spirit::lex::lexertl::token::token(id_type id,std::size_t state,token_value_type)
```

AST · строки 239–241

```
240 Инициализирует — : base_type(id, boost::lexer::npos, unused) , state_(state)
241 Пустое тело функции.
```

<a id="sym-1750532"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 243 · function

```
boost::spirit::lex::lexertl::token::token(id_type id,std::size_t state,Iterator const & first,Iterator const & last)
```

AST · строки 243–246

```
245 Инициализирует — : base_type(id, boost::lexer::npos, first, last) , state_(state)
246 Пустое тело функции.
```

<a id="sym-1750533"></a>

## boost::spirit::lex::lexertl::token::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 248 · function

```
std::size_t boost::spirit::lex::lexertl::token::state() const
```

AST · строки 248–248

```
248 Возвращает state_
```

<a id="sym-1750534"></a>

## boost::spirit::lex::lexertl::token::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 253 · function

```
token & boost::spirit::lex::lexertl::token::operator =(token const & rhs)
```

Границы Ctags с фрагментами · строки 253–261

```
255 Если (this != &rhs)
257   Вызывает this->base_type::operator=(static_cast<base_type const&>(rhs)
258   Записывает в state_ значение rhs.state_
260 Возвращает *this
```

<a id="sym-1750535"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 355 · function

```
boost::spirit::lex::lexertl::token::token()
```

AST · строки 355–355

```
355 Инициализирует — : value_(iterpair_type(iterator_type(), iterator_type()))
355 Пустое тело функции.
```

<a id="sym-1750536"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 358 · function

```
boost::spirit::lex::lexertl::token::token(int)
```

AST · строки 358–360

```
359 Инициализирует — : base_type(0) , value_(iterpair_type(iterator_type(), iterator_type()))
360 Пустое тело функции.
```

<a id="sym-1750537"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 362 · function

```
boost::spirit::lex::lexertl::token::token(id_type id,std::size_t state,token_value_type const & value)
```

AST · строки 362–364

```
363 Инициализирует — : base_type(id, state, value) , value_(value)
364 Пустое тело функции.
```

<a id="sym-1750538"></a>

## boost::spirit::lex::lexertl::token::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 366 · function

```
boost::spirit::lex::lexertl::token::token(id_type id,std::size_t state,Iterator const & first,Iterator const & last)
```

AST · строки 366–369

```
368 Инициализирует — : base_type(id, state, first, last) , value_(iterpair_type(first, last))
369 Пустое тело функции.
```

<a id="sym-1750539"></a>

## boost::spirit::lex::lexertl::token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 371 · function

```
token_value_type & boost::spirit::lex::lexertl::token::value()
```

Границы Ctags · строки 371–371

```
371 Возвращает value_
```

<a id="sym-1750540"></a>

## boost::spirit::lex::lexertl::token::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 372 · function

```
token_value_type const & boost::spirit::lex::lexertl::token::value() const
```

Границы Ctags · строки 372–372

```
372 Возвращает value_
```

<a id="sym-1750541"></a>

## boost::spirit::lex::lexertl::token::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 377 · function

```
token & boost::spirit::lex::lexertl::token::operator =(token const & rhs)
```

Границы Ctags с фрагментами · строки 377–386

```
379 Если (this != &rhs)
381   Вызывает this->base_type::operator=(static_cast<base_type const&>(rhs)
382   Если (this->is_valid())
383     Записывает в value_ значение rhs.value_
385 Возвращает *this
```

<a id="sym-1750542"></a>

## boost::spirit::lex::lexertl::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 398 · function

```
bool boost::spirit::lex::lexertl::operator ==(token<Iterator,AttributeTypes,HasState,Idtype> const & lhs,token<Iterator,AttributeTypes,HasState,Idtype> const & rhs)
```

AST · строки 398–402

```
401 Возвращает lhs.id() == rhs.id()
```

<a id="sym-1750543"></a>

## boost::spirit::lex::lexertl::token_is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 412 · function

```
bool boost::spirit::lex::lexertl::token_is_valid(token<Iterator,AttributeTypes,HasState,Idtype> const & t)
```

Возвращает результат t.is_valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает t.is_valid()
```

<a id="sym-1750544"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 434 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(lex::lexertl::token<Iterator,AttributeTypes,HasState,Idtype> const & t,Attribute & attr)
```

AST · строки 434–492

```
444 Если (0 == t.value().which())
446   Операция — typedef iterator_range<Iterator> iterpair_type;
447   Объявляет — iterpair_type const& ip = boost::get<iterpair_type>(t.value());
453   Вызывает spirit::traits::assign_to(ip.begin(), ip.end(), attr)
483   Операция — typedef lex::lexertl::token< Iterator, AttributeTypes, HasState, Idtype> token_type;
485   Вызывает spirit::traits::assign_to( attr, const_cast<token_type&>(t).value())
488 Иначе
490   Вызывает spirit::traits::assign_to(boost::get<Attribute>(t.value()), attr)
```

<a id="sym-1750545"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 516 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(iterator_range<Iterator> const & val,iterator_range<Iterator> & attr)
```

Выполняет присваивание attr из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 516–519

```
518 Записывает в attr значение val
```

<a id="sym-1750546"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 583 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(lex::lexertl::token<Iterator,lex::omit,HasState,Idtype> const &,Attribute &)
```

AST · строки 583–587

```
585 Пустое тело функции.
```

<a id="sym-1750547"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 606 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(lex::lexertl::token<Iterator,AttributeTypes,HasState,Idtype> const & t,fusion::vector2<Idtype_,iterator_range<Iterator>> & attr)
```

AST · строки 606–618

```
612 Операция — typedef iterator_range<Iterator> iterpair_type;
613 Операция — typedef fusion::vector2<Idtype_, iterator_range<Iterator> > attribute_type;
616 Объявляет — iterpair_type const& ip = boost::get<iterpair_type>(t.value());
617 Записывает в attr значение attribute_type(t.id(), ip)
```

<a id="sym-1750548"></a>

## boost::spirit::traits::token_printer_debug::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/token.hpp, строка 642 · function

```
void boost::spirit::traits::token_printer_debug::print(Out & out,token_type const & val)
```

AST · строки 642–647

```
644 Операция — out << '['
645 Вызывает spirit::traits::print_token(out, val.value())
646 Операция — out << ']'
```

<a id="sym-1750549"></a>

## boost::spirit::lex::lexertl::detail::wrap_action::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/wrap_action.hpp, строка 33 · function

```
FunctionType boost::spirit::lex::lexertl::detail::wrap_action::call(F const & f)
```

AST · строки 33–36

```
35 Возвращает f
```

<a id="sym-1750550"></a>

## boost::spirit::lex::lexertl::detail::wrap_action::arg4_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/wrap_action.hpp, строка 40 · function

```
void boost::spirit::lex::lexertl::detail::wrap_action::arg4_action(F * f,Iterator & start,Iterator & end,BOOST_SCOPED_ENUM (pass_flags)& pass,IdType & id,Context const &)
```

Передаёт управление f с аргументами start, end, pass, id. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 40–45

```
44 Вызывает f(start, end, pass, id)
```

<a id="sym-1750551"></a>

## boost::spirit::lex::lexertl::detail::wrap_action::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/wrap_action.hpp, строка 48 · function

```
FunctionType boost::spirit::lex::lexertl::detail::wrap_action::call(void (* f)(A0,A1,A2,A3))
```

AST · строки 48–60

```
50 Объявляет — void (*pf)(void(*)(A0, A1, A2, A3) , Iterator&, Iterator&, BOOST_SCOPED_ENUM(pass_flags)& , IdType&, Context const&) = &wrap_action::arg4_action;
54 Объявляет — using phoenix::arg_names::_1;
55 Объявляет — using phoenix::arg_names::_2;
56 Объявляет — using phoenix::arg_names::_3;
57 Объявляет — using phoenix::arg_names::_4;
58 Объявляет — using phoenix::arg_names::_5;
59 Возвращает phoenix::bind(pf, f, _1, _2, _3, _4, _5)
```

<a id="sym-1750552"></a>

## boost::spirit::lex::lexertl::detail::wrap_action::arg3_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/wrap_action.hpp, строка 64 · function

```
void boost::spirit::lex::lexertl::detail::wrap_action::arg3_action(F * f,Iterator & start,Iterator & end,BOOST_SCOPED_ENUM (pass_flags)& pass,IdType,Context const &)
```

Передаёт управление f с аргументами start, end, pass. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 64–69

```
68 Вызывает f(start, end, pass)
```

<a id="sym-1750553"></a>

## boost::spirit::lex::lexertl::detail::wrap_action::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/wrap_action.hpp, строка 72 · function

```
FunctionType boost::spirit::lex::lexertl::detail::wrap_action::call(void (* f)(A0,A1,A2))
```

AST · строки 72–84

```
74 Объявляет — void (*pf)(void(*)(A0, A1, A2), Iterator&, Iterator& , BOOST_SCOPED_ENUM(pass_flags)&, IdType , Context const&) = &wrap_action::arg3_action;
78 Объявляет — using phoenix::arg_names::_1;
79 Объявляет — using phoenix::arg_names::_2;
80 Объявляет — using phoenix::arg_names::_3;
81 Объявляет — using phoenix::arg_names::_4;
82 Объявляет — using phoenix::arg_names::_5;
83 Возвращает phoenix::bind(pf, f, _1, _2, _3, _4, _5)
```

<a id="sym-1750554"></a>

## boost::spirit::lex::lexertl::detail::wrap_action::arg2_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/wrap_action.hpp, строка 88 · function

```
void boost::spirit::lex::lexertl::detail::wrap_action::arg2_action(F * f,Iterator & start,Iterator & end,BOOST_SCOPED_ENUM (pass_flags)&,IdType,Context const &)
```

AST · строки 88–92

```
91 Вызывает f (start, end)
```

<a id="sym-1750555"></a>

## boost::spirit::lex::lexertl::detail::wrap_action::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/wrap_action.hpp, строка 95 · function

```
FunctionType boost::spirit::lex::lexertl::detail::wrap_action::call(void (* f)(A0,A1))
```

AST · строки 95–107

```
97 Объявляет — void (*pf)(void(*)(A0, A1), Iterator&, Iterator& , BOOST_SCOPED_ENUM(pass_flags)& , IdType, Context const&) = &wrap_action::arg2_action;
101 Объявляет — using phoenix::arg_names::_1;
102 Объявляет — using phoenix::arg_names::_2;
103 Объявляет — using phoenix::arg_names::_3;
104 Объявляет — using phoenix::arg_names::_4;
105 Объявляет — using phoenix::arg_names::_5;
106 Возвращает phoenix::bind(pf, f, _1, _2, _3, _4, _5)
```

<a id="sym-1750556"></a>

## boost::spirit::lex::lexertl::detail::wrap_action::arg0_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/wrap_action.hpp, строка 115 · function

```
void boost::spirit::lex::lexertl::detail::wrap_action::arg0_action(F * f,Iterator &,Iterator &,BOOST_SCOPED_ENUM (pass_flags)&,IdType,Context const &)
```

Передаёт управление f без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–119

```
118 Вызывает f()
```

<a id="sym-1750557"></a>

## boost::spirit::lex::lexertl::detail::wrap_action::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/wrap_action.hpp, строка 121 · function

```
FunctionType boost::spirit::lex::lexertl::detail::wrap_action::call(void (* f)())
```

AST · строки 121–133

```
123 Объявляет — void (*pf)(void(*)(), Iterator&, Iterator& , BOOST_SCOPED_ENUM(pass_flags)& , IdType, Context const&) = &arg0_action;
127 Объявляет — using phoenix::arg_names::_1;
128 Объявляет — using phoenix::arg_names::_2;
129 Объявляет — using phoenix::arg_names::_3;
130 Объявляет — using phoenix::arg_names::_4;
131 Объявляет — using phoenix::arg_names::_5;
132 Возвращает phoenix::bind(pf, f, _1, _2, _3, _4, _5)
```

<a id="sym-1750558"></a>

## boost::spirit::lex::lexertl::detail::wrap_action::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/lexertl/wrap_action.hpp, строка 143 · function

```
F const & boost::spirit::lex::lexertl::detail::wrap_action::call(F const & f)
```

Границы Ctags · строки 143–146

```
145 Возвращает f
```

<a id="sym-1750559"></a>

## boost::spirit::lex::BOOST_SCOPED_ENUM_START

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/pass_flags.hpp, строка 18 · function

```
boost::spirit::lex::BOOST_SCOPED_ENUM_START(pass_flags)
```

Текст тела в диапазоне Ctags · строки 18–23

```
20 Строка реализации — pass_fail = 0,        // make the current match fail in retrospective
21 Строка реализации — pass_normal = 1,      // continue normal token matching, that's the default
22 Строка реализации — pass_ignore = 2       // ignore the current token and start matching the next
```

<a id="sym-1750560"></a>

## boost::spirit::lex::sequence::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/sequence.hpp, строка 41 · function

```
boost::spirit::lex::sequence::sequence(Elements const & elements)
```

AST · строки 41–42

```
42 Инициализирует — : elements(elements)
42 Пустое тело функции.
```

<a id="sym-1750561"></a>

## boost::spirit::lex::sequence::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/sequence.hpp, строка 45 · function

```
void boost::spirit::lex::sequence::collect(LexerDef & lexdef,String const & state,String const & targetstate) const
```

AST · строки 45–52

```
48 Операция — typedef detail::sequence_collect_function<LexerDef, String> collect_function_type;
50 Объявляет — collect_function_type f (lexdef, state, targetstate);
51 Вызывает fusion::any(elements, f)
```

<a id="sym-1750562"></a>

## boost::spirit::lex::sequence::add_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/sequence.hpp, строка 55 · function

```
void boost::spirit::lex::sequence::add_actions(LexerDef & lexdef) const
```

AST · строки 55–59

```
57 Объявляет — detail::sequence_add_actions_function<LexerDef> f (lexdef);
58 Вызывает fusion::any(elements, f)
```

<a id="sym-1750563"></a>

## boost::spirit::lex::string_token_def::string_token_def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/string_token_def.hpp, строка 78 · function

```
boost::spirit::lex::string_token_def::string_token_def(typename add_reference<String>::type str,IdType const & id)
```

AST · строки 78–81

```
79 Инициализирует — : str_(str), id_(id), unique_id_(std::size_t(~0)) , token_state_(std::size_t(~0))
81 Пустое тело функции.
```

<a id="sym-1750564"></a>

## boost::spirit::lex::string_token_def::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/string_token_def.hpp, строка 84 · function

```
void boost::spirit::lex::string_token_def::collect(LexerDef & lexdef,String_ const & state,String_ const & targetstate) const
```

AST · строки 84–108

```
87 Объявляет — std::size_t state_id = lexdef.add_state(state.c_str());
94 Вызывает BOOST_ASSERT( (std::size_t(~0) == token_state_ || state_id == token_state_) && "Can't use single string_token_def with more than one lexer state")
98 Объявляет — char_type const* target = targetstate.empty() ? 0 : targetstate.c_str();
99 Если (target)
100   Вызывает lexdef.add_state(target)
102 Записывает в token_state_ значение state_id
104 Если (IdType(~0) == id_)
105   Записывает в id_ значение IdType(lexdef.get_next_id())
107 Записывает в unique_id_ значение lexdef.add_token (state.c_str(), str_, id_, target)
```

<a id="sym-1750565"></a>

## boost::spirit::lex::string_token_def::add_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/string_token_def.hpp, строка 111 · function

```
void boost::spirit::lex::string_token_def::add_actions(LexerDef &) const
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1750566"></a>

## boost::spirit::lex::string_token_def::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/string_token_def.hpp, строка 113 · function

```
std::size_t boost::spirit::lex::string_token_def::id() const
```

AST · строки 113–113

```
113 Возвращает id_
```

<a id="sym-1750567"></a>

## boost::spirit::lex::string_token_def::unique_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/string_token_def.hpp, строка 114 · function

```
std::size_t boost::spirit::lex::string_token_def::unique_id() const
```

AST · строки 114–114

```
114 Возвращает unique_id_
```

<a id="sym-1750568"></a>

## boost::spirit::lex::string_token_def::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/string_token_def.hpp, строка 115 · function

```
std::size_t boost::spirit::lex::string_token_def::state() const
```

AST · строки 115–115

```
115 Возвращает token_state_
```

<a id="sym-1750569"></a>

## boost::spirit::lex::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/string_token_def.hpp, строка 133 · function

```
result_type boost::spirit::lex::make_primitive::operator ()(typename add_reference<const_string>::type str,unused_type) const
```

AST · строки 133–137

```
136 Возвращает result_type(str, std::size_t(~0))
```

<a id="sym-1750570"></a>

## boost::spirit::lex::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/string_token_def.hpp, строка 152 · function

```
result_type boost::spirit::lex::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 152–155

```
154 Возвращает result_type(fusion::at_c<0>(term.args), std::size_t(~0))
```

<a id="sym-1750571"></a>

## boost::spirit::lex::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/string_token_def.hpp, строка 169 · function

```
result_type boost::spirit::lex::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 169–173

```
171 Возвращает result_type( fusion::at_c<0>(term.args), fusion::at_c<1>(term.args))
```

<a id="sym-1750572"></a>

## boost::spirit::lex::less_type::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/support_functions.hpp, строка 61 · function

```
result<Env>::type boost::spirit::lex::less_type::eval(Env const & env) const
```

AST · строки 61–65

```
63 Объявляет — typename result<Env>::type it;
64 Возвращает fusion::at_c<4>(env.args()).less(it, actor_())
```

<a id="sym-1750573"></a>

## boost::spirit::lex::less_type::less_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/support_functions.hpp, строка 67 · function

```
boost::spirit::lex::less_type::less_type(Actor const & actor)
```

AST · строки 67–68

```
68 Инициализирует — : actor_(actor)
68 Пустое тело функции.
```

<a id="sym-1750574"></a>

## boost::spirit::lex::less

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/support_functions.hpp, строка 79 · function

```
expression::less<typename phoenix::as_actor<T>::type>::type const boost::spirit::lex::less(T const & v)
```

AST · строки 79–82

```
81 Возвращает expression::less<T>::make(phoenix::as_actor<T>::convert(v))
```

<a id="sym-1750575"></a>

## boost::spirit::lex::more_type::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/support_functions.hpp, строка 110 · function

```
void boost::spirit::lex::more_type::eval(Env const & env) const
```

AST · строки 110–113

```
112 Вызывает fusion::at_c<4>(env.args()).more()
```

<a id="sym-1750576"></a>

## boost::spirit::lex::more

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/support_functions.hpp, строка 119 · function

```
phoenix::actor<more_type> boost::spirit::lex::more()
```

AST · строки 119–122

```
121 Возвращает phoenix::actor<more_type>()
```

<a id="sym-1750577"></a>

## boost::spirit::lex::lookahead_type::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/support_functions.hpp, строка 144 · function

```
bool boost::spirit::lex::lookahead_type::eval(Env const & env) const
```

AST · строки 144–148

```
146 Возвращает fusion::at_c<4>(env.args()). lookahead(id_actor_(), state_actor_())
```

<a id="sym-1750578"></a>

## boost::spirit::lex::lookahead_type::lookahead_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/support_functions.hpp, строка 150 · function

```
boost::spirit::lex::lookahead_type::lookahead_type(IdActor const & id_actor,StateActor const & state_actor)
```

AST · строки 150–151

```
151 Инициализирует — : id_actor_(id_actor), state_actor_(state_actor)
151 Пустое тело функции.
```

<a id="sym-1750579"></a>

## boost::spirit::lex::lookahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/support_functions.hpp, строка 165 · function

```
expression::lookahead<typename phoenix::as_actor<T>::type,typename phoenix::as_actor<std::size_t>::type>::type const boost::spirit::lex::lookahead(T const & id)
```

AST · строки 165–173

```
167 Операция — typedef typename phoenix::as_actor<T>::type id_actor_type;
168 Операция — typedef typename phoenix::as_actor<std::size_t>::type state_actor_type;
170 Возвращает expression::lookahead<id_actor_type, state_actor_type>::make( phoenix::as_actor<T>::convert(id), phoenix::as_actor<std::size_t>::convert(std::size_t(~0)))
```

<a id="sym-1750580"></a>

## boost::spirit::lex::lookahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/support_functions.hpp, строка 180 · function

```
expression::lookahead<typename phoenix::as_actor<Idtype>::type,typename phoenix::as_actor<std::size_t>::type>::type const boost::spirit::lex::lookahead(token_def<Attribute,Char,Idtype> const & tok)
```

AST · строки 180–196

```
182 Операция — typedef typename phoenix::as_actor<Idtype>::type id_actor_type;
183 Операция — typedef typename phoenix::as_actor<std::size_t>::type state_actor_type;
185 Объявляет — std::size_t state = tok.state();
190 Вызывает BOOST_ASSERT(std::size_t(~0) != state && "token_def instance not associated with lexer yet")
193 Возвращает expression::lookahead<id_actor_type, state_actor_type>::make( phoenix::as_actor<Idtype>::convert(tok.id()), phoenix::as_actor<std::size_t>::convert(state))
```

<a id="sym-1750581"></a>

## boost::spirit::lex::ignore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/support_functions.hpp, строка 199 · function

```
pass_flags boost::spirit::lex::ignore()
```

AST · строки 199–202

```
201 Возвращает pass_flags::pass_ignore
```

<a id="sym-1750582"></a>

## boost::spirit::lex::token_def::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 89 · function

```
bool boost::spirit::lex::token_def::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute_ & attr) const
```

AST · строки 89–114

```
93 Вызывает qi::skip_over(first, last, skipper)
95 Если (first != last)
96   Операция — typedef typename std::iterator_traits<Iterator>::value_type token_type;
102   Вызывает BOOST_ASSERT(std::size_t(~0) != token_state_)
104   Объявляет — token_type const& t = *first;
105   Если (token_id_ == t.id() && (all_states_id == token_state_ || token_state_ == t.state()))
108     Вызывает spirit::traits::assign_to(t, attr)
109     Операция — ++first
110     Возвращает true
113 Возвращает false
```

<a id="sym-1750583"></a>

## boost::spirit::lex::token_def::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 117 · function

```
info boost::spirit::lex::token_def::what(Context &) const
```

AST · строки 117–123

```
119 Если (0 == def_.which())
120   Возвращает info("token_def", boost::get<string_type>(def_))
122 Возвращает info("token_def", boost::get<char_type>(def_))
```

<a id="sym-1750584"></a>

## boost::spirit::lex::token_def::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 129 · function

```
void boost::spirit::lex::token_def::collect(LexerDef & lexdef,String const & state,String const & targetstate) const
```

AST · строки 129–159

```
132 Объявляет — std::size_t state_id = lexdef.add_state(state.c_str());
139 Вызывает BOOST_ASSERT( (std::size_t(~0) == token_state_ || state_id == token_state_) && "Can't use single token_def with more than one lexer state")
143 Объявляет — char_type const* target = targetstate.empty() ? 0 : targetstate.c_str();
144 Если (target)
145   Вызывает lexdef.add_state(target)
147 Записывает в token_state_ значение state_id
148 Если (0 == token_id_)
149   Записывает в token_id_ значение lexdef.get_next_id()
151 Если (0 == def_.which())
152   Записывает в unique_id_ значение lexdef.add_token(state.c_str() , boost::get<string_type>(def_), token_id_, target)
155 Иначе
156   Записывает в unique_id_ значение lexdef.add_token(state.c_str() , boost::get<char_type>(def_), token_id_, target)
```

<a id="sym-1750585"></a>

## boost::spirit::lex::token_def::add_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 162 · function

```
void boost::spirit::lex::token_def::add_actions(LexerDef &) const
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1750586"></a>

## boost::spirit::lex::token_def::token_def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 170 · function

```
boost::spirit::lex::token_def::token_def()
```

AST · строки 170–173

```
171 Инициализирует — : proto_base_type(terminal_type::make(reference_(*this))) , def_('\0'), token_id_() , unique_id_(std::size_t(~0)), token_state_(std::size_t(~0))
173 Пустое тело функции.
```

<a id="sym-1750587"></a>

## boost::spirit::lex::token_def::token_def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 175 · function

```
boost::spirit::lex::token_def::token_def(token_def const & rhs)
```

AST · строки 175–178

```
176 Инициализирует — : proto_base_type(terminal_type::make(reference_(*this))) , def_(rhs.def_), token_id_(rhs.token_id_) , unique_id_(rhs.unique_id_), token_state_(rhs.token_state_)
178 Пустое тело функции.
```

<a id="sym-1750588"></a>

## boost::spirit::lex::token_def::token_def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 180 · function

```
boost::spirit::lex::token_def::token_def(char_type def_,Idtype id_=Idtype ())
```

AST · строки 180–184

```
181 Инициализирует — : proto_base_type(terminal_type::make(reference_(*this))) , def_(def_) , token_id_(Idtype() == id_ ? Idtype(def_) : id_) , unique_id_(std::size_t(~0)), token_state_(std::size_t(~0))
184 Пустое тело функции.
```

<a id="sym-1750589"></a>

## boost::spirit::lex::token_def::token_def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 186 · function

```
boost::spirit::lex::token_def::token_def(string_type const & def_,Idtype id_=Idtype ())
```

AST · строки 186–189

```
187 Инициализирует — : proto_base_type(terminal_type::make(reference_(*this))) , def_(def_), token_id_(id_) , unique_id_(std::size_t(~0)), token_state_(std::size_t(~0))
189 Пустое тело функции.
```

<a id="sym-1750590"></a>

## boost::spirit::lex::token_def::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 192 · function

```
token_def & boost::spirit::lex::token_def::operator =(String const & definition)
```

Границы Ctags · строки 192–199

```
194 Записывает в def_ значение definition
195 Записывает в token_id_ значение Idtype()
196 Записывает в unique_id_ значение std::size_t(~0)
197 Записывает в token_state_ значение std::size_t(~0)
198 Возвращает *this
```

<a id="sym-1750591"></a>

## boost::spirit::lex::token_def::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 200 · function

```
token_def & boost::spirit::lex::token_def::operator =(token_def const & rhs)
```

Границы Ctags · строки 200–207

```
202 Записывает в def_ значение rhs.def_
203 Записывает в token_id_ значение rhs.token_id_
204 Записывает в unique_id_ значение rhs.unique_id_
205 Записывает в token_state_ значение rhs.token_state_
206 Возвращает *this
```

<a id="sym-1750592"></a>

## boost::spirit::lex::token_def::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 210 · function

```
Idtype const & boost::spirit::lex::token_def::id() const
```

Границы Ctags · строки 210–210

```
210 Возвращает token_id_
```

<a id="sym-1750593"></a>

## boost::spirit::lex::token_def::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 211 · function

```
void boost::spirit::lex::token_def::id(Idtype const & id)
```

Выполняет присваивание token_id_ из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–211

```
211 Записывает в token_id_ значение id
```

<a id="sym-1750594"></a>

## boost::spirit::lex::token_def::unique_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 212 · function

```
std::size_t boost::spirit::lex::token_def::unique_id() const
```

AST · строки 212–212

```
212 Возвращает unique_id_
```

<a id="sym-1750595"></a>

## boost::spirit::lex::token_def::definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 214 · function

```
string_type boost::spirit::lex::token_def::definition() const
```

AST · строки 214–219

```
216 Возвращает (0 == def_.which()) ? boost::get<string_type>(def_) : string_type(1, boost::get<char_type>(def_))
```

<a id="sym-1750596"></a>

## boost::spirit::lex::token_def::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer/token_def.hpp, строка 220 · function

```
std::size_t boost::spirit::lex::token_def::state() const
```

AST · строки 220–220

```
220 Возвращает token_state_
```

<a id="sym-1750597"></a>

## boost::spirit::lex::lexer_type::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/lexer_type.hpp, строка 34 · function

```
Derived const & boost::spirit::lex::lexer_type::derived() const
```

Границы Ctags · строки 34–37

```
36 Возвращает *static_cast<Derived const*>(this)
```

<a id="sym-1750598"></a>

## boost::spirit::lex::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/meta_compiler.hpp, строка 36 · function

```
T_ & boost::spirit::lex::make_primitive::operator ()(T_ & val,unused_type) const
```

Границы Ctags · строки 36–39

```
38 Возвращает val
```

<a id="sym-1750599"></a>

## boost::spirit::lex::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/meta_compiler.hpp, строка 42 · function

```
T_ const & boost::spirit::lex::make_primitive::operator ()(T_ const & val,unused_type) const
```

Границы Ctags · строки 42–45

```
44 Возвращает val
```

<a id="sym-1750600"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/meta_compiler.hpp, строка 71 · function

```
result<make_component (Elements,Modifiers)>::type boost::spirit::make_component::operator ()(Elements const & elements,Modifiers const & modifiers) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_LEX_META_COMPILER_APR_20_2009_0756PM)
```

AST · строки 71–75

```
73 Операция — typedef typename remove_const<typename Elements::car_type>::type term;
74 Возвращает lex::make_primitive<term, Modifiers>()(elements.car, modifiers)
```

<a id="sym-1750601"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/meta_compiler.hpp, строка 96 · function

```
result<make_component (Elements,Modifiers)>::type boost::spirit::make_component::operator ()(Elements const & elements,Modifiers const & modifiers) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_LEX_META_COMPILER_APR_20_2009_0756PM)
```

AST · строки 96–100

```
98 Возвращает lex::make_composite<Tag, Elements, Modifiers>()( elements, modifiers)
```

<a id="sym-1750602"></a>

## boost::spirit::qi::plain_raw_token::plain_raw_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_raw_token.hpp, строка 72 · function

```
boost::spirit::qi::plain_raw_token::plain_raw_token(TokenId const & id)
```

AST · строки 72–73

```
73 Инициализирует — : id(id)
73 Пустое тело функции.
```

<a id="sym-1750603"></a>

## boost::spirit::qi::plain_raw_token::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_raw_token.hpp, строка 77 · function

```
bool boost::spirit::qi::plain_raw_token::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr) const
```

AST · строки 77–100

```
81 Вызывает qi::skip_over(first, last, skipper)
83 Если (first != last)
87   Операция — typedef typename std::iterator_traits<Iterator>::value_type token_type;
90   Операция — typedef typename token_type::id_type id_type;
92   Объявляет — token_type const& t = *first;
93   Если (id_type(~0) == id_type(id) || id_type(id) == t.id())
94     Вызывает spirit::traits::assign_to(t, attr)
95     Операция — ++first
96     Возвращает true
99 Возвращает false
```

<a id="sym-1750604"></a>

## boost::spirit::qi::plain_raw_token::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_raw_token.hpp, строка 103 · function

```
info boost::spirit::qi::plain_raw_token::what(Context &) const
```

AST · строки 103–108

```
105 Объявляет — std::stringstream ss;
106 Операция — ss << "raw_token(" << id << ")"
107 Возвращает info("raw_token", ss.str())
```

<a id="sym-1750605"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_raw_token.hpp, строка 121 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(unused_type,unused_type) const
```

AST · строки 121–124

```
123 Возвращает result_type(std::size_t(~0))
```

<a id="sym-1750606"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_raw_token.hpp, строка 134 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 134–137

```
136 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750607"></a>

## boost::spirit::qi::plain_token::plain_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_token.hpp, строка 91 · function

```
boost::spirit::qi::plain_token::plain_token(TokenId const & id)
```

AST · строки 91–92

```
92 Инициализирует — : id(id)
92 Пустое тело функции.
```

<a id="sym-1750608"></a>

## boost::spirit::qi::plain_token::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_token.hpp, строка 96 · function

```
bool boost::spirit::qi::plain_token::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr) const
```

AST · строки 96–119

```
100 Вызывает qi::skip_over(first, last, skipper)
102 Если (first != last)
106   Операция — typedef typename std::iterator_traits<Iterator>::value_type token_type;
109   Операция — typedef typename token_type::id_type id_type;
111   Объявляет — token_type const& t = *first;
112   Если (id_type(~0) == id_type(id) || id_type(id) == t.id())
113     Вызывает spirit::traits::assign_to(t, attr)
114     Операция — ++first
115     Возвращает true
118 Возвращает false
```

<a id="sym-1750609"></a>

## boost::spirit::qi::plain_token::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_token.hpp, строка 122 · function

```
info boost::spirit::qi::plain_token::what(Context &) const
```

AST · строки 122–127

```
124 Объявляет — std::stringstream ss;
125 Операция — ss << "token(" << id << ")"
126 Возвращает info("token", ss.str())
```

<a id="sym-1750610"></a>

## boost::spirit::qi::plain_token_range::plain_token_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_token.hpp, строка 144 · function

```
boost::spirit::qi::plain_token_range::plain_token_range(TokenId const & idmin,TokenId const & idmax)
```

AST · строки 144–145

```
145 Инициализирует — : idmin(idmin), idmax(idmax)
145 Пустое тело функции.
```

<a id="sym-1750611"></a>

## boost::spirit::qi::plain_token_range::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_token.hpp, строка 149 · function

```
bool boost::spirit::qi::plain_token_range::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr) const
```

AST · строки 149–173

```
153 Вызывает qi::skip_over(first, last, skipper)
155 Если (first != last)
159   Операция — typedef typename std::iterator_traits<Iterator>::value_type token_type;
162   Операция — typedef typename token_type::id_type id_type;
164   Объявляет — token_type const& t = *first;
165   Если (id_type(idmax) >= t.id() && id_type(idmin) <= t.id())
167     Вызывает spirit::traits::assign_to(t, attr)
168     Операция — ++first
169     Возвращает true
172 Возвращает false
```

<a id="sym-1750612"></a>

## boost::spirit::qi::plain_token_range::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_token.hpp, строка 176 · function

```
info boost::spirit::qi::plain_token_range::what(Context &) const
```

AST · строки 176–181

```
178 Объявляет — std::stringstream ss;
179 Операция — ss << "token(" << idmin << ", " << idmax << ")"
180 Возвращает info("token_range", ss.str())
```

<a id="sym-1750613"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_token.hpp, строка 194 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(unused_type,unused_type) const
```

AST · строки 194–197

```
196 Возвращает result_type(std::size_t(~0))
```

<a id="sym-1750614"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_token.hpp, строка 207 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 207–210

```
209 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750615"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_token.hpp, строка 220 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 220–224

```
222 Возвращает result_type(fusion::at_c<0>(term.args) , fusion::at_c<1>(term.args))
```

<a id="sym-1750616"></a>

## boost::spirit::qi::plain_tokenid::plain_tokenid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid.hpp, строка 92 · function

```
boost::spirit::qi::plain_tokenid::plain_tokenid(TokenId const & id)
```

AST · строки 92–93

```
93 Инициализирует — : id(id)
93 Пустое тело функции.
```

<a id="sym-1750617"></a>

## boost::spirit::qi::plain_tokenid::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid.hpp, строка 97 · function

```
bool boost::spirit::qi::plain_tokenid::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr) const
```

AST · строки 97–120

```
101 Вызывает qi::skip_over(first, last, skipper)
103 Если (first != last)
107   Операция — typedef typename std::iterator_traits<Iterator>::value_type token_type;
110   Операция — typedef typename token_type::id_type id_type;
112   Объявляет — token_type const& t = *first;
113   Если (id_type(~0) == id_type(id) || id_type(id) == t.id())
114     Вызывает spirit::traits::assign_to(id, attr)
115     Операция — ++first
116     Возвращает true
119 Возвращает false
```

<a id="sym-1750618"></a>

## boost::spirit::qi::plain_tokenid::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid.hpp, строка 123 · function

```
info boost::spirit::qi::plain_tokenid::what(Context &) const
```

AST · строки 123–128

```
125 Объявляет — std::stringstream ss;
126 Операция — ss << "tokenid(" << id << ")"
127 Возвращает info("tokenid", ss.str())
```

<a id="sym-1750619"></a>

## boost::spirit::qi::plain_tokenid_range::plain_tokenid_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid.hpp, строка 144 · function

```
boost::spirit::qi::plain_tokenid_range::plain_tokenid_range(TokenId const & idmin,TokenId const & idmax)
```

AST · строки 144–145

```
145 Инициализирует — : idmin(idmin), idmax(idmax)
145 Пустое тело функции.
```

<a id="sym-1750620"></a>

## boost::spirit::qi::plain_tokenid_range::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid.hpp, строка 149 · function

```
bool boost::spirit::qi::plain_tokenid_range::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr) const
```

AST · строки 149–173

```
153 Вызывает qi::skip_over(first, last, skipper)
155 Если (first != last)
159   Операция — typedef typename std::iterator_traits<Iterator>::value_type token_type;
162   Операция — typedef typename token_type::id_type id_type;
164   Объявляет — token_type const& t = *first;
165   Если (id_type(idmin) >= t.id() && id_type(idmin) <= t.id())
167     Вызывает spirit::traits::assign_to(t.id(), attr)
168     Операция — ++first
169     Возвращает true
172 Возвращает false
```

<a id="sym-1750621"></a>

## boost::spirit::qi::plain_tokenid_range::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid.hpp, строка 176 · function

```
info boost::spirit::qi::plain_tokenid_range::what(Context &) const
```

AST · строки 176–181

```
178 Объявляет — std::stringstream ss;
179 Операция — ss << "token(" << idmin << ", " << idmax << ")"
180 Возвращает info("tokenid_range", ss.str())
```

<a id="sym-1750622"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid.hpp, строка 194 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(unused_type,unused_type) const
```

AST · строки 194–197

```
196 Возвращает result_type(std::size_t(~0))
```

<a id="sym-1750623"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid.hpp, строка 207 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 207–210

```
209 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750624"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid.hpp, строка 220 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 220–224

```
222 Возвращает result_type(fusion::at_c<0>(term.args) , fusion::at_c<1>(term.args))
```

<a id="sym-1750625"></a>

## boost::spirit::qi::plain_tokenid_mask::plain_tokenid_mask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid_mask.hpp, строка 73 · function

```
boost::spirit::qi::plain_tokenid_mask::plain_tokenid_mask(Mask const & mask)
```

AST · строки 73–74

```
74 Инициализирует — : mask(mask)
74 Пустое тело функции.
```

<a id="sym-1750626"></a>

## boost::spirit::qi::plain_tokenid_mask::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid_mask.hpp, строка 78 · function

```
bool boost::spirit::qi::plain_tokenid_mask::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr) const
```

AST · строки 78–102

```
82 Вызывает qi::skip_over(first, last, skipper)
84 Если (first != last)
88   Операция — typedef typename std::iterator_traits<Iterator>::value_type token_type;
91   Операция — typedef typename token_type::id_type id_type;
93   Объявляет — token_type const& t = *first;
94   Если ((t.id() & mask) == id_type(mask))
96     Вызывает spirit::traits::assign_to(t.id(), attr)
97     Операция — ++first
98     Возвращает true
101 Возвращает false
```

<a id="sym-1750627"></a>

## boost::spirit::qi::plain_tokenid_mask::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid_mask.hpp, строка 105 · function

```
info boost::spirit::qi::plain_tokenid_mask::what(Context &) const
```

AST · строки 105–110

```
107 Объявляет — std::stringstream ss;
108 Операция — ss << "tokenid_mask(" << mask << ")"
109 Возвращает info("tokenid_mask", ss.str())
```

<a id="sym-1750628"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/plain_tokenid_mask.hpp, строка 125 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 125–128

```
127 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750629"></a>

## boost::spirit::qi::detail::set_lexer_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 71 · function

```
std::size_t boost::spirit::qi::detail::set_lexer_state(Iterator & it,std::size_t state)
```

Возвращает результат it.set_state с аргументами state. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает it.set_state(state)
```

<a id="sym-1750630"></a>

## boost::spirit::qi::detail::set_lexer_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 78 · function

```
std::size_t boost::spirit::qi::detail::set_lexer_state(Iterator & it,Char const * statename)
```

AST · строки 78–88

```
80 Объявляет — std::size_t state = it.map_state(statename);
86 Вызывает BOOST_ASSERT(std::size_t(~0) != state)
87 Возвращает it.set_state(state)
```

<a id="sym-1750631"></a>

## boost::spirit::qi::state_switcher::state_switcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 110 · function

```
boost::spirit::qi::state_switcher::state_switcher(char_type const * state)
```

AST · строки 110–111

```
111 Инициализирует — : state(state)
111 Пустое тело функции.
```

<a id="sym-1750632"></a>

## boost::spirit::qi::state_switcher::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 115 · function

```
bool boost::spirit::qi::state_switcher::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute &) const
```

AST · строки 115–124

```
119 Вызывает qi::skip_over(first, last, skipper)
122 Вызывает detail::set_lexer_state(first, state.c_str())
123 Возвращает true
```

<a id="sym-1750633"></a>

## boost::spirit::qi::state_switcher::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 127 · function

```
info boost::spirit::qi::state_switcher::what(Context &) const
```

Возвращает результат info с аргументами "set_state". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает info("set_state")
```

<a id="sym-1750634"></a>

## boost::spirit::qi::detail::reset_state_on_exit::reset_state_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 146 · function

```
boost::spirit::qi::detail::reset_state_on_exit::reset_state_on_exit(Iterator & it_,State state_)
```

AST · строки 146–149

```
147 Инициализирует — : it(it_) , state(set_lexer_state(it_, traits::get_c_string(state_)))
149 Пустое тело функции.
```

<a id="sym-1750635"></a>

## boost::spirit::qi::detail::reset_state_on_exit::~reset_state_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 151 · function

```
boost::spirit::qi::detail::reset_state_on_exit::~reset_state_on_exit()
```

Передаёт управление set_lexer_state с аргументами it, state. Сам вызов записан как отдельная инструкция.

AST · строки 151–155

```
154 Вызывает set_lexer_state(it, state)
```

<a id="sym-1750636"></a>

## boost::spirit::qi::state_switcher_context::state_switcher_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 186 · function

```
boost::spirit::qi::state_switcher_context::state_switcher_context(Subject const & subject,typename add_reference<State>::type state)
```

AST · строки 186–188

```
188 Инициализирует — : subject(subject), state(state)
188 Пустое тело функции.
```

<a id="sym-1750637"></a>

## boost::spirit::qi::state_switcher_context::state_switcher_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 193 · function

```
boost::spirit::qi::state_switcher_context::state_switcher_context(state_switcher_context<Subject,String> const & rhs)
```

AST · строки 193–195

```
195 Инициализирует — : subject(rhs.subject), state(traits::get_c_string(rhs.state))
195 Пустое тело функции.
```

<a id="sym-1750638"></a>

## boost::spirit::qi::state_switcher_context::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 199 · function

```
bool boost::spirit::qi::state_switcher_context::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 199–208

```
203 Вызывает qi::skip_over(first, last, skipper)
206 Объявляет — detail::reset_state_on_exit<Iterator> guard(first, state);
207 Возвращает subject.parse(first, last, context, skipper, attr)
```

<a id="sym-1750639"></a>

## boost::spirit::qi::state_switcher_context::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 211 · function

```
info boost::spirit::qi::state_switcher_context::what(Context & context) const
```

AST · строки 211–214

```
213 Возвращает info("in_state", subject.what(context))
```

<a id="sym-1750640"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 231 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 231–234

```
233 Возвращает result_type(traits::get_c_string(fusion::at_c<0>(term.args)))
```

<a id="sym-1750641"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/qi/state_switcher.hpp, строка 245 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 245–249

```
248 Возвращает result_type(subject, fusion::at_c<0>(term.args))
```

<a id="sym-1750642"></a>

## boost::spirit::lex::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/reference.hpp, строка 35 · function

```
boost::spirit::lex::reference::reference(Subject & subject)
```

AST · строки 35–36

```
36 Инициализирует — : qi::reference<Subject>(subject)
36 Пустое тело функции.
```

<a id="sym-1750643"></a>

## boost::spirit::lex::reference::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/reference.hpp, строка 39 · function

```
void boost::spirit::lex::reference::collect(LexerDef & lexdef,String const & state,String const & targetstate) const
```

AST · строки 39–43

```
42 Вызывает this->ref.get().collect(lexdef, state, targetstate)
```

<a id="sym-1750644"></a>

## boost::spirit::lex::reference::add_actions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/reference.hpp, строка 46 · function

```
void boost::spirit::lex::reference::add_actions(LexerDef & lexdef) const
```

AST · строки 46–49

```
48 Вызывает this->ref.get().add_actions(lexdef)
```

<a id="sym-1750645"></a>

## boost::spirit::lex::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/reference.hpp, строка 55 · function

```
boost::spirit::lex::reference::reference(Subject & subject)
```

AST · строки 55–56

```
56 Инициализирует — : reference<Subject>(subject)
56 Пустое тело функции.
```

<a id="sym-1750646"></a>

## boost::spirit::lex::reference::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/reference.hpp, строка 58 · function

```
IdType boost::spirit::lex::reference::id() const
```

AST · строки 58–61

```
60 Возвращает this->ref.get().id()
```

<a id="sym-1750647"></a>

## boost::spirit::lex::reference::unique_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/reference.hpp, строка 62 · function

```
std::size_t boost::spirit::lex::reference::unique_id() const
```

AST · строки 62–65

```
64 Возвращает this->ref.get().unique_id()
```

<a id="sym-1750648"></a>

## boost::spirit::lex::reference::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/reference.hpp, строка 66 · function

```
std::size_t boost::spirit::lex::reference::state() const
```

AST · строки 66–69

```
68 Возвращает this->ref.get().state()
```

<a id="sym-1750649"></a>

## boost::spirit::lex::tokenize_and_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse.hpp, строка 75 · function

```
bool boost::spirit::lex::tokenize_and_parse(Iterator & first,Iterator last,Lexer const & lex,ParserExpr const & xpr)
```

AST · строки 75–86

```
81 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, ParserExpr)
83 Объявляет — typename Lexer::iterator_type iter = lex.begin(first, last);
84 Возвращает compile<qi::domain>(xpr).parse( iter, lex.end(), unused, unused, unused)
```

<a id="sym-1750650"></a>

## boost::spirit::lex::tokenize_and_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse.hpp, строка 92 · function

```
bool boost::spirit::lex::tokenize_and_parse(Iterator & first,Iterator last,Lexer const & lex,ParserExpr const & xpr,Attribute & attr)
```

AST · строки 92–103

```
98 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, ParserExpr)
100 Объявляет — typename Lexer::iterator_type iter = lex.begin(first, last);
101 Возвращает compile<qi::domain>(xpr).parse( iter, lex.end(), unused, unused, attr)
```

<a id="sym-1750651"></a>

## boost::spirit::lex::tokenize_and_phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse.hpp, строка 158 · function

```
bool boost::spirit::lex::tokenize_and_phrase_parse(Iterator & first,Iterator last,Lexer const & lex,ParserExpr const & xpr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip=skip_flag::postskip)
```

AST · строки 158–183

```
165 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, ParserExpr)
166 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Skipper)
168 Операция — typedef typename spirit::result_of::compile<qi::domain, Skipper>::type skipper_type;
171 Объявляет — skipper_type const skipper_ = compile<qi::domain>(skipper);
173 Объявляет — typename Lexer::iterator_type iter = lex.begin(first, last);
174 Объявляет — typename Lexer::iterator_type end = lex.end();
175 Если (!compile<qi::domain>(xpr).parse( iter, end, unused, skipper_, unused))
177   Возвращает false
180 Если (post_skip == skip_flag::postskip)
181   Вызывает qi::skip_over(iter, end, skipper_)
182 Возвращает true
```

<a id="sym-1750652"></a>

## boost::spirit::lex::tokenize_and_phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse.hpp, строка 188 · function

```
bool boost::spirit::lex::tokenize_and_phrase_parse(Iterator & first,Iterator last,Lexer const & lex,ParserExpr const & xpr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip,Attribute & attr)
```

AST · строки 188–213

```
195 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, ParserExpr)
196 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Skipper)
198 Операция — typedef typename spirit::result_of::compile<qi::domain, Skipper>::type skipper_type;
201 Объявляет — skipper_type const skipper_ = compile<qi::domain>(skipper);
203 Объявляет — typename Lexer::iterator_type iter = lex.begin(first, last);
204 Объявляет — typename Lexer::iterator_type end = lex.end();
205 Если (!compile<qi::domain>(xpr).parse( iter, end, unused, skipper_, attr))
207   Возвращает false
210 Если (post_skip == skip_flag::postskip)
211   Вызывает qi::skip_over(iter, end, skipper_)
212 Возвращает true
```

<a id="sym-1750653"></a>

## boost::spirit::lex::tokenize_and_phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse.hpp, строка 219 · function

```
bool boost::spirit::lex::tokenize_and_phrase_parse(Iterator & first,Iterator last,Lexer const & lex,ParserExpr const & xpr,Skipper const & skipper,Attribute & attr)
```

Возвращает результат tokenize_and_phrase_parse с аргументами first, last, lex, xpr, skipper , skip_flag::postskip, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–225

```
223 Возвращает tokenize_and_phrase_parse(first, last, lex, xpr, skipper , skip_flag::postskip, attr)
```

<a id="sym-1750654"></a>

## boost::spirit::lex::detail::tokenize_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse.hpp, строка 269 · function

```
bool boost::spirit::lex::detail::tokenize_callback(Token const & t,F f)
```

Возвращает результат f с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает f(t)
```

<a id="sym-1750655"></a>

## boost::spirit::lex::detail::tokenize_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse.hpp, строка 275 · function

```
bool boost::spirit::lex::detail::tokenize_callback(Token const & t,phoenix::actor<Eval> const & f)
```

AST · строки 275–279

```
277 Вызывает f(t)
278 Возвращает true
```

<a id="sym-1750656"></a>

## boost::spirit::lex::detail::tokenize_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse.hpp, строка 282 · function

```
bool boost::spirit::lex::detail::tokenize_callback(Token const & t,void (* f)(Token const &))
```

AST · строки 282–286

```
284 Вызывает f(t)
285 Возвращает true
```

<a id="sym-1750657"></a>

## boost::spirit::lex::detail::tokenize_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse.hpp, строка 289 · function

```
bool boost::spirit::lex::detail::tokenize_callback(Token const & t,bool (* f)(Token const &))
```

Возвращает результат f с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает f(t)
```

<a id="sym-1750658"></a>

## boost::spirit::lex::tokenize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse.hpp, строка 297 · function

```
bool boost::spirit::lex::tokenize(Iterator & first,Iterator last,Lexer const & lex,F f,typename Lexer::char_type const * initial_state=0)
```

AST · строки 297–310

```
300 Операция — typedef typename Lexer::iterator_type iterator_type;
302 Объявляет — iterator_type iter = lex.begin(first, last, initial_state);
303 Объявляет — iterator_type end = lex.end();
304 Цикл — for (/**/; iter != end && token_is_valid(*iter); ++iter)
306   Если (!detail::tokenize_callback(*iter, f))
307     Возвращает false
309 Возвращает (iter == end) ? true : false
```

<a id="sym-1750659"></a>

## boost::spirit::lex::tokenize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse.hpp, строка 315 · function

```
bool boost::spirit::lex::tokenize(Iterator & first,Iterator last,Lexer const & lex,typename Lexer::char_type const * initial_state=0)
```

AST · строки 315–327

```
318 Операция — typedef typename Lexer::iterator_type iterator_type;
320 Объявляет — iterator_type iter = lex.begin(first, last, initial_state);
321 Объявляет — iterator_type end = lex.end();
323 Цикл с условием — while (iter != end && token_is_valid(*iter))
324   Операция — ++iter
326 Возвращает (iter == end) ? true : false
```

<a id="sym-1750660"></a>

## boost::spirit::lex::tokenize_and_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/lex/tokenize_and_parse_attr.hpp, строка 43 · function

```
bool boost::spirit::lex::tokenize_and_parse(Iterator & first,Iterator last,Lexer const & lex,ParserExpr const & expr,BOOST_PP_ENUM_BINARY_PARAMS (N,A,& attr))
```

AST · строки 43–59

```
49 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, ParserExpr)
51 Операция — typedef fusion::vector< BOOST_PP_ENUM(N, BOOST_SPIRIT_QI_ATTRIBUTE_REFERENCE, A) > vector_type;
55 Объявляет — vector_type attr (BOOST_PP_ENUM_PARAMS(N, attr));
56 Объявляет — typename Lexer::iterator_type iter = lex.begin(first, last);
57 Возвращает compile<qi::domain>(expr).parse( iter, lex.end(), unused, unused, attr)
```

<a id="sym-1750661"></a>

## boost::spirit::qi::action::action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/action/action.hpp, строка 44 · function

```
boost::spirit::qi::action::action(Subject const & subject_,Action f_)
```

AST · строки 44–45

```
45 Инициализирует — : subject(subject_), f(f_)
45 Пустое тело функции.
```

<a id="sym-1750662"></a>

## boost::spirit::qi::action::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/action/action.hpp, строка 50 · function

```
bool boost::spirit::qi::action::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 50–80

```
54 Операция — typedef typename attribute<Context, Iterator>::type attr_type;
57 Операция — typedef traits::transform_attribute< Attribute, attr_type, domain> transform;
60 Объявляет — typename transform::type attr = transform::pre(attr_);
62 Объявляет — Iterator save = first;
63 Если (subject.parse(first, last, context, skipper, attr))
67   Если (traits::action_dispatch<Subject>()(f, attr, context))
71     Вызывает transform::post(attr_, attr)
72     Возвращает true
77   Записывает в first значение save
79 Возвращает false
```

<a id="sym-1750663"></a>

## boost::spirit::qi::action::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/action/action.hpp, строка 84 · function

```
bool boost::spirit::qi::action::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 84–101

```
88 Объявляет — Iterator save = first;
89 Если (subject.parse(first, last, context, skipper, attr))
93   Если (traits::action_dispatch<Subject>()(f, attr, context))
94     Возвращает true
98   Записывает в first значение save
100 Возвращает false
```

<a id="sym-1750664"></a>

## boost::spirit::qi::action::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/action/action.hpp, строка 105 · function

```
bool boost::spirit::qi::action::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,unused_type) const
```

AST · строки 105–127

```
109 Операция — typedef typename attribute<Context, Iterator>::type attr_type;
112 Объявляет — attr_type attr = attr_type();
114 Объявляет — Iterator save = first;
115 Если (subject.parse(first, last, context, skipper, attr))
119   Если (traits::action_dispatch<Subject>()(f, attr, context))
120     Возвращает true
124   Записывает в first значение save
126 Возвращает false
```

<a id="sym-1750665"></a>

## boost::spirit::qi::action::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/action/action.hpp, строка 131 · function

```
info boost::spirit::qi::action::what(Context & context) const
```

Возвращает результат subject.what с аргументами context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–135

```
134 Возвращает subject.what(context)
```

<a id="sym-1750666"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/action/action.hpp, строка 167 · function

```
result<make_component (Elements,unused_type)>::type boost::spirit::make_component::operator ()(Elements const & elements,unused_type) const
```

AST · строки 167–172

```
169 Объявляет — typename result<make_component(Elements, unused_type)>::type result(elements.car, elements.cdr.car);
171 Возвращает result
```

<a id="sym-1750667"></a>

## boost::spirit::qi::auto_parser::auto_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/auto.hpp, строка 54 · function

```
boost::spirit::qi::auto_parser::auto_parser(Modifiers const & modifiers)
```

AST · строки 54–55

```
55 Инициализирует — : modifiers_(modifiers)
55 Пустое тело функции.
```

<a id="sym-1750668"></a>

## boost::spirit::qi::auto_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/auto.hpp, строка 59 · function

```
bool boost::spirit::qi::auto_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 59–64

```
62 Возвращает compile<qi::domain>(create_parser<Attribute>(), modifiers_) .parse(first, last, context, skipper, attr)
```

<a id="sym-1750669"></a>

## boost::spirit::qi::auto_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/auto.hpp, строка 67 · function

```
info boost::spirit::qi::auto_parser::what(Context &) const
```

Возвращает результат info с аргументами "auto_". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает info("auto_")
```

<a id="sym-1750670"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/auto.hpp, строка 83 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(unused_type,Modifiers const & modifiers) const
```

Возвращает результат result_type с аргументами modifiers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает result_type(modifiers)
```

<a id="sym-1750671"></a>

## boost::spirit::qi::create_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/create_parser.hpp, строка 29 · function

```
result_of::create_parser<T>::type boost::spirit::qi::create_parser()
```

AST · строки 29–32

```
31 Возвращает spirit::traits::meta_create<qi::domain, T>::call()
```

<a id="sym-1750672"></a>

## boost::spirit::qi::meta_create_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 45 · function

```
type boost::spirit::qi::meta_create_container::call()
```

Возвращает результат make_proto_expr::call без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает make_proto_expr::call()
```

<a id="sym-1750673"></a>

## boost::spirit::qi::meta_create_sequence::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 68 · function

```
type boost::spirit::qi::meta_create_sequence::call()
```

Возвращает результат make_proto_expr::call без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает make_proto_expr::call()
```

<a id="sym-1750674"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 112 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат make_proto_expr::call без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает make_proto_expr::call()
```

<a id="sym-1750675"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 130 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат make_proto_expr::call без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает make_proto_expr::call()
```

<a id="sym-1750676"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 144 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает type()
```

<a id="sym-1750677"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 150 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает type()
```

<a id="sym-1750678"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 156 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает type()
```

<a id="sym-1750679"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 163 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает type()
```

<a id="sym-1750680"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 171 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает type()
```

<a id="sym-1750681"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 179 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает type()
```

<a id="sym-1750682"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 185 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает type()
```

<a id="sym-1750683"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 191 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает type()
```

<a id="sym-1750684"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 197 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает type()
```

<a id="sym-1750685"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 204 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает type()
```

<a id="sym-1750686"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 211 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает type()
```

<a id="sym-1750687"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 219 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает type()
```

<a id="sym-1750688"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 225 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает type()
```

<a id="sym-1750689"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 234 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает type()
```

<a id="sym-1750690"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 240 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает type()
```

<a id="sym-1750691"></a>

## boost::spirit::qi::meta_create::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auto/meta_create.hpp, строка 246 · function

```
type boost::spirit::qi::meta_create::call()
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает type()
```

<a id="sym-1750692"></a>

## boost::spirit::qi::attr_parser::attr_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/attr.hpp, строка 55 · function

```
boost::spirit::qi::attr_parser::attr_parser(typename add_reference<Value>::type value)
```

AST · строки 55–56

```
56 Инициализирует — : value_(value)
56 Пустое тело функции.
```

<a id="sym-1750693"></a>

## boost::spirit::qi::attr_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/attr.hpp, строка 60 · function

```
bool boost::spirit::qi::attr_parser::parse(Iterator &,Iterator const &,Context &,Skipper const &,Attribute & attr_) const
```

AST · строки 60–66

```
64 Вызывает spirit::traits::assign_to(value_, attr_)
65 Возвращает true
```

<a id="sym-1750694"></a>

## boost::spirit::qi::attr_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/attr.hpp, строка 69 · function

```
info boost::spirit::qi::attr_parser::what(Context &) const
```

Возвращает результат info с аргументами "attr". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает info("attr")
```

<a id="sym-1750695"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/attr.hpp, строка 89 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 89–92

```
91 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750696"></a>

## boost::spirit::qi::attr_cast_parser::attr_cast_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/attr_cast.hpp, строка 56 · function

```
boost::spirit::qi::attr_cast_parser::attr_cast_parser(Subject const & subject_)
```

AST · строки 56–63

```
57 Инициализирует — : subject(subject_)
62 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Subject)
```

<a id="sym-1750697"></a>

## boost::spirit::qi::attr_cast_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/attr_cast.hpp, строка 76 · function

```
bool boost::spirit::qi::attr_cast_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_param) const
```

AST · строки 76–106

```
83 Операция — typedef typename mpl::if_< traits::not_is_unused<Exposed>, Exposed, Attribute>::type exposed_attribute_type;
89 Операция — typedef traits::transform_attribute< exposed_attribute_type, transformed_attribute_type, domain> transform;
93 Объявляет — typename transform::type attr_ = transform::pre(attr_param);
95 Если (!compile<qi::domain>(subject). parse(first, last, context, skipper, attr_))
98   Вызывает transform::fail(attr_param)
99   Возвращает false
104 Вызывает transform::post(attr_param, attr_)
105 Возвращает true
```

<a id="sym-1750698"></a>

## boost::spirit::qi::attr_cast_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/attr_cast.hpp, строка 109 · function

```
info boost::spirit::qi::attr_cast_parser::what(Context & context) const
```

AST · строки 109–113

```
111 Возвращает info("attr_cast" , compile<qi::domain>(subject).what(context))
```

<a id="sym-1750699"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/attr_cast.hpp, строка 129 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 129–135

```
131 Операция — typedef tag::stateful_tag< Expr, tag::attr_cast, Exposed, Transformed> tag_type;
133 Объявляет — using spirit::detail::get_stateful_data;
134 Возвращает result_type(get_stateful_data<tag_type>::call(term))
```

<a id="sym-1750700"></a>

## boost::spirit::qi::eoi_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eoi.hpp, строка 49 · function

```
bool boost::spirit::qi::eoi_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute &) const
```

AST · строки 49–55

```
53 Вызывает qi::skip_over(first, last, skipper)
54 Возвращает first == last
```

<a id="sym-1750701"></a>

## boost::spirit::qi::eoi_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eoi.hpp, строка 58 · function

```
info boost::spirit::qi::eoi_parser::what(Context &) const
```

Возвращает результат info с аргументами "eoi". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает info("eoi")
```

<a id="sym-1750702"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eoi.hpp, строка 71 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает result_type()
```

<a id="sym-1750703"></a>

## boost::spirit::qi::eol_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eol.hpp, строка 49 · function

```
bool boost::spirit::qi::eol_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute &) const
```

AST · строки 49–73

```
53 Вызывает qi::skip_over(first, last, skipper)
55 Объявляет — Iterator it = first;
56 Объявляет — bool matched = false;
57 Если (it != last && *it == '\r')
59   Записывает в matched значение true
60   Операция — ++it
62 Если (it != last && *it == '\n')
64   Записывает в matched значение true
65   Операция — ++it
68 Если (!matched)
69   Возвращает false
71 Записывает в first значение it
72 Возвращает true
```

<a id="sym-1750704"></a>

## boost::spirit::qi::eol_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eol.hpp, строка 76 · function

```
info boost::spirit::qi::eol_parser::what(Context &) const
```

Возвращает результат info с аргументами "eol". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает info("eol")
```

<a id="sym-1750705"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eol.hpp, строка 89 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает result_type()
```

<a id="sym-1750706"></a>

## boost::spirit::qi::eps_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eps.hpp, строка 60 · function

```
bool boost::spirit::qi::eps_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute &) const
```

AST · строки 60–66

```
64 Вызывает qi::skip_over(first, last, skipper)
65 Возвращает true
```

<a id="sym-1750707"></a>

## boost::spirit::qi::eps_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eps.hpp, строка 69 · function

```
info boost::spirit::qi::eps_parser::what(Context &) const
```

Возвращает результат info с аргументами "eps". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает info("eps")
```

<a id="sym-1750708"></a>

## boost::spirit::qi::semantic_predicate::semantic_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eps.hpp, строка 83 · function

```
boost::spirit::qi::semantic_predicate::semantic_predicate(bool predicate_)
```

AST · строки 83–84

```
84 Инициализирует — : predicate(predicate_)
84 Пустое тело функции.
```

<a id="sym-1750709"></a>

## boost::spirit::qi::semantic_predicate::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eps.hpp, строка 88 · function

```
bool boost::spirit::qi::semantic_predicate::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute &) const
```

AST · строки 88–94

```
92 Вызывает qi::skip_over(first, last, skipper)
93 Возвращает predicate
```

<a id="sym-1750710"></a>

## boost::spirit::qi::semantic_predicate::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eps.hpp, строка 97 · function

```
info boost::spirit::qi::semantic_predicate::what(Context &) const
```

Возвращает результат info с аргументами "semantic-predicate". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает info("semantic-predicate")
```

<a id="sym-1750711"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eps.hpp, строка 112 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает result_type()
```

<a id="sym-1750712"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/eps.hpp, строка 125 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 125–128

```
127 Возвращает result_type(fusion::at_c<0>(term.args) ? true : false)
```

<a id="sym-1750713"></a>

## boost::spirit::qi::detail::lazy_parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 57 · function

```
bool boost::spirit::qi::detail::lazy_parse_impl(Parser const & p,Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr,mpl::false_)
```

Возвращает результат p.parse с аргументами first, last, context, skipper, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–63

```
62 Возвращает p.parse(first, last, context, skipper, attr)
```

<a id="sym-1750714"></a>

## boost::spirit::qi::detail::lazy_parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 67 · function

```
bool boost::spirit::qi::detail::lazy_parse_impl(Parser const & p,Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute &,mpl::true_)
```

Возвращает результат p.parse с аргументами first, last, context, skipper, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–75

```
74 Возвращает p.parse(first, last, context, skipper, unused)
```

<a id="sym-1750715"></a>

## boost::spirit::qi::detail::lazy_parse_impl_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 79 · function

```
bool boost::spirit::qi::detail::lazy_parse_impl_main(Parser const & p,Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr)
```

AST · строки 79–88

```
86 Операция — typedef typename traits::has_semantic_action<Parser>::type auto_rule;
87 Возвращает lazy_parse_impl(p, first, last, context, skipper, attr, auto_rule())
```

<a id="sym-1750716"></a>

## boost::spirit::qi::lazy_parser::attribute::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 110 · prototype

```
boost::spirit::qi::lazy_parser::attribute::BOOST_SPIRIT_ASSERT_MATCH(qi::domain,expr_type)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
If you got an error_invalid_expression error message here,
then the expression (expr_type) is not a valid spirit qi
expression.
```

<a id="sym-1750717"></a>

## boost::spirit::qi::lazy_parser::lazy_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 121 · function

```
boost::spirit::qi::lazy_parser::lazy_parser(Function const & function_,Modifiers const & modifiers_)
```

AST · строки 121–122

```
122 Инициализирует — : function(function_), modifiers(modifiers_)
122 Пустое тело функции.
```

<a id="sym-1750718"></a>

## boost::spirit::qi::lazy_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 126 · function

```
bool boost::spirit::qi::lazy_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 126–134

```
130 Возвращает detail::lazy_parse_impl_main( compile<qi::domain>(function(unused, context) , qi_modify()(tag::lazy_eval(), modifiers)) , first, last, context, skipper, attr)
```

<a id="sym-1750719"></a>

## boost::spirit::qi::lazy_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 137 · function

```
info boost::spirit::qi::lazy_parser::what(Context & context) const
```

AST · строки 137–144

```
139 Возвращает info("lazy" , compile<qi::domain>(function(unused, context) , qi_modify()(tag::lazy_eval(), modifiers)) .what(context) )
```

<a id="sym-1750720"></a>

## boost::spirit::qi::lazy_directive::attribute::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 181 · prototype

```
boost::spirit::qi::lazy_directive::attribute::BOOST_SPIRIT_ASSERT_MATCH(qi::domain,expr_type)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
If you got an error_invalid_expression error message here,
then the expression (expr_type) is not a valid spirit qi
expression.
```

<a id="sym-1750721"></a>

## boost::spirit::qi::lazy_directive::lazy_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 192 · function

```
boost::spirit::qi::lazy_directive::lazy_directive(Function const & function_,Subject const & subject_,Modifiers const & modifiers_)
```

AST · строки 192–196

```
196 Инициализирует — : function(function_), subject(subject_), modifiers(modifiers_)
196 Пустое тело функции.
```

<a id="sym-1750722"></a>

## boost::spirit::qi::lazy_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 200 · function

```
bool boost::spirit::qi::lazy_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 200–210

```
204 Возвращает detail::lazy_parse_impl_main(compile<qi::domain>( proto::make_expr<proto::tag::subscript>( function(unused, context) , subject) , qi_modify()(tag::lazy_eval(), modifiers)) , first, last, context, skipper, attr)
```

<a id="sym-1750723"></a>

## boost::spirit::qi::lazy_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 213 · function

```
info boost::spirit::qi::lazy_directive::what(Context & context) const
```

AST · строки 213–223

```
215 Возвращает info("lazy-directive" , compile<qi::domain>( proto::make_expr<proto::tag::subscript>( function(unused, context) , subject ), qi_modify()(tag::lazy_eval(), modifiers)) .what(context) )
```

<a id="sym-1750724"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 237 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(phoenix::actor<Eval> const & f,Modifiers const & modifiers) const
```

Возвращает результат result_type с аргументами f, modifiers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–241

```
240 Возвращает result_type(f, modifiers)
```

<a id="sym-1750725"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 248 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(lazy_terminal<Terminal,Actor,Arity> const & lt,Modifiers const & modifiers) const
```

Возвращает результат result_type с аргументами lt.actor, modifiers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–253

```
252 Возвращает result_type(lt.actor, modifiers)
```

<a id="sym-1750726"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/auxiliary/lazy.hpp, строка 260 · function

```
result_type boost::spirit::qi::make_directive::operator ()(lazy_terminal<Terminal,Actor,Arity> const & lt,Subject const & subject,Modifiers const & modifiers) const
```

Возвращает результат result_type с аргументами lt.actor, subject, modifiers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–265

```
264 Возвращает result_type(lt.actor, subject, modifiers)
```

<a id="sym-1750727"></a>

## boost::spirit::qi::detail::what::is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/binary/binary.hpp, строка 204 · function

```
char const * boost::spirit::qi::detail::what::is()
```

AST · строки 204–207

```
206 Возвращает "little-endian binary"
```

<a id="sym-1750728"></a>

## boost::spirit::qi::detail::what::is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/binary/binary.hpp, строка 213 · function

```
char const * boost::spirit::qi::detail::what::is()
```

AST · строки 213–216

```
215 Возвращает "big-endian binary"
```

<a id="sym-1750729"></a>

## boost::spirit::qi::any_binary_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/binary/binary.hpp, строка 233 · function

```
bool boost::spirit::qi::any_binary_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_param) const
```

AST · строки 233–253

```
237 Вызывает qi::skip_over(first, last, skipper)
239 Объявляет — typename attribute<Context, Iterator>::type attr_;
240 Объявляет — unsigned char* bytes = attr_.data();
242 Объявляет — Iterator it = first;
243 Цикл — for (unsigned int i = 0; i < sizeof(attr_); ++i)
245   Если (it == last)
246     Возвращает false
247   Записывает в *bytes++ значение *it++
250 Записывает в first значение it
251 Вызывает spirit::traits::assign_to(attr_, attr_param)
252 Возвращает true
```

<a id="sym-1750730"></a>

## boost::spirit::qi::any_binary_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/binary/binary.hpp, строка 256 · function

```
info boost::spirit::qi::any_binary_parser::what(Context &) const
```

AST · строки 256–259

```
258 Возвращает info(qi::detail::what<endian>::is())
```

<a id="sym-1750731"></a>

## boost::spirit::qi::binary_lit_parser::binary_lit_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/binary/binary.hpp, строка 274 · function

```
boost::spirit::qi::binary_lit_parser::binary_lit_parser(V n_)
```

AST · строки 274–275

```
275 Инициализирует — : n(n_)
275 Пустое тело функции.
```

<a id="sym-1750732"></a>

## boost::spirit::qi::binary_lit_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/binary/binary.hpp, строка 279 · function

```
bool boost::spirit::qi::binary_lit_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_param) const
```

AST · строки 279–309

```
283 Вызывает qi::skip_over(first, last, skipper)
285 Объявляет — boost::endian::endian_arithmetic<endian, typename T::type, bits> attr_;
287 Ветка препроцессора — #if defined(BOOST_MSVC)
289   Операция — #pragma warning(push)
290   Операция — #pragma warning(disable: 4244)
292 Записывает в attr_ значение n
293 Ветка препроцессора — #if defined(BOOST_MSVC)
294   Операция — #pragma warning(pop)
297 Объявляет — unsigned char* bytes = attr_.data();
299 Объявляет — Iterator it = first;
300 Цикл — for (unsigned int i = 0; i < sizeof(attr_); ++i)
302   Если (it == last || *bytes++ != static_cast<unsigned char>(*it++))
303     Возвращает false
306 Записывает в first значение it
307 Вызывает spirit::traits::assign_to(attr_, attr_param)
308 Возвращает true
```

<a id="sym-1750733"></a>

## boost::spirit::qi::binary_lit_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/binary/binary.hpp, строка 312 · function

```
info boost::spirit::qi::binary_lit_parser::what(Context &) const
```

AST · строки 312–315

```
314 Возвращает info(qi::detail::what<endian>::is())
```

<a id="sym-1750734"></a>

## boost::spirit::qi::make_binary_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/binary/binary.hpp, строка 327 · function

```
result_type boost::spirit::qi::make_binary_parser::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает result_type()
```

<a id="sym-1750735"></a>

## boost::spirit::qi::make_binary_lit_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/binary/binary.hpp, строка 339 · function

```
result_type boost::spirit::qi::make_binary_lit_parser::operator ()(Terminal const & term,unused_type) const
```

AST · строки 339–342

```
341 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750736"></a>

## boost::spirit::qi::literal_char::literal_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 126 · function

```
boost::spirit::qi::literal_char::literal_char(Char ch_)
```

AST · строки 126–127

```
127 Инициализирует — : ch(static_cast<char_type>(ch_))
127 Пустое тело функции.
```

<a id="sym-1750737"></a>

## boost::spirit::qi::literal_char::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 138 · function

```
bool boost::spirit::qi::literal_char::test(CharParam ch_,Context &) const
```

AST · строки 138–142

```
140 Возвращает traits::ischar<CharParam, char_encoding>::call(ch_) && ch == char_type(ch_)
```

<a id="sym-1750738"></a>

## boost::spirit::qi::literal_char::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 145 · function

```
info boost::spirit::qi::literal_char::what(Context &) const
```

AST · строки 145–148

```
147 Возвращает info("literal-char", char_encoding::toucs4(ch))
```

<a id="sym-1750739"></a>

## boost::spirit::qi::literal_char::literal_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 163 · function

```
boost::spirit::qi::literal_char::literal_char(char_type ch)
```

AST · строки 163–165

```
164 Инициализирует — : lo(static_cast<char_type>(char_encoding::tolower(ch))) , hi(static_cast<char_type>(char_encoding::toupper(ch)))
165 Пустое тело функции.
```

<a id="sym-1750740"></a>

## boost::spirit::qi::literal_char::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 176 · function

```
bool boost::spirit::qi::literal_char::test(CharParam ch_,Context &) const
```

AST · строки 176–183

```
178 Если (!traits::ischar<CharParam, char_encoding>::call(ch_))
179   Возвращает false
181 Объявляет — char_type ch = char_type(ch_);
182 Возвращает this->lo == ch || this->hi == ch
```

<a id="sym-1750741"></a>

## boost::spirit::qi::literal_char::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 186 · function

```
info boost::spirit::qi::literal_char::what(Context &) const
```

AST · строки 186–189

```
188 Возвращает info("no-case-literal-char", char_encoding::toucs4(lo))
```

<a id="sym-1750742"></a>

## boost::spirit::qi::char_range::char_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 204 · function

```
boost::spirit::qi::char_range::char_range(char_type from_,char_type to_)
```

AST · строки 204–205

```
205 Инициализирует — : from(from_), to(to_)
205 Пустое тело функции.
```

<a id="sym-1750743"></a>

## boost::spirit::qi::char_range::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 208 · function

```
bool boost::spirit::qi::char_range::test(CharParam ch_,Context &) const
```

AST · строки 208–215

```
210 Если (!traits::ischar<CharParam, char_encoding>::call(ch_))
211   Возвращает false
213 Объявляет — char_type ch = char_type(ch_);
214 Возвращает !(ch < from) && !(to < ch)
```

<a id="sym-1750744"></a>

## boost::spirit::qi::char_range::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 218 · function

```
info boost::spirit::qi::char_range::what(Context &) const
```

AST · строки 218–224

```
220 Объявляет — info result("char-range", char_encoding::toucs4(from));
221 Обновляет boost::get<std::string>(result.value) операцией += с '-'
222 Обновляет boost::get<std::string>(result.value) операцией += с to_utf8(char_encoding::toucs4(to))
223 Возвращает result
```

<a id="sym-1750745"></a>

## boost::spirit::qi::char_range::char_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 236 · function

```
boost::spirit::qi::char_range::char_range(char_type from,char_type to)
```

AST · строки 236–241

```
237 Инициализирует — : from_lo(static_cast<char_type>(char_encoding::tolower(from))) , to_lo(static_cast<char_type>(char_encoding::tolower(to))) , from_hi(static_cast<char_type>(char_encoding::toupper(from))) , to_hi(static_cast<char_type>(char_encoding::toupper(to)))
241 Пустое тело функции.
```

<a id="sym-1750746"></a>

## boost::spirit::qi::char_range::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 244 · function

```
bool boost::spirit::qi::char_range::test(CharParam ch_,Context &) const
```

AST · строки 244–253

```
246 Если (!traits::ischar<CharParam, char_encoding>::call(ch_))
247   Возвращает false
249 Объявляет — char_type ch = char_type(ch_);
250 Возвращает (!(ch < from_lo) && !(to_lo < ch)) || (!(ch < from_hi) && !(to_hi < ch))
```

<a id="sym-1750747"></a>

## boost::spirit::qi::char_range::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 256 · function

```
info boost::spirit::qi::char_range::what(Context &) const
```

AST · строки 256–262

```
258 Объявляет — info result("no-case-char-range", char_encoding::toucs4(from_lo));
259 Обновляет boost::get<std::string>(result.value) операцией += с '-'
260 Обновляет boost::get<std::string>(result.value) операцией += с to_utf8(char_encoding::toucs4(to_lo))
261 Возвращает result
```

<a id="sym-1750748"></a>

## boost::spirit::qi::char_set::char_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 280 · function

```
boost::spirit::qi::char_set::char_set(String const & str)
```

AST · строки 280–320

```
282 Объявляет — using spirit::detail::cast_char;
284 Операция — typedef typename remove_const< typename traits::char_type_of<String>::type >::type in_type;
290 Вызывает BOOST_SPIRIT_ASSERT_MSG(( (sizeof(char_type) >= sizeof(in_type)) ), cannot_convert_string, (String))
294 Объявляет — in_type const* definition = (in_type const*)traits::get_c_string(str);
296 Объявляет — in_type ch = *definition++;
297 Цикл с условием — while (ch)
299   Объявляет — in_type next = *definition++;
300   Если (next == '-')
302     Записывает в next значение *definition++
303     Если (next == 0)
305       Вызывает chset.set(cast_char<char_type>(ch))
306       Вызывает chset.set('-')
307       Выходит из ближайшего цикла или switch — break;
309     Вызывает chset.set( cast_char<char_type>(ch), cast_char<char_type>(next) )
314   Иначе
316     Вызывает chset.set(cast_char<char_type>(ch))
318   Записывает в ch значение next
```

<a id="sym-1750749"></a>

## boost::spirit::qi::char_set::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 323 · function

```
bool boost::spirit::qi::char_set::test(CharParam ch,Context &) const
```

AST · строки 323–327

```
325 Возвращает traits::ischar<CharParam, char_encoding>::call(ch) && chset.test(char_type(ch))
```

<a id="sym-1750750"></a>

## boost::spirit::qi::char_set::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 330 · function

```
info boost::spirit::qi::char_set::what(Context &) const
```

Возвращает результат info с аргументами "char-set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает info("char-set")
```

<a id="sym-1750751"></a>

## boost::spirit::qi::char_set::char_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 348 · function

```
boost::spirit::qi::char_set::char_set(String const & str)
```

AST · строки 348–384

```
350 Операция — typedef typename traits::char_type_of<String>::type in_type;
352 Вызывает BOOST_SPIRIT_ASSERT_MSG(( (sizeof(char_type) == sizeof(in_type)) ), cannot_convert_string, (String))
356 Объявляет — char_type const* definition = (char_type const*)traits::get_c_string(str);
358 Объявляет — char_type ch = *definition++;
359 Цикл с условием — while (ch)
361   Объявляет — char_type next = *definition++;
362   Если (next == '-')
364     Записывает в next значение *definition++
365     Если (next == 0)
367       Вызывает chset.set(static_cast<char_type>(CharEncoding::tolower(ch)))
368       Вызывает chset.set(static_cast<char_type>(CharEncoding::toupper(ch)))
369       Вызывает chset.set('-')
370       Выходит из ближайшего цикла или switch — break;
372     Вызывает chset.set(static_cast<char_type>(CharEncoding::tolower(ch)) , static_cast<char_type>(CharEncoding::tolower(next)))
374     Вызывает chset.set(static_cast<char_type>(CharEncoding::toupper(ch)) , static_cast<char_type>(CharEncoding::toupper(next)))
377   Иначе
379     Вызывает chset.set(static_cast<char_type>(CharEncoding::tolower(ch)))
380     Вызывает chset.set(static_cast<char_type>(CharEncoding::toupper(ch)))
382   Записывает в ch значение next
```

<a id="sym-1750752"></a>

## boost::spirit::qi::char_set::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 387 · function

```
bool boost::spirit::qi::char_set::test(CharParam ch,Context &) const
```

AST · строки 387–391

```
389 Возвращает traits::ischar<CharParam, char_encoding>::call(ch) && chset.test(char_type(ch))
```

<a id="sym-1750753"></a>

## boost::spirit::qi::char_set::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 394 · function

```
info boost::spirit::qi::char_set::what(Context &) const
```

Возвращает результат info с аргументами "no-case-char-set". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает info("no-case-char-set")
```

<a id="sym-1750754"></a>

## boost::spirit::qi::detail::basic_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 430 · function

```
result_type boost::spirit::qi::detail::basic_literal::operator ()(Char ch,unused_type) const
```

Возвращает результат result_type с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает result_type(ch)
```

<a id="sym-1750755"></a>

## boost::spirit::qi::detail::basic_literal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 436 · function

```
result_type boost::spirit::qi::detail::basic_literal::operator ()(Char const * str,unused_type) const
```

Возвращает результат result_type с аргументами str[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает result_type(str[0])
```

<a id="sym-1750756"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 469 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает result_type()
```

<a id="sym-1750757"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 500 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 500–503

```
502 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750758"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 529 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 529–532

```
531 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1750759"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 554 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 554–557

```
556 Возвращает result_type(fusion::at_c<0>(term.args)[0])
```

<a id="sym-1750760"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 578 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 578–584

```
580 Возвращает result_type( fusion::at_c<0>(term.args) , fusion::at_c<1>(term.args) )
```

<a id="sym-1750761"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char.hpp, строка 605 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 605–611

```
607 Возвращает result_type( fusion::at_c<0>(term.args)[0] , fusion::at_c<1>(term.args)[0] )
```

<a id="sym-1750762"></a>

## boost::spirit::qi::char_class::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char_class.hpp, строка 65 · function

```
bool boost::spirit::qi::char_class::test(CharParam ch,Context &) const
```

AST · строки 65–70

```
67 Объявляет — using spirit::char_class::classify;
68 Возвращает traits::ischar<CharParam, char_encoding>::call(ch) && classify<char_encoding>::is(classification(), ch)
```

<a id="sym-1750763"></a>

## boost::spirit::qi::char_class::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char_class.hpp, строка 73 · function

```
info boost::spirit::qi::char_class::what(Context &) const
```

AST · строки 73–77

```
75 Операция — typedef spirit::char_class::what<char_encoding> what_;
76 Возвращает info(what_::is(classification()))
```

<a id="sym-1750764"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char_class.hpp, строка 111 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает result_type()
```

<a id="sym-1750765"></a>

## boost::spirit::qi::char_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char_parser.hpp, строка 65 · function

```
bool boost::spirit::qi::char_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 65–77

```
68 Вызывает qi::skip_over(first, last, skipper)
70 Если (first != last && this->derived().test(*first, context))
72   Вызывает spirit::traits::assign_to(*first, attr_)
73   Операция — ++first
74   Возвращает true
76 Возвращает false
```

<a id="sym-1750766"></a>

## boost::spirit::qi::negated_char_parser::negated_char_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char_parser.hpp, строка 92 · function

```
boost::spirit::qi::negated_char_parser::negated_char_parser(Positive const & positive_)
```

AST · строки 92–93

```
93 Инициализирует — : positive(positive_)
93 Пустое тело функции.
```

<a id="sym-1750767"></a>

## boost::spirit::qi::negated_char_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char_parser.hpp, строка 96 · function

```
bool boost::spirit::qi::negated_char_parser::test(CharParam ch,Context & context) const
```

AST · строки 96–99

```
98 Возвращает !positive.test(ch, context)
```

<a id="sym-1750768"></a>

## boost::spirit::qi::negated_char_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char_parser.hpp, строка 102 · function

```
info boost::spirit::qi::negated_char_parser::what(Context & context) const
```

AST · строки 102–105

```
104 Возвращает info("not", positive.what(context))
```

<a id="sym-1750769"></a>

## boost::spirit::qi::detail::make_negated_char_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char_parser.hpp, строка 119 · function

```
result_type boost::spirit::qi::detail::make_negated_char_parser::operator ()(Positive const & positive) const
```

Возвращает результат result_type с аргументами positive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает result_type(positive)
```

<a id="sym-1750770"></a>

## boost::spirit::qi::detail::make_negated_char_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char_parser.hpp, строка 129 · function

```
result_type boost::spirit::qi::detail::make_negated_char_parser::operator ()(negated_char_parser<Positive> const & ncp) const
```

AST · строки 129–132

```
131 Возвращает ncp.positive
```

<a id="sym-1750771"></a>

## boost::spirit::qi::make_composite::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/char/char_parser.hpp, строка 151 · function

```
result_type boost::spirit::qi::make_composite::operator ()(Elements const & elements,unused_type) const
```

AST · строки 151–155

```
153 Возвращает detail::make_negated_char_parser<subject>()( fusion::at_c<0>(elements))
```

<a id="sym-1750772"></a>

## boost::spirit::qi::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/copy.hpp, строка 23 · function

```
boost::proto::result_of::deep_copy<Expr>::type boost::spirit::qi::copy(Expr const & expr)
```

AST · строки 23–27

```
25 Вызывает BOOST_SPIRIT_ASSERT_MATCH(boost::spirit::qi::domain, Expr)
26 Возвращает boost::proto::deep_copy(expr)
```

<a id="sym-1750773"></a>

## boost::spirit::qi::detail::alternative_function::alternative_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 60 · function

```
boost::spirit::qi::detail::alternative_function::alternative_function(Iterator & first_,Iterator const & last_,Context & context_,Skipper const & skipper_,Attribute & attr_)
```

AST · строки 60–66

```
63 Инициализирует — : first(first_), last(last_), context(context_), skipper(skipper_), attr(attr_)
65 Пустое тело функции.
```

<a id="sym-1750774"></a>

## boost::spirit::qi::detail::alternative_function::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 69 · function

```
bool boost::spirit::qi::detail::alternative_function::call(Component const & component,mpl::true_) const
```

Возвращает результат component.parse с аргументами first, last, context, skipper, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–73

```
72 Возвращает component.parse(first, last, context, skipper, attr)
```

<a id="sym-1750775"></a>

## boost::spirit::qi::detail::alternative_function::call_optional_or_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 76 · function

```
bool boost::spirit::qi::detail::alternative_function::call_optional_or_variant(Component const & component,mpl::true_) const
```

AST · строки 76–97

```
81 Операция — typedef typename traits::attribute_of<Component, Context, Iterator>::type expected_type;
85 Объявляет — typename mpl::if_< is_same<expected_type, unused_type>, unused_type, typename Attribute::value_type>::type val;
91 Если (component.parse(first, last, context, skipper, val))
93   Вызывает traits::assign_to(val, attr)
94   Возвращает true
96 Возвращает false
```

<a id="sym-1750776"></a>

## boost::spirit::qi::detail::alternative_function::call_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 100 · function

```
bool boost::spirit::qi::detail::alternative_function::call_variant(Component const & component,mpl::false_) const
```

AST · строки 100–117

```
105 Объявляет — typename find_substitute<Attribute, typename traits::attribute_of<Component, Context, Iterator>::type >::type val;
111 Если (component.parse(first, last, context, skipper, val))
113   Вызывает traits::assign_to(val, attr)
114   Возвращает true
116 Возвращает false
```

<a id="sym-1750777"></a>

## boost::spirit::qi::detail::alternative_function::call_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 120 · function

```
bool boost::spirit::qi::detail::alternative_function::call_variant(Component const & component,mpl::true_) const
```

Возвращает результат component.parse с аргументами first, last, context, skipper, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–126

```
125 Возвращает component.parse(first, last, context, skipper, attr)
```

<a id="sym-1750778"></a>

## boost::spirit::qi::detail::alternative_function::call_optional_or_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 129 · function

```
bool boost::spirit::qi::detail::alternative_function::call_optional_or_variant(Component const & component,mpl::false_) const
```

AST · строки 129–138

```
133 Операция — typedef typename traits::attribute_of<Component, Context, Iterator>::type expected;
136 Возвращает call_variant(component, is_same<Attribute, expected>())
```

<a id="sym-1750779"></a>

## boost::spirit::qi::detail::alternative_function::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 141 · function

```
bool boost::spirit::qi::detail::alternative_function::call(Component const & component,mpl::false_) const
```

AST · строки 141–145

```
143 Возвращает call_optional_or_variant( component, spirit::traits::not_is_variant<Attribute, qi::domain>())
```

<a id="sym-1750780"></a>

## boost::spirit::qi::detail::alternative_function::call_unused

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 148 · function

```
bool boost::spirit::qi::detail::alternative_function::call_unused(Component const & component,mpl::true_) const
```

AST · строки 148–156

```
151 Возвращает call(component, mpl::and_< spirit::traits::not_is_variant<Attribute, qi::domain>, spirit::traits::not_is_optional<Attribute, qi::domain> >())
```

<a id="sym-1750781"></a>

## boost::spirit::qi::detail::alternative_function::call_unused

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 159 · function

```
bool boost::spirit::qi::detail::alternative_function::call_unused(Component const & component,mpl::false_) const
```

Возвращает результат component.parse с аргументами first, last, context, skipper, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает component.parse(first, last, context, skipper, unused)
```

<a id="sym-1750782"></a>

## boost::spirit::qi::detail::alternative_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 165 · function

```
bool boost::spirit::qi::detail::alternative_function::operator ()(Component const & component) const
```

AST · строки 165–173

```
168 Операция — typedef typename traits::not_is_unused< typename traits::attribute_of<Component, Context, Iterator>::type >::type predicate;
172 Возвращает call_unused(component, predicate())
```

<a id="sym-1750783"></a>

## boost::spirit::qi::detail::alternative_function::alternative_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 185 · function

```
boost::spirit::qi::detail::alternative_function::alternative_function(Iterator & first_,Iterator const & last_,Context & context_,Skipper const & skipper_,unused_type)
```

AST · строки 185–190

```
188 Инициализирует — : first(first_), last(last_), context(context_), skipper(skipper_)
189 Пустое тело функции.
```

<a id="sym-1750784"></a>

## boost::spirit::qi::detail::alternative_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/alternative_function.hpp, строка 193 · function

```
bool boost::spirit::qi::detail::alternative_function::operator ()(Component const & component) const
```

Возвращает результат component.parse с аргументами first, last, context, skipper, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–198

```
196 Возвращает component.parse(first, last, context, skipper, unused)
```

<a id="sym-1750785"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 50 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,Attribute & attr,mpl::false_)
```

AST · строки 50–58

```
52 Если (traits::is_empty(attr))
53   Записывает в attr значение Attribute(first, last)
54 Иначе
55   Цикл — for (Iterator i = first; i != last; ++i)
56     Вызывает push_back(attr, *i)
```

<a id="sym-1750786"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 63 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,Attribute & attr,mpl::true_)
```

AST · строки 63–67

```
65 Объявляет — typename Attribute::value_type rng(first, last);
66 Вызывает push_back(attr, rng)
```

<a id="sym-1750787"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 70 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,Attribute & attr)
```

AST · строки 70–73

```
72 Вызывает call(first, last, attr, detail::is_container_of_ranges<Attribute>())
```

<a id="sym-1750788"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 81 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,reference_wrapper<Attribute> attr)
```

AST · строки 81–90

```
84 Если (traits::is_empty(attr))
85   Записывает в attr значение Attribute(first, last)
86 Иначе
87   Цикл — for (Iterator i = first; i != last; ++i)
88     Вызывает push_back(attr, *i)
```

<a id="sym-1750789"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 98 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,boost::optional<Attribute> & attr)
```

AST · строки 98–104

```
101 Объявляет — Attribute val;
102 Вызывает assign_to(first, last, val)
103 Записывает в attr значение val
```

<a id="sym-1750790"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 112 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,iterator_range<Iterator> & attr)
```

AST · строки 112–116

```
115 Записывает в attr значение iterator_range<Iterator>(first, last)
```

<a id="sym-1750791"></a>

## boost::spirit::traits::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 121 · function

```
void boost::spirit::traits::assign_to(Iterator const & first,Iterator const & last,Attribute & attr)
```

AST · строки 121–125

```
123 Вызывает assign_to_attribute_from_iterators<Attribute, Iterator>:: call(first, last, attr)
```

<a id="sym-1750792"></a>

## boost::spirit::traits::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 129 · function

```
void boost::spirit::traits::assign_to(Iterator const &,Iterator const &,unused_type)
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-1750793"></a>

## boost::spirit::traits::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 135 · prototype

```
void boost::spirit::traits::assign_to(T const & val,Attribute & attr)
```

[Разбор связанной реализации](symbols-1751.md#sym-1750816)

<a id="sym-1750794"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 151 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(T_ const & val,Attribute & attr,mpl::false_)
```

AST · строки 151–154

```
153 Записывает в attr значение static_cast<Attribute>(val)
```

<a id="sym-1750795"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 161 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(T_ const & val,Attribute & attr,mpl::true_)
```

AST · строки 161–166

```
163 Операция — typedef typename fusion::result_of::value_at_c<Attribute, 0>::type element_type;
165 Записывает в fusion::at_c<0>(attr) значение static_cast<element_type>(val)
```

<a id="sym-1750796"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 169 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(T const & val,Attribute & attr)
```

AST · строки 169–172

```
171 Вызывает call(val, attr, is_one_element_sequence())
```

<a id="sym-1750797"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 179 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(Attribute const & val,Attribute & attr)
```

Выполняет присваивание attr из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в attr значение val
```

<a id="sym-1750798"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 190 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(reference_wrapper<T> const & val,Attribute & attr)
```

AST · строки 190–193

```
192 Вызывает assign_to(val.get(), attr)
```

<a id="sym-1750799"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 201 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(boost::optional<T> const & val,Attribute & attr)
```

AST · строки 201–204

```
203 Вызывает assign_to(val.get(), attr)
```

<a id="sym-1750800"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 211 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(T const & val,typename fusion::extension::adt_attribute_proxy<Attribute,N,Const> & attr)
```

Выполняет присваивание attr из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–214

```
213 Записывает в attr значение val
```

<a id="sym-1750801"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 236 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(T const & val,Attribute & attr)
```

Передаёт управление fusion::copy с аргументами val, attr. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает fusion::copy(val, attr)
```

<a id="sym-1750802"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 248 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(T_ const & val,Attribute & attr,mpl::false_,mpl::false_)
```

Передаёт управление traits::push_back с аргументами attr, val. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает traits::push_back(attr, val)
```

<a id="sym-1750803"></a>

## boost::spirit::traits::assign_to_container_from_value::append_to_container_not_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 257 · function

```
void boost::spirit::traits::assign_to_container_from_value::append_to_container_not_string(T_ const & val,Attribute & attr,mpl::true_)
```

Передаёт управление traits::push_back с аргументами attr, val. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает traits::push_back(attr, val)
```

<a id="sym-1750804"></a>

## boost::spirit::traits::assign_to_container_from_value::append_to_container_not_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 265 · function

```
void boost::spirit::traits::assign_to_container_from_value::append_to_container_not_string(T_ const & val,Attribute & attr,mpl::false_)
```

AST · строки 265–273

```
267 Операция — typedef typename traits::container_iterator<T_ const>::type iterator_type;
270 Объявляет — iterator_type end = traits::end(val);
271 Цикл — for (iterator_type i = traits::begin(val); i != end; traits::next(i))
272   Вызывает traits::push_back(attr, traits::deref(i))
```

<a id="sym-1750805"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 277 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(T_ const & val,Attribute & attr,mpl::true_,mpl::false_)
```

AST · строки 277–283

```
279 Операция — typedef typename container_value<Attribute>::type value_type;
280 Операция — typedef typename is_convertible<T, value_type>::type is_value_type;
282 Вызывает append_to_container_not_string(val, attr, is_value_type())
```

<a id="sym-1750806"></a>

## boost::spirit::traits::assign_to_container_from_value::append_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 288 · function

```
void boost::spirit::traits::assign_to_container_from_value::append_to_string(Attribute & attr,Iterator begin,Iterator end)
```

AST · строки 288–292

```
290 Цикл — for (Iterator i = begin; i != end; ++i)
291   Вызывает traits::push_back(attr, *i)
```

<a id="sym-1750807"></a>

## boost::spirit::traits::assign_to_container_from_value::append_to_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 296 · function

```
void boost::spirit::traits::assign_to_container_from_value::append_to_container(T_ const & val,Attribute & attr,mpl::false_)
```

AST · строки 296–302

```
298 Операция — typedef typename char_type_of<T_>::type char_type;
300 Вызывает append_to_string(attr, traits::get_begin<char_type>(val) , traits::get_end<char_type>(val))
```

<a id="sym-1750808"></a>

## boost::spirit::traits::assign_to_container_from_value::append_to_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 306 · function

```
void boost::spirit::traits::assign_to_container_from_value::append_to_container(T_ const & val,Attribute & attr,mpl::true_)
```

Передаёт управление traits::push_back с аргументами attr, val. Сам вызов записан как отдельная инструкция.

AST · строки 306–309

```
308 Вызывает traits::push_back(attr, val)
```

<a id="sym-1750809"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 312 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(T_ const & val,Attribute & attr,Pred,mpl::true_)
```

AST · строки 312–318

```
314 Операция — typedef typename container_value<Attribute>::type value_type;
315 Операция — typedef typename is_convertible<T, value_type>::type is_value_type;
317 Вызывает append_to_container(val, attr, is_value_type())
```

<a id="sym-1750810"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 321 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(T const & val,Attribute & attr)
```

AST · строки 321–327

```
323 Операция — typedef typename traits::is_container<T>::type is_container;
324 Операция — typedef typename traits::is_string<T>::type is_string;
326 Вызывает call(val, attr, is_container(), is_string())
```

<a id="sym-1750811"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 334 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(Attribute const & val,Attribute & attr)
```

Выполняет присваивание attr из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–337

```
336 Записывает в attr значение val
```

<a id="sym-1750812"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 345 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(boost::optional<T> const & val,Attribute & attr)
```

AST · строки 345–348

```
347 Вызывает assign_to(val.get(), attr)
```

<a id="sym-1750813"></a>

## boost::spirit::traits::assign_to_container_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 356 · function

```
void boost::spirit::traits::assign_to_container_from_value::call(reference_wrapper<T> const & val,Attribute & attr)
```

AST · строки 356–359

```
358 Вызывает assign_to(val.get(), attr)
```

<a id="sym-1750814"></a>

## boost::spirit::traits::detail::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 368 · function

```
void boost::spirit::traits::detail::assign_to(T const & val,Attribute & attr,mpl::false_)
```

AST · строки 368–371

```
370 Вызывает assign_to_attribute_from_value<Attribute, T>::call(val, attr)
```

<a id="sym-1750815"></a>

## boost::spirit::traits::detail::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 377 · function

```
void boost::spirit::traits::detail::assign_to(T const & val,Attribute & attr,mpl::true_)
```

AST · строки 377–380

```
379 Вызывает assign_to_container_from_value<Attribute, T>::call(val, attr)
```

<a id="sym-1750816"></a>

## boost::spirit::traits::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 385 · function

```
void boost::spirit::traits::assign_to(T const & val,Attribute & attr)
```

AST · строки 385–394

```
387 Операция — typedef typename mpl::and_< traits::is_container<Attribute> , traits::not_is_variant<Attribute> , traits::not_is_optional<Attribute> >::type is_not_wrapped_container;
393 Вызывает detail::assign_to(val, attr, is_not_wrapped_container())
```

<a id="sym-1750817"></a>

## boost::spirit::traits::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/assign_to.hpp, строка 398 · function

```
void boost::spirit::traits::assign_to(T const &,unused_type)
```

AST · строки 398–400

```
399 Пустое тело функции.
```

<a id="sym-1750818"></a>

## boost::spirit::qi::default_transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 23 · function

```
Transformed boost::spirit::qi::default_transform_attribute::pre(Exposed &)
```

Возвращает результат Transformed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает Transformed()
```

<a id="sym-1750819"></a>

## boost::spirit::qi::default_transform_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 25 · function

```
void boost::spirit::qi::default_transform_attribute::post(Exposed & val,Transformed const & attr)
```

Передаёт управление traits::assign_to с аргументами attr, val. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает traits::assign_to(attr, val)
```

<a id="sym-1750820"></a>

## boost::spirit::qi::default_transform_attribute::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 31 · function

```
void boost::spirit::qi::default_transform_attribute::fail(Exposed &)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1750821"></a>

## boost::spirit::qi::default_transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 39 · function

```
Attribute & boost::spirit::qi::default_transform_attribute::pre(Attribute & val)
```

Границы Ctags · строки 39–39

```
39 Возвращает val
```

<a id="sym-1750822"></a>

## boost::spirit::qi::default_transform_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 40 · function

```
void boost::spirit::qi::default_transform_attribute::post(Attribute &,Attribute const &)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1750823"></a>

## boost::spirit::qi::default_transform_attribute::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 41 · function

```
void boost::spirit::qi::default_transform_attribute::fail(Attribute &)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1750824"></a>

## boost::spirit::qi::proxy_transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 49 · function

```
Transformed boost::spirit::qi::proxy_transform_attribute::pre(Exposed & val)
```

Возвращает результат Transformed с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Transformed(val)
```

<a id="sym-1750825"></a>

## boost::spirit::qi::proxy_transform_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 50 · function

```
void boost::spirit::qi::proxy_transform_attribute::post(Exposed &,Transformed const &)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1750826"></a>

## boost::spirit::qi::proxy_transform_attribute::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 53 · function

```
void boost::spirit::qi::proxy_transform_attribute::fail(Exposed &)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1750827"></a>

## boost::spirit::qi::proxy_transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 61 · function

```
Attribute & boost::spirit::qi::proxy_transform_attribute::pre(Attribute & val)
```

Границы Ctags · строки 61–61

```
61 Возвращает val
```

<a id="sym-1750828"></a>

## boost::spirit::qi::proxy_transform_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 62 · function

```
void boost::spirit::qi::proxy_transform_attribute::post(Attribute &,Attribute const &)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1750829"></a>

## boost::spirit::qi::proxy_transform_attribute::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 63 · function

```
void boost::spirit::qi::proxy_transform_attribute::fail(Attribute &)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1750830"></a>

## boost::spirit::qi::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 84 · function

```
Transformed & boost::spirit::qi::transform_attribute::pre(boost::optional<Exposed> & val)
```

Границы Ctags · строки 84–89

```
86 Если (!val)
87   Записывает в val значение Transformed()
88 Возвращает boost::get<Transformed>(val)
```

<a id="sym-1750831"></a>

## boost::spirit::qi::transform_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 90 · function

```
void boost::spirit::qi::transform_attribute::post(boost::optional<Exposed> &,Transformed const &)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1750832"></a>

## boost::spirit::qi::transform_attribute::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 91 · function

```
void boost::spirit::qi::transform_attribute::fail(boost::optional<Exposed> & val)
```

Выполняет присваивание val из none. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–94

```
93 Записывает в val значение none
```

<a id="sym-1750833"></a>

## boost::spirit::qi::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 102 · function

```
unused_type boost::spirit::qi::transform_attribute::pre(unused_type)
```

AST · строки 102–102

```
102 Возвращает unused
```

<a id="sym-1750834"></a>

## boost::spirit::qi::transform_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 103 · function

```
void boost::spirit::qi::transform_attribute::post(unused_type,unused_type)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1750835"></a>

## boost::spirit::qi::transform_attribute::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/attributes.hpp, строка 104 · function

```
void boost::spirit::qi::transform_attribute::fail(unused_type)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1750836"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 30 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const &,char & attr)
```

AST · строки 30–33

```
32 Записывает в attr значение *first
```

<a id="sym-1750837"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 40 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const &,signed char & attr)
```

AST · строки 40–43

```
42 Записывает в attr значение *first
```

<a id="sym-1750838"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 50 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const &,unsigned char & attr)
```

AST · строки 50–53

```
52 Записывает в attr значение *first
```

<a id="sym-1750839"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 61 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const &,wchar_t & attr)
```

AST · строки 61–64

```
63 Записывает в attr значение *first
```

<a id="sym-1750840"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 73 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const &,unsigned short & attr)
```

AST · строки 73–76

```
75 Записывает в attr значение *first
```

<a id="sym-1750841"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 84 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,bool & attr)
```

AST · строки 84–88

```
86 Объявляет — Iterator first_ = first;
87 Вызывает qi::parse(first_, last, bool_type(), attr)
```

<a id="sym-1750842"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 95 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,short & attr)
```

AST · строки 95–99

```
97 Объявляет — Iterator first_ = first;
98 Вызывает qi::parse(first_, last, short_type(), attr)
```

<a id="sym-1750843"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 106 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,int & attr)
```

AST · строки 106–110

```
108 Объявляет — Iterator first_ = first;
109 Вызывает qi::parse(first_, last, int_type(), attr)
```

<a id="sym-1750844"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 116 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,unsigned int & attr)
```

AST · строки 116–120

```
118 Объявляет — Iterator first_ = first;
119 Вызывает qi::parse(first_, last, uint_type(), attr)
```

<a id="sym-1750845"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 127 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,long & attr)
```

AST · строки 127–131

```
129 Объявляет — Iterator first_ = first;
130 Вызывает qi::parse(first_, last, long_type(), attr)
```

<a id="sym-1750846"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 137 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,unsigned long & attr)
```

AST · строки 137–141

```
139 Объявляет — Iterator first_ = first;
140 Вызывает qi::parse(first_, last, ulong_type(), attr)
```

<a id="sym-1750847"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 149 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,boost::long_long_type & attr)
```

AST · строки 149–153

```
151 Объявляет — Iterator first_ = first;
152 Вызывает qi::parse(first_, last, long_long_type(), attr)
```

<a id="sym-1750848"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 159 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,boost::ulong_long_type & attr)
```

AST · строки 159–163

```
161 Объявляет — Iterator first_ = first;
162 Вызывает qi::parse(first_, last, ulong_long_type(), attr)
```

<a id="sym-1750849"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 171 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,float & attr)
```

AST · строки 171–175

```
173 Объявляет — Iterator first_ = first;
174 Вызывает qi::parse(first_, last, float_type(), attr)
```

<a id="sym-1750850"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 182 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,double & attr)
```

AST · строки 182–186

```
184 Объявляет — Iterator first_ = first;
185 Вызывает qi::parse(first_, last, double_type(), attr)
```

<a id="sym-1750851"></a>

## boost::spirit::traits::assign_to_attribute_from_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/construct.hpp, строка 193 · function

```
void boost::spirit::traits::assign_to_attribute_from_iterators::call(Iterator const & first,Iterator const & last,long double & attr)
```

AST · строки 193–197

```
195 Объявляет — Iterator first_ = first;
196 Вызывает qi::parse(first_, last, long_double_type(), attr)
```

<a id="sym-1750852"></a>

## boost::spirit::qi::detail::expect_function::expect_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/expect_function.hpp, строка 32 · function

```
boost::spirit::qi::detail::expect_function::expect_function(Iterator & first_,Iterator const & last_,Context & context_,Skipper const & skipper_)
```

AST · строки 32–41

```
35 Инициализирует — : first(first_) , last(last_) , context(context_) , skipper(skipper_) , is_first(true)
40 Пустое тело функции.
```

<a id="sym-1750853"></a>

## boost::spirit::qi::detail::expect_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/expect_function.hpp, строка 44 · function

```
bool boost::spirit::qi::detail::expect_function::operator ()(Component const & component,Attribute & attr) const
```

AST · строки 44–68

```
48 Если (!is_first)
49   Вызывает spirit::traits::clear_queue(first)
54 Если (!component.parse(first, last, context, skipper, attr))
56   Если (is_first)
58     Записывает в is_first значение false
59     Возвращает true
61   Вызывает boost::throw_exception(Exception(first, last, component.what(context)))
62   Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
63     Возвращает true
66 Записывает в is_first значение false
67 Возвращает false
```

<a id="sym-1750854"></a>

## boost::spirit::qi::detail::expect_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/expect_function.hpp, строка 71 · function

```
bool boost::spirit::qi::detail::expect_function::operator ()(Component const & component) const
```

AST · строки 71–95

```
75 Если (!is_first)
76   Вызывает spirit::traits::clear_queue(first)
81 Если (!component.parse(first, last, context, skipper, unused))
83   Если (is_first)
85     Записывает в is_first значение false
86     Возвращает true
88   Вызывает boost::throw_exception(Exception(first, last, component.what(context)))
89   Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
90     Возвращает false
93 Записывает в is_first значение false
94 Возвращает false
```

<a id="sym-1750855"></a>

## boost::spirit::qi::expectation_failure::expectation_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/expectation_failure.hpp, строка 23 · function

```
boost::spirit::qi::expectation_failure::expectation_failure(Iterator first_,Iterator last_,info const & what)
```

AST · строки 23–26

```
24 Инициализирует — : std::runtime_error("boost::spirit::qi::expectation_failure") , first(first_), last(last_), what_(what)
26 Пустое тело функции.
```

<a id="sym-1750856"></a>

## boost::spirit::qi::expectation_failure::~expectation_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/expectation_failure.hpp, строка 27 · function

```
boost::spirit::qi::expectation_failure::~expectation_failure()
```

Границы Ctags · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1750857"></a>

## boost::spirit::qi::detail::fail_function::fail_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/fail_function.hpp, строка 28 · function

```
boost::spirit::qi::detail::fail_function::fail_function(Iterator & first_,Iterator const & last_,Context & context_,Skipper const & skipper_)
```

AST · строки 28–36

```
31 Инициализирует — : first(first_) , last(last_) , context(context_) , skipper(skipper_)
35 Пустое тело функции.
```

<a id="sym-1750858"></a>

## boost::spirit::qi::detail::fail_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/fail_function.hpp, строка 39 · function

```
bool boost::spirit::qi::detail::fail_function::operator ()(Component const & component,Attribute & attr) const
```

AST · строки 39–43

```
42 Возвращает !component.parse(first, last, context, skipper, attr)
```

<a id="sym-1750859"></a>

## boost::spirit::qi::detail::fail_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/fail_function.hpp, строка 46 · function

```
bool boost::spirit::qi::detail::fail_function::operator ()(Component const & component) const
```

AST · строки 46–50

```
49 Возвращает !component.parse(first, last, context, skipper, unused)
```

<a id="sym-1750860"></a>

## boost::spirit::qi::detail::parse_impl::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/parse.hpp, строка 32 · prototype

```
boost::spirit::qi::detail::parse_impl::BOOST_SPIRIT_ASSERT_MATCH(qi::domain,Expr)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
Report invalid expression error as early as possible.
If you got an error_invalid_expression error message here,
then the expression (expr) is not a valid spirit qi expression.
Did you intend to use the auto_ facilities while forgetting to
#include <boost/spirit/include/qi_auto.hpp>?
```

<a id="sym-1750861"></a>

## boost::spirit::qi::detail::parse_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/parse.hpp, строка 40 · function

```
bool boost::spirit::qi::detail::parse_impl::call(Iterator & first,Iterator last,Expr const & expr)
```

AST · строки 40–47

```
45 Возвращает compile<qi::domain>(expr).parse( first, last, unused, unused, unused)
```

<a id="sym-1750862"></a>

## boost::spirit::qi::detail::phrase_parse_impl::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/parse.hpp, строка 59 · prototype

```
boost::spirit::qi::detail::phrase_parse_impl::BOOST_SPIRIT_ASSERT_MATCH(qi::domain,Expr)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
Report invalid expression error as early as possible.
If you got an error_invalid_expression error message here,
then the expression (expr) is not a valid spirit qi expression.
Did you intend to use the auto_ facilities while forgetting to
#include <boost/spirit/include/qi_auto.hpp>?
```

<a id="sym-1750863"></a>

## boost::spirit::qi::detail::phrase_parse_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/parse.hpp, строка 67 · function

```
bool boost::spirit::qi::detail::phrase_parse_impl::call(Iterator & first,Iterator last,Expr const & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip)
```

AST · строки 67–91

```
77 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Skipper)
79 Операция — typedef typename result_of::compile<qi::domain, Skipper>::type skipper_type;
82 Объявляет — skipper_type const skipper_ = compile<qi::domain>(skipper);
84 Если (!compile<qi::domain>(expr).parse( first, last, unused, skipper_, unused))
86   Возвращает false
88 Если (post_skip == skip_flag::postskip)
89   Вызывает qi::skip_over(first, last, skipper_)
90 Возвращает true
```

<a id="sym-1750864"></a>

## boost::spirit::qi::detail::parse_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/parse_auto.hpp, строка 32 · function

```
bool boost::spirit::qi::detail::parse_impl::call(Iterator & first,Iterator last,Expr & expr)
```

AST · строки 32–35

```
34 Возвращает qi::parse(first, last, create_parser<Expr>(), expr)
```

<a id="sym-1750865"></a>

## boost::spirit::qi::detail::parse_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/parse_auto.hpp, строка 38 · function

```
bool boost::spirit::qi::detail::parse_impl::call(Iterator & first,Iterator last,Expr const & expr)
```

AST · строки 38–42

```
40 Возвращает qi::parse(first, last, create_parser<Expr>() , const_cast<Expr&>(expr))
```

<a id="sym-1750866"></a>

## boost::spirit::qi::detail::phrase_parse_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/parse_auto.hpp, строка 55 · function

```
bool boost::spirit::qi::detail::phrase_parse_impl::call(Iterator & first,Iterator last,Expr & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip)
```

AST · строки 55–60

```
58 Возвращает qi::phrase_parse(first, last, create_parser<Expr>() , skipper, post_skip, expr)
```

<a id="sym-1750867"></a>

## boost::spirit::qi::detail::phrase_parse_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/parse_auto.hpp, строка 63 · function

```
bool boost::spirit::qi::detail::phrase_parse_impl::call(Iterator & first,Iterator last,Expr const & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip)
```

AST · строки 63–68

```
66 Возвращает qi::phrase_parse(first, last, create_parser<Expr>() , skipper, post_skip, const_cast<Expr&>(expr))
```

<a id="sym-1750868"></a>

## boost::spirit::qi::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/parse_auto.hpp, строка 77 · function

```
bool boost::spirit::qi::parse(Iterator & first,Iterator last,Expr & expr)
```

AST · строки 77–89

```
86 Вызывает BOOST_CONCEPT_ASSERT((ForwardIterator<Iterator>))
88 Возвращает detail::parse_impl<Expr>::call(first, last, expr)
```

<a id="sym-1750869"></a>

## boost::spirit::qi::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/parse_auto.hpp, строка 94 · function

```
bool boost::spirit::qi::phrase_parse(Iterator & first,Iterator last,Expr & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip=skip_flag::postskip)
```

AST · строки 94–109

```
105 Вызывает BOOST_CONCEPT_ASSERT((ForwardIterator<Iterator>))
107 Возвращает detail::phrase_parse_impl<Expr>::call( first, last, expr, skipper, post_skip)
```

<a id="sym-1750870"></a>

## boost::spirit::qi::detail::pass_container::pass_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_container.hpp, строка 274 · function

```
boost::spirit::qi::detail::pass_container::pass_container(F const & f_,Attr & attr_)
```

AST · строки 274–275

```
275 Инициализирует — : f(f_), attr(attr_)
275 Пустое тело функции.
```

<a id="sym-1750871"></a>

## boost::spirit::qi::detail::pass_container::dispatch_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_container.hpp, строка 280 · function

```
bool boost::spirit::qi::detail::pass_container::dispatch_container(Component const & component,mpl::false_) const
```

AST с фрагментами · строки 280–296

```
283 Объявляет — typename traits::container_value<Attr>::type val = typename traits::container_value<Attr>::type();
286 Объявляет — iterator_type save = f.first;
287 Объявляет — bool r = f(component, val);
288 Если (!r)
291   Записывает в r значение !traits::push_back(attr, val)
292   Если (r)
293     Записывает в f.first значение save
295 Возвращает r
```

<a id="sym-1750872"></a>

## boost::spirit::qi::detail::pass_container::dispatch_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_container.hpp, строка 302 · function

```
bool boost::spirit::qi::detail::pass_container::dispatch_container(Component const & component,mpl::true_) const
```

Возвращает результат f с аргументами component, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает f(component, attr)
```

<a id="sym-1750873"></a>

## boost::spirit::qi::detail::pass_container::dispatch_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_container.hpp, строка 311 · function

```
bool boost::spirit::qi::detail::pass_container::dispatch_attribute(Component const & component,mpl::false_) const
```

Возвращает результат f с аргументами component, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает f(component, unused)
```

<a id="sym-1750874"></a>

## boost::spirit::qi::detail::pass_container::dispatch_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_container.hpp, строка 318 · function

```
bool boost::spirit::qi::detail::pass_container::dispatch_attribute(Component const & component,mpl::true_) const
```

AST · строки 318–336

```
320 Операция — typedef typename traits::container_value<Attr>::type value_type;
321 Операция — typedef typename traits::attribute_of< Component, context_type, iterator_type>::type rhs_attribute;
328 Операция — typedef mpl::and_< traits::handles_container< Component, Attr, context_type, iterator_type> , traits::pass_through_container< Attr, value_type, rhs_attribute, Sequence, qi::domain> > predicate;
335 Возвращает dispatch_container(component, predicate())
```

<a id="sym-1750875"></a>

## boost::spirit::qi::detail::pass_container::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_container.hpp, строка 341 · function

```
bool boost::spirit::qi::detail::pass_container::operator ()(Component const & component) const
```

AST · строки 341–356

```
346 Операция — typedef typename traits::not_is_unused< typename traits::attribute_of< Component, context_type, iterator_type >::type >::type predicate;
353 Вызывает traits::make_container(attr)
355 Возвращает dispatch_attribute(component, predicate())
```

<a id="sym-1750876"></a>

## boost::spirit::qi::detail::make_pass_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_container.hpp, строка 370 · function

```
pass_container<F,Attr,mpl::false_> boost::spirit::qi::detail::make_pass_container(F const & f,Attr & attr)
```

AST · строки 370–373

```
372 Возвращает pass_container<F, Attr, mpl::false_>(f, attr)
```

<a id="sym-1750877"></a>

## boost::spirit::qi::detail::make_sequence_pass_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_container.hpp, строка 378 · function

```
pass_container<F,Attr,mpl::true_> boost::spirit::qi::detail::make_sequence_pass_container(F const & f,Attr & attr)
```

AST · строки 378–381

```
380 Возвращает pass_container<F, Attr, mpl::true_>(f, attr)
```

<a id="sym-1750878"></a>

## boost::spirit::qi::detail::pass_function::pass_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_function.hpp, строка 26 · function

```
boost::spirit::qi::detail::pass_function::pass_function(Iterator & first_,Iterator const & last_,Context & context_,Skipper const & skipper_)
```

AST · строки 26–34

```
29 Инициализирует — : first(first_) , last(last_) , context(context_) , skipper(skipper_)
33 Пустое тело функции.
```

<a id="sym-1750879"></a>

## boost::spirit::qi::detail::pass_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_function.hpp, строка 37 · function

```
bool boost::spirit::qi::detail::pass_function::operator ()(Component const & component,Attribute & attr)
```

Возвращает результат component.parse с аргументами first, last, context, skipper, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–41

```
40 Возвращает component.parse(first, last, context, skipper, attr)
```

<a id="sym-1750880"></a>

## boost::spirit::qi::detail::pass_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_function.hpp, строка 44 · function

```
bool boost::spirit::qi::detail::pass_function::operator ()(Component const & component,boost::optional<Attribute> & attr)
```

AST · строки 44–54

```
47 Объявляет — Attribute val;
48 Если (component.parse(first, last, context, skipper, val))
50   Записывает в attr значение val
51   Возвращает true
53 Возвращает false
```

<a id="sym-1750881"></a>

## boost::spirit::qi::detail::pass_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/pass_function.hpp, строка 57 · function

```
bool boost::spirit::qi::detail::pass_function::operator ()(Component const & component)
```

Возвращает результат component.parse с аргументами first, last, context, skipper, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–61

```
60 Возвращает component.parse(first, last, context, skipper, unused)
```

<a id="sym-1750882"></a>

## boost::spirit::qi::detail::permute_function::permute_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/permute_function.hpp, строка 26 · function

```
boost::spirit::qi::detail::permute_function::permute_function(Iterator & first_,Iterator const & last_,Context & context_,Skipper const & skipper_)
```

AST · строки 26–34

```
29 Инициализирует — : first(first_) , last(last_) , context(context_) , skipper(skipper_)
33 Пустое тело функции.
```

<a id="sym-1750883"></a>

## boost::spirit::qi::detail::permute_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/permute_function.hpp, строка 37 · function

```
bool boost::spirit::qi::detail::permute_function::operator ()(Component const & component,Attribute & attr)
```

AST · строки 37–48

```
40 Если (!*taken && component.parse(first, last, context, skipper, attr))
42   Записывает в *taken значение true
43   Операция — ++taken
44   Возвращает true
46 Операция — ++taken
47 Возвращает false
```

<a id="sym-1750884"></a>

## boost::spirit::qi::detail::permute_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/permute_function.hpp, строка 51 · function

```
bool boost::spirit::qi::detail::permute_function::operator ()(Component const & component)
```

AST · строки 51–62

```
54 Если (!*taken && component.parse(first, last, context, skipper, unused))
56   Записывает в *taken значение true
57   Операция — ++taken
58   Возвращает true
60 Операция — ++taken
61 Возвращает false
```

<a id="sym-1750885"></a>

## boost::spirit::qi::detail::string_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/string_parse.hpp, строка 19 · function

```
bool boost::spirit::qi::detail::string_parse(Char const * str,Iterator & first,Iterator const & last,Attribute & attr)
```

AST · строки 19–36

```
23 Объявляет — Iterator i = first;
24 Объявляет — Char ch = *str;
26 Цикл — for (; !!ch; ++i)
28   Если (i == last || (ch != *i))
29     Возвращает false
30   Записывает в ch значение *++str
33 Вызывает spirit::traits::assign_to(first, i, attr)
34 Записывает в first значение i
35 Возвращает true
```

<a id="sym-1750886"></a>

## boost::spirit::qi::detail::string_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/string_parse.hpp, строка 39 · function

```
bool boost::spirit::qi::detail::string_parse(String const & str,Iterator & first,Iterator const & last,Attribute & attr)
```

AST · строки 39–53

```
43 Объявляет — Iterator i = first;
44 Объявляет — typename String::const_iterator stri = str.begin();
45 Объявляет — typename String::const_iterator str_last = str.end();
47 Цикл — for (; stri != str_last; ++stri, ++i)
48   Если (i == last || (*stri != *i))
49     Возвращает false
50 Вызывает spirit::traits::assign_to(first, i, attr)
51 Записывает в first значение i
52 Возвращает true
```

<a id="sym-1750887"></a>

## boost::spirit::qi::detail::string_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/string_parse.hpp, строка 56 · function

```
bool boost::spirit::qi::detail::string_parse(Char const * uc_i,Char const * lc_i,Iterator & first,Iterator const & last,Attribute & attr)
```

AST · строки 56–68

```
60 Объявляет — Iterator i = first;
62 Цикл — for (; *uc_i && *lc_i; ++uc_i, ++lc_i, ++i)
63   Если (i == last || ((*uc_i != *i) && (*lc_i != *i)))
64     Возвращает false
65 Вызывает spirit::traits::assign_to(first, i, attr)
66 Записывает в first значение i
67 Возвращает true
```

<a id="sym-1750888"></a>

## boost::spirit::qi::detail::string_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/string_parse.hpp, строка 71 · function

```
bool boost::spirit::qi::detail::string_parse(String const & ucstr,String const & lcstr,Iterator & first,Iterator const & last,Attribute & attr)
```

AST · строки 71–86

```
75 Объявляет — typename String::const_iterator uc_i = ucstr.begin();
76 Объявляет — typename String::const_iterator uc_last = ucstr.end();
77 Объявляет — typename String::const_iterator lc_i = lcstr.begin();
78 Объявляет — Iterator i = first;
80 Цикл — for (; uc_i != uc_last; ++uc_i, ++lc_i, ++i)
81   Если (i == last || ((*uc_i != *i) && (*lc_i != *i)))
82     Возвращает false
83 Вызывает spirit::traits::assign_to(first, i, attr)
84 Записывает в first значение i
85 Возвращает true
```

<a id="sym-1750889"></a>

## boost::spirit::qi::detail::unused_skipper::unused_skipper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/unused_skipper.hpp, строка 25 · function

```
boost::spirit::qi::detail::unused_skipper::unused_skipper(Skipper const & skipper_)
```

AST · строки 25–26

```
26 Инициализирует — : skipper(skipper_)
26 Пустое тело функции.
```

<a id="sym-1750890"></a>

## boost::spirit::qi::detail::get_skipper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/unused_skipper.hpp, строка 51 · function

```
Skipper const & boost::spirit::qi::detail::get_skipper(unused_skipper<Skipper> const & u)
```

AST · строки 51–54

```
53 Возвращает u.skipper
```

<a id="sym-1750891"></a>

## boost::spirit::qi::detail::get_skipper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/detail/unused_skipper.hpp, строка 59 · function

```
Skipper const & boost::spirit::qi::detail::get_skipper(Skipper const & u)
```

AST · строки 59–62

```
61 Возвращает u
```

<a id="sym-1750892"></a>

## boost::spirit::qi::as_directive::as_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/as.hpp, строка 77 · function

```
boost::spirit::qi::as_directive::as_directive(Subject const & subject_)
```

AST · строки 77–78

```
78 Инициализирует — : subject(subject_)
78 Пустое тело функции.
```

<a id="sym-1750893"></a>

## boost::spirit::qi::as_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/as.hpp, строка 88 · function

```
bool boost::spirit::qi::as_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 88–100

```
91 Объявляет — Iterator i = first;
92 Объявляет — T as_attr;
93 Если (subject.parse(i, last, context, skipper, as_attr))
95   Вызывает spirit::traits::assign_to(as_attr, attr_)
96   Записывает в first значение i
97   Возвращает true
99 Возвращает false
```

<a id="sym-1750894"></a>

## boost::spirit::qi::as_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/as.hpp, строка 103 · function

```
bool boost::spirit::qi::as_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,T & attr_) const
```

AST · строки 103–113

```
106 Объявляет — Iterator i = first;
107 Если (subject.parse(i, last, context, skipper, attr_))
109   Записывает в first значение i
110   Возвращает true
112 Возвращает false
```

<a id="sym-1750895"></a>

## boost::spirit::qi::as_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/as.hpp, строка 116 · function

```
info boost::spirit::qi::as_directive::what(Context & context) const
```

AST · строки 116–119

```
118 Возвращает info("as", subject.what(context))
```

<a id="sym-1750896"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/as.hpp, строка 131 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–135

```
134 Возвращает result_type(subject)
```

<a id="sym-1750897"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/as.hpp, строка 142 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–146

```
145 Возвращает result_type(subject)
```

<a id="sym-1750898"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/as.hpp, строка 153 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–157

```
156 Возвращает result_type(subject)
```

<a id="sym-1750899"></a>

## boost::spirit::qi::expect_directive::expect_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/expect.hpp, строка 51 · function

```
boost::spirit::qi::expect_directive::expect_directive(Subject const & subject_)
```

AST · строки 51–51

```
51 Инициализирует — : subject(subject_)
51 Пустое тело функции.
```

<a id="sym-1750900"></a>

## boost::spirit::qi::expect_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/expect.hpp, строка 55 · function

```
bool boost::spirit::qi::expect_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 55–70

```
59 Операция — typedef expectation_failure<Iterator> exception;
61 Если (!subject.parse(first, last, context, skipper, attr_))
63   Вызывает boost::throw_exception( exception(first, last, subject.what(context)))
65   Ветка препроцессора — #if defined(BOOST_NO_EXCEPTIONS)
66     Возвращает false
69 Возвращает true
```

<a id="sym-1750901"></a>

## boost::spirit::qi::expect_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/expect.hpp, строка 73 · function

```
info boost::spirit::qi::expect_directive::what(Context & context) const
```

AST · строки 73–76

```
75 Возвращает info("expect", subject.what(context))
```

<a id="sym-1750902"></a>

## boost::spirit::qi::make_directive::operator () 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/expect.hpp, строка 89 · function

```
result_type boost::spirit::qi::make_directive::operator () (unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–93

```
92 Возвращает result_type(subject)
```

<a id="sym-1750903"></a>

## boost::spirit::qi::hold_directive::hold_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/hold.hpp, строка 45 · function

```
boost::spirit::qi::hold_directive::hold_directive(Subject const & subject_)
```

AST · строки 45–46

```
46 Инициализирует — : subject(subject_)
46 Пустое тело функции.
```

<a id="sym-1750904"></a>

## boost::spirit::qi::hold_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/hold.hpp, строка 58 · function

```
bool boost::spirit::qi::hold_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 58–68

```
61 Объявляет — Attribute copy(attr_);
62 Если (subject.parse(first, last, context, skipper, copy))
64   Вызывает traits::swap_impl(copy, attr_)
65   Возвращает true
67 Возвращает false
```

<a id="sym-1750905"></a>

## boost::spirit::qi::hold_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/hold.hpp, строка 71 · function

```
info boost::spirit::qi::hold_directive::what(Context & context) const
```

AST · строки 71–75

```
73 Возвращает info("hold", subject.what(context))
```

<a id="sym-1750906"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/hold.hpp, строка 87 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает result_type(subject)
```

<a id="sym-1750907"></a>

## boost::spirit::qi::lexeme_directive::lexeme_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/lexeme.hpp, строка 46 · function

```
boost::spirit::qi::lexeme_directive::lexeme_directive(Subject const & subject_)
```

AST · строки 46–47

```
47 Инициализирует — : subject(subject_)
47 Пустое тело функции.
```

<a id="sym-1750908"></a>

## boost::spirit::qi::lexeme_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/lexeme.hpp, строка 60 · function

```
disable_if<detail::is_unused_skipper<Skipper>,bool>::type boost::spirit::qi::lexeme_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 60–67

```
64 Вызывает qi::skip_over(first, last, skipper)
65 Возвращает subject.parse(first, last, context , detail::unused_skipper<Skipper>(skipper), attr_)
```

<a id="sym-1750909"></a>

## boost::spirit::qi::lexeme_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/lexeme.hpp, строка 71 · function

```
enable_if<detail::is_unused_skipper<Skipper>,bool>::type boost::spirit::qi::lexeme_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

Возвращает результат subject.parse с аргументами first, last, context , skipper, attr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–79

```
77 Возвращает subject.parse(first, last, context , skipper, attr_)
```

<a id="sym-1750910"></a>

## boost::spirit::qi::lexeme_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/lexeme.hpp, строка 82 · function

```
info boost::spirit::qi::lexeme_directive::what(Context & context) const
```

AST · строки 82–86

```
84 Возвращает info("lexeme", subject.what(context))
```

<a id="sym-1750911"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/lexeme.hpp, строка 98 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает result_type(subject)
```

<a id="sym-1750912"></a>

## boost::spirit::qi::matches_directive::matches_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/matches.hpp, строка 47 · function

```
boost::spirit::qi::matches_directive::matches_directive(Subject const & subject_)
```

AST · строки 47–48

```
48 Инициализирует — : subject(subject_)
48 Пустое тело функции.
```

<a id="sym-1750913"></a>

## boost::spirit::qi::matches_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/matches.hpp, строка 58 · function

```
bool boost::spirit::qi::matches_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 58–64

```
61 Объявляет — bool result = subject.parse(first, last, context, skipper, unused);
62 Вызывает spirit::traits::assign_to(result, attr_)
63 Возвращает true
```

<a id="sym-1750914"></a>

## boost::spirit::qi::matches_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/matches.hpp, строка 67 · function

```
info boost::spirit::qi::matches_directive::what(Context & context) const
```

AST · строки 67–70

```
69 Возвращает info("matches", subject.what(context))
```

<a id="sym-1750915"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/matches.hpp, строка 82 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает result_type(subject)
```

<a id="sym-1750916"></a>

## boost::spirit::qi::no_skip_directive::no_skip_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/no_skip.hpp, строка 49 · function

```
boost::spirit::qi::no_skip_directive::no_skip_directive(Subject const & subject_)
```

AST · строки 49–50

```
50 Инициализирует — : subject(subject_)
50 Пустое тело функции.
```

<a id="sym-1750917"></a>

## boost::spirit::qi::no_skip_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/no_skip.hpp, строка 63 · function

```
disable_if<detail::is_unused_skipper<Skipper>,bool>::type boost::spirit::qi::no_skip_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 63–69

```
67 Возвращает subject.parse(first, last, context , detail::unused_skipper<Skipper>(skipper), attr_)
```

<a id="sym-1750918"></a>

## boost::spirit::qi::no_skip_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/no_skip.hpp, строка 73 · function

```
enable_if<detail::is_unused_skipper<Skipper>,bool>::type boost::spirit::qi::no_skip_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

Возвращает результат subject.parse с аргументами first, last, context , skipper, attr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–79

```
77 Возвращает subject.parse(first, last, context , skipper, attr_)
```

<a id="sym-1750919"></a>

## boost::spirit::qi::no_skip_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/no_skip.hpp, строка 82 · function

```
info boost::spirit::qi::no_skip_directive::what(Context & context) const
```

AST · строки 82–86

```
84 Возвращает info("no_skip", subject.what(context))
```

<a id="sym-1750920"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/no_skip.hpp, строка 98 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает result_type(subject)
```

<a id="sym-1750921"></a>

## boost::spirit::qi::omit_directive::omit_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/omit.hpp, строка 48 · function

```
boost::spirit::qi::omit_directive::omit_directive(Subject const & subject_)
```

AST · строки 48–49

```
49 Инициализирует — : subject(subject_)
49 Пустое тело функции.
```

<a id="sym-1750922"></a>

## boost::spirit::qi::omit_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/omit.hpp, строка 59 · function

```
bool boost::spirit::qi::omit_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

Возвращает результат subject.parse с аргументами first, last, context, skipper, attr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–63

```
62 Возвращает subject.parse(first, last, context, skipper, attr_)
```

<a id="sym-1750923"></a>

## boost::spirit::qi::omit_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/omit.hpp, строка 66 · function

```
info boost::spirit::qi::omit_directive::what(Context & context) const
```

AST · строки 66–69

```
68 Возвращает info("omit", subject.what(context))
```

<a id="sym-1750924"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/omit.hpp, строка 81 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает result_type(subject)
```

<a id="sym-1750925"></a>

## boost::spirit::qi::raw_directive::raw_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/raw.hpp, строка 47 · function

```
boost::spirit::qi::raw_directive::raw_directive(Subject const & subject_)
```

AST · строки 47–48

```
48 Инициализирует — : subject(subject_)
48 Пустое тело функции.
```

<a id="sym-1750926"></a>

## boost::spirit::qi::raw_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/raw.hpp, строка 58 · function

```
bool boost::spirit::qi::raw_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 58–70

```
61 Вызывает qi::skip_over(first, last, skipper)
62 Объявляет — Iterator i = first;
63 Если (subject.parse(i, last, context, skipper, unused))
65   Вызывает spirit::traits::assign_to(first, i, attr_)
66   Записывает в first значение i
67   Возвращает true
69 Возвращает false
```

<a id="sym-1750927"></a>

## boost::spirit::qi::raw_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/raw.hpp, строка 73 · function

```
info boost::spirit::qi::raw_directive::what(Context & context) const
```

AST · строки 73–77

```
75 Возвращает info("raw", subject.what(context))
```

<a id="sym-1750928"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/raw.hpp, строка 89 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает result_type(subject)
```

<a id="sym-1750929"></a>

## boost::spirit::qi::exact_iterator::exact_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 88 · function

```
boost::spirit::qi::exact_iterator::exact_iterator(T const exact_)
```

AST · строки 88–89

```
89 Инициализирует — : exact(exact_)
89 Пустое тело функции.
```

<a id="sym-1750930"></a>

## boost::spirit::qi::exact_iterator::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 92 · function

```
T boost::spirit::qi::exact_iterator::start() const
```

AST · строки 92–92

```
92 Возвращает 0
```

<a id="sym-1750931"></a>

## boost::spirit::qi::exact_iterator::got_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 93 · function

```
bool boost::spirit::qi::exact_iterator::got_max(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда exact.

AST · строки 93–93

```
93 Возвращает i >= exact
```

<a id="sym-1750932"></a>

## boost::spirit::qi::exact_iterator::got_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 94 · function

```
bool boost::spirit::qi::exact_iterator::got_min(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда exact.

AST · строки 94–94

```
94 Возвращает i >= exact
```

<a id="sym-1750933"></a>

## boost::spirit::qi::finite_iterator::finite_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 102 · function

```
boost::spirit::qi::finite_iterator::finite_iterator(T const min_,T const max_)
```

AST · строки 102–104

```
103 Инициализирует — : min BOOST_PREVENT_MACRO_SUBSTITUTION (min_) , max BOOST_PREVENT_MACRO_SUBSTITUTION (max_)
104 Пустое тело функции.
```

<a id="sym-1750934"></a>

## boost::spirit::qi::finite_iterator::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 107 · function

```
T boost::spirit::qi::finite_iterator::start() const
```

AST · строки 107–107

```
107 Возвращает 0
```

<a id="sym-1750935"></a>

## boost::spirit::qi::finite_iterator::got_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 108 · function

```
bool boost::spirit::qi::finite_iterator::got_max(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда max.

AST · строки 108–108

```
108 Возвращает i >= max
```

<a id="sym-1750936"></a>

## boost::spirit::qi::finite_iterator::got_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 109 · function

```
bool boost::spirit::qi::finite_iterator::got_min(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда min.

AST · строки 109–109

```
109 Возвращает i >= min
```

<a id="sym-1750937"></a>

## boost::spirit::qi::infinite_iterator::infinite_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 118 · function

```
boost::spirit::qi::infinite_iterator::infinite_iterator(T const min_)
```

AST · строки 118–119

```
119 Инициализирует — : min BOOST_PREVENT_MACRO_SUBSTITUTION (min_)
119 Пустое тело функции.
```

<a id="sym-1750938"></a>

## boost::spirit::qi::infinite_iterator::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 122 · function

```
T boost::spirit::qi::infinite_iterator::start() const
```

AST · строки 122–122

```
122 Возвращает 0
```

<a id="sym-1750939"></a>

## boost::spirit::qi::infinite_iterator::got_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 123 · function

```
bool boost::spirit::qi::infinite_iterator::got_max(T) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-1750940"></a>

## boost::spirit::qi::infinite_iterator::got_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 124 · function

```
bool boost::spirit::qi::infinite_iterator::got_min(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда min.

AST · строки 124–124

```
124 Возвращает i >= min
```

<a id="sym-1750941"></a>

## boost::spirit::qi::repeat_parser::repeat_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 151 · function

```
boost::spirit::qi::repeat_parser::repeat_parser(Subject const & subject_,LoopIter const & iter_)
```

AST · строки 151–152

```
152 Инициализирует — : subject(subject_), iter(iter_)
152 Пустое тело функции.
```

<a id="sym-1750942"></a>

## boost::spirit::qi::repeat_parser::parse_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 155 · function

```
bool boost::spirit::qi::repeat_parser::parse_container(F f) const
```

AST · строки 155–175

```
157 Объявляет — typename LoopIter::type i = iter.start();
158 Цикл — for (/**/; !iter.got_min(i); ++i)
160   Если (f (subject))
161     Возвращает false
165 Объявляет — typename F::iterator_type save = f.f.first;
166 Цикл — for (/**/; !iter.got_max(i); ++i)
168   Если (f (subject))
169     Выходит из ближайшего цикла или switch — break;
170   Записывает в save значение f.f.first
173 Записывает в f.f.first значение save
174 Возвращает true
```

<a id="sym-1750943"></a>

## boost::spirit::qi::repeat_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 179 · function

```
bool boost::spirit::qi::repeat_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 179–196

```
183 Операция — typedef detail::fail_function<Iterator, Context, Skipper> fail_function;
187 Вызывает traits::make_container(attr_)
189 Объявляет — Iterator iter_local = first;
190 Объявляет — fail_function f(iter_local, last, context, skipper);
191 Если (!parse_container(detail::make_pass_container(f, attr_)))
192   Возвращает false
194 Записывает в first значение f.first
195 Возвращает true
```

<a id="sym-1750944"></a>

## boost::spirit::qi::repeat_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 199 · function

```
info boost::spirit::qi::repeat_parser::what(Context & context) const
```

AST · строки 199–202

```
201 Возвращает info("repeat", subject.what(context))
```

<a id="sym-1750945"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 215 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает result_type(subject)
```

<a id="sym-1750946"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 229 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 229–233

```
232 Возвращает result_type(subject, fusion::at_c<0>(term.args))
```

<a id="sym-1750947"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 244 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 244–253

```
247 Возвращает result_type(subject, iterator_type( fusion::at_c<0>(term.args) , fusion::at_c<1>(term.args) ) )
```

<a id="sym-1750948"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/repeat.hpp, строка 265 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 265–269

```
268 Возвращает result_type(subject, fusion::at_c<0>(term.args))
```

<a id="sym-1750949"></a>

## boost::spirit::qi::reskip_parser::reskip_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/skip.hpp, строка 74 · function

```
boost::spirit::qi::reskip_parser::reskip_parser(Subject const & subject_)
```

AST · строки 74–75

```
75 Инициализирует — : subject(subject_)
75 Пустое тело функции.
```

<a id="sym-1750950"></a>

## boost::spirit::qi::reskip_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/skip.hpp, строка 80 · function

```
enable_if<detail::is_unused_skipper<Skipper>,bool>::type boost::spirit::qi::reskip_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & u,Attribute & attr_) const
```

AST · строки 80–86

```
84 Возвращает subject.parse(first, last, context , detail::get_skipper(u), attr_)
```

<a id="sym-1750951"></a>

## boost::spirit::qi::reskip_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/skip.hpp, строка 90 · function

```
disable_if<detail::is_unused_skipper<Skipper>,bool>::type boost::spirit::qi::reskip_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

Возвращает результат subject.parse с аргументами first, last, context , skipper, attr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–96

```
94 Возвращает subject.parse(first, last, context , skipper, attr_)
```

<a id="sym-1750952"></a>

## boost::spirit::qi::reskip_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/skip.hpp, строка 99 · function

```
info boost::spirit::qi::reskip_parser::what(Context & context) const
```

AST · строки 99–102

```
101 Возвращает info("skip", subject.what(context))
```

<a id="sym-1750953"></a>

## boost::spirit::qi::skip_parser::skip_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/skip.hpp, строка 121 · function

```
boost::spirit::qi::skip_parser::skip_parser(Subject const & subject_,Skipper const & skipper_)
```

AST · строки 121–122

```
122 Инициализирует — : subject(subject_), skipper(skipper_)
122 Пустое тело функции.
```

<a id="sym-1750954"></a>

## boost::spirit::qi::skip_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/skip.hpp, строка 126 · function

```
bool boost::spirit::qi::skip_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper_ const &,Attribute & attr_) const
```

Возвращает результат subject.parse с аргументами first, last, context, skipper, attr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–131

```
130 Возвращает subject.parse(first, last, context, skipper, attr_)
```

<a id="sym-1750955"></a>

## boost::spirit::qi::skip_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/skip.hpp, строка 134 · function

```
info boost::spirit::qi::skip_parser::what(Context & context) const
```

AST · строки 134–137

```
136 Возвращает info("skip", subject.what(context))
```

<a id="sym-1750956"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/skip.hpp, строка 150 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает result_type(subject)
```

<a id="sym-1750957"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/directive/skip.hpp, строка 167 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 167–172

```
170 Возвращает result_type(subject , compile<qi::domain>(fusion::at_c<0>(term.args), modifiers))
```

<a id="sym-1750958"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/meta_compiler.hpp, строка 38 · function

```
T_ & boost::spirit::qi::make_primitive::operator ()(T_ & val,unused_type) const
```

Границы Ctags · строки 38–41

```
40 Возвращает val
```

<a id="sym-1750959"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/meta_compiler.hpp, строка 44 · function

```
T_ const & boost::spirit::qi::make_primitive::operator ()(T_ const & val,unused_type) const
```

Границы Ctags · строки 44–47

```
46 Возвращает val
```

<a id="sym-1750960"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/meta_compiler.hpp, строка 59 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Body const & body,unused_type) const
```

AST · строки 59–62

```
61 Возвращает body
```

<a id="sym-1750961"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/meta_compiler.hpp, строка 84 · function

```
result<make_component (Elements,Modifiers)>::type boost::spirit::make_component::operator ()(Elements const & elements,Modifiers const & modifiers) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_META_COMPILER_OCTOBER_16_2008_0347PM)
```

AST · строки 84–88

```
86 Операция — typedef typename remove_const<typename Elements::car_type>::type term;
87 Возвращает qi::make_primitive<term, Modifiers>()(elements.car, modifiers)
```

<a id="sym-1750962"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/meta_compiler.hpp, строка 109 · function

```
result<make_component (Elements,Modifiers)>::type boost::spirit::make_component::operator ()(Elements const & elements,Modifiers const & modifiers) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_META_COMPILER_OCTOBER_16_2008_0347PM)
```

AST · строки 109–113

```
111 Возвращает qi::make_composite<Tag, Elements, Modifiers>()( elements, modifiers)
```

<a id="sym-1750963"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/meta_compiler.hpp, строка 137 · function

```
result<make_component (Elements,Modifiers)>::type boost::spirit::make_component::operator ()(Elements const & elements,Modifiers const & modifiers) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_META_COMPILER_OCTOBER_16_2008_0347PM)
```

AST · строки 137–143

```
139 Возвращает qi::make_composite< typename remove_const<typename Elements::car_type>::type, typename Elements::cdr_type, Modifiers>()(elements.cdr, modifiers)
```

<a id="sym-1750964"></a>

## boost::spirit::make_component::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/meta_compiler.hpp, строка 167 · function

```
result<make_component (Elements,Modifiers)>::type boost::spirit::make_component::operator ()(Elements const & elements,Modifiers const & modifiers) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_META_COMPILER_OCTOBER_16_2008_0347PM)
```

AST · строки 167–173

```
169 Возвращает qi::make_directive< typename remove_const<typename Elements::car_type>::type, typename remove_const<typename Elements::cdr_type::car_type>::type, Modifiers>()(elements.car, elements.cdr.car, modifiers)
```

<a id="sym-1750965"></a>

## boost::spirit::qi::debug_handler::debug_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/debug_handler.hpp, строка 34 · function

```
boost::spirit::qi::debug_handler::debug_handler(function_type subject_,F f_,std::string const & rule_name_)
```

AST · строки 34–42

```
38 Инициализирует — : subject(subject_) , f(f_) , rule_name(rule_name_)
41 Пустое тело функции.
```

<a id="sym-1750966"></a>

## boost::spirit::qi::debug_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/debug_handler.hpp, строка 44 · function

```
bool boost::spirit::qi::debug_handler::operator ()(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper) const
```

AST · строки 44–64

```
48 Вызывает f(first, last, context, pre_parse, rule_name)
49 Защищённый блок — try // subject might throw an exception
51   Если (subject(first, last, context, skipper))
53     Вызывает f(first, last, context, successful_parse, rule_name)
54     Возвращает true
56   Вызывает f(first, last, context, failed_parse, rule_name)
58   Обработчик исключения — catch (expectation_failure<Iterator> const& e)
60     Вызывает f(first, last, context, failed_parse, rule_name)
61     Вызывает boost::throw_exception(e)
63 Возвращает false
```

<a id="sym-1750967"></a>

## boost::spirit::qi::debug

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/debug_handler.hpp, строка 73 · function

```
void boost::spirit::qi::debug(rule<Iterator,T1,T2,T3,T4> & r,F f)
```

AST · строки 73–85

```
75 Операция — typedef rule<Iterator, T1, T2, T3, T4> rule_type;
77 Операция — typedef debug_handler< Iterator , typename rule_type::context_type , typename rule_type::skipper_type , F> debug_handler;
84 Записывает в r.f значение debug_handler(r.f, f, r.name())
```

<a id="sym-1750968"></a>

## boost::spirit::qi::debug

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/debug_handler.hpp, строка 105 · function

```
void boost::spirit::qi::debug(rule<Iterator,T1,T2,T3,T4> & r)
```

AST · строки 105–119

```
107 Операция — typedef rule<Iterator, T1, T2, T3, T4> rule_type;
109 Операция — typedef debug_handler< Iterator , typename rule_type::context_type , typename rule_type::skipper_type , simple_trace> debug_handler;
117 Операция — typedef typename qi::detail::get_simple_trace<Iterator>::type trace;
118 Записывает в r.f значение debug_handler(r.f, trace(), r.name())
```

<a id="sym-1750969"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/detail/fcall.hpp, строка 36 · function

```
lazy_enable_if_c<(params_size==N),proto::terminal<spirit::qi::parameterized_nonterminal<parameterized_subject_type,fusion::vector<BOOST_PP_ENUM_PARAMS (N,A)>>>>::type operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,A,const & f)) const
```

AST · строки 36–48

```
38 Операция — typedef fusion::vector<BOOST_PP_ENUM_PARAMS(N, A)> vector_type;
39 Операция — typedef spirit::qi::parameterized_nonterminal< parameterized_subject_type, vector_type> parameterized_type;
41 Операция — typedef typename proto::terminal<parameterized_type>::type result_type;
43 Возвращает result_type::make( parameterized_type( this->get_parameterized_subject() , fusion::make_vector(BOOST_PP_ENUM_PARAMS(N, f))) )
```

<a id="sym-1750970"></a>

## boost::spirit::qi::parameterized_nonterminal::parameterized_nonterminal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/detail/parameterized.hpp, строка 30 · function

```
boost::spirit::qi::parameterized_nonterminal::parameterized_nonterminal(Subject const & subject,Params const & params_)
```

AST · строки 30–33

```
31 Инициализирует — : ref(subject), params(params_)
32 Пустое тело функции.
```

<a id="sym-1750971"></a>

## boost::spirit::qi::parameterized_nonterminal::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/detail/parameterized.hpp, строка 42 · function

```
bool boost::spirit::qi::parameterized_nonterminal::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 42–49

```
48 Возвращает ref.get().parse(first, last, context, skipper, attr_, params)
```

<a id="sym-1750972"></a>

## boost::spirit::qi::parameterized_nonterminal::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/detail/parameterized.hpp, строка 52 · function

```
info boost::spirit::qi::parameterized_nonterminal::what(Context & context) const
```

AST · строки 52–56

```
55 Возвращает ref.get().what(context)
```

<a id="sym-1750973"></a>

## boost::spirit::qi::detail::parser_binder::parser_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/detail/parser_binder.hpp, строка 24 · function

```
boost::spirit::qi::detail::parser_binder::parser_binder(Parser const & p_)
```

AST · строки 24–25

```
25 Инициализирует — : p(p_)
25 Пустое тело функции.
```

<a id="sym-1750974"></a>

## boost::spirit::qi::detail::parser_binder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/detail/parser_binder.hpp, строка 28 · function

```
bool boost::spirit::qi::detail::parser_binder::call(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,mpl::true_) const
```

Возвращает результат p.parse с аргументами first, last, context, skipper, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–34

```
33 Возвращает p.parse(first, last, context, skipper, unused)
```

<a id="sym-1750975"></a>

## boost::spirit::qi::detail::parser_binder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/detail/parser_binder.hpp, строка 37 · function

```
bool boost::spirit::qi::detail::parser_binder::call(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,mpl::false_) const
```

AST · строки 37–44

```
42 Возвращает p.parse(first, last, context, skipper , fusion::at_c<0>(context.attributes))
```

<a id="sym-1750976"></a>

## boost::spirit::qi::detail::parser_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/detail/parser_binder.hpp, строка 47 · function

```
bool boost::spirit::qi::detail::parser_binder::operator ()(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper) const
```

AST · строки 47–54

```
52 Операция — typedef typename traits::has_semantic_action<Parser>::type auto_rule;
53 Возвращает call(first, last, context, skipper, auto_rule())
```

<a id="sym-1750977"></a>

## boost::spirit::qi::detail::parser_binder::parser_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/detail/parser_binder.hpp, строка 63 · function

```
boost::spirit::qi::detail::parser_binder::parser_binder(Parser const & p_)
```

AST · строки 63–64

```
64 Инициализирует — : p(p_)
64 Пустое тело функции.
```

<a id="sym-1750978"></a>

## boost::spirit::qi::detail::parser_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/detail/parser_binder.hpp, строка 67 · function

```
bool boost::spirit::qi::detail::parser_binder::operator ()(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper) const
```

AST · строки 67–74

```
72 Возвращает p.parse(first, last, context, skipper , fusion::at_c<0>(context.attributes))
```

<a id="sym-1750979"></a>

## boost::spirit::qi::detail::bind_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/detail/parser_binder.hpp, строка 81 · function

```
parser_binder<Parser,Auto> boost::spirit::qi::detail::bind_parser(Parser const & p)
```

AST · строки 81–84

```
83 Возвращает parser_binder<Parser, Auto>(p)
```

<a id="sym-1750980"></a>

## boost::spirit::qi::detail::reset_on_exit::reset_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/error_handler.hpp, строка 38 · function

```
boost::spirit::qi::detail::reset_on_exit::reset_on_exit(Iterator &)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1750981"></a>

## boost::spirit::qi::detail::reset_on_exit::reset_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/error_handler.hpp, строка 48 · function

```
boost::spirit::qi::detail::reset_on_exit::reset_on_exit(Iterator & it)
```

AST · строки 48–53

```
49 Инициализирует — : it_(it) , inhibit_clear_queue_(spirit::traits::inhibit_clear_queue(it))
52 Вызывает spirit::traits::inhibit_clear_queue(it_, true)
```

<a id="sym-1750982"></a>

## boost::spirit::qi::detail::reset_on_exit::~reset_on_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/error_handler.hpp, строка 55 · function

```
boost::spirit::qi::detail::reset_on_exit::~reset_on_exit()
```

Передаёт управление spirit::traits::inhibit_clear_queue с аргументами it_, inhibit_clear_queue_. Сам вызов записан как отдельная инструкция.

AST · строки 55–59

```
58 Вызывает spirit::traits::inhibit_clear_queue(it_, inhibit_clear_queue_)
```

<a id="sym-1750983"></a>

## boost::spirit::qi::error_handler::error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/error_handler.hpp, строка 79 · function

```
boost::spirit::qi::error_handler::error_handler(function_type subject_,F f_)
```

AST · строки 79–83

```
80 Инициализирует — : subject(subject_) , f(f_)
82 Пустое тело функции.
```

<a id="sym-1750984"></a>

## boost::spirit::qi::error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/error_handler.hpp, строка 85 · function

```
bool boost::spirit::qi::error_handler::operator ()(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper) const
```

AST · строки 85–141

```
89 Операция — typedef qi::detail::reset_on_exit<Iterator , traits::is_multi_pass<Iterator>::value && (action == retry || action == fail)> on_exit_type;
93 Объявляет — on_exit_type on_exit(first);
94 Цикл — for(;;)
96   Защищённый блок — try
98     Объявляет — Iterator i = first;
99     Объявляет — bool r = subject(i, last, context, skipper);
100     Если (r)
101       Записывает в first значение i
102     Возвращает r
104     Обработчик исключения — catch (expectation_failure<Iterator> const& x)
106       Операция — typedef fusion::vector< Iterator& , Iterator const& , Iterator const& , info const&> params;
113       Объявляет — error_handler_result r = action;
114       Объявляет — params args(first, last, x.first, x.what_);
115       Вызывает f(args, context, r)
123       Выбор ветви — switch (r)
125         Ветка fail
126           Вызывает BOOST_ASSERT( !traits::is_multi_pass<Iterator>::value || action == retry || action == fail)
129           Возвращает false
130         Ветка retry
131           Вызывает BOOST_ASSERT( !traits::is_multi_pass<Iterator>::value || action == retry || action == fail)
134           Переходит к следующей итерации — continue;
135         Ветка accept
135           Возвращает true
136         Ветка rethrow
136           Вызывает boost::throw_exception(x)
140 Возвращает false
```

<a id="sym-1750985"></a>

## boost::spirit::qi::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/error_handler.hpp, строка 151 · function

```
void boost::spirit::qi::on_error(rule<Iterator,T0,T1,T2> & r,F f)
```

AST · строки 151–164

```
153 Операция — typedef rule<Iterator, T0, T1, T2> rule_type;
155 Операция — typedef error_handler< Iterator , typename rule_type::context_type , typename rule_type::skipper_type , F , action> error_handler;
163 Записывает в r.f значение error_handler(r.f, f)
```

<a id="sym-1750986"></a>

## boost::spirit::qi::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/error_handler.hpp, строка 170 · function

```
void boost::spirit::qi::on_error(rule<Iterator,T0,T1,T2> & r,F f)
```

AST · строки 170–173

```
172 Вызывает on_error<fail>(r, f)
```

<a id="sym-1750987"></a>

## boost::spirit::qi::grammar::grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/grammar.hpp, строка 59 · function

```
boost::spirit::qi::grammar::grammar(start_type const & start,std::string const & name="unnamed-grammar")
```

AST · строки 59–64

```
62 Инициализирует — : proto::extends<terminal, base_type>(terminal::make(reference_(start))) , name_(name)
64 Пустое тело функции.
```

<a id="sym-1750988"></a>

## boost::spirit::qi::grammar::grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/grammar.hpp, строка 70 · function

```
boost::spirit::qi::grammar::grammar(rule<Iterator_,T1_,T2_,T3_,T4_> const &,std::string const &="unnamed-grammar")
```

AST · строки 70–80

```
77 Вызывает BOOST_SPIRIT_ASSERT_MSG( (is_same<start_type, rule<Iterator_, T1_, T2_, T3_, T4_> >::value) , incompatible_start_rule, (rule<Iterator_, T1_, T2_, T3_, T4_>))
```

<a id="sym-1750989"></a>

## boost::spirit::qi::grammar::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/grammar.hpp, строка 82 · function

```
std::string boost::spirit::qi::grammar::name() const
```

AST · строки 82–85

```
84 Возвращает name_
```

<a id="sym-1750990"></a>

## boost::spirit::qi::grammar::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/grammar.hpp, строка 87 · function

```
void boost::spirit::qi::grammar::name(std::string const & str)
```

Выполняет присваивание name_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в name_ значение str
```

<a id="sym-1750991"></a>

## boost::spirit::qi::grammar::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/grammar.hpp, строка 93 · function

```
bool boost::spirit::qi::grammar::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 93–99

```
97 Возвращает this->proto_base().child0.parse( first, last, context, skipper, attr_)
```

<a id="sym-1750992"></a>

## boost::spirit::qi::grammar::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/grammar.hpp, строка 102 · function

```
info boost::spirit::qi::grammar::what(Context &) const
```

Возвращает результат info с аргументами name_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает info(name_)
```

<a id="sym-1750993"></a>

## boost::spirit::qi::grammar::get_parameterized_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/grammar.hpp, строка 108 · function

```
start_type const & boost::spirit::qi::grammar::get_parameterized_subject() const
```

Границы Ctags · строки 108–109

```
109 Возвращает this->proto_base().child0.ref.get()
```

<a id="sym-1750994"></a>

## boost::spirit::qi::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 166 · function

```
boost::spirit::qi::rule::rule(std::string const & name="unnamed-rule")
```

AST · строки 166–170

```
167 Инициализирует — : base_type(terminal::make(reference_(*this))) , name_(name)
169 Пустое тело функции.
```

<a id="sym-1750995"></a>

## boost::spirit::qi::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 172 · function

```
boost::spirit::qi::rule::rule(rule const & rhs)
```

AST · строки 172–177

```
173 Инициализирует — : base_type(terminal::make(reference_(*this))) , name_(rhs.name_) , f(rhs.f)
176 Пустое тело функции.
```

<a id="sym-1750996"></a>

## boost::spirit::qi::rule::define

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 180 · function

```
void boost::spirit::qi::rule::define(rule &,Expr const &,mpl::false_)
```

Передаёт управление BOOST_SPIRIT_ASSERT_MATCH с аргументами qi::domain, Expr. Сам вызов записан как отдельная инструкция.

AST · строки 180–186

```
185 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
```

<a id="sym-1750997"></a>

## boost::spirit::qi::rule::define

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 189 · function

```
void boost::spirit::qi::rule::define(rule & lhs,Expr const & expr,mpl::true_)
```

AST · строки 189–193

```
191 Записывает в lhs.f значение detail::bind_parser<Auto>( compile<qi::domain>(expr, encoding_modifier_type()))
```

<a id="sym-1750998"></a>

## boost::spirit::qi::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 196 · function

```
boost::spirit::qi::rule::rule(Expr const & expr,std::string const & name="unnamed-rule")
```

AST · строки 196–201

```
197 Инициализирует — : base_type(terminal::make(reference_(*this))) , name_(name)
200 Вызывает define<mpl::false_>(*this, expr, traits::matches<qi::domain, Expr>())
```

<a id="sym-1750999"></a>

## boost::spirit::qi::rule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 203 · function

```
rule & boost::spirit::qi::rule::operator =(rule const & rhs)
```

Границы Ctags · строки 203–214

```
209 Вызывает BOOST_ASSERT(rhs.f && "Did you mean rhs.alias() instead of rhs?")
211 Записывает в f значение rhs.f
212 Записывает в name_ значение rhs.name_
213 Возвращает *this
```

<a id="sym-1751000"></a>

## boost::spirit::qi::rule::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 216 · function

```
std::string const & boost::spirit::qi::rule::name() const
```

Границы Ctags · строки 216–219

```
218 Возвращает name_
```

