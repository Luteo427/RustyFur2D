# Записи 1747001–1748000

[По модулям](README.md) · [Предыдущий том](symbols-1747.md) · [Следующий том](symbols-1749.md)

<a id="sym-1747001"></a>

## boost::spirit::sequential_or::sequential_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 51 · function

```
boost::spirit::sequential_or::sequential_or(A const & a,B const & b)
```

AST · строки 51–52

```
52 Инициализирует — : base_t(a, b)
52 Пустое тело функции.
```

<a id="sym-1747002"></a>

## boost::spirit::sequential_or::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 56 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::sequential_or::parse(ScannerT const & scan) const
```

AST · строки 56–83

```
58 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
59 Операция — typedef typename ScannerT::iterator_t iterator_t;
61 Объявляет — iterator_t save = scan.first;
62 Если (result_t ma = this->left().parse(scan))
64   Записывает в save значение scan.first
65   Если (result_t mb = this->right().parse(scan))
68     Вызывает scan.concat_match(ma, mb)
69     Возвращает ma
71   Иначе
74     Записывает в scan.first значение save
75     Возвращает ma
78 Записывает в scan.first значение save
82 Возвращает this->right().parse(scan)
```

<a id="sym-1747003"></a>

## boost::spirit::sequential_or_parser_gen::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 104 · function

```
sequential_or<typename as_parser<A>::type,typename as_parser<B>::type> boost::spirit::sequential_or_parser_gen::generate(A const & a,B const & b)
```

AST с фрагментами · строки 104–109

```
106 Возвращает sequential_or<BOOST_DEDUCED_TYPENAME as_parser<A>::type, BOOST_DEDUCED_TYPENAME as_parser<B>::type> (as_parser<A>::convert(a), as_parser<B>::convert(b))
```

<a id="sym-1747004"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 114 · prototype

```
sequential_or<A,B> boost::spirit::operator ||(parser<A> const & a,parser<B> const & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747005"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 118 · prototype

```
sequential_or<A,chlit<char>> boost::spirit::operator ||(parser<A> const & a,char b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746932)

<a id="sym-1747006"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 122 · prototype

```
sequential_or<chlit<char>,B> boost::spirit::operator ||(char a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746933)

<a id="sym-1747007"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 126 · prototype

```
sequential_or<A,strlit<char const * >> boost::spirit::operator ||(parser<A> const & a,char const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746934)

<a id="sym-1747008"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 130 · prototype

```
sequential_or<strlit<char const * >,B> boost::spirit::operator ||(char const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746935)

<a id="sym-1747009"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 134 · prototype

```
sequential_or<A,chlit<wchar_t>> boost::spirit::operator ||(parser<A> const & a,wchar_t b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746936)

<a id="sym-1747010"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 138 · prototype

```
sequential_or<chlit<wchar_t>,B> boost::spirit::operator ||(wchar_t a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746937)

<a id="sym-1747011"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 142 · prototype

```
sequential_or<A,strlit<wchar_t const * >> boost::spirit::operator ||(parser<A> const & a,wchar_t const * b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746938)

<a id="sym-1747012"></a>

## boost::spirit::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/composite/sequential_or.hpp, строка 146 · prototype

```
sequential_or<strlit<wchar_t const * >,B> boost::spirit::operator ||(wchar_t const * a,parser<B> const & b)
```

[Разбор связанной реализации](symbols-1747.md#sym-1746939)

<a id="sym-1747013"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 18 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN boost::spirit::match::match()
```

AST · строки 18–19

```
19 Инициализирует — : len(-1), val()
19 Пустое тело функции.
```

<a id="sym-1747014"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 22 · function

```
boost::spirit::match::match(std::size_t length_)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_MATCH_IPP)
```

AST · строки 22–23

```
23 Инициализирует — : len(length_), val()
23 Пустое тело функции.
```

<a id="sym-1747015"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 26 · function

```
boost::spirit::match::match(std::size_t length_,ctor_param_t val_)
```

AST · строки 26–27

```
27 Инициализирует — : len(length_), val(val_)
27 Пустое тело функции.
```

<a id="sym-1747016"></a>

## boost::spirit::match::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 31 · function

```
bool boost::spirit::match::operator !() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_MATCH_IPP)
```

Результат определяет оператор < для левого операнда len и правого операнда 0.

AST · строки 31–34

```
33 Возвращает len < 0
```

<a id="sym-1747017"></a>

## boost::spirit::match::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 38 · function

```
std::ptrdiff_t boost::spirit::match::length() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_MATCH_IPP)
```

AST · строки 38–41

```
40 Возвращает len
```

<a id="sym-1747018"></a>

## boost::spirit::match::has_valid_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 45 · function

```
bool boost::spirit::match::has_valid_attribute() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_MATCH_IPP)
```

Возвращает результат val.is_initialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает val.is_initialized()
```

<a id="sym-1747019"></a>

## boost::spirit::match::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 52 · function

```
match<T>::return_t boost::spirit::match::value() const
```

AST · строки 52–56

```
54 Вызывает BOOST_SPIRIT_ASSERT(val.is_initialized())
55 Возвращает *val
```

<a id="sym-1747020"></a>

## boost::spirit::match::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 60 · function

```
void boost::spirit::match::swap(match & other)
```

AST · строки 60–64

```
62 Вызывает std::swap(len, other.len)
63 Вызывает std::swap(val, other.val)
```

<a id="sym-1747021"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 66 · function

```
boost::spirit::match::match()
```

AST · строки 66–67

```
67 Инициализирует — : len(-1)
67 Пустое тело функции.
```

<a id="sym-1747022"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 69 · function

```
boost::spirit::match::match(std::size_t length_)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_MATCH_IPP)
```

AST · строки 69–70

```
70 Инициализирует — : len(length_)
70 Пустое тело функции.
```

<a id="sym-1747023"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 72 · function

```
boost::spirit::match::match(std::size_t length_,nil_t)
```

AST · строки 72–73

```
73 Инициализирует — : len(length_)
73 Пустое тело функции.
```

<a id="sym-1747024"></a>

## boost::spirit::match::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 76 · function

```
bool boost::spirit::match::operator !() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_MATCH_IPP)
```

Результат определяет оператор < для левого операнда len и правого операнда 0.

AST · строки 76–79

```
78 Возвращает len < 0
```

<a id="sym-1747025"></a>

## boost::spirit::match::has_valid_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 82 · function

```
bool boost::spirit::match::has_valid_attribute() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_MATCH_IPP)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–85

```
84 Возвращает false
```

<a id="sym-1747026"></a>

## boost::spirit::match::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 88 · function

```
std::ptrdiff_t boost::spirit::match::length() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(BOOST_SPIRIT_MATCH_IPP)
```

AST · строки 88–91

```
90 Возвращает len
```

<a id="sym-1747027"></a>

## boost::spirit::match::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 94 · function

```
nil_t boost::spirit::match::value() const
```

Возвращает результат nil_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает nil_t()
```

<a id="sym-1747028"></a>

## boost::spirit::match::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 100 · function

```
void boost::spirit::match::value(nil_t)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1747029"></a>

## boost::spirit::match::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match.ipp, строка 103 · function

```
void boost::spirit::match::swap(match<nil_t> & other)
```

Передаёт управление std::swap с аргументами len, other.len. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает std::swap(len, other.len)
```

<a id="sym-1747030"></a>

## boost::spirit::impl::match_attr_traits::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match_attr_traits.ipp, строка 34 · function

```
void boost::spirit::impl::match_attr_traits::convert(boost::optional<T> & dest,T2 const & src,mpl::true_)
```

Передаёт управление dest.reset с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает dest.reset(src)
```

<a id="sym-1747031"></a>

## boost::spirit::impl::match_attr_traits::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match_attr_traits.ipp, строка 42 · function

```
void boost::spirit::impl::match_attr_traits::convert(boost::optional<T> & dest,T2 const &,mpl::false_)
```

Передаёт управление dest.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает dest.reset()
```

<a id="sym-1747032"></a>

## boost::spirit::impl::match_attr_traits::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match_attr_traits.ipp, строка 48 · function

```
void boost::spirit::impl::match_attr_traits::convert(boost::optional<T> & dest,nil_t)
```

Передаёт управление dest.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает dest.reset()
```

<a id="sym-1747033"></a>

## boost::spirit::impl::match_attr_traits::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match_attr_traits.ipp, строка 55 · function

```
void boost::spirit::impl::match_attr_traits::convert(boost::optional<T> & dest,T2 const & src)
```

AST · строки 55–58

```
57 Вызывает convert(dest, src, is_convertible<T2, T>())
```

<a id="sym-1747034"></a>

## boost::spirit::impl::match_attr_traits::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match_attr_traits.ipp, строка 62 · function

```
void boost::spirit::impl::match_attr_traits::copy(boost::optional<T> & dest,OtherMatchT const & src)
```

AST · строки 62–66

```
64 Если (src.has_valid_attribute())
65   Вызывает convert(dest, src.value())
```

<a id="sym-1747035"></a>

## boost::spirit::impl::match_attr_traits::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match_attr_traits.ipp, строка 70 · function

```
void boost::spirit::impl::match_attr_traits::assign(boost::optional<T> & dest,OtherMatchT const & src)
```

AST · строки 70–76

```
72 Если (src.has_valid_attribute())
73   Вызывает convert(dest, src.value())
74 Иначе
75   Вызывает dest.reset()
```

<a id="sym-1747036"></a>

## boost::spirit::impl::match_attr_traits::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match_attr_traits.ipp, строка 81 · function

```
void boost::spirit::impl::match_attr_traits::set_value(boost::optional<T> & dest,ValueT const & val,mpl::false_)
```

Передаёт управление dest.reset с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает dest.reset(val)
```

<a id="sym-1747037"></a>

## boost::spirit::impl::match_attr_traits::set_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/match_attr_traits.ipp, строка 89 · function

```
void boost::spirit::impl::match_attr_traits::set_value(boost::optional<T> & dest,ValueT const & val,mpl::true_)
```

AST · строки 89–92

```
91 Записывает в dest.get() значение val
```

<a id="sym-1747038"></a>

## boost::spirit::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/parser.ipp, строка 23 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN parse_info<IteratorT> boost::spirit::parse(IteratorT const & first_,IteratorT const & last,parser<DerivedT> const & p)
```

AST · строки 23–33

```
28 Объявляет — IteratorT first = first_;
29 Объявляет — scanner<IteratorT, scanner_policies<> > scan(first, last);
30 Объявляет — match<nil_t> hit = p.derived().parse(scan);
31 Возвращает parse_info<IteratorT>( first, hit, hit && (first == last), hit.length())
```

<a id="sym-1747039"></a>

## boost::spirit::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/impl/parser.ipp, строка 42 · function

```
parse_info<CharT const * > boost::spirit::parse(CharT const * str,parser<DerivedT> const & p)
```

AST · строки 42–48

```
44 Объявляет — CharT const* last = str;
45 Цикл с условием — while (*last)
46   Операция — last++
47 Возвращает parse(str, last, p)
```

<a id="sym-1747040"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 83 · prototype

```
boost::spirit::match::match()
```

[Разбор связанной реализации](symbols-1748.md#sym-1747021)

<a id="sym-1747041"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 84 · prototype

```
boost::spirit::match::match(std::size_t length)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747014) · [вариант 2](symbols-1748.md#sym-1747022)

<a id="sym-1747042"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 85 · prototype

```
boost::spirit::match::match(std::size_t length,ctor_param_t val)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747015)

<a id="sym-1747043"></a>

## boost::spirit::match::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 87 · prototype

```
bool boost::spirit::match::operator !() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747016) · [вариант 2](symbols-1748.md#sym-1747024)

<a id="sym-1747044"></a>

## boost::spirit::match::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 88 · prototype

```
std::ptrdiff_t boost::spirit::match::length() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747017) · [вариант 2](symbols-1748.md#sym-1747026)

<a id="sym-1747045"></a>

## boost::spirit::match::has_valid_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 89 · prototype

```
bool boost::spirit::match::has_valid_attribute() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747018) · [вариант 2](symbols-1748.md#sym-1747025)

<a id="sym-1747046"></a>

## boost::spirit::match::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 90 · prototype

```
return_t boost::spirit::match::value() const
```

[Разбор связанной реализации](symbols-1748.md#sym-1747019)

<a id="sym-1747047"></a>

## boost::spirit::match::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 91 · prototype

```
void boost::spirit::match::swap(match & other)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747020)

<a id="sym-1747048"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 94 · function

```
boost::spirit::match::match(match<T2> const & other)
```

AST · строки 94–98

```
95 Инициализирует — : len(other.length()), val()
97 Вызывает impl::match_attr_traits<T>::copy(val, other)
```

<a id="sym-1747049"></a>

## boost::spirit::match::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 102 · function

```
match & boost::spirit::match::operator =(match<T2> const & other)
```

AST · строки 102–107

```
104 Вызывает impl::match_attr_traits<T>::assign(val, other)
105 Записывает в len значение other.length()
106 Возвращает *this
```

<a id="sym-1747050"></a>

## boost::spirit::match::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 111 · function

```
void boost::spirit::match::concat(MatchT const & other)
```

AST · строки 111–115

```
113 Вызывает BOOST_SPIRIT_ASSERT(*this && other)
114 Обновляет len операцией += с other.length()
```

<a id="sym-1747051"></a>

## boost::spirit::match::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 119 · function

```
void boost::spirit::match::value(ValueT const & val_)
```

AST · строки 119–122

```
121 Вызывает impl::match_attr_traits<T>::set_value(val, val_, is_reference<T>())
```

<a id="sym-1747052"></a>

## boost::spirit::match::operator_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 124 · function

```
bool boost::spirit::match::operator_bool() const
```

Результат определяет оператор >= для левого операнда len и правого операнда 0.

AST · строки 124–127

```
126 Возвращает len >= 0
```

<a id="sym-1747053"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 148 · prototype

```
boost::spirit::match::match()
```

[Разбор связанной реализации](symbols-1748.md#sym-1747021)

<a id="sym-1747054"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 149 · prototype

```
boost::spirit::match::match(std::size_t length)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747014) · [вариант 2](symbols-1748.md#sym-1747022)

<a id="sym-1747055"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 150 · prototype

```
boost::spirit::match::match(std::size_t length,nil_t)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747023)

<a id="sym-1747056"></a>

## boost::spirit::match::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 152 · prototype

```
bool boost::spirit::match::operator !() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747016) · [вариант 2](symbols-1748.md#sym-1747024)

<a id="sym-1747057"></a>

## boost::spirit::match::has_valid_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 153 · prototype

```
bool boost::spirit::match::has_valid_attribute() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747018) · [вариант 2](symbols-1748.md#sym-1747025)

<a id="sym-1747058"></a>

## boost::spirit::match::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 154 · prototype

```
std::ptrdiff_t boost::spirit::match::length() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747017) · [вариант 2](symbols-1748.md#sym-1747026)

<a id="sym-1747059"></a>

## boost::spirit::match::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 155 · prototype

```
nil_t boost::spirit::match::value() const
```

[Разбор связанной реализации](symbols-1748.md#sym-1747027)

<a id="sym-1747060"></a>

## boost::spirit::match::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 156 · prototype

```
void boost::spirit::match::value(nil_t)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747028)

<a id="sym-1747061"></a>

## boost::spirit::match::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 157 · prototype

```
void boost::spirit::match::swap(match & other)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747020)

<a id="sym-1747062"></a>

## boost::spirit::match::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 160 · function

```
boost::spirit::match::match(match<T> const & other)
```

AST · строки 160–161

```
161 Инициализирует — : len(other.length())
161 Пустое тело функции.
```

<a id="sym-1747063"></a>

## boost::spirit::match::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 165 · function

```
match<> & boost::spirit::match::operator =(match<T> const & other)
```

AST · строки 165–169

```
167 Записывает в len значение other.length()
168 Возвращает *this
```

<a id="sym-1747064"></a>

## boost::spirit::match::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 173 · function

```
void boost::spirit::match::concat(match<T> const & other)
```

AST · строки 173–177

```
175 Вызывает BOOST_SPIRIT_ASSERT(*this && other)
176 Обновляет len операцией += с other.length()
```

<a id="sym-1747065"></a>

## boost::spirit::match::operator_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/match.hpp, строка 179 · function

```
bool boost::spirit::match::operator_bool() const
```

Результат определяет оператор >= для левого операнда len и правого операнда 0.

AST · строки 179–182

```
181 Возвращает len >= 0
```

<a id="sym-1747066"></a>

## boost::spirit::grammar::grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/grammar.hpp, строка 51 · function

```
boost::spirit::grammar::grammar()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1747067"></a>

## boost::spirit::grammar::~grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/grammar.hpp, строка 52 · function

```
boost::spirit::grammar::~grammar()
```

Передаёт управление impl::grammar_destruct с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает impl::grammar_destruct(this)
```

<a id="sym-1747068"></a>

## boost::spirit::grammar::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/grammar.hpp, строка 56 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::grammar::parse_main(ScannerT const & scan) const
```

AST · строки 56–57

```
57 Возвращает impl::grammar_parser_parse<0>(this, scan)
```

<a id="sym-1747069"></a>

## boost::spirit::grammar::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/grammar.hpp, строка 61 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::grammar::parse(ScannerT const & scan) const
```

AST с фрагментами · строки 61–66

```
63 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
64 Операция — typedef parser_scanner_linker<ScannerT> scanner_t;
65 Вызывает BOOST_SPIRIT_CONTEXT_PARSE(scan, *this, scanner_t, context_t, result_t)
```

<a id="sym-1747070"></a>

## boost::spirit::grammar::use_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/grammar.hpp, строка 70 · function

```
impl::entry_grammar<DerivedT,N,ContextT> boost::spirit::grammar::use_parser() const
```

AST · строки 70–71

```
71 Возвращает impl::entry_grammar<DerivedT, N, ContextT>( this->derived())
```

<a id="sym-1747071"></a>

## boost::spirit::impl::grammar_helper_base::undefine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 56 · prototype

```
int boost::spirit::impl::grammar_helper_base::undefine(GrammarT *)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1747072"></a>

## boost::spirit::impl::grammar_helper_base::~grammar_helper_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 57 · function

```
boost::spirit::impl::grammar_helper_base::~grammar_helper_base()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1747073"></a>

## boost::spirit::impl::grammar_helper_list::grammar_helper_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 68 · function

```
boost::spirit::impl::grammar_helper_list::grammar_helper_list()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1747074"></a>

## boost::spirit::impl::grammar_helper_list::grammar_helper_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 69 · function

