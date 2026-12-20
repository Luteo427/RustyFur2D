# Записи 1751001–1752000

[По модулям](README.md) · [Предыдущий том](symbols-1751.md) · [Следующий том](symbols-1753.md)

<a id="sym-1751001"></a>

## boost::spirit::qi::rule::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 221 · function

```
void boost::spirit::qi::rule::name(std::string const & str)
```

Выполняет присваивание name_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в name_ значение str
```

<a id="sym-1751002"></a>

## boost::spirit::qi::rule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 227 · function

```
rule & boost::spirit::qi::rule::operator =(Expr const & expr)
```

Границы Ctags · строки 227–231

```
229 Вызывает define<mpl::false_>(*this, expr, traits::matches<qi::domain, Expr>())
230 Возвращает *this
```

<a id="sym-1751003"></a>

## boost::spirit::qi::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 237 · function

```
rule & boost::spirit::qi::operator %=(rule & r,Expr const & expr)
```

Границы Ctags · строки 237–241

```
239 Вызывает define<mpl::true_>(r, expr, traits::matches<qi::domain, Expr>())
240 Возвращает r
```

<a id="sym-1751004"></a>

## boost::spirit::qi::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 246 · function

```
rule & boost::spirit::qi::operator %=(rule & r,Expr & expr)
```

Границы Ctags · строки 246–249

```
248 Возвращает r %= static_cast<Expr const&>(expr)
```

<a id="sym-1751005"></a>

## boost::spirit::qi::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 253 · function

```
rule & boost::spirit::qi::operator %=(rule & r,Expr && expr)
```

Границы Ctags · строки 253–257

```
255 Вызывает define<mpl::true_>(r, expr, traits::matches<qi::domain, Expr>())
256 Возвращает r
```

<a id="sym-1751006"></a>

## boost::spirit::qi::rule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 282 · function

```
bool boost::spirit::qi::rule::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_param) const
```

AST · строки 282–329

```
286 Вызывает BOOST_STATIC_ASSERT_MSG((is_same<skipper_type, unused_type>::value || !is_same<Skipper, unused_type>::value), "The rule was instantiated with a skipper type but you have not pass any. " "Did you use `parse` instead of `phrase_parse`?")
290 Вызывает BOOST_STATIC_ASSERT_MSG( (is_convertible<Skipper const&, skipper_type>::value), "The passed skipper is not compatible/convertible to one " "that the rule was instantiated with")
294 Если (f)
297   Если (is_same<skipper_type, unused_type>::value)
298     Вызывает qi::skip_over(first, last, skipper)
302   Операция — typedef traits::transform_attribute< Attribute, attr_type, domain> transform;
306   Объявляет — typename transform::type attr_ = transform::pre(attr_param);
311   Объявляет — context_type context(attr_);
317   Если (f(first, last, context, skipper))
321     Вызывает transform::post(attr_param, attr_)
322     Возвращает true
326   Вызывает transform::fail(attr_param)
328 Возвращает false
```

<a id="sym-1751007"></a>

## boost::spirit::qi::rule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 333 · function

```
bool boost::spirit::qi::rule::parse(Iterator & first,Iterator const & last,Context & caller_context,Skipper const & skipper,Attribute & attr_param,Params const & params) const
```

AST · строки 333–380

```
337 Вызывает BOOST_STATIC_ASSERT_MSG((is_same<skipper_type, unused_type>::value || !is_same<Skipper, unused_type>::value), "The rule was instantiated with a skipper type but you have not pass any. " "Did you use `parse` instead of `phrase_parse`?")
341 Вызывает BOOST_STATIC_ASSERT_MSG( (is_convertible<Skipper const&, skipper_type>::value), "The passed skipper is not compatible/convertible to one " "that the rule was instantiated with")
345 Если (f)
348   Если (is_same<skipper_type, unused_type>::value)
349     Вызывает qi::skip_over(first, last, skipper)
353   Операция — typedef traits::transform_attribute< Attribute, attr_type, domain> transform;
357   Объявляет — typename transform::type attr_ = transform::pre(attr_param);
362   Объявляет — context_type context(attr_, params, caller_context);
368   Если (f(first, last, context, skipper))
372     Вызывает transform::post(attr_param, attr_)
373     Возвращает true
377   Вызывает transform::fail(attr_param)
379 Возвращает false
```

<a id="sym-1751008"></a>

## boost::spirit::qi::rule::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 383 · function

```
info boost::spirit::qi::rule::what(Context &) const
```

Возвращает результат info с аргументами name_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает info(name_)
```

<a id="sym-1751009"></a>

## boost::spirit::qi::rule::alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 388 · function

```
reference_ boost::spirit::qi::rule::alias() const
```

Возвращает результат reference_ с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает reference_(*this)
```

<a id="sym-1751010"></a>

## boost::spirit::qi::rule::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 393 · function

```
proto::terminal<this_type>::type boost::spirit::qi::rule::copy() const
```

AST · строки 393–397

```
395 Объявляет — typename proto::terminal<this_type>::type result = {*this};
396 Возвращает result
```

<a id="sym-1751011"></a>

## boost::spirit::qi::rule::get_parameterized_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 400 · function

```
rule const & boost::spirit::qi::rule::get_parameterized_subject() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 400–400

```
400 Возвращает *this
```

<a id="sym-1751012"></a>

## boost::spirit::qi::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 411 · function

```
rule<OutputIterator_,T1_,T2_,T3_,T4_> & boost::spirit::qi::operator %=(rule<OutputIterator_,T1_,T2_,T3_,T4_> & r,Expr const & expr)
```

Границы Ctags · строки 411–426

```
417 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
419 Операция — typedef typename rule<OutputIterator_, T1_, T2_, T3_, T4_>::encoding_modifier_type encoding_modifier_type;
423 Записывает в r.f значение detail::bind_parser<mpl::true_>( compile<qi::domain>(expr, encoding_modifier_type()))
425 Возвращает r
```

<a id="sym-1751013"></a>

## boost::spirit::qi::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/rule.hpp, строка 430 · function

```
rule<Iterator_,T1_,T2_,T3_,T4_> & boost::spirit::qi::operator %=(rule<Iterator_,T1_,T2_,T3_,T4_> & r,Expr & expr)
```

Границы Ctags · строки 430–434

```
433 Возвращает r %= static_cast<Expr const&>(expr)
```

<a id="sym-1751014"></a>

## boost::spirit::qi::detail::token_printer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/simple_trace.hpp, строка 44 · function

```
void boost::spirit::qi::detail::token_printer(std::ostream & o,Char c)
```

Передаёт управление spirit::traits::print_token с аргументами o, c. Сам вызов записан как отдельная инструкция.

AST · строки 44–48

```
47 Вызывает spirit::traits::print_token(o, c)
```

<a id="sym-1751015"></a>

## boost::spirit::qi::simple_trace::get_indent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/simple_trace.hpp, строка 53 · function

```
int & boost::spirit::qi::simple_trace::get_indent() const
```

Границы Ctags · строки 53–57

```
55 Объявляет — static int indent = 0;
56 Возвращает indent
```

<a id="sym-1751016"></a>

## boost::spirit::qi::simple_trace::print_indent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/simple_trace.hpp, строка 59 · function

```
void boost::spirit::qi::simple_trace::print_indent(int n) const
```

AST · строки 59–64

```
61 Обновляет n операцией *= с BOOST_SPIRIT_DEBUG_INDENT
62 Цикл — for (int i = 0; i != n; ++i)
63   Операция — BOOST_SPIRIT_DEBUG_OUT << ' '
```

<a id="sym-1751017"></a>

## boost::spirit::qi::simple_trace::print_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/simple_trace.hpp, строка 67 · function

```
void boost::spirit::qi::simple_trace::print_some(char const * tag,int,Iterator first,Iterator const & last) const
```

AST · строки 67–81

```
72 Вызывает print_indent(get_indent())
73 Операция — BOOST_SPIRIT_DEBUG_OUT << '<' << tag << '>'
74 Объявляет — int const n = BOOST_SPIRIT_DEBUG_PRINT_SOME;
75 Цикл — for (int i = 0; first != last && i != n && *first; ++i, ++first)
76   Вызывает detail::token_printer(BOOST_SPIRIT_DEBUG_OUT, *first)
77 Операция — BOOST_SPIRIT_DEBUG_OUT << "</" << tag << '>' << std::endl
```

<a id="sym-1751018"></a>

## boost::spirit::qi::simple_trace::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/simple_trace.hpp, строка 84 · function

```
void boost::spirit::qi::simple_trace::operator ()(Iterator const & first,Iterator const & last,Context const & context,State state,std::string const & rule_name) const
```

AST · строки 84–131

```
91 Выбор ветви — switch (state)
93   Ветка pre_parse
94     Вызывает print_indent(get_indent()++)
95     Операция — BOOST_SPIRIT_DEBUG_OUT << '<' << rule_name << '>' << std::endl
98     Вызывает print_some("try", get_indent(), first, last)
99     Выходит из ближайшего цикла или switch — break;
100   Ветка successful_parse
101     Вызывает print_some("success", get_indent(), first, last)
102     Вызывает print_indent(get_indent())
103     Операция — BOOST_SPIRIT_DEBUG_OUT << "<attributes>"
105     Вызывает traits::print_attribute( BOOST_SPIRIT_DEBUG_OUT, context.attributes )
109     Операция — BOOST_SPIRIT_DEBUG_OUT << "</attributes>"
111     Если (!fusion::empty(context.locals))
112       Операция — BOOST_SPIRIT_DEBUG_OUT << "<locals>" << context.locals << "</locals>"
116     Операция — BOOST_SPIRIT_DEBUG_OUT << std::endl
117     Вызывает print_indent(--get_indent())
118     Операция — BOOST_SPIRIT_DEBUG_OUT << "</" << rule_name << '>' << std::endl
121     Выходит из ближайшего цикла или switch — break;
122   Ветка failed_parse
123     Вызывает print_indent(get_indent())
124     Операция — BOOST_SPIRIT_DEBUG_OUT << "<fail/>" << std::endl
125     Вызывает print_indent(--get_indent())
126     Операция — BOOST_SPIRIT_DEBUG_OUT << "</" << rule_name << '>' << std::endl
129     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1751019"></a>

## boost::spirit::qi::success_handler::success_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/success_handler.hpp, строка 32 · function

```
boost::spirit::qi::success_handler::success_handler(function_type subject_,F f_)
```

AST · строки 32–36

```
33 Инициализирует — : subject(subject_) , f(f_)
35 Пустое тело функции.
```

<a id="sym-1751020"></a>

## boost::spirit::qi::success_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/success_handler.hpp, строка 38 · function

```
bool boost::spirit::qi::success_handler::operator ()(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper) const
```

AST · строки 38–59

```
42 Объявляет — Iterator i = first;
43 Объявляет — bool r = subject(i, last, context, skipper);
44 Если (r)
46   Операция — typedef fusion::vector< Iterator& , Iterator const& , Iterator const&> params;
52   Вызывает skip_over(first, last, skipper)
53   Объявляет — params args(first, last, i);
54   Вызывает f(args, context)
56   Записывает в first значение i
58 Возвращает r
```

<a id="sym-1751021"></a>

## boost::spirit::qi::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/nonterminal/success_handler.hpp, строка 68 · function

```
void boost::spirit::qi::on_success(rule<Iterator,T0,T1,T2> & r,F f)
```

AST · строки 68–80

```
70 Операция — typedef rule<Iterator, T0, T1, T2> rule_type;
72 Операция — typedef success_handler< Iterator , typename rule_type::context_type , typename rule_type::skipper_type , F> success_handler;
79 Записывает в r.f значение success_handler(r.f, f)
```

<a id="sym-1751022"></a>

## boost::spirit::qi::bool_parser::bool_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 43 · function

```
boost::spirit::qi::bool_parser::bool_parser()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1751023"></a>

## boost::spirit::qi::bool_parser::bool_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 44 · function

```
boost::spirit::qi::bool_parser::bool_parser(BoolPolicies const & data)
```

AST · строки 44–45

```
45 Инициализирует — : spirit::terminal<tag_type>(data)
45 Пустое тело функции.
```

<a id="sym-1751024"></a>

## boost::spirit::qi::detail::bool_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 123 · function

```
bool boost::spirit::qi::detail::bool_impl::parse(Iterator & first,Iterator const & last,Attribute & attr,BoolPolicies const & p,bool allow_true=true,bool disallow_false=false)
```

AST · строки 123–135

```
127 Если (first == last)
128   Возвращает false
130 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
131   Операция — (void)p
133 Возвращает (allow_true && p.parse_true(first, last, attr)) || (!disallow_false && p.parse_false(first, last, attr))
```

<a id="sym-1751025"></a>

## boost::spirit::qi::any_bool_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 154 · function

```
bool boost::spirit::qi::any_bool_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 154–161

```
158 Операция — typedef detail::bool_impl<T, BoolPolicies> extract;
159 Вызывает qi::skip_over(first, last, skipper)
160 Возвращает extract::parse(first, last, attr_, BoolPolicies())
```

<a id="sym-1751026"></a>

## boost::spirit::qi::any_bool_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 164 · function

```
info boost::spirit::qi::any_bool_parser::what(Context &) const
```

Возвращает результат info с аргументами "boolean". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает info("boolean")
```

<a id="sym-1751027"></a>

## boost::spirit::qi::literal_bool_parser::literal_bool_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 176 · function

```
boost::spirit::qi::literal_bool_parser::literal_bool_parser(Value const & n)
```

AST · строки 176–176

```
176 Инициализирует — : n_(n)
176 Пустое тело функции.
```

<a id="sym-1751028"></a>

## boost::spirit::qi::literal_bool_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 185 · function

```
bool boost::spirit::qi::literal_bool_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 185–192

```
189 Операция — typedef detail::bool_impl<T, BoolPolicies> extract;
190 Вызывает qi::skip_over(first, last, skipper)
191 Возвращает extract::parse(first, last, attr_, BoolPolicies(), n_, n_)
```

<a id="sym-1751029"></a>

## boost::spirit::qi::literal_bool_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 195 · function

```
info boost::spirit::qi::literal_bool_parser::what(Context &) const
```

Возвращает результат info с аргументами "boolean". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает info("boolean")
```

<a id="sym-1751030"></a>

## boost::spirit::qi::make_bool::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 222 · function

```
result_type boost::spirit::qi::make_bool::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает result_type()
```

<a id="sym-1751031"></a>

## boost::spirit::qi::make_direct_bool::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 245 · function

```
result_type boost::spirit::qi::make_direct_bool::operator ()(Terminal const & term,unused_type) const
```

AST · строки 245–248

```
247 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1751032"></a>

## boost::spirit::qi::make_predefined_direct_bool::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 267 · function

```
result_type boost::spirit::qi::make_predefined_direct_bool::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает result_type(b)
```

<a id="sym-1751033"></a>

## boost::spirit::qi::make_literal_bool::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool.hpp, строка 290 · function

```
result_type boost::spirit::qi::make_literal_bool::operator ()(Terminal const & term,unused_type) const
```

AST · строки 290–293

```
292 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1751034"></a>

## boost::spirit::qi::bool_policies::parse_true

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool_policies.hpp, строка 27 · function

```
bool boost::spirit::qi::bool_policies::parse_true(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 27–35

```
29 Если (detail::string_parse("true", first, last, unused))
31   Вызывает spirit::traits::assign_to(T(true), attr_)
32   Возвращает true
34 Возвращает false
```

<a id="sym-1751035"></a>

## boost::spirit::qi::bool_policies::parse_false

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool_policies.hpp, строка 39 · function

```
bool boost::spirit::qi::bool_policies::parse_false(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 39–47

```
41 Если (detail::string_parse("false", first, last, unused))
43   Вызывает spirit::traits::assign_to(T(false), attr_)
44   Возвращает true
46 Возвращает false
```

<a id="sym-1751036"></a>

## boost::spirit::qi::no_case_bool_policies::parse_true

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool_policies.hpp, строка 56 · function

```
bool boost::spirit::qi::no_case_bool_policies::parse_true(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 56–64

```
58 Если (detail::string_parse("true", "TRUE", first, last, unused))
60   Вызывает spirit::traits::assign_to(T(true), attr_)
61   Возвращает true
63 Возвращает false
```

<a id="sym-1751037"></a>

## boost::spirit::qi::no_case_bool_policies::parse_false

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/bool_policies.hpp, строка 68 · function

```
bool boost::spirit::qi::no_case_bool_policies::parse_false(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 68–76

```
70 Если (detail::string_parse("false", "FALSE", first, last, unused))
72   Вызывает spirit::traits::assign_to(T(false), attr_)
73   Возвращает true
75 Возвращает false
```

<a id="sym-1751038"></a>

## boost::spirit::qi::detail::radix_traits::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 116 · function

```
bool boost::spirit::qi::detail::radix_traits::is_valid(Char ch)
```

AST · строки 116–121

```
118 Возвращает (ch >= '0' && ch <= (Radix > 10 ? '9' : static_cast<Char>('0' + Radix -1))) || (Radix > 10 && ch >= 'a' && ch <= static_cast<Char>('a' + Radix -10 -1)) || (Radix > 10 && ch >= 'A' && ch <= static_cast<Char>('A' + Radix -10 -1))
```

<a id="sym-1751039"></a>

## boost::spirit::qi::detail::radix_traits::digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 124 · function

```
unsigned boost::spirit::qi::detail::radix_traits::digit(Char ch)
```

AST · строки 124–129

```
126 Если (Radix <= 10 || (ch >= '0' && ch <= '9'))
127   Возвращает ch - '0'
128 Возвращает spirit::char_encoding::ascii::tolower(ch) - 'a' + 10
```

<a id="sym-1751040"></a>

## boost::spirit::qi::detail::positive_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 141 · function

```
void boost::spirit::qi::detail::positive_accumulator::add(T & n,Char ch,mpl::false_)
```

AST · строки 141–145

```
143 Объявляет — const int digit = radix_traits<Radix>::digit(ch);
144 Записывает в n значение n * T(Radix) + T(digit)
```

<a id="sym-1751041"></a>

## boost::spirit::qi::detail::positive_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 148 · function

```
bool boost::spirit::qi::detail::positive_accumulator::add(T & n,Char ch,mpl::true_)
```

AST · строки 148–166

```
151 Объявляет — T const max = (std::numeric_limits<T>::max)();
152 Объявляет — T const val = max / Radix;
154 Если (n > val)
155   Возвращает false
157 Объявляет — T tmp = n * Radix;
160 Объявляет — const int digit = radix_traits<Radix>::digit(ch);
161 Если (tmp > max - digit)
162   Возвращает false
164 Записывает в n значение tmp + static_cast<T>(digit)
165 Возвращает true
```

<a id="sym-1751042"></a>

## boost::spirit::qi::detail::negative_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 173 · function

```
void boost::spirit::qi::detail::negative_accumulator::add(T & n,Char ch,mpl::false_)
```

AST · строки 173–177

```
175 Объявляет — const int digit = radix_traits<Radix>::digit(ch);
176 Записывает в n значение n * T(Radix) - T(digit)
```

<a id="sym-1751043"></a>

## boost::spirit::qi::detail::negative_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 180 · function

```
bool boost::spirit::qi::detail::negative_accumulator::add(T & n,Char ch,mpl::true_)
```

AST · строки 180–198

```
183 Объявляет — T const min = (std::numeric_limits<T>::min)();
184 Объявляет — T const val = min / T(Radix);
186 Если (n < val)
187   Возвращает false
189 Объявляет — T tmp = n * Radix;
192 Объявляет — int const digit = radix_traits<Radix>::digit(ch);
193 Если (tmp < min + digit)
194   Возвращает false
196 Записывает в n значение tmp - static_cast<T>(digit)
197 Возвращает true
```

<a id="sym-1751044"></a>

## boost::spirit::qi::detail::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 209 · function

```
bool boost::spirit::qi::detail::int_extractor::call(Char ch,std::size_t count,T & n,mpl::true_)
```

AST · строки 209–223

```
211 Объявляет — std::size_t const overflow_free = digits_traits<T, Radix>::value - 1;
213 Если (!AlwaysCheckOverflow && (count < overflow_free))
215   Вызывает Accumulator::add(n, ch, mpl::false_())
217 Иначе
219   Если (!Accumulator::add(n, ch, mpl::true_()))
220     Возвращает false
222 Возвращает true
```

<a id="sym-1751045"></a>

## boost::spirit::qi::detail::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 227 · function

```
bool boost::spirit::qi::detail::int_extractor::call(Char ch,std::size_t,T & n,mpl::false_)
```

AST · строки 227–232

```
230 Вызывает Accumulator::add(n, ch, mpl::false_())
231 Возвращает true
```

<a id="sym-1751046"></a>

## boost::spirit::qi::detail::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 236 · function

```
bool boost::spirit::qi::detail::int_extractor::call(Char,std::size_t,unused_type,mpl::false_)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 236–239

```
238 Возвращает true
```

<a id="sym-1751047"></a>

## boost::spirit::qi::detail::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 243 · function

```
bool boost::spirit::qi::detail::int_extractor::call(Char ch,std::size_t count,T & n)
```

AST · строки 243–253

```
245 Возвращает call(ch, count, n , mpl::bool_< ( (MaxDigits < 0) || (MaxDigits > digits_traits<T, Radix>::value) ) && traits::check_overflow<T>::value >() )
```

<a id="sym-1751048"></a>

## boost::spirit::qi::detail::check_max_digits::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 265 · function

```
bool boost::spirit::qi::detail::check_max_digits::call(std::size_t count)
```

Результат определяет оператор < для левого операнда count и правого операнда MaxDigits.

AST · строки 265–268

```
267 Возвращает count < MaxDigits
```

<a id="sym-1751049"></a>

## boost::spirit::qi::detail::check_max_digits::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 275 · function

```
bool boost::spirit::qi::detail::check_max_digits::call(std::size_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 275–278

```
277 Возвращает true
```

<a id="sym-1751050"></a>

## boost::spirit::qi::detail::extract_int::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 322 · function

```
bool boost::spirit::qi::detail::extract_int::parse_main(Iterator & first,Iterator const & last,Attribute & attr)
```

AST с фрагментами · строки 322–365

```
327 Операция — typedef radix_traits<Radix> radix_check;
328 Операция — typedef int_extractor<Radix, Accumulator, MaxDigits, Accumulate> extractor;
329 Операция — typedef typename std::iterator_traits<Iterator>::value_type char_type;
331 Объявляет — Iterator it = first;
332 Объявляет — std::size_t leading_zeros = 0;
333 Если (!Accumulate)
336   Цикл с условием — while (it != last && *it == '0' && (MaxDigits < 0 || leading_zeros < static_cast< std::size_t >(MaxDigits)))
338     Операция — ++it
339     Операция — ++leading_zeros
343 Операция — typedef typename traits::attribute_type<Attribute>::type attribute_type;
347 Объявляет — attribute_type val = Accumulate ? attr : attribute_type(0);
348 Объявляет — std::size_t count = 0;
349 Объявляет — char_type ch;
351 Цикл с условием — while (true)
353   Вызывает BOOST_PP_REPEAT( SPIRIT_NUMERICS_LOOP_UNROLL , SPIRIT_NUMERIC_INNER_LOOP, _)
358 Если (count + leading_zeros >= MinDigits)
360   Вызывает traits::assign_to(val, attr)
361   Записывает в first значение it
362   Возвращает true
364 Возвращает false
```

<a id="sym-1751051"></a>

## boost::spirit::qi::detail::extract_int::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 372 · function

```
bool boost::spirit::qi::detail::extract_int::parse(Iterator & first,Iterator const & last,unused_type)
```

AST · строки 372–379

```
377 Объявляет — T n = 0;
378 Возвращает parse_main(first, last, n)
```

<a id="sym-1751052"></a>

## boost::spirit::qi::detail::extract_int::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 383 · function

```
bool boost::spirit::qi::detail::extract_int::parse(Iterator & first,Iterator const & last,Attribute & attr)
```

Возвращает результат parse_main с аргументами first, last, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–389

```
388 Возвращает parse_main(first, last, attr)
```

<a id="sym-1751053"></a>

## boost::spirit::qi::detail::extract_int::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 425 · function

```
bool boost::spirit::qi::detail::extract_int::parse_main(Iterator & first,Iterator const & last,Attribute & attr)
```

AST с фрагментами · строки 425–483

```
430 Операция — typedef radix_traits<Radix> radix_check;
431 Операция — typedef int_extractor<Radix, Accumulator, -1, Accumulate> extractor;
432 Операция — typedef typename std::iterator_traits<Iterator>::value_type char_type;
434 Объявляет — Iterator it = first;
435 Объявляет — std::size_t count = 0;
436 Если (!Accumulate)
439   Цикл с условием — while (it != last && *it == '0')
441     Операция — ++it
442     Операция — ++count
445   Если (it == last)
447     Если (count == 0)
448       Возвращает false
449     Вызывает traits::assign_to(0, attr)
450     Записывает в first значение it
451     Возвращает true
455 Операция — typedef typename traits::attribute_type<Attribute>::type attribute_type;
459 Объявляет — attribute_type val = Accumulate ? attr : attribute_type(0);
460 Объявляет — char_type ch = *it;
462 Если (!radix_check::is_valid(ch) || !extractor::call(ch, 0, val))
464   Если (count == 0)
465     Возвращает false
466   Вызывает traits::assign_to(val, attr)
467   Записывает в first значение it
468   Возвращает true
472 Операция — ++it
473 Цикл с условием — while (true)
475   Вызывает BOOST_PP_REPEAT( SPIRIT_NUMERICS_LOOP_UNROLL , SPIRIT_NUMERIC_INNER_LOOP, _)
480 Вызывает traits::assign_to(val, attr)
481 Записывает в first значение it
482 Возвращает true
```

<a id="sym-1751054"></a>

## boost::spirit::qi::detail::extract_int::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 490 · function

```
bool boost::spirit::qi::detail::extract_int::parse(Iterator & first,Iterator const & last,unused_type)
```

AST · строки 490–497

```
495 Объявляет — T n = 0;
496 Возвращает parse_main(first, last, n)
```

<a id="sym-1751055"></a>

## boost::spirit::qi::detail::extract_int::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/numeric_utils.hpp, строка 501 · function

```
bool boost::spirit::qi::detail::extract_int::parse(Iterator & first,Iterator const & last,Attribute & attr)
```

Возвращает результат parse_main с аргументами first, last, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–507

```
506 Возвращает parse_main(first, last, attr)
```

<a id="sym-1751056"></a>

## boost::spirit::traits::detail::compensate_roundoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 40 · function

```
void boost::spirit::traits::detail::compensate_roundoff(T & n,AccT acc_n,mpl::true_)
```

AST · строки 40–47

```
44 Объявляет — int const comp = 10;
45 Записывает в n значение T((acc_n / comp) * comp)
46 Обновляет n операцией += с T(acc_n % comp)
```

<a id="sym-1751057"></a>

## boost::spirit::traits::detail::compensate_roundoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 50 · function

```
void boost::spirit::traits::detail::compensate_roundoff(T & n,AccT acc_n,mpl::false_)
```

Выполняет присваивание n из acc_n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–54

```
53 Записывает в n значение acc_n
```

<a id="sym-1751058"></a>

## boost::spirit::traits::detail::compensate_roundoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 57 · function

```
void boost::spirit::traits::detail::compensate_roundoff(T & n,AccT acc_n)
```

AST · строки 57–60

```
59 Вызывает compensate_roundoff(n, acc_n, is_integral<AccT>())
```

<a id="sym-1751059"></a>

## boost::spirit::traits::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 65 · function

```
bool boost::spirit::traits::scale(int exp,T & n,AccT acc_n)
```

AST · строки 65–99

```
67 Если (exp >= 0)
69   Объявляет — int const max_exp = std::numeric_limits<T>::max_exponent10;
73   Если (is_floating_point<T>() && (exp > max_exp))
74     Возвращает false
75   Записывает в n значение acc_n * pow10<T>(exp)
77 Иначе
79   Если (exp < std::numeric_limits<T>::min_exponent10)
81     Объявляет — int const min_exp = std::numeric_limits<T>::min_exponent10;
82     Вызывает detail::compensate_roundoff(n, acc_n)
83     Обновляет n операцией /= с pow10<T>(-min_exp)
87     Обновляет exp операцией += с -min_exp
88     Если (is_floating_point<T>() && exp < min_exp)
89       Возвращает false
91     Обновляет n операцией /= с pow10<T>(-exp)
93   Иначе
95     Записывает в n значение T(acc_n) / pow10<T>(-exp)
98 Возвращает true
```

<a id="sym-1751060"></a>

## boost::spirit::traits::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 102 · function

```
bool boost::spirit::traits::scale(int,unused_type,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–106

```
105 Возвращает true
```

<a id="sym-1751061"></a>

## boost::spirit::traits::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 110 · function

```
bool boost::spirit::traits::scale(int exp,int frac,T & n,AccT acc_n)
```

Возвращает результат scale с аргументами exp - frac, n, acc_n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает scale(exp - frac, n, acc_n)
```

<a id="sym-1751062"></a>

## boost::spirit::traits::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 116 · function

```
bool boost::spirit::traits::scale(int,int,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–120

```
119 Возвращает true
```

<a id="sym-1751063"></a>

## boost::spirit::traits::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 123 · function

```
float boost::spirit::traits::negate(bool neg,float n)
```

AST · строки 123–126

```
125 Возвращает neg ? (core::copysign)(n, -1.f) : n
```

<a id="sym-1751064"></a>

## boost::spirit::traits::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 129 · function

```
double boost::spirit::traits::negate(bool neg,double n)
```

AST · строки 129–132

```
131 Возвращает neg ? (core::copysign)(n, -1.) : n
```

<a id="sym-1751065"></a>

## boost::spirit::traits::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 135 · function

```
long double boost::spirit::traits::negate(bool neg,long double n)
```

AST · строки 135–138

```
137 Возвращает neg ? (core::copysign)(n, static_cast<long double>(-1)) : n
```

<a id="sym-1751066"></a>

## boost::spirit::traits::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 142 · function

```
T boost::spirit::traits::negate(bool neg,T const & n)
```

AST · строки 142–145

```
144 Возвращает neg ? -n : n
```

<a id="sym-1751067"></a>

## boost::spirit::traits::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 148 · function

```
unused_type boost::spirit::traits::negate(bool,unused_type n)
```

AST · строки 148–152

```
151 Возвращает n
```

<a id="sym-1751068"></a>

## boost::spirit::qi::detail::real_impl::ignore_excess_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 175 · function

```
std::size_t boost::spirit::qi::detail::real_impl::ignore_excess_digits(Iterator &,Iterator const &,mpl::false_)
```

AST · строки 175–178

```
177 Возвращает 0
```

<a id="sym-1751069"></a>

## boost::spirit::qi::detail::real_impl::ignore_excess_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 182 · function

```
std::size_t boost::spirit::qi::detail::real_impl::ignore_excess_digits(Iterator & first,Iterator const & last,mpl::true_)
```

Возвращает результат RealPolicies::ignore_excess_digits с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает RealPolicies::ignore_excess_digits(first, last)
```

<a id="sym-1751070"></a>

## boost::spirit::qi::detail::real_impl::ignore_excess_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 189 · function

```
std::size_t boost::spirit::qi::detail::real_impl::ignore_excess_digits(Iterator & first,Iterator const & last)
```

AST · строки 189–193

```
191 Операция — typedef mpl::bool_<has_version<RealPolicies>::value> has_version;
192 Возвращает ignore_excess_digits(first, last, has_version())
```

<a id="sym-1751071"></a>

## boost::spirit::qi::detail::real_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/detail/real_impl.hpp, строка 197 · function

```
bool boost::spirit::qi::detail::real_impl::parse(Iterator & first,Iterator const & last,Attribute & attr,RealPolicies const & p)
```

AST · строки 197–341

```
200 Если (first == last)
201   Возвращает false
202 Объявляет — Iterator save = first;
206 Объявляет — bool neg = p.parse_sign(first, last);
209 Объявляет — T n;
211 Объявляет — typename traits::real_accumulator<T>::type acc_n = 0;
212 Объявляет — bool got_a_number = p.parse_n(first, last, acc_n);
213 Объявляет — int excess_n = 0;
217 Если (!got_a_number)
220   Если (p.parse_nan(first, last, n) || p.parse_inf(first, last, n))
224     Вызывает traits::assign_to(traits::negate(neg, n), attr)
225     Возвращает true
230   Если (!p.allow_leading_dot)
232     Записывает в first значение save
233     Возвращает false
236 Иначе
240   Записывает в excess_n значение static_cast<int>(ignore_excess_digits(first, last))
243 Объявляет — bool e_hit = false;
244 Объявляет — Iterator e_pos;
245 Объявляет — int frac_digits = 0;
248 Если (p.parse_dot(first, last))
253   Если (excess_n != 0)
256     Вызывает ignore_excess_digits(first, last)
258   Иначе
258     Если (p.parse_frac_n(first, last, acc_n, frac_digits))
260       Вызывает BOOST_ASSERT(frac_digits >= 0)
262     Иначе
262       Если (!got_a_number || !p.allow_trailing_dot)
267         Записывает в first значение save
268         Возвращает false
272   Записывает в e_pos значение first
273   Записывает в e_hit значение p.parse_exp(first, last)
275 Иначе
278   Если (!got_a_number)
280     Записывает в first значение save
281     Возвращает false
286   Записывает в e_pos значение first
287   Записывает в e_hit значение p.parse_exp(first, last)
288   Если (p.expect_dot && !e_hit)
290     Записывает в first значение save
291     Возвращает false
295 Если (e_hit)
299   Объявляет — int exp = 0;
300   Если (p.parse_exp_n(first, last, exp))
304     Если (!traits::scale(exp + excess_n, frac_digits, n, acc_n))
305       Возвращает false
307   Иначе
311     Записывает в first значение e_pos
313     Объявляет — bool r = traits::scale(-frac_digits, n, acc_n);
314     Вызывает BOOST_VERIFY(r)
317 Иначе
317   Если (frac_digits)
320     Объявляет — bool r = traits::scale(-frac_digits, n, acc_n);
321     Вызывает BOOST_VERIFY(r)
323   Иначе
325     Если (excess_n)
327       Если (!traits::scale(excess_n, n, acc_n))
328         Возвращает false
330     Иначе
332       Записывает в n значение static_cast<T>(acc_n)
337 Вызывает traits::assign_to(traits::negate(neg, n), attr)
340 Возвращает true
```

<a id="sym-1751072"></a>

## boost::spirit::qi::any_int_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/int.hpp, строка 203 · function

```
bool boost::spirit::qi::any_int_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 203–210

```
207 Операция — typedef extract_int<T, Radix, MinDigits, MaxDigits> extract;
208 Вызывает qi::skip_over(first, last, skipper)
209 Возвращает extract::call(first, last, attr_)
```

<a id="sym-1751073"></a>

## boost::spirit::qi::any_int_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/int.hpp, строка 213 · function

```
info boost::spirit::qi::any_int_parser::what(Context &) const
```

Возвращает результат info с аргументами "integer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает info("integer")
```

<a id="sym-1751074"></a>

## boost::spirit::qi::literal_int_parser::literal_int_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/int.hpp, строка 232 · function

```
boost::spirit::qi::literal_int_parser::literal_int_parser(Value const & n)
```

AST · строки 232–232

```
232 Инициализирует — : n_(n)
232 Пустое тело функции.
```

<a id="sym-1751075"></a>

## boost::spirit::qi::literal_int_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/int.hpp, строка 241 · function

```
bool boost::spirit::qi::literal_int_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_param) const
```

AST · строки 241–259

```
245 Операция — typedef extract_int<T, Radix, MinDigits, MaxDigits> extract;
246 Вызывает qi::skip_over(first, last, skipper)
248 Объявляет — Iterator save = first;
249 Объявляет — T attr_;
251 Если (extract::call(first, last, attr_) && (attr_ == n_))
253   Вызывает traits::assign_to(attr_, attr_param)
254   Возвращает true
257 Записывает в first значение save
258 Возвращает false
```

<a id="sym-1751076"></a>

## boost::spirit::qi::literal_int_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/int.hpp, строка 262 · function

```
info boost::spirit::qi::literal_int_parser::what(Context &) const
```

Возвращает результат info с аргументами "integer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает info("integer")
```

<a id="sym-1751077"></a>

## boost::spirit::qi::make_int::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/int.hpp, строка 282 · function

```
result_type boost::spirit::qi::make_int::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает result_type()
```

<a id="sym-1751078"></a>

## boost::spirit::qi::make_direct_int::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/int.hpp, строка 296 · function

```
result_type boost::spirit::qi::make_direct_int::operator ()(Terminal const & term,unused_type) const
```

AST · строки 296–299

```
298 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1751079"></a>

## boost::spirit::qi::make_literal_int::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/int.hpp, строка 308 · function

```
result_type boost::spirit::qi::make_literal_int::operator ()(Terminal const & term,unused_type) const
```

AST · строки 308–311

```
310 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1751080"></a>

## boost::spirit::qi::extract_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/numeric_utils.hpp, строка 28 · function

```
bool boost::spirit::qi::extract_sign(Iterator & first,Iterator const & last)
```

AST · строки 28–41

```
30 Операция — (void)last
31 Вызывает BOOST_ASSERT(first != last)
34 Объявляет — bool neg = *first == '-';
35 Если (neg || (*first == '+'))
37   Операция — ++first
38   Возвращает neg
40 Возвращает false
```

<a id="sym-1751081"></a>

## boost::spirit::qi::extract_uint::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/numeric_utils.hpp, строка 56 · function

```
bool boost::spirit::qi::extract_uint::call(Iterator & first,Iterator const & last,T & attr_)
```

AST · строки 56–78

```
58 Если (first == last)
59   Возвращает false
61 Операция — typedef detail::extract_int< T , Radix , MinDigits , MaxDigits , detail::positive_accumulator<Radix> , Accumulate , IgnoreOverflowDigits> extract_type;
71 Объявляет — Iterator save = first;
72 Если (!extract_type::parse(first, last, attr_))
74   Записывает в first значение save
75   Возвращает false
77 Возвращает true
```

<a id="sym-1751082"></a>

## boost::spirit::qi::extract_uint::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/numeric_utils.hpp, строка 81 · function

```
bool boost::spirit::qi::extract_uint::call(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 81–91

```
84 Объявляет — T attr_local;
85 Если (call(first, last, attr_local))
87   Вызывает traits::assign_to(attr_local, attr_)
88   Возвращает true
90 Возвращает false
```

<a id="sym-1751083"></a>

## boost::spirit::qi::extract_int::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/numeric_utils.hpp, строка 106 · function

```
bool boost::spirit::qi::extract_int::call(Iterator & first,Iterator const & last,T & attr_)
```

AST · строки 106–132

```
108 Если (first == last)
109   Возвращает false
111 Операция — typedef detail::extract_int< T, Radix, MinDigits, MaxDigits> extract_pos_type;
115 Операция — typedef detail::extract_int< T, Radix, MinDigits, MaxDigits, detail::negative_accumulator<Radix> > extract_neg_type;
119 Объявляет — Iterator save = first;
120 Объявляет — bool hit = extract_sign(first, last);
121 Если (hit)
122   Записывает в hit значение extract_neg_type::parse(first, last, attr_)
123 Иначе
124   Записывает в hit значение extract_pos_type::parse(first, last, attr_)
126 Если (!hit)
128   Записывает в first значение save
129   Возвращает false
131 Возвращает true
```

<a id="sym-1751084"></a>

## boost::spirit::qi::extract_int::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/numeric_utils.hpp, строка 135 · function

```
bool boost::spirit::qi::extract_int::call(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 135–145

```
138 Объявляет — T attr_local;
139 Если (call(first, last, attr_local))
141   Вызывает traits::assign_to(attr_local, attr_)
142   Возвращает true
144 Возвращает false
```

<a id="sym-1751085"></a>

## boost::spirit::qi::real_parser::real_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real.hpp, строка 43 · function

```
boost::spirit::qi::real_parser::real_parser()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1751086"></a>

## boost::spirit::qi::real_parser::real_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real.hpp, строка 44 · function

```
boost::spirit::qi::real_parser::real_parser(Policies const & p)
```

AST · строки 44–45

```
45 Инициализирует — : spirit::terminal<tag_type>(p)
45 Пустое тело функции.
```

<a id="sym-1751087"></a>

## boost::spirit::qi::any_real_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real.hpp, строка 162 · function

```
bool boost::spirit::qi::any_real_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,T & attr_) const
```

AST · строки 162–169

```
166 Операция — typedef detail::real_impl<T, RealPolicies> extract;
167 Вызывает qi::skip_over(first, last, skipper)
168 Возвращает extract::parse(first, last, attr_, RealPolicies())
```

<a id="sym-1751088"></a>

## boost::spirit::qi::any_real_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real.hpp, строка 173 · function

```
bool boost::spirit::qi::any_real_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_param) const
```

AST · строки 173–185

```
178 Объявляет — T attr_;
179 Если (parse(first, last, context, skipper, attr_))
181   Вызывает traits::assign_to(attr_, attr_param)
182   Возвращает true
184 Возвращает false
```

<a id="sym-1751089"></a>

## boost::spirit::qi::any_real_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real.hpp, строка 188 · function

```
info boost::spirit::qi::any_real_parser::what(Context &) const
```

Возвращает результат info с аргументами "real". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает info("real")
```

<a id="sym-1751090"></a>

## boost::spirit::qi::literal_real_parser::literal_real_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real.hpp, строка 200 · function

```
boost::spirit::qi::literal_real_parser::literal_real_parser(Value const & n)
```

AST · строки 200–200

```
200 Инициализирует — : n_(n)
200 Пустое тело функции.
```

<a id="sym-1751091"></a>

## boost::spirit::qi::literal_real_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real.hpp, строка 209 · function

```
bool boost::spirit::qi::literal_real_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_param) const
```

AST · строки 209–228

```
213 Операция — typedef detail::real_impl<T, RealPolicies> extract;
214 Вызывает qi::skip_over(first, last, skipper)
216 Объявляет — Iterator save = first;
217 Объявляет — T attr_;
219 Если (extract::parse(first, last, attr_, RealPolicies()) && (attr_ == n_))
222   Вызывает traits::assign_to(attr_, attr_param)
223   Возвращает true
226 Записывает в first значение save
227 Возвращает false
```

<a id="sym-1751092"></a>

## boost::spirit::qi::literal_real_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real.hpp, строка 231 · function

```
info boost::spirit::qi::literal_real_parser::what(Context &) const
```

Возвращает результат info с аргументами "real". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает info("real")
```

<a id="sym-1751093"></a>

## boost::spirit::qi::make_real::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real.hpp, строка 247 · function

```
result_type boost::spirit::qi::make_real::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает result_type()
```

<a id="sym-1751094"></a>

## boost::spirit::qi::make_direct_real::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real.hpp, строка 259 · function

```
result_type boost::spirit::qi::make_direct_real::operator ()(Terminal const & term,unused_type) const
```

AST · строки 259–262

```
261 Возвращает result_type(T(fusion::at_c<0>(term.args)))
```

<a id="sym-1751095"></a>

## boost::spirit::qi::make_literal_real::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real.hpp, строка 271 · function

```
result_type boost::spirit::qi::make_literal_real::operator ()(Terminal const & term,unused_type) const
```

AST · строки 271–274

```
273 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1751096"></a>

## boost::spirit::qi::ureal_policies::parse_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real_policies.hpp, строка 59 · function

```
bool boost::spirit::qi::ureal_policies::parse_sign(Iterator &,Iterator const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–62

```
61 Возвращает false
```

<a id="sym-1751097"></a>

## boost::spirit::qi::ureal_policies::parse_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real_policies.hpp, строка 66 · function

```
bool boost::spirit::qi::ureal_policies::parse_n(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 66–73

```
68 Операция — typedef extract_uint<Attribute, 10, 1 , traits::max_digits10<T>::value // See notes on max_digits10 above , false, true> extract_uint;
72 Возвращает extract_uint::call(first, last, attr_)
```

<a id="sym-1751098"></a>

## boost::spirit::qi::ureal_policies::ignore_excess_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real_policies.hpp, строка 78 · function

```
std::size_t boost::spirit::qi::ureal_policies::ignore_excess_digits(Iterator & first,Iterator const & last)
```

AST · строки 78–84

```
80 Объявляет — Iterator save = first;
81 Если (extract_uint<unused_type, 10, 1, -1>::call(first, last, unused))
82   Возвращает static_cast<std::size_t>(std::distance(save, first))
83 Возвращает 0
```

<a id="sym-1751099"></a>

## boost::spirit::qi::ureal_policies::parse_dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real_policies.hpp, строка 88 · function

```
bool boost::spirit::qi::ureal_policies::parse_dot(Iterator & first,Iterator const & last)
```

AST · строки 88–94

```
90 Если (first == last || *first != '.')
91   Возвращает false
92 Операция — ++first
93 Возвращает true
```

<a id="sym-1751100"></a>

## boost::spirit::qi::ureal_policies::parse_frac_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real_policies.hpp, строка 98 · function

```
bool boost::spirit::qi::ureal_policies::parse_frac_n(Iterator & first,Iterator const & last,Attribute & attr_,int & frac_digits)
```

AST · строки 98–120

```
100 Объявляет — Iterator savef = first;
101 Объявляет — bool r = extract_uint<Attribute, 10, 1, -1, true, true>::call(first, last, attr_);
102 Если (r)
104   Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER < 1900
105     Операция — # pragma warning(push)
106     Операция — # pragma warning(disable: 4127) // conditional expression is constant
110   Если (!is_same<T, unused_type>::value)
111     Записывает в frac_digits значение static_cast<int>(std::distance(savef, first))
113   Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER < 1900
114     Операция — # pragma warning(pop)
117   Вызывает extract_uint<unused_type, 10, 1, -1>::call(first, last, unused)
119 Возвращает r
```

<a id="sym-1751101"></a>

## boost::spirit::qi::ureal_policies::parse_exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real_policies.hpp, строка 124 · function

```
bool boost::spirit::qi::ureal_policies::parse_exp(Iterator & first,Iterator const & last)
```

AST · строки 124–130

```
126 Если (first == last || (*first != 'e' && *first != 'E'))
127   Возвращает false
128 Операция — ++first
129 Возвращает true
```

<a id="sym-1751102"></a>

## boost::spirit::qi::ureal_policies::parse_exp_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real_policies.hpp, строка 134 · function

```
bool boost::spirit::qi::ureal_policies::parse_exp_n(Iterator & first,Iterator const & last,int & attr_)
```

AST · строки 134–137

```
136 Возвращает extract_int<int, 10, 1, -1>::call(first, last, attr_)
```

<a id="sym-1751103"></a>

## boost::spirit::qi::ureal_policies::parse_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real_policies.hpp, строка 155 · function

```
bool boost::spirit::qi::ureal_policies::parse_nan(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 155–182

```
157 Если (first == last)
158   Возвращает false
160 Если (*first != 'n' && *first != 'N')
161   Возвращает false
164 Если (detail::string_parse("nan", "NAN", first, last, unused))
166   Если (first != last && *first == '(')
169     Объявляет — Iterator i = first;
171     Цикл с условием — while (++i != last && *i != ')')
172       Операция — ;
173     Если (i == last)
174       Возвращает false
176     Записывает в first значение ++i
178   Записывает в attr_ значение std::numeric_limits<T>::quiet_NaN()
179   Возвращает true
181 Возвращает false
```

<a id="sym-1751104"></a>

## boost::spirit::qi::ureal_policies::parse_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real_policies.hpp, строка 186 · function

```
bool boost::spirit::qi::ureal_policies::parse_inf(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 186–203

```
188 Если (first == last)
189   Возвращает false
191 Если (*first != 'i' && *first != 'I')
192   Возвращает false
195 Если (detail::string_parse("inf", "INF", first, last, unused))
198   Вызывает detail::string_parse("inity", "INITY", first, last, unused)
199   Записывает в attr_ значение std::numeric_limits<T>::infinity()
200   Возвращает true
202 Возвращает false
```

<a id="sym-1751105"></a>

## boost::spirit::qi::real_policies::parse_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/real_policies.hpp, строка 214 · function

```
bool boost::spirit::qi::real_policies::parse_sign(Iterator & first,Iterator const & last)
```

Возвращает результат extract_sign с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает extract_sign(first, last)
```

<a id="sym-1751106"></a>

## boost::spirit::qi::any_uint_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/uint.hpp, строка 236 · function

```
bool boost::spirit::qi::any_uint_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 236–243

```
240 Операция — typedef extract_uint<T, Radix, MinDigits, MaxDigits> extract;
241 Вызывает qi::skip_over(first, last, skipper)
242 Возвращает extract::call(first, last, attr_)
```

<a id="sym-1751107"></a>

## boost::spirit::qi::any_uint_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/uint.hpp, строка 246 · function

```
info boost::spirit::qi::any_uint_parser::what(Context &) const
```

Возвращает результат info с аргументами "unsigned-integer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает info("unsigned-integer")
```

<a id="sym-1751108"></a>

## boost::spirit::qi::literal_uint_parser::literal_uint_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/uint.hpp, строка 265 · function

```
boost::spirit::qi::literal_uint_parser::literal_uint_parser(Value const & n)
```

AST · строки 265–265

```
265 Инициализирует — : n_(n)
265 Пустое тело функции.
```

<a id="sym-1751109"></a>

## boost::spirit::qi::literal_uint_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/uint.hpp, строка 274 · function

```
bool boost::spirit::qi::literal_uint_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_param) const
```

AST · строки 274–292

```
278 Операция — typedef extract_uint<T, Radix, MinDigits, MaxDigits> extract;
279 Вызывает qi::skip_over(first, last, skipper)
281 Объявляет — Iterator save = first;
282 Объявляет — T attr_;
284 Если (extract::call(first, last, attr_) && (attr_ == n_))
286   Вызывает traits::assign_to(attr_, attr_param)
287   Возвращает true
290 Записывает в first значение save
291 Возвращает false
```

<a id="sym-1751110"></a>

## boost::spirit::qi::literal_uint_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/uint.hpp, строка 295 · function

```
info boost::spirit::qi::literal_uint_parser::what(Context &) const
```

Возвращает результат info с аргументами "unsigned-integer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает info("unsigned-integer")
```

<a id="sym-1751111"></a>

## boost::spirit::qi::make_uint::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/uint.hpp, строка 311 · function

```
result_type boost::spirit::qi::make_uint::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает result_type()
```

<a id="sym-1751112"></a>

## boost::spirit::qi::make_direct_uint::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/uint.hpp, строка 324 · function

```
result_type boost::spirit::qi::make_direct_uint::operator ()(Terminal const & term,unused_type) const
```

AST · строки 324–327

```
326 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1751113"></a>

## boost::spirit::qi::make_literal_uint::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/numeric/uint.hpp, строка 336 · function

```
result_type boost::spirit::qi::make_literal_uint::operator ()(Terminal const & term,unused_type) const
```

AST · строки 336–339

```
338 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1751114"></a>

## boost::spirit::qi::alternative::alternative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/alternative.hpp, строка 68 · function

```
boost::spirit::qi::alternative::alternative(Elements const & elements_)
```

AST · строки 68–69

```
69 Инициализирует — : elements(elements_)
69 Пустое тело функции.
```

<a id="sym-1751115"></a>

## boost::spirit::qi::alternative::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/alternative.hpp, строка 73 · function

```
bool boost::spirit::qi::alternative::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 73–82

```
77 Объявляет — detail::alternative_function<Iterator, Context, Skipper, Attribute> f(first, last, context, skipper, attr_);
81 Возвращает fusion::any(elements, f)
```

<a id="sym-1751116"></a>

## boost::spirit::qi::alternative::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/alternative.hpp, строка 85 · function

```
info boost::spirit::qi::alternative::what(Context & context) const
```

AST · строки 85–91

```
87 Объявляет — info result("alternative");
88 Вызывает fusion::for_each(elements, spirit::detail::what_function<Context>(result, context))
90 Возвращает result
```

<a id="sym-1751117"></a>

## boost::spirit::qi::and_predicate::and_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/and_predicate.hpp, строка 48 · function

```
boost::spirit::qi::and_predicate::and_predicate(Subject const & subject_)
```

AST · строки 48–49

```
49 Инициализирует — : subject(subject_)
49 Пустое тело функции.
```

<a id="sym-1751118"></a>

## boost::spirit::qi::and_predicate::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/and_predicate.hpp, строка 53 · function

```
bool boost::spirit::qi::and_predicate::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute &) const
```

AST · строки 53–59

```
57 Объявляет — Iterator i = first;
58 Возвращает subject.parse(i, last, context, skipper, unused)
```

<a id="sym-1751119"></a>

## boost::spirit::qi::and_predicate::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/and_predicate.hpp, строка 62 · function

```
info boost::spirit::qi::and_predicate::what(Context & context) const
```

AST · строки 62–65

```
64 Возвращает info("and-predicate", subject.what(context))
```

<a id="sym-1751120"></a>

## boost::spirit::qi::difference::difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/difference.hpp, строка 51 · function

```
boost::spirit::qi::difference::difference(Left const & left_,Right const & right_)
```

AST · строки 51–52

```
52 Инициализирует — : left(left_), right(right_)
52 Пустое тело функции.
```

<a id="sym-1751121"></a>

## boost::spirit::qi::difference::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/difference.hpp, строка 56 · function

```
bool boost::spirit::qi::difference::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 56–77

```
68 Объявляет — Iterator start = first;
69 Если (right.parse(first, last, context, skipper, unused))
72   Записывает в first значение start
73   Возвращает false
76 Возвращает left.parse(first, last, context, skipper, attr_)
```

<a id="sym-1751122"></a>

## boost::spirit::qi::difference::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/difference.hpp, строка 80 · function

```
info boost::spirit::qi::difference::what(Context & context) const
```

AST · строки 80–84

```
82 Возвращает info("difference", std::make_pair(left.what(context), right.what(context)))
```

<a id="sym-1751123"></a>

## boost::spirit::qi::expect_operator::expect_operator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/expect.hpp, строка 46 · function

```
boost::spirit::qi::expect_operator::expect_operator(Elements const & elements)
```

AST · строки 46–47

```
47 Инициализирует — : sequence_base<expect_operator<Elements>, Elements>(elements)
47 Пустое тело функции.
```

<a id="sym-1751124"></a>

## boost::spirit::qi::expect_operator::fail_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/expect.hpp, строка 55 · function

```
detail::expect_function<Iterator,Context,Skipper,expectation_failure<Iterator>> boost::spirit::qi::expect_operator::fail_function(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper)
```

AST · строки 55–62

```
59 Возвращает detail::expect_function< Iterator, Context, Skipper, expectation_failure<Iterator> > (first, last, context, skipper)
```

<a id="sym-1751125"></a>

## boost::spirit::qi::expect_operator::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/expect.hpp, строка 64 · function

```
std::string boost::spirit::qi::expect_operator::id() const
```

AST · строки 64–64

```
64 Возвращает "expect_operator"
```

<a id="sym-1751126"></a>

## boost::spirit::qi::kleene::kleene

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/kleene.hpp, строка 61 · function

```
boost::spirit::qi::kleene::kleene(Subject const & subject_)
```

AST · строки 61–62

```
62 Инициализирует — : subject(subject_)
62 Пустое тело функции.
```

<a id="sym-1751127"></a>

## boost::spirit::qi::kleene::parse_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/kleene.hpp, строка 65 · function

```
bool boost::spirit::qi::kleene::parse_container(F f) const
```

AST · строки 65–70

```
67 Цикл с условием — while (!f (subject))
68   Операция — ;
69 Возвращает true
```

<a id="sym-1751128"></a>

## boost::spirit::qi::kleene::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/kleene.hpp, строка 74 · function

```
bool boost::spirit::qi::kleene::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 74–90

```
79 Вызывает traits::make_container(attr_)
81 Операция — typedef detail::fail_function<Iterator, Context, Skipper> fail_function;
84 Объявляет — Iterator iter = first;
85 Объявляет — fail_function f(iter, last, context, skipper);
86 Вызывает parse_container(detail::make_pass_container(f, attr_))
88 Записывает в first значение f.first
89 Возвращает true
```

<a id="sym-1751129"></a>

## boost::spirit::qi::kleene::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/kleene.hpp, строка 93 · function

```
info boost::spirit::qi::kleene::what(Context & context) const
```

AST · строки 93–96

```
95 Возвращает info("kleene", subject.what(context))
```

<a id="sym-1751130"></a>

## boost::spirit::qi::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/list.hpp, строка 60 · function

```
boost::spirit::qi::list::list(Left const & left_,Right const & right_)
```

AST · строки 60–61

```
61 Инициализирует — : left(left_), right(right_)
61 Пустое тело функции.
```

<a id="sym-1751131"></a>

## boost::spirit::qi::list::parse_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/list.hpp, строка 64 · function

```
bool boost::spirit::qi::list::parse_container(F f) const
```

AST · строки 64–79

```
67 Если (f (left))
68   Возвращает false
70 Объявляет — typename F::iterator_type save = f.f.first;
71 Цикл с условием — while (right.parse(f.f.first, f.f.last, f.f.context, f.f.skipper, unused) && !f (left))
74   Записывает в save значение f.f.first
77 Записывает в f.f.first значение save
78 Возвращает true
```

<a id="sym-1751132"></a>

## boost::spirit::qi::list::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/list.hpp, строка 83 · function

```
bool boost::spirit::qi::list::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 83–100

```
87 Операция — typedef detail::fail_function<Iterator, Context, Skipper> fail_function;
91 Вызывает traits::make_container(attr_)
93 Объявляет — Iterator iter = first;
94 Объявляет — fail_function f(iter, last, context, skipper);
95 Если (!parse_container(detail::make_pass_container(f, attr_)))
96   Возвращает false
98 Записывает в first значение f.first
99 Возвращает true
```

<a id="sym-1751133"></a>

## boost::spirit::qi::list::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/list.hpp, строка 103 · function

```
info boost::spirit::qi::list::what(Context & context) const
```

AST · строки 103–107

```
105 Возвращает info("list", std::make_pair(left.what(context), right.what(context)))
```

<a id="sym-1751134"></a>

## boost::spirit::qi::not_predicate::not_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/not_predicate.hpp, строка 47 · function

```
boost::spirit::qi::not_predicate::not_predicate(Subject const & subject_)
```

AST · строки 47–48

```
48 Инициализирует — : subject(subject_)
48 Пустое тело функции.
```

<a id="sym-1751135"></a>

## boost::spirit::qi::not_predicate::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/not_predicate.hpp, строка 52 · function

```
bool boost::spirit::qi::not_predicate::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute &) const
```

AST · строки 52–58

```
56 Объявляет — Iterator i = first;
57 Возвращает !subject.parse(i, last, context, skipper, unused)
```

<a id="sym-1751136"></a>

## boost::spirit::qi::not_predicate::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/not_predicate.hpp, строка 61 · function

```
info boost::spirit::qi::not_predicate::what(Context & context) const
```

AST · строки 61–64

```
63 Возвращает info("not-predicate", subject.what(context))
```

<a id="sym-1751137"></a>

## boost::spirit::qi::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/optional.hpp, строка 60 · function

```
boost::spirit::qi::optional::optional(Subject const & subject_)
```

AST · строки 60–61

```
61 Инициализирует — : subject(subject_)
61 Пустое тело функции.
```

<a id="sym-1751138"></a>

## boost::spirit::qi::optional::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/optional.hpp, строка 65 · function

```
bool boost::spirit::qi::optional::parse_impl(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_,mpl::false_) const
```

AST с фрагментами · строки 65–79

```
70 Объявляет — typename spirit::result_of::optional_value<Attribute>::type val = typename spirit::result_of::optional_value<Attribute>::type();
73 Если (subject.parse(first, last, context, skipper, val))
76   Вызывает spirit::traits::assign_to(val, attr_)
78 Возвращает true
```

<a id="sym-1751139"></a>

## boost::spirit::qi::optional::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/optional.hpp, строка 83 · function

```
bool boost::spirit::qi::optional::parse_impl(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_,mpl::true_) const
```

AST · строки 83–89

```
87 Вызывает subject.parse(first, last, context, skipper, attr_)
88 Возвращает true
```

<a id="sym-1751140"></a>

## boost::spirit::qi::optional::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/optional.hpp, строка 93 · function

```
bool boost::spirit::qi::optional::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 93–102

```
97 Операция — typedef typename spirit::result_of::optional_value<Attribute>::type attribute_type;
100 Возвращает parse_impl(first, last, context, skipper, attr_ , traits::is_container<attribute_type>())
```

<a id="sym-1751141"></a>

## boost::spirit::qi::optional::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/optional.hpp, строка 105 · function

```
info boost::spirit::qi::optional::what(Context & context) const
```

AST · строки 105–108

```
107 Возвращает info("optional", subject.what(context))
```

<a id="sym-1751142"></a>

## boost::spirit::qi::permutation::permutation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/permutation.hpp, строка 66 · function

```
boost::spirit::qi::permutation::permutation(Elements const & elements_)
```

AST · строки 66–67

```
67 Инициализирует — : elements(elements_)
67 Пустое тело функции.
```

<a id="sym-1751143"></a>

## boost::spirit::qi::permutation::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/permutation.hpp, строка 71 · function

```
bool boost::spirit::qi::permutation::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 71–98

```
75 Операция — typedef traits::attribute_not_unused<Context, Iterator> predicate;
76 Объявляет — detail::permute_function<Iterator, Context, Skipper> f(first, last, context, skipper);
79 Объявляет — boost::array<bool, fusion::result_of::size<Elements>::value> flags;
80 Вызывает flags.fill(false)
83 Объявляет — typename traits::wrap_if_not_tuple<Attribute>::type attr_local(attr_);
90 Объявляет — bool result = false;
91 Записывает в f.taken значение flags.begin()
92 Цикл с условием — while (spirit::any_if_ns(elements, attr_local, f, predicate()))
94   Записывает в f.taken значение flags.begin()
95   Записывает в result значение true
97 Возвращает result
```

<a id="sym-1751144"></a>

## boost::spirit::qi::permutation::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/permutation.hpp, строка 101 · function

```
info boost::spirit::qi::permutation::what(Context & context) const
```

AST · строки 101–107

```
103 Объявляет — info result("permutation");
104 Вызывает fusion::for_each(elements, spirit::detail::what_function<Context>(result, context))
106 Возвращает result
```

<a id="sym-1751145"></a>

## boost::spirit::qi::plus::plus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/plus.hpp, строка 58 · function

```
boost::spirit::qi::plus::plus(Subject const & subject_)
```

AST · строки 58–59

```
59 Инициализирует — : subject(subject_)
59 Пустое тело функции.
```

<a id="sym-1751146"></a>

## boost::spirit::qi::plus::parse_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/plus.hpp, строка 62 · function

```
bool boost::spirit::qi::plus::parse_container(F f) const
```

AST · строки 62–71

```
65 Если (f (subject))
66   Возвращает false
68 Цикл с условием — while (!f (subject))
69   Операция — ;
70 Возвращает true
```

<a id="sym-1751147"></a>

## boost::spirit::qi::plus::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/plus.hpp, строка 75 · function

```
bool boost::spirit::qi::plus::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 75–92

```
79 Операция — typedef detail::fail_function<Iterator, Context, Skipper> fail_function;
83 Вызывает traits::make_container(attr_)
85 Объявляет — Iterator iter = first;
86 Объявляет — fail_function f(iter, last, context, skipper);
87 Если (!parse_container(detail::make_pass_container(f, attr_)))
88   Возвращает false
90 Записывает в first значение f.first
91 Возвращает true
```

<a id="sym-1751148"></a>

## boost::spirit::qi::plus::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/plus.hpp, строка 95 · function

```
info boost::spirit::qi::plus::what(Context & context) const
```

AST · строки 95–98

```
97 Возвращает info("plus", subject.what(context))
```

<a id="sym-1751149"></a>

## boost::spirit::qi::sequence::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/sequence.hpp, строка 42 · function

```
boost::spirit::qi::sequence::sequence(Elements const & elements)
```

AST · строки 42–43

```
43 Инициализирует — : sequence_base<sequence<Elements>, Elements>(elements)
43 Пустое тело функции.
```

<a id="sym-1751150"></a>

## boost::spirit::qi::sequence::fail_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/sequence.hpp, строка 49 · function

```
detail::fail_function<Iterator,Context,Skipper> boost::spirit::qi::sequence::fail_function(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper)
```

AST · строки 49–55

```
53 Возвращает detail::fail_function<Iterator, Context, Skipper> (first, last, context, skipper)
```

<a id="sym-1751151"></a>

## boost::spirit::qi::sequence::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/sequence.hpp, строка 57 · function

```
std::string boost::spirit::qi::sequence::id() const
```

AST · строки 57–57

```
57 Возвращает "sequence"
```

<a id="sym-1751152"></a>

## boost::spirit::qi::sequence_base::sequence_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/sequence_base.hpp, строка 63 · function

```
boost::spirit::qi::sequence_base::sequence_base(Elements const & elements_)
```

AST · строки 63–64

```
64 Инициализирует — : elements(elements_)
64 Пустое тело функции.
```

<a id="sym-1751153"></a>

## boost::spirit::qi::sequence_base::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/sequence_base.hpp, строка 69 · function

```
bool boost::spirit::qi::sequence_base::parse_impl(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_,mpl::false_) const
```

AST · строки 69–92

```
73 Объявляет — Iterator iter = first;
74 Операция — typedef traits::attribute_not_unused<Context, Iterator> predicate;
78 Операция — typedef typename attribute<Context, Iterator>::type_ attr_type_;
79 Объявляет — typename traits::wrap_if_not_tuple<Attribute , typename mpl::and_< traits::one_element_sequence<attr_type_> , mpl::not_<traits::one_element_sequence<Attribute> > >::type >::type attr_local(attr_);
87 Если (spirit::any_if(elements, attr_local , Derived::fail_function(iter, last, context, skipper), predicate()))
89   Возвращает false
90 Записывает в first значение iter
91 Возвращает true
```

<a id="sym-1751154"></a>

## boost::spirit::qi::sequence_base::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/sequence_base.hpp, строка 97 · function

```
bool boost::spirit::qi::sequence_base::parse_impl(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_,mpl::true_) const
```

AST · строки 97–113

```
102 Вызывает traits::make_container(attr_)
104 Объявляет — Iterator iter = first;
106 Если (fusion::any(elements , detail::make_sequence_pass_container( Derived::fail_function(iter, last, context, skipper), attr_)) )
110   Возвращает false
111 Записывает в first значение iter
112 Возвращает true
```

<a id="sym-1751155"></a>

## boost::spirit::qi::sequence_base::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/sequence_base.hpp, строка 119 · function

```
bool boost::spirit::qi::sequence_base::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 119–125

```
123 Возвращает parse_impl(first, last, context, skipper, attr_ , traits::is_container<Attribute>())
```

<a id="sym-1751156"></a>

## boost::spirit::qi::sequence_base::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/sequence_base.hpp, строка 128 · function

```
info boost::spirit::qi::sequence_base::what(Context & context) const
```

AST · строки 128–134

```
130 Объявляет — info result(this->derived().id());
131 Вызывает fusion::for_each(elements, spirit::detail::what_function<Context>(result, context))
133 Возвращает result
```

<a id="sym-1751157"></a>

## boost::spirit::qi::sequential_or::sequential_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/sequential_or.hpp, строка 63 · function

```
boost::spirit::qi::sequential_or::sequential_or(Elements const & elements_)
```

AST · строки 63–64

```
64 Инициализирует — : elements(elements_)
64 Пустое тело функции.
```

<a id="sym-1751158"></a>

## boost::spirit::qi::sequential_or::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/sequential_or.hpp, строка 68 · function

```
bool boost::spirit::qi::sequential_or::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 68–84

```
72 Операция — typedef traits::attribute_not_unused<Context, Iterator> predicate;
73 Объявляет — detail::pass_function<Iterator, Context, Skipper> f(first, last, context, skipper);
77 Объявляет — typename traits::wrap_if_not_tuple<Attribute>::type attr_local(attr_);
83 Возвращает spirit::any_if_ns_so(elements, attr_local, f, predicate())
```

<a id="sym-1751159"></a>

## boost::spirit::qi::sequential_or::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/operator/sequential_or.hpp, строка 87 · function

```
info boost::spirit::qi::sequential_or::what(Context & context) const
```

AST · строки 87–93

```
89 Объявляет — info result("sequential-or");
90 Вызывает fusion::for_each(elements, spirit::detail::what_function<Context>(result, context))
92 Возвращает result
```

<a id="sym-1751160"></a>

## boost::spirit::qi::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse.hpp, строка 25 · function

```
bool boost::spirit::qi::parse(Iterator & first,Iterator last,Expr const & expr)
```

AST · строки 25–38

```
34 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ReadableIteratorConcept<Iterator>))
35 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ForwardTraversalConcept<Iterator>))
37 Возвращает detail::parse_impl<Expr>::call(first, last, expr)
```

<a id="sym-1751161"></a>

## boost::spirit::qi::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse.hpp, строка 42 · function

```
bool boost::spirit::qi::parse(Iterator const & first_,Iterator last,Expr const & expr)
```

AST · строки 42–49

```
47 Объявляет — Iterator first = first_;
48 Возвращает qi::parse(first, last, expr)
```

<a id="sym-1751162"></a>

## boost::spirit::qi::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse.hpp, строка 69 · function

```
bool boost::spirit::qi::parse(Iterator & first,Iterator last,Expr const & expr,Attr & attr)
```

AST · строки 69–89

```
79 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ReadableIteratorConcept<Iterator>))
80 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ForwardTraversalConcept<Iterator>))
85 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
87 Объявляет — typename detail::make_context<Attr>::type context(attr);
88 Возвращает compile<qi::domain>(expr).parse(first, last, context, unused, attr)
```

<a id="sym-1751163"></a>

## boost::spirit::qi::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse.hpp, строка 93 · function

```
bool boost::spirit::qi::parse(Iterator const & first_,Iterator last,Expr const & expr,Attr & attr)
```

AST · строки 93–101

```
99 Объявляет — Iterator first = first_;
100 Возвращает qi::parse(first, last, expr, attr)
```

<a id="sym-1751164"></a>

## boost::spirit::qi::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse.hpp, строка 106 · function

```
bool boost::spirit::qi::phrase_parse(Iterator & first,Iterator last,Expr const & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip=skip_flag::postskip)
```

AST · строки 106–122

```
117 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ReadableIteratorConcept<Iterator>))
118 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ForwardTraversalConcept<Iterator>))
120 Возвращает detail::phrase_parse_impl<Expr>::call( first, last, expr, skipper, post_skip)
```

<a id="sym-1751165"></a>

## boost::spirit::qi::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse.hpp, строка 126 · function

```
bool boost::spirit::qi::phrase_parse(Iterator const & first_,Iterator last,Expr const & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip=skip_flag::postskip)
```

AST · строки 126–135

```
133 Объявляет — Iterator first = first_;
134 Возвращает qi::phrase_parse(first, last, expr, skipper, post_skip)
```

<a id="sym-1751166"></a>

## boost::spirit::qi::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse.hpp, строка 140 · function

```
bool boost::spirit::qi::phrase_parse(Iterator & first,Iterator last,Expr const & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip,Attr & attr)
```

AST · строки 140–175

```
152 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ReadableIteratorConcept<Iterator>))
153 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ForwardTraversalConcept<Iterator>))
159 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
160 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Skipper)
162 Операция — typedef typename result_of::compile<qi::domain, Skipper>::type skipper_type;
165 Объявляет — skipper_type const skipper_ = compile<qi::domain>(skipper);
167 Объявляет — typename detail::make_context<Attr>::type context(attr);
168 Если (!compile<qi::domain>(expr).parse( first, last, context, skipper_, attr))
170   Возвращает false
172 Если (post_skip == skip_flag::postskip)
173   Вызывает qi::skip_over(first, last, skipper_)
174 Возвращает true
```

<a id="sym-1751167"></a>

## boost::spirit::qi::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse.hpp, строка 179 · function

```
bool boost::spirit::qi::phrase_parse(Iterator const & first_,Iterator last,Expr const & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip,Attr & attr)
```

AST · строки 179–189

```
187 Объявляет — Iterator first = first_;
188 Возвращает qi::phrase_parse(first, last, expr, skipper, post_skip, attr)
```

<a id="sym-1751168"></a>

## boost::spirit::qi::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse.hpp, строка 194 · function

```
bool boost::spirit::qi::phrase_parse(Iterator & first,Iterator last,Expr const & expr,Skipper const & skipper,Attr & attr)
```

Возвращает результат qi::phrase_parse с аргументами first, last, expr, skipper, skip_flag::postskip, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–202

```
201 Возвращает qi::phrase_parse(first, last, expr, skipper, skip_flag::postskip, attr)
```

<a id="sym-1751169"></a>

## boost::spirit::qi::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse.hpp, строка 206 · function

```
bool boost::spirit::qi::phrase_parse(Iterator const & first_,Iterator last,Expr const & expr,Skipper const & skipper,Attr & attr)
```

AST · строки 206–215

```
213 Объявляет — Iterator first = first_;
214 Возвращает qi::phrase_parse(first, last, expr, skipper, skip_flag::postskip, attr)
```

<a id="sym-1751170"></a>

## boost::spirit::qi::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse_attr.hpp, строка 44 · function

```
bool boost::spirit::qi::parse(Iterator & first,Iterator last,Expr const & expr,BOOST_PP_ENUM_BINARY_PARAMS (N,A,& attr))
```

AST · строки 44–67

```
54 Вызывает BOOST_CONCEPT_ASSERT((ForwardIterator<Iterator>))
59 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
61 Операция — typedef fusion::vector< BOOST_PP_ENUM(N, BOOST_SPIRIT_QI_ATTRIBUTE_REFERENCE, A) > vector_type;
65 Объявляет — vector_type lattr (BOOST_PP_ENUM_PARAMS(N, attr));
66 Возвращает compile<qi::domain>(expr).parse(first, last, unused, unused, lattr)
```

<a id="sym-1751171"></a>

## boost::spirit::qi::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse_attr.hpp, строка 72 · function

```
bool boost::spirit::qi::parse(Iterator const & first_,Iterator last,Expr const & expr,BOOST_PP_ENUM_BINARY_PARAMS (N,A,& attr))
```

AST · строки 72–80

```
78 Объявляет — Iterator first = first_;
79 Возвращает qi::parse(first, last, expr, BOOST_PP_ENUM_PARAMS(N, attr))
```

<a id="sym-1751172"></a>

## boost::spirit::qi::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse_attr.hpp, строка 86 · function

```
bool boost::spirit::qi::phrase_parse(Iterator & first,Iterator last,Expr const & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip,BOOST_PP_ENUM_BINARY_PARAMS (N,A,& attr))
```

AST · строки 86–124

```
98 Вызывает BOOST_CONCEPT_ASSERT((ForwardIterator<Iterator>))
104 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
105 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Skipper)
107 Операция — typedef typename result_of::compile<qi::domain, Skipper>::type skipper_type;
110 Объявляет — skipper_type const skipper_ = compile<qi::domain>(skipper);
112 Операция — typedef fusion::vector< BOOST_PP_ENUM(N, BOOST_SPIRIT_QI_ATTRIBUTE_REFERENCE, A) > vector_type;
116 Объявляет — vector_type lattr (BOOST_PP_ENUM_PARAMS(N, attr));
117 Если (!compile<qi::domain>(expr).parse( first, last, unused, skipper_, lattr))
119   Возвращает false
121 Если (post_skip == skip_flag::postskip)
122   Вызывает qi::skip_over(first, last, skipper_)
123 Возвращает true
```

<a id="sym-1751173"></a>

## boost::spirit::qi::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse_attr.hpp, строка 129 · function

```
bool boost::spirit::qi::phrase_parse(Iterator const & first_,Iterator last,Expr const & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip,BOOST_PP_ENUM_BINARY_PARAMS (N,A,& attr))
```

AST · строки 129–140

```
137 Объявляет — Iterator first = first_;
138 Возвращает qi::phrase_parse(first, last, expr, skipper, post_skip , BOOST_PP_ENUM_PARAMS(N, attr))
```

<a id="sym-1751174"></a>

## boost::spirit::qi::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse_attr.hpp, строка 146 · function

```
bool boost::spirit::qi::phrase_parse(Iterator & first,Iterator last,Expr const & expr,Skipper const & skipper,BOOST_PP_ENUM_BINARY_PARAMS (N,A,& attr))
```

AST · строки 146–155

```
153 Возвращает qi::phrase_parse(first, last, expr, skipper, skip_flag::postskip , BOOST_PP_ENUM_PARAMS(N, attr))
```

<a id="sym-1751175"></a>

## boost::spirit::qi::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parse_attr.hpp, строка 160 · function

```
bool boost::spirit::qi::phrase_parse(Iterator const & first_,Iterator last,Expr const & expr,Skipper const & skipper,BOOST_PP_ENUM_BINARY_PARAMS (N,A,& attr))
```

AST · строки 160–170

```
167 Объявляет — Iterator first = first_;
168 Возвращает qi::phrase_parse(first, last, expr, skipper, skip_flag::postskip , BOOST_PP_ENUM_PARAMS(N, attr))
```

<a id="sym-1751176"></a>

## boost::spirit::qi::parser::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/parser.hpp, строка 47 · function

```
Derived const & boost::spirit::qi::parser::derived() const
```

Границы Ctags · строки 47–50

```
49 Возвращает *static_cast<Derived const*>(this)
```

<a id="sym-1751177"></a>

## boost::spirit::qi::reference::reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/reference.hpp, строка 31 · function

```
boost::spirit::qi::reference::reference(Subject & subject)
```

AST · строки 31–32

```
32 Инициализирует — : ref(subject)
32 Пустое тело функции.
```

<a id="sym-1751178"></a>

## boost::spirit::qi::reference::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/reference.hpp, строка 39 · function

```
bool boost::spirit::qi::reference::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 39–44

```
43 Возвращает ref.get().parse(first, last, context, skipper, attr_)
```

<a id="sym-1751179"></a>

## boost::spirit::qi::reference::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/reference.hpp, строка 47 · function

```
info boost::spirit::qi::reference::what(Context & context) const
```

AST · строки 47–51

```
50 Возвращает ref.get().what(context)
```

<a id="sym-1751180"></a>

## boost::spirit::qi::BOOST_SCOPED_ENUM_START

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/skip_flag.hpp, строка 19 · function

```
boost::spirit::qi::BOOST_SCOPED_ENUM_START(skip_flag)
```

Текст тела в диапазоне Ctags · строки 19–23

```
21 Строка реализации — postskip,           // force post-skipping in phrase_parse()
22 Строка реализации — dont_postskip       // inhibit post-skipping in phrase_parse()
```

<a id="sym-1751181"></a>

## boost::spirit::qi::skip_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/skip_over.hpp, строка 25 · function

```
void boost::spirit::qi::skip_over(Iterator & first,Iterator const & last,T const & skipper)
```

AST · строки 25–29

```
27 Цикл с условием — while (skipper.parse(first, last, unused, unused, unused)) /***/
28   Операция — ;
```

<a id="sym-1751182"></a>

## boost::spirit::qi::skip_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/skip_over.hpp, строка 32 · function

```
void boost::spirit::qi::skip_over(Iterator &,Iterator const &,unused_type)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1751183"></a>

## boost::spirit::qi::skip_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/skip_over.hpp, строка 37 · function

```
void boost::spirit::qi::skip_over(Iterator &,Iterator const &,detail::unused_skipper<Skipper> const &)
```

AST · строки 37–40

```
39 Пустое тело функции.
```

<a id="sym-1751184"></a>

## boost::spirit::qi::detail::match_manip::match_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 43 · function

```
boost::spirit::qi::detail::match_manip::match_manip(Expr const & xpr,Skipper const & s,Attribute & a)
```

AST · строки 43–44

```
44 Инициализирует — : expr(xpr), skipper(s), attr(a), post_skip(skip_flag::postskip)
44 Пустое тело функции.
```

<a id="sym-1751185"></a>

## boost::spirit::qi::detail::match_manip::match_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 46 · function

```
boost::spirit::qi::detail::match_manip::match_manip(Expr const & xpr,Skipper const & s,BOOST_SCOPED_ENUM (skip_flag)ps,Attribute & a)
```

AST · строки 46–48

```
48 Инициализирует — : expr(xpr), skipper(s), attr(a), post_skip(ps)
48 Пустое тело функции.
```

<a id="sym-1751186"></a>

## boost::spirit::qi::detail::match_manip::BOOST_SCOPED_ENUM

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 53 · prototype

```
boost::spirit::qi::detail::match_manip::BOOST_SCOPED_ENUM(skip_flag) const
```

[Одноимённые определения макроса](macros.md#macro-131)

<a id="sym-1751187"></a>

## boost::spirit::qi::detail::match_manip::match_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 59 · function

```
boost::spirit::qi::detail::match_manip::match_manip(Expr const & xpr,Skipper const & s,Attribute & a)
```

AST · строки 59–60

```
60 Инициализирует — : expr(xpr), skipper(s), attr(a), post_skip(skip_flag::postskip)
60 Пустое тело функции.
```

<a id="sym-1751188"></a>

## boost::spirit::qi::detail::match_manip::match_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 62 · function

```
boost::spirit::qi::detail::match_manip::match_manip(Expr const & xpr,Skipper const & s,BOOST_SCOPED_ENUM (skip_flag)ps,Attribute & a)
```

AST · строки 62–64

```
64 Инициализирует — : expr(xpr), skipper(s), attr(a), post_skip(ps)
64 Пустое тело функции.
```

<a id="sym-1751189"></a>

## boost::spirit::qi::detail::match_manip::BOOST_SCOPED_ENUM

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 69 · prototype

```
boost::spirit::qi::detail::match_manip::BOOST_SCOPED_ENUM(skip_flag) const
```

[Одноимённые определения макроса](macros.md#macro-131)

<a id="sym-1751190"></a>

## boost::spirit::qi::detail::match_manip::match_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 75 · function

```
boost::spirit::qi::detail::match_manip::match_manip(Expr const & xpr,Skipper const & s,Attribute & a)
```

AST · строки 75–76

```
76 Инициализирует — : expr(xpr), skipper(s), attr(a), post_skip(skip_flag::postskip)
76 Пустое тело функции.
```

<a id="sym-1751191"></a>

## boost::spirit::qi::detail::match_manip::match_manip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 78 · function

```
boost::spirit::qi::detail::match_manip::match_manip(Expr const & xpr,Skipper const & s,BOOST_SCOPED_ENUM (skip_flag)ps,Attribute & a)
```

AST · строки 78–80

```
80 Инициализирует — : expr(xpr), skipper(s), attr(a), post_skip(ps)
80 Пустое тело функции.
```

<a id="sym-1751192"></a>

## boost::spirit::qi::detail::match_manip::BOOST_SCOPED_ENUM

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 85 · prototype

```
boost::spirit::qi::detail::match_manip::BOOST_SCOPED_ENUM(skip_flag) const
```

[Одноимённые определения макроса](macros.md#macro-131)

<a id="sym-1751193"></a>

## boost::spirit::qi::detail::match::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 100 · prototype

```
boost::spirit::qi::detail::match::BOOST_SPIRIT_ASSERT_MATCH(qi::domain,Expr)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
Report invalid expression error as early as possible.
If you got an error_invalid_expression error message here,
then the expression (expr) is not a valid spirit qi expression.
Did you intend to use the auto_ facilities while forgetting to
#include <boost/spirit/include/qi_match_auto.hpp>?
```

<a id="sym-1751194"></a>

## boost::spirit::qi::detail::match::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 109 · function

```
type boost::spirit::qi::detail::match::call(Expr const & expr)
```

Возвращает результат type с аргументами expr, unused, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает type(expr, unused, unused)
```

<a id="sym-1751195"></a>

## boost::spirit::qi::detail::phrase_match::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 124 · prototype

```
boost::spirit::qi::detail::phrase_match::BOOST_SPIRIT_ASSERT_MATCH(qi::domain,Expr)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
Report invalid expression error as early as possible.
If you got an error_invalid_expression error message here,
then the expression (expr) is not a valid spirit qi expression.
Did you intend to use the auto_ facilities while forgetting to
#include <boost/spirit/include/qi_match_auto.hpp>?
```

<a id="sym-1751196"></a>

## boost::spirit::qi::detail::phrase_match::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 133 · function

```
type boost::spirit::qi::detail::phrase_match::call(Expr const & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip)
```

AST · строки 133–143

```
141 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Skipper)
142 Возвращает type(expr, skipper, post_skip, unused)
```

<a id="sym-1751197"></a>

## boost::spirit::qi::detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 150 · function

```
std::basic_istream<Char,Traits> & boost::spirit::qi::detail::operator >>(std::basic_istream<Char,Traits> & is,match_manip<Expr,CopyExpr,CopyAttr> const & fm)
```

AST · строки 150–162

```
153 Операция — typedef spirit::basic_istream_iterator<Char, Traits> input_iterator;
155 Объявляет — input_iterator f(is);
156 Объявляет — input_iterator l;
157 Если (!qi::parse(f, l, fm.expr))
159   Вызывает is.setstate(std::basic_istream<Char, Traits>::failbit)
161 Возвращает is
```

<a id="sym-1751198"></a>

## boost::spirit::qi::detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 169 · function

```
std::basic_istream<Char,Traits> & boost::spirit::qi::detail::operator >>(std::basic_istream<Char,Traits> & is,match_manip<Expr,CopyExpr,CopyAttr,unused_type,Attribute> const & fm)
```

AST · строки 169–181

```
172 Операция — typedef spirit::basic_istream_iterator<Char, Traits> input_iterator;
174 Объявляет — input_iterator f(is);
175 Объявляет — input_iterator l;
176 Если (!qi::parse(f, l, fm.expr, fm.attr))
178   Вызывает is.setstate(std::basic_istream<Char, Traits>::failbit)
180 Возвращает is
```

<a id="sym-1751199"></a>

## boost::spirit::qi::detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 188 · function

```
std::basic_istream<Char,Traits> & boost::spirit::qi::detail::operator >>(std::basic_istream<Char,Traits> & is,match_manip<Expr,CopyExpr,CopyAttr,Skipper> const & fm)
```

AST · строки 188–201

```
191 Операция — typedef spirit::basic_istream_iterator<Char, Traits> input_iterator;
193 Объявляет — input_iterator f(is);
194 Объявляет — input_iterator l;
195 Если (!qi::phrase_parse( f, l, fm.expr, fm.skipper, fm.post_skip))
198   Вызывает is.setstate(std::basic_istream<Char, Traits>::failbit)
200 Возвращает is
```

<a id="sym-1751200"></a>

## boost::spirit::qi::detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip.hpp, строка 209 · function

```
std::basic_istream<Char,Traits> & boost::spirit::qi::detail::operator >>(std::basic_istream<Char,Traits> & is,match_manip<Expr,CopyExpr,CopyAttr,Attribute,Skipper> const & fm)
```

AST · строки 209–223

```
213 Операция — typedef spirit::basic_istream_iterator<Char, Traits> input_iterator;
215 Объявляет — input_iterator f(is);
216 Объявляет — input_iterator l;
217 Если (!qi::phrase_parse( f, l, fm.expr, fm.skipper, fm.post_skip, fm.attr))
220   Вызывает is.setstate(std::basic_istream<Char, Traits>::failbit)
222 Возвращает is
```

<a id="sym-1751201"></a>

## boost::spirit::qi::detail::match::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip_auto.hpp, строка 31 · function

```
type boost::spirit::qi::detail::match::call(Expr const & expr)
```

AST · строки 31–34

```
33 Возвращает type(create_parser<Expr>(), unused, const_cast<Expr&>(expr))
```

<a id="sym-1751202"></a>

## boost::spirit::qi::detail::phrase_match::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/detail/match_manip_auto.hpp, строка 47 · function

```
type boost::spirit::qi::detail::phrase_match::call(Expr const & expr,Skipper const & skipper,BOOST_SCOPED_ENUM (skip_flag)post_skip)
```

AST · строки 47–58

```
55 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Skipper)
56 Возвращает type(create_parser<Expr>(), skipper, post_skip , const_cast<Expr&>(expr))
```

<a id="sym-1751203"></a>

## boost::spirit::qi::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/match_manip.hpp, строка 28 · function

```
detail::match<Expr>::type boost::spirit::qi::match(Expr const & expr)
```

AST · строки 28–32

```
31 Возвращает detail::match<Expr>::call(expr)
```

<a id="sym-1751204"></a>

## boost::spirit::qi::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/match_manip.hpp, строка 38 · function

```
detail::match_manip<Expr,mpl::false_,mpl::false_,unused_type,Attribute> boost::spirit::qi::match(Expr const & xpr,Attribute & p)
```

AST · строки 38–50

```
42 Объявляет — using qi::detail::match_manip;
47 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
48 Возвращает match_manip<Expr, mpl::false_, mpl::false_, unused_type, Attribute>( xpr, unused, p)
```

<a id="sym-1751205"></a>

## boost::spirit::qi::phrase_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/match_manip.hpp, строка 55 · function

```
detail::phrase_match<Expr,Skipper>::type boost::spirit::qi::phrase_match(Expr const & expr,Skipper const & s,BOOST_SCOPED_ENUM (skip_flag)post_skip=skip_flag::postskip)
```

AST · строки 55–61

```
60 Возвращает detail::phrase_match<Expr, Skipper>::call(expr, s, post_skip)
```

<a id="sym-1751206"></a>

## boost::spirit::qi::phrase_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/match_manip.hpp, строка 67 · function

```
detail::match_manip<Expr,mpl::false_,mpl::false_,Skipper,Attribute> boost::spirit::qi::phrase_match(Expr const & xpr,Skipper const & s,BOOST_SCOPED_ENUM (skip_flag)post_skip,Attribute & p)
```

AST · строки 67–83

```
73 Объявляет — using qi::detail::match_manip;
79 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
80 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Skipper)
81 Возвращает match_manip<Expr, mpl::false_, mpl::false_, Skipper, Attribute>( xpr, s, post_skip, p)
```

<a id="sym-1751207"></a>

## boost::spirit::qi::phrase_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/match_manip.hpp, строка 89 · function

```
detail::match_manip<Expr,mpl::false_,mpl::false_,Skipper,Attribute> boost::spirit::qi::phrase_match(Expr const & xpr,Skipper const & s,Attribute & p)
```

AST · строки 89–104

```
94 Объявляет — using qi::detail::match_manip;
100 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
101 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Skipper)
102 Возвращает match_manip<Expr, mpl::false_, mpl::false_, Skipper, Attribute>( xpr, s, p)
```

<a id="sym-1751208"></a>

## boost::spirit::qi::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/match_manip.hpp, строка 109 · function

```
std::basic_istream<Char,Traits> & boost::spirit::qi::operator >>(std::basic_istream<Char,Traits> & is,parser<Derived> const & p)
```

AST · строки 109–120

```
111 Операция — typedef spirit::basic_istream_iterator<Char, Traits> input_iterator;
113 Объявляет — input_iterator f(is);
114 Объявляет — input_iterator l;
115 Если (!p.derived().parse(f, l, unused, unused, unused))
117   Вызывает is.setstate(std::basic_istream<Char, Traits>::failbit)
119 Возвращает is
```

<a id="sym-1751209"></a>

## boost::spirit::qi::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/match_manip_attr.hpp, строка 47 · function

```
detail::match_manip<Expr,mpl::false_,mpl::true_,unused_type,fusion::vector<BOOST_PP_ENUM (N,BOOST_SPIRIT_QI_ATTRIBUTE_REFERENCE,A)>> boost::spirit::qi::match(Expr const & xpr,BOOST_PP_ENUM_BINARY_PARAMS (N,A,& attr))
```

AST · строки 47–65

```
51 Объявляет — using qi::detail::match_manip;
56 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
58 Операция — typedef fusion::vector< BOOST_PP_ENUM(N, BOOST_SPIRIT_QI_ATTRIBUTE_REFERENCE, A) > vector_type;
62 Объявляет — vector_type attr (BOOST_PP_ENUM_PARAMS(N, attr));
63 Возвращает match_manip<Expr, mpl::false_, mpl::true_, unused_type, vector_type>( xpr, unused, attr)
```

<a id="sym-1751210"></a>

## boost::spirit::qi::phrase_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/match_manip_attr.hpp, строка 74 · function

```
detail::match_manip<Expr,mpl::false_,mpl::true_,Skipper,fusion::vector<BOOST_PP_ENUM (N,BOOST_SPIRIT_QI_ATTRIBUTE_REFERENCE,A)>> boost::spirit::qi::phrase_match(Expr const & xpr,Skipper const & s,BOOST_SCOPED_ENUM (skip_flag)post_skip,BOOST_PP_ENUM_BINARY_PARAMS (N,A,& attr))
```

AST · строки 74–96

```
80 Объявляет — using qi::detail::match_manip;
86 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
87 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Skipper)
89 Операция — typedef fusion::vector< BOOST_PP_ENUM(N, BOOST_SPIRIT_QI_ATTRIBUTE_REFERENCE, A) > vector_type;
93 Объявляет — vector_type attr (BOOST_PP_ENUM_PARAMS(N, attr));
94 Возвращает match_manip<Expr, mpl::false_, mpl::true_, Skipper, vector_type>( xpr, s, post_skip, attr)
```

<a id="sym-1751211"></a>

## boost::spirit::qi::phrase_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/match_manip_attr.hpp, строка 104 · function

```
detail::match_manip<Expr,mpl::false_,mpl::true_,Skipper,fusion::vector<BOOST_PP_ENUM (N,BOOST_SPIRIT_QI_ATTRIBUTE_REFERENCE,A)>> boost::spirit::qi::phrase_match(Expr const & xpr,Skipper const & s,BOOST_PP_ENUM_BINARY_PARAMS (N,A,& attr))
```

AST · строки 104–125

```
109 Объявляет — using qi::detail::match_manip;
115 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
116 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Skipper)
118 Операция — typedef fusion::vector< BOOST_PP_ENUM(N, BOOST_SPIRIT_QI_ATTRIBUTE_REFERENCE, A) > vector_type;
122 Объявляет — vector_type attr (BOOST_PP_ENUM_PARAMS(N, attr));
123 Возвращает match_manip<Expr, mpl::false_, mpl::true_, Skipper, vector_type>( xpr, s, attr)
```

<a id="sym-1751212"></a>

## boost::spirit::qi::detail::psbuf::psbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/stream.hpp, строка 55 · function

```
boost::spirit::qi::detail::psbuf::psbuf(Iterator first_,Iterator const & last_)
```

AST · строки 55–56

```
56 Инициализирует — : first(first_), last(last_)
56 Пустое тело функции.
```

<a id="sym-1751213"></a>

## boost::spirit::qi::detail::psbuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/stream.hpp, строка 59 · function

```
psbuf::int_type boost::spirit::qi::detail::psbuf::underflow()
```

Границы Ctags · строки 59–63

```
61 Возвращает first == last ? psbuf::traits_type::eof() : psbuf::traits_type::to_int_type(*first)
```

<a id="sym-1751214"></a>

## boost::spirit::qi::detail::psbuf::uflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/stream.hpp, строка 65 · function

```
psbuf::int_type boost::spirit::qi::detail::psbuf::uflow()
```

Границы Ctags · строки 65–69

```
67 Возвращает first == last ? psbuf::traits_type::eof() : psbuf::traits_type::to_int_type(*first++)
```

<a id="sym-1751215"></a>

## boost::spirit::qi::stream_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/stream.hpp, строка 92 · function

```
bool boost::spirit::qi::stream_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 92–109

```
96 Вызывает qi::skip_over(first, last, skipper)
98 Объявляет — detail::psbuf<Iterator> pseudobuf(first, last);
99 Объявляет — std::basic_istream<Char> in(&pseudobuf);
100 Операция — in >> attr_
103 Если (in)
104   Записывает в first значение pseudobuf.first
105   Возвращает true
108 Возвращает false
```

<a id="sym-1751216"></a>

## boost::spirit::qi::stream_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/stream.hpp, строка 112 · function

```
info boost::spirit::qi::stream_parser::what(Context &) const
```

Возвращает результат info с аргументами "stream". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает info("stream")
```

<a id="sym-1751217"></a>

## boost::spirit::qi::make_stream::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/stream/stream.hpp, строка 131 · function

```
result_type boost::spirit::qi::make_stream::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает result_type()
```

<a id="sym-1751218"></a>

## boost::spirit::qi::detail::tst_node::tst_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/detail/tst.hpp, строка 26 · function

```
boost::spirit::qi::detail::tst_node::tst_node(Char id_)
```

AST · строки 26–29

```
27 Инициализирует — : id(id_), data(0), lt(0), eq(0), gt(0)
28 Пустое тело функции.
```

<a id="sym-1751219"></a>

## boost::spirit::qi::detail::tst_node::destruct_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/detail/tst.hpp, строка 33 · function

```
void boost::spirit::qi::detail::tst_node::destruct_node(tst_node * p,Alloc * alloc)
```

AST · строки 33–44

```
35 Если (p)
37   Если (p->data)
38     Вызывает alloc->delete_data(p->data)
39   Вызывает destruct_node(p->lt, alloc)
40   Вызывает destruct_node(p->eq, alloc)
41   Вызывает destruct_node(p->gt, alloc)
42   Вызывает alloc->delete_node(p)
```

<a id="sym-1751220"></a>

## boost::spirit::qi::detail::tst_node::clone_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/detail/tst.hpp, строка 48 · function

```
tst_node * boost::spirit::qi::detail::tst_node::clone_node(tst_node * p,Alloc * alloc)
```

AST · строки 48–61

```
50 Если (p)
52   Объявляет — tst_node* clone = alloc->new_node(p->id);
53   Если (p->data)
54     Записывает в clone->data значение alloc->new_data(*p->data)
55   Записывает в clone->lt значение clone_node(p->lt, alloc)
56   Записывает в clone->eq значение clone_node(p->eq, alloc)
57   Записывает в clone->gt значение clone_node(p->gt, alloc)
58   Возвращает clone
60 Возвращает 0
```

<a id="sym-1751221"></a>

## boost::spirit::qi::detail::tst_node::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/detail/tst.hpp, строка 65 · function

```
T * boost::spirit::qi::detail::tst_node::find(tst_node * start,Iterator & first,Iterator last,Filter filter)
```

AST · строки 65–104

```
67 Если (first == last)
68   Возвращает 0
70 Объявляет — Iterator i = first;
71 Объявляет — Iterator latest = first;
72 Объявляет — tst_node* p = start;
73 Объявляет — T* found = 0;
75 Цикл с условием — while (p && i != last)
77   Объявляет — typename std::iterator_traits<Iterator>::value_type c = filter(*i);
81   Если (c == p->id)
83     Если (p->data)
85       Записывает в found значение p->data
86       Записывает в latest значение i
88     Записывает в p значение p->eq
89     Операция — i++
91   Иначе
91     Если (c < p->id)
93       Записывает в p значение p->lt
95     Иначе
97       Записывает в p значение p->gt
101 Если (found)
102   Записывает в first значение ++latest
103 Возвращает found
```

<a id="sym-1751222"></a>

## boost::spirit::qi::detail::tst_node::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/detail/tst.hpp, строка 108 · function

```
T * boost::spirit::qi::detail::tst_node::add(tst_node * & start,Iterator first,Iterator last,typename boost::call_traits<T>::param_type val,Alloc * alloc)
```

AST · строки 108–148

```
115 Если (first == last)
116   Возвращает 0
118 Объявляет — tst_node** pp = &start;
119 Цикл — for(;;)
121   Объявляет — typename std::iterator_traits<Iterator>::value_type c = *first;
125   Если (*pp == 0)
126     Записывает в *pp значение alloc->new_node(c)
127   Объявляет — tst_node* p = *pp;
129   Если (c == p->id)
131     Если (++first == last)
133       Если (p->data == 0)
134         Записывает в p->data значение alloc->new_data(val)
135       Возвращает p->data
137     Записывает в pp значение &p->eq
139   Иначе
139     Если (c < p->id)
141       Записывает в pp значение &p->lt
143     Иначе
145       Записывает в pp значение &p->gt
```

<a id="sym-1751223"></a>

## boost::spirit::qi::detail::tst_node::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/detail/tst.hpp, строка 152 · function

```
void boost::spirit::qi::detail::tst_node::remove(tst_node * & p,Iterator first,Iterator last,Alloc * alloc)
```

AST · строки 152–187

```
154 Если (p == 0 || first == last)
155   Завершает вызов без значения
157 Объявляет — typename std::iterator_traits<Iterator>::value_type c = *first;
161 Если (c == p->id)
163   Если (++first == last)
165     Если (p->data)
167       Вызывает alloc->delete_data(p->data)
168       Записывает в p->data значение 0
171   Вызывает remove(p->eq, first, last, alloc)
173 Иначе
173   Если (c < p->id)
175     Вызывает remove(p->lt, first, last, alloc)
177   Иначе
179     Вызывает remove(p->gt, first, last, alloc)
182 Если (p->data == 0 && p->lt == 0 && p->eq == 0 && p->gt == 0)
184   Вызывает alloc->delete_node(p)
185   Записывает в p значение 0
```

<a id="sym-1751224"></a>

## boost::spirit::qi::detail::tst_node::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/detail/tst.hpp, строка 191 · function

```
void boost::spirit::qi::detail::tst_node::for_each(tst_node * p,std::basic_string<Char> prefix,F f)
```

AST · строки 191–202

```
193 Если (p)
195   Вызывает for_each(p->lt, prefix, f)
196   Объявляет — std::basic_string<Char> s = prefix + p->id;
197   Вызывает for_each(p->eq, s, f)
198   Если (p->data)
199     Вызывает f(s, *p->data)
200   Вызывает for_each(p->gt, prefix, f)
```

<a id="sym-1751225"></a>

## boost::spirit::qi::literal_string::literal_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 92 · function

```
boost::spirit::qi::literal_string::literal_string(typename add_reference<String>::type str_)
```

AST · строки 92–94

```
93 Инициализирует — : str(str_)
94 Пустое тело функции.
```

<a id="sym-1751226"></a>

## boost::spirit::qi::literal_string::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 106 · function

```
bool boost::spirit::qi::literal_string::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 106–111

```
109 Вызывает qi::skip_over(first, last, skipper)
110 Возвращает detail::string_parse(str, first, last, attr_)
```

<a id="sym-1751227"></a>

## boost::spirit::qi::literal_string::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 114 · function

```
info boost::spirit::qi::literal_string::what(Context &) const
```

Возвращает результат info с аргументами "literal-string", str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает info("literal-string", str)
```

<a id="sym-1751228"></a>

## boost::spirit::qi::no_case_literal_string::no_case_literal_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 132 · function

```
boost::spirit::qi::no_case_literal_string::no_case_literal_string(char_type const * in,CharEncoding encoding)
```

AST · строки 132–149

```
133 Инициализирует — : str_lo(in) , str_hi(in)
136 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_MSVC, BOOST_TESTED_AT(1600))
137   Операция — (void)encoding
139 Объявляет — typename string_type::iterator loi = str_lo.begin();
140 Объявляет — typename string_type::iterator hii = str_hi.begin();
142 Цикл — for (; loi != str_lo.end(); ++loi, ++hii, ++in)
144   Операция — typedef typename CharEncoding::char_type encoded_char_type;
146   Записывает в *loi значение static_cast<char_type>(encoding.tolower(encoded_char_type(*loi)))
147   Записывает в *hii значение static_cast<char_type>(encoding.toupper(encoded_char_type(*hii)))
```

<a id="sym-1751229"></a>

## boost::spirit::qi::no_case_literal_string::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 161 · function

```
bool boost::spirit::qi::no_case_literal_string::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 161–166

```
164 Вызывает qi::skip_over(first, last, skipper)
165 Возвращает detail::string_parse(str_lo, str_hi, first, last, attr_)
```

<a id="sym-1751230"></a>

## boost::spirit::qi::no_case_literal_string::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 169 · function

```
info boost::spirit::qi::no_case_literal_string::what(Context &) const
```

Возвращает результат info с аргументами "no-case-literal-string", str_lo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает info("no-case-literal-string", str_lo)
```

<a id="sym-1751231"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 193 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(typename add_reference<const_string>::type str,unused_type) const
```

AST · строки 193–197

```
196 Возвращает op(str, no_case())
```

<a id="sym-1751232"></a>

## boost::spirit::qi::make_primitive::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 200 · function

```
result_type boost::spirit::qi::make_primitive::op(String const & str,mpl::false_) const
```

Возвращает результат result_type с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает result_type(str)
```

<a id="sym-1751233"></a>

## boost::spirit::qi::make_primitive::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 206 · function

```
result_type boost::spirit::qi::make_primitive::op(String const & str,mpl::true_) const
```

AST · строки 206–211

```
208 Объявляет — typename spirit::detail::get_encoding<Modifiers, spirit::char_encoding::standard>::type encoding;
210 Возвращает result_type(traits::get_c_string(str), encoding)
```

<a id="sym-1751234"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 231 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 231–234

```
233 Возвращает op(fusion::at_c<0>(term.args), no_case())
```

<a id="sym-1751235"></a>

## boost::spirit::qi::make_primitive::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 237 · function

```
result_type boost::spirit::qi::make_primitive::op(String const & str,mpl::false_) const
```

Возвращает результат result_type с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает result_type(str)
```

<a id="sym-1751236"></a>

## boost::spirit::qi::make_primitive::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 243 · function

```
result_type boost::spirit::qi::make_primitive::op(String const & str,mpl::true_) const
```

AST · строки 243–250

```
245 Операция — typedef typename traits::char_encoding_from_char< typename traits::char_type_of<A0>::type>::type encoding_type;
247 Объявляет — typename spirit::detail::get_encoding<Modifiers, encoding_type>::type encoding;
249 Возвращает result_type(traits::get_c_string(str), encoding)
```

<a id="sym-1751237"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 273 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 273–276

```
275 Возвращает op(fusion::at_c<0>(term.args), no_case())
```

<a id="sym-1751238"></a>

## boost::spirit::qi::make_primitive::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 279 · function

```
result_type boost::spirit::qi::make_primitive::op(String const & str,mpl::false_) const
```

Возвращает результат result_type с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает result_type(str)
```

<a id="sym-1751239"></a>

## boost::spirit::qi::make_primitive::op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/lit.hpp, строка 285 · function

```
result_type boost::spirit::qi::make_primitive::op(String const & str,mpl::true_) const
```

AST · строки 285–288

```
287 Возвращает result_type(traits::get_c_string(str), encoding())
```

<a id="sym-1751240"></a>

## boost::spirit::qi::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 66 · function

```
boost::spirit::qi::symbols::symbols(std::string const & name="symbols")
```

AST · строки 66–73

```
67 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(new Lookup()) , name_(name)
72 Пустое тело функции.
```

<a id="sym-1751241"></a>

## boost::spirit::qi::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 75 · function

```
boost::spirit::qi::symbols::symbols(symbols const & syms)
```

AST · строки 75–82

```
76 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(syms.lookup) , name_(syms.name_)
81 Пустое тело функции.
```

<a id="sym-1751242"></a>

## boost::spirit::qi::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 85 · function

```
boost::spirit::qi::symbols::symbols(symbols<Char,T,Lookup,Filter_> const & syms)
```

AST · строки 85–92

```
86 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(syms.lookup) , name_(syms.name_)
91 Пустое тело функции.
```

<a id="sym-1751243"></a>

## boost::spirit::qi::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 95 · function

```
boost::spirit::qi::symbols::symbols(Symbols const & syms,std::string const & name="symbols")
```

AST · строки 95–105

```
96 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(new Lookup()) , name_(name)
102 Объявляет — typename range_const_iterator<Symbols>::type si = boost::begin(syms);
103 Цикл с условием — while (si != boost::end(syms))
104   Вызывает add(*si++)
```

<a id="sym-1751244"></a>

## boost::spirit::qi::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 108 · function

```
boost::spirit::qi::symbols::symbols(Symbols const & syms,Data const & data,std::string const & name="symbols")
```

AST · строки 108–120

```
110 Инициализирует — : base_type(terminal::make(reference_(*this))) , add(*this) , remove(*this) , lookup(new Lookup()) , name_(name)
116 Объявляет — typename range_const_iterator<Symbols>::type si = boost::begin(syms);
117 Объявляет — typename range_const_iterator<Data>::type di = boost::begin(data);
118 Цикл с условием — while (si != boost::end(syms))
119   Вызывает add(*si++, *di++)
```

<a id="sym-1751245"></a>

## boost::spirit::qi::symbols::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 123 · function

```
symbols & boost::spirit::qi::symbols::operator =(symbols const & rhs)
```

AST · строки 123–128

```
125 Записывает в name_ значение rhs.name_
126 Записывает в *lookup значение *rhs.lookup
127 Возвращает *this
```

<a id="sym-1751246"></a>

## boost::spirit::qi::symbols::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 132 · function

```
symbols & boost::spirit::qi::symbols::operator =(symbols<Char,T,Lookup,Filter_> const & rhs)
```

AST · строки 132–137

```
134 Записывает в name_ значение rhs.name_
135 Записывает в *lookup значение *rhs.lookup
136 Возвращает *this
```

<a id="sym-1751247"></a>

## boost::spirit::qi::symbols::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 139 · function

```
void boost::spirit::qi::symbols::clear()
```

Передаёт управление lookup->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает lookup->clear()
```

<a id="sym-1751248"></a>

## boost::spirit::qi::symbols::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 149 · function

```
adder const & boost::spirit::qi::symbols::operator =(Str const & str)
```

AST · строки 149–153

```
151 Вызывает lookup->clear()
152 Возвращает add(str)
```

<a id="sym-1751249"></a>

## boost::spirit::qi::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 157 · function

```
adder const & boost::spirit::qi::operator +=(symbols & sym,Str const & str)
```

Возвращает результат sym.add с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает sym.add(str)
```

<a id="sym-1751250"></a>

## boost::spirit::qi::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 164 · function

```
remover const & boost::spirit::qi::operator -=(symbols & sym,Str const & str)
```

Возвращает результат sym.remove с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает sym.remove(str)
```

<a id="sym-1751251"></a>

## boost::spirit::qi::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 173 · function

```
adder const & boost::spirit::qi::operator +=(symbols & sym,Str & str)
```

Возвращает результат sym.add с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает sym.add(str)
```

<a id="sym-1751252"></a>

## boost::spirit::qi::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 181 · function

```
remover const & boost::spirit::qi::operator -=(symbols & sym,Str & str)
```

Возвращает результат sym.remove с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает sym.remove(str)
```

<a id="sym-1751253"></a>

## boost::spirit::qi::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 189 · function

```
adder const & boost::spirit::qi::operator +=(symbols & sym,Str && str)
```

Возвращает результат sym.add с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает sym.add(str)
```

<a id="sym-1751254"></a>

## boost::spirit::qi::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 197 · function

```
remover const & boost::spirit::qi::operator -=(symbols & sym,Str && str)
```

Возвращает результат sym.remove с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает sym.remove(str)
```

<a id="sym-1751255"></a>

## boost::spirit::qi::symbols::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 203 · function

```
void boost::spirit::qi::symbols::for_each(F f) const
```

Передаёт управление lookup->for_each с аргументами f. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает lookup->for_each(f)
```

<a id="sym-1751256"></a>

## boost::spirit::qi::symbols::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 209 · function

```
value_type & boost::spirit::qi::symbols::at(Str const & str)
```

Границы Ctags · строки 209–213

```
211 Возвращает *lookup->add(traits::get_begin<Char>(str) , traits::get_end<Char>(str), T())
```

<a id="sym-1751257"></a>

## boost::spirit::qi::symbols::prefix_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 216 · function

```
value_type * boost::spirit::qi::symbols::prefix_find(Iterator & first,Iterator const & last)
```

AST · строки 216–219

```
218 Возвращает lookup->find(first, last, Filter())
```

<a id="sym-1751258"></a>

## boost::spirit::qi::symbols::prefix_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 222 · function

```
value_type const * boost::spirit::qi::symbols::prefix_find(Iterator & first,Iterator const & last) const
```

AST · строки 222–225

```
224 Возвращает lookup->find(first, last, Filter())
```

<a id="sym-1751259"></a>

## boost::spirit::qi::symbols::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 228 · function

```
value_type * boost::spirit::qi::symbols::find(Str const & str)
```

AST · строки 228–232

```
230 Возвращает find_impl(traits::get_begin<Char>(str) , traits::get_end<Char>(str))
```

<a id="sym-1751260"></a>

## boost::spirit::qi::symbols::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 235 · function

```
value_type const * boost::spirit::qi::symbols::find(Str const & str) const
```

AST · строки 235–239

```
237 Возвращает find_impl(traits::get_begin<Char>(str) , traits::get_end<Char>(str))
```

<a id="sym-1751261"></a>

## boost::spirit::qi::symbols::find_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 243 · function

```
value_type * boost::spirit::qi::symbols::find_impl(Iterator begin,Iterator end)
```

AST · строки 243–247

```
245 Объявляет — value_type* r = lookup->find(begin, end, Filter());
246 Возвращает begin == end ? r : 0
```

<a id="sym-1751262"></a>

## boost::spirit::qi::symbols::find_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 250 · function

```
value_type const * boost::spirit::qi::symbols::find_impl(Iterator begin,Iterator end) const
```

AST · строки 250–254

```
252 Объявляет — value_type const* r = lookup->find(begin, end, Filter());
253 Возвращает begin == end ? r : 0
```

<a id="sym-1751263"></a>

## boost::spirit::qi::symbols::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 259 · function

```
bool boost::spirit::qi::symbols::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr_) const
```

AST · строки 259–271

```
262 Вызывает qi::skip_over(first, last, skipper)
264 Если (value_type* val_ptr = lookup->find(first, last, Filter()))
267   Вызывает spirit::traits::assign_to(*val_ptr, attr_)
268   Возвращает true
270 Возвращает false
```

<a id="sym-1751264"></a>

## boost::spirit::qi::symbols::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 274 · function

```
info boost::spirit::qi::symbols::what(Context &) const
```

Возвращает результат info с аргументами name_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает info(name_)
```

<a id="sym-1751265"></a>

## boost::spirit::qi::symbols::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 279 · function

```
void boost::spirit::qi::symbols::name(std::string const & str)
```

Выполняет присваивание name_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 279–282

```
281 Записывает в name_ значение str
```

<a id="sym-1751266"></a>

## boost::spirit::qi::symbols::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 283 · function

```
std::string const & boost::spirit::qi::symbols::name() const
```

Границы Ctags · строки 283–286

```
285 Возвращает name_
```

<a id="sym-1751267"></a>

## boost::spirit::qi::symbols::adder::adder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 297 · function

```
boost::spirit::qi::symbols::adder::adder(symbols & sym_)
```

AST · строки 297–300

```
298 Инициализирует — : sym(sym_)
299 Пустое тело функции.
```

<a id="sym-1751268"></a>

## boost::spirit::qi::symbols::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 304 · function

```
adder const & boost::spirit::qi::symbols::adder::operator ()(Iterator const & first,Iterator const & last,T const & val) const
```

AST · строки 304–308

```
306 Вызывает sym.lookup->add(first, last, val)
307 Возвращает *this
```

<a id="sym-1751269"></a>

## boost::spirit::qi::symbols::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 312 · function

```
adder const & boost::spirit::qi::symbols::adder::operator ()(Str const & s,T const & val=T ()) const
```

AST · строки 312–317

```
314 Вызывает sym.lookup->add(traits::get_begin<Char>(s) , traits::get_end<Char>(s), val)
316 Возвращает *this
```

<a id="sym-1751270"></a>

## boost::spirit::qi::symbols::adder::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 321 · function

```
adder const & boost::spirit::qi::symbols::adder::operator ,(Str const & s) const
```

AST · строки 321–326

```
323 Вызывает sym.lookup->add(traits::get_begin<Char>(s) , traits::get_end<Char>(s), T())
325 Возвращает *this
```

<a id="sym-1751271"></a>

## boost::spirit::qi::symbols::remover::remover

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 336 · function

```
boost::spirit::qi::symbols::remover::remover(symbols & sym_)
```

AST · строки 336–339

```
337 Инициализирует — : sym(sym_)
338 Пустое тело функции.
```

<a id="sym-1751272"></a>

## boost::spirit::qi::symbols::remover::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 343 · function

```
remover const & boost::spirit::qi::symbols::remover::operator ()(Iterator const & first,Iterator const & last) const
```

AST · строки 343–347

```
345 Вызывает sym.lookup->remove(first, last)
346 Возвращает *this
```

<a id="sym-1751273"></a>

## boost::spirit::qi::symbols::remover::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 351 · function

```
remover const & boost::spirit::qi::symbols::remover::operator ()(Str const & s) const
```

AST · строки 351–356

```
353 Вызывает sym.lookup->remove(traits::get_begin<Char>(s) , traits::get_end<Char>(s))
355 Возвращает *this
```

<a id="sym-1751274"></a>

## boost::spirit::qi::symbols::remover::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 360 · function

```
remover const & boost::spirit::qi::symbols::remover::operator ,(Str const & s) const
```

AST · строки 360–365

```
362 Вызывает sym.lookup->remove(traits::get_begin<Char>(s) , traits::get_end<Char>(s))
364 Возвращает *this
```

<a id="sym-1751275"></a>

## boost::spirit::qi::make_primitive::no_case_filter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 389 · function

```
Char boost::spirit::qi::make_primitive::no_case_filter::operator ()(Char ch) const
```

AST · строки 389–392

```
391 Возвращает static_cast<Char>(CharEncoding::tolower(ch))
```

<a id="sym-1751276"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/symbols.hpp, строка 410 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(reference_ ref,unused_type) const
```

AST · строки 410–413

```
412 Возвращает result_type(ref.ref.get())
```

<a id="sym-1751277"></a>

## boost::spirit::qi::tst_pass_through::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 21 · function

```
Char boost::spirit::qi::tst_pass_through::operator ()(Char ch) const
```

AST · строки 21–24

```
23 Возвращает ch
```

<a id="sym-1751278"></a>

## boost::spirit::qi::tst::tst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 34 · function

```
boost::spirit::qi::tst::tst()
```

AST · строки 34–37

```
35 Инициализирует — : root(0)
36 Пустое тело функции.
```

<a id="sym-1751279"></a>

## boost::spirit::qi::tst::~tst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 39 · function

```
boost::spirit::qi::tst::~tst()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает clear()
```

<a id="sym-1751280"></a>

## boost::spirit::qi::tst::tst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 44 · function

```
boost::spirit::qi::tst::tst(tst const & rhs)
```

AST · строки 44–48

```
45 Инициализирует — : root(0)
47 Вызывает copy(rhs)
```

<a id="sym-1751281"></a>

## boost::spirit::qi::tst::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 50 · function

```
tst & boost::spirit::qi::tst::operator =(tst const & rhs)
```

Возвращает результат assign с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 50–53

```
52 Возвращает assign(rhs)
```

<a id="sym-1751282"></a>

## boost::spirit::qi::tst::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 56 · function

```
T * boost::spirit::qi::tst::find(Iterator & first,Iterator last,Filter filter) const
```

Возвращает результат node::find с аргументами root, first, last, filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает node::find(root, first, last, filter)
```

<a id="sym-1751283"></a>

## boost::spirit::qi::tst::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 62 · function

```
T * boost::spirit::qi::tst::find(Iterator & first,Iterator last) const
```

AST · строки 62–65

```
64 Возвращает find(first, last, tst_pass_through())
```

<a id="sym-1751284"></a>

## boost::spirit::qi::tst::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 68 · function

```
T * boost::spirit::qi::tst::add(Iterator first,Iterator last,typename boost::call_traits<T>::param_type val)
```

Возвращает результат node::add с аргументами root, first, last, val, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–74

```
73 Возвращает node::add(root, first, last, val, this)
```

<a id="sym-1751285"></a>

## boost::spirit::qi::tst::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 77 · function

```
void boost::spirit::qi::tst::remove(Iterator first,Iterator last)
```

Передаёт управление node::remove с аргументами root, first, last, this. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает node::remove(root, first, last, this)
```

<a id="sym-1751286"></a>

## boost::spirit::qi::tst::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 82 · function

```
void boost::spirit::qi::tst::clear()
```

AST · строки 82–86

```
84 Вызывает node::destruct_node(root, this)
85 Записывает в root значение 0
```

<a id="sym-1751287"></a>

## boost::spirit::qi::tst::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 89 · function

```
void boost::spirit::qi::tst::for_each(F f) const
```

AST · строки 89–92

```
91 Вызывает node::for_each(root, std::basic_string<Char>(), f)
```

<a id="sym-1751288"></a>

## boost::spirit::qi::tst::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 98 · function

```
void boost::spirit::qi::tst::copy(tst const & rhs)
```

AST · строки 98–101

```
100 Записывает в root значение node::clone_node(rhs.root, this)
```

<a id="sym-1751289"></a>

## boost::spirit::qi::tst::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 103 · function

```
tst & boost::spirit::qi::tst::assign(tst const & rhs)
```

Границы Ctags · строки 103–111

```
105 Если (this != &rhs)
107   Вызывает clear()
108   Вызывает copy(rhs)
110 Возвращает *this
```

<a id="sym-1751290"></a>

## boost::spirit::qi::tst::new_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 115 · function

```
node * boost::spirit::qi::tst::new_node(Char id)
```

AST · строки 115–118

```
117 Возвращает new node(id)
```

<a id="sym-1751291"></a>

## boost::spirit::qi::tst::new_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 120 · function

```
T * boost::spirit::qi::tst::new_data(typename boost::call_traits<T>::param_type val)
```

AST · строки 120–123

```
122 Возвращает new T(val)
```

<a id="sym-1751292"></a>

## boost::spirit::qi::tst::delete_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 125 · function

```
void boost::spirit::qi::tst::delete_node(node * p)
```

AST · строки 125–128

```
127 Операция — delete p
```

<a id="sym-1751293"></a>

## boost::spirit::qi::tst::delete_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst.hpp, строка 130 · function

```
void boost::spirit::qi::tst::delete_data(T * p)
```

AST · строки 130–133

```
132 Операция — delete p
```

<a id="sym-1751294"></a>

## boost::spirit::qi::tst_map::tst_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 28 · function

```
boost::spirit::qi::tst_map::tst_map()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1751295"></a>

## boost::spirit::qi::tst_map::~tst_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 32 · function

```
boost::spirit::qi::tst_map::~tst_map()
```

AST · строки 32–36

```
33 Пустое тело функции.
```

<a id="sym-1751296"></a>

## boost::spirit::qi::tst_map::tst_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 38 · function

```
boost::spirit::qi::tst_map::tst_map(tst_map const & rhs)
```

Передаёт управление copy с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает copy(rhs)
```

<a id="sym-1751297"></a>

## boost::spirit::qi::tst_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 43 · function

```
tst_map & boost::spirit::qi::tst_map::operator =(tst_map const & rhs)
```

Возвращает результат assign с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 43–46

```
45 Возвращает assign(rhs)
```

<a id="sym-1751298"></a>

## boost::spirit::qi::tst_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 49 · function

```
T * boost::spirit::qi::tst_map::find(Iterator & first,Iterator last,Filter filter) const
```

AST · строки 49–72

```
51 Если (first != last)
53   Объявляет — Iterator save = first;
54   Объявляет — typename map_type::const_iterator i = map.find(filter(*first++));
57   Если (i != map.end())
59     Если (T* p = node::find(i->second.root, first, last, filter))
61       Возвращает p
64     Если (i->second.data)
66       Возвращает i->second.data
69   Записывает в first значение save
71 Возвращает 0
```

<a id="sym-1751299"></a>

## boost::spirit::qi::tst_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 75 · function

```
T * boost::spirit::qi::tst_map::find(Iterator & first,Iterator last) const
```

AST · строки 75–78

```
77 Возвращает find(first, last, tst_pass_through())
```

<a id="sym-1751300"></a>

## boost::spirit::qi::tst_map::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 81 · function

```
bool boost::spirit::qi::tst_map::add(Iterator first,Iterator last,typename boost::call_traits<T>::param_type val)
```

AST · строки 81–106

```
86 Если (first != last)
88   Объявляет — map_data x = {0, 0};
89   Объявляет — std::pair<typename map_type::iterator, bool> r = map.insert(std::pair<Char, map_data>(*first++, x));
92   Если (first != last)
94     Возвращает node::add(r.first->second.root , first, last, val, this) ? true : false
97   Иначе
99     Если (r.first->second.data)
100       Возвращает false
101     Записывает в r.first->second.data значение this->new_data(val)
103   Возвращает true
105 Возвращает false
```

<a id="sym-1751301"></a>

## boost::spirit::qi::tst_map::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 109 · function

```
void boost::spirit::qi::tst_map::remove(Iterator first,Iterator last)
```

AST · строки 109–131

```
111 Если (first != last)
113   Объявляет — typename map_type::iterator i = map.find(*first++);
114   Если (i != map.end())
116     Если (first != last)
118       Вызывает node::remove(i->second.root, first, last, this)
120     Иначе
120       Если (i->second.data)
122         Вызывает this->delete_data(i->second.data)
123         Записывает в i->second.data значение 0
125     Если (i->second.data == 0 && i->second.root == 0)
127       Вызывает map.erase(i)
```

<a id="sym-1751302"></a>

## boost::spirit::qi::tst_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 133 · function

```
void boost::spirit::qi::tst_map::clear()
```

AST · строки 133–143

```
135 Операция — typedef typename map_type::iterator iter_t;
136 Цикл — for (iter_t it = map.begin(), end = map.end(); it != end; ++it)
138   Вызывает node::destruct_node(it->second.root, this)
139   Если (it->second.data)
140     Вызывает this->delete_data(it->second.data)
142 Вызывает map.clear()
```

<a id="sym-1751303"></a>

## boost::spirit::qi::tst_map::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 146 · function

```
void boost::spirit::qi::tst_map::for_each(F f) const
```

AST · строки 146–156

```
148 Операция — typedef typename map_type::const_iterator iter_t;
149 Цикл — for (iter_t it = map.begin(), end = map.end(); it != end; ++it)
151   Объявляет — std::basic_string<Char> s(1, it->first);
152   Вызывает node::for_each(it->second.root, s, f)
153   Если (it->second.data)
154     Вызывает f(s, *it->second.data)
```

<a id="sym-1751304"></a>

## boost::spirit::qi::tst_map::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 170 · function

```
void boost::spirit::qi::tst_map::copy(tst_map const & rhs)
```

AST · строки 170–180

```
172 Операция — typedef typename map_type::const_iterator iter_t;
173 Цикл — for (iter_t it = rhs.map.begin(), end = rhs.map.end(); it != end; ++it)
175   Объявляет — map_data xx = {node::clone_node(it->second.root, this), 0};
176   Если (it->second.data)
177     Записывает в xx.data значение data_pool.construct(*it->second.data)
178   Записывает в map[it->first] значение xx
```

<a id="sym-1751305"></a>

## boost::spirit::qi::tst_map::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 182 · function

```
tst_map & boost::spirit::qi::tst_map::assign(tst_map const & rhs)
```

Границы Ctags · строки 182–195

```
184 Если (this != &rhs)
186   Операция — typedef typename map_type::const_iterator iter_t;
187   Цикл — for (iter_t it = map.begin(), end = map.end(); it != end; ++it)
189     Вызывает node::destruct_node(it->second.root, this)
191   Вызывает map.clear()
192   Вызывает copy(rhs)
194 Возвращает *this
```

<a id="sym-1751306"></a>

## boost::spirit::qi::tst_map::new_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 197 · function

```
node * boost::spirit::qi::tst_map::new_node(Char id)
```

Возвращает результат node_pool.construct с аргументами id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает node_pool.construct(id)
```

<a id="sym-1751307"></a>

## boost::spirit::qi::tst_map::new_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 202 · function

```
T * boost::spirit::qi::tst_map::new_data(typename boost::call_traits<T>::param_type val)
```

Возвращает результат data_pool.construct с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает data_pool.construct(val)
```

<a id="sym-1751308"></a>

## boost::spirit::qi::tst_map::delete_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 207 · function

```
void boost::spirit::qi::tst_map::delete_node(node * p)
```

Передаёт управление node_pool.destroy с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает node_pool.destroy(p)
```

<a id="sym-1751309"></a>

## boost::spirit::qi::tst_map::delete_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/string/tst_map.hpp, строка 212 · function

```
void boost::spirit::qi::tst_map::delete_data(T * p)
```

Передаёт управление data_pool.destroy с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает data_pool.destroy(p)
```

<a id="sym-1751310"></a>

## boost::spirit::qi::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/qi/what.hpp, строка 21 · function

```
info boost::spirit::qi::what(Expr const & expr)
```

AST · строки 21–29

```
27 Вызывает BOOST_SPIRIT_ASSERT_MATCH(qi::domain, Expr)
28 Возвращает compile<qi::domain>(expr).what(unused)
```

<a id="sym-1751311"></a>

## boost::spirit::traits::action_dispatch::fake_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 59 · prototype

```
T boost::spirit::traits::action_dispatch::fake_call()
```

Комментарий исходника

```
gcc should accept fake<T>() but it prints a sorry, needs
a check once the bug is sorted out, use a FAKE_CALL macro for now
```

<a id="sym-1751312"></a>

## boost::spirit::traits::action_dispatch::fwd_none::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 68 · function

```
decltype(f ()) boost::spirit::traits::action_dispatch::fwd_none::operator ()(F && f,Rest &&...)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает f()
```

<a id="sym-1751313"></a>

## boost::spirit::traits::action_dispatch::fwd_attrib::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 77 · function

```
decltype(f (a)) boost::spirit::traits::action_dispatch::fwd_attrib::operator ()(F && f,A && a,Rest &&...)
```

Возвращает результат f с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает f(a)
```

<a id="sym-1751314"></a>

## boost::spirit::traits::action_dispatch::fwd_attrib_context::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 86 · function

```
decltype(f (a,b)) boost::spirit::traits::action_dispatch::fwd_attrib_context::operator ()(F && f,A && a,B && b,Rest &&...)
```

Возвращает результат f с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–90

```
89 Возвращает f(a, b)
```

<a id="sym-1751315"></a>

## boost::spirit::traits::action_dispatch::fwd_attrib_context_pass::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 97 · function

```
decltype(f (a,b,c)) boost::spirit::traits::action_dispatch::fwd_attrib_context_pass::operator ()(F && f,A && a,B && b,C && c,Rest &&...)
```

Возвращает результат f с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–101

```
100 Возвращает f(a, b, c)
```

<a id="sym-1751316"></a>

## boost::spirit::traits::action_dispatch::do_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 109 · function

```
fwd_storage<decltype(f ()) ,fwd_none>::type boost::spirit::traits::action_dispatch::do_call(F && f,...)
```

AST · строки 109–113

```
112 Возвращает {}
```

<a id="sym-1751317"></a>

## boost::spirit::traits::action_dispatch::do_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 116 · function

```
fwd_storage<decltype(f (BOOST_SPIRIT_FAKE_CALL (A))) ,fwd_attrib>::type boost::spirit::traits::action_dispatch::do_call(F && f,fwd_tag<A>,...)
```

AST · строки 116–121

```
120 Возвращает {}
```

<a id="sym-1751318"></a>

## boost::spirit::traits::action_dispatch::do_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 124 · function

```
fwd_storage<decltype(f (BOOST_SPIRIT_FAKE_CALL (A),BOOST_SPIRIT_FAKE_CALL (B))) ,fwd_attrib_context>::type boost::spirit::traits::action_dispatch::do_call(F && f,fwd_tag<A>,fwd_tag<B>,...)
```

AST · строки 124–130

```
129 Возвращает {}
```

<a id="sym-1751319"></a>

## boost::spirit::traits::action_dispatch::do_call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 133 · function

```
fwd_storage<decltype(f (BOOST_SPIRIT_FAKE_CALL (A),BOOST_SPIRIT_FAKE_CALL (B),BOOST_SPIRIT_FAKE_CALL (C))) ,fwd_attrib_context_pass>::type boost::spirit::traits::action_dispatch::do_call(F && f,fwd_tag<A>,fwd_tag<B>,fwd_tag<C>,...)
```

AST · строки 133–140

```
139 Возвращает {}
```

<a id="sym-1751320"></a>

## boost::spirit::traits::action_dispatch::caller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 145 · function

```
void boost::spirit::traits::action_dispatch::caller(F && f,A &&...a)
```

AST · строки 145–149

```
147 Вызывает do_call(f, fwd_tag<typename std::remove_reference<A>::type>()...) (std::forward<F>(f), std::forward<A>(a)...)
```

<a id="sym-1751321"></a>

## boost::spirit::traits::action_dispatch::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 155 · function

```
bool boost::spirit::traits::action_dispatch::operator ()(F const & f,Attribute & attr,Context & context)
```

AST · строки 155–160

```
157 Объявляет — bool pass = true;
158 Вызывает caller(f, attr, context, pass)
159 Возвращает pass
```

<a id="sym-1751322"></a>

## boost::spirit::traits::action_dispatch::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 178 · function

```
bool boost::spirit::traits::action_dispatch::operator ()(phoenix::actor<Eval> const & f,Attribute & attr,Context & context)
```

AST · строки 178–185

```
181 Объявляет — bool pass = true;
182 Объявляет — typename pass_attribute<Component, Attribute>::type attr_wrap(attr);
183 Вызывает f(attr_wrap, context, pass)
184 Возвращает pass
```

<a id="sym-1751323"></a>

## boost::spirit::traits::action_dispatch::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 191 · function

```
bool boost::spirit::traits::action_dispatch::operator ()(RT (* f)(A0,A1,A2),Attribute & attr,Context & context)
```

AST · строки 191–196

```
193 Объявляет — bool pass = true;
194 Вызывает f(attr, context, pass)
195 Возвращает pass
```

<a id="sym-1751324"></a>

## boost::spirit::traits::action_dispatch::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 200 · function

```
bool boost::spirit::traits::action_dispatch::operator ()(RT (* f)(A0,A1),Attribute & attr,Context & context)
```

AST · строки 200–204

```
202 Вызывает f(attr, context)
203 Возвращает true
```

<a id="sym-1751325"></a>

## boost::spirit::traits::action_dispatch::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 207 · function

```
bool boost::spirit::traits::action_dispatch::operator ()(RT (* f)(A0),Attribute & attr,Context &)
```

AST · строки 207–211

```
209 Вызывает f(attr)
210 Возвращает true
```

<a id="sym-1751326"></a>

## boost::spirit::traits::action_dispatch::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/action_dispatch.hpp, строка 214 · function

```
bool boost::spirit::traits::action_dispatch::operator ()(RT (* f)(),Attribute &,Context &)
```

AST · строки 214–218

```
216 Вызывает f()
217 Возвращает true
```

<a id="sym-1751327"></a>

## boost::spirit::traits::push_back_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 81 · function

```
bool boost::spirit::traits::push_back_container::call(fusion::extension::adt_attribute_proxy<T,N,false> & p,Val const & val)
```

AST · строки 81–89

```
85 Операция — typedef typename fusion::extension::adt_attribute_proxy<T, N, false>::type type;
88 Возвращает push_back(type(p), val)
```

<a id="sym-1751328"></a>

## boost::spirit::traits::begin_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 126 · function

```
container_iterator<container_type>::type boost::spirit::traits::begin_container::call(fusion::extension::adt_attribute_proxy<T,N,Const> & c)
```

AST · строки 126–129

```
128 Возвращает c.get().begin()
```

<a id="sym-1751329"></a>

## boost::spirit::traits::begin_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 142 · function

```
container_iterator<container_type>::type boost::spirit::traits::begin_container::call(fusion::extension::adt_attribute_proxy<T,N,Const> const & c)
```

AST · строки 142–145

```
144 Возвращает c.get().begin()
```

<a id="sym-1751330"></a>

## boost::spirit::traits::end_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 156 · function

```
container_iterator<container_type>::type boost::spirit::traits::end_container::call(fusion::extension::adt_attribute_proxy<T,N,Const> & c)
```

AST · строки 156–159

```
158 Возвращает c.get().end()
```

<a id="sym-1751331"></a>

## boost::spirit::traits::end_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 172 · function

```
container_iterator<container_type>::type boost::spirit::traits::end_container::call(fusion::extension::adt_attribute_proxy<T,N,Const> const & c)
```

AST · строки 172–175

```
174 Возвращает c.get().end()
```

<a id="sym-1751332"></a>

## boost::spirit::traits::assign_to_attribute_from_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 185 · function

```
void boost::spirit::traits::assign_to_attribute_from_value::call(Val const & val,fusion::extension::adt_attribute_proxy<T,N,false> & attr)
```

Выполняет присваивание attr из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–189

```
188 Записывает в attr значение val
```

<a id="sym-1751333"></a>

## boost::spirit::traits::extract_from_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 218 · function

```
type boost::spirit::traits::extract_from_attribute::call(fusion::extension::adt_attribute_proxy<T,N,Const> const & val,Context & ctx)
```

AST · строки 218–221

```
220 Возвращает extract_from<Exposed>(val.get(), ctx)
```

<a id="sym-1751334"></a>

## boost::spirit::traits::optional_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 242 · function

```
type boost::spirit::traits::optional_attribute::call(fusion::extension::adt_attribute_proxy<T,N,Const> const & val)
```

AST · строки 242–245

```
244 Возвращает optional_value(val.get())
```

<a id="sym-1751335"></a>

## boost::spirit::traits::optional_attribute::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 248 · function

```
bool boost::spirit::traits::optional_attribute::is_valid(fusion::extension::adt_attribute_proxy<T,N,Const> const & val)
```

AST · строки 248–251

```
250 Возвращает has_optional_value(val.get())
```

<a id="sym-1751336"></a>

## boost::spirit::traits::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 267 · function

```
Attribute boost::spirit::traits::transform_attribute::pre(fusion::extension::adt_attribute_proxy<T,N,false> & val)
```

AST · строки 267–270

```
269 Возвращает val
```

<a id="sym-1751337"></a>

## boost::spirit::traits::transform_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 272 · function

```
void boost::spirit::traits::transform_attribute::post(fusion::extension::adt_attribute_proxy<T,N,false> & val,Attribute const & attr)
```

Выполняет присваивание val из attr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–277

```
276 Записывает в val значение attr
```

<a id="sym-1751338"></a>

## boost::spirit::traits::transform_attribute::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 279 · function

```
void boost::spirit::traits::transform_attribute::fail(fusion::extension::adt_attribute_proxy<T,N,false> &)
```

AST · строки 279–281

```
280 Пустое тело функции.
```

<a id="sym-1751339"></a>

## boost::spirit::traits::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 299 · function

```
Attribute & boost::spirit::traits::transform_attribute::pre(fusion::extension::adt_attribute_proxy<T,N,Const> & val)
```

AST · строки 299–302

```
301 Возвращает val
```

<a id="sym-1751340"></a>

## boost::spirit::traits::transform_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 304 · function

```
void boost::spirit::traits::transform_attribute::post(fusion::extension::adt_attribute_proxy<T,N,Const> &,Attribute const &)
```

AST · строки 304–308

```
307 Пустое тело функции.
```

<a id="sym-1751341"></a>

## boost::spirit::traits::transform_attribute::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 310 · function

```
void boost::spirit::traits::transform_attribute::fail(fusion::extension::adt_attribute_proxy<T,N,Const> &)
```

AST · строки 310–312

```
311 Пустое тело функции.
```

<a id="sym-1751342"></a>

## boost::spirit::traits::clear_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 318 · function

```
void boost::spirit::traits::clear_value::call(fusion::extension::adt_attribute_proxy<T,N,Const> & val)
```

AST · строки 318–325

```
321 Операция — typedef typename fusion::extension::adt_attribute_proxy<T, N, Const>::type type;
324 Вызывает clear(type(val))
```

<a id="sym-1751343"></a>

## boost::spirit::traits::attribute_size::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 340 · function

```
type boost::spirit::traits::attribute_size::call(fusion::extension::adt_attribute_proxy<T,N,Const> const & val)
```

AST · строки 340–343

```
342 Возвращает attribute_size<embedded_type>::call(val.get())
```

<a id="sym-1751344"></a>

## boost::spirit::traits::absolute_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 356 · function

```
type boost::spirit::traits::absolute_value::call(fusion::extension::adt_attribute_proxy<T,N,Const> const & val)
```

AST · строки 356–359

```
358 Возвращает get_absolute_value(val.get())
```

<a id="sym-1751345"></a>

## boost::spirit::traits::is_negative::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 366 · function

```
bool boost::spirit::traits::is_negative::call(fusion::extension::adt_attribute_proxy<T,N,Const> const & val)
```

AST · строки 366–369

```
368 Возвращает test_negative(val.get())
```

<a id="sym-1751346"></a>

## boost::spirit::traits::is_zero::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 376 · function

```
bool boost::spirit::traits::is_zero::call(fusion::extension::adt_attribute_proxy<T,N,Const> const & val)
```

AST · строки 376–379

```
378 Возвращает test_zero(val.get())
```

<a id="sym-1751347"></a>

## boost::spirit::traits::is_nan::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 386 · function

```
bool boost::spirit::traits::is_nan::call(fusion::extension::adt_attribute_proxy<T,N,Const> const & val)
```

AST · строки 386–389

```
388 Возвращает test_nan(val.get())
```

<a id="sym-1751348"></a>

## boost::spirit::traits::is_infinite::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/adapt_adt_attributes.hpp, строка 396 · function

```
bool boost::spirit::traits::is_infinite::call(fusion::extension::adt_attribute_proxy<T,N,Const> const & val)
```

AST · строки 396–399

```
398 Возвращает test_infinite(val.get())
```

<a id="sym-1751349"></a>

## boost::spirit::detail::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any.hpp, строка 32 · function

```
bool boost::spirit::detail::any(First1 const &,First2 const &,Last const &,F const &,mpl::true_)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-1751350"></a>

## boost::spirit::detail::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any.hpp, строка 39 · function

```
bool boost::spirit::detail::any(First1 const & first1,First2 const & first2,Last const & last,F & f,mpl::false_)
```

AST · строки 39–49

```
41 Возвращает f(*first1, *first2) || detail::any( fusion::next(first1) , fusion::next(first2) , last , f , fusion::result_of::equal_to< typename fusion::result_of::next<First1>::type, Last>())
```

<a id="sym-1751351"></a>

## boost::spirit::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any.hpp, строка 54 · function

```
bool boost::spirit::any(Sequence1 const & seq1,Sequence2 & seq2,F f)
```

AST · строки 54–64

```
56 Возвращает detail::any( fusion::begin(seq1) , fusion::begin(seq2) , fusion::end(seq1) , f , fusion::result_of::equal_to< typename fusion::result_of::begin<Sequence1>::type , typename fusion::result_of::end<Sequence1>::type>())
```

<a id="sym-1751352"></a>

## boost::spirit::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any.hpp, строка 68 · function

```
bool boost::spirit::any(Sequence const & seq,unused_type,F f)
```

Возвращает результат fusion::any с аргументами seq, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает fusion::any(seq, f)
```

<a id="sym-1751353"></a>

## boost::spirit::detail::result_of::attribute_next::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 74 · function

```
type boost::spirit::detail::result_of::attribute_next::call(Iterator const & i,mpl::true_)
```

Возвращает результат fusion::next с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает fusion::next(i)
```

<a id="sym-1751354"></a>

## boost::spirit::detail::result_of::attribute_next::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 81 · function

```
type boost::spirit::detail::result_of::attribute_next::call(Iterator const & i,mpl::false_)
```

AST · строки 81–84

```
83 Возвращает i
```

<a id="sym-1751355"></a>

## boost::spirit::detail::result_of::attribute_next::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 88 · function

```
type boost::spirit::detail::result_of::attribute_next::call(Iterator const & i)
```

AST · строки 88–91

```
90 Возвращает call(i, pred())
```

<a id="sym-1751356"></a>

## boost::spirit::detail::attribute_next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 101 · function

```
result_of::attribute_next<Iterator1,Iterator2,Last2,Pred>::type const boost::spirit::detail::attribute_next(Iterator2 const & i)
```

AST · строки 101–105

```
103 Возвращает result_of::attribute_next< Iterator1, Iterator2, Last2, Pred>::call(i)
```

<a id="sym-1751357"></a>

## boost::spirit::detail::result_of::attribute_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 132 · function

```
type boost::spirit::detail::result_of::attribute_value::call(Iterator const & i,mpl::true_)
```

Возвращает результат fusion::deref с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает fusion::deref(i)
```

<a id="sym-1751358"></a>

## boost::spirit::detail::result_of::attribute_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 139 · function

```
type boost::spirit::detail::result_of::attribute_value::call(Iterator const &,mpl::false_)
```

AST · строки 139–142

```
141 Возвращает unused
```

<a id="sym-1751359"></a>

## boost::spirit::detail::result_of::attribute_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 146 · function

```
type boost::spirit::detail::result_of::attribute_value::call(Iterator const & i)
```

AST · строки 146–149

```
148 Возвращает call(i, pred())
```

<a id="sym-1751360"></a>

## boost::spirit::detail::attribute_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 159 · function

```
result_of::attribute_value<Iterator1,Iterator2,Last2,Pred>::type boost::spirit::detail::attribute_value(Iterator2 const & i)
```

AST · строки 159–163

```
161 Возвращает result_of::attribute_value< Iterator1, Iterator2, Last2, Pred>::call(i)
```

<a id="sym-1751361"></a>

## boost::spirit::detail::any_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 170 · function

```
bool boost::spirit::detail::any_if(First1 const &,First2 const &,Last1 const &,Last2 const &,F const &,mpl::true_)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–174

```
173 Возвращает false
```

<a id="sym-1751362"></a>

## boost::spirit::detail::any_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 180 · function

```
bool boost::spirit::detail::any_if(First1 const & first1,First2 const & first2,Last1 const & last1,Last2 const & last2,F & f,mpl::false_)
```

AST · строки 180–194

```
183 Объявляет — typename result_of::attribute_value<First1, First2, Last2, Pred>::type attribute = spirit::detail::attribute_value<Pred, First1, Last2>(first2);
186 Возвращает f(*first1, attribute) || detail::any_if<Pred>( fusion::next(first1) , attribute_next<Pred, First1, Last2>(first2) , last1, last2 , f , fusion::result_of::equal_to< typename fusion::result_of::next<First1>::type, Last1>())
```

<a id="sym-1751363"></a>

## boost::spirit::any_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 199 · function

```
bool boost::spirit::any_if(Sequence1 const & seq1,Sequence2 & seq2,F f,Pred)
```

AST · строки 199–208

```
201 Возвращает detail::any_if<Pred>( fusion::begin(seq1), fusion::begin(seq2) , fusion::end(seq1), fusion::end(seq2) , f , fusion::result_of::equal_to< typename fusion::result_of::begin<Sequence1>::type , typename fusion::result_of::end<Sequence1>::type>())
```

<a id="sym-1751364"></a>

## boost::spirit::any_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if.hpp, строка 212 · function

```
bool boost::spirit::any_if(Sequence const & seq,unused_type const,F f,Pred)
```

Возвращает результат fusion::any с аргументами seq, f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает fusion::any(seq, f)
```

<a id="sym-1751365"></a>

## boost::spirit::detail::any_if_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if_ns.hpp, строка 37 · function

```
bool boost::spirit::detail::any_if_ns(First1 const &,First2 const &,Last1 const &,Last2 const &,F const &,mpl::true_)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–41

```
40 Возвращает false
```

<a id="sym-1751366"></a>

## boost::spirit::detail::any_if_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if_ns.hpp, строка 48 · function

```
bool boost::spirit::detail::any_if_ns(First1 const & first1,First2 const & first2,Last1 const & last1,Last2 const & last2,F & f,mpl::false_)
```

AST · строки 48–63

```
51 Объявляет — typename result_of::attribute_value<First1, First2, Last2, Pred>::type attribute = spirit::detail::attribute_value<Pred, First1, Last2>(first2);
55 Возвращает (0 != (static_cast<int>(f(*first1, attribute)) | detail::any_if_ns<Pred>( fusion::next(first1) , attribute_next<Pred, First1, Last2>(first2) , last1, last2 , f , fusion::result_of::equal_to< typename fusion::result_of::next<First1>::type, Last1>())))
```

<a id="sym-1751367"></a>

## boost::spirit::any_if_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if_ns.hpp, строка 68 · function

```
bool boost::spirit::any_if_ns(Sequence1 const & seq1,Sequence2 & seq2,F f,Pred)
```

AST · строки 68–77

```
70 Возвращает detail::any_if_ns<Pred>( fusion::begin(seq1), fusion::begin(seq2) , fusion::end(seq1), fusion::end(seq2) , f , fusion::result_of::equal_to< typename fusion::result_of::begin<Sequence1>::type , typename fusion::result_of::end<Sequence1>::type>())
```

<a id="sym-1751368"></a>

## boost::spirit::any_if_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if_ns.hpp, строка 81 · function

```
bool boost::spirit::any_if_ns(Sequence const & seq,unused_type const,F f,Pred)
```

AST · строки 81–90

```
83 Возвращает detail::any_ns( fusion::begin(seq) , fusion::end(seq) , f , fusion::result_of::equal_to< typename fusion::result_of::begin<Sequence>::type , typename fusion::result_of::end<Sequence>::type>())
```

<a id="sym-1751369"></a>

## boost::spirit::detail::any_if_ns_so

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if_ns_so.hpp, строка 37 · function

```
bool boost::spirit::detail::any_if_ns_so(First1 const &,First2 const &,Last1 const &,Last2 const &,F const &,mpl::true_)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–41

```
40 Возвращает false
```

<a id="sym-1751370"></a>

## boost::spirit::detail::any_if_ns_so

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if_ns_so.hpp, строка 48 · function

```
bool boost::spirit::detail::any_if_ns_so(First1 const & first1,First2 const & first2,Last1 const & last1,Last2 const & last2,F & f,mpl::false_)
```

AST · строки 48–64

```
51 Объявляет — typename result_of::attribute_value<First1, First2, Last2, Pred>::type attribute = spirit::detail::attribute_value<Pred, First1, Last2>(first2);
54 Объявляет — bool head = f(*first1, attribute);
55 Объявляет — bool tail = detail::any_if_ns_so<Pred>( fusion::next(first1) , attribute_next<Pred, First1, Last2>(first2) , last1, last2 , f , fusion::result_of::equal_to< typename fusion::result_of::next<First1>::type, Last1>());
63 Возвращает head || tail
```

<a id="sym-1751371"></a>

## boost::spirit::any_if_ns_so

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if_ns_so.hpp, строка 69 · function

```
bool boost::spirit::any_if_ns_so(Sequence1 const & seq1,Sequence2 & seq2,F f,Pred)
```

AST · строки 69–78

```
71 Возвращает detail::any_if_ns_so<Pred>( fusion::begin(seq1), fusion::begin(seq2) , fusion::end(seq1), fusion::end(seq2) , f , fusion::result_of::equal_to< typename fusion::result_of::begin<Sequence1>::type , typename fusion::result_of::end<Sequence1>::type>())
```

<a id="sym-1751372"></a>

## boost::spirit::any_if_ns_so

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_if_ns_so.hpp, строка 82 · function

```
bool boost::spirit::any_if_ns_so(Sequence const & seq,unused_type const,F f,Pred)
```

AST · строки 82–91

```
84 Возвращает detail::any_ns_so( fusion::begin(seq) , fusion::end(seq) , f , fusion::result_of::equal_to< typename fusion::result_of::begin<Sequence>::type , typename fusion::result_of::end<Sequence>::type>())
```

<a id="sym-1751373"></a>

## boost::spirit::detail::any_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns.hpp, строка 32 · function

```
bool boost::spirit::detail::any_ns(First1 const &,First2 const &,Last const &,F const &,mpl::true_)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-1751374"></a>

## boost::spirit::detail::any_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns.hpp, строка 39 · function

```
bool boost::spirit::detail::any_ns(First1 const & first1,First2 const & first2,Last const & last,F & f,mpl::false_)
```

AST · строки 39–50

```
42 Возвращает (0 != (static_cast<int>(f(*first1, *first2)) | detail::any_ns( fusion::next(first1) , fusion::next(first2) , last , f , fusion::result_of::equal_to< typename fusion::result_of::next<First1>::type, Last>())))
```

<a id="sym-1751375"></a>

## boost::spirit::detail::any_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns.hpp, строка 54 · function

```
bool boost::spirit::detail::any_ns(First const &,Last const &,F const &,mpl::true_)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-1751376"></a>

## boost::spirit::detail::any_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns.hpp, строка 61 · function

```
bool boost::spirit::detail::any_ns(First const & first,Last const & last,F & f,mpl::false_)
```

AST · строки 61–71

```
64 Возвращает (0 != (static_cast<int>(f(*first)) | detail::any_ns( fusion::next(first) , last , f , fusion::result_of::equal_to< typename fusion::result_of::next<First>::type, Last>())))
```

<a id="sym-1751377"></a>

## boost::spirit::any_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns.hpp, строка 76 · function

```
bool boost::spirit::any_ns(Sequence1 const & seq1,Sequence2 & seq2,F f)
```

AST · строки 76–86

```
78 Возвращает detail::any_ns( fusion::begin(seq1) , fusion::begin(seq2) , fusion::end(seq1) , f , fusion::result_of::equal_to< typename fusion::result_of::begin<Sequence1>::type , typename fusion::result_of::end<Sequence1>::type>())
```

<a id="sym-1751378"></a>

## boost::spirit::any_ns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns.hpp, строка 90 · function

```
bool boost::spirit::any_ns(Sequence const & seq,unused_type,F f)
```

AST · строки 90–99

```
92 Возвращает detail::any_ns( fusion::begin(seq) , fusion::end(seq) , f , fusion::result_of::equal_to< typename fusion::result_of::begin<Sequence>::type , typename fusion::result_of::end<Sequence>::type>())
```

<a id="sym-1751379"></a>

## boost::spirit::detail::any_ns_so

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns_so.hpp, строка 32 · function

```
bool boost::spirit::detail::any_ns_so(First1 const &,First2 const &,Last const &,F const &,mpl::true_)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-1751380"></a>

## boost::spirit::detail::any_ns_so

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns_so.hpp, строка 39 · function

```
bool boost::spirit::detail::any_ns_so(First1 const & first1,First2 const & first2,Last const & last,F & f,mpl::false_)
```

AST · строки 39–51

```
41 Объявляет — bool head = f(*first1, *first2);
42 Объявляет — bool tail = detail::any_ns_so( fusion::next(first1) , fusion::next(first2) , last , f , fusion::result_of::equal_to< typename fusion::result_of::next<First1>::type, Last>());
50 Возвращает head || tail
```

<a id="sym-1751381"></a>

## boost::spirit::detail::any_ns_so

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns_so.hpp, строка 55 · function

```
bool boost::spirit::detail::any_ns_so(First const &,Last const &,F const &,mpl::true_)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–58

```
57 Возвращает false
```

<a id="sym-1751382"></a>

## boost::spirit::detail::any_ns_so

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns_so.hpp, строка 62 · function

```
bool boost::spirit::detail::any_ns_so(First const & first,Last const & last,F & f,mpl::false_)
```

AST · строки 62–73

```
64 Объявляет — bool head = f(*first);
65 Объявляет — bool tail = detail::any_ns_so( fusion::next(first) , last , f , fusion::result_of::equal_to< typename fusion::result_of::next<First>::type, Last>());
72 Возвращает head || tail
```

<a id="sym-1751383"></a>

## boost::spirit::any_ns_so

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns_so.hpp, строка 78 · function

```
bool boost::spirit::any_ns_so(Sequence1 const & seq1,Sequence2 & seq2,F f)
```

AST · строки 78–88

```
80 Возвращает detail::any_ns_so( fusion::begin(seq1) , fusion::begin(seq2) , fusion::end(seq1) , f , fusion::result_of::equal_to< typename fusion::result_of::begin<Sequence1>::type , typename fusion::result_of::end<Sequence1>::type>())
```

<a id="sym-1751384"></a>

## boost::spirit::any_ns_so

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/algorithm/any_ns_so.hpp, строка 92 · function

```
bool boost::spirit::any_ns_so(Sequence const & seq,unused_type,F f)
```

AST · строки 92–101

```
94 Возвращает detail::any_ns_so( fusion::begin(seq) , fusion::end(seq) , f , fusion::result_of::equal_to< typename fusion::result_of::begin<Sequence>::type , typename fusion::result_of::end<Sequence>::type>())
```

<a id="sym-1751385"></a>

## boost::spirit::result_of::get_arg::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/argument.hpp, строка 115 · function

```
type boost::spirit::result_of::get_arg::call(Sequence & seq)
```

AST · строки 115–118

```
117 Возвращает fusion::at_c<N>(seq)
```

<a id="sym-1751386"></a>

## boost::spirit::get_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/argument.hpp, строка 129 · function

```
result_of::get_arg<T,N>::type boost::spirit::get_arg(T & val)
```

AST · строки 129–132

```
131 Возвращает result_of::get_arg<T, N>::call(val)
```

<a id="sym-1751387"></a>

## boost::spirit::attribute_context::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/argument.hpp, строка 152 · function

```
result<Env>::type boost::spirit::attribute_context::eval(Env const & env) const
```

AST · строки 152–155

```
154 Возвращает fusion::at_c<0>(env.args())
```

<a id="sym-1751388"></a>

## boost::spirit::argument::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/argument.hpp, строка 175 · function

```
result<Env>::type boost::spirit::argument::eval(Env const & env) const
```

AST · строки 175–178

```
177 Возвращает get_arg<N>(fusion::at_c<0>(env.args()))
```

<a id="sym-1751389"></a>

## boost::spirit::expression::argument::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/argument_expression.hpp, строка 34 · function

```
type boost::spirit::expression::argument::make()
```

AST · строки 34–38

```
36 Объявляет — type const e = {{{}}};
37 Возвращает e
```

<a id="sym-1751390"></a>

## boost::spirit::expression::attribute_context::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/argument_expression.hpp, строка 49 · function

```
type boost::spirit::expression::attribute_context::make()
```

AST · строки 49–53

```
51 Объявляет — type const e = {{{}}};
52 Возвращает e
```

<a id="sym-1751391"></a>

## boost::spirit::traits::compute_compatible_component_variant::is_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 367 · function

```
bool boost::spirit::traits::compute_compatible_component_variant::is_compatible(int which)
```

Результат определяет оператор == для левого операнда which и правого операнда distance::value.

AST · строки 367–370

```
369 Возвращает which == distance::value
```

<a id="sym-1751392"></a>

## boost::spirit::traits::variant_which::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 395 · function

```
int boost::spirit::traits::variant_which::call(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> const & v)
```

Возвращает результат v.which без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает v.which()
```

<a id="sym-1751393"></a>

## boost::spirit::traits::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 402 · function

```
int boost::spirit::traits::which(T const & v)
```

AST · строки 402–405

```
404 Возвращает variant_which<T>::call(v)
```

<a id="sym-1751394"></a>

## boost::spirit::traits::detail::attribute_size_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 479 · function

```
type boost::spirit::traits::detail::attribute_size_impl::call(Attribute const &)
```

AST · строки 479–482

```
481 Возвращает 1
```

<a id="sym-1751395"></a>

## boost::spirit::traits::detail::attribute_size_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 496 · function

```
type boost::spirit::traits::detail::attribute_size_impl::call(Attribute const & attr)
```

Возвращает результат fusion::size с аргументами attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает fusion::size(attr)
```

<a id="sym-1751396"></a>

## boost::spirit::traits::detail::attribute_size_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 513 · function

```
type boost::spirit::traits::detail::attribute_size_impl::call(Attribute const & attr)
```

Возвращает результат attr.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает attr.size()
```

<a id="sym-1751397"></a>

## boost::spirit::traits::attribute_size::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 530 · function

```
type boost::spirit::traits::attribute_size::call(optional<Attribute> const & val)
```

AST · строки 530–535

```
532 Если (!val)
533   Возвращает 0
534 Возвращает traits::size(val.get())
```

<a id="sym-1751398"></a>

## boost::spirit::traits::detail::attribute_size_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 543 · function

```
std::size_t boost::spirit::traits::detail::attribute_size_visitor::operator ()(T const & val) const
```

Возвращает результат spirit::traits::size с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–546

```
545 Возвращает spirit::traits::size(val)
```

<a id="sym-1751399"></a>

## boost::spirit::traits::attribute_size::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 555 · function

```
type boost::spirit::traits::attribute_size::call(variant<BOOST_VARIANT_ENUM_PARAMS (T)> const & val)
```

AST · строки 555–558

```
557 Возвращает apply_visitor(detail::attribute_size_visitor(), val)
```

<a id="sym-1751400"></a>

## boost::spirit::traits::attribute_size::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 567 · function

```
type boost::spirit::traits::attribute_size::call(iterator_range<Iterator> const & r)
```

AST · строки 567–570

```
569 Возвращает std::distance(r.begin(), r.end())
```

<a id="sym-1751401"></a>

## boost::spirit::traits::attribute_size::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 578 · function

```
type boost::spirit::traits::attribute_size::call(unused_type)
```

AST · строки 578–581

```
580 Возвращает 0
```

<a id="sym-1751402"></a>

## boost::spirit::traits::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 586 · function

```
attribute_size<Attribute>::type boost::spirit::traits::size(Attribute const & attr)
```

AST · строки 586–589

```
588 Возвращает attribute_size<Attribute>::call(attr)
```

<a id="sym-1751403"></a>

## boost::spirit::traits::build_attribute_sequence::element_attribute::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 792 · prototype

```
result<element_attribute (Element)>::type boost::spirit::traits::build_attribute_sequence::element_attribute::operator ()(Element &&) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1751404"></a>

## boost::spirit::traits::detail::synthesize_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 940 · function

```
Attribute boost::spirit::traits::detail::synthesize_attribute::pre(unused_type)
```

Возвращает результат Attribute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 940–940

```
940 Возвращает Attribute()
```

<a id="sym-1751405"></a>

## boost::spirit::traits::detail::synthesize_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 941 · function

```
void boost::spirit::traits::detail::synthesize_attribute::post(unused_type,Attribute const &)
```

AST · строки 941–941

```
941 Пустое тело функции.
```

<a id="sym-1751406"></a>

## boost::spirit::traits::detail::synthesize_attribute::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 942 · function

```
void boost::spirit::traits::detail::synthesize_attribute::fail(unused_type)
```

AST · строки 942–942

```
942 Пустое тело функции.
```

<a id="sym-1751407"></a>

## boost::spirit::traits::swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 984 · function

```
void boost::spirit::traits::swap_impl(A & a,B & b)
```

AST · строки 984–989

```
986 Объявляет — A temp = a;
987 Записывает в a значение b
988 Записывает в b значение temp
```

<a id="sym-1751408"></a>

## boost::spirit::traits::swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 992 · function

```
void boost::spirit::traits::swap_impl(T & a,T & b)
```

Передаёт управление boost::core::invoke_swap с аргументами a, b. Сам вызов записан как отдельная инструкция.

AST · строки 992–995

```
994 Вызывает boost::core::invoke_swap(a, b)
```

<a id="sym-1751409"></a>

## boost::spirit::traits::swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 998 · function

```
void boost::spirit::traits::swap_impl(A &,unused_type)
```

AST · строки 998–1000

```
999 Пустое тело функции.
```

<a id="sym-1751410"></a>

## boost::spirit::traits::swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1003 · function

```
void boost::spirit::traits::swap_impl(unused_type,A &)
```

AST · строки 1003–1005

```
1004 Пустое тело функции.
```

<a id="sym-1751411"></a>

## boost::spirit::traits::swap_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1007 · function

```
void boost::spirit::traits::swap_impl(unused_type,unused_type)
```

AST · строки 1007–1009

```
1008 Пустое тело функции.
```

<a id="sym-1751412"></a>

## boost::spirit::traits::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1056 · prototype

```
void boost::spirit::traits::clear(T & val)
```

[Разбор связанной реализации](symbols-1752.md#sym-1751422)

Комментарий исходника

```

clear

Clear data efficiently
```

<a id="sym-1751413"></a>

## boost::spirit::traits::detail::clear_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1064 · function

```
void boost::spirit::traits::detail::clear_visitor::operator ()(T & val) const
```

Передаёт управление spirit::traits::clear с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 1064–1067

```
1066 Вызывает spirit::traits::clear(val)
```

<a id="sym-1751414"></a>

## boost::spirit::traits::detail::clear_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1072 · function

```
void boost::spirit::traits::detail::clear_impl2(T & val,mpl::false_)
```

AST · строки 1072–1075

```
1074 Записывает в val значение T()
```

<a id="sym-1751415"></a>

## boost::spirit::traits::detail::clear_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1079 · function

```
void boost::spirit::traits::detail::clear_impl2(T & val,mpl::true_)
```

AST · строки 1079–1082

```
1081 Вызывает fusion::for_each(val, clear_visitor())
```

<a id="sym-1751416"></a>

## boost::spirit::traits::detail::clear_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1086 · function

```
void boost::spirit::traits::detail::clear_impl(T & val,mpl::false_)
```

AST · строки 1086–1089

```
1088 Вызывает clear_impl2(val, fusion::traits::is_sequence<T>())
```

<a id="sym-1751417"></a>

## boost::spirit::traits::detail::clear_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1093 · function

```
void boost::spirit::traits::detail::clear_impl(T & val,mpl::true_)
```

Передаёт управление val.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1093–1096

```
1095 Вызывает val.clear()
```

<a id="sym-1751418"></a>

## boost::spirit::traits::clear_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1102 · function

```
void boost::spirit::traits::clear_value::call(T & val)
```

AST с фрагментами · строки 1102–1105

```
1104 Фрагмент с неоднозначным синтаксисом — detail::clear_impl(val, typename is_container<T>::type())
1104 Операция — ;
```

<a id="sym-1751419"></a>

## boost::spirit::traits::clear_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1112 · function

```
void boost::spirit::traits::clear_value::call(boost::optional<T> & val)
```

AST · строки 1112–1116

```
1114 Если (val)
1115   Записывает в val значение none
```

<a id="sym-1751420"></a>

## boost::spirit::traits::clear_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1123 · function

```
void boost::spirit::traits::clear_value::call(variant<BOOST_VARIANT_ENUM_PARAMS (T)> & val)
```

AST · строки 1123–1126

```
1125 Вызывает apply_visitor(detail::clear_visitor(), val)
```

<a id="sym-1751421"></a>

## boost::spirit::traits::clear_value::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1133 · function

```
void boost::spirit::traits::clear_value::call(iterator_range<T> & val)
```

AST · строки 1133–1136

```
1135 Записывает в val значение iterator_range<T>(val.end(), val.end())
```

<a id="sym-1751422"></a>

## boost::spirit::traits::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1141 · function

```
void boost::spirit::traits::clear(T & val)
```

AST · строки 1141–1144

```
1143 Вызывает clear_value<T>::call(val)
```

<a id="sym-1751423"></a>

## boost::spirit::traits::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1147 · function

```
void boost::spirit::traits::clear(unused_type)
```

AST · строки 1147–1149

```
1148 Пустое тело функции.
```

<a id="sym-1751424"></a>

## boost::spirit::traits::detail::print_fusion_sequence::print_fusion_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1157 · function

```
boost::spirit::traits::detail::print_fusion_sequence::print_fusion_sequence(Out & out_)
```

AST · строки 1157–1158

```
1158 Инициализирует — : out(out_), is_first(true)
1158 Пустое тело функции.
```

<a id="sym-1751425"></a>

## boost::spirit::traits::detail::print_fusion_sequence::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1163 · function

```
void boost::spirit::traits::detail::print_fusion_sequence::operator ()(T const & val) const
```

AST · строки 1163–1170

```
1165 Если (is_first)
1166   Записывает в is_first значение false
1167 Иначе
1168   Операция — out << ", "
1169 Вызывает spirit::traits::print_attribute(out, val)
```

<a id="sym-1751426"></a>

## boost::spirit::traits::detail::print_visitor::print_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1180 · function

```
boost::spirit::traits::detail::print_visitor::print_visitor(Out & out_)
```

AST · строки 1180–1180

```
1180 Инициализирует — : out(out_)
1180 Пустое тело функции.
```

<a id="sym-1751427"></a>

## boost::spirit::traits::detail::print_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1183 · function

```
void boost::spirit::traits::detail::print_visitor::operator ()(T const & val) const
```

Передаёт управление spirit::traits::print_attribute с аргументами out, val. Сам вызов записан как отдельная инструкция.

AST · строки 1183–1186

```
1185 Вызывает spirit::traits::print_attribute(out, val)
```

<a id="sym-1751428"></a>

## boost::spirit::traits::print_attribute_debug::call_impl3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1197 · function

```
void boost::spirit::traits::print_attribute_debug::call_impl3(Out & out,T_ const & val,mpl::false_)
```

AST · строки 1197–1200

```
1199 Операция — out << val
```

<a id="sym-1751429"></a>

## boost::spirit::traits::print_attribute_debug::call_impl3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1204 · function

```
void boost::spirit::traits::print_attribute_debug::call_impl3(Out & out,T_ const & val,mpl::true_)
```

AST · строки 1204–1209

```
1206 Операция — out << '['
1207 Вызывает fusion::for_each(val, detail::print_fusion_sequence<Out>(out))
1208 Операция — out << ']'
```

<a id="sym-1751430"></a>

## boost::spirit::traits::print_attribute_debug::call_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1213 · function

```
void boost::spirit::traits::print_attribute_debug::call_impl2(Out & out,T_ const & val,mpl::false_)
```

AST · строки 1213–1216

```
1215 Вызывает call_impl3(out, val, fusion::traits::is_sequence<T_>())
```

<a id="sym-1751431"></a>

## boost::spirit::traits::print_attribute_debug::call_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1220 · function

```
void boost::spirit::traits::print_attribute_debug::call_impl2(Out & out,T_ const & val,mpl::true_)
```

AST · строки 1220–1237

```
1222 Операция — out << '['
1223 Если (!traits::is_empty(val))
1225   Объявляет — bool first = true;
1226   Объявляет — typename container_iterator<T_ const>::type iend = traits::end(val);
1227   Цикл — for (typename container_iterator<T_ const>::type i = traits::begin(val); !traits::compare(i, iend); traits::next(i))
1230     Если (!first)
1231       Операция — out << ", "
1232     Записывает в first значение false
1233     Вызывает spirit::traits::print_attribute(out, traits::deref(i))
1236 Операция — out << ']'
```

<a id="sym-1751432"></a>

## boost::spirit::traits::print_attribute_debug::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1241 · function

```
void boost::spirit::traits::print_attribute_debug::call_impl(Out & out,T_ const & val,mpl::false_)
```

AST · строки 1241–1244

```
1243 Вызывает apply_visitor(detail::print_visitor<Out>(out), val)
```

<a id="sym-1751433"></a>

## boost::spirit::traits::print_attribute_debug::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1248 · function

```
void boost::spirit::traits::print_attribute_debug::call_impl(Out & out,T_ const & val,mpl::true_)
```

AST · строки 1248–1251

```
1250 Вызывает call_impl2(out, val, is_container<T_>())
```

<a id="sym-1751434"></a>

## boost::spirit::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1254 · function

```
void boost::spirit::traits::print_attribute_debug::call(Out & out,T const & val)
```

AST · строки 1254–1257

```
1256 Вызывает call_impl(out, val, not_is_variant<T>())
```

<a id="sym-1751435"></a>

## boost::spirit::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1263 · function

```
void boost::spirit::traits::print_attribute_debug::call(Out & out,boost::optional<T> const & val)
```

AST · строки 1263–1269

```
1265 Если (val)
1266   Вызывает spirit::traits::print_attribute(out, *val)
1267 Иначе
1268   Операция — out << "[empty]"
```

<a id="sym-1751436"></a>

## boost::spirit::traits::print_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1274 · function

```
void boost::spirit::traits::print_attribute(Out & out,T const & val)
```

AST · строки 1274–1277

```
1276 Вызывает print_attribute_debug<Out, T>::call(out, val)
```

<a id="sym-1751437"></a>

## boost::spirit::traits::print_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1280 · function

```
void boost::spirit::traits::print_attribute(Out &,unused_type)
```

AST · строки 1280–1282

```
1281 Пустое тело функции.
```

<a id="sym-1751438"></a>

## boost::spirit::traits::detail::token_printer_debug_for_chars::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1291 · function

```
void boost::spirit::traits::detail::token_printer_debug_for_chars::print(Out & o,Char c)
```

AST · строки 1291–1313

```
1293 Объявляет — using namespace std;
1295 Если (c == static_cast<Char>('\a'))
1296   Операция — o << "\\a"
1297 Иначе
1297   Если (c == static_cast<Char>('\b'))
1298     Операция — o << "\\b"
1299   Иначе
1299     Если (c == static_cast<Char>('\f'))
1300       Операция — o << "\\f"
1301     Иначе
1301       Если (c == static_cast<Char>('\n'))
1302         Операция — o << "\\n"
1303       Иначе
1303         Если (c == static_cast<Char>('\r'))
1304           Операция — o << "\\r"
1305         Иначе
1305           Если (c == static_cast<Char>('\t'))
1306             Операция — o << "\\t"
1307           Иначе
1307             Если (c == static_cast<Char>('\v'))
1308               Операция — o << "\\v"
1309             Иначе
1309               Если (c >= 0 && c < 127 && iscntrl(c))
1310                 Операция — o << "\\" << std::oct << static_cast<int>(c)
1311               Иначе
1312                 Операция — o << static_cast<char>(c)
```

<a id="sym-1751439"></a>

## boost::spirit::traits::detail::token_printer_debug::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1320 · function

```
void boost::spirit::traits::detail::token_printer_debug::print(Out & o,T const & val)
```

AST · строки 1320–1323

```
1322 Операция — o << val
```

<a id="sym-1751440"></a>

## boost::spirit::traits::print_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes.hpp, строка 1337 · function

```
void boost::spirit::traits::print_token(Out & out,T const & val)
```

AST · строки 1337–1341

```
1340 Вызывает token_printer_debug<T>::print(out, val)
```

<a id="sym-1751441"></a>

## boost::spirit::traits::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 90 · prototype

```
attribute_size<Attribute>::type boost::spirit::traits::size(Attribute const & attr)
```

[Разбор связанной реализации](symbols-1752.md#sym-1751402)

<a id="sym-1751442"></a>

## boost::spirit::traits::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 122 · prototype

```
void boost::spirit::traits::assign_to(Iterator const & first,Iterator const & last,Attribute & attr)
```

[Разбор связанной реализации](symbols-1751.md#sym-1750791)

<a id="sym-1751443"></a>

## boost::spirit::traits::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 125 · prototype

```
void boost::spirit::traits::assign_to(Iterator const &,Iterator const &,unused_type)
```

[Разбор связанной реализации](symbols-1751.md#sym-1750792)

<a id="sym-1751444"></a>

## boost::spirit::traits::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 134 · prototype

```
void boost::spirit::traits::assign_to(T const & val,Attribute & attr)
```

[Разбор связанной реализации](symbols-1751.md#sym-1750816)

<a id="sym-1751445"></a>

## boost::spirit::traits::assign_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 137 · prototype

```
void boost::spirit::traits::assign_to(T const &,unused_type)
```

[Разбор связанной реализации](symbols-1751.md#sym-1750817)

<a id="sym-1751446"></a>

## boost::spirit::traits::extract_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 149 · prototype

```
spirit::result_of::extract_from<Exposed,Attribute>::type boost::spirit::traits::extract_from(Attribute const & attr,Context & ctx,typename enable_if<traits::not_is_unused<Attribute>>::type * =NULL)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749553)

<a id="sym-1751447"></a>

## boost::spirit::traits::as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 163 · prototype

```
spirit::result_of::attribute_as<T,Attribute>::type boost::spirit::traits::as(Attribute const & attr)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749529)

<a id="sym-1751448"></a>

## boost::spirit::traits::valid_as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 166 · prototype

```
bool boost::spirit::traits::valid_as(Attribute const & attr)
```

[Разбор связанной реализации](symbols-1750.md#sym-1749531)

<a id="sym-1751449"></a>

## boost::spirit::traits::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 175 · prototype

```
int boost::spirit::traits::which(T const & v)
```

[Разбор связанной реализации](symbols-1752.md#sym-1751393)

<a id="sym-1751450"></a>

## boost::spirit::traits::print_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 256 · prototype

```
void boost::spirit::traits::print_attribute(Out &,T const &)
```

[Разбор связанной реализации](symbols-1752.md#sym-1751436)

<a id="sym-1751451"></a>

## boost::spirit::traits::print_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 259 · prototype

```
void boost::spirit::traits::print_attribute(Out &,unused_type)
```

[Разбор связанной реализации](symbols-1752.md#sym-1751437)

<a id="sym-1751452"></a>

## boost::spirit::traits::print_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/attributes_fwd.hpp, строка 266 · prototype

```
void boost::spirit::traits::print_token(Out &,T const &)
```

[Разбор связанной реализации](symbols-1752.md#sym-1751440)

<a id="sym-1751453"></a>

## boost::spirit::detail::nary_proto_expr_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/auto/meta_create.hpp, строка 96 · function

```
result<nary_proto_expr_function (T,unused_type const &)>::type boost::spirit::detail::nary_proto_expr_function::operator ()(T,unused_type const &) const
```

AST · строки 96–100

```
98 Операция — typedef spirit::traits::meta_create<Domain, T> right_type;
99 Возвращает right_type::call()
```

<a id="sym-1751454"></a>

## boost::spirit::detail::nary_proto_expr_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/auto/meta_create.hpp, строка 104 · function

```
result<nary_proto_expr_function (T1,T2)>::type boost::spirit::detail::nary_proto_expr_function::operator ()(T1,T2 const & t2) const
```

AST · строки 104–109

```
107 Операция — typedef spirit::traits::meta_create<Domain, T1> right_type;
108 Возвращает proto::make_expr<OpTag>(t2, right_type::call())
```

<a id="sym-1751455"></a>

## boost::spirit::detail::nary_proto_expr_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/auto/meta_create.hpp, строка 145 · function

```
result<nary_proto_expr_function (unused_type const &,T)>::type boost::spirit::detail::nary_proto_expr_function::operator ()(unused_type const &,T) const
```

AST · строки 145–149

```
147 Операция — typedef spirit::traits::meta_create<Domain, T> right_type;
148 Возвращает right_type::call()
```

<a id="sym-1751456"></a>

## boost::spirit::detail::nary_proto_expr_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/auto/meta_create.hpp, строка 153 · function

```
result<nary_proto_expr_function (T1,T2)>::type boost::spirit::detail::nary_proto_expr_function::operator ()(T1 const & t1,T2) const
```

AST · строки 153–158

```
156 Операция — typedef spirit::traits::meta_create<Domain, T2> right_type;
157 Возвращает proto::make_expr<OpTag>(t1, right_type::call())
```

<a id="sym-1751457"></a>

## boost::spirit::make_unary_proto_expr::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/auto/meta_create.hpp, строка 173 · function

```
type boost::spirit::make_unary_proto_expr::call()
```

AST · строки 173–176

```
175 Возвращает proto::make_expr<OpTag>(subject_type::call())
```

<a id="sym-1751458"></a>

## boost::spirit::make_nary_proto_expr::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/auto/meta_create.hpp, строка 190 · function

```
type boost::spirit::make_nary_proto_expr::call()
```

AST · строки 190–193

```
192 Возвращает fusion::fold(Sequence(), unused, make_proto_expr())
```

<a id="sym-1751459"></a>

## boost::spirit::attr_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/auxiliary/attr_cast.hpp, строка 26 · function

```
enable_if<proto::is_expr<Expr>,stateful_tag_type<Expr,tag::attr_cast>>::type boost::spirit::attr_cast(Expr const & expr)
```

AST · строки 26–29

```
28 Возвращает stateful_tag_type<Expr, tag::attr_cast>(expr)
```

<a id="sym-1751460"></a>

## boost::spirit::attr_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/auxiliary/attr_cast.hpp, строка 34 · function

```
enable_if<proto::is_expr<Expr>,stateful_tag_type<Expr,tag::attr_cast,Exposed>>::type boost::spirit::attr_cast(Expr const & expr)
```

AST · строки 34–37

```
36 Возвращает stateful_tag_type<Expr, tag::attr_cast, Exposed>(expr)
```

<a id="sym-1751461"></a>

## boost::spirit::attr_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/auxiliary/attr_cast.hpp, строка 42 · function

```
enable_if<proto::is_expr<Expr>,stateful_tag_type<Expr,tag::attr_cast,Exposed,Transformed>>::type boost::spirit::attr_cast(Expr const & expr)
```

AST · строки 42–45

```
44 Возвращает stateful_tag_type<Expr, tag::attr_cast, Exposed, Transformed>(expr)
```

<a id="sym-1751462"></a>

## boost::spirit::detail::cast_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_class.hpp, строка 41 · function

```
TargetChar boost::spirit::detail::cast_char(SourceChar ch)
```

AST · строки 41–63

```
43 Если (is_signed<TargetChar>::value != is_signed<SourceChar>::value)
45   Если (is_signed<SourceChar>::value)
48     Операция — typedef typename make_unsigned<SourceChar>::type USourceChar;
49     Возвращает TargetChar(USourceChar(ch))
51   Иначе
54     Операция — typedef typename make_signed<SourceChar>::type SSourceChar;
55     Возвращает TargetChar(SSourceChar(ch))
58 Иначе
61   Возвращает TargetChar(ch)
```

<a id="sym-1751463"></a>

## boost::spirit::char_class::classify::BOOST_SPIRIT_CLASSIFY

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_class.hpp, строка 368 · function

```
boost::spirit::char_class::classify::BOOST_SPIRIT_CLASSIFY(char_,ischar)
```

Границы Ctags · строки 368–390

```
388 Возвращает CharEncoding::islower(detail::cast_char<char_type>(ch)) || CharEncoding::isdigit(detail::cast_char<char_type>(ch))
```

<a id="sym-1751464"></a>

## boost::spirit::char_class::classify::is

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_class.hpp, строка 394 · function

```
bool boost::spirit::char_class::classify::is(tag::uppernum,Char ch)
```

AST · строки 394–398

```
396 Возвращает CharEncoding::isupper(detail::cast_char<char_type>(ch)) || CharEncoding::isdigit(detail::cast_char<char_type>(ch))
```

<a id="sym-1751465"></a>

## boost::spirit::char_class::convert::to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_class.hpp, строка 656 · function

```
Char boost::spirit::char_class::convert::to(tag::lower,Char ch)
```

AST · строки 656–660

```
658 Возвращает static_cast<Char>( CharEncoding::tolower(detail::cast_char<char_type>(ch)))
```

<a id="sym-1751466"></a>

## boost::spirit::char_class::convert::to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_class.hpp, строка 664 · function

```
Char boost::spirit::char_class::convert::to(tag::upper,Char ch)
```

AST · строки 664–668

```
666 Возвращает static_cast<Char>( CharEncoding::toupper(detail::cast_char<char_type>(ch)))
```

<a id="sym-1751467"></a>

## boost::spirit::char_class::convert::to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_class.hpp, строка 672 · function

```
Char boost::spirit::char_class::convert::to(tag::ucs4,Char ch)
```

AST · строки 672–676

```
674 Возвращает static_cast<Char>( CharEncoding::toucs4(detail::cast_char<char_type>(ch)))
```

<a id="sym-1751468"></a>

## boost::spirit::char_class::convert::to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_class.hpp, строка 680 · function

```
Char boost::spirit::char_class::convert::to(unused_type,Char ch)
```

AST · строки 680–683

```
682 Возвращает ch
```

<a id="sym-1751469"></a>

## boost::spirit::traits::ischar::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_class.hpp, строка 969 · function

```
bool boost::spirit::traits::ischar::call(CharParam const & ch)
```

AST · строки 969–972

```
971 Возвращает CharEncoding::ischar(int(ch))
```

<a id="sym-1751470"></a>

## boost::spirit::char_encoding::ascii::isascii_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 189 · function

```
bool boost::spirit::char_encoding::ascii::isascii_(int ch)
```

AST · строки 189–192

```
191 Возвращает 0 == (ch & ~0x7f)
```

<a id="sym-1751471"></a>

## boost::spirit::char_encoding::ascii::ischar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 195 · function

```
bool boost::spirit::char_encoding::ascii::ischar(int ch)
```

Возвращает результат isascii_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает isascii_(ch)
```

<a id="sym-1751472"></a>

## boost::spirit::char_encoding::ascii::strict_ischar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 207 · function

```
bool boost::spirit::char_encoding::ascii::strict_ischar(int ch)
```

AST · строки 207–210

```
209 Возвращает ch >= 0 && ch <= 127
```

<a id="sym-1751473"></a>

## boost::spirit::char_encoding::ascii::isalnum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 213 · function

```
bool boost::spirit::char_encoding::ascii::isalnum(int ch)
```

AST · строки 213–218

```
215 Вызывает BOOST_ASSERT(strict_ischar(ch))
216 Возвращает (ascii_char_types[ch] & BOOST_CC_ALPHA) || (ascii_char_types[ch] & BOOST_CC_DIGIT)
```

<a id="sym-1751474"></a>

## boost::spirit::char_encoding::ascii::isalpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 221 · function

```
bool boost::spirit::char_encoding::ascii::isalpha(int ch)
```

AST · строки 221–225

```
223 Вызывает BOOST_ASSERT(strict_ischar(ch))
224 Возвращает (ascii_char_types[ch] & BOOST_CC_ALPHA) ? true : false
```

<a id="sym-1751475"></a>

## boost::spirit::char_encoding::ascii::isdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 228 · function

```
bool boost::spirit::char_encoding::ascii::isdigit(int ch)
```

AST · строки 228–232

```
230 Вызывает BOOST_ASSERT(strict_ischar(ch))
231 Возвращает (ascii_char_types[ch] & BOOST_CC_DIGIT) ? true : false
```

<a id="sym-1751476"></a>

## boost::spirit::char_encoding::ascii::isxdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 235 · function

```
bool boost::spirit::char_encoding::ascii::isxdigit(int ch)
```

AST · строки 235–239

```
237 Вызывает BOOST_ASSERT(strict_ischar(ch))
238 Возвращает (ascii_char_types[ch] & BOOST_CC_XDIGIT) ? true : false
```

<a id="sym-1751477"></a>

## boost::spirit::char_encoding::ascii::iscntrl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 242 · function

```
bool boost::spirit::char_encoding::ascii::iscntrl(int ch)
```

AST · строки 242–246

```
244 Вызывает BOOST_ASSERT(strict_ischar(ch))
245 Возвращает (ascii_char_types[ch] & BOOST_CC_CTRL) ? true : false
```

<a id="sym-1751478"></a>

## boost::spirit::char_encoding::ascii::isgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 249 · function

```
bool boost::spirit::char_encoding::ascii::isgraph(int ch)
```

AST · строки 249–253

```
251 Вызывает BOOST_ASSERT(strict_ischar(ch))
252 Возвращает ('\x21' <= ch && ch <= '\x7e')
```

<a id="sym-1751479"></a>

## boost::spirit::char_encoding::ascii::islower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 256 · function

```
bool boost::spirit::char_encoding::ascii::islower(int ch)
```

AST · строки 256–260

```
258 Вызывает BOOST_ASSERT(strict_ischar(ch))
259 Возвращает (ascii_char_types[ch] & BOOST_CC_LOWER) ? true : false
```

<a id="sym-1751480"></a>

## boost::spirit::char_encoding::ascii::isprint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 263 · function

```
bool boost::spirit::char_encoding::ascii::isprint(int ch)
```

AST · строки 263–267

```
265 Вызывает BOOST_ASSERT(strict_ischar(ch))
266 Возвращает ('\x20' <= ch && ch <= '\x7e')
```

<a id="sym-1751481"></a>

## boost::spirit::char_encoding::ascii::ispunct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 270 · function

```
bool boost::spirit::char_encoding::ascii::ispunct(int ch)
```

AST · строки 270–274

```
272 Вызывает BOOST_ASSERT(strict_ischar(ch))
273 Возвращает (ascii_char_types[ch] & BOOST_CC_PUNCT) ? true : false
```

<a id="sym-1751482"></a>

## boost::spirit::char_encoding::ascii::isspace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 277 · function

```
bool boost::spirit::char_encoding::ascii::isspace(int ch)
```

AST · строки 277–281

```
279 Вызывает BOOST_ASSERT(strict_ischar(ch))
280 Возвращает (ascii_char_types[ch] & BOOST_CC_SPACE) ? true : false
```

<a id="sym-1751483"></a>

## boost::spirit::char_encoding::ascii::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 284 · function

```
bool isblank boost::spirit::char_encoding::ascii::BOOST_PREVENT_MACRO_SUBSTITUTION(int ch)
```

AST · строки 284–288

```
286 Вызывает BOOST_ASSERT(strict_ischar(ch))
287 Возвращает ('\x09' == ch || '\x20' == ch)
```

<a id="sym-1751484"></a>

## boost::spirit::char_encoding::ascii::isupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 291 · function

```
bool boost::spirit::char_encoding::ascii::isupper(int ch)
```

AST · строки 291–295

```
293 Вызывает BOOST_ASSERT(strict_ischar(ch))
294 Возвращает (ascii_char_types[ch] & BOOST_CC_UPPER) ? true : false
```

<a id="sym-1751485"></a>

## boost::spirit::char_encoding::ascii::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 302 · function

```
int boost::spirit::char_encoding::ascii::tolower(int ch)
```

AST · строки 302–306

```
304 Вызывает BOOST_ASSERT(strict_ischar(ch))
305 Возвращает isupper(ch) ? (ch - 'A' + 'a') : ch
```

<a id="sym-1751486"></a>

## boost::spirit::char_encoding::ascii::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 309 · function

```
int boost::spirit::char_encoding::ascii::toupper(int ch)
```

AST · строки 309–313

```
311 Вызывает BOOST_ASSERT(strict_ischar(ch))
312 Возвращает islower(ch) ? (ch - 'a' + 'A') : ch
```

<a id="sym-1751487"></a>

## boost::spirit::char_encoding::ascii::toucs4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/ascii.hpp, строка 316 · function

```
::boost::uint32_t boost::spirit::char_encoding::ascii::toucs4(int ch)
```

AST · строки 316–320

```
318 Вызывает BOOST_ASSERT(strict_ischar(ch))
319 Возвращает ch
```

<a id="sym-1751488"></a>

## boost::spirit::char_encoding::iso8859_1::isascii_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 575 · function

```
bool boost::spirit::char_encoding::iso8859_1::isascii_(int ch)
```

AST · строки 575–578

```
577 Возвращает 0 == (ch & ~0x7f)
```

<a id="sym-1751489"></a>

## boost::spirit::char_encoding::iso8859_1::ischar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 581 · function

```
bool boost::spirit::char_encoding::iso8859_1::ischar(int ch)
```

AST · строки 581–586

```
585 Возвращает (0 == (ch & ~0xff) || ~0 == (ch | 0xff)) != 0
```

<a id="sym-1751490"></a>

## boost::spirit::char_encoding::iso8859_1::strict_ischar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 595 · function

```
bool boost::spirit::char_encoding::iso8859_1::strict_ischar(int ch)
```

AST · строки 595–598

```
597 Возвращает ch >= 0 && ch <= 255
```

<a id="sym-1751491"></a>

## boost::spirit::char_encoding::iso8859_1::isalnum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 601 · function

```
bool boost::spirit::char_encoding::iso8859_1::isalnum(int ch)
```

AST · строки 601–606

```
603 Вызывает BOOST_ASSERT(strict_ischar(ch))
604 Возвращает (iso8859_1_char_types[ch] & BOOST_CC_ALPHA) || (iso8859_1_char_types[ch] & BOOST_CC_DIGIT)
```

<a id="sym-1751492"></a>

## boost::spirit::char_encoding::iso8859_1::isalpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 609 · function

```
bool boost::spirit::char_encoding::iso8859_1::isalpha(int ch)
```

AST · строки 609–613

```
611 Вызывает BOOST_ASSERT(strict_ischar(ch))
612 Возвращает (iso8859_1_char_types[ch] & BOOST_CC_ALPHA) != 0
```

<a id="sym-1751493"></a>

## boost::spirit::char_encoding::iso8859_1::isdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 616 · function

```
bool boost::spirit::char_encoding::iso8859_1::isdigit(int ch)
```

AST · строки 616–620

```
618 Вызывает BOOST_ASSERT(strict_ischar(ch))
619 Возвращает (iso8859_1_char_types[ch] & BOOST_CC_DIGIT) != 0
```

<a id="sym-1751494"></a>

## boost::spirit::char_encoding::iso8859_1::isxdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 623 · function

```
bool boost::spirit::char_encoding::iso8859_1::isxdigit(int ch)
```

AST · строки 623–627

```
625 Вызывает BOOST_ASSERT(strict_ischar(ch))
626 Возвращает (iso8859_1_char_types[ch] & BOOST_CC_XDIGIT) != 0
```

<a id="sym-1751495"></a>

## boost::spirit::char_encoding::iso8859_1::iscntrl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 630 · function

```
bool boost::spirit::char_encoding::iso8859_1::iscntrl(int ch)
```

AST · строки 630–634

```
632 Вызывает BOOST_ASSERT(strict_ischar(ch))
633 Возвращает (iso8859_1_char_types[ch] & BOOST_CC_CTRL) != 0
```

<a id="sym-1751496"></a>

## boost::spirit::char_encoding::iso8859_1::isgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 637 · function

```
bool boost::spirit::char_encoding::iso8859_1::isgraph(int ch)
```

AST · строки 637–640

```
639 Возвращает ('\x21' <= ch && ch <= '\x7e') || ('\xa1' <= ch && ch <= '\xff')
```

<a id="sym-1751497"></a>

## boost::spirit::char_encoding::iso8859_1::islower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 643 · function

```
bool boost::spirit::char_encoding::iso8859_1::islower(int ch)
```

AST · строки 643–647

```
645 Вызывает BOOST_ASSERT(strict_ischar(ch))
646 Возвращает (iso8859_1_char_types[ch] & BOOST_CC_LOWER) != 0
```

<a id="sym-1751498"></a>

## boost::spirit::char_encoding::iso8859_1::isprint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 650 · function

```
bool boost::spirit::char_encoding::iso8859_1::isprint(int ch)
```

AST · строки 650–653

```
652 Возвращает ('\x20' <= ch && ch <= '\x7e') || ('\xa0' <= ch && ch <= '\xff')
```

<a id="sym-1751499"></a>

## boost::spirit::char_encoding::iso8859_1::ispunct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 656 · function

```
bool boost::spirit::char_encoding::iso8859_1::ispunct(int ch)
```

AST · строки 656–660

```
658 Вызывает BOOST_ASSERT(strict_ischar(ch))
659 Возвращает (iso8859_1_char_types[ch] & BOOST_CC_PUNCT) != 0
```

<a id="sym-1751500"></a>

## boost::spirit::char_encoding::iso8859_1::isspace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 663 · function

```
bool boost::spirit::char_encoding::iso8859_1::isspace(int ch)
```

AST · строки 663–667

```
665 Вызывает BOOST_ASSERT(strict_ischar(ch))
666 Возвращает (iso8859_1_char_types[ch] & BOOST_CC_SPACE) != 0
```

<a id="sym-1751501"></a>

## boost::spirit::char_encoding::iso8859_1::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 670 · function

```
bool isblank boost::spirit::char_encoding::iso8859_1::BOOST_PREVENT_MACRO_SUBSTITUTION(int ch)
```

AST · строки 670–674

```
672 Вызывает BOOST_ASSERT(strict_ischar(ch))
673 Возвращает ('\x09' == ch || '\x20' == ch || '\xa0' == ch)
```

<a id="sym-1751502"></a>

## boost::spirit::char_encoding::iso8859_1::isupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 677 · function

```
bool boost::spirit::char_encoding::iso8859_1::isupper(int ch)
```

AST · строки 677–681

```
679 Вызывает BOOST_ASSERT(strict_ischar(ch))
680 Возвращает (iso8859_1_char_types[ch] & BOOST_CC_UPPER) != 0
```

<a id="sym-1751503"></a>

## boost::spirit::char_encoding::iso8859_1::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 688 · function

```
int boost::spirit::char_encoding::iso8859_1::tolower(int ch)
```

AST · строки 688–693

```
690 Вызывает BOOST_ASSERT(strict_ischar(ch))
691 Возвращает isupper(ch) && '\0' != iso8859_1_char_conversion[ch] ? iso8859_1_char_conversion[ch] : ch
```

<a id="sym-1751504"></a>

## boost::spirit::char_encoding::iso8859_1::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 696 · function

```
int boost::spirit::char_encoding::iso8859_1::toupper(int ch)
```

AST · строки 696–701

```
698 Вызывает BOOST_ASSERT(strict_ischar(ch))
699 Возвращает islower(ch) && '\0' != iso8859_1_char_conversion[ch] ? iso8859_1_char_conversion[ch] : ch
```

<a id="sym-1751505"></a>

## boost::spirit::char_encoding::iso8859_1::toucs4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/iso8859_1.hpp, строка 704 · function

```
::boost::uint32_t boost::spirit::char_encoding::iso8859_1::toucs4(int ch)
```

AST · строки 704–710

```
708 Вызывает BOOST_ASSERT(strict_ischar(ch))
709 Возвращает ch
```

<a id="sym-1751506"></a>

## boost::spirit::char_encoding::standard::isascii_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 31 · function

```
bool boost::spirit::char_encoding::standard::isascii_(int ch)
```

AST · строки 31–34

```
33 Возвращает 0 == (ch & ~0x7f)
```

<a id="sym-1751507"></a>

## boost::spirit::char_encoding::standard::ischar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 37 · function

```
bool boost::spirit::char_encoding::standard::ischar(int ch)
```

AST · строки 37–42

```
41 Возвращает (0 == (ch & ~0xff) || ~0 == (ch | 0xff)) != 0
```

<a id="sym-1751508"></a>

## boost::spirit::char_encoding::standard::strict_ischar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 51 · function

```
bool boost::spirit::char_encoding::standard::strict_ischar(int ch)
```

AST · строки 51–55

```
54 Возвращает ch >= 0 && ch <= UCHAR_MAX
```

<a id="sym-1751509"></a>

## boost::spirit::char_encoding::standard::isalnum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 58 · function

```
bool boost::spirit::char_encoding::standard::isalnum(int ch)
```

AST · строки 58–62

```
60 Вызывает BOOST_ASSERT(strict_ischar(ch))
61 Возвращает std::isalnum(ch) != 0
```

<a id="sym-1751510"></a>

## boost::spirit::char_encoding::standard::isalpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 65 · function

```
bool boost::spirit::char_encoding::standard::isalpha(int ch)
```

AST · строки 65–69

```
67 Вызывает BOOST_ASSERT(strict_ischar(ch))
68 Возвращает std::isalpha(ch) != 0
```

<a id="sym-1751511"></a>

## boost::spirit::char_encoding::standard::isdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 72 · function

```
bool boost::spirit::char_encoding::standard::isdigit(int ch)
```

AST · строки 72–76

```
74 Вызывает BOOST_ASSERT(strict_ischar(ch))
75 Возвращает std::isdigit(ch) != 0
```

<a id="sym-1751512"></a>

## boost::spirit::char_encoding::standard::isxdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 79 · function

```
bool boost::spirit::char_encoding::standard::isxdigit(int ch)
```

AST · строки 79–83

```
81 Вызывает BOOST_ASSERT(strict_ischar(ch))
82 Возвращает std::isxdigit(ch) != 0
```

<a id="sym-1751513"></a>

## boost::spirit::char_encoding::standard::iscntrl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 86 · function

```
bool boost::spirit::char_encoding::standard::iscntrl(int ch)
```

AST · строки 86–90

```
88 Вызывает BOOST_ASSERT(strict_ischar(ch))
89 Возвращает std::iscntrl(ch) != 0
```

<a id="sym-1751514"></a>

## boost::spirit::char_encoding::standard::isgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 93 · function

```
bool boost::spirit::char_encoding::standard::isgraph(int ch)
```

AST · строки 93–97

```
95 Вызывает BOOST_ASSERT(strict_ischar(ch))
96 Возвращает std::isgraph(ch) != 0
```

<a id="sym-1751515"></a>

## boost::spirit::char_encoding::standard::islower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 100 · function

```
bool boost::spirit::char_encoding::standard::islower(int ch)
```

AST · строки 100–104

```
102 Вызывает BOOST_ASSERT(strict_ischar(ch))
103 Возвращает std::islower(ch) != 0
```

<a id="sym-1751516"></a>

## boost::spirit::char_encoding::standard::isprint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 107 · function

```
bool boost::spirit::char_encoding::standard::isprint(int ch)
```

AST · строки 107–111

```
109 Вызывает BOOST_ASSERT(strict_ischar(ch))
110 Возвращает std::isprint(ch) != 0
```

<a id="sym-1751517"></a>

## boost::spirit::char_encoding::standard::ispunct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 114 · function

```
bool boost::spirit::char_encoding::standard::ispunct(int ch)
```

AST · строки 114–118

```
116 Вызывает BOOST_ASSERT(strict_ischar(ch))
117 Возвращает std::ispunct(ch) != 0
```

<a id="sym-1751518"></a>

## boost::spirit::char_encoding::standard::isspace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 121 · function

```
bool boost::spirit::char_encoding::standard::isspace(int ch)
```

AST · строки 121–125

```
123 Вызывает BOOST_ASSERT(strict_ischar(ch))
124 Возвращает std::isspace(ch) != 0
```

<a id="sym-1751519"></a>

## boost::spirit::char_encoding::standard::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 128 · function

```
bool isblank boost::spirit::char_encoding::standard::BOOST_PREVENT_MACRO_SUBSTITUTION(int ch)
```

AST · строки 128–132

```
130 Вызывает BOOST_ASSERT(strict_ischar(ch))
131 Возвращает (ch == ' ' || ch == '\t')
```

<a id="sym-1751520"></a>

## boost::spirit::char_encoding::standard::isupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 135 · function

```
bool boost::spirit::char_encoding::standard::isupper(int ch)
```

AST · строки 135–139

```
137 Вызывает BOOST_ASSERT(strict_ischar(ch))
138 Возвращает std::isupper(ch) != 0
```

<a id="sym-1751521"></a>

## boost::spirit::char_encoding::standard::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 146 · function

```
int boost::spirit::char_encoding::standard::tolower(int ch)
```

AST · строки 146–150

```
148 Вызывает BOOST_ASSERT(strict_ischar(ch))
149 Возвращает std::tolower(ch)
```

<a id="sym-1751522"></a>

## boost::spirit::char_encoding::standard::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 153 · function

```
int boost::spirit::char_encoding::standard::toupper(int ch)
```

AST · строки 153–157

```
155 Вызывает BOOST_ASSERT(strict_ischar(ch))
156 Возвращает std::toupper(ch)
```

<a id="sym-1751523"></a>

## boost::spirit::char_encoding::standard::toucs4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard.hpp, строка 160 · function

```
::boost::uint32_t boost::spirit::char_encoding::standard::toucs4(int ch)
```

AST · строки 160–164

```
162 Вызывает BOOST_ASSERT(strict_ischar(ch))
163 Возвращает ch
```

<a id="sym-1751524"></a>

## boost::spirit::char_encoding::standard_wide::to_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 52 · function

```
std::char_traits<Char>::int_type boost::spirit::char_encoding::standard_wide::to_int_type(Char ch)
```

AST · строки 52–55

```
54 Возвращает std::char_traits<Char>::to_int_type(ch)
```

<a id="sym-1751525"></a>

## boost::spirit::char_encoding::standard_wide::to_char_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 59 · function

```
Char boost::spirit::char_encoding::standard_wide::to_char_type(typename std::char_traits<Char>::int_type ch)
```

AST · строки 59–62

```
61 Возвращает std::char_traits<Char>::to_char_type(ch)
```

<a id="sym-1751526"></a>

## boost::spirit::char_encoding::standard_wide::ischar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 65 · function

```
bool boost::spirit::char_encoding::standard_wide::ischar(int ch)
```

AST · строки 65–76

```
70 Возвращает ( std::size_t(0) == std::size_t(ch & ~traits::wchar_t_size<sizeof(wchar_t)>::mask) || std::size_t(~0) == std::size_t(ch | traits::wchar_t_size<sizeof(wchar_t)>::mask) ) != 0
```

<a id="sym-1751527"></a>

## boost::spirit::char_encoding::standard_wide::isalnum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 79 · function

```
bool boost::spirit::char_encoding::standard_wide::isalnum(wchar_t ch)
```

AST · строки 79–83

```
81 Объявляет — using namespace std;
82 Возвращает iswalnum(to_int_type(ch)) != 0
```

<a id="sym-1751528"></a>

## boost::spirit::char_encoding::standard_wide::isalpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 86 · function

```
bool boost::spirit::char_encoding::standard_wide::isalpha(wchar_t ch)
```

AST · строки 86–90

```
88 Объявляет — using namespace std;
89 Возвращает iswalpha(to_int_type(ch)) != 0
```

<a id="sym-1751529"></a>

## boost::spirit::char_encoding::standard_wide::iscntrl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 93 · function

```
bool boost::spirit::char_encoding::standard_wide::iscntrl(wchar_t ch)
```

AST · строки 93–97

```
95 Объявляет — using namespace std;
96 Возвращает iswcntrl(to_int_type(ch)) != 0
```

<a id="sym-1751530"></a>

## boost::spirit::char_encoding::standard_wide::isdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 100 · function

```
bool boost::spirit::char_encoding::standard_wide::isdigit(wchar_t ch)
```

AST · строки 100–104

```
102 Объявляет — using namespace std;
103 Возвращает iswdigit(to_int_type(ch)) != 0
```

<a id="sym-1751531"></a>

## boost::spirit::char_encoding::standard_wide::isgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 107 · function

```
bool boost::spirit::char_encoding::standard_wide::isgraph(wchar_t ch)
```

AST · строки 107–111

```
109 Объявляет — using namespace std;
110 Возвращает iswgraph(to_int_type(ch)) != 0
```

<a id="sym-1751532"></a>

## boost::spirit::char_encoding::standard_wide::islower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 114 · function

```
bool boost::spirit::char_encoding::standard_wide::islower(wchar_t ch)
```

AST · строки 114–118

```
116 Объявляет — using namespace std;
117 Возвращает iswlower(to_int_type(ch)) != 0
```

<a id="sym-1751533"></a>

## boost::spirit::char_encoding::standard_wide::isprint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 121 · function

```
bool boost::spirit::char_encoding::standard_wide::isprint(wchar_t ch)
```

AST · строки 121–125

```
123 Объявляет — using namespace std;
124 Возвращает iswprint(to_int_type(ch)) != 0
```

<a id="sym-1751534"></a>

## boost::spirit::char_encoding::standard_wide::ispunct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 128 · function

```
bool boost::spirit::char_encoding::standard_wide::ispunct(wchar_t ch)
```

AST · строки 128–132

```
130 Объявляет — using namespace std;
131 Возвращает iswpunct(to_int_type(ch)) != 0
```

<a id="sym-1751535"></a>

## boost::spirit::char_encoding::standard_wide::isspace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 135 · function

```
bool boost::spirit::char_encoding::standard_wide::isspace(wchar_t ch)
```

AST · строки 135–139

```
137 Объявляет — using namespace std;
138 Возвращает iswspace(to_int_type(ch)) != 0
```

<a id="sym-1751536"></a>

## boost::spirit::char_encoding::standard_wide::isupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 142 · function

```
bool boost::spirit::char_encoding::standard_wide::isupper(wchar_t ch)
```

AST · строки 142–146

```
144 Объявляет — using namespace std;
145 Возвращает iswupper(to_int_type(ch)) != 0
```

<a id="sym-1751537"></a>

## boost::spirit::char_encoding::standard_wide::isxdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 149 · function

```
bool boost::spirit::char_encoding::standard_wide::isxdigit(wchar_t ch)
```

AST · строки 149–153

```
151 Объявляет — using namespace std;
152 Возвращает iswxdigit(to_int_type(ch)) != 0
```

<a id="sym-1751538"></a>

## boost::spirit::char_encoding::standard_wide::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 156 · function

```
bool isblank boost::spirit::char_encoding::standard_wide::BOOST_PREVENT_MACRO_SUBSTITUTION(wchar_t ch)
```

AST · строки 156–159

```
158 Возвращает (ch == L' ' || ch == L'\t')
```

<a id="sym-1751539"></a>

## boost::spirit::char_encoding::standard_wide::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 166 · function

```
wchar_t boost::spirit::char_encoding::standard_wide::tolower(wchar_t ch)
```

AST · строки 166–171

```
168 Объявляет — using namespace std;
169 Возвращает isupper(ch) ? to_char_type<wchar_t>(towlower(to_int_type(ch))) : ch
```

<a id="sym-1751540"></a>

## boost::spirit::char_encoding::standard_wide::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 174 · function

```
wchar_t boost::spirit::char_encoding::standard_wide::toupper(wchar_t ch)
```

AST · строки 174–179

```
176 Объявляет — using namespace std;
177 Возвращает islower(ch) ? to_char_type<wchar_t>(towupper(to_int_type(ch))) : ch
```

<a id="sym-1751541"></a>

## boost::spirit::char_encoding::standard_wide::toucs4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/standard_wide.hpp, строка 182 · function

```
::boost::uint32_t boost::spirit::char_encoding::standard_wide::toucs4(wchar_t ch)
```

AST · строки 182–185

```
184 Возвращает static_cast<make_unsigned<wchar_t>::type>(ch)
```

<a id="sym-1751542"></a>

## boost::spirit::char_encoding::unicode::isascii_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 36 · function

```
bool boost::spirit::char_encoding::unicode::isascii_(char_type ch)
```

AST · строки 36–39

```
38 Возвращает 0 == (ch & ~0x7f)
```

<a id="sym-1751543"></a>

## boost::spirit::char_encoding::unicode::ischar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 42 · function

```
bool boost::spirit::char_encoding::unicode::ischar(char_type ch)
```

AST · строки 42–46

```
45 Возвращает ch <= 0x10FFFF
```

<a id="sym-1751544"></a>

## boost::spirit::char_encoding::unicode::isalnum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 49 · function

```
bool boost::spirit::char_encoding::unicode::isalnum(char_type ch)
```

Возвращает результат ucd::is_alphanumeric с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ucd::is_alphanumeric(ch)
```

<a id="sym-1751545"></a>

## boost::spirit::char_encoding::unicode::isalpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 55 · function

```
bool boost::spirit::char_encoding::unicode::isalpha(char_type ch)
```

Возвращает результат ucd::is_alphabetic с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает ucd::is_alphabetic(ch)
```

<a id="sym-1751546"></a>

## boost::spirit::char_encoding::unicode::isdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 61 · function

```
bool boost::spirit::char_encoding::unicode::isdigit(char_type ch)
```

Возвращает результат ucd::is_decimal_number с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ucd::is_decimal_number(ch)
```

<a id="sym-1751547"></a>

## boost::spirit::char_encoding::unicode::isxdigit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 67 · function

```
bool boost::spirit::char_encoding::unicode::isxdigit(char_type ch)
```

Возвращает результат ucd::is_hex_digit с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает ucd::is_hex_digit(ch)
```

<a id="sym-1751548"></a>

## boost::spirit::char_encoding::unicode::iscntrl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 73 · function

```
bool boost::spirit::char_encoding::unicode::iscntrl(char_type ch)
```

Возвращает результат ucd::is_control с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает ucd::is_control(ch)
```

<a id="sym-1751549"></a>

## boost::spirit::char_encoding::unicode::isgraph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 79 · function

```
bool boost::spirit::char_encoding::unicode::isgraph(char_type ch)
```

Возвращает результат ucd::is_graph с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает ucd::is_graph(ch)
```

<a id="sym-1751550"></a>

## boost::spirit::char_encoding::unicode::islower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 85 · function

```
bool boost::spirit::char_encoding::unicode::islower(char_type ch)
```

Возвращает результат ucd::is_lowercase с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает ucd::is_lowercase(ch)
```

<a id="sym-1751551"></a>

## boost::spirit::char_encoding::unicode::isprint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 91 · function

```
bool boost::spirit::char_encoding::unicode::isprint(char_type ch)
```

Возвращает результат ucd::is_print с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает ucd::is_print(ch)
```

<a id="sym-1751552"></a>

## boost::spirit::char_encoding::unicode::ispunct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 97 · function

```
bool boost::spirit::char_encoding::unicode::ispunct(char_type ch)
```

Возвращает результат ucd::is_punctuation с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает ucd::is_punctuation(ch)
```

<a id="sym-1751553"></a>

## boost::spirit::char_encoding::unicode::isspace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 103 · function

```
bool boost::spirit::char_encoding::unicode::isspace(char_type ch)
```

Возвращает результат ucd::is_white_space с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает ucd::is_white_space(ch)
```

<a id="sym-1751554"></a>

## boost::spirit::char_encoding::unicode::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 109 · function

```
bool isblank boost::spirit::char_encoding::unicode::BOOST_PREVENT_MACRO_SUBSTITUTION(char_type ch)
```

Возвращает результат ucd::is_blank с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает ucd::is_blank(ch)
```

<a id="sym-1751555"></a>

## boost::spirit::char_encoding::unicode::isupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 115 · function

```
bool boost::spirit::char_encoding::unicode::isupper(char_type ch)
```

Возвращает результат ucd::is_uppercase с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает ucd::is_uppercase(ch)
```

<a id="sym-1751556"></a>

## boost::spirit::char_encoding::unicode::tolower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 125 · function

```
char_type boost::spirit::char_encoding::unicode::tolower(char_type ch)
```

Возвращает результат ucd::to_lowercase с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает ucd::to_lowercase(ch)
```

<a id="sym-1751557"></a>

## boost::spirit::char_encoding::unicode::toupper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 131 · function

```
char_type boost::spirit::char_encoding::unicode::toupper(char_type ch)
```

Возвращает результат ucd::to_uppercase с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает ucd::to_uppercase(ch)
```

<a id="sym-1751558"></a>

## boost::spirit::char_encoding::unicode::toucs4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode.hpp, строка 137 · function

```
::boost::uint32_t boost::spirit::char_encoding::unicode::toucs4(char_type ch)
```

AST · строки 137–140

```
139 Возвращает ch
```

<a id="sym-1751559"></a>

## boost::spirit::ucd::detail::category_lookup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/category_table.hpp, строка 3312 · function

```
::boost::uint16_t boost::spirit::ucd::detail::category_lookup(::boost::uint32_t ch)
```

AST · строки 3312–3316

```
3314 Объявляет — ::boost::uint32_t block_offset = category_stage1[ch / 256] * 256;
3315 Возвращает category_stage2[block_offset + ch % 256]
```

<a id="sym-1751560"></a>

## boost::spirit::ucd::detail::lowercase_lookup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/lowercase_table.hpp, строка 747 · function

```
::boost::uint32_t boost::spirit::ucd::detail::lowercase_lookup(::boost::uint32_t ch)
```

AST · строки 747–751

```
749 Объявляет — ::boost::uint32_t block_offset = lowercase_stage1[ch / 256] * 256;
750 Возвращает lowercase_stage2[block_offset + ch % 256]
```

<a id="sym-1751561"></a>

## boost::spirit::ucd::get_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 263 · function

```
properties::category boost::spirit::ucd::get_category(::boost::uint32_t ch)
```

AST · строки 263–266

```
265 Возвращает static_cast<properties::category>(detail::category_lookup(ch) & 0x3F)
```

<a id="sym-1751562"></a>

## boost::spirit::ucd::get_major_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 268 · function

```
properties::major_category boost::spirit::ucd::get_major_category(::boost::uint32_t ch)
```

AST · строки 268–271

```
270 Возвращает static_cast<properties::major_category>(get_category(ch) >> 3)
```

<a id="sym-1751563"></a>

## boost::spirit::ucd::is_punctuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 273 · function

```
bool boost::spirit::ucd::is_punctuation(::boost::uint32_t ch)
```

AST · строки 273–276

```
275 Возвращает get_major_category(ch) == properties::punctuation
```

<a id="sym-1751564"></a>

## boost::spirit::ucd::is_decimal_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 278 · function

```
bool boost::spirit::ucd::is_decimal_number(::boost::uint32_t ch)
```

AST · строки 278–281

```
280 Возвращает get_category(ch) == properties::decimal_number
```

<a id="sym-1751565"></a>

## boost::spirit::ucd::is_hex_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 283 · function

```
bool boost::spirit::ucd::is_hex_digit(::boost::uint32_t ch)
```

AST · строки 283–286

```
285 Возвращает (detail::category_lookup(ch) & properties::hex_digit) != 0
```

<a id="sym-1751566"></a>

## boost::spirit::ucd::is_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 288 · function

```
bool boost::spirit::ucd::is_control(::boost::uint32_t ch)
```

AST · строки 288–291

```
290 Возвращает get_category(ch) == properties::control
```

<a id="sym-1751567"></a>

## boost::spirit::ucd::is_alphabetic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 293 · function

```
bool boost::spirit::ucd::is_alphabetic(::boost::uint32_t ch)
```

AST · строки 293–296

```
295 Возвращает (detail::category_lookup(ch) & properties::alphabetic) != 0
```

<a id="sym-1751568"></a>

## boost::spirit::ucd::is_alphanumeric

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 298 · function

```
bool boost::spirit::ucd::is_alphanumeric(::boost::uint32_t ch)
```

AST · строки 298–301

```
300 Возвращает is_decimal_number(ch) || is_alphabetic(ch)
```

<a id="sym-1751569"></a>

## boost::spirit::ucd::is_uppercase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 303 · function

```
bool boost::spirit::ucd::is_uppercase(::boost::uint32_t ch)
```

AST · строки 303–306

```
305 Возвращает (detail::category_lookup(ch) & properties::uppercase) != 0
```

<a id="sym-1751570"></a>

## boost::spirit::ucd::is_lowercase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 308 · function

```
bool boost::spirit::ucd::is_lowercase(::boost::uint32_t ch)
```

AST · строки 308–311

```
310 Возвращает (detail::category_lookup(ch) & properties::lowercase) != 0
```

<a id="sym-1751571"></a>

## boost::spirit::ucd::is_white_space

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 313 · function

```
bool boost::spirit::ucd::is_white_space(::boost::uint32_t ch)
```

AST · строки 313–316

```
315 Возвращает (detail::category_lookup(ch) & properties::white_space) != 0
```

<a id="sym-1751572"></a>

## boost::spirit::ucd::is_blank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 318 · function

```
bool boost::spirit::ucd::is_blank(::boost::uint32_t ch)
```

AST · строки 318–330

```
320 Выбор ветви — switch (ch)
322   Ветка '\n'
322   Ветка '\v'
322   Ветка '\f'
322   Ветка '\r'
323     Возвращает false
324   Ветка default
325     Возвращает is_white_space(ch) && !( get_category(ch) == properties::line_separator || get_category(ch) == properties::paragraph_separator )
```

<a id="sym-1751573"></a>

## boost::spirit::ucd::is_graph

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 332 · function

```
bool boost::spirit::ucd::is_graph(::boost::uint32_t ch)
```

AST · строки 332–339

```
334 Возвращает !( is_white_space(ch) || get_category(ch) == properties::control || get_category(ch) == properties::surrogate || get_category(ch) == properties::unassigned )
```

<a id="sym-1751574"></a>

## boost::spirit::ucd::is_print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 341 · function

```
bool boost::spirit::ucd::is_print(::boost::uint32_t ch)
```

AST · строки 341–344

```
343 Возвращает (is_graph(ch) || is_blank(ch)) && !is_control(ch)
```

<a id="sym-1751575"></a>

## boost::spirit::ucd::is_noncharacter_code_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 346 · function

```
bool boost::spirit::ucd::is_noncharacter_code_point(::boost::uint32_t ch)
```

AST · строки 346–349

```
348 Возвращает (detail::category_lookup(ch) & properties::noncharacter_code_point) != 0
```

<a id="sym-1751576"></a>

## boost::spirit::ucd::is_default_ignorable_code_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 351 · function

```
bool boost::spirit::ucd::is_default_ignorable_code_point(::boost::uint32_t ch)
```

AST · строки 351–354

```
353 Возвращает (detail::category_lookup(ch) & properties::default_ignorable_code_point) != 0
```

<a id="sym-1751577"></a>

## boost::spirit::ucd::get_script

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 356 · function

```
properties::script boost::spirit::ucd::get_script(::boost::uint32_t ch)
```

AST · строки 356–359

```
358 Возвращает static_cast<properties::script>(detail::script_lookup(ch))
```

<a id="sym-1751578"></a>

## boost::spirit::ucd::to_lowercase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 361 · function

```
::boost::uint32_t boost::spirit::ucd::to_lowercase(::boost::uint32_t ch)
```

AST · строки 361–366

```
364 Объявляет — ::boost::uint32_t r = detail::lowercase_lookup(ch);
365 Возвращает (r == 0)? ch : r
```

<a id="sym-1751579"></a>

## boost::spirit::ucd::to_uppercase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/query.hpp, строка 368 · function

```
::boost::uint32_t boost::spirit::ucd::to_uppercase(::boost::uint32_t ch)
```

AST · строки 368–373

```
371 Объявляет — ::boost::uint32_t r = detail::uppercase_lookup(ch);
372 Возвращает (r == 0)? ch : r
```

<a id="sym-1751580"></a>

## boost::spirit::ucd::detail::script_lookup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/script_table.hpp, строка 3312 · function

```
::boost::uint8_t boost::spirit::ucd::detail::script_lookup(::boost::uint32_t ch)
```

AST · строки 3312–3316

```
3314 Объявляет — ::boost::uint32_t block_offset = script_stage1[ch / 256] * 256;
3315 Возвращает script_stage2[block_offset + ch % 256]
```

<a id="sym-1751581"></a>

## boost::spirit::ucd::detail::uppercase_lookup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_encoding/unicode/uppercase_table.hpp, строка 804 · function

```
::boost::uint32_t boost::spirit::ucd::detail::uppercase_lookup(::boost::uint32_t ch)
```

AST · строки 804–808

```
806 Объявляет — ::boost::uint32_t block_offset = uppercase_stage1[ch / 256] * 256;
807 Возвращает uppercase_stage2[block_offset + ch % 256]
```

<a id="sym-1751582"></a>

## boost::spirit::support::detail::basic_chset::basic_chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 31 · function

```
boost::spirit::support::detail::basic_chset::basic_chset()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1751583"></a>

## boost::spirit::support::detail::basic_chset::basic_chset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 32 · function

```
boost::spirit::support::detail::basic_chset::basic_chset(basic_chset const & arg_)
```

AST · строки 32–33

```
33 Инициализирует — : rr(arg_.rr)
33 Пустое тело функции.
```

<a id="sym-1751584"></a>

## boost::spirit::support::detail::basic_chset::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 36 · function

```
bool boost::spirit::support::detail::basic_chset::test(Char v) const
```

Возвращает результат rr.test с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает rr.test(v)
```

<a id="sym-1751585"></a>

## boost::spirit::support::detail::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 42 · function

```
void boost::spirit::support::detail::basic_chset::set(Char from,Char to)
```

AST · строки 42–45

```
44 Вызывает rr.set(range<Char>(from, to))
```

<a id="sym-1751586"></a>

## boost::spirit::support::detail::basic_chset::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 48 · function

```
void boost::spirit::support::detail::basic_chset::set(Char c)
```

AST · строки 48–51

```
50 Вызывает rr.set(range<Char>(c, c))
```

<a id="sym-1751587"></a>

## boost::spirit::support::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 54 · function

```
void boost::spirit::support::detail::basic_chset::clear(Char from,Char to)
```

AST · строки 54–57

```
56 Вызывает rr.clear(range<Char>(from, to))
```

<a id="sym-1751588"></a>

## boost::spirit::support::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 60 · function

```
void boost::spirit::support::detail::basic_chset::clear(Char c)
```

AST · строки 60–63

```
62 Вызывает rr.clear(range<Char>(c, c))
```

<a id="sym-1751589"></a>

## boost::spirit::support::detail::basic_chset::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 66 · function

```
void boost::spirit::support::detail::basic_chset::clear()
```

Передаёт управление rr.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает rr.clear()
```

<a id="sym-1751590"></a>

## boost::spirit::support::detail::basic_chset::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 72 · function

```
void boost::spirit::support::detail::basic_chset::inverse()
```

AST · строки 72–81

```
74 Объявляет — basic_chset inv;
75 Вызывает inv.set( (std::numeric_limits<Char>::min)(), (std::numeric_limits<Char>::max)() )
79 Обновляет inv операцией -= с *this
80 Вызывает swap(inv)
```

<a id="sym-1751591"></a>

## boost::spirit::support::detail::basic_chset::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 84 · function

```
void boost::spirit::support::detail::basic_chset::swap(basic_chset & x)
```

Передаёт управление rr.swap с аргументами x.rr. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает rr.swap(x.rr)
```

<a id="sym-1751592"></a>

## boost::spirit::support::detail::basic_chset::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 91 · function

```
basic_chset & boost::spirit::support::detail::basic_chset::operator |=(basic_chset const & x)
```

AST · строки 91–97

```
93 Операция — typedef typename range_run<Char>::const_iterator const_iterator;
94 Цикл — for (const_iterator iter = x.rr.begin(); iter != x.rr.end(); ++iter)
95   Вызывает rr.set(*iter)
96 Возвращает *this
```

<a id="sym-1751593"></a>

## boost::spirit::support::detail::basic_chset::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 100 · function

```
basic_chset & boost::spirit::support::detail::basic_chset::operator &=(basic_chset const & x)
```

AST · строки 100–110

```
102 Объявляет — basic_chset inv;
103 Вызывает inv.set( (std::numeric_limits<Char>::min)(), (std::numeric_limits<Char>::max)() )
107 Обновляет inv операцией -= с x
108 Обновляет *this операцией -= с inv
109 Возвращает *this
```

<a id="sym-1751594"></a>

## boost::spirit::support::detail::basic_chset::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 113 · function

```
basic_chset & boost::spirit::support::detail::basic_chset::operator -=(basic_chset const & x)
```

AST · строки 113–119

```
115 Операция — typedef typename range_run<Char>::const_iterator const_iterator;
116 Цикл — for (const_iterator iter = x.rr.begin(); iter != x.rr.end(); ++iter)
117   Вызывает rr.clear(*iter)
118 Возвращает *this
```

<a id="sym-1751595"></a>

## boost::spirit::support::detail::basic_chset::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 122 · function

```
basic_chset & boost::spirit::support::detail::basic_chset::operator ^=(basic_chset const & x)
```

AST · строки 122–129

```
124 Объявляет — basic_chset bma = x;
125 Обновляет bma операцией -= с *this
126 Обновляет *this операцией -= с x
127 Обновляет *this операцией |= с bma
128 Возвращает *this
```

<a id="sym-1751596"></a>

## boost::spirit::support::detail::basic_chset_8bit::basic_chset_8bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 144 · function

```
boost::spirit::support::detail::basic_chset_8bit::basic_chset_8bit()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1751597"></a>

## boost::spirit::support::detail::basic_chset_8bit::basic_chset_8bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 145 · function

```
boost::spirit::support::detail::basic_chset_8bit::basic_chset_8bit(basic_chset_8bit const & arg_)
```

AST · строки 145–146

```
146 Инициализирует — : bset(arg_.bset)
146 Пустое тело функции.
```

<a id="sym-1751598"></a>

## boost::spirit::support::detail::basic_chset_8bit::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 149 · function

```
bool boost::spirit::support::detail::basic_chset_8bit::test(Char v) const
```

AST · строки 149–152

```
151 Возвращает bset.test((unsigned char)v)
```

<a id="sym-1751599"></a>

## boost::spirit::support::detail::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 155 · function

```
void boost::spirit::support::detail::basic_chset_8bit::set(Char from,Char to)
```

AST · строки 155–159

```
157 Цикл — for (int i = from; i <= to; ++i)
158   Вызывает bset.set((unsigned char)i)
```

<a id="sym-1751600"></a>

## boost::spirit::support::detail::basic_chset_8bit::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 162 · function

```
void boost::spirit::support::detail::basic_chset_8bit::set(Char c)
```

AST · строки 162–165

```
164 Вызывает bset.set((unsigned char)c)
```

<a id="sym-1751601"></a>

## boost::spirit::support::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 168 · function

```
void boost::spirit::support::detail::basic_chset_8bit::clear(Char from,Char to)
```

AST · строки 168–172

```
170 Цикл — for (int i = from; i <= to; ++i)
171   Вызывает bset.reset((unsigned char)i)
```

<a id="sym-1751602"></a>

## boost::spirit::support::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 175 · function

```
void boost::spirit::support::detail::basic_chset_8bit::clear(Char c)
```

AST · строки 175–178

```
177 Вызывает bset.reset((unsigned char)c)
```

<a id="sym-1751603"></a>

## boost::spirit::support::detail::basic_chset_8bit::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 181 · function

```
void boost::spirit::support::detail::basic_chset_8bit::clear()
```

Передаёт управление bset.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает bset.reset()
```

<a id="sym-1751604"></a>

## boost::spirit::support::detail::basic_chset_8bit::inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 187 · function

```
void boost::spirit::support::detail::basic_chset_8bit::inverse()
```

Передаёт управление bset.flip без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает bset.flip()
```

<a id="sym-1751605"></a>

## boost::spirit::support::detail::basic_chset_8bit::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 193 · function

```
void boost::spirit::support::detail::basic_chset_8bit::swap(basic_chset_8bit & x)
```

Передаёт управление std::swap с аргументами bset, x.bset. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает std::swap(bset, x.bset)
```

<a id="sym-1751606"></a>

## boost::spirit::support::detail::basic_chset_8bit::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 199 · function

```
basic_chset_8bit & boost::spirit::support::detail::basic_chset_8bit::operator |=(basic_chset_8bit const & x)
```

AST · строки 199–203

```
201 Обновляет bset операцией |= с x.bset
202 Возвращает *this
```

<a id="sym-1751607"></a>

## boost::spirit::support::detail::basic_chset_8bit::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 206 · function

```
basic_chset_8bit & boost::spirit::support::detail::basic_chset_8bit::operator &=(basic_chset_8bit const & x)
```

AST · строки 206–210

```
208 Обновляет bset операцией &= с x.bset
209 Возвращает *this
```

<a id="sym-1751608"></a>

## boost::spirit::support::detail::basic_chset_8bit::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 213 · function

```
basic_chset_8bit & boost::spirit::support::detail::basic_chset_8bit::operator -=(basic_chset_8bit const & x)
```

AST · строки 213–217

```
215 Обновляет bset операцией &= с ~x.bset
216 Возвращает *this
```

<a id="sym-1751609"></a>

## boost::spirit::support::detail::basic_chset_8bit::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/basic_chset.hpp, строка 220 · function

```
basic_chset_8bit & boost::spirit::support::detail::basic_chset_8bit::operator ^=(basic_chset_8bit const & x)
```

AST · строки 220–224

```
222 Обновляет bset операцией ^= с x.bset
223 Возвращает *this
```

<a id="sym-1751610"></a>

## boost::spirit::support::detail::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range.hpp, строка 24 · function

```
boost::spirit::support::detail::range::range()
```

AST · строки 24–24

```
24 Инициализирует — : first(), last()
24 Пустое тело функции.
```

<a id="sym-1751611"></a>

## boost::spirit::support::detail::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range.hpp, строка 25 · function

```
boost::spirit::support::detail::range::range(T first_,T last_)
```

AST · строки 25–25

```
25 Инициализирует — : first(first_), last(last_)
25 Пустое тело функции.
```

<a id="sym-1751612"></a>

## boost::spirit::support::detail::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_functions.hpp, строка 20 · function

```
bool boost::spirit::support::detail::is_valid(Range const & range)
```

Результат определяет оператор <= для левого операнда range.first и правого операнда range.last.

AST · строки 20–24

```
23 Возвращает range.first <= range.last
```

<a id="sym-1751613"></a>

## boost::spirit::support::detail::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_functions.hpp, строка 28 · function

```
bool boost::spirit::support::detail::includes(Range const & range,Range const & other)
```

AST · строки 28–32

```
31 Возвращает (range.first <= other.first) && (range.last >= other.last)
```

<a id="sym-1751614"></a>

## boost::spirit::support::detail::includes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_functions.hpp, строка 36 · function

```
bool boost::spirit::support::detail::includes(Range const & range,typename Range::value_type val)
```

AST · строки 36–40

```
39 Возвращает (range.first <= val) && (range.last >= val)
```

<a id="sym-1751615"></a>

## boost::spirit::support::detail::can_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_functions.hpp, строка 44 · function

```
bool boost::spirit::support::detail::can_merge(Range const & range,Range const & other)
```

AST · строки 44–61

```
49 Операция — typedef typename Range::value_type value_type;
50 Операция — typedef std::numeric_limits<value_type> limits;
52 Объявляет — value_type decr_first = range.first == (limits::min)() ? range.first : range.first-1;
56 Объявляет — value_type incr_last = range.last == (limits::max)() ? range.last : range.last+1;
60 Возвращает (decr_first <= other.last) && (incr_last >= other.first)
```

<a id="sym-1751616"></a>

## boost::spirit::support::detail::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_functions.hpp, строка 65 · function

```
void boost::spirit::support::detail::merge(Range & result,Range const & other)
```

AST · строки 65–72

```
68 Если (result.first > other.first)
69   Записывает в result.first значение other.first
70 Если (result.last < other.last)
71   Записывает в result.last значение other.last
```

<a id="sym-1751617"></a>

## boost::spirit::support::detail::range_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_functions.hpp, строка 81 · function

```
bool boost::spirit::support::detail::range_compare::operator ()(Range const & x,const value_type y) const
```

Результат определяет оператор < для левого операнда x.first и правого операнда y.

AST · строки 81–84

```
83 Возвращает x.first < y
```

<a id="sym-1751618"></a>

## boost::spirit::support::detail::range_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_functions.hpp, строка 86 · function

```
bool boost::spirit::support::detail::range_compare::operator ()(value_type const x,Range const & y) const
```

Результат определяет оператор < для левого операнда x и правого операнда y.first.

AST · строки 86–89

```
88 Возвращает x < y.first
```

<a id="sym-1751619"></a>

## boost::spirit::support::detail::range_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_functions.hpp, строка 91 · function

```
bool boost::spirit::support::detail::range_compare::operator ()(Range const & x,Range const & y) const
```

Результат определяет оператор < для левого операнда x.first и правого операнда y.first.

AST · строки 91–94

```
93 Возвращает x.first < y.first
```

<a id="sym-1751620"></a>

## boost::spirit::support::detail::range_run::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_run.hpp, строка 43 · prototype

```
void boost::spirit::support::detail::range_run::swap(range_run & other)
```

[Разбор связанной реализации](symbols-1752.md#sym-1751627)

<a id="sym-1751621"></a>

## boost::spirit::support::detail::range_run::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_run.hpp, строка 44 · prototype

```
bool boost::spirit::support::detail::range_run::test(Char v) const
```

[Разбор связанной реализации](symbols-1752.md#sym-1751626)

<a id="sym-1751622"></a>

## boost::spirit::support::detail::range_run::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_run.hpp, строка 45 · prototype

```
void boost::spirit::support::detail::range_run::set(range_type const & range)
```

[Разбор связанной реализации](symbols-1752.md#sym-1751628)

<a id="sym-1751623"></a>

## boost::spirit::support::detail::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_run.hpp, строка 46 · prototype

```
void boost::spirit::support::detail::range_run::clear(range_type const & range)
```

[Разбор связанной реализации](symbols-1752.md#sym-1751629)

<a id="sym-1751624"></a>

## boost::spirit::support::detail::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_run.hpp, строка 47 · prototype

```
void boost::spirit::support::detail::range_run::clear()
```

[Разбор связанной реализации](symbols-1752.md#sym-1751630)

<a id="sym-1751625"></a>

## boost::spirit::support::detail::try_merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_run_impl.hpp, строка 22 · function

```
bool boost::spirit::support::detail::try_merge(Run & run,Iterator iter,Range const & range)
```

AST · строки 22–47

```
25 Если (can_merge(*iter, range))
28   Вызывает merge(*iter, range)
31   Объявляет — Iterator i = iter+1;
33   Цикл с условием — while (i != run.end() && i->last <= iter->last)
34     Операция — ++i
36   Если (i != run.end() && i->first-1 <= iter->last)
38     Записывает в iter->last значение i->last
39     Операция — ++i
43   Вызывает run.erase(iter+1, i)
44   Возвращает true
46 Возвращает false
```

<a id="sym-1751626"></a>

## boost::spirit::support::detail::range_run::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_run_impl.hpp, строка 51 · function

```
bool boost::spirit::support::detail::range_run::test(Char val) const
```

AST · строки 51–65

```
53 Если (run.empty())
54   Возвращает false
57 Объявляет — typename storage_type::const_iterator iter = std::upper_bound( run.begin(), run.end(), val, range_compare<range_type>() );
64 Возвращает iter != run.begin() && includes(*(--iter), val)
```

<a id="sym-1751627"></a>

## boost::spirit::support::detail::range_run::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_run_impl.hpp, строка 69 · function

```
void boost::spirit::support::detail::range_run::swap(range_run & other)
```

Передаёт управление run.swap с аргументами other.run. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает run.swap(other.run)
```

<a id="sym-1751628"></a>

## boost::spirit::support::detail::range_run::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_run_impl.hpp, строка 76 · function

```
void boost::spirit::support::detail::range_run::set(range_type const & range)
```

AST · строки 76–114

```
78 Вызывает BOOST_ASSERT(is_valid(range))
79 Если (run.empty())
82   Вызывает run.push_back(range)
83   Завершает вызов без значения
87 Объявляет — typename storage_type::iterator iter = std::upper_bound( run.begin(), run.end(), range, range_compare<range_type>() );
93 Если (iter != run.begin())
96   Если (includes(*(iter-1), range))
98     Завершает вызов без значения
102   Если (try_merge(run, iter-1, range))
104     Завершает вызов без значения
109 Если (iter == run.end() || !try_merge(run, iter, range))
112   Вызывает run.insert(iter, range)
```

<a id="sym-1751629"></a>

## boost::spirit::support::detail::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_run_impl.hpp, строка 118 · function

```
void boost::spirit::support::detail::range_run::clear(range_type const & range)
```

AST · строки 118–175

```
120 Вызывает BOOST_ASSERT(is_valid(range))
121 Если (!run.empty())
124   Объявляет — typename storage_type::iterator iter = std::upper_bound( run.begin(), run.end(), range, range_compare<range_type>() );
131   Если (iter != run.begin())
133     Объявляет — typename storage_type::iterator const left_iter = iter-1;
136     Если (left_iter->first < range.first)
140       Если (left_iter->last > range.last)
142         Объявляет — Char save_last = left_iter->last;
143         Записывает в left_iter->last значение range.first-1
144         Вызывает run.insert(iter, range_type(range.last+1, save_last))
145         Завершает вызов без значения
149       Иначе
149         Если (left_iter->last >= range.first)
151           Записывает в left_iter->last значение range.first-1
157     Иначе
159       Записывает в iter значение left_iter
164   Объявляет — typename storage_type::iterator i = iter;
166   Цикл с условием — while (i != run.end() && i->last <= range.last)
167     Операция — ++i
169   Если (i != run.end() && i->first <= range.last)
170     Записывает в i->first значение range.last+1
173   Вызывает run.erase(iter, i)
```

<a id="sym-1751630"></a>

## boost::spirit::support::detail::range_run::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/char_set/range_run_impl.hpp, строка 179 · function

```
void boost::spirit::support::detail::range_run::clear()
```

Передаёт управление run.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает run.clear()
```

<a id="sym-1751631"></a>

## boost::spirit::traits::optional_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 231 · function

```
type boost::spirit::traits::optional_attribute::call(T const & val)
```

AST · строки 231–234

```
233 Возвращает val
```

<a id="sym-1751632"></a>

## boost::spirit::traits::optional_attribute::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 236 · function

```
bool boost::spirit::traits::optional_attribute::is_valid(T const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 236–239

```
238 Возвращает true
```

<a id="sym-1751633"></a>

## boost::spirit::traits::optional_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 247 · function

```
type boost::spirit::traits::optional_attribute::call(boost::optional<T> const & val)
```

AST · строки 247–250

```
249 Возвращает boost::get<T>(val)
```

<a id="sym-1751634"></a>

## boost::spirit::traits::optional_attribute::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 252 · function

```
bool boost::spirit::traits::optional_attribute::is_valid(boost::optional<T> const & val)
```

AST · строки 252–255

```
254 Возвращает !!val
```

<a id="sym-1751635"></a>

## boost::spirit::traits::optional_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 260 · function

```
optional_attribute<T>::type boost::spirit::traits::optional_value(T const & val)
```

AST · строки 260–263

```
262 Возвращает optional_attribute<T>::call(val)
```

<a id="sym-1751636"></a>

## boost::spirit::traits::optional_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 265 · function

```
unused_type boost::spirit::traits::optional_value(unused_type)
```

AST · строки 265–268

```
267 Возвращает unused
```

<a id="sym-1751637"></a>

## boost::spirit::traits::has_optional_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 271 · function

```
bool boost::spirit::traits::has_optional_value(T const & val)
```

AST · строки 271–274

```
273 Возвращает optional_attribute<T>::is_valid(val)
```

<a id="sym-1751638"></a>

## boost::spirit::traits::has_optional_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 276 · function

```
bool boost::spirit::traits::has_optional_value(unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 276–279

```
278 Возвращает true
```

<a id="sym-1751639"></a>

## boost::spirit::traits::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 283 · prototype

```
bool boost::spirit::traits::push_back(Container & c,T const & val)
```

[Разбор связанной реализации](symbols-1752.md#sym-1751647)

<a id="sym-1751640"></a>

## boost::spirit::traits::push_back_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 289 · function

```
bool boost::spirit::traits::push_back_container::call(Container & c,T const & val)
```

AST · строки 289–293

```
291 Вызывает c.insert(c.end(), val)
292 Возвращает true
```

<a id="sym-1751641"></a>

## boost::spirit::traits::push_back_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 300 · function

```
bool boost::spirit::traits::push_back_container::call(boost::optional<Container> & c,T const & val)
```

AST · строки 300–305

```
302 Если (!c)
303   Записывает в c значение Container()
304 Возвращает push_back(boost::get<Container>(c), val)
```

<a id="sym-1751642"></a>

## boost::spirit::traits::detail::push_back_visitor::push_back_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 315 · function

```
boost::spirit::traits::detail::push_back_visitor::push_back_visitor(T const & t)
```

AST · строки 315–315

```
315 Инициализирует — : t_(t)
315 Пустое тело функции.
```

<a id="sym-1751643"></a>

## boost::spirit::traits::detail::push_back_visitor::push_back_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 318 · function

```
bool boost::spirit::traits::detail::push_back_visitor::push_back_impl(Container & c,mpl::true_) const
```

Возвращает результат push_back с аргументами c, t_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает push_back(c, t_)
```

<a id="sym-1751644"></a>

## boost::spirit::traits::detail::push_back_visitor::push_back_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 324 · function

```
bool boost::spirit::traits::detail::push_back_visitor::push_back_impl(T_ &,mpl::false_) const
```

AST · строки 324–329

```
327 Вызывает BOOST_ASSERT(false && "This variant doesn't hold a container")
328 Возвращает false
```

<a id="sym-1751645"></a>

## boost::spirit::traits::detail::push_back_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 332 · function

```
bool boost::spirit::traits::detail::push_back_visitor::operator ()(T_ & c) const
```

AST с фрагментами · строки 332–335

```
334 Возвращает push_back_impl(c, typename is_container<T_>::type())
```

<a id="sym-1751646"></a>

## boost::spirit::traits::push_back_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 344 · function

```
bool boost::spirit::traits::push_back_container::call(variant<BOOST_VARIANT_ENUM_PARAMS (T_)> & c,T const & val)
```

AST · строки 344–347

```
346 Возвращает apply_visitor(detail::push_back_visitor<T>(val), c)
```

<a id="sym-1751647"></a>

## boost::spirit::traits::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 351 · function

```
bool boost::spirit::traits::push_back(Container & c,T const & val)
```

AST · строки 351–354

```
353 Возвращает push_back_container<Container, T>::call(c, val)
```

<a id="sym-1751648"></a>

## boost::spirit::traits::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 358 · function

```
bool boost::spirit::traits::push_back(Container &,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 358–361

```
360 Возвращает true
```

<a id="sym-1751649"></a>

## boost::spirit::traits::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 365 · function

```
bool boost::spirit::traits::push_back(unused_type,T const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 365–368

```
367 Возвращает true
```

<a id="sym-1751650"></a>

## boost::spirit::traits::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 370 · function

```
bool boost::spirit::traits::push_back(unused_type,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 370–373

```
372 Возвращает true
```

<a id="sym-1751651"></a>

## boost::spirit::traits::is_empty_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 379 · function

```
bool boost::spirit::traits::is_empty_container::call(Container const & c)
```

Возвращает результат c.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает c.empty()
```

<a id="sym-1751652"></a>

## boost::spirit::traits::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 386 · function

```
bool boost::spirit::traits::is_empty(Container const & c)
```

AST · строки 386–389

```
388 Возвращает is_empty_container<Container>::call(c)
```

<a id="sym-1751653"></a>

## boost::spirit::traits::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 391 · function

```
bool boost::spirit::traits::is_empty(unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 391–394

```
393 Возвращает true
```

<a id="sym-1751654"></a>

## boost::spirit::traits::make_container_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 401 · function

```
void boost::spirit::traits::make_container_attribute::call(Container &)
```

AST · строки 401–404

```
402 Пустое тело функции.
```

<a id="sym-1751655"></a>

## boost::spirit::traits::make_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 408 · function

```
void boost::spirit::traits::make_container(T & t)
```

AST · строки 408–411

```
410 Вызывает make_container_attribute<T>::call(t)
```

<a id="sym-1751656"></a>

## boost::spirit::traits::make_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 413 · function

```
void boost::spirit::traits::make_container(unused_type)
```

AST · строки 413–415

```
414 Пустое тело функции.
```

<a id="sym-1751657"></a>

## boost::spirit::traits::begin_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 421 · function

```
container_iterator<Container>::type boost::spirit::traits::begin_container::call(Container & c)
```

Возвращает результат c.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает c.begin()
```

<a id="sym-1751658"></a>

## boost::spirit::traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 429 · function

```
spirit::result_of::begin<Container>::type boost::spirit::traits::begin(Container & c)
```

AST · строки 429–432

```
431 Возвращает begin_container<Container>::call(c)
```

<a id="sym-1751659"></a>

## boost::spirit::traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 435 · function

```
unused_type const * boost::spirit::traits::begin(unused_type)
```

Применяет унарный оператор & к unused и возвращает результат.

AST · строки 435–438

```
437 Возвращает &unused
```

<a id="sym-1751660"></a>

## boost::spirit::traits::end_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 444 · function

```
container_iterator<Container>::type boost::spirit::traits::end_container::call(Container & c)
```

Возвращает результат c.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает c.end()
```

<a id="sym-1751661"></a>

## boost::spirit::traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 452 · function

```
spirit::result_of::end<Container>::type boost::spirit::traits::end(Container & c)
```

AST · строки 452–455

```
454 Возвращает end_container<Container>::call(c)
```

<a id="sym-1751662"></a>

## boost::spirit::traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 458 · function

```
unused_type const * boost::spirit::traits::end(unused_type)
```

Применяет унарный оператор & к unused и возвращает результат.

AST · строки 458–461

```
460 Возвращает &unused
```

<a id="sym-1751663"></a>

## boost::spirit::traits::deref_iterator::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 468 · function

```
type boost::spirit::traits::deref_iterator::call(Iterator & it)
```

AST · строки 468–471

```
470 Возвращает *it
```

<a id="sym-1751664"></a>

## boost::spirit::traits::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 476 · function

```
deref_iterator<Iterator>::type boost::spirit::traits::deref(Iterator & it)
```

AST · строки 476–479

```
478 Возвращает deref_iterator<Iterator>::call(it)
```

<a id="sym-1751665"></a>

## boost::spirit::traits::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 482 · function

```
unused_type boost::spirit::traits::deref(unused_type const *)
```

AST · строки 482–485

```
484 Возвращает unused
```

<a id="sym-1751666"></a>

## boost::spirit::traits::next_iterator::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 491 · function

```
void boost::spirit::traits::next_iterator::call(Iterator & it)
```

AST · строки 491–494

```
493 Операция — ++it
```

<a id="sym-1751667"></a>

## boost::spirit::traits::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 498 · function

```
void boost::spirit::traits::next(Iterator & it)
```

AST · строки 498–501

```
500 Вызывает next_iterator<Iterator>::call(it)
```

<a id="sym-1751668"></a>

## boost::spirit::traits::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 503 · function

```
void boost::spirit::traits::next(unused_type const *)
```

AST · строки 503–506

```
504 Пустое тело функции.
```

<a id="sym-1751669"></a>

## boost::spirit::traits::compare_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 512 · function

```
bool boost::spirit::traits::compare_iterators::call(Iterator const & it1,Iterator const & it2)
```

Результат определяет оператор == для левого операнда it1 и правого операнда it2.

AST · строки 512–515

```
514 Возвращает it1 == it2
```

<a id="sym-1751670"></a>

## boost::spirit::traits::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 519 · function

```
bool boost::spirit::traits::compare(Iterator & it1,Iterator & it2)
```

AST · строки 519–522

```
521 Возвращает compare_iterators<Iterator>::call(it1, it2)
```

<a id="sym-1751671"></a>

## boost::spirit::traits::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/container.hpp, строка 524 · function

```
bool boost::spirit::traits::compare(unused_type const *,unused_type const *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 524–527

```
526 Возвращает false
```

<a id="sym-1751672"></a>

## boost::spirit::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/context.hpp, строка 103 · function

```
boost::spirit::context::context(typename Attributes::car_type attribute)
```

AST · строки 103–104

```
104 Инициализирует — : attributes(attribute, fusion::nil_()), locals()
104 Пустое тело функции.
```

<a id="sym-1751673"></a>

## boost::spirit::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/context.hpp, строка 107 · function

```
boost::spirit::context::context(typename Attributes::car_type attribute,Args const & args,Context & caller_context)
```

AST · строки 107–120

```
111 Инициализирует — : attributes( attribute , fusion::as_list( fusion::transform( args , detail::expand_arg<Context>(caller_context) ) ) ) , locals()
120 Пустое тело функции.
```

<a id="sym-1751674"></a>

## boost::spirit::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/context.hpp, строка 122 · function

```
boost::spirit::context::context(Attributes const & attributes_)
```

AST · строки 122–123

```
123 Инициализирует — : attributes(attributes_), locals()
123 Пустое тело функции.
```

<a id="sym-1751675"></a>

## boost::spirit::attribute::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/context.hpp, строка 194 · function

```
result<Env>::type boost::spirit::attribute::eval(Env const & env) const
```

AST · строки 194–197

```
196 Возвращает fusion::at_c<N>((fusion::at_c<1>(env.args())).attributes)
```

<a id="sym-1751676"></a>

## boost::spirit::local_variable::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/context.hpp, строка 230 · function

```
result<Env>::type boost::spirit::local_variable::eval(Env const & env) const
```

AST · строки 230–233

```
232 Возвращает get_arg<N>((fusion::at_c<1>(env.args())).locals)
```

<a id="sym-1751677"></a>

## boost::spirit::bad_any_cast::bad_any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 48 · function

```
boost::spirit::bad_any_cast::bad_any_cast(boost::core::typeinfo const & src,boost::core::typeinfo const & dest)
```

AST · строки 48–50

```
49 Инициализирует — : from(src.name()), to(dest.name())
50 Пустое тело функции.
```

<a id="sym-1751678"></a>

## boost::spirit::bad_any_cast::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 52 · function

```
const char * boost::spirit::bad_any_cast::what() const
```

Границы Ctags · строки 52–55

```
54 Возвращает "bad any cast"
```

<a id="sym-1751679"></a>

## boost::spirit::detail::fxns::type::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 86 · function

```
boost::core::typeinfo const & boost::spirit::detail::fxns::type::get_type()
```

Возвращает результат BOOST_CORE_TYPEID с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–89

```
88 Возвращает BOOST_CORE_TYPEID(T)
```

<a id="sym-1751680"></a>

## boost::spirit::detail::fxns::type::static_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 90 · function

```
void boost::spirit::detail::fxns::type::static_delete(void ** x)
```

AST · строки 90–93

```
92 Вызывает reinterpret_cast<T*>(x)->~T()
```

<a id="sym-1751681"></a>

## boost::spirit::detail::fxns::type::destruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 94 · function

```
void boost::spirit::detail::fxns::type::destruct(void ** x)
```

AST · строки 94–97

```
96 Вызывает reinterpret_cast<T*>(x)->~T()
```

<a id="sym-1751682"></a>

## boost::spirit::detail::fxns::type::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 98 · function

```
void boost::spirit::detail::fxns::type::clone(void * const * src,void ** dest)
```

AST · строки 98–101

```
100 Операция — new (dest) T(*reinterpret_cast<T const*>(src))
```

<a id="sym-1751683"></a>

## boost::spirit::detail::fxns::type::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 102 · function

```
void boost::spirit::detail::fxns::type::move(void * const * src,void ** dest)
```

AST · строки 102–106

```
104 Записывает в *reinterpret_cast<T*>(dest) значение *reinterpret_cast<T const*>(src)
```

<a id="sym-1751684"></a>

## boost::spirit::detail::fxns::type::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 108 · function

```
std::basic_istream<Char> & boost::spirit::detail::fxns::type::stream_in(std::basic_istream<Char> & i,void ** obj)
```

AST · строки 108–112

```
110 Операция — i >> *reinterpret_cast<T*>(obj)
111 Возвращает i
```

<a id="sym-1751685"></a>

## boost::spirit::detail::fxns::type::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 114 · function

```
std::basic_ostream<Char> & boost::spirit::detail::fxns::type::stream_out(std::basic_ostream<Char> & o,void * const * obj)
```

AST · строки 114–118

```
116 Операция — o << *reinterpret_cast<T const*>(obj)
117 Возвращает o
```

<a id="sym-1751686"></a>

## boost::spirit::detail::fxns::type::get_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 129 · function

```
boost::core::typeinfo const & boost::spirit::detail::fxns::type::get_type()
```

Возвращает результат BOOST_CORE_TYPEID с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 129–132

```
131 Возвращает BOOST_CORE_TYPEID(T)
```

<a id="sym-1751687"></a>

## boost::spirit::detail::fxns::type::static_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 133 · function

```
void boost::spirit::detail::fxns::type::static_delete(void ** x)
```

AST · строки 133–137

```
136 Операция — delete static_cast<T*>(*x)
```

<a id="sym-1751688"></a>

## boost::spirit::detail::fxns::type::destruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 138 · function

```
void boost::spirit::detail::fxns::type::destruct(void ** x)
```

AST · строки 138–142

```
141 Вызывает static_cast<T*>(*x)->~T()
```

<a id="sym-1751689"></a>

## boost::spirit::detail::fxns::type::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 143 · function

```
void boost::spirit::detail::fxns::type::clone(void * const * src,void ** dest)
```

AST · строки 143–146

```
145 Записывает в *dest значение new T(*static_cast<T const*>(*src))
```

<a id="sym-1751690"></a>

## boost::spirit::detail::fxns::type::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 147 · function

```
void boost::spirit::detail::fxns::type::move(void * const * src,void ** dest)
```

AST · строки 147–151

```
149 Записывает в *static_cast<T*>(*dest) значение *static_cast<T const*>(*src)
```

<a id="sym-1751691"></a>

## boost::spirit::detail::fxns::type::stream_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 153 · function

```
std::basic_istream<Char> & boost::spirit::detail::fxns::type::stream_in(std::basic_istream<Char> & i,void ** obj)
```

AST · строки 153–157

```
155 Операция — i >> *static_cast<T*>(*obj)
156 Возвращает i
```

<a id="sym-1751692"></a>

## boost::spirit::detail::fxns::type::stream_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 159 · function

```
std::basic_ostream<Char> & boost::spirit::detail::fxns::type::stream_out(std::basic_ostream<Char> & o,void * const * obj)
```

AST · строки 159–163

```
161 Операция — o << *static_cast<T const*>(*obj)
162 Возвращает o
```

<a id="sym-1751693"></a>

## boost::spirit::detail::get_table::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 173 · function

```
fxn_ptr_table<Char> * boost::spirit::detail::get_table::get()
```

AST · строки 173–186

```
175 Объявляет — static fxn_ptr_table<Char> static_table = { fxns<is_small>::template type<T, Char>::get_type, fxns<is_small>::template type<T, Char>::static_delete, fxns<is_small>::template type<T, Char>::destruct, fxns<is_small>::template type<T, Char>::clone, fxns<is_small>::template type<T, Char>::move, fxns<is_small>::template type<T, Char>::stream_in, fxns<is_small>::template type<T, Char>::stream_out };
185 Возвращает &static_table
```

<a id="sym-1751694"></a>

## boost::spirit::detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 194 · function

```
std::basic_istream<Char> & boost::spirit::detail::operator >>(std::basic_istream<Char> & i,empty &)
```

AST · строки 194–208

```
204 Вызывает BOOST_ASSERT(false && "Tried to insert from a std istream into an empty " "hold_any instance")
207 Возвращает i
```

<a id="sym-1751695"></a>

## boost::spirit::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 212 · function

```
std::basic_ostream<Char> & boost::spirit::detail::operator <<(std::basic_ostream<Char> & o,empty const &)
```

AST · строки 212–215

```
214 Возвращает o
```

<a id="sym-1751696"></a>

## boost::spirit::basic_hold_any::basic_hold_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 225 · function

```
boost::spirit::basic_hold_any::basic_hold_any(T const & x)
```

AST с фрагментами · строки 225–230

```
226 Инициализирует — : table(spirit::detail::get_table<T>::template get<Char>()), object(0)
228 Фрагмент с неоднозначным синтаксисом — new_object(object, x, typename spirit::detail::get_table<T>::is_small())
229 Операция — ;
```

<a id="sym-1751697"></a>

## boost::spirit::basic_hold_any::basic_hold_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 232 · function

```
boost::spirit::basic_hold_any::basic_hold_any()
```

AST · строки 232–236

```
233 Инициализирует — : table(spirit::detail::get_table<spirit::detail::empty>::template get<Char>()), object(0)
235 Пустое тело функции.
```

<a id="sym-1751698"></a>

## boost::spirit::basic_hold_any::basic_hold_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 238 · function

```
boost::spirit::basic_hold_any::basic_hold_any(basic_hold_any const & x)
```

AST · строки 238–243

```
239 Инициализирует — : table(spirit::detail::get_table<spirit::detail::empty>::template get<Char>()), object(0)
242 Вызывает assign(x)
```

<a id="sym-1751699"></a>

## boost::spirit::basic_hold_any::~basic_hold_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 245 · function

```
boost::spirit::basic_hold_any::~basic_hold_any()
```

Передаёт управление table->static_delete с аргументами &object. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает table->static_delete(&object)
```

<a id="sym-1751700"></a>

## boost::spirit::basic_hold_any::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 251 · function

```
basic_hold_any & boost::spirit::basic_hold_any::assign(basic_hold_any const & x)
```

Границы Ctags · строки 251–266

```
253 Если (&x != this)
255   Если (table == x.table)
257     Вызывает table->move(&x.object, &object)
259   Иначе
260     Вызывает reset()
261     Вызывает x.table->clone(&x.object, &object)
262     Записывает в table значение x.table
265 Возвращает *this
```

<a id="sym-1751701"></a>

## boost::spirit::basic_hold_any::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 269 · function

```
basic_hold_any & boost::spirit::basic_hold_any::assign(T const & x)
```

Границы Ctags · строки 269–299

```
272 Объявляет — spirit::detail::fxn_ptr_table<Char>* x_table = spirit::detail::get_table<T>::template get<Char>();
274 Если (table == x_table)
276   Вызывает table->destruct(&object)
277   Если (spirit::detail::get_table<T>::is_small::value)
279     Операция — new (&object) T(x)
281   Иначе
283     Операция — new (object) T(x)
286 Иначе
287   Если (spirit::detail::get_table<T>::is_small::value)
289     Вызывает table->destruct(&object)
290     Операция — new (&object) T(x)
292   Иначе
293     Вызывает reset()
294     Записывает в object значение new T(x)
296   Записывает в table значение x_table
298 Возвращает *this
```

<a id="sym-1751702"></a>

## boost::spirit::basic_hold_any::new_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 302 · function

```
void boost::spirit::basic_hold_any::new_object(void * & object,T const & x,mpl::true_)
```

AST · строки 302–305

```
304 Операция — new (&object) T(x)
```

<a id="sym-1751703"></a>

## boost::spirit::basic_hold_any::new_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 308 · function

```
void boost::spirit::basic_hold_any::new_object(void * & object,T const & x,mpl::false_)
```

AST · строки 308–311

```
310 Записывает в object значение new T(x)
```

<a id="sym-1751704"></a>

## boost::spirit::basic_hold_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 316 · function

```
basic_hold_any & boost::spirit::basic_hold_any::operator =(T && x)
```

Границы Ctags · строки 316–319

```
318 Возвращает assign(std::forward<T>(x))
```

<a id="sym-1751705"></a>

## boost::spirit::basic_hold_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 322 · function

```
basic_hold_any & boost::spirit::basic_hold_any::operator =(T & x)
```

Возвращает результат assign с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 322–325

```
324 Возвращает assign(x)
```

<a id="sym-1751706"></a>

## boost::spirit::basic_hold_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 328 · function

```
basic_hold_any & boost::spirit::basic_hold_any::operator =(T const & x)
```

Возвращает результат assign с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 328–331

```
330 Возвращает assign(x)
```

<a id="sym-1751707"></a>

## boost::spirit::basic_hold_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 334 · function

```
basic_hold_any & boost::spirit::basic_hold_any::operator =(basic_hold_any const & x)
```

Возвращает результат assign с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 334–337

```
336 Возвращает assign(x)
```

<a id="sym-1751708"></a>

## boost::spirit::basic_hold_any::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 340 · function

```
basic_hold_any & boost::spirit::basic_hold_any::swap(basic_hold_any & x)
```

Границы Ctags · строки 340–345

```
342 Вызывает std::swap(table, x.table)
343 Вызывает std::swap(object, x.object)
344 Возвращает *this
```

<a id="sym-1751709"></a>

## boost::spirit::basic_hold_any::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 347 · function

```
boost::core::typeinfo const & boost::spirit::basic_hold_any::type() const
```

Возвращает результат table->get_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 347–350

```
349 Возвращает table->get_type()
```

<a id="sym-1751710"></a>

## boost::spirit::basic_hold_any::cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 353 · function

```
T const & boost::spirit::basic_hold_any::cast() const
```

Границы Ctags · строки 353–361

```
355 Если (type() != BOOST_CORE_TYPEID(T))
356   Выбрасывает исключение — throw bad_any_cast(type(), BOOST_CORE_TYPEID(T));
358 Возвращает spirit::detail::get_table<T>::is_small::value ? *reinterpret_cast<T const*>(&object) : *reinterpret_cast<T const*>(object)
```

<a id="sym-1751711"></a>

## boost::spirit::basic_hold_any::operator T const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 367 · function

```
boost::spirit::basic_hold_any::operator T const&() const
```

Границы Ctags · строки 367–367

```
367 Возвращает cast<T>()
```

<a id="sym-1751712"></a>

## boost::spirit::basic_hold_any::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 370 · function

```
bool boost::spirit::basic_hold_any::empty() const
```

AST · строки 370–373

```
372 Возвращает table == spirit::detail::get_table<spirit::detail::empty>::template get<Char>()
```

<a id="sym-1751713"></a>

## boost::spirit::basic_hold_any::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 375 · function

```
void boost::spirit::basic_hold_any::reset()
```

AST · строки 375–383

```
377 Если (!empty())
379   Вызывает table->static_delete(&object)
380   Записывает в table значение spirit::detail::get_table<spirit::detail::empty>::template get<Char>()
381   Записывает в object значение 0
```

<a id="sym-1751714"></a>

## boost::spirit::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 391 · function

```
std::basic_istream<Char_> & boost::spirit::operator >>(std::basic_istream<Char_> & i,basic_hold_any<Char_> & obj)
```

Возвращает результат obj.table->stream_in с аргументами i, &obj.object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает obj.table->stream_in(i, &obj.object)
```

<a id="sym-1751715"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 398 · function

```
std::basic_ostream<Char_> & boost::spirit::operator <<(std::basic_ostream<Char_> & o,basic_hold_any<Char_> const & obj)
```

Возвращает результат obj.table->stream_out с аргументами o, &obj.object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает obj.table->stream_out(o, &obj.object)
```

<a id="sym-1751716"></a>

## boost::spirit::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 417 · function

```
T * boost::spirit::any_cast(basic_hold_any<Char> * operand)
```

AST · строки 417–425

```
419 Если (operand && operand->type() == BOOST_CORE_TYPEID(T))
420   Возвращает spirit::detail::get_table<T>::is_small::value ? reinterpret_cast<T*>(&operand->object) : reinterpret_cast<T*>(operand->object)
424 Возвращает 0
```

<a id="sym-1751717"></a>

## boost::spirit::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 428 · function

```
T const * boost::spirit::any_cast(basic_hold_any<Char> const * operand)
```

AST · строки 428–431

```
430 Возвращает any_cast<T>(const_cast<basic_hold_any<Char>*>(operand))
```

<a id="sym-1751718"></a>

## boost::spirit::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 434 · function

```
T boost::spirit::any_cast(basic_hold_any<Char> & operand)
```

AST с фрагментами · строки 434–443

```
436 Операция — typedef BOOST_DEDUCED_TYPENAME remove_reference<T>::type nonref;
439 Объявляет — nonref* result = any_cast<nonref>(&operand);
440 Если (!result)
441   Вызывает boost::throw_exception(bad_any_cast(operand.type(), BOOST_CORE_TYPEID(T)))
442 Возвращает *result
```

<a id="sym-1751719"></a>

## boost::spirit::any_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/hold_any.hpp, строка 446 · function

```
T const & boost::spirit::any_cast(basic_hold_any<Char> const & operand)
```

Границы Ctags с фрагментами · строки 446–452

```
448 Операция — typedef BOOST_DEDUCED_TYPENAME remove_reference<T>::type nonref;
451 Возвращает any_cast<nonref const&>(const_cast<basic_hold_any<Char> &>(operand))
```

<a id="sym-1751720"></a>

## boost::lexer::char_traits::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/char_traits.hpp, строка 22 · function

```
index_type boost::lexer::char_traits::call(CharT ch)
```

AST · строки 22–25

```
24 Возвращает ch
```

<a id="sym-1751721"></a>

## boost::lexer::char_traits::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/char_traits.hpp, строка 34 · function

```
index_type boost::lexer::char_traits::call(char ch)
```

AST · строки 34–37

```
36 Возвращает static_cast<index_type>(ch)
```

<a id="sym-1751722"></a>

## boost::lexer::char_traits::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/char_traits.hpp, строка 46 · function

```
index_type boost::lexer::char_traits::call(wchar_t ch)
```

AST · строки 46–49

```
48 Возвращает ch
```

<a id="sym-1751723"></a>

## boost::lexer::detail::ptr_list::ptr_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_list.hpp, строка 23 · function

```
boost::lexer::detail::ptr_list::ptr_list()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1751724"></a>

## boost::lexer::detail::ptr_list::~ptr_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_list.hpp, строка 27 · function

```
boost::lexer::detail::ptr_list::~ptr_list()
```

AST · строки 27–30

```
29 Вызывает clear ()
```

<a id="sym-1751725"></a>

## boost::lexer::detail::ptr_list::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_list.hpp, строка 32 · function

```
list * boost::lexer::detail::ptr_list::operator ->()
```

Применяет унарный оператор & к _list и возвращает результат.

AST · строки 32–35

```
34 Возвращает &_list
```

<a id="sym-1751726"></a>

## boost::lexer::detail::ptr_list::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_list.hpp, строка 37 · function

```
const list * boost::lexer::detail::ptr_list::operator ->() const
```

Применяет унарный оператор & к _list и возвращает результат.

AST · строки 37–40

```
39 Возвращает &_list
```

<a id="sym-1751727"></a>

## boost::lexer::detail::ptr_list::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_list.hpp, строка 42 · function

```
list & boost::lexer::detail::ptr_list::operator *()
```

Границы Ctags · строки 42–45

```
44 Возвращает _list
```

<a id="sym-1751728"></a>

## boost::lexer::detail::ptr_list::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_list.hpp, строка 47 · function

```
const list & boost::lexer::detail::ptr_list::operator *() const
```

Границы Ctags · строки 47–50

```
49 Возвращает _list
```

<a id="sym-1751729"></a>

## boost::lexer::detail::ptr_list::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_list.hpp, строка 52 · function

```
void boost::lexer::detail::ptr_list::clear()
```

AST · строки 52–59

```
54 Цикл с условием — while (!_list.empty ())
56   Операция — delete _list.front ()
57   Вызывает _list.pop_front ()
```

<a id="sym-1751730"></a>

## boost::lexer::detail::ptr_list::ptr_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_list.hpp, строка 64 · prototype

```
boost::lexer::detail::ptr_list::ptr_list(const ptr_list &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1751731"></a>

## boost::lexer::detail::ptr_list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_list.hpp, строка 65 · prototype

```
ptr_list & boost::lexer::detail::ptr_list::operator =(const ptr_list &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1751732"></a>

## boost::lexer::detail::ptr_vector::ptr_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 24 · function

```
boost::lexer::detail::ptr_vector::ptr_vector()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1751733"></a>

## boost::lexer::detail::ptr_vector::~ptr_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 28 · function

```
boost::lexer::detail::ptr_vector::~ptr_vector()
```

AST · строки 28–31

```
30 Вызывает clear ()
```

<a id="sym-1751734"></a>

## boost::lexer::detail::ptr_vector::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 33 · function

```
vector * boost::lexer::detail::ptr_vector::operator ->()
```

Применяет унарный оператор & к _vector и возвращает результат.

AST · строки 33–36

```
35 Возвращает &_vector
```

<a id="sym-1751735"></a>

## boost::lexer::detail::ptr_vector::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 38 · function

```
const vector * boost::lexer::detail::ptr_vector::operator ->() const
```

Применяет унарный оператор & к _vector и возвращает результат.

AST · строки 38–41

```
40 Возвращает &_vector
```

<a id="sym-1751736"></a>

## boost::lexer::detail::ptr_vector::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 43 · function

```
vector & boost::lexer::detail::ptr_vector::operator *()
```

Границы Ctags · строки 43–46

```
45 Возвращает _vector
```

<a id="sym-1751737"></a>

## boost::lexer::detail::ptr_vector::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 48 · function

```
const vector & boost::lexer::detail::ptr_vector::operator *() const
```

Границы Ctags · строки 48–51

```
50 Возвращает _vector
```

<a id="sym-1751738"></a>

## boost::lexer::detail::ptr_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 53 · function

```
Type * & boost::lexer::detail::ptr_vector::operator [] (const std::size_t index_)
```

Возвращает результат индексирования _vector значением index_. Проверка допустимости индекса внутри оператора [] зависит от типа _vector.

Границы Ctags · строки 53–56

```
55 Возвращает _vector[index_]
```

<a id="sym-1751739"></a>

## boost::lexer::detail::ptr_vector::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 58 · function

```
Type * const & boost::lexer::detail::ptr_vector::operator [] (const std::size_t index_) const
```

Возвращает результат индексирования _vector значением index_. Проверка допустимости индекса внутри оператора [] зависит от типа _vector.

Границы Ctags · строки 58–61

```
60 Возвращает _vector[index_]
```

<a id="sym-1751740"></a>

## boost::lexer::detail::ptr_vector::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 63 · function

```
bool boost::lexer::detail::ptr_vector::operator ==(const ptr_vector & rhs_) const
```

AST · строки 63–80

```
65 Объявляет — bool equal_ = _vector.size () == rhs_._vector.size ();
67 Если (equal_)
69   Объявляет — typename vector::const_iterator lhs_iter_ = _vector.begin ();
70   Объявляет — typename vector::const_iterator end_ = _vector.end ();
71   Объявляет — typename vector::const_iterator rhs_iter_ = rhs_._vector.begin ();
73   Цикл — for (; equal_ && lhs_iter_ != end_; ++lhs_iter_, ++rhs_iter_)
75     Записывает в equal_ значение **lhs_iter_ == **rhs_iter_
79 Возвращает equal_
```

<a id="sym-1751741"></a>

## boost::lexer::detail::ptr_vector::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 82 · function

```
void boost::lexer::detail::ptr_vector::clear()
```

AST · строки 82–96

```
84 Если (!_vector.empty ())
86   Объявляет — Type **iter_ = &_vector.front ();
87   Объявляет — Type **end_ = iter_ + _vector.size ();
89   Цикл — for (; iter_ != end_; ++iter_)
91     Операция — delete *iter_
95 Вызывает _vector.clear ()
```

<a id="sym-1751742"></a>

## boost::lexer::detail::ptr_vector::ptr_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 101 · prototype

```
boost::lexer::detail::ptr_vector::ptr_vector(const ptr_vector &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1751743"></a>

## boost::lexer::detail::ptr_vector::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/containers/ptr_vector.hpp, строка 102 · prototype

```
ptr_vector & boost::lexer::detail::ptr_vector::operator =(const ptr_vector &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1751744"></a>

## boost::lexer::detail::basic_char_state_machine::state::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/conversion/char_state_machine.hpp, строка 38 · function

```
boost::lexer::detail::basic_char_state_machine::state::state()
```

AST · строки 38–46

```
38 Инициализирует — : _end_state (false), _id (0), _unique_id (npos), _state (0), _bol_index (npos), _eol_index (npos)
45 Пустое тело функции.
```

<a id="sym-1751745"></a>

## boost::lexer::detail::basic_char_state_machine::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/conversion/char_state_machine.hpp, строка 54 · function

```
bool boost::lexer::detail::basic_char_state_machine::empty() const
```

AST · строки 54–57

```
56 Возвращает _sm_vector.empty ()
```

<a id="sym-1751746"></a>

## boost::lexer::detail::basic_char_state_machine::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/conversion/char_state_machine.hpp, строка 59 · function

```
void boost::lexer::detail::basic_char_state_machine::clear()
```

AST · строки 59–62

```
61 Вызывает _sm_vector.clear ()
```

<a id="sym-1751747"></a>

## boost::lexer::detail::basic_char_state_machine::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/conversion/char_state_machine.hpp, строка 64 · function

```
void boost::lexer::detail::basic_char_state_machine::swap(basic_char_state_machine & csm_)
```

AST · строки 64–67

```
66 Вызывает _sm_vector.swap (csm_._sm_vector)
```

<a id="sym-1751748"></a>

## boost::lexer::basic_debug::escape_control_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 29 · function

```
void boost::lexer::basic_debug::escape_control_chars(const string & in_,string & out_)
```

AST · строки 29–42

```
31 Объявляет — const CharT *ptr_ = in_.c_str ();
32 Объявляет — std::size_t size_ = in_.size ();
34 Вызывает out_.clear ()
36 Цикл с условием — while (size_)
38   Вызывает basic_string_token<CharT>::escape_char (*ptr_, out_)
39   Операция — ++ptr_
40   Операция — --size_
```

<a id="sym-1751749"></a>

## boost::lexer::basic_debug::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 44 · function

```
void boost::lexer::basic_debug::dump(const basic_state_machine<CharT> & state_machine_,basic_rules<CharT> & rules_,ostream & stream_)
```

AST · строки 44–60

```
47 Объявляет — typename basic_state_machine<CharT>::iterator iter_ = state_machine_.begin ();
49 Объявляет — typename basic_state_machine<CharT>::iterator end_ = state_machine_.end ();
52 Цикл — for (std::size_t dfa_ = 0, dfas_ = state_machine_.size (); dfa_ < dfas_; ++dfa_)
55   Вызывает lexer_state (stream_)
56   Операция — stream_ << rules_.state (dfa_) << std::endl << std::endl
58   Вызывает dump_ex (iter_, stream_)
```

<a id="sym-1751750"></a>

## boost::lexer::basic_debug::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 62 · function

```
void boost::lexer::basic_debug::dump(const basic_state_machine<CharT> & state_machine_,ostream & stream_)
```

AST · строки 62–78

```
65 Объявляет — typename basic_state_machine<CharT>::iterator iter_ = state_machine_.begin ();
67 Объявляет — typename basic_state_machine<CharT>::iterator end_ = state_machine_.end ();
70 Цикл — for (std::size_t dfa_ = 0, dfas_ = state_machine_.size (); dfa_ < dfas_; ++dfa_)
73   Вызывает lexer_state (stream_)
74   Операция — stream_ << dfa_ << std::endl << std::endl
76   Вызывает dump_ex (iter_, stream_)
```

<a id="sym-1751751"></a>

## boost::lexer::basic_debug::dump_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 83 · function

```
void boost::lexer::basic_debug::dump_ex(typename basic_state_machine<CharT>::iterator & iter_,ostream & stream_)
```

AST · строки 83–163

```
86 Объявляет — const std::size_t states_ = iter_->states;
88 Цикл — for (std::size_t i_ = 0; i_ < states_; ++i_)
90   Вызывает state (stream_)
91   Операция — stream_ << i_ << std::endl
93   Если (iter_->end_state)
95     Вызывает end_state (stream_)
96     Операция — stream_ << iter_->id
97     Вызывает unique_id (stream_)
98     Операция — stream_ << iter_->unique_id
99     Вызывает dfa (stream_)
100     Операция — stream_ << iter_->goto_dfa
101     Операция — stream_ << std::endl
104   Если (iter_->bol_index != npos)
106     Вызывает bol (stream_)
107     Операция — stream_ << iter_->bol_index << std::endl
110   Если (iter_->eol_index != npos)
112     Вызывает eol (stream_)
113     Операция — stream_ << iter_->eol_index << std::endl
116   Объявляет — const std::size_t transitions_ = iter_->transitions;
118   Если (transitions_ == 0)
120     Операция — ++iter_
123   Цикл — for (std::size_t t_ = 0; t_ < transitions_; ++t_)
125     Объявляет — std::size_t goto_state_ = iter_->goto_state;
127     Если (iter_->token.any ())
129       Вызывает any (stream_)
131     Иначе
133       Вызывает open_bracket (stream_)
135       Если (iter_->token._negated)
137         Вызывает negated (stream_)
140       Объявляет — string charset_;
141       Объявляет — CharT c_ = 0;
143       Вызывает escape_control_chars (iter_->token._charset, charset_)
145       Записывает в c_ значение *charset_.c_str ()
147       Если (!iter_->token._negated && (c_ == '^' || c_ == ']'))
150         Операция — stream_ << '\\'
153       Операция — stream_ << charset_
154       Вызывает close_bracket (stream_)
157     Операция — stream_ << goto_state_ << std::endl
158     Операция — ++iter_
161   Операция — stream_ << std::endl
```

<a id="sym-1751752"></a>

## boost::lexer::basic_debug::lexer_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 165 · function

```
void boost::lexer::basic_debug::lexer_state(std::ostream & stream_)
```

AST · строки 165–168

```
167 Операция — stream_ << "Lexer state: "
```

<a id="sym-1751753"></a>

## boost::lexer::basic_debug::lexer_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 170 · function

```
void boost::lexer::basic_debug::lexer_state(std::wostream & stream_)
```

AST · строки 170–173

```
172 Операция — stream_ << L"Lexer state: "
```

<a id="sym-1751754"></a>

## boost::lexer::basic_debug::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 175 · function

```
void boost::lexer::basic_debug::state(std::ostream & stream_)
```

AST · строки 175–178

```
177 Операция — stream_ << "State: "
```

<a id="sym-1751755"></a>

## boost::lexer::basic_debug::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 180 · function

```
void boost::lexer::basic_debug::state(std::wostream & stream_)
```

AST · строки 180–183

```
182 Операция — stream_ << L"State: "
```

<a id="sym-1751756"></a>

## boost::lexer::basic_debug::bol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 185 · function

```
void boost::lexer::basic_debug::bol(std::ostream & stream_)
```

AST · строки 185–188

```
187 Операция — stream_ << "  BOL -> "
```

<a id="sym-1751757"></a>

## boost::lexer::basic_debug::bol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 190 · function

```
void boost::lexer::basic_debug::bol(std::wostream & stream_)
```

AST · строки 190–193

```
192 Операция — stream_ << L"  BOL -> "
```

<a id="sym-1751758"></a>

## boost::lexer::basic_debug::eol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 195 · function

```
void boost::lexer::basic_debug::eol(std::ostream & stream_)
```

AST · строки 195–198

```
197 Операция — stream_ << "  EOL -> "
```

<a id="sym-1751759"></a>

## boost::lexer::basic_debug::eol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 200 · function

```
void boost::lexer::basic_debug::eol(std::wostream & stream_)
```

AST · строки 200–203

```
202 Операция — stream_ << L"  EOL -> "
```

<a id="sym-1751760"></a>

## boost::lexer::basic_debug::end_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 205 · function

```
void boost::lexer::basic_debug::end_state(std::ostream & stream_)
```

AST · строки 205–208

```
207 Операция — stream_ << "  END STATE, Id = "
```

<a id="sym-1751761"></a>

## boost::lexer::basic_debug::end_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 210 · function

```
void boost::lexer::basic_debug::end_state(std::wostream & stream_)
```

AST · строки 210–213

```
212 Операция — stream_ << L"  END STATE, Id = "
```

<a id="sym-1751762"></a>

## boost::lexer::basic_debug::unique_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 215 · function

```
void boost::lexer::basic_debug::unique_id(std::ostream & stream_)
```

AST · строки 215–218

```
217 Операция — stream_ << ", Unique Id = "
```

<a id="sym-1751763"></a>

## boost::lexer::basic_debug::unique_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 220 · function

```
void boost::lexer::basic_debug::unique_id(std::wostream & stream_)
```

AST · строки 220–223

```
222 Операция — stream_ << L", Unique Id = "
```

<a id="sym-1751764"></a>

## boost::lexer::basic_debug::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 225 · function

```
void boost::lexer::basic_debug::any(std::ostream & stream_)
```

AST · строки 225–228

```
227 Операция — stream_ << "  . -> "
```

<a id="sym-1751765"></a>

## boost::lexer::basic_debug::any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 230 · function

```
void boost::lexer::basic_debug::any(std::wostream & stream_)
```

AST · строки 230–233

```
232 Операция — stream_ << L"  . -> "
```

<a id="sym-1751766"></a>

## boost::lexer::basic_debug::open_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 235 · function

```
void boost::lexer::basic_debug::open_bracket(std::ostream & stream_)
```

AST · строки 235–238

```
237 Операция — stream_ << "  ["
```

<a id="sym-1751767"></a>

## boost::lexer::basic_debug::open_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 240 · function

```
void boost::lexer::basic_debug::open_bracket(std::wostream & stream_)
```

AST · строки 240–243

```
242 Операция — stream_ << L"  ["
```

<a id="sym-1751768"></a>

## boost::lexer::basic_debug::negated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 245 · function

```
void boost::lexer::basic_debug::negated(std::ostream & stream_)
```

AST · строки 245–248

```
247 Операция — stream_ << "^"
```

<a id="sym-1751769"></a>

## boost::lexer::basic_debug::negated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 250 · function

```
void boost::lexer::basic_debug::negated(std::wostream & stream_)
```

AST · строки 250–253

```
252 Операция — stream_ << L"^"
```

<a id="sym-1751770"></a>

## boost::lexer::basic_debug::close_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 255 · function

```
void boost::lexer::basic_debug::close_bracket(std::ostream & stream_)
```

AST · строки 255–258

```
257 Операция — stream_ << "] -> "
```

<a id="sym-1751771"></a>

## boost::lexer::basic_debug::close_bracket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 260 · function

```
void boost::lexer::basic_debug::close_bracket(std::wostream & stream_)
```

AST · строки 260–263

```
262 Операция — stream_ << L"] -> "
```

<a id="sym-1751772"></a>

## boost::lexer::basic_debug::dfa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 265 · function

```
void boost::lexer::basic_debug::dfa(std::ostream & stream_)
```

AST · строки 265–268

```
267 Операция — stream_ << ", dfa = "
```

<a id="sym-1751773"></a>

## boost::lexer::basic_debug::dfa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/debug.hpp, строка 270 · function

```
void boost::lexer::basic_debug::dfa(std::wostream & stream_)
```

AST · строки 270–273

```
272 Операция — stream_ << L", dfa = "
```

<a id="sym-1751774"></a>

## boost::lexer::basic_file_input::iterator::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 38 · function

```
boost::lexer::basic_file_input::iterator::data::data()
```

AST · строки 38–43

```
38 Инициализирует — : id (0), unique_id (npos), state (npos)
42 Пустое тело функции.
```

<a id="sym-1751775"></a>

## boost::lexer::basic_file_input::iterator::data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 45 · function

```
bool boost::lexer::basic_file_input::iterator::data::operator ==(const data & rhs_) const
```

AST · строки 45–50

```
47 Возвращает id == rhs_.id && unique_id == rhs_.unique_id && start == rhs_.start && end == rhs_.end && state == rhs_.state
```

<a id="sym-1751776"></a>

## boost::lexer::basic_file_input::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 53 · function

```
boost::lexer::basic_file_input::iterator::iterator()
```

AST · строки 53–56

```
53 Инициализирует — : _input (0)
55 Пустое тело функции.
```

<a id="sym-1751777"></a>

## boost::lexer::basic_file_input::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 58 · function

```
bool boost::lexer::basic_file_input::iterator::operator ==(const iterator & rhs_) const
```

Результат определяет оператор == для левого операнда _data и правого операнда rhs_._data.

AST · строки 58–61

```
60 Возвращает _data == rhs_._data
```

<a id="sym-1751778"></a>

## boost::lexer::basic_file_input::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 63 · function

```
bool boost::lexer::basic_file_input::iterator::operator !=(const iterator & rhs_) const
```

AST · строки 63–66

```
65 Возвращает !(*this == rhs_)
```

<a id="sym-1751779"></a>

## boost::lexer::basic_file_input::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 68 · function

```
data & boost::lexer::basic_file_input::iterator::operator *()
```

Границы Ctags · строки 68–71

```
70 Возвращает _data
```

<a id="sym-1751780"></a>

## boost::lexer::basic_file_input::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 73 · function

```
data * boost::lexer::basic_file_input::iterator::operator ->()
```

Применяет унарный оператор & к _data и возвращает результат.

AST · строки 73–76

```
75 Возвращает &_data
```

<a id="sym-1751781"></a>

## boost::lexer::basic_file_input::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 81 · function

```
iterator & boost::lexer::basic_file_input::iterator::operator ++()
```

Границы Ctags · строки 81–85

```
83 Вызывает next_token ()
84 Возвращает *this
```

<a id="sym-1751782"></a>

## boost::lexer::basic_file_input::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 88 · function

```
iterator boost::lexer::basic_file_input::iterator::operator ++(int)
```

AST · строки 88–94

```
90 Объявляет — iterator iter_ = *this;
92 Вызывает next_token ()
93 Возвращает iter_
```

<a id="sym-1751783"></a>

## boost::lexer::basic_file_input::iterator::next_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 96 · function

```
void boost::lexer::basic_file_input::iterator::next_token()
```

AST · строки 96–123

```
98 Объявляет — const detail::internals &internals_ = _input->_state_machine->data ();
101 Записывает в _data.start значение _data.end
103 Если (internals_._dfa->size () == 1)
105   Записывает в _data.id значение _input->next (&internals_._lookup->front ()-> front (), internals_._dfa_alphabet.front (), &internals_._dfa->front ()->front (), _data.start, _data.end, _data.unique_id)
110 Иначе
112   Записывает в _data.id значение _input->next (internals_, _data.state, _data.start, _data.end, _data.unique_id)
116 Если (_data.id == 0)
118   Записывает в _data.start значение 0
119   Записывает в _data.end значение 0
121   Записывает в _data.state значение npos
```

<a id="sym-1751784"></a>

## boost::lexer::basic_file_input::basic_file_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 134 · function

```
boost::lexer::basic_file_input::basic_file_input(const basic_state_machine<CharT> * state_machine_,std::basic_ifstream<CharT> * is_,const std::streamsize buffer_size_=4096,const std::streamsize buffer_increment_=1024)
```

AST · строки 134–148

```
137 Инициализирует — : _state_machine (state_machine_), _stream (is_), _buffer_size (buffer_size_), _buffer_increment (buffer_increment_), _buffer (_buffer_size, '!')
144 Записывает в _start_buffer значение &_buffer.front ()
145 Записывает в _end_buffer значение _start_buffer + _buffer.size ()
146 Записывает в _start_token значение _end_buffer
147 Записывает в _end_token значение _end_buffer
```

<a id="sym-1751785"></a>

## boost::lexer::basic_file_input::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 150 · function

```
iterator boost::lexer::basic_file_input::begin()
```

AST · строки 150–162

```
152 Объявляет — iterator iter_;
154 Записывает в iter_._input значение this
156 Записывает в iter_._data.id значение npos
157 Записывает в iter_._data.start значение 0
158 Записывает в iter_._data.end значение 0
159 Записывает в iter_._data.state значение 0
160 Операция — ++iter_
161 Возвращает iter_
```

<a id="sym-1751786"></a>

## boost::lexer::basic_file_input::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 164 · function

```
iterator boost::lexer::basic_file_input::end()
```

AST · строки 164–172

```
166 Объявляет — iterator iter_;
168 Записывает в iter_._input значение this
169 Записывает в iter_._data.start значение 0
170 Записывает в iter_._data.end значение 0
171 Возвращает iter_
```

<a id="sym-1751787"></a>

## boost::lexer::basic_file_input::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 174 · function

```
void boost::lexer::basic_file_input::flush()
```

AST · строки 174–182

```
178 Объявляет — const CharT *temp_ = _end_buffer;
180 Записывает в _start_token значение _end_token = _end_buffer
181 Вызывает reload_buffer (temp_, true, _end_token)
```

<a id="sym-1751788"></a>

## boost::lexer::basic_file_input::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 199 · function

```
std::size_t boost::lexer::basic_file_input::next(const detail::internals & internals_,std::size_t & start_state_,const CharT * & start_,const CharT * & end_,std::size_t & unique_id_)
```

AST · строки 199–306

```
203 Записывает в _start_token значение _end_token
205 Операция — again: const std::size_t * lookup_ = &internals_._lookup[start_state_]-> front ();
208 Объявляет — std::size_t dfa_alphabet_ = internals_._dfa_alphabet[start_state_];
209 Объявляет — const std::size_t *dfa_ = &internals_._dfa[start_state_]->front ();
210 Объявляет — const std::size_t *ptr_ = dfa_ + dfa_alphabet_;
211 Объявляет — const CharT *curr_ = _start_token;
212 Объявляет — bool end_state_ = *ptr_ != 0;
213 Объявляет — std::size_t id_ = *(ptr_ + id_index);
214 Объявляет — std::size_t uid_ = *(ptr_ + unique_id_index);
215 Объявляет — const CharT *end_token_ = curr_;
217 Цикл — for (;;)
219   Если (curr_ >= _end_buffer)
221     Если (!reload_buffer (curr_, end_state_, end_token_))
224       Выходит из ближайшего цикла или switch — break;
228   Объявляет — const std::size_t BOL_state_ = ptr_[bol_index];
229   Объявляет — const std::size_t EOL_state_ = ptr_[eol_index];
231   Если (BOL_state_ && (_start_token == _start_buffer || *(_start_token - 1) == '\n'))
234     Записывает в ptr_ значение &dfa_[BOL_state_ * dfa_alphabet_]
236   Иначе
236     Если (EOL_state_ && *curr_ == '\n')
238       Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
240     Иначе
242       Объявляет — const std::size_t state_ = ptr_[lookup_[static_cast<typename Traits::index_type> (*curr_++)]];
246       Если (state_ == 0)
248         Выходит из ближайшего цикла или switch — break;
251       Записывает в ptr_ значение &dfa_[state_ * dfa_alphabet_]
254   Если (*ptr_)
256     Записывает в end_state_ значение true
257     Записывает в id_ значение *(ptr_ + id_index)
258     Записывает в uid_ значение *(ptr_ + unique_id_index)
259     Записывает в start_state_ значение *(ptr_ + state_index)
260     Записывает в end_token_ значение curr_
264 Если (_start_token >= _end_buffer)
267   Записывает в unique_id_ значение npos
268   Возвращает 0
271 Объявляет — const std::size_t EOL_state_ = ptr_[eol_index];
273 Если (EOL_state_ && curr_ == end_)
275   Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
277   Если (*ptr_)
279     Записывает в end_state_ значение true
280     Записывает в id_ значение *(ptr_ + id_index)
281     Записывает в uid_ значение *(ptr_ + unique_id_index)
282     Записывает в start_state_ значение *(ptr_ + state_index)
283     Записывает в end_token_ значение curr_
287 Если (end_state_)
290   Записывает в _end_token значение end_token_
292   Если (id_ == 0)
292     Переходит к метке — goto again;
294 Иначе
297   Записывает в _end_token значение _start_token + 1
298   Записывает в id_ значение npos
299   Записывает в uid_ значение npos
302 Записывает в start_ значение _start_token
303 Записывает в end_ значение _end_token
304 Записывает в unique_id_ значение uid_
305 Возвращает id_
```

<a id="sym-1751789"></a>

## boost::lexer::basic_file_input::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 308 · function

```
std::size_t boost::lexer::basic_file_input::next(const std::size_t * const lookup_,const std::size_t dfa_alphabet_,const std::size_t * const dfa_,const CharT * & start_,const CharT * & end_,std::size_t & unique_id_)
```

AST · строки 308–406

```
312 Записывает в _start_token значение _end_token
314 Объявляет — const std::size_t *ptr_ = dfa_ + dfa_alphabet_;
315 Объявляет — const CharT *curr_ = _start_token;
316 Объявляет — bool end_state_ = *ptr_ != 0;
317 Объявляет — std::size_t id_ = *(ptr_ + id_index);
318 Объявляет — std::size_t uid_ = *(ptr_ + unique_id_index);
319 Объявляет — const CharT *end_token_ = curr_;
321 Цикл — for (;;)
323   Если (curr_ >= _end_buffer)
325     Если (!reload_buffer (curr_, end_state_, end_token_))
328       Выходит из ближайшего цикла или switch — break;
332   Объявляет — const std::size_t BOL_state_ = ptr_[bol_index];
333   Объявляет — const std::size_t EOL_state_ = ptr_[eol_index];
335   Если (BOL_state_ && (_start_token == _start_buffer || *(_start_token - 1) == '\n'))
338     Записывает в ptr_ значение &dfa_[BOL_state_ * dfa_alphabet_]
340   Иначе
340     Если (EOL_state_ && *curr_ == '\n')
342       Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
344     Иначе
346       Объявляет — const std::size_t state_ = ptr_[lookup_[static_cast<typename Traits::index_type> (*curr_++)]];
350       Если (state_ == 0)
352         Выходит из ближайшего цикла или switch — break;
355       Записывает в ptr_ значение &dfa_[state_ * dfa_alphabet_]
358   Если (*ptr_)
360     Записывает в end_state_ значение true
361     Записывает в id_ значение *(ptr_ + id_index)
362     Записывает в uid_ значение *(ptr_ + unique_id_index)
363     Записывает в end_token_ значение curr_
367 Если (_start_token >= _end_buffer)
370   Записывает в unique_id_ значение npos
371   Возвращает 0
374 Объявляет — const std::size_t EOL_state_ = ptr_[eol_index];
376 Если (EOL_state_ && curr_ == end_)
378   Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
380   Если (*ptr_)
382     Записывает в end_state_ значение true
383     Записывает в id_ значение *(ptr_ + id_index)
384     Записывает в uid_ значение *(ptr_ + unique_id_index)
385     Записывает в end_token_ значение curr_
389 Если (end_state_)
392   Записывает в _end_token значение end_token_
394 Иначе
397   Записывает в _end_token значение _start_token + 1
398   Записывает в id_ значение npos
399   Записывает в uid_ значение npos
402 Записывает в start_ значение _start_token
403 Записывает в end_ значение _end_token
404 Записывает в unique_id_ значение uid_
405 Возвращает id_
```

<a id="sym-1751790"></a>

## boost::lexer::basic_file_input::reload_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 408 · function

```
bool boost::lexer::basic_file_input::reload_buffer(const CharT * & curr_,const bool end_state_,const CharT * & end_token_)
```

AST · строки 408–463

```
411 Объявляет — bool success_ = !_stream->eof ();
413 Если (success_)
415   Объявляет — const CharT *old_start_token_ = _start_token;
416   Объявляет — std::size_t old_size_ = _buffer.size ();
417   Объявляет — std::size_t count_ = 0;
419   Если (_start_token - 1 == _start_buffer)
422     Вызывает _buffer.resize (old_size_ + _buffer_increment, '!')
423     Записывает в _start_buffer значение &_buffer.front ()
424     Записывает в _start_token значение _start_buffer + 1
425     Вызывает _stream->read (_start_buffer + old_size_, _buffer_increment)
427     Записывает в count_ значение _stream->gcount ()
428     Записывает в _end_buffer значение _start_buffer + old_size_ + count_
430   Иначе
430     Если (_start_token < _end_buffer)
432       Объявляет — const std::size_t len_ = _end_buffer - _start_token;
434       Объявляет — using namespace std;
436       Вызывает memcpy (_start_buffer, _start_token - 1, (len_ + 1) * sizeof (CharT))
438       Вызывает _stream->read (_start_buffer + len_ + 1, static_cast<std::streamsize> (_buffer.size () - len_ - 1))
440       Записывает в count_ значение _stream->gcount ()
441       Записывает в _start_token значение _start_buffer + 1
442       Записывает в _end_buffer значение _start_buffer + len_ + 1 + count_
444     Иначе
446       Вызывает _stream->read (_start_buffer, static_cast<std::streamsize> (_buffer.size ()))
448       Записывает в count_ значение _stream->gcount ()
449       Записывает в _start_token значение _start_buffer
450       Записывает в _end_buffer значение _start_buffer + count_
453   Если (end_state_)
455     Записывает в end_token_ значение _start_token + (end_token_ - old_start_token_)
459   Записывает в curr_ значение _start_token + (curr_ - old_start_token_)
462 Возвращает success_
```

<a id="sym-1751791"></a>

## boost::lexer::basic_file_input::basic_file_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 466 · prototype

```
boost::lexer::basic_file_input::basic_file_input(const basic_file_input &)
```

Комментарий исходника

```
Disallow copying of buffer
```

<a id="sym-1751792"></a>

## boost::lexer::basic_file_input::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/file_input.hpp, строка 467 · prototype

```
const basic_file_input & boost::lexer::basic_file_input::operator =(const basic_file_input &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1751793"></a>

## boost::lexer::generate_cpp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generate_cpp.hpp, строка 23 · function

```
void boost::lexer::generate_cpp(const basic_state_machine<CharT> & state_machine_,std::ostream & os_,const bool use_pointers_=false,const bool skip_unknown_=true,const bool optimise_parameters_=true,const char * name_="next_token")
```

AST · строки 23–572

```
28 Объявляет — const detail::internals &sm_ = state_machine_.data ();
30 Если (sm_._lookup->size () == 0)
32   Выбрасывает исключение — throw runtime_error ("Cannot generate code from an empty " "state machine");
36 Объявляет — std::string upper_name_ (__DATE__);
37 Объявляет — const std::size_t lookups_ = sm_._lookup->front ()->size ();
38 Объявляет — const std::size_t dfas_ = sm_._dfa->size ();
39 Объявляет — std::string::size_type pos_ = upper_name_.find (' ');
40 Объявляет — const char *iterator_ = 0;
42 Если (use_pointers_)
44   Если (lookups_ == 256)
46     Записывает в iterator_ значение "const char *"
48   Иначе
50     Записывает в iterator_ значение "const wchar_t *"
53 Иначе
55   Записывает в iterator_ значение "Iterator &"
58 Цикл с условием — while (pos_ != std::string::npos)
60   Вызывает upper_name_.replace (pos_, 1, "_")
61   Записывает в pos_ значение upper_name_.find (' ', pos_)
64 Обновляет upper_name_ операцией += с '_'
65 Обновляет upper_name_ операцией += с __TIME__
67 Записывает в pos_ значение upper_name_.find (':')
69 Цикл с условием — while (pos_ != std::string::npos)
71   Вызывает upper_name_.erase (pos_, 1)
72   Записывает в pos_ значение upper_name_.find (':', pos_)
75 Записывает в upper_name_ значение '_' + upper_name_
76 Записывает в upper_name_ значение name_ + upper_name_
77 Вызывает std::transform (upper_name_.begin (), upper_name_.end (), upper_name_.begin (), ::toupper)
79 Операция — os_ << "#ifndef " << upper_name_ + '\n'
80 Операция — os_ << "#define " << upper_name_ + '\n'
81 Операция — os_ << "// Copyright (c) 2008-2009 Ben Hanson\n"
82 Операция — os_ << "//\n"
83 Операция — os_ << "// Distributed under the Boost Software License, " "Version 1.0. (See accompanying\n"
85 Операция — os_ << "// file licence_1_0.txt or copy at " "http://www.boost.org/LICENSE_1_0.txt)\n\n"
87 Операция — os_ << "// Auto-generated by boost::lexer\n"
88 Операция — os_ << "template<typename Iterator>\n"
89 Операция — os_ << "std::size_t " << name_ << " ("
91 Если (dfas_ > 1 || !optimise_parameters_)
93   Операция — os_ << "std::size_t &start_state_, "
96 Если (use_pointers_)
98   Операция — os_ << iterator_ << " &"
100 Иначе
102   Операция — os_ << iterator_
105 Операция — os_ << "start_token_, "
107 Если (use_pointers_)
109   Операция — os_ << iterator_ << " const "
111 Иначе
113   Операция — os_ << "const " << iterator_
116 Операция — os_ << "end_, \n"
117 Операция — os_ << "    std::size_t &unique_id_"
119 Если (sm_._seen_BOL_assertion || !optimise_parameters_)
121   Операция — os_ << ", bool &beg_of_line_"
124 Операция — os_ << ")\n"
125 Операция — os_ << "{\n"
126 Операция — os_ << "    enum {end_state_index, id_index, unique_id_index, state_index, bol_index,\n"
127 Операция — os_ << "        eol_index, dead_state_index, dfa_offset};\n"
128 Операция — os_ << "    static const std::size_t npos = static_cast" "<std::size_t>(~0);\n"
131 Если (dfas_ > 1)
133   Объявляет — std::size_t state_ = 0;
135   Цикл — for (; state_ < dfas_; ++state_)
137     Объявляет — std::size_t i_ = 0;
138     Объявляет — std::size_t j_ = 1;
139     Объявляет — std::size_t count_ = lookups_ / 8;
140     Объявляет — const std::size_t *lookup_ = &sm_._lookup[state_]->front ();
141     Объявляет — const std::size_t *dfa_ = &sm_._dfa[state_]->front ();
143     Операция — os_ << "    static const std::size_t lookup" << state_ << "_[" << lookups_ << "] = {"
146     Цикл — for (; i_ < count_; ++i_)
148       Объявляет — const std::size_t index_ = i_ * 8;
150       Операция — os_ << lookup_[index_]
152       Цикл — for (; j_ < 8; ++j_)
154         Операция — os_ << ", " << lookup_[index_ + j_]
157       Если (i_ < count_ - 1)
159         Операция — os_ << "," << std::endl << "        "
162       Записывает в j_ значение 1
165     Операция — os_ << "};\n"
166     Записывает в count_ значение sm_._dfa[state_]->size ()
167     Операция — os_ << "    static const std::size_t dfa" << state_ << "_[" << count_ << "] = {"
169     Обновляет count_ операцией /= с 8
171     Цикл — for (i_ = 0; i_ < count_; ++i_)
173       Объявляет — const std::size_t index_ = i_ * 8;
175       Операция — os_ << dfa_[index_]
177       Цикл — for (j_ = 1; j_ < 8; ++j_)
179         Операция — os_ << ", " << dfa_[index_ + j_]
182       Если (i_ < count_ - 1)
184         Операция — os_ << "," << std::endl << "        "
188     Объявляет — const std::size_t mod_ = sm_._dfa[state_]->size () % 8;
190     Если (mod_)
192       Объявляет — const std::size_t index_ = count_ * 8;
194       Если (count_)
196         Операция — os_ << ",\n        "
199       Операция — os_ << dfa_[index_]
201       Цикл — for (j_ = 1; j_ < mod_; ++j_)
203         Операция — os_ << ", " << dfa_[index_ + j_]
207     Операция — os_ << "};\n"
210   Объявляет — std::size_t count_ = sm_._dfa_alphabet.size ();
211   Объявляет — std::size_t i_ = 1;
213   Операция — os_ << "    static const std::size_t *lookup_arr_[" << count_ << "] = {"
215   Операция — os_ << "lookup0_"
217   Цикл — for (i_ = 1; i_ < count_; ++i_)
219     Операция — os_ << ", " << "lookup" << i_ << "_"
222   Операция — os_ << "};\n"
223   Операция — os_ << "    static const std::size_t dfa_alphabet_arr_[" << count_ << "] = {"
225   Операция — os_ << sm_._dfa_alphabet.front ()
227   Цикл — for (i_ = 1; i_ < count_; ++i_)
229     Операция — os_ << ", " << sm_._dfa_alphabet[i_]
232   Операция — os_ << "};\n"
233   Операция — os_ << "    static const std::size_t *dfa_arr_[" << count_ << "] = {"
235   Операция — os_ << "dfa0_"
237   Цикл — for (i_ = 1; i_ < count_; ++i_)
239     Операция — os_ << ", " << "dfa" << i_ << "_"
242   Операция — os_ << "};\n"
244 Иначе
246   Объявляет — const std::size_t *lookup_ = &sm_._lookup->front ()->front ();
247   Объявляет — const std::size_t *dfa_ = &sm_._dfa->front ()->front ();
248   Объявляет — std::size_t i_ = 0;
249   Объявляет — std::size_t j_ = 1;
250   Объявляет — std::size_t count_ = lookups_ / 8;
252   Операция — os_ << "    static const std::size_t lookup_["
253   Операция — os_ << sm_._lookup->front ()->size () << "] = {"
255   Цикл — for (; i_ < count_; ++i_)
257     Объявляет — const std::size_t index_ = i_ * 8;
259     Операция — os_ << lookup_[index_]
261     Цикл — for (; j_ < 8; ++j_)
263       Операция — os_ << ", " << lookup_[index_ + j_]
266     Если (i_ < count_ - 1)
268       Операция — os_ << "," << std::endl << "        "
271     Записывает в j_ значение 1
274   Операция — os_ << "};\n"
275   Операция — os_ << "    static const std::size_t dfa_alphabet_ = " << sm_._dfa_alphabet.front () << ";\n"
277   Операция — os_ << "    static const std::size_t dfa_[" << sm_._dfa->front ()->size () << "] = {"
279   Записывает в count_ значение sm_._dfa->front ()->size () / 8
281   Цикл — for (i_ = 0; i_ < count_; ++i_)
283     Объявляет — const std::size_t index_ = i_ * 8;
285     Операция — os_ << dfa_[index_]
287     Цикл — for (j_ = 1; j_ < 8; ++j_)
289       Операция — os_ << ", " << dfa_[index_ + j_]
292     Если (i_ < count_ - 1)
294       Операция — os_ << "," << std::endl << "        "
298   Объявляет — const std::size_t mod_ = sm_._dfa->front ()->size () % 8;
300   Если (mod_)
302     Объявляет — const std::size_t index_ = count_ * 8;
304     Если (count_)
306       Операция — os_ << ",\n        "
309     Операция — os_ << dfa_[index_]
311     Цикл — for (j_ = 1; j_ < mod_; ++j_)
313       Операция — os_ << ", " << dfa_[index_ + j_]
317   Операция — os_ << "};\n"
320 Операция — os_ << "\n    if (start_token_ == end_)\n"
321 Операция — os_ << "    {\n"
322 Операция — os_ << "        unique_id_ = npos;\n"
323 Операция — os_ << "        return 0;\n"
324 Операция — os_ << "    }\n\n"
326 Если (dfas_ > 1)
328   Операция — os_ << "again:\n"
329   Операция — os_ << "    const std::size_t * lookup_ = " "lookup_arr_[start_state_];\n"
331   Операция — os_ << "    std::size_t dfa_alphabet_ = " "dfa_alphabet_arr_[start_state_];\n"
333   Операция — os_ << "    const std::size_t *dfa_ = dfa_arr_[start_state_];\n"
336 Операция — os_ << "    const std::size_t *ptr_ = dfa_ + dfa_alphabet_;\n"
337 Операция — os_ << "    Iterator curr_ = start_token_;\n"
338 Операция — os_ << "    bool end_state_ = *ptr_ != 0;\n"
339 Операция — os_ << "    std::size_t id_ = *(ptr_ + id_index);\n"
340 Операция — os_ << "    std::size_t uid_ = *(ptr_ + unique_id_index);\n"
342 Если (dfas_ > 1)
344   Операция — os_ << "    std::size_t end_start_state_ = start_state_;\n"
347 Если (sm_._seen_BOL_assertion)
349   Операция — os_ << "    bool bol_ = beg_of_line_;\n"
350   Операция — os_ << "    bool end_bol_ = bol_;\n"
353 Операция — os_ << "    Iterator end_token_ = start_token_;\n"
354 Операция — os_ << '\n'
355 Операция — os_ << "    while (curr_ != end_)\n"
356 Операция — os_ << "    {\n"
358 Если (sm_._seen_BOL_assertion)
360   Операция — os_ << "        const std::size_t BOL_state_ = ptr_[bol_index];\n"
363 Если (sm_._seen_EOL_assertion)
365   Операция — os_ << "        const std::size_t EOL_state_ = ptr_[eol_index];\n"
368 Если (sm_._seen_BOL_assertion || sm_._seen_EOL_assertion)
370   Операция — os_ << '\n'
373 Если (sm_._seen_BOL_assertion)
375   Операция — os_ << "        if (BOL_state_ && bol_)\n"
376   Операция — os_ << "        {\n"
377   Операция — os_ << "            ptr_ = &dfa_[BOL_state_ * dfa_alphabet_];\n"
378   Операция — os_ << "        }\n"
381 Если (sm_._seen_EOL_assertion)
383   Операция — os_ << "        "
385   Если (sm_._seen_BOL_assertion)
387     Операция — os_ << "else "
390   Операция — os_ << "if (EOL_state_ && *curr_ == '\\n')\n"
391   Операция — os_ << "        {\n"
392   Операция — os_ << "            ptr_ = &dfa_[EOL_state_ * dfa_alphabet_];\n"
393   Операция — os_ << "        }\n"
396 Объявляет — std::string tab_ (sm_._seen_BOL_assertion || sm_._seen_EOL_assertion ? "    " : "");
398 Если (sm_._seen_BOL_assertion || sm_._seen_EOL_assertion)
400   Операция — os_ << "        else\n"
401   Операция — os_ << "        {\n"
404 Если (sm_._seen_BOL_assertion)
406   Операция — os_ << "            "
408   Если (lookups_ == 256)
410     Операция — os_ << "char"
412   Иначе
414     Операция — os_ << "wchar_t"
417   Операция — os_ << " prev_char_ = *curr_++;\n\n"
418   Операция — os_ << "            bol_ = prev_char_ == '\\n';\n\n"
421 Операция — os_ << tab_
422 Операция — os_ << "        const std::size_t state_ =\n"
423 Операция — os_ << tab_
424 Операция — os_ << "            ptr_[lookup_["
426 Если (lookups_ == 256)
428   Операция — os_ << "static_cast<unsigned char>("
431 Если (sm_._seen_BOL_assertion)
433   Операция — os_ << "prev_char"
435 Иначе
437   Операция — os_ << "*curr_++"
441 Если (lookups_ == 256)
443   Операция — os_ << ')'
446 Операция — os_ << "]];\n\n"
448 Операция — os_ << tab_
449 Операция — os_ << "        if (state_ == 0) break;\n\n"
450 Операция — os_ << tab_
451 Операция — os_ << "        ptr_ = &dfa_[state_ * dfa_alphabet_];\n"
453 Если (sm_._seen_BOL_assertion || sm_._seen_EOL_assertion)
455   Операция — os_ << "        }\n"
458 Операция — os_ << '\n'
459 Операция — os_ << "        if (*ptr_)\n"
460 Операция — os_ << "        {\n"
461 Операция — os_ << "            end_state_ = true;\n"
462 Операция — os_ << "            id_ = *(ptr_ + id_index);\n"
463 Операция — os_ << "            uid_ = *(ptr_ + unique_id_index);\n"
465 Если (dfas_ > 1)
467   Операция — os_ << "            end_start_state_ = *(ptr_ + state_index);\n"
470 Если (sm_._seen_BOL_assertion)
472   Операция — os_ << "            end_bol_ = bol_;\n"
475 Операция — os_ << "            end_token_ = curr_;\n"
476 Операция — os_ << "        }\n"
477 Операция — os_ << "    }\n"
478 Операция — os_ << '\n'
480 Если (sm_._seen_EOL_assertion)
482   Операция — os_ << "    const std::size_t EOL_state_ = ptr_[eol_index];\n"
483   Операция — os_ << '\n'
484   Операция — os_ << "    if (EOL_state_ && curr_ == end_)\n"
485   Операция — os_ << "    {\n"
486   Операция — os_ << "        ptr_ = &dfa_[EOL_state_ * dfa_alphabet_];\n"
487   Операция — os_ << '\n'
488   Операция — os_ << "        if (*ptr_)\n"
489   Операция — os_ << "        {\n"
490   Операция — os_ << "            end_state_ = true;\n"
491   Операция — os_ << "            id_ = *(ptr_ + id_index);\n"
492   Операция — os_ << "            uid_ = *(ptr_ + unique_id_index);\n"
494   Если (dfas_ > 1)
496     Операция — os_ << "            end_start_state_ = *(ptr_ + state_index);\n"
499   Если (sm_._seen_BOL_assertion)
501     Операция — os_ << "            end_bol_ = bol_;\n"
504   Операция — os_ << "            end_token_ = curr_;\n"
505   Операция — os_ << "        }\n"
506   Операция — os_ << "    }\n"
507   Операция — os_ << '\n'
510 Операция — os_ << "    if (end_state_)\n"
511 Операция — os_ << "    {\n"
512 Операция — os_ << "        // return longest match\n"
514 Если (dfas_ > 1)
516   Операция — os_ << "        start_state_ = end_start_state_;\n"
519 Если (sm_._seen_BOL_assertion && dfas_ < 2)
521   Операция — os_ << "        beg_of_line_ = end_bol_;\n"
524 Операция — os_ << "        start_token_ = end_token_;\n"
526 Если (dfas_ > 1)
528   Операция — os_ << '\n'
529   Операция — os_ << "        if (id_ == 0)\n"
530   Операция — os_ << "        {\n"
532   Если (sm_._seen_BOL_assertion)
534     Операция — os_ << "            bol_ = end_bol_;\n"
537   Операция — os_ << "            goto again;\n"
538   Операция — os_ << "        }\n"
540   Если (sm_._seen_BOL_assertion)
542     Операция — os_ << "        else\n"
543     Операция — os_ << "        {\n"
544     Операция — os_ << "            beg_of_line_ = end_bol_;\n"
545     Операция — os_ << "        }\n"
549 Операция — os_ << "    }\n"
550 Операция — os_ << "    else\n"
551 Операция — os_ << "    {\n"
553 Если (sm_._seen_BOL_assertion)
555   Операция — os_ << "        beg_of_line_ = *start_token_ == '\\n';\n"
558 Если (skip_unknown_)
560   Операция — os_ << "        // No match causes char to be skipped\n"
561   Операция — os_ << "        ++start_token_;\n"
564 Операция — os_ << "        id_ = npos;\n"
565 Операция — os_ << "        uid_ = npos;\n"
566 Операция — os_ << "    }\n"
567 Операция — os_ << '\n'
568 Операция — os_ << "    unique_id_ = uid_;\n"
569 Операция — os_ << "    return id_;\n"
570 Операция — os_ << "}\n"
571 Операция — os_ << "\n#endif\n"
```

<a id="sym-1751794"></a>

## boost::lexer::need_label0_0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generate_re2c.hpp, строка 24 · function

```
bool boost::lexer::need_label0_0(boost::lexer::basic_state_machine<Char> const & sm_)
```

AST · строки 24–50

```
26 Операция — typedef typename boost::lexer::basic_state_machine<Char>::iterator iterator_type;
28 Объявляет — iterator_type iter_ = sm_.begin();
29 Объявляет — std::size_t states_ = iter_->states;
31 Цикл — for (std::size_t state_ = 0; state_ < states_; ++state_)
33   Если (0 == iter_->bol_index || 0 == iter_->eol_index)
35     Возвращает true
38   Объявляет — std::size_t const transitions_ = iter_->transitions;
39   Цикл — for (std::size_t t_ = 0; t_ < transitions_; ++t_)
41     Если (0 == iter_->goto_state)
43       Возвращает true
45     Операция — ++iter_
47   Если (transitions_ == 0)
47     Операция — ++iter_
49 Возвращает false
```

<a id="sym-1751795"></a>

## boost::lexer::generate_re2c

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generate_re2c.hpp, строка 53 · function

```
void boost::lexer::generate_re2c(const basic_state_machine<CharT> & state_machine_,std::ostream & os_,const bool use_pointers_=false,const bool skip_unknown_=true,const bool optimise_parameters_=true,const char * name_="next_token")
```

AST · строки 53–437

```
58 Операция — typedef typename boost::lexer::basic_string_token<CharT> string_token;
59 Объявляет — const detail::internals &sm_ = state_machine_.data ();
61 Если (sm_._lookup->size () == 0)
63   Выбрасывает исключение — throw runtime_error ("Cannot generate code from an empty " "state machine");
67 Объявляет — std::string upper_name_ (__DATE__);
68 Объявляет — const std::size_t lookups_ = sm_._lookup->front ()->size ();
69 Объявляет — typename boost::lexer::basic_state_machine<CharT>::iterator iter_ = state_machine_.begin();
71 Объявляет — typename boost::lexer::basic_state_machine<CharT>::iterator end_ = state_machine_.end();
73 Объявляет — const std::size_t dfas_ = sm_._dfa->size ();
74 Объявляет — std::string::size_type pos_ = upper_name_.find (' ');
75 Объявляет — const char *iterator_ = 0;
77 Если (use_pointers_)
79   Если (lookups_ == 256)
81     Записывает в iterator_ значение "const char *"
83   Иначе
85     Записывает в iterator_ значение "const wchar_t *"
88 Иначе
90   Записывает в iterator_ значение "Iterator &"
93 Цикл с условием — while (pos_ != std::string::npos)
95   Вызывает upper_name_.replace (pos_, 1, "_")
96   Записывает в pos_ значение upper_name_.find (' ', pos_)
99 Обновляет upper_name_ операцией += с '_'
100 Обновляет upper_name_ операцией += с __TIME__
102 Записывает в pos_ значение upper_name_.find (':')
104 Цикл с условием — while (pos_ != std::string::npos)
106   Вызывает upper_name_.erase (pos_, 1)
107   Записывает в pos_ значение upper_name_.find (':', pos_)
110 Записывает в upper_name_ значение '_' + upper_name_
111 Записывает в upper_name_ значение name_ + upper_name_
112 Вызывает std::transform (upper_name_.begin (), upper_name_.end (), upper_name_.begin (), ::toupper)
114 Операция — os_ << "#ifndef " << upper_name_ + '\n'
115 Операция — os_ << "#define " << upper_name_ + '\n'
116 Операция — os_ << "// Copyright (c) 2008-2009 Ben Hanson\n"
117 Операция — os_ << "//\n"
118 Операция — os_ << "// Distributed under the Boost Software License, " "Version 1.0. (See accompanying\n"
120 Операция — os_ << "// file licence_1_0.txt or copy at " "http://www.boost.org/LICENSE_1_0.txt)\n\n"
122 Операция — os_ << "// Auto-generated by boost::lexer\n"
123 Операция — os_ << "template<typename Iterator>\n"
124 Операция — os_ << "std::size_t " << name_ << " ("
126 Если (dfas_ > 1 || !optimise_parameters_)
128   Операция — os_ << "std::size_t &start_state_, "
131 Если (use_pointers_)
133   Операция — os_ << iterator_ << " &"
135 Иначе
137   Операция — os_ << iterator_
140 Операция — os_ << "start_token_, "
142 Если (use_pointers_)
144   Операция — os_ << iterator_ << " const "
146 Иначе
148   Операция — os_ << "const " << iterator_
151 Операция — os_ << "end_, \n"
152 Операция — os_ << "    std::size_t &unique_id_"
154 Если (sm_._seen_BOL_assertion || !optimise_parameters_)
156   Операция — os_ << ", bool &beg_of_line_"
159 Операция — os_ << ")\n"
160 Операция — os_ << "{\n"
161 Операция — os_ << "    static const std::size_t npos = static_cast" "<std::size_t>(~0);\n"
163 Операция — os_ << "\n    if (start_token_ == end_)\n"
164 Операция — os_ << "    {\n"
165 Операция — os_ << "        unique_id_ = npos;\n"
166 Операция — os_ << "        return 0;\n"
167 Операция — os_ << "    }\n\n"
169 Если (dfas_ > 1)
171   Операция — os_ << "again:\n"
174 Операция — os_ << "    Iterator curr_ = start_token_;\n"
175 Операция — os_ << "    bool end_state_ = false;\n"
176 Операция — os_ << "    std::size_t id_ = npos;\n"
177 Операция — os_ << "    std::size_t uid_ = npos;\n"
179 Если (dfas_ > 1)
181   Операция — os_ << "    std::size_t end_start_state_ = start_state_;\n"
184 Если (sm_._seen_BOL_assertion)
186   Операция — os_ << "    bool bol_ = beg_of_line_;\n"
187   Операция — os_ << "    bool end_bol_ = bol_;\n"
190 Операция — os_ << "    Iterator end_token_ = start_token_;\n"
191 Операция — os_ << '\n'
193 Если (dfas_ > 1)
195   Операция — os_ << "    switch (start_state_)\n"
196   Операция — os_ << "    {\n"
198   Цикл — for (std::size_t i_ = 0; i_ < dfas_; ++i_)
200     Операция — os_ << "    case " << i_ << ":\n"
201     Операция — os_ << "        goto " << i_ << "_0;\n"
202     Операция — os_ << "        // Not needed, but to prevent warnings\n"
203     Операция — os_ << "        break;\n"
206   Операция — os_ << "    default:\n"
207   Операция — os_ << "        throw std::runtime_error (\"Invalid start state!\")\n"
208   Операция — os_ << "        break;\n"
209   Операция — os_ << "    }\n\n"
212 Операция — os_ << "    "
214 Если (lookups_ == 256)
216   Операция — os_ << "char"
218 Иначе
220   Операция — os_ << "wchar_t"
223 Операция — os_ << " ch_ = 0;\n\n"
225 Объявляет — bool need_state0_0_label = need_label0_0(state_machine_);
227 Цикл — for (std::size_t dfa_ = 0; dfa_ < dfas_; ++dfa_)
229   Объявляет — const std::size_t states_ = iter_->states;
231   Цикл — for (std::size_t state_ = 0; state_ < states_; ++state_)
233     Объявляет — const std::size_t transitions_ = iter_->transitions;
234     Объявляет — std::size_t t_ = 0;
236     Если (dfas_ > 1 || dfa_ != 0 || state_ != 0 || need_state0_0_label)
238       Операция — os_ << "state" << dfa_ << '_' << state_ << ":\n"
241     Если (iter_->end_state)
243       Операция — os_ << "    end_state_ = true;\n"
244       Операция — os_ << "    id_ = " << iter_->id << ";\n"
245       Операция — os_ << "    uid_ = " << iter_->unique_id << ";\n"
246       Операция — os_ << "    end_token_ = curr_;\n"
248       Если (dfas_ > 1)
250         Операция — os_ << "    end_start_state_ = " << iter_->goto_dfa << ";\n"
254       Если (sm_._seen_BOL_assertion)
256         Операция — os_ << "    end_bol_ = bol_;\n"
259       Если (transitions_)
259         Операция — os_ << '\n'
262     Если (t_ < transitions_ || iter_->bol_index != boost::lexer::npos || iter_->eol_index != boost::lexer::npos)
265       Операция — os_ << "    if (curr_ == end_) goto end;\n\n"
266       Операция — os_ << "    ch_ = *curr_;\n"
268       Если (iter_->bol_index != boost::lexer::npos)
270         Операция — os_ << "\n    if (bol_) goto state" << dfa_ << '_' << iter_->bol_index << ";\n\n"
274       Если (iter_->eol_index != boost::lexer::npos)
276         Операция — os_ << "\n    if (ch_ == '\n') goto state" << dfa_ << '_' << iter_->eol_index << ";\n\n"
280       Операция — os_ << "    ++curr_;\n"
283     Цикл — for (; t_ < transitions_; ++t_)
285       Объявляет — const char *ptr_ = iter_->token._charset.c_str();
286       Объявляет — const char *end_ = ptr_ + iter_->token._charset.size();
287       Объявляет — char start_char_ = 0;
288       Объявляет — char curr_char_ = 0;
289       Объявляет — bool range_ = false;
290       Объявляет — bool first_char_ = true;
292       Операция — os_ << "\n    if ("
294       Цикл с условием — while (ptr_ != end_)
296         Записывает в curr_char_ значение *ptr_++
298         Если (*ptr_ == curr_char_ + 1)
300           Если (!range_)
302             Записывает в start_char_ значение curr_char_
305           Записывает в range_ значение true
307         Иначе
309           Если (!first_char_)
311             Если (iter_->token._negated)
313               Операция — os_ << " && "
315             Иначе
317               Операция — os_ << " || "
321           Записывает в first_char_ значение false
323           Если (range_)
325             Объявляет — typename string_token::string temp_;
327             Если (iter_->token._negated)
329               Операция — os_ << "!"
332             Вызывает string_token::escape_char (start_char_, temp_)
333             Операция — os_ << "(ch_ >= '" << temp_
334             Вызывает temp_.clear ()
335             Вызывает string_token::escape_char (curr_char_, temp_)
336             Операция — os_ << "' && ch_ <= '" << temp_ << "')"
337             Записывает в range_ значение false
339           Иначе
341             Объявляет — typename string_token::string temp_;
343             Операция — os_ << "ch_ "
345             Если (iter_->token._negated)
347               Операция — os_ << "!="
349             Иначе
351               Операция — os_ << "=="
354             Вызывает string_token::escape_char (curr_char_, temp_)
355             Операция — os_ << " '" << temp_ << "'"
360       Операция — os_ << ") goto state" << dfa_ << '_' << iter_->goto_state << ";\n\n"
362       Операция — ++iter_
365     Если (!(dfa_ == dfas_ - 1 && state_ == states_ - 1))
367       Операция — os_ << "    goto end;\n"
370     Если (transitions_ == 0)
370       Операция — ++iter_
374 Операция — os_ << "end:\n"
375 Операция — os_ << "    if (end_state_)\n"
376 Операция — os_ << "    {\n"
377 Операция — os_ << "        // return longest match\n"
379 Если (dfas_ > 1)
381   Операция — os_ << "        start_state_ = end_start_state_;\n"
384 Если (sm_._seen_BOL_assertion && dfas_ < 2)
386   Операция — os_ << "        beg_of_line_ = end_bol_;\n"
389 Операция — os_ << "        start_token_ = end_token_;\n"
391 Если (dfas_ > 1)
393   Операция — os_ << '\n'
394   Операция — os_ << "        if (id_ == 0)\n"
395   Операция — os_ << "        {\n"
397   Если (sm_._seen_BOL_assertion)
399     Операция — os_ << "            bol_ = end_bol_;\n"
402   Операция — os_ << "            goto again;\n"
403   Операция — os_ << "        }\n"
405   Если (sm_._seen_BOL_assertion)
407     Операция — os_ << "        else\n"
408     Операция — os_ << "        {\n"
409     Операция — os_ << "            beg_of_line_ = end_bol_;\n"
410     Операция — os_ << "        }\n"
414 Операция — os_ << "    }\n"
415 Операция — os_ << "    else\n"
416 Операция — os_ << "    {\n"
418 Если (sm_._seen_BOL_assertion)
420   Операция — os_ << "        beg_of_line_ = *start_token_ == '\\n';\n"
423 Если (skip_unknown_)
425   Операция — os_ << "        // No match causes char to be skipped\n"
426   Операция — os_ << "        ++start_token_;\n"
429 Операция — os_ << "        id_ = npos;\n"
430 Операция — os_ << "        uid_ = npos;\n"
431 Операция — os_ << "    }\n"
432 Операция — os_ << '\n'
433 Операция — os_ << "    unique_id_ = uid_;\n"
434 Операция — os_ << "    return id_;\n"
435 Операция — os_ << "}\n"
436 Операция — os_ << "\n#endif\n"
```

<a id="sym-1751796"></a>

## boost::lexer::basic_generator::build

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 34 · function

```
void boost::lexer::basic_generator::build(const rules & rules_,basic_state_machine<CharT> & state_machine_)
```

AST · строки 34–91

```
37 Объявляет — std::size_t index_ = 0;
38 Объявляет — std::size_t size_ = rules_.statemap ().size ();
39 Объявляет — node_ptr_vector node_ptr_vector_;
40 Объявляет — detail::internals &internals_ = const_cast<detail::internals &> (state_machine_.data ());
42 Объявляет — bool seen_BOL_assertion_ = false;
43 Объявляет — bool seen_EOL_assertion_ = false;
45 Вызывает state_machine_.clear ()
47 Цикл — for (; index_ < size_; ++index_)
49   Вызывает internals_._lookup->push_back (static_cast<size_t_vector *>(0))
50   Записывает в internals_._lookup->back () значение new size_t_vector
51   Вызывает internals_._dfa_alphabet.push_back (0)
52   Вызывает internals_._dfa->push_back (static_cast<size_t_vector *>(0))
53   Записывает в internals_._dfa->back () значение new size_t_vector
56 Цикл — for (index_ = 0, size_ = internals_._lookup->size (); index_ < size_; ++index_)
59   Вызывает internals_._lookup[index_]->resize (sizeof (CharT) == 1 ? num_chars : num_wchar_ts, dead_state_index)
62   Если (!rules_.regexes ()[index_].empty ())
65     Объявляет — index_set_vector set_mapping_;
67     Объявляет — detail::node *root_ = build_tree (rules_, index_, node_ptr_vector_, internals_, set_mapping_);
70     Вызывает build_dfa (root_, set_mapping_, internals_._dfa_alphabet[index_], *internals_._dfa[index_])
74     Если (internals_._seen_BOL_assertion)
76       Записывает в seen_BOL_assertion_ значение true
79     Если (internals_._seen_EOL_assertion)
81       Записывает в seen_EOL_assertion_ значение true
84     Записывает в internals_._seen_BOL_assertion значение false
85     Записывает в internals_._seen_EOL_assertion значение false
89 Записывает в internals_._seen_BOL_assertion значение seen_BOL_assertion_
90 Записывает в internals_._seen_EOL_assertion значение seen_EOL_assertion_
```

<a id="sym-1751797"></a>

## boost::lexer::basic_generator::minimise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 93 · function

```
void boost::lexer::basic_generator::minimise(basic_state_machine<CharT> & state_machine_)
```

AST · строки 93–115

```
95 Объявляет — detail::internals &internals_ = const_cast<detail::internals &> (state_machine_.data ());
97 Объявляет — const std::size_t machines_ = internals_._dfa->size ();
99 Цикл — for (std::size_t i_ = 0; i_ < machines_; ++i_)
101   Объявляет — const std::size_t dfa_alphabet_ = internals_._dfa_alphabet[i_];
102   Объявляет — size_t_vector *dfa_ = internals_._dfa[i_];
104   Если (dfa_alphabet_ != 0)
106     Объявляет — std::size_t size_ = 0;
108     Тело цикла — do
110       Записывает в size_ значение dfa_->size ()
111       Вызывает minimise_dfa (dfa_alphabet_, *dfa_, size_)
108     Условие продолжения — (dfa_->size () != size_)
```

<a id="sym-1751798"></a>

## boost::lexer::basic_generator::build_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 141 · function

```
detail::node * boost::lexer::basic_generator::build_tree(const rules & rules_,const std::size_t state_,node_ptr_vector & node_ptr_vector_,detail::internals & internals_,index_set_vector & set_mapping_)
```

AST · строки 141–271

```
145 Объявляет — size_t_vector *lookup_ = internals_._lookup[state_];
146 Объявляет — const typename rules::string_deque_deque &regexes_ = rules_.regexes ();
148 Объявляет — const typename rules::id_vector_deque &ids_ = rules_.ids ();
149 Объявляет — const typename rules::id_vector_deque &unique_ids_ = rules_.unique_ids ();
151 Объявляет — const typename rules::id_vector_deque &states_ = rules_.states ();
152 Объявляет — typename rules::string_deque::const_iterator regex_iter_ = regexes_[state_].begin ();
154 Объявляет — typename rules::string_deque::const_iterator regex_iter_end_ = regexes_[state_].end ();
156 Объявляет — typename rules::id_vector::const_iterator ids_iter_ = ids_[state_].begin ();
158 Объявляет — typename rules::id_vector::const_iterator unique_ids_iter_ = unique_ids_[state_].begin ();
160 Объявляет — typename rules::id_vector::const_iterator states_iter_ = states_[state_].begin ();
162 Объявляет — const typename rules::string &regex_ = *regex_iter_;
164 Объявляет — token_map token_map_;
165 Объявляет — const typename rules::string_pair_deque &macrodeque_ = rules_.macrodeque ();
167 Объявляет — typename parser::macro_map macromap_;
168 Объявляет — typename detail::node::node_vector tree_vector_;
170 Вызывает build_macros (token_map_, macrodeque_, macromap_, rules_.flags (), rules_.locale (), node_ptr_vector_, internals_._seen_BOL_assertion, internals_._seen_EOL_assertion)
174 Объявляет — detail::node *root_ = parser::parse (regex_.c_str (), regex_.c_str () + regex_.size (), *ids_iter_, *unique_ids_iter_, *states_iter_, rules_.flags (), rules_.locale (), node_ptr_vector_, macromap_, token_map_, internals_._seen_BOL_assertion, internals_._seen_EOL_assertion);
180 Операция — ++regex_iter_
181 Операция — ++ids_iter_
182 Операция — ++unique_ids_iter_
183 Операция — ++states_iter_
184 Вызывает tree_vector_.push_back (root_)
187 Цикл с условием — while (regex_iter_ != regex_iter_end_)
190   Объявляет — const typename rules::string &regex2_ = *regex_iter_;
192   Записывает в root_ значение parser::parse (regex2_.c_str (), regex2_.c_str () + regex2_.size (), *ids_iter_, *unique_ids_iter_, *states_iter_, rules_.flags (), rules_.locale (), node_ptr_vector_, macromap_, token_map_, internals_._seen_BOL_assertion, internals_._seen_EOL_assertion)
198   Вызывает tree_vector_.push_back (root_)
199   Операция — ++regex_iter_
200   Операция — ++ids_iter_
201   Операция — ++unique_ids_iter_
202   Операция — ++states_iter_
205 Если (internals_._seen_BOL_assertion)
208   Объявляет — typename detail::node::node_vector::iterator iter_ = tree_vector_.begin ();
210   Объявляет — typename detail::node::node_vector::iterator end_ = tree_vector_.end ();
213   Цикл — for (; iter_ != end_; ++iter_)
215     Вызывает fixup_bol (*iter_, node_ptr_vector_)
221 Объявляет — typename detail::node::node_vector::iterator iter_ = tree_vector_.begin ();
223 Объявляет — typename detail::node::node_vector::iterator end_ = tree_vector_.end ();
226 Если (iter_ != end_)
228   Записывает в root_ значение *iter_
229   Операция — ++iter_
232 Цикл — for (; iter_ != end_; ++iter_)
234   Вызывает node_ptr_vector_->push_back (static_cast<detail::selection_node *>(0))
235   Записывает в node_ptr_vector_->back () значение new detail::selection_node (root_, *iter_)
237   Записывает в root_ значение node_ptr_vector_->back ()
242 Объявляет — charset_list token_list_;
244 Вызывает set_mapping_.resize (token_map_.size ())
245 Вызывает partition_tokens (token_map_, token_list_)
247 Объявляет — typename charset_list::list::const_iterator iter_ = token_list_->begin ();
249 Объявляет — typename charset_list::list::const_iterator end_ = token_list_->end ();
251 Объявляет — std::size_t index_ = 0;
253 Цикл — for (; iter_ != end_; ++iter_, ++index_)
255   Объявляет — const charset *cs_ = *iter_;
256   Объявляет — typename charset::index_set::const_iterator set_iter_ = cs_->_index_set.begin ();
258   Объявляет — typename charset::index_set::const_iterator set_end_ = cs_->_index_set.end ();
261   Вызывает fill_lookup (cs_->_token, lookup_, index_)
263   Цикл — for (; set_iter_ != set_end_; ++set_iter_)
265     Вызывает set_mapping_[*set_iter_].insert (index_)
269 Записывает в internals_._dfa_alphabet[state_] значение token_list_->size () + dfa_offset
270 Возвращает root_
```

<a id="sym-1751799"></a>

## boost::lexer::basic_generator::build_macros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 273 · function

```
void boost::lexer::basic_generator::build_macros(token_map & token_map_,const macro_deque & macrodeque_,typename parser::macro_map & macromap_,const regex_flags flags_,const std::locale & locale_,node_ptr_vector & node_ptr_vector_,bool & seen_BOL_assertion_,bool & seen_EOL_assertion_)
```

AST · строки 273–295

```
279 Цикл — for (typename macro_deque::const_iterator iter_ = macrodeque_.begin (), end_ = macrodeque_.end (); iter_ != end_; ++iter_)
283   Объявляет — const typename rules::string &name_ = iter_->first;
284   Объявляет — const typename rules::string &regex_ = iter_->second;
285   Объявляет — detail::node *node_ = parser::parse (regex_.c_str (), regex_.c_str () + regex_.size (), 0, 0, 0, flags_, locale_, node_ptr_vector_, macromap_, token_map_, seen_BOL_assertion_, seen_EOL_assertion_);
289   Объявляет — macro_iter_pair map_iter_ = macromap_. insert (macro_pair (name_, static_cast<const detail::node *> (0)));
293   Записывает в map_iter_.first->second значение node_
```

<a id="sym-1751800"></a>

## boost::lexer::basic_generator::build_dfa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 297 · function

```
void boost::lexer::basic_generator::build_dfa(detail::node * root_,const index_set_vector & set_mapping_,const std::size_t dfa_alphabet_,size_t_vector & dfa_)
```

AST · строки 297–365

```
301 Объявляет — typename detail::node::node_vector *followpos_ = &root_->firstpos ();
303 Объявляет — node_set_vector seen_sets_;
304 Объявляет — node_vector_vector seen_vectors_;
305 Объявляет — size_t_vector hash_vector_;
308 Вызывает dfa_.resize (dfa_alphabet_, 0)
309 Вызывает closure (followpos_, seen_sets_, seen_vectors_, hash_vector_, dfa_alphabet_, dfa_)
312 Объявляет — std::size_t *ptr_ = 0;
314 Цикл — for (std::size_t index_ = 0; index_ < seen_vectors_->size (); ++index_)
316   Объявляет — equivset_list equiv_list_;
318   Вызывает build_equiv_list (seen_vectors_[index_], set_mapping_, equiv_list_)
320   Цикл — for (typename equivset_list::list::const_iterator iter_ = equiv_list_->begin (), end_ = equiv_list_->end (); iter_ != end_; ++iter_)
324     Объявляет — equivset *equivset_ = *iter_;
325     Объявляет — const std::size_t transition_ = closure (&equivset_->_followpos, seen_sets_, seen_vectors_, hash_vector_, dfa_alphabet_, dfa_);
329     Если (transition_ != npos)
331       Записывает в ptr_ значение &dfa_.front () + ((index_ + 1) * dfa_alphabet_)
334       Если (*ptr_ && !equivset_->_greedy)
334         Переходит к следующей итерации — continue;
336       Цикл — for (typename detail::equivset::index_vector::const_iterator equiv_iter_ = equivset_->_index_vector.begin (), equiv_end_ = equivset_->_index_vector.end (); equiv_iter_ != equiv_end_; ++equiv_iter_)
341         Объявляет — const std::size_t equiv_index_ = *equiv_iter_;
343         Если (equiv_index_ == bol_token)
345           Если (ptr_[eol_index] == 0)
347             Записывает в ptr_[bol_index] значение transition_
350         Иначе
350           Если (equiv_index_ == eol_token)
352             Если (ptr_[bol_index] == 0)
354               Записывает в ptr_[eol_index] значение transition_
357           Иначе
359             Записывает в ptr_[equiv_index_ + dfa_offset] значение transition_
```

<a id="sym-1751801"></a>

## boost::lexer::basic_generator::closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 367 · function

```
std::size_t boost::lexer::basic_generator::closure(typename detail::node::node_vector * followpos_,node_set_vector & seen_sets_,node_vector_vector & seen_vectors_,size_t_vector & hash_vector_,const std::size_t size_,size_t_vector & dfa_)
```

AST · строки 367–432

```
372 Объявляет — bool end_state_ = false;
373 Объявляет — std::size_t id_ = 0;
374 Объявляет — std::size_t unique_id_ = npos;
375 Объявляет — std::size_t state_ = 0;
376 Объявляет — std::size_t hash_ = 0;
378 Если (followpos_->empty ())
378   Возвращает npos
380 Объявляет — std::size_t index_ = 0;
381 Объявляет — boost::movelib::unique_ptr<node_set> set_ptr_ (new node_set);
382 Объявляет — boost::movelib::unique_ptr<node_vector> vector_ptr_ (new node_vector);
384 Цикл — for (typename detail::node::node_vector::const_iterator iter_ = followpos_->begin (), end_ = followpos_->end (); iter_ != end_; ++iter_)
388   Вызывает closure_ex (*iter_, end_state_, id_, unique_id_, state_, set_ptr_.get (), vector_ptr_.get (), hash_)
392 Объявляет — bool found_ = false;
393 Объявляет — typename size_t_vector::const_iterator hash_iter_ = hash_vector_.begin ();
395 Объявляет — typename size_t_vector::const_iterator hash_end_ = hash_vector_.end ();
397 Объявляет — typename node_set_vector::vector::const_iterator set_iter_ = seen_sets_->begin ();
400 Цикл — for (; hash_iter_ != hash_end_; ++hash_iter_, ++set_iter_)
402   Записывает в found_ значение *hash_iter_ == hash_ && *(*set_iter_) == *set_ptr_
403   Операция — ++index_
405   Если (found_)
405     Выходит из ближайшего цикла или switch — break;
408 Если (!found_)
410   Вызывает seen_sets_->push_back (static_cast<node_set *>(0))
411   Записывает в seen_sets_->back () значение set_ptr_.release ()
412   Вызывает seen_vectors_->push_back (static_cast<node_vector *>(0))
413   Записывает в seen_vectors_->back () значение vector_ptr_.release ()
414   Вызывает hash_vector_.push_back (hash_)
416   Записывает в index_ значение seen_sets_->size ()
418   Объявляет — const std::size_t old_size_ = dfa_.size ();
420   Вызывает dfa_.resize (old_size_ + size_, 0)
422   Если (end_state_)
424     Обновляет dfa_[old_size_] операцией |= с end_state
425     Записывает в dfa_[old_size_ + id_index] значение id_
426     Записывает в dfa_[old_size_ + unique_id_index] значение unique_id_
427     Записывает в dfa_[old_size_ + state_index] значение state_
431 Возвращает index_
```

<a id="sym-1751802"></a>

## boost::lexer::basic_generator::closure_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 434 · function

```
void boost::lexer::basic_generator::closure_ex(detail::node * node_,bool & end_state_,std::size_t & id_,std::size_t & unique_id_,std::size_t & state_,node_set * set_ptr_,node_vector * vector_ptr_,std::size_t & hash_)
```

AST · строки 434–456

```
438 Объявляет — const bool temp_end_state_ = node_->end_state ();
440 Если (temp_end_state_)
442   Если (!end_state_)
444     Записывает в end_state_ значение true
445     Записывает в id_ значение node_->id ()
446     Записывает в unique_id_ значение node_->unique_id ()
447     Записывает в state_ значение node_->lexer_state ()
451 Если (set_ptr_->insert (node_).second)
453   Вызывает vector_ptr_->push_back (node_)
454   Обновляет hash_ операцией += с reinterpret_cast<std::size_t> (node_)
```

<a id="sym-1751803"></a>

## boost::lexer::basic_generator::partition_tokens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 458 · function

```
void boost::lexer::basic_generator::partition_tokens(const token_map & map_,charset_list & lhs_)
```

AST · строки 458–526

```
461 Объявляет — charset_list rhs_;
463 Вызывает fill_rhs_list (map_, rhs_)
465 Если (!rhs_->empty ())
467   Объявляет — typename charset_list::list::iterator iter_;
468   Объявляет — typename charset_list::list::iterator end_;
469   Объявляет — charset_ptr overlap_ (new charset);
471   Вызывает lhs_->push_back (static_cast<charset *>(0))
472   Записывает в lhs_->back () значение rhs_->front ()
473   Вызывает rhs_->pop_front ()
475   Цикл с условием — while (!rhs_->empty ())
477     Объявляет — charset_ptr r_ (rhs_->front ());
479     Вызывает rhs_->pop_front ()
480     Записывает в iter_ значение lhs_->begin ()
481     Записывает в end_ значение lhs_->end ()
483     Цикл с условием — while (!r_->empty () && iter_ != end_)
485       Объявляет — typename charset_list::list::iterator l_iter_ = iter_;
487       Вызывает (*l_iter_)->intersect (*r_.get (), *overlap_.get ())
489       Если (overlap_->empty ())
491         Операция — ++iter_
493       Иначе
493         Если ((*l_iter_)->empty ())
495           Операция — delete *l_iter_
496           Записывает в *l_iter_ значение overlap_.release ()
498           Вызывает overlap_.reset (new charset)
499           Операция — ++iter_
501         Иначе
501           Если (r_->empty ())
503             Вызывает overlap_.swap (r_)
504             Вызывает overlap_.reset (new charset)
505             Выходит из ближайшего цикла или switch — break;
507           Иначе
509             Записывает в iter_ значение lhs_->insert (++iter_, static_cast<charset *>(0))
511             Записывает в *iter_ значение overlap_.release ()
513             Вызывает overlap_.reset(new charset)
514             Операция — ++iter_
515             Записывает в end_ значение lhs_->end ()
519     Если (!r_->empty ())
521       Вызывает lhs_->push_back (static_cast<charset *>(0))
522       Записывает в lhs_->back () значение r_.release ()
```

<a id="sym-1751804"></a>

## boost::lexer::basic_generator::fill_rhs_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 528 · function

```
void boost::lexer::basic_generator::fill_rhs_list(const token_map & map_,charset_list & list_)
```

AST · строки 528–541

```
531 Объявляет — typename parser::tokeniser::token_map::const_iterator iter_ = map_.begin ();
533 Объявляет — typename parser::tokeniser::token_map::const_iterator end_ = map_.end ();
536 Цикл — for (; iter_ != end_; ++iter_)
538   Вызывает list_->push_back (static_cast<charset *>(0))
539   Записывает в list_->back () значение new charset (iter_->first, iter_->second)
```

<a id="sym-1751805"></a>

## boost::lexer::basic_generator::fill_lookup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 543 · function

```
void boost::lexer::basic_generator::fill_lookup(const string_token & token_,size_t_vector * lookup_,const std::size_t index_)
```

AST · строки 543–593

```
546 Объявляет — const CharT *curr_ = token_._charset.c_str ();
547 Объявляет — const CharT *chars_end_ = curr_ + token_._charset.size ();
548 Объявляет — std::size_t *ptr_ = &lookup_->front ();
549 Объявляет — const std::size_t max_ = sizeof (CharT) == 1 ? num_chars : num_wchar_ts;
552 Если (token_._negated)
559   Объявляет — CharT curr_char_ = 0;
560   Объявляет — std::size_t i_ = 0;
562   Цикл с условием — while (curr_ < chars_end_)
564     Цикл с условием — while (*curr_ > curr_char_)
566       Записывает в ptr_[static_cast<typename Traits::index_type> (curr_char_)] значение index_ + dfa_offset
568       Операция — ++curr_char_
569       Операция — ++i_
572     Операция — ++curr_char_
573     Операция — ++curr_
574     Операция — ++i_
577   Цикл — for (; i_ < max_; ++i_)
579     Записывает в ptr_[static_cast<typename Traits::index_type>(curr_char_)] значение index_ + dfa_offset
581     Операция — ++curr_char_
584 Иначе
586   Цикл с условием — while (curr_ < chars_end_)
588     Записывает в ptr_[static_cast<typename Traits::index_type>(*curr_)] значение index_ + dfa_offset
590     Операция — ++curr_
```

<a id="sym-1751806"></a>

## boost::lexer::basic_generator::build_equiv_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 595 · function

```
void boost::lexer::basic_generator::build_equiv_list(const node_vector * vector_,const index_set_vector & set_mapping_,equivset_list & lhs_)
```

AST · строки 595–663

```
598 Объявляет — equivset_list rhs_;
600 Вызывает fill_rhs_list (vector_, set_mapping_, rhs_)
602 Если (!rhs_->empty ())
604   Объявляет — typename equivset_list::list::iterator iter_;
605   Объявляет — typename equivset_list::list::iterator end_;
606   Объявляет — equivset_ptr overlap_ (new equivset);
608   Вызывает lhs_->push_back (static_cast<equivset *>(0))
609   Записывает в lhs_->back () значение rhs_->front ()
610   Вызывает rhs_->pop_front ()
612   Цикл с условием — while (!rhs_->empty ())
614     Объявляет — equivset_ptr r_ (rhs_->front ());
616     Вызывает rhs_->pop_front ()
617     Записывает в iter_ значение lhs_->begin ()
618     Записывает в end_ значение lhs_->end ()
620     Цикл с условием — while (!r_->empty () && iter_ != end_)
622       Объявляет — typename equivset_list::list::iterator l_iter_ = iter_;
624       Вызывает (*l_iter_)->intersect (*r_.get (), *overlap_.get ())
626       Если (overlap_->empty ())
628         Операция — ++iter_
630       Иначе
630         Если ((*l_iter_)->empty ())
632           Операция — delete *l_iter_
633           Записывает в *l_iter_ значение overlap_.release ()
635           Вызывает overlap_.reset (new equivset)
636           Операция — ++iter_
638         Иначе
638           Если (r_->empty ())
640             Вызывает overlap_.swap (r_)
641             Вызывает overlap_.reset (new equivset)
642             Выходит из ближайшего цикла или switch — break;
644           Иначе
646             Записывает в iter_ значение lhs_->insert (++iter_, static_cast<equivset *>(0))
648             Записывает в *iter_ значение overlap_.release ()
650             Вызывает overlap_.reset (new equivset)
651             Операция — ++iter_
652             Записывает в end_ значение lhs_->end ()
656     Если (!r_->empty ())
658       Вызывает lhs_->push_back (static_cast<equivset *>(0))
659       Записывает в lhs_->back () значение r_.release ()
```

<a id="sym-1751807"></a>

## boost::lexer::basic_generator::fill_rhs_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 665 · function

```
void boost::lexer::basic_generator::fill_rhs_list(const node_vector * vector_,const index_set_vector & set_mapping_,equivset_list & list_)
```

AST · строки 665–701

```
668 Объявляет — typename node_vector::const_iterator iter_ = vector_->begin ();
670 Объявляет — typename node_vector::const_iterator end_ = vector_->end ();
673 Цикл — for (; iter_ != end_; ++iter_)
675   Объявляет — const detail::node *node_ = *iter_;
677   Если (!node_->end_state ())
679     Объявляет — const std::size_t token_ = node_->token ();
681     Если (token_ != null_token)
683       Вызывает list_->push_back (static_cast<equivset *>(0))
685       Если (token_ == bol_token || token_ == eol_token)
687         Объявляет — std::set<std::size_t> index_set_;
689         Вызывает index_set_.insert (token_)
690         Записывает в list_->back () значение new equivset (index_set_, node_->greedy (), token_, node_->followpos ())
693       Иначе
695         Записывает в list_->back () значение new equivset (set_mapping_[token_], node_->greedy (), token_, node_->followpos ())
```

<a id="sym-1751808"></a>

## boost::lexer::basic_generator::fixup_bol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 703 · function

```
void boost::lexer::basic_generator::fixup_bol(detail::node * & root_,node_ptr_vector & node_ptr_vector_)
```

AST · строки 703–748

```
706 Объявляет — typename detail::node::node_vector *first_ = &root_->firstpos ();
707 Объявляет — bool found_ = false;
708 Объявляет — typename detail::node::node_vector::const_iterator iter_ = first_->begin ();
710 Объявляет — typename detail::node::node_vector::const_iterator end_ = first_->end ();
713 Цикл — for (; iter_ != end_; ++iter_)
715   Объявляет — const detail::node *node_ = *iter_;
717   Записывает в found_ значение !node_->end_state () && node_->token () == bol_token
719   Если (found_)
719     Выходит из ближайшего цикла или switch — break;
722 Если (!found_)
724   Вызывает node_ptr_vector_->push_back (static_cast<detail::leaf_node *>(0))
725   Записывает в node_ptr_vector_->back () значение new detail::leaf_node (bol_token, true)
728   Объявляет — detail::node *lhs_ = node_ptr_vector_->back ();
730   Вызывает node_ptr_vector_->push_back (static_cast<detail::leaf_node *>(0))
731   Записывает в node_ptr_vector_->back () значение new detail::leaf_node (null_token, true)
734   Объявляет — detail::node *rhs_ = node_ptr_vector_->back ();
736   Вызывает node_ptr_vector_->push_back (static_cast<detail::selection_node *>(0))
738   Записывает в node_ptr_vector_->back () значение new detail::selection_node (lhs_, rhs_)
740   Записывает в lhs_ значение node_ptr_vector_->back ()
742   Вызывает node_ptr_vector_->push_back (static_cast<detail::sequence_node *>(0))
744   Записывает в node_ptr_vector_->back () значение new detail::sequence_node (lhs_, root_)
746   Записывает в root_ значение node_ptr_vector_->back ()
```

<a id="sym-1751809"></a>

## boost::lexer::basic_generator::minimise_dfa

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/generator.hpp, строка 750 · function

```
void boost::lexer::basic_generator::minimise_dfa(const std::size_t dfa_alphabet_,size_t_vector & dfa_,std::size_t size_)
```

AST · строки 750–835

```
753 Объявляет — const std::size_t *first_ = &dfa_.front ();
754 Объявляет — const std::size_t *second_ = 0;
755 Объявляет — const std::size_t *end_ = first_ + size_;
756 Объявляет — std::size_t index_ = 1;
757 Объявляет — std::size_t new_index_ = 1;
758 Объявляет — std::size_t curr_index_ = 0;
759 Объявляет — index_set index_set_;
760 Объявляет — size_t_vector lookup_;
761 Объявляет — std::size_t *lookup_ptr_ = 0;
763 Вызывает lookup_.resize (size_ / dfa_alphabet_, null_token)
764 Записывает в lookup_ptr_ значение &lookup_.front ()
765 Записывает в *lookup_ptr_ значение 0
767 Обновляет first_ операцией += с dfa_alphabet_
769 Цикл — for (; first_ < end_; first_ += dfa_alphabet_, ++index_)
771   Цикл — for (second_ = first_ + dfa_alphabet_, curr_index_ = index_ + 1; second_ < end_; second_ += dfa_alphabet_, ++curr_index_)
774     Если (index_set_.find (curr_index_) != index_set_.end ())
776       Переходит к следующей итерации — continue;
780     Объявляет — using namespace std;
782     Если (memcmp (first_, second_, sizeof (std::size_t) * dfa_alphabet_) == 0)
785       Вызывает index_set_.insert (curr_index_)
786       Записывает в lookup_ptr_[curr_index_] значение new_index_
790   Если (lookup_ptr_[index_] == null_token)
792     Записывает в lookup_ptr_[index_] значение new_index_
793     Операция — ++new_index_
797 Если (!index_set_.empty ())
799   Объявляет — const std::size_t *front_ = &dfa_.front ();
800   Объявляет — size_t_vector new_dfa_ (front_, front_ + dfa_alphabet_);
801   Объявляет — typename index_set::iterator set_end_ = index_set_.end ();
803   Объявляет — const std::size_t *ptr_ = front_ + dfa_alphabet_;
804   Объявляет — std::size_t *new_ptr_ = 0;
806   Вызывает new_dfa_.resize (size_ - index_set_.size () * dfa_alphabet_, 0)
807   Записывает в new_ptr_ значение &new_dfa_.front () + dfa_alphabet_
808   Обновляет size_ операцией /= с dfa_alphabet_
810   Цикл — for (index_ = 1; index_ < size_; ++index_)
812     Если (index_set_.find (index_) != set_end_)
814       Обновляет ptr_ операцией += с dfa_alphabet_
815       Переходит к следующей итерации — continue;
818     Записывает в new_ptr_[end_state_index] значение ptr_[end_state_index]
819     Записывает в new_ptr_[id_index] значение ptr_[id_index]
820     Записывает в new_ptr_[unique_id_index] значение ptr_[unique_id_index]
821     Записывает в new_ptr_[state_index] значение ptr_[state_index]
822     Записывает в new_ptr_[bol_index] значение lookup_ptr_[ptr_[bol_index]]
823     Записывает в new_ptr_[eol_index] значение lookup_ptr_[ptr_[eol_index]]
824     Обновляет new_ptr_ операцией += с dfa_offset
825     Обновляет ptr_ операцией += с dfa_offset
827     Цикл — for (std::size_t i_ = dfa_offset; i_ < dfa_alphabet_; ++i_)
829       Записывает в *new_ptr_++ значение lookup_ptr_[*ptr_++]
833   Вызывает dfa_.swap (new_dfa_)
```

<a id="sym-1751810"></a>

## boost::lexer::basic_input::iterator::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 38 · function

```
boost::lexer::basic_input::iterator::data::data()
```

AST · строки 38–44

```
38 Инициализирует — : id (0), unique_id (npos), bol (false), state (npos)
43 Пустое тело функции.
```

<a id="sym-1751811"></a>

## boost::lexer::basic_input::iterator::data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 46 · function

```
bool boost::lexer::basic_input::iterator::data::operator ==(const data & rhs_) const
```

AST · строки 46–51

```
48 Возвращает id == rhs_.id && unique_id == rhs_.unique_id && start == rhs_.start && end == rhs_.end && bol == rhs_.bol && state == rhs_.state
```

<a id="sym-1751812"></a>

## boost::lexer::basic_input::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 54 · function

```
boost::lexer::basic_input::iterator::iterator()
```

AST · строки 54–57

```
54 Инициализирует — : _input (0)
56 Пустое тело функции.
```

<a id="sym-1751813"></a>

## boost::lexer::basic_input::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 59 · function

```
bool boost::lexer::basic_input::iterator::operator ==(const iterator & rhs_) const
```

Результат определяет оператор == для левого операнда _data и правого операнда rhs_._data.

AST · строки 59–62

```
61 Возвращает _data == rhs_._data
```

<a id="sym-1751814"></a>

## boost::lexer::basic_input::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 64 · function

```
bool boost::lexer::basic_input::iterator::operator !=(const iterator & rhs_) const
```

AST · строки 64–67

```
66 Возвращает !(*this == rhs_)
```

<a id="sym-1751815"></a>

## boost::lexer::basic_input::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 69 · function

```
data & boost::lexer::basic_input::iterator::operator *()
```

Границы Ctags · строки 69–72

```
71 Возвращает _data
```

<a id="sym-1751816"></a>

## boost::lexer::basic_input::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 74 · function

```
data * boost::lexer::basic_input::iterator::operator ->()
```

Применяет унарный оператор & к _data и возвращает результат.

AST · строки 74–77

```
76 Возвращает &_data
```

<a id="sym-1751817"></a>

## boost::lexer::basic_input::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 82 · function

```
iterator & boost::lexer::basic_input::iterator::operator ++()
```

Границы Ctags · строки 82–86

```
84 Вызывает next_token ()
85 Возвращает *this
```

<a id="sym-1751818"></a>

## boost::lexer::basic_input::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 89 · function

```
iterator boost::lexer::basic_input::iterator::operator ++(int)
```

AST · строки 89–95

```
91 Объявляет — iterator iter_ = *this;
93 Вызывает next_token ()
94 Возвращает iter_
```

<a id="sym-1751819"></a>

## boost::lexer::basic_input::iterator::next_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 102 · function

```
void boost::lexer::basic_input::iterator::next_token()
```

AST · строки 102–148

```
104 Объявляет — const detail::internals &internals_ = _input->_state_machine->data ();
107 Записывает в _data.start значение _data.end
109 Если (internals_._dfa->size () == 1)
111   Если (internals_._seen_BOL_assertion || internals_._seen_EOL_assertion)
114     Записывает в _data.id значение next (&internals_._lookup->front ()->front (), internals_._dfa_alphabet.front (), &internals_._dfa->front ()->front (), _data.bol, _data.end, _input->_end, _data.unique_id)
120   Иначе
122     Записывает в _data.id значение next (&internals_._lookup->front ()->front (), internals_._dfa_alphabet.front (), &internals_. _dfa->front ()->front (), _data.end, _input->_end, _data.unique_id)
128 Иначе
130   Если (internals_._seen_BOL_assertion || internals_._seen_EOL_assertion)
133     Записывает в _data.id значение next (internals_, _data.state, _data.bol, _data.end, _input->_end, _data.unique_id)
136   Иначе
138     Записывает в _data.id значение next (internals_, _data.state, _data.end, _input->_end, _data.unique_id)
143 Если (_data.end == _input->_end && _data.start == _data.end)
146   Записывает в _data.state значение npos
```

<a id="sym-1751820"></a>

## boost::lexer::basic_input::iterator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 150 · function

```
std::size_t boost::lexer::basic_input::iterator::next(const detail::internals & internals_,std::size_t & start_state_,bool bol_,FwdIter & start_token_,const FwdIter & end_,std::size_t & unique_id_)
```

AST · строки 150–261

```
155 Если (start_token_ == end_)
157   Записывает в unique_id_ значение npos
158   Возвращает 0
161 Операция — again: const std::size_t * lookup_ = &internals_._lookup[start_state_]-> front ();
164 Объявляет — std::size_t dfa_alphabet_ = internals_._dfa_alphabet[start_state_];
165 Объявляет — const std::size_t *dfa_ = &internals_._dfa[start_state_]->front ();
166 Объявляет — const std::size_t *ptr_ = dfa_ + dfa_alphabet_;
167 Объявляет — FwdIter curr_ = start_token_;
168 Объявляет — bool end_state_ = *ptr_ != 0;
169 Объявляет — std::size_t id_ = *(ptr_ + id_index);
170 Объявляет — std::size_t uid_ = *(ptr_ + unique_id_index);
171 Объявляет — std::size_t end_start_state_ = start_state_;
172 Объявляет — bool end_bol_ = bol_;
173 Объявляет — FwdIter end_token_ = start_token_;
175 Цикл с условием — while (curr_ != end_)
177   Объявляет — const std::size_t BOL_state_ = ptr_[bol_index];
178   Объявляет — const std::size_t EOL_state_ = ptr_[eol_index];
180   Если (BOL_state_ && bol_)
182     Записывает в ptr_ значение &dfa_[BOL_state_ * dfa_alphabet_]
184   Иначе
184     Если (EOL_state_ && *curr_ == '\n')
186       Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
188     Иначе
190       Объявляет — typename Traits::char_type prev_char_ = *curr_++;
192       Записывает в bol_ значение prev_char_ == '\n'
194       Объявляет — const std::size_t state_ = ptr_[lookup_[static_cast<typename Traits::index_type> (prev_char_)]];
198       Если (state_ == 0)
200         Выходит из ближайшего цикла или switch — break;
203       Записывает в ptr_ значение &dfa_[state_ * dfa_alphabet_]
206   Если (*ptr_)
208     Записывает в end_state_ значение true
209     Записывает в id_ значение *(ptr_ + id_index)
210     Записывает в uid_ значение *(ptr_ + unique_id_index)
211     Записывает в end_start_state_ значение *(ptr_ + state_index)
212     Записывает в end_bol_ значение bol_
213     Записывает в end_token_ значение curr_
217 Объявляет — const std::size_t EOL_state_ = ptr_[eol_index];
219 Если (EOL_state_ && curr_ == end_)
221   Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
223   Если (*ptr_)
225     Записывает в end_state_ значение true
226     Записывает в id_ значение *(ptr_ + id_index)
227     Записывает в uid_ значение *(ptr_ + unique_id_index)
228     Записывает в end_start_state_ значение *(ptr_ + state_index)
229     Записывает в end_bol_ значение bol_
230     Записывает в end_token_ значение curr_
234 Если (end_state_)
237   Записывает в start_state_ значение end_start_state_
238   Записывает в start_token_ значение end_token_
240   Если (id_ == 0)
242     Записывает в bol_ значение end_bol_
243     Переходит к метке — goto again;
245   Иначе
247     Записывает в _data.bol значение end_bol_
250 Иначе
253   Записывает в _data.bol значение *start_token_ == '\n'
254   Операция — ++start_token_
255   Записывает в id_ значение npos
256   Записывает в uid_ значение npos
259 Записывает в unique_id_ значение uid_
260 Возвращает id_
```

<a id="sym-1751821"></a>

## boost::lexer::basic_input::iterator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 263 · function

```
std::size_t boost::lexer::basic_input::iterator::next(const detail::internals & internals_,std::size_t & start_state_,FwdIter & start_token_,FwdIter const & end_,std::size_t & unique_id_)
```

AST · строки 263–326

```
267 Если (start_token_ == end_)
269   Записывает в unique_id_ значение npos
270   Возвращает 0
273 Операция — again: const std::size_t * lookup_ = &internals_._lookup[start_state_]-> front ();
276 Объявляет — std::size_t dfa_alphabet_ = internals_._dfa_alphabet[start_state_];
277 Объявляет — const std::size_t *dfa_ = &internals_._dfa[start_state_]->front ();
278 Объявляет — const std::size_t *ptr_ = dfa_ + dfa_alphabet_;
279 Объявляет — FwdIter curr_ = start_token_;
280 Объявляет — bool end_state_ = *ptr_ != 0;
281 Объявляет — std::size_t id_ = *(ptr_ + id_index);
282 Объявляет — std::size_t uid_ = *(ptr_ + unique_id_index);
283 Объявляет — std::size_t end_start_state_ = start_state_;
284 Объявляет — FwdIter end_token_ = start_token_;
286 Цикл с условием — while (curr_ != end_)
288   Объявляет — const std::size_t state_ = ptr_[lookup_[static_cast <typename Traits::index_type>(*curr_++)]];
291   Если (state_ == 0)
293     Выходит из ближайшего цикла или switch — break;
296   Записывает в ptr_ значение &dfa_[state_ * dfa_alphabet_]
298   Если (*ptr_)
300     Записывает в end_state_ значение true
301     Записывает в id_ значение *(ptr_ + id_index)
302     Записывает в uid_ значение *(ptr_ + unique_id_index)
303     Записывает в end_start_state_ значение *(ptr_ + state_index)
304     Записывает в end_token_ значение curr_
308 Если (end_state_)
311   Записывает в start_state_ значение end_start_state_
312   Записывает в start_token_ значение end_token_
314   Если (id_ == 0)
314     Переходит к метке — goto again;
316 Иначе
319   Операция — ++start_token_
320   Записывает в id_ значение npos
321   Записывает в uid_ значение npos
324 Записывает в unique_id_ значение uid_
325 Возвращает id_
```

<a id="sym-1751822"></a>

## boost::lexer::basic_input::iterator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 328 · function

```
std::size_t boost::lexer::basic_input::iterator::next(const std::size_t * const lookup_,const std::size_t dfa_alphabet_,const std::size_t * const dfa_,bool bol_,FwdIter & start_token_,FwdIter const & end_,std::size_t & unique_id_)
```

AST · строки 328–421

```
333 Если (start_token_ == end_)
335   Записывает в unique_id_ значение npos
336   Возвращает 0
339 Объявляет — const std::size_t *ptr_ = dfa_ + dfa_alphabet_;
340 Объявляет — FwdIter curr_ = start_token_;
341 Объявляет — bool end_state_ = *ptr_ != 0;
342 Объявляет — std::size_t id_ = *(ptr_ + id_index);
343 Объявляет — std::size_t uid_ = *(ptr_ + unique_id_index);
344 Объявляет — bool end_bol_ = bol_;
345 Объявляет — FwdIter end_token_ = start_token_;
347 Цикл с условием — while (curr_ != end_)
349   Объявляет — const std::size_t BOL_state_ = ptr_[bol_index];
350   Объявляет — const std::size_t EOL_state_ = ptr_[eol_index];
352   Если (BOL_state_ && bol_)
354     Записывает в ptr_ значение &dfa_[BOL_state_ * dfa_alphabet_]
356   Иначе
356     Если (EOL_state_ && *curr_ == '\n')
358       Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
360     Иначе
362       Объявляет — typename Traits::char_type prev_char_ = *curr_++;
364       Записывает в bol_ значение prev_char_ == '\n'
366       Объявляет — const std::size_t state_ = ptr_[lookup_[static_cast<typename Traits::index_type> (prev_char_)]];
370       Если (state_ == 0)
372         Выходит из ближайшего цикла или switch — break;
375       Записывает в ptr_ значение &dfa_[state_ * dfa_alphabet_]
378   Если (*ptr_)
380     Записывает в end_state_ значение true
381     Записывает в id_ значение *(ptr_ + id_index)
382     Записывает в uid_ значение *(ptr_ + unique_id_index)
383     Записывает в end_bol_ значение bol_
384     Записывает в end_token_ значение curr_
388 Объявляет — const std::size_t EOL_state_ = ptr_[eol_index];
390 Если (EOL_state_ && curr_ == end_)
392   Записывает в ptr_ значение &dfa_[EOL_state_ * dfa_alphabet_]
394   Если (*ptr_)
396     Записывает в end_state_ значение true
397     Записывает в id_ значение *(ptr_ + id_index)
398     Записывает в uid_ значение *(ptr_ + unique_id_index)
399     Записывает в end_bol_ значение bol_
400     Записывает в end_token_ значение curr_
404 Если (end_state_)
407   Записывает в _data.bol значение end_bol_
408   Записывает в start_token_ значение end_token_
410 Иначе
413   Записывает в _data.bol значение *start_token_ == '\n'
414   Операция — ++start_token_
415   Записывает в id_ значение npos
416   Записывает в uid_ значение npos
419 Записывает в unique_id_ значение uid_
420 Возвращает id_
```

<a id="sym-1751823"></a>

## boost::lexer::basic_input::iterator::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 423 · function

```
std::size_t boost::lexer::basic_input::iterator::next(const std::size_t * const lookup_,const std::size_t dfa_alphabet_,const std::size_t * const dfa_,FwdIter & start_token_,FwdIter const & end_,std::size_t & unique_id_)
```

AST · строки 423–477

```
428 Если (start_token_ == end_)
430   Записывает в unique_id_ значение npos
431   Возвращает 0
434 Объявляет — const std::size_t *ptr_ = dfa_ + dfa_alphabet_;
435 Объявляет — FwdIter curr_ = start_token_;
436 Объявляет — bool end_state_ = *ptr_ != 0;
437 Объявляет — std::size_t id_ = *(ptr_ + id_index);
438 Объявляет — std::size_t uid_ = *(ptr_ + unique_id_index);
439 Объявляет — FwdIter end_token_ = start_token_;
441 Цикл с условием — while (curr_ != end_)
443   Объявляет — const std::size_t state_ = ptr_[lookup_[static_cast <typename Traits::index_type>(*curr_++)]];
446   Если (state_ == 0)
448     Выходит из ближайшего цикла или switch — break;
451   Записывает в ptr_ значение &dfa_[state_ * dfa_alphabet_]
453   Если (*ptr_)
455     Записывает в end_state_ значение true
456     Записывает в id_ значение *(ptr_ + id_index)
457     Записывает в uid_ значение *(ptr_ + unique_id_index)
458     Записывает в end_token_ значение curr_
462 Если (end_state_)
465   Записывает в start_token_ значение end_token_
467 Иначе
470   Операция — ++start_token_
471   Записывает в id_ значение npos
472   Записывает в uid_ значение npos
475 Записывает в unique_id_ значение uid_
476 Возвращает id_
```

<a id="sym-1751824"></a>

## boost::lexer::basic_input::basic_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 483 · function

```
boost::lexer::basic_input::basic_input(const basic_state_machine<typename Traits::char_type> * state_machine_,const FwdIter & begin_,const FwdIter & end_)
```

AST · строки 483–489

```
484 Инициализирует — : _state_machine (state_machine_), _begin (begin_), _end (end_)
488 Пустое тело функции.
```

<a id="sym-1751825"></a>

## boost::lexer::basic_input::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 491 · function

```
iterator boost::lexer::basic_input::begin() const
```

AST · строки 491–504

```
493 Объявляет — iterator iter_;
495 Записывает в iter_._input значение this
497 Записывает в iter_._data.id значение npos
498 Записывает в iter_._data.start значение _begin
499 Записывает в iter_._data.end значение _begin
500 Записывает в iter_._data.bol значение _state_machine->data ()._seen_BOL_assertion
501 Записывает в iter_._data.state значение 0
502 Операция — ++iter_
503 Возвращает iter_
```

<a id="sym-1751826"></a>

## boost::lexer::basic_input::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/input.hpp, строка 506 · function

```
iterator boost::lexer::basic_input::end() const
```

AST · строки 506–514

```
508 Объявляет — iterator iter_;
510 Записывает в iter_._input значение this
511 Записывает в iter_._data.start значение _end
512 Записывает в iter_._data.end значение _end
513 Возвращает iter_
```

<a id="sym-1751827"></a>

## boost::lexer::detail::internals::internals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/internals.hpp, строка 28 · function

```
boost::lexer::detail::internals::internals()
```

AST · строки 28–32

```
28 Инициализирует — : _seen_BOL_assertion (false), _seen_EOL_assertion (false)
31 Пустое тело функции.
```

<a id="sym-1751828"></a>

## boost::lexer::detail::internals::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/internals.hpp, строка 34 · function

```
void boost::lexer::detail::internals::clear()
```

AST · строки 34–41

```
36 Вызывает _lookup.clear ()
37 Вызывает _dfa_alphabet.clear ()
38 Вызывает _dfa.clear ()
39 Записывает в _seen_BOL_assertion значение false
40 Записывает в _seen_EOL_assertion значение false
```

<a id="sym-1751829"></a>

## boost::lexer::detail::internals::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/internals.hpp, строка 43 · function

```
void boost::lexer::detail::internals::swap(internals & internals_)
```

AST · строки 43–50

```
45 Вызывает _lookup->swap (*internals_._lookup)
46 Вызывает _dfa_alphabet.swap (internals_._dfa_alphabet)
47 Вызывает _dfa->swap (*internals_._dfa)
48 Вызывает std::swap (_seen_BOL_assertion, internals_._seen_BOL_assertion)
49 Вызывает std::swap (_seen_EOL_assertion, internals_._seen_EOL_assertion)
```

<a id="sym-1751830"></a>

## boost::lexer::detail::internals::internals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/internals.hpp, строка 53 · prototype

```
boost::lexer::detail::internals::internals(const internals &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1751831"></a>

## boost::lexer::detail::internals::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/internals.hpp, строка 54 · prototype

```
internals & boost::lexer::detail::internals::operator =(const internals &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1751832"></a>

## boost::lexer::detail::basic_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 54 · function

```
node * boost::lexer::detail::basic_parser::parse(const CharT * start_,const CharT * const end_,const std::size_t id_,const std::size_t unique_id_,const std::size_t dfa_state_,const regex_flags flags_,const std::locale & locale_,node_ptr_vector & node_ptr_vector_,const macro_map & macromap_,typename tokeniser::token_map & map_,bool & seen_BOL_assertion_,bool & seen_EOL_assertion_)
```

AST · строки 54–136

```
61 Объявляет — node *root_ = 0;
62 Объявляет — state state_ (start_, end_, flags_, locale_);
63 Объявляет — token lhs_token_;
64 Объявляет — token rhs_token_;
65 Объявляет — token_stack token_stack_;
66 Объявляет — tree_node_stack tree_node_stack_;
67 Объявляет — char action_ = 0;
69 Вызывает token_stack_.push (rhs_token_)
70 Вызывает tokeniser::next (state_, map_, rhs_token_)
72 Тело цикла — do
74   Записывает в lhs_token_ значение token_stack_.top ()
75   Записывает в action_ значение lhs_token_.precedence (rhs_token_._type)
77   Выбор ветви — switch (action_)
79     Ветка '<'
80     Ветка '='
81       Вызывает token_stack_.push (rhs_token_)
82       Вызывает tokeniser::next (state_, map_, rhs_token_)
83       Выходит из ближайшего цикла или switch — break;
84     Ветка '>'
85       Вызывает reduce (token_stack_, macromap_, node_ptr_vector_, tree_node_stack_)
87       Выходит из ближайшего цикла или switch — break;
88     Ветка default
89       Объявляет — std::ostringstream ss_;
91       Операция — ss_ << "A syntax error occurred: '" << lhs_token_.precedence_string () << "' against '" << rhs_token_.precedence_string () << "' at index " << state_.index () << "."
95       Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
96       Выходит из ближайшего цикла или switch — break;
72 Условие продолжения — (!token_stack_.empty ())
100 Если (tree_node_stack_.empty ())
102   Выбрасывает исключение — throw runtime_error ("Empty rules are not allowed.");
105 Вызывает BOOST_ASSERT(tree_node_stack_.size () == 1)
107 Объявляет — node *lhs_node_ = tree_node_stack_.top ();
109 Вызывает tree_node_stack_.pop ()
111 Если (id_ == 0)
114   Записывает в root_ значение lhs_node_
116 Иначе
118   Вызывает node_ptr_vector_->push_back (static_cast<end_node *>(0))
120   Объявляет — node *rhs_node_ = new end_node (id_, unique_id_, dfa_state_);
122   Записывает в node_ptr_vector_->back () значение rhs_node_
123   Вызывает node_ptr_vector_->push_back (static_cast<sequence_node *>(0))
124   Записывает в node_ptr_vector_->back () значение new sequence_node (lhs_node_, rhs_node_)
126   Записывает в root_ значение node_ptr_vector_->back ()
131 Если (state_._seen_BOL_assertion)
131   Записывает в seen_BOL_assertion_ значение true
133 Если (state_._seen_EOL_assertion)
133   Записывает в seen_EOL_assertion_ значение true
135 Возвращает root_
```

<a id="sym-1751833"></a>

## boost::lexer::detail::basic_parser::reduce

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 143 · function

```
void boost::lexer::detail::basic_parser::reduce(token_stack & token_stack_,const macro_map & macromap_,node_ptr_vector & node_vector_ptr_,tree_node_stack & tree_node_stack_)
```

AST · строки 143–230

```
147 Объявляет — typename tokeniser::num_token lhs_;
148 Объявляет — typename tokeniser::num_token rhs_;
149 Объявляет — token_stack handle_;
150 Объявляет — char action_ = 0;
152 Тело цикла — do
154   Записывает в rhs_ значение token_stack_.top ()
155   Вызывает token_stack_.pop ()
156   Вызывает handle_.push (rhs_)
158   Если (!token_stack_.empty ())
160     Записывает в lhs_ значение token_stack_.top ()
161     Записывает в action_ значение lhs_.precedence (rhs_._type)
152 Условие продолжения — (!token_stack_.empty () && action_ == '=')
165 Вызывает BOOST_ASSERT(token_stack_.empty () || action_ == '<')
167 Выбор ветви — switch (rhs_._type)
169   Ветка token::BEGIN
171     Выходит из ближайшего цикла или switch — break;
172   Ветка token::REGEX
174     Выходит из ближайшего цикла или switch — break;
175   Ветка token::OREXP
176     Вызывает orexp (handle_, token_stack_, node_vector_ptr_, tree_node_stack_)
177     Выходит из ближайшего цикла или switch — break;
178   Ветка token::SEQUENCE
179     Вызывает token_stack_.push (token::OREXP)
180     Выходит из ближайшего цикла или switch — break;
181   Ветка token::SUB
182     Вызывает sub (handle_, token_stack_, node_vector_ptr_, tree_node_stack_)
183     Выходит из ближайшего цикла или switch — break;
184   Ветка token::EXPRESSION
185     Вызывает token_stack_.push (token::SUB)
186     Выходит из ближайшего цикла или switch — break;
187   Ветка token::REPEAT
188     Вызывает repeat (handle_, token_stack_)
189     Выходит из ближайшего цикла или switch — break;
190   Ветка token::CHARSET
191     Вызывает charset (handle_, token_stack_, node_vector_ptr_, tree_node_stack_)
193     Выходит из ближайшего цикла или switch — break;
194   Ветка token::MACRO
195     Вызывает macro (handle_, token_stack_, macromap_, node_vector_ptr_, tree_node_stack_)
197     Выходит из ближайшего цикла или switch — break;
198   Ветка token::OPENPAREN
199     Вызывает openparen (handle_, token_stack_)
200     Выходит из ближайшего цикла или switch — break;
201   Ветка token::OPT
202   Ветка token::AOPT
203     Вызывает optional (rhs_._type == token::OPT, node_vector_ptr_, tree_node_stack_)
205     Вызывает token_stack_.push (token::DUP)
206     Выходит из ближайшего цикла или switch — break;
207   Ветка token::ZEROORMORE
208   Ветка token::AZEROORMORE
209     Вызывает zero_or_more (rhs_._type == token::ZEROORMORE, node_vector_ptr_, tree_node_stack_)
211     Вызывает token_stack_.push (token::DUP)
212     Выходит из ближайшего цикла или switch — break;
213   Ветка token::ONEORMORE
214   Ветка token::AONEORMORE
215     Вызывает one_or_more (rhs_._type == token::ONEORMORE, node_vector_ptr_, tree_node_stack_)
217     Вызывает token_stack_.push (token::DUP)
218     Выходит из ближайшего цикла или switch — break;
219   Ветка token::REPEATN
220   Ветка token::AREPEATN
221     Вызывает repeatn (rhs_._type == token::REPEATN, handle_.top (), node_vector_ptr_, tree_node_stack_)
223     Вызывает token_stack_.push (token::DUP)
224     Выходит из ближайшего цикла или switch — break;
225   Ветка default
226     Выбрасывает исключение — throw runtime_error ("Internal error regex_parser::reduce");
228     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1751834"></a>

## boost::lexer::detail::basic_parser::orexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 232 · function

```
void boost::lexer::detail::basic_parser::orexp(token_stack & handle_,token_stack & token_stack_,node_ptr_vector & node_ptr_vector_,tree_node_stack & tree_node_stack_)
```

AST · строки 232–251

```
235 Вызывает BOOST_ASSERT(handle_.top ()._type == token::OREXP && (handle_.size () == 1 || handle_.size () == 3))
238 Если (handle_.size () == 1)
240   Вызывает token_stack_.push (token::REGEX)
242 Иначе
244   Вызывает handle_.pop ()
245   Вызывает BOOST_ASSERT(handle_.top ()._type == token::OR)
246   Вызывает handle_.pop ()
247   Вызывает BOOST_ASSERT(handle_.top ()._type == token::SEQUENCE)
248   Вызывает perform_or (node_ptr_vector_, tree_node_stack_)
249   Вызывает token_stack_.push (token::OREXP)
```

<a id="sym-1751835"></a>

## boost::lexer::detail::basic_parser::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 253 · function

```
void boost::lexer::detail::basic_parser::sub(token_stack & handle_,token_stack & token_stack_,node_ptr_vector & node_ptr_vector_,tree_node_stack & tree_node_stack_)
```

AST · строки 253–271

```
256 Вызывает BOOST_ASSERT(handle_.top ()._type == token::SUB && (handle_.size () == 1 || handle_.size () == 2))
259 Если (handle_.size () == 1)
261   Вызывает token_stack_.push (token::SEQUENCE)
263 Иначе
265   Вызывает handle_.pop ()
266   Вызывает BOOST_ASSERT(handle_.top ()._type == token::EXPRESSION)
268   Вызывает sequence (node_ptr_vector_, tree_node_stack_)
269   Вызывает token_stack_.push (token::SUB)
```

<a id="sym-1751836"></a>

## boost::lexer::detail::basic_parser::repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 273 · function

```
void boost::lexer::detail::basic_parser::repeat(token_stack & handle_,token_stack & token_stack_)
```

AST · строки 273–288

```
275 Вызывает BOOST_ASSERT(handle_.top ()._type == token::REPEAT && handle_.size () >= 1 && handle_.size () <= 3)
278 Если (handle_.size () == 1)
280   Вызывает token_stack_.push (token::EXPRESSION)
282 Иначе
284   Вызывает handle_.pop ()
285   Вызывает BOOST_ASSERT(handle_.top ()._type == token::DUP)
286   Вызывает token_stack_.push (token::REPEAT)
```

<a id="sym-1751837"></a>

## boost::lexer::detail::basic_parser::charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 290 · function

```
void boost::lexer::detail::basic_parser::charset(token_stack & handle_,token_stack & token_stack_,node_ptr_vector & node_ptr_vector_,tree_node_stack & tree_node_stack_)
```

AST · строки 290–303

```
293 Вызывает BOOST_ASSERT(handle_.top ()._type == token::CHARSET && handle_.size () == 1)
296 Вызывает node_ptr_vector_->push_back (static_cast<leaf_node *>(0))
298 Объявляет — const size_t id_ = handle_.top ()._id;
300 Записывает в node_ptr_vector_->back () значение new leaf_node (id_, true)
301 Вызывает tree_node_stack_.push (node_ptr_vector_->back ())
302 Вызывает token_stack_.push (token::REPEAT)
```

<a id="sym-1751838"></a>

## boost::lexer::detail::basic_parser::macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 305 · function

```
void boost::lexer::detail::basic_parser::macro(token_stack & handle_,token_stack & token_stack_,const macro_map & macromap_,node_ptr_vector & node_ptr_vector_,tree_node_stack & tree_node_stack_)
```

AST · строки 305–335

```
309 Объявляет — token &top_ = handle_.top ();
311 Вызывает BOOST_ASSERT(top_._type == token::MACRO && handle_.size () == 1)
313 Объявляет — typename macro_map::const_iterator iter_ = macromap_.find (top_._macro);
316 Если (iter_ == macromap_.end ())
318   Объявляет — const CharT *name_ = top_._macro;
319   Объявляет — std::basic_stringstream<CharT> ss_;
320   Объявляет — std::ostringstream os_;
322   Операция — os_ << "Unknown MACRO name '"
324   Цикл с условием — while (*name_)
326     Операция — os_ << ss_.narrow (*name_++, ' ')
329   Операция — os_ << "'."
330   Выбрасывает исключение — throw runtime_error (os_.str ());
333 Вызывает tree_node_stack_.push (iter_->second->copy (node_ptr_vector_))
334 Вызывает token_stack_.push (token::REPEAT)
```

<a id="sym-1751839"></a>

## boost::lexer::detail::basic_parser::openparen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 337 · function

```
void boost::lexer::detail::basic_parser::openparen(token_stack & handle_,token_stack & token_stack_)
```

AST · строки 337–346

```
339 Вызывает BOOST_ASSERT(handle_.top ()._type == token::OPENPAREN && handle_.size () == 3)
341 Вызывает handle_.pop ()
342 Вызывает BOOST_ASSERT(handle_.top ()._type == token::REGEX)
343 Вызывает handle_.pop ()
344 Вызывает BOOST_ASSERT(handle_.top ()._type == token::CLOSEPAREN)
345 Вызывает token_stack_.push (token::REPEAT)
```

<a id="sym-1751840"></a>

## boost::lexer::detail::basic_parser::perform_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 348 · function

```
void boost::lexer::detail::basic_parser::perform_or(node_ptr_vector & node_ptr_vector_,tree_node_stack & tree_node_stack_)
```

AST · строки 348–361

```
352 Объявляет — node *rhs_ = tree_node_stack_.top ();
354 Вызывает tree_node_stack_.pop ()
356 Объявляет — node *lhs_ = tree_node_stack_.top ();
358 Вызывает node_ptr_vector_->push_back (static_cast<selection_node *>(0))
359 Записывает в node_ptr_vector_->back () значение new selection_node (lhs_, rhs_)
360 Записывает в tree_node_stack_.top () значение node_ptr_vector_->back ()
```

<a id="sym-1751841"></a>

## boost::lexer::detail::basic_parser::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 363 · function

```
void boost::lexer::detail::basic_parser::sequence(node_ptr_vector & node_ptr_vector_,tree_node_stack & tree_node_stack_)
```

AST · строки 363–375

```
366 Объявляет — node *rhs_ = tree_node_stack_.top ();
368 Вызывает tree_node_stack_.pop ()
370 Объявляет — node *lhs_ = tree_node_stack_.top ();
372 Вызывает node_ptr_vector_->push_back (static_cast<sequence_node *>(0))
373 Записывает в node_ptr_vector_->back () значение new sequence_node (lhs_, rhs_)
374 Записывает в tree_node_stack_.top () значение node_ptr_vector_->back ()
```

<a id="sym-1751842"></a>

## boost::lexer::detail::basic_parser::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 377 · function

```
void boost::lexer::detail::basic_parser::optional(const bool greedy_,node_ptr_vector & node_ptr_vector_,tree_node_stack & tree_node_stack_)
```

AST · строки 377–400

```
381 Объявляет — node *lhs_ = tree_node_stack_.top ();
383 Объявляет — node::node_vector &firstpos_ = lhs_->firstpos ();
385 Цикл — for (node::node_vector::iterator iter_ = firstpos_.begin (), end_ = firstpos_.end (); iter_ != end_; ++iter_)
389   Вызывает (*iter_)->greedy (greedy_)
392 Вызывает node_ptr_vector_->push_back (static_cast<leaf_node *>(0))
394 Объявляет — node *rhs_ = new leaf_node (null_token, greedy_);
396 Записывает в node_ptr_vector_->back () значение rhs_
397 Вызывает node_ptr_vector_->push_back (static_cast<selection_node *>(0))
398 Записывает в node_ptr_vector_->back () значение new selection_node (lhs_, rhs_)
399 Записывает в tree_node_stack_.top () значение node_ptr_vector_->back ()
```

<a id="sym-1751843"></a>

## boost::lexer::detail::basic_parser::zero_or_more

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 402 · function

```
void boost::lexer::detail::basic_parser::zero_or_more(const bool greedy_,node_ptr_vector & node_ptr_vector_,tree_node_stack & tree_node_stack_)
```

AST · строки 402–411

```
406 Объявляет — node *ptr_ = tree_node_stack_.top ();
408 Вызывает node_ptr_vector_->push_back (static_cast<iteration_node *>(0))
409 Записывает в node_ptr_vector_->back () значение new iteration_node (ptr_, greedy_)
410 Записывает в tree_node_stack_.top () значение node_ptr_vector_->back ()
```

<a id="sym-1751844"></a>

## boost::lexer::detail::basic_parser::one_or_more

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 413 · function

```
void boost::lexer::detail::basic_parser::one_or_more(const bool greedy_,node_ptr_vector & node_ptr_vector_,tree_node_stack & tree_node_stack_)
```

AST · строки 413–428

```
417 Объявляет — node *lhs_ = tree_node_stack_.top ();
418 Объявляет — node *copy_ = lhs_->copy (node_ptr_vector_);
420 Вызывает node_ptr_vector_->push_back (static_cast<iteration_node *>(0))
422 Объявляет — node *rhs_ = new iteration_node (copy_, greedy_);
424 Записывает в node_ptr_vector_->back () значение rhs_
425 Вызывает node_ptr_vector_->push_back (static_cast<sequence_node *>(0))
426 Записывает в node_ptr_vector_->back () значение new sequence_node (lhs_, rhs_)
427 Записывает в tree_node_stack_.top () значение node_ptr_vector_->back ()
```

<a id="sym-1751845"></a>

## boost::lexer::detail::basic_parser::repeatn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/parser.hpp, строка 431 · function

```
void boost::lexer::detail::basic_parser::repeatn(const bool greedy_,const token & token_,node_ptr_vector & node_ptr_vector_,tree_node_stack & tree_node_stack_)
```

AST · строки 431–506

```
440 Если (!(token_._min == 1 && !token_._comma))
442   Объявляет — const std::size_t top_ = token_._min > 0 ? token_._min : token_._max;
445   Если (token_._min == 0)
447     Вызывает optional (greedy_, node_ptr_vector_, tree_node_stack_)
450   Объявляет — node *prev_ = tree_node_stack_.top ()->copy (node_ptr_vector_);
451   Объявляет — node *curr_ = 0;
453   Цикл — for (std::size_t i_ = 2; i_ < top_; ++i_)
455     Записывает в curr_ значение prev_->copy (node_ptr_vector_)
456     Вызывает tree_node_stack_.push (static_cast<node *>(0))
457     Записывает в tree_node_stack_.top () значение prev_
458     Вызывает sequence (node_ptr_vector_, tree_node_stack_)
459     Записывает в prev_ значение curr_
462   Если (token_._comma && token_._min > 0)
464     Если (token_._min > 1)
466       Записывает в curr_ значение prev_->copy (node_ptr_vector_)
467       Вызывает tree_node_stack_.push (static_cast<node *>(0))
468       Записывает в tree_node_stack_.top () значение prev_
469       Вызывает sequence (node_ptr_vector_, tree_node_stack_)
470       Записывает в prev_ значение curr_
473     Если (token_._comma && token_._max)
475       Вызывает tree_node_stack_.push (static_cast<node *>(0))
476       Записывает в tree_node_stack_.top () значение prev_
477       Вызывает optional (greedy_, node_ptr_vector_, tree_node_stack_)
478       Записывает в prev_ значение tree_node_stack_.top ()
479       Вызывает tree_node_stack_.pop ()
481       Объявляет — const std::size_t count_ = token_._max - token_._min;
483       Цикл — for (std::size_t i_ = 1; i_ < count_; ++i_)
485         Записывает в curr_ значение prev_->copy (node_ptr_vector_)
486         Вызывает tree_node_stack_.push (static_cast<node *>(0))
487         Записывает в tree_node_stack_.top () значение prev_
488         Вызывает sequence (node_ptr_vector_, tree_node_stack_)
489         Записывает в prev_ значение curr_
492     Иначе
494       Вызывает tree_node_stack_.push (static_cast<node *>(0))
495       Записывает в tree_node_stack_.top () значение prev_
496       Вызывает zero_or_more (greedy_, node_ptr_vector_, tree_node_stack_)
497       Записывает в prev_ значение tree_node_stack_.top ()
498       Вызывает tree_node_stack_.pop ()
502   Вызывает tree_node_stack_.push (static_cast<node *>(0))
503   Записывает в tree_node_stack_.top () значение prev_
504   Вызывает sequence (node_ptr_vector_, tree_node_stack_)
```

<a id="sym-1751846"></a>

## boost::lexer::detail::basic_num_token::basic_num_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/num_token.hpp, строка 37 · function

```
boost::lexer::detail::basic_num_token::basic_num_token(const type type_=BEGIN,const std::size_t id_=null_token)
```

AST · строки 37–46

```
38 Инициализирует — : _type (type_), _id (id_), _min (0), _comma (false), _max (0)
45 Записывает в *_macro значение 0
```

<a id="sym-1751847"></a>

## boost::lexer::detail::basic_num_token::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/num_token.hpp, строка 48 · function

```
void boost::lexer::detail::basic_num_token::set(const type type_)
```

AST · строки 48–52

```
50 Записывает в _type значение type_
51 Записывает в _id значение null_token
```

<a id="sym-1751848"></a>

## boost::lexer::detail::basic_num_token::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/num_token.hpp, строка 54 · function

```
void boost::lexer::detail::basic_num_token::set(const type type_,const std::size_t id_)
```

AST · строки 54–58

```
56 Записывает в _type значение type_
57 Записывает в _id значение id_
```

<a id="sym-1751849"></a>

## boost::lexer::detail::basic_num_token::min_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/num_token.hpp, строка 60 · function

```
void boost::lexer::detail::basic_num_token::min_max(const std::size_t min_,const bool comma_,const std::size_t max_)
```

AST · строки 60–66

```
63 Записывает в _min значение min_
64 Записывает в _comma значение comma_
65 Записывает в _max значение max_
```

<a id="sym-1751850"></a>

## boost::lexer::detail::basic_num_token::precedence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/num_token.hpp, строка 68 · function

```
char boost::lexer::detail::basic_num_token::precedence(const type type_) const
```

AST · строки 68–71

```
70 Возвращает _precedence_table[_type][type_]
```

<a id="sym-1751851"></a>

## boost::lexer::detail::basic_num_token::precedence_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/num_token.hpp, строка 73 · function

```
const char * boost::lexer::detail::basic_num_token::precedence_string() const
```

Возвращает результат индексирования _precedence_strings значением _type. Проверка допустимости индекса внутри оператора [] зависит от типа _precedence_strings.

AST · строки 73–76

```
75 Возвращает _precedence_strings[_type]
```

<a id="sym-1751852"></a>

## boost::lexer::detail::basic_re_tokeniser::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser.hpp, строка 36 · function

```
void boost::lexer::detail::basic_re_tokeniser::next(state & state_,token_map & map_,num_token & token_)
```

AST · строки 36–220

```
38 Объявляет — CharT ch_ = 0;
39 Объявляет — bool eos_ = state_.next (ch_);
41 Вызывает token_.min_max (0, false, 0)
43 Цикл с условием — while (!eos_ && ch_ == '"')
45   Обновляет state_._in_string операцией ^= с 1
46   Записывает в eos_ значение state_.next (ch_)
49 Если (eos_)
51   Если (state_._in_string)
53     Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "(missing '\"').");
57   Если (state_._paren_count)
59     Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "(missing ')').");
63   Вызывает token_.set (num_token::END, null_token)
65 Иначе
67   Если (ch_ == '\\')
70     Вызывает escape (state_, map_, token_)
72   Иначе
72     Если (state_._in_string)
76       Вызывает create_charset_token (string (1, ch_), false, map_, token_)
78     Иначе
82       Выбор ветви — switch (ch_)
84         Ветка '('
85           Вызывает token_.set (num_token::OPENPAREN, null_token)
86           Операция — ++state_._paren_count
87           Вызывает read_options (state_)
88           Выходит из ближайшего цикла или switch — break;
89         Ветка ')'
90           Операция — --state_._paren_count
92           Если (state_._paren_count < 0)
94             Объявляет — std::ostringstream ss_;
96             Операция — ss_ << "Number of open parenthesis < 0 at index " << state_.index () - 1 << '.'
98             Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
101           Вызывает token_.set (num_token::CLOSEPAREN, null_token)
103           Если (!state_._flags_stack.empty ())
105             Записывает в state_._flags значение state_._flags_stack.top ()
106             Вызывает state_._flags_stack.pop ()
108           Выходит из ближайшего цикла или switch — break;
109         Ветка '?'
110           Если (!state_.eos () && *state_._curr == '?')
112             Вызывает token_.set (num_token::AOPT, null_token)
113             Вызывает state_.increment ()
115           Иначе
117             Вызывает token_.set (num_token::OPT, null_token)
120           Выходит из ближайшего цикла или switch — break;
121         Ветка '*'
122           Если (!state_.eos () && *state_._curr == '?')
124             Вызывает token_.set (num_token::AZEROORMORE, null_token)
125             Вызывает state_.increment ()
127           Иначе
129             Вызывает token_.set (num_token::ZEROORMORE, null_token)
132           Выходит из ближайшего цикла или switch — break;
133         Ветка '+'
134           Если (!state_.eos () && *state_._curr == '?')
136             Вызывает token_.set (num_token::AONEORMORE, null_token)
137             Вызывает state_.increment ()
139           Иначе
141             Вызывает token_.set (num_token::ONEORMORE, null_token)
144           Выходит из ближайшего цикла или switch — break;
145         Ветка '{'
146           Вызывает open_curly (state_, token_)
147           Выходит из ближайшего цикла или switch — break;
148         Ветка '|'
149           Вызывает token_.set (num_token::OR, null_token)
150           Выходит из ближайшего цикла или switch — break;
151         Ветка '^'
152           Если (state_._curr - 1 == state_._start)
154             Вызывает token_.set (num_token::CHARSET, bol_token)
155             Записывает в state_._seen_BOL_assertion значение true
157           Иначе
159             Вызывает create_charset_token (string (1, ch_), false, map_, token_)
163           Выходит из ближайшего цикла или switch — break;
164         Ветка '$'
165           Если (state_._curr == state_._end)
167             Вызывает token_.set (num_token::CHARSET, eol_token)
168             Записывает в state_._seen_EOL_assertion значение true
170           Иначе
172             Вызывает create_charset_token (string (1, ch_), false, map_, token_)
176           Выходит из ближайшего цикла или switch — break;
177         Ветка '.'
179           Объявляет — string dot_;
181           Если (state_._flags & dot_not_newline)
183             Записывает в dot_ значение '\n'
186           Вызывает create_charset_token (dot_, true, map_, token_)
187           Выходит из ближайшего цикла или switch — break;
189         Ветка '['
191           Вызывает charset (state_, map_, token_)
192           Выходит из ближайшего цикла или switch — break;
194         Ветка '/'
195           Выбрасывает исключение — throw runtime_error("Lookahead ('/') is not supported yet.");
196           Выходит из ближайшего цикла или switch — break;
197         Ветка default
198           Если ((state_._flags & icase) && (std::isupper (ch_, state_._locale) || std::islower (ch_, state_._locale)))
202             Объявляет — CharT upper_ = std::toupper (ch_, state_._locale);
203             Объявляет — CharT lower_ = std::tolower (ch_, state_._locale);
205             Объявляет — string str_ (1, upper_);
207             Обновляет str_ операцией += с lower_
208             Вызывает create_charset_token (str_, false, map_, token_)
210           Иначе
212             Вызывает create_charset_token (string (1, ch_), false, map_, token_)
216           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1751853"></a>

## boost::lexer::detail::basic_re_tokeniser::read_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser.hpp, строка 225 · function

```
void boost::lexer::detail::basic_re_tokeniser::read_options(state & state_)
```

AST · строки 225–291

```
227 Если (!state_.eos () && *state_._curr == '?')
229   Объявляет — CharT ch_ = 0;
230   Объявляет — bool eos_ = false;
231   Объявляет — bool negate_ = false;
233   Вызывает state_.increment ()
234   Записывает в eos_ значение state_.next (ch_)
235   Вызывает state_._flags_stack.push (state_._flags)
237   Цикл с условием — while (!eos_ && ch_ != ':')
239     Выбор ветви — switch (ch_)
241       Ветка '-'
242         Обновляет negate_ операцией ^= с 1
243         Выходит из ближайшего цикла или switch — break;
244       Ветка 'i'
245         Если (negate_)
247           Записывает в state_._flags значение static_cast<regex_flags> (state_._flags & ~icase)
250         Иначе
252           Записывает в state_._flags значение static_cast<regex_flags> (state_._flags | icase)
256         Записывает в negate_ значение false
257         Выходит из ближайшего цикла или switch — break;
258       Ветка 's'
259         Если (negate_)
261           Записывает в state_._flags значение static_cast<regex_flags> (state_._flags | dot_not_newline)
264         Иначе
266           Записывает в state_._flags значение static_cast<regex_flags> (state_._flags & ~dot_not_newline)
270         Записывает в negate_ значение false
271         Выходит из ближайшего цикла или switch — break;
272       Ветка default
274         Объявляет — std::ostringstream ss_;
276         Операция — ss_ << "Unknown option at index " << state_.index () - 1 << '.'
278         Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
282     Записывает в eos_ значение state_.next (ch_)
287 Иначе
287   Если (!state_._flags_stack.empty ())
289     Вызывает state_._flags_stack.push (state_._flags)
```

<a id="sym-1751854"></a>

## boost::lexer::detail::basic_re_tokeniser::escape

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser.hpp, строка 293 · function

```
void boost::lexer::detail::basic_re_tokeniser::escape(state & state_,token_map & map_,num_token & token_)
```

AST · строки 293–311

```
295 Объявляет — CharT ch_ = 0;
296 Объявляет — std::size_t str_len_ = 0;
297 Объявляет — const CharT *str_ = tokeniser_helper::escape_sequence (state_, ch_, str_len_);
300 Если (str_)
302   Объявляет — state state2_ (str_ + 1, str_ + str_len_, state_._flags, state_._locale);
305   Вызывает charset (state2_, map_, token_)
307 Иначе
309   Вызывает create_charset_token (string (1, ch_), false, map_, token_)
```

<a id="sym-1751855"></a>

## boost::lexer::detail::basic_re_tokeniser::charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser.hpp, строка 313 · function

```
void boost::lexer::detail::basic_re_tokeniser::charset(state & state_,token_map & map_,num_token & token_)
```

AST · строки 313–320

```
315 Объявляет — string chars_;
316 Объявляет — bool negated_ = false;
318 Вызывает tokeniser_helper::charset (state_, chars_, negated_)
319 Вызывает create_charset_token (chars_, negated_, map_, token_)
```

<a id="sym-1751856"></a>

## boost::lexer::detail::basic_re_tokeniser::create_charset_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser.hpp, строка 322 · function

```
void boost::lexer::detail::basic_re_tokeniser::create_charset_token(const string & charset_,const bool negated_,token_map & map_,num_token & token_)
```

AST · строки 322–344

```
325 Объявляет — std::size_t id_ = null_token;
326 Объявляет — string_token stok_ (negated_, charset_);
328 Вызывает stok_.remove_duplicates ()
329 Вызывает stok_.normalise ()
331 Объявляет — typename token_map::const_iterator iter_ = map_.find (stok_);
333 Если (iter_ == map_.end ())
335   Записывает в id_ значение map_.size ()
336   Вызывает map_.insert (token_pair (stok_, id_))
338 Иначе
340   Записывает в id_ значение iter_->second
343 Вызывает token_.set (num_token::CHARSET, id_)
```

<a id="sym-1751857"></a>

## boost::lexer::detail::basic_re_tokeniser::open_curly

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser.hpp, строка 346 · function

```
void boost::lexer::detail::basic_re_tokeniser::open_curly(state & state_,num_token & token_)
```

AST · строки 346–367

```
348 Если (state_.eos ())
350   Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "(missing '}').");
353 Иначе
353   Если (*state_._curr >= '0' && *state_._curr <= '9')
355     Вызывает repeat_n (state_, token_)
357     Если (!state_.eos () && *state_._curr == '?')
359       Записывает в token_._type значение num_token::AREPEATN
360       Вызывает state_.increment ()
363   Иначе
365     Вызывает macro (state_, token_)
```

<a id="sym-1751858"></a>

## boost::lexer::detail::basic_re_tokeniser::repeat_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser.hpp, строка 379 · function

```
void boost::lexer::detail::basic_re_tokeniser::repeat_n(state & state_,num_token & token_)
```

AST · строки 379–502

```
381 Объявляет — CharT ch_ = 0;
382 Объявляет — bool eos_ = state_.next (ch_);
384 Цикл с условием — while (!eos_ && ch_ >= '0' && ch_ <= '9')
386   Обновляет token_._min операцией *= с 10
387   Обновляет token_._min операцией += с ch_ - '0'
388   Записывает в eos_ значение state_.next (ch_)
391 Если (eos_)
393   Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "(missing '}').");
397 Объявляет — bool min_max_ = false;
398 Объявляет — bool repeatn_ = true;
400 Записывает в token_._comma значение ch_ == ','
402 Если (token_._comma)
404   Записывает в eos_ значение state_.next (ch_)
406   Если (eos_)
408     Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "(missing '}').");
412   Если (ch_ == '}')
415     Если (token_._min == 0)
417       Вызывает token_.set (num_token::ZEROORMORE, null_token)
418       Записывает в repeatn_ значение false
421     Иначе
421       Если (token_._min == 1)
423         Вызывает token_.set (num_token::ONEORMORE, null_token)
424         Записывает в repeatn_ значение false
427   Иначе
429     Если (ch_ < '0' || ch_ > '9')
431       Объявляет — std::ostringstream ss_;
433       Операция — ss_ << "Missing '}' at index " << state_.index () - 1 << '.'
435       Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
438     Записывает в min_max_ значение true
440     Тело цикла — do
442       Обновляет token_._max операцией *= с 10
443       Обновляет token_._max операцией += с ch_ - '0'
444       Записывает в eos_ значение state_.next (ch_)
440     Условие продолжения — (!eos_ && ch_ >= '0' && ch_ <= '9')
447     Если (eos_)
449       Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "(missing '}').");
454     Если (token_._min == 0 && token_._max == 1)
456       Вызывает token_.set (num_token::OPT, null_token)
457       Записывает в repeatn_ значение false
460     Иначе
460       Если (token_._min == token_._max)
462         Записывает в token_._comma значение false
463         Записывает в min_max_ значение false
464         Записывает в token_._max значение 0
469 Если (ch_ != '}')
471   Объявляет — std::ostringstream ss_;
473   Операция — ss_ << "Missing '}' at index " << state_.index () - 1 << '.'
474   Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
477 Если (repeatn_)
482   Если (token_._min == 0 && token_._max == 0)
484     Объявляет — std::ostringstream ss_;
486     Операция — ss_ << "Cannot have exactly zero repeats preceding index " << state_.index () << '.'
488     Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
491   Если (min_max_ && token_._max < token_._min)
493     Объявляет — std::ostringstream ss_;
495     Операция — ss_ << "Max less than min preceding index " << state_.index () << '.'
497     Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
500   Вызывает token_.set (num_token::REPEATN, null_token)
```

<a id="sym-1751859"></a>

## boost::lexer::detail::basic_re_tokeniser::macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser.hpp, строка 504 · function

```
void boost::lexer::detail::basic_re_tokeniser::macro(state & state_,num_token & token_)
```

AST · строки 504–568

```
506 Объявляет — CharT ch_ = 0;
507 Объявляет — bool eos_ = false;
508 Объявляет — const CharT *start_ = state_._curr;
510 Вызывает state_.next (ch_)
512 Если (ch_ != '_' && !(ch_ >= 'A' && ch_ <= 'Z') && !(ch_ >= 'a' && ch_ <= 'z'))
515   Объявляет — std::ostringstream ss_;
517   Операция — ss_ << "Invalid MACRO name at index " << state_.index () - 1 << '.'
519   Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
522 Тело цикла — do
524   Записывает в eos_ значение state_.next (ch_)
526   Если (eos_)
528     Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "(missing '}').");
522 Условие продолжения — (ch_ == '_' || ch_ == '-' || (ch_ >= 'A' && ch_ <= 'Z') || (ch_ >= 'a' && ch_ <= 'z') || (ch_ >= '0' && ch_ <= '9'))
534 Если (ch_ != '}')
536   Объявляет — std::ostringstream ss_;
538   Операция — ss_ << "Missing '}' at index " << state_.index () - 1 << '.'
539   Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
542 Объявляет — std::size_t len_ = state_._curr - 1 - start_;
544 Если (len_ > max_macro_len)
546   Объявляет — std::basic_stringstream<CharT> ss_;
547   Объявляет — std::ostringstream os_;
549   Операция — os_ << "MACRO name '"
551   Цикл с условием — while (len_)
553     Операция — os_ << ss_.narrow (*start_++, ' ')
554     Операция — --len_
557   Операция — os_ << "' too long."
558   Выбрасывает исключение — throw runtime_error (os_.str ());
561 Вызывает token_.set (num_token::MACRO, null_token)
564 Объявляет — using namespace std;
566 Вызывает memcpy (token_._macro, start_, len_ * sizeof (CharT))
567 Записывает в token_._macro[len_] значение 0
```

<a id="sym-1751860"></a>

## boost::lexer::detail::basic_re_tokeniser_helper::escape_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_helper.hpp, строка 29 · function

```
const CharT * boost::lexer::detail::basic_re_tokeniser_helper::escape_sequence(state & state_,CharT & ch_,std::size_t & str_len_)
```

AST · строки 29–52

```
32 Объявляет — bool eos_ = state_.eos ();
34 Если (eos_)
36   Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "following '\\'.");
40 Объявляет — const CharT *str_ = charset_shortcut (*state_._curr, str_len_);
42 Если (str_)
44   Вызывает state_.increment ()
46 Иначе
48   Записывает в ch_ значение chr (state_)
51 Возвращает str_
```

<a id="sym-1751861"></a>

## boost::lexer::detail::basic_re_tokeniser_helper::charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_helper.hpp, строка 55 · function

```
void boost::lexer::detail::basic_re_tokeniser_helper::charset(state & state_,string & chars_,bool & negated_)
```

AST · строки 55–163

```
57 Объявляет — CharT ch_ = 0;
58 Объявляет — bool eos_ = state_.next (ch_);
60 Если (eos_)
63   Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "following '['.");
67 Записывает в negated_ значение ch_ == '^'
69 Если (negated_)
71   Записывает в eos_ значение state_.next (ch_)
73   Если (eos_)
76     Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "following '^'.");
81 Объявляет — bool chset_ = false;
82 Объявляет — CharT prev_ = 0;
84 Цикл с условием — while (ch_ != ']')
86   Если (ch_ == '\\')
88     Объявляет — std::size_t str_len_ = 0;
89     Объявляет — const CharT *str_ = escape_sequence (state_, prev_, str_len_);
91     Записывает в chset_ значение str_ != 0
93     Если (chset_)
95       Объявляет — state temp_state_ (str_ + 1, str_ + str_len_, state_._flags, state_._locale);
97       Объявляет — string temp_chars_;
98       Объявляет — bool temp_negated_ = false;
100       Вызывает charset (temp_state_, temp_chars_, temp_negated_)
102       Если (negated_ != temp_negated_)
104         Объявляет — std::ostringstream ss_;
106         Операция — ss_ << "Mismatch in charset negation preceding " "index " << state_.index () << '.'
108         Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
111       Обновляет chars_ операцией += с temp_chars_
120   Иначе
122     Записывает в chset_ значение false
123     Записывает в prev_ значение ch_
126   Записывает в eos_ значение state_.next (ch_)
129   Если (eos_)
132     Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "(missing ']').");
136   Если (ch_ == '-')
138     Вызывает charset_range (chset_, state_, eos_, ch_, prev_, chars_)
140   Иначе
140     Если (!chset_)
142       Если ((state_._flags & icase) && (std::isupper (prev_, state_._locale) || std::islower (prev_, state_._locale)))
146         Объявляет — CharT upper_ = std::toupper (prev_, state_._locale);
147         Объявляет — CharT lower_ = std::tolower (prev_, state_._locale);
149         Обновляет chars_ операцией += с upper_
150         Обновляет chars_ операцией += с lower_
152       Иначе
154         Обновляет chars_ операцией += с prev_
159 Если (!negated_ && chars_.empty ())
161   Выбрасывает исключение — throw runtime_error ("Empty charsets not allowed.");
```

<a id="sym-1751862"></a>

## boost::lexer::detail::basic_re_tokeniser_helper::chr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_helper.hpp, строка 165 · function

```
CharT boost::lexer::detail::basic_re_tokeniser_helper::chr(state & state_)
```

AST · строки 165–227

```
167 Объявляет — CharT ch_ = 0;
170 Выбор ветви — switch (*state_._curr)
172   Ветка '0'
173   Ветка '1'
174   Ветка '2'
175   Ветка '3'
176   Ветка '4'
177   Ветка '5'
178   Ветка '6'
179   Ветка '7'
180     Записывает в ch_ значение decode_octal (state_)
181     Выходит из ближайшего цикла или switch — break;
182   Ветка 'a'
183     Записывает в ch_ значение '\a'
184     Вызывает state_.increment ()
185     Выходит из ближайшего цикла или switch — break;
186   Ветка 'b'
187     Записывает в ch_ значение '\b'
188     Вызывает state_.increment ()
189     Выходит из ближайшего цикла или switch — break;
190   Ветка 'c'
191     Записывает в ch_ значение decode_control_char (state_)
192     Выходит из ближайшего цикла или switch — break;
193   Ветка 'e'
194     Записывает в ch_ значение 27
195     Вызывает state_.increment ()
196     Выходит из ближайшего цикла или switch — break;
197   Ветка 'f'
198     Записывает в ch_ значение '\f'
199     Вызывает state_.increment ()
200     Выходит из ближайшего цикла или switch — break;
201   Ветка 'n'
202     Записывает в ch_ значение '\n'
203     Вызывает state_.increment ()
204     Выходит из ближайшего цикла или switch — break;
205   Ветка 'r'
206     Записывает в ch_ значение '\r'
207     Вызывает state_.increment ()
208     Выходит из ближайшего цикла или switch — break;
209   Ветка 't'
210     Записывает в ch_ значение '\t'
211     Вызывает state_.increment ()
212     Выходит из ближайшего цикла или switch — break;
213   Ветка 'v'
214     Записывает в ch_ значение '\v'
215     Вызывает state_.increment ()
216     Выходит из ближайшего цикла или switch — break;
217   Ветка 'x'
218     Записывает в ch_ значение decode_hex (state_)
219     Выходит из ближайшего цикла или switch — break;
220   Ветка default
221     Записывает в ch_ значение *state_._curr
222     Вызывает state_.increment ()
223     Выходит из ближайшего цикла или switch — break;
226 Возвращает ch_
```

<a id="sym-1751863"></a>

## boost::lexer::detail::basic_re_tokeniser_helper::charset_shortcut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_helper.hpp, строка 230 · function

```
const char * boost::lexer::detail::basic_re_tokeniser_helper::charset_shortcut(const char ch_,std::size_t & str_len_)
```

AST · строки 230–270

```
233 Объявляет — const char *str_ = 0;
235 Выбор ветви — switch (ch_)
237   Ветка 'd'
238     Записывает в str_ значение "[0-9]"
239     Выходит из ближайшего цикла или switch — break;
240   Ветка 'D'
241     Записывает в str_ значение "[^0-9]"
242     Выходит из ближайшего цикла или switch — break;
243   Ветка 's'
244     Записывает в str_ значение "[ \t\n\r\f\v]"
245     Выходит из ближайшего цикла или switch — break;
246   Ветка 'S'
247     Записывает в str_ значение "[^ \t\n\r\f\v]"
248     Выходит из ближайшего цикла или switch — break;
249   Ветка 'w'
250     Записывает в str_ значение "[_0-9A-Za-z]"
251     Выходит из ближайшего цикла или switch — break;
252   Ветка 'W'
253     Записывает в str_ значение "[^_0-9A-Za-z]"
254     Выходит из ближайшего цикла или switch — break;
257 Если (str_)
260   Объявляет — using namespace std;
262   Записывает в str_len_ значение strlen (str_)
264 Иначе
266   Записывает в str_len_ значение 0
269 Возвращает str_
```

<a id="sym-1751864"></a>

## boost::lexer::detail::basic_re_tokeniser_helper::charset_shortcut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_helper.hpp, строка 272 · function

```
const wchar_t * boost::lexer::detail::basic_re_tokeniser_helper::charset_shortcut(const wchar_t ch_,std::size_t & str_len_)
```

AST · строки 272–312

```
275 Объявляет — const wchar_t *str_ = 0;
277 Выбор ветви — switch (ch_)
279   Ветка 'd'
280     Записывает в str_ значение L"[0-9]"
281     Выходит из ближайшего цикла или switch — break;
282   Ветка 'D'
283     Записывает в str_ значение L"[^0-9]"
284     Выходит из ближайшего цикла или switch — break;
285   Ветка 's'
286     Записывает в str_ значение L"[ \t\n\r\f\v]"
287     Выходит из ближайшего цикла или switch — break;
288   Ветка 'S'
289     Записывает в str_ значение L"[^ \t\n\r\f\v]"
290     Выходит из ближайшего цикла или switch — break;
291   Ветка 'w'
292     Записывает в str_ значение L"[_0-9A-Za-z]"
293     Выходит из ближайшего цикла или switch — break;
294   Ветка 'W'
295     Записывает в str_ значение L"[^_0-9A-Za-z]"
296     Выходит из ближайшего цикла или switch — break;
299 Если (str_)
302   Объявляет — using namespace std;
304   Записывает в str_len_ значение wcslen (str_)
306 Иначе
308   Записывает в str_len_ значение 0
311 Возвращает str_
```

<a id="sym-1751865"></a>

## boost::lexer::detail::basic_re_tokeniser_helper::decode_octal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_helper.hpp, строка 314 · function

```
CharT boost::lexer::detail::basic_re_tokeniser_helper::decode_octal(state & state_)
```

AST · строки 314–341

```
316 Объявляет — std::size_t accumulator_ = 0;
317 Объявляет — CharT ch_ = *state_._curr;
318 Объявляет — unsigned short count_ = 3;
319 Объявляет — bool eos_ = false;
321 Цикл — for (;;)
323   Обновляет accumulator_ операцией *= с 8
324   Обновляет accumulator_ операцией += с ch_ - '0'
325   Операция — --count_
326   Вызывает state_.increment ()
327   Записывает в eos_ значение state_.eos ()
329   Если (!count_ || eos_)
329     Выходит из ближайшего цикла или switch — break;
331   Записывает в ch_ значение *state_._curr
334   Если (ch_ < '0' || ch_ > '7')
336     Выходит из ближайшего цикла или switch — break;
340 Возвращает static_cast<CharT> (accumulator_)
```

<a id="sym-1751866"></a>

## boost::lexer::detail::basic_re_tokeniser_helper::decode_control_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_helper.hpp, строка 343 · function

```
CharT boost::lexer::detail::basic_re_tokeniser_helper::decode_control_char(state & state_)
```

AST · строки 343–382

```
346 Вызывает state_.increment ()
348 Объявляет — CharT ch_ = 0;
349 Объявляет — bool eos_ = state_.next (ch_);
351 Если (eos_)
354   Выбрасывает исключение — throw runtime_error ("Unexpected end of regex following \\c.");
356 Иначе
358   Если (ch_ >= 'a' && ch_ <= 'z')
360     Обновляет ch_ операцией -= с 'a' - 1
362   Иначе
362     Если (ch_ >= 'A' && ch_ <= 'Z')
364       Обновляет ch_ операцией -= с 'A' - 1
366     Иначе
366       Если (ch_ == '@')
369         Записывает в ch_ значение 0
371       Иначе
373         Объявляет — std::ostringstream ss_;
375         Операция — ss_ << "Invalid control char at index " << state_.index () - 1 << '.'
377         Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
381 Возвращает ch_
```

<a id="sym-1751867"></a>

## boost::lexer::detail::basic_re_tokeniser_helper::decode_hex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_helper.hpp, строка 384 · function

```
CharT boost::lexer::detail::basic_re_tokeniser_helper::decode_hex(state & state_)
```

AST · строки 384–447

```
387 Вызывает state_.increment ()
389 Объявляет — CharT ch_ = 0;
390 Объявляет — bool eos_ = state_.next (ch_);
392 Если (eos_)
395   Выбрасывает исключение — throw runtime_error ("Unexpected end of regex following \\x.");
398 Если (!((ch_ >= '0' && ch_ <= '9') || (ch_ >= 'a' && ch_ <= 'f') || (ch_ >= 'A' && ch_ <= 'F')))
401   Объявляет — std::ostringstream ss_;
403   Операция — ss_ << "Illegal char following \\x at index " << state_.index () - 1 << '.'
405   Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
408 Объявляет — std::size_t hex_ = 0;
410 Тело цикла — do
412   Обновляет hex_ операцией *= с 16
414   Если (ch_ >= '0' && ch_ <= '9')
416     Обновляет hex_ операцией += с ch_ - '0'
418   Иначе
418     Если (ch_ >= 'a' && ch_ <= 'f')
420       Обновляет hex_ операцией += с 10 + (ch_ - 'a')
422     Иначе
424       Обновляет hex_ операцией += с 10 + (ch_ - 'A')
427   Записывает в eos_ значение state_.eos ()
429   Если (!eos_)
431     Записывает в ch_ значение *state_._curr
434     Если (((ch_ >= '0' && ch_ <= '9') || (ch_ >= 'a' && ch_ <= 'f') || (ch_ >= 'A' && ch_ <= 'F')))
437       Вызывает state_.increment ()
439     Иначе
441       Записывает в eos_ значение true
410 Условие продолжения — (!eos_)
446 Возвращает static_cast<CharT> (hex_)
```

<a id="sym-1751868"></a>

## boost::lexer::detail::basic_re_tokeniser_helper::charset_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_helper.hpp, строка 449 · function

```
void boost::lexer::detail::basic_re_tokeniser_helper::charset_range(const bool chset_,state & state_,bool & eos_,CharT & ch_,const CharT prev_,string & chars_)
```

AST · строки 449–544

```
452 Если (chset_)
454   Объявляет — std::ostringstream ss_;
456   Операция — ss_ << "Charset cannot form start of range preceding " "index " << state_.index () - 1 << '.'
458   Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
461 Записывает в eos_ значение state_.next (ch_)
463 Если (eos_)
466   Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "following '-'.");
470 Объявляет — CharT curr_ = 0;
472 Если (ch_ == '\\')
474   Объявляет — std::size_t str_len_ = 0;
476   Если (escape_sequence (state_, curr_, str_len_))
478     Объявляет — std::ostringstream ss_;
480     Операция — ss_ << "Charset cannot form end of range preceding index " << state_.index () << '.'
482     Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
495 Иначе
497   Записывает в curr_ значение ch_
500 Записывает в eos_ значение state_.next (ch_)
503 Если (eos_)
506   Выбрасывает исключение — throw runtime_error ("Unexpected end of regex " "(missing ']').");
510 Объявляет — std::size_t start_ = static_cast<typename Traits::index_type> (prev_);
511 Объявляет — std::size_t end_ = static_cast<typename Traits::index_type> (curr_);
514 Если (end_ < start_)
516   Объявляет — std::ostringstream ss_;
518   Операция — ss_ << "Invalid range in charset preceding index " << state_.index () - 1 << '.'
520   Выбрасывает исключение — throw runtime_error (ss_.str ().c_str ());
523 Вызывает chars_.reserve (chars_.size () + (end_ + 1 - start_))
525 Цикл — for (; start_ <= end_; ++start_)
527   Объявляет — CharT ch_i = static_cast<CharT> (start_);
529   Если ((state_._flags & icase) && (std::isupper (ch_i, state_._locale) || std::islower (ch_i, state_._locale)))
533     Объявляет — CharT upper_ = std::toupper (ch_i, state_._locale);
534     Объявляет — CharT lower_ = std::tolower (ch_i, state_._locale);
536     Обновляет chars_ операцией += с (upper_)
537     Обновляет chars_ операцией += с (lower_)
539   Иначе
541     Обновляет chars_ операцией += с (ch_i)
```

<a id="sym-1751869"></a>

## boost::lexer::detail::basic_re_tokeniser_state::basic_re_tokeniser_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_state.hpp, строка 34 · function

```
boost::lexer::detail::basic_re_tokeniser_state::basic_re_tokeniser_state(const CharT * start_,const CharT * const end_,const regex_flags flags_,const std::locale locale_)
```

AST · строки 34–46

```
35 Инициализирует — : _start (start_), _end (end_), _curr (start_), _flags (flags_), _locale (locale_), _paren_count (0), _in_string (false), _seen_BOL_assertion (false), _seen_EOL_assertion (false)
45 Пустое тело функции.
```

<a id="sym-1751870"></a>

## boost::lexer::detail::basic_re_tokeniser_state::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_state.hpp, строка 49 · function

```
const basic_re_tokeniser_state & boost::lexer::detail::basic_re_tokeniser_state::operator =(const basic_re_tokeniser_state & rhs_)
```

Границы Ctags · строки 49–62

```
52 Записывает в _start значение rhs_._start
53 Записывает в _end значение rhs_._end
54 Записывает в _curr значение rhs_._curr
55 Записывает в _flags значение rhs_._flags
56 Записывает в _locale значение rhs_._locale
57 Записывает в _paren_count значение rhs_._paren_count
58 Записывает в _in_string значение rhs_._in_string
59 Записывает в _seen_BOL_assertion значение rhs_._seen_BOL_assertion
60 Записывает в _seen_EOL_assertion значение rhs_._seen_EOL_assertion
61 Возвращает this
```

<a id="sym-1751871"></a>

## boost::lexer::detail::basic_re_tokeniser_state::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_state.hpp, строка 64 · function

```
bool boost::lexer::detail::basic_re_tokeniser_state::next(CharT & ch_)
```

AST · строки 64–77

```
66 Если (_curr >= _end)
68   Записывает в ch_ значение 0
69   Возвращает true
71 Иначе
73   Записывает в ch_ значение *_curr
74   Вызывает increment ()
75   Возвращает false
```

<a id="sym-1751872"></a>

## boost::lexer::detail::basic_re_tokeniser_state::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_state.hpp, строка 79 · function

```
void boost::lexer::detail::basic_re_tokeniser_state::increment()
```

AST · строки 79–82

```
81 Операция — ++_curr
```

<a id="sym-1751873"></a>

## boost::lexer::detail::basic_re_tokeniser_state::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_state.hpp, строка 84 · function

```
std::size_t boost::lexer::detail::basic_re_tokeniser_state::index()
```

AST · строки 84–87

```
86 Возвращает _curr - _start
```

<a id="sym-1751874"></a>

## boost::lexer::detail::basic_re_tokeniser_state::eos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tokeniser/re_tokeniser_state.hpp, строка 89 · function

```
bool boost::lexer::detail::basic_re_tokeniser_state::eos()
```

Результат определяет оператор >= для левого операнда _curr и правого операнда _end.

AST · строки 89–92

```
91 Возвращает _curr >= _end
```

<a id="sym-1751875"></a>

## boost::lexer::detail::end_node::end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/end_node.hpp, строка 21 · function

```
boost::lexer::detail::end_node::end_node(const std::size_t id_,const std::size_t unique_id_,const std::size_t lexer_state_)
```

AST · строки 21–30

```
22 Инициализирует — : node (false), _id (id_), _unique_id (unique_id_), _lexer_state (lexer_state_)
28 Вызывает node::_firstpos.push_back (this)
29 Вызывает node::_lastpos.push_back (this)
```

<a id="sym-1751876"></a>

## boost::lexer::detail::end_node::~end_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/end_node.hpp, строка 32 · function

```
boost::lexer::detail::end_node::~end_node()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1751877"></a>

## boost::lexer::detail::end_node::what_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/end_node.hpp, строка 36 · function

```
type boost::lexer::detail::end_node::what_type() const
```

AST · строки 36–39

```
38 Возвращает END
```

<a id="sym-1751878"></a>

## boost::lexer::detail::end_node::traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/end_node.hpp, строка 41 · function

```
bool boost::lexer::detail::end_node::traverse(const_node_stack &,bool_stack &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–45

```
44 Возвращает false
```

<a id="sym-1751879"></a>

## boost::lexer::detail::end_node::followpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/end_node.hpp, строка 47 · function

```
const node_vector & boost::lexer::detail::end_node::followpos() const
```

Границы Ctags · строки 47–51

```
50 Возвращает _followpos
```

<a id="sym-1751880"></a>

## boost::lexer::detail::end_node::end_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/end_node.hpp, строка 53 · function

```
bool boost::lexer::detail::end_node::end_state() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–56

```
55 Возвращает true
```

<a id="sym-1751881"></a>

## boost::lexer::detail::end_node::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/end_node.hpp, строка 58 · function

```
std::size_t boost::lexer::detail::end_node::id() const
```

AST · строки 58–61

```
60 Возвращает _id
```

<a id="sym-1751882"></a>

## boost::lexer::detail::end_node::unique_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/end_node.hpp, строка 63 · function

```
std::size_t boost::lexer::detail::end_node::unique_id() const
```

AST · строки 63–66

```
65 Возвращает _unique_id
```

<a id="sym-1751883"></a>

## boost::lexer::detail::end_node::lexer_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/end_node.hpp, строка 68 · function

```
std::size_t boost::lexer::detail::end_node::lexer_state() const
```

AST · строки 68–71

```
70 Возвращает _lexer_state
```

<a id="sym-1751884"></a>

## boost::lexer::detail::end_node::copy_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/end_node.hpp, строка 79 · function

```
void boost::lexer::detail::end_node::copy_node(node_ptr_vector &,node_stack &,bool_stack &,bool &) const
```

AST · строки 79–84

```
82 Пустое тело функции.
```

<a id="sym-1751885"></a>

## boost::lexer::detail::iteration_node::iteration_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/iteration_node.hpp, строка 20 · function

```
boost::lexer::detail::iteration_node::iteration_node(node * next_,const bool greedy_)
```

AST · строки 20–42

```
20 Инициализирует — : node (true), _next (next_), _greedy (greedy_)
25 Объявляет — node_vector::iterator iter_;
26 Объявляет — node_vector::iterator end_;
28 Вызывает _next->append_firstpos (_firstpos)
29 Вызывает _next->append_lastpos (_lastpos)
31 Цикл — for (iter_ = _lastpos.begin (), end_ = _lastpos.end (); iter_ != end_; ++iter_)
34   Вызывает (*iter_)->append_followpos (_firstpos)
37 Цикл — for (iter_ = _firstpos.begin (), end_ = _firstpos.end (); iter_ != end_; ++iter_)
40   Вызывает (*iter_)->greedy (greedy_)
```

<a id="sym-1751886"></a>

## boost::lexer::detail::iteration_node::~iteration_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/iteration_node.hpp, строка 44 · function

```
boost::lexer::detail::iteration_node::~iteration_node()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1751887"></a>

## boost::lexer::detail::iteration_node::what_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/iteration_node.hpp, строка 48 · function

```
type boost::lexer::detail::iteration_node::what_type() const
```

AST · строки 48–51

```
50 Возвращает ITERATION
```

<a id="sym-1751888"></a>

## boost::lexer::detail::iteration_node::traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/iteration_node.hpp, строка 53 · function

```
bool boost::lexer::detail::iteration_node::traverse(const_node_stack & node_stack_,bool_stack & perform_op_stack_) const
```

AST · строки 53–59

```
56 Вызывает perform_op_stack_.push (true)
57 Вызывает node_stack_.push (_next)
58 Возвращает true
```

<a id="sym-1751889"></a>

## boost::lexer::detail::iteration_node::copy_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/iteration_node.hpp, строка 66 · function

```
void boost::lexer::detail::iteration_node::copy_node(node_ptr_vector & node_ptr_vector_,node_stack & new_node_stack_,bool_stack & perform_op_stack_,bool & down_) const
```

AST · строки 66–84

```
70 Если (perform_op_stack_.top ())
72   Объявляет — node *ptr_ = new_node_stack_.top ();
74   Вызывает node_ptr_vector_->push_back (static_cast<iteration_node *>(0))
75   Записывает в node_ptr_vector_->back () значение new iteration_node (ptr_, _greedy)
76   Записывает в new_node_stack_.top () значение node_ptr_vector_->back ()
78 Иначе
80   Записывает в down_ значение true
83 Вызывает perform_op_stack_.pop ()
```

<a id="sym-1751890"></a>

## boost::lexer::detail::leaf_node::leaf_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/leaf_node.hpp, строка 22 · function

```
boost::lexer::detail::leaf_node::leaf_node(const std::size_t token_,const bool greedy_)
```

AST · строки 22–33

```
22 Инициализирует — : node (token_ == null_token), _token (token_), _set_greedy (!greedy_), _greedy (greedy_)
28 Если (!_nullable)
30   Вызывает _firstpos.push_back (this)
31   Вызывает _lastpos.push_back (this)
```

<a id="sym-1751891"></a>

## boost::lexer::detail::leaf_node::~leaf_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/leaf_node.hpp, строка 35 · function

```
boost::lexer::detail::leaf_node::~leaf_node()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1751892"></a>

## boost::lexer::detail::leaf_node::append_followpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/leaf_node.hpp, строка 39 · function

```
void boost::lexer::detail::leaf_node::append_followpos(const node_vector & followpos_)
```

AST · строки 39–46

```
41 Цикл — for (node_vector::const_iterator iter_ = followpos_.begin (), end_ = followpos_.end (); iter_ != end_; ++iter_)
44   Вызывает _followpos.push_back (*iter_)
```

<a id="sym-1751893"></a>

## boost::lexer::detail::leaf_node::what_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/leaf_node.hpp, строка 48 · function

```
type boost::lexer::detail::leaf_node::what_type() const
```

AST · строки 48–51

```
50 Возвращает LEAF
```

<a id="sym-1751894"></a>

## boost::lexer::detail::leaf_node::traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/leaf_node.hpp, строка 53 · function

```
bool boost::lexer::detail::leaf_node::traverse(const_node_stack &,bool_stack &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–57

```
56 Возвращает false
```

<a id="sym-1751895"></a>

## boost::lexer::detail::leaf_node::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/leaf_node.hpp, строка 59 · function

```
std::size_t boost::lexer::detail::leaf_node::token() const
```

AST · строки 59–62

```
61 Возвращает _token
```

<a id="sym-1751896"></a>

## boost::lexer::detail::leaf_node::greedy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/leaf_node.hpp, строка 64 · function

```
void boost::lexer::detail::leaf_node::greedy(const bool greedy_)
```

AST · строки 64–71

```
66 Если (!_set_greedy)
68   Записывает в _greedy значение greedy_
69   Записывает в _set_greedy значение true
```

<a id="sym-1751897"></a>

## boost::lexer::detail::leaf_node::greedy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/leaf_node.hpp, строка 73 · function

```
bool boost::lexer::detail::leaf_node::greedy() const
```

AST · строки 73–76

```
75 Возвращает _greedy
```

<a id="sym-1751898"></a>

## boost::lexer::detail::leaf_node::followpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/leaf_node.hpp, строка 78 · function

```
const node_vector & boost::lexer::detail::leaf_node::followpos() const
```

Границы Ctags · строки 78–81

```
80 Возвращает _followpos
```

<a id="sym-1751899"></a>

## boost::lexer::detail::leaf_node::followpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/leaf_node.hpp, строка 83 · function

```
node_vector & boost::lexer::detail::leaf_node::followpos()
```

Границы Ctags · строки 83–86

```
85 Возвращает _followpos
```

<a id="sym-1751900"></a>

## boost::lexer::detail::leaf_node::copy_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/leaf_node.hpp, строка 94 · function

```
void boost::lexer::detail::leaf_node::copy_node(node_ptr_vector & node_ptr_vector_,node_stack & new_node_stack_,bool_stack &,bool &) const
```

AST · строки 94–101

```
98 Вызывает node_ptr_vector_->push_back (static_cast<leaf_node *>(0))
99 Записывает в node_ptr_vector_->back () значение new leaf_node (_token, _greedy)
100 Вызывает new_node_stack_.push (node_ptr_vector_->back ())
```

<a id="sym-1751901"></a>

## boost::lexer::detail::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 34 · function

```
boost::lexer::detail::node::node()
```

AST · строки 34–37

```
34 Инициализирует — : _nullable (false)
36 Пустое тело функции.
```

<a id="sym-1751902"></a>

## boost::lexer::detail::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 39 · function

```
boost::lexer::detail::node::node(const bool nullable_)
```

AST · строки 39–42

```
39 Инициализирует — : _nullable (nullable_)
41 Пустое тело функции.
```

<a id="sym-1751903"></a>

## boost::lexer::detail::node::~node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 44 · function

```
boost::lexer::detail::node::~node()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1751904"></a>

## boost::lexer::detail::node::nullable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 48 · function

```
bool boost::lexer::detail::node::nullable() const
```

AST · строки 48–51

```
50 Возвращает _nullable
```

<a id="sym-1751905"></a>

## boost::lexer::detail::node::append_firstpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 53 · function

```
void boost::lexer::detail::node::append_firstpos(node_vector & firstpos_) const
```

AST · строки 53–57

```
55 Вызывает firstpos_.insert (firstpos_.end (), _firstpos.begin (), _firstpos.end ())
```

<a id="sym-1751906"></a>

## boost::lexer::detail::node::append_lastpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 59 · function

```
void boost::lexer::detail::node::append_lastpos(node_vector & lastpos_) const
```

AST · строки 59–63

```
61 Вызывает lastpos_.insert (lastpos_.end (), _lastpos.begin (), _lastpos.end ())
```

<a id="sym-1751907"></a>

## boost::lexer::detail::node::append_followpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 65 · function

```
void boost::lexer::detail::node::append_followpos(const node_vector &)
```

AST · строки 65–68

```
67 Выбрасывает исключение — throw runtime_error ("Internal error node::append_followpos()");
```

<a id="sym-1751908"></a>

## boost::lexer::detail::node::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 70 · function

```
node * boost::lexer::detail::node::copy(node_ptr_vector & node_ptr_vector_) const
```

AST · строки 70–103

```
72 Объявляет — node *new_root_ = 0;
73 Объявляет — const_node_stack node_stack_;
74 Объявляет — bool_stack perform_op_stack_;
75 Объявляет — bool down_ = true;
76 Объявляет — node_stack new_node_stack_;
78 Вызывает node_stack_.push (this)
80 Цикл с условием — while (!node_stack_.empty ())
82   Цикл с условием — while (down_)
84     Записывает в down_ значение node_stack_.top ()->traverse (node_stack_, perform_op_stack_)
88   Цикл с условием — while (!down_ && !node_stack_.empty ())
90     Объявляет — const node *top_ = node_stack_.top ();
92     Вызывает top_->copy_node (node_ptr_vector_, new_node_stack_, perform_op_stack_, down_)
95     Если (!down_)
95       Вызывает node_stack_.pop ()
99 Вызывает BOOST_ASSERT(new_node_stack_.size () == 1)
100 Записывает в new_root_ значение new_node_stack_.top ()
101 Вызывает new_node_stack_.pop ()
102 Возвращает new_root_
```

<a id="sym-1751909"></a>

## boost::lexer::detail::node::what_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 105 · prototype

```
type boost::lexer::detail::node::what_type() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1751910"></a>

## boost::lexer::detail::node::traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 107 · prototype

```
bool boost::lexer::detail::node::traverse(const_node_stack & node_stack_,bool_stack & perform_op_stack_) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1751911"></a>

## boost::lexer::detail::node::firstpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 110 · function

```
node_vector & boost::lexer::detail::node::firstpos()
```

Границы Ctags · строки 110–113

```
112 Возвращает _firstpos
```

<a id="sym-1751912"></a>

## boost::lexer::detail::node::firstpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 115 · function

```
const node_vector & boost::lexer::detail::node::firstpos() const
```

Границы Ctags · строки 115–118

```
117 Возвращает _firstpos
```

<a id="sym-1751913"></a>

## boost::lexer::detail::node::lastpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 121 · function

```
node_vector & boost::lexer::detail::node::lastpos()
```

Границы Ctags · строки 121–124

```
123 Возвращает _lastpos
```

<a id="sym-1751914"></a>

## boost::lexer::detail::node::end_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 126 · function

```
bool boost::lexer::detail::node::end_state() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–129

```
128 Возвращает false
```

<a id="sym-1751915"></a>

## boost::lexer::detail::node::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 131 · function

```
std::size_t boost::lexer::detail::node::id() const
```

AST · строки 131–134

```
133 Выбрасывает исключение — throw runtime_error ("Internal error node::id()");
```

<a id="sym-1751916"></a>

## boost::lexer::detail::node::unique_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 136 · function

```
std::size_t boost::lexer::detail::node::unique_id() const
```

AST · строки 136–139

```
138 Выбрасывает исключение — throw runtime_error ("Internal error node::unique_id()");
```

<a id="sym-1751917"></a>

## boost::lexer::detail::node::lexer_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 141 · function

```
std::size_t boost::lexer::detail::node::lexer_state() const
```

AST · строки 141–144

```
143 Выбрасывает исключение — throw runtime_error ("Internal error node::state()");
```

<a id="sym-1751918"></a>

## boost::lexer::detail::node::token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 146 · function

```
std::size_t boost::lexer::detail::node::token() const
```

AST · строки 146–149

```
148 Выбрасывает исключение — throw runtime_error ("Internal error node::token()");
```

<a id="sym-1751919"></a>

## boost::lexer::detail::node::greedy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 151 · function

```
void boost::lexer::detail::node::greedy(const bool)
```

AST · строки 151–154

```
153 Выбрасывает исключение — throw runtime_error ("Internal error node::token(bool)");
```

<a id="sym-1751920"></a>

## boost::lexer::detail::node::greedy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 156 · function

```
bool boost::lexer::detail::node::greedy() const
```

AST · строки 156–159

```
158 Выбрасывает исключение — throw runtime_error ("Internal error node::token()");
```

<a id="sym-1751921"></a>

## boost::lexer::detail::node::followpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 161 · function

```
const node_vector & boost::lexer::detail::node::followpos() const
```

Границы Ctags · строки 161–164

```
163 Выбрасывает исключение — throw runtime_error ("Internal error node::followpos()");
```

<a id="sym-1751922"></a>

## boost::lexer::detail::node::followpos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 166 · function

```
node_vector & boost::lexer::detail::node::followpos()
```

Границы Ctags · строки 166–169

```
168 Выбрасывает исключение — throw runtime_error ("Internal error node::followpos()");
```

<a id="sym-1751923"></a>

## boost::lexer::detail::node::copy_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 176 · prototype

```
void boost::lexer::detail::node::copy_node(node_ptr_vector & node_ptr_vector_,node_stack & new_node_stack_,bool_stack & perform_op_stack_,bool & down_) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1751924"></a>

## boost::lexer::detail::node::node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 181 · prototype

```
boost::lexer::detail::node::node(node const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1751925"></a>

## boost::lexer::detail::node::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/node.hpp, строка 182 · prototype

```
node & boost::lexer::detail::node::operator =(node const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1751926"></a>

## boost::lexer::detail::selection_node::selection_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/selection_node.hpp, строка 20 · function

```
boost::lexer::detail::selection_node::selection_node(node * left_,node * right_)
```

AST · строки 20–29

```
20 Инициализирует — : node (left_->nullable () || right_->nullable ()), _left (left_), _right (right_)
25 Вызывает _left->append_firstpos (_firstpos)
26 Вызывает _right->append_firstpos (_firstpos)
27 Вызывает _left->append_lastpos (_lastpos)
28 Вызывает _right->append_lastpos (_lastpos)
```

<a id="sym-1751927"></a>

## boost::lexer::detail::selection_node::~selection_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/selection_node.hpp, строка 31 · function

```
boost::lexer::detail::selection_node::~selection_node()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1751928"></a>

## boost::lexer::detail::selection_node::what_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/selection_node.hpp, строка 35 · function

```
type boost::lexer::detail::selection_node::what_type() const
```

AST · строки 35–38

```
37 Возвращает SELECTION
```

<a id="sym-1751929"></a>

## boost::lexer::detail::selection_node::traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/selection_node.hpp, строка 40 · function

```
bool boost::lexer::detail::selection_node::traverse(const_node_stack & node_stack_,bool_stack & perform_op_stack_) const
```

AST · строки 40–59

```
43 Вызывает perform_op_stack_.push (true)
45 Выбор ветви — switch (_right->what_type ())
47   Ветка SEQUENCE
48   Ветка SELECTION
49   Ветка ITERATION
50     Вызывает perform_op_stack_.push (false)
51     Выходит из ближайшего цикла или switch — break;
52   Ветка default
53     Выходит из ближайшего цикла или switch — break;
56 Вызывает node_stack_.push (_right)
57 Вызывает node_stack_.push (_left)
58 Возвращает true
```

<a id="sym-1751930"></a>

## boost::lexer::detail::selection_node::copy_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/selection_node.hpp, строка 66 · function

```
void boost::lexer::detail::selection_node::copy_node(node_ptr_vector & node_ptr_vector_,node_stack & new_node_stack_,bool_stack & perform_op_stack_,bool & down_) const
```

AST · строки 66–88

```
70 Если (perform_op_stack_.top ())
72   Объявляет — node *rhs_ = new_node_stack_.top ();
74   Вызывает new_node_stack_.pop ()
76   Объявляет — node *lhs_ = new_node_stack_.top ();
78   Вызывает node_ptr_vector_->push_back (static_cast<selection_node *>(0))
79   Записывает в node_ptr_vector_->back () значение new selection_node (lhs_, rhs_)
80   Записывает в new_node_stack_.top () значение node_ptr_vector_->back ()
82 Иначе
84   Записывает в down_ значение true
87 Вызывает perform_op_stack_.pop ()
```

<a id="sym-1751931"></a>

## boost::lexer::detail::sequence_node::sequence_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/sequence_node.hpp, строка 20 · function

```
boost::lexer::detail::sequence_node::sequence_node(node * left_,node * right_)
```

AST · строки 20–47

```
20 Инициализирует — : node (left_->nullable () && right_->nullable ()), _left (left_), _right (right_)
25 Вызывает _left->append_firstpos (_firstpos)
27 Если (_left->nullable ())
29   Вызывает _right->append_firstpos (_firstpos)
32 Если (_right->nullable ())
34   Вызывает _left->append_lastpos (_lastpos)
37 Вызывает _right->append_lastpos (_lastpos)
39 Объявляет — node_vector &lastpos_ = _left->lastpos ();
40 Объявляет — const node_vector &firstpos_ = _right->firstpos ();
42 Цикл — for (node_vector::iterator iter_ = lastpos_.begin (), end_ = lastpos_.end (); iter_ != end_; ++iter_)
45   Вызывает (*iter_)->append_followpos (firstpos_)
```

<a id="sym-1751932"></a>

## boost::lexer::detail::sequence_node::~sequence_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/sequence_node.hpp, строка 49 · function

```
boost::lexer::detail::sequence_node::~sequence_node()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1751933"></a>

## boost::lexer::detail::sequence_node::what_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/sequence_node.hpp, строка 53 · function

```
type boost::lexer::detail::sequence_node::what_type() const
```

AST · строки 53–56

```
55 Возвращает SEQUENCE
```

<a id="sym-1751934"></a>

## boost::lexer::detail::sequence_node::traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/sequence_node.hpp, строка 58 · function

```
bool boost::lexer::detail::sequence_node::traverse(const_node_stack & node_stack_,bool_stack & perform_op_stack_) const
```

AST · строки 58–77

```
61 Вызывает perform_op_stack_.push (true)
63 Выбор ветви — switch (_right->what_type ())
65   Ветка SEQUENCE
66   Ветка SELECTION
67   Ветка ITERATION
68     Вызывает perform_op_stack_.push (false)
69     Выходит из ближайшего цикла или switch — break;
70   Ветка default
71     Выходит из ближайшего цикла или switch — break;
74 Вызывает node_stack_.push (_right)
75 Вызывает node_stack_.push (_left)
76 Возвращает true
```

<a id="sym-1751935"></a>

## boost::lexer::detail::sequence_node::copy_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/parser/tree/sequence_node.hpp, строка 84 · function

```
void boost::lexer::detail::sequence_node::copy_node(node_ptr_vector & node_ptr_vector_,node_stack & new_node_stack_,bool_stack & perform_op_stack_,bool & down_) const
```

AST · строки 84–106

```
88 Если (perform_op_stack_.top ())
90   Объявляет — node *rhs_ = new_node_stack_.top ();
92   Вызывает new_node_stack_.pop ()
94   Объявляет — node *lhs_ = new_node_stack_.top ();
96   Вызывает node_ptr_vector_->push_back (static_cast<sequence_node *>(0))
97   Записывает в node_ptr_vector_->back () значение new sequence_node (lhs_, rhs_)
98   Записывает в new_node_stack_.top () значение node_ptr_vector_->back ()
100 Иначе
102   Записывает в down_ значение true
105 Вызывает perform_op_stack_.pop ()
```

<a id="sym-1751936"></a>

## boost::lexer::detail::basic_charset::basic_charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/partition/charset.hpp, строка 28 · function

```
boost::lexer::detail::basic_charset::basic_charset()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1751937"></a>

## boost::lexer::detail::basic_charset::basic_charset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/partition/charset.hpp, строка 32 · function

```
boost::lexer::detail::basic_charset::basic_charset(const token & token_,const std::size_t index_)
```

AST · строки 32–36

```
32 Инициализирует — : _token (token_)
35 Вызывает _index_set.insert (index_)
```

<a id="sym-1751938"></a>

## boost::lexer::detail::basic_charset::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/partition/charset.hpp, строка 38 · function

```
bool boost::lexer::detail::basic_charset::empty() const
```

AST · строки 38–41

```
40 Возвращает _token.empty () && _index_set.empty ()
```

<a id="sym-1751939"></a>

## boost::lexer::detail::basic_charset::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/partition/charset.hpp, строка 43 · function

```
void boost::lexer::detail::basic_charset::intersect(basic_charset & rhs_,basic_charset & overlap_)
```

AST · строки 43–75

```
45 Вызывает _token.intersect (rhs_._token, overlap_._token)
47 Если (!overlap_._token.empty ())
49   Объявляет — typename index_set::const_iterator iter_ = _index_set.begin ();
50   Объявляет — typename index_set::const_iterator end_ = _index_set.end ();
52   Цикл — for (; iter_ != end_; ++iter_)
54     Вызывает overlap_._index_set.insert (*iter_)
57   Записывает в iter_ значение rhs_._index_set.begin ()
58   Записывает в end_ значение rhs_._index_set.end ()
60   Цикл — for (; iter_ != end_; ++iter_)
62     Вызывает overlap_._index_set.insert (*iter_)
65   Если (_token.empty ())
67     Вызывает _index_set.clear ()
70   Если (rhs_._token.empty ())
72     Вызывает rhs_._index_set.clear ()
```

<a id="sym-1751940"></a>

## boost::lexer::detail::equivset::equivset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/partition/equivset.hpp, строка 32 · function

```
boost::lexer::detail::equivset::equivset()
```

AST · строки 32–36

```
32 Инициализирует — : _greedy (true), _id (0)
35 Пустое тело функции.
```

<a id="sym-1751941"></a>

## boost::lexer::detail::equivset::equivset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/partition/equivset.hpp, строка 38 · function

```
boost::lexer::detail::equivset::equivset(const index_set & index_set_,const bool greedy_,const std::size_t id_,const node_vector & followpos_)
```

AST · строки 38–51

```
39 Инициализирует — : _greedy (greedy_), _id (id_), _followpos (followpos_)
44 Объявляет — index_set::const_iterator iter_ = index_set_.begin ();
45 Объявляет — index_set::const_iterator end_ = index_set_.end ();
47 Цикл — for (; iter_ != end_; ++iter_)
49   Вызывает _index_vector.push_back (*iter_)
```

<a id="sym-1751942"></a>

## boost::lexer::detail::equivset::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/partition/equivset.hpp, строка 53 · function

```
bool boost::lexer::detail::equivset::empty() const
```

AST · строки 53–56

```
55 Возвращает _index_vector.empty () && _followpos.empty ()
```

<a id="sym-1751943"></a>

## boost::lexer::detail::equivset::intersect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/partition/equivset.hpp, строка 58 · function

```
void boost::lexer::detail::equivset::intersect(equivset & rhs_,equivset & overlap_)
```

AST · строки 58–102

```
60 Вызывает intersect_indexes (rhs_._index_vector, overlap_._index_vector)
62 Если (!overlap_._index_vector.empty ())
66   Записывает в overlap_._id значение _id
67   Записывает в overlap_._greedy значение _greedy
68   Записывает в overlap_._followpos значение _followpos
70   Объявляет — node_vector::const_iterator overlap_begin_ = overlap_._followpos.begin ();
72   Объявляет — node_vector::const_iterator overlap_end_ = overlap_._followpos.end ();
74   Объявляет — node_vector::const_iterator rhs_iter_ = rhs_._followpos.begin ();
76   Объявляет — node_vector::const_iterator rhs_end_ = rhs_._followpos.end ();
79   Цикл — for (; rhs_iter_ != rhs_end_; ++rhs_iter_)
81     Объявляет — node *node_ = *rhs_iter_;
83     Если (std::find (overlap_begin_, overlap_end_, node_) == overlap_end_)
86       Вызывает overlap_._followpos.push_back (node_)
87       Записывает в overlap_begin_ значение overlap_._followpos.begin ()
88       Записывает в overlap_end_ значение overlap_._followpos.end ()
92   Если (_index_vector.empty ())
94     Вызывает _followpos.clear ()
97   Если (rhs_._index_vector.empty ())
99     Вызывает rhs_._followpos.clear ()
```

<a id="sym-1751944"></a>

## boost::lexer::detail::equivset::intersect_indexes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/partition/equivset.hpp, строка 105 · function

```
void boost::lexer::detail::equivset::intersect_indexes(index_vector & rhs_,index_vector & overlap_)
```

AST · строки 105–134

```
107 Объявляет — index_vector::iterator iter_ = _index_vector.begin ();
108 Объявляет — index_vector::iterator end_ = _index_vector.end ();
109 Объявляет — index_vector::iterator rhs_iter_ = rhs_.begin ();
110 Объявляет — index_vector::iterator rhs_end_ = rhs_.end ();
112 Цикл с условием — while (iter_ != end_ && rhs_iter_ != rhs_end_)
114   Объявляет — const std::size_t index_ = *iter_;
115   Объявляет — const std::size_t rhs_index_ = *rhs_iter_;
117   Если (index_ < rhs_index_)
119     Операция — ++iter_
121   Иначе
121     Если (index_ > rhs_index_)
123       Операция — ++rhs_iter_
125     Иначе
127       Вызывает overlap_.push_back (index_)
128       Записывает в iter_ значение _index_vector.erase (iter_)
129       Записывает в end_ значение _index_vector.end ()
130       Записывает в rhs_iter_ значение rhs_.erase (rhs_iter_)
131       Записывает в rhs_end_ значение rhs_.end ()
```

<a id="sym-1751945"></a>

## boost::lexer::detail::strings::initial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 33 · function

```
const char * boost::lexer::detail::strings::initial()
```

AST · строки 33–36

```
35 Возвращает "INITIAL"
```

<a id="sym-1751946"></a>

## boost::lexer::detail::strings::dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 38 · function

```
const char * boost::lexer::detail::strings::dot()
```

AST · строки 38–41

```
40 Возвращает "."
```

<a id="sym-1751947"></a>

## boost::lexer::detail::strings::all_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 43 · function

```
const char * boost::lexer::detail::strings::all_states()
```

AST · строки 43–46

```
45 Возвращает "*"
```

<a id="sym-1751948"></a>

## boost::lexer::detail::strings::char_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 48 · function

```
const char * boost::lexer::detail::strings::char_name()
```

AST · строки 48–51

```
50 Возвращает "char"
```

<a id="sym-1751949"></a>

## boost::lexer::detail::strings::char_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 53 · function

```
const char * boost::lexer::detail::strings::char_prefix()
```

AST · строки 53–56

```
55 Возвращает ""
```

<a id="sym-1751950"></a>

## boost::lexer::detail::strings::initial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 62 · function

```
const wchar_t * boost::lexer::detail::strings::initial()
```

AST · строки 62–65

```
64 Возвращает L"INITIAL"
```

<a id="sym-1751951"></a>

## boost::lexer::detail::strings::dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 67 · function

```
const wchar_t * boost::lexer::detail::strings::dot()
```

AST · строки 67–70

```
69 Возвращает L"."
```

<a id="sym-1751952"></a>

## boost::lexer::detail::strings::all_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 72 · function

```
const wchar_t * boost::lexer::detail::strings::all_states()
```

AST · строки 72–75

```
74 Возвращает L"*"
```

<a id="sym-1751953"></a>

## boost::lexer::detail::strings::char_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 77 · function

```
const char * boost::lexer::detail::strings::char_name()
```

AST · строки 77–80

```
79 Возвращает "wchar_t"
```

<a id="sym-1751954"></a>

## boost::lexer::detail::strings::char_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 82 · function

```
const char * boost::lexer::detail::strings::char_prefix()
```

AST · строки 82–85

```
84 Возвращает "L"
```

<a id="sym-1751955"></a>

## boost::lexer::basic_rules::basic_rules

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 104 · function

```
boost::lexer::basic_rules::basic_rules(const regex_flags flags_=dot_not_newline,std::size_t (* counter_ptr_)()=0)
```

AST · строки 104–111

```
105 Инициализирует — : _flags (flags_), _counter (0), _counter_ptr (counter_ptr_)
110 Вызывает add_state (initial ())
```

<a id="sym-1751956"></a>

## boost::lexer::basic_rules::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 113 · function

```
void boost::lexer::basic_rules::clear()
```

AST · строки 113–125

```
115 Вызывает _statemap.clear ()
116 Вызывает _macrodeque.clear ()
117 Вызывает _macroset.clear ()
118 Вызывает _regexes.clear ()
119 Вызывает _ids.clear ()
120 Вызывает _unique_ids.clear ()
121 Вызывает _states.clear ()
122 Записывает в _flags значение dot_not_newline
123 Записывает в _locale значение std::locale ()
124 Вызывает add_state (initial ())
```

<a id="sym-1751957"></a>

## boost::lexer::basic_rules::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 127 · function

```
void boost::lexer::basic_rules::clear(const CharT * state_name_)
```

AST · строки 127–138

```
129 Объявляет — std::size_t state_ = state (state_name_);
131 Если (state_ != npos)
133   Вызывает _regexes[state_].clear ()
134   Вызывает _ids[state_].clear ()
135   Вызывает _unique_ids[state_].clear ()
136   Вызывает _states[state_].clear ()
```

<a id="sym-1751958"></a>

## boost::lexer::basic_rules::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 140 · function

```
void boost::lexer::basic_rules::flags(const regex_flags flags_)
```

Выполняет присваивание _flags из flags_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в _flags значение flags_
```

<a id="sym-1751959"></a>

## boost::lexer::basic_rules::flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 145 · function

```
regex_flags boost::lexer::basic_rules::flags() const
```

AST · строки 145–148

```
147 Возвращает _flags
```

<a id="sym-1751960"></a>

## boost::lexer::basic_rules::next_unique_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 150 · function

```
std::size_t boost::lexer::basic_rules::next_unique_id()
```

AST · строки 150–153

```
152 Возвращает _counter_ptr ? _counter_ptr () : _counter++
```

<a id="sym-1751961"></a>

## boost::lexer::basic_rules::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 155 · function

```
std::locale boost::lexer::basic_rules::imbue(std::locale & locale_)
```

AST · строки 155–161

```
157 Объявляет — std::locale loc_ = _locale;
159 Записывает в _locale значение locale_
160 Возвращает loc_
```

<a id="sym-1751962"></a>

## boost::lexer::basic_rules::locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 163 · function

```
const std::locale & boost::lexer::basic_rules::locale() const
```

Границы Ctags · строки 163–166

```
165 Возвращает _locale
```

<a id="sym-1751963"></a>

## boost::lexer::basic_rules::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 168 · function

```
std::size_t boost::lexer::basic_rules::state(const CharT * name_) const
```

AST · строки 168–180

```
170 Объявляет — std::size_t state_ = npos;
171 Объявляет — typename string_size_t_map::const_iterator iter_ = _statemap.find (name_);
174 Если (iter_ != _statemap.end ())
176   Записывает в state_ значение iter_->second
179 Возвращает state_
```

<a id="sym-1751964"></a>

## boost::lexer::basic_rules::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 182 · function

```
const CharT * boost::lexer::basic_rules::state(const std::size_t index_) const
```

AST · строки 182–201

```
184 Если (index_ == 0)
186   Возвращает initial ()
188 Иначе
190   Объявляет — const std::size_t vec_index_ = index_ - 1;
192   Если (vec_index_ > _lexer_state_names.size () - 1)
194     Возвращает 0
196   Иначе
198     Возвращает _lexer_state_names[vec_index_].c_str ()
```

<a id="sym-1751965"></a>

## boost::lexer::basic_rules::add_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 203 · function

```
std::size_t boost::lexer::basic_rules::add_state(const CharT * name_)
```

AST · строки 203–223

```
205 Вызывает validate (name_)
207 Если (_statemap.insert (string_size_t_pair (name_, _statemap.size ())).second)
210   Вызывает _regexes.push_back (string_deque ())
211   Вызывает _ids.push_back (id_vector ())
212   Вызывает _unique_ids.push_back (id_vector ())
213   Вызывает _states.push_back (id_vector ())
215   Если (string (name_) != initial ())
217     Вызывает _lexer_state_names.push_back (name_)
222 Возвращает _lexer_state_names.size ()
```

<a id="sym-1751966"></a>

## boost::lexer::basic_rules::add_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 225 · function

```
void boost::lexer::basic_rules::add_macro(const CharT * name_,const CharT * regex_)
```

AST · строки 225–228

```
227 Вызывает add_macro (name_, string (regex_))
```

<a id="sym-1751967"></a>

## boost::lexer::basic_rules::add_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 230 · function

```
void boost::lexer::basic_rules::add_macro(const CharT * name_,const CharT * regex_start_,const CharT * regex_end_)
```

AST · строки 230–234

```
233 Вызывает add_macro (name_, string (regex_start_, regex_end_))
```

<a id="sym-1751968"></a>

## boost::lexer::basic_rules::add_macro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 236 · function

```
void boost::lexer::basic_rules::add_macro(const CharT * name_,const string & regex_)
```

AST · строки 236–262

```
238 Вызывает validate (name_)
240 Объявляет — typename string_set::const_iterator iter_ = _macroset.find (name_);
242 Если (iter_ == _macroset.end ())
244   Вызывает _macrodeque.push_back (string_pair (name_, regex_))
245   Вызывает _macroset.insert (name_)
247 Иначе
249   Объявляет — std::basic_stringstream<CharT> ss_;
250   Объявляет — std::ostringstream os_;
252   Операция — os_ << "Attempt to redefine MACRO '"
254   Цикл с условием — while (*name_)
256     Операция — os_ << ss_.narrow (*name_++, static_cast<CharT> (' '))
259   Операция — os_ << "'."
260   Выбрасывает исключение — throw runtime_error (os_.str ());
```

<a id="sym-1751969"></a>

## boost::lexer::basic_rules::add_macros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 264 · function

```
void boost::lexer::basic_rules::add_macros(const basic_rules<CharT> & rules_)
```

AST · строки 264–277

```
266 Объявляет — const string_pair_deque &macros_ = rules_.macrodeque ();
267 Объявляет — typename string_pair_deque::const_iterator macro_iter_ = macros_.begin ();
269 Объявляет — typename string_pair_deque::const_iterator macro_end_ = macros_.end ();
272 Цикл — for (; macro_iter_ != macro_end_; ++macro_iter_)
274   Вызывает add_macro (macro_iter_->first.c_str (), macro_iter_->second.c_str ())
```

<a id="sym-1751970"></a>

## boost::lexer::basic_rules::merge_macros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 279 · function

```
void boost::lexer::basic_rules::merge_macros(const basic_rules<CharT> & rules_)
```

AST · строки 279–299

```
281 Объявляет — const string_pair_deque &macros_ = rules_.macrodeque ();
282 Объявляет — typename string_pair_deque::const_iterator macro_iter_ = macros_.begin ();
284 Объявляет — typename string_pair_deque::const_iterator macro_end_ = macros_.end ();
286 Объявляет — typename string_set::const_iterator macro_dest_iter_;
287 Объявляет — typename string_set::const_iterator macro_dest_end_ = _macroset.end ();
289 Цикл — for (; macro_iter_ != macro_end_; ++macro_iter_)
291   Записывает в macro_dest_iter_ значение _macroset.find (macro_iter_->first)
293   Если (macro_dest_iter_ == macro_dest_end_)
295     Вызывает add_macro (macro_iter_->first.c_str (), macro_iter_->second.c_str ())
```

<a id="sym-1751971"></a>

## boost::lexer::basic_rules::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 301 · function

```
std::size_t boost::lexer::basic_rules::add(const CharT * regex_,const std::size_t id_)
```

AST · строки 301–304

```
303 Возвращает add (string (regex_), id_)
```

<a id="sym-1751972"></a>

## boost::lexer::basic_rules::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 306 · function

```
std::size_t boost::lexer::basic_rules::add(const CharT * regex_start_,const CharT * regex_end_,const std::size_t id_)
```

AST · строки 306–310

```
309 Возвращает add (string (regex_start_, regex_end_), id_)
```

<a id="sym-1751973"></a>

## boost::lexer::basic_rules::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 312 · function

```
std::size_t boost::lexer::basic_rules::add(const string & regex_,const std::size_t id_)
```

AST · строки 312–322

```
314 Объявляет — const std::size_t counter_ = next_unique_id ();
316 Вызывает check_for_invalid_id (id_)
317 Вызывает _regexes.front ().push_back (regex_)
318 Вызывает _ids.front ().push_back (id_)
319 Вызывает _unique_ids.front ().push_back (counter_)
320 Вызывает _states.front ().push_back (0)
321 Возвращает counter_
```

<a id="sym-1751974"></a>

## boost::lexer::basic_rules::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 324 · function

```
std::size_t boost::lexer::basic_rules::add(const CharT * curr_state_,const CharT * regex_,const CharT * new_state_)
```

AST · строки 324–328

```
327 Возвращает add (curr_state_, string (regex_), new_state_)
```

<a id="sym-1751975"></a>

## boost::lexer::basic_rules::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 330 · function

```
std::size_t boost::lexer::basic_rules::add(const CharT * curr_state_,const CharT * regex_start_,const CharT * regex_end_,const CharT * new_state_)
```

AST · строки 330–335

```
333 Возвращает add (curr_state_, string (regex_start_, regex_end_), new_state_)
```

<a id="sym-1751976"></a>

## boost::lexer::basic_rules::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 337 · function

```
std::size_t boost::lexer::basic_rules::add(const CharT * curr_state_,const string & regex_,const CharT * new_state_)
```

AST · строки 337–341

```
340 Возвращает add (curr_state_, regex_, 0, new_state_, false)
```

<a id="sym-1751977"></a>

## boost::lexer::basic_rules::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 343 · function

```
std::size_t boost::lexer::basic_rules::add(const CharT * curr_state_,const CharT * regex_,const std::size_t id_,const CharT * new_state_)
```

AST · строки 343–347

```
346 Возвращает add (curr_state_, string (regex_), id_, new_state_)
```

<a id="sym-1751978"></a>

## boost::lexer::basic_rules::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 349 · function

```
std::size_t boost::lexer::basic_rules::add(const CharT * curr_state_,const CharT * regex_start_,const CharT * regex_end_,const std::size_t id_,const CharT * new_state_)
```

AST · строки 349–355

```
353 Возвращает add (curr_state_, string (regex_start_, regex_end_), id_, new_state_)
```

<a id="sym-1751979"></a>

## boost::lexer::basic_rules::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 357 · function

```
std::size_t boost::lexer::basic_rules::add(const CharT * curr_state_,const string & regex_,const std::size_t id_,const CharT * new_state_)
```

AST · строки 357–361

```
360 Возвращает add (curr_state_, regex_, id_, new_state_, true)
```

<a id="sym-1751980"></a>

## boost::lexer::basic_rules::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 363 · function

```
void boost::lexer::basic_rules::add(const CharT * source_,const basic_rules<CharT> & rules_,const CharT * dest_,const CharT * to_=detail::strings<CharT>::dot ())
```

AST · строки 363–470

```
366 Объявляет — const bool star_ = *source_ == '*' && *(source_ + 1) == 0;
367 Объявляет — const bool dest_dot_ = *dest_ == '.' && *(dest_ + 1) == 0;
368 Объявляет — const bool to_dot_ = *to_ == '.' && *(to_ + 1) == 0;
369 Объявляет — std::size_t state_ = 0;
370 Объявляет — const string_deque_deque &all_regexes_ = rules_.regexes ();
371 Объявляет — const id_vector_deque &all_ids_ = rules_.ids ();
372 Объявляет — const id_vector_deque &all_unique_ids_ = rules_.unique_ids ();
373 Объявляет — const id_vector_deque &all_states_ = rules_.states ();
374 Объявляет — typename string_deque::const_iterator regex_iter_;
375 Объявляет — typename string_deque::const_iterator regex_end_;
376 Объявляет — typename id_vector::const_iterator id_iter_;
377 Объявляет — typename id_vector::const_iterator uid_iter_;
378 Объявляет — typename id_vector::const_iterator state_iter_;
380 Если (star_)
382   Объявляет — typename string_deque_deque::const_iterator all_regexes_iter_ = all_regexes_.begin ();
384   Объявляет — typename string_deque_deque::const_iterator all_regexes_end_ = all_regexes_.end ();
386   Объявляет — typename id_vector_deque::const_iterator all_ids_iter_ = all_ids_.begin ();
388   Объявляет — typename id_vector_deque::const_iterator all_uids_iter_ = all_unique_ids_.begin ();
390   Объявляет — typename id_vector_deque::const_iterator all_states_iter_ = all_states_.begin ();
393   Цикл — for (; all_regexes_iter_ != all_regexes_end_; ++state_, ++all_regexes_iter_, ++all_ids_iter_, ++all_uids_iter_, ++all_states_iter_)
397     Записывает в regex_iter_ значение all_regexes_iter_->begin ()
398     Записывает в regex_end_ значение all_regexes_iter_->end ()
399     Записывает в id_iter_ значение all_ids_iter_->begin ()
400     Записывает в uid_iter_ значение all_uids_iter_->begin ()
401     Записывает в state_iter_ значение all_states_iter_->begin ()
403     Цикл — for (; regex_iter_ != regex_end_; ++regex_iter_, ++id_iter_, ++uid_iter_, ++state_iter_)
408       Вызывает add (dest_dot_ ? rules_.state (state_) : dest_, *regex_iter_, *id_iter_, to_dot_ ? rules_.state (*state_iter_) : to_, true, *uid_iter_)
414 Иначе
416   Объявляет — const CharT *start_ = source_;
417   Объявляет — string state_name_;
419   Цикл с условием — while (*source_)
421     Цикл с условием — while (*source_ && *source_ != ',')
423       Операция — ++source_
426     Вызывает state_name_.assign (start_, source_)
428     Если (*source_)
430       Операция — ++source_
431       Записывает в start_ значение source_
434     Записывает в state_ значение rules_.state (state_name_.c_str ())
436     Если (state_ == npos)
438       Объявляет — std::basic_stringstream<CharT> ss_;
439       Объявляет — std::ostringstream os_;
441       Операция — os_ << "Unknown state name '"
442       Записывает в source_ значение state_name_.c_str ()
444       Цикл с условием — while (*source_)
446         Операция — os_ << ss_.narrow (*source_++, ' ')
449       Операция — os_ << "'."
450       Выбрасывает исключение — throw runtime_error (os_.str ());
453     Записывает в regex_iter_ значение all_regexes_[state_].begin ()
454     Записывает в regex_end_ значение all_regexes_[state_].end ()
455     Записывает в id_iter_ значение all_ids_[state_].begin ()
456     Записывает в uid_iter_ значение all_unique_ids_[state_].begin ()
457     Записывает в state_iter_ значение all_states_[state_].begin ()
459     Цикл — for (; regex_iter_ != regex_end_; ++regex_iter_, ++id_iter_, ++uid_iter_, ++state_iter_)
464       Вызывает add (dest_dot_ ? state_name_.c_str () : dest_, *regex_iter_, *id_iter_, to_dot_ ? rules_.state (*state_iter_) : to_, true, *uid_iter_)
```

<a id="sym-1751981"></a>

## boost::lexer::basic_rules::statemap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 506 · function

```
const string_size_t_map & boost::lexer::basic_rules::statemap() const
```

Границы Ctags · строки 506–509

```
508 Возвращает _statemap
```

<a id="sym-1751982"></a>

## boost::lexer::basic_rules::macrodeque

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 511 · function

```
const string_pair_deque & boost::lexer::basic_rules::macrodeque() const
```

Границы Ctags · строки 511–514

```
513 Возвращает _macrodeque
```

<a id="sym-1751983"></a>

## boost::lexer::basic_rules::regexes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 516 · function

```
const string_deque_deque & boost::lexer::basic_rules::regexes() const
```

Границы Ctags · строки 516–519

```
518 Возвращает _regexes
```

<a id="sym-1751984"></a>

## boost::lexer::basic_rules::ids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 521 · function

```
const id_vector_deque & boost::lexer::basic_rules::ids() const
```

Границы Ctags · строки 521–524

```
523 Возвращает _ids
```

<a id="sym-1751985"></a>

## boost::lexer::basic_rules::unique_ids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 526 · function

```
const id_vector_deque & boost::lexer::basic_rules::unique_ids() const
```

Границы Ctags · строки 526–529

```
528 Возвращает _unique_ids
```

<a id="sym-1751986"></a>

## boost::lexer::basic_rules::states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 531 · function

```
const id_vector_deque & boost::lexer::basic_rules::states() const
```

Границы Ctags · строки 531–534

```
533 Возвращает _states
```

<a id="sym-1751987"></a>

## boost::lexer::basic_rules::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 536 · function

```
bool boost::lexer::basic_rules::empty() const
```

AST · строки 536–552

```
538 Объявляет — typename string_deque_deque::const_iterator iter_ = _regexes.begin ();
539 Объявляет — typename string_deque_deque::const_iterator end_ = _regexes.end ();
540 Объявляет — bool empty_ = true;
542 Цикл — for (; iter_ != end_; ++iter_)
544   Если (!iter_->empty ())
546     Записывает в empty_ значение false
547     Выходит из ближайшего цикла или switch — break;
551 Возвращает empty_
```

<a id="sym-1751988"></a>

## boost::lexer::basic_rules::initial

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 554 · function

```
const CharT * boost::lexer::basic_rules::initial()
```

AST · строки 554–557

```
556 Возвращает detail::strings<CharT>::initial ()
```

<a id="sym-1751989"></a>

## boost::lexer::basic_rules::all_states

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 559 · function

```
const CharT * boost::lexer::basic_rules::all_states()
```

AST · строки 559–562

```
561 Возвращает detail::strings<CharT>::all_states ()
```

<a id="sym-1751990"></a>

## boost::lexer::basic_rules::dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 564 · function

```
const CharT * boost::lexer::basic_rules::dot()
```

AST · строки 564–567

```
566 Возвращает detail::strings<CharT>::dot ()
```

<a id="sym-1751991"></a>

## boost::lexer::basic_rules::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 583 · function

```
std::size_t boost::lexer::basic_rules::add(const CharT * curr_state_,const string & regex_,const std::size_t id_,const CharT * new_state_,const bool check_,const std::size_t uid_=npos)
```

AST · строки 583–715

```
587 Объявляет — const bool star_ = *curr_state_ == '*' && *(curr_state_ + 1) == 0;
588 Объявляет — const bool dot_ = *new_state_ == '.' && *(new_state_ + 1) == 0;
590 Если (check_)
592   Вызывает check_for_invalid_id (id_)
595 Если (!dot_)
597   Вызывает validate (new_state_)
600 Объявляет — std::size_t new_ = string::npos;
601 Объявляет — typename string_size_t_map::const_iterator iter_;
602 Объявляет — typename string_size_t_map::const_iterator end_ = _statemap.end ();
603 Объявляет — id_vector states_;
605 Если (!dot_)
607   Записывает в iter_ значение _statemap.find (new_state_)
609   Если (iter_ == end_)
611     Объявляет — std::basic_stringstream<CharT> ss_;
612     Объявляет — std::ostringstream os_;
614     Операция — os_ << "Unknown state name '"
616     Цикл с условием — while (*new_state_)
618       Операция — os_ << ss_.narrow (*new_state_++, ' ')
621     Операция — os_ << "'."
622     Выбрасывает исключение — throw runtime_error (os_.str ());
625   Записывает в new_ значение iter_->second
628 Если (star_)
630   Объявляет — const std::size_t size_ = _statemap.size ();
632   Цикл — for (std::size_t i_ = 0; i_ < size_; ++i_)
634     Вызывает states_.push_back (i_)
637 Иначе
639   Объявляет — const CharT *start_ = curr_state_;
640   Объявляет — string state_;
642   Цикл с условием — while (*curr_state_)
644     Цикл с условием — while (*curr_state_ && *curr_state_ != ',')
646       Операция — ++curr_state_
649     Вызывает state_.assign (start_, curr_state_)
651     Если (*curr_state_)
653       Операция — ++curr_state_
654       Записывает в start_ значение curr_state_
657     Вызывает validate (state_.c_str ())
658     Записывает в iter_ значение _statemap.find (state_.c_str ())
660     Если (iter_ == end_)
662       Объявляет — std::basic_stringstream<CharT> ss_;
663       Объявляет — std::ostringstream os_;
665       Операция — os_ << "Unknown state name '"
666       Записывает в curr_state_ значение state_.c_str ()
668       Цикл с условием — while (*curr_state_)
670         Операция — os_ << ss_.narrow (*curr_state_++, ' ')
673       Операция — os_ << "'."
674       Выбрасывает исключение — throw runtime_error (os_.str ());
677     Вызывает states_.push_back (iter_->second)
681 Объявляет — std::size_t first_counter_ = npos;
683 Цикл — for (std::size_t i_ = 0, size_ = states_.size (); i_ < size_; ++i_)
685   Объявляет — const std::size_t curr_ = states_[i_];
687   Вызывает _regexes[curr_].push_back (regex_)
688   Вызывает _ids[curr_].push_back (id_)
690   Если (uid_ == npos)
692     Объявляет — const std::size_t counter_ = next_unique_id ();
694     Если (first_counter_ == npos)
696       Записывает в first_counter_ значение counter_
699     Вызывает _unique_ids[curr_].push_back (counter_)
701   Иначе
703     Если (first_counter_ == npos)
705       Записывает в first_counter_ значение uid_
708     Вызывает _unique_ids[curr_].push_back (uid_)
711   Вызывает _states[curr_].push_back (dot_ ? curr_ : new_)
714 Возвращает first_counter_
```

<a id="sym-1751992"></a>

## boost::lexer::basic_rules::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 717 · function

```
void boost::lexer::basic_rules::validate(const CharT * name_) const
```

AST · строки 717–783

```
719 Объявляет — const CharT *start_ = name_;
721 Если (*name_ != '_' && !(*name_ >= 'A' && *name_ <= 'Z') && !(*name_ >= 'a' && *name_ <= 'z'))
724   Объявляет — std::basic_stringstream<CharT> ss_;
725   Объявляет — std::ostringstream os_;
727   Операция — os_ << "Invalid name '"
729   Цикл с условием — while (*name_)
731     Операция — os_ << ss_.narrow (*name_++, ' ')
734   Операция — os_ << "'."
735   Выбрасывает исключение — throw runtime_error (os_.str ());
737 Иначе
737   Если (*name_)
739     Операция — ++name_
742 Цикл с условием — while (*name_)
744   Если (*name_ != '_' && *name_ != '-' && !(*name_ >= 'A' && *name_ <= 'Z') && !(*name_ >= 'a' && *name_ <= 'z') && !(*name_ >= '0' && *name_ <= '9'))
749     Объявляет — std::basic_stringstream<CharT> ss_;
750     Объявляет — std::ostringstream os_;
752     Операция — os_ << "Invalid name '"
753     Записывает в name_ значение start_
755     Цикл с условием — while (*name_)
757       Операция — os_ << ss_.narrow (*name_++, ' ')
760     Операция — os_ << "'."
761     Выбрасывает исключение — throw runtime_error (os_.str ());
764   Операция — ++name_
767 Если (name_ - start_ > static_cast<std::ptrdiff_t>(max_macro_len))
769   Объявляет — std::basic_stringstream<CharT> ss_;
770   Объявляет — std::ostringstream os_;
772   Операция — os_ << "Name '"
773   Записывает в name_ значение start_
775   Цикл с условием — while (*name_)
777     Операция — os_ << ss_.narrow (*name_++, ' ')
780   Операция — os_ << "' too long."
781   Выбрасывает исключение — throw runtime_error (os_.str ());
```

<a id="sym-1751993"></a>

## boost::lexer::basic_rules::check_for_invalid_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/rules.hpp, строка 785 · function

```
void boost::lexer::basic_rules::check_for_invalid_id(const std::size_t id_) const
```

AST · строки 785–798

```
787 Выбор ветви — switch (id_)
789   Ветка 0
790     Выбрасывает исключение — throw runtime_error ("id 0 is reserved for EOF.");
791   Ветка npos
792     Выбрасывает исключение — throw runtime_error ("id npos is reserved for the " "UNKNOWN token.");
794   Ветка default
796     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1751994"></a>

## boost::lexer::runtime_error::runtime_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/runtime_error.hpp, строка 19 · function

```
boost::lexer::runtime_error::runtime_error(const std::string & what_arg_)
```

AST · строки 19–22

```
19 Инициализирует — : std::runtime_error (what_arg_)
21 Пустое тело функции.
```

<a id="sym-1751995"></a>

## boost::lexer::basic_state_machine::iterator::data::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 55 · function

```
boost::lexer::basic_state_machine::iterator::data::data()
```

AST · строки 55–69

```
55 Инициализирует — : dfa (npos), states (0), state (npos), transitions (0), transition (npos), end_state (false), id (npos), unique_id (npos), goto_dfa (npos), bol_index (npos), eol_index (npos), goto_state (npos)
68 Пустое тело функции.
```

<a id="sym-1751996"></a>

## boost::lexer::basic_state_machine::iterator::data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 71 · function

```
bool boost::lexer::basic_state_machine::iterator::data::operator ==(const data & rhs_) const
```

AST · строки 71–86

```
73 Возвращает dfa == rhs_.dfa && states == rhs_.states && state == rhs_.state && transitions == rhs_.transitions && transition == rhs_.transition && end_state == rhs_.end_state && id == rhs_.id && unique_id == rhs_.unique_id && goto_dfa == rhs_.goto_dfa && bol_index == rhs_.bol_index && eol_index == rhs_.eol_index && token == rhs_.token && goto_state == rhs_.goto_state
```

<a id="sym-1751997"></a>

## boost::lexer::basic_state_machine::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 89 · function

```
boost::lexer::basic_state_machine::iterator::iterator()
```

AST · строки 89–98

```
89 Инициализирует — : _sm (0), _dfas (0), _dfa (npos), _states (0), _state (npos), _transitions (0), _transition (npos)
97 Пустое тело функции.
```

<a id="sym-1751998"></a>

## boost::lexer::basic_state_machine::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 100 · function

```
bool boost::lexer::basic_state_machine::iterator::operator ==(const iterator & rhs_) const
```

AST · строки 100–106

```
102 Возвращает _dfas == rhs_._dfas && _dfa == rhs_._dfa && _states == rhs_._states && _state == rhs_._state && _transitions == rhs_._transitions && _transition == rhs_._transition
```

<a id="sym-1751999"></a>

## boost::lexer::basic_state_machine::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 108 · function

```
bool boost::lexer::basic_state_machine::iterator::operator !=(const iterator & rhs_) const
```

AST · строки 108–111

```
110 Возвращает !(*this == rhs_)
```

<a id="sym-1752000"></a>

## boost::lexer::basic_state_machine::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/support/detail/lexer/state_machine.hpp, строка 113 · function

```
data & boost::lexer::basic_state_machine::iterator::operator *()
```

Границы Ctags · строки 113–116

```
115 Возвращает _data
```

