# Записи 1753001–1754000

[По модулям](README.md) · [Предыдущий том](symbols-1753.md) · [Следующий том](symbols-1755.md)

<a id="sym-1753001"></a>

## boost::spirit::x3::standard_wide::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char.hpp, строка 48 · function

```
literal_char<char_encoding::standard_wide,unused_type> boost::spirit::x3::standard_wide::lit(wchar_t ch)
```

AST · строки 48–51

```
50 Возвращает { ch }
```

<a id="sym-1753002"></a>

## boost::spirit::x3::ascii::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char.hpp, строка 61 · function

```
literal_char<char_encoding::ascii,unused_type> boost::spirit::x3::ascii::lit(char ch)
```

AST · строки 61–64

```
63 Возвращает { ch }
```

<a id="sym-1753003"></a>

## boost::spirit::x3::ascii::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char.hpp, строка 67 · function

```
literal_char<char_encoding::ascii,unused_type> boost::spirit::x3::ascii::lit(wchar_t ch)
```

AST · строки 67–70

```
69 Возвращает { ch }
```

<a id="sym-1753004"></a>

## boost::spirit::x3::iso8859_1::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char.hpp, строка 79 · function

```
literal_char<char_encoding::iso8859_1,unused_type> boost::spirit::x3::iso8859_1::lit(char ch)
```

AST · строки 79–82

```
81 Возвращает { ch }
```

<a id="sym-1753005"></a>

## boost::spirit::x3::iso8859_1::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char.hpp, строка 85 · function

```
literal_char<char_encoding::iso8859_1,unused_type> boost::spirit::x3::iso8859_1::lit(wchar_t ch)
```

AST · строки 85–88

```
87 Возвращает { ch }
```

<a id="sym-1753006"></a>

## boost::spirit::x3::extension::as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char.hpp, строка 102 · function

```
type boost::spirit::x3::extension::as_parser::call(char ch)
```

AST · строки 102–105

```
104 Возвращает { ch }
```

<a id="sym-1753007"></a>

## boost::spirit::x3::extension::as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char.hpp, строка 118 · function

```
type boost::spirit::x3::extension::as_parser::call(wchar_t ch)
```

AST · строки 118–121

```
120 Возвращает { ch }
```

<a id="sym-1753008"></a>

## boost::spirit::x3::extension::as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char.hpp, строка 134 · function

```
type boost::spirit::x3::extension::as_parser::call(char const ch[])
```

AST · строки 134–137

```
136 Возвращает { ch[0] }
```

<a id="sym-1753009"></a>

## boost::spirit::x3::extension::as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char.hpp, строка 150 · function

```
type boost::spirit::x3::extension::as_parser::call(wchar_t const ch[])
```

AST · строки 150–153

```
152 Возвращает { ch[0] }
```

<a id="sym-1753010"></a>

## boost::spirit::x3::char_class::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char_class.hpp, строка 64 · function

```
bool boost::spirit::x3::char_class::test(Char ch,Context const & context) const
```

AST · строки 64–69

```
66 Возвращает encoding::ischar(ch) && char_class_base<Encoding>::is( get_case_compare<Encoding>(context).get_char_class_tag(tag()), ch)
```

<a id="sym-1753011"></a>

## boost::spirit::x3::char_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char_parser.hpp, строка 24 · function

```
bool boost::spirit::x3::char_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute & attr) const
```

AST · строки 24–36

```
28 Вызывает x3::skip_over(first, last, context)
29 Если (first != last && this->derived().test(*first, context))
31   Вызывает x3::traits::move_to(*first, attr)
32   Операция — ++first
33   Возвращает true
35 Возвращает false
```

<a id="sym-1753012"></a>

## boost::spirit::x3::char_range::char_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char_set.hpp, строка 36 · function

```
boost::spirit::x3::char_range::char_range(char_type from_,char_type to_)
```

AST · строки 36–37

```
37 Инициализирует — : from(from_), to(to_)
37 Пустое тело функции.
```

<a id="sym-1753013"></a>

## boost::spirit::x3::char_range::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char_set.hpp, строка 40 · function

```
bool boost::spirit::x3::char_range::test(Char ch_,Context const & context) const
```

AST · строки 40–46

```
43 Объявляет — char_type ch = char_type(ch_);
44 Возвращает (get_case_compare<encoding>(context)(ch, from) >= 0) && (get_case_compare<encoding>(context)(ch , to) <= 0)
```

<a id="sym-1753014"></a>

## boost::spirit::x3::char_set::char_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char_set.hpp, строка 65 · function

```
boost::spirit::x3::char_set::char_set(String const & str)
```

AST · строки 65–94

```
67 Объявляет — using spirit::x3::detail::cast_char;
69 Объявляет — auto* definition = traits::get_c_string(str);
70 Объявляет — auto ch = *definition++;
71 Цикл с условием — while (ch)
73   Объявляет — auto next = *definition++;
74   Если (next == '-')
76     Записывает в next значение *definition++
77     Если (next == 0)
79       Вызывает chset.set(cast_char<char_type>(ch))
80       Вызывает chset.set('-')
81       Выходит из ближайшего цикла или switch — break;
83     Вызывает chset.set( cast_char<char_type>(ch), cast_char<char_type>(next) )
88   Иначе
90     Вызывает chset.set(cast_char<char_type>(ch))
92   Записывает в ch значение next
```

<a id="sym-1753015"></a>

## boost::spirit::x3::char_set::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char_set.hpp, строка 97 · function

```
bool boost::spirit::x3::char_set::test(Char ch_,Context const & context) const
```

AST · строки 97–100

```
99 Возвращает get_case_compare<encoding>(context).in_set(ch_, chset)
```

<a id="sym-1753016"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char_set.hpp, строка 109 · function

```
std::string boost::spirit::x3::get_info::operator ()(char_set<Encoding,Attribute> const &) const
```

AST · строки 109–112

```
111 Возвращает "char-set"
```

<a id="sym-1753017"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/char_set.hpp, строка 119 · function

```
std::string boost::spirit::x3::get_info::operator ()(char_range<Encoding,Attribute> const & p) const
```

AST · строки 119–122

```
121 Возвращает "char_range \"" + to_utf8(Encoding::toucs4(p.from)) + '-' + to_utf8(Encoding::toucs4(p.to))+ '"'
```

<a id="sym-1753018"></a>

## boost::spirit::x3::detail::cast_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/detail/cast_char.hpp, строка 27 · function

```
TargetChar boost::spirit::x3::detail::cast_char(SourceChar ch)
```

AST · строки 27–56

```
29 Ветка препроцессора — #if defined(_MSC_VER)
30   Операция — # pragma warning(push)
31   Операция — # pragma warning(disable: 4127) // conditional expression is constant
33 Если (is_signed<TargetChar>::value != is_signed<SourceChar>::value)
35   Если (is_signed<SourceChar>::value)
38     Операция — typedef typename make_unsigned<SourceChar>::type USourceChar;
39     Возвращает TargetChar(USourceChar(ch))
41   Иначе
44     Операция — typedef typename make_signed<SourceChar>::type SSourceChar;
45     Возвращает TargetChar(SSourceChar(ch))
48 Иначе
51   Возвращает TargetChar(ch)
53 Ветка препроцессора — #if defined(_MSC_VER)
54   Операция — # pragma warning(pop)
```

<a id="sym-1753019"></a>

## boost::spirit::x3::literal_char::literal_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/literal_char.hpp, строка 26 · function

```
boost::spirit::x3::literal_char::literal_char(Char ch)
```

AST · строки 26–27

```
27 Инициализирует — : ch(static_cast<char_type>(ch))
27 Пустое тело функции.
```

<a id="sym-1753020"></a>

## boost::spirit::x3::literal_char::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/literal_char.hpp, строка 30 · function

```
bool boost::spirit::x3::literal_char::test(Char ch_,Context const & context) const
```

AST · строки 30–33

```
32 Возвращает get_case_compare<encoding>(context)(ch, char_type(ch_)) == 0
```

<a id="sym-1753021"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/literal_char.hpp, строка 42 · function

```
std::string boost::spirit::x3::get_info::operator ()(literal_char<Encoding,Attribute> const & p) const
```

AST · строки 42–45

```
44 Возвращает '\'' + to_utf8(Encoding::toucs4(p.ch)) + '\''
```

<a id="sym-1753022"></a>

## boost::spirit::x3::negated_char_parser::negated_char_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/negated_char_parser.hpp, строка 23 · function

```
boost::spirit::x3::negated_char_parser::negated_char_parser(Positive const & positive)
```

AST · строки 23–24

```
24 Инициализирует — : positive(positive)
24 Пустое тело функции.
```

<a id="sym-1753023"></a>

## boost::spirit::x3::negated_char_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/negated_char_parser.hpp, строка 27 · function

```
bool boost::spirit::x3::negated_char_parser::test(CharParam ch,Context const & context) const
```

AST · строки 27–30

```
29 Возвращает !positive.test(ch, context)
```

<a id="sym-1753024"></a>

## boost::spirit::x3::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/negated_char_parser.hpp, строка 37 · function

```
negated_char_parser<Positive> boost::spirit::x3::operator ~(char_parser<Positive> const & cp)
```

AST · строки 37–40

```
39 Возвращает { cp.derived() }
```

<a id="sym-1753025"></a>

## boost::spirit::x3::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/negated_char_parser.hpp, строка 44 · function

```
Positive const & boost::spirit::x3::operator ~(negated_char_parser<Positive> const & cp)
```

AST · строки 44–47

```
46 Возвращает cp.positive
```

<a id="sym-1753026"></a>

## boost::spirit::x3::unicode_char_class::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/char/unicode.hpp, строка 557 · function

```
bool boost::spirit::x3::unicode_char_class::test(Char ch,Context const &) const
```

AST · строки 557–560

```
559 Возвращает encoding::ischar(ch) && unicode_char_class_base::is(tag(), ch)
```

<a id="sym-1753027"></a>

## boost::spirit::x3::_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/action.hpp, строка 22 · function

```
bool & boost::spirit::x3::_pass(Context const & context)
```

Границы Ctags · строки 22–25

```
24 Возвращает x3::get<parse_pass_context_tag>(context)
```

<a id="sym-1753028"></a>

## boost::spirit::x3::action::action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/action.hpp, строка 34 · function

```
boost::spirit::x3::action::action(Subject const & subject,Action f)
```

AST · строки 34–35

```
35 Инициализирует — : base_type(subject), f(f)
35 Пустое тело функции.
```

<a id="sym-1753029"></a>

## boost::spirit::x3::action::call_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/action.hpp, строка 38 · function

```
bool boost::spirit::x3::action::call_action(Iterator & first,Iterator const & last,Context const & context,RuleContext & rcontext,Attribute & attr) const
```

AST · строки 38–46

```
42 Объявляет — bool pass = true;
43 Объявляет — auto action_context = make_context<parse_pass_context_tag>(pass, context);
44 Вызывает call(f, first, last, action_context, rcontext, attr)
45 Возвращает pass
```

<a id="sym-1753030"></a>

## boost::spirit::x3::action::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/action.hpp, строка 50 · function

```
bool boost::spirit::x3::action::parse_main(Iterator & first,Iterator const & last,Context const & context,RuleContext & rcontext,Attribute & attr) const
```

AST · строки 50–64

```
53 Объявляет — Iterator save = first;
54 Если (this->subject.parse(first, last, context, rcontext, attr))
56   Если (call_action(first, last, context, rcontext, attr))
57     Возвращает true
61   Записывает в first значение save
63 Возвращает false
```

<a id="sym-1753031"></a>

## boost::spirit::x3::action::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/action.hpp, строка 68 · function

```
bool boost::spirit::x3::action::parse_main(Iterator & first,Iterator const & last,Context const & context,RuleContext & rcontext,raw_attribute_type &) const
```

AST · строки 68–74

```
71 Объявляет — boost::iterator_range<Iterator> rng;
73 Возвращает parse_main(first, last, context, rcontext, rng)
```

<a id="sym-1753032"></a>

## boost::spirit::x3::action::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/action.hpp, строка 78 · function

```
bool boost::spirit::x3::action::parse(Iterator & first,Iterator const & last,Context const & context,RuleContext & rcontext,unused_type) const
```

AST · строки 78–88

```
81 Операция — typedef typename traits::attribute_of<action<Subject, Action>, Context>::type attribute_type;
86 Объявляет — attribute_type attribute{};
87 Возвращает parse_main(first, last, context, rcontext, attribute)
```

<a id="sym-1753033"></a>

## boost::spirit::x3::action::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/action.hpp, строка 93 · function

```
bool boost::spirit::x3::action::parse(Iterator & first,Iterator const & last,Context const & context,RuleContext & rcontext,Attribute & attr) const
```

Возвращает результат parse_main с аргументами first, last, context, rcontext, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–97

```
96 Возвращает parse_main(first, last, context, rcontext, attr)
```

<a id="sym-1753034"></a>

## boost::spirit::x3::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/action.hpp, строка 104 · function

```
action<typename extension::as_parser<P>::value_type,Action> boost::spirit::x3::operator /(P const & p,Action f)
```

AST · строки 104–107

```
106 Возвращает { as_parser(p), f }
```

<a id="sym-1753035"></a>

## boost::spirit::x3::_val

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/call.hpp, строка 22 · function

```
decltype(auto) boost::spirit::x3::_val(Context const & context)
```

AST · строки 22–25

```
24 Возвращает x3::get<rule_val_context_tag>(context)
```

<a id="sym-1753036"></a>

## boost::spirit::x3::_where

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/call.hpp, строка 31 · function

```
decltype(auto) boost::spirit::x3::_where(Context const & context)
```

AST · строки 31–34

```
33 Возвращает x3::get<where_context_tag>(context)
```

<a id="sym-1753037"></a>

## boost::spirit::x3::_attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/call.hpp, строка 40 · function

```
decltype(auto) boost::spirit::x3::_attr(Context const & context)
```

AST · строки 40–43

```
42 Возвращает x3::get<attr_context_tag>(context)
```

<a id="sym-1753038"></a>

## boost::spirit::x3::detail::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/call.hpp, строка 49 · function

```
auto boost::spirit::x3::detail::call(F f,Context const & context,mpl::true_)
```

Возвращает результат f с аргументами context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает f(context)
```

<a id="sym-1753039"></a>

## boost::spirit::x3::detail::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/call.hpp, строка 55 · function

```
auto boost::spirit::x3::detail::call(F f,Context const &,mpl::false_)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает f()
```

<a id="sym-1753040"></a>

## boost::spirit::x3::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/call.hpp, строка 64 · function

```
auto boost::spirit::x3::call(F f,Iterator & first,Iterator const & last,Context const & context,RuleContext & rcontext,Attribute & attr)
```

AST · строки 64–73

```
68 Объявляет — boost::iterator_range<Iterator> rng(first, last);
69 Объявляет — auto val_context = make_context<rule_val_context_tag>(rcontext, context);
70 Объявляет — auto where_context = make_context<where_context_tag>(rng, val_context);
71 Объявляет — auto attr_context = make_context<attr_context_tag>(attr, where_context);
72 Возвращает detail::call(f, attr_context, is_callable<F(decltype(attr_context) const&)>())
```

<a id="sym-1753041"></a>

## boost::spirit::x3::detail::save_to_assoc_attr::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 36 · function

```
void boost::spirit::x3::detail::save_to_assoc_attr::call(const Key,Value & value,Attribute & attr)
```

AST · строки 36–39

```
38 Вызывает traits::move_to(value, fusion::at_key<Key>(attr))
```

<a id="sym-1753042"></a>

## boost::spirit::x3::detail::save_to_assoc_attr::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 50 · function

```
void boost::spirit::x3::detail::save_to_assoc_attr::call(const variant_t key,Value & value,Attribute & attr)
```

AST · строки 50–53

```
52 Вызывает apply_visitor(saver_visitor<Attribute, Value>(attr, value), key)
```

<a id="sym-1753043"></a>

## boost::spirit::x3::detail::saver_visitor::saver_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 59 · function

```
boost::spirit::x3::detail::saver_visitor::saver_visitor(Attribute & attr,Value & value)
```

AST · строки 59–60

```
60 Инициализирует — : attr(attr), value(value)
60 Пустое тело функции.
```

<a id="sym-1753044"></a>

## boost::spirit::x3::detail::saver_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 66 · function

```
void boost::spirit::x3::detail::saver_visitor::operator ()(Key) const
```

AST · строки 66–69

```
68 Вызывает save_to_assoc_attr<Key>::call(Key(), value,attr)
```

<a id="sym-1753045"></a>

## boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 88 · function

```
bool boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_x(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::false_)
```

AST · строки 88–103

```
94 Операция — using value_type = typename traits::container_value<Attribute>::type;
95 Объявляет — value_type val{};
97 Если (!parser.parse(first, last, context, rcontext, val))
98   Возвращает false
101 Вызывает traits::push_back(attr, static_cast<value_type&&>(val))
102 Возвращает true
```

<a id="sym-1753046"></a>

## boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 108 · function

```
bool boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_x(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::true_)
```

Возвращает результат parser.parse с аргументами first, last, context, rcontext, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–114

```
113 Возвращает parser.parse(first, last, context, rcontext, attr)
```

<a id="sym-1753047"></a>

## boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 119 · function

```
bool boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr)
```

AST · строки 119–130

```
124 Операция — typedef parser_accepts_container<Parser, Attribute, Context> parser_accepts_container;
128 Возвращает call_synthesize_x(parser, first, last, context, rcontext, attr , parser_accepts_container())
```

<a id="sym-1753048"></a>

## boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_into_fusion_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 135 · function

```
bool boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_into_fusion_seq(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::false_)
```

AST · строки 135–143

```
139 Операция — static_assert(traits::has_size<Attribute, 1>::value, "Expecting a single element fusion sequence");
141 Возвращает call_synthesize(parser, first, last, context, rcontext, fusion::front(attr))
```

<a id="sym-1753049"></a>

## boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_into_fusion_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 147 · function

```
bool boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_into_fusion_seq(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::true_)
```

AST · строки 147–166

```
152 Операция — using attribute_type = typename traits::attribute_of<Parser, Context>::type;
153 Операция — static_assert(traits::has_size<attribute_type, 2>::value, "To parse directly into fusion map parser must produce 2 element attr");
157 Операция — using key = typename std::remove_reference< typename fusion::result_of::front<attribute_type>::type>::type;
160 Объявляет — attribute_type attr_;
161 Если (!parser.parse(first, last, context, rcontext, attr_))
162   Возвращает false
164 Вызывает save_to_assoc_attr<key>::call(fusion::front(attr_), fusion::back(attr_), attr)
165 Возвращает true
```

<a id="sym-1753050"></a>

## boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_dispatch_by_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 169 · function

```
bool boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_dispatch_by_seq(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::true_)
```

AST · строки 169–176

```
173 Возвращает call_synthesize_into_fusion_seq( parser, first, last, context, rcontext, attr , fusion::traits::is_associative<Attribute>())
```

<a id="sym-1753051"></a>

## boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_dispatch_by_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 179 · function

```
bool boost::spirit::x3::detail::parse_into_container_base_impl::call_synthesize_dispatch_by_seq(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::false_)
```

Возвращает результат call_synthesize с аргументами parser, first, last, context, rcontext, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–184

```
183 Возвращает call_synthesize(parser, first, last, context, rcontext, attr)
```

<a id="sym-1753052"></a>

## boost::spirit::x3::detail::parse_into_container_base_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 188 · function

```
bool boost::spirit::x3::detail::parse_into_container_base_impl::call(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::true_)
```

AST · строки 188–194

```
192 Возвращает call_synthesize_dispatch_by_seq(parser, first, last, context, rcontext, attr , fusion::traits::is_sequence<Attribute>())
```

<a id="sym-1753053"></a>

## boost::spirit::x3::detail::parse_into_container_base_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 198 · function

```
bool boost::spirit::x3::detail::parse_into_container_base_impl::call(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute &,mpl::false_)
```

Возвращает результат parser.parse с аргументами first, last, context, rcontext, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–204

```
203 Возвращает parser.parse(first, last, context, rcontext, unused)
```

<a id="sym-1753054"></a>

## boost::spirit::x3::detail::parse_into_container_base_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 210 · function

```
bool boost::spirit::x3::detail::parse_into_container_base_impl::call(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr)
```

AST · строки 210–216

```
214 Возвращает call(parser, first, last, context, rcontext, attr , mpl::bool_<traits::has_attribute<Parser, Context>::value>())
```

<a id="sym-1753055"></a>

## boost::spirit::x3::detail::parse_into_container_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 239 · function

```
bool boost::spirit::x3::detail::parse_into_container_impl::call(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::false_)
```

AST · строки 239–246

```
244 Возвращает parse_into_container_base_impl<Parser>::call( parser, first, last, context, rcontext, attr)
```

<a id="sym-1753056"></a>

## boost::spirit::x3::detail::parse_into_container_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 249 · function

```
bool boost::spirit::x3::detail::parse_into_container_impl::call(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,unused_type attr,mpl::true_)
```

Возвращает результат parser.parse с аргументами first, last, context, rcontext, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–255

```
254 Возвращает parser.parse(first, last, context, rcontext, attr)
```

<a id="sym-1753057"></a>

## boost::spirit::x3::detail::parse_into_container_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 258 · function

```
bool boost::spirit::x3::detail::parse_into_container_impl::call(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::true_)
```

AST · строки 258–271

```
263 Если (traits::is_empty(attr))
264   Возвращает parser.parse(first, last, context, rcontext, attr)
265 Объявляет — Attribute rest;
266 Объявляет — bool r = parser.parse(first, last, context, rcontext, rest);
267 Если (r)
268   Вызывает traits::append(attr, std::make_move_iterator(rest.begin()), std::make_move_iterator(rest.end()))
270 Возвращает r
```

<a id="sym-1753058"></a>

## boost::spirit::x3::detail::parse_into_container_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 274 · function

```
bool boost::spirit::x3::detail::parse_into_container_impl::call(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr)
```

AST · строки 274–293

```
278 Операция — typedef parser_accepts_container< Parser, Attribute, Context> parser_accepts_container;
282 Операция — typedef parser_attr_is_substitute_for_container_value< Parser, Iterator, Attribute, Context> parser_attr_is_substitute_for_container_value;
286 Операция — typedef mpl::or_< parser_accepts_container , mpl::not_<parser_attr_is_substitute_for_container_value>> pass_attibute_as_is;
291 Возвращает call(parser, first, last, context, rcontext, attr, pass_attibute_as_is())
```

<a id="sym-1753059"></a>

## boost::spirit::x3::detail::parse_into_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/detail/parse_into_container.hpp, строка 298 · function

```
bool boost::spirit::x3::detail::parse_into_container(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr)
```

AST · строки 298–305

```
303 Возвращает parse_into_container_impl<Parser, Context, RContext>::call( parser, first, last, context, rcontext, attr)
```

<a id="sym-1753060"></a>

## boost::spirit::x3::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parse.hpp, строка 20 · function

```
bool boost::spirit::x3::parse_main(Iterator & first,Iterator last,Parser const & p,Attribute & attr)
```

AST · строки 20–37

```
30 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ReadableIteratorConcept<Iterator>))
31 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ForwardTraversalConcept<Iterator>))
36 Возвращает as_parser(p).parse(first, last, unused, unused, attr)
```

<a id="sym-1753061"></a>

## boost::spirit::x3::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parse.hpp, строка 42 · function

```
bool boost::spirit::x3::parse(Iterator & first,Iterator last,Parser const & p,Attribute & attr)
```

Возвращает результат parse_main с аргументами first, last, p, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–49

```
48 Возвращает parse_main(first, last, p, attr)
```

<a id="sym-1753062"></a>

## boost::spirit::x3::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parse.hpp, строка 54 · function

```
bool boost::spirit::x3::parse(Iterator const & first_,Iterator last,Parser const & p,Attribute & attr)
```

AST · строки 54–62

```
60 Объявляет — Iterator first = first_;
61 Возвращает parse_main(first, last, p, attr)
```

<a id="sym-1753063"></a>

## boost::spirit::x3::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parse.hpp, строка 67 · function

```
bool boost::spirit::x3::parse(Iterator & first,Iterator last,Parser const & p)
```

Возвращает результат parse_main с аргументами first, last, p, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–73

```
72 Возвращает parse_main(first, last, p, unused)
```

<a id="sym-1753064"></a>

## boost::spirit::x3::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parse.hpp, строка 78 · function

```
bool boost::spirit::x3::parse(Iterator const & first_,Iterator last,Parser const & p)
```

AST · строки 78–85

```
83 Объявляет — Iterator first = first_;
84 Возвращает parse_main(first, last, p, unused)
```

<a id="sym-1753065"></a>

## boost::spirit::x3::phrase_parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parse.hpp, строка 97 · function

```
bool boost::spirit::x3::phrase_parse_main(Iterator & first,Iterator last,Parser const & p,Skipper const & s,Attribute & attr,skip_flag post_skip=skip_flag::post_skip)
```

AST · строки 97–123

```
109 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ReadableIteratorConcept<Iterator>))
110 Вызывает BOOST_CONCEPT_ASSERT((boost_concepts::ForwardTraversalConcept<Iterator>))
112 Операция — static_assert(!std::is_same<Skipper, unused_type>::value, "Error! Skipper cannot be unused_type.");
118 Объявляет — auto skipper_ctx = make_context<skipper_tag>(as_parser(s));
119 Объявляет — bool r = as_parser(p).parse(first, last, skipper_ctx, unused, attr);
120 Если (post_skip == skip_flag::post_skip)
121   Вызывает x3::skip_over(first, last, skipper_ctx)
122 Возвращает r
```

<a id="sym-1753066"></a>

## boost::spirit::x3::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parse.hpp, строка 128 · function

```
bool boost::spirit::x3::phrase_parse(Iterator & first,Iterator last,Parser const & p,Skipper const & s,Attribute & attr,skip_flag post_skip=skip_flag::post_skip)
```

Возвращает результат phrase_parse_main с аргументами first, last, p, s, attr, post_skip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–137

```
136 Возвращает phrase_parse_main(first, last, p, s, attr, post_skip)
```

<a id="sym-1753067"></a>

## boost::spirit::x3::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parse.hpp, строка 142 · function

```
bool boost::spirit::x3::phrase_parse(Iterator const & first_,Iterator last,Parser const & p,Skipper const & s,Attribute & attr,skip_flag post_skip=skip_flag::post_skip)
```

AST · строки 142–152

```
150 Объявляет — Iterator first = first_;
151 Возвращает phrase_parse_main(first, last, p, s, attr, post_skip)
```

<a id="sym-1753068"></a>

## boost::spirit::x3::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parse.hpp, строка 157 · function

```
bool boost::spirit::x3::phrase_parse(Iterator & first,Iterator last,Parser const & p,Skipper const & s,skip_flag post_skip=skip_flag::post_skip)
```

Возвращает результат phrase_parse_main с аргументами first, last, p, s, unused, post_skip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–165

```
164 Возвращает phrase_parse_main(first, last, p, s, unused, post_skip)
```

<a id="sym-1753069"></a>

## boost::spirit::x3::phrase_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parse.hpp, строка 170 · function

```
bool boost::spirit::x3::phrase_parse(Iterator const & first_,Iterator last,Parser const & p,Skipper const & s,skip_flag post_skip=skip_flag::post_skip)
```

AST · строки 170–179

```
177 Объявляет — Iterator first = first_;
178 Возвращает phrase_parse_main(first, last, p, s, unused, post_skip)
```

<a id="sym-1753070"></a>

## boost::spirit::x3::parser::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 47 · function

```
Derived const & boost::spirit::x3::parser::derived() const
```

Границы Ctags · строки 47–50

```
49 Возвращает *static_cast<Derived const*>(this)
```

<a id="sym-1753071"></a>

## boost::spirit::x3::parser::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 53 · function

```
action<Derived,Action> boost::spirit::x3::parser::operator [](Action f) const
```

AST · строки 53–56

```
55 Возвращает { this->derived(), f }
```

<a id="sym-1753072"></a>

## boost::spirit::x3::parser::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 59 · function

```
guard<Derived,Handler> boost::spirit::x3::parser::on_error(Handler f) const
```

AST · строки 59–62

```
61 Возвращает { this->derived(), f }
```

<a id="sym-1753073"></a>

## boost::spirit::x3::unary_parser::unary_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 75 · function

```
boost::spirit::x3::unary_parser::unary_parser(Subject const & subject)
```

AST · строки 75–76

```
76 Инициализирует — : subject(subject)
76 Пустое тело функции.
```

<a id="sym-1753074"></a>

## boost::spirit::x3::unary_parser::get_unary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 78 · function

```
unary_parser const & boost::spirit::x3::unary_parser::get_unary() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 78–78

```
78 Возвращает *this
```

<a id="sym-1753075"></a>

## boost::spirit::x3::binary_parser::binary_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 92 · function

```
boost::spirit::x3::binary_parser::binary_parser(Left const & left,Right const & right)
```

AST · строки 92–93

```
93 Инициализирует — : left(left), right(right)
93 Пустое тело функции.
```

<a id="sym-1753076"></a>

## boost::spirit::x3::binary_parser::get_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 95 · function

```
binary_parser const & boost::spirit::x3::binary_parser::get_binary() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 95–95

```
95 Возвращает *this
```

<a id="sym-1753077"></a>

## boost::spirit::x3::extension::detail::as_parser_guard::as_spirit_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 110 · prototype

```
void boost::spirit::x3::extension::detail::as_parser_guard::as_spirit_parser(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1753078"></a>

## boost::spirit::x3::extension::detail::as_parser_guard::deduce_as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 123 · function

```
type boost::spirit::x3::extension::detail::as_parser_guard::deduce_as_parser::call(T const & v)
```

Возвращает результат as_spirit_parser с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает as_spirit_parser(v)
```

<a id="sym-1753079"></a>

## boost::spirit::x3::extension::as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 143 · function

```
type boost::spirit::x3::extension::as_parser::call(unused_type)
```

AST · строки 143–146

```
145 Возвращает unused
```

<a id="sym-1753080"></a>

## boost::spirit::x3::extension::as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 155 · function

```
type boost::spirit::x3::extension::as_parser::call(Derived const & p)
```

AST · строки 155–158

```
157 Возвращает p
```

<a id="sym-1753081"></a>

## boost::spirit::x3::extension::as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 166 · function

```
type boost::spirit::x3::extension::as_parser::call(parser<Derived> const & p)
```

Возвращает результат p.derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает p.derived()
```

<a id="sym-1753082"></a>

## boost::spirit::x3::as_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 175 · function

```
extension::as_parser<T>::type boost::spirit::x3::as_parser(T const & x)
```

AST · строки 175–178

```
177 Возвращает extension::as_parser<T>::call(x)
```

<a id="sym-1753083"></a>

## boost::spirit::x3::as_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 182 · function

```
Derived const & boost::spirit::x3::as_parser(parser<Derived> const & p)
```

Возвращает результат p.derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает p.derived()
```

<a id="sym-1753084"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 201 · function

```
std::string boost::spirit::x3::get_info::operator ()(Parser const &) const
```

AST · строки 201–208

```
203 Ветка препроцессора — #if !defined(BOOST_SPIRIT_X3_NO_RTTI)
204   Возвращает typeid(Parser).name()
205   Ветка препроцессора — #else
206     Возвращает "undefined"
```

<a id="sym-1753085"></a>

## boost::spirit::x3::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/parser.hpp, строка 212 · function

```
std::string boost::spirit::x3::what(Parser const & p)
```

AST · строки 212–215

```
214 Возвращает get_info<Parser>()(p)
```

<a id="sym-1753086"></a>

## boost::spirit::x3::proxy::proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/proxy.hpp, строка 24 · function

```
boost::spirit::x3::proxy::proxy(Subject const & subject)
```

AST · строки 24–25

```
25 Инициализирует — : unary_parser<Subject, Derived>(subject)
25 Пустое тело функции.
```

<a id="sym-1753087"></a>

## boost::spirit::x3::proxy::parse_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/proxy.hpp, строка 31 · function

```
bool boost::spirit::x3::proxy::parse_subject(Iterator & first,Iterator const & last,Context const & context,RuleContext & rcontext,Attribute & attr,Category) const
```

AST · строки 31–36

```
34 Вызывает this->subject.parse(first, last, context, rcontext, attr)
35 Возвращает !has_expectation_failure(context)
```

<a id="sym-1753088"></a>

## boost::spirit::x3::proxy::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/proxy.hpp, строка 41 · function

```
bool boost::spirit::x3::proxy::parse(Iterator & first,Iterator const & last,Context const & context,RuleContext & rcontext,Attribute & attr) const
```

AST с фрагментами · строки 41–46

```
44 Возвращает this->derived().parse_subject(first, last, context, rcontext, attr , typename traits::attribute_category<Attribute>::type())
```

<a id="sym-1753089"></a>

## boost::spirit::x3::unused_skipper::unused_skipper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/skip_over.hpp, строка 33 · function

```
boost::spirit::x3::unused_skipper::unused_skipper(Skipper const & skipper)
```

AST · строки 33–34

```
34 Инициализирует — : skipper(skipper)
34 Пустое тело функции.
```

<a id="sym-1753090"></a>

## boost::spirit::x3::detail::get_unused_skipper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/skip_over.hpp, строка 54 · function

```
Skipper const & boost::spirit::x3::detail::get_unused_skipper(Skipper const & skipper)
```

AST · строки 54–57

```
56 Возвращает skipper
```

<a id="sym-1753091"></a>

## boost::spirit::x3::detail::get_unused_skipper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/skip_over.hpp, строка 60 · function

```
Skipper const & boost::spirit::x3::detail::get_unused_skipper(unused_skipper<Skipper> const & unused_skipper)
```

AST · строки 60–63

```
62 Возвращает unused_skipper.skipper
```

<a id="sym-1753092"></a>

## boost::spirit::x3::detail::skip_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/skip_over.hpp, строка 66 · function

```
void boost::spirit::x3::detail::skip_over(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper)
```

AST · строки 66–127

```
69 Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
70   Вызывает boost::ignore_unused(context)
71   Цикл с условием — while (skipper.parse(first, last, unused, unused, unused)) /* loop */
72     Операция — ;
73   Ветка препроцессора — #else
74     Если (std::is_same_v<expectation_failure_t<Context>, unused_type>)
90       Цикл с условием — while (skipper.parse(first, last, unused, unused, unused)) /* loop */
91         Операция — ;
93     Иначе
120       Объявляет — auto const local_ctx = make_context<expectation_failure_tag>( x3::get<expectation_failure_tag>(context));
123       Цикл с условием — while (skipper.parse(first, last, local_ctx, unused, unused)) /* loop */
124         Операция — ;
```

<a id="sym-1753093"></a>

## boost::spirit::x3::detail::skip_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/skip_over.hpp, строка 130 · function

```
void boost::spirit::x3::detail::skip_over(Iterator &,Iterator const &,Context &,unused_type)
```

AST · строки 130–132

```
131 Пустое тело функции.
```

<a id="sym-1753094"></a>

## boost::spirit::x3::detail::skip_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/skip_over.hpp, строка 135 · function

```
void boost::spirit::x3::detail::skip_over(Iterator &,Iterator const &,Context &,unused_skipper<Skipper> const &)
```

AST · строки 135–138

```
137 Пустое тело функции.
```

<a id="sym-1753095"></a>

## boost::spirit::x3::skip_over

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/core/skip_over.hpp, строка 153 · function

```
void boost::spirit::x3::skip_over(Iterator & first,Iterator const & last,Context & context)
```

AST · строки 153–157

```
156 Вызывает detail::skip_over(first, last, context, x3::get<skipper_tag>(context))
```

<a id="sym-1753096"></a>

## boost::spirit::x3::confix_directive::confix_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/confix.hpp, строка 28 · function

```
boost::spirit::x3::confix_directive::confix_directive(Prefix const & prefix,Subject const & subject,Postfix const & postfix)
```

AST · строки 28–35

```
30 Инициализирует — : base_type(subject), prefix(prefix), postfix(postfix)
34 Пустое тело функции.
```

<a id="sym-1753097"></a>

## boost::spirit::x3::confix_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/confix.hpp, строка 39 · function

```
bool boost::spirit::x3::confix_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 39–62

```
43 Объявляет — Iterator save = first;
45 Если (!(prefix.parse(first, last, context, rcontext, unused) && this->subject.parse(first, last, context, rcontext, attr) && postfix.parse(first, last, context, rcontext, unused)))
49   Ветка препроцессора — #if !BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
50     Если (has_expectation_failure(context))
53       Возвращает false
57   Записывает в first значение save
58   Возвращает false
61 Возвращает true
```

<a id="sym-1753098"></a>

## boost::spirit::x3::confix_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/confix.hpp, строка 74 · function

```
confix_directive<Prefix,typename extension::as_parser<Subject>::value_type,Postfix> boost::spirit::x3::confix_gen::operator [](Subject const & subject) const
```

AST · строки 74–77

```
76 Возвращает { prefix, as_parser(subject), postfix }
```

<a id="sym-1753099"></a>

## boost::spirit::x3::confix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/confix.hpp, строка 87 · function

```
confix_gen<typename extension::as_parser<Prefix>::value_type,typename extension::as_parser<Postfix>::value_type> boost::spirit::x3::confix(Prefix const & prefix,Postfix const & postfix)
```

AST · строки 87–90

```
89 Возвращает { as_parser(prefix), as_parser(postfix) }
```

<a id="sym-1753100"></a>

## boost::spirit::x3::expect_directive::expect_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/expect.hpp, строка 25 · function

```
boost::spirit::x3::expect_directive::expect_directive(Subject const & subject)
```

AST · строки 25–26

```
26 Инициализирует — : base_type(subject)
26 Пустое тело функции.
```

<a id="sym-1753101"></a>

## boost::spirit::x3::expect_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/expect.hpp, строка 30 · function

```
bool boost::spirit::x3::expect_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 30–49

```
33 Объявляет — bool const r = this->subject.parse(first, last, context, rcontext, attr);
35 Если (!r)
37   Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
38     Вызывает boost::throw_exception( expectation_failure<Iterator>( first, what(this->subject)))
41     Ветка препроцессора — #else
42       Если (!has_expectation_failure(context))
44         Вызывает set_expectation_failure(first, this->subject, context)
48 Возвращает r
```

<a id="sym-1753102"></a>

## boost::spirit::x3::expect_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/expect.hpp, строка 56 · function

```
expect_directive<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::expect_gen::operator [](Subject const & subject) const
```

AST · строки 56–59

```
58 Возвращает { as_parser(subject) }
```

<a id="sym-1753103"></a>

## boost::spirit::x3::detail::parse_into_container_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/expect.hpp, строка 72 · function

```
bool boost::spirit::x3::detail::parse_into_container_impl::call(expect_directive<Subject> const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr)
```

AST · строки 72–94

```
77 Объявляет — bool const r = parse_into_container( parser.subject, first, last, context, rcontext, attr);
80 Если (!r)
82   Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
83     Вызывает boost::throw_exception( expectation_failure<Iterator>( first, what(parser.subject)))
86     Ветка препроцессора — #else
87       Если (!has_expectation_failure(context))
89         Вызывает set_expectation_failure(first, parser.subject, context)
93 Возвращает r
```

<a id="sym-1753104"></a>

## boost::spirit::x3::lexeme_directive::lexeme_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/lexeme.hpp, строка 26 · function

```
boost::spirit::x3::lexeme_directive::lexeme_directive(Subject const & subject)
```

AST · строки 26–27

```
27 Инициализирует — : base_type(subject)
27 Пустое тело функции.
```

<a id="sym-1753105"></a>

## boost::spirit::x3::lexeme_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/lexeme.hpp, строка 32 · function

```
enable_if<has_skipper<Context>,bool>::type boost::spirit::x3::lexeme_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 32–48

```
35 Вызывает x3::skip_over(first, last, context)
36 Объявляет — auto const& skipper = x3::get<skipper_tag>(context);
38 Операция — typedef unused_skipper< typename remove_reference<decltype(skipper)>::type> unused_skipper_type;
41 Объявляет — unused_skipper_type unused_skipper(skipper);
43 Возвращает this->subject.parse( first, last , make_context<skipper_tag>(unused_skipper, context) , rcontext , attr)
```

<a id="sym-1753106"></a>

## boost::spirit::x3::lexeme_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/lexeme.hpp, строка 53 · function

```
disable_if<has_skipper<Context>,bool>::type boost::spirit::x3::lexeme_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

Возвращает результат this->subject.parse с аргументами  first, last , context , rcontext , attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–62

```
57 Возвращает this->subject.parse( first, last , context , rcontext , attr)
```

<a id="sym-1753107"></a>

## boost::spirit::x3::lexeme_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/lexeme.hpp, строка 69 · function

```
lexeme_directive<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::lexeme_gen::operator [](Subject const & subject) const
```

AST · строки 69–72

```
71 Возвращает { as_parser(subject) }
```

<a id="sym-1753108"></a>

## boost::spirit::x3::matches_directive::matches_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/matches.hpp, строка 27 · function

```
boost::spirit::x3::matches_directive::matches_directive(Subject const & subject)
```

AST · строки 27–27

```
27 Инициализирует — : base_type(subject)
27 Пустое тело функции.
```

<a id="sym-1753109"></a>

## boost::spirit::x3::matches_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/matches.hpp, строка 31 · function

```
bool boost::spirit::x3::matches_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 31–43

```
34 Объявляет — bool const result = this->subject.parse( first, last, context, rcontext, unused);
37 Ветка препроцессора — #if !BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
38   Если (has_expectation_failure(context))
38     Возвращает false
41 Вызывает traits::move_to(result, attr)
42 Возвращает true
```

<a id="sym-1753110"></a>

## boost::spirit::x3::matches_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/matches.hpp, строка 50 · function

```
matches_directive<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::matches_gen::operator [](Subject const & subject) const
```

AST · строки 50–53

```
52 Возвращает { as_parser(subject) }
```

<a id="sym-1753111"></a>

## boost::spirit::x3::no_case_directive::no_case_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/no_case.hpp, строка 25 · function

```
boost::spirit::x3::no_case_directive::no_case_directive(Subject const & subject)
```

AST · строки 25–26

```
26 Инициализирует — : base_type(subject)
26 Пустое тело функции.
```

<a id="sym-1753112"></a>

## boost::spirit::x3::no_case_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/no_case.hpp, строка 30 · function

```
bool boost::spirit::x3::no_case_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 30–38

```
33 Возвращает this->subject.parse( first, last , make_context<no_case_tag>(no_case_compare_, context) , rcontext , attr)
```

<a id="sym-1753113"></a>

## boost::spirit::x3::no_case_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/no_case.hpp, строка 45 · function

```
no_case_directive<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::no_case_gen::operator [](Subject const & subject) const
```

AST · строки 45–48

```
47 Возвращает { as_parser(subject) }
```

<a id="sym-1753114"></a>

## boost::spirit::x3::no_skip_directive::no_skip_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/no_skip.hpp, строка 29 · function

```
boost::spirit::x3::no_skip_directive::no_skip_directive(Subject const & subject)
```

AST · строки 29–30

```
30 Инициализирует — : base_type(subject)
30 Пустое тело функции.
```

<a id="sym-1753115"></a>

## boost::spirit::x3::no_skip_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/no_skip.hpp, строка 35 · function

```
enable_if<has_skipper<Context>,bool>::type boost::spirit::x3::no_skip_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 35–50

```
38 Объявляет — auto const& skipper = x3::get<skipper_tag>(context);
40 Операция — typedef unused_skipper< typename remove_reference<decltype(skipper)>::type> unused_skipper_type;
43 Объявляет — unused_skipper_type unused_skipper(skipper);
45 Возвращает this->subject.parse( first, last , make_context<skipper_tag>(unused_skipper, context) , rcontext , attr)
```

<a id="sym-1753116"></a>

## boost::spirit::x3::no_skip_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/no_skip.hpp, строка 54 · function

```
disable_if<has_skipper<Context>,bool>::type boost::spirit::x3::no_skip_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

Возвращает результат this->subject.parse с аргументами  first, last , context , rcontext , attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–62

```
57 Возвращает this->subject.parse( first, last , context , rcontext , attr)
```

<a id="sym-1753117"></a>

## boost::spirit::x3::no_skip_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/no_skip.hpp, строка 69 · function

```
no_skip_directive<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::no_skip_gen::operator [](Subject const & subject) const
```

AST · строки 69–72

```
71 Возвращает { as_parser(subject) }
```

<a id="sym-1753118"></a>

## boost::spirit::x3::omit_directive::omit_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/omit.hpp, строка 27 · function

```
boost::spirit::x3::omit_directive::omit_directive(Subject const & subject)
```

AST · строки 27–28

```
28 Инициализирует — : base_type(subject)
28 Пустое тело функции.
```

<a id="sym-1753119"></a>

## boost::spirit::x3::omit_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/omit.hpp, строка 31 · function

```
bool boost::spirit::x3::omit_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,unused_type) const
```

Возвращает результат this->subject.parse с аргументами first, last, context, rcontext, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–35

```
34 Возвращает this->subject.parse(first, last, context, rcontext, unused)
```

<a id="sym-1753120"></a>

## boost::spirit::x3::omit_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/omit.hpp, строка 42 · function

```
omit_directive<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::omit_gen::operator [](Subject const & subject) const
```

AST · строки 42–45

```
44 Возвращает { as_parser(subject) }
```

<a id="sym-1753121"></a>

## boost::spirit::x3::raw_directive::raw_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/raw.hpp, строка 31 · function

```
boost::spirit::x3::raw_directive::raw_directive(Subject const & subject)
```

AST · строки 31–32

```
32 Инициализирует — : base_type(subject)
32 Пустое тело функции.
```

<a id="sym-1753122"></a>

## boost::spirit::x3::raw_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/raw.hpp, строка 36 · function

```
bool boost::spirit::x3::raw_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 36–48

```
39 Вызывает x3::skip_over(first, last, context)
40 Объявляет — Iterator i = first;
41 Если (this->subject.parse(i, last, context, rcontext, unused))
43   Вызывает traits::move_to(first, i, attr)
44   Записывает в first значение i
45   Возвращает true
47 Возвращает false
```

<a id="sym-1753123"></a>

## boost::spirit::x3::raw_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/raw.hpp, строка 51 · function

```
bool boost::spirit::x3::raw_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,unused_type) const
```

Возвращает результат this->subject.parse с аргументами first, last, context, rcontext, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–55

```
54 Возвращает this->subject.parse(first, last, context, rcontext, unused)
```

<a id="sym-1753124"></a>

## boost::spirit::x3::raw_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/raw.hpp, строка 62 · function

```
raw_directive<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::raw_gen::operator [](Subject const & subject) const
```

AST · строки 62–65

```
64 Возвращает { as_parser(subject) }
```

<a id="sym-1753125"></a>

## boost::spirit::x3::traits::pseudo_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/raw.hpp, строка 78 · function

```
type boost::spirit::x3::traits::pseudo_attribute::call(Iterator & first,Iterator const & last,attribute_type)
```

AST · строки 78–81

```
80 Возвращает { first, last }
```

<a id="sym-1753126"></a>

## boost::spirit::x3::detail::exact_count::got_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 24 · function

```
bool boost::spirit::x3::detail::exact_count::got_max(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда exact_value.

AST · строки 24–24

```
24 Возвращает i >= exact_value
```

<a id="sym-1753127"></a>

## boost::spirit::x3::detail::exact_count::got_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 25 · function

```
bool boost::spirit::x3::detail::exact_count::got_min(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда exact_value.

AST · строки 25–25

```
25 Возвращает i >= exact_value
```

<a id="sym-1753128"></a>

## boost::spirit::x3::detail::finite_count::got_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 34 · function

```
bool boost::spirit::x3::detail::finite_count::got_max(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда max_value.

AST · строки 34–34

```
34 Возвращает i >= max_value
```

<a id="sym-1753129"></a>

## boost::spirit::x3::detail::finite_count::got_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 35 · function

```
bool boost::spirit::x3::detail::finite_count::got_min(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда min_value.

AST · строки 35–35

```
35 Возвращает i >= min_value
```

<a id="sym-1753130"></a>

## boost::spirit::x3::detail::infinite_count::got_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 45 · function

```
bool boost::spirit::x3::detail::infinite_count::got_max(T) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1753131"></a>

## boost::spirit::x3::detail::infinite_count::got_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 46 · function

```
bool boost::spirit::x3::detail::infinite_count::got_min(T i) const
```

Результат определяет оператор >= для левого операнда i и правого операнда min_value.

AST · строки 46–46

```
46 Возвращает i >= min_value
```

<a id="sym-1753132"></a>

## boost::spirit::x3::repeat_directive::repeat_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 61 · function

```
boost::spirit::x3::repeat_directive::repeat_directive(Subject const & subject,RepeatCountLimit const & repeat_limit_)
```

AST · строки 61–64

```
62 Инициализирует — : base_type(subject) , repeat_limit(repeat_limit_)
64 Пустое тело функции.
```

<a id="sym-1753133"></a>

## boost::spirit::x3::repeat_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 68 · function

```
bool boost::spirit::x3::repeat_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 68–91

```
72 Объявляет — Iterator local_iterator = first;
73 Объявляет — typename RepeatCountLimit::type i{};
74 Цикл — for (/**/; !repeat_limit.got_min(i); ++i)
76   Если (!detail::parse_into_container( this->subject, local_iterator, last, context, rcontext, attr))
78     Возвращает false
81 Записывает в first значение local_iterator
83 Цикл — for (/**/; !repeat_limit.got_max(i); ++i)
85   Если (!detail::parse_into_container( this->subject, first, last, context, rcontext, attr))
87     Выходит из ближайшего цикла или switch — break;
90 Возвращает !has_expectation_failure(context)
```

<a id="sym-1753134"></a>

## boost::spirit::x3::repeat_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 103 · function

```
auto boost::spirit::x3::repeat_gen::operator [](Subject const & subject) const
```

AST · строки 103–106

```
105 Возвращает *as_parser(subject)
```

<a id="sym-1753135"></a>

## boost::spirit::x3::repeat_gen::repeat_gen_lvl1::repeat_gen_lvl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 111 · function

```
boost::spirit::x3::repeat_gen::repeat_gen_lvl1::repeat_gen_lvl1(T && repeat_limit_)
```

AST · строки 111–113

```
112 Инициализирует — : repeat_limit(repeat_limit_)
113 Пустое тело функции.
```

<a id="sym-1753136"></a>

## boost::spirit::x3::repeat_gen::repeat_gen_lvl1::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 117 · function

```
repeat_directive<typename extension::as_parser<Subject>::value_type,T> boost::spirit::x3::repeat_gen::repeat_gen_lvl1::operator [](Subject const & subject) const
```

AST · строки 117–120

```
119 Возвращает { as_parser(subject),repeat_limit }
```

<a id="sym-1753137"></a>

## boost::spirit::x3::repeat_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 127 · function

```
repeat_gen_lvl1<detail::exact_count<T>> boost::spirit::x3::repeat_gen::operator ()(T const exact) const
```

AST · строки 127–130

```
129 Возвращает { detail::exact_count<T>{exact} }
```

<a id="sym-1753138"></a>

## boost::spirit::x3::repeat_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 134 · function

```
repeat_gen_lvl1<detail::finite_count<T>> boost::spirit::x3::repeat_gen::operator ()(T const min_val,T const max_val) const
```

AST · строки 134–137

```
136 Возвращает { detail::finite_count<T>{min_val,max_val} }
```

<a id="sym-1753139"></a>

## boost::spirit::x3::repeat_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/repeat.hpp, строка 141 · function

```
repeat_gen_lvl1<detail::infinite_count<T>> boost::spirit::x3::repeat_gen::operator ()(T const min_val,inf_type const &) const
```

AST · строки 141–144

```
143 Возвращает { detail::infinite_count<T>{min_val} }
```

<a id="sym-1753140"></a>

## boost::spirit::x3::seek_directive::seek_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/seek.hpp, строка 25 · function

```
boost::spirit::x3::seek_directive::seek_directive(Subject const & subject)
```

AST · строки 25–26

```
25 Инициализирует — : base_type(subject)
26 Пустое тело функции.
```

<a id="sym-1753141"></a>

## boost::spirit::x3::seek_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/seek.hpp, строка 30 · function

```
bool boost::spirit::x3::seek_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 30–53

```
34 Цикл — for (Iterator current(first);; ++current)
36   Если (this->subject.parse(current, last, context, rcontext, attr))
38     Записывает в first значение current
39     Возвращает true
42   Ветка препроцессора — #if !BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
43     Если (has_expectation_failure(context))
45       Возвращает false
50   Если (current == last)
51     Возвращает false
```

<a id="sym-1753142"></a>

## boost::spirit::x3::seek_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/seek.hpp, строка 60 · function

```
seek_directive<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::seek_gen::operator [](Subject const & subject) const
```

AST · строки 60–63

```
62 Возвращает { as_parser(subject) }
```

<a id="sym-1753143"></a>

## boost::spirit::x3::reskip_directive::reskip_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/skip.hpp, строка 28 · function

```
boost::spirit::x3::reskip_directive::reskip_directive(Subject const & subject)
```

AST · строки 28–29

```
29 Инициализирует — : base_type(subject)
29 Пустое тело функции.
```

<a id="sym-1753144"></a>

## boost::spirit::x3::reskip_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/skip.hpp, строка 34 · function

```
disable_if<has_skipper<Context>,bool>::type boost::spirit::x3::reskip_directive::parse(Iterator & first,Iterator const & last,Context & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 34–51

```
37 Объявляет — auto const& skipper = detail::get_unused_skipper(x3::get<skipper_tag>(context));
40 Объявляет — auto const local_ctx = make_context<skipper_tag>(skipper, context);
41 Объявляет — bool const r = this->subject.parse(first, last, local_ctx, rcontext, attr);
43 Ветка препроцессора — #if !BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
44   Если (has_expectation_failure(local_ctx))
46     Вызывает set_expectation_failure(get_expectation_failure(local_ctx), context)
50 Возвращает r
```

<a id="sym-1753145"></a>

## boost::spirit::x3::reskip_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/skip.hpp, строка 55 · function

```
enable_if<has_skipper<Context>,bool>::type boost::spirit::x3::reskip_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

Возвращает результат this->subject.parse с аргументами first, last, context, rcontext, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–59

```
58 Возвращает this->subject.parse(first, last, context, rcontext, attr)
```

<a id="sym-1753146"></a>

## boost::spirit::x3::skip_directive::skip_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/skip.hpp, строка 69 · function

```
boost::spirit::x3::skip_directive::skip_directive(Subject const & subject,Skipper const & skipper)
```

AST · строки 69–72

```
70 Инициализирует — : base_type(subject) , skipper(skipper)
72 Пустое тело функции.
```

<a id="sym-1753147"></a>

## boost::spirit::x3::skip_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/skip.hpp, строка 75 · function

```
bool boost::spirit::x3::skip_directive::parse(Iterator & first,Iterator const & last,unused_type const &,RContext & rcontext,Attribute & attr) const
```

AST · строки 75–99

```
97 Возвращает this->subject.parse(first, last, make_context<skipper_tag>(skipper), rcontext, attr)
```

<a id="sym-1753148"></a>

## boost::spirit::x3::skip_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/skip.hpp, строка 102 · function

```
bool boost::spirit::x3::skip_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 102–126

```
105 Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
106   Возвращает this->subject.parse(first, last, make_context<skipper_tag>(skipper, context), rcontext, attr)
108   Ветка препроцессора — #else
109     Операция — static_assert( !std::is_same_v<expectation_failure_t<Context>, unused_type>, "Context type was not specified for x3::expectation_failure_tag. " "You probably forgot: `x3::with<x3::expectation_failure_tag>(failure)[p]`. " "Note that you must also bind the context to your skipper.");
117     Объявляет — auto const local_ctx = make_context<skipper_tag>(skipper, context);
118     Объявляет — bool const r = this->subject.parse(first, last, local_ctx, rcontext, attr);
120     Если (has_expectation_failure(local_ctx))
122       Вызывает set_expectation_failure(get_expectation_failure(local_ctx), context)
124     Возвращает r
```

<a id="sym-1753149"></a>

## boost::spirit::x3::reskip_gen::skip_gen::skip_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/skip.hpp, строка 136 · function

```
boost::spirit::x3::reskip_gen::skip_gen::skip_gen(Skipper const & skipper)
```

AST · строки 136–137

```
137 Инициализирует — : skipper_(skipper)
137 Пустое тело функции.
```

<a id="sym-1753150"></a>

## boost::spirit::x3::reskip_gen::skip_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/skip.hpp, строка 141 · function

```
skip_directive<typename extension::as_parser<Subject>::value_type,Skipper> boost::spirit::x3::reskip_gen::skip_gen::operator [](Subject const & subject) const
```

AST · строки 141–144

```
143 Возвращает { as_parser(subject), skipper_ }
```

<a id="sym-1753151"></a>

## boost::spirit::x3::reskip_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/skip.hpp, строка 150 · function

```
skip_gen<Skipper> const boost::spirit::x3::reskip_gen::operator ()(Skipper const & skipper) const
```

AST · строки 150–153

```
152 Возвращает { skipper }
```

<a id="sym-1753152"></a>

## boost::spirit::x3::reskip_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/skip.hpp, строка 157 · function

```
reskip_directive<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::reskip_gen::operator [](Subject const & subject) const
```

AST · строки 157–160

```
159 Возвращает { as_parser(subject) }
```

<a id="sym-1753153"></a>

## boost::spirit::x3::with_value_holder::with_value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/with.hpp, строка 24 · function

```
boost::spirit::x3::with_value_holder::with_value_holder(Subject const & subject,T && val)
```

AST · строки 24–26

```
25 Инициализирует — : base_type(subject) , val(std::forward<T>(val))
26 Пустое тело функции.
```

<a id="sym-1753154"></a>

## boost::spirit::x3::with_value_holder::with_value_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/with.hpp, строка 35 · function

```
boost::spirit::x3::with_value_holder::with_value_holder(Subject const & subject,T & val)
```

AST · строки 35–37

```
36 Инициализирует — : base_type(subject) , val(val)
37 Пустое тело функции.
```

<a id="sym-1753155"></a>

## boost::spirit::x3::with_directive::with_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/with.hpp, строка 50 · function

```
boost::spirit::x3::with_directive::with_directive(Subject const & subject,T && val)
```

AST · строки 50–51

```
51 Инициализирует — : base_type(subject, std::forward<T>(val))
51 Пустое тело функции.
```

<a id="sym-1753156"></a>

## boost::spirit::x3::with_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/with.hpp, строка 55 · function

```
bool boost::spirit::x3::with_directive::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 55–63

```
58 Возвращает this->subject.parse( first, last , make_context<ID>(this->val, context) , rcontext , attr)
```

<a id="sym-1753157"></a>

## boost::spirit::x3::with_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/with.hpp, строка 73 · function

```
with_directive<typename extension::as_parser<Subject>::value_type,ID,T> boost::spirit::x3::with_gen::operator [](Subject const & subject) const
```

AST · строки 73–76

```
75 Возвращает { as_parser(subject), std::forward<T>(val) }
```

<a id="sym-1753158"></a>

## boost::spirit::x3::with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/directive/with.hpp, строка 80 · function

```
with_gen<ID,T> boost::spirit::x3::with(T && val)
```

AST · строки 80–83

```
82 Возвращает { std::forward<T>(val) }
```

<a id="sym-1753159"></a>

## boost::spirit::x3::detail::default_parse_rule_result::default_parse_rule_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 46 · function

```
boost::spirit::x3::detail::default_parse_rule_result::default_parse_rule_result(bool r)
```

AST · строки 46–47

```
47 Инициализирует — : r(r)
47 Пустое тело функции.
```

<a id="sym-1753160"></a>

## boost::spirit::x3::detail::default_parse_rule_result::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 48 · function

```
boost::spirit::x3::detail::default_parse_rule_result::operator bool() const
```

Границы Ctags · строки 48–48

```
48 Возвращает r
```

<a id="sym-1753161"></a>

## boost::spirit::x3::parse_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 57 · prototype

```
detail::default_parse_rule_result boost::spirit::x3::parse_rule(detail::rule_id<ID>,Iterator & first,Iterator const & last,Context const & context,ActualAttribute & attr)
```

[Разбор связанной реализации](symbols-1754.md#sym-1753180)

<a id="sym-1753162"></a>

## boost::spirit::x3::detail::context_debug::context_debug

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 69 · function

```
boost::spirit::x3::detail::context_debug::context_debug(char const * rule_name,Iterator const & first,Iterator const & last,Attribute const & attr,bool const & ok_parse)
```

AST · строки 69–81

```
75 Инициализирует — : ok_parse(ok_parse), rule_name(rule_name) , first(first), last(last) , attr(attr) , f(detail::get_simple_trace())
80 Вызывает f(first, last, attr, pre_parse, rule_name)
```

<a id="sym-1753163"></a>

## boost::spirit::x3::detail::context_debug::~context_debug

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 83 · function

```
boost::spirit::x3::detail::context_debug::~context_debug()
```

AST · строки 83–87

```
85 Объявляет — auto status = ok_parse ? successful_parse : failed_parse ;
86 Вызывает f(first, last, attr, status, rule_name)
```

<a id="sym-1753164"></a>

## boost::spirit::x3::detail::make_rule_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 146 · function

```
Context const & boost::spirit::x3::detail::make_rule_context(RHS const &,Context const & context,mpl::false_)
```

AST · строки 146–150

```
149 Возвращает context
```

<a id="sym-1753165"></a>

## boost::spirit::x3::detail::make_rule_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 153 · function

```
auto boost::spirit::x3::detail::make_rule_context(RHS const & rhs,Context const & context,mpl::true_)
```

AST · строки 153–157

```
156 Возвращает make_unique_context<ID>(rhs, context)
```

<a id="sym-1753166"></a>

## boost::spirit::x3::detail::rule_parser::call_on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 163 · function

```
bool boost::spirit::x3::detail::rule_parser::call_on_success(Iterator &,Iterator &,Context const &,ActualAttribute &,mpl::false_)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–169

```
168 Возвращает true
```

<a id="sym-1753167"></a>

## boost::spirit::x3::detail::rule_parser::call_on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 172 · function

```
bool boost::spirit::x3::detail::rule_parser::call_on_success(Iterator & before,Iterator & after,Context const & context,ActualAttribute & attr,mpl::true_)
```

AST · строки 172–186

```
177 Вызывает x3::skip_over(before, after, context)
178 Объявляет — bool pass = true;
179 Вызывает ID().on_success( before , after , attr , make_context<parse_pass_context_tag>(pass, context) )
185 Возвращает pass
```

<a id="sym-1753168"></a>

## boost::spirit::x3::detail::rule_parser::parse_rhs_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 190 · function

```
bool boost::spirit::x3::detail::rule_parser::parse_rhs_main(RHS const & rhs,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,ActualAttribute & attr,mpl::false_)
```

AST · строки 190–227

```
197 Операция — typedef decltype(parse_rule( detail::rule_id<ID>{}, first, last , make_unique_context<ID>(rhs, context), std::declval<Attribute&>())) parse_rule_result;
207 Операция — typedef is_same<parse_rule_result, default_parse_rule_result> is_default_parse_rule;
211 Объявляет — Iterator start = first;
212 Объявляет — bool r = rhs.parse( first , last , make_rule_context<ID>(rhs, context, std::conditional_t<skip_definition_injection, mpl::false_, is_default_parse_rule>()) , rcontext , attr );
220 Если (r)
222   Записывает в r значение call_on_success(start, first, context, attr , has_on_success<ID, Iterator, Context, ActualAttribute>())
226 Возвращает r
```

<a id="sym-1753169"></a>

## boost::spirit::x3::detail::rule_parser::parse_rhs_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 231 · function

```
bool boost::spirit::x3::detail::rule_parser::parse_rhs_main(RHS const & rhs,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,ActualAttribute & attr,mpl::true_)
```

AST с фрагментами · строки 231–279

```
237 Цикл — for (;;)
239   Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
240     Фрагмент с неоднозначным синтаксисом — try
243   Если (parse_rhs_main( rhs, first, last, context, rcontext, attr, mpl::false_()))
246     Возвращает true
250   Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
251     Вложенное определение — catch (expectation_failure<Iterator> const& x) {
```

<a id="sym-1753170"></a>

## boost::spirit::x3::detail::rule_parser::parse_rhs_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 283 · function

```
bool boost::spirit::x3::detail::rule_parser::parse_rhs_main(RHS const & rhs,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,ActualAttribute & attr)
```

AST · строки 283–292

```
288 Возвращает parse_rhs_main( rhs, first, last, context, rcontext, attr , has_on_error<ID, Iterator, Context>() )
```

<a id="sym-1753171"></a>

## boost::spirit::x3::detail::rule_parser::parse_rhs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 296 · function

```
bool boost::spirit::x3::detail::rule_parser::parse_rhs(RHS const & rhs,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,ActualAttribute & attr,mpl::false_)
```

Возвращает результат parse_rhs_main с аргументами rhs, first, last, context, rcontext, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–303

```
302 Возвращает parse_rhs_main(rhs, first, last, context, rcontext, attr)
```

<a id="sym-1753172"></a>

## boost::spirit::x3::detail::rule_parser::parse_rhs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 307 · function

```
bool boost::spirit::x3::detail::rule_parser::parse_rhs(RHS const & rhs,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,ActualAttribute &,mpl::true_)
```

Возвращает результат parse_rhs_main с аргументами rhs, first, last, context, rcontext, unused. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–314

```
313 Возвращает parse_rhs_main(rhs, first, last, context, rcontext, unused)
```

<a id="sym-1753173"></a>

## boost::spirit::x3::detail::rule_parser::call_rule_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/rule.hpp, строка 318 · function

```
bool boost::spirit::x3::detail::rule_parser::call_rule_definition(RHS const & rhs,char const * rule_name,Iterator & first,Iterator const & last,Context const & context,ActualAttribute & attr,ExplicitAttrPropagation)
```

AST · строки 318–366

```
325 Вызывает boost::ignore_unused(rule_name)
329 Операция — typedef traits::transform_attribute< ActualAttribute, Attribute, parser_id> transform;
333 Операция — typedef typename transform::type transform_attr;
334 Объявляет — transform_attr attr_ = transform::pre(attr);
336 Объявляет — bool ok_parse //Creates a place to hold the result of parse_rhs //called inside the following scope. ;
347 Ветка препроцессора — #if defined(BOOST_SPIRIT_X3_DEBUG)
348   Объявляет — context_debug<Iterator, transform_attr> dbg(rule_name, first, last, attr_, ok_parse);
351 Записывает в ok_parse значение parse_rhs(rhs, first, last, context, attr_, attr_ , mpl::bool_ < ( RHS::has_action && !ExplicitAttrPropagation::value ) >() )
359 Если (ok_parse)
363   Вызывает transform::post(attr, std::forward<transform_attr>(attr_))
365 Возвращает ok_parse
```

<a id="sym-1753174"></a>

## boost::spirit::x3::default_transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/transform_attribute.hpp, строка 26 · function

```
Transformed boost::spirit::x3::default_transform_attribute::pre(Exposed &)
```

Возвращает результат Transformed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает Transformed()
```

<a id="sym-1753175"></a>

## boost::spirit::x3::default_transform_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/transform_attribute.hpp, строка 28 · function

```
void boost::spirit::x3::default_transform_attribute::post(Exposed & val,Transformed && attribute)
```

AST · строки 28–31

```
30 Вызывает traits::move_to(std::forward<Transformed>(attribute), val)
```

<a id="sym-1753176"></a>

## boost::spirit::x3::default_transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/transform_attribute.hpp, строка 39 · function

```
Attribute & boost::spirit::x3::default_transform_attribute::pre(Attribute & val)
```

Границы Ctags · строки 39–39

```
39 Возвращает val
```

<a id="sym-1753177"></a>

## boost::spirit::x3::default_transform_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/transform_attribute.hpp, строка 40 · function

```
void boost::spirit::x3::default_transform_attribute::post(Attribute &,Attribute const &)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1753178"></a>

## boost::spirit::x3::transform_attribute::pre

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/transform_attribute.hpp, строка 53 · function

```
unused_type boost::spirit::x3::transform_attribute::pre(unused_type)
```

AST · строки 53–53

```
53 Возвращает unused
```

<a id="sym-1753179"></a>

## boost::spirit::x3::transform_attribute::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/detail/transform_attribute.hpp, строка 54 · function

```
void boost::spirit::x3::transform_attribute::post(unused_type,unused_type)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1753180"></a>

## boost::spirit::x3::parse_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 28 · function

```
detail::default_parse_rule_result boost::spirit::x3::parse_rule(detail::rule_id<ID>,Iterator & first,Iterator const & last,Context const & context,ActualAttribute & attr)
```

AST · строки 28–36

```
33 Операция — static_assert(!is_same<decltype(x3::get<ID>(context)), unused_type>::value, "BOOST_SPIRIT_DEFINE undefined for this rule.");
35 Возвращает x3::get<ID>(context).parse(first, last, context, unused, attr)
```

<a id="sym-1753181"></a>

## boost::spirit::x3::rule_definition::rule_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 54 · function

```
boost::spirit::x3::rule_definition::rule_definition(RHS const & rhs,char const * name)
```

AST · строки 54–55

```
55 Инициализирует — : rhs(rhs), name(name)
55 Пустое тело функции.
```

<a id="sym-1753182"></a>

## boost::spirit::x3::rule_definition::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 58 · function

```
bool boost::spirit::x3::rule_definition::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute_ & attr) const
```

AST · строки 58–67

```
61 Возвращает detail::rule_parser<attribute_type, ID, skip_definition_injection> ::call_rule_definition( rhs, name, first, last , context , attr , mpl::bool_<force_attribute>())
```

<a id="sym-1753183"></a>

## boost::spirit::x3::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 88 · function

```
boost::spirit::x3::rule::rule()
```

AST · строки 88–88

```
88 Инициализирует — : name(typeid(rule).name())
88 Пустое тело функции.
```

<a id="sym-1753184"></a>

## boost::spirit::x3::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 90 · function

```
boost::spirit::x3::rule::rule()
```

AST · строки 90–90

```
90 Инициализирует — : name("unnamed")
90 Пустое тело функции.
```

<a id="sym-1753185"></a>

## boost::spirit::x3::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 93 · function

```
boost::spirit::x3::rule::rule(char const * name)
```

AST · строки 93–94

```
94 Инициализирует — : name(name)
94 Пустое тело функции.
```

<a id="sym-1753186"></a>

## boost::spirit::x3::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 96 · function

```
boost::spirit::x3::rule::rule(rule const & r)
```

AST · строки 96–103

```
97 Инициализирует — : name(r.name)
102 Вызывает BOOST_ASSERT_MSG(r.name, "uninitialized rule")
```

<a id="sym-1753187"></a>

## boost::spirit::x3::rule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 108 · function

```
rule_definition<ID,typename extension::as_parser<RHS>::value_type,Attribute,force_attribute_> boost::spirit::x3::rule::operator =(RHS const & rhs) const
```

AST · строки 108–111

```
110 Возвращает { as_parser(rhs), name }
```

<a id="sym-1753188"></a>

## boost::spirit::x3::rule::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 116 · function

```
rule_definition<ID,typename extension::as_parser<RHS>::value_type,Attribute,true> boost::spirit::x3::rule::operator %=(RHS const & rhs) const
```

AST · строки 116–119

```
118 Возвращает { as_parser(rhs), name }
```

<a id="sym-1753189"></a>

## boost::spirit::x3::rule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 128 · function

```
rule_definition<ID,typename extension::as_parser<RHS>::value_type,Attribute,force_attribute_,true> boost::spirit::x3::rule::operator =(RHS const & rhs) const
```

AST · строки 128–131

```
130 Возвращает { as_parser(rhs), name }
```

<a id="sym-1753190"></a>

## boost::spirit::x3::rule::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 136 · function

```
rule_definition<ID,typename extension::as_parser<RHS>::value_type,Attribute,true,true> boost::spirit::x3::rule::operator %=(RHS const & rhs) const
```

AST · строки 136–139

```
138 Возвращает { as_parser(rhs), name }
```

<a id="sym-1753191"></a>

## boost::spirit::x3::rule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 143 · function

```
bool boost::spirit::x3::rule::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute_ & attr) const
```

AST · строки 143–160

```
146 Операция — static_assert(has_attribute, "The rule does not have an attribute. Check your parser.");
149 Операция — using transform = traits::transform_attribute< Attribute_, attribute_type, parser_id>;
152 Операция — using transform_attr = typename transform::type;
153 Объявляет — transform_attr attr_ = transform::pre(attr);
155 Если (parse_rule(detail::rule_id<ID>{}, first, last, context, attr_))
156   Вызывает transform::post(attr, std::forward<transform_attr>(attr_))
157   Возвращает true
159 Возвращает false
```

<a id="sym-1753192"></a>

## boost::spirit::x3::rule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 163 · function

```
bool boost::spirit::x3::rule::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,unused_type) const
```

AST · строки 163–169

```
167 Объявляет — attribute_type no_attr{};
168 Возвращает parse_rule(detail::rule_id<ID>{}, first, last, context, no_attr)
```

<a id="sym-1753193"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/rule.hpp, строка 190 · function

```
std::string boost::spirit::x3::get_info::operator ()(T const & r) const
```

AST · строки 190–194

```
192 Вызывает BOOST_ASSERT_MSG(r.name, "uninitialized rule")
193 Возвращает r.name? r.name : "uninitialized"
```

<a id="sym-1753194"></a>

## boost::spirit::x3::detail::token_printer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/simple_trace.hpp, строка 38 · function

```
void boost::spirit::x3::detail::token_printer(std::ostream & o,Char c)
```

Передаёт управление x3::traits::print_token с аргументами o, c. Сам вызов записан как отдельная инструкция.

AST · строки 38–42

```
41 Вызывает x3::traits::print_token(o, c)
```

<a id="sym-1753195"></a>

## boost::spirit::x3::simple_trace::simple_trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/simple_trace.hpp, строка 48 · function

```
boost::spirit::x3::simple_trace::simple_trace(std::ostream & out)
```

AST · строки 48–49

```
49 Инициализирует — : out(out), indent(0)
49 Пустое тело функции.
```

<a id="sym-1753196"></a>

## boost::spirit::x3::simple_trace::print_indent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/simple_trace.hpp, строка 51 · function

```
void boost::spirit::x3::simple_trace::print_indent(int n) const
```

AST · строки 51–56

```
53 Обновляет n операцией *= с IndentSpaces
54 Цикл — for (int i = 0; i != n; ++i)
55   Операция — out << ' '
```

<a id="sym-1753197"></a>

## boost::spirit::x3::simple_trace::print_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/simple_trace.hpp, строка 59 · function

```
void boost::spirit::x3::simple_trace::print_some(char const * tag,Iterator first,Iterator const & last) const
```

AST · строки 59–72

```
63 Вызывает print_indent(indent)
64 Операция — out << '<' << tag << '>'
65 Объявляет — int const n = CharsToPrint;
66 Цикл — for (int i = 0; first != last && i != n && *first; ++i, ++first)
67   Вызывает detail::token_printer(out, *first)
68 Операция — out << "</" << tag << '>' << std::endl
```

<a id="sym-1753198"></a>

## boost::spirit::x3::simple_trace::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/simple_trace.hpp, строка 75 · function

```
void boost::spirit::x3::simple_trace::operator ()(Iterator const & first,Iterator const & last,Attribute const & attr,State state,std::string const & rule_name) const
```

AST · строки 75–119

```
82 Выбор ветви — switch (state)
84   Ветка pre_parse
85     Вызывает print_indent(indent++)
86     Операция — out << '<' << rule_name << '>' << std::endl
89     Вызывает print_some("try", first, last)
90     Выходит из ближайшего цикла или switch — break;
92   Ветка successful_parse
93     Вызывает print_some("success", first, last)
94     Если (!is_same<Attribute, unused_type>::value)
96       Вызывает print_indent(indent)
97       Операция — out << "<attributes>"
99       Вызывает traits::print_attribute(out, attr)
100       Операция — out << "</attributes>"
102       Операция — out << std::endl
104     Вызывает print_indent(--indent)
105     Операция — out << "</" << rule_name << '>' << std::endl
108     Выходит из ближайшего цикла или switch — break;
110   Ветка failed_parse
111     Вызывает print_indent(indent)
112     Операция — out << "<fail/>" << std::endl
113     Вызывает print_indent(--indent)
114     Операция — out << "</" << rule_name << '>' << std::endl
117     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1753199"></a>

## boost::spirit::x3::detail::get_simple_trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/nonterminal/simple_trace.hpp, строка 132 · function

```
simple_trace_type & boost::spirit::x3::detail::get_simple_trace()
```

AST · строки 132–136

```
134 Объявляет — static simple_trace_type tracer(BOOST_SPIRIT_X3_DEBUG_OUT);
135 Возвращает tracer
```

<a id="sym-1753200"></a>

## boost::spirit::x3::bool_parser::bool_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/bool.hpp, строка 24 · function

```
boost::spirit::x3::bool_parser::bool_parser()
```

AST · строки 24–25

```
25 Инициализирует — : policies()
25 Пустое тело функции.
```

<a id="sym-1753201"></a>

## boost::spirit::x3::bool_parser::bool_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/bool.hpp, строка 27 · function

```
boost::spirit::x3::bool_parser::bool_parser(BoolPolicies const & policies)
```

AST · строки 27–28

```
28 Инициализирует — : policies(policies)
28 Пустое тело функции.
```

<a id="sym-1753202"></a>

## boost::spirit::x3::bool_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/bool.hpp, строка 31 · function

```
bool boost::spirit::x3::bool_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,T & attr) const
```

AST · строки 31–37

```
34 Вызывает x3::skip_over(first, last, context)
35 Возвращает policies.parse_true(first, last, attr, get_case_compare<encoding>(context)) || policies.parse_false(first, last, attr, get_case_compare<encoding>(context))
```

<a id="sym-1753203"></a>

## boost::spirit::x3::bool_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/bool.hpp, строка 40 · function

```
bool boost::spirit::x3::bool_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute & attr_param) const
```

AST · строки 40–51

```
44 Объявляет — T attr_;
45 Если (parse(first, last, context, unused, attr_))
47   Вызывает traits::move_to(attr_, attr_param)
48   Возвращает true
50 Возвращает false
```

<a id="sym-1753204"></a>

## boost::spirit::x3::literal_bool_parser::literal_bool_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/bool.hpp, строка 64 · function

```
boost::spirit::x3::literal_bool_parser::literal_bool_parser(Value const & n)
```

AST · строки 64–65

```
65 Инициализирует — : policies(), n_(n)
65 Пустое тело функции.
```

<a id="sym-1753205"></a>

## boost::spirit::x3::literal_bool_parser::literal_bool_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/bool.hpp, строка 68 · function

```
boost::spirit::x3::literal_bool_parser::literal_bool_parser(Value const & n,BoolPolicies const & policies)
```

AST · строки 68–69

```
69 Инициализирует — : policies(policies), n_(n)
69 Пустое тело функции.
```

<a id="sym-1753206"></a>

## boost::spirit::x3::literal_bool_parser::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/bool.hpp, строка 72 · function

```
bool boost::spirit::x3::literal_bool_parser::parse_main(Iterator & first,Iterator const & last,Context const & context,T & attr) const
```

AST · строки 72–78

```
75 Вызывает x3::skip_over(first, last, context)
76 Возвращает (n_ && policies.parse_true(first, last, attr, get_case_compare<encoding>(context))) || (!n_ && policies.parse_false(first, last, attr, get_case_compare<encoding>(context)))
```

<a id="sym-1753207"></a>

## boost::spirit::x3::literal_bool_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/bool.hpp, строка 81 · function

```
bool boost::spirit::x3::literal_bool_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,T & attr) const
```

Возвращает результат parse_main с аргументами first, last, context, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–85

```
84 Возвращает parse_main(first, last, context, attr)
```

<a id="sym-1753208"></a>

## boost::spirit::x3::literal_bool_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/bool.hpp, строка 88 · function

```
bool boost::spirit::x3::literal_bool_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute & attr_param) const
```

AST · строки 88–99

```
92 Объявляет — T attr_;
93 Если (parse_main(first, last, context, attr_))
95   Вызывает traits::move_to(attr_, attr_param)
96   Возвращает true
98 Возвращает false
```

<a id="sym-1753209"></a>

## boost::spirit::x3::bool_policies::parse_true

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/bool_policies.hpp, строка 24 · function

```
bool boost::spirit::x3::bool_policies::parse_true(Iterator & first,Iterator const & last,Attribute & attr_,CaseCompare const & case_compare)
```

AST · строки 24–32

```
26 Если (detail::string_parse("true", first, last, unused, case_compare))
28   Вызывает traits::move_to(T(true), attr_)
29   Возвращает true
31 Возвращает false
```

<a id="sym-1753210"></a>

## boost::spirit::x3::bool_policies::parse_false

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/bool_policies.hpp, строка 36 · function

```
bool boost::spirit::x3::bool_policies::parse_false(Iterator & first,Iterator const & last,Attribute & attr_,CaseCompare const & case_compare)
```

AST · строки 36–44

```
38 Если (detail::string_parse("false", first, last, unused, case_compare))
40   Вызывает traits::move_to(T(false), attr_)
41   Возвращает true
43 Возвращает false
```

<a id="sym-1753211"></a>

## boost::spirit::x3::int_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/int.hpp, строка 34 · function

```
bool boost::spirit::x3::int_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute & attr) const
```

AST · строки 34–40

```
37 Операция — typedef extract_int<T, Radix, MinDigits, MaxDigits> extract;
38 Вызывает x3::skip_over(first, last, context)
39 Возвращает extract::call(first, last, attr)
```

<a id="sym-1753212"></a>

## boost::spirit::x3::real_parser::real_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real.hpp, строка 23 · function

```
boost::spirit::x3::real_parser::real_parser()
```

AST · строки 23–24

```
24 Инициализирует — : policies()
24 Пустое тело функции.
```

<a id="sym-1753213"></a>

## boost::spirit::x3::real_parser::real_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real.hpp, строка 26 · function

```
boost::spirit::x3::real_parser::real_parser(RealPolicies const & policies)
```

AST · строки 26–27

```
27 Инициализирует — : policies(policies)
27 Пустое тело функции.
```

<a id="sym-1753214"></a>

## boost::spirit::x3::real_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real.hpp, строка 30 · function

```
bool boost::spirit::x3::real_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,T & attr_) const
```

AST · строки 30–35

```
33 Вызывает x3::skip_over(first, last, context)
34 Возвращает extract_real<T, RealPolicies>::parse(first, last, attr_, policies)
```

<a id="sym-1753215"></a>

## boost::spirit::x3::real_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real.hpp, строка 38 · function

```
bool boost::spirit::x3::real_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute & attr_param) const
```

AST · строки 38–49

```
42 Объявляет — T attr_;
43 Если (parse(first, last, context, unused, attr_))
45   Вызывает traits::move_to(attr_, attr_param)
46   Возвращает true
48 Возвращает false
```

<a id="sym-1753216"></a>

## boost::spirit::x3::ureal_policies::parse_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real_policies.hpp, строка 29 · function

```
bool boost::spirit::x3::ureal_policies::parse_sign(Iterator &,Iterator const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-1753217"></a>

## boost::spirit::x3::ureal_policies::parse_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real_policies.hpp, строка 36 · function

```
bool boost::spirit::x3::ureal_policies::parse_n(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 36–39

```
38 Возвращает extract_uint<T, 10, 1, -1>::call(first, last, attr_)
```

<a id="sym-1753218"></a>

## boost::spirit::x3::ureal_policies::parse_dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real_policies.hpp, строка 43 · function

```
bool boost::spirit::x3::ureal_policies::parse_dot(Iterator & first,Iterator const & last)
```

AST · строки 43–49

```
45 Если (first == last || *first != '.')
46   Возвращает false
47 Операция — ++first
48 Возвращает true
```

<a id="sym-1753219"></a>

## boost::spirit::x3::ureal_policies::parse_frac_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real_policies.hpp, строка 53 · function

```
bool boost::spirit::x3::ureal_policies::parse_frac_n(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 53–56

```
55 Возвращает extract_uint<T, 10, 1, -1, true>::call(first, last, attr_)
```

<a id="sym-1753220"></a>

## boost::spirit::x3::ureal_policies::parse_exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real_policies.hpp, строка 60 · function

```
bool boost::spirit::x3::ureal_policies::parse_exp(Iterator & first,Iterator const & last)
```

AST · строки 60–66

```
62 Если (first == last || (*first != 'e' && *first != 'E'))
63   Возвращает false
64 Операция — ++first
65 Возвращает true
```

<a id="sym-1753221"></a>

## boost::spirit::x3::ureal_policies::parse_exp_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real_policies.hpp, строка 70 · function

```
bool boost::spirit::x3::ureal_policies::parse_exp_n(Iterator & first,Iterator const & last,int & attr_)
```

AST · строки 70–73

```
72 Возвращает extract_int<int, 10, 1, -1>::call(first, last, attr_)
```

<a id="sym-1753222"></a>

## boost::spirit::x3::ureal_policies::parse_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real_policies.hpp, строка 91 · function

```
bool boost::spirit::x3::ureal_policies::parse_nan(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 91–118

```
93 Если (first == last)
94   Возвращает false
96 Если (*first != 'n' && *first != 'N')
97   Возвращает false
100 Если (detail::string_parse("nan", "NAN", first, last, unused))
102   Если (first != last && *first == '(')
105     Объявляет — Iterator i = first;
107     Цикл с условием — while (++i != last && *i != ')')
108       Операция — ;
109     Если (i == last)
110       Возвращает false
112     Записывает в first значение ++i
114   Записывает в attr_ значение std::numeric_limits<T>::quiet_NaN()
115   Возвращает true
117 Возвращает false
```

<a id="sym-1753223"></a>

## boost::spirit::x3::ureal_policies::parse_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real_policies.hpp, строка 122 · function

```
bool boost::spirit::x3::ureal_policies::parse_inf(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 122–139

```
124 Если (first == last)
125   Возвращает false
127 Если (*first != 'i' && *first != 'I')
128   Возвращает false
131 Если (detail::string_parse("inf", "INF", first, last, unused))
134   Вызывает detail::string_parse("inity", "INITY", first, last, unused)
135   Записывает в attr_ значение std::numeric_limits<T>::infinity()
136   Возвращает true
138 Возвращает false
```

<a id="sym-1753224"></a>

## boost::spirit::x3::real_policies::parse_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/real_policies.hpp, строка 150 · function

```
bool boost::spirit::x3::real_policies::parse_sign(Iterator & first,Iterator const & last)
```

Возвращает результат extract_sign с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает extract_sign(first, last)
```

<a id="sym-1753225"></a>

## boost::spirit::x3::uint_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/numeric/uint.hpp, строка 35 · function

```
bool boost::spirit::x3::uint_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute & attr) const
```

AST · строки 35–41

```
38 Операция — typedef extract_uint<T, Radix, MinDigits, MaxDigits> extract;
39 Вызывает x3::skip_over(first, last, context)
40 Возвращает extract::call(first, last, attr)
```

<a id="sym-1753226"></a>

## boost::spirit::x3::alternative::alternative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/alternative.hpp, строка 26 · function

```
boost::spirit::x3::alternative::alternative(Left const & left,Right const & right)
```

AST · строки 26–27

```
27 Инициализирует — : base_type(left, right)
27 Пустое тело функции.
```

<a id="sym-1753227"></a>

## boost::spirit::x3::alternative::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/alternative.hpp, строка 30 · function

```
bool boost::spirit::x3::alternative::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,unused_type) const
```

AST · строки 30–37

```
34 Возвращает this->left.parse(first, last, context, rcontext, unused) || (!has_expectation_failure(context) && this->right.parse(first, last, context, rcontext, unused))
```

<a id="sym-1753228"></a>

## boost::spirit::x3::alternative::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/alternative.hpp, строка 41 · function

```
bool boost::spirit::x3::alternative::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 41–48

```
45 Возвращает detail::parse_alternative(this->left, first, last, context, rcontext, attr) || (!has_expectation_failure(context) && detail::parse_alternative(this->right, first, last, context, rcontext, attr))
```

<a id="sym-1753229"></a>

## boost::spirit::x3::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/alternative.hpp, строка 55 · function

```
alternative<typename extension::as_parser<Left>::value_type,typename extension::as_parser<Right>::value_type> boost::spirit::x3::operator |(Left const & left,Right const & right)
```

AST · строки 55–58

```
57 Возвращает { as_parser(left), as_parser(right) }
```

<a id="sym-1753230"></a>

## boost::spirit::x3::and_predicate::and_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/and_predicate.hpp, строка 22 · function

```
boost::spirit::x3::and_predicate::and_predicate(Subject const & subject)
```

AST · строки 22–23

```
23 Инициализирует — : base_type(subject)
23 Пустое тело функции.
```

<a id="sym-1753231"></a>

## boost::spirit::x3::and_predicate::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/and_predicate.hpp, строка 27 · function

```
bool boost::spirit::x3::and_predicate::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute &) const
```

AST · строки 27–32

```
30 Объявляет — Iterator i = first;
31 Возвращает this->subject.parse(i, last, context, rcontext, unused)
```

<a id="sym-1753232"></a>

## boost::spirit::x3::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/and_predicate.hpp, строка 37 · function

```
and_predicate<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::operator &(Subject const & subject)
```

AST · строки 37–40

```
39 Возвращает { as_parser(subject) }
```

<a id="sym-1753233"></a>

## boost::spirit::x3::detail::pass_variant_unused::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 40 · function

```
unused_type boost::spirit::x3::detail::pass_variant_unused::call(T &)
```

Возвращает результат unused_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает unused_type()
```

<a id="sym-1753234"></a>

## boost::spirit::x3::detail::pass_variant_used::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 52 · function

```
Attribute & boost::spirit::x3::detail::pass_variant_used::call(Attribute & v)
```

AST · строки 52–55

```
54 Возвращает v
```

<a id="sym-1753235"></a>

## boost::spirit::x3::detail::pass_parser_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 82 · function

```
Attribute_ & boost::spirit::x3::detail::pass_parser_attribute::call(Attribute_ & attribute,mpl::true_)
```

AST · строки 82–85

```
84 Возвращает attribute
```

<a id="sym-1753236"></a>

## boost::spirit::x3::detail::pass_parser_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 89 · function

```
type boost::spirit::x3::detail::pass_parser_attribute::call(Attribute_ &,mpl::false_)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает type()
```

<a id="sym-1753237"></a>

## boost::spirit::x3::detail::pass_parser_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 96 · function

```
type boost::spirit::x3::detail::pass_parser_attribute::call(Attribute_ & attribute)
```

AST · строки 96–99

```
98 Возвращает call(attribute, is_same<Attribute_, typename remove_reference<type>::type>())
```

<a id="sym-1753238"></a>

## boost::spirit::x3::detail::pass_non_variant_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 110 · function

```
Attribute & boost::spirit::x3::detail::pass_non_variant_attribute::call(Attribute & attribute)
```

AST · строки 110–113

```
112 Возвращает attribute
```

<a id="sym-1753239"></a>

## boost::spirit::x3::detail::pass_non_variant_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 130 · function

```
type boost::spirit::x3::detail::pass_non_variant_attribute::call(Attribute_ & attr)
```

AST · строки 130–133

```
132 Возвращает pass::call(fusion::front(attr))
```

<a id="sym-1753240"></a>

## boost::spirit::x3::detail::move_if::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 166 · function

```
void boost::spirit::x3::detail::move_if::call(T1 &,T2 &)
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-1753241"></a>

## boost::spirit::x3::detail::move_if::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 173 · function

```
void boost::spirit::x3::detail::move_if::call(T1 & attr_,T2 & attribute)
```

Передаёт управление traits::move_to с аргументами attr_, attribute. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает traits::move_to(attr_, attribute)
```

<a id="sym-1753242"></a>

## boost::spirit::x3::detail::parse_alternative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 181 · function

```
bool boost::spirit::x3::detail::parse_alternative(Parser const & p,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attribute)
```

AST · строки 181–195

```
184 Операция — using pass = detail::pass_variant_attribute<Parser, Attribute, Context>;
185 Операция — using pseudo = traits::pseudo_attribute<Context, typename pass::type, Iterator>;
187 Объявляет — typename pseudo::type attr_ = pseudo::call(first, last, pass::call(attribute));
189 Если (p.parse(first, last, context, rcontext, attr_))
191   Вызывает move_if<!std::is_reference<decltype(attr_)>::value>::call(attr_, attribute)
192   Возвращает true
194 Возвращает false
```

<a id="sym-1753243"></a>

## boost::spirit::x3::detail::alternative_helper::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 206 · function

```
bool boost::spirit::x3::detail::alternative_helper::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

Возвращает результат detail::parse_alternative с аргументами this->subject, first, last, context, rcontext, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–210

```
209 Возвращает detail::parse_alternative(this->subject, first, last, context, rcontext, attr)
```

<a id="sym-1753244"></a>

## boost::spirit::x3::detail::parse_into_container_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 219 · function

```
bool boost::spirit::x3::detail::parse_into_container_impl::call(parser_type const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attribute,mpl::false_)
```

AST · строки 219–226

```
224 Возвращает detail::parse_into_container(parser.left, first, last, context, rcontext, attribute) || detail::parse_into_container(parser.right, first, last, context, rcontext, attribute)
```

<a id="sym-1753245"></a>

## boost::spirit::x3::detail::parse_into_container_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 229 · function

```
bool boost::spirit::x3::detail::parse_into_container_impl::call(parser_type const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attribute,mpl::true_)
```

AST · строки 229–236

```
234 Возвращает detail::parse_into_container(alternative_helper<Left>{parser.left}, first, last, context, rcontext, attribute) || detail::parse_into_container(alternative_helper<Right>{parser.right}, first, last, context, rcontext, attribute)
```

<a id="sym-1753246"></a>

## boost::spirit::x3::detail::parse_into_container_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/alternative.hpp, строка 239 · function

```
bool boost::spirit::x3::detail::parse_into_container_impl::call(parser_type const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attribute)
```

Возвращает результат call с аргументами parser, first, last, context, rcontext, attribute, typename traits::is_variant<typename traits::container_value<Attribute>::type>::type{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 239–246

```
244 Возвращает call(parser, first, last, context, rcontext, attribute, typename traits::is_variant<typename traits::container_value<Attribute>::type>::type{})
```

<a id="sym-1753247"></a>

## boost::spirit::x3::detail::pass_sequence_attribute_unused::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 70 · function

```
unused_type boost::spirit::x3::detail::pass_sequence_attribute_unused::call(T &)
```

Возвращает результат unused_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает unused_type()
```

<a id="sym-1753248"></a>

## boost::spirit::x3::detail::pass_sequence_attribute_size_one_view::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 83 · function

```
type boost::spirit::x3::detail::pass_sequence_attribute_size_one_view::call(Attribute & attribute)
```

AST · строки 83–86

```
85 Возвращает fusion::deref(fusion::begin(attribute))
```

<a id="sym-1753249"></a>

## boost::spirit::x3::detail::pass_through_sequence_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 96 · function

```
Attribute_ & boost::spirit::x3::detail::pass_through_sequence_attribute::call(Attribute_ & attribute)
```

AST · строки 96–99

```
98 Возвращает attribute
```

<a id="sym-1753250"></a>

## boost::spirit::x3::detail::partition_attribute::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 156 · function

```
l_part boost::spirit::x3::detail::partition_attribute::left(Attribute & s)
```

AST · строки 156–160

```
158 Объявляет — auto i = fusion::begin(s);
159 Возвращает l_part(i, fusion::advance_c<l_size>(i))
```

<a id="sym-1753251"></a>

## boost::spirit::x3::detail::partition_attribute::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 162 · function

```
r_part boost::spirit::x3::detail::partition_attribute::right(Attribute & s)
```

AST · строки 162–167

```
164 Возвращает r_part( fusion::advance_c<l_size>(fusion::begin(s)) , fusion::end(s))
```

<a id="sym-1753252"></a>

## boost::spirit::x3::detail::partition_attribute::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 180 · function

```
unused_type boost::spirit::x3::detail::partition_attribute::left(Attribute &)
```

AST · строки 180–183

```
182 Возвращает unused
```

<a id="sym-1753253"></a>

## boost::spirit::x3::detail::partition_attribute::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 185 · function

```
Attribute & boost::spirit::x3::detail::partition_attribute::right(Attribute & s)
```

Границы Ctags · строки 185–188

```
187 Возвращает s
```

<a id="sym-1753254"></a>

## boost::spirit::x3::detail::partition_attribute::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 201 · function

```
Attribute & boost::spirit::x3::detail::partition_attribute::left(Attribute & s)
```

Границы Ctags · строки 201–204

```
203 Возвращает s
```

<a id="sym-1753255"></a>

## boost::spirit::x3::detail::partition_attribute::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 206 · function

```
unused_type boost::spirit::x3::detail::partition_attribute::right(Attribute &)
```

AST · строки 206–209

```
208 Возвращает unused
```

<a id="sym-1753256"></a>

## boost::spirit::x3::detail::partition_attribute::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 222 · function

```
unused_type boost::spirit::x3::detail::partition_attribute::left(Attribute &)
```

AST · строки 222–225

```
224 Возвращает unused
```

<a id="sym-1753257"></a>

## boost::spirit::x3::detail::partition_attribute::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 227 · function

```
unused_type boost::spirit::x3::detail::partition_attribute::right(Attribute &)
```

AST · строки 227–230

```
229 Возвращает unused
```

<a id="sym-1753258"></a>

## boost::spirit::x3::detail::parse_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 235 · function

```
bool boost::spirit::x3::detail::parse_sequence(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,AttributeCategory)
```

AST · строки 235–257

```
240 Операция — using Left = typename Parser::left_type;
241 Операция — using Right = typename Parser::right_type;
242 Операция — using partition = partition_attribute<Left, Right, Attribute, Context>;
243 Операция — using l_pass = typename partition::l_pass;
244 Операция — using r_pass = typename partition::r_pass;
246 Объявляет — typename partition::l_part l_part = partition::left(attr);
247 Объявляет — typename partition::r_part r_part = partition::right(attr);
248 Объявляет — typename l_pass::type l_attr = l_pass::call(l_part);
249 Объявляет — typename r_pass::type r_attr = r_pass::call(r_part);
251 Объявляет — Iterator save = first;
252 Если (parser.left.parse(first, last, context, rcontext, l_attr) && parser.right.parse(first, last, context, rcontext, r_attr))
254   Возвращает true
255 Записывает в first значение save
256 Возвращает false
```

<a id="sym-1753259"></a>

## boost::spirit::x3::detail::parse_sequence_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 266 · function

```
enable_if_c<pass_sequence_container_attribute<Parser,Context>,bool>::type boost::spirit::x3::detail::parse_sequence_container(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr)
```

Возвращает результат parser.parse с аргументами first, last, context, rcontext, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–272

```
271 Возвращает parser.parse(first, last, context, rcontext, attr)
```

<a id="sym-1753260"></a>

## boost::spirit::x3::detail::parse_sequence_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 277 · function

```
disable_if_c<pass_sequence_container_attribute<Parser,Context>,bool>::type boost::spirit::x3::detail::parse_sequence_container(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr)
```

Возвращает результат parse_into_container с аргументами parser, first, last, context, rcontext, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–283

```
282 Возвращает parse_into_container(parser, first, last, context, rcontext, attr)
```

<a id="sym-1753261"></a>

## boost::spirit::x3::detail::parse_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 287 · function

```
bool boost::spirit::x3::detail::parse_sequence(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,traits::container_attribute)
```

AST · строки 287–298

```
292 Объявляет — Iterator save = first;
293 Если (parse_sequence_container(parser.left, first, last, context, rcontext, attr) && parse_sequence_container(parser.right, first, last, context, rcontext, attr))
295   Возвращает true
296 Записывает в first значение save
297 Возвращает false
```

<a id="sym-1753262"></a>

## boost::spirit::x3::detail::parse_sequence_assoc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 302 · function

```
bool boost::spirit::x3::detail::parse_sequence_assoc(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::false_)
```

Возвращает результат parse_into_container с аргументами parser, first, last, context, rcontext, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–307

```
306 Возвращает parse_into_container(parser, first, last, context, rcontext, attr)
```

<a id="sym-1753263"></a>

## boost::spirit::x3::detail::parse_sequence_assoc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 311 · function

```
bool boost::spirit::x3::detail::parse_sequence_assoc(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::true_)
```

AST · строки 311–321

```
315 Объявляет — Iterator save = first;
316 Если (parser.left.parse( first, last, context, rcontext, attr) && parser.right.parse(first, last, context, rcontext, attr))
318   Возвращает true
319 Записывает в first значение save
320 Возвращает false
```

<a id="sym-1753264"></a>

## boost::spirit::x3::detail::parse_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 325 · function

```
bool boost::spirit::x3::detail::parse_sequence(Parser const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,traits::associative_attribute)
```

AST · строки 325–356

```
343 Операция — typedef typename traits::attribute_of< decltype(parser.left), Context>::type l_attr_type;
345 Операция — typedef typename traits::attribute_of< decltype(parser.right), Context>::type r_attr_type;
348 Операция — typedef typename mpl::or_< is_same<l_attr_type, unused_type> , is_same<r_attr_type, unused_type> > should_split;
354 Возвращает parse_sequence_assoc(parser, first, last, context, rcontext, attr , should_split())
```

<a id="sym-1753265"></a>

## boost::spirit::x3::detail::parse_into_container_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 364 · function

```
bool boost::spirit::x3::detail::parse_into_container_impl::call(parser_type const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::false_)
```

AST · строки 364–386

```
371 Операция — static_assert(!is_same< typename traits::attribute_category<Attribute>::type, traits::associative_attribute>::value, "To parse directly into fusion::map sequence must produce tuple attribute " "where type of first element is existing key in fusion::map and second element " "is value to be stored under that key");
377 Объявляет — Attribute attr_{};
378 Если (!parse_sequence(parser , first, last, context, rcontext, attr_, traits::container_attribute()))
381   Возвращает false
383 Вызывает traits::append(attr, std::make_move_iterator(traits::begin(attr_)), std::make_move_iterator(traits::end(attr_)))
385 Возвращает true
```

<a id="sym-1753266"></a>

## boost::spirit::x3::detail::parse_into_container_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 389 · function

```
bool boost::spirit::x3::detail::parse_into_container_impl::call(parser_type const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,mpl::true_)
```

AST · строки 389–396

```
394 Возвращает parse_into_container_base_impl<parser_type>::call( parser, first, last, context, rcontext, attr)
```

<a id="sym-1753267"></a>

## boost::spirit::x3::detail::parse_into_container_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/detail/sequence.hpp, строка 399 · function

```
bool boost::spirit::x3::detail::parse_into_container_impl::call(parser_type const & parser,Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr)
```

AST с фрагментами · строки 399–414

```
404 Операция — typedef typename traits::attribute_of<parser_type, Context>::type attribute_type;
408 Операция — typedef typename traits::container_value<Attribute>::type value_type;
412 Возвращает call(parser, first, last, context, rcontext, attr , typename traits::is_substitute<attribute_type, value_type>::type())
```

<a id="sym-1753268"></a>

## boost::spirit::x3::difference::difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/difference.hpp, строка 25 · function

```
boost::spirit::x3::difference::difference(Left const & left,Right const & right)
```

AST · строки 25–26

```
26 Инициализирует — : base_type(left, right)
26 Пустое тело функции.
```

<a id="sym-1753269"></a>

## boost::spirit::x3::difference::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/difference.hpp, строка 30 · function

```
bool boost::spirit::x3::difference::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 30–57

```
34 Объявляет — Iterator start = first;
35 Если (this->right.parse(first, last, context, rcontext, unused))
38   Записывает в first значение start
39   Возвращает false
47 Ветка препроцессора — #if !BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
48   Если (has_expectation_failure(context))
51     Возвращает false
56 Возвращает this->left.parse(first, last, context, rcontext, attr)
```

<a id="sym-1753270"></a>

## boost::spirit::x3::difference::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/difference.hpp, строка 61 · function

```
difference<Left_,Right_> boost::spirit::x3::difference::make(Left_ const & left,Right_ const & right) const
```

AST · строки 61–64

```
63 Возвращает { left, right }
```

<a id="sym-1753271"></a>

## boost::spirit::x3::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/difference.hpp, строка 71 · function

```
difference<typename extension::as_parser<Left>::value_type,typename extension::as_parser<Right>::value_type> boost::spirit::x3::operator -(Left const & left,Right const & right)
```

AST · строки 71–74

```
73 Возвращает { as_parser(left), as_parser(right) }
```

<a id="sym-1753272"></a>

## boost::spirit::x3::kleene::kleene

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/kleene.hpp, строка 27 · function

```
boost::spirit::x3::kleene::kleene(Subject const & subject)
```

AST · строки 27–28

```
28 Инициализирует — : base_type(subject)
28 Пустое тело функции.
```

<a id="sym-1753273"></a>

## boost::spirit::x3::kleene::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/kleene.hpp, строка 32 · function

```
bool boost::spirit::x3::kleene::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 32–39

```
35 Цикл с условием — while (detail::parse_into_container( this->subject, first, last, context, rcontext, attr))
37   Операция — ;
38 Возвращает !has_expectation_failure(context)
```

<a id="sym-1753274"></a>

## boost::spirit::x3::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/kleene.hpp, строка 44 · function

```
kleene<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::operator *(Subject const & subject)
```

AST · строки 44–47

```
46 Возвращает { as_parser(subject) }
```

<a id="sym-1753275"></a>

## boost::spirit::x3::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/list.hpp, строка 27 · function

```
boost::spirit::x3::list::list(Left const & left,Right const & right)
```

AST · строки 27–28

```
28 Инициализирует — : base_type(left, right)
28 Пустое тело функции.
```

<a id="sym-1753276"></a>

## boost::spirit::x3::list::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/list.hpp, строка 32 · function

```
bool boost::spirit::x3::list::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 32–49

```
36 Если (!detail::parse_into_container( this->left, first, last, context, rcontext, attr))
38   Возвращает false
40 Объявляет — Iterator iter = first;
41 Цикл с условием — while (this->right.parse(iter, last, context, rcontext, unused) && detail::parse_into_container( this->left, iter, last, context, rcontext, attr))
45   Записывает в first значение iter
48 Возвращает !has_expectation_failure(context)
```

<a id="sym-1753277"></a>

## boost::spirit::x3::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/list.hpp, строка 56 · function

```
list<typename extension::as_parser<Left>::value_type,typename extension::as_parser<Right>::value_type> boost::spirit::x3::operator %(Left const & left,Right const & right)
```

AST · строки 56–59

```
58 Возвращает { as_parser(left), as_parser(right) }
```

<a id="sym-1753278"></a>

## boost::spirit::x3::not_predicate::not_predicate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/not_predicate.hpp, строка 25 · function

```
boost::spirit::x3::not_predicate::not_predicate(Subject const & subject)
```

AST · строки 25–26

```
26 Инициализирует — : base_type(subject)
26 Пустое тело функции.
```

<a id="sym-1753279"></a>

## boost::spirit::x3::not_predicate::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/not_predicate.hpp, строка 30 · function

```
bool boost::spirit::x3::not_predicate::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute &) const
```

AST · строки 30–36

```
33 Объявляет — Iterator i = first;
34 Возвращает !this->subject.parse(i, last, context, rcontext, unused) && !has_expectation_failure(context)
```

<a id="sym-1753280"></a>

## boost::spirit::x3::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/not_predicate.hpp, строка 41 · function

```
not_predicate<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::operator !(Subject const & subject)
```

AST · строки 41–44

```
43 Возвращает { as_parser(subject) }
```

<a id="sym-1753281"></a>

## boost::spirit::x3::optional::optional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/optional.hpp, строка 30 · function

```
boost::spirit::x3::optional::optional(Subject const & subject)
```

AST · строки 30–31

```
31 Инициализирует — : base_type(subject)
31 Пустое тело функции.
```

<a id="sym-1753282"></a>

## boost::spirit::x3::optional::parse_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/optional.hpp, строка 38 · function

```
bool boost::spirit::x3::optional::parse_subject(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,traits::container_attribute) const
```

AST · строки 38–45

```
42 Вызывает detail::parse_into_container( this->subject, first, last, context, rcontext, attr)
44 Возвращает !has_expectation_failure(context)
```

<a id="sym-1753283"></a>

## boost::spirit::x3::optional::parse_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/optional.hpp, строка 50 · function

```
bool boost::spirit::x3::optional::parse_subject(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr,traits::optional_attribute) const
```

AST · строки 50–70

```
54 Операция — typedef typename x3::traits::optional_value<Attribute>::type value_type;
59 Объявляет — value_type val{};
61 Если (this->subject.parse(first, last, context, rcontext, val))
64   Вызывает x3::traits::move_to(val, attr)
66 Иначе
67   Возвращает !has_expectation_failure(context)
69 Возвращает true
```

<a id="sym-1753284"></a>

## boost::spirit::x3::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/optional.hpp, строка 75 · function

```
optional<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::operator -(Subject const & subject)
```

AST · строки 75–78

```
77 Возвращает { as_parser(subject) }
```

<a id="sym-1753285"></a>

## boost::spirit::x3::plus::plus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/plus.hpp, строка 27 · function

```
boost::spirit::x3::plus::plus(Subject const & subject)
```

AST · строки 27–28

```
28 Инициализирует — : base_type(subject)
28 Пустое тело функции.
```

<a id="sym-1753286"></a>

## boost::spirit::x3::plus::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/plus.hpp, строка 32 · function

```
bool boost::spirit::x3::plus::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST · строки 32–43

```
35 Если (!detail::parse_into_container( this->subject, first, last, context, rcontext, attr))
37   Возвращает false
39 Цикл с условием — while (detail::parse_into_container( this->subject, first, last, context, rcontext, attr))
41   Операция — ;
42 Возвращает !has_expectation_failure(context)
```

<a id="sym-1753287"></a>

## boost::spirit::x3::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/plus.hpp, строка 48 · function

```
plus<typename extension::as_parser<Subject>::value_type> boost::spirit::x3::operator +(Subject const & subject)
```

AST · строки 48–51

```
50 Возвращает { as_parser(subject) }
```

<a id="sym-1753288"></a>

## boost::spirit::x3::sequence::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/sequence.hpp, строка 27 · function

```
boost::spirit::x3::sequence::sequence(Left const & left,Right const & right)
```

AST · строки 27–28

```
28 Инициализирует — : base_type(left, right)
28 Пустое тело функции.
```

<a id="sym-1753289"></a>

## boost::spirit::x3::sequence::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/sequence.hpp, строка 31 · function

```
bool boost::spirit::x3::sequence::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,unused_type) const
```

AST · строки 31–51

```
35 Объявляет — Iterator const save = first;
37 Если (this->left.parse(first, last, context, rcontext, unused) && this->right.parse(first, last, context, rcontext, unused))
39   Возвращает true
41 Ветка препроцессора — #if !BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
42   Если (has_expectation_failure(context))
45     Возвращает false
49 Записывает в first значение save
50 Возвращает false
```

<a id="sym-1753290"></a>

## boost::spirit::x3::sequence::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/sequence.hpp, строка 55 · function

```
bool boost::spirit::x3::sequence::parse(Iterator & first,Iterator const & last,Context const & context,RContext & rcontext,Attribute & attr) const
```

AST с фрагментами · строки 55–61

```
59 Возвращает detail::parse_sequence(*this, first, last, context, rcontext, attr , typename traits::attribute_category<Attribute>::type())
```

<a id="sym-1753291"></a>

## boost::spirit::x3::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/sequence.hpp, строка 68 · function

```
sequence<typename extension::as_parser<Left>::value_type,typename extension::as_parser<Right>::value_type> boost::spirit::x3::operator >>(Left const & left,Right const & right)
```

AST · строки 68–71

```
70 Возвращает { as_parser(left), as_parser(right) }
```

<a id="sym-1753292"></a>

## boost::spirit::x3::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/operator/sequence.hpp, строка 74 · function

```
decltype(left>> expect[right]) boost::spirit::x3::operator >(Left const & left,Right const & right)
```

AST · строки 74–78

```
77 Возвращает left >> expect[right]
```

<a id="sym-1753293"></a>

## boost::spirit::x3::detail::string_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/detail/string_parse.hpp, строка 15 · function

```
bool boost::spirit::x3::detail::string_parse(Char const * str,Iterator & first,Iterator const & last,Attribute & attr,CaseCompareFunc const & compare)
```

AST · строки 15–32

```
19 Объявляет — Iterator i = first;
20 Объявляет — Char ch = *str;
22 Цикл — for (; !!ch; ++i)
24   Если (i == last || (compare(ch, *i) != 0))
25     Возвращает false
26   Записывает в ch значение *++str
29 Вызывает x3::traits::move_to(first, i, attr)
30 Записывает в first значение i
31 Возвращает true
```

<a id="sym-1753294"></a>

## boost::spirit::x3::detail::string_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/detail/string_parse.hpp, строка 35 · function

```
bool boost::spirit::x3::detail::string_parse(String const & str,Iterator & first,Iterator const & last,Attribute & attr,CaseCompareFunc const & compare)
```

AST · строки 35–49

```
39 Объявляет — Iterator i = first;
40 Объявляет — typename String::const_iterator stri = str.begin();
41 Объявляет — typename String::const_iterator str_last = str.end();
43 Цикл — for (; stri != str_last; ++stri, ++i)
44   Если (i == last || (compare(*stri, *i) != 0))
45     Возвращает false
46 Вызывает x3::traits::move_to(first, i, attr)
47 Записывает в first значение i
48 Возвращает true
```

<a id="sym-1753295"></a>

## boost::spirit::x3::detail::string_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/detail/string_parse.hpp, строка 52 · function

```
bool boost::spirit::x3::detail::string_parse(Char const * uc_i,Char const * lc_i,Iterator & first,Iterator const & last,Attribute & attr)
```

AST · строки 52–64

```
56 Объявляет — Iterator i = first;
58 Цикл — for (; *uc_i && *lc_i; ++uc_i, ++lc_i, ++i)
59   Если (i == last || ((*uc_i != *i) && (*lc_i != *i)))
60     Возвращает false
61 Вызывает x3::traits::move_to(first, i, attr)
62 Записывает в first значение i
63 Возвращает true
```

<a id="sym-1753296"></a>

## boost::spirit::x3::detail::string_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/detail/string_parse.hpp, строка 67 · function

```
bool boost::spirit::x3::detail::string_parse(String const & ucstr,String const & lcstr,Iterator & first,Iterator const & last,Attribute & attr)
```

AST · строки 67–82

```
71 Объявляет — typename String::const_iterator uc_i = ucstr.begin();
72 Объявляет — typename String::const_iterator uc_last = ucstr.end();
73 Объявляет — typename String::const_iterator lc_i = lcstr.begin();
74 Объявляет — Iterator i = first;
76 Цикл — for (; uc_i != uc_last; ++uc_i, ++lc_i, ++i)
77   Если (i == last || ((*uc_i != *i) && (*lc_i != *i)))
78     Возвращает false
79 Вызывает x3::traits::move_to(first, i, attr)
80 Записывает в first значение i
81 Возвращает true
```

<a id="sym-1753297"></a>

## boost::spirit::x3::detail::tst_node::tst_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/detail/tst.hpp, строка 23 · function

```
boost::spirit::x3::detail::tst_node::tst_node(Char id)
```

AST · строки 23–26

```
24 Инициализирует — : id(id), data(0), lt(0), eq(0), gt(0)
25 Пустое тело функции.
```

<a id="sym-1753298"></a>

## boost::spirit::x3::detail::tst_node::destruct_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/detail/tst.hpp, строка 30 · function

```
void boost::spirit::x3::detail::tst_node::destruct_node(tst_node * p,Alloc * alloc)
```

AST · строки 30–41

```
32 Если (p)
34   Если (p->data)
35     Вызывает alloc->delete_data(p->data)
36   Вызывает destruct_node(p->lt, alloc)
37   Вызывает destruct_node(p->eq, alloc)
38   Вызывает destruct_node(p->gt, alloc)
39   Вызывает alloc->delete_node(p)
```

<a id="sym-1753299"></a>

## boost::spirit::x3::detail::tst_node::clone_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/detail/tst.hpp, строка 45 · function

```
tst_node * boost::spirit::x3::detail::tst_node::clone_node(tst_node * p,Alloc * alloc)
```

AST · строки 45–58

```
47 Если (p)
49   Объявляет — tst_node* clone = alloc->new_node(p->id);
50   Если (p->data)
51     Записывает в clone->data значение alloc->new_data(*p->data)
52   Записывает в clone->lt значение clone_node(p->lt, alloc)
53   Записывает в clone->eq значение clone_node(p->eq, alloc)
54   Записывает в clone->gt значение clone_node(p->gt, alloc)
55   Возвращает clone
57 Возвращает 0
```

<a id="sym-1753300"></a>

## boost::spirit::x3::detail::tst_node::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/detail/tst.hpp, строка 62 · function

```
T * boost::spirit::x3::detail::tst_node::find(tst_node * start,Iterator & first,Iterator last,CaseCompare comp)
```

AST · строки 62–98

```
64 Если (first == last)
65   Возвращает 0
67 Объявляет — Iterator i = first;
68 Объявляет — Iterator latest = first;
69 Объявляет — tst_node* p = start;
70 Объявляет — T* found = 0;
72 Цикл с условием — while (p && i != last)
74   Объявляет — int32_t c = comp(*i,p->id);
75   Если (c == 0)
77     Если (p->data)
79       Записывает в found значение p->data
80       Записывает в latest значение i
82     Записывает в p значение p->eq
83     Операция — i++
85   Иначе
85     Если (c < 0)
87       Записывает в p значение p->lt
89     Иначе
91       Записывает в p значение p->gt
95 Если (found)
96   Записывает в first значение ++latest
97 Возвращает found
```

<a id="sym-1753301"></a>

## boost::spirit::x3::detail::tst_node::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/detail/tst.hpp, строка 102 · function

```
T * boost::spirit::x3::detail::tst_node::add(tst_node * & start,Iterator first,Iterator last,typename boost::call_traits<T>::param_type val,Alloc * alloc)
```

AST · строки 102–140

```
109 Если (first == last)
110   Возвращает 0
112 Объявляет — tst_node** pp = &start;
113 Цикл — for (;;)
115   Объявляет — auto c = *first;
117   Если (*pp == 0)
118     Записывает в *pp значение alloc->new_node(c)
119   Объявляет — tst_node* p = *pp;
121   Если (c == p->id)
123     Если (++first == last)
125       Если (p->data == 0)
126         Записывает в p->data значение alloc->new_data(val)
127       Возвращает p->data
129     Записывает в pp значение &p->eq
131   Иначе
131     Если (c < p->id)
133       Записывает в pp значение &p->lt
135     Иначе
137       Записывает в pp значение &p->gt
```

<a id="sym-1753302"></a>

## boost::spirit::x3::detail::tst_node::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/detail/tst.hpp, строка 144 · function

```
void boost::spirit::x3::detail::tst_node::remove(tst_node * & p,Iterator first,Iterator last,Alloc * alloc)
```

AST · строки 144–177

```
146 Если (p == 0 || first == last)
147   Завершает вызов без значения
149 Объявляет — auto c = *first;
151 Если (c == p->id)
153   Если (++first == last)
155     Если (p->data)
157       Вызывает alloc->delete_data(p->data)
158       Записывает в p->data значение 0
161   Вызывает remove(p->eq, first, last, alloc)
163 Иначе
163   Если (c < p->id)
165     Вызывает remove(p->lt, first, last, alloc)
167   Иначе
169     Вызывает remove(p->gt, first, last, alloc)
172 Если (p->data == 0 && p->lt == 0 && p->eq == 0 && p->gt == 0)
174   Вызывает alloc->delete_node(p)
175   Записывает в p значение 0
```

<a id="sym-1753303"></a>

## boost::spirit::x3::detail::tst_node::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/detail/tst.hpp, строка 181 · function

```
void boost::spirit::x3::detail::tst_node::for_each(tst_node * p,std::basic_string<Char> prefix,F f)
```

AST · строки 181–192

```
183 Если (p)
185   Вызывает for_each(p->lt, prefix, f)
186   Объявляет — std::basic_string<Char> s = prefix + p->id;
187   Вызывает for_each(p->eq, s, f)
188   Если (p->data)
189     Вызывает f(s, *p->data)
190   Вызывает for_each(p->gt, prefix, f)
```

<a id="sym-1753304"></a>

## boost::spirit::x3::literal_string::literal_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 36 · function

```
boost::spirit::x3::literal_string::literal_string(typename add_reference<typename add_const<String>::type>::type str)
```

AST · строки 36–38

```
37 Инициализирует — : str(str)
38 Пустое тело функции.
```

<a id="sym-1753305"></a>

## boost::spirit::x3::literal_string::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 41 · function

```
bool boost::spirit::x3::literal_string::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute_ & attr) const
```

AST · строки 41–46

```
44 Вызывает x3::skip_over(first, last, context)
45 Возвращает detail::string_parse(str, first, last, attr, get_case_compare<encoding>(context))
```

<a id="sym-1753306"></a>

## boost::spirit::x3::standard::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 54 · function

```
literal_string<char const *,char_encoding::standard> boost::spirit::x3::standard::string(char const * s)
```

AST · строки 54–57

```
56 Возвращает { s }
```

<a id="sym-1753307"></a>

## boost::spirit::x3::standard::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 60 · function

```
literal_string<std::basic_string<char>,char_encoding::standard> boost::spirit::x3::standard::string(std::basic_string<char> const & s)
```

AST · строки 60–63

```
62 Возвращает { s }
```

<a id="sym-1753308"></a>

## boost::spirit::x3::standard::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 66 · function

```
literal_string<char const *,char_encoding::standard,unused_type> boost::spirit::x3::standard::lit(char const * s)
```

AST · строки 66–69

```
68 Возвращает { s }
```

<a id="sym-1753309"></a>

## boost::spirit::x3::standard::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 73 · function

```
literal_string<std::basic_string<Char>,char_encoding::standard,unused_type> boost::spirit::x3::standard::lit(std::basic_string<Char> const & s)
```

AST · строки 73–76

```
75 Возвращает { s }
```

<a id="sym-1753310"></a>

## boost::spirit::x3::standard_wide::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 83 · function

```
literal_string<wchar_t const *,char_encoding::standard_wide> boost::spirit::x3::standard_wide::string(wchar_t const * s)
```

AST · строки 83–86

```
85 Возвращает { s }
```

<a id="sym-1753311"></a>

## boost::spirit::x3::standard_wide::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 89 · function

```
literal_string<std::basic_string<wchar_t>,char_encoding::standard_wide> boost::spirit::x3::standard_wide::string(std::basic_string<wchar_t> const & s)
```

AST · строки 89–92

```
91 Возвращает { s }
```

<a id="sym-1753312"></a>

## boost::spirit::x3::standard_wide::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 95 · function

```
literal_string<wchar_t const *,char_encoding::standard_wide,unused_type> boost::spirit::x3::standard_wide::lit(wchar_t const * s)
```

AST · строки 95–98

```
97 Возвращает { s }
```

<a id="sym-1753313"></a>

## boost::spirit::x3::standard_wide::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 101 · function

```
literal_string<std::basic_string<wchar_t>,char_encoding::standard_wide,unused_type> boost::spirit::x3::standard_wide::lit(std::basic_string<wchar_t> const & s)
```

AST · строки 101–104

```
103 Возвращает { s }
```

<a id="sym-1753314"></a>

## boost::spirit::x3::unicode::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 112 · function

```
literal_string<char32_t const *,char_encoding::unicode> boost::spirit::x3::unicode::string(char32_t const * s)
```

AST · строки 112–115

```
114 Возвращает { s }
```

<a id="sym-1753315"></a>

## boost::spirit::x3::unicode::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 118 · function

```
literal_string<std::basic_string<char32_t>,char_encoding::unicode> boost::spirit::x3::unicode::string(std::basic_string<char32_t> const & s)
```

AST · строки 118–121

```
120 Возвращает { s }
```

<a id="sym-1753316"></a>

## boost::spirit::x3::unicode::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 124 · function

```
literal_string<char32_t const *,char_encoding::unicode,unused_type> boost::spirit::x3::unicode::lit(char32_t const * s)
```

AST · строки 124–127

```
126 Возвращает { s }
```

<a id="sym-1753317"></a>

## boost::spirit::x3::unicode::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 130 · function

```
literal_string<std::basic_string<char32_t>,char_encoding::unicode,unused_type> boost::spirit::x3::unicode::lit(std::basic_string<char32_t> const & s)
```

AST · строки 130–133

```
132 Возвращает { s }
```

<a id="sym-1753318"></a>

## boost::spirit::x3::ascii::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 140 · function

```
literal_string<wchar_t const *,char_encoding::ascii> boost::spirit::x3::ascii::string(wchar_t const * s)
```

AST · строки 140–143

```
142 Возвращает { s }
```

<a id="sym-1753319"></a>

## boost::spirit::x3::ascii::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 146 · function

```
literal_string<std::basic_string<wchar_t>,char_encoding::ascii> boost::spirit::x3::ascii::string(std::basic_string<wchar_t> const & s)
```

AST · строки 146–149

```
148 Возвращает { s }
```

<a id="sym-1753320"></a>

## boost::spirit::x3::ascii::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 152 · function

```
literal_string<char const *,char_encoding::ascii,unused_type> boost::spirit::x3::ascii::lit(char const * s)
```

AST · строки 152–155

```
154 Возвращает { s }
```

<a id="sym-1753321"></a>

## boost::spirit::x3::ascii::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 159 · function

```
literal_string<std::basic_string<Char>,char_encoding::ascii,unused_type> boost::spirit::x3::ascii::lit(std::basic_string<Char> const & s)
```

AST · строки 159–162

```
161 Возвращает { s }
```

<a id="sym-1753322"></a>

## boost::spirit::x3::iso8859_1::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 168 · function

```
literal_string<wchar_t const *,char_encoding::iso8859_1> boost::spirit::x3::iso8859_1::string(wchar_t const * s)
```

AST · строки 168–171

```
170 Возвращает { s }
```

<a id="sym-1753323"></a>

## boost::spirit::x3::iso8859_1::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 174 · function

```
literal_string<std::basic_string<wchar_t>,char_encoding::iso8859_1> boost::spirit::x3::iso8859_1::string(std::basic_string<wchar_t> const & s)
```

AST · строки 174–177

```
176 Возвращает { s }
```

<a id="sym-1753324"></a>

## boost::spirit::x3::iso8859_1::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 180 · function

```
literal_string<char const *,char_encoding::iso8859_1,unused_type> boost::spirit::x3::iso8859_1::lit(char const * s)
```

AST · строки 180–183

```
182 Возвращает { s }
```

<a id="sym-1753325"></a>

## boost::spirit::x3::iso8859_1::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 187 · function

```
literal_string<std::basic_string<Char>,char_encoding::iso8859_1,unused_type> boost::spirit::x3::iso8859_1::lit(std::basic_string<Char> const & s)
```

AST · строки 187–190

```
189 Возвращает { s }
```

<a id="sym-1753326"></a>

## boost::spirit::x3::extension::as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 211 · function

```
type boost::spirit::x3::extension::as_parser::call(char const * s)
```

Возвращает результат type с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает type(s)
```

<a id="sym-1753327"></a>

## boost::spirit::x3::extension::as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 230 · function

```
type boost::spirit::x3::extension::as_parser::call(wchar_t const * s)
```

Возвращает результат type с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает type(s)
```

<a id="sym-1753328"></a>

## boost::spirit::x3::extension::as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 249 · function

```
type boost::spirit::x3::extension::as_parser::call(char const * s)
```

Возвращает результат type с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает type(s)
```

<a id="sym-1753329"></a>

## boost::spirit::x3::extension::as_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 264 · function

```
type boost::spirit::x3::extension::as_parser::call(std::basic_string<Char> const & s)
```

AST · строки 264–267

```
266 Возвращает type(s.c_str())
```

<a id="sym-1753330"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/literal_string.hpp, строка 275 · function

```
std::string boost::spirit::x3::get_info::operator ()(literal_string<String,Encoding,Attribute> const & p) const
```

AST · строки 275–278

```
277 Возвращает '"' + to_utf8(p.str) + '"'
```

<a id="sym-1753331"></a>

## boost::spirit::x3::symbols_parser::symbols_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 52 · function

```
boost::spirit::x3::symbols_parser::symbols_parser(std::string const & name="symbols")
```

AST · строки 52–58

```
53 Инициализирует — : add{*this} , remove{*this} , lookup(std::make_shared<Lookup>()) , name_(name)
57 Пустое тело функции.
```

<a id="sym-1753332"></a>

## boost::spirit::x3::symbols_parser::symbols_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 60 · function

```
boost::spirit::x3::symbols_parser::symbols_parser(symbols_parser const & syms)
```

AST · строки 60–66

```
61 Инициализирует — : add{*this} , remove{*this} , lookup(syms.lookup) , name_(syms.name_)
65 Пустое тело функции.
```

<a id="sym-1753333"></a>

## boost::spirit::x3::symbols_parser::symbols_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 69 · function

```
boost::spirit::x3::symbols_parser::symbols_parser(Symbols const & syms,std::string const & name="symbols")
```

AST · строки 69–74

```
70 Инициализирует — : symbols_parser(name)
72 Перебор — for (auto& sym : syms)
73   Вызывает add(sym)
```

<a id="sym-1753334"></a>

## boost::spirit::x3::symbols_parser::symbols_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 77 · function

```
boost::spirit::x3::symbols_parser::symbols_parser(Symbols const & syms,Data const & data,std::string const & name="symbols")
```

AST · строки 77–85

```
79 Инициализирует — : symbols_parser(name)
81 Объявляет — using std::begin;
82 Объявляет — auto di = begin(data);
83 Перебор — for (auto& sym : syms)
84   Вызывает add(sym, *di++)
```

<a id="sym-1753335"></a>

## boost::spirit::x3::symbols_parser::symbols_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 87 · function

```
boost::spirit::x3::symbols_parser::symbols_parser(std::initializer_list<std::pair<char_type const *,T>> syms,std::string const & name="symbols")
```

AST · строки 87–93

```
89 Инициализирует — : symbols_parser(name)
91 Перебор — for (auto& sym : syms)
92   Вызывает add(sym.first, sym.second)
```

<a id="sym-1753336"></a>

## boost::spirit::x3::symbols_parser::symbols_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 95 · function

```
boost::spirit::x3::symbols_parser::symbols_parser(std::initializer_list<char_type const * > syms,std::string const & name="symbols")
```

AST · строки 95–101

```
97 Инициализирует — : symbols_parser(name)
99 Перебор — for (auto str : syms)
100   Вызывает add(str)
```

<a id="sym-1753337"></a>

## boost::spirit::x3::symbols_parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 104 · function

```
symbols_parser & boost::spirit::x3::symbols_parser::operator =(symbols_parser const & rhs)
```

AST · строки 104–109

```
106 Записывает в name_ значение rhs.name_
107 Записывает в lookup значение rhs.lookup
108 Возвращает *this
```

<a id="sym-1753338"></a>

## boost::spirit::x3::symbols_parser::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 111 · function

```
void boost::spirit::x3::symbols_parser::clear()
```

Передаёт управление lookup->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает lookup->clear()
```

<a id="sym-1753339"></a>

## boost::spirit::x3::symbols_parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 121 · function

```
adder const & boost::spirit::x3::symbols_parser::operator =(Str const & str)
```

AST · строки 121–125

```
123 Вызывает lookup->clear()
124 Возвращает add(str)
```

<a id="sym-1753340"></a>

## boost::spirit::x3::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 129 · function

```
adder const & boost::spirit::x3::operator +=(symbols_parser & sym,Str const & str)
```

Возвращает результат sym.add с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает sym.add(str)
```

<a id="sym-1753341"></a>

## boost::spirit::x3::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 136 · function

```
remover const & boost::spirit::x3::operator -=(symbols_parser & sym,Str const & str)
```

Возвращает результат sym.remove с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает sym.remove(str)
```

<a id="sym-1753342"></a>

## boost::spirit::x3::symbols_parser::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 142 · function

```
void boost::spirit::x3::symbols_parser::for_each(F f) const
```

Передаёт управление lookup->for_each с аргументами f. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает lookup->for_each(f)
```

<a id="sym-1753343"></a>

## boost::spirit::x3::symbols_parser::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 148 · function

```
value_type & boost::spirit::x3::symbols_parser::at(Str const & str)
```

Границы Ctags · строки 148–152

```
150 Возвращает *lookup->add(traits::get_string_begin<char_type>(str) , traits::get_string_end<char_type>(str), T())
```

<a id="sym-1753344"></a>

## boost::spirit::x3::symbols_parser::prefix_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 155 · function

```
value_type * boost::spirit::x3::symbols_parser::prefix_find(Iterator & first,Iterator const & last)
```

AST · строки 155–158

```
157 Возвращает lookup->find(first, last, case_compare<Encoding>())
```

<a id="sym-1753345"></a>

## boost::spirit::x3::symbols_parser::prefix_find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 161 · function

```
value_type const * boost::spirit::x3::symbols_parser::prefix_find(Iterator & first,Iterator const & last) const
```

AST · строки 161–164

```
163 Возвращает lookup->find(first, last, case_compare<Encoding>())
```

<a id="sym-1753346"></a>

## boost::spirit::x3::symbols_parser::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 167 · function

```
value_type * boost::spirit::x3::symbols_parser::find(Str const & str)
```

AST · строки 167–171

```
169 Возвращает find_impl(traits::get_string_begin<char_type>(str) , traits::get_string_end<char_type>(str))
```

<a id="sym-1753347"></a>

## boost::spirit::x3::symbols_parser::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 174 · function

```
value_type const * boost::spirit::x3::symbols_parser::find(Str const & str) const
```

AST · строки 174–178

```
176 Возвращает find_impl(traits::get_string_begin<char_type>(str) , traits::get_string_end<char_type>(str))
```

<a id="sym-1753348"></a>

## boost::spirit::x3::symbols_parser::find_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 183 · function

```
value_type * boost::spirit::x3::symbols_parser::find_impl(Iterator begin,Iterator end)
```

AST · строки 183–187

```
185 Объявляет — value_type* r = lookup->find(begin, end, case_compare<Encoding>());
186 Возвращает begin == end ? r : 0
```

<a id="sym-1753349"></a>

## boost::spirit::x3::symbols_parser::find_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 190 · function

```
value_type const * boost::spirit::x3::symbols_parser::find_impl(Iterator begin,Iterator end) const
```

AST · строки 190–194

```
192 Объявляет — value_type const* r = lookup->find(begin, end, case_compare<Encoding>());
193 Возвращает begin == end ? r : 0
```

<a id="sym-1753350"></a>

## boost::spirit::x3::symbols_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 199 · function

```
bool boost::spirit::x3::symbols_parser::parse(Iterator & first,Iterator const & last,Context const & context,unused_type,Attribute & attr) const
```

AST · строки 199–211

```
202 Вызывает x3::skip_over(first, last, context)
204 Если (value_type const* val_ptr = lookup->find(first, last, get_case_compare<Encoding>(context)))
207   Вызывает x3::traits::move_to(*val_ptr, attr)
208   Возвращает true
210 Возвращает false
```

<a id="sym-1753351"></a>

## boost::spirit::x3::symbols_parser::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 213 · function

```
void boost::spirit::x3::symbols_parser::name(std::string const & str)
```

Выполняет присваивание name_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–216

```
215 Записывает в name_ значение str
```

<a id="sym-1753352"></a>

## boost::spirit::x3::symbols_parser::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 217 · function

```
std::string const & boost::spirit::x3::symbols_parser::name() const
```

Границы Ctags · строки 217–220

```
219 Возвращает name_
```

<a id="sym-1753353"></a>

## boost::spirit::x3::symbols_parser::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 226 · function

```
adder const & boost::spirit::x3::symbols_parser::adder::operator ()(Iterator first,Iterator last,T const & val) const
```

AST · строки 226–230

```
228 Вызывает sym.lookup->add(first, last, val)
229 Возвращает *this
```

<a id="sym-1753354"></a>

## boost::spirit::x3::symbols_parser::adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 234 · function

```
adder const & boost::spirit::x3::symbols_parser::adder::operator ()(Str const & s,T const & val=T ()) const
```

AST · строки 234–239

```
236 Вызывает sym.lookup->add(traits::get_string_begin<char_type>(s) , traits::get_string_end<char_type>(s), val)
238 Возвращает *this
```

<a id="sym-1753355"></a>

## boost::spirit::x3::symbols_parser::adder::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 243 · function

```
adder const & boost::spirit::x3::symbols_parser::adder::operator ,(Str const & s) const
```

AST · строки 243–248

```
245 Вызывает sym.lookup->add(traits::get_string_begin<char_type>(s) , traits::get_string_end<char_type>(s), T())
247 Возвращает *this
```

<a id="sym-1753356"></a>

## boost::spirit::x3::symbols_parser::remover::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 257 · function

```
remover const & boost::spirit::x3::symbols_parser::remover::operator ()(Iterator const & first,Iterator const & last) const
```

AST · строки 257–261

```
259 Вызывает sym.lookup->remove(first, last)
260 Возвращает *this
```

<a id="sym-1753357"></a>

## boost::spirit::x3::symbols_parser::remover::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 265 · function

```
remover const & boost::spirit::x3::symbols_parser::remover::operator ()(Str const & s) const
```

AST · строки 265–270

```
267 Вызывает sym.lookup->remove(traits::get_string_begin<char_type>(s) , traits::get_string_end<char_type>(s))
269 Возвращает *this
```

<a id="sym-1753358"></a>

## boost::spirit::x3::symbols_parser::remover::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 274 · function

```
remover const & boost::spirit::x3::symbols_parser::remover::operator ,(Str const & s) const
```

AST · строки 274–279

```
276 Вызывает sym.lookup->remove(traits::get_string_begin<char_type>(s) , traits::get_string_end<char_type>(s))
278 Возвращает *this
```

<a id="sym-1753359"></a>

## boost::spirit::x3::get_info::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/symbols.hpp, строка 294 · function

```
result_type boost::spirit::x3::get_info::operator ()(symbols_parser<Encoding,T,Lookup> const & symbols) const
```

Возвращает результат symbols.name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–299

```
298 Возвращает symbols.name()
```

<a id="sym-1753360"></a>

## boost::spirit::x3::tst_pass_through::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 19 · function

```
Char boost::spirit::x3::tst_pass_through::operator ()(Char ch) const
```

AST · строки 19–22

```
21 Возвращает ch
```

<a id="sym-1753361"></a>

## boost::spirit::x3::tst::tst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 32 · function

```
boost::spirit::x3::tst::tst()
```

AST · строки 32–35

```
33 Инициализирует — : root(0)
34 Пустое тело функции.
```

<a id="sym-1753362"></a>

## boost::spirit::x3::tst::~tst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 37 · function

```
boost::spirit::x3::tst::~tst()
```

Передаёт управление clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает clear()
```

<a id="sym-1753363"></a>

## boost::spirit::x3::tst::tst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 42 · function

```
boost::spirit::x3::tst::tst(tst const & rhs)
```

AST · строки 42–46

```
43 Инициализирует — : root(0)
45 Вызывает copy(rhs)
```

<a id="sym-1753364"></a>

## boost::spirit::x3::tst::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 48 · function

```
tst & boost::spirit::x3::tst::operator =(tst const & rhs)
```

Возвращает результат assign с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–51

```
50 Возвращает assign(rhs)
```

<a id="sym-1753365"></a>

## boost::spirit::x3::tst::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 54 · function

```
T * boost::spirit::x3::tst::find(Iterator & first,Iterator last,CaseCompare caseCompare) const
```

Возвращает результат node::find с аргументами root, first, last, caseCompare. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает node::find(root, first, last, caseCompare)
```

<a id="sym-1753366"></a>

## boost::spirit::x3::tst::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 66 · function

```
T * boost::spirit::x3::tst::add(Iterator first,Iterator last,typename boost::call_traits<T>::param_type val)
```

Возвращает результат node::add с аргументами root, first, last, val, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–72

```
71 Возвращает node::add(root, first, last, val, this)
```

<a id="sym-1753367"></a>

## boost::spirit::x3::tst::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 75 · function

```
void boost::spirit::x3::tst::remove(Iterator first,Iterator last)
```

Передаёт управление node::remove с аргументами root, first, last, this. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает node::remove(root, first, last, this)
```

<a id="sym-1753368"></a>

## boost::spirit::x3::tst::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 80 · function

```
void boost::spirit::x3::tst::clear()
```

AST · строки 80–84

```
82 Вызывает node::destruct_node(root, this)
83 Записывает в root значение 0
```

<a id="sym-1753369"></a>

## boost::spirit::x3::tst::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 87 · function

```
void boost::spirit::x3::tst::for_each(F f) const
```

AST · строки 87–90

```
89 Вызывает node::for_each(root, std::basic_string<Char>(), f)
```

<a id="sym-1753370"></a>

## boost::spirit::x3::tst::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 96 · function

```
void boost::spirit::x3::tst::copy(tst const & rhs)
```

AST · строки 96–99

```
98 Записывает в root значение node::clone_node(rhs.root, this)
```

<a id="sym-1753371"></a>

## boost::spirit::x3::tst::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 101 · function

```
tst & boost::spirit::x3::tst::assign(tst const & rhs)
```

Границы Ctags · строки 101–109

```
103 Если (this != &rhs)
105   Вызывает clear()
106   Вызывает copy(rhs)
108 Возвращает *this
```

<a id="sym-1753372"></a>

## boost::spirit::x3::tst::new_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 113 · function

```
node * boost::spirit::x3::tst::new_node(Char id)
```

AST · строки 113–116

```
115 Возвращает new node(id)
```

<a id="sym-1753373"></a>

## boost::spirit::x3::tst::new_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 118 · function

```
T * boost::spirit::x3::tst::new_data(typename boost::call_traits<T>::param_type val)
```

AST · строки 118–121

```
120 Возвращает new T(val)
```

<a id="sym-1753374"></a>

## boost::spirit::x3::tst::delete_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 123 · function

```
void boost::spirit::x3::tst::delete_node(node * p)
```

AST · строки 123–126

```
125 Операция — delete p
```

<a id="sym-1753375"></a>

## boost::spirit::x3::tst::delete_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst.hpp, строка 128 · function

```
void boost::spirit::x3::tst::delete_data(T * p)
```

AST · строки 128–131

```
130 Операция — delete p
```

<a id="sym-1753376"></a>

## boost::spirit::x3::tst_map::tst_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 25 · function

```
boost::spirit::x3::tst_map::tst_map()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1753377"></a>

## boost::spirit::x3::tst_map::~tst_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 29 · function

```
boost::spirit::x3::tst_map::~tst_map()
```

AST · строки 29–33

```
30 Пустое тело функции.
```

<a id="sym-1753378"></a>

## boost::spirit::x3::tst_map::tst_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 35 · function

```
boost::spirit::x3::tst_map::tst_map(tst_map const & rhs)
```

Передаёт управление copy с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает copy(rhs)
```

<a id="sym-1753379"></a>

## boost::spirit::x3::tst_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 40 · function

```
tst_map & boost::spirit::x3::tst_map::operator =(tst_map const & rhs)
```

Возвращает результат assign с аргументами rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–43

```
42 Возвращает assign(rhs)
```

<a id="sym-1753380"></a>

## boost::spirit::x3::tst_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 46 · function

```
T * boost::spirit::x3::tst_map::find(Iterator & first,Iterator last,Filter filter) const
```

AST · строки 46–65

```
48 Если (first != last)
50   Объявляет — Iterator save = first;
51   Объявляет — typename map_type::const_iterator i = map.find(filter(*first++));
53   Если (i == map.end())
55     Записывает в first значение save
56     Возвращает 0
58   Если (T* p = node::find(i->second.root, first, last, filter))
60     Возвращает p
62   Возвращает i->second.data
64 Возвращает 0
```

<a id="sym-1753381"></a>

## boost::spirit::x3::tst_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 68 · function

```
T * boost::spirit::x3::tst_map::find(Iterator & first,Iterator last) const
```

AST · строки 68–71

```
70 Возвращает find(first, last, tst_pass_through())
```

<a id="sym-1753382"></a>

## boost::spirit::x3::tst_map::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 74 · function

```
bool boost::spirit::x3::tst_map::add(Iterator first,Iterator last,typename boost::call_traits<T>::param_type val)
```

AST · строки 74–99

```
79 Если (first != last)
81   Объявляет — map_data x = {0, 0};
82   Объявляет — std::pair<typename map_type::iterator, bool> r = map.insert(std::pair<Char, map_data>(*first++, x));
85   Если (first != last)
87     Возвращает node::add(r.first->second.root , first, last, val, this) ? true : false
90   Иначе
92     Если (r.first->second.data)
93       Возвращает false
94     Записывает в r.first->second.data значение this->new_data(val)
96   Возвращает true
98 Возвращает false
```

<a id="sym-1753383"></a>

## boost::spirit::x3::tst_map::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 102 · function

```
void boost::spirit::x3::tst_map::remove(Iterator first,Iterator last)
```

AST · строки 102–124

```
104 Если (first != last)
106   Объявляет — typename map_type::iterator i = map.find(*first++);
107   Если (i != map.end())
109     Если (first != last)
111       Вызывает node::remove(i->second.root, first, last, this)
113     Иначе
113       Если (i->second.data)
115         Вызывает this->delete_data(i->second.data)
116         Записывает в i->second.data значение 0
118     Если (i->second.data == 0 && i->second.root == 0)
120       Вызывает map.erase(i)
```

<a id="sym-1753384"></a>

## boost::spirit::x3::tst_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 126 · function

```
void boost::spirit::x3::tst_map::clear()
```

AST · строки 126–135

```
128 Перебор — for (typename map_type::value_type& x : map)
130   Вызывает node::destruct_node(x.second.root, this)
131   Если (x.second.data)
132     Вызывает this->delete_data(x.second.data)
134 Вызывает map.clear()
```

<a id="sym-1753385"></a>

## boost::spirit::x3::tst_map::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 138 · function

```
void boost::spirit::x3::tst_map::for_each(F f) const
```

AST · строки 138–147

```
140 Перебор — for (typename map_type::value_type const& x : map)
142   Объявляет — std::basic_string<Char> s(1, x.first);
143   Вызывает node::for_each(x.second.root, s, f)
144   Если (x.second.data)
145     Вызывает f(s, *x.second.data)
```

<a id="sym-1753386"></a>

## boost::spirit::x3::tst_map::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 161 · function

```
void boost::spirit::x3::tst_map::copy(tst_map const & rhs)
```

AST · строки 161–170

```
163 Перебор — for (typename map_type::value_type const& x : rhs.map)
165   Объявляет — map_data xx = {node::clone_node(x.second.root, this), 0};
166   Если (x.second.data)
167     Записывает в xx.data значение data_pool.construct(*x.second.data)
168   Записывает в map[x.first] значение xx
```

<a id="sym-1753387"></a>

## boost::spirit::x3::tst_map::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 172 · function

```
tst_map & boost::spirit::x3::tst_map::assign(tst_map const & rhs)
```

Границы Ctags · строки 172–184

```
174 Если (this != &rhs)
176   Перебор — for (typename map_type::value_type& x : map)
178     Вызывает node::destruct_node(x.second.root, this)
180   Вызывает map.clear()
181   Вызывает copy(rhs)
183 Возвращает *this
```

<a id="sym-1753388"></a>

## boost::spirit::x3::tst_map::new_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 186 · function

```
node * boost::spirit::x3::tst_map::new_node(Char id)
```

Возвращает результат node_pool.construct с аргументами id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает node_pool.construct(id)
```

<a id="sym-1753389"></a>

## boost::spirit::x3::tst_map::new_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 191 · function

```
T * boost::spirit::x3::tst_map::new_data(typename boost::call_traits<T>::param_type val)
```

Возвращает результат data_pool.construct с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает data_pool.construct(val)
```

<a id="sym-1753390"></a>

## boost::spirit::x3::tst_map::delete_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 196 · function

```
void boost::spirit::x3::tst_map::delete_node(node * p)
```

Передаёт управление node_pool.destroy с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает node_pool.destroy(p)
```

<a id="sym-1753391"></a>

## boost::spirit::x3::tst_map::delete_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/string/tst_map.hpp, строка 201 · function

```
void boost::spirit::x3::tst_map::delete_data(T * p)
```

Передаёт управление data_pool.destroy с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает data_pool.destroy(p)
```

<a id="sym-1753392"></a>

## boost::spirit::x3::position_cache::position_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/position_tagged.hpp, строка 32 · function

```
boost::spirit::x3::position_cache::position_cache(iterator_type first,iterator_type last)
```

AST · строки 32–35

```
35 Инициализирует — : first_(first), last_(last)
35 Пустое тело функции.
```

<a id="sym-1753393"></a>

## boost::spirit::x3::position_cache::position_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/position_tagged.hpp, строка 39 · function

```
boost::iterator_range<iterator_type> boost::spirit::x3::position_cache::position_of(position_tagged const & ast) const
```

AST · строки 39–46

```
41 Возвращает boost::iterator_range<iterator_type>( positions.at(ast.id_first) // throws if out of range , positions.at(ast.id_last) // throws if out of range )
```

<a id="sym-1753394"></a>

## boost::spirit::x3::position_cache::position_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/position_tagged.hpp, строка 54 · function

```
boost::enable_if_c<(!is_base_of<position_tagged,AST>::value),boost::iterator_range<iterator_type>>::type boost::spirit::x3::position_cache::position_of(AST const &) const
```

AST · строки 54–58

```
57 Возвращает boost::iterator_range<iterator_type>()
```

<a id="sym-1753395"></a>

## boost::spirit::x3::position_cache::annotate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/position_tagged.hpp, строка 62 · function

```
void boost::spirit::x3::position_cache::annotate(AST &,iterator_type,iterator_type,mpl::false_)
```

AST · строки 62–65

```
63 Пустое тело функции.
```

<a id="sym-1753396"></a>

## boost::spirit::x3::position_cache::annotate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/position_tagged.hpp, строка 68 · function

```
void boost::spirit::x3::position_cache::annotate(position_tagged & ast,iterator_type first,iterator_type last,mpl::true_)
```

AST · строки 68–74

```
70 Записывает в ast.id_first значение int(positions.size())
71 Вызывает positions.push_back(first)
72 Записывает в ast.id_last значение int(positions.size())
73 Вызывает positions.push_back(last)
```

<a id="sym-1753397"></a>

## boost::spirit::x3::position_cache::annotate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/position_tagged.hpp, строка 77 · function

```
void boost::spirit::x3::position_cache::annotate(AST & ast,iterator_type first,iterator_type last)
```

AST · строки 77–80

```
79 Вызывает annotate(ast, first, last, is_base_of<position_tagged, AST>())
```

<a id="sym-1753398"></a>

## boost::spirit::x3::position_cache::get_positions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/position_tagged.hpp, строка 83 · function

```
Container const & boost::spirit::x3::position_cache::get_positions() const
```

AST · строки 83–86

```
85 Возвращает positions
```

<a id="sym-1753399"></a>

## boost::spirit::x3::position_cache::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/position_tagged.hpp, строка 88 · function

```
iterator_type boost::spirit::x3::position_cache::first() const
```

AST · строки 88–88

```
88 Возвращает first_
```

<a id="sym-1753400"></a>

## boost::spirit::x3::position_cache::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/position_tagged.hpp, строка 89 · function

```
iterator_type boost::spirit::x3::position_cache::last() const
```

AST · строки 89–89

```
89 Возвращает last_
```

<a id="sym-1753401"></a>

## boost::spirit::x3::forward_ast::forward_ast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 28 · function

```
boost::spirit::x3::forward_ast::forward_ast()
```

AST · строки 28–28

```
28 Инициализирует — : p_(new T)
28 Пустое тело функции.
```

<a id="sym-1753402"></a>

## boost::spirit::x3::forward_ast::forward_ast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 30 · function

```
boost::spirit::x3::forward_ast::forward_ast(forward_ast const & operand)
```

AST · строки 30–31

```
31 Инициализирует — : p_(new T(operand.get()))
31 Пустое тело функции.
```

<a id="sym-1753403"></a>

## boost::spirit::x3::forward_ast::forward_ast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 33 · function

```
boost::spirit::x3::forward_ast::forward_ast(forward_ast && operand)
```

AST · строки 33–37

```
34 Инициализирует — : p_(operand.p_)
36 Записывает в operand.p_ значение 0
```

<a id="sym-1753404"></a>

## boost::spirit::x3::forward_ast::forward_ast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 39 · function

```
boost::spirit::x3::forward_ast::forward_ast(T const & operand)
```

AST · строки 39–40

```
40 Инициализирует — : p_(new T(operand))
40 Пустое тело функции.
```

<a id="sym-1753405"></a>

## boost::spirit::x3::forward_ast::forward_ast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 42 · function

```
boost::spirit::x3::forward_ast::forward_ast(T && operand)
```

AST · строки 42–43

```
43 Инициализирует — : p_(new T(std::move(operand)))
43 Пустое тело функции.
```

<a id="sym-1753406"></a>

## boost::spirit::x3::forward_ast::~forward_ast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 45 · function

```
boost::spirit::x3::forward_ast::~forward_ast()
```

Передаёт управление boost::checked_delete с аргументами p_. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает boost::checked_delete(p_)
```

<a id="sym-1753407"></a>

## boost::spirit::x3::forward_ast::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 50 · function

```
forward_ast & boost::spirit::x3::forward_ast::operator =(forward_ast const & rhs)
```

Границы Ctags · строки 50–54

```
52 Вызывает assign(rhs.get())
53 Возвращает *this
```

<a id="sym-1753408"></a>

## boost::spirit::x3::forward_ast::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 56 · function

```
void boost::spirit::x3::forward_ast::swap(forward_ast & operand)
```

AST · строки 56–61

```
58 Объявляет — T* temp = operand.p_;
59 Записывает в operand.p_ значение p_
60 Записывает в p_ значение temp
```

<a id="sym-1753409"></a>

## boost::spirit::x3::forward_ast::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 63 · function

```
forward_ast & boost::spirit::x3::forward_ast::operator =(T const & rhs)
```

Границы Ctags · строки 63–67

```
65 Вызывает assign(rhs)
66 Возвращает *this
```

<a id="sym-1753410"></a>

## boost::spirit::x3::forward_ast::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 69 · function

```
forward_ast & boost::spirit::x3::forward_ast::operator =(forward_ast && rhs)
```

Границы Ctags · строки 69–73

```
71 Вызывает swap(rhs)
72 Возвращает *this
```

<a id="sym-1753411"></a>

## boost::spirit::x3::forward_ast::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 75 · function

```
forward_ast & boost::spirit::x3::forward_ast::operator =(T && rhs)
```

Границы Ctags · строки 75–79

```
77 Записывает в get() значение std::move(rhs)
78 Возвращает *this
```

<a id="sym-1753412"></a>

## boost::spirit::x3::forward_ast::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 81 · function

```
T & boost::spirit::x3::forward_ast::get()
```

Границы Ctags · строки 81–81

```
81 Возвращает *get_pointer()
```

<a id="sym-1753413"></a>

## boost::spirit::x3::forward_ast::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 82 · function

```
const T & boost::spirit::x3::forward_ast::get() const
```

Границы Ctags · строки 82–82

```
82 Возвращает *get_pointer()
```

<a id="sym-1753414"></a>

## boost::spirit::x3::forward_ast::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 84 · function

```
T * boost::spirit::x3::forward_ast::get_pointer()
```

Границы Ctags · строки 84–84

```
84 Возвращает p_
```

<a id="sym-1753415"></a>

## boost::spirit::x3::forward_ast::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 85 · function

```
const T * boost::spirit::x3::forward_ast::get_pointer() const
```

AST · строки 85–85

```
85 Возвращает p_
```

<a id="sym-1753416"></a>

## boost::spirit::x3::forward_ast::operator T const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 87 · function

```
boost::spirit::x3::forward_ast::operator T const&() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–87

```
87 Возвращает this->get()
```

<a id="sym-1753417"></a>

## boost::spirit::x3::forward_ast::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 88 · function

```
boost::spirit::x3::forward_ast::operator T&()
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88–88

```
88 Возвращает this->get()
```

<a id="sym-1753418"></a>

## boost::spirit::x3::forward_ast::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 92 · function

```
void boost::spirit::x3::forward_ast::assign(const T & rhs)
```

Границы Ctags · строки 92–95

```
94 Записывает в this->get() значение rhs
```

<a id="sym-1753419"></a>

## boost::spirit::x3::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 105 · function

```
void boost::spirit::x3::swap(forward_ast<T> & lhs,forward_ast<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает lhs.swap(rhs)
```

<a id="sym-1753420"></a>

## boost::spirit::x3::variant::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 143 · function

```
variant () boost::spirit::x3::variant::BOOST_NOEXCEPT_IF(std::is_nothrow_default_constructible<variant_type>::value)
```

AST · строки 143–143

```
143 Инициализирует — : var()
143 Пустое тело функции.
```

<a id="sym-1753421"></a>

## boost::spirit::x3::variant::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 153 · function

```
variant const & rhs boost::spirit::x3::variant::BOOST_NOEXCEPT_IF(std::is_nothrow_copy_constructible<variant_type>::value)
```

AST · строки 153–154

```
154 Инициализирует — : var(rhs.var)
154 Пустое тело функции.
```

<a id="sym-1753422"></a>

## boost::spirit::x3::variant::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 159 · function

```
variant && rhs boost::spirit::x3::variant::BOOST_NOEXCEPT_IF(std::is_nothrow_move_constructible<variant_type>::value)
```

AST · строки 159–160

```
160 Инициализирует — : var(std::move(rhs.var))
160 Пустое тело функции.
```

<a id="sym-1753423"></a>

## boost::spirit::x3::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 162 · function

```
variant & boost::spirit::x3::variant::operator =(variant const & rhs)
```

Границы Ctags · строки 162–166

```
164 Записывает в var значение rhs.get()
165 Возвращает *this
```

<a id="sym-1753424"></a>

## boost::spirit::x3::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 168 · function

```
variant & boost::spirit::x3::variant::operator =(variant && rhs)
```

Границы Ctags · строки 168–172

```
170 Записывает в var значение std::move(rhs.get())
171 Возвращает *this
```

<a id="sym-1753425"></a>

## boost::spirit::x3::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 175 · function

```
variant & boost::spirit::x3::variant::operator =(T const & rhs)
```

Границы Ctags · строки 175–179

```
177 Записывает в var значение rhs
178 Возвращает *this
```

<a id="sym-1753426"></a>

## boost::spirit::x3::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 182 · function

```
variant & boost::spirit::x3::variant::operator =(T && rhs)
```

Границы Ctags · строки 182–186

```
184 Записывает в var значение std::forward<T>(rhs)
185 Возвращает *this
```

<a id="sym-1753427"></a>

## boost::spirit::x3::variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 189 · function

```
F::result_type boost::spirit::x3::variant::apply_visitor(F const & v)
```

Возвращает результат var.apply_visitor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает var.apply_visitor(v)
```

<a id="sym-1753428"></a>

## boost::spirit::x3::variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 195 · function

```
F::result_type boost::spirit::x3::variant::apply_visitor(F const & v) const
```

Возвращает результат var.apply_visitor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает var.apply_visitor(v)
```

<a id="sym-1753429"></a>

## boost::spirit::x3::variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 201 · function

```
F::result_type boost::spirit::x3::variant::apply_visitor(F & v)
```

Возвращает результат var.apply_visitor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает var.apply_visitor(v)
```

<a id="sym-1753430"></a>

## boost::spirit::x3::variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 207 · function

```
F::result_type boost::spirit::x3::variant::apply_visitor(F & v) const
```

Возвращает результат var.apply_visitor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает var.apply_visitor(v)
```

<a id="sym-1753431"></a>

## boost::spirit::x3::variant::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 212 · function

```
variant_type const & boost::spirit::x3::variant::get() const
```

Границы Ctags · строки 212–215

```
214 Возвращает var
```

<a id="sym-1753432"></a>

## boost::spirit::x3::variant::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 217 · function

```
variant_type & boost::spirit::x3::variant::get()
```

Границы Ctags · строки 217–220

```
219 Возвращает var
```

<a id="sym-1753433"></a>

## boost::spirit::x3::variant::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 222 · function

```
void boost::spirit::x3::variant::swap(variant & rhs)
```

Передаёт управление var.swap с аргументами rhs.var. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает var.swap(rhs.var)
```

<a id="sym-1753434"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 238 · function

```
T const & boost::get(boost::spirit::x3::variant<Types...> const & x)
```

AST · строки 238–241

```
240 Возвращает boost::get<T>(x.get())
```

<a id="sym-1753435"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 245 · function

```
T & boost::get(boost::spirit::x3::variant<Types...> & x)
```

AST · строки 245–248

```
247 Возвращает boost::get<T>(x.get())
```

<a id="sym-1753436"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 252 · function

```
T const * boost::get(boost::spirit::x3::variant<Types...> const * x)
```

AST · строки 252–255

```
254 Возвращает boost::get<T>(&x->get())
```

<a id="sym-1753437"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/ast/variant.hpp, строка 259 · function

```
T * boost::get(boost::spirit::x3::variant<Types...> * x)
```

AST · строки 259–262

```
261 Возвращает boost::get<T>(&x->get())
```

<a id="sym-1753438"></a>

## boost::spirit::x3::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 19 · function

```
boost::spirit::x3::context::context(T & val,Next const & next)
```

AST · строки 19–20

```
20 Инициализирует — : val(val), next(next)
20 Пустое тело функции.
```

<a id="sym-1753439"></a>

## boost::spirit::x3::context::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 22 · function

```
T & boost::spirit::x3::context::get(mpl::identity<ID>) const
```

Границы Ctags · строки 22–25

```
24 Возвращает val
```

<a id="sym-1753440"></a>

## boost::spirit::x3::context::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 28 · function

```
decltype(auto) boost::spirit::x3::context::get(ID_ id) const
```

Возвращает результат next.get с аргументами id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает next.get(id)
```

<a id="sym-1753441"></a>

## boost::spirit::x3::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 40 · function

```
boost::spirit::x3::context::context(T & val)
```

AST · строки 40–41

```
41 Инициализирует — : val(val)
41 Пустое тело функции.
```

<a id="sym-1753442"></a>

## boost::spirit::x3::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 43 · function

```
boost::spirit::x3::context::context(T & val,unused_type)
```

AST · строки 43–44

```
44 Инициализирует — : val(val)
44 Пустое тело функции.
```

<a id="sym-1753443"></a>

## boost::spirit::x3::context::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 46 · function

```
T & boost::spirit::x3::context::get(mpl::identity<ID>) const
```

Границы Ctags · строки 46–49

```
48 Возвращает val
```

<a id="sym-1753444"></a>

## boost::spirit::x3::context::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 52 · function

```
unused_type boost::spirit::x3::context::get(ID_) const
```

AST · строки 52–55

```
54 Возвращает {}
```

<a id="sym-1753445"></a>

## boost::spirit::x3::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 61 · function

```
decltype(auto) boost::spirit::x3::get(Context const & context)
```

AST · строки 61–64

```
63 Возвращает context.get(mpl::identity<Tag>())
```

<a id="sym-1753446"></a>

## boost::spirit::x3::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 67 · function

```
context<ID,T,Next> boost::spirit::x3::make_context(T & val,Next const & next)
```

AST · строки 67–70

```
69 Возвращает { val, next }
```

<a id="sym-1753447"></a>

## boost::spirit::x3::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 73 · function

```
context<ID,T> boost::spirit::x3::make_context(T & val)
```

AST · строки 73–76

```
75 Возвращает { val }
```

<a id="sym-1753448"></a>

## boost::spirit::x3::detail::make_unique_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 82 · function

```
Next const & boost::spirit::x3::detail::make_unique_context(T &,Next const & next,FoundVal &)
```

AST · строки 82–85

```
84 Возвращает next
```

<a id="sym-1753449"></a>

## boost::spirit::x3::detail::make_unique_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 89 · function

```
context<ID,T,Next> boost::spirit::x3::detail::make_unique_context(T & val,Next const & next,unused_type)
```

AST · строки 89–92

```
91 Возвращает { val, next }
```

<a id="sym-1753450"></a>

## boost::spirit::x3::make_unique_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/context.hpp, строка 97 · function

```
auto boost::spirit::x3::make_unique_context(T & val,Next const & next)
```

AST · строки 97–100

```
99 Возвращает detail::make_unique_context<ID>(val, next, x3::get<ID>(next))
```

<a id="sym-1753451"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_BASE::expectation_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 70 · function

```
boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_BASE::expectation_failure(Iterator where,std::string const & which)
```

Границы Ctags · строки 70–77

```
77 Пустое тело функции.
```

<a id="sym-1753452"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_BASE::where

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 80 · function

```
BOOST_ATTRIBUTE_NODISCARD Iterator const & boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_BASE::where() const
```

Границы Ctags · строки 80–80

```
80 Возвращает where_
```

<a id="sym-1753453"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_BASE::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 83 · function

```
BOOST_ATTRIBUTE_NODISCARD std::string const & boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_BASE::which() const
```

Границы Ctags · строки 83–83

```
83 Возвращает which_
```

<a id="sym-1753454"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::where

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 111 · function

```
BOOST_ATTRIBUTE_NODISCARD decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::where(expectation_failure<Iterator> const & failure)
```

Возвращает результат failure.where без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает failure.where()
```

<a id="sym-1753455"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 115 · function

```
BOOST_ATTRIBUTE_NODISCARD decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::which(expectation_failure<Iterator> const & failure)
```

Возвращает результат failure.which без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает failure.which()
```

<a id="sym-1753456"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::where

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 120 · function

```
BOOST_ATTRIBUTE_NODISCARD decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::where(std::optional<expectation_failure<Iterator>> const & failure)
```

Возвращает результат failure->where без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает failure->where()
```

<a id="sym-1753457"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 124 · function

```
BOOST_ATTRIBUTE_NODISCARD decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::which(std::optional<expectation_failure<Iterator>> const & failure)
```

Возвращает результат failure->which без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает failure->which()
```

<a id="sym-1753458"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::where

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 129 · function

```
BOOST_ATTRIBUTE_NODISCARD decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::where(boost::optional<expectation_failure<Iterator>> const & failure)
```

Возвращает результат failure->where без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает failure->where()
```

<a id="sym-1753459"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 133 · function

```
BOOST_ATTRIBUTE_NODISCARD decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::which(boost::optional<expectation_failure<Iterator>> const & failure)
```

Возвращает результат failure->which без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает failure->which()
```

<a id="sym-1753460"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::where

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 138 · function

```
BOOST_ATTRIBUTE_NODISCARD decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::where(std::reference_wrapper<std::optional<expectation_failure<Iterator>>> const & failure)
```

AST · строки 138–138

```
138 Возвращает failure.get()->where()
```

<a id="sym-1753461"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 142 · function

```
BOOST_ATTRIBUTE_NODISCARD decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::which(std::reference_wrapper<std::optional<expectation_failure<Iterator>>> const & failure)
```

AST · строки 142–142

```
142 Возвращает failure.get()->which()
```

<a id="sym-1753462"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::where

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 147 · function

```
BOOST_ATTRIBUTE_NODISCARD decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::where(std::reference_wrapper<boost::optional<expectation_failure<Iterator>>> const & failure)
```

AST · строки 147–147

```
147 Возвращает failure.get()->where()
```

<a id="sym-1753463"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 151 · function

```
BOOST_ATTRIBUTE_NODISCARD decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::expectation_failure_helpers::which(std::reference_wrapper<boost::optional<expectation_failure<Iterator>>> const & failure)
```

AST · строки 151–151

```
151 Возвращает failure.get()->which()
```

<a id="sym-1753464"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 163 · prototype

```
bool boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure_impl(unused_type const &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1753465"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 165 · function

```
bool boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure_impl(bool & failure)
```

AST · строки 165–167

```
166 Возвращает failure
```

<a id="sym-1753466"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 170 · function

```
bool boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure_impl(std::optional<expectation_failure<Iterator>> const & failure)
```

Возвращает результат failure.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает failure.has_value()
```

<a id="sym-1753467"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 176 · function

```
bool boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure_impl(boost::optional<expectation_failure<Iterator>> const & failure)
```

Возвращает результат failure.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает failure.has_value()
```

<a id="sym-1753468"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 182 · function

```
bool boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure_impl(std::reference_wrapper<T> const & ref)
```

AST · строки 182–185

```
184 Возвращает has_expectation_failure_impl(ref.get())
```

<a id="sym-1753469"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 189 · function

```
void boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure_impl(bool & failure,T && value)
```

AST · строки 189–192

```
191 Записывает в failure значение std::forward<T>(value)
```

<a id="sym-1753470"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 195 · function

```
void boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure_impl(std::optional<expectation_failure<Iterator>> & failure,T && value)
```

AST · строки 195–198

```
197 Записывает в failure значение std::forward<T>(value)
```

<a id="sym-1753471"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 201 · function

```
void boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure_impl(boost::optional<expectation_failure<Iterator>> & failure,T && value)
```

AST · строки 201–204

```
203 Записывает в failure значение std::forward<T>(value)
```

<a id="sym-1753472"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 207 · function

```
void boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure_impl(std::reference_wrapper<AnyExpectationFailure> & failure,T && value)
```

AST · строки 207–210

```
209 Вызывает set_expectation_failure_impl(failure.get(), std::forward<T>(value))
```

<a id="sym-1753473"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 214 · prototype

```
void boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure_impl(unused_type const &)
```

Явное объявление · строки 214–214

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1753474"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 217 · function

```
void boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure_impl(bool & failure)
```

Выполняет присваивание failure из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в failure значение false
```

<a id="sym-1753475"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 223 · function

```
void boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure_impl(std::optional<expectation_failure<Iterator>> & failure)
```

Передаёт управление failure.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает failure.reset()
```

<a id="sym-1753476"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 229 · function

```
void boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure_impl(boost::optional<expectation_failure<Iterator>> & failure)
```

Передаёт управление failure.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает failure.reset()
```

<a id="sym-1753477"></a>

## boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 235 · function

```
void boost::spirit::x3::detail::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure_impl(std::reference_wrapper<T> & ref)
```

AST · строки 235–238

```
237 Возвращает clear_expectation_failure_impl(ref.get())
```

<a id="sym-1753478"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 247 · function

```
BOOST_ATTRIBUTE_NODISCARD bool boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::has_expectation_failure(Context const & context)
```

AST · строки 247–262

```
248 Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
249   Вызывает boost::ignore_unused(context)
250   Возвращает false
251   Ветка препроцессора — #else
252     Операция — using T = expectation_failure_t<Context>;
253     Операция — static_assert( !std::is_same_v<unused_type, T>, "Context type was not specified for x3::expectation_failure_tag. " "You probably forgot: `x3::with<x3::expectation_failure_tag>(failure)[p]`. " "Note that you must also bind the context to your skipper." );
259     Возвращает detail::has_expectation_failure_impl( x3::get<expectation_failure_tag>(context))
```

<a id="sym-1753479"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 269 · function

```
void boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure(Iterator const & where,Subject const & subject,Context const & context)
```

AST · строки 269–300

```
274 Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
275   Вызывает boost::ignore_unused(where, subject, context)
277   Ветка препроцессора — #else
278     Операция — using T = expectation_failure_t<Context>;
279     Операция — static_assert( !std::is_same_v<unused_type, T>, "Context type was not specified for x3::expectation_failure_tag. " "You probably forgot: `x3::with<x3::expectation_failure_tag>(failure)[p]`. " "Note that you must also bind the context to your skipper." );
286     Если (std::is_same_v<T, bool>)
288       Вызывает boost::ignore_unused(where, subject)
289       Вызывает detail::set_expectation_failure_impl( x3::get<expectation_failure_tag>(context), true)
293     Иначе
295       Вызывает detail::set_expectation_failure_impl( x3::get<expectation_failure_tag>(context), expectation_failure<Iterator>(where, what(subject)))
```

<a id="sym-1753480"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 324 · function

```
void boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::set_expectation_failure(AnyExpectationFailure const & existing_failure,Context const & context)
```

AST · строки 324–348

```
328 Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
329   Вызывает boost::ignore_unused(existing_failure, context)
331   Ветка препроцессора — #else
332     Операция — using T = expectation_failure_t<Context>;
333     Операция — static_assert( !std::is_same_v<T, unused_type>, "Context type was not specified for x3::expectation_failure_tag. " "You probably forgot: `x3::with<x3::expectation_failure_tag>(failure)[p]`. " "Note that you must also bind the context to your skipper." );
340     Операция — static_assert( std::is_assignable_v<T, AnyExpectationFailure const&>, "previous/current expectation failure types should be compatible" );
345     Вызывает detail::set_expectation_failure_impl( x3::get<expectation_failure_tag>(context), existing_failure)
```

<a id="sym-1753481"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::get_expectation_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 352 · prototype

```
decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::get_expectation_failure(Context const &)
```

Явное объявление · строки 352–352

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1753482"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::get_expectation_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 357 · function

```
BOOST_ATTRIBUTE_NODISCARD decltype(auto) boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::get_expectation_failure(Context const & context)
```

AST · строки 357–368

```
359 Операция — using T = expectation_failure_t<Context>;
360 Операция — static_assert( !std::is_same_v<T, unused_type>, "Context type was not specified for x3::expectation_failure_tag. " "You probably forgot: `x3::with<x3::expectation_failure_tag>(failure)[p]`. " "Note that you must also bind the context to your skipper." );
367 Возвращает x3::get<expectation_failure_tag>(context)
```

<a id="sym-1753483"></a>

## boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/expectation.hpp, строка 372 · function

```
void boost::spirit::x3::BOOST_SPIRIT_X3_EXPECTATION_FAILURE_NS::clear_expectation_failure(Context const & context)
```

AST · строки 372–387

```
374 Ветка препроцессора — #if BOOST_SPIRIT_X3_THROW_EXPECTATION_FAILURE
375   Вызывает boost::ignore_unused(context)
376   Ветка препроцессора — #else
377     Операция — using T = expectation_failure_t<Context>;
378     Операция — static_assert( !std::is_same_v<T, unused_type>, "Context type was not specified for x3::expectation_failure_tag. " "You probably forgot: `x3::with<x3::expectation_failure_tag>(failure)[p]`. " "Note that you must also bind the context to your skipper." );
384     Вызывает detail::clear_expectation_failure_impl( x3::get<expectation_failure_tag>(context))
```

<a id="sym-1753484"></a>

## boost::spirit::x3::case_compare::in_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/no_case.hpp, строка 22 · function

```
bool boost::spirit::x3::case_compare::in_set(Char ch,CharSet const & set)
```

Возвращает результат set.test с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает set.test(ch)
```

<a id="sym-1753485"></a>

## boost::spirit::x3::case_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/no_case.hpp, строка 28 · function

```
int32_t boost::spirit::x3::case_compare::operator ()(Char lc,Char rc) const
```

AST · строки 28–31

```
30 Возвращает lc - rc
```

<a id="sym-1753486"></a>

## boost::spirit::x3::case_compare::get_char_class_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/no_case.hpp, строка 34 · function

```
CharClassTag boost::spirit::x3::case_compare::get_char_class_tag(CharClassTag tag) const
```

AST · строки 34–37

```
36 Возвращает tag
```

<a id="sym-1753487"></a>

## boost::spirit::x3::no_case_compare::in_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/no_case.hpp, строка 44 · function

```
bool boost::spirit::x3::no_case_compare::in_set(Char ch_,CharSet const & set)
```

AST · строки 44–51

```
46 Операция — using char_type = typename Encoding::classify_type;
47 Объявляет — auto ch = char_type(ch_);
48 Возвращает set.test(ch) || set.test(Encoding::islower(ch) ? Encoding::toupper(ch) : Encoding::tolower(ch))
```

<a id="sym-1753488"></a>

## boost::spirit::x3::no_case_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/no_case.hpp, строка 54 · function

```
int32_t boost::spirit::x3::no_case_compare::operator ()(Char lc_,Char const rc_) const
```

AST · строки 54–61

```
56 Операция — using char_type = typename Encoding::classify_type;
57 Объявляет — auto lc = char_type(lc_);
58 Объявляет — auto rc = char_type(rc_);
59 Возвращает Encoding::islower(rc) ? Encoding::tolower(lc) - rc : Encoding::toupper(lc) - rc
```

<a id="sym-1753489"></a>

## boost::spirit::x3::no_case_compare::get_char_class_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/no_case.hpp, строка 64 · function

```
CharClassTag boost::spirit::x3::no_case_compare::get_char_class_tag(CharClassTag tag) const
```

AST · строки 64–67

```
66 Возвращает tag
```

<a id="sym-1753490"></a>

## boost::spirit::x3::no_case_compare::get_char_class_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/no_case.hpp, строка 69 · function

```
alpha_tag boost::spirit::x3::no_case_compare::get_char_class_tag(lower_tag) const
```

AST · строки 69–72

```
71 Возвращает {}
```

<a id="sym-1753491"></a>

## boost::spirit::x3::no_case_compare::get_char_class_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/no_case.hpp, строка 74 · function

```
alpha_tag boost::spirit::x3::no_case_compare::get_char_class_tag(upper_tag) const
```

AST · строки 74–77

```
76 Возвращает {}
```

<a id="sym-1753492"></a>

## boost::spirit::x3::get_case_compare_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/no_case.hpp, строка 82 · function

```
case_compare<Encoding> boost::spirit::x3::get_case_compare_impl(unused_type const &)
```

AST · строки 82–85

```
84 Возвращает {}
```

<a id="sym-1753493"></a>

## boost::spirit::x3::get_case_compare_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/no_case.hpp, строка 88 · function

```
no_case_compare<Encoding> boost::spirit::x3::get_case_compare_impl(no_case_tag const &)
```

AST · строки 88–91

```
90 Возвращает {}
```

<a id="sym-1753494"></a>

## boost::spirit::x3::get_case_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/no_case.hpp, строка 94 · function

```
decltype(auto) boost::spirit::x3::get_case_compare(Context const & context)
```

AST · строки 94–97

```
96 Возвращает get_case_compare_impl<Encoding>(x3::get<no_case_tag>(context))
```

<a id="sym-1753495"></a>

## boost::spirit::x3::detail::radix_traits::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 113 · function

```
bool boost::spirit::x3::detail::radix_traits::is_valid(Char ch)
```

AST · строки 113–118

```
115 Возвращает (ch >= '0' && ch <= (Radix > 10 ? '9' : static_cast<Char>('0' + Radix -1))) || (Radix > 10 && ch >= 'a' && ch <= static_cast<Char>('a' + Radix -10 -1)) || (Radix > 10 && ch >= 'A' && ch <= static_cast<Char>('A' + Radix -10 -1))
```

<a id="sym-1753496"></a>

## boost::spirit::x3::detail::radix_traits::digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 121 · function

```
unsigned boost::spirit::x3::detail::radix_traits::digit(Char ch)
```

AST · строки 121–126

```
123 Возвращает (Radix <= 10 || (ch >= '0' && ch <= '9')) ? ch - '0' : char_encoding::ascii::tolower(ch) - 'a' + 10
```

<a id="sym-1753497"></a>

## boost::spirit::x3::detail::positive_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 138 · function

```
void boost::spirit::x3::detail::positive_accumulator::add(T & n,Char ch,mpl::false_)
```

AST · строки 138–142

```
140 Объявляет — const int digit = radix_traits<Radix>::digit(ch);
141 Записывает в n значение n * T(Radix) + T(digit)
```

<a id="sym-1753498"></a>

## boost::spirit::x3::detail::positive_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 145 · function

```
bool boost::spirit::x3::detail::positive_accumulator::add(T & n,Char ch,mpl::true_)
```

AST · строки 145–162

```
148 Объявляет — T const max = (std::numeric_limits<T>::max)();
149 Объявляет — T const val = max / Radix;
150 Если (n > val)
151   Возвращает false
153 Объявляет — T tmp = n * Radix;
156 Объявляет — const int digit = radix_traits<Radix>::digit(ch);
157 Если (tmp > max - digit)
158   Возвращает false
160 Записывает в n значение tmp + static_cast<T>(digit)
161 Возвращает true
```

<a id="sym-1753499"></a>

## boost::spirit::x3::detail::negative_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 169 · function

```
void boost::spirit::x3::detail::negative_accumulator::add(T & n,Char ch,mpl::false_)
```

AST · строки 169–173

```
171 Объявляет — const int digit = radix_traits<Radix>::digit(ch);
172 Записывает в n значение n * T(Radix) - T(digit)
```

<a id="sym-1753500"></a>

## boost::spirit::x3::detail::negative_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 176 · function

```
bool boost::spirit::x3::detail::negative_accumulator::add(T & n,Char ch,mpl::true_)
```

AST · строки 176–193

```
179 Объявляет — T const min = (std::numeric_limits<T>::min)();
180 Объявляет — T const val = min / T(Radix);
181 Если (n < val)
182   Возвращает false
184 Объявляет — T tmp = n * Radix;
187 Объявляет — int const digit = radix_traits<Radix>::digit(ch);
188 Если (tmp < min + digit)
189   Возвращает false
191 Записывает в n значение tmp - static_cast<T>(digit)
192 Возвращает true
```

<a id="sym-1753501"></a>

## boost::spirit::x3::detail::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 204 · function

```
bool boost::spirit::x3::detail::int_extractor::call(Char ch,std::size_t count,T & n,mpl::true_)
```

AST · строки 204–219

```
206 Объявляет — std::size_t constexpr overflow_free = digits_traits<T, Radix>::value - 1;
209 Если (count < overflow_free)
211   Вызывает Accumulator::add(n, ch, mpl::false_())
213 Иначе
215   Если (!Accumulator::add(n, ch, mpl::true_()))
216     Возвращает false
218 Возвращает true
```

<a id="sym-1753502"></a>

## boost::spirit::x3::detail::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 223 · function

```
bool boost::spirit::x3::detail::int_extractor::call(Char ch,std::size_t,T & n,mpl::false_)
```

AST · строки 223–228

```
226 Вызывает Accumulator::add(n, ch, mpl::false_())
227 Возвращает true
```

<a id="sym-1753503"></a>

## boost::spirit::x3::detail::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 232 · function

```
bool boost::spirit::x3::detail::int_extractor::call(Char,std::size_t,unused_type,mpl::false_)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 232–235

```
234 Возвращает true
```

<a id="sym-1753504"></a>

## boost::spirit::x3::detail::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 239 · function

```
bool boost::spirit::x3::detail::int_extractor::call(Char ch,std::size_t count,T & n)
```

AST · строки 239–249

```
241 Возвращает call(ch, count, n , mpl::bool_< ( (MaxDigits < 0) || (MaxDigits > digits_traits<T, Radix>::value) ) && traits::check_overflow<T>::value >() )
```

<a id="sym-1753505"></a>

## boost::spirit::x3::detail::check_max_digits::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 261 · function

```
bool boost::spirit::x3::detail::check_max_digits::call(std::size_t count)
```

Результат определяет оператор < для левого операнда count и правого операнда MaxDigits.

AST · строки 261–264

```
263 Возвращает count < MaxDigits
```

<a id="sym-1753506"></a>

## boost::spirit::x3::detail::check_max_digits::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 271 · function

```
bool boost::spirit::x3::detail::check_max_digits::call(std::size_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 271–274

```
273 Возвращает true
```

<a id="sym-1753507"></a>

## boost::spirit::x3::detail::extract_int::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 305 · function

```
bool boost::spirit::x3::detail::extract_int::parse_main(Iterator & first,Iterator const & last,Attribute & attr)
```

AST с фрагментами · строки 305–350

```
310 Операция — typedef radix_traits<Radix> radix_check;
311 Операция — typedef int_extractor<Radix, Accumulator, MaxDigits> extractor;
312 Операция — typedef typename std::iterator_traits<Iterator>::value_type char_type;
316 Объявляет — Iterator it = first;
317 Объявляет — std::size_t leading_zeros = 0;
318 Если (!Accumulate)
321   Цикл с условием — while (it != last && *it == '0' && leading_zeros < MaxDigits)
323     Операция — ++it
324     Операция — ++leading_zeros
328 Операция — typedef typename traits::attribute_type<Attribute>::type attribute_type;
332 Объявляет — attribute_type val = Accumulate ? attr : attribute_type(0);
333 Объявляет — std::size_t count = 0;
334 Объявляет — char_type ch;
336 Цикл с условием — while (true)
338   Вызывает BOOST_PP_REPEAT( SPIRIT_NUMERICS_LOOP_UNROLL , SPIRIT_NUMERIC_INNER_LOOP, _)
343 Если (count + leading_zeros >= MinDigits)
345   Вызывает traits::move_to(val, attr)
346   Записывает в first значение it
347   Возвращает true
349 Возвращает false
```

<a id="sym-1753508"></a>

## boost::spirit::x3::detail::extract_int::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 357 · function

```
bool boost::spirit::x3::detail::extract_int::parse(Iterator & first,Iterator const & last,unused_type)
```

AST · строки 357–364

```
362 Объявляет — T n = 0;
363 Возвращает parse_main(first, last, n)
```

<a id="sym-1753509"></a>

## boost::spirit::x3::detail::extract_int::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 368 · function

```
bool boost::spirit::x3::detail::extract_int::parse(Iterator & first,Iterator const & last,Attribute & attr)
```

Возвращает результат parse_main с аргументами first, last, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–374

```
373 Возвращает parse_main(first, last, attr)
```

<a id="sym-1753510"></a>

## boost::spirit::x3::detail::extract_int::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 404 · function

```
bool boost::spirit::x3::detail::extract_int::parse_main(Iterator & first,Iterator const & last,Attribute & attr)
```

AST с фрагментами · строки 404–464

```
409 Операция — typedef radix_traits<Radix> radix_check;
410 Операция — typedef int_extractor<Radix, Accumulator, -1> extractor;
411 Операция — typedef typename std::iterator_traits<Iterator>::value_type char_type;
415 Объявляет — Iterator it = first;
416 Объявляет — std::size_t count = 0;
417 Если (!Accumulate)
420   Цикл с условием — while (it != last && *it == '0')
422     Операция — ++it
423     Операция — ++count
426   Если (it == last)
428     Если (count == 0)
429       Возвращает false
430     Записывает в attr значение 0
431     Записывает в first значение it
432     Возвращает true
436 Операция — typedef typename traits::attribute_type<Attribute>::type attribute_type;
440 Объявляет — attribute_type val = Accumulate ? attr : attribute_type(0);
441 Объявляет — char_type ch = *it;
443 Если (!radix_check::is_valid(ch) || !extractor::call(ch, 0, val))
445   Если (count == 0)
446     Возвращает false
447   Вызывает traits::move_to(val, attr)
448   Записывает в first значение it
449   Возвращает true
452 Записывает в count значение 0
453 Операция — ++it
454 Цикл с условием — while (true)
456   Вызывает BOOST_PP_REPEAT( SPIRIT_NUMERICS_LOOP_UNROLL , SPIRIT_NUMERIC_INNER_LOOP, _)
461 Вызывает traits::move_to(val, attr)
462 Записывает в first значение it
463 Возвращает true
```

<a id="sym-1753511"></a>

## boost::spirit::x3::detail::extract_int::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 471 · function

```
bool boost::spirit::x3::detail::extract_int::parse(Iterator & first,Iterator const & last,unused_type)
```

AST · строки 471–478

```
476 Объявляет — T n = 0;
477 Возвращает parse_main(first, last, n)
```

<a id="sym-1753512"></a>

## boost::spirit::x3::detail::extract_int::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/detail/extract_int.hpp, строка 482 · function

```
bool boost::spirit::x3::detail::extract_int::parse(Iterator & first,Iterator const & last,Attribute & attr)
```

Возвращает результат parse_main с аргументами first, last, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–488

```
487 Возвращает parse_main(first, last, attr)
```

<a id="sym-1753513"></a>

## boost::spirit::x3::extract_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_int.hpp, строка 22 · function

```
bool boost::spirit::x3::extract_sign(Iterator & first,Iterator const & last)
```

AST · строки 22–35

```
24 Операция — (void)last
25 Вызывает BOOST_ASSERT(first != last)
28 Объявляет — bool neg = *first == '-';
29 Если (neg || (*first == '+'))
31   Операция — ++first
32   Возвращает neg
34 Возвращает false
```

<a id="sym-1753514"></a>

## boost::spirit::x3::extract_uint::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_int.hpp, строка 50 · function

```
bool boost::spirit::x3::extract_uint::call(Iterator & first,Iterator const & last,T & attr)
```

AST · строки 50–71

```
52 Если (first == last)
53   Возвращает false
55 Операция — typedef detail::extract_int< T , Radix , MinDigits , MaxDigits , detail::positive_accumulator<Radix> , Accumulate> extract_type;
64 Объявляет — Iterator save = first;
65 Если (!extract_type::parse(first, last, attr))
67   Записывает в first значение save
68   Возвращает false
70 Возвращает true
```

<a id="sym-1753515"></a>

## boost::spirit::x3::extract_uint::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_int.hpp, строка 74 · function

```
bool boost::spirit::x3::extract_uint::call(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 74–84

```
77 Объявляет — T attr;
78 Если (call(first, last, attr))
80   Вызывает traits::move_to(attr, attr_)
81   Возвращает true
83 Возвращает false
```

<a id="sym-1753516"></a>

## boost::spirit::x3::extract_int::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_int.hpp, строка 99 · function

```
bool boost::spirit::x3::extract_int::call(Iterator & first,Iterator const & last,T & attr)
```

AST · строки 99–125

```
101 Если (first == last)
102   Возвращает false
104 Операция — typedef detail::extract_int< T, Radix, MinDigits, MaxDigits> extract_pos_type;
108 Операция — typedef detail::extract_int< T, Radix, MinDigits, MaxDigits, detail::negative_accumulator<Radix> > extract_neg_type;
112 Объявляет — Iterator save = first;
113 Объявляет — bool hit = extract_sign(first, last);
114 Если (hit)
115   Записывает в hit значение extract_neg_type::parse(first, last, attr)
116 Иначе
117   Записывает в hit значение extract_pos_type::parse(first, last, attr)
119 Если (!hit)
121   Записывает в first значение save
122   Возвращает false
124 Возвращает true
```

<a id="sym-1753517"></a>

## boost::spirit::x3::extract_int::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_int.hpp, строка 128 · function

```
bool boost::spirit::x3::extract_int::call(Iterator & first,Iterator const & last,Attribute & attr_)
```

AST · строки 128–138

```
131 Объявляет — T attr;
132 Если (call(first, last, attr))
134   Вызывает traits::move_to(attr, attr_)
135   Возвращает true
137 Возвращает false
```

<a id="sym-1753518"></a>

## boost::spirit::x3::extension::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_real.hpp, строка 32 · function

```
bool boost::spirit::x3::extension::scale(int exp,T & n)
```

AST · строки 32–65

```
34 Объявляет — constexpr auto max_exp = std::numeric_limits<T>::max_exponent10;
35 Объявляет — constexpr auto min_exp = std::numeric_limits<T>::min_exponent10;
37 Если (exp >= 0)
41   Если (is_floating_point<T>() && exp > max_exp)
42     Возвращает false
43   Обновляет n операцией *= с pow10<T>(exp)
45 Иначе
47   Если (exp < min_exp)
49     Обновляет n операцией /= с pow10<T>(-min_exp)
53     Обновляет exp операцией += с -min_exp
54     Если (is_floating_point<T>() && exp < min_exp)
55       Возвращает false
57     Обновляет n операцией /= с pow10<T>(-exp)
59   Иначе
61     Обновляет n операцией /= с pow10<T>(-exp)
64 Возвращает true
```

<a id="sym-1753519"></a>

## boost::spirit::x3::extension::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_real.hpp, строка 68 · function

```
bool boost::spirit::x3::extension::scale(int,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–72

```
71 Возвращает true
```

<a id="sym-1753520"></a>

## boost::spirit::x3::extension::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_real.hpp, строка 76 · function

```
bool boost::spirit::x3::extension::scale(int exp,int frac,T & n)
```

Возвращает результат scale с аргументами exp - frac, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает scale(exp - frac, n)
```

<a id="sym-1753521"></a>

## boost::spirit::x3::extension::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_real.hpp, строка 82 · function

```
bool boost::spirit::x3::extension::scale(int,int,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–86

```
85 Возвращает true
```

<a id="sym-1753522"></a>

## boost::spirit::x3::extension::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_real.hpp, строка 89 · function

```
float boost::spirit::x3::extension::negate(bool neg,float n)
```

AST · строки 89–92

```
91 Возвращает neg ? (std::copysignf)(n, -1.f) : n
```

<a id="sym-1753523"></a>

## boost::spirit::x3::extension::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_real.hpp, строка 95 · function

```
double boost::spirit::x3::extension::negate(bool neg,double n)
```

AST · строки 95–98

```
97 Возвращает neg ? (std::copysign)(n, -1.) : n
```

<a id="sym-1753524"></a>

## boost::spirit::x3::extension::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_real.hpp, строка 101 · function

```
long double boost::spirit::x3::extension::negate(bool neg,long double n)
```

AST · строки 101–104

```
103 Возвращает neg ? (std::copysignl)(n, -1.) : n
```

<a id="sym-1753525"></a>

## boost::spirit::x3::extension::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_real.hpp, строка 108 · function

```
T boost::spirit::x3::extension::negate(bool neg,T const & n)
```

AST · строки 108–111

```
110 Возвращает neg ? -n : n
```

<a id="sym-1753526"></a>

## boost::spirit::x3::extension::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_real.hpp, строка 114 · function

```
unused_type boost::spirit::x3::extension::negate(bool,unused_type n)
```

AST · строки 114–118

```
117 Возвращает n
```

<a id="sym-1753527"></a>

## boost::spirit::x3::extract_real::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/extract_real.hpp, строка 128 · function

```
bool boost::spirit::x3::extract_real::parse(Iterator & first,Iterator const & last,Attribute & attr,RealPolicies const & p)
```

AST · строки 128–253

```
131 Если (first == last)
132   Возвращает false
133 Объявляет — Iterator save = first;
137 Объявляет — bool neg = p.parse_sign(first, last);
140 Объявляет — T n = 0;
141 Объявляет — bool got_a_number = p.parse_n(first, last, n);
145 Если (!got_a_number)
148   Если (p.parse_nan(first, last, n) || p.parse_inf(first, last, n))
152     Вызывает traits::move_to(extension::negate(neg, n), attr)
153     Возвращает true
158   Если (!p.allow_leading_dot)
160     Записывает в first значение save
161     Возвращает false
165 Объявляет — bool e_hit = false;
166 Объявляет — Iterator e_pos;
167 Объявляет — int frac_digits = 0;
170 Если (p.parse_dot(first, last))
175   Объявляет — Iterator savef = first;
176   Если (p.parse_frac_n(first, last, n))
180     Если (!is_same<T, unused_type>::value)
181       Записывает в frac_digits значение static_cast<int>(std::distance(savef, first))
183     Вызывает BOOST_ASSERT(frac_digits >= 0)
185   Иначе
185     Если (!got_a_number || !p.allow_trailing_dot)
190       Записывает в first значение save
191       Возвращает false
195   Записывает в e_pos значение first
196   Записывает в e_hit значение p.parse_exp(first, last)
198 Иначе
201   Если (!got_a_number)
203     Записывает в first значение save
204     Возвращает false
209   Записывает в e_pos значение first
210   Записывает в e_hit значение p.parse_exp(first, last)
211   Если (p.expect_dot && !e_hit)
213     Записывает в first значение save
214     Возвращает false
218 Если (e_hit)
222   Объявляет — int exp = 0;
223   Если (p.parse_exp_n(first, last, exp))
227     Если (!extension::scale(exp, frac_digits, n))
228       Возвращает false
230   Иначе
234     Записывает в first значение e_pos
237     Если (!extension::scale(-frac_digits, n))
238       Возвращает false
241 Иначе
241   Если (frac_digits)
244     Если (!extension::scale(-frac_digits, n))
245       Возвращает false
249 Вызывает traits::move_to(extension::negate(neg, n), attr)
252 Возвращает true
```

<a id="sym-1753528"></a>

## boost::spirit::x3::traits::detail::pow10_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/pow10.hpp, строка 30 · function

```
T boost::spirit::x3::traits::detail::pow10_helper::call(unsigned dim)
```

AST · строки 30–34

```
32 Объявляет — using namespace std;
33 Возвращает pow(T(10), T(dim))
```

<a id="sym-1753529"></a>

## boost::spirit::x3::traits::detail::pow10_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/pow10.hpp, строка 40 · function

```
unused_type boost::spirit::x3::traits::detail::pow10_helper::call(unused_type)
```

AST · строки 40–43

```
42 Возвращает unused
```

<a id="sym-1753530"></a>

## boost::spirit::x3::traits::detail::pow10_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/pow10.hpp, строка 50 · function

```
double boost::spirit::x3::traits::detail::pow10_helper::call(unsigned dim)
```

AST · строки 50–88

```
52 Объявляет — static double const exponents[] = { 1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22, 1e23, 1e24, 1e25, 1e26, 1e27, 1e28, 1e29, 1e30, 1e31, 1e32, 1e33, 1e34, 1e35, 1e36, 1e37, 1e38, 1e39, 1e40, 1e41, 1e42, 1e43, 1e44, 1e45, 1e46, 1e47, 1e48, 1e49, 1e50, 1e51, 1e52, 1e53, 1e54, 1e55, 1e56, 1e57, 1e58, 1e59, 1e60, 1e61, 1e62, 1e63, 1e64, 1e65, 1e66, 1e67, 1e68, 1e69, 1e70, 1e71, 1e72, 1e73, 1e74, 1e75, 1e76, 1e77, 1e78, 1e79, 1e80, 1e81, 1e82, 1e83, 1e84, 1e85, 1e86, 1e87, 1e88, 1e89, 1e90, 1e91, 1e92, 1e93, 1e94, 1e95, 1e96, 1e97, 1e98, 1e99, 1e100, 1e101, 1e102, 1e103, 1e104, 1e105, 1e106, 1e107, 1e108, 1e109, 1e110, 1e111, 1e112, 1e113, 1e114, 1e115, 1e116, 1e117, 1e118, 1e119, 1e120, 1e121, 1e122, 1e123, 1e124, 1e125, 1e126, 1e127, 1e128, 1e129, 1e130, 1e131, 1e132, 1e133, 1e134, 1e135, 1e136, 1e137, 1e138, 1e139, 1e140, 1e141, 1e142, 1e143, 1e144, 1e145, 1e146, 1e147, 1e148, 1e149, 1e150, 1e151, 1e152, 1e153, 1e154, 1e155, 1e156, 1e157, 1e158, 1e159, 1e160, 1e161, 1e162, 1e163, 1e164, 1e165, 1e166, 1e167, 1e168, 1e169, 1e170, 1e171, 1e172, 1e173, 1e174, 1e175, 1e176, 1e177, 1e178, 1e179, 1e180, 1e181, 1e182, 1e183, 1e184, 1e185, 1e186, 1e187, 1e188, 1e189, 1e190, 1e191, 1e192, 1e193, 1e194, 1e195, 1e196, 1e197, 1e198, 1e199, 1e200, 1e201, 1e202, 1e203, 1e204, 1e205, 1e206, 1e207, 1e208, 1e209, 1e210, 1e211, 1e212, 1e213, 1e214, 1e215, 1e216, 1e217, 1e218, 1e219, 1e220, 1e221, 1e222, 1e223, 1e224, 1e225, 1e226, 1e227, 1e228, 1e229, 1e230, 1e231, 1e232, 1e233, 1e234, 1e235, 1e236, 1e237, 1e238, 1e239, 1e240, 1e241, 1e242, 1e243, 1e244, 1e245, 1e246, 1e247, 1e248, 1e249, 1e250, 1e251, 1e252, 1e253, 1e254, 1e255, 1e256, 1e257, 1e258, 1e259, 1e260, 1e261, 1e262, 1e263, 1e264, 1e265, 1e266, 1e267, 1e268, 1e269, 1e270, 1e271, 1e272, 1e273, 1e274, 1e275, 1e276, 1e277, 1e278, 1e279, 1e280, 1e281, 1e282, 1e283, 1e284, 1e285, 1e286, 1e287, 1e288, 1e289, 1e290, 1e291, 1e292, 1e293, 1e294, 1e295, 1e296, 1e297, 1e298, 1e299, 1e300, 1e301, 1e302, 1e303, 1e304, 1e305, 1e306, 1e307, 1e308, };
86 Вызывает BOOST_ASSERT(dim < sizeof(exponents)/sizeof(double))
87 Возвращает exponents[dim]
```

<a id="sym-1753531"></a>

## boost::spirit::x3::traits::detail::pow10_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/pow10.hpp, строка 94 · function

```
float boost::spirit::x3::traits::detail::pow10_helper::call(unsigned dim)
```

AST · строки 94–97

```
96 Возвращает pow10_helper<double>::call(dim)
```

<a id="sym-1753532"></a>

## boost::spirit::x3::traits::pow10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/numeric_utils/pow10.hpp, строка 103 · function

```
T boost::spirit::x3::traits::pow10(unsigned dim)
```

AST · строки 103–106

```
105 Возвращает detail::pow10_helper<T>::call(dim)
```

<a id="sym-1753533"></a>

## boost::spirit::x3::subcontext::subcontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/subcontext.hpp, строка 24 · function

```
boost::spirit::x3::subcontext::subcontext(Context const &)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-1753534"></a>

## boost::spirit::x3::subcontext::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/subcontext.hpp, строка 29 · function

```
unused_type boost::spirit::x3::subcontext::get(ID_) const
```

AST · строки 29–32

```
31 Возвращает unused
```

<a id="sym-1753535"></a>

## boost::spirit::x3::subcontext::subcontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/subcontext.hpp, строка 44 · function

```
boost::spirit::x3::subcontext::subcontext(Context const & context)
```

AST · строки 44–46

```
45 Инициализирует — : context_type(x3::get<typename T::first_type>(context))
46 Пустое тело функции.
```

<a id="sym-1753536"></a>

## boost::spirit::x3::subcontext::subcontext

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/subcontext.hpp, строка 66 · function

```
boost::spirit::x3::subcontext::subcontext(Context const & context)
```

AST · строки 66–71

```
67 Инициализирует — : base_type(context) , context_type( x3::get<typename T::first_type>(context) , *static_cast<base_type*>(this))
71 Пустое тело функции.
```

<a id="sym-1753537"></a>

## boost::spirit::x3::traits::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 114 · prototype

```
bool boost::spirit::x3::traits::push_back(Container & c,T && val)
```

[Разбор связанной реализации](symbols-1754.md#sym-1753539)

<a id="sym-1753538"></a>

## boost::spirit::x3::traits::push_back_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 120 · function

```
bool boost::spirit::x3::traits::push_back_container::call(Container & c,T && val)
```

AST · строки 120–124

```
122 Вызывает c.insert(c.end(), static_cast<T&&>(val))
123 Возвращает true
```

<a id="sym-1753539"></a>

## boost::spirit::x3::traits::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 128 · function

```
bool boost::spirit::x3::traits::push_back(Container & c,T && val)
```

AST · строки 128–131

```
130 Возвращает push_back_container<Container>::call(c, static_cast<T&&>(val))
```

<a id="sym-1753540"></a>

## boost::spirit::x3::traits::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 134 · function

```
bool boost::spirit::x3::traits::push_back(Container &,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–137

```
136 Возвращает true
```

<a id="sym-1753541"></a>

## boost::spirit::x3::traits::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 140 · function

```
bool boost::spirit::x3::traits::push_back(unused_type,T &&)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 140–143

```
142 Возвращает true
```

<a id="sym-1753542"></a>

## boost::spirit::x3::traits::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 145 · function

```
bool boost::spirit::x3::traits::push_back(unused_type,unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 145–148

```
147 Возвращает true
```

<a id="sym-1753543"></a>

## boost::spirit::x3::traits::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 152 · prototype

```
bool boost::spirit::x3::traits::append(Container & c,Iterator first,Iterator last)
```

[Разбор связанной реализации](symbols-1754.md#sym-1753547)

<a id="sym-1753544"></a>

## boost::spirit::x3::traits::append_container::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 159 · function

```
void boost::spirit::x3::traits::append_container::insert(Container & c,Iterator first,Iterator last,mpl::false_)
```

AST · строки 159–162

```
161 Вызывает c.insert(c.end(), first, last)
```

<a id="sym-1753545"></a>

## boost::spirit::x3::traits::append_container::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 165 · function

```
void boost::spirit::x3::traits::append_container::insert(Container & c,Iterator first,Iterator last,mpl::true_)
```

Передаёт управление c.insert с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает c.insert(first, last)
```

<a id="sym-1753546"></a>

## boost::spirit::x3::traits::append_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 172 · function

```
bool boost::spirit::x3::traits::append_container::call(Container & c,Iterator first,Iterator last)
```

AST · строки 172–176

```
174 Вызывает insert(c, first, last, is_associative<Container>{})
175 Возвращает true
```

<a id="sym-1753547"></a>

## boost::spirit::x3::traits::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 180 · function

```
bool boost::spirit::x3::traits::append(Container & c,Iterator first,Iterator last)
```

AST · строки 180–183

```
182 Возвращает append_container<Container>::call(c, first, last)
```

<a id="sym-1753548"></a>

## boost::spirit::x3::traits::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 186 · function

```
bool boost::spirit::x3::traits::append(unused_type,Iterator,Iterator)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 186–189

```
188 Возвращает true
```

<a id="sym-1753549"></a>

## boost::spirit::x3::traits::is_empty_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 195 · function

```
bool boost::spirit::x3::traits::is_empty_container::call(Container const & c)
```

Возвращает результат c.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает c.empty()
```

<a id="sym-1753550"></a>

## boost::spirit::x3::traits::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 202 · function

```
bool boost::spirit::x3::traits::is_empty(Container const & c)
```

AST · строки 202–205

```
204 Возвращает is_empty_container<Container>::call(c)
```

<a id="sym-1753551"></a>

## boost::spirit::x3::traits::is_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 207 · function

```
bool boost::spirit::x3::traits::is_empty(unused_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 207–210

```
209 Возвращает true
```

<a id="sym-1753552"></a>

## boost::spirit::x3::traits::begin_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 216 · function

```
container_iterator<Container>::type boost::spirit::x3::traits::begin_container::call(Container & c)
```

Возвращает результат c.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает c.begin()
```

<a id="sym-1753553"></a>

## boost::spirit::x3::traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 224 · function

```
container_iterator<Container>::type boost::spirit::x3::traits::begin(Container & c)
```

AST · строки 224–227

```
226 Возвращает begin_container<Container>::call(c)
```

<a id="sym-1753554"></a>

## boost::spirit::x3::traits::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 230 · function

```
unused_type const * boost::spirit::x3::traits::begin(unused_type)
```

Применяет унарный оператор & к unused и возвращает результат.

AST · строки 230–233

```
232 Возвращает &unused
```

<a id="sym-1753555"></a>

## boost::spirit::x3::traits::end_container::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 239 · function

```
container_iterator<Container>::type boost::spirit::x3::traits::end_container::call(Container & c)
```

Возвращает результат c.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает c.end()
```

<a id="sym-1753556"></a>

## boost::spirit::x3::traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 247 · function

```
container_iterator<Container>::type boost::spirit::x3::traits::end(Container & c)
```

AST · строки 247–250

```
249 Возвращает end_container<Container>::call(c)
```

<a id="sym-1753557"></a>

## boost::spirit::x3::traits::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 253 · function

```
unused_type const * boost::spirit::x3::traits::end(unused_type)
```

Применяет унарный оператор & к unused и возвращает результат.

AST · строки 253–256

```
255 Возвращает &unused
```

<a id="sym-1753558"></a>

## boost::spirit::x3::traits::deref_iterator::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 264 · function

```
type boost::spirit::x3::traits::deref_iterator::call(Iterator & it)
```

AST · строки 264–267

```
266 Возвращает *it
```

<a id="sym-1753559"></a>

## boost::spirit::x3::traits::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 272 · function

```
deref_iterator<Iterator>::type boost::spirit::x3::traits::deref(Iterator & it)
```

AST · строки 272–275

```
274 Возвращает deref_iterator<Iterator>::call(it)
```

<a id="sym-1753560"></a>

## boost::spirit::x3::traits::deref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 278 · function

```
unused_type boost::spirit::x3::traits::deref(unused_type const *)
```

AST · строки 278–281

```
280 Возвращает unused
```

<a id="sym-1753561"></a>

## boost::spirit::x3::traits::next_iterator::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 287 · function

```
void boost::spirit::x3::traits::next_iterator::call(Iterator & it)
```

AST · строки 287–290

```
289 Операция — ++it
```

<a id="sym-1753562"></a>

## boost::spirit::x3::traits::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 294 · function

```
void boost::spirit::x3::traits::next(Iterator & it)
```

AST · строки 294–297

```
296 Вызывает next_iterator<Iterator>::call(it)
```

<a id="sym-1753563"></a>

## boost::spirit::x3::traits::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 299 · function

```
void boost::spirit::x3::traits::next(unused_type const *)
```

AST · строки 299–302

```
300 Пустое тело функции.
```

<a id="sym-1753564"></a>

## boost::spirit::x3::traits::compare_iterators::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 308 · function

```
bool boost::spirit::x3::traits::compare_iterators::call(Iterator const & it1,Iterator const & it2)
```

Результат определяет оператор == для левого операнда it1 и правого операнда it2.

AST · строки 308–311

```
310 Возвращает it1 == it2
```

<a id="sym-1753565"></a>

## boost::spirit::x3::traits::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 315 · function

```
bool boost::spirit::x3::traits::compare(Iterator & it1,Iterator & it2)
```

AST · строки 315–318

```
317 Возвращает compare_iterators<Iterator>::call(it1, it2)
```

<a id="sym-1753566"></a>

## boost::spirit::x3::traits::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/container_traits.hpp, строка 320 · function

```
bool boost::spirit::x3::traits::compare(unused_type const *,unused_type const *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 320–323

```
322 Возвращает false
```

<a id="sym-1753567"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 26 · prototype

```
void boost::spirit::x3::traits::move_to(Source && src,Dest & dest)
```

[Разбор связанной реализации](symbols-1754.md#sym-1753593)

<a id="sym-1753568"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 29 · prototype

```
void boost::spirit::x3::traits::move_to(T & src,T & dest)
```

[Разбор связанной реализации](symbols-1754.md#sym-1753594)

<a id="sym-1753569"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 32 · prototype

```
void boost::spirit::x3::traits::move_to(T const & src,T & dest)
```

[Разбор связанной реализации](symbols-1754.md#sym-1753595)

<a id="sym-1753570"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 35 · prototype

```
void boost::spirit::x3::traits::move_to(T && src,T & dest)
```

[Разбор связанной реализации](symbols-1754.md#sym-1753596)

<a id="sym-1753571"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 38 · prototype

```
void boost::spirit::x3::traits::move_to(Iterator first,Iterator last,Dest & dest)
```

[Разбор связанной реализации](symbols-1754.md#sym-1753597)

<a id="sym-1753572"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 41 · function

```
void boost::spirit::x3::traits::move_to(unused_type,Dest &)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1753573"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 44 · function

```
void boost::spirit::x3::traits::move_to(Source &,unused_type)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1753574"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 46 · function

```
void boost::spirit::x3::traits::move_to(unused_type,unused_type)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1753575"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 50 · function

```
void boost::spirit::x3::traits::move_to(Iterator,Iterator,unused_type)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1753576"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 56 · function

```
void boost::spirit::x3::traits::detail::move_to(Source &,Dest &,unused_attribute)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1753577"></a>

## boost::spirit::x3::traits::detail::move_to_plain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 60 · function

```
void boost::spirit::x3::traits::detail::move_to_plain(Source & src,Dest & dest,mpl::false_)
```

AST · строки 60–63

```
62 Записывает в dest значение std::move(src)
```

<a id="sym-1753578"></a>

## boost::spirit::x3::traits::detail::move_to_plain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 67 · function

```
void boost::spirit::x3::traits::detail::move_to_plain(Source & src,Dest & dest,mpl::true_)
```

AST · строки 67–70

```
69 Записывает в dest значение std::move(fusion::front(src))
```

<a id="sym-1753579"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 74 · function

```
void boost::spirit::x3::traits::detail::move_to(Source & src,Dest & dest,plain_attribute)
```

AST · строки 74–82

```
76 Объявляет — typename mpl::and_< fusion::traits::is_sequence<Source>, is_size_one_sequence<Source> > is_single_element_sequence;
81 Вызывает move_to_plain(src, dest, is_single_element_sequence)
```

<a id="sym-1753580"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 86 · function

```
enable_if<is_container<Source>>::type boost::spirit::x3::traits::detail::move_to(Source & src,Dest & dest,container_attribute)
```

AST · строки 86–89

```
88 Вызывает traits::move_to(src.begin(), src.end(), dest)
```

<a id="sym-1753581"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 97 · function

```
enable_if<mpl::and_<is_same_size_sequence<Dest,Source>,mpl::not_<is_size_one_sequence<Dest>>>>::type boost::spirit::x3::traits::detail::move_to(Source & src,Dest & dest,tuple_attribute)
```

AST · строки 97–100

```
99 Вызывает fusion::move(std::move(src), dest)
```

<a id="sym-1753582"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 106 · function

```
enable_if<is_size_one_sequence<Dest>>::type boost::spirit::x3::traits::detail::move_to(Source & src,Dest & dest,tuple_attribute)
```

AST · строки 106–109

```
108 Вызывает traits::move_to(src, fusion::front(dest))
```

<a id="sym-1753583"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 113 · function

```
void boost::spirit::x3::traits::detail::move_to(Source & src,Dest & dest,variant_attribute,mpl::false_)
```

AST · строки 113–116

```
115 Записывает в dest значение std::move(src)
```

<a id="sym-1753584"></a>

## boost::spirit::x3::traits::detail::move_to_variant_from_single_element_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 120 · function

```
void boost::spirit::x3::traits::detail::move_to_variant_from_single_element_sequence(Source & src,Dest & dest,mpl::false_)
```

AST · строки 120–130

```
126 Операция — static_assert(variant_has_substitute<Dest, typename fusion::result_of::front<Source>::type>::value, "Error! The destination variant (Dest) cannot hold the source type (Source)");
129 Записывает в dest значение std::move(fusion::front(src))
```

<a id="sym-1753585"></a>

## boost::spirit::x3::traits::detail::move_to_variant_from_single_element_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 134 · function

```
void boost::spirit::x3::traits::detail::move_to_variant_from_single_element_sequence(Source & src,Dest & dest,mpl::true_)
```

AST · строки 134–139

```
138 Записывает в dest значение std::move(src)
```

<a id="sym-1753586"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 143 · function

```
void boost::spirit::x3::traits::detail::move_to(Source & src,Dest & dest,variant_attribute,mpl::true_)
```

AST · строки 143–146

```
145 Вызывает move_to_variant_from_single_element_sequence(src, dest, variant_has_substitute<Dest, Source>())
```

<a id="sym-1753587"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 150 · function

```
void boost::spirit::x3::traits::detail::move_to(Source & src,Dest & dest,variant_attribute tag)
```

AST · строки 150–153

```
152 Вызывает move_to(src, dest, tag, is_size_one_sequence<Source>())
```

<a id="sym-1753588"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 157 · function

```
void boost::spirit::x3::traits::detail::move_to(Source & src,Dest & dest,optional_attribute)
```

AST · строки 157–160

```
159 Записывает в dest значение std::move(src)
```

<a id="sym-1753589"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 164 · function

```
void boost::spirit::x3::traits::detail::move_to(Iterator,Iterator,unused_type,unused_attribute)
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-1753590"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 168 · function

```
void boost::spirit::x3::traits::detail::move_to(Iterator first,Iterator last,Dest & dest,container_attribute)
```

AST · строки 168–174

```
170 Если (is_empty(dest))
171   Записывает в dest значение Dest(first, last)
172 Иначе
173   Вызывает append(dest, first, last)
```

<a id="sym-1753591"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 180 · function

```
enable_if<is_size_one_sequence<Dest>>::type boost::spirit::x3::traits::detail::move_to(Iterator first,Iterator last,Dest & dest,tuple_attribute)
```

AST · строки 180–183

```
182 Вызывает traits::move_to(first, last, fusion::front(dest))
```

<a id="sym-1753592"></a>

## boost::spirit::x3::traits::detail::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 187 · function

```
void boost::spirit::x3::traits::detail::move_to(Iterator first,Iterator last,boost::iterator_range<Iterator> & rng,range_attribute)
```

AST · строки 187–190

```
189 Записывает в rng значение {first, last}
```

<a id="sym-1753593"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 194 · function

```
void boost::spirit::x3::traits::move_to(Source && src,Dest & dest)
```

AST с фрагментами · строки 194–197

```
196 Фрагмент с неоднозначным синтаксисом — detail::move_to(src, dest, typename attribute_category<Dest>::type())
196 Операция — ;
```

<a id="sym-1753594"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 200 · function

```
void boost::spirit::x3::traits::move_to(T & src,T & dest)
```

AST · строки 200–204

```
202 Вызывает BOOST_ASSERT(boost::addressof(src) != boost::addressof(dest))
203 Записывает в dest значение std::move(src)
```

<a id="sym-1753595"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 207 · function

```
void boost::spirit::x3::traits::move_to(T const & src,T & dest)
```

AST · строки 207–211

```
209 Вызывает BOOST_ASSERT(boost::addressof(src) != boost::addressof(dest))
210 Записывает в dest значение src
```

<a id="sym-1753596"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 214 · function

```
void boost::spirit::x3::traits::move_to(T && src,T & dest)
```

AST · строки 214–218

```
216 Вызывает BOOST_ASSERT(boost::addressof(src) != boost::addressof(dest))
217 Записывает в dest значение std::move(src)
```

<a id="sym-1753597"></a>

## boost::spirit::x3::traits::move_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/move_to.hpp, строка 221 · function

```
void boost::spirit::x3::traits::move_to(Iterator first,Iterator last,Dest & dest)
```

AST с фрагментами · строки 221–225

```
224 Фрагмент с неоднозначным синтаксисом — detail::move_to(first, last, dest, typename attribute_category<Dest>::type())
224 Операция — ;
```

<a id="sym-1753598"></a>

## boost::spirit::x3::traits::print_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 24 · prototype

```
void boost::spirit::x3::traits::print_attribute(Out & out,T const & val)
```

[Разбор связанной реализации](symbols-1754.md#sym-1753613)

<a id="sym-1753599"></a>

## boost::spirit::x3::traits::print_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 27 · function

```
void boost::spirit::x3::traits::print_attribute(Out &,unused_type)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1753600"></a>

## boost::spirit::x3::traits::detail::print_fusion_sequence::print_fusion_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 35 · function

```
boost::spirit::x3::traits::detail::print_fusion_sequence::print_fusion_sequence(Out & out)
```

AST · строки 35–36

```
36 Инициализирует — : out(out), is_first(true)
36 Пустое тело функции.
```

<a id="sym-1753601"></a>

## boost::spirit::x3::traits::detail::print_fusion_sequence::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 41 · function

```
void boost::spirit::x3::traits::detail::print_fusion_sequence::operator ()(T const & val) const
```

AST · строки 41–48

```
43 Если (is_first)
44   Записывает в is_first значение false
45 Иначе
46   Операция — out << ", "
47 Вызывает x3::traits::print_attribute(out, val)
```

<a id="sym-1753602"></a>

## boost::spirit::x3::traits::detail::print_visitor::print_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 58 · function

```
boost::spirit::x3::traits::detail::print_visitor::print_visitor(Out & out)
```

AST · строки 58–58

```
58 Инициализирует — : out(out)
58 Пустое тело функции.
```

<a id="sym-1753603"></a>

## boost::spirit::x3::traits::detail::print_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 61 · function

```
void boost::spirit::x3::traits::detail::print_visitor::operator ()(T const & val) const
```

Передаёт управление x3::traits::print_attribute с аргументами out, val. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает x3::traits::print_attribute(out, val)
```

<a id="sym-1753604"></a>

## boost::spirit::x3::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 74 · function

```
void boost::spirit::x3::traits::print_attribute_debug::call(Out & out,unused_type,unused_attribute)
```

AST · строки 74–77

```
76 Операция — out << "unused"
```

<a id="sym-1753605"></a>

## boost::spirit::x3::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 81 · function

```
void boost::spirit::x3::traits::print_attribute_debug::call(Out & out,T_ const & val,plain_attribute)
```

AST · строки 81–84

```
83 Операция — out << val
```

<a id="sym-1753606"></a>

## boost::spirit::x3::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 87 · function

```
void boost::spirit::x3::traits::print_attribute_debug::call(Out & out,char_encoding::unicode::char_type val,plain_attribute)
```

AST · строки 87–100

```
89 Если (val >= 0 && val < 127)
91   Если (iscntrl(val))
92     Операция — out << "\\" << std::oct << int(val) << std::dec
93   Иначе
93     Если (isprint(val))
94       Операция — out << char(val)
95     Иначе
96       Операция — out << "\\x" << std::hex << int(val) << std::dec
98 Иначе
99   Операция — out << "\\x" << std::hex << int(val) << std::dec
```

<a id="sym-1753607"></a>

## boost::spirit::x3::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 102 · function

```
void boost::spirit::x3::traits::print_attribute_debug::call(Out & out,char val,plain_attribute tag)
```

AST · строки 102–105

```
104 Вызывает call(out, static_cast<char_encoding::unicode::char_type>(val), tag)
```

<a id="sym-1753608"></a>

## boost::spirit::x3::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 110 · function

```
void boost::spirit::x3::traits::print_attribute_debug::call(Out & out,T_ const & val,tuple_attribute)
```

AST · строки 110–115

```
112 Операция — out << '['
113 Вызывает fusion::for_each(val, detail::print_fusion_sequence<Out>(out))
114 Операция — out << ']'
```

<a id="sym-1753609"></a>

## boost::spirit::x3::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 119 · function

```
void boost::spirit::x3::traits::print_attribute_debug::call(Out & out,T_ const & val,container_attribute)
```

AST · строки 119–136

```
121 Операция — out << '['
122 Если (!traits::is_empty(val))
124   Объявляет — bool first = true;
125   Объявляет — typename container_iterator<T_ const>::type iend = traits::end(val);
126   Цикл — for (typename container_iterator<T_ const>::type i = traits::begin(val); !traits::compare(i, iend); traits::next(i))
129     Если (!first)
130       Операция — out << ", "
131     Записывает в first значение false
132     Вызывает x3::traits::print_attribute(out, traits::deref(i))
135 Операция — out << ']'
```

<a id="sym-1753610"></a>

## boost::spirit::x3::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 140 · function

```
void boost::spirit::x3::traits::print_attribute_debug::call(Out & out,T_ const & val,variant_attribute)
```

AST · строки 140–143

```
142 Вызывает apply_visitor(detail::print_visitor<Out>(out), val)
```

<a id="sym-1753611"></a>

## boost::spirit::x3::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 147 · function

```
void boost::spirit::x3::traits::print_attribute_debug::call(Out & out,T_ const & val,optional_attribute)
```

AST · строки 147–153

```
149 Если (val)
150   Вызывает x3::traits::print_attribute(out, *val)
151 Иначе
152   Операция — out << "[empty]"
```

<a id="sym-1753612"></a>

## boost::spirit::x3::traits::print_attribute_debug::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 156 · function

```
void boost::spirit::x3::traits::print_attribute_debug::call(Out & out,T const & val)
```

AST с фрагментами · строки 156–159

```
158 Фрагмент с неоднозначным синтаксисом — call(out, val, typename attribute_category<T>::type())
158 Операция — ;
```

<a id="sym-1753613"></a>

## boost::spirit::x3::traits::print_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_attribute.hpp, строка 164 · function

```
void boost::spirit::x3::traits::print_attribute(Out & out,T const & val)
```

AST · строки 164–167

```
166 Вызывает print_attribute_debug<Out, T>::call(out, val)
```

<a id="sym-1753614"></a>

## boost::spirit::x3::traits::detail::token_printer_debug_for_chars::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_token.hpp, строка 26 · function

```
void boost::spirit::x3::traits::detail::token_printer_debug_for_chars::print(Out & o,Char c)
```

AST · строки 26–52

```
28 Объявляет — using namespace std;
30 Выбор ветви — switch (c)
32   Ветка '\a'
32     Операция — o << "\\a"
32     Выходит из ближайшего цикла или switch — break;
33   Ветка '\b'
33     Операция — o << "\\b"
33     Выходит из ближайшего цикла или switch — break;
34   Ветка '\f'
34     Операция — o << "\\f"
34     Выходит из ближайшего цикла или switch — break;
35   Ветка '\n'
35     Операция — o << "\\n"
35     Выходит из ближайшего цикла или switch — break;
36   Ветка '\r'
36     Операция — o << "\\r"
36     Выходит из ближайшего цикла или switch — break;
37   Ветка '\t'
37     Операция — o << "\\t"
37     Выходит из ближайшего цикла или switch — break;
38   Ветка '\v'
38     Операция — o << "\\v"
38     Выходит из ближайшего цикла или switch — break;
39   Ветка default
40     Если (c >= 0 && c < 127)
42       Если (iscntrl(c))
43         Операция — o << "\\" << std::oct << int(c)
44       Иначе
44         Если (isprint(c))
45           Операция — o << char(c)
46         Иначе
47           Операция — o << "\\x" << std::hex << int(c)
49     Иначе
50       Операция — o << "\\x" << std::hex << int(c)
```

<a id="sym-1753615"></a>

## boost::spirit::x3::traits::detail::token_printer_debug::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_token.hpp, строка 59 · function

```
void boost::spirit::x3::traits::detail::token_printer_debug::print(Out & o,T const & val)
```

AST · строки 59–62

```
61 Операция — o << val
```

<a id="sym-1753616"></a>

## boost::spirit::x3::traits::print_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/print_token.hpp, строка 76 · function

```
void boost::spirit::x3::traits::print_token(Out & out,T const & val)
```

AST · строки 76–80

```
79 Вызывает token_printer_debug<T>::print(out, val)
```

<a id="sym-1753617"></a>

## boost::spirit::x3::traits::pseudo_attribute::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/pseudo_attribute.hpp, строка 27 · function

```
type && boost::spirit::x3::traits::pseudo_attribute::call(Iterator &,Iterator const &,attribute_type && attribute)
```

Границы Ctags · строки 27–30

```
29 Возвращает std::forward<type>(attribute)
```

<a id="sym-1753618"></a>

## boost::spirit::x3::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 27 · function

```
T const * boost::spirit::x3::traits::extract_c_string::call(T * str)
```

AST · строки 27–30

```
29 Возвращает (T const*)str
```

<a id="sym-1753619"></a>

## boost::spirit::x3::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 33 · function

```
T const * boost::spirit::x3::traits::extract_c_string::call(T const * str)
```

AST · строки 33–36

```
35 Возвращает str
```

<a id="sym-1753620"></a>

## boost::spirit::x3::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 43 · function

```
decltype(auto) boost::spirit::x3::traits::extract_c_string::call(T const str)
```

AST · строки 43–46

```
45 Возвращает extract_c_string<T>::call(str)
```

<a id="sym-1753621"></a>

## boost::spirit::x3::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 53 · function

```
decltype(auto) boost::spirit::x3::traits::extract_c_string::call(T & str)
```

AST · строки 53–56

```
55 Возвращает extract_c_string<T>::call(str)
```

<a id="sym-1753622"></a>

## boost::spirit::x3::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 63 · function

```
decltype(auto) boost::spirit::x3::traits::extract_c_string::call(T const & str)
```

AST · строки 63–66

```
65 Возвращает extract_c_string<T>::call(str)
```

<a id="sym-1753623"></a>

## boost::spirit::x3::traits::extract_c_string::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 74 · function

```
T const * boost::spirit::x3::traits::extract_c_string::call(string const & str)
```

Возвращает результат str.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает str.c_str()
```

<a id="sym-1753624"></a>

## boost::spirit::x3::traits::get_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 81 · function

```
decltype(auto) boost::spirit::x3::traits::get_c_string(T * str)
```

AST · строки 81–84

```
83 Возвращает extract_c_string<T*>::call(str)
```

<a id="sym-1753625"></a>

## boost::spirit::x3::traits::get_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 87 · function

```
decltype(auto) boost::spirit::x3::traits::get_c_string(T const * str)
```

AST · строки 87–90

```
89 Возвращает extract_c_string<T const*>::call(str)
```

<a id="sym-1753626"></a>

## boost::spirit::x3::traits::get_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 93 · function

```
decltype(auto) boost::spirit::x3::traits::get_c_string(String & str)
```

AST · строки 93–96

```
95 Возвращает extract_c_string<String>::call(str)
```

<a id="sym-1753627"></a>

## boost::spirit::x3::traits::get_c_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 99 · function

```
decltype(auto) boost::spirit::x3::traits::get_c_string(String const & str)
```

AST · строки 99–102

```
101 Возвращает extract_c_string<String>::call(str)
```

<a id="sym-1753628"></a>

## boost::spirit::x3::traits::get_string_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 111 · function

```
T const * boost::spirit::x3::traits::get_string_begin(T const * str)
```

AST · строки 111–111

```
111 Возвращает str
```

<a id="sym-1753629"></a>

## boost::spirit::x3::traits::get_string_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 114 · function

```
T * boost::spirit::x3::traits::get_string_begin(T * str)
```

AST · строки 114–114

```
114 Возвращает str
```

<a id="sym-1753630"></a>

## boost::spirit::x3::traits::get_string_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 117 · function

```
T const * boost::spirit::x3::traits::get_string_end(T const * str)
```

AST · строки 117–123

```
119 Объявляет — T const* last = str;
120 Цикл с условием — while (*last)
121   Операция — last++
122 Возвращает last
```

<a id="sym-1753631"></a>

## boost::spirit::x3::traits::get_string_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 126 · function

```
T * boost::spirit::x3::traits::get_string_end(T * str)
```

AST · строки 126–132

```
128 Объявляет — T* last = str;
129 Цикл с условием — while (*last)
130   Операция — last++
131 Возвращает last
```

<a id="sym-1753632"></a>

## boost::spirit::x3::traits::get_string_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 136 · function

```
Str::const_iterator boost::spirit::x3::traits::get_string_begin(Str const & str)
```

Возвращает результат str.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–137

```
137 Возвращает str.begin()
```

<a id="sym-1753633"></a>

## boost::spirit::x3::traits::get_string_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 141 · function

```
Str::iterator boost::spirit::x3::traits::get_string_begin(Str & str)
```

Возвращает результат str.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–142

```
142 Возвращает str.begin()
```

<a id="sym-1753634"></a>

## boost::spirit::x3::traits::get_string_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 145 · function

```
Str::const_iterator boost::spirit::x3::traits::get_string_end(Str const & str)
```

Возвращает результат str.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–146

```
146 Возвращает str.end()
```

<a id="sym-1753635"></a>

## boost::spirit::x3::traits::get_string_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/traits/string_traits.hpp, строка 150 · function

```
Str::iterator boost::spirit::x3::traits::get_string_end(Str & str)
```

Возвращает результат str.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–151

```
151 Возвращает str.end()
```

<a id="sym-1753636"></a>

## boost::spirit::x3::unused_type::unused_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/unused.hpp, строка 18 · prototype

```
boost::spirit::x3::unused_type::unused_type()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1753637"></a>

## boost::spirit::x3::unused_type::unused_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/unused.hpp, строка 21 · function

```
boost::spirit::x3::unused_type::unused_type(T const &)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1753638"></a>

## boost::spirit::x3::unused_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/unused.hpp, строка 27 · function

```
unused_type const & boost::spirit::x3::unused_type::operator =(T const &) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 27–30

```
29 Возвращает *this
```

<a id="sym-1753639"></a>

## boost::spirit::x3::unused_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/unused.hpp, строка 34 · function

```
unused_type & boost::spirit::x3::unused_type::operator =(T const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 34–37

```
36 Возвращает *this
```

<a id="sym-1753640"></a>

## boost::spirit::x3::unused_type::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/unused.hpp, строка 42 · function

```
unused_type boost::spirit::x3::unused_type::get(ID) const
```

AST · строки 42–45

```
44 Возвращает {}
```

<a id="sym-1753641"></a>

## boost::spirit::x3::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/unused.hpp, строка 47 · function

```
std::ostream & boost::spirit::x3::operator <<(std::ostream & out,unused_type const &)
```

Границы Ctags · строки 47–50

```
49 Возвращает out
```

<a id="sym-1753642"></a>

## boost::spirit::x3::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/unused.hpp, строка 52 · function

```
std::istream & boost::spirit::x3::operator >>(std::istream & in,unused_type &)
```

Границы Ctags · строки 52–55

```
54 Возвращает in
```

<a id="sym-1753643"></a>

## boost::spirit::x3::annotate_on_success::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/annotate_on_success.hpp, строка 33 · function

```
void boost::spirit::x3::annotate_on_success::on_success(Iterator const & first,Iterator const & last,variant<Types...> & ast,Context const & context)
```

AST · строки 33–40

```
36 Вызывает ast.apply_visitor(x3::make_lambda_visitor<void>([&](auto& node) { this->on_success(first, last, node, context); }))
```

<a id="sym-1753644"></a>

## boost::spirit::x3::annotate_on_success::on_success::__anon986ad8b90102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/annotate_on_success.hpp, строка 37 · function

```
boost::spirit::x3::annotate_on_success::on_success::__anon986ad8b90102(auto& node)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — [&]
38 Вызывает this->on_success(first, last, node, context)
```

<a id="sym-1753645"></a>

## boost::spirit::x3::annotate_on_success::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/annotate_on_success.hpp, строка 43 · function

```
void boost::spirit::x3::annotate_on_success::on_success(Iterator const & first,Iterator const & last,forward_ast<T> & ast,Context const & context)
```

AST · строки 43–47

```
46 Вызывает this->on_success(first, last, ast.get(), context)
```

<a id="sym-1753646"></a>

## boost::spirit::x3::annotate_on_success::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/annotate_on_success.hpp, строка 50 · function

```
disable_if<traits::is_variant<T>>::type boost::spirit::x3::annotate_on_success::on_success(Iterator const & first,Iterator const & last,T & ast,Context const & context)
```

AST · строки 50–55

```
53 Объявляет — auto& error_handler = x3::get<error_handler_tag>(context).get();
54 Вызывает error_handler.tag(ast, first, last)
```

<a id="sym-1753647"></a>

## boost::spirit::x3::error_handler::error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 28 · function

```
boost::spirit::x3::error_handler::error_handler(Iterator first,Iterator last,std::ostream & err_out,std::string file="",int tabs=4)
```

AST · строки 28–34

```
31 Инициализирует — : err_out(err_out) , file(file) , tabs(tabs) , pos_cache(first, last)
34 Пустое тело функции.
```

<a id="sym-1753648"></a>

## boost::spirit::x3::error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 38 · prototype

```
void boost::spirit::x3::error_handler::operator ()(Iterator err_pos,std::string const & error_message) const
```

[Разбор связанной реализации](symbols-1754.md#sym-1753664)

<a id="sym-1753649"></a>

## boost::spirit::x3::error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 39 · prototype

```
void boost::spirit::x3::error_handler::operator ()(Iterator err_first,Iterator err_last,std::string const & error_message) const
```

[Разбор связанной реализации](symbols-1754.md#sym-1753665)

<a id="sym-1753650"></a>

## boost::spirit::x3::error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 40 · function

```
void boost::spirit::x3::error_handler::operator ()(position_tagged pos,std::string const & message) const
```

AST · строки 40–44

```
42 Объявляет — auto where = pos_cache.position_of(pos);
43 Вызывает (*this)(where.begin(), where.end(), message)
```

<a id="sym-1753651"></a>

## boost::spirit::x3::error_handler::tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 47 · function

```
void boost::spirit::x3::error_handler::tag(AST & ast,Iterator first,Iterator last)
```

Возвращает результат pos_cache.annotate с аргументами ast, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает pos_cache.annotate(ast, first, last)
```

<a id="sym-1753652"></a>

## boost::spirit::x3::error_handler::position_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 52 · function

```
boost::iterator_range<Iterator> boost::spirit::x3::error_handler::position_of(position_tagged pos) const
```

Возвращает результат pos_cache.position_of с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает pos_cache.position_of(pos)
```

<a id="sym-1753653"></a>

## boost::spirit::x3::error_handler::get_position_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 57 · function

```
position_cache<std::vector<Iterator>> const & boost::spirit::x3::error_handler::get_position_cache() const
```

Границы Ctags · строки 57–60

```
59 Возвращает pos_cache
```

<a id="sym-1753654"></a>

## boost::spirit::x3::error_handler::print_file_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 64 · prototype

```
void boost::spirit::x3::error_handler::print_file_line(std::size_t line) const
```

[Разбор связанной реализации](symbols-1754.md#sym-1753659)

<a id="sym-1753655"></a>

## boost::spirit::x3::error_handler::print_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 65 · prototype

```
void boost::spirit::x3::error_handler::print_line(Iterator line_start,Iterator last) const
```

[Разбор связанной реализации](symbols-1754.md#sym-1753660)

<a id="sym-1753656"></a>

## boost::spirit::x3::error_handler::print_indicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 66 · prototype

```
void boost::spirit::x3::error_handler::print_indicator(Iterator & line_start,Iterator last,char ind) const
```

[Разбор связанной реализации](symbols-1754.md#sym-1753661)

<a id="sym-1753657"></a>

## boost::spirit::x3::error_handler::get_line_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 67 · prototype

```
Iterator boost::spirit::x3::error_handler::get_line_start(Iterator first,Iterator pos) const
```

[Разбор связанной реализации](symbols-1754.md#sym-1753662)

<a id="sym-1753658"></a>

## boost::spirit::x3::error_handler::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 68 · prototype

```
std::size_t boost::spirit::x3::error_handler::position(Iterator i) const
```

[Разбор связанной реализации](symbols-1754.md#sym-1753663)

<a id="sym-1753659"></a>

## boost::spirit::x3::error_handler::print_file_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 77 · function

```
void boost::spirit::x3::error_handler::print_file_line(std::size_t line) const
```

AST · строки 77–89

```
79 Если (file != "")
81   Операция — err_out << "In file " << file << ", "
83 Иначе
85   Операция — err_out << "In "
88 Операция — err_out << "line " << line << ':' << std::endl
```

<a id="sym-1753660"></a>

## boost::spirit::x3::error_handler::print_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 92 · function

```
void boost::spirit::x3::error_handler::print_line(Iterator start,Iterator last) const
```

AST · строки 92–106

```
94 Объявляет — auto end = start;
95 Цикл с условием — while (end != last)
97   Объявляет — auto c = *end;
98   Если (c == '\r' || c == '\n')
99     Выходит из ближайшего цикла или switch — break;
100   Иначе
101     Операция — ++end
103 Операция — typedef typename std::iterator_traits<Iterator>::value_type char_type;
104 Объявляет — std::basic_string<char_type> line{start, end};
105 Операция — err_out << x3::to_utf8(line) << std::endl
```

<a id="sym-1753661"></a>

## boost::spirit::x3::error_handler::print_indicator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 109 · function

```
void boost::spirit::x3::error_handler::print_indicator(Iterator & start,Iterator last,char ind) const
```

AST · строки 109–122

```
111 Цикл — for (; start != last; ++start)
113   Объявляет — auto c = *start;
114   Если (c == '\r' || c == '\n')
115     Выходит из ближайшего цикла или switch — break;
116   Иначе
116     Если (c == '\t')
117       Цикл — for (int i = 0; i < tabs; ++i)
118         Операция — err_out << ind
119     Иначе
120       Операция — err_out << ind
```

<a id="sym-1753662"></a>

## boost::spirit::x3::error_handler::get_line_start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 125 · function

```
Iterator boost::spirit::x3::error_handler::get_line_start(Iterator first,Iterator pos) const
```

AST · строки 125–134

```
127 Объявляет — Iterator latest = first;
128 Цикл — for (Iterator i = first; i != pos;)
129   Если (*i == '\r' || *i == '\n')
130     Записывает в latest значение ++i
131   Иначе
132     Операция — ++i
133 Возвращает latest
```

<a id="sym-1753663"></a>

## boost::spirit::x3::error_handler::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 137 · function

```
std::size_t boost::spirit::x3::error_handler::position(Iterator i) const
```

AST · строки 137–158

```
139 Объявляет — std::size_t line { 1 };
140 Объявляет — typename std::iterator_traits<Iterator>::value_type prev { 0 };
142 Цикл — for (Iterator pos = pos_cache.first(); pos != i; ++pos)
143   Объявляет — auto c = *pos;
144   Выбор ветви — switch (c)
145     Ветка '\n'
146       Если (prev != '\r')
146         Операция — ++line
147       Выходит из ближайшего цикла или switch — break;
148     Ветка '\r'
149       Операция — ++line
150       Выходит из ближайшего цикла или switch — break;
151     Ветка default
152       Выходит из ближайшего цикла или switch — break;
154   Записывает в prev значение c
157 Возвращает line
```

<a id="sym-1753664"></a>

## boost::spirit::x3::error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 161 · function

```
void boost::spirit::x3::error_handler::operator ()(Iterator err_pos,std::string const & error_message) const
```

AST · строки 161–174

```
164 Объявляет — Iterator first = pos_cache.first();
165 Объявляет — Iterator last = pos_cache.last();
167 Вызывает print_file_line(position(err_pos))
168 Операция — err_out << error_message << std::endl
170 Объявляет — Iterator start = get_line_start(first, err_pos);
171 Вызывает print_line(start, last)
172 Вызывает print_indicator(start, err_pos, '_')
173 Операция — err_out << "^_" << std::endl
```

<a id="sym-1753665"></a>

## boost::spirit::x3::error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/error_reporting.hpp, строка 177 · function

```
void boost::spirit::x3::error_handler::operator ()(Iterator err_first,Iterator err_last,std::string const & error_message) const
```

AST · строки 177–191

```
180 Объявляет — Iterator first = pos_cache.first();
181 Объявляет — Iterator last = pos_cache.last();
183 Вызывает print_file_line(position(err_first))
184 Операция — err_out << error_message << std::endl
186 Объявляет — Iterator start = get_line_start(first, err_first);
187 Вызывает print_line(start, last)
188 Вызывает print_indicator(start, err_first, ' ')
189 Вызывает print_indicator(start, err_last, '~')
190 Операция — err_out << " <<-- Here" << std::endl
```

<a id="sym-1753666"></a>

## boost::spirit::x3::lambda_visitor::lambda_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/lambda_visitor.hpp, строка 21 · function

```
boost::spirit::x3::lambda_visitor::lambda_visitor(F f,Lambdas...lambdas)
```

AST · строки 21–23

```
22 Инициализирует — : F(f), base_type(lambdas...)
23 Пустое тело функции.
```

<a id="sym-1753667"></a>

## boost::spirit::x3::lambda_visitor::lambda_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/lambda_visitor.hpp, строка 31 · function

```
boost::spirit::x3::lambda_visitor::lambda_visitor(F f)
```

AST · строки 31–33

```
32 Инициализирует — : F(f)
33 Пустое тело функции.
```

<a id="sym-1753668"></a>

## boost::spirit::x3::make_lambda_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/lambda_visitor.hpp, строка 43 · function

```
lambda_visitor<RT,Lambdas...> boost::spirit::x3::make_lambda_visitor(Lambdas...lambdas)
```

AST · строки 43–46

```
45 Возвращает { lambdas... }
```

<a id="sym-1753669"></a>

## boost::spirit::x3::detail::utf8_put_encode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/utf8.hpp, строка 23 · function

```
void boost::spirit::x3::detail::utf8_put_encode(utf8_string & out,ucs4_char x)
```

AST · строки 23–48

```
26 Если (BOOST_UNLIKELY(x > 0x10FFFFul || (0xD7FFul < x && x < 0xE000ul)))
27   Записывает в x значение 0xFFFDul
30 Если (x < 0x80ul)
31   Вызывает out.push_back(static_cast<unsigned char>(x))
33 Иначе
33   Если (x < 0x800ul)
34     Вызывает out.push_back(static_cast<unsigned char>(0xC0ul + (x >> 6)))
35     Вызывает out.push_back(static_cast<unsigned char>(0x80ul + (x & 0x3Ful)))
37   Иначе
37     Если (x < 0x10000ul)
38       Вызывает out.push_back(static_cast<unsigned char>(0xE0ul + (x >> 12)))
39       Вызывает out.push_back(static_cast<unsigned char>(0x80ul + ((x >> 6) & 0x3Ful)))
40       Вызывает out.push_back(static_cast<unsigned char>(0x80ul + (x & 0x3Ful)))
42     Иначе
43       Вызывает out.push_back(static_cast<unsigned char>(0xF0ul + (x >> 18)))
44       Вызывает out.push_back(static_cast<unsigned char>(0x80ul + ((x >> 12) & 0x3Ful)))
45       Вызывает out.push_back(static_cast<unsigned char>(0x80ul + ((x >> 6) & 0x3Ful)))
46       Вызывает out.push_back(static_cast<unsigned char>(0x80ul + (x & 0x3Ful)))
```

<a id="sym-1753670"></a>

## boost::spirit::x3::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/utf8.hpp, строка 52 · function

```
utf8_string boost::spirit::x3::to_utf8(Char value)
```

AST · строки 52–58

```
54 Объявляет — utf8_string result;
55 Операция — typedef typename std::make_unsigned<Char>::type UChar;
56 Вызывает detail::utf8_put_encode(result, static_cast<UChar>(value))
57 Возвращает result
```

<a id="sym-1753671"></a>

## boost::spirit::x3::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/utf8.hpp, строка 61 · function

```
utf8_string boost::spirit::x3::to_utf8(Char const * str)
```

AST · строки 61–68

```
63 Объявляет — utf8_string result;
64 Операция — typedef typename std::make_unsigned<Char>::type UChar;
65 Цикл с условием — while (*str)
66   Вызывает detail::utf8_put_encode(result, static_cast<UChar>(*str++))
67 Возвращает result
```

<a id="sym-1753672"></a>

## boost::spirit::x3::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/utf8.hpp, строка 72 · function

```
utf8_string boost::spirit::x3::to_utf8(std::basic_string<Char,Traits,Allocator> const & str)
```

AST · строки 72–79

```
74 Объявляет — utf8_string result;
75 Операция — typedef typename std::make_unsigned<Char>::type UChar;
76 Перебор — for (Char ch : str)
77   Вызывает detail::utf8_put_encode(result, static_cast<UChar>(ch))
78 Возвращает result
```

<a id="sym-1753673"></a>

## boost::spirit::x3::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/utf8.hpp, строка 83 · function

```
utf8_string boost::spirit::x3::to_utf8(wchar_t value)
```

AST · строки 83–88

```
85 Объявляет — utf8_string result;
86 Вызывает detail::utf8_put_encode(result, static_cast<std::make_unsigned<wchar_t>::type>(value))
87 Возвращает result
```

<a id="sym-1753674"></a>

## boost::spirit::x3::detail::decode_utf16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/utf8.hpp, строка 91 · function

```
ucs4_char boost::spirit::x3::detail::decode_utf16(wchar_t const * & s)
```

AST · строки 91–109

```
93 Операция — typedef std::make_unsigned<wchar_t>::type uwchar_t;
95 Объявляет — uwchar_t x(*s);
96 Если (x < 0xD800ul || x > 0xDFFFul)
97   Возвращает x
100 Если (BOOST_UNLIKELY((x >> 10) != 0b110110ul))
101   Возвращает 0xFFFDul
103 Объявляет — uwchar_t y(*++s);
105 Если (BOOST_UNLIKELY((y >> 10) != 0b110111ul))
106   Возвращает 0xFFFDul
108 Возвращает ((x & 0x3FFul) << 10) + (y & 0x3FFul) + 0x10000ul
```

<a id="sym-1753675"></a>

## boost::spirit::x3::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/utf8.hpp, строка 112 · function

```
utf8_string boost::spirit::x3::to_utf8(wchar_t const * str)
```

AST · строки 112–118

```
114 Объявляет — utf8_string result;
115 Цикл — for (ucs4_char c; (c = detail::decode_utf16(str)) != ucs4_char(); ++str)
116   Вызывает detail::utf8_put_encode(result, c)
117 Возвращает result
```

<a id="sym-1753676"></a>

## boost::spirit::x3::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/x3/support/utility/utf8.hpp, строка 122 · function

```
utf8_string boost::spirit::x3::to_utf8(std::basic_string<wchar_t,Traits,Allocator> const & str)
```

AST · строки 122–125

```
124 Возвращает to_utf8(str.c_str())
```

<a id="sym-1753677"></a>

## boost::spirit::repository::karma::confix_generator::confix_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/directive/confix.hpp, строка 65 · function

```
boost::spirit::repository::karma::confix_generator::confix_generator(Subject const & subject,Prefix const & prefix,Suffix const & suffix)
```

AST · строки 65–67

```
67 Инициализирует — : subject(subject), prefix(prefix), suffix(suffix)
67 Пустое тело функции.
```

<a id="sym-1753678"></a>

## boost::spirit::repository::karma::confix_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/directive/confix.hpp, строка 72 · function

```
bool boost::spirit::repository::karma::confix_generator::generate(OutputIterator & sink,Context & ctx,Delimiter const & d,Attribute const & attr) const
```

AST · строки 72–79

```
76 Возвращает prefix.generate(sink, ctx, d, unused) && subject.generate(sink, ctx, d, attr) && suffix.generate(sink, ctx, d, unused)
```

<a id="sym-1753679"></a>

## boost::spirit::repository::karma::confix_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/directive/confix.hpp, строка 82 · function

```
info boost::spirit::repository::karma::confix_generator::what(Context const & ctx) const
```

AST · строки 82–85

```
84 Возвращает info("confix", subject.what(ctx))
```

<a id="sym-1753680"></a>

## boost::spirit::karma::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/directive/confix.hpp, строка 119 · function

```
result_type boost::spirit::karma::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 119–125

```
122 Возвращает result_type(subject , compile<karma::domain>(fusion::at_c<0>(term.args), modifiers) , compile<karma::domain>(fusion::at_c<1>(term.args), modifiers))
```

<a id="sym-1753681"></a>

## boost::spirit::repository::karma::subrule_group_generator::subrule_group_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 75 · function

```
boost::spirit::repository::karma::subrule_group_generator::subrule_group_generator(Defs const & defs)
```

AST · строки 75–78

```
76 Инициализирует — : defs(defs)
77 Пустое тело функции.
```

<a id="sym-1753682"></a>

## boost::spirit::repository::karma::subrule_group_generator::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 99 · function

```
def_type<ID>::type boost::spirit::repository::karma::subrule_group_generator::def() const
```

AST · строки 99–102

```
101 Возвращает fusion::at_key<mpl::int_<ID> >(defs)
```

<a id="sym-1753683"></a>

## boost::spirit::repository::karma::subrule_group_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 114 · function

```
bool boost::spirit::repository::karma::subrule_group_generator::generate(OutputIterator & sink,Context & context,Delimiter const & delimiter,Attribute const & attr) const
```

AST · строки 114–120

```
118 Возвращает generate_subrule(fusion::front(defs).second , sink, context, delimiter, attr)
```

<a id="sym-1753684"></a>

## boost::spirit::repository::karma::subrule_group_generator::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 125 · function

```
bool boost::spirit::repository::karma::subrule_group_generator::generate(OutputIterator & sink,Context & context,Delimiter const & delimiter,Attribute const & attr,Params const & params) const
```

AST · строки 125–132

```
130 Возвращает generate_subrule(fusion::front(defs).second , sink, context, delimiter, attr, params)
```

<a id="sym-1753685"></a>

## boost::spirit::repository::karma::subrule_group_generator::generate_subrule_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 136 · function

```
bool boost::spirit::repository::karma::subrule_group_generator::generate_subrule_id(OutputIterator & sink,Context & context,Delimiter const & delimiter,Attribute const & attr) const
```

AST · строки 136–142

```
140 Возвращает generate_subrule(def<ID>() , sink, context, delimiter, attr)
```

<a id="sym-1753686"></a>

## boost::spirit::repository::karma::subrule_group_generator::generate_subrule_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 146 · function

```
bool boost::spirit::repository::karma::subrule_group_generator::generate_subrule_id(OutputIterator & sink,Context & context,Delimiter const & delimiter,Attribute const & attr,Params const & params) const
```

AST · строки 146–152

```
150 Возвращает generate_subrule(def<ID>() , sink, context, delimiter, attr, params)
```

<a id="sym-1753687"></a>

## boost::spirit::repository::karma::subrule_group_generator::generate_subrule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 156 · function

```
bool boost::spirit::repository::karma::subrule_group_generator::generate_subrule(Def const & def,OutputIterator & sink,Context &,Delimiter const & delimiter,Attribute const & attr) const
```

AST · строки 156–184

```
161 Операция — typedef typename Def::locals_type subrule_locals_type;
162 Операция — typedef typename Def::attr_type subrule_attr_type;
163 Операция — typedef typename Def::attr_reference_type subrule_attr_reference_type;
164 Операция — typedef typename Def::parameter_types subrule_parameter_types;
166 Операция — typedef subrule_context< this_type , fusion::cons< subrule_attr_reference_type, subrule_parameter_types> , subrule_locals_type > context_type;
175 Операция — typedef traits::transform_attribute<Attribute const , subrule_attr_type, spirit::karma::domain> transform;
181 Объявляет — context_type context(*this, transform::pre(attr));
183 Возвращает def.binder(sink, context, delimiter)
```

<a id="sym-1753688"></a>

## boost::spirit::repository::karma::subrule_group_generator::generate_subrule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 188 · function

```
bool boost::spirit::repository::karma::subrule_group_generator::generate_subrule(Def const & def,OutputIterator & sink,Context & caller_context,Delimiter const & delimiter,Attribute const & attr,Params const & params) const
```

AST · строки 188–217

```
193 Операция — typedef typename Def::locals_type subrule_locals_type;
194 Операция — typedef typename Def::attr_type subrule_attr_type;
195 Операция — typedef typename Def::attr_reference_type subrule_attr_reference_type;
196 Операция — typedef typename Def::parameter_types subrule_parameter_types;
198 Операция — typedef subrule_context< this_type , fusion::cons< subrule_attr_reference_type, subrule_parameter_types> , subrule_locals_type > context_type;
207 Операция — typedef traits::transform_attribute<Attribute const , subrule_attr_type, spirit::karma::domain> transform;
213 Объявляет — context_type context(*this , transform::pre(attr), params, caller_context);
216 Возвращает def.binder(sink, context, delimiter)
```

<a id="sym-1753689"></a>

## boost::spirit::repository::karma::subrule_group_generator::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 220 · function

```
info boost::spirit::repository::karma::subrule_group_generator::what(Context & context) const
```

AST · строки 220–224

```
223 Возвращает fusion::front(defs).second.binder.g.what(context)
```

<a id="sym-1753690"></a>

## boost::spirit::repository::karma::subrule_group::subrule_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 258 · function

```
boost::spirit::repository::karma::subrule_group::subrule_group(Defs const & defs)
```

AST · строки 258–261

```
259 Инициализирует — : subrule_group::proto_extends(terminal::make(generator_type(defs)))
260 Пустое тело функции.
```

<a id="sym-1753691"></a>

## boost::spirit::repository::karma::subrule_group::generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 263 · function

```
generator_type const & boost::spirit::repository::karma::subrule_group::generator() const
```

Возвращает результат proto::value с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 263–263

```
263 Возвращает proto::value(*this)
```

<a id="sym-1753692"></a>

## boost::spirit::repository::karma::subrule_group::defs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 265 · function

```
Defs const & boost::spirit::repository::karma::subrule_group::defs() const
```

Границы Ctags · строки 265–265

```
265 Возвращает generator().defs
```

<a id="sym-1753693"></a>

## boost::spirit::repository::karma::subrule_group::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 272 · function

```
subrule_group<typename fusion::result_of::as_map<typename fusion::result_of::join<Defs const,Defs2 const>::type>::type> boost::spirit::repository::karma::subrule_group::operator ,(subrule_group<Defs2> const & other) const
```

AST · строки 272–279

```
274 Операция — typedef subrule_group< typename fusion::result_of::as_map< typename fusion::result_of::join< Defs const, Defs2 const>::type>::type> result_type;
278 Возвращает result_type(fusion::as_map(fusion::join(defs(), other.defs())))
```

<a id="sym-1753694"></a>

## boost::spirit::repository::karma::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 288 · function

```
subrule_group<typename fusion::result_of::as_map<typename fusion::result_of::join<Defs const,Defs2 const>::type>::type> boost::spirit::repository::karma::operator ,(subrule_group && left,subrule_group<Defs2> && other)
```

AST с фрагментами · строки 288–295

```
293 Возвращает static_cast<subrule_group const&>(left) .operator,(static_cast<subrule_group<Defs2> const&>(other))
```

<a id="sym-1753695"></a>

## boost::spirit::repository::karma::subrule_group::get_parameterized_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 298 · function

```
generator_type const & boost::spirit::repository::karma::subrule_group::get_parameterized_subject() const
```

Возвращает результат generator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 298–298

```
298 Возвращает generator()
```

<a id="sym-1753696"></a>

## boost::spirit::repository::karma::subrule_definition::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 319 · prototype

```
boost::spirit::repository::karma::subrule_definition::BOOST_STATIC_CONSTANT(int,ID=ID_)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1753697"></a>

## boost::spirit::repository::karma::subrule_definition::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 329 · prototype

```
boost::spirit::repository::karma::subrule_definition::BOOST_STATIC_CONSTANT(bool,Auto=Auto_)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1753698"></a>

## boost::spirit::repository::karma::subrule_definition::subrule_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 334 · function

```
boost::spirit::repository::karma::subrule_definition::subrule_definition(Subject const & subject,std::string const & name)
```

AST · строки 334–337

```
335 Инициализирует — : binder(subject), name(name)
336 Пустое тело функции.
```

<a id="sym-1753699"></a>

## boost::spirit::repository::karma::subrule::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 368 · prototype

```
boost::spirit::repository::karma::subrule::BOOST_STATIC_CONSTANT(int,ID=ID_)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1753700"></a>

## boost::spirit::repository::karma::subrule::subrule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 410 · function

```
boost::spirit::repository::karma::subrule::subrule(std::string const & name_="unnamed-subrule")
```

AST · строки 410–414

```
411 Инициализирует — : base_type(terminal::make(reference_(*this))) , name_(name_)
413 Пустое тело функции.
```

<a id="sym-1753701"></a>

## boost::spirit::repository::karma::subrule::def_type_helper::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 423 · prototype

```
boost::spirit::repository::karma::subrule::def_type_helper::BOOST_SPIRIT_ASSERT_MATCH(spirit::karma::domain,Expr)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
Report invalid expression error as early as possible.
If you got an error_invalid_expression error message here,
then the expression (Expr) is not a valid spirit karma expression.
```

<a id="sym-1753702"></a>

## boost::spirit::repository::karma::subrule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 461 · function

```
group_type_helper<Expr,false>::type boost::spirit::repository::karma::subrule::operator =(Expr const & expr) const
```

AST · строки 461–468

```
463 Операция — typedef group_type_helper<Expr, false> helper;
464 Операция — typedef typename helper::def_type def_type;
465 Операция — typedef typename helper::type result_type;
466 Возвращает result_type(fusion::make_map<id_type>( def_type(compile<spirit::karma::domain>(expr), name_)))
```

<a id="sym-1753703"></a>

## boost::spirit::repository::karma::subrule::BOOST_SPIRIT_SUBRULE_MODULUS_ASSIGN_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 484 · function

```
boost::spirit::repository::karma::subrule::BOOST_SPIRIT_SUBRULE_MODULUS_ASSIGN_OPERATOR(const &,const &)
```

Границы Ctags · строки 484–502

```
501 Возвращает name_
```

<a id="sym-1753704"></a>

## boost::spirit::repository::karma::subrule::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 504 · function

```
void boost::spirit::repository::karma::subrule::name(std::string const & str)
```

Выполняет присваивание name_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 504–507

```
506 Записывает в name_ значение str
```

<a id="sym-1753705"></a>

## boost::spirit::repository::karma::subrule::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 518 · function

```
bool boost::spirit::repository::karma::subrule::generate(OutputIterator & sink,subrule_context<Group,Attributes,Locals> & context,Delimiter const & delimiter,Attribute const & attr) const
```

AST · строки 518–524

```
522 Возвращает context.group.template generate_subrule_id<ID_>( sink, context, delimiter, attr)
```

<a id="sym-1753706"></a>

## boost::spirit::repository::karma::subrule::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 528 · function

```
bool boost::spirit::repository::karma::subrule::generate(OutputIterator &,Context &,Delimiter const &,Attribute const &) const
```

AST · строки 528–538

```
534 Вызывает BOOST_SPIRIT_ASSERT_FAIL(OutputIterator , subrule_used_outside_subrule_group, (id_type))
537 Возвращает false
```

<a id="sym-1753707"></a>

## boost::spirit::repository::karma::subrule::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 544 · function

```
bool boost::spirit::repository::karma::subrule::generate(OutputIterator & sink,subrule_context<Group,Attributes,Locals> & context,Delimiter const & delimiter,Attribute const & attr,Params const & params) const
```

AST · строки 544–551

```
549 Возвращает context.group.template generate_subrule_id<ID_>( sink, context, delimiter, attr, params)
```

<a id="sym-1753708"></a>

## boost::spirit::repository::karma::subrule::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 556 · function

```
bool boost::spirit::repository::karma::subrule::generate(OutputIterator &,Context &,Delimiter const &,Attribute const &,Params const &) const
```

AST · строки 556–567

```
563 Вызывает BOOST_SPIRIT_ASSERT_FAIL(OutputIterator , subrule_used_outside_subrule_group, (id_type))
566 Возвращает false
```

<a id="sym-1753709"></a>

## boost::spirit::repository::karma::subrule::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 570 · function

```
info boost::spirit::repository::karma::subrule::what(Context &) const
```

Возвращает результат info с аргументами name_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает info(name_)
```

<a id="sym-1753710"></a>

## boost::spirit::repository::karma::subrule::get_parameterized_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/karma/nonterminal/subrule.hpp, строка 576 · function

```
this_type const & boost::spirit::repository::karma::subrule::get_parameterized_subject() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 576–576

```
576 Возвращает *this
```

<a id="sym-1753711"></a>

## boost::spirit::repository::qi::confix_parser::confix_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/confix.hpp, строка 67 · function

```
boost::spirit::repository::qi::confix_parser::confix_parser(Subject const & subject,Prefix const & prefix,Suffix const & suffix)
```

AST · строки 67–69

```
69 Инициализирует — : subject(subject), prefix(prefix), suffix(suffix)
69 Пустое тело функции.
```

<a id="sym-1753712"></a>

## boost::spirit::repository::qi::confix_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/confix.hpp, строка 73 · function

```
bool boost::spirit::repository::qi::confix_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 73–88

```
77 Объявляет — Iterator iter = first;
79 Если (!(prefix.parse(iter, last, context, skipper, unused) && subject.parse(iter, last, context, skipper, attr) && suffix.parse(iter, last, context, skipper, unused)))
83   Возвращает false
86 Записывает в first значение iter
87 Возвращает true
```

<a id="sym-1753713"></a>

## boost::spirit::repository::qi::confix_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/confix.hpp, строка 91 · function

```
info boost::spirit::repository::qi::confix_parser::what(Context const & ctx) const
```

AST · строки 91–94

```
93 Возвращает info("confix", subject.what(ctx))
```

<a id="sym-1753714"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/confix.hpp, строка 128 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 128–134

```
131 Возвращает result_type(subject , compile<qi::domain>(fusion::at_c<0>(term.args), modifiers) , compile<qi::domain>(fusion::at_c<1>(term.args), modifiers))
```

<a id="sym-1753715"></a>

## boost::spirit::repository::qi::distinct_parser::distinct_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/distinct.hpp, строка 73 · function

```
boost::spirit::repository::qi::distinct_parser::distinct_parser(Subject const & subject,Tail const & tail)
```

AST · строки 73–74

```
74 Инициализирует — : subject(subject), tail(tail)
74 Пустое тело функции.
```

<a id="sym-1753716"></a>

## boost::spirit::repository::qi::distinct_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/distinct.hpp, строка 78 · function

```
bool boost::spirit::repository::qi::distinct_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 78–94

```
81 Объявляет — Iterator iter = first;
83 Вызывает spirit::qi::skip_over(iter, last, skipper)
84 Если (!subject.parse(iter, last, context , spirit::qi::detail::unused_skipper<Skipper>(skipper), attr))
86   Возвращает false
88 Объявляет — Iterator i = iter;
89 Если (tail.parse(i, last, context, unused, unused))
90   Возвращает false
92 Записывает в first значение iter
93 Возвращает true
```

<a id="sym-1753717"></a>

## boost::spirit::repository::qi::distinct_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/distinct.hpp, строка 97 · function

```
info boost::spirit::repository::qi::distinct_parser::what(Context & ctx) const
```

AST · строки 97–100

```
99 Возвращает info("distinct", subject.what(ctx))
```

<a id="sym-1753718"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/distinct.hpp, строка 126 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 126–131

```
129 Возвращает result_type(subject , compile<qi::domain>(fusion::at_c<0>(term.args), modifiers))
```

<a id="sym-1753719"></a>

## boost::spirit::repository::qi::kwd_pass_iterator::kwd_pass_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 173 · function

```
boost::spirit::repository::qi::kwd_pass_iterator::kwd_pass_iterator()
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-1753720"></a>

## boost::spirit::repository::qi::kwd_pass_iterator::flag_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 174 · function

```
bool boost::spirit::repository::qi::kwd_pass_iterator::flag_init() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–174

```
174 Возвращает true
```

<a id="sym-1753721"></a>

## boost::spirit::repository::qi::kwd_pass_iterator::register_successful_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 175 · function

```
bool boost::spirit::repository::qi::kwd_pass_iterator::register_successful_parse(bool & flag,T &) const
```

AST · строки 175–178

```
176 Записывает в flag значение true
177 Возвращает true
```

<a id="sym-1753722"></a>

## boost::spirit::repository::qi::kwd_exact_iterator::kwd_exact_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 184 · function

```
boost::spirit::repository::qi::kwd_exact_iterator::kwd_exact_iterator(T const exact)
```

AST · строки 184–185

```
185 Инициализирует — : exact(exact)
185 Пустое тело функции.
```

<a id="sym-1753723"></a>

## boost::spirit::repository::qi::kwd_exact_iterator::flag_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 188 · function

```
bool boost::spirit::repository::qi::kwd_exact_iterator::flag_init() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 188–188

```
188 Возвращает false
```

<a id="sym-1753724"></a>

## boost::spirit::repository::qi::kwd_exact_iterator::register_successful_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 189 · function

```
bool boost::spirit::repository::qi::kwd_exact_iterator::register_successful_parse(bool & flag,T & i) const
```

AST · строки 189–204

```
190 Операция — i++
191 Если (i<exact)
193   Записывает в flag значение false
194   Возвращает true
196 Иначе
196   Если (i==exact)
198     Записывает в flag значение true
199     Возвращает true
201   Иначе
202     Возвращает flag=false
```

<a id="sym-1753725"></a>

## boost::spirit::repository::qi::kwd_finite_iterator::kwd_finite_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 211 · function

```
boost::spirit::repository::qi::kwd_finite_iterator::kwd_finite_iterator(T const min,T const max)
```

AST · строки 211–214

```
212 Инициализирует — : min BOOST_PREVENT_MACRO_SUBSTITUTION (min) , max BOOST_PREVENT_MACRO_SUBSTITUTION (max)
214 Пустое тело функции.
```

<a id="sym-1753726"></a>

## boost::spirit::repository::qi::kwd_finite_iterator::flag_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 217 · function

```
bool boost::spirit::repository::qi::kwd_finite_iterator::flag_init() const
```

Результат определяет оператор == для левого операнда min и правого операнда 0.

AST · строки 217–217

```
217 Возвращает min==0
```

<a id="sym-1753727"></a>

## boost::spirit::repository::qi::kwd_finite_iterator::register_successful_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 218 · function

```
bool boost::spirit::repository::qi::kwd_finite_iterator::register_successful_parse(bool & flag,T & i) const
```

AST · строки 218–231

```
219 Операция — i++
220 Если (i<min)
222   Записывает в flag значение false
223   Возвращает true
225 Иначе
225   Если (i>=min && i<=max)
227     Возвращает flag=true
229   Иначе
230     Возвращает flag=false
```

<a id="sym-1753728"></a>

## boost::spirit::repository::qi::kwd_infinite_iterator::kwd_infinite_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 239 · function

```
boost::spirit::repository::qi::kwd_infinite_iterator::kwd_infinite_iterator(T const min)
```

AST · строки 239–240

```
240 Инициализирует — : min BOOST_PREVENT_MACRO_SUBSTITUTION (min)
240 Пустое тело функции.
```

<a id="sym-1753729"></a>

## boost::spirit::repository::qi::kwd_infinite_iterator::flag_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 243 · function

```
bool boost::spirit::repository::qi::kwd_infinite_iterator::flag_init() const
```

Результат определяет оператор == для левого операнда min и правого операнда 0.

AST · строки 243–243

```
243 Возвращает min==0
```

<a id="sym-1753730"></a>

## boost::spirit::repository::qi::kwd_infinite_iterator::register_successful_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 244 · function

```
bool boost::spirit::repository::qi::kwd_infinite_iterator::register_successful_parse(bool & flag,T & i) const
```

AST · строки 244–248

```
245 Операция — i++
246 Записывает в flag значение i>=min
247 Возвращает true
```

<a id="sym-1753731"></a>

## boost::spirit::repository::qi::skipper_keyword_marker::skipper_keyword_marker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 262 · function

```
boost::spirit::repository::qi::skipper_keyword_marker::skipper_keyword_marker(Skipper const & skipper,bool & flag,int & counter)
```

AST · строки 262–266

```
262 Инициализирует — : skipper(skipper) , flag(flag) , counter(counter)
266 Пустое тело функции.
```

<a id="sym-1753732"></a>

## boost::spirit::repository::qi::kwd_parser::kwd_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 300 · function

```
boost::spirit::repository::qi::kwd_parser::kwd_parser(Subject const & subject,typename add_reference<KeywordType>::type keyword,LoopIter const & iter)
```

AST · строки 300–303

```
303 Инициализирует — : subject(subject), iter(iter), keyword(keyword)
303 Пустое тело функции.
```

<a id="sym-1753733"></a>

## boost::spirit::repository::qi::kwd_parser::kwd_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 306 · function

```
boost::spirit::repository::qi::kwd_parser::kwd_parser(Subject const & subject,typename add_reference<KeywordType>::type keyword,LoopIter const & iter,CharEncoding encoding)
```

AST · строки 306–309

```
309 Инициализирует — : subject(subject), iter(iter), keyword(keyword,encoding)
309 Пустое тело функции.
```

<a id="sym-1753734"></a>

## boost::spirit::repository::qi::kwd_parser::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 315 · function

```
bool boost::spirit::repository::qi::kwd_parser::parse_impl(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr,mpl::false_) const
```

Возвращает результат subject.parse с аргументами first,last,context,skipper,attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–320

```
319 Возвращает subject.parse(first,last,context,skipper,attr)
```

<a id="sym-1753735"></a>

## boost::spirit::repository::qi::kwd_parser::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 325 · function

```
bool boost::spirit::repository::qi::kwd_parser::parse_impl(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr,mpl::true_) const
```

AST с фрагментами · строки 325–344

```
331 Объявляет — typename traits::container_value<Attribute>::type val = typename traits::container_value<Attribute>::type();
334 Объявляет — Iterator save = first;
335 Объявляет — bool r = subject.parse(first,last,context,skipper, val);
336 Если (r)
339   Записывает в r значение traits::push_back(attr, val)
340   Если (!r)
341     Записывает в first значение save
343 Возвращает r
```

<a id="sym-1753736"></a>

## boost::spirit::repository::qi::kwd_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 348 · function

```
bool boost::spirit::repository::qi::kwd_parser::parse(Iterator & first,Iterator const & last,Context & context,skipper_keyword_marker<Skipper,NoCasePass> const & skipper,Attribute & attr) const
```

AST · строки 348–368

```
353 Операция — typedef typename traits::attribute_of< Subject, Context, Iterator>::type subject_attribute;
357 Операция — typedef typename mpl::and_< traits::is_container<Attribute> , mpl::not_< traits::is_weak_substitute< subject_attribute,Attribute > > >::type predicate;
362 Если ((no_case_keyword::value && NoCasePass::value) || !NoCasePass::value)
364   Если (parse_impl(first,last,context,skipper.skipper,attr, predicate()))
365     Возвращает iter.register_successful_parse(skipper.flag,skipper.counter)
367 Возвращает false
```

<a id="sym-1753737"></a>

## boost::spirit::repository::qi::kwd_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 372 · function

```
bool boost::spirit::repository::qi::kwd_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 372–403

```
376 Операция — typedef typename traits::attribute_of< Subject, Context, Iterator>::type subject_attribute;
380 Операция — typedef typename mpl::and_< traits::is_container<Attribute> , mpl::not_< traits::is_weak_substitute< subject_attribute,Attribute > > >::type predicate;
387 Объявляет — bool flag = iter.flag_init();
388 Объявляет — int counter = 0;
389 Объявляет — Iterator save = first;
390 Вызывает spirit::qi::skip_over(first, last, skipper)
391 Если (keyword.parse(first,last,context,skipper,unused))
392   Если ((!distinct::value) || skipper.parse(first,last,unused,unused,unused))
394     Вызывает spirit::qi::skip_over(first, last, skipper)
395     Если (parse_impl(first,last,context,skipper,attr, predicate()))
397       Возвращает iter.register_successful_parse(flag,counter)
401 Записывает в first значение save
402 Возвращает flag
```

<a id="sym-1753738"></a>

## boost::spirit::repository::qi::kwd_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 407 · function

```
info boost::spirit::repository::qi::kwd_parser::what(Context & context) const
```

AST · строки 407–422

```
409 Если (distinct::value)
410   Если (no_case_keyword::value)
411     Возвращает info("idkwd", subject.what(context))
412   Иначе
413     Возвращает info("dkwd", subject.what(context))
415 Иначе
417   Если (no_case_keyword::value)
418     Возвращает info("ikwd", subject.what(context))
419   Иначе
420     Возвращает info("kwd", subject.what(context))
```

<a id="sym-1753739"></a>

## boost::spirit::repository::qi::kwd_parser::fail_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 436 · function

```
spirit::qi::detail::fail_function<Iterator,Context,Skipper> boost::spirit::repository::qi::kwd_parser::fail_function(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper)
```

AST · строки 436–442

```
440 Возвращает spirit::qi::detail::fail_function<Iterator, Context, Skipper> (first, last, context, skipper)
```

<a id="sym-1753740"></a>

## boost::spirit::repository::qi::complex_kwd_parser::complex_kwd_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 466 · function

```
boost::spirit::repository::qi::complex_kwd_parser::complex_kwd_parser(Subject const & subject,typename add_reference<KeywordType>::type keyword,LoopIter const & iter)
```

AST · строки 466–469

```
469 Инициализирует — : subject(subject), iter(iter), keyword(keyword)
469 Пустое тело функции.
```

<a id="sym-1753741"></a>

## boost::spirit::repository::qi::complex_kwd_parser::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 474 · function

```
bool boost::spirit::repository::qi::complex_kwd_parser::parse_impl(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr,mpl::false_) const
```

Возвращает результат subject.parse с аргументами first,last,context,skipper,attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–479

```
478 Возвращает subject.parse(first,last,context,skipper,attr)
```

<a id="sym-1753742"></a>

## boost::spirit::repository::qi::complex_kwd_parser::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 484 · function

```
bool boost::spirit::repository::qi::complex_kwd_parser::parse_impl(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr,mpl::true_) const
```

AST с фрагментами · строки 484–503

```
490 Объявляет — typename traits::container_value<Attribute>::type val = typename traits::container_value<Attribute>::type();
493 Объявляет — Iterator save = first;
494 Объявляет — bool r = subject.parse(first,last,context,skipper, val);
495 Если (r)
498   Записывает в r значение traits::push_back(attr, val)
499   Если (!r)
500     Записывает в first значение save
502 Возвращает r
```

<a id="sym-1753743"></a>

## boost::spirit::repository::qi::complex_kwd_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 507 · function

```
bool boost::spirit::repository::qi::complex_kwd_parser::parse(Iterator & first,Iterator const & last,Context & context,skipper_keyword_marker<Skipper,NoCasePass> const & skipper,Attribute & attr) const
```

AST · строки 507–524

```
512 Операция — typedef typename traits::attribute_of< Subject, Context, Iterator>::type subject_attribute;
516 Операция — typedef typename mpl::and_< traits::is_container<Attribute> , mpl::not_< traits::is_weak_substitute< subject_attribute,Attribute > > >::type predicate;
521 Если (parse_impl(first,last,context,skipper.skipper,attr, predicate()))
522   Возвращает iter.register_successful_parse(skipper.flag,skipper.counter)
523 Возвращает false
```

<a id="sym-1753744"></a>

## boost::spirit::repository::qi::complex_kwd_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 528 · function

```
bool boost::spirit::repository::qi::complex_kwd_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 528–559

```
532 Операция — typedef typename traits::attribute_of< Subject, Context, Iterator>::type subject_attribute;
536 Операция — typedef typename mpl::and_< traits::is_container<Attribute> , mpl::not_< traits::is_weak_substitute< subject_attribute,Attribute > > >::type predicate;
543 Объявляет — bool flag = iter.flag_init();
544 Объявляет — int counter = 0;
545 Объявляет — Iterator save = first;
546 Вызывает spirit::qi::skip_over(first, last, skipper)
547 Если (keyword.parse(first,last,context,skipper,unused))
548   Если ( !distinct::value || skipper.parse(first,last,unused,unused,unused))
550     Вызывает spirit::qi::skip_over(first, last, skipper)
551     Если (parse_impl(first,last,context,skipper,attr, predicate()))
553       Возвращает iter.register_successful_parse(flag,counter)
557 Записывает в first значение save
558 Возвращает flag
```

<a id="sym-1753745"></a>

## boost::spirit::repository::qi::complex_kwd_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 563 · function

```
info boost::spirit::repository::qi::complex_kwd_parser::what(Context & context) const
```

AST · строки 563–569

```
565 Если (distinct::value)
566   Возвращает info("dkwd", subject.what(context))
567 Иначе
568   Возвращает info("kwd", subject.what(context))
```

<a id="sym-1753746"></a>

## boost::spirit::repository::qi::complex_kwd_parser::fail_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 579 · function

```
spirit::qi::detail::fail_function<Iterator,Context,Skipper> boost::spirit::repository::qi::complex_kwd_parser::fail_function(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper)
```

AST · строки 579–585

```
583 Возвращает spirit::qi::detail::fail_function<Iterator, Context, Skipper> (first, last, context, skipper)
```

<a id="sym-1753747"></a>

## boost::spirit::qi::make_directive_internal_2_args::create_kwd_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 626 · function

```
result_type boost::spirit::qi::make_directive_internal_2_args::create_kwd_string(Terminal const & term,Subject const & subject,boost::mpl::true_) const
```

AST · строки 626–634

```
628 Объявляет — typename spirit::detail::get_encoding<Modifiers, spirit::char_encoding::standard>::type encoding;
630 Возвращает result_type(subject ,MakeDirectiveHelper::make_iterator(term.args) ,encoding )
```

<a id="sym-1753748"></a>

## boost::spirit::qi::make_directive_internal_2_args::create_kwd_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 636 · function

```
result_type boost::spirit::qi::make_directive_internal_2_args::create_kwd_string(Terminal const & term,Subject const & subject,boost::mpl::false_) const
```

AST · строки 636–642

```
638 Возвращает result_type(subject ,fusion::at_c<0>(term.args) ,MakeDirectiveHelper::make_iterator(term.args) )
```

<a id="sym-1753749"></a>

## boost::spirit::qi::make_directive_internal_2_args::create_kwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 644 · function

```
result_type boost::spirit::qi::make_directive_internal_2_args::create_kwd(Terminal const & term,Subject const & subject,Modifiers const &,boost::mpl::true_) const
```

AST · строки 644–647

```
646 Возвращает create_kwd_string(term,subject,no_case())
```

<a id="sym-1753750"></a>

## boost::spirit::qi::make_directive_internal_2_args::create_kwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 650 · function

```
result_type boost::spirit::qi::make_directive_internal_2_args::create_kwd(Terminal const & term,Subject const & subject,Modifiers const & modifiers,boost::mpl::false_) const
```

AST · строки 650–656

```
652 Возвращает result_type(subject ,compile<qi::domain>(fusion::at_c<0>(term.args),modifiers) ,MakeDirectiveHelper::make_iterator(term.args) )
```

<a id="sym-1753751"></a>

## boost::spirit::qi::make_directive_internal_2_args::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 659 · function

```
result_type boost::spirit::qi::make_directive_internal_2_args::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 659–663

```
662 Возвращает create_kwd(term, subject, modifiers, is_string_kwd_type())
```

<a id="sym-1753752"></a>

## boost::spirit::qi::make_directive_internal::create_kwd_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 694 · function

```
result_type boost::spirit::qi::make_directive_internal::create_kwd_string(Terminal const & term,Subject const & subject,boost::mpl::true_) const
```

AST · строки 694–705

```
696 Объявляет — typename spirit::detail::get_encoding<Modifiers, spirit::char_encoding::standard>::type encoding;
699 Возвращает result_type(subject ,fusion::at_c<0>(term.args) ,iterator_type() ,encoding )
```

<a id="sym-1753753"></a>

## boost::spirit::qi::make_directive_internal::create_kwd_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 707 · function

```
result_type boost::spirit::qi::make_directive_internal::create_kwd_string(Terminal const & term,Subject const & subject,boost::mpl::false_) const
```

AST · строки 707–713

```
709 Возвращает result_type(subject ,fusion::at_c<0>(term.args) ,iterator_type() )
```

<a id="sym-1753754"></a>

## boost::spirit::qi::make_directive_internal::create_kwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 715 · function

```
result_type boost::spirit::qi::make_directive_internal::create_kwd(Terminal const & term,Subject const & subject,Modifiers const &,boost::mpl::true_) const
```

AST · строки 715–718

```
717 Возвращает create_kwd_string(term,subject,no_case())
```

<a id="sym-1753755"></a>

## boost::spirit::qi::make_directive_internal::create_kwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 721 · function

```
result_type boost::spirit::qi::make_directive_internal::create_kwd(Terminal const & term,Subject const & subject,Modifiers const & modifiers,boost::mpl::false_) const
```

AST · строки 721–727

```
723 Возвращает result_type(subject ,compile<qi::domain>(fusion::at_c<0>(term.args),modifiers) ,iterator_type() )
```

<a id="sym-1753756"></a>

## boost::spirit::qi::make_directive_internal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 730 · function

```
result_type boost::spirit::qi::make_directive_internal::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 730–734

```
733 Возвращает create_kwd(term, subject, modifiers, is_string_kwd_type())
```

<a id="sym-1753757"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 744 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 744–749

```
748 Возвращает make_directive_type()(term, subject, modifiers)
```

<a id="sym-1753758"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 760 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 760–765

```
764 Возвращает make_directive_type()(term, subject, modifiers)
```

<a id="sym-1753759"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 782 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 782–793

```
785 Объявляет — typename spirit::detail::get_encoding<Modifiers, spirit::char_encoding::standard>::type encoding;
788 Возвращает result_type(subject ,fusion::at_c<0>(term.args) ,iterator_type() ,encoding )
```

<a id="sym-1753760"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 806 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 806–817

```
809 Объявляет — typename spirit::detail::get_encoding<Modifiers, spirit::char_encoding::standard>::type encoding;
812 Возвращает result_type(subject ,fusion::at_c<0>(term.args) ,iterator_type() ,encoding )
```

<a id="sym-1753761"></a>

## boost::spirit::qi::make_exact_helper::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 826 · function

```
iterator_type boost::spirit::qi::make_exact_helper::make_iterator(Args const & args)
```

AST · строки 826–829

```
828 Возвращает iterator_type(fusion::at_c<1>(args))
```

<a id="sym-1753762"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 845 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 845–850

```
849 Возвращает make_directive_type()(term,subject, modifiers)
```

<a id="sym-1753763"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 868 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 868–873

```
872 Возвращает make_directive_type()(term, subject, modifiers)
```

<a id="sym-1753764"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 889 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const &) const
```

AST · строки 889–899

```
892 Объявляет — typename spirit::detail::get_encoding<Modifiers, spirit::char_encoding::standard>::type encoding;
894 Возвращает result_type(subject , fusion::at_c<0>(term.args) , fusion::at_c<1>(term.args) , encoding )
```

<a id="sym-1753765"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 912 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const &) const
```

AST · строки 912–922

```
915 Объявляет — typename spirit::detail::get_encoding<Modifiers, spirit::char_encoding::standard>::type encoding;
917 Возвращает result_type(subject , fusion::at_c<0>(term.args) , fusion::at_c<1>(term.args) , encoding )
```

<a id="sym-1753766"></a>

## boost::spirit::qi::make_finite_helper::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 933 · function

```
iterator_type boost::spirit::qi::make_finite_helper::make_iterator(Args const & args)
```

AST · строки 933–936

```
935 Возвращает iterator_type(fusion::at_c<1>(args),fusion::at_c<2>(args))
```

<a id="sym-1753767"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 955 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 955–960

```
959 Возвращает make_directive_type()(term,subject, modifiers)
```

<a id="sym-1753768"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 979 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,Modifiers const & modifiers) const
```

AST · строки 979–984

```
983 Возвращает make_directive_type()(term,subject, modifiers)
```

<a id="sym-1753769"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 999 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 999–1012

```
1003 Объявляет — typename spirit::detail::get_encoding<Modifiers, spirit::char_encoding::standard>::type encoding;
1005 Возвращает result_type(subject, fusion::at_c<0>(term.args), iterator_type( fusion::at_c<1>(term.args) , fusion::at_c<2>(term.args) , encoding ) )
```

<a id="sym-1753770"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 1025 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 1025–1038

```
1029 Объявляет — typename spirit::detail::get_encoding<Modifiers, spirit::char_encoding::standard>::type encoding;
1031 Возвращает result_type(subject, fusion::at_c<0>(term.args), iterator_type( fusion::at_c<1>(term.args) , fusion::at_c<2>(term.args) , encoding ) )
```

<a id="sym-1753771"></a>

## boost::spirit::qi::make_infinite_helper::make_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 1049 · function

```
iterator_type boost::spirit::qi::make_infinite_helper::make_iterator(Args const & args)
```

AST · строки 1049–1052

```
1051 Возвращает iterator_type(fusion::at_c<1>(args))
```

<a id="sym-1753772"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 1071 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 1071–1076

```
1075 Возвращает make_directive_type()(term,subject, unused_type())
```

<a id="sym-1753773"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 1094 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 1094–1099

```
1098 Возвращает make_directive_type()(term,subject, unused_type())
```

<a id="sym-1753774"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 1116 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 1116–1127

```
1119 Объявляет — typename spirit::detail::get_encoding<Modifiers, spirit::char_encoding::standard>::type encoding;
1122 Возвращает result_type(subject , fusion::at_c<0>(term.args) , fusion::at_c<1>(term.args) , encoding )
```

<a id="sym-1753775"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/kwd.hpp, строка 1141 · function

```
result_type boost::spirit::qi::make_directive::operator ()(Terminal const & term,Subject const & subject,unused_type) const
```

AST · строки 1141–1152

```
1144 Объявляет — typename spirit::detail::get_encoding<Modifiers, spirit::char_encoding::standard>::type encoding;
1147 Возвращает result_type(subject , fusion::at_c<0>(term.args) , fusion::at_c<1>(term.args) , encoding )
```

<a id="sym-1753776"></a>

## boost::spirit::repository::qi::seek_directive::seek_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/seek.hpp, строка 60 · function

```
boost::spirit::repository::qi::seek_directive::seek_directive(Subject const & subject)
```

AST · строки 60–62

```
61 Инициализирует — : subject(subject)
62 Пустое тело функции.
```

<a id="sym-1753777"></a>

## boost::spirit::repository::qi::seek_directive::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/seek.hpp, строка 69 · function

```
bool boost::spirit::repository::qi::seek_directive::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 69–87

```
76 Цикл — for (Iterator it(first); ; ++it)
78   Если (subject.parse(it, last, context, skipper, attr))
80     Записывает в first значение it
81     Возвращает true
84   Если (it == last)
85     Возвращает false
```

<a id="sym-1753778"></a>

## boost::spirit::repository::qi::seek_directive::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/seek.hpp, строка 90 · function

```
info boost::spirit::repository::qi::seek_directive::what(Context & context) const
```

AST · строки 90–93

```
92 Возвращает info("seek", subject.what(context))
```

<a id="sym-1753779"></a>

## boost::spirit::qi::make_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/directive/seek.hpp, строка 110 · function

```
result_type boost::spirit::qi::make_directive::operator ()(unused_type,Subject const & subject,unused_type) const
```

Возвращает результат result_type с аргументами subject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает result_type(subject)
```

<a id="sym-1753780"></a>

## boost::spirit::repository::qi::subrule_group_parser::subrule_group_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 74 · function

```
boost::spirit::repository::qi::subrule_group_parser::subrule_group_parser(Defs const & defs)
```

AST · строки 74–77

```
75 Инициализирует — : defs(defs)
76 Пустое тело функции.
```

<a id="sym-1753781"></a>

## boost::spirit::repository::qi::subrule_group_parser::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 99 · function

```
def_type<ID>::type boost::spirit::repository::qi::subrule_group_parser::def() const
```

AST · строки 99–102

```
101 Возвращает fusion::at_key<mpl::int_<ID> >(defs)
```

<a id="sym-1753782"></a>

## boost::spirit::repository::qi::subrule_group_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 114 · function

```
bool boost::spirit::repository::qi::subrule_group_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 114–121

```
119 Возвращает parse_subrule(fusion::front(defs).second , first, last, context, skipper, attr)
```

<a id="sym-1753783"></a>

## boost::spirit::repository::qi::subrule_group_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 125 · function

```
bool boost::spirit::repository::qi::subrule_group_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr,Params const & params) const
```

AST · строки 125–132

```
130 Возвращает parse_subrule(fusion::front(defs).second , first, last, context, skipper, attr, params)
```

<a id="sym-1753784"></a>

## boost::spirit::repository::qi::subrule_group_parser::parse_subrule_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 136 · function

```
bool boost::spirit::repository::qi::subrule_group_parser::parse_subrule_id(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 136–142

```
140 Возвращает parse_subrule(def<ID>() , first, last, context, skipper, attr)
```

<a id="sym-1753785"></a>

## boost::spirit::repository::qi::subrule_group_parser::parse_subrule_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 146 · function

```
bool boost::spirit::repository::qi::subrule_group_parser::parse_subrule_id(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr,Params const & params) const
```

AST · строки 146–152

```
150 Возвращает parse_subrule(def<ID>() , first, last, context, skipper, attr, params)
```

<a id="sym-1753786"></a>

## boost::spirit::repository::qi::subrule_group_parser::parse_subrule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 157 · function

```
bool boost::spirit::repository::qi::subrule_group_parser::parse_subrule(Def const & def,Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr) const
```

AST · строки 157–201

```
163 Операция — typedef typename Def::locals_type subrule_locals_type;
164 Операция — typedef typename Def::attr_type subrule_attr_type;
165 Операция — typedef typename Def::attr_reference_type subrule_attr_reference_type;
166 Операция — typedef typename Def::parameter_types subrule_parameter_types;
168 Операция — typedef subrule_context< this_type , fusion::cons< subrule_attr_reference_type, subrule_parameter_types> , subrule_locals_type > context_type;
179 Операция — typedef traits::transform_attribute< Attribute, subrule_attr_type, spirit::qi::domain> transform;
183 Объявляет — typename transform::type attr_ = transform::pre(attr);
188 Объявляет — context_type context(*this, attr_);
190 Если (def.binder(first, last, context, skipper))
194   Вызывает transform::post(attr, attr_)
195   Возвращает true
199 Вызывает transform::fail(attr)
200 Возвращает false
```

<a id="sym-1753787"></a>

## boost::spirit::repository::qi::subrule_group_parser::parse_subrule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 206 · function

```
bool boost::spirit::repository::qi::subrule_group_parser::parse_subrule(Def const & def,Iterator & first,Iterator const & last,Context & caller_context,Skipper const & skipper,Attribute & attr,Params const & params) const
```

AST · строки 206–250

```
212 Операция — typedef typename Def::locals_type subrule_locals_type;
213 Операция — typedef typename Def::attr_type subrule_attr_type;
214 Операция — typedef typename Def::attr_reference_type subrule_attr_reference_type;
215 Операция — typedef typename Def::parameter_types subrule_parameter_types;
217 Операция — typedef subrule_context< this_type , fusion::cons< subrule_attr_reference_type, subrule_parameter_types> , subrule_locals_type > context_type;
228 Операция — typedef traits::transform_attribute< Attribute, subrule_attr_type, spirit::qi::domain> transform;
232 Объявляет — typename transform::type attr_ = transform::pre(attr);
237 Объявляет — context_type context(*this, attr_, params, caller_context);
239 Если (def.binder(first, last, context, skipper))
243   Вызывает transform::post(attr, attr_)
244   Возвращает true
248 Вызывает transform::fail(attr)
249 Возвращает false
```

<a id="sym-1753788"></a>

## boost::spirit::repository::qi::subrule_group_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 253 · function

```
info boost::spirit::repository::qi::subrule_group_parser::what(Context & context) const
```

AST · строки 253–257

```
256 Возвращает fusion::front(defs).second.binder.p.what(context)
```

<a id="sym-1753789"></a>

## boost::spirit::repository::qi::subrule_group::subrule_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 285 · function

```
boost::spirit::repository::qi::subrule_group::subrule_group(Defs const & defs)
```

AST · строки 285–288

```
286 Инициализирует — : subrule_group::proto_extends(terminal::make(parser_type(defs)))
287 Пустое тело функции.
```

<a id="sym-1753790"></a>

## boost::spirit::repository::qi::subrule_group::parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 290 · function

```
parser_type const & boost::spirit::repository::qi::subrule_group::parser() const
```

Возвращает результат proto::value с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 290–290

```
290 Возвращает proto::value(*this)
```

<a id="sym-1753791"></a>

## boost::spirit::repository::qi::subrule_group::defs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 292 · function

```
Defs const & boost::spirit::repository::qi::subrule_group::defs() const
```

Границы Ctags · строки 292–292

```
292 Возвращает parser().defs
```

<a id="sym-1753792"></a>

## boost::spirit::repository::qi::subrule_group::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 299 · function

```
subrule_group<typename fusion::result_of::as_map<typename fusion::result_of::join<Defs const,Defs2 const>::type>::type> boost::spirit::repository::qi::subrule_group::operator ,(subrule_group<Defs2> const & other) const
```

AST · строки 299–306

```
301 Операция — typedef subrule_group< typename fusion::result_of::as_map< typename fusion::result_of::join< Defs const, Defs2 const>::type>::type> result_type;
305 Возвращает result_type(fusion::as_map(fusion::join(defs(), other.defs())))
```

<a id="sym-1753793"></a>

## boost::spirit::repository::qi::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 315 · function

```
subrule_group<typename fusion::result_of::as_map<typename fusion::result_of::join<Defs const,Defs2 const>::type>::type> boost::spirit::repository::qi::operator ,(subrule_group && left,subrule_group<Defs2> && other)
```

AST с фрагментами · строки 315–322

```
320 Возвращает static_cast<subrule_group const&>(left) .operator,(static_cast<subrule_group<Defs2> const&>(other))
```

<a id="sym-1753794"></a>

## boost::spirit::repository::qi::subrule_group::get_parameterized_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 325 · function

```
parser_type const & boost::spirit::repository::qi::subrule_group::get_parameterized_subject() const
```

Возвращает результат parser без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 325–325

```
325 Возвращает parser()
```

<a id="sym-1753795"></a>

## boost::spirit::repository::qi::subrule_definition::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 346 · prototype

```
boost::spirit::repository::qi::subrule_definition::BOOST_STATIC_CONSTANT(int,ID=ID_)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1753796"></a>

## boost::spirit::repository::qi::subrule_definition::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 356 · prototype

```
boost::spirit::repository::qi::subrule_definition::BOOST_STATIC_CONSTANT(bool,Auto=Auto_)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1753797"></a>

## boost::spirit::repository::qi::subrule_definition::subrule_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 361 · function

```
boost::spirit::repository::qi::subrule_definition::subrule_definition(Subject const & subject,std::string const & name)
```

AST · строки 361–364

```
362 Инициализирует — : binder(subject), name(name)
363 Пустое тело функции.
```

<a id="sym-1753798"></a>

## boost::spirit::repository::qi::subrule::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 390 · prototype

```
boost::spirit::repository::qi::subrule::BOOST_STATIC_CONSTANT(int,ID=ID_)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1753799"></a>

## boost::spirit::repository::qi::subrule::subrule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 432 · function

```
boost::spirit::repository::qi::subrule::subrule(std::string const & name_="unnamed-subrule")
```

AST · строки 432–436

```
433 Инициализирует — : base_type(terminal::make(reference_(*this))) , name_(name_)
435 Пустое тело функции.
```

<a id="sym-1753800"></a>

## boost::spirit::repository::qi::subrule::def_type_helper::BOOST_SPIRIT_ASSERT_MATCH

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 445 · prototype

```
boost::spirit::repository::qi::subrule::def_type_helper::BOOST_SPIRIT_ASSERT_MATCH(spirit::qi::domain,Expr)
```

[Одноимённые определения макроса](macros.md#macro-140)

Комментарий исходника

```
Report invalid expression error as early as possible.
If you got an error_invalid_expression error message here,
then the expression (Expr) is not a valid spirit qi expression.
```

<a id="sym-1753801"></a>

## boost::spirit::repository::qi::subrule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 483 · function

```
group_type_helper<Expr,false>::type boost::spirit::repository::qi::subrule::operator =(Expr const & expr) const
```

AST · строки 483–490

```
485 Операция — typedef group_type_helper<Expr, false> helper;
486 Операция — typedef typename helper::def_type def_type;
487 Операция — typedef typename helper::type result_type;
488 Возвращает result_type(fusion::make_map<id_type>( def_type(compile<spirit::qi::domain>(expr), name_)))
```

<a id="sym-1753802"></a>

## boost::spirit::repository::qi::subrule::BOOST_SPIRIT_SUBRULE_MODULUS_ASSIGN_OPERATOR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 506 · function

```
boost::spirit::repository::qi::subrule::BOOST_SPIRIT_SUBRULE_MODULUS_ASSIGN_OPERATOR(const &,const &)
```

Границы Ctags · строки 506–524

```
523 Возвращает name_
```

<a id="sym-1753803"></a>

## boost::spirit::repository::qi::subrule::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 526 · function

```
void boost::spirit::repository::qi::subrule::name(std::string const & str)
```

Выполняет присваивание name_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 526–529

```
528 Записывает в name_ значение str
```

<a id="sym-1753804"></a>

## boost::spirit::repository::qi::subrule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 540 · function

```
bool boost::spirit::repository::qi::subrule::parse(Iterator & first,Iterator const & last,subrule_context<Group,Attributes,Locals> & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 540–546

```
544 Возвращает context.group.template parse_subrule_id<ID_>( first, last, context, skipper, attr)
```

<a id="sym-1753805"></a>

## boost::spirit::repository::qi::subrule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 550 · function

```
bool boost::spirit::repository::qi::subrule::parse(Iterator &,Iterator const &,Context &,Skipper const &,Attribute &) const
```

AST · строки 550–560

```
556 Вызывает BOOST_SPIRIT_ASSERT_FAIL(Iterator , subrule_used_outside_subrule_group, (id_type))
559 Возвращает false
```

<a id="sym-1753806"></a>

## boost::spirit::repository::qi::subrule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 566 · function

```
bool boost::spirit::repository::qi::subrule::parse(Iterator & first,Iterator const & last,subrule_context<Group,Attributes,Locals> & context,Skipper const & skipper,Attribute & attr,Params const & params) const
```

AST · строки 566–573

```
571 Возвращает context.group.template parse_subrule_id<ID_>( first, last, context, skipper, attr, params)
```

<a id="sym-1753807"></a>

## boost::spirit::repository::qi::subrule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 578 · function

```
bool boost::spirit::repository::qi::subrule::parse(Iterator &,Iterator const &,Context &,Skipper const &,Attribute &,Params const &) const
```

AST · строки 578–589

```
585 Вызывает BOOST_SPIRIT_ASSERT_FAIL(Iterator , subrule_used_outside_subrule_group, (id_type))
588 Возвращает false
```

<a id="sym-1753808"></a>

## boost::spirit::repository::qi::subrule::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 592 · function

```
info boost::spirit::repository::qi::subrule::what(Context &) const
```

Возвращает результат info с аргументами name_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает info(name_)
```

<a id="sym-1753809"></a>

## boost::spirit::repository::qi::subrule::get_parameterized_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/nonterminal/subrule.hpp, строка 598 · function

```
this_type const & boost::spirit::repository::qi::subrule::get_parameterized_subject() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 598–598

```
598 Возвращает *this
```

<a id="sym-1753810"></a>

## boost::spirit::repository::qi::detail::parse_dispatcher::parse_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 45 · function

```
boost::spirit::repository::qi::detail::parse_dispatcher::parse_dispatcher(const Elements & elements,Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Flags & flags,Counters & counters,attr_reference attr)
```

AST · строки 45–51

```
47 Инициализирует — : elements(elements), first(first), last(last) , context(context), skipper(skipper) , flags(flags),counters(counters), attr(attr)
51 Пустое тело функции.
```

<a id="sym-1753811"></a>

## boost::spirit::repository::qi::detail::parse_dispatcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 53 · function

```
bool boost::spirit::repository::qi::detail::parse_dispatcher::operator ()(T & idx) const
```

AST с фрагментами · строки 53–56

```
55 Возвращает call(idx,typename traits::not_is_unused<Attribute>::type())
```

<a id="sym-1753812"></a>

## boost::spirit::repository::qi::detail::parse_dispatcher::call_subject_unused

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 59 · function

```
bool boost::spirit::repository::qi::detail::parse_dispatcher::call_subject_unused(Subject const & subject,Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Index &) const
```

AST · строки 59–74

```
64 Объявляет — Iterator save = first;
65 Объявляет — skipper_keyword_marker<Skipper,NoCasePass> marked_skipper(skipper,flags[Index::value],counters[Index::value]);
68 Если (subject.parse(first,last,context,marked_skipper,unused))
70   Возвращает true
72 Записывает в first значение save
73 Возвращает false
```

<a id="sym-1753813"></a>

## boost::spirit::repository::qi::detail::parse_dispatcher::call_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 78 · function

```
bool boost::spirit::repository::qi::detail::parse_dispatcher::call_subject(Subject const & subject,Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Index &) const
```

AST · строки 78–95

```
84 Объявляет — Iterator save = first;
85 Объявляет — skipper_keyword_marker<Skipper,NoCasePass> marked_skipper(skipper,flags[Index::value],counters[Index::value]);
87 Объявляет — typename fusion::result_of::at_c<typename remove_reference<Attribute>::type, Index::value>::type attr_ = fusion::at_c<Index::value>(attr);
89 Если (subject.parse(first,last,context,marked_skipper,attr_))
91   Возвращает true
93 Записывает в first значение save
94 Возвращает false
```

<a id="sym-1753814"></a>

## boost::spirit::repository::qi::detail::parse_dispatcher::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 102 · function

```
bool boost::spirit::repository::qi::detail::parse_dispatcher::call(T & idx,mpl::false_) const
```

AST · строки 102–113

```
104 Операция — typedef typename mpl::at<Elements,T>::type ElementType;
105 Если ( (!is_distinct<ElementType>::value) || skipper.parse(first,last,unused,unused,unused) )
109   Вызывает spirit::qi::skip_over(first, last, skipper)
110   Возвращает call_subject_unused(fusion::at_c<T::value>(elements), first, last, context, skipper, idx )
112 Возвращает false
```

<a id="sym-1753815"></a>

## boost::spirit::repository::qi::detail::parse_dispatcher::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 115 · function

```
bool boost::spirit::repository::qi::detail::parse_dispatcher::call(T & idx,mpl::true_) const
```

AST · строки 115–124

```
116 Операция — typedef typename mpl::at<Elements,T>::type ElementType;
117 Если ( (!is_distinct<ElementType>::value) || skipper.parse(first,last,unused,unused,unused) )
121   Возвращает call_subject(fusion::at_c<T::value>(elements), first, last, context, skipper, idx)
123 Возвращает false
```

<a id="sym-1753816"></a>

## boost::spirit::repository::qi::detail::string_keywords::build_char_type_sequence::element_char_type::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 181 · prototype

```
result<element_char_type (Element)>::type boost::spirit::repository::qi::detail::string_keywords::build_char_type_sequence::element_char_type::operator ()(Element &&) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1753817"></a>

## boost::spirit::repository::qi::detail::string_keywords::no_case_filter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 241 · function

```
char_type boost::spirit::repository::qi::detail::string_keywords::no_case_filter::operator ()(char_type ch) const
```

AST · строки 241–244

```
243 Возвращает static_cast<char_type>(CharEncoding::tolower(ch))
```

<a id="sym-1753818"></a>

## boost::spirit::repository::qi::detail::string_keywords::build_case_type_sequence::element_case_type::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 283 · prototype

```
result<element_case_type (Element)>::type boost::spirit::repository::qi::detail::string_keywords::build_case_type_sequence::element_case_type::operator ()(Element &&) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1753819"></a>

## boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::keyword_entry_adder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 369 · function

```
boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::keyword_entry_adder(shared_ptr<keywords_type> lookup,FlagsType & flags,Elements & elements)
```

AST · строки 369–373

```
369 Инициализирует — : lookup(lookup) ,flags(flags) ,elements(elements)
373 Пустое тело функции.
```

<a id="sym-1753820"></a>

## boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 376 · function

```
int boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::operator ()(const T & index) const
```

AST · строки 376–379

```
378 Возвращает call(fusion::at_c<T::value>(elements),index)
```

<a id="sym-1753821"></a>

## boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 382 · function

```
int boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::call(const spirit::qi::action<T,Action> & parser,const Position position) const
```

AST · строки 382–394

```
386 Вызывает lookup->add( traits::get_begin<char_type>(get_string(parser.subject.keyword)), traits::get_end<char_type>(get_string(parser.subject.keyword)), position )
392 Записывает в flags[Position::value] значение parser.subject.iter.flag_init()
393 Возвращает 0
```

<a id="sym-1753822"></a>

## boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 397 · function

```
int boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::call(const T & parser,const Position position) const
```

AST · строки 397–408

```
400 Вызывает lookup->add( traits::get_begin<char_type>(get_string(parser.keyword)), traits::get_end<char_type>(get_string(parser.keyword)), position )
406 Записывает в flags[Position::value] значение parser.iter.flag_init()
407 Возвращает 0
```

<a id="sym-1753823"></a>

## boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 411 · function

```
int boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::call(const spirit::qi::hold_directive<T> & parser,const Position position) const
```

AST · строки 411–422

```
414 Вызывает lookup->add( traits::get_begin<char_type>(get_string(parser.subject.keyword)), traits::get_end<char_type>(get_string(parser.subject.keyword)), position )
420 Записывает в flags[Position::value] значение parser.subject.iter.flag_init()
421 Возвращает 0
```

<a id="sym-1753824"></a>

## boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 426 · function

```
const String boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::get_string(const boost::spirit::qi::literal_string<String,no_attribute> & parser) const
```

AST · строки 426–429

```
428 Возвращает parser.str
```

<a id="sym-1753825"></a>

## boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::get_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 433 · function

```
const typename boost::spirit::qi::no_case_literal_string<String,no_attribute>::string_type & boost::spirit::repository::qi::detail::string_keywords::keyword_entry_adder::get_string(const boost::spirit::qi::no_case_literal_string<String,no_attribute> & parser) const
```

AST · строки 433–436

```
435 Возвращает parser.str_lo
```

<a id="sym-1753826"></a>

## boost::spirit::repository::qi::detail::string_keywords::string_keywords

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 445 · function

```
boost::spirit::repository::qi::detail::string_keywords::string_keywords(Elements & elements,FlagsType & flags_init)
```

AST · строки 445–452

```
445 Инициализирует — : lookup(new keywords_type())
448 Объявляет — IndexList indexes;
449 Объявляет — keyword_entry_adder f1(lookup,flags_init,elements);
450 Вызывает fusion::for_each(indexes,f1)
```

<a id="sym-1753827"></a>

## boost::spirit::repository::qi::detail::string_keywords::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 454 · function

```
bool boost::spirit::repository::qi::detail::string_keywords::parse(Iterator & first,const Iterator & last,const ParseVisitor & parse_visitor,const Skipper &) const
```

AST · строки 454–469

```
460 Если (parser_index_type* val_ptr = lookup->find(first,last,first_pass_filter_type()))
463   Если (!apply_visitor(parse_visitor,*val_ptr))
464     Возвращает false
466   Возвращает true
468 Возвращает false
```

<a id="sym-1753828"></a>

## boost::spirit::repository::qi::detail::string_keywords::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 472 · function

```
bool boost::spirit::repository::qi::detail::string_keywords::parse(Iterator & first,const Iterator & last,const ParseVisitor & parse_visitor,const NoCaseParseVisitor & no_case_parse_visitor,const Skipper &) const
```

AST · строки 472–499

```
479 Объявляет — Iterator saved_first = first;
480 Если (parser_index_type* val_ptr = lookup->find(first,last,first_pass_filter_type()))
483   Если (!apply_visitor(parse_visitor,*val_ptr))
484     Возвращает false
486   Возвращает true
489 Если (parser_index_type* val_ptr = lookup->find(saved_first,last,nc_filter()))
492   Записывает в first значение saved_first
493   Если (!apply_visitor(no_case_parse_visitor,*val_ptr))
494     Возвращает false
496   Возвращает true
498 Возвращает false
```

<a id="sym-1753829"></a>

## boost::spirit::repository::qi::detail::empty_keywords_list::empty_keywords_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 509 · function

```
boost::spirit::repository::qi::detail::empty_keywords_list::empty_keywords_list()
```

AST · строки 509–510

```
510 Пустое тело функции.
```

<a id="sym-1753830"></a>

## boost::spirit::repository::qi::detail::empty_keywords_list::empty_keywords_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 512 · function

```
boost::spirit::repository::qi::detail::empty_keywords_list::empty_keywords_list(const Elements &)
```

AST · строки 512–513

```
513 Пустое тело функции.
```

<a id="sym-1753831"></a>

## boost::spirit::repository::qi::detail::empty_keywords_list::empty_keywords_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 516 · function

```
boost::spirit::repository::qi::detail::empty_keywords_list::empty_keywords_list(const Elements &,const FlagsInit &)
```

AST · строки 516–517

```
517 Пустое тело функции.
```

<a id="sym-1753832"></a>

## boost::spirit::repository::qi::detail::empty_keywords_list::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 520 · function

```
bool boost::spirit::repository::qi::detail::empty_keywords_list::parse(Iterator &,const Iterator &,const ParseVisitor &,const NoCaseParseVisitor &,const Skipper &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 520–528

```
527 Возвращает false
```

<a id="sym-1753833"></a>

## boost::spirit::repository::qi::detail::empty_keywords_list::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 531 · function

```
bool boost::spirit::repository::qi::detail::empty_keywords_list::parse(Iterator &,const Iterator &,const ParseVisitor &,const Skipper &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 531–538

```
537 Возвращает false
```

<a id="sym-1753834"></a>

## boost::spirit::repository::qi::detail::empty_keywords_list::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 541 · function

```
bool boost::spirit::repository::qi::detail::empty_keywords_list::parse(ParseFunction &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 541–544

```
543 Возвращает false
```

<a id="sym-1753835"></a>

## boost::spirit::repository::qi::detail::complex_keywords::flag_init_value_setter::flag_init_value_setter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 556 · function

```
boost::spirit::repository::qi::detail::complex_keywords::flag_init_value_setter::flag_init_value_setter(Elements & elements,FlagsType & flags)
```

AST · строки 556–559

```
557 Инициализирует — :flags(flags) ,elements(elements)
559 Пустое тело функции.
```

<a id="sym-1753836"></a>

## boost::spirit::repository::qi::detail::complex_keywords::flag_init_value_setter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 562 · function

```
int boost::spirit::repository::qi::detail::complex_keywords::flag_init_value_setter::operator ()(const T & index) const
```

AST · строки 562–565

```
564 Возвращает call(fusion::at_c<T::value>(elements),index)
```

<a id="sym-1753837"></a>

## boost::spirit::repository::qi::detail::complex_keywords::flag_init_value_setter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 568 · function

```
int boost::spirit::repository::qi::detail::complex_keywords::flag_init_value_setter::call(const spirit::qi::action<T,Action> & parser,const Position) const
```

AST · строки 568–573

```
571 Записывает в flags[Position::value] значение parser.subject.iter.flag_init()
572 Возвращает 0
```

<a id="sym-1753838"></a>

## boost::spirit::repository::qi::detail::complex_keywords::flag_init_value_setter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 576 · function

```
int boost::spirit::repository::qi::detail::complex_keywords::flag_init_value_setter::call(const T & parser,const Position) const
```

AST · строки 576–581

```
579 Записывает в flags[Position::value] значение parser.iter.flag_init()
580 Возвращает 0
```

<a id="sym-1753839"></a>

## boost::spirit::repository::qi::detail::complex_keywords::flag_init_value_setter::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 584 · function

```
int boost::spirit::repository::qi::detail::complex_keywords::flag_init_value_setter::call(const spirit::qi::hold_directive<T> & parser,const Position) const
```

AST · строки 584–589

```
587 Записывает в flags[Position::value] значение parser.subject.iter.flag_init()
588 Возвращает 0
```

<a id="sym-1753840"></a>

## boost::spirit::repository::qi::detail::complex_keywords::complex_keywords

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 596 · function

```
boost::spirit::repository::qi::detail::complex_keywords::complex_keywords(Elements & elements,Flags & flags)
```

AST · строки 596–600

```
598 Объявляет — flag_init_value_setter<Flags,Elements> flag_initializer(elements,flags);
599 Вызывает fusion::for_each(complex_keywords_inst,flag_initializer)
```

<a id="sym-1753841"></a>

## boost::spirit::repository::qi::detail::complex_keywords::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 603 · function

```
bool boost::spirit::repository::qi::detail::complex_keywords::parse(ParseFunction & function) const
```

Возвращает результат fusion::any с аргументами complex_keywords_inst,function. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–606

```
605 Возвращает fusion::any(complex_keywords_inst,function)
```

<a id="sym-1753842"></a>

## boost::spirit::repository::qi::detail::register_successful_parse::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 615 · function

```
bool boost::spirit::repository::qi::detail::register_successful_parse::call(Subject const & subject,bool & flag,int & counter)
```

Возвращает результат subject.iter.register_successful_parse с аргументами flag,counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает subject.iter.register_successful_parse(flag,counter)
```

<a id="sym-1753843"></a>

## boost::spirit::repository::qi::detail::register_successful_parse::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 620 · function

```
bool boost::spirit::repository::qi::detail::register_successful_parse::call(spirit::qi::action<Subject,Action> const & subject,bool & flag,int & counter)
```

Возвращает результат subject.subject.iter.register_successful_parse с аргументами flag,counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–623

```
622 Возвращает subject.subject.iter.register_successful_parse(flag,counter)
```

<a id="sym-1753844"></a>

## boost::spirit::repository::qi::detail::register_successful_parse::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 625 · function

```
bool boost::spirit::repository::qi::detail::register_successful_parse::call(spirit::qi::hold_directive<Subject> const & subject,bool & flag,int & counter)
```

Возвращает результат subject.subject.iter.register_successful_parse с аргументами flag,counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–628

```
627 Возвращает subject.subject.iter.register_successful_parse(flag,counter)
```

<a id="sym-1753845"></a>

## boost::spirit::repository::qi::detail::extract_keyword::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 636 · function

```
Subject const & boost::spirit::repository::qi::detail::extract_keyword::call(Subject const & subject)
```

Границы Ctags · строки 636–639

```
638 Возвращает subject
```

<a id="sym-1753846"></a>

## boost::spirit::repository::qi::detail::extract_keyword::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 641 · function

```
Subject const & boost::spirit::repository::qi::detail::extract_keyword::call(spirit::qi::action<Subject,Action> const & subject)
```

Границы Ctags · строки 641–644

```
643 Возвращает subject.subject
```

<a id="sym-1753847"></a>

## boost::spirit::repository::qi::detail::extract_keyword::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 646 · function

```
Subject const & boost::spirit::repository::qi::detail::extract_keyword::call(spirit::qi::hold_directive<Subject> const & subject)
```

Границы Ctags · строки 646–649

```
648 Возвращает subject.subject
```

<a id="sym-1753848"></a>

## boost::spirit::repository::qi::detail::complex_kwd_function::complex_kwd_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 662 · function

```
boost::spirit::repository::qi::detail::complex_kwd_function::complex_kwd_function(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,ParseDispatcher & dispatcher)
```

AST · строки 662–671

```
665 Инициализирует — : first(first) , last(last) , context(context) , skipper(skipper) , dispatcher(dispatcher)
670 Пустое тело функции.
```

<a id="sym-1753849"></a>

## boost::spirit::repository::qi::detail::complex_kwd_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/detail/keywords.hpp, строка 674 · function

```
bool boost::spirit::repository::qi::detail::complex_kwd_function::operator ()(Component const & component)
```

AST · строки 674–699

```
676 Объявляет — Iterator save = first;
677 Если ( extract_keyword::call( fusion::at_c< Component::value ,typename ParseDispatcher::elements_type >(dispatcher.elements) ) .keyword.parse( first ,last ,context ,skipper ,unused) )
692   Если (!dispatcher(component))
693     Записывает в first значение save
694     Возвращает false
696   Возвращает true
698 Возвращает false
```

<a id="sym-1753850"></a>

## boost::spirit::repository::qi::keywords::keywords

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/keywords.hpp, строка 206 · function

```
boost::spirit::repository::qi::keywords::keywords(Elements const & elements_)
```

AST · строки 206–211

```
206 Инициализирует — : elements(elements_) , string_keywords_inst(elements,flags_init) , complex_keywords_inst(elements,flags_init)
210 Пустое тело функции.
```

<a id="sym-1753851"></a>

## boost::spirit::repository::qi::keywords::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/keywords.hpp, строка 215 · function

```
bool boost::spirit::repository::qi::keywords::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_) const
```

AST с фрагментами · строки 215–225

```
222 Возвращает parse_impl(first, last, context, skipper, attr_, typename string_keywords_type::requires_one_pass() )
```

<a id="sym-1753852"></a>

## boost::spirit::repository::qi::keywords::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/keywords.hpp, строка 229 · function

```
bool boost::spirit::repository::qi::keywords::parse_impl(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_,mpl::true_) const
```

AST с фрагментами · строки 229–297

```
235 Объявляет — typename traits::wrap_if_not_tuple<Attribute>::type attr(attr_);
237 Объявляет — flags_type flags(flags_init);
240 Объявляет — counters_type counters;
241 Вызывает counters.assign(0)
243 Операция — typedef repository::qi::detail::parse_dispatcher<Elements,Iterator, Context, Skipper , flags_type, counters_type , typename traits::wrap_if_not_tuple<Attribute>::type , mpl::false_ > parser_visitor_type;
248 Объявляет — parser_visitor_type parse_visitor(elements, first, last , context, skipper, flags , counters, attr);
252 Операция — typedef repository::qi::detail::complex_kwd_function< parser_visitor_type > complex_kwd_function_type;
254 Объявляет — complex_kwd_function_type complex_function(first,last,context,skipper,parse_visitor);
267 Цикл — for(;;)
270   Вызывает spirit::qi::skip_over(first, last, skipper)
271   Объявляет — Iterator save = first;
272   Если (string_keywords_inst.parse(first, last,parse_visitor,skipper))
274     Записывает в save значение first
276   Иначе
278     Записывает в first значение save
279     Если (!complex_keywords_inst.parse(complex_function))
281       Записывает в first значение save
283       Цикл — for(typename flags_type::size_type i = 0, size = flags.size(); i < size; ++i)
285         Если (!flags[i])
287           Возвращает false
290       Возвращает true
292     Иначе
293       Записывает в save значение first
296 Вызывает BOOST_UNREACHABLE_RETURN(false)
```

<a id="sym-1753853"></a>

## boost::spirit::repository::qi::keywords::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/keywords.hpp, строка 302 · function

```
bool boost::spirit::repository::qi::keywords::parse_impl(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr_,mpl::false_) const
```

AST с фрагментами · строки 302–380

```
308 Объявляет — typename traits::wrap_if_not_tuple<Attribute>::type attr(attr_);
310 Объявляет — flags_type flags(flags_init);
313 Объявляет — counters_type counters;
314 Вызывает counters.assign(0)
316 Операция — typedef detail::parse_dispatcher<Elements, Iterator, Context, Skipper , flags_type, counters_type , typename traits::wrap_if_not_tuple<Attribute>::type , mpl::false_> parser_visitor_type;
321 Операция — typedef detail::parse_dispatcher<Elements, Iterator, Context, Skipper , flags_type, counters_type , typename traits::wrap_if_not_tuple<Attribute>::type , mpl::true_> no_case_parser_visitor_type;
327 Объявляет — parser_visitor_type parse_visitor(elements,first,last ,context,skipper,flags,counters,attr);
329 Объявляет — no_case_parser_visitor_type no_case_parse_visitor(elements,first,last ,context,skipper,flags,counters,attr);
332 Операция — typedef repository::qi::detail::complex_kwd_function< parser_visitor_type > complex_kwd_function_type;
334 Объявляет — complex_kwd_function_type complex_function(first,last,context,skipper,parse_visitor);
348 Цикл — for(;;)
350   Вызывает spirit::qi::skip_over(first, last, skipper)
351   Объявляет — Iterator save = first;
353   Если (string_keywords_inst.parse(first,last,parse_visitor,no_case_parse_visitor,skipper))
355     Записывает в save значение first
357   Иначе
358     Записывает в first значение save
360     Если (!complex_keywords_inst.parse(complex_function))
362       Записывает в first значение save
364       Цикл — for(typename flags_type::size_type i = 0, size = flags.size(); i < size; ++i)
366         Если (!flags[i])
368           Возвращает false
371       Возвращает true
373     Иначе
375       Записывает в save значение first
379 Вызывает BOOST_UNREACHABLE_RETURN(false)
```

<a id="sym-1753854"></a>

## boost::spirit::repository::qi::keywords::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/keywords.hpp, строка 383 · function

```
info boost::spirit::repository::qi::keywords::what(Context & context) const
```

AST · строки 383–389

```
385 Объявляет — info result("keywords");
386 Вызывает fusion::for_each(elements, spirit::detail::what_function<Context>(result, context))
388 Возвращает result
```

<a id="sym-1753855"></a>

## boost::spirit::qi::make_composite::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/operator/keywords.hpp, строка 406 · function

```
result_type boost::spirit::qi::make_composite::operator ()(Elements ref,unused_type) const
```

Возвращает результат result_type с аргументами ref. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает result_type(ref)
```

<a id="sym-1753856"></a>

## boost::spirit::repository::qi::advance_parser::advance_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/advance.hpp, строка 50 · function

```
boost::spirit::repository::qi::advance_parser::advance_parser(Int dist)
```

AST · строки 50–52

```
51 Инициализирует — : dist(dist)
52 Пустое тело функции.
```

<a id="sym-1753857"></a>

## boost::spirit::repository::qi::advance_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/advance.hpp, строка 57 · function

```
bool boost::spirit::repository::qi::advance_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper &,Attribute &) const
```

AST · строки 57–69

```
63 Если (dist == Int(0))
63   Возвращает true
64 Если (dist < Int(1))
64   Возвращает false
66 Операция — typedef typename std::iterator_traits<Iterator>::iterator_category iterator_category;
68 Возвращает advance(first, last, iterator_category())
```

<a id="sym-1753858"></a>

## boost::spirit::repository::qi::advance_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/advance.hpp, строка 74 · function

```
boost::spirit::info boost::spirit::repository::qi::advance_parser::what(Context &) const
```

Возвращает результат boost::spirit::info с аргументами "advance". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает boost::spirit::info("advance")
```

<a id="sym-1753859"></a>

## boost::spirit::repository::qi::advance_parser::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/advance.hpp, строка 82 · function

```
bool boost::spirit::repository::qi::advance_parser::advance(Iterator & first,Iterator const & last,IteratorCategory) const
```

AST · строки 82–95

```
85 Объявляет — Int n = dist;
86 Объявляет — Iterator i = first;
87 Цикл с условием — while (n)
89   Если (i == last)
89     Возвращает false
90   Операция — ++i
91   Операция — --n
93 Записывает в first значение i
94 Возвращает true
```

<a id="sym-1753860"></a>

## boost::spirit::repository::qi::advance_parser::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/advance.hpp, строка 99 · function

```
bool boost::spirit::repository::qi::advance_parser::advance(Iterator & first,Iterator const & last,std::random_access_iterator_tag) const
```

AST · строки 99–106

```
102 Объявляет — Iterator const it = first + dist;
103 Если (it > last)
103   Возвращает false
104 Записывает в first значение it
105 Возвращает true
```

<a id="sym-1753861"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/advance.hpp, строка 124 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(Terminal const & term,unused_type) const
```

AST · строки 124–127

```
126 Возвращает result_type(fusion::at_c<0>(term.args))
```

<a id="sym-1753862"></a>

## boost::spirit::repository::qi::flush_multi_pass_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/flush_multi_pass.hpp, строка 58 · function

```
bool boost::spirit::repository::qi::flush_multi_pass_parser::parse(Iterator & first,Iterator const & last,Context & context,Skipper const & skipper,Attribute & attr) const
```

AST · строки 58–64

```
62 Вызывает spirit::traits::clear_queue(first, traits::clear_mode::clear_always)
63 Возвращает true
```

<a id="sym-1753863"></a>

## boost::spirit::repository::qi::flush_multi_pass_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/flush_multi_pass.hpp, строка 67 · function

```
info boost::spirit::repository::qi::flush_multi_pass_parser::what(Context const & ctx) const
```

Возвращает результат info с аргументами "flush_multi_pass". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает info("flush_multi_pass")
```

<a id="sym-1753864"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/flush_multi_pass.hpp, строка 85 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает result_type()
```

<a id="sym-1753865"></a>

## boost::spirit::repository::qi::iter_pos_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/iter_pos.hpp, строка 47 · function

```
bool boost::spirit::repository::qi::iter_pos_parser::parse(Iterator & first,Iterator const & last,Context &,Skipper const & skipper,Attribute & attr) const
```

AST · строки 47–53

```
50 Вызывает boost::spirit::qi::skip_over(first, last, skipper)
51 Вызывает boost::spirit::traits::assign_to(first, attr)
52 Возвращает true
```

<a id="sym-1753866"></a>

## boost::spirit::repository::qi::iter_pos_parser::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/iter_pos.hpp, строка 58 · function

```
boost::spirit::info boost::spirit::repository::qi::iter_pos_parser::what(Context &) const
```

Возвращает результат boost::spirit::info с аргументами "iter_pos". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает boost::spirit::info("iter_pos")
```

<a id="sym-1753867"></a>

## boost::spirit::qi::make_primitive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/qi/primitive/iter_pos.hpp, строка 76 · function

```
result_type boost::spirit::qi::make_primitive::operator ()(unused_type,unused_type) const
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает result_type()
```

<a id="sym-1753868"></a>

## boost::spirit::repository::subrule_context::subrule_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/support/subrule_context.hpp, строка 31 · function

```
boost::spirit::repository::subrule_context::subrule_context(Group const & group,typename Attributes::car_type attribute)
```

AST · строки 31–36

```
34 Инициализирует — : base_type(attribute), group(group)
35 Пустое тело функции.
```

<a id="sym-1753869"></a>

## boost::spirit::repository::subrule_context::subrule_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/support/subrule_context.hpp, строка 39 · function

```
boost::spirit::repository::subrule_context::subrule_context(Group const & group,typename Attributes::car_type attribute,Args const & args,Context & caller_context)
```

AST · строки 39–46

```
44 Инициализирует — : base_type(attribute, args, caller_context), group(group)
45 Пустое тело функции.
```

<a id="sym-1753870"></a>

## boost::spirit::repository::subrule_context::subrule_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/repository/home/support/subrule_context.hpp, строка 48 · function

```
boost::spirit::repository::subrule_context::subrule_context(Group const & group,Attributes const & attributes)
```

AST · строки 48–51

```
49 Инициализирует — : base_type(attributes), group(group)
50 Пустое тело функции.
```

<a id="sym-1753871"></a>

## boost::stacktrace::detail::is_abs_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 33 · function

```
bool boost::stacktrace::detail::is_abs_path(const char * path)
```

AST · строки 33–37

```
34 Возвращает *path != '\0' && ( *path == ':' || *path == '/' || is_abs_path(path + 1) )
```

<a id="sym-1753872"></a>

## boost::stacktrace::detail::addr2line_pipe::addr2line_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 46 · function

```
boost::stacktrace::detail::addr2line_pipe::addr2line_pipe(const char * flag,const char * exec_path,const char * addr)
```

AST · строки 46–100

```
47 Инициализирует — : p(0) , pid(0)
50 Объявляет — int pdes[2];
51 Ветка препроцессора — #ifdef BOOST_STACKTRACE_ADDR2LINE_LOCATION
52   Объявляет — char prog_name[] = BOOST_STRINGIZE( BOOST_STACKTRACE_ADDR2LINE_LOCATION );
53   Ветка препроцессора — #if !defined(BOOST_NO_CXX11_CONSTEXPR) && !defined(BOOST_NO_CXX11_STATIC_ASSERT)
54     Операция — static_assert( boost::stacktrace::detail::is_abs_path( BOOST_STRINGIZE( BOOST_STACKTRACE_ADDR2LINE_LOCATION ) ), "BOOST_STACKTRACE_ADDR2LINE_LOCATION must be an absolute path" );
60   Ветка препроцессора — #else
61     Объявляет — char prog_name[] = "/usr/bin/addr2line";
64 Объявляет — char* argp[] = { prog_name, const_cast<char*>(flag), const_cast<char*>(exec_path), const_cast<char*>(addr), 0 };
72 Если (::pipe(pdes) < 0)
73   Завершает вызов без значения
76 Записывает в pid значение ::fork()
77 Выбор ветви — switch (pid)
78   Ветка -1
80     Вызывает ::close(pdes[0])
81     Вызывает ::close(pdes[1])
82     Завершает вызов без значения
84   Ветка 0
86     Вызывает ::close(STDERR_FILENO)
87     Вызывает ::close(pdes[0])
88     Если (pdes[1] != STDOUT_FILENO)
89       Вызывает ::dup2(pdes[1], STDOUT_FILENO)
94     Вызывает ::execv(prog_name, argp)
95     Вызывает ::_exit(127)
98 Записывает в p значение ::fdopen(pdes[0], "r")
99 Вызывает ::close(pdes[1])
```

<a id="sym-1753873"></a>

## boost::stacktrace::detail::addr2line_pipe::operator ::FILE*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 102 · function

```
boost::stacktrace::detail::addr2line_pipe::operator ::FILE*() const
```

Границы Ctags · строки 102–104

```
103 Возвращает p
```

<a id="sym-1753874"></a>

## boost::stacktrace::detail::addr2line_pipe::~addr2line_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 106 · function

```
boost::stacktrace::detail::addr2line_pipe::~addr2line_pipe()
```

AST · строки 106–113

```
107 Если (p)
108   Вызывает ::fclose(p)
109   Объявляет — int pstat = 0;
110   Вызывает ::kill(pid, SIGKILL)
111   Вызывает ::waitpid(pid, &pstat, 0)
```

<a id="sym-1753875"></a>

## boost::stacktrace::detail::addr2line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 116 · function

```
std::string boost::stacktrace::detail::addr2line(const char * flag,const void * addr)
```

AST · строки 116–160

```
117 Объявляет — std::string res;
119 Объявляет — boost::stacktrace::detail::location_from_symbol loc(addr);
122 Если (!loc.empty() && std::strchr(loc.name(), '/') != nullptr)
123   Записывает в res значение loc.name()
124 Иначе
125   Вызывает res.resize(16)
126   Объявляет — ssize_t rlin_size = ::readlink("/proc/self/exe", &res[0], res.size() - 1);
127   Цикл с условием — while (rlin_size == static_cast<ssize_t>(res.size() - 1))
128     Вызывает res.resize(res.size() * 4)
129     Записывает в rlin_size значение ::readlink("/proc/self/exe", &res[0], res.size() - 1)
131   Если (rlin_size == -1)
132     Вызывает res.clear()
133     Возвращает res
135   Вызывает res.resize(static_cast<std::size_t>(rlin_size))
138 Объявляет — addr2line_pipe p(flag, res.c_str(), to_hex_array(addr).data());
139 Вызывает res.clear()
141 Если (!p)
142   Возвращает res
145 Объявляет — char data[32];
146 Цикл с условием — while (!::feof(p))
147   Если (::fgets(data, sizeof(data), p))
148     Обновляет res операцией += с data
149   Иначе
150     Выходит из ближайшего цикла или switch — break;
155 Цикл с условием — while (!res.empty() && (res[res.size() - 1] == '\n' || res[res.size() - 1] == '\r'))
156   Вызывает res.erase(res.size() - 1)
159 Возвращает res
```

<a id="sym-1753876"></a>

## boost::stacktrace::detail::source_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 162 · function

```
std::string boost::stacktrace::detail::source_location(const void * addr,bool position_independent)
```

AST · строки 162–174

```
163 Объявляет — uintptr_t addr_base = 0;
164 Если (position_independent)
165   Записывает в addr_base значение boost::stacktrace::detail::get_own_proc_addr_base(addr)
167 Объявляет — const void* offset = reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(addr) - addr_base);
168 Объявляет — std::string source_line = boost::stacktrace::detail::addr2line("-Cpe", reinterpret_cast<const void*>(offset));
169 Если (source_line.empty() || source_line[0] == '?')
170   Возвращает ""
173 Возвращает source_line
```

<a id="sym-1753877"></a>

## boost::stacktrace::detail::to_string_using_addr2line::prepare_function_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 178 · function

```
void boost::stacktrace::detail::to_string_using_addr2line::prepare_function_name(const void * addr)
```

AST · строки 178–180

```
179 Записывает в res значение boost::stacktrace::frame(addr).name()
```

<a id="sym-1753878"></a>

## boost::stacktrace::detail::to_string_using_addr2line::prepare_source_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 182 · function

```
bool boost::stacktrace::detail::to_string_using_addr2line::prepare_source_location(const void * addr)
```

AST · строки 182–203

```
191 Объявляет — std::string source_line = boost::stacktrace::detail::source_location(addr, false);
192 Если (source_line.empty())
193   Записывает в source_line значение boost::stacktrace::detail::source_location(addr, true)
196 Если (!source_line.empty())
197   Обновляет res операцией += с " at "
198   Обновляет res операцией += с source_line
199   Возвращает true
202 Возвращает false
```

<a id="sym-1753879"></a>

## boost::stacktrace::detail::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 209 · function

```
std::string boost::stacktrace::detail::name(const void * addr,bool position_independent)
```

AST · строки 209–224

```
210 Объявляет — uintptr_t addr_base = 0;
211 Если (position_independent)
212   Записывает в addr_base значение boost::stacktrace::detail::get_own_proc_addr_base(addr)
214 Объявляет — const void* offset = reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(addr) - addr_base);
215 Объявляет — std::string res = boost::stacktrace::detail::addr2line("-fe", offset);
216 Записывает в res значение res.substr(0, res.find_last_of('\n'))
217 Записывает в res значение boost::core::demangle(res.c_str())
219 Если (res == "??")
220   Вызывает res.clear()
223 Возвращает res
```

<a id="sym-1753880"></a>

## boost::stacktrace::detail::name_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 226 · function

```
std::string boost::stacktrace::detail::name_impl(const void * addr)
```

AST · строки 226–233

```
227 Объявляет — std::string res = boost::stacktrace::detail::name(addr, false);
228 Если (res.empty())
229   Записывает в res значение boost::stacktrace::detail::name(addr, true)
232 Возвращает res
```

<a id="sym-1753881"></a>

## boost::stacktrace::detail::source_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 235 · function

```
std::string boost::stacktrace::detail::source_file(const void * addr,bool position_independent)
```

AST · строки 235–249

```
236 Объявляет — std::string res;
237 Объявляет — uintptr_t addr_base = 0;
238 Если (position_independent)
239   Записывает в addr_base значение boost::stacktrace::detail::get_own_proc_addr_base(addr)
241 Объявляет — const void* offset = reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(addr) - addr_base);
242 Записывает в res значение boost::stacktrace::detail::addr2line("-e", offset)
243 Записывает в res значение res.substr(0, res.find_last_of(':'))
244 Если (res == "??")
245   Вызывает res.clear()
248 Возвращает res
```

<a id="sym-1753882"></a>

## boost::stacktrace::detail::source_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 251 · function

```
std::size_t boost::stacktrace::detail::source_line(const void * addr,bool position_independent)
```

AST · строки 251–270

```
252 Объявляет — std::size_t line_num = 0;
253 Объявляет — uintptr_t addr_base = 0;
254 Если (position_independent)
255   Записывает в addr_base значение boost::stacktrace::detail::get_own_proc_addr_base(addr)
257 Объявляет — const void* offset = reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(addr) - addr_base);
258 Объявляет — std::string res = boost::stacktrace::detail::addr2line("-e", offset);
259 Объявляет — const std::size_t last = res.find_last_of(':');
260 Если (last == std::string::npos)
261   Возвращает 0
263 Записывает в res значение res.substr(last + 1)
265 Если (!boost::stacktrace::detail::try_dec_convert(res.c_str(), line_num))
266   Возвращает 0
269 Возвращает line_num
```

<a id="sym-1753883"></a>

## boost::stacktrace::frame::source_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 275 · function

```
std::string boost::stacktrace::frame::source_file() const
```

AST · строки 275–282

```
276 Объявляет — std::string res = boost::stacktrace::detail::source_file(addr_, false);
277 Если (res.empty())
278   Записывает в res значение boost::stacktrace::detail::source_file(addr_, true)
281 Возвращает res
```

<a id="sym-1753884"></a>

## boost::stacktrace::frame::source_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr2line_impls.hpp, строка 284 · function

```
std::size_t boost::stacktrace::frame::source_line() const
```

AST · строки 284–291

```
285 Объявляет — std::size_t line_num = boost::stacktrace::detail::source_line(addr_, false);
286 Если (line_num == 0)
287   Записывает в line_num значение boost::stacktrace::detail::source_line(addr_, true)
290 Возвращает line_num
```

<a id="sym-1753885"></a>

## boost::stacktrace::detail::mapping_entry_t::contains_addr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr_base.hpp, строка 27 · function

```
bool boost::stacktrace::detail::mapping_entry_t::contains_addr(const void * addr) const
```

AST · строки 27–30

```
28 Объявляет — uintptr_t addr_uint = reinterpret_cast<uintptr_t>(addr);
29 Возвращает addr_uint >= start && addr_uint < end
```

<a id="sym-1753886"></a>

## boost::stacktrace::detail::hex_str_to_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr_base.hpp, строка 33 · function

```
uintptr_t boost::stacktrace::detail::hex_str_to_int(const std::string & str)
```

AST · строки 33–43

```
34 Объявляет — uintptr_t out;
35 Объявляет — std::stringstream ss;
36 Операция — ss << std::hex << str
37 Операция — ss >> out
38 Если (ss.eof() && !ss.fail())
39   Возвращает out
40 Иначе
41   Выбрасывает исключение — throw std::invalid_argument(std::string("can't convert '") + str + "' to hex");
```

<a id="sym-1753887"></a>

## boost::stacktrace::detail::parse_proc_maps_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr_base.hpp, строка 51 · function

```
mapping_entry_t boost::stacktrace::detail::parse_proc_maps_line(const std::string & line)
```

AST · строки 51–74

```
52 Объявляет — std::string mapping_range_str, permissions_str, offset_from_base_str;
53 Объявляет — std::istringstream line_stream(line);
54 Если (!std::getline(line_stream, mapping_range_str, ' ') || !std::getline(line_stream, permissions_str, ' ') || !std::getline(line_stream, offset_from_base_str, ' '))
57   Возвращает mapping_entry_t{}
59 Объявляет — std::string mapping_start_str, mapping_end_str;
60 Объявляет — std::istringstream mapping_range_stream(mapping_range_str);
61 Если (!std::getline(mapping_range_stream, mapping_start_str, '-') || !std::getline(mapping_range_stream, mapping_end_str))
63   Возвращает mapping_entry_t{}
65 Объявляет — mapping_entry_t mapping{};
66 Защищённый блок — try
67   Записывает в mapping.start значение hex_str_to_int(mapping_start_str)
68   Записывает в mapping.end значение hex_str_to_int(mapping_end_str)
69   Записывает в mapping.offset_from_base значение hex_str_to_int(offset_from_base_str)
70   Возвращает mapping
71   Обработчик исключения — catch(std::invalid_argument& e)
72     Возвращает mapping_entry_t{}
```

<a id="sym-1753888"></a>

## boost::stacktrace::detail::get_own_proc_addr_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr_base.hpp, строка 76 · function

```
uintptr_t boost::stacktrace::detail::get_own_proc_addr_base(const void * addr)
```

AST · строки 76–85

```
77 Объявляет — std::ifstream maps_file("/proc/self/maps");
78 Цикл — for (std::string line; std::getline(maps_file, line); )
79   Объявляет — const mapping_entry_t mapping = parse_proc_maps_line(line);
80   Если (mapping.contains_addr(addr))
81     Возвращает mapping.start - mapping.offset_from_base
84 Возвращает 0
```

<a id="sym-1753889"></a>

## boost::stacktrace::detail::get_own_proc_addr_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/addr_base_msvc.hpp, строка 31 · function

```
std::uintptr_t boost::stacktrace::detail::get_own_proc_addr_base(const void * addr)
```

AST · строки 31–68

```
34 Объявляет — HMODULE modules_stack[1024];
35 Объявляет — std::unique_ptr<HMODULE[]> modules_allocated;
36 Объявляет — HMODULE* modules = modules_stack;
38 Объявляет — DWORD needed_bytes = 0;
39 Объявляет — std::uintptr_t addr_base = 0;
41 Объявляет — HANDLE process_handle = GetCurrentProcess();
42 Объявляет — auto enum_process_is_ok = EnumProcessModules(process_handle, modules, sizeof(modules), &needed_bytes);
45 Если (!enum_process_is_ok && GetLastError() == ERROR_INSUFFICIENT_BUFFER)
46   Вызывает modules_allocated.reset(new HMODULE[needed_bytes / sizeof(HMODULE)])
47   Записывает в modules значение modules_allocated.get()
48   Записывает в enum_process_is_ok значение EnumProcessModules(process_handle, modules, needed_bytes, &needed_bytes)
51 Если (enum_process_is_ok)
52   Цикл — for (std::size_t i = 0; i < (needed_bytes / sizeof(HMODULE)); ++i)
53     Объявляет — MODULEINFO module_info;
56     Если (GetModuleInformation(process_handle, modules[i], &module_info, sizeof(module_info)) && module_info.lpBaseOfDll <= addr && addr < LPBYTE(module_info.lpBaseOfDll) + module_info.SizeOfImage)
59       Записывает в addr_base значение reinterpret_cast<std::uintptr_t>(module_info.lpBaseOfDll)
60       Выходит из ближайшего цикла или switch — break;
65 Вызывает CloseHandle(process_handle)
67 Возвращает addr_base
```

<a id="sym-1753890"></a>

## boost::stacktrace::detail::this_thread_frames::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/collect_msvc.ipp, строка 21 · function

```
std::size_t boost::stacktrace::detail::this_thread_frames::collect(native_frame_ptr_t * out_frames,std::size_t max_frames_count,std::size_t skip)
```

AST · строки 21–28

```
22 Возвращает boost::winapi::RtlCaptureStackBackTrace( static_cast<boost::winapi::ULONG_>(skip), static_cast<boost::winapi::ULONG_>(max_frames_count), const_cast<boost::winapi::PVOID_*>(out_frames), 0 )
```

<a id="sym-1753891"></a>

## boost::stacktrace::detail::this_thread_frames::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/collect_noop.ipp, строка 19 · function

```
std::size_t boost::stacktrace::detail::this_thread_frames::collect(native_frame_ptr_t *,std::size_t,std::size_t)
```

AST · строки 19–21

```
20 Возвращает 0
```

<a id="sym-1753892"></a>

## boost::stacktrace::detail::unwind_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/collect_unwind.ipp, строка 45 · function

```
_Unwind_Reason_Code boost::stacktrace::detail::unwind_callback(::_Unwind_Context * context,void * arg)
```

AST · строки 45–63

```
48 Объявляет — unwind_state* const state = static_cast<unwind_state*>(arg);
49 Если (state->frames_to_skip)
50   Операция — --state->frames_to_skip
51   Возвращает _Unwind_GetIP(context) ? ::_URC_NO_REASON : ::_URC_END_OF_STACK
54 Записывает в *state->current значение reinterpret_cast<native_frame_ptr_t>( _Unwind_GetIP(context) )
58 Операция — ++state->current
59 Если (!*(state->current - 1) || state->current == state->end)
60   Возвращает ::_URC_END_OF_STACK
62 Возвращает ::_URC_NO_REASON
```

<a id="sym-1753893"></a>

## boost::stacktrace::detail::this_thread_frames::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/collect_unwind.ipp, строка 66 · function

```
std::size_t boost::stacktrace::detail::this_thread_frames::collect(native_frame_ptr_t * out_frames,std::size_t max_frames_count,std::size_t skip)
```

AST · строки 66–99

```
67 Объявляет — std::size_t frames_count = 0;
68 Если (!max_frames_count)
69   Возвращает frames_count
71 Обновляет skip операцией += с 1
73 Ветка препроцессора — #if defined(BOOST_STACKTRACE_USE_LIBC_BACKTRACE_FUNCTION)
76   Записывает в frames_count значение static_cast<size_t>(::backtrace(const_cast<void **>(out_frames), static_cast<int>(max_frames_count)))
80   Если (frames_count && skip)
81     Если (skip >= frames_count)
82       Записывает в frames_count значение 0
83     Иначе
84       Вызывает std::copy(out_frames + skip, out_frames + frames_count, out_frames)
85       Обновляет frames_count операцией -= с skip
88   Ветка препроцессора — #else
89     Объявляет — boost::stacktrace::detail::unwind_state state = { skip, out_frames, out_frames + max_frames_count };
90     Вызывает ::_Unwind_Backtrace(&boost::stacktrace::detail::unwind_callback, &state)
91     Записывает в frames_count значение static_cast<std::size_t>(state.current - out_frames)
94 Если (frames_count && out_frames[frames_count - 1] == 0)
95   Операция — -- frames_count
98 Возвращает frames_count
```

<a id="sym-1753894"></a>

## boost::stacktrace::frame::frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 48 · function

```
boost::stacktrace::frame::frame()
```

AST · строки 48–50

```
49 Инициализирует — : addr_(0)
50 Пустое тело функции.
```

<a id="sym-1753895"></a>

## boost::stacktrace::frame::frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 59 · prototype

```
boost::stacktrace::frame::frame(const frame &)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1753896"></a>

## boost::stacktrace::frame::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 67 · prototype

```
frame & boost::stacktrace::frame::operator =(const frame &)
```

Явное объявление · строки 67–67

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1753897"></a>

## boost::stacktrace::frame::frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 76 · function

```
boost::stacktrace::frame::frame(native_frame_ptr_t addr)
```

AST · строки 76–78

```
77 Инициализирует — : addr_(addr)
78 Пустое тело функции.
```

<a id="sym-1753898"></a>

## boost::stacktrace::frame::frame

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 87 · function

```
boost::stacktrace::frame::frame(T * function_addr)
```

AST · строки 87–89

```
88 Инициализирует — : addr_(boost::stacktrace::detail::void_ptr_cast<native_frame_ptr_t>(function_addr))
89 Пустое тело функции.
```

<a id="sym-1753899"></a>

## boost::stacktrace::frame::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 97 · prototype

```
BOOST_STACKTRACE_FUNCTION std::string boost::stacktrace::frame::name() const
```

Комментарий исходника

```
@returns Name of the frame (function name in a human readable form).

@b Complexity: unknown (lots of platform specific work).

@b Async-Handler-Safety: Unsafe.
@throws std::bad_alloc if not enough memory to construct resulting string.
```

<a id="sym-1753900"></a>

## boost::stacktrace::frame::address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 105 · function

```
native_frame_ptr_t boost::stacktrace::frame::address() const
```

AST · строки 105–107

```
106 Возвращает addr_
```

<a id="sym-1753901"></a>

## boost::stacktrace::frame::source_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 116 · prototype

```
BOOST_STACKTRACE_FUNCTION std::string boost::stacktrace::frame::source_file() const
```

Комментарий исходника

```
@returns Path to the source file, were the function of the frame is defined. Returns empty string
if this->source_line() == 0.
@throws std::bad_alloc if not enough memory to construct resulting string.

@b Complexity: unknown (lots of platform specific work).

@b Async-Handler-Safety: Unsafe.
```

<a id="sym-1753902"></a>

## boost::stacktrace::frame::source_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 124 · prototype

```
BOOST_STACKTRACE_FUNCTION std::size_t boost::stacktrace::frame::source_line() const
```

Комментарий исходника

```
@returns Code line in the source file, were the function of the frame is defined.
@throws std::bad_alloc if not enough memory to construct string for internal needs.

@b Complexity: unknown (lots of platform specific work).

@b Async-Handler-Safety: Unsafe.
```

<a id="sym-1753903"></a>

## boost::stacktrace::frame::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 132 · function

```
boost::stacktrace::frame::operator bool() const
```

Границы Ctags · строки 132–132

```
132 Возвращает !empty()
```

<a id="sym-1753904"></a>

## boost::stacktrace::frame::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 140 · function

```
bool boost::stacktrace::frame::empty() const
```

AST · строки 140–140

```
140 Возвращает !address()
```

<a id="sym-1753905"></a>

## boost::stacktrace::detail::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_decl.hpp, строка 145 · prototype

```
BOOST_STACKTRACE_FUNCTION std::string boost::stacktrace::detail::to_string(const frame * frames,std::size_t size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 473](symbols-1755.md#sym-1754036)

<a id="sym-1753906"></a>

## boost::stacktrace::detail::com_holder::com_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 72 · function

```
boost::stacktrace::detail::com_holder::com_holder()
```

AST · строки 72–74

```
73 Инициализирует — : holder_(0)
74 Пустое тело функции.
```

<a id="sym-1753907"></a>

## boost::stacktrace::detail::com_holder::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 76 · function

```
T * boost::stacktrace::detail::com_holder::operator ->() const
```

AST · строки 76–78

```
77 Возвращает holder_
```

<a id="sym-1753908"></a>

## boost::stacktrace::detail::com_holder::to_void_ptr_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 80 · function

```
void ** boost::stacktrace::detail::com_holder::to_void_ptr_ptr()
```

AST · строки 80–82

```
81 Возвращает reinterpret_cast<void**>(&holder_)
```

<a id="sym-1753909"></a>

## boost::stacktrace::detail::com_holder::is_inited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 84 · function

```
bool boost::stacktrace::detail::com_holder::is_inited() const
```

AST · строки 84–86

```
85 Возвращает !!holder_
```

<a id="sym-1753910"></a>

## boost::stacktrace::detail::com_holder::~com_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 88 · function

```
boost::stacktrace::detail::com_holder::~com_holder()
```

AST · строки 88–92

```
89 Если (holder_)
90   Вызывает holder_->Release()
```

<a id="sym-1753911"></a>

## boost::stacktrace::detail::mingw_demangling_workaround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 96 · function

```
std::string boost::stacktrace::detail::mingw_demangling_workaround(const std::string & s)
```

AST · строки 96–110

```
97 Ветка препроцессора — #ifdef BOOST_GCC
98   Если (s.empty())
99     Возвращает s
102   Если (s[0] != '_')
103     Возвращает boost::core::demangle(('_' + s).c_str())
106   Возвращает boost::core::demangle(s.c_str())
107   Ветка препроцессора — #else
108     Возвращает s
```

<a id="sym-1753912"></a>

## boost::stacktrace::detail::trim_right_zeroes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 112 · function

```
void boost::stacktrace::detail::trim_right_zeroes(std::string & s)
```

AST · строки 112–121

```
114 Цикл с условием — while (!s.empty())
115   Объявляет — const std::size_t last = static_cast<std::size_t>(s.size() - 1);
116   Если (s[last] != '\0')
117     Выходит из ближайшего цикла или switch — break;
119   Вызывает s.resize(last)
```

<a id="sym-1753913"></a>

## boost::stacktrace::detail::debugging_symbols::try_init_com

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 124 · function

```
void boost::stacktrace::detail::debugging_symbols::try_init_com(com_holder<::IDebugSymbols> & idebug)
```

AST · строки 124–154

```
125 Объявляет — com_holder< ::IDebugClient> iclient;
126 Если (S_OK != ::DebugCreate(__uuidof(IDebugClient), iclient.to_void_ptr_ptr()))
127   Завершает вызов без значения
130 Объявляет — com_holder< ::IDebugControl> icontrol;
131 Объявляет — const bool res0 = (S_OK == iclient->QueryInterface( __uuidof(IDebugControl), icontrol.to_void_ptr_ptr() ));
135 Если (!res0)
136   Завершает вызов без значения
139 Объявляет — const bool res1 = (S_OK == iclient->AttachProcess( 0, ::GetCurrentProcessId(), DEBUG_ATTACH_NONINVASIVE | DEBUG_ATTACH_NONINVASIVE_NO_SUSPEND ));
144 Если (!res1)
145   Завершает вызов без значения
148 Если (S_OK != icontrol->WaitForEvent(DEBUG_WAIT_DEFAULT, INFINITE))
149   Завершает вызов без значения
153 Вызывает iclient->QueryInterface(__uuidof(IDebugSymbols), idebug.to_void_ptr_ptr())
```

<a id="sym-1753914"></a>

## boost::stacktrace::detail::debugging_symbols::get_mutex_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 157 · function

```
std::mutex & boost::stacktrace::detail::debugging_symbols::get_mutex_inst()
```

Границы Ctags · строки 157–160

```
158 Объявляет — static std::mutex m;
159 Возвращает m
```

<a id="sym-1753915"></a>

## boost::stacktrace::detail::debugging_symbols::get_static_debug_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 162 · function

```
com_holder<::IDebugSymbols> & boost::stacktrace::detail::debugging_symbols::get_static_debug_inst()
```

Границы Ctags · строки 162–172

```
165 Объявляет — static com_holder< ::IDebugSymbols> idebug;
167 Если (!idebug.is_inited())
168   Вызывает try_init_com(idebug)
171 Возвращает idebug
```

<a id="sym-1753916"></a>

## boost::stacktrace::detail::debugging_symbols::debugging_symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 177 · function

```
boost::stacktrace::detail::debugging_symbols::debugging_symbols()
```

AST · строки 177–180

```
178 Инициализирует — : guard_( get_mutex_inst() ) , idebug_( get_static_debug_inst() )
180 Пустое тело функции.
```

<a id="sym-1753917"></a>

## boost::stacktrace::detail::debugging_symbols::get_thread_local_debug_inst

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 187 · function

```
com_holder<::IDebugSymbols> & boost::stacktrace::detail::debugging_symbols::get_thread_local_debug_inst()
```

Границы Ctags · строки 187–197

```
190 Объявляет — static thread_local com_holder< ::IDebugSymbols> idebug;
192 Если (!idebug.is_inited())
193   Вызывает try_init_com(idebug)
196 Возвращает idebug
```

<a id="sym-1753918"></a>

## boost::stacktrace::detail::debugging_symbols::debugging_symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 201 · function

```
boost::stacktrace::detail::debugging_symbols::debugging_symbols()
```

AST · строки 201–203

```
202 Инициализирует — : idebug_( get_thread_local_debug_inst() )
203 Пустое тело функции.
```

<a id="sym-1753919"></a>

## boost::stacktrace::detail::debugging_symbols::is_inited

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 207 · function

```
bool boost::stacktrace::detail::debugging_symbols::is_inited() const
```

Возвращает результат idebug_.is_inited без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–209

```
208 Возвращает idebug_.is_inited()
```

<a id="sym-1753920"></a>

## boost::stacktrace::detail::debugging_symbols::get_name_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 211 · function

```
std::string boost::stacktrace::detail::debugging_symbols::get_name_impl(const void * addr,std::string * module_name=0) const
```

AST · строки 211–318

```
212 Объявляет — std::string result;
213 Если (!is_inited())
214   Возвращает result
216 Объявляет — const ULONG64 offset = reinterpret_cast<ULONG64>(addr);
218 Объявляет — char name[256];
219 Записывает в name[0] значение '\0'
220 Объявляет — ULONG size = 0;
221 Объявляет — bool res = (S_OK == idebug_->GetNameByOffset( offset, name, sizeof(name), &size, 0 ));
229 Если (!res && size != 0)
230   Вызывает result.resize(size)
231   Записывает в res значение (S_OK == idebug_->GetNameByOffset( offset, &result[0], static_cast<ULONG>(result.size()), &size, 0 ))
241   Вызывает result.resize(size - 1)
242 Иначе
242   Если (res)
243     Вызывает result.assign(name, size - 1)
246 Если (!res)
247   Вызывает result.clear()
248   Возвращает result
251 Объявляет — const std::size_t delimiter = result.find_first_of('!');
252 Если (module_name)
253   Записывает в *module_name значение result.substr(0, delimiter)
254   Если (!module_name->empty())
255     Объявляет — ULONG64 base = 0;
256     Записывает в res значение (S_OK == idebug_->GetModuleByOffset( offset, 0, nullptr, &base ))
263     Если (res)
264       Записывает в name[0] значение '\0'
265       Записывает в size значение 0
266       Записывает в res значение (S_OK == idebug_->GetModuleNames( DEBUG_ANY_ID, base, name, sizeof(name), &size, nullptr, 0, nullptr, nullptr, 0, nullptr ))
281     Если (!res && size != 0)
283       Объявляет — std::string module_path(size, char());
284       Записывает в res значение (S_OK == idebug_->GetModuleNames( DEBUG_ANY_ID, base, &module_path[0], static_cast<ULONG>(module_path.size()), &size, nullptr, 0, nullptr, nullptr, 0, nullptr ))
297       Если (res && size > 1)
298         Вызывает module_name->assign(module_path, size - 1)
301     Иначе
301       Если (res && size > 1)
302         Вызывает module_name->assign(name, size - 1)
307 Если (delimiter == std::string::npos)
309   Вызывает result.clear()
310   Возвращает result
313 Записывает в result значение mingw_demangling_workaround( result.substr(delimiter + 1) )
317 Возвращает result
```

<a id="sym-1753921"></a>

## boost::stacktrace::detail::debugging_symbols::get_line_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 320 · function

```
std::size_t boost::stacktrace::detail::debugging_symbols::get_line_impl(const void * addr) const
```

AST · строки 320–336

```
321 Объявляет — ULONG result = 0;
322 Если (!is_inited())
323   Возвращает result
326 Объявляет — const bool is_ok = (S_OK == idebug_->GetLineByOffset( reinterpret_cast<ULONG64>(addr), &result, 0, 0, 0, 0 ));
335 Возвращает (is_ok ? result : 0)
```

<a id="sym-1753922"></a>

## boost::stacktrace::detail::debugging_symbols::get_source_file_line_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 338 · function

```
std::pair<std::string,std::size_t> boost::stacktrace::detail::debugging_symbols::get_source_file_line_impl(const void * addr) const
```

AST · строки 338–386

```
339 Объявляет — std::pair<std::string, std::size_t> result;
340 Если (!is_inited())
341   Возвращает result
343 Объявляет — const ULONG64 offset = reinterpret_cast<ULONG64>(addr);
345 Объявляет — char name[256];
346 Записывает в name[0] значение 0
347 Объявляет — ULONG size = 0;
348 Объявляет — ULONG line_num = 0;
349 Объявляет — bool res = (S_OK == idebug_->GetLineByOffset( offset, &line_num, name, sizeof(name), &size, 0 ));
358 Если (res)
359   Записывает в result.first значение name
360   Записывает в result.second значение line_num
361   Возвращает result
364 Если (!res && size == 0)
365   Возвращает result
368 Вызывает result.first.resize(size)
369 Записывает в res значение (S_OK == idebug_->GetLineByOffset( offset, &line_num, &result.first[0], static_cast<ULONG>(result.first.size()), &size, 0 ))
377 Вызывает trim_right_zeroes(result.first)
378 Записывает в result.second значение line_num
380 Если (!res)
381   Вызывает result.first.clear()
382   Записывает в result.second значение 0
385 Возвращает result
```

<a id="sym-1753923"></a>

## boost::stacktrace::detail::debugging_symbols::to_string_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 388 · function

```
void boost::stacktrace::detail::debugging_symbols::to_string_impl(const void * addr,std::string & res) const
```

AST · строки 388–417

```
389 Если (!is_inited())
390   Завершает вызов без значения
393 Объявляет — std::string module_name;
394 Объявляет — std::string name = this->get_name_impl(addr, &module_name);
395 Если (!name.empty())
396   Обновляет res операцией += с name
397 Иначе
398   Ветка препроцессора — #ifdef BOOST_STACKTRACE_DISABLE_OFFSET_ADDR_BASE
399     Обновляет res операцией += с to_hex_array(addr).data()
400     Ветка препроцессора — #else
402       Объявляет — const uintptr_t base_addr = get_own_proc_addr_base(addr);
403       Обновляет res операцией += с to_hex_array(reinterpret_cast<uintptr_t>(addr) - base_addr).data()
407 Объявляет — std::pair<std::string, std::size_t> source_line = this->get_source_file_line_impl(addr);
408 Если (!source_line.first.empty() && source_line.second)
409   Обновляет res операцией += с " at "
410   Обновляет res операцией += с source_line.first
411   Обновляет res операцией += с ':'
412   Обновляет res операцией += с boost::stacktrace::detail::to_dec_array(source_line.second).data()
413 Иначе
413   Если (!module_name.empty())
414     Обновляет res операцией += с " in "
415     Обновляет res операцией += с module_name
```

<a id="sym-1753924"></a>

## boost::stacktrace::detail::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 420 · function

```
std::string boost::stacktrace::detail::to_string(const frame * frames,std::size_t size)
```

AST · строки 420–440

```
421 Объявляет — boost::stacktrace::detail::debugging_symbols idebug;
422 Если (!idebug.is_inited())
423   Возвращает std::string()
426 Объявляет — std::string res;
427 Вызывает res.reserve(64 * size)
428 Цикл — for (std::size_t i = 0; i < size; ++i)
429   Если (i < 10)
430     Обновляет res операцией += с ' '
432   Обновляет res операцией += с boost::stacktrace::detail::to_dec_array(i).data()
433   Обновляет res операцией += с '#'
434   Обновляет res операцией += с ' '
435   Вызывает idebug.to_string_impl(frames[i].address(), res)
436   Обновляет res операцией += с '\n'
439 Возвращает res
```

<a id="sym-1753925"></a>

## boost::stacktrace::frame::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 444 · function

```
std::string boost::stacktrace::frame::name() const
```

AST · строки 444–447

```
445 Объявляет — boost::stacktrace::detail::debugging_symbols idebug;
446 Возвращает idebug.get_name_impl(addr_)
```

<a id="sym-1753926"></a>

## boost::stacktrace::frame::source_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 450 · function

```
std::string boost::stacktrace::frame::source_file() const
```

AST · строки 450–453

```
451 Объявляет — boost::stacktrace::detail::debugging_symbols idebug;
452 Возвращает idebug.get_source_file_line_impl(addr_).first
```

<a id="sym-1753927"></a>

## boost::stacktrace::frame::source_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 455 · function

```
std::size_t boost::stacktrace::frame::source_line() const
```

AST · строки 455–458

```
456 Объявляет — boost::stacktrace::detail::debugging_symbols idebug;
457 Возвращает idebug.get_line_impl(addr_)
```

<a id="sym-1753928"></a>

## boost::stacktrace::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_msvc.ipp, строка 460 · function

```
std::string boost::stacktrace::to_string(const frame & f)
```

AST · строки 460–466

```
461 Объявляет — std::string res;
463 Объявляет — boost::stacktrace::detail::debugging_symbols idebug;
464 Вызывает idebug.to_string_impl(f.address(), res)
465 Возвращает res
```

<a id="sym-1753929"></a>

## boost::stacktrace::detail::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_noop.ipp, строка 19 · function

```
std::string boost::stacktrace::detail::to_string(const frame *,std::size_t)
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–21

```
20 Возвращает std::string()
```

<a id="sym-1753930"></a>

## boost::stacktrace::frame::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_noop.ipp, строка 25 · function

```
std::string boost::stacktrace::frame::name() const
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–27

```
26 Возвращает std::string()
```

<a id="sym-1753931"></a>

## boost::stacktrace::frame::source_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_noop.ipp, строка 29 · function

```
std::string boost::stacktrace::frame::source_file() const
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–31

```
30 Возвращает std::string()
```

<a id="sym-1753932"></a>

## boost::stacktrace::frame::source_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_noop.ipp, строка 33 · function

```
std::size_t boost::stacktrace::frame::source_line() const
```

AST · строки 33–35

```
34 Возвращает 0
```

<a id="sym-1753933"></a>

## boost::stacktrace::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_noop.ipp, строка 37 · function

```
std::string boost::stacktrace::to_string(const frame &)
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–39

```
38 Возвращает std::string()
```

<a id="sym-1753934"></a>

## boost::stacktrace::detail::to_string_impl_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_unwind.ipp, строка 38 · function

```
std::string boost::stacktrace::detail::to_string_impl_base::operator ()(boost::stacktrace::detail::native_frame_ptr_t addr)
```

AST · строки 38–63

```
39 Вызывает Base::res.clear()
40 Вызывает Base::prepare_function_name(addr)
41 Если (!Base::res.empty())
42   Записывает в Base::res значение boost::core::demangle(Base::res.c_str())
43 Иначе
44   Ветка препроцессора — #ifdef BOOST_STACKTRACE_DISABLE_OFFSET_ADDR_BASE
45     Записывает в Base::res значение to_hex_array(addr).data()
46     Ветка препроцессора — #else
47       Объявляет — const auto addr_base = boost::stacktrace::detail::get_own_proc_addr_base(addr);
48       Записывает в Base::res значение to_hex_array(reinterpret_cast<uintptr_t>(addr) - addr_base).data()
52 Если (Base::prepare_source_location(addr))
53   Возвращает Base::res
56 Объявляет — boost::stacktrace::detail::location_from_symbol loc(addr);
57 Если (!loc.empty())
58   Обновляет Base::res операцией += с " in "
59   Обновляет Base::res операцией += с loc.name()
62 Возвращает Base::res
```

<a id="sym-1753935"></a>

## boost::stacktrace::detail::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_unwind.ipp, строка 66 · function

```
std::string boost::stacktrace::detail::to_string(const frame * frames,std::size_t size)
```

AST · строки 66–87

```
67 Объявляет — std::string res;
68 Если (size == 0)
69   Возвращает res
71 Вызывает res.reserve(64 * size)
73 Объявляет — to_string_impl impl;
75 Цикл — for (std::size_t i = 0; i < size; ++i)
76   Если (i < 10)
77     Обновляет res операцией += с ' '
79   Обновляет res операцией += с boost::stacktrace::detail::to_dec_array(i).data()
80   Обновляет res операцией += с '#'
81   Обновляет res операцией += с ' '
82   Обновляет res операцией += с impl(frames[i].address())
83   Обновляет res операцией += с '\n'
86 Возвращает res
```

<a id="sym-1753936"></a>

## boost::stacktrace::frame::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_unwind.ipp, строка 93 · function

```
std::string boost::stacktrace::frame::name() const
```

AST · строки 93–106

```
94 Если (!addr_)
95   Возвращает std::string()
98 Ветка препроцессора — #if !defined(BOOST_WINDOWS) && !defined(__CYGWIN__)
99   Объявляет — boost::stacktrace::detail::Dl_info dli;
100   Объявляет — const bool dl_ok = !!boost::stacktrace::detail::dladdr(addr_, dli);
101   Если (dl_ok && dli.dli_sname)
102     Возвращает boost::core::demangle(dli.dli_sname)
105 Возвращает boost::stacktrace::detail::name_impl(addr_)
```

<a id="sym-1753937"></a>

## boost::stacktrace::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/frame_unwind.ipp, строка 108 · function

```
std::string boost::stacktrace::to_string(const frame & f)
```

AST · строки 108–115

```
109 Если (!f)
110   Возвращает std::string()
113 Объявляет — boost::stacktrace::detail::to_string_impl impl;
114 Возвращает impl(f.address())
```

<a id="sym-1753938"></a>

## boost::stacktrace::detail::libbacktrace_syminfo_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/libbacktrace_impls.hpp, строка 35 · function

```
void boost::stacktrace::detail::libbacktrace_syminfo_callback(void * data,uintptr_t,const char * symname,uintptr_t,uintptr_t)
```

AST · строки 35–40

```
36 Объявляет — pc_data& d = *static_cast<pc_data*>(data);
37 Если (d.function && symname)
38   Записывает в *d.function значение symname
```

<a id="sym-1753939"></a>

## boost::stacktrace::detail::libbacktrace_syminfo_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/libbacktrace_impls.hpp, строка 43 · function

```
void boost::stacktrace::detail::libbacktrace_syminfo_callback(void * data,uintptr_t pc,const char * symname,uintptr_t symval)
```

Передаёт управление boost::stacktrace::detail::libbacktrace_syminfo_callback с аргументами data, pc, symname, symval, 0. Сам вызов записан как отдельная инструкция.

AST · строки 43–45

```
44 Вызывает boost::stacktrace::detail::libbacktrace_syminfo_callback(data, pc, symname, symval, 0)
```

<a id="sym-1753940"></a>

## boost::stacktrace::detail::libbacktrace_full_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/libbacktrace_impls.hpp, строка 47 · function

```
int boost::stacktrace::detail::libbacktrace_full_callback(void * data,uintptr_t,const char * filename,int lineno,const char * function)
```

AST · строки 47–57

```
48 Объявляет — pc_data& d = *static_cast<pc_data*>(data);
49 Если (d.filename && filename)
50   Записывает в *d.filename значение filename
52 Если (d.function && function)
53   Записывает в *d.function значение function
55 Записывает в d.line значение static_cast<std::size_t>(lineno)
56 Возвращает 0
```

<a id="sym-1753941"></a>

## boost::stacktrace::detail::libbacktrace_error_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/libbacktrace_impls.hpp, строка 59 · function

```
void boost::stacktrace::detail::libbacktrace_error_callback(void *,const char *,int)
```

AST · строки 59–61

```
59 Пустое тело функции.
```

<a id="sym-1753942"></a>

## boost::stacktrace::detail::construct_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/libbacktrace_impls.hpp, строка 71 · function

```
BOOST_SYMBOL_VISIBLE::backtrace_state * boost::stacktrace::detail::construct_state(const program_location & prog_location)
```

AST · строки 71–115

```
88 Операция — #define BOOST_STACKTRACE_DETAIL_IS_MT 1
90 Ветка препроцессора — #if !defined(BOOST_HAS_THREADS)
91   Операция — # define BOOST_STACKTRACE_DETAIL_STORAGE static
92   Операция — # undef BOOST_STACKTRACE_DETAIL_IS_MT
93   Операция — # define BOOST_STACKTRACE_DETAIL_IS_MT 0
94   Ветка препроцессора — #elif defined(BOOST_STACKTRACE_BACKTRACE_FORCE_STATIC)
95     Операция — # define BOOST_STACKTRACE_DETAIL_STORAGE static
96     Ветка препроцессора — #elif !defined(BOOST_NO_CXX11_THREAD_LOCAL)
97       Операция — # define BOOST_STACKTRACE_DETAIL_STORAGE thread_local
98       Ветка препроцессора — #elif defined(__GNUC__) && !defined(__clang__)
99         Операция — # define BOOST_STACKTRACE_DETAIL_STORAGE static __thread
100         Ветка препроцессора — #else
101           Операция — # define BOOST_STACKTRACE_DETAIL_STORAGE /* just a local variable */
104 Объявляет — BOOST_STACKTRACE_DETAIL_STORAGE ::backtrace_state* state = ::backtrace_create_state( prog_location.name(), BOOST_STACKTRACE_DETAIL_IS_MT, boost::stacktrace::detail::libbacktrace_error_callback, 0 );
111 Операция — #undef BOOST_STACKTRACE_DETAIL_IS_MT
112 Операция — #undef BOOST_STACKTRACE_DETAIL_STORAGE
114 Возвращает state
```

<a id="sym-1753943"></a>

## boost::stacktrace::detail::to_string_using_backtrace::prepare_function_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/libbacktrace_impls.hpp, строка 124 · function

```
void boost::stacktrace::detail::to_string_using_backtrace::prepare_function_name(const void * addr)
```

AST · строки 124–144

```
125 Объявляет — boost::stacktrace::detail::pc_data data = {&res, &filename, 0};
126 Если (state)
127   Операция — ::backtrace_pcinfo( state, reinterpret_cast<uintptr_t>(addr), boost::stacktrace::detail::libbacktrace_full_callback, boost::stacktrace::detail::libbacktrace_error_callback, &data ) || ::backtrace_syminfo( state, reinterpret_cast<uintptr_t>(addr), boost::stacktrace::detail::libbacktrace_syminfo_callback, boost::stacktrace::detail::libbacktrace_error_callback, &data )
143 Записывает в line значение data.line
```

<a id="sym-1753944"></a>

## boost::stacktrace::detail::to_string_using_backtrace::prepare_source_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/libbacktrace_impls.hpp, строка 146 · function

```
bool boost::stacktrace::detail::to_string_using_backtrace::prepare_source_location(const void *)
```

AST · строки 146–156

```
147 Если (filename.empty() || !line)
148   Возвращает false
151 Обновляет res операцией += с " at "
152 Обновляет res операцией += с filename
153 Обновляет res операцией += с ':'
154 Обновляет res операцией += с boost::stacktrace::detail::to_dec_array(line).data()
155 Возвращает true
```

<a id="sym-1753945"></a>

## boost::stacktrace::detail::to_string_using_backtrace::to_string_using_backtrace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/libbacktrace_impls.hpp, строка 158 · function

```
boost::stacktrace::detail::to_string_using_backtrace::to_string_using_backtrace()
```

AST · строки 158–160

```
159 Записывает в state значение boost::stacktrace::detail::construct_state(prog_location)
```

<a id="sym-1753946"></a>

## boost::stacktrace::detail::name_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/libbacktrace_impls.hpp, строка 166 · function

```
std::string boost::stacktrace::detail::name_impl(const void * addr)
```

AST · строки 166–195

```
167 Объявляет — std::string res;
169 Объявляет — boost::stacktrace::detail::program_location prog_location;
170 Объявляет — ::backtrace_state* state = boost::stacktrace::detail::construct_state(prog_location);
172 Объявляет — boost::stacktrace::detail::pc_data data = {&res, 0, 0};
173 Если (state)
174   Операция — ::backtrace_pcinfo( state, reinterpret_cast<uintptr_t>(addr), boost::stacktrace::detail::libbacktrace_full_callback, boost::stacktrace::detail::libbacktrace_error_callback, &data ) || ::backtrace_syminfo( state, reinterpret_cast<uintptr_t>(addr), boost::stacktrace::detail::libbacktrace_syminfo_callback, boost::stacktrace::detail::libbacktrace_error_callback, &data )
190 Если (!res.empty())
191   Записывает в res значение boost::core::demangle(res.c_str())
194 Возвращает res
```

<a id="sym-1753947"></a>

## boost::stacktrace::frame::source_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/libbacktrace_impls.hpp, строка 199 · function

```
std::string boost::stacktrace::frame::source_file() const
```

AST · строки 199–221

```
200 Объявляет — std::string res;
202 Если (!addr_)
203   Возвращает res
206 Объявляет — boost::stacktrace::detail::program_location prog_location;
207 Объявляет — ::backtrace_state* state = boost::stacktrace::detail::construct_state(prog_location);
209 Объявляет — boost::stacktrace::detail::pc_data data = {0, &res, 0};
210 Если (state)
211   Вызывает ::backtrace_pcinfo( state, reinterpret_cast<uintptr_t>(addr_), boost::stacktrace::detail::libbacktrace_full_callback, boost::stacktrace::detail::libbacktrace_error_callback, &data )
220 Возвращает res
```

<a id="sym-1753948"></a>

## boost::stacktrace::frame::source_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/libbacktrace_impls.hpp, строка 223 · function

```
std::size_t boost::stacktrace::frame::source_line() const
```

AST · строки 223–243

```
224 Если (!addr_)
225   Возвращает 0
228 Объявляет — boost::stacktrace::detail::program_location prog_location;
229 Объявляет — ::backtrace_state* state = boost::stacktrace::detail::construct_state(prog_location);
231 Объявляет — boost::stacktrace::detail::pc_data data = {0, 0, 0};
232 Если (state)
233   Вызывает ::backtrace_pcinfo( state, reinterpret_cast<uintptr_t>(addr_), boost::stacktrace::detail::libbacktrace_full_callback, boost::stacktrace::detail::libbacktrace_error_callback, &data )
242 Возвращает data.line
```

<a id="sym-1753949"></a>

## boost::stacktrace::detail::dladdr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/location_from_symbol.hpp, строка 41 · function

```
int boost::stacktrace::detail::dladdr(const void * address_raw,Dl_info * info)
```

AST · строки 41–95

```
42 Объявляет — static constexpr std::size_t dl_buff_size = 0x1000;
44 Защищённый блок — try
45   Объявляет — std::vector<struct ld_info> pld_info_storage;
46   Вызывает pld_info_storage.resize( (dl_buff_size + sizeof(struct ld_info) - 1) / sizeof(struct ld_info) )
50   Если (loadquery(L_GETINFO, pld_info_storage.data(), dl_buff_size) == -1)
51     Возвращает 0
54   Объявляет — const auto* pld_info = pld_info_storage.data();
55   Объявляет — const char* const address = static_cast<const char*>(address_raw);
56   Цикл с условием — while (true)
57     Объявляет — const auto* const dataorg = static_cast<char*>(pld_info->ldinfo_dataorg);
58     Объявляет — const auto* const textorg = static_cast<char*>(pld_info->ldinfo_textorg);
59     Если ((address >= dataorg && address < dataorg + pld_info->ldinfo_datasize ) || (address >= textorg && address < textorg + pld_info->ldinfo_textsize ))
65       Объявляет — const auto size_filename = std::strlen(pld_info->ldinfo_filename);
66       Объявляет — const auto size_member = std::strlen(pld_info->ldinfo_filename + size_filename + 1);
70       Вызывает info->fname_storage.reserve(size_filename + (size_member ? size_member + 3 : 1))
71       Записывает в info->fname_storage значение pld_info->ldinfo_filename
72       Если (size_member)
73         Обновляет info->fname_storage операцией += с "("
74         Обновляет info->fname_storage операцией += с pld_info->ldinfo_filename + size_filename + 1
75         Обновляет info->fname_storage операцией += с ")"
78       Записывает в info->dli_fname значение info->fname_storage.c_str()
79       Возвращает 1
82     Если (!pld_info->ldinfo_next)
83       Выходит из ближайшего цикла или switch — break;
86     Записывает в pld_info значение reinterpret_cast<const struct ld_info *>( reinterpret_cast<const char*>(pld_info) + pld_info->ldinfo_next )
89   Операция — ;
90   Обработчик исключения — catch (...)
94 Возвращает 0
```

<a id="sym-1753950"></a>

## boost::stacktrace::detail::dladdr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/location_from_symbol.hpp, строка 105 · function

```
int boost::stacktrace::detail::dladdr(const void * addr,Dl_info & dli)
```

AST · строки 105–108

```
107 Возвращает ::dladdr(const_cast<void*>(addr), &dli)
```

<a id="sym-1753951"></a>

## boost::stacktrace::detail::location_from_symbol::location_from_symbol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/location_from_symbol.hpp, строка 121 · function

```
boost::stacktrace::detail::location_from_symbol::location_from_symbol(const void * addr)
```

AST · строки 121–127

```
122 Инициализирует — : dli_()
124 Если (!boost::stacktrace::detail::dladdr(addr, dli_))
125   Записывает в dli_.dli_fname значение 0
```

<a id="sym-1753952"></a>

## boost::stacktrace::detail::location_from_symbol::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/location_from_symbol.hpp, строка 129 · function

```
bool boost::stacktrace::detail::location_from_symbol::empty() const
```

Возвращает результат применения оператора ! к dli_.dli_fname.

AST · строки 129–131

```
130 Возвращает !dli_.dli_fname
```

<a id="sym-1753953"></a>

## boost::stacktrace::detail::location_from_symbol::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/location_from_symbol.hpp, строка 133 · function

```
const char * boost::stacktrace::detail::location_from_symbol::name() const
```

AST · строки 133–135

```
134 Возвращает dli_.dli_fname
```

<a id="sym-1753954"></a>

## boost::stacktrace::detail::program_location::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/location_from_symbol.hpp, строка 140 · function

```
const char * boost::stacktrace::detail::program_location::name() const
```

AST · строки 140–142

```
141 Возвращает 0
```

<a id="sym-1753955"></a>

## boost::stacktrace::detail::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/safe_dump_noop.ipp, строка 21 · function

```
std::size_t boost::stacktrace::detail::dump(void *,const native_frame_ptr_t *,std::size_t)
```

AST · строки 21–23

```
22 Возвращает 0
```

<a id="sym-1753956"></a>

## boost::stacktrace::detail::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/safe_dump_noop.ipp, строка 31 · function

```
std::size_t boost::stacktrace::detail::dump(const char *,const native_frame_ptr_t *,std::size_t)
```

AST · строки 31–33

```
32 Возвращает 0
```

<a id="sym-1753957"></a>

## boost::stacktrace::detail::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/safe_dump_posix.ipp, строка 24 · function

```
std::size_t boost::stacktrace::detail::dump(int fd,const native_frame_ptr_t * frames,std::size_t frames_count)
```

AST · строки 24–34

```
29 Если (::write(fd, frames, sizeof(native_frame_ptr_t) * frames_count) == -1)
30   Возвращает 0
33 Возвращает frames_count
```

<a id="sym-1753958"></a>

## boost::stacktrace::detail::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/safe_dump_posix.ipp, строка 36 · function

```
std::size_t boost::stacktrace::detail::dump(const char * file,const native_frame_ptr_t * frames,std::size_t frames_count)
```

AST с фрагментами · строки 36–55

```
37 Объявляет — const int fd = ::open( file, O_CREAT | O_WRONLY | O_TRUNC, #if defined(S_IWUSR) && defined(S_IRUSR) // Workarounds for some Android OSes S_IWUSR | S_IRUSR #elif defined(S_IWRITE) && defined(S_IREAD) S_IWRITE | S_IREAD #else 0 #endif );
48 Если (fd == -1)
49   Возвращает 0
52 Объявляет — const std::size_t size = boost::stacktrace::detail::dump(fd, frames, frames_count);
53 Вызывает ::close(fd)
54 Возвращает size
```

<a id="sym-1753959"></a>

## boost::stacktrace::detail::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/safe_dump_win.ipp, строка 26 · function

```
std::size_t boost::stacktrace::detail::dump(void *,const native_frame_ptr_t *,std::size_t)
```

AST · строки 26–39

```
27 Ветка препроцессора — #if 0 // This code potentially could cause deadlocks (according to the MSDN). Disabled
28   Объявляет — boost::winapi::DWORD_ written;
29   Объявляет — const boost::winapi::DWORD_ bytes_to_write = static_cast<boost::winapi::DWORD_>( sizeof(native_frame_ptr_t) * frames_count );
32   Если (!boost::winapi::WriteFile(fd, frames, bytes_to_write, &written, 0))
33     Возвращает 0
36   Возвращает frames_count
38 Возвращает 0
```

<a id="sym-1753960"></a>

## boost::stacktrace::detail::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/safe_dump_win.ipp, строка 41 · function

```
std::size_t boost::stacktrace::detail::dump(const char *,const native_frame_ptr_t *,std::size_t)
```

AST · строки 41–62

```
42 Ветка препроцессора — #if 0 // This code causing deadlocks on some platforms. Disabled
43   Объявляет — void* const fd = boost::winapi::CreateFileA( file, boost::winapi::GENERIC_WRITE_, 0, 0, boost::winapi::CREATE_ALWAYS_, boost::winapi::FILE_ATTRIBUTE_NORMAL_, 0 );
53   Если (fd == boost::winapi::invalid_handle_value)
54     Возвращает 0
57   Объявляет — const std::size_t size = boost::stacktrace::detail::dump(fd, frames, frames_count);
58   Вызывает boost::winapi::CloseHandle(fd)
59   Возвращает size
61 Возвращает 0
```

<a id="sym-1753961"></a>

## boost::stacktrace::detail::to_dec_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/to_dec_array.hpp, строка 21 · function

```
std::array<char,40> boost::stacktrace::detail::to_dec_array(std::size_t value)
```

AST · строки 21–42

```
22 Объявляет — std::array<char, 40> ret;
23 Если (!value)
24   Записывает в ret[0] значение '0'
25   Записывает в ret[1] значение '\0'
26   Возвращает ret
29 Объявляет — std::size_t digits = 0;
30 Цикл — for (std::size_t value_copy = value; value_copy; value_copy /= 10)
31   Операция — ++ digits
34 Цикл — for (std::size_t i = 1; i <= digits; ++i)
35   Записывает в ret[digits - i] значение static_cast<char>('0' + (value % 10))
36   Обновляет value операцией /= с 10
39 Записывает в ret[digits] значение '\0'
41 Возвращает ret
```

<a id="sym-1753962"></a>

## boost::stacktrace::detail::to_hex_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/to_hex_array.hpp, строка 23 · function

```
std::array<char,2+sizeof (void *)* 2+1> boost::stacktrace::detail::to_hex_array(T addr)
```

AST · строки 23–42

```
24 Объявляет — std::array<char, 2 + sizeof(void*) * 2 + 1> ret = {"0x"};
25 Записывает в ret.back() значение '\0'
26 Операция — static_assert(!std::is_pointer<T>::value, "");
28 Объявляет — const std::size_t s = sizeof(T);
30 Объявляет — char* out = ret.data() + s * 2 + 1;
32 Цикл — for (std::size_t i = 0; i < s; ++i)
33   Объявляет — const unsigned char tmp_addr = (addr & 0xFFu);
34   Записывает в *out значение to_hex_array_bytes[tmp_addr & 0xF]
35   Операция — -- out
36   Записывает в *out значение to_hex_array_bytes[tmp_addr >> 4]
37   Операция — -- out
38   Обновляет addr операцией >>= с 8
41 Возвращает ret
```

<a id="sym-1753963"></a>

## boost::stacktrace::detail::to_hex_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/to_hex_array.hpp, строка 44 · function

```
std::array<char,2+sizeof (void *)* 2+1> boost::stacktrace::detail::to_hex_array(const void * addr)
```

AST · строки 44–48

```
45 Возвращает to_hex_array( reinterpret_cast< std::make_unsigned<std::ptrdiff_t>::type >(addr) )
```

<a id="sym-1753964"></a>

## boost::stacktrace::detail::try_dec_convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/try_dec_convert.hpp, строка 20 · function

```
bool boost::stacktrace::detail::try_dec_convert(const char * s,std::size_t & res)
```

AST · строки 20–24

```
21 Объявляет — char* end_ptr = 0;
22 Записывает в res значение std::strtoul(s, &end_ptr, 10)
23 Возвращает *end_ptr == '\0'
```

<a id="sym-1753965"></a>

## boost::stacktrace::detail::to_string_using_nothing::prepare_function_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/unwind_base_impls.hpp, строка 22 · function

```
void boost::stacktrace::detail::to_string_using_nothing::prepare_function_name(const void * addr)
```

AST · строки 22–24

```
23 Записывает в res значение boost::stacktrace::frame(addr).name()
```

<a id="sym-1753966"></a>

## boost::stacktrace::detail::to_string_using_nothing::prepare_source_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/unwind_base_impls.hpp, строка 26 · function

```
bool boost::stacktrace::detail::to_string_using_nothing::prepare_source_location(const void *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–28

```
27 Возвращает false
```

<a id="sym-1753967"></a>

## boost::stacktrace::detail::name_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/unwind_base_impls.hpp, строка 34 · function

```
std::string boost::stacktrace::detail::name_impl(const void *)
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–36

```
35 Возвращает std::string()
```

<a id="sym-1753968"></a>

## boost::stacktrace::frame::source_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/unwind_base_impls.hpp, строка 40 · function

```
std::string boost::stacktrace::frame::source_file() const
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает std::string()
```

<a id="sym-1753969"></a>

## boost::stacktrace::frame::source_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/unwind_base_impls.hpp, строка 44 · function

```
std::size_t boost::stacktrace::frame::source_line() const
```

AST · строки 44–46

```
45 Возвращает 0
```

<a id="sym-1753970"></a>

## boost::stacktrace::detail::void_ptr_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/detail/void_ptr_cast.hpp, строка 27 · function

```
To boost::stacktrace::detail::void_ptr_cast(From * v)
```

AST · строки 27–39

```
28 Операция — static_assert( std::is_pointer<To>::value, "`void_ptr_cast` function must be used only for casting to or from void pointers." );
33 Операция — static_assert( sizeof(From*) == sizeof(To), "Pointer to function and pointer to object differ in size on your platform." );
38 Возвращает reinterpret_cast<To>(v)
```

<a id="sym-1753971"></a>

## boost_stacktrace_impl_return_nullptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/frame.hpp, строка 32 · function

```
BOOST_SYMBOL_EXPORT void * boost_stacktrace_impl_return_nullptr()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–32

```
32 Возвращает nullptr
```

<a id="sym-1753972"></a>

## boost::stacktrace::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/frame.hpp, строка 40 · function

```
bool boost::stacktrace::operator <(const frame & lhs,const frame & rhs)
```

AST · строки 40–40

```
40 Возвращает lhs.address() < rhs.address()
```

<a id="sym-1753973"></a>

## boost::stacktrace::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/frame.hpp, строка 41 · function

```
bool boost::stacktrace::operator >(const frame & lhs,const frame & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 41–41

```
41 Возвращает rhs < lhs
```

<a id="sym-1753974"></a>

## boost::stacktrace::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/frame.hpp, строка 42 · function

```
bool boost::stacktrace::operator <=(const frame & lhs,const frame & rhs)
```

AST · строки 42–42

```
42 Возвращает !(lhs > rhs)
```

<a id="sym-1753975"></a>

## boost::stacktrace::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/frame.hpp, строка 43 · function

```
bool boost::stacktrace::operator >=(const frame & lhs,const frame & rhs)
```

AST · строки 43–43

```
43 Возвращает !(lhs < rhs)
```

<a id="sym-1753976"></a>

## boost::stacktrace::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/frame.hpp, строка 44 · function

```
bool boost::stacktrace::operator ==(const frame & lhs,const frame & rhs)
```

AST · строки 44–44

```
44 Возвращает lhs.address() == rhs.address()
```

<a id="sym-1753977"></a>

## boost::stacktrace::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/frame.hpp, строка 45 · function

```
bool boost::stacktrace::operator !=(const frame & lhs,const frame & rhs)
```

AST · строки 45–45

```
45 Возвращает !(lhs == rhs)
```

<a id="sym-1753978"></a>

## boost::stacktrace::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/frame.hpp, строка 48 · function

```
std::size_t boost::stacktrace::hash_value(const frame & f)
```

AST · строки 48–50

```
49 Возвращает reinterpret_cast<std::size_t>(f.address())
```

<a id="sym-1753979"></a>

## boost::stacktrace::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/frame.hpp, строка 53 · prototype

```
BOOST_STACKTRACE_FUNCTION std::string boost::stacktrace::to_string(const frame & f)
```

Комментарий исходника

```
Outputs stacktrace::frame in a human readable format to string; unsafe to use in async handlers.
```

<a id="sym-1753980"></a>

## boost::stacktrace::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/frame.hpp, строка 57 · function

```
std::basic_ostream<CharT,TraitsT> & boost::stacktrace::operator <<(std::basic_ostream<CharT,TraitsT> & os,const frame & f)
```

Границы Ctags · строки 57–59

```
58 Возвращает os << boost::stacktrace::to_string(f)
```

<a id="sym-1753981"></a>

## boost::stacktrace::detail::from_dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 41 · prototype

```
BOOST_STACKTRACE_FUNCTION std::size_t boost::stacktrace::detail::from_dump(const char * filename,native_frame_ptr_t * out_frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1753982"></a>

## boost::stacktrace::detail::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 42 · prototype

```
BOOST_STACKTRACE_FUNCTION std::size_t boost::stacktrace::detail::dump(const char * file,const native_frame_ptr_t * frames,std::size_t frames_count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-1754.md#sym-1753987)

<a id="sym-1753983"></a>

## boost::stacktrace::detail::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 44 · prototype

```
BOOST_STACKTRACE_FUNCTION std::size_t boost::stacktrace::detail::dump(void * fd,const native_frame_ptr_t * frames,std::size_t frames_count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-1754.md#sym-1753987)

<a id="sym-1753984"></a>

## boost::stacktrace::detail::dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 47 · prototype

```
BOOST_STACKTRACE_FUNCTION std::size_t boost::stacktrace::detail::dump(int fd,const native_frame_ptr_t * frames,std::size_t frames_count)
```

Употребления имени в той же области · [строка 78](symbols-1754.md#sym-1753987)

Комментарий исходника

```
POSIX
```

<a id="sym-1753985"></a>

## boost::stacktrace::detail::this_thread_frames::collect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 52 · prototype

```
BOOST_NOINLINE BOOST_STACKTRACE_FUNCTION std::size_t boost::stacktrace::detail::this_thread_frames::collect(native_frame_ptr_t * out_frames,std::size_t max_frames_count,std::size_t skip)
```

Реализация для этой записи пока не установлена.

<a id="sym-1753986"></a>

## boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 54 · function

```
BOOST_NOINLINE std::size_t boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl(void * memory,std::size_t size,std::size_t skip)
```

Границы Ctags · строки 54–65

```
55 Объявляет — using boost::stacktrace::detail::native_frame_ptr_t;
57 Если (size < sizeof(native_frame_ptr_t))
58   Возвращает 0
61 Объявляет — native_frame_ptr_t* mem = static_cast<native_frame_ptr_t*>(memory);
62 Объявляет — const std::size_t frames_count = boost::stacktrace::detail::this_thread_frames::collect(mem, size / sizeof(native_frame_ptr_t) - 1, skip + 1);
63 Записывает в mem[frames_count] значение 0
64 Возвращает frames_count + 1
```

<a id="sym-1753987"></a>

## boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 68 · function

```
BOOST_NOINLINE std::size_t boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl(T file,std::size_t skip,std::size_t max_depth)
```

Границы Ctags · строки 68–79

```
69 Объявляет — using boost::stacktrace::detail::native_frame_ptr_t;
71 Объявляет — native_frame_ptr_t buffer[boost::stacktrace::detail::max_frames_dump + 1];
72 Если (max_depth > boost::stacktrace::detail::max_frames_dump)
73   Записывает в max_depth значение boost::stacktrace::detail::max_frames_dump
76 Объявляет — const std::size_t frames_count = boost::stacktrace::detail::this_thread_frames::collect(buffer, max_depth, skip + 1);
77 Записывает в buffer[frames_count] значение 0
78 Возвращает boost::stacktrace::detail::dump(file, buffer, frames_count + 1)
```

<a id="sym-1753988"></a>

## boost::stacktrace::safe_dump_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 96 · function

```
BOOST_FORCEINLINE std::size_t boost::stacktrace::safe_dump_to(void * memory,std::size_t size)
```

Возвращает результат boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl с аргументами memory, size, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–98

```
97 Возвращает boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl(memory, size, 0)
```

<a id="sym-1753989"></a>

## boost::stacktrace::safe_dump_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 113 · function

```
BOOST_FORCEINLINE std::size_t boost::stacktrace::safe_dump_to(std::size_t skip,void * memory,std::size_t size)
```

Возвращает результат boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl с аргументами memory, size, skip. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 113–115

```
114 Возвращает boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl(memory, size, skip)
```

<a id="sym-1753990"></a>

## boost::stacktrace::safe_dump_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 127 · function

```
BOOST_FORCEINLINE std::size_t boost::stacktrace::safe_dump_to(const char * file)
```

Возвращает результат boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl с аргументами file, 0, boost::stacktrace::detail::max_frames_dump. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 127–129

```
128 Возвращает boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl(file, 0, boost::stacktrace::detail::max_frames_dump)
```

<a id="sym-1753991"></a>

## boost::stacktrace::safe_dump_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 144 · function

```
BOOST_FORCEINLINE std::size_t boost::stacktrace::safe_dump_to(std::size_t skip,std::size_t max_depth,const char * file)
```

Возвращает результат boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl с аргументами file, skip, max_depth. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144–146

```
145 Возвращает boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl(file, skip, max_depth)
```

<a id="sym-1753992"></a>

## boost::stacktrace::safe_dump_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 159 · prototype

```
BOOST_FORCEINLINE std::size_t boost::stacktrace::safe_dump_to(platform_specific_descriptor fd)
```

Комментарий исходника

```
@brief Writes into the provided file descriptor the current function call sequence if such operation is async signal safe.

@b Complexity: O(N) where N is call sequence length, O(1) if BOOST_STACKTRACE_USE_NOOP is defined.

@b Async-Handler-Safety: \asyncsafe.

@returns Stored call sequence depth including terminating zero frame.

@param file File to store current function call sequence.
```

<a id="sym-1753993"></a>

## boost::stacktrace::safe_dump_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 174 · prototype

```
BOOST_FORCEINLINE std::size_t boost::stacktrace::safe_dump_to(std::size_t skip,std::size_t max_depth,platform_specific_descriptor fd)
```

Комментарий исходника

```
@brief Writes into the provided file descriptor the current function call sequence if such operation is async signal safe.

@b Complexity: O(N) where N is call sequence length, O(1) if BOOST_STACKTRACE_USE_NOOP is defined.

@b Async-Handler-Safety: \asyncsafe.

@returns Stored call sequence depth including terminating zero frame.

@param skip How many top calls to skip and do not store.

@param max_depth Max call sequence depth to collect.

@param file File to store current function call sequence.
```

<a id="sym-1753994"></a>

## boost::stacktrace::safe_dump_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 178 · function

```
BOOST_FORCEINLINE std::size_t boost::stacktrace::safe_dump_to(void * fd)
```

Возвращает результат boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl с аргументами fd, 0, boost::stacktrace::detail::max_frames_dump. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178–180

```
179 Возвращает boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl(fd, 0, boost::stacktrace::detail::max_frames_dump)
```

<a id="sym-1753995"></a>

## boost::stacktrace::safe_dump_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 182 · function

```
BOOST_FORCEINLINE std::size_t boost::stacktrace::safe_dump_to(std::size_t skip,std::size_t max_depth,void * fd)
```

Возвращает результат boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl с аргументами fd, skip, max_depth. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182–184

```
183 Возвращает boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl(fd, skip, max_depth)
```

<a id="sym-1753996"></a>

## boost::stacktrace::safe_dump_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 189 · function

```
BOOST_FORCEINLINE std::size_t boost::stacktrace::safe_dump_to(int fd)
```

Возвращает результат boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl с аргументами fd, 0, boost::stacktrace::detail::max_frames_dump. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 189–191

```
190 Возвращает boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl(fd, 0, boost::stacktrace::detail::max_frames_dump)
```

<a id="sym-1753997"></a>

## boost::stacktrace::safe_dump_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/safe_dump_to.hpp, строка 193 · function

```
BOOST_FORCEINLINE std::size_t boost::stacktrace::safe_dump_to(std::size_t skip,std::size_t max_depth,int fd)
```

Возвращает результат boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl с аргументами fd, skip, max_depth. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 193–195

```
194 Возвращает boost::stacktrace::detail::this_thread_frames::safe_dump_to_impl(fd, skip, max_depth)
```

<a id="sym-1753998"></a>

## boost_stacktrace_impl_current_exception_stacktrace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 40 · prototype

```
const char * boost_stacktrace_impl_current_exception_stacktrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-1753999"></a>

## boost_stacktrace_impl_ref_capture_stacktraces_at_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 41 · prototype

```
bool * boost_stacktrace_impl_ref_capture_stacktraces_at_throw()
```

Реализация для этой записи пока не установлена.

<a id="sym-1754000"></a>

## boost::stacktrace::impl::current_exception_stacktrace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 62 · prototype

```
BOOST_NOINLINE BOOST_SYMBOL_VISIBLE const char * boost::stacktrace::impl::current_exception_stacktrace()
```

Реализация для этой записи пока не установлена.