```
boost::spirit::impl::grammar_helper_list::grammar_helper_list(grammar_helper_list const &)
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-1747075"></a>

## boost::spirit::impl::grammar_helper_list::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 73 · function

```
grammar_helper_list & boost::spirit::impl::grammar_helper_list::operator =(grammar_helper_list const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 73–76

```
75 Возвращает *this
```

<a id="sym-1747076"></a>

## boost::spirit::impl::grammar_helper_list::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 78 · function

```
void boost::spirit::impl::grammar_helper_list::push_back(helper_t * helper)
```

Передаёт управление helpers.push_back с аргументами helper. Сам вызов записан как отдельная инструкция.

AST · строки 78–79

```
79 Вызывает helpers.push_back(helper)
```

<a id="sym-1747077"></a>

## boost::spirit::impl::grammar_helper_list::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 81 · function

```
void boost::spirit::impl::grammar_helper_list::pop_back()
```

Передаёт управление helpers.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–82

```
82 Вызывает helpers.pop_back()
```

<a id="sym-1747078"></a>

## boost::spirit::impl::grammar_helper_list::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 85 · function

```
vector_t::size_type boost::spirit::impl::grammar_helper_list::size() const
```

Возвращает результат helpers.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–86

```
86 Возвращает helpers.size()
```

<a id="sym-1747079"></a>

## boost::spirit::impl::grammar_helper_list::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 89 · function

```
vector_t::reverse_iterator boost::spirit::impl::grammar_helper_list::rbegin()
```

Возвращает результат helpers.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–90

```
90 Возвращает helpers.rbegin()
```

<a id="sym-1747080"></a>

## boost::spirit::impl::grammar_helper_list::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 93 · function

```
vector_t::reverse_iterator boost::spirit::impl::grammar_helper_list::rend()
```

Возвращает результат helpers.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–94

```
94 Возвращает helpers.rend()
```

<a id="sym-1747081"></a>

## boost::spirit::impl::grammar_helper_list::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 97 · function

```
boost::mutex & boost::spirit::impl::grammar_helper_list::mutex()
```

Границы Ctags · строки 97–98

```
98 Возвращает m
```

<a id="sym-1747082"></a>

## boost::spirit::impl::grammartract_helper_list::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 118 · function

```
grammar_helper_list<GrammarT> & boost::spirit::impl::grammartract_helper_list::do_(GrammarT const * g)
```

AST · строки 118–121

```
120 Возвращает g->helpers
```

<a id="sym-1747083"></a>

## boost::spirit::impl::grammar_helper::this_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 140 · function

```
grammar_helper * boost::spirit::impl::grammar_helper::this_()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 140–140

```
140 Возвращает this
```

<a id="sym-1747084"></a>

## boost::spirit::impl::grammar_helper::grammar_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 142 · function

```
boost::spirit::impl::grammar_helper::grammar_helper(helper_weak_ptr_t & p)
```

AST · строки 142–145

```
143 Инициализирует — : definitions_cnt(0) , self(this_())
145 Записывает в p значение self
```

<a id="sym-1747085"></a>

## boost::spirit::impl::grammar_helper::define

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 148 · function

```
definition_t & boost::spirit::impl::grammar_helper::define(grammar_t const * target_grammar)
```

AST · строки 148–170

```
150 Объявляет — grammar_helper_list<GrammarT> &helpers = grammartract_helper_list::do_(target_grammar);
152 Объявляет — typename grammar_t::object_id id = target_grammar->get_object_id();
154 Если (definitions.size()<=id)
155   Вызывает definitions.resize(id*3/2+1)
156 Если (definitions[id]!=0)
157   Возвращает *definitions[id]
159 Объявляет — boost::movelib::unique_ptr<definition_t> result(new definition_t(target_grammar->derived()));
162 Ветка препроцессора — #ifdef BOOST_SPIRIT_THREADSAFE
163   Объявляет — boost::unique_lock<boost::mutex> lock(helpers.mutex());
165 Вызывает helpers.push_back(this)
167 Операция — ++definitions_cnt
168 Записывает в definitions[id] значение result.get()
169 Возвращает *(result.release())
```

<a id="sym-1747086"></a>

## boost::spirit::impl::grammar_helper::undefine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 173 · function

```
int boost::spirit::impl::grammar_helper::undefine(grammar_t * target_grammar)
```

AST · строки 173–184

```
175 Объявляет — typename grammar_t::object_id id = target_grammar->get_object_id();
177 Если (definitions.size()<=id)
178   Возвращает 0
179 Операция — delete definitions[id]
180 Записывает в definitions[id] значение 0
181 Если (--definitions_cnt==0)
182   Вызывает self.reset()
183 Возвращает 0
```

<a id="sym-1747087"></a>

## boost::spirit::impl::get_definition_static_data_tag::get_definition_static_data_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 202 · function

```
boost::spirit::impl::get_definition_static_data_tag::get_definition_static_data_tag()
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1747088"></a>

## boost::spirit::impl::get_definition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 208 · function

```
DerivedT::definition & boost::spirit::impl::get_definition(grammar<DerivedT,ContextT> const * self)
```

AST · строки 208–235

```
210 Ветка препроцессора — #if defined(BOOST_SPIRIT_SINGLE_GRAMMAR_INSTANCE)
212   Операция — typedef typename DerivedT::template definition<ScannerT> definition_t;
213   Объявляет — static definition_t def(self->derived());
214   Возвращает def
215   Ветка препроцессора — #else
216     Операция — typedef grammar<DerivedT, ContextT> self_t;
217     Операция — typedef impl::grammar_helper<self_t, DerivedT, ScannerT> helper_t;
218     Операция — typedef typename helper_t::helper_weak_ptr_t ptr_t;
220     Ветка препроцессора — # ifdef BOOST_SPIRIT_THREADSAFE
221       Объявляет — boost::thread_specific_ptr<ptr_t> & tld_helper = static_<boost::thread_specific_ptr<ptr_t>, get_definition_static_data_tag>(get_definition_static_data_tag());
225       Если (!tld_helper.get())
226         Вызывает tld_helper.reset(new ptr_t)
227       Объявляет — ptr_t &helper = *tld_helper;
228       Ветка препроцессора — # else
229         Объявляет — static ptr_t helper;
231     Если (helper.expired())
232       Операция — new helper_t(helper)
233     Возвращает helper.lock()->define(self)
```

<a id="sym-1747089"></a>

## boost::spirit::impl::call_helper::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 242 · function

```
void boost::spirit::impl::call_helper::do_(RT & result,DefinitionT & def,ScannerT const & scan)
```

AST · строки 242–245

```
244 Записывает в result значение def.template get_start_parser<N>()->parse(scan)
```

<a id="sym-1747090"></a>

## boost::spirit::impl::call_helper::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 253 · function

```
void boost::spirit::impl::call_helper::do_(RT & result,DefinitionT & def,ScannerT const & scan)
```

AST · строки 253–256

```
255 Записывает в result значение def.start().parse(scan)
```

<a id="sym-1747091"></a>

## boost::spirit::impl::grammar_parser_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 262 · function

```
parser_result<grammar<DerivedT,ContextT>,ScannerT>::type boost::spirit::impl::grammar_parser_parse(grammar<DerivedT,ContextT> const * self,ScannerT const & scan)
```

AST · строки 262–276

```
266 Операция — typedef typename parser_result<grammar<DerivedT, ContextT>, ScannerT>::type result_t;
269 Операция — typedef typename DerivedT::template definition<ScannerT> definition_t;
271 Объявляет — result_t result;
272 Объявляет — definition_t &def = get_definition<DerivedT, ContextT, ScannerT>(self);
274 Вызывает call_helper<N>::do_(result, def, scan)
275 Возвращает result
```

<a id="sym-1747092"></a>

## boost::spirit::impl::grammar_destruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 281 · function

```
void boost::spirit::impl::grammar_destruct(GrammarT * self)
```

AST · строки 281–296

```
283 Ветка препроцессора — #if !defined(BOOST_SPIRIT_SINGLE_GRAMMAR_INSTANCE)
284   Операция — typedef grammar_helper_list<GrammarT> helper_list_t;
286   Объявляет — helper_list_t& helpers = grammartract_helper_list::do_(self);
289   Операция — typedef typename helper_list_t::vector_t::reverse_iterator iterator_t;
291   Цикл — for (iterator_t i = helpers.rbegin(); i != helpers.rend(); ++i)
292     Вызывает (*i)->undefine(self)
293   Ветка препроцессора — #else
294     Операция — (void)self
```

<a id="sym-1747093"></a>

## boost::spirit::impl::entry_grammar::entry_grammar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 320 · function

```
boost::spirit::impl::entry_grammar::entry_grammar(DerivedT const & p)
```

AST · строки 320–320

```
320 Инициализирует — : target_grammar(p)
320 Пустое тело функции.
```

<a id="sym-1747094"></a>

## boost::spirit::impl::entry_grammar::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 324 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::impl::entry_grammar::parse_main(ScannerT const & scan) const
```

AST · строки 324–325

```
325 Возвращает impl::grammar_parser_parse<N>(&target_grammar, scan)
```

<a id="sym-1747095"></a>

## boost::spirit::impl::entry_grammar::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/grammar.ipp, строка 329 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::impl::entry_grammar::parse(ScannerT const & scan) const
```

AST с фрагментами · строки 329–335

```
331 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
332 Операция — typedef parser_scanner_linker<ScannerT> scanner_t;
333 Вызывает BOOST_SPIRIT_CONTEXT_PARSE(scan, target_grammar, scanner_t, context_t, result_t)
```

<a id="sym-1747096"></a>

## boost::spirit::impl::object_with_id_base_supply::object_with_id_base_supply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 38 · function

```
boost::spirit::impl::object_with_id_base_supply::object_with_id_base_supply()
```

AST · строки 38–38

```
38 Инициализирует — : max_id(object_id())
38 Пустое тело функции.
```

<a id="sym-1747097"></a>

## boost::spirit::impl::object_with_id_base_supply::acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 46 · prototype

```
object_id boost::spirit::impl::object_with_id_base_supply::acquire()
```

Реализация для этой записи пока не установлена.

<a id="sym-1747098"></a>

## boost::spirit::impl::object_with_id_base_supply::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 47 · prototype

```
void boost::spirit::impl::object_with_id_base_supply::release(object_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747099"></a>

## boost::spirit::impl::object_with_id_base::acquire_object_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 59 · prototype

```
object_id boost::spirit::impl::object_with_id_base::acquire_object_id()
```

Реализация для этой записи пока не установлена.

<a id="sym-1747100"></a>

## boost::spirit::impl::object_with_id_base::release_object_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 60 · prototype

```
void boost::spirit::impl::object_with_id_base::release_object_id(object_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747101"></a>

## boost::spirit::impl::object_with_id_base::mutex_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 64 · prototype

```
boost::mutex & boost::spirit::impl::object_with_id_base::mutex_instance()
```

[Разбор связанной реализации](symbols-1748.md#sym-1747112)

<a id="sym-1747102"></a>

## boost::spirit::impl::object_with_id_base::mutex_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 65 · prototype

```
void boost::spirit::impl::object_with_id_base::mutex_init()
```

[Разбор связанной реализации](symbols-1748.md#sym-1747113)

<a id="sym-1747103"></a>

## boost::spirit::impl::object_with_id::object_with_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 79 · function

```
boost::spirit::impl::object_with_id::object_with_id()
```

AST · строки 79–79

```
79 Инициализирует — : id(base_t::acquire_object_id())
79 Пустое тело функции.
```

<a id="sym-1747104"></a>

## boost::spirit::impl::object_with_id::object_with_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 80 · function

```
boost::spirit::impl::object_with_id::object_with_id(self_t const & other)
```

AST · строки 80–83

```
81 Инициализирует — : base_t(other) , id(base_t::acquire_object_id())
83 Пустое тело функции.
```

<a id="sym-1747105"></a>

## boost::spirit::impl::object_with_id::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 84 · function

```
self_t & boost::spirit::impl::object_with_id::operator =(self_t const & other)
```

Границы Ctags · строки 84–88

```
86 Вызывает base_t::operator=(other)
87 Возвращает *this
```

<a id="sym-1747106"></a>

## boost::spirit::impl::object_with_id::~object_with_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 89 · function

```
boost::spirit::impl::object_with_id::~object_with_id()
```

Передаёт управление base_t::release_object_id с аргументами id. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает base_t::release_object_id(id)
```

<a id="sym-1747107"></a>

## boost::spirit::impl::object_with_id::get_object_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 90 · function

```
object_id boost::spirit::impl::object_with_id::get_object_id() const
```

AST · строки 90–90

```
90 Возвращает id
```

<a id="sym-1747108"></a>

## boost::spirit::impl::object_with_id_base_supply::acquire

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 100 · function

```
IdT boost::spirit::impl::object_with_id_base_supply::acquire()
```

AST · строки 100–117

```
102 Ветка препроцессора — #ifdef BOOST_SPIRIT_THREADSAFE
103   Объявляет — boost::unique_lock<boost::mutex> lock(mutex);
105 Если (!free_ids.empty())
107   Объявляет — object_id id = *free_ids.rbegin();
108   Вызывает free_ids.pop_back()
109   Возвращает id
111 Иначе
113   Если (free_ids.capacity()<=max_id)
114     Вызывает free_ids.reserve(max_id*3/2+1)
115   Возвращает ++max_id
```

<a id="sym-1747109"></a>

## boost::spirit::impl::object_with_id_base_supply::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 122 · function

```
void boost::spirit::impl::object_with_id_base_supply::release(IdT id)
```

AST · строки 122–131

```
124 Ветка препроцессора — #ifdef BOOST_SPIRIT_THREADSAFE
125   Объявляет — boost::unique_lock<boost::mutex> lock(mutex);
127 Если (max_id == id)
128   Операция — max_id--
129 Иначе
130   Вызывает free_ids.push_back(id)
```

<a id="sym-1747110"></a>

## boost::spirit::impl::object_with_id_base::acquire_object_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 136 · function

```
IdT boost::spirit::impl::object_with_id_base::acquire_object_id()
```

AST · строки 136–158

```
139 Ветка препроцессора — #ifdef BOOST_SPIRIT_THREADSAFE
140   Ветка препроцессора — #ifndef BOOST_THREAD_PROVIDES_ONCE_CXX11
141     Объявляет — static boost::once_flag been_here = BOOST_ONCE_INIT;
142     Ветка препроцессора — #else
143       Объявляет — static boost::once_flag been_here;
145   Вызывает boost::call_once(been_here, mutex_init)
146   Объявляет — boost::mutex &mutex = mutex_instance();
147   Объявляет — boost::unique_lock<boost::mutex> lock(mutex);
149 Объявляет — static boost::shared_ptr<object_with_id_base_supply<IdT> > static_supply;
152 Если (!static_supply.get())
153   Вызывает static_supply.reset(new object_with_id_base_supply<IdT>())
154 Записывает в id_supply значение static_supply
157 Возвращает id_supply->acquire()
```

<a id="sym-1747111"></a>

## boost::spirit::impl::object_with_id_base::release_object_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 163 · function

```
void boost::spirit::impl::object_with_id_base::release_object_id(IdT id)
```

Передаёт управление id_supply->release с аргументами id. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает id_supply->release(id)
```

<a id="sym-1747112"></a>

## boost::spirit::impl::object_with_id_base::mutex_instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 172 · function

```
boost::mutex & boost::spirit::impl::object_with_id_base::mutex_instance()
```

AST · строки 172–176

```
174 Объявляет — static boost::mutex mutex;
175 Возвращает mutex
```

<a id="sym-1747113"></a>

## boost::spirit::impl::object_with_id_base::mutex_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/object_with_id.ipp, строка 183 · function

```
void boost::spirit::impl::object_with_id_base::mutex_init()
```

Передаёт управление mutex_instance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает mutex_instance()
```

<a id="sym-1747114"></a>

## boost::spirit::impl::rule_base_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/rule.ipp, строка 131 · function

```
RuleT::abstract_parser_t * boost::spirit::impl::rule_base_access::get(RuleT const & r)
```

Возвращает результат r.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает r.get()
```

<a id="sym-1747115"></a>

## boost::spirit::impl::rule_base::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/rule.ipp, строка 169 · function

```
parser_result<DerivedT,ScannerT>::type boost::spirit::impl::rule_base::parse(ScannerT const & scan) const
```

AST · строки 169–175

```
171 Операция — typedef parser_scanner_linker<ScannerT> linked_scanner_t;
172 Операция — typedef typename parser_result<DerivedT, ScannerT>::type result_t;
173 Вызывает BOOST_SPIRIT_CONTEXT_PARSE( scan, *this, linked_scanner_t, linked_context_t, result_t)
```

<a id="sym-1747116"></a>

## boost::spirit::impl::rule_base::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/rule.ipp, строка 179 · function

```
parser_result<DerivedT,ScannerT>::type boost::spirit::impl::rule_base::parse_main(ScannerT const & scan) const
```

AST · строки 179–200

```
181 Объявляет — typename parser_result<DerivedT, ScannerT>::type hit;
186 Объявляет — DerivedT const* derived_this = static_cast<DerivedT const*>(this);
188 Если (rule_base_access::get(*derived_this))
190   Объявляет — typename ScannerT::iterator_t s(scan.first);
191   Записывает в hit значение rule_base_access::get(*derived_this) ->do_parse_virtual(scan)
193   Вызывает scan.group_match(hit, this->id(), s, scan.first)
195 Иначе
197   Записывает в hit значение scan.no_match()
199 Возвращает hit
```

<a id="sym-1747117"></a>

## boost::spirit::impl::abstract_parser::abstract_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/rule.ipp, строка 211 · function

```
boost::spirit::impl::abstract_parser::abstract_parser()
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-1747118"></a>

## boost::spirit::impl::abstract_parser::~abstract_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/rule.ipp, строка 212 · function

```
boost::spirit::impl::abstract_parser::~abstract_parser()
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-1747119"></a>

## boost::spirit::impl::abstract_parser::do_parse_virtual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/rule.ipp, строка 215 · prototype

```
match_result<ScannerT,AttrT>::type boost::spirit::impl::abstract_parser::do_parse_virtual(ScannerT const & scan) const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1747120"></a>

## boost::spirit::impl::abstract_parser::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/rule.ipp, строка 218 · prototype

```
abstract_parser * boost::spirit::impl::abstract_parser::clone() const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1747121"></a>

## boost::spirit::impl::concrete_parser::concrete_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/rule.ipp, строка 234 · function

```
boost::spirit::impl::concrete_parser::concrete_parser(ParserT const & p_)
```

AST · строки 234–234

```
234 Инициализирует — : p(p_)
234 Пустое тело функции.
```

<a id="sym-1747122"></a>

## boost::spirit::impl::concrete_parser::~concrete_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/rule.ipp, строка 235 · function

```
boost::spirit::impl::concrete_parser::~concrete_parser()
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1747123"></a>

## boost::spirit::impl::concrete_parser::do_parse_virtual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/rule.ipp, строка 238 · function

```
match_result<ScannerT,AttrT>::type boost::spirit::impl::concrete_parser::do_parse_virtual(ScannerT const & scan) const
```

Возвращает результат p.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает p.parse(scan)
```

<a id="sym-1747124"></a>

## boost::spirit::impl::concrete_parser::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/rule.ipp, строка 244 · function

```
abstract_parser<ScannerT,AttrT> * boost::spirit::impl::concrete_parser::clone() const
```

AST · строки 244–247

```
246 Возвращает new concrete_parser(p)
```

<a id="sym-1747125"></a>

## boost::spirit::static_::destructor::~destructor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/static.hpp, строка 49 · function

```
boost::spirit::static_::destructor::~destructor()
```

AST · строки 49–52

```
51 Вызывает static_::get_address()->~value_type()
```

<a id="sym-1747126"></a>

## boost::spirit::static_::default_ctor::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/static.hpp, строка 57 · function

```
void boost::spirit::static_::default_ctor::construct()
```

AST · строки 57–61

```
59 Операция — ::new (static_::get_address()) value_type()
60 Объявляет — static destructor d;
```

<a id="sym-1747127"></a>

## boost::spirit::static_::static_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/static.hpp, строка 70 · function

```
boost::spirit::static_::static_(Tag=Tag ())
```

Передаёт управление boost::call_once с аргументами &default_ctor::construct, constructed_. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает boost::call_once(&default_ctor::construct, constructed_)
```

<a id="sym-1747128"></a>

## boost::spirit::static_::operator reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/static.hpp, строка 75 · function

```
boost::spirit::static_::operator reference()
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 75–78

```
77 Возвращает this->get()
```

<a id="sym-1747129"></a>

## boost::spirit::static_::operator const_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/static.hpp, строка 80 · function

```
boost::spirit::static_::operator const_reference() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–83

```
82 Возвращает this->get()
```

<a id="sym-1747130"></a>

## boost::spirit::static_::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/static.hpp, строка 85 · function

```
reference boost::spirit::static_::get()
```

AST · строки 85–88

```
87 Возвращает *this->get_address()
```

<a id="sym-1747131"></a>

## boost::spirit::static_::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/static.hpp, строка 90 · function

```
const_reference boost::spirit::static_::get() const
```

AST · строки 90–93

```
92 Возвращает *this->get_address()
```

<a id="sym-1747132"></a>

## boost::spirit::static_::get_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/static.hpp, строка 98 · function

```
pointer boost::spirit::static_::get_address()
```

AST · строки 98–101

```
100 Возвращает static_cast<pointer>(data_.address())
```

<a id="sym-1747133"></a>

## boost::spirit::impl::same_subrule_id::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/subrule.ipp, строка 104 · prototype

```
boost::spirit::impl::same_subrule_id::BOOST_STATIC_CONSTANT(bool,value=(SubruleT::id==ID))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747134"></a>

## boost::spirit::impl::parse_subrule::do_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/subrule.ipp, строка 112 · function

```
void boost::spirit::impl::parse_subrule::do_parse(RT & r,ScannerT const & scan,ListT const & list,mpl::true_)
```

AST · строки 112–115

```
114 Записывает в r значение list.first.rhs.parse(scan)
```

<a id="sym-1747135"></a>

## boost::spirit::impl::parse_subrule::do_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/subrule.ipp, строка 119 · function

```
void boost::spirit::impl::parse_subrule::do_parse(RT & r,ScannerT const & scan,ListT const & list,mpl::false_)
```

AST · строки 119–124

```
121 Операция — typedef typename ListT::rest_t::first_t subrule_t;
122 Объявляет — mpl::bool_<same_subrule_id<subrule_t, ID>::value> same_id;
123 Вызывает do_parse(r, scan, list.rest, same_id)
```

<a id="sym-1747136"></a>

## boost::spirit::impl::parse_subrule::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/impl/subrule.ipp, строка 127 · function

```
void boost::spirit::impl::parse_subrule::do_(RT & r,ScannerT const & scan)
```

AST · строки 127–132

```
129 Операция — typedef typename ScannerT::list_t::first_t subrule_t;
130 Объявляет — mpl::bool_<same_subrule_id<subrule_t, ID>::value> same_id;
131 Вызывает do_parse(r, scan, scan.list, same_id)
```

<a id="sym-1747137"></a>

## boost::spirit::parser_context::parser_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_context.hpp, строка 54 · function

```
boost::spirit::parser_context::parser_context(ParserT const &)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1747138"></a>

## boost::spirit::parser_context::pre_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_context.hpp, строка 58 · function

```
void boost::spirit::parser_context::pre_parse(ParserT const &,ScannerT const &)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1747139"></a>

## boost::spirit::parser_context::post_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_context.hpp, строка 62 · function

```
ResultT & boost::spirit::parser_context::post_parse(ResultT & hit,ParserT const &,ScannerT const &)
```

AST · строки 62–63

```
63 Возвращает hit
```

<a id="sym-1747140"></a>

## boost::spirit::parser_scanner_linker::parser_scanner_linker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_context.hpp, строка 97 · function

```
boost::spirit::parser_scanner_linker::parser_scanner_linker(ScannerT const scan_)
```

AST · строки 97–97

```
97 Инициализирует — : ScannerT(scan_)
97 Пустое тело функции.
```

<a id="sym-1747141"></a>

## boost::spirit::parser_context_linker::parser_context_linker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_context.hpp, строка 110 · function

```
boost::spirit::parser_context_linker::parser_context_linker(ParserT const & p)
```

AST · строки 110–111

```
111 Инициализирует — : ContextT(p)
111 Пустое тело функции.
```

<a id="sym-1747142"></a>

## boost::spirit::parser_context_linker::pre_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_context.hpp, строка 114 · function

```
void boost::spirit::parser_context_linker::pre_parse(ParserT const & p,ScannerT const & scan)
```

Передаёт управление ContextT::pre_parse с аргументами p, scan. Сам вызов записан как отдельная инструкция.

AST · строки 114–115

```
115 Вызывает ContextT::pre_parse(p, scan)
```

<a id="sym-1747143"></a>

## boost::spirit::parser_context_linker::post_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_context.hpp, строка 119 · function

```
ResultT & boost::spirit::parser_context_linker::post_parse(ResultT & hit,ParserT const & p,ScannerT const & scan)
```

Возвращает результат ContextT::post_parse с аргументами hit, p, scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–120

```
120 Возвращает ContextT::post_parse(hit, p, scan)
```

<a id="sym-1747144"></a>

## boost::spirit::parser_id::parser_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 30 · function

```
boost::spirit::parser_id::parser_id()
```

AST · строки 30–30

```
30 Инициализирует — : p(0)
30 Пустое тело функции.
```

<a id="sym-1747145"></a>

## boost::spirit::parser_id::parser_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 31 · function

```
boost::spirit::parser_id::parser_id(void const * prule)
```

AST · строки 31–31

```
31 Инициализирует — : p(prule)
31 Пустое тело функции.
```

<a id="sym-1747146"></a>

## boost::spirit::parser_id::parser_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 32 · function

```
boost::spirit::parser_id::parser_id(std::size_t l_)
```

AST · строки 32–32

```
32 Инициализирует — : l(l_)
32 Пустое тело функции.
```

<a id="sym-1747147"></a>

## boost::spirit::parser_id::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 34 · function

```
bool boost::spirit::parser_id::operator ==(parser_id const & x) const
```

Результат определяет оператор == для левого операнда p и правого операнда x.p.

AST · строки 34–34

```
34 Возвращает p == x.p
```

<a id="sym-1747148"></a>

## boost::spirit::parser_id::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 35 · function

```
bool boost::spirit::parser_id::operator !=(parser_id const & x) const
```

AST · строки 35–35

```
35 Возвращает !(*this == x)
```

<a id="sym-1747149"></a>

## boost::spirit::parser_id::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 36 · function

```
bool boost::spirit::parser_id::operator <(parser_id const & x) const
```

Результат определяет оператор < для левого операнда p и правого операнда x.p.

AST · строки 36–36

```
36 Возвращает p < x.p
```

<a id="sym-1747150"></a>

## boost::spirit::parser_id::to_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 37 · function

```
std::size_t boost::spirit::parser_id::to_long() const
```

AST · строки 37–37

```
37 Возвращает l
```

<a id="sym-1747151"></a>

## boost::spirit::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 50 · function

```
std::ostream & boost::spirit::operator <<(std::ostream & out,parser_id const & rid)
```

AST · строки 50–54

```
52 Операция — out << (unsigned int)rid.to_long()
53 Возвращает out
```

<a id="sym-1747152"></a>

## boost::spirit::parser_address_tag::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 71 · function

```
parser_id boost::spirit::parser_address_tag::id() const
```

AST · строки 71–72

```
72 Возвращает parser_id(reinterpret_cast<std::size_t>(this))
```

<a id="sym-1747153"></a>

## boost::spirit::parser_tag::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 83 · function

```
parser_id boost::spirit::parser_tag::id()
```

AST · строки 83–84

```
84 Возвращает parser_id(std::size_t(N))
```

<a id="sym-1747154"></a>

## boost::spirit::dynamic_parser_tag::dynamic_parser_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 97 · function

```
boost::spirit::dynamic_parser_tag::dynamic_parser_tag()
```

AST · строки 97–98

```
98 Инициализирует — : tag(std::size_t(0))
98 Пустое тело функции.
```

<a id="sym-1747155"></a>

## boost::spirit::dynamic_parser_tag::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 101 · function

```
parser_id boost::spirit::dynamic_parser_tag::id() const
```

AST · строки 101–107

```
103 Возвращает tag.to_long() ? tag : parser_id(reinterpret_cast<std::size_t>(this))
```

<a id="sym-1747156"></a>

## boost::spirit::dynamic_parser_tag::set_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/parser_id.hpp, строка 109 · function

```
void boost::spirit::dynamic_parser_tag::set_id(parser_id id_)
```

Выполняет присваивание tag из id_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в tag значение id_
```

<a id="sym-1747157"></a>

## boost::spirit::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/rule.hpp, строка 124 · function

```
boost::spirit::rule::rule()
```

AST · строки 124–124

```
124 Инициализирует — : ptr()
124 Пустое тело функции.
```

<a id="sym-1747158"></a>

## boost::spirit::rule::~rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/rule.hpp, строка 125 · function

```
boost::spirit::rule::~rule()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1747159"></a>

## boost::spirit::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/rule.hpp, строка 127 · function

```
boost::spirit::rule::rule(rule const & r)
```

AST · строки 127–128

```
128 Инициализирует — : ptr(new impl::concrete_parser<rule, scanner_t, attr_t>(r))
128 Пустое тело функции.
```

<a id="sym-1747160"></a>

## boost::spirit::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/rule.hpp, строка 131 · function

```
boost::spirit::rule::rule(ParserT const & p)
```

AST · строки 131–132

```
132 Инициализирует — : ptr(new impl::concrete_parser<ParserT, scanner_t, attr_t>(p))
132 Пустое тело функции.
```

<a id="sym-1747161"></a>

## boost::spirit::rule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/rule.hpp, строка 135 · function

```
rule & boost::spirit::rule::operator =(ParserT const & p)
```

Границы Ctags · строки 135–139

```
137 Вызывает ptr.reset(new impl::concrete_parser<ParserT, scanner_t, attr_t>(p))
138 Возвращает *this
```

<a id="sym-1747162"></a>

## boost::spirit::rule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/rule.hpp, строка 141 · function

```
rule & boost::spirit::rule::operator =(rule const & r)
```

Границы Ctags · строки 141–145

```
143 Вызывает ptr.reset(new impl::concrete_parser<rule, scanner_t, attr_t>(r))
144 Возвращает *this
```

<a id="sym-1747163"></a>

## boost::spirit::rule::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/rule.hpp, строка 148 · function

```
rule<T0,T1,T2> boost::spirit::rule::copy() const
```

AST · строки 148–151

```
150 Возвращает rule<T0, T1, T2>(ptr.get() ? ptr->clone() : 0)
```

<a id="sym-1747164"></a>

## boost::spirit::rule::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/rule.hpp, строка 157 · function

```
abstract_parser_t * boost::spirit::rule::get() const
```

Возвращает результат ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает ptr.get()
```

<a id="sym-1747165"></a>

## boost::spirit::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/rule.hpp, строка 162 · function

```
boost::spirit::rule::rule(abstract_parser_t * ptr_)
```

AST · строки 162–163

```
163 Инициализирует — : ptr(ptr_)
163 Пустое тело функции.
```

<a id="sym-1747166"></a>

## boost::spirit::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/rule.hpp, строка 165 · function

```
boost::spirit::rule::rule(abstract_parser_t const * ptr_)
```

AST · строки 165–166

```
166 Инициализирует — : ptr(ptr_)
166 Пустое тело функции.
```

<a id="sym-1747167"></a>

## boost::spirit::subrules_scanner::subrules_scanner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 41 · function

```
boost::spirit::subrules_scanner::subrules_scanner(ScannerT const & scan,ListT const & list_)
```

AST · строки 41–42

```
42 Инициализирует — : ScannerT(scan), list(list_)
42 Пустое тело функции.
```

<a id="sym-1747168"></a>

## boost::spirit::subrules_scanner::change_policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 56 · function

```
subrules_scanner<typename rebind_scanner_policies<ScannerT,PoliciesT>::type,ListT> boost::spirit::subrules_scanner::change_policies(PoliciesT const & policies) const
```

AST с фрагментами · строки 56–67

```
58 Операция — typedef subrules_scanner< BOOST_DEDUCED_TYPENAME rebind_scanner_policies<ScannerT, PoliciesT>::type, ListT> subrules_scanner_t;
64 Возвращает subrules_scanner_t( ScannerT::change_policies(policies), list)
```

<a id="sym-1747169"></a>

## boost::spirit::subrules_scanner::change_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 81 · function

```
subrules_scanner<typename rebind_scanner_iterator<ScannerT,IteratorT>::type,ListT> boost::spirit::subrules_scanner::change_iterator(IteratorT const & first,IteratorT const & last) const
```

AST с фрагментами · строки 81–92

```
83 Операция — typedef subrules_scanner< BOOST_DEDUCED_TYPENAME rebind_scanner_iterator<ScannerT, IteratorT>::type, ListT> subrules_scanner_t;
89 Возвращает subrules_scanner_t( ScannerT::change_iterator(first, last), list)
```

<a id="sym-1747170"></a>

## boost::spirit::subrule_list::subrule_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 129 · function

```
boost::spirit::subrule_list::subrule_list(FirstT const & first_,RestT const & rest_)
```

AST · строки 129–130

```
130 Инициализирует — : first(first_), rest(rest_)
130 Пустое тело функции.
```

<a id="sym-1747171"></a>

## boost::spirit::subrule_list::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 140 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::subrule_list::parse(ScannerT const & scan) const
```

AST · строки 140–146

```
142 Операция — typedef typename subrules_scanner_finder<ScannerT, self_t>::type subrules_scanner_t;
144 Объявляет — subrules_scanner_t g_arg(scan, *this);
145 Возвращает first.start.parse(g_arg)
```

<a id="sym-1747172"></a>

## boost::spirit::subrule_list::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 154 · function

```
subrule_list<FirstT,subrule_list<subrule_parser<ID,DefT,ContextT>,RestT>> boost::spirit::subrule_list::operator ,(subrule_parser<ID,DefT,ContextT> const & rhs_)
```

AST · строки 154–165

```
156 Возвращает subrule_list< FirstT, subrule_list< subrule_parser<ID, DefT, ContextT>, RestT> >( first, subrule_list< subrule_parser<ID, DefT, ContextT>, RestT>(rhs_, rest))
```

<a id="sym-1747173"></a>

## boost::spirit::subrule_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 184 · prototype

```
boost::spirit::subrule_parser::BOOST_STATIC_CONSTANT(int,id=ID)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747174"></a>

## boost::spirit::subrule_parser::subrule_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 194 · function

```
boost::spirit::subrule_parser::subrule_parser(subrule_t const & start_,DefT const & rhs_)
```

AST · строки 194–195

```
195 Инициализирует — : rhs(rhs_), start(start_)
195 Пустое тело функции.
```

<a id="sym-1747175"></a>

## boost::spirit::subrule_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 199 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::subrule_parser::parse(ScannerT const & scan) const
```

AST · строки 199–208

```
202 Операция — typedef subrule_list<self_t, nil_t> list_t;
203 Операция — typedef subrules_scanner<ScannerT, list_t> scanner_t;
205 Объявляет — list_t list(*this, nil_t());
206 Объявляет — scanner_t g_arg(scan, list);
207 Возвращает start.parse(g_arg)
```

<a id="sym-1747176"></a>

## boost::spirit::subrule_parser::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 216 · function

```
subrule_list<self_t,subrule_list<subrule_parser<ID2,DefT2,ContextT2>,nil_t>> boost::spirit::subrule_parser::operator ,(subrule_parser<ID2,DefT2,ContextT2> const & rhs) const
```

AST · строки 216–227

```
218 Возвращает subrule_list< self_t, subrule_list< subrule_parser<ID2, DefT2, ContextT2>, nil_t> >( *this, subrule_list< subrule_parser<ID2, DefT2, ContextT2>, nil_t>( rhs, nil_t()))
```

<a id="sym-1747177"></a>

## boost::spirit::subrule::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 250 · prototype

```
boost::spirit::subrule::BOOST_STATIC_CONSTANT(int,id=ID)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747178"></a>

## boost::spirit::subrule::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 261 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::subrule::parse_main(ScannerT const & scan) const
```

AST · строки 261–268

```
263 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
264 Объявляет — result_t result_;
265 Вызывает impl::parse_subrule<result_t, ScannerT, ID>:: do_(result_, scan)
267 Возвращает result_
```

<a id="sym-1747179"></a>

## boost::spirit::subrule::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 272 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::subrule::parse(ScannerT const & scan) const
```

AST · строки 272–278

```
274 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
275 Операция — typedef parser_scanner_linker<ScannerT> scanner_t;
276 Вызывает BOOST_SPIRIT_CONTEXT_PARSE( scan, *this, scanner_t, context_t, result_t)
```

<a id="sym-1747180"></a>

## boost::spirit::subrule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 282 · function

```
subrule_parser<ID,DefT,ContextT> boost::spirit::subrule::operator =(parser<DefT> const & rhs) const
```

AST · строки 282–285

```
284 Возвращает subrule_parser<ID, DefT, ContextT>(*this, rhs.derived())
```

<a id="sym-1747181"></a>

## boost::spirit::subrule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 292 · prototype

```
subrule & boost::spirit::subrule::operator =(subrule const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747182"></a>

## boost::spirit::subrule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/non_terminal/subrule.hpp, строка 295 · prototype

```
subrule & boost::spirit::subrule::operator =(subrule<ID2,ContextT2> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747183"></a>

## boost::spirit::parser::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/parser.hpp, строка 129 · function

```
DerivedT & boost::spirit::parser::derived()
```

Границы Ctags · строки 129–132

```
131 Возвращает *static_cast<DerivedT*>(this)
```

<a id="sym-1747184"></a>

## boost::spirit::parser::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/parser.hpp, строка 134 · function

```
DerivedT const & boost::spirit::parser::derived() const
```

Границы Ctags · строки 134–137

```
136 Возвращает *static_cast<DerivedT const*>(this)
```

<a id="sym-1747185"></a>

## boost::spirit::parser::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/parser.hpp, строка 141 · function

```
action<DerivedT,ActionT> boost::spirit::parser::operator [](ActionT const & actor) const
```

AST · строки 141–144

```
143 Возвращает action<DerivedT, ActionT>(derived(), actor)
```

<a id="sym-1747186"></a>

## boost::spirit::parse_info::parse_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/parser.hpp, строка 176 · function

```
boost::spirit::parse_info::parse_info(IteratorT const & stop_=IteratorT (),bool hit_=false,bool full_=false,std::size_t length_=0)
```

AST · строки 176–184

```
181 Инициализирует — : stop(stop_) , hit(hit_) , full(full_) , length(length_)
184 Пустое тело функции.
```

<a id="sym-1747187"></a>

## boost::spirit::parse_info::parse_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/parser.hpp, строка 187 · function

```
boost::spirit::parse_info::parse_info(ParseInfoT const & pi)
```

AST · строки 187–191

```
188 Инициализирует — : stop(pi.stop) , hit(pi.hit) , full(pi.full) , length(pi.length)
191 Пустое тело функции.
```

<a id="sym-1747188"></a>

## boost::spirit::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/parser.hpp, строка 201 · prototype

```
parse_info<IteratorT> boost::spirit::parse(IteratorT const & first,IteratorT const & last,parser<DerivedT> const & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747189"></a>

## boost::spirit::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/parser.hpp, строка 213 · prototype

```
parse_info<CharT const * > boost::spirit::parse(CharT const * str,parser<DerivedT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747039)

<a id="sym-1747190"></a>

## boost::spirit::impl::extract_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 31 · function

```
bool boost::spirit::impl::extract_sign(ScannerT const & scan,std::size_t & count)
```

AST · строки 31–44

```
34 Записывает в count значение 0
35 Объявляет — bool neg = *scan == '-';
36 Если (neg || (*scan == '+'))
38   Операция — ++scan
39   Операция — ++count
40   Возвращает neg
43 Возвращает false
```

<a id="sym-1747191"></a>

## boost::spirit::impl::radix_traits::digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 65 · function

```
bool boost::spirit::impl::radix_traits::digit(CharT ch,T & val)
```

AST · строки 65–69

```
67 Записывает в val значение ch - '0'
68 Возвращает ('0' == ch || '1' == ch)
```

<a id="sym-1747192"></a>

## boost::spirit::impl::radix_traits::digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 77 · function

```
bool boost::spirit::impl::radix_traits::digit(CharT ch,T & val)
```

AST · строки 77–81

```
79 Записывает в val значение ch - '0'
80 Возвращает ('0' <= ch && ch <= '7')
```

<a id="sym-1747193"></a>

## boost::spirit::impl::radix_traits::digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 89 · function

```
bool boost::spirit::impl::radix_traits::digit(CharT ch,T & val)
```

AST · строки 89–93

```
91 Записывает в val значение ch - '0'
92 Возвращает impl::isdigit_(ch)
```

<a id="sym-1747194"></a>

## boost::spirit::impl::radix_traits::digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 101 · function

```
bool boost::spirit::impl::radix_traits::digit(CharT ch,T & val)
```

AST · строки 101–113

```
103 Если (radix_traits<10>::digit(ch, val))
104   Возвращает true
106 Объявляет — CharT lc = impl::tolower_(ch);
107 Если ('a' <= lc && lc <= 'f')
109   Записывает в val значение lc - 'a' + 10
110   Возвращает true
112 Возвращает false
```

<a id="sym-1747195"></a>

## boost::spirit::impl::positive_accumulate::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 163 · function

```
bool boost::spirit::impl::positive_accumulate::add(T & n,T digit)
```

AST · строки 163–186

```
165 Если (std::numeric_limits<T>::is_specialized)
167   Объявляет — static T const max = (std::numeric_limits<T>::max)();
168   Объявляет — static T const max_div_radix = max/Radix;
170   Если (n > max_div_radix)
171     Возвращает false
172   Обновляет n операцией *= с Radix
174   Если (n > max - digit)
175     Возвращает false
176   Обновляет n операцией += с digit
178   Возвращает true
180 Иначе
182   Обновляет n операцией *= с Radix
183   Обновляет n операцией += с digit
184   Возвращает true
```

<a id="sym-1747196"></a>

## boost::spirit::impl::negative_accumulate::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 193 · function

```
bool boost::spirit::impl::negative_accumulate::add(T & n,T digit)
```

AST · строки 193–219

```
195 Если (std::numeric_limits<T>::is_specialized)
197   Операция — typedef std::numeric_limits<T> num_limits;
198   Объявляет — static T const min = (!num_limits::is_integer && num_limits::is_signed && num_limits::has_denorm) ? -(num_limits::max)() : (num_limits::min)();
201   Объявляет — static T const min_div_radix = min/Radix;
203   Если (n < min_div_radix)
204     Возвращает false
205   Обновляет n операцией *= с Radix
207   Если (n < min + digit)
208     Возвращает false
209   Обновляет n операцией -= с digit
211   Возвращает true
213 Иначе
215   Обновляет n операцией *= с Radix
216   Обновляет n операцией -= с digit
217   Возвращает true
```

<a id="sym-1747197"></a>

## boost::spirit::impl::allow_more_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 223 · function

```
bool boost::spirit::impl::allow_more_digits(std::size_t i)
```

Результат определяет оператор < для левого операнда i и правого операнда MaxDigits.

AST · строки 223–226

```
225 Возвращает i < MaxDigits
```

<a id="sym-1747198"></a>

## boost::spirit::impl::allow_more_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 229 · function

```
bool boost::spirit::impl::allow_more_digits(std::size_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 229–232

```
231 Возвращает true
```

<a id="sym-1747199"></a>

## boost::spirit::impl::extract_int::f

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 243 · function

```
bool boost::spirit::impl::extract_int::f(ScannerT & scan,T & n,std::size_t & count)
```

AST · строки 243–255

```
245 Объявляет — std::size_t i = 0;
246 Объявляет — T digit;
247 Цикл с условием — while( allow_more_digits<MaxDigits>(i) && !scan.at_end() && radix_traits<Radix>::digit(*scan, digit) )
250   Если (!Accumulate::add(n, digit))
251     Возвращает false
252   Операция — ++i, ++scan, ++count
254 Возвращает i >= MinDigits
```

<a id="sym-1747200"></a>

## boost::spirit::impl::uint_parser_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 282 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::impl::uint_parser_impl::parse(ScannerT const & scan) const
```

AST · строки 282–297

```
284 Если (!scan.at_end())
286   Объявляет — T n = 0;
287   Объявляет — std::size_t count = 0;
288   Объявляет — typename ScannerT::iterator_t save = scan.first;
289   Если (extract_int<Radix, MinDigits, MaxDigits, positive_accumulate<T, Radix> >::f(scan, n, count))
292     Возвращает scan.create_match(count, n, save, scan.first)
296 Возвращает scan.no_match()
```

<a id="sym-1747201"></a>

## boost::spirit::impl::int_parser_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 324 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::impl::int_parser_impl::parse(ScannerT const & scan) const
```

AST · строки 324–351

```
326 Операция — typedef extract_int<Radix, MinDigits, MaxDigits, negative_accumulate<T, Radix> > extract_int_neg_t;
328 Операция — typedef extract_int<Radix, MinDigits, MaxDigits, positive_accumulate<T, Radix> > extract_int_pos_t;
331 Если (!scan.at_end())
333   Объявляет — T n = 0;
334   Объявляет — std::size_t count = 0;
335   Объявляет — typename ScannerT::iterator_t save = scan.first;
337   Объявляет — bool hit = impl::extract_sign(scan, count);
339   Если (hit)
340     Записывает в hit значение extract_int_neg_t::f(scan, n, count)
341   Иначе
342     Записывает в hit значение extract_int_pos_t::f(scan, n, count)
344   Если (hit)
345     Возвращает scan.create_match(count, n, save, scan.first)
346   Иначе
347     Записывает в scan.first значение save
350 Возвращает scan.no_match()
```

<a id="sym-1747202"></a>

## boost::spirit::impl::real_parser_impl::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 365 · function

```
RT boost::spirit::impl::real_parser_impl::parse_main(ScannerT const & scan) const
```

AST · строки 365–457

```
367 Если (scan.at_end())
368   Возвращает scan.no_match()
369 Объявляет — typename ScannerT::iterator_t save = scan.first;
371 Операция — typedef typename parser_result<sign_parser, ScannerT>::type sign_match_t;
373 Операция — typedef typename parser_result<chlit<>, ScannerT>::type exp_match_t;
376 Объявляет — sign_match_t sign_match = RealPoliciesT::parse_sign(scan);
377 Объявляет — std::size_t count = sign_match ? sign_match.length() : 0;
378 Объявляет — bool neg = sign_match.has_valid_attribute() ? sign_match.value() : false;
381 Объявляет — RT n_match = RealPoliciesT::parse_n(scan);
382 Объявляет — T n = n_match.has_valid_attribute() ? n_match.value() : T(0);
384 Объявляет — bool got_a_number = n_match;
385 Объявляет — exp_match_t e_hit;
387 Если (!got_a_number && !RealPoliciesT::allow_leading_dot)
388   Возвращает scan.no_match()
389 Иначе
390   Обновляет count операцией += с n_match.length()
392 Если (neg)
393   Записывает в n значение -n
395 Если (RealPoliciesT::parse_dot(scan))
401   Если (RT hit = RealPoliciesT::parse_frac_n(scan))
403     Ветка препроцессора — #if !defined(BOOST_NO_STDC_NAMESPACE)
404       Объявляет — using namespace std;
406     Вызывает hit.value(hit.value() * pow(T(10), T(-hit.length())))
408     Если (neg)
409       Обновляет n операцией -= с hit.value()
410     Иначе
411       Обновляет n операцией += с hit.value()
412     Обновляет count операцией += с hit.length() + 1
416   Иначе
416     Если (!got_a_number || !RealPoliciesT::allow_trailing_dot)
418       Возвращает scan.no_match()
420   Записывает в e_hit значение RealPoliciesT::parse_exp(scan)
422 Иначе
427   Если (!got_a_number)
428     Возвращает scan.no_match()
432   Записывает в e_hit значение RealPoliciesT::parse_exp(scan)
433   Если (RealPoliciesT::expect_dot && !e_hit)
434     Возвращает scan.no_match()
437 Если (e_hit)
441   Если (RT e_n_hit = RealPoliciesT::parse_exp_n(scan))
443     Ветка препроцессора — #if !defined(BOOST_NO_STDC_NAMESPACE)
444       Объявляет — using namespace std;
446     Обновляет n операцией *= с pow(T(10), T(e_n_hit.value()))
447     Обновляет count операцией += с e_n_hit.length() + e_hit.length()
449   Иначе
452     Возвращает scan.no_match()
456 Возвращает scan.create_match(count, n, save, scan.first)
```

<a id="sym-1747203"></a>

## boost::spirit::impl::real_parser_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/numerics.ipp, строка 460 · function

```
RT boost::spirit::impl::real_parser_impl::parse(ScannerT const & scan)
```

AST · строки 460–464

```
462 Объявляет — static self_t this_;
463 Возвращает impl::implicit_lexeme_parse<RT>(this_, scan, scan)
```

<a id="sym-1747204"></a>

## boost::spirit::impl::get_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 35 · function

```
IteratorT boost::spirit::impl::get_last(IteratorT first)
```

AST · строки 35–40

```
37 Цикл с условием — while (*first)
38   Операция — first++
39 Возвращает first
```

<a id="sym-1747205"></a>

## boost::spirit::impl::string_parser_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 47 · function

```
RT boost::spirit::impl::string_parser_parse(IteratorT str_first,IteratorT str_last,ScannerT & scan)
```

AST · строки 47–65

```
52 Операция — typedef typename ScannerT::iterator_t iterator_t;
53 Объявляет — iterator_t saved = scan.first;
54 Объявляет — std::size_t slen = str_last - str_first;
56 Цикл с условием — while (str_first != str_last)
58   Если (scan.at_end() || (*str_first != *scan))
59     Возвращает scan.no_match()
60   Операция — ++str_first
61   Операция — ++scan
64 Возвращает scan.create_match(slen, nil_t(), saved, scan.first)
```

<a id="sym-1747206"></a>

## boost::spirit::impl::char_type_char_traits_helper::to_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 104 · function

```
int_type boost::spirit::impl::char_type_char_traits_helper::to_int_type(CharT c)
```

AST · строки 104–107

```
106 Возвращает std::char_traits<CharT>::to_int_type(c)
```

<a id="sym-1747207"></a>

## boost::spirit::impl::char_type_char_traits_helper::to_char_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 109 · function

```
char_type boost::spirit::impl::char_type_char_traits_helper::to_char_type(int_type i)
```

AST · строки 109–112

```
111 Возвращает std::char_traits<CharT>::to_char_type(i)
```

<a id="sym-1747208"></a>

## boost::spirit::impl::char_traits_helper::to_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 121 · function

```
CharT & boost::spirit::impl::char_traits_helper::to_int_type(CharT & c)
```

Границы Ctags · строки 121–124

```
123 Возвращает c
```

<a id="sym-1747209"></a>

## boost::spirit::impl::char_traits_helper::to_char_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 126 · function

```
CharT & boost::spirit::impl::char_traits_helper::to_char_type(CharT & c)
```

Границы Ctags · строки 126–129

```
128 Возвращает c
```

<a id="sym-1747210"></a>

## boost::spirit::impl::to_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 150 · function

```
char_traits_helper<CharT>::int_type boost::spirit::impl::to_int_type(CharT c)
```

AST · строки 150–153

```
152 Возвращает char_traits_helper<CharT>::to_int_type(c)
```

<a id="sym-1747211"></a>

## boost::spirit::impl::to_char_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 157 · function

```
CharT boost::spirit::impl::to_char_type(typename char_traits_helper<CharT>::int_type c)
```

AST · строки 157–160

```
159 Возвращает char_traits_helper<CharT>::to_char_type(c)
```

<a id="sym-1747212"></a>

## boost::spirit::impl::isalnum_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 170 · function

```
bool boost::spirit::impl::isalnum_(CharT c)
```

AST · строки 170–174

```
172 Объявляет — using namespace std;
173 Возвращает isalnum(to_int_type(c)) ? true : false
```

<a id="sym-1747213"></a>

## boost::spirit::impl::isalpha_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 178 · function

```
bool boost::spirit::impl::isalpha_(CharT c)
```

AST · строки 178–182

```
180 Объявляет — using namespace std;
181 Возвращает isalpha(to_int_type(c)) ? true : false
```

<a id="sym-1747214"></a>

## boost::spirit::impl::iscntrl_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 186 · function

```
bool boost::spirit::impl::iscntrl_(CharT c)
```

AST · строки 186–190

```
188 Объявляет — using namespace std;
189 Возвращает iscntrl(to_int_type(c)) ? true : false
```

<a id="sym-1747215"></a>

## boost::spirit::impl::isdigit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 194 · function

```
bool boost::spirit::impl::isdigit_(CharT c)
```

AST · строки 194–198

```
196 Объявляет — using namespace std;
197 Возвращает isdigit(to_int_type(c)) ? true : false
```

<a id="sym-1747216"></a>

## boost::spirit::impl::isgraph_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 202 · function

```
bool boost::spirit::impl::isgraph_(CharT c)
```

AST · строки 202–206

```
204 Объявляет — using namespace std;
205 Возвращает isgraph(to_int_type(c)) ? true : false
```

<a id="sym-1747217"></a>

## boost::spirit::impl::islower_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 210 · function

```
bool boost::spirit::impl::islower_(CharT c)
```

AST · строки 210–214

```
212 Объявляет — using namespace std;
213 Возвращает islower(to_int_type(c)) ? true : false
```

<a id="sym-1747218"></a>

## boost::spirit::impl::isprint_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 218 · function

```
bool boost::spirit::impl::isprint_(CharT c)
```

AST · строки 218–222

```
220 Объявляет — using namespace std;
221 Возвращает isprint(to_int_type(c)) ? true : false
```

<a id="sym-1747219"></a>

## boost::spirit::impl::ispunct_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 226 · function

```
bool boost::spirit::impl::ispunct_(CharT c)
```

AST · строки 226–230

```
228 Объявляет — using namespace std;
229 Возвращает ispunct(to_int_type(c)) ? true : false
```

<a id="sym-1747220"></a>

## boost::spirit::impl::isspace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 234 · function

```
bool boost::spirit::impl::isspace_(CharT c)
```

AST · строки 234–238

```
236 Объявляет — using namespace std;
237 Возвращает isspace(to_int_type(c)) ? true : false
```

<a id="sym-1747221"></a>

## boost::spirit::impl::isupper_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 242 · function

```
bool boost::spirit::impl::isupper_(CharT c)
```

AST · строки 242–246

```
244 Объявляет — using namespace std;
245 Возвращает isupper(to_int_type(c)) ? true : false
```

<a id="sym-1747222"></a>

## boost::spirit::impl::isxdigit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 250 · function

```
bool boost::spirit::impl::isxdigit_(CharT c)
```

AST · строки 250–254

```
252 Объявляет — using namespace std;
253 Возвращает isxdigit(to_int_type(c)) ? true : false
```

<a id="sym-1747223"></a>

## boost::spirit::impl::isblank_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 258 · function

```
bool boost::spirit::impl::isblank_(CharT c)
```

AST · строки 258–261

```
260 Возвращает (c == ' ' || c == '\t')
```

<a id="sym-1747224"></a>

## boost::spirit::impl::tolower_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 265 · function

```
CharT boost::spirit::impl::tolower_(CharT c)
```

AST · строки 265–269

```
267 Объявляет — using namespace std;
268 Возвращает to_char_type<CharT>(tolower(to_int_type(c)))
```

<a id="sym-1747225"></a>

## boost::spirit::impl::toupper_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 273 · function

```
CharT boost::spirit::impl::toupper_(CharT c)
```

AST · строки 273–277

```
275 Объявляет — using namespace std;
276 Возвращает to_char_type<CharT>(toupper(to_int_type(c)))
```

<a id="sym-1747226"></a>

## boost::spirit::impl::isalnum_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 282 · function

```
bool boost::spirit::impl::isalnum_(wchar_t c)
```

AST · строки 282–286

```
284 Объявляет — using namespace std;
285 Возвращает iswalnum(to_int_type(c)) ? true : false
```

<a id="sym-1747227"></a>

## boost::spirit::impl::isalpha_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 289 · function

```
bool boost::spirit::impl::isalpha_(wchar_t c)
```

AST · строки 289–293

```
291 Объявляет — using namespace std;
292 Возвращает iswalpha(to_int_type(c)) ? true : false
```

<a id="sym-1747228"></a>

## boost::spirit::impl::iscntrl_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 296 · function

```
bool boost::spirit::impl::iscntrl_(wchar_t c)
```

AST · строки 296–300

```
298 Объявляет — using namespace std;
299 Возвращает iswcntrl(to_int_type(c)) ? true : false
```

<a id="sym-1747229"></a>

## boost::spirit::impl::isdigit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 303 · function

```
bool boost::spirit::impl::isdigit_(wchar_t c)
```

AST · строки 303–307

```
305 Объявляет — using namespace std;
306 Возвращает iswdigit(to_int_type(c)) ? true : false
```

<a id="sym-1747230"></a>

## boost::spirit::impl::isgraph_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 310 · function

```
bool boost::spirit::impl::isgraph_(wchar_t c)
```

AST · строки 310–314

```
312 Объявляет — using namespace std;
313 Возвращает iswgraph(to_int_type(c)) ? true : false
```

<a id="sym-1747231"></a>

## boost::spirit::impl::islower_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 317 · function

```
bool boost::spirit::impl::islower_(wchar_t c)
```

AST · строки 317–321

```
319 Объявляет — using namespace std;
320 Возвращает iswlower(to_int_type(c)) ? true : false
```

<a id="sym-1747232"></a>

## boost::spirit::impl::isprint_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 324 · function

```
bool boost::spirit::impl::isprint_(wchar_t c)
```

AST · строки 324–328

```
326 Объявляет — using namespace std;
327 Возвращает iswprint(to_int_type(c)) ? true : false
```

<a id="sym-1747233"></a>

## boost::spirit::impl::ispunct_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 331 · function

```
bool boost::spirit::impl::ispunct_(wchar_t c)
```

AST · строки 331–335

```
333 Объявляет — using namespace std;
334 Возвращает iswpunct(to_int_type(c)) ? true : false
```

<a id="sym-1747234"></a>

## boost::spirit::impl::isspace_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 338 · function

```
bool boost::spirit::impl::isspace_(wchar_t c)
```

AST · строки 338–342

```
340 Объявляет — using namespace std;
341 Возвращает iswspace(to_int_type(c)) ? true : false
```

<a id="sym-1747235"></a>

## boost::spirit::impl::isupper_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 345 · function

```
bool boost::spirit::impl::isupper_(wchar_t c)
```

AST · строки 345–349

```
347 Объявляет — using namespace std;
348 Возвращает iswupper(to_int_type(c)) ? true : false
```

<a id="sym-1747236"></a>

## boost::spirit::impl::isxdigit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 352 · function

```
bool boost::spirit::impl::isxdigit_(wchar_t c)
```

AST · строки 352–356

```
354 Объявляет — using namespace std;
355 Возвращает iswxdigit(to_int_type(c)) ? true : false
```

<a id="sym-1747237"></a>

## boost::spirit::impl::isblank_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 359 · function

```
bool boost::spirit::impl::isblank_(wchar_t c)
```

AST · строки 359–362

```
361 Возвращает (c == L' ' || c == L'\t')
```

<a id="sym-1747238"></a>

## boost::spirit::impl::tolower_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 365 · function

```
wchar_t boost::spirit::impl::tolower_(wchar_t c)
```

AST · строки 365–369

```
367 Объявляет — using namespace std;
368 Возвращает to_char_type<wchar_t>(towlower(to_int_type(c)))
```

<a id="sym-1747239"></a>

## boost::spirit::impl::toupper_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 372 · function

```
wchar_t boost::spirit::impl::toupper_(wchar_t c)
```

AST · строки 372–376

```
374 Объявляет — using namespace std;
375 Возвращает to_char_type<wchar_t>(towupper(to_int_type(c)))
```

<a id="sym-1747240"></a>

## boost::spirit::impl::isblank_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/impl/primitives.ipp, строка 379 · function

```
bool boost::spirit::impl::isblank_(bool)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 379–382

```
381 Возвращает false
```

<a id="sym-1747241"></a>

## boost::spirit::uint_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 47 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::uint_parser::parse(ScannerT const & scan) const
```

AST · строки 47–52

```
49 Операция — typedef impl::uint_parser_impl<T, Radix, MinDigits, MaxDigits> impl_t;
50 Операция — typedef typename parser_result<impl_t, ScannerT>::type result_t;
51 Возвращает impl::contiguous_parser_parse<result_t>(impl_t(), scan, scan)
```

<a id="sym-1747242"></a>

## boost::spirit::int_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 78 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::int_parser::parse(ScannerT const & scan) const
```

AST · строки 78–83

```
80 Операция — typedef impl::int_parser_impl<T, Radix, MinDigits, MaxDigits> impl_t;
81 Операция — typedef typename parser_result<impl_t, ScannerT>::type result_t;
82 Возвращает impl::contiguous_parser_parse<result_t>(impl_t(), scan, scan)
```

<a id="sym-1747243"></a>

## boost::spirit::impl::extract_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 115 · prototype

```
bool boost::spirit::impl::extract_sign(ScannerT const & scan,std::size_t & count)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747190)

Комментарий исходника

```
Utility to extract the prefix sign ('-' | '+')
```

<a id="sym-1747244"></a>

## boost::spirit::sign_parser::sign_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 128 · function

```
boost::spirit::sign_parser::sign_parser()
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1747245"></a>

## boost::spirit::sign_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 132 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::sign_parser::parse(ScannerT const & scan) const
```

AST · строки 132–143

```
134 Если (!scan.at_end())
136   Объявляет — std::size_t length;
137   Объявляет — typename ScannerT::iterator_t save(scan.first);
138   Объявляет — bool neg = impl::extract_sign(scan, length);
139   Если (length)
140     Возвращает scan.create_match(1, neg, save, scan.first)
142 Возвращает scan.no_match()
```

<a id="sym-1747246"></a>

## boost::spirit::ureal_parser_policies::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 157 · prototype

```
boost::spirit::ureal_parser_policies::BOOST_STATIC_CONSTANT(bool,allow_leading_dot=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
trailing dot policy suggested suggested by Gustavo Guerra
```

<a id="sym-1747247"></a>

## boost::spirit::ureal_parser_policies::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 158 · prototype

```
boost::spirit::ureal_parser_policies::BOOST_STATIC_CONSTANT(bool,allow_trailing_dot=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747248"></a>

## boost::spirit::ureal_parser_policies::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 159 · prototype

```
boost::spirit::ureal_parser_policies::BOOST_STATIC_CONSTANT(bool,expect_dot=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747249"></a>

## boost::spirit::ureal_parser_policies::parse_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 166 · function

```
match_result<ScannerT,nil_t>::type boost::spirit::ureal_parser_policies::parse_sign(ScannerT & scan)
```

Возвращает результат scan.no_match без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает scan.no_match()
```

<a id="sym-1747250"></a>

## boost::spirit::ureal_parser_policies::parse_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 173 · function

```
parser_result<uint_parser_t,ScannerT>::type boost::spirit::ureal_parser_policies::parse_n(ScannerT & scan)
```

AST · строки 173–176

```
175 Возвращает uint_parser_t().parse(scan)
```

<a id="sym-1747251"></a>

## boost::spirit::ureal_parser_policies::parse_dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 180 · function

```
parser_result<chlit<>,ScannerT>::type boost::spirit::ureal_parser_policies::parse_dot(ScannerT & scan)
```

AST · строки 180–183

```
182 Возвращает ch_p('.').parse(scan)
```

<a id="sym-1747252"></a>

## boost::spirit::ureal_parser_policies::parse_frac_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 187 · function

```
parser_result<uint_parser_t,ScannerT>::type boost::spirit::ureal_parser_policies::parse_frac_n(ScannerT & scan)
```

AST · строки 187–190

```
189 Возвращает uint_parser_t().parse(scan)
```

<a id="sym-1747253"></a>

## boost::spirit::ureal_parser_policies::parse_exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 194 · function

```
parser_result<chlit<>,ScannerT>::type boost::spirit::ureal_parser_policies::parse_exp(ScannerT & scan)
```

AST · строки 194–197

```
196 Возвращает as_lower_d['e'].parse(scan)
```

<a id="sym-1747254"></a>

## boost::spirit::ureal_parser_policies::parse_exp_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 201 · function

```
parser_result<int_parser_t,ScannerT>::type boost::spirit::ureal_parser_policies::parse_exp_n(ScannerT & scan)
```

AST · строки 201–204

```
203 Возвращает int_parser_t().parse(scan)
```

<a id="sym-1747255"></a>

## boost::spirit::real_parser_policies::parse_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 212 · function

```
parser_result<sign_parser,ScannerT>::type boost::spirit::real_parser_policies::parse_sign(ScannerT & scan)
```

Возвращает результат sign_p.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает sign_p.parse(scan)
```

<a id="sym-1747256"></a>

## boost::spirit::real_parser::real_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 238 · function

```
boost::spirit::real_parser::real_parser()
```

AST · строки 238–238

```
238 Пустое тело функции.
```

<a id="sym-1747257"></a>

## boost::spirit::real_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 242 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::real_parser::parse(ScannerT const & scan) const
```

AST · строки 242–246

```
244 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
245 Возвращает impl::real_parser_impl<result_t, T, RealPoliciesT>::parse(scan)
```

<a id="sym-1747258"></a>

## boost::spirit::strict_ureal_parser_policies::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 268 · prototype

```
boost::spirit::strict_ureal_parser_policies::BOOST_STATIC_CONSTANT(bool,expect_dot=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747259"></a>

## boost::spirit::strict_real_parser_policies::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/numerics.hpp, строка 274 · prototype

```
boost::spirit::strict_real_parser_policies::BOOST_STATIC_CONSTANT(bool,expect_dot=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747260"></a>

## boost::spirit::char_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 48 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::char_parser::parse(ScannerT const & scan) const
```

AST с фрагментами · строки 48–70

```
50 Операция — typedef typename ScannerT::value_t value_t;
51 Операция — typedef typename ScannerT::iterator_t iterator_t;
52 Операция — typedef scanner_policies< no_skipper_iteration_policy< BOOST_DEDUCED_TYPENAME ScannerT::iteration_policy_t>, BOOST_DEDUCED_TYPENAME ScannerT::match_policy_t, BOOST_DEDUCED_TYPENAME ScannerT::action_policy_t > policies_t;
59 Если (!scan.at_end())
61   Объявляет — value_t ch = *scan;
62   Если (this->derived().test(ch))
64     Объявляет — iterator_t save(scan.first);
65     Операция — ++scan.change_policies(policies_t(scan))
66     Возвращает scan.create_match(1, ch, save, scan.first)
69 Возвращает scan.no_match()
```

<a id="sym-1747261"></a>

## boost::spirit::negated_char_parser::negated_char_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 85 · function

```
boost::spirit::negated_char_parser::negated_char_parser(positive_t const & p)
```

AST · строки 85–86

```
86 Инициализирует — : positive(p.derived())
86 Пустое тело функции.
```

<a id="sym-1747262"></a>

## boost::spirit::negated_char_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 89 · function

```
bool boost::spirit::negated_char_parser::test(T ch) const
```

AST · строки 89–92

```
91 Возвращает !positive.test(ch)
```

<a id="sym-1747263"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 99 · function

```
negated_char_parser<ParserT> boost::spirit::operator ~(char_parser<ParserT> const & p)
```

AST · строки 99–102

```
101 Возвращает negated_char_parser<ParserT>(p.derived())
```

<a id="sym-1747264"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 106 · function

```
ParserT boost::spirit::operator ~(negated_char_parser<ParserT> const & n)
```

AST · строки 106–109

```
108 Возвращает n.positive
```

<a id="sym-1747265"></a>

## boost::spirit::chlit::chlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 119 · function

```
boost::spirit::chlit::chlit(CharT ch_)
```

AST · строки 119–120

```
120 Инициализирует — : ch(ch_)
120 Пустое тело функции.
```

<a id="sym-1747266"></a>

## boost::spirit::chlit::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 123 · function

```
bool boost::spirit::chlit::test(T ch_) const
```

Результат определяет оператор == для левого операнда ch_ и правого операнда ch.

AST · строки 123–126

```
125 Возвращает ch_ == ch
```

<a id="sym-1747267"></a>

## boost::spirit::ch_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 133 · function

```
chlit<CharT> boost::spirit::ch_p(CharT ch)
```

AST · строки 133–136

```
135 Возвращает chlit<CharT>(ch)
```

<a id="sym-1747268"></a>

## boost::spirit::ch_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 141 · function

```
chlit<CharT> boost::spirit::ch_p(CharT const (& str)[N])
```

AST · строки 141–147

```
145 Вызывает BOOST_STATIC_ASSERT(N < 3)
146 Возвращает chlit<CharT>(str[0])
```

<a id="sym-1747269"></a>

## boost::spirit::range::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 157 · function

```
boost::spirit::range::range(CharT first_,CharT last_)
```

AST · строки 157–161

```
158 Инициализирует — : first(first_), last(last_)
160 Вызывает BOOST_SPIRIT_ASSERT(!(last < first))
```

<a id="sym-1747270"></a>

## boost::spirit::range::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 164 · function

```
bool boost::spirit::range::test(T ch) const
```

AST · строки 164–167

```
166 Возвращает !(CharT(ch) < first) && !(last < CharT(ch))
```

<a id="sym-1747271"></a>

## boost::spirit::range_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 175 · function

```
range<CharT> boost::spirit::range_p(CharT first,CharT last)
```

AST · строки 175–178

```
177 Возвращает range<CharT>(first, last)
```

<a id="sym-1747272"></a>

## boost::spirit::chseq::chseq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 192 · function

```
boost::spirit::chseq::chseq(IteratorT first_,IteratorT last_)
```

AST · строки 192–193

```
193 Инициализирует — : first(first_), last(last_)
193 Пустое тело функции.
```

<a id="sym-1747273"></a>

## boost::spirit::chseq::chseq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 195 · function

```
boost::spirit::chseq::chseq(IteratorT first_)
```

AST · строки 195–196

```
196 Инициализирует — : first(first_), last(impl::get_last(first_))
196 Пустое тело функции.
```

<a id="sym-1747274"></a>

## boost::spirit::chseq::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 200 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::chseq::parse(ScannerT const & scan) const
```

AST · строки 200–208

```
202 Операция — typedef typename boost::unwrap_reference<IteratorT>::type striter_t;
203 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
204 Возвращает impl::string_parser_parse<result_t>( striter_t(first), striter_t(last), scan)
```

<a id="sym-1747275"></a>

## boost::spirit::chseq_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 218 · function

```
chseq<CharT const * > boost::spirit::chseq_p(CharT const * str)
```

AST · строки 218–221

```
220 Возвращает chseq<CharT const*>(str)
```

<a id="sym-1747276"></a>

## boost::spirit::chseq_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 225 · function

```
chseq<IteratorT> boost::spirit::chseq_p(IteratorT first,IteratorT last)
```

AST · строки 225–228

```
227 Возвращает chseq<IteratorT>(first, last)
```

<a id="sym-1747277"></a>

## boost::spirit::strlit::strlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 242 · function

```
boost::spirit::strlit::strlit(IteratorT first,IteratorT last)
```

AST · строки 242–243

```
243 Инициализирует — : seq(first, last)
243 Пустое тело функции.
```

<a id="sym-1747278"></a>

## boost::spirit::strlit::strlit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 245 · function

```
boost::spirit::strlit::strlit(IteratorT first)
```

AST · строки 245–246

```
246 Инициализирует — : seq(first)
246 Пустое тело функции.
```

<a id="sym-1747279"></a>

## boost::spirit::strlit::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 250 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::strlit::parse(ScannerT const & scan) const
```

AST · строки 250–255

```
252 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
253 Возвращает impl::contiguous_parser_parse<result_t> (seq, scan, scan)
```

<a id="sym-1747280"></a>

## boost::spirit::str_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 264 · function

```
strlit<CharT const * > boost::spirit::str_p(CharT const * str)
```

AST · строки 264–267

```
266 Возвращает strlit<CharT const*>(str)
```

<a id="sym-1747281"></a>

## boost::spirit::str_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 271 · function

```
strlit<CharT * > boost::spirit::str_p(CharT * str)
```

AST · строки 271–274

```
273 Возвращает strlit<CharT *>(str)
```

<a id="sym-1747282"></a>

## boost::spirit::str_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 278 · function

```
strlit<IteratorT> boost::spirit::str_p(IteratorT first,IteratorT last)
```

AST · строки 278–281

```
280 Возвращает strlit<IteratorT>(first, last)
```

<a id="sym-1747283"></a>

## boost::spirit::str_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 286 · function

```
chlit<CharT> boost::spirit::str_p(CharT ch)
```

AST · строки 286–289

```
288 Возвращает chlit<CharT>(ch)
```

<a id="sym-1747284"></a>

## boost::spirit::nothing_parser::nothing_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 300 · function

```
boost::spirit::nothing_parser::nothing_parser()
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-1747285"></a>

## boost::spirit::nothing_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 304 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::nothing_parser::parse(ScannerT const & scan) const
```

Возвращает результат scan.no_match без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает scan.no_match()
```

<a id="sym-1747286"></a>

## boost::spirit::anychar_parser::anychar_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 321 · function

```
boost::spirit::anychar_parser::anychar_parser()
```

AST · строки 321–321

```
321 Пустое тело функции.
```

<a id="sym-1747287"></a>

## boost::spirit::anychar_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 324 · function

```
bool boost::spirit::anychar_parser::test(CharT) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 324–327

```
326 Возвращает true
```

<a id="sym-1747288"></a>

## boost::spirit::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 333 · function

```
nothing_parser boost::spirit::operator ~(anychar_parser)
```

AST · строки 333–336

```
335 Возвращает nothing_p
```

<a id="sym-1747289"></a>

## boost::spirit::alnum_parser::alnum_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 347 · function

```
boost::spirit::alnum_parser::alnum_parser()
```

AST · строки 347–347

```
347 Пустое тело функции.
```

<a id="sym-1747290"></a>

## boost::spirit::alnum_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 350 · function

```
bool boost::spirit::alnum_parser::test(CharT ch) const
```

Возвращает результат impl::isalnum_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает impl::isalnum_(ch)
```

<a id="sym-1747291"></a>

## boost::spirit::alpha_parser::alpha_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 367 · function

```
boost::spirit::alpha_parser::alpha_parser()
```

AST · строки 367–367

```
367 Пустое тело функции.
```

<a id="sym-1747292"></a>

## boost::spirit::alpha_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 370 · function

```
bool boost::spirit::alpha_parser::test(CharT ch) const
```

Возвращает результат impl::isalpha_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает impl::isalpha_(ch)
```

<a id="sym-1747293"></a>

## boost::spirit::cntrl_parser::cntrl_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 387 · function

```
boost::spirit::cntrl_parser::cntrl_parser()
```

AST · строки 387–387

```
387 Пустое тело функции.
```

<a id="sym-1747294"></a>

## boost::spirit::cntrl_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 390 · function

```
bool boost::spirit::cntrl_parser::test(CharT ch) const
```

Возвращает результат impl::iscntrl_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает impl::iscntrl_(ch)
```

<a id="sym-1747295"></a>

## boost::spirit::digit_parser::digit_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 407 · function

```
boost::spirit::digit_parser::digit_parser()
```

AST · строки 407–407

```
407 Пустое тело функции.
```

<a id="sym-1747296"></a>

## boost::spirit::digit_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 410 · function

```
bool boost::spirit::digit_parser::test(CharT ch) const
```

Возвращает результат impl::isdigit_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает impl::isdigit_(ch)
```

<a id="sym-1747297"></a>

## boost::spirit::graph_parser::graph_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 427 · function

```
boost::spirit::graph_parser::graph_parser()
```

AST · строки 427–427

```
427 Пустое тело функции.
```

<a id="sym-1747298"></a>

## boost::spirit::graph_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 430 · function

```
bool boost::spirit::graph_parser::test(CharT ch) const
```

Возвращает результат impl::isgraph_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает impl::isgraph_(ch)
```

<a id="sym-1747299"></a>

## boost::spirit::lower_parser::lower_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 447 · function

```
boost::spirit::lower_parser::lower_parser()
```

AST · строки 447–447

```
447 Пустое тело функции.
```

<a id="sym-1747300"></a>

## boost::spirit::lower_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 450 · function

```
bool boost::spirit::lower_parser::test(CharT ch) const
```

Возвращает результат impl::islower_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает impl::islower_(ch)
```

<a id="sym-1747301"></a>

## boost::spirit::print_parser::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 467 · function

```
boost::spirit::print_parser::print_parser()
```

AST · строки 467–467

```
467 Пустое тело функции.
```

<a id="sym-1747302"></a>

## boost::spirit::print_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 470 · function

```
bool boost::spirit::print_parser::test(CharT ch) const
```

Возвращает результат impl::isprint_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает impl::isprint_(ch)
```

<a id="sym-1747303"></a>

## boost::spirit::punct_parser::punct_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 487 · function

```
boost::spirit::punct_parser::punct_parser()
```

AST · строки 487–487

```
487 Пустое тело функции.
```

<a id="sym-1747304"></a>

## boost::spirit::punct_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 490 · function

```
bool boost::spirit::punct_parser::test(CharT ch) const
```

Возвращает результат impl::ispunct_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–493

```
492 Возвращает impl::ispunct_(ch)
```

<a id="sym-1747305"></a>

## boost::spirit::blank_parser::blank_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 507 · function

```
boost::spirit::blank_parser::blank_parser()
```

AST · строки 507–507

```
507 Пустое тело функции.
```

<a id="sym-1747306"></a>

## boost::spirit::blank_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 510 · function

```
bool boost::spirit::blank_parser::test(CharT ch) const
```

Возвращает результат impl::isblank_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает impl::isblank_(ch)
```

<a id="sym-1747307"></a>

## boost::spirit::space_parser::space_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 527 · function

```
boost::spirit::space_parser::space_parser()
```

AST · строки 527–527

```
527 Пустое тело функции.
```

<a id="sym-1747308"></a>

## boost::spirit::space_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 530 · function

```
bool boost::spirit::space_parser::test(CharT ch) const
```

Возвращает результат impl::isspace_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–533

```
532 Возвращает impl::isspace_(ch)
```

<a id="sym-1747309"></a>

## boost::spirit::upper_parser::upper_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 547 · function

```
boost::spirit::upper_parser::upper_parser()
```

AST · строки 547–547

```
547 Пустое тело функции.
```

<a id="sym-1747310"></a>

## boost::spirit::upper_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 550 · function

```
bool boost::spirit::upper_parser::test(CharT ch) const
```

Возвращает результат impl::isupper_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает impl::isupper_(ch)
```

<a id="sym-1747311"></a>

## boost::spirit::xdigit_parser::xdigit_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 567 · function

```
boost::spirit::xdigit_parser::xdigit_parser()
```

AST · строки 567–567

```
567 Пустое тело функции.
```

<a id="sym-1747312"></a>

## boost::spirit::xdigit_parser::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 570 · function

```
bool boost::spirit::xdigit_parser::test(CharT ch) const
```

Возвращает результат impl::isxdigit_ с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–573

```
572 Возвращает impl::isxdigit_(ch)
```

<a id="sym-1747313"></a>

## boost::spirit::eol_parser::eol_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 587 · function

```
boost::spirit::eol_parser::eol_parser()
```

AST · строки 587–587

```
587 Пустое тело функции.
```

<a id="sym-1747314"></a>

## boost::spirit::eol_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 591 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::eol_parser::parse(ScannerT const & scan) const
```

AST с фрагментами · строки 591–619

```
593 Операция — typedef scanner_policies< no_skipper_iteration_policy< BOOST_DEDUCED_TYPENAME ScannerT::iteration_policy_t>, BOOST_DEDUCED_TYPENAME ScannerT::match_policy_t, BOOST_DEDUCED_TYPENAME ScannerT::action_policy_t > policies_t;
600 Объявляет — typename ScannerT::iterator_t save = scan.first;
601 Объявляет — std::size_t len = 0;
603 Если (!scan.at_end() && *scan == '\r')
605   Операция — ++scan.change_policies(policies_t(scan))
606   Операция — ++len
610 Если (scan.first != scan.last && *scan == '\n')
612   Операция — ++scan.change_policies(policies_t(scan))
613   Операция — ++len
616 Если (len)
617   Возвращает scan.create_match(len, nil_t(), save, scan.first)
618 Возвращает scan.no_match()
```

<a id="sym-1747315"></a>

## boost::spirit::end_parser::end_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 633 · function

```
boost::spirit::end_parser::end_parser()
```

AST · строки 633–633

```
633 Пустое тело функции.
```

<a id="sym-1747316"></a>

## boost::spirit::end_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 637 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::end_parser::parse(ScannerT const & scan) const
```

AST · строки 637–642

```
639 Если (scan.at_end())
640   Возвращает scan.empty_match()
641 Возвращает scan.no_match()
```

<a id="sym-1747317"></a>

## boost::spirit::pizza_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/primitives/primitives.hpp, строка 653 · function

```
strlit<char const * > const boost::spirit::pizza_p(char const * your_favorite_pizza)
```

AST · строки 653–656

```
655 Возвращает your_favorite_pizza
```

<a id="sym-1747318"></a>

## boost::spirit::impl::safe_bool_impl::stub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/safe_bool.hpp, строка 28 · function

```
void boost::spirit::impl::safe_bool_impl::stub(T *)
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1747319"></a>

## boost::spirit::safe_bool::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/safe_bool.hpp, строка 46 · function

```
boost::spirit::safe_bool::operator bool_type() const
```

Границы Ctags · строки 46–50

```
48 Возвращает static_cast<const DerivedT*>(this)->operator_bool() ? &impl_t::stub : 0
```

<a id="sym-1747320"></a>

## boost::spirit::safe_bool::operator bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/safe_bool.hpp, строка 52 · function

```
boost::spirit::safe_bool::operator bool_type()
```

Границы Ctags · строки 52–56

```
54 Возвращает static_cast<DerivedT*>(this)->operator_bool() ? &impl_t::stub : 0
```

<a id="sym-1747321"></a>

## boost::spirit::impl::skipper_skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/impl/skipper.ipp, строка 25 · function

```
void boost::spirit::impl::skipper_skip(ST const & s,ScannerT const & scan,skipper_iteration_policy<BaseT> const &)
```

AST с фрагментами · строки 25–50

```
30 Операция — typedef scanner_policies< no_skipper_iteration_policy< BOOST_DEDUCED_TYPENAME ScannerT::iteration_policy_t>, BOOST_DEDUCED_TYPENAME ScannerT::match_policy_t, BOOST_DEDUCED_TYPENAME ScannerT::action_policy_t > policies_t;
37 Объявляет — scanner<BOOST_DEDUCED_TYPENAME ScannerT::iterator_t, policies_t> scan2(scan.first, scan.last, policies_t(scan));
39 Операция — typedef typename ScannerT::iterator_t iterator_t;
41 Цикл — for (;;)
43   Объявляет — iterator_t save = scan.first;
44   Если (!s.parse(scan2))
46     Записывает в scan.first значение save
47     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1747322"></a>

## boost::spirit::impl::skipper_skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/impl/skipper.ipp, строка 54 · function

```
void boost::spirit::impl::skipper_skip(ST const & s,ScannerT const & scan,no_skipper_iteration_policy<BaseT> const &)
```

AST · строки 54–69

```
59 Цикл — for (;;)
61   Операция — typedef typename ScannerT::iterator_t iterator_t;
62   Объявляет — iterator_t save = scan.first;
63   Если (!s.parse(scan))
65     Записывает в scan.first значение save
66     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1747323"></a>

## boost::spirit::impl::skipper_skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/impl/skipper.ipp, строка 73 · function

```
void boost::spirit::impl::skipper_skip(ST const & s,ScannerT const & scan,iteration_policy const &)
```

AST · строки 73–88

```
78 Цикл — for (;;)
80   Операция — typedef typename ScannerT::iterator_t iterator_t;
81   Объявляет — iterator_t save = scan.first;
82   Если (!s.parse(scan))
84     Записывает в scan.first значение save
85     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1747324"></a>

## boost::spirit::impl::phrase_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/impl/skipper.ipp, строка 95 · function

```
parse_info<IteratorT> boost::spirit::impl::phrase_parser::parse(IteratorT const & first_,IteratorT const & last,ParserT const & p,SkipT const & skip)
```

AST · строки 95–113

```
101 Операция — typedef skip_parser_iteration_policy<SkipT> it_policy_t;
102 Операция — typedef scanner_policies<it_policy_t> scan_policies_t;
103 Операция — typedef scanner<IteratorT, scan_policies_t> scanner_t;
105 Объявляет — it_policy_t iter_policy(skip);
106 Объявляет — scan_policies_t policies(iter_policy);
107 Объявляет — IteratorT first = first_;
108 Объявляет — scanner_t scan(first, last, policies);
109 Объявляет — match<nil_t> hit = p.parse(scan);
110 Возвращает parse_info<IteratorT>( first, hit, hit && (first == last), hit.length())
```

<a id="sym-1747325"></a>

## boost::spirit::impl::phrase_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/impl/skipper.ipp, строка 121 · function

```
parse_info<IteratorT> boost::spirit::impl::phrase_parser::parse(IteratorT const & first_,IteratorT const & last,ParserT const & p,space_parser const &)
```

AST · строки 121–137

```
127 Операция — typedef skipper_iteration_policy<> it_policy_t;
128 Операция — typedef scanner_policies<it_policy_t> scan_policies_t;
129 Операция — typedef scanner<IteratorT, scan_policies_t> scanner_t;
131 Объявляет — IteratorT first = first_;
132 Объявляет — scanner_t scan(first, last);
133 Объявляет — match<nil_t> hit = p.parse(scan);
134 Возвращает parse_info<IteratorT>( first, hit, hit && (first == last), hit.length())
```

<a id="sym-1747326"></a>

## boost::spirit::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/impl/skipper.ipp, строка 148 · function

```
parse_info<IteratorT> boost::spirit::parse(IteratorT const & first,IteratorT const & last,parser<ParserT> const & p,parser<SkipT> const & skip)
```

AST · строки 148–156

```
154 Возвращает impl::phrase_parser<SkipT>:: parse(first, last, p.derived(), skip.derived())
```

<a id="sym-1747327"></a>

## boost::spirit::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/impl/skipper.ipp, строка 165 · function

```
parse_info<CharT const * > boost::spirit::parse(CharT const * str,parser<ParserT> const & p,parser<SkipT> const & skip)
```

AST · строки 165–174

```
170 Объявляет — CharT const* last = str;
171 Цикл с условием — while (*last)
172   Операция — last++
173 Возвращает parse(str, last, p, skip)
```

<a id="sym-1747328"></a>

## boost::spirit::iteration_policy::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 32 · function

```
void boost::spirit::iteration_policy::advance(ScannerT const & scan) const
```

AST · строки 32–35

```
34 Операция — ++scan.first
```

<a id="sym-1747329"></a>

## boost::spirit::iteration_policy::at_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 38 · function

```
bool boost::spirit::iteration_policy::at_end(ScannerT const & scan) const
```

Результат определяет оператор == для левого операнда scan.first и правого операнда scan.last.

AST · строки 38–41

```
40 Возвращает scan.first == scan.last
```

<a id="sym-1747330"></a>

## boost::spirit::iteration_policy::filter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 44 · function

```
T boost::spirit::iteration_policy::filter(T ch) const
```

AST · строки 44–47

```
46 Возвращает ch
```

<a id="sym-1747331"></a>

## boost::spirit::iteration_policy::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 51 · function

```
ScannerT::ref_t boost::spirit::iteration_policy::get(ScannerT const & scan) const
```

AST · строки 51–54

```
53 Возвращает *scan.first
```

<a id="sym-1747332"></a>

## boost::spirit::match_policy::no_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 68 · function

```
const match<nil_t> boost::spirit::match_policy::no_match() const
```

AST · строки 68–71

```
70 Возвращает match<nil_t>()
```

<a id="sym-1747333"></a>

## boost::spirit::match_policy::empty_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 74 · function

```
const match<nil_t> boost::spirit::match_policy::empty_match() const
```

AST · строки 74–77

```
76 Возвращает match<nil_t>(0, nil_t())
```

<a id="sym-1747334"></a>

## boost::spirit::match_policy::create_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 81 · function

```
match<AttrT> boost::spirit::match_policy::create_match(std::size_t length,AttrT const & val,IteratorT const &,IteratorT const &) const
```

AST · строки 81–88

```
87 Возвращает match<AttrT>(length, val)
```

<a id="sym-1747335"></a>

## boost::spirit::match_policy::group_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 91 · function

```
void boost::spirit::match_policy::group_match(MatchT &,parser_id const &,IteratorT const &,IteratorT const &) const
```

AST · строки 91–95

```
95 Пустое тело функции.
```

<a id="sym-1747336"></a>

## boost::spirit::match_policy::concat_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 98 · function

```
void boost::spirit::match_policy::concat_match(Match1T & l,Match2T const & r) const
```

Передаёт управление l.concat с аргументами r. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает l.concat(r)
```

<a id="sym-1747337"></a>

## boost::spirit::attributed_action_policy::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 125 · function

```
void boost::spirit::attributed_action_policy::call(ActorT const & actor,AttrT & val,IteratorT const &,IteratorT const &)
```

Передаёт управление actor с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 125–132

```
131 Вызывает actor(val)
```

<a id="sym-1747338"></a>

## boost::spirit::attributed_action_policy::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 141 · function

```
void boost::spirit::attributed_action_policy::call(ActorT const & actor,nil_t,IteratorT const & first,IteratorT const & last)
```

Передаёт управление actor с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 141–148

```
147 Вызывает actor(first, last)
```

<a id="sym-1747339"></a>

## boost::spirit::action_policy::do_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 156 · function

```
void boost::spirit::action_policy::do_action(ActorT const & actor,AttrT & val,IteratorT const & first,IteratorT const & last) const
```

AST · строки 156–163

```
162 Вызывает attributed_action_policy<AttrT>::call(actor, val, first, last)
```

<a id="sym-1747340"></a>

## boost::spirit::scanner_policies::scanner_policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 184 · function

```
boost::spirit::scanner_policies::scanner_policies(IterationPolicyT const & i_policy=IterationPolicyT (),MatchPolicyT const & m_policy=MatchPolicyT (),ActionPolicyT const & a_policy=ActionPolicyT ())
```

AST · строки 184–190

```
188 Инициализирует — : IterationPolicyT(i_policy) , MatchPolicyT(m_policy) , ActionPolicyT(a_policy)
190 Пустое тело функции.
```

<a id="sym-1747341"></a>

## boost::spirit::scanner_policies::scanner_policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 193 · function

```
boost::spirit::scanner_policies::scanner_policies(ScannerPoliciesT const & policies)
```

AST · строки 193–196

```
194 Инициализирует — : IterationPolicyT(policies) , MatchPolicyT(policies) , ActionPolicyT(policies)
196 Пустое тело функции.
```

<a id="sym-1747342"></a>

## boost::spirit::scanner::scanner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 228 · function

```
boost::spirit::scanner::scanner(IteratorT & first_,iter_param_t last_,PoliciesT const & policies=PoliciesT ())
```

AST · строки 228–235

```
232 Инициализирует — : PoliciesT(policies), first(first_), last(last_)
234 Вызывает at_end()
```

<a id="sym-1747343"></a>

## boost::spirit::scanner::scanner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 237 · function

```
boost::spirit::scanner::scanner(scanner const & other)
```

AST · строки 237–238

```
238 Инициализирует — : PoliciesT(other), first(other.first), last(other.last)
238 Пустое тело функции.
```

<a id="sym-1747344"></a>

## boost::spirit::scanner::scanner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 240 · function

```
boost::spirit::scanner::scanner(scanner const & other,IteratorT & first_)
```

AST · строки 240–241

```
241 Инициализирует — : PoliciesT(other), first(first_), last(other.last)
241 Пустое тело функции.
```

<a id="sym-1747345"></a>

## boost::spirit::scanner::scanner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 244 · function

```
boost::spirit::scanner::scanner(scanner<IteratorT,PoliciesT1> const & other)
```

AST · строки 244–245

```
245 Инициализирует — : PoliciesT(other), first(other.first), last(other.last)
245 Пустое тело функции.
```

<a id="sym-1747346"></a>

## boost::spirit::scanner::at_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 248 · function

```
bool boost::spirit::scanner::at_end() const
```

AST · строки 248–252

```
250 Операция — typedef typename PoliciesT::iteration_policy_t iteration_policy_type;
251 Возвращает iteration_policy_type::at_end(*this)
```

<a id="sym-1747347"></a>

## boost::spirit::scanner::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 255 · function

```
value_t boost::spirit::scanner::operator *() const
```

AST · строки 255–259

```
257 Операция — typedef typename PoliciesT::iteration_policy_t iteration_policy_type;
258 Возвращает iteration_policy_type::filter(iteration_policy_type::get(*this))
```

<a id="sym-1747348"></a>

## boost::spirit::scanner::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 262 · function

```
scanner const & boost::spirit::scanner::operator ++() const
```

AST · строки 262–267

```
264 Операция — typedef typename PoliciesT::iteration_policy_t iteration_policy_type;
265 Вызывает iteration_policy_type::advance(*this)
266 Возвращает *this
```

<a id="sym-1747349"></a>

## boost::spirit::scanner::change_policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 277 · function

```
scanner<IteratorT,PoliciesT2> boost::spirit::scanner::change_policies(PoliciesT2 const & policies) const
```

AST · строки 277–280

```
279 Возвращает scanner<IteratorT, PoliciesT2>(first, last, policies)
```

<a id="sym-1747350"></a>

## boost::spirit::scanner::change_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 290 · function

```
scanner<IteratorT2,PoliciesT> boost::spirit::scanner::change_iterator(IteratorT2 const & first_,IteratorT2 const & last_) const
```

AST · строки 290–293

```
292 Возвращает scanner<IteratorT2, PoliciesT>(first_, last_, *this)
```

<a id="sym-1747351"></a>

## boost::spirit::scanner::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/scanner.hpp, строка 301 · prototype

```
scanner & boost::spirit::scanner::operator =(scanner const & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747352"></a>

## boost::spirit::skipper_iteration_policy::skipper_iteration_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 34 · function

```
boost::spirit::skipper_iteration_policy::skipper_iteration_policy()
```

AST · строки 34–35

```
35 Инициализирует — : BaseT()
35 Пустое тело функции.
```

<a id="sym-1747353"></a>

## boost::spirit::skipper_iteration_policy::skipper_iteration_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 38 · function

```
boost::spirit::skipper_iteration_policy::skipper_iteration_policy(PolicyT const & other)
```

AST · строки 38–39

```
39 Инициализирует — : BaseT(other)
39 Пустое тело функции.
```

<a id="sym-1747354"></a>

## boost::spirit::skipper_iteration_policy::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 43 · function

```
void boost::spirit::skipper_iteration_policy::advance(ScannerT const & scan) const
```

AST · строки 43–47

```
45 Вызывает BaseT::advance(scan)
46 Вызывает scan.skip(scan)
```

<a id="sym-1747355"></a>

## boost::spirit::skipper_iteration_policy::at_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 51 · function

```
bool boost::spirit::skipper_iteration_policy::at_end(ScannerT const & scan) const
```

AST · строки 51–55

```
53 Вызывает scan.skip(scan)
54 Возвращает BaseT::at_end(scan)
```

<a id="sym-1747356"></a>

## boost::spirit::skipper_iteration_policy::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 59 · function

```
void boost::spirit::skipper_iteration_policy::skip(ScannerT const & scan) const
```

AST · строки 59–63

```
61 Цикл с условием — while (!BaseT::at_end(scan) && impl::isspace_(BaseT::get(scan)))
62   Вызывает BaseT::advance(scan)
```

<a id="sym-1747357"></a>

## boost::spirit::no_skipper_iteration_policy::no_skipper_iteration_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 76 · function

```
boost::spirit::no_skipper_iteration_policy::no_skipper_iteration_policy()
```

AST · строки 76–77

```
77 Инициализирует — : BaseT()
77 Пустое тело функции.
```

<a id="sym-1747358"></a>

## boost::spirit::no_skipper_iteration_policy::no_skipper_iteration_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 80 · function

```
boost::spirit::no_skipper_iteration_policy::no_skipper_iteration_policy(PolicyT const & other)
```

AST · строки 80–81

```
81 Инициализирует — : BaseT(other)
81 Пустое тело функции.
```

<a id="sym-1747359"></a>

## boost::spirit::no_skipper_iteration_policy::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 85 · function

```
void boost::spirit::no_skipper_iteration_policy::skip(ScannerT const &) const
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1747360"></a>

## boost::spirit::impl::skipper_skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 97 · prototype

```
void boost::spirit::impl::skipper_skip(ST const & s,ScannerT const & scan,skipper_iteration_policy<BaseT> const &)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747321)

<a id="sym-1747361"></a>

## boost::spirit::impl::skipper_skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 104 · prototype

```
void boost::spirit::impl::skipper_skip(ST const & s,ScannerT const & scan,no_skipper_iteration_policy<BaseT> const &)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747322)

<a id="sym-1747362"></a>

## boost::spirit::impl::skipper_skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 111 · prototype

```
void boost::spirit::impl::skipper_skip(ST const & s,ScannerT const & scan,iteration_policy const &)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747323)

<a id="sym-1747363"></a>

## boost::spirit::skip_parser_iteration_policy::skip_parser_iteration_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 124 · function

```
boost::spirit::skip_parser_iteration_policy::skip_parser_iteration_policy(ParserT const & skip_parser,base_t const & base=base_t ())
```

AST · строки 124–127

```
127 Инициализирует — : base_t(base), subject(skip_parser)
127 Пустое тело функции.
```

<a id="sym-1747364"></a>

## boost::spirit::skip_parser_iteration_policy::skip_parser_iteration_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 130 · function

```
boost::spirit::skip_parser_iteration_policy::skip_parser_iteration_policy(PolicyT const & other)
```

AST · строки 130–131

```
131 Инициализирует — : base_t(other), subject(other.skipper())
131 Пустое тело функции.
```

<a id="sym-1747365"></a>

## boost::spirit::skip_parser_iteration_policy::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 135 · function

```
void boost::spirit::skip_parser_iteration_policy::skip(ScannerT const & scan) const
```

Передаёт управление impl::skipper_skip с аргументами subject, scan, scan. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает impl::skipper_skip(subject, scan, scan)
```

<a id="sym-1747366"></a>

## boost::spirit::skip_parser_iteration_policy::skipper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 141 · function

```
ParserT const & boost::spirit::skip_parser_iteration_policy::skipper() const
```

AST · строки 141–144

```
143 Возвращает subject
```

<a id="sym-1747367"></a>

## boost::spirit::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 158 · prototype

```
parse_info<IteratorT> boost::spirit::parse(IteratorT const & first,IteratorT const & last,parser<ParserT> const & p,parser<SkipT> const & skip)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747326)

<a id="sym-1747368"></a>

## boost::spirit::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/scanner/skipper.hpp, строка 171 · prototype

```
parse_info<CharT const * > boost::spirit::parse(CharT const * str,parser<ParserT> const & p,parser<SkipT> const & skip)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747327)

<a id="sym-1747369"></a>

## boost::spirit::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/typeof.hpp, строка 333 · prototype

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN nil_t & boost::spirit::operator *(nil_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747370"></a>

## boost::spirit::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/core/typeof.hpp, строка 334 · prototype

```
nil_t & boost::spirit::operator +(nil_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747371"></a>

## boost::spirit::impl::token_printer_aux_for_chars::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 43 · function

```
void boost::spirit::impl::token_printer_aux_for_chars::print(std::ostream & o,CharT c)
```

AST · строки 43–71

```
45 Если (c == static_cast<CharT>('\a'))
46   Операция — o << "\\a"
48 Иначе
48   Если (c == static_cast<CharT>('\b'))
49     Операция — o << "\\b"
51   Иначе
51     Если (c == static_cast<CharT>('\f'))
52       Операция — o << "\\f"
54     Иначе
54       Если (c == static_cast<CharT>('\n'))
55         Операция — o << "\\n"
57       Иначе
57         Если (c == static_cast<CharT>('\r'))
58           Операция — o << "\\r"
60         Иначе
60           Если (c == static_cast<CharT>('\t'))
61             Операция — o << "\\t"
63           Иначе
63             Если (c == static_cast<CharT>('\v'))
64               Операция — o << "\\v"
66             Иначе
66               Если (iscntrl_(c))
67                 Операция — o << "\\" << static_cast<int>(c)
69               Иначе
70                 Операция — o << static_cast<char>(c)
```

<a id="sym-1747372"></a>

## boost::spirit::impl::token_printer_aux_for_other_types::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 78 · function

```
void boost::spirit::impl::token_printer_aux_for_other_types::print(std::ostream & o,CharT c)
```

AST · строки 78–81

```
80 Операция — o << c
```

<a id="sym-1747373"></a>

## boost::spirit::impl::token_printer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 97 · function

```
void boost::spirit::impl::token_printer(std::ostream & o,CharT c)
```

AST · строки 97–108

```
99 Ветка препроцессора — #if !defined(BOOST_SPIRIT_DEBUG_TOKEN_PRINTER)
101   Вызывает token_printer_aux<CharT>::print(o, c)
103   Ветка препроцессора — #else
105     Вызывает BOOST_SPIRIT_DEBUG_TOKEN_PRINTER(o, c)
```

<a id="sym-1747374"></a>

## boost::spirit::impl::print_node_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 119 · function

```
void boost::spirit::impl::print_node_info(bool hit,int level,bool close,std::string const & name,IteratorT first,IteratorT last)
```

AST · строки 119–146

```
122 Если (!name.empty())
124   Цикл — for (int i = 0; i < level; ++i)
125     Операция — BOOST_SPIRIT_DEBUG_OUT << "  "
126   Если (close)
128     Если (hit)
129       Операция — BOOST_SPIRIT_DEBUG_OUT << "/"
130     Иначе
131       Операция — BOOST_SPIRIT_DEBUG_OUT << "#"
133   Операция — BOOST_SPIRIT_DEBUG_OUT << name << ":\t\""
134   Объявляет — IteratorT iter = first;
135   Объявляет — IteratorT ilast = last;
136   Цикл — for (int j = 0; j < BOOST_SPIRIT_DEBUG_PRINT_SOME; ++j)
138     Если (iter == ilast)
139       Выходит из ближайшего цикла или switch — break;
141     Вызывает token_printer(BOOST_SPIRIT_DEBUG_OUT, *iter)
142     Операция — ++iter
144   Операция — BOOST_SPIRIT_DEBUG_OUT << "\"\n"
```

<a id="sym-1747375"></a>

## boost::spirit::impl::print_closure_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 152 · function

```
ResultT & boost::spirit::impl::print_closure_info(ResultT & hit,int level,std::string const & name)
```

AST · строки 152–168

```
154 Если (!name.empty())
156   Цикл — for (int i = 0; i < level-1; ++i)
157     Операция — BOOST_SPIRIT_DEBUG_OUT << "  "
160   Операция — BOOST_SPIRIT_DEBUG_OUT << "^" << name << ":\t"
161   Если (hit.has_valid_attribute())
162     Операция — BOOST_SPIRIT_DEBUG_OUT << hit.value()
163   Иначе
164     Операция — BOOST_SPIRIT_DEBUG_OUT << "undefined attribute"
165   Операция — BOOST_SPIRIT_DEBUG_OUT << "\n"
167 Возвращает hit
```

<a id="sym-1747376"></a>

## boost::spirit::parser_context_linker::parser_context_linker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 195 · function

```
boost::spirit::parser_context_linker::parser_context_linker(ParserT const & p)
```

AST · строки 195–196

```
196 Инициализирует — : ContextT(p)
196 Пустое тело функции.
```

<a id="sym-1747377"></a>

## boost::spirit::parser_context_linker::pre_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 199 · function

```
void boost::spirit::parser_context_linker::pre_parse(ParserT const & p,ScannerT & scan)
```

AST · строки 199–215

```
201 Вызывает this->base_t::pre_parse(p, scan)
203 Ветка препроцессора — #if BOOST_SPIRIT_DEBUG_FLAGS & BOOST_SPIRIT_DEBUG_FLAGS_NODES
204   Если (trace_parser(p.derived()))
205     Вызывает impl::print_node_info( false, scan.get_level(), false, parser_name(p.derived()), scan.first, scan.last)
213   Операция — scan.get_level()++
```

<a id="sym-1747378"></a>

## boost::spirit::parser_context_linker::post_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 218 · function

```
ResultT & boost::spirit::parser_context_linker::post_parse(ResultT & hit,ParserT const & p,ScannerT & scan)
```

Границы Ctags · строки 218–234

```
220 Ветка препроцессора — #if BOOST_SPIRIT_DEBUG_FLAGS & BOOST_SPIRIT_DEBUG_FLAGS_NODES
221   Операция — --scan.get_level()
222   Если (trace_parser(p.derived()))
223     Вызывает impl::print_node_info( hit, scan.get_level(), true, parser_name(p.derived()), scan.first, scan.last)
233 Возвращает this->base_t::post_parse(hit, p, scan)
```

<a id="sym-1747379"></a>

## boost::spirit::debug_support::get_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 247 · function

```
int & boost::spirit::debug_support::get_level()
```

Границы Ctags · строки 247–251

```
249 Объявляет — static int level = 0;
250 Возвращает level
```

<a id="sym-1747380"></a>

## boost::spirit::parser_scanner_linker::parser_scanner_linker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 257 · function

```
boost::spirit::parser_scanner_linker::parser_scanner_linker(ScannerT const & scan_)
```

AST · строки 257–258

```
257 Инициализирует — : ScannerT(scan_)
258 Пустое тело функции.
```

<a id="sym-1747381"></a>

## boost::spirit::parser_scanner_linker::get_level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 260 · function

```
int & boost::spirit::parser_scanner_linker::get_level()
```

Возвращает результат debug.get_level без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 260–261

```
261 Возвращает debug.get_level()
```

<a id="sym-1747382"></a>

## boost::spirit::closure_context_linker::closure_context_linker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 284 · function

```
boost::spirit::closure_context_linker::closure_context_linker(ParserT const & p)
```

AST · строки 284–285

```
285 Инициализирует — : parser_context_linker<ContextT>(p)
285 Пустое тело функции.
```

<a id="sym-1747383"></a>

## boost::spirit::closure_context_linker::pre_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 288 · function

```
void boost::spirit::closure_context_linker::pre_parse(ParserT const & p,ScannerT & scan)
```

Передаёт управление this->base_t::pre_parse с аргументами p, scan. Сам вызов записан как отдельная инструкция.

AST · строки 288–289

```
289 Вызывает this->base_t::pre_parse(p, scan)
```

<a id="sym-1747384"></a>

## boost::spirit::closure_context_linker::post_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/debug_node.hpp, строка 293 · function

```
ResultT & boost::spirit::closure_context_linker::post_parse(ResultT & hit,ParserT const & p,ScannerT & scan)
```

AST · строки 293–307

```
295 Ветка препроцессора — #if BOOST_SPIRIT_DEBUG_FLAGS & BOOST_SPIRIT_DEBUG_FLAGS_CLOSURES
296   Если (hit && trace_parser(p.derived()))
298     Возвращает impl::print_closure_info( this->base_t::post_parse(hit, p, scan), scan.get_level(), parser_name(p.derived()) )
306 Возвращает this->base_t::post_parse(hit, p, scan)
```

<a id="sym-1747385"></a>

## BOOST_SPIRIT_GETSTRING

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 23 · function

```
std::string BOOST_SPIRIT_GETSTRING(std::strstream & ss)
```

AST · строки 23–29

```
25 Операция — ss << ends
26 Объявляет — std::string rval = ss.str();
27 Вызывает ss.freeze(false)
28 Возвращает rval
```

<a id="sym-1747386"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 44 · function

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN std::string boost::spirit::parser_name(action<ParserT,ActionT> const & p)
```

AST · строки 44–50

```
46 Возвращает std::string("action") + std::string("[") + parser_name(p.subject()) + std::string("]")
```

<a id="sym-1747387"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 56 · function

```
std::string boost::spirit::parser_name(contiguous<ParserT> const & p)
```

AST · строки 56–62

```
58 Возвращает std::string("contiguous") + std::string("[") + parser_name(p.subject()) + std::string("]")
```

<a id="sym-1747388"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 66 · function

```
std::string boost::spirit::parser_name(inhibit_case<ParserT> const & p)
```

AST · строки 66–72

```
68 Возвращает std::string("inhibit_case") + std::string("[") + parser_name(p.subject()) + std::string("]")
```

<a id="sym-1747389"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 76 · function

```
std::string boost::spirit::parser_name(longest_alternative<A,B> const & p)
```

AST · строки 76–82

```
78 Возвращает std::string("longest_alternative") + std::string("[") + parser_name(p.left()) + std::string(", ") + parser_name(p.right()) + std::string("]")
```

<a id="sym-1747390"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 86 · function

```
std::string boost::spirit::parser_name(shortest_alternative<A,B> const & p)
```

AST · строки 86–92

```
88 Возвращает std::string("shortest_alternative") + std::string("[") + parser_name(p.left()) + std::string(", ") + parser_name(p.right()) + std::string("]")
```

<a id="sym-1747391"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 98 · function

```
std::string boost::spirit::parser_name(uint_parser<T,Radix,MinDigits,MaxDigits> const &)
```

AST · строки 98–105

```
100 Объявляет — BOOST_SPIRIT_SSTREAM stream;
101 Операция — stream << Radix << ", " << MinDigits << ", " << MaxDigits
102 Возвращает std::string("uint_parser<") + BOOST_SPIRIT_GETSTRING(stream) + std::string(">")
```

<a id="sym-1747392"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 109 · function

```
std::string boost::spirit::parser_name(int_parser<T,Radix,MinDigits,MaxDigits> const &)
```

AST · строки 109–116

```
111 Объявляет — BOOST_SPIRIT_SSTREAM stream;
112 Операция — stream << Radix << ", " << MinDigits << ", " << MaxDigits
113 Возвращает std::string("int_parser<") + BOOST_SPIRIT_GETSTRING(stream) + std::string(">")
```

<a id="sym-1747393"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 120 · function

```
std::string boost::spirit::parser_name(real_parser<T,RealPoliciesT> const &)
```

Возвращает результат std::string с аргументами "real_parser". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает std::string("real_parser")
```

<a id="sym-1747394"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 129 · function

```
std::string boost::spirit::parser_name(sequence<A,B> const & p)
```

AST · строки 129–135

```
131 Возвращает std::string("sequence") + std::string("[") + parser_name(p.left()) + std::string(", ") + parser_name(p.right()) + std::string("]")
```

<a id="sym-1747395"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 139 · function

```
std::string boost::spirit::parser_name(sequential_or<A,B> const & p)
```

AST · строки 139–145

```
141 Возвращает std::string("sequential_or") + std::string("[") + parser_name(p.left()) + std::string(", ") + parser_name(p.right()) + std::string("]")
```

<a id="sym-1747396"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 149 · function

```
std::string boost::spirit::parser_name(alternative<A,B> const & p)
```

AST · строки 149–155

```
151 Возвращает std::string("alternative") + std::string("[") + parser_name(p.left()) + std::string(", ") + parser_name(p.right()) + std::string("]")
```

<a id="sym-1747397"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 159 · function

```
std::string boost::spirit::parser_name(intersection<A,B> const & p)
```

AST · строки 159–165

```
161 Возвращает std::string("intersection") + std::string("[") + parser_name(p.left()) + std::string(", ") + parser_name(p.right()) + std::string("]")
```

<a id="sym-1747398"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 169 · function

```
std::string boost::spirit::parser_name(difference<A,B> const & p)
```

AST · строки 169–175

```
171 Возвращает std::string("difference") + std::string("[") + parser_name(p.left()) + std::string(", ") + parser_name(p.right()) + std::string("]")
```

<a id="sym-1747399"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 179 · function

```
std::string boost::spirit::parser_name(exclusive_or<A,B> const & p)
```

AST · строки 179–185

```
181 Возвращает std::string("exclusive_or") + std::string("[") + parser_name(p.left()) + std::string(", ") + parser_name(p.right()) + std::string("]")
```

<a id="sym-1747400"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 189 · function

```
std::string boost::spirit::parser_name(optional<S> const & p)
```

AST · строки 189–195

```
191 Возвращает std::string("optional") + std::string("[") + parser_name(p.subject()) + std::string("]")
```

<a id="sym-1747401"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 199 · function

```
std::string boost::spirit::parser_name(kleene_star<S> const & p)
```

AST · строки 199–205

```
201 Возвращает std::string("kleene_star") + std::string("[") + parser_name(p.subject()) + std::string("]")
```

<a id="sym-1747402"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 209 · function

```
std::string boost::spirit::parser_name(positive<S> const & p)
```

AST · строки 209–215

```
211 Возвращает std::string("positive") + std::string("[") + parser_name(p.subject()) + std::string("]")
```

<a id="sym-1747403"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 221 · function

```
std::string boost::spirit::parser_name(parser<DerivedT> const &)
```

Возвращает результат std::string с аргументами "parser". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает std::string("parser")
```

<a id="sym-1747404"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 230 · function

```
std::string boost::spirit::parser_name(char_parser<DerivedT> const &)
```

Возвращает результат std::string с аргументами "char_parser". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает std::string("char_parser")
```

<a id="sym-1747405"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 237 · function

```
std::string boost::spirit::parser_name(chlit<CharT> const & p)
```

AST · строки 237–242

```
239 Возвращает std::string("chlit(\'") + std::string(1, p.ch) + std::string("\')")
```

<a id="sym-1747406"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 246 · function

```
std::string boost::spirit::parser_name(range<CharT> const & p)
```

AST · строки 246–251

```
248 Возвращает std::string("range(") + std::string(1, p.first) + std::string(", ") + std::string(1, p.last) + std::string(")")
```

<a id="sym-1747407"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 255 · function

```
std::string boost::spirit::parser_name(chseq<IteratorT> const & p)
```

AST · строки 255–260

```
257 Возвращает std::string("chseq(\"") + std::string(p.first, p.last) + std::string("\")")
```

<a id="sym-1747408"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 264 · function

```
std::string boost::spirit::parser_name(strlit<IteratorT> const & p)
```

AST · строки 264–269

```
266 Возвращает std::string("strlit(\"") + std::string(p.seq.first, p.seq.last) + std::string("\")")
```

<a id="sym-1747409"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 272 · function

```
std::string boost::spirit::parser_name(nothing_parser const &)
```

Возвращает результат std::string с аргументами "nothing". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает std::string("nothing")
```

<a id="sym-1747410"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 278 · function

```
std::string boost::spirit::parser_name(epsilon_parser const &)
```

Возвращает результат std::string с аргументами "epsilon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает std::string("epsilon")
```

<a id="sym-1747411"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 284 · function

```
std::string boost::spirit::parser_name(anychar_parser const &)
```

Возвращает результат std::string с аргументами "anychar". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает std::string("anychar")
```

<a id="sym-1747412"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 290 · function

```
std::string boost::spirit::parser_name(alnum_parser const &)
```

Возвращает результат std::string с аргументами "alnum". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает std::string("alnum")
```

<a id="sym-1747413"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 296 · function

```
std::string boost::spirit::parser_name(alpha_parser const &)
```

Возвращает результат std::string с аргументами "alpha". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает std::string("alpha")
```

<a id="sym-1747414"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 302 · function

```
std::string boost::spirit::parser_name(cntrl_parser const &)
```

Возвращает результат std::string с аргументами "cntrl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает std::string("cntrl")
```

<a id="sym-1747415"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 308 · function

```
std::string boost::spirit::parser_name(digit_parser const &)
```

Возвращает результат std::string с аргументами "digit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает std::string("digit")
```

<a id="sym-1747416"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 314 · function

```
std::string boost::spirit::parser_name(graph_parser const &)
```

Возвращает результат std::string с аргументами "graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает std::string("graph")
```

<a id="sym-1747417"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 320 · function

```
std::string boost::spirit::parser_name(lower_parser const &)
```

Возвращает результат std::string с аргументами "lower". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает std::string("lower")
```

<a id="sym-1747418"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 326 · function

```
std::string boost::spirit::parser_name(print_parser const &)
```

Возвращает результат std::string с аргументами "print". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает std::string("print")
```

<a id="sym-1747419"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 332 · function

```
std::string boost::spirit::parser_name(punct_parser const &)
```

Возвращает результат std::string с аргументами "punct". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает std::string("punct")
```

<a id="sym-1747420"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 338 · function

```
std::string boost::spirit::parser_name(blank_parser const &)
```

Возвращает результат std::string с аргументами "blank". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает std::string("blank")
```

<a id="sym-1747421"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 344 · function

```
std::string boost::spirit::parser_name(space_parser const &)
```

Возвращает результат std::string с аргументами "space". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает std::string("space")
```

<a id="sym-1747422"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 350 · function

```
std::string boost::spirit::parser_name(upper_parser const &)
```

Возвращает результат std::string с аргументами "upper". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает std::string("upper")
```

<a id="sym-1747423"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 356 · function

```
std::string boost::spirit::parser_name(xdigit_parser const &)
```

Возвращает результат std::string с аргументами "xdigit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает std::string("xdigit")
```

<a id="sym-1747424"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 362 · function

```
std::string boost::spirit::parser_name(eol_parser const &)
```

Возвращает результат std::string с аргументами "eol". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает std::string("eol")
```

<a id="sym-1747425"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 368 · function

```
std::string boost::spirit::parser_name(end_parser const &)
```

Возвращает результат std::string с аргументами "end". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает std::string("end")
```

<a id="sym-1747426"></a>

## boost::spirit::impl::node_registry::find_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 381 · function

```
std::string boost::spirit::impl::node_registry::find_node(void const * r)
```

AST · строки 381–387

```
383 Объявляет — rule_infos::const_iterator cit = infos.find(r);
384 Если (cit != infos.end())
385   Возвращает (*cit).second.first
386 Возвращает std::string("<unknown>")
```

<a id="sym-1747427"></a>

## boost::spirit::impl::node_registry::trace_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 389 · function

```
bool boost::spirit::impl::node_registry::trace_node(void const * r)
```

AST · строки 389–395

```
391 Объявляет — rule_infos::const_iterator cit = infos.find(r);
392 Если (cit != infos.end())
393   Возвращает (*cit).second.second
394 Возвращает BOOST_SPIRIT_DEBUG_TRACENODE
```

<a id="sym-1747428"></a>

## boost::spirit::impl::node_registry::register_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 397 · function

```
bool boost::spirit::impl::node_registry::register_node(void const * r,char const * name_to_register,bool trace_node)
```

AST · строки 397–406

```
400 Если (infos.find(r) != infos.end())
401   Возвращает false
403 Возвращает infos.insert(rule_infos::value_type(r, rule_info(std::string(name_to_register), trace_node)) ).second
```

<a id="sym-1747429"></a>

## boost::spirit::impl::node_registry::unregister_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 408 · function

```
bool boost::spirit::impl::node_registry::unregister_node(void const * r)
```

AST · строки 408–413

```
410 Если (infos.find(r) == infos.end())
411   Возвращает false
412 Возвращает (1 == infos.erase(r))
```

<a id="sym-1747430"></a>

## boost::spirit::impl::get_node_registry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 420 · function

```
node_registry & boost::spirit::impl::get_node_registry()
```

AST · строки 420–424

```
422 Объявляет — static node_registry node_infos;
423 Возвращает node_infos
```

<a id="sym-1747431"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 432 · function

```
std::string boost::spirit::parser_name(impl::rule_base<DerivedT,EmbedT,T0,T1,T2> const & p)
```

AST · строки 432–438

```
434 Возвращает std::string("rule_base") + std::string("(") + impl::get_node_registry().find_node(&p) + std::string(")")
```

<a id="sym-1747432"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 442 · function

```
std::string boost::spirit::parser_name(rule<T0,T1,T2> const & p)
```

AST · строки 442–448

```
444 Возвращает std::string("rule") + std::string("(") + impl::get_node_registry().find_node(&p) + std::string(")")
```

<a id="sym-1747433"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 454 · function

```
std::string boost::spirit::parser_name(subrule_list<FirstT,RestT> const & p)
```

AST · строки 454–460

```
456 Возвращает std::string("subrule_list") + std::string("(") + impl::get_node_registry().find_node(&p) + std::string(")")
```

<a id="sym-1747434"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 464 · function

```
std::string boost::spirit::parser_name(subrule_parser<ID,DefT,ContextT> const & p)
```

AST · строки 464–470

```
466 Возвращает std::string("subrule_parser") + std::string("(") + impl::get_node_registry().find_node(&p) + std::string(")")
```

<a id="sym-1747435"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 474 · function

```
std::string boost::spirit::parser_name(subrule<ID,ContextT> const & p)
```

AST · строки 474–483

```
476 Объявляет — BOOST_SPIRIT_SSTREAM stream;
477 Операция — stream << ID
478 Возвращает std::string("subrule<") + BOOST_SPIRIT_GETSTRING(stream) + std::string(">(") + impl::get_node_registry().find_node(&p) + std::string(")")
```

<a id="sym-1747436"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 489 · function

```
std::string boost::spirit::parser_name(grammar<DerivedT,ContextT> const & p)
```

AST · строки 489–495

```
491 Возвращает std::string("grammar") + std::string("(") + impl::get_node_registry().find_node(&p) + std::string(")")
```

<a id="sym-1747437"></a>

## boost::spirit::trace_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 504 · function

```
bool boost::spirit::trace_parser(impl::rule_base<DerivedT,EmbedT,T0,T1,T2> const & p)
```

AST · строки 504–508

```
507 Возвращает impl::get_node_registry().trace_node(&p)
```

<a id="sym-1747438"></a>

## boost::spirit::trace_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 512 · function

```
bool boost::spirit::trace_parser(rule<T0,T1,T2> const & p)
```

AST · строки 512–515

```
514 Возвращает impl::get_node_registry().trace_node(&p)
```

<a id="sym-1747439"></a>

## boost::spirit::trace_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 519 · function

```
bool boost::spirit::trace_parser(grammar<DerivedT,ContextT> const & p)
```

AST · строки 519–522

```
521 Возвращает impl::get_node_registry().trace_node(&p)
```

<a id="sym-1747440"></a>

## boost::spirit::trace_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 526 · function

```
bool boost::spirit::trace_parser(impl::entry_grammar<DerivedT,N,ContextT> const & p)
```

AST · строки 526–529

```
528 Возвращает impl::get_node_registry().trace_node(&p)
```

<a id="sym-1747441"></a>

## boost::spirit::trace_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 533 · function

```
bool boost::spirit::trace_parser(subrule<ID,ContextT> const & p)
```

AST · строки 533–536

```
535 Возвращает impl::get_node_registry().trace_node(&p)
```

<a id="sym-1747442"></a>

## boost::spirit::trace_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/impl/parser_names.ipp, строка 540 · function

```
bool boost::spirit::trace_parser(init_closure_parser<ParserT,ActorTupleT> const & p)
```

AST · строки 540–543

```
542 Возвращает impl::get_node_registry().trace_node(&p)
```

<a id="sym-1747443"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 36 · prototype

```
BOOST_SPIRIT_CLASSIC_NAMESPACE_BEGIN std::string boost::spirit::parser_name(action<ParserT,ActionT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747386)

<a id="sym-1747444"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 42 · prototype

```
std::string boost::spirit::parser_name(contiguous<ParserT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747387)

<a id="sym-1747445"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 46 · prototype

```
std::string boost::spirit::parser_name(inhibit_case<ParserT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747388)

<a id="sym-1747446"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 50 · prototype

```
std::string boost::spirit::parser_name(longest_alternative<A,B> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747389)

<a id="sym-1747447"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 54 · prototype

```
std::string boost::spirit::parser_name(shortest_alternative<A,B> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747390)

<a id="sym-1747448"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 60 · prototype

```
std::string boost::spirit::parser_name(grammar<DerivedT,ContextT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747436)

<a id="sym-1747449"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 66 · prototype

```
std::string boost::spirit::parser_name(uint_parser<T,Radix,MinDigits,MaxDigits> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747391)

<a id="sym-1747450"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 70 · prototype

```
std::string boost::spirit::parser_name(int_parser<T,Radix,MinDigits,MaxDigits> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747392)

<a id="sym-1747451"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 74 · prototype

```
std::string boost::spirit::parser_name(real_parser<T,RealPoliciesT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747393)

<a id="sym-1747452"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 80 · prototype

```
std::string boost::spirit::parser_name(sequence<A,B> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747394)

<a id="sym-1747453"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 84 · prototype

```
std::string boost::spirit::parser_name(sequential_or<A,B> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747395)

<a id="sym-1747454"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 88 · prototype

```
std::string boost::spirit::parser_name(alternative<A,B> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747396)

<a id="sym-1747455"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 92 · prototype

```
std::string boost::spirit::parser_name(intersection<A,B> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747397)

<a id="sym-1747456"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 96 · prototype

```
std::string boost::spirit::parser_name(difference<A,B> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747398)

<a id="sym-1747457"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 100 · prototype

```
std::string boost::spirit::parser_name(exclusive_or<A,B> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747399)

<a id="sym-1747458"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 104 · prototype

```
std::string boost::spirit::parser_name(optional<S> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747400)

<a id="sym-1747459"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 108 · prototype

```
std::string boost::spirit::parser_name(kleene_star<S> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747401)

<a id="sym-1747460"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 112 · prototype

```
std::string boost::spirit::parser_name(positive<S> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747402)

<a id="sym-1747461"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 118 · prototype

```
std::string boost::spirit::parser_name(parser<DerivedT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747403)

<a id="sym-1747462"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 124 · prototype

```
std::string boost::spirit::parser_name(char_parser<DerivedT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747404)

<a id="sym-1747463"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 128 · prototype

```
std::string boost::spirit::parser_name(chlit<CharT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747405)

<a id="sym-1747464"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 132 · prototype

```
std::string boost::spirit::parser_name(range<CharT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747406)

<a id="sym-1747465"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 136 · prototype

```
std::string boost::spirit::parser_name(chseq<IteratorT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747407)

<a id="sym-1747466"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 140 · prototype

```
std::string boost::spirit::parser_name(strlit<IteratorT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747408)

<a id="sym-1747467"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 143 · prototype

```
std::string boost::spirit::parser_name(nothing_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747409)

<a id="sym-1747468"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 146 · prototype

```
std::string boost::spirit::parser_name(epsilon_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747410)

<a id="sym-1747469"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 149 · prototype

```
std::string boost::spirit::parser_name(anychar_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747411)

<a id="sym-1747470"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 152 · prototype

```
std::string boost::spirit::parser_name(alnum_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747412)

<a id="sym-1747471"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 155 · prototype

```
std::string boost::spirit::parser_name(alpha_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747413)

<a id="sym-1747472"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 158 · prototype

```
std::string boost::spirit::parser_name(cntrl_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747414)

<a id="sym-1747473"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 161 · prototype

```
std::string boost::spirit::parser_name(digit_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747415)

<a id="sym-1747474"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 164 · prototype

```
std::string boost::spirit::parser_name(graph_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747416)

<a id="sym-1747475"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 167 · prototype

```
std::string boost::spirit::parser_name(lower_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747417)

<a id="sym-1747476"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 170 · prototype

```
std::string boost::spirit::parser_name(print_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747418)

<a id="sym-1747477"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 173 · prototype

```
std::string boost::spirit::parser_name(punct_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747419)

<a id="sym-1747478"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 176 · prototype

```
std::string boost::spirit::parser_name(blank_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747420)

<a id="sym-1747479"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 179 · prototype

```
std::string boost::spirit::parser_name(space_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747421)

<a id="sym-1747480"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 182 · prototype

```
std::string boost::spirit::parser_name(upper_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747422)

<a id="sym-1747481"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 185 · prototype

```
std::string boost::spirit::parser_name(xdigit_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747423)

<a id="sym-1747482"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 188 · prototype

```
std::string boost::spirit::parser_name(eol_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747424)

<a id="sym-1747483"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 191 · prototype

```
std::string boost::spirit::parser_name(end_parser const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747425)

<a id="sym-1747484"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 197 · prototype

```
std::string boost::spirit::parser_name(rule<T0,T1,T2> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747432)

<a id="sym-1747485"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 203 · prototype

```
std::string boost::spirit::parser_name(subrule_list<FirstT,RestT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747433)

<a id="sym-1747486"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 207 · prototype

```
std::string boost::spirit::parser_name(subrule_parser<ID,DefT,ContextT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747434)

<a id="sym-1747487"></a>

## boost::spirit::parser_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 211 · prototype

```
std::string boost::spirit::parser_name(subrule<ID,ContextT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747435)

<a id="sym-1747488"></a>

## boost::spirit::trace_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 226 · prototype

```
bool boost::spirit::trace_parser(impl::rule_base<DerivedT,EmbedT,T0,T1,T2> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747437)

<a id="sym-1747489"></a>

## boost::spirit::trace_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 231 · prototype

```
bool boost::spirit::trace_parser(grammar<DerivedT,ContextT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747439)

<a id="sym-1747490"></a>

## boost::spirit::trace_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 235 · prototype

```
bool boost::spirit::trace_parser(subrule<ID,ContextT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747441)

<a id="sym-1747491"></a>

## boost::spirit::trace_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/debug/parser_names.hpp, строка 242 · prototype

```
bool boost::spirit::trace_parser(init_closure_parser<ParserT,ActorTupleT> const & p)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747442)

<a id="sym-1747492"></a>

## boost::spirit::impl::for_functor::for_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 31 · function

```
boost::spirit::impl::for_functor::for_functor(param_t f)
```

AST · строки 31–31

```
31 Инициализирует — : func(f)
31 Пустое тело функции.
```

<a id="sym-1747493"></a>

## boost::spirit::impl::for_functor::for_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 32 · function

```
boost::spirit::impl::for_functor::for_functor()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1747494"></a>

## boost::spirit::impl::for_init_functor::for_init_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 42 · function

```
boost::spirit::impl::for_init_functor::for_init_functor(param_t f)
```

AST · строки 42–42

```
42 Инициализирует — : base_t(f)
42 Пустое тело функции.
```

<a id="sym-1747495"></a>

## boost::spirit::impl::for_init_functor::for_init_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 43 · function

```
boost::spirit::impl::for_init_functor::for_init_functor()
```

AST · строки 43–43

```
43 Инициализирует — : base_t()
43 Пустое тело функции.
```

<a id="sym-1747496"></a>

## boost::spirit::impl::for_init_functor::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 44 · function

```
void boost::spirit::impl::for_init_functor::init() const
```

Передаёт управление this->func без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает this->func()
```

<a id="sym-1747497"></a>

## boost::spirit::impl::for_step_functor::for_step_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 53 · function

```
boost::spirit::impl::for_step_functor::for_step_functor(param_t f)
```

AST · строки 53–53

```
53 Инициализирует — : base_t(f)
53 Пустое тело функции.
```

<a id="sym-1747498"></a>

## boost::spirit::impl::for_step_functor::for_step_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 54 · function

```
boost::spirit::impl::for_step_functor::for_step_functor()
```

AST · строки 54–54

```
54 Инициализирует — : base_t()
54 Пустое тело функции.
```

<a id="sym-1747499"></a>

## boost::spirit::impl::for_step_functor::step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 55 · function

```
void boost::spirit::impl::for_step_functor::step() const
```

Передаёт управление this->func без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает this->func()
```

<a id="sym-1747500"></a>

## boost::spirit::impl::for_parser::for_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 87 · function

```
boost::spirit::impl::for_parser::for_parser(InitF const & i,CondT const & c,StepF const & s,ParsableT const & p)
```

AST · строки 87–96

```
92 Инициализирует — : for_init_functor<InitF>(i) , for_step_functor<StepF>(s) , eval_t(cond_as_parser_t::convert(c)) , base_t(as_parser_t::convert(p))
96 Пустое тело функции.
```

<a id="sym-1747501"></a>

## boost::spirit::impl::for_parser::for_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 98 · function

```
boost::spirit::impl::for_parser::for_parser()
```

AST · строки 98–103

```
99 Инициализирует — : for_init_functor<InitF>() , for_step_functor<StepF>() , eval_t() , base_t()
103 Пустое тело функции.
```

<a id="sym-1747502"></a>

## boost::spirit::impl::for_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 109 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::impl::for_parser::parse(ScannerT const & scan) const
```

AST · строки 109–138

```
111 Операция — typedef typename parser_result<parser_t, ScannerT>::type body_result_t;
114 Объявляет — typename ScannerT::iterator_t save(scan.first);
116 Объявляет — std::size_t length = 0;
117 Объявляет — std::ptrdiff_t eval_length = 0;
119 Вызывает this->init()
120 Цикл с условием — while ((eval_length = this->evaluate(scan))>=0)
122   Обновляет length операцией += с eval_length
123   Объявляет — body_result_t tmp(this->subject().parse(scan));
124   Если (tmp)
126     Обновляет length операцией += с tmp.length()
128   Иначе
130     Возвращает scan.no_match()
132   Вызывает this->step()
135 Объявляет — BOOST_SPIRIT_CLASSIC_NS::nil_t attr;
136 Возвращает scan.create_match (length, attr, save, scan.first)
```

<a id="sym-1747503"></a>

## boost::spirit::impl::for_parser_gen::for_parser_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 147 · function

```
boost::spirit::impl::for_parser_gen::for_parser_gen(InitF const & i,CondT const & c,StepF const & s)
```

AST · строки 147–151

```
148 Инициализирует — : init(i) , condition(c) , step(s)
151 Пустое тело функции.
```

<a id="sym-1747504"></a>

## boost::spirit::impl::for_parser_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 155 · function

```
for_parser<InitF,CondT,StepF,ParsableT> boost::spirit::impl::for_parser_gen::operator [](ParsableT const & p) const
```

AST · строки 155–159

```
157 Возвращает for_parser<InitF, CondT, StepF, ParsableT> (init, condition, step, p)
```

<a id="sym-1747505"></a>

## boost::spirit::for_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/for.hpp, строка 175 · function

```
impl::for_parser_gen<InitF,ConditionT,StepF> boost::spirit::for_p(InitF const & init_f,ConditionT const & condition,StepF const & step_f)
```

AST · строки 175–179

```
177 Возвращает impl::for_parser_gen<InitF, ConditionT, StepF> (init_f, condition, step_f)
```

<a id="sym-1747506"></a>

## boost::spirit::impl::if_else_parser::if_else_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/if.hpp, строка 49 · function

```
boost::spirit::impl::if_else_parser::if_else_parser(ParsableTrueT const & p_true,ParsableFalseT const & p_false,CondT const & cond_)
```

AST · строки 49–61

```
55 Инициализирует — : eval_t(cond_as_parser_t::convert(cond_)) , base_t ( as_parser_true_t::convert(p_true), as_parser_false_t::convert(p_false) )
61 Пустое тело функции.
```

<a id="sym-1747507"></a>

## boost::spirit::impl::if_else_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/if.hpp, строка 71 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::impl::if_else_parser::parse(ScannerT const & scan) const
```

AST · строки 71–100

```
73 Операция — typedef typename parser_result <parser_true_t, ScannerT>::type then_result_t;
75 Операция — typedef typename parser_result <parser_false_t, ScannerT>::type else_result_t;
78 Объявляет — typename ScannerT::iterator_t const save(scan.first);
80 Объявляет — std::ptrdiff_t length = this->evaluate(scan);
81 Если (length >= 0)
83   Объявляет — then_result_t then_result(this->left().parse(scan));
84   Если (then_result)
86     Обновляет length операцией += с then_result.length()
87     Возвращает scan.create_match(std::size_t(length), nil_t(), save, scan.first)
90 Иначе
92   Объявляет — else_result_t else_result(this->right().parse(scan));
93   Если (else_result)
95     Записывает в length значение else_result.length()
96     Возвращает scan.create_match(std::size_t(length), nil_t(), save, scan.first)
99 Возвращает scan.no_match()
```

<a id="sym-1747508"></a>

## boost::spirit::impl::if_else_parser_gen::if_else_parser_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/if.hpp, строка 109 · function

```
boost::spirit::impl::if_else_parser_gen::if_else_parser_gen(ParsableTrueT const & p_true_,CondT const & cond_)
```

AST · строки 109–111

```
110 Инициализирует — : p_true(p_true_) , cond(cond_)
111 Пустое тело функции.
```

<a id="sym-1747509"></a>

## boost::spirit::impl::if_else_parser_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/if.hpp, строка 120 · function

```
if_else_parser<ParsableTrueT,ParsableFalseT,CondT> boost::spirit::impl::if_else_parser_gen::operator [](ParsableFalseT const & p_false) const
```

AST · строки 120–128

```
122 Возвращает if_else_parser<ParsableTrueT, ParsableFalseT, CondT> ( p_true, p_false, cond )
```

<a id="sym-1747510"></a>

## boost::spirit::impl::if_parser::if_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/if.hpp, строка 155 · function

```
boost::spirit::impl::if_parser::if_parser(ParsableT const & p,CondT const & cond_)
```

AST · строки 155–159

```
156 Инициализирует — : eval_t(cond_as_parser_t::convert(cond_)) , base_t(as_parser_t::convert(p)) , else_p(p, cond_)
159 Пустое тело функции.
```

<a id="sym-1747511"></a>

## boost::spirit::impl::if_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/if.hpp, строка 169 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::impl::if_parser::parse(ScannerT const & scan) const
```

AST · строки 169–186

```
171 Операция — typedef typename parser_result<parser_t, ScannerT>::type t_result_t;
172 Объявляет — typename ScannerT::iterator_t const save(scan.first);
174 Объявляет — std::ptrdiff_t length = this->evaluate(scan);
175 Если (length >= 0)
177   Объявляет — t_result_t then_result(this->subject().parse(scan));
178   Если (then_result)
180     Обновляет length операцией += с then_result.length()
181     Возвращает scan.create_match(std::size_t(length), nil_t(), save, scan.first)
183   Возвращает scan.no_match()
185 Возвращает scan.empty_match()
```

<a id="sym-1747512"></a>

## boost::spirit::impl::if_parser_gen::if_parser_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/if.hpp, строка 197 · function

```
boost::spirit::impl::if_parser_gen::if_parser_gen(CondT const & cond_)
```

AST · строки 197–197

```
197 Инициализирует — : cond(cond_)
197 Пустое тело функции.
```

<a id="sym-1747513"></a>

## boost::spirit::impl::if_parser_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/if.hpp, строка 205 · function

```
if_parser<ParsableT,CondT> boost::spirit::impl::if_parser_gen::operator [](ParsableT const & subject) const
```

AST · строки 205–208

```
207 Возвращает if_parser<ParsableT, CondT>(subject, cond)
```

<a id="sym-1747514"></a>

## boost::spirit::if_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/if.hpp, строка 220 · function

```
impl::if_parser_gen<CondT> boost::spirit::if_p(CondT const & cond)
```

AST · строки 220–223

```
222 Возвращает impl::if_parser_gen<CondT>(cond)
```

<a id="sym-1747515"></a>

## boost::spirit::impl::condition_evaluator::condition_evaluator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/conditions.ipp, строка 69 · function

```
boost::spirit::impl::condition_evaluator::condition_evaluator(param_t s)
```

AST · строки 69–69

```
69 Инициализирует — : cond(s)
69 Пустое тело функции.
```

<a id="sym-1747516"></a>

## boost::spirit::impl::condition_evaluator::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/conditions.ipp, строка 76 · function

```
std::ptrdiff_t boost::spirit::impl::condition_evaluator::evaluate(ScannerT const & scan) const
```

AST · строки 76–85

```
78 Операция — typedef typename ScannerT::iterator_t iterator_t;
79 Операция — typedef typename parser_result<selected_t, ScannerT>::type cres_t;
80 Объявляет — iterator_t save(scan.first);
81 Объявляет — cres_t result = cond.parse(scan);
82 Если (!result)
83   Записывает в scan.first значение save
84 Возвращает result.length()
```

<a id="sym-1747517"></a>

## boost::spirit::impl::select_match_gen::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/select.ipp, строка 43 · function

```
ResultT boost::spirit::impl::select_match_gen::do_(ScannerT const & scan)
```

Возвращает результат scan.create_match с аргументами 0, -1, scan.first, scan.first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает scan.create_match(0, -1, scan.first, scan.first)
```

<a id="sym-1747518"></a>

## boost::spirit::impl::select_match_gen::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/select.ipp, строка 55 · function

```
ResultT boost::spirit::impl::select_match_gen::do_(ScannerT const & scan)
```

Возвращает результат scan.no_match без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает scan.no_match()
```

<a id="sym-1747519"></a>

## boost::spirit::impl::parse_tuple_element::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/select.ipp, строка 65 · prototype

```
boost::spirit::impl::parse_tuple_element::BOOST_STATIC_CONSTANT(int,index=(TupleT::length-N))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747520"></a>

## boost::spirit::impl::parse_tuple_element::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/select.ipp, строка 69 · function

```
ResultT boost::spirit::impl::parse_tuple_element::do_(TupleT const & t,ScannerT const & scan)
```

AST · строки 69–86

```
71 Операция — typedef typename ::phoenix::tuple_element<index, TupleT>::type parser_t;
72 Операция — typedef typename ScannerT::iterator_t iterator_t;
73 Операция — typedef typename parser_result<parser_t, ScannerT>::type result_t;
75 Объявляет — iterator_t save(scan.first);
76 Объявляет — ::phoenix::tuple_index<index> const idx;
77 Объявляет — result_t result(t[idx].parse(scan));
79 Если (result)
80   Возвращает scan.create_match(result.length(), TupleT::length - N, save, scan.first)
83 Записывает в scan.first значение save
84 Возвращает parse_tuple_element<N-1, ResultT, TupleT, BehaviourT>:: do_(t, scan)
```

<a id="sym-1747521"></a>

## boost::spirit::impl::parse_tuple_element::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/select.ipp, строка 92 · prototype

```
boost::spirit::impl::parse_tuple_element::BOOST_STATIC_CONSTANT(int,index=(TupleT::length-1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747522"></a>

## boost::spirit::impl::parse_tuple_element::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/select.ipp, строка 96 · function

```
ResultT boost::spirit::impl::parse_tuple_element::do_(TupleT const & t,ScannerT const & scan)
```

AST · строки 96–112

```
98 Операция — typedef typename ::phoenix::tuple_element<index, TupleT>::type parser_t;
99 Операция — typedef typename ScannerT::iterator_t iterator_t;
100 Операция — typedef typename parser_result<parser_t, ScannerT>::type result_t;
102 Объявляет — iterator_t save(scan.first);
103 Объявляет — ::phoenix::tuple_index<index> const idx;
104 Объявляет — result_t result(t[idx].parse(scan));
106 Если (result)
107   Возвращает scan.create_match(result.length(), TupleT::length - 1, save, scan.first)
110 Записывает в scan.first значение save
111 Возвращает select_match_gen<ResultT, BehaviourT>::do_(scan)
```

<a id="sym-1747523"></a>

## boost::spirit::impl::delegate_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 45 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::delegate_parse(ParserT const & p,ScannerT const & scan,typename ScannerT::iterator_t const save)
```

AST · строки 45–54

```
48 Операция — typedef typename parser_result<ParserT, ScannerT>::type result_t;
50 Объявляет — result_t result (p.subject().parse(scan));
51 Если (!result)
52   Записывает в scan.first значение save
53 Возвращает result
```

<a id="sym-1747524"></a>

## boost::spirit::impl::default_delegate_parse::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 68 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::default_delegate_parse::parse(ValueT const & value,ParserT const & p,DefaultT const &,ScannerT const & scan,typename ScannerT::iterator_t const save)
```

AST · строки 68–74

```
71 Если (value == N)
72   Возвращает delegate_parse(p, scan, save)
73 Возвращает scan.no_match()
```

<a id="sym-1747525"></a>

## boost::spirit::impl::default_delegate_parse::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 87 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::default_delegate_parse::parse(ValueT const &,ParserT const &,DefaultT const & d,ScannerT const & scan,typename ScannerT::iterator_t const save)
```

AST · строки 87–94

```
92 Вызывает BOOST_STATIC_ASSERT((!boost::is_same<DefaultT, nothing_parser>::value))
93 Возвращает delegate_parse(d, scan, save)
```

<a id="sym-1747526"></a>

## boost::spirit::impl::default_delegate_parse::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 109 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::default_delegate_parse::parse(ValueT const & value,ParserT const & p,DefaultT const & d,ScannerT const & scan,typename ScannerT::iterator_t const save)
```

AST · строки 109–119

```
114 Вызывает BOOST_STATIC_ASSERT((!boost::is_same<DefaultT, nothing_parser>::value))
115 Если (value == N)
116   Возвращает delegate_parse(p, scan, save)
118 Возвращает delegate_parse(d, scan, save)
```

<a id="sym-1747527"></a>

## boost::spirit::impl::get_default_parser::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 134 · function

```
ResultT boost::spirit::impl::get_default_parser::get(parser<ParserT> const & p)
```

AST · строки 134–138

```
136 Возвращает default_case<typename ParserT::derived_t::left_t>:: get(p.derived().left())
```

<a id="sym-1747528"></a>

## boost::spirit::impl::get_default_parser::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 146 · function

```
ResultT boost::spirit::impl::get_default_parser::get(parser<ParserT> const & p)
```

AST · строки 146–146

```
146 Возвращает p.derived().right()
```

<a id="sym-1747529"></a>

## boost::spirit::impl::default_case::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 155 · prototype

```
boost::spirit::impl::default_case::BOOST_STATIC_CONSTANT(bool,value=(CaseT::is_default||default_case<typename CaseT::left_t>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
The 'value' constant is true, if the current case_parser or one of its
left siblings is a default_p generated case_parser.
```

<a id="sym-1747530"></a>

## boost::spirit::impl::default_case::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 161 · prototype

```
boost::spirit::impl::default_case::BOOST_STATIC_CONSTANT(bool,is_epsilon=((CaseT::is_default && CaseT::is_epsilon)||default_case<typename CaseT::left_t>::is_epsilon))
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
The 'is_epsilon' constant is true, if the current case_parser or one of
its left siblings is a default_p generated parser with an attached
epsilon_p (this is generated by the plain default_p).
```

<a id="sym-1747531"></a>

## boost::spirit::impl::default_case::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 179 · function

```
type boost::spirit::impl::default_case::get(parser<ParserT> const & p)
```

AST · строки 179–180

```
180 Возвращает get_default_parser<type, CaseT::is_default>::get(p)
```

<a id="sym-1747532"></a>

## boost::spirit::impl::get_default_parser_simple::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 189 · function

```
ResultT boost::spirit::impl::get_default_parser_simple::get(parser<ParserT> const & p)
```

Возвращает результат p.derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает p.derived()
```

<a id="sym-1747533"></a>

## boost::spirit::impl::get_default_parser_simple::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 197 · function

```
nothing_parser boost::spirit::impl::get_default_parser_simple::get(parser<ParserT> const &)
```

AST · строки 197–197

```
197 Возвращает nothing_p
```

<a id="sym-1747534"></a>

## boost::spirit::impl::default_case::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 209 · prototype

```
boost::spirit::impl::default_case::BOOST_STATIC_CONSTANT(bool,value=CaseT::is_default)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747535"></a>

## boost::spirit::impl::default_case::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 210 · prototype

```
boost::spirit::impl::default_case::BOOST_STATIC_CONSTANT(bool,is_epsilon=(CaseT::is_default && CaseT::is_epsilon))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747536"></a>

## boost::spirit::impl::default_case::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 220 · function

```
type boost::spirit::impl::default_case::get(parser<ParserT> const & p)
```

AST · строки 220–221

```
221 Возвращает get_default_parser_simple<type, value>::get(p)
```

<a id="sym-1747537"></a>

## boost::spirit::impl::case_chain::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 230 · prototype

```
boost::spirit::impl::case_chain::BOOST_STATIC_CONSTANT(int,depth=(case_chain<typename CaseT::left_t>::depth+1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747538"></a>

## boost::spirit::impl::case_chain::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 238 · prototype

```
boost::spirit::impl::case_chain::BOOST_STATIC_CONSTANT(int,depth=0)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747539"></a>

## boost::spirit::impl::chain_parser::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 254 · function

```
left_t boost::spirit::impl::chain_parser::left(CaseT const & p)
```

AST · строки 254–255

```
255 Возвращает chain_parser<Depth-1, our_left_t>::left(p.left())
```

<a id="sym-1747540"></a>

## boost::spirit::impl::chain_parser::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 258 · function

```
right_t boost::spirit::impl::chain_parser::right(CaseT const & p)
```

AST · строки 258–259

```
259 Возвращает chain_parser<Depth-1, our_left_t>::right(p.left())
```

<a id="sym-1747541"></a>

## boost::spirit::impl::chain_parser::left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 268 · function

```
left_t boost::spirit::impl::chain_parser::left(CaseT const & p)
```

Возвращает результат p.left без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–268

```
268 Возвращает p.left()
```

<a id="sym-1747542"></a>

## boost::spirit::impl::chain_parser::right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 269 · function

```
right_t boost::spirit::impl::chain_parser::right(CaseT const & p)
```

Возвращает результат p.right без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает p.right()
```

<a id="sym-1747543"></a>

## boost::spirit::impl::compound_case_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 294 · prototype

```
boost::spirit::impl::compound_case_parser::BOOST_STATIC_CONSTANT(int,value=RightT::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747544"></a>

## boost::spirit::impl::compound_case_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 295 · prototype

```
boost::spirit::impl::compound_case_parser::BOOST_STATIC_CONSTANT(bool,is_default=IsDefault)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747545"></a>

## boost::spirit::impl::compound_case_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 296 · prototype

```
boost::spirit::impl::compound_case_parser::BOOST_STATIC_CONSTANT(bool,is_simple=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747546"></a>

## boost::spirit::impl::compound_case_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 297 · prototype

```
boost::spirit::impl::compound_case_parser::BOOST_STATIC_CONSTANT(bool,is_epsilon=(is_default && boost::is_same<typename RightT::subject_t,epsilon_parser>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747547"></a>

## boost::spirit::impl::compound_case_parser::compound_case_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 302 · function

```
boost::spirit::impl::compound_case_parser::compound_case_parser(parser<LeftT> const & lhs,parser<RightT> const & rhs)
```

AST · строки 302–304

```
303 Инициализирует — : base_t(lhs.derived(), rhs.derived())
304 Пустое тело функции.
```

<a id="sym-1747548"></a>

## boost::spirit::impl::compound_case_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 314 · prototype

```
parser_result<self_t,ScannerT>::type boost::spirit::impl::compound_case_parser::parse(ScannerT const & scan,CondT const & cond) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1747549"></a>

## boost::spirit::impl::compound_case_parser::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 320 · function

```
compound_case_parser<self_t,case_parser<N1,ParserT1,IsDefault1>,IsDefault1> boost::spirit::impl::compound_case_parser::operator ,(case_parser<N1,ParserT1,IsDefault1> const & p) const
```

AST · строки 320–334

```
324 Вызывает BOOST_STATIC_ASSERT(!default_case<self_t>::value || !IsDefault1)
328 Вызывает BOOST_STATIC_ASSERT( case_chain<self_t>::depth < BOOST_SPIRIT_SWITCH_CASE_LIMIT )
332 Операция — typedef case_parser<N1, ParserT1, IsDefault1> rhs_t;
333 Возвращает compound_case_parser<self_t, rhs_t, IsDefault1>(*this, p)
```

<a id="sym-1747550"></a>

## boost::spirit::impl::BOOST_PP_REPEAT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 433 · function

```
boost::spirit::impl::BOOST_PP_REPEAT(BOOST_PP_DEC (BOOST_SPIRIT_SWITCH_CASE_LIMIT),BOOST_SPIRIT_PARSE_SWITCHES,_)
```

Границы Ctags · строки 433–452

```
449 Вызывает ignore_unused(scan.at_end())
450 Возвращает parse_switch<value, case_chain<self_t>::depth, is_default>:: do_(*this, scan, cond(scan), scan.first)
```

<a id="sym-1747551"></a>

## boost::spirit::impl::cond_functor::cond_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 461 · function

```
boost::spirit::impl::cond_functor::cond_functor(ParserT const & p_)
```

AST · строки 461–463

```
462 Инициализирует — : p(p_)
463 Пустое тело функции.
```

<a id="sym-1747552"></a>

## boost::spirit::impl::cond_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 473 · function

```
condition_result<self_t,ScannerT>::type boost::spirit::impl::cond_functor::operator ()(ScannerT const & scan) const
```

AST · строки 473–480

```
475 Операция — typedef typename parser_result<ParserT, ScannerT>::type result_t;
476 Операция — typedef typename result_t::attr_t attr_t;
478 Объявляет — result_t result(p.parse(scan));
479 Возвращает !result ? attr_t() : result.value()
```

<a id="sym-1747553"></a>

## boost::spirit::impl::make_cond_functor::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 491 · function

```
cond_functor<typename as_parser_t::type> boost::spirit::impl::make_cond_functor::do_(ParserT const & cond)
```

AST · строки 491–495

```
493 Возвращает cond_functor<typename as_parser_t::type>( as_parser_t::convert(cond))
```

<a id="sym-1747554"></a>

## boost::spirit::impl::cond_actor::cond_actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 505 · function

```
boost::spirit::impl::cond_actor::cond_actor(ActorT const & actor_)
```

AST · строки 505–507

```
506 Инициализирует — : actor(actor_)
507 Пустое тело функции.
```

<a id="sym-1747555"></a>

## boost::spirit::impl::cond_actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 518 · function

```
condition_result<self_t,ScannerT>::type boost::spirit::impl::cond_actor::operator ()(ScannerT const &) const
```

Возвращает результат actor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает actor()
```

<a id="sym-1747556"></a>

## boost::spirit::impl::make_cond_functor::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 530 · function

```
cond_actor<::phoenix::actor<ActorT>> boost::spirit::impl::make_cond_functor::do_(::phoenix::actor<ActorT> const & actor)
```

AST · строки 530–533

```
532 Возвращает cond_actor< ::phoenix::actor<ActorT> >(actor)
```

<a id="sym-1747557"></a>

## boost::spirit::impl::get_next_token_cond::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 550 · function

```
condition_result<self_t,ScannerT>::type boost::spirit::impl::get_next_token_cond::operator ()(ScannerT const & scan) const
```

AST · строки 550–555

```
552 Объявляет — typename ScannerT::value_t val(*scan);
553 Операция — ++scan.first
554 Возвращает val
```

<a id="sym-1747558"></a>

## boost::spirit::impl::make_cond_functor::do_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/impl/switch.ipp, строка 562 · function

```
get_next_token_cond boost::spirit::impl::make_cond_functor::do_(get_next_token_cond const & cond)
```

AST · строки 562–565

```
564 Возвращает cond
```

<a id="sym-1747559"></a>

## boost::spirit::lazy_parser::lazy_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/lazy.hpp, строка 44 · function

```
boost::spirit::lazy_parser::lazy_parser(ActorT const & actor_)
```

AST · строки 44–45

```
45 Инициализирует — : actor(actor_)
45 Пустое тело функции.
```

<a id="sym-1747560"></a>

## boost::spirit::lazy_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/lazy.hpp, строка 49 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::lazy_parser::parse(ScannerT const & scan) const
```

AST · строки 49–50

```
50 Возвращает actor().parse(scan)
```

<a id="sym-1747561"></a>

## boost::spirit::lazy_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/lazy.hpp, строка 59 · function

```
lazy_parser<ActorT> boost::spirit::lazy_p(ActorT const & actor)
```

AST · строки 59–60

```
60 Возвращает lazy_parser<ActorT>(actor)
```

<a id="sym-1747562"></a>

## boost::spirit::rule_alias::rule_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/rule_alias.hpp, строка 37 · function

```
boost::spirit::rule_alias::rule_alias()
```

AST · строки 37–38

```
38 Инициализирует — : ptr(0)
38 Пустое тело функции.
```

<a id="sym-1747563"></a>

## boost::spirit::rule_alias::rule_alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/rule_alias.hpp, строка 40 · function

```
boost::spirit::rule_alias::rule_alias(ParserT const & p)
```

AST · строки 40–41

```
41 Инициализирует — : ptr(&p)
41 Пустое тело функции.
```

<a id="sym-1747564"></a>

## boost::spirit::rule_alias::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/rule_alias.hpp, строка 44 · function

```
rule_alias & boost::spirit::rule_alias::operator =(ParserT const & p)
```

AST · строки 44–48

```
46 Записывает в ptr значение &p
47 Возвращает *this
```

<a id="sym-1747565"></a>

## boost::spirit::rule_alias::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/rule_alias.hpp, строка 52 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::rule_alias::parse(ScannerT const & scan) const
```

AST · строки 52–58

```
54 Если (ptr)
55   Возвращает ptr->parse(scan)
56 Иначе
57   Возвращает scan.no_match()
```

<a id="sym-1747566"></a>

## boost::spirit::rule_alias::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/rule_alias.hpp, строка 61 · function

```
ParserT const & boost::spirit::rule_alias::get() const
```

AST · строки 61–65

```
63 Вызывает BOOST_ASSERT(ptr != 0)
64 Возвращает *ptr
```

<a id="sym-1747567"></a>

## boost::spirit::select_parser::select_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/select.hpp, строка 108 · function

```
boost::spirit::select_parser::select_parser(TupleT const & t_)
```

AST · строки 108–110

```
109 Инициализирует — : t(t_)
110 Пустое тело функции.
```

<a id="sym-1747568"></a>

## boost::spirit::select_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/select.hpp, строка 120 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::select_parser::parse(ScannerT const & scan) const
```

AST · строки 120–129

```
122 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
124 Если (!scan.at_end())
125   Возвращает impl::parse_tuple_element< TupleT::length, result_t, TupleT, BehaviourT>::do_(t, scan)
128 Возвращает impl::select_match_gen<result_t, BehaviourT>::do_(scan)
```

<a id="sym-1747569"></a>

## boost::spirit::stored_rule::stored_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/stored_rule.hpp, строка 61 · function

```
boost::spirit::stored_rule::stored_rule()
```

AST · строки 61–61

```
61 Инициализирует — : ptr()
61 Пустое тело функции.
```

<a id="sym-1747570"></a>

## boost::spirit::stored_rule::~stored_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/stored_rule.hpp, строка 62 · function

```
boost::spirit::stored_rule::~stored_rule()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1747571"></a>

## boost::spirit::stored_rule::stored_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/stored_rule.hpp, строка 64 · function

```
boost::spirit::stored_rule::stored_rule(stored_rule const & r)
```

AST · строки 64–65

```
65 Инициализирует — : ptr(r.ptr)
65 Пустое тело функции.
```

<a id="sym-1747572"></a>

## boost::spirit::stored_rule::stored_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/stored_rule.hpp, строка 68 · function

```
boost::spirit::stored_rule::stored_rule(ParserT const & p)
```

AST · строки 68–69

```
69 Инициализирует — : ptr(new impl::concrete_parser<ParserT, scanner_t, attr_t>(p))
69 Пустое тело функции.
```

<a id="sym-1747573"></a>

## boost::spirit::stored_rule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/stored_rule.hpp, строка 72 · function

```
stored_rule & boost::spirit::stored_rule::operator =(ParserT const & p)
```

Границы Ctags · строки 72–76

```
74 Вызывает ptr.reset(new impl::concrete_parser<ParserT, scanner_t, attr_t>(p))
75 Возвращает *this
```

<a id="sym-1747574"></a>

## boost::spirit::stored_rule::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/stored_rule.hpp, строка 78 · function

```
stored_rule & boost::spirit::stored_rule::operator =(stored_rule const & r)
```

Границы Ctags · строки 78–85

```
83 Записывает в ptr значение r.ptr
84 Возвращает *this
```

<a id="sym-1747575"></a>

## boost::spirit::stored_rule::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/stored_rule.hpp, строка 88 · function

```
stored_rule<T0,T1,T2,true> boost::spirit::stored_rule::copy() const
```

AST · строки 88–91

```
90 Возвращает stored_rule<T0, T1, T2, true>(ptr)
```

<a id="sym-1747576"></a>

## boost::spirit::stored_rule::alias

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/stored_rule.hpp, строка 94 · function

```
alias_t boost::spirit::stored_rule::alias() const
```

Возвращает результат alias_t с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает alias_t(*this)
```

<a id="sym-1747577"></a>

## boost::spirit::stored_rule::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/stored_rule.hpp, строка 105 · function

```
abstract_parser_t * boost::spirit::stored_rule::get() const
```

Возвращает результат ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает ptr.get()
```

<a id="sym-1747578"></a>

## boost::spirit::stored_rule::stored_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/stored_rule.hpp, строка 110 · function

```
boost::spirit::stored_rule::stored_rule(shared_ptr<abstract_parser_t> const & ptr)
```

AST · строки 110–111

```
111 Инициализирует — : ptr(ptr)
111 Пустое тело функции.
```

<a id="sym-1747579"></a>

## boost::spirit::switch_parser::switch_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 97 · function

```
boost::spirit::switch_parser::switch_parser(CaseT const & case_)
```

AST · строки 97–99

```
98 Инициализирует — : base_t(case_), cond(CondT())
99 Пустое тело функции.
```

<a id="sym-1747580"></a>

## boost::spirit::switch_parser::switch_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 101 · function

```
boost::spirit::switch_parser::switch_parser(CaseT const & case_,CondT const & cond_)
```

AST · строки 101–103

```
102 Инициализирует — : base_t(case_), cond(cond_)
103 Пустое тело функции.
```

<a id="sym-1747581"></a>

## boost::spirit::switch_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 113 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::switch_parser::parse(ScannerT const & scan) const
```

AST · строки 113–117

```
115 Возвращает this->subject().parse(scan, impl::make_cond_functor<CondT>::do_(cond))
```

<a id="sym-1747582"></a>

## boost::spirit::switch_cond_parser::switch_cond_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 126 · function

```
boost::spirit::switch_cond_parser::switch_cond_parser(CondT const & cond_)
```

AST · строки 126–128

```
127 Инициализирует — : cond(cond_)
128 Пустое тело функции.
```

<a id="sym-1747583"></a>

## boost::spirit::switch_cond_parser::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 132 · function

```
switch_parser<ParserT,CondT> boost::spirit::switch_cond_parser::operator [](parser<ParserT> const & p) const
```

AST · строки 132–135

```
134 Возвращает switch_parser<ParserT, CondT>(p.derived(), cond)
```

<a id="sym-1747584"></a>

## boost::spirit::case_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 151 · prototype

```
boost::spirit::case_parser::BOOST_STATIC_CONSTANT(int,value=N)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747585"></a>

## boost::spirit::case_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 152 · prototype

```
boost::spirit::case_parser::BOOST_STATIC_CONSTANT(bool,is_default=IsDefault)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747586"></a>

## boost::spirit::case_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 153 · prototype

```
boost::spirit::case_parser::BOOST_STATIC_CONSTANT(bool,is_simple=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747587"></a>

## boost::spirit::case_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 154 · prototype

```
boost::spirit::case_parser::BOOST_STATIC_CONSTANT(bool,is_epsilon=(is_default && boost::is_same<self_subject_t,epsilon_parser>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747588"></a>

## boost::spirit::case_parser::case_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 158 · function

```
boost::spirit::case_parser::case_parser(parser<ParserT> const & p)
```

AST · строки 158–160

```
159 Инициализирует — : base_t(p.derived())
160 Пустое тело функции.
```

<a id="sym-1747589"></a>

## boost::spirit::case_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 170 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::case_parser::parse(ScannerT const & scan,CondT const & cond) const
```

AST · строки 170–184

```
172 Операция — typedef impl::default_case<self_t> default_t;
174 Если (!scan.at_end())
175   Операция — typedef impl::default_delegate_parse< value, is_default, default_t::value> default_parse_t;
178   Объявляет — typename ScannerT::iterator_t const save(scan.first);
179   Возвращает default_parse_t::parse(cond(scan), *this, *this, scan, save)
183 Возвращает default_t::is_epsilon ? scan.empty_match() : scan.no_match()
```

<a id="sym-1747590"></a>

## boost::spirit::case_parser::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 190 · function

```
impl::compound_case_parser<self_t,case_parser<N1,ParserT1,IsDefault1>,IsDefault1> boost::spirit::case_parser::operator ,(case_parser<N1,ParserT1,IsDefault1> const & p) const
```

AST · строки 190–198

```
194 Вызывает BOOST_STATIC_ASSERT(!is_default || !IsDefault1)
196 Операция — typedef case_parser<N1, ParserT1, IsDefault1> right_t;
197 Возвращает impl::compound_case_parser<self_t, right_t, IsDefault1>(*this, p)
```

<a id="sym-1747591"></a>

## boost::spirit::switch_parser_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 210 · function

```
switch_cond_parser<CondT> boost::spirit::switch_parser_gen::operator ()(CondT const & cond) const
```

AST · строки 210–213

```
212 Возвращает switch_cond_parser<CondT>(cond)
```

<a id="sym-1747592"></a>

## boost::spirit::switch_parser_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 219 · function

```
switch_parser<CaseT> boost::spirit::switch_parser_gen::operator [](parser<CaseT> const & p) const
```

AST · строки 219–222

```
221 Возвращает switch_parser<CaseT>(p.derived())
```

<a id="sym-1747593"></a>

## boost::spirit::case_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 230 · function

```
case_parser<N,ParserT,false> boost::spirit::case_p(parser<ParserT> const & p)
```

AST · строки 230–233

```
232 Возвращает case_parser<N, ParserT, false>(p)
```

<a id="sym-1747594"></a>

## boost::spirit::default_parser_gen::default_parser_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 239 · function

```
boost::spirit::default_parser_gen::default_parser_gen()
```

AST · строки 239–242

```
240 Инициализирует — : case_parser<BOOST_SPIRIT_DEFAULTCASE_MAGIC, epsilon_parser, true> (epsilon_p)
242 Пустое тело функции.
```

<a id="sym-1747595"></a>

## boost::spirit::default_parser_gen::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/switch.hpp, строка 246 · function

```
case_parser<BOOST_SPIRIT_DEFAULTCASE_MAGIC,ParserT,true> boost::spirit::default_parser_gen::operator ()(parser<ParserT> const & p) const
```

AST · строки 246–249

```
248 Возвращает case_parser<BOOST_SPIRIT_DEFAULTCASE_MAGIC, ParserT, true>(p)
```

<a id="sym-1747596"></a>

## boost::spirit::impl::while_parser::while_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/while.hpp, строка 49 · function

```
boost::spirit::impl::while_parser::while_parser(ParsableT const & body,CondT const & cond)
```

AST · строки 49–52

```
50 Инициализирует — : eval_t(cond_as_parser_t::convert(cond)) , base_t(as_parser_t::convert(body))
52 Пустое тело функции.
```

<a id="sym-1747597"></a>

## boost::spirit::impl::while_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/while.hpp, строка 67 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::impl::while_parser::parse(ScannerT const & scan) const
```

AST · строки 67–93

```
69 Операция — typedef typename parser_result<parser_t, ScannerT>::type sresult_t;
70 Операция — typedef typename ScannerT::iterator_t iterator_t;
72 Объявляет — iterator_t save(scan.first);
73 Объявляет — std::size_t length = 0;
74 Объявляет — std::ptrdiff_t eval_length = 0;
76 Объявляет — bool dont_check_condition = is_do_parser;
78 Цикл с условием — while (dont_check_condition || (eval_length=this->evaluate(scan))>=0)
80   Записывает в dont_check_condition значение false
81   Обновляет length операцией += с eval_length
82   Объявляет — sresult_t tmp(this->subject().parse(scan));
83   Если (tmp)
85     Обновляет length операцией += с tmp.length()
87   Иначе
89     Возвращает scan.no_match()
92 Возвращает scan.create_match(length, nil_t(), save, scan.first)
```

<a id="sym-1747598"></a>

## boost::spirit::impl::while_parser_gen::while_parser_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/while.hpp, строка 104 · function

```
boost::spirit::impl::while_parser_gen::while_parser_gen(CondT const & cond_)
```

AST · строки 104–104

```
104 Инициализирует — : cond(cond_)
104 Пустое тело функции.
```

<a id="sym-1747599"></a>

## boost::spirit::impl::while_parser_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/while.hpp, строка 110 · function

```
while_parser<ParsableT,CondT,false> boost::spirit::impl::while_parser_gen::operator [](ParsableT const & subject) const
```

AST · строки 110–113

```
112 Возвращает while_parser<ParsableT, CondT, false>(subject, cond)
```

<a id="sym-1747600"></a>

## boost::spirit::impl::do_while_parser_gen::do_while_parser_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/while.hpp, строка 134 · function

```
boost::spirit::impl::do_while_parser_gen::do_while_parser_gen(ParsableT const & body_parser)
```

AST · строки 134–136

```
135 Инициализирует — : body(body_parser)
136 Пустое тело функции.
```

<a id="sym-1747601"></a>

## boost::spirit::impl::do_while_parser_gen::while_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/while.hpp, строка 142 · function

```
while_parser<ParsableT,CondT,true> boost::spirit::impl::do_while_parser_gen::while_p(CondT cond) const
```

AST · строки 142–145

```
144 Возвращает while_parser<ParsableT, CondT, true>(body, cond)
```

<a id="sym-1747602"></a>

## boost::spirit::impl::do_parser_gen::do_parser_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/while.hpp, строка 159 · function

```
boost::spirit::impl::do_parser_gen::do_parser_gen()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1747603"></a>

## boost::spirit::impl::do_parser_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/while.hpp, строка 163 · function

```
impl::do_while_parser_gen<ParsableT> boost::spirit::impl::do_parser_gen::operator [](ParsableT const & body) const
```

AST · строки 163–166

```
165 Возвращает impl::do_while_parser_gen<ParsableT>(body)
```

<a id="sym-1747604"></a>

## boost::spirit::while_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/dynamic/while.hpp, строка 175 · function

```
impl::while_parser_gen<CondT> boost::spirit::while_p(CondT const & cond)
```

AST · строки 175–178

```
177 Возвращает impl::while_parser_gen<CondT>(cond)
```

<a id="sym-1747605"></a>

## boost::spirit::parser_error_base::parser_error_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 41 · function

```
boost::spirit::parser_error_base::parser_error_base()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1747606"></a>

## boost::spirit::parser_error_base::~parser_error_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 42 · function

```
boost::spirit::parser_error_base::~parser_error_base()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1747607"></a>

## boost::spirit::parser_error_base::parser_error_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 46 · function

```
boost::spirit::parser_error_base::parser_error_base(parser_error_base const & rhs)
```

AST · строки 46–47

```
47 Инициализирует — : std::exception(rhs)
47 Пустое тело функции.
```

<a id="sym-1747608"></a>

## boost::spirit::parser_error_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 48 · function

```
parser_error_base & boost::spirit::parser_error_base::operator =(parser_error_base const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 48–51

```
50 Возвращает *this
```

<a id="sym-1747609"></a>

## boost::spirit::parser_error::parser_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 74 · function

```
boost::spirit::parser_error::parser_error(IteratorT where_,ErrorDescrT descriptor_)
```

AST · строки 74–75

```
75 Инициализирует — : where(where_), descriptor(descriptor_)
75 Пустое тело функции.
```

<a id="sym-1747610"></a>

## boost::spirit::parser_error::parser_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 77 · function

```
boost::spirit::parser_error::parser_error(parser_error const & rhs)
```

AST · строки 77–79

```
78 Инициализирует — : parser_error_base(rhs) , where(rhs.where), descriptor(rhs.descriptor)
79 Пустое тело функции.
```

<a id="sym-1747611"></a>

## boost::spirit::parser_error::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 82 · function

```
parser_error & boost::spirit::parser_error::operator =(parser_error const & rhs)
```

AST · строки 82–87

```
84 Записывает в where значение rhs.where
85 Записывает в descriptor значение rhs.descriptor
86 Возвращает *this
```

<a id="sym-1747612"></a>

## boost::spirit::parser_error::~parser_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 90 · function

```
boost::spirit::parser_error::~parser_error()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1747613"></a>

## boost::spirit::parser_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 93 · function

```
const char * boost::spirit::parser_error::what() const
```

AST · строки 93–96

```
95 Возвращает "BOOST_SPIRIT_CLASSIC_NS::parser_error"
```

<a id="sym-1747614"></a>

## boost::spirit::throw_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 105 · function

```
void boost::spirit::throw_(IteratorT where,ErrorDescrT descriptor)
```

AST · строки 105–109

```
107 Вызывает boost::throw_exception( parser_error<ErrorDescrT, IteratorT>(where, descriptor))
```

<a id="sym-1747615"></a>

## boost::spirit::assertive_parser::assertive_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 129 · function

```
boost::spirit::assertive_parser::assertive_parser(ParserT const & parser,ErrorDescrT descriptor_)
```

AST · строки 129–130

```
130 Инициализирует — : base_t(parser), descriptor(descriptor_)
130 Пустое тело функции.
```

<a id="sym-1747616"></a>

## boost::spirit::assertive_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 140 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::assertive_parser::parse(ScannerT const & scan) const
```

AST · строки 140–150

```
142 Операция — typedef typename parser_result<ParserT, ScannerT>::type result_t;
144 Объявляет — result_t hit = this->subject().parse(scan);
145 Если (!hit)
147   Вызывает throw_(scan.first, descriptor)
149 Возвращает hit
```

<a id="sym-1747617"></a>

## boost::spirit::assertion::assertion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 187 · function

```
boost::spirit::assertion::assertion(ErrorDescrT descriptor_)
```

AST · строки 187–188

```
188 Инициализирует — : descriptor(descriptor_)
188 Пустое тело функции.
```

<a id="sym-1747618"></a>

## boost::spirit::assertion::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 192 · function

```
assertive_parser<ErrorDescrT,ParserT> boost::spirit::assertion::operator ()(ParserT const & parser) const
```

AST · строки 192–195

```
194 Возвращает assertive_parser<ErrorDescrT, ParserT>(parser, descriptor)
```

<a id="sym-1747619"></a>

## boost::spirit::error_status::error_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 222 · function

```
boost::spirit::error_status::error_status(result_t result_=fail,std::ptrdiff_t length_=-1,T const & value_=T ())
```

AST · строки 222–226

```
226 Инициализирует — : result(result_), length(length_), value(value_)
226 Пустое тело функции.
```

<a id="sym-1747620"></a>

## boost::spirit::impl::fallback_parser_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 255 · prototype

```
RT boost::spirit::impl::fallback_parser_parse(ParserT const & p,ScannerT const & scan)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747628)

<a id="sym-1747621"></a>

## boost::spirit::fallback_parser::fallback_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 272 · function

```
boost::spirit::fallback_parser::fallback_parser(ParserT const & parser,HandlerT const & handler_)
```

AST · строки 272–273

```
273 Инициализирует — : base_t(parser), handler(handler_)
273 Пустое тело функции.
```

<a id="sym-1747622"></a>

## boost::spirit::fallback_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 283 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::fallback_parser::parse(ScannerT const & scan) const
```

AST · строки 283–287

```
285 Операция — typedef typename parser_result<self_t, ScannerT>::type result_t;
286 Возвращает impl::fallback_parser_parse<result_t>(*this, scan)
```

<a id="sym-1747623"></a>

## boost::spirit::guard_gen::guard_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 322 · function

```
boost::spirit::guard_gen::guard_gen(ParserT const & p)
```

AST · строки 322–323

```
323 Инициализирует — : unary<ParserT, nil_t>(p)
323 Пустое тело функции.
```

<a id="sym-1747624"></a>

## boost::spirit::guard_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 327 · function

```
fallback_parser<ErrorDescrT,ParserT,HandlerT> boost::spirit::guard_gen::operator [](HandlerT const & handler) const
```

AST · строки 327–331

```
329 Возвращает fallback_parser<ErrorDescrT, ParserT, HandlerT> (this->subject(), handler)
```

<a id="sym-1747625"></a>

## boost::spirit::guard::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 345 · function

```
guard_gen<ErrorDescrT,ParserT> boost::spirit::guard::generate(ParserT const & parser)
```

AST · строки 345–348

```
347 Возвращает guard_gen<ErrorDescrT, ParserT>(parser)
```

<a id="sym-1747626"></a>

## boost::spirit::guard::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/exceptions.hpp, строка 352 · function

```
guard_gen<ErrorDescrT,ParserT> boost::spirit::guard::operator ()(ParserT const & parser) const
```

AST · строки 352–355

```
354 Возвращает guard_gen<ErrorDescrT, ParserT>(parser)
```

<a id="sym-1747627"></a>

## boost::spirit::impl::fallback_parser_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/impl/exceptions.ipp, строка 21 · prototype

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::fallback_parser_helper(ParserT const & subject,ScannerT const & scan)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747629)

<a id="sym-1747628"></a>

## boost::spirit::impl::fallback_parser_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/impl/exceptions.ipp, строка 25 · function

```
RT boost::spirit::impl::fallback_parser_parse(ParserT const & p,ScannerT const & scan)
```

AST · строки 25–65

```
27 Операция — typedef typename ScannerT::iterator_t iterator_t;
28 Операция — typedef typename RT::attr_t attr_t;
29 Операция — typedef error_status<attr_t> error_status_t;
30 Операция — typedef typename ParserT::error_descr_t error_descr_t;
32 Объявляет — iterator_t save = scan.first;
33 Объявляет — error_status_t hr(error_status_t::retry);
35 Цикл с условием — while (hr.result == error_status_t::retry)
37   Защищённый блок — try
39     Ветка препроцессора — #ifndef __BORLANDC__
40       Возвращает p.subject().parse(scan)
41       Ветка препроцессора — #else
42         Возвращает impl::fallback_parser_helper(p, scan)
46     Обработчик исключения — catch (parser_error<error_descr_t, iterator_t>& error)
48       Записывает в scan.first значение save
49       Записывает в hr значение p.handler(scan, error)
50       Выбор ветви — switch (hr.result)
52         Ветка error_status_t::fail
53           Возвращает scan.no_match()
54         Ветка error_status_t::accept
55           Возвращает scan.create_match (std::size_t(hr.length), hr.value, save, scan.first)
57         Ветка error_status_t::rethrow
58           Вызывает boost::throw_exception(error)
59         Ветка default
60           Переходит к следующей итерации — continue;
64 Возвращает scan.no_match()
```

<a id="sym-1747629"></a>

## boost::spirit::impl::fallback_parser_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/error_handling/impl/exceptions.ipp, строка 78 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::fallback_parser_helper(ParserT const & p,ScannerT const & scan)
```

AST · строки 78–81

```
80 Возвращает p.subject().parse(scan)
```

<a id="sym-1747630"></a>

## boost::spirit::file_iterator::file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/file_iterator.hpp, строка 166 · function

```
boost::spirit::file_iterator::file_iterator()
```

AST · строки 166–167

```
167 Пустое тело функции.
```

<a id="sym-1747631"></a>

## boost::spirit::file_iterator::file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/file_iterator.hpp, строка 169 · function

```
boost::spirit::file_iterator::file_iterator(std::string const & fileName)
```

AST · строки 169–171

```
170 Инициализирует — : base_t(adapted_t(fileName))
171 Пустое тело функции.
```

<a id="sym-1747632"></a>

## boost::spirit::file_iterator::file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/file_iterator.hpp, строка 173 · function

```
boost::spirit::file_iterator::file_iterator(const base_t & iter)
```

AST · строки 173–175

```
174 Инициализирует — : base_t(iter)
175 Пустое тело функции.
```

<a id="sym-1747633"></a>

## boost::spirit::file_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/file_iterator.hpp, строка 177 · prototype

```
file_iterator & boost::spirit::file_iterator::operator =(const base_t & iter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747634"></a>

## boost::spirit::file_iterator::make_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/file_iterator.hpp, строка 178 · prototype

```
file_iterator boost::spirit::file_iterator::make_end(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747635"></a>

## boost::spirit::file_iterator::operator_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/file_iterator.hpp, строка 182 · function

```
bool boost::spirit::file_iterator::operator_bool(void) const
```

Возвращает результат this->base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–183

```
183 Возвращает this->base()
```

<a id="sym-1747636"></a>

## boost::spirit::file_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/file_iterator.hpp, строка 188 · function

```
base_t::reference boost::spirit::file_iterator::dereference() const
```

AST · строки 188–191

```
190 Возвращает this->base_reference().get_cur_char()
```

<a id="sym-1747637"></a>

## boost::spirit::file_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/file_iterator.hpp, строка 193 · function

```
void boost::spirit::file_iterator::increment()
```

AST · строки 193–196

```
195 Вызывает this->base_reference().next_char()
```

<a id="sym-1747638"></a>

## boost::spirit::file_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/file_iterator.hpp, строка 198 · function

```
void boost::spirit::file_iterator::decrement()
```

AST · строки 198–201

```
200 Вызывает this->base_reference().prev_char()
```

<a id="sym-1747639"></a>

## boost::spirit::file_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/file_iterator.hpp, строка 203 · function

```
void boost::spirit::file_iterator::advance(typename base_t::difference_type n)
```

AST · строки 203–206

```
205 Вызывает this->base_reference().advance(n)
```

<a id="sym-1747640"></a>

## boost::spirit::file_iterator::distance_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/file_iterator.hpp, строка 212 · function

```
base_t::difference_type boost::spirit::file_iterator::distance_to(iterator_adaptor<OtherDerivedT,OtherIteratorT,V,C,R,D> const & x) const
```

AST · строки 212–217

```
216 Возвращает x.base().distance(this->base_reference())
```

<a id="sym-1747641"></a>

## boost::spirit::fixed_size_queue::position::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 168 · function

```
boost::spirit::fixed_size_queue::position::position()
```

AST · строки 168–168

```
168 Инициализирует — : self(0), pos(0)
168 Пустое тело функции.
```

<a id="sym-1747642"></a>

## boost::spirit::fixed_size_queue::position::position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 173 · function

```
boost::spirit::fixed_size_queue::position::position(const fixed_size_queue * s,std::size_t p)
```

AST · строки 173–175

```
174 Инициализирует — : self(const_cast<fixed_size_queue*>(s)), pos(p)
175 Пустое тело функции.
```

<a id="sym-1747643"></a>

## boost::spirit::fixed_size_queue::fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 188 · prototype

```
boost::spirit::fixed_size_queue::fixed_size_queue()
```

[Разбор связанной реализации](symbols-1748.md#sym-1747661)

<a id="sym-1747644"></a>

## boost::spirit::fixed_size_queue::fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 189 · prototype

```
boost::spirit::fixed_size_queue::fixed_size_queue(const fixed_size_queue & x)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747662)

<a id="sym-1747645"></a>

## boost::spirit::fixed_size_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 190 · prototype

```
fixed_size_queue & boost::spirit::fixed_size_queue::operator =(const fixed_size_queue & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1747646"></a>

## boost::spirit::fixed_size_queue::~fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 191 · prototype

```
boost::spirit::fixed_size_queue::~fixed_size_queue()
```

[Разбор связанной реализации](symbols-1748.md#sym-1747664)

<a id="sym-1747647"></a>

## boost::spirit::fixed_size_queue::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 193 · prototype

```
void boost::spirit::fixed_size_queue::push_back(const T & e)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747665)

<a id="sym-1747648"></a>

## boost::spirit::fixed_size_queue::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 194 · prototype

```
void boost::spirit::fixed_size_queue::push_front(const T & e)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747666)

<a id="sym-1747649"></a>

## boost::spirit::fixed_size_queue::serve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 195 · prototype

```
void boost::spirit::fixed_size_queue::serve(T & e)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747667)

<a id="sym-1747650"></a>

## boost::spirit::fixed_size_queue::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 196 · prototype

```
void boost::spirit::fixed_size_queue::pop_front()
```

[Разбор связанной реализации](symbols-1748.md#sym-1747668)

<a id="sym-1747651"></a>

## boost::spirit::fixed_size_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 198 · function

```
bool boost::spirit::fixed_size_queue::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 198–201

```
200 Возвращает m_size == 0
```

<a id="sym-1747652"></a>

## boost::spirit::fixed_size_queue::full

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 203 · function

```
bool boost::spirit::fixed_size_queue::full() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда N.

AST · строки 203–206

```
205 Возвращает m_size == N
```

<a id="sym-1747653"></a>

## boost::spirit::fixed_size_queue::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 208 · function

```
iterator boost::spirit::fixed_size_queue::begin()
```

AST · строки 208–211

```
210 Возвращает iterator(position(this, m_head))
```

<a id="sym-1747654"></a>

## boost::spirit::fixed_size_queue::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 213 · function

```
const_iterator boost::spirit::fixed_size_queue::begin() const
```

AST · строки 213–216

```
215 Возвращает const_iterator(position(this, m_head))
```

<a id="sym-1747655"></a>

## boost::spirit::fixed_size_queue::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 218 · function

```
iterator boost::spirit::fixed_size_queue::end()
```

AST · строки 218–221

```
220 Возвращает iterator(position(this, m_tail))
```

<a id="sym-1747656"></a>

## boost::spirit::fixed_size_queue::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 223 · function

```
const_iterator boost::spirit::fixed_size_queue::end() const
```

AST · строки 223–226

```
225 Возвращает const_iterator(position(this, m_tail))
```

<a id="sym-1747657"></a>

## boost::spirit::fixed_size_queue::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 228 · function

```
std::size_t boost::spirit::fixed_size_queue::size() const
```

AST · строки 228–231

```
230 Возвращает m_size
```

<a id="sym-1747658"></a>

## boost::spirit::fixed_size_queue::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 233 · function

```
T & boost::spirit::fixed_size_queue::front()
```

Возвращает результат индексирования m_queue значением m_head. Проверка допустимости индекса внутри оператора [] зависит от типа m_queue.

Границы Ctags · строки 233–236

```
235 Возвращает m_queue[m_head]
```

<a id="sym-1747659"></a>

## boost::spirit::fixed_size_queue::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 238 · function

```
const T & boost::spirit::fixed_size_queue::front() const
```

Возвращает результат индексирования m_queue значением m_head. Проверка допустимости индекса внутри оператора [] зависит от типа m_queue.

Границы Ctags · строки 238–241

```
240 Возвращает m_queue[m_head]
```

<a id="sym-1747660"></a>

## boost::spirit::fixed_size_queue::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 246 · prototype

```
boost::spirit::fixed_size_queue::BOOST_STATIC_CONSTANT(std::size_t,MAX_SIZE=N)
```

[Одноимённые определения макроса](macros.md#macro-144)

Комментарий исходника

```
Redefine the template parameters to avoid using partial template
specialization on the iterator policy to extract N.
```

<a id="sym-1747661"></a>

## boost::spirit::fixed_size_queue::fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 256 · function

```
boost::spirit::fixed_size_queue::fixed_size_queue()
```

AST · строки 256–265

```
257 Инициализирует — : m_head(0) , m_tail(0) , m_size(0)
261 Вызывает BOOST_SPIRIT_ASSERT(m_size <= N+1)
262 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
263 Вызывает BOOST_SPIRIT_ASSERT(m_head <= N+1)
264 Вызывает BOOST_SPIRIT_ASSERT(m_tail <= N+1)
```

<a id="sym-1747662"></a>

## boost::spirit::fixed_size_queue::fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 269 · function

```
boost::spirit::fixed_size_queue::fixed_size_queue(const fixed_size_queue & x)
```

AST · строки 269–279

```
270 Инициализирует — : m_head(x.m_head) , m_tail(x.m_tail) , m_size(x.m_size)
274 Вызывает copy(x.begin(), x.end(), begin())
275 Вызывает BOOST_SPIRIT_ASSERT(m_size <= N+1)
276 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
277 Вызывает BOOST_SPIRIT_ASSERT(m_head <= N+1)
278 Вызывает BOOST_SPIRIT_ASSERT(m_tail <= N+1)
```

<a id="sym-1747663"></a>

## boost::spirit::fixed_size_queue::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 283 · function

```
fixed_size_queue<T,N> & boost::spirit::fixed_size_queue::operator =(const fixed_size_queue & x)
```

AST · строки 283–298

```
285 Если (this != &x)
287   Записывает в m_head значение x.m_head
288   Записывает в m_tail значение x.m_tail
289   Записывает в m_size значение x.m_size
290   Вызывает copy(x.begin(), x.end(), begin())
292 Вызывает BOOST_SPIRIT_ASSERT(m_size <= N+1)
293 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
294 Вызывает BOOST_SPIRIT_ASSERT(m_head <= N+1)
295 Вызывает BOOST_SPIRIT_ASSERT(m_tail <= N+1)
297 Возвращает *this
```

<a id="sym-1747664"></a>

## boost::spirit::fixed_size_queue::~fixed_size_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 302 · function

```
boost::spirit::fixed_size_queue::~fixed_size_queue()
```

AST · строки 302–308

```
304 Вызывает BOOST_SPIRIT_ASSERT(m_size <= N+1)
305 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
306 Вызывает BOOST_SPIRIT_ASSERT(m_head <= N+1)
307 Вызывает BOOST_SPIRIT_ASSERT(m_tail <= N+1)
```

<a id="sym-1747665"></a>

## boost::spirit::fixed_size_queue::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 312 · function

```
void boost::spirit::fixed_size_queue::push_back(const T & e)
```

AST · строки 312–332

```
314 Вызывает BOOST_SPIRIT_ASSERT(m_size <= N+1)
315 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
316 Вызывает BOOST_SPIRIT_ASSERT(m_head <= N+1)
317 Вызывает BOOST_SPIRIT_ASSERT(m_tail <= N+1)
319 Вызывает BOOST_SPIRIT_ASSERT(!full())
321 Записывает в m_queue[m_tail] значение e
322 Операция — ++m_size
323 Операция — ++m_tail
324 Если (m_tail == N+1)
325   Записывает в m_tail значение 0
328 Вызывает BOOST_SPIRIT_ASSERT(m_size <= N+1)
329 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
330 Вызывает BOOST_SPIRIT_ASSERT(m_head <= N+1)
331 Вызывает BOOST_SPIRIT_ASSERT(m_tail <= N+1)
```

<a id="sym-1747666"></a>

## boost::spirit::fixed_size_queue::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 336 · function

```
void boost::spirit::fixed_size_queue::push_front(const T & e)
```

AST · строки 336–357

```
338 Вызывает BOOST_SPIRIT_ASSERT(m_size <= N+1)
339 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
340 Вызывает BOOST_SPIRIT_ASSERT(m_head <= N+1)
341 Вызывает BOOST_SPIRIT_ASSERT(m_tail <= N+1)
343 Вызывает BOOST_SPIRIT_ASSERT(!full())
345 Если (m_head == 0)
346   Записывает в m_head значение N
347 Иначе
348   Операция — --m_head
350 Записывает в m_queue[m_head] значение e
351 Операция — ++m_size
353 Вызывает BOOST_SPIRIT_ASSERT(m_size <= N+1)
354 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
355 Вызывает BOOST_SPIRIT_ASSERT(m_head <= N+1)
356 Вызывает BOOST_SPIRIT_ASSERT(m_tail <= N+1)
```

<a id="sym-1747667"></a>

## boost::spirit::fixed_size_queue::serve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 362 · function

```
void boost::spirit::fixed_size_queue::serve(T & e)
```

AST · строки 362–371

```
364 Вызывает BOOST_SPIRIT_ASSERT(m_size <= N+1)
365 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
366 Вызывает BOOST_SPIRIT_ASSERT(m_head <= N+1)
367 Вызывает BOOST_SPIRIT_ASSERT(m_tail <= N+1)
369 Записывает в e значение m_queue[m_head]
370 Вызывает pop_front()
```

<a id="sym-1747668"></a>

## boost::spirit::fixed_size_queue::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/fixed_size_queue.hpp, строка 377 · function

```
void boost::spirit::fixed_size_queue::pop_front()
```

AST · строки 377–393

```
379 Вызывает BOOST_SPIRIT_ASSERT(m_size <= N+1)
380 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
381 Вызывает BOOST_SPIRIT_ASSERT(m_head <= N+1)
382 Вызывает BOOST_SPIRIT_ASSERT(m_tail <= N+1)
384 Операция — ++m_head
385 Если (m_head == N+1)
386   Записывает в m_head значение 0
387 Операция — --m_size
389 Вызывает BOOST_SPIRIT_ASSERT(m_size <= N+1)
390 Операция — BOOST_SPIRIT_ASSERT_FSQ_SIZE
391 Вызывает BOOST_SPIRIT_ASSERT(m_head <= N+1)
392 Вызывает BOOST_SPIRIT_ASSERT(m_tail <= N+1)
```

<a id="sym-1747669"></a>

## boost::spirit::fileiter_impl::std_file_iterator::std_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 63 · function

```
boost::spirit::fileiter_impl::std_file_iterator::std_file_iterator()
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-1747670"></a>

## boost::spirit::fileiter_impl::std_file_iterator::std_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 66 · function

```
boost::spirit::fileiter_impl::std_file_iterator::std_file_iterator(std::string const & fileName)
```

AST · строки 66–80

```
68 Объявляет — using namespace std;
69 Объявляет — FILE* f = fopen(fileName.c_str(), "rb");
73 Если (f)
75   Вызывает m_file.reset(f, fclose)
76   Записывает в m_pos значение 0
77   Записывает в m_eof значение false
78   Вызывает update_char()
```

<a id="sym-1747671"></a>

## boost::spirit::fileiter_impl::std_file_iterator::std_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 82 · function

```
boost::spirit::fileiter_impl::std_file_iterator::std_file_iterator(const std_file_iterator & iter)
```

AST · строки 82–83

```
83 Записывает в *this значение iter
```

<a id="sym-1747672"></a>

## boost::spirit::fileiter_impl::std_file_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 85 · function

```
std_file_iterator & boost::spirit::fileiter_impl::std_file_iterator::operator =(const std_file_iterator & iter)
```

Границы Ctags · строки 85–93

```
87 Записывает в m_file значение iter.m_file
88 Записывает в m_curChar значение iter.m_curChar
89 Записывает в m_eof значение iter.m_eof
90 Записывает в m_pos значение iter.m_pos
92 Возвращает *this
```

<a id="sym-1747673"></a>

## boost::spirit::fileiter_impl::std_file_iterator::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 97 · function

```
boost::spirit::fileiter_impl::std_file_iterator::operator bool() const
```

Выбирает возвращаемое выражение по условию m_file. При истинном условии вычисляется true, при ложном — false.

Границы Ctags · строки 97–98

```
98 Возвращает m_file ? true : false
```

<a id="sym-1747674"></a>

## boost::spirit::fileiter_impl::std_file_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 100 · function

```
bool boost::spirit::fileiter_impl::std_file_iterator::operator ==(const std_file_iterator & iter) const
```

AST · строки 100–104

```
102 Возвращает (m_file == iter.m_file) && (m_eof == iter.m_eof) && (m_pos == iter.m_pos)
```

<a id="sym-1747675"></a>

## boost::spirit::fileiter_impl::std_file_iterator::get_cur_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 106 · function

```
const CharT & boost::spirit::fileiter_impl::std_file_iterator::get_cur_char(void) const
```

Границы Ctags · строки 106–109

```
108 Возвращает m_curChar
```

<a id="sym-1747676"></a>

## boost::spirit::fileiter_impl::std_file_iterator::prev_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 111 · function

```
void boost::spirit::fileiter_impl::std_file_iterator::prev_char(void)
```

AST · строки 111–115

```
113 Обновляет m_pos операцией -= с sizeof(CharT)
114 Вызывает update_char()
```

<a id="sym-1747677"></a>

## boost::spirit::fileiter_impl::std_file_iterator::next_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 117 · function

```
void boost::spirit::fileiter_impl::std_file_iterator::next_char(void)
```

AST · строки 117–121

```
119 Обновляет m_pos операцией += с sizeof(CharT)
120 Вызывает update_char()
```

<a id="sym-1747678"></a>

## boost::spirit::fileiter_impl::std_file_iterator::seek_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 123 · function

```
void boost::spirit::fileiter_impl::std_file_iterator::seek_end(void)
```

AST · строки 123–129

```
125 Объявляет — using namespace std;
126 Вызывает fseek(m_file.get(), 0, SEEK_END)
127 Записывает в m_pos значение ftell(m_file.get()) / sizeof(CharT)
128 Записывает в m_eof значение true
```

<a id="sym-1747679"></a>

## boost::spirit::fileiter_impl::std_file_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 131 · function

```
void boost::spirit::fileiter_impl::std_file_iterator::advance(std::ptrdiff_t n)
```

AST · строки 131–135

```
133 Обновляет m_pos операцией += с static_cast<long>(n) * sizeof(CharT)
134 Вызывает update_char()
```

<a id="sym-1747680"></a>

## boost::spirit::fileiter_impl::std_file_iterator::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 137 · function

```
std::ptrdiff_t boost::spirit::fileiter_impl::std_file_iterator::distance(const std_file_iterator & iter) const
```

AST · строки 137–140

```
139 Возвращает (std::ptrdiff_t)(m_pos - iter.m_pos) / sizeof(CharT)
```

<a id="sym-1747681"></a>

## boost::spirit::fileiter_impl::std_file_iterator::update_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 148 · function

```
void boost::spirit::fileiter_impl::std_file_iterator::update_char(void)
```

AST · строки 148–155

```
150 Объявляет — using namespace std;
151 Если (ftell(m_file.get()) != m_pos)
152   Вызывает fseek(m_file.get(), m_pos, SEEK_SET)
154 Записывает в m_eof значение (fread(&m_curChar, sizeof(CharT), 1, m_file.get()) < 1)
```

<a id="sym-1747682"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 179 · function

```
boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator()
```

AST · строки 179–181

```
180 Инициализирует — : m_filesize(0), m_curChar(0)
181 Пустое тело функции.
```

<a id="sym-1747683"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 183 · function

```
boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator(std::string const & fileName)
```

AST · строки 183–244

```
184 Инициализирует — : m_filesize(0), m_curChar(0)
186 Объявляет — HANDLE hFile = ::CreateFileA( fileName.c_str(), GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_FLAG_SEQUENTIAL_SCAN, NULL );
196 Если (hFile == INVALID_HANDLE_VALUE)
197   Завершает вызов без значения
201 Записывает в m_filesize значение ::GetFileSize(hFile, NULL)
203 Объявляет — HANDLE hMap = ::CreateFileMapping( hFile, NULL, PAGE_READONLY, 0, 0, NULL );
211 Если (hMap == NULL)
213   Вызывает ::CloseHandle(hFile)
214   Завершает вызов без значения
217 Объявляет — LPVOID pMem = ::MapViewOfFile( hMap, FILE_MAP_READ, 0, 0, 0 );
223 Если (pMem == NULL)
225   Вызывает ::CloseHandle(hMap)
226   Вызывает ::CloseHandle(hFile)
227   Завершает вызов без значения
233 Вызывает ::CloseHandle(hMap)
237 Вызывает ::CloseHandle(hFile)
240 Вызывает m_mem.reset(static_cast<CharT*>(pMem), ::UnmapViewOfFile)
243 Записывает в m_curChar значение m_mem.get()
```

<a id="sym-1747684"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 246 · function

```
boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator(const mmap_file_iterator & iter)
```

AST · строки 246–247

```
247 Записывает в *this значение iter
```

<a id="sym-1747685"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 249 · function

```
mmap_file_iterator & boost::spirit::fileiter_impl::mmap_file_iterator::operator =(const mmap_file_iterator & iter)
```

Границы Ctags · строки 249–256

```
251 Записывает в m_curChar значение iter.m_curChar
252 Записывает в m_mem значение iter.m_mem
253 Записывает в m_filesize значение iter.m_filesize
255 Возвращает *this
```

<a id="sym-1747686"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 260 · function

```
boost::spirit::fileiter_impl::mmap_file_iterator::operator bool() const
```

Выбирает возвращаемое выражение по условию m_mem. При истинном условии вычисляется true, при ложном — false.

Границы Ctags · строки 260–261

```
261 Возвращает m_mem ? true : false
```

<a id="sym-1747687"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 263 · function

```
bool boost::spirit::fileiter_impl::mmap_file_iterator::operator ==(const mmap_file_iterator & iter) const
```

Результат определяет оператор == для левого операнда m_curChar и правого операнда iter.m_curChar.

AST · строки 263–264

```
264 Возвращает m_curChar == iter.m_curChar
```

<a id="sym-1747688"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::get_cur_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 266 · function

```
const CharT & boost::spirit::fileiter_impl::mmap_file_iterator::get_cur_char(void) const
```

Границы Ctags · строки 266–267

```
267 Возвращает *m_curChar
```

<a id="sym-1747689"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::next_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 269 · function

```
void boost::spirit::fileiter_impl::mmap_file_iterator::next_char(void)
```

AST · строки 269–270

```
270 Операция — m_curChar++
```

<a id="sym-1747690"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::prev_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 272 · function

```
void boost::spirit::fileiter_impl::mmap_file_iterator::prev_char(void)
```

AST · строки 272–273

```
273 Операция — m_curChar--
```

<a id="sym-1747691"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 275 · function

```
void boost::spirit::fileiter_impl::mmap_file_iterator::advance(std::ptrdiff_t n)
```

AST · строки 275–276

```
276 Обновляет m_curChar операцией += с n
```

<a id="sym-1747692"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 278 · function

```
std::ptrdiff_t boost::spirit::fileiter_impl::mmap_file_iterator::distance(const mmap_file_iterator & iter) const
```

AST · строки 278–279

```
279 Возвращает m_curChar - iter.m_curChar
```

<a id="sym-1747693"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::seek_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 281 · function

```
void boost::spirit::fileiter_impl::mmap_file_iterator::seek_end(void)
```

AST · строки 281–285

```
283 Записывает в m_curChar значение m_mem.get() + (m_filesize / sizeof(CharT))
```

<a id="sym-1747694"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::mapping::mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 306 · function

```
boost::spirit::fileiter_impl::mmap_file_iterator::mapping::mapping(void * p,off_t len)
```

AST · строки 306–309

```
307 Инициализирует — : data(p) , size(len)
309 Пустое тело функции.
```

<a id="sym-1747695"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::mapping::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 311 · function

```
CharT const * boost::spirit::fileiter_impl::mmap_file_iterator::mapping::begin() const
```

AST · строки 311–314

```
313 Возвращает static_cast<CharT *>(data)
```

<a id="sym-1747696"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::mapping::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 316 · function

```
CharT const * boost::spirit::fileiter_impl::mmap_file_iterator::mapping::end() const
```

AST · строки 316–319

```
318 Возвращает static_cast<CharT *>(data) + size/sizeof(CharT)
```

<a id="sym-1747697"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::mapping::~mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 321 · function

```
boost::spirit::fileiter_impl::mmap_file_iterator::mapping::~mapping()
```

AST · строки 321–324

```
323 Вызывает munmap(static_cast<char*>(data), size)
```

<a id="sym-1747698"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 334 · function

```
boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator()
```

AST · строки 334–336

```
335 Инициализирует — : m_curChar(0)
336 Пустое тело функции.
```

<a id="sym-1747699"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 338 · function

```
boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator(std::string const & file_name)
```

AST с фрагментами · строки 338–388

```
339 Инициализирует — : m_curChar(0)
342 Объявляет — int fd = open(file_name.c_str(), #ifdef O_NOCTTY O_NOCTTY | // if stdin was closed then opening a file // would cause the file to become the controlling // terminal if the filename refers to a tty. Setting // O_NOCTTY inhibits this. #endif O_RDONLY);
351 Если (fd == -1)
352   Завершает вызов без значения
356 Объявляет — struct stat stat_buf;
357 Если ((fstat(fd, &stat_buf) != 0) || !S_ISREG(stat_buf.st_mode))
360   Вызывает close(fd)
361   Завершает вызов без значения
365 Объявляет — void *p = mmap(0, stat_buf.st_size, PROT_READ, MAP_SHARED, fd, 0);
368 Вызывает close(fd)
370 Если (p == MAP_FAILED)
371   Завершает вызов без значения
373 Объявляет — mapping *m = 0;
374 Защищённый блок — try
376   Записывает в m значение new mapping(p, stat_buf.st_size)
378   Обработчик исключения — catch(...)
380     Вызывает munmap(static_cast<char*>(p), stat_buf.st_size)
381     Выбрасывает исключение — throw;
384 Вызывает m_mem.reset(m)
387 Записывает в m_curChar значение m_mem->begin()
```

<a id="sym-1747700"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 390 · function

```
boost::spirit::fileiter_impl::mmap_file_iterator::mmap_file_iterator(const mmap_file_iterator & iter)
```

AST · строки 390–391

```
391 Записывает в *this значение iter
```

<a id="sym-1747701"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 393 · function

```
mmap_file_iterator & boost::spirit::fileiter_impl::mmap_file_iterator::operator =(const mmap_file_iterator & iter)
```

Границы Ctags · строки 393–399

```
395 Записывает в m_curChar значение iter.m_curChar
396 Записывает в m_mem значение iter.m_mem
398 Возвращает *this
```

<a id="sym-1747702"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 403 · function

```
boost::spirit::fileiter_impl::mmap_file_iterator::operator bool() const
```

Выбирает возвращаемое выражение по условию m_mem. При истинном условии вычисляется true, при ложном — false.

Границы Ctags · строки 403–404

```
404 Возвращает m_mem ? true : false
```

<a id="sym-1747703"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 406 · function

```
bool boost::spirit::fileiter_impl::mmap_file_iterator::operator ==(const mmap_file_iterator & iter) const
```

Результат определяет оператор == для левого операнда m_curChar и правого операнда iter.m_curChar.

AST · строки 406–407

```
407 Возвращает m_curChar == iter.m_curChar
```

<a id="sym-1747704"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::get_cur_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 409 · function

```
const CharT & boost::spirit::fileiter_impl::mmap_file_iterator::get_cur_char(void) const
```

Границы Ctags · строки 409–410

```
410 Возвращает *m_curChar
```

<a id="sym-1747705"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::next_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 412 · function

```
void boost::spirit::fileiter_impl::mmap_file_iterator::next_char(void)
```

AST · строки 412–413

```
413 Операция — m_curChar++
```

<a id="sym-1747706"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::prev_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 415 · function

```
void boost::spirit::fileiter_impl::mmap_file_iterator::prev_char(void)
```

AST · строки 415–416

```
416 Операция — m_curChar--
```

<a id="sym-1747707"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 418 · function

```
void boost::spirit::fileiter_impl::mmap_file_iterator::advance(signed long n)
```

AST · строки 418–419

```
419 Обновляет m_curChar операцией += с n
```

<a id="sym-1747708"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 421 · function

```
long boost::spirit::fileiter_impl::mmap_file_iterator::distance(const mmap_file_iterator & iter) const
```

AST · строки 421–422

```
422 Возвращает m_curChar - iter.m_curChar
```

<a id="sym-1747709"></a>

## boost::spirit::fileiter_impl::mmap_file_iterator::seek_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 424 · function

```
void boost::spirit::fileiter_impl::mmap_file_iterator::seek_end(void)
```

AST · строки 424–427

```
426 Записывает в m_curChar значение m_mem->end()
```

<a id="sym-1747710"></a>

## boost::spirit::file_iterator::make_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 442 · function

```
file_iterator<CharT,BaseIteratorT> boost::spirit::file_iterator::make_end(void)
```

AST · строки 442–447

```
444 Объявляет — file_iterator iter(*this);
445 Вызывает iter.base_reference().seek_end()
446 Возвращает iter
```

<a id="sym-1747711"></a>

## boost::spirit::file_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/file_iterator.ipp, строка 451 · function

```
file_iterator<CharT,BaseIteratorT> & boost::spirit::file_iterator::operator =(const base_t & iter)
```

AST · строки 451–455

```
453 Вызывает base_t::operator=(iter)
454 Возвращает *this
```

<a id="sym-1747712"></a>

## boost::spirit::position_policy::next_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/position_iterator.ipp, строка 38 · function

```
void boost::spirit::position_policy::next_line(file_position_without_column_base<String> & pos)
```

AST · строки 38–41

```
40 Операция — ++pos.line
```

<a id="sym-1747713"></a>

## boost::spirit::position_policy::set_tab_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/position_iterator.ipp, строка 43 · function

```
void boost::spirit::position_policy::set_tab_chars(unsigned int)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1747714"></a>

## boost::spirit::position_policy::next_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/position_iterator.ipp, строка 44 · function

```
void boost::spirit::position_policy::next_char(file_position_without_column_base<String> &)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1747715"></a>

## boost::spirit::position_policy::tabulation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/position_iterator.ipp, строка 45 · function

```
void boost::spirit::position_policy::tabulation(file_position_without_column_base<String> &)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1747716"></a>

## boost::spirit::position_policy::position_policy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/position_iterator.ipp, строка 63 · function

```
boost::spirit::position_policy::position_policy()
```

AST · строки 63–65

```
64 Инициализирует — : m_CharsPerTab(4)
65 Пустое тело функции.
```

<a id="sym-1747717"></a>

## boost::spirit::position_policy::next_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/position_iterator.ipp, строка 67 · function

```
void boost::spirit::position_policy::next_line(file_position_base<String> & pos)
```

AST · строки 67–71

```
69 Операция — ++pos.line
70 Записывает в pos.column значение 1
```

<a id="sym-1747718"></a>

## boost::spirit::position_policy::set_tab_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/position_iterator.ipp, строка 73 · function

```
void boost::spirit::position_policy::set_tab_chars(unsigned int chars)
```

Выполняет присваивание m_CharsPerTab из chars. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–76

```
75 Записывает в m_CharsPerTab значение chars
```

<a id="sym-1747719"></a>

## boost::spirit::position_policy::next_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/position_iterator.ipp, строка 78 · function

```
void boost::spirit::position_policy::next_char(file_position_base<String> & pos)
```

AST · строки 78–81

```
80 Операция — ++pos.column
```

<a id="sym-1747720"></a>

## boost::spirit::position_policy::tabulation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/impl/position_iterator.ipp, строка 83 · function

```
void boost::spirit::position_policy::tabulation(file_position_base<String> & pos)
```

AST · строки 83–86

```
85 Обновляет pos.column операцией += с m_CharsPerTab - (pos.column - 1) % m_CharsPerTab
```

<a id="sym-1747721"></a>

## boost::spirit::impl::mp_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 32 · prototype

```
void boost::spirit::impl::mp_swap(T & t1,T & t2)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747839)

<a id="sym-1747722"></a>

## boost::spirit::multi_pass_policies::ref_counted::ref_counted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 48 · function

```
boost::spirit::multi_pass_policies::ref_counted::ref_counted()
```

AST · строки 48–50

```
49 Инициализирует — : count(new std::size_t(1))
50 Пустое тело функции.
```

<a id="sym-1747723"></a>

## boost::spirit::multi_pass_policies::ref_counted::ref_counted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 52 · function

```
boost::spirit::multi_pass_policies::ref_counted::ref_counted(ref_counted const & x)
```

AST · строки 52–54

```
53 Инициализирует — : count(x.count)
54 Пустое тело функции.
```

<a id="sym-1747724"></a>

## boost::spirit::multi_pass_policies::ref_counted::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 58 · function

```
void boost::spirit::multi_pass_policies::ref_counted::clone()
```

AST · строки 58–61

```
60 Операция — ++*count
```

<a id="sym-1747725"></a>

## boost::spirit::multi_pass_policies::ref_counted::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 65 · function

```
bool boost::spirit::multi_pass_policies::ref_counted::release()
```

AST · строки 65–74

```
67 Если (!--*count)
69   Операция — delete count
70   Записывает в count значение 0
71   Возвращает true
73 Возвращает false
```

<a id="sym-1747726"></a>

## boost::spirit::multi_pass_policies::ref_counted::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 76 · function

```
void boost::spirit::multi_pass_policies::ref_counted::swap(ref_counted & x)
```

Передаёт управление impl::mp_swap с аргументами count, x.count. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает impl::mp_swap(count, x.count)
```

<a id="sym-1747727"></a>

## boost::spirit::multi_pass_policies::ref_counted::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 85 · function

```
bool boost::spirit::multi_pass_policies::ref_counted::unique() const
```

AST · строки 85–88

```
87 Возвращает *count == 1
```

<a id="sym-1747728"></a>

## boost::spirit::multi_pass_policies::first_owner::first_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 109 · function

```
boost::spirit::multi_pass_policies::first_owner::first_owner()
```

AST · строки 109–111

```
110 Инициализирует — : first(true)
111 Пустое тело функции.
```

<a id="sym-1747729"></a>

## boost::spirit::multi_pass_policies::first_owner::first_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 113 · function

```
boost::spirit::multi_pass_policies::first_owner::first_owner(first_owner const &)
```

AST · строки 113–115

```
114 Инициализирует — : first(false)
115 Пустое тело функции.
```

<a id="sym-1747730"></a>

## boost::spirit::multi_pass_policies::first_owner::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 117 · function

```
void boost::spirit::multi_pass_policies::first_owner::clone()
```

AST · строки 117–119

```
118 Пустое тело функции.
```

<a id="sym-1747731"></a>

## boost::spirit::multi_pass_policies::first_owner::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 122 · function

```
bool boost::spirit::multi_pass_policies::first_owner::release()
```

AST · строки 122–125

```
124 Возвращает first
```

<a id="sym-1747732"></a>

## boost::spirit::multi_pass_policies::first_owner::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 127 · function

```
void boost::spirit::multi_pass_policies::first_owner::swap(first_owner &)
```

AST · строки 127–131

```
128 Пустое тело функции.
```

<a id="sym-1747733"></a>

## boost::spirit::multi_pass_policies::first_owner::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 134 · function

```
bool boost::spirit::multi_pass_policies::first_owner::unique() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–137

```
136 Возвращает false
```

<a id="sym-1747734"></a>

## boost::spirit::multi_pass_policies::illegal_backtracking::illegal_backtracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 152 · function

```
boost::spirit::multi_pass_policies::illegal_backtracking::illegal_backtracking()
```

Границы Ctags · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1747735"></a>

## boost::spirit::multi_pass_policies::illegal_backtracking::~illegal_backtracking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 153 · function

```
boost::spirit::multi_pass_policies::illegal_backtracking::~illegal_backtracking()
```

Границы Ctags · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1747736"></a>

## boost::spirit::multi_pass_policies::illegal_backtracking::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 156 · function

```
const char * boost::spirit::multi_pass_policies::illegal_backtracking::what() const
```

Границы Ctags · строки 156–157

```
157 Возвращает "BOOST_SPIRIT_CLASSIC_NS::illegal_backtracking"
```

<a id="sym-1747737"></a>

## boost::spirit::multi_pass_policies::buf_id_check::buf_id_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 171 · function

```
boost::spirit::multi_pass_policies::buf_id_check::buf_id_check()
```

AST · строки 171–174

```
172 Инициализирует — : shared_buf_id(new unsigned long(0)) , buf_id(0)
174 Пустое тело функции.
```

<a id="sym-1747738"></a>

## boost::spirit::multi_pass_policies::buf_id_check::buf_id_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 176 · function

```
boost::spirit::multi_pass_policies::buf_id_check::buf_id_check(buf_id_check const & x)
```

AST · строки 176–179

```
177 Инициализирует — : shared_buf_id(x.shared_buf_id) , buf_id(x.buf_id)
179 Пустое тело функции.
```

<a id="sym-1747739"></a>

## boost::spirit::multi_pass_policies::buf_id_check::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 182 · function

```
void boost::spirit::multi_pass_policies::buf_id_check::destroy()
```

AST · строки 182–186

```
184 Операция — delete shared_buf_id
185 Записывает в shared_buf_id значение 0
```

<a id="sym-1747740"></a>

## boost::spirit::multi_pass_policies::buf_id_check::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 188 · function

```
void boost::spirit::multi_pass_policies::buf_id_check::swap(buf_id_check & x)
```

AST · строки 188–192

```
190 Вызывает impl::mp_swap(shared_buf_id, x.shared_buf_id)
191 Вызывает impl::mp_swap(buf_id, x.buf_id)
```

<a id="sym-1747741"></a>

## boost::spirit::multi_pass_policies::buf_id_check::check_if_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 195 · function

```
void boost::spirit::multi_pass_policies::buf_id_check::check_if_valid() const
```

AST · строки 195–201

```
197 Если (buf_id != *shared_buf_id)
199   Вызывает boost::throw_exception(illegal_backtracking())
```

<a id="sym-1747742"></a>

## boost::spirit::multi_pass_policies::buf_id_check::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 204 · function

```
void boost::spirit::multi_pass_policies::buf_id_check::clear_queue()
```

AST · строки 204–208

```
206 Операция — ++*shared_buf_id
207 Операция — ++buf_id
```

<a id="sym-1747743"></a>

## boost::spirit::multi_pass_policies::no_check::no_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 223 · function

```
boost::spirit::multi_pass_policies::no_check::no_check()
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1747744"></a>

## boost::spirit::multi_pass_policies::no_check::no_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 224 · function

```
boost::spirit::multi_pass_policies::no_check::no_check(no_check const &)
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-1747745"></a>

## boost::spirit::multi_pass_policies::no_check::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 225 · function

```
void boost::spirit::multi_pass_policies::no_check::destroy()
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-1747746"></a>

## boost::spirit::multi_pass_policies::no_check::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 226 · function

```
void boost::spirit::multi_pass_policies::no_check::swap(no_check &)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1747747"></a>

## boost::spirit::multi_pass_policies::no_check::check_if_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 227 · function

```
void boost::spirit::multi_pass_policies::no_check::check_if_valid() const
```

AST · строки 227–227

```
227 Пустое тело функции.
```

<a id="sym-1747748"></a>

## boost::spirit::multi_pass_policies::no_check::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 228 · function

```
void boost::spirit::multi_pass_policies::no_check::clear_queue()
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-1747749"></a>

## boost::spirit::multi_pass_policies::std_deque::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 254 · function

```
boost::spirit::multi_pass_policies::std_deque::inner::inner()
```

AST · строки 254–257

```
255 Инициализирует — : queuedElements(new queue_type) , queuePosition(0)
257 Пустое тело функции.
```

<a id="sym-1747750"></a>

## boost::spirit::multi_pass_policies::std_deque::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 259 · function

```
boost::spirit::multi_pass_policies::std_deque::inner::inner(inner const & x)
```

AST · строки 259–262

```
260 Инициализирует — : queuedElements(x.queuedElements) , queuePosition(x.queuePosition)
262 Пустое тело функции.
```

<a id="sym-1747751"></a>

## boost::spirit::multi_pass_policies::std_deque::inner::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 265 · function

```
void boost::spirit::multi_pass_policies::std_deque::inner::destroy()
```

AST · строки 265–270

```
267 Вызывает BOOST_SPIRIT_ASSERT(NULL != queuedElements)
268 Операция — delete queuedElements
269 Записывает в queuedElements значение 0
```

<a id="sym-1747752"></a>

## boost::spirit::multi_pass_policies::std_deque::inner::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 272 · function

```
void boost::spirit::multi_pass_policies::std_deque::inner::swap(inner & x)
```

AST · строки 272–276

```
274 Вызывает impl::mp_swap(queuedElements, x.queuedElements)
275 Вызывает impl::mp_swap(queuePosition, x.queuePosition)
```

<a id="sym-1747753"></a>

## boost::spirit::multi_pass_policies::std_deque::inner::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 282 · function

```
MultiPassT::reference boost::spirit::multi_pass_policies::std_deque::inner::dereference(MultiPassT const & mp)
```

AST · строки 282–302

```
284 Если (mp.queuePosition == mp.queuedElements->size())
287   Если (mp.unique())
290     Если (mp.queuedElements->size() > 0)
292       Вызывает mp.queuedElements->clear()
293       Записывает в mp.queuePosition значение 0
296   Возвращает mp.get_input()
298 Иначе
300   Возвращает (*mp.queuedElements)[mp.queuePosition]
```

<a id="sym-1747754"></a>

## boost::spirit::multi_pass_policies::std_deque::inner::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 308 · function

```
void boost::spirit::multi_pass_policies::std_deque::inner::increment(MultiPassT & mp)
```

AST · строки 308–334

```
310 Если (mp.queuePosition == mp.queuedElements->size())
313   Если (mp.unique())
316     Если (mp.queuedElements->size() > 0)
318       Вызывает mp.queuedElements->clear()
319       Записывает в mp.queuePosition значение 0
322   Иначе
324     Вызывает mp.queuedElements->push_back(mp.get_input())
325     Операция — ++mp.queuePosition
327   Вызывает mp.advance_input()
329 Иначе
331   Операция — ++mp.queuePosition
```

<a id="sym-1747755"></a>

## boost::spirit::multi_pass_policies::std_deque::inner::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 337 · function

```
void boost::spirit::multi_pass_policies::std_deque::inner::clear_queue()
```

AST · строки 337–341

```
339 Вызывает queuedElements->clear()
340 Записывает в queuePosition значение 0
```

<a id="sym-1747756"></a>

## boost::spirit::multi_pass_policies::std_deque::inner::is_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 345 · function

```
bool boost::spirit::multi_pass_policies::std_deque::inner::is_eof(MultiPassT const & mp)
```

AST · строки 345–349

```
347 Возвращает mp.queuePosition == mp.queuedElements->size() && mp.input_at_eof()
```

<a id="sym-1747757"></a>

## boost::spirit::multi_pass_policies::std_deque::inner::equal_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 352 · function

```
bool boost::spirit::multi_pass_policies::std_deque::inner::equal_to(inner const & x) const
```

Результат определяет оператор == для левого операнда queuePosition и правого операнда x.queuePosition.

AST · строки 352–355

```
354 Возвращает queuePosition == x.queuePosition
```

<a id="sym-1747758"></a>

## boost::spirit::multi_pass_policies::std_deque::inner::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 358 · function

```
bool boost::spirit::multi_pass_policies::std_deque::inner::less_than(inner const & x) const
```

Результат определяет оператор < для левого операнда queuePosition и правого операнда x.queuePosition.

AST · строки 358–361

```
360 Возвращает queuePosition < x.queuePosition
```

<a id="sym-1747759"></a>

## boost::spirit::multi_pass_policies::fixed_size_queue::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 393 · function

```
boost::spirit::multi_pass_policies::fixed_size_queue::inner::inner()
```

AST · строки 393–396

```
394 Инициализирует — : queuedElements(new queue_type) , queuePosition(queuedElements->begin())
396 Пустое тело функции.
```

<a id="sym-1747760"></a>

## boost::spirit::multi_pass_policies::fixed_size_queue::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 398 · function

```
boost::spirit::multi_pass_policies::fixed_size_queue::inner::inner(inner const & x)
```

AST · строки 398–401

```
399 Инициализирует — : queuedElements(x.queuedElements) , queuePosition(x.queuePosition)
401 Пустое тело функции.
```

<a id="sym-1747761"></a>

## boost::spirit::multi_pass_policies::fixed_size_queue::inner::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 404 · function

```
void boost::spirit::multi_pass_policies::fixed_size_queue::inner::destroy()
```

AST · строки 404–409

```
406 Вызывает BOOST_SPIRIT_ASSERT(NULL != queuedElements)
407 Операция — delete queuedElements
408 Записывает в queuedElements значение 0
```

<a id="sym-1747762"></a>

## boost::spirit::multi_pass_policies::fixed_size_queue::inner::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 411 · function

```
void boost::spirit::multi_pass_policies::fixed_size_queue::inner::swap(inner & x)
```

AST · строки 411–415

```
413 Вызывает impl::mp_swap(queuedElements, x.queuedElements)
414 Вызывает impl::mp_swap(queuePosition, x.queuePosition)
```

<a id="sym-1747763"></a>

## boost::spirit::multi_pass_policies::fixed_size_queue::inner::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 421 · function

```
MultiPassT::reference boost::spirit::multi_pass_policies::fixed_size_queue::inner::dereference(MultiPassT const & mp)
```

AST · строки 421–431

```
423 Если (mp.queuePosition == mp.queuedElements->end())
425   Возвращает mp.get_input()
427 Иначе
429   Возвращает *mp.queuePosition
```

<a id="sym-1747764"></a>

## boost::spirit::multi_pass_policies::fixed_size_queue::inner::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 437 · function

```
void boost::spirit::multi_pass_policies::fixed_size_queue::inner::increment(MultiPassT & mp)
```

AST · строки 437–449

```
439 Если (mp.queuePosition == mp.queuedElements->end())
442   Если (mp.queuedElements->size() >= N)
443     Вызывает mp.queuedElements->pop_front()
445   Вызывает mp.queuedElements->push_back(mp.get_input())
446   Вызывает mp.advance_input()
448 Операция — ++mp.queuePosition
```

<a id="sym-1747765"></a>

## boost::spirit::multi_pass_policies::fixed_size_queue::inner::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 452 · function

```
void boost::spirit::multi_pass_policies::fixed_size_queue::inner::clear_queue()
```

AST · строки 452–453

```
453 Пустое тело функции.
```

<a id="sym-1747766"></a>

## boost::spirit::multi_pass_policies::fixed_size_queue::inner::is_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 457 · function

```
bool boost::spirit::multi_pass_policies::fixed_size_queue::inner::is_eof(MultiPassT const & mp)
```

AST · строки 457–461

```
459 Возвращает mp.queuePosition == mp.queuedElements->end() && mp.input_at_eof()
```

<a id="sym-1747767"></a>

## boost::spirit::multi_pass_policies::fixed_size_queue::inner::equal_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 464 · function

```
bool boost::spirit::multi_pass_policies::fixed_size_queue::inner::equal_to(inner const & x) const
```

Результат определяет оператор == для левого операнда queuePosition и правого операнда x.queuePosition.

AST · строки 464–467

```
466 Возвращает queuePosition == x.queuePosition
```

<a id="sym-1747768"></a>

## boost::spirit::multi_pass_policies::fixed_size_queue::inner::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 470 · function

```
bool boost::spirit::multi_pass_policies::fixed_size_queue::inner::less_than(inner const & x) const
```

Результат определяет оператор < для левого операнда queuePosition и правого операнда x.queuePosition.

AST · строки 470–473

```
472 Возвращает queuePosition < x.queuePosition
```

<a id="sym-1747769"></a>

## boost::spirit::multi_pass_policies::input_iterator::inner::Data::Data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 501 · function

```
boost::spirit::multi_pass_policies::input_iterator::inner::Data::Data(InputT const & input_)
```

AST · строки 501–503

```
502 Инициализирует — : input(input_), was_initialized(false)
503 Пустое тело функции.
```

<a id="sym-1747770"></a>

## boost::spirit::multi_pass_policies::input_iterator::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 528 · function

```
boost::spirit::multi_pass_policies::input_iterator::inner::inner()
```

AST · строки 528–530

```
529 Инициализирует — : data(0)
530 Пустое тело функции.
```

<a id="sym-1747771"></a>

## boost::spirit::multi_pass_policies::input_iterator::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 532 · function

```
boost::spirit::multi_pass_policies::input_iterator::inner::inner(InputT x)
```

AST · строки 532–534

```
533 Инициализирует — : data(new Data(x))
534 Пустое тело функции.
```

<a id="sym-1747772"></a>

## boost::spirit::multi_pass_policies::input_iterator::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 536 · function

```
boost::spirit::multi_pass_policies::input_iterator::inner::inner(inner const & x)
```

AST · строки 536–538

```
537 Инициализирует — : data(x.data)
538 Пустое тело функции.
```

<a id="sym-1747773"></a>

## boost::spirit::multi_pass_policies::input_iterator::inner::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 540 · function

```
void boost::spirit::multi_pass_policies::input_iterator::inner::destroy()
```

AST · строки 540–544

```
542 Операция — delete data
543 Записывает в data значение 0
```

<a id="sym-1747774"></a>

## boost::spirit::multi_pass_policies::input_iterator::inner::same_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 546 · function

```
bool boost::spirit::multi_pass_policies::input_iterator::inner::same_input(inner const & x) const
```

Результат определяет оператор == для левого операнда data и правого операнда x.data.

AST · строки 546–549

```
548 Возвращает data == x.data
```

<a id="sym-1747775"></a>

## boost::spirit::multi_pass_policies::input_iterator::inner::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 554 · function

```
void boost::spirit::multi_pass_policies::input_iterator::inner::swap(inner & x)
```

Передаёт управление impl::mp_swap с аргументами data, x.data. Сам вызов записан как отдельная инструкция.

AST · строки 554–557

```
556 Вызывает impl::mp_swap(data, x.data)
```

<a id="sym-1747776"></a>

## boost::spirit::multi_pass_policies::input_iterator::inner::ensure_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 559 · function

```
void boost::spirit::multi_pass_policies::input_iterator::inner::ensure_initialized() const
```

AST · строки 559–565

```
561 Если (data && !data->was_initialized)
562   Записывает в data->curtok значение *data->input
563   Записывает в data->was_initialized значение true
```

<a id="sym-1747777"></a>

## boost::spirit::multi_pass_policies::input_iterator::inner::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 568 · function

```
reference boost::spirit::multi_pass_policies::input_iterator::inner::get_input() const
```

AST · строки 568–573

```
570 Вызывает BOOST_SPIRIT_ASSERT(NULL != data)
571 Вызывает ensure_initialized()
572 Возвращает data->curtok
```

<a id="sym-1747778"></a>

## boost::spirit::multi_pass_policies::input_iterator::inner::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 575 · function

```
void boost::spirit::multi_pass_policies::input_iterator::inner::advance_input()
```

AST · строки 575–580

```
577 Вызывает BOOST_SPIRIT_ASSERT(NULL != data)
578 Записывает в data->was_initialized значение false
579 Операция — ++data->input
```

<a id="sym-1747779"></a>

## boost::spirit::multi_pass_policies::input_iterator::inner::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 582 · function

```
bool boost::spirit::multi_pass_policies::input_iterator::inner::input_at_eof() const
```

AST · строки 582–585

```
584 Возвращает !data || data->input == InputT()
```

<a id="sym-1747780"></a>

## boost::spirit::multi_pass_policies::lex_input::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 612 · function

```
boost::spirit::multi_pass_policies::lex_input::inner::inner()
```

AST · строки 612–614

```
613 Инициализирует — : curtok(new int(0))
614 Пустое тело функции.
```

<a id="sym-1747781"></a>

## boost::spirit::multi_pass_policies::lex_input::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 616 · function

```
boost::spirit::multi_pass_policies::lex_input::inner::inner(InputT x)
```

AST · строки 616–618

```
617 Инициализирует — : curtok(new int(x))
618 Пустое тело функции.
```

<a id="sym-1747782"></a>

## boost::spirit::multi_pass_policies::lex_input::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 620 · function

```
boost::spirit::multi_pass_policies::lex_input::inner::inner(inner const & x)
```

AST · строки 620–622

```
621 Инициализирует — : curtok(x.curtok)
622 Пустое тело функции.
```

<a id="sym-1747783"></a>

## boost::spirit::multi_pass_policies::lex_input::inner::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 624 · function

```
void boost::spirit::multi_pass_policies::lex_input::inner::destroy()
```

AST · строки 624–628

```
626 Операция — delete curtok
627 Записывает в curtok значение 0
```

<a id="sym-1747784"></a>

## boost::spirit::multi_pass_policies::lex_input::inner::same_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 630 · function

```
bool boost::spirit::multi_pass_policies::lex_input::inner::same_input(inner const & x) const
```

Результат определяет оператор == для левого операнда curtok и правого операнда x.curtok.

AST · строки 630–633

```
632 Возвращает curtok == x.curtok
```

<a id="sym-1747785"></a>

## boost::spirit::multi_pass_policies::lex_input::inner::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 635 · function

```
void boost::spirit::multi_pass_policies::lex_input::inner::swap(inner & x)
```

Передаёт управление impl::mp_swap с аргументами curtok, x.curtok. Сам вызов записан как отдельная инструкция.

AST · строки 635–638

```
637 Вызывает impl::mp_swap(curtok, x.curtok)
```

<a id="sym-1747786"></a>

## boost::spirit::multi_pass_policies::lex_input::inner::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 641 · function

```
reference boost::spirit::multi_pass_policies::lex_input::inner::get_input() const
```

AST · строки 641–644

```
643 Возвращает *curtok
```

<a id="sym-1747787"></a>

## boost::spirit::multi_pass_policies::lex_input::inner::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 646 · function

```
void boost::spirit::multi_pass_policies::lex_input::inner::advance_input()
```

AST · строки 646–650

```
648 Объявляет — extern int yylex();
649 Записывает в *curtok значение yylex()
```

<a id="sym-1747788"></a>

## boost::spirit::multi_pass_policies::lex_input::inner::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 652 · function

```
bool boost::spirit::multi_pass_policies::lex_input::inner::input_at_eof() const
```

AST · строки 652–655

```
654 Возвращает *curtok == 0
```

<a id="sym-1747789"></a>

## boost::spirit::multi_pass_policies::functor_input::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 687 · function

```
boost::spirit::multi_pass_policies::functor_input::inner::inner()
```

AST · строки 687–690

```
688 Инициализирует — : ftor(0) , curtok(0)
690 Пустое тело функции.
```

<a id="sym-1747790"></a>

## boost::spirit::multi_pass_policies::functor_input::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 692 · function

```
boost::spirit::multi_pass_policies::functor_input::inner::inner(FunctorT const & x)
```

AST · строки 692–695

```
693 Инициализирует — : ftor(new FunctorT(x)) , curtok(new result_type((*ftor)()))
695 Пустое тело функции.
```

<a id="sym-1747791"></a>

## boost::spirit::multi_pass_policies::functor_input::inner::inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 697 · function

```
boost::spirit::multi_pass_policies::functor_input::inner::inner(inner const & x)
```

AST · строки 697–700

```
698 Инициализирует — : ftor(x.ftor) , curtok(x.curtok)
700 Пустое тело функции.
```

<a id="sym-1747792"></a>

## boost::spirit::multi_pass_policies::functor_input::inner::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 702 · function

```
void boost::spirit::multi_pass_policies::functor_input::inner::destroy()
```

AST · строки 702–708

```
704 Операция — delete ftor
705 Записывает в ftor значение 0
706 Операция — delete curtok
707 Записывает в curtok значение 0
```

<a id="sym-1747793"></a>

## boost::spirit::multi_pass_policies::functor_input::inner::same_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 710 · function

```
bool boost::spirit::multi_pass_policies::functor_input::inner::same_input(inner const & x) const
```

Результат определяет оператор == для левого операнда ftor и правого операнда x.ftor.

AST · строки 710–713

```
712 Возвращает ftor == x.ftor
```

<a id="sym-1747794"></a>

## boost::spirit::multi_pass_policies::functor_input::inner::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 715 · function

```
void boost::spirit::multi_pass_policies::functor_input::inner::swap(inner & x)
```

AST · строки 715–719

```
717 Вызывает impl::mp_swap(curtok, x.curtok)
718 Вызывает impl::mp_swap(ftor, x.ftor)
```

<a id="sym-1747795"></a>

## boost::spirit::multi_pass_policies::functor_input::inner::get_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 722 · function

```
reference boost::spirit::multi_pass_policies::functor_input::inner::get_input() const
```

AST · строки 722–725

```
724 Возвращает *curtok
```

<a id="sym-1747796"></a>

## boost::spirit::multi_pass_policies::functor_input::inner::advance_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 727 · function

```
void boost::spirit::multi_pass_policies::functor_input::inner::advance_input()
```

AST · строки 727–732

```
729 Если (curtok)
730   Записывает в *curtok значение (*ftor)()
```

<a id="sym-1747797"></a>

## boost::spirit::multi_pass_policies::functor_input::inner::input_at_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 734 · function

```
bool boost::spirit::multi_pass_policies::functor_input::inner::input_at_eof() const
```

AST · строки 734–737

```
736 Возвращает !curtok || *curtok == ftor->eof
```

<a id="sym-1747798"></a>

## boost::spirit::multi_pass_policies::functor_input::inner::get_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 739 · function

```
FunctorT & boost::spirit::multi_pass_policies::functor_input::inner::get_functor() const
```

Границы Ctags · строки 739–742

```
741 Возвращает *ftor
```

<a id="sym-1747799"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 815 · prototype

```
boost::spirit::multi_pass::multi_pass()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747814) · [вариант 2](symbols-1753.md#sym-1752362)

<a id="sym-1747800"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 816 · prototype

```
boost::spirit::multi_pass::multi_pass(InputT input)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747815)

<a id="sym-1747801"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 819 · prototype

```
boost::spirit::multi_pass::multi_pass(int)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747816) · [вариант 2](symbols-1753.md#sym-1752366)

<a id="sym-1747802"></a>

## boost::spirit::multi_pass::~multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 822 · prototype

```
boost::spirit::multi_pass::~multi_pass()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747817) · [вариант 2](symbols-1753.md#sym-1752367)

<a id="sym-1747803"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 824 · prototype

```
boost::spirit::multi_pass::multi_pass(multi_pass const &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747818) · [вариант 2](symbols-1753.md#sym-1752365)

<a id="sym-1747804"></a>

## boost::spirit::multi_pass::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 825 · prototype

```
multi_pass & boost::spirit::multi_pass::operator =(multi_pass const &)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752368)

<a id="sym-1747805"></a>

## boost::spirit::multi_pass::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 827 · prototype

```
void boost::spirit::multi_pass::swap(multi_pass & x)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747820) · [вариант 2](symbols-1753.md#sym-1752369)

<a id="sym-1747806"></a>

## boost::spirit::multi_pass::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 829 · prototype

```
reference boost::spirit::multi_pass::operator *() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752370)

<a id="sym-1747807"></a>

## boost::spirit::multi_pass::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 830 · prototype

```
pointer boost::spirit::multi_pass::operator ->() const
```

[Разбор связанной реализации](symbols-1753.md#sym-1752371)

<a id="sym-1747808"></a>

## boost::spirit::multi_pass::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 831 · prototype

```
multi_pass & boost::spirit::multi_pass::operator ++()
```

[Разбор связанной реализации](symbols-1753.md#sym-1752372)

<a id="sym-1747809"></a>

## boost::spirit::multi_pass::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 832 · prototype

```
multi_pass boost::spirit::multi_pass::operator ++(int)
```

[Разбор связанной реализации](symbols-1753.md#sym-1752373)

<a id="sym-1747810"></a>

## boost::spirit::multi_pass::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 834 · prototype

```
void boost::spirit::multi_pass::clear_queue()
```

[Разбор связанной реализации](symbols-1748.md#sym-1747825)

<a id="sym-1747811"></a>

## boost::spirit::multi_pass::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 836 · prototype

```
bool boost::spirit::multi_pass::operator ==(const multi_pass & y) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1747812"></a>

## boost::spirit::multi_pass::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 837 · prototype

```
bool boost::spirit::multi_pass::operator <(const multi_pass & y) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1747813"></a>

## boost::spirit::multi_pass::is_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 840 · prototype

```
bool boost::spirit::multi_pass::is_eof() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1748.md#sym-1747826) · [вариант 2](symbols-1753.md#sym-1752384)

<a id="sym-1747814"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 853 · function

```
boost::spirit::multi_pass::multi_pass()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SPIRIT_ITERATOR_MULTI_PASS_HPP
```

AST · строки 853–859

```
854 Инициализирует — : OP() , CHP() , SP() , IP()
858 Пустое тело функции.
```

<a id="sym-1747815"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 871 · function

```
boost::spirit::multi_pass::multi_pass(InputT input)
```

AST · строки 871–877

```
872 Инициализирует — : OP() , CHP() , SP() , IP(input)
876 Пустое тело функции.
```

<a id="sym-1747816"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 896 · function

```
boost::spirit::multi_pass::multi_pass(int)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SPIRIT_ITERATOR_MULTI_PASS_HPP
#if BOOST_WORKAROUND(__GLIBCPP__, == 20020514)
```

AST · строки 896–902

```
897 Инициализирует — : OP() , CHP() , SP() , IP()
901 Пустое тело функции.
```

<a id="sym-1747817"></a>

## boost::spirit::multi_pass::~multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 915 · function

```
boost::spirit::multi_pass::~multi_pass()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SPIRIT_ITERATOR_MULTI_PASS_HPP
```

AST · строки 915–923

```
917 Если (OP::release())
919   Вызывает CHP::destroy()
920   Вызывает SP::destroy()
921   Вызывает IP::destroy()
```

<a id="sym-1747818"></a>

## boost::spirit::multi_pass::multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 935 · function

```
boost::spirit::multi_pass::multi_pass(multi_pass const & x)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SPIRIT_ITERATOR_MULTI_PASS_HPP
```

AST · строки 935–943

```
937 Инициализирует — : OP(x) , CHP(x) , SP(x) , IP(x)
942 Вызывает OP::clone()
```

<a id="sym-1747819"></a>

## boost::spirit::multi_pass::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 956 · function

```
multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & boost::spirit::multi_pass::operator =(multi_pass const & x)
```

AST · строки 956–962

```
959 Объявляет — multi_pass temp(x);
960 Вызывает temp.swap(*this)
961 Возвращает *this
```

<a id="sym-1747820"></a>

## boost::spirit::multi_pass::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 974 · function

```
void boost::spirit::multi_pass::swap(multi_pass & x)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SPIRIT_ITERATOR_MULTI_PASS_HPP
```

AST · строки 974–980

```
976 Вызывает OP::swap(x)
977 Вызывает CHP::swap(x)
978 Вызывает SP::swap(x)
979 Вызывает IP::swap(x)
```

<a id="sym-1747821"></a>

## boost::spirit::multi_pass::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 994 · function

```
multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy>::reference boost::spirit::multi_pass::operator *() const
```

AST · строки 994–998

```
996 Вызывает CHP::check_if_valid()
997 Возвращает SP::dereference(*this)
```

<a id="sym-1747822"></a>

## boost::spirit::multi_pass::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1012 · function

```
multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy>::pointer boost::spirit::multi_pass::operator ->() const
```

AST с фрагментами · строки 1012–1015

```
1014 Возвращает &(operator*())
```

<a id="sym-1747823"></a>

## boost::spirit::multi_pass::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1028 · function

```
multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & boost::spirit::multi_pass::operator ++()
```

AST · строки 1028–1033

```
1030 Вызывает CHP::check_if_valid()
1031 Вызывает SP::increment(*this)
1032 Возвращает *this
```

<a id="sym-1747824"></a>

## boost::spirit::multi_pass::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1046 · function

```
multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> boost::spirit::multi_pass::operator ++(int)
```

AST · строки 1046–1060

```
1048 Объявляет — multi_pass < InputT, InputPolicy, OwnershipPolicy, CheckingPolicy, StoragePolicy > tmp(*this);
1057 Операция — ++*this
1059 Возвращает tmp
```

<a id="sym-1747825"></a>

## boost::spirit::multi_pass::clear_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1072 · function

```
void boost::spirit::multi_pass::clear_queue()
```

AST · строки 1072–1076

```
1074 Вызывает SP::clear_queue()
1075 Вызывает CHP::clear_queue()
```

<a id="sym-1747826"></a>

## boost::spirit::multi_pass::is_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1088 · function

```
bool boost::spirit::multi_pass::is_eof() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SPIRIT_ITERATOR_MULTI_PASS_HPP
```

Возвращает результат SP::is_eof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1091

```
1090 Возвращает SP::is_eof(*this)
```

<a id="sym-1747827"></a>

## boost::spirit::multi_pass::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1104 · function

```
bool boost::spirit::multi_pass::operator ==(const multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & y) const
```

AST · строки 1104–1126

```
1107 Объявляет — bool is_eof_ = SP::is_eof(*this);
1108 Объявляет — bool y_is_eof_ = SP::is_eof(y);
1110 Если (is_eof_ && y_is_eof_)
1112   Возвращает true
1114 Иначе
1114   Если (is_eof_ ^ y_is_eof_)
1116     Возвращает false
1118   Иначе
1118     Если (!IP::same_input(y))
1120       Возвращает false
1122     Иначе
1124       Возвращает SP::equal_to(y)
```

<a id="sym-1747828"></a>

## boost::spirit::multi_pass::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1138 · function

```
bool boost::spirit::multi_pass::operator <(const multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & y) const
```

Возвращает результат SP::less_than с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1138–1142

```
1141 Возвращает SP::less_than(y)
```

<a id="sym-1747829"></a>

## boost::spirit::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1153 · function

```
bool boost::spirit::operator !=(const multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & x,const multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & y)
```

AST · строки 1153–1160

```
1159 Возвращает !(x == y)
```

<a id="sym-1747830"></a>

## boost::spirit::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1171 · function

```
bool boost::spirit::operator >(const multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & x,const multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1171–1178

```
1177 Возвращает y < x
```

<a id="sym-1747831"></a>

## boost::spirit::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1189 · function

```
bool boost::spirit::operator >=(const multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & x,const multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & y)
```

AST · строки 1189–1196

```
1195 Возвращает !(x < y)
```

<a id="sym-1747832"></a>

## boost::spirit::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1207 · function

```
bool boost::spirit::operator <=(const multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & x,const multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & y)
```

AST · строки 1207–1214

```
1213 Возвращает !(y < x)
```

<a id="sym-1747833"></a>

## boost::spirit::make_multi_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1221 · function

```
multi_pass<InputT,multi_pass_policies::input_iterator,multi_pass_policies::ref_counted,multi_pass_policies::buf_id_check,multi_pass_policies::std_deque> boost::spirit::make_multi_pass(InputT i)
```

AST · строки 1221–1226

```
1223 Возвращает multi_pass<InputT, multi_pass_policies::input_iterator, multi_pass_policies::ref_counted, multi_pass_policies::buf_id_check, multi_pass_policies::std_deque>(i)
```

<a id="sym-1747834"></a>

## boost::spirit::look_ahead::look_ahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1247 · function

```
boost::spirit::look_ahead::look_ahead()
```

AST · строки 1247–1248

```
1248 Инициализирует — : base_t()
1248 Пустое тело функции.
```

<a id="sym-1747835"></a>

## boost::spirit::look_ahead::look_ahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1250 · function

```
boost::spirit::look_ahead::look_ahead(InputT x)
```

AST · строки 1250–1251

```
1251 Инициализирует — : base_t(x)
1251 Пустое тело функции.
```

<a id="sym-1747836"></a>

## boost::spirit::look_ahead::look_ahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1253 · function

```
boost::spirit::look_ahead::look_ahead(look_ahead const & x)
```

AST · строки 1253–1254

```
1254 Инициализирует — : base_t(x)
1254 Пустое тело функции.
```

<a id="sym-1747837"></a>

## boost::spirit::look_ahead::look_ahead

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1257 · function

```
boost::spirit::look_ahead::look_ahead(int)
```

AST · строки 1257–1258

```
1258 Инициализирует — : base_t()
1258 Пустое тело функции.
```

<a id="sym-1747838"></a>

## boost::spirit::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1272 · function

```
void boost::spirit::swap(multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & x,multi_pass<InputT,InputPolicy,OwnershipPolicy,CheckingPolicy,StoragePolicy> & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 1272–1281

```
1280 Вызывает x.swap(y)
```

<a id="sym-1747839"></a>

## boost::spirit::impl::mp_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/multi_pass.hpp, строка 1286 · function

```
void boost::spirit::impl::mp_swap(T & t1,T & t2)
```

AST · строки 1286–1291

```
1288 Объявляет — using std::swap;
1289 Объявляет — using BOOST_SPIRIT_CLASSIC_NS::swap;
1290 Вызывает swap(t1, t2)
```

<a id="sym-1747840"></a>

## boost::spirit::file_position_without_column_base::file_position_without_column_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 36 · function

```
boost::spirit::file_position_without_column_base::file_position_without_column_base(String const & file_=String (),int line_=1)
```

AST · строки 36–40

```
37 Инициализирует — : file (file_), line (line_)
40 Пустое тело функции.
```

<a id="sym-1747841"></a>

## boost::spirit::file_position_without_column_base::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 42 · function

```
bool boost::spirit::file_position_without_column_base::operator ==(const file_position_without_column_base & fp) const
```

AST · строки 42–43

```
43 Возвращает line == fp.line && file == fp.file
```

<a id="sym-1747842"></a>

## boost::spirit::file_position_base::file_position_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 58 · function

```
boost::spirit::file_position_base::file_position_base(String const & file_=String (),int line_=1,int column_=1)
```

AST · строки 58–62

```
59 Инициализирует — : file_position_without_column_base<String> (file_, line_), column (column_)
62 Пустое тело функции.
```

<a id="sym-1747843"></a>

## boost::spirit::file_position_base::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 64 · function

```
bool boost::spirit::file_position_base::operator ==(const file_position_base & fp) const
```

AST · строки 64–65

```
65 Возвращает column == fp.column && this->line == fp.line && this->file == fp.file
```

<a id="sym-1747844"></a>

## boost::spirit::position_iterator2::position_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 343 · function

```
boost::spirit::position_iterator2::position_iterator2()
```

AST · строки 343–344

```
344 Пустое тело функции.
```

<a id="sym-1747845"></a>

## boost::spirit::position_iterator2::position_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 346 · function

```
boost::spirit::position_iterator2::position_iterator2(const ForwardIteratorT & begin,const ForwardIteratorT & end)
```

AST · строки 346–351

```
348 Инициализирует — : base_t(begin, end), _startline(begin)
351 Пустое тело функции.
```

<a id="sym-1747846"></a>

## boost::spirit::position_iterator2::position_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 354 · function

```
boost::spirit::position_iterator2::position_iterator2(const ForwardIteratorT & begin,const ForwardIteratorT & end,FileNameT file)
```

AST · строки 354–360

```
357 Инициализирует — : base_t(begin, end, file), _startline(begin)
360 Пустое тело функции.
```

<a id="sym-1747847"></a>

## boost::spirit::position_iterator2::position_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 363 · function

```
boost::spirit::position_iterator2::position_iterator2(const ForwardIteratorT & begin,const ForwardIteratorT & end,FileNameT file,LineT line)
```

AST · строки 363–369

```
366 Инициализирует — : base_t(begin, end, file, line), _startline(begin)
369 Пустое тело функции.
```

<a id="sym-1747848"></a>

## boost::spirit::position_iterator2::position_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 372 · function

```
boost::spirit::position_iterator2::position_iterator2(const ForwardIteratorT & begin,const ForwardIteratorT & end,FileNameT file,LineT line,ColumnT column)
```

AST · строки 372–378

```
375 Инициализирует — : base_t(begin, end, file, line, column), _startline(begin)
378 Пустое тело функции.
```

<a id="sym-1747849"></a>

## boost::spirit::position_iterator2::position_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 380 · function

```
boost::spirit::position_iterator2::position_iterator2(const ForwardIteratorT & begin,const ForwardIteratorT & end,const PositionT & pos)
```

AST · строки 380–386

```
383 Инициализирует — : base_t(begin, end, pos), _startline(begin)
386 Пустое тело функции.
```

<a id="sym-1747850"></a>

## boost::spirit::position_iterator2::position_iterator2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 388 · function

```
boost::spirit::position_iterator2::position_iterator2(const position_iterator2 & iter)
```

AST · строки 388–390

```
389 Инициализирует — : base_t(iter), _startline(iter._startline)
390 Пустое тело функции.
```

<a id="sym-1747851"></a>

## boost::spirit::position_iterator2::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 392 · function

```
position_iterator2 & boost::spirit::position_iterator2::operator =(const position_iterator2 & iter)
```

Границы Ctags · строки 392–397

```
394 Вызывает base_t::operator=(iter)
395 Записывает в _startline значение iter._startline
396 Возвращает *this
```

<a id="sym-1747852"></a>

## boost::spirit::position_iterator2::get_currentline_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 399 · function

```
ForwardIteratorT boost::spirit::position_iterator2::get_currentline_begin() const
```

AST · строки 399–400

```
400 Возвращает _startline
```

<a id="sym-1747853"></a>

## boost::spirit::position_iterator2::get_currentline_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 402 · function

```
ForwardIteratorT boost::spirit::position_iterator2::get_currentline_end() const
```

Возвращает результат get_endline без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–403

```
403 Возвращает get_endline()
```

<a id="sym-1747854"></a>

## boost::spirit::position_iterator2::get_currentline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 405 · function

```
std::basic_string<value_type> boost::spirit::position_iterator2::get_currentline() const
```

AST · строки 405–409

```
407 Возвращает std::basic_string<value_type> (get_currentline_begin(), get_currentline_end())
```

<a id="sym-1747855"></a>

## boost::spirit::position_iterator2::get_endline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 417 · function

```
ForwardIteratorT boost::spirit::position_iterator2::get_endline() const
```

AST · строки 417–425

```
419 Объявляет — ForwardIteratorT endline = _startline;
420 Цикл с условием — while (endline != this->_end && *endline != '\r' && *endline != '\n')
422   Операция — ++endline
424 Возвращает endline
```

<a id="sym-1747856"></a>

## boost::spirit::position_iterator2::newline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/iterator/position_iterator.hpp, строка 427 · function

```
void boost::spirit::position_iterator2::newline()
```

AST · строки 427–428

```
428 Записывает в _startline значение this->base()
```

<a id="sym-1747857"></a>

## boost::spirit::impl::default_as_parser::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/as_parser.hpp, строка 33 · function

```
type const & boost::spirit::impl::default_as_parser::convert(type const & p)
```

Границы Ctags · строки 33–36

```
35 Возвращает p
```

<a id="sym-1747858"></a>

## boost::spirit::impl::char_as_parser::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/as_parser.hpp, строка 42 · function

```
type boost::spirit::impl::char_as_parser::convert(char ch)
```

Возвращает результат type с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает type(ch)
```

<a id="sym-1747859"></a>

## boost::spirit::impl::wchar_as_parser::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/as_parser.hpp, строка 51 · function

```
type boost::spirit::impl::wchar_as_parser::convert(wchar_t ch)
```

Возвращает результат type с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает type(ch)
```

<a id="sym-1747860"></a>

## boost::spirit::impl::string_as_parser::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/as_parser.hpp, строка 60 · function

```
type boost::spirit::impl::string_as_parser::convert(char const * str)
```

Возвращает результат type с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает type(str)
```

<a id="sym-1747861"></a>

## boost::spirit::impl::wstring_as_parser::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/as_parser.hpp, строка 69 · function

```
type boost::spirit::impl::wstring_as_parser::convert(wchar_t const * str)
```

Возвращает результат type с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает type(str)
```

<a id="sym-1747862"></a>

## boost::spirit::node_count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/fundamental.hpp, строка 32 · prototype

```
boost::spirit::node_count::BOOST_STATIC_CONSTANT(int,value=count_t::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747863"></a>

## boost::spirit::leaf_count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/fundamental.hpp, строка 49 · prototype

```
boost::spirit::leaf_count::BOOST_STATIC_CONSTANT(int,value=count_t::value)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747864"></a>

## boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 36 · prototype

```
boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT(int,value=(LeafCountT::value+1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747865"></a>

## boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 49 · prototype

```
boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT(int,value=(nodes<subject_category_t>::template count<subject_t,LeafCountT>::value+1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747866"></a>

## boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 63 · prototype

```
boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT(int,value=(nodes<subject_category_t>::template count<subject_t,LeafCountT>::value+1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747867"></a>

## boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 81 · prototype

```
boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT(int,leftcount=(nodes<left_category_t>::template count<left_t,LeafCountT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747868"></a>

## boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 84 · prototype

```
boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT(int,rightcount=(nodes<right_category_t>::template count<right_t,LeafCountT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747869"></a>

## boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 87 · prototype

```
boost::spirit::impl::nodes::count::BOOST_STATIC_CONSTANT(int,value=((self_t::leftcount)+(self_t::rightcount)+1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747870"></a>

## boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 108 · prototype

```
boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT(int,value=(LeafCountT::value+1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747871"></a>

## boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 121 · prototype

```
boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT(int,value=(leafs<subject_category_t>::template count<subject_t,LeafCountT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747872"></a>

## boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 135 · prototype

```
boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT(int,value=(leafs<subject_category_t>::template count<subject_t,LeafCountT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747873"></a>

## boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 153 · prototype

```
boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT(int,leftcount=(leafs<left_category_t>::template count<left_t,LeafCountT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747874"></a>

## boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 156 · prototype

```
boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT(int,rightcount=(leafs<right_category_t>::template count<right_t,LeafCountT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747875"></a>

## boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/fundamental.ipp, строка 159 · prototype

```
boost::spirit::impl::leafs::count::BOOST_STATIC_CONSTANT(int,value=(self_t::leftcount+self_t::rightcount))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747876"></a>

## boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 28 · prototype

```
boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT(bool,is_alternative=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747877"></a>

## boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 29 · prototype

```
boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT(bool,is_sequence=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747878"></a>

## boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 30 · prototype

```
boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT(bool,is_sequential_or=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747879"></a>

## boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 31 · prototype

```
boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT(bool,is_intersection=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747880"></a>

## boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 32 · prototype

```
boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT(bool,is_difference=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747881"></a>

## boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 33 · prototype

```
boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT(bool,is_exclusive_or=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747882"></a>

## boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 34 · prototype

```
boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT(bool,is_optional=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747883"></a>

## boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 35 · prototype

```
boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT(bool,is_kleene_star=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747884"></a>

## boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 36 · prototype

```
boost::spirit::impl::parser_type_traits_base::BOOST_STATIC_CONSTANT(bool,is_positive=false)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747885"></a>

## boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 50 · prototype

```
boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT(bool,is_alternative=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747886"></a>

## boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 57 · prototype

```
boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT(bool,is_sequence=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747887"></a>

## boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 64 · prototype

```
boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT(bool,is_sequential_or=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747888"></a>

## boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 71 · prototype

```
boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT(bool,is_intersection=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747889"></a>

## boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 78 · prototype

```
boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT(bool,is_difference=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747890"></a>

## boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 85 · prototype

```
boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT(bool,is_exclusive_or=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747891"></a>

## boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 92 · prototype

```
boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT(bool,is_optional=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747892"></a>

## boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 99 · prototype

```
boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT(bool,is_kleene_star=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747893"></a>

## boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/parser_traits.ipp, строка 106 · prototype

```
boost::spirit::impl::parser_type_traits::BOOST_STATIC_CONSTANT(bool,is_positive=true)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747894"></a>

## boost::spirit::impl::refactor_unary_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 57 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_unary_nested::parse(ParserT const &,ScannerT const & scan,BinaryT const & binary,NestedT const &)
```

Возвращает результат binary.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–61

```
60 Возвращает binary.parse(scan)
```

<a id="sym-1747895"></a>

## boost::spirit::impl::refactor_unary_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 72 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_unary_nested::parse(ParserT const &,ScannerT const & scan,BinaryT const & binary,NestedT const & nested_d)
```

AST · строки 72–86

```
75 Операция — typedef typename BinaryT::parser_generator_t op_t;
76 Операция — typedef typename BinaryT::left_t::parser_generator_t unary_t;
80 Возвращает unary_t::generate( nested_d[ op_t::generate(binary.left().subject(), binary.right()) ] ).parse(scan)
```

<a id="sym-1747896"></a>

## boost::spirit::impl::refactor_unary_non_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 95 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_unary_non_nested::parse(ParserT const &,ScannerT const & scan,BinaryT const & binary)
```

Возвращает результат binary.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает binary.parse(scan)
```

<a id="sym-1747897"></a>

## boost::spirit::impl::refactor_unary_non_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 106 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_unary_non_nested::parse(ParserT const &,ScannerT const & scan,BinaryT const & binary)
```

AST · строки 106–116

```
108 Операция — typedef typename BinaryT::parser_generator_t op_t;
109 Операция — typedef typename BinaryT::left_t::parser_generator_t unary_t;
113 Возвращает unary_t::generate( op_t::generate(binary.left().subject(), binary.right()) ).parse(scan)
```

<a id="sym-1747898"></a>

## boost::spirit::impl::refactor_unary_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 125 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_unary_type::parse(ParserT const & p,ScannerT const & scan,BinaryT const & binary,NestedT const & nested_d)
```

AST · строки 125–134

```
128 Операция — typedef typename BinaryT::left_t::parser_category_t parser_category_t;
132 Возвращает refactor_unary_nested<parser_category_t>:: parse(p, scan, binary, nested_d)
```

<a id="sym-1747899"></a>

## boost::spirit::impl::refactor_unary_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 142 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_unary_type::parse(ParserT const & p,ScannerT const & scan,BinaryT const & binary,non_nested_refactoring const &)
```

AST · строки 142–151

```
145 Операция — typedef typename BinaryT::left_t::parser_category_t parser_category_t;
149 Возвращает refactor_unary_non_nested<parser_category_t>:: parse(p, scan, binary)
```

<a id="sym-1747900"></a>

## boost::spirit::impl::refactor_unary_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 160 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_unary_type::parse(ParserT const & p,ScannerT const & scan,BinaryT const & binary,self_nested_refactoring const & nested_tag)
```

AST · строки 160–171

```
163 Операция — typedef typename BinaryT::left_t::parser_category_t parser_category_t;
166 Операция — typedef typename ParserT::parser_generator_t parser_generator_t;
168 Объявляет — parser_generator_t nested_d(nested_tag);
169 Возвращает refactor_unary_nested<parser_category_t>:: parse(p, scan, binary, nested_d)
```

<a id="sym-1747901"></a>

## boost::spirit::impl::refactor_action_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 193 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_action_nested::parse(ParserT const &,ScannerT const & scan,BinaryT const & binary,NestedT const & nested_d)
```

AST · строки 193–197

```
196 Возвращает nested_d[binary].parse(scan)
```

<a id="sym-1747902"></a>

## boost::spirit::impl::refactor_action_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 208 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_action_nested::parse(ParserT const &,ScannerT const & scan,BinaryT const & binary,NestedT const & nested_d)
```

AST · строки 208–221

```
211 Операция — typedef typename BinaryT::parser_generator_t binary_gen_t;
213 Возвращает ( nested_d[ binary_gen_t::generate( binary.left().subject(), binary.right() ) ][binary.left().predicate()] ).parse(scan)
```

<a id="sym-1747903"></a>

## boost::spirit::impl::refactor_action_non_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 230 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_action_non_nested::parse(ParserT const &,ScannerT const & scan,BinaryT const & binary)
```

Возвращает результат binary.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает binary.parse(scan)
```

<a id="sym-1747904"></a>

## boost::spirit::impl::refactor_action_non_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 241 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_action_non_nested::parse(ParserT const &,ScannerT const & scan,BinaryT const & binary)
```

AST · строки 241–251

```
243 Операция — typedef typename BinaryT::parser_generator_t binary_gen_t;
245 Возвращает ( binary_gen_t::generate( binary.left().subject(), binary.right() )[binary.left().predicate()] ).parse(scan)
```

<a id="sym-1747905"></a>

## boost::spirit::impl::refactor_action_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 260 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_action_type::parse(ParserT const & p,ScannerT const & scan,BinaryT const & binary,NestedT const & nested_d)
```

AST · строки 260–269

```
263 Операция — typedef typename BinaryT::left_t::parser_category_t parser_category_t;
267 Возвращает refactor_action_nested<parser_category_t>:: parse(p, scan, binary, nested_d)
```

<a id="sym-1747906"></a>

## boost::spirit::impl::refactor_action_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 277 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_action_type::parse(ParserT const & p,ScannerT const & scan,BinaryT const & binary,non_nested_refactoring const &)
```

AST · строки 277–286

```
280 Операция — typedef typename BinaryT::left_t::parser_category_t parser_category_t;
284 Возвращает refactor_action_non_nested<parser_category_t>:: parse(p, scan, binary)
```

<a id="sym-1747907"></a>

## boost::spirit::impl::refactor_action_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 294 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::refactor_action_type::parse(ParserT const & p,ScannerT const & scan,BinaryT const & binary,self_nested_refactoring const & nested_tag)
```

AST · строки 294–305

```
297 Операция — typedef typename ParserT::parser_generator_t parser_generator_t;
298 Операция — typedef typename BinaryT::left_t::parser_category_t parser_category_t;
302 Объявляет — parser_generator_t nested_d(nested_tag);
303 Возвращает refactor_action_nested<parser_category_t>:: parse(p, scan, binary, nested_d)
```

<a id="sym-1747908"></a>

## boost::spirit::impl::attach_action_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 326 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::attach_action_nested::parse(ParserT const &,ScannerT const & scan,ActionT const & action,NestedT const &)
```

Возвращает результат action.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–330

```
329 Возвращает action.parse(scan)
```

<a id="sym-1747909"></a>

## boost::spirit::impl::attach_action_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 341 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::attach_action_nested::parse(ParserT const &,ScannerT const & scan,ActionT const & action,NestedT const & nested_d)
```

AST · строки 341–354

```
344 Операция — typedef typename ActionT::subject_t::parser_generator_t binary_gen_t;
348 Возвращает ( binary_gen_t::generate( nested_d[action.subject().left()[action.predicate()]], nested_d[action.subject().right()[action.predicate()]] ) ).parse(scan)
```

<a id="sym-1747910"></a>

## boost::spirit::impl::attach_action_non_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 363 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::attach_action_non_nested::parse(ParserT const &,ScannerT const & scan,ActionT const & action)
```

Возвращает результат action.parse с аргументами scan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает action.parse(scan)
```

<a id="sym-1747911"></a>

## boost::spirit::impl::attach_action_non_nested::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 374 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::attach_action_non_nested::parse(ParserT const &,ScannerT const & scan,ActionT const & action)
```

AST · строки 374–386

```
376 Операция — typedef typename ActionT::subject_t::parser_generator_t binary_gen_t;
380 Возвращает ( binary_gen_t::generate( action.subject().left()[action.predicate()], action.subject().right()[action.predicate()] ) ).parse(scan)
```

<a id="sym-1747912"></a>

## boost::spirit::impl::attach_action_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 395 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::attach_action_type::parse(ParserT const & p,ScannerT const & scan,ActionT const & action,NestedT const & nested_d)
```

AST · строки 395–404

```
398 Операция — typedef typename ActionT::subject_t::parser_category_t parser_category_t;
402 Возвращает attach_action_nested<parser_category_t>:: parse(p, scan, action, nested_d)
```

<a id="sym-1747913"></a>

## boost::spirit::impl::attach_action_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 412 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::attach_action_type::parse(ParserT const & p,ScannerT const & scan,ActionT const & action,non_nested_refactoring const &)
```

AST · строки 412–421

```
415 Операция — typedef typename ActionT::subject_t::parser_category_t parser_category_t;
419 Возвращает attach_action_non_nested<parser_category_t>:: parse(p, scan, action)
```

<a id="sym-1747914"></a>

## boost::spirit::impl::attach_action_type::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/refactoring.ipp, строка 429 · function

```
parser_result<ParserT,ScannerT>::type boost::spirit::impl::attach_action_type::parse(ParserT const & p,ScannerT const & scan,ActionT const & action,self_nested_refactoring const & nested_tag)
```

AST · строки 429–440

```
432 Операция — typedef typename ParserT::parser_generator_t parser_generator_t;
433 Операция — typedef typename ActionT::subject_t::parser_category_t parser_category_t;
437 Объявляет — parser_generator_t nested_d(nested_tag);
438 Возвращает attach_action_nested<parser_category_t>:: parse(p, scan, action, nested_d)
```

<a id="sym-1747915"></a>

## boost::spirit::traverse_post_order_env::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/traverse.ipp, строка 39 · prototype

```
boost::spirit::traverse_post_order_env::BOOST_STATIC_CONSTANT(int,level=Level)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747916"></a>

## boost::spirit::traverse_post_order_env::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/traverse.ipp, строка 40 · prototype

```
boost::spirit::traverse_post_order_env::BOOST_STATIC_CONSTANT(int,node=Node)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747917"></a>

## boost::spirit::traverse_post_order_env::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/traverse.ipp, строка 41 · prototype

```
boost::spirit::traverse_post_order_env::BOOST_STATIC_CONSTANT(int,index=Index)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747918"></a>

## boost::spirit::traverse_post_order_env::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/traverse.ipp, строка 42 · prototype

```
boost::spirit::traverse_post_order_env::BOOST_STATIC_CONSTANT(int,lastleft=LastLeft)
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747919"></a>

## boost::spirit::parser_traversal_binary_result::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/traverse.ipp, строка 103 · prototype

```
boost::spirit::parser_traversal_binary_result::BOOST_STATIC_CONSTANT(int,thisnum=(node_count<BinaryT>::value+EnvT::lastleft-1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747920"></a>

## boost::spirit::parser_traversal_binary_result::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/traverse.ipp, строка 105 · prototype

```
boost::spirit::parser_traversal_binary_result::BOOST_STATIC_CONSTANT(int,leftnum=(node_count<LeftT>::value+EnvT::lastleft-1))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747921"></a>

## boost::spirit::parser_traversal_binary_result::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/traverse.ipp, строка 107 · prototype

```
boost::spirit::parser_traversal_binary_result::BOOST_STATIC_CONSTANT(int,leafnum=(leaf_count<LeftT>::value+EnvT::index))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747922"></a>

## boost::spirit::impl::traverse_post_order::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/traverse.ipp, строка 236 · function

```
parser_traversal_plain_result<MetaT,ParserT,EnvT>::type boost::spirit::impl::traverse_post_order::generate(MetaT const & meta_,ParserT const & parser_,EnvT const & env)
```

Возвращает результат meta_.generate_plain с аргументами parser_, env. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает meta_.generate_plain(parser_, env)
```

<a id="sym-1747923"></a>

## boost::spirit::impl::traverse_post_order::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/traverse.ipp, строка 265 · function

```
parser_traversal_unary_result<MetaT,ParserT,typename traverse_post_order_return<MetaT,typename ParserT::subject_t,EnvT>::type,EnvT>::type boost::spirit::impl::traverse_post_order::generate(MetaT const & meta_,ParserT const & unary_,EnvT const & env)
```

AST · строки 265–280

```
267 Операция — typedef typename ParserT::subject_t subject_t;
268 Операция — typedef typename subject_t::parser_category_t subject_category_t;
270 Возвращает meta_.generate_unary( unary_, traverse_post_order<subject_category_t>::generate(meta_, unary_.subject(), traverse_post_order_env< EnvT::level+1, EnvT::node-1, EnvT::index, EnvT::lastleft >() ), env )
```

<a id="sym-1747924"></a>

## boost::spirit::impl::traverse_post_order::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/traverse.ipp, строка 306 · function

```
parser_traversal_action_result<MetaT,ParserT,typename traverse_post_order_return<MetaT,typename ParserT::subject_t,EnvT>::type,EnvT>::type boost::spirit::impl::traverse_post_order::generate(MetaT const & meta_,ParserT const & action_,EnvT const & env)
```

AST · строки 306–321

```
308 Операция — typedef typename ParserT::subject_t subject_t;
309 Операция — typedef typename subject_t::parser_category_t subject_category_t;
311 Возвращает meta_.generate_action( action_, traverse_post_order<subject_category_t>::generate(meta_, action_.subject(), traverse_post_order_env< EnvT::level+1, EnvT::node-1, EnvT::index, EnvT::lastleft >() ), env )
```

<a id="sym-1747925"></a>

## boost::spirit::impl::traverse_post_order::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/impl/traverse.ipp, строка 351 · function

```
boost::spirit::impl::traverse_post_order::generate(MetaT const & meta_,ParserT const & binary_,EnvT const &)
```

AST · строки 351–383

```
353 Операция — typedef typename ParserT::left_t left_t;
354 Операция — typedef typename ParserT::right_t right_t;
355 Операция — typedef typename left_t::parser_category_t left_category_t;
356 Операция — typedef typename right_t::parser_category_t right_category_t;
358 Операция — enum { leftnum = (node_count<left_t>::value + EnvT::lastleft-1), thisnum = (node_count<ParserT>::value + EnvT::lastleft-1), rightnum = (thisnum-1), leafnum = (leaf_count<left_t>::value + EnvT::index) }
365 Возвращает meta_.generate_binary( binary_, traverse_post_order<left_category_t>::generate( meta_, binary_.left(), traverse_post_order_env< EnvT::level+1, leftnum, EnvT::index, EnvT::lastleft >() ), traverse_post_order<right_category_t>::generate( meta_, binary_.right(), traverse_post_order_env< EnvT::level+1, rightnum, leafnum, leftnum+1 >() ), traverse_post_order_env< EnvT::level, thisnum, EnvT::index, EnvT::lastleft >() )
```

<a id="sym-1747926"></a>

## boost::spirit::is_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 43 · prototype

```
boost::spirit::is_parser::BOOST_STATIC_CONSTANT(bool,value=(::boost::is_base_and_derived<parser<T>,T>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747927"></a>

## boost::spirit::is_unary_composite::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 59 · prototype

```
boost::spirit::is_unary_composite::BOOST_STATIC_CONSTANT(bool,value=(::boost::is_convertible<typename UnaryT::parser_category_t,unary_parser_category>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747928"></a>

## boost::spirit::is_action_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 73 · prototype

```
boost::spirit::is_action_parser::BOOST_STATIC_CONSTANT(bool,value=(::boost::is_convertible<typename ActionT::parser_category_t,action_parser_category>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747929"></a>

## boost::spirit::is_binary_composite::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 86 · prototype

```
boost::spirit::is_binary_composite::BOOST_STATIC_CONSTANT(bool,value=(::boost::is_convertible<typename BinaryT::parser_category_t,binary_parser_category>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747930"></a>

## boost::spirit::is_composite_parser::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 99 · prototype

```
boost::spirit::is_composite_parser::BOOST_STATIC_CONSTANT(bool,value=(::BOOST_SPIRIT_CLASSIC_NS::is_unary_composite<CompositeT>::value||::BOOST_SPIRIT_CLASSIC_NS::is_binary_composite<CompositeT>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747931"></a>

## boost::spirit::is_alternative::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 108 · prototype

```
boost::spirit::is_alternative::BOOST_STATIC_CONSTANT(bool,value=(::BOOST_SPIRIT_CLASSIC_NS::impl::parser_type_traits<ParserT>::is_alternative))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747932"></a>

## boost::spirit::is_sequence::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 115 · prototype

```
boost::spirit::is_sequence::BOOST_STATIC_CONSTANT(bool,value=(::BOOST_SPIRIT_CLASSIC_NS::impl::parser_type_traits<ParserT>::is_sequence))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747933"></a>

## boost::spirit::is_sequential_or::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 122 · prototype

```
boost::spirit::is_sequential_or::BOOST_STATIC_CONSTANT(bool,value=(::BOOST_SPIRIT_CLASSIC_NS::impl::parser_type_traits<ParserT>::is_sequential_or))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747934"></a>

## boost::spirit::is_intersection::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 129 · prototype

```
boost::spirit::is_intersection::BOOST_STATIC_CONSTANT(bool,value=(::BOOST_SPIRIT_CLASSIC_NS::impl::parser_type_traits<ParserT>::is_intersection))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747935"></a>

## boost::spirit::is_difference::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 136 · prototype

```
boost::spirit::is_difference::BOOST_STATIC_CONSTANT(bool,value=(::BOOST_SPIRIT_CLASSIC_NS::impl::parser_type_traits<ParserT>::is_difference))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747936"></a>

## boost::spirit::is_exclusive_or::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 143 · prototype

```
boost::spirit::is_exclusive_or::BOOST_STATIC_CONSTANT(bool,value=(::BOOST_SPIRIT_CLASSIC_NS::impl::parser_type_traits<ParserT>::is_exclusive_or))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747937"></a>

## boost::spirit::is_optional::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 150 · prototype

```
boost::spirit::is_optional::BOOST_STATIC_CONSTANT(bool,value=(::BOOST_SPIRIT_CLASSIC_NS::impl::parser_type_traits<ParserT>::is_optional))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747938"></a>

## boost::spirit::is_kleene_star::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 157 · prototype

```
boost::spirit::is_kleene_star::BOOST_STATIC_CONSTANT(bool,value=(::BOOST_SPIRIT_CLASSIC_NS::impl::parser_type_traits<ParserT>::is_kleene_star))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747939"></a>

## boost::spirit::is_positive::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 164 · prototype

```
boost::spirit::is_positive::BOOST_STATIC_CONSTANT(bool,value=(::BOOST_SPIRIT_CLASSIC_NS::impl::parser_type_traits<ParserT>::is_positive))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1747940"></a>

## boost::spirit::unary_subject::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 185 · prototype

```
boost::spirit::unary_subject::BOOST_STATIC_ASSERT(BOOST_SPIRIT_CLASSIC_NS::is_unary_composite<UnaryT>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1747941"></a>

## boost::spirit::get_unary_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 199 · function

```
unary_subject<UnaryT>::type const & boost::spirit::get_unary_subject(UnaryT const & unary_)
```

AST · строки 199–203

```
201 Вызывает BOOST_STATIC_ASSERT(::BOOST_SPIRIT_CLASSIC_NS::is_unary_composite<UnaryT>::value)
202 Возвращает unary_.subject()
```

<a id="sym-1747942"></a>

## boost::spirit::binary_left_subject::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 217 · prototype

```
boost::spirit::binary_left_subject::BOOST_STATIC_ASSERT(::BOOST_SPIRIT_CLASSIC_NS::is_binary_composite<BinaryT>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1747943"></a>

## boost::spirit::binary_right_subject::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 224 · prototype

```
boost::spirit::binary_right_subject::BOOST_STATIC_ASSERT(::BOOST_SPIRIT_CLASSIC_NS::is_binary_composite<BinaryT>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1747944"></a>

## boost::spirit::get_binary_left_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 239 · function

```
binary_left_subject<BinaryT>::type const & boost::spirit::get_binary_left_subject(BinaryT const & binary_)
```

AST · строки 239–243

```
241 Вызывает BOOST_STATIC_ASSERT(::BOOST_SPIRIT_CLASSIC_NS::is_binary_composite<BinaryT>::value)
242 Возвращает binary_.left()
```

<a id="sym-1747945"></a>

## boost::spirit::get_binary_right_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 247 · function

```
binary_right_subject<BinaryT>::type const & boost::spirit::get_binary_right_subject(BinaryT const & binary_)
```

AST · строки 247–251

```
249 Вызывает BOOST_STATIC_ASSERT(::BOOST_SPIRIT_CLASSIC_NS::is_binary_composite<BinaryT>::value)
250 Возвращает binary_.right()
```

<a id="sym-1747946"></a>

## boost::spirit::action_subject::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 264 · prototype

```
boost::spirit::action_subject::BOOST_STATIC_ASSERT(::BOOST_SPIRIT_CLASSIC_NS::is_action_parser<ActionT>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1747947"></a>

## boost::spirit::get_action_subject

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 278 · function

```
action_subject<ActionT>::type const & boost::spirit::get_action_subject(ActionT const & action_)
```

AST · строки 278–282

```
280 Вызывает BOOST_STATIC_ASSERT(::BOOST_SPIRIT_CLASSIC_NS::is_action_parser<ActionT>::value)
281 Возвращает action_.subject()
```

<a id="sym-1747948"></a>

## boost::spirit::semantic_action::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 295 · prototype

```
boost::spirit::semantic_action::BOOST_STATIC_ASSERT(::BOOST_SPIRIT_CLASSIC_NS::is_action_parser<ActionT>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1747949"></a>

## boost::spirit::get_semantic_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/parser_traits.hpp, строка 309 · function

```
semantic_action<ActionT>::type const & boost::spirit::get_semantic_action(ActionT const & action_)
```

AST · строки 309–313

```
311 Вызывает BOOST_STATIC_ASSERT(::BOOST_SPIRIT_CLASSIC_NS::is_action_parser<ActionT>::value)
312 Возвращает action_.predicate()
```

<a id="sym-1747950"></a>

## boost::spirit::refactor_unary_parser::refactor_unary_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 68 · function

```
boost::spirit::refactor_unary_parser::refactor_unary_parser(BinaryT const & binary_,NestedT const & nested_)
```

AST · строки 68–69

```
69 Инициализирует — : binary(binary_), nested(nested_)
69 Пустое тело функции.
```

<a id="sym-1747951"></a>

## boost::spirit::refactor_unary_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 77 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::refactor_unary_parser::parse(ScannerT const & scan) const
```

AST · строки 77–81

```
79 Возвращает impl::refactor_unary_type<NestedT>:: parse(*this, scan, binary, nested)
```

<a id="sym-1747952"></a>

## boost::spirit::refactor_unary_gen::refactor_unary_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 95 · function

```
boost::spirit::refactor_unary_gen::refactor_unary_gen(NestedT const & nested_=non_nested_refactoring ())
```

AST · строки 95–96

```
96 Инициализирует — : nested(nested_)
96 Пустое тело функции.
```

<a id="sym-1747953"></a>

## boost::spirit::refactor_unary_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 100 · function

```
refactor_unary_parser<ParserT,NestedT> boost::spirit::refactor_unary_gen::operator [](parser<ParserT> const & subject) const
```

AST · строки 100–104

```
102 Возвращает refactor_unary_parser<ParserT, NestedT> (subject.derived(), nested)
```

<a id="sym-1747954"></a>

## boost::spirit::refactor_action_parser::refactor_action_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 151 · function

```
boost::spirit::refactor_action_parser::refactor_action_parser(BinaryT const & binary_,NestedT const & nested_)
```

AST · строки 151–152

```
152 Инициализирует — : binary(binary_), nested(nested_)
152 Пустое тело функции.
```

<a id="sym-1747955"></a>

## boost::spirit::refactor_action_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 160 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::refactor_action_parser::parse(ScannerT const & scan) const
```

AST · строки 160–164

```
162 Возвращает impl::refactor_action_type<NestedT>:: parse(*this, scan, binary, nested)
```

<a id="sym-1747956"></a>

## boost::spirit::refactor_action_gen::refactor_action_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 178 · function

```
boost::spirit::refactor_action_gen::refactor_action_gen(NestedT const & nested_=non_nested_refactoring ())
```

AST · строки 178–179

```
179 Инициализирует — : nested(nested_)
179 Пустое тело функции.
```

<a id="sym-1747957"></a>

## boost::spirit::refactor_action_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 183 · function

```
refactor_action_parser<ParserT,NestedT> boost::spirit::refactor_action_gen::operator [](parser<ParserT> const & subject) const
```

AST · строки 183–187

```
185 Возвращает refactor_action_parser<ParserT, NestedT> (subject.derived(), nested)
```

<a id="sym-1747958"></a>

## boost::spirit::attach_action_parser::attach_action_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 233 · function

```
boost::spirit::attach_action_parser::attach_action_parser(ActionT const & actor_,NestedT const & nested_)
```

AST · строки 233–234

```
234 Инициализирует — : actor(actor_), nested(nested_)
234 Пустое тело функции.
```

<a id="sym-1747959"></a>

## boost::spirit::attach_action_parser::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 242 · function

```
parser_result<self_t,ScannerT>::type boost::spirit::attach_action_parser::parse(ScannerT const & scan) const
```

AST · строки 242–246

```
244 Возвращает impl::attach_action_type<NestedT>:: parse(*this, scan, actor, nested)
```

<a id="sym-1747960"></a>

## boost::spirit::attach_action_gen::attach_action_gen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 260 · function

```
boost::spirit::attach_action_gen::attach_action_gen(NestedT const & nested_=non_nested_refactoring ())
```

AST · строки 260–261

```
261 Инициализирует — : nested(nested_)
261 Пустое тело функции.
```

<a id="sym-1747961"></a>

## boost::spirit::attach_action_gen::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/refactoring.hpp, строка 265 · function

```
attach_action_parser<action<ParserT,ActionT>,NestedT> boost::spirit::attach_action_gen::operator [](action<ParserT,ActionT> const & actor) const
```

AST · строки 265–269

```
267 Возвращает attach_action_parser<action<ParserT, ActionT>, NestedT> (actor, nested)
```

<a id="sym-1747962"></a>

## boost::spirit::post_order::traverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/traverse.hpp, строка 46 · function

```
result<MetaT,ParserT>::type boost::spirit::post_order::traverse(MetaT const & meta_,ParserT const & parser_)
```

AST · строки 46–51

```
48 Операция — typedef typename ParserT::parser_category_t parser_category_t;
49 Возвращает impl::traverse_post_order<parser_category_t>::generate( meta_, parser_, traverse_post_order_env<0, 0, 0, 0>())
```

<a id="sym-1747963"></a>

## boost::spirit::plain_identity_policy::generate_plain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/traverse.hpp, строка 78 · function

```
parser_traversal_plain_result<TransformT,ParserT,EnvT>::type boost::spirit::plain_identity_policy::generate_plain(ParserT const & parser_,EnvT const &) const
```

AST · строки 78–81

```
80 Возвращает parser_
```

<a id="sym-1747964"></a>

## boost::spirit::unary_identity_policy::generate_unary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/traverse.hpp, строка 108 · function

```
parser_traversal_unary_result<TransformT,UnaryT,SubjectT,EnvT>::type boost::spirit::unary_identity_policy::generate_unary(UnaryT const &,SubjectT const & subject_,EnvT const &) const
```

AST · строки 108–113

```
111 Операция — typedef typename UnaryT::parser_generator_t parser_generator_t;
112 Возвращает parser_generator_t::template generate<SubjectT>(subject_)
```

<a id="sym-1747965"></a>

## boost::spirit::action_identity_policy::generate_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/traverse.hpp, строка 131 · function

```
parser_traversal_action_result<TransformT,ActionT,SubjectT,EnvT>::type boost::spirit::action_identity_policy::generate_action(ActionT const & action_,SubjectT const & subject_,EnvT const &) const
```

AST · строки 131–135

```
134 Возвращает subject_[action_.predicate()]
```

<a id="sym-1747966"></a>

## boost::spirit::binary_identity_policy::generate_binary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/meta/traverse.hpp, строка 165 · function

```
parser_traversal_binary_result<TransformT,BinaryT,LeftT,RightT,EnvT>::type boost::spirit::binary_identity_policy::generate_binary(BinaryT const &,LeftT const & left_,RightT const & right_,EnvT const &) const
```

AST · строки 165–172

```
169 Операция — typedef typename BinaryT::parser_generator_t parser_generator_t;
170 Возвращает parser_generator_t:: template generate<LeftT, RightT>(left_, right_)
```

<a id="sym-1747967"></a>

## phoenix::unpack_tuple::unpack_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 46 · function

```
phoenix::unpack_tuple::unpack_tuple()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1747968"></a>

## phoenix::unpack_tuple::unpack_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 47 · function

```
phoenix::unpack_tuple::unpack_tuple(tuple_t const & tuple_)
```

AST · строки 47–47

```
47 Инициализирует — : TupleT(tuple_)
47 Пустое тело функции.
```

<a id="sym-1747969"></a>

## phoenix::actor::actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 136 · prototype

```
phoenix::actor::actor()
```

[Разбор связанной реализации](symbols-1748.md#sym-1747992)

<a id="sym-1747970"></a>

## phoenix::actor::actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 137 · prototype

```
phoenix::actor::actor(BaseT const & base)
```

[Разбор связанной реализации](symbols-1748.md#sym-1747993)

<a id="sym-1747971"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 140 · prototype

```
actor_result<BaseT,tuple<>>::type phoenix::actor::operator ()() const
```

[Разбор связанной реализации](symbols-1748.md#sym-1747994)

<a id="sym-1747972"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 144 · prototype

```
actor_result<BaseT,tuple<A &>>::type phoenix::actor::operator ()(A & a) const
```

[Разбор связанной реализации](symbols-1748.md#sym-1747995)

<a id="sym-1747973"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 148 · prototype

```
actor_result<BaseT,tuple<A &,B &>>::type phoenix::actor::operator ()(A & a,B & b) const
```

[Разбор связанной реализации](symbols-1748.md#sym-1747996)

<a id="sym-1747974"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 152 · prototype

```
actor_result<BaseT,tuple<A &,B &,C &>>::type phoenix::actor::operator ()(A & a,B & b,C & c) const
```

[Разбор связанной реализации](symbols-1748.md#sym-1747997)

<a id="sym-1747975"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 157 · prototype

```
actor_result<BaseT,tuple<A &,B &,C &,D &>>::type phoenix::actor::operator ()(A & a,B & b,C & c,D & d) const
```

[Разбор связанной реализации](symbols-1748.md#sym-1747998)

<a id="sym-1747976"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 161 · prototype

```
actor_result<BaseT,tuple<A &,B &,C &,D &,E &>>::type phoenix::actor::operator ()(A & a,B & b,C & c,D & d,E & e) const
```

[Разбор связанной реализации](symbols-1748.md#sym-1747999)

<a id="sym-1747977"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 167 · prototype

```
actor_result<BaseT,tuple<A &,B &,C &,D &,E &,F &>>::type phoenix::actor::operator ()(A & a,B & b,C & c,D & d,E & e,F & f) const
```

[Разбор связанной реализации](symbols-1748.md#sym-1748000)

<a id="sym-1747978"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 175 · prototype

```
actor_result<BaseT,tuple<A &,B &,C &,D &,E &,F &,G &>>::type phoenix::actor::operator ()(A & a,B & b,C & c,D & d,E & e,F & f,G & g) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748001)

<a id="sym-1747979"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 183 · prototype

```
phoenix::actor::operator ()(A & a,B & b,C & c,D & d,E & e,F & f,G & g,H & h) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748002)

<a id="sym-1747980"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 191 · prototype

```
phoenix::actor::operator ()(A & a,B & b,C & c,D & d,E & e,F & f,G & g,H & h,I & i) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748003)

<a id="sym-1747981"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 201 · prototype

```
phoenix::actor::operator ()(A & a,B & b,C & c,D & d,E & e,F & f,G & g,H & h,I & i,J & j) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748004)

<a id="sym-1747982"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 211 · prototype

```
phoenix::actor::operator ()(A & a,B & b,C & c,D & d,E & e,F & f,G & g,H & h,I & i,J & j,K & k) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748005)

<a id="sym-1747983"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 222 · prototype

```
phoenix::actor::operator ()(A & a,B & b,C & c,D & d,E & e,F & f,G & g,H & h,I & i,J & j,K & k,L & l) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748006)

<a id="sym-1747984"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 235 · prototype

```
phoenix::actor::operator ()(A & a,B & b,C & c,D & d,E & e,F & f,G & g,H & h,I & i,J & j,K & k,L & l,M & m) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748007)

<a id="sym-1747985"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 246 · prototype

```
phoenix::actor::operator ()(A & a,B & b,C & c,D & d,E & e,F & f,G & g,H & h,I & i,J & j,K & k,L & l,M & m,N & n) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748008)

<a id="sym-1747986"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 257 · prototype

```
phoenix::actor::operator ()(A & a,B & b,C & c,D & d,E & e,F & f,G & g,H & h,I & i,J & j,K & k,L & l,M & m,N & n,O & o) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748009)

<a id="sym-1747987"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 268 · prototype

```
actor_result<BaseT,unpack_tuple<TupleT>>::type phoenix::actor::operator ()(unpack_tuple<TupleT> const & t) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748010)

<a id="sym-1747988"></a>

## phoenix::actor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 272 · prototype

```
impl::make_binary1<assign_op,BaseT,B>::type phoenix::actor::operator =(B const & b) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748490)

<a id="sym-1747989"></a>

## phoenix::actor::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 276 · prototype

```
impl::make_binary1<index_op,BaseT,B>::type phoenix::actor::operator [](B const & b) const
```

[Разбор связанной реализации](symbols-1749.md#sym-1748492)

<a id="sym-1747990"></a>

## phoenix::as_actor::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 307 · function

```
type phoenix::as_actor::convert(actor<BaseT> const & x)
```

AST · строки 307–307

```
307 Возвращает x
```

<a id="sym-1747991"></a>

## phoenix::as_actor::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 315 · function

```
nil_t phoenix::as_actor::convert(nil_t)
```

Возвращает результат nil_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–316

```
316 Возвращает nil_t()
```

<a id="sym-1747992"></a>

## phoenix::actor::actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 333 · function

```
phoenix::actor::actor()
```

AST · строки 333–334

```
334 Инициализирует — : BaseT()
334 Пустое тело функции.
```

<a id="sym-1747993"></a>

## phoenix::actor::actor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 338 · function

```
phoenix::actor::actor(BaseT const & base)
```

AST · строки 338–339

```
339 Инициализирует — : BaseT(base)
339 Пустое тело функции.
```

<a id="sym-1747994"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 344 · function

```
actor_result<BaseT,tuple<>>::type phoenix::actor::operator ()() const
```

AST · строки 344–347

```
346 Возвращает BaseT::eval(tuple<>())
```

<a id="sym-1747995"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 353 · function

```
actor_result<BaseT,tuple<A &>>::type phoenix::actor::operator ()(A & a_) const
```

AST · строки 353–356

```
355 Возвращает BaseT::eval(tuple<A&>(a_))
```

<a id="sym-1747996"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 362 · function

```
actor_result<BaseT,tuple<A &,B &>>::type phoenix::actor::operator ()(A & a_,B & b_) const
```

AST · строки 362–365

```
364 Возвращает BaseT::eval(tuple<A&, B&>(a_, b_))
```

<a id="sym-1747997"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 371 · function

```
actor_result<BaseT,tuple<A &,B &,C &>>::type phoenix::actor::operator ()(A & a_,B & b_,C & c_) const
```

AST · строки 371–374

```
373 Возвращает BaseT::eval(tuple<A&, B&, C&>(a_, b_, c_))
```

<a id="sym-1747998"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 381 · function

```
actor_result<BaseT,tuple<A &,B &,C &,D &>>::type phoenix::actor::operator ()(A & a_,B & b_,C & c_,D & d_) const
```

AST · строки 381–384

```
383 Возвращает BaseT::eval(tuple<A&, B&, C&, D&>(a_, b_, c_, d_))
```

<a id="sym-1747999"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 390 · function

```
actor_result<BaseT,tuple<A &,B &,C &,D &,E &>>::type phoenix::actor::operator ()(A & a_,B & b_,C & c_,D & d_,E & e_) const
```

AST · строки 390–393

```
392 Возвращает BaseT::eval(tuple<A&, B&, C&, D&, E&>(a_, b_, c_, d_, e_))
```

<a id="sym-1748000"></a>

## phoenix::actor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/spirit/home/classic/phoenix/actor.hpp, строка 403 · function

```
actor_result<BaseT,tuple<A &,B &,C &,D &,E &,F &>>::type phoenix::actor::operator ()(A & a_,B & b_,C & c_,D & d_,E & e_,F & f_) const
```

AST · строки 403–411

```
407 Возвращает BaseT::eval( tuple<A&, B&, C&, D&, E&, F&> (a_, b_, c_, d_, e_, f_) )
```

